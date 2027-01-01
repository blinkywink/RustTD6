//! Presses everything on a screen (developer tool, autotests only; tools/menu_walk.py runs it over all screens).
//! RRBTD6_WALK=1: once the screen stands still, every control the node trees draw is scrolled into view if it has to be, clicked
//! with the mouse as a player would, and what is drawn before and after is compared. Told on stderr, one "walk: ..." line each:
//!   screen <key> <controls>             the screen it stands on (key: which trees its controls hang in)
//!   control <id> <x> <y> <w> <h>        each control found there
//!   press <id>                          about to press it (the last one, if the game ends there)
//!   done <id> <what>                    changed / nothing / opens <key>
//!   fault <kind> <id> ...               offscreen, cut, covered, unreachable, overlap, noback, text
//! RRBTD6_WALK_PATH=<id>;;<id>: these are pressed first, to stand on a deeper screen. RRBTD6_WALK_SKIP=<file>: ids left out, a
//! line each. RRBTD6_WALK_SAME=<n>: of a list's alike entries the first n - 1 and the last (default 6). RRBTD6_WALK_SHOTS=<folder>:
//! a picture of the screen, and one of whatever has a fault. RRBTD6_WALK_FINGER=1: with a finger. With a made-up controller
//! (RRBTD6_AUTOTEST_PAD) also: fault nopad, no way of the D-pad leads there.
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use macroquad::autotest::{push, Input};
use macroquad::prelude::*;

/// Frames a press, a scroll and a way back get before the screen is looked at.
const SETTLE: u32 = 45;
/// The same in seconds: a machine that draws fast shows more frames of an opening screen.
const SETTLE_TIME: f64 = 0.7;
const IDLE: u32 = 12;
const WHEEL_GAP: u32 = 4;

#[derive(Clone, Debug)]
struct Control {
    id: String,
    /// Where it lies, and what of it can be seen.
    at: Rect,
    shown: Rect,
    clip: Option<Rect>,
    blocked: bool,
}

#[derive(Default, Clone)]
struct Frame {
    controls: Vec<Control>,
    items: HashMap<u64, u64>,
    /// The popup over the page (`curtain`), empty without one.
    over: String,
}

#[derive(Default)]
struct Drawing {
    path: Vec<String>,
    seen: HashMap<String, u32>,
    now: Frame,
    texts: Vec<(String, String, Rect, Rect)>,
}

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Start,
    Path(usize, u32),
    Idle(u32),
    Scroll { id: String, turns: u32, wait: u32, way: f32, before: f32, turned: bool },
    Pressed { id: String, wait: u32 },
    Back { id: String, tries: u32, wait: u32 },
    End,
}

struct Walk {
    step: Step,
    last: Frame,
    base: Frame,
    /// What moves by itself, or because of the pointer.
    restless: HashSet<u64>,
    done: HashSet<String>,
    told: HashSet<String>,
    key: String,
    home: BTreeSet<String>,
    /// Where the last press was, and where the finger that scrolls is on its way to.
    at: Vec2,
    pull: Vec2,
    /// What the last tab or list that was opened brought.
    fresh: HashSet<String>,
    /// When the step began that waits.
    since: f64,
}

thread_local! {
    static DRAWING: RefCell<Drawing> = RefCell::default();
    static WALK: RefCell<Option<Walk>> = const { RefCell::new(None) };
}

pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| crate::drive::on() || std::env::var_os("RRBTD6_AUTOTEST").is_some() && std::env::var_os("RRBTD6_WALK").is_some())
}

fn hash(v: impl Hash) -> u64 { let mut h = DefaultHasher::new(); v.hash(&mut h); h.finish() }
fn area(r: Rect) -> f32 { r.w.max(0.0) * r.h.max(0.0) }
fn window() -> Rect { Rect::new(0.0, 0.0, screen_width(), screen_height()) }

/// A node's children are drawn while this lives.
pub struct Inside;
impl Drop for Inside {
    fn drop(&mut self) { DRAWING.with_borrow_mut(|d| { d.path.pop(); }); }
}

