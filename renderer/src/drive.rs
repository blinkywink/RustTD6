//! Plays the app from outside (developer tool, autotests only; tools/match_walk.py is the player). RRBTD6_DRIVE=1: at the end of
//! a frame it reads one line of JSON from standard input, puts its mouse and keys into the window's own input queue, lets the
//! asked frames go by and answers with a "drive: {...}" line on standard output: what is on the screen (walk.rs's controls and
//! texts), the match's state and the sounds since the last answer. The frames wait for the next line, so nothing is missed.
//!   {"in": [["move",x,y],["down"],["up"],["rdown"],["rup"],["key","Escape",true],["char","a"],["wheel",1],["touch","start",x,y],
//!           ["pad","South",true],["stick","LeftX",0.8]],
//!    "frames": 3, "real": 0.5, "set": {"cash":n,"lives":n,"round":n,"speed":n,"boss":most health}, "shot": "<file.png>"}
//! Everything in one "in" happens within one frame. "real": at least that many seconds. "set" prepares a match (an early or a
//! late round); nothing else goes around the player's own input. "pad" and "stick" need a made-up
//! controller (RRBTD6_AUTOTEST_PAD=none). The end of the input ends the game, as a closed window would.
use std::cell::RefCell;
use std::io::BufRead;

use macroquad::autotest::{push, Input};
use macroquad::prelude::*;
use serde_json::{Value, json};

use crate::game::Game;

#[derive(Default)]
struct Drive {
    begun: bool,
    left: u32,
    until: f64,
    shot: Option<String>,
    set: Option<Value>,
    state: Value,
    sounds: Vec<String>,
    dimmed: Vec<String>,
    shown: Vec<String>,
    frame: u64,
}
thread_local! { static DRIVE: RefCell<Drive> = RefCell::default(); }

pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RRBTD6_AUTOTEST").is_some() && std::env::var_os("RRBTD6_DRIVE").is_some())
}

/// A sound about to play.
pub fn sound(name: &str) {
    if on() { DRIVE.with_borrow_mut(|d| if d.sounds.len() < 400 { d.sounds.push(name.to_owned()) }); }
}

/// A control drawn in its Disabled colour this frame.
pub fn dimmed(id: String) {
    if on() { DRIVE.with_borrow_mut(|d| d.dimmed.push(id)); }
}

/// A picture without words or a press that this frame draws: an emote, a notice.
pub fn shown(what: impl FnOnce() -> String) {
    if on() { DRIVE.with_borrow_mut(|d| d.shown.push(what())); }
}

/// The match's own variables outside `Game`.
pub struct Outside<'a> {
    pub menu: Option<String>,
    pub speed: &'a mut u32,
    pub auto_start: bool,
    pub selected: Option<usize>,
    pub placing: Option<usize>,
    pub picking: bool,
}

