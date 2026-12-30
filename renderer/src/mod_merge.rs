//! Several imported BTD6 mods switched on together. BTD6 applies the packages one after another to one game model,
//! each on what the ones before it left (docs/dev/OFFICIAL_MODS.md, "Several BTD6 mods at once"), so their own
//! imports, each against the shipped values, can't just be stacked: official_mods.py `combine` applies them in the
//! Mod Manager's order and writes one mod for exactly that list to mods/.btd6_combined/<key>/ (`of.json`: its mods).
use crate::modding::{Manifest, directory};
use std::{path::Path, sync::Mutex};

/// (mod id, its import's checksum), in the order they apply.
type Of = Vec<(String, String)>;

/// The mods of `order` that are BTD6 imports (their folder has the importer's marker).
fn imported(root: &Path, order: &[&str]) -> Of {
    order.iter().filter_map(|id| {
        let marker = std::fs::read(directory(root).join(id).join(".btd6_official.json")).ok()?;
        let marker: serde_json::Value = serde_json::from_slice(&marker).ok()?;
        Some(((*id).to_owned(), marker["manifest_sha256"].as_str()?.to_owned()))
    }).collect()
}

/// The combined mod for exactly `of`: Ok(None) when none was made yet, Err: why it can't be.
fn find(root: &Path, of: &Of) -> Result<Option<Manifest>, String> {
    let dir = directory(root).join(".btd6_combined");
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let made = std::fs::read(e.path().join("of.json")).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).unwrap_or_default();
        if serde_json::from_value::<Of>(made["of"].clone()).ok().as_ref() != Some(of) {
            continue;
        }
        if let Some(why) = made["why"].as_str() {
            return Err(why.to_owned());
        }
        return std::fs::read(e.path().join("mod.json")).map_err(|e| e.to_string()).and_then(|b| Manifest::parse(&b)).map(Some);
    }
    Ok(None)
}

/// One build at a time.
static BUILDING: Mutex<()> = Mutex::new(());

fn build(root: &Path, of: &Of) -> Result<Option<Manifest>, String> {
    let _one = BUILDING.lock().unwrap_or_else(|e| e.into_inner());
    if let found @ (Ok(Some(_)) | Err(_)) = find(root, of) {
        return found;
    }
    let ids: Vec<&str> = of.iter().map(|x| x.0.as_str()).collect();
    crate::official_mods::combine(root, &ids)?;
    find(root, of)
}

/// The one mod that stands for the imports in `order`, and which those are; None with fewer than two. Not made
/// yet: made now, except on the main thread (a menu), which starts it and says so.
pub fn get(root: &Path, order: &[&str]) -> Result<Option<(Manifest, Vec<String>)>, String> {
    let of = imported(root, order);
    if of.len() < 2 {
        return Ok(None);
    }
    let found = match find(root, &of)? {
        None if std::thread::current().name() == Some("main") => {
            let (root, of) = (root.to_path_buf(), of.clone());
            std::thread::spawn(move || build(&root, &of));
            None
        }
        None => build(root, &of)?,
        found => found,
    };
    let manifest = found.ok_or("the switched-on BTD6 mods are still being put together")?;
    Ok(Some((manifest, of.into_iter().map(|x| x.0).collect())))
}

