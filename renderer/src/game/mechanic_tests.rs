//! Amounts and buttons no recording shows by itself, checked against the game's methods and models.
use super::tests_support::game;
use super::button_tests::tower;
use super::*;

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_banks_interest_and_capacity_are_the_games() {
    // Bank.PayInterest @0x181020f50: calculateInterestFrom x interest + cash, at most the capacity;
    // calculateInterestFrom = cash. Bank.Collect @0x1810206a0 pays the whole balance.
    for (start, end) in [(1000.0, 1150.0), (6900.0, 7000.0)] {
        let mut g = game();
        g.cash = 1e6;
        let t = tower(&mut g, "BananaFarm", [0, 3, 0]);
        let bank = g.tier(t).unwrap().bank.clone().unwrap();
        assert_eq!((bank.capacity, bank.interest), (7000.0, 0.15));
        g.lives = 1e12;
        g.start_round();
        // (The farm's own bananas go to the bank as the round runs: set the balance as it ends.)
        for _ in 0..40_000 {
            if !g.round_active {
                break;
            }
            g.towers[t].bank = start;
            g.towers[t].bank_from = start;
            g.step();
        }
        assert!(!g.round_active);
        assert_eq!((g.towers[t].bank, g.towers[t].bank_from), (end, end));
        let cash = g.cash;
        g.collect_bank(t);
        assert_eq!((g.cash - cash, g.towers[t].bank), (end as f64, 0.0));
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_graveyard_holds_its_models_rbe_and_no_more() {
    // NecromancerZone (Bloon.Degrade @0x1812f0160 raises it): NecromancerAttackModel.maxRbeStored, 500, and 3000 at tier 5.
    for (path3, max) in [(4u8, 500.0f32), (5, 3000.0)] {
        let mut g = game();
        g.cash = 1e7;
        let t = tower(&mut g, "WizardMonkey", [0, 0, path3]);
        g.set_round(10);
        let p = g.towers[t].pos;
        for _ in 0..5000 {
            g.necro_gather(1000, p);
        }
        let stored: f32 = g.towers[t].grave.iter().map(|x| x.1).sum();
        assert!((stored - max).abs() < 1.0, "{stored} of {max}");
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_wraths_bonus_is_the_rbe_on_screen_capped() {
    // DamageModifierWrath.GetDamageAdditive @0x180fdb900: RBE / threshold x damage, clamped to [0, max]
    // (Avatar of Wrath's model, and Dan D'Monke's).
    for (name, tiers, model) in [("Druid", [0u8, 0, 5], (3000.0, 1.0, 30.0)), ("DanDMonke", [20, 0, 0], (20000.0, 1.0, 15.0))] {
        let mut g = game();
        g.cash = 1e7;
        let def = g.tower_defs.iter().position(|(n, _)| n == name).unwrap();
        let t = super::tests_support::place_near(&mut g, def, 300.0);
        g.towers[t].tiers = tiers;
        let w = g.tier(t).unwrap().attacks.iter().flat_map(|a| &a.weapons).find_map(|w| w.projectile.wrath.clone()).unwrap();
        assert_eq!((w.threshold, w.damage, w.max), model);
        assert_eq!([0.0, model.0 / 2.0, model.0 * 4.0, 1e9].map(|r| w.add(r)), [0.0, 0.5, 4.0, model.2]);
    }
}

/// A match on #logs, which has land and water, with every tower type.
fn logs() -> Game {
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted"));
    let mut d: crate::data::GameData = serde_json::from_str(&std::fs::read_to_string(root.join("game/game.json")).unwrap()).unwrap();
    d.map = serde_json::from_str(&std::fs::read_to_string(root.join("maps/logs/map.json")).unwrap()).unwrap();
    let mut g = Game::new(d);
    g.cash = 1e9;
    g.lives = 1e12;
    g.sandbox = true;
    g
}

/// Tower `name` where the most of the track is within `reach` of it.
fn by_the_track(g: &mut Game, name: &str, tiers: [u8; 3], reach: f32) -> usize {
    let def = g.tower_defs.iter().position(|(x, _)| x == name).unwrap_or_else(|| panic!("no {name}"));
    let near = |g: &Game, p: [f32; 2]| (0..(g.track.length() / 8.0) as usize).filter(|&k| { let q = g.track.pos(k as f32 * 8.0); (q[0] - p[0]).dhypot(q[1] - p[1]) < reach }).count();
    let mut spots: Vec<[f32; 2]> = (0..70 * 46).map(|k| [(k % 70) as f32 * 4.0 - 140.0, (k / 70) as f32 * 5.0 - 112.0]).filter(|&p| g.can_place(def, p)).collect();
    spots.sort_by_key(|&p| std::cmp::Reverse(near(g, p)));
    for p in spots {
        if g.place_tiered(def, p, Some(tiers)) {
            return g.towers.iter().rposition(|t| t.sub.is_none()).unwrap();
        }
    }
    panic!("no spot for {name}");
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn first_last_close_and_strong_pick_as_the_game_does() {
    // TargetFirst / TargetLast / TargetClose / TargetStrong.GetTargets @0x181115fe0, @0x1811194d0, @0x1811117c0, @0x181130050, all through
    // Targetting.GetTargets @0x18131ac50: the furthest along, the least far along, the nearest to the tower, the strongest bloon.
    use TargetMode::*;
    let mut wrong = Vec::new();
    for name in ["DartMonkey", "MonkeyVillage", "MonkeySub", "MonkeyBuccaneer", "Mermonkey", "Quincy", "Gwendolin", "StrikerJones", "ObynGreenfoot", "CaptainChurchill", "Ezili",
        "PatFusty", "Adora", "AdmiralBrickell", "Sauda", "Psi", "Geraldo", "Silas", "DanDMonke"] {
        for mode in [First, Last, Close, Strong] {
            // (Churchill, Psi: no track beyond a wall, which #logs has.)
            let mut g = if ["CaptainChurchill", "Psi"].contains(&name) { game() } else { logs() };
            g.sandbox = true;
            g.lives = 1e12;
            let hero = g.tower_defs.iter().position(|(x, _)| x == name).is_some_and(|d| g.hero_def(d).is_some());
            let t = by_the_track(&mut g, name, match name { "MonkeyVillage" => [5, 0, 0], _ if hero => [1, 0, 0], _ => [0; 3] }, 30.0);
            let (id, p, r) = (g.towers[t].id, g.towers[t].pos, if name == "Psi" { 60.0 } else { g.range(t) });
            if !g.target_modes(t).contains(&mode) {
                wrong.push(format!("{name}: no {mode:?}"));
                continue;
            }
            g.set_target(t, mode);
            // Four in its range, a little inside it: the strong one neither the first, the last nor the nearest.
            let dist = |g: &Game, d: f32| { let q = g.track.pos(d); (q[0] - p[0]).dhypot(q[1] - p[1]) };
            let ds: Vec<f32> = (30..(g.track.length() as usize) / 2).map(|k| k as f32 * 2.0).filter(|&d| dist(&g, d) < r * 0.85).collect();
            let nearest = ds.iter().copied().min_by(|a, b| dist(&g, *a).total_cmp(&dist(&g, *b))).unwrap_or_else(|| panic!("{name}: no track within {r}"));
            let (first, last) = (*ds.last().unwrap(), ds[0]);
            let strong = ds.iter().copied().max_by(|a, b| {
                let gap = |x: f32| [first, last, nearest].iter().map(|y| (x - y).abs()).fold(f32::MAX, f32::min);
                gap(*a).total_cmp(&gap(*b))
            }).unwrap();
            let kind = |g: &Game, n: &str| g.bloon_kind(n).unwrap();
            let (red, big) = (kind(&g, "Red"), kind(&g, "Rainbow"));
            for (k, d) in [(red, first), (red, last), (red, nearest), (big, strong)] {
                g.spawn(k, d);
            }
            for b in &mut g.bloons {
                b.hp = 1_000_000;
            }
            // The first shot's aim.
            let mut seen = None;
            for _ in 0..240 {
                let want = |g: &Game| {
                    let by = |f: &dyn Fn(&Bloon) -> f32| g.bloons.iter().max_by(|a, b| f(a).total_cmp(&f(b))).map(|b| b.id);
                    match mode {
                        First => by(&|b| b.dist),
                        Last => by(&|b| -b.dist),
                        Close => by(&|b| -(b.pos[0] - p[0]).dhypot(b.pos[1] - p[1])),
                        _ => by(&|b| (b.kind == big) as u8 as f32),
                    }
                };
                let before = want(&g);
                g.step();
                let Some(t) = g.towers.iter().position(|o| o.id == id) else { break };
                let aims: Vec<u64> = g.towers[t].weapons.iter().filter(|w| w.aim_id != 0 && w.last != NEVER).map(|w| w.aim_id).collect();
                if let Some(&a) = aims.first() {
                    seen = Some((a, before, want(&g)));
                    break;
                }
            }
            match seen {
                Some((a, x, y)) if Some(a) == x || Some(a) == y => {}
                other => wrong.push(format!("{name} {mode:?}: {other:?} of {:?}", g.bloons.iter().map(|b| (b.id, b.kind == big, b.dist)).collect::<Vec<_>>())),
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_super_monkeys_hands_never_have_the_same_target() {
    // P-HANDSKIP: TargetLeftHand / TargetRightHand.SetNextTargetType @0x181119af0, @0x18111af70, their OnTsmThemeAction (LeftPrev, RightPrev)
    // @0x181119a60, @0x18111aee0. They start as First (right) and Strong (left), and go round First, Last, Close, Strong.
    use TargetMode::*;
    let mut g = game();
    g.cash = 1e9;
    let t = tower(&mut g, "SuperMonkey", [0, 3, 0]);
    assert!(g.has_hands(t));
    assert_eq!((g.towers[t].target, g.towers[t].left_target), (First, Strong));
    let mut left = |g: &mut Game, back| { g.towers[t].left_target = g.cycle_left_target(t, back); g.towers[t].left_target };
    assert_eq!([left(&mut g, false), left(&mut g, false), left(&mut g, false)], [Last, Close, Strong], "LeftNext goes past First");
    assert_eq!([left(&mut g, true), left(&mut g, true), left(&mut g, true)], [Close, Last, Strong], "LeftPrev too");
    let mut right = |g: &mut Game, back| { let m = g.cycle_target(t, back); g.set_target(t, m); g.towers[t].target };
    assert_eq!([right(&mut g, false), right(&mut g, false), right(&mut g, false)], [Last, Close, First], "RightNext goes past Strong");
    assert_eq!([right(&mut g, true), right(&mut g, true), right(&mut g, true)], [Close, Last, First], "RightPrev too");
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn an_ace_turns_round_once_every_five_seconds() {
    // "Reverse", PathSupplier.OnTsmThemeAction @0x1810ffc10: the other way unless the last was less than the theme's cooldown ago (300 frames).
    let mut g = game();
    g.cash = 1e9;
    let t = tower(&mut g, "MonkeyAce", [0; 3]);
    for _ in 0..120 {
        g.step();
    }
    let dir = |g: &Game| g.towers[t].air_reverse;
    let was = dir(&g);
    let turn = |g: &mut Game| { let a = g.towers[t].air.as_ref().unwrap().pos; g.step(); let b = g.towers[t].air.as_ref().unwrap().pos; [b[0] - a[0], b[1] - a[1]] };
    let v = turn(&mut g);
    let lap = g.towers[t].air.as_ref().unwrap().pm_t;
    g.reverse_air(t);
    assert_eq!(dir(&g), !was);
    // P-ACEREVERSE, PathMovement.OnTsmThemeAction @0x1810a56b0: a tenth of the lap back and off the path; it turns round at its turn rate.
    let a = g.towers[t].air.as_ref().unwrap();
    assert!(!a.on_path && ((lap - a.pm_t).rem_euclid(1.0) - 0.1).abs() < 1e-4, "{lap} -> {}", a.pm_t);
    let w = turn(&mut g);
    assert!(v[0] * w[0] + v[1] * w[1] > 0.0, "it does not fly backwards at once: {v:?} {w:?}");
    for _ in 0..200 {
        g.step();
    }
    g.reverse_air(t);
    assert_eq!(dir(&g), !was, "too soon");
    for _ in 0..100 {
        g.step();
    }
    g.reverse_air(t);
    assert_eq!(dir(&g), was);
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_boomerang_thrown_by_the_other_hand_is_mirrored() {
    // "UseLeftHand" / "UseRightHand", FlipFollowPath.OnTsmThemeAction @0x180f9e240 -> Flip: the shot's path and eject point mirrored.
    let path = |left: bool| {
        let mut g = game();
        g.cash = 1e9;
        let t = tower(&mut g, "BoomerangMonkey", [0; 3]);
        g.towers[t].flip = left;
        let red = g.bloon_kind("Red").unwrap();
        g.spawn(red, 200.0);
        for b in &mut g.bloons {
            b.hp = 1_000_000;
        }
        let (c, mut out) = (g.towers[t].pos, Vec::new());
        for _ in 0..120 {
            g.step();
            if let Some(p) = g.projectiles.first() {
                out.push([p.pos[0] - c[0], p.pos[1] - c[1]]);
            }
            if out.len() == 12 {
                break;
            }
        }
        out
    };
    let (right, left) = (path(false), path(true));
    assert_eq!((right.len(), left.len()), (12, 12));
    // Which side of the line from the tower to its end each goes round.
    let side = |v: &[[f32; 2]]| { let e = v[11]; let m = v[5]; e[0] * m[1] - e[1] * m[0] };
    assert!(side(&right) * side(&left) < 0.0, "{right:?} / {left:?}");
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn camo_first_takes_the_camo_bloon_behind() {
    // (The Skywarden's spot on #logs has a wall before the camo bloon.)
    // "SetCamoOn", TargetCamo.OnTsmThemeAction @0x181110610: prioritiseCamo the other way at each press.
    for (name, tiers) in [("DartMonkey", [0, 0, 2]), ("SniperMonkey", [0, 1, 0]), ("NinjaMonkey", [0; 3]), ("WizardMonkey", [0, 0, 2]), ("Desperado", [0, 1, 0]), ("SuperMonkey", [0, 0, 2]),
        ("MonkeyBuccaneer", [0, 0, 2]), ("Skywarden", [2, 0, 0]), ("IceMonkey", [2, 0, 3])] {
        for on in [false, true] {
            let mut g = if name == "Skywarden" { game() } else { logs() };
            g.sandbox = true;
            g.lives = 1e12;
            let t = by_the_track(&mut g, name, tiers, 30.0);
            let shown = g.tier(t).unwrap().attacks.iter().any(|a| a.camo_toggle());
            if !shown {
                panic!("{name}: no camo button");
            }
            g.towers[t].camo_prio = on;
            let (p, r, id) = (g.towers[t].pos, g.range(t).min(200.0), g.towers[t].id);
            let ds: Vec<f32> = (20..g.track.length() as usize / 2).map(|k| k as f32 * 2.0).filter(|&d| { let q = g.track.pos(d); (q[0] - p[0]).dhypot(q[1] - p[1]) < r * 0.85 }).collect();
            let kind = |g: &Game, n: &str| g.bloon_kind(n).unwrap();
            let (red, camo) = (kind(&g, "Red"), kind(&g, "RedCamo"));
            g.spawn(red, *ds.last().unwrap());
            g.spawn(camo, ds[0]);
            for b in &mut g.bloons {
                b.hp = 1_000_000;
            }
            let want = g.bloons[on as usize].id;
            let mut got = 0;
            for _ in 0..240 {
                g.step();
                let t = g.towers.iter().position(|o| o.id == id).unwrap();
                if let Some(w) = g.towers[t].weapons.iter().find(|w| w.aim_id != 0 && w.last != NEVER) {
                    got = w.aim_id;
                    break;
                }
            }
            let w = { let t = g.towers.iter().position(|o| o.id == id).unwrap(); g.towers[t].weapons.iter().map(|w| (w.aim_id, w.last)).collect::<Vec<_>>() };
            assert_eq!(got, want, "{name}, camo first {on}: {w:?} {p:?} {r} {:?}", g.bloons.iter().map(|b| (b.id, b.pos)).collect::<Vec<_>>());
        }
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn the_stances_change_range_and_rate() {
    // "LongStance" / "ShortStance": ZephyrSenseToggle.OnTsmThemeAction @0x1810eccc0 -> ToggleFocusStance.Activate @0x1810ddf40, lastSwapAt
    // @0x1810dec80. Skywarden's model: range x 1.25, rate x 1.25; Quincy's x 1.2, x 1.25.
    for (name, tiers, range, rate) in [("Skywarden", [2, 0, 0], 1.25f32, 1.25f32), ("Quincy", [10, 0, 0], 1.2, 1.25)] {
        let mut g = game();
        g.cash = 1e9;
        let t = tower(&mut g, name, if name == "Quincy" { [1, 0, 0] } else { tiers });
        while g.towers[t].tiers[0] < tiers[0] {
            g.add_hero_xp(t, 2000.0);
        }
        let st = g.tier(t).unwrap().stance.clone().unwrap();
        assert_eq!((st.range, st.rate), (range, rate), "{name}");
        g.step();
        let r = |g: &mut Game| { g.buffs = g.compute_buffs(); let at = g.tier(t).unwrap().attacks[0].clone(); g.buffs[t].attack_range(&at) };
        let short = r(&mut g);
        assert!(g.toggle_stance(t));
        assert!((r(&mut g) / short - range).abs() < 1e-3, "{name}: {} of {short}", r(&mut g));
        assert!(g.toggle_stance(t));
        assert_eq!(r(&mut g), short, "{name}");
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_subs_button_dives_and_comes_back_to_its_target_type() {
    // "MonkeySubSubmerge", SubmergedTarget.OnTsmThemeAction @0x181110080: to "Submerged", and back to the type it had.
    let mut g = logs();
    let t = by_the_track(&mut g, "MonkeySub", [3, 0, 0], 30.0);
    assert!(g.can_submerge(t));
    g.set_target(t, TargetMode::Close);
    g.towers[t].submerged = true;
    for _ in 0..30 {
        g.step();
    }
    g.towers[t].submerged = false;
    assert_eq!(g.towers[t].target, TargetMode::Close);
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn set_points_keep_to_their_range() {
    // ActionButton -> TargetSelectedPoint.SetTargetPosition @0x18111d130, IsPointInRangeOfAttack @0x18111c0e0 (distance^2 <= range^2, with
    // lockToInsideTowerRange only); "SelectDefault", TargetSelectedPointOrDefault.OnTsmThemeAction @0x18112d090: no point of its own again.
    for (name, tiers) in [("SpikeFactory", [0, 0, 2]), ("WizardMonkey", [1, 2, 0]), ("EngineerMonkey", [0, 1, 4]), ("Skywarden", [0, 2, 0]), ("Mermonkey", [0, 0, 4]),
        ("Gwendolin", [10, 0, 0]), ("ObynGreenfoot", [10, 0, 0]), ("Ezili", [7, 0, 0])] {
        let mut g = logs();
        let hero = tiers[0] > 5;
        let t = by_the_track(&mut g, name, if hero { [1, 0, 0] } else { tiers }, 30.0);
        while hero && g.towers[t].tiers[0] < tiers[0] {
            g.add_hero_xp(t, 2000.0);
        }
        g.step();
        let p = g.towers[t].pos;
        let locks: Vec<f32> = { let tr = g.tier(t).unwrap(); tr.attacks.iter().chain(g.ability_point_attacks(t)).filter(|a| a.point_lock).map(|a| g.buffs.get(t).map_or(a.range, |b| b.attack_range(a))).collect() };
        if g.target_modes(t).contains(&TargetMode::Point) {
            g.set_target(t, TargetMode::Point);
        }
        assert!(g.has_point_attack(t) || g.uses_point(t) || name == "Mermonkey", "{name} takes no point");
        if name == "Mermonkey" {
            // P-TOTEMPOINT: its Trance Totem is made anew at the point, within its range at 0-0-4; "SelectDefault" has it back.
            let totem = |g: &Game| g.towers.iter().find(|o| o.sub.as_ref().is_some_and(|s| s.spec.name == "TranceTotem")).map(|o| (o.id, o.pos)).unwrap();
            let (r, was) = (g.range(t), totem(&g));
            assert_eq!(was.1, p);
            assert!(!g.set_point(t, [p[0] + r + 1.0, p[1]]), "out of its {r}");
            let q = [p[0] + r - 1.0, p[1]];
            assert!(g.set_point(t, q));
            g.step();
            let moved = totem(&g);
            assert!(moved.0 != was.0 && moved.1 == q, "{moved:?}");
            g.default_point(t);
            g.step();
            assert_eq!((totem(&g).1, g.towers[t].point), (p, None));
            // (P-TOTEMCARRY: gone while a Heli carries the Mermonkey, a new one where it is put down.)
            (g.towers[t].redeploying, g.towers[t].rd_paused, g.towers[t].pos) = (true, true, q);
            g.step();
            assert!(!g.towers.iter().any(|o| o.sub.as_ref().is_some_and(|s| s.spec.name == "TranceTotem")));
            g.redeploy_enable(t);
            g.step();
            assert_eq!(totem(&g).1, g.towers[t].pos);
            continue;
        }
        if let Some(r) = locks.iter().copied().reduce(f32::min) {
            assert!(!g.set_point(t, [p[0] + r + 1.0, p[1]]), "{name}: out of its {r}");
            assert!(g.set_point(t, [p[0] + r - 1.0, p[1]]), "{name}: within its {r}");
            assert_eq!(g.towers[t].point, Some([p[0] + r - 1.0, p[1]]), "{name}");
        } else {
            assert!(name != "Mermonkey" && g.set_point(t, [100.0, 50.0]), "{name}: anywhere");
        }
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn rosalia_and_the_spirit_go_for_the_target_type_chosen() {
    // P-ROSATARGETS, RosaliaMovement.GetBloonTarget @0x1810b3ff0; SpiritTowerMovement.GetTarget @0x180d964c0: Corvus's own attack has no
    // weapon, his target type is the Spirit's.
    use TargetMode::*;
    for name in ["Rosalia", "Corvus"] {
        let mut g = tests_support::game();
        g.cash = 1e9;
        g.sandbox = true;
        let t = by_the_track(&mut g, name, [1, 0, 0], 30.0);
        g.step();
        let id = g.towers[t].id;
        let t = g.towers.iter().position(|o| o.id == id).unwrap();
        assert_eq!(g.target_modes(t), [First, Last, Close, Strong], "{name}");
        let p = g.towers[t].pos;
        let dist = |g: &Game, d: f32| { let q = g.track.pos(d); (q[0] - p[0]).dhypot(q[1] - p[1]) };
        let ds: Vec<f32> = (20..g.track.length() as usize / 2).map(|k| k as f32 * 2.0).filter(|&d| dist(&g, d) < 40.0).collect();
        let near = ds.iter().copied().min_by(|a, b| dist(&g, *a).total_cmp(&dist(&g, *b))).unwrap();
        let (first, last) = (*ds.last().unwrap(), ds[0]);
        let strong = ds.iter().copied().max_by(|a, b| { let gap = |x: f32| [first, last, near].iter().map(|y| (x - y).abs()).fold(f32::MAX, f32::min); gap(*a).total_cmp(&gap(*b)) }).unwrap();
        for (k, d) in [("Red", first), ("Red", last), ("Red", near), ("Rainbow", strong)] {
            let k = g.bloon_kind(k).unwrap();
            g.spawn(k, d);
        }
        let ids: Vec<u64> = g.bloons.iter().map(|b| b.id).collect();
        for b in &mut g.bloons {
            b.hp = 1_000_000;
        }
        g.step();
        g.step();
        let t = g.towers.iter().position(|o| o.id == id).unwrap();
        let p = g.towers[t].pos;
        let close = g.bloons.iter().min_by(|a, b| { let d = |b: &Bloon| (b.pos[0] - p[0]).dhypot(b.pos[1] - p[1]); d(a).total_cmp(&d(b)) }).unwrap().id;
        for (mode, want) in [(First, ids[0]), (Last, ids[1]), (Close, close), (Strong, ids[3])] {
            g.set_target(t, mode);
            let got = if name == "Rosalia" { g.rosalia_target(t) } else {
                let s = g.towers.iter().position(|o| o.sub.as_ref().is_some_and(|s| s.parent == id)).expect("his Spirit");
                g.spirit_target(s, t)
            };
            // (The Spirit's Close is from Corvus, as hers.)
            assert_eq!(got, Some(want), "{name} {mode:?} of {ids:?}");
        }
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn every_beast_merges_and_comes_back() {
    // BeastHandlerLeash.IsTowerValidForMerge @0x180cfdc70 (the other's tier at least its own, a maximum of 2 or more), GetTotalPowerForBeast
    // @0x180cfc560 (its own base and the merged one's), IsBeastLostThroughContribution @0x180cfd7d0: no beast of its own meanwhile.
    for path in 0..3 {
        for tier in 1..=4u8 {
            let mut g = logs();
            let handler = |g: &mut Game, tier: u8| {
                let def = g.tower_defs.iter().position(|(x, _)| x == "BeastHandler").unwrap();
                let mut tiers = [0; 3];
                tiers[path] = tier;
                // (The fish needs water in the handler's range.)
                for k in 0..60 * 40 {
                    let p = [(k % 60) as f32 * 5.0 - 148.0, (k / 60) as f32 * 5.0 - 98.0];
                    if g.can_place(def, p) && g.place_tiered(def, p, Some(tiers)) {
                        let id = g.towers.iter().rfind(|t| t.sub.is_none()).unwrap().id;
                        g.step();
                        let t = g.towers.iter().position(|o| o.id == id).unwrap();
                        if g.leashed_pet(t, 0).is_some() {
                            return id;
                        }
                        g.sell(t);
                        g.step();
                    }
                }
                panic!("no handler {tiers:?} with its beast");
            };
            let at = |g: &Game, id: u64| g.towers.iter().position(|o| o.id == id).unwrap();
            let (low, big) = (handler(&mut g, tier), handler(&mut g, tier.max(2)));
            let (a, b) = (at(&g, low), at(&g, big));
            let beast = ["Piranha", "Microraptor", "Gyrfalcon"][path];
            let own = [0, 1, 3, 8, 16];
            assert_eq!((g.beast_power(low, beast), g.beast_power(big, beast)), (own[tier as usize], own[tier.max(2) as usize]));
            assert_eq!(g.merge_ok(b, 0, a), tier > 1, "{beast} {tier}: a tier 1 beast takes none");
            assert!(g.merge_ok(a, 0, b), "{beast} {tier}");
            assert!(g.merge_beast(a, 0, b));
            g.step();
            assert_eq!(g.beast_power(big, beast), own[tier as usize] + own[tier.max(2) as usize], "{beast} {tier}");
            assert!(g.leashed_pet(at(&g, low), 0).is_none() && g.beast_lost(low, beast));
            assert!(!g.merge_ok(at(&g, big), 0, at(&g, low)), "not round in a circle");
            g.sell(at(&g, big));
            g.step();
            assert!(g.leashed_pet(at(&g, low), 0).is_some() && !g.beast_lost(low, beast), "{beast} {tier}: given back");
        }
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_spike_factorys_target_types_choose_the_part_of_the_track() {
    // CloseTargetTrack, SmartTargetTrack.GeneratePoints @0x180ddcda0 (closestSegToExitPerPath), AutoTargetTrack.GeneratePoints @0x180db19a0
    // (closestSegToSpawn), TargetSelectedPoint.GetTargets @0x18111be50.
    use TargetMode::*;
    let mut far = Vec::new();
    for mode in ["CloseTrack", "SmartTrack", "AutoTrack", "Point"] {
        let mode = TargetMode::parse(mode).unwrap();
        let mut g = logs();
        let t = by_the_track(&mut g, "SpikeFactory", [0, 0, 2], 30.0);
        let (p, r) = (g.towers[t].pos, g.range(t));
        assert!(g.target_modes(t).contains(&mode), "{mode:?} of {:?}", g.target_modes(t));
        g.set_target(t, mode);
        let near = |g: &Game, q: [f32; 2]| (0..g.track.length() as usize).map(|d| d as f32).min_by(|a, b| {
            let e = |d: f32| { let w = g.track.pos(d); (w[0] - q[0]).dhypot(w[1] - q[1]) };
            e(*a).total_cmp(&e(*b))
        }).unwrap();
        let inside: Vec<f32> = (10..g.track.length() as usize).map(|d| d as f32).filter(|&d| { let q = g.track.pos(d); (q[0] - p[0]).dhypot(q[1] - p[1]) <= r }).collect();
        let spot = g.track.pos(inside[inside.len() / 2]);
        if mode == Point {
            assert!(g.set_point(t, spot));
        }
        g.round = 10;
        g.start_round();
        g.pending.clear();
        let red = g.bloon_kind("Red").unwrap();
        // (Past the spikes, for the round to go on.)
        g.spawn(red, inside.last().unwrap() + 20.0);
        g.bloons[0].hp = 1_000_000;
        for _ in 0..600 {
            g.step();
        }
        let ends: Vec<[f32; 2]> = g.projectiles.iter().map(|q| q.pos).collect();
        assert!(ends.len() > 2, "{mode:?}: {} thrown", ends.len());
        // (The last of them may still fly.)
        let ends = &ends[..ends.len() - 1];
        let along = ends.iter().map(|&q| near(&g, q)).sum::<f32>() / ends.len() as f32;
        let away = ends.iter().map(|&q| (q[0] - p[0]).dhypot(q[1] - p[1])).sum::<f32>() / ends.len() as f32;
        let off = ends.iter().map(|&q| (q[0] - spot[0]).dhypot(q[1] - spot[1])).sum::<f32>() / ends.len() as f32;
        far.push((mode, along, away, off, inside[0], *inside.last().unwrap()));
    }
    let [close, smart, auto, point] = &far[..] else { unreachable!() };
    let say = format!("{far:?}");
    assert!(close.2 < smart.2 && close.2 < auto.2, "Close is the nearest to it: {say}");
    assert!(smart.1 > auto.1 && smart.5 - smart.1 < 25.0, "Smart is by the exit: {say}");
    assert!(auto.1 - auto.4 < 25.0, "Auto is by the entrance: {say}");
    assert!(point.3 < 15.0, "Set is at the spot: {say}");
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_necromancers_undead_leave_from_the_segment_chosen() {
    // "UnpoppedArmySetTarget": NecromancerTargetTrackWithinRange.ApplyTargetTypeData @0xde9cd0 in an older build: the segment in range that
    // is nearest to the click.
    let mut g = logs();
    let t = by_the_track(&mut g, "WizardMonkey", [0, 0, 4], 30.0);
    assert!(g.is_necro(t));
    let (p, r) = (g.towers[t].pos, g.range(t));
    let inside: Vec<f32> = (10..g.track.length() as usize).map(|d| d as f32).filter(|&d| { let q = g.track.pos(d); (q[0] - p[0]).dhypot(q[1] - p[1]) < r * 0.8 }).collect();
    for d in [inside[0], inside[inside.len() / 2], *inside.last().unwrap()] {
        let q = g.track.pos(d);
        g.necro_select(t, q);
        let m = g.necro_marker(t).expect("a segment");
        assert!((m[0] - q[0]).dhypot(m[1] - q[1]) < 7.0, "{m:?} for {q:?}");
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn banks_pay_what_they_hold() {
    // "Collect" / "CollectAll", Bank.Collect @0x1810206a0: the whole balance, the bank empty; nothing from an empty one.
    let mut g = game();
    g.cash = 1e9;
    let ids: Vec<u64> = (0..2).map(|_| { let t = tower(&mut g, "BananaFarm", [0, 3, 0]); g.towers[t].id }).collect();
    let at = |g: &Game, id: u64| g.towers.iter().position(|o| o.id == id).unwrap();
    let (a, b) = (at(&g, ids[0]), at(&g, ids[1]));
    (g.towers[a].bank, g.towers[b].bank, g.cash) = (1234.0, 500.0, 0.0);
    g.collect_bank(a);
    assert_eq!((g.cash, g.towers[a].bank, g.towers[b].bank), (1234.0, 0.0, 500.0));
    // (Collect All is every bank with a balance, one by one.)
    for t in (0..g.towers.len()).filter(|&t| g.towers[t].bank > 0.0).collect::<Vec<_>>() {
        g.collect_bank(t);
    }
    assert_eq!((g.cash, g.towers[b].bank), (1734.0, 0.0));
    g.collect_bank(a);
    assert_eq!(g.cash, 1734.0);
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn the_engineer_paragons_overclock_reaches_the_towers_beside() {
    // "Paragon Overclock", Overclock.Activate @0x18117e390 with isParagonMode, IsBanned @0x18117efe0: 3600 frames for the tower picked, a
    // quarter for a Paragon, 1800 for those within 30 of it; not itself.
    let mut g = game();
    g.cash = 1e9;
    g.sandbox = true;
    for p in 0..3 {
        let mut tiers = [0; 3];
        tiers[p] = 5;
        tower(&mut g, "EngineerMonkey", tiers);
    }
    let t = g.towers.iter().rposition(|t| t.sub.is_none()).unwrap();
    assert!(g.buy_paragon(t, 0.0));
    let para = g.towers.iter().position(|x| x.paragon.is_some()).unwrap();
    let pid = g.towers[para].id;
    let mut darts = Vec::new();
    for _ in 0..3 {
        let t = tower(&mut g, "DartMonkey", [0; 3]);
        darts.push(g.towers[t].id);
    }
    for _ in 0..400 {
        g.step();
    }
    let at = |g: &Game, id: u64| g.towers.iter().position(|o| o.id == id).unwrap();
    let c = g.towers[at(&g, darts[0])].pos;
    let (b, far) = (at(&g, darts[1]), at(&g, darts[2]));
    g.towers[b].pos = [c[0] + 29.0, c[1]];
    g.towers[far].pos = [c[0] + 31.0, c[1]];
    let para = at(&g, pid);
    g.towers[para].ability_cd.clear();
    let name = "Paragon Overclock";
    assert!(!g.ability_target_valid(name, para), "not itself");
    let d = at(&g, darts[0]);
    assert!(g.activate_ability_on(name, d));
    let o = g.towers[d].overclock.expect("overclocked");
    assert_eq!((o.0, o.3), (0.6, 3600.0));
    g.step();
    assert_eq!(g.towers[at(&g, darts[1])].overclock.map(|o| (o.0, o.3.round())).map(|o| (o.0, o.1 > 1790.0 && o.1 <= 1800.0)), Some((0.6, true)), "within 30");
    assert!(g.towers[at(&g, darts[2])].overclock.is_none(), "31 away");
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_bloonscrappers_patrol_takes_two_points_in_its_range() {
    // Its ActionButton: PatrolPointsSettingModel.GetTargetTypeCustomInputClass @0x1815c6a10 (SelectMultiPointInput), two points.
    let mut g = game();
    g.cash = 1e9;
    let t = tower(&mut g, "Bloonscrapper", [0, 0, 5]);
    assert!(g.target_modes(t).contains(&TargetMode::Patrol));
    g.set_target(t, TargetMode::Patrol);
    assert!(g.takes_point(t));
    let (c, lock) = (g.towers[t].pos, g.patrol_model(t).unwrap().lock);
    let far = [if c[0] > 0.0 { c[0] - 200.0 } else { c[0] + 200.0 }, c[1]];
    assert_eq!(g.patrol_point_allowed(t, far), !lock);
    let pts = [[c[0] - 15.0, c[1]], [c[0] + 15.0, c[1]]];
    assert!(g.patrol_click(t, pts[0]));
    assert!(!g.towers[t].patrol_set, "one point is not enough");
    assert!(g.patrol_click(t, pts[1]));
    assert_eq!(g.towers[t].patrol, pts);
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_heros_ability_goes_to_the_point_set() {
    // P-ABILSETPOINT: InGame.GetCustomInputAttacks @0x180dd1460, UnityToSimulation.GetTargetTypeCustomInputData @0x1807dcc40.
    for (name, level, ability) in [("Gwendolin", 3, "Cocktail of Fire"), ("ObynGreenfoot", 10, "Wall of Trees"), ("Ezili", 7, "Sacrificial Totem")] {
        let mut g = game();
        g.cash = 1e9;
        g.sandbox = true;
        g.lives = 1e12;
        let t = by_the_track(&mut g, name, [1, 0, 0], 30.0);
        while g.towers[t].tiers[0] < level {
            g.add_hero_xp(t, 2000.0);
        }
        g.round = 20;
        g.start_round();
        for _ in 0..30 {
            g.step();
        }
        let (id, p) = (g.towers[t].id, g.towers[t].pos);
        let spot = [p[0] + if p[0] > 0.0 { -24.0 } else { 24.0 }, p[1]];
        assert!(g.towers[t].point.is_some_and(|q| q != spot), "{name} begins with a point on the track");
        assert!(g.set_point(t, spot), "{name}");
        g.towers[t].ability_cd.clear();
        let had: Vec<[f32; 2]> = g.projectiles.iter().map(|q| q.pos).chain(g.towers.iter().map(|o| o.pos)).collect();
        assert!(g.activate_ability(ability), "{name}");
        let mut best = f32::MAX;
        for _ in 0..150 {
            g.step();
            for q in g.projectiles.iter().map(|q| q.pos).chain(g.towers.iter().filter(|o| o.id != id).map(|o| o.pos)) {
                if !had.contains(&q) {
                    best = best.dmin((q[0] - spot[0]).dhypot(q[1] - spot[1]));
                }
            }
        }
        assert!(best < 2.0, "{name}: {best} from the point");
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_creepy_idol_blows_back_every_fourth_bloon_and_stops_moabs() {
    // P-IDOLWIND: WindyZone.BloonEnter @0x1810ec020, oneInHowMany 4: the 1st and the 5th of six Reds, 100 to 200 back; the V2 idol the
    // 4th MOAB, 3 seconds (stunDurationMoab), where the first idol takes none.
    for (name, kind, count, want) in [("CreepyIdolTower", "Red", 6usize, vec![0usize, 4]), ("CreepyIdolTower", "Moab", 5, vec![]), ("CreepyIdolTowerV2", "Moab", 5, vec![3])] {
        let mut g = logs();
        let def = g.tower_defs.iter().position(|(n, _)| n == "Geraldo").unwrap();
        let ger = super::tests_support::place_near(&mut g, def, 300.0);
        let ger = g.towers[ger].id;
        let mid = g.track.length() * 0.5;
        let spec = g.item_tower(name, "CreepyIdol", None).unwrap();
        let at = g.track.pos(mid);
        g.spawn_sub(spec, at, ger, false);
        let k = g.by_name[kind];
        let ids: Vec<u64> = (0..count).map(|n| g.spawn_on(k, mid - 45.0 - 15.0 * n as f32, 0)).collect();
        let far = |g: &Game| ids.iter().map(|id| g.bloons.iter().find(|b| b.id == *id).map_or(f32::NAN, |b| b.dist)).collect::<Vec<_>>();
        let (mut last, mut hit) = (far(&g), vec![]);
        for _ in 0..240 {
            g.step();
            let now = far(&g);
            for n in 0..count {
                let stopped = g.bloons.iter().any(|b| b.id == ids[n] && b.effects.iter().any(|e| *e.id == *"WindZoneSlow"));
                if (now[n] < last[n] - 0.5 || stopped) && !hit.contains(&n) {
                    hit.push(n);
                }
            }
            last = now;
        }
        assert_eq!(hit, want, "{name} {kind} {last:?}");
    }
}
