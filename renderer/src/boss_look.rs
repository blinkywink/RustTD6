//! A boss's looks: its Animator as Unity runs it (rig.json / rig.bin.zst, tools/assets/export_boss_rig.py). Every layer keeps a state of
//! its own (damage stage, attacks, entrance, materials, what is visible); the layers' clips are mixed node by node, the additive ones on
//! top, and the model's skin follows. Display only: the simulation hands over the triggers (`Bloon::boss_cues`), nothing comes back.
use macroquad::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;

#[derive(Clone)]
struct Trans {
    to: usize,
    /// (parameter, mode, threshold): 1 If, 2 IfNot, 3 Greater, 4 Less, 6 Equals, 7 NotEqual.
    when: Vec<(String, u8, f32)>,
    exit: Option<f32>,
    dur: f32,
    fixed: bool,
    offset: f32,
    to_self: bool,
}

struct State {
    clip: Option<usize>,
    speed: f32,
    tr: Vec<Trans>,
}

struct Layer {
    weight: f32,
    add: bool,
    entry: usize,
    states: Vec<State>,
    any: Vec<Trans>,
    /// The nodes its transforms are kept to (none: all).
    mask: Option<Vec<bool>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Curve {
    P,
    Q,
    S,
}

struct Clip {
    pub name: String,
    frames: usize,
    dur: f32,
    looping: bool,
    /// (node, curve, first float in a frame).
    trs: Vec<(usize, Curve, usize)>,
    /// (node, what, first float in a frame).
    vals: Vec<(usize, Val, usize)>,
    /// (part, materials, from which second each).
    mats: Vec<(usize, Vec<Option<usize>>, Vec<f32>)>,
    events: Vec<(f32, bool, String)>,
    at: usize,
    stride: usize,
}

#[derive(Clone, PartialEq)]
enum Val {
    Active,
    Enabled,
    /// A material's float or colour channel (-1: the float itself).
    Mat(Arc<str>, i32),
}

pub struct Rig {
    names: Vec<String>,
    parent: Vec<Option<usize>>,
    active: Vec<bool>,
    base: usize,
    rest: Vec<(Vec3, Quat, Vec3)>,
    slots: Vec<(Option<usize>, Mat4)>,
    clips: Vec<Option<Clip>>,
    layers: Vec<Layer>,
    params: BTreeMap<String, (u8, f32)>,
    data: Vec<f32>,
    /// The materials' json (texture, shader), for the model to load.
    pub materials: Vec<serde_json::Value>,
    /// Per part of meta.json: its renderer's node.
    pub part_node: Vec<usize>,
    /// Per part: the node of its shader's object space (a skinned mesh's root bone, without its scale).
    part_object: Vec<(usize, bool)>,
    /// Its own groups for the bloon overlays (fire, glue, stuns, marks), by overlayType; the Animators in them (node, clip, speed) and the
    /// nodes that turn (axis, turns a second), from the moment a group is switched on.
    overlays: HashMap<String, usize>,
    inner: Vec<(usize, usize, f32)>,
    spin: Vec<(usize, Vec3, f32)>,
    /// The nodes a script turns outside those groups (the Diamondback's propellers and sand).
    turns: Vec<Turner>,
    /// OffsetTowardsCamera: (node, how far toward the camera it stands from its parent).
    toward: Vec<(usize, f32)>,
    /// Each node's path from the prefab's root ("LychGeo/Bones/..."), as the attach paths of its particle systems.
    paths: Vec<String>,
}

/// The sounds a boss's animation clips play (AnimationEvent PlaySound -> AnimationAudio, each clip named by an AnimationEventAudio
/// asset: group, one at a time, volume 1): (animation clip, seconds into it, sound clip, group). From the 58.2 bundles; the
/// real game's log of sound_boss and sound_boss_bloonarius hears the vomit and the Lych's absorbing.
const CLIP_SOUNDS: [(&str, f32, &str, &str); 11] = [
    ("Phayze_DashExit", 0.1, "BossPhayzeSummonPortal", "BossPhayzeRush01"),
    ("BloonariusDashExit", 0.042, "BloonariusRush01", "BloonariusRush01"),
    ("BloonariusDashExit", 4.125, "BloonariusRush02", "BloonariusRush02"),
    ("AttackVomitLong", 0.462, "BossBloonariusVomit", "BossBloonariusVomit"),
    ("EliteAttackVomit", 0.402, "BossBloonariusVomit", "BossBloonariusVomit"),
    ("AttackAbsorbBuffs", 0.0, "BossLychAbsorbBuffs", "BossLychAbsorbBuffs"),
    ("Dreadbloon_Placement", 0.149, "DreadbloonRush04", "DreadbloonRush04"),
    ("Dreadbloon_PlacementPostDash", 0.149, "DreadbloonRush04", "DreadbloonRush04"),
    ("Dreadbloon_Dash1", 0.017, "DreadbloonRush01", "DreadbloonRush01"),
    ("Dreadbloon_Dash1", 0.667, "DreadbloonRush02", "DreadbloonRush02"),
    ("Dreadbloon_Dash1", 2.5, "DreadbloonRush03", "DreadbloonRush03"),
];
const ARMOUR_CLIP: (&str, f32, &str, &str) = ("Dreadbloon_RockArmorDS4", 0.0, "BossDreadBloonArmourBreak", "BossDreadBloonArmourBreak");

/// A CustomRotationAnimator or CustomRotationSimple: it sets `node`'s local rotation by its own clock, which runs while `host`, the object it
/// is on, is on (VERIFIED-DECOMP CustomAnimationComponent.Update @0x1804e2830, OnEnable @0x180521770: `reset` starts it over).
struct Turner {
    node: usize,
    host: usize,
    turn: crate::render3d::TweenAnim,
    reset: bool,
}

impl Rig {
    pub fn load(dir: &Path, meta_parts: &serde_json::Value) -> Option<Rig> {
        let j: serde_json::Value = serde_json::from_slice(&crate::packed::read(&dir.join("rig.json")).ok()?).ok()?;
        let raw = zstd::stream::decode_all(&std::fs::read(dir.join("rig.bin.zst")).ok()?[..]).ok()?;
        let r = Self::parse(&j, raw.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect(), meta_parts);
        if r.is_none() {
            eprintln!("model {}: rig.json is of another export", dir.display());
        }
        r
    }

