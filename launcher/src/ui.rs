//! The setup window: one small native window that shows what the launcher is doing (a stage, a
//! bar, the time left and rotating tips) and, when something goes wrong, a plain message with
//! buttons in the same window. Everything the window shows also goes to setup.log.
//!
//! The window runs on its own thread; the launcher calls `stage`, `line` and `ask` from its own.
//! It's opened only when there is something to wait for (installing, updating, extracting), so an
//! up-to-date install starts the game without any window. Without a window (it couldn't be
//! created) `ask` falls back to a message box.
use crate::pictures::Picture;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};

const TIPS: &[&str] = &[
    "Copying Dart Monkeys...", "Inflating bloons...", "Sharpening tacks...", "Teaching the MOAB to sit still...",
    "Watering the Banana Farm...", "Giving the Glue Gunner a bath...", "Herding camo bloons...", "Polishing the Sun God...",
    "Rusting the code...", "Asking the Monkey Village for directions...", "Refilling mortar shells...", "Hiding from the BAD...",
    "Restocking Geraldo's shop...", "Untangling boomerangs...", "Counting every pop...", "Waking up the Ninja Monkey...",
    "Defrosting the Ice Monkey...", "Charging the Super Monkey's laser eyes...", "Bribing the Heli Pilot...",
];

#[derive(Default)]
#[allow(dead_code)] // some fields are read by one platform's window only
struct State {
    open: bool,
    hwnd: isize,
    stage: String,
    // Why files are prepared again (`repairing`), over the stage; empty for a first setup or an update.
    reason: &'static str,
    percent: Option<f32>,
    eta: String,
    tip: usize,
    ticks: u32,
    sweep: f32,
    // Message mode: a heading, a body and buttons; `choice` is set when one is clicked.
    message: Option<(String, String, Vec<String>)>,
    choice: Option<usize>,
    // Tick boxes shown with a message (label, ticked).
    checks: Vec<(String, bool)>,
    // Button and tick box rectangles from the last paint, for clicks.
    hits: Vec<(i32, i32, i32, i32)>,
    check_hits: Vec<(i32, i32, i32, i32)>,
    hover: Option<usize>,
    // The keyboard's place among a message's controls (`key`); None until Tab or an arrow is used.
    focus: Option<usize>,
    // The launcher's work is over (macOS / Linux: the window thread can end).
    done: bool,
    // BTD6's files are being prepared: the "faster" line, and up to three pictures of what is being prepared.
    preparing: bool,
    pictures: Vec<Arc<Picture>>,
}

/// Always there while setup prepares BTD6's files.
const FASTER: &str = "Setup goes faster with browsers and games closed.";
/// The pictures' box: its top and height, the space round them, a picture's side and the gap between two (the box spans the window's margins).
const BOX: (i32, i32, i32, i32, i32) = (172, 196, 12, 138, 13);
/// How tall the window is while setup works: with pictures, preparing without one yet, and at other times.
const HEIGHTS: (i32, i32, i32) = (440, 274, 250);

/// How tall the window gets with its pictures and a repair's reason (`want`), and whether its last lines are there: on a small screen at
/// 150 % both don't fit (`most`), and it ends below the pictures.
fn with_pictures(want: i32, top: i32, most: i32) -> (i32, bool) {
    if want <= most { (want, true) } else { ((top + BOX.0 + BOX.1 + 3).min(most), false) }
}

/// Setup starts or stops preparing BTD6's files (pictures::Show).
pub fn preparing(on: bool) {
    let mut s = guard(&state().0);
    s.preparing = on;
    s.pictures.clear();
    repaint(&s);
}

/// The stage being prepared, while the window can show a picture of it.
pub fn working_stage() -> Option<String> {
    let s = guard(&state().0);
    (s.preparing && s.hwnd != 0 && s.message.is_none()).then(|| s.stage.clone())
}

pub fn pictures(p: Vec<Arc<Picture>>) {
    let mut s = guard(&state().0);
    if s.preparing {
        s.pictures = p;
        repaint(&s);
    }
}

/// The window's state, also after a panic while it was held (on the window's thread, say): it's plain
/// data that stays usable, so setup carries on instead of the launcher's own thread panicking too.
/// The first panic still goes to the crash report.
fn guard(lock: &Mutex<State>) -> MutexGuard<'_, State> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

fn state() -> &'static (Mutex<State>, Condvar) {
    static S: OnceLock<(Mutex<State>, Condvar)> = OnceLock::new();
    S.get_or_init(|| (Mutex::new(State { stage: "Getting ready".into(), ..Default::default() }), Condvar::new()))
}

/// Shows the window (once; later calls do nothing).
pub fn open() {
    #[cfg_attr(not(windows), allow(unused_variables))]
    let (lock, cv) = state();
    {
        let mut s = guard(lock);
        // Started by the old BTD6 setup mod, which shows its own progress window.
        if s.open || std::env::args().any(|a| a == "--from-installer") || crate::unattended() {
            return;
        }
        s.open = true;
        s.tip = (std::process::id() as usize) % TIPS.len();
    }
    #[cfg(windows)]
    std::thread::spawn(win::run);
    // macOS / Linux: the main thread (run_main_thread) opens it when asked.
    #[cfg(not(windows))]
    cv.notify_all();
    // Wait (briefly) until the window exists, so the first stage shows.
    let s = guard(lock);
    let _ = cv.wait_timeout_while(s, std::time::Duration::from_secs(5), |s| s.hwnd == 0 && s.open).unwrap_or_else(PoisonError::into_inner);
}

/// macOS / Linux: the launcher's work runs on another thread and this one, the main thread (where
/// macOS needs windows), shows the window when `open` is called. Returns when the work is done.
#[cfg(not(windows))]
pub fn run_main_thread() {
    let (lock, cv) = state();
    {
        let s = cv.wait_while(guard(lock), |s| !s.open && !s.done).unwrap_or_else(PoisonError::into_inner);
        if s.done && !s.open {
            return;
        }
    }
    // No desktop (a terminal over SSH): carry on without a window; output goes to the terminal.
    let desktop = cfg!(target_os = "macos") || std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some();
    if desktop {
        mq::run();
    }
    let mut s = guard(lock);
    s.hwnd = 0;
    s.open = false;
    cv.notify_all();
    drop(cv.wait_while(s, |s| !s.done).unwrap_or_else(PoisonError::into_inner));
}

/// macOS / Linux: the launcher's work is over; the window (if any) closes.
#[cfg(not(windows))]
pub fn finish() {
    let (lock, cv) = state();
    guard(lock).done = true;
    cv.notify_all();
}

pub fn is_open() -> bool {
    guard(&state().0).hwnd != 0
}

static UPDATING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// An installed version is being updated (not set up for the first time): stopping loses the update's work.
pub fn updating(on: bool) {
    UPDATING.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub const REPAIR_HEADING: &str = "Repairing RustTD6";
/// A start or the repair program found something wrong.
pub const REPAIR_DAMAGED: &str = "Some game files were missing or damaged. Your saves, settings and mods are safe.";
/// The repair program couldn't tell whether something is wrong, so setup looks at everything.
pub const REPAIR_CHECK: &str = "The game files are being checked and prepared again. Your saves, settings and mods are safe.";
/// Nothing is missing or damaged; the contents are compared with the release's.
pub const REPAIR_COMPARE: &str = "The game files are being compared with the expected ones. Your saves, settings and mods are safe.";
/// The player asked for every file anew.
pub const REPAIR_ALL: &str = "All game files are being prepared again. Your saves, settings and mods are safe.";
/// How much taller the window is with a reason: its heading and two lines.
const REASON_HEIGHT: i32 = 76;

/// Says over the progress that this is a repair and why (one of the two above); "" ends it.
pub fn repairing(reason: &'static str) {
    if !reason.is_empty() {
        crate::log(&format!("{REPAIR_HEADING}: {reason}"));
    }
    let mut s = guard(&state().0);
    s.reason = reason;
    repaint(&s);
}

/// What stopping now means, for the question asked when the window is closed.
fn stop_question(repair: bool) -> (&'static str, &'static str) {
    if UPDATING.load(std::sync::atomic::Ordering::Relaxed) {
        ("Stop updating RustTD6?", "Your installed version stays as it is and can still be played. The update starts from the beginning next time.")
    } else if repair {
        ("Stop repairing RustTD6?", "Everything finished so far is kept, so next time it carries on from here.")
    } else {
        ("Stop setting up RustTD6?", "Everything finished so far is kept, so next time it carries on from here.")
    }
}

/// The small line under the bar.
fn closing_note(repair: bool) -> &'static str {
    if UPDATING.load(std::sync::atomic::Ordering::Relaxed) {
        "You can minimise this window. If you close it, the update starts over next time."
    } else if repair {
        "You can minimise this window. Closing it pauses the repair."
    } else {
        "You can minimise this window. Closing it pauses setup."
    }
}

/// The current stage, in plain words ("Downloading RustTD6").
pub fn stage(text: &str) {
    crate::log(text);
    let mut s = guard(&state().0);
    s.stage = text.trim().trim_end_matches('.').to_string();
    s.percent = None;
    s.eta.clear();
    s.message = None;
    repaint(&s);
}

/// A download's progress: the bar fills to `done` of `total` bytes, with both in words beside it.
pub fn download(done: u64, total: u64) {
    let Some((percent, text)) = download_text(done, total) else { return };
    let mut s = guard(&state().0);
    s.percent = Some(percent);
    s.eta = text;
    repaint(&s);
}

/// The bar's fill (0 to 100) and the words for `done` of `total` bytes ("12.3 of 96.0 MB").
fn download_text(done: u64, total: u64) -> Option<(f32, String)> {
    if total == 0 {
        return None;
    }
    let mb = |bytes: u64| bytes as f64 / 1_048_576.0;
    let done = done.min(total);
    Some(((done as f64 * 100.0 / total as f64) as f32, format!("{:.1} of {:.1} MB", mb(done), mb(total))))
}

