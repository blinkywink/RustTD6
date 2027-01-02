//! Mods made with BTD6's own Mod Editor (58.0's Creator Hub), imported as ordinary content mods.
//!
//! tools/assets/official_mods.py does the work (docs/dev/OFFICIAL_MODS.md): it reads the packages
//! BTD6 saved in its persistent data folder, applies what it can reproduce exactly to the decoded
//! game model, and writes each as mods/btd6-<id>/mod.json, which the Mods screen lists and toggles
//! like any other mod. This runs it in the background (the launcher's Python, as the Monkey
//! Knowledge build does) when there is something to read; unchanged packages are skipped quickly.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static RUNNING: AtomicBool = AtomicBool::new(false);
/// An import was asked for while one ran: run again when it ends (a mod added meanwhile).
static AGAIN: AtomicBool = AtomicBool::new(false);
/// Imports finished so far (the Mods screen rescans when this changes).
static FINISHED: AtomicU64 = AtomicU64::new(0);

/// How many imports have finished (changes when new results are on disk).
pub fn finished() -> u64 { FINISHED.load(Ordering::SeqCst) }
/// Whether an import is running now.
pub fn running() -> bool { RUNNING.load(Ordering::SeqCst) }

/// The running import's last progress line (what official_mods.py printed) and its start.
static STAGE: std::sync::Mutex<(String, Option<std::time::Instant>)> = std::sync::Mutex::new((String::new(), None));
/// Why the last import failed (its last error line), until one succeeds.
static FAILED: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// The running import's last progress line and the seconds it has run (the Mods page's status).
pub fn progress() -> (String, u64) {
    let s = STAGE.lock().unwrap_or_else(|e| e.into_inner());
    (s.0.clone(), s.1.map_or(0, |t| t.elapsed().as_secs()))
}
/// Why the last import failed, in its own words (None after a successful one).
pub fn last_error() -> Option<String> { FAILED.lock().unwrap_or_else(|e| e.into_inner()).clone() }

/// The line of an import's error output worth showing: the exception's message, else the last line.
fn failure_line(stderr: &str) -> String {
    let lines: Vec<&str> = stderr.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let line = lines.iter().rev().find(|l| l.contains("Error") || l.contains("error")).or(lines.last()).copied().unwrap_or("");
    let line: String = line.chars().take(240).collect();
    if line.is_empty() { "the importer stopped without saying why".into() } else { line }
}

/// BTD6's persistent data folder (Application.persistentDataPath; BTD6_SAVE_DIR overrides).
fn save_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("BTD6_SAVE_DIR") {
        return Some(PathBuf::from(dir));
    }
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    let home = Path::new(&home);
    #[cfg(target_os = "macos")]
    return Some(home.join("Library/Application Support/unity.Ninja Kiwi.BloonsTD6"));
    #[cfg(target_os = "linux")]
    return Some(home.join(".config/unity3d/Ninja Kiwi/BloonsTD6"));
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    Some(home.join("AppData/LocalLow/Ninja Kiwi/BloonsTD6"))
}

/// The folders holding the game's mod packages: the player's drafts (PlayerCreations_<player id>)
/// and mods added from the Content Browser (Mods/ContentData).
pub fn sources(save: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(save).into_iter().flatten().flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("PlayerCreations_") && e.path().is_dir())
        .map(|e| e.path()).collect();
    out.sort();
    let added = save.join("Mods").join("ContentData");
    if added.is_dir() {
        out.push(added);
    }
    out
}

/// Whether an import can do anything: 58.0 game data (its guid table) and at least one source
/// folder (BTD6's, the Community tab's downloads in <install>/mods_btd6_community, or the mods
/// made in RustTD6's Mod Editor in <install>/mods_btd6_created), or generated folders left to
/// remove.
pub fn worth_running(root: &Path, save: &Path) -> bool {
    root.join("game_model/sim_guids.bytes").is_file()
        && (!sources(save).is_empty() || crate::community_mods::has_files(root) || has_created(root)
            || crate::modding::directory(root).join(".btd6_official_import.json").is_file())
}

/// Mods made in RustTD6's Mod Editor wait to be imported (mod_package.rs).
fn has_created(root: &Path) -> bool {
    std::fs::read_dir(crate::mod_package::created_dir(root)).into_iter().flatten().flatten()
        .any(|e| e.path().is_file() && e.path().extension().is_some_and(|x| x == "json"))
}

/// The launcher's Python (as the Monkey Knowledge build uses), else one on the PATH.
fn python(install: &Path) -> PathBuf {
    #[cfg(windows)]
    let candidates = [
        install.join("python/python.exe"),
        install.join("tools/.venv/Scripts/python.exe"),
    ];
    #[cfg(not(windows))]
    let candidates = [
        install.join("python/bin/python3"),
        install.join("tools/.venv/bin/python3"),
        install.join("tools/.venv/bin/python"),
    ];
    let fallback = if cfg!(windows) { "python" } else { "python3" };
    candidates.into_iter().find(|p| p.is_file()).unwrap_or_else(|| PathBuf::from(fallback))
}