    fn parse(j: &serde_json::Value, data: Vec<f32>, meta_parts: &serde_json::Value) -> Option<Rig> {
        let f = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
        let nodes = j["nodes"].as_array()?;
        let n = nodes.len();
        let names: Vec<String> = nodes.iter().map(|x| x[0].as_str().unwrap_or("").to_string()).collect();
        // (A parent stands before its child.)
        let parent: Vec<Option<usize>> = nodes.iter().enumerate().map(|(i, x)| usize::try_from(x[1].as_i64().unwrap_or(-1)).ok().filter(|&p| p < i)).collect();
        let mut paths: Vec<String> = Vec::with_capacity(n);
        for i in 0..n {
            let p = parent[i].map_or(names[i].clone(), |p| format!("{}/{}", paths[p], names[i]));
            paths.push(p);
        }
        let rest = j["rest"].as_array()?.iter().map(|r| {
            let v: [f32; 10] = std::array::from_fn(|i| f(&r[i]));
            (vec3(v[0], v[1], v[2]), Quat::from_xyzw(v[3], v[4], v[5], v[6]), vec3(v[7], v[8], v[9]))
        }).collect::<Vec<_>>();
        let slots = j["slots"].as_array()?.iter().map(|s| {
            let m: [f32; 12] = std::array::from_fn(|i| f(&s[1][i]));
            (usize::try_from(s[0].as_i64().unwrap_or(-1)).ok().filter(|&i| i < n), rows(&m))
        }).collect();
        let clips = j["clips"].as_array()?.iter().map(|c| {
            if c.is_null() {
                return Some(None);
            }
            let mut at = 0;
            let mut trs = Vec::new();
            for t in c["t"].as_array()? {
                let (node, k) = (t[0].as_u64()? as usize, t[1].as_str()?);
                let k = match k { "p" => Curve::P, "q" => Curve::Q, _ => Curve::S };
                trs.push((node, k, at));
                at += if k == Curve::Q { 4 } else { 3 };
            }
            let mut vals = Vec::new();
            for t in c["f"].as_array()? {
                let name = t[2].as_str()?;
                let v = match t[1].as_str()? {
                    "active" => Val::Active,
                    "enabled" => Val::Enabled,
                    _ => match name.rsplit_once('.') {
                        Some((p, ch)) => Val::Mat(p.into(), "rgba".find(ch)? as i32),
                        None => Val::Mat(name.into(), -1),
                    },
                };
                vals.push((t[0].as_u64()? as usize, v, at));
                at += 1;
            }
            let mats = c["m"].as_array()?.iter().map(|m| {
                let ids = m[1].as_array()?.iter().map(|x| x.as_u64().map(|x| x as usize)).collect();
                Some((m[0].as_u64()? as usize, ids, m[2].as_array()?.iter().map(f).collect()))
            }).collect::<Option<Vec<_>>>()?;
            let events = c["ev"].as_array()?.iter().filter_map(|e| {
                let on = match e[1].as_str()? { "EnableObject" => true, "DisableObject" => false, _ => return None };
                Some((f(&e[0]), on, e[2].as_str().filter(|s| !s.is_empty())?.to_string()))
            }).collect();
            let clip = Clip { name: c["name"].as_str()?.to_string(), frames: (c["frames"].as_u64()? as usize).max(1), dur: f(&c["dur"]), looping: c["loop"].as_bool()?, trs, vals, mats, events, at: c["at"].as_u64()? as usize, stride: at };
            (clip.at + clip.frames * clip.stride <= data.len() && clip.trs.iter().all(|t| t.0 < n) && clip.vals.iter().all(|t| t.0 < n)).then_some(Some(clip))
        }).collect::<Option<Vec<_>>>()?;
        let trans = |t: &serde_json::Value| Some(Trans {
            to: t["to"].as_u64()? as usize,
            when: t["if"].as_array()?.iter().filter_map(|c| Some((c[0].as_str()?.to_string(), c[1].as_u64()? as u8, f(&c[2])))).collect(),
            exit: t["exit"].as_f64().map(|x| x as f32),
            dur: f(&t["dur"]),
            fixed: t["fixed"].as_bool().unwrap_or(true),
            offset: f(&t["offset"]),
            to_self: t["self"].as_bool().unwrap_or(true),
        });
        let list = |v: &serde_json::Value| v.as_array().map(|a| a.iter().filter_map(trans).collect::<Vec<_>>());
        let layers = j["layers"].as_array()?.iter().map(|l| {
            let states = l["states"].as_array()?.iter().map(|s| Some(State {
                clip: s["clip"].as_u64().map(|c| c as usize).filter(|&c| clips.get(c).is_some_and(Option::is_some)),
                speed: s["speed"].as_f64().unwrap_or(1.0) as f32,
                tr: list(&s["tr"])?,
            })).collect::<Option<Vec<_>>>()?;
            let entry = l["entry"].as_u64()? as usize;
            (entry < states.len()).then_some(())?;
            Some(Layer {
                weight: f(&l["weight"]), add: l["add"].as_bool().unwrap_or(false), entry, states, any: list(&l["any"])?,
                mask: l["mask"].as_array().map(|m| {
                    let mut on = vec![false; n];
                    m.iter().filter_map(|i| i.as_u64()).for_each(|i| if let Some(o) = on.get_mut(i as usize) { *o = true });
                    on
                }),
            })
        }).collect::<Option<Vec<_>>>()?;
        let params = j["params"].as_object()?.iter().map(|(k, v)| (k.clone(), (v[0].as_u64().unwrap_or(0) as u8, f(&v[1])))).collect();
        let part_node = meta_parts.as_array()?.iter().map(|p| p["node"].as_u64().map(|x| x as usize).filter(|&x| x < n)).collect::<Option<Vec<_>>>()?;
        (rest.len() == n).then_some(())?;
        let node = |v: &serde_json::Value| v.as_u64().map(|x| x as usize).filter(|&x| x < n);
        let overlays = j["overlays"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), node(v)?))).collect();
        let inner = j["inner"].as_array().into_iter().flatten().filter_map(|i| Some((node(&i[0])?, i[1].as_u64()? as usize, f(&i[2])))).collect();
        let spin = j["spin"].as_array().into_iter().flatten().filter_map(|s| Some((node(&s[0])?, vec3(f(&s[1]), f(&s[2]), f(&s[3])).try_normalize()?, f(&s[4])))).collect();
        let turns = j["turns"].as_array().into_iter().flatten().filter_map(|t| {
            Some(Turner { node: node(&t["node"])?, host: node(&t["host"])?, turn: crate::render3d::TweenAnim::parse(t)?, reset: t["reset"].as_bool().unwrap_or(false) })
        }).collect();
        let toward = j["toward"].as_array().into_iter().flatten().filter_map(|s| Some((node(&s[0])?, f(&s[1])))).collect();
        let part_object = meta_parts.as_array()?.iter().zip(&part_node).map(|(p, &own)| {
            (p["object"].as_u64().map(|x| x as usize).filter(|&x| x < n).unwrap_or(own), p["skinned"].as_bool().unwrap_or(false))
        }).collect();
        Some(Rig { part_object, overlays, inner, spin, turns, toward, active: nodes.iter().map(|x| x[2].as_bool().unwrap_or(true)).collect(), names, parent, base: j["base"].as_u64()? as usize, rest, slots, clips, layers, params, data,
            materials: j["materials"].as_array()?.clone(), part_node, paths })
    }

    fn clip(&self, i: usize) -> Option<&Clip> {
        self.clips.get(i).and_then(Option::as_ref)
    }

    fn length(&self, s: &State) -> f32 {
        // (A state without a clip lasts a second.)
        s.clip.and_then(|c| self.clip(c)).map_or(1.0, |c| c.dur)
    }

    fn looping(&self, s: &State) -> bool {
        s.clip.and_then(|c| self.clip(c)).is_none_or(|c| c.looping)
    }

    /// A clip's frame pair and share at `t` seconds.
    fn frame(&self, c: &Clip, t: f32) -> (usize, usize, f32) {
        let t = if c.looping && c.dur > 0.0 { t.rem_euclid(c.dur) } else { t.clamp(0.0, c.dur) };
        let x = (t * 60.0).min((c.frames - 1) as f32);
        let a = x.floor() as usize;
        let b = (a + 1).min(c.frames - 1);
        // (The last frame is the clip's end, less than a sixtieth after the one before it.)
        let end = if b == c.frames - 1 { c.dur * 60.0 } else { b as f32 };
        let span = end - a as f32;
        (c.at + a * c.stride, c.at + b * c.stride, if span > 1e-5 { ((x - a as f32) / span).clamp(0.0, 1.0) } else { 0.0 })
    }

    fn v3(&self, (a, b, u): (usize, usize, f32), o: usize) -> Vec3 {
        let at = |i: usize| vec3(self.data[i], self.data[i + 1], self.data[i + 2]);
        at(a + o).lerp(at(b + o), u)
    }

    fn quat(&self, (a, b, u): (usize, usize, f32), o: usize) -> Quat {
        let at = |i: usize| Quat::from_xyzw(self.data[i], self.data[i + 1], self.data[i + 2], self.data[i + 3]);
        nlerp(at(a + o), at(b + o), u)
    }
}

