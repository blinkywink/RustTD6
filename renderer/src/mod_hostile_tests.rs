//! Mods made to do harm, or broken in ways that would: each must be refused, or stopped, with a
//! message, and never crash or freeze the game, fill the memory or reach outside its own folder.
//! (Zip files: mod_unpack.rs. Scripts that fail or loop: mod_runtime.rs `tests_safety`. Damaged
//! mod.json files: fuzz_inputs.rs.) Nothing here is from the game.
use crate::fuzz_inputs::stand_in_json;
use crate::game::Game;
use crate::modding::{Catalog, Manifest, content};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// A fresh install folder; the mods go in `<it>/mods`.
fn place(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rrbtd6-hostile-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("mods")).unwrap();
    dir
}
fn mod_json(id: &str, more: Value) -> Vec<u8> {
    let mut v = json!({"api_version": 2, "id": id, "name": "Trouble", "version": "1"});
    v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    serde_json::to_vec(&v).unwrap()
}
/// `run` on its own thread: a panic, or more than 20 seconds, fails the test (it never hangs it).
fn in_time<T: Send + 'static>(what: &str, run: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new().stack_size(8 << 20).spawn(move || { let _ = tx.send(run()); }).unwrap();
    rx.recv_timeout(Duration::from_secs(20)).unwrap_or_else(|e| panic!("{what}: {e}"))
}
fn compile(edits: Value) -> Result<String, String> {
    let m = Manifest::parse(&mod_json("trouble", json!({"content": edits})))?;
    content::compile(&stand_in_json().to_string(), &[&m])
}

/// A list copied into itself doubles with every edit: 60 of them asked for all the memory there is.
#[test]
fn edits_that_copy_the_game_data_into_itself_are_refused() {
    let e = in_time("doubling copies", || {
        let mut edits = Vec::new();
        for i in 0..60 {
            edits.push(json!({"op": "round_set", "id": format!("set{i}"), "base": "DefaultRoundSet"}));
            edits.push(json!({"op": "copy", "from": "/round_sets", "path": format!("/round_sets/set{i}/0/0/bloon")}));
        }
        compile(edits.into())
    }).unwrap_err();
    assert!(e.starts_with("Trouble: content[") && (e.contains("copy too much") || e.contains("levels deep")), "{e}");
}

/// Copies that put each list at the bottom of the next nest them deeper every time; reading or
/// even dropping them then ran out of stack, which ends the game without a word.
#[test]
fn edits_that_nest_the_game_data_deeply_are_refused() {
    let e = in_time("deep copies", || {
        let list = (0..99).fold(json!([0]), |v, _| json!([v]));
        let lists: serde_json::Map<String, Value> = (0..1000).map(|i| (format!("l{i}"), list.clone())).collect();
        let mut edits = vec![json!({"op": "set", "path": "/start/cash", "value": lists})];
        for i in 1..1000 {
            edits.push(json!({"op": "copy", "from": format!("/start/cash/l{}", i - 1), "path": format!("/start/cash/l{i}{}", "/0".repeat(99))}));
        }
        compile(edits.into())
    }).unwrap_err();
    assert!(e.starts_with("Trouble: content[") && e.contains("levels deep"), "{e}");
}

/// Ordinary edits are far under the limit: fifty copies of a tower, and an edit of every tier.
#[test]
fn ordinary_copies_still_compile() {
    let mut edits: Vec<Value> = (0..50).map(|i| json!({"op": "tower", "id": format!("Copy{i}"), "base": "Dart", "patch": {"cost": 100 + i}})).collect();
    edits.push(json!({"op": "round_set", "id": "mine", "base": "DefaultRoundSet"}));
    edits.push(json!({"op": "copy", "from": "/tower_tiers/Dart/tiers/200/attacks", "path": "/tower_tiers/Dart/tiers/000/attacks"}));
    edits.push(json!({"op": "upgrade_patch", "tower": "Dart", "path": 0, "tier": 1, "projectile_from": "/tower_tiers/Dart/tiers/000/attacks/0/weapons/0/projectile"}));
    compile(edits.into()).unwrap();
}

