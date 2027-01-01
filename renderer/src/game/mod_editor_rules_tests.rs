//! Fields mods made in BTD6's Mod Editor set and no (or hardly any) shipped model has: P-CHARGES, P-IGNORESTUN, P-FREEZECHANCE; and the round sets they make (P-ROUNDSETINCOME).
use super::*;
use serde_json::{json, Value};

const NAME: &str = "Test Ability";

/// `n` towers of kind `tower` on the default map, its 0-0-0 changed by `edit`; a sandbox.
fn game(tower: &str, n: usize, edit: impl Fn(&mut Value)) -> Game {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).expect("game.json");
    let mut j: Value = serde_json::from_str(&text).unwrap();
    edit(&mut j["tower_tiers"][tower]["tiers"]["000"]);
    let mut d: crate::data::GameData = serde_json::from_value(j).unwrap();
    d.mode = String::new();
    let mut g = Game::new(d);
    g.cash = 1e9;
    g.sandbox = true;
    let def = g.tower_defs.iter().position(|d| d.0 == tower).unwrap();
    for x in (-140..140).step_by(15) {
        for y in (-100..100).step_by(15) {
            if g.towers.len() < n {
                g.place(def, [x as f32, y as f32]);
            }
        }
    }
    assert_eq!(g.towers.len(), n);
    g
}

fn group(g: &Game) -> (usize, usize) {
    let a = g.ability_menu().into_iter().find(|a| a.name == NAME).unwrap();
    (a.ready, a.stack)
}

/// The cooldown out stores a use and starts again, up to `charges`; a use takes a stored one first.
#[test]
fn additional_charges() {
    let mut g = game("DartMonkey", 1, |t| t["abilities"] = json!([{"name": NAME, "cooldown": 1.0, "charges": 2, "ready": true, "per_round": -1}]));
    g.step();
    // (Ready from the start: the first step already stores one and starts the cooldown.)
    assert_eq!((g.towers[0].ability_charges.get(NAME), g.towers[0].ability_cd[NAME]), (Some(&1), 60.0));
    assert_eq!(group(&g), (1, 1));
    for _ in 0..60 {
        g.step();
    }
    assert_eq!((g.towers[0].ability_charges[NAME], g.towers[0].ability_cd[NAME]), (2, 60.0));
    assert_eq!(group(&g), (1, 2));
    for _ in 0..60 {
        g.step();
    }
    assert_eq!((g.towers[0].ability_charges[NAME], g.towers[0].ability_cd[NAME]), (2, 0.0), "full: the cooldown stays out");
    assert_eq!(group(&g), (1, 3));
    for left in [1, 0] {
        assert!(g.player_ability(NAME));
        assert_eq!((g.towers[0].ability_charges[NAME], g.towers[0].ability_cd[NAME]), (left, 0.0));
    }
    assert!(g.player_ability(NAME));
    assert_eq!(g.towers[0].ability_cd[NAME], 60.0, "none stored: the cooldown");
    assert!(!g.player_ability(NAME));
    g.clear_cooldown(0, NAME);
    assert_eq!((g.towers[0].ability_charges[NAME], g.towers[0].ability_cd[NAME]), (2, 0.0));
    // A saved game keeps them.
    let s = crate::saved_games::snapshot(&g, "MonkeyMeadow", "Medium", None, "");
    assert!(s.towers[0].cooldowns.contains(&(format!("{NAME}#charges"), 2.0)));
}

/// Biohack's shut-off and a new boss stun leave a tower with ignoreStun alone.
#[test]
fn ignore_stun() {
    for sturdy in [false, true] {
        let mut g = game("DartMonkey", 1, |t| if sturdy { t["ignore_stun"] = json!(true) });
        assert_eq!(g.ignores_stun(0), sturdy);
        (g.towers[0].biohacked, g.towers[0].hack_stun) = (3.0, 2.0);
        g.step();
        assert_eq!(g.towers[0].boss_stun > 0.0, !sturdy);
    }
}

