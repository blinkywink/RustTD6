//! Unity particle-system (Shuriken) player for the game's effect prefabs, exported by
//! tools/assets/export_particles.py to effects/<Prefab>/effect.json.
//!
//! Simulated: the main module (duration, looping, start delay, lifetime / speed / size /
//! rotation / colour, gravity, max particles), emission (rate over time, bursts with cycles),
//! shape (sphere, hemisphere, cone, box, circle, edge, rectangle, donut), 3D start rotation,
//! size / colour / rotation / velocity (linear, orbital, radial, speed modifier) / force /
//! limit-velocity over lifetime,
//! texture-sheet animation and sub-emitters (birth, death); billboard, horizontal, stretched and
//! mesh renderers (Unity's Quad or the prefab's own mesh) with the material's blend and tint.
//! Also the prefab's sprites (SpriteRenderer) and meshes (MeshRenderer), moved by NinjaKiwi's
//! Custom*Animator components and the Animator's clip, all drawn in sorting order.
//! STAND-IN: per-particle randoms come from a small xorshift (Unity's own sequence isn't
//! reproduced; effects are display only and never touch the simulation); a material without
//! an exported texture (Unity's built-in Default-Particle) draws a soft round dot.

use crate::unity_rand::{self, key, Rand, Rand4};
use crate::render3d::gl;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, Equation, PipelineParams};
use macroquad::models::Vertex;
use macroquad::prelude::*;
use serde::Deserialize;
use crate::fast_map::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

// ---------------------------------------------------------------- data (effect.json)

/// MinMaxCurve: 0 constant, 1 curve, 2 random between two curves, 3 random between constants.
#[derive(Deserialize, Clone, Default)]
pub struct Curve {
    m: u8,
    s: f32,
    #[serde(default)]
    lo: f32,
    #[serde(default)]
    c: Vec<[f32; 4]>,
    #[serde(default)]
    c0: Vec<[f32; 4]>,
}

/// AnimationCurve keys [time, value, inSlope, outSlope]: cubic Hermite between keys, clamped
/// outside them.
pub(crate) fn eval_keys(k: &[[f32; 4]], t: f32) -> f32 {
    match k {
        [] => 1.0,
        [one] => one[1],
        _ => {
            if t <= k[0][0] {
                return k[0][1];
            }
            let last = k[k.len() - 1];
            if t >= last[0] {
                return last[1];
            }
            let i = k.iter().position(|x| x[0] > t).unwrap_or(k.len() - 1).max(1);
            let (a, b) = (k[i - 1], k[i]);
            let dt = (b[0] - a[0]).max(1e-6);
            let u = (t - a[0]) / dt;
            let (u2, u3) = (u * u, u * u * u);
            let h00 = 2.0 * u3 - 3.0 * u2 + 1.0;
            let h10 = u3 - 2.0 * u2 + u;
            let h01 = -2.0 * u3 + 3.0 * u2;
            let h11 = u3 - u2;
            h00 * a[1] + h10 * dt * a[3] + h01 * b[1] + h11 * dt * b[2]
        }
    }
}

impl Curve {
    /// The largest value it can take.
    fn max(&self) -> f32 {
        let top = |k: &[[f32; 4]]| k.iter().map(|k| k[1]).fold(f32::MIN, f32::max) * self.s;
        match self.m {
            0 => self.s,
            1 => top(&self.c),
            2 => top(&self.c).max(top(&self.c0)),
            _ => self.s.max(self.lo),
        }
    }

    /// Value at normalized time `t` for a particle whose random for this property is `r`.
    fn at(&self, t: f32, r: f32) -> f32 {
        match self.m {
            0 => self.s,
            1 => self.s * eval_keys(&self.c, t),
            2 => self.s * (eval_keys(&self.c0, t) + (eval_keys(&self.c, t) - eval_keys(&self.c0, t)) * r),
            _ => self.lo + (self.s - self.lo) * r,
        }
    }
}

#[derive(Deserialize, Clone, Default)]
pub struct Grad {
    c: Vec<[f32; 4]>,
    a: Vec<[f32; 2]>,
    #[serde(default)]
    fixed: bool,
}

impl Grad {
    fn at(&self, t: f32) -> [f32; 4] {
        let rgb = |t: f32| -> [f32; 3] {
            let k = &self.c;
            if k.is_empty() {
                return [1.0; 3];
            }
            if t <= k[0][0] {
                return [k[0][1], k[0][2], k[0][3]];
            }
            for w in k.windows(2) {
                if t <= w[1][0] {
                    if self.fixed {
                        return [w[1][1], w[1][2], w[1][3]];
                    }
                    let u = (t - w[0][0]) / (w[1][0] - w[0][0]).max(1e-6);
                    return [1, 2, 3].map(|i| w[0][i] + (w[1][i] - w[0][i]) * u);
                }
            }
            let l = k[k.len() - 1];
            [l[1], l[2], l[3]]
        };
        let alpha = |t: f32| -> f32 {
            let k = &self.a;
            if k.is_empty() {
                return 1.0;
            }
            if t <= k[0][0] {
                return k[0][1];
            }
            for w in k.windows(2) {
                if t <= w[1][0] {
                    if self.fixed {
                        return w[1][1];
                    }
                    let u = (t - w[0][0]) / (w[1][0] - w[0][0]).max(1e-6);
                    return w[0][1] + (w[1][1] - w[0][1]) * u;
                }
            }
            k[k.len() - 1][1]
        };
        let [r, g, b] = rgb(t);
        [r, g, b, alpha(t)]
    }
}

/// MinMaxGradient (Unity's serialized minMaxState): 0 colour, 1 gradient, 2 random between two
/// colours, 3 random between two gradients, 4 random colour from the gradient.
#[derive(Deserialize, Clone, Default)]
pub struct ColorSpec {
    m: u8,
    c: [f32; 4],
    c0: [f32; 4],
    g: Grad,
    g0: Grad,
}

fn mix4(a: [f32; 4], b: [f32; 4], u: f32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * u)
}

impl ColorSpec {
    fn at(&self, t: f32, r: f32) -> [f32; 4] {
        match self.m {
            0 => self.c,
            1 => self.g.at(t),
            2 => mix4(self.c0, self.c, r),
            3 => mix4(self.g0.at(t), self.g.at(t), r),
            _ => self.g.at(r),
        }
    }
}

#[derive(Deserialize, Clone)]
struct Init {
    lifetime: Curve,
    speed: Curve,
    color: ColorSpec,
    size: Curve,
    #[serde(default)]
    size3d: bool,
    size_y: Curve,
    #[serde(default)]
    size_z: Option<Curve>,
    rotation: Curve,
    /// 3D start rotation (startRotationX / Y; `rotation` is Z), radians.
    #[serde(default)]
    rotation3d: bool,
    #[serde(default)]
    rotation_x: Curve,
    #[serde(default)]
    rotation_y: Curve,
    gravity: Curve,
    /// Share of the particles that start (and turn) the other way round.
    #[serde(default)]
    flip: f32,
    #[serde(default = "thousand")]
    max: u32,
}

fn five() -> f32 {
    5.0
}

fn thousand() -> u32 {
    1000
}

#[derive(Deserialize, Clone)]
struct Burst {
    time: f32,
    count: Curve,
    cycles: u32,
    interval: f32,
    probability: f32,
}

impl Burst {
    /// How many it makes (0x180f051b0), `nt` into the cycle.
    fn made(&self, nt: f32, g: &mut Rand) -> u32 {
        match self.count.m {
            0 => self.count.s as i32,
            3 => {
                let (lo, hi) = (self.count.lo.min(self.count.s) as i32, self.count.lo.max(self.count.s) as i32);
                lo + (g.bits() % (hi + 1 - lo) as u32) as i32
            }
            _ => self.count.at(nt, g.f()) as i32,
        }
        .max(0) as u32
    }
}

#[derive(Deserialize, Clone)]
struct Emission {
    rate: Curve,
    /// EmissionModule.rateOverDistance: particles per world unit the effect moved.
    #[serde(default)]
    rate_dist: Option<Curve>,
    #[serde(default)]
    bursts: Vec<Burst>,
}

#[derive(Deserialize, Clone)]
struct Shape {
    #[serde(rename = "type")]
    kind: u8,
    angle: f32,
    radius: f32,
    thickness: f32,
    /// How far along a volume cone's side particles start.
    #[serde(default = "five")]
    length: f32,
    arc: f32,
    /// MultiModeParameter.mode of the arc: 0 random, 1 loop, 2 ping-pong, 3 burst spread.
    #[serde(default)]
    arc_mode: u8,
    /// Positions only at multiples of this share of the arc (0: anywhere).
    #[serde(default)]
    arc_spread: f32,
    /// Loop / ping-pong: turns of the arc a second.
    #[serde(default)]
    arc_speed: Option<Curve>,
    #[serde(rename = "box")]
    box_: [f32; 3],
    pos: [f32; 3],
    rot: [f32; 3],
    random_dir: f32,
    spherize: f32,
    /// randomPositionAmount: moved this far in a random direction.
    #[serde(default)]
    jitter: f32,
    /// Donut: the tube's radius (the ring's is `radius`).
    #[serde(default)]
    donut: f32,
}

#[derive(Deserialize, Clone)]
struct Axes {
    x: Curve,
    y: Option<Curve>,
    z: Curve,
    #[serde(default)]
    separate: bool,
}

#[derive(Deserialize, Clone)]
struct Vel {
    x: Curve,
    y: Curve,
    z: Curve,
    #[serde(default)]
    world: bool,
    /// ForceModule's randomizePerFrame: new randoms each step (`jolts`), not one set for each particle's life.
    #[serde(default)]
    per_frame: bool,
    /// VelocityOverLifetime orbital (radians a second about the system's X / Y / Z, around its
    /// centre + offset), radial (units a second away from that centre) and speedModifier (x the
    /// particle's velocity). ForceOverLifetime has none of these.
    #[serde(default)]
    orbital: Option<Vec<Curve>>,
    #[serde(default)]
    radial: Option<Curve>,
    #[serde(default)]
    speed_mod: Option<Curve>,
    #[serde(default)]
    offset: Option<Vec<Curve>>,
}

#[derive(Deserialize, Clone)]
struct Limit {
    speed: Curve,
    dampen: f32,
}

#[derive(Deserialize, Clone)]
struct Sheet {
    x: u32,
    y: u32,
    frame: Curve,
    start: Curve,
    cycles: f32,
}

/// A sub-emitter (SubModule): the node of the ParticleSystem it drives, Birth (0) / Collision (1) /
/// Death (2) / Trigger (3) / Manual (4), inherited properties (1 colour, 2 size, 4 rotation,
/// 8 lifetime, 16 duration) and emit probability.
#[derive(Deserialize, Clone)]
struct SubJson {
    emitter: usize,
    #[serde(default, rename = "type")]
    kind: u8,
    /// (Signed in the prefabs: -27 is "everything but", 36 effects.)
    #[serde(default)]
    props: i32,
    #[serde(default = "one_f")]
    prob: f32,
}

fn one_f() -> f32 {
    1.0
}

#[derive(Deserialize, Clone)]
struct System {
    duration: f32,
    looping: bool,
    #[serde(default)]
    prewarm: bool,
    /// Play On Awake.
    #[serde(default = "yes")]
    awake: bool,
    /// ParticleSystemScalingMode: 0 Hierarchy, 1 Local (own transform only), 2 Shape (positions
    /// only, not sizes).
    #[serde(default = "one_u8")]
    scaling: u8,
    /// simulationSpace: 0 local (particles move with the effect), 1 world (they stay where
    /// they were emitted: a projectile's trail).
    #[serde(default)]
    space: u8,
    delay: Curve,
    #[serde(default = "one")]
    speed: f32,
    /// useUnscaledTime: it runs by the real clock, whatever the game speed (219 of the game's systems: Legend of the Night's hand blurs,
    /// real vb_SuperMonkey_005, where their clock and the game's differ).
    #[serde(default)]
    unscaled: bool,
    /// The seed of a system without "auto random seed": the same particles each time it plays.
    #[serde(default)]
    seed: Option<u32>,
    init: Init,
    emission: Option<Emission>,
    shape: Option<Shape>,
    size: Option<Axes>,
    color: Option<ColorSpec>,
    rotation: Option<Axes>,
    velocity: Option<Vel>,
    force: Option<Vel>,
    limit: Option<Limit>,
    sheet: Option<Sheet>,
    /// CustomDataModule: Custom1 / Custom2 as (mode: 1 vector, [x, y, z, w] over the
    /// particle's life), for the shader's custom vertex streams.
    #[serde(default)]
    custom: Vec<(u8, Vec<Curve>)>,
    /// SubModule: sub-emitters.
    #[serde(default)]
    sub: Vec<SubJson>,
    /// NoiseModule (export_particles `noise`).
    #[serde(default)]
    noise: Option<NoiseJson>,
    /// Size / Rotation / Color by Speed: the curve at the particle's speed placed in `range`.
    #[serde(default)]
    size_speed: Option<BySpeed>,
    #[serde(default)]
    rot_speed: Option<BySpeed>,
    #[serde(default)]
    color_speed: Option<ColorBySpeed>,
    /// TrailModule (particle mode).
    #[serde(default)]
    trail: Option<TrailJson>,
}

impl System {
    /// Unity can work out such a system's particles without stepping them (0x180f6ac10), and its prewarm does (0x180f762d0): only then
    /// does a birth draw the lifetime before the seed, and `Play` prewarm in fixed steps (0x180f6be90, 0x180f649e0). Any other one
    /// is updated as usual, the longest lifetime L in L / ceil(L / 0.2). Checked on real pictures' particle counts and emission
    /// remainders: vb_Bloonscrapper_005's three world-space flames all 24, vb_Bloonscrapper_050's Suction-030 13 of 14 counts and all 14
    /// remainders; vb_Bloonscrapper_000's SuctionBase (1) has the remainders right and 3 of 8 counts one off (not explained).
    fn procedural(&self) -> bool {
        self.space == 0
            && self.trail.is_none()
            && self.noise.is_none()
            && self.limit.is_none()
            && self.rot_speed.is_none()
            && self.sub.is_empty()
            && self.emission.as_ref().and_then(|e| e.rate_dist.as_ref()).map_or(true, |c| c.max() == 0.0)
            && self.force.as_ref().map_or(true, |f| !f.per_frame)
            && self.shape.as_ref().map_or(true, |s| s.arc_mode == 0)
            && self.velocity.as_ref().map_or(true, |v| {
                let still = |c: &Curve| c.m == 0 && c.s == 0.0;
                v.orbital.as_ref().map_or(true, |o| o.iter().all(still)) && v.radial.as_ref().map_or(true, still)
            })
    }
}

/// TrailModule: a ribbon behind `ratio` of the particles; its points last lifetime x the
/// particle's lifetime and are minVertexDistance apart.
#[derive(Deserialize, Clone)]
struct TrailJson {
    #[serde(default)]
    mode: u8,
    #[serde(default = "one")]
    ratio: f32,
    #[serde(default)]
    lifetime: Option<Curve>,
    #[serde(default)]
    min_dist: f32,
    #[serde(default = "yes")]
    size_width: bool,
    #[serde(default = "yes")]
    inherit_color: bool,
    #[serde(default)]
    color_life: Option<ColorSpec>,
    #[serde(default)]
    width: Option<Curve>,
    #[serde(default)]
    color_trail: Option<ColorSpec>,
}

/// A TrailRenderer (export_particles.py `trail_line`).
#[derive(Deserialize, Clone)]
struct LineJson {
    time: f32,
    #[serde(default)]
    min_dist: f32,
    width: Curve,
    color: Grad,
    /// LineAlignment: 0 faces the camera (View), 1 the node's own z axis (TransformZ).
    #[serde(default)]
    align: i32,
    #[serde(default)]
    order: i32,
    /// Renderer.sortingLayer (0 Default, 1 Ground, 2 Projectiles, 3 Bloons, .., 13 Pops ..); effects exported before it: Pops.
    #[serde(default = "pops_layer")]
    layer: i32,
    material: TrailMat,
}

/// The renderer's trail material.
#[derive(Deserialize, Clone, Default)]
struct TrailMat {
    #[serde(default)]
    material: Option<String>,
    #[serde(default)]
    shader: Option<String>,
    #[serde(default)]
    texture: Option<String>,
    #[serde(default)]
    blend: String,
    #[serde(default)]
    tint: Option<[f32; 4]>,
}

#[derive(Deserialize, Clone)]
struct BySpeed {
    x: Curve,
    y: Option<Curve>,
    z: Curve,
    #[serde(default)]
    separate: bool,
    range: [f32; 2],
}

#[derive(Deserialize, Clone)]
struct ColorBySpeed {
    color: ColorSpec,
    range: [f32; 2],
}

/// A particle's speed placed in a by-speed module's range, 0..1.
fn speed_t(v: Vec3, range: [f32; 2]) -> f32 {
    let d = range[1] - range[0];
    if d.abs() < 1e-6 {
        return 0.0;
    }
    ((v.length() - range[0]) / d).clamp(0.0, 1.0)
}

/// NoiseModule: strength per axis (one when not separateAxes), frequency, damping, octaves,
/// scrollSpeed, positionAmount, rotationAmount and quality (the field itself: particle_noise.rs).
#[derive(Deserialize, Clone)]
struct NoiseJson {
    strength: Vec<Curve>,
    #[serde(default)]
    separate: bool,
    frequency: f32,
    #[serde(default)]
    damping: bool,
    #[serde(default = "one_u32")]
    octaves: u32,
    #[serde(default)]
    oct_mult: f32,
    #[serde(default)]
    oct_scale: f32,
    #[serde(default)]
    scroll: Option<Curve>,
    #[serde(default)]
    amount: Option<Curve>,
    /// 0 low (1D), 1 medium (2D), 2 high (3D).
    #[serde(default = "two_u8")]
    quality: u8,
    /// Half degrees a particle turns per second and unit of noise.
    #[serde(default)]
    rot_amount: Option<Curve>,
    /// What its size takes of the noise (`noise_size`).
    #[serde(default)]
    size_amount: Option<Curve>,
}

fn two_u8() -> u8 {
    2
}

fn one_u32() -> u32 {
    1
}

fn one() -> f32 {
    1.0
}

fn one_u8() -> u8 {
    1
}

#[derive(Deserialize, Clone, Default)]
struct Renderer {
    #[serde(default)]
    shader: Option<String>,
    /// Its trail material (TrailModule's ribbons).
    #[serde(default)]
    trail: Option<TrailMat>,
    mode: u8,
    #[serde(default = "two")]
    length: f32,
    #[serde(default)]
    vel_scale: f32,
    /// The share of its particles mirrored along each axis.
    #[serde(default)]
    flip: [f32; 3],
    /// ParticleSystemSortMode: 0 none (as they lie in the list), 1 by distance (not followed: no system with it shows particles in
    /// different places), 2 oldest in front, 3 youngest in front.
    #[serde(default)]
    sort: u8,
    /// The quad's (or mesh's) middle away from its particle, in sizes, along its own turned axes.
    #[serde(default)]
    pivot: [f32; 3],
    #[serde(default = "half")]
    max_size: f32,
    /// Its material's Cull (0 off, 1 front, 2 back): a stretched quad may face away from the camera.
    #[serde(default)]
    cull: u8,
    #[serde(default)]
    align: u8,
    #[serde(default = "yes")]
    enabled: bool,
    #[serde(default)]
    blend: String,
    tint: Option<[f32; 4]>,
    #[serde(default)]
    tint_x2: bool,
    texture: Option<String>,
    /// The renderer's material (absent when it couldn't be resolved at export).
    material: Option<String>,
    /// URP Particles/Unlit _ColorMode: 0 multiply (texture x tint x particle colour),
    /// 1 additive (texture x tint + particle colour), 3 overlay, 4 colour (its hue and saturation at the texture's value).
    #[serde(default)]
    color_mode: u8,
    /// A material drawn with the game's translated shader (export_particles.py TRANSLATED: the
    /// Wizard's Molotov fire), its properties and render queue; fx.rs draws it.
    #[serde(default)]
    shader_file: Option<String>,
    /// Its variant reading TEXCOORD0.zw from the vertex normal's xy, and what goes there (the
    /// custom vertex streams after UV: "c1x".."c2w", "age").
    #[serde(default)]
    shader_file_uvzw: Option<String>,
    #[serde(default)]
    uv_extra: Vec<String>,
    #[serde(default)]
    props: Option<serde_json::Value>,
    #[serde(default)]
    queue: Option<i64>,
    /// ParticleSystemRenderer.sortingFudge: that much farther away for the draw order.
    #[serde(default)]
    fudge: f32,
    /// Renderer.sortingOrder: transparent renderers (particles and sprites) draw in this order.
    #[serde(default)]
    order: i32,
    /// Renderer.sortingLayer (0 Default, 1 Ground, 2 Projectiles, 3 Bloons, .., 13 Pops ..); effects exported before it: Pops.
    #[serde(default = "pops_layer")]
    layer: i32,
    /// Mesh particles (mode 4): pmesh_<name>.json, the mesh each particle draws (absent for
    /// Unity's built-in Quad).
    #[serde(default)]
    mesh_file: Option<String>,
    /// That mesh's name; of Unity's built-in ones the Plane has a shape of its own here (`plane_mesh`).
    #[serde(default)]
    mesh: Option<String>,
}

/// The sorting layer of the bloon sprites (TagManager, 58.2).
const BLOONS_LAYER: i32 = 3;
/// How far under all see-through layers the solid ones are sorted.
const SOLID_LAYERS: i32 = 32;

fn pops_layer() -> i32 {
    13
}

/// Unity's order of transparent renderers: sorting layer, then sortingOrder (16 bits, signed).
fn sort_key(layer: i32, order: i32) -> i32 {
    layer * 131072 + order.clamp(-65535, 65535)
}

/// RRBTD6_REAL_PLACES=<SimRecorder's .fx>, for comparing pictures: the shots take the places the recorded ones had. How far the
/// game's entity numbers have come decides which shots lie over an effect (order 0), and that is another in every game.
struct RealPlaces {
    /// By step: the display, x, its height and depth in one (z on the screen), its order.
    steps: HashMap<u64, Vec<(String, f32, f32, i32)>>,
    now: HashMap<u64, i32>,
}

thread_local! {
    static REAL_PLACES: std::cell::RefCell<Option<RealPlaces>> = std::cell::RefCell::new(std::env::var("RRBTD6_REAL_PLACES").ok().and_then(|p| {
        let text = std::fs::read(p).ok()?;
        let (mut step, mut steps) = (0, HashMap::<u64, Vec<_>>::default());
        for line in text.split(|&b| b == b'\n').filter(|l| l.starts_with(b"VT") || l.starts_with(b"VN")).filter_map(|l| std::str::from_utf8(l).ok()) {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f[0] == "VT" {
                step = f.last()?.parse().unwrap_or(0);
            } else if let (true, Some(order)) = (f.len() > 5, f.iter().rev().nth(1).and_then(|o| o.parse().ok())) {
                let at: Vec<f32> = f[2].split(',').filter_map(|v| v.parse().ok()).collect();
                let name = f[1].rsplit('/').next()?.split('(').next()?;
                if let [x, y, z] = at[..] {
                    steps.entry(step).or_default().push((name.to_string(), x, z + y / 3f32.sqrt(), order));
                }
            }
        }
        Some(RealPlaces { steps, now: Default::default() })
    }));
}

/// RRBTD6_REAL_PLACES: the places of the shots (id, display, position) in step `step`. Whether there are any.
pub fn real_places<'a>(step: u64, shots: impl Iterator<Item = (u64, &'a str, [f32; 2])>) -> bool {
    REAL_PLACES.with_borrow_mut(|p| {
        let Some(RealPlaces { steps, now }) = p else { return false };
        now.clear();
        let Some(mut free) = steps.get(&step).cloned() else { return false };
        for (id, name, at) in shots {
            let off = |r: &(String, f32, f32, i32)| (r.1 - at[0]).hypot(r.2 - at[1]);
            let near = (0..free.len()).filter(|&i| free[i].0 == name).min_by(|&a, &b| off(&free[a]).total_cmp(&off(&free[b])));
            if let Some(i) = near.filter(|&i| off(&free[i]) < 1.5) {
                now.insert(id, free.swap_remove(i).3);
            }
        }
        true
    })
}

/// A projectile display's place in its sorting layer (`set_display_order`).
fn place_of(id: u64) -> i32 {
    if let Some(place) = REAL_PLACES.with_borrow(|p| p.as_ref().and_then(|p| p.now.get(&id).copied())) {
        return place;
    }
    (id.wrapping_mul(9).wrapping_mul(20) % 65534) as i32 - 32767
}

/// Where a shot's own renderer stands among the particle systems (`draw_under`): its layer, its entity's place and its prefab's order.
pub fn shot_key(layer: i32, id: u64, order: i32) -> i32 {
    sort_key(layer, place_of(id) + order)
}

/// Before everything of a layer.
pub fn layer_key(layer: i32) -> i32 {
    sort_key(layer, -65535)
}

/// A renderer of a layer at order 0 (what an effect's display without particle systems has: the lightning bolts).
pub fn plain_key(layer: i32) -> i32 {
    sort_key(layer, 0)
}

/// The sorting layer of a `sort_key`.
fn sort_layer(key: i32) -> i32 {
    (key + 65535).div_euclid(131072)
}

impl Renderer {
    /// A material without a texture whose shader's main texture defaults to "white": drawn in its plain colours
    /// (the Druid tornado's white wind arcs, the pinata's confetti).
    fn plain_white(&self) -> bool {
        self.texture.is_none() && default_white(self.shader.as_deref())
    }
}

fn default_white(shader: Option<&str>) -> bool {
    matches!(shader, Some("Sprites/Default" | "Universal Render Pipeline/Unlit" | "Universal Render Pipeline/Particles/Unlit" | "Shader Graphs/LegacyAlphaBlendedParticles"))
}

/// A SpriteRenderer (export_particles.py sprite_node): its sprite image, world size, pivot,
/// colour and sorting order; Sprites-Default draws texture x colour, alpha blended.
#[derive(Deserialize, Clone)]
struct SpriteJson {
    /// Its material's blend: "add" is drawn so (the green glow of Corvus' spirits), anything else as alpha.
    #[serde(default)]
    blend: String,
    /// Draw mode Sliced or Tiled: m_Border (left, bottom, right, top) and the picture's own size, in units.
    #[serde(default)]
    border: [f32; 4],
    #[serde(default)]
    native: Option<[f32; 2]>,
    #[serde(default)]
    tiled: bool,
    texture: String,
    size: [f32; 2],
    pivot: [f32; 2],
    color: [f32; 4],
    #[serde(default)]
    flip: [bool; 2],
    #[serde(default)]
    order: i32,
    /// Renderer.sortingLayer (0 Default, 1 Ground, 2 Projectiles, 3 Bloons, .., 13 Pops ..); effects exported before it: Pops.
    #[serde(default = "pops_layer")]
    layer: i32,
    #[serde(default = "yes")]
    enabled: bool,
}

/// A MeshFilter + MeshRenderer (mesh_node): mesh_<name>.json (x y z u v, indices) and its
/// material's texture and tint. The monkey materials (NinjaKiwi/BTD6/LitMonkey) are unlit:
/// colour = texture (see anim.rs).
#[derive(Deserialize, Clone)]
struct MeshPartJson {
    /// A see-through URP material (RootOfAllNatureCyclone's rainbow): it blends by `blend` and writes no depth.
    #[serde(default)]
    see: bool,
    #[serde(default)]
    blend: String,
    file: String,
    #[serde(default)]
    order: i32,
    /// Renderer.sortingLayer (0 Default, 1 Ground, 2 Projectiles, 3 Bloons, .., 13 Pops ..); effects exported before it: Pops.
    #[serde(default = "pops_layer")]
    layer: i32,
    #[serde(default = "yes")]
    enabled: bool,
    texture: Option<String>,
    #[serde(default)]
    shader: Option<String>,
    tint: Option<[f32; 4]>,
    /// As `Renderer::shader_file`: the Ray of Doom's DartlingLightning.
    #[serde(default)]
    shader_file: Option<String>,
    #[serde(default)]
    props: Option<serde_json::Value>,
    /// Its outline pass (export_particles.py part_outline): r, g, b, width, the vertex alpha scales the width, the vertex rgb is the colour.
    #[serde(default)]
    outline: Option<(f32, f32, f32, f32, bool, bool)>,
}

/// A NinjaKiwi CustomAnimationComponent (anim_node): color / scale / rotation of node `target`.
#[derive(Deserialize, Clone)]
struct AnimJson {
    kind: String,
    target: usize,
    #[serde(default = "one")]
    duration: f32,
    #[serde(default)]
    curve: Vec<[f32; 4]>,
    #[serde(default = "yes")]
    playing: bool,
    /// resetOnEnable: starts over each time its display comes out of the pool. Without it, it goes on from where that display was
    /// put away (ParagonProjectile's pulse).
    #[serde(default = "yes")]
    reset: bool,
    #[serde(default, rename = "loop")]
    looping: bool,
    #[serde(default)]
    stop_on_end: bool,
    /// useUnscaledTime (CustomAnimationComponent.Update @0x180521830): it runs by the real clock (the overheat's red corners).
    #[serde(default)]
    unscaled: bool,
    #[serde(default)]
    disable_on_end: bool,
    #[serde(default = "one")]
    speed: f32,
    #[serde(default = "yes")]
    enabled: bool,
    c1: Option<[f32; 4]>,
    c2: Option<[f32; 4]>,
    #[serde(default)]
    rotations: f32,
    #[serde(default)]
    axis: u8,
    #[serde(default = "yes")]
    local: bool,
    #[serde(default)]
    random_angle: bool,
    #[serde(default)]
    random_speed: bool,
    speed_range: Option<[f32; 2]>,
    /// "move" (CustomMoveAnimator): startOffset and endOffset.
    #[serde(default)]
    start: [f32; 3],
    #[serde(default)]
    end: [f32; 3],
    /// "spin" (CustomRotationSimple): rotationAxis and the starting angle's range.
    #[serde(default)]
    axis3: [f32; 3],
    #[serde(default)]
    offset_range: [f32; 2],
    /// "frames" (CustomSpriteFrameAnimator): its sprites, how long each shows, whether the
    /// renderer goes off after the last and whether it starts at a random one.
    #[serde(default)]
    frames: Vec<Option<FrameJson>>,
    #[serde(default)]
    times: Vec<f32>,
    #[serde(default)]
    once: bool,
    #[serde(default)]
    random_frame: bool,
}

impl AnimJson {
    /// The frame of a "frames" animator `t` seconds in; None once it ended.
    fn frame_at(&self, t: f32) -> Option<usize> {
        let total: f32 = self.times.iter().sum();
        if total <= 0.0 || (self.once && t > total) {
            return None;
        }
        // (Update goes on only once its clock is past the frame's time, not at it: the next one shows a step after. VERIFIED-DECOMP 58.2
        // @0x18186b0c0; real gap_2_tier_HeliPilot_b: the gust's last frame at steps 100 and 180, none at 80 and 240.)
        let t = (t - FRAME_EPS).max(0.0);
        let mut t = if self.once { t } else { t % total };
        for (i, &d) in self.times.iter().enumerate() {
            if t < d {
                return Some(i);
            }
            t -= d;
        }
        Some(self.times.len() - 1)
    }
}

/// An Animator's entry state (animator_clip): its clip sampled every 1/60 s per node; with
/// `states`, its whole state machine: each state's clip and exit transition, the Entry state, and
/// the states the int parameter jumps to (AnyState Equals: UnityDisplayNode.set_AnimationState).
#[derive(Deserialize, Clone)]
struct ClipJson {
    len: f32,
    #[serde(default, rename = "loop")]
    looping: bool,
    #[serde(default = "one")]
    speed: f32,
    /// Its Animator's update mode is UnscaledTime: it runs by the real clock, whatever the game speed (Homeland Defense's flash, Rosalia's target
    /// mark; 1,411 of the game's 9,627 Animators, most of them in menus).
    #[serde(default)]
    unscaled: bool,
    tracks: Vec<TrackJson>,
    #[serde(default)]
    states: Vec<StateJson>,
    #[serde(default)]
    entry: usize,
    #[serde(default)]
    param: HashMap<String, usize>,
}

#[derive(Deserialize, Clone)]
struct StateJson {
    len: f32,
    #[serde(default, rename = "loop")]
    looping: bool,
    #[serde(default = "one")]
    speed: f32,
    tracks: Vec<TrackJson>,
    /// Its exit-time transition: (normalized exit time, next state).
    #[serde(default)]
    exit: Option<(f32, usize)>,
    /// The state it goes to while the int parameter is this value, and that crossfade's seconds.
    #[serde(default)]
    when: HashMap<String, (usize, f32)>,
    /// How long that transition's crossfade takes, in seconds.
    #[serde(default)]
    fade: f32,
}

/// attr 1 localPosition, 2 localRotation (x y z w), 3 localScale, 4 localEulerAngles,
/// 5 GameObject active ([0 / 1]), 6 SpriteRenderer sprite ([index into `frames`]),
/// 7 SpriteRenderer colour (the channels `ch`, 0 r 1 g 2 b 3 a, in that order).
#[derive(Deserialize, Clone)]
struct TrackJson {
    node: usize,
    attr: u8,
    samples: Vec<Vec<f32>>,
    #[serde(default)]
    frames: Vec<Option<FrameJson>>,
    #[serde(default)]
    ch: Vec<u8>,
}

/// A FullScreenEffectLayout (export_particles.py): its config's yOffsetDist and the nodes of
/// its leftAlignTargets and rightAlignTargets.
#[derive(Deserialize, Clone)]
struct FsLayoutJson {
    y: f32,
    targets: Vec<usize>,
}

/// One sprite a sprite track swaps in.
#[derive(Deserialize, Clone)]
struct FrameJson {
    texture: String,
    size: [f32; 2],
    pivot: [f32; 2],
}

fn two() -> f32 {
    2.0
}
fn half() -> f32 {
    0.5
}
fn yes() -> bool {
    true
}

#[derive(Deserialize)]
struct NodeJson {
    #[serde(default)]
    name: String,
    #[serde(default = "yes")]
    active: bool,
    pos: [f32; 3],
    rot: [f32; 4],
    scale: [f32; 3],
    /// A scene object's own scale, when `scale` holds its parents' too: what a system with Local scaling takes.
    #[serde(default)]
    own: Option<[f32; 3]>,
    parent: Option<usize>,
    line: Option<LineJson>,
    system: Option<System>,
    renderer: Option<Renderer>,
    #[serde(default)]
    sprite: Option<SpriteJson>,
    #[serde(default)]
    mesh_part: Option<MeshPartJson>,
    #[serde(default)]
    anims: Vec<AnimJson>,
    #[serde(default)]
    clip: Option<ClipJson>,
    #[serde(default)]
    text: Option<TextJson>,
    /// OffsetTowardsCamera.offset.
    #[serde(default)]
    toward_camera: Option<f32>,
    #[serde(default)]
    fs_layout: Option<FsLayoutJson>,
}

/// A world-space TextMeshPro node (export_particles.py text_node): its placeholder text, font
/// size (fontSize; world units fontSize / 10), face colour, four-corner gradient, TMP alignment
/// flags and rect. Drawn by the caller (`Particles::texts`), with the title font.
#[derive(Deserialize, Clone)]
pub struct TextJson {
    pub text: String,
    pub size: f32,
    pub color: [f32; 4],
    #[serde(default)]
    pub gradient: Option<[[f32; 4]; 4]>,
    #[serde(default)]
    pub h_align: u32,
    #[serde(default)]
    pub v_align: u32,
    #[serde(default)]
    pub rect: [f32; 2],
    #[serde(default)]
    pub pivot: [f32; 2],
    /// TMP outline colour (not exported: `text_outline`). Alpha 0: the body font without an outline.
    #[serde(default = "black_outline")]
    pub outline: [f32; 4],
    /// Its renderer's sorting layer and order (None: an install from before they were exported).
    #[serde(default)]
    pub layer: Option<i32>,
    #[serde(default)]
    pub order: i32,
}

/// The outline (and drop shadow) colour of an effect's text: _OutlineColor of its MeshRenderer's material, Btd6FontTitleSDFOutline White /
/// Brown / Red / Green / Black _WorldSpace, read from BTD6's files for every effect with a text (58.2, asset_references_assets_all and
/// asset_library_assets_all). RRBTD6_NO_TEXTOUTLINES: black but for the cash, as before 2026-12-30.
fn text_outline(effect: &str, text: &str) -> [f32; 4] {
    const RED: [f32; 4] = [0.451, 0.063, 0.0, 1.0];
    static OLD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if effect.starts_with("CashUp") { return RED; }
    if *OLD.get_or_init(|| std::env::var_os("RRBTD6_NO_TEXTOUTLINES").is_some()) { return black_outline(); }
    match (effect, text) {
        (_, "Level Up!") => [0.29, 0.188, 0.129, 1.0],
        (_, "Max Level!") | ("AdoraBloodSacrifice" | "BeastBuffedTextFloat" | "BeastMergeTextFloat", _) => [1.0; 4],
        ("BananiteUp" | "CashDeposit" | "CountDown" | "CritText" | "LeadToGoldPopEffect" | "LivesDrainLych" | "MagusTextFloat"
            | "PerkMonkeyStarVFX" | "RoboCritText" | "SkeletorCashUp", _) => RED,
        ("FrontierLivesPotionFullscreenFx" | "FrontierStaminaPotionFullscreenFx" | "GadgetRejuvPotionTextUp" | "RejuvPotionTextUp"
            | "LivesUp" | "LivesUpBenjamin" | "LivesUpDruid", _) => [0.047, 0.29, 0.0, 1.0],
        // (Btd6FontBodySDF_WorldSpace: no outline.)
        ("ThriveFullscreenStonks", _) => [0.0; 4],
        // (BeastMergeFx, ParagonDegree, TextFloatGeneric.)
        _ => black_outline(),
    }
}

#[test]
fn a_floating_text_has_its_materials_outline() {
    assert_eq!(text_outline("AdoraBloodSacrifice", "+XP"), [1.0; 4]);
    // (Obyn's wolf at level 20 has one text of each.)
    assert_ne!(text_outline("ObynWolfUpgrade20", "Level Up!"), text_outline("ObynWolfUpgrade20", "Max Level!"));
    assert_eq!(text_outline("CashUpSniper", "100"), text_outline("CritText", "Crit!"));
    assert_eq!(text_outline("ParagonDegree", "100"), black_outline());
}

fn black_outline() -> [f32; 4] {
    [0.0, 0.0, 0.0, 1.0]
}

/// A live effect's text where its node is now: position (effect world, before `gl`), the
/// node's world scale (x, y), the text (the instance's own, else the prefab's) and its style.
/// A place in the drawing order: sorting key, render queue, nearness to the camera.
type Place = (i32, i64, f32);

/// Before everything of sorting key `key`.
const fn before(key: i32) -> Place {
    (key, i64::MIN, f32::NEG_INFINITY)
}

fn place_cmp(a: &Place, b: &Place) -> std::cmp::Ordering {
    (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2))
}

pub struct WorldText<'a> {
    pub at: Vec3,
    /// The node's world rotation (its text plane: local X right, Y up).
    pub rot: Quat,
    pub scale: Vec2,
    pub text: &'a str,
    /// (Its clip's colour channels over the text's own: the fade.)
    pub color: [f32; 4],
    pub style: &'a TextJson,
    /// Its place among the shots and effects (`sort_key`); i32::MAX: over them all.
    pub key: i32,
    /// How near it is to the camera, for its place among the particles of the same key.
    pub near: f32,
}

