//! What a save keeps of a Single Out waiting to fire, Pet Rabbits on their way together, the Rare Quincy action figure and the two
//! projectiles that are saved as they move (P-SAVESINGLEOUT, P-SAVERABBITS, P-SAVEFIGURE, P-SAVEZOMBIES, P-SAVEKINETIC), and what an
//! item's tower sells for (P-ITEMWORTH, P-FIGUREWORTH, P-FIGUREEARNED).
use super::button_tests::tower;
use super::tests_support::game;
use super::*;
use crate::saved_games::{restore, snapshot, Save};

fn save(g: &Game) -> Save {
    serde_json::from_slice(&serde_json::to_vec(&snapshot(g, "test", "Medium", None, "fp")).unwrap()).unwrap()
}

fn load(s: &Save) -> Game {
    let mut g = game();
    g.cash = 1e9;
    restore(&mut g, s).unwrap();
    g
}

fn rich() -> Game {
    let mut g = game();
    g.cash = 1e9;
    g
}

fn at(g: &Game, id: u64) -> usize {
    g.towers.iter().position(|t| t.id == id).unwrap_or_else(|| panic!("tower {id} is gone"))
}

/// A Geraldo of level 20 with his whole shop.
fn geraldo(g: &mut Game) -> usize {
    let t = tower(g, "Geraldo", [1, 0, 0]);
    g.add_hero_xp(t, 1e9);
    assert_eq!(g.towers[t].tiers[0], 20);
    t
}

fn item(g: &Game, name: &str) -> usize {
    g.geraldo_items().iter().position(|i| i.name == name).unwrap()
}

/// Item `name` put down somewhere it goes: its tower's id.
fn put(g: &mut Game, name: &str) -> u64 {
    let (i, id) = (item(g, name), g.next_id);
    g.cash = 1e9;
    for k in 0..3000 {
        let p = [(k % 60) as f32 * 7.0 - 200.0, (k / 60) as f32 * 5.0 - 110.0];
        g.ensure_stock();
        let slot = g.stock_slot();
        g.geraldo_stock[slot][i].qty = 1;
        if g.use_item(i, p) && g.towers.iter().any(|t| t.id == id) {
            return id;
        }
    }
    panic!("no spot for {name}");
}

/// TowerManager.CreateTower 58.2 @0x180e1f3d0, TransformSellAmount @0x180e258f0: what an item's tower is worth and sells for.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn an_items_tower_sells_for_its_share() {
    let mut g = rich();
    geraldo(&mut g);
    for (name, worth) in [("ShootyTurret", 250.0), ("ParagonPowerTotem", 26000.0), ("CreepyIdol", 0.0), ("GenieBottle", 0.0)] {
        let id = put(&mut g, name);
        let t = at(&g, id);
        assert_eq!(g.towers[t].invested, worth, "{name}");
        assert_eq!(g.sale_value(t), (worth as f32 * 0.7f32).ceil() as f64, "{name}");
        let cash = g.cash;
        g.sell(t);
        assert_eq!(g.cash - cash, (worth as f32 * 0.7f32).ceil() as f64, "{name}");
    }
}

/// IncreaseTowerWorthOverRoundsModel.GetWorthMultiplier 58.2 @0x1815732d0, IncreaseTowerWorthOverRounds.OnSold @0x18105ef40: the figure
/// is worth 10% more each round to round 30, then 5% to round 80, then 2%; what it brings over its price, its Geraldo earned.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn the_action_figure_grows_in_worth() {
    let mut g = rich();
    let ger = geraldo(&mut g);
    let gid = g.towers[ger].id;
    let id = put(&mut g, "RareQuincyActionFigure");
    let start = { let (s, i) = (g.stock_slot(), item(&g, "RareQuincyActionFigure")); g.geraldo_save()[s].stock[i].2.max(0) };
    let price = g.figure_price[&id];
    assert_eq!((g.towers[at(&g, id)].invested, price), (650.0, 650));
    let first = g.round as i32;
    assert_eq!(start, first, "his stock began as he was placed");
    assert_eq!(g.sale_value(at(&g, id)), (650.0f32 * 0.95).ceil() as f64);
    let share = |r: i32| {
        let a = 1.1f64.powi((r.min(30) - first).max(0));
        let b = 1.05f64.powi((r.min(80) - 30.max(first)).max(0));
        a * b * 1.02f64.powi((r - 80).max(0))
    };
    for r in [first + 5, 30, 41, 80, 95] {
        g.round = r as _;
        let (got, want) = (g.sale_value(at(&g, id)), 650.0 * 0.95 * share(r));
        assert!((got - want).abs() < 1.5, "round {r}: {got}, not {want}");
    }
    // Kept by a save, its price too.
    let sale = g.sale_value(at(&g, id));
    let mut g = load(&save(&g));
    assert_eq!((g.sale_value(at(&g, id)), g.figure_price[&id]), (sale, price));
    let (cash, earned) = (g.cash, g.towers[at(&g, gid)].cash_earned);
    g.sell(at(&g, id));
    assert_eq!(g.cash - cash, sale);
    assert_eq!(g.towers[at(&g, gid)].cash_earned - earned, sale - price as f64);
}

