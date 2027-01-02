//! Placing played a frame at a time, in main.rs's order: hotkey, the hand's frame, then the shop
//! list (the HUD, at the end of a frame). The screen: the map is x < 800, the shop's tiles right of
//! it, 100 px each.
use super::*;
use macroquad::math::vec2;

#[derive(Clone, Copy, PartialEq)]
enum At {
    /// A ground point on the map.
    Map([f32; 2]),
    /// The shop list, screen px.
    Shop(f32, f32),
}

/// The button as the window reports it in one frame.
#[derive(Clone, Copy, PartialEq)]
enum Button { Up, Press, Down, Release, Click }

struct Rig {
    game: Game,
    hand: Hand,
    shop: ShopList,
    placing: Option<usize>,
    lock: bool,
    snapping: bool,
    no_nudge: bool,
    pad: bool,
    taken: bool,
    /// The places asked of the match: (frame, spot). In co-op this is all the others hear.
    asked: Vec<(u32, [f32; 2])>,
    frames: u32,
    dart: usize,
    free: [f32; 2],
    far: [f32; 2],
    blocked: [f32; 2],
}

impl Rig {
    fn new() -> Self {
        let mut game = crate::determinism_tests::fixture_game();
        game.cash = 1e5;
        let dart = game.tower_defs.iter().position(|(n, _)| n == "Dart").unwrap();
        let mut spots = Vec::new();
        for y in -8..=8 {
            for x in -12..=12 {
                let p = [x as f32 * 10.0, y as f32 * 10.0];
                if game.can_place_spot(dart, p, false) && spots.iter().all(|q: &[f32; 2]| (q[0] - p[0]).hypot(q[1] - p[1]) > 45.0) {
                    spots.push(p);
                }
            }
        }
        let (free, far, blocked) = (spots[0], spots[1], spots[2]);
        // (Something in the way.)
        assert!(game.place(dart, blocked));
        Self { game, hand: Hand::default(), shop: ShopList::default(), placing: None, lock: false, snapping: false, no_nudge: false, pad: false, taken: false,
            asked: vec![], frames: 0, dart, free, far, blocked }
    }

    fn towers(&self) -> usize {
        self.game.towers.len() - 1
    }

    fn frame(&mut self, at: At, button: Button) {
        self.frames += 1;
        let (pressed, down) = (matches!(button, Button::Press | Button::Click), matches!(button, Button::Press | Button::Down));
        let (ground, screen) = match at {
            At::Map(p) => (Some(p), vec2(400.0, 300.0)),
            At::Shop(x, y) => (None, vec2(x, y)),
        };
        let in_world = ground.is_some();
        self.hand.sample(self.placing, Input { held: down || pressed, in_world, at: Some(ground.unwrap_or([500.0, 500.0])), on_button: false });
        if let Some(def) = self.placing {
            let (game, asked, frames) = (&mut self.game, &mut self.asked, self.frames);
            let done = frame(&mut self.hand, Frame { pad: self.pad, lock: self.lock, snapping: self.snapping, no_nudge: self.no_nudge, far: 40.0,
                cancel_on_leave: true, taken: self.taken, button: None }, &mut |ask| match ask {
                Ask::Free(at) => game.can_place_spot(def, at, false),
                Ask::Snapped => false,
                Ask::Place(at, spot) => {
                    asked.push((frames, at));
                    game.place(def, at) || spot && !game.can_place_now(def, at, 0.0, 0, false)
                }
            });
            if done.empty {
                self.placing = None;
            }
        }
        // The HUD, at the end of the frame.
        let step = self.shop.step(ShopInput { mouse: screen, pressed, down, over: !in_world, horizontal: false, wheel: 0.0, scale: 1.0, max: 500.0, dt: 1.0 / 60.0 });
        if step.scrolled {
            self.hand.scrolled();
        }
        // (Tile 0 of the fixture's shop is the Dart Monkey.)
        if let Some(p) = step.press
            && p.y < 100.0 && buyable(&self.game, self.dart, 0.0)
        {
            self.placing = Some(self.dart);
            self.hand.prime();
        }
    }

