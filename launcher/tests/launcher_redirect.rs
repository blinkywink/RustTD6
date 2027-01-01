//! The repository was renamed (rrbtd6 to RustTD6), and GitHub answers the old address with a redirect;
//! its release files are redirects to another server anyway. The built launcher of an installed game
//! finds a made-up newer release behind redirects, downloads it and starts the new game.
//! (Debug builds only: those read RRBTD6_TEST_RELEASE.)
#![cfg(all(target_os = "linux", debug_assertions))]

use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const API: &str = "application/json";

enum Answer {
    Redirect(u16, String),
    File(&'static str, Vec<u8>),
}

/// Answers each path as listed, anything else with 404. `asked` lists the paths in order.
fn serve(listener: TcpListener, answers: HashMap<String, Answer>, asked: Arc<Mutex<Vec<String>>>) {
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines().map_while(Result::ok);
            let Some(path) = lines.next().and_then(|l| l.split(' ').nth(1).map(str::to_owned)) else { continue };
            lines.take_while(|l| !l.is_empty()).for_each(drop);
            asked.lock().unwrap().push(path.clone());
            let (head, body) = match answers.get(&path) {
                Some(Answer::Redirect(code, to)) => (format!("{code} Moved\r\nLocation: {to}"), &b""[..]),
                Some(Answer::File(kind, body)) => (format!("200 OK\r\nContent-Type: {kind}"), &body[..]),
                None => ("404 Not Found".to_owned(), &b""[..]),
            };
            let _ = write!(stream, "HTTP/1.1 {head}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = stream.write_all(body);
        }
    });
}

fn tools_zip() -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, text) in [("tools/extract_all.py", "new tools"), ("tools/requirements.txt", "none\n")] {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn write(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

#[test]
fn an_update_behind_redirects_is_found_downloaded_and_started() {
    let base = std::env::temp_dir().join(format!("rrbtd6-redirect-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (dir, btd6) = (base.join("RustTD6"), base.join("Bloons TD 6"));
    write(&btd6.join("GameAssembly.dll"), b"made up");
    write(&dir.join("rrbtd6.json"), serde_json::json!({ "game": btd6 }).to_string().as_bytes());
    write(&dir.join("version.json"), br#"{"build": 1, "version": "0.876"}"#);
    write(&dir.join("local_extracted/game/game.json"), b"{}");
    write(&dir.join("local_extracted/assets_version.json"), b"{}");
    write(&dir.join("tools/extract_all.py"), b"old tools");
    write(&dir.join("tools/requirements.txt"), b"none\n");
    let program = |says: &str| format!("#!/bin/sh\necho {says} > started.txt\n").into_bytes();
    write(&dir.join("rrbtd6"), &program("old"));
    std::fs::copy(env!("CARGO_BIN_EXE_rrbtd6-launcher"), dir.join("rrbtd6-launcher")).unwrap();
    std::fs::set_permissions(dir.join("rrbtd6"), std::fs::Permissions::from_mode(0o755)).unwrap();

    // As GitHub does it: api.github.com moves the old name's release to an address with the repository's number
    // (301), and every release file is sent on to a storage server (302), here a second port.
    let (github, storage) = (TcpListener::bind("127.0.0.1:0").unwrap(), TcpListener::bind("127.0.0.1:0").unwrap());
    let at = |l: &TcpListener| format!("http://{}", l.local_addr().unwrap());
    let (github_at, storage_at) = (at(&github), at(&storage));
    let mut files = vec![("rrbtd6-linux", program("new")), ("rrbtd6-tools.zip", tools_zip())];
    let sha: serde_json::Map<_, _> = files.iter()
        .map(|(name, bytes)| (name.to_string(), Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect::<String>().into()))
        .collect();
    files.push(("version.json", serde_json::json!({ "build": 2, "version": "0.877", "sha256": sha }).to_string().into_bytes()));
    // The names installed launchers look for: they stay the old ones.
    let listed: Vec<_> = files.iter()
        .map(|(name, bytes)| serde_json::json!({ "name": name, "size": bytes.len(), "browser_download_url": format!("{github_at}/new/releases/download/{name}") }))
        .collect();
    let mut moved = HashMap::from([
        ("/repos/old/releases/latest".to_owned(), Answer::Redirect(301, format!("{github_at}/repositories/1/releases/latest"))),
        ("/repositories/1/releases/latest".to_owned(), Answer::File(API, serde_json::json!({ "assets": listed }).to_string().into_bytes())),
    ]);
    let mut stored = HashMap::new();
    for (name, bytes) in files {
        moved.insert(format!("/new/releases/download/{name}"), Answer::Redirect(302, format!("{storage_at}/stored/{name}?sig=1")));
        stored.insert(format!("/stored/{name}?sig=1"), Answer::File("application/octet-stream", bytes));
    }
    let asked = Arc::new(Mutex::new(Vec::new()));
    serve(github, moved, asked.clone());
    serve(storage, stored, asked.clone());

    let mut child = Command::new(dir.join("rrbtd6-launcher"))
        .args(["--here", "--unattended"])
        .current_dir(&dir)
        .env("HOME", &base)
        .env("RRBTD6_TEST_RELEASE", format!("{github_at}/repos/old/releases/latest"))
        .env_remove("XDG_DATA_HOME").env_remove("DISPLAY").env_remove("WAYLAND_DISPLAY")
        .env_remove("HTTPS_PROXY").env_remove("https_proxy").env_remove("HTTP_PROXY").env_remove("http_proxy")
        .env_remove("ALL_PROXY").env_remove("all_proxy")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let began = Instant::now();
    while child.try_wait().unwrap().is_none() && began.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let out = child.wait_with_output().unwrap();
    let said = format!("{}{}\nasked: {:?}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr), asked.lock().unwrap());
    assert!(out.status.success(), "{said}");
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_default();
    while read("started.txt").trim().is_empty() && began.elapsed() < Duration::from_secs(80) {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(read("started.txt").trim(), "new", "{said}");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&read("version.json")).unwrap()["build"], 2, "{said}");
    assert_eq!(read("tools/extract_all.py"), "new tools", "{said}");
    let _ = std::fs::remove_dir_all(base);
}