fn rows(m: &[f32; 12]) -> Mat4 {
    Mat4::from_cols(vec4(m[0], m[4], m[8], 0.0), vec4(m[1], m[5], m[9], 0.0), vec4(m[2], m[6], m[10], 0.0), vec4(m[3], m[7], m[11], 1.0))
}

fn nlerp(a: Quat, b: Quat, u: f32) -> Quat {
    let b = if a.dot(b) < 0.0 { -b } else { b };
    (a * (1.0 - u) + b * u).normalize()
}

#[derive(Clone, Default)]
struct Run {
    state: usize,
    /// Seconds in the state (its speed counted), and the state being left: (state, its seconds, since, the crossfade's length).
    t: f32,
    from: Option<(usize, f32, f32, f32)>,
}

/// One boss's Animator.
pub struct Look {
    /// The animation events' sounds passed since they were last taken: (sound clip, group).
    pub heard: Vec<(&'static str, &'static str)>,
    runs: Vec<Run>,
    params: BTreeMap<String, (u8, f32)>,
    /// GameObjects events switched on or off.
    switched: HashMap<usize, bool>,
    /// Counts up as a GameObject is switched on, so its particle systems start again.
    pub started: HashMap<usize, u32>,
    begun: bool,
    /// The model's own turn on the map.
    turn: Quat,
    /// Steps so far, and the one each `inner` Animator outside the overlay groups came on at.
    steps: u64,
    woke: HashMap<usize, u64>,
    /// Per `Rig::turns`: steps its clock ran before, and the step it came on at.
    clocks: Vec<(u64, Option<u64>)>,
}