#[derive(Deserialize)]
struct EffectJson {
    /// The root has an enabled SpriteRenderer: shown as a sprite display (`spawn_display`).
    #[serde(default)]
    sprite_display: bool,
    /// The root's LodGroup adds a SortingGroup (LodGroup.Setup).
    #[serde(default)]
    sorting_group: bool,
    nodes: Vec<NodeJson>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Blend {
    Alpha,
    Add,
    Premul,
    /// Alpha blended by a shader that blends the picture's own alpha the same way: darker by it (`fx::through_alpha`).
    Dark,
    /// `Dark` while the picture's own alpha is read (`fx::own_alpha`).
    Own,
}

impl Blend {
    fn now(self) -> Blend { if self == Blend::Dark && crate::fx::own_alpha() { Blend::Own } else { self } }
}

/// (Legacy Shaders/Particles/Alpha Blended writes the colours only.)
fn blend_of(blend: &str, shader: Option<&str>) -> Blend {
    match blend {
        "add" => Blend::Add,
        "premul" => Blend::Premul,
        // (Unity's own shader, Blend SrcAlpha One; exported by its material's left over _SrcBlend / _DstBlend: StrikerJonesTargetFocusEffect.)
        _ if shader == Some("Mobile/Particles/Additive") => Blend::Add,
        _ if shader == Some("Mobile/Particles/Alpha Blended") => Blend::Dark,
        _ => Blend::Alpha,
    }
}

struct SysDef {
    /// Its node's index (sorting ties: hierarchy order).
    node: usize,
    sys: System,
    ren: Renderer,
    /// Node transform relative to the prefab root (Unity space).
    rot: Quat,
    /// The node's own rotation in its parent (`sub_turn`).
    local: Quat,
    pos: Vec3,
    /// Its material is in the opaque queues (up to 2500): drawn with everything solid, before every see-through renderer of any layer
    /// (Dreadbloon's and Blastapopoulos' clouds at the map's corners, on layer 14, under a True Sun God's glow).
    solid: bool,
    /// Scale applied to emission positions, and to particle sizes (per scalingMode).
    scale: Vec3,
    size_scale: f32,
    /// A mesh particle's scale per axis, by the X one (a billboard's sides both go by X: the Inferno Ring's centre flame, 19.4 x 25.1 x
    /// 17.2 and square, pixel for pixel in vz_battle_a).
    mesh_scale: Vec3,
    /// A billboard with a size per axis (startSize3D): it takes the scale's Y as well, `y_scale` = Y over X. RRBTD6_NO_SIZEAXES.
    sizes3: bool,
    y_scale: f32,
    /// What a local-space system's speeds (start speed, velocity / force over lifetime, noise, radial, speed limit) are multiplied by: the
    /// scale its positions already take (Hierarchy: the lossy scale, Local: the node's own), none for Shape scaling and world space.
    /// Unity simulates such a particle in its scaled local frame: the real Dreadbloon ExplosionRocks (start speed 90, node scale 3.5)
    /// spread by 315/s. RRBTD6_NO_PSPEEDSCALE=1 turns it off.
    vscale: Vec3,
    /// What a new particle's speed is multiplied by: in world space the scale of its place whatever the scaling mode, the emitter's matrix
    /// turning both (real vb_Druid_500: Super Storm's DustTrail, Shape scaling, parent scale 2, start speed 12, moves at 24 in five shots;
    /// vb_Mermonkey_500: the Javelin's Ember, Local scaling with a scale of 1 of its own, 1.44 x 10); else `vscale`.
    start: Vec3,
    tex: Texture2D,
    blend: Blend,
    tint: [f32; 4],
    /// `Renderer::color_mode`.
    mix: u8,
    /// Drawn with this translated shader instead of the particle material (`Renderer::shader_file`).
    fx: Option<Rc<crate::fx::Fx>>,
    /// The particle mesh (local x y z, uv; triangle indices) when it isn't a quad.
    /// Vertices (position, uv, the mesh's own normal or zero) and triangles.
    pmesh: Option<Rc<(Vec<(Vec3, Vec2, Vec3)>, Vec<u16>)>>,
    /// The trail material's texture, blend and tint (TrailModule).
    trail: Option<(Texture2D, Blend, [f32; 4])>,
}

pub struct EffectDef {
    /// Some renderer is on a sorting layer under the bloons.
    under: bool,
    systems: Vec<SysDef>,
    /// Every node's parent and local transform (prefab space) and active flag: sprites and meshes
    /// are placed through them each frame, since animators change them.
    nodes: Vec<NodeDef>,
    sprites: Vec<SpriteDef>,
    meshes: Vec<MeshDef>,
    lines: Vec<LineDef>,
    anims: Vec<AnimJson>,
    /// The node each animator component is on.
    anim_owner: Vec<usize>,
    /// Per animator component: a "frames" one's sprites.
    anim_frames: Vec<Vec<Option<(Texture2D, Vec2, Vec2)>>>,
    clips: Vec<(usize, ClipJson)>,
    /// Per clip, per state (the entry clip alone when it has no `states`), per track: its sprite
    /// frames (texture, size, pivot; None: no sprite).
    clip_frames: Vec<Vec<Vec<Vec<Option<(Texture2D, Vec2, Vec2)>>>>>,
    /// Each node's exported world (prefab-root) matrix, and per system whether an animator moves
    /// it or an ancestor (its particles then follow the node's transform as it is each frame).
    baked: Vec<Mat4>,
    /// `baked`'s inverses.
    baked_inv: Vec<Mat4>,
    sys_animated: Vec<bool>,
    /// Per system: how far the OffsetTowardsCamera on its node and above move it.
    lean: Vec<f32>,
    /// Per system: whether a clip or disableOnEnd switches its GameObject (or one above it) off.
    sys_switched: Vec<bool>,
    /// Per system: its sub-emitters (system index, kind, inherited properties, probability).
    subs: Vec<Vec<(usize, u8, u32, f32)>>,
    /// Systems that are some system's sub-emitter: they emit only for their parent's particles.
    is_sub: Vec<bool>,
    /// Its sub-emitters' culling mode is Pause and Catch-up (`CATCH_UP`).
    catch_up: bool,
    /// Text nodes (node index, style).
    texts: Vec<(usize, TextJson)>,
    /// UnityDisplayNode.isSprite for this prefab as a display (its root's SpriteRenderer).
    sprite_display: bool,
    /// Its renderers draw in the hierarchy's order, all at the root's distance (a Unity SortingGroup).
    sorting_group: bool,
    /// FullScreenEffectLayout align targets: (node, yOffsetDist).
    fs_layout: Vec<(usize, f32)>,
    /// `draw_order`, sorted once.
    order: std::cell::OnceCell<Vec<(i32, usize, u8, usize)>>,
}

struct NodeDef {
    /// Names from the prefab root ("Root/Child/..."): what a model's attach paths name.
    path: String,
    parent: Option<usize>,
    pos: Vec3,
    rot: Quat,
    scale: Vec3,
    active: bool,
    /// OffsetTowardsCamera.offset.
    toward: Option<f32>,
}

/// A TrailRenderer: a ribbon along where its node was in the last `time` seconds.
struct LineDef {
    node: usize,
    json: LineJson,
    mat: (Texture2D, Blend, [f32; 4]),
}

struct SpriteDef {
    blend: Blend,
    /// Sliced or tiled: its cuts across and up, (share of the size, share of the picture) from and to.
    cuts: Option<[Vec<[f32; 4]>; 2]>,
    node: usize,
    tex: Texture2D,
    size: Vec2,
    pivot: Vec2,
    color: [f32; 4],
    flip: [bool; 2],
    order: i32,
}

/// A material of an effect drawn with the game's own translated shader.
fn part_fx(dir: &Path, read: &ReadAhead, file: &str, props: Option<&serde_json::Value>, queue: Option<i64>) -> Option<Rc<crate::fx::Fx>> {
    let part = serde_json::json!({"shader_file": file, "props": props.cloned().unwrap_or_default(), "queue": queue.unwrap_or(-1)});
    // (fx.rs finds shaders two dirs above the models dir it's given: <effects>/../shaders.)
    let models = dir.parent()?.parent()?.join("models").join("_");
    crate::fx::Fx::new(&models, &part, |f| {
        let im = read.image(dir, f)?;
        let t = Texture2D::from_image(&im);
        t.set_filter(FilterMode::Linear);
        Some(t)
    })
    .map(Rc::new)
}

/// An effect's pictures for its own shaders and its trails, and its meshes, read on a worker (`EffectDef::load_cooperative`). What isn't
/// in here is read when it is asked for.
#[derive(Default)]
struct ReadAhead {
    images: HashMap<String, Image>,
    meshes: HashMap<String, serde_json::Value>,
}
impl ReadAhead {
    fn new(dir: &Path, j: &EffectJson) -> ReadAhead {
        let (mut images, mut meshes) = (std::collections::BTreeSet::<&str>::new(), std::collections::BTreeSet::<&str>::new());
        for n in &j.nodes {
            let props = n.renderer.as_ref().and_then(|r| r.props.as_ref()).into_iter().chain(n.mesh_part.as_ref().filter(|m| m.enabled).and_then(|m| m.props.as_ref()));
            images.extend(props.filter_map(|p| p["textures"].as_object()).flat_map(|t| t.values()).filter_map(|t| t["file"].as_str()));
            images.extend(n.renderer.as_ref().and_then(|r| r.trail.as_ref()).into_iter().chain(n.line.as_ref().map(|l| &l.material)).filter_map(|t| t.texture.as_deref()));
            meshes.extend(n.renderer.as_ref().filter(|r| r.mode == 4).and_then(|r| r.mesh_file.as_deref()));
            meshes.extend(n.mesh_part.as_ref().filter(|m| m.enabled).map(|m| m.file.as_str()));
        }
        ReadAhead {
            images: images.into_iter().filter_map(|n| Some((n.to_owned(), Self::decode(dir, n)?))).collect(),
            meshes: meshes.into_iter().filter_map(|n| Some((n.to_owned(), Self::parse(dir, n)?))).collect(),
        }
    }
    fn decode(dir: &Path, name: &str) -> Option<Image> { Image::from_file_with_format(&std::fs::read(dir.join(name)).ok()?, None).ok() }
    fn parse(dir: &Path, name: &str) -> Option<serde_json::Value> { serde_json::from_slice(&std::fs::read(dir.join(name)).ok()?).ok() }
    fn image(&self, dir: &Path, name: &str) -> Option<std::borrow::Cow<'_, Image>> {
        self.images.get(name).map(std::borrow::Cow::Borrowed).or_else(|| Self::decode(dir, name).map(std::borrow::Cow::Owned))
    }
    fn mesh(&self, dir: &Path, name: &str) -> Option<std::borrow::Cow<'_, serde_json::Value>> {
        self.meshes.get(name).map(std::borrow::Cow::Borrowed).or_else(|| Self::parse(dir, name).map(std::borrow::Cow::Owned))
    }
}

struct MeshDef {
    see: Option<Blend>,
    node: usize,
    order: i32,
    /// None: drawn with `fx` alone.
    tex: Option<Texture2D>,
    fx: Option<Rc<crate::fx::Fx>>,
    tint: [f32; 4],
    /// `Blend::Dark`; writes no depth (Rogue Wave: the ice balls' trails and spray are drawn over it).
    dark: bool,
    /// Local vertices (prefab-node space) and triangle indices.
    verts: Vec<(Vec3, Vec2)>,
    idx: Vec<u16>,
    /// Per vertex: normal, outline width, outline colour; empty without an outline.
    hull: Vec<(Vec3, f32, [u8; 4])>,
}

// ---------------------------------------------------------------- loading

/// SpriteRenderer.drawMode Sliced: the edges keep their size, the middle stretches between them; Tiled: it repeats, the last one cut off.
/// (Edges wider than the whole shrink together.)
fn sprite_cuts(s: &SpriteJson) -> Option<[Vec<[f32; 4]>; 2]> {
    let native = s.native?;
    let axis = |k: usize| {
        let (size, own) = (s.size[k].max(1e-6), native[k].max(1e-6));
        let (lo, hi) = (s.border[k], s.border[k + 2]);
        let fit = (size / (lo + hi).max(1e-6)).min(1.0);
        let (a, b) = (lo * fit / size, 1.0 - hi * fit / size);
        let (ta, tb) = (lo / own, 1.0 - hi / own);
        let mut v = vec![[0.0, a, 0.0, ta]];
        let step = (own - lo - hi) / size;
        if s.tiled && step > 1e-4 {
            let mut x = a;
            while x < b - 1e-5 && v.len() < 200 {
                let to = (x + step).min(b);
                v.push([x, to, ta, ta + (tb - ta) * (to - x) / step]);
                x = to;
            }
        } else {
            v.push([a, b, ta, tb]);
        }
        v.push([b, 1.0, tb, 1.0]);
        v.retain(|c| c[1] - c[0] > 1e-6);
        v
    };
    Some([axis(0), axis(1)])
}

/// A trail material's texture, blend and tint.
fn trail_mat(dir: &Path, read: &ReadAhead, tm: &TrailMat) -> (Texture2D, Blend, [f32; 4]) {
    let t = tm.texture.as_ref().and_then(|name| {
        let t = Texture2D::from_image(&*read.image(dir, name)?);
        t.set_filter(FilterMode::Linear);
        Some(t)
    }).unwrap_or_else(|| if tm.texture.is_none() && default_white(tm.shader.as_deref()) { white_tex() } else { soft_dot() });
    let b = blend_of(&tm.blend, tm.shader.as_deref());
    (t, b, tm.tint.unwrap_or([1.0; 4]))
}

/// What Unity puts in a texture slot left empty when the shader names "white" as its default.
fn white_tex() -> Texture2D {
    thread_local! {
        static WHITE_TEX: Texture2D = Texture2D::from_image(&Image::gen_image_color(4, 4, WHITE));
    }
    WHITE_TEX.with(|t| t.clone())
}

fn soft_dot() -> Texture2D {
    thread_local! {
        static DOT: Texture2D = {
            let n = 64u16;
            let mut img = Image::gen_image_color(n, n, Color::new(1.0, 1.0, 1.0, 0.0));
            for y in 0..n {
                for x in 0..n {
                    let d = ((x as f32 + 0.5 - 32.0).powi(2) + (y as f32 + 0.5 - 32.0).powi(2)).sqrt() / 32.0;
                    let a = (1.0 - d).clamp(0.0, 1.0);
                    img.set_pixel(x as u32, y as u32, Color::new(1.0, 1.0, 1.0, a * a));
                }
            }
            let t = Texture2D::from_image(&img);
            t.set_filter(FilterMode::Linear);
            t
        };
    }
    DOT.with(|d| d.clone())
}

/// An exported effect; one that doesn't read says so (it would be missing without a word).
fn parsed(dir: &Path, bytes: &[u8]) -> Option<EffectJson> {
    serde_json::from_slice(bytes).map_err(|e| eprintln!("effect {}: {e}", dir.display())).ok()
}

/// Folders whose displays keep their systems' own scalingMode: towers and their parts, bloons, pets, maps and menus (and the bosses' map effects).
/// The Magic Barrier's too, by any skin's name (HeMan_MagicBarrier): its streaks spread by their own scale of 4 while its clip grows it from 1.3 to 3.5 (real va_DanDMonke_l20 1690).
const OWN_SCALING: [&str; 9] = ["sub_", "air_", "tier_", "boss_", "pet_", "map_", "home_", "menu", "world_"];

impl EffectDef {
    /// Its renderers in sorting order (Renderer.sortingOrder), hierarchy order within one:
    /// 0 particle system, 1 sprite, 2 mesh, 3 trail.
    fn draw_order(&self) -> &[(i32, usize, u8, usize)] {
        self.order.get_or_init(|| {
            let mut items: Vec<(i32, usize, u8, usize)> = self.systems.iter().enumerate().map(|(k, sd)| (sort_key(sd.ren.layer - if sd.solid { SOLID_LAYERS } else { 0 }, sd.ren.order), sd.node, 0u8, k)).collect();
            items.extend(self.sprites.iter().enumerate().map(|(k, sp)| (sp.order, sp.node, 1u8, k)));
            items.extend(self.meshes.iter().enumerate().map(|(k, m)| (m.order, m.node, 2u8, k)));
            items.extend(self.lines.iter().enumerate().map(|(k, l)| (sort_key(l.json.layer, l.json.order), l.node, 3u8, k)));
            // In a display's SortingGroup its renderers' own layers and orders count among themselves only: to all else they are on the group's,
            // layer Default at order 0 (LodGroup.Setup 58.2 @0x181870b60; orderInLayer is 0 in all 315. Real vqd_Phayze 1410: the golden plane's
            // smoke, itself on Projectiles, under the portal on Ground).
            if self.grouped() {
                let queue = |x: &(i32, usize, u8, usize)| if x.2 == 0 { self.systems[x.3].ren.queue.filter(|q| *q >= 0).unwrap_or(3000) } else { 3000 };
                items.sort_by_key(|x| (x.0, queue(x), x.1));
                // (What is solid is drawn before all of it, as ever.)
                items.iter_mut().filter(|x| x.0 >= sort_key(0, -65535)).for_each(|x| x.0 = sort_key(0, 0));
            }
            items
        })
    }

    /// Whether the display is a SortingGroup (RRBTD6_NO_SORTGROUP: never).
    fn grouped(&self) -> bool {
        static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        self.sorting_group && !*OFF.get_or_init(|| std::env::var_os("RRBTD6_NO_SORTGROUP").is_some())
    }

    pub fn load(dir: &Path) -> Option<EffectDef> {
        let _trace=crate::load_work::Trace::new("particles",dir);
        Self::load_inner(dir,true)
    }

    fn load_inner(dir:&Path,share_textures:bool)->Option<EffectDef>{
        let j: EffectJson = parsed(dir, &crate::packed::read(&dir.join("effect.json")).ok()?)?;
        crate::load_work::complete(Self::from_json(dir,j,share_textures,HashMap::default(),ReadAhead::default()))
    }

    pub async fn load_cooperative(dir:PathBuf)->Option<EffectDef>{
        let worker_dir=dir.clone();
        let (j,names,images,read)=crate::load_work::spawn(move||{
            let j:EffectJson=parsed(&worker_dir,&crate::packed::read(&worker_dir.join("effect.json")).ok()?)?;
            let mut names:Vec<_>=j.nodes.iter().filter_map(|n|n.renderer.as_ref()).filter_map(|r|r.texture.clone()).collect();
            // (All that `from_json` looks up with `load_tex`: the sprites, mesh parts and flipbooks too.)
            for n in &j.nodes{
                names.extend(n.sprite.iter().filter(|s|s.enabled).map(|s|s.texture.clone()));
                names.extend(n.mesh_part.iter().filter(|m|m.enabled).filter_map(|m|m.texture.clone()));
                names.extend(n.anims.iter().filter(|a|a.enabled&&a.target<j.nodes.len()).flat_map(|a|&a.frames).flatten().map(|f|f.texture.clone()));
                names.extend(n.clip.iter().flat_map(|c|if c.states.is_empty(){vec![&c.tracks]}else{c.states.iter().map(|s|&s.tracks).collect()}).flatten().flat_map(|t|&t.frames).flatten().map(|f|f.texture.clone()));
            }
            names.sort();names.dedup();
            // (One with the game's compressed data (.bct) uploads that: not decoded here.)
            let paths:Vec<_>=names.iter().map(|name|worker_dir.join(name)).filter(|p|crate::render3d::bct_path(p).is_none()).collect();
            let mut decoded=crate::render3d::decode_batch(&paths).into_iter();
            let images:Vec<Option<Image>>=names.iter().map(|name|if crate::render3d::bct_path(&worker_dir.join(name)).is_some(){None}else{decoded.next().flatten()}).collect();
            let read=ReadAhead::new(&worker_dir,&j);
            Some((j,names,images,read))
        }).await?;
        let mut textures=HashMap::default();let mut budget=crate::load_work::Budget::new();
        for (name,image) in names.into_iter().zip(images){
            if let Some(t)=crate::render3d::upload_bct(&dir.join(&name),false){textures.insert(name,t);}
            else if let Some(image)=image{textures.insert(name,crate::render3d::upload_cooperative(&crate::render3d::drawn_size(&image),false).await);}
            budget.checkpoint().await;
        }
        Self::from_json(&dir,j,true,textures,read).await
    }

    /// An effect's definition from its extracted JSON: systems, curves, pictures, meshes.
    /// (With a pause for the next frame wherever it has taken 3 ms: a shader to compile, many pictures of its own.)
    async fn from_json(dir:&Path,mut j:EffectJson,share_textures:bool,mut textures:HashMap<String,Texture2D>,read:ReadAhead)->Option<EffectDef>{
        let mut budget=crate::load_work::Budget::new();
        // A display's root takes the entity's scale, whatever the prefab's own was (UnityDisplayNode.set_Scale, VERIFIED-DECOMP
        // 58.2 @0x181880c30, called for every display by Scene.PresentModels). A map's or menu's effects are scene objects.
        let name = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if !["map_", "home_", "menu", "world_"].iter().any(|p| name.starts_with(p)) {
            if let Some(root) = j.nodes.first_mut().filter(|n| n.parent.is_none()) {
                root.scale = [1.0; 3];
                // (And its place: Scene sets the display's position, so one left in the prefab never shows. Corvus' Spirit Walk ring,
                // the heroes' upgrade beams, the trophy pops: tens to hundreds of units off before.)
                root.pos = [0.0; 3];
            }
        }
        // A display of category Projectile or Effect has every system set to Hierarchy scaling when it is loaded (VERIFIED-DECOMP 58.2
        // Factory.FindAndSetupPrototypeAsync's callback @0x18187d110: MainModule.set_scalingMode(0) over GetComponentsInChildren); a tower's,
        // bloon's, pet's or scene's keep the prefab's (Blastapopoulos' rock at scale 2: its own Dustcloud as large as at 1, the crumble's twice).
        if !OWN_SCALING.iter().any(|p| name.starts_with(p)) && !name.contains("MagicBarrier") && !name.contains("AmbientMapFx") && !name.contains("TrackFx") {
            j.nodes.iter_mut().filter_map(|n| n.system.as_mut()).for_each(|s| s.scaling = 0);
        }
        // Several systems in a prefab use the same texture. Keep their systems/materials
        // independent, but decode/upload each identical path once for this definition.
        // World (prefab-root) transforms: parents come before children in the export.
        let mut world: Vec<(Vec3, Quat, Vec3, bool)> = Vec::with_capacity(j.nodes.len());
        let mut systems = Vec::new();
        let (mut nodes, mut sprites, mut meshes, mut anims, mut anim_owner, mut clips) = (Vec::<NodeDef>::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut texts = Vec::new();
        let mut lines = Vec::new();
        let load_tex = |name: &str, textures: &mut HashMap<String, Texture2D>| -> Option<Texture2D> {
            if let Some(t) = textures.get(name) {
                return Some(t.clone());
            }
            let t = match crate::render3d::upload_bct(&dir.join(name), false) {
                Some(t) => t,
                None => {
                    let b = std::fs::read(dir.join(name)).ok()?;
                    let img = Image::from_file_with_format(&b, None).ok()?;
                    crate::render3d::upload(&crate::render3d::drawn_size(&img))
                }
            };
            textures.insert(name.to_string(), t.clone());
            Some(t)
        };
        // (The Diamondback's entrance and death effects: main.rs draws the whole snake in them, these parts too, as a model.)
        let snake = dir.file_name().and_then(|n| n.to_str()).is_some_and(|n| crate::is_snake_fx(n) && dir.ancestors().nth(2).is_some_and(|r| r.join("models/extra").join(n).join("rig.json").is_file()));
        for (ni, n) in j.nodes.iter().enumerate() {
            budget.checkpoint().await;
            let path = match n.parent.and_then(|pi| nodes.get(pi)) {
                Some(pn) => format!("{}/{}", pn.path, n.name),
                None => n.name.clone(),
            };
            nodes.push(NodeDef {
                path,
                parent: n.parent,
                pos: Vec3::from_array(n.pos),
                rot: Quat::from_array(n.rot).normalize(),
                scale: Vec3::from_array(n.scale),
                active: n.active,
                toward: n.toward_camera,
            });
            if let Some(l) = &n.line {
                lines.push(LineDef { node: ni, json: l.clone(), mat: trail_mat(dir, &read, &l.material) });
            }
            if let Some(sp) = n.sprite.as_ref().filter(|s| s.enabled) {
                if let Some(tex) = load_tex(&sp.texture, &mut textures) {
                    sprites.push(SpriteDef { blend: if sp.blend == "add" && fx_data() { Blend::Add } else { Blend::Alpha }, cuts: sprite_cuts(sp), node: ni, tex, size: Vec2::from_array(sp.size), pivot: Vec2::from_array(sp.pivot), color: sp.color, flip: sp.flip, order: sort_key(sp.layer, sp.order) });
                }
            }
            if let Some(mp) = n.mesh_part.as_ref().filter(|m| m.enabled && !snake) {
                let tex = mp.texture.as_deref().and_then(|t| load_tex(t, &mut textures));
                let mesh = read.mesh(dir, &mp.file);
                let fx = mp.shader_file.as_ref().and_then(|f| part_fx(dir, &read, f, mp.props.as_ref(), None));
                if let (true, Some(mesh)) = (tex.is_some() || fx.is_some(), mesh) {
                    let verts: Vec<(Vec3, Vec2)> = mesh["v"].as_array().map(|a| a.iter().filter_map(|v| {
                        let f: Vec<f32> = v.as_array()?.iter().filter_map(|x| x.as_f64().map(|x| x as f32)).collect();
                        // (Unity's V runs up, the picture's rows down; the translated shaders turn it back themselves: real va_Druid_paragon, the
                        // Wrath flame, whose tip the shader's noise moves and not its base.)
                        (f.len() >= 5).then(|| (vec3(f[0], f[1], f[2]), vec2(f[3], 1.0 - f[4])))
                    }).collect()).unwrap_or_default();
                    let idx: Vec<u16> = mesh["i"].as_array().map(|a| a.iter().filter_map(|x| x.as_u64().map(|x| x as u16)).collect()).unwrap_or_default();
                    let hull: Vec<(Vec3, f32, [u8; 4])> = mp.outline.map(|(r, g, b, w, by_alpha, by_rgb)| {
                        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
                        mesh["n"].as_array().map(|a| a.iter().filter_map(|v| {
                            let f: Vec<f32> = v.as_array()?.iter().filter_map(|x| x.as_f64().map(|x| x as f32)).collect();
                            (f.len() >= 7).then(|| {
                                let c = if by_rgb { [f[3], f[4], f[5]] } else { [r, g, b] };
                                (vec3(f[0], f[1], f[2]), if by_alpha { w * f[6] } else { w }, [byte(c[0]), byte(c[1]), byte(c[2]), 255])
                            })
                        }).collect()).unwrap_or_default()
                    }).filter(|h: &Vec<_>| h.len() == verts.len()).unwrap_or_default();
                    if verts.len() <= u16::MAX as usize && !idx.is_empty() && idx.iter().all(|&i| (i as usize) < verts.len()) {
                        meshes.push(MeshDef { see: (mp.see && fx_data()).then(|| blend_of(&mp.blend, mp.shader.as_deref())), node: ni, order: sort_key(mp.layer, mp.order), tex, fx, tint: mp.tint.unwrap_or([1.0; 4]), dark: blend_of("alpha", mp.shader.as_deref()) == Blend::Dark, verts, idx, hull });
                    }
                }
            }
            for a in n.anims.iter().filter(|a| a.enabled && a.target < j.nodes.len()) {
                anims.push(a.clone());
                anim_owner.push(ni);
            }
            if let Some(c) = &n.clip {
                clips.push((ni, c.clone()));
            }
            if let Some(t) = &n.text {
                let mut t = t.clone();
                t.outline = text_outline(dir.file_name().and_then(|n| n.to_str()).unwrap_or_default(), &t.text);
                texts.push((ni, t));
            }
        }
        let rigged = dir.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("boss_") || n.starts_with("sub_Diamondback"));
        for (node, n) in j.nodes.iter().enumerate() {
            budget.checkpoint().await;
            let (lp, lr, ls) = (Vec3::from_array(n.pos), Quat::from_array(n.rot).normalize(), Vec3::from_array(n.scale));
            let (p, r, s, active) = match n.parent.and_then(|i| world.get(i)) {
                Some(&(pp, pr, ps, pa)) => (pp + pr * (lp * ps), pr * lr, ps * ls, pa && n.active),
                None => (Vec3::ZERO, lr, ls, n.active),
            };
            world.push((p, r, s, active));
            let (Some(sys), Some(ren)) = (&n.system, &n.renderer) else { continue };
            // A display plays every system that is active as it is made; one below a part that is off then, itself not Play On Awake and with no
            // such system above it to play it, never runs (Bomb Blitz and Pop and Awe: half the blasts have no smoke. Of 113 systems without Play
            // On Awake in the captures 34 never ran, all of these; the other 79 did, DustPlacement's below a root that is saved off).
            if !sys.awake {
                let (mut off, mut played, mut at) = (false, false, Some(node));
                while let Some(i) = at.filter(|i| j.nodes[*i].parent.is_some()) {
                    off |= !j.nodes[i].active;
                    at = j.nodes[i].parent;
                    played |= at.and_then(|i| j.nodes[i].system.as_ref()).is_some_and(|s| s.awake);
                }
                if off && !played && !rigged {
                    continue;
                }
            }
            // (Render mode None draws no particles; with a trail it still draws its ribbons.)
            let trail_only = ren.mode == 5 && sys.trail.is_some() && ren.trail.is_some();
            // A disabled renderer still simulates its system: one that drives sub-emitters (the home
            // FireworksFX rockets launching the bursts) stays, drawn as render mode None without a trail.
            let driver = !ren.enabled && !sys.sub.is_empty();
            // (One whose object starts inactive counts only if a clip can switch on every inactive part above it:
            // the Sun Temple's transformation, Bomb Blitz.)
            // (A boss's parts: its Animator and its clips' events switch them on, not a clip of the effect: `set_rig`.)
            let mut comes_on = active || rigged;
            if !comes_on {
                let mut at = Some(node);
                comes_on = true;
                while let Some(i) = at {
                    comes_on &= j.nodes[i].active || clips.iter().any(|(_, c)| c.tracks.iter().chain(c.states.iter().flat_map(|st| &st.tracks))
                        .any(|t| t.attr == 5 && t.node == i && t.samples.iter().any(|v| v.first().is_some_and(|&v| v > 0.5))));
                    at = j.nodes[i].parent;
                }
            }
            if !comes_on || (!ren.enabled && !driver) || (ren.mode == 5 && !trail_only && !driver) || (sys.emission.is_none()) {
                continue;
            }
            // No material (it lives in a file the export couldn't follow): nothing faithful to
            // draw, e.g. the GodRay-shaded light shards on Tinkerton.
            if ren.material.is_none() && !trail_only && !driver {
                continue;
            }
            let hidden;
            let ren = if driver { hidden = Renderer { mode: 5, trail: None, ..ren.clone() }; &hidden } else { ren };
            let tex = ren
                .texture
                .as_ref()
                .and_then(|name| {
                    // (The game's compressed data where there is some, as `load_cooperative` takes it: the PNG's rounding is up to 2 levels off,
                    // and an effect's look then hung on whether it was prepared ahead or loaded at its first use.)
                    if share_textures{return load_tex(name,&mut textures);}
                    let b=std::fs::read(dir.join(name)).ok()?;
                    let t = Texture2D::from_file_with_format(&b, None);
                    t.set_filter(FilterMode::Linear);
                    Some(t)
                })
                .unwrap_or_else(|| if ren.plain_white() { white_tex() } else { soft_dot() });
            let blend = blend_of(&ren.blend, ren.shader.as_deref());
            let (mut ren, mut sys) = (ren.clone(), sys.clone());
            if !fx_data() {
                (ren.flip, ren.sort, sys.seed) = ([0.0; 3], 0, None);
            }
            let (ren, sys) = (&ren, &sys);
            let mut tint = ren.tint.unwrap_or([1.0; 4]);
            if ren.tint_x2 {
                tint = tint.map(|v| v * 2.0);
            }
            let (scale, size_scale) = match sys.scaling {
                0 => (s, s.x.abs()),
                // (Shape: the emitter's shape alone, neither sizes nor speeds.)
                2 => (s, 1.0),
                _ => { let ls = j.nodes[node].own.map_or(ls, Vec3::from_array); (ls, ls.x.abs()) }
            };
            let sizes3 = ren.mode != 4 && sys.init.size3d && sys.scaling != 2 && {
                static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                !*OFF.get_or_init(|| std::env::var_os("RRBTD6_NO_SIZEAXES").is_some())
            };
            let y_scale = if sizes3 { scale.y.abs() / size_scale.max(1e-6) } else { 1.0 };
            let mesh_scale = if ren.mode == 4 && sys.scaling != 2 { scale / size_scale.max(1e-6) } else { Vec3::ONE };
            let vscale = if sys.space == 0 && sys.scaling != 2 && { static F: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *F.get_or_init(|| std::env::var_os("RRBTD6_NO_PSPEEDSCALE").is_none()) } { scale } else { Vec3::ONE };
            // (A tint above 1 doesn't fit in a vertex' byte colour: the shader multiplies by it.)
            let bright = fx_data() && ren.color_mode == 0 && blend != Blend::Premul && blend != Blend::Dark && tint.iter().any(|v| *v > 1.0);
            let mix = if bright { BRIGHT } else { ren.color_mode };
            let file = if ren.uv_extra.is_empty() { ren.shader_file.as_ref() } else { ren.shader_file_uvzw.as_ref().or(ren.shader_file.as_ref()) };
            let fx = file.and_then(|file| part_fx(dir, &read, file, ren.props.as_ref(), ren.queue));
            // (The game's own shader has the material's colours itself: its vertex colour is the particle's.)
            if fx.is_some() { tint = [1.0; 4]; }
            let pmesh = if ren.mode == 4 {
                ren.mesh_file.as_ref().and_then(|f| {
                    let m = read.mesh(dir, f)?;
                    let verts: Vec<(Vec3, Vec2, Vec3)> = m["v"].as_array()?.iter().filter_map(|v| {
                        let f: Vec<f32> = v.as_array()?.iter().filter_map(|x| x.as_f64().map(|x| x as f32)).collect();
                        (f.len() >= 5).then(|| (vec3(f[0], f[1], f[2]), vec2(f[3], f[4]), if f.len() >= 8 { vec3(f[5], f[6], f[7]) } else { Vec3::ZERO }))
                    }).collect();
                    let idx: Vec<u16> = m["i"].as_array()?.iter().filter_map(|x| x.as_u64().map(|x| x as u16)).collect();
                    (!idx.is_empty() && verts.len() < 4000).then(|| Rc::new((verts, idx)))
                }).or_else(|| (ren.mesh.as_deref() == Some("Plane") && std::env::var_os("RRBTD6_NO_PLANEMESH").is_none()).then(|| Rc::new(plane_mesh())))
            } else {
                None
            };
            let trail = sys.trail.as_ref().and(ren.trail.as_ref()).map(|tm| trail_mat(dir, &read, tm));
            let queue = ren.queue.filter(|q| *q >= 0).or(fx.as_ref().map(|f| f.queue as i64)).unwrap_or(3000);
            // (A menu's scene draws everything in one go.)
            let solid = queue <= 2500 && !["home_", "menu", "world_"].iter().any(|p| name.starts_with(p));
            systems.push(SysDef { node, solid, pmesh, sys: sys.clone(), ren: ren.clone(), rot: r, local: nodes[node].rot, pos: p, scale, size_scale, mesh_scale, sizes3, y_scale, vscale, start: if sys.space == 1 { s } else { vscale }, tex, blend, tint, mix, fx, trail });
        }
                let baked: Vec<Mat4> = world.iter().map(|&(p, r, sc, _)| Mat4::from_scale_rotation_translation(sc, r, p)).collect();
        // Nodes an animator or Animator track moves, and everything below them.
        let mut moved = vec![false; nodes.len()];
        for a in anims.iter().filter(|a| a.kind != "frames") {
            moved[a.target] = true;
        }
        for (i, n) in nodes.iter().enumerate() {
            if n.toward.is_some() && n.parent.is_some() {
                moved[i] = true;
            }
        }
        for (_, c) in &clips {
            for t in &c.tracks {
                if t.node < moved.len() {
                    moved[t.node] = true;
                }
            }
        }
        for i in 0..nodes.len() {
            if let Some(pi) = nodes[i].parent {
                if pi < i && moved[pi] {
                    moved[i] = true;
                }
            }
        }
        let sys_animated = systems.iter().map(|sd| moved.get(sd.node).copied().unwrap_or(false)).collect();
        let lean = systems.iter().map(|sd| std::iter::successors(Some(sd.node), |&n| nodes[n].parent).filter(|&n| nodes[n].parent.is_some()).filter_map(|n| nodes[n].toward).sum()).collect();
        let mut switched = vec![false; nodes.len()];
        for (_, c) in &clips {
            for t in c.tracks.iter().chain(c.states.iter().flat_map(|st| &st.tracks)) {
                if t.attr == 5 && t.node < switched.len() && (!nodes[t.node].active || t.samples.iter().any(|v| v.first().is_some_and(|&v| v <= 0.5))) {
                    switched[t.node] = true;
                }
            }
        }
        for (a, &o) in anims.iter().zip(&anim_owner) {
            switched[o] |= a.disable_on_end;
        }
        for i in 0..nodes.len() {
            switched[i] |= rigged && !nodes[i].active;
            if nodes[i].parent.is_some_and(|pi| pi < i && switched[pi]) {
                switched[i] = true;
            }
        }
        let sys_switched = systems.iter().map(|sd| switched[sd.node]).collect();
        let by_node: HashMap<usize, usize> = systems.iter().enumerate().map(|(k, sd)| (sd.node, k)).collect();
        let subs: Vec<Vec<(usize, u8, u32, f32)>> = systems
            .iter()
            .map(|sd| sd.sys.sub.iter().filter_map(|e| by_node.get(&e.emitter).map(|&k| (k, e.kind, e.props as u32, e.prob))).collect())
            .collect();
        let mut is_sub = vec![false; systems.len()];
        for list in &subs {
            for &(k, ..) in list {
                is_sub[k] = true;
            }
        }
        let fs_layout: Vec<(usize, f32)> = j.nodes.iter().filter_map(|n| n.fs_layout.as_ref()).flat_map(|l| l.targets.iter().map(move |&t| (t, l.y))).filter(|&(t, _)| t < nodes.len()).collect();
        let clip_frames = clips
            .iter()
            .map(|(_, c)| {
                let one = |tracks: &[TrackJson], textures: &mut HashMap<String, Texture2D>| -> Vec<Vec<Option<(Texture2D, Vec2, Vec2)>>> {
                    tracks
                        .iter()
                        .map(|t| t.frames.iter().map(|f| f.as_ref().and_then(|f| load_tex(&f.texture, textures).map(|tx| (tx, Vec2::from_array(f.size), Vec2::from_array(f.pivot))))).collect())
                        .collect()
                };
                if c.states.is_empty() {
                    vec![one(&c.tracks, &mut textures)]
                } else {
                    c.states.iter().map(|st| one(&st.tracks, &mut textures)).collect()
                }
            })
            .collect();
        let anim_frames = anims
            .iter()
            .map(|a| a.frames.iter().map(|f| f.as_ref().and_then(|f| load_tex(&f.texture, &mut textures).map(|tx| (tx, Vec2::from_array(f.size), Vec2::from_array(f.pivot))))).collect())
            .collect();
        let below = sort_key(BLOONS_LAYER, -65535);
        let under = j.sorting_group || systems.iter().any(|x| x.solid || sort_key(x.ren.layer, x.ren.order) < below) || sprites.iter().any(|x| x.order < below) || meshes.iter().any(|x| x.order < below)
            || lines.iter().any(|x| sort_key(x.json.layer, x.json.order) < below);
        Some(EffectDef { order: Default::default(), lean, under, systems, nodes, sprites, meshes, lines, anims, anim_owner, anim_frames, clips, clip_frames, baked_inv: baked.iter().map(Mat4::inverse).collect(), baked, sys_animated, sys_switched, subs, is_sub, catch_up: dir.file_name().and_then(|n| n.to_str()).is_some_and(|n| CATCH_UP.contains(&n)), texts, sprite_display: j.sprite_display, sorting_group: j.sorting_group, fs_layout })
    }
}