/// One line of extraction output: its progress lines move the bar
/// ("[###---]  12.3% | Preparing maps | ETA: ~5m (estimate)").
pub fn line(text: &str) {
    let t = text.trim();
    let Some(rest) = t.strip_prefix('[').and_then(|r| r.split_once(']')).map(|(_, r)| r) else { return };
    let parts: Vec<&str> = rest.split('|').map(str::trim).collect();
    if parts.len() < 3 {
        return;
    }
    let Ok(p) = parts[0].trim_end_matches('%').trim().parse::<f32>() else { return };
    let eta = parts[2].trim_start_matches("ETA:").trim().replace(" (estimate)", "");
    let eta = if let Some(m) = eta.strip_prefix('~') {
        // "~5m", "~1h 05m"
        format!("About {} left", m.replace('h', " h").replace('m', " min"))
    } else if eta.starts_with("estimating") {
        "Working out the time left...".into()
    } else {
        String::new()
    };
    let mut s = guard(&state().0);
    // (A step's own lines, "Models: 021-Druid" or "packing files (3/40)", keep its name in the window.)
    if !parts[1].contains([':', '(']) || s.stage.is_empty() {
        s.stage = parts[1].to_string();
    }
    s.percent = Some(p.clamp(0.0, 100.0));
    s.eta = eta;
    repaint(&s);
}

/// Shows a message with buttons and waits for one; returns its index. Closing the window counts
/// as the last button.
pub fn ask(heading: &str, body: &str, buttons: &[&str]) -> usize {
    ask_checks(heading, body, &[], buttons).0
}

/// `ask` with tick boxes under the message; returns the button and each box's final state.
pub fn ask_checks(heading: &str, body: &str, checks: &[(&str, bool)], buttons: &[&str]) -> (usize, Vec<bool>) {
    crate::log(&format!("{heading}: {body}"));
    let defaults: Vec<bool> = checks.iter().map(|c| c.1).collect();
    if crate::unattended() {
        return (0, defaults);
    }
    if !is_open() {
        open();
    }
    let (lock, cv) = state();
    let mut s = guard(lock);
    if s.hwnd == 0 {
        drop(s);
        return (fallback_ask(heading, body, buttons), defaults);
    }
    s.message = Some((heading.into(), body.into(), buttons.iter().map(|b| b.to_string()).collect()));
    s.checks = checks.iter().map(|(l, v)| (l.to_string(), *v)).collect();
    s.choice = None;
    s.hover = None;
    s.focus = None;
    repaint(&s);
    #[cfg(windows)]
    win::bring_to_front(s.hwnd);
    let mut s = cv.wait_while(s, |s| s.choice.is_none() && s.hwnd != 0).unwrap_or_else(PoisonError::into_inner);
    let ticked = if s.checks.is_empty() { defaults } else { s.checks.iter().map(|c| c.1).collect() };
    s.checks.clear();
    (s.choice.unwrap_or(buttons.len().saturating_sub(1)), ticked)
}

pub fn close() {
    let mut s = guard(&state().0);
    #[cfg(not(windows))]
    {
        s.done = true;
        state().1.notify_all();
    }
    s.open = false;
    #[cfg(windows)]
    if s.hwnd != 0 {
        win::close(s.hwnd);
    }
    s.hwnd = 0;
}

fn repaint(s: &State) {
    #[cfg(windows)]
    if s.hwnd != 0 {
        win::invalidate(s.hwnd);
    }
    #[cfg(not(windows))]
    let _ = s;
}

/// A key that moves the keyboard focus over a message's controls or uses one.
#[derive(Clone, Copy, PartialEq, Debug)]
#[cfg_attr(windows, allow(dead_code))] // Left and Right: the Windows window maps them to Tab
enum Key {
    Tab,
    BackTab,
    Left,
    Right,
    Enter,
    Space,
    Escape,
}

/// What a key did.
#[derive(Clone, Copy, PartialEq, Debug)]
enum KeyResult {
    Nothing,
    Moved,
    Toggle(usize),
    Choose(usize),
}

/// Keyboard use of a message: its controls in Tab order are the tick boxes, then the buttons, and
/// `focus` is a place in that order (None until Tab or an arrow is pressed). Tab and Shift+Tab
/// (and the arrows) move around; Space ticks a box or presses a button; Enter presses the focused
/// button, or the main (first) one; Esc is the last button, like closing the window.
fn key(focus: &mut Option<usize>, checks: usize, buttons: usize, k: Key) -> KeyResult {
    let n = checks + buttons;
    if n == 0 {
        return KeyResult::Nothing;
    }
    if focus.is_some_and(|f| f >= n) {
        *focus = None;
    }
    match k {
        Key::Tab | Key::Right => {
            *focus = Some(focus.map_or(0, |f| (f + 1) % n));
            KeyResult::Moved
        }
        Key::BackTab | Key::Left => {
            *focus = Some(focus.map_or(n - 1, |f| (f + n - 1) % n));
            KeyResult::Moved
        }
        Key::Enter if buttons > 0 => KeyResult::Choose(focus.filter(|&f| f >= checks).map_or(0, |f| f - checks)),
        Key::Space => match *focus {
            Some(f) if f < checks => KeyResult::Toggle(f),
            Some(f) => KeyResult::Choose(f - checks),
            None => KeyResult::Nothing,
        },
        Key::Escape if buttons > 0 => KeyResult::Choose(buttons - 1),
        _ => KeyResult::Nothing,
    }
}

/// Buttons laid out in right-aligned rows `avail` wide: the indexes in each row (a row takes
/// buttons while they fit; a button wider than a row gets one to itself).
fn button_rows<T: Copy + Into<f64>>(widths: &[T], avail: T, gap: T) -> Vec<Vec<usize>> {
    let (avail, gap) = (avail.into(), gap.into());
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut used = 0.0;
    for (i, w) in widths.iter().map(|&w| w.into()).enumerate() {
        let empty = rows.last().is_none_or(Vec::is_empty);
        let need = if empty { w } else { used + gap + w };
        if need > avail && !empty {
            rows.push(Vec::new());
            used = w;
        } else {
            used = need;
        }
        rows.last_mut().unwrap().push(i);
    }
    rows
}

/// A message's body height so the whole window fits `max` (all in the same units): the body loses
/// what doesn't fit (never all of it: `min` stays), everything else is always shown.
fn body_fits(body: i32, rest: i32, max: i32, min: i32) -> i32 {
    body.min((max - rest).max(min.min(body)))
}

/// The tallest client area (logical pixels, 96 per inch) that fits a screen's work area of
/// `work` physical pixels at `dpi`, with `frame` physical pixels of title bar and borders.
#[cfg_attr(not(windows), allow(dead_code))]
fn max_client_height(work: i32, frame: i32, dpi: u32) -> i32 {
    ((work - frame).max(0) * 96 / dpi.max(96) as i32).max(200)
}

fn fallback_ask(heading: &str, body: &str, buttons: &[&str]) -> usize {
    // Two-choice questions as Yes / No; anything else as OK (the first button).
    let text = format!("{heading}\n\n{body}");
    if buttons.len() >= 2 {
        let r = crate::system::ask("RustTD6", &format!("{text}\n\nYes: {}\nNo: {}", buttons[0], buttons[1]), true);
        return match r { 6 => 0, 7 => 1, _ => buttons.len() - 1 };
    }
    crate::system::ask("RustTD6", &text, false);
    0
}

#[cfg(windows)]
mod win {
    use super::{body_fits, button_rows, guard, key, max_client_height, state, Key, KeyResult, Picture, State, BOX, FASTER, HEIGHTS, TIPS};
    use std::ffi::c_void;

