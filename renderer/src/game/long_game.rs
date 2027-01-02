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

/// The lists a co-op snapshot leaves out, by their number of entries.
fn left_out(g: &Game) -> Vec<(&'static str, usize)> {
    macro_rules! lens { ($($f:ident)*) => { vec![$((stringify!($f), g.$f.len())),*] } }
    lens!(tech_trails worn pops bursts tracers beams bolts cash_pops hit_texts upgrade_fx sacrifices place_fx hit_lives shot_fx fraction_done
        vine_ends muzzle_fx line_shows ability_fx line_tips line_ends_shown eject_shots vine_fx text_fx beast_quiet tower_word look_rot givers_seen sfx)
}

/// A solo player's tower sold and another put down, every ability used, round after round.
fn solo_busy(g: &mut Game, r: &mut crate::coop_play::Rng, step: u64) {
    if !g.round_active {
        g.start_round();
    }
    if step % 600 == 300 {
        let names: std::collections::BTreeSet<String> = (0..g.towers.len()).filter_map(|t| g.tier(t)).flat_map(|t| t.abilities.iter().map(|a| a.name.clone())).collect();
        let c = g.track.pos(r.unit() * g.track.length());
        for n in names {
            if g.ability_targets_point(&n) { g.activate_ability_at(&n, c); } else { g.activate_ability(&n); }
        }
    }
    if step % 900 == 0 {
        let own: Vec<usize> = (0..g.towers.len()).filter(|&t| g.towers[t].sub.is_none() && g.towers[t].paragon.is_none()).collect();
        if !own.is_empty() {
            g.sell(own[r.below(own.len())]);
        }
        let crowd = std::env::var("RRBTD6_BENCH_CROWD").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
        let kinds: Vec<usize> = (0..g.tower_defs.len()).filter(|&d| g.hero_def(d).is_none() && g.tower_tiers[d].is_some()).collect();
        for _ in 0..4000 {
            if g.towers.iter().filter(|t| t.sub.is_none()).count() >= crowd {
                break;
            }
            let def = kinds[r.below(kinds.len())];
            if g.place(def, [r.unit() * 290.0 - 145.0, r.unit() * 230.0 - 115.0]) {
                let tiers = [[5, 2, 0], [0, 5, 2], [2, 0, 5]][r.below(3)];
                if g.tower_tiers[def].as_ref().is_some_and(|t| t.by_tiers(tiers).is_some()) {
                    g.towers.last_mut().unwrap().tiers = tiers;
                }
            }
        }
    }
}