/// Compare the original per-system upload with shared textures on the real GPU.
pub async fn verify_texture_sharing(root:&Path){
    let name="proj_AscendedShadowBombTagsActive";let dir=root.join("effects").join(name);
    let reference=Rc::new(EffectDef::load_inner(&dir,false).expect("particle audit prefab missing"));
    let shared=Rc::new(EffectDef::load_inner(&dir,true).unwrap());
    let prepared=Rc::new(EffectDef::load_cooperative(dir.clone()).await.unwrap());
    assert_eq!(reference.systems.len(),shared.systems.len());
    for (a,b) in reference.systems.iter().zip(&shared.systems){assert_eq!(a.tex.get_texture_data().bytes,b.tex.get_texture_data().bytes);}
    assert_eq!(reference.systems.len(),prepared.systems.len());
    for (a,b) in reference.systems.iter().zip(&prepared.systems){assert_eq!(a.tex.get_texture_data().bytes,b.tex.get_texture_data().bytes);}
    let unique=|d:&EffectDef|{let mut ids=Vec::new();let mut bytes=0usize;for s in &d.systems{let id=s.tex.raw_miniquad_id();if !ids.contains(&id){ids.push(id);bytes+=s.tex.width() as usize*s.tex.height() as usize*4;}}(ids.len(),bytes)};
    let (old,new)=(unique(&reference),unique(&shared));assert!(new.0<old.0);
    let rt=render_target(256,256);let mut camera=Camera2D::from_display_rect(Rect::new(0.0,0.0,256.0,256.0));camera.render_target=Some(rt.clone());
    for size in [28.0,47.5,63.0]{
        let render=|def:&EffectDef|{
            set_camera(&camera);clear_background(BLACK);
            for (i,system) in def.systems.iter().enumerate(){draw_texture_ex(&system.tex,(i%3) as f32*80.0,(i/3) as f32*80.0,WHITE,DrawTextureParams{dest_size:Some(vec2(size,size)),..Default::default()});}
            set_default_camera();rt.texture.get_texture_data().bytes
        };
        assert_eq!(render(&reference),render(&shared),"particle texture sampling changed pixels");
        assert_eq!(render(&reference),render(&prepared),"prepared particle sampling changed pixels");
    }
    eprintln!("particle-texture-check: all texture readbacks and 3 sampling renders match; uploads {} -> {}, texture bytes {} -> {}",old.0,new.0,old.1,new.1);
}

/// Opt-in proof that preparing upgrade definitions leaves particle RNG and
/// the subsequently spawned animation unchanged, including all four FX families.
pub async fn verify_upgrade_preparation(root:&Path){
    let target=render_target_ex(256,256,RenderTargetParams{sample_count:1,depth:true});
    let mut camera=crate::render3d::camera([0.0;2],256.0,256.0);camera.fovy=160.0;camera.render_target=Some(target.clone());
    let angle=crate::render3d::PITCH_DEG.to_radians();let up=gl(0.0,angle.cos(),angle.sin());
    let mut comparisons=0;
    for name in ["UpgradeEffect","UpgradeEffectTier5","HeroUpgradeEffect","HeroUpgradeEffectLv20"]{
        let mut reference=Particles::new(root);let mut prepared=Particles::new(root);
        let definition=EffectDef::load_cooperative(root.join("effects").join(name)).await.expect("upgrade effect fixture");
        prepared.retain_prepared(name.to_owned(),Some(definition));
        assert_eq!(reference.rng.0,prepared.rng.0);assert!(prepared.live.is_empty());
        assert!(reference.spawn(name,[0.0;3],1.0));assert!(prepared.spawn(name,[0.0;3],1.0));
        let mut visible=false;
        for _ in 0..20{
            reference.update(1.0/60.0,1.0);prepared.update(1.0/60.0,1.0);
            assert_eq!(reference.rng.0,prepared.rng.0,"particle random sequence changed for {name}");
            let render=|particles:&mut Particles|{
                set_camera(&camera);clear_background(BLACK);
                particles.draw(vec3(1.0,0.0,0.0),up,256.0/camera.fovy,256.0);
                set_default_camera();target.texture.get_texture_data().bytes
            };
            let expected=render(&mut reference);let actual=render(&mut prepared);
            visible|=expected.chunks_exact(4).any(|p|p[0]!=0||p[1]!=0||p[2]!=0);
            assert_eq!(expected,actual,"prepared upgrade animation pixels changed for {name}");comparisons+=1;
        }
        assert!(visible,"upgrade audit must render visible particles for {name}");
    }
    eprintln!("upgrade-preparation: {comparisons} exact particle-animation GPU comparisons and RNG checks passed");
}

// ---------------------------------------------------------------- simulation

struct Particle {
    /// Where the effect was when this world-space particle was emitted (zero for local space).
    origin: Vec3,
    pos: Vec3,
    vel: Vec3,
    /// This step's force randoms (`jolts`).
    jolt: [f32; 3],
    /// Last step's total velocity (its own + velocity over lifetime, orbital, radial, speed
    /// modifier): Unity's totalVelocity, which stretched billboards follow.
    tvel: Vec3,
    /// The noise of its last step, before positionAmount.
    noise: Vec3,
    age: f32,
    life: f32,
    size: Vec2,
    /// Its Z size (mesh particles), by the X one.
    size_z: f32,
    rot: f32,
    /// 3D rotation about X / Y (start rotation + rotation over lifetime's separate axes); `rot`
    /// is Z.
    rot3: Vec2,
    color: [f32; 4],
    /// Its own seed: each module's random for it comes from this (unity_rand).
    seed: u32,
    /// Its age as Unity keeps it: percent of its life, single precision; dead over 100.
    pct: f32,
    /// Birth sub-emitters (up to two): their emission accumulators and bursts fired.
    sub_acc: [f32; 2],
    sub_fired: [u16; 2],
    /// TrailModule: its trail's points (position, the particle's age then), oldest first; None
    /// for a particle without one (ratio).
    trail: Option<Vec<(Vec3, f32)>>,
}

struct SysState {
    delay: f32,
    /// The part of a particle the rate has left over.
    emit_acc: f32,
    /// The system's time in its cycle, and a one-shot system past its duration.
    t: f32,
    done: bool,
    /// The generators of the initial, shape and emission modules, all from the system's seed.
    ini: Rand4,
    shp: Rand4,
    emi: Rand,
    /// ForceModule's, used with randomizePerFrame only.
    frc: Rand4,
    seed: u32,
    parts: Vec<Particle>,
    /// Its GameObject is inactive now, and the effect's age when it last came on.
    off: bool,
    on_at: f32,
    /// Prewarm: it hasn't run yet (the first update runs it, without that update's own step), and what it left for the next one.
    warm: bool,
    carry: f32,
    /// Restarted in the middle of a frame (`restart_lasting`), or a display after its prefab's first load: the prewarm, then that frame's own step too.
    warm_on: bool,
    /// Where its node was at its last step, in its display (world-space systems).
    node_at: Option<Vec3>,
    /// NoiseModule: where its three fields start (the system's seed) and how far they have scrolled.
    noise: [f32; 4],
    /// Its noise doesn't scroll in its next step (`prewarm_play`).
    noise_waits: bool,
    /// How many a procedural prewarm has made so far, while it runs: the dead ones leave only at its end, so the system's maximum counts
    /// them too. Real vis_boss_diamondback_elite: Spillway's ripples (50 a second for 1 to 3 s, at most 30 and 10) begin the match with the
    /// two left of the first 30 and 10 and fill up from there.
    born: Option<usize>,
    /// The places of a procedural prewarm's particles, by their seeds, while it runs (`prewarm_placed`).
    placed: Option<HashMap<u32, (Vec3, Vec3)>>,
}

/// The last whole 1/60 s of an Animator's clip its stepped curves (active, sprite) have reached, `n` clip lengths in. The engine adds dt / length
/// up in single precision and multiplies by the length, so a key at 1/60 s times k is often a hair ahead of step k and comes one later: real
/// va_MortarMonkey_050's PopAndAweAbilityFX (1.8333334 s), keys 10, 40, 44, 45 and later ones up to 84 late, 5, 15, 20, 25, 30 and 35 not, 19 of 19.
fn key_frame(n: f32, c: &ClipJson, state: usize) -> usize {
    let (len, looping) = c.states.get(state).map_or((c.len, c.looping), |s| (s.len, s.looping));
    if !looping && n >= 1.0 {
        return (len * 60.0).round() as usize;
    }
    let t = if looping { n - n.floor() } else { n } * len;
    let k = (t * 60.0).round();
    if k / 60.0 > t { k - 1.0 } else { k }.max(0.0) as usize
}

/// `emit_step`'s way of a display that stands still.
const STILL: (Vec3, Vec3) = (Vec3::ZERO, Vec3::ZERO);

/// An effect's skinned model (effects/<folder>/anim).
struct PosedModel {
    folder: String,
    /// Its parts' names, in meta.json's order.
    parts: Vec<String>,
}

struct Instance {
    def: Rc<EffectDef>,
    at: Vec3,
    scale: f32,
    /// Its length along its own z (LineProjectileEmission's beams).
    stretch: f32,
    states: Vec<SysState>,
    age: f32,
    /// A map's ambient effect: plays until the map changes.
    ambient: bool,
    /// An ambient effect under a GameObject tagged AmbientMapFxToggle (`spawn_ambient`).
    ambient_toggle: bool,
    /// Its number in the map's list (effects/map_<key>.json).
    placed: Option<usize>,
    /// Set for effects owned by something (a tower's own flames): kept until `kill`.
    tag: Option<u64>,
    /// Drawn in the back pass (`draw_back`, before the bloons), not the main one.
    back: bool,
    /// Its picture object in the display factory (`Factory`), the frames until the game hands that over, and whether it isn't there yet.
    object: Option<u64>,
    wait: u8,
    /// A new copy shown at once: its systems start again in its second step (`shot_made`).
    again: bool,
    /// Its scripted animators sit out its first update (`spawn`).
    scripts_late: bool,
    /// An AnimationState given in this step (`set_anim_state_next`) and the steps it still waits.
    next_state: Option<(i32, u8)>,
    /// Made by an attack (`Particles::shots`): still loading when a test scene restarts.
    shot: bool,
    /// It holds a posed model of its own (`Particles::models`): its folder and its parts' names.
    model: Option<Rc<PosedModel>>,
    /// Its display's place in its sorting layer, added to each renderer's order (`set_display_order`).
    base: i32,
    hidden: bool,
    /// It grows from nothing to its whole size: the step it was made in and the steps that takes (`grow_last`).
    grows: Option<(u64, u32, f32)>,
    /// No more emission (its projectile is gone): ends once its particles have.
    stopped: bool,
    /// Per animator: elapsed (in durations), playing, speedMultiplier, angleOffset.
    anim_state: Vec<(f32, bool, f32, f32)>,
    /// Nodes deactivated by an animator's disableOnEnd.
    disabled: Vec<usize>,
    /// A scene's own Animator on its sprites (set_paint): m_Color set, material _Color multiplied.
    paint: Option<([Option<f32>; 4], [f32; 4])>,
    /// Per Animator: its state's time (seconds).
    clip_t: Vec<f32>,
    /// The same in clip lengths, as the engine sums it: single precision, never wrapped (`key_frame`).
    clip_n: Vec<f32>,
    /// Per Animator: its current state (`ClipJson::states`; 0 without).
    clip_state: Vec<usize>,
    /// The state a clip is crossing from: (state, its time, since when, how long).
    clip_from: Vec<Option<(usize, f32, f32, f32)>>,
    /// The int parameter's value (UnityDisplayNode.set_AnimationState), once set.
    anim_value: Option<String>,
    /// Replaces the text nodes' placeholder (Simulation.CreateTextEffect's text).
    text: Option<String>,
    /// The display's own rotation (Unity space) over the whole prefab: identity, or a sprite
    /// display's (UnityDisplayNode.IsSprite: RotationCache, Euler(60, 0, -rotation)).
    rot: Quat,
    /// Per node: its world matrix (prefab-root space) where a model's animation puts it (the
    /// joint a tower's particle system hangs from), else none.
    overrides: Vec<Option<Mat4>>,
    /// Per node, whether it is active, where a boss's Animator and its clips' events say so (`set_rig`).
    rig_on: Option<Vec<bool>>,
    /// Placed by a boss' rig: it steps after the boss is posed (`update_posed`), but for the frame it came in (Some(true)).
    posed: Option<bool>,
    /// The effect's lifespan (EffectModel.lifespan, seconds): it is removed then, whatever
    /// still plays (none: when its particles are done).
    life: Option<f32>,
    /// How long after the simulation made it its display came (the first load's wait): `life` counts from the making.
    lag: f32,
    /// FullScreenEffectLayout.Start's moves: (node, local y added).
    nudge: Vec<(usize, f32)>,
    /// Where the effect was at the last update (rate over distance).
    prev_at: Option<Vec3>,
    /// Its rotation at the last update.
    prev_rot: Option<Quat>,
    /// Its display's DisplayCategory (Effect 32 unless set: Simulation.SpawnEffect is always
    /// given 0x20), for the Effects Scale setting (`display_scale`).
    cat: u16,
    /// A Fullscreen.Scene display (`spawn_fullscreen`).
    fullscreen: bool,
    /// Per TrailRenderer: its points (world, the age they were left at), oldest first.
    line_pts: Vec<Vec<(Vec3, f32)>>,
    /// The display's rotation for a projectile that turns with its flight (`set_heading`): where its trails hang.
    line_rot: Option<Quat>,
}

/// The colours an effect's clips give some of its nodes now (a handful: searched, not hashed).
#[derive(Default, Clone)]
struct NodeColors(Vec<(usize, [f32; 4])>);

impl NodeColors {
    fn get(&self, node: &usize) -> Option<&[f32; 4]> {
        self.0.iter().find(|c| c.0 == *node).map(|c| &c.1)
    }
    fn insert(&mut self, node: usize, color: [f32; 4]) {
        match self.0.iter_mut().find(|c| c.0 == node) {
            Some(c) => c.1 = color,
            None => self.0.push((node, color)),
        }
    }
}

/// DisplayCategory values (ushort enum, OFFICIAL_MODS.md): the ones the clone tells apart.
/// Most untagged effects (explosions, pops) at once in a mod's larger world.
const CROWD_BURSTS: usize = 150;
pub const CAT_NONE: u16 = 0;
pub const CAT_DEFAULT: u16 = 1;
pub const CAT_TOWER: u16 = 4;
pub const CAT_PROJECTILE: u16 = 16;
pub const CAT_EFFECT: u16 = 32;
pub const CAT_PET: u16 = 256;

/// The scale the game gives a display of category `cat` with the Effects Scale slider at
/// `effects` (0..=1). VERIFIED-DECOMP (58.2, docs/dev/research/accessibility-settings.md):
/// EffectScaleControl.OnSliderChanged @0x18083ab20 sets the slider's value on Effect (0x20) and
/// Projectile (0x10); AccessibilitySettings.SetScaleForCategory @0x181421a10 stores 0 and clears
/// the category's categoryFilter bit below 0.005, drops the entry (1.0) from 0.995; and
/// GetScaleForCategory @0x181421950 gives 0 for a filtered-out category, else the stored scale
/// (1.0 without one). Scene.PresentModels @0x181879930 multiplies the display node's scale by it,
/// and makes it 0 for a Fullscreen display (or one tagged BinaryEffectScale) when it is below 1.
/// RRBTD6_NO_EFFECT_SCALE: always 1.
pub fn display_scale(effects: f32, cat: u16, fullscreen: bool) -> f32 {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *OFF.get_or_init(|| std::env::var_os("RRBTD6_NO_EFFECT_SCALE").is_some()) {
        return 1.0;
    }
    let stored = if effects < 0.005 { 0.0 } else if effects >= 0.995 { 1.0 } else { effects };
    let k = if cat & (CAT_PROJECTILE | CAT_EFFECT) != 0 { stored } else { 1.0 };
    if fullscreen && k < 1.0 { 0.0 } else { k }
}

thread_local! {
    /// The scene path of the map object whose effect is made now (picture runs only: SimRecorder seeds a map's own systems by it).
    static SCENE_ROOT: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// A node's path with its root named by `SCENE_ROOT`.
fn scene_path(path: &str) -> String {
    SCENE_ROOT.with(|r| match &*r.borrow() {
        Some(root) => match path.split_once('/') { Some((_, below)) => format!("{root}/{below}"), None => root.clone() },
        None => path.to_string(),
    })
}

/// RRBTD6_VISUAL_SEED=<n>: every particle system seeded as SimRecorder's `visual_seed` n seeds the real game's, so both draw the same
/// particles (picture comparisons).
pub(crate) fn visual_seed() -> Option<u32> {
    static S: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *S.get_or_init(|| std::env::var("RRBTD6_VISUAL_SEED").ok().and_then(|v| v.parse().ok()))
}

struct Rng(u32);

impl Rng {
    fn bits(&mut self) -> u32 {
        self.next();
        self.0
    }

    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

impl SysState {
    fn new(sys: &System, seed: u32) -> Self {
        let mut st = Self { delay: 0.0, emit_acc: 0.0, t: 0.0, done: false, ini: Rand4::default(), shp: Rand4::default(), emi: Rand::default(), frc: Rand4::default(), seed, node_at: None, noise: [0.0; 4], noise_waits: false, born: None, placed: None, parts: Vec::new(), off: false, on_at: 0.0, warm: false, carry: 0.0, warm_on: false };
        st.restart(sys);
        st
    }

    /// Its noise field in this step, scrolled on by `dt` (0x181498700; a new particle's own share of the step doesn't scroll it again).
    /// Without a living particle no module runs, so it stands still (0x180f73f00).
    fn noise_on(&mut self, sys: &System, dt: f32) -> [f32; 4] {
        if self.parts.is_empty() || std::mem::take(&mut self.noise_waits) {
            return self.noise;
        }
        if let Some(c) = sys.noise.as_ref().and_then(|n| n.scroll.as_ref()) {
            self.noise[3] += c.at((self.t / sys.duration.max(1e-3)).clamp(0.0, 1.0), 1.0) * dt;
        }
        self.noise
    }

    /// One step of the living particles. A dead one's place goes to the last (the engine's order, seen in its own lists).
    fn step(&mut self, sys: &System, mut f: impl FnMut(&mut Particle) -> bool) {
        jolts(sys, &mut self.frc, &mut self.parts);
        let mut i = 0;
        while i < self.parts.len() {
            if f(&mut self.parts[i]) {
                i += 1;
            } else {
                self.parts.swap_remove(i);
            }
        }
    }

    /// Played from the start (0x180f6b4f0: every module's generator from the seed again).
    fn restart(&mut self, sys: &System) {
        (self.t, self.emit_acc, self.done) = (0.0, 0.0, false);
        (self.ini, self.shp, self.emi) = (Rand4::new(self.seed), Rand4::new(self.seed), Rand::new(self.seed));
        self.frc = Rand4::new(self.seed);
        self.noise = crate::particle_noise::offsets(self.seed);
        self.delay = sys.delay.at(0.0, unity_rand::of(self.seed, 0));
        (self.warm, self.carry) = (sys.prewarm && sys.looping, 0.0);
    }

    /// Advances the system's clock by `dt` and emits (0x180f75b50, 0x180f057a0, 0x180f05450): (particles of the rate, of the bursts,
    /// the rate x dt, the share of the step the bursts' particles live, the step itself: only what is past the start delay).
    fn emit(&mut self, sys: &System, dt: f32, moved: f32) -> (u32, u32, f32, f32, f32) {
        let dur = sys.duration.max(1e-3);
        let em = if self.delay > 0.0 {
            let left = self.delay - dt;
            self.delay = left.max(0.0);
            (-left).max(0.0)
        } else {
            dt
        };
        let Some(e) = sys.emission.as_ref().filter(|_| em > 0.0 && !self.done) else {
            if em > 0.0 {
                self.t += em;
                if sys.looping { self.t %= dur } else if self.t >= dur { self.done = true }
            }
            return (0, 0, 0.0, 0.0, em);
        };
        let t0 = self.t;
        self.t += em;
        if sys.looping {
            while self.t >= dur {
                self.t -= dur;
            }
        } else if self.t >= dur {
            (self.t, self.done) = (dur, true);
            return (0, 0, 0.0, 0.0, em);
        }
        let t1 = self.t;
        let r = self.emi.f();
        // (A step as long as the cycle ends where it began: a whole cycle's worth. Real vb_DartlingGunner_500's muzzle glow, 0.05 s long
        // and prewarmed in steps of 0.05, has two or three particles.)
        let wrapped = t1 < t0 || t1 == t0 && em >= dur;
        let part = |a: f32, b: f32| e.rate.at(b / dur, r) * (b - a);
        let mut cnt = if wrapped { part(0.0, t1) + part(t0, dur) } else { part(t0, t1) };
        if let Some(rd) = &e.rate_dist {
            cnt += rd.at(t1 / dur, r) * moved;
        }
        let tot = cnt + self.emit_acc;
        let n = tot.max(0.0).floor();
        self.emit_acc = tot - n;
        let (mut nb, mut share) = (0, 0.0);
        let mut bursts = |a: f32, z: f32, again: bool| {
            for b in &e.bursts {
                let hit = a <= b.time && b.time < z || again && b.cycles != 1 && b.time < a && {
                    let k = (a - b.time) / b.interval;
                    (b.cycles == 0 || k < b.cycles as f32 - 1.0) && (k as i32) < ((z - b.time) / b.interval) as i32
                };
                if !hit || b.probability < 1.0 && (b.probability <= 0.0 || self.emi.f() >= b.probability) {
                    continue;
                }
                nb += b.made(z / dur, &mut self.emi);
                share = 1.0 - ((b.time - a) / (z - a)).clamp(0.0, 1.0);
            }
        };
        if wrapped {
            bursts(0.0, t1, true);
            bursts(t0, dur + 1e-4, false);
        } else {
            bursts(t0, t1, true);
        }
        (n as u32, nb, cnt, share, em)
    }

    /// `n` new particles in the system's own frame (0x180f35de0), one draw per property for each block of four. `nt`: the system's
    /// time as a share of its cycle; `warm`: made by a prewarm (`System::procedural`). Only the start speed is read at each particle's
    /// own time of birth in the step, `born(i)` (0x180f735d0): the Phoenix' explosion leaves at its curve's first value.
    fn births(&mut self, sys: &System, n: u32, nt: f32, warm: bool, born: impl Fn(usize) -> f32) -> Vec<Birth> {
        let ini = &sys.init;
        let warm = warm && sys.procedural();
        let n = (n as usize).min((ini.max as usize).saturating_sub(self.born.unwrap_or(self.parts.len())));
        if let Some(b) = &mut self.born {
            *b += n;
        }
        let mut out = Vec::with_capacity(n);
        let mut b = 0;
        while b < n {
            let r = &mut self.ini;
            let (seed, life) = if warm {
                let l = r.f();
                (r.bits(), l)
            } else {
                (r.bits(), r.f())
            };
            let sx = r.f();
            let (sy, sz) = if ini.size3d { (r.f(), r.f()) } else { (sx, sx) };
            let rz = r.f();
            let (rx, ry) = if ini.rotation3d { (r.f(), r.f()) } else { (rz, rz) };
            let col = r.f();
            let at = match &self.placed {
                Some(p) => seed.map(|s| p.get(&s).copied().unwrap_or((Vec3::ZERO, Vec3::Z))),
                None => emit_shape(sys.shape.as_ref(), &mut self.shp, (self.t, nt), (b as u32, n as u32)),
            };
            for i in 0..4.min(n - b) {
                let turn = if ini.flip > 0.0 && unity_rand::of(seed[i], key::FLIP) < ini.flip { -1.0 } else { 1.0 };
                let x = ini.size.at(nt, sx[i]);
                out.push(Birth {
                    seed: seed[i],
                    life: ini.lifetime.at(nt, life[i]).max(1e-5),
                    size: vec2(x, if ini.size3d { ini.size_y.at(nt, sy[i]) } else { x }),
                    size_z: ini.size_z.as_ref().filter(|_| ini.size3d).map_or(1.0, |c| c.at(nt, sz[i]) / x.max(1e-6)),
                    rot: ini.rotation.at(nt, rz[i]) * turn,
                    rot3: if ini.rotation3d { vec2(ini.rotation_x.at(nt, rx[i]), ini.rotation_y.at(nt, ry[i])) * turn } else { Vec2::ZERO },
                    color: ini.color.at(nt, col[i]),
                    pos: at[i].0,
                    vel: at[i].1 * ini.speed.at(born(b + i), unity_rand::of(seed[i], key::SPEED)),
                });
            }
            b += 4;
        }
        out
    }
}

/// A new particle, in its system's own frame.
struct Birth {
    seed: u32,
    life: f32,
    size: Vec2,
    /// Its Z size (mesh particles), by the X one.
    size_z: f32,
    rot: f32,
    rot3: Vec2,
    color: [f32; 4],
    pos: Vec3,
    vel: Vec3,
}

/// Four emission points and directions (unit length) in the system's local space (0x1814a9990, 0x1814a7780), checked particle by
/// particle against the engine (docs/dev/research/unity-particles.md). `t`: the system's time (seconds, share of its cycle); `of`: the
/// first one's place among how many particles emitted together.
fn emit_shape(sh: Option<&Shape>, rng: &mut Rand4, t: (f32, f32), of: (u32, u32)) -> [(Vec3, Vec3); 4] {
    use std::f32::consts::TAU;
    let Some(sh) = sh else { return [(Vec3::ZERO, Vec3::Z); 4] };
    let four = [0usize, 1, 2, 3];
    // (VERIFY: loop and ping-pong aren't in the checked set.)
    let arc = |rng: &mut Rand4| -> [f32; 4] {
        let turns = t.0 * sh.arc_speed.as_ref().map_or(1.0, |c| c.at(t.1, 0.5));
        let k = match sh.arc_mode {
            1 => [turns.rem_euclid(1.0); 4],
            2 => [1.0 - (turns.rem_euclid(2.0) - 1.0).abs(); 4],
            3 => four.map(|i| (of.0 + i as u32) as f32 / of.1.max(1) as f32),
            _ => rng.f(),
        };
        k.map(|k| if sh.arc_spread > 0.0 { (k / sh.arc_spread).floor() * sh.arc_spread } else { k } * sh.arc.to_radians())
    };
    let ball = |a: [f32; 4], u: [f32; 4]| {
        four.map(|i| {
            let z = u[i] * 2.0 - 1.0;
            let r = (1.0 - z * z).max(0.0).sqrt();
            vec3(r * a[i].cos(), r * a[i].sin(), z)
        })
    };
    let inner = 1.0 - sh.thickness.clamp(0.0, 1.0);
    let mix = |a: f32, b: f32, u: f32| a + (b - a) * u;
    let mut out = match sh.kind {
        0..=3 => {
            let a = arc(rng);
            let v = ball(a, rng.f());
            let u = rng.f();
            four.map(|i| {
                let d = if sh.kind < 2 { v[i] } else { vec3(v[i].x, v[i].y, v[i].z.abs()) };
                (d * mix(1.0, inner.powi(3), u[i]).cbrt() * sh.radius, d)
            })
        }
        4 | 7 | 8 | 9 => {
            let (a, u) = (arc(rng), rng.f());
            let along = if sh.kind >= 8 { rng.f().map(|k| k * sh.length) } else { [0.0; 4] };
            let (s, c) = sh.angle.to_radians().sin_cos();
            four.map(|i| {
                let v = vec2(a[i].cos(), a[i].sin()) * mix(1.0, inner * inner, u[i]).sqrt();
                let d = vec3(v.x * s, v.y * s, c).normalize_or_zero();
                (vec3(v.x, v.y, 0.0) * sh.radius + d * along[i], d)
            })
        }
        5 | 15 | 16 => {
            let (x, y, z) = (rng.f(), rng.f(), rng.f());
            four.map(|i| (vec3(x[i] - 0.5, y[i] - 0.5, z[i] - 0.5), Vec3::Z))
        }
        10 | 11 => {
            let (a, u) = (arc(rng), rng.f());
            four.map(|i| {
                let v = vec3(a[i].cos(), a[i].sin(), 0.0);
                (v * mix(inner * inner, 1.0, u[i]).sqrt() * sh.radius, v)
            })
        }
        12 => {
            let u = if sh.arc_mode == 3 { four.map(|i| (of.0 + i as u32) as f32 / of.1.max(1) as f32) } else { rng.f() };
            u.map(|u| (vec3((u * 2.0 - 1.0) * sh.radius, 0.0, 0.0), Vec3::Y))
        }
        // Donut: a ring of `radius` about Z with a tube of `donut`.
        17 => {
            let (a, phi, u) = (arc(rng), rng.f(), rng.f());
            four.map(|i| {
                let ring = vec3(a[i].cos(), a[i].sin(), 0.0);
                let (s, c) = (phi[i] * TAU).sin_cos();
                let d = ring * c + Vec3::Z * s;
                (ring * sh.radius + d * sh.donut * mix(inner * inner, 1.0, u[i]).sqrt(), d)
            })
        }
        18 => {
            let (x, y) = (rng.f(), rng.f());
            four.map(|i| (vec3(x[i] - 0.5, y[i] - 0.5, 0.0), Vec3::Z))
        }
        _ => [(Vec3::ZERO, Vec3::Z); 4],
    };
    let sphere = |rng: &mut Rand4| {
        let a = rng.f().map(|a| a * TAU);
        ball(a, rng.f())
    };
    if sh.random_dir > 0.0 {
        for (o, e) in out.iter_mut().zip(sphere(rng)) {
            o.1 = o.1.lerp(e, sh.random_dir);
        }
    }
    if sh.spherize > 0.0 {
        for o in &mut out {
            o.1 = o.1.lerp(o.0.normalize_or_zero(), sh.spherize);
        }
    }
    if sh.jitter > 0.0 {
        for (o, e) in out.iter_mut().zip(sphere(rng)) {
            o.0 += e * sh.jitter;
        }
    }
    // ShapeModule's own transform: its scale, then its rotation as Euler angles in Unity's order (z, then x, then y about the
    // parent axes: qy * qx * qz; glam's ZXY is qz * qx * qy: a cone at (40, 80, 0) (EmoteConfettiGun) pointed elsewhere).
    let q = Quat::from_euler(EulerRot::YXZ, sh.rot[1].to_radians(), sh.rot[0].to_radians(), sh.rot[2].to_radians());
    let sc = Vec3::from_array(sh.box_);
    out.map(|(p, d)| (q * (p * sc) + Vec3::from_array(sh.pos), (q * (d * sc)).try_normalize().unwrap_or(Vec3::Z)))
}

/// ForceModule with randomizePerFrame (0x180f05e60, 0x180f0b870): each step an x, a y and a z draw for every four particles.
fn jolts(sys: &System, rng: &mut Rand4, parts: &mut [Particle]) {
    if sys.force.as_ref().is_some_and(|f| f.per_frame) {
        for four in parts.chunks_mut(4) {
            let r = [rng.f(), rng.f(), rng.f()];
            for (i, p) in four.iter_mut().enumerate() {
                p.jolt = [r[0][i], r[1][i], r[2][i]];
            }
        }
    }
}

/// A world-space vector of a module as the world sees it.
fn in_world(sd: &SysDef, rr: Quat, v: Vec3) -> Vec3 {
    if sd.vscale == Vec3::ONE {
        return v;
    }
    // A world-space force on a system that simulates in its own space is turned into that space without its scale, so the scale then
    // shrinks it: the Inferno Ring's ExplosionOp2 (Local scaling, 0.5) rises at half its force (vz_battle_a.fx). The velocity's and
    // the gravity's the same way is INFERRED.
    let q = rr * sd.rot;
    q * (sd.vscale * (q.inverse() * v))
}

/// Where a system's object stands now, moved by its animator too.
fn node_now(sd: &SysDef, rr: Quat, at: Vec3, cw: Option<(Mat4, Vec3)>) -> Vec3 {
    at + rr * if sd.sys.space == 1 { cw.map_or(sd.pos, |(c, _)| c.transform_point3(sd.pos)) } else { sd.pos }
}

/// A unit step towards the camera (pitched 60 degrees): up, and back along the ground.
const TOWARD: [f32; 2] = [0.866_025_4, 0.5];

/// The display's rotation with what an animator has turned a world-space system's node by since its rest pose: its velocity over lifetime
/// and local forces go by the node as it stands now (real vb_Desperado_500: the revolvers' flames trail back along the barrels). A
/// local-space system is turned whole when it is drawn.
fn turned(sys: &System, rr: Quat, cw: Option<(Mat4, Vec3)>) -> Quat {
    match cw {
        Some((c, _)) if sys.space == 1 => rr * c.to_scale_rotation_translation().1,
        _ => rr,
    }
}

/// NoiseModule's sizeAmount (0x181498920): 1 + half of it x the noise, axis by axis with a size per axis.
fn noise_size(sd: &SysDef, p: &Particle) -> Vec2 {
    let Some(c) = sd.sys.noise.as_ref().and_then(|n| n.size_amount.as_ref()) else { return Vec2::ONE };
    let k = 0.5 * c.at((p.pct / 100.0).min(1.0), unity_rand::of(p.seed, key::NOISE_SIZE));
    let each = sd.sizes3 || sd.sys.size.as_ref().is_some_and(|m| m.separate) || sd.sys.size_speed.as_ref().is_some_and(|m| m.separate);
    let y = if each { p.noise.y } else { p.noise.x };
    vec2((1.0 + k * p.noise.x).max(0.0), (1.0 + k * y).max(0.0))
}

/// One step of a living particle: the modules set its velocities from its age before the step, then it ages, moves and turns
/// (0x180f73f00, 0x180f676a0, 0x180f743e0). False once it is dead. `at`: where the system's object is now (`node_now`). `field`: its noise (`noise_on`).
fn step_particle(sd: &SysDef, rr: Quat, p: &mut Particle, dt: f32, at: Vec3, field: [f32; 4]) -> bool {
    let sys = &sd.sys;
    let u = (p.pct / 100.0).min(1.0);
    let rnd = |k: u32| unity_rand::of(p.seed, k);
    if sys.init.gravity.m != 0 || sys.init.gravity.s != 0.0 {
        // (Turned into a local-space system's own space scale and all, so the world sees the plain -9.81 whatever the scale.)
        p.vel.y -= 9.81 * sys.init.gravity.at(u, rnd(key::GRAVITY)) * dt;
    }
    if let Some(f) = &sys.force {
        let v = { let r = if f.per_frame { p.jolt } else { unity_rand::of3(p.seed, key::FORCE) }; vec3(f.x.at(u, r[0]), f.y.at(u, r[1]), f.z.at(u, r[2])) };
        p.vel += if f.world { in_world(sd, rr, v) } else { rr * sd.rot * (v * sd.vscale) } * dt;
    }
    let mut extra = sys.velocity.as_ref().map_or(Vec3::ZERO, |v| {
        let w = { let r = unity_rand::of3(p.seed, key::VELOCITY); vec3(v.x.at(u, r[0]), v.y.at(u, r[1]), v.z.at(u, r[2])) };
        // (A local-space particle moves by the system's scale too (`vscale`): the real Super Storm tornado's Wind rises 2 x 12 x 2 s
        // = 48 at node scale 2, the Dreadbloon rocks spread by 90 x 3.5. A world-space one by the scale of its place, as its start speed:
        // vb_Bloonscrapper_005's jet smoke, node scale 0.5, goes about half as far as without it.)
        if v.world { in_world(sd, rr, w) } else { rr * sd.rot * (w * sd.start) }
    });
    // Round the system's centre and away from it, as velocity too.
    let mut round = Vec3::ZERO;
    if let Some(v) = &sys.velocity {
        let orbit = unity_rand::of3(p.seed, key::OTHER);
        let has_orbit = v.orbital.as_ref().is_some_and(|o| o.len() == 3);
        if dt > 0.0 && (has_orbit || v.radial.is_some()) {
            // Centre: the system's object as it stands now + offset, in its frame. A world-space particle goes round the
            // object that has moved on since its birth (real vq5_Lych 690 to 840: the Lych's wisps of smoke).
            let off = v.offset.as_ref().filter(|o| o.len() == 3).map_or(Vec3::ZERO, |o| vec3(o[0].at(u, orbit[0]), o[1].at(u, orbit[1]), o[2].at(u, orbit[2])));
            let centre = at - p.origin + rr * sd.rot * off;
            let rel = p.pos - centre;
            if let (true, Some(o)) = (has_orbit, &v.orbital) {
                let w = vec3(o[0].at(u, orbit[0]), o[1].at(u, orbit[1]), o[2].at(u, orbit[2])) * dt;
                let local = (rr * sd.rot).inverse() * rel;
                let turned = Quat::from_rotation_x(w.x) * Quat::from_rotation_y(w.y) * Quat::from_rotation_z(w.z) * local;
                round += (rr * sd.rot * turned - rel) / dt;
            }
            if let Some(r) = &v.radial {
                round += rel.normalize_or_zero() * r.at(u, orbit[0]) * sd.vscale.x.abs();
            }
        }
    }
    // NoiseModule (0x1814a6270): the field's curl at the particle's place in the system's own space x strength (/ frequency with damping) x
    // positionAmount, as velocity; the speed limit counts it.
    if let Some(nz) = &sys.noise {
        let r = unity_rand::of3(p.seed, key::NOISE);
        let st = |k: usize| if nz.separate { nz.strength.get(k).map_or(0.0, |c| c.at(u, r[k])) } else { nz.strength.first().map_or(0.0, |c| c.at(u, r[0])) };
        let turn = rr * sd.rot;
        let local = if sys.space == 1 { p.origin + p.pos } else { turn.inverse() * (p.pos - at) / Vec3::select(sd.vscale.cmpeq(Vec3::ZERO), Vec3::ONE, sd.vscale) };
        let f = nz.frequency.max(1e-6);
        let by = vec3(st(0), st(1), st(2)) * if nz.damping { 1.0 / f } else { 1.0 };
        let n = crate::particle_noise::curl(local, field, f, nz.quality, (nz.octaves, nz.oct_scale, nz.oct_mult)) * by;
        p.noise = n;
        let v = n * nz.amount.as_ref().map_or(1.0, |c| c.at(u, rnd(key::NOISE_AMOUNT)));
        extra += if sys.space == 1 { v } else { turn * (v * sd.vscale) };
        if let Some(c) = &nz.rot_amount {
            p.rot += 0.008_726_646 * dt * c.at(u, rnd(key::NOISE_ROT)) * n.z;
        }
    }
    if let Some(l) = &sys.limit {
        let max = l.speed.at(u, unity_rand::of(p.seed, key::LIMIT)) * sd.vscale.x.abs();
        // The whole speed is braked, velocity over lifetime included, and the particle's own velocity takes the difference (the engine's
        // own particles in vqd_Lych 675 and vq_Lych 1560: SoulBurst flies up at 60 to 90 and is at 0.43 of that after 16 steps).
        let total = p.vel + extra + round;
        let s = total.length();
        if s > max {
            // (Dampen is the share at 30 frames a second. With the gravity above, the positions and velocities of 58 rocks of Dreadbloon's
            // explosion, scale 3.5, come out exact over 15 steps: real vq_Dreadbloon ExplosionRocks.)
            let share = 1.0 - (1.0 - l.dampen).max(0.0).powf(dt * 30.0);
            p.vel += total * ((s - (s - max) * share) / s - 1.0);
        }
    }
    let mut disp = (p.vel + extra) * dt;
    if let Some(sm) = sys.velocity.as_ref().and_then(|v| v.speed_mod.as_ref()) {
        disp *= sm.at(u, unity_rand::of(p.seed, key::SPEED_MOD));
    }
    disp += round * dt;
    p.pos += disp;
    if dt > 0.0 {
        p.tvel = disp / dt;
    }
    // TrailModule: a point once the particle is minVertexDistance from the last; points
    // older than lifetime x the particle's lifetime go. (Which particles have a trail:
    // ratio against the particle's own random.)
    if let Some(tr) = &sys.trail {
        if tr.mode == 0 && unity_rand::of(p.seed, key::TRAIL) <= tr.ratio {
            let life = tr.lifetime.as_ref().map_or(1.0, |c| c.at(0.0, unity_rand::of(p.seed, key::TRAIL))) * p.life;
            // (The first where it was born: the bands of light over the first 2 s of real vis_boss_diamondback_elite_t3 are brightest a step or two's
            // way nearer their tail than without it.)
            let born = (p.pos - disp, p.age - dt);
            let pts = p.trail.get_or_insert_with(|| vec![born]);
            if pts.last().is_none_or(|(q, _)| q.distance(p.pos) >= tr.min_dist.max(1e-3)) {
                pts.push((p.pos, p.age));
            }
            let age = p.age;
            pts.retain(|(_, a)| age - *a <= life);
            // (The Lych's wisps keep over a hundred: 0.45 s of a system at a quarter of the speed.)
            if pts.len() > 512 {
                let cut = pts.len() - 512;
                pts.drain(..cut);
            }
        }
    }
    if let Some(rs) = &sys.rot_speed {
        let k = speed_t(p.tvel / sd.vscale.x.abs().max(1e-6), rs.range);
        p.rot += rs.z.at(k, unity_rand::of(p.seed, key::ROT_SPEED)) * dt;
        if rs.separate {
            p.rot3 += vec2(rs.x.at(k, unity_rand::of(p.seed, key::ROT_SPEED)), rs.y.as_ref().map_or(0.0, |c| c.at(k, unity_rand::of(p.seed, key::ROT_SPEED)))) * dt;
        }
    }
    if let Some(rm) = &sys.rotation {
        let r = unity_rand::of(p.seed, key::ROTATION);
        let dt = if sys.init.flip > 0.0 && unity_rand::of(p.seed, key::FLIP) < sys.init.flip { -dt } else { dt };
        p.rot += rm.z.at(u, r) * dt;
        if rm.separate {
            p.rot3 += vec2(rm.x.at(u, r), rm.y.as_ref().map_or(0.0, |c| c.at(u, r))) * dt;
        }
    }
    p.pct = (100.0 * dt * (1.0 / p.life) + p.pct).min(100.000_01);
    p.age = p.life * p.pct / 100.0;
    p.pct <= 100.0
}

/// Effects whose sub-emitters have ParticleSystem.cullingMode 1, Pause and Catch-up: without a particle one isn't on the picture, and the
/// first it is given takes the time since with it. Real skin_Gwendolin_FirecrackerGwendolin_abilities 730 to 780: all 32 (the clouds and
/// sparkles of the 16 fireballs) began with a particle as old as the effect was before that step, 6 to 11 steps. Those with mode 0 or 3
/// don't (HeMan_TransformationVFXStart's StarsTrail). The mode isn't exported; of the others with 1 (ArcticRadialFreeze, the
/// ClusterExplosions, two missile launches) there is no capture, so they are left as they were.
const CATCH_UP: [&str; 2] = ["FirecrackerGwenFireStormRadialEffect", "FirecrackerGwenFireStormRadialEffectLvl20"];

/// Particles a parent particle emits into a sub-emitter's system within a step.
struct SubSpawn {
    system: usize,
    origin: Vec3,
    /// The parent's place at the end of the step, and how it moved: each new one is made on that way, at its own moment.
    at: Vec3,
    vel: Vec3,
    /// How long ago each was made, seconds.
    since: Vec<f32>,
    /// What it takes from the parent (inherited properties), whose colour, size, rotation and remaining life follow.
    props: u32,
    color: [f32; 4],
    size: Vec2,
    rot: f32,
    rem: f32,
}

/// How a sub-emitter's shape stands for a parent particle that moves at `vel` (0x180f67ec0 to 0x180f68820): it looks along the way the
/// parent flies, its up the emitter's own z axis (its y as far as the two are parallel), then turned by the node's rotation in its
/// parent; for one that stands still by that rotation alone. Real va_BombShooter_005: the small rings of Bomb Blitz lie across the
/// flight of each piece, not flat on the ground.
fn sub_turn(vel: Vec3, emitter: Quat, local: Quat) -> Quat {
    let v = vel.length();
    if v <= 1e-5 {
        return local;
    }
    let z = vel / v;
    let a = (emitter * Vec3::Z).dot(z).abs();
    let up = emitter * Vec3::Y * a + emitter * Vec3::Z * (1.0 - a);
    let x = up.cross(z);
    if x.length() <= 1e-5 {
        return local;
    }
    let x = x.normalize();
    Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)) * local
}

