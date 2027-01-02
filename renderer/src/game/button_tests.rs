//! Tower menu buttons the controls check found missing (docs/dev/research/controls-and-mechanics.md).
use super::tests_support::game;
use super::*;

/// The named tower at `tiers` somewhere beside the track.
pub(super) fn tower(g: &mut Game, name: &str, tiers: [u8; 3]) -> usize {
    let def = g.tower_defs.iter().position(|(x, _)| x == name).unwrap();
    let c = g.track.pos(200.0);
    for (dx, dy) in [(40.0, 0.0), (-40.0, 0.0), (0.0, 40.0), (0.0, -40.0), (60.0, 30.0), (-60.0, 30.0), (30.0, -60.0), (-30.0, -60.0),
        (70.0, 0.0), (-70.0, 0.0), (0.0, 70.0), (0.0, -70.0), (70.0, 60.0), (-70.0, 60.0), (70.0, -60.0), (-70.0, -60.0)] {
        if g.place_tiered(def, [c[0] + dx, c[1] + dy], Some(tiers)) {
            return g.towers.iter().rposition(|t| t.sub.is_none()).unwrap();
        }
    }
    panic!("no spot for {name}");
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn the_bloonscrapper_deposit_buys_scrap() {
    let mut g = game();
    g.cash = 10_000.0;
    let t = tower(&mut g, "Bloonscrapper", [0, 4, 0]);
    let cash = g.cash;
    assert_eq!(g.bank_deposit_amount(t), 1000.0);
    g.bank_deposit(t);
    assert_eq!(g.cash, cash - 1000.0);
    assert_eq!(g.scrap_held(t), 500.0);
    // At most the overfilled capacity: 500 capacity, 100% overfill, so 500 scrap more.
    g.bank_deposit(t);
    assert_eq!(g.scrap_held(t), 1000.0);
    assert_eq!(g.bank_deposit_amount(t), 0.0);
    // At most the player's cash.
    g.cash = 40.0;
    let other = tower_without_room_used(&mut g);
    assert_eq!(g.bank_deposit_amount(other), 40.0);
    // Not offered below tier 4.
    g.cash = 10_000.0;
    let low = tower(&mut g, "Bloonscrapper", [0, 3, 0]);
    assert_eq!(g.bank_deposit_amount(low), 0.0);
}

fn tower_without_room_used(g: &mut Game) -> usize {
    let cash = g.cash;
    g.cash = 100_000.0;
    let t = tower(g, "Bloonscrapper", [0, 4, 0]);
    g.cash = cash;
    t
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn the_wizard_paragons_button_swaps_consuming_and_generating() {
    let mut g = game();
    g.cash = 1e9;
    let t = tower(&mut g, "WizardMonkey", [5, 2, 0]);
    // Three tier 5s make the Paragon.
    for tiers in [[0, 5, 2], [2, 0, 5]] {
        tower(&mut g, "WizardMonkey", tiers);
    }
    assert!(g.buy_paragon(t, 0.0), "no Paragon");
    for _ in 0..600 {
        g.step();
    }
    let t = g.towers.iter().position(|x| x.paragon.is_some() && x.sub.is_none()).unwrap();
    // It starts with a full graveyard, consuming: nothing to switch for.
    assert_eq!(g.towers[t].magus_state, 0);
    assert!(!g.magus_can_toggle(t), "a full graveyard can be filled");
    // With room in it the button swaps to generating and back.
    g.towers[t].magus_pool = 100.0;
    assert!(g.magus_can_toggle(t));
    g.queued_themes.push((g.towers[t].id, None));
    g.step();
    assert_eq!(g.towers[t].magus_state, 1);
    assert!(!g.magus_can_toggle(t), "no cooldown");
    for _ in 0..60 {
        g.step();
    }
    g.towers[t].magus_pool = 100.0;
    assert!(g.magus_can_toggle(t));
    g.queued_themes.push((g.towers[t].id, None));
    g.step();
    assert_eq!(g.towers[t].magus_state, 0);
}

/// P-HELIPATROL: the mode in its place, two points, the flight between them.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_heli_patrols_between_two_points() {
    let mut g = game();
    let t = tower(&mut g, "HeliPilot", [0, 0, 0]);
    assert_eq!(g.target_modes(t), [TargetMode::Pointer, TargetMode::Point, TargetMode::Patrol]);
    // None chosen: the thirds of the map.
    g.set_target(t, TargetMode::Patrol);
    assert!(g.takes_point(t));
    assert_eq!(g.towers[t].patrol, [[-50.0, 0.0], [50.0, 0.0]]);
    assert_eq!(g.path_marks(t).1.len(), 2);
    let pts = [[-60.0, -40.0], [60.0, 40.0]];
    assert!(g.patrol_click(t, pts[0]));
    assert!(!g.towers[t].patrol_set, "one point is not enough");
    assert!(g.patrol_click(t, pts[1]));
    assert_eq!(g.towers[t].patrol, pts);
    let mut turns = Vec::new();
    let mut to = g.towers[t].air.as_ref().unwrap().patrol_idx;
    for _ in 0..3000 {
        g.step();
        let a = g.towers[t].air.as_ref().unwrap();
        if a.patrol_idx != to {
            // It turned within 5 of the point it was flying to (that frame's move comes after).
            let d = (a.pos[0] - pts[to][0]).hypot(a.pos[1] - pts[to][1]);
            assert!(d < 7.0, "turned {d} from point {to}");
            turns.push(to);
            to = a.patrol_idx;
        }
    }
    assert!(turns.len() >= 3 && turns.windows(2).all(|w| w[0] != w[1]), "{turns:?}");
}

/// P-HELIPATROL: from 2-x-x on, a bloon within 40 of the line is flown to; below, none is.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_pursuing_heli_leaves_its_patrol_for_a_bloon() {
    for top in [1u8, 2] {
        let mut g = game();
        let t = tower(&mut g, "HeliPilot", [top, 0, 0]);
        let modes = g.target_modes(t);
        assert_eq!(modes[..3], [TargetMode::Pointer, TargetMode::Point, TargetMode::Patrol]);
        assert_eq!(modes.get(3), (top == 2).then_some(&TargetMode::Pursuit));
        let (a, b) = (g.track.pos(30.0), g.track.pos(150.0));
        g.set_target(t, TargetMode::Patrol);
        assert!(g.set_patrol(t, [a, b]));
        g.start_round();
        let mut seen = 0;
        for _ in 0..600 {
            g.step();
            let here = g.towers[t].air.as_ref().unwrap().pos;
            let found = g.stadium_target(t, here, [a, b], 40.0);
            let to = g.heli_patrol_destination(t, here);
            if top == 1 || found.is_none() {
                assert!(to == a || to == b, "{top}: {to:?}");
            } else {
                assert_eq!(Some(to), g.pursuit_destination_of(t, found.unwrap()).or(Some(to)));
                seen += (to != a && to != b) as usize;
            }
        }
        assert_eq!(seen > 0, top == 2, "{top}: {seen}");
    }
}