/// Hours of late Freeplay: what of the match grows without end, and the time per step.
/// `cargo test --release -p btd6-game long_game::long_freeplay -- --ignored --exact --nocapture` with
///   LONG_STEPS (216000: an hour at speed 1), LONG_ROUND (200: the first round), LONG_SAMPLE (200: steps between two looks),
///   LONG_PLAYERS (1; 2 to 4: a co-op match of random players, each with a Paragon, Powers and abilities), LONG_SEED (1),
///   LONG_MAP (co-op: Tutorial), RRBTD6_BENCH_CROWD (solo: tier-5 towers beside the four Paragons).
/// The run is cut in eighths. A field is named when the least it held in an eighth rose from each of the last four to the next
/// (a list that only follows the bloons and shots on the map falls back now and then, one that leaks never does).
#[test]
#[ignore = "by hand: up to an hour; needs extracted game data"]
fn long_freeplay() {
    use rrbtd6_coop::{Frame, Input, MatchStart, STEPS_PER_FRAME};
    fn num(name: &str, or: u64) -> u64 { std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or) }
    let (steps, round, every, players, seed) = (num("LONG_STEPS", 216_000), num("LONG_ROUND", 200) as usize, num("LONG_SAMPLE", 200), num("LONG_PLAYERS", 1) as usize, num("LONG_SEED", 1));
    let mut r = crate::coop_play::Rng(seed.wrapping_mul(0xD1B54A32D192ED03) | 1);
    let slots: Vec<u8> = (0..players as u8).collect();
    let (mut g, mut replica) = if players > 1 {
        let player = |slot: u8| rrbtd6_coop::Player { slot, name: format!("P{slot}"), ready: true, connected: true,
            profile: rrbtd6_coop::PlayerProfile { hero: crate::coop_soak::HEROES[(seed as usize + slot as usize) % crate::coop_soak::HEROES.len()].into(), level: 1, ..Default::default() },
            endpoint: String::new(), key_hash: String::new() };
        let settings = rrbtd6_coop::Settings { map: std::env::var("LONG_MAP").unwrap_or_else(|_| "Tutorial".into()), powers: rrbtd6_coop::POWERS_ON, ..Default::default() };
        let setup = MatchStart { seed: seed as i32, steps_per_frame: STEPS_PER_FRAME as u8, room: rrbtd6_coop::Room { revision: 1, settings, players: slots.iter().map(|&s| player(s)).collect(), mods: Vec::new() } };
        let (mut g, replica) = crate::coop_soak::build_game(std::path::Path::new(&root()), &setup, 0).unwrap();
        g.start_freeplay();
        (g, Some(replica))
    } else {
        let mut g = Game::new(serde_json::from_str(&std::fs::read_to_string(format!("{}/game/game.json", root())).expect("game.json")).unwrap());
        crate::round_bench::setup(&mut g, 200, 20);
        (g, None)
    };
    g.round = round - 1;
    let want = crate::coop_play::Want { paragons: true, powers: true, instas: false, knowledge: false };
    let mut sequence = [0u64; 4];
    // By field: the least in each eighth.
    let mut least: std::collections::BTreeMap<&'static str, [usize; 8]> = Default::default();
    let (mut slow, mut peak) = (0.0f64, [0usize; 3]);
    let (mut spent, mut done) = (0.0f64, 0u64);
    for step in 0..steps {
        let t = std::time::Instant::now();
        if let Some(replica) = &mut replica {
            if step % STEPS_PER_FRAME as u64 == 0 {
                if let Some(w) = &mut g.coop_wallets {
                    w.balances.iter_mut().for_each(|c| *c = c.max(1e7));
                }
                g.lives = g.lives.max(1e9);
                let mut actions = Vec::new();
                for &slot in &slots {
                    if r.below(100) < 20 && let Some(action) = crate::coop_play::pick(&mut r, &mut g, replica, slot, &slots, want) {
                        sequence[slot as usize] += 1;
                        actions.push(Input { slot, sequence: sequence[slot as usize], action });
                    }
                }
                if !g.round_active {
                    sequence[0] += 1;
                    actions.push(Input { slot: 0, sequence: sequence[0], action: rrbtd6_coop::Action::StartRound });
                }
                replica.begin(&mut g, &Frame { number: replica.frame + 1, actions }).unwrap();
                // (What the screen of each drawn frame takes.)
                replica.placed.clear(); replica.donations.clear(); replica.cash_requests.clear(); replica.continues.clear();
                replica.powers_used.clear(); replica.emotes.clear(); replica.monkey_names.clear(); replica.resumed.clear();
            }
            replica.step(&mut g);
        } else {
            g.lives = g.lives.max(1e12);
            solo_busy(&mut g, &mut r, step);
            g.step();
        }
        let ms = t.elapsed().as_secs_f64() * 1e3;
        (spent, done, slow) = (spent + ms, done + 1, slow.max(ms));
        super::solo_play::drain(&mut g);
        peak = [peak[0].max(g.bloons.len()), peak[1].max(g.projectiles.len()), peak[2].max(g.towers.len())];
        let part = (step * 8 / steps) as usize;
        if step % every == 0 {
            let sub = g.towers.iter().filter(|t| t.sub.is_some()).count();
            let now = sizes(&g).into_iter().chain(left_out(&g)).chain([("(towers, count)", g.towers.len()), ("(sub-towers, count)", sub), ("(heap)", heap())]);
            for (k, n) in now {
                let l = least.entry(k).or_insert([usize::MAX; 8]);
                l[part] = l[part].min(n);
            }
        }
        if (step + 1) * 8 / steps != step * 8 / steps {
            println!("long: step {} round {} {:.3} ms a step (slowest {slow:.1}), heap {:.1} MB (least {:.1}), snapshot {} KB, most bloons {} shots {} towers {}", step + 1, g.round + 1,
                spent / done as f64, heap() as f64 / 1e6, least["(heap)"][part] as f64 / 1e6, sizes(&g).values().sum::<usize>() / 1024, peak[0], peak[1], peak[2]);
            (slow, peak, spent, done) = (0.0, [0; 3], 0.0, 0);
        }
    }
    for (k, l) in &least {
        if l[4..].windows(2).all(|w| w[1] > w[0]) {
            println!("GROWS {k}: {l:?}");
        }
    }
    println!("long: done, seed {seed}, {players} players");
}

/// What is kept of popped bloons by their object ends with them, but not for a shot still on its way to one.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn popped_bloons_are_forgotten() {
    let mut g = super::tests_support::game();
    for o in 0..50_000 {
        g.fact_at.push(u32::MAX);
        g.gone_base.insert(o, 20.0);
        g.dead_base.insert(o, 20.0);
        g.dead_lift.insert(o, 0.0);
    }
    g.pool.push(7);
    g.fact_created = 1;
    g.fact_flush(true);
    assert!(g.gone_base.len() < 25_000 && g.dead_base.len() < 25_000 && g.dead_lift.len() < 25_000, "{} {} {}", g.gone_base.len(), g.dead_base.len(), g.dead_lift.len());
    assert!(g.gone_base.contains_key(&7) && g.gone_base.contains_key(&49_999), "one still in the pool, and a late one");
}