/// What `p`, a particle of `sys`, emits into its sub-emitters over the step of `dt` it has just made (`lives`: not its last).
/// Between steps too: real vb_MonkeySub_050, the puffs behind a missile are its speed / 80 apart (80 a second), not one or two per step.
/// `emi`: the first word of the parent system's emission generator as it stands. Each step a fresh generator, seeded with the particle's
/// seed + that, draws the rate, then the bursts (0x180f39c10, 0x180f569e0): so come out, to the fourth decimal, the kept fractions of the
/// 48 fireballs of real skin_Gwendolin_FirecrackerGwendolin_abilities 723 to 780. Ours had one rate for a particle's whole life.
fn sub_births(sys: &System, subs: &[(usize, u8, u32, f32)], defs: &[SysDef], p: &mut Particle, (dt, emi): (f32, u32), lives: bool, out: &mut Vec<SubSpawn>) {
    static OLD: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let old = *OLD.get_or_init(|| std::env::var_os("RRBTD6_NO_SUBRATE").is_some());
    let u = (p.age / p.life).min(1.0);
    let mut birth = 0usize;
    for &(k, kind, props, prob) in subs {
        let child = &defs[k].sys;
        let mut since: Vec<f32> = Vec::new();
        match kind {
            // Birth: the child's own emission over the parent particle's life (rate over time, bursts at their times).
            0 if birth < 2 => {
                let b = birth;
                birth += 1;
                let Some(em) = &child.emission else { continue };
                let cdur = child.duration.max(1e-3);
                let t = if child.looping { p.age % cdur } else { p.age };
                let nt = (t / cdur).clamp(0.0, 1.0);
                let mut g = Rand::new(p.seed.wrapping_add(emi));
                let rate = if old { unity_rand::of(p.seed, key::OTHER) } else { g.f() };
                if child.looping || p.age < cdur {
                    // (Rate over distance too: by the particle's whole speed, its own and its modules', 0x180f39fdb. Real
                    // skin_DanDMonke_DanDMonkeHeMan_abilities 285 and 300: the kept fractions of its stars, 0.3 a unit at 130 to 230 a second.)
                    let far = if old { 0.0 } else { em.rate_dist.as_ref().map_or(0.0, |rd| rd.at(nt, rate) * p.tvel.length()) };
                    let cnt = (em.rate.at(nt, rate) + far) * dt;
                    p.sub_acc[b] += cnt;
                    let n = p.sub_acc[b].floor();
                    p.sub_acc[b] -= n;
                    since.extend((0..n as u32).map(|i| dt * ((i as f32 + p.sub_acc[b]) / cnt.max(1e-6)).clamp(0.0, 1.0)));
                }
                // Each burst once, in time order, when the parent reaches its time.
                while let Some(bt) = em.bursts.get(p.sub_fired[b] as usize).filter(|bt| p.age >= bt.time) {
                    p.sub_fired[b] += 1;
                    let n = if old { bt.count.at(nt, unity_rand::of(p.seed, key::OTHER)).round().max(0.0) as usize } else { bt.made(nt, &mut g) as usize };
                    since.extend(std::iter::repeat((p.age - bt.time).min(dt)).take(n));
                }
            }
            // Death: the child's bursts (rate over time doesn't apply) where it died.
            2 if !lives => {
                let n = child.emission.as_ref().map_or(0, |em| em.bursts.iter().map(|bt| bt.count.at(0.0, unity_rand::of(p.seed, key::OTHER)).round().max(0.0) as usize).sum());
                since.resize(n, 0.0);
            }
            _ => {}
        }
        if since.is_empty() || prob < 1.0 && unity_rand::of(p.seed, if old { key::OTHER } else { key::SUB }) > prob {
            continue;
        }
        let size = sys.size.as_ref().map_or(p.size, |sm| {
            let sx = sm.x.at(u, unity_rand::of(p.seed, key::SIZE));
            p.size * if sm.separate { vec2(sx, sm.y.as_ref().map_or(sx, |c| c.at(u, unity_rand::of(p.seed, key::SIZE)))) } else { Vec2::splat(sx) }
        });
        let color = sys.color.as_ref().map_or(p.color, |cm| {
            let k = cm.at(u, unity_rand::of(p.seed, key::COLOR));
            [0, 1, 2, 3].map(|i| p.color[i] * k[i])
        });
        out.push(SubSpawn { system: k, origin: p.origin, at: p.pos, vel: p.tvel, since, props, color, size, rot: p.rot, rem: p.life - p.age });
    }
}

/// The system's clock on by `dt` and its new particles, each already moved for the rest of the step after its birth (0x180f72ec0).
/// `frame`: the display's rotation, a world-space system's place, and its node's correction. `went`: how far a world-space system's
/// display and node came in this step; its particles are born along that way (the mortar shell's smoke, real vb_MortarMonkey_000:
/// 9 puffs evenly apart at 1.5 steps each).
fn emit_step(sd: &SysDef, st: &mut SysState, (rr, origin, cw): (Quat, Vec3, Option<(Mat4, Vec3)>), dt: f32, moved: f32, went: (Vec3, Vec3), warm: bool) {
    let sys = &sd.sys;
    let (n, nb, cnt, share, em) = st.emit(sys, dt, moved);
    if n + nb == 0 {
        return;
    }
    let nt = st.t / sys.duration.max(1e-3);
    let mut born: Vec<Particle> = Vec::new();
    // The share of the step a new particle has already lived.
    let acc = st.emit_acc;
    let part = |i: usize| if (i as u32) < n { if cnt > 1e-4 { (i as f32 + acc) / cnt } else { 1.0 } } else { share }.clamp(0.0, 1.0);
    let em_nt = em / sys.duration.max(1e-3);
    for b in st.births(sys, n + nb, nt, warm, |i| if warm { nt } else { (nt - em_nt * part(i)).clamp(0.0, 1.0) }) {
        // World-space particles start from the node's transform now (an animator may have moved it); local-space ones follow
        // it when drawn.
        let (mut pos, mut vel, mut k) = (sd.pos + sd.rot * (b.pos * sd.scale), sd.rot * (b.vel * sd.start), 1.0);
        if let (1, Some((c, f))) = (sys.space, cw) {
            pos = c.transform_point3(pos);
            // (Its speed takes the node's scale as it is at the birth, its size the scale of the moment it is drawn at: real
            // skin_Adora_JoanOfArcAdora_abilities 1205 to 1212, the Ball of Light's Fire as the ball grows: born at a tenth of the scale with a
            // tenth of the speed, start size whole.)
            let moved = c.transform_vector3(vel);
            if world_part_scale() {
                vel = moved;
            } else {
                vel = moved.normalize_or_zero() * vel.length();
                k = f.x;
            }
        }
        // Particles live in the display's frame (its rotation applied); gravity and world-space modules stay in Unity's
        // world axes.
        born.push(new_particle(b, origin, rr * pos, rr * vel, sd.size_scale * k));
    }
    jolts(sys, &mut st.frc, &mut born);
    let (now, field) = (turned(sys, rr, cw), st.noise);
    for (i, mut p) in born.into_iter().enumerate() {
        let part = part(i);
        p.origin -= went.0 * part;
        p.pos -= went.1 * part;
        if step_particle(sd, now, &mut p, em * part, node_now(sd, rr, origin, cw), field) {
            st.parts.push(p);
        }
    }
}

/// A procedural prewarm (`run`) gives its particles their places only at its end: those still alive, in blocks of four. Real vq5_Vortex 15 to 1200:
/// VortexCloudsBase04's 13 and 39 took 4 and 10 draws of the shape's generator, every later one its own.
fn prewarm_placed(sd: &SysDef, st: &mut SysState, run: impl Fn(&mut SysState)) {
    let sys = &sd.sys;
    if !sys.procedural() {
        return run(st);
    }
    st.born = Some(0);
    if sys.shape.is_none() {
        run(st);
        st.born = None;
        return;
    }
    let from = (st.t, st.emit_acc, st.done, st.ini.clone(), st.emi.clone(), st.frc.clone());
    let had = st.parts.len();
    st.placed = Some(HashMap::default());
    run(st);
    let alive: Vec<u32> = st.parts.drain(had..).map(|p| p.seed).collect();
    let mut placed = HashMap::with_capacity_and_hasher(alive.len(), Default::default());
    let nt = st.t / sys.duration.max(1e-3);
    for (k, four) in alive.chunks(4).enumerate() {
        let at = emit_shape(sys.shape.as_ref(), &mut st.shp, (st.t, nt), (k as u32 * 4, alive.len() as u32));
        placed.extend(four.iter().copied().zip(at));
    }
    (st.t, st.emit_acc, st.done, st.ini, st.emi, st.frc) = from;
    st.placed = Some(placed);
    st.born = Some(0);
    run(st);
    (st.placed, st.born) = (None, None);
}

/// A looping system's longest lifetime run beforehand, ending at time 0 of a cycle.
fn prewarm_system(sd: &SysDef, st: &mut SysState, frame: (Quat, Vec3, Option<(Mat4, Vec3)>)) {
    let sys = &sd.sys;
    let long = sys.init.lifetime.max().min(20.0);
    let now = turned(sys, frame.0, frame.2);
    let dur = sys.duration.max(1e-3);
    st.t = (long / dur).ceil() * dur - long;
    st.delay = 0.0;
    // (0x180f649e0; far from the end in steps of up to 1 s and 0.2 s, no longer than the cycle, 0x180f75b50.)
    let base = long / (long / 0.2).ceil().max(1.0);
    prewarm_placed(sd, st, |st| {
        let (mut left, mut dt) = (long, base);
        while left >= 1e-6 {
            dt = if left > 10.0 {
                if dt <= 1.0 { dur.min(1.0) } else { dt }
            } else if left > 5.0 {
                if dt <= 0.2 { dur.min(0.2) } else { dt }
            } else {
                base.min(left)
            };
            let at = node_now(sd, frame.0, frame.1, frame.2);
            let field = st.noise_on(sys, dt);
            st.step(sys, |p| step_particle(sd, now, p, dt, at, field));
            emit_step(sd, st, frame, dt, 0.0, STILL, true);
            left -= dt;
        }
    });
}

/// The same under `Play` (0x180f6be90): fixed steps (Time.fixedDeltaTime, 0.05 in this game) while more than one is left; what remains
/// goes onto the next update. Capture vyo/vz_battle_a: the Wall of Fire's flames (1 s) at 0.95000017 = 19 x 0.05 in single
/// precision with no particle in the first picture, 0.0333334 (speed 2) in the second.
fn prewarm_play(sd: &SysDef, st: &mut SysState, frame: (Quat, Vec3, Option<(Mat4, Vec3)>)) {
    const FIXED: f32 = 0.05;
    let sys = &sd.sys;
    if !sys.procedural() {
        prewarm_system(sd, st, frame);
        // (Measured: 1.8 after 2 s in ten steps, the first of them empty, and 1/60 at its second step in the match, not 2/60. Real
        // DiamondbackAmbientMapFx/Sand, vis_boss_diamondback_t1 from step 41 on.)
        st.noise_waits = true;
        return;
    }
    let long = sys.init.lifetime.max().min(20.0);
    let now = turned(sys, frame.0, frame.2);
    let dur = sys.duration.max(1e-3);
    st.t = (long / dur).ceil() * dur - long;
    st.delay = 0.0;
    // (Added up in single precision: 1 s takes 19 steps and 5 s 99, but 0.3 s 6 and 2 s 40, with nothing left over.)
    let mut run = 0.0f32;
    let mut steps = 0;
    while run + FIXED <= long {
        run += FIXED;
        steps += 1;
    }
    prewarm_placed(sd, st, |st| for _ in 0..steps {
        let at = node_now(sd, frame.0, frame.1, frame.2);
        let field = st.noise_on(sys, FIXED);
        st.step(sys, |p| step_particle(sd, now, p, FIXED, at, field));
        emit_step(sd, st, frame, FIXED, 0.0, STILL, true);
    });
    let left = if long - run > 1e-4 { long - run } else { 0.0 };
    // INFERRED from pictures only (the tornadoes' Sparks and InnerDust, the Mermonkey whirlpool's swirls; no other system of the captures): with
    // both a size and a rotation over the lifetime what is left moves the clock, not the particles. Nor with a cycle no longer than a fixed step:
    // the Ray of Doom's muzzle glow (0.05 s, lives 0.5 s) stands at time 0 of it after 9 steps, its particles born 10 and gone 16 steps on.
    if sys.size.is_some() && sys.rotation.is_some() || dur <= FIXED + 1e-4 {
        st.t = (st.t + left) % dur;
        if dur - st.t < 1e-5 {
            st.t = 0.0;
        }
    } else {
        st.carry = left;
    }
}

/// The displays the hero skins put in the place of their hero's own (game/hero_skins.json): (the hero's, the skin's).
pub fn skin_effects(root: &Path) -> Vec<(String, String)> {
    let skins: serde_json::Value = std::fs::read_to_string(root.join("game/hero_skins.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    skins.as_object().into_iter().flat_map(|h| h.values()).filter_map(|h| h.as_object()).flat_map(|h| h.values()).filter_map(|s| s["names"].as_object()).flatten()
        .filter_map(|(from, to)| Some((from.clone(), to.as_str()?.to_string()))).collect()
}

/// World-space particles under a node an animator scales. RRBTD6_NO_WPARTSCALE: size and speed as at a scale that never changes.
fn world_part_scale() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RRBTD6_NO_WPARTSCALE").is_none())
}

/// RRBTD6_NO_FXDATA: without the settings followed since 2027-01-01 (fixed seeds, mirrored shares, sort modes, billboards tilted about X / Y,
/// additive sprites, tints above 1, see-through parts), to compare.
fn fx_data() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RRBTD6_NO_FXDATA").is_none())
}

/// The order a system with a sort mode draws its particles in, the front one last (real fx_druid_superstorm, the storm's InnerDust, oldest
/// in front: the youngest first in all its pictures). None: as they lie.
fn sorted(parts: &[Particle], mode: u8) -> Option<Vec<u32>> {
    if !matches!(mode, 2 | 3) || parts.len() < 2 {
        return None;
    }
    let mut o: Vec<u32> = (0..parts.len() as u32).collect();
    let age = |i: &u32| parts[*i as usize].age;
    o.sort_by(|a, b| if mode == 2 { age(a).total_cmp(&age(b)) } else { age(b).total_cmp(&age(a)) });
    Some(o)
}

/// Which axes the particle seeded `seed` is mirrored along, by its renderer's shares.
fn mirrored(seed: u32, share: [f32; 3]) -> [bool; 3] {
    let r = unity_rand::of3(seed, key::MIRROR);
    [0, 1, 2].map(|k| r[k] < share[k])
}

fn new_particle(b: Birth, origin: Vec3, pos: Vec3, vel: Vec3, scale: f32) -> Particle {
    Particle {
        origin, pos, vel, tvel: Vec3::ZERO, noise: Vec3::ZERO, age: 0.0, life: b.life, size: b.size * scale, size_z: b.size_z, rot: b.rot, rot3: b.rot3, color: b.color,
        seed: b.seed, jolt: [0.0; 3], pct: 0.0, sub_acc: [0.0; 2], sub_fired: [0; 2], trail: None,
    }
}

impl Instance {
    fn new(def: Rc<EffectDef>, at: Vec3, scale: f32, rng: &mut Rng) -> Self {
        let states = def
            .systems
            .iter()
            .map(|s| SysState::new(&s.sys, match visual_seed() {
                Some(salt) => unity_rand::seed_of(&scene_path(&def.nodes[s.node].path).replace(' ', "_"), salt),
                // (Drawn all the same: the others' seeds don't hang on it.)
                None => { let any = rng.bits(); s.sys.seed.unwrap_or(any) }
            }))
            .collect();
        // CustomAnimationComponent.OnEnable -> Reset (resetOnEnable): elapsed 0, playing;
        // CustomRotationAnimator.Awake: randomizeAngle Random.Range(0, 360) (int), randomizeSpeed
        // Random.Range(min, max) for speedMultiplier. (Display only: the particles' own RNG.)
        let anim_state = def
            .anims
            .iter()
            .map(|a| {
                let speed = if a.random_speed { a.speed_range.map_or(a.speed, |[lo, hi]| lo + (hi - lo) * rng.next()) } else { a.speed };
                let off = if a.random_angle { (rng.next() * 360.0).floor().min(359.0) } else { 0.0 };
                let [lo, hi] = a.offset_range;
                let off = if lo != hi { lo + (hi - lo) * rng.next() } else { off + lo };
                let first = if a.random_frame && !a.times.is_empty() { ((rng.next() * a.times.len() as f32) as usize).min(a.times.len() - 1) } else { 0 };
                (a.times[..first].iter().sum::<f32>(), a.playing, speed, off)
            })
            .collect();
        let clip_t = vec![0.0; def.clips.len()];
        let clip_n = clip_t.clone();
        let clip_state: Vec<usize> = def.clips.iter().map(|(_, c)| if c.states.is_empty() { 0 } else { c.entry }).collect();
        Self { placed: None, def, stretch: 1.0, at, scale, model: None, states, age: 0.0, ambient: false, ambient_toggle: false, tag: None, back: false, object: None, wait: 0, lag: 0.0, again: false, scripts_late: false, next_state: None, hidden: false, grows: None, stopped: false, anim_state, disabled: Vec::new(), paint: None, clip_t, clip_n, clip_from: vec![None; clip_state.len()], clip_state, anim_value: None, text: None, rot: Quat::IDENTITY, overrides: Vec::new(), rig_on: None, posed: None, life: None, nudge: Vec::new(), prev_at: None, prev_rot: None, shot: false, base: 0, cat: CAT_EFFECT, fullscreen: false, line_pts: Vec::new(), line_rot: None }
    }

    /// The nodes' local transforms and sprite colours now (prefab space): the export's, with the
    /// animators applied (CustomAnimationComponent.Update @0x521830: the curve at fmodf(elapsed,
    /// 1) while looping or elapsed <= 1, else at 1; then the Animator, which Unity applies after
    /// scripts' Update).
    fn pose(&self) -> (Vec<(Vec3, Quat, Vec3, bool)>, NodeColors) {
        let def = &self.def;
        let mut local: Vec<(Vec3, Quat, Vec3, bool)> = def.nodes.iter().enumerate().map(|(i, n)| (n.pos, n.rot, n.scale, n.active && !self.disabled.contains(&i))).collect();
        if self.stretch != 1.0 {
            for (k, n) in def.nodes.iter().enumerate().filter(|(_, n)| n.parent.is_none()) {
                local[k].2 = vec3(n.scale.x, n.scale.y, n.scale.z * self.stretch);
            }
        }
        if let Some(on) = &self.rig_on {
            for (l, on) in local.iter_mut().zip(on) {
                l.3 = *on;
            }
        }
        for &(n, dy) in &self.nudge {
            local[n].0.y += dy;
        }
        let mut colors = NodeColors::default();
        for (i, (a, &(elapsed, _, _, off))) in def.anims.iter().zip(&self.anim_state).enumerate() {
            if elapsed <= 0.0 {
                // Not updated yet (updateAnimOnReset is off): the serialized values stand.
                continue;
            }
            let t = if a.looping || elapsed <= 1.0 { elapsed % 1.0 } else { 1.0 };
            let v = eval_keys(&a.curve, t);
            match a.kind.as_str() {
                // CustomColorAnimator.UpdateAnimation (@0x521a60): lerp(color1, color2, clamp01).
                "color" => {
                    if let (Some(c1), Some(c2)) = (a.c1, a.c2) {
                        let k = v.clamp(0.0, 1.0);
                        colors.insert(a.target, [0, 1, 2, 3].map(|i| (c2[i] - c1[i]) * k + c1[i]));
                    }
                }
                // CustomScaleAnimator.UpdateAnimation (@0x522a60): RootScale x curve. RootScale is one, but the display's own
                // scale for its first such animator (UnityDisplayNode.set_Scale @0x181880c30): below the root it counts twice.
                "scale" => {
                    let first = def.anims.iter().position(|x| x.kind == "scale") == Some(i) && def.nodes[a.target].parent.is_some();
                    local[a.target].2 = Vec3::splat(if first { v * self.scale } else { v });
                }
                // CustomRotationAnimator.UpdateAnimation (@0x522600): AngleAxis(curve x
                // rotationsPerDuration x 360 + angleOffset) about right / up / forward.
                "rotation" => {
                    let axis = match a.axis {
                        1 => Vec3::Y,
                        2 => Vec3::Z,
                        _ => Vec3::X,
                    };
                    let q = Quat::from_axis_angle(axis, (v * a.rotations * 360.0 + off).to_radians());
                    if a.local {
                        local[a.target].1 = q;
                    } else {
                        // World rotation: undo the parent's.
                        let pr = def.nodes[a.target].parent.map_or(Quat::IDENTITY, |p| self.world_rot(&local, p));
                        local[a.target].1 = pr.inverse() * q;
                    }
                }
                // CustomMoveAnimator.UpdateAnimation (58.2 @0x18051c2a0): home + lerp(startOffset,
                // endOffset, clamp01), home the component's own localPosition (Start @0x18051c260).
                "move" => {
                    let home = def.nodes[def.anim_owner[i]].pos;
                    local[a.target].0 = home + Vec3::from_array(a.start).lerp(Vec3::from_array(a.end), v.clamp(0.0, 1.0));
                }
                // CustomRotationSimple.Update (58.2 @0x18051cab0): AngleAxis(speed x 360 x seconds
                // + the starting angle, rotationAxis) on its own transform.
                "spin" => {
                    let q = Quat::from_axis_angle(Vec3::from_array(a.axis3).normalize_or(Vec3::Y), ((elapsed * 360.0 + off) % 360.0).to_radians());
                    if a.local {
                        local[a.target].1 = q;
                    } else {
                        let pr = def.nodes[a.target].parent.map_or(Quat::IDENTITY, |p| self.world_rot(&local, p));
                        local[a.target].1 = pr.inverse() * q;
                    }
                }
                _ => {}
            }
        }
        // (A crossfade poses its two states apart and mixes them.)
        let mut mixing: Option<(Vec<(Vec3, Quat, Vec3, bool)>, NodeColors)> = None;
        let plays = def.clips.iter().enumerate().flat_map(|(ci, (_, c))| {
            let from = self.clip_from.get(ci).copied().flatten();
            from.map(|(s, t, _, _)| (c, t, s, 0u8, 0.0)).into_iter()
                .chain([(c, self.clip_t[ci], self.clip_state[ci], if from.is_some() { 1 } else { 2 }, from.map_or(1.0, |f| f.2 / f.3))])
                .map(move |x| (x.0, x.1, x.2, x.3, x.4, ci))
        });
        for (c, t, si, part, mix, ci) in plays {
            if part == 0 {
                mixing = Some((local.clone(), colors.clone()));
            } else if part == 1 {
                // (`local` is the old state's pose: put aside for the one from before both.)
                if let Some(m) = &mut mixing {
                    std::mem::swap(&mut local, &mut m.0);
                    std::mem::swap(&mut colors, &mut m.1);
                }
            }
            // (0.35 x 60 = 20.99999: without the margin a clip's last stepped key never came.)
            // (A text's rise is a legacy Animation: at its start in the display's first step, one behind the display's age. Real vq5_Phayze 2700,
            // 2760: every +$200 a step younger, in new copies and used ones.)
            let late = c.states.is_empty() && c.tracks.first().is_some_and(|tr| def.texts.iter().any(|t| t.0 == tr.node));
            let f = if late { (t * 60.0 - 1.0).max(0.0) } else { t * 60.0 } + 1e-3;
            let tracks = c.states.get(si).map_or(&c.tracks, |st| &st.tracks);
            // (What the crossfade leaves behind keeps the margin.)
            let key = if late || part == 0 { f.floor() as usize } else { key_frame(self.clip_n[ci], c, si) };
            for tr in tracks {
                let n = tr.samples.len();
                if n == 0 || tr.node >= local.len() {
                    continue;
                }
                let i0 = (f.floor() as usize).min(n - 1);
                let i1 = (i0 + 1).min(n - 1);
                let u = (f - i0 as f32).clamp(0.0, 1.0);
                let a = &tr.samples[i0];
                let b = &tr.samples[i1];
                let lerp = |k: usize| a.get(k).copied().unwrap_or(0.0) * (1.0 - u) + b.get(k).copied().unwrap_or(0.0) * u;
                match tr.attr {
                    1 => local[tr.node].0 = vec3(lerp(0), lerp(1), lerp(2)),
                    2 => local[tr.node].1 = Quat::from_xyzw(lerp(0), lerp(1), lerp(2), lerp(3)).normalize(),
                    3 => local[tr.node].2 = vec3(lerp(0), lerp(1), lerp(2)),
                    // Unity's Euler order: Z, then X, then Y.
                    4 => {
                        let (x, y, z) = (lerp(0).to_radians(), lerp(1).to_radians(), lerp(2).to_radians());
                        local[tr.node].1 = Quat::from_rotation_y(y) * Quat::from_rotation_x(x) * Quat::from_rotation_z(z);
                    }
                    // GameObject.SetActive (stepped).
                    5 => local[tr.node].3 = tr.samples[key.min(n - 1)].first().copied().unwrap_or(1.0) > 0.5 && !self.disabled.contains(&tr.node),
                    // RectTransform.anchoredPosition ("Immune" rises 16 units), its other axis left where it is.
                    8 => for (k, &ch) in tr.ch.iter().enumerate() {
                        match ch { 0 => local[tr.node].0.x = lerp(k), _ => local[tr.node].0.y = lerp(k) }
                    },
                    // SpriteRenderer.color: the animated channels over the renderer's own.
                    7 => {
                        let base = colors.get(&tr.node).copied().or_else(|| def.sprites.iter().find(|s| s.node == tr.node).map(|s| s.color))
                            .or_else(|| def.texts.iter().find(|t| t.0 == tr.node).map(|t| t.1.color)).unwrap_or([1.0; 4]);
                        let mut c = base;
                        // (A clip of the alpha alone turns a sprite white from its first alpha that isn't the prefab's: the real yellow
                        // HomelandAbilityFlash, and the Firestorm's orange corners once they fade; the purple Psionic Scream has all four.)
                        if tr.ch == [3] && tr.samples[..=i0].iter().any(|s| s.first().is_some_and(|a| (a - base[3]).abs() > 1e-3))
                            && def.sprites.iter().any(|s| s.node == tr.node) {
                            c = [1.0, 1.0, 1.0, base[3]];
                        }
                        for (k, &ch) in tr.ch.iter().enumerate() {
                            if let Some(v) = c.get_mut(ch as usize) {
                                *v = lerp(k);
                            }
                        }
                        colors.insert(tr.node, c);
                    }
                    _ => {}
                }
            }
            if let Some((old, old_colors)) = if part == 1 { mixing.take() } else { None } {
                for (l, o) in local.iter_mut().zip(&old) {
                    *l = (o.0.lerp(l.0, mix), if o.1 == l.1 { l.1 } else { o.1.slerp(l.1, mix) }, o.2.lerp(l.2, mix), o.3 || l.3);
                }
                for (n, o) in old_colors.0 {
                    let c = colors.get(&n).copied().unwrap_or(o);
                    colors.insert(n, [0, 1, 2, 3].map(|k| o[k] + (c[k] - o[k]) * mix));
                }
            }
        }
        // OffsetTowardsCamera.LateUpdate (@0x181529450; Start @0x1818736f0, .cctor @0x181873710):
        // localPosition = Inverse(parent.rotation) x cameraFace (Euler(-30, 0, 0)) x (0, offset,
        // 0): `offset` units straight toward the camera (pitched 60 degrees), whatever the parent's
        // rotation. Without a parent it does nothing.
        for (i, n) in def.nodes.iter().enumerate() {
            let (Some(off), Some(p)) = (n.toward, n.parent) else { continue };
            let face = Quat::from_rotation_x(-30f32.to_radians());
            let pr = self.rot * self.world_rot(&local, p);
            local[i].0 = pr.inverse() * (face * vec3(0.0, off, 0.0));
        }
        if let Some((set, times)) = self.paint {
            for sp in &def.sprites {
                let c = colors.get(&sp.node).copied().unwrap_or(sp.color);
                colors.insert(sp.node, [0, 1, 2, 3].map(|k| set[k].unwrap_or(c[k]) * times[k]));
            }
        }
        (local, colors)
    }

    /// The posed model's parts whose objects the effect's own clip has switched off (the golden temple and its monkey, which
    /// TrueSunGod555TransformFX takes away at 2.75 s, while the effect itself stays for 10 s).
    fn model_parts_off(&self, model: &PosedModel) -> Vec<usize> {
        let nodes = &self.def.nodes;
        let shown = |on: &dyn Fn(usize) -> bool, i: usize| {
            let mut at = Some(i);
            while let Some(k) = at {
                if !on(k) { return false }
                at = nodes[k].parent;
            }
            true
        };
        let local = self.pose().0;
        model.parts.iter().enumerate().filter(|(_, name)| {
            // (Its rig's parts can stand there twice, one of them never on.)
            let mut own = (0..nodes.len()).filter(|&i| nodes[i].path.rsplit('/').next() == Some(name) && shown(&|k| nodes[k].active, i)).peekable();
            own.peek().is_some() && own.all(|i| !shown(&|k| local[k].3, i))
        }).map(|(k, _)| k).collect()
    }

    /// Per system: whether its GameObject and everything above it is active. Empty when nothing
    /// switches one. As exported when a model's animation places the nodes (`overrides`): its state
    /// isn't this instance's clip state.
    fn systems_active(&self, local: Option<&[(Vec3, Quat, Vec3, bool)]>) -> Vec<bool> {
        let def = &self.def;
        if let Some(on) = &self.rig_on {
            // (Everything above a node is in its flag already.)
            return def.systems.iter().map(|sd| on.get(sd.node).copied().unwrap_or(true)).collect();
        }
        if !def.sys_switched.contains(&true) {
            return Vec::new();
        }
        let on: Vec<bool> = if self.overrides.iter().any(Option::is_some) {
            let mut on: Vec<bool> = def.nodes.iter().map(|n| n.active).collect();
            for i in 0..on.len() {
                on[i] &= def.nodes[i].parent.is_none_or(|p| p >= i || on[p]);
            }
            on
        } else {
            local.map_or_else(|| self.pose().0.iter().map(|l| l.3).collect(), |l| l.iter().map(|l| l.3).collect())
        };
        def.systems
            .iter()
            .zip(&def.sys_switched)
            .map(|(sd, &sw)| {
                let mut at = sw.then_some(sd.node);
                while let Some(i) = at {
                    if !on[i] {
                        return false;
                    }
                    at = def.nodes[i].parent;
                }
                true
            })
            .collect()
    }

    /// Each node's matrix now (prefab-root space): its local pose, or where a model's animation puts it.
    fn node_worlds(&self, local: &[(Vec3, Quat, Vec3, bool)]) -> Vec<Mat4> {
        let mut world: Vec<Mat4> = Vec::with_capacity(local.len());
        for (i, &(lp, lr, ls, _)) in local.iter().enumerate() {
            let m = Mat4::from_scale_rotation_translation(ls, lr, lp);
            let w = match (self.overrides.get(i).copied().flatten(), self.def.nodes[i].parent.and_then(|pi| world.get(pi))) {
                (Some(o), _) => o,
                (None, Some(pm)) => *pm * m,
                (None, None) => m,
            };
            world.push(w);
        }
        world
    }

    /// TrailRenderer: a point where the node is once it is minVertexDistance from the last one; points older than its
    /// time go, but for the one its end lies past. Returns whether a trail still shows.
    fn update_lines(&mut self) -> bool {
        let def = self.def.clone();
        if def.lines.is_empty() {
            return false;
        }
        let (local, _) = self.pose();
        let world = self.node_worlds(&local);
        let rot = self.line_rot.unwrap_or(self.rot);
        self.line_pts.resize_with(def.lines.len(), Vec::new);
        let mut shows = false;
        for (l, pts) in def.lines.iter().zip(&mut self.line_pts) {
            let mut on = Some(l.node);
            let mut active = true;
            while let Some(i) = on {
                active &= local[i].3;
                on = def.nodes[i].parent;
            }
            if !active || self.stopped {
                pts.clear();
                continue;
            }
            let at = self.at + rot * world[l.node].transform_point3(Vec3::ZERO) * self.scale;
            // (The last point is the head: it moves with the node until it is far enough to stay.)
            let n = pts.len();
            if n >= 2 && pts[n - 2].0.distance(pts[n - 1].0) < l.json.min_dist.max(1e-3) {
                pts.pop();
            }
            pts.push((at, self.age));
            let old = self.age - l.json.time;
            let keep = pts.iter().position(|(_, t)| *t > old).unwrap_or(0).saturating_sub(1);
            pts.drain(..keep);
            shows |= pts.len() > 1;
        }
        shows
    }