    fn hotkey(&mut self, pressed: bool, held: bool) {
        if hotkey_takes(pressed, held, self.placing.is_none()) && buyable(&self.game, self.dart, 0.0) {
            self.placing = Some(self.dart);
            self.hand.prime();
        }
    }

    fn click_shop(&mut self) {
        self.frame(At::Shop(900.0, 50.0), Button::Press);
        self.frame(At::Shop(900.0, 50.0), Button::Release);
    }

    /// Pressed in the shop, dragged along `path`, on the map at `end`, released.
    fn drag(&mut self, path: &[(f32, f32)], end: [f32; 2]) {
        self.frame(At::Shop(900.0, 50.0), Button::Press);
        for &(x, y) in path {
            self.frame(At::Shop(x, y), Button::Down);
        }
        self.frame(At::Map(end), Button::Down);
        self.frame(At::Map(end), Button::Down);
        self.frame(At::Map(end), Button::Release);
    }
}

#[test]
fn a_click_in_the_shop_then_a_click_on_the_map_places() {
    let mut r = Rig::new();
    r.click_shop();
    assert_eq!(r.placing, Some(r.dart));
    assert!(!r.hand.entered, "only primed over the shop");
    r.frame(At::Map(r.free), Button::Up);
    assert!(r.hand.entered);
    r.frame(At::Map(r.free), Button::Press);
    assert!(r.asked.is_empty(), "a press places nothing");
    r.frame(At::Map(r.free), Button::Release);
    assert_eq!((r.towers(), r.placing), (1, None));
}

#[test]
fn clicks_within_one_frame() {
    // Press and release in one frame: down for that frame, up in the next.
    let mut r = Rig::new();
    r.frame(At::Shop(900.0, 50.0), Button::Click);
    r.frame(At::Shop(900.0, 50.0), Button::Up);
    assert_eq!(r.placing, Some(r.dart));
    r.frame(At::Map(r.free), Button::Up);
    r.frame(At::Map(r.free), Button::Click);
    r.frame(At::Map(r.free), Button::Up);
    assert_eq!((r.towers(), r.placing), (1, None));
    // Two quick clicks: the second places nothing with the hand empty.
    r.frame(At::Map(r.free), Button::Press);
    r.frame(At::Map(r.free), Button::Release);
    assert_eq!((r.towers(), r.asked.len()), (1, 1));
}

#[test]
fn a_drag_takes_the_tower_whatever_its_path() {
    // Straight to the map, along the list (it scrolls), and steeper than 45 degrees.
    for path in [vec![(870.0, 52.0)], vec![(900.0, 90.0), (900.0, 200.0)], vec![(890.0, 90.0), (850.0, 200.0)]] {
        let mut r = Rig::new();
        r.shop.scroll = 250.0;
        r.drag(&path, r.free);
        assert_eq!((r.towers(), r.placing), (1, None), "{path:?}");
    }
}

#[test]
fn the_list_still_scrolls_and_then_the_release_over_it_lets_go() {
    let mut r = Rig::new();
    r.shop.scroll = 250.0;
    r.frame(At::Shop(900.0, 50.0), Button::Press);
    r.frame(At::Shop(900.0, 90.0), Button::Down);
    r.frame(At::Shop(900.0, 90.0), Button::Release);
    assert_eq!(r.shop.scroll, 210.0);
    r.frame(At::Shop(900.0, 90.0), Button::Up);
    assert_eq!(r.placing, None);
}

#[test]
fn leaving_the_map_cancels_at_once() {
    for button in [Button::Up, Button::Down] {
        let mut r = Rig::new();
        r.click_shop();
        r.frame(At::Map(r.free), Button::Up);
        if button == Button::Down {
            r.frame(At::Map(r.free), Button::Press);
        }
        r.frame(At::Shop(900.0, 300.0), button);
        assert_eq!(r.placing, None);
        r.frame(At::Map(r.free), Button::Up);
        assert!(!r.hand.entered && r.towers() == 0);
    }
    // Also a tower resting on a blocked spot.
    let mut r = Rig::new();
    r.click_shop();
    r.frame(At::Map(r.blocked), Button::Up);
    r.frame(At::Map(r.blocked), Button::Press);
    r.frame(At::Map(r.blocked), Button::Release);
    assert_eq!((r.placing, r.hand.mode), (Some(r.dart), 2));
    r.frame(At::Shop(900.0, 300.0), Button::Up);
    assert_eq!(r.placing, None);
}