/// percentChanceToFreeze: 1 always freezes, 0 never, each hit one draw.
#[test]
fn freeze_chance() {
    let frozen = |chance: Option<f32>| {
        let mut g = game("IceMonkey", 1, |t| {
            fn set(v: &mut Value, c: Option<f32>) {
                match v {
                    Value::Object(m) => {
                        if m.get("kind").and_then(|k| k.as_str()) == Some("freeze") {
                            if let Some(c) = c {
                                m.insert("freeze_chance".into(), json!(c));
                            }
                        }
                        m.values_mut().for_each(|x| set(x, c));
                    }
                    Value::Array(l) => l.iter_mut().for_each(|x| set(x, c)),
                    _ => {}
                }
            }
            set(t, chance);
        });
        let red = g.names.iter().position(|n| n == "Green").unwrap();
        let at = g.towers[0].pos;
        let d = (0..g.tracks[0].cum.last().copied().unwrap_or(0.0) as i32).map(|d| d as f32)
            .min_by(|a, b| { let q = |d: f32| { let p = g.tracks[0].pos(d); (p[0] - at[0]).hypot(p[1] - at[1]) }; q(*a).total_cmp(&q(*b)) }).unwrap();
        let p = g.tracks[0].pos(d);
        // (Six draws at one half: without a seed all or none froze now and then.)
        g.freeplay_seed = 7;
        g.synced = None;
        g.towers[0].pos = [p[0] + 10.0, p[1]];
        for k in 0..6 {
            g.spawn_at(red, d - 6.0 + 2.0 * k as f32, 0, Birth::New);
        }
        let mut seen = 0;
        for _ in 0..60 {
            g.step();
            seen = seen.max(g.bloons.iter().filter(|b| b.frozen()).count());
        }
        seen
    };
    let all = frozen(None);
    assert!(all >= 4, "{all}");
    assert_eq!(frozen(Some(1.0)), all);
    assert_eq!(frozen(Some(0.0)), 0);
    let half = frozen(Some(0.5));
    assert!(half > 0 && half < all, "{half} of {all}");
}

/// P-ROUNDSETINCOME: the round set a mode plays brings its own income table; a mod's copy its base's or the one it names.
#[test]
fn round_set_income() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).expect("game.json");
    let mut j: Value = serde_json::from_str(&text).unwrap();
    j["income_sets"] = json!({"DefaultIncomeSet": {"thresholds": [[50, 1.0]], "final_mult": 0.5}, "Low": {"thresholds": [[5, 0.25]], "final_mult": 0.125}});
    j["round_set_income"] = json!({"DefaultRoundSet": "DefaultIncomeSet", "AlternateRoundSet": "Low"});
    for (id, base, income) in [("copy", "AlternateRoundSet", None), ("named", "DefaultRoundSet", Some("Low".to_string())), ("plain", "DefaultRoundSet", None)] {
        crate::modding::content::Edit::RoundSet { id: id.into(), base: base.into(), name: None, income }.apply(&mut j).unwrap();
    }
    assert!(crate::modding::content::Edit::RoundSet { id: "x".into(), base: "DefaultRoundSet".into(), name: None, income: Some("Nope".into()) }.apply(&mut j).is_err());
    let at = |set: Option<&str>| {
        let mut j = j.clone();
        let mode = j["start"]["mode"].as_str().unwrap().to_string();
        j["modes"][&mode]["round_set"] = json!(set);
        let mut d: crate::data::GameData = serde_json::from_value(j).unwrap();
        d.mode = mode;
        let g = Game::new(d);
        (g.income_mult_for(4), g.income_mult_for(5))
    };
    assert_eq!(at(None), (1.0, 1.0));
    assert_eq!(at(Some("AlternateRoundSet")), (0.25, 0.125));
    assert_eq!(at(Some("copy")), (0.25, 0.125));
    assert_eq!(at(Some("named")), (0.25, 0.125));
    assert_eq!(at(Some("plain")), (1.0, 1.0));
}