/// What a boss's model shows this frame.
pub struct Posed {
    pub world: Vec<Mat4>,
    pub active: Vec<bool>,
    enabled: Vec<bool>,
    /// Per part: the material swapped in.
    pub mats: HashMap<usize, Option<usize>>,
    /// (node, property, channel or -1, value).
    pub props: Vec<(usize, Arc<str>, i32, f32)>,
}

impl Look {
    pub fn new(rig: &Rig) -> Look {
        Look {
            runs: rig.layers.iter().map(|l| Run { state: l.entry, ..Default::default() }).collect(),
            params: rig.params.clone(),
            switched: HashMap::new(),
            started: HashMap::new(),
            begun: false,
            turn: Quat::IDENTITY,
            steps: 0,
            woke: HashMap::new(),
            clocks: vec![(0, None); rig.turns.len()],
            heard: Vec::new(),
        }
    }

    /// Animator.SetTrigger / SetBool / SetInteger (a parameter it lacks: nothing).
    pub fn set(&mut self, name: &str, v: f32) {
        if let Some(p) = self.params.get_mut(name) {
            p.1 = v;
        }
    }

    fn met(&self, t: &Trans) -> bool {
        t.when.iter().all(|(p, mode, at)| {
            let v = self.params.get(p).map_or(0.0, |p| p.1);
            match mode { 1 => v != 0.0, 2 => v == 0.0, 3 => v > *at, 4 => v < *at, 6 => v == *at, 7 => v != *at, _ => false }
        })
    }

    /// One step of `dt` seconds.
    pub fn step(&mut self, rig: &Rig, dt: f32) {
        self.steps += 1;
        let mut used: Vec<String> = Vec::new();
        let mut heard: Vec<(&'static str, &'static str)> = Vec::new();
        let mut fired: Vec<(bool, String)> = Vec::new();
        for (li, l) in rig.layers.iter().enumerate() {
            let run = self.runs[li].clone();
            let st = &l.states[run.state];
            let len = rig.length(st).max(1e-6);
            let (was, now) = (run.t / len, (run.t + dt * st.speed) / len);
            let passed = |e: f32| {
                if rig.looping(st) && e <= 1.0 { now >= e && (was < e || (now - e).floor() > (was - e).floor()) } else { now >= e }
            };
            // A running crossfade is not interrupted (m_InterruptionSource is None in every boss' controller): a trigger set meanwhile waits
            // for its end. Real vq_Lych: absorbing at 1494 in Idle's own 0.25 s blend from 1489, the clip starts at 1505.
            let next = l.any.iter().map(|t| (t, true)).chain(st.tr.iter().map(|t| (t, false))).filter(|_| run.from.is_none()).find(|(t, any)| {
                (!any || t.to_self || t.to != run.state) && self.met(t) && t.exit.is_none_or(passed) && !(t.when.is_empty() && t.exit.is_none())
            });
            let r = &mut self.runs[li];
            let begun = self.begun;
            let mut events = |r: &Run, prev: f32, first: bool| {
                let Some(c) = l.states[r.state].clip.and_then(|c| rig.clip(c)) else { return };
                let (a, b) = (prev, r.t);
                for &(_, t, sound, group) in CLIP_SOUNDS.iter().chain([&ARMOUR_CLIP]).filter(|s| s.0 == c.name) {
                    let hit = if c.looping && c.dur > 0.0 { ((b - t) / c.dur).floor() > ((a - t) / c.dur).floor() } else { t <= b && (t > a || first) };
                    if hit {
                        heard.push((sound, group));
                    }
                }
                for (t, on, name) in &c.events {
                    let hit = if c.looping && c.dur > 0.0 { ((b - t) / c.dur).floor() > ((a - t) / c.dur).floor() || first && *t <= b % c.dur } else { *t <= b && (*t > a || first) };
                    if hit {
                        fired.push((*on, name.clone()));
                    }
                }
            };
            if let Some((t, _)) = next {
                used.extend(t.when.iter().filter(|c| self.params.get(&c.0).is_some_and(|p| p.0 == 9)).map(|c| c.0.clone()));
                // (30000 and up: a state machine's Entry or Exit, which lead to the default state.)
                let to = if t.to >= l.states.len() { l.entry } else { t.to };
                // One that waits for an exit time is taken there, inside the step, and the next state has what is left of it: real vq_Vortex_elite,
                // AttackDeflection (197.5 steps) from 339, Idle from 536.5; the entrance's empty state (0.01 s), Spawn 0.0067 s in at once.
                let left = t.exit.map_or(0.0, |e| {
                    let over = if rig.looping(st) && e <= 1.0 { (now - e).rem_euclid(1.0) } else { now - e };
                    (over * len / st.speed.abs().max(1e-6)).clamp(0.0, dt)
                });
                let old = (r.state, run.t + dt * st.speed, left, if t.fixed { t.dur } else { t.dur * len });
                r.from = (old.3 > left).then_some(old);
                r.state = to;
                r.t = t.offset * rig.length(&l.states[to]) + left * l.states[to].speed;
                events(r, r.t, true);
            } else {
                r.t += dt * st.speed;
                if let Some((s, ft, since, dur)) = r.from {
                    let since = since + dt;
                    // (Fifteen steps of 1/60 s are a hair under 0.25 s in the sum: real vq_Lych 1569, the second absorbing.)
                    r.from = (since < dur - 1e-4).then(|| (s, ft + dt * l.states[s].speed, since, dur));
                }
                events(r, run.t, !begun);
            }
        }
        self.heard.append(&mut heard);
        for u in used {
            if let Some(p) = self.params.get_mut(&u) {
                p.1 = 0.0;
            }
        }
        for (on, name) in fired {
            for i in (0..rig.names.len()).filter(|&i| rig.names[i] == name) {
                let was = self.switched.insert(i, on).unwrap_or(rig.active[i]);
                if on && !was {
                    *self.started.entry(i).or_default() += 1;
                }
            }
        }
        self.begun = true;
    }

