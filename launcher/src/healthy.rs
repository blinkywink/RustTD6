//! Is this install healthy (docs/dev/SETUP_CASES.md)? Setup's record (.extract_files.json:
//! {name: [step, size]}) and the release's list (tools/install_list.json.gz) against one walk of
//! the generated data folders: names and sizes only. The same rules as tools/install_check.py.
//! Then the contents (.extract_sums): at a start, of files whose time is another than setup left; in
//! the repair program, of all of them. (Damage that changes neither size nor time, a failing disk's,
//! is found only by the repair program.)

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};

/// tools/extract_all.py GENERATED_FOLDERS: nothing outside them is ever looked at or removed.
pub const FOLDERS: [&str; 18] = ["audio", "bloon_displays", "data", "decoded", "decoded_mk", "display_plans", "effects",
    "engine_data", "fonts", "game", "game_model", "map_editor", "maps", "models", "shaders", "sprites", "text", "ui"];
/// What the game and the mod tools write there while playing (tools/install_check.py PLAY_MADE).
pub const PLAY_MADE: [&str; 4] = ["game/game_mk.", "game/mk_items.json", "game/mk/", "game_model/mod_editor/"];

#[derive(Default, Debug)]
pub struct State {
    /// Files setup made (or, in a full check, a fresh install has) that are gone or another size.
    pub damaged: Vec<String>,
    /// Files no fresh install has and setup never made, safe to remove.
    pub extra: Vec<String>,
    /// Folders with nothing in them.
    empty: Vec<PathBuf>,
    /// Extras left alone because they are more than 2% of everything (something else is wrong).
    pub too_many: usize,
    /// Size and time of every file in the walked folders.
    found: HashMap<String, (u64, i64)>,
}

/// tools/install_check.py SUMS and DAMAGED.
const SUMS: &str = ".extract_sums";
const DAMAGED: &str = ".extract_damaged";
/// A start reads at most this much before the game; more (a copied install: every time is new) waits
/// until the game is running.
pub const AT_START: u64 = 200 << 20;

pub fn has_sums(data: &Path) -> bool {
    data.join(SUMS).is_file()
}

/// A file's time as Python's st_mtime_ns.
fn time(meta: &fs::Metadata) -> i64 {
    let Ok(at) = meta.modified() else { return 0 };
    match at.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as i64,
        Err(e) => -(e.duration().as_nanos() as i64),
    }
}

/// Which file on the disk this is: many names can be one (setup links equal files).
#[cfg(unix)]
fn identity(file: &fs::File) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    file.metadata().ok().map(|m| (m.dev(), m.ino()))
}
#[cfg(windows)]
fn identity(file: &fs::File) -> Option<(u64, u64)> {
    use std::os::windows::io::AsRawHandle;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandle(file: *mut core::ffi::c_void, info: *mut [u32; 13]) -> i32;
    }
    // (BY_HANDLE_FILE_INFORMATION: thirteen u32; 7 is the volume, 11 and 12 the file's number.)
    let mut info = [0u32; 13];
    let ok = unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) };
    (ok != 0).then(|| (u64::from(info[7]), u64::from(info[11]) << 32 | u64::from(info[12])))
}

fn crc(path: &Path, seen: &Mutex<HashMap<(u64, u64), u32>>) -> std::io::Result<u32> {
    let mut file = fs::File::open(path)?;
    let id = identity(&file);
    if let Some(sum) = id.and_then(|id| seen.lock().unwrap().get(&id).copied()) {
        return Ok(sum);
    }
    let mut sum = flate2::Crc::new();
    let mut block = vec![0u8; 256 << 10];
    loop {
        match file.read(&mut block)? {
            0 => break,
            n => sum.update(&block[..n]),
        }
    }
    if let Some(id) = id {
        seen.lock().unwrap().insert(id, sum.sum());
    }
    Ok(sum.sum())
}

