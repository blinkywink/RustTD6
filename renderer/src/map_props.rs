//! What a map's events and tapped props show and sound, beside their animations (map_motion.rs): objects switched on and
//! off (EnableGameObjectAction), scene effects (PlayEffectAction) and sounds (PlaySoundUnityAction, map_clicks.rs).
//! Exported by export_map_mechanics.py (with the game's addresses) as map.json's "toggles" and actions "Show", "Effect"
//! and "Sound". Nothing in the simulation reads any of it.

use crate::game::map_logic::{Action, LogicState, PlayedDef, ToggleDef};
use std::collections::HashSet;

/// What the frame has to do.
#[derive(Debug, PartialEq)]
pub enum Cue {
    /// Model part `.0` hidden or not.
    Part(usize, bool),
    /// The objects that are off now.
    Off(HashSet<i64>),
    /// The scene's system on this object plays.
    Effect(i64),
    /// map_sounds.json's list for this id, one of it at random with `true`; `.2`: its delays aren't cut short by fast-forward.
    Sound(i64, bool, bool),
}

#[derive(Default)]
pub struct MapProps {
    /// How many of `LogicState::cues` have been taken.
    seen: usize,
    off: HashSet<i64>,
    /// EnableGameObjectActions and PlayEffectActions waiting for their delay: (when, action).
    pending: Vec<(f32, Action)>,
    started: bool,
}

/// A sound a tap or an event plays.
pub fn sound(id: i64, played: &PlayedDef) -> Option<Cue> {
    (!played.track.is_empty() || !played.any.is_empty()).then(|| Cue::Sound(id, played.track.is_empty(), played.same_speed))
}

/// Whether a part under these toggles is hidden: one of them is off.
fn hidden(toggles: &[ToggleDef], off: &HashSet<i64>, part: usize) -> bool {
    toggles.iter().any(|t| off.contains(&t.id) && t.parts.contains(&part))
}

impl MapProps {
    /// Everything as at a match's start again (another map, a new game).
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn off(&self) -> &HashSet<i64> {
        &self.off
    }

    /// One frame at the map's clock `now` (seconds of match time: the game's delays run in real time, cut by the
    /// fast-forward's speed).
    pub fn update(&mut self, logic: &LogicState, now: f32) -> Vec<Cue> {
        let toggles = &logic.def.toggles;
        let mut cues = Vec::new();
        if logic.cues.len() < self.seen {
            self.reset();
        }
        let before = self.off.clone();
        let fresh = !std::mem::replace(&mut self.started, true);
        if fresh {
            self.off = toggles.iter().filter(|t| !t.on).map(|t| t.id).collect();
        }
        for (action, caught) in &logic.cues[self.seen..] {
            match action {
                Action::Show { delay, .. } => self.pending.push((if *caught { now } else { now + delay }, action.clone())),
                Action::Effect { delay, .. } if !caught => self.pending.push((now + delay, action.clone())),
                Action::Sound { id, played, .. } if !caught => cues.extend(sound(*id, played)),
                _ => {}
            }
        }
        self.seen = logic.cues.len();
        let off = &mut self.off;
        self.pending.retain(|(at, action)| {
            if now < *at {
                return true;
            }
            match action {
                Action::Show { ids, on: true, .. } => ids.iter().for_each(|i| { off.remove(i); }),
                Action::Show { ids, .. } => off.extend(ids),
                Action::Effect { ids, .. } => cues.extend(ids.iter().map(|&i| Cue::Effect(i))),
                _ => {}
            }
            false
        });
        if fresh || self.off != before {
            let parts: std::collections::BTreeSet<usize> = toggles.iter().flat_map(|t| t.parts.iter().copied()).collect();
            let changed = |&p: &usize| fresh || hidden(toggles, &before, p) != hidden(toggles, &self.off, p);
            let parts = parts.into_iter().filter(changed).map(|p| Cue::Part(p, hidden(toggles, &self.off, p)));
            // (Before the effects: one can be under an object that has just come on.)
            cues.splice(0..0, std::iter::once(Cue::Off(self.off.clone())).chain(parts));
        }
        cues
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn objects_come_and_go_with_their_events() {
        let toggle = |id, on, parts: &[usize]| ToggleDef { id, on, parts: parts.to_vec() };
        let mut logic = LogicState::default();
        logic.def.toggles = vec![toggle(1, true, &[4, 5]), toggle(2, false, &[5, 6])];
        let mut props = MapProps::default();
        let first = props.update(&logic, 0.0);
        assert_eq!(first, vec![Cue::Off([2].into()), Cue::Part(4, false), Cue::Part(5, true), Cue::Part(6, true)]);
        assert!(props.update(&logic, 0.1).is_empty());
        // An object on after 0.3 s, an effect under it at once after it; a caught-up effect never.
        let effect = Action::Effect { ids: vec![9], delay: 0.0 };
        logic.cues.push((Action::Show { ids: vec![2], on: true, delay: 0.3 }, false));
        logic.cues.push((effect.clone(), true));
        assert!(props.update(&logic, 1.0).is_empty());
        logic.cues.push((effect, false));
        assert_eq!(props.update(&logic, 1.4), vec![Cue::Off([].into()), Cue::Part(5, false), Cue::Part(6, false), Cue::Effect(9)]);
        // A loaded game's events at once, without the delay.
        logic.cues.push((Action::Show { ids: vec![1], on: false, delay: 5.0 }, true));
        assert_eq!(props.update(&logic, 1.5), vec![Cue::Off([1].into()), Cue::Part(4, true), Cue::Part(5, true)]);
        // A new game: all as at the start.
        logic.cues.clear();
        assert_eq!(props.update(&logic, 0.0), first);
    }
}
