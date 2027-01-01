//! `--bench` with RRBTD6_FRAME_PARTS=<file.csv>: what each frame's time went to, a line per frame (ms):
//! copy (the game copied for drawing), sim (the steps, on their own thread), wait (the main thread waiting for them),
//! draw (the main thread's own work up to the frame's end, without copy, wait and load), submit (the frame's draw calls given
//! to the driver), swap (the buffer swap: mostly waiting for the card), gpu (the card's time, beside the others),
//! load (assets needed at once, finished on the main thread). Written at the end; nothing is written while measuring.
//! RRBTD6_PARTS_SNAP=<n>: every n frames the state a joining co-op player gets is written too, timed apart (`state` lines).
use std::cell::RefCell;
use std::time::Instant;

#[derive(Default, Clone, Copy)]
pub struct Parts {
    pub copy: f64,
    pub sim: f64,
    pub steps: u64,
    pub worst: f64,
    pub wait: f64,
    pub load: f64,
    pub cpu: f64,
    /// Asking for posed models, and putting the gathered ones on screen (`wait_pose`: collecting what the pool made of them).
    pub pose: f64,
    pub gathered: f64,
    pub wait_pose: f64,
    /// Seconds per part of the frame (`tag`), in `SECTIONS`' order.
    pub sections: [f64; SECTIONS.len()],
}
pub const SECTIONS: [&str; 10] = ["other", "prepare", "map", "towers", "bloons", "projectiles", "particles", "2d", "hud", "end"];
struct Row {
    frame: u32,
    p: Parts,
    submit: f64,
    flip: f64,
    wall: f64,
    counts: [usize; 4],
    old_pose: bool,
}
struct Log {
    path: std::path::PathBuf,
    now: Parts,
    rows: Vec<Row>,
    gpu: std::collections::HashMap<u32, f64>,
    notes: Vec<String>,
    alt: bool,
    alt_pool: bool,
    alt_copy: bool,
    alt_reuse: bool,
    alt_share: bool,
    section: (usize, Option<Instant>),
}
thread_local!(static L: RefCell<Option<Log>> = const { RefCell::new(None) });

