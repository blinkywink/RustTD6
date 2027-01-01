//! A game run that ends in a crash. The launcher starts the game through a small supervisor
//! (`--supervise`, a copy of itself so the installed launcher stays replaceable): it runs the game,
//! waits, and when the game ends other than by a normal quit (a non-zero exit code, a signal: a
//! panic, a native crash, an abort) it says so in the installer's window:
//! "Looks like RustTD6 crashed. Would you like to send a crash report?", a "Send crash report" box
//! (on), "What's included", "Close RustTD6" and "Reopen RustTD6".
//!
//! The report is the game's own `logs/crash-<seconds>.txt` when its panic hook wrote one; for a
//! crash that left none (a native crash, an abort) one is made here from the exit status and the
//! game log's last lines. Either way it passes redact.rs again before it is shown or sent: no name,
//! home folder, address or token. It is only sent when the box is ticked and a URL is configured
//! (`RRBTD6_CRASH_REPORT_URL`, or `crash_report_url` in rrbtd6.json; empty there: the report stays on
//! disk and the dialog says so). The default is the rooms Worker's /crash route (web/rooms/worker.js).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::Duration;

use crate::crash_notice;
use crate::crash_report;

/// Biggest report body sent; a longer one is cut at its start (the newest log lines matter most).
pub const MAX_BODY: usize = 120 << 10;

// ---------------------------------------------------------------- detection

/// Why a run counts as a crash: None for a normal quit (exit code 0).
pub fn classify(code: Option<i32>, signal: Option<i32>) -> Option<String> {
    if let Some(sig) = signal {
        let name = match sig {
            4 => " (SIGILL)",
            6 => " (SIGABRT)",
            7 | 10 => " (SIGBUS)",
            8 => " (SIGFPE)",
            11 => " (SIGSEGV)",
            9 => " (SIGKILL)",
            _ => "",
        };
        return Some(format!("killed by signal {sig}{name}"));
    }
    match code {
        Some(0) => None,
        Some(c) => {
            let hex = c as u32;
            let name = match hex {
                0xC000_0005 => " (access violation)",
                0xC000_0409 => " (stack buffer overrun / abort)",
                0xC000_00FD => " (stack overflow)",
                0xC000_0374 => " (heap corruption)",
                0xC000_001D => " (illegal instruction)",
                0xC000_0094 | 0xC000_0095 => " (integer error)",
                0x65 => " (Rust panic)",
                _ => "",
            };
            Some(if hex >= 0x8000_0000 { format!("exit code 0x{hex:08X}{name}") } else { format!("exit code {c}{name}") })
        }
        None => Some("ended without an exit code".to_owned()),
    }
}

pub fn classify_status(status: &ExitStatus) -> Option<String> {
    #[cfg(unix)]
    let signal = std::os::unix::process::ExitStatusExt::signal(status);
    #[cfg(not(unix))]
    let signal = None;
    classify(status.code(), signal)
}

// ---------------------------------------------------------------- report

/// The game's report written at or after `since` (seconds), the newest one; its path and text.
pub fn game_report_since(install: &Path, since: u64) -> Option<(PathBuf, String)> {
    let dir = crash_notice::dir(install);
    let newest = fs::read_dir(&dir)
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|n| Some((crash_notice::order(&n)?, n)))
        .filter(|((secs, _), _)| *secs >= since)
        .max()?;
    let path = dir.join(newest.1);
    let text = fs::read_to_string(&path).ok()?;
    Some((path, text))
}