/// PetRabbitMerge.GetSaveMetaData 58.2 @0x1810a7660, SetSaveMetaData @0x1810a7fd0.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn rabbits_on_their_way_together_go_on() {
    let mut g = rich();
    geraldo(&mut g);
    let ids: Vec<u64> = (0..4).map(|_| put(&mut g, "PetRabbit")).collect();
    let waits = |g: &Game| g.towers.iter().enumerate().find_map(|(t, o)| Some((o.id, g.rabbits_save(t)?)));
    let mut steps = 0;
    while waits(&g).is_none() {
        g.step();
        steps += 1;
        assert!(steps < 120, "the four never met");
    }
    let (to, others) = waits(&g).unwrap();
    assert_eq!((to, others.len()), (ids[3], 3), "they hop to the newest");
    let mut back = load(&save(&g));
    let (to2, mut others2) = waits(&back).expect("no longer on their way");
    others2.sort();
    let mut sorted = others.clone();
    sorted.sort();
    assert_eq!((to2, others2), (to, sorted));
    let spot = back.towers[at(&back, to)].pos;
    for _ in 0..1200 {
        back.step();
    }
    assert!(ids.iter().all(|&i| back.towers.iter().all(|t| t.id != i)));
    let were: Vec<_> = back.towers.iter().filter(|t| t.were.is_some()).collect();
    assert_eq!((were.len(), were[0].pos), (1, spot));
}

/// SniperParagonAbilityWeaponBehavior.GetSaveMetaData 58.2 @0x180fb6bb0, SetSaveMetaData @0x180fb7cb0.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_single_out_that_waits_keeps_its_charge() {
    let mut g = rich();
    let t = tower(&mut g, "SniperMonkey", [5, 0, 0]);
    let p = g.tower_tiers[g.towers[t].def].as_ref().unwrap().paragon.clone().unwrap();
    g.make_paragon(t, &p, 1, 0, 0.0);
    let Some(a) = p.tier.abilities.iter().find(|a| a.activate.iter().any(|x| x.until_attacks > 0)).cloned() else { return };
    let (id, now) = (g.towers[t].id, g.sim_elapsed as i64);
    let on = crate::game::paragon_abilities::ParagonSave { degree: 1, single_out: true, ..Default::default() };
    g.paragon_restore_late(t, &on);
    assert!(a.activate[0].attacks[0].weapons.iter().any(|w| w.single_out.is_some()));
    let charged = |since: i64, damage: i32, firing: bool| paragon_abilities::SingleOutState { since, damage, charging: !firing, firing, aim: None };
    // Under way: a new charge.
    g.towers[t].pab.single_out = Some(charged(now - 90, 262_500, false));
    let back = load(&save(&g));
    let o = at(&back, id);
    assert!(back.towers[o].temp.iter().any(|x| x.until) && back.towers[o].pab.single_out.is_none());
    // Over, no bloon to fire at: the damage and the time are kept, and it charges on.
    g.towers[t].pab.single_out = Some(charged(now - 200, 375_000, true));
    let mut back = load(&save(&g));
    let o = at(&back, id);
    let s = back.towers[o].pab.single_out.expect("the charge is lost");
    assert_eq!((back.sim_elapsed as i64 - s.since, s.damage, s.charging, s.firing), (200, 375_000, true, false));
    back.step();
    let s = back.towers[at(&back, id)].pab.single_out.unwrap();
    assert!(s.damage > 375_000 && !s.charging, "past its least time and without a Target the charge ends");
}

