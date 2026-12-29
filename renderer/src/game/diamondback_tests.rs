//! The Diamondback boss (game/diamondback.rs) on the game's own data: ../local_extracted, or the
//! folder RRBTD6_DIAMOND_DATA names. Without its tiers (no data, or an older extraction) they pass
//! without testing anything.
use super::*;

fn fresh(elite: bool, tier: usize) -> Option<Game> {
    let root = std::env::var("RRBTD6_DIAMOND_DATA").map(std::path::PathBuf::from).unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").into());
    let tiers = crate::boss_logic::load(&root);
    if !tiers.contains_key("Diamondback1") {
        eprintln!("no Diamondback in {}: skipped", root.display());
        return None;
    }
    let d: crate::data::GameData = serde_json::from_str(&std::fs::read_to_string(root.join("game/game.json")).ok()?).unwrap();
    let mut g = Game::new(d);
    g.cash = 1e9;
    g.lives = 1e6;
    g.freeplay_seed = 7;
    // (Round 3 as the tier's round: a few bloons only.)
    let mut spawn_rounds = vec![200, 201, 202, 203, 204];
    spawn_rounds[tier - 1] = 2;
    spawn_rounds[..tier - 1].fill(-1);
    g.boss_game = Some(BossGame {
        family: "Diamondback".into(),
        elite,
        spawn_rounds,
        tiers: std::sync::Arc::new(tiers),
        curves: std::sync::Arc::new(crate::boss_logic::load_curves(&root)),
        minions: std::sync::Arc::new(crate::boss_logic::load_minions(&root)),
        ..Default::default()
    });
    g.round = 2;
    Some(g)
}

fn game(elite: bool, tier: usize) -> Option<Game> {
    let mut g = fresh(elite, tier)?;
    g.start_round();
    g.step();
    Some(g)
}

fn core(g: &Game) -> Option<usize> {
    let id = g.boss_game.as_ref()?.current?.0;
    g.bloons.iter().position(|b| b.id == id)
}

/// The live snake's bloons, head first.
fn snake(g: &Game) -> Vec<usize> {
    let d = &g.boss_game.as_ref().unwrap().diamond;
    d.all.iter().map(|&s| g.bloons.iter().position(|b| b.id == d.segs[s].id).unwrap()).collect()
}

fn steps(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.step();
    }
}

/// Hits the `n`th bloon of the snake.
fn hit(g: &mut Game, n: usize, dmg: i32) {
    let i = snake(g)[n];
    g.damage(i, dmg, &mut Vec::new());
}

/// Past the entrance.
fn entered(elite: bool, tier: usize) -> Option<Game> {
    let mut g = game(elite, tier)?;
    steps(&mut g, 425);
    Some(g)
}

#[test]
fn spawns_at_every_tier() {
    for elite in [false, true] {
        for tier in 1..=5 {
            let Some(mut g) = game(elite, tier) else { return };
            let c = core(&g).expect("the core");
            let t = g.boss_game.as_ref().unwrap().tier.clone().unwrap();
            assert_eq!((t.tier as usize, t.elite, g.bloons[c].hp), (tier, elite, t.health));
            let s = snake(&g);
            assert_eq!(s.len(), if elite { 9 } else { 7 });
            let name = |i: usize| g.names[g.bloons[i].kind].clone();
            let e = if elite { "Elite" } else { "" };
            assert_eq!(name(s[0]), format!("DiamondbackHead{e}{tier}"));
            assert_eq!(name(s[1]), format!("DiamondbackMiddle{e}{tier}"));
            assert_eq!(name(*s.last().unwrap()), format!("DiamondbackTail{e}{tier}"));
            assert_eq!(g.diamond_shield(), Some(((t.health as f32 * 0.1) as i32, (t.health as f32 * 0.1) as i32)));
            // Seven seconds still and unhurt.
            let at = g.bloons[c].dist;
            hit(&mut g, 0, 50);
            steps(&mut g, 418);
            hit(&mut g, 1, 50);
            let c = core(&g).unwrap();
            assert_eq!((g.bloons[c].dist, g.bloons[c].hp), (at, t.health));
            assert!(g.bloons[c].boss_off && snake(&g).iter().all(|&i| g.bloons[i].boss_off));
            steps(&mut g, 6);
            let c = core(&g).unwrap();
            assert!(g.bloons[c].dist > at && !g.bloons[c].boss_off && snake(&g).iter().all(|&i| !g.bloons[i].boss_off));
        }
    }
}

