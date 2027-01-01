use super::super::tests_support::{game, place_near};
use super::super::DetMath;
use super::*;

fn root() -> &'static std::path::Path {
    std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted"))
}

/// A look is worn only when its model is installed; a data folder with numbers alone (the recordings' on the Mac) shows none.
fn no_art() -> bool {
    let none = !root().join("models/projectiles/FireworkBomb").is_dir();
    if none { eprintln!("skipped: no models in local_extracted"); }
    none
}

/// Every tower and Power item of the installed data.
fn items() -> Vec<String> {
    let all: serde_json::Value = serde_json::from_slice(&std::fs::read(root().join("game/trophy_changes.json")).unwrap()).unwrap();
    let ours = |c: &serde_json::Value| c["type"] == "TowerAssetChange" || c["type"] == "PowerAssetChange";
    all["items"].as_object().unwrap().iter().filter(|(_, l)| l.as_array().unwrap().iter().any(ours)).map(|(k, _)| k.clone()).collect()
}

fn wear(g: &mut Game, players: &[(Option<u8>, &[String])]) {
    let looks = MatchLooks::of_players(&g.dress.looks, root(), players);
    g.wear_looks(looks);
}

fn bytes<T: rrbtd6_snap::Snap>(v: &T) -> Vec<u8> {
    let mut w = rrbtd6_snap::Writer::default();
    v.put(&mut w);
    w.finish().unwrap()
}

/// The copies are what the game data with the names swapped would give (how the items were worn before they were each player's).
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_dressed_tier_is_the_data_with_the_names_swapped() {
    if no_art() { return; }
    let looks = TowerLooks::new(root(), &items()).unwrap();
    let g = game();
    let data: serde_json::Value = serde_json::from_slice(&std::fs::read(root().join("game/game.json")).unwrap()).unwrap();
    let (mut swapping, mut other) = (0, Vec::new());
    for (def, (id, _)) in g.tower_defs.iter().enumerate() {
        let names = looks.names(id, g.look_set(def));
        let Some(plain) = data["tower_tiers"].get(id).or_else(|| data["power_towers"].as_object()?.values().find(|p| p["name"] == **id)?.get("tiers")) else { continue };
        if names.is_empty() {
            continue;
        }
        let mut renamed = plain.clone();
        crate::trophy_cosmetics::rename(&mut renamed, &names);
        let read = |v| serde_json::from_value::<crate::data::TowerTiers>(v).unwrap();
        let (changed, plain, renamed) = (renamed != *plain, read(plain.clone()), read(renamed));
        swapping += changed as usize;
        let same = plain.tiers.iter().all(|(k, t)| bytes(&swapped(&**t, &names).unwrap()) == bytes(&*renamed.tiers[k]))
            && plain.paragon.as_ref().is_none_or(|p| bytes(&swapped(p, &names).unwrap()) == bytes(renamed.paragon.as_ref().unwrap()));
        if !same {
            other.push(id.clone());
        }
    }
    assert!(swapping >= 15, "{swapping} towers with something swapped");
    assert!(other.is_empty(), "{other:?}");
}

/// Looks only: each tower plays the same with every item on as with none.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn the_items_change_nothing_in_the_match() {
    if no_art() { return; }
    let items = items();
    let play = |def: usize, on: bool| {
        let mut g = game();
        g.freeplay_seed = 7;
        if on {
            wear(&mut g, &[(None, &items)]);
        }
        let p = (0..60).map(|k| g.track.pos(20.0 * k as f32)).flat_map(|c| (0..24).map(move |k| k as f32 / 24.0 * std::f32::consts::TAU)
            .flat_map(move |a| [24.0f32, 44.0, 74.0].map(|r| [c[0] + r * a.dcos(), c[1] + r * a.dsin()]))).find(|&p| g.can_place(def, p))?;
        assert!(g.place(def, p));
        let t = g.towers.iter().position(|t| t.def == def).unwrap();
        let (mut all, mut worn) = (Vec::new(), false);
        for tiers in [[0, 0, 0], [2, 0, 4], [5, 2, 0], [0, 5, 2], [2, 0, 5]] {
            if g.tower_tiers[def].as_ref().unwrap().by_tiers(tiers).is_none() {
                continue;
            }
            g.towers[t].tiers = tiers;
            worn |= bytes(g.tier(t).unwrap()) != bytes(&**g.tower_tiers[def].as_ref().unwrap().by_tiers(tiers).unwrap());
            g.debug_spawn("Zebra", 40, 0.0);
            for _ in 0..240 {
                g.step();
            }
            all.push((g.coop_digest(), g.popped));
        }
        Some((all, worn))
    };
    let mut worn = 0;
    for def in 0..game().tower_defs.len() {
        let (Some(on), Some(off)) = (play(def, true), play(def, false)) else { continue };
        assert_eq!(on.0, off.0, "{}", game().tower_defs[def].0);
        assert!(!off.1);
        worn += on.1 as usize;
    }
    assert!(worn >= 15, "{worn} towers with something swapped");
}

