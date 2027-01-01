//! Towers on what other towers make (docs/dev/research/placement.md, "Towers on supports"): the Carrier Flagship's decks, an Ice
//! Monkey's ice, a Mermonkey's water, Pontoon and Portable Lake.
use super::*;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted");

fn new_game() -> (Game, [f32; 2]) {
    let mut d: crate::data::GameData = serde_json::from_str(&std::fs::read_to_string(format!("{ROOT}/game/game.json")).unwrap()).unwrap();
    d.map = serde_json::from_str(&std::fs::read_to_string(format!("{ROOT}/maps/logs/map.json")).expect("logs map exported")).unwrap();
    let pond = d.map.areas.iter().find(|a| a.kind == 1).expect("a water area").points.clone();
    let mut g = Game::new(d);
    g.cash = 1e6;
    let n = pond.len() as f32;
    (g, [pond.iter().map(|q| q[0]).sum::<f32>() / n, pond.iter().map(|q| q[1]).sum::<f32>() / n])
}

fn def(g: &Game, id: &str) -> usize {
    g.tower_defs.iter().position(|d| d.0 == id).unwrap()
}

/// Spots round `c`, nearest first.
fn round(c: [f32; 2], reach: usize) -> impl Iterator<Item = [f32; 2]> {
    (0..reach * 2).flat_map(move |r| (0..32).map(move |k| {
        let a = k as f32 / 32.0 * std::f32::consts::TAU;
        [c[0] + r as f32 * 0.5 * a.dcos(), c[1] + r as f32 * 0.5 * a.dsin()]
    }))
}

/// A tower of `id` at `tiers` on the first spot round `c` that takes it and `ok` likes: its id.
fn put(g: &mut Game, id: &str, tiers: [u8; 3], c: [f32; 2], ok: impl Fn(&Game, [f32; 2]) -> bool) -> u64 {
    let d = def(g, id);
    let p = round(c, 90).find(|&p| g.can_place(d, p) && ok(g, p)).unwrap_or_else(|| panic!("no spot for {id}"));
    assert!(g.place(d, p));
    let t = g.towers.iter().rposition(|t| t.sub.is_none()).unwrap();
    g.towers[t].tiers = tiers;
    g.towers[t].id
}

fn at(g: &Game, id: u64) -> usize {
    g.towers.iter().position(|t| t.id == id).expect("still there")
}

fn there(g: &Game, id: u64) -> bool {
    g.towers.iter().any(|t| t.id == id)
}

fn deck_mid(g: &Game, ship: u64, k: usize) -> [f32; 2] {
    let tw = &g.towers[at(g, ship)];
    let d = &g.tier_of(tw).unwrap().decks[k];
    let n = d.points.len() as f32;
    Game::deck_point(tw, d, [d.points.iter().map(|q| q[0]).sum::<f32>() / n, d.points.iter().map(|q| q[1]).sum::<f32>() / n])
}

fn on_deck(g: &mut Game, id: &str, ship: u64, k: usize) -> u64 {
    let mid = deck_mid(g, ship, k);
    let d = def(g, id);
    let t = put(g, id, [0, 0, 0], mid, |g, p| g.deck_hit(d, p).is_some_and(|x| g.towers[x.0].id == ship && x.2 == k));
    assert_eq!(g.towers[at(g, t)].area_on, Some((ship, k)));
    t
}

/// P-DECKSOLDLAST: the ship and the towers on both decks are sold, each for its own value; in CHIMPS none can be; a ship given up
/// for a Paragon or a temple still sells what it carried.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn flagship_goes_with_its_towers() {
    for how in 0..3 {
        let (mut g, c) = new_game();
        let ship = put(&mut g, "MonkeyBuccaneer", [5, 0, 0], c, |_, _| true);
        let on = [on_deck(&mut g, "DartMonkey", ship, 0), on_deck(&mut g, "NinjaMonkey", ship, 1)];
        let mut due: f64 = on.iter().map(|&o| g.sale_value(at(&g, o))).sum();
        let cash = g.cash;
        g.no_sell = true;
        assert!(g.sell_blocked(at(&g, ship)), "P-SELLGREY");
        g.sell(at(&g, ship));
        assert!(there(&g, ship) && there(&g, on[0]) && g.cash == cash, "no sale in CHIMPS");
        g.no_sell = how == 2;
        match how {
            0 => {
                due += g.sale_value(at(&g, ship));
                g.sell(at(&g, ship));
            }
            _ => {
                g.sacrificed.push(ship);
                g.remove_sacrificed();
            }
        }
        assert!(!there(&g, ship) && on.iter().all(|&o| !there(&g, o)), "all gone");
        assert_eq!(g.cash - cash, due, "way {how}");
    }
}

