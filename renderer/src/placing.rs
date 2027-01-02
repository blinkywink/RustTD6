//! A tower in hand: InputManager.Update @0x180dbf520 with CursorDown @0x180db6fe0, CursorUp
//! @0x180db73c0 and CheckPrimes @0x180db4ba0 (58.2), and the shop list's press. Kept apart from
//! the window so the tests can play them a frame at a time. docs/dev/research/placement.md.
//!
//! A mouse frame is: `sample` (the cursor and the button's edges), `down`, `up` (which tries to
//! place where the tower was *last* frame), then `follow`. A controller has its own path in the
//! game, not compared yet: it keeps follow, down, up, and leaving the map doesn't cancel.
use macroquad::math::Vec2;
use crate::game::Game;

/// TowerPurchaseButton.GetLockedState @0x180e44820 is 5: what a shop press or a hotkey can take.
pub(crate) fn buyable(game: &Game, def: usize, pending_cash: f64) -> bool {
    let id = &game.tower_defs[def].0;
    game.shop.iter().any(|s| s.id == *id) && !game.locked.contains(id) && game.challenge_room(def) != Some(0) && game.cash - pending_cash >= game.shop_cost(def)
}

/// InGame.CheckShortcutKeys @0x180dcad80: a press takes the key's tower, the one in hand too (it is
/// primed anew); a key still held takes it once the hand is empty.
pub(crate) fn hotkey_takes(pressed: bool, held: bool, empty_hand: bool) -> bool {
    pressed || held && empty_hand
}

/// Whether a tower put down by the mouse or a finger is selected. Only the controller's placement calls SetSelected
/// (0x180dfc320 -> 0x180dbcc00), TryPlace @0x180dbe8f0 doesn't, and recording ctl_place_ways shows nothing selected
/// after a click or a drag. Nor does it start aiming: of PrimeCustomInput's (0x180dbbea0) callers only the panel's buttons and
/// abilities are left, so a new Mortar fires at the spot it chose itself.
/// RRBTD6_NO_PLACENOSELECT: every placed tower selected, as before.
pub(crate) fn selects_placed() -> bool {
    std::env::var_os("RRBTD6_NO_PLACENOSELECT").is_some()
}

#[cfg(test)]
#[test]
fn a_placed_tower_is_not_selected() {
    assert!(!selects_placed());
}

/// HandleHeroShorcutKey @0x180dd4270 with the hero out: the hero to select, the next one when a
/// hero is selected already.
pub(crate) fn hero_to_select(mine: &[usize], selected: Option<usize>) -> Option<usize> {
    let next = mine.iter().position(|&t| Some(t) == selected).map_or(0, |i| (i + 1) % mine.len());
    mine.get(next).copied().filter(|&t| Some(t) != selected)
}

/// CursorDown: a press nearer than this to the tower (squared, 0x1843efeb8) picks it up.
const PICK_UP: f32 = 100.0;

#[derive(Clone, Copy, Default)]
pub(crate) struct Input {
    /// GetMouseButtonDown || GetMouseButton: a click within one frame is down for that frame.
    pub held: bool,
    /// The cursor is inside the map rectangle (InGame.IsCursorInWorld; panels drawn on it count).
    pub in_world: bool,
    /// The ground under the cursor (None: a mod camera's sky).
    pub at: Option<[f32; 2]>,
    /// Over the Cancel or Confirm button.
    pub on_button: bool,
}

#[derive(Default)]
pub(crate) struct Hand {
    def: Option<usize>,
    /// entityPositionWorld.
    pub at: [f32; 2],
    /// cursorMode: 0 follows the cursor, 1 is nudged by a third of its movement, 2 rests.
    pub mode: u8,
    /// lastValidPosition (snapping).
    pub last_valid: Option<[f32; 2]>,
    cursor: [f32; 2],
    cursor_last: [f32; 2],
    /// inPlacementMode: the cursor has reached the map. Before that the tower is only primed.
    pub entered: bool,
    /// ignoreFirstUp: the release of the press that primed doesn't cancel off the map.
    pub ignore_up: bool,
    held: bool,
    pressed: bool,
    released: bool,
    in_world: bool,
    was_in_world: bool,
    input: Input,
}