/// What the Mods screen says of folder `id`.
fn scanned(root: &Path, id: &'static str) -> Result<(), String> {
    let mods = root.join("mods");
    in_time(id, move || Catalog::scan(&mods).entries.into_iter().find(|e| e.folder == id).expect("listed").manifest.map(|_| ()))
}

/// A link to a file elsewhere was read as the mod's own, and sent to the other players of a co-op room.
#[cfg(unix)]
#[test]
fn links_out_of_the_mods_folder_are_refused() {
    use std::os::unix::fs::symlink;
    let root = place("links");
    let secret = root.join("secret.txt");
    std::fs::write(&secret, "private").unwrap();
    let new = |id: &str| { let d = root.join("mods").join(id); std::fs::create_dir_all(d.join("assets/robot")).unwrap(); d };
    let d = new("art");
    std::fs::write(d.join("mod.json"), mod_json("art", json!({}))).unwrap();
    symlink(&secret, d.join("assets/robot/notes.bin")).unwrap();
    assert!(scanned(&root, "art").unwrap_err().contains("assets/robot/notes.bin is a link out of the mod's folder"));
    let e = crate::modding::room_packages(&root.join("local_extracted"), &["art".into()]).unwrap_err();
    assert!(e.contains("art"), "{e}");
    let d = new("folder");
    std::fs::write(d.join("mod.json"), mod_json("folder", json!({}))).unwrap();
    symlink(&root, d.join("assets/all")).unwrap();
    assert!(scanned(&root, "folder").unwrap_err().contains("assets/all"));
    let d = new("manifest");
    std::fs::write(root.join("elsewhere.json"), mod_json("manifest", json!({}))).unwrap();
    symlink(root.join("elsewhere.json"), d.join("mod.json")).unwrap();
    assert!(scanned(&root, "manifest").unwrap_err().contains("mod.json"));
    // A link that stays inside (a built module's, say) is fine.
    let d = new("inside");
    std::fs::write(d.join("mod.json"), mod_json("inside", json!({}))).unwrap();
    std::fs::write(d.join("built.bin"), b"x").unwrap();
    symlink("../../built.bin", d.join("assets/robot/a.bin")).unwrap();
    scanned(&root, "inside").unwrap();
    let _ = std::fs::remove_dir_all(&root);
}

/// Reading a device or a pipe never ends: the Mods screen (and so the game's start) hung on one.
#[cfg(unix)]
#[test]
fn pipes_and_devices_in_a_mod_are_never_read() {
    let root = place("devices");
    let new = |id: &str| { let d = root.join("mods").join(id); std::fs::create_dir_all(d.join("assets/a")).unwrap(); d };
    let fifo = |p: PathBuf| assert!(std::process::Command::new("mkfifo").arg(p).status().unwrap().success());
    fifo(new("pipe").join("mod.json"));
    assert!(scanned(&root, "pipe").unwrap_err().contains("not a plain file"));
    std::os::unix::fs::symlink("/dev/zero", new("endless").join("mod.json")).unwrap();
    assert!(scanned(&root, "endless").unwrap_err().contains("mod.json"));
    let d = new("module");
    std::fs::write(d.join("mod.json"), mod_json("module", json!({}))).unwrap();
    fifo(d.join("assets/a/x.wasm"));
    assert!(scanned(&root, "module").is_err());
    let png = new("icon");
    fifo(png.join("icon.png"));
    in_time("icon", move || assert!(crate::modding::mod_png(&png, "icon.png", 1024, 512).is_none()));
    let mods = root.join("mods");
    in_time("load_modules", move || {
        let mut scripts: Vec<crate::mod_runtime::Definition> = vec![serde_json::from_value(json!({"id": "module:main", "module": "assets/a/x.wasm", "digest": "0".repeat(64)})).unwrap()];
        crate::mod_runtime::load_modules(&mods, &mut scripts);
        assert!(scripts[0].bytes.is_empty());
    });
    let _ = std::fs::remove_dir_all(&root);
}

