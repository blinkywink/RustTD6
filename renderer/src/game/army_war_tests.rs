//! The army-war example mod (tools/mod_examples/army-war) on made-up data: it loads, every squad stands,
//! upgrades and sells, and the balance run measures how far simple strategies get with it.
use super::army_tests::{add_hero, data, def, game_of, tower};
use super::*;
use serde_json::{Value, json};

/// The example's squads and how many stand in each by its first path.
const SQUADS: [(&str, [usize; 6]); 8] = [
    ("army-war-infantry", [10, 11, 13, 14, 16, 17]),
    ("army-war-artillery", [10, 11, 12, 13, 14, 15]),
    ("army-war-air-force", [5, 6, 7, 8, 9, 10]),
    ("army-war-navy", [7, 8, 9, 10, 11, 12]),
    ("army-war-mages", [11, 12, 13, 14, 15, 16]),
    ("army-war-city", [7, 8, 9, 10, 11, 12]),
    ("army-war-outlaws", [6, 6, 7, 7, 8, 8]),
    ("army-war-lucky-dip", [12, 14, 16, 18, 20, 22]),
];
/// Made-up data with every tower the example mod's squads are made of.
fn made_up() -> Value {
    let mut d = data();
    for (id, cost, kind, set) in [("MonkeyAce", 800, "wide", 2), ("HeliPilot", 1500, "straight", 2), ("MonkeySub", 325, "straight", 2), ("MonkeyBuccaneer", 500, "wide", 2),
        ("WizardMonkey", 375, "wide", 4), ("Druid", 400, "straight", 4), ("IceMonkey", 500, "splash", 1), ("MonkeyVillage", 1200, "", 8), ("Alchemist", 550, "splash", 4), ("BananaFarm", 1250, "", 8), ("NinjaMonkey", 400, "straight", 4), ("SniperMonkey", 350, "straight", 2), ("TackShooter", 260, "wide", 1),
        ("Skywarden", 205, "straight", 2), ("Mermonkey", 300, "straight", 4), ("EngineerMonkey", 350, "straight", 8), ("SpikeFactory", 1000, "", 8),
        ("DartlingGunner", 850, "straight", 2), ("GlueGunner", 225, "straight", 1), ("Desperado", 300, "straight", 1), ("BeastHandler", 250, "", 8), ("Bloonscrapper", 850, "straight", 8)] {
        tower(&mut d, id, cost, kind, set);
    }
    for id in ["MonkeySub", "MonkeyBuccaneer"] { d["towers"][id]["areas"] = json!([1]); }
    d["towers"]["Mermonkey"]["areas"] = json!([1, 2]);
    for (_, t) in d["tower_tiers"]["MonkeyVillage"]["tiers"].as_object_mut().unwrap() {
        t["range"] = json!(40);
        t["supports"] = json!([{"id": "Drums", "kind": "rate", "mult": 0.85, "add": 0.0, "global": false, "self": false, "stacks": 1}]);
    }
    for id in ["Bloonarius1", "Lych1", "Dreadbloon1", "Vortex2", "Blastapopoulos3", "Diamondback2", "Phayze4", "Bloonarius5"] {
        d["bloons"][id] = json!({"speed": 1.0, "maxHealth": 1000, "radius": 30, "leakDamage": 0, "layer_number": 1, "isMoab": true, "isBoss": true, "children": []});
    }
    d["map"]["areas"] = json!([{"type": 1, "id": 1, "points": [[-150, 78], [-20, 78], [-20, 114], [-150, 114]]}]);
    d["shop"] = d["towers"].as_object().unwrap().iter().map(|(k, v)| json!({"id": k, "cost": v["cost"], "set": 1, "hero": false, "icon": null})).collect();
    add_hero(&mut d);
    d
}
/// That with the example mod (tools/mod_examples/army-war) on.
fn army_war() -> Value {
    serde_json::from_str(&with_army_war(&made_up().to_string(), "")).unwrap()
}
/// Game data with the example mod on, some of its settings changed ("squad_price=150,map_size=3").
pub(super) fn with_army_war(game: &str, settings: &str) -> String {
    // (ARMY_MANIFEST: another mod.json, for trying numbers without building this again.)
    if let Ok(v) = std::env::var("ARMY_MANIFEST") { return with_manifest(game, settings, &std::fs::read(v).unwrap()); }
    with_manifest(game, settings, include_bytes!("../../../tools/mod_examples/army-war/mod.json"))
}
fn with_manifest(game: &str, settings: &str, manifest: &[u8]) -> String {
    let m = crate::modding::Manifest::parse(manifest).unwrap();
    let mut values = m.default_values();
    for (name, v) in settings.split(',').filter_map(|s| s.split_once('=')) { values.insert(name.trim().into(), v.trim().parse().unwrap()); }
    crate::modding::content::compile(game, &[&m.with_settings(&values).unwrap()]).unwrap()
}

/// Two players: a squad is its buyer's (the price theirs, its members' pops theirs, the other
/// can't upgrade or sell it), and stays so through a state saved and loaded.
#[test]
fn a_squad_is_its_buyers() {
    use crate::coop_game::Replica;
    use rrbtd6_coop::{Action, Frame, Input};
    let mut g = game_of(army_war());
    g.cash = 2e9;
    let mut r = Replica::new(vec![0, 1]).unwrap();
    r.prepare(&mut g).unwrap();
    let at = [400.0, 300.0];
    let at = (0..400).map(|k| [at[0] + (k % 20) as f32 * 40.0, at[1] + (k / 20) as f32 * 40.0]).find(|&p| {
        let def = g.tower_defs.iter().position(|(id, _)| id == "army-war-infantry").unwrap();
        g.can_place(def, p)
    }).expect("room for a squad");
    let (mut frame, mut sent) = (0u64, [0u64; 2]);
    let mut act = |g: &mut crate::game::Game, r: &mut Replica, slot: u8, action: Action| {
        frame += 1;
        sent[slot as usize] += 1;
        r.apply(g, &Frame { number: frame, actions: vec![Input { slot, sequence: sent[slot as usize], action }] }).unwrap()
    };
    let money = |g: &crate::game::Game| g.coop_wallets.as_ref().unwrap().balances;
    let before = money(&g);
    assert_eq!(act(&mut g, &mut r, 1, Action::Place { kind: "army-war-infantry".into(), at }), vec![true]);
    let id = g.towers.iter().find(|t| t.sub.is_none()).unwrap().id;
    let paid = before[1] - money(&g)[1];
    assert!(paid > 0.0 && money(&g)[0] == before[0], "the buyer pays alone: {paid}");
    assert!(g.squad_members(id).count() > 1);
    for m in g.squad_members(id).collect::<Vec<_>>() {
        assert_eq!(g.mod_tower_player(g.towers[m].id), 1, "a member is its squad's owner's");
    }
    assert_eq!(act(&mut g, &mut r, 0, Action::Upgrade { tower: id, path: 0 }), vec![false], "not the other player's to upgrade");
    assert_eq!(act(&mut g, &mut r, 0, Action::Sell { tower: id }), vec![false], "nor to sell");
    assert_eq!(act(&mut g, &mut r, 1, Action::Upgrade { tower: id, path: 0 }), vec![true]);
    let (zero, one) = (money(&g)[0], money(&g)[1]);
    assert_eq!(act(&mut g, &mut r, 1, Action::Sell { tower: id }), vec![true]);
    assert!(money(&g)[1] > one && money(&g)[0] == zero, "the refund is the owner's");
    assert_eq!(g.towers.len(), 0, "the whole squad goes");
    // A leaver's squad passes to who stays, its members with it; the match still counts two.
    assert_eq!(act(&mut g, &mut r, 1, Action::Place { kind: "army-war-infantry".into(), at }), vec![true]);
    let id = g.towers.iter().find(|t| t.sub.is_none()).unwrap().id;
    assert_eq!(act(&mut g, &mut r, 1, Action::Leave), vec![true]);
    for m in g.squad_members(id).collect::<Vec<_>>() {
        assert_eq!(g.mod_tower_player(g.towers[m].id), 0);
    }
    assert_eq!(act(&mut g, &mut r, 0, Action::Sell { tower: id }), vec![true]);
    assert_eq!(g.match_players(), 2);
}

/// The mod as a co-op room takes it: within the room's limits.
#[test]
fn a_room_takes_army_war() {
    let dir = std::env::temp_dir().join(format!("rrbtd6-army-room-{}", std::process::id()));
    let folder = dir.join("mods").join("army-war");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("mod.json"), include_str!("../../../tools/mod_examples/army-war/mod.json")).unwrap();
    // (A room's mods are checked against the host's game data.)
    std::fs::create_dir_all(dir.join("local_extracted").join("game")).unwrap();
    std::fs::write(dir.join("local_extracted").join("game").join("game.json"), made_up().to_string()).unwrap();
    let packages = crate::modding::room_packages(&dir.join("local_extracted"), &["army-war".to_owned()]);
    std::fs::remove_dir_all(&dir).ok();
    let packages = packages.unwrap();
    assert_eq!(packages.len(), 1);
    rrbtd6_coop::mods::validate(&packages).unwrap();
}

