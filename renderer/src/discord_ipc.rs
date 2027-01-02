//! Discord Rich Presence over Discord's local connection (a named pipe on Windows, a socket on
//! macOS and Linux): no internet connection of the game's own, and nothing but the two lines, the
//! logo and a timer. All of it happens on one thread of its own; the game only hands over the text.
//! std only, so it also builds and tests by itself: `rustc --test --edition 2024 discord_ipc.rs`.

use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The key of the logo uploaded to the Discord application (Rich Presence > Art Assets).
pub const LOGO: &str = "logo";

const HANDSHAKE: u32 = 0;
const FRAME: u32 = 1;
const CLOSE: u32 = 2;
const PING: u32 = 3;
const PONG: u32 = 4;
/// Nothing Discord sends is near this; more is a broken stream.
const MAX_FRAME: usize = 1 << 20;

/// What the status says. `details` is the first line, `state` the second; the timer counts from the
/// last change of `timer` (a match keeps its timer as its rounds go by).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Activity {
    pub details: String,
    pub state: String,
    pub timer: String,
    /// A co-op lobby friends can be invited to from Discord.
    pub invite: Option<Invite>,
}

/// An open lobby. Discord hands `code` to whoever takes an invite sent from there.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Invite {
    pub code: String,
    pub players: usize,
    pub max: usize,
}

pub struct Config {
    pub app_id: String,
    pub paths: Vec<PathBuf>,
    /// Between tries while Discord isn't there.
    pub retry: Duration,
    /// The least time between two updates.
    pub interval: Duration,
    /// How often the connection is looked at.
    pub tick: Duration,
}

impl Config {
    pub fn new(app_id: &str) -> Self {
        Self { app_id: app_id.into(), paths: paths(), retry: Duration::from_secs(30), interval: Duration::from_secs(15), tick: Duration::from_secs(1) }
    }
}

#[derive(Default)]
struct Wanted {
    /// None: the status is off. The second value: when its timer started (seconds since 1970).
    activity: Option<(Activity, u64)>,
    /// The code of an invite the player took in Discord, until the game asks for it.
    joined: Option<String>,
    quit: bool,
}

pub struct Presence {
    shared: Arc<(Mutex<Wanted>, Condvar)>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Presence {
    /// None without an application id (the feature is silent) or if the thread can't start.
    pub fn start(config: Config) -> Option<Self> {
        if config.app_id.is_empty() {
            return None;
        }
        let shared: Arc<(Mutex<Wanted>, Condvar)> = Arc::default();
        let theirs = shared.clone();
        let thread = std::thread::Builder::new().name("discord".into()).spawn(move || run(config, &theirs)).ok()?;
        Some(Self { shared, thread: Some(thread) })
    }

    /// What to show now; None takes the status away at once. Never waits for Discord.
    pub fn set(&self, activity: Option<Activity>) {
        let Ok(mut wanted) = self.shared.0.lock() else { return };
        let next = activity.map(|a| {
            let since = match &wanted.activity {
                Some((old, since)) if old.timer == a.timer => *since,
                _ => SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()),
            };
            (a, since)
        });
        if wanted.activity != next {
            let off = next.is_none();
            wanted.activity = next;
            if off {
                self.shared.1.notify_all();
            }
        }
    }
}

impl Presence {
    /// The room code of an invite the player took in Discord, once.
    pub fn joined(&self) -> Option<String> {
        self.shared.0.lock().ok()?.joined.take()
    }
}

impl Drop for Presence {
    fn drop(&mut self) {
        if let Ok(mut wanted) = self.shared.0.lock() {
            wanted.quit = true;
        }
        self.shared.1.notify_all();
        // Not waited for: a hung Discord must never hold the game's exit.
        drop(self.thread.take());
    }
}

fn run(config: Config, shared: &(Mutex<Wanted>, Condvar)) {
    let mut link: Option<Link> = None;
    let mut next_try = Instant::now();
    let mut sent: Option<(Activity, u64)> = None;
    let mut sent_at: Option<Instant> = None;
    let mut nonce = 0u64;
    loop {
        let wanted = {
            let Ok(guard) = shared.0.lock() else { return };
            let Ok((guard, _)) = shared.1.wait_timeout(guard, config.tick) else { return };
            if guard.quit {
                return;
            }
            guard.activity.clone()
        };
        let Some(wanted) = wanted else {
            // Off: closing the connection clears the status.
            (link, sent, next_try) = (None, None, Instant::now());
            continue;
        };
        if link.as_mut().is_some_and(|l| !l.alive()) {
            (link, sent, next_try) = (None, None, Instant::now() + config.retry);
        }
        if link.is_none() && Instant::now() >= next_try {
            link = Link::connect(&config);
            sent = None;
            if link.is_none() {
                next_try = Instant::now() + config.retry;
            }
        }
        let Some(l) = link.as_mut() else { continue };
        if let Some(code) = l.joined.take()
            && let Ok(mut guard) = shared.0.lock() {
                guard.joined = Some(code);
            }
        if sent.as_ref() == Some(&wanted) || sent_at.is_some_and(|t| t.elapsed() < config.interval) {
            continue;
        }
        nonce += 1;
        if l.send(FRAME, &set_activity(&wanted.0, wanted.1, std::process::id(), nonce)).is_ok() {
            (sent, sent_at) = (Some(wanted), Some(Instant::now()));
        } else {
            (link, sent, next_try) = (None, None, Instant::now() + config.retry);
        }
    }
}

