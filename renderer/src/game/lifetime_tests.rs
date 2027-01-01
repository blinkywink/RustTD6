//! What a match counts for the profile's Overall Stats (lifetime.rs), row by row, and that it is
//! added once.
use super::*;
use crate::lifetime::{self, Change, KEYS, Life, Rules, Run};
use crate::local_profile::Profile;

const ALL: Rules = Rules { recorded: true, gifts: true };

fn def(g: &Game, id: &str) -> usize {
    g.tower_defs.iter().position(|d| d.0 == id).unwrap()
}
fn put(g: &mut Game, id: &str) -> usize {
    let d = def(g, id);
    (1..20).find_map(|k| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tests_support::place_near(g, d, 60.0 * k as f32))).ok()).unwrap()
}
fn row(p: &Profile, id: &str) -> u64 {
    crate::frontend::account_preview::overall_value(&crate::local_profile::preview_of(p.clone()), id) as u64
}
fn n(g: &Game, key: &str) -> u64 {
    g.my_life(0).n[KEYS.iter().position(|k| *k == key).unwrap()]
}

/// Each row of the page shows its own count, and only that one.
#[test]
fn every_row_shows_its_own_count() {
    let rows = [
        ("totalTowersPlaced", "totalTowersPlaced"), ("bloonsPopped", "bloonsPopped"), ("camosPopped", "camosPopped"), ("regrowPopped", "regrowPopped"),
        ("leadPopped", "leadPopped"), ("purplesPopped", "purplesPopped"), ("ceramicsPopped", "ceramicsPopped"), ("moabsPopped", "moabsPopped"),
        ("bfbsPopped", "bfbsPopped"), ("zomgsPopped", "zomgsPopped"), ("ddtsPopped", "ddtsPopped"), ("badsPopped", "badsPopped"),
        ("bossesPopped", "bossesPopped"), ("damageDoneToBosses", "damageDoneToBosses"), ("bloonsLeaked", "bloonsLeaked"),
        ("totalAbilitiesActivated", "totalAbilitiesActivated"), ("totalPowersActivated", "totalPowersActivated"), ("instaMonkeysUsed", "instaMonkeysUsed"),
        ("necroBloonsReanimated", "necroBloons"), ("transformingTonics", "transformingTonics"),
    ];
    assert_eq!(rows.map(|r| r.0), KEYS);
    let ids = crate::frontend::account_preview::overall_rows();
    for (i, (_, id)) in rows.iter().enumerate() {
        let (mut p, mut c) = (Profile::default(), Change::default());
        c.n[i] = 7;
        lifetime::apply(&mut p, &c);
        for other in &ids {
            assert_eq!(row(&p, other), if other == id { 7 } else { 0 }, "{id}: {other}");
        }
    }
    let mut p = Profile { overall_migrated: true, ..Default::default() };
    lifetime::apply(&mut p, &Change { cash: 12.75, gifted: 30.0, ..Default::default() });
    assert_eq!((row(&p, "cashEarned"), row(&p, "cashGifted")), (12, 30));
    lifetime::started(&mut p);
    crate::local_profile::count_game(&mut p, true);
    crate::local_profile::raise_round(&mut p, 63);
    lifetime::completed_round(&mut p, true, false, 41);
    lifetime::completed_round(&mut p, true, false, 12);
    lifetime::completed_round(&mut p, false, true, 55);
    assert_eq!(["gamesPlayed", "completedGame", "highestSeenRound", "highestSeenRoundCurrentVersion", "highestRoundCHIMPS", "highestRoundDeflation"].map(|r| row(&p, r)), [1, 1, 63, 63, 41, 55]);
    // No daily rewards, daily challenges or Odysseys here: as a player without any.
    assert_eq!(["dailysOpened", "challengesCompleted", "totalCompletedOdysseys"].map(|r| row(&p, r)), [0; 3]);
    p.money_earned = 90;
    assert_eq!(row(&p, "lifetimeTrophies"), 90);
    // Another BTD6 version: that row starts again, the other stays.
    p.round_version = "1.0".into();
    assert_eq!((row(&p, "highestSeenRound"), row(&p, "highestSeenRoundCurrentVersion")), (63, 0));
}

