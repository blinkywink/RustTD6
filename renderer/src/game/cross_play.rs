//! Is a match the same on every system? (Ignored by default.) Random co-op play without a window, each match wholly fixed by its
//! seed, every frame's state hash written to a file: the same seeds run on two systems (macOS / ARM, Linux or Windows / x86) must
//! write the same files. A second game goes on from a saved state now and then, as a returning player's does, and must stay equal.
//!
//! `cargo test --profile game -p btd6-game cross_play -- --ignored --nocapture` with
//!   CROSS_ROOT    the game data folder (default ../local_extracted)
//!   CROSS_OUT     the folder for <seed>.log ("frame hash round towers bloons projectiles"), made when missing
//!   CROSS_SEED    the first seed (default 1), CROSS_MATCHES (default 4), CROSS_FRAMES a match's frames (default 6000)
//!   CROSS_BOSS, CROSS_MAP   one boss ("Lych:elite", "none") or map for all; otherwise they follow from the seed
//!   CROSS_ROUND   the round to start at (default: 40 to 100 by seed), CROSS_LOAD frames between two saved states (2000, 0 none)
//!   CROSS_FOCUS   "1": player 1 also builds one kind of tower after the other kind by seed, one path to tier 5, and buys its other paths
//!                 later, sells it and starts again ("SuperMonkey:0": that one, that path): upgrades soon after a saved state was loaded
//!   CROSS_WRATH   1: a Druid Paragon stands there from the start with its Primordial Wrath on
//!   CROSS_DUMP    "f,f": <seed>_<frame>.txt lists every value hashed after those frames; two systems' files, compared, name the field
//!   CROSS_FIELDS  every Nth frame (default 10, 0 never) the fields that hold a -0.0 or a NaN are counted, in fields.txt: what
//!                 two systems could write differently (min/max of equal zeros, a NaN's sign)
use super::*;
use crate::coop_game::{Replica, States};
use crate::coop_play::{pick, Rng, Want};
use rrbtd6_coop::{Action, Frame, Input, MatchStart, STEPS_PER_FRAME};
use std::collections::BTreeMap;
use std::io::Write;

fn env<T: std::str::FromStr>(name: &str, default: T) -> T {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// A hashed value's bytes as the zero or NaN two systems may write differently.
fn odd(v: &[u8]) -> Option<&'static str> {
    match v.len() {
        4 => {
            let b = u32::from_le_bytes(v.try_into().unwrap());
            (b == 0x8000_0000).then_some("-0").or((b & 0x7fff_ffff == 0x7fc0_0000).then_some(if b >> 31 == 1 { "-NaN" } else { "+NaN" }))
        }
        8 => {
            let b = u64::from_le_bytes(v.try_into().unwrap());
            (b == 1 << 63).then_some("-0").or((b & !(1 << 63) == 0x7ff8 << 48).then_some(if b >> 63 == 1 { "-NaN" } else { "+NaN" }))
        }
        _ => None,
    }
}

/// CROSS_FOCUS's next step at frame `n`: 1,200 frames from placing to selling.
fn focus(r: &mut Rng, g: &Game, kind: &str, path: usize, n: u64) -> Option<Action> {
    let def = g.tower_defs.iter().position(|(id, _)| id == kind)?;
    let (at, other) = (n % 1200, (path + 1 + (n / 1200) as usize % 2) % 3);
    let Some(t) = g.towers.iter().position(|t| t.def == def && t.sub.is_none() && t.tiers[path] >= 4)
        .or_else(|| g.towers.iter().position(|t| t.def == def && t.sub.is_none() && t.paragon.is_none() && t.tiers[other] == 0 && t.tiers[3 - path - other] == 0)) else {
        return crate::coop_play::place_near_track(r, g, def, kind);
    };
    let (id, tiers) = (g.towers[t].id, g.towers[t].tiers);
    match at {
        1150.. => Some(Action::Sell { tower: id }),
        _ if tiers[path] < 5 => Some(Action::Upgrade { tower: id, path: path as u8 }),
        500.. if tiers[other] < 1 => Some(Action::Upgrade { tower: id, path: other as u8 }),
        800.. if tiers[other] < 2 => Some(Action::Upgrade { tower: id, path: other as u8 }),
        _ => None,
    }
}

fn play(g: &mut Game, r: &mut Replica, frame: &Frame) {
    g.coop_restore_cash();
    r.begin(g, frame).expect("frame");
    for _ in 0..STEPS_PER_FRAME {
        let done = r.step(g);
        g.pops.clear();
        g.sfx.clear();
        g.tracers.clear();
        g.bursts.clear();
        g.cash_pops.clear();
        g.text_fx.clear();
        if done {
            break;
        }
    }
}