/// P-HELISYNC: the Comanche minis take their Heli's target type and points.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn the_comanche_minis_patrol_with_their_heli() {
    let mut g = game();
    let t = tower(&mut g, "HeliPilot", [0, 0, 5]);
    for _ in 0..10 {
        g.step();
    }
    let minis = g.heli_minis(t);
    assert_eq!(minis.len(), 3);
    let pts = [[-60.0, -40.0], [60.0, 40.0]];
    g.set_target(t, TargetMode::Patrol);
    assert!(g.set_patrol(t, pts));
    for &m in &minis {
        assert_eq!((g.towers[m].target, g.towers[m].patrol), (TargetMode::Patrol, pts));
    }
    g.set_target(t, TargetMode::Point);
    assert!(g.set_point(t, [10.0, 20.0]));
    let at: Vec<_> = minis.iter().map(|&m| g.towers[m].point.unwrap()).collect();
    assert_eq!(at, [[25.0, 20.0], [10.0, 5.0], [-5.0, 20.0]]);
    g.set_target(t, TargetMode::Pointer);
    assert!(minis.iter().all(|&m| g.towers[m].target == TargetMode::Pointer));
}

/// P-MINILOCK: the first mini gives a Heli never locked the map's middle as its spot; one locked before keeps its own.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_comanche_mini_sets_its_helis_lock_spot() {
    let mut g = game();
    let t = tower(&mut g, "HeliPilot", [0, 0, 5]);
    assert_eq!(g.towers[t].point, None);
    for _ in 0..10 {
        g.step();
    }
    assert_eq!(g.heli_minis(t).len(), 3);
    g.set_target(t, TargetMode::Point);
    assert_eq!(g.towers[t].point, Some([0.0, 0.0]));

    let mut g = game();
    let t = tower(&mut g, "HeliPilot", [0, 0, 5]);
    g.set_target(t, TargetMode::Point);
    assert!(g.set_point(t, [10.0, 20.0]));
    for _ in 0..10 {
        g.step();
    }
    let minis = g.heli_minis(t);
    assert_eq!(g.towers[t].point, Some([10.0, 20.0]));
    let at: Vec<_> = minis.iter().map(|&m| (g.towers[m].target, g.towers[m].point.unwrap())).collect();
    assert_eq!(at, [(TargetMode::Point, [25.0, 20.0]), (TargetMode::Point, [10.0, 5.0]), (TargetMode::Point, [-5.0, 20.0])]);
}