#[test]
fn coop_pops_are_in_both_rows() {
    let (mut p, mut c) = (Profile::default(), Change { coop: true, ..Default::default() });
    c.n[lifetime::POPS] = 9;
    lifetime::apply(&mut p, &c);
    c.coop = false;
    lifetime::apply(&mut p, &c);
    assert_eq!((row(&p, "bloonsPopped"), row(&p, "coopBloonsPopped")), (18, 9));
}

/// A profile from before: wins and losses, the named monkeys' counts and the medals, once.
#[test]
fn an_old_profile_starts_from_what_it_knows_once() {
    let mut p = Profile { wins: 3, losses: 2, highest_round: 98, ..Default::default() };
    crate::local_profile::add_named_stats(&mut p, "DartMonkey1", &[("timesPlaced", 4), ("totalPopCount", 100), ("totalCoopPopCount", 20), ("leadBloonsPopped", 5)]);
    crate::local_profile::add_named_stats(&mut p, "Quincy", &[("timesPlaced", 2), ("totalPopCount", 10)]);
    crate::local_profile::record_result(&mut p, "Logs", "CHIMPS", false, true, false);
    for _ in 0..2 {
        lifetime::migrate(&mut p);
        assert_eq!(["gamesPlayed", "completedGame", "highestSeenRound", "highestSeenRoundCurrentVersion", "totalTowersPlaced", "bloonsPopped", "coopBloonsPopped", "leadPopped", "highestRoundCHIMPS", "highestRoundDeflation"]
            .map(|r| row(&p, r)), [5, 3, 98, 98, 6, 130, 20, 5, 100, 0]);
    }
    let shop = [("DartMonkey", false), ("Quincy", true)].map(|(id, hero)| (id.to_owned(), hero, format!("{id}-icon")));
    let top = lifetime::top(&p, &shop, |id| id.to_owned());
    assert_eq!(top["towers"], serde_json::json!([{"id": "DartMonkey", "icon": "DartMonkey-icon", "count": 4}]));
    assert_eq!(top["heroes"][0]["count"], 2);
}

/// The lists know every hero, not only the one the game data was made with.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn every_hero_can_be_a_top_hero() {
    let shop = crate::local_profile::shop(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted")));
    let g = tests_support::game();
    for h in g.heroes.iter() {
        let mut p = Profile::default();
        p.heroes_placed.insert(h.id.clone(), 2);
        assert_eq!(lifetime::top(&p, shop, |id| id.to_owned())["heroes"][0]["id"], h.id.as_str());
    }
    assert!(shop.iter().filter(|s| s.1).count() >= 18 && shop.iter().filter(|s| !s.1).count() > 20);
}

