//! Selecting on the map with the mouse, a finger or the controller's cursor: InputManager's half of it (58.2 CursorDown @0x180db6fe0,
//! CursorUp @0x180db73c0, Update @0x180dbf520), apart from the window so the tests can play it a frame at a time. What lies under
//! the cursor is `Game::select_at`. docs/dev/research/placement.md, "Selecting".
//!
//! Mouse and finger: one path. BTD6 reads Unity's Input.GetMouseButton for both, and nothing here asks which it is.
use crate::game::Pick;

/// Update: the button held this long (0x1843efd10, seconds) on what is selected closes its panel until it is let go or leaves it.
const HOLD: f32 = 0.4;

#[derive(Clone, Copy, Default)]
pub(crate) struct Input {
    /// The button's edges this frame, and whether it is down at its end.
    pub pressed: bool,
    pub released: bool,
    pub held: bool,
    /// InGame.HitScene @0x180dd4be0: on the map, with no UI over it and no menu open.
    pub on_scene: bool,
    /// InAnyMode @0x180dbaf50, before this frame's click did anything: a tower in hand, an ability, a point or an item being aimed.
    pub in_mode: bool,
    pub dt: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Did {
    Nothing,
    /// InputManager.OnSceneHit: a click on the map that began on it (the Powers and bloon menus close). The selection is `now`, or
    /// stays as it is (None).
    SceneHit(Option<Option<Pick>>),
}

#[derive(Default)]
pub(crate) struct Selecting {
    /// wasDownOnScene, downSelection.
    down_on_scene: bool,
    down: Option<Pick>,
    /// downOnSelectionTimer, downOnSelectionTriggered.
    timer: f32,
    /// The selected tower's panel is hidden meanwhile.
    pub held_open: bool,
    /// hovered: what the pressed cursor is on. A tower there shows its outline and range.
    pub hovered: Option<Pick>,
}

impl Selecting {
    /// One frame. `at` asks what is under the cursor, `owner` turns a picked tower into the one selected for it (P-PICKPARENT).
    ///
    /// VERIFIED-DECOMP P-SELECTUP: a press only remembers what it was on. The release selects the tower under the cursor *then*,
    /// whatever the press was on and however far it moved, as long as it began on the map: no drag distance is looked at. A
    /// removable or a machine must have been pressed too; anything else ends the selection, and so does a click on what is
    /// selected. Recording ctl_place_quick, steps 7, 8 and 13, 14. RRBTD6_NO_SELECTUP: selects on the press.
    pub fn frame(&mut self, i: Input, selected: Option<Pick>, at: impl Fn() -> Option<Pick>, owner: impl Fn(usize) -> Option<usize>) -> Did {
        let old = std::env::var_os("RRBTD6_NO_SELECTUP").is_some();
        let mut did = Did::Nothing;
        if i.pressed {
            self.down_on_scene = i.on_scene && !i.in_mode;
            self.down = if self.down_on_scene { at() } else { None };
        }
        let mut now = selected;
        if (if old { i.pressed } else { i.released }) && self.down_on_scene && i.on_scene && !i.in_mode {
            let change = if self.held_open {
                None
            } else {
                choose(at(), self.down, selected, owner)
            };
            if let Some(to) = change { now = to; }
            did = Did::SceneHit(change);
        }
        if i.released { self.hovered = None; }
        // The rest of Update, with what is selected by now.
        let over = if i.held && i.on_scene && !i.in_mode { at() } else { None };
        if i.held && i.on_scene && !i.in_mode { self.hovered = over; }
        if !old && over.is_some() && over == now && matches!(over, Some(Pick::Tower(_))) {
            self.timer += i.dt;
            self.held_open |= self.timer > HOLD;
        } else {
            (self.timer, self.held_open) = (0.0, false);
        }
        did
    }
}

/// CursorUp and SetSelected @0x180dbcc00: the new selection, None: it stays.
fn choose(up: Option<Pick>, down: Option<Pick>, selected: Option<Pick>, owner: impl Fn(usize) -> Option<usize>) -> Option<Option<Pick>> {
    let to = match up {
        Some(Pick::Tower(t)) => Some(Pick::Tower(owner(t)?)),
        other => other.filter(|_| other == down),
    };
    Some(to.filter(|_| to != selected))
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Option<Pick> = Some(Pick::Tower(0));
    const B: Option<Pick> = Some(Pick::Tower(1));
    const ROCK: Option<Pick> = Some(Pick::Removeable(0));

    /// Plays frames of (button down, what is under the cursor, on the map, in a mode); the selection after each.
    fn play(mut selected: Option<Pick>, frames: &[(bool, Option<Pick>, bool, bool)]) -> Vec<Option<Pick>> {
        let (mut s, mut was) = (Selecting::default(), false);
        frames.iter().map(|&(down, under, on_scene, in_mode)| {
            let i = Input { pressed: down && !was, released: !down && was, held: down, on_scene, in_mode, dt: 1.0 / 60.0 };
            was = down;
            if let Did::SceneHit(Some(to)) = s.frame(i, selected, || under, Some) { selected = to; }
            selected
        }).collect()
    }

    fn click(selected: Option<Pick>, down: Option<Pick>, up: Option<Pick>) -> Option<Pick> {
        let seen = play(selected, &[(true, down, true, false), (true, up, true, false), (false, up, true, false)]);
        assert_eq!(seen[..2], [selected; 2], "nothing before the release");
        seen[2]
    }

    #[test]
    fn the_release_selects_what_is_under_it() {
        assert_eq!(click(None, A, A), A);
        // Moved between: the tower under the release counts, wherever the press was.
        assert_eq!(click(None, A, B), B);
        assert_eq!(click(None, None, B), B);
        assert_eq!(click(A, A, None), None);
        assert_eq!(click(A, None, None), None);
        assert_eq!(click(A, A, A), None, "again: deselected");
        assert_eq!(click(A, B, B), B);
        // A removable must have been pressed as well.
        assert_eq!(click(None, ROCK, ROCK), ROCK);
        assert_eq!(click(A, None, ROCK), None);
        assert_eq!(click(A, ROCK, B), B);
        assert_eq!(click(ROCK, ROCK, ROCK), None);
    }

    #[test]
    fn a_press_off_the_map_or_in_a_mode_selects_nothing() {
        // From a panel onto the map, and the other way.
        assert_eq!(play(None, &[(true, A, false, false), (false, A, true, false)])[1], None);
        assert_eq!(play(B, &[(true, A, true, false), (false, A, false, false)])[1], B);
        // The click that placed a tower, and one that ended an aiming mode.
        assert_eq!(play(None, &[(true, A, true, true), (false, A, true, true)])[1], None);
        assert_eq!(play(B, &[(true, A, true, true), (false, A, true, false)])[1], B);
    }

    #[test]
    fn holding_the_selected_tower_hides_its_panel_and_keeps_it() {
        let (mut s, still) = (Selecting::default(), Input { held: true, on_scene: true, dt: 0.09, ..Default::default() });
        s.frame(Input { pressed: true, ..still }, A, || A, Some);
        for _ in 0..3 { s.frame(still, A, || A, Some); }
        assert!(!s.held_open, "0.4 s, not more");
        s.frame(still, A, || A, Some);
        assert!(s.held_open);
        let up = Input { released: true, held: false, ..still };
        assert_eq!(s.frame(up, A, || A, Some), Did::SceneHit(None), "still selected");
        assert!(!s.held_open && s.hovered.is_none());
        // Off the tower and back starts it over.
        s.frame(Input { pressed: true, dt: 1.0, ..still }, A, || A, Some);
        assert!(s.held_open);
        s.frame(still, A, || None, Some);
        assert!(!s.held_open);
    }

    #[test]
    fn a_pet_selects_its_handler() {
        let i = Input { pressed: true, held: true, on_scene: true, ..Default::default() };
        let up = Input { released: true, held: false, pressed: false, ..i };
        for (owner, selected, want) in [(Some(0), None, Some(A)), (Some(0), A, Some(None)), (None, B, None)] {
            let mut s = Selecting::default();
            s.frame(i, selected, || Some(Pick::Tower(5)), |_| owner);
            assert_eq!(s.frame(up, selected, || Some(Pick::Tower(5)), |_| owner), Did::SceneHit(want));
        }
    }
}