/// The Mod Editor's catalog (official_mods.py catalog: what it lists and edits, written to
/// <local_extracted>/game_model/mod_editor; quick when the data is unchanged), in the
/// background. The flag reads 0 while it runs, 1 when it succeeded, 2 when it failed.
pub fn catalog_in_background(root: &Path) -> std::sync::Arc<std::sync::atomic::AtomicU8> {
    let state = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(0));
    let install = root.parent().map(Path::to_path_buf).unwrap_or_default();
    let script = install.join("tools/assets/official_mods.py");
    if !script.is_file() || !root.join("game_model/sim_guids.bytes").is_file() {
        state.store(2, Ordering::SeqCst);
        return state;
    }
    let (python, root, done) = (python(&install), root.to_path_buf(), state.clone());
    std::thread::spawn(move || {
        let ok = crate::tied::spawn(crate::tied::script(&python, &script).arg("catalog").arg(&root)
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()))
            .and_then(|(mut child, _tie)| child.wait()).is_ok_and(|s| s.success());
        done.store(if ok { 1 } else { 2 }, Ordering::SeqCst);
    });
    state
}

/// Makes one mod of the imports `ids`, in that order (official_mods.py combine; mod_merge.rs), and waits for it.
pub fn combine(root: &Path, ids: &[&str]) -> Result<(), String> {
    let install = root.parent().map(Path::to_path_buf).unwrap_or_default();
    let script = install.join("tools/assets/official_mods.py");
    let mut cmd = std::process::Command::new(python(&install));
    #[cfg(windows)] { use std::os::windows::process::CommandExt; cmd.creation_flags(0x0800_0000); }
    cmd.arg("-I").arg(&script).arg("combine").arg(root).arg("--mods").arg(crate::modding::directory(root));
    for id in ids {
        cmd.arg("--id").arg(id);
    }
    let out = cmd.output().map_err(|e| format!("couldn't put the BTD6 mods together: {e}"))?;
    if out.status.success() { Ok(()) } else { Err(format!("couldn't put the BTD6 mods together: {}", failure_line(&String::from_utf8_lossy(&out.stderr)))) }
}

/// Starts one import in the background (none while one runs). Its mods show after Reload Mods.
pub fn refresh_in_background(root: &Path) {
    let Some(save) = save_dir() else { return };
    let install = root.parent().map(Path::to_path_buf).unwrap_or_default();
    let script = install.join("tools/assets/official_mods.py");
    if !script.is_file() || !worth_running(root, &save) {
        return;
    }
    if RUNNING.swap(true, Ordering::SeqCst) {
        AGAIN.store(true, Ordering::SeqCst);
        return;
    }
    let python = python(&install);
    let root = root.to_path_buf();
    std::thread::spawn(move || {
        // (Two windows of the game on this data folder import one after the other: the second then finds the mods done.)
        let mods = crate::modding::directory(&root);
        let _ = std::fs::create_dir_all(&mods);
        let _turn = crate::tied::turn(&mods.join(".btd6_official_import.lock"), || {
            *STAGE.lock().unwrap_or_else(|e| e.into_inner()) = ("Waiting for the other RustTD6 window to finish importing".into(), Some(std::time::Instant::now()));
        });
        clear_leftovers(&root);
        // Loop while AGAIN is requested before clearing RUNNING / bumping FINISHED so waiters
        // (ModEditor summary, challenge_mods) never read an earlier run's stale report.
        loop {
            *STAGE.lock().unwrap_or_else(|e| e.into_inner()) = (String::new(), Some(std::time::Instant::now()));
            // (Its printed lines are the progress the Mods page shows; its error output says why it failed.)
            let ok = match crate::tied::spawn(crate::tied::script(&python, &script).arg("import").arg(&root).env("BTD6_SAVE_DIR", &save).env("PYTHONUNBUFFERED", "1")
                .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped())) {
                Ok((mut child, _tie)) => {
                    let err = child.stderr.take().map(|mut e| std::thread::spawn(move || {
                        let mut s = String::new();
                        let _ = std::io::Read::read_to_string(&mut e, &mut s);
                        s
                    }));
                    if let Some(out) = child.stdout.take() {
                        for line in std::io::BufRead::lines(std::io::BufReader::new(out)).map_while(Result::ok) {
                            let line = line.trim();
                            if !line.is_empty() {
                                STAGE.lock().unwrap_or_else(|e| e.into_inner()).0 = line.chars().take(160).collect();
                            }
                        }
                    }
                    let ok = child.wait().is_ok_and(|s| s.success());
                    let stderr = err.and_then(|h| h.join().ok()).unwrap_or_default();
                    *FAILED.lock().unwrap_or_else(|e| e.into_inner()) = (!ok).then(|| failure_line(&stderr));
                    ok
                }
                Err(e) => {
                    *FAILED.lock().unwrap_or_else(|e| e.into_inner()) = Some(format!("Python couldn't be started ({e})"));
                    false
                }
            };
            *STAGE.lock().unwrap_or_else(|e| e.into_inner()) = (String::new(), None);
            eprintln!("BTD6 Mod Editor mods imported: {ok}");
            if !AGAIN.swap(false, Ordering::SeqCst) {
                break;
            }
        }
        RUNNING.store(false, Ordering::SeqCst);
        FINISHED.fetch_add(1, Ordering::SeqCst);
    });
}