/// A string as JSON.
fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A status line in Discord's limits: 2 to 128 characters (one character is left out).
fn line(s: &str) -> Option<String> {
    let s: String = s.chars().take(128).collect();
    (s.chars().count() >= 2).then(|| quoted(&s))
}

fn set_activity(a: &Activity, since: u64, pid: u32, nonce: u64) -> String {
    let mut fields = Vec::new();
    if let Some(s) = line(&a.details) {
        fields.push(format!("\"details\":{s}"));
    }
    if let Some(s) = line(&a.state) {
        fields.push(format!("\"state\":{s}"));
    }
    if let Some(i) = &a.invite {
        // (Discord wants a party id that isn't the code itself.)
        let id = i.code.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
        fields.push(format!("\"party\":{{\"id\":\"{id:016x}\",\"size\":[{},{}]}},\"secrets\":{{\"join\":{}}}", i.players, i.max, quoted(&i.code)));
    }
    fields.push(format!("\"timestamps\":{{\"start\":{since}}}"));
    fields.push(format!("\"assets\":{{\"large_image\":{},\"large_text\":\"RustTD6\"}}", quoted(LOGO)));
    format!("{{\"cmd\":\"SET_ACTIVITY\",\"args\":{{\"pid\":{pid},\"activity\":{{{}}}}},\"nonce\":\"{nonce}\"}}", fields.join(","))
}

/// The room code in Discord's message that the player took an invite, if `body` is one.
fn join_event(body: &str) -> Option<String> {
    let value = |key: &str| {
        let rest = body.split_once(&format!("\"{key}\""))?.1.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
        Some(rest.split_once('"')?.0.to_owned())
    };
    (value("evt")? == "ACTIVITY_JOIN" && value("cmd")? == "DISPATCH").then(|| value("secret")).flatten()
}

/// Where Discord listens: discord-ipc-0 to 9.
pub fn paths() -> Vec<PathBuf> {
    if cfg!(windows) {
        return (0..10).map(|i| PathBuf::from(format!(r"\\.\pipe\discord-ipc-{i}"))).collect();
    }
    let mut folders: Vec<PathBuf> = Vec::new();
    for name in ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"] {
        if let Some(v) = std::env::var_os(name).filter(|v| !v.is_empty()) {
            folders.push(v.into());
        }
    }
    folders.push("/tmp".into());
    socket_paths(&folders)
}

/// The sockets under the runtime and temp folders: Discord's own place, then (Linux) where its
/// Flatpak and Snap packages and Vesktop put it.
fn socket_paths(folders: &[PathBuf]) -> Vec<PathBuf> {
    const INSIDE: &[&str] = &[
        "",
        "app/com.discordapp.Discord",
        "app/com.discordapp.DiscordCanary",
        ".flatpak/com.discordapp.Discord/xdg-run",
        "snap.discord",
        "snap.discord-canary",
        "app/dev.vencord.Vesktop",
        ".flatpak/dev.vencord.Vesktop/xdg-run",
    ];
    let mut out = Vec::new();
    for folder in folders {
        for inside in INSIDE {
            for i in 0..10 {
                let path = if inside.is_empty() { folder.clone() } else { folder.join(inside) }.join(format!("discord-ipc-{i}"));
                if !out.contains(&path) {
                    out.push(path);
                }
            }
        }
    }
    out
}

struct Link {
    pipe: Pipe,
    buffer: Vec<u8>,
    joined: Option<String>,
}

impl Link {
    fn connect(config: &Config) -> Option<Self> {
        for path in &config.paths {
            let Ok(pipe) = Pipe::open(path) else { continue };
            let mut link = Self { pipe, buffer: Vec::new(), joined: None };
            let hello = format!("{{\"v\":1,\"client_id\":{}}}", quoted(&config.app_id));
            if link.send(HANDSHAKE, &hello).is_ok() && link.ready() {
                // Told when the player takes an invite. (The status works without it.)
                let _ = link.send(FRAME, "{\"cmd\":\"SUBSCRIBE\",\"args\":{},\"evt\":\"ACTIVITY_JOIN\",\"nonce\":\"join\"}");
                return Some(link);
            }
        }
        None
    }