/// A node about to be drawn: `at` where it lies, `clip` what its lists show, `press` whether it takes clicks.
pub fn node(name: &str, at: Rect, clip: Option<Rect>, alpha: f32, press: bool, blocked: bool) -> Option<Inside> {
    if !on() { return None; }
    DRAWING.with_borrow_mut(|d| {
        let mut full = d.path.last().cloned().unwrap_or_default();
        if !full.is_empty() { full.push('/'); }
        full.push_str(&name.replace(' ', "_"));
        let n = d.seen.entry(full.clone()).or_insert(0);
        *n += 1;
        if *n > 1 { full.push_str(&format!("[{n}]")); }
        // (The game's own places for a controller's buttons aren't shown.)
        let pad = full.split('/').any(|n| matches!(n, "JewelBar" | "PrevTabBtn" | "NextTabBtn" | "PrevSubTabBtn" | "NextSubTabBtn"));
        if press && !pad && alpha > 0.05 && at.w > 1.0 && at.h > 1.0 {
            let shown = at.intersect(clip.unwrap_or(window())).and_then(|r| r.intersect(window())).unwrap_or_default();
            d.now.controls.push(Control { id: full.clone(), at, shown, clip, blocked });
        }
        d.path.push(full);
    });
    Some(Inside)
}

/// The node being drawn shows Unity's Disabled colour (Selectable.interactable off).
pub fn dimmed() {
    if let Some(id) = DRAWING.with_borrow(|d| d.path.last().cloned()) { crate::drive::dimmed(id); }
}

/// A popup is drawn next, and nothing drawn before it takes a press.
pub fn curtain() {
    if !on() { return; }
    DRAWING.with_borrow_mut(|d| {
        for c in &mut d.now.controls { c.blocked = true; }
        d.now.over = d.path.last().cloned().unwrap_or_default();
    });
}

/// Something the node now drawn shows: a picture, a text, a colour.
pub fn shows(what: impl Hash, at: Rect, color: Color) {
    if !on() { return; }
    DRAWING.with_borrow_mut(|d| {
        let Some(path) = d.path.last() else { return };
        let place = [at.x, at.y, at.w, at.h].map(|v| (v / 2.0).round() as i32);
        let c = [color.r, color.g, color.b, color.a].map(|v| (v * 20.0).round() as i32);
        let key = hash(path);
        let e = d.now.items.entry(key).or_insert(0);
        *e = hash((*e, hash(what), place, c));
    });
}

/// A text as it was laid out, and the box it has.
pub fn text(words: &str, drawn: Rect, room: Rect) {
    if !on() { return; }
    DRAWING.with_borrow_mut(|d| {
        let Some(path) = d.path.last().cloned() else { return };
        d.texts.push((path, words.to_owned(), drawn, room));
    });
}

/// A page's dark backdrop that takes clicks (it closes the page) covers everything drawn before it.
fn behind(controls: &mut [Control], window: Rect) {
    let whole = |c: &Control| !c.blocked && c.at.intersect(window).map_or(0.0, area) > 0.85 * area(window);
    if let Some(i) = controls.iter().rposition(whole) {
        for c in &mut controls[..i] { c.blocked = true; }
    }
}