/// The Flagship keeps its decks through its crosspath, and as a Paragon: who stands there stays, at the height it had
/// (dontDestroyTowersWhenAreaChanges); sold later they all go.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn flagship_paragon_keeps_its_towers() {
    let (mut g, c) = new_game();
    let ship = put(&mut g, "MonkeyBuccaneer", [5, 0, 0], c, |_, _| true);
    let on = [on_deck(&mut g, "DartMonkey", ship, 0), on_deck(&mut g, "DartMonkey", ship, 1)];
    let stood: Vec<_> = on.iter().map(|&o| (g.towers[at(&g, o)].pos, g.towers[at(&g, o)].deck)).collect();
    let t = at(&g, ship);
    assert!(g.upgrade(t, 1), "5-1-0");
    let d = g.towers[t].def;
    let p = g.tower_tiers[d].as_ref().unwrap().paragon.clone().expect("Navarch of the Seas");
    g.make_paragon(t, &p, 1, 0, 0.0);
    g.step();
    assert_eq!(on.iter().map(|&o| (g.towers[at(&g, o)].pos, g.towers[at(&g, o)].deck)).collect::<Vec<_>>(), stood);
    on_deck(&mut g, "NinjaMonkey", ship, 0);
    g.sell(at(&g, ship));
    assert!(g.towers.iter().all(|t| t.sub.is_some()), "all sold");
}

/// P-DECKEDGE, P-DECKLEVEL: 0.75 x the radius stays inside the deck's outline; the ship and what is in the water don't count.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn deck_edges() {
    let (mut g, c) = new_game();
    let ship = put(&mut g, "MonkeyBuccaneer", [5, 0, 0], c, |_, _| true);
    let dart = def(&g, "DartMonkey");
    let mut seen = (0, 0);
    for k in 0..2 {
        let tw = &g.towers[at(&g, ship)];
        let poly: Vec<[f32; 2]> = g.tier_of(tw).unwrap().decks[k].points.iter().map(|q| Game::deck_point(tw, &g.tier_of(tw).unwrap().decks[k], *q)).collect();
        for p in round(deck_mid(&g, ship, k), 40).filter(|&p| Game::point_in_poly(p, &poly) && g.deck_hit(dart, p).unwrap().2 == k) {
            let inside = !Game::circle_crosses_poly(p, 4.5, &poly);
            assert_eq!(g.can_place(dart, p), inside, "{p:?} on deck {k}");
            if inside { seen.0 += 1 } else { seen.1 += 1 }
        }
    }
    assert!(seen.0 > 0 && seen.1 > 0, "{seen:?}");
}

/// P-ICESOLD: land towers on Arctic Wind's ice go with it, for their own value, unless another one's ice is there too or they are on land;
/// an upgrade or the Paragon sells none. One a Heli carries off leaves them the frame its reach is gone.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn ice_goes_with_its_monkey() {
    let (mut g, c) = new_game();
    let ice = put(&mut g, "IceMonkey", [0, 3, 0], c, |g, p| g.water_at(p));
    let dart = def(&g, "DartMonkey");
    let wet = |g: &Game, p: [f32; 2]| g.water_at(p) && g.deck_hit(dart, p).is_none();
    let on = put(&mut g, "DartMonkey", [0, 0, 0], c, wet);
    let land = put(&mut g, "DartMonkey", [0, 0, 0], c, |g, p| !g.water_at(p));
    let spot = g.towers[at(&g, on)].pos;
    assert!(g.zone_tops(at(&g, ice)) == vec![on], "the one on land isn't on the ice");
    // Upgrades keep it.
    let t = at(&g, ice);
    assert!(g.upgrade(t, 1) && g.upgrade(t, 1));
    g.step();
    assert!(there(&g, on));
    // A second one's ice under it too: it stays till both are gone.
    let other = put(&mut g, "IceMonkey", [0, 3, 0], spot, |g, p| g.water_at(p));
    assert!(g.zone_tops(at(&g, other)).contains(&on));
    g.sell(at(&g, ice));
    assert!(there(&g, on), "the other ice holds it");
    let due = g.sale_value(at(&g, on)) + g.sale_value(at(&g, other));
    let cash = g.cash;
    g.sell(at(&g, other));
    assert!(!there(&g, on) && there(&g, land));
    assert_eq!(g.cash - cash, due);
    // Lifted off.
    let ice = put(&mut g, "IceMonkey", [0, 3, 0], c, |g, p| g.water_at(p));
    let on = put(&mut g, "DartMonkey", [0, 0, 0], c, wet);
    let t = at(&g, ice);
    g.lift_tops(t);
    g.towers[t].redeploying = true;
    g.lifted_ice();
    assert!(there(&g, on), "still over it");
    g.towers[t].pos = [c[0] + 400.0, c[1]];
    g.lifted_ice();
    assert!(!there(&g, on) && there(&g, ice));
}

