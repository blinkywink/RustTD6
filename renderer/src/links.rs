//! Room links: rusttd6.com/join?<code> opens rrbtd6://join/<code>, which opens the game straight
//! into that co-op room. On Windows the link type is registered for this player (HKCU, no admin)
//! when the game starts. A link opened while the game is running goes to that game instead of
//! starting a second copy: over a local socket that only the running game listens on, using a key
//! it writes to the data folder.
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

/// The running game's own end of its link inbox (`listen`).
static INBOX: std::sync::OnceLock<mpsc::Sender<String>> = std::sync::OnceLock::new();

/// Opens a room link in this game, as one clicked in a browser (an invite taken in Discord).
pub fn open(link: String) {
    if let Some(tx) = INBOX.get() { let _ = tx.send(link); }
}

const INSTANCE: &str = "instance.json";
pub const PREFIX: &str = "rrbtd6://join/";

/// A link's room code (an invite, or a short code), if `text` is a room link.
pub fn join_code(text: &str) -> Option<String> {
    let code = text.strip_prefix(PREFIX)?.trim_end_matches('/');
    (!code.is_empty() && code.len() <= 160 && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')).then(|| code.to_owned())
}

/// The room link this run was started with.
pub fn from_args() -> Option<String> {
    std::env::args().skip(1).find(|a| join_code(a).is_some())
}

/// Hands `link` to the game already running, if there is one (then this copy can stop).
pub fn forward(root: &Path, link: &str) -> bool {
    let Some((port, key)) = std::fs::read(root.join(INSTANCE)).ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|v| Some((u16::try_from(v["port"].as_u64()?).ok()?, v["key"].as_str()?.to_owned())))
    else { return false };
    let Ok(mut stream) = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_millis(500)) else { return false };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    if stream.write_all(format!("{key}\n{link}\n").as_bytes()).is_err() || stream.shutdown(std::net::Shutdown::Write).is_err() { return false; }
    let mut answer = [0u8; 2];
    stream.read_exact(&mut answer).is_ok() && &answer == b"ok"
}

/// Listens for room links opened while this game runs.
pub fn listen(root: &Path) -> Option<Receiver<String>> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).ok()?;
    let port = listener.local_addr().ok()?.port();
    let key = random_key();
    crate::save_file::write(&root.join(INSTANCE), serde_json::json!({ "port": port, "key": key }).to_string().as_bytes()).ok()?;
    let (tx, rx) = mpsc::channel();
    let _ = INBOX.set(tx.clone());
    std::thread::Builder::new().name("room-links".into()).spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            // Two lines (the key, the link), then the sender stops writing.
            let mut buf = Vec::new();
            if (&mut stream).take(512).read_to_end(&mut buf).is_err() { continue; }
            let text = String::from_utf8_lossy(&buf).into_owned();
            let mut lines = text.lines();
            if lines.next() == Some(key.as_str())
                && let Some(link) = lines.next().filter(|l| join_code(l).is_some()) {
                    let _ = stream.write_all(b"ok");
                    if tx.send(link.to_owned()).is_err() { return; }
                }
        }
    }).ok()?;
    Some(rx)
}

/// 128 random bits (std's hasher keys come from the system's randomness).
fn random_key() -> String {
    use std::hash::{BuildHasher, Hasher};
    (0..2).map(|i| {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u64(i);
        format!("{:016x}", h.finish())
    }).collect()
}