/// Reads the files whose size or time is another than noted (`all`: every file) and adds those with
/// other contents to `state.damaged`, named in a file for setup too. A file only touched gets its new
/// time noted. True when that would be more than `most` bytes: then nothing was read.
pub fn contents(data: &Path, state: &mut State, all: bool, most: u64, threads: usize) -> bool {
    let sums = data.join(SUMS);
    let noted = fs::metadata(&sums).ok().map(|m| time(&m));
    let Ok(text) = fs::read_to_string(&sums) else { return false };
    // (What an earlier check named is read again: it may be right by now.)
    let named = fs::read_to_string(data.join(DAMAGED)).unwrap_or_default();
    let named: HashSet<&str> = named.lines().collect();
    let known: HashSet<String> = state.damaged.iter().cloned().collect();
    let mut wrong = Vec::new();
    let mut todo = Vec::new();
    let mut bytes = 0;
    let mut lines: Vec<(&str, &str, u64, i64)> = Vec::new();
    for line in text.lines() {
        let mut part = line.splitn(4, ' ');
        let (Some(sum), Some(size), Some(at), Some(name)) = (part.next(), part.next(), part.next(), part.next()) else { continue };
        let (Ok(size), Ok(at)) = (size.parse::<u64>(), at.parse::<i64>()) else { continue };
        lines.push((name, sum, size, at));
        if known.contains(name) || PLAY_MADE.iter().any(|p| name.starts_with(p)) {
            continue;
        }
        let have = state.found.get(name).copied().or_else(|| fs::metadata(data.join(name)).ok().map(|m| (m.len(), time(&m))));
        let Some((mut now, mut changed)) = have else { continue };
        // (The folder's own listing can be old for a linked file: the file itself is asked.)
        let old = now != size;
        if let (true, Ok(m)) = (old, fs::metadata(data.join(name))) {
            (now, changed) = (m.len(), time(&m));
        }
        if now != size {
            wrong.push(name);
        } else if all || old || changed != at || named.contains(name) {
            bytes += size.max(64 << 10); // (opening a small file takes time too)
            todo.push((lines.len() - 1, changed));
        }
    }
    if bytes > most {
        return true;
    }
    let seen = Mutex::new(HashMap::new());
    let read = |todo: &[(usize, i64)], lines: &[(&str, &str, u64, i64)]| {
        let (next, results) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
        std::thread::scope(|scope| {
            for _ in 0..threads.clamp(1, todo.len().max(1)) {
                scope.spawn(|| {
                    while let Some(&(line, changed)) = todo.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let (name, sum, ..) = lines[line];
                        let right = match crc(&data.join(name), &seen) {
                            Ok(now) => u32::from_str_radix(sum, 16) == Ok(now),
                            // (Held by another program: nothing is known, so nothing is noted.)
                            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied || cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33)) => continue,
                            Err(_) => false,
                        };
                        results.lock().unwrap().push((line, changed, right));
                    }
                });
            }
        });
        results.into_inner().unwrap()
    };
    let mut touched = false;
    let mut results = read(&todo, &lines);
    // (Windows shows a change only on the name it was made under, not on a linked file's other names: the
    // files that had the same contents as a damaged one are read too.)
    let done: HashSet<usize> = todo.iter().map(|t| t.0).collect();
    let bad: HashSet<&str> = results.iter().filter(|r| !r.2).map(|r| lines[r.0].0).chain(wrong.iter().copied()).collect();
    let alike: HashSet<(&str, u64)> = lines.iter().filter(|l| bad.contains(l.0) || known.contains(l.0)).map(|l| (l.1, l.2)).collect();
    let more: Vec<(usize, i64)> = lines.iter().enumerate()
        .filter(|(i, l)| alike.contains(&(l.1, l.2)) && !done.contains(i) && !bad.contains(l.0) && !known.contains(l.0) && data.join(l.0).is_file())
        .map(|(i, l)| (i, l.3)).collect();
    results.extend(read(&more, &lines));
    for (line, changed, right) in results {
        if !right {
            wrong.push(lines[line].0);
        } else if lines[line].3 != changed {
            lines[line].3 = changed;
            touched = true;
        }
    }
    wrong.sort_unstable();
    if !wrong.is_empty() {
        let _ = fs::write(data.join(DAMAGED), wrong.join("\n"));
    } else if !named.is_empty() {
        let _ = fs::remove_file(data.join(DAMAGED));
    }
    // (Not over a newer one setup wrote meanwhile.)
    if touched && fs::metadata(&sums).ok().map(|m| time(&m)) == noted {
        let text: String = lines.iter().map(|(name, sum, size, at)| format!("{sum} {size} {at} {name}\n")).collect();
        let pending = data.join(format!("{SUMS}.pending"));
        if fs::write(&pending, text).is_err() || fs::rename(&pending, &sums).is_err() {
            let _ = fs::remove_file(&pending);
        }
    }
    state.damaged.extend(wrong.into_iter().map(str::to_owned));
    state.damaged.sort();
    false
}

