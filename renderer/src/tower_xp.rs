//! Monkey XP per tower (Btd6Player's tower XP): what each game earns (`Game::xp_towers`), moved
//! here at every round end as InGame.RoundEnd -> DrainXpAndCheckLevelUp -> Btd6Player.DrainXP
//! does, kept beside the local profile in tower-xp.json.
use std::{collections::BTreeMap, path::Path, sync::{Mutex, OnceLock}};

static XP: OnceLock<Mutex<BTreeMap<String, f64>>> = OnceLock::new();
/// The totals as this game last read or wrote them: what the file has beyond them another open copy of the game added.
static SAVED: Mutex<Option<BTreeMap<String, f64>>> = Mutex::new(None);

/// Adds to `xp` what `now` (the file) has over `before` (the file as this game knew it).
fn add_others(xp: &mut BTreeMap<String, f64>, before: &BTreeMap<String, f64>, now: &BTreeMap<String, f64>) {
    for (id, &x) in now {
        let more = x - before.get(id).copied().unwrap_or(0.0);
        // (Less is another profile put back: this game's own totals stay.)
        if more > 0.0 {
            *xp.entry(id.clone()).or_insert(0.0) += more;
        }
    }
}

/// A tower XP file's contents; None when it is missing or damaged. An entry that isn't a number
/// (a `null`, which is how a total that was not finite got written) is dropped, not the whole file.
fn read(path: &Path) -> Option<BTreeMap<String, f64>> {
    parse(&std::fs::read(path).ok()?)
}
fn parse(bytes: &[u8]) -> Option<BTreeMap<String, f64>> {
    let saved: BTreeMap<String, serde_json::Value> = serde_json::from_slice(bytes).ok()?;
    Some(saved.into_iter().filter_map(|(id, x)| Some((id, x.as_f64().filter(|x| x.is_finite())?))).collect())
}

/// tower-xp.json; if it is damaged, the one from before the last round (tower-xp.backup.json),
/// then a round's totals that were written but never put in place (tower-xp.tmp). The damaged
/// file is kept as tower-xp.damaged.json, as the next round end replaces it.
fn load(root: &Path) -> BTreeMap<String, f64> {
    let main = root.join("tower-xp.json");
    if let Some(xp) = read(&main) {
        return xp;
    }
    let recovered = ["tower-xp.backup.json", "tower-xp.tmp"].into_iter().find_map(|file| read(&root.join(file)));
    if main.exists() {
        let copy = root.join("tower-xp.damaged.json");
        let kept = std::fs::copy(&main, &copy).is_ok() || std::fs::rename(&main, &copy).is_ok();
        eprintln!("tower-xp.json is damaged; {}.{}", if recovered.is_some() { "using the totals from before it" } else { "tower XP starts again" }, if kept { " The damaged file is kept as tower-xp.damaged.json." } else { "" });
    }
    recovered.unwrap_or_default()
}

/// Writes the totals through a temporary file (an interrupted write keeps the old one), keeping
/// the last readable file as tower-xp.backup.json.
fn save(root: &Path, xp: &BTreeMap<String, f64>) -> std::io::Result<()> {
    use std::io::Write;
    let (file, tmp) = (root.join("tower-xp.json"), root.join("tower-xp.tmp"));
    let bytes = serde_json::to_vec_pretty(xp)?;
    let saved = (|| {
        {
            let mut output = std::fs::File::create(&tmp)?;
            output.write_all(&bytes)?;
            output.sync_all()?;
        }
        // (Through its own temporary file: a disk that fills up mid-copy keeps the old backup.)
        if let Ok(old) = std::fs::read(&file)
            && parse(&old).is_some()
        {
            crate::save_file::write(&root.join("tower-xp.backup.json"), &old)?;
        }
        std::fs::rename(&tmp, &file)
    })();
    if saved.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    saved
}