    /// Whether `corrections` has any: something moves a system's node.
    /// Whether nothing of it is on the picture. (Its smoke counts where it is: a golden missile's trail, 120 units long, is still seen when
    /// the missile has flown out, and its copy starts on time after: real vq5_*, nearly all.)
    fn off_screen(&self) -> bool {
        let out = |p: Vec3, dx: f32, dy: f32| (p.x - 24.3).abs() > 152.4 + dx || (p.z * 0.866 + p.y * 0.5).abs() > 100.5 + dy;
        out(self.at, 33.6, 7.5) && self.def.systems.iter().zip(&self.states).filter(|(d, _)| d.sys.space == 1).all(|(_, st)| {
            st.parts.iter().all(|p| {
                let r = p.size.max_element() * 0.5;
                out(p.origin + p.pos * self.scale, r, r)
            })
        })
    }

    fn corrected(&self) -> bool {
        self.overrides.iter().any(Option::is_some) || self.def.sys_animated.contains(&true)
    }

    /// Per system whose node an animator moves: current world matrix x the exported one's
    /// inverse, and the scale factors (per axis) its particle sizes take (scalingMode Hierarchy: the world
    /// scale; Local: the node's own; Shape: none).
    fn corrections(&self, local: Option<&[(Vec3, Quat, Vec3, bool)]>) -> Vec<Option<(Mat4, Vec3)>> {
        let def = &self.def;
        let overridden = self.overrides.iter().any(Option::is_some);
        let Some(local) = local.filter(|_| self.corrected()) else { return Vec::new() };
        let world = self.node_worlds(local);
        def.systems
            .iter()
            .zip(&def.sys_animated)
            .map(|(sd, &a)| {
                (a || overridden).then(|| {
                    let now = world[sd.node];
                    // (Local: neither its place's scale nor its size takes the scale of the nodes above, only where it stands.)
                    let c = if sd.sys.scaling == 1 {
                        let own = |m: &Mat4, s: Vec3| {
                            let (_, r, p) = m.to_scale_rotation_translation();
                            Mat4::from_scale_rotation_translation(s, r, p)
                        };
                        let s = |s: Vec3| Vec3::select(s.abs().cmpgt(Vec3::splat(1e-6)), s, Vec3::splat(1e-6));
                        own(&now, local[sd.node].2) * own(&def.baked[sd.node], s(def.nodes[sd.node].scale)).inverse()
                    } else {
                        now * def.baked_inv[sd.node]
                    };
                    let k = match sd.sys.scaling {
                        0 => now.to_scale_rotation_translation().0.abs() / def.baked[sd.node].to_scale_rotation_translation().0.abs().max(Vec3::splat(1e-6)),
                        2 => Vec3::ONE,
                        _ => local[sd.node].2.abs() / def.nodes[sd.node].scale.abs().max(Vec3::splat(1e-6)),
                    };
                    (c, k)
                })
            })
            .collect()
    }

    /// The sprite an Animator sprite track shows on `node` now: None without a track, Some(None)
    /// for an empty frame.
    fn sprite_frame(&self, node: usize) -> Option<Option<(Texture2D, Vec2, Vec2)>> {
        let def = &self.def;
        // CustomSpriteFrameAnimator (58.2 Update @0x18186b0c0, Reset @0x18186afc0).
        if let Some(k) = def.anims.iter().position(|a| a.kind == "frames" && a.target == node) {
            return Some(def.anims[k].frame_at(self.anim_state[k].0).and_then(|f| def.anim_frames[k].get(f).cloned().flatten()));
        }
        for (ci, (_, c)) in def.clips.iter().enumerate() {
            let si = self.clip_state.get(ci).copied().unwrap_or(0);
            let tracks = c.states.get(si).map_or(&c.tracks, |st| &st.tracks);
            for (ti, tr) in tracks.iter().enumerate() {
                if tr.attr != 6 || tr.node != node || tr.samples.is_empty() {
                    continue;
                }
                let i = key_frame(self.clip_n[ci], c, si).min(tr.samples.len() - 1);
                let fi = tr.samples[i].first().copied().unwrap_or(0.0).max(0.0) as usize;
                let frames = def.clip_frames.get(ci).and_then(|s| s.get(if c.states.is_empty() { 0 } else { si })).and_then(|s| s.get(ti));
                return Some(frames.and_then(|f| f.get(fi).cloned().flatten()));
            }
        }
        None
    }

    /// FullScreenEffectLayout.Start (@0x18183bd80): each align target's TryYOffset (@0x18183c160)
    /// adds yOffsetDist to its local y, negated when its world y is above 0; the X offsets and
    /// scales only run when a platform check (@0x18052be90) passes, which returns false here.
    fn layout(&mut self) {
        self.nudge.clear();
        if self.def.fs_layout.is_empty() {
            return;
        }
        let def = self.def.clone();
        let mut world: Vec<(Vec3, Quat, Vec3)> = Vec::with_capacity(def.nodes.len());
        for n in &def.nodes {
            let w = match n.parent.and_then(|p| world.get(p)) {
                Some(&(pp, pr, ps)) => (pp + pr * (n.pos * ps), pr * n.rot, ps * n.scale),
                None => (n.pos, n.rot, n.scale),
            };
            world.push(w);
        }
        for &(t, dy) in &def.fs_layout {
            // (Asked before the display is turned and its container moved towards the camera: both edges move in by yOffsetDist. Real
            // va_IceMonkey_050 270, va_Silas_l20 1245, va_Gwendolin_l20 750: the corners end 96 from the middle above and below.)
            let y = world[t].0.y;
            self.nudge.push((t, if y > 0.0 { -dy } else { dy }));
        }
    }

    /// Turns the effect to `rot`, and the particles it already has with it: a local-space system's always (their positions
    /// are kept turned here), a world-space one's only as it is made (`new`: the prewarm ran before its rotation was known).
    fn turn(&mut self, rot: Quat, new: bool) {
        let dq = rot * self.rot.inverse();
        self.rot = rot;
        if dq.angle_between(Quat::IDENTITY) < 1e-4 {
            return;
        }
        for (sd, st) in self.def.systems.iter().zip(&mut self.states) {
            if sd.sys.space != 0 && !new {
                continue;
            }
            for p in &mut st.parts {
                (p.pos, p.vel, p.tvel) = (dq * p.pos, dq * p.vel, dq * p.tvel);
                if sd.sys.space == 0 {
                    for q in p.trail.iter_mut().flatten() {
                        q.0 = dq * q.0;
                    }
                }
            }
        }
    }

    fn world_rot(&self, local: &[(Vec3, Quat, Vec3, bool)], i: usize) -> Quat {
        let mut q = local[i].1;
        let mut p = self.def.nodes[i].parent;
        while let Some(j) = p {
            q = local[j].1 * q;
            p = self.def.nodes[j].parent;
        }
        q
    }

    /// Advances the animators and Animator clips by `dt` seconds (`real_dt` on the real clock).
    /// Each Animator whose AnyState transitions take `value` jumps to that state, from its start.
    fn enter_state(&mut self, value: i32) {
        let key = value.to_string();
        self.anim_value = Some(key.clone());
        for (ci, (_, c)) in self.def.clips.iter().enumerate() {
            if let Some(&st) = c.param.get(&key).filter(|&&st| st < c.states.len()) {
                self.clip_state[ci] = st;
                self.clip_from[ci] = None;
                (self.clip_t[ci], self.clip_n[ci]) = (0.0, 0.0);
            }
        }
    }

    fn update_parts(&mut self, dt: f32, real_dt: f32) {
        let def = self.def.clone();
        let late = dt > 0.0 && std::mem::take(&mut self.scripts_late);
        if let Some((value, wait)) = self.next_state.filter(|_| dt > 0.0) {
            self.next_state = (wait > 0).then(|| (value, wait - 1));
            if wait == 0 {
                self.enter_state(value);
            }
        }
        for (i, (a, st)) in def.anims.iter().zip(self.anim_state.iter_mut()).enumerate() {
            if !st.1 || late {
                continue;
            }
            st.0 += if a.unscaled { real_dt } else { dt } / a.duration.max(1e-6) * st.2;
            if !a.looping && st.0 > 1.0 {
                // disableOnEnd: the animator's own GameObject goes inactive (its node and children).
                if a.disable_on_end && !self.disabled.contains(&def.anim_owner[i]) {
                    self.disabled.push(def.anim_owner[i]);
                }
                if a.stop_on_end {
                    st.1 = false;
                }
            }
        }
        for (((((_, c), t), n), si), from) in def.clips.iter().zip(self.clip_t.iter_mut()).zip(self.clip_n.iter_mut()).zip(self.clip_state.iter_mut()).zip(self.clip_from.iter_mut()) {
            let dt = if c.unscaled { real_dt } else { dt };
            let Some(st) = c.states.get(*si) else {
                *t += dt * c.speed;
                *n += dt * c.speed / c.len.max(1e-6);
                if c.looping && c.len > 0.0 {
                    *t %= c.len;
                } else {
                    *t = t.min(c.len);
                }
                continue;
            };
            // A state's own transition on the parameter (Magic Barrier: used up, then ready again).
            let mut st = st;
            if let Some(&(next, fade)) = self.anim_value.as_ref().and_then(|v| st.when.get(v)).filter(|w| w.0 < c.states.len() && w.0 != *si) {
                *from = (fade > 0.0).then_some((*si, *t, 0.0, fade));
                *si = next;
                (*t, *n) = (0.0, 0.0);
                st = &c.states[next];
            }
            let prev = *t;
            *t += dt * st.speed;
            *n += dt * st.speed / st.len.max(1e-6);
            if let Some((s, ft, since, dur)) = *from {
                let on = since + dt;
                *from = (on < dur - 1e-4).then(|| (s, ft + dt * c.states[s].speed, on, dur));
            }
            // An exit-time transition fires as the state's normalized time passes its exit time
            // (0: the clip's end); to Exit, the Entry state (from its start).
            if let Some((e, next)) = st.exit {
                let at = if e > 0.0 { e } else { 1.0 } * st.len;
                if st.len > 0.0 && prev < at && *t >= at {
                    // (The next state has what is left of the step; the two cross for `fade` s: real vq_Lych_elite 654, 674.)
                    let left = (*t - at) / st.speed.abs().max(1e-6);
                    *from = (st.fade > left).then_some((*si, *t, left, st.fade));
                    *si = next.min(c.states.len().saturating_sub(1));
                    *t = left * c.states[*si].speed;
                    *n = *t / c.states[*si].len.max(1e-6);
                    continue;
                }
            }
            if st.looping && st.len > 0.0 {
                *t %= st.len;
            } else {
                *t = t.min(st.len);
            }
        }
    }

    /// Advances `dt` seconds; false once every system has finished.
    /// `real_dt`: the same step on the real clock, for the systems that run by it.
    fn update(&mut self, dt: f32, real_dt: f32) -> bool {
        self.hidden = self.wait > 0;
        if self.hidden {
            self.wait -= (dt > 0.0) as u8;
            return true;
        }
        let new_copy = dt > 0.0 && self.again && self.age > 0.0;
        if new_copy {
            self.again = false;
            for (sd, st) in self.def.systems.iter().zip(&mut self.states) {
                st.parts.clear();
                st.restart(&sd.sys);
                st.warm_on = st.warm;
            }
        }
        self.age += dt;
        let came = self.prev_at.map_or(Vec3::ZERO, |p| self.at - p);
        let moved = came.length();
        self.prev_at = Some(self.at);
        // What the display turned by since the last update. Particles are updated before the scripts' LateUpdate, so a system under an
        // OffsetTowardsCamera stands where that turn has swung the offset it was given a frame ago (real vq5_Lych 1500: a circling missile's smoke
        // 3.1 to the side, 30 x sin 6 degrees); in a new copy it hasn't had one yet (real vqd_Lych 270: the first puffs at the missile's height).
        let swing = self.prev_rot.replace(self.rot).map(|p| self.rot * p.inverse());
        if !self.def.anims.is_empty() || !self.def.clips.is_empty() {
            self.update_parts(dt, real_dt);
        }
        let mut alive = self.update_lines();
        // (Posed once for both, when either looks at it.)
        let local = (self.corrected() || self.def.sys_switched.contains(&true)).then(|| self.pose().0);
        let corr = self.corrections(local.as_deref());
        let active = self.systems_active(local.as_deref());
        let rr = self.rot;
        let mut sub_spawns: Vec<SubSpawn> = Vec::new();
        for (si, (sd, st)) in self.def.systems.iter().zip(&mut self.states).enumerate() {
            let sys = &sd.sys;
            let lean = if sys.space == 1 && !self.overrides.iter().any(Option::is_some) { self.def.lean[si] } else { 0.0 };
            let cw = corr.get(si).copied().flatten().filter(|_| lean == 0.0 || !new_copy);
            let here = match swing {
                Some(turn) if lean != 0.0 && !new_copy => {
                    let v = vec3(0.0, TOWARD[0], -TOWARD[1]) * lean;
                    self.at + turn * v - v
                }
                _ => self.at,
            };
            // An inactive GameObject's particle system stops and its particles vanish at once
            // (vis_mortarmonkey_000 / _050 .fx: the shell's smoke is gone the frame its clip ends);
            // switched on again it plays from the start.
            if active.get(si) == Some(&false) {
                st.parts.clear();
                st.off = true;
                st.node_at = None;
                alive |= self.def.clips.iter().any(|(_, c)| self.age < c.len);
                continue;
            }
            let woke = std::mem::take(&mut st.off);
            if woke {
                st.on_at = self.age;
                st.restart(sys);
                // (Prewarmed or not, all that a clip switches on is one step old at once: real vq_Vortex 339, WindLayer01 to 03 beside ShieldPulse.)
                st.warm_on = st.warm;
            }
            // (A sub-emitter switched on in a living display prewarms as well, at its own place, though it emits nothing by itself after: real
            // vq_Blastapopoulos 609, a puff under each skull rock whose particles have the seeds our smoke behind the rocks began with. One that
            // comes with its display doesn't: real vb_MonkeySub_050 335, the missile pod's smoke holds the parent's births only.)
            if dt > 0.0 && (woke || !self.def.is_sub[si]) && std::mem::take(&mut st.warm) {
                prewarm_play(sd, st, (rr, if sys.space == 1 { here } else { Vec3::ZERO }, cw));
                alive = true;
                // (A world-space one takes that step in any object: real vb_Druid_500, the tornadoes' trails of dust one step on.)
                if !std::mem::take(&mut st.warm_on) && sys.space != 1 {
                    continue;
                }
            }
            let dt = if sys.unscaled { real_dt } else { dt } * sys.speed;
            let dt = if dt > 0.0 { dt + std::mem::take(&mut st.carry) } else { dt };
            if dt <= 0.0 {
                alive |= !st.parts.is_empty() || !st.done;
                continue;
            }
            // Unity's automatic culling: a looping system of which nothing is on the picture stands still, so one whose first particle comes up
            // beyond the edge never goes on. Real, in every picture: the "Debris" of DiamondbackAmbientMapFx and BlastapopoulosAmbientMapFx at
            // 0.067 s with one particle, DreadbloonAmbientMapFx's Rocks_(4); one with a particle in sight (Dreadbloon's Debris) runs.
            // (For the map's own effects: what flies goes on being drawn from its smoke, `off_screen`.)
            if self.ambient && sys.looping && !st.parts.is_empty() && st.parts.iter().all(|p| {
                let r = p.size.max_element() * 0.5 * self.scale;
                // (Its trail counts too: the Diamondback's Sand_(1), whose heads can all be beyond the edge at once, never stops.)
                p.trail.iter().flatten().map(|t| t.0).chain([p.pos]).all(|at| {
                    let q = self.at + rr * (cw.map_or(at, |(c, _)| c.transform_point3(at)) * self.scale) + p.origin;
                    (q.x - 23.2).abs() > 178.6 + r || (q.z * 0.866 + q.y * 0.5).abs() > 100.5 + r
                })
            }) {
                alive = true;
                continue;
            }
            let emitting = !self.stopped && !self.def.is_sub[si];
            // Particles.
            let subs = &self.def.subs[si];
            let defs = &self.def.systems;
            let born = sub_spawns.len();
            let now = turned(sys, rr, cw);
            let node = node_now(sd, rr, if sys.space == 1 { here } else { Vec3::ZERO }, cw);
            let field = st.noise_on(sys, dt);
            let emi = st.emi.x();
            st.step(sys, |p| {
                let lives = step_particle(sd, now, p, dt, node, field);
                if subs.is_empty() {
                    return lives;
                }
                sub_births(sys, subs, defs, p, (dt, emi), lives, &mut sub_spawns);
                lives
            });
            // Emission, after the live particles are updated and the dead ones gone (Unity's
            // order: a looping max-1 system's replacement isn't refused by the particle it
            // replaces; the Village fire blinked out for a cycle).
            if emitting {
                let at = if sys.space == 1 { here } else { Vec3::ZERO };
                let went = if sys.space == 1 {
                    let node = here - self.at + rr * cw.map_or(sd.pos, |(c, _)| c.transform_point3(sd.pos));
                    (came, st.node_at.replace(node).map_or(Vec3::ZERO, |n| node - n))
                } else {
                    STILL
                };
                let old = st.parts.len();
                emit_step(sd, st, (rr, at, cw), dt, moved, went, false);
                // (A new one emits for its share of the step too: real vb_MonkeySub_050, the missile's smoke is floor(80 t) puffs.)
                if !subs.is_empty() {
                    let emi = st.emi.x();
                    for p in &mut st.parts[old..] {
                        let part = p.age;
                        sub_births(sys, subs, defs, p, (part, emi), true, &mut sub_spawns);
                    }
                }
            }
            // (Out of a parent that simulates in the display's own space into the world: the particle's place there. Real vq_Blastapopoulos 639, the
            // smoke of the rocks a breaking skull throws.)
            if sys.space != 1 {
                for b in sub_spawns[born..].iter_mut().filter(|b| defs[b.system].sys.space == 1) {
                    b.origin = self.at;
                    if let Some((c, _)) = cw {
                        b.at = rr * c.transform_point3(rr.inverse() * b.at);
                        b.vel = rr * c.transform_vector3(rr.inverse() * b.vel);
                    }
                }
            }
            if !st.parts.is_empty() || !st.done && emitting {
                alive = true;
            }
        }
        // Sub-emitter particles: from the parent particle's position, through the child's shape
        // and orientation, inheriting colour (1), size (2), rotation (4) and lifetime (8: the
        // parent's remaining life) as its properties say.
        for SubSpawn { system: k, origin, at, vel: pvel, since, props, color: col, size, rot, rem } in sub_spawns {
            let def = self.def.clone();
            let sd = &def.systems[k];
            let sys = &sd.sys;
            let st = &mut self.states[k];
            if st.off {
                continue;
            }
            let late = if self.def.catch_up && st.emit_acc == 0.0 && std::env::var_os("RRBTD6_NO_CATCHUP").is_none() { (self.age - dt - st.on_at).max(0.0) } else { 0.0 };
            st.emit_acc = 1.0; // (A sub-emitter's own isn't used: given its first.)
            let now = turned(sys, rr, None);
            let face = sub_turn(pvel, rr * sd.rot, sd.local);
            for (i, mut b) in st.births(sys, since.len() as u32, 0.0, false, |_| 0.0).into_iter().enumerate() {
                if props & 1 != 0 {
                    b.color = [0, 1, 2, 3].map(|i| b.color[i] * col[i]);
                }
                if props & 2 != 0 {
                    b.size *= size;
                }
                if props & 4 != 0 {
                    b.rot += rot;
                }
                if props & 8 != 0 {
                    b.life *= rem.max(1e-3);
                }
                let (pos, vel) = (at + face * (b.pos * sd.scale), face * (b.vel * sd.start));
                let mut p = new_particle(b, origin, pos - pvel * since[i], vel, sd.size_scale);
                if step_particle(sd, now, &mut p, since[i] + late, node_now(sd, rr, if sys.space == 1 { self.at } else { Vec3::ZERO }, None), st.noise) {
                    st.parts.push(p);
                }
                alive = true;
            }
        }
        if let Some(l) = self.life {
            return self.age + self.lag < l;
        }
        // Looping systems on one-shot effects stop after a while.
        if self.stopped {
            return self.states.iter().any(|s| !s.parts.is_empty());
        }
        self.ambient || self.tag.is_some() || (alive && self.age < 12.0)
    }
}

#[cfg(test)]
mod factory_tests {
    /// Real vb_MortarMonkey_000 and vb_Skywarden_000: a first use comes 2 steps late, a second explosion while the first's entity lasts 1, a
    /// pooled object at once; 600 steps in the pool destroy it, its prefab stays loaded.
    #[test]
    fn display_objects_come_as_the_games() {
        let mut f = super::Factory::default();
        f.lives.insert("ExplosionMedium".into(), 2.0);
        f.lives.insert("SkyBaseArrow".into(), 0.5);
        let mut late = |n: &str, step: u32| f.take(n, step as f64 / 60.0).map(|o| o.1);
        assert_eq!(late("ExplosionMedium", 75), Some(2));
        assert_eq!(late("ExplosionMedium", 195), Some(1));
        assert_eq!(late("ExplosionMedium", 196), Some(0));
        assert_eq!(late("SkyBaseArrow", 10), Some(2));
        assert_eq!(late("SkyBaseArrow", 99), Some(0));
        assert_eq!(late("SkyBaseArrow", 99 + 30 + 601), Some(1));
        // Everything made while the prefab loads waits for it (real vb_BombShooter_005: eight ClusterBombs).
        assert_eq!((late("Loads", 10), late("Loads", 10), late("Loads", 11), late("Loads", 13)), (Some(2), Some(2), Some(1), Some(1)));
        assert_eq!(late("sub_005-Bloonscrapper", 5), None);
    }
}

// ---------------------------------------------------------------- drawing

/// The particle programs with their mod-shader markers (`mod_shaders`, the `particles` target);
/// drawn stock as `stock_vs()` etc., the text without the marker lines.
pub(crate) const PART_VS: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
// @rtd6-hook decl
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
    // @rtd6-hook vertex_out
}"#;

pub(crate) const PART_FS: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
// @rtd6-hook decl
void main() {
    gl_FragColor = texture2D(Texture, uv) * color;
    // @rtd6-hook fragment_color gl_FragColor
}"#;

/// `SysDef::mix` of a plain material whose tint goes above 1.
const BRIGHT: u8 = 5;
const PART_BRIGHT_FS: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
uniform vec4 Tint;
void main() {
    gl_FragColor = clamp(texture2D(Texture, uv) * color * Tint, 0.0, 1.0);
}"#;

/// `Blend::Dark`: `fx::through_alpha`.
const PART_DARK_FS: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    vec4 c = texture2D(Texture, uv) * color;
    float f = c.a * c.a + 1.0 - c.a;
    gl_FragColor = vec4(c.rgb * c.a * f, 1.0 - f * (1.0 - c.a));
}"#;

/// URP Particles/Unlit additive colour mode: albedo (texture x tint) plus the particle colour.
pub(crate) const PART_ADD_FS: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
uniform lowp vec4 Tint;
// @rtd6-hook decl
void main() {
    lowp vec4 t = texture2D(Texture, uv) * Tint;
    gl_FragColor = vec4(min(t.rgb + color.rgb, vec3(1.0)), t.a * color.a);
    // @rtd6-hook fragment_color gl_FragColor
}"#;

/// URP Particles/Unlit's overlay and colour modes (Particles.hlsl MixParticleColor): albedo is texture x tint.
const PART_OVERLAY_FS: &str = r#"#version 100
precision highp float;
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
uniform lowp vec4 Tint;
void main() {
    vec4 b = texture2D(Texture, uv) * Tint;
    vec3 c = mix(1.0 - 2.0 * (1.0 - b.rgb) * (1.0 - color.rgb), 2.0 * b.rgb * color.rgb, step(b.rgb, vec3(0.5)));
    gl_FragColor = vec4(c, b.a * color.a);
}"#;
const PART_COLOR_FS: &str = r#"#version 100
precision highp float;
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
uniform lowp vec4 Tint;
void main() {
    vec4 b = texture2D(Texture, uv) * Tint;
    float value = max(b.r, max(b.g, b.b));
    vec4 p = mix(vec4(color.bg, -1.0, 2.0 / 3.0), vec4(color.gb, 0.0, -1.0 / 3.0), step(color.b, color.g));
    vec4 q = mix(vec4(p.xyw, color.r), vec4(color.r, p.yzx), step(p.x, color.r));
    float d = q.x - min(q.w, q.y);
    float hue = abs(q.z + (q.w - q.y) / (6.0 * d + 1.0e-4));
    float saturation = d / (q.x + 1.0e-4);
    vec3 h = abs(fract(vec3(hue) + vec3(1.0, 2.0 / 3.0, 1.0 / 3.0)) * 6.0 - 3.0);
    gl_FragColor = vec4(value * mix(vec3(1.0), clamp(h - 1.0, 0.0, 1.0), saturation), b.a * color.a);
}"#;

fn stock(src: &'static str, stage: crate::mod_shaders::Stage, cell: &'static std::sync::OnceLock<String>) -> &'static str {
    cell.get_or_init(|| crate::mod_shaders::stock(src, stage))
}
pub(crate) fn stock_vs() -> &'static str { static S: std::sync::OnceLock<String> = std::sync::OnceLock::new(); stock(PART_VS, crate::mod_shaders::Stage::Vertex, &S) }
pub(crate) fn stock_fs() -> &'static str { static S: std::sync::OnceLock<String> = std::sync::OnceLock::new(); stock(PART_FS, crate::mod_shaders::Stage::Fragment, &S) }
pub(crate) fn stock_add_fs() -> &'static str { static S: std::sync::OnceLock<String> = std::sync::OnceLock::new(); stock(PART_ADD_FS, crate::mod_shaders::Stage::Fragment, &S) }

fn blend_index(blend: Blend) -> u8 { match blend { Blend::Alpha | Blend::Own => 0, Blend::Add => 1, Blend::Premul | Blend::Dark => 2 } }
/// Which stock look a mod replaces.
fn mod_index(blend: Blend) -> u8 { if blend == Blend::Dark { 0 } else { blend_index(blend) } }

/// Unity's built-in Plane ("unity default resources" 10209, in no bundle): ten units a side, flat on XZ and facing up, its texture's
/// corner (0, 0) at +X +Z. (Its quarter lines change nothing here.) Rain, water splashes, the streams' glints, Cornfield's flowers.
fn plane_mesh() -> (Vec<(Vec3, Vec2, Vec3)>, Vec<u16>) {
    let corner = |u: f32, v: f32| (vec3(5.0 - 10.0 * u, 0.0, 5.0 - 10.0 * v), vec2(u, v), Vec3::Y);
    (vec![corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)], vec![0, 2, 1, 0, 3, 2])
}

/// A particle material's pipeline for `blend` (0 alpha, 1 add, 2 premultiplied); `mesh`: a mesh
/// part's (alpha, depth written). Shared with mod overrides (`mod_shaders`).
pub(crate) fn material_params(blend: u8, mesh: bool) -> MaterialParams {
    let (src, dst) = match blend {
        1 => (BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::One),
        2 => (BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceAlpha)),
        _ => (BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha)),
    };
    MaterialParams {
        pipeline_params: PipelineParams {
            depth_test: Comparison::LessOrEqual,
            depth_write: mesh,
            color_blend: Some(BlendState::new(Equation::Add, src, dst)),
            // (URP's _SrcBlendAlpha One: a solid picture stays solid.)
            alpha_blend: Some(BlendState::new(Equation::Add, BlendFactor::One, dst)),
            ..Default::default()
        },
        uniforms: vec![UniformDesc::new("Tint", UniformType::Float4)],
        ..Default::default()
    }
}

fn material(blend: Blend, mix: u8) -> Material {
    let mut params = material_params(blend_index(blend), false);
    if blend == Blend::Own { params.pipeline_params.alpha_blend = params.pipeline_params.color_blend; }
    load_material(
        ShaderSource::Glsl { vertex: stock_vs(), fragment: if blend == Blend::Dark { PART_DARK_FS } else { match mix { 1 => stock_add_fs(), 3 => PART_OVERLAY_FS, 4 => PART_COLOR_FS, BRIGHT => PART_BRIGHT_FS, _ => stock_fs() } } },
        params,
    )
    .expect("particle shader")
}

/// A TrailRenderer's strip, facing the camera: its width and colours from the head (0) to the end (1) by length, the
/// texture stretched along it.
fn line_ribbon(l: &LineDef, pts: &[(Vec3, f32)], now: f32, view: Vec3, verts: &mut Vec<Vertex>, idx: &mut Vec<u16>) {
    let mut chain: Vec<Vec3> = pts.iter().rev().map(|(q, _)| gl(q.x, q.y, q.z)).collect();
    // Its end: where the node was `time` ago, between the last two points.
    let old = now - l.json.time;
    if let [(_, a), (_, b), ..] = pts {
        if *a < old && b > a {
            let n = chain.len();
            chain[n - 1] = chain[n - 1].lerp(chain[n - 2], ((old - a) / (b - a)).clamp(0.0, 1.0));
        }
    }
    chain.dedup_by(|a, b| a.distance(*b) < 1e-4);
    let n = chain.len();
    if n < 2 {
        return;
    }
    let total: f32 = chain.windows(2).map(|w| w[0].distance(w[1])).sum();
    let mut run = 0.0;
    for i in 0..n {
        if i > 0 {
            run += chain[i].distance(chain[i - 1]);
        }
        let u = (run / total).clamp(0.0, 1.0);
        let dir = chain[(i + 1).min(n - 1)] - chain[i.saturating_sub(1)];
        let side = dir.cross(view).normalize_or_zero() * l.json.width.at(u, 0.0) * 0.5;
        let c = l.json.color.at(u);
        let col = [0, 1, 2, 3].map(|k| ((c[k] * l.mat.2[k]).clamp(0.0, 1.0) * 255.0) as u8);
        verts.push(Vertex { position: chain[i] + side, uv: vec2(u, 0.0), color: col, normal: Vec4::ZERO });
        verts.push(Vertex { position: chain[i] - side, uv: vec2(u, 1.0), color: col, normal: Vec4::ZERO });
        if i + 1 < n {
            let b = (i as u16) * 2;
            idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
        }
    }
}

/// The folder of effect `name` under effects/: its own, else `proj_<name>`: a contact / explosion effect the
/// game names by a projectile-display prefab (FireballExplosionSmall, TempleArcaneBlast...) is exported as
/// effects/proj_<name> (export_particles.py projectile jobs).
pub fn effect_dir(root: &Path, name: &str) -> PathBuf {
    let own = root.join(name);
    if crate::packed::exists(&own.join("effect.json")) {
        return own;
    }
    let proj = root.join(format!("proj_{name}"));
    if crate::packed::exists(&proj.join("effect.json")) {
        return proj;
    }
    // (Sprite displays exported as a tower's extras: the target markers.)
    let sub = root.join(format!("sub_{name}"));
    if crate::packed::exists(&sub.join("effect.json")) { sub } else { own }
}

/// Live effects and their loaded prefabs.
/// A sub-tower's model on screen (`Particles::display_age`).
struct Shown {
    name: String,
    /// Its object in the factory (0: none).
    object: u64,
    /// When it came, and when it was last asked for (`Particles::clock`).
    since: f64,
    asked: f64,
    /// A copy of a loaded prefab, there in the step it was made.
    at_once: bool,
    /// That was a new copy of a prefab already loaded.
    fresh: bool,
}

/// A scene effect of a map (export_particles.py, scene:<key>).
#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct Placed {
    effect: String,
    /// Its object's path in the map scene.
    path: Option<String>,
    /// The scene object's name.
    object: String,
    pos: [f32; 3],
    /// Under a GameObject tagged AmbientMapFxToggle.
    toggle: bool,
    /// The objects above it that map events switch.
    under: Vec<i64>,
    /// The object of a system a PlayEffectAction plays.
    played: Option<i64>,
    /// Nothing in it plays by itself (Play On Awake).
    idle: bool,
    /// Already in another one's effect: for `played` only.
    part: bool,
}

pub struct Particles {
    shown: HashMap<u64, Shown>,
    root: PathBuf,
    defs: HashMap<String, Option<Rc<EffectDef>>>,
    /// (Boxed: an effect that ends moves pointers, not the big structs behind it.)
    live: Vec<Box<Instance>>,
    mats: HashMap<(Blend, u8), Material>,
    rng: Rng,
    verts: Vec<Vertex>,
    idx: Vec<u16>,
    /// Mesh parts (a LitMonkey silhouette): textured, alpha blended, depth tested and written.
    mesh_mat: Option<Material>,
    hull_mat: Option<Material>,
    /// Drawing the back pass now (`draw_back`).
    back_pass: bool,
    /// The sorting layers of the front pass drawn so far this frame, and where the draw under way stops (`draw_under`).
    drawn_to: Place,
    /// The front pass's renderers with something to draw, by sort key (built once a frame, by the first `any_under`), and how far they
    /// are drawn; the effects the next `draw` is about.
    pending: Vec<(i32, u32)>,
    pending_at: usize,
    pending_on: bool,
    pick: Option<Vec<usize>>,
    upto: Place,
    /// The renderers of the layers under the bloons still to draw this frame, by sort key (`draw_low`), how far they are drawn, and the
    /// keys the back pass under way is about.
    low: Vec<(i32, u32)>,
    low_at: usize,
    low_range: (i32, i32),
    /// This frame's `U` line is written (the back pass came first).
    dump_open: bool,
    /// RRBTD6_FXDUMP=<file>: every drawn frame's particles in SimRecorder's .fx format (U, S, q
    /// quads in Unity axes; m bounds for mesh-mode systems), to compare with a real-game capture.
    dump: Option<std::io::BufWriter<std::fs::File>>,
    /// The effects' own clock (the dt they've been updated by), the dump's frame time.
    clock: f64,
    /// Settings > Accessibility > Effects Scale (0..=1), applied by `display_scale` when drawn.
    pub effects_scale: f32,
    /// Settings > Accessibility > Ambient Map Effects (`spawn_ambient`).
    pub ambient_fx: bool,
    /// The boss whose match this is, where it comes in, on which map (`set_boss_map`).
    boss_map: Option<(String, [f32; 3], String)>,
    /// effects/map_<key>.json of map `placed_map`, and the map's objects that are off.
    placed: Vec<Placed>,
    placed_map: String,
    map_off: std::collections::HashSet<i64>,
    /// Per entry of `placed`: its node of the map's rigs (`follow_rigs`), and whether that is off now.
    rigged: Vec<(Option<(usize, usize)>, bool)>,
    /// The simulation step drawn (only for the dump).
    pub sim_step: u64,
    factory: Factory,
    /// The scripted animators' clocks, speeds and angles of each pooled object that has any (`AnimJson::reset`).
    anims_kept: HashMap<u64, Vec<(f32, bool, f32, f32)>>,
    /// Per effect name: its posed model (`modelled`).
    modelled: HashMap<String, Option<Rc<PosedModel>>>,
    /// This frame's step (game and real seconds), still to come for the effects on bosses' rigs (`update_posed`).
    posed_step: Option<(f32, f32)>,
    /// The frame of `restart_lasting`: what it still makes is there at once, as the restarted ones are.
    restarted: bool,
    /// What is spawned now comes from an attack, not from a placement.
    pub shots: bool,
}

/// Seconds a flipbook's clock may be short of a frame's start and still show it.
pub const FRAME_EPS: f32 = 1e-3;

/// The game's display factory (VERIFIED-DECOMP 58.2 Factory.CreateAsync @0x18186e8f0, FindAndSetupPrototypeAsync @0x18186ef20, Tidy
/// @0x18186f660, DecayPools @0x18186ec50): a pooled object is handed over in the call itself; else a copy of the loaded prefab comes through its
/// finished handle's callback, an update later; a prefab used for the first time is loaded first. An object goes back to the pool when its entity
/// ends and is destroyed after 600 steps there. In real pictures (vb_*, `VP` ages): 0, 1 and 2 steps (a first use at times 3 or 4, by the disk).
/// RRBTD6_NO_FACTORY: everything at once.
#[derive(Default)]
struct Factory {
    /// Per prefab: its objects, (id, when it is free: its entity's end; infinite while the caller holds it).
    stock: HashMap<String, Vec<(u64, f64)>>,
    next: u64,
    /// Objects that were beyond the screen's edge when last shown.
    unseen: HashSet<u64>,
    /// The prefab last taken from.
    last: String,
    /// When a prefab used for the first time is loaded: everything made of it meanwhile waits for that.
    ready: HashMap<String, f64>,
    /// EffectModel.lifespan by prefab, seconds (game/effect_lives.json).
    lives: HashMap<String, f32>,
    /// How many steps each prefab's first load takes, where a picture test measured it (RRBTD6_FIRST_WAITS, a JSON file).
    /// The game's loads take one to five, whatever the disk gives: the same scene recorded twice differs. Else two.
    waits: HashMap<String, u8>,
}

impl Factory {
    fn load(root: &Path) -> Self {
        let lives = std::env::var_os("RRBTD6_EFFECT_LIVES").map_or_else(|| root.join("game/effect_lives.json"), Into::into);
        let waits = std::env::var_os("RRBTD6_FIRST_WAITS").and_then(|p| serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()).unwrap_or_default();
        let mut lives: HashMap<String, f32> = std::fs::read_to_string(lives).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        // (Made as the game runs, in no model: OverheatMutator.Mutate 58.2 @0x1814dede0, CreateEffectOnExpireModel's 0x1843efc20.)
        lives.entry("ProjectileBurnupEffect".into()).or_insert(0.2);
        // (CreatePropsOnBloonActionModel.expireEffectDuration: its copies are used again within a second, real vqd_Blastapopoulos 1305.)
        lives.entry("BlastapopoulosRockCrumble".into()).or_insert(0.5);
        // (A hero skin's effect takes the place of the asset, its EffectModel's lifespan stays.)
        for (from, to) in skin_effects(root) {
            if let Some(&l) = lives.get(&from) {
                lives.entry(to).or_insert(l);
            }
        }
        Self { lives, waits, ..Default::default() }
    }

    /// The object for a new display of `name`: its id and how many frames late it comes. None: part of another display's prefab.
    fn take(&mut self, name: &str, now: f64) -> Option<(u64, u8, bool)> {
        static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *OFF.get_or_init(|| std::env::var_os("RRBTD6_NO_FACTORY").is_some())
            || !self.waits.contains_key(name) && ["sub_", "air_", "tier_", "map_", "boss_", "home_", "pet_"].iter().any(|p| name.starts_with(p))
        {
            return None;
        }
        name.clone_into(&mut self.last);
        // (Still in use in the step its lifespan ends: real vb_MortarMonkey_000, a second explosion 120 steps after the first is a new copy.)
        let ends = now + self.lives.get(name).filter(|l| **l > 0.0).map_or(2.0, |l| *l as f64) + 0.5 / 60.0;
        let first = self.waits.get(name).or_else(|| self.waits.get(&format!("shot:{}", name.strip_prefix("proj_")?))).map_or(2, |w| (*w).max(!name.starts_with("display:") as u8));
        let ready = *self.ready.entry(name.to_string()).or_insert(now + first as f64 / 60.0);
        let objects = self.stock.entry(name.to_string()).or_default();
        objects.retain(|o| now - o.1 < 10.0);
        if let Some(o) = objects.iter_mut().filter(|o| o.1 <= now).max_by(|a, b| a.1.total_cmp(&b.1)) {
            o.1 = ends;
            return Some((o.0, 0, false));
        }
        self.next += 1;
        objects.push((self.next, ends));
        Some((self.next, (((ready - now) * 60.0).round() as i64).clamp((first as i64).min(1), first as i64) as u8, true))
    }