#[test]
fn segments_follow_the_core() {
    let Some(mut g) = entered(false, 1) else { return };
    let before = g.bloons[core(&g).unwrap()].dist;
    // (Speed 2: 1/30 a frame, x 1.1 on Medium.)
    steps(&mut g, 4000);
    let c = core(&g).unwrap();
    let d = g.bloons[c].dist;
    assert!((d - before - 4000.0 / 30.0 * 1.1).abs() < 0.1, "{before} {d}");
    for (n, &i) in snake(&g).iter().enumerate() {
        let want = d - n as f32 * 22.0 - if n > 0 { 10.0 } else { 0.0 };
        let enter = g.track_ends[0].0.unwrap() - 37.5;
        assert_eq!(g.bloons[i].dist, want.max(enter), "{n}");
        assert_eq!(g.bloons[i].pos, g.tracks[0].bloon_pos(g.bloons[i].dist));
        assert_eq!(g.bloons[i].hp, 999_999_999);
    }
}

#[test]
fn damage_goes_to_the_core_and_spits_bloons() {
    let Some(mut g) = entered(false, 1) else { return };
    let c = core(&g).unwrap();
    // The core itself takes nothing.
    g.damage(c, 100, &mut Vec::new());
    hit(&mut g, 0, 150);
    hit(&mut g, 2, 250);
    let queued = |g: &Game| g.boss_game.as_ref().unwrap().spawn_times.len();
    // 1% of 20000 is 200: the middle spits once (1 Zebra, 9 Blues, 3 Yellows), the head not yet.
    assert_eq!(queued(&g), 13);
    g.step();
    assert_eq!(g.bloons[core(&g).unwrap()].hp, 20000 - 400);
    hit(&mut g, 0, 50);
    assert!(queued(&g) >= 13 + 10);
    let made = g.bloons.len();
    steps(&mut g, 60);
    assert!(g.bloons.len() > made && queued(&g) < 13);
}

#[test]
fn the_tail_shield_breaks_and_comes_back() {
    let Some(mut g) = entered(false, 1) else { return };
    let last = snake(&g).len() - 1;
    hit(&mut g, last, 1500);
    assert_eq!(g.diamond_shield(), Some((500, 2000)));
    // The excess is lost; from then on every segment's damage counts twice.
    hit(&mut g, last, 900);
    assert_eq!(g.diamond_shield(), Some((0, 2000)));
    g.step();
    let at = g.bloons[core(&g).unwrap()].dist;
    assert_eq!(g.bloons[core(&g).unwrap()].hp, 20000);
    hit(&mut g, last, 100);
    hit(&mut g, 0, 50);
    g.step();
    assert_eq!(g.bloons[core(&g).unwrap()].hp, 20000 - 300);
    // It stands still for 12 s.
    steps(&mut g, 700);
    assert_eq!(g.bloons[core(&g).unwrap()].dist, at);
    steps(&mut g, 40);
    assert!(g.bloons[core(&g).unwrap()].dist > at);
    // 60 s after the break.
    steps(&mut g, 3600 - 742 - 1);
    assert_eq!(g.diamond_shield(), Some((0, 2000)));
    steps(&mut g, 3);
    assert_eq!(g.diamond_shield(), Some((2000, 2000)));
    hit(&mut g, 0, 50);
    g.step();
    assert_eq!(g.bloons[core(&g).unwrap()].hp, 20000 - 350);
}