/// Two players' Bomb Shooters: each its owner's looks, whoever looks on; a third player's plain; what is in hand and a Power one's own.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_tower_and_a_power_wear_their_owners_looks() {
    if no_art() { return; }
    let mut g = game();
    let def = g.tower_defs.iter().position(|(n, _)| n == "BombShooter").unwrap();
    let ids: Vec<u64> = [180.0, 330.0, 480.0].map(|d| { let t = place_near(&mut g, def, d); g.towers[t].id }).into();
    g.coop_init_cash(vec![0, 1, 2]).unwrap();
    for (slot, id) in ids.iter().enumerate() {
        g.coop_wallets.as_mut().unwrap().owners.insert(*id, slot as u8);
    }
    let [a, b] = [["TPBombshooterFireworks", "GameUIPowerSkinRoadSpikesFlowerPatch"], ["TowerProjectileBombshooterPumpkin", "GameUIPowerSkinPinataCashDrop"]].map(|l| l.map(str::to_owned));
    let look = |g: &Game, id: u64| bytes(g.tier(g.towers.iter().position(|t| t.id == id).unwrap()).unwrap());
    let shot = |g: &Game, id: u64| g.looks(g.look_of(id)).and_then(|l| l.shot("BombShooter", g.look_set(def), "Bomb"));
    let plain = look(&g, ids[2]);
    wear(&mut g, &[(Some(0), &a), (Some(1), &b), (Some(2), &[])]);
    for view in [0, 1, 2] {
        g.coop_view = Some(view);
        assert_eq!([0, 1, 2].map(|i| shot(&g, ids[i])), [Some("FireworkBomb".to_owned()), Some("PumpkinBomb".to_owned()), None]);
        assert_eq!(look(&g, ids[2]), plain);
        assert!(look(&g, ids[1]) != plain && look(&g, ids[1]) != look(&g, ids[0]));
        assert_eq!(g.look_in_hand(), [Some(0), Some(1), None][view as usize]);
    }
    let spikes = g.power_projectiles["RoadSpikes"].clone();
    let mut used = |slot| { g.coop_wallets.as_mut().unwrap().actor = slot; g.power_dressed("RoadSpikes", spikes.clone()).pierce_sprites };
    assert_ne!(used(Some(0)), spikes.pierce_sprites);
    assert_eq!([used(Some(1)), used(Some(2)), used(None)], [(); 3].map(|_| spikes.pierce_sprites.clone()));
}

/// The items stay on through a tier bought, a hero's skin change and a Paragon.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn a_paragon_keeps_its_owners_looks() {
    if no_art() { return; }
    let mut g = game();
    let def = g.tower_defs.iter().position(|(n, _)| n == "BombShooter").unwrap();
    let t = place_near(&mut g, def, 180.0);
    let pdef = g.tower_tiers[def].as_ref().unwrap().paragon.clone().unwrap();
    wear(&mut g, &[(None, &items())]);
    let names = g.dress.looks.players[0].1.names("BombShooter", g.look_set(def));
    let want = bytes(&swapped(&pdef, &names).unwrap());
    assert_eq!(g.paragon_dressed(t, &pdef).map(|p| bytes(&p)), Some(want));
    let dressed = bytes(g.tier(t).unwrap());
    g.wear_skin(None, Some("Quincy"), None, &Default::default());
    assert_eq!(bytes(g.tier(t).unwrap()), dressed);
}