#[test]
#[ignore = "a long search, run on two systems and compared; needs local_extracted"]
fn cross_play() {
    let root = std::env::var("CROSS_ROOT").map(std::path::PathBuf::from).unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").into());
    let out = std::path::PathBuf::from(std::env::var("CROSS_OUT").expect("CROSS_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    let (frames, first, load_every, fields): (u64, u64, u64, u64) = (env("CROSS_FRAMES", 6000), env("CROSS_SEED", 1), env("CROSS_LOAD", 2000), env("CROSS_FIELDS", 10));
    let dumps: Vec<u64> = std::env::var("CROSS_DUMP").unwrap_or_default().split(',').filter_map(|v| v.parse().ok()).collect();
    let mut maps: Vec<String> = std::fs::read_dir(root.join("maps")).unwrap().flatten().filter(|e| e.path().join("map.json").exists())
        .map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    maps.sort();
    let mut found: BTreeMap<(&'static str, &'static str), (u64, u64, u64)> = BTreeMap::new();
    for seed in first..first + env::<u64>("CROSS_MATCHES", 4) {
        let mut rng = Rng(seed.wrapping_mul(0xA24B_AED4_963E_E407) | 1);
        let heroes = crate::coop_soak::HEROES;
        let hero = [heroes[rng.below(heroes.len())], heroes[rng.below(heroes.len())]];
        let bosses = crate::boss_event::BOSS_TYPES;
        let boss = std::env::var("CROSS_BOSS").unwrap_or_else(|_| format!("{}{}", bosses[seed as usize % bosses.len()], if seed % 2 == 0 { ":elite" } else { "" }));
        let (family, elite) = boss.split_once(':').map_or((boss.as_str(), false), |b| (b.0, true));
        let map = std::env::var("CROSS_MAP").unwrap_or_else(|_| maps[rng.below(maps.len())].clone());
        let round: usize = env("CROSS_ROUND", 40 + rng.below(61));
        let player = |slot: u8| rrbtd6_coop::Player { slot, name: format!("P{slot}"), ready: true, connected: true,
            profile: rrbtd6_coop::PlayerProfile { hero: hero[slot as usize].into(), level: 1, ..Default::default() }, endpoint: String::new(), key_hash: String::new() };
        let settings = rrbtd6_coop::Settings { map: map.clone(), difficulty: 1, mode: 0, knowledge: rrbtd6_coop::KNOWLEDGE_ALL, powers: rrbtd6_coop::POWERS_INSTAS, ..Default::default() };
        let setup = MatchStart { seed: seed as i32, steps_per_frame: STEPS_PER_FRAME as u8,
            room: rrbtd6_coop::Room { revision: 1, settings, players: (0..2u8).map(player).collect(), mods: Vec::new() } };
        let (mut g, mut replica) = crate::coop_soak::build_game(&root, &setup, 0).expect("game");
        if family != "none" {
            let spawns = (0..5).map(|k| round as i32 + 3 + k * 20).collect();
            g.set_boss_game(Some(crate::boss_event::set_up(&root, &rrbtd6_coop::ChallengeBoss { family: family.into(), elite, rounds: spawns, ..Default::default() })));
        }
        g.end_round = g.end_round.max(160);
        g.round = round - 1;
        if std::env::var_os("CROSS_WRATH").is_some() {
            let def = g.tower_defs.iter().position(|(n, _)| n == "Druid").unwrap();
            let Some(Action::Place { at, .. }) = crate::coop_play::place_near_track(&mut rng, &g, def, "Druid") else { panic!("no room for the Druid") };
            g.cash = 1e6;
            assert!(g.place(def, at));
            let t = g.towers.iter().rposition(|w| w.sub.is_none() && w.def == def).unwrap();
            let tier = g.tower_tiers[def].as_ref().unwrap().paragon.as_ref().unwrap().tier.clone();
            g.towers[t].tiers = [5, 0, 0];
            g.towers[t].paragon = Some((1, std::sync::Arc::new(g.paragon_tier(&tier, 1))));
            replica.owners.insert(g.towers[t].id, 0);
        }
        let start = g.clone();
        replica.start = Some(Box::new(g.clone()));
        let towers = crate::coop_play::TOWERS;
        let focused: Option<(String, usize)> = std::env::var("CROSS_FOCUS").ok().map(|v| v.split_once(':').map_or_else(
            || (towers[seed as usize % towers.len()].to_owned(), seed as usize / towers.len() % 3), |(k, p)| (k.to_owned(), p.parse().unwrap_or(0))));
        let want = Want { paragons: true, powers: true, instas: true, knowledge: true };
        let mut log = std::io::BufWriter::new(std::fs::File::create(out.join(format!("{seed}.log"))).unwrap());
        let mut sequence = [0u64; 2];
        let mut other: Option<(Game, Replica)> = None;
        let (mut wrath, mut temples, mut was) = (0, 0, BTreeMap::new());
        for number in 1..=frames {
            let mut actions = Vec::new();
            for slot in [0u8, 1] {
                if rng.below(100) >= 25 {
                    continue;
                }
                let action = if number % 200 == 2 { Some(Action::StartRound) } else { pick(&mut rng, &mut g, &replica, slot, &[0, 1], want) };
                if let Some(action) = action {
                    sequence[slot as usize] += 1;
                    actions.push(Input { slot, sequence: sequence[slot as usize], action });
                }
            }
            if let Some((kind, path)) = focused.as_ref().filter(|_| number % 8 == 5) && let Some(action) = focus(&mut rng, &g, kind, *path, number) {
                sequence[0] += 1;
                actions.push(Input { slot: 0, sequence: sequence[0], action });
            }
            // CROSS_WRATH=1: a Druid Paragon from the start, its Wrath turned on again whenever it is off.
            if number % 8 == 1 && std::env::var_os("CROSS_WRATH").is_some()
                && let Some((w, k)) = g.towers.iter().find(|w| w.pab.primordial.is_none() && w.paragon.is_some() && g.def_kind(w.def) == "Druid")
                    .and_then(|w| Some((w, w.paragon.as_ref()?.1.abilities.iter().position(|a| a.primordial.is_some())?)))
            {
                sequence[0] += 1;
                actions.push(Input { slot: 0, sequence: sequence[0], action: Action::Ability { tower: w.id, index: k as u16, any: false, at: None, target: None } });
            }
            if number % 100 == 1 {
                for g in std::iter::once(&mut g).chain(other.as_mut().map(|o| &mut o.0)) {
                    if let Some(w) = &mut g.coop_wallets {
                        w.balances.iter_mut().for_each(|c| *c = c.dmax(3_000_000.0));
                    }
                    g.lives = g.lives.dmax(100_000.0);
                }
            }
            let frame = Frame { number: replica.frame + 1, actions };
            play(&mut g, &mut replica, &frame);
            let digest = replica.digest(&g);
            let on = g.towers.iter().any(|w| w.pab.primordial.is_some());
            let now: BTreeMap<u64, [u8; 3]> = g.towers.iter().filter(|w| w.temple.is_some()).map(|w| (w.id, w.tiers)).collect();
            wrath += on as u32;
            temples += now.iter().filter(|(id, t)| on && was.get(*id).is_some_and(|o| o != *t)).count();
            was = now;
            let _ = writeln!(log, "{number} {} r{} t{} b{} p{}", digest[..8].iter().map(|b| format!("{b:02x}")).collect::<String>(), g.round, g.towers.len(), g.bloons.len(), g.projectiles.len());
            if let Some((copy, r)) = &mut other {
                play(copy, r, &frame);
                if r.digest(copy) != digest {
                    println!("LOADED seed {seed}: the game that went on from a saved state differs at frame {number}, round {}", g.round);
                    let (a, b) = (g.coop_digest_trace(), copy.coop_digest_trace());
                    if let Some(i) = (0..a.len().min(b.len())).find(|&i| a[i] != b[i]) {
                        let tower = a[..i].iter().rev().find(|x| x.0 == "t.id").map(|x| x.1.clone());
                        println!("   value {i} {}: {:02x?} played through, {:02x?} loaded; last tower id before it {tower:02x?}", a[i].0, a[i].1, b[i].1);
                    }
                    other = None;
                }
            }
            if fields > 0 && number % fields == 0 || dumps.contains(&number) {
                let trace = g.coop_digest_trace();
                for (name, v) in &trace {
                    if let Some(kind) = odd(v) {
                        found.entry((*name, kind)).or_insert((seed, number, 0)).2 += 1;
                    }
                }
                if dumps.contains(&number) {
                    let text: String = trace.iter().map(|(n, v)| format!("{n} {}\n", v.iter().map(|b| format!("{b:02x}")).collect::<String>())).collect();
                    std::fs::write(out.join(format!("{seed}_{number}.txt")), text).unwrap();
                }
            }
            if load_every > 0 && number % load_every == 0 && number < frames {
                let known = crate::saved_state::known(&replica).expect("known");
                let data = crate::saved_state::save(&g, &replica, &known).expect("save");
                let (mut copy, mut r) = (start.clone(), crate::coop_soak::build_game(&root, &setup, 1).expect("game").1);
                r.start = Some(Box::new(start.clone()));
                assert!(States::default().load(&mut copy, &mut r, replica.frame, &data), "seed {seed} frame {number}: the state doesn't load");
                other = Some((copy, r));
            }
        }
        println!("seed {seed}: {map}, {boss}, {focused:?}, {hero:?}, round {round} to {}, {} towers, {wrath} frames with the Wrath on, {temples} temple upgrades in them", g.round + 1, g.towers.len());
        let text: String = found.iter().map(|((n, k), (s, f, c))| format!("{k} {c} times, first seed {s} frame {f}: {n}\n")).collect();
        std::fs::write(out.join("fields.txt"), text).unwrap();
    }
}
