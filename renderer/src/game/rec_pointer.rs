//! P-RECAIM (harness): the scripted mouse of a recording (SimRecorder's Scenario.mouse_steps, its "PTR ..." lines) played through
//! our own aiming (aiming.rs): the panel's target button (`# mappress TSMActionButton`) or an ability key starts a mode, a release
//! on the map chooses. Such a spot or tower has no `#` line of its own. Recordings ctl_target_*. RRBTD6_NO_RECAIM: not played.
use super::*;
use crate::aiming::{Aiming, Input, Mode};

struct Line {
    /// Recorded at that InputManager.Update: the choice counts from this frame's step on.
    frame: usize,
    /// How many mouse_steps are done.
    step: usize,
    op: String,
    at: [f32; 2],
    in_world: bool,
    selected: bool,
}

/// The Powers put down as a projectile of their own name.
const POWERS: [&str; 5] = ["CashDrop", "RoadSpikes", "GlueTrap", "MoabMine", "CamoTrap"];

#[derive(Default)]
pub(super) struct Rec {
    lines: Vec<Line>,
    presses: Vec<usize>,
    /// Powers' projectiles by the pointer line they were made after ("PO id ptr flag name").
    made: Vec<(usize, String)>,
    /// The keys of the scenario's mouse_steps (the lines don't name them).
    keys: Vec<Option<String>>,
    next: usize,
    aim: Aiming,
    mode: Option<Mode>,
    /// RedeployInput's tower.
    taken: Option<u64>,
    selected: Option<u64>,
    held: bool,
    escape: bool,
}

impl Rec {
    /// Takes the line if it is one of the pointer's.
    pub fn read(&mut self, f: &[&str]) {
        match f {
            ["PTR", frame, step, op, ..] => {
                let after = |w: &str, k: usize| f.iter().position(|x| *x == w).and_then(|i| f.get(i + k)).copied();
                let n = |k: usize| after("cursor", k).and_then(|v| v.parse::<f32>().ok());
                let (Ok(frame), Ok(step), Some(x), Some(y)) = (frame.parse(), step.parse(), n(1), n(2)) else { return };
                self.lines.push(Line { frame, step, op: op.to_string(), at: [x, -y], in_world: after("inworld", 1) == Some("True"), selected: after("selected", 1) == Some("True") });
            }
            ["PO", _, _, _, name] if !self.lines.is_empty() && POWERS.contains(name) => self.made.push((self.lines.len(), name.to_string())),
            ["#", "mappress", "TSMActionButton", frame, "found", "1", ..] => self.presses.extend(frame.parse::<usize>()),
            _ => {}
        }
    }

    pub fn load_keys(&mut self, dir: Option<std::path::PathBuf>, name: &str) {
        if !self.lines.iter().any(|l| l.op == "keydown") { return; }
        let json = dir.and_then(|d| std::fs::read_to_string(d.join(format!("{name}.json"))).ok()).and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
        match json {
            Some(j) => self.keys = j["mouse_steps"].as_array().map(|s| s.iter().map(|x| x["key"].as_str().map(String::from)).collect()).unwrap_or_default(),
            None => println!("UNREAD keys:{name}.json"),
        }
    }

