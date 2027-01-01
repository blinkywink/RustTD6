//! Automatic runs only: RRBTD6_PLACE_PLAY=<scenario.json> (with RRBTD6_AUTOTEST) plays the
//! scenario's `mouse_steps` (SimRecorder's PointerPlay) into the window's own input, one step per
//! frame and one sim step per frame, and writes the recorder's "PTR ..." lines from our state to
//! RRBTD6_PLACE_LOG (else stderr). tools/rec/placing_compare.py compares them with the recording.
//!
//! Where this stands in for the game: a map point is also handed to the match exactly (the
//! screen round trip would move it a little); "shop" holds the real tile until the next release
//! ("down" meanwhile is no new press); "drag" pulls the held tile toward the map (pressing it
//! first if not held); "cancel" clicks the real Cancel button. Coordinates logged are the game's
//! (y negated).
use macroquad::autotest::{push, Input};
use macroquad::prelude::*;
use std::io::Write;

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct Step {
    frame: u64,
    op: String,
    tower: String,
    key: String,
    x: Option<f32>,
    y: Option<f32>,
    sx: Option<f32>,
    sy: Option<f32>,
}

/// What the frame's input left, for the line.
pub(crate) struct State {
    pub cursor: [f32; 2],
    pub entity: [f32; 2],
    pub last: Option<[f32; 2]>,
    pub in_world: bool,
    pub placing: bool,
    pub tower: Option<String>,
    pub ignore_up: bool,
    pub mode: u8,
    pub selected: bool,
    pub valid: Option<bool>,
    pub towers: usize,
    pub cash: f64,
}

pub(crate) struct PointerPlay {
    steps: Vec<Step>,
    next: usize,
    tail: u32,
    out: Box<dyn Write>,
    /// The op and sim frame of the input the running frame got.
    op: String,
    frame: u64,
    /// The left button is down.
    held: bool,
    /// The map point under the pointer (ours), while it is at one.
    ground: Option<[f32; 2]>,
    /// The ground the running frame saw.
    cursor: [f32; 2],
    in_world: bool,
}

/// RRBTD6_PLACE_PLAY is set on an automatic run.
pub(crate) fn wanted() -> bool {
    std::env::var_os("RRBTD6_AUTOTEST").is_some() && std::env::var_os("RRBTD6_PLACE_PLAY").is_some()
}

fn key_code(k: &str) -> Option<KeyCode> {
    use KeyCode::*;
    const LETTERS: [KeyCode; 26] = [A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z];
    match k.as_bytes() {
        [c @ b'a'..=b'z'] => Some(LETTERS[usize::from(c - b'a')]),
        _ => None,
    }
}

impl PointerPlay {
    pub fn from_env() -> Option<Self> {
        let path = std::env::var_os("RRBTD6_PLACE_PLAY").filter(|_| wanted())?;
        let text = std::fs::read_to_string(&path).expect("RRBTD6_PLACE_PLAY: can't read the scenario");
        let json: serde_json::Value = serde_json::from_str(&text).expect("RRBTD6_PLACE_PLAY: not JSON");
        let steps = serde_json::from_value(json["mouse_steps"].clone()).expect("RRBTD6_PLACE_PLAY: mouse_steps");
        let out: Box<dyn Write> = match std::env::var_os("RRBTD6_PLACE_LOG") {
            Some(p) => Box::new(std::fs::File::create(p).expect("RRBTD6_PLACE_LOG")),
            None => Box::new(std::io::stderr()),
        };
        Some(Self { steps, next: 0, tail: 30, out, op: "-".into(), frame: 0, held: false, ground: None, cursor: [0.0; 2], in_world: false })
    }

    /// The map point under the pointer, in place of the one worked back from the screen.
    pub fn ground(&self) -> Option<[f32; 2]> {
        self.ground
    }

    pub fn saw(&mut self, cursor: [f32; 2], in_world: bool) {
        (self.cursor, self.in_world) = (cursor, in_world);
    }

