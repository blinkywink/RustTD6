//! Does a loaded co-op state stay the match (ignored by default)? One simulation plays random co-op actions straight through;
//! every PROBE_EVERY frames another loads its state the way a rejoining player does (coop_game::States::load) and gets the same
//! frames for PROBE_FOLLOW frames, the digests compared after every frame. A difference names the first value that differs.
//!
//! `cargo test --profile game -p btd6-game snapshot_probe -- --ignored --nocapture` with
//!   PROBE_ROOT    the game data folder (default ../local_extracted)
//!   PROBE_BOSS    Lych, Bloonarius, Blastapopoulos... (default Lych); PROBE_ELITE=1 the elite one
//!   PROBE_MAP     (default logs), PROBE_SEED the first seed (default 1), PROBE_MATCHES (default 4)
//!   PROBE_FRAMES  a match's frames (default 6000), PROBE_EVERY (500), PROBE_FOLLOW (3000)
use super::*;
use crate::coop_game::{Replica, States};
use crate::coop_play::{pick, Rng, Want};
use rrbtd6_coop::{Action, Frame, Input, MatchStart, STEPS_PER_FRAME};

fn env<T: std::str::FromStr>(name: &str, default: T) -> T {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// `drawn`: a picture was drawn after this frame (a slow machine runs many frames between two).
fn run(g: &mut Game, r: &mut Replica, frame: &Frame, drawn: bool) {
    // (As the drawn game before a frame: the player's own cash shown is put back.)
    g.coop_restore_cash();
    r.begin(g, frame).expect("frame");
    for _ in 0..STEPS_PER_FRAME {
        let done = r.step(g);
        // (What the renderer takes away.)
        if drawn {
            g.pops.clear();
            g.sfx.clear();
            g.tracers.clear();
            g.bursts.clear();
            g.cash_pops.clear();
            g.text_fx.clear();
        }
        if done {
            break;
        }
    }
}

fn first_difference(a: &Game, b: &Game) -> String {
    let (a, b) = (a.coop_digest_trace(), b.coop_digest_trace());
    for (i, (x, y)) in a.iter().zip(&b).enumerate() {
        if x != y {
            let before: Vec<&str> = a[i.saturating_sub(6)..i].iter().map(|v| v.0).collect();
            return format!("value {i} `{}`: played through {:02x?}, loaded {:02x?} (after {before:?})", x.0, x.1, y.1);
        }
    }
    if a.len() != b.len() {
        return format!("{} values played through, {} loaded", a.len(), b.len());
    }
    "the game's values agree; the replica's own (speed, owners, pointers, sequences) differ".into()
}

#[test]
#[ignore = "a long search; needs local_extracted"]
fn snapshot_probe() {
    let root = std::env::var("PROBE_ROOT").map(std::path::PathBuf::from).unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").into());
    let family: String = env("PROBE_BOSS", "Lych".to_owned());
    let elite = env("PROBE_ELITE", 0) != 0;
    let map: String = env("PROBE_MAP", "logs".to_owned());
    let (frames, every, follow): (u64, u64, u64) = (env("PROBE_FRAMES", 6000), env("PROBE_EVERY", 500), env("PROBE_FOLLOW", 3000));
    let first: u64 = env("PROBE_SEED", 1);
    let (mut loads, mut faults) = (0, 0);
    for seed in first..first + env::<u64>("PROBE_MATCHES", 4) {
        let heroes = ["Psi", "Etienne"];
        let player = |slot: u8| rrbtd6_coop::Player { slot, name: format!("P{slot}"), ready: true, connected: true,
            profile: rrbtd6_coop::PlayerProfile { hero: heroes[slot as usize].into(), level: 1, ..Default::default() }, endpoint: String::new(), key_hash: String::new() };
        let settings = rrbtd6_coop::Settings { map: map.clone(), difficulty: 1, mode: 0, knowledge: rrbtd6_coop::KNOWLEDGE_ALL, powers: rrbtd6_coop::POWERS_INSTAS, ..Default::default() };
        let setup = MatchStart { seed: (seed % 1_000_000) as i32, steps_per_frame: STEPS_PER_FRAME as u8,
            room: rrbtd6_coop::Room { revision: 1, settings, players: (0..2u8).map(player).collect(), mods: Vec::new() } };
        let (mut g, mut replica) = crate::coop_soak::build_game(&root, &setup, 0).expect("game");
        let tiers = crate::boss_logic::load(&root);
        g.end_round = g.end_round.max(140);
        g.boss_game = Some(BossGame { family: family.clone(), elite, spawn_rounds: vec![40, 60, 80, 100, 120], tiers: std::sync::Arc::new(tiers),
            curves: std::sync::Arc::new(crate::boss_logic::load_curves(&root)), minions: std::sync::Arc::new(crate::boss_logic::load_minions(&root)), ..Default::default() });
        replica.start = Some(Box::new(g.clone()));
        let start_game = g.clone();
        g.round = g.round.max(38);
        let slots = [0u8, 1];
        let want = Want { paragons: true, powers: true, instas: true, knowledge: true };
        let mut rng = Rng(seed.wrapping_mul(0xD1B54A32D192ED03) | 1);
        let mut sequence = [0u64; 2];
        let mut copies: Vec<(u64, Game, Replica)> = Vec::new();
        // PROBE_CONTROL=1: the copy keeps the game as it is (a clone) and loads only the replica: if that differs too,
        // the fault is this test's, not the saved state's.
        let control = env("PROBE_CONTROL", 0) != 0;
        // PROBE_CHAIN=1, a host change: the next state is saved from the newest loaded game (the guest that took over, which
        // had loaded one itself) and the old host is told it was away and back. PROBE_STALE=1: the receiver still
        // holds its own game of `every` frames before (a dropped player coming back), not a fresh one.
        let (chain, stale) = (env("PROBE_CHAIN", 0) != 0, env("PROBE_STALE", 0) != 0);
        let mut before: Option<Game> = None;
        let full: u64 = env("PROBE_FULL", 0);
        // PROBE_CADENCE=N: the loaded copy draws only every Nth frame.
        let cadence: u64 = env("PROBE_CADENCE", 1);
        for number in 1..=frames {
            let mut actions = Vec::new();
            if chain && (number % every == 1 || number % every == 40) && number > every {
                let who = ((number / every) % 2) as u8;
                sequence[1 - who as usize] += 1;
                actions.push(Input { slot: 1 - who, sequence: sequence[1 - who as usize], action: Action::Away { slot: who, away: number % every == 1 } });
            }
            for slot in slots {
                if rng.below(100) >= 25 {
                    continue;
                }
                let action = if number % 200 == 2 { Some(Action::StartRound) } else { pick(&mut rng, &mut g, &replica, slot, &slots, want) };
                if let Some(action) = action {
                    sequence[slot as usize] += 1;
                    actions.push(Input { slot, sequence: sequence[slot as usize], action });
                }
            }
            if number % 100 == 1 {
                if let Some(w) = &mut g.coop_wallets {
                    for c in &mut w.balances {
                        *c = c.max(3_000_000.0);
                    }
                }
                for (_, copy, _) in &mut copies {
                    if let Some(w) = &mut copy.coop_wallets {
                        for c in &mut w.balances {
                            *c = c.max(3_000_000.0);
                        }
                    }
                    copy.lives = copy.lives.max(1000.0);
                }
                g.lives = g.lives.max(1000.0);
            }
            g.coop_restore_cash();
            let frame = Frame { number: replica.frame + 1, actions };
            run(&mut g, &mut replica, &frame, true);
            let digest = replica.digest(&g);
            if env("PROBE_VIEW", 0) != 0 {
                g.coop_project_cash(0);
            }
            let mut i = 0;
            while i < copies.len() {
                let (loaded_at, copy, copy_replica) = &mut copies[i];
                run(copy, copy_replica, &frame, number % cadence == 0);
                // Each player's screen shows its own player's wallet, free towers and discounts between frames.
                if *loaded_at > 0 && env("PROBE_VIEW", 0) != 0 {
                    copy.coop_project_cash(1);
                }
                let differs = copy_replica.digest(copy) != digest;
                // PROBE_FULL=N: every Nth frame the whole saved state too (every field a state carries, not only what
                // the per-frame comparison reads), so that a difference shows before it reaches a bloon.
                if full > 0 && number % full == 0 && !differs {
                    let known = crate::saved_state::known(&replica).expect("known");
                    let (a, b) = (crate::saved_state::bytes(&g, &replica, &known).expect("bytes"), crate::saved_state::bytes(copy, copy_replica, &known).expect("bytes"));
                    if a != b {
                        let at = a.iter().zip(&b).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
                        let mut differing = a.iter().zip(&b).filter(|(x, y)| x != y).count();
                        differing += a.len().abs_diff(b.len());
                        let mut names = rrbtd6_snap::differences(&g, &*copy, &known, &known);
                        names.extend(rrbtd6_snap::differences(&replica, &*copy_replica, &known, &known).into_iter().map(|n| format!("replica.{n}")));
                        println!("FULL seed {seed}: loaded at frame {loaded_at}, states differ at frame {number}: byte {at} of {} / {}, {differing} differ: {}", a.len(), b.len(), names.join(", "));
                    }
                }
                if differs {
                    faults += 1;
                    println!("FAULT seed {seed}: loaded at frame {loaded_at}, differs at frame {number} ({} later), round {}: {}", number - *loaded_at, g.round, first_difference(&g, copy));
                }
                if differs || number - *loaded_at >= follow {
                    copies.remove(i);
                } else {
                    i += 1;
                }
            }
            if number % every == 0 && number < frames {
                let (from, from_replica) = match copies.last() {
                    Some((_, copy, copy_replica)) if chain => (copy, copy_replica),
                    _ => (&g, &replica),
                };
                let known = crate::saved_state::known(from_replica).expect("known");
                let data = crate::saved_state::save(from, from_replica, &known).expect("save");
                let at = from_replica.frame;
                // (The other player's own game as it began: what a load keeps of it, the Powers among it, comes from here.)
                let (mut copy, mut copy_replica) = (start_game.clone(), crate::coop_soak::build_game(&root, &setup, 1).expect("game").1);
                copy_replica.start = Some(Box::new(start_game.clone()));
                if stale && let Some(old) = &before {
                    copy = old.clone();
                }
                before = Some(g.clone());
                let mut states = States::default();
                assert!(states.load(&mut copy, &mut copy_replica, at, &data), "seed {seed} frame {number}: the state doesn't load");
                loads += 1;
                if control {
                    copy = g.clone();
                }
                if copy_replica.digest(&copy) != digest {
                    faults += 1;
                    println!("FAULT seed {seed}: loads differently at frame {number}: {}", first_difference(&g, &copy));
                } else {
                    copies.push((number, copy, copy_replica));
                }
            }
        }
        let boss = g.boss_game.as_ref().map(|b| (b.family.clone(), b.elite, b.times));
        println!("seed {seed}: round {} towers {} loads so far {loads}, faults {faults}; boss (frames each tier was out) {boss:?}", g.round, g.towers.len());
    }
    println!("DONE {family} elite={elite}: {loads} loads, {faults} faults");
}