/// P-COMANCHEAFTERMOVE: an upgraded Heli calls its mini in on the frame the bloon comes to a quarter of the way, one that had
/// Comanche Defense before the bloon was made a frame later.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn an_upgraded_heli_sees_a_bloon_after_its_move() {
    for upgraded in [true, false] {
        let mut g = game();
        g.cash = 1e7;
        let t = tower(&mut g, "HeliPilot", [0, 0, if upgraded { 3 } else { 4 }]);
        g.step();
        assert!(g.debug_spawn("Lead", 1, 0.0));
        g.step();
        if upgraded {
            assert!(g.upgrade(t, 2));
        }
        g.step();
        g.bloons[0].dist = 0.25 * g.tracks[g.bloons[0].path as usize].length() - 20.0;
        let mut before = 0.0;
        for _ in 0..200 {
            before = g.perc_through_map(&g.bloons[0]);
            g.step();
            if !g.heli_minis(t).is_empty() {
                break;
            }
        }
        assert_eq!(g.heli_minis(t).len(), 1);
        assert!(g.perc_through_map(&g.bloons[0]) >= 0.25);
        assert_eq!(before < 0.25, upgraded, "{before}");
    }
}

#[test]
fn the_targeting_button_lists_what_the_towers_model_does() {
    use TargetMode::*;
    let types = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    // Monkey Ace 0-0-2: Circle, Infinite, Eight.
    let got = ordered_modes(&types(&["Circle", "FigureInfinite", "FigureEight", "Centered"]), vec![Circle, FigureEight, Infinite, Centered]);
    assert_eq!(got, vec![Circle, Infinite, FigureEight, Centered]);
    // Tack Shooter 5-0-0.
    assert_eq!(ordered_modes(&types(&["First", "Last", "Close", "Strong"]), vec![Close, First, Last, Strong]), vec![First, Last, Close, Strong]);
    // Skywarden: an attack's Point mode the tower does not offer.
    assert_eq!(ordered_modes(&types(&["First", "Last", "Close", "Strong"]), vec![First, Last, Close, Point, Strong]), vec![First, Last, Close, Strong]);
    // Dartling 0-0-4: Normal, Locked, Independent, whatever the barrels list.
    assert_eq!(ordered_modes(&types(&["Normal", "Locked", "TargetIndependant"]), vec![Pointer, Point, First, Last]), vec![Pointer, Point, Independent]);
    // A mode we don't know leaves them as they are.
    assert_eq!(ordered_modes(&types(&["Normal", "Nonsense"]), vec![Pointer, Point]), vec![Pointer, Point]);
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_monkey_nomics_leaves_an_imf_loan_as_it_is() {
    let mut g = game();
    g.cash = 0.0;
    let imf = tower(&mut g, "BananaFarm", [0, 4, 0]);
    let nomics = tower(&mut g, "BananaFarm", [0, 5, 0]);
    let of = |g: &Game, t: usize| g.tier(t).unwrap().abilities.iter().find(|a| a.loan.is_some()).unwrap().clone();
    let (a, b) = (of(&g, imf), of(&g, nomics));
    assert!(a.loan.as_ref().unwrap().rate == 0.5 && b.loan.as_ref().unwrap().rate == 0.0);
    g.start_round();
    g.cash = 0.0;
    let amount = a.loan.as_ref().unwrap().amount;
    assert!(g.ability_on_tower_ex(imf, &a.name, true));
    assert_eq!((g.cash, g.debt), (amount, amount));
    assert_eq!(g.towers[imf].cash_earned, amount);
    // No second loan while it is owed; Monkey-Nomics' gift is an income like any (the loan's half off it).
    assert!(!g.loan_can_use(imf, &a) && g.loan_can_use(nomics, &b));
    assert!(!g.ability_on_tower_ex(imf, &a.name, true));
    assert!(g.ability_on_tower_ex(nomics, &b.name, true));
    let gift = b.loan.as_ref().unwrap().amount;
    let left = (amount - gift * 0.5).dmax(0.0);
    assert_eq!((g.cash, g.debt), (amount + gift - (amount - left), left));
    g.earn(100.0);
    assert_eq!(g.debt, left - 50.0, "still repaid at the IMF Loan's rate");
    // Paid off: only what is owed.
    g.earn(1e6);
    assert_eq!((g.debt, g.loans.len()), (0.0, 0));
    assert!(g.loan_can_use(imf, &a));
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn half_cash_does_not_halve_what_a_bank_holds() {
    let mut g = game();
    g.cash = 0.0;
    let t = tower(&mut g, "BananaFarm", [0, 3, 0]);
    g.cash = 0.0;
    g.cash_mult = 0.5;
    g.towers[t].bank = 4000.0;
    g.towers[t].bank_deposited = 1000.0;
    g.collect_bank(t);
    assert_eq!((g.cash, g.towers[t].cash_earned), (4000.0, 3000.0));
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn the_paragon_sliders_cash_counts_five_percent_less() {
    let mut g = game();
    g.cash = 1e9;
    let (cost_base, all) = {
        for p in 0..3 {
            let mut tiers = [0; 3];
            tiers[p] = 5;
            tower(&mut g, "DartMonkey", tiers);
        }
        let t = g.towers.len() - 1;
        let def = g.towers[t].def;
        (g.tower_tiers[def].as_ref().unwrap().paragon.as_ref().unwrap().cost, g.paragon_sacrifices(def))
    };
    let t = g.towers.len() - 1;
    let (cost, max, _) = g.paragon_quote(t).unwrap();
    let power = |g: &Game, extra: f64| g.paragon_power(&all, cost_base, extra).1 - g.paragon_power(&all, cost_base, 0.0).1;
    // The Paragon's own cost again: 20000 / 1.05, rounded up; the slider's end: the whole 80000.
    assert_eq!(power(&g, cost), 19048.0);
    assert_eq!(max, (cost * 4.2).round());
    assert_eq!(power(&g, max), 80000.0);
    // Its worth is the upgrade's cost without the slider's cash.
    let before = g.towers[t].invested;
    assert!(g.buy_paragon(t, 50_000.0));
    let p = g.towers.iter().position(|x| x.paragon.is_some()).unwrap();
    assert_eq!(g.towers[p].invested, before + cost);
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_scrap_deposit_is_cash_spent_but_no_sale_value() {
    let mut g = game();
    g.cash = 10_000.0;
    let t = tower(&mut g, "Bloonscrapper", [0, 4, 0]);
    let (spent, sale) = (g.cash_spent_on(t), g.sale_value(t));
    g.bank_deposit(t);
    assert_eq!((g.cash_spent_on(t), g.sale_value(t)), (spent + 1000.0, sale));
}

/// P-ROSACONTROLS: Rosalia jumps where she is sent, stays there through a level and a save, and pursues when told.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn rosalia_jumps_and_pursues() {
    let mut g = game();
    g.cash = 1e9;
    let t = tower(&mut g, "Rosalia", [1, 0, 0]);
    for _ in 0..5 {
        g.step();
    }
    assert_eq!(g.rosalia_menu(t), Some((false, 0.0)));
    let home = g.towers[t].pos;
    assert!(!g.rosalia_jump(t, [home[0] + g.range(t) + 5.0, home[1]]), "out of her tower's range");
    let to = [home[0] + if home[0] > 0.0 { -30.0 } else { 30.0 }, home[1]];
    assert!(g.rosalia_jump(t, to));
    assert!(g.rosalia_jumping(t) && g.rosalia_menu(t).unwrap().1 == 1.0);
    // Off at once, 2 a frame (P-ROSAJUMP58): over the 30 in 15 frames.
    for _ in 0..10 {
        g.step();
    }
    assert!(g.rosalia_jumping(t) && g.towers[t].air.as_ref().unwrap().pos != home);
    for _ in 0..10 {
        g.step();
    }
    let there = |g: &Game, t: usize| { let p = g.towers[t].air.as_ref().unwrap().pos; (p[0] - to[0]).abs() + (p[1] - to[1]).abs() < 0.01 };
    assert!(!g.rosalia_jumping(t) && there(&g, t), "{:?}", g.towers[t].air.as_ref().unwrap().pos);
    assert_eq!(g.towers[t].pos, home, "her workshop stays");
    // A level later, and after Continue, she is still there.
    g.towers[t].tiers = [2, 0, 0];
    g.sync_abilities(t);
    for _ in 0..5 {
        g.step();
    }
    assert!(there(&g, t));
    assert!(g.swap_weapon(t, true));
    let s = crate::saved_games::snapshot(&g, "test", "Medium", None, "fp");
    let mut c = game();
    crate::saved_games::restore(&mut c, &s).unwrap();
    assert!(there(&c, t) && c.towers[t].weapon_b && c.rosalia_menu(t) == Some((false, 0.0)));
    // Pursuit: after the bloons in a round; off, back to where it was switched on.
    let digest = g.coop_digest();
    assert!(g.rosalia_pursuit(t, true));
    assert_ne!(digest, g.coop_digest());
    g.round = 10;
    g.start_round();
    let mut away = false;
    for _ in 0..900 {
        g.step();
        away |= !there(&g, t);
    }
    assert!(away, "she never left");
    assert!(g.rosalia_pursuit(t, false) && g.rosalia_jumping(t));
    // A new jump can be sent at once by the simulation; the button waits.
    assert!(g.rosalia_menu(t).unwrap().1 > 0.0);
    let dart = tower(&mut g, "DartMonkey", [0, 0, 0]);
    assert!(g.rosalia_menu(dart).is_none() && !g.rosalia_jump(dart, to) && !g.rosalia_pursuit(dart, true));
}

/// P-ABILITYTOGGLE: a Sniper 0-4-0's button changes Supply Drop for Ammo Swap and back.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn the_snipers_ammo_swap_takes_supply_drops_place() {
    let mut g = game();
    g.cash = 1e9;
    let t = tower(&mut g, "SniperMonkey", [0, 4, 0]);
    let low = tower(&mut g, "SniperMonkey", [0, 3, 0]);
    g.round = 10;
    g.start_round();
    for _ in 0..10 {
        g.step();
    }
    let ready = |g: &mut Game| g.towers[t].ability_cd.values_mut().for_each(|c| *c = 0.0);
    let shown = |g: &Game| g.ability_menu().into_iter().map(|a| a.name).collect::<Vec<_>>();
    assert!(!g.can_toggle_ability(low) && !g.toggle_ability(low));
    assert_eq!(shown(&g), ["Supply Drop"]);
    ready(&mut g);
    assert!(!g.activate_ability("AmmoSwap"));
    let digest = g.coop_digest();
    assert!(g.toggle_ability(t));
    assert_ne!(digest, g.coop_digest());
    assert_eq!(shown(&g), ["AmmoSwap"]);
    assert_eq!(g.tower_ability_menu(t).len(), 1);
    assert!(!g.activate_ability("Supply Drop") && g.activate_ability("AmmoSwap"));
    // Both wait for the one cooldown.
    assert!(g.towers[t].ability_cd["Supply Drop"] > 5000.0);
    // The choice stays through the upgrade and a save.
    assert!(g.upgrade(t, 1));
    assert_eq!(shown(&g), ["Tier5AmmoSwap"]);
    let s = crate::saved_games::snapshot(&g, "test", "Medium", None, "fp");
    let mut c = game();
    crate::saved_games::restore(&mut c, &s).unwrap();
    assert_eq!(shown(&c), ["Tier5AmmoSwap"]);
    ready(&mut g);
    assert!(g.activate_ability("Tier5AmmoSwap"));
    assert!(g.toggle_ability(t));
    assert_eq!(shown(&g), ["Supply Drop 5"]);
}

/// P-ALSOALL: one press drops every Sniper's crate that is ready.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_supply_drop_sets_off_the_others() {
    let mut g = game();
    g.cash = 1e9;
    let a = tower(&mut g, "SniperMonkey", [0, 4, 0]);
    let rest = [[0, 4, 0], [0, 5, 0], [0, 4, 2]].map(|x| tower(&mut g, "SniperMonkey", x));
    let swapped = tower(&mut g, "SniperMonkey", [0, 4, 0]);
    g.round = 10;
    g.start_round();
    for _ in 0..10 {
        g.step();
    }
    assert!(g.toggle_ability(swapped));
    let ready = |g: &mut Game| g.towers.iter_mut().for_each(|w| w.ability_cd.values_mut().for_each(|c| *c = 0.0));
    let used = |g: &Game, t: usize| g.towers[t].ability_cd.values().any(|c| *c > 0.0);
    ready(&mut g);
    assert!(g.own_ability(a, "Supply Drop"));
    assert!(used(&g, a) && rest.iter().all(|&t| used(&g, t)) && !used(&g, swapped));
    // The 0-5-0's: the 0-4-xs' only; a 0-4-2's not the 0-5-0's.
    ready(&mut g);
    g.towers.iter_mut().for_each(|w| w.ability_round.clear());
    assert!(g.own_ability(rest[2], "Supply Drop"));
    assert!(used(&g, a) && used(&g, rest[0]) && !used(&g, rest[1]));
}

/// P-CHARGES: a Monkey Boost Pro 0-0-1 stores two more uses; Recharge gives them back.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_pro_powers_ability_stores_charges() {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json");
    let mut data: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    // (additionalCharges: the data has it from game_data 193 on.)
    data["power_towers"]["MonkeyBoostPro"]["tiers"]["tiers"]["001"]["abilities"][0]["charges"] = 2.into();
    let mut g = Game::new(serde_json::from_value(data).unwrap());
    g.cash = 1e9;
    let def = g.power_tower_defs["MonkeyBoostPro"];
    g.sandbox = true;
    let c = g.track.pos(400.0);
    let spot = (0..96).map(|k| { let r = 20.0 + k as f32; let q = k as f32 / 12.0 * std::f32::consts::TAU; [c[0] + r * q.dcos(), c[1] + r * q.dsin()] })
        .find(|p| g.can_place(def, *p)).unwrap();
    assert!(g.use_power("MonkeyBoostPro", &serde_json::json!([]), spot));
    let t = g.towers.iter().position(|x| x.def == def).unwrap();
    assert_eq!(g.recharge_menu(t), None, "no charges below 0-0-1");
    assert!(g.upgrade(t, 2));
    g.sync_abilities(t);
    let name = "Monkey Boost Pro 4";
    assert_eq!(g.tier(t).unwrap().abilities[0].name, name);
    let have = |g: &Game| g.towers[t].ability_charges.get(name).copied().unwrap_or(0);
    g.towers[t].ability_cd.insert(name.into(), 1.0);
    assert_eq!((g.recharge_menu(t), have(&g)), (Some(true), 0));
    let ready = |g: &Game| g.ability_menu().iter().find(|a| a.name == name).map(|a| a.stack).unwrap();
    // The cooldown over, one is stored and the next is on its way.
    for _ in 0..3 {
        g.step();
    }
    assert_eq!((have(&g), ready(&g)), (1, 1));
    assert!(g.towers[t].ability_cd[name] > 5000.0);
    for _ in 0..2 {
        g.towers[t].ability_cd.insert(name.into(), 1.0);
        for _ in 0..3 {
            g.step();
        }
    }
    assert_eq!((have(&g), ready(&g), g.recharge_menu(t)), (2, 3, Some(false)));
    // Recharge: with some left, the cooldown too.
    g.towers[t].ability_charges.insert(name.into(), 1);
    g.towers[t].ability_cd.insert(name.into(), 900.0);
    assert!(g.recharge(t));
    assert_eq!((have(&g), g.towers[t].ability_cd[name]), (2, 0.0));
    g.towers[t].ability_charges.insert(name.into(), 0);
    g.towers[t].ability_cd.insert(name.into(), 900.0);
    assert!(g.recharge(t) && !g.recharge(t));
    assert_eq!((have(&g), g.towers[t].ability_cd[name]), (2, 900.0));
}