    fn send(&mut self, op: u32, body: &str) -> io::Result<()> {
        let mut frame = Vec::with_capacity(8 + body.len());
        frame.extend_from_slice(&op.to_le_bytes());
        frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
        frame.extend_from_slice(body.as_bytes());
        self.pipe.write_all(&frame)
    }

    /// The next whole frame read so far. Err: the stream is broken.
    fn next(&mut self) -> Result<Option<(u32, Vec<u8>)>, ()> {
        if self.buffer.len() < 8 {
            return Ok(None);
        }
        let number = |at: usize| u32::from_le_bytes([self.buffer[at], self.buffer[at + 1], self.buffer[at + 2], self.buffer[at + 3]]);
        let (op, len) = (number(0), number(4) as usize);
        if len > MAX_FRAME {
            return Err(());
        }
        if self.buffer.len() < 8 + len {
            return Ok(None);
        }
        let body = self.buffer[8..8 + len].to_vec();
        self.buffer.drain(..8 + len);
        Ok(Some((op, body)))
    }

    /// Discord's answer to the handshake, waited for up to 5 s (on this thread).
    fn ready(&mut self) -> bool {
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until {
            if self.pipe.read_into(&mut self.buffer).is_err() {
                return false;
            }
            match self.next() {
                Ok(Some((op, _))) => return op == FRAME,
                Ok(None) => std::thread::sleep(Duration::from_millis(10)),
                Err(()) => return false,
            }
        }
        false
    }

    /// Reads what Discord sent and answers its pings. False: it closed the connection.
    fn alive(&mut self) -> bool {
        let open = self.pipe.read_into(&mut self.buffer).is_ok();
        loop {
            match self.next() {
                Ok(Some((PING, body))) => {
                    if self.send(PONG, &String::from_utf8_lossy(&body)).is_err() {
                        return false;
                    }
                }
                Ok(Some((CLOSE, _))) | Err(()) => return false,
                Ok(Some((FRAME, body))) => {
                    if let Some(code) = join_event(&String::from_utf8_lossy(&body)) {
                        self.joined = Some(code);
                    }
                }
                Ok(Some(_)) => {}
                Ok(None) => return open,
            }
        }
    }
}

#[cfg(windows)]
struct Pipe(std::fs::File);

#[cfg(windows)]
impl Pipe {
    fn open(path: &std::path::Path) -> io::Result<Self> {
        std::fs::OpenOptions::new().read(true).write(true).open(path).map(Self)
    }

    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.0.write_all(bytes)
    }

    /// Appends what is waiting, without waiting for more. Err: the other end is gone.
    fn read_into(&mut self, into: &mut Vec<u8>) -> io::Result<()> {
        use std::os::windows::io::AsRawHandle;
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn PeekNamedPipe(pipe: *mut std::ffi::c_void, buffer: *mut u8, size: u32, read: *mut u32, available: *mut u32, left: *mut u32) -> i32;
        }
        let mut available = 0u32;
        let null = std::ptr::null_mut();
        // SAFETY: an open handle; only `available` is written.
        if unsafe { PeekNamedPipe(self.0.as_raw_handle(), std::ptr::null_mut(), 0, null, &mut available, null) } == 0 {
            return Err(io::Error::last_os_error());
        }
        if available > 0 {
            let mut chunk = vec![0; (available as usize).min(MAX_FRAME)];
            let n = self.0.read(&mut chunk)?;
            into.extend_from_slice(&chunk[..n]);
        }
        Ok(())
    }
}

#[cfg(unix)]
struct Pipe(std::os::unix::net::UnixStream);

#[cfg(unix)]
impl Pipe {
    fn open(path: &std::path::Path) -> io::Result<Self> {
        let stream = std::os::unix::net::UnixStream::connect(path)?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        Ok(Self(stream))
    }

    fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.0.write_all(bytes)
    }

    fn read_into(&mut self, into: &mut Vec<u8>) -> io::Result<()> {
        self.0.set_nonblocking(true)?;
        let mut chunk = [0u8; 4096];
        let result = loop {
            match self.0.read(&mut chunk) {
                Ok(0) => break Err(io::ErrorKind::UnexpectedEof.into()),
                Ok(n) => into.extend_from_slice(&chunk[..n]),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break Ok(()),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => break Err(e),
            }
            if into.len() > MAX_FRAME {
                break Ok(());
            }
        };
        self.0.set_nonblocking(false)?;
        result
    }
}

#[cfg(test)]
#[path = "discord_ipc_tests.rs"]
mod tests;