/// P-ICESOLD's other half: a water tower on a 5-x-x Mermonkey's pool on land.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn made_water_goes_with_its_mermonkey() {
    let (mut g, c) = new_game();
    let far = round(c, 90).find(|&p| !g.water_at(p) && g.can_place(def(&g, "MonkeyVillage"), p) && round(p, 16).all(|q| !g.water_at(q))).expect("dry land");
    let mer = put(&mut g, "Mermonkey", [5, 0, 0], far, |g, p| !g.water_at(p));
    let sub = put(&mut g, "MonkeySub", [0, 0, 0], far, |g, p| !g.water_at(p));
    let dart = put(&mut g, "DartMonkey", [0, 0, 0], far, |g, p| !g.water_at(p));
    g.sell(at(&g, mer));
    assert!(!there(&g, sub) && there(&g, dart));
}

/// P-DECKSTAYS: a Pontoon or a Lake sold takes only the towers that can't stand below; the rest are on the ground again. (The Powers are
/// placed as a game rule, no inventory.)
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn pontoon_and_lake_leave_who_can_stand() {
    let (mut g, c) = new_game();
    let Some(&pontoon) = g.power_tower_defs.get("Pontoon") else { return };
    let lake = g.power_tower_defs["PortableLake"];
    assert!(g.can_place(pontoon, c) && g.use_power("Pontoon", &serde_json::json!([]), c));
    let p = g.towers.last().unwrap().id;
    let dart = on_deck(&mut g, "DartMonkey", p, 0);
    g.sell(at(&g, p));
    assert!(!there(&g, dart), "a Dart Monkey can't swim");
    assert!(g.use_power("Pontoon", &serde_json::json!([]), c));
    let p = g.towers.last().unwrap().id;
    let ice = on_deck(&mut g, "IceMonkey", p, 0);
    g.sell(at(&g, p));
    let tw = &g.towers[at(&g, ice)];
    assert!(tw.deck.is_none() && tw.area_on.is_none(), "the Ice Monkey floats");
    let land = round([c[0] + 60.0, c[1]], 90).find(|&q| g.can_place(lake, q)).expect("a land spot for the Lake");
    assert!(g.use_power("PortableLake", &serde_json::json!([]), land));
    let l = g.towers.last().unwrap().id;
    let sub = on_deck(&mut g, "MonkeySub", l, 0);
    g.sell(at(&g, l));
    assert!(!there(&g, sub));
    assert!(g.use_power("PortableLake", &serde_json::json!([]), land));
    let l = g.towers.last().unwrap().id;
    let mer = on_deck(&mut g, "Mermonkey", l, 0);
    g.sell(at(&g, l));
    assert!(there(&g, mer) && g.towers[at(&g, mer)].z_area == Some(g.terrain_z(land)));
}

/// P-EDGEBOX: a Banana Farm's box keeps off the track's edges where its circle would not reach. (Corners: 15.9 against 11.25.)
#[test]
fn farm_box_at_an_edge() {
    let line = [[0.0f32, 0.0], [40.0, 40.0], [40.0, 41.0], [0.0, 1.0]];
    let c = [24.0f32, 3.0];
    assert!(!Game::circle_crosses_poly(c, 11.25, &line));
    assert!(Game::box_crosses_poly(c, [22.5, 22.5], &line));
    assert!(!Game::box_crosses_poly([40.0, 3.0], [22.5, 22.5], &line));
    assert!(Game::box_crosses_poly([20.0, 20.0], [100.0, 100.0], &line), "all of it in the box");
}

fn saved(g: &Game) -> Game {
    let s = crate::saved_games::snapshot(g, "Logs", "Medium", None, "fp");
    let bytes = serde_json::to_vec(&s).unwrap();
    let (mut back, _) = new_game();
    crate::saved_games::restore(&mut back, &serde_json::from_slice(&bytes).unwrap()).unwrap();
    back
}

fn standing(g: &Game) -> Vec<(String, [i64; 2], [u8; 3], Option<(u64, usize)>, i64)> {
    let mut v: Vec<_> = g.towers.iter().filter(|t| t.sub.is_none())
        .map(|t| (g.tower_defs[t.def].0.clone(), [(t.pos[0] * 100.0) as i64, (t.pos[1] * 100.0) as i64], t.tiers, t.area_on, (g.drawn_z(t) * 100.0) as i64)).collect();
    v.sort();
    v
}