/// P-ITEMTAKES: which towers the Sharpening Stone takes, by the count of tiers the game's own models give (58.2), and the shop's
/// other refusals.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn geraldos_items_go_where_they_work() {
    let mut g = game();
    let sharp = [("DartMonkey", 44), ("BoomerangMonkey", 38), ("BombShooter", 11), ("TackShooter", 34), ("IceMonkey", 4), ("GlueGunner", 0),
        ("Desperado", 34), ("SniperMonkey", 27), ("MonkeySub", 38), ("MonkeyBuccaneer", 64), ("MonkeyAce", 54), ("HeliPilot", 59),
        ("MortarMonkey", 0), ("DartlingGunner", 14), ("WizardMonkey", 0), ("SuperMonkey", 15), ("NinjaMonkey", 64), ("Alchemist", 0),
        ("Druid", 27), ("Mermonkey", 0), ("Skywarden", 27), ("BananaFarm", 0), ("SpikeFactory", 38), ("MonkeyVillage", 0),
        ("EngineerMonkey", 27), ("Bloonscrapper", 40), ("Quincy", 20), ("CaptainChurchill", 16), ("ObynGreenfoot", 13), ("Sauda", 6),
        ("Etienne", 0), ("Psi", 0)];
    for (name, n) in sharp {
        let def = g.tower_defs.iter().position(|(x, _)| x == name).unwrap();
        let got = g.tower_tiers[def].as_ref().unwrap().tiers.values().filter(|t| super::geraldo::item_sharp(t)).count();
        assert_eq!(got, n, "{name}");
    }
    g.cash = 1e9;
    let ger = tower(&mut g, "Geraldo", [1, 0, 0]);
    g.add_hero_xp(ger, 1e9);
    let at = |g: &mut Game, name: &str, tiers| { let t = tower(g, name, tiers); g.towers[t].pos };
    let (dart, farm, village) = (at(&mut g, "DartMonkey", [0, 0, 0]), at(&mut g, "BananaFarm", [0, 0, 0]), at(&mut g, "MonkeyVillage", [0, 0, 0]));
    let idx = |n: &str| g.geraldo_items().iter().position(|i| i.name == n).unwrap();
    let [pickles, stone, potion, food, sauce, cape] = ["JarOfPickles", "SharpeningStone", "SeeInvisibilityPotion", "Fertilizer", "BottleHotSauce", "WornHerosCape"].map(idx);
    for (item, d, f, v) in [(pickles, true, false, false), (stone, true, false, false), (potion, true, true, false), (food, false, true, false), (sauce, true, true, true), (cape, true, false, false)] {
        assert_eq!([dart, farm, village].map(|p| g.item_spot_ok(item, p)), [d, f, v], "{}", g.geraldo_items()[item].name);
    }
    // One jar at a time.
    let cash = g.cash;
    assert!(!g.use_item(pickles, farm) && g.cash == cash);
    assert!(g.use_item(pickles, dart) && !g.item_spot_ok(pickles, dart) && !g.use_item(pickles, dart));
}

