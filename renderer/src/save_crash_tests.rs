//! Saves against crashes and bad files: the game killed in the middle of saving, files cut off at any
//! byte, and files that are there but can't be read. (Each file's own recovery: settings_recovery.rs,
//! local_profile.rs, tower_xp.rs, saved_games.rs. Older formats: save_compat_tests.rs. Random damage:
//! fuzz_inputs.rs.) Nothing here is from the game.
use crate::fuzz_inputs::save_seed;
use crate::saved_games;
use crate::save_file::tests::folder;
use serde_json::{Value, json};
use std::path::Path;

/// Not a test of its own: the game that `killed_while_saving` kills. Saves without end, more each time.
#[test]
fn child_that_never_stops_saving() {
    let Some(root) = std::env::var_os("RRBTD6_TEST_KILLED_SAVES") else { return };
    let root = Path::new(&root);
    let mut save = saved_games::parse(&save_seed()).unwrap();
    for n in 1u64.. {
        save.round = n as usize;
        saved_games::write_as(root, "map", &save).unwrap();
        crate::settings_recovery::write(&root.join("settings.json"), &json!({"n": n, "mods": vec!["a mod"; 200]})).unwrap();
        let profile: crate::local_profile::Profile = serde_json::from_value(json!({"name": "Kept", "wins": n})).unwrap();
        crate::local_profile::write(root, &profile).unwrap();
        crate::save_file::write_json(&root.join("community_favourites.json"), &vec![n; 500]).unwrap();
    }
}
/// The game killed at any moment of a save: every file is a whole one, the last or the one before it.
#[test]
fn killed_while_saving_every_file_is_still_whole() {
    let root = folder("killed");
    for run in 0..25u64 {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["save_crash_tests::child_that_never_stops_saving", "--exact"])
            .env("RRBTD6_TEST_KILLED_SAVES", &root)
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
        let first = std::time::Instant::now();
        // (The profile's backup is the last of the files to appear: the second time around.)
        while !root.join("local-profile.backup.json").exists() && first.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        std::thread::sleep(std::time::Duration::from_micros(20_000 + run * 1_733));
        assert!(child.try_wait().unwrap().is_none(), "it was still saving");
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(saved_games::open(&root, "map").unwrap().unwrap().round > 0);
        for file in ["settings.json", "local-profile.json", "local-profile.backup.json", "community_favourites.json"] {
            let bytes = std::fs::read(root.join(file)).unwrap();
            serde_json::from_slice::<Value>(&bytes).unwrap_or_else(|e| panic!("{file} after kill {run}: {e}"));
        }
    }
    std::fs::remove_dir_all(root).unwrap();
}

/// A save cut off at any byte is reported as damaged, never half loaded, and starting over keeps it.
#[test]
fn a_save_cut_off_anywhere_is_damaged_and_kept() {
    let seed = save_seed();
    for end in 0..seed.len() {
        assert!(matches!(saved_games::parse(&seed[..end]), Err(saved_games::Unreadable::Damaged(_))), "cut at {end}");
    }
    let root = folder("cut-save");
    let file = saved_games::dir(&root).join("map.json");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, &seed[..seed.len() / 2]).unwrap();
    saved_games::remove(&root, "map");
    assert_eq!(std::fs::read(crate::save_file::damaged_copy(&file)).unwrap(), &seed[..seed.len() / 2]);
    std::fs::remove_dir_all(root).unwrap();
}

/// A file that is there and can't be read: any read of this process's own memory at 0 fails. (Root
/// may read files without permission, so taking the permission away doesn't do it.)
#[cfg(target_os = "linux")]
pub(crate) fn unreadable(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink("/proc/self/mem", path).unwrap();
    assert!(path.exists() && std::fs::read(path).is_err());
}
/// A save that is there but can't be opened just now (a virus scanner or a cloud sync has it, no
/// permission) isn't "no save": a new game there would have deleted it.
#[cfg(target_os = "linux")]
#[test]
fn a_save_that_cannot_be_opened_is_not_an_empty_slot() {
    let root = folder("locked-save");
    let file = saved_games::dir(&root).join("locked.json");
    unreadable(&file);
    assert!(saved_games::open(&root, "locked").is_err());
    saved_games::remove(&root, "locked");
    assert!(std::fs::symlink_metadata(crate::save_file::damaged_copy(&file)).is_ok(), "kept beside it");
    std::fs::remove_dir_all(root).unwrap();
}
/// The same for settings.json: the next change saved over it with nothing else in it.
#[cfg(target_os = "linux")]
#[test]
fn settings_that_cannot_be_opened_are_not_saved_over() {
    let root = folder("locked-settings");
    let file = root.join("settings.json");
    unreadable(&file);
    crate::save_setting(&root, "hero", json!("Quincy"));
    assert!(std::fs::symlink_metadata(&file).unwrap().is_symlink(), "the player's file is still there");
    std::fs::remove_dir_all(root).unwrap();
}
/// The same for the small files (favourites, mod order, presets).
#[cfg(target_os = "linux")]
#[test]
fn a_small_file_that_cannot_be_opened_is_kept_aside() {
    let root = folder("locked-small");
    let file = root.join("state.json");
    unreadable(&file);
    assert_eq!(crate::save_file::load_json::<Value>(&file), None);
    crate::save_file::write_json(&file, &json!({"new": 1})).unwrap();
    assert!(std::fs::symlink_metadata(crate::save_file::damaged_copy(&file)).is_ok(), "kept beside it");
    std::fs::remove_dir_all(root).unwrap();
}