#[test]
fn a_release_a_panel_of_ours_takes_keeps_the_tower() {
    let mut r = Rig::new();
    r.click_shop();
    r.frame(At::Map(r.free), Button::Up);
    r.taken = true;
    r.frame(At::Map(r.free), Button::Press);
    r.frame(At::Map(r.free), Button::Release);
    assert!(r.asked.is_empty() && r.placing.is_some());
}

#[test]
fn a_short_purse_at_the_release_empties_the_hand() {
    let mut r = Rig::new();
    r.click_shop();
    r.frame(At::Map(r.free), Button::Up);
    r.game.cash = 0.0;
    r.frame(At::Map(r.free), Button::Press);
    assert!(r.game.can_place_spot(r.dart, r.hand.at, false), "the ring stays free");
    r.frame(At::Map(r.free), Button::Release);
    assert_eq!((r.towers(), r.placing), (0, None));
    // Nor can a tower that costs more be taken: not from the shop, not by its key.
    r.click_shop();
    r.hotkey(true, true);
    assert_eq!(r.placing, None);
}

#[test]
fn hotkeys() {
    let mut r = Rig::new();
    // Held: tower after tower.
    r.hotkey(true, true);
    r.frame(At::Map(r.free), Button::Up);
    r.frame(At::Map(r.free), Button::Press);
    r.frame(At::Map(r.free), Button::Release);
    r.hotkey(false, true);
    r.frame(At::Map(r.far), Button::Up);
    r.frame(At::Map(r.far), Button::Press);
    r.frame(At::Map(r.far), Button::Release);
    assert_eq!(r.towers(), 2);
    // The same key again brings a resting tower back to the cursor.
    r.hotkey(true, true);
    r.frame(At::Map(r.blocked), Button::Up);
    r.frame(At::Map(r.blocked), Button::Press);
    r.frame(At::Map(r.blocked), Button::Release);
    assert_eq!(r.hand.mode, 2);
    r.frame(At::Map(r.free), Button::Up);
    assert_eq!(r.hand.at, r.blocked);
    r.hotkey(false, true);
    r.frame(At::Map(r.free), Button::Up);
    assert_eq!(r.hand.at, r.blocked, "held, with a tower in hand, does nothing");
    r.hotkey(true, true);
    r.frame(At::Map(r.free), Button::Up);
    assert_eq!((r.hand.mode, r.hand.at), (0, r.free));
    // The hero's key with heroes out.
    assert_eq!(hero_to_select(&[3], None), Some(3));
    assert_eq!(hero_to_select(&[3], Some(3)), None);
    assert_eq!(hero_to_select(&[3, 5], Some(5)), Some(3));
    assert_eq!(hero_to_select(&[], Some(1)), None);
}

#[test]
fn a_release_places_where_the_tower_was_last_frame() {
    let mut r = Rig::new();
    r.click_shop();
    r.frame(At::Map(r.free), Button::Up);
    r.frame(At::Map(r.free), Button::Press);
    r.frame(At::Map(r.far), Button::Release);
    assert_eq!(r.asked[0].1, r.free);
}

#[test]
fn snapping_nudge_and_drop_and_lock() {
    let mut r = Rig::new();
    r.lock = true;
    r.click_shop();
    r.frame(At::Map(r.free), Button::Up);
    r.frame(At::Map(r.free), Button::Press);
    r.frame(At::Map(r.free), Button::Release);
    r.frame(At::Map(r.far), Button::Up);
    assert!(r.asked.is_empty(), "Drop and Lock: a release never places");
    assert_eq!((r.hand.mode, r.hand.at), (2, r.free));
    // A press elsewhere nudges it by a third.
    r.frame(At::Map(r.far), Button::Press);
    r.frame(At::Map([r.far[0] + 3.0, r.far[1]]), Button::Down);
    assert!((r.hand.at[0] - r.free[0] - 0.99).abs() < 0.01);
    // Snapping: released on a blocked spot near the last free one, it goes back there.
    let mut r = Rig::new();
    r.snapping = true;
    r.click_shop();
    let near = [r.blocked[0] + 1.0, r.blocked[1]];
    r.frame(At::Map(r.free), Button::Up);
    r.hand.last_valid = Some([near[0] + 30.0, near[1]]);
    r.frame(At::Map(near), Button::Press);
    r.hand.at = near;
    r.hand.last_valid = Some([near[0] + 30.0, near[1]]);
    r.frame(At::Map(near), Button::Release);
    assert!(r.asked.is_empty() && r.towers() == 0);
    assert_eq!(r.hand.at, [near[0] + 30.0, near[1]]);
}

