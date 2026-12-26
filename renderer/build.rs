//! Links our app icon (assets/icon/icon.res, made by tools/assets/make_icon.py) into the EXE on
//! Windows MSVC builds; elsewhere the window icon alone (main.rs) carries it.

/// What a co-op state's bytes look like (saved_state.rs): a hash of every type with `derive(Snap)`, its
/// fields in order. Two builds that would read each other's states wrongly differ in it.
/// And a hash of the whole code (coop_play.rs prints it: a test match must not mix two builds).
fn state_layout() -> (String, String) {
    fn files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() { files(&p, out) } else if p.extension().is_some_and(|x| x == "rs") { out.push(p) }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut all = Vec::new();
    for dir in ["renderer/src", "coop/src", "snap/src", "snap/derive/src"] {
        println!("cargo:rerun-if-changed={}", root.join(dir).display());
        files(&root.join(dir), &mut all);
    }
    let (mut types, mut code) = (Vec::new(), Vec::new());
    for p in &all {
        let text = std::fs::read_to_string(p).unwrap_or_default();
        code.push(text.replace('\r', ""));
        let lines: Vec<&str> = text.lines().map(|l| l.split("//").next().unwrap_or("").trim()).filter(|l| !l.is_empty()).collect();
        if p.components().any(|c| c.as_os_str() == "snap") && !p.ends_with("tests.rs") {
            types.push(lines.concat()); // how everything is written
        }
        for (i, l) in lines.iter().enumerate().filter(|(_, l)| l.contains("derive(") && l.contains("Snap")) {
            // Up to the end of the item: its braces close again, or a `;` before any opens.
            let (mut item, mut depth, mut opened) = (String::new(), 0i32, false);
            'item: for l in std::iter::once(&l[l.find("derive(").unwrap_or(0)..]).chain(lines[i + 1..].iter().copied()) {
                for c in l.chars().filter(|c| !c.is_whitespace()) {
                    item.push(c);
                    match c {
                        '{' => (depth, opened) = (depth + 1, true),
                        '}' => depth -= 1,
                        _ => {}
                    }
                    if (opened && depth == 0) || (!opened && c == ';') { break 'item; }
                }
            }
            types.push(item);
        }
    }
    let hash = |mut parts: Vec<String>| {
        parts.sort(); // (Not the files' order, which is the system's.)
        let hash = parts.iter().flat_map(|t| t.bytes().chain([0])).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        format!("{hash:016x}")
    };
    (hash(types), hash(code))
}

fn main() {
    // The game's version (window title, crash log): VERSION at the repository root.
    let version_file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../VERSION");
    println!("cargo:rerun-if-changed={}", version_file.display());
    let version = std::fs::read_to_string(&version_file).map(|v| v.trim().to_string()).unwrap_or_else(|_| "dev".into());
    println!("cargo:rustc-env=RRBTD6_VERSION={version}");
    let (layout, code) = state_layout();
    println!("cargo:rustc-env=RRBTD6_STATE_LAYOUT={layout}");
    println!("cargo:rustc-env=RRBTD6_CODE={code}");
    // Tests that load the extracted game data (local_extracted/game/game.json, made by setup from
    // the player's own BTD6) are #[cfg_attr(not(rrbtd6_game_data), ignore)]: a checkout without the
    // data (CI, a fresh clone) reports them as ignored instead of failing. A missing path given to
    // rerun-if-changed would rerun this script (and rebuild the crate) on every build, so only an
    // existing path is watched; after the first setup on a fresh clone, `touch renderer/build.rs`.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let game_data = root.join("local_extracted/game/game.json");
    println!("cargo::rustc-check-cfg=cfg(rrbtd6_game_data)");
    if game_data.exists() {
        println!("cargo:rerun-if-changed={}", game_data.display());
        println!("cargo:rustc-cfg=rrbtd6_game_data");
    } else if let Some(dir) = [root.join("local_extracted/game"), root.join("local_extracted")].into_iter().find(|d| d.is_dir()) {
        println!("cargo:rerun-if-changed={}", dir.display());
    }
    // The same for what setup makes beside game.json, and for the example mods
    // (tools/mod_examples/build_all.sh, which touches this file when it has built them).
    let example = |name: &str, file: &str| (format!("rrbtd6_mod=\"{name}\""), root.join("tools/mod_examples").join(name).join(file));
    let wasm = |name: &str, file: &str| example(name, &format!("target/wasm32-unknown-unknown/release/{file}.wasm"));
    println!("cargo::rustc-check-cfg=cfg(rrbtd6_ui_data)");
    println!("cargo::rustc-check-cfg=cfg(rrbtd6_models)");
    println!("cargo::rustc-check-cfg=cfg(rrbtd6_mod, values(any()))");
    println!("cargo::rustc-check-cfg=cfg(rrbtd6_mod_modules)");
    for (cfg, path) in [
        ("rrbtd6_ui_data".to_string(), root.join("local_extracted/ui/mapset.json")),
        ("rrbtd6_models".to_string(), root.join("local_extracted/models/air")),
        wasm("status-glow", "status_glow_sim"),
        wasm("leak-insurance", "leak_insurance"),
        wasm("predict-walk", "predict_walk_sim"),
        example("status-glow-rhai", "out/mod.json"),
        example("leak-insurance-rhai", "out/mod.json"),
        example("first-person", "out/mod.json"),
        example("first-person-rhai", "out/mod.json"),
        example("spike-drop", "out/mod.json"),
        example("orbit-camera", "out/mod.json"),
        example("versus-lanes", "out/mod.json"),
    ] {
        if path.exists() {
            println!("cargo:rerun-if-changed={}", path.display());
            println!("cargo:rustc-cfg={cfg}");
        }
    }
    let modules = std::fs::read_dir(root.join("tools/mod_examples")).into_iter().flatten().flatten()
        .flat_map(|m| std::fs::read_dir(m.path().join("assets/scripts")).into_iter().flatten().flatten())
        .filter(|f| f.path().extension().is_some_and(|x| x == "wasm")).count();
    if modules >= 5 {
        println!("cargo:rustc-cfg=rrbtd6_mod_modules");
    }
    let res = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icon/icon.res");
    println!("cargo:rerun-if-changed={}", res.display());
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins={}", res.display());
        // Switchable-graphics laptops: the drivers read these exports (src/platform.rs).
        println!("cargo:rustc-link-arg-bins=/EXPORT:NvOptimusEnablement");
        println!("cargo:rustc-link-arg-bins=/EXPORT:AmdPowerXpressRequestHighPerformance");
        // The main thread's stack (Windows' default 1 MiB): the game's state and the sim's deep
        // calls outgrew it ("thread 'main' has overflowed its stack" at start). 64 MiB reserved.
        println!("cargo:rustc-link-arg-bins=/STACK:67108864");
    }
}