    type Hwnd = isize;
    #[repr(C)]
    struct WndClass { size: u32, style: u32, proc_: unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize, cls: i32, wnd: i32,
        instance: isize, icon: isize, cursor: isize, brush: isize, menu: *const u16, name: *const u16, small_icon: isize }
    #[repr(C)]
    struct Msg { hwnd: Hwnd, message: u32, wparam: usize, lparam: isize, time: u32, x: i32, y: i32, private: u32 }
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct Rect { l: i32, t: i32, r: i32, b: i32 }
    #[repr(C)]
    struct MonitorInfo { size: u32, monitor: Rect, work: Rect, flags: u32 }
    #[repr(C)]
    struct TrackMouse { size: u32, flags: u32, hwnd: Hwnd, hover: u32 }
    /// The "RustTD6" wordmark (assets/brand), flattened onto the header blue: raw RGBA, TITLE_W x TITLE_H (330 x 59).
    const TITLE_RGBA: &[u8] = include_bytes!("../assets/title.rgba");
    const TITLE_W: i32 = 330;
    const TITLE_H: i32 = 59;
    #[repr(C)]
    struct BmiHeader { size: u32, width: i32, height: i32, planes: u16, bit_count: u16, compression: u32, size_image: u32, xppm: i32, yppm: i32, clr_used: u32, clr_important: u32 }
    /// The wordmark as BGRA for GDI, made once.
    fn title_bgra() -> &'static [u8] {
        static BGRA: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
        BGRA.get_or_init(|| TITLE_RGBA.as_chunks::<4>().0.iter().flat_map(|p| [p[2], p[1], p[0], 255]).collect())
    }
    /// Draws the wordmark `h` pixels tall at (x, y).
    unsafe fn draw_title(dc: isize, x: i32, y: i32, h: i32) {
        let w = h * TITLE_W / TITLE_H;
        let info = BmiHeader { size: std::mem::size_of::<BmiHeader>() as u32, width: TITLE_W, height: -TITLE_H, planes: 1, bit_count: 32, compression: 0, size_image: 0, xppm: 0, yppm: 0, clr_used: 0, clr_important: 0 };
        unsafe {
            SetStretchBltMode(dc, 4); // HALFTONE: smooth scaling
            StretchDIBits(dc, x, y, w, h, 0, 0, TITLE_W, TITLE_H, title_bgra().as_ptr() as *const c_void, &info, 0, 0x00CC0020); // SRCCOPY
        }
    }
    #[repr(C)]
    struct Paint { dc: isize, erase: i32, rc: Rect, restore: i32, update: i32, reserved: [u8; 32] }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterClassExW(c: *const WndClass) -> u16;
        fn CreateWindowExW(ex: u32, cls: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Hwnd, menu: isize, inst: isize, p: *mut c_void) -> Hwnd;
        fn DefWindowProcW(h: Hwnd, m: u32, w: usize, l: isize) -> isize;
        fn GetMessageW(m: *mut Msg, h: Hwnd, a: u32, b: u32) -> i32;
        fn TranslateMessage(m: *const Msg) -> i32;
        fn DispatchMessageW(m: *const Msg) -> isize;
        fn PostQuitMessage(code: i32);
        fn ShowWindow(h: Hwnd, cmd: i32) -> i32;
        fn DestroyWindow(h: Hwnd) -> i32;
        fn PostMessageW(h: Hwnd, m: u32, w: usize, l: isize) -> i32;
        fn InvalidateRect(h: Hwnd, r: *const Rect, erase: i32) -> i32;
        fn BeginPaint(h: Hwnd, p: *mut Paint) -> isize;
        fn EndPaint(h: Hwnd, p: *const Paint) -> i32;
        fn GetClientRect(h: Hwnd, r: *mut Rect) -> i32;
        fn SetTimer(h: Hwnd, id: usize, ms: u32, f: isize) -> usize;
        fn KillTimer(h: Hwnd, id: usize) -> i32;
        fn LoadCursorW(inst: isize, name: usize) -> isize;
        fn LoadIconW(inst: isize, name: usize) -> isize;
        fn GetSystemMetrics(i: i32) -> i32;
        fn GetDpiForWindow(h: Hwnd) -> u32;
        fn SetProcessDpiAwarenessContext(ctx: isize) -> i32;
        fn SetWindowPos(h: Hwnd, after: Hwnd, x: i32, y: i32, w: i32, cy: i32, flags: u32) -> i32;
        fn AdjustWindowRectExForDpi(r: *mut Rect, style: u32, menu: i32, ex: u32, dpi: u32) -> i32;
        fn GetWindowRect(h: Hwnd, r: *mut Rect) -> i32;
        fn SetForegroundWindow(h: Hwnd) -> i32;
        fn FillRect(dc: isize, r: *const Rect, brush: isize) -> i32;
        fn DrawTextW(dc: isize, text: *const u16, n: i32, r: *mut Rect, format: u32) -> i32;
        fn MessageBoxW(h: *mut c_void, text: *const u16, title: *const u16, flags: u32) -> i32;
        fn TrackMouseEvent(t: *mut TrackMouse) -> i32;
        fn SetCursor(c: isize) -> isize;
        fn MonitorFromWindow(h: Hwnd, flags: u32) -> isize;
        fn GetMonitorInfoW(m: isize, info: *mut MonitorInfo) -> i32;
        fn GetKeyState(key: i32) -> i16;
    }
    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateSolidBrush(c: u32) -> isize;
        fn DeleteObject(o: isize) -> i32;
        fn SelectObject(dc: isize, o: isize) -> isize;
        fn CreateFontW(h: i32, w: i32, e: i32, o: i32, weight: i32, i: u32, u: u32, s: u32, cs: u32, op: u32, cp: u32, q: u32, pf: u32, face: *const u16) -> isize;
        fn SetTextColor(dc: isize, c: u32) -> u32;
        fn SetBkMode(dc: isize, m: i32) -> i32;
        fn CreateCompatibleDC(dc: isize) -> isize;
        fn CreateCompatibleBitmap(dc: isize, w: i32, h: i32) -> isize;
        fn BitBlt(dst: isize, x: i32, y: i32, w: i32, h: i32, src: isize, sx: i32, sy: i32, rop: u32) -> i32;
        fn DeleteDC(dc: isize) -> i32;
        #[cfg(test)]
        fn CreateDIBSection(dc: isize, info: *const BmiHeader, usage: u32, bits: *mut *mut c_void, section: isize, offset: u32) -> isize;
        #[cfg(test)]
        fn GdiFlush() -> i32;
        fn RoundRect(dc: isize, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
        fn GetStockObject(i: i32) -> isize;
        fn SetStretchBltMode(dc: isize, mode: i32) -> i32;
        fn StretchDIBits(dc: isize, xd: i32, yd: i32, wd: i32, hd: i32, xs: i32, ys: i32, ws: i32, hs: i32, bits: *const c_void, info: *const BmiHeader, usage: u32, rop: u32) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> isize;
    }

    // Colours as 0x00BBGGRR: the site's blue, white and ink.
    const BLUE: u32 = 0x00F5802F;
    const BLUE_DARK: u32 = 0x00CC5F1B;
    const TRACK: u32 = 0x00F7E7DD;
    const WHITE: u32 = 0x00FFFFFF;
    const INK: u32 = 0x006B3013;
    const MUTED: u32 = 0x00866F4A;
    const SOFT: u32 = 0x00FFF2EA;
    const WIDTH: i32 = 520;
    const STYLE: u32 = 0x00C00000 | 0x00080000 | 0x00020000; // WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    pub fn invalidate(h: Hwnd) {
        unsafe { InvalidateRect(h, std::ptr::null(), 0) };
    }
    pub fn close(h: Hwnd) {
        unsafe { PostMessageW(h, 0x0010 + 0x0400, 0, 0) }; // a private "close now" message
    }
    pub fn bring_to_front(h: Hwnd) {
        unsafe {
            ShowWindow(h, 9); // SW_RESTORE
            SetForegroundWindow(h);
        }
    }

    pub fn run() {
        unsafe {
            SetProcessDpiAwarenessContext(-4); // per-monitor v2
            let inst = GetModuleHandleW(std::ptr::null());
            let name = wide("RustTD6Setup");
            let class = WndClass { size: std::mem::size_of::<WndClass>() as u32, style: 0x3, proc_, cls: 0, wnd: 0, instance: inst,
                icon: LoadIconW(inst, 1).max(LoadIconW(0, 32512)), cursor: LoadCursorW(0, 32512), brush: 0, menu: std::ptr::null(),
                name: name.as_ptr(), small_icon: 0 };
            RegisterClassExW(&class);
            let (w, h) = (WIDTH, 250);
            let hwnd = CreateWindowExW(0, name.as_ptr(), wide("RustTD6 Setup").as_ptr(), STYLE,
                (GetSystemMetrics(0) - w) / 2, (GetSystemMetrics(1) - h) / 2, w, h, 0, 0, inst, std::ptr::null_mut());
            let (lock, cv) = state();
            if hwnd == 0 {
                guard(lock).open = false;
                cv.notify_all();
                return;
            }
            guard(lock).hwnd = hwnd;
            resize(hwnd, 250);
            ShowWindow(hwnd, 5);
            SetTimer(hwnd, 1, 40, 0);
            cv.notify_all();
            let mut msg: Msg = std::mem::zeroed();
            while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let mut s = guard(lock);
            s.hwnd = 0;
            cv.notify_all();
        }
    }

    fn scale(h: Hwnd, v: i32) -> i32 {
        let dpi = unsafe { GetDpiForWindow(h) }.max(96) as i32;
        v * dpi / 96
    }

    /// Sets the client area to WIDTH x `height` (logical pixels) at this window's DPI.
    fn resize(h: Hwnd, height: i32) {
        unsafe {
            let dpi = GetDpiForWindow(h).max(96);
            let mut r = Rect { l: 0, t: 0, r: scale(h, WIDTH), b: scale(h, height) };
            AdjustWindowRectExForDpi(&mut r, STYLE, 0, 0, dpi);
            let mut cur = Rect::default();
            GetWindowRect(h, &mut cur);
            let (w, hh) = (r.r - r.l, r.b - r.t);
            let cx = (cur.l + cur.r) / 2;
            let cy = (cur.t + cur.b) / 2;
            let (mut x, mut y) = (cx - w / 2, cy - hh / 2);
            // Kept inside the screen's work area (above the taskbar), top-left first.
            let mut info = MonitorInfo { size: std::mem::size_of::<MonitorInfo>() as u32, monitor: Rect::default(), work: Rect::default(), flags: 0 };
            if GetMonitorInfoW(MonitorFromWindow(h, 2), &mut info) != 0 {
                x = x.min(info.work.r - w).max(info.work.l);
                y = y.min(info.work.b - hh).max(info.work.t);
            }
            SetWindowPos(h, 0, x, y, w, hh, 0x4 | 0x10); // NOZORDER | NOACTIVATE
        }
    }

    /// The tallest client area (logical pixels) that fits the work area of this window's screen.
    fn max_height(h: Hwnd) -> i32 {
        unsafe {
            let dpi = GetDpiForWindow(h).max(96);
            let mut info = MonitorInfo { size: std::mem::size_of::<MonitorInfo>() as u32, monitor: Rect::default(), work: Rect::default(), flags: 0 };
            if GetMonitorInfoW(MonitorFromWindow(h, 2), &mut info) == 0 { // MONITOR_DEFAULTTONEAREST
                return i32::MAX;
            }
            let mut frame = Rect::default();
            AdjustWindowRectExForDpi(&mut frame, STYLE, 0, 0, dpi);
            max_client_height(info.work.b - info.work.t, frame.b - frame.t, dpi)
        }
    }

    unsafe extern "system" fn proc_(h: Hwnd, m: u32, w: usize, l: isize) -> isize {
        unsafe {
            match m {
                0x0014 => return 1, // WM_ERASEBKGND: painted with the rest
                0x0113 => {
                    // WM_TIMER: the moving bar, and a new tip every ~4 s.
                    let mut s = guard(&state().0);
                    s.sweep = (s.sweep + 0.012) % 1.3;
                    s.ticks += 1;
                    if s.ticks.is_multiple_of(100) {
                        s.tip = (s.tip + 7) % TIPS.len();
                    }
                    if s.message.is_none() {
                        InvalidateRect(h, std::ptr::null(), 0);
                    }
                    return 0;
                }
                0x0200 => {
                    // WM_MOUSEMOVE: highlight the button under the pointer.
                    let (x, y) = ((l & 0xFFFF) as i16 as i32, ((l >> 16) & 0xFFFF) as i16 as i32);
                    let mut s = guard(&state().0);
                    let hover = s.hits.iter().position(|&(a, b, c, d)| x >= a && x < c && y >= b && y < d);
                    if hover.is_some() {
                        SetCursor(LoadCursorW(0, 32649)); // hand
                    }
                    if hover != s.hover {
                        s.hover = hover;
                        let mut t = TrackMouse { size: std::mem::size_of::<TrackMouse>() as u32, flags: 2, hwnd: h, hover: 0 }; // TME_LEAVE
                        TrackMouseEvent(&mut t);
                        InvalidateRect(h, std::ptr::null(), 0);
                    }
                    return 0;
                }
                0x02A3 => {
                    // WM_MOUSELEAVE
                    let mut s = guard(&state().0);
                    if s.hover.take().is_some() {
                        InvalidateRect(h, std::ptr::null(), 0);
                    }
                    return 0;
                }
                0x0202 => {
                    // WM_LBUTTONUP: a button.
                    let (x, y) = ((l & 0xFFFF) as i16 as i32, ((l >> 16) & 0xFFFF) as i16 as i32);
                    let (lock, cv) = state();
                    let mut s = guard(lock);
                    if s.message.is_some() {
                        if let Some(i) = s.check_hits.iter().position(|&(a, b, c, d)| x >= a && x < c && y >= b && y < d) {
                            if let Some(c) = s.checks.get_mut(i) {
                                c.1 = !c.1;
                            }
                            InvalidateRect(h, std::ptr::null(), 0);
                        } else if let Some(i) = s.hits.iter().position(|&(a, b, c, d)| x >= a && x < c && y >= b && y < d) {
                            s.choice = Some(i);
                            cv.notify_all();
                        }
                    }
                    return 0;
                }
                0x0100 => {
                    // WM_KEYDOWN: Tab / Shift+Tab, the arrows, Space, Enter and Esc over a message's controls.
                    let shift = GetKeyState(0x10) < 0;
                    let k = match w {
                        0x09 if shift => Key::BackTab,
                        0x09 | 0x27 | 0x28 => Key::Tab, // Tab, Right, Down
                        0x25 | 0x26 => Key::BackTab,    // Left, Up
                        0x0D => Key::Enter,
                        0x20 => Key::Space,
                        0x1B => Key::Escape,
                        _ => return DefWindowProcW(h, m, w, l),
                    };
                    let (lock, cv) = state();
                    let mut s = guard(lock);
                    let Some((_, _, buttons)) = &s.message else { return 0 };
                    let (checks, buttons) = (s.checks.len(), buttons.len());
                    let mut focus = s.focus;
                    match key(&mut focus, checks, buttons, k) {
                        KeyResult::Nothing => {}
                        KeyResult::Moved => {}
                        KeyResult::Toggle(i) => {
                            if let Some(c) = s.checks.get_mut(i) {
                                c.1 = !c.1;
                            }
                        }
                        KeyResult::Choose(i) => {
                            s.choice = Some(i);
                            cv.notify_all();
                        }
                    }
                    s.focus = focus;
                    InvalidateRect(h, std::ptr::null(), 0);
                    return 0;
                }
                0x0010 => {
                    // WM_CLOSE by the player: during a message it's the last button; while working,
                    // confirm, because setup stops (finished stages are kept).
                    let (lock, cv) = state();
                    let mut s = guard(lock);
                    if let Some((_, _, buttons)) = &s.message {
                        s.choice = Some(buttons.len().saturating_sub(1));
                        cv.notify_all();
                        return 0;
                    }
                    let repair = !s.reason.is_empty();
                    drop(s);
                    let text = { let (heading, body) = super::stop_question(repair); wide(&format!("{heading}\n\n{body}")) };
                    if MessageBoxW(h as *mut c_void, text.as_ptr(), wide("RustTD6 Setup").as_ptr(), 0x4 | 0x30) == 6 {
                        crate::stop_children();
                        std::process::exit(0);
                    }
                    return 0;
                }
                0x0410 => {
                    // Our close: the launcher is done with the window.
                    KillTimer(h, 1);
                    DestroyWindow(h);
                    return 0;
                }
                0x0002 => {
                    PostQuitMessage(0);
                    return 0;
                }
                0x02E0 => {
                    // WM_DPICHANGED: keep the same logical size.
                    InvalidateRect(h, std::ptr::null(), 0);
                }
                0x000F => {
                    paint(h);
                    return 0;
                }
                _ => {}
            }
            DefWindowProcW(h, m, w, l)
        }
    }

    unsafe fn font(h: Hwnd, size: i32, weight: i32) -> isize {
        unsafe { CreateFontW(-scale(h, size), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, wide("Segoe UI").as_ptr()) }
    }

    unsafe fn fill(dc: isize, r: Rect, color: u32, radius: i32) {
        unsafe {
            let brush = CreateSolidBrush(color);
            if radius <= 0 {
                FillRect(dc, &r, brush);
            } else {
                let old_b = SelectObject(dc, brush);
                let old_p = SelectObject(dc, GetStockObject(8)); // NULL_PEN
                RoundRect(dc, r.l, r.t, r.r + 1, r.b + 1, radius, radius);
                SelectObject(dc, old_b);
                SelectObject(dc, old_p);
            }
            DeleteObject(brush);
        }
    }

    unsafe fn text(dc: isize, f: isize, s: &str, r: &mut Rect, color: u32, format: u32) -> i32 {
        unsafe {
            let old = SelectObject(dc, f);
            SetTextColor(dc, color);
            // Never an empty buffer: DrawTextW reads the first character even for a count of 0.
            if s.is_empty() {
                SelectObject(dc, old);
                return 0;
            }
            let w: Vec<u16> = s.encode_utf16().collect();
            let height = DrawTextW(dc, w.as_ptr(), w.len() as i32, r, format);
            SelectObject(dc, old);
            height
        }
    }

    fn paint(h: Hwnd) {
        unsafe {
            let mut ps: Paint = std::mem::zeroed();
            let dc = BeginPaint(h, &mut ps);
            let mut client = Rect::default();
            GetClientRect(h, &mut client);
            let (cw, ch) = (client.r, client.b);
            let mem = CreateCompatibleDC(dc);
            let bmp = CreateCompatibleBitmap(dc, cw.max(1), ch.max(1));
            let old_bmp = SelectObject(mem, bmp);
            let want_height = draw(h, mem, cw, ch, &mut guard(&state().0));
            BitBlt(dc, 0, 0, cw, ch, mem, 0, 0, 0x00CC0020);
            SelectObject(mem, old_bmp);
            DeleteObject(bmp);
            DeleteDC(mem);
            EndPaint(h, &ps);
            // Grow or shrink to fit a message.
            let logical = ch * 96 / (GetDpiForWindow(h).max(96) as i32);
            if (logical - want_height).abs() > 2 {
                resize(h, want_height);
            }
        }
    }

    /// Draws a picture at a place, `side` large.
    unsafe fn draw_picture(dc: isize, p: &Picture, l: i32, t: i32, side: i32) {
        let n = crate::pictures::SIDE as i32;
        let bgra: Vec<u8> = p.rgba.as_chunks::<4>().0.iter().flat_map(|c| [c[2], c[1], c[0], 255]).collect();
        let info = BmiHeader { size: std::mem::size_of::<BmiHeader>() as u32, width: n, height: -n, planes: 1, bit_count: 32, compression: 0, size_image: 0, xppm: 0, yppm: 0, clr_used: 0, clr_important: 0 };
        unsafe {
            SetStretchBltMode(dc, 4); // HALFTONE
            StretchDIBits(dc, l, t, side, side, 0, 0, n, n, bgra.as_ptr() as *const c_void, &info, 0, 0x00CC0020);
        }
    }

    /// Draws the window's content (`cw` x `ch`) and returns how tall it wants to be (logical pixels).
    unsafe fn draw(h: Hwnd, mem: isize, cw: i32, ch: i32, s: &mut State) -> i32 {
        unsafe {
            let client = Rect { l: 0, t: 0, r: cw, b: ch };
            SetBkMode(mem, 1);
            let px = |v: i32| scale(h, v);
            let title_f = font(h, 22, 700);
            let head_f = font(h, 17, 600);
            let body_f = font(h, 14, 400);
            let small_f = font(h, 13, 400);
            let btn_f = font(h, 14, 600);
            let btn_small_f = font(h, 13, 600);
            let name_fonts = [font(h, 14, 600), font(h, 12, 600), font(h, 11, 600)];
            let tick_f = CreateFontW(-scale(h, 14), 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, wide("Segoe UI Symbol").as_ptr());

            fill(mem, client, WHITE, 0);
            fill(mem, Rect { l: 0, t: 0, r: cw, b: px(64) }, BLUE, 0);
            let pad = px(28);
            draw_title(mem, pad, px(15), px(34));

            let mut want_height = if !s.preparing { HEIGHTS.2 } else if !s.pictures.is_empty() { HEIGHTS.0 } else { HEIGHTS.1 };
            s.hits.clear();
            s.check_hits.clear();
            if let Some((heading, body, buttons)) = s.message.clone() {
                let dpi = GetDpiForWindow(h).max(96) as i32;
                // Sizes first: the heading, the body, the tick boxes and the button rows. When it
                // all doesn't fit the screen (a small or high-DPI one), the body gives way.
                let mut r = Rect { l: pad, t: px(86), r: cw - pad, b: px(120) };
                text(mem, head_f, &heading, &mut r, INK, 0x10 | 0x400); // WORDBREAK | CALCRECT
                let head_h = r.b - r.t;
                let body_top = px(86) + head_h + px(10);
                let mut r = Rect { l: pad, t: body_top, r: cw - pad, b: body_top };
                text(mem, body_f, &body, &mut r, MUTED, 0x10 | 0x400);
                let full_body_h = r.b - r.t;
                let checks = s.checks.clone();
                let bh = px(38);
                let (gap, avail) = (px(10), cw - 2 * pad);
                let widths: Vec<i32> = buttons.iter().map(|label| {
                    let mut m = Rect { l: 0, t: 0, r: px(400), b: bh };
                    text(mem, btn_f, label, &mut m, INK, 0x20 | 0x400);
                    ((m.r - m.l) + px(32)).min(avail)
                }).collect();
                let rows = button_rows(&widths, avail, gap);
                let checks_h = if checks.is_empty() { px(24) } else { px(16) + px(32) * checks.len() as i32 + px(12) };
                let buttons_h = (bh + gap) * rows.len() as i32 - gap;
                let rest = body_top + checks_h + buttons_h + px(26);
                let max = max_height(h).saturating_mul(dpi) / 96;
                let body_h = body_fits(full_body_h, rest, max, px(42));
                // DrawText clips to the rectangle; a cut body ends with "..." (EDITCONTROL | END_ELLIPSIS).
                let mut r = Rect { l: pad, t: px(86), r: cw - pad, b: px(86) + head_h };
                text(mem, head_f, &heading, &mut r, INK, 0x10);
                let mut r = Rect { l: pad, t: body_top, r: cw - pad, b: body_top + body_h };
                text(mem, body_f, &body, &mut r, MUTED, 0x10 | if body_h < full_body_h { 0x2000 | 0x8000 } else { 0 });
                // Tick boxes, one per row, the whole row clickable; the keyboard's one ringed.
                let mut y = body_top + body_h + px(16);
                for (i, (label, on)) in checks.iter().enumerate() {
                    let size = px(20);
                    let row = Rect { l: pad, t: y, r: cw - pad, b: y + px(30) };
                    let bx = Rect { l: pad, t: y + px(5), r: pad + size, b: y + px(5) + size };
                    if s.focus == Some(i) {
                        fill(mem, Rect { l: bx.l - px(3), t: bx.t - px(3), r: bx.r + px(3), b: bx.b + px(3) }, INK, px(9));
                        fill(mem, Rect { l: bx.l - px(1), t: bx.t - px(1), r: bx.r + px(1), b: bx.b + px(1) }, WHITE, px(7));
                    }
                    if *on {
                        fill(mem, bx, BLUE, px(6));
                        let mut t = bx;
                        text(mem, tick_f, "✓", &mut t, WHITE, 0x1 | 0x20 | 0x4);
                    } else {
                        fill(mem, bx, MUTED, px(6));
                        fill(mem, Rect { l: bx.l + px(2), t: bx.t + px(2), r: bx.r - px(2), b: bx.b - px(2) }, WHITE, px(4));
                    }
                    let mut t = Rect { l: bx.r + px(10), ..row };
                    text(mem, body_f, label, &mut t, INK, 0x20 | 0x4);
                    s.check_hits.push((row.l, row.t, row.r, row.b));
                    y += px(32);
                }
                // Buttons, right-aligned rows (wrapping when they don't fit on one); the first is
                // the main one.
                let by = if checks.is_empty() { body_top + body_h + px(24) } else { y + px(12) };
                let mut rects = Vec::new();
                let mut y = by;
                for row in &rows {
                    let total: i32 = row.iter().map(|&i| widths[i]).sum::<i32>() + gap * (row.len() as i32 - 1);
                    let mut x = cw - pad - total;
                    for &i in row {
                        rects.push((i, Rect { l: x, t: y, r: x + widths[i], b: y + bh }));
                        x += widths[i] + gap;
                    }
                    y += bh + gap;
                }
                let by = y - gap - bh;
                for (i, b) in &rects {
                    let hover = s.hover == Some(*i);
                    let (bg, fg) = if *i == 0 { (if hover { BLUE_DARK } else { BLUE }, WHITE) } else { (if hover { TRACK } else { SOFT }, INK) };
                    if s.focus == Some(checks.len() + *i) {
                        fill(mem, Rect { l: b.l - px(3), t: b.t - px(3), r: b.r + px(3), b: b.b + px(3) }, INK, px(15));
                        fill(mem, Rect { l: b.l - px(1), t: b.t - px(1), r: b.r + px(1), b: b.b + px(1) }, WHITE, px(13));
                    }
                    fill(mem, *b, bg, px(12));
                    let mut t = *b;
                    text(mem, btn_f, &buttons[*i], &mut t, fg, 0x1 | 0x20 | 0x4 | 0x8000); // CENTER, END_ELLIPSIS
                    s.hits.push((b.l, b.t, b.r, b.b));
                }
                want_height = (by + bh + px(26)) * 96 / dpi;
            } else {
                let mut top = 0;
                if !s.reason.is_empty() {
                    let mut r = Rect { l: pad, t: px(82), r: cw - pad, b: px(108) };
                    text(mem, head_f, super::REPAIR_HEADING, &mut r, INK, 0x20 | 0x4);
                    let mut r = Rect { l: pad, t: px(110), r: cw - pad, b: px(152) };
                    text(mem, body_f, s.reason, &mut r, MUTED, 0x10); // WORDBREAK
                    top = super::REASON_HEIGHT;
                    want_height += top;
                }
                let px = |v: i32| scale(h, v + top);
                let size = |v: i32| scale(h, v);
                let mut r = Rect { l: pad, t: px(88), r: cw - pad, b: px(116) };
                text(mem, head_f, &s.stage, &mut r, INK, 0x20 | 0x4 | 0x8000); // END_ELLIPSIS
                let bar = Rect { l: pad, t: px(126), r: cw - pad, b: px(140) };
                fill(mem, bar, TRACK, size(14));
                let width = bar.r - bar.l;
                match s.percent {
                    Some(p) => {
                        let f = ((width as f32) * p / 100.0) as i32;
                        if f > 0 {
                            fill(mem, Rect { r: bar.l + f.max(size(14)), ..bar }, BLUE, size(14));
                        }
                    }
                    None => {
                        let seg = width / 4;
                        let start = bar.l + ((s.sweep - 0.3) * width as f32) as i32;
                        let (a, b) = (start.max(bar.l), (start + seg).min(bar.r));
                        if b - a > size(7) {
                            fill(mem, Rect { l: a, r: b, ..bar }, BLUE, size(14));
                        }
                    }
                }
                let mut r = Rect { l: pad, t: px(148), r: cw - pad, b: px(170) };
                if let Some(p) = s.percent {
                    text(mem, body_f, &format!("{}%", p as i32), &mut r, MUTED, 0x20);
                }
                let mut r = Rect { l: pad, t: px(148), r: cw - pad, b: px(170) };
                text(mem, body_f, &s.eta, &mut r, MUTED, 0x2 | 0x20); // RIGHT
                let line = |f: isize, y: i32, words: &str, color: u32| {
                    let mut r = Rect { l: pad, t: px(y), r: cw - pad, b: px(y + 22) };
                    text(mem, f, words, &mut r, color, 0x1 | 0x20);
                };
                if !s.pictures.is_empty() {
                    let (top, tall, round, side, gap) = BOX;
                    fill(mem, Rect { l: pad, t: px(top), r: cw - pad, b: px(top + tall) }, SOFT, size(24));
                    for (i, p) in s.pictures.iter().enumerate() {
                        let l = pad + size(round + i as i32 * (side + gap));
                        draw_picture(mem, p, l, px(top + round), size(side));
                        // Its name: on two lines when it's long, and smaller when a word is too wide or two lines aren't enough.
                        let words = Rect { l: l - size(gap / 2 - 1), r: l + size(side + gap / 2 - 1), t: px(top + round + side), b: px(top + tall) };
                        for (n, f) in name_fonts.iter().enumerate() {
                            let mut r = words;
                            text(mem, *f, &p.name, &mut r, INK, 0x10 | 0x400); // WORDBREAK | CALCRECT
                            if n + 1 == name_fonts.len() || r.r - r.l <= words.r - words.l && r.b - r.t <= words.b - words.t - size(10) {
                                let t = words.t + (words.b - words.t - (r.b - r.t).min(words.b - words.t)) / 2;
                                text(mem, *f, &p.name, &mut Rect { t, ..words }, INK, 0x1 | 0x10 | 0x8000 | 0x2000);
                                break;
                            }
                        }
                    }
                } else {
                    line(small_f, 184, TIPS[s.tip % TIPS.len()], MUTED);
                }
                let mut lines = true;
                if !s.pictures.is_empty() {
                    (want_height, lines) = super::with_pictures(want_height, top, max_height(h));
                }
                let note = want_height - top - 36; // (px adds the reason's height)
                if s.preparing && lines {
                    line(btn_small_f, note - 24, FASTER, MUTED);
                }
                if lines {
                    line(small_f, note, super::closing_note(top > 0), 0x00B49A86);
                }
            }
            for f in [title_f, head_f, body_f, small_f, btn_small_f, btn_f, tick_f].into_iter().chain(name_fonts) {
                DeleteObject(f);
            }
            want_height
        }
    }

    /// The window as it would be drawn, without one: (width, height, RGBA).
    #[cfg(test)]
    pub fn shot(s: &mut State) -> (i32, i32, Vec<u8>) {
        unsafe {
            let size = |s: &State| if s.message.is_some() { 440 } else if !s.pictures.is_empty() { HEIGHTS.0 } else if s.preparing { HEIGHTS.1 } else { HEIGHTS.2 };
            let (w, h) = (WIDTH, size(s) + if s.reason.is_empty() { 0 } else { super::REASON_HEIGHT });
            let mut info = BmiHeader { size: std::mem::size_of::<BmiHeader>() as u32, width: w, height: -h, planes: 1, bit_count: 32, compression: 0, size_image: 0, xppm: 0, yppm: 0, clr_used: 0, clr_important: 0 };
            let mem = CreateCompatibleDC(0);
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(mem, &mut info, 0, &mut bits, 0, 0);
            assert!(!bits.is_null());
            let old = SelectObject(mem, bmp);
            draw(0, mem, w, h, s);
            GdiFlush();
            let px = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize).chunks(4).flat_map(|p| [p[2], p[1], p[0], 255]).collect();
            SelectObject(mem, old);
            DeleteObject(bmp);
            DeleteDC(mem);
            (w, h, px)
        }
    }
}

