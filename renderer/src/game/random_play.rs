//! Long random play without a window (ignored by default): every map and mode, a co-op replica of one or two players taking
//! random legal actions (coop_play::pick, and the ones it never sends), looking for panics, hangs, memory that keeps growing,
//! a save that doesn't load the same and positions that aren't numbers. Each match is wholly fixed by its seed.
//!
//! `cargo test --profile game -p btd6-game random_play -- --ignored --nocapture` with
//!   RANDOM_ROOT    the game data folder (default ../local_extracted)
//!   RANDOM_SEED    the first match's seed (default 1); RANDOM_MATCHES how many (default 20); match n has seed + n
//!   RANDOM_FRAMES  frames a match plays (default 3000, 6 steps each)
//!   RANDOM_OUT     a file to add one line per match and each fault to
//! A fault repeats with RANDOM_SEED=<its seed> RANDOM_MATCHES=1 (and the same RANDOM_FRAMES).
//!
//! With BTD6 mods on (a room's own way, rich, no boss):
//!   RANDOM_MODS       a folder of imported mods (official_mods.py import ... --mods <dir>)
//!   RANDOM_MOD_CODES  share codes, comma separated, "a+b" for two together; seed n plays entry (n-1) modulo their number
//!   RANDOM_CHALLENGE  set: as a challenge with its own rules
use super::*;
use crate::coop_play::{pick, Rng, Want};
use rrbtd6_coop::{Action, Frame, Input, MatchStart, STEPS_PER_FRAME};
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::coop_soak::HEROES;
pub(crate) const BOSSES: &[&str] = &crate::boss_event::BOSS_TYPES;