/// Starts making the combined mod for the mods switched on now (the Mod Manager calls it after a change).
pub fn prepare(root: &Path) {
    let root = root.to_path_buf();
    std::thread::spawn(move || {
        let ordered = || crate::modding::enabled_order(&root);
        let first = ordered();
        // (A few clicks in a row: only the last list.)
        std::thread::sleep(std::time::Duration::from_secs(3));
        if ordered() == first {
            let _ = get(&root, &first.iter().map(String::as_str).collect::<Vec<_>>());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_combined_mod_is_for_exactly_that_list_in_that_order() {
        let base = std::env::temp_dir().join(format!("rrbtd6_merge_{}", std::process::id()));
        let root = base.join("local_extracted");
        let mods = directory(&root);
        for (id, sha) in [("btd6-a", "1"), ("btd6-b", "2")] {
            std::fs::create_dir_all(mods.join(id)).unwrap();
            std::fs::write(mods.join(id).join(".btd6_official.json"), serde_json::json!({"manifest_sha256": sha}).to_string()).unwrap();
        }
        let made = mods.join(".btd6_combined/x");
        std::fs::create_dir_all(&made).unwrap();
        std::fs::write(made.join("of.json"), r#"{"of":[["btd6-a","1"],["btd6-b","2"]]}"#).unwrap();
        std::fs::write(made.join("mod.json"), r#"{"api_version":1,"id":"btd6-combined","name":"Both","version":"1"}"#).unwrap();
        let (m, of) = get(&root, &["btd6-a", "own-mod", "btd6-b"]).unwrap().unwrap();
        assert_eq!((m.name.as_str(), of), ("Both", vec!["btd6-a".to_owned(), "btd6-b".to_owned()]));
        assert!(get(&root, &["btd6-a", "own-mod"]).unwrap().is_none(), "one import plays as it is");
        assert!(matches!(find(&root, &imported(&root, &["btd6-b", "btd6-a"])), Ok(None)), "another order is another mod");
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_room_plays_what_its_two_imported_mods_do_together() {
        let base = std::env::temp_dir().join(format!("rrbtd6_merge_room_{}", std::process::id()));
        let root = base.join("local_extracted");
        let mods = directory(&root);
        for (id, sha) in [("btd6-a", "1"), ("btd6-b", "2")] {
            std::fs::create_dir_all(mods.join(id)).unwrap();
            std::fs::write(mods.join(id).join(".btd6_official.json"), serde_json::json!({"manifest_sha256": sha}).to_string()).unwrap();
        }
        let made = mods.join(".btd6_combined/x");
        std::fs::create_dir_all(&made).unwrap();
        std::fs::write(made.join("of.json"), r#"{"of":[["btd6-a","1"],["btd6-b","2"]]}"#).unwrap();
        std::fs::write(made.join("mod.json"), r#"{"api_version":1,"id":"btd6-combined","name":"Both","version":"1"}"#).unwrap();
        // A room: the first by id carries the changes of both, the other only its name.
        let edit = |v: i32| serde_json::json!([{"op": "set", "path": "/towers/DartMonkey/cost", "value": v}]);
        for (id, v) in [("btd6-a", 1), ("btd6-b", 2)] {
            std::fs::write(mods.join(id).join("mod.json"), serde_json::json!({"api_version": 1, "id": id, "name": id, "version": "1", "content": edit(v)}).to_string()).unwrap();
        }
        std::fs::write(made.join("mod.json"), serde_json::json!({"api_version": 1, "id": "btd6-combined", "name": "Both", "version": "1", "content": edit(7)}).to_string()).unwrap();
        std::fs::write(mods.join(".mod_order.json"), r#"["btd6-a","btd6-b"]"#).unwrap();
        let plain = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).unwrap();
        std::fs::create_dir_all(root.join("game")).unwrap();
        std::fs::write(root.join("game/game.json"), &plain).unwrap();
        let packages = crate::modding::room_packages(&root, &["btd6-b".into(), "btd6-a".into()]).unwrap();
        let costs: Vec<(String, Vec<serde_json::Value>)> = packages.iter().map(|p| {
            let m: serde_json::Value = serde_json::from_str(&p.manifest).unwrap();
            (m["id"].as_str().unwrap().into(), m["content"].as_array().into_iter().flatten().map(|e| e["value"].clone()).collect())
        }).collect();
        assert_eq!(costs, [("btd6-a".to_owned(), vec![serde_json::json!(7)]), ("btd6-b".to_owned(), vec![])]);
        let game: serde_json::Value = serde_json::from_str(&crate::modding::room_json(&plain, &packages).unwrap().unwrap()).unwrap();
        assert_eq!(game["towers"]["DartMonkey"]["cost"].as_f64(), Some(7.0));
        std::fs::remove_dir_all(base).unwrap();
    }
}