/// P-CASHDOUBLEABLE: with Double Cash a doubleable pickup pays twice, any other once.
#[test]
fn doubleable_pickups() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).expect("game.json");
    let mut j: Value = serde_json::from_str(&text).unwrap();
    fn mark(v: &mut Value) -> usize {
        match v {
            Value::Object(o) if o.contains_key("bonus_shared") => {
                o.insert("doubleable".into(), json!(true));
                1
            }
            Value::Object(o) => o.values_mut().map(mark).sum(),
            Value::Array(a) => a.iter_mut().map(mark).sum(),
            _ => 0,
        }
    }
    let income = |j: &Value, double: bool| {
        let mut d: crate::data::GameData = serde_json::from_value(j.clone()).unwrap();
        d.mode = String::new();
        let mut g = Game::new(d);
        g.cash = 1e6;
        g.apply_double_cash(double, [false; 4]);
        let def = g.tower_defs.iter().position(|d| d.0 == "BananaFarm").unwrap();
        let spots = (-140..140).step_by(15).flat_map(|x| (-100..100).step_by(15).map(move |y| [x as f32, y as f32]));
        assert!(spots.into_iter().any(|p| g.place(def, p)));
        assert_eq!(g.towers.len(), 1);
        g.cash = 0.0;
        g.start_round();
        let mut taken = std::collections::BTreeSet::new();
        for _ in 0..2400 {
            g.step();
            for k in 0..g.projectiles.len() {
                let pr = g.projectiles[k].clone();
                if pr.spec.cash.is_some() && taken.insert(pr.cseq) {
                    g.collect_projectile_cash(&pr);
                }
            }
        }
        (g.cash, g.towers[0].cash_earned)
    };
    let single = income(&j, true);
    assert!(mark(&mut j["tower_tiers"]["BananaFarm"]) > 0);
    let (cash, earned) = income(&j, true);
    assert!(single.1 > 0.0);
    assert_eq!((earned, cash - single.0), (single.1, single.1), "the tower's own count stays single");
    assert_eq!(income(&j, false), (single.0, single.1));
}

