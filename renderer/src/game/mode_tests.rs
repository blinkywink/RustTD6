//! What the game modes change, read from their Mutate methods, where no recording shows it.
use super::button_tests::tower;
use super::tests_support::place_near;
use super::*;

/// A match in game.json's mode `mode`, on map `map`, with money and lives, `edit` on its data first.
fn in_mode_on(map: &str, mode: &str, edit: impl FnOnce(&mut serde_json::Value)) -> Game {
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted"));
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root.join("game/game.json")).unwrap()).unwrap();
    edit(&mut v);
    let mut d: crate::data::GameData = serde_json::from_value(v).unwrap();
    if !map.is_empty() {
        d.map = serde_json::from_str(&std::fs::read_to_string(root.join(format!("maps/{map}/map.json"))).unwrap()).unwrap();
    }
    assert!(d.modes.contains_key(mode), "{mode}");
    d.mode = mode.into();
    let mut g = Game::new(d);
    g.coop_stock_cash = None;
    g.cash = 1e9;
    g.lives = 1e12;
    g
}

fn in_mode(mode: &str) -> Game {
    in_mode_on("", mode, |_| {})
}

fn hero(g: &mut Game, name: &str) -> usize {
    let def = g.tower_defs.iter().position(|(n, _)| n == name).unwrap();
    let t = place_near(g, def, 300.0);
    g.add_hero_xp(t, 1e8);
    t
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn the_modes_have_the_games_names() {
    // P-GAMEMODE: what the game compares with "Clicks", "Deflation" and "HalfCash".
    for (ours, games) in [("CHIMPS", "Clicks"), ("Easy Deflation", "Deflation"), ("Hard HalfCash", "HalfCash"), ("Impoppable", "Impoppable"), ("Medium", "Medium")] {
        assert_eq!(in_mode(ours).game_mode(), games);
    }
    // DisableContinueModModel; IsFastTrackAllowed @0x180e0a2c0.
    for (mode, free) in [("CHIMPS", false), ("Easy Deflation", false), ("Hard HalfCash", true), ("Impoppable", true), ("Hard", true)] {
        let g = in_mode(mode);
        assert_eq!((g.continue_enabled(), g.fast_track_allowed()), (free, free), "{mode}");
    }
    // ContinueAction_Impl @0x1807d5920: the price x 10, x 5 in Half Cash.
    for (mode, times) in [("Hard", 10.0), ("Hard HalfCash", 5.0)] {
        let mut g = in_mode(mode);
        g.cash = 0.0;
        let cost = g.continue_cost() as f64;
        g.continue_after_defeat();
        assert_eq!(g.cash, cost * times, "{mode}");
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn geraldos_shop_leaves_out_what_the_mode_bans() {
    // P-ITEMMODE, GeraldoShopMenuItemUi.ModeDisabled @0x180ed12c0.
    for (mode, off) in [("Hard", vec![]), ("CHIMPS", vec!["Fertilizer", "RareQuincyActionFigure"]), ("Easy Deflation", vec!["RareQuincyActionFigure"]),
        ("Medium MilitaryOnly", vec!["WornHerosCape"]), ("Hard MagicOnly", vec!["WornHerosCape"]), ("Easy PrimaryOnly", vec![])] {
        let mut g = in_mode(mode);
        hero(&mut g, "Geraldo");
        let mut shut: Vec<String> = (0..g.geraldo_items.len()).filter(|&i| !g.item_unlocked(i)).map(|i| g.geraldo_items[i].name.clone()).collect();
        shut.sort();
        assert_eq!(shut, off, "{mode}");
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn nourishment_pays_all_of_it_in_half_cash_and_is_off_in_chimps_and_deflation() {
    // P-NOURISHWHOLE: CorvusManager.CanSpellBeCast @0x1812d3290, Nourishment.Cast @0x1812fe080.
    let nourish = super::corvus::spell::NOURISHMENT;
    let mut paid = vec![];
    for (mode, can) in [("Hard", true), ("Hard HalfCash", true), ("CHIMPS", false), ("Easy Deflation", false)] {
        let mut g = in_mode(mode);
        let t = hero(&mut g, "Corvus");
        g.start_round();
        for _ in 0..30 {
            g.step();
        }
        let id = g.towers[t].id;
        g.corvus_mut(id).mana = 333;
        assert_eq!(g.corvus_can_cast(t, nourish), can, "{mode}");
        let cash = g.cash;
        g.corvus_cast(t, nourish);
        paid.push(g.cash - cash);
    }
    assert!(paid[0] > 0.0 && paid[1] == paid[0] && paid[2..] == [0.0, 0.0], "{paid:?}");
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_trade_empire_in_half_cash_and_deflation() {
    // P-FAVOUREDWHOLE, P-DEFLATIONTRADE: ModifyAllCashModModel @0x181489920 leaves cashPerRoundPerFavouredTrades; DeflationModel
    // @0x181480860 takes the whole TradeEmpireBuffModel off.
    for (mode, tier, pays) in [("Hard", 3, 10.0), ("Hard", 4, 20.0), ("Hard HalfCash", 3, 5.0), ("Hard HalfCash", 4, 20.0), ("Easy Deflation", 4, 0.0)] {
        let mut g = in_mode_on("logs", mode, |_| {});
        let def = g.tower_defs.iter().position(|(n, _)| n == "MonkeyBuccaneer").unwrap();
        for c in [5u8, tier] {
            let (mut x, mut ok) = (-140.0f32, false);
            'spot: while x < 140.0 {
                let mut y = -110.0f32;
                while y < 110.0 {
                    if g.place_tiered(def, [x, y], Some([0, 0, c])) {
                        ok = true;
                        break 'spot;
                    }
                    y += 5.0;
                }
                x += 5.0;
            }
            assert!(ok, "water for a ship");
        }
        g.buffs = g.compute_buffs();
        let t = g.towers.iter().position(|t| t.tiers == [0, 0, tier]).unwrap();
        let b = &g.buffs[t];
        assert_eq!(b.te_cash as f64 * g.cash_mult, pays, "{mode} {tier}");
        assert_eq!(b.te_icons.is_empty(), mode == "Easy Deflation", "{mode}");
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn jungles_bounty_by_mode() {
    // P-BOUNTYCASHMOD: maxCashGeneration isn't halved, the amounts are; CanUseAbility @0x181155bd0 is false without any.
    for (mode, want) in [("Hard", Some(100.0)), ("Hard HalfCash", Some(60.0)), ("Easy Deflation", None), ("CHIMPS", None)] {
        let mut g = in_mode_on("", mode, |d| {
            let all = d["tower_tiers"]["Druid"]["tiers"]["040"]["abilities"].as_array_mut().unwrap();
            let b = &mut all.iter_mut().find(|a| a["bounty"].is_object()).unwrap()["bounty"];
            (b["base"], b["max"], b["towers"]) = (120.0.into(), 100.0.into(), serde_json::json!([]));
        });
        let t = tower(&mut g, "Druid", [0, 4, 0]);
        g.start_round();
        for _ in 0..30 {
            g.step();
        }
        let name = g.tier(t).unwrap().abilities.iter().find(|a| a.bounty.is_some()).unwrap().name.clone();
        g.towers[t].ability_cd.clear();
        g.cash = 0.0;
        assert_eq!(g.activate_ability(&name), want.is_some(), "{mode}");
        assert_eq!(g.cash, want.unwrap_or(0.0), "{mode}");
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn income_abilities_have_no_button_in_chimps() {
    // P-NOINCOMEHIDDEN: AbilityModel.IsHiddenWhenNoIncome @0x1815b9fb0.
    for (name, tiers, left) in [("SniperMonkey", [0, 4, 0], vec!["AmmoSwap"]), ("SniperMonkey", [0, 5, 0], vec!["Tier5AmmoSwap"]), ("HeliPilot", [0, 5, 0], vec!["Redeploy", "Special Poperations"]),
        ("Druid", [0, 4, 0], vec!["Vine Crush"])] {
        let names = |mode: &str| {
            let mut g = in_mode(mode);
            let t = tower(&mut g, name, tiers);
            let shown: Vec<String> = g.tower_ability_menu(t).iter().map(|a| a.name.clone()).collect();
            let bar: Vec<String> = g.ability_groups().iter().map(|a| a.name.clone()).collect();
            (shown, bar)
        };
        let (hard, chimps) = (names("Hard"), names("CHIMPS"));
        assert!(hard.1.len() > chimps.1.len(), "{name}: {hard:?} {chimps:?}");
        assert!(chimps.1.iter().all(|a| left.contains(&a.as_str())) && chimps.0.iter().all(|a| left.contains(&a.as_str())), "{name}: {chimps:?}");
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_mines_reward_is_whole_in_every_mode() {
    // P-REMOVEREWARD: RoundRemoveable.OnRoundEnd @0x1812b0ea0, the map's cashReward.
    for mode in ["Hard", "Hard HalfCash", "Easy Deflation", "CHIMPS"] {
        let mut g = in_mode_on("threeminesaround", mode, |_| {});
        assert!(g.restore_removing(5, 1));
        g.cash = 0.0;
        g.logic_round_end();
        assert_eq!(g.cash, 870.0, "{mode}");
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_scrap_deposit_comes_back_whole_in_half_cash() {
    // P-SCRAPDEPOSITMODE: ConvertScrapToCash @0x18102ba50.
    let mut g = in_mode("Hard HalfCash");
    let t = tower(&mut g, "Bloonscrapper", [0, 4, 0]);
    g.cash = 1000.0;
    g.bank_deposit(t);
    assert_eq!(g.cash, 0.0);
    let left = g.scrappers[&g.towers[t].id].deposited as f64;
    assert!(left > 0.0);
    g.scrap_to_cash(t);
    assert_eq!(g.cash, left);
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_farm_counts_what_half_cash_pays() {
    // P-EARNEDMODE: the CashModel's minimum and maximum are halved, so are the text and cashEarned.
    let earned = |mode: &str| {
        let mut g = in_mode(mode);
        let t = tower(&mut g, "BananaFarm", [0, 0, 5]);
        g.sandbox = true;
        g.start_round();
        g.cash = 0.0;
        for _ in 0..1800 {
            g.step();
        }
        (g.towers[t].cash_earned, g.stats.eco, g.text_fx.iter().map(|x| x.2.clone()).next())
    };
    let (full, half) = (earned("Hard"), earned("Hard HalfCash"));
    assert!(full.0 > 0.0 && half.0 * 2.0 == full.0 && half.1 * 2.0 == full.1, "{full:?} {half:?}");
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn deflation_takes_five_powers() {
    // P-DEFLATIONPOWERS: DeflationModel.Mutate @0x181480860, PowerButton.ModeDisabled @0x180e51c30.
    let all = ["CashDrop", "BananaFarmer", "BananaFarmerPro", "Thrive", "Skeletor", "TechBot", "RoadSpikes", "MonkeyBoost"];
    let ok = |mode: &str| { let g = in_mode(mode); all.iter().filter(|p| g.power_allowed(p)).copied().collect::<Vec<_>>() };
    assert_eq!(ok("Hard"), all);
    assert_eq!(ok("Easy Deflation"), ["TechBot", "RoadSpikes", "MonkeyBoost"]);
}