/// JSON has no infinity: such a number was written as `null`, over the last good save, and then the
/// save couldn't be read at all.
#[test]
fn a_save_that_would_not_read_back_never_replaces_the_good_one() {
    let root = folder("infinite");
    let mut save = saved_games::parse(&save_seed()).unwrap();
    save.round = 7;
    saved_games::write_as(&root, "infinite", &save).unwrap();
    save.cash = f64::INFINITY;
    assert!(saved_games::write_as(&root, "infinite", &save).is_err());
    assert_eq!(saved_games::open(&root, "infinite").unwrap().unwrap().round, 7);
    let profile: crate::local_profile::Profile = serde_json::from_value(json!({"name": "Kept", "wins": 5})).unwrap();
    crate::local_profile::write(&root, &profile).unwrap();
    assert!(crate::local_profile::write(&root, &crate::local_profile::Profile { experience: f64::NAN, ..profile }).is_err());
    let kept: crate::local_profile::Profile = serde_json::from_slice(&std::fs::read(root.join("local-profile.json")).unwrap()).unwrap();
    assert_eq!(kept.wins, 5);
    std::fs::remove_dir_all(root).unwrap();
}

/// A backup stopped half-way (a full disk, the game killed) was listed like a whole one, and restoring it threw
/// away the tower XP it hadn't got to.
#[cfg(target_os = "linux")]
#[test]
fn a_backup_that_failed_half_way_is_never_offered() {
    let (root, into) = (folder("half-backup"), folder("half-backups"));
    std::fs::write(root.join("local-profile.json"), br#"{"name":"Kept"}"#).unwrap();
    unreadable(&root.join("tower-xp.json"));
    assert!(crate::profile_backup::backup_files(&root, &into).is_err());
    assert!(crate::profile_backup::list(&into).is_empty());
    std::fs::remove_file(root.join("tower-xp.json")).unwrap();
    crate::profile_backup::backup_files(&root, &into).unwrap();
    assert_eq!(crate::profile_backup::list(&into).len(), 1, "trying again works");
    for d in [root, into] { std::fs::remove_dir_all(d).unwrap(); }
}

/// A profile a newer RustTD6 wrote, opened and saved by this one: what this one doesn't know stays in it.
#[test]
fn a_newer_versions_profile_keeps_what_this_version_does_not_know() {
    let root = folder("newer-profile");
    let newer = json!({"name": "Kept", "wins": 5, "future_medals": {"Logs": [1, 2]}, "future_level": 12});
    let mut profile: crate::local_profile::Profile = serde_json::from_value(newer).unwrap();
    profile.wins += 1;
    crate::local_profile::write(&root, &profile).unwrap();
    let saved: Value = serde_json::from_slice(&std::fs::read(root.join("local-profile.json")).unwrap()).unwrap();
    assert_eq!((&saved["wins"], &saved["future_level"], &saved["future_medals"]), (&json!(6), &json!(12), &json!({"Logs": [1, 2]})));
    std::fs::remove_dir_all(root).unwrap();
}

/// Not run by itself: a player's own files (a copy of them) in RRBTD6_CHECK_ROOT. Every save opens,
/// writes and reads back the same, and the profile keeps every value it had.
#[test]
#[ignore]
fn a_players_own_saves_and_profile_are_kept() {
    let from = std::path::PathBuf::from(std::env::var("RRBTD6_CHECK_ROOT").unwrap());
    let root = folder("own");
    let mut saves = 0;
    for entry in std::fs::read_dir(saved_games::dir(&from)).unwrap().flatten() {
        let Some(key) = entry.file_name().to_str().and_then(|n| n.strip_suffix(".json")).map(str::to_owned) else { continue };
        if key.ends_with(".damaged") { continue; }
        let save = match saved_games::open(&from, &key) {
            Ok(Some(s)) => s,
            other => panic!("{key}: {:?}", other.map(|_| ())),
        };
        let began = std::time::Instant::now();
        saved_games::write_as(&root, &key, &save).unwrap();
        println!("SAVE {key} {} KiB written in {:?}", entry.metadata().unwrap().len() / 1024, began.elapsed());
        assert!(saved_games::open(&root, &key).unwrap().unwrap() == save, "{key} reads back the same");
        saves += 1;
    }
    let before: Value = serde_json::from_slice(&std::fs::read(from.join("local-profile.json")).unwrap()).unwrap();
    let profile: crate::local_profile::Profile = serde_json::from_value(before.clone()).unwrap();
    crate::local_profile::write(&root, &profile).unwrap();
    let after: Value = serde_json::from_slice(&std::fs::read(root.join("local-profile.json")).unwrap()).unwrap();
    let lost: Vec<_> = before.as_object().unwrap().iter().filter(|(k, v)| after.get(k.as_str()) != Some(v)).map(|(k, _)| k.clone()).collect();
    println!("SAVES {saves}; profile values changed or lost: {lost:?}");
    assert!(lost.is_empty());
    std::fs::remove_dir_all(root).unwrap();
}