/// The example mod, as its folder has it, on made-up data that has every tower it names: it loads,
/// each squad stands and upgrades to the top of each path, and it plays rounds.
#[test]
fn the_army_war_example_plays() {
    let mut g = game_of(army_war());
    assert_eq!(world::scale(), 4.0);
    assert_eq!(g.shop.iter().map(|s| s.id.as_str()).take(9).collect::<Vec<_>>(), [&["Quincy"], &SQUADS.map(|s| s.0)[..]].concat());
    assert!(g.shop[9..].iter().any(|s| s.id == "DartMonkey" && s.cost == 200.0), "the single towers stay below at their own price");
    g.cash = 1e9;
    // (The hero, at a fifth of its price: two hundred per cent, shared by ten.)
    let hero = def(&g, "Quincy");
    assert_eq!(g.tower_defs[hero].1.cost as f64, 110.0);
    assert!(g.place(hero, [560.0, 420.0]));
    let hero = g.towers[0].id;
    g.step();
    assert!(g.upgrade(0, 0));
    g.sell(g.towers.iter().position(|t| t.id == hero).unwrap());
    g.step();
    let mut names = Vec::new();
    for (k, (id, crowd)) in SQUADS.iter().enumerate() {
        let i = def(&g, id);
        for path in 0..3 {
            // (Boats and subs only stand on the made-up map's lake.)
            let at = if *id == "army-war-navy" { [-470.0 + 120.0 * path as f32, 380.0] } else { [-520.0 + 135.0 * k as f32, 220.0 - 120.0 * path as f32] };
            let at = (0..200).map(|n| [at[0] + (n % 20) as f32 * 6.0, at[1] - (n / 20) as f32 * 6.0]).find(|&p| g.can_place(i, p)).unwrap_or_else(|| panic!("no room for {id}"));
            assert!(g.place(i, at), "{id}");
            if *id == "army-war-navy" { assert!(!g.can_place(i, [-590.0, 380.0]), "half of it would stand ashore"); }
            let id = g.towers.iter().rev().find(|t| t.sub.is_none()).unwrap().id;
            g.step();
            let count = |g: &Game| g.squad_members(id).count();
            assert_eq!(count(&g), crowd[0], "{}", names.len());
            for tier in 1..=5 {
                let t = g.towers.iter().position(|t| t.id == id).unwrap();
                let (name, cost) = g.next_upgrade(t, path).expect("an upgrade");
                assert!(cost > 0.0, "{name} costs {cost}");
                let anchor = g.towers[t].id;
                let stood = |g: &Game| g.squad_members(anchor).map(|m| g.towers[m].pos.map(f32::to_bits)).collect::<std::collections::BTreeSet<_>>();
                let before = stood(&g);
                assert!(g.upgrade(t, path), "{name}");
                names.push(name);
                g.step();
                // (An upgrade moves nobody.)
                // (But those the upgrade takes away: some special units replace two.)
                let now = stood(&g);
                assert!(before.difference(&now).count() <= before.len().saturating_sub(now.len()), "{anchor} {path} {tier}");
                if path == 0 { assert_eq!(count(&g), crowd[tier]); } else { assert!(count(&g) >= crowd[0]); }
            }
            let t = g.towers.iter().position(|t| t.id == id).unwrap();
            g.sell(t);
            g.step();
            assert!(g.towers.is_empty());
        }
    }
    assert_eq!(names.len(), 120);
    // A lucky dip is another mix each time, the same for the hand and the placed one, and most of it stays through an upgrade.
    let i = def(&g, "army-war-lucky-dip");
    let mix = |g: &Game, id: u64| g.squad_members(id).map(|m| g.towers[m].def).collect::<Vec<_>>();
    let mut seen = Vec::new();
    for k in 0..3 {
        let at = [-450.0 + 150.0 * k as f32, 220.0];
        let hand: Vec<usize> = g.in_hand(i, at).iter().map(|m| m.0).collect();
        assert!(g.place(i, at));
        g.step();
        let id = g.towers.iter().rev().find(|t| t.sub.is_none()).unwrap().id;
        assert_eq!(mix(&g, id), hand);
        seen.push(hand);
    }
    assert!(seen[0] != seen[1] && seen[1] != seen[2]);
}

/// A saved game brings every member of a squad back where it stood, upgraded in any order.
/// The panel's pips and prices follow the mod's own crosspath limit: nothing shows closed that can still be bought.
#[test]
fn a_squads_panel_shows_what_can_still_be_bought() {
    let mut g = game_of(army_war());
    g.cash = 1e9;
    let i = def(&g, "army-war-mages");
    assert!(g.place(i, [0.0, 0.0]));
    g.step();
    let id = g.towers.iter().find(|t| t.def == i).unwrap().id;
    let t = |g: &Game| g.towers.iter().position(|t| t.id == id).unwrap();
    let reach = |g: &Game| [0, 1, 2].map(|p| g.mod_reach(t(g), p).unwrap());
    let next = |g: &Game| [0, 1, 2].map(|p| g.next_upgrade(t(g), p).is_some());
    let buy = |g: &mut Game, path: usize, n: usize| for _ in 0..n { let k = t(g); assert!(g.upgrade(k, path)); g.step(); };
    assert_eq!((reach(&g), next(&g)), ([5, 5, 5], [true; 3]));
    buy(&mut g, 0, 5);
    buy(&mut g, 1, 2);
    // (5-2-0: the second path goes on to 4, the third to 4.)
    assert_eq!((reach(&g), next(&g)), ([5, 4, 4], [false, true, true]));
    buy(&mut g, 1, 2);
    assert_eq!((reach(&g), next(&g)), ([5, 4, 2], [false, false, true]));
    buy(&mut g, 2, 2);
    assert_eq!((reach(&g), next(&g)), ([5, 4, 2], [false; 3]));
}

#[test]
fn a_saved_squad_stands_as_it_did() {
    let mut g = game_of(army_war());
    g.cash = 1e9;
    let i = def(&g, "army-war-infantry");
    assert!(g.place(i, [-200.0, 220.0]));
    g.step();
    for path in [0, 1, 0, 0, 2] { let t = g.towers.iter().position(|t| t.sub.is_none()).unwrap(); assert!(g.upgrade(t, path)); g.step(); }
    let stood = |g: &Game| g.towers.iter().filter(|t| t.sub.as_ref().is_some_and(|s| s.spec.squad)).map(|t| (t.def, t.pos.map(f32::to_bits))).collect::<std::collections::BTreeSet<_>>();
    let was = stood(&g);
    let save: crate::game::squads::SquadsSave = serde_json::from_str(&serde_json::to_string(&g.squads_save().unwrap()).unwrap()).unwrap();
    let mut h = game_of(army_war());
    h.cash = 1e9;
    assert!(h.place(i, [-200.0, 220.0]));
    for path in [2, 0, 0, 0, 1] { assert!(h.upgrade(0, path)); }
    h.towers[0].id = g.towers.iter().find(|t| t.sub.is_none()).unwrap().id;
    h.next_id = g.next_id;
    h.squads_restore(&save);
    h.step();
    assert_eq!(stood(&h), was);
}

/// Army monkeys count for a Paragon: their tier 5s, and they leave their squad for it for good.
#[test]
fn a_paragon_takes_army_monkeys() {
    let mut g = game_of(army_war());
    g.cash = 1e12;
    let i = def(&g, "army-war-infantry");
    assert!(g.place(i, [-200.0, 220.0]));
    g.step();
    for _ in 0..5 { let t = g.towers.iter().position(|t| t.sub.is_none()).unwrap(); assert!(g.upgrade(t, 1)); g.step(); }
    let dart = def(&g, "DartMonkey");
    let darts = |g: &Game| g.towers.iter().filter(|t| t.def == dart && t.sub.is_some()).count();
    assert!(darts(&g) > 0);
    let squad = g.paragon_sacrifices(dart).len();
    assert_eq!(squad, darts(&g));
    // Those that leave don't come back with the next upgrade.
    let gone: Vec<u64> = g.paragon_sacrifices(dart).into_iter().map(|o| g.towers[o].id).collect();
    g.squads_lose(&gone);
    g.towers.retain(|t| !gone.contains(&t.id));
    let t = g.towers.iter().position(|t| t.sub.is_none()).unwrap();
    assert!(g.upgrade(t, 0));
    g.step();
    // (Only those the upgrade brought in.)
    assert!(darts(&g) < squad);
}

/// How far a simple player gets: buys `towers` in turn at good spots by the track, then two upgrades a
/// tower in `paths` order, whenever the next thing is affordable. Rounds are sent back to back.
/// Returns the round it fell in (or `last`), and the slowest step in milliseconds.
fn play(d: Value, towers: &[&str], paths: [usize; 3], last: usize) -> (usize, f64, usize, f64) {
    play_as(d, towers, paths, last, 0)
}

