//! A co-op match whose connection is gone for good (the reconnect attempts ran out, or the host
//! refused this player back): InGame.TriggerCoopDisconnectDefeat @0x180de2b00 stops the match
//! (DeactivateEverything) and PopupScreen.ShowCoopDisconnectedPopup @0x180f13d10 opens
//! CoopDisconnectedPopup over it: "Disconnected", "Connection lost. Rejoin your co-op game?",
//! red Cancel and yellow Rejoin (Awake @0x180efdf40: Close and Rejoin shown, Give Up hidden, the
//! Rejoining throbber hidden).
//! - Rejoin (OnRejoinClicked, <OnRejoinClicked>d__12 @0x180f0a3d0): Cancel stops taking clicks,
//!   Rejoin and Give Up hide, the "Rejoining..." throbber shows while the rejoin runs; once in,
//!   the popup closes. Here the rejoin is the saved ticket's (as Rejoin Co-op), and a failed one
//!   brings the buttons back with the reason.
//! - Cancel (OnCloseClicked @0x180efe130): PopupScreen.ShowPopup("Quit Game", ConfirmQuitCoopMessage,
//!   OK -> QuitToMenu, Cancel): the CommonPopup asks; OK leaves the match for good (its ticket goes)
//!   and returns to the main menu.
//! Without a ticket to rejoin with (the host refused this player: YouWereRemoved, a different
//! match), the reason replaces the body and Rejoin stays hidden.

//!
//! While this player's own connection is coming back (and while the rejoined match catches up),
//! CoopReconnectingPopup (`CoopRejoining` below): NetworkedUnityToSimulation.OnYouRejoined
//! @0x1807f3310 -> PopupScreen.ShowCoopRejoiningPopup @0x180f13e60; it closes on
//! FinishRejoining @0x1807f0da0 -> InGame.OnReconnected -> OnCoopReconnectCompleted
//! (CoopReconnectingPopup.ReconnectCompleted @0x180d81bd0). Title "Rejoining...", the spinner,
//! the Home button (OK and the Rejoining throbber stay hidden). Its prefab body, "Waiting for the
//! end of the current round" (WaitingEndRound), is for NK's server, which lets a player back in
//! at a round's end; here they're back at once, so the body is the game's own reconnecting text
//! (CoopReconnectMessage, CoopSyncingPopup's). Home (ReturnHomeClicked @0x180d81cd0) asks
//! "Quit Game" / ConfirmQuitCoopMessage, OK / Cancel; OK (ReturnHomeConfirmClicked @0x180d81f00)
//! leaves the match for good and goes home.

use crate::rejoin_popup::{RejoinChoice, RejoinPopup};
use crate::uitree::{block_input, draw_tree, Ctx, Node, R};
use macroquad::prelude::*;
use std::collections::HashMap;
use std::path::Path;

const BUTTONS: &str = "Container/Buttons";
/// Popup.TransitionAnim.Scale: seconds the popup takes to scale in (as the other popups here).
const OPEN_SECS: f64 = 0.25;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Ask,
    Rejoining,
    /// "Quit Game?" over it (OnCloseClicked).
    ConfirmQuit,
}

/// What the player chose, on the frame it's chosen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LostChoice {
    Rejoin,
    Quit,
}

pub struct CoopLost {
    node: Option<Node>,
    confirm: RejoinPopup,
    opened_at: Option<f64>,
    stage: Stage,
    /// Whether Rejoin is offered (else Home leaves at once: nothing to lose by leaving).
    can_rejoin: bool,
    body: String,
    /// YouWereRemoved, in the player's language (a closed seat's reason).
    removed: String,
    quit_title: String,
    quit_body: String,
    ok: String,
    cancel: String,
}