/// `save` of what `latest` gives, one at a time: rounds can end faster than a slow disk saves, and two saves at
/// once wrote into the same temporary file, or left the older totals in place.
fn save_latest(root: &Path, latest: impl FnOnce() -> BTreeMap<String, f64>) -> std::io::Result<()> {
    static TURN: Mutex<()> = Mutex::new(());
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let _copies = crate::save_file::turn(&root.join("tower-xp.lock"));
    save(root, &latest())
}

/// Saves the totals, with what another copy of the game saved since.
fn save_totals(root: &Path) -> std::io::Result<()> {
    save_latest(root, || {
        let now = read(&root.join("tower-xp.json"));
        let mut xp = state(root).lock().unwrap_or_else(|e| e.into_inner());
        let mut saved = SAVED.lock().unwrap_or_else(|e| e.into_inner());
        if let (Some(before), Some(now)) = (saved.as_ref(), &now) {
            add_others(&mut xp, before, now);
        }
        *saved = Some(xp.clone());
        xp.clone()
    })
}

fn state(root: &Path) -> &'static Mutex<BTreeMap<String, f64>> {
    XP.get_or_init(|| {
        let xp = load(root);
        *SAVED.lock().unwrap_or_else(|e| e.into_inner()) = Some(xp.clone());
        Mutex::new(xp)
    })
}

/// Reads tower-xp.json again (a restored profile backup).
pub fn reload(root: &Path) {
    if let Some(xp) = XP.get() {
        let now = load(root);
        *xp.lock().unwrap() = now.clone();
        *SAVED.lock().unwrap_or_else(|e| e.into_inner()) = Some(now);
    }
}

/// Btd6Player.GetTowerXP: tower `id`'s Monkey XP.
pub fn get(root: &Path, id: &str) -> f64 {
    state(root).lock().unwrap().get(id).copied().unwrap_or(0.0)
}

/// Btd6Player.DrainXP's tower part: each tower's earned XP added to its total (the game keeps
/// them as doubles), then the game's tally emptied. The account part (the player's rank XP) is
/// the profile's.
pub fn drain(root: &Path, game: &mut crate::game::Game) {
    game.xp_account = 0.0;
    if game.xp_towers.is_empty() {
        return;
    }
    {
        let mut xp = state(root).lock().unwrap();
        // (Only finite amounts: one that isn't would make the total unreadable when saved.)
        for (id, x) in game.xp_towers.drain(..).filter(|(_, x)| x.is_finite()) {
            *xp.entry(id).or_insert(0.0) += x as f64;
        }
    }
    let root = root.to_path_buf();
    crate::save_threads::spawn(move || {
        if let Err(e) = save_totals(&root) {
            crate::shader_guard::save_failed(e);
        }
    });
}

/// LocalizationManager.FormatFloat(x, "N0") in English: whole, rounded half away from zero,
/// with thousands separators.
pub fn format_n0(x: f64) -> String {
    let v = x.abs().round() as u64;
    let digits = v.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if x < 0.0 && v > 0 { format!("-{out}") } else { out }
}

#[cfg(test)]
mod tests {
    use super::{add_others, load, read, save};
    use std::collections::BTreeMap;