/// PopulateTowers: three at most, most placed first; heroes apart.
#[test]
fn the_top_lists_are_the_three_placed_most() {
    let mut p = Profile { overall_migrated: true, ..Default::default() };
    for (id, n) in [("A", 1), ("B", 5), ("C", 3), ("D", 4)] {
        p.towers_placed.insert(id.into(), n);
    }
    p.heroes_placed.insert("Captain Churchill".into(), 2);
    p.heroes_placed.insert("CaptainChurchill".into(), 3);
    let shop: Vec<_> = ["A", "B", "C", "D", "E"].iter().map(|s| (s.to_string(), false, s.to_string())).chain([("CaptainChurchill".to_string(), true, "H".to_string())]).collect();
    let top = lifetime::top(&p, &shop, |_| "Captain Churchill".into());
    assert_eq!(top["towers"].as_array().unwrap().iter().map(|r| r["id"].as_str().unwrap()).collect::<Vec<_>>(), ["B", "D", "C"]);
    assert_eq!((top["heroes"].as_array().unwrap().len(), &top["heroes"][0]["count"]), (1, &serde_json::json!(5)));
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_match_is_added_once() {
    let g = tests_support::game();
    let mut now = Life::default();
    now.n[lifetime::POPS] = 100;
    now.cash = 50.0;
    now.place(def(&g, "DartMonkey"));
    let mut run = Run::new(ALL);
    let first = run.take(now.clone(), 5.0, &g, true).unwrap();
    assert_eq!((first.n[lifetime::POPS], first.cash, first.gifted, first.towers["DartMonkey"]), (100, 50.0, 5.0, 1));
    // Lost, then left; or won, Freeplay, then lost: only what came after.
    assert_eq!(run.take(now.clone(), 5.0, &g, true), None);
    now.n[lifetime::POPS] = 130;
    now.place(def(&g, "DartMonkey"));
    let more = run.take(now.clone(), 5.0, &g, true).unwrap();
    assert_eq!((more.n[lifetime::POPS], more.cash, more.towers["DartMonkey"]), (30, 0.0, 1));
    // A restart counts from nothing again.
    run.restart();
    let mut again = Life::default();
    again.n[lifetime::POPS] = 7;
    assert_eq!(run.take(again, 0.0, &g, false).unwrap().n[lifetime::POPS], 7);
    // A loaded save's counts are in already.
    let mut run = Run::new(ALL);
    run.skip(now.clone(), 0.0);
    assert_eq!(run.take(now.clone(), 0.0, &g, false), None);
    // Mods: nothing; a player's challenge: only what was given away.
    assert_eq!(Run::new(Rules::default()).take(now.clone(), 5.0, &g, true), None);
    let gift = Run::new(Rules { recorded: false, gifts: true }).take(now, 5.0, &g, true).unwrap();
    assert_eq!(gift, Change { gifted: 5.0, coop: true, ..Default::default() });
}

#[test]
fn named_monkeys_are_added_once() {
    let now = |pops| std::collections::BTreeMap::from([("DartMonkey1".to_string(), std::collections::BTreeMap::from([("timesPlaced", 1), ("totalPopCount", pops)]))]);
    let mut run = Run::new(ALL);
    assert_eq!(run.take_named(now(10)), [("DartMonkey1".to_string(), vec![("timesPlaced", 1), ("totalPopCount", 10)])]);
    assert_eq!(run.take_named(now(25)), [("DartMonkey1".to_string(), vec![("timesPlaced", 0), ("totalPopCount", 15)])]);
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_round_is_seen_as_it_starts() {
    let mut g = tests_support::game();
    let mut run = Run::new(ALL);
    assert_eq!(run.seen(&g), None);
    g.start_round();
    assert_eq!((run.seen(&g), run.seen(&g)), (Some(g.round + 1), None));
    assert_eq!(Run::new(Rules::default()).seen(&g), None);
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn pops_count_by_the_hit_bloon() {
    let mut g = tests_support::game();
    let kinds = [("Lead", "leadPopped"), ("Purple", "purplesPopped"), ("Ceramic", "ceramicsPopped"), ("Moab", "moabsPopped"), ("Bfb", "bfbsPopped"),
        ("Zomg", "zomgsPopped"), ("Ddt", "ddtsPopped"), ("Bad", "badsPopped")];
    let mut layers = 0;
    for (tag, key) in kinds {
        let k = g.defs.iter().position(|d| !d.is_boss && d.tags.iter().any(|x| x == tag)).unwrap();
        g.track_pops(k, false, 3);
        layers += 3;
        assert_eq!((n(&g, key), n(&g, "bloonsPopped")), (1, layers), "{tag}: one, and its layers");
    }
    let red = g.defs.iter().position(|d| d.tags.is_empty() || !d.tags.iter().any(|x| x == "Grow")).unwrap();
    g.track_pops(red, true, 4);
    let grow = g.defs.iter().position(|d| d.tags.iter().any(|x| x == "Grow")).unwrap();
    g.track_pops(grow, false, 2);
    assert_eq!((n(&g, "camosPopped"), n(&g, "regrowPopped")), (4, 2), "by layers");
    if let Some(boss) = g.defs.iter().position(|d| d.tags.iter().any(|x| x == "Boss")) {
        let bads = n(&g, "badsPopped");
        g.track_pops(boss, false, 1);
        assert_eq!((n(&g, "bossesPopped"), n(&g, "badsPopped")), (1, bads));
    }
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn towers_instas_leaks_and_cash_count() {
    let mut g = tests_support::game();
    g.cash = 1e6;
    put(&mut g, "DartMonkey");
    assert_eq!(n(&g, "totalTowersPlaced"), 1);
    let dart = def(&g, "DartMonkey");
    let at = (-28..=28).flat_map(|x| (-20..=20).map(move |z| [x as f32 * 5.0, z as f32 * 5.0])).find(|&p| g.can_place_insta(dart, [2, 0, 0], p)).unwrap();
    assert!(g.place_insta(dart, [2, 0, 0], at));
    assert_eq!((n(&g, "totalTowersPlaced"), n(&g, "instaMonkeysUsed")), (2, 1));
    assert_eq!(g.my_life(0).placed, [(dart as u32, 2)]);
    // The whole leak damage of the bloon, not one.
    let moab = g.by_name["Moab"];
    let damage = g.total_leak(moab) as u64;
    assert!(damage > 100);
    g.record_leak(moab);
    assert_eq!(n(&g, "bloonsLeaked"), damage);
    let had = g.my_life(0).cash;
    g.earn(25.0);
    assert_eq!(g.my_life(0).cash - had, 25.0);
    let (had, cash) = (g.my_life(0).cash, g.cash);
    g.sell(0);
    assert!(g.cash > cash);
    assert_eq!(g.my_life(0).cash - had, g.cash - cash, "a sale is earned (OnCashEarned, source 3)");
    g.stats.abilities += 1;
    assert_eq!(n(&g, "totalAbilitiesActivated"), 1);
}

/// The round's own bonus isn't in Cash Generated.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn the_round_bonus_is_not_earned() {
    let mut g = tests_support::game();
    g.round_bonus = Some([5000.0, 0.0]);
    let (cash, had) = (g.cash, g.my_life(0).cash);
    g.end_round_work();
    assert!(g.cash - cash >= 5000.0);
    assert!(g.my_life(0).cash - had < 5000.0);
}

#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn undead_bloons_and_tonics_count() {
    let mut g = tests_support::game();
    g.cash = 1e7;
    let (w, a) = (put(&mut g, "WizardMonkey"), put(&mut g, "Alchemist"));
    for _ in 0..4 {
        assert!(g.upgrade(w, 2) && g.upgrade(a, 1));
    }
    for k in [2.0, 4.0] {
        let d = def(&g, "DartMonkey");
        tests_support::place_near(&mut g, d, 100.0 * k + 30.0);
    }
    g.set_round(10);
    let mut used = false;
    for _ in 0..3000 {
        g.step();
        used = used || g.own_ability(a, "Transforming Tonic");
    }
    assert!(used && n(&g, "necroBloonsReanimated") > 0);
    assert_eq!(n(&g, "transformingTonics"), 1);
}

/// Each co-op player gets their own towers' pops, their own cash and every leak.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn coop_counts_are_each_players_own() {
    let mut g = tests_support::game();
    let id = { let t = put(&mut g, "DartMonkey"); g.towers[t].id };
    g.cash = 650.0;
    g.coop_init_cash(vec![0, 1]).unwrap();
    g.coop_wallets.as_mut().unwrap().owners.insert(id, 1);
    let before = [0, 1].map(|s| g.my_life(s));
    let digest = g.coop_digest();
    g.hit_tower = Some(id);
    let red = g.by_name["Red"];
    g.track_pops(red, false, 3);
    g.hit_tower = None;
    g.track_pops(red, false, 2);
    g.life[1].cash += 1.0;
    g.life[1].cash -= 1.0;
    assert_eq!(g.coop_digest(), digest, "in no checksum");
    g.earn_for(id, 20.0);
    g.earn(10.0);
    g.record_leak(red);
    let got = [0, 1].map(|s| { let (a, b) = (g.my_life(s), &before[s as usize]); (a.n[lifetime::POPS] - b.n[lifetime::POPS], a.cash - b.cash, a.n[lifetime::LEAKED]) });
    assert_eq!(got, [(2, 5.0, 1), (3, 25.0, 1)]);
    // Cash given to a partner is no income of theirs.
    let cash = g.my_life(0).cash;
    assert!(g.coop_wallets.as_mut().unwrap().transfer(1, 0, 50.0));
    assert_eq!(g.my_life(0).cash, cash);
}

/// A match with a tower placed and an ability used, as the profile sees it.
fn played(sandbox: bool) -> Game {
    let mut g = tests_support::game();
    g.sandbox = sandbox;
    g.cash = 1e6;
    put(&mut g, "DartMonkey");
    g.stats.abilities = 2;
    g
}

/// InGame.AreStatsRecorded @0x180dc4930: Sandbox adds nothing, however it ends, alone or in co-op.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn sandbox_adds_nothing() {
    let named = crate::named_monkeys::NamedUi::default();
    for (sandbox, coop) in [(true, false), (true, true), (false, false), (false, true)] {
        let g = played(sandbox);
        let mut run = Run::new(if coop { Rules::coop(&g, true, true) } else { Rules::alone(&g, true, true) });
        let mut p = Profile::default();
        run.report(&g, &named, 0, coop.then_some(0.0), false, None).apply(&mut p);
        run.report(&g, &named, 0, coop.then_some(0.0), false, Some((true, 40))).apply(&mut p);
        let want = if sandbox { 0 } else { 1 };
        assert_eq!(["totalTowersPlaced", "totalAbilitiesActivated", "completedGame"].map(|r| row(&p, r)), [want, 2 * want, want], "sandbox {sandbox}, co-op {coop}");
    }
}