/// The macOS / Linux window, drawn with macroquad like the game: the same screens as the Windows one.
#[cfg(not(windows))]
mod mq {
    use super::{body_fits, button_rows, guard, key, state, Key, KeyResult, Picture, BOX, FASTER, HEIGHTS, TIPS};
    use macroquad::prelude::*;

    const BLUE: Color = Color::new(0.184, 0.502, 0.961, 1.0);
    const BLUE_DARK: Color = Color::new(0.106, 0.373, 0.800, 1.0);
    const TRACK: Color = Color::new(0.867, 0.906, 0.969, 1.0);
    const SOFT: Color = Color::new(0.918, 0.949, 1.0, 1.0);
    const INK: Color = Color::new(0.075, 0.188, 0.420, 1.0);
    const MUTED: Color = Color::new(0.290, 0.373, 0.525, 1.0);
    const WIDTH: f32 = 520.0;
    /// The tallest the window gets (in the units the screens are drawn in): fits a 1366x768
    /// screen at 150% with room for the title bar and a taskbar. A longer message is cut short.
    const MAX_HEIGHT: f32 = 440.0;

    /// A system font that reads well at small sizes (macroquad's own is a pixel font).
    fn system_font() -> Option<Font> {
        let paths = [
            "/System/Library/Fonts/Supplemental/Arial.ttf", "/Library/Fonts/Arial.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans.ttf", "/usr/share/fonts/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf", "/usr/share/fonts/liberation/LiberationSans-Regular.ttf",
        ];
        paths.iter().find_map(|p| std::fs::read(p).ok()).and_then(|b| load_ttf_font_from_bytes(&b).ok())
    }