/// TravelAlongPath.GetSaveMetaData 58.2 @0x18101b3c0, SetSaveMetaData @0x18101b9a0.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn phoenix_rebirths_blimps_go_on_along_the_track() {
    let mut g = rich();
    let t = tower(&mut g, "WizardMonkey", [5, 0, 0]);
    let p = g.tower_tiers[g.towers[t].def].as_ref().unwrap().paragon.clone().unwrap();
    g.make_paragon(t, &p, 1, 0, 0.0);
    let id = g.towers[t].id;
    let zomg = p.tier.abilities.iter().find_map(|a| a.rebirth.as_ref()).unwrap().zomg.clone();
    let bfb = zomg.on_exhaust[0].projectile.clone();
    for (k, spec) in [&zomg, &bfb].into_iter().enumerate() {
        let d = 300.0 + 40.0 * k as f32;
        let start = g.projectiles.len();
        let q = g.track.pos(d);
        g.emit(&Origin::Tower, q, 0.0, &Game::single_emission(), spec, None, [5, 0, 0], id);
        for pr in &mut g.projectiles[start..] {
            (pr.on_track, pr.track_off, pr.frames_left, pr.orphan) = (Some((0, d)), [0.0; 2], 400.0, true);
        }
    }
    let kept = |g: &Game| g.projectiles.iter().filter(|p| p.on_track.is_some()).map(|p| (p.spec.pid.clone(), p.on_track, p.pierce, p.frames_left, p.owner)).collect::<Vec<_>>();
    let was = kept(&g);
    assert_eq!(was.len(), 2);
    let mut back = load(&save(&g));
    assert_eq!(kept(&back), was);
    for _ in 0..30 {
        back.step();
    }
    let step = zomg.track_travel.as_ref().unwrap().speed_frames() * if zomg.track_travel.as_ref().unwrap().reverse { -1.0 } else { 1.0 };
    let now = back.projectiles.iter().find(|p| p.spec.pid == "ZombieZOMGProjectile").unwrap().on_track.unwrap();
    assert!((now.1 - (300.0 + 30.0 * step)).abs() < 0.01, "{now:?}");
}

/// KineticChargeProjectile.GetSaveMetaData 58.2 @0x180feabb0, LateSetSaveMetaData @0x180feb2a0.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_kinetic_charge_is_kept_as_it_flies() {
    let mut g = rich();
    let t = tower(&mut g, "Rosalia", [1, 0, 0]);
    while g.towers[t].tiers[0] < 10 {
        g.add_hero_xp(t, 5000.0);
    }
    let id = g.towers[t].id;
    let spec = g.tier(t).unwrap().abilities.iter().flat_map(|a| &a.activate).flat_map(|a| &a.attacks).flat_map(|a| &a.weapons).map(|w| w.projectile.clone()).find(|p| p.kinetic.is_some()).unwrap();
    let q = g.towers[t].pos;
    g.emit(&Origin::Tower, q, 0.0, &Game::single_emission(), &spec, None, [10, 0, 0], id);
    for _ in 0..5 {
        g.step();
    }
    let charge = |g: &Game| g.projectiles.iter().position(|p| p.kc.is_some());
    let p = charge(&g).unwrap();
    let was = g.kinetic_save(g.projectiles[p].kc.as_ref().unwrap());
    let here = g.projectiles[p].pos;
    // Deploying: to the same spot, as far along, and nothing drawn for it.
    let mut back = load(&save(&g));
    let b = charge(&back).expect("the charge is lost");
    assert_eq!(back.kinetic_save(back.projectiles[b].kc.as_ref().unwrap()), was);
    assert_eq!(back.projectiles[b].pos, here);
    let frames = spec.kinetic.as_ref().unwrap().deploy_frames;
    for _ in 0..frames {
        back.step();
    }
    let end = back.projectiles[charge(&back).unwrap()].pos;
    assert!((end[0] - was.to[0]).dhypot(end[1] - was.to[1]) < 0.01, "{end:?}, not {:?}", was.to);
    // On its way to a bloon the save hasn't got: to (0, 0).
    g.projectiles[p].kc.as_mut().unwrap().fly_to(Some(999_999));
    let mut back = load(&save(&g));
    let (b, from) = (charge(&back).unwrap(), here);
    back.step();
    let on = back.projectiles[b].pos;
    assert!(on[0].dhypot(on[1]) < from[0].dhypot(from[1]), "{from:?} -> {on:?}");
    for _ in 0..600 {
        back.step();
    }
    assert!(charge(&back).is_none(), "it explodes there");
}