/// A mod's own tower that changes nothing plays exactly as the tower it was copied from: every shipped tower and hero,
/// four builds and the Paragon, abilities pressed. RRBTD6_COPY_ONLY: one tower.
#[test]
fn a_copied_tower_plays_as_its_source() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).expect("game.json");
    let mut j: Value = serde_json::from_str(&text).unwrap();
    let names = |k: &str| -> Vec<String> { j[k].as_array().unwrap().iter().filter_map(|s| s["id"].as_str().map(str::to_owned)).collect() };
    let mut ids = names("shop");
    ids.extend(names("heroes"));
    ids.sort();
    ids.dedup();
    if let Ok(one) = std::env::var("RRBTD6_COPY_ONLY") {
        ids.retain(|i| *i == one);
    }
    for id in &ids {
        let e: crate::modding::content::Edit = serde_json::from_value(json!({"op": "tower", "id": format!("mod_aa_{id}"), "base": id})).unwrap();
        e.apply(&mut j).unwrap();
    }
    let mut d: crate::data::GameData = serde_json::from_value(j).unwrap();
    d.mode = String::new();
    let mut base = Game::new(d);
    base.cash = 1e9;
    base.sandbox = true;
    let play = |name: &str, build: usize| -> Option<Vec<String>> {
        let mut g = base.clone();
        let def = g.tower_defs.iter().position(|d| d.0 == name).unwrap();
        let c = g.track.pos(150.0);
        let spot = (0..96).map(|k| (24.0 + 10.0 * (k / 24) as f32, k as f32 / 24.0 * std::f32::consts::TAU)).map(|(r, a)| [c[0] + r * a.cos(), c[1] + r * a.sin()]);
        if !spot.into_iter().any(|p| g.place(def, p)) {
            assert!(g.place_at(def, c, false), "{name}");
        }
        let paths: &[usize] = [&[][..], &[0, 0, 0, 0, 0, 1, 1], &[1, 1, 1, 1, 1, 2, 2], &[2, 2, 2, 2, 2, 0, 0], &[]][build];
        for &p in paths {
            g.upgrade(0, p);
        }
        if build == 4 {
            let p = g.tower_tiers[def].as_ref()?.paragon.clone()?;
            g.make_paragon(0, &p, 40, 0, 1e5);
        }
        let mut out = Vec::new();
        for f in 0..900 {
            if f % 300 == 0 {
                g.debug_spawn("Red", 20, 300.0);
                g.debug_spawn("Lead", 5, 300.0);
                g.debug_spawn("Moab", 2, 100.0);
            }
            if f % 200 == 60 {
                for a in g.ability_menu() {
                    g.player_ability(&a.name);
                }
            }
            g.step();
            if f % 20 == 0 {
                let hp: f64 = g.bloons.iter().map(|b| b.hp as f64).sum();
                out.push(format!("{f}: cash {} pops {} bloons {} hp {hp} shots {} towers {}", g.cash, g.popped, g.bloons.len(), g.projectiles.len(), g.towers.len()));
            }
        }
        Some(out)
    };
    let mut bad = Vec::new();
    for id in &ids {
        for build in 0..5 {
            let (a, b) = (play(id, build), play(&format!("mod_aa_{id}"), build));
            if a != play(id, build) {
                bad.push(format!("{id} build {build}: differs from itself"));
            }
            if a != b {
                let at = a.iter().flatten().zip(b.iter().flatten()).find(|(x, y)| x != y).map(|(x, y)| format!("{x} / {y}"));
                bad.push(format!("{id} build {build}: {at:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{} differ:\n{}", bad.len(), bad.join("\n"));
}

/// A mod's own Powers and bosses stand before the shipped files' (`rule_edits` in tools/assets/official_mods.py).
#[test]
fn own_powers_and_bosses() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).expect("game.json");
    let mut j: Value = serde_json::from_str(&text).unwrap();
    let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted"));
    let bosses: Value = serde_json::from_slice(&std::fs::read(root.join("game/bosses.json")).unwrap()).unwrap();
    let mut boss = bosses["Bloonarius1"].clone();
    boss["speed"] = json!(9.0);
    for (path, value) in [("/power_rules", json!({"Thrive": {"behaviors": [{"type": "MonkeyBoostModel", "rateScale": 0.5, "duration": 3}]}})), ("/boss_rules", json!({"Bloonarius1": boss}))] {
        for (id, v) in value.as_object().unwrap() {
            let e: crate::modding::content::Edit = serde_json::from_value(json!({"op": "set", "path": format!("{path}/{id}"), "value": v})).unwrap();
            e.validate().unwrap();
            e.apply(&mut j).unwrap();
        }
    }
    let mut d: crate::data::GameData = serde_json::from_value(j).unwrap();
    d.mode = String::new();
    let mut g = Game::new(d);
    // The shipped Thrive isn't used: this one speeds towers up.
    let def = g.tower_defs.iter().position(|d| d.0 == "DartMonkey").unwrap();
    assert!((-140..140).step_by(15).any(|x| g.place(def, [x as f32, 0.0])));
    assert!(g.use_power("Thrive", &json!([{"type": "ThriveModel", "cashScale": 1.25}]), [0.0, 0.0]));
    assert!(g.power_boost(0) != 1.0);
    g.set_boss_game(Some(crate::boss_event::boss_game(root, "Bloonarius", false, vec![40])));
    let tiers = &g.boss_game.as_ref().unwrap().tiers;
    assert_eq!(tiers["Bloonarius1"].speed, 9.0);
    assert!(tiers["Bloonarius2"].speed != 9.0);
}

/// The towers a mod.json changes, each once at the highest of the tiers it changes, those with most edits first; at most 8.
fn changed_towers(manifest: &str) -> Vec<(String, [usize; 3])> {
    let manifest: Value = serde_json::from_str(manifest).unwrap();
    let mut found: std::collections::BTreeMap<&str, (usize, [usize; 3])> = Default::default();
    for path in manifest["content"].as_array().into_iter().flatten().filter_map(|e| e["path"].as_str()) {
        let mut parts = path.split('/').skip(1);
        let (root, Some(id)) = (parts.next(), parts.next()) else { continue };
        if !matches!(root, Some("towers" | "tower_tiers")) {
            continue;
        }
        let entry = found.entry(id).or_default();
        entry.0 += 1;
        if let (Some("tiers"), Some(key)) = (parts.next(), parts.next()) {
            let digits: Vec<usize> = key.bytes().filter(u8::is_ascii_digit).map(|b| (b - b'0') as usize).collect();
            if let Ok(tiers) = <[usize; 3]>::try_from(digits) {
                entry.1 = entry.1.max(tiers);
            }
        }
    }
    let mut out: Vec<_> = found.into_iter().collect();
    out.sort_by_key(|x| std::cmp::Reverse(x.1.0));
    out.into_iter().take(8).map(|(id, (_, tiers))| (id.to_owned(), tiers)).collect()
}

/// Every imported mod under RRBTD6_REAL_MODS (`mod.json` folders), on the plain data and on the Monkey Knowledge data beside
/// it: the towers it changes, at tiers it changes (then upgraded towers of every kind), and abilities. No crash, and twice the
/// same game. Lists the mods that play as the same towers do without a mod.
/// RRBTD6_REAL_ONLY: one folder.
#[test]
#[ignore = "requires locally extracted game data and RRBTD6_REAL_MODS=<dir of imported mods>"]
fn imported_mods_play_rounds() {
    let Ok(dir) = std::env::var("RRBTD6_REAL_MODS") else { return };
    let data = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game"));
    let bases: Vec<(&str, String)> = [("plain", "game.json"), ("knowledge", "game_mk.json")].into_iter()
        .filter_map(|(n, f)| Some((n, std::fs::read_to_string(std::env::var(format!("RRBTD6_REAL_{}", n.to_uppercase())).map_or_else(|_| data.join(f), Into::into)).ok()?))).collect();
    let mut folders: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.join("mod.json").is_file()).collect();
    folders.sort();
    if let Ok(one) = std::env::var("RRBTD6_REAL_ONLY") {
        folders.retain(|p| p.ends_with(&one));
    }
    let (mut bad, mut own, mut same) = (Vec::new(), 0, Vec::new());
    // (One mod's match, or without a mod: what came out of it and its milliseconds a step.)
    let run = |base: &str, manifest: Option<&crate::modding::Manifest>, first: &[(String, [usize; 3])]| -> Result<(String, f64), String> {
        let compiled = crate::modding::content::compile(base, manifest.as_slice())?;
        let mut d: crate::data::GameData = serde_json::from_str(&compiled).map_err(|e| e.to_string())?;
        d.mode = String::new();
        let mut start = Game::new(d);
        start.cash = 1e9;
        start.lives = 1e9 as _;
        let of = |id: &str| start.tower_defs.iter().position(|d| d.0 == id);
        let mut defs: Vec<(usize, [usize; 3])> = first.iter().filter_map(|(id, tiers)| Some((of(id)?, *tiers))).collect();
        defs.extend(start.shop.iter().chain(start.heroes.iter().take(1)).filter_map(|s| of(&s.id)).enumerate().map(|(n, def)| {
            let mut tiers = [0; 3];
            (tiers[n % 3], tiers[(n + 1) % 3]) = (5, 2);
            (def, tiers)
        }));
        let mut at = 0;
        for (def, tiers) in defs {
            while at < 900 {
                let p = [-145.0 + 10.0 * (at % 30) as f32, -105.0 + 7.0 * (at / 30) as f32];
                at += 1;
                if start.place(def, p) {
                    let id = start.towers.last().unwrap().id;
                    for (path, &n) in tiers.iter().enumerate() {
                        for _ in 0..n {
                            // (By its id: a Paragon takes other towers off the map.)
                            let Some(t) = start.towers.iter().position(|t| t.id == id) else { break };
                            start.upgrade(t, path);
                        }
                    }
                    break;
                }
            }
        }
        let play = |mut g: Game| {
            let t0 = std::time::Instant::now();
            for f in 0..1500 {
                if f % 250 == 0 {
                    g.debug_spawn("Ceramic", 10, 300.0);
                    g.debug_spawn("Moab", 2, 100.0);
                }
                if f == 700 {
                    g.debug_spawn("Bad", 1, 100.0);
                }
                if f % 200 == 60 {
                    for a in g.ability_menu() {
                        g.player_ability(&a.name);
                    }
                }
                g.step();
            }
            let hp: f64 = g.bloons.iter().map(|b| b.hp as f64).sum();
            (format!("{} towers, cash {} pops {} hp {hp}", g.towers.len(), g.cash, g.popped), t0.elapsed().as_secs_f64() / 1.5)
        };
        let (a, ms) = play(start.clone());
        let (b, _) = play(start);
        if a == b { Ok((a, ms)) } else { Err(format!("not the same twice: {a} / {b}")) }
    };
    for folder in &folders {
        let id = folder.file_name().unwrap().to_string_lossy().into_owned();
        let manifest = match crate::modding::Manifest::parse(&std::fs::read(folder.join("mod.json")).unwrap()) {
            Ok(m) => m,
            Err(e) => { bad.push(format!("{id}: {e}")); continue; }
        };
        let first = changed_towers(&std::fs::read_to_string(folder.join("mod.json")).unwrap());
        for (kind, base) in &bases {
            let key = serde_json::from_str::<Value>(base).unwrap()["mk_key"].as_str().map(str::to_owned);
            own += usize::from(key.is_some() && manifest.knowledge.as_ref().is_some_and(|k| Some(&k.key) == key.as_ref()));
            let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(base, Some(&manifest), &first)));
            match ran {
                Ok(Ok((what, ms))) => {
                    println!("{id} {kind}: {what}, {ms:.1} ms a step");
                    if run(base, None, &first).is_ok_and(|x| x.0 == what) {
                        same.push(format!("{id} {kind}"));
                    }
                }
                Ok(Err(e)) => bad.push(format!("{id} {kind}: {e}")),
                Err(p) => bad.push(format!("{id} {kind}: crashed: {}", p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())),
            }
        }
    }
    println!("{} mods, {own} with their own Knowledge edits; played as without a mod: {}", folders.len(), same.join(", "));
    assert!(!folders.is_empty() && bad.is_empty(), "{} fail:\n{}", bad.len(), bad.join("\n"));
}