    fn folder(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("rrbtd6-tower-xp-{name}-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&root).unwrap();
        root
    }

    #[test]
    fn a_full_disk_keeps_the_totals_and_their_backup() {
        let root = folder("full");
        let one = BTreeMap::from([("DartMonkey".to_owned(), 10.0)]);
        let two = BTreeMap::from([("DartMonkey".to_owned(), 20.0)]);
        save(&root, &one).unwrap();
        save(&root, &two).unwrap();
        for (file, round) in [("tower-xp.tmp", 30.0), ("tower-xp.backup.json.tmp", 40.0)] {
            if !crate::save_file::tests::full_disk(&root.join(file)) {
                return;
            }
            assert!(save(&root, &BTreeMap::from([("DartMonkey".to_owned(), round)])).is_err(), "{file}");
            assert_eq!(read(&root.join("tower-xp.json")), Some(two.clone()), "{file}");
            assert_eq!(read(&root.join("tower-xp.backup.json")), Some(one.clone()), "{file}");
            assert!(!root.join("tower-xp.tmp").exists(), "{file}");
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_damaged_file_falls_back_to_the_totals_before_it() {
        let root = folder("backup");
        let first = BTreeMap::from([("DartMonkey".to_owned(), 1500.0)]);
        let second = BTreeMap::from([("DartMonkey".to_owned(), 1800.0)]);
        save(&root, &first).unwrap();
        save(&root, &second).unwrap();
        assert_eq!(load(&root), second);
        std::fs::write(root.join("tower-xp.json"), b"{\"DartMonkey\": 18").unwrap();
        assert_eq!(load(&root), first);
        assert_eq!(std::fs::read(root.join("tower-xp.damaged.json")).unwrap(), b"{\"DartMonkey\": 18");
        // Saving over the damaged file leaves the good backup alone.
        save(&root, &first).unwrap();
        assert_eq!(read(&root.join("tower-xp.backup.json")), Some(first.clone()));
        // Nothing readable at all: tower XP starts again, without a panic.
        for file in ["tower-xp.json", "tower-xp.backup.json"] {
            std::fs::write(root.join(file), b"[").unwrap();
        }
        assert!(load(&root).is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn what_another_open_game_saved_is_added() {
        let of = |v: &[(&str, f64)]| v.iter().map(|(k, x)| (k.to_string(), *x)).collect::<BTreeMap<_, _>>();
        // Both started from 100; the other saved 30 more and a Druid's 5, this one has earned 7.
        let mut xp = of(&[("DartMonkey", 107.0), ("IceMonkey", 3.0)]);
        add_others(&mut xp, &of(&[("DartMonkey", 100.0)]), &of(&[("DartMonkey", 130.0), ("Druid", 5.0)]));
        assert_eq!(xp, of(&[("DartMonkey", 137.0), ("Druid", 5.0), ("IceMonkey", 3.0)]));
        // Nothing else saved: the same totals, to the bit.
        let same = xp.clone();
        add_others(&mut xp, &same, &same);
        assert_eq!(xp, same);
    }

    /// Rounds ending faster than the disk saves: two saves at once wrote into the same temporary file.
    #[test]
    fn saves_at_the_same_time_never_mix() {
        let root = folder("together");
        let totals: Vec<BTreeMap<String, f64>> = (0..8).map(|n| (0..400 * (n + 1)).map(|i| (format!("Tower{i}"), n as f64)).collect()).collect();
        std::thread::scope(|s| {
            for xp in &totals {
                let root = &root;
                s.spawn(move || for _ in 0..20 { super::save_latest(root, || xp.clone()).unwrap(); });
            }
        });
        assert!(totals.contains(&read(&root.join("tower-xp.json")).expect("readable")));
        assert!(totals.contains(&read(&root.join("tower-xp.backup.json")).expect("readable")));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn one_bad_entry_does_not_lose_the_rest() {
        let root = folder("entries");
        std::fs::write(root.join("tower-xp.json"), r#"{"DartMonkey":1500.0,"BombShooter":null,"IceMonkey":"lots","Druid":2}"#).unwrap();
        assert_eq!(load(&root), BTreeMap::from([("DartMonkey".to_owned(), 1500.0), ("Druid".to_owned(), 2.0)]));
        for text in ["null", "7", "[]", "\"x\"", ""] {
            std::fs::write(root.join("tower-xp.json"), text).unwrap();
            assert!(load(&root).is_empty(), "{text}");
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn n0_groups_and_rounds() {
        assert_eq!(super::format_n0(0.0), "0");
        assert_eq!(super::format_n0(526.3158), "526");
        assert_eq!(super::format_n0(1973.6842), "1,974");
        assert_eq!(super::format_n0(2.5), "3");
        assert_eq!(super::format_n0(1234567.0), "1,234,567");
    }
}
