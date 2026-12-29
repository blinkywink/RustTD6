//! The Desperado's bounty hunter toggle (P-BOUNTYHUNTER) and the Sniper Paragon's target mode (P-SNIPERPARAGONTARGET).
use super::tests_support::{game, place_near};
use super::*;

fn def(g: &Game, n: &str) -> usize {
    g.tower_defs.iter().position(|(x, _)| x == n).unwrap()
}

fn kind(g: &Game, id: &str) -> usize {
    g.bloon_kind(id).unwrap_or_else(|| panic!("no bloon {id}"))
}

fn mark(g: &mut Game, id: u64) {
    let e = Effect { mutr: 0, orig: 0, model: 0, kind: EffectKind::Mark { damage_mult: 2.0, cash_mult: 1.0, ign: 0 }, id: "DesperadoMark".into(), frames_left: 1e6, total: 1e6, added: g.sim_elapsed, layers: 999_999, owner: 0, src: 0, distribute: (false, false), keep: true, overlay: "".into(), seq: 0, glue: 0 };
    g.bloons.iter_mut().find(|b| b.id == id).unwrap().effects.push(e);
}

/// The bloon tower `t`'s first weapon throws at next.
fn aims(g: &mut Game, t: usize) -> u64 {
    for w in g.towers[t].weapons.iter_mut() {
        w.aim_id = 0;
    }
    for _ in 0..240 {
        g.step();
        if let Some(w) = g.towers[t].weapons.iter().find(|w| w.aim_id != 0) {
            return w.aim_id;
        }
    }
    0
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn bounty_hunter_takes_the_marked_bloon_first() {
    for mode in [TargetMode::First, TargetMode::Last, TargetMode::Close, TargetMode::Strong] {
        let run = |on: bool| {
            let mut g = game();
            g.sandbox = true;
            let d = def(&g, "Desperado");
            let (b, a) = (place_near(&mut g, d, 300.0), place_near(&mut g, d, 700.0));
            g.towers[b].tiers = [0, 2, 0];
            assert!(!g.can_target_marked(b) && !g.set_marked_prio(b, true), "no x-4-x in the game");
            // (Out of the way: it only lends the others the button.)
            g.towers[a].tiers = [0, 4, 0];
            g.towers[a].pos = [-2000.0, -2000.0];
            assert!(g.can_target_marked(a) && g.can_target_marked(b));
            assert_eq!(g.set_marked_prio(b, on), true);
            g.set_target(b, mode);
            let k = kind(&g, "Ceramic");
            let ids: Vec<u64> = [270.0, 290.0, 310.0].iter().map(|&at| g.spawn_at(k, at, 0, Birth::New)).collect();
            // (What the mode takes without a mark; then the marked one is another.)
            let plain = aims(&mut g, b);
            let other = *ids.iter().find(|i| **i != plain).unwrap();
            mark(&mut g, other);
            let now = aims(&mut g, b);
            (ids.contains(&plain), now == other)
        };
        assert_eq!(run(true), (true, true), "{mode:?} on");
        assert_eq!(run(false), (true, false), "{mode:?} off");
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn bounty_hunter_goes_off_with_the_last_one() {
    let mut g = game();
    g.sandbox = true;
    let (d, dart) = (def(&g, "Desperado"), def(&g, "DartMonkey"));
    let (b, x, a) = (place_near(&mut g, d, 300.0), place_near(&mut g, dart, 500.0), place_near(&mut g, d, 700.0));
    g.towers[a].tiers = [0, 5, 0];
    assert!(g.set_marked_prio(b, true), "any other Desperado, whatever its tiers");
    assert!(!g.set_marked_prio(x, true), "no Dart Monkey");
    g.step();
    assert!(g.towers[b].marked_prio);
    g.sell_forced(a);
    g.step();
    let b = g.towers.iter().position(|t| t.def == d).unwrap();
    assert!(!g.can_target_marked(b) && !g.towers[b].marked_prio);
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn snipers_may_take_the_paragons_target() {
    let mut g = game();
    g.sandbox = true;
    let d = def(&g, "SniperMonkey");
    let (s, p) = (place_near(&mut g, d, 300.0), place_near(&mut g, d, 700.0));
    assert!(!g.target_modes(s).contains(&TargetMode::SniperParagon));
    let tier = g.tower_tiers[d].as_ref().unwrap().paragon.as_ref().unwrap().tier.clone();
    g.towers[p].paragon = Some((1, std::sync::Arc::new(g.paragon_tier(&tier, 1))));
    assert_eq!(g.target_modes(s).last(), Some(&TargetMode::SniperParagon));
    assert!(!g.target_modes(p).contains(&TargetMode::SniperParagon), "not the Paragon itself");
    g.set_target(s, TargetMode::SniperParagon);
    // The Paragon's mode, and its sight of camo; only on this mode.
    let (red, camo) = (kind(&g, "Red"), kind(&g, "CeramicCamo"));
    let lead = g.spawn_at(red, 500.0, 0, Birth::New);
    let back = g.spawn_at(camo, 300.0, 0, Birth::New);
    g.set_target(p, TargetMode::Strong);
    assert!(g.compute_buffs()[s].camo);
    // (It has its targets but doesn't fire: its own shots would pop both before the Sniper has reloaded.)
    g.towers[p].suspended = true;
    let hp = g.bloons.iter().find(|b| b.id == back).map(|b| b.hp);
    assert_eq!(aims(&mut g, s), back, "the Paragon's Strong, a camo bloon");
    // (The shot lands at once or in the next frames.)
    for _ in 0..5 {
        g.step();
    }
    assert!(g.bloons.iter().find(|b| b.id == back).map(|b| b.hp) < hp, "the shot hits it");
    g.set_target(p, TargetMode::First);
    assert_eq!(aims(&mut g, s), lead, "the Paragon's First");
    g.set_target(s, TargetMode::Strong);
    assert!(!g.compute_buffs()[s].camo);
    // The Paragon gone: First.
    g.set_target(s, TargetMode::SniperParagon);
    g.sell_forced(p);
    g.step();
    assert_eq!((g.towers[0].target, g.target_modes(0).contains(&TargetMode::SniperParagon)), (TargetMode::First, false));
}
