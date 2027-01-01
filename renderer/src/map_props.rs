//! What a map's events and tapped props show and sound, beside their animations (map_motion.rs): objects switched on and
//! off (EnableGameObjectAction), scene effects (PlayEffectAction) and sounds (PlaySoundUnityAction, map_clicks.rs).
//! Exported by export_map_mechanics.py (with the game's addresses) as map.json's "toggles" and actions "Show", "Effect"
//! and "Sound". Nothing in the simulation reads any of it.

use crate::game::map_logic::{Action, LogicState, PlayedDef, ToggleDef, TurnDef};
use crate::render3d::Model;
use macroquad::prelude::{Mat4, Quat, Vec3, Vertex};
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
    /// The shader property of the parts at the paths (and under them) is this now.
    Shade(String, Vec<String>, bool, f32),
    /// map_sounds.json's list for this id, one of it at random with `true`; `.2`: its delays aren't cut short by fast-forward.
    Sound(i64, bool, bool),
}

/// A tapped prop that turns (Hedge's statue, High Finance's crane), VERIFIED-DECOMP 58.2 RotateObjectOnClick: each tap (OnActivate
/// @0x1805272d0) adds `angle` and starts again from where it is; Process (@0x180527360) sets its rotation to
/// Slerp(from, AngleAxis(angle, axis), curve(time * speed)).
struct Turning {
    id: i64,
    angle: f32,
    time: f32,
    from: Quat,
    now: Quat,
    /// Its parts and their outlines (index, whether an outline): how they stand.
    parts: Vec<(usize, bool, Vec<(Vec3, Vec3)>)>,
}

#[derive(Default)]
pub struct Turns(Vec<Turning>);

impl Turns {
    pub fn tap(&mut self, id: i64, def: &TurnDef, model: &Model) {
        let i = self.0.iter().position(|t| t.id == id).unwrap_or_else(|| {
            let home = Quat::from_array(def.rot);
            let stand = |v: &[Vertex]| v.iter().map(|v| (v.position, v.normal.truncate())).collect();
            let on = model.subtree_parts(&def.path);
            let hulls = model.hulls.iter().enumerate().filter(|(_, h)| on.contains(&h.0)).map(|(i, h)| (i, true, stand(&h.1.vertices)));
            let parts = on.iter().map(|&i| (i, false, stand(&model.parts[i].vertices))).chain(hulls).collect();
            self.0.push(Turning { id, angle: 0.0, time: 0.0, from: home, now: home, parts });
            self.0.len() - 1
        });
        let t = &mut self.0[i];
        (t.angle, t.time, t.from) = (t.angle + def.angle, 0.0, t.now);
    }

    /// `def`: a handler's TurnDef.
    pub fn update<'a>(&mut self, def: impl Fn(i64) -> Option<&'a TurnDef>, model: &mut Model, dt: f32) {
        for t in &mut self.0 {
            let Some(d) = def(t.id) else { continue };
            t.time += dt * d.speed;
            t.now = turned(d, t.from, t.angle, t.time);
            let (flip, at) = (Mat4::from_scale(Vec3::new(1.0, 1.0, -1.0)), Vec3::from_array(d.pivot));
            let m = flip * Mat4::from_translation(at) * Mat4::from_quat(t.now * Quat::from_array(d.rot).inverse()) * Mat4::from_translation(-at) * flip;
            for (i, hull, stand) in &t.parts {
                let vertices = if *hull { &mut model.hulls[*i].1.vertices } else { &mut model.parts[*i].vertices };
                for (v, (p, n)) in vertices.iter_mut().zip(stand) {
                    v.position = m.transform_point3(*p);
                    v.normal = m.transform_vector3(*n).extend(v.normal.w);
                }
            }
        }
    }

    /// A new game on the same map: as they stood.
    pub fn reset(&mut self, model: Option<&mut Model>) {
        let Some(model) = model.filter(|_| !self.0.is_empty()) else { return self.0.clear() };
        for (i, hull, stand) in self.0.drain(..).flat_map(|t| t.parts) {
            let vertices = if hull { &mut model.hulls[i].1.vertices } else { &mut model.parts[i].vertices };
            for (v, (p, n)) in vertices.iter_mut().zip(stand) {
                (v.position, v.normal) = (p, n.extend(v.normal.w));
            }
        }
    }
}