/// Names of the installed mods (folders under `<install>/mods`).
pub fn mod_list(install: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(install.join("mods"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

/// A report for a crash that left none: the exit status, and the game log's last lines.
pub fn synthesize(install: &Path, why: &str) -> String {
    let log = crash_report::tail(&crash_notice::dir(install).join("game.log"), crash_report::LOG_LINES);
    let mut text = crash_report::report(&crash_report::Report {
        version: crate::APP_VERSION.trim(),
        os: &crash_report::os_line(),
        thread: "unknown",
        error: &format!("The game closed unexpectedly: {why}.\nNo panic message was written (a native crash or an abort)."),
        backtrace: "",
        log: log.as_deref(),
    });
    text = text.replacen(crash_report::FIRST_LINE, "RustTD6 crash report (made by the launcher: the game left none). It stays on this computer unless you send it.", 1);
    text.replace("log (setup.log couldn't be read)", "log: none")
        .replace("log lines (setup.log):", "game log lines:")
}

/// What is sent (and shown in "What's included"): the report text with the exit status and the mod
/// list added when it lacks them, everything personal replaced, cut to `MAX_BODY`.
pub fn prepare(text: &str, why: &str, mods: &[String], cx: &crate::redact::Context) -> String {
    let mut out = String::new();
    out.push_str(text.trim_end());
    out.push('\n');
    if !has_field(text, "exit:") {
        out.push_str(&format!("\nexit: {why}\n"));
    }
    if !has_field(text, "mods:") {
        out.push_str(&format!("mods: {}\n", if mods.is_empty() { "none".to_owned() } else { mods.join(", ") }));
    }
    let out = crate::redact::redact_with(&out, cx);
    if out.len() <= MAX_BODY {
        return out;
    }
    let mut cut = out.len() - MAX_BODY;
    while !out.is_char_boundary(cut) {
        cut += 1;
    }
    format!("(cut)\n{}", &out[cut..])
}

fn has_field(text: &str, name: &str) -> bool {
    text.lines().any(|l| l.starts_with(name))
}

/// The JSON body for the server: the fields it files and dedupes by, plus the whole report.
pub fn payload(report: &str) -> String {
    let field = |name: &str| report.lines().find_map(|l| l.strip_prefix(name)).map(|v| v.trim().to_owned()).unwrap_or_default();
    serde_json::json!({
        "format": 1,
        "version": field("version:"),
        "os": field("os:"),
        "gpu": field("gpu:"),
        "mode": field("mode:"),
        "map": field("map:"),
        "report": report,
    })
    .to_string()
}

// ---------------------------------------------------------------- sending

#[derive(Debug, PartialEq)]
pub enum SendError {
    /// No URL configured: the report stays on disk.
    NoEndpoint,
    /// The server refused it (the status) or couldn't be reached.
    Failed(String),
}

/// The crash route of the rooms Worker (web/rooms). An empty `crash_report_url` in rrbtd6.json turns
/// sending off (the report stays on disk).
pub const DEFAULT_URL: &str = "https://rusttd6-rooms.thetrueblue27.workers.dev/crash";

/// Where reports are sent: the environment, then rrbtd6.json, then the default. None when turned off or not http(s).
pub fn endpoint(install: &Path) -> Option<String> {
    let from_env = std::env::var("RRBTD6_CRASH_REPORT_URL").ok();
    let from_file = || {
        let text = fs::read_to_string(install.join("rrbtd6.json")).ok()?;
        serde_json::from_str::<serde_json::Value>(&text).ok()?["crash_report_url"].as_str().map(str::to_owned)
    };
    let url = from_env.filter(|u| !u.trim().is_empty()).or_else(from_file).unwrap_or_else(|| DEFAULT_URL.to_owned());
    let url = url.trim().to_owned();
    (url.starts_with("https://") || url.starts_with("http://")).then_some(url)
}

/// POSTs `body` (JSON) to `url`. An empty URL sends nothing.
pub fn send(url: &str, body: &str) -> Result<(), SendError> {
    if url.trim().is_empty() {
        return Err(SendError::NoEndpoint);
    }
    let mut b = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(10)).timeout(Duration::from_secs(20));
    if let Some(p) = crate::system::proxy().and_then(|p| ureq::Proxy::new(&p).ok()) {
        b = b.proxy(p);
    }
    match b.build().post(url).set("Content-Type", "application/json").send_string(body) {
        Ok(_) => Ok(()),
        Err(ureq::Error::Status(code, _)) => Err(SendError::Failed(format!("the server answered {code}"))),
        Err(e) => Err(SendError::Failed(e.to_string().chars().take(120).collect())),
    }
}

// ---------------------------------------------------------------- the dialog

const SEND_LABEL: &str = "Send crash report";
const ASK: &str = "Looks like RustTD6 crashed. Would you like to send a crash report?";

/// The text of "What's included".
pub fn included(report: &str, url: Option<&str>, path: &Path) -> String {
    let lines = report.lines().count();
    let mut s = format!(
        "The report has the RustTD6 version, your system (OS and architecture), your graphics card when known, the error message and its backtrace, the last {} lines of the game's log, the mode and map when known, and the names of your installed mods.\n\n\
         Your user name, home folder, IP addresses, room codes and tokens are replaced before anything is shown or sent ({lines} lines).\n\n",
        crash_report::LOG_LINES
    );
    match url {
        Some(_) => s.push_str("With the box ticked it is sent to the RustTD6 crash report server."),
        None => s.push_str("Sending is turned off, so the report stays on this computer."),
    }
    s.push_str(&format!("\nThe file: {}", crate::redact::redact(&path.display().to_string())));
    s
}

/// Shows the dialog until Close or Reopen; true when Reopen was chosen. Sends the report when the
/// box is ticked at that point.
fn dialog(install: &Path, path: &Path, report: &str) -> bool {
    let url = endpoint(install);
    let mut ticked = true;
    loop {
        let body = format!(
            "{ASK}\n\n{}",
            if url.is_some() { "It has the version, your system, the error and the last log lines, without your name or addresses." } else { "Sending is turned off: the report stays on this computer." }
        );
        let (choice, boxes) = crate::ui::ask_checks("RustTD6 crashed", &body, &[(SEND_LABEL, ticked)], &["Reopen RustTD6", "What's included", "Close RustTD6"]);
        ticked = boxes.first().copied().unwrap_or(ticked);
        if choice == 1 {
            crate::ui::ask("What's included in the crash report", &included(report, url.as_deref(), path), &["Back"]);
            continue;
        }
        if ticked {
            match &url {
                Some(url) => match send(url, &payload(report)) {
                    Ok(()) => crate::log("Crash report sent."),
                    Err(e) => crate::log(&format!("Crash report not sent: {e:?}")),
                },
                None => crate::log("Crash report not sent: no server is configured; it is saved on this computer."),
            }
        }
        return choice == 0;
    }
}

// ---------------------------------------------------------------- running the game

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The game, started the way the launcher always starts it (log file, `--from-launcher`, the room link).
pub fn game_command(install: &Path, program: &Path, link: Option<&str>) -> Command {
    let mut cmd = Command::new(program);
    cmd.arg("--from-launcher").args(link).current_dir(install).stdin(Stdio::null());
    crate::game_output(&mut cmd, install);
    cmd
}

/// What to do when the game's program doesn't start (`there`: its file still exists).
fn not_started(there: bool) -> &'static str {
    match (cfg!(windows), there) {
        (true, true) => "Windows or an antivirus program stopped the game from starting. Allow RustTD6's folder in your antivirus, then press Try again.",
        (true, false) => "The game's program file is gone, which usually means an antivirus program removed it. Allow RustTD6's folder in your antivirus, press Close and start RustTD6 again: it downloads the file again.",
        (false, true) => "The system didn't let the game start. Check that RustTD6's folder isn't on a drive that forbids running programs, then press Try again.",
        (false, false) => "The game's program file is gone. Press Close and start RustTD6 again: it downloads the file again.",
    }
}

/// `--supervise`: run the game, and offer the report when it crashes; Reopen runs it again.
pub fn supervise(install: &Path, link: Option<&str>) {
    let program = install.join(crate::GAME);
    if std::env::args().any(|a| a == "--then-check") {
        crate::start_check_behind(install);
    }
    loop {
        let started = now();
        let mut child = match game_command(install, &program, link).spawn() {
            Ok(c) => c,
            Err(e) => {
                crate::log(&format!("Couldn't start {} ({e})", crate::GAME));
                // The launcher has already ended: without a word here, nothing at all would happen.
                if !crate::unattended() && crate::ui::ask("RustTD6 couldn't start", not_started(program.is_file()),
                    if program.is_file() { &["Try again", "Close"] } else { &["Close"] }) == 0 && program.is_file()
                {
                    continue;
                }
                crate::ui::close();
                return;
            }
        };
        let Ok(status) = child.wait() else { return };
        let Some(why) = classify_status(&status) else { return };
        crate::log(&format!("The game crashed: {why}"));
        crate::note_check(install, "the last run crashed");
        if crate::unattended() {
            return;
        }
        let (path, text) = match game_report_since(install, started) {
            Some(found) => found,
            None => {
                let text = synthesize(install, &why);
                match crash_report::write(&crash_notice::dir(install), now(), &crate::redact::redact(&text)) {
                    Ok(path) => (path, text),
                    Err(_) => (crash_notice::dir(install).join("crash.txt"), text),
                }
            }
        };
        // Said now; the next start doesn't offer the same report again.
        crash_notice::mark_seen(&path);
        let report = prepare(&text, &why, &mod_list(install), &crate::redact::Context::from_env());
        let reopen = dialog(install, &path, &report);
        crate::ui::close();
        if !reopen {
            return;
        }
    }
}

/// Starts the game under a supervisor so a crash gets the dialog; false when that couldn't be set up
/// (the caller starts the game directly).
/// `check`: the supervisor also starts the files' check behind the game.
pub fn launch_supervised(install: &Path, link: Option<&str>, check: bool) -> bool {
    if crate::unattended() {
        return false;
    }
    let Ok(me) = std::env::current_exe() else { return false };
    // Windows can't replace a running exe, so the supervisor runs from a temporary copy.
    #[cfg(windows)]
    let program = {
        let dir = std::env::temp_dir();
        clean_old_supervisors(&dir);
        let copy = dir.join(format!("rrbtd6-supervisor-{}.exe", std::process::id()));
        if fs::copy(&me, &copy).is_err() {
            return false;
        }
        copy
    };
    #[cfg(not(windows))]
    let program = me;
    let mut cmd = Command::new(program);
    cmd.args(check.then_some("--then-check")).arg("--supervise").args(link).current_dir(install).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000 | 0x0000_0008); // no console, detached
    }
    cmd.spawn().is_ok()
}