/// P-ETIENNETARGET: Etienne's drones share their targets as the player chooses; levels 7 and 11 switch to the new type.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn etiennes_drones_follow_his_target_type() {
    use TargetMode::*;
    let mut g = game();
    g.cash = 1e9;
    let t = tower(&mut g, "Etienne", [1, 0, 0]);
    assert_eq!(g.target_modes(t), [First]);
    let level = |g: &mut Game, n: u8| while g.towers[t].tiers[0] < n { g.add_hero_xp(t, 200.0); };
    level(&mut g, 7);
    assert_eq!((g.target_modes(t), g.towers[t].target), (vec![First, DivideAndConquer], DivideAndConquer));
    // His choice stays until the next type comes.
    g.set_target(t, First);
    level(&mut g, 10);
    assert_eq!(g.towers[t].target, First);
    level(&mut g, 11);
    assert_eq!((g.target_modes(t), g.towers[t].target), (vec![First, DivideAndConquer, ZoneDefense], ZoneDefense));
    for _ in 0..30 {
        g.step();
    }
    let drones = |g: &Game| (0..g.towers.len()).filter(|&i| g.towers[i].sub.as_ref().is_some_and(|s| s.pet && s.spec.drone.is_some())).map(|i| g.drone_ttype(i).unwrap()).collect::<Vec<_>>();
    assert_eq!(drones(&g), [First, Strong, Last]);
    g.set_target(t, DivideAndConquer);
    assert_eq!(drones(&g), [Strong, First, Strong]);
    let s = crate::saved_games::snapshot(&g, "test", "Medium", None, "fp");
    let mut c = game();
    crate::saved_games::restore(&mut c, &s).unwrap();
    assert_eq!(c.towers[t].target, DivideAndConquer);
    g.set_target(t, First);
    assert_eq!(drones(&g), [First; 3]);
    // Every mode has its own number in co-op.
    for m in [First, Independent, DivideAndConquer, ZoneDefense] {
        assert_eq!(crate::coop_game::target_from_code(crate::coop_game::target_code(m)), Some(m));
    }
}