/// The match as this frame left it. `screen`: where a map point is on the window.
pub fn state(game: &mut Game, o: Outside, screen: impl Fn([f32; 2]) -> Vec2) {
    if !on() { return; }
    DRIVE.with_borrow_mut(|d| {
        // (Never in co-op: the other copies would not have it.)
        if let Some(set) = d.set.take().filter(|_| game.coop_wallets.is_none()) {
            if let Some(v) = set["cash"].as_f64() { game.cash = v; }
            if let Some(v) = set["lives"].as_f64() { game.lives = v; }
            if let Some(v) = set["boss"].as_f64() { for b in game.bloons.iter_mut().filter(|b| game.defs[b.kind].is_boss) { b.hp = b.hp.min(v as _); } }
            if let Some(v) = set["round"].as_u64() { game.round = (v as usize).clamp(1, game.total_rounds()) - 1; }
            if let Some(v) = set["speed"].as_u64() { *o.speed = v as u32; }
        }
        if d.left > 1 { return; }
        let at = |p: [f32; 2]| { let s = screen(p); json!([s.x, s.y]) };
        // (Of what towers made only what can be sold: Geraldo's that stay.)
        let towers: Vec<Value> = game.towers.iter().filter(|t| t.sub.is_none() || t.invested > 0.0).map(|t| json!({
            "id": t.id, "kind": t.sub.as_ref().map_or(&game.tower_defs[t.def].0, |s| &s.spec.name), "tiers": t.tiers, "pos": t.pos, "at": at(t.pos),
            "paragon": t.paragon.as_ref().map(|p| p.0), "pops": t.pops, "owner": game.coop_wallets.as_ref().and_then(|w| w.owners.get(&t.id)),
            // (What the panel's buttons set: both hands' ways to target, and the set point.)
            "target": format!("{:?}", t.target), "left": format!("{:?}", t.left_target), "point": t.point,
            // (Whose Trophy looks it wears, and its first shot's display and effects with them.)
            "look": game.look_of(t.id), "names": game.tier_of(t).map(|x| x.attacks.iter().flat_map(|a| &a.weapons).flat_map(|w| w.projectile.contact_fx.iter().chain(&w.projectile.exhaust_fx).map(|f| f.0.to_string())).take(4).collect::<Vec<_>>()),
        })).collect();
        // (Four map points and where they are on the window: the ground is flat, so they give every other.)
        let grid: Vec<Value> = [[-100.0, -80.0], [100.0, -80.0], [100.0, 80.0], [-100.0, 80.0]].map(|p| json!([p, at(p)])).into();
        d.state = json!({
            "cash": game.cash, "lives": game.lives, "round": game.round + 1, "last_round": game.total_rounds(), "active": game.round_active,
            "sim": game.sim_elapsed, "bloons": game.bloons.len(), "speed": *o.speed, "auto": o.auto_start, "difficulty": game.difficulty,
            "over": game.game_over, "won": game.won, "freeplay": game.freeplay, "sandbox": game.sandbox, "menu": o.menu,
            "selected": o.selected.and_then(|t| game.towers.get(t)).map(|t| t.id), "placing": o.placing.map(|t| game.tower_defs[t].0.clone()),
            "picking": o.picking, "abilities": if game.coop_wallets.is_some() { game.coop_stats.iter().map(|s| u64::from(s.abilities)).sum() } else { u64::from(game.stats.abilities) }, "towers": towers, "grid": grid,
            // (Whose looks each blimp wears: its id, its number and the model shown.)
            "blimps": game.bloons.iter().filter(|b| game.defs[b.kind].tags.iter().any(|t| t == "Moabs")).take(60).map(|b| json!([b.id, b.look, game.bloon_model(b)])).collect::<Vec<_>>(),
            // (Shots in the air: the tower that made each, where it is on the window.)
            "shots": game.projectiles.iter().take(60).map(|p| json!([p.owner, at(p.pos)])).collect::<Vec<_>>(),
            // (True: something left its clip on, and all drawn after it was cut to that.)
            "clip": crate::uitree::clip_left_on(),
            "wallets": game.coop_wallets.as_ref().map(|w| w.players.iter().map(|&p| (p.to_string(), w.balances[p as usize])).collect::<std::collections::BTreeMap<_, _>>()),
        });
    });
}

fn key_code(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    const LETTERS: [KeyCode; 26] = [A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z];
    const DIGITS: [KeyCode; 10] = [Key0, Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9];
    Some(match (name.as_bytes(), name) {
        ([c @ b'A'..=b'Z'], _) => LETTERS[usize::from(c - b'A')],
        ([c @ b'0'..=b'9'], _) => DIGITS[usize::from(c - b'0')],
        (_, "Escape") => Escape, (_, "Space") => Space, (_, "Enter") => Enter, (_, "Tab") => Tab, (_, "Backspace") => Backspace,
        (_, "Delete") => Delete, (_, "Comma") => Comma, (_, "Period") => Period, (_, "Slash") => Slash, (_, "Grave") => GraveAccent,
        (_, "Minus") => Minus, (_, "Equal") => Equal, (_, "Semicolon") => Semicolon, (_, "LeftShift") => LeftShift,
        (_, "LeftControl") => LeftControl, (_, "LeftAlt") => LeftAlt, (_, "Left") => Left, (_, "Right") => Right, (_, "Up") => Up, (_, "Down") => Down,
        _ => return None,
    })
}

