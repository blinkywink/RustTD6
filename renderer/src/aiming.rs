//! Choosing a spot or a tower on the map (a set point, patrol points, an ability, a merge, a Power, an item): InputManager's custom
//! mode, 58.2 PrimeCustomInput @0x180dbbea0, EnterCustomMode @0x180db8380, ExitCustomMode @0x180db9a90, CursorUp @0x180db73c0 and
//! CancelAllPlacementActions @0x180db4500. Kept apart from the window so the tests can play it a frame at a time.
//! docs/dev/research/placement.md, "Choosing a spot".
//!
//! Only a button of a tower's panel or an ability starts a mode; putting a tower down or changing its targeting never does.

/// What is being aimed. Another one starting ends this one: BTD6 has one mode at a time.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Mode {
    /// SelectPointInput, SelectMultiPointInput.
    Point(u64),
    Ability(String),
    /// BeastHandlerMergeInput.
    Merge(u64, usize),
    /// DeployInput of a Beast Handler's pet, Rosalia's Jump.
    Pet(u64, usize),
    Item(usize),
    Power(String),
    /// A mod's own pick.
    Mod,
}

impl Mode {
    /// Taken by a press like a shop tower (PrimePower @0x180dbc0d0, PrimeTowerShopItem @0x180dbc1f0): dragging it onto the map and
    /// letting go uses it there.
    fn dragged(&self) -> bool {
        matches!(self, Mode::Item(_) | Mode::Power(_))
    }

