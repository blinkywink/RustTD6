//! Saves that RustTD6 0.876 wrote (format 2), loaded as Continue loads them.
use crate::game::Game;
use crate::saved_games::*;
use std::path::{Path, PathBuf};

/// The match Continue starts for `s` (main.rs: FrontAction::Continue / ContinueCustom, then the loading map section).
fn fresh(root: &Path, s: &Save) -> Game {
    let rules = s.custom.as_ref().map(|c| (c.mode.clone(), c.rules.clone(), c.mods.clone()));
    let plain = s.mode == "CHIMPS" || rules.as_ref().is_some_and(|r| r.1.disable_mk);
    let text = std::fs::read_to_string(root.join(if plain { "game/game.json" } else { "game/game_mk_all.json" })).unwrap();
    let map = s.custom.as_ref().map_or(&s.map, |c| &c.map);
    let mut d = crate::solo_data(root, &text, s.hero.as_deref(), map, rules.as_ref(), s.custom.is_some(), Some(&Default::default()));
    d.mode = s.mode.clone();
    d.challenge = rules.as_ref().map(|r| r.1.clone());
    assert!(d.map_error.is_none(), "{:?}", d.map_error);
    let mut g = Game::new(d);
    crate::solo_rules(&mut g, rules.as_ref());
    g
}
fn differences(s: &Save, t: &Save) -> Vec<String> {
    let mut out = Vec::new();
    for (k, a, b) in [
        ("round", s.round.to_string(), t.round.to_string()),
        ("lives", s.health.to_string(), t.health.to_string()),
        ("cash", s.cash.to_string(), t.cash.to_string()),
        ("towers", s.towers.len().to_string(), t.towers.len().to_string()),
        ("subs", s.subs.iter().map(|x| format!("{}<{}", x.name, x.parent)).collect::<Vec<_>>().join(","), t.subs.iter().map(|x| format!("{}<{}", x.name, x.parent)).collect::<Vec<_>>().join(",")),
        ("rest", format!("{} {} {} {} {:?} {}", s.shield, s.debt, s.freeplay, s.freeplay_seed, s.removeables_sold, s.mode), format!("{} {} {} {} {:?} {}", t.shield, t.debt, t.freeplay, t.freeplay_seed, t.removeables_sold, t.mode)),
    ] {
        if a != b {
            out.push(format!("{k}: {a} -> {b}"));
        }
    }
    for a in &s.towers {
        let Some(b) = t.towers.iter().find(|b| b.id == a.id) else { out.push(format!("{} {} gone", a.kind, a.id)); continue };
        let line = |x: &TowerSave| format!("{} {:?} {:?} target {} {} {} worth {} bank {} point {:?} camo {} pops {} dmg {} xp {} cd {:?} sub {} rot {:?}", x.kind, x.tiers, x.position, x.target, x.left_target, x.left_hand, x.worth, x.bank, x.point, x.camo_prio, x.pops, x.damage, x.hero_xp, x.cooldowns, x.submerged, x.rotation);
        if line(a) != line(b) {
            out.push(format!("{} => {}", line(a), line(b)));
        }
    }
    out
}
/// Plays on until two more rounds are won; what it saves then loads too.
fn two_rounds_on(root: &Path, s: &Save, g: &mut Game) -> Result<String, String> {
    let (from, popped) = (g.round, g.popped);
    g.start_round();
    let mut last = None;
    for _ in 0..40000 {
        let r = g.round;
        g.step();
        if g.round != r && saves_now_as(g, s.custom.is_some()) {
            let mut t = snapshot(g, &s.map, &s.mode, s.hero.as_deref(), "fp");
            t.custom = s.custom.clone();
            last = Some(t);
        }
        if g.round >= from + 2 || g.game_over {
            break;
        }
        if !g.round_active {
            g.start_round();
        }
    }
    if g.round < from + 2 {
        return Err(format!("stuck or lost at round {} from {from}, lives {}", g.round, g.lives));
    }
    let again = parse(&serde_json::to_vec(&last.ok_or("no save")?).unwrap()).map_err(|e| e.to_string())?;
    restore(&mut fresh(root, &again), &again)?;
    Ok(format!("popped {} lives {}", g.popped - popped, g.lives))
}
/// RRBTD6_OLD_ROOT: a folder with game/ and maps/; RRBTD6_OLD_OUT: the folder of saves.
#[test]
#[ignore = "needs saves another version wrote (RRBTD6_OLD_OUT)"]
fn old_versions_saves_load() {
    let root = PathBuf::from(std::env::var("RRBTD6_OLD_ROOT").unwrap());
    let mut files: Vec<_> = std::fs::read_dir(std::env::var("RRBTD6_OLD_OUT").unwrap()).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    files.sort();
    let mut bad = 0;
    for f in &files {
        let name = f.file_stem().unwrap().to_string_lossy().into_owned();
        let done = std::panic::catch_unwind(|| -> Result<(Vec<String>, String), String> {
            let bytes = std::fs::read(f).unwrap();
            let raw: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            let s = parse(&bytes).map_err(|e| format!("refused: {e}"))?;
            let mut g = fresh(&root, &s);
            restore(&mut g, &s).map_err(|e| format!("not restored: {e}"))?;
            g.loaded_save = true;
            let mut diff = vec![format!("format {} of {}", raw["format"], raw["version"])];
            diff.extend(differences(&s, &snapshot(&g, &s.map, &s.mode, s.hero.as_deref(), "fp")));
            Ok((diff, two_rounds_on(&root, &s, &mut g)?))
        });
        match done {
            Ok(Ok((diff, on))) => eprintln!("LOADED {name}: {on}; {}", diff.join("\n      ")),
            Ok(Err(e)) => { bad += 1; eprintln!("FAILED {name}: {e}"); }
            Err(_) => { bad += 1; eprintln!("PANIC {name}"); }
        }
    }
    assert!(!files.is_empty() && bad == 0, "{bad} of {} saves", files.len());
}