fn num<T: std::str::FromStr>(name: &str, default: T) -> T {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// The last panic's message and place.
static PANIC: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
/// Frames played by all matches: the hang watch.
static BEAT: AtomicU64 = AtomicU64::new(0);
static NOW: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

struct Out(Option<std::fs::File>);
impl Out {
    fn line(&mut self, text: &str) {
        println!("{text}");
        if let Some(f) = &mut self.0 {
            let _ = writeln!(f, "{text}");
        }
    }
}

/// The match seed `seed` plays: its map and mode cycle, the rest is drawn.
struct Plan {
    map: String,
    mode: (u8, u8),
    /// Players who act (a room has two at least; with one the other sits).
    players: usize,
    hero: [&'static str; 2],
    boss: Option<&'static str>,
    knowledge: bool,
    want: Want,
    rich: bool,
    /// Starting round index, past the mode's own (freeplay and late rounds).
    jump: Option<usize>,
    mods: Vec<rrbtd6_coop::ModPackage>,
    challenge: bool,
}

/// RANDOM_MOD_CODES' entry for this seed, and its mods.
fn modded(seed: u64) -> Option<(String, Result<Vec<rrbtd6_coop::ModPackage>, String>)> {
    let codes = std::env::var("RANDOM_MOD_CODES").ok()?;
    let entries: Vec<&str> = codes.split(',').map(str::trim).filter(|c| !c.is_empty()).collect();
    let entry = entries.get(seed.saturating_sub(1) as usize % entries.len().max(1))?.to_string();
    let dir = std::path::PathBuf::from(std::env::var_os("RANDOM_MODS")?);
    let packages = entry.split('+').map(|code| {
        let id = crate::community_mods::imported_manifest(&dir, code)?.id;
        let text = std::fs::read_dir(&dir).map_err(|e| e.to_string())?.flatten().filter_map(|e| std::fs::read_to_string(e.path().join("mod.json")).ok())
            .find(|t| crate::modding::Manifest::parse(t.as_bytes()).is_ok_and(|m| m.id == id)).ok_or("mod.json gone")?;
        rrbtd6_coop::ModPackage::new(text)
    }).collect();
    Some((entry, packages))
}

fn modes() -> Vec<(u8, u8)> {
    (0..3u8).flat_map(|d| (0..8u8).map(move |m| (d, m))).filter(|&(d, m)| crate::frontend::coop_menu::mode_name(d, m).is_some()).collect()
}

fn plan(seed: u64, maps: &[String]) -> Plan {
    let mut r = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..8 {
        r.next();
    }
    let modes = modes();
    let n = seed as usize;
    // (The two counts share no factor with the step, so every map meets every mode.)
    let map = maps[n % maps.len()].clone();
    let mode = modes[(n / maps.len() + n) % modes.len()];
    let boss = (r.below(6) == 0).then(|| BOSSES[r.below(BOSSES.len())]);
    let want = Want { paragons: r.below(4) == 0, powers: r.below(4) == 0, instas: r.below(10) == 0, knowledge: false };
    let knowledge = r.below(5) == 0;
    Plan {
        map,
        mode,
        players: if r.below(3) == 0 { 2 } else { 1 },
        hero: [HEROES[n % HEROES.len()], HEROES[r.below(HEROES.len())]],
        boss,
        knowledge,
        want: Want { knowledge, ..want },
        rich: want.paragons || r.below(2) == 0,
        jump: (r.below(4) == 0).then(|| 30 + r.below(170)),
        mods: Vec::new(),
        challenge: false,
    }
}

fn setup(p: &Plan, seed: u64) -> MatchStart {
    let player = |slot: u8| rrbtd6_coop::Player { slot, name: format!("P{slot}"), ready: true, connected: true,
        profile: rrbtd6_coop::PlayerProfile { hero: p.hero[slot as usize].into(), level: 1, ..Default::default() }, endpoint: String::new(), key_hash: String::new() };
    // (A challenge's own rules on top of the mods.)
    let challenge = p.challenge.then(|| rrbtd6_coop::Challenge { bloon_speed: 110, moab_health: 150, ability_cooldown: 50, all_camo: seed % 2 == 0, cash: 50_000, lives: 500, start_round: 10, ..Default::default() });
    let settings = rrbtd6_coop::Settings { challenge, map: p.map.clone(), difficulty: p.mode.0, mode: p.mode.1,
        knowledge: if p.knowledge { rrbtd6_coop::KNOWLEDGE_ALL } else { rrbtd6_coop::KNOWLEDGE_OFF },
        powers: if p.want.instas { rrbtd6_coop::POWERS_INSTAS } else if p.want.powers { rrbtd6_coop::POWERS_ON } else { rrbtd6_coop::POWERS_OFF }, ..Default::default() };
    MatchStart { seed: (seed % 1_000_000) as i32, steps_per_frame: STEPS_PER_FRAME as u8,
        room: rrbtd6_coop::Room { revision: 1, settings, players: (0..2u8).map(player).collect(), mods: p.mods.clone() } }
}

/// The actions coop_play::pick never sends.
fn odd(r: &mut Rng, g: &Game) -> Option<Action> {
    let tower = if g.towers.is_empty() { 0 } else { g.towers[r.below(g.towers.len())].id };
    let spot = [r.unit() * 300.0 - 150.0, r.unit() * 230.0 - 115.0];
    Some(match r.below(8) {
        0 if !g.map_clicks().is_empty() => Action::MapClick { index: r.below(g.map_clicks().len()) as u16 },
        1 if g.gizmo_count() > 0 => Action::Gizmo { index: r.below(g.gizmo_count()) as u16 },
        2 => Action::Removeable { index: r.below(24) as u16 },
        3 => Action::Special { tower },
        4 => Action::ThemeUpgrade { tower },
        5 => Action::Spell { tower, spell: r.below(16) as u8 },
        6 => Action::AbilityLine { tower, index: r.below(3) as u16, from: spot, to: [-spot[0], -spot[1]] },
        _ => Action::CollectBanks,
    })
}

/// The first position or amount that isn't a number.
fn not_a_number(g: &Game) -> Option<String> {
    let bad = |v: &[f32]| v.iter().any(|x| !x.is_finite());
    if let Some(b) = g.bloons.iter().find(|b| bad(&[b.dist, b.pos[0], b.pos[1]])) {
        return Some(format!("bloon dist {} pos {:?}", b.dist, b.pos));
    }
    if let Some(t) = g.towers.iter().find(|t| bad(&[t.pos[0], t.pos[1], t.angle])) {
        return Some(format!("tower {} pos {:?} angle {}", g.tower_defs[t.def].0, t.pos, t.angle));
    }
    if let Some(p) = g.projectiles.iter().find(|p| bad(&[p.pos[0], p.pos[1], p.vel[0], p.vel[1]])) {
        return Some(format!("projectile {} pos {:?} vel {:?}", p.spec.pid, p.pos, p.vel));
    }
    if !g.cash.is_finite() || g.cash < -1.0 {
        return Some(format!("cash {}", g.cash));
    }
    if g.lives.is_nan() {
        return Some("lives NaN".into());
    }
    None
}

/// A solo save taken now, loaded into the match's start and taken again: what differs.
fn solo_save(g: &Game, start: &Game, map: &str) -> Result<(), String> {
    let mode = g.mode_name.clone();
    let hero = g.coop_wallets.as_ref().map(|_| "").filter(|h| !h.is_empty());
    let mut a = crate::saved_games::snapshot(g, map, &mode, hero, "fuzz");
    // The tester's two slots keep loans in the wallets; a solo match, the only one that saves, keeps them itself.
    if let Some(w) = &g.coop_wallets {
        a.loans = w.loans.iter().filter(|l| l.slot == 0).cloned().collect();
        // (And each slot's own free towers and discounts.)
        if let Some(s) = &mut a.state {
            s.free_towers = Some(start.free_towers.clone());
            s.discount_uses = start.match_save().discount_uses;
        }
    }
    let text = serde_json::to_string(&a).map_err(|e| format!("save: {e}"))?;
    let back = crate::saved_games::parse(text.as_bytes()).map_err(|e| format!("save doesn't parse: {e}"))?;
    let mut c = start.clone();
    crate::saved_games::restore(&mut c, &back).map_err(|e| format!("save doesn't restore: {e}"))?;
    let b = crate::saved_games::snapshot(&c, map, &mode, hero, "fuzz");
    let (mut a, mut b) = (serde_json::to_value(&a).map_err(|e| e.to_string())?, serde_json::to_value(&b).map_err(|e| e.to_string())?);
    // As the game loads it: an active spell with no duration (Trample) comes back spent, on its cooldown (CorvusManager.
    // SetSaveMetaData @0x1812dc250 asks only the duration).
    for i in 0..a["corvus"].as_array().map_or(0, Vec::len) {
        if a["corvus"][i]["instant"].as_array().is_some_and(|l| l.iter().any(|e| e[0].as_u64() == Some(13))) {
            a["corvus"][i]["instant"] = b["corvus"][i]["instant"].clone();
            a["corvus"][i]["cooldown"] = b["corvus"][i]["cooldown"].clone();
        }
    }
    for v in [&mut a, &mut b] {
        for list in ["towers", "subs"] {
            if let Some(l) = v[list].as_array_mut() {
                l.sort_by_key(|t| t["id"].as_u64());
            }
        }
    }
    let ids = |v: &serde_json::Value| ["towers", "subs"].iter().flat_map(|l| v[*l].as_array().into_iter().flatten()).filter_map(|t| t["id"].as_u64()).collect::<std::collections::BTreeSet<_>>();
    let (had, has) = (ids(&a), ids(&b));
    let gone: Vec<String> = ["towers", "subs"]
        .iter()
        .flat_map(|l| a[*l].as_array().into_iter().flatten())
        .filter(|t| t["id"].as_u64().is_some_and(|i| !has.contains(&i)))
        .take(3)
        .map(|t| format!("{} {} id {} parent {} ({}) tiers {}", t["name"], t["kind"], t["id"], t["parent"], if t["parent"].as_u64().is_some_and(|i| had.contains(&i)) { "saved" } else { "not saved" }, t["tiers"]))
        .collect();
    if !gone.is_empty() {
        return Err(format!("save loads without: {}", gone.join("; ")));
    }
    match differs("", &a, &b) {
        Some(d) => Err(format!("save loads differently at {d}")),
        None => Ok(()),
    }
}

/// The first field two saves differ in (`a` the match's, `b` the loaded one's). Not counted: a later id counter, and a jump clock
/// while nothing jumps.
fn differs(at: &str, a: &serde_json::Value, b: &serde_json::Value) -> Option<String> {
    use serde_json::Value::{Array, Object};
    match (a, b) {
        (Object(x), Object(y)) => {
            let still = x.get("jump").and_then(|v| v.as_i64()) == Some(0);
            x.keys().chain(y.keys().filter(|k| !x.contains_key(*k))).find_map(|k| {
                let (p, q) = (x.get(k).unwrap_or(&serde_json::Value::Null), y.get(k).unwrap_or(&serde_json::Value::Null));
                if (k == "next_id" && q.as_u64() >= p.as_u64()) || (still && (k == "in_state" || k == "jumping")) {
                    return None;
                }
                differs(&format!("{at}.{k}"), p, q)
            })
        }
        (Array(x), Array(y)) if x.len() != y.len() => {
            let names = |l: &[serde_json::Value]| l.iter().map(|v| v.get("name").or_else(|| v.get("kind")).map_or_else(|| v.to_string(), |n| n.to_string())).collect::<Vec<_>>().join(" ");
            Some(format!("{at}: {} -> {} [{}] -> [{}]", x.len(), y.len(), names(x).chars().take(80).collect::<String>(), names(y).chars().take(80).collect::<String>()))
        }
        (Array(x), Array(y)) if x.len() == y.len() => x.iter().zip(y).enumerate().find_map(|(i, (p, q))| {
            let name = p.get("name").or_else(|| p.get("kind")).and_then(|n| n.as_str()).unwrap_or("");
            differs(&format!("{at}[{i} {name}]"), p, q)
        }),
        _ => (a != b).then(|| format!("{at}: {} -> {}", a.to_string().chars().take(100).collect::<String>(), b.to_string().chars().take(100).collect::<String>())),
    }
}

struct Result_ {
    round: usize,
    /// The most towers with an upgrade, and the most of the mods' own towers, on the map at once.
    upgraded: usize,
    new_towers: usize,
    faults: Vec<(String, u64)>,
    towers: usize,
    frames: u64,
}

fn play(root: &std::path::Path, seed: u64, p: &Plan, frames: u64) -> Result<Result_, String> {
    let setup = setup(p, seed);
    let (mut g, mut replica) = crate::coop_soak::build_game(root, &setup, 0)?;
    if let Some(family) = p.boss {
        let tiers = crate::boss_logic::load(root);
        if tiers.keys().any(|k| k.starts_with(family)) {
            g.end_round = g.end_round.max(140);
            g.boss_game = Some(BossGame { family: family.into(), spawn_rounds: vec![40, 60, 80, 100, 120], tiers: std::sync::Arc::new(tiers),
                curves: std::sync::Arc::new(crate::boss_logic::load_curves(root)), minions: std::sync::Arc::new(crate::boss_logic::load_minions(root)), ..Default::default() });
            replica.start = Some(Box::new(g.clone()));
        }
    }
    let start = replica.start.as_deref().cloned().unwrap_or_else(|| g.clone());
    if let Some(r) = p.jump {
        g.round = r.max(g.round);
    }
    let known = crate::saved_state::known(&replica)?;
    let slots: Vec<u8> = vec![0, 1];
    let acting = &slots[..p.players];
    let mut rng = Rng(seed.wrapping_mul(0xD1B54A32D192ED03) | 1);
    let mut sequence = [0u64; 4];
    let mut out = Result_ { upgraded: 0, new_towers: 0, round: 0, faults: Vec::new(), towers: 0, frames: 0 };
    let mut saves = 0;
    for frame in 1..=frames {
        let mut actions = Vec::new();
        for &slot in acting {
            if rng.below(100) >= 25 {
                continue;
            }
            let action = if rng.below(12) == 0 { odd(&mut rng, &g) } else { pick(&mut rng, &mut g, &replica, slot, &slots, p.want) };
            if let Some(action) = action {
                sequence[slot as usize] += 1;
                actions.push(Input { slot, sequence: sequence[slot as usize], action });
            }
        }
        if p.rich && frame % 100 == 1 {
            // (As a host would give by a room's own cash: enough to reach the late upgrades and Paragons.)
            if let Some(w) = &mut g.coop_wallets {
                for c in &mut w.balances {
                    *c = c.max(2_000_000.0);
                }
            }
            g.lives = g.lives.max(150.0);
        }
        // (With mods on, rounds are sent one after another: what a mod changes in them has to come.)
        if !p.mods.is_empty() && frame % 60 == 0 {
            sequence[0] += 1;
            actions.push(Input { slot: 0, sequence: sequence[0], action: Action::StartRound });
        }
        *NOW.lock().unwrap() = format!("seed {seed} frame {frame} round {}", g.round);
        replica.begin(&mut g, &Frame { number: replica.frame + 1, actions }).map_err(|e| format!("frame {frame}: {e}"))?;
        for _ in 0..STEPS_PER_FRAME {
            let before = g.round;
            let done = replica.step(&mut g);
            // The solo game writes its save as the round changes (saved_games::after_step); the same moment here, loaded back.
            if g.round != before && p.players == 1 && crate::saved_games::saves_now(&g) && saves < 40 {
                saves += 1;
                if let Err(e) = solo_save(&g, &start, &p.map) {
                    out.faults.push((e, frame));
                }
            }
            // (The renderer's work: what it would have drained.)
            g.sfx.clear();
            if done {
                break;
            }
        }
        BEAT.fetch_add(1, Ordering::Relaxed);
        out.frames = frame;
        out.round = out.round.max(g.round);
        out.towers = out.towers.max(g.towers.len());
        if frame % 25 == 0 {
            out.upgraded = out.upgraded.max(g.towers.iter().filter(|t| t.tiers.iter().any(|&n| n > 0)).count());
            out.new_towers = out.new_towers.max(g.towers.iter().filter(|t| g.shop.iter().any(|s| s.modded && s.id == g.tower_defs[t.def].0)).count());
        }
        if frame % 25 == 0 {
            if let Some(why) = not_a_number(&g) {
                out.faults.push((format!("not a number: {why}"), frame));
                break;
            }
            if g.bloons.len() > 100_000 || g.projectiles.iter().count() > 100_000 || g.towers.len() > 3_000 {
                out.faults.push((format!("runaway: {} bloons {} projectiles {} towers", g.bloons.len(), g.projectiles.iter().count(), g.towers.len()), frame));
                break;
            }
        }
        if frame % 700 == 350 {
            // The state a rejoining player is sent: loaded, it must be this match, and stay it.
            let data = crate::saved_state::save(&g, &replica, &known).map_err(|e| format!("frame {frame}: state save: {e}"))?;
            let (mut c, mut r2) = crate::saved_state::open(&data, &known).map_err(|e| format!("frame {frame}: state load: {e}"))?;
            if replica.digest(&g) != r2.digest(&c) {
                out.faults.push(("saved state loads with another digest".into(), frame));
            } else {
                // Both go on a few frames without input; the copy replaces the match.
                for _ in 0..5 {
                    let f = Frame { number: replica.frame + 1, actions: Vec::new() };
                    replica.begin(&mut g, &f).map_err(|e| format!("frame {frame}: {e}"))?;
                    r2.begin(&mut c, &f).map_err(|e| format!("frame {frame} (loaded): {e}"))?;
                    for _ in 0..STEPS_PER_FRAME {
                        replica.step(&mut g);
                        r2.step(&mut c);
                    }
                }
                g.sfx.clear();
                if replica.digest(&g) != r2.digest(&c) {
                    out.faults.push(("saved state plays on differently".into(), frame));
                }
            }
        }
    }
    Ok(out)
}

fn rss_mb() -> u64 {
    std::process::Command::new("ps").args(["-o", "rss=", "-p", &std::process::id().to_string()]).output().ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<u64>().ok()).map_or(0, |k| k / 1024)
}

#[test]
#[ignore = "long random play: run by hand (RANDOM_*)"]
fn random_play() {
    let root = std::env::var("RANDOM_ROOT").map(std::path::PathBuf::from).unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").into());
    let mut maps: Vec<String> = std::fs::read_dir(root.join("maps")).unwrap().flatten().filter(|e| e.path().join("map.json").exists())
        .map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    maps.sort();
    let (first, matches, frames) = (num("RANDOM_SEED", 1u64), num("RANDOM_MATCHES", 20u64), num("RANDOM_FRAMES", 3000u64));
    let mut out = Out(std::env::var_os("RANDOM_OUT").and_then(|p| std::fs::OpenOptions::new().create(true).append(true).open(p).ok()));
    std::panic::set_hook(Box::new(|i| {
        let at = i.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let what = i.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| i.payload().downcast_ref::<String>().cloned()).unwrap_or_default();
        *PANIC.lock().unwrap() = format!("panic at {at}: {}", what.chars().take(200).collect::<String>());
    }));
    std::thread::spawn(|| {
        let mut last = (0, std::time::Instant::now());
        loop {
            std::thread::sleep(std::time::Duration::from_secs(5));
            let b = BEAT.load(Ordering::Relaxed);
            if b != last.0 {
                last = (b, std::time::Instant::now());
            } else if last.1.elapsed().as_secs() > num("RANDOM_HANG", 180u64) {
                eprintln!("HANG {}", NOW.lock().unwrap());
                std::process::exit(4);
            }
        }
    });
    let (mut faults, mut rounds, mut played) = (0, 0usize, 0u64);
    for seed in first..first + matches {
        let mut p = plan(seed, &maps);
        let mut entry = String::new();
        if let Some((e, mods)) = modded(seed) {
            match mods {
                Ok(m) => p.mods = m,
                Err(why) => {
                    faults += 1;
                    out.line(&format!("FAULT seed {seed} mods {e}: {why}"));
                    continue;
                }
            }
            entry = format!(" mods {e}");
            p.boss = None;
            p.rich = true;
            p.challenge = std::env::var_os("RANDOM_CHALLENGE").is_some();
        }
        let name = crate::frontend::coop_menu::mode_name(p.mode.0, p.mode.1).unwrap_or_default();
        let what = format!("seed {seed} {} {name} players {} hero {}{}{}", p.map, p.players, p.hero[0], p.boss.map(|b| format!(" boss {b}")).unwrap_or_default(),
            p.jump.map(|r| format!(" from r{r}")).unwrap_or_default()) + entry.as_str() + if p.challenge { " challenge" } else { "" };
        let began = std::time::Instant::now();
        let start = p.jump.unwrap_or(0);
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| play(&root, seed, &p, frames))) {
            Ok(Ok(r)) => {
                played += 1;
                rounds += r.round.saturating_sub(start);
                out.line(&format!("ok {what}: round {} towers {} upgraded {} mods' own {} frames {} {:.0}s rss {}MB", r.round, r.towers, r.upgraded, r.new_towers, r.frames, began.elapsed().as_secs_f32(), rss_mb()));
                let mut seen = std::collections::BTreeSet::new();
                for (f, at) in r.faults {
                    if !seen.insert(f.chars().take(40).collect::<String>()) {
                        continue;
                    }
                    faults += 1;
                    out.line(&format!("FAULT {what} frame {at}: {f}"));
                }
            }
            Ok(Err(e)) => {
                faults += 1;
                out.line(&format!("FAULT {what}: {e}"));
            }
            Err(_) => {
                faults += 1;
                let at = NOW.lock().unwrap().clone();
                out.line(&format!("FAULT {what} [{at}]: {}", PANIC.lock().unwrap()));
            }
        }
    }
    let _ = std::panic::take_hook();
    out.line(&format!("TOTAL matches {played}/{matches} rounds {rounds} faults {faults}"));
}