#[test]
fn a_skull_takes_a_middle_and_the_last_hit_the_snake() {
    for elite in [false, true] {
        let Some(mut g) = entered(elite, 1) else { return };
        let max = g.bloons[core(&g).unwrap()].hp;
        let n = if elite { 8 } else { 6 };
        for k in 1..n {
            let (len, rear) = { let s = snake(&g); (s.len(), g.bloons[s[s.len() - 2]].id) };
            assert_eq!(len, n + 2 - k);
            hit(&mut g, 0, max);
            g.step();
            // No falling through a skull.
            let hp = g.bloons[core(&g).unwrap()].hp;
            assert_eq!(hp, (max as f32 * ((n - k) as f32 / n as f32)) as i32, "skull {k}");
            assert_eq!(snake(&g).len(), len - 1);
            // The rearmost middle dies for 5 s.
            assert!(g.bloons.iter().any(|b| b.id == rear && b.hp == 0));
            // 3 s without damage.
            hit(&mut g, 0, 100);
            steps(&mut g, 178);
            hit(&mut g, 0, 100);
            g.step();
            assert_eq!(g.bloons[core(&g).unwrap()].hp, hp);
            steps(&mut g, 2);
            assert_eq!(g.diamond_shield().map(|s| s.0 == s.1), Some(true));
            hit(&mut g, 0, 100);
            g.step();
            assert_eq!(g.bloons[core(&g).unwrap()].hp, hp - 100);
            steps(&mut g, 120);
            assert!(!g.bloons.iter().any(|b| b.id == rear));
        }
        assert_eq!(snake(&g).len(), 2);
        let ids: Vec<u64> = snake(&g).iter().map(|&i| g.bloons[i].id).collect();
        hit(&mut g, 0, max);
        g.step();
        assert_eq!(g.bloons[core(&g).unwrap()].hp, 0);
        steps(&mut g, 298);
        assert!(ids.iter().all(|id| g.bloons.iter().any(|b| b.id == *id && b.hp == 0)));
        steps(&mut g, 4);
        assert!(core(&g).is_none() && !g.bloons.iter().any(|b| ids.contains(&b.id)));
    }
}

#[test]
fn diamond_bloons_take_one_a_hit() {
    let Some(mut g) = entered(true, 1) else { return };
    let k = g.by_name["DiamondbackDiamondBloonElite1"];
    assert_eq!(g.boss_pierce_add(k), Some(4.0));
    let id = g.spawn_on(k, 300.0, 0);
    let i = g.bloons.iter().position(|b| b.id == id).unwrap();
    g.damage(i, 1000, &mut Vec::new());
    assert_eq!(g.bloons[i].hp, 49);
    assert_eq!(g.rbe[k], 214.0);
}

/// Dart Monkeys and a Super Monkey against it, hits, skulls and all: the same twice.
#[test]
fn two_runs_agree() {
    let run = |elite: bool| -> Option<Vec<[u8; 32]>> {
        let mut g = game(elite, 1)?;
        let def = g.tower_defs.iter().position(|(n, _)| n == "SuperMonkey").unwrap();
        for k in 0..4 {
            super::tests_support::place_near(&mut g, def, 220.0 + 40.0 * k as f32);
        }
        let mut out = Vec::new();
        for s in 0..6000 {
            g.step();
            if s % 700 == 699 && core(&g).is_some() {
                hit(&mut g, s / 700 % 2, 2500);
            }
            if s % 50 == 0 {
                out.push(g.coop_digest());
            }
        }
        let hp = core(&g).map_or(0, |c| g.bloons[c].hp);
        assert!(hp < g.boss_game.as_ref().unwrap().tier.as_ref().unwrap().health, "hit");
        Some(out)
    };
    for elite in [false, true] {
        let Some(a) = run(elite) else { return };
        assert_eq!(a, run(elite).unwrap());
    }
}