/// Windows: rrbtd6:// links open this game (for this player only), once per game location. So does
/// Discord's own link type for RustTD6, which it opens when an invite is taken and the game isn't on.
#[cfg(windows)]
pub fn register(root: &Path) {
    use std::os::windows::process::CommandExt;
    let Ok(exe) = std::env::current_exe() else { return };
    let command = format!("\"{}\" \"%1\"", exe.display());
    let marker = root.join("link-registered.txt");
    let done = format!("{command}\ndiscord");
    if std::fs::read_to_string(&marker).ok().as_deref() == Some(done.as_str()) { return; }
    std::thread::spawn(move || {
        const NO_WINDOW: u32 = 0x0800_0000;
        let reg = |args: &[&str]| std::process::Command::new("reg").args(args).creation_flags(NO_WINDOW)
            .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
            .status().is_ok_and(|s| s.success());
        let kind = |name: &str| {
            let key = format!(r"HKCU\Software\Classes\{name}");
            reg(&["add", &key, "/ve", "/d", "URL:RustTD6 room link", "/f"]) && reg(&["add", &key, "/v", "URL Protocol", "/d", "", "/f"])
                && reg(&["add", &format!(r"{key}\shell\open\command"), "/ve", "/d", &command, "/f"])
        };
        if kind("rrbtd6") && kind(&format!("discord-{}", crate::discord_status::APP_ID)) {
            let _ = std::fs::write(marker, done);
        }
    });
}
/// Linux: rrbtd6:// links open this game (for this player only), once per game location: a hidden
/// desktop entry (`rusttd6-link.desktop`, MimeType x-scheme-handler/rrbtd6) in the player's
/// applications folder, made the link type's default with `xdg-mime`. An AppImage registers the
/// AppImage itself (the game inside it is mounted somewhere new each run): its launcher passes the
/// link on to the game.
#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
pub fn register(root: &Path) {
    let Some(exe) = std::env::var_os("APPIMAGE").map(std::path::PathBuf::from).or_else(|| std::env::current_exe().ok()) else { return };
    let Some(entry) = desktop_entry(&exe) else { return };
    let marker = root.join("link-registered.txt");
    if std::fs::read_to_string(&marker).ok().as_deref() == Some(entry.as_str()) { return; }
    let Some(apps) = std::env::var_os("XDG_DATA_HOME").map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".local/share")))
        .map(|d| d.join("applications")) else { return };
    std::thread::spawn(move || {
        let quiet = |cmd: &str, args: &[&str]| std::process::Command::new(cmd).args(args)
            .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
            .status().is_ok_and(|s| s.success());
        if std::fs::create_dir_all(&apps).and_then(|_| std::fs::write(apps.join(LINUX_ENTRY), &entry)).is_err() { return; }
        // (Desktops that read the cache rather than the files; missing on some systems.)
        let _ = quiet("update-desktop-database", &[&apps.to_string_lossy()]);
        // Without xdg-utils, the line xdg-mime would write ($XDG_CONFIG_HOME/mimeapps.list).
        let fallback = || {
            let config = std::env::var_os("XDG_CONFIG_HOME").map(std::path::PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".config")))?;
            let list = config.join("mimeapps.list");
            let old = std::fs::read_to_string(&list).unwrap_or_default();
            std::fs::create_dir_all(&config).and_then(|_| std::fs::write(&list, with_default(&old))).ok()
        };
        if quiet("xdg-mime", &["default", LINUX_ENTRY, "x-scheme-handler/rrbtd6"]) || fallback().is_some() {
            let _ = std::fs::write(marker, entry);
        }
    });
}
/// `mimeapps.list` with rrbtd6:// links going to the game's entry under [Default Applications].
#[cfg(any(test, all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android")))))]
fn with_default(old: &str) -> String {
    const KEY: &str = "x-scheme-handler/rrbtd6=";
    let line = format!("{KEY}rusttd6-link.desktop");
    let mut out: Vec<String> = Vec::new();
    let (mut section, mut done) = (String::new(), false);
    for l in old.lines() {
        if l.trim_start().starts_with('[') {
            if section == "[Default Applications]" && !done { out.push(line.clone()); done = true; }
            section = l.trim().to_owned();
        } else if section == "[Default Applications]" && l.trim_start().starts_with(KEY) {
            if !done { out.push(line.clone()); done = true; }
            continue;
        }
        out.push(l.to_owned());
    }
    if !done {
        if section != "[Default Applications]" {
            if out.last().is_some_and(|l| !l.trim().is_empty()) { out.push(String::new()); }
            out.push("[Default Applications]".to_owned());
        }
        out.push(line);
    }
    out.join("\n") + "\n"
}
#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))]
const LINUX_ENTRY: &str = "rusttd6-link.desktop";
/// The hidden desktop entry opening rrbtd6:// links with `exe`; none for a path its Exec line
/// can't quote plainly.
#[cfg(any(test, all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android")))))]
fn desktop_entry(exe: &Path) -> Option<String> {
    let path = exe.to_str()?;
    if path.is_empty() || path.chars().any(|c| matches!(c, '"' | '`' | '$' | '\\' | '%' | '\n' | '\r')) { return None; }
    Some(format!("[Desktop Entry]\nType=Application\nName=RustTD6 room link\nExec=\"{path}\" %u\nNoDisplay=true\nTerminal=false\nMimeType=x-scheme-handler/rrbtd6;\n"))
}
#[cfg(not(any(windows, all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android"))))))]
pub fn register(_root: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_room_links_are_taken() {
        assert_eq!(join_code("rrbtd6://join/K7QPM3XD").as_deref(), Some("K7QPM3XD"));
        assert_eq!(join_code("rrbtd6://join/RR1-ab12-cd34/").as_deref(), Some("RR1-ab12-cd34"));
        for bad in ["rrbtd6://join/", "rrbtd6://other/K7QP", "https://rusttd6.com/join/K7QP", "rrbtd6://join/a b", "rrbtd6://join/x\"&calc"] {
            assert_eq!(join_code(bad), None, "{bad}");
        }
    }
    #[test]
    fn the_linux_link_entry_opens_the_game_with_the_link_and_refuses_unquotable_paths() {
        let entry = desktop_entry(Path::new("/home/p/Games/RustTD6 x86_64.AppImage")).unwrap();
        assert!(entry.contains("\nExec=\"/home/p/Games/RustTD6 x86_64.AppImage\" %u\n"), "{entry}");
        assert!(entry.contains("\nMimeType=x-scheme-handler/rrbtd6;\n") && entry.contains("\nNoDisplay=true\n"));
        for bad in ["/a/\"b", "/a/$HOME", "/a/b%u", "/a/`x`", ""] {
            assert_eq!(desktop_entry(Path::new(bad)), None, "{bad}");
        }
    }
    #[test]
    fn the_mimeapps_fallback_sets_only_our_link_type() {
        let ours = "x-scheme-handler/rrbtd6=rusttd6-link.desktop";
        assert_eq!(with_default(""), format!("[Default Applications]\n{ours}\n"));
        assert_eq!(with_default("[Added Associations]\ntext/plain=a.desktop\n"),
            format!("[Added Associations]\ntext/plain=a.desktop\n\n[Default Applications]\n{ours}\n"));
        assert_eq!(with_default("[Default Applications]\nx-scheme-handler/rrbtd6=old.desktop\ntext/html=f.desktop\n[Other]\nk=v\n"),
            format!("[Default Applications]\n{ours}\ntext/html=f.desktop\n[Other]\nk=v\n"));
        assert_eq!(with_default("[Default Applications]\ntext/html=f.desktop\n[Other]\nk=v"),
            format!("[Default Applications]\ntext/html=f.desktop\n{ours}\n[Other]\nk=v\n"));
    }
    #[test]
    fn a_link_opened_while_the_game_runs_reaches_it() {
        let root = std::env::temp_dir().join(format!("rrbtd6-links-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        assert!(!forward(&root, "rrbtd6://join/K7QPM3XD"), "no game running yet");
        let inbox = listen(&root).unwrap();
        assert!(forward(&root, "rrbtd6://join/K7QPM3XD"));
        assert_eq!(inbox.recv_timeout(Duration::from_secs(2)).unwrap(), "rrbtd6://join/K7QPM3XD");
        // The wrong key gets nothing in.
        let text = std::fs::read_to_string(root.join(INSTANCE)).unwrap();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        std::fs::write(root.join(INSTANCE), serde_json::json!({"port": v["port"], "key": "0".repeat(32)}).to_string()).unwrap();
        assert!(!forward(&root, "rrbtd6://join/K7QPM3XD"));
        assert!(inbox.recv_timeout(Duration::from_millis(300)).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}