/// What a release does.
#[derive(Debug, PartialEq)]
pub(crate) enum Up { Nothing, Try, Cancel }

impl Hand {
    /// PrimeTower @0x180dbc280: whatever was in hand is dropped first, so the same tower again
    /// goes back to the cursor.
    pub fn prime(&mut self) {
        self.def = None;
        self.entered = false;
        self.ignore_up = true;
    }

    /// ShopMenu.MenuScrolled @0x180e37ed0: this press's release does cancel off the map.
    pub fn scrolled(&mut self) {
        self.ignore_up = false;
    }

    pub fn sample(&mut self, def: Option<usize>, input: Input) {
        if def != self.def || def.is_none() {
            (self.def, self.entered, self.mode, self.last_valid) = (def, false, 0, None);
        }
        (self.pressed, self.released) = (input.held && !self.held, !input.held && self.held);
        self.held = input.held;
        (self.was_in_world, self.in_world) = (self.in_world, input.in_world);
        self.cursor_last = self.cursor;
        if let Some(at) = input.at {
            self.cursor = at;
        }
        self.input = input;
    }

    /// The left button this frame: (pressed, released, down). Selecting on the map (selecting.rs) goes by it too.
    pub fn button(&self) -> (bool, bool, bool) {
        (self.pressed, self.released, self.held)
    }

    pub fn down(&mut self, no_nudge: bool) {
        if !self.pressed {
            return;
        }
        // (A press off the map that arrived there this frame, a finger's: no leaving to cancel.)
        if !self.in_world {
            self.was_in_world = false;
        }
        self.cursor_last = self.cursor;
        if self.entered && !self.input.on_button {
            let d = [self.cursor[0] - self.at[0], self.cursor[1] - self.at[1]];
            self.mode = if no_nudge || d[0] * d[0] + d[1] * d[1] < PICK_UP { 0 } else { 1 };
        }
    }

    pub fn up(&mut self) -> Up {
        if !self.released {
            return Up::Nothing;
        }
        // (Over a mod camera's sky there's nowhere to put it.)
        let out = !self.in_world && !self.ignore_up || self.in_world && self.input.at.is_none();
        self.ignore_up = false;
        if out { Up::Cancel } else if self.entered && self.in_world { Up::Try } else { Up::Nothing }
    }

    /// After a release on the map (CursorUp): with snapping on the tower rests at the last free
    /// spot; what is still in hand stays where it is.
    pub fn rest(&mut self, snapping: bool) {
        if let (true, Some(v)) = (snapping, self.last_valid) {
            self.at = v;
        }
        self.mode = 2;
    }

    /// The rest of Update: leaving the map cancels (`cancel_on_leave`), a primed tower enters the
    /// hand on the map, the tower follows cursorMode. Returns (cancel, entered now).
    pub fn follow(&mut self, cancel_on_leave: bool) -> (bool, bool) {
        if cancel_on_leave && self.was_in_world && !self.in_world {
            self.entered = false;
            return (true, false);
        }
        let mut now = false;
        if !self.entered && self.def.is_some() && self.in_world && self.input.at.is_some() {
            (self.entered, self.mode, self.at, self.last_valid, now) = (true, 0, self.cursor, None, true);
        }
        if self.entered {
            match self.mode {
                0 if !self.input.on_button && self.input.at.is_some() => self.at = self.cursor,
                1 => {
                    // Constants.worldXMin/Max, worldZMin/Max.
                    let (x, z) = (crate::game::world::x(), crate::game::world::z());
                    self.at[0] = (self.at[0] + (self.cursor[0] - self.cursor_last[0]) * 0.33).clamp(-x, x);
                    self.at[1] = (self.at[1] + (self.cursor[1] - self.cursor_last[1]) * 0.33).clamp(-z, z);
                }
                _ => {}
            }
        }
        (false, now)
    }