    /// The clips playing now, as the real game's captures list them: (clip, seconds).
    pub fn playing<'a>(&self, rig: &'a Rig) -> Vec<(&'a str, f32)> {
        rig.layers.iter().zip(&self.runs).filter(|(l, _)| l.weight > 0.0).filter_map(|(l, r)| {
            let c = l.states[r.state].clip.and_then(|c| rig.clip(c))?;
            Some((c.name.as_str(), if c.looping && c.dur > 0.0 { r.t % c.dur } else { r.t.min(c.dur) }))
        }).collect()
    }

    /// The turning nodes' clocks, by what `pose` found switched on.
    fn clock(&mut self, rig: &Rig, active: &[bool]) {
        for (t, c) in rig.turns.iter().zip(&mut self.clocks) {
            match (active[t.host], c.1) {
                (true, None) => *c = (if t.reset { 0 } else { c.0 }, Some(self.steps)),
                (false, Some(since)) => *c = (c.0 + (self.steps - since), None),
                _ => {}
            }
        }
    }

    /// `on`: the overlay groups shown, each with how many seconds it has been.
    pub fn pose(&self, rig: &Rig, on: &[(usize, f32)]) -> Posed {
        let n = rig.names.len();
        let mut loc = rig.rest.clone();
        let mut active: Vec<bool> = (0..n).map(|i| self.switched.get(&i).copied().unwrap_or(rig.active[i])).collect();
        let mut enabled = vec![true; n];
        let mut mats = HashMap::new();
        let mut props: Vec<(usize, Arc<str>, i32, f32)> = Vec::new();
        for (l, run) in rig.layers.iter().zip(&self.runs).filter(|(l, _)| l.weight > 0.0) {
            let below = loc.clone();
            // The state being left first, the new one over it by the crossfade's share.
            let mix = run.from.map_or(1.0, |(_, _, since, dur)| (since / dur).clamp(0.0, 1.0));
            let plays = run.from.map(|(s, t, _, _)| (s, t, 1.0 - mix)).into_iter().chain([(run.state, run.t, mix)]);
            let mut out: HashMap<usize, (Vec3, Quat, Vec3)> = HashMap::new();
            let mut lit: HashMap<usize, bool> = HashMap::new();
            for (s, t, w) in plays {
                let Some(c) = l.states[s].clip.and_then(|c| rig.clip(c)) else { continue };
                let at = rig.frame(c, t);
                let zero = (c.at, c.at, 0.0);
                for &(node, k, o) in c.trs.iter().filter(|x| l.mask.as_ref().is_none_or(|m| m[x.0])) {
                    let e = out.entry(node).or_insert(below[node]);
                    let b = below[node];
                    match k {
                        Curve::P => {
                            let v = rig.v3(at, o);
                            e.0 += (if l.add { v - rig.v3(zero, o) } else { v - b.0 }) * w * l.weight;
                        }
                        Curve::S => {
                            let v = rig.v3(at, o);
                            let r = rig.v3(zero, o);
                            let d = if l.add { b.2 * vec3(ratio(v.x, r.x), ratio(v.y, r.y), ratio(v.z, r.z)) - b.2 } else { v - b.2 };
                            e.2 += d * w * l.weight;
                        }
                        Curve::Q => {
                            let v = rig.quat(at, o);
                            let to = if l.add { b.1 * (rig.quat(zero, o).inverse() * v) } else { v };
                            // (Two plays: the second is mixed over what the first left.)
                            let share = if run.from.is_some() && s == run.state && t == run.t { w } else { 1.0 };
                            e.1 = nlerp(e.1, to, share * l.weight);
                        }
                    }
                }
                // (An object is on while either state still has it on: real vq_Lych_elite 654, the tombstone's ring two thirds into the
                // crossfade out of its clip.)
                for (node, _, o) in c.vals.iter().filter(|x| matches!(x.1, Val::Active)) {
                    *lit.entry(*node).or_insert(false) |= rig.data[at.0 + o] > 0.5;
                }
                if w < 0.5 {
                    continue;
                }
                for (node, v, o) in &c.vals {
                    // (A switch steps: the frame's own value. Colours run on.)
                    let step = rig.data[at.0 + o];
                    match v {
                        Val::Active => {}
                        Val::Enabled => enabled[*node] = step > 0.5,
                        Val::Mat(p, ch) => {
                            let x = step + (rig.data[at.1 + o] - step) * at.2;
                            props.retain(|q| !(q.0 == *node && q.1 == *p && q.2 == *ch));
                            props.push((*node, p.clone(), *ch, x));
                        }
                    }
                }
                let ct = if c.looping && c.dur > 0.0 { t % c.dur } else { t.min(c.dur) };
                for (part, ids, from) in &c.mats {
                    let k = from.iter().rposition(|&x| x <= ct + 1e-4).unwrap_or(0);
                    mats.insert(*part, ids[k]);
                }
            }
            for (i, v) in out {
                loc[i] = v;
            }
            for (i, on) in lit {
                active[i] = on;
            }
        }
        for &(group, age) in on {
            active[group] = true;
            let within = |k: usize| rig.within(k, group);
            for c in rig.inner.iter().filter(|i| within(i.0)).filter_map(|i| Some((rig.clip(i.1)?, i.2))) {
                let (c, at) = (c.0, rig.frame(c.0, age * c.1));
                for &(k, what, o) in &c.trs {
                    match what {
                        Curve::P => loc[k].0 = rig.v3(at, o),
                        Curve::Q => loc[k].1 = rig.quat(at, o),
                        Curve::S => loc[k].2 = rig.v3(at, o),
                    }
                }
                for (k, v, o) in &c.vals {
                    let step = rig.data[at.0 + o];
                    match v {
                        Val::Active => active[*k] = step > 0.5,
                        Val::Enabled => enabled[*k] = step > 0.5,
                        Val::Mat(p, ch) => props.push((*k, p.clone(), *ch, step + (rig.data[at.1 + o] - step) * at.2)),
                    }
                }
            }
            for &(k, axis, turns) in rig.spin.iter().filter(|s| within(s.0)) {
                loc[k].1 *= Quat::from_axis_angle(axis, (turns * age).fract() * std::f32::consts::TAU);
            }
        }
        for (t, c) in rig.turns.iter().zip(&self.clocks) {
            let steps = c.1.map_or(if t.reset { 0 } else { c.0 }, |since| c.0 + (self.steps - since));
            loc[t.node].1 = t.turn.turn(steps as f32 / 60.0);
        }
        let mut world: Vec<Mat4> = Vec::with_capacity(n);
        for i in 0..n {
            // (As Instance::pose has it: real vq_Bloonarius 135, the entrance's fog lies over the whole boss.)
            if let (Some(&(_, off)), Some(p)) = (rig.toward.iter().find(|t| t.0 == i), rig.parent[i]) {
                let (_, r, _) = world[p].to_scale_rotation_translation();
                loc[i].0 = (self.turn * r).inverse() * (Quat::from_rotation_x(-30f32.to_radians()) * vec3(0.0, off, 0.0));
            }
            let m = Mat4::from_scale_rotation_translation(loc[i].2, loc[i].1.normalize(), loc[i].0);
            world.push(rig.parent[i].map_or(m, |p| world[p] * m));
            active[i] &= rig.parent[i].is_none_or(|p| active[p]);
        }
        Posed { world, active, enabled, mats, props }
    }
}