    /// The same in bold, for headings and names (Windows' window has them bold too).
    fn system_bold() -> Option<Font> {
        let paths = [
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf", "/Library/Fonts/Arial Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans-Bold.ttf", "/usr/share/fonts/noto/NotoSans-Bold.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf", "/usr/share/fonts/liberation/LiberationSans-Bold.ttf",
        ];
        paths.iter().find_map(|p| std::fs::read(p).ok()).and_then(|b| load_ttf_font_from_bytes(&b).ok())
    }

    fn conf() -> Conf {
        // RustTD6's own icon, the game's (renderer/assets/icon). The installed launcher is a plain
        // program, not an app with an icon file, so without this a Mac's Dock shows a blank one.
        let icon = macroquad::miniquad::conf::Icon {
            small: *include_bytes!("../../renderer/assets/icon/icon16.rgba"),
            medium: *include_bytes!("../../renderer/assets/icon/icon32.rgba"),
            big: *include_bytes!("../../renderer/assets/icon/icon64.rgba"),
        };
        Conf { window_title: "RustTD6 Setup".into(), window_width: WIDTH as i32, window_height: 250, high_dpi: true,
               window_resizable: false, icon: Some(icon), ..Default::default() }
    }

    /// Makes the window `height` tall (in the units the screens are drawn in).
    fn resize(height: f32) {
        // macOS: the window takes its size in points and counts the title bar in it, where
        // request_new_screen_size sends pixels. On a Retina screen that made the window twice as
        // wide and tall as what's drawn in it, leaving the rest blank white.
        if cfg!(target_os = "macos") {
            const TITLE_BAR: f32 = 28.0;
            macroquad::miniquad::window::set_window_size(WIDTH as u32, (height + TITLE_BAR) as u32);
        } else {
            request_new_screen_size(WIDTH, height);
        }
    }