impl CoopLost {
    pub fn load(prefabs: &Path, loc: &HashMap<String, String>) -> Self {
        let text = |k: &str, d: &str| loc.get(k).cloned().unwrap_or_else(|| d.to_owned());
        let node = Node::load(&prefabs.join("CoopDisconnectedPopup.json")).map(|mut n| {
            n.hide_named(&["Jewel"]);
            n
        });
        Self {
            node,
            confirm: RejoinPopup::load(prefabs, loc),
            opened_at: None,
            stage: Stage::Ask,
            can_rejoin: false,
            body: text("LostConnectionRejoin", "Connection lost. Rejoin your co-op game?"),
            removed: text("YouWereRemoved", YOU_WERE_REMOVED),
            quit_title: text("Quit Game", "Quit Game?"),
            quit_body: text("ConfirmQuitCoopMessage", "You won't be able to rejoin this game if you leave now. Are you sure?"),
            ok: text("OK", "OK"),
            cancel: text("Cancel", "Cancel"),
        }
    }

    pub fn is_open(&self) -> bool {
        self.opened_at.is_some()
    }

    /// Opens it (once; again only after `close`). `reason`: the body instead of the prompt when
    /// there's nothing to rejoin.
    pub fn open(&mut self, can_rejoin: bool, reason: &str) {
        if self.opened_at.is_some() {
            return;
        }
        self.opened_at = Some(get_time());
        self.stage = Stage::Ask;
        self.show_buttons(can_rejoin, reason);
    }

    pub fn close(&mut self) {
        self.opened_at = None;
        self.stage = Stage::Ask;
    }

    /// The rejoin didn't get back in: the buttons again, with why.
    pub fn rejoin_failed(&mut self, can_rejoin: bool, reason: &str) {
        self.stage = Stage::Ask;
        self.show_buttons(can_rejoin, reason);
    }

    pub fn rejoining(&self) -> bool {
        self.stage == Stage::Rejoining
    }

    fn show_buttons(&mut self, can_rejoin: bool, reason: &str) {
        let reason = &if reason.trim() == YOU_WERE_REMOVED { self.removed.clone() } else { plain_reason(reason) };
        self.can_rejoin = can_rejoin;
        let body = if can_rejoin && reason.is_empty() { self.body.clone() } else if can_rejoin { format!("{}\n{reason}", self.body) } else { reason.to_owned() };
        if let Some(n) = self.node.as_mut() {
            n.set_text("Container/Body", &body);
            n.set_active(&format!("{BUTTONS}/OKButton"), false);
            n.set_active(&format!("{BUTTONS}/RejoinButton"), can_rejoin);
            n.set_active(&format!("{BUTTONS}/Rejoining"), false);
            n.set_interactable(&format!("{BUTTONS}/CancelBtn"), true);
        }
    }

    /// Draws it over the stopped match (last in the frame); the choice on the frame it's made.
    pub fn draw(&mut self, full: R, ctx: &mut Ctx) -> Option<LostChoice> {
        let opened = self.opened_at?;
        let n = self.node.as_mut()?;
        let k = ((get_time() - opened) / OPEN_SECS).clamp(0.0, 1.0) as f32;
        let back = 1.70158;
        let e = 1.0 + (back + 1.0) * (k - 1.0).powi(3) + back * (k - 1.0).powi(2);
        if let Some(c) = n.find_mut("Container") {
            c.rt.scale = vec2(e, e);
        }
        block_input(self.stage == Stage::ConfirmQuit);
        draw_tree(n, full, ctx);
        let mut choice = None;
        match self.stage {
            Stage::Ask if k >= 1.0 => {
                if n.clicked(&format!("{BUTTONS}/RejoinButton")) {
                    // (Cancel stops taking clicks; Rejoin and Give Up go; the throbber spins.)
                    n.set_interactable(&format!("{BUTTONS}/CancelBtn"), false);
                    n.set_active(&format!("{BUTTONS}/RejoinButton"), false);
                    n.set_active(&format!("{BUTTONS}/OKButton"), false);
                    n.set_active(&format!("{BUTTONS}/Rejoining"), true);
                    self.stage = Stage::Rejoining;
                    choice = Some(LostChoice::Rejoin);
                } else if n.clicked(&format!("{BUTTONS}/CancelBtn")) && !self.can_rejoin {
                    self.close();
                    choice = Some(LostChoice::Quit);
                } else if n.clicked(&format!("{BUTTONS}/CancelBtn")) {
                    self.stage = Stage::ConfirmQuit;
                    self.confirm.ask(&self.quit_title, &self.quit_body, &self.ok, &self.cancel);
                }
            }
            Stage::ConfirmQuit => match self.confirm.draw(full, ctx) {
                Some(RejoinChoice::Rejoin) => {
                    self.close();
                    choice = Some(LostChoice::Quit);
                }
                Some(RejoinChoice::No) => self.stage = Stage::Ask,
                None => {}
            },
            _ => {}
        }
        // The match under it takes nothing.
        block_input(true);
        choice
    }
}