/// Random play: supports placed, stood on, upgraded, sold, given up, on Logs' river. After every act no tower is on a deck that isn't there and
/// none stands where it can't; a save and its load change nothing, and the same act then ends the same in both.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn random_play_on_supports() {
    let (mut acts, mut sold_on) = (0, 0);
    for seed in 0..6u64 {
        let (mut g, c) = new_game();
        let mut x = seed * 7919 + 17;
        let mut rnd = move |n: usize| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) % n.max(1) as u64) as usize
        };
        let ids = ["MonkeyBuccaneer", "IceMonkey", "Mermonkey", "DartMonkey", "NinjaMonkey", "MonkeySub", "SuperMonkey"];
        let powers = ["Pontoon", "PortableLake"];
        for _ in 0..70 {
            g.cash = 1e7;
            let before: usize = g.towers.iter().filter(|t| t.sub.is_none()).count();
            let act = rnd(10);
            let spot = [c[0] + rnd(120) as f32 - 60.0, c[1] + rnd(120) as f32 - 60.0];
            let main: Vec<usize> = (0..g.towers.len()).filter(|&t| g.towers[t].sub.is_none()).collect();
            let play = |g: &mut Game| match act {
                0..=4 => {
                    // On a deck, by an Ice Monkey, or anywhere.
                    let decks: Vec<usize> = main.iter().copied().filter(|&t| g.tier(t).is_some_and(|x| !x.decks.is_empty())).collect();
                    let ice: Vec<usize> = main.iter().copied().filter(|&t| g.towers[t].tiers[1] > 2 && g.tower_defs[g.towers[t].def].0 == "IceMonkey").collect();
                    let n = spot[1].abs() as usize;
                    let mid = match act {
                        0..=2 if !decks.is_empty() => {
                            let t = decks[n % decks.len()];
                            deck_mid(g, g.towers[t].id, n % g.tier(t).unwrap().decks.len())
                        }
                        3 if !ice.is_empty() => g.towers[ice[n % ice.len()]].pos,
                        _ => spot,
                    };
                    let d = def(g, ids[(spot[0].abs() as usize * 3 + act) % ids.len()]);
                    if let Some(p) = round(mid, 25).find(|&p| g.can_place(d, p)) {
                        g.place(d, p);
                    }
                }
                5 => {
                    let n = powers[(spot[1].abs() as usize) % 2];
                    if let Some(&d) = g.power_tower_defs.get(n) {
                        if let Some(p) = round(spot, 12).find(|&p| g.can_place(d, p)) {
                            g.use_power(n, &serde_json::json!([]), p);
                        }
                    }
                }
                6 | 7 => {
                    // (6: one that can become a support, if there is one.)
                    let can = main.iter().copied().filter(|&t| ["MonkeyBuccaneer", "IceMonkey", "Mermonkey"].contains(&g.tower_defs[g.towers[t].def].0.as_str()) && g.towers[t].tiers == [0, 0, 0]);
                    if let Some(t) = can.last().filter(|_| act == 6).or(main.get(spot[0].abs() as usize % main.len().max(1)).copied()) {
                        // To the tier that makes its support.
                        let path = if g.tower_defs[g.towers[t].def].0 == "IceMonkey" { 1 } else { 0 };
                        let id = g.towers[t].id;
                        for _ in 0..5 {
                            // (A temple takes others away: the numbers move.)
                            if let Some(t) = g.towers.iter().position(|t| t.id == id) {
                                g.upgrade(t, path);
                            }
                        }
                    }
                }
                _ => {
                    // (8: one with towers on it, if there is one.)
                    let with = main.iter().copied().find(|&t| {
                        let id = g.towers[t].id;
                        g.towers.iter().any(|o| o.area_on.is_some_and(|a| a.0 == id)) || !g.zone_tops(t).is_empty()
                    });
                    if let Some(t) = with.filter(|_| act == 8).or(main.get(spot[1].abs() as usize % main.len().max(1)).copied()) {
                        g.sell(t);
                    }
                }
            };
            let mut twin = saved(&g);
            assert_eq!(standing(&twin), standing(&g), "seed {seed}: loaded otherwise than saved");
            play(&mut g);
            play(&mut twin);
            assert_eq!(standing(&twin), standing(&g), "seed {seed} act {act}: another end after a load");
            for t in 0..g.towers.len() {
                let tw = &g.towers[t];
                if tw.sub.is_some() {
                    continue;
                }
                if let Some((s, k)) = tw.area_on {
                    let ship = g.towers.iter().find(|x| x.id == s).expect("a tower on a deck that isn't there");
                    assert!(k < g.tier_of(ship).unwrap().decks.len());
                }
                assert!(g.can_stand(t) || g.ignores_areas(t), "seed {seed} act {act}: {} {:?} floats at {:?}", g.tower_defs[tw.def].0, tw.tiers, tw.pos);
            }
            acts += 1;
            if act >= 8 && g.towers.iter().filter(|t| t.sub.is_none()).count() + 1 < before {
                sold_on += 1;
            }
        }
    }
    assert!(acts == 420 && sold_on > 3, "{sold_on} of {acts} took towers with them");
}