fn ratio(a: f32, b: f32) -> f32 {
    if b.abs() > 1e-6 { a / b } else { 1.0 }
}

impl Posed {
    /// The skin's slot matrices, 12 values each (rows, as skin.bin has them).
    pub fn slots(&self, rig: &Rig) -> Vec<f32> {
        let mut out = Vec::with_capacity(rig.slots.len() * 12);
        for (node, bind) in &rig.slots {
            let m = node.map_or(*bind, |n| self.world[n] * *bind);
            for r in 0..3 {
                out.extend(m.row(r).to_array());
            }
        }
        out
    }

    /// The part's object space in the model's (unity_ObjectToWorld, before the model's own place).
    pub fn object(&self, rig: &Rig, part: usize) -> Option<Mat4> {
        let &(node, skinned) = rig.part_object.get(part)?;
        let m = *self.world.get(node)?;
        Some(if skinned { Mat4::from_cols(m.x_axis.normalize_or_zero(), m.y_axis.normalize_or_zero(), m.z_axis.normalize_or_zero(), m.w_axis) } else { m })
    }

    pub fn shows(&self, rig: &Rig, part: usize) -> bool {
        rig.part_node.get(part).is_none_or(|&n| self.active[n] && self.enabled[n])
    }
}

impl Rig {
    /// Whether `node` is `top` or below it.
    fn within(&self, mut node: usize, top: usize) -> bool {
        loop {
            if node == top {
                return true;
            }
            match self.parent[node] { Some(p) => node = p, None => return false }
        }
    }

    pub fn path(&self, node: usize) -> &str {
        &self.paths[node]
    }
    pub fn nodes(&self) -> usize {
        self.names.len()
    }
    pub fn base(&self) -> usize {
        self.base
    }
    /// Its own group for a bloon overlay.
    pub fn overlay(&self, kind: &str) -> Option<usize> {
        self.overlays.get(kind).copied()
    }
}

/// The damage stage (AnimDamageState.Process, VERIFIED-DECOMP 58.2 @0x18131d0a0): (int)((1 - health / max) x states).
pub fn damage_state(health: f32, max: f32, states: i32) -> i32 {
    ((1.0 - health / max.max(1.0)) * states as f32) as i32
}

/// Every boss on the map: its Animator, the simulation step it has come to and the one it was first seen in.
#[derive(Default)]
pub struct Looks {
    of: HashMap<u64, (Look, u64, u64)>,
    /// How many steps late the next one's display comes (Particles::boss_wait).
    pub wait: u64,
    /// The next one's yaw.
    pub yaw: f32,
    /// The animation events' sounds of the last steps (a boss catching up after a load says nothing of its past).
    pub heard: Vec<(&'static str, &'static str)>,
}

impl Looks {
    /// Those not in `alive` go.
    pub fn keep(&mut self, alive: impl Fn(u64) -> bool) {
        self.of.retain(|id, _| alive(*id));
    }

