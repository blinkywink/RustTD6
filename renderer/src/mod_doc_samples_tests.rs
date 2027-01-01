//! Every Rhai, JSON and GLSL sample on the mod docs pages (`website/public/docs`) and in
//! `mods/README.md`, loaded and run by the game's own code, so a sample a modder copies works. (The
//! Python samples have tools/tests/test_docs_python_samples.py, the Rust ones
//! tools/check_doc_snippets.py.) A small made-up game stands in for BTD6's data.
use super::*;
use crate::modding::{Manifest, content};
use std::path::{Path, PathBuf};

struct Sample { place: String, lang: String, text: String }

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("..") }
fn plain(html: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in html.chars() {
        match c { '<' => tag = true, '>' if tag => tag = false, c if !tag => out.push(c), _ => {} }
    }
    out.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#x27;", "'").replace("&amp;", "&")
}
/// The website doesn't change until 1.0: the samples on it known not to work, by page (each is fixed in
/// commit 6b5e1454). From 1.0 on none is let off.
const KNOWN: [(&str, &str); 4] = [
    ("content", r#"{"op": "crosspath", "tower": "quickstart.dart", "high": 2}"#),
    ("entities", "this.enabled = !this.enabled;"),
    ("manifest", r#"{{ "fileMatch":"#),
    ("versus", "this.loser != () && !this.ended"),
];
fn known(page: &str, text: &str) -> bool {
    include_str!("../../VERSION").trim().starts_with("0.") && KNOWN.iter().any(|(p, t)| *p == page && text.contains(t))
}
/// The samples in `langs`, in page order.
fn samples(langs: &[&str]) -> Vec<Sample> {
    let mut out = Vec::new();
    let mut pages: Vec<_> = std::fs::read_dir(root().join("website/public/docs")).unwrap().flatten().map(|e| e.path().join("index.html")).filter(|p| p.is_file()).collect();
    pages.sort();
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        let name = page.parent().unwrap().file_name().unwrap().to_string_lossy().into_owned();
        for part in text.split("<pre class=\"code\" data-lang=\"").skip(1) {
            let lang = part.split('"').next().unwrap().to_owned();
            let body = &part[part.find('>').unwrap() + 1..part.find("</pre>").unwrap()];
            let text = plain(body);
            if known(&name, &text) { continue; }
            out.push(Sample { place: format!("docs/{name} ({lang} sample {})", out.len()), lang, text });
        }
    }
    let readme = std::fs::read_to_string(root().join("mods/README.md")).unwrap().replace("\r\n", "\n");
    let mut line = 1;
    for (k, part) in readme.split("```").enumerate() {
        if k % 2 == 1 && let Some((lang, body)) = part.split_once('\n') {
            // (The README marks its Rhai as javascript, which GitHub can colour.)
            let lang = if lang == "javascript" { "rhai" } else { lang };
            out.push(Sample { place: format!("mods/README.md:{line} ({lang})"), lang: lang.into(), text: body.into() });
        }
        line += part.matches('\n').count();
    }
    out.retain(|s| langs.contains(&s.lang.as_str()));
    out
}

/// The made-up game of the example mods' tests, with the other names the samples use.
fn data() -> Value {
    let mut d = crate::mod_json_examples_tests::stand_in();
    d["bloons"]["Pink"] = d["bloons"]["Red"].clone();
    d["bloons"]["Lead"] = d["bloons"]["Red"].clone();
    for t in ["BananaFarm", "MonkeyVillage"] {
        d["towers"][t] = d["towers"]["DartMonkey"].clone();
        d["tower_tiers"][t] = d["tower_tiers"]["DartMonkey"].clone();
    }
    d["start"]["cash"] = json!(100000);
    d["power_projectiles"] = json!({"RoadSpikes": d["tower_tiers"]["DartMonkey"]["tiers"]["000"]["attacks"][0]["weapons"][0]["projectile"]});
    // Two short lanes, for the versus samples.
    let lane = |name: &str, y: f64| json!({"name": name, "active": true, "points": [[-60.0, y], [60.0, y]]});
    d["map"] = json!({"areas": [], "path": [[-60.0, 0.0], [60.0, 0.0]], "paths": [lane("a", 0.0), lane("b", 60.0)]});
    d
}
/// `data` with what the content samples edit: whole upgrade trees, a hero, and a projectile's explosion.
fn full_data() -> Value {
    let mut d = data();
    d["bloons"]["Red"]["isCamo"] = json!(false);
    d["tower_tiers"]["DartMonkey"]["tiers"]["000"]["attacks"][0]["weapons"][0]["projectile"]["display"] = Value::Null;
    let tier = d["tower_tiers"]["DartMonkey"]["tiers"]["000"].clone();
    let shop = d["shop"][0].clone();
    let mut tiers = serde_json::Map::new();
    for key in (0..216).map(|k| [k / 36, k / 6 % 6, k % 6]) {
        // (As the game's crosspaths: two paths at most, one of them up to tier 2.)
        let mut high = key; high.sort();
        if high[0] == 0 && high[1] <= 2 { tiers.insert(key.map(|t| t.to_string()).concat(), tier.clone()); }
    }
    let upgrades: Vec<Value> = (0..15).map(|k| json!({"name": format!("Upgrade {k}"), "cost": 100, "path": k / 5, "tier": k % 5})).collect();
    for t in ["DartMonkey", "BombShooter", "BeastHandler", "SniperMonkey", "BananaFarm"] {
        d["towers"][t] = d["towers"]["DartMonkey"].clone();
        d["tower_tiers"][t] = json!({"tiers": tiers, "upgrades": upgrades});
    }
    d["tower_tiers"]["BombShooter"]["tiers"]["000"]["attacks"][0]["weapons"][0]["projectile"]["on_contact"] = json!([{"emission": {"kind": "Single"}, "projectile": tier["attacks"][0]["weapons"][0]["projectile"]}]);
    for t in ["SniperMonkey", "BananaFarm", "BombShooter", "BeastHandler"] {
        let mut item = shop.clone();
        item["id"] = json!(t);
        d["shop"].as_array_mut().unwrap().push(item);
    }
    let mut hero = shop;
    hero["id"] = json!("Quincy"); hero["hero"] = json!(true);
    d["heroes"] = json!([hero]);
    d["towers"]["Quincy"] = d["towers"]["DartMonkey"].clone();
    let abilities = json!([{"name": "Rapid Shot", "cooldown": 60.0}, {"name": "Storm of Arrows", "cooldown": 60.0}]);
    let mut level = tier;
    level["abilities"] = abilities;
    d["tower_tiers"]["Quincy"] = json!({
        "tiers": (1..=20).map(|l| (format!("{l}00"), level.clone())).collect::<serde_json::Map<_, _>>(),
        "upgrades": (2..=20).map(|l| json!({"name": format!("Level {l}"), "cost": 0, "path": 0, "tier": l - 1})).collect::<Vec<_>>(),
        "hero": {"xp_scale": 1.0, "cost_per_xp": 1.0, "levels": (2..=20).map(|l| json!({"level": l, "name": format!("Level {l}"), "xp": 100 * l})).collect::<Vec<_>>()}});
    d
}
/// The text of each `#{op: ...}` map at the start of the lines of `text`.
fn commands(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("#{op:") {
        let mut depth = 0;
        let end = rest[at..].char_indices().find(|(_, c)| {
            if *c == '{' { depth += 1 } else if *c == '}' { depth -= 1 }
            *c == '}' && depth == 0
        }).unwrap().0 + at + 1;
        out.push(rest[at..end].to_owned());
        rest = &rest[end..];
    }
    out
}
/// A whole script out of a sample: a list of commands or a lone statement goes in a callback.
fn script(text: &str) -> String {
    const VARS: &str = "let b = query_bloons(0, 1)[0]; let t = query_towers(0, 1)[0]; let p = #{id: 1}; let id = t.id; let x = 0.0; let y = 0.0; \
        let node = #{name: \"Panel\", active: true, children: []};";
    let mut text = text.to_owned();
    // (`listen` names a hook of the same script.)
    if !text.contains("fn before_fire(") && text.contains("listen") { text.push_str("\nfn before_fire(ctx) { #{} }"); }
    if text.contains("this.panel()") { text.push_str("\nfn panel() { #{name: \"Panel\", active: true, children: []} }"); }
    let (loose, functions) = match text.find("\nfn ").filter(|_| !text.trim_start().starts_with("fn ") && !text.trim_start().starts_with("//")) {
        Some(at) => text.split_at(at),
        None if text.contains("fn ") => ("", text.as_str()),
        None => (text.as_str(), ""),
    };
    let list = commands(loose);
    if !list.is_empty() { format!("fn on_doc(ctx) {{ {VARS} [{}] }}\n{functions}", list.join(",\n")) }
    else if !loose.trim().is_empty() { format!("fn on_doc(ctx) {{ {VARS} {loose}\n [] }}\n{functions}") }
    else { text }
}
/// Plays a short match with the script: every callback it has is called with the event the game gives it.
fn play(source: &str) -> Result<(), String> {
    STOPPED.with(|s| s.borrow_mut().clear());
    let def = Definition { present: Present::default(), api: 2, id: "doc:main".into(), source: source.into(), tick_interval: 1, module: String::new(), digest: String::new(), bytes: Default::default() };
    def.validate()?;
    let functions: Vec<String> = engine().compile(source).unwrap().iter_functions().filter(|f| f.params.len() == 1).map(|f| f.name.to_owned()).collect();
    let mut g = Game::new(serde_json::from_value(data()).unwrap());
    g.freeplay_seed = 1;
    g.sandbox_spawn_on("Red", false, false, false, 1, 0.0, None);
    g.step();
    assert!(g.place(0, [0.0, 20.0]) && !g.bloons.is_empty(), "the made-up game has a tower and a bloon");
    g.mod_runtime = Runtime::new(vec![def]);
    g.mod_input_claims.moves = vec!["doc".into()];
    let ok = |g: &Game, event: &str| {
        let said = STOPPED.with(|s| std::mem::take(&mut *s.borrow_mut()));
        if said.is_empty() && !g.mod_runtime.scripts[0].disabled { Ok(()) } else { Err(format!("{event}: {said:?}")) }
    };
    g.mod_event("on_new_game", None);
    g.mod_event("on_match_start", None);
    g.mod_event("on_round_start", None);
    ok(&g, "the start")?;
    // The player's own acts: keys, clicks, a map pick, the widgets' buttons.
    for key in ["C", "C", "B"] {
        let (code, action) = (crate::mod_input::key_code(key).unwrap(), crate::mod_input::DOWN);
        g.mod_input(0, &[rrbtd6_coop::InputEvent::Move { spot: rrbtd6_coop::Spot { at: [0.0, 0.0], over_map: true, screen: [400.0, 300.0] }, delta: [0.0, 0.0] }, rrbtd6_coop::InputEvent::Key { code, action, mods: 0 }], 0, None, &[]);
    }
    ok(&g, "input")?;
    g.mod_map_pick("doc:main", "place_portal", [0.0, 0.0]);
    ok(&g, "on_map_pick")?;
    for f in functions.iter().filter(|f| !matches!(f.as_str(), "on_query" | "on_timer" | "on_message" | "on_map_pick" | "on_player_left") && !crate::mod_events::v2_only(f) && !f.starts_with("before_")) {
        // (Twice: a toggle goes on and off again.)
        for _ in 0..2 {
            if g.bloons.is_empty() { g.sandbox_spawn_on("Red", false, false, false, 1, 0.0, None); g.step(); }
            g.mod_event(f, Some("doc:main"));
            ok(&g, f)?;
        }
    }
    let bloon = 0;
    let tower = crate::mod_entities::tower(&g, 0);
    if g.bloons.is_empty() { g.sandbox_spawn_on("Red", false, false, false, 1, 0.0, None); g.step(); }
    ok(&g, "a step")?;
    for _ in 0..2 {
        let (owner, id) = (g.towers[0].id, g.bloons[bloon].id);
        for (event, payload) in [
            ("before_place", Payload::json(json!({"tower": "DartMonkey", "position": [0.0, 0.0], "cost": 200.0, "player": 0}))),
            ("before_upgrade", Payload::json(json!({"tower": tower, "path": 0, "cost": 100.0, "paragon": false, "player": 0}))),
            ("before_sell", Payload::json(tower.clone())),
            ("before_fire", Payload::Fire { owner, position: [0.0, 0.0], direction: 0.0, count: 1, damage: 1.0, speed: 100.0, pierce: 1.0, tiers: [0; 3], target: id }),
            ("before_damage", Payload::Damage { bloon, damage: 1 }),
            ("on_hit", Payload::Hit { bloon, damage: 1, status_only: false }),
            ("before_leak", Payload::Leak { bloon, lives: 20.0 }),
        ] {
            g.mod_intercept(event, payload);
            ok(&g, event)?;
        }
    }
    // Bloons come, are hit, pop and leak; timers and ticks run; the match goes on.
    for name in ["Red", "Blue", "Lead", "Pink"] { g.sandbox_spawn_on(name, false, false, false, 5, 0.2, None); }
    for _ in 0..500 { g.step(); }
    ok(&g, "the match")?;
    // (Last: a versus sample ends the match then.)
    if functions.iter().any(|f| f == "on_player_left") { g.mod_event_player("on_player_left", None, 1.0, || json!({"player": 1, "players": [0]})); ok(&g, "on_player_left")?; }
    for f in functions.iter().filter(|f| !f.starts_with("before_") && *f != "on_hit") {
        if g.mod_runtime.calls_of("doc:main", f) == 0 { return Err(format!("{f} was never called")); }
    }
    Ok(())
}

#[test]
fn every_rhai_sample_runs() {
    let all = samples(&["rhai"]);
    assert!(all.len() > 30, "{} samples found", all.len());
    let bad: Vec<String> = all.iter().filter(|s| !s.text.contains("fn on_frame("))
        .filter_map(|s| { let source = script(&s.text); play(&source).err().map(|e| format!("{}: {e}\n{source}", s.place)) }).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n\n"));
}

/// The presentation module's sample: every frame of a match, beside a sim script.
#[test]
fn the_presentation_sample_runs() {
    let all = samples(&["rhai"]);
    let frames: Vec<_> = all.iter().filter(|s| s.text.contains("fn on_frame(")).collect();
    assert!(!frames.is_empty());
    for s in frames {
        let present = Present { module: "assets/scripts/doc.present.rhai".into(), digest: String::new(), bytes: std::sync::Arc::new(s.text.clone().into_bytes()) };
        let def = Definition { present, api: 2, id: "doc:main".into(), source: "fn on_message(ctx) { this.got = ctx.event.data; [] }".into(), tick_interval: 1, module: String::new(), digest: String::new(), bytes: Default::default() };
        let mut g = Game::new(serde_json::from_value(data()).unwrap());
        g.mod_runtime = Runtime::new(vec![def]);
        let mut layer = crate::mod_present::Layer::default();
        layer.sync(&g.mod_runtime);
        g.sandbox_spawn_on("Red", false, false, false, 1, 0.0, None);
        for k in 0..60 {
            g.step();
            layer.pull(&mut g.mod_runtime);
            // (Key 3 is held half of the time.)
            layer.frame(&g, &crate::mod_present::Input { slot: 0, dt: 1.0 / 60.0, now: 1.0 + k as f64 / 60.0, look: None, keys: if k % 2 == 0 { !0 } else { 0 }, sps: 60.0, screen: [800.0, 600.0] });
            assert!(layer.active(), "{}: stopped in frame {k}", s.place);
        }
    }
}

/// Each JSON sample is what the page says it is: content edits, a part of `mod.json`, a whole one, or
/// an editor's settings file. Edits are compiled onto the made-up game in page order, as a reader
/// builds on the sample above.
#[test]
fn every_json_sample_is_accepted() {
    let all = samples(&["json"]);
    assert!(all.len() > 20, "{} samples found", all.len());
    let mut bad = Vec::new();
    let mut page = String::new();
    let mut edits: Vec<Value> = Vec::new();
    let whole = json!({"api_version": 2, "id": "my-mod", "name": "My mod", "version": "1.0.0"});
    let mut parts_so_far = whole.clone();
    for s in &all {
        let name = s.place.split(['(', ':']).next().unwrap().to_owned();
        if name != page {
            page = name;
            // (The hero the content page's ability edits are for: a copy the reader has made.)
            edits = vec![json!({"op": "tower", "id": "quickstart.quincy", "base": "Quincy"})];
            parts_so_far = whole.clone();
        }
        // (Stand-ins for what the page leaves to the reader.)
        let text = s.text.replace("[ ... ]", "[]");
        let result = (|| -> Result<(), String> {
            let mut manifest = whole.clone();
            if text.trim_start().starts_with('"') {
                let part: Value = serde_json::from_str(&format!("{{{text}}}")).map_err(|e| e.to_string())?;
                parts_so_far.as_object_mut().unwrap().extend(part.as_object().unwrap().clone());
                manifest = parts_so_far.clone();
            } else {
                let parts = serde_json::Deserializer::from_str(&text).into_iter::<Value>().collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
                if parts.iter().all(|p| p.get("op").is_some()) {
                    edits.extend(parts.into_iter().filter(|p| !p.to_string().contains("<node path")));
                    manifest["content"] = json!(edits);
                } else if parts[0].get("api_version").is_some() { manifest = parts[0].clone(); }
                else { return if parts[0].get("json.schemas").is_some() { Ok(()) } else { Err("what is this?".into()) }; }
            }
            let m = Manifest::parse(manifest.to_string().as_bytes())?;
            content::compile(&full_data().to_string(), &[&m]).map(|_| ())
        })();
        if let Err(e) = result { bad.push(format!("{}: {e}\n{}", s.place, s.text)); }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n\n"));
}

/// Each GLSL sample passes the checks a mod's shader does and goes into every program of its target
/// (named in the sample's first comment; else `sprites`).
#[test]
fn every_shader_sample_is_accepted() {
    use crate::mod_shaders::{DataDecl, Program, check, hooked, programs_of};
    let all = samples(&["glsl"]);
    assert!(all.len() > 6, "{} samples found", all.len());
    for s in &all {
        let target = ["particles", "map", "models", "post"].into_iter().find(|t| s.text.starts_with(&format!("// {t}:"))).unwrap_or("sprites");
        check(&s.text, "shaders/doc.glsl", target).unwrap_or_else(|e| panic!("{}: {e}", s.place));
        let data = [DataDecl { name: "glow".into(), size: vec![256, 1], filter: None }];
        for (k, p) in programs_of(target).iter().enumerate() {
            for blend in 0..2 {
                let extra = if s.text.contains("Glow") { crate::mod_shaders::data_prelude(&data, &["Glow".into()]) } else { String::new() };
                let defines = match target { "sprites" => vec![("RTD6_ADDITIVE", blend)], "particles" => vec![("RTD6_BLEND", blend), ("RTD6_PARTICLE_ADD", k as i32), ("RTD6_PARTICLE_MESH", 0)], _ => vec![] };
                let made = hooked(&Program { target, vs: &p.vs, fs: &p.fs, defines, world: target != "models", extra }, &s.text);
                assert!(made.is_ok(), "{}: {}", s.place, made.unwrap_err());
            }
        }
    }
}