/// CoopReconnectingPopup: this player's connection coming back (module doc).
pub struct CoopRejoining {
    node: Option<Node>,
    confirm: RejoinPopup,
    opened_at: Option<f64>,
    confirming: bool,
    quit_title: String,
    quit_body: String,
    ok: String,
    cancel: String,
}

impl CoopRejoining {
    pub fn load(prefabs: &Path, loc: &HashMap<String, String>) -> Self {
        let text = |k: &str, d: &str| loc.get(k).cloned().unwrap_or_else(|| d.to_owned());
        let body = text("CoopReconnectMessage", "Reconnecting to your game ...");
        let node = Node::load(&prefabs.join("CoopReconnectingPopup.json")).map(|mut n| {
            n.hide_named(&["Jewel"]);
            n.set_text("Container/Body", &body);
            n.set_active(&format!("{BUTTONS}/OKButton"), false);
            n.set_active(&format!("{BUTTONS}/Rejoining"), false);
            n
        });
        Self {
            node,
            confirm: RejoinPopup::load(prefabs, loc),
            opened_at: None,
            confirming: false,
            quit_title: text("Quit Game", "Quit Game?"),
            quit_body: text("ConfirmQuitCoopMessage", "You won't be able to rejoin this game if you leave now. Are you sure?"),
            ok: text("OK", "OK"),
            cancel: text("Cancel", "Cancel"),
        }
    }

    pub fn is_open(&self) -> bool {
        self.opened_at.is_some()
    }

    /// Open while `on` (once), closed otherwise.
    pub fn show(&mut self, on: bool) {
        match (on, self.opened_at.is_some()) {
            (true, false) => {
                self.opened_at = Some(get_time());
                self.confirming = false;
                if let Some(n) = self.node.as_mut() {
                    n.set_interactable(&format!("{BUTTONS}/HomeButton"), true);
                }
            }
            (false, true) => {
                self.opened_at = None;
                self.confirming = false;
            }
            _ => {}
        }
    }

    /// Draws it over the waiting match; true on the frame Quit Game? is confirmed.
    pub fn draw(&mut self, full: R, ctx: &mut Ctx) -> bool {
        let Some(opened) = self.opened_at else { return false };
        let Some(n) = self.node.as_mut() else { return false };
        let k = ((get_time() - opened) / OPEN_SECS).clamp(0.0, 1.0) as f32;
        let back = 1.70158;
        let e = 1.0 + (back + 1.0) * (k - 1.0).powi(3) + back * (k - 1.0).powi(2);
        if let Some(c) = n.find_mut("Container") {
            c.rt.scale = vec2(e, e);
        }
        block_input(self.confirming);
        draw_tree(n, full, ctx);
        let mut quit = false;
        if self.confirming {
            match self.confirm.draw(full, ctx) {
                Some(RejoinChoice::Rejoin) => {
                    // (ReturnHomeConfirmClicked: Home stops taking clicks, the popup hides.)
                    n.set_interactable(&format!("{BUTTONS}/HomeButton"), false);
                    self.opened_at = None;
                    self.confirming = false;
                    quit = true;
                }
                Some(RejoinChoice::No) => self.confirming = false,
                None => {}
            }
        } else if k >= 1.0 && n.clicked(&format!("{BUTTONS}/HomeButton")) {
            self.confirming = true;
            self.confirm.ask(&self.quit_title, &self.quit_body, &self.ok, &self.cancel);
        }
        block_input(true);
        quit
    }
}