    /// What was done before frame `fi`'s step.
    pub fn play(&mut self, g: &mut Game, fi: usize, data: &str, verbose: bool) {
        if self.lines.is_empty() || env_flag!("RRBTD6_NO_RECAIM") { return; }
        let index = |g: &Game, id: u64| g.towers.iter().position(|t| t.id == id);
        // (The button's own press and release are Unity's, not the mouse's: the mode is on from the next line.)
        if self.presses.contains(&fi) && let Some(t) = self.selected.and_then(|id| index(g, id)) && (g.uses_point(t) || g.patrol_model(t).is_some() || g.is_necro(t)) {
            self.mode = Some(Mode::Point(g.towers[t].id));
            // (PrimeCustomInput starts over.)
            g.towers[t].patrol_stage = None;
        }
        while let Some(l) = self.lines.get(self.next).filter(|l| l.frame <= fi) {
            self.next += 1;
            // Escape ended the mode if the game's tower is selected again after it.
            if std::mem::take(&mut self.escape) && l.selected && self.mode.is_some() {
                if let Some(Mode::Point(id)) = self.mode && let Some(t) = index(g, id) { g.towers[t].patrol_stage = None; }
                self.mode = None;
            }
            let (pressed, released) = (l.op == "down", l.op == "up" && self.held);
            self.held = pressed || self.held && !released;
            if l.op == "keydown" {
                match l.step.checked_sub(1).and_then(|k| self.keys.get(k)).cloned().flatten().as_deref() {
                    Some("escape") => self.escape = true,
                    // Activated ability 1-9, the ability bar's order. The recorder's key answers for the Powers' Shift + number too, and
                    // CheckShortcutKeys (VERIFIED-DECOMP 58.2 @0x180dcad80) primes the Power first, then the ability if it is ready: one that
                    // isn't leaves the Power in hand. Which one: what the next release made. Recording ctl_target_redeploy rt 2525.
                    Some(k) => if let Some(a) = k.parse::<usize>().ok().and_then(|k| k.checked_sub(1)).and_then(|k| g.ability_menu().into_iter().nth(k)).filter(|a| a.ready > 0) {
                        if g.ability_targets_tower(&a.name) || g.ability_targets_point(&a.name) || g.ability_is_redeploy(&a.name) {
                            self.mode = Some(Mode::Ability(a.name));
                            self.taken = None;
                        } else {
                            g.player_ability(&a.name);
                        }
                    } else if k.parse::<usize>().is_ok() && let Some(up) = (self.next..self.lines.len()).find(|&i| self.lines[i].op == "up")
                        && let Some(m) = self.made.iter().find(|m| m.0 > up && m.0 <= up + 2) {
                        self.mode = Some(Mode::Power(m.1.clone()));
                    },
                    None => {}
                }
            }
            let (step, select) = self.aim.frame(self.mode.clone(), self.selected, Input { pressed, released, held: self.held, on_map: l.in_world, in_world: l.in_world, pad: false });
            if let Some(to) = select { self.selected = to; }
            if step.leave { self.mode = None; }
            let aimed = self.mode.is_some();
            let done = match self.mode.clone() {
                Some(Mode::Point(id)) if step.click => index(g, id).is_none_or(|t| {
                    if g.towers[t].target == TargetMode::Patrol && g.patrol_model(t).is_some() {
                        let second = g.towers[t].patrol_stage.is_some();
                        g.patrol_click(t, l.at) && second
                    } else if g.is_necro(t) {
                        g.necro_select(t, l.at);
                        true
                    } else {
                        g.set_point(t, l.at)
                    }
                }),
                Some(Mode::Ability(n)) => match self.taken.and_then(|id| index(g, id)) {
                    Some(t) => step.click && g.redeploy_from(None, &n, t, l.at),
                    None if g.ability_is_redeploy(&n) => {
                        if if g.ability_picks_on_press(&n) { step.press } else { step.click } {
                            self.taken = g.tower_at(l.at).filter(|&t| g.ability_target_valid(&n, t)).map(|t| g.towers[t].id);
                        }
                        false
                    }
                    None if !step.click => false,
                    None if g.ability_targets_point(&n) => g.ability_place_ok(&n, l.at) && g.player_ability_at(&n, l.at),
                    None => g.tower_at(l.at).is_some_and(|t| g.ability_target_valid(&n, t) && g.player_ability_on(&n, t)),
                },
                Some(Mode::Power(id)) if step.click => {
                    let all: serde_json::Value = serde_json::from_slice(&std::fs::read(format!("{data}/game/powers.json")).expect("powers.json")).expect("powers.json");
                    g.queued_powers.push((id.clone(), all[id.as_str()]["behaviors"].clone(), l.at, None));
                    true
                }
                _ => false,
            };
            if verbose && step.click && aimed {
                eprintln!("    aimed {:?} at {:?} before frame {fi}: {}", self.mode, l.at, if done { "chosen" } else { "goes on" });
            }
            if done { self.mode = None; }
            if self.mode.is_none() { self.taken = None; }
            if let Some(to) = self.aim.after(self.mode.clone(), self.selected) { self.selected = to; }
            // Without a mode a release selects; whether it did is the recording's own word.
            if released && !aimed { self.selected = if l.selected { g.tower_at(l.at).map(|t| g.towers[t].id) } else { None }; }
        }
    }
}

#[cfg(test)]
#[test]
fn the_pointer_lines_are_read() {
    let mut r = Rec::default();
    for l in ["PTR 114 6 up | screen 0.3 0.4 | cursor -39.5 20 | entity 0 0 | last - | inworld True placing False tower - ignoreup False nudge 2 selected True | valid - | towers 2 cash 5",
        "PTR 115 6 - | screen 0.3 0.4 | cursor err | entity 0 0", "# mappress TSMActionButton 90 found 1 interactable 1", "# mappress TSMActionButton 294 found 0 interactable 0"] {
        r.read(&l.split_whitespace().collect::<Vec<_>>());
    }
    assert_eq!(r.presses, [90]);
    let l = &r.lines[0];
    assert!(r.lines.len() == 1 && (l.frame, l.step, l.op.as_str(), l.at, l.in_world, l.selected) == (114, 6, "up", [-39.5, -20.0], true, true));
}