/// `style` 0 buys wide and low; 1 and 2 raise one squad at a time along its main path (two of a side path on the way),
/// with two or four squads bought first.
fn play_as(d: Value, towers: &[&str], paths: [usize; 3], last: usize, style: usize) -> (usize, f64, usize, f64) {
    let mut d: crate::data::GameData = serde_json::from_value(d).unwrap();
    // (As the game loads it: a mod's round bosses run the boss rules.)
    crate::boss_event::dress_wave_bosses(&std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted")), &mut d);
    let mut g = Game::new(d);
    g.freeplay_seed = 7;
    let defs: Vec<usize> = towers.iter().map(|t| def(&g, t)).collect();
    // Where the most track is in reach: the squares of a grid, best first.
    let spots = |g: &Game, def: usize| {
        let reach = g.tower_defs[def].1.range.min(120.0 * world::scale());
        let track: Vec<[f32; 2]> = { let t = &g.tracks[g.tracks.len() / 2]; (0..(t.length() / 8.0) as usize).map(|k| t.pos(k as f32 * 8.0)).collect() };
        let mut v: Vec<(usize, [f32; 2])> = Vec::new();
        for i in 0..64 {
            for j in 0..48 {
                let p = [(i as f32 / 63.0 - 0.5) * 1.9 * world::x(), (j as f32 / 47.0 - 0.5) * 1.9 * world::z()];
                let near = track.iter().filter(|q| (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) < reach * reach).count();
                if near > 0 { v.push((near, p)); }
            }
        }
        v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1[0].total_cmp(&b.1[0])).then(a.1[1].total_cmp(&b.1[1])));
        v
    };
    let spots: Vec<Vec<(usize, [f32; 2])>> = defs.iter().map(|&d| spots(&g, d)).collect();
    let (mut bought, mut upgrades, mut slowest) = (0usize, 0usize, 0.0f64);
    let mut steps = 0u64;
    let mut lives: Vec<i64> = Vec::new();
    while (g.round as usize) < last && !g.game_over {
        if !g.round_active { lives.push(g.lives as i64); g.start_round(); }
        if steps % 30 == 0 {
            // (Up to three purchases at a time.)
            for _ in 0..3 {
                let mine: Vec<usize> = (0..g.towers.len()).filter(|&t| g.towers[t].sub.is_none()).collect();
                if style > 0 {
                    let [m, a, b] = paths;
                    let order = [m, m, a, a, m, m, m, a, a, b, b];
                    let wanted = |t: usize| {
                        let mut have = [0u8; 3];
                        order.iter().copied().find(|&p| { have[p] += 1; have[p] > g.towers[t].tiers[p] && g.next_upgrade(t, p).is_some() })
                    };
                    // (The squad furthest along first.)
                    let up = mine.iter().filter_map(|&t| wanted(t).map(|p| (t, p))).max_by_key(|&(t, _)| (g.towers[t].tiers.iter().map(|&x| x as u32).sum::<u32>(), std::cmp::Reverse(t)));
                    let k = bought % defs.len();
                    let price = g.tower_defs[defs[k]].1.cost as f64;
                    let first = bought < if style == 1 { 2 } else { 4 };
                    let cheap = up.is_none_or(|(t, p)| g.next_upgrade(t, p).is_some_and(|(_, c)| c > g.cash && price * 3.0 < c));
                    if !first && let Some((t, p)) = up && g.upgrade(t, p) { upgrades += 1; continue; }
                    if (first || cheap) && g.cash >= price && let Some(&(_, at)) = spots[k].iter().find(|s| g.can_place(defs[k], s.1)) && g.place(defs[k], at) { bought += 1; continue; }
                    break;
                }
                let next = (upgrades < bought * 2).then(|| {
                    let mut c: Vec<(u32, usize, usize)> = mine.iter().filter_map(|&t| paths.iter().find(|&&p| g.next_upgrade(t, p).is_some())
                        .map(|&p| (g.towers[t].tiers.iter().map(|&x| x as u32).sum(), t, p))).collect();
                    c.sort();
                    c.first().copied()
                }).flatten();
                if let Some((_, t, p)) = next {
                    if !g.upgrade(t, p) { break; }
                    upgrades += 1;
                } else {
                    let k = bought % defs.len();
                    if g.cash < g.tower_defs[defs[k]].1.cost as f64 { break; }
                    let Some(&(_, at)) = spots[k].iter().find(|s| g.can_place(defs[k], s.1)) else { upgrades = 0; break };
                    if !g.place(defs[k], at) { break; }
                    bought += 1;
                }
            }
        }
        let t = std::time::Instant::now();
        g.step();
        slowest = slowest.max(t.elapsed().as_secs_f64() * 1000.0);
        g.sfx.clear();
        g.place_fx.clear();
        g.removed.clear();
        steps += 1;
        if steps > 1_500_000 { break; }
    }
    if g.game_over && std::env::var_os("ARMY_WHY").is_some() {
        let mut left: Vec<String> = g.bloons.iter().map(|b| format!("{}:{:.0}", g.names[b.kind], b.hp)).collect();
        left.sort();
        left.dedup();
        left.truncate(8);
        let mut far: Vec<(f32, String)> = g.bloons.iter().map(|b| (b.dist, format!("{}:{}@{:.0}", g.names[b.kind], b.hp, b.dist))).collect();
        far.sort_by(|a, b| b.0.total_cmp(&a.0));
        eprintln!("WHY {towers:?} {paths:?}: furthest {:?}; lives at each round start {lives:?}; tracks {:.0}", &far[..far.len().min(4)], g.tracks[0].length());
        eprintln!("WHY {towers:?} {paths:?}: died in round {}, {} purchases, {} upgrades, cash {:.0}, left {left:?}", g.round + 1, bought, upgrades, g.cash);
    }
    (g.round as usize, g.lives / if world::scale() > 1.0 { 20.0 } else { 1.0 }, g.towers.len(), slowest)
}

/// Every squad led on each of its paths (and with that path alone), on the game's data: the round each reaches.
/// ARMY_ONLY picks by name, e.g. "infantry path 2".
#[test]
#[ignore = "minutes long; cargo test --profile game army_paths -- --ignored --nocapture"]
fn army_paths() {
    let real = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).unwrap();
    let rounds = std::env::var("ARMY_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    let only = std::env::var("ARMY_ONLY").unwrap_or_default();
    let mut army = with_army_war(&real, &std::env::var("ARMY_SET").unwrap_or_default());
    if let Ok(v) = std::env::var("ARMY_MANIFEST") { army = with_manifest(&real, &std::env::var("ARMY_SET").unwrap_or_default(), &std::fs::read(v).unwrap()); }
    let mut plans = Vec::new();
    for squad in ["infantry", "artillery", "air-force", "mages", "city", "outlaws", "lucky-dip"] {
        for p in 0..3 {
            // (The better of the two side paths.)
            for side in [1, 2] { plans.push((format!("{squad} path {} leads with {}", p + 1, (p + side) % 3 + 1), format!("army-war-{squad}"), [p, (p + side) % 3, (p + 3 - side) % 3])); }
            plans.push((format!("{squad} path {} alone", p + 1), format!("army-war-{squad}"), [p, p, p]));
        }
    }
    plans.retain(|p| only.split(',').any(|o| p.0.contains(o)));
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| while let Some((name, id, paths)) = plans.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                // (The best of the three ways to buy, the first that wins.)
                let mut best = (0, 0.0, 0, 0.0);
                let mut how = 0;
                for style in [1, 2, 0] {
                    let b = play_as(serde_json::from_str(&army).unwrap(), &[id.as_str()], *paths, rounds, style);
                    if (b.0, b.1) > (best.0, best.1) { (best, how) = (b, style); }
                    if best.0 >= rounds && best.1 > 0.0 { break; }
                }
                eprintln!("PATHS {name}: round {} of {rounds} ({:.0} lives' worth, {} monkeys, style {how})", best.0, best.1, best.2);
            });
        }
    });
}

/// One squad's strength for its price: alone on the game's data with each path at tier 0 and at tier 3, the round it
/// holds to and what it cost.
#[test]
#[ignore = "diagnosis; cargo test --profile game army_strength -- --ignored --nocapture"]
fn army_strength() {
    let real = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).unwrap();
    let army: Value = serde_json::from_str(&with_army_war(&real, "")).unwrap();
    for squad in ["infantry", "artillery", "air-force", "mages", "city", "outlaws"] {
        let mut out = Vec::new();
        for (path, tier) in [(0, 0), (0, 3), (1, 3), (2, 3)] {
            let mut g = game_of(army.clone());
            g.cash = 1e9;
            let i = def(&g, &format!("army-war-{squad}"));
            let track: Vec<[f32; 2]> = (0..500).map(|k| g.tracks[g.tracks.len() / 2].pos(k as f32 * 10.0)).collect();
            let at = (0..3000).map(|k| [-600.0 + (k % 60) as f32 * 20.0, -450.0 + (k / 60) as f32 * 20.0]).filter(|&p| g.can_place(i, p))
                .max_by_key(|p| track.iter().filter(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 200.0).count()).expect("ground");
            assert!(g.place(i, at));
            g.step();
            for _ in 0..tier { let t = g.towers.iter().position(|t| t.sub.is_none()).unwrap(); g.upgrade(t, path); g.step(); }
            let cost = 1e9 - g.cash;
            let full = g.lives;
            g.start_round();
            for _ in 0..60 * 900 { if !g.round_active { g.start_round(); } g.step(); g.sfx.clear(); if g.game_over || g.lives < full * 0.5 { break; } }
            out.push(format!("p{}t{tier}: round {} for {:.0}", path + 1, g.round + 1, cost));
        }
        eprintln!("ARMY strength {squad}: {}", out.join(", "));
    }
}

/// The balance run: what simple strategies reach in the normal game and in the army war, on the same
/// data. With the game's data on this computer it plays the real towers and rounds, else made-up
/// ones, which only show whether the mode as a whole is easier or harder than the game it is made from.
#[test]
#[ignore = "minutes long; cargo test --profile game army_balance -- --ignored --nocapture"]
fn army_balance() {
    let real = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).ok();
    let rounds = std::env::var("ARMY_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    // (The mod's settings for the run: ARMY_SET="squad_price=150,map_size=3".)
    let settings = std::env::var("ARMY_SET").unwrap_or_default();
    let only = std::env::var("ARMY_ONLY").unwrap_or_default();
    let plain = real.clone().unwrap_or_else(|| made_up().to_string());
    let mut army = with_army_war(&plain, &settings);
    // (ARMY_MANIFEST: another mod.json, for trying numbers without building this again.)
    if let Ok(v) = std::env::var("ARMY_MANIFEST") { army = with_manifest(&plain, &settings, &std::fs::read(v).unwrap()); }
    eprintln!("BALANCE on {} data, {rounds} rounds {settings}", if real.is_some() { "the game's" } else { "made-up" });
    let plans: [(&str, &[&str], &[&str], [usize; 3]); 11] = [
        ("infantry, stronger first", &["DartMonkey", "BoomerangMonkey"], &["army-war-infantry"], [1, 0, 2]),
        ("infantry, bigger first", &["DartMonkey", "BoomerangMonkey"], &["army-war-infantry"], [0, 1, 2]),
        ("artillery, stronger first", &["BombShooter", "MortarMonkey"], &["army-war-artillery"], [1, 0, 2]),
        ("mages, stronger first", &["WizardMonkey", "Druid", "IceMonkey"], &["army-war-mages"], [1, 0, 2]),
        ("infantry and artillery", &["DartMonkey", "BombShooter", "BoomerangMonkey"], &["army-war-infantry", "army-war-artillery"], [1, 0, 2]),
        ("air force, stronger first", &["MonkeyAce", "HeliPilot"], &["army-war-air-force"], [1, 0, 2]),
        ("city, stronger first", &["SpikeFactory", "EngineerMonkey"], &["army-war-city"], [1, 0, 2]),
        ("lucky dip, stronger first", &["DartMonkey", "BombShooter", "WizardMonkey"], &["army-war-lucky-dip"], [1, 0, 2]),
        ("infantry and air force", &["DartMonkey", "MonkeyAce"], &["army-war-infantry", "army-war-air-force"], [1, 0, 2]),
        ("infantry and mages", &["DartMonkey", "WizardMonkey"], &["army-war-infantry", "army-war-mages"], [1, 0, 2]),
        ("a bit of everything", &["DartMonkey", "BombShooter", "WizardMonkey", "MonkeyVillage", "MonkeyAce"],
            &["army-war-infantry", "army-war-artillery", "army-war-mages", "army-war-city", "army-war-air-force"], [1, 0, 2]),
    ];
    std::thread::scope(|s| {
        for (name, one, many, paths) in plans.iter().filter(|p| p.0.contains(&only)) {
            let (plain, army) = (&plain, &army);
            s.spawn(move || {
                let normal = [2, 0, 1];
                let a = if std::env::var("ARMY_NORMAL").is_ok_and(|v| v == "0") { (0, 0.0, 0, 0.0) } else { play(serde_json::from_str(plain).unwrap(), one, normal, rounds) };
                let b = play(serde_json::from_str(army).unwrap(), many, *paths, rounds);
                eprintln!("BALANCE {name}: normal game round {} ({:.0} lives, {} towers); army war round {} ({:.0} lives' worth, {} monkeys, slowest step {:.1} ms)", a.0, a.1, a.2, b.0, b.1, b.2, b.3);
            });
        }
    });
}

