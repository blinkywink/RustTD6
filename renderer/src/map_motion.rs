//! Map props' idle animation (tools/assets/export_map_motion.py's motion.json): each scene
//! Animator's / PlayableAnimatorSimple's clip from the start, moving the map model's own parts.
//! Rigid parts follow their node (world now x rest inverse); skinned parts (trees, bushes) are
//! re-skinned from their bones. Same evaluation as the home world (home_world.rs). A rig nested in
//! another's subtree ("within") hangs from that rig's animated node.
//!
//! Driver: a rig with a "controller" (an Animator whose AnimatorController has more than one
//! state) runs its layer-0 state machine: Animator.SetTrigger from PlayAnimationAction (map events,
//! `LogicState::anims`) and PlayAnimationOnClick (`MapClicks::anims`) sets a trigger parameter;
//! each frame the any-state transitions, then the current state's, are checked in order (all
//! conditions true; with an exit time, the state's normalized time crossing it), the first that
//! holds is taken and consumes its triggers, cross-fading linearly over its duration (seconds, or
//! of the source state's length when not fixed); the destination starts at its offset. A state
//! plays its clip at its speed, looping or holding the last frame. Unity Animator semantics;
//! every exported state writes defaults, so a node its clip doesn't bind takes its rest pose.
//!
//! Besides transforms, a clip's GameObject m_IsActive (5) and Renderer m_Enabled (6) curves hide
//! the model parts at a node (m_IsActive: its whole subtree), and its material curves (7) set a
//! translated shader's property or, for a plain part, its tint (_Color / _BaseColor / a
//! SpriteRenderer's m_Color: the vertex colour); unbound, the scene's own value (write defaults).
//! A cross-fade blends them as floats; a toggle is on above 0.5.
//!
//! A rig with "sold" is inactive in the scene (a removeable's PlayAnimationOnRemoveableSold
//! animationPrefab: Cracked's pickaxe worker): still and hidden (render3d's "inactive" parts) until
//! `play_sold` places its root and starts its clip from 0; `stop_sold` hides it again.
use crate::frontend::home_world::{sample, skin_position, Channels, SkinData, SkinVertex};
use crate::render3d::Model;
use macroquad::prelude::*;
use std::path::Path;

struct Skin { hull: Option<Hull>, mesh: usize, vertices: Vec<SkinVertex>, bones: Vec<usize>, binds: Vec<Mat4>, matrices: Vec<Mat4> }
struct Clip {
    data: SkinData,
    parent: Mat4,
    worlds: Vec<Mat4>,
    inverse_rest: Vec<Mat4>,
    /// Per node: its rigid parts with their rest vertices.
    rigid: Vec<Vec<(usize, Vec<Vec3>)>>,
    skins: Vec<Skin>,
    speed: f32,
    phase: f32,
    driver: Option<Driver>,
    /// The Animator of an enclosing rig (its index) that binds nodes of this one.
    outer: Option<(usize, Driver)>,
    /// Per node: the model parts at its path, when the rig has toggle curves (else empty).
    shown: Vec<Vec<usize>>,
    /// Per node: active in hierarchy this frame (nested rigs inherit their enclosing node's).
    active: Vec<bool>,
    /// The parts this rig hid last frame.
    hid: Vec<usize>,
    /// The boss scenes' scripts moving a node (boss_world.rs): (node, script).
    scripts: Vec<(usize, Script)>,
    /// ScrollTexture on a map's node: (its parts, script, where it is).
    scrolls: Vec<(Vec<usize>, Script, f32)>,
    /// Outlines of rigid parts: (hull, its part, node, rest normals).
    rigid_hulls: Vec<(usize, usize, usize, Vec<Vec3>)>,
    /// Material curves: (node, property, component, the parts' scene values).
    mats: Vec<(usize, String, i32, Vec<MatTarget>)>,
    /// What each of `mats` is now (None: the scene's own).
    mat_values: Vec<Option<f32>>,
    /// A sold rig: its root's scene path and its parent in the root's space.
    sold: Option<(String, Mat4)>,
    /// A sold rig playing: the clock it started at.
    started: Option<f32>,
}
/// world.json's scripts (tools/assets/export_boss_worlds.py): "spin" CustomRotationSimple.Update
/// (@0x18051cab0), "turn" CustomRotationAnimator (@0x180522600), "move" CustomMoveAnimator
/// (@0x18051c2a0); "scroll" is boss_world.rs's.
#[derive(serde::Deserialize, Clone)]
pub struct Script {
    pub kind: String, pub path: String,
    #[serde(default)] pub speed: f32,
    #[serde(default)] pub axis: [f32; 3],
    #[serde(default)] pub range: [f32; 2],
    #[serde(default)] curve: Vec<[f32; 4]>,
    #[serde(default)] duration: f32,
    #[serde(default, rename = "loop")] looped: bool,
    #[serde(default)] rotations: f32,
    #[serde(default)] angle: f32,
    #[serde(default)] start: [f32; 3],
    #[serde(default)] end: [f32; 3],
    /// (Maps, export_map_motion.py.) Turned in the world's coordinates, not its parent's.
    #[serde(default)] world: bool,
    /// Awake: a random angle up to this on top, a random speed in this range.
    #[serde(default)] angle_range: f32,
    #[serde(default)] speed_range: Option<[f32; 2]>,
    #[serde(default)] node: usize,
    /// "scroll" on a map: down rather than across, flipped across, flipped down.
    #[serde(default)] scroll: Option<[u8; 3]>,
}
impl Script {
    /// Its random numbers drawn (the display's own, never the simulation's), as at Awake; none for picture comparisons.
    fn started(mut self) -> Self {
        if std::env::var_os("RRBTD6_VISUAL_START").is_none() {
            if self.angle_range > 0.0 { self.angle += macroquad::rand::gen_range(0.0, self.angle_range).floor(); }
            if let Some([lo, hi]) = self.speed_range { self.speed = macroquad::rand::gen_range(lo, hi); }
        }
        self
    }
    /// The node's local transform `time` seconds in; `parent` turns world coordinates into its own.
    fn apply(&self, local: Mat4, home: Vec3, parent: Mat4, time: f32) -> Mat4 {
        let (scale, r, p) = local.to_scale_rotation_translation();
        if self.kind == "scale" {
            let e = time * self.speed / self.duration.max(1e-6);
            let v = crate::particles::eval_keys(&self.curve, if self.looped { e.rem_euclid(1.0) } else { e.min(1.0) });
            return Mat4::from_scale_rotation_translation(Vec3::splat(v), r, p);
        }
        let (turn, place) = self.pose(home, time);
        let turn = turn.map(|t| if self.world { parent.to_scale_rotation_translation().1.inverse() * t } else { t });
        Mat4::from_scale_rotation_translation(scale, turn.unwrap_or(r), place.unwrap_or(p))
    }
    /// The node's local rotation or position `time` seconds in.
    fn pose(&self, home: Vec3, time: f32) -> (Option<Quat>, Option<Vec3>) {
        let axis = Vec3::from_array(self.axis).normalize_or(Vec3::Y);
        if self.kind == "spin" {
            return (Some(Quat::from_axis_angle(axis, (time * self.speed * 360.0 + self.angle).rem_euclid(360.0).to_radians())), None);
        }
        let e = time * self.speed / self.duration.max(1e-6);
        let v = crate::particles::eval_keys(&self.curve, if self.looped { e.rem_euclid(1.0) } else { e.min(1.0) });
        match self.kind.as_str() {
            "turn" => (Some(Quat::from_axis_angle(axis, (v * self.rotations * 360.0 + self.angle).to_radians())), None),
            "move" => (None, Some(home + Vec3::from_array(self.start).lerp(Vec3::from_array(self.end), v.clamp(0.0, 1.0)))),
            _ => (None, None),
        }
    }
}
/// A material curve's part with its scene value: a translated shader's property, or a plain
/// part's vertex colour component (per vertex).
/// or a Gradient_3Color part's ramp.
enum MatTarget { Fx(usize, f32), Vertex(usize, Vec<u8>), Grad(usize, f32) }