/// One entry of "in"; false: not understood.
fn input(e: &Value) -> bool {
    let n = |i: usize| e[i].as_f64().map(|v| v as f32);
    let what = match (e[0].as_str().unwrap_or_default(), n(1), n(2)) {
        ("move", Some(x), Some(y)) => Input::Move(x, y),
        (b @ ("down" | "up"), ..) => Input::Button { right: false, down: b == "down" },
        (b @ ("rdown" | "rup"), ..) => Input::Button { right: true, down: b == "rdown" },
        ("key", ..) => match e[1].as_str().and_then(key_code) {
            Some(key) => Input::Key { key, down: e[2].as_bool().unwrap_or(true) },
            None => return false,
        },
        ("char", ..) => match e[1].as_str().and_then(|s| s.chars().next()) { Some(c) => Input::Char(c), None => return false },
        ("wheel", Some(by), _) => Input::Wheel(if cfg!(windows) { by * 120.0 } else { by }),
        ("touch", ..) => {
            use macroquad::miniquad::TouchPhase as T;
            let (Some(x), Some(y)) = (n(2), n(3)) else { return false };
            let phase = match e[1].as_str() { Some("start") => T::Started, Some("move") => T::Moved, Some("end") => T::Ended, _ => return false };
            Input::Touch { phase, x, y }
        }
        ("pad", ..) => return e[1].as_str().is_some_and(|b| crate::controller::scripted_button(b, e[2].as_bool().unwrap_or(true))),
        ("stick", ..) => return e[1].as_str().zip(n(2)).is_some_and(|(a, v)| crate::controller::scripted_stick(a, v)),
        _ => return false,
    };
    push(what);
    true
}

/// The end of a frame: `controls` (id, what shows of it, blocked) and `texts` (id, words, place) as it was drawn.
pub fn frame(controls: Vec<(String, Rect, bool)>, texts: Vec<(String, String, Rect)>) {
    DRIVE.with_borrow_mut(|d| {
        d.frame += 1;
        let (dimmed, shown) = (std::mem::take(&mut d.dimmed), std::mem::take(&mut d.shown));
        d.left = d.left.saturating_sub(1);
        if d.begun && (d.left > 0 || get_time() < d.until) { return; }
        if let Some(path) = d.shot.take() { get_screen_data().export_png(&path); }
        let r = |r: Rect| json!([r.x.round(), r.y.round(), r.w.round(), r.h.round()]);
        let answer = json!({
            "frame": d.frame, "time": get_time(), "window": [screen_width(), screen_height()], "pointer": <[f32; 2]>::from(mouse_position()), "match": d.state.take(),
            "controls": controls.into_iter().map(|(id, at, blocked)| json!([id, r(at), blocked])).collect::<Vec<_>>(),
            "texts": texts.into_iter().map(|(id, words, at)| json!([id, words, r(at)])).collect::<Vec<_>>(),
            "sounds": std::mem::take(&mut d.sounds), "dimmed": dimmed, "shown": shown,
        });
        println!("drive: {answer}");
        d.begun = true;
        let mut line = String::new();
        if std::io::stdin().lock().read_line(&mut line).unwrap_or(0) == 0 { std::process::exit(0); }
        let ask: Value = serde_json::from_str(&line).unwrap_or_default();
        for e in ask["in"].as_array().into_iter().flatten() {
            if !input(e) { eprintln!("drive: not understood: {e}"); }
        }
        // (The input is read by the next frame: that one is the first.)
        d.left = ask["frames"].as_u64().unwrap_or(2).max(1) as u32;
        d.until = get_time() + ask["real"].as_f64().unwrap_or(0.0);
        d.shot = ask["shot"].as_str().map(str::to_owned);
        d.set = ask.get("set").cloned();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_have_their_names() {
        assert!(matches!(key_code("A"), Some(KeyCode::A)) && matches!(key_code("7"), Some(KeyCode::Key7)) && matches!(key_code("Escape"), Some(KeyCode::Escape)));
        assert!(key_code("a").is_none() && key_code("").is_none());
    }
}