fn is_link(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0 // (junctions and symlinks)
    }
    #[cfg(not(windows))]
    meta.file_type().is_symlink()
}

/// The name a packed or halved file stands for, without regard to capitals where the disk has none.
fn same(name: &str) -> String {
    let mut name = name;
    name = name.strip_suffix(".dz").or_else(|| name.strip_suffix(".wz")).unwrap_or(name);
    while let Some(n) = name.strip_suffix(".zst") {
        name = n;
    }
    let name = name.strip_suffix(".half.png").map_or_else(|| name.to_owned(), |n| format!("{n}.png"));
    if cfg!(target_os = "linux") { name } else { name.to_lowercase() }
}

fn walk(at: &Path, prefix: &str, files: &mut HashMap<String, (u64, i64)>, empty: &mut Vec<PathBuf>) -> bool {
    let Ok(entries) = fs::read_dir(at) else { return false };
    let mut bare = true;
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else { bare = false; continue };
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if is_link(&meta) {
            bare = false;
        } else if meta.is_dir() {
            if walk(&entry.path(), &format!("{name}/"), files, empty) {
                empty.push(entry.path());
            } else {
                bare = false;
            }
        } else {
            bare = false;
            files.insert(name, (meta.len(), time(&meta)));
        }
    }
    bare
}

/// The release list's names, when it was made for what this install was set up from, and those of them
/// not every system's setup makes ("elsewhere"): never missed, only looked after where they were made.
fn listed(data: &Path, list: &Path) -> Option<(Vec<String>, HashSet<String>)> {
    let key = fs::read_to_string(data.join(".extract_list_key")).ok()?;
    let mut text = String::new();
    flate2::read::GzDecoder::new(fs::File::open(list).ok()?).read_to_string(&mut text).ok()?;
    let list: serde_json::Value = serde_json::from_str(&text).ok()?;
    let elsewhere = list["elsewhere"].as_array().into_iter().flatten().filter_map(|n| n.as_str().map(str::to_owned)).collect();
    (list["build"].as_str() == Some(key.as_str())).then(|| list["files"].as_object().map(|f| (f.keys().cloned().collect(), elsewhere)))?
}

/// None without setup's record (nothing can be judged). `full`: also what the list has and the
/// disk lacks (the repair program; setup itself warns about what it could never make).
pub fn check(data: &Path, list: &Path, full: bool) -> Option<State> {
    let record: serde_json::Value = serde_json::from_str(&fs::read_to_string(data.join(".extract_files.json")).ok()?).ok()?;
    let record = record.as_object().filter(|r| !r.is_empty())?;
    let mut found = HashMap::new();
    let mut state = State::default();
    if fs::symlink_metadata(data).is_ok_and(|m| is_link(&m)) {
        return Some(state);
    }
    let mut linked = HashSet::new();
    for folder in FOLDERS {
        let at = data.join(folder);
        if fs::symlink_metadata(&at).is_ok_and(|m| is_link(&m)) {
            linked.insert(folder);
        } else {
            walk(&at, &format!("{folder}/"), &mut found, &mut state.empty);
        }
    }
    for (name, entry) in record {
        let (Some(step), Some(size)) = (entry[0].as_str(), entry[1].as_i64()) else { continue };
        let top = name.split('/').next().unwrap_or_default();
        // (Outside the walked folders, or behind a link: ask the disk.)
        let have = if FOLDERS.contains(&top) && name.contains('/') && !linked.contains(top) {
            found.get(name).map(|f| f.0)
        } else {
            fs::metadata(data.join(name)).ok().map(|m| m.len())
        };
        let size = u64::try_from(size).ok();
        // (The folder's own listing can be old for a linked file: the file itself is asked.)
        if step != "hosted_data" && !PLAY_MADE.iter().any(|p| name.starts_with(p)) && have != size
            && fs::metadata(data.join(name)).ok().map(|m| m.len()) != size {
            state.damaged.push(name.clone());
        }
    }
    let Some((listed, elsewhere)) = listed(data, list) else {
        state.empty.clear();
        state.damaged.sort();
        state.found = found;
        return Some(state);
    };
    let known: HashSet<String> = listed.iter().chain(record.keys()).map(|n| same(n)).collect();
    if full {
        let here: HashSet<String> = found.keys().chain(record.keys()).map(|n| same(n)).collect();
        // (Shared textures are named after their content, which isn't the same on every system: only the record counts.)
        state.damaged.extend(listed.iter().filter(|n| n.contains('/') && !n.starts_with("models/shared_textures/") && !elsewhere.contains(*n) && !here.contains(&same(n))).cloned());
    }
    state.extra = found.keys().filter(|n| !PLAY_MADE.iter().any(|p| n.starts_with(p)) && !known.contains(&same(n))).cloned().collect();
    state.extra.sort();
    state.damaged.sort();
    if state.extra.len() * 50 > found.len() {
        state.too_many = state.extra.len();
        state.extra.clear();
    }
    state.found = found;
    Some(state)
}

