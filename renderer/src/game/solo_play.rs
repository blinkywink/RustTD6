//! An unattended single player (tests only, by hand): random maps, modes, heroes, towers, upgrades, abilities, sales,
//! Powers, Insta Monkeys, map taps, saves loaded back, restarts, defeats and freeplay, headless. It looks for panics,
//! steps that take seconds, rounds that never end, numbers that aren't finite, saves that don't read back as they were
//! written, and state that stays once the map is empty. A match is its seed alone: the same seed plays the same match.
//!
//! `cargo test --release -p btd6-game solo_play::hunt -- --ignored --exact --nocapture` (or a test program of the mini PC) with
//!   SOLO_SEEDS=1..200  SOLO_STEPS=30000 (a match's steps)  SOLO_JOBS=1  RRBTD6_REC_DATA=<data folder>
//!   SOLO_MAP / SOLO_MODE / SOLO_HERO: instead of the seed's    SOLO_LOG=1: every action    SOLO_UNTIL=<step>: stop there
//! Prints one `FIND` line per find (seed, step, what) and one `solo` line per match.
use super::{DetMath, Game, TargetMode};
use crate::coop_play::Rng;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}
fn num(name: &str, default: u64) -> u64 {
    env(name).and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// What every match of a run shares.
struct Shared {
    root: PathBuf,
    json: [String; 2],
    maps: Vec<String>,
    modes: Vec<String>,
    heroes: Vec<String>,
    powers: Vec<(String, Value)>,
}

fn shared() -> Shared {
    let root = PathBuf::from(super::long_game::root());
    let read = |f: &str| std::fs::read_to_string(root.join("game").join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
    let json = [read("game.json"), read("game_mk_all.json")];
    let data: Value = serde_json::from_str(&json[0]).unwrap();
    let mut maps: Vec<String> = std::fs::read_dir(root.join("maps")).unwrap().flatten()
        .filter(|e| e.path().join("map.json").is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    maps.sort();
    let mut modes: Vec<String> = data["modes"].as_object().unwrap().keys().cloned().collect();
    modes.sort();
    let mut heroes: Vec<String> = data["heroes"].as_array().unwrap().iter().filter_map(|h| h["id"].as_str().map(str::to_owned)).collect();
    heroes.sort();
    let powers: BTreeMap<String, Value> = serde_json::from_str(&read("powers.json")).unwrap();
    Shared { root, json, maps, modes, heroes, powers: powers.into_iter().map(|(id, v)| (id, v["behaviors"].clone())).collect() }
}

/// What the screen takes from the game each frame (main.rs); nothing draws here.
pub(super) fn drain(g: &mut Game) {
    g.pops.clear(); g.bursts.clear(); g.tracers.clear(); g.beams.clear(); g.bolts.clear(); g.cash_pops.clear(); g.hit_texts.clear();
    g.text_fx.clear(); g.sfx.clear(); g.removed.clear(); g.sacrifices.clear(); g.vine_fx.clear(); g.line_ends_shown.clear();
    g.upgrade_fx.clear(); g.spell_fx.clear(); g.shot_fx.clear(); g.place_fx.clear(); g.muzzle_fx.clear(); g.line_tips.clear();
    g.line_shows.clear(); g.eject_shots.clear(); g.hit_fx.clear(); g.hit_lives.clear(); g.ability_fx.clear();
}

struct Play<'a> {
    s: &'a Shared,
    seed: u64,
    r: Rng,
    step: u64,
    at: Arc<AtomicU64>,
    log: bool,
    finds: BTreeSet<String>,
    pets: Vec<(u64, u64, String)>,
}

impl Play<'_> {
    /// One line per kind of find and match.
    fn find(&mut self, kind: &str, text: String) {
        if self.finds.insert(kind.to_owned()) {
            println!("FIND seed {} step {} {kind}: {text}", self.seed, self.step);
        }
    }

    fn near_track(&mut self, g: &Game, def: usize) -> Option<[f32; 2]> {
        let len = g.track.length();
        for _ in 0..12 {
            let c = g.track.pos(self.r.unit() * len);
            let (a, d) = (self.r.unit() * std::f32::consts::TAU, 12.0 + self.r.unit() * 60.0);
            let p = [c[0] + d * a.dcos(), c[1] + d * a.dsin()];
            if g.can_place_now(def, p, 0.0, 0, false) {
                return Some(p);
            }
        }
        None
    }
    fn spot(&mut self, g: &Game) -> [f32; 2] {
        let c = g.track.pos(self.r.unit() * g.track.length());
        let d = if self.r.below(2) == 0 { 0.0 } else { 15.0 + self.r.unit() * 60.0 };
        let a = self.r.unit() * std::f32::consts::TAU;
        [c[0] + d * a.dcos(), c[1] + d * a.dsin()]
    }

    /// A press of the player's, as the screen's own handlers do it.
    fn act(&mut self, g: &mut Game, hero: &str) -> String {
        let own: Vec<usize> = (0..g.towers.len()).filter(|&t| g.towers[t].sub.is_none()).collect();
        let roll = self.r.below(100);
        if roll < 30 || own.is_empty() {
            let kind = if self.r.below(8) == 0 { hero.to_owned() } else { g.shop[self.r.below(g.shop.len())].id.clone() };
            let Some(def) = g.tower_defs.iter().position(|(id, _)| *id == kind) else { return format!("no {kind}") };
            if g.hero_def(def).is_some() && kind != hero {
                return "not my hero".into();
            }
            let Some(p) = self.near_track(g, def) else { return format!("no room for {kind}") };
            return format!("place {kind} {p:?} {}", g.place(def, p));
        }
        let t = own[self.r.below(own.len())];
        let name = format!("{} {:?}", g.tower_defs[g.towers[t].def].0, g.towers[t].tiers);
        match roll {
            30..=54 => {
                let path = self.r.below(3);
                if g.next_is_paragon(t, path) || g.paragon_ready(t) {
                    return format!("paragon {name} {}", g.buy_paragon(t, 0.0));
                }
                format!("upgrade {name} {path} {}", g.upgrade(t, path))
            }
            55..=57 => format!("sell {name} {}", g.sell_ui(t)),
            58..=62 => {
                let modes = g.target_modes(t);
                if modes.is_empty() {
                    return "no target modes".into();
                }
                let m = modes[self.r.below(modes.len())];
                g.set_target(t, m);
                format!("target {name} {m:?}")
            }
            63..=66 => {
                let p = self.spot(g);
                if g.is_necro(t) {
                    g.necro_select(t, p);
                } else if g.towers[t].target == TargetMode::Patrol && g.patrol_model(t).is_some() {
                    g.patrol_click(t, p);
                } else if g.uses_point(t) {
                    g.set_point(t, p);
                }
                format!("point {name} {p:?}")
            }
            67..=82 => {
                // Any tower's ability that is there (one still cooling down is refused).
                let all: Vec<(usize, usize)> = own.iter().flat_map(|&t| g.tier(t).map_or(0..0, |x| 0..x.abilities.len()).map(move |k| (t, k))).collect();
                if g.is_corvus(t) {
                    let spell = self.r.below(16) as u8;
                    return format!("spell {spell} {}", g.corvus_cast(t, spell));
                }
                if all.is_empty() {
                    return "no abilities".into();
                }
                let (t, k) = all[self.r.below(all.len())];
                let ability = g.tier(t).unwrap().abilities[k].name.clone();
                let p = self.spot(g);
                let ok = if let Some(len) = g.ability_line_min(&ability) {
                    let a = self.r.unit() * std::f32::consts::TAU;
                    g.ability_line_tower(t, &ability, p, [p[0] + (len + 20.0) * a.dcos(), p[1] + (len + 20.0) * a.dsin()])
                } else {
                    let to: Vec<usize> = if g.ability_targets_tower(&ability) { (0..g.towers.len()).filter(|&o| o != t && g.ability_target_valid(&ability, o)).collect() } else { Vec::new() };
                    let other = (!to.is_empty()).then(|| to[self.r.below(to.len())]);
                    let at = g.ability_targets_point(&ability).then_some(p);
                    g.coop_ability(t, k, false, at, other)
                };
                format!("ability {} {ability} {ok}", g.tower_defs[g.towers.get(t).map_or(0, |x| x.def)].0)
            }
            83..=86 => {
                let (id, b) = &self.s.powers[self.r.below(self.s.powers.len())];
                let p = self.spot(g);
                format!("power {id} {p:?} {}", g.power_usable(id, b) && g.queue_power(id, b, p))
            }
            87..=88 => {
                let shop = &g.shop[self.r.below(g.shop.len())];
                let kind = shop.id.clone();
                let def = g.tower_defs.iter().position(|(id, _)| *id == kind);
                let Some(def) = def.filter(|&d| g.hero_def(d).is_none()) else { return "no Insta".into() };
                let mut tiers = [0u8; 3];
                let main = self.r.below(3);
                tiers[main] = self.r.below(6) as u8;
                tiers[(main + 1 + self.r.below(2)) % 3] = self.r.below(3) as u8;
                let Some(p) = self.near_track(g, def) else { return format!("no room for {kind}") };
                format!("insta {kind} {tiers:?} {p:?} {}", g.place_insta(def, tiers, p))
            }
            89..=90 => {
                let n = g.geraldo_items().len();
                if n == 0 {
                    return "no items".into();
                }
                let (i, p) = (self.r.below(n), self.spot(g));
                format!("item {i} {p:?} {}", g.use_item(i, p))
            }
            91 => format!("obstacle {}", g.sell_removeable(self.r.below(12))),
            92 => format!("map tap {}", g.map_click_index(self.r.below(30))),
            93 => {
                let n = g.gizmo_count();
                if n > 0 {
                    g.queued_gizmos.push((self.r.below(n), None));
                }
                "gizmo".into()
            }
            94 => {
                g.collect_bank(t);
                let p = self.spot(g);
                g.collect_cash(p);
                "collect".into()
            }
            95 => format!("stance {name} {}", g.toggle_stance(t)),
            96 => {
                g.reverse_air(t);
                g.default_point(t);
                g.towers[t].camo_prio ^= true;
                format!("panel {name}")
            }
            97 => {
                let slot = self.r.below(3);
                let to = g.merge_targets(t, slot);
                if to.is_empty() {
                    let p = self.spot(g);
                    return format!("pet {name} {}", g.move_pet(t, slot, p));
                }
                format!("merge {name} {}", g.merge_beast(t, slot, to[self.r.below(to.len())]))
            }
            _ => {
                if !g.round_active {
                    g.start_round();
                }
                "round".into()
            }
        }
    }

    fn step(&mut self, g: &mut Game) {
        let t = std::time::Instant::now();
        let subs = |g: &Game| -> Vec<(u64, u64, String)> {
            g.towers.iter().filter_map(|o| o.sub.as_ref().filter(|s| s.pet).map(|s| (o.id, s.parent, s.spec.name.clone()))).collect()
        };
        // (Between steps and in one: who took a pet or drone away.)
        if self.log {
            let now = subs(g);
            for x in self.pets.iter().filter(|x| !now.contains(x)) {
                println!("{:6} pet gone before the step: {x:?}", self.step);
            }
            self.pets = now;
        }
        g.step();
        if self.log {
            let now = subs(g);
            for x in self.pets.iter().filter(|x| !now.contains(x)) {
                println!("{:6} pet gone in the step (round {}): {x:?}", self.step, g.round);
            }
            self.pets = now;
        }
        let s = t.elapsed().as_secs_f64();
        if s > 2.0 {
            self.find("slow step", format!("{s:.1} s, bloons {} shots {} towers {}", g.bloons.len(), g.projectiles.len(), g.towers.len()));
        }
        drain(g);
        self.step += 1;
        self.at.store(self.step, Ordering::Relaxed);
    }

    fn check(&mut self, g: &Game) {
        if !g.cash.is_finite() || !g.lives.is_finite() || !g.shield.is_finite() {
            self.find("not finite", format!("cash {} lives {} shield {}", g.cash, g.lives, g.shield));
        }
        if g.cash < 0.0 {
            self.find("cash below 0", format!("{}", g.cash));
        }
        if let Some(b) = g.bloons.iter().find(|b| !b.dist.is_finite() || !b.pos.iter().all(|x| x.is_finite())) {
            self.find("bloon not finite", format!("kind {} dist {} pos {:?}", b.kind, b.dist, b.pos));
        }
        if let Some(p) = g.projectiles.iter().find(|p| !p.pos.iter().chain(&p.vel).all(|x| x.is_finite())) {
            self.find("shot not finite", format!("pos {:?} vel {:?}", p.pos, p.vel));
        }
        if let Some(t) = g.towers.iter().find(|t| !t.pos.iter().all(|x| x.is_finite())) {
            self.find("tower not finite", format!("{} {:?}", g.tower_defs[t.def].0, t.pos));
        }
        // (A screen of bloons is a few thousand; a list past these is running away.)
        if g.bloons.len() > 20_000 || g.projectiles.len() > 50_000 || g.towers.len() > 2_000 {
            self.find("running away", format!("bloons {} shots {} towers {}", g.bloons.len(), g.projectiles.len(), g.towers.len()));
        }
    }

    /// The match written, read back and loaded into a new one, as Home and Continue do: the loaded match must save the same.
    fn save_and_load(&mut self, g: &mut Game, start: &Game, map: &str, mode: &str, hero: &str) {
        use crate::saved_games as sg;
        let save = sg::snapshot(g, map, mode, Some(hero), "solo");
        let bytes = match serde_json::to_vec(&save) {
            Ok(b) => b,
            Err(e) => return self.find("save not written", e.to_string()),
        };
        let read = match sg::parse(&bytes) {
            Ok(s) => s,
            Err(e) => return self.find("save not read", format!("{e:?}")),
        };
        let mut loaded = start.clone();
        if let Err(e) = sg::restore(&mut loaded, &read) {
            return self.find("save not loaded", e);
        }
        loaded.loaded_save = true;
        // (Written and read as well: a value made straight from an f32 prints as another number.)
        let again: Value = serde_json::from_slice(&serde_json::to_vec(&sg::snapshot(&loaded, map, mode, Some(hero), "solo")).unwrap()).unwrap();
        let first: Value = serde_json::from_slice(&bytes).unwrap();
        let mut diffs = Vec::new();
        differences(&first, &again, String::new(), &mut diffs);
        for (path, a, b) in diffs {
            // (Numbers off the paths: one line per field, whatever tower it is.)
            let field: String = path.split('/').filter(|p| p.parse::<u64>().is_err()).collect::<Vec<_>>().join("/");
            // (A train on its way isn't after Continue: `gizmos_restore`, as in BTD6.)
            if matches!(field.as_str(), "/map_state/gizmos/sending" | "/map_state/gizmos/waiting") {
                continue;
            }
            self.find(&format!("save differs {field}"), format!("{path}: {a} -> {b}"));
        }
        *g = loaded;
    }

    /// The map emptied and left alone: what stays that a new match doesn't have.
    fn leftovers(&mut self, g: &mut Game, start: &Game) {
        g.sandbox = true;
        g.clear_bloons();
        g.round_active = false;
        g.clear_towers();
        for _ in 0..60 * 60 {
            self.step(g);
        }
        if g.projectiles.len() > start.projectiles.len() {
            let mut kinds = std::collections::BTreeMap::new();
            for p in g.projectiles.iter().filter(|p| !["CamoTrap", "GlueTrap", "MoabMine", "RoadSpikes", "PreGamePrep"].contains(&p.spec.pid.as_str())) {
                *kinds.entry((p.spec.pid.as_str(), p.frames_left as i64 / 60)).or_insert(0) += 1;
            }
            if !kinds.is_empty() {
                self.find("shots stay", format!("{} with no tower or bloon for a minute (name, seconds left): {kinds:?}", g.projectiles.len()));
            }
        }
        let (now, new) = (super::long_game::sizes(g), super::long_game::sizes(start));
        for (field, n) in now {
            let was = new.get(field).copied().unwrap_or(0);
            // (Buffers that keep their room, and the map's own track after a flip.)
            let room = ["grid", "ggrid", "shared_grid", "shared_lists", "tracks", "track_qz", "track_rot", "projectiles", "proj_obj_emit"].contains(&field);
            if n > was + if room { 4 << 20 } else { 4096 } {
                self.find(&format!("stays {field}"), format!("{n} bytes, a new match {was}"));
            }
        }
    }

    fn play(&mut self, steps: u64) {
        let s = self.s;
        let pick = |r: &mut Rng, name: &str, list: &[String]| { let i = r.below(list.len()); env(name).unwrap_or_else(|| list[i].clone()) };
        // Maps and modes in turn, so that a run of 91 x 17 seeds has each pair once.
        let map = env("SOLO_MAP").unwrap_or_else(|| s.maps[self.seed as usize % s.maps.len()].clone());
        let mode = env("SOLO_MODE").unwrap_or_else(|| s.modes[(self.seed as usize / s.maps.len() + self.seed as usize) % s.modes.len()].clone());
        let hero = pick(&mut self.r, "SOLO_HERO", &s.heroes);
        let knowledge = self.r.below(2);
        let mut data = crate::game_data_with(&s.root, &s.json[knowledge], Some(&hero), &map, false, false);
        if let Some(e) = &data.map_error {
            return self.find("map not loaded", format!("{map}: {e}"));
        }
        data.mode = mode.clone();
        let mut g = Game::new(data);
        g.freeplay_seed = (self.r.next() >> 34) as i32;
        // Rich or as the mode starts; from round 1 or somewhere later.
        let cash = [0.0, 0.0, 20_000.0, 300_000.0, 5_000_000.0][self.r.below(5)];
        let round = [0, 0, 0, 20, 45, 75, 95, 130][self.r.below(8)];
        g.cash += cash;
        g.round = g.round.max(round);
        let start = g.clone();
        println!("solo seed {}: {map}, {mode}, {hero}, knowledge {knowledge}, cash + {cash}, round {}", self.seed, g.round + 1);
        let every = 5 + self.r.below(60) as u64;
        let (mut since, mut last_round, mut ended, mut loads, mut most) = (0u64, usize::MAX, 0u32, 0u32, (0usize, 0usize, 0usize));
        while self.step < steps {
            if self.step.is_multiple_of(every) {
                let done = self.act(&mut g, &hero);
                if self.log {
                    println!("  {} round {} cash {:.0} lives {:.0}: {done}", self.step, g.round + 1, g.cash, g.lives);
                }
            }
            if g.game_over && !g.won {
                ended += 1;
                if g.continue_enabled() && self.r.below(2) == 0 { g.continue_after_defeat(); } else { g = start.clone(); }
            } else if g.won && !g.freeplay {
                ended += 1;
                if self.r.below(3) == 0 { g = start.clone(); } else { g.start_freeplay(); }
            }
            let (round, active) = (g.round, g.round_active);
            self.step(&mut g);
            if !g.sandbox {
                g.auto_start_round(active);
            }
            if g.round != round && crate::saved_games::saves_now(&g) && self.r.below(3) == 0 {
                self.save_and_load(&mut g, &start, &map, &mode, &hero);
                loads += 1;
            }
            if g.round_active && g.round == last_round { since += 1; } else { (since, last_round) = (0, g.round); }
            // (The longest rounds take some five minutes.)
            if since == 60 * 60 * 12 {
                let kinds: BTreeSet<usize> = g.bloons.iter().map(|b| b.kind).collect();
                self.find("round never ends", format!("round {}, {} bloons of kinds {kinds:?}, first at {:?}", g.round + 1, g.bloons.len(), g.bloons.first().map(|b| (b.pos, b.dist))));
            }
            if self.step.is_multiple_of(30) {
                self.check(&g);
                most = (most.0.max(g.bloons.len()), most.1.max(g.projectiles.len()), most.2.max(g.towers.len()));
            }
        }
        let (round, towers) = (g.round + 1, g.towers.len());
        self.leftovers(&mut g, &start);
        println!("solo seed {} done: round {round}, {towers} towers, {ended} ends, {loads} loads, most bloons {} shots {} towers {}, {} finds", self.seed, most.0, most.1, most.2, self.finds.len());
    }
}

fn differences(a: &Value, b: &Value, path: String, out: &mut Vec<(String, String, String)>) {
    let short = |v: &Value| v.to_string().chars().take(120).collect::<String>();
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for k in x.keys().chain(y.keys().filter(|k| !x.contains_key(*k))) {
                differences(x.get(k).unwrap_or(&Value::Null), y.get(k).unwrap_or(&Value::Null), format!("{path}/{k}"), out);
            }
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            for (i, (x, y)) in x.iter().zip(y).enumerate() {
                differences(x, y, format!("{path}/{i}"), out);
            }
        }
        // (The same f32 written from an f32 and from an f64.)
        (Value::Number(x), Value::Number(y)) if x.as_f64().map(|v| v as f32) == y.as_f64().map(|v| v as f32) => {}
        // Lists of different lengths: who is in only one of them.
        (Value::Array(x), Value::Array(y)) => {
            let who = |v: &Value| if v["name"].is_string() { format!("{} {} of {}", v["name"], v["id"], v["parent"]) } else { v.to_string() };
            let (x, y): (Vec<_>, Vec<_>) = (x.iter().map(who).collect(), y.iter().map(who).collect());
            let only = |x: &[String], y: &[String]| x.iter().filter(|v| !y.contains(v)).cloned().collect::<Vec<_>>().join(", ").chars().take(300).collect::<String>();
            out.push((path, format!("{}: only {}", x.len(), only(&x, &y)), format!("{}: only {}", y.len(), only(&y, &x))));
        }
        _ if a != b => out.push((path, short(a), short(b))),
        _ => {}
    }
}

