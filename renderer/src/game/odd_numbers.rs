//! Mods may set any number of a tower. Every kind of number the game's towers have, one at a time, set to something absurd:
//! the mod is refused, or the tower is put down, attacks a mixed crowd and uses its abilities without a panic or a freeze.
//! (`mod_hostile_tests` does it to a small stand-in tower on every run; this is the real data, by hand.)
//!
//! `cargo test --profile game -p btd6-game odd_numbers -- --ignored --nocapture` with ODD_ROOT (the game data folder),
//! ODD_PART / ODD_PARTS (this process's share), ODD_FROM (the case to go on from), ODD_ONLY (text the case must have) and
//! ODD_OUT (a file for the faults). A frozen case is named and ends the program (it can't be stopped): go on with ODD_FROM.
use super::*;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};

/// Each kind of number below `v` (its path without list places), with one place it is at.
fn numbers(v: &Value, at: &str, kind: &str, out: &mut BTreeMap<String, String>) {
    match v {
        Value::Array(a) => a.iter().enumerate().for_each(|(i, v)| numbers(v, &format!("{at}/{i}"), kind, out)),
        Value::Object(o) => o.iter().for_each(|(k, v)| numbers(v, &format!("{at}/{k}"), &format!("{kind}/{k}"), out)),
        Value::Number(_) => {
            out.entry(kind.to_owned()).or_insert_with(|| at.to_owned());
        }
        _ => {}
    }
}

fn play(d: crate::data::GameData, tower: &str, tiers: [u8; 3], paragon: bool) {
    let mut g = Game::new(d);
    g.cash = 1e9;
    g.lives = 1e9;
    let def = g.tower_defs.iter().position(|(n, _)| n == tower).unwrap();
    let c = g.track.pos(g.track.length() * 0.4);
    if !g.place_at(def, [c[0], c[1] + 20.0], false) {
        return;
    }
    let t = g.towers.len() - 1;
    g.towers[t].tiers = tiers;
    if paragon {
        let base = g.tower_tiers[def].as_ref().unwrap().paragon.as_ref().unwrap().tier.clone();
        g.towers[t].paragon = Some((20, std::sync::Arc::new(g.paragon_tier(&base, 20))));
    }
    g.start_round();
    for s in 0..900 {
        if s % 300 == 0 {
            for (b, n) in [("Red", 20), ("Lead", 5), ("Ceramic", 5), ("Moab", 2), ("Ddt", 1)] {
                g.debug_spawn(b, n, 200.0);
            }
        }
        if s % 200 == 100 {
            let names: Vec<String> = g.towers.iter().enumerate().filter_map(|(t, _)| g.tier(t)).flat_map(|t| t.abilities.iter().map(|a| a.name.clone())).collect();
            for n in names {
                if g.ability_targets_point(&n) { g.activate_ability_at(&n, c); } else { g.activate_ability(&n); }
            }
        }
        g.step();
    }
}

#[test]
#[ignore = "by hand: an hour; needs extracted game data"]
fn odd_numbers_of_every_tower() {
    static CASE: AtomicU64 = AtomicU64::new(0);
    static NOW: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    static PANIC: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    fn num(name: &str, or: u64) -> u64 { std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or) }
    fn line(text: &str) {
        println!("{text}");
        if let Some(mut f) = std::env::var_os("ODD_OUT").and_then(|p| std::fs::OpenOptions::new().create(true).append(true).open(p).ok()) {
            let _ = writeln!(f, "{text}");
        }
    }
    let root = std::env::var("ODD_ROOT").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").into());
    let mut game: Value = serde_json::from_str(&std::fs::read_to_string(format!("{root}/game/game.json")).expect("game.json")).unwrap();
    let all = game["tower_tiers"].take();
    let mut kinds = BTreeMap::new();
    for (tower, t) in all.as_object().unwrap() {
        for (state, v) in t["tiers"].as_object().unwrap() {
            numbers(v, &format!("{tower}/tiers/{state}"), "", &mut kinds);
        }
        numbers(&t["paragon"]["tier"], &format!("{tower}/paragon/tier"), "", &mut kinds);
    }
    std::panic::set_hook(Box::new(|i| {
        let what = i.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| i.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
        *PANIC.lock().unwrap() = format!("{} {}", i.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default(), what.chars().take(120).collect::<String>());
    }));
    std::thread::spawn(|| {
        let mut last = (0, std::time::Instant::now());
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let c = CASE.load(Ordering::Relaxed);
            if c != last.0 {
                last = (c, std::time::Instant::now());
            } else if c > 0 && last.1.elapsed().as_secs() > 60 {
                line(&format!("FROZEN {}", NOW.lock().unwrap()));
                std::process::exit(4);
            }
        }
    });
    let (part, parts, from) = (num("ODD_PART", 0), num("ODD_PARTS", 1).max(1), num("ODD_FROM", 0));
    let only = std::env::var("ODD_ONLY").unwrap_or_default();
    let (mut n, mut played, mut refused, mut faults) = (0u64, 0, 0, 0);
    for (kind, at) in &kinds {
        for value in [json!(0), json!(-1), json!(1e-30), json!(4_000_000_000u32), json!(1e30)] {
            n += 1;
            let what = format!("case {n} {at} = {value}");
            if n % parts != part || n < from || !what.contains(&only) { continue; }
            *NOW.lock().unwrap() = what.clone();
            CASE.store(n, Ordering::Relaxed);
            let tower = at.split('/').next().unwrap();
            let mut tiers = all[tower].clone();
            *tiers.pointer_mut(&at[tower.len()..]).unwrap() = value;
            let mut own = serde_json::Map::new();
            own.insert(tower.to_owned(), tiers);
            game["tower_tiers"] = Value::Object(own);
            // (As a mod's edit is checked: mod_content::compile_all.)
            let ok = !crate::modding::content::endless(&game["tower_tiers"]) && !crate::modding::content::too_many(&game["tower_tiers"]);
            let data = ok.then(|| crate::data::GameData::deserialize(&game).ok()).flatten().filter(|d| crate::modding::content::validate_data(d).is_ok());
            let Some(data) = data else { refused += 1; continue };
            let paragon = at[tower.len()..].starts_with("/paragon");
            let state: Vec<u8> = at.split('/').nth(2).unwrap().bytes().map(|b| b.wrapping_sub(b'0')).collect();
            let state = if paragon { [5, 0, 0] } else if state.len() == 4 { [state[0] * 10 + state[1], 0, 0] } else { [state[0], state[1], state[2]] };
            played += 1;
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| play(data, tower, state, paragon))).is_err() {
                faults += 1;
                line(&format!("PANIC {} | {what} ({kind})", PANIC.lock().unwrap()));
            }
        }
    }
    let _ = std::panic::take_hook();
    line(&format!("TOTAL kinds {} played {played} refused {refused} panics {faults}", kinds.len()));
}

