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
}
struct Row {
    frame: u32,
    p: Parts,
    submit: f64,
    flip: f64,
    wall: f64,
    counts: [usize; 4],
}
struct Log {
    path: std::path::PathBuf,
    now: Parts,
    rows: Vec<Row>,
    gpu: std::collections::HashMap<u32, f64>,
    notes: Vec<String>,
}
thread_local!(static L: RefCell<Option<Log>> = const { RefCell::new(None) });

pub fn start() {
    if crate::bench::args().is_none() { return; }
    let Some(path) = std::env::var_os("RRBTD6_FRAME_PARTS") else { return };
    macroquad::frame_parts::turn_on();
    L.with(|l| *l.borrow_mut() = Some(Log { path: path.into(), now: Parts::default(), rows: Vec::with_capacity(1 << 16), gpu: Default::default(), notes: Vec::new() }));
}
/// Adds to the current frame's parts.
pub fn add(f: impl FnOnce(&mut Parts)) {
    L.with(|l| if let Ok(mut l) = l.try_borrow_mut() { if let Some(l) = l.as_mut() { f(&mut l.now) } });
}
/// Runs `f`, its seconds going to `part`.
pub fn timed<R>(part: impl FnOnce(&mut Parts) -> &mut f64, f: impl FnOnce() -> R) -> R {
    let t = Instant::now();
    let r = f();
    add(|p| *part(p) += t.elapsed().as_secs_f64());
    r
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
        p.cpu = cpu;
        l.rows.push(Row { frame: n.wrapping_sub(1), p, submit, flip, wall, counts: [game.bloons.len(), game.projectiles.len(), game.towers.len(), game.round + 1] });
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
        writeln!(o, "wall,copy,sim,steps,worst_step,wait,load,draw,submit,swap,gpu,bloons,shots,towers,round")?;
        for r in &l.rows {
            let (p, ms) = (&r.p, |s: f64| s * 1e3);
            writeln!(o, "{:.3},{:.3},{:.3},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{},{},{},{}", ms(r.wall), ms(p.copy), ms(p.sim), p.steps, ms(p.worst), ms(p.wait), ms(p.load),
                ms(p.cpu - p.copy - p.wait - p.load), ms(r.submit), ms(r.flip - r.submit), l.gpu.get(&r.frame).map_or(-1.0, |&s| ms(s)), r.counts[0], r.counts[1], r.counts[2], r.counts[3])?;
        }
        o.flush()
    };
    if let Err(e) = write() { eprintln!("frame parts: {}: {e}", l.path.display()); }
}