/// The component of a Gradient_3Color ramp a material curve sets.
fn grad_value<'a>(g: &'a mut crate::render3d::Grad, prop: &str, comp: i32) -> Option<&'a mut f32> {
    let c = usize::try_from(comp).ok().filter(|c| *c < 4);
    match (prop, c) {
        ("_ColorBot", Some(c)) => Some(&mut g.bot.as_mut()[c]),
        ("_ColorMid", Some(c)) => Some(&mut g.mid.as_mut()[c]),
        ("_ColorTop", Some(c)) => Some(&mut g.top.as_mut()[c]),
        ("_Middle", None) => Some(&mut g.middle),
        _ => None,
    }
}
/// A skinned part's outline (render3d hulls): its rest normals, to turn with the bones.
struct Hull { index: usize, normals: Vec<Vec3>, inverse_rest: Vec<Mat4> }

/// The value of a generic channel (attribute 5 / 6, or 7 with `prop` / `comp`) among `channels`.
fn generic(channels: &[Channels], attribute: u32, prop: Option<&str>, comp: i32, time: f32) -> Option<f32> {
    channels.iter().find(|c| c.attribute == attribute && c.prop.as_deref() == prop && (attribute != 7 || c.comp == comp))
        .and_then(|c| c.curves.first()).and_then(|k| sample(k, time))
}
pub struct MapMotion { clips: Vec<Clip>, last_time: f32 }

#[derive(serde::Deserialize)]
struct TransitionData {
    to: usize,
    exit: Option<f32>,
    duration: f32,
    fixed: bool,
    #[serde(default)]
    offset: f32,
    #[serde(rename = "self", default = "yes")]
    to_self: bool,
    /// [parameter, mode (1 If, 2 IfNot, 3 Greater, 4 Less, 6 Equals, 7 NotEqual), threshold].
    conditions: Vec<(String, u32, f32)>,
}
fn yes() -> bool { true }
#[derive(serde::Deserialize)]
struct StateData { name: String, clip: Option<usize>, speed: f32, transitions: Vec<TransitionData> }
#[derive(serde::Deserialize)]
struct ControllerClip {
    start: f32,
    stop: f32,
    looped: bool,
    nodes: Vec<(usize, Vec<Channels>)>,
    /// The clip's sound events (export_map_motion.py sounds_of).
    #[serde(default)]
    sounds: Vec<ClipSound>,
}
/// (time s, clip names: one at random, volume, chanceToPlay, groupLimit).
#[derive(serde::Deserialize, Clone, Debug)]
pub struct ClipSound(pub f32, pub Vec<String>, pub f32, pub f32, pub i32);
#[derive(serde::Deserialize)]
struct ControllerData {
    default: usize,
    /// [name, type (1 float, 3 int, 4 bool, 9 trigger), default].
    params: Vec<(String, u32, f32)>,
    states: Vec<StateData>,
    any: Vec<TransitionData>,
    clips: Vec<ControllerClip>,
    /// The override layers over this one (weight 1), the topmost last: what their state's clip binds is theirs.
    #[serde(default)]
    layers: Vec<ControllerData>,
}
/// motion.json entries' "controller" (next to the SkinData fields).
#[derive(serde::Deserialize)]
struct EntryController { #[serde(default)] controller: Option<ControllerData>, #[serde(default)] sold: Option<SoldData>, #[serde(default)] scripts: Vec<Script>, #[serde(default)] outer: Option<OuterData> }
#[derive(serde::Deserialize)]
struct OuterData { rig: usize, controller: ControllerData }
#[derive(serde::Deserialize)]
struct SoldData { path: String, below: [f32; 16] }

/// A node's position, rotation and scale.
type Rest = ([f32; 3], [f32; 4], [f32; 3]);

struct Driver {
    data: ControllerData,
    /// Per clip, per rig node: the channels it binds.
    channels: Vec<Vec<Vec<Channels>>>,
    params: Vec<f32>,
    state: usize,
    /// Seconds in the state (before its speed).
    time: f32,
    /// A cross-fade: (from state, its time, seconds elapsed, seconds long).
    fade: Option<(usize, f32, f32, f32)>,
    layers: Vec<Driver>,
    /// Sound events passed since `MapMotion::take_sounds`.
    heard: Vec<ClipSound>,
}

impl Driver {
    fn new(mut data: ControllerData, nodes: usize) -> Option<Self> {
        if data.default >= data.states.len() {
            return None;
        }
        let layers = std::mem::take(&mut data.layers).into_iter().filter_map(|l| Driver::new(l, nodes)).collect();
        let channels = data.clips.iter().map(|c| {
            let mut per: Vec<Vec<Channels>> = (0..nodes).map(|_| Vec::new()).collect();
            for (i, chs) in &c.nodes {
                if let Some(slot) = per.get_mut(*i) {
                    slot.extend(chs.iter().map(|x| Channels { attribute: x.attribute, curves: x.curves.clone(), prop: x.prop.clone(), comp: x.comp }));
                }
            }
            per
        }).collect();
        let params = data.params.iter().map(|p| p.2).collect();
        Some(Driver { state: data.default, time: 0.0, fade: None, params, channels, layers, data, heard: Vec::new() })
    }

    /// Back in its default state, its parameters at their defaults.
    fn reset(&mut self) {
        self.state = self.data.default;
        self.time = 0.0;
        self.fade = None;
        self.heard.clear();
        self.params = self.data.params.iter().map(|p| p.2).collect();
        self.layers.iter_mut().for_each(Driver::reset);
    }

    /// In the state the same controller has on its own rig.
    fn follow(&mut self, own: &Driver) {
        (self.state, self.time, self.fade) = (own.state, own.time, own.fade);
        self.layers.iter_mut().zip(&own.layers).for_each(|(l, o)| l.follow(o));
    }

    /// The channels any of its clips binds on node `i`, its layers' too.
    fn bound(&self, i: usize) -> Vec<&Channels> {
        self.channels.iter().filter_map(|c| c.get(i)).flatten().chain(self.layers.iter().flat_map(|l| l.bound(i))).collect()
    }

