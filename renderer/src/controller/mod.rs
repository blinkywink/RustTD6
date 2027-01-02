//! Playing with a controller (docs/dev/CONTROLLER.md: the research, the layout and the reasons).
//!
//! The controller never reaches the simulation. It moves the pointer and presses the mouse button
//! and keys the game already listens to (`macroquad::input::inject`), so a match can't tell it
//! from a mouse and a keyboard: co-op and replays get the same commands.
//!
//! - `device`: reads the pads on a thread of its own; `pad`: all of them as one, with edges.
//! - `shape`: dead zones, curves, repeat; `core`: what each button does, as events; `play`: the same
//!   in a match, which it sees through `Field` (controller_field.rs: to look at, not to touch).
//! - `menu`: outside a match, the hand going from button to button.
//! - `binds`: which button does what in a match; `rows`: the options, in Settings > Advanced > Controller.
//! - `awake`: keeps the screen on while somebody plays with a controller.
//! - `targets`: the buttons on the screen, for the D-pad; `keyboard`: Steam's, for text fields.
//!
//! Nothing here draws: what a player sees are the game's own screens and cursor.
//! - Here: the hooks main.rs and the menus call. Without a controller each is one check.
mod awake;
mod beside;
mod binds;
mod core;
mod device;
#[cfg(windows)]
mod device_windows;
mod keyboard;
mod menu;
pub(crate) mod pad;
mod panel;
mod play;
mod raw;
pub mod rows;
mod settings;
mod shape;
mod targets;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod tests_menu;
#[cfg(test)]
mod tests_play;

pub use self::core::{MatchView, Place, Refused};
#[cfg(test)]
pub use self::beside::spot as beside_spot;
pub use self::panel::{Can, Slot};
pub use self::play::{Ability, Field, Item, Tile, Tower};
pub use self::raw::takes_clicks;
pub use self::targets::{OnCard, a_card, asked as asked_for, cover, curtain, drawn, nowhere, on_card, watching};
use self::core::{Core, Now, Out};
use macroquad::input::inject;
use macroquad::prelude::*;
use settings::Settings;
use std::cell::RefCell;

#[derive(Default)]
struct State {
    core: Core,
    settings: Option<Settings>,
    asked: Asked,
    played: bool,
    keyboard: keyboard::Keyboard,
    awake: awake::Awake,
    pad_last: bool,
    /// The action whose row in the settings waits for a button.
    waiting: Option<&'static str>,
}

/// What the controller wants that isn't a click or a key.
#[derive(Default)]
pub struct Asked {
    /// The pause menu.
    pub pause: bool,
    /// This tower of the shop in hand.
    pub tower: Option<String>,
    /// This tile of the shop marked.
    pub mark: Option<usize>,
    /// The game's own words for why nothing happened.
    pub refused: Option<Refused>,
    /// Hotkeys pressed, by action.
    actions: Vec<String>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
    /// Whether `asked` has anything: the one check the hotkeys make without a controller.
    static ANY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The game's own input, as `Out`.
struct GameInput<'a> { asked: &'a mut Asked }

impl Out for GameInput<'_> {
    fn pointer(&mut self, at: Vec2) { inject::pointer(at.x, at.y); }
    fn button(&mut self, down: bool) { inject::button(MouseButton::Left, down); }
    fn drop_button(&mut self) { inject::drop_button(MouseButton::Left); }
    // (The wheel as the platform reports it: hud::wheel_notches.)
    fn wheel(&mut self, notches: f32) { inject::wheel(0.0, if cfg!(windows) { notches * 120.0 } else { notches }); }
    fn across(&mut self, notches: f32) { inject::wheel(if cfg!(windows) { notches * 120.0 } else { -notches }, 0.0); }
    fn key(&mut self, key: KeyCode, down: bool) { inject::key(key, down); }
    fn pause(&mut self) { self.asked.pause = true; }
    fn ask(&mut self, action: &str) { self.asked.actions.push(action.to_string()); ANY.set(true); }
    fn refuse(&mut self, why: Refused) { self.asked.refused = Some(why); }
    fn take(&mut self, tower: &str) { self.asked.tower = Some(tower.to_string()); }
    fn mark(&mut self, tile: usize) { self.asked.mark = Some(tile); }
}

/// Whether the game is what the player is using. Every program hears a controller, in front or not.
fn in_front() -> bool {
    #[cfg(target_os = "macos")]
    {
        use objc::{class, msg_send, runtime::{BOOL, NO, Object}, sel, sel_impl};
        let active: BOOL = unsafe { let app: *mut Object = msg_send![class!(NSApplication), sharedApplication]; msg_send![app, isActive] };
        if active == NO { return false; }
    }
    !miniquad::window::other_window_active() && !miniquad::window::is_minimized()
}