/// Removes the extras and the folders left empty; returns what went.
pub fn remove_extras(data: &Path, state: &State) -> Vec<String> {
    let gone: Vec<String> = state.extra.iter().filter(|n| fs::remove_file(data.join(n)).is_ok()).cloned().collect();
    let root = |p: &Path| p.parent() == Some(data);
    // (remove_dir only ever takes an empty one.)
    let mut bare: Vec<PathBuf> = gone.iter().filter_map(|n| data.join(n).parent().map(Path::to_path_buf)).chain(state.empty.iter().cloned()).collect();
    bare.sort_by_key(|p| std::cmp::Reverse(p.components().count()));
    for folder in bare {
        let mut at = folder.as_path();
        while at.starts_with(data) && at != data && !root(at) && fs::remove_dir(at).is_ok() {
            let Some(up) = at.parent() else { break };
            at = up;
        }
    }
    gone
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write;

    fn put(data: &Path, name: &str, bytes: &[u8]) {
        let path = data.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    /// An install of 100 listed files and a record of them.
    pub(crate) fn install(tag: &str, key: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("rrbtd6-healthy-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let data = dir.join("local_extracted");
        let mut record = serde_json::Map::new();
        for i in 0..100 {
            put(&data, &format!("models/m{i}/mesh.bin"), b"12345");
            record.insert(format!("models/m{i}/mesh.bin"), serde_json::json!(["towers", 5]));
        }
        put(&data, ".extract_files.json", serde_json::Value::Object(record.clone()).to_string().as_bytes());
        put(&data, ".extract_list_key", key.as_bytes());
        let list = dir.join("install_list.json.gz");
        // (And a shared texture as another system names it, and a file this one doesn't make: never damage here.)
        let files: serde_json::Map<_, _> = record.keys().cloned().chain(["models/shared_textures/ab.png".into(), "models/linux/none.bin".into()]).map(|k| (k, serde_json::json!("towers"))).collect();
        let mut gz = flate2::write::GzEncoder::new(fs::File::create(&list).unwrap(), flate2::Compression::default());
        gz.write_all(serde_json::json!({"build": "b1", "files": files, "elsewhere": ["models/linux/none.bin"]}).to_string().as_bytes()).unwrap();
        gz.finish().unwrap();
        (data, list)
    }

    #[test]
    fn damaged_and_extra_files_are_told_apart_and_the_players_are_left_alone() {
        let (data, list) = install("mix", "b1");
        let healthy = check(&data, &list, true).unwrap();
        assert!(healthy.damaged.is_empty() && healthy.extra.is_empty() && healthy.too_many == 0);
        put(&data, "models/m1/mesh.bin", b"12");
        put(&data, "models/m2/mesh.bin", b"");
        fs::remove_file(data.join("models/m3/mesh.bin")).unwrap();
        put(&data, "models/old/stale.bin", b"x");
        fs::create_dir_all(data.join("models/hollow/deeper")).unwrap();
        for kept in ["settings.json", "saved-games/1.json", "online/a.json", "game/game_mk.json", "game_model/mod_editor/catalog.json"] {
            put(&data, kept, b"mine");
        }
        let state = check(&data, &list, false).unwrap();
        assert_eq!(state.damaged, ["models/m1/mesh.bin", "models/m2/mesh.bin", "models/m3/mesh.bin"]);
        assert_eq!(state.extra, ["models/old/stale.bin"]);
        assert_eq!(remove_extras(&data, &state), ["models/old/stale.bin"]);
        assert!(!data.join("models/old").exists() && !data.join("models/hollow").exists() && data.join("models").is_dir());
        for kept in ["settings.json", "saved-games/1.json", "online/a.json", "game/game_mk.json", "game_model/mod_editor/catalog.json"] {
            assert!(data.join(kept).is_file(), "{kept}");
        }
        let _ = fs::remove_dir_all(data.parent().unwrap());
    }

    /// Setup's sums of the install as it is.
    pub(crate) fn sum(data: &Path) {
        let state = check(data, Path::new(""), false).unwrap();
        let seen = Mutex::new(HashMap::new());
        let text: String = state.found.iter().map(|(n, (size, at))| format!("{:08x} {size} {at} {n}\n", crc(&data.join(n), &seen).unwrap())).collect();
        put(data, SUMS, text.as_bytes());
    }

    fn set_time(path: &Path, ago: u64) {
        let at = std::time::SystemTime::now() - std::time::Duration::from_secs(ago);
        fs::File::options().write(true).open(path).unwrap().set_modified(at).unwrap();
    }

    fn look(data: &Path, list: &Path, all: bool, most: u64) -> (bool, Vec<String>) {
        let mut state = check(data, list, all).unwrap();
        let later = contents(data, &mut state, all, most, 4);
        (later, state.damaged)
    }

    #[test]
    fn contents_changed_at_the_same_size_are_found_and_a_touched_file_is_fine() {
        let (data, list) = install("sums", "b1");
        // One file under two names, as setup links equal ones.
        fs::remove_file(data.join("models/m9/mesh.bin")).unwrap();
        fs::hard_link(data.join("models/m8/mesh.bin"), data.join("models/m9/mesh.bin")).unwrap();
        sum(&data);
        assert_eq!(look(&data, &list, true, u64::MAX), (false, vec![]));
        // Touched: no damage, and the new time is noted.
        set_time(&data.join("models/m1/mesh.bin"), 5000);
        assert_eq!(look(&data, &list, false, u64::MAX), (false, vec![]));
        let noted = fs::read_to_string(data.join(SUMS)).unwrap();
        assert_eq!(look(&data, &list, false, 0), (false, vec![]), "nothing left to read");
        // Other bytes, same size, a new time: the start finds it, under both names of a linked file.
        put(&data, "models/m2/mesh.bin", b"1234X");
        put(&data, "models/m8/mesh.bin", b"X2345");
        for m in ["m2", "m8"] {
            set_time(&data.join(format!("models/{m}/mesh.bin")), 4000);
        }
        let bad: Vec<String> = ["m2", "m8", "m9"].map(|m| format!("models/{m}/mesh.bin")).into();
        assert_eq!(look(&data, &list, false, u64::MAX), (false, bad.clone()));
        assert_eq!(fs::read_to_string(data.join(DAMAGED)).unwrap().lines().collect::<Vec<_>>(), bad);
        assert_eq!(fs::read_to_string(data.join(SUMS)).unwrap(), noted);
        // Right again: forgotten.
        put(&data, "models/m2/mesh.bin", b"12345");
        put(&data, "models/m8/mesh.bin", b"12345");
        assert_eq!(look(&data, &list, false, u64::MAX), (false, vec![]));
        assert!(!data.join(DAMAGED).exists());
        // Cut short under one name: the other has lost it too.
        put(&data, "models/m8/mesh.bin", b"12");
        assert_eq!(look(&data, &list, false, u64::MAX).1, ["models/m8/mesh.bin", "models/m9/mesh.bin"]);
        put(&data, "models/m8/mesh.bin", b"12345");
        assert_eq!(look(&data, &list, false, u64::MAX), (false, vec![]));
        // Neither size nor time changed: only the repair program's full look finds it.
        let quiet = data.join("models/m3/mesh.bin");
        let at = fs::metadata(&quiet).unwrap().modified().unwrap();
        fs::write(&quiet, b"abcde").unwrap();
        fs::File::options().write(true).open(&quiet).unwrap().set_modified(at).unwrap();
        assert_eq!(look(&data, &list, false, u64::MAX), (false, vec![]));
        assert_eq!(look(&data, &list, true, u64::MAX), (false, vec!["models/m3/mesh.bin".to_owned()]));
        let _ = fs::remove_dir_all(data.parent().unwrap());
    }

    #[test]
    fn a_copied_install_is_read_after_its_start() {
        let (data, list) = install("copied", "b1");
        sum(&data);
        for i in 0..100 {
            set_time(&data.join(format!("models/m{i}/mesh.bin")), 9000);
        }
        put(&data, "models/m4/mesh.bin", b"1234X");
        assert_eq!(look(&data, &list, false, 1 << 20), (true, vec![]));
        let mut state = check(&data, Path::new(""), false).unwrap();
        contents(&data, &mut state, false, u64::MAX, 1);
        let (later, damaged) = look(&data, &list, false, 1 << 20);
        assert_eq!((later, damaged), (false, vec!["models/m4/mesh.bin".to_owned()]));
        let _ = fs::remove_dir_all(data.parent().unwrap());
    }

    /// Setup's own sums (tools/install_check.py) of a real install, read here: RRBTD6_CHECK_DATA. With
    /// `--ignored --nocapture` it also times the start check. Writes nothing when all is well.
    #[test]
    #[ignore]
    fn a_real_install_is_read_as_setup_left_it() {
        let data = PathBuf::from(std::env::var("RRBTD6_CHECK_DATA").unwrap());
        for all in [false, false, true] {
            let began = std::time::Instant::now();
            let mut state = check(&data, Path::new(""), false).unwrap();
            let later = contents(&data, &mut state, all, u64::MAX, 8);
            println!("all={all}: {} files, {} damaged, {:.3} s", state.found.len(), state.damaged.len(), began.elapsed().as_secs_f64());
            assert!(!later && state.damaged.is_empty(), "{:?}", &state.damaged[..state.damaged.len().min(5)]);
        }
    }

    #[test]
    fn nothing_is_removed_on_another_builds_list_or_when_too_much_would_go() {
        let (data, list) = install("wrong", "b2");
        put(&data, "models/old/stale.bin", b"x");
        assert!(check(&data, &list, false).unwrap().extra.is_empty());
        put(&data, ".extract_list_key", b"b1");
        for i in 0..10 {
            put(&data, &format!("models/old/{i}.bin"), b"x");
        }
        let state = check(&data, &list, false).unwrap();
        assert!(state.extra.is_empty() && state.too_many == 11);
        fs::remove_file(data.join(".extract_files.json")).unwrap();
        assert!(check(&data, &list, false).is_none());
        let _ = fs::remove_dir_all(data.parent().unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_never_followed() {
        let (data, list) = install("link", "b1");
        let outside = data.parent().unwrap().join("outside");
        put(&outside, "mine.txt", b"x");
        std::os::unix::fs::symlink(&outside, data.join("models/link")).unwrap();
        let state = check(&data, &list, false).unwrap();
        assert!(state.extra.is_empty());
        remove_extras(&data, &state);
        assert!(outside.join("mine.txt").is_file() && data.join("models/link").exists());
        let _ = fs::remove_dir_all(data.parent().unwrap());
    }

    #[test]
    fn the_rules_are_the_setups() {
        let setup = include_str!("../../tools/extract_all.py");
        let folders = &setup[setup.find("GENERATED_FOLDERS = (").unwrap()..setup.find("GENERATED_FILES = (").unwrap()];
        assert_eq!(folders.matches('"').count(), FOLDERS.len() * 2);
        assert!(FOLDERS.iter().all(|f| folders.contains(&format!("\"{f}\""))));
        let check = include_str!("../../tools/install_check.py");
        assert!(PLAY_MADE.iter().all(|p| check.contains(&format!("\"{p}\""))));
        assert!(check.contains(&format!("SUMS = \"{SUMS}\"")) && check.contains(&format!("DAMAGED = \"{DAMAGED}\"")));
    }
}