/// With the game's data on this computer: every squad in every state has ground between its members, and each round
/// boss walks in, takes its hits and lets the round end.
#[test]
#[ignore = "needs the game's data; cargo test --profile game army_on_real -- --ignored --nocapture"]
fn army_on_real_data() {
    let real = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).unwrap();
    let army: Value = serde_json::from_str(&with_army_war(&real, "")).unwrap();
    let g = game_of(army.clone());
    let mut tight = Vec::new();
    for (id, _) in SQUADS {
        let squad = g.tower_tiers[def(&g, id)].as_ref().unwrap().squad.clone().unwrap();
        for key in squad.costs.keys() {
            let b = key.as_bytes();
            let t = [b[0] - b'0', b[1] - b'0', b[2] - b'0'];
            for look in 0..8u64 {
                let v = squad.line_up(t, look.wrapping_mul(0x9e37_79b9_7f4a_7c15));
                let r: Vec<f32> = v.iter().map(|m| g.tower_defs[def(&g, m.tower)].1.radius).collect();
                let least = (0..v.len()).flat_map(|i| (0..i).map(move |j| (i, j)))
                    .map(|(i, j)| ((v[i].at[0] - v[j].at[0]).powi(2) + (v[i].at[1] - v[j].at[1]).powi(2)).sqrt() - r[i] - r[j]).fold(f32::INFINITY, f32::min);
                tight.push((least, id, key.clone(), v.len()));
            }
        }
    }
    tight.sort_by(|a, b| a.0.total_cmp(&b.0));
    eprintln!("ARMY least ground between two: {:?}", &tight[..5]);
    assert!(tight[0].0 > 0.0);
    // (Bosses: alone in their round, a tower's worth of damage a second.)
    let bosses: Vec<(usize, String)> = army["rounds"].as_array().unwrap().iter().enumerate().flat_map(|(r, v)| v.as_array().unwrap().iter()
        .filter(|x| army["bloons"][x["bloon"].as_str().unwrap()]["isBoss"] == true).map(move |x| (r, x["bloon"].as_str().unwrap().to_owned()))).collect();
    assert_eq!(bosses.len(), 8);
    for (_, id) in bosses {
        let mut d = army.clone();
        d["rounds"][0] = json!([{"bloon": id, "count": 1, "start": 0.0, "duration": 0.0}]);
        d["endless"] = json!(false);
        let mut g = game_of(d);
        g.start_round();
        let (mut first, mut far) = (None, 0.0f32);
        for _ in 0..60 * 60 { g.step(); if let Some(b) = g.bloons.first() { first.get_or_insert(b.dist); far = far.max(b.dist); } }
        let b = &g.bloons[0];
        eprintln!("ARMY {id}: health {} seen at {first:?}, a minute later {far} of {}", b.hp, g.tracks[b.path as usize].length());
        assert!(far > first.unwrap() + 300.0);
        while !g.bloons.is_empty() && !g.game_over { g.step(); }
        assert!(g.game_over, "{id} got through and the game goes on");
    }
}

/// The mod switched on and off again in one session: the game after it is the game before it.
#[test]
fn a_normal_game_after_army_war_is_as_before() {
    let run = || {
        let mut g = game_of(made_up());
        g.cash = 1e6;
        let i = def(&g, "NinjaMonkey");
        assert!(g.place(i, [-20.0, 22.0]));
        for _ in 0..600 { g.step(); }
        (g.lives, g.cash, g.bloons.len(), g.towers.len(), world::scale())
    };
    let before = run();
    let mut a = game_of(army_war());
    a.step();
    assert_eq!(world::scale(), 4.0);
    drop(a);
    assert_eq!(run(), before);
    assert_eq!(before.4, 1.0);
}

/// A single-player match with squads is saved, written, opened and restored.
#[test]
fn a_match_with_squads_is_saved_and_loaded() {
    use crate::saved_games;
    let mut g = game_of(army_war());
    g.cash = 2e9;
    let def = g.tower_defs.iter().position(|(id, _)| id == "army-war-infantry").unwrap();
    let mut squads = 0;
    for k in 0..4000 {
        if squads == 40 { break; }
        let p = [200.0 + (k % 60) as f32 * 40.0, 200.0 + (k / 60) as f32 * 40.0];
        if g.can_place(def, p) && g.place(def, p) { squads += 1; }
    }
    for _ in 0..30 { g.step(); }
    let towers = g.towers.len();
    assert!(squads > 3 && towers > squads * 2, "{squads} squads, {towers} towers");
    let save = saved_games::snapshot(&g, "test", "Medium", None, "fp");
    let root = crate::save_file::tests::folder("army");
    let began = std::time::Instant::now();
    saved_games::write_as(&root, "army", &save).unwrap();
    let wrote = began.elapsed();
    let back = saved_games::open(&root, "army").unwrap().unwrap();
    println!("ARMY SAVE {squads} squads {towers} towers {} KiB written in {wrote:?}", std::fs::metadata(saved_games::dir(&root).join("army.json")).unwrap().len() / 1024);
    let mut c = game_of(army_war());
    saved_games::restore(&mut c, &back).unwrap();
    println!("ARMY RESTORED {} towers", c.towers.len());
    for _ in 0..30 { c.step(); }
    assert_eq!(c.towers.len(), towers);
    std::fs::remove_dir_all(root).unwrap();
}

/// What a squad's members have made, an engineer's sentries, is back with a loaded game.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_saved_squads_sentries_come_back() {
    use crate::saved_games;
    let real = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).unwrap();
    let army: Value = serde_json::from_str(&with_army_war(&real, "")).unwrap();
    let mut g = game_of(army.clone());
    g.cash = 1e9;
    let i = def(&g, "army-war-city");
    let at = (0..4000).map(|k| [-400.0 + (k % 60) as f32 * 14.0, -250.0 + (k / 60) as f32 * 14.0]).find(|&p| g.can_place(i, p)).unwrap();
    assert!(g.place(i, at));
    g.step();
    for path in [0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2] { let t = g.towers.iter().position(|t| t.sub.is_none()).unwrap(); g.upgrade(t, path); g.step(); }
    g.start_round();
    for _ in 0..900 { g.step(); }
    let made = |g: &Game| g.towers.iter().filter(|t| t.sub.as_ref().is_some_and(|s| !s.spec.squad && s.spec.name.starts_with("Sentry"))).count();
    let was = made(&g);
    assert!(was > 0);
    let save = saved_games::snapshot(&g, "test", "Medium", None, "fp");
    let mut h = game_of(army);
    saved_games::restore(&mut h, &save).unwrap();
    assert_eq!(made(&h), was);
}