/// Whether this automatic run has a made-up pad (RRBTD6_AUTOTEST_PAD); real ones are left out then.
fn script_set() -> bool {
    static SET: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SET.get_or_init(|| std::env::var_os("RRBTD6_AUTOTEST").is_some() && std::env::var_os("RRBTD6_AUTOTEST_PAD").is_some())
}

/// RRBTD6_AUTOTEST_PAD=frame:Button,...: that button of a made-up pad, held for five frames, or for
/// frame:Button*30 thirty; frame:LeftX=0.8*20 pushes a stick. The
/// events go the way a real pad's do.
pub fn scripted(frame: u32) {
    if !script_set() { return; }
    static CONNECTED: std::sync::Once = std::sync::Once::new();
    CONNECTED.call_once(|| device::push(pad::Event::Connected { pad: 0 }));
    if std::env::var("RRBTD6_AUTOTEST_PAD").is_ok_and(|v| v == "crawl") { crawl(frame); return; }
    for step in std::env::var("RRBTD6_AUTOTEST_PAD").unwrap_or_default().split(',') {
        let Some((at, name)) = step.split_once(':') else { continue };
        let Ok(at) = at.trim().parse::<u32>() else { continue };
        let (name, held) = name.trim().split_once('*').map_or((name.trim(), 5), |(n, held)| (n, held.parse().unwrap_or(5)));
        if frame != at && frame != at + held { continue; }
        if frame == at { eprintln!("autotest pad {frame}: {name}"); }
        // (A stick: LeftX=0.8*20, back in the middle after 20 frames.)
        match name.split_once('=') {
            Some((axis, value)) => { scripted_stick(axis, if frame == at { value.parse().unwrap_or(0.0) } else { 0.0 }); }
            None => { scripted_button(name, frame == at); }
        }
    }
}

/// A button of the made-up pad by its name; false: there is none of that name (or no made-up pad).
pub fn scripted_button(name: &str, down: bool) -> bool {
    use pad::Button::*;
    let Some(button) = [South, East, West, North, L1, R1, L2, R2, Select, Start, L3, R3, Up, Right, Down, Left].into_iter().find(|b| format!("{b:?}") == name) else { return false };
    if !script_set() { return false; }
    // (The triggers count by how far they're pulled.)
    let axis = match button { L2 => Some(pad::Axis::L2), R2 => Some(pad::Axis::R2), _ => None };
    device::push(match axis {
        Some(axis) => pad::Event::Axis { pad: 0, axis, value: if down { 1.0 } else { 0.0 } },
        None => pad::Event::Button { pad: 0, button, down },
    });
    true
}

/// A stick of the made-up pad ("LeftX", ...), pushed and left there.
pub fn scripted_stick(axis: &str, value: f32) -> bool {
    use pad::Axis::*;
    let Some(axis) = [LeftX, LeftY, RightX, RightY].into_iter().find(|a| format!("{a:?}") == axis) else { return false };
    if !script_set() { return false; }
    device::push(pad::Event::Axis { pad: 0, axis, value });
    true
}