    fn length(&self, state: usize) -> f32 {
        self.data.states[state].clip.and_then(|c| self.data.clips.get(c)).map_or(0.0, |c| (c.stop - c.start).max(0.0))
    }

    /// The state's normalized time after `time` seconds in it.
    fn normalized(&self, state: usize, time: f32) -> f32 {
        let len = self.length(state);
        if len <= 0.0 { if time > 0.0 { 1.0 } else { 0.0 } } else { time * self.data.states[state].speed / len }
    }

    /// Animator.SetTrigger: a trigger parameter of that name is set (others: nothing).
    fn set_trigger(&mut self, name: &str) {
        for (i, p) in self.data.params.iter().enumerate() {
            if p.0 == name && p.1 == 9 {
                self.params[i] = 1.0;
            }
        }
        self.layers.iter_mut().for_each(|l| l.set_trigger(name));
    }

    fn holds(&self, t: &TransitionData, before: f32, now: f32) -> bool {
        if t.exit.is_none() && t.conditions.is_empty() {
            return false;
        }
        if let Some(exit) = t.exit {
            // Exit time >= 1: once reached; below 1: each loop as it passes (not on entering).
            let crossed = if exit >= 1.0 { now >= exit } else { now >= exit && (now - exit).floor() != (before - exit).floor() };
            if !crossed {
                return false;
            }
        }
        t.conditions.iter().all(|(name, mode, value)| {
            let Some(i) = self.data.params.iter().position(|p| &p.0 == name) else { return false };
            let v = self.params[i];
            match mode {
                1 => v != 0.0,
                2 => v == 0.0,
                3 => v > *value,
                4 => v < *value,
                6 => v == *value,
                7 => v != *value,
                _ => false,
            }
        })
    }

    fn take(&mut self, any: bool, k: usize) {
        let (to, duration, fixed, offset, used) = {
            let t = if any { &self.data.any[k] } else { &self.data.states[self.state].transitions[k] };
            (t.to, t.duration, t.fixed, t.offset, t.conditions.iter().map(|c| c.0.clone()).collect::<Vec<_>>())
        };
        for name in used {
            for (i, p) in self.data.params.iter().enumerate() {
                if p.0 == name && p.1 == 9 {
                    self.params[i] = 0.0;
                }
            }
        }
        let seconds = if fixed { duration } else { duration * self.length(self.state) };
        self.fade = (seconds > 0.0).then_some((self.state, self.time, 0.0, seconds));
        let speed = self.data.states[to].speed;
        self.time = if speed != 0.0 { offset * self.length(to) / speed } else { 0.0 };
        self.state = to;
    }

    fn advance(&mut self, dt: f32) {
        self.layers.iter_mut().for_each(|l| l.advance(dt));
        // The clips' events: both sides of a cross-fade play.
        self.hear(self.state, self.time, dt);
        if let Some((from, time, ..)) = self.fade { self.hear(from, time, dt); }
        let before = self.normalized(self.state, self.time);
        self.time += dt;
        if let Some(f) = &mut self.fade {
            f.1 += dt;
            f.2 += dt;
            if f.2 >= f.3 {
                self.fade = None;
            }
            return; // (no new transition mid cross-fade)
        }
        let now = self.normalized(self.state, self.time);
        let states = self.data.states.len();
        if let Some(k) = (0..self.data.any.len()).find(|&k| {
            let t = &self.data.any[k];
            t.to < states && (t.to_self || t.to != self.state) && self.holds(t, before, now)
        }) {
            self.take(true, k);
        } else if let Some(k) = (0..self.data.states[self.state].transitions.len()).find(|&k| {
            let t = &self.data.states[self.state].transitions[k];
            t.to < states && self.holds(t, before, now)
        }) {
            self.take(false, k);
        }
    }

    /// The sound events of `state`'s clip from `time` to `time + dt` seconds in the state (the start in, the end out:
    /// one at 0 plays on the first step).
    fn hear(&mut self, state: usize, time: f32, dt: f32) {
        let st = &self.data.states[state];
        let Some(clip) = st.clip.and_then(|c| self.data.clips.get(c)) else { return };
        let duration = (clip.stop - clip.start).max(0.0001);
        let (a, b) = (time * st.speed - clip.start, (time + dt) * st.speed - clip.start);
        for s in &clip.sounds {
            let passed = if clip.looped {
                ((b - s.0) / duration).ceil() > ((a - s.0) / duration).ceil() && b > s.0
            } else {
                // (One on the last frame: reached, the clip stays there.)
                a <= s.0 && (b > s.0 || (b >= duration && s.0 >= duration && a < duration))
            };
            if passed { self.heard.push(s.clone()); }
        }
    }

    /// The clip time of `state` after `time` seconds, and its channels.
    fn clip_at(&self, state: usize, time: f32) -> Option<(usize, f32)> {
        let st = &self.data.states[state];
        let c = st.clip?;
        let clip = self.data.clips.get(c)?;
        let duration = (clip.stop - clip.start).max(0.0001);
        let elapsed = (time * st.speed).max(0.0);
        Some((c, clip.start + if clip.looped { elapsed.rem_euclid(duration) } else { elapsed.min(duration) }))
    }

    /// A generic channel of node `i` now; a cross-fade blends it with the source state's (a side
    /// that doesn't bind it takes `default`).
    fn generic(&self, i: usize, attribute: u32, prop: Option<&str>, comp: i32, default: Option<f32>) -> Option<f32> {
        if let Some(over) = self.layers.iter().rev().find_map(|l| l.generic(i, attribute, prop, comp, None)) {
            return Some(over);
        }
        let at = |state: usize, time: f32| self.clip_at(state, time).and_then(|(c, t)| generic(&self.channels[c][i], attribute, prop, comp, t));
        let now = at(self.state, self.time);
        let Some((from, time, elapsed, seconds)) = self.fade else { return now };
        let w = (elapsed / seconds).clamp(0.0, 1.0);
        match (at(from, time).or(default), now.or(default)) {
            (Some(a), Some(b)) => Some(a + (b - a) * w),
            (a, b) => b.or(a),
        }
    }

    fn local(&self, rest: Rest, i: usize) -> (Vec3, Quat, Vec3) {
        let (mut p, mut r, mut s) = self.pose(rest, i);
        // (A layer that binds nothing of this node leaves it as it is.)
        for l in self.layers.iter().filter(|l| l.channels.iter().any(|c| c[i].iter().any(|ch| ch.attribute <= 4))) {
            (p, r, s) = l.pose((p.to_array(), r.to_array(), s.to_array()), i);
        }
        (p, r, s)
    }