/// P-TIERFOOT: the footprints the export has for a tier, a hero's level and a Paragon, in hand and standing. In 58.2 the
/// Super Monkey's 4-x-x and 5-x-x alone have their own (an update that changes that is right by itself; this list then too).
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn sun_temple_footprint() {
    let (mut g, c) = new_game();
    let own = |t: &Tier| t.place_radius.map(|r| (r, t.foot.clone().unwrap_or_default().rect));
    let mut got: Vec<(String, String, (f32, Option<[f32; 2]>))> = Vec::new();
    for (d, tiers) in g.tower_tiers.iter().enumerate() {
        let Some(tiers) = tiers else { continue };
        got.extend(tiers.tiers.iter().filter_map(|(k, t)| Some((g.tower_defs[d].0.clone(), k.clone(), own(t)?))));
        assert!(tiers.paragon.as_ref().is_none_or(|p| own(&p.tier).is_none()), "{}", g.tower_defs[d].0);
    }
    got.sort_by(|a, b| a.1.cmp(&b.1));
    let want: Vec<_> = ["400", "401", "402", "410", "420", "500", "501", "502", "510", "520"].iter()
        .map(|k| ("SuperMonkey".to_string(), k.to_string(), (if k.starts_with('4') { 20.0 } else { 25.0 }, Some([37.0, 40.0])))).collect();
    assert_eq!(got, want);
    let (sup, dart) = (def(&g, "SuperMonkey"), def(&g, "DartMonkey"));
    assert_eq!((g.tier_foot(sup, [3, 0, 2]).0, g.tier_foot(sup, [4, 0, 0]).0, g.tier_foot(sup, [5, 0, 1]).0), (11.0, 20.0, 25.0));
    // Placed: a spot between 0.75 x 11 and 0.75 x 25 from an edge takes the 0-0-0 alone.
    let free: Vec<[f32; 2]> = round(c, 90).filter(|&p| g.can_place(sup, p)).collect();
    let wide = free.iter().copied().find(|&p| g.can_place_tiered(sup, [5, 0, 1], p)).expect("room for a True Sun God");
    assert!(free.iter().any(|&p| !g.can_place_tiered(sup, [5, 0, 1], p)));
    // Standing: Darts beside it at 6 + 18.5 and above it at 6 + 20, not at 6 + 11.
    assert!(g.place(sup, wide));
    let t = g.towers.iter().rposition(|t| t.sub.is_none()).unwrap();
    let foot = g.tower_defs[dart].1.foot.clone().unwrap_or_default();
    let hit = |g: &Game, x: f32, y: f32| g.overlaps_towers([wide[0] + x, wide[1] + y], 6.0, &foot, None);
    assert!(hit(&g, 16.9, 0.0) && !hit(&g, 17.1, 0.0));
    for tiers in [[4, 0, 0], [5, 0, 1]] {
        g.towers[t].tiers = tiers;
        assert!(hit(&g, 24.4, 0.0) && !hit(&g, 24.6, 0.0) && hit(&g, 0.0, 25.9) && !hit(&g, 0.0, 26.1));
    }
    // A Paragon holds its place with its own model's, whatever that is.
    let mut para = (**g.tower_tiers[sup].as_ref().unwrap().by_tiers([0, 0, 0]).unwrap()).clone();
    g.towers[t].paragon = Some((1, std::sync::Arc::new(para.clone())));
    assert!(hit(&g, 16.9, 0.0) && !hit(&g, 17.1, 0.0));
    (para.place_radius, para.foot) = (Some(30.0), Some(crate::data::Footprint::default()));
    g.towers[t].paragon = Some((1, std::sync::Arc::new(para)));
    assert!(hit(&g, 35.9, 0.0) && !hit(&g, 36.1, 0.0));
}