/// RRBTD6_AUTOTEST_PAD=crawl: the D-pad really pressed until every way from every button that can be got to was taken, then which of the
/// buttons seen it never stood on ("pad crawl: ..."; menu.rs's `out_of_reach` only works it out).
fn crawl(frame: u32) {
    /// The buttons seen (where they first lay) and whether the hand was there, and where each way led from each.
    #[derive(Default)]
    struct Crawl { seen: std::collections::BTreeMap<u64, (Rect, bool)>, led: std::collections::HashMap<u64, [Option<u64>; 4]>, again: std::collections::HashSet<(u64, usize)>, last: Option<(u64, usize)>, held: Option<pad::Button>, presses: u32, done: bool }
    thread_local! { static CRAWL: std::cell::RefCell<Crawl> = std::cell::RefCell::default(); }
    // (Once what opens stands still.)
    targets::keep_names();
    if frame < 300 { return; }
    CRAWL.with_borrow_mut(|c| {
        if frame % 24 == 5 && let Some(button) = c.held.take() { device::push(pad::Event::Button { pad: 0, button, down: false }); }
        if frame % 24 != 0 || c.done { return; }
        let here = STATE.with_borrow(|s| {
            // (A cell that draws two nodes in one place is one button; `turn_all` makes one of them only of those in sight.)
            let mut places: Vec<Vec2> = Vec::new();
            for t in s.core.targets.iter().chain(&s.core.away).filter(|t| t.id != 0) {
                let at = t.whole.center();
                if places.iter().any(|p| p.distance_squared(at) < 36.0) { continue; }
                places.push(at);
                c.seen.entry(t.id).or_insert((t.whole, false));
            }
            s.core.stands_on().map_or(0, |t| t.id)
        });
        if let Some(s) = c.seen.get_mut(&here) { s.1 = true; }
        if std::env::var_os("RRBTD6_TIMING").is_some() {
            STATE.with_borrow(|s| eprintln!("pad crawl at {frame}: {} on {} {:?}, no scrolling in {:?}, away {}", c.last.map_or("-".into(), |l| format!("{:?}", core::DIRECTIONS[l.1].0)), targets::named(here), s.core.stands_on().map(|t| (t.whole, t.list)), s.core.no_scroll(), s.core.away.len()));
        }
        if let Some((from, way)) = c.last { 
            // (Twice: a flick back the way the hand came leads to where it was, not to what lies next.)
            let known = !c.again.insert((from, way)) || from == here;
            let led = c.led.entry(from).or_default();
            if known { led[way] = Some(here); }
        }
        c.led.entry(here).or_default();
        // The shortest way over known steps to a button with a way not taken yet.
        let mut from = std::collections::HashMap::from([(here, None)]);
        let mut next = std::collections::VecDeque::from([here]);
        let mut step = None;
        while let Some(at) = next.pop_front() {
            let led = c.led.get(&at).copied().unwrap_or_default();
            if let Some(way) = led.iter().position(Option::is_none) {
                let (mut at, mut way) = (at, way);
                while let Some(Some((before, by))) = from.get(&at).copied() { (at, way) = (before, by); }
                step = Some(way);
                break;
            }
            for (way, to) in led.into_iter().enumerate() {
                let to = to.unwrap_or(at);
                if !from.contains_key(&to) { from.insert(to, Some((at, way))); next.push_back(to); }
            }
        }
        if step.is_none() || c.presses % 300 == 299 {
            let never: Vec<String> = c.seen.iter().filter(|(_, s)| !s.1).map(|(id, (r, _))| format!("{}@{:.0},{:.0},{:.0},{:.0}", targets::named(*id), r.x, r.y, r.w, r.h)).collect();
            eprintln!("pad crawl: {}, {} presses, {} of {} buttons, never: {}", if step.is_none() { "all ways taken" } else { "so far" }, c.presses, c.seen.len() - never.len(), c.seen.len(), never.join(" "));
        }
        let Some(way) = step else { c.done = true; return };
        let button = core::DIRECTIONS[way].0;
        device::push(pad::Event::Button { pad: 0, button, down: true });
        (c.held, c.last) = (Some(button), Some((here, way)));
        c.presses += 1;
    });
}

/// A controller, not the mouse or a finger, was used last.
pub fn driving() -> bool {
    STATE.with_borrow(|s| !s.core.mouse_last && s.core.pads.connected())
}

/// Once as every frame starts, before anything reads the input.
pub fn frame(place: Place) {
    // (Automatic runs have no player: a pad on the desk must not steer a benchmark.)
    static PLAYED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*PLAYED.get_or_init(|| std::env::var_os("RRBTD6_AUTOTEST").is_none()) && !script_set() { return; }
    if script_set() { FRAMES.set(FRAMES.get() + 1); } else { device::start(); }
    let events = device::take();
    STATE.with_borrow_mut(|s| {
        // (Lost: the last one went, and what it held is still to be let go.)
        if events.is_empty() && !s.core.pads.connected() && !s.core.pads.lost && !s.core.pads.waits() && s.waiting.is_none() { return; }
        s.settings();
        let State { core, settings: Some(settings), asked, played, keyboard, awake, pad_last, waiting } = s else { return };
        // (Nothing of ours is in this frame yet: these are the mouse's and the keyboard's own.)
        if is_mouse_button_pressed(MouseButton::Left) { *waiting = None; }
        if is_mouse_button_pressed(MouseButton::Left) || get_last_key_pressed().is_some() { *pad_last = false; }
        *asked = Asked::default();
        ANY.set(false);
        core.pads.swap(settings.swaps());
        for event in events { core.pads.arrive(event); }
        core.pads.intake(core.match_play.busy(), false);
        *pad_last |= core.pads.used;
        core.mouse_last = !*pad_last;
        keyboard.frame(inject::listening(), *pad_last, get_time());
        targets::turn_all(core.pads.connected(), vec2(screen_width(), screen_height()), &mut core.targets, &mut core.away, &mut core.parts);
        let mut out = GameInput { asked };
        if !in_front() && !script_set() { core.let_go(&mut out); return; }
        if awake.due(core.pads.used, get_time()) { awake::tell(); }
        // A settings row waits for a button: that button does nothing else.
        if waiting.is_some() {
            if let Some(button) = core.listen(now(), &mut out) { s.got(button); }
            return;
        }
        // (A match has its turn in `play`, once this frame's game and camera are there. While it's
        // still loading there's none, and the pointer moves here.)
        if std::mem::take(played) && place == Place::Match { return; }
        core.step(place, &MatchView::default(), now(), settings, &mut out);
    });
}