pub fn start() {
    if crate::bench::args().is_none() { return; }
    let Some(path) = std::env::var_os("RRBTD6_FRAME_PARTS") else { return };
    macroquad::frame_parts::turn_on();
    // (RRBTD6_TIMING too: each frame over 8 ms with its graphics calls by kind, after the assets that held it up.)
    if std::env::var_os("RRBTD6_TIMING").is_some() { macroquad::miniquad::gpu_mem::TIMED.store(true, std::sync::atomic::Ordering::Relaxed); }
    L.with(|l| *l.borrow_mut() = Some(Log { path: path.into(), now: Parts::default(), rows: Vec::with_capacity(1 << 16), gpu: Default::default(), notes: Vec::new(), alt: std::env::var_os("RRBTD6_ALT_POSE").is_some(), alt_pool: std::env::var_os("RRBTD6_ALT_POOL").is_some(), alt_copy: std::env::var_os("RRBTD6_ALT_COPY").is_some(), alt_reuse: std::env::var_os("RRBTD6_ALT_REUSE").is_some(), alt_share: std::env::var_os("RRBTD6_ALT_SHARE").is_some(), section: (0, None) }));
}
/// Adds to the current frame's parts.
pub fn add(f: impl FnOnce(&mut Parts)) {
    L.with(|l| if let Ok(mut l) = l.try_borrow_mut() { if let Some(l) = l.as_mut() { f(&mut l.now) } });
}
/// The part of the frame that begins here, for the draw counts and the frame log.
pub fn tag(name: &'static str) {
    macroquad::set_draw_tag(name);
    L.with(|l| if let Ok(mut l) = l.try_borrow_mut() { if let Some(l) = l.as_mut() {
        let now = Instant::now();
        if let Some(t) = l.section.1 { l.now.sections[l.section.0] += (now - t).as_secs_f64(); }
        l.section = (SECTIONS.iter().position(|s| *s == name).unwrap_or(0), Some(now));
    } });
}
/// Runs `f`, its seconds going to `part`.
pub fn timed<R>(part: impl FnOnce(&mut Parts) -> &mut f64, f: impl FnOnce() -> R) -> R {
    let t = Instant::now();
    let r = f();
    add(|p| *part(p) += t.elapsed().as_secs_f64());
    r
}
/// Something a scripted run does in this frame (bench::Event): a line `# event <row> <what>`.
pub fn event(what: &str) {
    L.with(|l| if let Some(l) = l.borrow_mut().as_mut() { eprintln!("event {} {what}", l.rows.len()); l.notes.push(format!("# event {} {what}", l.rows.len())); });
}
/// The frame is on the screen: `cpu` until its end, `flip` in next_frame, `wall` all of it.
pub fn frame(cpu: f64, flip: f64, wall: f64, game: &crate::game::Game) {
    L.with(|l| {
        let mut l = l.borrow_mut();
        let Some(l) = l.as_mut() else { return };
        // (next_frame ends in the next frame's begin: the last one is this row's.)
        let (n, submit) = macroquad::frame_parts::now();
        l.gpu.extend(macroquad::frame_parts::gpu());
        let mut p = std::mem::take(&mut l.now);
        if macroquad::miniquad::gpu_mem::TIMED.load(std::sync::atomic::Ordering::Relaxed) {
            let calls = macroquad::miniquad::gpu_mem::times();
            if wall > 0.008 {
                let calls: Vec<String> = calls.iter().filter(|c| c.1.1 > 0.0003).map(|(k, (n, s))| format!("{k} {n}x {:.1}", s * 1e3)).collect();
                eprintln!("slow frame {} wall {:.1} cpu {:.1} submit {:.1} wait {:.1} load {:.1} round {} [{}]: {}", l.rows.len(), wall * 1e3, cpu * 1e3, submit * 1e3, p.wait * 1e3, p.load * 1e3, game.round + 1,
                    SECTIONS.iter().zip(p.sections).filter(|s| s.1 > 0.001).map(|(n, s)| format!("{n} {:.1}", s * 1e3)).collect::<Vec<_>>().join(", "), calls.join(", "));
            }
        }
        p.cpu = cpu;
        l.section = (0, None);
        // (RRBTD6_ALT_POSE, RRBTD6_ALT_POOL: half the frames, picked by a hash of their number, pose with the plain loop.)
        let old_pose = crate::anim::OLD_POSE.load(std::sync::atomic::Ordering::Relaxed) || crate::anim::POOL_OFF.load(std::sync::atomic::Ordering::Relaxed) || crate::anim::COPY_OFF.load(std::sync::atomic::Ordering::Relaxed) || crate::anim::REUSE_OFF.load(std::sync::atomic::Ordering::Relaxed) || crate::anim::SHARE_OFF.load(std::sync::atomic::Ordering::Relaxed);
        l.rows.push(Row { frame: n.wrapping_sub(1), p, submit, flip, wall, counts: [game.bloons.len(), game.projectiles.len(), game.towers.len(), game.round + 1], old_pose });
        if l.alt_share { crate::anim::SHARE_OFF.store((l.rows.len() as u32).wrapping_mul(0x9E37_79B1) >> 31 == 1, std::sync::atomic::Ordering::Relaxed); }
        if l.alt_reuse { crate::anim::REUSE_OFF.store((l.rows.len() as u32).wrapping_mul(0x9E37_79B1) >> 31 == 1, std::sync::atomic::Ordering::Relaxed); }
        if l.alt_copy { crate::anim::COPY_OFF.store((l.rows.len() as u32).wrapping_mul(0x9E37_79B1) >> 31 == 1, std::sync::atomic::Ordering::Relaxed); }
        if l.alt_pool { crate::anim::POOL_OFF.store((l.rows.len() as u32).wrapping_mul(0x9E37_79B1) >> 31 == 1, std::sync::atomic::Ordering::Relaxed); }
        if l.alt { crate::anim::OLD_POSE.store((l.rows.len() as u32).wrapping_mul(0x9E37_79B1) >> 31 == 1, std::sync::atomic::Ordering::Relaxed); }
        if let Some(every) = std::env::var("RRBTD6_PARTS_SNAP").ok().and_then(|v| v.parse::<usize>().ok()) && l.rows.len() % every.max(1) == 0 {
            let known = rrbtd6_snap::Known::default();
            let t = Instant::now();
            let mut w = rrbtd6_snap::Writer::new(&known);
            rrbtd6_snap::Snap::put(game, &mut w);
            l.notes.push(format!("# state round {} bloons {} KB {} ms {:.2}", game.round + 1, game.bloons.len(), w.out.len() >> 10, t.elapsed().as_secs_f64() * 1e3));
        }
    });
}
pub fn finish() {
    use std::io::Write;
    let Some(l) = L.with(|l| l.borrow_mut().take()) else { return };
    let write = || -> std::io::Result<()> {
        let mut o = std::io::BufWriter::new(std::fs::File::create(&l.path)?);
        for n in &l.notes { writeln!(o, "{n}")?; }
        writeln!(o, "wall,copy,sim,steps,worst_step,wait,load,draw,submit,swap,gpu,bloons,shots,towers,round,old_pose,pose,gathered,wait_pose,s_{}", SECTIONS.join(",s_"))?;
        for r in &l.rows {
            let (p, ms) = (&r.p, |s: f64| s * 1e3);
            writeln!(o, "{:.3},{:.3},{:.3},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{},{},{},{},{},{:.3},{:.3},{:.3},{}", ms(r.wall), ms(p.copy), ms(p.sim), p.steps, ms(p.worst), ms(p.wait), ms(p.load),
                ms(p.cpu - p.copy - p.wait - p.load), ms(r.submit), ms(r.flip - r.submit), l.gpu.get(&r.frame).map_or(-1.0, |&s| ms(s)), r.counts[0], r.counts[1], r.counts[2], r.counts[3], r.old_pose as u8, ms(p.pose), ms(p.gathered), ms(p.wait_pose), p.sections.map(|s| format!("{:.3}", ms(s))).join(","))?;
        }
        o.flush()
    };
    if let Err(e) = write() { eprintln!("frame parts: {}: {e}", l.path.display()); }
}