    /// The boss `id` as it looks at step `now`. `cues`: its triggers with their steps; `state` and `armour`: its damage stages;
    /// `overlays`: its overlay groups shown and for how long.
    pub fn show(&mut self, rig: &Rig, id: u64, now: u64, cues: &[(u64, String)], state: i32, armour: i32, shield: bool, overlays: &[(usize, f32)]) -> Posed {
        // (One first seen while its entrance or a later trigger is on record plays from there; one from a save just stands.)
        // (Its display is made the step after it, and its Animator looks at the trigger once before any time passes: only a transition without an
        // exit time is taken then, and that uses the trigger up. So Lych's body never plays its Spawn clip, whose layer waits for one, beside the
        // materials' SpawnMaterial: real vqd_Lych, vq_Lych_elite, vq5_Lych; it does in vq_Lych, where a first load brought the trigger a step late.)
        let first = cues.first().map_or(now, |c| c.0).min(now);
        let wait = self.wait;
        if self.of.get(&id).is_some_and(|l| l.1 > now + 600) {
            self.of.remove(&id);
        }
        let (look, at, born) = self.of.entry(id).or_insert_with(|| (Look::new(rig), first + wait, first));
        if look.runs.len() != rig.layers.len() {
            (*look, *at, *born) = (Look::new(rig), first + wait, first);
        }
        look.turn = Quat::from_rotation_y(self.yaw);
        look.set("State", state as f32);
        look.set("ArmourState", armour as f32);
        look.set("ShieldOn", shield as i32 as f32);
        *at = (*at).max(now.saturating_sub(1200));
        while *at < now {
            *at += 1;
            for (_, c) in cues.iter().filter(|c| if c.0 == *born { c.0 + 1 + wait } else { c.0 } == *at) {
                look.set(c, 1.0);
            }
            look.step(rig, if look.begun || *at > *born + 1 + wait { 1.0 / 60.0 } else { 0.0 });
            if *at + 10 < now {
                look.heard.clear();
            }
        }
        self.heard.append(&mut look.heard);
        // An Animator of its own inside the model starts as its node comes on (Bloonarius' FogLayer).
        let mut free: Vec<usize> = rig.inner.iter().map(|i| i.0).filter(|&k| !rig.overlays.values().any(|&g| rig.within(k, g))).collect();
        free.dedup(); // (one entry per layer)
        if free.is_empty() {
            let posed = look.pose(rig, overlays);
            look.clock(rig, &posed.active);
            return posed;
        }
        let first = look.pose(rig, &[]);
        let steps = look.steps;
        let mut on = overlays.to_vec();
        for k in free {
            if first.active[k] {
                let since = *look.woke.entry(k).or_insert(steps);
                on.push((k, (steps - since) as f32 / 60.0));
            } else {
                look.woke.remove(&k);
            }
        }
        let posed = look.pose(rig, &on);
        look.clock(rig, &posed.active);
        posed
    }

