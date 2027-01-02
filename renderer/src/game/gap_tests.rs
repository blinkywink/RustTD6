//! Rules that were missing until 2026-12-28 (docs/dev/NOT_BUILT.md; Three Mines Around's ore and Mushroom Grotto's fifth mushroom:
//! map_logic.rs): Silas levels 8 and 13, Ancient Portal's hero zone, Monkey Knowledge on the Powers' towers.
use super::*;
use serde_json::{json, Value};

fn game_with(change: impl FnOnce(&mut Value)) -> Game {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).expect("game.json");
    let mut j: Value = serde_json::from_str(&text).unwrap();
    change(&mut j);
    let mut d: crate::data::GameData = serde_json::from_value(j).unwrap();
    d.mode = String::new();
    let mut g = Game::new(d);
    g.cash = 1e9;
    g.sandbox = true;
    g
}

fn def(g: &Game, id: &str) -> usize {
    g.tower_defs.iter().position(|d| d.0 == id).unwrap()
}

fn put(g: &mut Game, id: &str, tiers: [u8; 3]) -> usize {
    let d = def(g, id);
    let t = (1..20).find_map(|k| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tests_support::place_near(g, d, 60.0 * k as f32))).ok()).unwrap();
    g.towers[t].tiers = tiers;
    t
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
// ScaleHeroXpWithTowerCount.TransformXp @0x1810bbec0: (percent / 100 x counted towers + 1) x XP, max % at most.
fn silas_earns_more_by_his_ice_monkeys() {
    let mut g = game_with(|j| j["tower_tiers"]["DartMonkey"]["tiers"]["000"]["xp_by_towers"] = json!({"towers": "IceMonkey,Skywarden", "tier": 3, "percent": 5, "max": 50}));
    let silas = put(&mut g, "DartMonkey", [0, 0, 0]);
    assert_eq!(g.hero_xp_by_towers(silas, 100.0), 100.0);
    put(&mut g, "IceMonkey", [2, 0, 0]);
    assert_eq!(g.hero_xp_by_towers(silas, 100.0), 100.0, "below tier 3");
    put(&mut g, "IceMonkey", [0, 3, 0]);
    let ice = put(&mut g, "IceMonkey", [0, 0, 4]);
    assert_eq!(g.hero_xp_by_towers(silas, 100.0), (5.0f32 / 100.0 * 2.0 + 1.0) * 100.0);
    for k in 0..12 {
        let mut t = g.towers[ice].clone();
        t.id = 1_000_000 + k;
        g.towers.push(t);
    }
    assert_eq!(g.hero_xp_by_towers(silas, 100.0), 150.0, "50 % at most");
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn silas_allows_a_fourth_tier_five_ice_monkey() {
    let mut g = game_with(|j| j["tower_tiers"]["DartMonkey"]["tiers"]["000"]["ice_tier5"] = json!(true));
    let ice = put(&mut g, "IceMonkey", [4, 0, 0]);
    put(&mut g, "IceMonkey", [5, 0, 0]);
    assert!(g.tier5_locked(ice, 0) && !g.tier5_locked(ice, 1));
    put(&mut g, "DartMonkey", [0, 0, 0]);
    assert!(!g.tier5_locked(ice, 0), "a second of one path");
    put(&mut g, "IceMonkey", [5, 0, 0]);
    put(&mut g, "IceMonkey", [0, 5, 0]);
    assert!(g.tier5_locked(ice, 0) && g.tier5_locked(ice, 1) && !g.tier5_locked(ice, 2), "one path doubled, one each of the others");
    // (The other towers keep one per path.)
    let dart = put(&mut g, "DartMonkey", [4, 0, 0]);
    put(&mut g, "DartMonkey", [5, 0, 0]);
    assert!(g.tier5_locked(dart, 0));
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_hero_zone_gives_a_quarter_more_xp() {
    let mut g = game_with(|j| j["mk_sim"] = json!([]));
    let hero = (0..g.tower_defs.len()).find(|&d| g.hero_def(d).is_some()).unwrap();
    let id = g.tower_defs[hero].0.clone();
    let t = put(&mut g, &id, [1, 0, 0]);
    let gain = |g: &mut Game| { let was = g.towers[t].xp; g.add_hero_xp(t, 8.0); g.towers[t].xp - was };
    let plain = gain(&mut g);
    let p = g.towers[t].pos;
    let corner = |x: f32, y: f32| [p[0] + x, p[1] + y];
    g.areas.insert(0, crate::data::Area { id: 77, kind: 0, points: vec![corner(-9.0, -9.0), corner(9.0, -9.0), corner(9.0, 9.0), corner(-9.0, 9.0)], holes: Vec::new(), height: 0.0,
        render_offset: 0.0, blockers: Vec::new(), is_disabled: false, is_blocker: false, is_input_blocking: false, does_not_highlight: false, takes: None,
        buffs: vec![crate::data::AreaBuff { kind: "HeroXp".into(), value: 1.25, sets: 16, id: "Area:Xp".into(), priority: 0 }] });
    let tid = g.towers[t].id;
    g.area_of.insert(tid, 77);
    let more = gain(&mut g) - plain;
    assert!((more - 2.0).abs() < 1e-3, "{plain} {more}");
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn knowledge_reaches_the_powers_towers() {
    let plain = game_with(|j| j["mk_sim"] = json!([]));
    let g = game_with(|j| j["mk_sim"] = json!([{"type": "BananaFarmerModModel", "rangeMultiplier": 1.2000000476837158}, {"type": "AmbushTechModModel"}]));
    let tier = |g: &Game, id: &str| g.tower_tiers[g.power_tower_defs[id]].as_ref().unwrap().tiers["000"].clone();
    for id in ["BananaFarmer", "BananaFarmerPro"] {
        assert_eq!(tier(&g, id).range, tier(&plain, id).range * 1.2, "{id}");
        assert_eq!(tier(&g, id).collect_zone.as_ref().unwrap().attract, tier(&plain, id).collect_zone.as_ref().unwrap().attract * 1.2, "{id}");
    }
    let ambush = |g: &Game| tier(g, "TechBot").abilities.iter().find_map(|a| a.tech_link.as_ref()).unwrap().ambush;
    assert!(!ambush(&plain) && ambush(&g) && tier(&g, "TechBot").tsm_theme == "TechBotAmbushTech");
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn the_temple_question_shows_what_it_would_take() {
    let mut g = game_with(|j| j["mk_sim"] = json!([{"type": "ShowSunTempleSacrificeStatsModModel"}]));
    let t = put(&mut g, "SuperMonkey", [3, 0, 0]);
    assert_eq!(g.temple_amounts(t), Some([0.0; 4]));
    let (dart, village) = (put(&mut g, "DartMonkey", [0, 0, 0]), put(&mut g, "MonkeyVillage", [0, 0, 0]));
    let c = g.towers[t].pos;
    g.towers[dart].pos = [c[0] + 20.0, c[1]];
    g.towers[dart].invested = 900.0;
    // (Beyond the 300's 50, within the temple's 65.)
    g.towers[village].pos = [c[0], c[1] + 60.0];
    g.towers[village].invested = 1200.0;
    assert_eq!(g.temple_amounts(t), Some([900.0, 0.0, 0.0, 0.0]));
    let mut plain = game_with(|j| j["mk_sim"] = json!([]));
    let t = put(&mut plain, "SuperMonkey", [3, 0, 0]);
    assert_eq!(plain.temple_amounts(t), None);
}

/// A hero sold and placed again has no Empowered Heroes any more; its save has to load at that lower level.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_tower_counts_what_it_pops_and_its_sacrifice() {
    let mut g = tests_support::game();
    let t = put(&mut g, "DartMonkey", [0, 0, 0]);
    let id = g.towers[t].id;
    let kind = |g: &Game, tag: &str| g.defs.iter().position(|d| d.tags.iter().any(|x| x == tag)).unwrap();
    let (lead, bad) = (kind(&g, "Lead"), kind(&g, "Bad"));
    g.hit_tower = Some(id);
    g.track_pops(lead, true, 3);
    g.track_pops(bad, false, 1);
    g.hit_tower = None;
    g.track_pops(lead, false, 5);
    let c = TowerCounts { credit: 0, ..g.tower_counts[&id] };
    assert_eq!((c.pops, c.camo, c.lead, c.bad, c.moab), (4, 3, 1, 1, 0));
    let save = crate::saved_games::snapshot(&g, "standin", "", None, "fp");
    let mut loaded = tests_support::game();
    crate::saved_games::restore(&mut loaded, &save).unwrap();
    assert_eq!(loaded.tower_counts[&loaded.towers[0].id], c);
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_second_hero_below_the_free_levels_loads() {
    let knowledge = |j: &mut Value| j["mk_sim"] = json!([{"type": "HeroXpInjectionModModel", "levels": 2, "amount": 0.0}]);
    let mut g = game_with(knowledge);
    g.sandbox = false;
    let hero = (0..g.tower_defs.len()).find(|&d| g.hero_def(d).is_some()).unwrap();
    let id = g.tower_defs[hero].0.clone();
    let t = put(&mut g, &id, [1, 0, 0]);
    g.sell(t);
    let t = put(&mut g, &id, [1, 0, 0]);
    for level in [1, 2] {
        g.towers[t].tiers[0] = level;
        let save = crate::saved_games::snapshot(&g, "standin", "", None, "fp");
        let mut loaded = game_with(knowledge);
        loaded.sandbox = false;
        crate::saved_games::restore(&mut loaded, &save).unwrap();
        assert_eq!(loaded.towers[0].tiers[0], level);
    }
}

/// A round's end takes Etienne past any level, and one that finds a drone too many takes it away: the loop over the towers ran past
/// the end of the shorter list (hunt seeds 276 and 398).
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn etienne_levels_at_a_rounds_end() {
    let mut g = game_with(|_| {});
    let t = put(&mut g, "Etienne", [1, 0, 0]);
    let id = g.towers[t].id;
    let level = |g: &Game| g.towers[g.towers.iter().position(|o| o.id == id).unwrap()].tiers[0];
    for _ in 0..3 {
        g.step();
    }
    let mut more = g.towers.iter().find(|o| o.sub.as_ref().is_some_and(|s| s.parent == id)).expect("his drone").clone();
    more.id = 1_000_000;
    g.towers.push(more);
    let n = g.towers.len();
    // (Round 60 gives 4,110 XP or more each time: every level in some 80 ends.)
    for k in 0..200 {
        g.round = 60;
        g.finish_round();
        if k == 0 {
            assert!(level(&g) > 1 && level(&g) < 7 && g.towers.len() == n - 1, "one drone below level 7");
        }
        g.step();
    }
    assert!(!g.game_over);
    assert_eq!(level(&g), 20);
}

/// Etienne keeps his drones (DroneSupport.count: 1, 2 from level 7, 3 from 11, 4 from 19) through rounds, levels and what lands on them.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn etienne_keeps_his_drones() {
    let mut g = game_with(|_| {});
    let t = put(&mut g, "Etienne", [1, 0, 0]);
    let id = g.towers[t].id;
    let mut seen = Vec::new();
    for _ in 0..120 {
        for k in 0..60 {
            g.step();
            let level = g.towers.iter().find(|o| o.id == id).unwrap().tiers[0];
            let n = g.towers.iter().filter(|o| o.sub.as_ref().is_some_and(|s| s.parent == id && s.spec.name == "Drone")).count();
            if seen.last().is_none_or(|x: &(u8, usize, u8, i32)| (x.0, x.1) != (level, n)) {
                seen.push((level, n, g.round as u8, k));
            }
        }
        g.round = 60;
        g.finish_round();
    }
    let want = |l: u8| match l { 0..=6 => 1, 7..=10 => 2, 11..=18 => 3, _ => 4 };
    assert!(seen.iter().all(|x| x.1 == want(x.0)), "(level, drones, round, step): {seen:?}");
}
