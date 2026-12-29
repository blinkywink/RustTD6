//! No internet, in a folder whose name has spaces and non-English letters: the built launcher is run
//! with every connection refused (a proxy nobody listens on) and a made-up BTD6 folder and game.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

/// One test at a time: a program started by one while the other still writes its own can't be run ("Text file busy").
static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn install(name: &str) -> PathBuf {
    let base = std::env::temp_dir().join(format!("rrbtd6 оффлайн 離線 é {name} {}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (dir, btd6) = (base.join("My Gämes/RustTD6"), base.join("Bloons TD 6"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&btd6).unwrap();
    std::fs::write(btd6.join("GameAssembly.dll"), b"made up").unwrap();
    std::fs::write(dir.join("rrbtd6.json"), serde_json::json!({ "game": btd6 }).to_string()).unwrap();
    std::fs::copy(env!("CARGO_BIN_EXE_rrbtd6-launcher"), dir.join("rrbtd6-launcher")).unwrap();
    dir
}

fn run(dir: &Path) -> Output {
    let mut child = Command::new(dir.join("rrbtd6-launcher"))
        .args(["--here", "--unattended"])
        .current_dir(dir)
        .env("HOME", dir.parent().unwrap())
        .env_remove("XDG_DATA_HOME")
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env("HTTPS_PROXY", "http://127.0.0.1:9")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let started = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed() > Duration::from_secs(60) {
            let _ = child.kill();
            panic!("the launcher was still running after 60 s without internet");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    child.wait_with_output().unwrap()
}

#[test]
fn a_first_setup_without_internet_says_so_and_can_be_tried_again() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let dir = install("first");
    for _ in 0..2 {
        let out = run(&dir);
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(!out.status.success(), "{said}");
        assert!(said.contains("rrbtd6 launcher failed") && said.to_lowercase().contains("connect"), "{said}");
        assert!(!dir.join("update").exists() && !dir.join("version.json").exists());
    }
    let _ = std::fs::remove_dir_all(dir.parent().unwrap().parent().unwrap());
}

#[test]
fn an_installed_game_starts_without_internet() {
    use std::os::unix::fs::PermissionsExt;
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let dir = install("installed");
    std::fs::create_dir_all(dir.join("local_extracted/game")).unwrap();
    std::fs::write(dir.join("local_extracted/game/game.json"), b"{}").unwrap();
    std::fs::write(dir.join("local_extracted/assets_version.json"), b"{}").unwrap();
    std::fs::write(dir.join("version.json"), br#"{"build": 1}"#).unwrap();
    let game = dir.join("rrbtd6");
    std::fs::write(&game, "#!/bin/sh\npwd > started.txt\n").unwrap();
    std::fs::set_permissions(&game, std::fs::Permissions::from_mode(0o755)).unwrap();
    let out = run(&dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let waited = Instant::now();
    while std::fs::read_to_string(dir.join("started.txt")).map_or(true, |t| t.trim().is_empty()) {
        assert!(waited.elapsed() < Duration::from_secs(20), "the game never started: {}", String::from_utf8_lossy(&out.stdout));
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(std::fs::read_to_string(dir.join("started.txt")).unwrap().trim(), dir.to_str().unwrap());
    let _ = std::fs::remove_dir_all(dir.parent().unwrap().parent().unwrap());
}