/// P-TELEPORTTOWER: Dan D'Monke's Teleport moves the tower picked, which stops for 15 frames; he stays.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn dan_teleports_the_tower_picked() {
    let mut g = game();
    g.cash = 1e9;
    let dan = tower(&mut g, "DanDMonke", [1, 0, 0]);
    while g.towers[dan].tiers[0] < 7 { g.add_hero_xp(dan, 200.0); }
    let dart = tower(&mut g, "DartMonkey", [0, 0, 0]);
    g.towers[dan].ability_cd.clear();
    let (from, home) = (g.towers[dart].pos, g.towers[dan].pos);
    let to = (0..4000).map(|k| [(k % 80) as f32 * 3.0 - 120.0, (k / 80) as f32 * 4.0 - 100.0])
        .find(|p| (p[0] - from[0]).dhypot(p[1] - from[1]) > 40.0 && g.redeploy_drop_ok(dart, *p)).unwrap();
    assert!(g.ability_is_redeploy("Teleport") && g.ability_target_valid("Teleport", dart));
    assert!(!g.activate_ability_at("Teleport", to), "needs a tower");
    assert!(g.redeploy_from(None, "Teleport", dart, to));
    assert_eq!((g.towers[dart].pos, g.towers[dan].pos), (to, home));
    for _ in 0..14 {
        g.step();
    }
    assert!(g.towers[dart].rd_paused);
    g.step();
    assert!(!g.towers[dart].rd_paused);
    assert!(!g.redeploy_from(None, "Teleport", dart, from), "cooling down");
}

