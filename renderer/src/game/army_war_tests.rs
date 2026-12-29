//! The army-war example mod (tools/mod_examples/army-war) on made-up data: it loads, every squad stands,
//! upgrades and sells, and the balance run measures how far simple strategies get with it.
use super::army_tests::{add_hero, data, def, game_of, tower};
use super::*;
use serde_json::{Value, json};

/// The example's squads and how many stand in each by its Bigger path.
const SQUADS: [(&str, [usize; 6]); 7] = [
    ("army-war-infantry", [12, 15, 16, 17, 19, 20]), ("army-war-artillery", [8, 9, 11, 12, 14, 16]), ("army-war-air-force", [5, 6, 8, 9, 11, 12]),
    ("army-war-navy", [7, 9, 10, 12, 13, 15]), ("army-war-mages", [10, 12, 13, 15, 17, 19]), ("army-war-city", [5, 6, 7, 9, 10, 12]),
    ("army-war-lucky-dip", [14, 16, 18, 20, 22, 24]),
];
/// Made-up data with every tower the example mod's squads are made of.
fn made_up() -> Value {
    let mut d = data();
    for (id, cost, kind, set) in [("MonkeyAce", 800, "wide", 2), ("HeliPilot", 1500, "straight", 2), ("MonkeySub", 325, "straight", 2), ("MonkeyBuccaneer", 500, "wide", 2),
        ("WizardMonkey", 375, "wide", 4), ("Druid", 400, "straight", 4), ("IceMonkey", 500, "splash", 1), ("MonkeyVillage", 1200, "", 8), ("Alchemist", 550, "splash", 4), ("BananaFarm", 1250, "", 8), ("NinjaMonkey", 400, "straight", 4), ("SniperMonkey", 350, "straight", 2), ("TackShooter", 260, "wide", 1),
        ("Skywarden", 205, "straight", 2), ("Mermonkey", 300, "straight", 4), ("EngineerMonkey", 350, "straight", 8), ("SpikeFactory", 1000, "", 8)] {
        tower(&mut d, id, cost, kind, set);
    }
    for id in ["MonkeySub", "MonkeyBuccaneer"] { d["towers"][id]["areas"] = json!([1]); }
    d["towers"]["Mermonkey"]["areas"] = json!([1, 2]);
    for (_, t) in d["tower_tiers"]["MonkeyVillage"]["tiers"].as_object_mut().unwrap() {
        t["range"] = json!(40);
        t["supports"] = json!([{"id": "Drums", "kind": "rate", "mult": 0.85, "add": 0.0, "global": false, "self": false, "stacks": 1}]);
    }
    for id in ["Bloonarius1", "Lych1", "Vortex2", "Blastapopoulos3", "Phayze4", "Bloonarius5"] {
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
fn with_army_war(game: &str, settings: &str) -> String {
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
    assert_eq!(g.shop.iter().map(|s| s.id.as_str()).take(8).collect::<Vec<_>>(), [&["Quincy"], &SQUADS.map(|s| s.0)[..]].concat());
    assert!(g.shop[8..].iter().any(|s| s.id == "DartMonkey" && s.cost == 200.0), "the single towers stay below at their own price");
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
            let at = if *id == "army-war-navy" { [-470.0 + 120.0 * path as f32, 380.0] } else { [-450.0 + 150.0 * k as f32, 220.0 - 120.0 * path as f32] };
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
    assert_eq!(names.len(), 105);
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
    while (g.round as usize) < last && !g.game_over {
        if !g.round_active { g.start_round(); }
        if steps % 30 == 0 {
            // (Up to three purchases at a time.)
            for _ in 0..3 {
                let mine: Vec<usize> = (0..g.towers.len()).filter(|&t| g.towers[t].sub.is_none()).collect();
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
    (g.round as usize, g.lives / if world::scale() > 1.0 { 20.0 } else { 1.0 }, g.towers.len(), slowest)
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
    assert_eq!(bosses.len(), 6);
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

/// The mod's six bosses run the game's boss rules against its squads (no boss event): one at a time,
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
    for name in ["Bloonarius1", "Lych1", "Vortex2", "Blastapopoulos3", "Phayze4", "Bloonarius5"] {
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
