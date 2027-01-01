//! Finds buttons that do nothing (developer tool, autotests only). RRBTD6_DEAD_BUTTONS=<frame>: from that frame on it notes every
//! button drawn and every place the code tests for a click, presses the mouse once in the empty corner so that the tests that wait
//! for a press run too, and lists the buttons no test covers ("autotest dead: ..."). A listed one can still work where a screen
//! looks at the whole list or panel around it, so look at each before calling it dead.
use std::cell::RefCell;

use macroquad::prelude::*;

/// How many frames it watches, and the one of them with the press.
const WATCH: u32 = 8;
const PRESS: u32 = 3;

#[derive(Default)]
struct Seen {
    on: bool,
    asked: Vec<Rect>,
    drawn: Vec<(String, Rect)>,
}
thread_local! { static SEEN: RefCell<Seen> = RefCell::default(); }

fn from() -> Option<u32> {
    static FROM: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *FROM.get_or_init(|| {
        std::env::var_os("RRBTD6_AUTOTEST")?;
        std::env::var("RRBTD6_DEAD_BUTTONS").ok()?.parse().ok()
    })
}

/// The code looks whether this place was clicked.
pub fn asked(at: Rect) {
    if from().is_none() { return; }
    SEEN.with_borrow_mut(|s| if s.on && !s.asked.contains(&at) { s.asked.push(at) });
}

/// A button on the screen (`clip`: what its list shows of it).
pub fn drawn(name: &str, at: Rect, clip: Option<Rect>) {
    if from().is_none() { return; }
    let window = Rect::new(0.0, 0.0, screen_width(), screen_height());
    let Some(shown) = at.intersect(clip.unwrap_or(window)).and_then(|r| r.intersect(window)).filter(|r| r.w > 4.0 && r.h > 4.0) else { return };
    SEEN.with_borrow_mut(|s| if s.on && !s.drawn.iter().any(|(n, r)| n == name && *r == shown) { s.drawn.push((name.to_owned(), shown)) });
}

fn area(r: Rect) -> f32 { r.w * r.h }

/// Whether a test at `asked` is one for the button at `button`: about the same place, or a part of it.
fn covers(asked: Rect, button: Rect) -> bool {
    let both = asked.intersect(button).map_or(0.0, area);
    both > 0.0 && (both >= 0.6 * area(button) && area(asked) <= 4.0 * area(button) || both >= 0.6 * area(asked))
}

/// Once a frame, with its number.
pub fn frame(rel: u32) {
    use macroquad::autotest::{push, Input};
    let Some(k) = from().and_then(|f| rel.checked_sub(f)) else { return };
    if k == 0 { SEEN.with_borrow_mut(|s| s.on = true); }
    if k == PRESS { push(Input::Move(1.0, 1.0)); push(Input::Button { right: false, down: true }); }
    if k == PRESS + 1 { push(Input::Button { right: false, down: false }); }
    if k == WATCH {
        SEEN.with_borrow_mut(|s| {
            s.on = false;
            // (Every button with its middle in window points, for tools/ui/press_all.py, which presses each in a run of its own.)
            for (name, at) in &s.drawn { eprintln!("autotest button: {name} at {:.0},{:.0} {:.0}x{:.0}", at.center().x, at.center().y, at.w, at.h); }
            for (name, at) in s.drawn.iter().filter(|(_, at)| !s.asked.iter().any(|a| covers(*a, *at))) {
                eprintln!("autotest dead: {name} at {:.0},{:.0} {:.0}x{:.0}", at.x, at.y, at.w, at.h);
            }
            eprintln!("autotest dead: {} buttons seen, {} places asked", s.drawn.len(), s.asked.len());
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_for_the_whole_list_is_none_for_its_button() {
        let button = Rect::new(100.0, 100.0, 50.0, 50.0);
        assert!(covers(button, button) && covers(Rect::new(110.0, 110.0, 20.0, 20.0), button) && covers(Rect::new(90.0, 90.0, 80.0, 80.0), button));
        assert!(!covers(Rect::new(0.0, 0.0, 800.0, 600.0), button) && !covers(Rect::new(200.0, 100.0, 50.0, 50.0), button));
    }
}