fn match_of(s: &Shared, seed: u64, steps: u64) {
    let at = Arc::new(AtomicU64::new(0));
    let over = Arc::new(AtomicU64::new(0));
    // A step that never returns: said, and the program ends (nothing can stop the thread).
    let (a, o) = (at.clone(), over.clone());
    std::thread::spawn(move || {
        let (mut last, mut still) = (u64::MAX, 0);
        while o.load(Ordering::Relaxed) == 0 {
            std::thread::sleep(std::time::Duration::from_secs(5));
            let now = a.load(Ordering::Relaxed);
            if now == last { still += 1; } else { (last, still) = (now, 0); }
            if still == 24 {
                println!("FIND seed {seed} step {now} hang: no step ended in two minutes");
                std::process::exit(9);
            }
        }
    });
    let mut p = Play { s, seed, r: Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1), step: 0, at: at.clone(), log: env("SOLO_LOG").is_some(), finds: BTreeSet::new(), pets: Vec::new() };
    let steps = steps.min(num("SOLO_UNTIL", u64::MAX));
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| p.play(steps))).is_err() {
        println!("FIND seed {seed} step {} panic: {}", at.load(Ordering::Relaxed), PANIC.with(|m| m.borrow().clone()));
    }
    over.store(1, Ordering::Relaxed);
}
thread_local! { static PANIC: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) }; }

