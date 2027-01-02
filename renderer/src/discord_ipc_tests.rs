//! A pretend Discord on a test pipe (Windows) or socket (macOS, Linux).
use super::*;
use std::sync::mpsc::{Receiver, Sender, channel};

#[cfg(unix)]
mod server {
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    pub type Conn = UnixStream;
    pub fn path(name: &str) -> PathBuf {
        // (Short: a socket's path has to fit in about 100 bytes.)
        let p = PathBuf::from(format!("/tmp/rtd6-{}-{name}", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p
    }
    pub struct Listener(UnixListener, PathBuf);
    impl Listener {
        pub fn new(path: &Path) -> Self {
            let _ = std::fs::remove_file(path);
            Self(UnixListener::bind(path).unwrap(), path.into())
        }
        pub fn accept(&self) -> Conn {
            self.0.accept().unwrap().0
        }
    }
    impl Drop for Listener {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.1);
        }
    }
}

#[cfg(windows)]
mod server {
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::FromRawHandle;
    use std::path::{Path, PathBuf};
    pub type Conn = std::fs::File;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateNamedPipeW(name: *const u16, open: u32, mode: u32, instances: u32, out: u32, input: u32, timeout: u32, security: *const u8) -> *mut std::ffi::c_void;
        fn ConnectNamedPipe(pipe: *mut std::ffi::c_void, overlapped: *mut u8) -> i32;
    }
    pub fn path(name: &str) -> PathBuf {
        PathBuf::from(format!(r"\\.\pipe\rusttd6-test-{}-{name}", std::process::id()))
    }
    /// The pipe's one instance, made before the game looks for it.
    pub struct Listener(std::cell::RefCell<Option<Conn>>);
    impl Listener {
        pub fn new(path: &Path) -> Self {
            let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
            // SAFETY: a terminated name; duplex byte pipe.
            let h = unsafe { CreateNamedPipeW(name.as_ptr(), 3, 0, 1, 65536, 65536, 0, std::ptr::null()) };
            assert!(h as isize != -1, "no pipe: {}", std::io::Error::last_os_error());
            // SAFETY: a new handle that only this File owns.
            Self(std::cell::RefCell::new(Some(unsafe { Conn::from_raw_handle(h) })))
        }
        pub fn accept(&self) -> Conn {
            use std::os::windows::io::AsRawHandle;
            let pipe = self.0.borrow_mut().take().unwrap();
            // SAFETY: the pipe's own handle. (Already connected is as good.)
            unsafe { ConnectNamedPipe(pipe.as_raw_handle(), std::ptr::null_mut()) };
            pipe
        }
    }
}

fn read_frame(c: &mut server::Conn) -> Option<(u32, String)> {
    let mut head = [0u8; 8];
    c.read_exact(&mut head).ok()?;
    let op = u32::from_le_bytes(head[..4].try_into().unwrap());
    let mut body = vec![0; u32::from_le_bytes(head[4..].try_into().unwrap()) as usize];
    c.read_exact(&mut body).ok()?;
    Some((op, String::from_utf8(body).unwrap()))
}

fn write_frame(c: &mut server::Conn, op: u32, body: &str) {
    let mut frame = op.to_le_bytes().to_vec();
    frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
    frame.extend_from_slice(body.as_bytes());
    c.write_all(&frame).unwrap();
}

#[derive(Debug)]
enum Seen {
    Hello(String),
    Activity(String, Instant),
    Gone,
}