    /// Snapping: a free spot becomes lastValidPosition; one more than `far` from it drops it.
    pub fn remember(&mut self, free: bool, far: f32) {
        if free {
            self.last_valid = Some(self.at);
        } else if let Some(v) = self.last_valid {
            if ((v[0] - self.at[0]).powi(2) + (v[1] - self.at[1]).powi(2)).sqrt() > far {
                self.last_valid = None;
            }
        }
    }
}

/// What a frame asks of the match.
pub(crate) enum Ask {
    /// Is the spot free? Cash is not looked at (CanPlaceTowerAt).
    Free([f32; 2]),
    /// TryPlace here, at a spot found free or not: true if the hand is empty afterwards.
    Place([f32; 2], bool),
    /// TowerSnappingData.snapSound.
    Snapped,
}

pub(crate) struct Frame {
    /// A controller drives.
    pub pad: bool,
    /// Lock & Drop (Game.DropAndLock).
    pub lock: bool,
    /// Tower Placement Snapping, and TowerSnappingData.towerSnappingDistance.
    pub snapping: bool,
    pub far: f32,
    /// Disable Nudge Mode (Game.DisableNudgeMode, the pause screen's switch).
    pub no_nudge: bool,
    /// Off while a replay shows its tower.
    pub cancel_on_leave: bool,
    /// The release is on something of ours that keeps it (a mod's panel).
    pub taken: bool,
    /// The Cancel or Confirm button was clicked (their onClick runs before CursorUp).
    pub button: Option<bool>,
}

#[derive(Default)]
pub(crate) struct Done {
    /// The hand is empty: placed, cancelled, or the cash was short.
    pub empty: bool,
    /// The tower entered the hand (the game drops the selection then).
    pub entered: bool,
}

/// InputManager.TryPlace @0x180dbe8f0: at an invalid spot with a lastValidPosition at least 1e-10
/// (squared) away, the tower moves there with a sound and nothing is placed.
fn try_place(hand: &mut Hand, snapping: bool, table: &mut impl FnMut(Ask) -> bool) -> bool {
    let spot = table(Ask::Free(hand.at));
    if let Some(v) = hand.last_valid.filter(|_| snapping && !spot) {
        if (v[0] - hand.at[0]).powi(2) + (v[1] - hand.at[1]).powi(2) >= 1e-10 {
            hand.at = v;
            table(Ask::Snapped);
            return false;
        }
    }
    table(Ask::Place(hand.at, spot))
}

/// The frame of a tower in hand (or primed), after `Hand::sample`.
pub(crate) fn frame(hand: &mut Hand, f: Frame, table: &mut impl FnMut(Ask) -> bool) -> Done {
    let mut done = Done::default();
    match f.button {
        Some(false) => done.empty = true,
        Some(true) => done.empty = try_place(hand, f.snapping, table),
        None => {}
    }
    if !done.empty {
        if f.pad {
            done.entered = hand.follow(false).1;
        }
        hand.down(f.no_nudge);
        match hand.up() {
            Up::Cancel => done.empty = true,
            // CursorUp with Disable Nudge Mode (58.2 @0x180db73c0): with snapping on it is placed at the last free spot at once,
            // and one still in hand goes on following the cursor.
            Up::Try if f.no_nudge && !f.lock => {
                if let Some(v) = hand.last_valid.filter(|_| f.snapping) { hand.at = v; }
                if !f.taken { done.empty = try_place(hand, f.snapping, table); }
            }
            Up::Try => {
                if !f.lock && !f.taken {
                    done.empty = try_place(hand, f.snapping, table);
                }
                if !done.empty {
                    hand.rest(f.snapping);
                }
            }
            Up::Nothing => {}
        }
    }
    if !done.empty && !f.pad {
        (done.empty, done.entered) = hand.follow(f.cancel_on_leave);
    }
    if !done.empty && f.snapping {
        let free = table(Ask::Free(hand.at));
        hand.remember(free, f.far);
    }
    done
}

