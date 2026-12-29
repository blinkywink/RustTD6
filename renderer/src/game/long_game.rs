//! Memory over a long game and the time to load a match's data (tests only, run by hand on a quiet machine):
//! `long_game` plays rounds in a row and prints the heap in use and what of `Game` grew; `match_load` times the steps
//! from game.json to a ready `Game`.
use super::Game;

/// Bytes in use on the heap (macOS; 0 elsewhere).
fn heap() -> usize {
    #[cfg(target_os = "macos")]
    {
        #[repr(C)]
        #[derive(Default)]
        struct Stats {
            blocks: u32,
            in_use: usize,
            max_in_use: usize,
            allocated: usize,
        }
        unsafe extern "C" {
            fn malloc_zone_statistics(zone: *mut std::ffi::c_void, stats: *mut Stats);
        }
        let mut s = Stats::default();
        // SAFETY: a null zone means all of them; the call only fills `s`.
        unsafe { malloc_zone_statistics(std::ptr::null_mut(), &mut s) };
        return s.in_use;
    }
    #[cfg(not(target_os = "macos"))]
    0
}

pub(super) fn root() -> String {
    std::env::var("RRBTD6_REC_DATA").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").into())
}

/// Each field's size in a co-op snapshot, in bytes.
pub(super) fn sizes(g: &Game) -> std::collections::BTreeMap<&'static str, usize> {
    let known = rrbtd6_snap::Known::default();
    let mut w = rrbtd6_snap::Writer::new(&known);
    w.marks = Some(Vec::new());
    rrbtd6_snap::Snap::put(g, &mut w);
    let m = w.marks.take().unwrap_or_default();
    (0..m.len()).map(|i| (m[i].0, m.get(i + 1).map_or(w.out.len(), |n| n.1) - m[i].1)).collect()
}

/// RRBTD6_LONG_ROUNDS (100): rounds played, four paragons and RRBTD6_BENCH_CROWD tier-5 towers on the map.
#[test]
#[ignore = "by hand: minutes long; needs extracted game data"]
fn long_game() {
    let rounds: usize = std::env::var("RRBTD6_LONG_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(100);
    let mut g = Game::new(serde_json::from_str(&std::fs::read_to_string(format!("{}/game/game.json", root())).expect("game.json")).unwrap());
    crate::round_bench::setup(&mut g, 200, 20);
    g.round = 0;
    let mut first = None;
    let mut steps = 0u64;
    let mut peak = 0;
    for r in 1..=rounds {
        g.start_round();
        let from = steps;
        let t = std::time::Instant::now();
        while g.round_active && steps - from < 60000 {
            g.step();
            steps += 1;
            peak = peak.max(g.bloons.len());
        }
        let secs = t.elapsed().as_secs_f64();
        // (The last round's shots and effects end.)
        for _ in 0..600 {
            g.step();
        }
        if r % 10 == 0 || r == 1 {
            let now = sizes(&g);
            eprintln!("long: after {r} rounds (round {} active {}), {steps} steps, {:.3} ms a step, heap {:.1} MB, snapshot {} KB, bloons {} shots {} peak {peak}",
                g.round + 1, g.round_active, secs * 1e3 / (steps - from).max(1) as f64, heap() as f64 / 1e6, now.values().sum::<usize>() / 1024, g.bloons.len(), g.projectiles.len());
            if r == 10 {
                first = Some((now, heap()));
            } else if let Some((was, h)) = first.as_ref().filter(|_| r > 10) {
                let mut grew: Vec<_> = now.iter().map(|(k, v)| (*v as i64 - was.get(k).copied().unwrap_or(0) as i64, *k)).filter(|x| x.0 > 1024).collect();
                grew.sort_by(|a, b| b.cmp(a));
                eprintln!("long:   since round 10: heap {:+.1} MB; {}", (heap() as f64 - *h as f64) / 1e6,
                    grew.iter().take(14).map(|(n, k)| format!("{k} +{} KB", n / 1024)).collect::<Vec<_>>().join(", "));
            }
        }
    }
    let before = heap();
    drop(g);
    eprintln!("long: heap {:.1} MB, {:.1} MB once the game is dropped", before as f64 / 1e6, heap() as f64 / 1e6);
}

#[test]
#[ignore = "timing; run alone; needs extracted game data"]
fn match_load() {
    let root = root();
    for k in 0..4 {
        let t = std::time::Instant::now();
        let mut at = 0.0;
        let mut lap = |what: &str| {
            let now = t.elapsed().as_secs_f64() * 1e3;
            eprintln!("load {k}: {what} {:.1} ms, heap {:.1} MB", now - at, heap() as f64 / 1e6);
            at = now;
        };
        let text = std::fs::read_to_string(format!("{root}/game/game.json")).expect("game.json");
        lap("read game.json");
        let d: crate::data::GameData = serde_json::from_str(&text).unwrap();
        lap("parse game.json");
        let again = d.clone();
        lap("copy the data");
        let g = Game::new(d);
        lap("Game::new");
        let copy = g.clone();
        lap("copy the game");
        drop((copy, g, again));
        lap("drop all");
    }
}

/// `lt_shared_tidy`: a family with a bolt left keeps its list, by its first shot's own uid or its splits' group; the rest go.
#[test]
#[ignore = "requires locally extracted game data"]
fn lightning_lists_end_with_their_bolts() {
    let mut g = super::tests_support::game();
    let dart = g.tower_defs.iter().position(|(n, _)| n == "DartMonkey").unwrap();
    super::tests_support::place_near(&mut g, dart, 150.0);
    g.start_round();
    for _ in 0..3000 {
        if g.projectiles.len() > 0 {
            break;
        }
        g.step();
    }
    let uid = g.projectiles[0].uid;
    g.lt_shared.insert(uid, vec![1]);
    g.lt_shared.insert(uid + 1_000_000, vec![2]);
    g.lt_shared_tidy();
    assert_eq!(g.lt_shared.keys().copied().collect::<Vec<_>>(), [uid]);
    g.projectiles[0].lt_group = uid + 1_000_000;
    g.lt_shared.insert(uid + 1_000_000, vec![2]);
    g.lt_shared_tidy();
    assert_eq!(g.lt_shared.keys().copied().collect::<Vec<_>>(), [uid + 1_000_000]);
}