    /// Node `i` in this layer's state, over `rest` (position, rotation, scale).
    fn pose(&self, rest: Rest, i: usize) -> (Vec3, Quat, Vec3) {
        let pose = |state: usize, time: f32| -> (Vec3, Quat, Vec3) {
            match self.clip_at(state, time) {
                Some((c, t)) => trs(rest, &self.channels[c][i], t),
                None => trs(rest, &[], 0.0),
            }
        };
        let (mut p, mut r, mut s) = pose(self.state, self.time);
        if let Some((from, time, elapsed, seconds)) = self.fade {
            let w = (elapsed / seconds).clamp(0.0, 1.0);
            let (p0, r0, s0) = pose(from, time);
            p = p0.lerp(p, w);
            r = r0.slerp(r, w);
            s = s0.lerp(s, w);
        }
        (p, r, s)
    }
}

/// home_world::local_pose's transform from `channels` instead of the node's own (none bound: its rest).
fn trs((mut position, mut rotation, mut scale): Rest, channels: &[Channels], time: f32) -> (Vec3, Quat, Vec3) {
    for ch in channels {
        match ch.attribute {
            1 => for (v, c) in position.iter_mut().zip(&ch.curves) { if let Some(x) = sample(c, time) { *v = x; } },
            2 => for (v, c) in rotation.iter_mut().zip(&ch.curves) { if let Some(x) = sample(c, time) { *v = x; } },
            3 => for (v, c) in scale.iter_mut().zip(&ch.curves) { if let Some(x) = sample(c, time) { *v = x; } },
            4 => {
                let mut e = [0.0; 3];
                for (v, c) in e.iter_mut().zip(&ch.curves) { *v = sample(c, time).unwrap_or(0.0).to_radians(); }
                rotation = Quat::from_euler(EulerRot::YXZ, e[1], e[0], e[2]).to_array();
            }
            _ => {}
        }
    }
    (Vec3::from_array(position), Quat::from_array(rotation).normalize(), Vec3::from_array(scale))
}

/// The model's parts of a rig's node: those at its path, its own ones among them when others share it.
fn parts_of(model: &Model, node: &crate::frontend::home_world::RigidNodeData) -> Vec<usize> {
    let all = model.parts_at_path(&node.path);
    match &node.slots {
        Some(s) => s.iter().filter_map(|&i| all.get(i).copied()).collect(),
        None => all,
    }
}

impl Clip {
    /// `MapMotion::add_script` at node `i`.
    fn add_script(&mut self, i: usize, script: Script) {
        let attributes: &[u32] = match script.kind.as_str() { "move" => &[1], "scale" => &[3], _ => &[2, 4] };
        let bound = |chs: &[Channels]| chs.iter().any(|ch| attributes.contains(&ch.attribute));
        if !bound(&self.data.rig.nodes[i].channels) && !self.driver.as_ref().is_some_and(|d| d.bound(i).into_iter().any(|ch| bound(std::slice::from_ref(ch)))) {
            self.scripts.push((i, script));
        }
    }
}

impl MapMotion {
    /// Loads a map's moving parts (motion.json) and their animation controllers.
    pub fn load(dir: &Path, model: &Model) -> Option<Self> {
        let text = crate::packed::read_to_string(&dir.join("motion.json")).ok()?;
        let entries: Vec<SkinData> = serde_json::from_str(&text).ok()?;
        let (mut controllers, mut solds, mut scripts, mut outers) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for e in serde_json::from_str::<Vec<EntryController>>(&text).unwrap_or_default() {
            controllers.push(e.controller);
            solds.push(e.sold);
            scripts.push(e.scripts);
            outers.push(e.outer);
        }
        outers.resize_with(entries.len(), || None);
        controllers.resize_with(entries.len(), || None);
        solds.resize_with(entries.len(), || None);
        let mut skinned = std::collections::HashSet::new();
        let mut clips = Vec::new();
        let switches = entries.iter().any(|e| e.rig.nodes.iter().any(|n| n.inactive));
        for (((data, controller), sold), outer) in entries.into_iter().zip(controllers).zip(solds).zip(outers) {
            let mut slots = std::collections::HashMap::<String, usize>::new();
            let mut skins = Vec::new();
            for part in &data.parts {
                let candidates = model.parts_at_path(&part.path);
                let slot = slots.entry(part.path.clone()).or_default();
                let mesh = candidates.get(part.slot.unwrap_or(*slot)).copied();
                *slot += 1;
                let Some(mesh) = mesh.filter(|&i| model.parts[i].vertices.len() == part.vertices.len()) else { continue };
                // (A renderer may list more bones than its mesh has bind poses, end joints no vertex uses: every pine tree.)
                let used = part.binds.len();
                if part.bones.len() < used || part.bones.iter().any(|&b| b >= data.rig.nodes.len()) { continue; }
                if part.vertices.len() != part.weights.len() || part.vertices.len() != part.indices.len() { continue; }
                if part.weights.iter().zip(&part.indices).any(|(w, i)| w.len() > 4 || w.len() != i.len() || i.iter().any(|&i| i >= used)) { continue; }
                let vertices = part.vertices.iter().zip(&part.weights).zip(&part.indices).map(|((p, w), i)| {
                    let mut weights = [0.0; 4];
                    let mut indices = [0; 4];
                    weights[..w.len()].copy_from_slice(w);
                    indices[..i.len()].copy_from_slice(i);
                    SkinVertex { position: Vec3::from_array(*p), weights, indices }
                }).collect();
                skinned.insert(mesh);
                let rest = |b: usize| Mat4::from_cols_array(&data.rig.nodes[b].rest);
                let hull = model.hulls.iter().position(|h| h.0 == mesh).map(|index| Hull {
                    index, normals: model.hulls[index].1.vertices.iter().map(|v| v.normal.truncate()).collect(),
                    inverse_rest: part.bones[..used].iter().zip(&part.binds).map(|(&b, bind)| (Mat4::from_scale(vec3(1.0, 1.0, -1.0)) * rest(b) * Mat4::from_cols_array(bind)).inverse()).collect(),
                });
                skins.push(Skin { hull, mesh, vertices, bones: part.bones[..used].to_vec(), binds: part.binds.iter().map(Mat4::from_cols_array).collect(),
                    matrices: vec![Mat4::IDENTITY; used] });
            }
            let speed = data.speed_range.map_or(data.rig.speed, |[lo, hi]| macroquad::rand::gen_range(lo, hi));
            let phase = if data.random_start { macroquad::rand::gen_range(0.0, (data.rig.stop - data.rig.start).max(0.0001)) } else { 0.0 };
            // (SimRecorder's `visual_restart` does the same to the real game's: picture comparisons.)
            let (speed, phase) = if std::env::var_os("RRBTD6_VISUAL_START").is_some() { (if data.speed_range.is_some() { 1.0 } else { speed }, 0.0) } else { (speed, phase) };
            let driver = controller.and_then(|c| Driver::new(c, data.rig.nodes.len()));
            let outer = outer.and_then(|o| Some((o.rig, Driver::new(o.controller, data.rig.nodes.len())?)));
            // Every generic channel the rig's clips bind, per node.
            let mut toggles = false;
            let mut mats: Vec<(usize, String, i32, Vec<MatTarget>)> = Vec::new();
            let mut note = |i: usize, ch: &Channels| match (ch.attribute, &ch.prop) {
                (5 | 6, _) => toggles = true,
                (7, Some(p)) if !mats.iter().any(|m| m.0 == i && &m.1 == p && m.2 == ch.comp) => mats.push((i, p.clone(), ch.comp, Vec::new())),
                _ => {}
            };
            for (i, n) in data.rig.nodes.iter().enumerate() {
                n.channels.iter().for_each(|ch| note(i, ch));
                for d in driver.iter().chain(outer.iter().map(|o| &o.1)) {
                    d.bound(i).into_iter().for_each(|ch| note(i, ch));
                }
            }
            for (i, prop, comp, targets) in &mut mats {
                for part in model.parts_at_path(&data.rig.nodes[*i].path) {
                    if let Some(v) = model.grads[part].clone().as_mut().and_then(|g| grad_value(g, prop, *comp)) {
                        targets.push(MatTarget::Grad(part, *v));
                        continue;
                    }
                    let c = (*comp).clamp(0, 3) as usize;
                    if let Some(fx) = &model.fx[part] {
                        if let Some(v) = fx.prop(prop, *comp) {
                            targets.push(MatTarget::Fx(part, v));
                        }
                    } else if model.grads[part].is_none() && matches!(prop.as_str(), "_Color" | "_BaseColor" | "m_Color") && *comp >= 0 {
                        targets.push(MatTarget::Vertex(part, model.parts[part].vertices.iter().map(|v| v.color[c]).collect()));
                    }
                }
            }
            // (A nested rig follows its enclosing node's active too.)
            let shown = if toggles || data.rig.nodes.iter().any(|n| n.inactive) || data.within.is_some() { data.rig.nodes.iter().map(|n| parts_of(model, n)).collect() } else { Vec::new() };
            // (Parts whose object starts inactive are hidden from the start, for a clip to show.)
            let hid = if sold.is_none() && switches {
                let nodes = &data.rig.nodes;
                let below = |i: usize| std::iter::successors(Some(i), |&i| nodes[i].parent).any(|i| nodes[i].inactive);
                shown.iter().enumerate().filter(|(i, _)| data.within.is_some() || below(*i)).flat_map(|(_, p)| p).copied().filter(|&p| model.starts_hidden(p)).collect()
            } else { Vec::new() };
            clips.push(Clip {
                scripts: Vec::new(), scrolls: Vec::new(), rigid_hulls: Vec::new(), shown, mat_values: vec![None; mats.len()], mats, active: vec![true; data.rig.nodes.len()], hid,
                sold: sold.map(|s| (s.path, Mat4::from_cols_array(&s.below))), started: None,
                driver, outer,
                parent: Mat4::from_cols_array(&data.rig.parent),
                worlds: vec![Mat4::IDENTITY; data.rig.nodes.len()],
                inverse_rest: data.rig.nodes.iter().map(|n| Mat4::from_cols_array(&n.rest).inverse()).collect(),
                rigid: Vec::new(), skins, speed, phase, data,
            });
        }
        // Rigid parts: a node's own parts that no clip skins.
        for clip in &mut clips {
            clip.rigid = clip.data.rig.nodes.iter().map(|n| parts_of(model, n).into_iter().filter(|i| !skinned.contains(i))
                .map(|i| (i, model.parts[i].vertices.iter().map(|v| v.position).collect())).collect()).collect();
            clip.rigid_hulls = clip.rigid.iter().enumerate().flat_map(|(n, r)| r.iter().map(move |(p, _)| (*p, n)))
                .filter_map(|(p, n)| model.hulls.iter().position(|h| h.0 == p).map(|h| (h, p, n, model.hulls[h].1.vertices.iter().map(|v| v.normal.truncate()).collect())))
                .collect();
        }
        if std::env::var_os("RRBTD6_TIMING").is_some() {
            eprintln!("map motion: {} clips, {} rigid parts, {} skinned parts", clips.len(),
                clips.iter().flat_map(|c| &c.rigid).map(Vec::len).sum::<usize>(), clips.iter().map(|c| c.skins.len()).sum::<usize>());
        }
        let mut out = Self { clips, last_time: 0.0 };
        for (c, scripts) in out.clips.iter_mut().zip(scripts) {
            for s in scripts.into_iter().filter(|s| s.kind != "scroll" || s.scroll.is_some()) {
                match c.data.rig.nodes.get(s.node) {
                    Some(n) if s.scroll.is_some() => c.scrolls.push((parts_of(model, n), s.clone(), s.range[0])),
                    Some(_) => c.add_script(s.node, s.started()),
                    None => {}
                }
            }
        }
        (!out.clips.is_empty()).then_some(out)
    }