/// An option of an open dropdown ("Option" and its number).
fn option(id: &str) -> bool {
    id.rsplit('/').next().and_then(|n| n.strip_prefix("Option")).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// A button that only leads back to where the screen was opened from.
fn leads_back(id: &str) -> bool {
    let name = id.rsplit('/').find(|n| !matches!(*n, "Button" | "Btn")).unwrap_or(id);
    ["Back", "Close", "Bg", "Cancel", "Exit", "Lightbox", "Done"].iter().any(|n| name.contains(n))
}

/// An id without the numbers of its place in lists.
fn alike(id: &str) -> String {
    let mut out = String::new();
    let mut skip = false;
    for c in id.chars() {
        match c { '[' => skip = true, ']' => skip = false, _ if !skip => out.push(c), _ => {} }
    }
    out
}
/// The kind of list entry a control is, for how many of them are pressed: the store's 449 items are one.
fn entry(id: &str) -> String {
    alike(id).split('/').map(|n| if n.strip_prefix("Trophy").is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())) { "Trophy" } else { n }).collect::<Vec<_>>().join("/")
}
fn kinds(f: &Frame) -> BTreeSet<String> { f.controls.iter().filter(|c| !c.blocked && area(c.shown) > 0.0).map(|c| alike(&c.id)).collect() }
/// Which screen this is: the trees its controls hang in, three names deep.
fn key(f: &Frame) -> String {
    let roots: BTreeSet<String> = kinds(f).iter().map(|k| k.split('/').take(3).collect::<Vec<_>>().join("/")).collect();
    format!("{:08x}", if f.over.is_empty() { hash(&roots) } else { hash((&roots, &f.over)) } as u32)
}
/// Whether the page is the same one with another tab, list or filter open: what was pressed is still there to press (a
/// popup lies over it).
fn turned_over(pressed: &str, now: &Frame) -> bool { now.controls.iter().any(|c| c.id == pressed && !c.blocked && area(c.shown) > 0.0) }
fn same_screen(a: &BTreeSet<String>, b: &BTreeSet<String>) -> bool {
    let both = a.intersection(b).count();
    both as f32 >= 0.6 * a.len().max(b.len()) as f32
}
fn changed(a: &Frame, b: &Frame, restless: &HashSet<u64>) -> usize {
    a.items.iter().filter(|(k, v)| !restless.contains(k) && b.items.get(k) != Some(v)).count()
        + b.items.keys().filter(|k| !restless.contains(k) && !a.items.contains_key(k)).count()
}

/// Where to press a control so that no control drawn over it gets the click.
fn free_point(f: &Frame, i: usize) -> Option<Vec2> {
    let c = &f.controls[i];
    let over: Vec<Rect> = f.controls[i + 1..].iter().filter(|o| !o.blocked && area(o.shown) > 0.0).map(|o| o.shown).collect();
    [0.5, 0.35, 0.65, 0.2, 0.8, 0.08, 0.92].iter().flat_map(|y| [0.5, 0.35, 0.65, 0.2, 0.8, 0.08, 0.92].map(|x| (x, *y)))
        .map(|(x, y)| vec2(c.shown.x + c.shown.w * x, c.shown.y + c.shown.h * y))
        .find(|p| !over.iter().any(|r| r.contains(*p)))
}

fn wheel(turns: f32) { push(Input::Wheel(if cfg!(windows) { turns * 120.0 } else { turns })); }
/// RRBTD6_WALK_FINGER: pressed and scrolled with a finger instead of the mouse.
fn finger() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var_os("RRBTD6_WALK_FINGER").is_some()) }
fn touch(phase: miniquad::TouchPhase, p: Vec2) { push(Input::Touch { phase, x: p.x, y: p.y }); }
fn press_at(p: Vec2) { if finger() { touch(miniquad::TouchPhase::Started, p) } else { push(Input::Move(p.x, p.y)); button(true) } }
fn let_go(p: Vec2) { if finger() { touch(miniquad::TouchPhase::Ended, p) } else { button(false) } }
fn button(down: bool) { push(Input::Button { right: false, down }); }
fn away() { if !finger() { push(Input::Move(1.0, 1.0)); } }

fn list(name: &str) -> Vec<String> {
    std::env::var(name).unwrap_or_default().split(";;").filter(|s| !s.is_empty()).map(str::to_owned).collect()
}
fn picture(name: &str) {
    if let Ok(dir) = std::env::var("RRBTD6_WALK_SHOTS") {
        let safe: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        get_screen_data().export_png(&format!("{dir}/{}.png", &safe[safe.len().saturating_sub(90)..]));
    }
}

