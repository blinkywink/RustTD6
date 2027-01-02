//! Determinism guard for co-op and saves, with no game data: the simulation runs from a small
//! hand-written fixture (`renderer/fixtures/determinism/game.json`, made by `make_fixture.py`
//! beside it) for a scripted match that builds and upgrades every tower kind in the fixture and
//! uses every Power the clone simulates. Each check runs the match more than once and compares
//! every frame's state; a failure names the first frame and the first field that differ.
//!
//! What is compared each frame: the co-op state digest (`Game::coop_digest`, what co-op clients
//! exchange) and a list of named fields (cash, lives, each tower's, bloon's and projectile's
//! state), which is what names the field when the digests part.
//!
//! RRBTD6_DET_FRAMES: frames per run (default 4000). RRBTD6_DET_SEED: the seed that picks the
//! save frame and the scripted actions (default fixed, so CI runs the same match each time).
use crate::game::Game;
use crate::saved_games;

const FIXTURE: &str = include_str!("../fixtures/determinism/game.json");

/// The Powers the clone simulates (`Game::power_supported`), each as its behaviours, plus the
/// fixture's tower Power.
const POWERS: [(&str, &str); 10] = [
    ("DamageAll", r#"[{"type":"DamageAllModel","amount":1}]"#),
    ("MonkeyBoost", r#"[{"type":"MonkeyBoostModel","rateScale":0.5,"duration":3}]"#),
    ("Thrive", r#"[{"type":"ThriveModel","cashScale":1.25}]"#),
    ("CashDrop", r#"[{"type":"CashDropModel"}]"#),
    ("RoadSpikes", r#"[{"type":"RoadSpikesModel"}]"#),
    ("GlueTrap", r#"[{"type":"GlueTrapModel"}]"#),
    ("MoabMine", r#"[{"type":"MoabMineModel"}]"#),
    ("CamoTrap", r#"[{"type":"CamoTrapModel"}]"#),
    ("DartTime", r#"[{"type":"DartTimeModel","duration":2,"bloonSpeed":0.5,"towerAttackSpeed":1.5}]"#),
    ("FixtureTotem", r#"[]"#),
];

pub(crate) fn fixture_game() -> Game {
    let mut d: crate::data::GameData = serde_json::from_str(FIXTURE).expect("fixture game.json");
    d.mode = String::new();
    let mut g = Game::new(d);
    g.freeplay_seed = 20261219;
    g
}

/// The xorshift the scripted actions are drawn from (not the simulation's own generator).
struct Draw(u64);
impl Draw {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n.max(1)
    }
}

fn env_u64(name: &str, default: u64) -> u64 {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}
fn frames() -> u64 {
    env_u64("RRBTD6_DET_FRAMES", 4000)
}
fn seed() -> u64 {
    env_u64("RRBTD6_DET_SEED", 0x5eed_2026_1219).max(1)
}

/// Spots off the track where the fixture's towers fit, found once on a scratch game.
fn spots(g: &Game) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = Vec::new();
    let len = g.track.length();
    for k in 0..48 {
        let c = g.track.pos(len * (k as f32 + 0.5) / 48.0);
        for (dx, dy) in [(22.0f32, 0.0f32), (-22.0, 0.0), (0.0, 22.0), (0.0, -22.0), (30.0, 30.0), (-30.0, -30.0)] {
            let p = [c[0] + dx, c[1] + dy];
            if g.can_place(0, p) && out.iter().all(|q| (q[0] - p[0]).hypot(q[1] - p[1]) >= 16.0) {
                out.push(p);
            }
        }
    }
    out
}

/// One scripted input. A tower is named by the spot it stands on (no two towers share one), so
/// an input means the same tower in every run and after a save is loaded.
#[derive(Clone, Debug)]
enum Act {
    Place(usize, [f32; 2]),
    Upgrade([f32; 2], usize),
    Target([f32; 2], u8),
    Sell([f32; 2]),
    Power(usize, [f32; 2]),
    StartRound,
}

/// The match's inputs for every frame: first every tower kind is placed and taken up each path,
/// every Power is used, then random actions of every kind, rounds started as each one ends.
/// Decided from the frame number and `seed` alone, never from the game state, so every run of the
/// same match gets the same inputs (an action that doesn't apply, such as an upgrade on a sold
/// tower, is skipped the same way in every run).
fn script(g: &Game, seed: u64) -> Vec<Vec<Act>> {
    let spots = spots(g);
    assert!(spots.len() >= 24, "the fixture map has room for the towers ({} spots)", spots.len());
    let kinds = g.tower_defs.len();
    let mut d = Draw(seed);
    let mut out = vec![Vec::new(); frames() as usize + 1];
    for k in 0..kinds {
        let f = 2 + k * 6;
        out[f].push(Act::Place(k, spots[k]));
        let id = spots[k];
        for (i, path) in [0usize, 0, 1, 1, 2].into_iter().enumerate() {
            // (Crosspath limits refuse some: the same in every run.)
            out[f + 40 + i * 30].push(Act::Upgrade(id, path));
        }
        out[f + 300].push(Act::Target(id, (k % 4) as u8));
    }
    // A round is asked for every two seconds (a no-op while one is on).
    for f in (3..out.len()).step_by(120) {
        out[f].push(Act::StartRound);
    }
    for (i, _) in POWERS.iter().enumerate() {
        out[120 + i * 37].push(Act::Power(i, spots[(kinds + i) % spots.len()]));
    }
    for f in 500..out.len() {
        if d.next(9) != 0 {
            continue;
        }
        let tower = spots[d.next(kinds as u64 + 3) as usize];
        let act = match d.next(10) {
            0 => Act::Place(d.next(kinds as u64) as usize, spots[d.next(spots.len() as u64) as usize]),
            1..=3 => Act::Upgrade(tower, d.next(3) as usize),
            4 | 5 => Act::Target(tower, d.next(4) as u8),
            6 => Act::Sell(tower),
            7 => Act::Power(d.next(POWERS.len() as u64) as usize, spots[d.next(spots.len() as u64) as usize]),
            _ => Act::StartRound,
        };
        out[f].push(act);
    }
    out
}

fn apply(g: &mut Game, acts: &[Act]) {
    use crate::game::TargetMode;
    let index = |g: &Game, at: [f32; 2]| g.towers.iter().position(|t| t.pos == at && t.sub.is_none());
    for a in acts {
        match a {
            Act::Place(def, at) => {
                g.place(*def, *at);
            }
            Act::Upgrade(id, path) => {
                if let Some(t) = index(g, *id) {
                    g.upgrade(t, *path);
                }
            }
            Act::Target(id, m) => {
                if let Some(t) = index(g, *id) {
                    g.set_target(t, [TargetMode::First, TargetMode::Last, TargetMode::Close, TargetMode::Strong][*m as usize]);
                }
            }
            Act::Sell(id) => {
                if let Some(t) = index(g, *id) {
                    g.sell(t);
                }
            }
            Act::Power(i, at) => {
                let (id, behaviors) = POWERS[*i];
                let behaviors: serde_json::Value = serde_json::from_str(behaviors).unwrap();
                g.queue_power(id, &behaviors, *at);
            }
            Act::StartRound => {
                if !g.round_active {
                    g.start_round();
                }
            }
        }
    }
    g.step();
    // The renderer drains these at its own pace; they never feed back into the simulation.
    g.pops.clear();
    g.sfx.clear();
    g.tracers.clear();
    g.bursts.clear();
    g.cash_pops.clear();g.text_fx.clear();
}

/// The state compared each frame: the digest, then named fields in a fixed order.
struct State {
    digest: [u8; 32],
    fields: Vec<(String, String)>,
}

fn state(g: &Game) -> State {
    let mut f: Vec<(String, String)> = Vec::new();
    let mut put = |name: String, v: String| f.push((name, v));
    put("cash".into(), format!("{:?}", g.cash));
    put("lives".into(), format!("{:?}", g.lives));
    put("round".into(), format!("{} active {}", g.round, g.round_active));
    put("popped".into(), format!("{}", g.popped));
    put("game_over".into(), format!("{} won {}", g.game_over, g.won));
    put("towers.len".into(), g.towers.len().to_string());
    for (i, t) in g.towers.iter().enumerate() {
        let id = t.id;
        put(format!("towers[{i}] (id {id}).def"), t.def.to_string());
        put(format!("towers[{i}] (id {id}).pos"), format!("{:?}", t.pos));
        put(format!("towers[{i}] (id {id}).tiers"), format!("{:?}", t.tiers));
        put(format!("towers[{i}] (id {id}).target"), t.target.label().to_string());
        put(format!("towers[{i}] (id {id}).invested"), format!("{:?}", t.invested));
        put(format!("towers[{i}] (id {id}).pops"), format!("{:?}", t.pops));
        put(format!("towers[{i}] (id {id}).shots"), format!("{:?}", t.shots));
        put(format!("towers[{i}] (id {id}).weapons.last"), format!("{:?}", t.weapons.iter().map(|w| w.last).collect::<Vec<_>>()));
    }
    put("bloons.len".into(), g.bloons.len().to_string());
    for (i, b) in g.bloons.iter().enumerate() {
        let id = b.id;
        put(format!("bloons[{i}] (id {id}).kind"), b.kind.to_string());
        put(format!("bloons[{i}] (id {id}).dist"), format!("{:?}", b.dist));
        put(format!("bloons[{i}] (id {id}).pos"), format!("{:?}", b.pos));
        put(format!("bloons[{i}] (id {id}).hp"), format!("{:?}", b.hp));
        put(format!("bloons[{i}] (id {id}).effects"), b.effects.len().to_string());
    }
    put("projectiles.len".into(), g.projectiles.len().to_string());
    for (i, p) in g.projectiles.iter().enumerate() {
        let uid = p.uid;
        put(format!("projectiles[{i}] (uid {uid}).owner"), format!("{:?}", p.owner));
        put(format!("projectiles[{i}] (uid {uid}).pos"), format!("{:?}", p.pos));
        put(format!("projectiles[{i}] (uid {uid}).vel"), format!("{:?}", p.vel));
        put(format!("projectiles[{i}] (uid {uid}).pierce"), format!("{:?}", p.pierce));
        put(format!("projectiles[{i}] (uid {uid}).frames_left"), format!("{:?}", p.frames_left));
        put(format!("projectiles[{i}] (uid {uid}).target"), format!("{:?}", p.target));
    }
    State { digest: g.coop_digest(), fields: f }
}

/// None when equal, else what differs, named: the first named field, or the digest alone when
/// the difference is in state the named list leaves out.
fn first_difference(a: &State, b: &State) -> Option<String> {
    if a.digest == b.digest && a.fields == b.fields {
        return None;
    }
    for i in 0..a.fields.len().max(b.fields.len()) {
        match (a.fields.get(i), b.fields.get(i)) {
            (Some(x), Some(y)) if x == y => continue,
            (Some(x), Some(y)) if x.0 == y.0 => return Some(format!("{}: {} vs {}", x.0, x.1, y.1)),
            (x, y) => return Some(format!("field list: {:?} vs {:?}", x, y)),
        }
    }
    Some("coop_digest only (state outside the named fields: random number generator, effects, timers...)".into())
}

/// Runs the script from `from` (the frame after `g`'s) to the end, one state per frame.
fn run(g: &mut Game, script: &[Vec<Act>], from: usize) -> Vec<State> {
    let mut out = Vec::with_capacity(script.len());
    for acts in &script[from..] {
        apply(g, acts);
        out.push(state(g));
    }
    out
}

fn compare(label: &str, first_frame: usize, a: &[State], b: &[State]) {
    assert_eq!(a.len(), b.len(), "{label}: runs of different lengths");
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        if let Some(what) = first_difference(x, y) {
            panic!("{label}: first difference at frame {}: {what}", first_frame + i);
        }
    }
}

/// What the match must have done for the checks to mean something.
fn assert_exercised(g: &Game, states: &[State]) {
    assert!(g.popped > 100, "bloons were popped ({})", g.popped);
    assert!(g.round >= 2, "several rounds were played (round {})", g.round);
    let most_projectiles = states.iter().map(|s| s.fields.iter().find(|f| f.0 == "projectiles.len").map_or(0, |f| f.1.parse::<usize>().unwrap())).max().unwrap_or(0);
    assert!(most_projectiles > 10, "towers fired ({most_projectiles} projectiles at most)");
}

#[test]
fn every_tower_kind_and_power_is_built_by_the_script() {
    let g = fixture_game();
    let mut built = vec![false; g.tower_defs.len()];
    let mut upgraded = vec![false; g.tower_defs.len()];
    let mut powers = vec![false; POWERS.len()];
    let script = script(&g, seed());
    let mut g = fixture_game();
    for acts in &script {
        for a in acts {
            if let Act::Power(i, _) = a {
                powers[*i] = true;
            }
        }
        apply(&mut g, acts);
        for t in g.towers.iter().filter(|t| t.sub.is_none()) {
            built[t.def] = true;
            upgraded[t.def] |= t.tiers.iter().any(|&x| x > 0);
        }
    }
    let names = |v: &[bool]| g.tower_defs.iter().zip(v).filter(|(_, b)| !**b).map(|((n, _), _)| n.clone()).collect::<Vec<_>>();
    assert!(built.iter().all(|&b| b), "never built: {:?}", names(&built));
    // The tower Power's tower has no upgrades.
    let upgradable: Vec<bool> = upgraded.iter().zip(&g.tower_defs).map(|(u, (n, _))| *u || n == "FixtureTotem").collect();
    assert!(upgradable.iter().all(|&b| b), "never upgraded: {:?}", names(&upgradable));
    assert!(powers.iter().all(|&b| b), "a Power never used");
}

/// Each fixture tower kind on its own pops bloons: the fixture really exercises the sim's
/// targeting, flight and collision paths, not only the Powers. (A fixture bloon under radius 5
/// would sit in no collision cell span and never be hit.)
#[test]
fn every_fixture_tower_pops_bloons_on_its_own() {
    let probe = fixture_game();
    let spot = spots(&probe)[0];
    for k in 0..probe.tower_defs.len() {
        if probe.tower_defs[k].0 == "FixtureTotem" {
            continue;
        }
        let mut g = fixture_game();
        assert!(g.place(k, spot));
        g.start_round();
        for _ in 0..1200 {
            g.step();
        }
        assert!(g.popped > 0, "{} popped nothing ({} shots)", g.tower_defs[k].0, g.towers[0].shots);
    }
}

/// The same match twice from the fixture: identical every frame.
#[test]
fn the_same_match_twice_is_identical_every_frame() {
    let script = script(&fixture_game(), seed());
    let mut a = fixture_game();
    let mut b = fixture_game();
    let sa = run(&mut a, &script, 0);
    let sb = run(&mut b, &script, 0);
    compare("two runs of the same match", 1, &sa, &sb);
    assert_exercised(&a, &sa);
}

/// The frame after which a save is taken: a round's end at or after a random frame (a map save is
/// written as a round ends, saved_games::after_step).
fn save_frame(script: &[Vec<Act>], seed: u64) -> (usize, Game) {
    let mut d = Draw(seed ^ 0xa5a5_a5a5);
    let earliest = 700 + d.next(script.len() as u64 / 2) as usize;
    let mut g = fixture_game();
    let mut was_active = false;
    for (f, acts) in script.iter().enumerate() {
        apply(&mut g, acts);
        if f >= earliest && was_active && !g.round_active && saved_games::saves_now(&g) {
            return (f, g);
        }
        was_active = g.round_active;
    }
    panic!("no round ended after frame {earliest}");
}

fn save_and_load(g: &Game) -> (saved_games::Save, Game) {
    let save = saved_games::snapshot(g, "fixture", "", None, "fixture");
    let bytes = serde_json::to_vec(&save).unwrap();
    let parsed = saved_games::parse(&bytes).expect("the save reads back");
    let mut loaded = fixture_game();
    saved_games::restore(&mut loaded, &parsed).expect("the save loads");
    (save, loaded)
}

/// A save taken as a round ends reads back to the same save: every saved field survives the file
/// and the load.
#[test]
fn a_save_loads_back_to_the_same_save() {
    let script = script(&fixture_game(), seed());
    let (_, g) = save_frame(&script, seed());
    let (save, loaded) = save_and_load(&g);
    let again = saved_games::snapshot(&loaded, "fixture", "", None, "fixture");
    let (a, b) = (serde_json::to_value(&save).unwrap(), serde_json::to_value(&again).unwrap());
    if a != b {
        let (a, b) = (a.as_object().unwrap(), b.as_object().unwrap());
        let field = a.keys().find(|k| a.get(*k) != b.get(*k)).unwrap();
        panic!("the loaded game saves differently: field {field}: {} vs {}", a[field], b[field]);
    }
}

/// Two players who load the same save (a co-op room started from a save, or one player loading
/// twice) play on identically, frame for frame.
#[test]
fn two_loads_of_the_same_save_stay_identical() {
    let script = script(&fixture_game(), seed());
    let (frame, g) = save_frame(&script, seed());
    let (_, mut a) = save_and_load(&g);
    let (_, mut b) = save_and_load(&g);
    let sa = run(&mut a, &script, frame + 1);
    let sb = run(&mut b, &script, frame + 1);
    compare(&format!("two loads of the save after frame {frame}"), frame + 2, &sa, &sb);
    assert!(sa.len() > 300, "enough frames after the save");
}

/// A loaded game against the same one played on without the save: given what BTD6 leaves out of a save (`take_unsaved`: last
/// shots, the synced random's place, the 60-frame flush, the factories' objects and lists), it plays the same to the end, so
/// nothing else is lost. `-- --nocapture` also prints where the match as loaded parts from it.
#[test]
fn a_loaded_game_against_an_uninterrupted_one() {
    let script = script(&fixture_game(), seed());
    let (frame, g) = save_frame(&script, seed());
    let mut straight = g.clone();
    let (_, mut loaded) = save_and_load(&g);
    // (Not in a save: statistics, cooldowns; the digest covers them too.)
    let strip = |v: Vec<State>| {
        v.into_iter().map(|mut s| {
            s.digest = [0; 32];
            s.fields.retain(|f| !["popped", ".pops", ".shots", ".weapons.last"].iter().any(|k| f.0.ends_with(k)));
            // (Nor the count of projectiles made so far, which names them.)
            for f in &mut s.fields {
                if let Some((i, j)) = f.0.find(" (uid ").and_then(|i| Some((i, i + f.0[i..].find(')')? + 1))) {
                    f.0.replace_range(i..j, "");
                }
            }
            s
        }).collect::<Vec<_>>()
    };
    let sa = strip(run(&mut straight, &script, frame + 1));
    let mut given = loaded.clone();
    given.take_unsaved(&g);
    let mut given_too = given.clone();
    for (name, l) in [("as loaded", &mut loaded), ("with what BTD6 doesn't save", &mut given)] {
        let sb = strip(run(l, &script, frame + 1));
        match sa.iter().zip(&sb).enumerate().find_map(|(i, (x, y))| Some((i, first_difference(x, y)?))) {
            Some((i, what)) => eprintln!("saved after frame {frame}, {name}; first difference at frame {}: {what}", frame + 2 + i),
            None => eprintln!("saved after frame {frame}, {name}; no difference in {} frames", sa.len()),
        }
    }
    compare("a loaded game with what BTD6 doesn't save", frame + 2, &sa, &strip(run(&mut given_too, &script, frame + 1)));
}

/// The guard itself: a run that parts from the other is caught at that frame, with the field.
#[test]
fn a_difference_is_named_with_its_frame_and_field() {
    let script = script(&fixture_game(), seed());
    let short = &script[..900];
    let mut a = fixture_game();
    let mut b = fixture_game();
    let sa = run(&mut a, short, 0);
    // Run b to frame 600, nudge one bloon, then on.
    let mut sb = run(&mut b, &short[..600], 0);
    let i = b.bloons.len().checked_sub(1).expect("bloons on the track at frame 600");
    let id = b.bloons[i].id;
    b.bloons[i].dist += 0.001;
    sb.extend(run(&mut b, short, 600));
    let err = std::panic::catch_unwind(|| compare("nudged", 1, &sa, &sb)).expect_err("the nudge is caught");
    let msg = err.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(msg.contains("first difference at frame 601") && msg.contains(&format!("(id {id}).dist")), "{msg}");
}

/// Cross-platform co-op (Windows x86_64 with macOS / Linux, x86_64 or aarch64): the simulation's
/// transcendental maths must not reach a platform libm (std's f32 / f64 sin, cos, atan2, hypot,
/// asin, powf..., and powi with a run-time exponent, which MSVC lowers to powf and other targets to
/// repeated multiplication): `game::DetMath` (dsin, datan2, dhypot, dpowi...) is the same bits
/// everywhere. Scans the simulation's sources outside their test modules; the lines allowed are
/// display only. (Found by the co-op soak, tools/coop_soak, 2026-12-21: Mutator speed powi(n),
/// Blowback's hypot, a sub-tower overlap's hypot, f32 asin through std.)
#[test]
fn the_simulation_uses_no_platform_libm() {
    const FILES: &[(&str, &str)] = &[
        ("game.rs", include_str!("game.rs")),
        ("map_logic.rs", include_str!("map_logic.rs")),
        ("coop_game.rs", include_str!("coop_game.rs")),
        ("game/bosses.rs", include_str!("game/bosses.rs")),
        ("game/challenge.rs", include_str!("game/challenge.rs")),
        ("game/continue_game.rs", include_str!("game/continue_game.rs")),
        ("game/coop_areas.rs", include_str!("game/coop_areas.rs")),
        ("game/coop_cash.rs", include_str!("game/coop_cash.rs")),
        ("game/coop_state.rs", include_str!("game/coop_state.rs")),
        ("game/double_cash.rs", include_str!("game/double_cash.rs")),
        ("game/geraldo.rs", include_str!("game/geraldo.rs")),
        ("game/mod_api.rs", include_str!("game/mod_api.rs")),
        ("game/powers.rs", include_str!("game/powers.rs")),
        ("game/projectile_list.rs", include_str!("game/projectile_list.rs")),
    ];
    const ALLOWED: &[&str] = &[];
    const CALLS: &[&str] = &[
        ".sin(", ".cos(", ".tan(", ".sin_cos(", ".asin(", ".acos(", ".atan(", ".atan2(", ".sinh(", ".cosh(", ".tanh(",
        ".exp(", ".exp2(", ".exp_m1(", ".ln(", ".ln_1p(", ".log(", ".log2(", ".log10(", ".powf(", ".hypot(", ".cbrt(",
    ];
    let mut found = Vec::new();
    for (name, text) in FILES {
        let (mut test_mod, mut cfg_test) = (false, false);
        for (n, line) in text.lines().enumerate() {
            if test_mod {
                test_mod = line != "}";
                continue;
            }
            if cfg_test && line.starts_with("mod ") && line.ends_with('{') {
                test_mod = true;
                continue;
            }
            cfg_test = line.trim_start().starts_with("#[cfg(test)]");
            if cfg_test && line.contains("mod ") && line.ends_with('{') {
                // `#[cfg(test)]mod tests{` on one line (coop_game.rs): the rest of the file.
                break;
            }
            let code = line.split("//").next().unwrap_or("");
            if ALLOWED.contains(&line.trim()) {
                continue;
            }
            let runtime_powi = code.match_indices(".powi(").any(|(i, _)| {
                let arg = code[i + 6..].split(')').next().unwrap_or("");
                arg.trim().parse::<i32>().is_err()
            });
            if runtime_powi || CALLS.iter().any(|c| code.contains(c)) {
                found.push(format!("{name}:{}: {}", n + 1, line.trim()));
            }
        }
    }
    assert!(found.is_empty(), "platform libm calls in the simulation (use game::DetMath):\n{}", found.join("\n"));
}

/// Maths calls in the simulation that go to the system's maths library (sin, cos, atan2, hypot,
/// powf...): Windows', macOS's and glibc's differ in the last bit often enough to split a co-op
/// match between them, which is why the simulation has `DetMath` (dsin, datan2, dhypot, dpowf...).
/// This test fails on a new one outside test code, naming it. `KNOWN` lists the calls already
/// there, each with why it was left; change one to its `d...` form (and take it off the list) only
/// with recordings, since on macOS and Linux its result can change.
#[test]
fn simulation_maths_goes_through_detmath() {
    const KNOWN: [(&str, &str); 0] = [];
    const CALLS: [&str; 18] = [".sin(", ".cos(", ".tan(", ".atan2(", ".atan(", ".asin(", ".acos(", ".powf(", ".exp(", ".exp2(", ".ln(", ".log10(", ".log2(", ".hypot(", ".cbrt(", ".sin_cos(", ".tanh(", ".sinh("];
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src.join("game.rs")];
    let mut sub: Vec<_> = std::fs::read_dir(src.join("game")).unwrap().flatten().map(|e| e.path()).collect();
    sub.sort();
    files.extend(sub.into_iter().filter(|p| p.extension().is_some_and(|x| x == "rs")));
    let mut found = Vec::new();
    let mut known_seen = [false; KNOWN.len()];
    for path in &files {
        let name = path.strip_prefix(&src).unwrap().to_string_lossy().replace('\\', "/");
        // Whole test files, the replay tool, and the DetMath / CRT copies themselves.
        if name.ends_with("_tests.rs") || name == "game/rec_replay.rs" || name.starts_with("game/det_") || name == "game/crt_powf.rs" {
            continue;
        }
        let text = std::fs::read_to_string(path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            // A `#[cfg(test)]` module or function: skipped to its closing brace.
            if line.trim_start().starts_with("#[cfg(test)]") {
                let mut j = i + 1;
                while j < lines.len() && lines[j].trim_start().starts_with("#[") {
                    j += 1;
                }
                let head = lines.get(j).map_or("", |l| l.trim_start());
                let item = ["mod ", "pub mod ", "pub(crate) mod ", "fn ", "pub fn ", "pub(crate) fn ", "impl "].iter().any(|k| head.starts_with(k));
                if item && head.contains('{') {
                    let mut depth = 0i64;
                    let mut k = j;
                    while k < lines.len() {
                        depth += lines[k].matches('{').count() as i64 - lines[k].matches('}').count() as i64;
                        if depth <= 0 {
                            break;
                        }
                        k += 1;
                    }
                    i = k + 1;
                    continue;
                }
            }
            let code = line.split("//").next().unwrap_or("");
            if CALLS.iter().any(|c| code.contains(c)) {
                let trimmed = line.trim();
                match KNOWN.iter().position(|(f, l)| *f == name && *l == trimmed) {
                    Some(k) => known_seen[k] = true,
                    None => found.push(format!("{name}:{}: {trimmed}", i + 1)),
                }
            }
            i += 1;
        }
    }
    assert!(found.is_empty(), "maths that differs between Windows, macOS and Linux (use DetMath's d... form):\n{}", found.join("\n"));
    let gone: Vec<_> = KNOWN.iter().zip(known_seen).filter(|(_, seen)| !seen).map(|(k, _)| k.1).collect();
    assert!(gone.is_empty(), "no longer in the simulation, take them off KNOWN:\n{}", gone.join("\n"));
}

/// Every `DetMath` function's bits over a spread of inputs, one hash each: the same numbers must
/// come out on Windows, macOS and Linux, x86_64 or aarch64 (co-op runs the match on each player's
/// machine). NaNs count as one value (their payload isn't part of the simulation).
fn detmath_hashes() -> Vec<(&'static str, u64)> {
    use crate::game::DetMath;
    fn run(f: impl Fn(f64, f64, i32) -> u64) -> u64 {
        let (mut s, mut acc) = (0x2545f4914f6cdd1du64, 0u64);
        for k in 0..100_000 {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            // Unit range, map positions, degrees and large values in turn.
            let scale = [1.0, 200.0, 720.0, 1.0e6][k % 4];
            let x = ((s >> 32) as f64 / u32::MAX as f64 * 2.0 - 1.0) * scale;
            let y = ((s & 0xffff_ffff) as f64 / u32::MAX as f64 * 2.0 - 1.0) * scale;
            acc = acc.wrapping_mul(0x100_0000_01b3).wrapping_add(f(x, y, (s >> 20) as i32 % 40));
        }
        acc
    }
    let a = |v: f32| if v.is_nan() { 1 } else { v.to_bits() as u64 };
    let b = |v: f64| if v.is_nan() { 1 } else { v.to_bits() };
    let base = |x: f64| 0.5 + (x.abs() % 1.5);
    vec![
        ("f32 sin", run(|x, _, _| a((x as f32).dsin()))),
        ("f32 cos", run(|x, _, _| a((x as f32).dcos()))),
        ("f32 sin_cos", run(|x, _, _| { let (p, q) = (x as f32).dsin_cos(); a(p) ^ (a(q) << 32) })),
        ("f32 atan2", run(|x, y, _| a((x as f32).datan2(y as f32)))),
        ("f32 hypot", run(|x, y, _| a((x as f32).dhypot(y as f32)))),
        ("f32 asin", run(|x, _, _| a((x as f32 % 1.0).dasin()))),
        ("f32 powf", run(|x, y, _| a((base(x) as f32).dpowf(y as f32 % 8.0)))),
        ("f32 powi", run(|x, _, n| a((base(x) as f32).dpowi(n)))),
        ("f64 sin", run(|x, _, _| b(x.dsin()))),
        ("f64 cos", run(|x, _, _| b(x.dcos()))),
        ("f64 sin_cos", run(|x, _, _| { let (p, q) = x.dsin_cos(); b(p) ^ b(q).rotate_left(32) })),
        ("f64 atan2", run(|x, y, _| b(x.datan2(y)))),
        ("f64 hypot", run(|x, y, _| b(x.dhypot(y)))),
        ("f64 asin", run(|x, _, _| b((x % 1.0).dasin()))),
        ("f64 powf", run(|x, y, _| b(base(x).dpowf(y % 8.0)))),
        ("f64 powi", run(|x, _, n| b(base(x).dpowi(n)))),
    ]
}

/// The bits `detmath_hashes` gave on Windows x86_64, Linux x86_64 and macOS aarch64 (2026-12-21).
#[test]
fn detmath_is_the_same_bits_on_every_platform() {
    let expected: Vec<(&str, u64)> = vec![
        ("f32 sin", 0x6121fa06bdabe80c),
        ("f32 cos", 0xe595683ac104cb22),
        ("f32 sin_cos", 0x2226c528bdabe80c),
        ("f32 atan2", 0xbfa4f24bb87b96ba),
        ("f32 hypot", 0x4fe5f0d11e087c83),
        ("f32 asin", 0xebe00380902f5f61),
        ("f32 powf", 0xc811a0ab4c734907),
        ("f32 powi", 0x8b5f08446f14b113),
        ("f64 sin", 0x95a3105b7e675a52),
        ("f64 cos", 0xb356dded8fbdcc90),
        ("f64 sin_cos", 0x3e32cdc557a1b3bd),
        ("f64 atan2", 0x09f54a4dc70d700b),
        ("f64 hypot", 0xc44af8c94b261a6d),
        ("f64 asin", 0x1b045fe349723859),
        ("f64 powf", 0x689f6c394650defd),
        ("f64 powi", 0x7cb66468931e1f5b),
    ];
    assert_eq!(detmath_hashes(), expected);
}

/// A co-op room carries the map's id; every system must load that map's data. Linux file names are
/// case sensitive, so "Cubism" played the default map there (co-op soak, 2026-12-22), and "#ouch" did
/// everywhere.
#[test]
fn a_rooms_map_id_opens_that_maps_data_on_every_system(){
    let root=std::env::temp_dir().join(format!("rrbtd6-room-map-{}",std::process::id()));
    for key in ["cubism","-ouch"]{let d=root.join("maps").join(key);std::fs::create_dir_all(&d).unwrap();std::fs::write(d.join("map.json"),"{}").unwrap();}
    let key=|id:&str|crate::frontend::room_map_key(&root,id);
    assert_eq!(key("Cubism"),"cubism");assert_eq!(key("#ouch"),"-ouch");assert_eq!(key("cubism"),"cubism");
    // A mod's map and a custom map keep their own id.
    assert_eq!(key("My.ModMap"),"My.ModMap");
    let custom=format!("{}ABC123",crate::custom_maps::KEY_PREFIX);
    assert_eq!(key(&custom),custom);
    std::fs::remove_dir_all(&root).unwrap();
}

#[cfg(test)]
fn data_root()->std::path::PathBuf{std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"),"/../local_extracted"))}

/// Every map: its id opens its own folder, whose map loads. Those the lobby lists, and those only
/// challenges and the like reach (Blons, ProtectTheYacht: isBrowserOnly in the game's map list).
#[test]
#[cfg_attr(not(rrbtd6_ui_data), ignore = "needs local_extracted/ui (run setup)")]
fn every_listed_map_opens_from_its_room_id(){
    let root=data_root();
    let rows:Vec<serde_json::Value>=serde_json::from_slice(&std::fs::read(root.join("ui/mapset.json")).unwrap()).unwrap();
    // The names as the disk has them (is_file ignores case on Windows and macOS).
    let folders:std::collections::HashSet<String>=std::fs::read_dir(root.join("maps")).unwrap().map(|e|e.unwrap().file_name().into_string().unwrap()).collect();
    assert!(rows.len()>80);
    let mut ids:Vec<String>=rows.iter().map(|r|r["id"].as_str().unwrap().to_owned()).collect();
    ids.extend(["Blons","ProtectTheYacht"].map(String::from));
    // Every other map's folder too, so a new one is covered (custom maps' folders are only their pictures).
    let known:std::collections::HashSet<String>=ids.iter().map(|id|crate::frontend::map_key(id)).collect();
    ids.extend(folders.iter().filter(|f|!known.contains(*f)&&crate::custom_maps::code_of(f).is_none()&&root.join("maps").join(f).join("map.json").is_file()).cloned());
    for id in &ids{
        let key=crate::frontend::room_map_key(&root,id);
        assert!(folders.contains(&key),"{id}: no folder {key}");
        let text=std::fs::read_to_string(root.join("maps").join(&key).join("map.json")).unwrap();
        serde_json::from_str::<crate::data::MapData>(&text).unwrap_or_else(|e|panic!("{id}: {e}"));
    }
}

/// A co-op room on `map`, two players, no hero for the second.
#[cfg(test)]
fn room_setup(map:&str)->rrbtd6_coop::MatchStart{
    use rrbtd6_coop::STEPS_PER_FRAME;
    let player=|slot:u8,hero:&str|rrbtd6_coop::Player{slot,name:format!("P{slot}"),ready:true,connected:true,
        profile:rrbtd6_coop::PlayerProfile{hero:hero.into(),level:1,..Default::default()},endpoint:String::new(),key_hash:String::new()};
    let settings=rrbtd6_coop::Settings{map:map.into(),difficulty:1,knowledge:rrbtd6_coop::KNOWLEDGE_OFF,powers:rrbtd6_coop::POWERS_OFF,..Default::default()};
    rrbtd6_coop::MatchStart{seed:7,steps_per_frame:STEPS_PER_FRAME as u8,room:rrbtd6_coop::Room{revision:1,settings,players:vec![player(0,"Quincy"),player(1,"")],mods:Vec::new()}}
}

/// The same towers on the same map earn the same XP in co-op as solo, with the map's bonus: a room's
/// map had no difficulty, so towers earned none and heroes missed the bonus (2026-12-22).
#[test]
#[cfg_attr(not(rrbtd6_ui_data), ignore = "needs local_extracted/ui (run setup)")]
fn coop_earns_the_same_xp_as_solo_on_the_same_map(){
    use rrbtd6_coop::{Action,Frame,Input};
    let root=data_root();
    let json=std::fs::read_to_string(root.join("game/game.json")).unwrap();
    // (A Custom match's own map too, with its difficulty in the list; data from before 2026-12 lists none.)
    let rows:Vec<serde_json::Value>=serde_json::from_slice(&std::fs::read(root.join("ui/mapset.json")).unwrap()).unwrap();
    let blons=rows.iter().find(|r|r["id"]=="Blons").map(|r|("Blons",r["difficulty"].as_u64().unwrap() as usize));
    for (id,difficulty) in [("Cubism",0),("#ouch",3)].into_iter().chain(blons){
        let mut data=crate::game_data_with(&root,&json,None,&crate::frontend::map_key(id),false,false);
        data.mode="Medium".into();
        let mut solo=crate::game::Game::new(data);solo.freeplay_seed=7;
        let (mut coop,mut replica)=crate::coop_soak::build_game(&root,&room_setup(id),0).unwrap();
        assert_eq!((solo.map_difficulty,coop.map_difficulty),(Some(difficulty),Some(difficulty)),"{id}");
        for g in [&mut solo,&mut coop]{g.lives=1e6;}
        solo.cash=1e5;coop.coop_wallets.as_mut().unwrap().balances=[1e5;4];
        let mut actions=Vec::new();
        for (n,kind) in ["Quincy","DartMonkey"].into_iter().enumerate(){
            let def=solo.tower_defs.iter().position(|(k,_)|k==kind).unwrap();
            let at=(0..4000).map(|i|[-140.0+(i%80) as f32*3.5,-110.0+(i/80) as f32*4.4]).find(|&p|solo.can_place_now(def,p,0.0,0,false)).expect("a free spot");
            assert!(solo.place(def,at),"{id}: solo {kind}");
            actions.push(Input{slot:0,sequence:n as u64+1,action:Action::Place{kind:kind.into(),at}});
        }
        actions.push(Input{slot:0,sequence:3,action:Action::StartRound});
        let placed=replica.apply(&mut coop,&Frame{number:1,actions}).unwrap();
        assert_eq!(placed,vec![true;3],"{id}: co-op");
        solo.start_round();
        let until=solo.round+3;
        for _ in 0..60_000{if solo.round>=until{break;}solo.step();if !solo.round_active{solo.start_round();}}
        for n in 2..10_000{if coop.round>=until{break;}replica.apply(&mut coop,&Frame{number:n,actions:Vec::new()}).unwrap();}
        assert_eq!((solo.round,coop.round),(until,until),"{id}: three rounds");
        let earned=|g:&crate::game::Game|(g.xp_towers.clone(),g.towers.iter().map(|t|(g.tower_defs[t.def].0.clone(),t.xp,t.tiers)).collect::<Vec<_>>());
        let (s,c)=(earned(&solo),earned(&coop));
        assert!(!s.0.is_empty()&&s.0.iter().all(|x|x.1>0.0),"{id}: solo towers earn {:?}",s.0);
        assert_eq!(s,c,"{id}");
    }
}

/// A room map this game doesn't have: an error naming it, never another map.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted (run setup)")]
fn an_unknown_room_map_is_an_error_not_the_default_map(){
    for id in ["NoSuchMap","custommap-NOSUCH1"]{
        let e=crate::coop_soak::build_game(&data_root(),&room_setup(id),0).err().expect("an unknown map must not load");
        assert!(e.contains(id),"{e}");
    }
}