    pub fn playing<'a>(&self, rig: &'a Rig, id: u64) -> Vec<(&'a str, f32)> {
        self.of.get(&id).map_or_else(Vec::new, |l| l.0.playing(rig))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A node moving 0 to 2 in a second (layer 1), another layer adding 10 per second, a trigger that plays once and comes back.
    fn rig() -> Rig {
        let j = serde_json::json!({
            "nodes": [["root", -1, true], ["arm", 0, true], ["Boom", 0, false]], "base": 0,
            "rest": [[0,0,0,0,0,0,1,1,1,1],[5,0,0,0,0,0,1,1,1,1],[0,0,0,0,0,0,1,1,1,1]],
            "slots": [[1, [1,0,0,0, 0,1,0,0, 0,0,1,0]]],
            "clips": [
                {"name":"Idle","frames":3,"dur":2.0/60.0,"loop":true,"t":[[1,"p"]],"f":[],"m":[],"ev":[],"at":0},
                {"name":"Hit","frames":2,"dur":1.0/60.0,"loop":false,"t":[[1,"p"]],"f":[],"m":[[0,[1],[0.0]]],"ev":[[0.0,"EnableObject","Boom"]],"at":9}],
            "materials": [], "params": {"Die":[9,0.0],"State":[3,0.0]},
            "layers": [
                {"weight":1.0,"add":false,"entry":0,"states":[{"clip":0,"speed":1.0,"tr":[]}],"any":[]},
                {"weight":1.0,"add":true,"entry":0,"states":[{"clip":null,"speed":1.0,"tr":[]},{"clip":1,"speed":1.0,"tr":[{"to":30001,"if":[],"exit":1.0,"dur":0.0,"fixed":true,"offset":0.0,"self":true}]}],
                 "any":[{"to":1,"if":[["Die",1,0.0]],"exit":null,"dur":0.0,"fixed":true,"offset":0.0,"self":true}]}]});
        let data = vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 2.0, 0.0, 0.0, 100.0, 0.0, 0.0, 110.0, 0.0, 0.0];
        Rig::parse(&j, data, &serde_json::json!([{"node": 1}])).unwrap()
    }

    #[test]
    fn layers_mix_and_triggers_play_once() {
        let r = rig();
        let mut l = Look::new(&r);
        let x = |l: &Look| l.pose(&r, &[]).world[1].w_axis.x;
        assert_eq!(x(&l), 0.0);
        l.step(&r, 1.0 / 60.0);
        assert!((x(&l) - 1.0).abs() < 1e-4);
        l.set("Die", 1.0);
        l.step(&r, 1.0 / 60.0);
        // The hit's first frame adds nothing; its event has switched the effect on, its material is in.
        let p = l.pose(&r, &[]);
        assert!(p.active[2] && l.started[&2] == 1 && p.mats[&0] == Some(1));
        l.step(&r, 0.5 / 60.0);
        assert!((x(&l) - (0.5 + 5.0)).abs() < 1e-3, "{}", x(&l));
        l.step(&r, 1.0 / 60.0);
        assert!(l.pose(&r, &[]).mats.is_empty(), "back to the empty state");
        assert_eq!(damage_state(10.0, 10.0, 5), 0);
        assert_eq!(damage_state(0.0, 10.0, 5), 5);
    }

    /// A clip the sound table names is heard once as the Animator passes its event, not again while it stays.
    #[test]
    fn an_animation_event_sounds_once() {
        let mut r = rig();
        r.clips[1].as_mut().unwrap().name = "AttackAbsorbBuffs".into();
        let mut l = Look::new(&r);
        l.step(&r, 1.0 / 60.0);
        assert!(l.heard.is_empty());
        l.set("Die", 1.0);
        for _ in 0..3 {
            l.step(&r, 1.0 / 60.0);
        }
        assert_eq!(l.heard, [("BossLychAbsorbBuffs", "BossLychAbsorbBuffs")]);
    }

    /// The dash-out clips' sounds, on the exported boss rigs (RRBTD6_REC_DATA: models/bosses). Their Animators enter those clips
    /// on the trigger "Exit" alone, which the game sets only in BossRushBehavior.OnLivesLost (VERIFIED-DECOMP 58.2 @0x18131efb0;
    /// Boss Rush isn't in RustTD6), so no match of ours plays them.
    #[test]
    #[ignore = "needs exported bosses"]
    fn the_exit_trigger_sounds_the_dash_out() {
        let root = std::path::PathBuf::from(std::env::var("RRBTD6_REC_DATA").unwrap()).join("models/bosses");
        for (boss, sounds) in [
            ("PhayzeStandardLvl1", &["BossPhayzeSummonPortal"][..]),
            ("DreadbloonStandardLvl1", &["DreadbloonRush01", "DreadbloonRush02", "DreadbloonRush03"]),
            ("BloonariusStandardLvl1", &["BloonariusRush01", "BloonariusRush02"]),
        ] {
            let meta: serde_json::Value = serde_json::from_slice(&crate::packed::read(&root.join(boss).join("meta.json")).unwrap()).unwrap();
            let r = Rig::load(&root.join(boss), &meta["parts"]).unwrap();
            let mut l = Look::new(&r);
            for _ in 0..900 { l.step(&r, 1.0 / 60.0); }
            l.heard.clear();
            l.set("Exit", 1.0);
            for _ in 0..600 { l.step(&r, 1.0 / 60.0); }
            let heard: Vec<&str> = l.heard.iter().map(|h| h.0).collect();
            assert_eq!(heard, sounds, "{boss}");
        }
    }

    /// The entrance: a layer whose empty state (0.01 s) waits for its end before it takes the trigger. Alone it starts 0.0067 s in on the first step
    /// (real vq_Vortex_elite); beside a layer that takes the trigger at once it never does (real vq_Lych_elite).
    #[test]
    fn an_exit_time_starts_inside_the_step_unless_the_trigger_is_gone() {
        let play = |rival: bool| {
            let mut r = rig();
            r.layers[1].states[0].speed = 100.0;
            r.layers[1].any[0].exit = Some(1.0);
            let mut l = Look::new(&r);
            if rival {
                let taken = Trans { exit: None, ..r.layers[1].any[0].clone() };
                r.layers[0].any.push(Trans { to: 0, to_self: true, ..taken });
            }
            l.set("Die", 1.0);
            l.step(&r, 0.0);
            assert_eq!(l.runs[1].state, 0);
            l.step(&r, 1.0 / 60.0);
            (l.runs[1].state, l.runs[1].t)
        };
        let (state, t) = play(false);
        assert!(state == 1 && (t - 0.0066667).abs() < 1e-5, "{state} {t}");
        assert_eq!(play(true).0, 0);
    }

    /// A node a script turns: its clock stands while its object is off and goes on after, or starts over (resetOnEnable).
    #[test]
    fn turning_nodes_run_only_while_their_object_is_on() {
        let angle = |reset: bool, seen: &[(u64, bool)]| {
            let mut r = rig();
            let turn = serde_json::json!({"axis": [0.0, 0.0, 1.0], "keys": [[0.0, 0.0, 1.0, 1.0], [1.0, 1.0, 1.0, 1.0]], "turns": 1.0, "duration": 1.0, "loop": true});
            r.turns.push(Turner { node: 1, host: 2, turn: crate::render3d::TweenAnim::parse(&turn).unwrap(), reset });
            let mut l = Look::new(&r);
            for &(step, on) in seen {
                l.steps = step;
                let mut active = vec![true; r.names.len()];
                active[2] = on;
                l.clock(&r, &active);
            }
            let w = l.pose(&r, &[]).world[1];
            w.x_axis.y.atan2(w.x_axis.x).to_degrees()
        };
        assert!((angle(false, &[(0, true), (15, true)]) - 90.0).abs() < 0.01);
        assert!((angle(false, &[(0, true), (15, false), (40, false)]) - 90.0).abs() < 0.01, "it stands while off");
        assert!((angle(false, &[(0, true), (10, false), (40, true), (45, true)]) - 90.0).abs() < 0.01, "it goes on");
        assert!((angle(true, &[(0, true), (10, false), (40, true), (55, true)]) - 90.0).abs() < 0.01, "or starts over");
    }
}