/// P-PICKMARK, P-PICKREFUSED, P-LINKLINE: what a Tech Bot's Link marks, says about a tower it can't take, and draws once linked.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_tech_bot_marks_and_refuses_towers() {
    let mut g = game();
    g.cash = 1e9;
    let bot = tower(&mut g, "TechBot", [0, 0, 0]);
    let sniper = tower(&mut g, "SniperMonkey", [0, 4, 0]);
    let dart = tower(&mut g, "DartMonkey", [0, 0, 0]);
    assert_eq!(g.ability_marker("Link").as_deref(), Some(crate::game::LINK_MARKER));
    assert!(!g.ability_picks_on_press("Link"));
    assert_eq!(g.ability_refused("Link", dart), "Tower must have an ability");
    assert_eq!(g.ability_refused("Link", bot), "Cannot link to this tower");
    assert!(g.link_marks(bot).0.is_empty());
    assert!(g.test_tech_link(bot, sniper));
    assert_eq!(g.ability_refused("Link", sniper), "Tower is already linked");
    let (marks, dots) = g.link_marks(bot);
    assert_eq!(marks, [g.towers[sniper].pos]);
    assert_eq!(g.link_marks(sniper), (Vec::new(), dots));
    assert_eq!(g.link_marks(dart), Default::default());
}