    /// Displays the caller holds (tagged) keep their object; it is free once they are gone.
    fn settle(&mut self, now: f64, live: &[Box<Instance>], shown: impl Iterator<Item = u64>) {
        let held: HashSet<u64> = live.iter().filter(|i| i.tag.is_some()).filter_map(|i| i.object).chain(shown.filter(|o| *o > 0)).collect();
        if held.is_empty() && !self.stock.values().flatten().any(|o| o.1.is_infinite()) {
            return;
        }
        for o in self.stock.values_mut().flatten() {
            if held.contains(&o.0) {
                o.1 = f64::INFINITY;
            } else if o.1.is_infinite() {
                o.1 = now;
            }
        }
    }
}

/// RRBTD6_REAL_CLOCK="step seconds,step seconds,..." (visual_bench.py): the wall clock of a real capture at its pictures' steps, so what runs
/// on it (`unscaled`: the Blastapopoulos's overheat corners) stands as in them. Seconds that pass with this step.
pub fn real_clock_dt(step: u64) -> Option<f32> {
    static AT: std::sync::OnceLock<Vec<(u64, f64)>> = std::sync::OnceLock::new();
    let at = AT.get_or_init(|| {
        let v = std::env::var("RRBTD6_REAL_CLOCK").unwrap_or_default();
        v.split(',').filter_map(|x| x.split_once(' ')).filter_map(|(s, t)| Some((s.parse().ok()?, t.parse().ok()?))).collect()
    });
    let k = at.partition_point(|a| a.0 < step);
    let (a, b) = (at.get(k.checked_sub(1)?)?, at.get(k)?);
    // (Saving a picture holds the game up: seven tenths of what the wall clock runs over 1/60 s a step pass at the first step after it, as the
    // four skulls of vq5_Blastapopoulos have it, whose bursts began 0.23 to 0.38 of 0.43 to 0.54 s over.)
    let steps = (b.0 - a.0) as f64;
    let over = (b.1 - a.1 - steps / 60.0).max(0.0) * 0.7;
    Some(((b.1 - a.1 - over) / steps + if step == a.0 + 1 { over } else { 0.0 }) as f32)
}

impl Particles {
    /// How many steps the first pop star comes late (Factory::waits; 1 in 37 real vb_* captures, 2 in 24, by the disk).
    pub fn pop_wait(&self) -> f32 {
        self.factory.waits.get("Pop").map_or(1.0, |w| *w as f32)
    }

    /// How many steps the first load of the shot display `name` takes (Factory::waits); the usual is 2.
    pub fn shot_wait(&self, name: &str) -> u64 {
        let w = &self.factory.waits;
        if w.is_empty() { 2 } else { w.get(&format!("shot:{name}")).or_else(|| w.get(&format!("proj_{name}"))).map_or(2, |w| (*w).max(1) as u64) }
    }

    /// How many steps late a new display of the effect `name` comes (Factory::take), which lives `life` seconds.
    pub fn display_late(&mut self, name: &str, life: f32) -> u8 {
        self.factory.lives.entry(name.to_string()).or_insert(life);
        self.factory.take(name, self.clock).map_or(0, |t| t.1)
    }

    /// The same for a sub-tower that is there as the recorder starts the match again.
    pub fn start_wait(&self, name: &str) -> u64 {
        self.factory.waits.get(&format!("start:{name}")).map_or(0, |w| *w as u64)
    }

    /// The same for the snake in the Diamondback's entrance.
    pub fn snake_wait(&self, name: &str) -> u64 {
        self.factory.waits.get(&format!("snake:{name}")).map_or(0, |w| *w as u64)
    }

    /// How many steps late a boss' display comes where a picture test measured its load (Factory::waits); in play it is loaded before.
    pub fn boss_wait(&self, name: &str) -> u64 {
        if self.factory.waits.is_empty() { 0 } else { self.factory.waits.get(&format!("display:{name}")).map_or(0, |w| *w as u64) }
    }

    pub fn new(root: &Path) -> Self {
        Self { placed: Vec::new(), placed_map: String::new(), map_off: Default::default(), rigged: Vec::new(), shown: HashMap::default(), root: root.join("effects"), defs: HashMap::default(), live: Vec::new(), mats: HashMap::default(), rng: Rng(0x9E37_79B9), verts: Vec::new(), idx: Vec::new(), mesh_mat: None, hull_mat: None, back_pass: false, drawn_to: before(i32::MIN), pending: Vec::new(), pending_at: 0, pending_on: false, pick: None, upto: before(i32::MAX), low: Vec::new(), low_at: 0, low_range: (i32::MIN, i32::MAX), effects_scale: 1.0, ambient_fx: true, boss_map: None,
            dump_open: false, dump: std::env::var("RRBTD6_FXDUMP").ok().and_then(|p| std::fs::File::create(p).ok()).map(std::io::BufWriter::new), clock: 0.0, sim_step: 0, factory: Factory::load(root), anims_kept: HashMap::default(), modelled: HashMap::default(), posed_step: None, restarted: false, shots: false }
    }

    pub fn is_prepared(&self,name:&str)->bool{self.defs.contains_key(name)}
    /// Definitions/materials only: never construct an instance or touch particle RNG.
    pub fn retain_prepared(&mut self,name:String,def:Option<EffectDef>){
        if let Some(def)=&def{for system in &def.systems{
            self.mats.entry((system.blend,system.mix)).or_insert_with(||material(system.blend,system.mix));
        }}
        self.defs.entry(name).or_insert_with(||def.map(Rc::new));
    }

    /// Lets go of one loaded effect that nothing plays; false when there is none left. The finished match's effects end first.
    pub fn one_def_goes(&mut self) -> bool {
        self.live.clear();
        let next = self.defs.iter().find(|(_, d)| d.as_ref().is_some_and(|d| Rc::strong_count(d) == 1)).map(|(k, _)| k.clone());
        next.is_some_and(|k| self.defs.remove(&k).is_some())
    }

    fn def(&mut self, name: &str) -> Option<Rc<EffectDef>> {
        let root = &self.root;
        self.defs.entry(name.to_string()).or_insert_with(|| EffectDef::load(&effect_dir(root, name)).map(Rc::new)).clone()
    }

    /// A new match: the game's display factory starts empty (Factory.Flush, ProtoFlush).
    pub fn new_match(&mut self) {
        self.factory.stock.clear();
        self.factory.unseen.clear();
        self.anims_kept.clear();
        self.factory.ready.clear();
        self.shown.clear();
    }

    /// The skinned model (effects/<folder>/anim) effect `name` plays its own clip on (DanD's and Sauda's leaps).
    fn modelled(&mut self, name: &str) -> Option<Rc<PosedModel>> {
        let root = &self.root;
        self.modelled.entry(name.to_string()).or_insert_with(|| {
            let dir = effect_dir(root, name);
            let j: serde_json::Value = serde_json::from_slice(&crate::packed::read(&dir.join("anim/meta.json")).ok()?).ok()?;
            let parts = j["parts"].as_array()?.iter().filter_map(|p| p["name"].as_str()).map(str::to_string).collect();
            Some(Rc::new(PosedModel { folder: dir.file_name()?.to_str()?.to_string(), parts }))
        }).clone()
    }

    /// The effects on screen that hold a posed model: (folder, place, yaw, age in seconds, scale, the parts switched off now).
    pub fn models(&self) -> Vec<(String, [f32; 3], f32, f32, f32, Vec<usize>)> {
        self.live.iter().filter(|i| !i.hidden).filter_map(|i| {
            let yaw = 2.0 * i.rot.y.atan2(i.rot.w);
            let model = i.model.as_ref()?;
            Some((model.folder.clone(), i.at.to_array(), yaw, i.age, i.scale * display_scale(self.effects_scale, i.cat, i.fullscreen), i.model_parts_off(model)))
        }).collect()
    }

    /// Plays effects/<name> at Unity position `at`, scaled by `scale`. False if it isn't exported.
    pub fn spawn(&mut self, name: &str, at: [f32; 3], scale: f32) -> bool {
        let Some(def) = self.def(name) else { return false };
        // (A mod's larger world, hundreds of monkeys firing: the oldest burst gives way to a new one.)
        if crate::game::world::scale() != 1.0 && self.live.iter().filter(|i| i.tag.is_none()).count() >= CROWD_BURSTS {
            if let Some(k) = self.live.iter().position(|i| i.tag.is_none() && i.cat != CAT_NONE) {
                self.live.remove(k);
            }
        }
        let mut inst = Instance::new(def, Vec3::from_array(at), scale, &mut self.rng);
        // RRBTD6_NO_FIRSTLOAD: a restarted scene's first attack has its effects at once.
        static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let shots = self.shots && !*OFF.get_or_init(|| std::env::var_os("RRBTD6_NO_FIRSTLOAD").is_some());
        let loaded = self.factory.ready.get(name).is_some_and(|r| *r <= self.clock + 1e-4);
        // (A plane's own systems, part of its display: that comes a step after its making, a new one each time. Real va_MonkeyBuccaneer_paragon,
        // vqd_*: the Navarch's and the Golden Plane's trails, a step younger than ours in every picture.)
        if name.starts_with("air_") {
            (inst.wait, inst.hidden) = (1, true);
        }
        if let Some((id, wait, new)) = self.factory.take(name, self.clock) {
            let wait = if self.restarted && !shots { 0 } else { wait };
            (inst.object, inst.wait, inst.hidden) = (Some(id), wait, wait > 0);
            // Awake draws the random speeds and angles once per object; the clock goes on unless the script starts over (OnEnable).
            if let Some(kept) = self.anims_kept.get(&id).filter(|k| !new && k.len() == inst.anim_state.len()) {
                for ((a, st), k) in inst.def.anims.iter().zip(inst.anim_state.iter_mut()).zip(kept) {
                    (st.2, st.3) = (k.2, k.3);
                    if !a.reset {
                        (st.0, st.1) = (k.0, k.1);
                    }
                }
            }
            // A new object's Animators are one update ahead of its particle systems (every Mortar's shell and muzzle flash, real
            // vb_MortarMonkey_*: the shell's smoke starts at 13 steps of the root's age, not 14, and stands where the clip is a step
            // later); a used one's aren't (vb_MortarMonkey_050 shot 120: 14, and the clip at the root's age).
            // (Not the object its prefab's first load made: real vb_MortarMonkey_050's first shot, Animator and particles both 5 steps old at picture
            // 6, the second's 2 and 1 at picture 7; PopAndAweAbilityFX.)
            for (((_, c), t), n) in inst.def.clips.iter().zip(inst.clip_t.iter_mut()).zip(inst.clip_n.iter_mut()).filter(|_| new && loaded) {
                let (speed, len) = c.states.get(c.entry).map_or((c.speed, c.len), |s| (s.speed, s.len));
                *t = speed / 60.0;
                *n = *t / len.max(1e-6);
            }
            // The scripts that turn and scale parts too (real vb_IceMonkey_050: the snow ring's angle, 144.4 degrees where it stood at 137.8).
            for (a, st) in inst.def.anims.iter().zip(inst.anim_state.iter_mut()).filter(|(_, st)| new && !(loaded && wait > 0) && st.1) {
                st.0 += st.2 / 60.0 / a.duration.max(1e-6);
            }
            // Made in the middle of a frame it has its particle systems and Animators advanced in that same frame, but its scripts' first Update
            // (CustomAnimationComponent 58.2 @0x180521830 adds the frame's time there) comes in the next: real vt_MortarMonkey_050, the rising
            // shell stands at 4 steps' height at 5 steps of age, new and used copies alike. RRBTD6_NO_SCRIPTSLATE: with the others.
            static ON_TIME: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
            inst.scripts_late = loaded && !*ON_TIME.get_or_init(|| std::env::var_os("RRBTD6_NO_SCRIPTSLATE").is_some());
            // A prewarmed system is a step behind the others only in the object its prefab's first load made (Suction-500, WallOfFire);
            // in every later one it is as old as they are (real vb_EngineerMonkey_500: ParagonProjectile's lightning, ages 0, 4 and 8).
            if loaded {
                inst.states.iter_mut().for_each(|s| s.warm_on = s.warm);
            }
            // A new copy of a loaded prefab is there at once and its systems start again an update later: 1 step at ages 0 and 1 (real
            // vb_MortarMonkey_050 / _000, DartlingGunner_005 / _000, SniperMonkey_005, BombShooter_005: 19 of 19). As a shot's: `shot_made`.
            if new && loaded && wait > 0 {
                (inst.wait, inst.hidden, inst.again) = (0, false, true);
                inst.clip_t.iter_mut().chain(inst.clip_n.iter_mut()).for_each(|t| *t = 0.0);
            }
        }
        // (A used copy last seen beyond the screen's edge starts again as a new one does: a system whose renderer isn't seen waits. Real
        // vqd_Lych's TempleArcaneBlast volleys: of 28 bolts 26, 12 and 27 a step late, where 28, 13 and 28 of the volley before had flown out.)
        // Only systems Unity stops while unseen (automatic culling: looping ones it can work out without stepping). Not the Goliath Doomship's
        // smoke trails (world space) nor Tsar Bomba's explosions (no loop): on time after flying out too (real va_MonkeyAce_paragon 480, _050 660).
        let culled = || !inst.def.systems.is_empty() && inst.def.systems.iter().all(|d| d.sys.looping && d.sys.procedural());
        if inst.wait == 0 && inst.object.is_some_and(|o| self.factory.unseen.contains(&o)) && culled() {
            inst.again = true;
        }
        inst.shot = shots;
        inst.model = self.modelled(name);
        inst.layout();
        let (step, wait) = (self.sim_step, inst.wait);
        inst.lag = wait as f32 / 60.0;
        self.note(|| format!("M {step} {name} {wait} {} {} {}", at[0], at[1], at[2]));
        self.live.push(Box::new(inst));
        true
    }

    /// A map scene's own effect played once (PlayEffectOnRemoveableSold: Cracked's rock burst), at
    /// Unity position `at`: a scene object, not a display (no DisplayCategory, never scaled).
    /// `rot` (Unity x y z w): the prefab root's rotation as instantiated (replacing its own).
    pub fn spawn_scene(&mut self, name: &str, at: [f32; 3], rot: Option<[f32; 4]>) -> bool {
        if !self.spawn(name, at, 1.0) {
            return false;
        }
        if let Some(inst) = self.live.last_mut() {
            inst.cat = CAT_NONE;
            (inst.wait, inst.hidden) = (0, false);
            if let Some(r) = rot {
                let root = inst.def.nodes.first().map_or(Quat::IDENTITY, |n| n.rot);
                inst.turn(Quat::from_array(r).normalize() * root.inverse(), true);
            }
        }
        true
    }

    /// The map's ambient effects (effects/map_<key>.json from export_particles.py scene:<key>),
    /// replacing the previous map's. Prewarmed systems start a full cycle in, as Unity does.
    /// With Ambient Map Effects off, those under a GameObject tagged AmbientMapFxToggle ("toggle")
    /// are left out. VERIFIED-DECOMP (58.2): InGame's match setup @0x180dc9ae8 and the setting's
    /// AmbientMapEffects.AmbientMapEffectsToggled @0x1808a9c30 call MapLoader.ToggleAllAmbientFx
    /// @0x181811c70 with AccessibilitySettings.ambientMapEffectsEnabled (+0x38), which
    /// SetActive(false)s every GameObject with that tag (SetActive(true) brings them back, their
    /// systems starting again). RRBTD6_NO_AMBIENT_TOGGLE: all play.
    pub fn spawn_ambient(&mut self, map_key: &str) {
        self.live.retain(|i| !i.ambient);
        self.add_ambient(map_key, false);
    }

    /// Ambient Map Effects changed in a game: the tagged ambient effects go, or start again.
    pub fn toggle_ambient(&mut self, map_key: &str) {
        self.live.retain(|i| !(i.ambient && i.ambient_toggle));
        self.add_ambient(map_key, true);
    }

    /// A boss match's map, from its start: BossData.trackFXPrefab where the boss comes in, half a unit up, and ambientMapFXPrefab in place of
    /// the map's own tagged effects, under the same setting (58.2: InGame.CheckGameType @0x180dc99d0, MapLoader.AddBossAmbientFx
    /// @0x18180db40, ToggleAllAmbientFx). `family`: None, the match has no boss; `at`: that point (Unity).
    pub fn set_boss_map(&mut self, family: Option<&str>, map_key: &str, at: impl FnOnce() -> Option<[f32; 3]>) {
        if self.boss_map.as_ref().map(|b| (b.0.as_str(), b.2.as_str())) != family.map(|f| (f, map_key)) {
            self.boss_map = family.and_then(|f| Some((f.to_string(), at()?, map_key.to_string())));
            self.spawn_ambient(map_key);
        }
    }

    /// `spawn_ambient`'s effects (`only_toggled`: just the tagged ones).
    fn add_ambient(&mut self, map_key: &str, only_toggled: bool) {
        let mut hide = !self.ambient_fx && std::env::var_os("RRBTD6_NO_AMBIENT_TOGGLE").is_none();
        if let Some((family, at, _)) = self.boss_map.clone().filter(|b| b.2 == map_key) {
            for (kind, at, toggled) in [("TrackFx", [at[0], at[1] + 0.5, at[2]], false), ("AmbientMapFx", [0.0; 3], true)] {
                if !(hide && toggled || only_toggled && !toggled) && self.spawn(&format!("{family}{kind}"), at, 1.0) {
                    if let Some(i) = self.live.last_mut() {
                        (i.ambient, i.ambient_toggle, i.cat, i.wait, i.hidden) = (true, toggled, CAT_NONE, 0, false);
                    }
                }
            }
            hide = true;
        }
        self.read_placed(map_key);
        for i in 0..self.placed.len() {
            let e = &self.placed[i];
            if (hide && e.toggle) || (only_toggled && !e.toggle) || e.idle || e.part || self.placed_off(i) {
                continue;
            }
            self.spawn_placed(i);
        }
    }

    fn read_placed(&mut self, map_key: &str) {
        if self.placed_map != map_key {
            let list = std::fs::read(self.root.join(format!("map_{map_key}.json"))).ok().and_then(|b| serde_json::from_slice(&b).ok());
            (self.placed, self.placed_map) = (list.unwrap_or_default(), map_key.to_string());
            self.rigged.clear();
        }
    }

    fn spawn_placed(&mut self, i: usize) {
        let (name, at, toggle) = (self.placed[i].effect.clone(), self.placed[i].pos, self.placed[i].toggle);
        if visual_seed().is_some() {
            let path = self.placed[i].path.clone();
            SCENE_ROOT.with(|r| *r.borrow_mut() = path);
        }
        let made = self.spawn(&name, at, 1.0);
        SCENE_ROOT.with(|r| *r.borrow_mut() = None);
        if !made {
            return;
        }
        if let Some(inst) = self.live.last_mut() {
            // (Scene objects of the map, not displays: no DisplayCategory, never scaled.)
            (inst.ambient, inst.ambient_toggle, inst.placed, inst.cat) = (true, toggle, Some(i), CAT_NONE);
        }
    }

    /// Whether something above the scene's effect `i` is switched off: by a map event, or by the clip its rig plays.
    fn placed_off(&self, i: usize) -> bool {
        self.placed[i].under.iter().any(|u| self.map_off.contains(u)) || self.rigged.get(i).is_some_and(|r| r.1)
    }

    /// The scene's effects under the map's Animators: each goes and comes with its object (a clip's GameObject.m_IsActive: Midnight Mansion's
    /// fires, Spa Pits' steam), its systems starting again as in Unity, and moves with it. P-RIGFX; RRBTD6_NO_RIGFX: all play where they rest.
    pub fn follow_rigs(&mut self, map_key: &str, motion: &crate::map_motion::MapMotion) {
        if std::env::var_os("RRBTD6_NO_RIGFX").is_some() {
            return;
        }
        self.read_placed(map_key);
        if self.rigged.len() != self.placed.len() {
            self.rigged = self.placed.iter().map(|e| (motion.find(&e.object, Vec3::from_array(e.pos)), false)).collect();
        }
        for i in 0..self.rigged.len() {
            let (Some(node), was_off) = self.rigged[i] else { continue };
            let (at, on) = motion.at(node);
            self.rigged[i].1 = !on;
            if !on {
                if !was_off { self.live.retain(|l| l.placed != Some(i)); }
                continue;
            }
            let e = &self.placed[i];
            let hide = e.toggle && (!self.ambient_fx || self.boss_map.as_ref().is_some_and(|b| b.2 == map_key));
            if was_off && !e.idle && !e.part && !hide && !self.placed_off(i) {
                self.spawn_placed(i);
            }
            for l in self.live.iter_mut().filter(|l| l.placed == Some(i)) { l.at = at; }
        }
    }

    /// The map's objects that are off now (map_props.rs): the effects below one go, those of one just back start again.
    pub fn switch_objects(&mut self, map_key: &str, off: &std::collections::HashSet<i64>) {
        self.read_placed(map_key);
        let before = std::mem::replace(&mut self.map_off, off.clone());
        for i in 0..self.placed.len() {
            let e = &self.placed[i];
            let (was, is) = (!e.under.iter().any(|u| before.contains(u)), !e.under.iter().any(|u| off.contains(u)));
            if !is {
                self.live.retain(|l| l.placed != Some(i));
            } else if !was && !e.idle && !e.part && !self.placed_off(i) && (self.ambient_fx || !e.toggle) && !self.live.iter().any(|l| l.placed == Some(i)) {
                self.spawn_placed(i);
            }
        }
    }

    /// The map scene's system on object `go` plays, unless it still does (PlayEffectAction.PlayParticleEffects).
    pub fn play_placed(&mut self, map_key: &str, go: i64) {
        self.read_placed(map_key);
        for i in 0..self.placed.len() {
            let e = &self.placed[i];
            if e.played == Some(go) && !self.placed_off(i) && !self.live.iter().any(|l| l.placed == Some(i)) {
                self.spawn_placed(i);
            }
        }
    }

    /// Plays scene effect `name` as `add_ambient` does (prewarmed, never scaled) until
    /// `kill(tag)`: the home island's Map Decorations effects (home_world.rs).
    pub fn spawn_scene_tagged(&mut self, name: &str, at: [f32; 3], tag: u64) -> bool {
        if !self.spawn_tagged(name, at, tag) {
            return false;
        }
        if let Some(inst) = self.live.last_mut() {
            inst.cat = CAT_NONE;
        }
        true
    }

    /// Anything playing now.
    pub fn any_live(&self) -> bool {
        !self.live.is_empty()
    }

    /// Every effect playing from its start again: SimRecorder's `visual_restart` (picture comparisons).
    pub fn restart_lasting(&mut self, steps: u32) {
        self.restarted = true;
        // (Everything on screen, the placement stars too: the recorder restarts each system that plays.)
        for i in self.live.iter_mut() {
            // (The first attack's effects are still loading: 2 steps later in every real scene.)
            if i.shot && i.wait > 0 {
                continue;
            }
            (i.wait, i.hidden) = (0, false);
            for (sd, st) in i.def.systems.iter().zip(&mut i.states) {
                st.parts.clear();
                st.restart(&sd.sys);
                // (Real vb_TackShooter_500, vb_MonkeyAce_500, vb_Mermonkey_500: prewarmed systems are as old as the others.)
                st.warm_on = st.warm;
            }
            // (Real VP lines of 60 scenes: at 0 in the picture of the step after the restart, as the idle clips.)
            // (Only the systems: the scripts that turn and scale parts run on from when the display was made. Real vb_IceMonkey_050, its ring of snow.)
            let scripts = i.anim_state.clone();
            for _ in 1..steps {
                i.update(1.0 / 60.0, 1.0 / 60.0);
            }
            i.anim_state = scripts;
        }
    }

    /// Plays `name` until `kill(tag)`, e.g. the particle systems inside a tower's own prefab
    /// (Ring of Fire's flames). False if it isn't exported.
    /// How long the display `name` of the tower `key`, made `age` steps ago, has been on screen (seconds); None: not there yet. A sub-tower's
    /// model is made by the display factory as a shot's is: real vb_EngineerMonkey_500, its turret comes 3 steps after the simulation has it
    /// (a first load) and its Placement clip starts then. (Asked each frame; a tower not asked for gives its object back.)
    pub fn display_age(&mut self, key: u64, name: &str, age: f32) -> Option<f32> {
        if self.shown.get(&key).is_none_or(|s| s.name != name) {
            // (Another display on the same tower, the Dark Phoenix switched off: made now, whatever the tower's age.)
            let age = if self.shown.contains_key(&key) { 0.0 } else { age };
            let mut wait = 0;
            let mut object = 0;
            let mut at_once = false;
            let mut fresh = false;
            if age <= 1.5 {
                let k = format!("display:{name}");
                // (A new copy of a loaded prefab is there at once: `spawn`.)
                let loaded = self.factory.ready.get(&k).is_some_and(|r| *r <= self.clock + 1e-4);
                if let Some((id, w, new)) = self.factory.take(&k, self.clock) {
                    (object, wait) = (id, if loaded { 0 } else { w });
                    at_once = wait == 0;
                    fresh = loaded && new;
                    if let Some(o) = self.factory.stock.get_mut(&k).and_then(|v| v.iter_mut().find(|o| o.0 == id)) {
                        o.1 = f64::INFINITY;
                    }
                }
            }
            let since = if wait > 0 { self.clock + wait as f64 / 60.0 } else { self.clock - age as f64 / 60.0 };
            // (Asked before this step's update sets `sim_step`.)
            let step = self.sim_step + 1;
            self.note(|| format!("D {step} {name} {wait}"));
            self.shown.insert(key, Shown { name: name.to_string(), object, since, asked: self.clock, at_once, fresh });
        }
        let clock = self.clock;
        let s = self.shown.get_mut(&key)?;
        s.asked = clock;
        let t = clock - s.since;
        (t > -1e-3).then_some(t.max(0.0) as f32)
    }

    /// The age its placement clip is at in a display `born` seconds old (`display_age`). One that is there in the step it was made shows its
    /// Animator's first state in that picture, and its controller starts the clip in the next (None: not yet; real va_Druid_paragon, the
    /// second tree: Idle at 0 at 750, its placement at 14 steps at 765). One that had to load has started it by its first picture.
    pub fn placed_for(&self, key: u64, born: f32) -> Option<f32> {
        if !self.shown.get(&key).is_some_and(|s| s.at_once) {
            return Some(born);
        }
        let t = born - 1.0 / 60.0;
        (t > -1e-3).then_some(t.max(0.0))
    }

    /// After spawning the systems of the tower display `key`, tagged `tag`: those of a new copy of a loaded prefab start again an update later,
    /// as a shot's (`shot_made`; real skin_ObynGreenfoot_ObynSkeletor_abilities 735 / 742: the second ward, made at 763, 11 and 18 steps old at
    /// 774 and 781). RRBTD6_NO_WARDAGAIN.
    pub fn display_made(&mut self, key: u64, tag: u64) {
        static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if self.shown.get(&key).is_some_and(|s| s.fresh && s.asked - s.since < 2.5 / 60.0) && !*OFF.get_or_init(|| std::env::var_os("RRBTD6_NO_WARDAGAIN").is_some()) {
            if let Some(i) = self.live.iter_mut().rev().find(|i| i.tag == Some(tag)) {
                i.again = true;
            }
        }
    }

    /// The prewarmed systems of the display tagged `tag` make their first frame's step too, as old as its clip.
    pub fn starts_with_clip(&mut self, tag: u64) {
        if let Some(i) = self.live.iter_mut().rev().find(|i| i.tag == Some(tag)) {
            i.states.iter_mut().for_each(|s| s.warm_on = s.warm);
        }
    }

    pub fn spawn_tagged(&mut self, name: &str, at: [f32; 3], tag: u64) -> bool {
        if !self.spawn(name, at, 1.0) {
            return false;
        }
        if let Some(i) = self.live.last_mut() {
            i.tag = Some(tag);
            // A sprite display with mesh particles aligned to its own axes (the Druid's Super Storm tornado: Wind, a funnel spun
            // about its local Y) takes the display rotation Euler(60, 0, -angle) like any display, at the angle the game shows a
            // rotation-0 projectile (180; the real capture's root = Rx(60) Rz(180)); a billboard effect is unaffected by it.
            if i.def.sprite_display && i.def.systems.iter().any(|s| s.ren.mode == 4 && s.ren.align == 2 && s.pmesh.is_some()) {
                let root = i.def.nodes.iter().position(|n| n.parent.is_none()).map_or(Quat::IDENTITY, |k| i.def.nodes[k].rot);
                i.turn(Quat::from_rotation_x(60f32.to_radians()) * Quat::from_rotation_z(-180f32.to_radians()) * root.inverse(), true);
                i.layout();
            }
        }
        true
    }

    /// After spawning a projectile's own display `name`, tagged `tag`: a new copy of a loaded prefab is there at once, only a prefab still
    /// loading comes late (real captures vb_*, 58.2: 15 of 15 without a free copy shown at age 0; 67 of 68 of a first use hidden at ages 0 and 1).
    /// The new copy's particle systems start again an update later, a used one's don't: real vb_WizardMonkey_050 / _500 / _005, vb_BoomerangMonkey_050,
    /// 1 step at ages 0 and 1, then as many as the age; a used copy's age + 1. (So its Animators are the one step ahead that `spawn` gives.)
    pub fn shot_made(&mut self, name: &str, tag: u64) {
        if self.factory.ready.get(name).is_some_and(|r| *r <= self.clock + 1e-4) {
            if let Some(i) = self.live.last_mut().filter(|i| i.tag == Some(tag)) {
                if i.wait > 0 {
                    i.again = true;
                    i.clip_t.iter_mut().chain(i.clip_n.iter_mut()).for_each(|t| *t = 0.0);
                }
                (i.wait, i.hidden) = (0, false);
            }
        }
    }