    /// The tower whose shop tile the next step presses (scrolled into view ahead of it).
    pub fn wants_tile(&self) -> Option<&str> {
        self.steps.get(self.next).filter(|s| s.op == "shop" || s.op == "drag").map(|s| s.tower.as_str())
    }

    /// The end of a frame: its line. True when the run is over.
    pub fn log(&mut self, s: State) -> bool {
        if self.next == 0 {
            return false;
        }
        if self.next >= self.steps.len() && self.op == "-" {
            if self.tail == 0 {
                let _ = self.out.flush();
                return true;
            }
            self.tail -= 1;
        }
        let m = vec2(mouse_position().0 / screen_width(), 1.0 - mouse_position().1 / screen_height());
        let b = |v: bool| if v { "True" } else { "False" };
        let last = s.last.map_or("-".into(), |v| format!("{} {}", v[0], -v[1]));
        let _ = writeln!(self.out, "PTR {} {} {} | screen {} {} | cursor {} {} | entity {} {} | last {last} | inworld {} placing {} tower {} ignoreup {} nudge {} selected {} | valid {} | towers {} cash {}",
            self.frame, self.next, self.op, m.x, m.y, s.cursor[0], -s.cursor[1], s.entity[0], -s.entity[1], b(s.in_world), b(s.placing),
            s.tower.as_deref().unwrap_or("-"), b(s.ignore_up), s.mode, b(s.selected), s.valid.map_or("-", b), s.towers, s.cash);
        false
    }

    /// The cursor's ground and IsCursorInWorld as `saw` got them.
    pub fn seen(&self) -> ([f32; 2], bool) {
        (self.cursor, self.in_world)
    }

    /// Queues the next frame's input. `screen`: where a point of ours is on the window; `tile`:
    /// the middle of a tower's shop button; `cancel`: the Cancel button's.
    pub fn push_next(&mut self, sim: u64, screen: impl Fn([f32; 2]) -> Vec2, tile: impl Fn(&str) -> Option<Vec2>, cancel: Option<Vec2>) {
        (self.op, self.frame) = ("-".into(), sim);
        let Some(s) = self.steps.get(self.next).filter(|s| s.frame <= sim) else { return };
        self.next += 1;
        self.op = s.op.clone();
        let ground = s.x.map(|x| [x, -s.y.unwrap_or(0.0)]);
        let at = s.sx.map(|x| vec2(x * screen_width(), (1.0 - s.sy.unwrap_or(0.0)) * screen_height()))
            .or_else(|| ground.map(&screen));
        // (macroquad's queue turns points into pixels itself.)
        let go = |p: Vec2| push(Input::Move(p.x, p.y));
        let left = |down: bool| push(Input::Button { right: false, down });
        let mut point = || {
            if let Some(p) = at {
                go(p);
                self.ground = ground;
            }
        };
        match s.op.as_str() {
            "move" => point(),
            "down" if self.held => self.op.push_str(":held"),
            "down" => { point(); left(true); self.held = true; }
            "up" => { point(); left(false); self.held = false; }
            "rdown" | "rup" => { point(); push(Input::Button { right: true, down: s.op == "rdown" }); }
            "keydown" | "keyup" => {
                point();
                match key_code(&s.key) {
                    Some(key) => push(Input::Key { key, down: s.op == "keydown" }),
                    None => self.op.push_str(":no_key"),
                }
            }
            "shop" | "drag" => match tile(&s.tower) {
                Some(p) => {
                    self.ground = None;
                    if !self.held {
                        go(p);
                        left(true);
                        self.held = true;
                    } else if s.op == "drag" {
                        // (Toward the map, across the list: it doesn't scroll.)
                        go(p - if crate::hud::Hud::layout().bottom { vec2(0.0, 40.0) } else { vec2(40.0, 0.0) });
                    } else {
                        self.op.push_str(":held");
                    }
                }
                None => self.op.push_str(":no_button"),
            },
            "cancel" => match cancel {
                // (A click within one frame; the button stays as it was.)
                Some(p) => { self.ground = None; go(p); left(true); left(false); self.held = false; }
                None => self.op.push_str(":no_button"),
            },
            _ => self.op.push_str(":unknown"),
        }
    }
}