#[test]
fn without_nudge_mode_the_tower_stays_at_the_cursor_and_snapping_places_at_once() {
    let mut r = Rig::new();
    r.no_nudge = true;
    r.click_shop();
    for b in [Button::Up, Button::Press, Button::Release] { r.frame(At::Map(r.blocked), b); }
    assert_eq!((r.hand.mode, r.asked.len(), r.towers()), (0, 1, 0), "refused, still following");
    // A press far away picks it up too; nothing is nudged.
    for b in [Button::Up, Button::Press] { r.frame(At::Map(r.free), b); }
    assert_eq!((r.hand.mode, r.hand.at), (0, r.free));
    r.frame(At::Map(r.free), Button::Release);
    assert_eq!(r.towers(), 1);
    // Lock & Drop keeps its rest.
    let mut r = Rig::new();
    (r.no_nudge, r.lock) = (true, true);
    r.click_shop();
    for b in [Button::Up, Button::Press, Button::Release] { r.frame(At::Map(r.free), b); }
    assert_eq!((r.hand.mode, r.towers()), (2, 0));
    // Snapping: let go on a blocked spot near a free one, it is placed there with that release.
    let mut r = Rig::new();
    (r.no_nudge, r.snapping) = (true, true);
    r.click_shop();
    r.frame(At::Map(r.free), Button::Up);
    r.frame(At::Map(r.free), Button::Press);
    r.hand.at = r.blocked;
    r.hand.last_valid = Some(r.free);
    r.frame(At::Map(r.blocked), Button::Release);
    assert_eq!(r.towers(), 1);
}

#[test]
fn nothing_reaches_the_match_before_the_release_and_a_round_leaves_the_hand() {
    let mut r = Rig::new();
    let cash = r.game.cash;
    r.click_shop();
    r.frame(At::Map(r.free), Button::Up);
    r.game.start_round();
    for _ in 0..30 {
        r.game.step();
        r.frame(At::Map(r.free), Button::Up);
    }
    r.frame(At::Map(r.free), Button::Press);
    assert!(r.asked.is_empty() && r.towers() == 0 && r.game.cash >= cash);
    assert_eq!(r.placing, Some(r.dart));
    r.frame(At::Map(r.free), Button::Release);
    assert_eq!((r.asked.len(), r.towers()), (1, 1));
}

#[test]
fn a_menu_drops_the_hand() {
    // (main.rs empties the hand when a menu opens, Pause or Escape.)
    let mut r = Rig::new();
    r.click_shop();
    r.frame(At::Map(r.free), Button::Up);
    r.frame(At::Map(r.free), Button::Press);
    r.placing = None;
    r.frame(At::Map(r.free), Button::Release);
    assert!(r.asked.is_empty() && r.towers() == 0 && !r.hand.entered);
}

#[test]
fn a_controller_keeps_its_own_path() {
    let mut r = Rig::new();
    r.pad = true;
    r.placing = Some(r.dart);
    r.hand.prime();
    r.hand.scrolled();
    r.frame(At::Map(r.free), Button::Up);
    r.frame(At::Shop(900.0, 300.0), Button::Up);
    assert_eq!(r.placing, Some(r.dart), "leaving the map doesn't cancel");
    r.frame(At::Shop(900.0, 300.0), Button::Press);
    r.frame(At::Shop(900.0, 300.0), Button::Release);
    assert_eq!(r.placing, None);
}