impl Walk {
    fn new() -> Self {
        let done = std::env::var("RRBTD6_WALK_SKIP").ok().and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| s.lines().map(str::to_owned).collect()).unwrap_or_default();
        Walk { step: Step::Start, last: Frame::default(), base: Frame::default(), restless: HashSet::new(), done,
            told: HashSet::new(), key: String::new(), home: BTreeSet::new(), at: Vec2::ZERO, pull: Vec2::ZERO, fresh: HashSet::new(), since: 0.0 }
    }

    fn fault(&mut self, kind: &str, id: &str, more: &str) {
        if self.told.insert(format!("{kind} {id}")) { eprintln!("walk: fault {kind} {id} {more}"); }
    }

    /// The screen's plain faults, once for each control.
    fn look(&mut self, texts: &[(String, String, Rect, Rect)]) {
        let f = self.last.clone();
        let open: Vec<&Control> = f.controls.iter().filter(|c| !c.blocked).collect();
        for c in &open {
            // (A backdrop is meant to be larger than the window.)
            if area(c.at) > 0.85 * area(window()) { continue; }
            if c.clip.is_none() && area(c.shown) < 0.9 * area(c.at) && self.told.insert(format!("lies {}", c.id)) {
                self.fault("offscreen", &c.id, &format!("{:.0},{:.0} {:.0}x{:.0}", c.at.x, c.at.y, c.at.w, c.at.h));
            }
        }
        // (An open dropdown's list lies over what is under it.)
        let list = open.iter().any(|c| option(&c.id));
        for (i, a) in open.iter().enumerate().filter(|_| !list) {
            for b in &open[i + 1..] {
                if area(a.at).max(area(b.at)) > 0.85 * area(window()) { continue; }
                // (A small button on a card is meant to lie there.)
                if b.id.starts_with(&a.id) || a.id.starts_with(&b.id) { continue; }
                let both = a.shown.intersect(b.shown).map_or(0.0, area);
                let (x, y) = (area(a.shown), area(b.shown));
                if both > 0.25 * x.min(y) && x.max(y) < 4.0 * x.min(y) && x.min(y) > 0.0 {
                    self.fault("overlap", &a.id, &format!("with {}", b.id));
                }
            }
        }
        for (path, words, drawn, room) in texts {
            if self.told.insert(format!("words {path} {words}")) { eprintln!("walk: text {path} {words:?}"); }
            // (Wider than its own box and out of the control it is on, or off the window.)
            let on = f.controls.iter().filter(|c| path.starts_with(&c.id)).max_by_key(|c| c.id.len()).map(|c| c.at);
            let out = |r: Rect| (r.x - drawn.x).max(drawn.right() - r.right());
            if drawn.w > 4.0 && (drawn.w > 1.03 * room.w && on.is_some_and(|r| out(r) > 0.06 * r.w.max(1.0)) || out(window()) > 4.0 && room.overlaps(&window())) {
                self.fault("text", path, &format!("{words:?} {:.0} wide, room {:.0}", drawn.w, room.w));
            }
        }
    }

    /// The next control to press, by its place in the last frame.
    fn next(&self) -> Option<usize> {
        // (An open dropdown takes every click until one of its options is chosen.)
        let options: Vec<usize> = (0..self.last.controls.len()).filter(|&i| !self.last.controls[i].blocked && option(&self.last.controls[i].id)).collect();
        if let Some(i) = options.iter().find(|i| !self.done.contains(&self.last.controls[**i].id)).or(options.last()) { return Some(*i); }
        let same: usize = std::env::var("RRBTD6_WALK_SAME").ok().and_then(|v| v.parse().ok()).unwrap_or(6);
        let mut of: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, c) in self.last.controls.iter().enumerate() { if !c.blocked { of.entry(entry(&c.id)).or_default().push(i); } }
        // (What leads away last.)
        let left = |last: bool| self.last.controls.iter().enumerate()
            .filter(move |(_, c)| !c.blocked && !self.done.contains(&c.id) && leads_back(&c.id) == last).map(|(i, _)| i);
        // (First what a tab just opened has.)
        let fresh = left(false).filter(|i| self.fresh.contains(&self.last.controls[*i].id));
        fresh.chain(left(false)).chain(left(true)).find(|i| {
            let all = &of[&entry(&self.last.controls[*i].id)];
            let n = all.iter().position(|j| j == i).unwrap_or(0);
            n + 1 < same || n + 1 == all.len()
        })
    }

    fn press(&mut self, i: usize) {
        let c = self.last.controls[i].clone();
        self.done.insert(c.id.clone());
        let Some(p) = free_point(&self.last, i) else {
            // (A button inside it is as large: that one is pressed.)
            let inner = format!("{}/", c.id);
            let covers = |o: &Control| o.id.starts_with(&inner) && o.at.intersect(c.shown).map_or(0.0, area) > 0.7 * area(c.shown);
            if !self.last.controls.iter().any(covers) { self.fault("covered", &c.id, ""); }
            self.step = Step::Idle(0);
            return;
        };
        eprintln!("walk: press {}", c.id);
        self.base = self.last.clone();
        self.at = p;
        press_at(p);
        self.step = Step::Pressed { id: c.id, wait: 0 };
    }

    /// Whether a step in its `wait`-th frame has waited long enough.
    fn settled(&mut self, wait: u32) -> bool {
        if wait == 0 { self.since = get_time(); }
        wait >= SETTLE && get_time() - self.since >= SETTLE_TIME
    }

    fn frame(&mut self, now: Frame, texts: &[(String, String, Rect, Rect)]) {
        let before = std::mem::replace(&mut self.last, now);
        let find = |f: &Frame, id: &str| f.controls.iter().position(|c| c.id == id && !c.blocked);
        match self.step.clone() {
            Step::Start => { away(); self.step = Step::Path(0, 0); }
            Step::Path(n, wait) => {
                let path = list("RRBTD6_WALK_PATH");
                self.step = Step::Path(n, wait + 1);
                if wait == 2 && n > 0 { let_go(self.at); }
                if wait == 4 { away(); }
                if !self.settled(wait) || n == 0 && wait < 90 { return; }
                let Some(id) = path.get(n) else {
                    self.home = kinds(&self.last);
                    self.key = key(&self.last);
                    eprintln!("walk: screen {} {}", self.key, self.last.controls.iter().filter(|c| !c.blocked).count());
                    picture(&format!("screen_{}", self.key));
                    self.step = Step::Idle(0);
                    return;
                };
                let Some(p) = find(&self.last, id).and_then(|i| free_point(&self.last, i)) else {
                    eprintln!("walk: lost {id}");
                    self.step = Step::End;
                    return;
                };
                self.at = p;
                press_at(p);
                self.step = Step::Path(n + 1, 0);
            }
            Step::Idle(n) => {
                for (k, v) in &self.last.items { if before.items.get(k) != Some(v) { self.restless.insert(*k); } }
                for k in before.items.keys() { if !self.last.items.contains_key(k) { self.restless.insert(*k); } }
                self.step = Step::Idle(n + 1);
                if n < IDLE { return; }
                self.look(texts);
                for r in crate::controller::out_of_reach() {
                    let id = self.last.controls.iter().filter(|c| !c.blocked && (c.at.center() - r.center()).length() < 4.0).map(|c| c.id.clone()).next_back();
                    // (No control there any more: a button that still slid in.)
                    if let Some(id) = id { self.fault("nopad", &id, &format!("{:.0} {:.0} {:.0} {:.0}", r.x, r.y, r.w, r.h)); }
                }
                for c in &self.last.controls {
                    if !c.blocked && self.told.insert(format!("control {}", c.id)) {
                        eprintln!("walk: control {} {:.0} {:.0} {:.0} {:.0}", c.id, c.at.x, c.at.y, c.at.w, c.at.h);
                    }
                }
                let Some(i) = self.next() else { self.step = Step::End; return };
                let c = &self.last.controls[i];
                if c.clip.is_some() && area(c.shown) < 0.95 * area(c.at) {
                    self.step = Step::Scroll { id: c.id.clone(), turns: 0, wait: 0, way: 0.0, before: 0.0, turned: false };
                } else { self.press(i); }
            }
            Step::Scroll { id, turns, wait, way, before, turned } => {
                let Some(i) = find(&self.last, &id) else { self.done.insert(id); self.step = Step::Idle(0); return };
                let c = self.last.controls[i].clone();
                let clip = c.clip.and_then(|r| r.intersect(window())).unwrap_or(window());
                let far = (clip.center() - c.at.center()).abs();
                // (Along the list only: how far its middle is from the list's.)
                let far = if c.at.w > clip.w || (c.at.x >= clip.x - 2.0 && c.at.right() <= clip.right() + 2.0) { far.y } else { far.x };
                if area(c.shown) >= 0.97 * area(c.at) {
                    away();
                    if wait > IDLE { self.press(i); } else { self.step = Step::Scroll { id, turns, wait: wait + 1, way, before, turned }; }
                    return;
                }
                if finger() && turns > 0 && wait % WHEEL_GAP != 0 {
                    use miniquad::TouchPhase as T;
                    self.at += self.pull / 2.0;
                    match wait % WHEEL_GAP { 1 => touch(T::Moved, self.at), 2 => { touch(T::Moved, self.at); self.pull = Vec2::ZERO }, _ => touch(T::Ended, self.at) }
                }
                if wait % WHEEL_GAP != 0 || wait == 0 && turns > 0 { self.step = Step::Scroll { id, turns, wait: wait + 1, way, before, turned }; return; }
                let mut s = (way, turned);
                if turns == 0 { s.0 = -1.0; }
                else if turns % 8 == 0 && far >= before - 0.5 {
                    // No nearer: the other way, and then it can't be reached.
                    if s.1 {
                        let seen = area(c.shown) / area(c.at).max(1.0);
                        self.done.insert(id.clone());
                        if seen < 0.5 {
                            self.fault("unreachable", &id, &format!("{:.0} % of it shows", seen * 100.0));
                            self.step = Step::Idle(0);
                        } else { self.fault("cut", &id, &format!("{:.0} % of it shows", seen * 100.0)); self.press(i); }
                        return;
                    }
                    s = (-s.0, true);
                }
                let before = if turns % 8 == 0 { far } else { before };
                // (Where no list inside this one takes the wheel, as the tower strip on the rules does; elsewhere each
                // time, for an inner list with nothing in it isn't known.)
                let inner: Vec<Rect> = self.last.controls.iter().filter_map(|o| o.clip).filter(|o| area(*o) < 0.9 * area(clip)).collect();
                let spots: Vec<Vec2> = [0.5, 0.2, 0.8, 0.35, 0.65, 0.05, 0.95].iter().map(|f| vec2(clip.center().x, clip.y + clip.h * f))
                    .chain([0.03, 0.97].iter().map(|f| vec2(clip.x + clip.w * f, clip.center().y)))
                    .filter(|p| !inner.iter().any(|o| o.contains(*p))).collect();
                let spot = if spots.is_empty() { clip.center() } else { spots[turns as usize % spots.len()] };
                if finger() {
                    let across = c.at.y >= clip.y - 2.0 && c.at.bottom() <= clip.bottom() + 2.0;
                    self.pull = if across { vec2(s.0 * clip.w * 0.3, 0.0) } else { vec2(0.0, s.0 * clip.h * 0.3) };
                    self.at = spot;
                    touch(miniquad::TouchPhase::Started, spot);
                } else {
                    push(Input::Move(spot.x, spot.y));
                    wheel(s.0);
                }
                self.step = Step::Scroll { id, turns: turns + 1, wait: wait + 1, way: s.0, before, turned: s.1 };
            }
            Step::Pressed { id, wait } => {
                if wait == 2 { let_go(self.at); }
                if wait == 4 { away(); }
                self.step = Step::Pressed { id: id.clone(), wait: wait + 1 };
                if !self.settled(wait) { return; }
                let n = changed(&self.base, &self.last, &self.restless);
                let more = key(&self.last) == key(&self.base) && !leads_back(&id) && turned_over(&id, &self.last);
                if more {
                    self.home = kinds(&self.last);
                    let had: HashSet<&String> = self.base.controls.iter().map(|c| &c.id).collect();
                    let new: HashSet<String> = self.last.controls.iter().map(|c| &c.id).filter(|i| !had.contains(i)).cloned().collect();
                    if !new.is_empty() { self.fresh = new; }
                }
                if more || same_screen(&kinds(&self.last), &kinds(&self.base)) {
                    eprintln!("walk: done {id} {}", if n > 0 { "changed" } else { "nothing" });
                    self.step = Step::Idle(0);
                } else {
                    eprintln!("walk: done {id} opens {}", key(&self.last));
                    picture(&format!("opens_{}", key(&self.last)));
                    // (Its own way back: the page is opened again for the rest.)
                    self.step = if leads_back(&id) { Step::End } else { Step::Back { id, tries: 0, wait: 0 } };
                }
            }
            Step::Back { id, tries, wait } => {
                if wait == 0 { push(Input::Key { key: KeyCode::Escape, down: true }); }
                if wait == 2 { push(Input::Key { key: KeyCode::Escape, down: false }); }
                self.step = Step::Back { id: id.clone(), tries, wait: wait + 1 };
                if !self.settled(wait) { return; }
                eprintln!("walk: back {} {}", key(&self.last), tries + 1);
                if same_screen(&kinds(&self.last), &self.home) { self.step = Step::Idle(0); }
                else if tries < 3 { self.step = Step::Back { id, tries: tries + 1, wait: 0 }; }
                else {
                    self.fault("noback", &id, &format!("on {}", key(&self.last)));
                    picture(&format!("noback_{id}"));
                    self.step = Step::End;
                }
            }
            Step::End => {
                eprintln!("walk: end {}", if self.next().is_some() { "more" } else { "all" });
                std::process::exit(0);
            }
        }
    }
}