/// Leaving in the middle (InGame.Quit @0x180dda230): what the match counted is added, but it is neither won nor lost;
/// nothing is added a second time, and a Restart loses what wasn't added yet.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn leaving_a_match_adds_its_counts() {
    let named = crate::named_monkeys::NamedUi::default();
    let mut g = played(false);
    let mut run = Run::new(Rules::alone(&g, true, true));
    let mut p = Profile::default();
    lifetime::migrate(&mut p);
    lifetime::started(&mut p);
    let rows = |p: &Profile| ["gamesPlayed", "completedGame", "totalTowersPlaced", "totalAbilitiesActivated"].map(|r| row(p, r));
    run.report(&g, &named, 0, None, false, None).apply(&mut p);
    assert_eq!((rows(&p), p.wins, p.losses), ([1, 0, 1, 2], 0, 0));
    run.report(&g, &named, 0, None, false, None).apply(&mut p);
    assert_eq!(rows(&p), [1, 0, 1, 2]);
    g.stats.abilities = 5;
    run.report(&g, &named, 0, None, false, None).apply(&mut p);
    assert_eq!(rows(&p), [1, 0, 1, 5]);
    // Two more presses, then Restart and leave at once.
    g.stats.abilities = 7;
    run.restart();
    lifetime::started(&mut p);
    let fresh = tests_support::game();
    run.report(&fresh, &named, 0, None, false, None).apply(&mut p);
    assert_eq!(rows(&p), [2, 0, 1, 5]);
}