    /// Every driven Animator back in its default state, its parameters at their defaults (a new
    /// game on the same map).
    pub fn reset(&mut self) {
        for d in self.clips.iter_mut().filter_map(|c| c.driver.as_mut()) {
            d.reset();
        }
    }

    /// PlayAnimationOnRemoveableSold.PerformAction: the sold rigs under scene path `path` placed at
    /// Unity world `pos` / `rot` (its root's set_position / set_rotation) and played from 0 at
    /// `time`; their parts shown. False when no rig is there.
    pub fn play_sold(&mut self, model: &mut Model, path: &str, pos: [f32; 3], rot: [f32; 4], time: f32) -> bool {
        let placed = Mat4::from_rotation_translation(Quat::from_array(rot).normalize(), Vec3::from_array(pos));
        let mut any = false;
        for c in &mut self.clips {
            if let Some((root, below)) = &c.sold {
                if root == path {
                    c.parent = placed * *below;
                    c.started = Some(time);
                    any = true;
                }
            }
        }
        for p in model.subtree_parts(path) { model.set_part_hidden(p, false); }
        any
    }

    /// PlayAnimationOnRemoveableSold.Update after clipLength (SetActive(false)), or a new game:
    /// the sold rigs under `path` stop and their parts hide.
    pub fn stop_sold(&mut self, model: &mut Model, path: &str) {
        for c in &mut self.clips {
            if c.sold.as_ref().is_some_and(|(root, _)| root == path) { c.started = None; }
        }
        for p in model.subtree_parts(path) { model.set_part_hidden(p, true); }
    }

    /// Lets the Animator at `path` take the trigger it has before the next: as a match starts, StartMap's and the caught-up events' come in
    /// frames of their own (Polyphemus from round 7 on: its eye opens, then closes; recording popup_2_sale_polyphemus_eye).
    pub fn settle(&mut self, path: &str) {
        for c in self.clips.iter_mut().filter(|c| c.data.rig.nodes.first().is_some_and(|n| n.path == path)) {
            if let Some(d) = &mut c.driver { d.advance(0.0); }
        }
    }

    /// The sound events the Animators passed since the last call.
    pub fn take_sounds(&mut self) -> Vec<ClipSound> {
        let mut out = Vec::new();
        for c in &mut self.clips {
            // (The few map events' animations are heard from the simulation's trigger: game/sounds.rs.)
            let listed = c.data.rig.nodes.first().is_some_and(|n| crate::game::Game::map_anim_listed(&n.path));
            let Some(d) = &mut c.driver else { continue };
            let from = out.len();
            d.layers.iter_mut().for_each(|l| out.append(&mut l.heard));
            out.append(&mut d.heard);
            if listed { out.truncate(from); }
        }
        out
    }