#[test]
#[ignore = "by hand: as long as SOLO_SEEDS asks; needs extracted game data"]
fn hunt() {
    std::panic::set_hook(Box::new(|i| {
        let text = i.payload().downcast_ref::<String>().cloned().or_else(|| i.payload().downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default();
        let at = i.location().map_or(String::new(), |l| format!("{}:{}", Path::new(l.file()).display(), l.line()));
        PANIC.with(|m| *m.borrow_mut() = format!("{at} {text}"));
    }));
    let seeds = env("SOLO_SEEDS").unwrap_or_else(|| "1..4".into());
    let (from, to) = seeds.split_once("..").and_then(|(a, b)| Some((a.parse::<u64>().ok()?, b.parse::<u64>().ok()?))).expect("SOLO_SEEDS=from..to");
    let (s, steps) = (shared(), num("SOLO_STEPS", 30_000));
    let next = Mutex::new(from);
    std::thread::scope(|scope| {
        for _ in 0..num("SOLO_JOBS", 1).max(1) {
            // (The drawn game's simulation runs on the main thread's 8 MB.)
            std::thread::Builder::new().stack_size(8 << 20).spawn_scoped(scope, || loop {
                let seed = { let mut n = next.lock().unwrap(); let seed = *n; *n += 1; seed };
                if seed >= to {
                    return;
                }
                match_of(&s, seed, steps);
            }).unwrap();
        }
    });
}