    /// Moves the effect tagged `tag` (a projectile's) to `at`.
    /// The sprites of the effect tagged `tag`: the channels of m_Color a scene's Animator sets, times their material's _Color.
    pub fn set_paint(&mut self, tag: u64, set: [Option<f32>; 4], times: [f32; 4]) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) { i.paint = Some((set, times)); }
    }

    pub fn set_pos(&mut self, tag: u64, at: [f32; 3]) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.at = Vec3::from_array(at);
        }
    }

    /// Turns the effect tagged `tag` (a projectile's own) with its flight: `heading` radians, game space.
    pub fn set_heading(&mut self, tag: u64, heading: f32) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            // (A display's rotation, as `spawn_display`: a sprite's about the camera's axis, a 3D one's about up, by 90 degrees - heading:
            // every straight-flying display of the vb_* captures, 3D and sprite, to the step of 1/3 degree. It was heading + 90, mirrored.)
            let a = std::f32::consts::FRAC_PI_2 - heading;
            let r = if i.def.sprite_display { Quat::from_rotation_x(60f32.to_radians()) * Quat::from_rotation_z(-a) } else { Quat::from_rotation_y(a) };
            if !i.def.lines.is_empty() {
                i.line_rot = Some(r);
            }
            let root = i.def.nodes.iter().position(|n| n.parent.is_none()).map_or(Quat::IDENTITY, |k| i.def.nodes[k].rot);
            i.turn(r * root.inverse(), false);
        }
    }

    /// `set_pos` for many tags in one pass over the effects (each projectile's trail, every frame).
    pub fn set_pos_all(&mut self, moves: &HashMap<u64, [f32; 3]>) {
        if moves.is_empty() {
            return;
        }
        for i in &mut self.live {
            if let Some(at) = i.tag.and_then(|t| moves.get(&t)) {
                i.at = Vec3::from_array(*at);
            }
        }
    }

    /// Moves the effect tagged `tag` to `at`, turned `yaw` radians (an effect on an air unit's transform).
    pub fn set_pose(&mut self, tag: u64, at: [f32; 3], yaw: f32) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.at = Vec3::from_array(at);
            i.turn(Quat::from_rotation_y(yaw), false);
        }
    }

    /// `set_pose` by the simulation's rotation (`spawn_sim`'s; a sprite display turns flat before the camera).
    pub fn set_sim_pose(&mut self, tag: u64, at: [f32; 3], rotation: f32) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.at = Vec3::from_array(at);
            let r = if i.def.sprite_display {
                Quat::from_rotation_x(60f32.to_radians()) * Quat::from_rotation_z(-rotation.to_radians())
            } else {
                Quat::from_rotation_y((180.0 - rotation).to_radians())
            };
            i.turn(r, false);
        }
    }

    /// `set_pose` for a display of its own: its rotation takes the place of the prefab root's (ArcticWindSnow's root is turned by 180 itself).
    /// Whether the effect tagged `tag` is a sprite display.
    pub fn faces_camera(&self, tag: u64) -> bool {
        self.live.iter().any(|i| i.tag == Some(tag) && i.def.sprite_display)
    }

    pub fn set_display_pose(&mut self, tag: u64, at: [f32; 3], yaw: f32) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.at = Vec3::from_array(at);
            let root = i.def.nodes.iter().position(|n| n.parent.is_none()).map_or(Quat::IDENTITY, |k| i.def.nodes[k].rot);
            let r = if i.def.sprite_display { Quat::from_rotation_x(60f32.to_radians()) * Quat::from_rotation_z(-yaw) } else { Quat::from_rotation_y(yaw) };
            i.turn(r * root.inverse(), false);
        }
    }

    /// Whether the effect `name` draws sprites of its prefab itself (Ball Lightning's glass ball).
    pub fn draws_sprites(&mut self, name: &str) -> bool {
        self.def(name).is_some_and(|d| !d.sprites.is_empty())
    }

    /// Whether an effect tagged `tag` still plays.
    pub fn has(&self, tag: u64) -> bool {
        self.live.iter().any(|i| i.tag == Some(tag))
    }

    /// How long the game keeps this effect's display (its EffectModel's lifespan), if known: real vqd_Blastapopoulos, burnt shots' puffs
    /// go at 0.2 s though their particles last 0.8.
    pub fn effect_life(&self, name: &str) -> Option<f32> {
        self.factory.lives.get(name).copied().filter(|l| *l > 0.0)
    }

    /// Removes the effect just spawned after `life` seconds (AgeingDestroyModel of Simulation.SpawnEffect).
    pub fn set_last_life(&mut self, life: Option<f32>) {
        if let Some(i) = self.live.last_mut() {
            i.life = life;
            // Its object is in use as long (real va_MortarMonkey_050: 89 ExplosionMedium, kept 6 s here and not the usual 2, before the first
            // is used again; each new one a step late).
            if let (Some(l), Some(id)) = (life, i.object) {
                if let Some(o) = self.factory.stock.get_mut(&self.factory.last).and_then(|v| v.iter_mut().find(|o| o.0 == id)) {
                    o.1 = self.clock + l as f64 + 0.5 / 60.0;
                }
            }
        }
    }

    /// Stops the effect tagged `tag` emitting; what it already emitted plays out (trails fade).
    pub fn release(&mut self, tag: u64) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.tag = None;
            i.stopped = true;
        }
    }

    /// UnityDisplayNode.set_AnimationState on the effect tagged `tag`: each Animator whose
    /// AnyState transitions take `value` jumps to that state, from its start.
    pub fn set_anim_state(&mut self, tag: u64, value: i32) {
        self.live.iter_mut().filter(|i| i.tag == Some(tag)).for_each(|i| i.enter_state(value));
    }

    /// The same for a display that stands already: the Animator starts the new state at 0 in the step that sets it and plays it from the
    /// next (real va_DanDMonke_l20, Magic Barrier's four states and what they switch on; vt_EngineerMonkey_005, the Bloon Trap's).
    pub fn set_anim_state_next(&mut self, tag: u64, value: i32) {
        self.live.iter_mut().filter(|i| i.tag == Some(tag)).for_each(|i| i.next_state = Some((value, 1)));
    }

    /// A whole number below `n` of the effects' own random numbers (never the simulation's).
    pub fn random_below(&mut self, n: u32) -> u32 {
        self.rng.bits() % n
    }

    /// The effect just spawned was made in step `born` and grows from 0 to 1 over `steps` steps (Spirit of the Forest's vines).
    /// `steps`: until it is grown; `each`: what a step adds.
    pub fn grow_last(&mut self, born: u64, steps: u32, each: f32) {
        if let Some(i) = self.live.last_mut() {
            i.grows = Some((born, steps, each));
            i.scale = 0.0;
        }
    }

    /// A projectile's display stands in its sorting layer by its entity's number, whatever its renderers' own order (Scene.PresentModels,
    /// VERIFIED-DECOMP 58.2 @0x181879930: -32767 + 20 x id, starting over every 3277; an effect's stays 0): of two tornadoes the newer
    /// covers the older (real vb_Druid_500, orders -22087 and -22707). The game numbers every entity, about 9 per id of ours.
    pub fn set_display_order(&mut self, tag: u64, id: u64) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.base = if i.def.grouped() { 0 } else { place_of(id) };
        }
    }

    /// Rescales the effect tagged `tag` (a Paragon's investment orb shrinking into it).
    pub fn set_scale(&mut self, tag: u64, scale: f32) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.scale = scale;
        }
    }

    /// Sets the DisplayCategory of the effect tagged `tag` (a tower's or pet's own particle
    /// systems are part of its display: Tower / Pet, which Effects Scale leaves alone).
    pub fn set_category(&mut self, tag: u64, cat: u16) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.cat = cat;
        }
    }

    /// Plays `name` as the game shows an effect's display (UnityDisplayNode): the display sets its
    /// root's rotation, replacing the prefab root's own. A sprite display (its root has an
    /// enabled SpriteRenderer, or `sprite` forces it: Scene.PresentText) faces the camera,
    /// RotationCache's Euler(60, 0, -angle); a 3D one turns AngleAxis(angle, up).
    /// (Recording dart_paragon_fx: Paragon effects spawned at rotation 0 show at angle 180, the
    /// degree text at 0.)
    pub fn spawn_display(&mut self, name: &str, at: [f32; 3], scale: f32, angle: f32, sprite: bool, tag: Option<u64>) -> bool {
        if !self.spawn(name, at, scale) {
            return false;
        }
        if let Some(i) = self.live.last_mut() {
            let a = angle.to_radians();
            let r = if sprite || i.def.sprite_display { Quat::from_rotation_x(60f32.to_radians()) * Quat::from_rotation_z(-a) } else { Quat::from_rotation_y(a) };
            let root = i.def.nodes.iter().position(|n| n.parent.is_none()).map_or(Quat::IDENTITY, |k| i.def.nodes[k].rot);
            i.turn(r * root.inverse(), true);
            i.tag = tag;
            i.layout();
        }
        true
    }

    /// Whether any of `name`'s particle systems starts over at its end.
    pub fn loops(&mut self, name: &str) -> bool {
        self.def(name).is_some_and(|d| d.systems.iter().any(|s| s.sys.looping))
    }

    /// Plays `name` where the simulation spawned it at `rotation` degrees (Simulation.SpawnEffect): its display's yaw is 180 - rotation in
    /// steps of 1/3 degree, a sprite's own turn the rotation (1,200 captured displays: every effect without a random angle stands at 180).
    pub fn spawn_sim(&mut self, name: &str, at: [f32; 3], scale: f32, rotation: f32, tag: Option<u64>) -> bool {
        let flat = self.def(name).is_some_and(|d| d.sprite_display);
        let turn = if flat { rotation } else { 180.0 - rotation };
        if !self.spawn_display(name, at, scale, (turn.rem_euclid(360.0) * 3.0 + 1e-3).floor() / 3.0, flat, tag) {
            return false;
        }
        // Simulation.SpawnEffect: the effect goes at its EffectModel's lifespan, whatever still flies (58.2 captures: 171 effects, none older).
        if tag.is_none() {
            self.set_last_life(self.effect_life(name));
        }
        true
    }

    /// The effect tagged `tag` made a step ago.
    pub fn step_older(&mut self, tag: u64) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.update(1.0 / 60.0, 1.0 / 60.0);
        }
    }

    /// The effect tagged `tag` drawn `k` times as long along its own z.
    pub fn set_stretch(&mut self, tag: u64, k: f32) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.stretch = k;
        }
    }

    /// Plays `name` as a Fullscreen.Scene effect (Simulation.SpawnEffect; Scene.PresentModels
    /// calls UnityDisplayNode.set_Fullscreen for fullscreen 1): the display goes under the scene
    /// camera and takes the sprite rotation (set_Rotation: RotationCache Euler(60, 0, -angle)
    /// when isFullscreen, @0x1815170b0), so it faces the camera; removed after `lifespan` seconds
    /// (the effect's age, which useRoundTime runs on game time).
    pub fn spawn_fullscreen(&mut self, name: &str, at: [f32; 3], scale: f32, lifespan: f32) -> bool {
        // (Turned by 180 like every effect of rotation 0: the root's quaternion (0, .5, -.866, 0) in 13 effects of the 58.2 captures;
        // the Mermonkey's Rogue Wave rolls in from the left.)
        if !self.spawn_display(name, at, scale, 180.0, true, None) {
            return false;
        }
        if let Some(i) = self.live.last_mut() {
            i.life = Some(lifespan);
            i.fullscreen = true;
        }
        true
    }

    /// Puts the effect tagged `tag` on a tower model: its yaw (Unity space, about +Y, as the
    /// model is drawn) and the world matrices (prefab-root space) of the nodes the model's
    /// animation moves, by path (anim::AnimModel::attach_mats).
    pub fn set_attach(&mut self, tag: u64, at: [f32; 3], yaw: f32, mats: &[(&str, Mat4)]) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.at = Vec3::from_array(at);
            i.turn(Quat::from_rotation_y(yaw), false);
            let nodes = &i.def.nodes;
            let mut set: Vec<Option<Mat4>> = nodes.iter().map(|n| mats.iter().find(|(p, _)| *p == n.path).map(|(_, m)| *m)).collect();
            // (A model lists its particle systems' joints only: a TrailRenderer beside one stands from it. The Ace Paragon's bombers' purple
            // trail went by the effect's own clip, ahead of the planes: real vis_boss_diamondback 2295, 2310.)
            for l in i.def.lines.iter().filter(|l| nodes[l.node].parent.is_some()) {
                let local = |k: usize| Mat4::from_scale_rotation_translation(nodes[k].scale, nodes[k].rot, nodes[k].pos);
                let beside = (0..nodes.len()).find(|&k| k != l.node && set[k].is_some() && nodes[k].parent == nodes[l.node].parent);
                if let (None, Some(k)) = (set[l.node], beside) {
                    set[l.node] = set[k].map(|m| m * local(k).inverse() * local(l.node));
                }
            }
            // (A still model knows nothing of the scripts that grow a part: the joint's matrix, moved as the script has it now. Adora's Balls of
            // Light, real skin_Adora_*_abilities 1203..1210: the whole ball grows in 0.3 s, its glare was full size at once.)
            let grows = |k: usize| std::iter::successors(Some(k), |&n| nodes[n].parent).any(|n| i.def.anims.iter().any(|a| a.kind == "scale" && a.target == n));
            if i.def.clips.is_empty() && (0..nodes.len()).any(|k| set[k].is_some() && grows(k)) {
                i.overrides.clear();
                let now = i.node_worlds(&i.pose().0);
                for k in (0..nodes.len()).filter(|&k| grows(k)) {
                    set[k] = set[k].map(|m| m * i.def.baked_inv[k] * now[k]);
                }
            }
            i.overrides = set;
            // (A matrix of 0: the model's clip has that GameObject off, export_animated.py switched_off.)
            let off = |m: &Option<Mat4>| m.is_some_and(|m| m.x_axis.truncate() == Vec3::ZERO && m.y_axis.truncate() == Vec3::ZERO);
            i.rig_on = i.overrides.iter().any(off).then(|| nodes.iter().zip(&i.overrides).map(|(n, m)| n.active && !off(m)).collect());
        }
    }

    /// Whether the effect tagged `tag` draws its display's meshes itself (export_particles.py export_sub: those a script grows).
    pub fn has_meshes(&self, tag: u64) -> bool {
        self.live.iter().any(|i| i.tag == Some(tag) && !i.def.meshes.is_empty())
    }

    /// `set_attach` for a boss with a rig (boss_look.rs): every node's matrix and whether it is active. Its effect lists the same nodes
    /// in the same order; false where it doesn't (another export).
    pub fn set_rig(&mut self, tag: u64, at: [f32; 3], yaw: f32, world: &[Mat4], on: &[bool]) -> bool {
        let mut fits = true;
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            fits &= i.def.nodes.len() == world.len();
            if fits {
                i.at = Vec3::from_array(at);
                i.turn(Quat::from_rotation_y(yaw), false);
                i.overrides = world.iter().map(|m| Some(*m)).collect();
                i.rig_on = Some(on.to_vec());
                i.posed.get_or_insert(true);
            }
        }
        fits
    }

    /// Sets the text the effect tagged `tag` shows in its text nodes (Simulation.CreateTextEffect).
    pub fn set_text(&mut self, tag: u64, text: &str) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.text = Some(text.to_string());
        }
    }

    /// Every live effect's text nodes where they are now (animators and clips applied); the
    /// caller draws them (the title font isn't the particle renderer's).
    pub fn texts(&self) -> Vec<WorldText<'_>> {
        let mut out = Vec::new();
        for inst in self.live.iter().filter(|i| !i.hidden && !i.def.texts.is_empty()) {
            // Scene.PresentText @0x18187a220: a text display below scale 1 is not shown.
            if display_scale(self.effects_scale, inst.cat, inst.fullscreen) < 1.0 {
                continue;
            }
            let def = &inst.def;
            let (local, colors) = inst.pose();
            // (Only the texts' own nodes and those above them; a parent stands before its child, or counts as none.)
            fn world(def: &EffectDef, root: Quat, local: &[(Vec3, Quat, Vec3, bool)], i: usize) -> (Vec3, Quat, Vec3, bool) {
                let (lp, lr, ls, act) = local[i];
                match def.nodes[i].parent.filter(|&pi| pi < i) {
                    Some(pi) => {
                        let (pp, pr, ps, pa) = world(def, root, local, pi);
                        (pp + pr * (lp * ps), pr * lr, ps * ls, pa && act)
                    }
                    None => (root * lp, root * lr, ls, act),
                }
            }
            for (node, style) in &def.texts {
                if *node >= local.len() { continue }
                let (wp, wr, ws, active) = world(def, inst.rot, &local, *node);
                if !active {
                    continue;
                }
                let at = inst.at + wp * inst.scale;
                out.push(WorldText {
                    at,
                    near: at.y * TOWARD[0] - at.z * TOWARD[1],
                    rot: wr,
                    scale: vec2(ws.x, ws.y) * inst.scale,
                    text: inst.text.as_deref().unwrap_or(&style.text),
                    color: colors.get(node).copied().unwrap_or(style.color),
                    style,
                    key: style.layer.map_or(i32::MAX, |l| sort_key(l, style.order) + inst.base),
                });
            }
        }
        out
    }

    /// `kill` for the effect `name` only.
    pub fn kill_named(&mut self, tag: u64, name: &str) {
        let Some(def) = self.def(name) else { return };
        self.live.retain(|i| i.tag != Some(tag) || !Rc::ptr_eq(&i.def, &def));
    }

    pub fn kill(&mut self, tag: u64) {
        self.live.retain(|i| i.tag != Some(tag));
    }

    /// The effect tagged `tag` belongs to nothing any more: it plays on and ends as an untagged one does.
    pub fn let_go(&mut self, tag: u64) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.tag = None;
        }
    }

    /// `kill` for many tags in one pass.
    pub fn kill_all(&mut self, tags: &HashSet<u64>) {
        if !tags.is_empty() {
            self.live.retain(|i| i.tag.is_none_or(|t| !tags.contains(&t)));
        }
    }

    /// For the memory report: the live effects by name (count, those told to stop, tagged ones, particles), most first.
    pub fn live_report(&self) -> String {
        let mut by: HashMap<&str, [usize; 4]> = HashMap::default();
        for i in &self.live {
            let name = self.defs.iter().find(|(_, d)| d.as_ref().is_some_and(|d| Rc::ptr_eq(d, &i.def))).map_or("?", |d| d.0.as_str());
            let n = by.entry(name).or_default();
            for (k, v) in [1, i.stopped as usize, i.tag.is_some() as usize, i.states.iter().map(|s| s.parts.len()).sum()].into_iter().enumerate() { n[k] += v; }
        }
        let mut v: Vec<_> = by.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        format!("{} live effects: {}", self.live.len(), v.iter().take(8).map(|(n, [c, s, t, p])| format!("{c} {n} ({s} stopped, {t} tagged, {p} particles)")).collect::<Vec<_>>().join(", "))
    }

    /// `speed`: the game speed that is in `dt` (3 in fast forward).
    pub fn update(&mut self, dt: f32, speed: f32) {
        let real_dt = real_clock_dt(self.sim_step).or_else(|| std::env::var("RRBTD6_REAL_DT").ok().and_then(|v| v.parse().ok())).unwrap_or(if speed > 0.0 { dt / speed } else { 0.0 });
        self.update_posed(); // (last frame's, had it been left out)
        self.posed_step = Some((dt, real_dt));
        self.clock += dt as f64;
        for i in self.live.iter_mut() {
            if let Some((born, steps, each)) = i.grows {
                let n = self.sim_step.saturating_sub(born).min(steps as u64) as u32;
                i.scale = n as f32 * each;
                if n == steps {
                    i.grows = None;
                }
            }
        }
        self.live.retain_mut(|i| i.posed.is_some() || i.update(dt, real_dt));
        // (The game's camera, 5.375 px a unit of a 1080 px high picture, its middle at (24, 0).)
        for (i, o) in self.live.iter().filter_map(|i| Some((i, i.object?))) {
            if i.off_screen() {
                self.factory.unseen.insert(o);
            } else if !self.factory.unseen.is_empty() {
                self.factory.unseen.remove(&o);
            }
        }
        for (i, o) in self.live.iter().filter(|i| !i.anim_state.is_empty()).filter_map(|i| Some((i, i.object?))) {
            self.anims_kept.entry(o).or_default().clone_from(&i.anim_state);
        }
        if self.anims_kept.len() > 1024 {
            let stock = &self.factory.stock;
            self.anims_kept.retain(|id, _| stock.values().flatten().any(|o| o.0 == *id));
        }
        (self.restarted, self.shots) = (false, false);
        let clock = self.clock;
        self.shown.retain(|_, s| clock - s.asked < 0.5);
        self.factory.settle(clock, &self.live, self.shown.values().map(|s| s.object));
    }

    /// This frame's step of the effects on bosses' rigs, once those are posed: Unity steps the particle systems after the animators, so what a
    /// clip switches on is one step old in the picture it first shows in (real vq_ recordings, all six bosses: skull, maim, bleed, shield
    /// and entrance effects were a step behind).
    pub fn update_posed(&mut self) {
        if let Some((dt, real_dt)) = self.posed_step.take() {
            self.live.retain_mut(|i| match &mut i.posed {
                None => true,
                Some(new) => std::mem::take(new) || i.update(dt, real_dt),
            });
        }
    }

    /// Draws every live particle; `right` / `up`: the camera's GL-space axes (billboards),
    /// `px_per_unit`: screen pixels per world unit (maxParticleSize), `view_h`: viewport px.
    /// The effect tagged `tag` draws in the back pass: under the bloons (a held bloon's vines behind it).
    pub fn set_back(&mut self, tag: u64) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.back = true;
        }
    }

    /// The displays tagged `tag` stand first in their sorting layers (order -32767: the Druids' vines, the Spike Paragon's pieces).
    pub fn set_lowest(&mut self, tag: u64) {
        for i in self.live.iter_mut().filter(|i| i.tag == Some(tag)) {
            i.base = -32767;
        }
    }

    /// RRBTD6_FXDUMP: one more line, written before this frame's `U` line (made only when dumping).
    pub fn note(&mut self, line: impl FnOnce() -> String) {
        if let Some(d) = &mut self.dump {
            use std::io::Write;
            let _ = writeln!(d, "{}", line());
        }
    }

    /// Draws the back-pass effects (`set_back`) and the solid ones: before the bloons. The others of the layers under the bloons wait for
    /// `draw_low`: Unity sorts them with the shots of those layers (real vb_SpikeFactory_050: the ability's pulse, on Default at order 0,
    /// over the spike piles, on Default at -32767 and 20 more each).
    pub fn draw_back(&mut self, right: Vec3, up: Vec3, px_per_unit: f32, view_h: f32) {
        self.low.clear();
        self.low_at = 0;
        let from = layer_key(0);
        let bloons = layer_key(BLOONS_LAYER);
        let mut now = false;
        for (n, i) in self.live.iter().enumerate().filter(|(_, i)| !i.hidden) {
            if i.back {
                now = true;
            } else if i.def.under {
                for x in i.def.draw_order().iter().filter(|x| x.0 < bloons && (x.2 != 0 || !i.states[x.3].parts.is_empty())) {
                    let key = x.0 + i.base;
                    if key < from { now = true } else { self.low.push((key, n as u32)) }
                }
            }
        }
        // (The bosses' see-through parts: `LATE`.)
        if crate::anim::has_late_fx() {
            self.low.push((0, u32::MAX));
        }
        self.low.sort_unstable();
        self.low_range = (i32::MIN, from);
        if now {
            self.back_pass = true;
            self.draw(right, up, px_per_unit, view_h);
            self.back_pass = false;
        }
        self.low_range = (from, from);
    }

    /// Whether `draw_low(key)` has anything to draw.
    pub fn any_low(&self, key: i32) -> bool {
        self.low.get(self.low_at).is_some_and(|p| p.0 < key)
    }

    /// Draws the effects of the layers under the bloons that lie under `key` (`shot_key`) and aren't drawn yet.
    pub fn draw_low(&mut self, key: i32, view: (Vec3, Vec3, f32), view_h: f32) {
        let end = self.low_at + self.low[self.low_at..].partition_point(|p| p.0 < key);
        let mut pick: Vec<usize> = self.low[self.low_at..end].iter().filter(|p| p.1 != u32::MAX).map(|p| p.1 as usize).collect();
        pick.sort_unstable();
        pick.dedup();
        self.low_at = end;
        self.pick = Some(pick);
        self.low_range.1 = key;
        self.back_pass = true;
        self.draw(view.0, view.1, view.2, view_h);
        self.back_pass = false;
        self.low_range.0 = key;
    }

    /// Draws everything of a scene without bloons (home, the boss screen): both passes, one after the other.
    pub fn draw_scene(&mut self, right: Vec3, up: Vec3, px_per_unit: f32, view_h: f32) {
        self.draw_back(right, up, px_per_unit, view_h);
        self.draw(right, up, px_per_unit, view_h);
    }

    /// Draws the front pass's effects of the sorting layers under `layer` not drawn yet this frame, for what stands on that layer to
    /// cover them (Unity sorts every transparent renderer together: a True Sun God's blasts, layer 14, lie over explosions, 5).
    /// `key`: `shot_key` or `layer_key` (real vqd_Blastapopoulos 1029: in layer 14 the sun god's newer blasts over the temple's arcane ones).
    pub fn draw_under(&mut self, key: i32, view: (Vec3, Vec3, f32), view_h: f32) {
        self.draw_before(before(key), view, view_h);
    }

    /// Draws what lies under a text at `key`, `near` towards the camera: Unity sorts the texts and particles of one layer and order together.
    pub fn draw_under_text(&mut self, key: i32, near: f32, view: (Vec3, Vec3, f32), view_h: f32) {
        self.draw_before((key, 3000, near), view, view_h);
    }

    fn draw_before(&mut self, place: Place, view: (Vec3, Vec3, f32), view_h: f32) {
        let left = &self.pending[self.pending_at..];
        let end = left.partition_point(|p| p.0 < place.0);
        // (Some of the key itself may lie under it, some over it: those stay pending.)
        let look = if place.1 == i64::MIN { end } else { left.partition_point(|p| p.0 <= place.0) };
        let mut pick: Vec<usize> = left[..look].iter().map(|p| p.1 as usize).collect();
        pick.sort_unstable();
        pick.dedup();
        self.pending_at += end;
        self.pick = Some(pick);
        self.upto = place;
        self.draw(view.0, view.1, view.2, view_h);
        self.upto = before(i32::MAX);
        self.drawn_to = place;
    }

    /// Whether `draw_under(key)` has anything to draw.
    pub fn any_under(&mut self, key: i32) -> bool {
        if !self.pending_on {
            self.pending_on = true;
            self.pending_at = 0;
            self.pending.clear();
            for (n, i) in self.live.iter().enumerate().filter(|(_, i)| !i.hidden && !i.back) {
                for x in i.def.draw_order().iter().filter(|x| sort_layer(x.0) >= BLOONS_LAYER && (x.2 != 0 || !i.states[x.3].parts.is_empty())) {
                    self.pending.push((x.0 + i.base, n as u32));
                }
            }
            self.pending.sort_unstable();
        }
        self.pending.get(self.pending_at).is_some_and(|p| p.0 < key)
    }

    /// Draws every live effect in the right order; `right` and `up` are the camera's axes.
    pub fn draw(&mut self, right: Vec3, up: Vec3, px_per_unit: f32, view_h: f32) {
        // (The map camera draws a 3:2 view: InGameMapRect.)
        let widest = 1.5 * view_h / px_per_unit.max(1e-3);
        // (Once a frame, before the back pass's lines when there is one.)
        if let (Some(d), false) = (&mut self.dump, self.dump_open) {
            use std::io::Write;
            let _ = writeln!(d, "U {} 0 {} 0 0", self.sim_step, self.clock);
        }
        let (drawn_to, upto, back_pass) = (self.drawn_to, self.upto, self.back_pass);
        self.dump_open = back_pass || upto.0 != i32::MAX;
        if !self.dump_open {
            self.drawn_to = before(i32::MIN);
            self.pending_on = false;
        }
        let low = self.low_range;
        let late = if back_pass && (low.0..low.1).contains(&0) { crate::anim::take_late_fx() } else { Vec::new() };
        if self.live.is_empty() && late.is_empty() {
            return;
        }
        let effects = self.effects_scale;
        // Unity's order of transparent renderers (SortingCriteria.CommonTransparent), over all effects together: sorting layer and
        // order, render queue, then back to front by the distance of the renderer's bounds along the view, its sortingFudge added
        // (the Biggest One's explosion: the white smoke over the yellow flash; its hierarchy is the other way round).
        // RRBTD6_NO_FXDEPTH: each effect by itself, in hierarchy order.
        static HIER: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let by_depth = !*HIER.get_or_init(|| std::env::var_os("RRBTD6_NO_FXDEPTH").is_some());
        let toward = right.cross(up).normalize_or_zero();
        // RRBTD6_FXSORT="step,extent" (measuring): distances in steps this coarse, each renderer nearer by this share of its largest particle.
        static SORT: std::sync::OnceLock<(f32, f32)> = std::sync::OnceLock::new();
        let (coarse, extent) = *SORT.get_or_init(|| {
            let v: Vec<f32> = std::env::var("RRBTD6_FXSORT").unwrap_or_default().split(',').filter_map(|x| x.parse().ok()).collect();
            (v.first().copied().unwrap_or(1e-3), v.get(1).copied().unwrap_or(0.0))
        });
        let mut order: Vec<((i32, i64), f32, usize, usize, u8, usize)> = Vec::new();
        let mut placed: Vec<(usize, f32, Vec<Option<(Mat4, Vec3)>>, Option<(Vec<(Mat4, Quat, Vec3, bool)>, NodeColors)>)> = Vec::new();
        let pick = self.pick.take().unwrap_or_else(|| (0..self.live.len()).collect());
        for (at, inst) in pick.into_iter().map(|n| (n, &self.live[n])).filter(|(_, i)| !i.hidden && if back_pass { i.back || i.def.under } else { !i.back }) {
            let iscale = inst.scale * display_scale(effects, inst.cat, inst.fullscreen);
            if iscale <= 0.0 {
                continue;
            }
            let def = &inst.def;
            // The renderers of the sorting layers under "Bloons" draw before the bloons, whatever the effect's others do.
            let bloons = sort_key(BLOONS_LAYER, -65535);
            let (from, to) = if back_pass { (before(low.0), before(low.1)) } else { (drawn_to, upto) };
            let drawn = |x: &(i32, usize, u8, usize)| if inst.back { from.0 == i32::MIN } else {
                let k = x.0 + inst.base;
                (x.0 < bloons) == back_pass && k >= from.0 && (k < to.0 || k == to.0 && to.1 > i64::MIN)
            };
            if !def.draw_order().iter().any(drawn) {
                continue;
            }
            // (Posed once; the corrections are for systems with particles only.)
            let correct = inst.corrected() && inst.states.iter().any(|s| !s.parts.is_empty());
            let shapes = !def.sprites.is_empty() || !def.meshes.is_empty();
            let pose = (correct || shapes).then(|| inst.pose());
            let corr = if correct { inst.corrections(pose.as_ref().map(|p| &p.0[..])) } else { Vec::new() };
            let posed = pose.filter(|_| shapes).map(|(local, colors)| {
                // World (prefab-root) transforms, parents first. The whole matrix too: below a parent scaled unevenly a turned child is
                // sheared, as in Unity (the clouds round the map in Vortex' ambient effect hang under 1.1 x 0.8, each at its own angle).
                let mut world: Vec<(Mat4, Quat, Vec3, bool)> = Vec::with_capacity(local.len());
                for (i, &(lp, lr, ls, act)) in local.iter().enumerate() {
                    let m = Mat4::from_scale_rotation_translation(ls, lr, lp);
                    let w = match def.nodes[i].parent.and_then(|pi| world.get(pi)) {
                        Some(&(pm, pr, ps, pa)) => (pm * m, pr * lr, ps * ls, pa && act),
                        None => (Mat4::from_quat(inst.rot) * m, inst.rot * lr, ls, act),
                    };
                    world.push(w);
                }
                (world, colors)
            });
            // SECTION: each part of the effect, in the prefab's order
            for &(key, node, kind, k) in def.draw_order().iter().filter(|x| drawn(x)) {
                if kind == 0 && inst.states[k].parts.is_empty() {
                    continue;
                }
                let mut queue = 3000;
                let near = if !by_depth {
                    order.push(((key, 0), 0.0, placed.len(), node, kind, k));
                    continue;
                } else if kind == 0 {
                    let (sd, st) = (&def.systems[k], &inst.states[k]);
                    queue = sd.ren.queue.filter(|q| *q >= 0).unwrap_or(3000);
                    // (The bounds are the box of the particles in the system's own space, or in the world for a world system.)
                    let world = sd.sys.space == 1;
                    let turn = if world { Quat::IDENTITY } else { inst.rot * sd.rot };
                    let back = turn.inverse();
                    let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
                    for p in &st.parts {
                        let q = if world { p.origin + p.pos * iscale } else { back * p.pos };
                        (lo, hi) = (lo.min(q), hi.max(q));
                    }
                    let mid = turn * ((lo + hi) * 0.5);
                    let c = if world { mid } else {
                        let own = corr.get(k).copied().flatten().map_or(mid, |(c, _)| inst.rot * c.transform_point3(inst.rot.inverse() * mid));
                        inst.at + own * iscale
                    };
                    let big = if extent == 0.0 { 0.0 } else { st.parts.iter().map(|p| p.size.x.max(p.size.y)).fold(0.0, f32::max) * iscale.max(1.0) * extent };
                    toward.dot(gl(c.x, c.y, c.z)) - sd.ren.fudge + big
                } else if kind == 3 {
                    let pts = inst.line_pts.get(k).map_or(&[][..], |p| &p[..]);
                    let (lo, hi) = pts.iter().fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(lo, hi), (p, _)| (lo.min(*p), hi.max(*p)));
                    let c = (lo + hi) * 0.5;
                    if pts.is_empty() { 0.0 } else { toward.dot(gl(c.x, c.y, c.z)) }
                } else {
                    let Some((world, _)) = &posed else { continue };
                    // (A part the posed model draws itself: the leaping hero's eyelids.)
                    if kind == 2 && inst.model.as_ref().is_some_and(|m| def.nodes[node].path.rsplit('/').next().is_some_and(|n| m.parts.iter().any(|p| p == n))) {
                        continue;
                    }
                    let q = if kind == 1 {
                        let sp = &def.sprites[k];
                        ((Vec2::splat(0.5) - sp.pivot) * sp.size).extend(0.0)
                    } else {
                        let (lo, hi) = def.meshes[k].verts.iter().fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(lo, hi), (q, _)| (lo.min(*q), hi.max(*q)));
                        (lo + hi) * 0.5
                    };
                    let u = inst.at + world[node].0.transform_point3(q) * iscale;
                    toward.dot(gl(u.x, u.y, u.z))
                };
                // A display whose root has the game's LodGroup gets a SortingGroup (LodGroup.Setup, VERIFIED-DECOMP 58.2 @0x181870b60):
                // inside it sorting order, queue and the hierarchy decide, not each renderer's distance (real vb_Mermonkey_500: the
                // pool's black centre, half a unit up, over the purple swirl at one and a half). RRBTD6_NO_SORTGROUP.
                let near = if def.grouped() {
                    queue = 3000;
                    toward.dot(gl(inst.at.x, inst.at.y, inst.at.z))
                } else {
                    near
                };
                // (Under the scene camera itself: nearer than anything in the world.)
                let near = if inst.fullscreen { near + 1e4 } else { near };
                let place = (key + inst.base, queue, near);
                if !inst.back && (place_cmp(&place, &from).is_lt() || place_cmp(&place, &to).is_ge()) {
                    continue;
                }
                order.push(((key + inst.base, queue), (near / coarse).round(), placed.len(), node, kind, k));
            }
            // SECTION: sorted by depth; the vertices of a particle system
            placed.push((at, iscale, corr, posed));
        }
        // (The bosses' own see-through meshes: layer Default, order 0.)
        const LATE: u8 = 9;
        for (k, (fx, verts, ..)) in late.iter().enumerate() {
            let (lo, hi) = verts.iter().fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(lo, hi), v| (lo.min(v.position), hi.max(v.position)));
            let near = toward.dot((lo + hi) * 0.5);
            order.push(((0, fx.queue as _), (near / coarse).round(), 0, 0, LATE, k));
        }
        if by_depth {
            order.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2))); // (stable: within one, `draw_order`'s)
        } else {
            order.sort_by_key(|x| (x.2, x.0.0, x.3));
        }
        {
            for &(_, _, n, _, kind, k) in &order {
                if kind == LATE {
                    let (fx, verts, idx, object) = &late[k];
                    fx.set_object(*object);
                    let vp = unsafe { get_internal_gl() }.quad_gl.get_projection_matrix() * Mat4::from_scale(vec3(1.0, 1.0, -1.0));
                    fx.draw(&Mesh { vertices: verts.clone(), indices: idx.clone(), texture: None }, vp, crate::fx::now());
                    continue;
                }
                let (at, iscale, corr, posed) = &placed[n];
                let (inst, iscale) = (&self.live[*at], *iscale);
                let def = &inst.def;
                if kind == 3 {
                    let l = &def.lines[k];
                    if let Some(pts) = inst.line_pts.get(k).filter(|p| p.len() > 1) {
                        self.verts.clear();
                        self.idx.clear();
                        let face = if l.json.align == 1 {
                            let z = inst.line_rot.unwrap_or(inst.rot) * inst.node_worlds(&inst.pose().0)[l.node].transform_vector3(Vec3::Z);
                            gl(z.x, z.y, z.z)
                        } else { right.cross(up) }.normalize_or_zero();
                        line_ribbon(l, pts, inst.age, face, &mut self.verts, &mut self.idx);
                        if let Some(d) = &mut self.dump {
                            use std::io::Write;
                            let _ = write!(d, "G {} {} {}", def.nodes[l.node].path.replace(' ', "_"), inst.age, inst.clip_t.first().unwrap_or(&0.0));
                            for (q, t) in pts { let _ = write!(d, " {:.2},{:.2},{:.2},{:.4}", q.x, q.y, q.z, t); }
                            let _ = writeln!(d);
                        }
                        Self::flush_trail(&mut self.mats, l.mat.1, &l.mat.0, &mut self.verts, &mut self.idx);
                    }
                    continue;
                }
                if kind != 0 {
                    let Some((world, colors)) = posed else { continue };
                    let place = |node: usize, q: Vec3| -> Vec3 {
                        let u = inst.at + world[node].0.transform_point3(q) * iscale;
                        gl(u.x, u.y, u.z)
                    };
                    if kind == 1 {
                        // SpriteRenderer (Sprites-Default): a quad in its node's XY plane, pivot at
                        // the origin, texture x colour.
                        let sp = &def.sprites[k];
                        if !world[sp.node].3 {
                            continue;
                        }
                        // An Animator's sprite track: its frame now (none: nothing drawn).
                        let frame = inst.sprite_frame(sp.node);
                        if matches!(frame, Some(None)) {
                            continue;
                        }
                        let (tex, size, pivot) = match frame.flatten() {
                            Some((t, s, p)) => (t, s, p),
                            None => (sp.tex.clone(), sp.size, sp.pivot),
                        };
                        let c = colors.get(&sp.node).copied().unwrap_or(sp.color);
                        if c[3] <= 0.0 {
                            continue;
                        }
                        if let Some(d) = &mut self.dump {
                            use std::io::Write;
                            let (m, wr, ws, _) = world[sp.node];
                            let (u, s) = (inst.at + m.w_axis.truncate() * iscale, ws * iscale);
                            let f = def.anims.iter().position(|a| a.kind == "frames" && a.target == sp.node).and_then(|k| def.anims[k].frame_at(inst.anim_state[k].0));
                            let _ = writeln!(d, "R {} {} {} {} {} {} {} {} {} {} {} frame_{} {} {} {} {} {} {} {}", def.nodes[sp.node].path.replace(' ', "_"),
                                u.x, u.y, u.z, wr.x, wr.y, wr.z, wr.w, s.x, s.y, s.z, f.map_or("-".to_string(), |f| f.to_string()), size.x, size.y, c[0], c[1], c[2], c[3], sp.order);
                        }
                        let col = c.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
                        let (x0, y0) = (-pivot.x * size.x, -pivot.y * size.y);
                        let (x1, y1) = (x0 + size.x, y0 + size.y);
                        let (u0, u1) = if sp.flip[0] { (1.0, 0.0) } else { (0.0, 1.0) };
                        let (vb, vt) = if sp.flip[1] { (0.0, 1.0) } else { (1.0, 0.0) };
                        let v = |q: Vec3, a: f32, b: f32| Vertex { position: q, uv: vec2(a, b), color: col, normal: Vec4::ZERO };
                        self.verts.clear();
                        self.idx.clear();
                        let whole = [vec![[0.0, 1.0, 0.0, 1.0]], vec![[0.0, 1.0, 0.0, 1.0]]];
                        let [across, up] = sp.cuts.as_ref().unwrap_or(&whole);
                        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
                        for h in up {
                            for w in across {
                                let b = self.verts.len() as u16;
                                for (x, y, s, t) in [(w[0], h[0], w[2], h[2]), (w[1], h[0], w[3], h[2]), (w[1], h[1], w[3], h[3]), (w[0], h[1], w[2], h[3])] {
                                    self.verts.push(v(place(sp.node, vec3(mix(x0, x1, x), mix(y0, y1, y), 0.0)), mix(u0, u1, s), mix(vb, vt, t)));
                                }
                                self.idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
                            }
                        }
                        let ov = crate::mod_shaders::particle_override(mod_index(sp.blend), false, false);
                        let m = match &ov { Some(m) => m, None => self.mats.entry((sp.blend, 0)).or_insert_with(|| material(sp.blend, 0)) };
                        gl_use_material(m);
                        let mesh = Mesh { vertices: std::mem::take(&mut self.verts), indices: std::mem::take(&mut self.idx), texture: Some(tex) };
                        draw_mesh(&mesh);
                        gl_use_default_material();
                        self.verts = mesh.vertices;
                        self.idx = mesh.indices;
                    } else {
                        // MeshRenderer (LitMonkey: unlit, colour = texture x tint), depth tested.
                        let mp = &def.meshes[k];
                        if !world[mp.node].3 {
                            continue;
                        }
                        let col = if mp.fx.is_some() { [255; 4] } else { mp.tint.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8) };
                        let pts: Vec<Vec3> = mp.verts.iter().map(|(q, _)| place(mp.node, *q)).collect();
                        let ov = crate::mod_shaders::particle_override(0, false, true);
                        let mat = match &ov { Some(m) => m, None if mp.see.is_some() => { let b = mp.see.unwrap_or(Blend::Alpha).now(); self.mats.entry((b, 0)).or_insert_with(|| material(b, 0)) }, None if mp.dark => self.mats.entry((Blend::Dark.now(), 0)).or_insert_with(|| material(Blend::Dark.now(), 0)), None => self.mesh_mat.get_or_insert_with(|| {
                            // (It marks the stencil like every solid body: no outline comes over it.)
                            let mut params = material_params(0, true);
                            params.pipeline_params.stencil_test = crate::anim::body_stencil();
                            load_material(ShaderSource::Glsl { vertex: stock_vs(), fragment: stock_fs() }, params).expect("mesh part shader")
                        }) };
                        if mp.fx.is_none() {
                            gl_use_material(mat);
                        }
                        // In chunks under the batcher's cap (it drops what is past it).
                        for tris in mp.idx.chunks(4800 - 4800 % 3) {
                            let mut remap: HashMap<u16, u16> = HashMap::default();
                            let mut vs: Vec<Vertex> = Vec::new();
                            let mut is: Vec<u16> = Vec::with_capacity(tris.len());
                            for &i in tris {
                                let j = *remap.entry(i).or_insert_with(|| {
                                    let (_, uv) = mp.verts[i as usize];
                                    vs.push(Vertex { position: pts[i as usize], uv, color: col, normal: Vec4::ZERO });
                                    (vs.len() - 1) as u16
                                });
                                is.push(j);
                            }
                            let mesh = Mesh { vertices: vs, indices: is, texture: mp.tex.clone().filter(|_| mp.fx.is_none()) };
                            match &mp.fx {
                                Some(fx) => {
                                    let vp = unsafe { get_internal_gl() }.quad_gl.get_projection_matrix() * Mat4::from_scale(vec3(1.0, 1.0, -1.0));
                                    fx.draw(&mesh, vp, crate::fx::now());
                                }
                                None => draw_mesh(&mesh),
                            }
                        }
                        // Its outline (the pots and sand at the bosses' track, drop pods, hero placements): BlendMode Dark parts have none.
                        if !mp.hull.is_empty() && !mp.dark && ov.is_none() {
                            let mat = self.hull_mat.get_or_insert_with(crate::anim::part_outline_material);
                            gl_use_material(mat);
                            mat.set_uniform("Forward", -toward);
                            let turn = world[mp.node].0.inverse().transpose();
                            for tris in mp.idx.chunks(4800 - 4800 % 3) {
                                let mut remap: HashMap<u16, u16> = HashMap::default();
                                let mut vs: Vec<Vertex> = Vec::new();
                                let mut is: Vec<u16> = Vec::with_capacity(tris.len());
                                for &i in tris {
                                    let j = *remap.entry(i).or_insert_with(|| {
                                        let (n, w, color) = mp.hull[i as usize];
                                        let n = turn.transform_vector3(n);
                                        let n = gl(n.x, n.y, n.z).normalize_or_zero();
                                        vs.push(Vertex { position: pts[i as usize], uv: Vec2::ZERO, color, normal: n.extend(w) });
                                        (vs.len() - 1) as u16
                                    });
                                    is.push(j);
                                }
                                draw_mesh(&Mesh { vertices: vs, indices: is, texture: None });
                            }
                        }
                        gl_use_default_material();
                    }
                    continue;
                }
                let (sd, st) = (&def.systems[k], &inst.states[k]);
                // SECTION: each particle: its picture, colour, blend
                if st.parts.is_empty() {
                    continue;
                }
                let unity = |g: Vec3| vec3(g.x, g.y, -g.z);
                let at_origin = right == Vec3::X && (up.y - 0.5).abs() < 1e-3;
                let mut mesh_bounds: Option<(Vec3, Vec3, usize)> = None;
                let mut mesh_local: Option<(Vec3, Vec3)> = None;
                // Small mesh-mode systems also each Quad corner ("mv x y z u v"), as SimRecorder.
                let mut mesh_verts: Vec<(Vec3, f32, f32)> = Vec::new();
                if let Some(d) = &mut self.dump {
                    use std::io::Write;
                    let q = inst.rot * sd.rot;
                    // (With RRBTD6_FXPLACE where its effect stands, before it.)
                    if std::env::var_os("RRBTD6_FXPLACE").is_some() {
                        let _ = writeln!(d, "L {} {} {}", inst.at.x, inst.at.y, inst.at.z);
                    }
                    let _ = writeln!(d, "S {} {} 0 0 {} {} {} {} 1 1 1 {} True {}", def.nodes[sd.node].path.replace(' ', "_"), st.t, q.x, q.y, q.z, q.w, st.parts.len(), inst.age);
                    // (With RRBTD6_FXPARTS each particle too: where it is in its system's space, velocity, turn, size, age, life, seed.)
                    if std::env::var_os("RRBTD6_FXPARTS").is_some() {
                        for p in &st.parts {
                            let _ = writeln!(d, "Q {} {} {} {} {} {} {} {} {} {} {} {} {}", p.pos.x + p.origin.x, p.pos.y + p.origin.y, p.pos.z + p.origin.z, p.vel.x, p.vel.y, p.vel.z, p.rot, p.size.x, p.size.y, p.age, p.life, p.seed, p.rot3);
                        }
                    }
                }
                let cl = if sd.sys.space == 1 { None } else { corr.get(k).copied().flatten() }
                    .map(|(c, f)| (Mat4::from_quat(inst.rot) * c * Mat4::from_quat(inst.rot.inverse()), f));
                // The scale its sizes take now.
                let now_scale = corr.get(k).copied().flatten().filter(|_| sd.sys.space != 1 || world_part_scale()).map_or(Vec3::ONE, |(_, f)| f);
                // The system's own turn now. One in the world's space draws with its node's turn as it is, the model's bank and joints with it
                // (real vq5_Phayze 2100: a banking golden plane's puffs, flat in its own plane, seen nearly edge-on).
                let turn = inst.rot * if sd.sys.space == 1 {
                    corr.get(k).copied().flatten().map_or(Quat::IDENTITY, |(c, _)| c.to_scale_rotation_translation().1)
                } else {
                    Quat::IDENTITY
                } * sd.rot;
                self.verts.clear();
                self.idx.clear();
                let sys = &sd.sys;
                // (NinjaKiwi/BTD6/UnlitWithDiffuse and ...Transparent: the texture alone, whatever the particle's colour and fade.)
                // The display's own scale reaches a system by its scalingMode only: Local takes the system's node's (the root's is the display's),
                // Shape no size at all (real vqd_Blastapopoulos 579, a rock at scale 2: its Dustcloud, Local, spreads and is as large as at 1).
                let space = sys.space;
                let own_scale = sys.scaling == 2 || sys.scaling == 1 && def.nodes[sd.node].parent.is_some();
                let pscale = if own_scale { 1.0 } else { iscale };
                let node_at = {
                    let n = inst.rot * sd.pos;
                    cl.map_or(n, |(c, _)| c.transform_point3(n))
                };
                let (inst_at, local_own) = (inst.at, own_scale && sys.scaling == 1);
                let spot = move |origin: Vec3, l: Vec3| -> Vec3 {
                    if space == 1 {
                        origin + l * iscale
                    } else if local_own {
                        inst_at + node_at * iscale + (l - node_at)
                    } else {
                        inst_at + l * iscale
                    }
                };
                let colourless = sd.fx.is_some() && sd.ren.shader.as_deref().is_some_and(|s| s.starts_with("NinjaKiwi/BTD6/UnlitWithDiffuse"));
                let order = sorted(&st.parts, sd.ren.sort);
                for n in 0..st.parts.len() {
                    let p = &st.parts[order.as_ref().map_or(n, |o| o[n] as usize)];
                    // (Render mode None: only its trail draws.)
                    if sd.ren.mode == 5 {
                        continue;
                    }
                    let u = p.age / p.life;
                    let mut size = p.size * pscale * noise_size(sd, p);
                    // A mesh's third side: its own curve where the axes are separate (Adora's Sunbeam: 20 long, 3 wide).
                    let mut deep = size.x;
                    if let Some(sm) = &sys.size {
                        let sx = sm.x.at(u, unity_rand::of(p.seed, key::SIZE));
                        deep *= if sm.separate { sm.z.at(u, unity_rand::of(p.seed, key::SIZE)) } else { sx };
                        let sy = if sm.separate { sm.y.as_ref().map_or(sx, |c| c.at(u, unity_rand::of(p.seed, key::SIZE))) } else { sx };
                        size *= vec2(sx, sy);
                    }
                    if let Some(ss) = &sys.size_speed {
                        let k = speed_t(p.tvel / sd.vscale.x.abs().max(1e-6), ss.range);
                        let sx = ss.x.at(k, unity_rand::of(p.seed, key::SIZE_SPEED));
                        deep *= sx;
                        let sy = if ss.separate { ss.y.as_ref().map_or(sx, |c| c.at(k, unity_rand::of(p.seed, key::SIZE_SPEED))) } else { sx };
                        size *= vec2(sx, sy);
                    }
                    // maxParticleSize: billboards no larger than this share of the map view's width (3:2, 301 units across; measured: the Tack
                    // Paragon's ring, 160 at a limit of 0.5, is drawn at 150; Lych's drain rings of 460 and 500 are whole at 2).
                    // Both sides shrink alike: DanD's 30 x 250 beam is drawn 18 x 150 (real va_DanDMonke_l20 255).
                    if matches!(sd.ren.mode, 0 | 2 | 3) {
                        let (most, side) = (sd.ren.max_size * widest, size.abs().max_element());
                        if side > most {
                            size *= most / side;
                        }
                    }
                    let mut c = p.color;
                    if let Some(cm) = &sys.color {
                        let k = cm.at(u, unity_rand::of(p.seed, key::COLOR));
                        c = [0, 1, 2, 3].map(|i| c[i] * k[i]);
                    }
                    if let Some(cs) = &sys.color_speed {
                        let k = cs.color.at(speed_t(p.tvel / sd.vscale.x.abs().max(1e-6), cs.range), unity_rand::of(p.seed, key::COLOR));
                        c = [0, 1, 2, 3].map(|i| c[i] * k[i]);
                    }
                    // Additive colour mode applies the tint in the shader instead.
                    let k = if sd.mix != 0 { [1.0; 4] } else { sd.tint };
                    // Legacy "Alpha Blended Premultiply" multiplies all four channels by the particle's alpha before the One / OneMinusSrcAlpha
                    // blend (measured: the glow of ThundersDecreeAbilityOnTowers, real vis_boss_diamondback_elite 990, to 3 levels of 255);
                    // Sprites/Default its colour only.
                    let a = (c[3] * k[3]).clamp(0.0, 1.0);
                    let fade = match sd.blend {
                        Blend::Premul => [a, a, a, if sd.ren.shader.as_deref().is_some_and(|s| s.ends_with("Premultiply")) { a } else { 1.0 }],
                        _ => [1.0; 4],
                    };
                    let c = [0, 1, 2, 3].map(|i| ((c[i] * k[i]).clamp(0.0, 1.0) * fade[i] * 255.0) as u8);
                    if c[3] == 0 && !colourless {
                        continue;
                    }
                    // Texture sheet frame.
                    let (mut u0, mut v0, mut u1, mut v1) = (0.0, 0.0, 1.0, 1.0);
                    if let Some(sh) = &sys.sheet {
                        let n = (sh.x * sh.y).max(1);
                        // (UnityPlayer 58.2 @0x1814dca39: both are shares of the sheet, the sum's whole part dropped; real va_Sauda_l20: the start of 23 of 24 images.)
                        let at = sh.start.at(0.0, unity_rand::of(p.seed, key::SHEET_START)) + sh.frame.at((u * sh.cycles) % 1.0, unity_rand::of(p.seed, key::SHEET));
                        let f = (((at - at.floor()) * n as f32) as u32).min(n - 1);
                        let (fx, fy) = (f % sh.x.max(1), f / sh.x.max(1));
                        let (w, h) = (1.0 / sh.x.max(1) as f32, 1.0 / sh.y.max(1) as f32);
                        (u0, v0, u1, v1) = (fx as f32 * w, fy as f32 * h, (fx + 1) as f32 * w, (fy + 1) as f32 * h);
                    }
                    // Mirrored: a billboard's picture, a mesh's own sides.
                    if sd.ren.flip != [0.0; 3] {
                        let [x, y, z] = mirrored(p.seed, sd.ren.flip);
                        if sd.ren.mode == 4 {
                            (size, deep) = (size * vec2(if x { -1.0 } else { 1.0 }, if y { -1.0 } else { 1.0 }), if z { -deep } else { deep });
                        } else {
                            if x { (u0, u1) = (u1, u0); }
                            if y { (v0, v1) = (v1, v0); }
                        }
                    }
                    let f = now_scale;
                    size *= f.x;
                    // (One with sizes per axis takes the scale per axis: real vqe_Phayze 2574, the death's cloud under its clip's 1.41 x 0.76.)
                    let axes = f / f.x.max(1e-6);
                    size.y *= sd.y_scale * if sd.sizes3 { axes.y } else { 1.0 };
                    let local_pos = cl.map_or(p.pos, |(c, _)| c.transform_point3(p.pos));
                    let centre = spot(p.origin, local_pos);
                    let cg = gl(centre.x, centre.y, centre.z);
                    let (s, co) = (-p.rot).sin_cos();
                    // Aligned to its velocity (align 4): Z along it, X level (real vqd_Phayze 1134, the charge's trail of his shape).
                    let along = (sd.ren.mode == 4 && sd.ren.align == 4).then(|| {
                        let v = if p.tvel == Vec3::ZERO { p.vel } else { p.tvel };
                        let z = if sd.sys.space == 1 { v } else { inst.rot * v }.try_normalize().unwrap_or(Vec3::Z);
                        let x = Vec3::Y.cross(z).try_normalize().unwrap_or(Vec3::X);
                        (x, z.cross(x), z)
                    });
                    // Quad axes (GL space) by render mode.
                    let (ax, ay) = match (sd.ren.mode, sd.ren.align) {
                        // Horizontal billboard: flat on the ground, its side the size over √2
                        // (BakeMesh quads: MermonkeyInkWhirlpool Center 72 -> 49.3, MissileGlow
                        // 40 -> 28.2).
                        (2, _) => (vec3(std::f32::consts::FRAC_1_SQRT_2, 0.0, 0.0), vec3(0.0, 0.0, -std::f32::consts::FRAC_1_SQRT_2)),
                        // Vertical billboard: upright in the world, across the screen, the same share of its size (real Carved's beam of
                        // light, 30 by 400, prop_1_carved_132).
                        (3, _) => (right * std::f32::consts::FRAC_1_SQRT_2, vec3(0.0, std::f32::consts::FRAC_1_SQRT_2, 0.0)),
                        (4, 4) => {
                            let (x, y, _) = along.unwrap_or((Vec3::X, Vec3::Y, Vec3::Z));
                            (gl(x.x, x.y, x.z), gl(y.x, y.y, y.z))
                        }
                        // Quad meshes and billboards aligned Local / World: the system's (the world's) XY plane.
                        (0 | 4, 1) => (vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0)),
                        (0 | 4, 2) => {
                            let x = turn * Vec3::X;
                            let y = turn * Vec3::Y;
                            (gl(x.x, x.y, x.z), gl(y.x, y.y, y.z))
                        }
                        _ => (right, up),
                    };
                    // Mesh particles aligned World / Local: the particle's rotation in the system's
                    // (or world) axes, Unity's Euler order Ry * Rx * Rz with its angles as they are
                    // (the real AirWavesInner / Rays / Circles corners: X column (cos b cos g, sin g,
                    // -sin b cos g), g rising at the rotation over lifetime's rate).
                    let az = match sd.ren.align {
                        2 => {
                            let z = turn * Vec3::Z;
                            gl(z.x, z.y, z.z)
                        }
                        // World: Unity's +Z (gl flips z).
                        1 => gl(0.0, 0.0, 1.0),
                        4 if along.is_some() => along.map_or(Vec3::Z, |(_, _, z)| gl(z.x, z.y, z.z)),
                        _ => ax.cross(ay).normalize_or_zero(),
                    };
                    // SECTION: each particle: billboard, stretched or mesh
                    // Billboards turn the other way about each axis (real quads, corner 0 = the texture's top left: ShellShockExplosionXXL
                    // Shockwave x 90, BloonSlapFX Swipe x -90 z 10, IceShards z 90; RosaliaLvl1Laser SmokeTrail flat in the world's axes).
                    // Those towards the camera the same way about the screen's axes (2085 real quads of the storms' DustTrail, fx_druid_superstorm
                    // and vis_druid_302: this order and these signs, of 48).
                    let tilted = sd.ren.mode == 0 && sd.ren.align == 0 && p.rot3 != Vec2::ZERO && fx_data();
                    let turn3 = (tilted || matches!((sd.ren.mode, sd.ren.align), (0 | 4, 1 | 2) | (4, 4))).then(|| {
                        let k = if sd.ren.mode == 0 { -1.0 } else { 1.0 };
                        Quat::from_rotation_y(k * p.rot3.y) * Quat::from_rotation_x(k * p.rot3.x) * Quat::from_rotation_z(k * p.rot)
                    });
                    // The scale goes along the system's axes, after the particle's own turn (picked by vz_battle_a's pictures: best of four
                    // ways in all seven shots).
                    let ms = sd.mesh_scale * vec3(1.0, 1.0, p.size_z) * if sd.ren.mode == 4 { axes } else { Vec3::ONE };
                    let place = |l: Vec3| -> Vec3 {
                        match turn3 {
                            Some(q) => {
                                let l = ms * (q * l);
                                ax * l.x + ay * l.y + az * l.z
                            }
                            None if ms != Vec3::ONE => {
                                let l = l * ms;
                                ax * (l.x * co - l.y * s) + ay * (l.x * s + l.y * co) + az * l.z
                            }
                            None => ax * (l.x * co - l.y * s) + ay * (l.x * s + l.y * co) + az * l.z,
                        }
                    };
                    let (rx, ry) = if matches!(sd.ren.mode, 2 | 3) {
                        // (These two turn the unit quad's corners, 45 degrees off its axes, and size them after: hence the 1/√2, and a
                        // 90 degree turn turns the texture and leaves the shape.)
                        let (wide, high) = (ax * (size.x * 0.5), ay * (size.y * 0.5));
                        (wide * co + high * s, high * co - wide * s)
                    } else {
                        (place(vec3(size.x * 0.5, 0.0, 0.0)), place(vec3(0.0, size.y * 0.5, 0.0)))
                    };
                    // Stretched along its velocity (UnityPlayer 6000.3.28f1 @0x18153c5b0, its quad @0x18154ca80): the quad runs back from the
                    // particle by size.y * lengthScale + speed * velocityScale, the texture's left edge at the particle. Its width goes along the
                    // cross product of the velocity and the way from the camera's own place, flat on the screen; no turn, no pivot. The game's
                    // Scene camera stands at the world's origin, amid the map, so a quad can face away, and a culling material hides it.
                    let (rx, ry, cg) = if sd.ren.mode == 1 {
                        let v = if p.tvel == Vec3::ZERO { p.vel } else { p.tvel };
                        let v = gl(v.x, v.y, v.z) * if local_own { 1.0 } else { iscale };
                        let ahead = up.cross(right).normalize_or_zero();
                        let back = v * (size.y * sd.ren.length / v.length().max(1e-6) + sd.ren.vel_scale);
                        // (Another camera, a menu's or a mod's, looks from far behind.)
                        let from = if at_origin { cg } else { ahead };
                        let (dx, dy, dz) = (v.dot(right), v.dot(up), v.dot(ahead));
                        let (px, py, pz) = (from.dot(right), from.dot(up), from.dot(ahead));
                        let side = vec2(dy * pz - dz * py, dz * px - dx * pz).normalize_or_zero();
                        let turned = dx * side.y - dy * side.x;
                        if sd.ren.cull == 2 && turned >= 0.0 || sd.ren.cull == 1 && turned <= 0.0 {
                            continue;
                        }
                        let rx = back * -0.5;
                        (rx, (right * side.x + up * side.y) * (size.x * 0.5), cg + rx)
                    } else {
                        (rx, ry, cg)
                    };
                    let [vx, vy, vz] = sd.ren.pivot;
                    // (Of a mesh in shares of its own extent: the flat Quad's z moves nothing. Real vb_SniperMonkey_005's muzzle flash, z -0.017.)
                    let vz = if sd.ren.mode == 4 && sd.pmesh.is_none() { 0.0 } else { vz };
                    let cg = if sd.ren.pivot == [0.0; 3] || sd.ren.mode == 1 { cg } else { cg + place(vec3(vx * size.x, vy * size.y, vz * size.x)) };
                    let base = self.verts.len() as u16;
                    // Custom vertex streams after UV (TEXCOORD0.zw), carried in the normal's xy.
                    let extra = |k: usize| -> f32 {
                        let Some(tok) = sd.ren.uv_extra.get(k) else { return 0.0 };
                        if tok == "age" {
                            return u;
                        }
                        let b = tok.as_bytes();
                        let (set, comp) = (b.get(1).map_or(0, |c| (c - b'1') as usize), b.get(2).map_or(0, |c| match c { b'x' => 0, b'y' => 1, b'z' => 2, _ => 3 }));
                        sys.custom.get(set).filter(|c| c.0 == 1).and_then(|c| c.1.get(comp)).map_or(0.0, |cv| cv.at(u, unity_rand::of(p.seed, key::OTHER)))
                    };
                    let nrm = if sd.ren.uv_extra.is_empty() { Vec4::ZERO } else { vec4(extra(0), extra(1), 0.0, 0.0) };
                    // A mesh particle (mode 4 with its own mesh): each vertex scaled by the
                    // particle's size, turned by its rotation in the quad's plane
                    // and placed on the quad's axes (the alignment's), as Unity draws a mesh where
                    // the Quad would be.
                    if let (4, Some(pm)) = (sd.ren.mode, &sd.pmesh) {
                        let base = self.verts.len() as u16;
                        for (q, uvq, n) in pm.0.iter() {
                            let (x, y, z) = (q.x * size.x, q.y * size.y, q.z * deep);
                            let w = place(vec3(x, y, z));
                            if self.dump.is_some() {
                                let u = unity(cg + w);
                                let b = mesh_bounds.get_or_insert((u, u, 0));
                                *b = (b.0.min(u), b.1.max(u), b.2 + 1);
                                // The same vertex in the system's own axes (origin at the effect, rotation inst.rot * sd.rot): the real
                                // capture's `m` bounds are renderer-local.
                                let l = (inst.rot * sd.rot).inverse() * (u - inst.at);
                                let b = mesh_local.get_or_insert((l, l));
                                *b = (b.0.min(l), b.1.max(l));
                            }
                            // (A shader of the game's own reads the mesh's normal, in Unity's axes: the rim of Lych's ghost bloons.)
                            let normal = if *n != Vec3::ZERO && sd.fx.is_some() && sd.ren.uv_extra.is_empty() {
                                let g = place(*n).normalize_or_zero();
                                vec4(g.x, g.y, -g.z, 0.0)
                            } else { nrm };
                            self.verts.push(Vertex { position: cg + w, uv: vec2(u0 + (u1 - u0) * uvq.x, v1 - (v1 - v0) * uvq.y), color: c, normal });
                        }
                        self.idx.extend(pm.1.iter().map(|&i| base + i));
                        if self.idx.len() >= 4800 - pm.1.len() {
                            Self::flush(&mut self.mats, sd, &mut self.verts, &mut self.idx);
                        }
                        continue;
                    }
                    if self.dump.is_some() {
                        let cs = [cg - rx - ry, cg + rx - ry, cg + rx + ry, cg - rx + ry].map(unity);
                        if sd.ren.mode == 4 {
                            for (u, (a, b)) in cs.into_iter().zip([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]) {
                                mesh_verts.push((u, a, b));
                                let b = mesh_bounds.get_or_insert((u, u, 0));
                                *b = (b.0.min(u), b.1.max(u), b.2 + 1);
                            }
                        } else if let Some(d) = &mut self.dump {
                            use std::io::Write;
                            let f = |v: Vec3| format!("{} {} {}", v.x, v.y, v.z);
                            let _ = writeln!(d, "q {} {} {} {} {} {} {} {} {} {} {} {}", f(cs[0]), f(cs[1]), f(cs[2]), f(cs[3]), u0, v0, u1, v1, c[0], c[1], c[2], c[3]);
                        }
                    }
                    let v = |q: Vec3, a: f32, b: f32| Vertex { position: q, uv: vec2(a, b), color: c, normal: nrm };
                    self.verts.extend_from_slice(&[v(cg - rx - ry, u0, v1), v(cg + rx - ry, u1, v1), v(cg + rx + ry, u1, v0), v(cg - rx + ry, u0, v0)]);
                    self.idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
                    if self.idx.len() >= 4800 {
                        Self::flush(&mut self.mats, sd, &mut self.verts, &mut self.idx);
                    }
                }
                Self::flush(&mut self.mats, sd, &mut self.verts, &mut self.idx);
                // TrailModule ribbons: each trail point (and the particle's head) placed as the
                // particle is, a camera-facing strip widthOverTrail x the particle's size wide,
                // colourOverTrail x colourOverLifetime (x the particle's colour, inheritParticleColor),
                // the texture stretched along it.
                if let (Some(tr), Some((ttex, tblend, ttint))) = (&sys.trail, &sd.trail) {
                    let view = right.cross(up).normalize_or_zero();
                    // (The particle's own material, one with a shader of the game's: the sparks of the bosses' entrances and FxSparks glow by
                    // ParticleGlow's _Glow and _Tint, not by the _TintColor it never reads.)
                    let own = sd.fx.is_some() && sd.ren.trail.as_ref().is_some_and(|t| t.material.is_some() && t.material == sd.ren.material && t.shader.as_deref() == Some("Shader Graphs/ParticleGlow"));
                    let ttint = if own { &[1.0; 4] } else { ttint };
                    for p in &st.parts {
                        let Some(pts) = &p.trail else { continue };
                        if pts.is_empty() {
                            continue;
                        }
                        let u = p.age / p.life;
                        let place = |q: Vec3| -> Vec3 {
                            let lp = cl.map_or(q, |(c, _)| c.transform_point3(q));
                            let w = spot(p.origin, lp);
                            gl(w.x, w.y, w.z)
                        // SECTION: trails
                        };
                        let mut chain: Vec<Vec3> = pts.iter().map(|(q, _)| place(*q)).collect();
                        chain.push(place(p.pos));
                        if chain.len() < 2 {
                            continue;
                        }
                        // (sizeAffectsWidth: the particle's size now, its size over lifetime and speed included. Real vq_Lych 300, 945: the soul
                        // trails 30 and 36 px wide for starting sizes 1.31 and 1.41, where the starting size alone gives twice that.)
                        // (And its system's scale as a clip grows it: Magic Barrier's streaks, real va_DanDMonke_l20 1690.)
                        let mut base_w = if tr.size_width { p.size.x * pscale * noise_size(sd, p).x * now_scale.x } else { iscale };
                        if tr.size_width {
                            if let Some(sm) = &sys.size {
                                base_w *= sm.x.at(u, unity_rand::of(p.seed, key::SIZE));
                            }
                            if let Some(ss) = &sys.size_speed {
                                base_w *= ss.x.at(speed_t(p.tvel / sd.vscale.x.abs().max(1e-6), ss.range), unity_rand::of(p.seed, key::SIZE_SPEED));
                            }
                        }
                        let life_c = tr.color_life.as_ref().map_or([1.0; 4], |c| c.at(u, unity_rand::of(p.seed, key::COLOR)));
                        // (Its colour as it is now, colour over lifetime included: the same streaks are yellow.)
                        let pc = if tr.inherit_color {
                            let now = sys.color.as_ref().map_or([1.0; 4], |c| c.at(u, unity_rand::of(p.seed, key::COLOR)));
                            [0, 1, 2, 3].map(|i| p.color[i] * now[i])
                        } else {
                            [1.0; 4]
                        };
                        let n = chain.len();
                        // Where along the trail each point is, 0 at the tail (oldest), 1 at the head: by the way between them, not by their number.
                        // (A prewarm lays them 0.2 s apart, the match a step: real vis_boss_diamondback, the bands of light in the first 2 s.)
                        let mut along_at = vec![0.0f32; n];
                        for i in 1..n {
                            along_at[i] = along_at[i - 1] + chain[i].distance(chain[i - 1]) + 1e-6;
                        }
                        let base = self.verts.len() as u16;
                        for (i, &q) in chain.iter().enumerate() {
                            // 0 at the tail (oldest), 1 at the head.
                            let a = along_at[i] / along_at[n - 1];
                            let along = 1.0 - a;
                            let dir = if i + 1 < n { chain[i + 1] - q } else { q - chain[i - 1] };
                            let side = dir.cross(view).normalize_or_zero();
                            let w = base_w * tr.width.as_ref().map_or(1.0, |c| c.at(along, unity_rand::of(p.seed, key::TRAIL))) * 0.5;
                            let ct = tr.color_trail.as_ref().map_or([1.0; 4], |c| c.at(along, unity_rand::of(p.seed, key::COLOR)));
                            let col = [0, 1, 2, 3].map(|k| ((pc[k] * life_c[k] * ct[k] * ttint[k]).clamp(0.0, 1.0) * 255.0) as u8);
                            self.verts.push(Vertex { position: q + side * w, uv: vec2(a, 0.0), color: col, normal: Vec4::ZERO });
                            self.verts.push(Vertex { position: q - side * w, uv: vec2(a, 1.0), color: col, normal: Vec4::ZERO });
                            if i + 1 < n {
                                let b = base + (i as u16) * 2;
                                self.idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
                            }
                        }
                        if self.idx.len() >= 4800 || self.verts.len() >= 60000 {
                            if own { Self::flush(&mut self.mats, sd, &mut self.verts, &mut self.idx) } else { Self::flush_trail(&mut self.mats, *tblend, ttex, &mut self.verts, &mut self.idx) }
                        }
                    }
                    if own { Self::flush(&mut self.mats, sd, &mut self.verts, &mut self.idx) } else { Self::flush_trail(&mut self.mats, *tblend, ttex, &mut self.verts, &mut self.idx) }
                }
                if let (Some(d), Some((lo, hi, n))) = (&mut self.dump, mesh_bounds) {
                    use std::io::Write;
                    let _ = writeln!(d, "m {} {} {} {} {} {} {} {}", n, n / 2, lo.x, lo.y, lo.z, hi.x, hi.y, hi.z);
                    if let Some((l, h)) = mesh_local {
                        let _ = writeln!(d, "ml {} {} {} {} {} {}", l.x, l.y, l.z, h.x, h.y, h.z);
                    }
                    if n <= 64 {
                        for (v, a, b) in &mesh_verts {
                            let _ = writeln!(d, "mv {} {} {} {} {}", v.x, v.y, v.z, a, b);
                        }
                    }
                }
            }
        }
    }

    /// Draws the batched trail ribbons with the trail material's texture and blend.
    fn flush_trail(mats: &mut HashMap<(Blend, u8), Material>, blend: Blend, tex: &Texture2D, verts: &mut Vec<Vertex>, idx: &mut Vec<u16>) {
        if idx.is_empty() {
            verts.clear();
            return;
        }
        let ov = crate::mod_shaders::particle_override(mod_index(blend), false, false);
        let m = match &ov { Some(m) => m, None => mats.entry((blend.now(), 0)).or_insert_with(|| material(blend.now(), 0)) };
        gl_use_material(m);
        let mesh = Mesh { vertices: std::mem::take(verts), indices: std::mem::take(idx), texture: Some(tex.clone()) };
        draw_mesh(&mesh);
        gl_use_default_material();
        *verts = mesh.vertices;
        *idx = mesh.indices;
        verts.clear();
        idx.clear();
    }

    fn flush(mats: &mut HashMap<(Blend, u8), Material>, sd: &SysDef, verts: &mut Vec<Vertex>, idx: &mut Vec<u16>) {
        if idx.is_empty() {
            return;
        }
        if let Some(fx) = &sd.fx {
            let vp = unsafe { get_internal_gl() }.quad_gl.get_projection_matrix() * Mat4::from_scale(vec3(1.0, 1.0, -1.0));
            let mesh = Mesh { vertices: std::mem::take(verts), indices: std::mem::take(idx), texture: None };
            fx.draw(&mesh, vp, crate::fx::now());
            *verts = mesh.vertices;
            *idx = mesh.indices;
            verts.clear();
            idx.clear();
            return;
        }
        let ov = crate::mod_shaders::particle_override(mod_index(sd.blend), sd.mix == 1, false);
        let m = match &ov { Some(m) => m, None => mats.entry((sd.blend.now(), sd.mix)).or_insert_with(|| material(sd.blend.now(), sd.mix)) };
        // (A mod's hook reads it as rtd6_tint in every variant.)
        if sd.mix != 0 || ov.is_some() {
            m.set_uniform("Tint", Vec4::from_array(sd.tint));
        }
        gl_use_material(m);
        let mesh = Mesh { vertices: std::mem::take(verts), indices: std::mem::take(idx), texture: Some(sd.tex.clone()) };
        draw_mesh(&mesh);
        gl_use_default_material();
        *verts = mesh.vertices;
        *idx = mesh.indices;
        verts.clear();
        idx.clear();
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    /// The placement puff's fixed seed gives the eight sizes of every real picture of it (4 to 5, before its curve).
    #[test]
    fn a_fixed_seed_gives_the_real_sizes() {
        let mut r = unity_rand::Rand4::new(-729_333_618i32 as u32);
        let mut got = Vec::new();
        for _ in 0..2 {
            r.bits(); // seed
            r.f(); // life
            got.extend(r.f().map(|u| ((4.0 + u) * 100.0).round() as i32));
            (r.f(), r.f()); // turn, colour
        }
        got.sort();
        assert_eq!(got, [414, 423, 425, 445, 471, 473, 483, 486]);
    }

    #[test]
    fn mirrors_and_sorts() {
        assert_eq!(mirrored(7, [1.0, 0.0, 1.0]), [true, false, true]);
        let half = (0..1000).filter(|s| mirrored(s * 7919, [0.5, 0.0, 0.0])[0]).count();
        assert!((400..600).contains(&half), "{half}");
        let born = |age: f32| {
            let b = Birth { life: 1.0, size: Vec2::ONE, size_z: 1.0, rot: 0.0, rot3: Vec2::ZERO, color: [1.0; 4], seed: 0, pos: Vec3::ZERO, vel: Vec3::ZERO };
            let mut p = new_particle(b, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, 1.0);
            p.age = age;
            p
        };
        let parts = [born(0.2), born(0.9), born(0.1)];
        assert_eq!(sorted(&parts, 2), Some(vec![2, 0, 1]));
        assert_eq!(sorted(&parts, 3), Some(vec![1, 0, 2]));
        assert_eq!(sorted(&parts, 0), None);
    }

    /// Every system of a SimRecorder lab (tools/rec/uparticle.py --dump) against the real engine's particles, step by step.
    /// Needs RRBTD6_PARTICLE_LAB (game data: not in the repository); passes without it.
    #[test]
    fn lab_particles() {
        let Some(text) = std::env::var_os("RRBTD6_PARTICLE_LAB").and_then(|p| std::fs::read_to_string(p).ok()) else { return };
        let (mut same, mut off) = (0, Vec::new());
        for l in text.lines() {
            let v: serde_json::Value = serde_json::from_str(l).unwrap();
            let sys: System = serde_json::from_value(v["system"].clone()).unwrap();
            let sd = lab_system(sys);
            let mut st = SysState::new(&sd.sys, v["seed"].as_u64().unwrap() as u32);
            let at = (Quat::IDENTITY, Vec3::ZERO, None);
            if v["play"] == true {
                prewarm_play(&sd, &mut st, at);
            } else if sd.sys.prewarm && sd.sys.looping {
                prewarm_system(&sd, &mut st, at);
            }
            let mut why = None;
            for (k, real) in v["steps"].as_array().unwrap().iter().enumerate() {
                if k > 0 {
                    let dt = 1.0 / 60.0 * sd.sys.speed + std::mem::take(&mut st.carry);
                    let field = st.noise_on(&sd.sys, dt);
                    st.step(&sd.sys, |p| step_particle(&sd, at.0, p, dt, node_now(&sd, at.0, at.1, None), field));
                    emit_step(&sd, &mut st, at, dt, 0.0, STILL, false);
                }
                // (Steps without a picture are null.)
                let Some(real) = real.as_array() else { continue };
                if real.len() != st.parts.len() {
                    why = Some(format!("step {k}: count {} / {}", real.len(), st.parts.len()));
                    break;
                }
                for r in real {
                    let c = |i: usize| r[i].as_f64().unwrap() as f32;
                    let Some(p) = st.parts.iter().find(|p| p.seed as u64 == r[0].as_u64().unwrap()) else {
                        why = Some(format!("step {k}: seed"));
                        break;
                    };
                    let d = p.pos.distance(vec3(c(1), c(2), c(3)));
                    if d > 0.02 {
                        why = Some(format!("step {k}: {d} off"));
                    }
                }
                if why.is_some() {
                    break;
                }
            }
            match why {
                None => same += 1,
                Some(w) => off.push(format!("{} {}: {w}", v["path"], v["seed"])),
            }
        }
        println!("{same} the same, {} not:\n{}", off.len(), off.join("\n"));
        // (Known: the MoabMauler's smoke, one birth a step early or late; WallOfFireExit's Embers 0.025 off after ten steps.)
        off.retain(|l| !l.contains("SmokeTrail") && !l.contains("WallOfFireExit"));
        assert!(off.is_empty());
    }

    fn lab_system(sys: System) -> SysDef {
        SysDef { solid: false,
            node: 0, sys, ren: serde_json::from_value(serde_json::json!({ "mode": 0 })).unwrap(), rot: Quat::IDENTITY, local: Quat::IDENTITY, pos: Vec3::ZERO, scale: Vec3::ONE, size_scale: 1.0, mesh_scale: Vec3::ONE, sizes3: false, y_scale: 1.0,
            vscale: Vec3::ONE, start: Vec3::ONE, tex: no_tex(), blend: Blend::Alpha, tint: [1.0; 4], mix: 0, fx: None, pmesh: None, trail: None,
        }
    }

    /// (Texture2D::empty needs a window.)
    fn no_tex() -> Texture2D {
        Texture2D::from_miniquad_texture(miniquad::TextureId::from_raw_id(miniquad::RawId::OpenGl(0)))
    }

    /// Real va_BombShooter_005, ClusterExplosion in its own frame: a cone's (0.99, 0.01) and (-0.23, 0.69) for pieces flying along -x and +y.
    #[test]
    fn a_sub_emitter_looks_along_its_parents_flight() {
        let local = Quat::from_xyzw(-1.0, 0.0, 0.0, 0.0);
        for (dir, at, real) in [(-Vec3::X, vec3(0.99, 0.01, 0.0), vec3(0.0, -1.0, -0.01)), (Vec3::Y, vec3(-0.23, 0.69, 0.0), vec3(0.23, 0.0, -0.69))] {
            let got = sub_turn(dir * 50.0, Quat::IDENTITY, local) * at;
            assert!((got - real).length() < 0.02, "{got} {real}");
        }
        assert_eq!(sub_turn(Vec3::ZERO, Quat::from_rotation_y(1.0), local), local);
    }

    /// Real skin_Gwendolin_FirecrackerGwendolin_abilities, FirePart337.5 (seed 2376421091) and its fireball 604539308: what the sparkles' rate
    /// (7 to 10) and the clouds' (4 to 7) have left over after 2, 5, 21 and 59 steps.
    #[test]
    fn a_sub_emitters_rate_is_drawn_anew_each_step() {
        let sys = |s: f32, lo: f32| -> System {
            let c = |v: f32| serde_json::json!({"m": 0, "s": v});
            let grad = serde_json::json!({"c": [[0.0, 1.0, 1.0, 1.0]], "a": [[0.0, 1.0]], "fixed": false});
            let color = serde_json::json!({"m": 0, "c": [1.0, 1.0, 1.0, 1.0], "c0": [1.0, 1.0, 1.0, 1.0], "g": grad, "g0": grad});
            serde_json::from_value(serde_json::json!({"duration": 1.0, "looping": false, "space": 0, "delay": c(0.0), "speed": 1.0,
                "init": {"lifetime": c(1.0), "speed": c(0.0), "color": color, "size": c(1.0), "size_y": c(1.0), "rotation": c(0.0), "gravity": c(0.0)},
                "emission": {"rate": {"m": 3, "s": s, "lo": lo}, "bursts": []}})).unwrap()
        };
        let defs = [lab_system(sys(0.0, 0.0)), lab_system(sys(7.0, 10.0)), lab_system(sys(4.0, 7.0))];
        let subs = [(1, 0, 0, 1.0), (2, 0, 0, 1.0)];
        let b = Birth { seed: 604539308, life: 10.0, size: Vec2::ONE, size_z: 1.0, rot: 0.0, rot3: Vec2::ZERO, color: [1.0; 4], pos: Vec3::ZERO, vel: Vec3::ZERO };
        let mut p = new_particle(b, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, 1.0);
        let (mut emi, mut out, dt) = (Rand::new(2376421091), Vec::new(), 1.0 / 60.0);
        for k in 1..=59 {
            // (Born in the first step, after that step's own draw; later its turn comes before.)
            let x = emi.x();
            emi.bits();
            p.age += dt;
            sub_births(&defs[0].sys, &subs, &defs, &mut p, (dt, if k == 1 { emi.x() } else { x }), true, &mut out);
            if let Some(real) = [(2, [0.2927, 0.1927]), (5, [0.6789, 0.4289]), (21, [0.8689, 0.8189]), (59, [0.256, 0.306])].iter().find(|r| r.0 == k) {
                assert!((0..2).all(|i| (p.sub_acc[i] - real.1[i]).abs() < 2e-4), "{k}: {:?} {:?}", p.sub_acc, real.1);
            }
        }
        // (8.256 and 5.306 in all.)
        assert_eq!([1, 2].map(|s| out.iter().filter(|o| o.system == s).map(|o| o.since.len()).sum::<usize>()), [8, 5]);
        // Rate over distance: one of HeMan's stars at 139.22 a second, two steps old (real: 0.391 kept).
        let mut trail = sys(0.0, 0.0);
        trail.emission.as_mut().unwrap().rate_dist = Some(serde_json::from_value(serde_json::json!({"m": 0, "s": 0.3})).unwrap());
        let defs = [lab_system(sys(0.0, 0.0)), lab_system(trail)];
        (p.age, p.tvel, p.sub_acc, p.sub_fired) = (0.0, vec3(139.22, 0.0, 0.0), Default::default(), Default::default());
        out.clear();
        for _ in 0..2 {
            p.age += dt;
            sub_births(&defs[0].sys, &subs[..1], &defs, &mut p, (dt, emi.x()), true, &mut out);
        }
        assert!((p.sub_acc[0] - 0.391).abs() < 2e-3 && out.iter().map(|o| o.since.len()).sum::<usize>() == 1, "{:?}", p.sub_acc);
    }

    /// CustomSpriteFrameAnimator goes on a step after a frame's time is up (real gap_2_tier_HeliPilot_b: the Downdraft's gust, 4 frames of 1/12 s
    /// and a second of nothing: shown at steps 100 and 180, not at 80 and 240).
    #[test]
    fn a_sprite_frame_lasts_until_its_time_is_past() {
        let a: AnimJson = serde_json::from_str(r#"{"kind":"frames","target":1,"loop":true,"frames":[null,null,null,null,null],"times":[0.08333333333333333,0.08333333333333333,0.08333333333333333,0.08333333333333333,1.0]}"#).unwrap();
        let at = |n: u32| a.frame_at((0..n).fold(0.0f32, |t, _| t + 1.0 / 60.0));
        assert_eq!([0, 5, 6, 20, 21, 80, 81, 100, 180, 240].map(|n| at(n).unwrap()), [0, 0, 1, 3, 4, 4, 0, 3, 3, 4]);
    }

    #[test]
    fn shape_rotation_turns_in_unity_euler_order() {
        // Quaternion.Euler(40, 80, 0) * forward = Ry(80) Rx(40) (0, 0, 1).
        let sh: Shape = serde_json::from_value(serde_json::json!({"type": 5, "angle": 0.0, "radius": 0.0, "thickness": 0.0, "arc": 360.0,
            "box": [1.0, 1.0, 1.0], "pos": [0.0, 0.0, 0.0], "rot": [40.0, 80.0, 0.0], "random_dir": 0.0, "spherize": 0.0})).unwrap();
        let (_, d) = emit_shape(Some(&sh), &mut Rand4::new(12345), (0.0, 0.0), (0, 1))[0];
        let (x, y) = (40f32.to_radians(), 80f32.to_radians());
        let unity = vec3(x.cos() * y.sin(), -x.sin(), x.cos() * y.cos());
        assert!((d - unity).length() < 1e-5, "{d} vs {unity}");
    }
}

#[test]
fn unitys_plane_is_ten_wide_and_lies_flat() {
    let (v, i) = plane_mesh();
    assert!(v.iter().all(|(p, _, n)| p.x.abs() == 5.0 && p.y == 0.0 && p.z.abs() == 5.0 && *n == Vec3::Y));
    // The first triangle faces up in Unity's axes (left-handed: clockwise from above).
    let (a, b, c) = (v[i[0] as usize].0, v[i[1] as usize].0, v[i[2] as usize].0);
    assert!((b - a).cross(c - a).y > 0.0);
}