/// Seeds whose saves once lost something: a crash on load, towers, sentries of sentries and of gone parents, a Sun Temple's
/// sub-towers and one of its steps, a removeable (refusing the whole save). Each plays, saves as every round changes and loads
/// back with the whole save the same. Without the game's data there is nothing to play.
#[test]
fn saves_of_the_seeds_that_failed() {
    let root = std::env::var("RANDOM_ROOT").map(std::path::PathBuf::from).unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").into());
    if !root.join("maps/tutorial/map.json").exists() {
        return;
    }
    let mut maps: Vec<String> = std::fs::read_dir(root.join("maps")).unwrap().flatten().filter(|e| e.path().join("map.json").exists())
        .map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    maps.sort();
    let mut failed = Vec::new();
    for (seed, map) in [(16, "cornfield"), (27, "erosion"), (31, "frozenover"), (89, "workshop"), (97, "balance"), (106, "chutes"),
        (120, "floodedvalley"), (133, "lostcrevasse"), (160, "skates"), (163, "spiceislands"), (191, "bloodypuddles"), (294, "darkdungeons"), (473, "cracked"), (749, "darkdungeons"), (1063, "rake")]
    {
        let mut p = plan(seed, &maps);
        p.map = map.into();
        match play(&root, seed, &p, 6000) {
            Ok(r) => failed.extend(r.faults.first().map(|(f, at)| format!("seed {seed} {map} frame {at}: {f}"))),
            Err(e) => failed.push(format!("seed {seed} {map}: {e}")),
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