/// A boss in a mod's round (no boss event) gets the boss's 3D display and health bar, in the game and after its state is read back.
#[test]
fn a_boss_in_a_mods_round_has_its_model_and_bar() {
    let root = std::env::temp_dir().join(format!("rrbtd6-wave-boss-{}", std::process::id()));
    std::fs::create_dir_all(root.join("game")).unwrap();
    std::fs::write(root.join("game/bosses.json"), r#"{"Lych1": {"family": "Lych", "elite": false, "tier": 1, "model": "boss_lych1", "health": 1, "speed": 1.0, "radius": 30.0, "behaviors": []}}"#).unwrap();
    let dressed = |rounds: Value| {
        let mut made = made_up();
        made["rounds"] = rounds;
        let mut d: crate::data::GameData = serde_json::from_value(made).unwrap();
        crate::boss_event::dress_wave_bosses(&root, &mut d);
        let b = &d.bloons["Lych1"];
        (b.model.clone(), b.bar.as_ref().map(|x| (x.family.clone(), x.tier)))
    };
    assert_eq!(dressed(json!([])), (None, None), "no round sends it");
    assert_eq!(dressed(json!([[{"bloon": "Lych1", "count": 1, "start": 0.0, "duration": 0.0}]])), (Some("boss_lych1".into()), Some(("Lych".into(), 1))));
    std::fs::remove_dir_all(root).unwrap();
}

/// The bar is there for every boss alive (two here), also in a game that was saved and loaded.
#[test]
fn wave_bosses_have_their_bars_after_a_load() {
    let mut d = made_up();
    for (id, family) in [("Lych1", "Lych"), ("Bloonarius1", "Bloonarius")] {
        d["bloons"][id]["bar"] = json!({"family": family, "elite": false, "tier": 1, "skulls": []});
    }
    let mut g = game_of(d.clone());
    assert!(g.debug_spawn("Lych1", 1, 0.0) && g.debug_spawn("Bloonarius1", 1, 0.0));
    g.step();
    let shown = |g: &Game| g.wave_bosses().iter().map(|(hp, max, b)| (*hp, *max, b.family.clone())).collect::<Vec<_>>();
    assert_eq!(shown(&g), [(1000, 1000, "Lych".to_owned()), (1000, 1000, "Bloonarius".to_owned())]);
    let save = crate::saved_games::snapshot(&g, "test", "Medium", None, "fp");
    let mut c = game_of(d);
    crate::saved_games::restore(&mut c, &save).unwrap();
    // (A save is a won round's end and holds no bloons: the bosses that come after it have their bars.)
    assert!(c.debug_spawn("Lych1", 1, 0.0) && c.debug_spawn("Bloonarius1", 1, 0.0));
    c.step();
    assert_eq!(shown(&c), shown(&g));
}

/// With the game's data on this computer: rounds 39 to 41 with fourteen squads and the round's boss, step by step beside the
/// same game with every attack's segments looked up anew (`reference_targeting`): the same co-op checksum after every step.
/// ARMY_STEPS: how many (6000), ARMY_FROM: the first round (39).
#[test]
#[ignore = "minutes long, needs the game's data; cargo test --profile game army_remembers -- --ignored --nocapture"]
fn army_remembers_its_segments() {
    let plain = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).unwrap();
    let d: Value = serde_json::from_str(&with_army_war(&plain, "")).unwrap();
    let number = |k: &str, or: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let kinds = [("infantry", [3, 2, 0]), ("artillery", [2, 3, 0]), ("mages", [3, 2, 0]), ("lucky-dip", [3, 0, 2]), ("infantry", [0, 3, 2]), ("air-force", [3, 2, 0]), ("artillery", [3, 0, 2]),
        ("mages", [0, 2, 3]), ("city", [2, 3, 0]), ("lucky-dip", [4, 2, 0]), ("infantry", [4, 2, 0]), ("artillery", [0, 2, 4]), ("mages", [4, 0, 2]), ("infantry", [2, 0, 5])];
    let modes = [TargetMode::First, TargetMode::Last, TargetMode::Close, TargetMode::Strong];
    let made = || {
        let mut g = game_of(d.clone());
        // (The clock seeds these: both need the same.)
        g.freeplay_seed = 12345;
        g.synced = None;
        (g.cash, g.lives) = (1e10, 1e9);
        for (i, (kind, tiers)) in kinds.iter().enumerate() {
            let k = def(&g, &format!("army-war-{kind}"));
            assert!(g.place_at(k, [(i % 7) as f32 * 140.0 - 420.0, (i / 7) as f32 * 200.0 - 100.0], false));
            let id = g.towers.iter().rev().find(|t| t.sub.is_none()).unwrap().id;
            for p in 0..3 { for _ in 0..tiers[p] { let t = g.towers.iter().position(|t| t.id == id).unwrap(); assert!(g.upgrade(t, p)); } }
        }
        g.step();
        for (i, t) in g.towers.iter_mut().enumerate() { t.target = modes[i % 4]; }
        g.round = number("ARMY_FROM", 39) as _;
        g
    };
    let (mut new, mut old) = (made(), made());
    old.reference_targeting = true;
    let mut time = [0.0f64; 2];
    let steps = number("ARMY_STEPS", 6000);
    let mut most = 0;
    for step in 0..steps {
        for (i, g) in [&mut new, &mut old].into_iter().enumerate() {
            if !g.round_active { g.start_round(); }
            // (Half way, some squads move on: sold, and others in their place.)
            if step == steps / 2 { let t = g.towers.iter().position(|t| t.sub.is_none()).unwrap(); g.sell(t); }
            let t = std::time::Instant::now();
            g.step();
            time[i] += t.elapsed().as_secs_f64();
            g.sfx.clear();
            g.place_fx.clear();
            g.removed.clear();
        }
        most = most.max(new.bloons.len());
        assert!(new.coop_digest() == old.coop_digest(), "apart at step {step}, round {}", new.round + 1);
    }
    eprintln!("ARMY SAME: {steps} steps to round {}, {} monkeys, up to {most} bloons, {} pops; ms a step new {:.2} old {:.2}", new.round + 1, new.towers.len(), new.popped,
        time[0] * 1000.0 / steps as f64, time[1] * 1000.0 / steps as f64);
}

/// The mod's bosses run the game's boss rules against its squads (no boss event): one at a time,
/// the stronger one waiting, and a saved match keeps the boss out.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn army_war_bosses_run_the_boss_rules() {
    let root = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted"));
    let real = std::fs::read_to_string(root.join("game/game.json")).unwrap();
    let army: Value = serde_json::from_str(&with_army_war(&real, "")).unwrap();
    let new = || {
        let mut d: crate::data::GameData = serde_json::from_value(army.clone()).unwrap();
        crate::boss_event::dress_wave_bosses(&root, &mut d);
        let mut g = Game::new(d);
        g.freeplay_seed = 7;
        g.cash = 1e12;
        g.lives = 1e9;
        for name in ["army-war-city", "army-war-infantry", "army-war-artillery"] {
            let i = def(&g, name);
            let spots = (0..4000).map(|k| [-400.0 + (k % 60) as f32 * 14.0, -250.0 + (k / 60) as f32 * 14.0]);
            for at in spots.filter(|_| true) {
                if g.can_place(i, at) && g.place(i, at) { break; }
            }
            g.step();
        }
        for t in 0..g.towers.iter().filter(|t| t.sub.is_none()).count() {
            for path in [0, 0, 0, 0, 0, 1, 1] {
                let Some(k) = (0..g.towers.len()).filter(|&k| g.towers[k].sub.is_none()).nth(t) else { break };
                g.upgrade(k, path);
                g.step();
            }
        }
        g
    };
    let kind = |g: &Game, n: &str| *g.by_name.get(n).unwrap_or_else(|| panic!("no {n}; toughened {:?}", g.defs.iter().filter(|d| d.normal_health.is_some()).count()));
    for name in ["Bloonarius1", "Lych1", "Dreadbloon1", "Vortex2", "Blastapopoulos3", "Diamondback2", "Phayze4", "Bloonarius5"] {
        let mut g = new();
        let k = kind(&g, name);
        g.start_round();
        let id = g.spawn_emitted(k, 0);
        assert!(id != 0, "{name}");
        assert!(g.boss_game.as_ref().is_some_and(|b| b.wave && b.current.is_some_and(|c| c.0 == id) && b.tier.is_some()), "{name}");
        assert!(g.boss_event().is_none() && g.wave_bosses().len() == 1, "{name}");
        let (mut stunned, mut bloons, mut health) = (0usize, 0usize, i32::MAX);
        let mut spent = Vec::new();
        for f in 0..6000 {
            let at = std::time::Instant::now();
            g.step();
            spent.push(at.elapsed().as_secs_f64() * 1000.0);
            // (The squads alone hardly scratch these: the skulls by hand.)
            if f % 500 == 499 && let Some(j) = g.bloons.iter().position(|b| b.id == id) {
                let (hp, hit) = (g.bloons[j].hp, g.defs[k].max_health as i32 / 10);
                if hp > hit { g.boss_hit(j, hp, hit); g.bloons[j].hp -= hit; }
            }
            stunned = stunned.max((0..g.towers.len()).filter(|&t| g.towers[t].boss_stun > 0.0).count());
            bloons = bloons.max(g.bloons.len());
            if let Some(b) = g.bloons.iter().find(|b| b.id == id) { health = health.min(b.hp); }
            // (The weak first boss may be dead by then.)
            if (f == 1500 || f == 5000) && g.bloons.iter().any(|b| b.id == id) {
                let save = crate::saved_games::snapshot(&g, "test", "Medium", None, "fp");
                let mut h = new();
                crate::saved_games::restore(&mut h, &save).unwrap();
                assert!(h.boss_game.as_ref().is_some_and(|b| b.wave && b.current.is_some()), "{name}: loaded");
                for _ in 0..600 { h.step(); }
            }
        }
        spent.sort_by(f64::total_cmp);
        println!("{name}: step ms median {:.2}, 99% {:.2}, most {:.1}", spent[3000], spent[5940], spent[5999]);
        println!("{name}: most stunned {stunned}, most bloons {bloons}, lowest health {health} of {}, towers {}, alive {}", g.defs[k].max_health, g.towers.len(), g.bloons.iter().any(|b| b.id == id));
        assert!(!g.boss_victory() && !g.game_over, "{name}");
    }
    // The last round stays open while its own boss lives: no victory.
    let mut g = new();
    let k = kind(&g, "Vortex2");
    g.round = g.end_round - 1;
    g.start_round();
    for _ in 0..1800 { g.step(); }
    assert!(!g.won && g.round_active && g.bloons.iter().any(|b| b.kind == k), "last round held by its boss");
    // The minions, and what comes out of them, have the normal game's health; the round's own stay toughened.
    let mut g = new();
    let (ceramic, moab) = (kind(&g, "Ceramic"), kind(&g, "Moab"));
    let (soft, soft_moab) = (kind(&g, "Ceramic~plain"), kind(&g, "Moab~plain"));
    assert_eq!(g.defs[ceramic].max_health, 30);
    assert_eq!((g.defs[soft].max_health, g.defs[soft_moab].max_health), (10, 200));
    assert!(g.defs[soft_moab].children.iter().all(|c| c == "Ceramic~plain"), "{:?}", g.defs[soft_moab].children);
    assert_eq!(g.defs[moab].max_health, 600);
    g.start_round();
    let id = g.spawn_emitted(kind(&g, "Bloonarius1"), 0);
    for _ in 0..200 { g.step(); }
    let j = g.bloons.iter().position(|b| b.id == id).unwrap();
    let (hp, hit) = (g.bloons[j].hp, g.bloons[j].hp * 3 / 10);
    g.boss_hit(j, hp, hit);
    let mut soft_seen = false;
    for _ in 0..300 {
        g.step();
        assert!(g.bloons.iter().all(|b| b.kind != ceramic || b.spawn_round == 0), "a toughened minion");
        soft_seen |= g.bloons.iter().any(|b| g.bloon_name(b.kind).is_some_and(|n| n.ends_with("~plain")));
    }
    println!("minions with normal health seen: {soft_seen}");
    // Vortex's stun and Lych's drain act on a squad's members: a squad put down beside the boss.
    for (name, radius) in [("Vortex2", 65.0f32), ("Lych1", 0.0)] {
        let mut g = new();
        while let Some(t) = g.towers.iter().position(|t| t.sub.is_none()) { g.sell(t); }
        g.step();
        let k = kind(&g, name);
        let radius = if radius > 0.0 { radius } else {
            let root = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted"));
            crate::boss_logic::load(&root)[name].behaviors.iter().find(|b| b["type"] == "AbsorbTowerBuffsActionModel").and_then(|b| b["radius"].as_f64()).expect("the drain's radius") as f32
        };
        g.start_round();
        let id = g.spawn_emitted(k, 0);
        for _ in 0..90 { g.step(); }
        let at = g.bloons.iter().find(|b| b.id == id).unwrap().pos;
        let i = def(&g, "army-war-infantry");
        let spot = (1..30).flat_map(|r| (0..32).map(move |a| {
            let (r, a) = (r as f32 * 6.0, a as f32 * std::f32::consts::TAU / 32.0);
            [at[0] + r * a.cos(), at[1] + r * a.sin()]
        })).find(|&p| g.can_place(i, p)).expect("ground beside the boss");
        assert!(g.place(i, spot));
        for _ in 0..if name == "Vortex2" { 100 } else { 250 } { g.step(); }
        if name == "Vortex2" {
            let j = g.bloons.iter().position(|b| b.id == id).unwrap();
            let (hp, hit) = (g.bloons[j].hp, g.bloons[j].hp * 3 / 10);
            g.boss_hit(j, hp, hit);
            g.step();
        }
        let pos = g.bloons.iter().find(|b| b.id == id).unwrap().pos;
        let members: Vec<usize> = (0..g.towers.len()).filter(|&t| g.towers[t].sub.is_some()).collect();
        let within: Vec<usize> = members.iter().copied().filter(|&t| (g.towers[t].pos[0] - pos[0]).hypot(g.towers[t].pos[1] - pos[1]) < radius - 3.0).collect();
        let hit = within.iter().filter(|&&t| if name == "Vortex2" { g.towers[t].boss_stun > 0.0 } else { g.towers[t].absorbed_step > 0 }).count();
        println!("minions scene {name}: radius {radius}, members {}, in range {}, acted on {hit}", members.len(), within.len());
        assert!(!within.is_empty() && hit == within.len(), "{name}");
        let save = crate::saved_games::snapshot(&g, "test", "Medium", None, "fp");
        let mut h = new();
        crate::saved_games::restore(&mut h, &save).unwrap();
    }
    // Weaker: left out. Stronger: waits for the one out to die.
    let mut g = new();
    let (weak, mid, strong) = (kind(&g, "Bloonarius1"), kind(&g, "Lych1"), kind(&g, "Vortex2"));
    g.start_round();
    let id = g.spawn_emitted(mid, 0);
    assert_eq!(g.spawn_emitted(weak, 0), 0);
    assert_eq!(g.boss_game.as_ref().unwrap().next, None);
    assert_eq!(g.spawn_emitted(strong, 0), 0);
    assert_eq!(g.boss_game.as_ref().unwrap().next, Some(strong));
    let j = g.bloons.iter().position(|b| b.id == id).unwrap();
    g.bloons.remove(j);
    g.step();
    assert!(g.bloons.iter().any(|b| b.kind == strong), "the stronger one comes");
    assert_eq!(g.boss_game.as_ref().unwrap().next, None);
    // Co-op: a player who crashed gets the host's state with a boss out, and both games stay the same.
    for name in ["Lych1", "Vortex2", "Bloonarius5"] {
        use crate::coop_game::{Replica, States};
        use rrbtd6_coop::Frame;
        let mut g = new();
        let k = kind(&g, name);
        g.cash = 650.0;
        let mut r = Replica::new(vec![0, 1]).unwrap();
        r.prepare(&mut g).unwrap();
        let start = Box::new(g.clone());
        r.start = Some(start.clone());
        g.start_round();
        assert!(g.spawn_emitted(k, 0) != 0);
        let run = |g: &mut Game, r: &mut Replica, from: u64, to: u64| for number in from..to { r.apply(g, &Frame { number, actions: Vec::new() }).unwrap(); };
        run(&mut g, &mut r, 1, 900);
        let known = crate::saved_state::known(&r).unwrap();
        let packed = crate::saved_state::pack(&crate::saved_state::bytes(&g, &r, &known).unwrap(), &known.hash).unwrap();
        let (mut h, mut q) = ((*start).clone(), Replica::new(vec![0, 1]).unwrap());
        q.start = Some(start);
        assert!(States::default().load(&mut h, &mut q, 899, &packed), "{name}: the state loads");
        assert_eq!(r.digest(&g), q.digest(&h), "{name}");
        for to in [1200, 1800, 2400] {
            let from = r.frame + 1;
            run(&mut g, &mut r, from, to);
            run(&mut h, &mut q, from, to);
            assert_eq!(r.digest(&g), q.digest(&h), "{name}: frame {to}");
        }
        println!("{name}: co-op state {} KB, the same after it", packed.len() >> 10);
    }
}