/// The reason as players read it: the connection's own sentences as they are; an internal protocol
/// error ("Duplicate frame acknowledgement": a bug, or a broken message) becomes a plain sentence,
/// the original going to the log.
/// The host's words for a closed seat (rrbtd6_coop's YOU_WERE_REMOVED), the game's YouWereRemoved.
const YOU_WERE_REMOVED: &str = "Your co-op position was closed in your last game, unable to rejoin.";

pub fn plain_reason(reason: &str) -> String {
    let reason = reason.trim();
    // The connection's and the match's short reasons, as a player reads them: what happened and
    // what to do (the original goes to the log).
    const PLAIN: &[(&[&str], &str)] = &[
        (&["Connection lost", "Connection closed", "Host disconnected", "Host stopped answering", "Connection timed out",
           "Connection is busy or closed", "ConnectionClosed", "ApplicationClosed"],
         "The connection to the host was lost. Check that you're online, then try again."),
        (&["Every other player left"], "Every other player left the match."),
        (&["Initial simulation states differ"],
         "The players' games didn't start out the same, so the match stopped. Everyone needs the same RustTD6 version, BTD6 version and mods."),
        (&["A player disconnected while loading; match stopped", "A player stopped loading or acknowledging simulation frames",
           "A player stopped receiving match data"],
         "A player disconnected while the match was loading, so it stopped. Start it again from the lobby."),
        (&["Host did not answer the rejoin"],
         "The host didn't answer the rejoin. Their game may have closed or lost its connection: try again in a moment."),
        (&["Could not open the peer connection", "Could not start networking", "Could not start the connection worker"],
         "Co-op couldn't start its network connection on this computer. Close RustTD6 and open it again."),
        (&["At least two connected players must be ready"], "At least two players must be in the room and ready."),
        (&["Players are still loading"], "The other players are still loading. Wait a moment."),
    ];
    if let Some((_, plain)) = PLAIN.iter().find(|(raw, _)| raw.contains(&reason)) {
        if reason != *plain { eprintln!("co-op: {reason}"); }
        return crate::lang::ours(plain);
    }
    if reason.is_empty() || reason.ends_with(['.', '!', '?']) {
        return crate::lang::ours(reason);
    }
    eprintln!("co-op connection closed: {reason}");
    crate::lang::ours("The connection to the match closed after a network error.")
}

#[cfg(test)]
mod reason_tests {
    #[test]
    fn internal_errors_read_plainly_and_sentences_stay() {
        assert_eq!(super::plain_reason("Duplicate frame acknowledgement"), "The connection to the match closed after a network error.");
        assert_eq!(super::plain_reason("Connection lost"), "The connection to the host was lost. Check that you're online, then try again.");
        assert_eq!(super::plain_reason("Host stopped answering"), super::plain_reason("Connection lost"));
        // A start that failed says why, not "a network error": the games differ, or one never finished loading.
        let differ = super::plain_reason("Initial simulation states differ");
        assert!(differ.contains("same RustTD6 version, BTD6 version and mods"));
        assert!(crate::lang_ours::OURS.iter().any(|(english, _)| *english == differ), "translated");
        let loading = super::plain_reason("A player disconnected while loading; match stopped");
        assert!(loading.contains("while the match was loading"));
        for stopped in ["A player stopped loading or acknowledging simulation frames", "A player stopped receiving match data"] {
            assert_eq!(super::plain_reason(stopped), loading);
        }
        let s = "The host closed the room. Join another one.";
        assert_eq!(super::plain_reason(s), s);
    }
}