/// Where RotateObjectOnClick has it `time` (seconds x speed) after the tap.
fn turned(d: &TurnDef, from: Quat, angle: f32, time: f32) -> Quat {
    let to = Quat::from_axis_angle(Vec3::from_array(d.axis).normalize_or(Vec3::Y), angle.to_radians());
    from.slerp(to, crate::particles::eval_keys(&d.curve, time).clamp(0.0, 1.0))
}

#[derive(Default)]
pub struct MapProps {
    /// How many of `LogicState::cues` have been taken.
    seen: usize,
    off: HashSet<i64>,
    /// EnableGameObjectActions and PlayEffectActions waiting for their delay: (when, action).
    pending: Vec<(f32, Action)>,
    /// AdjustShaderActions, from when.
    shades: Vec<(f32, Action)>,
    started: bool,
}

/// A sound a tap or an event plays.
pub fn sound(id: i64, played: &PlayedDef) -> Option<Cue> {
    (!played.track.is_empty() || !played.any.is_empty()).then(|| Cue::Sound(id, played.track.is_empty(), played.same_speed))
}

/// An AdjustShaderAction `t` seconds after it began.
fn shade(a: &Action, t: f32) -> Option<Cue> {
    let Action::Shade { prop, paths, under, time } = a else { return None };
    Some(Cue::Shade(prop.clone(), paths.clone(), *under, if *time > 0.0 { (t / time).clamp(0.0, 1.0) } else if t > 0.0 { 1.0 } else { 0.0 }))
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
            // (The map's model is kept from game to game.)
            cues.extend(logic.def.events.iter().flat_map(|e| &e.actions).filter_map(|a| shade(a, 0.0)));
        }
        for (action, caught) in &logic.cues[self.seen..] {
            match action {
                Action::Show { delay, .. } => self.pending.push((if *caught { now } else { now + delay }, action.clone())),
                Action::Shade { .. } => self.shades.push((if *caught { f32::MIN } else { now }, action.clone())),
                Action::Effect { delay, .. } if !caught => self.pending.push((now + delay, action.clone())),
                Action::Sound { id, played, .. } if !caught => cues.extend(sound(*id, played)),
                _ => {}
            }
        }
        self.seen = logic.cues.len();
        cues.extend(self.shades.iter().filter_map(|(from, a)| shade(a, now - from)));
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

    /// Adora's Temple goes dark over 2 s, at once in a loaded game.
    #[test]
    fn a_shader_property_fades_in() {
        let fade = Action::Shade { prop: "_Lerp".into(), paths: vec!["Map/Temple".into()], under: true, time: 2.0 };
        let cue = |v| Cue::Shade("_Lerp".into(), vec!["Map/Temple".into()], true, v);
        let (mut logic, mut props) = (LogicState::default(), MapProps::default());
        props.update(&logic, 1.0);
        logic.cues.push((fade.clone(), false));
        assert_eq!(props.update(&logic, 10.0), vec![cue(0.0)]);
        assert_eq!(props.update(&logic, 11.0), vec![cue(0.5)]);
        assert_eq!(props.update(&logic, 15.0), vec![cue(1.0)]);
        let mut props = MapProps::default();
        logic.cues[0].1 = true;
        assert_eq!(props.update(&logic, 0.0)[1..], [cue(1.0)]);
    }

    /// High Finance's crane: a quarter turn a tap, from where it is.
    #[test]
    fn a_tapped_prop_turns_on() {
        let d = TurnDef { rot: [0.0, 0.0, 0.0, 1.0], axis: [0.0, 1.0, 0.0], angle: 90.0, speed: 0.7, curve: vec![[0.0, 0.0, 0.0, 0.0], [1.0, 1.0, 2.0, 2.0]], ..Default::default() };
        let yaw = |q: Quat| q.to_axis_angle().1.to_degrees();
        let first = turned(&d, Quat::IDENTITY, 90.0, 5.0);
        assert!((yaw(first) - 90.0).abs() < 0.1 && yaw(turned(&d, Quat::IDENTITY, 90.0, 0.0)) < 0.1);
        assert!((10.0..45.0).contains(&yaw(turned(&d, Quat::IDENTITY, 90.0, 0.5))), "slow at first");
        assert!((yaw(turned(&d, first, 180.0, 5.0)) - 180.0).abs() < 0.1);
    }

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