/// A model's .json names its pictures: a name that leads elsewhere was opened wherever it led.
#[test]
fn models_that_name_files_outside_their_folder_are_refused() {
    let root = place("names");
    let d = root.join("mods/robot");
    std::fs::create_dir_all(d.join("assets/body")).unwrap();
    std::fs::write(d.join("mod.json"), mod_json("robot", json!({}))).unwrap();
    for bad in ["../../../secret.png", "/etc/passwd", "C:\\secret.png", "\\\\server\\share\\x.png", "//server/share/x.png"] {
        for meta in [json!({"parts": [{"texture": bad}]}), json!({"parts": [{"props": {"textures": {"_Main": {"file": bad}}}}]}), json!({"shadow": {"file": bad}}), json!({"parts": [{"shader_file": bad}]})] {
            std::fs::write(d.join("assets/body/meta.json"), meta.to_string()).unwrap();
            let e = scanned(&root, "robot").unwrap_err();
            assert!(e.contains("assets/body/meta.json names a file outside its folder"), "{meta}: {e}");
        }
    }
    std::fs::write(d.join("assets/body/meta.json"), json!({"parts": [{"texture": "body.png", "path": "Root/Body", "material": "a/b"}]}).to_string()).unwrap();
    scanned(&root, "robot").unwrap();
    // (Packed, as the game's own motion.json is: looked into, not refused for being packed.)
    let packed = |v: Value| zstd::encode_all(v.to_string().as_bytes(), 1).unwrap();
    std::fs::write(d.join("assets/body/motion.json.zst"), packed(json!({"bones": [1, 2]}))).unwrap();
    scanned(&root, "robot").unwrap();
    for bad in [packed(json!({"parts": [{"texture": "../x.png"}]})), b"not packed".to_vec()] {
        std::fs::write(d.join("assets/body/motion.json.zst"), bad).unwrap();
        assert!(scanned(&root, "robot").unwrap_err().contains("names a file outside its folder"));
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// A PNG that says it is `w` x `h` (its header is right; the rest is one pixel).
pub(crate) fn png(w: u32, h: u32) -> Vec<u8> {
    let mut b = Vec::new();
    image::GrayImage::new(1, 1).write_to(&mut std::io::Cursor::new(&mut b), image::ImageOutputFormat::Png).unwrap();
    b[16..20].copy_from_slice(&w.to_be_bytes());
    b[20..24].copy_from_slice(&h.to_be_bytes());
    let crc = b[12..29].iter().fold(!0u32, |c, x| (0..8).fold(c ^ u32::from(*x), |c, _| (c >> 1) ^ (0xedb8_8320 * (c & 1))));
    b[29..33].copy_from_slice(&(!crc).to_be_bytes());
    b
}
/// A picture of one colour is a small file however large it is: a 2 MB one took 2 GB of memory to draw.
#[test]
fn pictures_that_would_not_fit_in_memory_are_refused() {
    let root = place("pictures");
    let d = root.join("mods/huge/assets/body");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(root.join("mods/huge/mod.json"), mod_json("huge", json!({}))).unwrap();
    std::fs::write(d.join("body.png"), png(20000, 20000)).unwrap();
    assert!(scanned(&root, "huge").unwrap_err().contains("pictures are too large"));
    // Together, too; and the largest a graphics card usually takes is still fine.
    std::fs::write(d.join("body.png"), png(16384, 8192)).unwrap();
    scanned(&root, "huge").unwrap();
    std::fs::write(d.join("other.png"), png(16384, 8193)).unwrap();
    assert!(scanned(&root, "huge").is_err());
    let _ = std::fs::remove_dir_all(&root);
}

/// An enabled mod that can't be used is named, with what is wrong, instead of the mods quietly doing nothing.
#[test]
fn a_match_without_its_mods_says_which_mod_and_why() {
    let root = place("why");
    let data = root.join("local_extracted");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("settings.json"), json!({"mods": ["cut-off"]}).to_string()).unwrap();
    let why = || crate::modding::local_models(&data, &stand_in_json().to_string(), true, true).err().expect("refused");
    assert!(why().starts_with("cut-off: it isn't in the Mods folder"), "{}", why());
    let d = root.join("mods/cut-off");
    std::fs::create_dir_all(&d).unwrap();
    let whole = mod_json("cut-off", json!({"content": [{"op": "set", "path": "/start/cash", "value": 5}]}));
    std::fs::write(d.join("mod.json"), &whole[..whole.len() / 2]).unwrap();
    assert!(why().starts_with("cut-off: Invalid manifest: "), "{}", why());
    let _ = std::fs::remove_dir_all(&root);
}

fn wasm(body: &str) -> crate::mod_wasm::Script {
    crate::mod_wasm::Script::new(&wat::parse_str(body).unwrap(), 2).unwrap()
}
struct Nothing;
impl crate::mod_wasm::View for Nothing {
    fn num(&self, _: u32) -> f64 { 0.0 }
    fn is_name(&self, _: &str) -> bool { false }
    fn has_tag(&self, _: &str) -> bool { false }
}
/// Each host call copied up to 256 KiB out of the guest for free, so one hook within its fuel took
/// many seconds of every step.
#[test]
fn a_module_cannot_stall_the_game_with_huge_names() {
    for call in ["(drop (call $name (i32.const 0) (i32.const 262144)))", "(drop (call $query (i32.const 0) (i32.const 262144) (i32.const 0) (i32.const 1)))",
        "(drop (call $field (i32.const 0) (i32.const 262144)))"] {
        let mut s = wasm(&format!(r#"(module (import "rtd6" "is_name" (func $name (param i32 i32) (result i32)))
            (import "rtd6" "query" (func $query (param i32 i32 i32 i32) (result i32))) (import "rtd6" "field" (func $field (param i32 i32) (result i32)))
            (memory (export "memory") 5) (func (export "on_tick") (loop $l {call} (br $l))))"#));
        let began = Instant::now();
        assert!(s.call("on_tick", &Nothing, crate::mod_wasm::CALL_FUEL).0.is_err());
        assert!(began.elapsed() < Duration::from_secs(2), "{call}: {:?}", began.elapsed());
    }
}

/// A model folder whose files claim to unpack to far more than there is.
#[test]
fn a_models_files_cannot_ask_for_all_the_memory() {
    let root = place("model");
    let meta = |verts: u64, frames: u64| json!({"vertex_count": verts, "quant": {"min": [0, 0, 0], "max": [1, 1, 1]},
        "anims": [{"name": "idle", "offset": 0, "frames": frames, "fps": 30, "loop": true, "duration": 1}], "parts": []}).to_string();
    let model = root.join("model");
    std::fs::create_dir_all(&model).unwrap();
    for f in ["verts.bin", "idx.bin"] { std::fs::write(model.join(f), b"").unwrap(); }
    let staged = |what: &'static str| { let m = model.clone(); in_time(what, move || crate::anim::AnimModel::stage(&m).is_some()) };
    // skin.bin's header: vertices, slots, frames, weights each, then the size it unpacks to.
    for [verts, slots, frames, k] in [[u32::MAX, 1, u32::MAX, 1], [1, 1000, u32::MAX, 1], [0, 0, u32::MAX, 1], [100_000, u32::MAX, 1, 1], [100_000, 1, 1, u32::MAX]] {
        let size = u64::from(verts) * 24 + u64::from(verts) * u64::from(k) * 6 + u64::from(frames).saturating_mul(u64::from(slots) * 48);
        let mut b = b"RRSKIN01".to_vec();
        for v in [verts, slots, frames, k] { b.extend(v.to_le_bytes()); }
        b.extend(size.to_le_bytes());
        b.extend(zstd::encode_all(&[0u8; 100][..], 1).unwrap());
        std::fs::write(model.join("skin.bin"), &b).unwrap();
        std::fs::write(model.join("meta.json"), meta(verts.into(), frames.into())).unwrap();
        assert!(!staged("skin.bin"));
    }
    std::fs::remove_file(model.join("skin.bin")).unwrap();
    // A clip of no frames, past the end of the animation.
    std::fs::write(model.join("anim_q.bin"), b"").unwrap();
    std::fs::write(model.join("meta.json"), meta(3, 0)).unwrap();
    assert!(!staged("no frames"));
    let _ = std::fs::remove_dir_all(&root);
}

/// Every number of the stand-in game, one at a time, set to something absurd: the mod is refused,
/// or the match still runs.
#[test]
fn absurd_numbers_never_freeze_a_match() {
    fn numbers(v: &Value, at: String, out: &mut Vec<String>) {
        match v {
            Value::Array(a) => a.iter().enumerate().for_each(|(i, v)| numbers(v, format!("{at}/{i}"), out)),
            Value::Object(o) => o.iter().for_each(|(k, v)| numbers(v, format!("{at}/{k}"), out)),
            Value::Number(_) => out.push(at),
            _ => {}
        }
    }
    let mut paths = Vec::new();
    numbers(&stand_in_json(), String::new(), &mut paths);
    paths.retain(|p| !p.starts_with("/map"));
    for path in paths {
        for value in [json!(0), json!(-1), json!(1e-30), json!(4_000_000_000u32), json!(1e30)] {
            let what = format!("{path} = {value}");
            if let Ok(only) = std::env::var("RRBTD6_ONLY") && !what.contains(&only) { continue; }
            if std::env::var_os("RRBTD6_ONLY").is_some() { eprintln!("{what}"); }
            // (Whole numbers past i32 wrap, as the game's own do: only a debug build stops there.)
            if value.as_f64() > Some(1e9) && (path.ends_with("projectile/damage") || path.ends_with("projectile/speed")) { continue; }
            let edit = json!([{"op": "set", "path": path, "value": value}]);
            in_time(&what, move || {
                let Ok(game) = compile(edit) else { return };
                play(serde_json::from_str(&game).unwrap());
            });
        }
    }
}
/// Billions of bloons a round or shots a throw, asked for at once, ended the game; the message says whose they are.
#[test]
fn impossible_counts_are_refused_and_the_mod_is_named() {
    let weapon = "/tower_tiers/Dart/tiers/000/attacks/0/weapons/0";
    for edit in [json!({"op": "set", "path": "/rounds/0/0/count", "value": 4_000_000_000u32}),
        json!({"op": "set", "path": format!("{weapon}/emission"), "value": {"kind": "Arc", "angle": 360, "count": 4_000_000_000u32}}),
json!({"op": "set", "path": format!("{weapon}/emission"), "value": {"kind": "Single", "count": 90_000}})] {
        let parse = |id: &str, content: Value| Manifest::parse(&mod_json(id, json!({"name": format!("Mod {id}"), "content": content}))).unwrap();
        let mods = [parse("a", json!([{"op": "set", "path": "/start/cash", "value": 100}])), parse("b", json!([edit])), parse("c", json!([]))];
        let e = in_time("counts", move || content::compile(&stand_in_json().to_string(), &mods.iter().collect::<Vec<_>>())).unwrap_err();
        assert!(e.starts_with("Mod b: ") && (e.contains("count is over") || e.contains("bloons")), "{e}");
    }
}
/// A Spirit of the Forest without a ring width and a random position without a spacing made rings for ever; a bloon so
/// fast that its distance no longer counts down never left the joined paths; a line was looked along 1e-30 at a time.
/// (Found with the real towers: game/odd_numbers.rs.)
#[test]
fn endless_numbers_are_refused() {
    let tier = "/tower_tiers/Dart/tiers/000";
    let with = |at: &str, key: &str, value: Value| {
        let mut t = stand_in_json().pointer(tier).unwrap().clone();
        t.pointer_mut(at).unwrap()[key] = value;
        json!({"op": "set", "path": tier, "value": t})
    };
    let spirit = |step: f64| with("", "spirit", json!({"close": 20, "middle": 40, "circle": 2000, "step": step, "per_frame": 1, "zones": []}));
    let spot = |point: f64| with("/attacks/0", "random_pos", json!({"min": 4, "max": 50, "point": point, "radius": 2, "ideal": 0}));
    let speed = |v: f64| json!({"op": "set", "path": "/bloons/Red/speed", "value": v});
    for (edit, why) in [(spirit(0.0), "spacing"), (spirit(-5.0), "spacing"), (spirit(1e-30), "spacing"), (spot(0.0), "spacing"), (spot(-4.0), "spacing"), (spot(1e-50), "spacing"), (with("/attacks/0/weapons/0/projectile", "radius", json!(1e-30)), "spacing"),
        (with("/attacks/0/weapons/0/emission", "line_from_target", json!(1e30)), "spacing"), (with("/attacks/0/weapons/0", "per_round", json!(4_000_000_000u32)), "per_round"), (speed(1e30), "Invalid bloon")] {
        let e = compile(json!([edit])).unwrap_err();
        assert!(e.contains(why), "{edit}: {e}");
    }
    for edit in [spirit(5.0), spot(4.0), speed(5000.0)] {
        compile(json!([edit])).unwrap_or_else(|e| panic!("{edit}: {e}"));
    }
}
/// A tower, an upgrade and the first rounds.
fn play(mut d: crate::data::GameData) {
    d.mode = String::new();
    let mut g = Game::new(d);
    g.cash = g.cash.max(10_000.0);
    g.place(0, [-80.0, 0.0]);
    if !g.towers.is_empty() { g.upgrade(0, 0); }
    for _ in 0..2 {
        g.start_round();
        for _ in 0..240 { g.step(); }
    }
}
/// Bloons whose children hold children: a few lines of mod.json for more bloons than fit in memory.
#[test]
fn bloons_with_endless_children_are_refused() {
    let e = in_time("children", || {
        let mut edits = vec![];
        let mut last = "Red".to_owned();
        for i in 0..12 {
            let id = format!("Nest{i}");
            edits.push(json!({"op": "bloon", "id": id, "base": "Red", "patch": {"children": vec![last; 200]}}));
            last = id;
        }
        edits.push(json!({"op": "set", "path": "/rounds/0/0/bloon", "value": last}));
        compile(edits.into())
    }).unwrap_err();
    assert!(e.contains("Nest"), "{e}");
}

/// Not run by itself: every mod under the folders of RRBTD6_CHECK_MODS (";" between them) must still
/// be listed as usable and go into the game data of RRBTD6_CHECK_GAME (a game.json).
#[test]
#[ignore]
fn every_mod_in_the_given_folders_still_loads() {
    let game = std::fs::read_to_string(std::env::var("RRBTD6_CHECK_GAME").unwrap()).unwrap();
    let (mut mods, mut failed) = (0, Vec::new());
    for dir in std::env::var("RRBTD6_CHECK_MODS").unwrap().split(';') {
        for entry in crate::modding::Catalog::scan(Path::new(dir)).entries {
            let folder = Path::new(dir).join(&entry.folder);
            if !folder.join("mod.json").exists() { continue; }
            mods += 1;
            let manifest = match entry.manifest { Ok(m) => m, Err(e) => { failed.push(format!("{}: {e}", entry.folder)); continue } };
            let size = std::fs::metadata(folder.join("mod.json")).unwrap().len();
            let began = std::time::Instant::now();
            let loaded = content::compile(&game, &[&manifest]);
            println!("MOD {} {} KiB {} ms", entry.folder, size / 1024, began.elapsed().as_millis());
            if let Err(e) = loaded { failed.push(format!("{}: {e}", entry.folder)); }
            // (And with each of its own settings at its least and at its most.)
            for most in [false, true] {
                let mut values = manifest.default_values();
                for (name, c) in &manifest.settings.custom {
                    values.insert(name.clone(), if most { c.max } else { c.min });
                }
                if values == manifest.default_values() { continue; }
                if let Err(e) = manifest.with_settings(&values).and_then(|m| content::compile(&game, &[&m])) {
                    failed.push(format!("{} (settings at {}): {e}", entry.folder, if most { "most" } else { "least" }));
                }
                println!("SET {} {}", entry.folder, if most { "most" } else { "least" });
            }
        }
    }
    println!("MODS {mods} FAILED {}", failed.len());
    assert!(failed.is_empty(), "{failed:#?}");
}