/// P-TIERFOOT: a tier with its own footprint (a temple's 37 x 40) keeps others off that, not off the plain tower's circle.
#[test]
fn a_tier_has_its_own_footprint() {
    let free = |own: bool, off: [f32; 2]| {
        let g = game("SuperMonkey", 1, |t| {
            if own {
                t["place_radius"] = json!(20.0);
                t["foot"] = json!({"rect": [37.0, 40.0]});
            }
        });
        let at = g.towers[0].pos;
        !g.on_tower(&g.towers[0], [at[0] + off[0], at[1] + off[1]], 6.0)
    };
    // (A Super Monkey's 11 and the other's 6; then 18.5 + 6 sideways, 20 + 6 up.)
    assert!(free(false, [18.0, 0.0]) && !free(false, [16.0, 0.0]));
    assert!(!free(true, [24.0, 0.0]) && free(true, [25.0, 0.0]));
    assert!(!free(true, [0.0, 25.5]) && free(true, [0.0, 26.5]));
    assert!(!free(true, [22.0, 23.0]) && free(true, [23.5, 24.5]));
}

/// P-DAMAGEPERUSE: a shot of the n-th use does 1 + percent x the uses before it, up to the most that count (Piercing Wind, with 2 for its 150).
#[test]
fn a_weapon_grows_with_its_ability() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).expect("game.json");
    let j: Value = serde_json::from_str(&text).unwrap();
    let mut wind = j["power_towers"]["SuperMonkeyBeacon"]["tiers"]["tiers"]["003"]["abilities"][0].clone();
    if wind.is_null() {
        eprintln!("game.json without the Super Monkey Beacon's upgrades: skipped");
        return;
    }
    wind["name"] = json!(NAME);
    for w in wind["activate"][0]["attacks"][0]["weapons"].as_array_mut().unwrap() {
        if w["name"] == "Weapon" {
            w["damage_per_use"] = json!([0.25, 2]);
        }
    }
    let mut g = game("DartMonkey", 1, |t| {
        t["abilities"] = json!([wind]);
        t["attacks"] = json!([]);
    });
    g.step();
    let mut hits = Vec::new();
    for _ in 0..4 {
        g.bloons.clear();
        g.debug_spawn("Bad", 1, 100.0);
        g.step();
        let hp = g.bloons[0].hp;
        g.clear_cooldown(0, NAME);
        assert!(g.player_ability(NAME));
        for _ in 0..12 {
            g.step();
        }
        hits.push(hp - g.bloons[0].hp);
    }
    assert_eq!(hits, [3000, 3750, 4500, 4500]);
    assert_eq!(crate::saved_games::snapshot(&g, "MonkeyMeadow", "Medium", None, "").towers[0].damage_uses, 4);
}

/// P-POPANDAWE: the 0-5-0 gives the other Mortars from 0-4-0 on + 1 to a BAD, once, itself none.
#[test]
fn pop_and_awe_helps_the_other_mortars() {
    let mut g = game("MortarMonkey", 4, |_| ());
    let def = g.towers[0].def;
    let of = |g: &Game, t: usize| g.buffs[t].tag_mods.iter().filter(|m| m.tag == "Bad").map(|m| m.add).collect::<Vec<_>>();
    for (t, tiers) in [[0, 5, 0], [0, 4, 0], [0, 3, 0], [0, 4, 2]].into_iter().enumerate() {
        g.towers[t].tiers = tiers;
    }
    if g.tower_tiers[def].as_ref().unwrap().by_tiers([0, 5, 0]).unwrap().supports.iter().all(|s| s.id != "PopAndAweSupport") {
        eprintln!("game.json from before step 215: skipped");
        return;
    }
    g.step();
    g.step();
    assert_eq!([of(&g, 0), of(&g, 1), of(&g, 2), of(&g, 3)], [vec![], vec![1.0], vec![], vec![1.0]]);
}
