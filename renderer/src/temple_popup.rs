//! The Sun Temple / True Sun God confirmation (SunTempleConfirmationPopup with the "Sun Temple Title" /
//! "Sun Temple Body" or "True Sun Temple Title" / "True Sun Temple Body" texts, OK / Cancel):
//! buying the upgrade that makes a new temple asks first, since it sacrifices the towers around.

use crate::hud::{Action, Hud};
use crate::uitree::{draw_tree, Ctx, Node, R};
use macroquad::prelude::*;
use std::path::Path;

/// CommonPopup's (data from before SunTempleConfirmationPopup was extracted).
const LAYOUT: &str = "AnimatedObject/Layout";
const PANEL: &str = "AnimatedObject/Panel";
/// sacrificeStatsObject.
const AMOUNTS: &str = "AnimatedObject/Panel/Layout/SacrificeAmounts";
/// Popup.TransitionAnim.Scale: seconds the popup takes to scale in.
const OPEN_SECS: f64 = 0.25;
/// Whether a confirmation popup open for `age` seconds takes an answer yet.
pub(crate) fn answerable(age: f64) -> bool {
    age >= OPEN_SECS || std::env::var_os("RRBTD6_AUTOTEST").is_some()
}

pub struct TemplePopup {
    node: Option<Node>,
    /// The game's own window, not the plain one.
    own: bool,
    /// (tower, path, True Sun God) waiting for an answer.
    pub open: Option<(usize, usize, bool)>,
    opened_at: f64,
}

impl TemplePopup {
    pub fn load(prefabs: &Path) -> Self {
        if let Some(mut n) = Node::load(&prefabs.join("SunTempleConfirmationPopup.json")) {
            n.hide_named(&["Jewel"]);
            return Self { node: Some(n), own: true, open: None, opened_at: 0.0 };
        }
        let node = Node::load(&prefabs.join("CommonPopup.json")).map(|mut n| {
            // Only the title, body and the two buttons: no cash readouts, debug fields, spinner.
            for p in ["Buttons/ConfirmButton/CashInfo", "CashInfo", "UserId", "GameVersion", "Cross", "Tick", "Spinner"] {
                n.set_active(&format!("{LAYOUT}/{p}"), false);
            }
            n.hide_named(&["Jewel"]);
            n
        });
        Self { node, own: false, open: None, opened_at: 0.0 }
    }
}

/// Which amount is red: for a first temple the lowest, the earlier of equal ones (UpdateSacrificeValues: `<` from f32::MAX
/// down Primary, Military, Magic, Support); none for a True Sun God, that takes all four.
fn lowest(amounts: [f32; 4], two: bool) -> Option<usize> {
    let (mut at, mut low) = (None, f32::MAX);
    for (i, &a) in amounts.iter().enumerate().filter(|_| !two) {
        if a < low {
            (at, low) = (Some(i), a);
        }
    }
    at
}

impl Hud {
    /// Asks before buying `path` on tower `t` (a Sun Temple, or with `two` a True Sun God).
    /// `amounts`: what each tower type would give, with the Knowledge that shows it (Game::temple_amounts).
    /// Returns false when the popup can't be shown (the caller then just upgrades).
    /// VERIFIED-DECOMP SunTempleConfirmationPopup.Init 58.2 @0x180b69890, UpdateSacrificeValues @0x180b69a70 (once, as it opens).
    pub fn open_temple(&mut self, t: usize, path: usize, two: bool, amounts: Option<[f32; 4]>) -> bool {
        let Some(n) = self.temple.node.as_mut() else { return false };
        n.set_active(AMOUNTS, amounts.is_some());
        n.set_active("AnimatedObject/Images/T4", !two);
        n.set_active("AnimatedObject/Images/T5", two);
        if let Some(a) = amounts {
            let low = lowest(a, two);
            for (i, name) in ["Primary", "Military", "Magic", "Support"].iter().enumerate() {
                let path = format!("{AMOUNTS}/{name}/Amount");
                n.set_text(&path, &crate::hud::money(a[i].floor() as f64));
                n.set_text_color(&path, if low == Some(i) { Color::new(1.0, 0.0, 0.0, 1.0) } else { WHITE });
            }
        }
        self.temple.open = Some((t, path, two));
        self.temple.opened_at = get_time();
        true
    }

    /// The popup is up: it takes all input.
    pub fn temple_blocks(&self) -> bool {
        self.temple.open.is_some()
    }

    /// The tower the open popup asks about (its place in the list).
    pub fn temple_tower(&self) -> Option<usize> { self.temple.open.map(|o| o.0) }

    /// That tower's place now, after a partner sold another; its tower gone, the popup closes.
    pub fn temple_moved(&mut self, to: Option<usize>) {
        self.temple.open = self.temple.open.and_then(|(_, path, two)| to.map(|t| (t, path, two)));
    }

    /// Draws the open popup over everything; OK gives `Action::TempleUpgrade`. Other HUD
    /// actions this frame are dropped (the popup is modal).
    pub fn draw_temple(&mut self, full: R, canvas_h: f32, s: f32, out: &mut Vec<Action>) {
        let Some((t, path, two)) = self.temple.open else { return };
        out.clear();
        crate::controller::curtain();
        let (title_key, body_key) = if two { ("True Sun Temple Title", "True Sun Temple Body") } else { ("Sun Temple Title", "Sun Temple Body") };
        let text = |k: &str| self.menus.loc.get(k).cloned().unwrap_or_default().replace("\\n", "\n");
        let (title, body, ok, cancel) = (text(title_key), text(body_key), text("OK"), text("Cancel"));
        let Some(n) = self.temple.node.as_mut() else { return };
        let (panel, layout) = if self.temple.own { (PANEL, "AnimatedObject/Panel/Layout") } else { (LAYOUT, LAYOUT) };
        n.set_text(&format!("{panel}/Banner/Title"), &title);
        n.set_text(&format!("{layout}/Body"), &body);
        n.set_text(&format!("{panel}/Buttons/ConfirmButton/ConfirmText"), &ok);
        n.set_text(&format!("{panel}/Buttons/CancelButton/CancelText"), &cancel);
        // Scale in with a little overshoot.
        let k = ((get_time() - self.temple.opened_at) / OPEN_SECS).clamp(0.0, 1.0) as f32;
        let back = 1.70158;
        let e = 1.0 + (back + 1.0) * (k - 1.0).powi(3) + back * (k - 1.0).powi(2);
        if let Some(a) = n.find_mut("AnimatedObject") {
            a.rt.scale = vec2(e, e);
        }
        if k >= 1.0 {
            if n.clicked(&format!("{panel}/Buttons/ConfirmButton")) {
                out.push(Action::TempleUpgrade(t, path));
                self.temple.open = None;
            } else if n.clicked(&format!("{panel}/Buttons/CancelButton")) || is_key_pressed(KeyCode::Escape) {
                self.temple.open = None;
            }
        }
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.5 * k));
        let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h, clip: None };
        draw_tree(n, full, &mut ctx);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_first_temples_lowest_amount_is_red() {
        assert_eq!(super::lowest([300.0, 200.0, 200.0, 900.0], false), Some(1));
        assert_eq!(super::lowest([0.0; 4], false), Some(0));
        assert_eq!(super::lowest([300.0, 200.0, 100.0, 50.0], false), Some(3));
        assert_eq!(super::lowest([300.0, 200.0, 100.0, 50.0], true), None);
    }
}