    /// EnterCustomMode keeps the selected tower and ExitCustomMode selects it again.
    fn custom(&self) -> bool {
        matches!(self, Mode::Point(_) | Mode::Ability(_) | Mode::Merge(..) | Mode::Pet(..))
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Input {
    pub pressed: bool,
    pub released: bool,
    pub held: bool,
    /// On the map with no panel over it.
    pub on_map: bool,
    /// InGame.IsCursorInWorld: panels drawn on the map count.
    pub in_world: bool,
    /// A controller drives: leaving the map isn't looked at.
    pub pad: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Step {
    /// The click that chooses: CursorUp.
    pub click: bool,
    /// CursorDown, only RedeployInput takes its tower with it.
    pub press: bool,
    /// The button as the mode sees it (the click that opened it is over for it).
    pub held: bool,
    /// The cursor left the map, or let go outside it.
    pub leave: bool,
}

/// What the selection becomes; None: it stays.
pub(crate) type Select = Option<Option<u64>>;

#[derive(Default)]
pub(crate) struct Aiming {
    mode: Option<Mode>,
    /// customInputSelectedTower.
    saved: Option<u64>,
    press_on_map: bool,
    /// The button that opened the mode is still down.
    opening: bool,
    was_in_world: bool,
}

fn on_press() -> bool {
    std::env::var_os("RRBTD6_NO_AIMUP").is_some()
}

impl Aiming {
    pub fn mode(&self) -> Option<&Mode> {
        self.mode.as_ref()
    }

    /// One frame, before the click does anything.
    ///
    /// VERIFIED-DECOMP P-AIMUP: a spot is chosen where the button is let go, wherever it was pressed. Our panel buttons act on the
    /// press (BTD6's on the release), so the rest of that click is not the mode's. RRBTD6_NO_AIMUP: the press chooses.
    pub fn frame(&mut self, mode: Option<Mode>, selected: Option<u64>, i: Input) -> (Step, Select) {
        let select = self.change(mode, selected, i.held || i.released);
        if i.pressed { self.press_on_map = i.on_map; }
        // (A finger that comes down outside: its release decides.)
        let was = std::mem::replace(&mut self.was_in_world, i.in_world) && !i.pressed;
        let Some(mode) = &self.mode else { return (Step::default(), select) };
        // (Still held from the button's press; a new press is the mode's own.)
        if i.pressed { self.opening = false; }
        let opening = self.opening;
        if !i.held { self.opening = false; }
        let theirs = !opening || mode.dragged();
        let leave = !i.pad && *mode != Mode::Mod && !i.in_world && (was || i.released && !opening) && std::env::var_os("RRBTD6_NO_AIMLEAVE").is_none();
        let click = i.on_map && if on_press() { i.pressed } else { i.released && theirs };
        (Step { click, press: i.pressed && i.on_map, held: i.held && theirs, leave }, select)
    }

    /// After the click: a mode that ended selects its tower again.
    pub fn after(&mut self, mode: Option<Mode>, selected: Option<u64>) -> Select {
        if mode.is_none() { self.change(None, selected, false) } else { None }
    }

    /// Enter and exit. A Power drops the selection for good (EnterPowerMode @0x180db8c70).
    fn change(&mut self, mode: Option<Mode>, selected: Option<u64>, button: bool) -> Select {
        if mode == self.mode { return None; }
        let had = self.mode.take().filter(Mode::custom).and_then(|_| self.saved.take());
        let now = selected.or(had);
        self.opening = mode.is_some() && button && !self.press_on_map;
        let to = match &mode {
            Some(m) if m.custom() => {
                self.saved = now;
                None
            }
            Some(Mode::Power(_)) => None,
            _ => now,
        };
        self.mode = mode;
        (to != selected).then_some(to)
    }
}

/// The helper message of a set point: GetTargetTypeCustomInputData of TargetSelectedPoint, PatrolPointsSetting @0x181100370,
/// CenterElipsePattern @0x1810ed8b0 and AmbushPointsSetting.
pub(crate) fn point_message(patrol: bool, centered: bool, ambush: bool) -> &'static str {
    if patrol { "Patrol Message" } else if centered { "Set Center" } else if ambush { "TechBotSetAmbushInstruction" } else { "MortarMessage" }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAP: Input = Input { pressed: false, released: false, held: false, on_map: true, in_world: true, pad: false };
    const PANEL: Input = Input { on_map: false, ..MAP };
    const SHOP: Input = Input { in_world: false, ..PANEL };

    /// (down, where): the edges come from the frame before.
    fn play(a: &mut Aiming, mode: Option<Mode>, was: &mut bool, down: bool, at: Input) -> Step {
        let i = Input { pressed: down && !*was, released: !down && *was, held: down, ..at };
        *was = down;
        a.frame(mode, None, i).0
    }

    #[test]
    fn the_release_chooses_and_the_opening_click_does_not() {
        let (mut a, mut was) = (Aiming::default(), false);
        let m = Some(Mode::Point(1));
        // The panel's button is pressed: the mode is on from the next frame; dragging onto the map chooses nothing.
        play(&mut a, None, &mut was, true, PANEL);
        assert_eq!(play(&mut a, m.clone(), &mut was, true, MAP), Step::default());
        assert!(!play(&mut a, m.clone(), &mut was, false, MAP).click);
        let press = play(&mut a, m.clone(), &mut was, true, MAP);
        assert!(!press.click && press.press && press.held);
        assert!(play(&mut a, m.clone(), &mut was, false, MAP).click);
        // The panel button within one frame.
        let (mut a, mut was) = (Aiming::default(), false);
        play(&mut a, None, &mut was, true, PANEL);
        assert!(!play(&mut a, m.clone(), &mut was, false, MAP).click);
        // From a panel onto the map in the mode: it counts, the other way it doesn't.
        play(&mut a, m.clone(), &mut was, true, PANEL);
        assert!(play(&mut a, m.clone(), &mut was, false, MAP).click);
        play(&mut a, m.clone(), &mut was, true, MAP);
        assert_eq!(play(&mut a, m, &mut was, false, PANEL), Step::default());
    }

    #[test]
    fn a_key_with_the_button_down_and_a_dragged_power_count() {
        let (mut a, mut was) = (Aiming::default(), false);
        play(&mut a, None, &mut was, true, MAP);
        play(&mut a, Some(Mode::Ability("x".into())), &mut was, true, MAP);
        assert!(play(&mut a, Some(Mode::Ability("x".into())), &mut was, false, MAP).click);
        let (mut a, mut was) = (Aiming::default(), false);
        let p = Some(Mode::Power("CashDrop".into()));
        play(&mut a, None, &mut was, true, SHOP);
        // Let go over the menu: it stays in hand.
        assert!(!play(&mut a, p.clone(), &mut was, false, SHOP).leave);
        let (mut a, mut was) = (Aiming::default(), false);
        play(&mut a, None, &mut was, true, SHOP);
        play(&mut a, p.clone(), &mut was, true, MAP);
        assert!(play(&mut a, p, &mut was, false, MAP).click);
    }

    #[test]
    fn leaving_the_map_ends_it() {
        let m = Some(Mode::Point(1));
        let (mut a, mut was) = (Aiming::default(), false);
        assert!(!play(&mut a, m.clone(), &mut was, false, SHOP).leave, "never on it");
        assert!(!play(&mut a, m.clone(), &mut was, false, PANEL).leave);
        assert!(play(&mut a, m.clone(), &mut was, false, SHOP).leave);
        // A finger on the shop: on its release.
        play(&mut a, m.clone(), &mut was, false, MAP);
        assert!(!play(&mut a, m.clone(), &mut was, true, SHOP).leave);
        assert!(play(&mut a, m.clone(), &mut was, false, SHOP).leave);
        play(&mut a, m.clone(), &mut was, false, MAP);
        assert!(!play(&mut a, m, &mut was, false, Input { pad: true, ..SHOP }).leave);
    }

    #[test]
    fn the_tower_is_selected_again_when_it_ends() {
        let mut a = Aiming::default();
        let at = |m: &Mode| Some(m.clone());
        let (point, ability, power) = (Mode::Point(7), Mode::Ability("x".into()), Mode::Power("y".into()));
        assert_eq!(a.frame(at(&point), Some(7), MAP).1, Some(None));
        assert_eq!(a.frame(at(&point), None, MAP).1, None);
        // Another mode takes over: the same tower is kept for it.
        assert_eq!(a.frame(at(&ability), None, MAP).1, None);
        assert_eq!(a.after(at(&ability), None), None, "a refused spot keeps it");
        assert_eq!(a.after(None, None), Some(Some(7)));
        assert_eq!(a.after(None, Some(7)), None);
        // Nothing was selected; a Power drops the selection for good.
        assert_eq!(a.frame(at(&ability), None, MAP).1, None);
        assert_eq!(a.after(None, None), None);
        assert_eq!(a.frame(at(&power), Some(7), MAP).1, Some(None));
        assert_eq!(a.after(None, None), None);
        // A tower selected meanwhile (its key) stays.
        a.frame(at(&point), Some(7), MAP);
        assert_eq!(a.after(None, Some(9)), None);
    }

    #[test]
    fn the_messages() {
        assert_eq!(point_message(false, false, false), "MortarMessage");
        assert_eq!(point_message(true, false, false), "Patrol Message");
        assert_eq!(point_message(false, true, false), "Set Center");
        assert_eq!(point_message(false, false, true), "TechBotSetAmbushInstruction");
    }
}