/// Once a frame, after it is drawn.
pub fn frame() {
    if !on() { return; }
    let (now, texts) = DRAWING.with_borrow_mut(|d| {
        d.seen.clear();
        d.path.clear();
        (std::mem::take(&mut d.now), std::mem::take(&mut d.texts))
    });
    let mut now = now;
    behind(&mut now.controls, window());
    if crate::drive::on() {
        return crate::drive::frame(now.controls.into_iter().map(|c| (c.id, c.shown, c.blocked)).collect(), texts.into_iter().map(|t| (t.0, t.1, t.2)).collect());
    }
    WALK.with_borrow_mut(|w| w.get_or_insert_with(Walk::new).frame(now, &texts));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn control(id: &str, r: [f32; 4]) -> Control {
        let at = Rect::new(r[0], r[1], r[2], r[3]);
        Control { id: id.into(), at, shown: at, clip: None, blocked: false }
    }

    #[test]
    fn a_page_turned_over_still_shows_what_was_pressed_and_a_popup_covers_it() {
        let mut f = Frame { controls: vec![control("Tabs/B", [0.0, 0.0, 10.0, 10.0])], ..Default::default() };
        assert!(turned_over("Tabs/B", &f));
        f.controls[0].blocked = true;
        assert!(!turned_over("Tabs/B", &f) && !turned_over("Tabs/A", &f));
    }
    #[test]
    fn a_popup_over_a_page_is_a_page_of_its_own() {
        let mut f = Frame { controls: vec![control("Page/Tabs/B", [0.0, 0.0, 10.0, 10.0])], ..Default::default() };
        let page = key(&f);
        f.over = "Page/Popup".into();
        assert_ne!(key(&f), page);
    }
    #[test]
    fn the_stores_items_are_alike() {
        assert_eq!(entry("Content/Trophy12/Purchased"), entry("Content/Trophy7/Purchased"));
        assert_ne!(entry("Heroes/Hero1"), entry("Heroes/Hero2"));
    }

    #[test]
    fn a_card_is_pressed_beside_the_buttons_on_it() {
        let f = Frame { controls: vec![control("Card", [0.0, 0.0, 100.0, 100.0]), control("Card/Plus", [40.0, 40.0, 20.0, 20.0])], ..Default::default() };
        let p = free_point(&f, 0).unwrap();
        assert!(!f.controls[1].at.contains(p) && f.controls[0].at.contains(p));
        let f = Frame { controls: vec![control("Under", [10.0, 10.0, 20.0, 20.0]), control("Over", [0.0, 0.0, 100.0, 100.0])], ..Default::default() };
        assert!(free_point(&f, 0).is_none(), "covered");
    }

    #[test]
    fn a_page_over_another_hides_what_is_under_it() {
        let mut v = vec![control("Under", [10.0, 10.0, 20.0, 20.0]), control("Page/Bg", [0.0, -20.0, 100.0, 140.0]), control("Page/Ok", [10.0, 10.0, 20.0, 20.0])];
        behind(&mut v, Rect::new(0.0, 0.0, 100.0, 100.0));
        assert_eq!(v.iter().map(|c| c.blocked).collect::<Vec<_>>(), [true, false, false]);
        assert!(leads_back("Page/Bg") && leads_back("A/BackBtn/Button") && !leads_back("A/Tower"));
    }

    #[test]
    fn list_places_dont_make_another_screen() {
        assert_eq!(alike("A/Tower[12]/Btn[2]"), "A/Tower/Btn");
        let set = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
        assert!(same_screen(&set(&["a", "b", "c"]), &set(&["a", "b", "c", "d"])));
        assert!(!same_screen(&set(&["a", "b", "c"]), &set(&["x"])));
    }
}