    pub fn run() {
        macroquad::Window::from_config(conf(), main_loop());
    }

    /// Lines of `text` that fit `width` at `size`.
    fn wrap(font: Option<&Font>, text: &str, size: u16, width: f32) -> Vec<String> {
        let mut lines = Vec::new();
        for para in text.split('\n') {
            let mut line = String::new();
            for word in para.split(' ') {
                let trial = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                if measure_text(&trial, font, size, 1.0).width > width && !line.is_empty() {
                    lines.push(std::mem::replace(&mut line, word.to_string()));
                } else {
                    line = trial;
                }
            }
            lines.push(line);
        }
        lines
    }

    fn text(font: Option<&Font>, s: &str, x: f32, y: f32, size: u16, color: Color) {
        draw_text_ex(s, x, y, TextParams { font, font_size: size, color, ..Default::default() });
    }

    /// A box with round corners (the picture's, the bar's: as the Windows version draws them).
    fn soft_box(b: Rect, r: f32, color: Color) {
        draw_rectangle(b.x + r, b.y, b.w - 2.0 * r, b.h, color);
        draw_rectangle(b.x, b.y + r, b.w, b.h - 2.0 * r, color);
        for (x, y) in [(b.x + r, b.y + r), (b.right() - r, b.y + r), (b.x + r, b.bottom() - r), (b.right() - r, b.bottom() - r)] {
            draw_circle(x, y, r, color);
        }
    }