/// P-TEMPLEREACH, P-TEMPLETIMED: a temple takes what stands within its plain range (65: a Village adds nothing), and its timed mutators end first.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_temple_reaches_no_farther_with_a_village() {
    // Which of the Darts at 60, 69 and 75 are left (the range is 65, with a Village too: ctl_temple_village).
    let left = |village: bool, overclocked: bool| {
        let mut g = game();
        g.cash = 1e9;
        let t = tower(&mut g, "SuperMonkey", [3, 0, 0]);
        let (c, id) = (g.towers[t].pos, g.towers[t].id);
        if village {
            let v = tower(&mut g, "MonkeyVillage", [0, 0, 0]);
            g.towers[v].pos = [c[0] + 25.0, c[1]];
        }
        let darts = [60.0, 69.0, 75.0].map(|d| {
            let i = tower(&mut g, "DartMonkey", [0, 0, 0]);
            g.towers[i].pos = [c[0], c[1] + d];
            g.towers[i].id
        });
        if overclocked {
            g.towers[t].overclock = Some((0.6, 1.0, 1.5, 600.0));
        }
        g.towers[t].boss_stun = 90.0;
        for _ in 0..3 {
            g.step();
        }
        assert!(g.upgrade(t, 0), "a stunned tower can be upgraded");
        let tw = g.towers.iter().find(|x| x.id == id).unwrap();
        assert!(tw.overclock.is_none() && tw.boss_stun == 0.0);
        darts.map(|d| g.towers.iter().any(|x| x.id == d))
    };
    assert_eq!(left(false, false), [false, true, true]);
    assert_eq!(left(true, false), [false, true, true]);
    assert_eq!(left(false, true), [false, true, true]);
}

/// P-CARRIEDUPGRADE, P-SELECTBLOCKED, P-STUNBUTTONS.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_carried_tower_cant_be_picked_and_a_stunned_one_can() {
    let mut g = game();
    g.cash = 1e9;
    let t = tower(&mut g, "DartMonkey", [0, 0, 0]);
    let p = g.towers[t].pos;
    assert_eq!(g.tower_at(p), Some(t));
    g.towers[t].redeploying = true;
    assert!(g.selection_blocked(t) && g.tower_at(p).is_none() && !g.upgrade(t, 0));
    g.towers[t].redeploying = false;
    // A Teleport's 15 frames: not picked, yet nothing blocks the upgrade.
    g.towers[t].rd_paused = true;
    assert!(g.tower_at(p).is_none() && g.upgrade(t, 0));
    g.towers[t].rd_paused = false;
    g.towers[t].boss_stun = 60.0;
    assert!(g.stun_locks_buttons(t) && g.tower_at(p) == Some(t) && g.upgrade(t, 0));
    g.set_target(t, TargetMode::Strong);
    assert!(g.towers[t].target == TargetMode::Strong && !g.sell_blocked(t));
    g.towers[t].boss_stun = 0.0;
    assert!(!g.stun_locks_buttons(t));
}