/// The path tables of a mod's world have a fixed most, however long its ways are.
#[test]
fn a_worlds_path_tables_are_capped() {
    let point = |x: f32| serde_json::json!([x, 0.0]);
    let map: crate::data::MapData = serde_json::from_value(serde_json::json!({ "path": [point(0.0), point(1.0)], "areas": [], "paths": [{ "points": [point(0.0), point(3e7)] }] })).unwrap();
    assert!(crate::game::world::table_step(&map) >= 10.0, "thirty million units in at most three million entries");
}

/// What each map takes to load with the mod on (the lanes and strays grow with its roads).
#[test]
#[ignore]
fn army_war_load_memory() {
    let root = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted"));
    let real = std::fs::read_to_string(root.join("game/game.json")).unwrap();
    let army: Value = serde_json::from_str(&with_army_war(&real, "")).unwrap();
    let rss = || String::from_utf8(std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output().unwrap().stdout).unwrap().trim().parse::<u64>().unwrap_or(0) / 1024;
    let mut maps: Vec<_> = std::fs::read_dir(root.join("maps")).unwrap().filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.join("map.json").exists()).collect();
    maps.sort();
    let only = std::env::var("ARMY_MAPS").ok();
    for m in maps {
        let name = m.file_name().unwrap().to_string_lossy().into_owned();
        if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == name)) { continue; }
        let mut d: crate::data::GameData = serde_json::from_value(army.clone()).unwrap();
        d.map = serde_json::from_str(&std::fs::read_to_string(m.join("map.json")).unwrap()).unwrap();
        crate::boss_event::dress_wave_bosses(&root, &mut d);
        let (before, at) = (rss(), std::time::Instant::now());
        let g = Game::new(d);
        let points: usize = g.tracks.iter().map(|t| t.pts.len()).sum();
        let took = rss().saturating_sub(before);
        println!("MEM {name}: +{took} MB, {} ways, {points} points, {:.1} s", g.tracks.len(), at.elapsed().as_secs_f64());
        assert!(took < 400, "{name}: {took} MB to load");
    }
}

/// The made-up data with every tier of the five boss families (each its own health) and `rounds` rounds of reds.
fn boss_data(rounds: usize) -> String {
    let mut d = made_up();
    for (n, family) in BOSS_FAMILIES.iter().enumerate() {
        for tier in 1..=5 {
            d["bloons"][format!("{family}{tier}")] = json!({"speed": 1.0, "maxHealth": 1000 * tier + 7 * n, "radius": 30, "leakDamage": 0, "layer_number": 1, "isMoab": true, "isBoss": true, "children": []});
        }
    }
    let red = json!([{"bloon": "Red", "count": 5, "start": 0.0, "duration": 1.0}]);
    d["rounds"] = Value::Array(vec![red; rounds]);
    d.to_string()
}
const BOSS_FAMILIES: [&str; 7] = ["Bloonarius", "Lych", "Vortex", "Blastapopoulos", "Phayze", "Dreadbloon", "Diamondback"];
/// The settings with these families on and the others off.
fn only(mask: u32) -> String {
    BOSS_FAMILIES.iter().enumerate().map(|(k, f)| format!("boss_{}={}", f.to_lowercase(), mask >> k & 1)).collect::<Vec<_>>().join(",")
}
/// The bosses that lead a round: (round, bloon, its health).
fn leaders(game: &Value) -> Vec<(usize, String, u64)> {
    game["rounds"].as_array().unwrap().iter().enumerate().flat_map(|(r, v)| v.as_array().unwrap().iter()
        .filter_map(move |g| { let id = g["bloon"].as_str().unwrap(); (game["bloons"][id]["isBoss"] == true).then(|| (r + 1, id.to_owned(), game["bloons"][id]["maxHealth"].as_u64().unwrap())) })).collect()
}

/// The boss switches: all on is the list as it was; a boss that is off never comes, its round goes to one that is on
/// with the health it would have had; with all off no boss comes.
#[test]
fn only_bosses_that_are_on_come() {
    let data = boss_data(120);
    let game = |settings: &str| serde_json::from_str::<Value>(&with_army_war(&data, settings)).unwrap();
    let all = leaders(&game(""));
    assert_eq!(all.iter().map(|b| (b.0, b.1.as_str())).collect::<Vec<_>>(), [(20, "Bloonarius1"), (40, "Lych1"), (50, "Dreadbloon1"), (60, "Vortex2"), (80, "Blastapopoulos3"), (90, "Diamondback2"), (100, "Phayze4"), (120, "Bloonarius5")]);
    assert_eq!(leaders(&game(&only(127))), all);
    assert!(leaders(&game(&only(0))).is_empty());
    for mask in 1..127u32 {
        let got = leaders(&game(&only(mask)));
        assert_eq!(got, leaders(&game(&only(mask))), "the same on every computer");
        assert_eq!(got.iter().map(|b| b.0).collect::<Vec<_>>(), [20, 40, 50, 60, 80, 90, 100, 120], "mask {mask}");
        // (One family alone has five kinds for eight rounds: some share another's health.)
        let other = got.iter().zip(&all).filter(|(a, b)| a.2 != b.2).count();
        assert!(other <= 3 * usize::from(mask.count_ones() == 1), "mask {mask}: {got:?}");
        for (round, id, _) in &got {
            let family = id.trim_end_matches(|c: char| c.is_ascii_digit());
            assert!(mask >> BOSS_FAMILIES.iter().position(|f| *f == family).unwrap() & 1 == 1, "mask {mask} round {round}: {id} is off");
        }
    }
}