#[cfg(windows)]
fn clean_old_supervisors(dir: &Path) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = e.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("rrbtd6-supervisor-") && name.ends_with(".exe") {
            let _ = fs::remove_file(e.path()); // fails while that supervisor still runs
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn cx() -> crate::redact::Context {
        crate::redact::Context { homes: vec!["C:\\Users\\Jordan Smith".into()], users: vec!["Jordan".into()] }
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rrbtd6-session-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn a_normal_quit_is_not_a_crash_and_everything_else_is() {
        assert_eq!(classify(Some(0), None), None);
        assert_eq!(classify(Some(101), None).unwrap(), "exit code 101 (Rust panic)");
        assert_eq!(classify(Some(0xC0000005u32 as i32), None).unwrap(), "exit code 0xC0000005 (access violation)");
        assert_eq!(classify(Some(0xC0000409u32 as i32), None).unwrap(), "exit code 0xC0000409 (stack buffer overrun / abort)");
        assert_eq!(classify(None, Some(11)).unwrap(), "killed by signal 11 (SIGSEGV)");
        assert_eq!(classify(None, Some(6)).unwrap(), "killed by signal 6 (SIGABRT)");
        assert!(classify(None, None).is_some());
    }

    #[test]
    fn real_exit_statuses_are_classified() {
        let (ok, bad) = if cfg!(windows) {
            (Command::new("cmd").args(["/C", "exit 0"]).status().unwrap(), Command::new("cmd").args(["/C", "exit 3"]).status().unwrap())
        } else {
            (Command::new("sh").args(["-c", "exit 0"]).status().unwrap(), Command::new("sh").args(["-c", "exit 3"]).status().unwrap())
        };
        assert_eq!(classify_status(&ok), None);
        assert_eq!(classify_status(&bad).unwrap(), "exit code 3");
    }

    #[test]
    fn only_a_report_from_this_run_is_taken() {
        let install = temp("since");
        let logs = crash_notice::dir(&install);
        fs::create_dir_all(&logs).unwrap();
        fs::write(logs.join("crash-1700000000.txt"), "old").unwrap();
        assert!(game_report_since(&install, 1700000001).is_none());
        fs::write(logs.join("crash-1700000005.txt"), "new").unwrap();
        fs::write(logs.join("crash-1700000005-1.txt"), "newer").unwrap();
        let (path, text) = game_report_since(&install, 1700000001).unwrap();
        assert!(path.ends_with("crash-1700000005-1.txt") && text == "newer");
        let _ = fs::remove_dir_all(install);
    }

    #[test]
    fn a_crash_without_a_report_gets_one_from_the_exit_and_the_log() {
        let install = temp("synth");
        fs::create_dir_all(install.join("mods/alpha")).unwrap();
        fs::create_dir_all(install.join("mods/beta")).unwrap();
        fs::write(install.join("mods/readme.txt"), "x").unwrap();
        let logs = crash_notice::dir(&install);
        fs::create_dir_all(&logs).unwrap();
        let log: String = (0..300).map(|i| format!("game line {i}\n")).collect();
        fs::write(logs.join("game.log"), log).unwrap();
        let text = synthesize(&install, "exit code 0xC0000005 (access violation)");
        assert!(text.contains("The game closed unexpectedly: exit code 0xC0000005"), "{text}");
        assert!(text.contains("version: ") && text.contains("os: "), "{text}");
        assert!(text.contains("game log lines:\ngame line 100\n") && text.trim_end().ends_with("game line 299"), "{text}");
        assert_eq!(mod_list(&install), ["alpha", "beta"]);
        let _ = fs::remove_dir_all(install);
    }

    #[test]
    fn the_prepared_report_has_no_names_paths_or_addresses() {
        let text = "version: 0.870\nos: windows x86_64\ngpu: NVIDIA\nmode: Standard\nmap: Logs\n\nerror:\nfailed C:\\Users\\Jordan Smith\\RustTD6\\x for Jordan\n\nlast 2 log lines:\nconnected to 203.0.113.9:4000\nroom rrbtd6://join/ABCD-EFGH token=abc123\n";
        let out = prepare(text, "exit code 101", &["alpha".into()], &cx());
        for private in ["Jordan", "Smith", "203.0.113.9", "ABCD-EFGH", "abc123"] {
            assert!(!out.contains(private), "{private} in\n{out}");
        }
        assert!(out.contains("version: 0.870") && out.contains("mode: Standard") && out.contains("exit: exit code 101") && out.contains("mods: alpha"), "{out}");
        // A field the report already has isn't added twice.
        let again = prepare(&out, "exit code 101", &[], &cx());
        assert_eq!(again.matches("mods:").count(), 1);
        // A huge report keeps its end.
        let big = format!("{}\nthe end\n", "line\n".repeat(60_000));
        let cut = prepare(&big, "x", &[], &cx());
        assert!(cut.len() <= MAX_BODY + 200 && cut.contains("the end") && cut.starts_with("(cut)"));
    }

    #[test]
    fn the_payload_names_its_fields() {
        let p: serde_json::Value = serde_json::from_str(&payload("version: 0.870\nos: linux x86_64\ngpu: Mesa\nmode: Standard\nmap: Logs\nerror:\nx\n")).unwrap();
        assert_eq!(p["version"], "0.870");
        assert_eq!(p["os"], "linux x86_64");
        assert_eq!(p["map"], "Logs");
        assert!(p["report"].as_str().unwrap().contains("error:"));
    }

    /// One request on a local port; replies with `status` and returns what was received.
    fn serve(status: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/crash", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            let (mut sock, _) = listener.accept().unwrap();
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            loop {
                let n = sock.read(&mut chunk).unwrap();
                buf.extend_from_slice(&chunk[..n]);
                let text = String::from_utf8_lossy(&buf).to_string();
                if let Some(split) = text.find("\r\n\r\n") {
                    let len = text.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap())).unwrap_or(0);
                    if buf.len() >= split + 4 + len {
                        break;
                    }
                }
                if n == 0 {
                    break;
                }
            }
            sock.write_all(format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes()).unwrap();
            String::from_utf8_lossy(&buf).to_string()
        });
        (url, handle)
    }

    #[test]
    fn the_client_posts_json_and_reports_refusals() {
        let (url, server) = serve("200 OK");
        assert_eq!(send(&url, &payload("version: 1\nerror:\nboom\n")), Ok(()));
        let got = server.join().unwrap();
        assert!(got.starts_with("POST /crash HTTP/1.1"), "{got}");
        assert!(got.to_ascii_lowercase().contains("content-type: application/json"), "{got}");
        assert!(got.contains("\"report\"") && got.contains("boom"), "{got}");
        let (url, server) = serve("429 Too Many Requests");
        assert_eq!(send(&url, "{}"), Err(SendError::Failed("the server answered 429".into())));
        server.join().unwrap();
        assert_eq!(send("", "{}"), Err(SendError::NoEndpoint));
        assert!(matches!(send("http://127.0.0.1:1/x", "{}"), Err(SendError::Failed(_))));
    }

    #[test]
    fn the_endpoint_is_empty_by_default() {
        let install = temp("endpoint");
        // (Only this test touches the variable.)
        unsafe { std::env::remove_var("RRBTD6_CRASH_REPORT_URL") };
        assert_eq!(endpoint(&install).as_deref(), Some(DEFAULT_URL));
        fs::write(install.join("rrbtd6.json"), r#"{"crash_report_url": ""}"#).unwrap();
        assert_eq!(endpoint(&install), None);
        fs::write(install.join("rrbtd6.json"), r#"{"crash_report_url": "ftp://x"}"#).unwrap();
        assert_eq!(endpoint(&install), None);
        fs::write(install.join("rrbtd6.json"), r#"{"crash_report_url": "https://example.test/crash"}"#).unwrap();
        assert_eq!(endpoint(&install).as_deref(), Some("https://example.test/crash"));
        unsafe { std::env::set_var("RRBTD6_CRASH_REPORT_URL", "http://127.0.0.1:9/c") };
        assert_eq!(endpoint(&install).as_deref(), Some("http://127.0.0.1:9/c"));
        unsafe { std::env::remove_var("RRBTD6_CRASH_REPORT_URL") };
        let _ = fs::remove_dir_all(install);
    }

    #[test]
    fn the_included_view_says_where_the_report_stays() {
        let p = Path::new("logs/crash-1.txt");
        assert!(included("a\nb\n", None, p).contains("stays on this computer"));
        assert!(included("a\nb\n", Some("https://x"), p).contains("is sent to the RustTD6 crash report server"));
    }
}