/// Saved and loaded, whole, with a broken tail and after a skull: the snake is made again
/// (DiamondbackBehavior.LateSetSaveMetaData) and goes on as the one played on.
#[test]
fn a_saved_snake_goes_on_after_loading() {
    for case in 0..3 {
        let Some(mut a) = entered(false, 1) else { return };
        if case == 1 {
            let n = snake(&a).len() - 1;
            let shield = a.boss_game.as_ref().unwrap().diamond.shield;
            hit(&mut a, n, shield + 1);
            steps(&mut a, 60);
            assert!(a.boss_game.as_ref().unwrap().armour.is_empty());
        }
        if case == 2 {
            let count = snake(&a).len();
            for _ in 0..4000 {
                hit(&mut a, 0, 1000);
                steps(&mut a, 1);
                if snake(&a).len() < count {
                    break;
                }
            }
            assert!(snake(&a).len() < count, "a skull");
        }
        let s = crate::saved_games::snapshot(&a, "fixture", "", None, "fixture");
        let s = crate::saved_games::parse(&serde_json::to_vec(&s).unwrap()).unwrap();
        let mut b = fresh(false, 1).unwrap();
        crate::saved_games::restore(&mut b, &s).unwrap();
        let look = |g: &Game| {
            let c = &g.bloons[core(g).unwrap()];
            let d = &g.boss_game.as_ref().unwrap().diamond;
            (c.hp, c.dist, snake(g).len(), d.broken_at, d.until, d.damage_mult, g.boss_game.as_ref().unwrap().armour.iter().map(|a| a.hp).collect::<Vec<_>>())
        };
        assert_eq!(look(&a), look(&b), "case {case}");
        assert!(s.bloons.iter().all(|b| !b.model.contains("Diamondback") || b.model.starts_with("Diamondback1")), "no segment is saved");
        for f in 0..600 {
            hit(&mut a, 0, 20);
            hit(&mut b, 0, 20);
            steps(&mut a, 1);
            steps(&mut b, 1);
            // (The broken tail's pause starts again on load.)
            let (x, y) = (look(&a), look(&b));
            if case == 1 {
                assert_eq!((x.0, x.2, x.3, x.6), (y.0, y.2, y.3, y.6), "case {case} frame {f}");
            } else {
                assert_eq!(x, y, "case {case} frame {f}");
            }
        }
    }
}

/// What the segments' Animators, the effects and the bars are told.
#[test]
fn the_display_hears_what_happens() {
    let Some(mut g) = game(false, 1) else { return };
    let look = |g: &Game, n: usize| {
        let (cues, state) = g.diamond_look(g.bloons[snake(g)[n]].id).unwrap();
        (cues.iter().map(|c| c.1.clone()).collect::<Vec<_>>(), state)
    };
    let last = snake(&g).len() - 1;
    assert_eq!(look(&g, 0), (vec!["Placement".to_string()], 0));
    assert_eq!(look(&g, last).0, ["Placement", "TailFortified1"]);
    assert!(g.place_fx.iter().any(|f| f.1 == "DiamondbackPlaceVFX"), "{:?}", g.place_fx);
    assert!(g.diamond_traverse().is_none());
    steps(&mut g, 425);
    // Half the shield: the third stage. (Its triggers are dropped after 20 s.)
    hit(&mut g, last, 1000);
    g.step();
    assert_eq!(look(&g, last).0.last().unwrap(), "TailFortified2");
    hit(&mut g, last, 1000);
    g.step();
    assert!((0..=last).all(|n| look(&g, n).0.contains(&"TailShieldBroken".to_string())));
    // Below the first skull: a middle dies, the repair effect goes from head to tail for 3 s.
    hit(&mut g, 0, 2500);
    g.step();
    let (_, fx, at) = g.diamond_traverse().unwrap();
    assert_eq!(fx, "DiamondbackRepairFx");
    let s = snake(&g);
    let near = |g: &Game, p: [f32; 2], i: usize| (p[0] - g.bloons[i].pos[0]).hypot(p[1] - g.bloons[i].pos[1]);
    assert!(near(&g, at, s[0]) < 5.0, "{at:?} {:?}", g.bloons[s[0]].pos);
    assert_eq!(look(&g, 0).1, ((1.0 - g.bloons[core(&g).unwrap()].hp as f32 / 20000.0) * 5.0) as i32);
    assert!(g.boss_game.as_ref().unwrap().diamond.segs.iter().any(|s| s.death_end > 0 && s.cues.last().unwrap().1 == "Die"));
    steps(&mut g, 200);
    assert!(g.diamond_traverse().is_none());
}