    /// Animator.SetTrigger(`name`) on the Animator at scene path `path` (every rig there).
    pub fn set_trigger(&mut self, path: &str, name: &str) {
        for c in &mut self.clips {
            if let Some(d) = &mut c.driver {
                if c.data.rig.nodes.first().is_some_and(|n| n.path == path) {
                    d.set_trigger(name);
                }
            }
        }
    }

    /// Lets `script` move its node, unless an Animator's clip does the same (it writes later in the
    /// frame, every state's bound values).
    pub fn add_script(&mut self, script: &Script) {
        for c in &mut self.clips {
            let Some(i) = c.data.rig.nodes.iter().position(|n| n.path == script.path) else { continue };
            c.add_script(i, script.clone());
        }
    }

    /// Animator.SetInteger / SetFloat on the driven Animator at `path`.
    pub fn set_param(&mut self, path: &str, name: &str, value: f32) {
        for c in &mut self.clips {
            let Some(d) = c.driver.as_mut().filter(|_| c.data.rig.nodes.first().is_some_and(|n| n.path == path)) else { continue };
            for (i, p) in d.data.params.iter().enumerate() {
                if p.0 == name { d.params[i] = value; }
            }
        }
    }

    /// The node at scene path `path`: its world matrix (Unity) and whether it is active.
    pub fn node(&self, path: &str) -> Option<(Mat4, bool)> {
        self.clips.iter().rev().find_map(|c| {
            let i = c.data.rig.nodes.iter().position(|n| n.path == path)?;
            Some((c.worlds[i], c.active.get(i).copied().unwrap_or(true)))
        })
    }

    /// The node of a scene object by its name and where it rests (an entry of effects/map_<key>.json), the innermost rig's.
    pub fn find(&self, name: &str, rest: Vec3) -> Option<(usize, usize)> {
        self.clips.iter().enumerate().rev().find_map(|(c, clip)| {
            clip.data.rig.nodes.iter().zip(&clip.inverse_rest).position(|(n, r)| {
                n.path.rsplit('/').next() == Some(name) && (r.inverse().w_axis.truncate() - rest).abs().max_element() < 0.05
            }).map(|n| (c, n))
        })
    }

    /// Where that node is now, and whether it is active.
    pub fn at(&self, (c, n): (usize, usize)) -> (Vec3, bool) {
        let clip = &self.clips[c];
        (clip.worlds[n].w_axis.truncate(), clip.active.get(n).copied().unwrap_or(true))
    }

    /// The tap box at `path`: on or off by the clip playing now (BoxCollider.m_Enabled, exported on the rig's first node); None: as in the scene.
    pub fn tappable(&self, path: &str) -> Option<bool> {
        self.clips.iter().find_map(|c| c.driver.as_ref()?.generic(0, 8, Some(path), -1, None)).map(|v| v >= 0.5)
    }

    /// The four channels of `prop` that a clip sets on the renderer at `path` now.
    pub fn colour(&self, path: &str, prop: &str) -> [Option<f32>; 4] {
        let mut out = [None; 4];
        for c in &self.clips {
            for ((i, p, comp, _), v) in c.mats.iter().zip(&c.mat_values) {
                if p == prop && (0..4).contains(comp) && v.is_some() && c.data.rig.nodes[*i].path == path { out[*comp as usize] = *v; }
            }
        }
        out
    }

    /// The state each driven Animator at `path` is in (tests, RRBTD6_AUTOTEST notes).
    pub fn state_of(&self, path: &str) -> Option<&str> {
        self.clips.iter().filter(|c| c.data.rig.nodes.first().is_some_and(|n| n.path == path))
            .find_map(|c| c.driver.as_ref().map(|d| d.data.states[d.state].name.as_str()))
    }