/// Five matches 0.876 wrote (its own code, tag v0.876), each loaded and played on. "beasts" and "air" have an endless timer as null,
/// which 0.876 itself couldn't read again.
#[test]
#[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
fn saves_0876_wrote_load_and_play_on() {
    for (name, text) in [
        ("mixed", include_str!("old_saves/v0876_mixed.json")),
        ("paragon", include_str!("old_saves/v0876_paragon.json")),
        ("beasts", include_str!("old_saves/v0876_beasts.json")),
        ("druids", include_str!("old_saves/v0876_druids.json")),
        ("air", include_str!("old_saves/v0876_air.json")),
    ] {
        let s = parse(text.as_bytes()).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!((s.format, s.version.as_str()), (FORMAT, "0.876"), "{name}");
        let mut g = crate::game::tests_support::game();
        restore(&mut g, &s).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!((g.round, g.lives, g.cash), (s.round, s.health, s.cash), "{name}");
        for t in &s.towers {
            let n = g.towers.iter().find(|n| n.id == t.id).unwrap_or_else(|| panic!("{name}: {} {}", t.kind, t.id));
            assert_eq!((&g.tower_defs[n.def].0, n.tiers, crate::coop_game::target_code(n.target), n.invested), (&t.kind, t.tiers, t.target, t.worth), "{name}");
        }
        let (round, popped) = (g.round, g.popped);
        g.start_round();
        for _ in 0..20000 {
            g.step();
            if g.round > round {
                break;
            }
        }
        let count = |f: &dyn Fn(&crate::game::Tower) -> bool| g.towers.iter().filter(|t| f(t)).count();
        eprintln!("{name}: paragons {} with vines {} beasts {} merges {}", count(&|t| t.paragon.is_some()), count(&|t| t.spirit_v.is_some()), count(&|t| t.sub.as_ref().is_some_and(|s| s.pet)), g.merges.len());
        assert!(g.round > round && g.popped > popped, "{name} plays on");
        if name == "druids" {
            assert_eq!(count(&|t| t.spirit_v.is_some()), 1, "the vines grow again");
        }
    }
}