    async fn main_loop() {
        prevent_quit();
        let font = system_font();
        let f = font.as_ref();
        let bold = system_bold();
        let fb = bold.as_ref().or(f);
        // The "RustTD6" wordmark (assets/brand), flattened onto the header blue: raw RGBA 330 x 59.
        let title_tex = Texture2D::from_rgba8(330, 59, include_bytes!("../assets/title.rgba"));
        title_tex.set_filter(FilterMode::Linear);
        let (lock, cv) = state();
        {
            guard(lock).hwnd = 1;
            cv.notify_all();
        }
        let mut confirm_stop = false;
        // The pictures shown, and their textures.
        let mut shown: Vec<(std::sync::Arc<Picture>, Texture2D)> = Vec::new();
        // Resized on the first frame: the window is first made WIDTH x 250 pixels, which on a
        // scaled screen (Linux at 150% or 200%) is smaller than what's drawn at that scale.
        let mut height = -1.0;
        loop {
            let frame = std::time::Instant::now();
            let (mx, my) = mouse_position();
            let mouse = vec2(mx, my);
            let clicked = is_mouse_button_pressed(MouseButton::Left);
            let quit = is_quit_requested();
            let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            let mut pressed_key = [
                (KeyCode::Tab, if shift { Key::BackTab } else { Key::Tab }),
                (KeyCode::Right, Key::Right), (KeyCode::Down, Key::Right),
                (KeyCode::Left, Key::Left), (KeyCode::Up, Key::Left),
                (KeyCode::Enter, Key::Enter), (KeyCode::KpEnter, Key::Enter),
                (KeyCode::Space, Key::Space), (KeyCode::Escape, Key::Escape),
            ].into_iter().find(|(c, _)| is_key_pressed(*c)).map(|(_, k)| k);
            // The state lock is held only while drawing this frame, never across next_frame().await, so
            // the download thread can update it between frames.
            let want = {
                let mut s = guard(lock);
                if s.done && s.message.is_none() {
                    break;
                }
                s.ticks += 1;
                s.sweep = (s.sweep + 0.024) % 1.3;
                if s.ticks.is_multiple_of(120) {
                    s.tip = (s.tip + 7) % TIPS.len();
                }
                clear_background(WHITE);
                draw_rectangle(0.0, 0.0, WIDTH, 64.0, BLUE);
                draw_texture_ex(&title_tex, 28.0, 15.0, WHITE, DrawTextureParams { dest_size: Some(vec2(165.0, 34.0)), ..Default::default() });
                let pad = 28.0;
                let mut want = if !s.preparing { HEIGHTS.2 } else if !s.pictures.is_empty() { HEIGHTS.0 } else { HEIGHTS.1 } as f32;
                // Closing the window: during a message it's the last button; while working, ask first.
                if quit {
                    if let Some((_, _, buttons)) = &s.message {
                        s.choice = Some(buttons.len().saturating_sub(1));
                        cv.notify_all();
                    } else {
                        confirm_stop = true;
                        s.focus = None;
                    }
                }
                // Esc while working asks to stop, like closing the window.
                if pressed_key == Some(Key::Escape) && s.message.is_none() && !confirm_stop {
                    confirm_stop = true;
                    s.focus = None;
                    pressed_key = None;
                }
                let stopping = confirm_stop && s.message.is_none();
                let message = if stopping {
                    let (heading, body) = super::stop_question(!s.reason.is_empty());
                    Some((heading.to_string(), body.to_string(),
                          vec!["Keep going".to_string(), "Stop".to_string()]))
                } else {
                    s.message.clone()
                };
                if let Some((heading, body, buttons)) = message {
                    // Keyboard: Tab / Shift+Tab (or the arrows) move over the tick boxes, then the
                    // buttons; Space uses the focused one; Enter presses the focused button (else the
                    // first); Esc the last.
                    let mut pressed = None;
                    let mut toggled = None;
                    if stopping && pressed_key == Some(Key::Escape) {
                        pressed = Some(0); // Esc on "Stop setting up?" keeps going
                    } else if let Some(k) = pressed_key {
                        let mut focus = s.focus;
                        match key(&mut focus, s.checks.len(), buttons.len(), k) {
                            KeyResult::Nothing | KeyResult::Moved => {}
                            KeyResult::Toggle(i) => toggled = Some(i),
                            KeyResult::Choose(i) => pressed = Some(i),
                        }
                        s.focus = focus;
                    }
                    let focus = s.focus;
                    let heading_lines = wrap(f, &heading, 20, WIDTH - 2.0 * pad);
                    let mut body_lines = wrap(f, &body, 15, WIDTH - 2.0 * pad);
                    let widths: Vec<f32> = buttons.iter().map(|b| (measure_text(b, f, 16, 1.0).width + 36.0).min(WIDTH - 2.0 * pad)).collect();
                    let rows = button_rows(&widths, WIDTH - 2.0 * pad, 10.0);
                    // Everything but the body, then as much of the body as still fits (a "..." line
                    // marks the cut).
                    let rest = 100.0 + 26.0 * heading_lines.len() as f32 + 4.0 + 6.0 + 32.0 * s.checks.len() as f32
                        + 14.0 + 48.0 * rows.len() as f32 + 10.0;
                    let fit = body_fits((21.0 * body_lines.len() as f32) as i32, rest as i32, MAX_HEIGHT as i32, 42) / 21;
                    if (fit as usize) < body_lines.len() {
                        body_lines.truncate(fit.max(1) as usize);
                        if let Some(last) = body_lines.last_mut() {
                            last.push_str(" ...");
                        }
                    }
                    let mut y = 100.0;
                    for line in &heading_lines {
                        text(f, line, pad, y, 20, INK);
                        y += 26.0;
                    }
                    y += 4.0;
                    for line in &body_lines {
                        text(f, line, pad, y, 15, MUTED);
                        y += 21.0;
                    }
                    // Tick boxes, the whole row clickable.
                    y += 6.0;
                    for (i, (label, on)) in s.checks.iter().enumerate() {
                        let row = Rect::new(pad, y, WIDTH - 2.0 * pad, 28.0);
                        let b = Rect::new(pad, y + 4.0, 20.0, 20.0);
                        if *on {
                            draw_rectangle(b.x, b.y, b.w, b.h, BLUE);
                            draw_line(b.x + 5.0, b.y + 10.0, b.x + 9.0, b.y + 15.0, 2.5, WHITE);
                            draw_line(b.x + 9.0, b.y + 15.0, b.x + 16.0, b.y + 5.0, 2.5, WHITE);
                        } else {
                            draw_rectangle_lines(b.x, b.y, b.w, b.h, 2.0, MUTED);
                        }
                        text(f, label, b.x + 30.0, y + 20.0, 16, INK);
                        if focus == Some(i) {
                            draw_rectangle_lines(row.x - 4.0, row.y, measure_text(label, f, 16, 1.0).width + 42.0, row.h, 2.0, INK);
                        }
                        if clicked && row.contains(mouse) {
                            toggled = Some(i);
                        }
                        y += 32.0;
                    }
                    if let Some(c) = toggled.and_then(|i| s.checks.get_mut(i)) {
                        c.1 = !c.1;
                    }
                    // Buttons, right-aligned rows (wrapping when they don't fit); the first is the main one.
                    y += 14.0;
                    let checks = s.checks.len();
                    for row in &rows {
                        let total: f32 = row.iter().map(|&i| widths[i]).sum::<f32>() + 10.0 * (row.len() as f32 - 1.0);
                        let mut x = WIDTH - pad - total;
                        for &i in row {
                            let r = Rect::new(x, y, widths[i], 38.0);
                            let hover = r.contains(mouse);
                            let (bg, fg) = if i == 0 { (if hover { BLUE_DARK } else { BLUE }, WHITE) } else { (if hover { TRACK } else { SOFT }, INK) };
                            draw_rectangle(r.x, r.y, r.w, r.h, bg);
                            if focus == Some(checks + i) {
                                draw_rectangle_lines(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 2.0, INK);
                            }
                            let tw = measure_text(&buttons[i], f, 16, 1.0).width;
                            text(f, &buttons[i], r.x + ((r.w - tw) / 2.0).max(6.0), r.y + 25.0, 16, fg);
                            if clicked && hover {
                                pressed = Some(i);
                            }
                            x += widths[i] + 10.0;
                        }
                        y += 48.0;
                    }
                    if let Some(i) = pressed {
                        if stopping {
                            if i == 1 {
                                drop(s);
                                crate::stop_children();
                                std::process::exit(0);
                            }
                            confirm_stop = false;
                            s.focus = None;
                        } else {
                            s.choice = Some(i);
                            cv.notify_all();
                        }
                    }
                    want = (y + 10.0).min(MAX_HEIGHT);
                } else {
                    let mut top = 0.0;
                    if !s.reason.is_empty() {
                        text(f, super::REPAIR_HEADING, pad, 100.0, 19, INK);
                        for (i, line) in wrap(f, s.reason, 15, WIDTH - 2.0 * pad).iter().take(2).enumerate() {
                            text(f, line, pad, 124.0 + 20.0 * i as f32, 15, MUTED);
                        }
                        top = super::REASON_HEIGHT as f32;
                        want += top;
                    }
                    let stage = s.stage.clone();
                    text(fb, &stage, pad, top + 106.0, 19, INK);
                    let bar = Rect::new(pad, top + 126.0, WIDTH - 2.0 * pad, 14.0);
                    soft_box(bar, bar.h / 2.0, TRACK);
                    match s.percent {
                        Some(p) => soft_box(Rect::new(bar.x, bar.y, (bar.w * p / 100.0).max(14.0), bar.h), bar.h / 2.0, BLUE),
                        None => {
                            let seg = bar.w / 4.0;
                            let start = bar.x + (s.sweep - 0.3) * bar.w;
                            let (a, b) = (start.max(bar.x), (start + seg).min(bar.x + bar.w));
                            if b > a {
                                soft_box(Rect::new(a, bar.y, (b - a).max(bar.h), bar.h), bar.h / 2.0, BLUE);
                            }
                        }
                    }
                    if let Some(p) = s.percent {
                        text(f, &format!("{}%", p as i32), pad, top + 164.0, 15, MUTED);
                    }
                    let eta_w = measure_text(&s.eta, f, 15, 1.0).width;
                    text(f, &s.eta, WIDTH - pad - eta_w, top + 164.0, 15, MUTED);
                    let line = |f: Option<&Font>, y: f32, words: &str, size: u16, color: Color| {
                        text(f, words, (WIDTH - measure_text(words, f, size, 1.0).width) / 2.0, y, size, color);
                    };
                    if !s.pictures.is_empty() {
                        shown.retain(|(q, _)| s.pictures.iter().any(|p| std::sync::Arc::ptr_eq(p, q)));
                        let (box_top, tall, round, side, gap) = BOX;
                        let top = top as i32 + box_top;
                        soft_box(Rect::new(pad, top as f32, WIDTH - 2.0 * pad, tall as f32), 12.0, SOFT);
                        for (i, p) in s.pictures.iter().enumerate() {
                            if !shown.iter().any(|(q, _)| std::sync::Arc::ptr_eq(p, q)) {
                                let n = crate::pictures::SIDE as u16;
                                let t = Texture2D::from_rgba8(n, n, &p.rgba);
                                t.set_filter(FilterMode::Linear);
                                shown.push((p.clone(), t));
                            }
                            let x = pad + (round + i as i32 * (side + gap)) as f32;
                            if let Some((_, t)) = shown.iter().find(|(q, _)| std::sync::Arc::ptr_eq(p, q)) {
                                draw_texture_ex(t, x, (top + round) as f32, WHITE, DrawTextureParams { dest_size: Some(vec2(side as f32, side as f32)), ..Default::default() });
                            }
                            // Its name: on two lines when it's long, and smaller when a word is too wide or two lines aren't enough.
                            let wide = (side + gap - 3) as f32;
                            for size in [15, 13, 11] {
                                let mut lines = wrap(fb, &p.name, size, wide);
                                if size > 11 && (lines.len() > 2 || lines.iter().any(|l| measure_text(l, fb, size, 1.0).width > wide)) {
                                    continue;
                                }
                                lines.truncate(2);
                                let step = size as f32 + 2.0;
                                let first = (top + round + side) as f32 + ((tall - round - side) as f32 - step * lines.len() as f32) / 2.0 + size as f32 - 1.0;
                                for (n, l) in lines.iter().enumerate() {
                                    text(fb, l, x + (side as f32 - measure_text(l, fb, size, 1.0).width) / 2.0, first + step * n as f32, size, INK);
                                }
                                break;
                            }
                        }
                    } else {
                        line(f, top + 198.0, TIPS[s.tip % TIPS.len()], 14, MUTED);
                    }
                    if s.preparing {
                        line(fb, want - 48.0, FASTER, 14, MUTED);
                    }
                    line(f, want - 24.0, super::closing_note(!s.reason.is_empty()), 13, Color::new(0.53, 0.60, 0.71, 1.0));
                }
                want
            };
            if (want - height).abs() > 1.0 {
                height = want;
                resize(height);
            }
            // Debug builds, RRBTD6_WINDOW_SHOTS=<folder>: what is drawn, a picture every 60 frames.
            #[cfg(debug_assertions)]
            if let Some(to) = std::env::var_os("RRBTD6_WINDOW_SHOTS") {
                let ticks = guard(lock).ticks;
                if ticks % 60 == 50 {
                    let shot = get_screen_data();
                    let row = shot.width as usize * 4;
                    let px: Vec<u8> = shot.bytes.chunks(row).rev().flatten().copied().collect();
                    let file = std::fs::File::create(std::path::Path::new(&to).join(format!("{ticks}.png")));
                    if let Ok(file) = file {
                        let mut e = png::Encoder::new(file, shot.width as u32, shot.height as u32);
                        e.set_color(png::ColorType::Rgba);
                        let _ = e.write_header().and_then(|mut w| w.write_image_data(&px));
                    }
                }
            }
            next_frame().await;
            // 30 frames a second: with nothing to wait for (a Mac with its lid closed) it drew over 1,000, a whole core.
            std::thread::sleep(std::time::Duration::from_millis(33).saturating_sub(frame.elapsed()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The window drawn into memory (Windows; no window opens). RRBTD6_WINDOW_SHOTS=<folder> RRBTD6_WINDOW_ART=<local_extracted>
    // writes one PNG a stage.
    #[cfg(windows)]
    #[test]
    fn the_window_shows_three_pictures_with_their_names() {
        let working = |stage: &str, pictures: Vec<Arc<Picture>>| State { stage: stage.into(), percent: Some(34.0), eta: "About 9 min left".into(), preparing: true, pictures, ..Default::default() };
        let n = crate::pictures::SIDE;
        let made_up = |c: u8| Arc::new(Picture { name: "A tower with a really long name that needs lines".into(), rgba: [c, 30, 40, 255].repeat(n * n) });
        let (w, h, px) = win::shot(&mut working("Preparing towers", vec![made_up(200), made_up(100)]));
        let at = |x: i32, y: i32| px[((y * w + x) * 4) as usize..][..3].to_vec();
        assert_eq!((w, h), (520, HEIGHTS.0));
        assert_eq!([28 + 80, 28 + 231, 28 + 382].map(|x| at(x, BOX.0 + 80)), [[200, 30, 40], [100, 30, 40], [234, 242, 255]]);
        assert_eq!(at(10, BOX.0 + 20), [255, 255, 255]);
        assert_eq!(win::shot(&mut working("Preparing setup", Vec::new())).1, HEIGHTS.1);
        assert_eq!(win::shot(&mut State::default()).1, 250);
        let (Some(to), Some(art)) = (std::env::var_os("RRBTD6_WINDOW_SHOTS"), std::env::var_os("RRBTD6_WINDOW_ART")) else { return };
        // (In setup's own order; the last one as a repair shows it.)
        for (i, (stage, reason)) in [("Reading your BTD6 files", ""), ("Preparing sprites and fonts", ""), ("Preparing upgrades", ""), ("Preparing maps", ""), ("Preparing towers", ""), ("Preparing menus", ""),
            ("Preparing heroes and more towers", ""), ("Preparing bloons and bosses", ""), ("Preparing effects", ""), ("Preparing sounds", ""), ("Packing large files", ""), ("Preparing bloons and bosses", REPAIR_CHECK)].into_iter().enumerate() {
            let p = if i == 0 { Vec::new() } else { crate::pictures::three(std::path::Path::new(&art), stage) };
            assert!(i == 0 || p.len() == 3, "{stage}");
            let mut s = State { reason, ..working(stage, p) };
            s.percent = Some(3.0 + 8.0 * i as f32);
            let (w, h, px) = win::shot(&mut s);
            let mut e = png::Encoder::new(std::fs::File::create(std::path::Path::new(&to).join(format!("{i:02}.png"))).unwrap(), w as u32, h as u32);
            e.set_color(png::ColorType::Rgba);
            e.write_header().unwrap().write_image_data(&px).unwrap();
        }
    }

    // A 1366x768 screen with a taskbar, at 100 %, 125 % and 150 %.
    #[test]
    fn the_window_with_its_pictures_fits_a_small_screen() {
        for (work, frame, dpi) in [(728, 31, 96), (718, 38, 120), (708, 46, 144)] {
            let most = max_client_height(work, frame, dpi);
            assert!(HEIGHTS.0 <= most, "{dpi}");
            // A repair's reason as well: without the last lines where there's no room for them.
            let (tall, lines) = with_pictures(HEIGHTS.0 + REASON_HEIGHT, REASON_HEIGHT, most);
            assert!(tall <= most && lines == (dpi < 144), "{dpi}: {tall} of {most}");
        }
    }

    // (One test for both: the window's state is one for the whole program.)
    #[test]
    fn a_steps_own_lines_keep_its_name() {
        for (label, shown) in [("Preparing towers", "Preparing towers"), ("Models: 021-Druid", "Preparing towers"), ("Packing large files", "Packing large files"), ("packing files (3/40)", "Packing large files")] {
            line(&format!("[##--]  34.0% | {label} | ETA: ~9m (estimate)"));
            assert_eq!(guard(&state().0).stage, shown);
        }
    }

    // Linux with no display: setup's error screen ends on Close, not on "Try again" or the log.
    #[cfg(not(windows))]
    #[test]
    fn with_no_window_and_nobody_to_ask_setup_closes_instead_of_retrying() {
        assert_eq!(fallback_ask("Couldn't find BTD6", "", &["Find BTD6 myself", "Try again", "Open setup log", "Close"]), 3);
        assert_eq!(fallback_ask("Setup stopped", "", &["Try again", "Open setup log", "Close"]), 2);
        assert_eq!(fallback_ask("RustTD6 closed unexpectedly", "", &["Open folder", "Report on GitHub", "Continue"]), 2);
    }

    #[test]
    fn the_state_stays_usable_after_a_panic_while_it_was_held() {
        let lock = Mutex::new(State { stage: "Extracting".into(), ..Default::default() });
        let _ = std::thread::scope(|scope| scope.spawn(|| {
            let _held = lock.lock().unwrap();
            panic!("a panic while drawing");
        }).join());
        assert!(lock.is_poisoned());
        let mut s = guard(&lock);
        assert_eq!(s.stage, "Extracting");
        s.stage = "Still going".into();
        drop(s);
        assert_eq!(guard(&lock).stage, "Still going");
    }

    /// A repair says so for as long as it runs, under every stage; an ordinary setup doesn't.
    #[test]
    fn a_repair_says_why_without_naming_files() {
        repairing(REPAIR_DAMAGED);
        stage("Getting ready");
        line("[###---]  12.3% | Preparing maps | ETA: ~5m (estimate)");
        {
            let s = guard(&state().0);
            assert_eq!((s.reason, s.stage.as_str(), s.eta.as_str()), (REPAIR_DAMAGED, "Preparing maps", "About 5 min left"));
        }
        repairing("");
        assert_eq!(guard(&state().0).reason, "");
        for text in [REPAIR_DAMAGED, REPAIR_CHECK, REPAIR_COMPARE, REPAIR_ALL] {
            assert!(text.ends_with("Your saves, settings and mods are safe.") && !text.contains('/') && !text.contains('{'));
        }
        assert!(stop_question(true).0.contains("repairing") && stop_question(false).0.contains("setting up"));
    }

    #[test]
    fn a_download_shows_its_share_and_its_megabytes() {
        assert_eq!(download_text(0, 0), None);
        assert_eq!(download_text(0, 100 << 20), Some((0.0, "0.0 of 100.0 MB".into())));
        assert_eq!(download_text(25 << 20, 100 << 20), Some((25.0, "25.0 of 100.0 MB".into())));
        // Never past the end, whatever the server sends.
        assert_eq!(download_text(300 << 20, 100 << 20), Some((100.0, "100.0 of 100.0 MB".into())));
    }

    #[test]
    fn tab_and_shift_tab_go_round_every_control() {
        // Two tick boxes and three buttons: Tab order is box 0, box 1, button 0, 1, 2.
        let mut f = None;
        let seen: Vec<_> = (0..6).map(|_| { key(&mut f, 2, 3, Key::Tab); f.unwrap() }).collect();
        assert_eq!(seen, [0, 1, 2, 3, 4, 0]);
        let mut f = None;
        let seen: Vec<_> = (0..6).map(|_| { key(&mut f, 2, 3, Key::BackTab); f.unwrap() }).collect();
        assert_eq!(seen, [4, 3, 2, 1, 0, 4]);
        // The arrows move the same way.
        let mut f = Some(4);
        assert_eq!(key(&mut f, 2, 3, Key::Right), KeyResult::Moved);
        assert_eq!(f, Some(0));
        assert_eq!(key(&mut f, 2, 3, Key::Left), KeyResult::Moved);
        assert_eq!(f, Some(4));
    }

    #[test]
    fn enter_space_and_esc_use_the_controls() {
        // Nothing focused: Enter is the main (first) button, Esc the last, Space does nothing.
        let mut f = None;
        assert_eq!(key(&mut f, 1, 3, Key::Enter), KeyResult::Choose(0));
        assert_eq!(key(&mut f, 1, 3, Key::Escape), KeyResult::Choose(2));
        assert_eq!(key(&mut f, 1, 3, Key::Space), KeyResult::Nothing);
        // A focused tick box: Space ticks it, Enter still presses the main button.
        let mut f = Some(0);
        assert_eq!(key(&mut f, 1, 3, Key::Space), KeyResult::Toggle(0));
        assert_eq!(key(&mut f, 1, 3, Key::Enter), KeyResult::Choose(0));
        // A focused button: Space and Enter press it.
        let mut f = Some(2);
        assert_eq!(key(&mut f, 1, 3, Key::Space), KeyResult::Choose(1));
        assert_eq!(key(&mut f, 1, 3, Key::Enter), KeyResult::Choose(1));
        // Esc is the last button wherever the focus is.
        assert_eq!(key(&mut f, 1, 3, Key::Escape), KeyResult::Choose(2));
        // A focus left over from a bigger message starts again.
        let mut f = Some(9);
        assert_eq!(key(&mut f, 0, 2, Key::Tab), KeyResult::Moved);
        assert_eq!(f, Some(0));
        // No controls: keys do nothing.
        let mut f = None;
        assert_eq!(key(&mut f, 0, 0, Key::Enter), KeyResult::Nothing);
        assert_eq!(f, None);
    }

    #[test]
    fn buttons_wrap_into_rows_that_fit() {
        // One row when they fit; the next row when not; a too-wide button alone on its row.
        assert_eq!(button_rows(&[100.0, 100.0, 100.0], 464.0, 10.0), vec![vec![0, 1, 2]]);
        assert_eq!(button_rows(&[200.0, 200.0, 200.0], 464.0, 10.0), vec![vec![0, 1], vec![2]]);
        assert_eq!(button_rows(&[500.0, 100.0], 464.0, 10.0), vec![vec![0], vec![1]]);
        assert_eq!(button_rows::<f32>(&[], 464.0, 10.0), vec![Vec::<usize>::new()]);
        // The Windows window lays out in physical pixels: at 100%, 150% and 200% the same
        // buttons make the same rows, because the widths and the room scale together.
        for scale in [1, 3, 2] {
            let k = if scale == 3 { 1.5 } else { scale as f64 };
            let w: Vec<i32> = [180.0, 150.0, 140.0].iter().map(|x| (x * k) as i32).collect();
            assert_eq!(button_rows(&w, (464.0 * k) as i32, (10.0 * k) as i32), vec![vec![0, 1], vec![2]]);
        }
    }

    #[test]
    fn a_long_message_keeps_its_buttons_on_screen() {
        // Room for everything: the body is whole.
        assert_eq!(body_fits(100, 200, 460, 42), 100);
        // Too long: the body is cut to what's left.
        assert_eq!(body_fits(900, 200, 460, 42), 260);
        // Even when the rest alone is too tall, a little of the body stays.
        assert_eq!(body_fits(900, 450, 460, 42), 42);
        assert_eq!(body_fits(20, 450, 460, 42), 20);
    }

    #[test]
    fn the_window_fits_a_small_screen_at_any_scale() {
        // 1366x768 with a 40 pixel taskbar (at 100%) leaves 728 pixels; the window is 520
        // logical pixels wide and its frame about 40 pixels tall at 100%.
        for dpi in [96u32, 144, 192] {
            let k = dpi as i32;
            let work = 768 - 40 * k / 96;
            let frame = 40 * k / 96;
            let max = max_client_height(work, frame, dpi);
            // In physical pixels the tallest window fits the work area...
            assert!(max * k / 96 + frame <= work, "dpi {dpi}: {max}");
            // ...and still holds the 250-pixel progress screen up to 150%.
            if dpi <= 144 {
                assert!(max >= 250, "dpi {dpi}: {max}");
            }
            // The 520-wide window fits across.
            assert!(520 * k / 96 <= 1366);
        }
        // Never less than a usable 200.
        assert_eq!(max_client_height(100, 40, 192), 200);
    }
}