/// The controller's clock: with a made-up pad 60 frames a second whatever the computer does, so a
/// run's presses land on the same things every time.
fn time() -> f64 { if script_set() { FRAMES.get() as f64 / 60.0 } else { get_time() } }
thread_local! { static FRAMES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }

fn now() -> Now { Now { dt: if script_set() { 1.0 / 60.0 } else { get_frame_time() }, time: time(), size: vec2(screen_width(), screen_height()), pointer: mouse_position().into() } }

/// The controller's frame of a match, before the hotkeys and the mouse are read. What comes back
/// is for main.rs to do as the hotkeys do it.
pub fn play<F: Field>(field: impl FnOnce() -> F) -> Asked {
    STATE.with_borrow_mut(|s| {
        let State { core, settings: Some(settings), asked, played, waiting, .. } = s else { return Asked::default() };
        if waiting.is_some() || !core.pads.connected() && !core.pads.lost { return Asked::default(); }
        *played = true;
        // (What has come since the frame began: the match reads its input as late as it can.)
        for event in device::take() { core.pads.arrive(event); }
        core.pads.intake(core.match_play.busy(), true);
        if in_front() || script_set() { core.play(&field(), now(), settings, &mut GameInput { asked }); }
        Asked { pause: std::mem::take(&mut asked.pause), tower: asked.tower.take(), mark: asked.mark.take(), refused: asked.refused.take(), actions: Vec::new() }
    })
}

/// Tests: an event on its way from a pad, as the thread that reads them keeps it for the next frame.
#[cfg(test)]
pub(crate) fn arrive(inbox: &mut Vec<pad::Event>, event: pad::Event) { device::add(inbox, event); }
#[cfg(test)]
pub(crate) use targets::{ahead, turn};
#[cfg(test)]
pub(crate) use shape::FEEL;

/// Where to draw the hand for this pointer: where it is, or a moment behind after a controller's jump.
pub fn hand(pointer: Vec2) -> Vec2 {
    if !watching() { return pointer; }
    STATE.with_borrow(|s| pointer + s.core.behind(time()))
}

/// A controller turns the page this frame (LB and RB, or the hand past the page's edge): back -1, on 1. For screens
/// that don't take the arrow keys.
pub fn page_turned() -> i32 {
    if !watching() { return 0; }
    STATE.with_borrow(|s| s.core.tapped(KeyCode::Right) as i32 - s.core.tapped(KeyCode::Left) as i32)
}

/// The menu walker: the places no way of the D-pad leads to from the first one (none without a controller).
pub fn out_of_reach() -> Vec<Rect> {
    if !watching() { return Vec::new(); }
    STATE.with_borrow(|s| if s.core.targets.is_empty() { Vec::new() } else { s.core.out_of_reach(0).iter().map(|t| t.whole).collect() })
}

/// Automatic runs (RRBTD6_AUTOTEST_STOPS): where the hand stops, where X goes, and what's named like a button and is no stop.
pub fn tell_stops() {
    let list = |all: Vec<Rect>| all.iter().map(|r| format!("{:.0},{:.0},{:.0},{:.0}", r.x, r.y, r.w, r.h)).collect::<Vec<_>>().join(" ");
    STATE.with_borrow(|s| eprintln!("autotest stops: {} | {} | {}", list(s.core.targets.iter().map(|t| t.rect).collect()), list(s.core.parts.iter().map(|t| t.rect).collect()), list(targets::what_was_left_out())));
}

/// Where the hint for X belongs: on the first small button of the card the hand is on.
pub fn hint() -> Option<Rect> { if watching() { STATE.with_borrow(|s| s.core.hint()) } else { None } }

/// Whether the controller pressed this action's hotkey this frame (keybinds.rs).
pub fn asked(action: &str) -> bool { ANY.get() && STATE.with_borrow(|s| s.asked.actions.iter().any(|a| a == action)) }