    /// Pose every prop at `time` seconds since the map loaded.
    pub fn update(&mut self, model: &mut Model, time: f32) {
        static DUMP: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
        let dump = DUMP.get_or_init(|| std::env::var("RRBTD6_RIGDUMP").ok()).as_deref();
        let reflection = Mat4::from_scale(vec3(1.0, 1.0, -1.0));
        let dt = (time - self.last_time).max(0.0);
        self.last_time = time;
        for c in 0..self.clips.len() {
            // A nested rig hangs from its enclosing rig's node, posed earlier this frame.
            let within = self.clips[c].data.within.filter(|&[o, n]| o < c && n < self.clips[o].worlds.len());
            let parent = within.map(|[o, n]| self.clips[o].worlds[n]);
            let (before, rest) = self.clips.split_at_mut(c);
            let clip = &mut rest[0];
            // (A sold rig not playing is hidden: nothing to pose.)
            if clip.sold.is_some() && clip.started.is_none() { continue; }
            let parent = parent.unwrap_or(clip.parent);
            for (parts, s, at) in &mut clip.scrolls {
                *at += dt * s.speed;
                if *at > s.range[1] { *at = s.range[0]; }
                let [down, x, y] = s.scroll.unwrap_or_default().map(f32::from);
                for fx in parts.iter().filter_map(|&p| model.fx[p].as_ref()) {
                    for (name, v) in [("_ScrollX", *at * (1.0 - down)), ("_ScrollY", *at * down), ("_FlipX", x), ("_FlipY", y)] { fx.set_prop(name, 0, v); }
                }
            }
            let rig = &clip.data.rig;
            let duration = (rig.stop - rig.start).max(0.0001);
            // (PlayableAnimatorSimple.set_Time(0) at the sale.)
            let elapsed = (time - clip.started.unwrap_or(0.0)) * clip.speed + clip.phase;
            let t = rig.start + if rig.looped { elapsed.rem_euclid(duration) } else { elapsed.min(duration) };
            if let Some(d) = &mut clip.driver {
                d.advance(dt);
            }
            if let Some((o, d)) = &mut clip.outer && let Some(own) = before.get(*o).and_then(|c| c.driver.as_ref()) { d.follow(own); }
            for (i, node) in rig.nodes.iter().enumerate() {
                let rest = (node.position, node.rotation, node.scale);
                let (mut p, mut r, mut s) = match &clip.driver { Some(d) => d.local(rest, i), None => trs(rest, &node.channels, t) };
                // (Where both bind it the enclosing one's holds: Encrypted's green coffin, recording popup_1_sale_encrypted.)
                if let Some((_, o)) = &clip.outer { (p, r, s) = o.local((p.to_array(), r.to_array(), s.to_array()), i); }
                let local = Mat4::from_scale_rotation_translation(s, r, p);
                let above = node.parent.and_then(|p| clip.worlds.get(p).copied()).unwrap_or(parent);
                let local = clip.scripts.iter().filter(|s| s.0 == i).fold(local, |local, (_, s)| s.apply(local, Vec3::from_array(node.position), above, time));
                clip.worlds[i] = above * local;
                if clip.rigid[i].is_empty() { continue; }
                let matrix = reflection * clip.worlds[i] * clip.inverse_rest[i] * reflection;
                for (part, original) in &clip.rigid[i] {
                    for (vertex, p) in model.parts[*part].vertices.iter_mut().zip(original) {
                        vertex.position = matrix.transform_point3(*p);
                    }
                    if let Some(fx) = &model.fx[*part] { fx.moved(clip.worlds[i] * clip.inverse_rest[i]); }
                }
            }
            for (h, part, n, normals) in &clip.rigid_hulls {
                let matrix = reflection * clip.worlds[*n] * clip.inverse_rest[*n] * reflection;
                let posed = &model.parts[*part].vertices;
                for ((v, p), normal) in model.hulls[*h].1.vertices.iter_mut().zip(posed).zip(normals) {
                    v.position = p.position;
                    v.normal = matrix.transform_vector3(*normal).normalize_or_zero().extend(v.normal.w);
                }
            }
            for skin in &mut clip.skins {
                for (i, m) in skin.matrices.iter_mut().enumerate() { *m = reflection * clip.worlds[skin.bones[i]] * skin.binds[i]; }
                for (vertex, source) in model.parts[skin.mesh].vertices.iter_mut().zip(&skin.vertices) {
                    vertex.position = skin_position(source, &skin.matrices);
                }
                if let Some(h) = &skin.hull {
                    let turn: Vec<Mat4> = skin.matrices.iter().zip(&h.inverse_rest).map(|(m, r)| *m * *r).collect();
                    let posed = &model.parts[skin.mesh].vertices;
                    for (((v, p), n), s) in model.hulls[h.index].1.vertices.iter_mut().zip(posed).zip(&h.normals).zip(&skin.vertices) {
                        v.position = p.position;
                        let n: Vec3 = s.indices.iter().zip(&s.weights).map(|(&i, &w)| turn[i].transform_vector3(*n) * w).sum();
                        v.normal = n.normalize_or_zero().extend(v.normal.w);
                    }
                }
            }
            let value = |clip: &Clip, i: usize, attribute: u32, prop: Option<&str>, comp: i32, default: Option<f32>| clip.outer.as_ref().and_then(|o| o.1.generic(i, attribute, prop, comp, None)).or_else(|| match &clip.driver {
                Some(d) => d.generic(i, attribute, prop, comp, default),
                None => generic(&clip.data.rig.nodes[i].channels, attribute, prop, comp, t),
            });
            // GameObject active / Renderer enabled.
            let outer = within.map_or(true, |[o, n]| self.clips[o].active.get(n).copied().unwrap_or(true));
            let clip = &self.clips[c];
            if !clip.shown.is_empty() {
                let mut active = vec![true; clip.shown.len()];
                let mut hide = Vec::new();
                for (i, node) in clip.data.rig.nodes.iter().enumerate() {
                    let up = node.parent.and_then(|p| active.get(p).copied()).unwrap_or(outer);
                    active[i] = up && value(clip, i, 5, None, 0, Some(if node.inactive { 0.0 } else { 1.0 })).map_or(!node.inactive, |v| v > 0.5);
                    if !active[i] || value(clip, i, 6, None, 0, Some(1.0)).is_some_and(|v| v <= 0.5) {
                        hide.extend_from_slice(&clip.shown[i]);
                    }
                }
                let clip = &mut self.clips[c];
                for &p in &clip.hid {
                    if !hide.contains(&p) { model.set_part_hidden(p, false); }
                }
                for &p in &hide { model.set_part_hidden(p, true); }
                clip.hid = hide;
                clip.active = active;
            }
            // Material curves.
            let clip = &self.clips[c];
            let mut now = Vec::with_capacity(clip.mats.len());
            for (i, prop, comp, targets) in &clip.mats {
                let v = value(clip, *i, 7, Some(prop), *comp, None);
                now.push(v);
                for target in targets {
                    match target {
                        MatTarget::Fx(part, scene) => if let Some(fx) = &model.fx[*part] { fx.set_prop(prop, *comp, v.unwrap_or(*scene)); },
                        MatTarget::Grad(part, scene) => if let Some(x) = model.grads[*part].as_mut().and_then(|g| grad_value(g, prop, *comp)) {
                            *x = v.unwrap_or(*scene);
                            if prop == "_Middle" { *x = x.clamp(1e-3, 1.0 - 1e-3); }
                        },
                        MatTarget::Vertex(part, scene) => {
                            let k = (*comp).clamp(0, 3) as usize;
                            for (vertex, s) in model.parts[*part].vertices.iter_mut().zip(scene) {
                                vertex.color[k] = v.map_or(*s, |v| (v.clamp(0.0, 1.0) * 255.0) as u8);
                            }
                        }
                    }
                }
            }
            self.clips[c].mat_values = now;
            // RRBTD6_RIGDUMP=<end of a rig's path>: what it plays, a line a second.
            if let Some(want) = dump && self.clips[c].data.rig.nodes[0].path.ends_with(want) && (time - dt).floor() != time.floor() {
                let clip = &self.clips[c];
                let (state, at) = clip.driver.as_ref().map_or(("", 0.0), |d| (d.data.states[d.state].name.as_str(), d.time));
                eprintln!("rig {want} at {time:.2}: {state} {at:.2}, {} of {} nodes on, colours {:?}", clip.active.iter().filter(|a| **a).count(), clip.active.len(),
                    clip.mats.iter().zip(&clip.mat_values).map(|(m, v)| (m.0, m.1.as_str(), m.2, m.3.len(), *v)).collect::<Vec<_>>());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tr(to: usize, exit: Option<f32>, cond: &[&str]) -> TransitionData {
        TransitionData { to, exit, duration: 0.0, fixed: true, offset: 0.0, to_self: true,
            conditions: cond.iter().map(|c| (c.to_string(), 1, 0.0)).collect() }
    }

    /// Polyphemus' force field: an override layer's clip is over the layer below it, on the same trigger, where it binds something.
    #[test]
    fn an_override_layer_is_over_the_first() {
        let up = |attribute: u32, x: f32| Channels { attribute, curves: vec![vec![[0.0, 0.0, 0.0, 0.0, x]]; 3], prop: (attribute == 7).then(|| "_Alpha".into()), comp: -1 };
        let machine = |chs: Vec<Vec<Channels>>, layers| ControllerData {
            default: 0,
            params: vec![("Close".into(), 9, 0.0)],
            states: (0..2).map(|c| StateData { name: format!("{c}"), clip: Some(c), speed: 1.0, transitions: vec![] }).collect(),
            any: vec![tr(1, None, &["Close"])],
            clips: chs.into_iter().map(|c| ControllerClip { start: 0.0, stop: 0.5, looped: false, nodes: vec![(0, c)], sounds: Vec::new() }).collect(),
            layers,
        };
        let over = machine(vec![vec![up(7, 0.0)], vec![up(7, 0.6), up(1, 9.0)]], vec![]);
        let mut d = Driver::new(machine(vec![vec![up(1, 1.0), up(7, 0.3)], vec![up(1, 2.0)]], vec![over]), 1).unwrap();
        let rest = ([0.0; 3], [0.0, 0.0, 0.0, 1.0], [1.0; 3]);
        let alpha = |d: &Driver| d.generic(0, 7, Some("_Alpha"), -1, None);
        assert_eq!((alpha(&d), d.pose(rest, 0).0.x), (Some(0.0), 1.0));
        d.set_trigger("Close");
        d.advance(0.1);
        assert_eq!((d.state, d.layers[0].state, alpha(&d)), (1, 1, Some(0.6)));
        assert_eq!(d.local(rest, 0).0.x, 9.0);
        d.reset();
        assert_eq!((d.state, d.layers[0].state), (0, 0));
    }

    #[test]
    fn trigger_plays_then_exit_time_returns() {
        // DamButton-like: Idle (looping), Click (1 s) back to Idle at exit time 1; Click from any state.
        let data = ControllerData {
            default: 0,
            params: vec![("ButtonClick".into(), 9, 0.0), ("Other".into(), 9, 0.0)],
            states: vec![
                StateData { name: "Idle".into(), clip: Some(0), speed: 1.0, transitions: vec![] },
                StateData { name: "Click".into(), clip: Some(1), speed: 1.0, transitions: vec![tr(0, Some(1.0), &[])] },
            ],
            any: vec![tr(1, None, &["ButtonClick"])],
            clips: vec![ControllerClip { start: 0.0, stop: 0.5, looped: true, nodes: vec![], sounds: Vec::new() },
                        ControllerClip { start: 0.0, stop: 1.0, looped: false, nodes: vec![], sounds: Vec::new() }],
            layers: vec![],
        };
        let mut d = Driver::new(data, 1).unwrap();
        d.advance(0.1);
        assert_eq!(d.state, 0);
        d.set_trigger("Nope");
        d.set_trigger("ButtonClick");
        d.advance(0.1);
        assert_eq!(d.state, 1, "any-state transition on the trigger");
        assert_eq!(d.params[0], 0.0, "the trigger is consumed");
        d.advance(0.5);
        assert_eq!(d.state, 1);
        d.advance(0.6);
        assert_eq!(d.state, 0, "exit time 1 reached");
    }

    #[test]
    fn clip_events_play_once_when_passed() {
        let s = |t: f32, n: &str| ClipSound(t, vec![n.into()], 1.0, 1.0, 1);
        let clip = |sounds| ControllerClip { start: 0.0, stop: 1.0, looped: false, nodes: vec![], sounds };
        let tr = TransitionData { to: 1, exit: None, duration: 0.0, fixed: true, offset: 0.0, to_self: false, conditions: vec![("Click".into(), 1, 0.0)] };
        let data = ControllerData {
            default: 0,
            params: vec![("Click".into(), 9, 0.0)],
            states: vec![StateData { name: "idle".into(), clip: None, speed: 1.0, transitions: vec![tr] },
                StateData { name: "go".into(), clip: Some(0), speed: 1.0, transitions: vec![] }],
            any: vec![],
            clips: vec![clip(vec![s(0.0, "start"), s(0.5, "half"), s(1.0, "end")])],
            layers: vec![],
        };
        let mut d = Driver::new(data, 1).unwrap();
        d.advance(0.1);
        d.set_trigger("Click");
        d.advance(0.1);
        assert!(d.heard.is_empty());
        let mut got = Vec::new();
        for _ in 0..30 { d.advance(0.1); got.extend(d.heard.drain(..).map(|s| s.1[0].clone())); }
        assert_eq!(got, ["start", "half", "end"]);
    }

    /// On the exported map (RRBTD6_REC_DATA: maps/ and models/): Flooded Valley's secret by taps alone. The buttons under the hatches
    /// take none until their hatch has opened, the sword and the rocket none while they fly.
    #[test]
    #[ignore = "needs an exported map"]
    fn tap_boxes_follow_their_clips() {
        use crate::game::map_logic::{ClickHandlerDef, LogicDef};
        let root = std::env::var("RRBTD6_REC_DATA").unwrap();
        let load = |key: &str| {
            let map: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{root}/maps/{key}/map.json")).unwrap()).unwrap();
            let logic: LogicDef = serde_json::from_value(map["logic"].clone()).unwrap();
            let text = std::fs::read_to_string(format!("{root}/models/map_{key}/motion.json")).unwrap();
            let rigs: Vec<SkinData> = serde_json::from_str(&text).unwrap();
            let controllers: Vec<EntryController> = serde_json::from_str(&text).unwrap();
            let drivers: Vec<(String, Driver)> = rigs.iter().zip(controllers)
                .filter_map(|(r, c)| Some((r.rig.nodes[0].path.clone(), Driver::new(c.controller?, r.rig.nodes.len())?))).collect();
            (logic, drivers)
        };
        let is_open = |drivers: &[(String, Driver)], h: &ClickHandlerDef| drivers.iter()
            .find_map(|d| d.1.generic(0, 8, Some(&h.path), -1, None)).map_or(!h.shut, |v| v >= 0.5);
        let (logic, mut drivers) = load("floodedvalley");
        let mut taps = crate::map_clicks::MapClicks::default();
        let off = Default::default();
        let (steps, mut now, mut done) = (logic.clicks[0].steps.clone(), 0.0, false);
        let opened: Vec<bool> = steps.iter().map(|h| is_open(&drivers, h)).collect();
        assert_eq!(opened, [true, true, false, false]);
        for (h, times) in steps.iter().zip([5, 5, 1, 1]) {
            for _ in 0..times {
                let b = h.collider.as_ref().unwrap();
                let p = [b.center[0], b.center[2] + b.center[1] / 60f32.to_radians().tan()];
                let out = taps.tap(&logic.props, &logic.clicks, &off, &|h| is_open(&drivers, h), p, now, 0);
                done |= !out.is_empty();
                for (path, trigger) in std::mem::take(&mut taps.anims) {
                    drivers.iter_mut().filter(|d| d.0 == path).for_each(|d| d.1.set_trigger(&trigger));
                }
                for _ in 0..12 { drivers.iter_mut().for_each(|d| d.1.advance(1.0 / 60.0)); }
                now += 0.2;
            }
            eprintln!("{} at {now:.1}: {:?}", h.path, steps.iter().map(|h| is_open(&drivers, h)).collect::<Vec<_>>());
            // (Half a second to find the next one.)
            for _ in 0..30 { drivers.iter_mut().for_each(|d| d.1.advance(1.0 / 60.0)); }
            now += 0.5;
        }
        assert!(done, "the sequence is through");
        for key in ["ravine", "tinkerton"] {
            let (logic, drivers) = load(key);
            for h in logic.props.iter().filter(|h| drivers.iter().any(|d| d.1.generic(0, 8, Some(&h.path), -1, None).is_some())) {
                eprintln!("{key} {} open {}", h.path, is_open(&drivers, h));
                assert!(is_open(&drivers, h));
            }
        }
    }
}