/// Every mix plays all its rounds to the end: no round waits for a boss that isn't coming, and the last one ends.
#[test]
fn every_boss_mix_plays_to_the_last_round() {
    let data = boss_data(120);
    for (mask, bosses) in [(0u32, 0usize), (0b10110, 8), (127, 8)] {
        let mut g = game_of(serde_json::from_str(&with_army_war(&data, &format!("{},wander=2,shortcuts=0,calm=0,map_size=1", only(mask)))).unwrap());
        g.lives = 1e12;
        let mut seen = std::collections::BTreeSet::new();
        let (mut frames, mut was) = (0, g.round);
        while g.round < 120 || g.round_active {
            // (The mode's last round is a win on the way: on into free play.)
            if g.won { (g.won, g.freeplay) = (false, true); }
            if !g.round_active { g.start_round(); }
            g.step();
            seen.extend(g.bloons.iter().filter(|b| g.defs[b.kind].is_boss).map(|b| b.id));
            (frames, was) = if g.round == was { (frames + 1, was) } else { (0, g.round) };
            assert!(frames < 60 * 600, "mask {mask}: round {} never ends", g.round);
        }
        assert_eq!(seen.len(), bosses, "mask {mask}");
    }
}

/// The small settings: each as before at its default, and doing what it says.
#[test]
fn army_wars_small_settings() {
    let data = boss_data(40);
    let game = |settings: &str| serde_json::from_str::<Value>(&with_army_war(&data, settings)).unwrap();
    let was = game("");
    assert_eq!(was, game("amount=100,boss_health=100,wander=1,shortcuts=1,calm=1"));
    let count = |g: &Value| g["rounds"][0].as_array().unwrap().iter().map(|x| x["count"].as_u64().unwrap()).sum::<u64>();
    assert_eq!((count(&was), count(&game("amount=50")), count(&game("amount=150"))), (50, 25, 75));
    let money = |g: &Value| g["modes"]["Medium"]["cash_mult"].as_f64().unwrap_or(1.0);
    for amount in [50, 150] {
        let changed = game(&format!("amount={amount}"));
        assert!((money(&changed) * count(&changed) as f64 - money(&was) * count(&was) as f64).abs() < 1e-9, "a round pays the same");
        assert_eq!(changed["start"], was["start"]);
    }
    let boss = |g: &Value| leaders(g)[0].2;
    assert_eq!((boss(&game("boss_health=50")), boss(&game("boss_health=200"))), (boss(&was) / 2, boss(&was) * 2));
    let weave = |g: &Value| (g["world"]["weave"].as_f64().unwrap_or(0.0), g["world"]["strays"].as_u64().unwrap_or(0));
    assert_eq!((weave(&was), weave(&game("wander=0")), weave(&game("wander=2")), weave(&game("shortcuts=0"))), ((11.0, 7), (0.0, 7), (22.0, 7), (11.0, 0)));
    let start = |g: &Value| g["rounds"][19].as_array().unwrap().iter().map(|x| x["start"].as_f64().unwrap()).fold(f64::INFINITY, f64::min);
    let (none, long) = (start(&game("calm=0")), start(&game("calm=2")));
    assert!((start(&was) - none - 7.0).abs() < 1e-9 && (long - none - 14.0).abs() < 1e-9, "{none} {} {long}", start(&was));
}

/// Two players with their own settings: the room plays the host's, whatever the guest has saved.
#[test]
fn a_rooms_army_war_is_the_hosts() {
    let dir = std::env::temp_dir().join(format!("rrbtd6-army-host-{}", std::process::id()));
    let folder = dir.join("mods").join("army-war");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("mod.json"), include_str!("../../../tools/mod_examples/army-war/mod.json")).unwrap();
    std::fs::create_dir_all(dir.join("local_extracted").join("game")).unwrap();
    std::fs::write(dir.join("local_extracted").join("game").join("game.json"), boss_data(40)).unwrap();
    let root = dir.join("local_extracted");
    let ids = ["army-war".to_owned()];
    let per_match = [("army-war".to_owned(), [("boss_lych".to_owned(), 0.0), ("amount".to_owned(), 50.0)].into())].into();
    let packages = crate::modding::match_packages(&root, &ids, &per_match);
    std::fs::remove_dir_all(&dir).ok();
    let package = packages.unwrap().remove(0);
    let sent = crate::modding::Manifest::parse(package.manifest.as_bytes()).unwrap();
    assert!(!sent.uses_settings(), "nothing left for the guest's own settings to fill in");
    let guests = |settings: &str| with_manifest(&boss_data(40), settings, package.manifest.as_bytes());
    assert_eq!(guests(""), guests("boss_lych=1,amount=150"));
    let game: Value = serde_json::from_str(&guests("")).unwrap();
    assert_eq!(leaders(&game).iter().map(|b| (b.0, b.1.trim_end_matches(char::is_numeric).to_owned())).collect::<Vec<_>>().len(), 2);
    assert!(leaders(&game).iter().all(|b| !b.1.starts_with("Lych")));
}

/// A match keeps its own settings: what a save holds of them, and the loaded game brings the same bosses.
#[test]
fn a_saved_army_war_match_keeps_its_bosses() {
    use crate::saved_games;
    let data = boss_data(40);
    let chosen = json!({"army-war": {"boss_lych": 0, "amount": 50}});
    // (A save holds the settings it began with, not those the player has by the time it is loaded.)
    let kept = saved_games::ModSetup::of(&json!({"mods": ["army-war"], "mod_settings": chosen.clone()}));
    let back: saved_games::ModSetup = serde_json::from_str(&serde_json::to_string(&kept).unwrap()).unwrap();
    assert_eq!(back.settings, chosen);
    let settings = "boss_lych=0,amount=50";
    let new = || game_of(serde_json::from_str(&with_army_war(&data, settings)).unwrap());
    let mut g = new();
    g.lives = 1e12;
    g.round = 39;
    let save = saved_games::snapshot(&g, "test", "Medium", None, "fp");
    let root = crate::save_file::tests::folder("army-bosses");
    saved_games::write_as(&root, "army", &save).unwrap();
    let save = saved_games::open(&root, "army").unwrap().unwrap();
    std::fs::remove_dir_all(root).unwrap();
    let mut h = new();
    saved_games::restore(&mut h, &save).unwrap();
    let next = |g: &mut Game| {
        g.start_round();
        for _ in 0..600 { g.step(); }
        g.bloons.iter().filter(|b| g.defs[b.kind].is_boss).map(|b| g.bloon_name(b.kind).unwrap().to_owned()).collect::<Vec<_>>()
    };
    let (was, now) = (next(&mut g), next(&mut h));
    assert_eq!(was, now);
    assert!(was.len() == 1 && !was[0].starts_with("Lych"), "{was:?}");
}

/// A match saved while the mod still had its performance switch keeps that setting; it loads and plays on.
#[test]
fn a_save_with_a_setting_the_mod_dropped_loads() {
    use crate::saved_games;
    let made = made_up().to_string();
    let old = game_of(serde_json::from_str(&with_army_war(&made, "performance=1")).unwrap());
    let mut g = old;
    g.cash = 2e9;
    let def = g.tower_defs.iter().position(|(id, _)| id == "army-war-infantry").unwrap();
    let at = (0..4000).map(|k| [200.0 + (k % 60) as f32 * 40.0, 200.0 + (k / 60) as f32 * 40.0]).find(|&p| g.can_place(def, p)).expect("ground");
    assert!(g.place(def, at));
    assert!(g.upgrade(0, 0));
    for _ in 0..30 { g.step(); }
    let save = saved_games::snapshot(&g, "test", "Medium", None, "fp");
    let mut now = game_of(army_war());
    saved_games::restore(&mut now, &save).unwrap();
    for _ in 0..30 { now.step(); }
    assert_eq!(now.towers.len(), g.towers.len());
    assert_eq!(now.towers[0].tiers, [1, 0, 0]);
}

/// A squad's Beast Handlers put their beasts together by themselves; handlers the player places stay as they are.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_squads_beast_handlers_merge_by_themselves() {
    let real = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).unwrap();
    let mut g = game_of(serde_json::from_str(&with_army_war(&real, "")).unwrap());
    g.cash = 1e9;
    let squad = def(&g, "army-war-outlaws");
    let at = (0..3000).map(|k| [-600.0 + (k % 60) as f32 * 20.0, -450.0 + (k / 60) as f32 * 20.0]).find(|&p| g.can_place(squad, p)).expect("ground");
    assert!(g.place(squad, at));
    g.step();
    for _ in 0..3 { let t = g.towers.iter().position(|t| t.sub.is_none()).unwrap(); assert!(g.upgrade(t, 2)); g.step(); }
    // (Two of the player's own, side by side.)
    let single = def(&g, "BeastHandler");
    for _ in 0..2 {
        let p = (0..3000).map(|k| [-600.0 + (k % 60) as f32 * 20.0, -450.0 + (k / 60) as f32 * 20.0]).find(|&p| g.can_place(single, p)).expect("ground");
        assert!(g.place(single, p));
        let t = g.towers.len() - 1;
        let t = (0..=t).rev().find(|&t| g.towers[t].def == single && g.towers[t].sub.is_none()).unwrap();
        g.upgrade(t, 2);
        g.step();
    }
    for _ in 0..200 { g.step(); }
    let handlers: Vec<usize> = (0..g.towers.len()).filter(|&t| g.towers[t].def == single).collect();
    let members: Vec<usize> = handlers.iter().copied().filter(|&t| g.towers[t].sub.as_ref().is_some_and(|s| s.spec.squad)).collect();
    assert!(members.len() >= 2 && !g.merges.is_empty(), "{} members, {} merges", members.len(), g.merges.len());
    let ids: std::collections::BTreeSet<u64> = members.iter().map(|&t| g.towers[t].id).collect();
    assert!(g.merges.iter().all(|m| ids.contains(&m.0) && ids.contains(&m.2)), "only the squad's own merge");
    // (Nothing is left to merge.)
    for &a in &members { for &b in &members { assert!(!(0..3).any(|slot| !g.gave_beast(a, slot) && g.merge_ok(a, slot, b)), "{a} still merges into {b}"); } }
}