/// What imports that were cut off left in the data folder (official_mods.py's working folders and the game data it made of them).
fn clear_leftovers(root: &Path) {
    for e in [root.to_path_buf(), root.join("game")].iter().flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten()) {
        if !e.file_name().to_string_lossy().starts_with("official_mod_") { continue; }
        // (Not one being made now: several mods are put together outside an import's turn, in another window too.)
        if e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_none_or(|t| t.as_secs() < 3600) { continue; }
        let _ = if e.path().is_dir() { std::fs::remove_dir_all(e.path()) } else { std::fs::remove_file(e.path()) };
    }
}

/// A BTD6 Mod Editor mod the last import left out: its name and why (the Mods screen shows it greyed).
#[derive(Clone, Debug, PartialEq)]
pub struct Skipped { pub source: String, pub name: String, pub why: Vec<String> }

/// The packages the last import couldn't convert yet (mods/.btd6_official_import.json).
pub fn skipped(mods_dir: &Path) -> Vec<Skipped> {
    let Ok(text) = std::fs::read_to_string(mods_dir.join(".btd6_official_import.json")) else { return Vec::new() };
    let Ok(report) = serde_json::from_str::<serde_json::Value>(&text) else { return Vec::new() };
    report["skipped"].as_array().into_iter().flatten().filter_map(|s| {
        let source = s["source"].as_str()?.to_owned();
        let name = s["name"].as_str().map(str::to_owned).unwrap_or_else(|| {
            Path::new(&source).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
        });
        let why = s["why"].as_array().into_iter().flatten().filter_map(|w| w.as_str().map(str::to_owned)).collect();
        Some(Skipped { source, name, why })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Not a test: the game as the next test starts it, in a process of its own (RRBTD6_TEST_IMPORT: its data folder).
    #[test]
    #[ignore]
    fn a_game_that_imports() {
        let Some(root) = std::env::var_os("RRBTD6_TEST_IMPORT") else { return };
        refresh_in_background(Path::new(&root));
        let t = std::time::Instant::now();
        while running() && !Path::new(&root).join("quit").exists() && t.elapsed().as_secs() < 60 { std::thread::sleep(std::time::Duration::from_millis(20)); }
        std::process::exit(0);
    }

    /// The importer ends with the game that started it, with what it started itself, whether the game is closed or killed; of
    /// two games on one data folder the second waits for the first's import, and a killed one doesn't hold it up.
    #[test]
    fn an_import_ends_with_the_game_and_runs_once_at_a_time() {
        use std::time::{Duration, Instant};
        let base = std::env::temp_dir().join(format!("rusttd6-import-tied-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("local_extracted");
        for d in ["local_extracted/game_model", "mods", "tools/assets"] { std::fs::create_dir_all(base.join(d)).unwrap(); }
        std::fs::write(root.join("game_model/sim_guids.bytes"), "").unwrap();
        std::fs::write(base.join("mods/.btd6_official_import.json"), "{}").unwrap();
        // Stands in for official_mods.py: it and a program it starts each write a line every 50 ms, and it ends once there is a file "end".
        std::fs::write(base.join("tools/assets/official_mods.py"), r#"import os, subprocess, sys, time
root = sys.argv[2]
assert sys.argv[1] == "import" and __name__ == "__main__"
def log(s):
    with open(os.path.join(root, "log"), "a") as f: f.write(s + "\n")
log("start")
child = subprocess.Popen([sys.executable, "-I", "-c", "import sys, time\nwhile True:\n    with open(sys.argv[1], 'a') as f: f.write('child\\n')\n    time.sleep(.05)", os.path.join(root, "log")])
while not os.path.exists(os.path.join(root, "end")):
    log("import"); time.sleep(.05)
child.kill(); child.wait(); log("done")
"#).unwrap();
        let game = || std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "official_mods::tests::a_game_that_imports", "--ignored", "--nocapture"])
            .env("RRBTD6_TEST_IMPORT", &root).env("BTD6_SAVE_DIR", base.join("save"))
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().unwrap();
        let log = || std::fs::read_to_string(root.join("log")).unwrap_or_default();
        let count = |what: &str| log().lines().filter(|l| *l == what).count();
        let until = |what: &str, done: &dyn Fn() -> bool| {
            let t = Instant::now();
            while !done() { assert!(t.elapsed() < Duration::from_secs(40), "{what}\n{}", log()); std::thread::sleep(Duration::from_millis(20)); }
        };
        let quiet = |what: &str| {
            std::thread::sleep(Duration::from_millis(1500)); // (the time it takes to end)
            let before = log();
            std::thread::sleep(Duration::from_millis(1000));
            assert_eq!(before, log(), "{what}: still running");
        };
        let fresh = || { for f in ["log", "quit", "end"] { let _ = std::fs::remove_file(root.join(f)); } };
        // Killed, as the task manager does.
        let mut a = game();
        until("the import starts", &|| count("child") > 2 && count("import") > 2);
        a.kill().unwrap(); a.wait().unwrap();
        quiet("killed");
        // Closed.
        fresh();
        let mut a = game();
        until("the import starts again", &|| count("child") > 2);
        std::fs::write(root.join("quit"), "").unwrap();
        a.wait().unwrap();
        quiet("closed");
        // Two at once: one import. The first killed: the second's starts. Ended by itself: a third's after it.
        fresh();
        let mut a = game();
        until("the first import", &|| count("child") > 2);
        let mut b = game();
        std::thread::sleep(Duration::from_millis(2000));
        assert_eq!(count("start"), 1, "the second waits");
        a.kill().unwrap(); a.wait().unwrap();
        until("the second's turn", &|| count("start") == 2);
        let mut c = game();
        std::thread::sleep(Duration::from_millis(1500));
        assert_eq!((count("start"), count("done")), (2, 0));
        std::fs::write(root.join("end"), "").unwrap();
        b.wait().unwrap(); c.wait().unwrap();
        let order: Vec<_> = log().lines().filter(|l| ["start", "done"].contains(l)).map(str::to_owned).collect();
        assert_eq!(order, ["start", "start", "done", "start", "done"]);
        quiet("ended");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn the_import_report_lists_left_out_mods() {
        let dir = std::env::temp_dir().join(format!("rrbtd6_official_report_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(skipped(&dir).is_empty());
        std::fs::write(dir.join(".btd6_official_import.json"), serde_json::json!({"imported": [], "skipped": [
            {"source": "C:/saves/PlayerCreations_1/abc", "name": "Fast Darts", "why": ["modifier rules (x) aren't supported yet"]},
            {"source": "C:/saves/Mods/ContentData/def", "why": ["bad CRC - expected 00000000"]}]}).to_string()).unwrap();
        let s = skipped(&dir);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].name, "Fast Darts");
        assert_eq!(s[0].why, vec!["modifier rules (x) aren't supported yet".to_owned()]);
        assert_eq!(s[1].name, "def");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sources_are_the_drafts_and_added_mods_folders() {
        let dir = std::env::temp_dir().join(format!("rrbtd6_official_sources_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("PlayerCreations_b")).unwrap();
        std::fs::create_dir_all(dir.join("PlayerCreations_a")).unwrap();
        std::fs::create_dir_all(dir.join("PlayerSharing")).unwrap();
        std::fs::write(dir.join("PlayerCreations_file"), b"x").unwrap();
        assert_eq!(sources(&dir), vec![dir.join("PlayerCreations_a"), dir.join("PlayerCreations_b")]);
        std::fs::create_dir_all(dir.join("Mods/ContentData")).unwrap();
        assert_eq!(sources(&dir).last(), Some(&dir.join("Mods").join("ContentData")));
        // Without 58.0 data (no guid table) nothing runs.
        let root = dir.join("install/local_extracted");
        std::fs::create_dir_all(root.join("game_model")).unwrap();
        assert!(!worth_running(&root, &dir));
        std::fs::write(root.join("game_model/sim_guids.bytes"), b"").unwrap();
        assert!(worth_running(&root, &dir));
        assert!(!worth_running(&root, &dir.join("missing")));
        // A code the Community tab downloaded is a source too (<install>/mods_btd6_community).
        std::fs::create_dir_all(dir.join("install/mods_btd6_community")).unwrap();
        std::fs::write(dir.join("install/mods_btd6_community/notes.txt"), b"x").unwrap();
        assert!(!worth_running(&root, &dir.join("missing")));
        std::fs::write(dir.join("install/mods_btd6_community/ABCDEFG.json"), b"{}").unwrap();
        assert!(worth_running(&root, &dir.join("missing")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