/// Each place of a save, lists' entries apart by number only up to the third (`kind`: without them).
fn places(v: &Value, at: &str, kind: &str, out: &mut BTreeMap<String, String>) {
    out.entry(kind.to_owned()).or_insert_with(|| at.to_owned());
    match v {
        Value::Array(a) => a.iter().enumerate().for_each(|(i, v)| places(v, &format!("{at}/{i}"), &format!("{kind}/#"), out)),
        Value::Object(o) => o.iter().for_each(|(k, v)| {
            let k = k.replace('~', "~0").replace('/', "~1");
            places(v, &format!("{at}/{k}"), &format!("{kind}/{k}"), out)
        }),
        _ => {}
    }
}

/// A damaged, edited or older saved game: every kind of value in a full save, one at a time, made something else. The save is
/// refused, or the match goes on without a panic or a freeze. ODD_ROOT, ODD_PART, ODD_PARTS, ODD_FROM, ODD_ONLY as above.
#[test]
#[ignore = "by hand: an hour; needs extracted game data"]
fn odd_saves() {
    static CASE: AtomicU64 = AtomicU64::new(0);
    static NOW: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    static PANIC: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    let num = |name: &str, or: u64| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let root = std::env::var("ODD_ROOT").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").into());
    let json = std::fs::read_to_string(format!("{root}/game/game.json")).expect("game.json");
    // A few matches, so that every kind of tower, hero and Paragon is in one: what each holds only it saves.
    let mut r = crate::coop_play::Rng(0x9E37_79B9_7F4A_7C15);
    let heroes: Vec<String> = serde_json::from_str::<Value>(&json).unwrap()["heroes"].as_array().unwrap().iter().filter_map(|h| h["id"].as_str().map(str::to_owned)).collect();
    let mut cases: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut games = Vec::new();
    for hero in &heroes {
        let mut data = crate::game_data_with(std::path::Path::new(&root), &json, Some(hero), "Tutorial", false, false);
        data.mode = "Hard".into();
        let start = Game::new(data);
        let mut g = start.clone();
        (g.cash, g.lives) = (1e9, 1e6);
        g.round = 40;
        let hero_def = g.tower_defs.iter().position(|(n, _)| n == hero);
        let kinds: Vec<usize> = (0..g.tower_defs.len()).filter(|&d| g.hero_def(d).is_none() && g.tower_tiers[d].is_some()).collect();
        for n in 0..14 {
            let def = match hero_def { Some(d) if n == 0 => d, _ => kinds[r.below(kinds.len())] };
            for _ in 0..200 {
                let c = g.track.pos(r.unit() * g.track.length());
                let (a, d) = (r.unit() * std::f32::consts::TAU, 15.0 + r.unit() * 70.0);
                if !g.place(def, [c[0] + d * libm::cosf(a), c[1] + d * libm::sinf(a)]) { continue; }
                let (t, path) = (g.towers.len() - 1, r.below(3));
                if Some(def) == hero_def { g.add_hero_xp(t, 1e7); break; }
                let id = g.towers[t].id;
                for (p, k) in [(path, 5), ((path + 1) % 3, 2)] {
                    for _ in 0..k {
                        if let Some(t) = g.towers.iter().position(|t| t.id == id) { g.upgrade(t, p); }
                    }
                }
                let base = g.tower_tiers[def].as_ref().and_then(|x| x.paragon.as_ref()).map(|p| p.tier.clone());
                if let (Some(base), Some(t), true) = (base, g.towers.iter().position(|t| t.id == id), n % 4 == 3) {
                    g.towers[t].paragon = Some((20, std::sync::Arc::new(g.paragon_tier(&base, 20))));
                }
                break;
            }
        }
        for _ in 0..2 {
            g.start_round();
            for s in 0..6000 {
                if s % 300 == 50 {
                    let names: Vec<String> = (0..g.towers.len()).filter_map(|t| g.tier(t)).flat_map(|t| t.abilities.iter().map(|a| a.name.clone())).collect();
                    let c = g.track.pos(r.unit() * g.track.length());
                    for n in names { if g.ability_targets_point(&n) { g.activate_ability_at(&n, c); } else { g.activate_ability(&n); } }
                }
                g.step();
                if !g.round_active { break; }
            }
        }
        let save = serde_json::to_value(crate::saved_games::snapshot(&g, "Tutorial", "Hard", Some(hero), "odd")).unwrap();
        let mut at = BTreeMap::new();
        places(&save, "", "", &mut at);
        for (kind, at) in at { cases.entry(kind).or_insert((games.len(), at)); }
        games.push((start, save));
    }
    std::panic::set_hook(Box::new(|i| {
        let what = i.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| i.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
        *PANIC.lock().unwrap() = format!("{} {}", i.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default(), what.chars().take(120).collect::<String>());
    }));
    std::thread::spawn(|| {
        let mut last = (0, std::time::Instant::now());
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let c = CASE.load(Ordering::Relaxed);
            if c != last.0 { last = (c, std::time::Instant::now()); }
            else if c > 0 && last.1.elapsed().as_secs() > 60 { println!("FROZEN {}", NOW.lock().unwrap()); std::process::exit(4); }
        }
    });
    let (part, parts, from, only) = (num("ODD_PART", 0), num("ODD_PARTS", 1).max(1), num("ODD_FROM", 0), std::env::var("ODD_ONLY").unwrap_or_default());
    let odd = |v: &Value| match v {
        Value::Number(_) => vec![json!(0), json!(-1), json!(7), json!(255), json!(4_000_000_000u32), json!(1e30), Value::Null],
        Value::String(_) => vec![json!(""), json!("Nothing"), Value::Null],
        Value::Bool(b) => vec![json!(!b), Value::Null],
        Value::Array(a) => vec![json!([]), Value::Array(a.iter().skip(1).cloned().collect()), Value::Array(a.iter().chain(a.last()).cloned().collect()), Value::Null],
        Value::Object(_) => vec![json!({}), Value::Null],
        Value::Null => vec![json!(3), json!("x")],
    };
    let (mut n, mut played, mut refused, mut faults) = (0u64, 0, 0, 0);
    for (kind, (game, at)) in &cases {
        let (start, save) = &games[*game];
        for value in odd(save.pointer(at).unwrap()) {
            n += 1;
            let what = format!("case {n} {at} = {}", value.to_string().chars().take(60).collect::<String>());
            if n % parts != part || n < from || !what.contains(&only) { continue; }
            *NOW.lock().unwrap() = what.clone();
            CASE.store(n, Ordering::Relaxed);
            let mut v = save.clone();
            *v.pointer_mut(at).unwrap() = value;
            let Ok(s) = crate::saved_games::parse(&serde_json::to_vec(&v).unwrap()) else { refused += 1; continue };
            let mut ok = false;
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut g = start.clone();
                if crate::saved_games::restore(&mut g, &s).is_err() { return; }
                ok = true;
                g.start_round();
                for step in 0..240 {
                    if step == 100 {
                        let names: Vec<String> = (0..g.towers.len()).filter_map(|t| g.tier(t)).flat_map(|t| t.abilities.iter().map(|a| a.name.clone())).collect();
                        names.iter().for_each(|n| { g.activate_ability(n); });
                    }
                    if step == 200 { while let Some(t) = g.towers.iter().rposition(|t| t.sub.is_none()) { let n = g.towers.len(); g.sell(t); if g.towers.len() == n { break; } } }
                    g.step();
                }
                let _ = crate::saved_games::snapshot(&g, "Tutorial", "Hard", None, "odd");
            })).is_err() {
                faults += 1;
                println!("PANIC {} | {what} ({kind})", PANIC.lock().unwrap());
            }
            if ok { played += 1; } else { refused += 1; }
        }
    }
    let _ = std::panic::take_hook();
    println!("TOTAL kinds {} played {played} refused {refused} panics {faults}", cases.len());
}