/// A match saved when a squad was made of other monkeys loads: the squad keeps its paths and the money put into it,
/// and takes today's monkeys at its next upgrade at the latest.
#[test]
fn a_save_from_before_a_roster_change_loads() {
    use crate::saved_games;
    let made = made_up().to_string();
    let mut old: Value = serde_json::from_str(include_str!("../../../tools/mod_examples/army-war/mod.json")).unwrap();
    for e in old["content"].as_array_mut().unwrap() {
        if e["op"] == "squad" && e["dip"] != true { 
            // (Only the kind it starts with, as if the others came later.)
            let r = e["roster"].as_array_mut().unwrap();
            let first = r.iter().position(|k| k["count"][0].as_u64().unwrap_or(0) > 0).expect("starting monkeys");
            *r = vec![r[first].clone()];
        }
    }
    let mut g = game_of(serde_json::from_str(&with_manifest(&made, "", old.to_string().as_bytes())).unwrap());
    g.cash = 2e9;
    let squad = def(&g, "army-war-infantry");
    let at = (0..4000).map(|k| [200.0 + (k % 60) as f32 * 40.0, 200.0 + (k / 60) as f32 * 40.0]).find(|&p| g.can_place(squad, p)).expect("ground");
    assert!(g.place(squad, at));
    for _ in 0..3 { assert!(g.upgrade(0, 0)); g.step(); }
    for _ in 0..30 { g.step(); }
    let kinds = |g: &Game| g.towers.iter().filter(|t| t.sub.as_ref().is_some_and(|s| s.spec.squad)).map(|t| (t.def, t.tiers)).collect::<std::collections::BTreeSet<_>>();
    let (paths, spent) = (g.towers[0].tiers, g.towers[0].invested);
    let save = saved_games::snapshot(&g, "test", "Medium", None, "fp");
    let mut now = game_of(army_war());
    saved_games::restore(&mut now, &save).unwrap();
    for _ in 0..30 { now.step(); }
    assert!(!kinds(&g).is_empty(), "the old squad had monkeys");
    assert_eq!((now.towers[0].tiers, now.towers[0].invested), (paths, spent));
    eprintln!("ARMY old save: {} kinds saved, {} after loading", kinds(&g).len(), kinds(&now).len());
    now.cash = 2e9;
    assert!(now.upgrade(0, 0));
    for _ in 0..30 { now.step(); }
    assert!(kinds(&now).len() > kinds(&g).len(), "{:?} then {:?}", kinds(&g), kinds(&now));
}

/// A sensible mixed army: mostly squads of `main`, each on its own path, with a few others for lead and camo;
/// the next thing bought is the cheapest step of the plan. `style`: how many squads before upgrading.
fn play_mix(d: Value, main: &str, mode: &str, last: usize, style: usize) -> (usize, String) {
    let mut d: crate::data::GameData = serde_json::from_value(d).unwrap();
    d.mode = mode.into();
    crate::boss_event::dress_wave_bosses(&std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted")), &mut d);
    let mut g = Game::new(d);
    g.freeplay_seed = 7;
    let kind = |g: &Game, k: &str| def(g, &format!("army-war-{k}"));
    let spots = |g: &Game, def: usize| {
        let reach = g.tower_defs[def].1.range.min(120.0 * world::scale());
        let track: Vec<[f32; 2]> = { let t = &g.tracks[g.tracks.len() / 2]; (0..(t.length() / 8.0) as usize).map(|k| t.pos(k as f32 * 8.0)).collect() };
        let mut v: Vec<(usize, [f32; 2])> = Vec::new();
        for i in 0..64 {
            for j in 0..48 {
                let p = [(i as f32 / 63.0 - 0.5) * 1.9 * world::x(), (j as f32 / 47.0 - 0.5) * 1.9 * world::z()];
                let near = track.iter().filter(|q| (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) < reach * reach).count();
                if near > 0 { v.push((near, p)); }
            }
        }
        v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1[0].total_cmp(&b.1[0])).then(a.1[1].total_cmp(&b.1[1])));
        v
    };
    // (Squad by squad: kind and main path. The others: bombs for lead and groups, ninjas for camo, mages.)
    let plan: Vec<(usize, usize)> = [(main, 0), (main, 1), ("artillery", 0), (main, 2), ("infantry", 1), (main, 0), ("mages", 1), (main, 1), ("artillery", 2), (main, 2)]
        .iter().map(|&(k, p)| (kind(&g, k), p)).collect();
    let places: Vec<Vec<(usize, [f32; 2])>> = plan.iter().map(|&(d, _)| spots(&g, d)).collect();
    let mut bought: Vec<(u64, usize, usize)> = Vec::new();
    let mut failed = 0usize;
    let mut steps = 0u64;
    while (g.round as usize) < last && !g.game_over {
        if !g.round_active { g.start_round(); }
        if steps % 30 == 0 {
            for _ in 0..4 {
                let k = bought.len() % plan.len();
                let price = g.tower_defs[plan[k].0].1.cost as f64;
                let up = bought.iter().filter_map(|&(id, main_path, _)| {
                    let t = g.towers.iter().position(|t| t.id == id)?;
                    let order = [0, 0, 1, 1, 0, 0, 0, 1, 1, 2, 2];
                    let mut have = [0u8; 3];
                    let path = order.iter().map(|&o| (main_path + o) % 3).find(|&p| { have[p] += 1; have[p] > g.towers[t].tiers[p] && g.next_upgrade(t, p).is_some() })?;
                    g.next_upgrade(t, path).map(|(_, c)| (c, t, path))
                }).min_by(|a, b| a.0.total_cmp(&b.0));
                let first = bought.len() < [2, 4, 8][style];
                // (A mode's own prices: Hard takes 8% more than the model says.)
                let price = (price * if mode == "Hard" { 1.08 } else { 1.0 }).ceil() + 5.0;
                let squad_next = (first && (g.cash >= price || up.is_none_or(|(c, ..)| c > g.cash))) || (!first && up.is_none_or(|(c, ..)| price < c * [1.0, 1.0, 2.0][style]));
                if squad_next && failed < 40 {
                    if g.cash < price { break; }
                    let d = plan[k].0;
                    let n = g.towers.len();
                    if let Some(&(_, at)) = places[k].iter().find(|s| g.can_place(d, s.1)) && g.place(d, at) {
                        let id = g.towers[n..].iter().find(|t| t.def == d && t.sub.is_none()).map_or(0, |t| t.id);
                        bought.push((id, plan[k].1, d));
                        continue;
                    }
                    failed = 40; // (No room left.)
                }
                let Some((c, t, path)) = up else { break };
                if g.cash < c || !g.upgrade(t, path) { break; }
            }
        }
        g.step();
        g.sfx.clear();
        g.place_fx.clear();
        g.removed.clear();
        steps += 1;
        if steps > 1_500_000 { break; }
    }
    let mut left: std::collections::BTreeMap<&str, usize> = Default::default();
    for b in g.bloons.iter() { *left.entry(g.names[b.kind].as_str()).or_default() += 1; }
    let mut left: Vec<(&str, usize)> = left.into_iter().collect();
    left.sort_by(|a, b| b.1.cmp(&a.1));
    left.truncate(5);
    let how = format!("{} squads, {} monkeys, cash {:.0}, left {left:?}", bought.len(), g.towers.len(), g.cash);
    (if g.game_over { g.round as usize + 1 } else { last }, how)
}

/// The balance goal: every squad kind as the main one of a mix.
#[test]
#[ignore = "balance run; cargo test --profile game army_mix -- --ignored --nocapture"]
fn army_mix() {
    let real = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).unwrap();
    let only = std::env::var("ARMY_ONLY").unwrap_or_default();
    let modes = std::env::var("ARMY_MODE").unwrap_or_else(|_| "Easy,Medium,Hard".into());
    let set = std::env::var("ARMY_SET").unwrap_or_default();
    let army = std::env::var("ARMY_MANIFEST").map_or_else(|_| with_army_war(&real, &set), |v| with_manifest(&real, &set, &std::fs::read(v).unwrap()));
    let mut plans = Vec::new();
    for squad in ["infantry", "artillery", "air-force", "mages", "city", "outlaws", "lucky-dip"] {
        for mode in modes.split(',') { plans.push((squad, mode)); }
    }
    plans.retain(|p| only.split(',').any(|o| p.0.contains(o)));
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| while let Some(&(squad, mode)) = plans.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                let goal = if mode == "Hard" { 40 } else { 60 };
                let mut best = (0, String::new(), 0);
                for style in std::env::var("ARMY_STYLES").unwrap_or_else(|_| "1,2,0".into()).split(',').map(|v| v.parse().unwrap()) {
                    let (r, how) = play_mix(serde_json::from_str(&army).unwrap(), squad, mode, goal, style);
                    if r > best.0 { best = (r, how, style); }
                    if best.0 >= goal { break; }
                }
                eprintln!("PATHS MIX {squad} {mode}: round {} of {goal} (style {}; {})", best.0, best.2, best.1);
            });
        }
    });
}