/// One connection of the pretend Discord: the handshake, then every frame until the game leaves,
/// or until `updates` of them have been taken (it then quits, as Discord closing).
fn serve(listener: &server::Listener, seen: &Sender<Seen>, updates: usize) {
    let mut c = listener.accept();
    let Some((op, hello)) = read_frame(&mut c) else { return };
    assert_eq!(op, HANDSHAKE);
    seen.send(Seen::Hello(hello)).unwrap();
    write_frame(&mut c, FRAME, r#"{"cmd":"DISPATCH","evt":"READY"}"#);
    match read_frame(&mut c) {
        Some((FRAME, body)) => assert!(body.contains(r#""cmd":"SUBSCRIBE""#) && body.contains(r#""evt":"ACTIVITY_JOIN""#), "{body}"),
        _ => {
            seen.send(Seen::Gone).unwrap();
            return;
        }
    }
    for _ in 0..updates {
        match read_frame(&mut c) {
            Some((FRAME, body)) => {
                seen.send(Seen::Activity(body.clone(), Instant::now())).unwrap();
                // A test's friend takes the invite at once.
                match body.split_once(r#""join":""#).and_then(|(_, r)| r.split_once('"')) {
                    Some((code, _)) => write_frame(&mut c, FRAME, &format!(r#"{{"cmd":"DISPATCH","data":{{"secret":"{code}"}},"evt":"ACTIVITY_JOIN","nonce":null}}"#)),
                    None => write_frame(&mut c, FRAME, "{}"),
                }
            }
            _ => {
                seen.send(Seen::Gone).unwrap();
                return;
            }
        }
    }
}

fn discord(name: &str, sessions: Vec<usize>) -> (PathBuf, Receiver<Seen>) {
    let path = server::path(name);
    let (tx, rx) = channel();
    let (ready_tx, ready) = channel();
    let at = path.clone();
    std::thread::spawn(move || {
        let mut up = Some(ready_tx);
        for updates in sessions {
            let listener = server::Listener::new(&at);
            if let Some(up) = up.take() {
                up.send(()).unwrap();
            }
            serve(&listener, &tx, updates);
        }
    });
    ready.recv().unwrap();
    (path, rx)
}

fn config(path: PathBuf) -> Config {
    Config { app_id: "123".into(), paths: vec![path], retry: Duration::from_millis(100), interval: Duration::from_millis(300), tick: Duration::from_millis(10) }
}

fn activity(details: &str, state: &str, timer: &str) -> Activity {
    Activity { details: details.into(), state: state.into(), timer: timer.into(), invite: None }
}

fn next(rx: &Receiver<Seen>) -> Seen {
    rx.recv_timeout(Duration::from_secs(10)).expect("nothing from the game")
}

fn update(rx: &Receiver<Seen>) -> (String, Instant) {
    match next(rx) {
        Seen::Activity(body, at) => (body, at),
        other => panic!("expected an update, got {other:?}"),
    }
}

fn start_of(body: &str) -> &str {
    body.split("\"start\":").nth(1).unwrap().split('}').next().unwrap()
}

#[test]
fn connects_updates_and_keeps_to_the_rate() {
    let (path, rx) = discord("updates", vec![100]);
    let p = Presence::start(config(path)).unwrap();
    p.set(Some(activity("Playing Monkey Meadow (Beginner)", "Easy, round 1", "match")));
    let Seen::Hello(hello) = next(&rx) else { panic!("no handshake") };
    assert_eq!(hello, r#"{"v":1,"client_id":"123"}"#);
    let (first, at) = update(&rx);
    assert!(first.contains(r#""cmd":"SET_ACTIVITY""#) && first.contains(r#""details":"Playing Monkey Meadow (Beginner)""#), "{first}");
    assert!(first.contains(r#""state":"Easy, round 1""#) && first.contains(r#""large_image":"logo""#), "{first}");
    // Several changes inside one interval: only the newest goes, after the interval, with the
    // match's timer unchanged.
    for round in 2..6 {
        p.set(Some(activity("Playing Monkey Meadow (Beginner)", &format!("Easy, round {round}"), "match")));
    }
    let (second, later) = update(&rx);
    assert!(second.contains("round 5"), "{second}");
    assert!(later - at >= Duration::from_millis(290), "{:?}", later - at);
    assert_eq!(start_of(&first), start_of(&second));
    // The same again: nothing is sent.
    p.set(Some(activity("Playing Monkey Meadow (Beginner)", "Easy, round 5", "match")));
    assert!(rx.recv_timeout(Duration::from_millis(600)).is_err());
}

#[test]
fn an_invite_goes_out_and_the_code_comes_back() {
    let (path, rx) = discord("invite", vec![100]);
    let p = Presence::start(config(path)).unwrap();
    let invite = Invite { code: "K7QPM3XD".into(), players: 2, max: 4 };
    p.set(Some(Activity { invite: Some(invite), ..activity("Private Co-op Lobby", "2 players", "lobby") }));
    assert!(matches!(next(&rx), Seen::Hello(_)));
    let (body, _) = update(&rx);
    assert!(body.contains(r#""size":[2,4]"#) && body.contains(r#""secrets":{"join":"K7QPM3XD"}"#), "{body}");
    assert_eq!(body.matches("K7QPM3XD").count(), 1, "{body}");
    let until = Instant::now() + Duration::from_secs(5);
    let code = loop {
        if let Some(code) = p.joined() { break code; }
        assert!(Instant::now() < until, "the taken invite never arrived");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(code, "K7QPM3XD");
    assert_eq!(p.joined(), None);
    // The match starts: no invite any more.
    p.set(Some(activity("Easy on Monkey Meadow", "", "match")));
    let (body, _) = update(&rx);
    assert!(!body.contains("secrets") && !body.contains("party"), "{body}");
}

#[test]
fn only_a_taken_invite_is_a_join() {
    assert_eq!(join_event(r#"{"cmd":"SUBSCRIBE","data":{"evt":"ACTIVITY_JOIN"},"evt":null,"nonce":"join"}"#), None);
    assert_eq!(join_event(r#"{"cmd":"SET_ACTIVITY","data":{"secrets":{"join":"ABC"}},"evt":null}"#), None);
    assert_eq!(join_event(r#"{"cmd":"DISPATCH","data":{"secret":"ABC"},"evt":"ACTIVITY_JOIN"}"#).as_deref(), Some("ABC"));
    assert_eq!(join_event(""), None);
}

#[test]
fn off_takes_it_away_at_once_and_on_brings_it_back() {
    let (path, rx) = discord("off", vec![100, 100]);
    let p = Presence::start(Config { interval: Duration::from_millis(100), tick: Duration::from_secs(5), ..config(path) }).unwrap();
    p.set(Some(activity("In the menus", "", "menu")));
    assert!(matches!(next(&rx), Seen::Hello(_)));
    let (body, _) = update(&rx);
    assert!(!body.contains("\"state\""), "{body}");
    let off = Instant::now();
    p.set(None);
    assert!(matches!(next(&rx), Seen::Gone));
    // (Not at the next 5 s look.)
    assert!(off.elapsed() < Duration::from_secs(2), "{:?}", off.elapsed());
    p.set(Some(activity("In the menus", "", "menu")));
    assert!(matches!(next(&rx), Seen::Hello(_)));
    update(&rx);
}

#[test]
fn discord_restarted_gets_the_status_again() {
    let (path, rx) = discord("restart", vec![1, 100]);
    let p = Presence::start(config(path)).unwrap();
    p.set(Some(activity("Trophy Store", "", "trophy")));
    assert!(matches!(next(&rx), Seen::Hello(_)));
    update(&rx);
    assert!(matches!(next(&rx), Seen::Hello(_)));
    assert!(update(&rx).0.contains("Trophy Store"));
}

#[test]
fn no_discord_is_silent_and_one_started_later_is_found() {
    let path = server::path("later");
    let p = Presence::start(config(path)).unwrap();
    let called = Instant::now();
    for _ in 0..1000 {
        p.set(Some(activity("Choosing a map", "", "maps")));
    }
    assert!(called.elapsed() < Duration::from_millis(500), "the game waited: {:?}", called.elapsed());
    std::thread::sleep(Duration::from_millis(300));
    let (_, rx) = discord("later", vec![100]);
    assert!(matches!(next(&rx), Seen::Hello(_)));
    assert!(update(&rx).0.contains("Choosing a map"));
}

#[test]
fn without_an_application_id_nothing_starts() {
    assert!(Presence::start(Config::new("")).is_none());
}

#[test]
fn text_is_escaped_and_cut_to_discords_limits() {
    let long = "x".repeat(200);
    let body = set_activity(&activity("a \"b\" \\ c\n", &long, ""), 5, 1, 2);
    assert!(body.contains(r#""details":"a \"b\" \\ c\u000a""#), "{body}");
    assert!(body.contains(&format!("\"state\":\"{}\"", "x".repeat(128))), "{body}");
    assert!(!set_activity(&activity("x", "", ""), 0, 1, 1).contains("details"));
}

#[test]
fn flatpak_and_snap_places_are_looked_in() {
    let all = socket_paths(&[PathBuf::from("/run/user/1")]);
    for p in ["discord-ipc-0", "discord-ipc-9", "app/com.discordapp.Discord/discord-ipc-0", "snap.discord/discord-ipc-0"] {
        assert!(all.contains(&PathBuf::from("/run/user/1").join(p)), "{p}");
    }
    assert!(paths().len() >= 10);
}
