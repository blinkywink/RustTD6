//! The slowest single steps of a busy game: each match is played several times, and a step counts with its fastest time, so what the
//! computer did meanwhile stays out.
use super::*;

/// A late normal game (paragons and tier 5 towers of every kind around the track) from round `from`.
fn late(from: usize) -> Game {
    unsafe { std::env::set_var("RRBTD6_BENCH_CROWD", "80") };
    let mut g = tests_support::game();
    crate::round_bench::setup(&mut g, 140, 60);
    g.round = from - 1;
    g
}

/// Army War with fourteen upgraded squads (as far as the limit on tier 5 lets them; `monkeys` > 0: the same ones over again until that many monkeys stand) from round `from`.
fn army(from: usize, monkeys: usize, data: &serde_json::Value) -> Game {
    let kinds = [("infantry", [3, 2, 0]), ("artillery", [2, 3, 0]), ("mages", [3, 2, 0]), ("lucky-dip", [3, 0, 2]), ("infantry", [0, 3, 2]), ("air-force", [3, 2, 0]), ("artillery", [3, 0, 2]),
        ("mages", [0, 2, 3]), ("city", [2, 3, 0]), ("lucky-dip", [4, 2, 0]), ("infantry", [4, 2, 0]), ("artillery", [0, 2, 4]), ("mages", [4, 0, 2]), ("infantry", [2, 0, 5])];
    let mut g = army_tests::game_of(data.clone());
    g.freeplay_seed = 12345;
    g.synced = None;
    (g.cash, g.lives) = (1e10, 1e9);
    for (i, (kind, tiers)) in kinds.iter().cycle().enumerate() {
        if if monkeys > 0 { g.towers.len() >= monkeys } else { i == kinds.len() } { break; }
        let k = army_tests::def(&g, &format!("army-war-{kind}"));
        let row = [-100.0, 100.0, 0.0, -200.0, 200.0][i / 7 % 5];
        assert!(g.place_at(k, [(i % 7) as f32 * 140.0 - 420.0 + (i / 35) as f32 * 40.0, row], false));
        let id = g.towers.iter().rev().find(|t| t.sub.is_none()).unwrap().id;
        for p in 0..3 { for _ in 0..tiers[p] { let t = g.towers.iter().position(|t| t.id == id).unwrap(); g.upgrade(t, p); } }
    }
    // (Every round there is: Medium ends at 60.)
    g.end_round = g.rounds.len();
    g.round = from - 1;
    g
}

/// SPIKE=late (default) or army, SPIKE_STEPS (6000), SPIKE_FROM: the first round (100, 40), SPIKE_PASSES (3), SPIKE_MONKEYS: how many stand in the army
/// (squads count as one: 6, 12, 22 and 31 make about 100, 200, 350 and 500 monkeys).
#[test]
#[ignore = "minutes long, needs the game's data; cargo test --profile game worst_steps -- --ignored --nocapture"]
fn worst_steps() {
    let number = |k: &str, or: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let war = std::env::var("SPIKE").is_ok_and(|v| v == "army");
    let (steps, from) = (number("SPIKE_STEPS", 6000), number("SPIKE_FROM", if war { 40 } else { 100 }));
    let data = war.then(|| {
        let plain = std::fs::read_to_string(std::env::var("RRBTD6_REC_DATA").unwrap_or(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").into()) + "/game/game.json").unwrap();
        let data: serde_json::Value = serde_json::from_str(&army_war_tests::with_army_war(&plain, "")).unwrap();
        data
    });
    // By step: its fastest time (ms) and that time's parts; what was going on.
    let mut best = vec![(f64::MAX, [0.0f64; 9]); steps];
    let mut what = vec![String::new(); steps];
    let mut end = Vec::new();
    let mut dealt = Default::default();
    for pass in 0..number("SPIKE_PASSES", 3) {
        let mut g = data.as_ref().map_or_else(|| late(from), |d| army(from, number("SPIKE_MONKEYS", 0), d));
        for step in 0..steps {
            let started = !g.round_active;
            if started && pass == 0 { println!("DAMAGE before round {} (step {step}): {} popped {} lives lost {}", g.round + 1, g.towers.iter().map(|t| t.damage).sum::<u64>(), g.popped, 1e9 - g.lives); }
            if started { g.start_round(); }
            assert!(g.round_active || !started, "round {} doesn't start", g.round + 1);
            let (popped, shots, bloons, prof, times) = (g.popped, g.projectiles.len(), g.bloons.len(), g.prof, sim_profile::TIMES.with(|v| v.get()));
            let t = std::time::Instant::now();
            g.step();
            let ms = t.elapsed().as_secs_f64() * 1e3;
            if ms < best[step].0 {
                let now = sim_profile::TIMES.with(|v| v.get());
                let mut parts = [0.0; 9];
                for i in 0..3 { parts[i] = (g.prof[i] - prof[i]) * 1e3; }
                for i in 0..6 { parts[3 + i] = (now[i] - times[i]) * 1e3; }
                best[step] = (ms, parts);
            }
            if pass == 0 {
                what[step] = format!("round {}{} towers {} bloons {bloons}->{} shots {shots}->{} popped {}", g.round + 1, if started { " starts" } else { "" }, g.towers.len(), g.bloons.len(), g.projectiles.len(), g.popped - popped);
            }
            g.sfx.clear();
            g.place_fx.clear();
            g.hit_fx.clear();
            g.removed.clear();
        }
        dealt = (g.towers.iter().map(|t| t.damage).sum::<u64>(), g.popped, 1e9 - g.lives);
        // (All that both sides of a co-op match compare.)
        end.push((g.coop_digest(), g.popped, g.bloons.len(), g.projectiles.len(), g.next_id, g.cash.to_bits()));
    }
    println!("DAMAGE at the end: {:?}", dealt);
    assert!(end.windows(2).all(|w| w[0] == w[1]), "the passes went apart: {end:?}");
    let mut order: Vec<usize> = (0..steps).collect();
    order.sort_by(|&a, &b| best[b].0.total_cmp(&best[a].0));
    let over = |ms: f64| best.iter().filter(|b| b.0 > ms).count();
    println!("WORST {steps} steps from round {from}: average {:.2} ms, median {:.2}, 99% {:.2}, 99.9% {:.2}, worst {:.2}; over 4 / 8 / 16.7 ms: {} / {} / {}; end {:?}", best.iter().map(|b| b.0).sum::<f64>() / steps as f64, best[order[steps / 2]].0, best[order[steps / 100]].0,
        best[order[steps / 1000]].0, best[order[0]].0, over(4.0), over(8.0), over(16.7), end[0]);
    for &s in order.iter().take(number("SPIKE_TOP", 25)) {
        let (ms, p) = best[s];
        println!("  step {s} {ms:.2} ms: move {:.2} towers {:.2} shots {:.2} | damage {:.2} search {:.2} remap {:.2} gather {:.2} spawn {:.2} destroy {:.2} | {}", p[0], p[1], p[2], p[3], p[4], p[5], p[6], p[7], p[8], what[s]);
    }
}