/// EventSystem pixelDragThreshold (screen px).
const DRAG_THRESHOLD: f32 = 10.0;
/// ScrollRect decelerationRate (velocity kept per second).
const DECELERATION: f32 = 0.135;

/// A press on the shop list: becomes a scroll drag once it moves past the drag threshold,
/// otherwise a click when released (ScrollRectWithDragCancel).
struct Press {
    start: Vec2,
    from: f32,
    dragging: bool,
}

#[derive(Default)]
pub(crate) struct ShopList {
    /// Scroll offset (canvas units) and ScrollRect inertia (units/s).
    pub scroll: f32,
    vel: f32,
    press: Option<Press>,
}

#[derive(Clone, Copy)]
pub(crate) struct ShopInput {
    pub mouse: Vec2,
    pub pressed: bool,
    pub down: bool,
    /// Over the list, with nothing covering it.
    pub over: bool,
    /// ShopMenu4:3, along the bottom.
    pub horizontal: bool,
    /// The wheel's move in canvas units.
    pub wheel: f32,
    /// Canvas scale, the list's scroll range, and the frame's time.
    pub scale: f32,
    pub max: f32,
    pub dt: f32,
}

#[derive(Default)]
pub(crate) struct ShopStep {
    /// Pressed here this frame: the tower under it is primed (ItemPurchaseButton.OnPointerDown
    /// @0x180e31c60).
    pub press: Option<Vec2>,
    /// A click: released without having scrolled.
    pub tap: Option<Vec2>,
    /// The press is no click (a double click starts over).
    pub not_a_tap: bool,
    /// The list moved.
    pub scrolled: bool,
}

impl ShopList {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Moved by the controller.
    pub fn turn(&mut self, by: f32) {
        (self.scroll, self.vel) = (self.scroll + by, 0.0);
    }

    pub fn step(&mut self, i: ShopInput) -> ShopStep {
        let (mut out, was) = (ShopStep::default(), self.scroll);
        let (m, dt, max) = (i.mouse, i.dt, i.max);
        if i.over && i.wheel != 0.0 {
            out.not_a_tap = true;
            self.scroll += i.wheel;
            self.vel = 0.0;
        }
        if i.over && i.pressed {
            out.press = Some(m);
            self.press = Some(Press { start: m, from: self.scroll, dragging: false });
            self.vel = 0.0;
        }
        if let Some(p) = self.press.as_mut() {
            if i.down {
                // (along, across) the scroll axis.
                let (along, across) = if i.horizontal { (m.x - p.start.x, p.start.y - m.y) } else { (m.y - p.start.y, p.start.x - m.x) };
                // A pull toward the map: the list stops following.
                let pull = !p.dragging && across > DRAG_THRESHOLD && across > along.abs();
                p.dragging |= along.abs() > DRAG_THRESHOLD;
                out.not_a_tap |= p.dragging || pull;
                if p.dragging {
                    let to = (p.from - along / i.scale).clamp(0.0, max);
                    if dt > 0.0 {
                        let v = (to - self.scroll) / dt;
                        self.vel += (v - self.vel) * (dt * 10.0).min(1.0);
                    }
                    self.scroll = to;
                }
                if pull {
                    self.press = None;
                }
            } else {
                if !p.dragging {
                    out.tap = Some(p.start);
                }
                self.press = None;
            }
        } else if self.vel.abs() > 1.0 {
            self.scroll += self.vel * dt;
            self.vel *= DECELERATION.powf(dt);
        } else {
            self.vel = 0.0;
        }
        let clamped = self.scroll.clamp(0.0, max);
        if clamped != self.scroll {
            self.scroll = clamped;
            self.vel = 0.0;
        }
        out.scrolled = self.scroll != was;
        out
    }
}

#[cfg(test)]
#[path = "placing_tests.rs"]
mod tests;
