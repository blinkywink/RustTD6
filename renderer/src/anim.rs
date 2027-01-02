//! Animated tower models.
//!
//! Data comes from tools/assets/export_animated.py: every Animator clip is
//! baked to per-frame vertex positions + normals (Unity prefab space), so the
//! runtime only interpolates frames.
//!
//! Shading follows the game's shaders (DXBC disassembled with d3dcompiler's
//! D3DDisassemble): the monkey materials (`Shader Graphs/GrayscaleShader`,
//! `NinjaKiwi/BTD6/LitMonkey`) are unlit, colour = texture sample (no mip levels: the game's textures have none) (saturation 1).
//! Outlines are the URP "Tower Outlines" RenderObjects pass (LightMode "Outline", every layer, no
//! override material), which only `NinjaKiwi/SimpleUnlitOutline` has: each vertex moves in the
//! view plane by normalize(viewNormal).xy * 0.7 * vertex colour alpha * `_OutlineColor.a` (white
//! without colours; `_Outline` is read by no pass) and is filled with `_OutlineColor`, stencil-tested
//! so it never covers the model itself (only the silhouette shows). outline.bin has each vertex's
//! width and colour (export_animated.py).

use crate::render3d::gl;
use macroquad::models::Vertex;
use macroquad::prelude::*;
use macroquad::miniquad::{Comparison, CullFace, PipelineParams};
use std::path::Path;

/// The model programs with their mod-shader markers (`mod_shaders`, the `models` target, fragment
/// hooks only); drawn stock as `toon_vs()` / `toon_fs()`, the text without the marker lines.
pub(crate) const TOON_VS: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
varying lowp vec2 uv;
varying lowp vec4 color;
varying mediump vec3 n;
uniform mat4 Model;
uniform mat4 Projection;
// @rtd6-hook decl
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
    n = normal.xyz;
    // @rtd6-hook vertex_out
}"#;

pub(crate) const TOON_FS: &str = r#"#version 100
precision mediump float;
varying lowp vec2 uv;
varying lowp vec4 color;
varying mediump vec3 n;
uniform sampler2D Texture;
// @rtd6-hook decl
void main() {
    gl_FragColor = vec4(texture2D(Texture, uv).rgb * color.rgb, 1.0);
    // @rtd6-hook fragment_color gl_FragColor
}"#;
pub(crate) fn toon_vs() -> &'static str {
    static S: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    S.get_or_init(|| crate::mod_shaders::stock(TOON_VS, crate::mod_shaders::Stage::Vertex))
}
pub(crate) fn toon_fs() -> &'static str {
    static S: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    S.get_or_init(|| crate::mod_shaders::stock(TOON_FS, crate::mod_shaders::Stage::Fragment))
}

/// The body material's pipeline for cull `c` (0 none, 1 front, 2 back; `Shaders`' order), shared
/// with the `models` target's overrides.
pub(crate) fn unlit_params(c: usize) -> MaterialParams {
    body_params(c, true)
}

/// The game's stencil: a body writes 2 where it shows, an outline (ref 1, GreaterEqual) comes only where none does. Without a stencil
/// buffer both tests pass.
fn stencil(func: miniquad::CompareFunc, value: i32, pass_op: miniquad::StencilOp) -> Option<miniquad::StencilState> {
    use miniquad::StencilOp::Keep;
    let face = miniquad::StencilFaceState { fail_op: Keep, depth_fail_op: Keep, pass_op, test_func: func, test_ref: value, test_mask: 0xff, write_mask: 0xff };
    Some(miniquad::StencilState { front: face, back: face })
}

/// The stencil's mark of a tower's separate displays (`PosedMesh::under`), beside the bodies' 2.
pub(crate) const UNDER_MARK: i32 = 0x80;

/// `marks`: whether the body writes the stencil (`PosedMesh::bare` ones don't).
fn body_params(c: usize, marks: bool) -> MaterialParams {
    body_params_marked(c, if marks { 2 } else { 0 })
}

fn body_params_marked(c: usize, mark: i32) -> MaterialParams {
    let cull_face = [CullFace::Nothing, CullFace::Front, CullFace::Back][c.min(2)];
    MaterialParams {
        pipeline_params: PipelineParams {
            depth_test: Comparison::LessOrEqual,
            depth_write: true,
            cull_face,
            stencil_test: if mark != 0 { stencil(miniquad::CompareFunc::Always, mark, miniquad::StencilOp::Replace) } else { None },
            ..Default::default()
        },
        ..Default::default()
    }
}

const OUTLINE_VS: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
uniform vec3 Forward;
void main() {
    // Clip-space xy offset P_diag * n_view.xy (no w) == a view-plane offset of n_view.xy.
    // normal.w carries 0.7 * _Outline (world units).
    vec3 n = normalize(normal.xyz);
    vec3 side = n - dot(n, Forward) * Forward;
    gl_Position = Projection * Model * vec4(position + side * normal.w, 1);
    color = color0 / 255.0;
}"#;

pub(crate) const OUTLINE_FS: &str = r#"#version 100
precision mediump float;
varying lowp vec4 color;
void main() { gl_FragColor = vec4(color.rgb, 1.0); }"#;

/// The blimps' stencil (NinjaKiwi/BTD6/3DMoab*: Ref 3, Comp NotEqual): they draw only where no blimp has left its mark, and `mark` theirs.
pub(crate) fn blimp_stencil(mark: bool) -> miniquad::StencilState {
    stencil(miniquad::CompareFunc::NotEqual, 3, if mark { miniquad::StencilOp::Replace } else { miniquad::StencilOp::Keep }).unwrap()
}

/// The outline of an effect's solid part (particles.rs), drawn after its body: like the game's, only where no body shows.
pub(crate) fn part_outline_material() -> Material {
    load_material(ShaderSource::Glsl { vertex: OUTLINE_VS, fragment: OUTLINE_FS }, MaterialParams {
        pipeline_params: PipelineParams {
            depth_test: Comparison::LessOrEqual,
            depth_write: false,
            stencil_test: stencil(miniquad::CompareFunc::GreaterOrEqual, 1, miniquad::StencilOp::Keep).map(|mut s| {
                (s.front.test_mask, s.back.test_mask) = (!UNDER_MARK as u32 & 0xff, !UNDER_MARK as u32 & 0xff);
                s
            }),
            ..Default::default()
        },
        uniforms: vec![UniformDesc::new("Forward", UniformType::Float3)],
        ..Default::default()
    }).expect("part outline shader")
}

/// A body's stencil mark, for materials made elsewhere.
pub(crate) fn body_stencil() -> Option<miniquad::StencilState> {
    stencil(miniquad::CompareFunc::Always, 2, miniquad::StencilOp::Replace)
}

/// Whether `draw_meshes` writes the outlines' depth too (`Shaders::outline_depth`): only when something could cover them after.
static OUTLINE_DEPTH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn set_outline_depth(on: bool) {
    OUTLINE_DEPTH.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub struct Shaders {
    pub unlit: Material,
    white: [Material; 3],
    /// The bodies that write no stencil.
    bare: [Material; 3],
    /// Per cull, the bodies of `PosedMesh::under`: plain, `white`, `bare`.
    under: [[Material; 3]; 3],
    pub outline: Material,
    /// The outlines' depth alone, a little behind the body, per cull (Nothing, Front, Back): the game's outline writes depth, so
    /// an effect behind the tower (the Inferno Ring's flames) stops at it.
    outline_depth: [Material; 3],
    /// `unlit` / `outline` culling what the game's `Cull Front` / `Cull Back` does (`cull_face`).
    culled: [(Material, Material); 2],
    /// Camera forward (world, normalized); set each frame before drawing.
    pub forward: Vec3,
}

impl Shaders {
    pub fn new() -> Self {
        let white_vs = toon_vs().replace("color = color0 / 255.0;", "color = vec4(1.0);");
        assert!(!white_vs.contains("color0 /"), "TOON_VS sets its colour another way");
        let body = |cull_face, vertex: &str, mark: i32| load_material(
            ShaderSource::Glsl { vertex, fragment: toon_fs() },
            body_params_marked(match cull_face { CullFace::Front => 1, CullFace::Back => 2, _ => 0 }, mark),
        )
        .expect("unlit shader");
        let unlit = |cull_face| body(cull_face, toon_vs(), 2);
        // Drawn before the model without writing depth: the model then covers it, which leaves
        // only the silhouette band (the game's stencil test).
        let depth_vs = OUTLINE_VS.replace("side * normal.w", "side * normal.w + Forward * 0.5");
        let outline = |cull_face, color: bool| load_material(
            ShaderSource::Glsl { vertex: if color { OUTLINE_VS } else { &depth_vs }, fragment: OUTLINE_FS },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: !color,
                    color_write: (color, color, color, color),
                    cull_face,
                    // (The colour is covered by the bodies drawn after it; the depth comes last, so it needs the test: no outline over another
                    // body, and so nothing there that the sun god's glow stops at. Real vqd_Phayze_1395, the golden plane's wing.)
                    // (The colour takes away an `under` display's mark: no shadow comes over the outline.)
                    // (Nor does one come over a blimp, whose mark 3 it can't pass: real vis_boss_diamondback_t5 600, the boss over a ZOMG.)
                    stencil_test: if color { stencil(miniquad::CompareFunc::NotEqual, 3, miniquad::StencilOp::Zero) } else {
                        stencil(miniquad::CompareFunc::GreaterOrEqual, 1, miniquad::StencilOp::Keep).map(|mut s| {
                            (s.front.test_mask, s.back.test_mask) = (!UNDER_MARK as u32 & 0xff, !UNDER_MARK as u32 & 0xff);
                            s
                        })
                    },
                    ..Default::default()
                },
                uniforms: vec![UniformDesc::new("Forward", UniformType::Float3)],
                ..Default::default()
            },
        )
        .expect("outline shader");
        Self {
            unlit: unlit(CullFace::Nothing),
            white: [CullFace::Nothing, CullFace::Front, CullFace::Back].map(|c| body(c, &white_vs, 2)),
            bare: [CullFace::Nothing, CullFace::Front, CullFace::Back].map(|c| body(c, toon_vs(), 0)),
            under: [CullFace::Nothing, CullFace::Front, CullFace::Back]
                .map(|c| [body(c, toon_vs(), UNDER_MARK | 2), body(c, &white_vs, UNDER_MARK | 2), body(c, toon_vs(), UNDER_MARK)]),
            outline: outline(CullFace::Nothing, true),
            outline_depth: [CullFace::Nothing, CullFace::Front, CullFace::Back].map(|c| outline(c, false)),
            culled: [CullFace::Front, CullFace::Back].map(|c| (unlit(c), outline(c, true))),
            forward: vec3(0.0, -1.0, 0.0),
        }
    }

    /// The outlines' depth alone.
    pub(crate) fn outline_depth(&self) -> &Material {
        &self.outline_depth[0]
    }

    /// `for_cull`'s body material for vertices that carry their outline's colour: the body's own is white.
    fn white(&self, cull: CullFace) -> &Material {
        &self.white[match cull { CullFace::Nothing => 0, CullFace::Front => 1, CullFace::Back => 2 }]
    }

    /// The body and outline materials for a part's cull.
    fn for_cull(&self, cull: CullFace) -> (&Material, &Material) {
        match cull {
            CullFace::Front => (&self.culled[0].0, &self.culled[0].1),
            CullFace::Back => (&self.culled[1].0, &self.culled[1].1),
            CullFace::Nothing => (&self.unlit, &self.outline),
        }
    }
}

/// The pipeline cull for a part's meta "cull": its shader's ShaderLab Cull (0 Off, 1 Front,
/// 2 Back; tools/assets/export_model.shader_cull), both passes (body and outline) alike. The
/// exported triangles wind the other way from OpenGL's front faces as drawn here: culling
/// OpenGL's back faces turns the models inside out, culling its front ones gives the game's
/// look (checked on Apex Plasma Master's HandLvl2, whose inverted magenta hull must lose its
/// near side). A part without it (or with passes that differ) is drawn double-sided.
fn cull_face(cull: &serde_json::Value) -> CullFace {
    match cull.as_u64() {
        Some(1) => CullFace::Back,
        Some(2) => CullFace::Front,
        _ => CullFace::Nothing,
    }
}

/// Whether model textures are drawn through mip levels. Off, as in the game: 1,148 of its 1,153 textures
/// have none (export_compressed.py), and levels made from an atlas bleed its neighbouring colours into the
/// model's edges (the Super Monkey's head, its shot). RRBTD6_MODEL_MIPS=1 turns them on to compare.
fn model_mips() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("RRBTD6_MODEL_MIPS").is_ok_and(|v| v == "1"))
}

/// Generates mipmaps and sets trilinear filtering (Unity's default for model textures).
pub fn mipmapped(tex: &Texture2D) {
    if crate::render3d::no_mips() {
        return;
    }
    use macroquad::miniquad::{FilterMode as MqFilter, MipmapFilterMode};
    let ctx = unsafe { get_internal_gl() }.quad_context;
    let id = tex.raw_miniquad_id();
    ctx.texture_generate_mipmaps(id);
    ctx.texture_set_min_filter(id, MqFilter::Linear, MipmapFilterMode::Linear);
    ctx.texture_set_mag_filter(id, MqFilter::Linear);
}

/// Tower.show for "play the placement clip" (game.rs sets it when a tower is placed).
pub const PLACE_CLIP: &str = "@place";
/// Tower.show for "play the upgrade clip" (set on an upgrade or hero level).
pub const UPGRADE_CLIP: &str = "@upgrade";

pub struct Clip {
    pub name: String,
    pub frames: usize,
    pub fps: f32,
    pub looping: bool,
    pub offset: usize,
    pub duration: f32,
    /// MonkeyAnimationController.placementConfigs' clip (meta role "place": Fall, the drop in).
    pub place: bool,
    /// Its other state lists: "attack_idle" (attackIdleConfigs), "idle_variant" (IdleVariants,
    /// picked by `weight`), "upgrade".
    pub role: String,
    pub weight: f32,
    /// Moves nothing: what plays it stays in the pose it had.
    pub empty: bool,
}

/// The idle a model shows (`idle_pose`): the clip, when it started, and whether an attack or a one-off
/// clip played since (`busy`: the idle after it starts anew).
#[derive(Clone, Copy)]
pub struct IdlePick {
    pub clip: usize,
    pub start: f32,
    pub busy: bool,
    pub tiers: [u8; 3],
    /// The clip this one fades from, and since when (`IDLE_FADE`).
    pub from: Option<(usize, f32)>,
    /// How far the idle and the attack-ready idle had run when they were left: a fade goes on from there.
    pub left: [f32; 2],
    pub at: f32,
}

impl IdlePick {
    /// The pick kept for a model of these tiers; another tier's is a new display, which starts anew.
    pub fn of(kept: Option<&IdlePick>, tiers: [u8; 3]) -> IdlePick {
        kept.copied().filter(|p| p.tiers == tiers).unwrap_or(IdlePick { clip: usize::MAX, start: 0.0, busy: false, tiers, from: None, left: [0.0; 2], at: 0.0 })
    }
}

/// MonkeyAnimationController.attackReadyIdleSustain (.ctor: 2.0): seconds AttackIdle plays after
/// an attack.
const ATTACK_IDLE_SUSTAIN: f32 = 2.0;
/// Whether a round runs: only then is AttackIdle picked (VERIFIED-DECOMP SetAttackReadyParam @0x181526180: attackReady is the bridge's
/// round flag, the one PowerButton.RoundDisabled asks; SelectIdleHighQuality @0x181526070 needs it).
pub static ROUND_RUNS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// An idle loop takes a step longer than its clip: the step it ends at is drawn (looped), the next loop goes on from what was left over
/// a step later (real battle_a: Alchemist's 119 steps come every 120, Moab Mauler's 44 every 45; vb_TackShooter_500: 17, 0.5, 0.5, 1.5).
const LOOP_STEP: f32 = 1.0 / 60.0;
/// `Tower::show`'s time when a display is made: it is there a step later, at its clip's first frame (real vb_*_000: placed at 39, the
/// placement clip at 0 at 40, all 19).
pub const NEW_DISPLAY: f32 = -1.0 / 60.0;
/// SetUpHighQualityAnimator (58.2 @0x181871fe0) gives every pair of the idle, the attack-ready idle and the idle variants a
/// fade of 0.2 s; OnPlayableLoop (@0x1818716d0) uses it to and from the attack-ready idle (PlayableAnimator.Play @0x181874d20),
/// and switches at once between the others. (Vertices are mixed, not joints: exact at both ends of the fade.)
const IDLE_FADE: f32 = 0.2;
/// The idle loop's weight in idleSelector (VERIFIED-DECOMP MonkeyAnimationController.Awake
/// @0x181525850: idleSelector.Add(0, the f32 at 0x183e4fc30 = 1.0), then each IdleVariant with its
/// variantWeight, 0.08 for the Dart Monkey's Look / Scratch).
const IDLE_WEIGHT: f32 = 1.0;

/// A draw call's worth of a part: its vertices (empty = all, in order) and indices into them.
type Chunk = (Vec<u16>, std::sync::Arc<[u16]>);
struct Part<T = Texture2D> {
    voff: usize,
    vcount: usize,
    uv: std::sync::Arc<[Vec2]>,
    /// The part's triangles in draw calls macroquad takes whole: one draw is clamped to its
    /// batch capacities (5,000 indices, configured vertex capacity); larger meshes were once silently
    /// dropped (staffs, arms, whole bodies of the larger tiers). Per chunk: the part vertices
    /// it uses (empty = all of them, in order) and its indices into that list.
    chunks: std::sync::Arc<[Chunk]>,
    tex: Option<T>,
    outline: f32,
    outline_color: [u8; 4],
    /// Per-vertex outline (outline.bin): colour and width (material `_Outline` units). Baked
    /// "Flat_" meshes keep it in their vertex colours instead of the material.
    vout: std::sync::Arc<[([u8; 4], f32)]>,
    /// Eyelid mesh: hidden except while blinking (the prefab's DartBlink behaviour
    /// toggles this renderer; it is not meant to be visible all the time).
    blink_only: bool,
    /// Which faces the part's shader culls (`cull_face`).
    cull: CullFace,
    /// Its material writes no stencil (`PosedMesh::bare`).
    bare: bool,
    /// A material drawn with the game's translated shader (meta "shader_file": Apex Plasma
    /// Master's lightning flipbook): the model dir and the part's meta, made into an Fx at upload.
    fx_spec: Option<std::sync::Arc<(std::path::PathBuf, serde_json::Value)>>,
    /// RotateDisplayModel (spin.json, tools/assets/export_spin.py): (rotationsPerSecond,
    /// startingRotation) of a part the game turns in code about the vertical (helicopter rotors,
    /// Etienne's drone fans).
    spin: Option<(f32, f32)>,
    /// CustomRendererToggleAnimator (toggle.json, tools/assets/export_toggle.py): the runway / helipad lights the game
    /// switches off while its curve is below 1.
    toggle: Option<std::sync::Arc<Toggle>>,
    /// Its place in meta.json's "parts" (a boss's rig names its parts by it).
    index: usize,
    /// Switched off by the effect that holds the model (`AnimModel::switch_off`).
    off: bool,
}

impl Part {
    /// Whether it is drawn now: eyelids only in a blink, switched lights only while on.
    fn shown(&self, blink: bool) -> bool {
        let p = self;
        !p.off && (blink || !p.blink_only) && p.toggle.as_ref().is_none_or(|t| t.visible(TOGGLE_CLOCK.with(|c| c.get()).unwrap_or_else(|| f32::from_bits(SPIN_CLOCK.load(std::sync::atomic::Ordering::Relaxed)))))
    }
}

/// A part's on/off curve: `dur` seconds a cycle, keys (time, value, inSlope, outSlope).
pub(crate) struct Toggle {
    dur: f32,
    keys: Vec<[f32; 4]>,
}

impl Toggle {
    /// CustomRendererToggleAnimator.Update (@0x18051c5b0): elapsed = clock / dur, the curve read at Mathf.Repeat(elapsed, 1)
    /// (looping past its last key like Unity's wrap mode 2), on while the value is at least 1.
    fn visible(&self, clock: f32) -> bool {
        let (Some(first), Some(last)) = (self.keys.first(), self.keys.last()) else { return true };
        let mut x = (clock / self.dur.max(1e-6)).rem_euclid(1.0);
        let span = last[0] - first[0];
        if span > 0.0 && (x > last[0] || x < first[0]) {
            x = first[0] + (x - first[0]).rem_euclid(span);
        }
        let i = self.keys.windows(2).position(|w| x >= w[0][0] && x <= w[1][0]).unwrap_or(0);
        let v = match self.keys.get(i..i + 2) {
            Some([a, b]) => {
                let dt = (b[0] - a[0]).max(1e-9);
                let t = (x - a[0]) / dt;
                let (t2, t3) = (t * t, t * t * t);
                (2.0 * t3 - 3.0 * t2 + 1.0) * a[1] + (t3 - 2.0 * t2 + t) * a[3] * dt + (-2.0 * t3 + 3.0 * t2) * b[1] + (t3 - t2) * b[2] * dt
            }
            _ => first[1],
        };
        v >= 1.0
    }
}

/// Game time for spinning parts (`Part::spin`): seconds, at game speed, paused behind menus (the
/// game's Time.deltaTime). Set each frame by main.rs.
static SPIN_CLOCK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

thread_local! {
    /// Seconds since the tower being drawn was placed: the CustomRendererToggleAnimator's elapsed starts when its display is made.
    static TOGGLE_CLOCK: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
}

thread_local! {
    /// Seconds since the display being drawn was made, for its RotateDisplayModel parts (None: the common clock).
    static SPIN_AGE: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
}

pub fn set_spin_age(t: Option<f32>) {
    SPIN_AGE.with(|c| c.set(t));
}

pub fn set_toggle_clock(t: Option<f32>) {
    TOGGLE_CLOCK.with(|c| c.set(t));
}

pub fn set_spin_clock(t: f32) {
    SPIN_CLOCK.store(t.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

/// The prefab's ground shadow (`RadialShadow` SpriteRenderer, MonkeyRadialShadow sprite).
struct Shadow<T = Texture2D> {
    tex: T,
    /// Along the prefab's x and z.
    size: [f32; 2],
    /// x, z and height.
    pos: [f32; 3],
}

pub struct AnimModel {
    /// (A Juggernaut has two: the monkey's round one and the machine's square one.)
    shadow: Vec<Shadow<std::rc::Rc<Texture2D>>>,
    parts: Vec<Part>,
    /// Per part: its translated-shader material (`Part::fx_spec`), drawn by `draw_fx` after the
    /// towers instead of with the unlit shader.
    fx: Vec<Option<std::rc::Rc<crate::fx::Fx>>>,
    clips: Vec<Clip>,
    nverts: usize,
    frames: std::sync::Arc<Frames>,
    attach: Option<std::sync::Arc<Attach>>,
    inner: Option<std::sync::Arc<Inner>>,
    turns: Option<std::sync::Arc<Turns>>,
    /// A boss's rig (boss_look.rs), its materials' textures and shaders, and the pose the next draw shows. Taken by `meshes`.
    pub rig: Option<std::sync::Arc<crate::boss_look::Rig>>,
    rig_tex: Vec<Option<Texture2D>>,
    rig_fx: Vec<Option<std::rc::Rc<crate::fx::Fx>>>,
    pub rig_pose: Option<crate::boss_look::Posed>,
    /// Seconds the display has existed, for its inner clip players (`Inner`); the game's clock when not set. Taken by `meshes`.
    pub inner_age: Option<f32>,
    /// The age its inner clips were last drawn at (`attach_mats`: the systems on their rigs).
    inner_at: f32,
    /// How the parts that only move when a shot calls them stand in the next draws (`run_triggers`), turn by turn; empty: at rest.
    pub triggered: Vec<(Quat, Vec3)>,
    /// MonkeyAnimationController.animationStates' clip names in order (states.json,
    /// export_anim_states.py): Weapon.SetAnimation's state n plays states[n].
    states: Vec<Option<String>>,
    /// [priority, interruptibleBehaviour, looping] per state (state_flags.json, same order).
    state_flags: Vec<[i32; 3]>,
    /// A projectile display's Animator timeline (meta "timeline", export_animated.py
    /// RRBTD6_ANIM_TIMELINE): what it plays by itself from when it is made.
    timeline: Option<Timeline>,
    legacy_scratch:Option<(Vec<Vertex>,Vec<Vertex>)>,
    /// Set before a draw: (pitch, roll, scale) applied in the model's own space before its yaw
    /// (nose up about x, roll about its forward z, left wing down for positive roll).
    pub tilt: Option<(f32, f32, f32)>,
    /// Set before a draw: mirrored in its own x (FlipFollowPath.Flip with flipTowerDisplayX,
    /// VERIFIED-DECOMP @0x180c81de0: the display's x scale negated). Culled parts swap sides.
    pub mirror_x: bool,
    /// Each part's own OffsetTowardsCamera, beyond the first's (empty: none has one).
    pub part_raise: Vec<f32>,
    /// An Animator crossfade for the next draw: (clip, seconds, weight) blended over the drawn
    /// clip's pose (vertex positions and normals lerped by weight). Taken by `meshes`.
    pub blend: Option<(usize, f32, f32)>,
}

pub struct PosedMesh{
    pub vertices:Vec<Vertex>,
    pub indices:std::sync::Arc<[u16]>,
    pub texture:Option<Texture2D>,
    /// Its part's cull (`cull_face`).
    pub cull:CullFace,
    /// Its body writes no stencil: outlines show over it.
    pub bare:bool,
    /// One of a tower's separate displays (its base, platform, attack displays: sorting order -32767 + 20 * id, drawn before
    /// the towers' shadows at order 0): the shadows lie over it (`draw_shadows_again`).
    pub under:bool,
    /// Its vertices are still being worked out (`meshes_later`): job and place in it.
    owed:Option<(u32,u32)>,
    /// An outline whose vertices also are its body's, and that body (which has none itself): the outline's `owed`.
    shared:Option<(u32,u32)>,
}

impl PosedMesh{
    /// One posed elsewhere (a projectile's model).
    pub fn plain(vertices:Vec<Vertex>,indices:std::sync::Arc<[u16]>,texture:Option<Texture2D>)->Self{
        Self{vertices,indices,texture,cull:CullFace::Nothing,bare:false,under:false,owed:None,shared:None}
    }
}

const POSE_POOL_BYTES:usize=4*1024*1024;
fn pose_reuse_enabled()->bool{
    static ENABLED:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ENABLED.get_or_init(||std::env::var_os("RRBTD6_NO_POSE_REUSE").is_none())
}
#[derive(Default)]struct PosePool{buffers:Vec<Vec<Vec<Vertex>>>,bytes:usize,entries:usize}
thread_local!{static POSE_POOL:std::cell::RefCell<PosePool>=Default::default();}
fn take_pose_vertices(count:usize)->Vec<Vertex>{
    let capacity=count.div_ceil(32)*32;
    if capacity*std::mem::size_of::<Vertex>()>POSE_POOL_BYTES{return Vec::with_capacity(count);}
    POSE_POOL.with(|pool|{let mut pool=pool.borrow_mut();
        if let Some(v)=pool.buffers.get_mut(capacity/32).and_then(Vec::pop){
            pool.bytes-=v.capacity()*std::mem::size_of::<Vertex>();pool.entries-=1;v
        }else{Vec::with_capacity(capacity)}
    })
}
fn recycle_pose_vertices(mut vertices:Vec<Vertex>){
    if !pose_reuse_enabled(){return;}
    vertices.clear();let bytes=vertices.capacity()*std::mem::size_of::<Vertex>();
    if bytes==0||bytes>POSE_POOL_BYTES||vertices.capacity()%32!=0{return;}
    let _=POSE_POOL.try_with(|pool|{let mut pool=pool.borrow_mut();
        if pool.entries<256&&pool.bytes+bytes<=POSE_POOL_BYTES{
            let bucket=vertices.capacity()/32;if pool.buffers.len()<=bucket{pool.buffers.resize_with(bucket+1,Vec::new);}
            pool.bytes+=bytes;pool.entries+=1;pool.buffers[bucket].push(vertices);
        }
    });
}
impl Drop for PosedMesh{fn drop(&mut self){recycle_pose_vertices(std::mem::take(&mut self.vertices));}}

// Tower exports repeat a few shadow images across many tiers. Key decoded
// pixels (including dimensions), and never keep an upload alive without a model.
thread_local!{static SHADOW_TEXTURES:std::cell::RefCell<std::collections::HashMap<blake3::Hash,std::rc::Weak<Texture2D>>>=Default::default();}
fn share_shadows()->bool{
    static SHARED:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *SHARED.get_or_init(||std::env::var_os("RRBTD6_NO_SHARED_SHADOWS").is_none())
}
fn shadow_key(img:&Image)->blake3::Hash{
    let mut h=blake3::Hasher::new();h.update(&img.width.to_le_bytes());h.update(&img.height.to_le_bytes());h.update(&img.bytes);h.finalize()
}
fn cached_shadow(key:&blake3::Hash)->Option<std::rc::Rc<Texture2D>>{
    SHADOW_TEXTURES.with(|c|c.borrow().get(key).and_then(std::rc::Weak::upgrade))
}
fn retain_shadow(key:blake3::Hash,texture:Texture2D)->std::rc::Rc<Texture2D>{
    let texture=std::rc::Rc::new(texture);
    SHADOW_TEXTURES.with(|c|{let mut c=c.borrow_mut();c.retain(|_,v|v.strong_count()>0);c.insert(key,std::rc::Rc::downgrade(&texture));});texture
}
fn upload_shadow(img:&Image)->std::rc::Rc<Texture2D>{
    let key=share_shadows().then(||shadow_key(img));
    if let Some(t)=key.as_ref().and_then(cached_shadow){return t;}
    let t=Texture2D::from_image(img);mipmapped(&t);
    match key{Some(key)=>retain_shadow(key,t),None=>std::rc::Rc::new(t)}
}
async fn upload_shadow_cooperative(img:&Image)->std::rc::Rc<Texture2D>{
    let key=share_shadows().then(||shadow_key(img));
    if let Some(t)=key.as_ref().and_then(cached_shadow){return t;}
    let t=crate::render3d::upload_cooperative(img,true).await;
    match key{Some(key)=>retain_shadow(key,t),None=>std::rc::Rc::new(t)}
}

/// Real-asset GPU/lifetime audit. Only runs on explicit request; ordinary loading
/// performs no readbacks. The resource tally represents base + final-path tiers,
/// not every exported model being resident in normal play.
pub async fn verify_shadow_sharing(root:&Path){
    use std::rc::Rc;
    assert!(share_shadows(),"run the audit with sharing enabled");
    let image=Image::from_file_with_format(&std::fs::read(root.join("models/DartMonkey/shadow.png")).unwrap(),None).unwrap();
    let shared=upload_shadow(&image);
    let cooperative=upload_shadow_cooperative(&image).await;
    assert!(Rc::ptr_eq(&shared,&cooperative));
    let original=Texture2D::from_image(&image);mipmapped(&original);
    assert_eq!(original.get_texture_data().bytes,shared.get_texture_data().bytes);
    let target=render_target(256,256);
    let mut camera=Camera2D::from_display_rect(Rect::new(0.0,0.0,256.0,256.0));camera.render_target=Some(target.clone());
    for size in [19.0,67.0,220.0]{
        let mut pixels=Vec::new();
        for tex in [&original,shared.as_ref()]{
            set_camera(&camera);clear_background(BLUE);
            draw_texture_ex(tex,13.0,17.0,WHITE,DrawTextureParams{dest_size:Some(vec2(size,size)),..Default::default()});
            set_default_camera();pixels.push(target.texture.get_texture_data().bytes);
        }
        assert_eq!(pixels[0],pixels[1],"shadow mip sampling changed at {size}");
        assert!(pixels[0].chunks_exact(4).any(|p|p!=[0,0,255,255]),"shadow must draw visible pixels");
    }
    let unique=Image::gen_image_color(7,9,Color::from_rgba(17,53,91,173));
    let key=shadow_key(&unique);let owned=upload_shadow(&unique);
    assert!(!Rc::ptr_eq(&owned,&shared));let weak=Rc::downgrade(&owned);
    drop(owned);assert!(weak.upgrade().is_none());assert!(cached_shadow(&key).is_none());
    let mut held=Vec::new();let mut unique=std::collections::HashMap::new();let mut before=0usize;
    for entry in std::fs::read_dir(root.join("models")).unwrap().flatten(){
        let dir=entry.path();let index=dir.join("tiers/index.json");
        let Ok(bytes)=std::fs::read(index)else{continue};
        let index:serde_json::Value=serde_json::from_slice(&bytes).unwrap();
        for tier in ["000","500","050","005"]{
            let Some(name)=index[tier].as_str()else{continue};
            let path=dir.join("tiers").join(name).join("shadow.png");
            let Ok(bytes)=std::fs::read(path)else{continue};
            let image=Image::from_file_with_format(&bytes,None).unwrap();
            let mut w=image.width as usize;let mut h=image.height as usize;let mut size=0;
            loop{size+=w*h*4;if w==1&&h==1{break;}w=(w/2).max(1);h=(h/2).max(1);}
            before+=size;let texture=upload_shadow_cooperative(&image).await;
            let key=shadow_key(&image);
            if let Some((old,_))=unique.get(&key){assert!(Rc::ptr_eq(old,&texture));}
            else{unique.insert(key,(texture.clone(),size));}
            held.push(texture);
        }
    }
    let after:usize=unique.values().map(|(_,size)|size).sum();
    eprintln!("shadow sharing: pixel/mip sampling and weak lifetime checks passed; base/final-tier shadow workload: {} uploads -> {}, {} -> {} mipmapped RGBA bytes (resource sizes, not measured process RAM)",held.len(),unique.len(),before,after);
}

/// An `AnimModel` read and decoded but not yet on the GPU: built on any thread
/// (`AnimModel::stage`), uploaded on the render thread (`AnimModel::from_staged`).
pub struct Staged {
    shadow: Vec<Shadow<Image>>,
    parts: Vec<Part<StagedTex>>,
    clips: Vec<Clip>,
    nverts: usize,
    frames: std::sync::Arc<Frames>,
    attach: Option<std::sync::Arc<Attach>>,
    inner: Option<std::sync::Arc<Inner>>,
    turns: Option<std::sync::Arc<Turns>>,
    states: Vec<Option<String>>,
    state_flags: Vec<[i32; 3]>,
    timeline: Option<Timeline>,
    rig: Option<(std::path::PathBuf, std::sync::Arc<crate::boss_look::Rig>)>,
    rig_tex: Vec<Option<StagedTex>>,
}

/// A projectile display's Animator, as export_model.state_chain follows it: from the controller's
/// default state along the exit-time transitions without a condition. The states before the last,
/// crossfades included, are baked as one clip (`intro`, "_Timeline"); the last state's clip
/// (`last`) then plays from `offset` seconds into it at `entry`, at the state's `speed`, looping
/// or held at its end as the clip does. `random_start`: a PlayableAnimatorSimple's randomStartTime.
#[derive(Clone, Debug)]
pub struct Timeline {
    intro: Option<usize>,
    last: usize,
    entry: f32,
    offset: f32,
    speed: f32,
    random_start: bool,
    /// By AnimationState: the clip it jumps to and the one it then stays in.
    states: Vec<(i32, Vec<usize>)>,
}

impl Timeline {
    /// (clip, its time) `age` seconds after the display was made; `intro` / `last`: those clips'
    /// durations (the meshes clamp or wrap the time as the clip does).
    fn at(&self, intro: Option<f32>, last: f32, age: f32, phase: f32) -> (usize, f32) {
        if let (Some(i), Some(d)) = (self.intro, intro) {
            if age < d {
                return (i, age.max(0.0));
            }
        }
        let start = if self.random_start { phase * last } else { 0.0 };
        (self.last, start + self.offset + (age - self.entry) * self.speed)
    }
}

#[cfg(test)]
mod timeline_tests {
    use super::Timeline;

    #[test]
    fn intro_then_the_last_state_from_its_entry() {
        // Coffin Drop: Drop (2.6 s) -> Idle (loop) at its exit time 1, no crossfade.
        let tl = Timeline { intro: Some(1), last: 0, entry: 2.6, offset: 0.0, speed: 1.0, random_start: false, states: Vec::new() };
        assert_eq!(tl.at(Some(2.6), 0.8667, 0.0, 0.0), (1, 0.0));
        assert_eq!(tl.at(Some(2.6), 0.8667, 1.3, 0.0), (1, 1.3));
        let (c, t) = tl.at(Some(2.6), 0.8667, 3.0, 0.0);
        assert_eq!(c, 0);
        assert!((t - 0.4).abs() < 1e-5);
        // Camo Trap: the intro covers the 0.25 s crossfade; Idle is already 0.25 s in when it ends.
        let tl = Timeline { intro: Some(1), last: 0, entry: 0.25, offset: 0.0, speed: 1.0, random_start: false, states: Vec::new() };
        let (c, t) = tl.at(Some(0.5), 0.6667, 0.5, 0.0);
        assert_eq!(c, 0);
        assert!((t - 0.25).abs() < 1e-6);
        // Megalodon: one state at speed 2; MOAB Mine: a random start.
        let tl = Timeline { intro: None, last: 0, entry: 0.0, offset: 0.0, speed: 2.0, random_start: false, states: Vec::new() };
        assert_eq!(tl.at(None, 0.9667, 0.25, 0.0), (0, 0.5));
        let tl = Timeline { intro: None, last: 0, entry: 0.0, offset: 0.0, speed: 1.0, random_start: true, states: Vec::new() };
        assert_eq!(tl.at(None, 1.0, 0.25, 0.5), (0, 0.75));
    }
}

/// export_animated.py attach.bin: the transforms carrying particle systems (paths from the prefab
/// root), each frame's world matrix (prefab-root space, Unity axes; 3 x 4 row-major), in
/// anim.bin's frame order.
pub struct Attach {
    pub paths: Vec<String>,
    mats: Vec<f32>,
}

/// Clip players inside a display (PlayableAnimatorSimple on a cape's or scarf's own rig): their parts play a clip of their own while the
/// body plays its own (export_animated.py write_inner: inner.json, inner_anchor.bin, inner<k>/).
struct Inner {
    players: Vec<InnerPlayer>,
    /// The world matrix (3 x 4, row-major) of the transform above each player, per body frame, player by player.
    anchors: Vec<[f32; 12]>,
    /// A part's `voff` -> its player, its first vertex among the player's, and, of a mesh the body shares, which vertex is which of the
    /// player's (u32::MAX: the body's own; the Phoenix wings of Wizard 050).
    parts: Vec<(usize, usize, usize, Option<Vec<u32>>)>,
}

struct InnerPlayer {
    frames: std::sync::Arc<Frames>,
    nverts: usize,
    count: usize,
    fps: f32,
    looping: bool,
    speed: f32,
    /// The particle systems' nodes on its rig (paths as `Attach`) and their matrices per frame of its clip, from the space of the anchor.
    attach: Attach,
}

/// An inner player's pose this frame: its two frames and the anchor's matrix.
struct InnerPose<'a> {
    player: &'a InnerPlayer,
    base: (Pose<'a>, Pose<'a>, f32),
    anchor: [f32; 12],
}

impl InnerPose<'_> {
    fn vertex(&self, k: usize) -> ([f32; 3], [f32; 3]) {
        let (p, n) = self.player.frames.mix(&self.base.0[k], &self.base.1[k], self.base.2);
        let m = &self.anchor;
        let turn = |v: [f32; 3]| [0, 4, 8].map(|r| m[r] * v[0] + m[r + 1] * v[1] + m[r + 2] * v[2]);
        let at = turn(p);
        ([at[0] + m[3], at[1] + m[7], at[2] + m[11]], turn(n))
    }
}

impl Inner {
    fn load(dir: &Path, parts: &serde_json::Value, body_frames: usize) -> Option<Self> {
        let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("inner.json")).ok()?).ok()?;
        let list = j["players"].as_array()?;
        let raw = std::fs::read(dir.join("inner_anchor.bin")).ok()?;
        // (Another export of the body: its frames are not these.)
        if j["body_frames"].as_u64()? as usize != body_frames || raw.len() != body_frames * list.len() * 48 {
            eprintln!("model {}: its inner clips are of another export", dir.display());
            return None;
        }
        let anchors = raw.chunks_exact(48).map(|c| std::array::from_fn(|i| f32::from_le_bytes(c[i * 4..i * 4 + 4].try_into().unwrap()))).collect();
        let (mut players, mut of) = (Vec::new(), Vec::new());
        for (k, p) in list.iter().enumerate() {
            let folder = dir.join(format!("inner{k}"));
            let meta: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(folder.join("meta.json")).ok()?).ok()?;
            let v = |key: &str| -> Option<[f32; 3]> { let a = meta["quant"][key].as_array()?; Some([0, 1, 2].map(|i| a.get(i).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32)) };
            let (nverts, count) = (meta["vertex_count"].as_u64()? as usize, meta["frames"].as_u64()? as usize);
            let frames = load_frames(&folder, Some((v("min")?, v("max")?)), nverts, count).map_err(|e| eprintln!("model {}: {e}", folder.display())).ok()?;
            let paths: Vec<String> = p["attach"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect();
            let mats: Vec<f32> = if paths.is_empty() { Vec::new() } else { std::fs::read(folder.join("attach.bin")).ok()?.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect() };
            if mats.len() != paths.len() * count * 12 {
                eprintln!("model {}: its inner clips are of another export", dir.display());
                return None;
            }
            let attach = Attach { paths, mats };
            let mut at = 0;
            for i in p["parts"].as_array()? {
                let part = &parts[i.as_u64()? as usize];
                of.push((part["voff"].as_u64()? as usize, k, at, None));
                at += part["vcount"].as_u64()? as usize;
            }
            for s in p["some"].as_array().into_iter().flatten() {
                let part = &parts[s["part"].as_u64()? as usize];
                let (mut map, mut n) = (vec![u32::MAX; part["vcount"].as_u64()? as usize], 0);
                for run in s["verts"].as_array()? {
                    let (from, count) = (run[0].as_u64()? as usize, run[1].as_u64()? as usize);
                    for v in map.get_mut(from..from + count)? {
                        *v = n;
                        n += 1;
                    }
                }
                of.push((part["voff"].as_u64()? as usize, k, at, Some(map)));
                at += n as usize;
            }
            if at != nverts || count == 0 {
                eprintln!("model {}: its inner clips are of another export", dir.display());
                return None;
            }
            players.push(InnerPlayer {
                frames, nverts, count, fps: p["fps"].as_f64()? as f32,
                looping: p["loop"].as_bool()?, speed: p["speed"].as_f64()? as f32, attach,
            });
        }
        Some(Self { players, anchors, parts: of })
    }

    /// The players' poses `t` seconds after their display was made, on the body's frames `f0` and `f1` (and those of a crossfade).
    fn pose(&self, t: f32, (f0, f1, u): (usize, usize, f32), blend: Option<(usize, usize, f32, f32)>) -> Vec<InnerPose<'_>> {
        let n = self.players.len();
        self.players.iter().enumerate().map(|(k, p)| {
            let at = |a: usize, b: usize, u: f32| -> [f32; 12] { let (a, b) = (self.anchors[a * n + k], self.anchors[b * n + k]); std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u) };
            let mut anchor = at(f0, f1, u);
            if let Some((b0, b1, bu, w)) = blend {
                let other = at(b0, b1, bu);
                for i in 0..12 { anchor[i] += (other[i] - anchor[i]) * w; }
            }
            let (a, b, x) = p.frame_pair(t);
            InnerPose { player: p, base: (p.frames.frame(a, p.nverts), p.frames.frame(b, p.nverts), x), anchor }
        }).collect()
    }

    /// Where the nodes on the players' rigs stand, as `AnimModel::attach_mats` has the body's: path and matrix.
    fn attach_mats(&self, t: f32, (f0, f1, u): (usize, usize, f32)) -> Vec<(&str, Mat4)> {
        let n = self.players.len();
        let mut out = Vec::new();
        for (k, p) in self.players.iter().enumerate().filter(|(_, p)| !p.attach.paths.is_empty()) {
            let (a, b) = (self.anchors[f0 * n + k], self.anchors[f1 * n + k]);
            let anchor = mat34(&std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u));
            let (a, b, x) = p.frame_pair(t);
            let m = p.attach.paths.len();
            for (j, path) in p.attach.paths.iter().enumerate() {
                let at = |f: usize, i: usize| p.attach.mats[(f * m + j) * 12 + i];
                out.push((path.as_str(), anchor * mat34(&std::array::from_fn(|i| at(a, i) + (at(b, i) - at(a, i)) * x))));
            }
        }
        out
    }
}

impl InnerPlayer {
    /// The two frames of its clip `t` seconds after the display was made, and the share of the second.
    fn frame_pair(&self, t: f32) -> (usize, usize, f32) {
        let x = t.max(0.0) * self.speed * self.fps;
        if self.looping {
            let x = x.rem_euclid(self.count as f32);
            let a = x as usize % self.count;
            (a, (a + 1) % self.count, x.fract())
        } else {
            let x = x.min((self.count - 1) as f32);
            (x as usize, (x as usize + 1).min(self.count - 1), x.fract())
        }
    }
}

/// A row-major 3 x 4 matrix.
fn mat34(r: &[f32; 12]) -> Mat4 {
    Mat4::from_cols(vec4(r[0], r[4], r[8], 0.0), vec4(r[1], r[5], r[9], 0.0), vec4(r[2], r[6], r[10], 0.0), vec4(r[3], r[7], r[11], 1.0))
}

/// Nodes a script of the prefab turns by itself (turns.json, turns_anchor.bin: export_animated.py write_turns): propellers, wheels,
/// gears, saws (CustomRotationSimple) and the ships' rocking (CustomRotationAnimator), a child's before its parent's.
struct Turns {
    /// Each turn's parts (their `voff`), its node's rest rotation, inverted, and its curve.
    list: Vec<(Vec<usize>, Quat, crate::render3d::TweenAnim)>,
    /// The turns that are a helicopter's rotors.
    rotors: Vec<Option<Rotor>>,
    /// The ones that only move when a state's event trigger calls them: its number and the script.
    triggers: Vec<Option<(i32, Called)>>,
    /// The space each one turns in, per body frame, turn by turn.
    anchors: Vec<Affine3A>,
}

/// RotateDisplayModel (@0x1804ee020): the node's local Euler angles are (0, start + seconds x rps x 360 - its grandparent's world yaw, 0).
struct Rotor {
    rps: f32,
    start: f32,
    /// The grandparent's yaw in the prefab (degrees), per body frame: the Special Poperations' front mount stands at 121.6 at rest and at
    /// 128 in its attack clip.
    grand: Vec<f32>,
}

/// A script an event trigger calls (an Apache's guns).
enum Called {
    /// SpinUpDisplayModel (VERIFIED-DECOMP 58.2, SpinUp @0x1805278c0, Update @0x180527950): speeds (degrees a second) that rise by the
    /// accelerations while it spins up and fall by them after, between their bounds; the local Euler angles are what they add up to.
    SpinUp { start: Vec3, min: Vec3, max: Vec3, accel: Vec3, down_after: Option<f32> },
    /// CustomMoveAnimator (@0x18051c2a0): from its place + the first offset to its place + the second, by the curve cut at 0 and 1.
    Shift(Vec3, Vec3),
}

/// How a display's called scripts stand (`AnimModel::run_triggers`).
#[derive(Default)]
pub struct Triggered {
    step: Option<u64>,
    turns: Vec<Moving>,
}

#[derive(Default, Clone)]
struct Moving {
    speed: Vec3,
    angle: Vec3,
    up: bool,
    /// Seconds since the last SpinUp, or since the curve began.
    clock: f32,
}

thread_local! {
    /// The clips posed since the last `clip_log`, for the effect dump (RRBTD6_FXDUMP).
    static CLIP_LOG: std::cell::RefCell<Option<Vec<(String, f32)>>> = std::cell::RefCell::new(std::env::var_os("RRBTD6_FXDUMP").map(|_| Vec::new()));
}

/// The clips and their times posed since the last call.
pub fn clip_log() -> Vec<(String, f32)> {
    CLIP_LOG.with(|l| l.borrow_mut().as_mut().map(std::mem::take).unwrap_or_default())
}

/// RRBTD6_SPIN_OFFSET, degrees, only for picture tests: the recorder holds the simulation while the real rotor turns on. A second number: for
/// the rotors that turn the other way.
fn spin_offset(rps: f32) -> f32 {
    static OFFSET: std::sync::OnceLock<[f32; 2]> = std::sync::OnceLock::new();
    OFFSET.get_or_init(|| {
        let v: Vec<f32> = std::env::var("RRBTD6_SPIN_OFFSET").unwrap_or_default().split(',').filter_map(|x| x.parse().ok()).collect();
        let first = v.first().copied().unwrap_or(0.0);
        [first, v.get(1).copied().unwrap_or(-first)]
    })[(rps < 0.0) as usize]
}

impl Turns {
    fn load(dir: &Path, parts: &serde_json::Value, body_frames: usize) -> Option<Self> {
        let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("turns.json")).ok()?).ok()?;
        let list = j["turns"].as_array()?.iter().map(|t| {
            let voffs = t["parts"].as_array()?.iter().map(|i| Some(parts[i.as_u64()? as usize]["voff"].as_u64()? as usize)).collect::<Option<Vec<_>>>()?;
            let q = |i: usize| t["rest"][i].as_f64().map(|x| x as f32);
            Some((voffs, Quat::from_xyzw(q(0)?, q(1)?, q(2)?, q(3)?).normalize().inverse(), crate::render3d::TweenAnim::parse(t)?))
        }).collect::<Option<Vec<_>>>()?;
        let raw = std::fs::read(dir.join("turns_anchor.bin")).ok()?;
        // (Another export of the body: its frames are not these.)
        if j["body_frames"].as_u64()? as usize != body_frames || raw.len() != body_frames * list.len() * 48 {
            eprintln!("model {}: its turning parts are of another export", dir.display());
            return None;
        }
        let anchors = raw.chunks_exact(48).map(|c| {
            let m: [f32; 12] = std::array::from_fn(|i| f32::from_le_bytes(c[i * 4..i * 4 + 4].try_into().unwrap()));
            Affine3A::from_cols_array(&[m[0], m[4], m[8], m[1], m[5], m[9], m[2], m[6], m[10], m[3], m[7], m[11]])
        }).collect();
        let rotors: Vec<Option<Rotor>> = j["turns"].as_array()?.iter().map(|t| {
            let grand: Vec<f32> = t["grand"].as_array()?.iter().map(|g| g.as_f64().unwrap_or(0.0) as f32).collect();
            (grand.len() == body_frames).then_some(Rotor { rps: t["rps"].as_f64()? as f32, start: t["start"].as_f64()? as f32, grand })
        }).collect();
        let v3 = |v: &serde_json::Value| { let c = |i: usize| v[i].as_f64().unwrap_or(0.0) as f32; vec3(c(0), c(1), c(2)) };
        let triggers = j["turns"].as_array()?.iter().map(|t| {
            let (n, up) = (t["trigger"].as_i64()? as i32, &t["spin_up"]);
            Some((n, if up.is_object() {
                Called::SpinUp { start: v3(&up["start"]), min: v3(&up["min"]), max: v3(&up["max"]), accel: v3(&up["accel"]), down_after: up["down_after"].as_f64().map(|x| x as f32) }
            } else {
                Called::Shift(v3(&t["shift"][0]), v3(&t["shift"][1]))
            }))
        }).collect();
        Some(Self { list, rotors, triggers, anchors })
    }

    /// Each part's moves `t` seconds after its display was made, on the body's frames `f0` and `f1` (and those of a crossfade).
    /// `yaw`: the display's heading, `spun`: the seconds its rotors have turned.
    fn pose(&self, t: f32, (yaw, spun): (f32, f32), called: &[(Quat, Vec3)], (f0, f1, u): (usize, usize, f32), blend: Option<(usize, usize, f32, f32)>) -> Vec<(usize, Affine3A)> {
        let n = self.list.len();
        let mix = |a: Affine3A, b: Affine3A, u: f32| Affine3A { matrix3: a.matrix3 + (b.matrix3 - a.matrix3) * u, translation: a.translation + (b.translation - a.translation) * u };
        self.list.iter().enumerate().flat_map(|(k, (parts, rest, curve))| {
            let at = |a: usize, b: usize, u: f32| mix(self.anchors[a * n + k], self.anchors[b * n + k], u);
            let mut space = at(f0, f1, u);
            if let Some((b0, b1, bu, w)) = blend {
                space = mix(space, at(b0, b1, bu), w);
            }
            if self.triggers[k].is_some() {
                let m = called.get(k).map_or(Affine3A::IDENTITY, |&(q, shift)| space * Affine3A::from_rotation_translation(q, shift) * space.inverse());
                return parts.iter().map(move |&p| (p, m)).collect::<Vec<_>>();
            }
            let turn = match &self.rotors[k] {
                Some(r) => {
                    let near = |a: f32, b: f32, u: f32| a + ((b - a + 180.0).rem_euclid(360.0) - 180.0) * u;
                    let mut grand = near(r.grand[f0], r.grand[f1], u);
                    if let Some((b0, b1, bu, w)) = blend {
                        grand = near(grand, near(r.grand[b0], r.grand[b1], bu), w);
                    }
                    Quat::from_rotation_y((r.start + spin_offset(r.rps) + spun * r.rps * 360.0 - grand).rem_euclid(360.0).to_radians() - yaw)
                }
                None => curve.turn(t.max(0.0)),
            };
            let m = space * Affine3A::from_quat(turn * *rest) * space.inverse();
            parts.iter().map(move |&p| (p, m)).collect()
        }).collect()
    }

    /// The called scripts' Updates, one a step, up to step `now`. A new display's curve runs once by itself (resetOnEnable: Reset
    /// @0x18051b9d0 sets it playing).
    fn run(&self, st: &mut Triggered, log: &[(u64, i32)], now: u64) -> Vec<(Quat, Vec3)> {
        const DT: f32 = 1.0 / 60.0;
        if st.turns.len() != self.list.len() || st.step.is_none_or(|s| s > now) {
            st.step = Some(now);
            st.turns = self.triggers.iter().map(|c| match c {
                Some((_, Called::SpinUp { start, min, max, .. })) => Moving { speed: start.clamp(*min, *max), ..Default::default() },
                _ => Moving::default(),
            }).collect();
        }
        for step in st.step.unwrap_or(now) + 1..=now {
            for (m, c) in st.turns.iter_mut().zip(&self.triggers) {
                let Some((n, c)) = c else { continue };
                if log.iter().any(|e| e.0 == step && e.1 == *n) {
                    (m.up, m.clock) = (true, 0.0);
                }
                if let Called::SpinUp { min, max, accel, down_after, .. } = c {
                    m.speed = (m.speed + *accel * if m.up { DT } else { -DT }).clamp(*min, *max);
                    m.angle = (m.angle + m.speed * DT).rem_euclid(Vec3::splat(360.0));
                    m.up &= down_after.is_none_or(|d| m.clock + DT < d);
                }
                m.clock += DT;
            }
        }
        st.step = Some(now);
        st.turns.iter().zip(&self.triggers).zip(&self.list).map(|((m, c), (_, rest, curve))| match c {
            // (localEulerAngles: about z, then x, then y. The script takes the rest rotation's place.)
            Some((_, Called::SpinUp { .. })) => {
                let a = m.angle * std::f32::consts::PI / 180.0;
                (Quat::from_rotation_y(a.y) * Quat::from_rotation_x(a.x) * Quat::from_rotation_z(a.z) * *rest, Vec3::ZERO)
            }
            Some((_, Called::Shift(from, to))) => (Quat::IDENTITY, from.lerp(*to, curve.value(m.clock).clamp(0.0, 1.0))),
            None => (Quat::IDENTITY, Vec3::ZERO),
        }).collect()
    }
}

/// A part texture read off-thread: its cache key, path, and pixels if this model was the first
/// to claim it (otherwise another model's upload is reused).
struct StagedTex {
    key: crate::render3d::TexKey,
    path: std::path::PathBuf,
    img: Option<Image>,
    claimed:bool,
}
impl Drop for StagedTex{fn drop(&mut self){if self.claimed{crate::render3d::release_decode_claim(&self.key);}}}

/// Baked vertex animation, kept quantized like anim_q.bin (10 bytes per vertex per frame
/// instead of 24 as f32): positions as u16 in the model's animated bounding box, normals as
/// i8 / 127. Frame-major: [frame][vertex].
struct Frames {
    q: Vec<QVert>,
    frame_bases: Option<Vec<usize>>,
    lo: [f32; 3],
    /// (max - min) / 65535 per axis.
    step: [f32; 3],
    /// Skinning data instead of `q`: frames are worked out when shown and kept while in use.
    skin: Option<Skinned>,
}

struct Skinned {
    skin: crate::animation_storage::Skin,
    /// Per `Skin::row`: the frame's vertices and when (`FRAME_CLOCK`) it was last shown.
    kept: std::sync::Mutex<std::collections::HashMap<u32, (std::sync::Arc<Vec<QVert>>, u32)>>,
}

/// Seconds counted by `sweep_frames`.
static FRAME_CLOCK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// Worked-out frames kept beyond the last two seconds' (`sweep_frames`).
const KEPT_FRAMES_BYTES: usize = 128 * 1024 * 1024;
const KEPT_FRAMES_SECS: usize = 60;

/// Whether models' frames are all worked out while loading, as before (RRBTD6_ALL_FRAMES=1, to compare).
fn all_frames() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RRBTD6_ALL_FRAMES").is_some())
}

/// Once a second: lets go of worked-out frames not shown for a minute, or sooner while they take more than
/// `KEPT_FRAMES_BYTES` together (those of the last two seconds always stay).
pub fn sweep_frames() {
    let now = FRAME_CLOCK.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    let models: Vec<std::sync::Arc<Frames>> = {
        let mut cache = FRAME_CACHE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(cache) = cache.as_mut() else { return };
        cache.retain(|_, v| v.strong_count() > 0);
        cache.values().filter_map(std::sync::Weak::upgrade).filter(|f| f.skin.is_some()).collect()
    };
    let kept = || models.iter().filter_map(|f| f.skin.as_ref()).map(|s| s.kept.lock().unwrap_or_else(|e| e.into_inner()));
    let mut by_age = [0usize; KEPT_FRAMES_SECS];
    for k in kept() {
        for (v, t) in k.values() {
            if let Some(b) = by_age.get_mut(now.wrapping_sub(*t) as usize) { *b += v.len() * std::mem::size_of::<QVert>(); }
        }
    }
    let limit = frame_age_limit(&by_age, KEPT_FRAMES_BYTES);
    for mut k in kept() {
        k.retain(|_, (_, t)| (now.wrapping_sub(*t) as usize) < limit);
        if k.capacity() > 64 && k.len() < k.capacity() / 4 { k.shrink_to_fit(); }
    }
}

/// How many seconds of frames fit `room`, given their bytes by age; at least three (the present one and two before).
fn frame_age_limit(by_age: &[usize], room: usize) -> usize {
    let mut total = 0;
    by_age.iter().position(|b| { total += b; total > room }).unwrap_or(by_age.len()).max(3)
}

/// One frame's vertices (`Frames::frame`).
#[derive(Clone)]
enum Pose<'a> {
    Here(&'a [QVert]),
    Held(std::sync::Arc<Vec<QVert>>),
}
impl std::ops::Deref for Pose<'_> {
    type Target = [QVert];
    #[inline(always)]
    fn deref(&self) -> &[QVert] {
        match self { Pose::Here(v) => v, Pose::Held(v) => v }
    }
}

/// A model folder's animation: `count` frames of `nverts` vertices, from skinning data where that is what it has.
/// A shot's flat picture (models/projectiles/<name>: layers.json or sprite.json) as a body, for a BTD6 mod that shows a tower as
/// one: (meta, verts.bin, idx.bin, anim.bin) with a quad per sprite, lying as the prefab's do. `projectiles/Empty`: nothing to see
/// (the game's EmptyPrefab).
fn flat_model(dir: &Path) -> Option<(serde_json::Value, Vec<u8>, Vec<u8>, Vec<u8>)> {
    let in_shots = dir.parent().and_then(Path::file_name).is_some_and(|n| n == "projectiles");
    let read = |n: &str| std::fs::read_to_string(dir.join(n)).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
    let layers: Vec<serde_json::Value> = if !in_shots {
        return None;
    } else if dir.file_name().is_some_and(|n| n == "Empty") {
        vec![serde_json::json!({"w": 0.0, "h": 0.0, "pivot": [0.5, 0.5]})]
    } else if let Some(j) = read("layers.json") {
        let mut l = j["layers"].as_array()?.clone();
        l.sort_by(|a, b| a["order"].as_f64().unwrap_or(0.0).total_cmp(&b["order"].as_f64().unwrap_or(0.0)));
        l
    } else {
        let mut s = read("sprite.json")?;
        s["png"] = "sprite.png".into();
        vec![s]
    };
    let (mut parts, mut vb, mut ib, mut frames) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (n, l) in layers.iter().enumerate() {
        let f = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
        let size = [f(&l["w"]), f(&l["h"])];
        let (sin, cos) = f(&l["angle"]).to_radians().sin_cos();
        for (u, v) in [(0.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            let flip = |k: usize, c: f32| if l["flip"][k] == true { 1.0 - c } else { c };
            let (x, z) = ((u - f(&l["pivot"][0])) * size[0], (v - f(&l["pivot"][1])) * size[1]);
            let p = [x * cos - z * sin + f(&l["offset"][0]), 1.0 + n as f32 * 0.05, x * sin + z * cos + f(&l["offset"][1])];
            vb.extend([p[0], p[1], p[2], flip(0, u), flip(1, v)].iter().flat_map(|c| c.to_le_bytes()));
            frames.extend([p[0], p[1], p[2], 0.0, 1.0, 0.0].iter().flat_map(|c| c.to_le_bytes()));
        }
        ib.extend([0u32, 1, 2, 0, 2, 3].iter().flat_map(|c| c.to_le_bytes()));
        parts.push(serde_json::json!({"name": "Flat", "material": "", "texture": l["png"], "tint": [[1, 1, 1, 1]], "outline": 0.0,
            "outline_color": [0, 0, 0, 0], "cull": 0, "voff": n * 4, "vcount": 4, "ioff": n * 6, "icount": 6}));
    }
    let count = parts.len() * 4;
    (count > 0).then(|| (serde_json::json!({"parts": parts, "vertex_count": count,
        "anims": [{"name": "Idle", "frames": 1, "fps": 60.0, "loop": true, "duration": 1.0, "offset": 0}]}), vb, ib, frames))
}

fn load_frames(dir: &Path, quant: Option<([f32; 3], [f32; 3])>, nverts: usize, count: usize) -> std::io::Result<std::sync::Arc<Frames>> {
    if let Some((lo, hi)) = quant.filter(|_| !all_frames() && crate::animation_storage::skin_only(dir)) {
        let data = crate::packed::read(&dir.join("skin.bin"))?;
        let mut hash = blake3::Hasher::new();
        hash.update(b"skin");
        for v in lo.into_iter().chain(hi) { hash.update(&v.to_bits().to_le_bytes()); }
        hash.update(&data);
        let key = hash.finalize();
        let find = || FRAME_CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|c| c.get(&key)).and_then(std::sync::Weak::upgrade);
        let fits = |f: &Frames| f.skin.as_ref().is_some_and(|s| s.skin.size() == (nverts, count));
        let wrong = || std::io::Error::new(std::io::ErrorKind::InvalidData, "skin.bin of another export");
        if let Some(f) = find() { return if fits(&f) { Ok(f) } else { Err(wrong()) }; }
        let skin = crate::animation_storage::Skin::parse(&data, lo, hi)?;
        let frames = std::sync::Arc::new(Frames { q: Vec::new(), frame_bases: None, lo, step: [0, 1, 2].map(|k| (hi[k] - lo[k]) / 65535.0), skin: Some(Skinned { skin, kept: Default::default() }) });
        if !fits(&frames) { return Err(wrong()); }
        let mut cache = FRAME_CACHE.lock().unwrap_or_else(|e| e.into_inner());
        let cache = cache.get_or_insert_with(Default::default);
        // Another staging worker may have finished the same data meanwhile.
        if let Some(f) = cache.get(&key).and_then(std::sync::Weak::upgrade) { return Ok(f); }
        cache.insert(key, std::sync::Arc::downgrade(&frames));
        return Ok(frames);
    }
    let bytes = crate::animation_storage::read(dir, if quant.is_some() { "anim_q.bin" } else { "anim.bin" }, (nverts * count * if quant.is_some() { 10 } else { 24 }) as u64)?;
    Ok(shared_frames_for_model(&bytes, quant, nverts))
}

// Hashing/decoding happens while staging, never while sampling animation frames.
// Weak entries let the last owning model release its animation normally.
static FRAME_CACHE:std::sync::Mutex<Option<std::collections::HashMap<blake3::Hash,std::sync::Weak<Frames>>>>=std::sync::Mutex::new(None);
#[cfg(test)]
fn shared_frames(bytes:&[u8],quant:Option<([f32;3],[f32;3])>)->std::sync::Arc<Frames>{
    shared_frames_for_model(bytes,quant,0)
}
fn shared_frames_for_model(bytes:&[u8],quant:Option<([f32;3],[f32;3])>,nverts:usize)->std::sync::Arc<Frames>{
    let mut hash=blake3::Hasher::new();hash.update(&[quant.is_some() as u8]);
    if let Some((lo,hi))=quant{for v in lo.into_iter().chain(hi){hash.update(&v.to_bits().to_le_bytes());}}
    hash.update(&(nverts as u64).to_le_bytes());hash.update(bytes);let key=hash.finalize();
    {
        let cache=FRAME_CACHE.lock().unwrap_or_else(|e|e.into_inner());
        if let Some(frames)=cache.as_ref().and_then(|c|c.get(&key)).and_then(std::sync::Weak::upgrade){return frames;}
    }
    let mut decoded=match quant{Some((lo,hi))=>Frames::from_q(bytes,lo,hi),None=>Frames::from_f32(bytes)};
    decoded.deduplicate_frames(bytes,nverts,if quant.is_some(){10}else{24});
    let decoded=std::sync::Arc::new(decoded);
    let mut cache=FRAME_CACHE.lock().unwrap_or_else(|e|e.into_inner());let cache=cache.get_or_insert_with(Default::default);
    // Another staging worker may have finished the same data while we decoded.
    if let Some(frames)=cache.get(&key).and_then(std::sync::Weak::upgrade){return frames;}
    if cache.len()>4096{cache.retain(|_,v|v.strong_count()>0);}
    cache.insert(key,std::sync::Arc::downgrade(&decoded));decoded
}

/// (animations held, their frames' bytes), for the memory report.
pub fn frames_memory()->(usize,usize){
    let cache=FRAME_CACHE.lock().unwrap_or_else(|e|e.into_inner());
    cache.iter().flat_map(|c|c.values()).filter_map(std::sync::Weak::upgrade).fold((0,0),|(n,b),f|(n+1,b+f.bytes()))
}

#[derive(Clone, Copy)]
#[repr(C)]
struct QVert {
    p: [u16; 3],
    n: [i8; 3],
}

impl Frames {
    fn bytes(&self)->usize{
        self.q.len()*std::mem::size_of::<QVert>()+self.frame_bases.as_ref().map_or(0,|b|b.len()*std::mem::size_of::<usize>())
            +self.skin.as_ref().map_or(0,|s|s.skin.bytes()+s.kept.lock().unwrap_or_else(|e|e.into_inner()).values().map(|k|k.0.len()*std::mem::size_of::<QVert>()).sum::<usize>())
    }

    /// A frame's vertices.
    fn frame(&self, frame: usize, nverts: usize) -> Pose<'_> {
        let Some(s) = &self.skin else { return Pose::Here(&self.q[self.frame_base(frame, nverts)..][..nverts]) };
        let now = FRAME_CLOCK.load(std::sync::atomic::Ordering::Relaxed);
        let row = s.skin.row(frame);
        let mut kept = s.kept.lock().unwrap_or_else(|e| e.into_inner());
        let (v, shown) = kept.entry(row).or_insert_with(|| {
            let mut v = Vec::with_capacity(nverts);
            s.skin.pose(row, |p, n| v.push(QVert { p, n }));
            (std::sync::Arc::new(v), now)
        });
        *shown = now;
        Pose::Held(v.clone())
    }
    fn frame_base(&self, frame:usize, nverts:usize)->usize {
        self.frame_bases.as_ref().map_or(frame*nverts,|bases|bases[frame])
    }

    /// Share byte-identical whole frames. Resolve offsets once per model pose,
    /// leaving the vertex interpolation loop and its memory layout unchanged.
    fn deduplicate_frames(&mut self,source:&[u8],nverts:usize,stride:usize) {
        let Some(frame_bytes)=nverts.checked_mul(stride).filter(|&n|n>0) else{return};
        if source.len()%frame_bytes!=0 || source.len()/frame_bytes<2{return;}
        let mut buckets:std::collections::HashMap<blake3::Hash,Vec<usize>>=Default::default();
        let mut unique=Vec::new();
        let mut bases=Vec::with_capacity(source.len()/frame_bytes);
        for (i,frame) in source.chunks_exact(frame_bytes).enumerate(){
            let key=blake3::hash(frame);
            let candidates=buckets.entry(key).or_default();
            if let Some(&original)=candidates.iter().find(|&&j|&source[j*frame_bytes..(j+1)*frame_bytes]==frame){
                bases.push(bases[original]);
            }else{
                bases.push(unique.len()*nverts);unique.push(i);candidates.push(i);
            }
        }
        let old_bytes=self.q.len()*std::mem::size_of::<QVert>();
        let new_bytes=unique.len()*nverts*std::mem::size_of::<QVert>()+bases.len()*std::mem::size_of::<usize>();
        if new_bytes>=old_bytes*9/10{return;}
        let mut compact=Vec::with_capacity(unique.len()*nverts);
        for frame in unique {compact.extend_from_slice(&self.q[frame*nverts..(frame+1)*nverts]);}
        self.q=compact;self.frame_bases=Some(bases);
    }
    fn from_q(ab: &[u8], lo: [f32; 3], hi: [f32; 3]) -> Self {
        let q = ab
            .chunks_exact(10)
            .map(|c| QVert { p: [0, 1, 2].map(|k| u16::from_le_bytes([c[2 * k], c[2 * k + 1]])), n: [0, 1, 2].map(|k| c[6 + k] as i8) })
            .collect();
        Self { q, frame_bases: None, lo, step: [0, 1, 2].map(|k| (hi[k] - lo[k]) / 65535.0), skin: None }
    }

    fn float_bounds(ab:&[u8])->([f32;3],[f32;3]) {
        if ab.len()<24{return ([0.0;3],[0.0;3]);}
        let (mut lo,mut hi)=([f32::MAX;3],[f32::MIN;3]);
        for c in ab.chunks_exact(24){for k in 0..3{
            let v=f32::from_le_bytes(c[k*4..k*4+4].try_into().unwrap());
            lo[k]=lo[k].min(v);hi[k]=hi[k].max(v);
        }}
        (lo,hi)
    }

    /// The f32 anim.bin ([px py pz nx ny nz] per vertex), quantized the same way as
    /// compact_anims.py (1/65535 of the animated bounds).
    fn from_f32(ab: &[u8]) -> Self {
        let (lo, hi) = Self::float_bounds(ab);
        let span = [0, 1, 2].map(|k| (hi[k] - lo[k]).max(1e-9));
        let q = ab
            .chunks_exact(24)
            .map(|bytes| {
                let c:[f32;6]=[0,1,2,3,4,5].map(|k|f32::from_le_bytes(bytes[k*4..k*4+4].try_into().unwrap()));
                QVert {
                p: [0, 1, 2].map(|k| (((c[k] - lo[k]) / span[k]) * 65535.0).round().clamp(0.0, 65535.0) as u16),
                n: [3, 4, 5].map(|k| (c[k].clamp(-1.0, 1.0) * 127.0).round() as i8),
            }})
            .collect();
        Self { q, frame_bases: None, lo, step: [0, 1, 2].map(|k| (hi[k] - lo[k]) / 65535.0), skin: None }
    }

    /// Position and normal blended between two frame vertices.
    #[cfg(test)]
    fn lerp(&self, i0: usize, i1: usize, u: f32) -> ([f32; 3], [f32; 3]) {
        self.mix(&self.q[i0], &self.q[i1], u)
    }
    #[inline(always)]
    fn mix(&self, a: &QVert, b: &QVert, u: f32) -> ([f32; 3], [f32; 3]) {
        // (Written out: `[0, 1, 2].map(..)` stayed a call per vertex.)
        let v = 1.0 - u;
        (
            [
                self.lo[0] + (a.p[0] as f32 * v + b.p[0] as f32 * u) * self.step[0],
                self.lo[1] + (a.p[1] as f32 * v + b.p[1] as f32 * u) * self.step[1],
                self.lo[2] + (a.p[2] as f32 * v + b.p[2] as f32 * u) * self.step[2],
            ],
            [
                (a.n[0] as f32 * v + b.n[0] as f32 * u) * (1.0 / 127.0),
                (a.n[1] as f32 * v + b.n[1] as f32 * u) * (1.0 / 127.0),
                (a.n[2] as f32 * v + b.n[2] as f32 * u) * (1.0 / 127.0),
            ],
        )
    }
}

/// A part without steps of its own, posed: `pose_plain`, or vertex by vertex where that isn't there.
fn pose_part(data: &Frames, q0: &[QVert], q1: &[QVert], uv: &[Vec2], look: &PlainLook, out: &mut Vec<Vertex>, mut hull: Option<Hull>) {
    #[cfg(target_arch = "x86_64")]
    if simd_pose() {
        return pose_plain(data, q0, q1, uv, look, out, hull);
    }
    let ((s, co), ds, pos) = (look.turn, look.scale, look.pos);
    let rot = |x: f32, z: f32| (x * co + z * s, -x * s + z * co);
    // (`extend`, not a push each: the room is checked once.)
    out.extend(q0.iter().zip(q1).zip(uv).enumerate().map(|(k, ((a, b), &uv))| {
        let (vp, vn) = data.mix(a, b, look.u);
        let (px, pz) = rot(vp[0], vp[2]);
        let (nx, nz) = rot(vn[0], vn[2]);
        let p = gl(px * ds + pos[0], vp[1] * ds + pos[1], pz * ds + pos[2]);
        let n = gl(nx, vn[1], nz).normalize_or_zero();
        if let Some(h) = &mut hull {
            let (col, w) = h.of.get(k).copied().unwrap_or(h.all);
            let v = Vertex { position: p, uv: Vec2::ZERO, color: h.color.unwrap_or(col), normal: n.extend(w * h.scale) };
            match &mut h.out { Some(out) => out.push(v), None => return Vertex { uv, ..v } }
        }
        Vertex { position: p, uv, color: look.color, normal: n.extend(0.0) }
    }));
}

/// One model to pose beside the main thread (`meshes_later`).
struct PoseJob {
    frames: std::sync::Arc<Frames>,
    nverts: usize,
    /// The two frames, and how it is shown between them.
    at: (usize, usize),
    look: PlainLook,
    outline_color: Option<[u8; 4]>,
    outline_scale: f32,
    parts: Vec<JobPart>,
    /// Outlines and bodies with the same vertices (`PosedMesh::shared`).
    share: bool,
    /// Per part and chunk: the body's vertices, then the outline's where it has one of its own.
    out: Vec<Vec<Vertex>>,
}
struct JobPart {
    voff: usize,
    vcount: usize,
    uv: std::sync::Arc<[Vec2]>,
    vout: std::sync::Arc<[([u8; 4], f32)]>,
    chunks: std::sync::Arc<[Chunk]>,
    outline: f32,
    outline_color: [u8; 4],
}
impl PoseJob {
    fn run(&mut self) {
        let (pose0, pose1) = (self.frames.frame(self.at.0, self.nverts), self.frames.frame(self.at.1, self.nverts));
        let mut out = self.out.iter_mut();
        let (mut body, mut hull) = (Vec::new(), Vec::new());
        for p in &self.parts {
            let whole = p.chunks.len() == 1 && p.chunks[0].0.is_empty();
            let has_outline = p.outline > 0.0;
            let own_hull = has_outline && !self.share;
            let (b, h) = if whole { (out.next().unwrap(), if own_hull { out.next().unwrap() } else { &mut hull }) } else { body.clear(); hull.clear(); (&mut body, &mut hull) };
            let of = has_outline.then(|| Hull { of: &p.vout, all: (p.outline_color, p.outline), color: self.outline_color, scale: self.outline_scale, out: own_hull.then_some(h) });
            pose_part(&self.frames, &pose0[p.voff..][..p.vcount], &pose1[p.voff..][..p.vcount], &p.uv[..p.vcount], &self.look, b, of);
            if !whole {
                for (vs, _) in p.chunks.iter() {
                    out.next().unwrap().extend(vs.iter().map(|&v| body[v as usize]));
                    if own_hull { out.next().unwrap().extend(vs.iter().map(|&v| hull[v as usize])); }
                }
            }
        }
    }
}
/// The jobs not handed to the pool yet, their vertices, and how many were since the last `draw_gathered`.
#[derive(Default)]
struct Later { jobs: Vec<PoseJob>, vertices: usize, count: u32 }
thread_local! { static LATER: std::cell::RefCell<Later> = Default::default(); }
/// Set for some frames by `frame_parts` with RRBTD6_ALT_POOL: with and without the pool in the same run.
pub static POOL_OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// What the threads do: poses, then the copies of all gathered meshes into the batch.
enum Job { Pose(PoseJob), Copy(Vec<macroquad::MeshCopy>) }
impl Job {
    fn run(&mut self) {
        match self {
            Job::Pose(p) => p.run(),
            // SAFETY: `draw_meshes_shared` waits for them before it goes on.
            Job::Copy(c) => c.iter().for_each(|c| unsafe { c.run() }),
        }
    }
}
/// As `POOL_OFF`, for the copies alone (RRBTD6_ALT_COPY).
pub static COPY_OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// `draw_meshes`, its copies into the batch shared among the threads.
fn draw_meshes_shared(sh: &Shaders, outlines: &[&[PosedMesh]], meshes: &[&[PosedMesh]]) {
    use std::sync::atomic::Ordering::Relaxed;
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let on = *ON.get_or_init(|| std::env::var_os("RRBTD6_NO_DRAWCOPY").is_none()) && !COPY_OFF.load(Relaxed) && !POOL_OFF.load(Relaxed);
    let Some(pool) = pose_threads().filter(|_| on) else { return draw_meshes(sh, outlines, meshes) };
    // SAFETY: the meshes are borrowed until the end, nothing is drawn, and `join` returns when every copy is done.
    let copies = unsafe {
        get_internal_gl().quad_gl.copy_later();
        draw_meshes(sh, outlines, meshes);
        get_internal_gl().quad_gl.take_copies()
    };
    // (About 80 KB each; a few models alone are not worth waking a thread for.)
    const EACH: usize = 2048;
    let total: usize = copies.iter().map(|c| c.vertices()).sum();
    if total < 2 * EACH { return Job::Copy(copies).run(); }
    let (mut jobs, mut part, mut n) = (Vec::with_capacity(total / EACH + 1), Vec::new(), 0);
    for c in copies {
        n += c.vertices();
        part.push(c);
        if n >= EACH { jobs.push(Job::Copy(std::mem::take(&mut part))); n = 0; }
    }
    jobs.push(Job::Copy(part));
    pool.send(jobs);
    pool.join();
}
fn pose_threads() -> Option<&'static crate::draw_pool::Pool<Job>> {
    static POOL: std::sync::OnceLock<Option<&'static crate::draw_pool::Pool<Job>>> = std::sync::OnceLock::new();
    *POOL.get_or_init(|| { let n = crate::draw_pool::workers(); (n > 0).then(|| crate::draw_pool::Pool::start(n, Job::run)).flatten() })
}
fn send_later() {
    if let Some(pool) = pose_threads().filter(|_| !POOL_OFF.load(std::sync::atomic::Ordering::Relaxed)) { LATER.with(|l| { let mut l = l.borrow_mut(); l.vertices = 0; if !l.jobs.is_empty() { pool.send(l.jobs.drain(..).map(Job::Pose)); } }); }
}
/// Whether an outline and its body use one set of vertices (RRBTD6_NO_MESHSHARE: each has its own).
fn sharing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RRBTD6_NO_MESHSHARE").is_none()
        // (Elsewhere a draw's vertices are sent with it, those of its whole batch.)
        && matches!(unsafe { get_internal_gl() }.quad_context.info().backend, macroquad::miniquad::Backend::OpenGl))
        && !SHARE_OFF.load(std::sync::atomic::Ordering::Relaxed)
}
/// As `POOL_OFF`, for `sharing` (RRBTD6_ALT_SHARE).
pub static SHARE_OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The vertices of everything `meshes_later` promised, put into the outlines and bodies (dropped without any).
fn collect_later(outlines: &mut [Vec<PosedMesh>], bodies: &mut [Vec<PosedMesh>]) {
    if LATER.with(|l| std::mem::take(&mut l.borrow_mut().count)) == 0 { return; }
    send_later();
    let mut done = pose_threads().map_or(Vec::new(), |pool| pool.join());
    // (Without the threads: all of them, here.)
    for mut job in LATER.with(|l| { let mut l = l.borrow_mut(); l.vertices = 0; std::mem::take(&mut l.jobs) }) {
        job.run();
        done.push(Job::Pose(job));
    }
    // A body whose outline isn't drawn, or whose material (a mod's) reads the vertex colour, needs its own after all.
    let modded = (0..3).any(|c| crate::mod_shaders::model_override(c).is_some());
    let drawn: std::collections::HashSet<(u32, u32)> = outlines.iter().flatten().filter_map(|m| m.shared).collect();
    for m in bodies.iter_mut().flatten() {
        let Some(at) = m.shared.filter(|at| modded || !drawn.contains(at)) else { continue };
        if let Job::Pose(p) = &done[at.0 as usize] {
            m.vertices = p.out[at.1 as usize].iter().map(|v| Vertex { color: [255; 4], normal: v.normal.truncate().extend(0.0), ..*v }).collect();
        }
        m.shared = None;
    }
    for m in outlines.iter_mut().chain(bodies).flatten() {
        if let Some((job, k)) = m.owed.take() { if let Job::Pose(p) = &mut done[job as usize] { m.vertices = std::mem::take(&mut p.out[k as usize]); } }
    }
}

/// How `pose_plain` shows a part: between the two frames, turned (sine, cosine), scaled, placed, coloured.
struct PlainLook {
    u: f32,
    turn: (f32, f32),
    scale: f32,
    pos: [f32; 3],
    color: [u8; 4],
}
/// The outline hull made beside it: each vertex's colour and width (`all` where it has none of its own).
struct Hull<'a> {
    of: &'a [([u8; 4], f32)],
    all: ([u8; 4], f32),
    color: Option<[u8; 4]>,
    scale: f32,
    /// None: they are the body's own vertices, which take the colour and width (`PosedMesh::shared`).
    out: Option<&'a mut Vec<Vertex>>,
}
/// RRBTD6_NO_SIMDPOSE: a vertex's numbers one by one, as on other processors.
#[cfg(target_arch = "x86_64")]
fn simd_pose() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RRBTD6_NO_SIMDPOSE").is_none()) && !OLD_POSE.load(std::sync::atomic::Ordering::Relaxed)
}
/// Set for some frames by `frame_parts` with RRBTD6_ALT_POSE: both loops measured in the same run.
pub static OLD_POSE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// `meshes_inner`'s loop for a part without steps of its own, a vertex's three axes at once: the same operations in the same order,
/// so the same bits (test `plain_poses_are_the_same_either_way`). SSE2, which every x86-64 processor has.
#[cfg(target_arch = "x86_64")]
fn pose_plain(f: &Frames, a: &[QVert], b: &[QVert], uv: &[Vec2], look: &PlainLook, out: &mut Vec<Vertex>, mut hull: Option<Hull>) {
    use std::arch::x86_64::*;
    const { assert!(std::mem::size_of::<QVert>() == 10) };
    // SAFETY: SSE2 is part of x86-64. The loads take a QVert's own 10 bytes (8 from its start, 4 from its sixth).
    unsafe {
        let (s, co) = look.turn;
        let (vu, vv) = (_mm_set1_ps(look.u), _mm_set1_ps(1.0 - look.u));
        let lo = _mm_setr_ps(f.lo[0], f.lo[1], f.lo[2], 0.0);
        let step = _mm_setr_ps(f.step[0], f.step[1], f.step[2], 0.0);
        let (keep, cross) = (_mm_setr_ps(co, 1.0, co, 0.0), _mm_setr_ps(s, 0.0, -s, 0.0));
        let (scale, pos) = (_mm_set1_ps(look.scale), _mm_setr_ps(look.pos[0], look.pos[1], look.pos[2], 0.0));
        // (`gl`: z the other way.)
        let flip = _mm_setr_ps(0.0, 0.0, -0.0, 0.0);
        let (part, zero, inf) = (_mm_set1_ps(1.0 / 127.0), _mm_setzero_si128(), _mm_set1_ps(f32::INFINITY));
        let turn = |v: __m128| _mm_add_ps(_mm_mul_ps(v, keep), _mm_mul_ps(_mm_shuffle_ps::<0b11_00_01_10>(v, v), cross));
        out.extend(a.iter().zip(b).zip(uv).enumerate().map(|(k, ((a, b), &uv))| {
            let (qa, qb) = (a as *const QVert as *const u8, b as *const QVert as *const u8);
            let place = |q: *const u8| _mm_cvtepi32_ps(_mm_unpacklo_epi16(_mm_loadl_epi64(q as *const __m128i), zero));
            // (The signed bytes at the top of each lane, then shifted down.)
            let dir = |q: *const u8| {
                let w = _mm_unpacklo_epi8(zero, _mm_cvtsi32_si128((q.add(6) as *const i32).read_unaligned()));
                _mm_cvtepi32_ps(_mm_srai_epi32::<24>(_mm_unpacklo_epi16(zero, w)))
            };
            let p = _mm_add_ps(lo, _mm_mul_ps(_mm_add_ps(_mm_mul_ps(place(qa), vv), _mm_mul_ps(place(qb), vu)), step));
            let p = _mm_xor_ps(_mm_add_ps(_mm_mul_ps(turn(p), scale), pos), flip);
            let n = _mm_mul_ps(_mm_add_ps(_mm_mul_ps(dir(qa), vv), _mm_mul_ps(dir(qb), vu)), part);
            let n = _mm_xor_ps(turn(n), flip);
            // (`normalize_or_zero`: x² + y² + z² in that order, nothing where its root is 0.)
            let q = _mm_mul_ps(n, n);
            let l = _mm_add_ss(_mm_add_ss(q, _mm_shuffle_ps::<1>(q, q)), _mm_movehl_ps(q, q));
            let r = _mm_div_ss(_mm_set_ss(1.0), _mm_sqrt_ss(l));
            let r = _mm_and_ps(r, _mm_cmplt_ss(r, inf));
            let mut n4 = [0.0f32; 4];
            _mm_storeu_ps(n4.as_mut_ptr(), _mm_mul_ps(n, _mm_shuffle_ps::<0>(r, r)));
            let mut p4 = [0.0f32; 4];
            _mm_storeu_ps(p4.as_mut_ptr(), p);
            let position = vec3(p4[0], p4[1], p4[2]);
            if let Some(h) = &mut hull {
                let (col, w) = h.of.get(k).copied().unwrap_or(h.all);
                let v = Vertex { position, uv: Vec2::ZERO, color: h.color.unwrap_or(col), normal: vec4(n4[0], n4[1], n4[2], w * h.scale) };
                match &mut h.out { Some(out) => out.push(v), None => return Vertex { uv, ..v } }
            }
            Vertex { position, uv, color: look.color, normal: vec4(n4[0], n4[1], n4[2], 0.0) }
        }));
    }
}

/// Offline migration uses the exact existing runtime quantizer, including its
/// f32 arithmetic and rounding. This does not add another quality reduction.
pub(crate) fn write_runtime_quantized(source:&[u8],writer:&mut impl std::io::Write)
    ->std::io::Result<([f32;3],[f32;3],blake3::Hash)> {
    let (lo,hi)=Frames::float_bounds(source);
    let frames=Frames::from_f32(source);
    let mut hash=blake3::Hasher::new();
    let mut bytes=Vec::with_capacity(1024*1024+10);
    for v in frames.q {
        for p in v.p {bytes.extend_from_slice(&p.to_le_bytes());}
        bytes.extend(v.n.map(|x|x as u8));bytes.push(0);
        if bytes.len()>=1024*1024 {hash.update(&bytes);writer.write_all(&bytes)?;bytes.clear();}
    }
    hash.update(&bytes);writer.write_all(&bytes)?;
    Ok((lo,hi,hash.finalize()))
}

/// A texture read while staging: decoded unless another model has it or the game's compressed data (.bct) is there to upload.
fn stage_tex(path: std::path::PathBuf) -> Option<StagedTex> {
    let key = crate::render3d::tex_key(&path, model_mips())?;
    let claimed = crate::render3d::claim_tex(&key);
    let img = if claimed && crate::render3d::bct_path(&path).is_none() { decode(&path) } else { None };
    Some(StagedTex { key, path, img, claimed })
}

fn decode(path: &Path) -> Option<Image> {
    Image::from_file_with_format(&std::fs::read(path).ok()?, None).ok()
}

/// When a display's first idle began, `now` being its tower's clock: with the tower, else now. (A comparison with a recording,
/// RRBTD6_VISUAL_START, makes every display anew the step before their first picture: real idles are at 0 there.)
fn first_idle(now: f32) -> f32 {
    if now < 0.1 { 0.0 } else if crate::particles::visual_seed().is_some() { now - 1.0 / 60.0 } else { now }
}

/// A body's texture repeats (Unity's Wrap Mode; every tower's does) where its coordinates leave the picture: Joan of Arc Adora's gold is a
/// second set beside the blue one, a whole picture further.
fn repeating(tex: Option<Texture2D>, uv: &[Vec2]) -> Option<Texture2D> {
    if let Some(t) = tex.as_ref().filter(|_| uv.iter().any(|v| v.min_element() < -0.01 || v.max_element() > 1.01)) {
        unsafe { get_internal_gl() }.quad_context.texture_set_wrap(t.raw_miniquad_id(), miniquad::TextureWrap::Repeat, miniquad::TextureWrap::Repeat);
    }
    tex
}

/// A staged texture on the GPU, over several frames.
async fn upload_staged(tex:Option<StagedTex>)->Option<Texture2D>{
    let mut t=tex?;
    if let Some(texture)=crate::render3d::cached_tex(&t.key).or_else(||crate::render3d::cache_tex_bct(&t.key,&t.path)){return Some(texture);}
    let img=match t.img.take(){Some(img)=>Some(img),None=>{let path=t.path.clone();crate::load_work::spawn(move||decode(&path)).await}};
    Some(crate::render3d::cache_tex_cooperative(&t.key,&img?).await)
}

/// RRBTD6_REAL_PICKS="step pick,..." (visual_bench.py): what the real game's random picks were in a recording (which of the Spirit's attacks
/// follows the throw at that step).
fn real_picks(step: u64) -> Option<usize> {
    static AT: std::sync::OnceLock<Vec<(u64, usize)>> = std::sync::OnceLock::new();
    let at = AT.get_or_init(|| {
        let v = std::env::var("RRBTD6_REAL_PICKS").unwrap_or_default();
        v.split(',').filter_map(|x| x.split_once(' ')).filter_map(|(s, t)| Some((s.parse().ok()?, t.parse().ok()?))).collect()
    });
    at.iter().find(|a| a.0.abs_diff(step) <= 1).map(|a| a.1)
}

impl AnimModel {
    pub async fn load(dir: &Path) -> Option<Self> {
        let path = dir.to_owned();
        let staged = crate::load_work::spawn(move || Self::stage(&path)).await?;
        Some(Self::from_staged_cooperative(staged).await)
    }

    /// The textures of these parts, and what the rig's clips change them to, repeat where a part reads past their edge.
    fn repeat_textures(parts: &[Part], rig_tex: &[Option<Texture2D>]) {
        for p in parts.iter().filter(|p| p.fx_spec.is_none()) {
            for t in p.tex.iter().chain(rig_tex.iter().flatten()) { crate::render3d::repeat_past_edge(t, p.uv.iter().copied()); }
        }
    }

    /// Uploads a staged model's textures (mipmapped, as `load` always did).
    pub fn from_staged(st: Staged) -> Self {
        let parts = st
            .parts
            .into_iter()
            .map(|p| Part {
                tex: repeating(p.tex.and_then(|t| crate::render3d::cache_tex(&t.key, t.img.as_ref(), &t.path)), &p.uv),
                voff: p.voff,
                vcount: p.vcount,
                uv: p.uv,
                chunks: p.chunks,
                outline: p.outline,
                outline_color: p.outline_color,
                vout: p.vout,
                blink_only: p.blink_only,
                cull: p.cull,
                bare: p.bare,
                fx_spec: p.fx_spec,
                spin: p.spin,
                toggle: p.toggle,
                index: p.index,
                off: false,
            })
            .collect::<Vec<_>>();
        let boss = st.rig.is_some();
        let fx = parts.iter().map(|p| p.fx_spec.as_ref().and_then(|s| make_fx(s, if boss { CullFace::Nothing } else { p.cull }))).collect();
        let shadow = st.shadow.into_iter().map(|s| Shadow { tex: upload_shadow(&s.tex), size: s.size, pos: s.pos }).collect();
        let rig_fx = Self::rig_shaders(&st.rig);
        let rig_tex = st.rig_tex.into_iter().map(|t| t.and_then(|t| crate::render3d::cache_tex(&t.key, t.img.as_ref(), &t.path))).collect::<Vec<_>>();
        Self::repeat_textures(&parts, &rig_tex);
        Self { rig: st.rig.map(|r| r.1), rig_tex, rig_fx, rig_pose: None, part_raise: Vec::new(), shadow, parts, fx, clips: st.clips, nverts: st.nverts, frames: st.frames, attach: st.attach, inner: st.inner, turns: st.turns, inner_age: None, inner_at: 0.0, triggered: Vec::new(), states: st.states, state_flags: st.state_flags, timeline: st.timeline, legacy_scratch:(!pose_reuse_enabled()).then(Default::default),tilt: None, mirror_x: false, blend: None }
    }

    /// The rig's materials with a shader of their own.
    fn rig_shaders(rig: &Option<(std::path::PathBuf, std::sync::Arc<crate::boss_look::Rig>)>) -> Vec<Option<std::rc::Rc<crate::fx::Fx>>> {
        rig.iter().flat_map(|(dir, r)| r.materials.iter().map(|m| m["shader_file"].is_string().then(|| make_fx(&std::sync::Arc::new((dir.clone(), m.clone())), CullFace::Nothing)).flatten())).collect()
    }

    async fn from_staged_cooperative(st:Staged)->Self{
        let mut budget=crate::load_work::Budget::new();let mut parts=Vec::with_capacity(st.parts.len());
        for p in st.parts{
            let tex=repeating(upload_staged(p.tex).await,&p.uv);
            parts.push(Part{
                tex,
                voff:p.voff,vcount:p.vcount,uv:p.uv,chunks:p.chunks,outline:p.outline,
                outline_color:p.outline_color,vout:p.vout,blink_only:p.blink_only,cull:p.cull,bare:p.bare,fx_spec:p.fx_spec,spin:p.spin,toggle:p.toggle,index:p.index,off:p.off,
            });budget.checkpoint().await;
        }
        let boss=st.rig.is_some();
        let fx=parts.iter().map(|p|p.fx_spec.as_ref().and_then(|s|make_fx(s,if boss{CullFace::Nothing}else{p.cull}))).collect();
        let mut shadow=Vec::new();for s in st.shadow{let tex=upload_shadow_cooperative(&s.tex).await;shadow.push(Shadow{tex,size:s.size,pos:s.pos});}
        let rig_fx=Self::rig_shaders(&st.rig);
        let mut rig_tex=Vec::new();for t in st.rig_tex{rig_tex.push(upload_staged(t).await);budget.checkpoint().await;}
        Self::repeat_textures(&parts,&rig_tex);
        Self{rig:st.rig.map(|r|r.1),rig_tex,rig_fx,rig_pose:None, part_raise: Vec::new(),shadow,parts,fx,clips:st.clips,nverts:st.nverts,frames:st.frames,attach:st.attach,inner:st.inner,turns:st.turns,inner_age:None, inner_at:0.0, triggered:Vec::new(),states:st.states,state_flags:st.state_flags,timeline:st.timeline,legacy_scratch:(!pose_reuse_enabled()).then(Default::default),tilt:None,mirror_x:false,blend:None}
    }

    /// Reads and decodes a model directory without touching the GPU (safe off the main thread).
    pub fn stage(dir: &Path) -> Option<Staged> {
        let flat = if dir.join("meta.json").is_file() { None } else { Some(flat_model(dir)?) };
        let (meta, vb, ib) = match &flat {
            Some((meta, vb, ib, _)) => (meta.clone(), vb.clone(), ib.clone()),
            None => (serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(dir.join("meta.json")).ok()?).ok()?,
                crate::packed::read(&dir.join("verts.bin")).map_err(|e| eprintln!("model {}: verts.bin: {e}", dir.display())).ok()?,
                crate::packed::read(&dir.join("idx.bin")).map_err(|e| eprintln!("model {}: idx.bin: {e}", dir.display())).ok()?),
        };
        let anims = meta["anims"].as_array()?;
        // anim_q.bin (tools/assets/compact_anims.py): per vertex per frame 3 x u16 position in the
        // meta "quant" box, 3 x i8 normal, 1 pad; else the original f32 anim.bin.
        let quant = meta.get("quant").and_then(|q| {
            let v = |k: &str| -> Option<[f32; 3]> {
                let a = q[k].as_array()?;
                Some([0, 1, 2].map(|i| a.get(i).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32))
            };
            Some((v("min")?, v("max")?))
        });
        let frame_count = anims.iter().try_fold(0u64, |end, a| {
            Some(end.max(a["offset"].as_u64()?.checked_add(a["frames"].as_u64()?)?))
        })?;
        let nverts = meta["vertex_count"].as_u64()? as usize;
        (frame_count as usize).checked_mul(nverts)?.checked_mul(24)?;
        let frames = match flat.map_or_else(|| load_frames(dir, quant, nverts, frame_count as usize), |f| Ok(shared_frames_for_model(&f.3, None, nverts))) {
            Ok(frames) => frames,
            Err(e) => {
                eprintln!("model {}: animation data: {e}", dir.display());
                return None;
            }
        };
        let ob = crate::packed::read(&dir.join("outline.bin")).unwrap_or_default();
        let f = |b: &[u8], o: usize| f32::from_le_bytes(b[o..o + 4].try_into().unwrap());
        let mut parts = Vec::new();
        // Spinning parts by their meta.json index (spin.json).
        let spins: std::collections::HashMap<usize, (f32, f32)> = std::fs::read_to_string(dir.join("spin.json")).ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .and_then(|v| v["parts"].as_array().map(|a| a.iter().filter_map(|e| Some((e["index"].as_u64()? as usize, (e["rps"].as_f64()? as f32, e["start"].as_f64()? as f32)))).collect()))
            .unwrap_or_default();
        // Parts the game switches by a curve (toggle.json): the runway and helipad lights.
        let toggles: std::collections::HashMap<usize, std::sync::Arc<Toggle>> = std::fs::read_to_string(dir.join("toggle.json")).ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .and_then(|v| v["parts"].as_array().map(|a| a.iter().filter_map(|e| {
                let keys: Vec<[f32; 4]> = e["keys"].as_array()?.iter().filter_map(|k| { let k = k.as_array()?; Some([k.first()?.as_f64()? as f32, k.get(1)?.as_f64()? as f32, k.get(2)?.as_f64()? as f32, k.get(3)?.as_f64()? as f32]) }).collect();
                Some((e["index"].as_u64()? as usize, std::sync::Arc::new(Toggle { dur: e["dur"].as_f64()? as f32, keys })))
            }).collect()))
            .unwrap_or_default();
        for (part_index, p) in meta["parts"].as_array()?.iter().enumerate() {
            let (voff, vcount) = (p["voff"].as_u64()? as usize, p["vcount"].as_u64()? as usize);
            let (ioff, icount) = (p["ioff"].as_u64()? as usize, p["icount"].as_u64()? as usize);
            // A part past the end of its data or the model's vertices (a truncated or stale
            // export): the model doesn't load (indexing past the end panicked, here or per frame).
            let end = |off: usize, count: usize, size: usize| off.checked_add(count).and_then(|n| n.checked_mul(size));
            if end(voff, vcount, 20).is_none_or(|e| e > vb.len()) || end(ioff, icount, 4).is_none_or(|e| e > ib.len()) || voff + vcount > nverts {
                eprintln!("model {}: part {part_index} lies past the end of its data", dir.display());
                return None;
            }
            let uv: Vec<Vec2> = (0..vcount).map(|k| vec2(f(&vb, (voff + k) * 20 + 12), 1.0 - f(&vb, (voff + k) * 20 + 16))).collect();
            let idx: Vec<u16> = (0..icount)
                .map(|k| u32::from_le_bytes(ib[(ioff + k) * 4..(ioff + k) * 4 + 4].try_into().unwrap()) as u16)
                .collect();
            if idx.iter().any(|&i| i as usize >= vcount) {
                eprintln!("model {}: part {part_index} has indices past its vertices", dir.display());
                return None;
            }
            let tex = p["texture"].as_str().and_then(|t| stage_tex(dir.join(t)));
            // An untextured quad with no exported shader (an old export's effect plane) is left out: plain, it would be a
            // white square. (No tower, bloon or boss export has one now.)
            let fx_spec = p["shader_file"].is_string().then(|| std::sync::Arc::new((dir.to_path_buf(), p.clone())));
            if tex.is_none() && vcount <= 4 && fx_spec.is_none() {
                continue;
            }
            let oc = p["outline_color"].as_array();
            let outline_color = match oc {
                Some(c) => [0, 1, 2, 3].map(|i| (c.get(i).and_then(|x| x.as_f64()).unwrap_or(0.0).clamp(0.0, 1.0) * 255.0) as u8),
                None => [30, 20, 15, 255],
            };
            let name = p["name"].as_str().unwrap_or("");
            let outline = p["outline"].as_f64().unwrap_or(0.0) as f32;
            // Baked "Flat_" parts (no material _Outline): NinjaKiwi/SimpleUnlitOutline's
            // BAKED_MESHES outline pass (DXBC) pushes out by vertex alpha x _OutlineColor.a and
            // colours with the vertex rgb. export_animated.py stored alpha x 0.97 (an earlier
            // guess at the width), so that factor is swapped for the material's alpha here.
            let baked_k = if outline == 0.0 {
                oc.and_then(|c| c.get(3)).and_then(|a| a.as_f64()).unwrap_or(1.0) as f32 / 0.97
            } else {
                1.0
            };
            let vout: Vec<([u8; 4], f32)> = if ob.len() >= (voff + vcount) * 16 {
                (0..vcount)
                    .map(|k| {
                        let o = (voff + k) * 16;
                        let c = |i: usize| (f(&ob, o + i * 4).clamp(0.0, 1.0) * 255.0) as u8;
                        ([c(0), c(1), c(2), 255], f(&ob, o + 12) * baked_k)
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let chunks: std::sync::Arc<[Chunk]> = split_chunks(&idx, vcount).into_iter().map(|(v,i)|(v,i.into())).collect();
            parts.push(Part {
                // Eyelid meshes ("MonkeyEyelidsGeo", "Blink", "EngineerBlink", "NinjaEyeBlinkGeo",
                // "MermonkeyEyelid"...): shown only while blinking.
                // Wizard and Super Monkey name theirs "LOD_1": the blink material gives them away.
                // (Only there: the Buccaneer's body, "MonkeyBodyGEO" / "MonkeyGeo", wears
                // "BuccaneerMonkeyBlink" and is always shown: the home Halloween pop-up, Hot Shot.)
                // (The Alchemist's big blue monkey and the pet kangaroo: EyesBlink.eyeMeshRenderer in their prefabs. Every other one of the
                // game's, 890 in all on 2026-12-30, has a name the rule takes.)
                blink_only: {
                    let n = name.to_lowercase();
                    let m = p["material"].as_str().unwrap_or("").to_lowercase();
                    n.contains("eyelid") || n.contains("blink") || ["alchemisttransformationgeo", "closedeyemesh"].contains(&n.as_str()) || ((n == "lod_1" || n.contains("eye")) && m.contains("blink")) // ("SheRaEyeGEO")
                },
                voff,
                vcount,
                uv: uv.into(),
                chunks,
                tex,
                outline: vout.iter().map(|v| v.1).fold(outline, f32::max),
                outline_color,
                vout: vout.into(),
                cull: cull_face(&p["cull"]),
                bare: p["stencil"].as_bool() == Some(false),
                fx_spec,
                spin: spins.get(&part_index).copied(),
                toggle: toggles.get(&part_index).cloned(),
                index: part_index,
                off: false,
            });
        }
        let clips: Vec<Clip> = anims
            .iter()
            .map(|a| Clip {
                name: a["name"].as_str().unwrap_or("").to_string(),
                // (At least one: frame indices are taken modulo it.)
                frames: (a["frames"].as_u64().unwrap_or(1) as usize).max(1),
                fps: a["fps"].as_f64().unwrap_or(60.0) as f32,
                looping: a["loop"].as_bool().unwrap_or(false),
                // (A clip of no frames at the very end shows the last one there is.)
                offset: (a["offset"].as_u64().unwrap_or(0) as usize).min((frame_count as usize).saturating_sub(1)),
                duration: a["duration"].as_f64().unwrap_or(1.0) as f32,
                place: a["role"] == "place",
                role: a["role"].as_str().unwrap_or("").to_string(),
                weight: a["weight"].as_f64().unwrap_or(0.0) as f32,
                empty: a["empty"] == true,
            })
            .collect();
        // (No clip: nothing to pose it with; drawing indexed clip 0.)
        if clips.is_empty() {
            eprintln!("model {}: no clips", dir.display());
            return None;
        }
        // (No frame at all: a clip plays at least one.)
        if frame_count == 0 {
            eprintln!("model {}: no frames", dir.display());
            return None;
        }
        // ("shadow": the first alone, exports before "shadows".)
        let shadow = meta["shadows"].as_array().cloned().unwrap_or_else(|| meta["shadow"].is_object().then(|| meta["shadow"].clone()).into_iter().collect());
        let shadow = shadow.iter().filter_map(|s| {
            let tex = decode(&dir.join(s["file"].as_str().unwrap_or("shadow.png")))?;
            let pos = s["pos"].as_array().map_or([0.0; 3], |p| [0, 1, 2].map(|i| p.get(i).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32));
            let size = s["size"].as_f64().unwrap_or(0.0) as f32;
            Some(Shadow { tex, size: [size, s["size_z"].as_f64().map_or(size, |v| v as f32)], pos })
        }).collect();
        let attach = meta["attach"].as_array().filter(|a| !a.is_empty()).and_then(|a| {
            let paths: Vec<String> = a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect();
            let total: usize = anims.iter().filter_map(|a| Some(a["offset"].as_u64()? as usize + a["frames"].as_u64()? as usize)).max()?;
            // Boss models keep it compressed (export_bosses.py): it's most of their size.
            let b = match std::fs::read(dir.join("attach.bin.zst")) {
                Ok(packed) => zstd::stream::decode_all(&packed[..]).ok()?,
                Err(_) => std::fs::read(dir.join("attach.bin")).ok()?,
            };
            (b.len() == total * paths.len() * 48).then(|| {
                let mats = b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
                std::sync::Arc::new(Attach { paths, mats })
            })
        });
        let states: Vec<Option<String>> = std::fs::read_to_string(dir.join("states.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let state_flags: Vec<[i32; 3]> = std::fs::read_to_string(dir.join("state_flags.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        // (The Master Builder's thrown sentries never play the unfolding: Sentry@Idle from the throw's first step in all 18 real captures.)
        let folded = dir.components().any(|c| c.as_os_str().to_str().is_some_and(|n| n.starts_with("MasterBuilderSentry") && n.ends_with("Projectile")));
        let timeline = meta.get("timeline").filter(|t| t.is_object() && !folded).and_then(|t| {
            let clip = |k: &str| t[k].as_str().and_then(|n| clips.iter().position(|c: &Clip| c.name == n));
            let f = |k: &str, d: f64| t[k].as_f64().unwrap_or(d) as f32;
            Some(Timeline {
                intro: clip("intro"),
                last: clip("final")?,
                entry: f("entry", 0.0),
                offset: f("offset", 0.0),
                speed: f("speed", 1.0),
                random_start: t["random_start"].as_bool().unwrap_or(false),
                states: t["states"].as_object().map_or_else(Vec::new, |s| {
                    s.iter().filter_map(|(n, names)| Some((n.parse().ok()?, names.as_array()?.iter().filter_map(|n| clips.iter().position(|c: &Clip| Some(c.name.as_str()) == n.as_str())).collect()))).collect()
                }),
            })
        });
        let inner = Inner::load(dir, &meta["parts"], frame_count as usize).map(std::sync::Arc::new);
        let rig = crate::boss_look::Rig::load(dir, &meta["parts"]);
        // (A boss's rig turns them itself.)
        let turns = if rig.is_some() { None } else { Turns::load(dir, &meta["parts"], frame_count as usize).map(std::sync::Arc::new) };
        let rig_tex = rig.iter().flat_map(|r| &r.materials).map(|m| m["texture"].as_str().and_then(|t| stage_tex(dir.join(t)))).collect();
        let rig = rig.map(|r| (dir.to_path_buf(), std::sync::Arc::new(r)));
        Some(Staged { rig, rig_tex, shadow, parts, clips, nverts, frames, attach, inner, turns, states, state_flags, timeline })
    }

    pub fn vertex_count(&self) -> usize {
        self.nverts
    }

    /// Whether the export has attach.bin (joints carrying particle systems).
    /// Every part with NinjaKiwi/SimpleUnlitOutline's outline of this colour (0..255), full width.
    pub fn with_outline(mut self, rgb: [u8; 3]) -> Self {
        for p in &mut self.parts {
            p.outline = 1.0;
            p.vout = vec![([rgb[0], rgb[1], rgb[2], 255], 1.0); p.vcount].into();
        }
        self
    }

    /// Whether some of its parts only move when a shot calls them.
    pub fn has_triggered(&self) -> bool {
        self.turns.as_deref().is_some_and(|t| t.triggers.iter().any(|c| c.is_some()))
    }

    /// Those parts at step `now`, for the next draws: `st` is the display's own, `log` what its shots called at which step.
    pub fn run_triggers(&mut self, st: &mut Triggered, log: &[(u64, i32)], now: u64) {
        self.triggered = self.turns.as_deref().map(|t| t.run(st, log, now)).unwrap_or_default();
    }

    pub fn has_attach(&self) -> bool {
        self.attach.is_some()
    }

    /// The frames clip `c` at `t` seconds blends, as `meshes` picks them.
    fn frame_pair(&self, c: usize, t: f32) -> (usize, usize, f32) {
        let clip = &self.clips[c];
        let ft = t * clip.fps;
        if clip.looping {
            let n = clip.frames as f32;
            let x = ft.rem_euclid(n);
            let a = x.floor() as usize % clip.frames;
            (clip.offset + a, clip.offset + (a + 1) % clip.frames, x.fract())
        } else {
            let x = ft.clamp(0.0, (clip.frames - 1) as f32);
            let a = x.floor() as usize;
            (clip.offset + a, clip.offset + (a + 1).min(clip.frames - 1), x.fract())
        }
    }

    /// The particle-system transforms' world matrices (prefab-root space, Unity axes) at clip `c`,
    /// `t` seconds, blended between frames as the vertices are and with the model's tilt.
    pub fn attach_mats(&self, c: usize, t: f32) -> Vec<(&str, Mat4)> {
        let Some(at) = &self.attach else { return Vec::new() };
        if c >= self.clips.len() {
            return Vec::new();
        }
        let (f0, f1, u) = self.frame_pair(c, t);
        let n = at.paths.len();
        // (A node on an inner player's rig goes with that clip, not the body's: the flames on Circus Gwendolin's hat bells, real
        // skin_Gwendolin_CircusGwendolin_l20 120.)
        let own = self.inner.as_ref().map(|i| i.attach_mats(self.inner_at, (f0, f1, u))).unwrap_or_default();
        let tilt = self.tilt.map_or(Mat4::IDENTITY, |(p, r, k)| {
            // `tilted`: scale, pitch (y, z), then roll about z (x, y).
            let roll = Mat4::from_cols(vec4(r.cos(), r.sin(), 0.0, 0.0), vec4(-r.sin(), r.cos(), 0.0, 0.0), Vec4::Z, Vec4::W);
            let pitch = Mat4::from_cols(Vec4::X, vec4(0.0, p.cos(), -p.sin(), 0.0), vec4(0.0, p.sin(), p.cos(), 0.0), Vec4::W);
            roll * pitch * Mat4::from_scale(Vec3::splat(k))
        });
        at.paths
            .iter()
            .enumerate()
            .map(|(j, path)| {
                let m = |f: usize| -> [f32; 12] {
                    let o = (f * n + j) * 12;
                    std::array::from_fn(|i| at.mats.get(o + i).copied().unwrap_or(0.0))
                };
                let (a, b) = (m(f0), m(f1));
                let mat = own.iter().find(|o| o.0 == path).map_or_else(|| mat34(&std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)), |o| o.1);
                (path.as_str(), tilt * mat)
            })
            .collect()
    }

    /// Draws the ground shadows flat under the tower at Unity `pos`, turned with it.
    pub fn draw_shadow(&self, pos: [f32; 3], yaw: f32) { self.shadow_at(pos, yaw, true) }

    /// An attack display's own shadow: on the ground only, not among those drawn again over the separate displays. It lies inside its
    /// display's sorting group, under the display itself (real gap_2_tier_DartlingGunner_c: the gunner's helmet is not darkened).
    pub fn draw_display_shadow(&self, pos: [f32; 3], yaw: f32) { self.shadow_at(pos, yaw, false) }

    fn shadow_at(&self, pos: [f32; 3], yaw: f32, over_displays: bool) {
        let (sn, co) = yaw.sin_cos();
        let k = display_scale();
        for s in &self.shadow {
            let (x, z) = ((s.pos[0] * co + s.pos[1] * sn) * k, (-s.pos[0] * sn + s.pos[1] * co) * k);
            // (0.3 over the ground, on the screen where its own height puts it.)
            let up = (s.pos[2] * k - 0.3) / 3f32.sqrt();
            let (at, size) = ([pos[0] + x, pos[1] + 0.3, pos[2] + z + up], [s.size[0] * k, s.size[1] * k]);
            crate::render3d::flat_sprite(&s.tex, at[0], at[1], at[2], size[0], size[1], [0.5, 0.5], [sn, co]);
            if over_displays { SHADOWS.with(|v| v.borrow_mut().push((s.tex.clone(), at, size, [sn, co]))); }
        }
    }

    /// The throw clip: "Attack", "CrossbowAttack", "JuggernautAttack", ...
    pub fn attack_clip(&self) -> Option<usize> {
        self.attack_clip_n(0)
    }

    /// The attack clips: those named "...Attack"; else any clip with "Attack" in its name that
    /// isn't an idle (Dartling's "RocketAttack1-4", "MAD@AttackR / L", Engineer's
    /// "XXXLTrap@AttackL / R", Mortar's "Artillery@Attack1-3", Druid's "DruidAttackaLightning"),
    /// sorted by name.
    pub fn attack_clips(&self) -> Vec<usize> {
        let exact: Vec<usize> = (0..self.clips.len()).filter(|&c| self.clips[c].name.ends_with("Attack")).collect();
        if !exact.is_empty() {
            return exact;
        }
        let mut v: Vec<usize> = (0..self.clips.len())
            .filter(|&c| {
                let n = self.clips[c].name.to_ascii_lowercase();
                n.contains("attack") && !n.contains("idle") && self.clips[c].role != "attack_idle"
            })
            .collect();
        v.sort_by(|a, b| (&self.clips[*a].name, self.clips[*a].role.is_empty()).cmp(&(&self.clips[*b].name, self.clips[*b].role.is_empty())));
        v.dedup_by(|a, b| self.clips[*a].name == self.clips[*b].name);
        // Only one family alternates: the first name's stem without a trailing number or side
        // (Attack1-3, AttackL / R, AttackLeft / Middle / Right), not unrelated attacks (Beast
        // Handler's AttackContribute vs AttackStick).
        fn stem(n: &str) -> &str {
            let n = n.trim_end_matches(|c: char| c.is_ascii_digit());
            for suf in ["Left", "Right", "Middle", "Mid", "Both", "LH", "RH", "L", "R"] {
                if let Some(x) = n.strip_suffix(suf) {
                    return x.trim_end_matches(|c: char| c.is_ascii_digit());
                }
            }
            n
        }
        if let Some(&first) = v.first() {
            let s0 = stem(&self.clips[first].name).to_string();
            v.retain(|&c| stem(&self.clips[c].name) == s0);
        }
        v
    }

    /// The clip of animation state `n` (Weapon.SetAnimation), when the model's states name one it has.
    /// MonkeyAnimationController.SetState (VERIFIED-DECOMP @0x1815264c0) plays state `n` only when
    /// it is within animationStatesByIndex: false when the model's list is known and `n` is past it.
    pub fn state_in_range(&self, n: i32) -> bool {
        self.states.is_empty() || (n as usize) < self.states.len()
    }

    /// Whether state `n` arriving while state `cur` plays restarts at once (PlayableAnimator.Play
    /// @0x1815296e0): the playing state's interruptibleBehaviour 0 lets an equal or higher priority
    /// in, 1 only a higher one, 2 any; otherwise the new state is queued for the clip's end.
    /// Without exported flags: queued (the old behaviour).
    pub fn state_interrupts(&self, cur: i32, n: i32) -> bool {
        let (Some(c), Some(f)) = (self.state_flags.get(cur.max(0) as usize), self.state_flags.get(n.max(0) as usize)) else { return false };
        match c[1] {
            0 => f[0] >= c[0],
            1 => f[0] > c[0],
            2 => true,
            _ => false,
        }
    }

    /// The clip called `name`. Two clips can share a name (another path's in the same prefab: Bloonscrapper 0xx's Attack of 0.5 s beside the
    /// 0.92 s one its state plays, 234 models): the one the model's own states play (its `role`), else the first.
    fn named(&self, name: &str) -> Option<usize> {
        let all = || (0..self.clips.len()).filter(|&c| self.clips[c].name == name);
        all().find(|&c| !self.clips[c].role.is_empty()).or_else(|| all().next())
    }

    /// The steps an ended clip `c` was on screen: Unity's clock adds steps of 0.016666668 s, the first one at or past the clip's length
    /// is still drawn, and what follows starts a step later (all 29 ends in the captures vb_*, 58.2).
    pub fn clip_steps(&self, c: usize) -> i64 {
        ((self.clips[c].duration as f64 / 0.01666666753590107).ceil() as i64).max(1) + 1
    }

    /// How long an idle loop takes, in seconds: its length and one step; a clip a hair over whole steps (36.00002) one more, as `clip_steps`.
    /// Only PlayableAnimator does that (a display with states): Unity's own Animators and PlayableAnimatorSimple loop at the clip's length
    /// (real va_WizardMonkey_050: the Phoenix's wings a step further with each loop of 239 steps, the Lava Phoenix's every 240).
    fn loop_length(&self, c: usize) -> f32 {
        if self.states.is_empty() {
            return self.clips[c].duration;
        }
        let d = self.clips[c].duration * 60.0;
        if (d - d.round()).abs() < 0.01 { self.clip_steps(c) as f32 / 60.0 } else { self.clips[c].duration + LOOP_STEP }
    }

    /// `clip_steps` in our seconds, between the last step drawn and the next.
    pub fn clip_end(&self, c: usize) -> f32 {
        (self.clip_steps(c) as f32 - 0.5) / 60.0
    }

    /// Whether the model's states are known (states.json, state_flags.json): `playing` tells its clip.
    pub fn has_states(&self) -> bool {
        // RRBTD6_NO_CLIPLOG: the clip by the last throw alone.
        static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        !self.states.is_empty() && self.state_flags.len() == self.states.len() && !*OFF.get_or_init(|| std::env::var_os("RRBTD6_NO_CLIPLOG").is_some())
    }

    /// The Mermonkey's tentacles have Unity's own Animator (controller TentacleBase, 58.2; an override per tentacle): Respawn, then the
    /// idle over and over; State 1 (a throw) from any state to Submerge at speed 2, then Submerged at 0.75, then out to Respawn. No fades,
    /// every exit at the clip's end with what is left over carried on. `now`: since the tower was made, `thrown`: since its last throw.
    /// (Real vb_Mermonkey_500: Respawn at 0 the step after the placement, Submerge at 0 in the throw's step.) None: another kind of model.
    pub fn tentacle_pose(&self, now: f32, thrown: Option<f32>, pick: &mut IdlePick) -> Option<(usize, f32)> {
        let named = |n: &str| self.clips.iter().position(|c| c.name.starts_with(n));
        let down = self.clips.iter().position(|c| c.name.starts_with("TentacleSubmerge") && c.name != "TentacleSubmerged")?;
        let (up, idle, under) = (named("TentacleRespawn")?, named("TentacleIdle")?, named("TentacleSubmerged")?);
        if pick.clip != idle || now < pick.start {
            *pick = IdlePick { clip: idle, start: first_idle(now), ..*pick };
        }
        let mut t = match thrown {
            Some(t) => {
                let mut t = t;
                for (c, speed) in [(down, 2.0), (under, 0.75)] {
                    let len = self.clips[c].duration / speed;
                    if t < len {
                        return Some((c, t * speed));
                    }
                    t -= len;
                }
                t
            }
            None => (now - pick.start).max(0.0),
        };
        if t < self.clips[up].duration {
            return Some((up, t));
        }
        t -= self.clips[up].duration;
        Some((idle, t.rem_euclid(self.clips[idle].duration.max(1.0 / 60.0))))
    }

    /// Seconds since the last state above 0 was set, f32::MAX: none. MonkeyAnimationController.SetState (VERIFIED-DECOMP 58.2
    /// @0x181871c70) writes timeOfLastAttack for every state its animationStates list has, not a shot's alone: an upgrade's state too,
    /// so the gunner of a hero whose level just went up rests in AttackIdle (real skin_AdmiralBrickell_*_l20 120). The placement's is
    /// in no such list. `show`: Tower::show's clip here and its time. RRBTD6_NO_UPGRADEREADY: shots alone.
    pub fn since_state(&self, log: &[(u64, i32)], now: u64, show: Option<(usize, f32)>) -> f32 {
        let shot = log.last().map_or(f32::MAX, |e| now.saturating_sub(e.0) as f32 / 60.0);
        let listed = |c: usize| self.states.iter().skip(1).any(|s| s.as_ref() == Some(&self.clips[c].name));
        show.filter(|&(c, _)| listed(c) && std::env::var_os("RRBTD6_NO_UPGRADEREADY").is_none()).map_or(shot, |(_, at)| shot.min(at.max(0.0)))
    }

    /// Corvus's Spirit (SpiritTower and its skins) has Unity's own Animator (controller Spirit, 58.2): State n goes from any state to its
    /// clip at once, which ends in the idle, but for four that stay. State 3, an attack, is a stop on the way: SpiritAttack1 at speed 100
    /// for one step, then AnimatorRandomIdleSelector's pick of the two attacks (1:1). An idle loop is followed by one of four variants
    /// (1:1:1:1), then the idle again. (Real va_Corvus_l20: Attack1 at 0 at speed 100 in the shot's step, 0.0069 of either the step after.)
    /// `log`: the states given (step, n); `show`: the placement clip; `id`: the tower. None: another kind of model.
    pub fn spirit_pose(&self, log: &[(u64, i32)], now: u64, made: u64, show: Option<(usize, f32)>, id: u64) -> Option<(usize, f32)> {
        let attacks = [self.named("SpiritAttack1")?, self.named("SpiritAttack2")?];
        let variants = [self.named("SpiritIdleVariant3")?, self.named("SpiritIdleVariant1")?, self.named("SpiritIdleVariant2")?, self.named("SpiritIdleVariant4")?];
        let idle = self.named("SpiritIdle")?;
        // (A pick that stays the same from picture to picture; a recording's own where the comparison tells them.)
        let pick = |from: u64, n: u64, of: u64| real_picks(from + n).unwrap_or_else(|| {
            let x = (id ^ from.rotate_left(20) ^ n.rotate_left(44)).wrapping_add(0x9E37_79B9_7F4A_7C15);
            let x = (x ^ x >> 30).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            let x = (x ^ x >> 27).wrapping_mul(0x94D0_49BB_1331_11EB);
            (x ^ x >> 31) as usize
        }) % of as usize;
        let mut rest = match log.iter().rev().find(|l| l.1 > 0 && l.0 <= now) {
            Some(&(from, n)) => {
                let t = (now - from) as f32 / 60.0;
                let c = if n == 3 { attacks[pick(from, 0, 2)] } else { self.state_clip(n)? };
                if n == 3 && now == from {
                    return Some((attacks[0], 0.0));
                }
                let t = if n == 3 { t - self.clips[attacks[0]].duration / 100.0 } else { t };
                // Echo, Trample, Ancestral Might and Recovery have no way out but the next state.
                let stays = matches!(n, 6 | 8 | 14 | 16);
                if stays && self.clips[c].looping {
                    return Some((c, t.rem_euclid(self.clips[c].duration)));
                }
                if stays || t < self.clips[c].duration {
                    return Some((c, t.min(self.clips[c].duration)));
                }
                let t = t - self.clips[c].duration;
                if let (17, Some(held)) = (n, self.named("SpiritOverloadIdle")) {
                    return Some((held, t.min(self.clips[held].duration)));
                }
                t
            }
            None => match show {
                Some((c, t)) if t < self.clips[c].duration => return Some((c, t.max(0.0))),
                Some((c, t)) => t - self.clips[c].duration,
                None => (now.saturating_sub(made) + 1) as f32 / 60.0,
            },
        };
        let from = now.saturating_sub((rest * 60.0) as u64);
        for n in 0.. {
            let c = if n % 2 == 0 { idle } else { variants[pick(from, n, 4)] };
            let len = self.clips[c].duration.max(1.0 / 60.0);
            if rest < len {
                return Some((c, rest));
            }
            rest -= len;
        }
        None
    }

    /// The one-off clip that plays now and its time (PlayableAnimator.Play @0x1815296e0): `show` (placement, upgrade) starts at once, a
    /// throw's state starts if what plays has ended or lets it in, else it is lost. None: idling.
    pub fn playing(&self, log: &[(u64, i32)], now: u64, show: Option<(usize, f32)>) -> Option<(usize, f32)> {
        let now = now as i64;
        let mut show = show.map(|(c, at)| (c, now - (at * 60.0).round() as i64));
        // (clip, its state, the step it started)
        let mut cur: Option<(usize, i32, i64)> = None;
        let state_of = |c: usize| self.states.iter().position(|s| s.as_ref() == Some(&self.clips[c].name)).map_or(-1, |s| s as i32);
        for &(at, n) in log {
            let at = at as i64;
            if let Some((c, s)) = show.filter(|s| s.1 <= at) {
                (cur, show) = (Some((c, state_of(c), s)), None);
            }
            // (A state that plays the idle's own clip changes nothing: the Bloonscrapper's vehicles and the sun temples loop on through
            // their shots, real vb_Bloonscrapper_005 from steps 1, 39, 77, 115 with a shot every 15.)
            if let (Some(Some(idle)), Some(Some(own))) = (self.states.first(), self.states.get(n.max(0) as usize)) {
                if n > 0 && idle == own {
                    continue;
                }
            }
            if let Some((c, s, from)) = cur {
                if at < from + self.clip_steps(c) && (s < 0 || !self.state_interrupts(s, n)) {
                    continue;
                }
            }
            if let Some(c) = self.state_clip(n) {
                cur = Some((c, n, at));
            }
        }
        if let Some((c, s)) = show {
            cur = Some((c, state_of(c), s));
        }
        let (c, _, from) = cur?;
        (now < from + self.clip_steps(c)).then(|| (c, (now - from).max(0) as f32 / 60.0))
    }

    /// The clip of this exact name and its length in seconds (a display driven by name: the Tech Bot's top).
    pub fn clip_with_len(&self, name: &str) -> Option<(usize, f32)> {
        self.named(name).map(|i| (i, self.clips[i].duration))
    }

    pub fn state_clip(&self, n: i32) -> Option<usize> {
        let name = self.states.get(usize::try_from(n).ok()?)?.as_deref()?;
        self.named(name)
    }

    pub fn attack_clip_n(&self, n: u32) -> Option<usize> {
        let v = self.attack_clips();
        (!v.is_empty()).then(|| v[n as usize % v.len()])
    }

    /// A Beast Handler pet's strike: "AttackRake", "Launch", "Snatch" (their animators have no
    /// plain "Attack" state).
    pub fn pet_attack_clip(&self) -> Option<usize> {
        // (The Beast Handler birds: "Snatch", "HornedOwl_Snatch", "Puoakai_Snatch"...)
        self.clips.iter().position(|c| (c.name.starts_with("Attack") && !c.name.contains("Idle")) || c.name == "Launch" || c.name.ends_with("Snatch"))
    }

    /// A sub-tower's throw: the clip of the state its weapon set (a beast's three bites by CycleAnimation's draw: real
    /// vb_BeastHandler_050, AttackBite3 = state 2), else its attack clip by name.
    /// (The sharks and the Orca dive instead, and hide until their shot is over: not recorded yet, so they keep their idle.)
    pub fn thrown_clip(&self, state: i32) -> Option<usize> {
        (state >= 1).then(|| self.state_clip(state)).flatten().filter(|&c| !self.clips[c].name.ends_with("Submerge")).or_else(|| self.attack_clip()).or_else(|| self.pet_attack_clip())
    }

    /// The idle loop: "DartIdle", "CrossbowIdle", "Spike-o-pultIdle", ... ("AttackIdle" only as a fallback).
    /// A part drawn with the game's translated shader (queued for `draw_fx` when posed).
    pub fn has_fx(&self) -> bool {
        self.fx.iter().any(Option::is_some)
    }

    pub fn idle_clip(&self) -> usize {
        // State 0 is the idle: MonkeyAnimationController.SetState (@0x1815264c0) clamps to 0 and
        // SelectIdleHighQuality (@0x181526070) picks between it and the IdleVariants. Name order
        // picked another controller's clip on 116 models (Druid 3xx's body idled as Ball
        // Lightning's BallLightningIdle, Desperado 030+ as "Idle" instead of IdleRifle).
        if let Some(c) = self.state_clip(0) {
            return c;
        }
        self.clips
            .iter()
            .position(|c| c.name.ends_with("Idle") && !c.name.ends_with("AttackIdle"))
            .or_else(|| self.clips.iter().position(|c| c.name.ends_with("Idle")))
            // (A plain-Animator display without states.json: Mermonkey 3xx+'s TentacleIdle1.)
            .or_else(|| self.clips.iter().position(|c| c.name.contains("Idle")))
            // (The Beast Handler birds' entry state: "Hover", "HornedOwl_Hover"...)
            .or_else(|| self.clips.iter().position(|c| c.name.ends_with("Hover")))
            // (A Lych minion's loop: LychMini's first clip is the one-shot Spawn; "LychAlive" is its idle.)
            .or_else(|| self.clips.iter().position(|c| c.name.ends_with("Alive")))
            .unwrap_or(0)
    }

    /// The first clip whose name contains `part` ("Thrash": GW-Proj-Thrash, Orca-Proj-Thrash...).
    pub fn clip_containing(&self, part: &str) -> Option<usize> {
        self.clips.iter().position(|c| c.name.contains(part))
    }

    /// A Beast Handler bird's placement clip ("Poukai_Placement"): it has a plain Animator, no MonkeyAnimationController.
    pub fn bird_placement(&self) -> Option<usize> {
        self.states.is_empty().then(|| self.clips.iter().position(|c| c.name.ends_with("_Placement") || c.name == "Placement")).flatten()
    }

    /// The same of a Beast Handler's beast on the ground or in the water: a state of its own, no placementConfigs (real gap_2_tier_BeastHandler_b:
    /// three dinosaurs 0.63 s into it at step 40, their Idle from its end at 61 on).
    pub fn beast_placement(&self) -> Option<usize> {
        let name = |n: &str| n == "Placement" || n.ends_with("_Placement") || n.ends_with("-Placement");
        if self.clips.iter().any(|c| c.place) { return None; }
        self.states.iter().flatten().find(|n| name(n)).and_then(|n| self.clips.iter().position(|c| &c.name == n))
    }

    /// The clip an ability's drone grows in with: its AbilityDroneController's entry state, which nothing but its end leaves (real
    /// va_Etienne_l20: DroneStart at 2/60 s two pictures after it was made, an idle from its start 60 steps on; the drones he keeps stand in
    /// DroneIdle at once, their controller's entry state).
    pub fn drone_start(&self) -> Option<usize> {
        self.clips.first().filter(|c| c.name == "DroneStart").map(|_| 0)
    }

    /// The clip called `name` (a one-off the game triggers: "TrueSunGodUpgrade"...).
    /// `PLACE_CLIP` is the model's placement clip, whatever it's called.
    pub fn clip_named(&self, name: &str) -> Option<usize> {
        if name == PLACE_CLIP {
            return self.clips.iter().position(|c| c.place);
        }
        if let Some(n) = name.strip_prefix("@state").and_then(|n| n.parse().ok()) {
            return self.state_clip(n);
        }
        if name == UPGRADE_CLIP {
            // Psi has one per path stage (Upgrade_P1..P3); which plays when isn't known yet.
            let ups: Vec<usize> = (0..self.clips.len()).filter(|&c| self.clips[c].role == "upgrade").collect();
            return (ups.len() == 1).then(|| ups[0]);
        }
        self.named(name)
    }

    /// (A hair short: Unity adds up steps of 0.016666668 s, so a clip of n sixtieths has ended at its n-th step. Real game, Ninja 402:
    /// its AttackIdle of 119 steps is at 8.8e-8 s of its next loop at the 119th; our f32 clock was as much before it.)
    pub fn clip_duration(&self, c: usize) -> f32 {
        self.clips[c].duration - 1e-4
    }

    /// The parts (places in meta.json's "parts") left out until the next call.
    pub fn switch_off(&mut self, off: &[usize]) {
        for p in &mut self.parts { p.off = off.contains(&p.index); }
    }

    /// A projectile display with an Animator timeline: the clip and its time `age` seconds after
    /// the display was made (`phase` in [0, 1): where a random-start clip begins).
    pub fn timeline_pose(&self, age: f32, phase: f32) -> Option<(usize, f32)> {
        let tl = self.timeline.as_ref()?;
        Some(tl.at(tl.intro.map(|i| self.clips[i].duration), self.clips[tl.last].duration, age, phase))
    }

    /// Such a display's clip and time `age` seconds after its AnimationState became `state` (a Bloon Trap opening).
    pub fn timeline_state(&self, state: i32, age: f32) -> Option<(usize, f32)> {
        let on = &self.timeline.as_ref()?.states.iter().find(|s| s.0 == state)?.1;
        let (&first, &stays) = (on.first()?, on.last()?);
        let d = self.clips[first].duration;
        Some(if first == stays || age < d - 1e-4 { (first, age) } else { (stays, age - d) })
    }

    /// `shown` (clip, time), or the pose before it (`held`) where that clip moves nothing.
    pub fn held_pose(&self, shown: (usize, f32), held: &mut Option<(usize, f32)>) -> (usize, f32) {
        if self.clips.get(shown.0).is_some_and(|c| c.empty) {
            return held.filter(|h| h.0 < self.clips.len()).unwrap_or(shown);
        }
        *held = Some(shown);
        shown
    }

    pub fn part_count(&self) -> usize {
        self.parts.len()
    }

    pub fn clip_name(&self, c: usize) -> &str {
        &self.clips[c].name
    }

    /// A display that came `start` seconds into its tower's life idles from then on.
    pub fn idle_since(&self, start: f32, tiers: [u8; 3]) -> IdlePick {
        IdlePick { clip: self.idle_clip(), start, ..IdlePick::of(None, tiers) }
    }

    /// Where a plain Animator leaves its entry clip `c` before the clip's end: (exit, fade) in seconds. The Dark Phoenix's controller (58.2
    /// game files): PhoenixTransformation to PhoenixIdle at exit time 0.87394959, a fixed 0.25 s fade (real va_WizardMonkey_paragon: the
    /// idle 51.6 steps after the display, 24 of 24 pictures).
    pub fn entry_leave(&self, c: usize) -> Option<(f32, f32)> {
        (self.states.is_empty() && self.clips[c].name == "PhoenixTransformation").then(|| (0.873_949_6 * self.clips[c].duration, 0.25))
    }

    /// The rest of that fade for the next draw, `t` seconds after the display was made.
    pub fn entry_fade(&mut self, c: usize, t: f32) {
        if let Some((exit, fade)) = self.entry_leave(c).filter(|l| t >= l.0 && t < l.0 + l.1) {
            self.blend = Some((c, t.min(self.clip_duration(c)), 1.0 - (t - exit) / fade));
        }
    }

    /// The idle to show and its time (MonkeyAnimationController, VERIFIED-DECOMP SelectIdleHighQuality
    /// @0x181526070, OnPlayableLoop @0x181525f20, PlayableAnimator.Update @0x18152acc0): when the attack clip
    /// (or a one-off) has ended, the state it returns to starts from its first frame; it is AttackIdle within
    /// ATTACK_IDLE_SUSTAIN of the attack, else the idle or one of its variants (looking around, scratching...) by
    /// weight. Each loop that ends picks again the same way, so the AttackIdle always plays whole loops.
    /// `since`: seconds since the attack; `now`: a clock that attacks don't reset; `pick` keeps the choice.
    pub fn idle_pose(&mut self, attacked: bool, since: f32, now: f32, pick: &mut IdlePick) -> (usize, f32) {
        let idle = self.idle_clip();
        let choose = |since: f32| -> usize {
            if attacked && since <= ATTACK_IDLE_SUSTAIN && ROUND_RUNS.load(std::sync::atomic::Ordering::Relaxed) {
                if let Some(a) = self.clips.iter().position(|c| c.role == "attack_idle") {
                    return a;
                }
            }
            let variants = || (0..self.clips.len()).filter(|&c| self.clips[c].role == "idle_variant");
            let total = IDLE_WEIGHT + variants().map(|c| self.clips[c].weight).sum::<f32>();
            // (A comparison with a recording, RRBTD6_VISUAL_START: the recorder keeps the random variants out.)
            if total <= IDLE_WEIGHT || crate::particles::visual_seed().is_some() {
                return idle;
            }
            let mut r = macroquad::rand::gen_range(0.0, total);
            for c in variants() {
                if r < self.clips[c].weight {
                    return c;
                }
                r -= self.clips[c].weight;
            }
            idle
        };
        let valid = |c: usize| c == idle || self.clips.get(c).is_some_and(|x| x.role == "idle_variant" || x.role == "attack_idle");
        let ready = |c: usize| self.clips.get(c).is_some_and(|x| x.role == "attack_idle");
        let slot = |c: usize| if ready(c) { Some(1) } else { (c == idle).then_some(0) };
        if pick.busy {
            if let Some(k) = slot(pick.clip) {
                pick.left[k] = pick.at;
            }
            *pick = IdlePick { clip: choose(0.0), start: now, busy: false, from: None, ..*pick };
        } else if !valid(pick.clip) || now < pick.start - pick.left[0].max(pick.left[1]) {
            // (A display just made has idled since then: its first picture may be a step or two in.)
            *pick = IdlePick { clip: idle, start: first_idle(now), busy: false, from: None, left: [0.0; 2], ..*pick };
        }
        let mut stays = false;
        loop {
            // (A plain Animator's one-shot entry stays at its last frame: Obyn's totem, TotemEnter, real va_ObynGreenfoot_l20.)
            if pick.from.is_none() && self.states.is_empty() && !self.clips[pick.clip].looping && !self.clips.iter().any(|c| c.role == "idle_variant" || c.role == "attack_idle") {
                stays = true;
                break;
            }
            let mut end = pick.start + self.loop_length(pick.clip);
            if let Some((c, t)) = pick.from {
                if now < t + IDLE_FADE {
                    break;
                }
                if let Some(k) = slot(c) {
                    pick.left[k] = IDLE_FADE;
                }
                pick.from = None;
                end = end.max(t + IDLE_FADE);
            }
            if now < end - 0.05 * LOOP_STEP {
                break;
            }
            let c = choose(since - (now - end));
            pick.start = end;
            if c != pick.clip && (ready(c) || ready(pick.clip)) {
                pick.from = Some((pick.clip, end));
                pick.start -= slot(c).map_or(0.0, |k| pick.left[k]);
            }
            pick.clip = c;
        }
        pick.at = (now - pick.start).max(0.0);
        if let Some((c, t)) = pick.from {
            self.blend = Some((c, now - t, 1.0 - (now - t) / IDLE_FADE));
        }
        // (In that extra step the clip has looped. One that stays doesn't: real skin_ObynGreenfoot_ObynSkeletor_l20 40, the totem up.)
        let len = self.clip_duration(pick.clip);
        if stays {
            return (pick.clip, pick.at.min(len));
        }
        (pick.clip, if len > 0.0 && pick.at > len - 0.05 * LOOP_STEP { (pick.at - len).max(0.0) } else { pick.at })
    }

    /// Draws clip `c` at time `t` (seconds), yawed (Unity convention) and placed at Unity `pos`.
    /// `outline_scale` converts the material `_Outline` value to world units (the outline
    /// vertex shader's constant 0.7). `outline_color` replaces every outline colour (the
    /// selected tower's white outline).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, sh: &Shaders, c: usize, t: f32, pos: [f32; 3], yaw: f32, outline_scale: f32, blink: bool, outline_color: Option<[u8; 4]>) {
        let (meshes, outlines) = self.meshes_later(c, t, pos, yaw, outline_scale, blink, outline_color);
        submit_meshes(sh, outlines, meshes);
    }

    /// `meshes`, for models only gathered now (`gather_models`): the usual ones are posed by other threads until `draw_gathered`.
    #[allow(clippy::too_many_arguments)]
    pub fn meshes_later(&mut self, c: usize, t: f32, pos: [f32; 3], yaw: f32, outline_scale: f32, blink: bool, outline_color: Option<[u8; 4]>) -> (Vec<PosedMesh>, Vec<PosedMesh>) {
        let usual = pose_reuse_enabled() && self.blend.is_none() && self.inner.is_none() && self.turns.is_none() && self.tilt.is_none() && self.rig_pose.is_none() && !self.mirror_x && self.part_raise.is_empty()
            && !POOL_OFF.load(std::sync::atomic::Ordering::Relaxed) && GATHERED.with(|g| g.borrow().is_some()) && (pose_threads().is_some() || sharing())
            && self.parts.iter().enumerate().filter(|(_, p)| p.shown(blink))
                .all(|(i, p)| p.spin.is_none() && self.fx.get(i).is_none_or(|f| f.is_none()) && (p.chunks.len() == 1 || p.chunks.iter().all(|c| !c.0.is_empty())));
        if !usual { return self.meshes(c, t, pos, yaw, outline_scale, blink, outline_color); }
        crate::frame_parts::timed(|p| &mut p.pose, || self.queue_meshes(c, t, pos, yaw, outline_scale, blink, outline_color))
    }

    #[allow(clippy::too_many_arguments)]
    fn queue_meshes(&mut self, c: usize, t: f32, pos: [f32; 3], yaw: f32, outline_scale: f32, blink: bool, outline_color: Option<[u8; 4]>) -> (Vec<PosedMesh>, Vec<PosedMesh>) {
        self.inner_age = None;
        let (f0, f1, u) = self.frame_pair(c, t);
        let look = PlainLook { u, turn: yaw.sin_cos(), scale: DISPLAY_SCALE.with(|t| t.get()), pos, color: TINT.with(|t| t.get()) };
        let (mut meshes, mut outlines) = (Vec::with_capacity(self.parts.len()), Vec::with_capacity(self.parts.len()));
        let (mut parts, mut out, mut vertices) = (Vec::with_capacity(self.parts.len()), Vec::with_capacity(self.parts.len() * 2), 0);
        let share = look.color == [255; 4] && sharing();
        LATER.with(|l| {
            let mut l = l.borrow_mut();
            let job = l.count;
            for p in self.parts.iter().filter(|p| p.shown(blink)) {
                for (vs, idx) in p.chunks.iter() {
                    let n = if vs.is_empty() { p.vcount } else { vs.len() };
                    let mut mesh = |texture| {
                        out.push(take_pose_vertices(n));
                        PosedMesh { vertices: Vec::new(), indices: idx.clone(), texture, cull: p.cull, bare: p.bare, under: false, owed: Some((job, out.len() as u32 - 1)), shared: None }
                    };
                    // (Not a bare one: it is drawn before its outline.)
                    if share && !p.bare && p.outline > 0.0 {
                        let mut outline = mesh(None);
                        outline.shared = outline.owed;
                        meshes.push(PosedMesh { vertices: Vec::new(), indices: idx.clone(), texture: p.tex.clone(), cull: p.cull, bare: p.bare, under: false, owed: None, shared: outline.owed });
                        outlines.push(outline);
                        continue;
                    }
                    meshes.push(mesh(p.tex.clone()));
                    if p.outline > 0.0 { outlines.push(mesh(None)); }
                }
                vertices += p.vcount;
                parts.push(JobPart { voff: p.voff, vcount: p.vcount, uv: p.uv.clone(), vout: p.vout.clone(), chunks: p.chunks.clone(), outline: p.outline, outline_color: p.outline_color });
            }
            l.jobs.push(PoseJob { frames: self.frames.clone(), nverts: self.nverts, at: (f0, f1), look, outline_color, outline_scale, parts, share, out });
            l.count += 1;
            l.vertices += vertices;
        });
        // (A thread is woken for a few models' worth of work, not for each.)
        if LATER.with(|l| l.borrow().vertices) >= 4096 { send_later(); }
        (meshes, outlines)
    }

    /// The posed body meshes and outline meshes `draw` would draw.
    #[allow(clippy::too_many_arguments)]
    pub fn meshes(&mut self, c: usize, t: f32, pos: [f32; 3], yaw: f32, outline_scale: f32, blink: bool, outline_color: Option<[u8; 4]>) -> (Vec<PosedMesh>, Vec<PosedMesh>) {
        crate::frame_parts::timed(|p| &mut p.pose, || self.meshes_inner(c,t,pos,yaw,outline_scale,blink,outline_color,pose_reuse_enabled()))
    }

    /// The meshes of clip `c` at time `t`, placed and turned, with the outline and the blink.
    #[allow(clippy::too_many_arguments)]
    fn meshes_inner(&mut self,c:usize,t:f32,pos:[f32;3],yaw:f32,outline_scale:f32,blink:bool,outline_color:Option<[u8;4]>,reuse:bool)->(Vec<PosedMesh>,Vec<PosedMesh>){
        CLIP_LOG.with(|l| if let Some(l) = l.borrow_mut().as_mut() { l.push((self.clips.get(c).map_or(String::new(), |c| c.name.replace(' ', "_")), t)); });
        let clip = &self.clips[c];
        let ft = t * clip.fps;
        let (f0, f1, u) = if clip.looping {
            let n = clip.frames as f32;
            let x = ft.rem_euclid(n);
            let a = x.floor() as usize % clip.frames;
            (a, (a + 1) % clip.frames, x.fract())
        } else {
            let x = ft.clamp(0.0, (clip.frames - 1) as f32);
            let a = x.floor() as usize;
            (a, (a + 1).min(clip.frames - 1), x.fract())
        };
        let data = self.frames.clone();
        let pose0 = data.frame(clip.offset + f0, self.nverts);
        let pose1 = data.frame(clip.offset + f1, self.nverts);
        let age = self.inner_age.take().unwrap_or_else(|| f32::from_bits(SPIN_CLOCK.load(std::sync::atomic::Ordering::Relaxed)));
        self.inner_at = age;
        let other = (self.inner.is_some() || self.turns.is_some()).then(|| self.blend.filter(|b| b.0 < self.clips.len() && b.2 > 0.0).map(|(bc, bt, w)| {
            let (g0, g1, bu) = self.frame_pair(bc, bt);
            (g0, g1, bu, w.min(1.0))
        })).flatten();
        let turns = self.turns.as_deref().map(|t| t.pose(age, (yaw, SPIN_AGE.with(|c| c.get()).unwrap_or_else(|| f32::from_bits(SPIN_CLOCK.load(std::sync::atomic::Ordering::Relaxed)))), &self.triggered, (clip.offset + f0, clip.offset + f1, u), other)).unwrap_or_default();
        let inner = self.inner.clone();
        let inner = inner.as_deref().map(|i| (i, i.pose(age, (clip.offset + f0, clip.offset + f1, u), other)));
        // A crossfade's other pose: its frame pair and weight.
        let mut blend_at = None;
        let blend = self.blend.take().filter(|b| b.0 < self.clips.len() && b.2 > 0.0).map(|(bc, bt, w)| {
            let (g0, g1, bu) = self.frame_pair(bc, bt);
            blend_at = Some((g0, g1, bu, w.min(1.0)));
            (data.frame(g0, self.nverts), data.frame(g1, self.nverts), bu, w.min(1.0))
        });
        // A boss's rig pose instead of the baked frames (positions and normals; which parts show, in which material).
        let rig = self.rig.clone().zip(self.rig_pose.take()).and_then(|(r, p)| Some((data.skin.as_ref()?.skin.posed_by(&p.slots(&r))?, r, p)));
        let (s, co) = yaw.sin_cos();
        let rot = |x: f32, z: f32| (x * co + z * s, -x * s + z * co);
        let tilt = self.tilt.map(|(p, r, k)| (p.sin_cos(), r.sin_cos(), k));
        let tilted = |v: [f32; 3], k: f32| -> [f32; 3] {
            let Some(((sp, cp), (sr, cr), _)) = tilt else { return v };
            let [x, y, z] = [v[0] * k, v[1] * k, v[2] * k];
            // (The pitch first: real vb_MonkeyAce_050's rotations are yaw * bank * pitch, to 1e-8 with both of them.)
            let (y, z) = (y * cp + z * sp, z * cp - y * sp);
            let (x, y) = (x * cr - y * sr, y * cr + x * sr);
            [x, y, z]
        };
        let scale = tilt.map_or(1.0, |t| t.2);
        let mirror = self.mirror_x;
        let cull_of = |c: CullFace| match (mirror, c) {
            (true, CullFace::Front) => CullFace::Back,
            (true, CullFace::Back) => CullFace::Front,
            (_, c) => c,
        };
        let mut meshes = Vec::with_capacity(self.parts.len());
        let mut outlines = Vec::new();
        let body_color = TINT.with(|t| t.get());
        let ds = DISPLAY_SCALE.with(|t| t.get());
        for (pi, part) in self.parts.iter().enumerate().filter(|(_, p)| p.shown(blink)) {
            let raise = self.part_raise.get(pi).copied().unwrap_or(0.0);
            let pos = [pos[0], pos[1] + raise * crate::TOWARDS_CAMERA[0], pos[2] - raise * crate::TOWARDS_CAMERA[1]];
            let mut swapped = None;
            if let Some((_, r, p)) = &rig {
                if !p.shows(r, part.index) {
                    continue;
                }
                swapped = p.mats.get(&part.index).copied().flatten();
            }
            let (mut vertices,mut outline_vertices)=if reuse{
                (take_pose_vertices(part.vcount),if part.outline>0.0{take_pose_vertices(part.vcount)}else{Vec::new()})
            }else{let (mut v,mut o)=self.legacy_scratch.take().unwrap_or_default();v.clear();o.clear();(v,o)};
            // RotateDisplayModel.Update: startingRotation + game seconds x rotationsPerSecond x 360
            // degrees about the vertical (Unity's yaw), here through the part's centre this frame
            // (the rotor's hub; the game turns its transform, which bobs with the rig). It also takes
            // off the grandparent's world yaw (@0x1804ee020), so the rotor's angle on screen doesn't
            // follow the heli's turns; its seconds count from Start, when the display was made
            // (eight real pictures of vb_HeliPilot_000: 12 degrees a step at any heading).
            let spin = part.spin.filter(|_| !self.turns.as_ref().is_some_and(|t| t.list.iter().zip(&t.rotors).any(|(l, r)| r.is_some() && l.0.contains(&part.voff)))).map(|(rps, start)| {
                let t = SPIN_AGE.with(|c| c.get()).unwrap_or_else(|| f32::from_bits(SPIN_CLOCK.load(std::sync::atomic::Ordering::Relaxed)));
                let start = start + spin_offset(rps);
                let a = (start + t * rps * 360.0).rem_euclid(360.0).to_radians() - yaw;
                let mut c = [0.0f32; 3];
                for k in 0..part.vcount {
                    let (vp, _) = data.mix(&pose0[part.voff + k], &pose1[part.voff + k], u);
                    for i in 0..3 {
                        c[i] += vp[i];
                    }
                }
                let n = part.vcount.max(1) as f32;
                (a.sin_cos(), [c[0] / n, c[1] / n, c[2] / n])
            });
            let owns: Vec<_> = inner.iter().flat_map(|(i, poses)| i.parts.iter().filter(|p| p.0 == part.voff).map(move |p| (&poses[p.1], p.2, p.3.as_deref()))).collect();
            let turned = turns.iter().filter(|t| t.0 == part.voff).fold(None, |m: Option<Affine3A>, t| Some(m.map_or(t.1, |m| t.1 * m)));
            // Nearly every model: no crossfade, spin, mirror, tilt, turn or poses of its own. The loop below without those steps.
            let plain = rig.is_none() && blend.is_none() && spin.is_none() && !mirror && tilt.is_none() && owns.is_empty() && turned.is_none();
            if plain {
                let q0 = &pose0[part.voff..][..part.vcount];
                let q1 = &pose1[part.voff..][..part.vcount];
                let has_outline = part.outline > 0.0;
                let look = PlainLook { u, turn: (s, co), scale: ds, pos, color: body_color };
                let hull = has_outline.then(|| Hull { of: &part.vout, all: (part.outline_color, part.outline), color: outline_color, scale: outline_scale, out: Some(&mut outline_vertices) });
                pose_part(&data, q0, q1, &part.uv[..part.vcount], &look, &mut vertices, hull);
            }
            for k in if plain { 0..0 } else { 0..part.vcount } {
                let own = owns.iter().find_map(|(pose, first, map)| {
                    let at = map.map_or(k as u32, |m| m[k]);
                    (at != u32::MAX).then(|| (pose, first + at as usize))
                });
                let (mut vp, mut vn) = match own {
                    Some((pose, at)) => pose.vertex(at),
                    None => match &rig {
                        Some((v, ..)) => { let v = v[part.voff + k]; ([v[0], v[1], v[2]], [v[3], v[4], v[5]]) }
                        None => data.mix(&pose0[part.voff + k], &pose1[part.voff + k], u),
                    },
                };
                if let Some((b0, b1, bu, w)) = blend.as_ref().filter(|_| own.is_none()) {
                    let (bp, bn) = data.mix(&b0[part.voff + k], &b1[part.voff + k], *bu);
                    for i in 0..3 {
                        vp[i] += (bp[i] - vp[i]) * w;
                        vn[i] += (bn[i] - vn[i]) * w;
                    }
                }
                if let Some(m) = &turned {
                    vp = m.transform_point3(vp.into()).into();
                    vn = m.transform_vector3(vn.into()).into();
                }
                if let Some(((s, c), o)) = spin {
                    let (x, z) = (vp[0] - o[0], vp[2] - o[2]);
                    vp[0] = o[0] + x * c + z * s;
                    vp[2] = o[2] - x * s + z * c;
                    let (x, z) = (vn[0], vn[2]);
                    vn[0] = x * c + z * s;
                    vn[2] = -x * s + z * c;
                }
                if mirror {
                    vp[0] = -vp[0];
                    vn[0] = -vn[0];
                }
                let (vp, vn) = (tilted(vp, scale), tilted(vn, 1.0));
                let (px, pz) = rot(vp[0], vp[2]);
                let (nx, nz) = rot(vn[0], vn[2]);
                let p = gl(px * ds + pos[0], vp[1] * ds + pos[1], pz * ds + pos[2]);
                let n = gl(nx, vn[1], nz).normalize_or_zero();
                vertices.push(Vertex { position: p, uv: part.uv[k], color: body_color, normal: n.extend(0.0) });
                if part.outline > 0.0 {
                    let (col, w) = part.vout.get(k).copied().unwrap_or((part.outline_color, part.outline));
                    outline_vertices.push(Vertex {
                        position: p,
                        uv: Vec2::ZERO,
                        color: outline_color.unwrap_or(col),
                        normal: n.extend(w * outline_scale),
                    });
                }
            }
            let fx = match swapped { Some(m) => self.rig_fx.get(m).cloned().flatten(), None => self.fx.get(pi).cloned().flatten() };
            if let Some(fx) = fx {
                if let Some((_, r, p)) = &rig {
                    for (_, name, ch, v) in p.props.iter().filter(|x| r.part_node.get(part.index) == Some(&x.0)) {
                        fx.set_prop(name, *ch, *v);
                    }
                }
                // Lych's dissolve cuts by the height in the body's own space, Phayze's pattern lies on it.
                // (The flags' wave: the real tags of vq5_Phayze 2730. A tower's needs no more of its transform than the axis it goes along.)
                let own = match &rig {
                    Some((_, r, p)) => if fx.reads_object() || fx.waves() { p.object(r, part.index) } else { None },
                    None if fx.waves() && part.vcount > 0 => data.skin.as_ref().and_then(|s| {
                        // (A bending part's object space is its root bone's, without its scale; a rigid part's its own transform's.)
                        let wave = part.fx_spec.as_ref().and_then(|s| Some(<[f64; 4]>::try_from(s.1["wave"].as_array()?.iter().filter_map(|v| v.as_f64()).collect::<Vec<_>>()).ok()?.map(|v| v as f32)));
                        let axis = |f: usize| match wave {
                            Some([slot, x, y, z]) => s.skin.turned(f, slot as usize, [x, y, z]).map(|v| Vec3::from_array(v).normalize_or_zero()),
                            None => s.skin.z_axis(f, part.voff).map(Vec3::from_array),
                        };
                        let mix = |f: usize, g: usize, u: f32| Some(axis(f)?.lerp(axis(g)?, u));
                        let mut z = mix(clip.offset + f0, clip.offset + f1, u)?;
                        if let Some((g0, g1, bu, w)) = blend_at {
                            z = z.lerp(mix(g0, g1, bu)?, w);
                        }
                        let z = turned.map_or(z, |t| t.transform_vector3(z));
                        let x = z.normalize_or_zero().any_orthonormal_vector();
                        (z.length() > 1e-6).then(|| Mat4::from_cols(x.extend(0.0), z.normalize().cross(x).extend(0.0), z.extend(0.0), Vec4::W))
                    }),
                    None => None,
                };
                let object = own.map(|m| {
                    let place = |v: Vec3| {
                        let v = tilted([if mirror { -v.x } else { v.x }, v.y, v.z], scale);
                        let (x, z) = rot(v[0], v[2]);
                        // (The shaders work in the game's world, not ours with its z turned.)
                        vec3(x * ds + pos[0], v[1] * ds + pos[1], z * ds + pos[2])
                    };
                    let o = place(Vec3::ZERO);
                    let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|a| (place(a) - o).extend(0.0));
                    (Mat4::from_cols(x, y, z, o.extend(1.0)) * m).inverse()
                });
                // Posed with the body, drawn by draw_fx, as its outline is (Phayze's light grey one; no other such part has any).
                let verts: Vec<Vertex> = vertices.drain(..).collect();
                for (vs, idx) in part.chunks.iter() {
                    let v = if vs.is_empty() { verts.clone() } else { vs.iter().map(|&i| verts[i as usize]).collect() };
                    // (A boss' see-through part takes its turn among the particle systems, by distance: real vq_Bloonarius 135, the
                    // entrance's fog over the roar's rings.)
                    let queue = if rig.is_some() && fx.queue >= 2500 { &FX_LATE } else { &FX_QUEUE };
                    queue.with(|q| q.borrow_mut().push((fx.clone(), v, if mirror { idx.chunks(3).flat_map(|t| t.iter().rev().copied()).collect() } else { idx.to_vec() }, object)));
                    if !outline_vertices.is_empty() {
                        let v = if vs.is_empty() { outline_vertices.clone() } else { vs.iter().map(|&i| outline_vertices[i as usize]).collect() };
                        FX_OUTLINES.with(|q| q.borrow_mut().push((v, idx.clone())));
                    }
                }
                if reuse{recycle_pose_vertices(vertices);recycle_pose_vertices(outline_vertices);}else{self.legacy_scratch=Some((vertices,outline_vertices));}
                continue;
            }
            for (vs, idx) in part.chunks.iter() {
                let pick = |src:&mut Vec<Vertex>| if !reuse{if vs.is_empty(){src.clone()}else{vs.iter().map(|&v|src[v as usize]).collect()}}else if vs.is_empty(){std::mem::take(src)}else{let mut out=take_pose_vertices(vs.len());out.extend(vs.iter().map(|&v|src[v as usize]));out};
                let has_outline=!outline_vertices.is_empty();
                meshes.push(PosedMesh { vertices: pick(&mut vertices), indices: idx.clone(), texture: match swapped { Some(m) => self.rig_tex.get(m).cloned().flatten(), None => part.tex.clone() }, cull: cull_of(part.cull), bare: part.bare, under: false, owed: None, shared: None });
                if has_outline {
                    outlines.push(PosedMesh { vertices: pick(&mut outline_vertices), indices: idx.clone(), texture: None, cull: cull_of(part.cull), bare: part.bare, under: false, owed: None, shared: None });
                }
            }
            if reuse{recycle_pose_vertices(vertices);recycle_pose_vertices(outline_vertices);}else{self.legacy_scratch=Some((vertices,outline_vertices));}
        }
        (meshes, outlines)
    }
}

thread_local! {
    /// The colour the bodies posed now are multiplied by (a mod's tint; white otherwise).
    static TINT: std::cell::Cell<[u8; 4]> = const { std::cell::Cell::new([255; 4]) };
}
thread_local! {
    /// The uniform scale the models posed now get about their position (the Extras' size modes:
    /// Tower.SetGlobalScale / Bloon.globalBloonScale, display only; 1 otherwise).
    static DISPLAY_SCALE: std::cell::Cell<f32> = const { std::cell::Cell::new(1.0) };
}
pub fn set_display_scale(s: f32) {
    DISPLAY_SCALE.with(|t| t.set(s));
}
pub fn display_scale() -> f32 {
    DISPLAY_SCALE.with(|t| t.get())
}
pub fn set_tint(rgb: Option<[u8; 3]>) {
    TINT.with(|t| t.set(rgb.map_or([255; 4], |c| [c[0], c[1], c[2], 255])));
}

thread_local! {
    /// Translated-shader parts posed this frame (material, vertices, indices), for draw_fx.
    /// Their outlines (Phayze's light grey one), drawn before the bodies.
    static FX_OUTLINES: std::cell::RefCell<Vec<(Vec<Vertex>, std::sync::Arc<[u16]>)>> = Default::default();
    static FX_QUEUE: std::cell::RefCell<Vec<FxItem>> = Default::default();
    static FX_LATE: std::cell::RefCell<Vec<FxItem>> = Default::default();
}

/// (The last: from the drawn world into the part's object space, for a shader that reads it.)
pub type FxItem = (std::rc::Rc<crate::fx::Fx>, Vec<Vertex>, Vec<u16>, Option<Mat4>);

/// The bosses' see-through parts posed since the last call, for `Particles::draw_back` to draw among the systems.
pub fn take_late_fx() -> Vec<FxItem> {
    FX_LATE.with(|q| std::mem::take(&mut *q.borrow_mut()))
}

pub fn push_late_fx(item: FxItem) {
    FX_LATE.with(|q| q.borrow_mut().push(item));
}

pub fn clear_late_fx() {
    FX_LATE.with(|q| q.borrow_mut().clear());
}

pub fn has_late_fx() -> bool {
    FX_LATE.with(|q| !q.borrow().is_empty())
}

/// The part's Fx: its shader from <local_extracted>/shaders (fx.rs looks two dirs above the
/// models dir it's given), textures from the model dir.
/// (`cull`: the faces the game's shader leaves out. The Decryptor Corvus' arm has two shells inside out, of which only the far side shows as
/// a coloured rim; the bosses' are all drawn.)
fn make_fx(spec: &(std::path::PathBuf, serde_json::Value), cull: CullFace) -> Option<std::rc::Rc<crate::fx::Fx>> {
    let (dir, part) = spec;
    let root = dir.ancestors().find(|a| a.join("shaders").is_dir())?;
    crate::fx::Fx::culled(&root.join("models").join("_"), part, cull, |f| {
        let path = dir.join(f);
        let key = crate::render3d::tex_key(&path, false)?;
        crate::render3d::cache_tex(&key, None, &path)
    })
    .map(std::rc::Rc::new)
}

/// Draws (then clears) the translated-shader parts posed since the last call, in the current
/// 3D camera: after the towers, since they're effects (additive lightning...).
pub fn draw_fx(sh: &Shaders, time: f32) {
    let vp = unsafe { get_internal_gl() }.quad_gl.get_projection_matrix() * Mat4::from_scale(vec3(1.0, 1.0, -1.0));
    let mut items = FX_QUEUE.with(|q| std::mem::take(&mut *q.borrow_mut()));
    items.sort_by_key(|i| i.0.shader.transparent); // (Stable: solids first.)
    // Their hulls first, so every body covers them, and the hulls' depth last (as `draw_meshes`): real vq_Phayze 1305 and vq5_Phayze 300, one
    // band round both pods, over none of them, and the glue behind it stays behind.
    let hulls = FX_OUTLINES.with(|q| std::mem::take(&mut *q.borrow_mut()));
    let draw_hulls = |mat: &Material| {
        if !hulls.is_empty() {
            gl_use_material(mat);
            mat.set_uniform("Forward", sh.forward);
            for (vertices, indices) in &hulls {
                crate::render3d::draw_geometry(vertices, indices, None);
            }
            gl_use_default_material();
        }
    };
    draw_hulls(sh.for_cull(CullFace::Nothing).1);
    for (fx, mut vertices, indices, object) in items {
        fx.set_object(object);
        if let Some(m) = object.filter(|_| fx.waves()) {
            fx.to_object(&mut vertices, m);
        }
        fx.draw(&Mesh { vertices, indices, texture: None }, vp, time);
    }
    draw_hulls(&sh.outline_depth[0]);
}

/// Splits a part's triangles into draws within macroquad's batch size (see `Part::chunks`).
fn split_chunks(idx: &[u16], vcount: usize) -> Vec<(Vec<u16>, Vec<u16>)> {
    crate::render3d::split_indexed_mesh(idx,vcount)
}

thread_local! {
    /// The outlines and bodies handed in since `gather_models`, while a pass gathers them.
    static GATHERED: std::cell::RefCell<Option<(Vec<Vec<PosedMesh>>, Vec<Vec<PosedMesh>>)>> = const { std::cell::RefCell::new(None) };
}

/// From here to `draw_gathered` models are only gathered: the game's outline pass comes after every opaque body and tests one stencil
/// buffer for all of them (NinjaKiwi/SimpleUnlitOutline: the body writes 2, the outline has ref 1, GreaterEqual), so no model's outline
/// covers another model's body (real vb_SuperMonkey_500: the golden plane has none over the temple). RRBTD6_NO_ONESTENCIL.
pub fn gather_models() {
    static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*OFF.get_or_init(|| std::env::var_os("RRBTD6_NO_ONESTENCIL").is_some()) {
        collect_later(&mut [], &mut []);
        GATHERED.with(|g| *g.borrow_mut() = Some(Default::default()));
    }
}

thread_local! {
    static UNDER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// This frame's ground shadows of towers: texture, place, size, direction.
    static SHADOWS: std::cell::RefCell<Vec<(std::rc::Rc<Texture2D>, [f32; 3], [f32; 2], [f32; 2])>> = const { std::cell::RefCell::new(Vec::new()) };
}
/// While on, the models handed in are towers' separate displays (`PosedMesh::under`).
pub fn set_under(on: bool) { UNDER.with(|u| u.set(on)); }
/// A new frame's shadows.
pub fn clear_shadows() { SHADOWS.with(|s| s.borrow_mut().clear()); }
/// The towers' shadows once more, only where one of their separate displays is what shows. The game draws those displays, then the
/// shadows without a depth test, then the bodies; all are solid, so this comes to the same (real va_Mermonkey_050, the base at x 0.788).
fn draw_shadows_again() {
    SHADOWS.with(|s| {
        let shadows = std::mem::take(&mut *s.borrow_mut());
        if shadows.is_empty() { return; }
        crate::render3d::set_shadows_marked(true);
        for (tex, p, size, dir) in &shadows { crate::render3d::flat_sprite(tex, p[0], p[1], p[2], size[0], size[1], [0.5, 0.5], *dir); }
        crate::render3d::set_shadows_marked(false);
    });
}

/// Draws what was gathered: every outline, then every body.
pub fn draw_gathered(sh: &Shaders) {
    if let Some((mut outlines, mut bodies)) = GATHERED.with(|g| g.borrow_mut().take()) {
        crate::frame_parts::timed(|p| &mut p.wait_pose, || collect_later(&mut outlines, &mut bodies));
        let (o, b): (Vec<&[PosedMesh]>, Vec<&[PosedMesh]>) = (outlines.iter().map(Vec::as_slice).collect(), bodies.iter().map(Vec::as_slice).collect());
        let under = b.iter().any(|x| x.iter().any(|m| m.under));
        draw_meshes_shared(sh, &o, &b);
        if under { draw_shadows_again(); }
    }
}

/// One model's outlines and bodies: drawn now, or kept for `draw_gathered`.
pub fn submit_meshes(sh: &Shaders, outlines: Vec<PosedMesh>, mut bodies: Vec<PosedMesh>) {
    if UNDER.with(|u| u.get()) {
        for b in &mut bodies { b.under = true; }
    }
    let now = GATHERED.with(|g| match g.borrow_mut().as_mut() {
        Some((o, b)) => {
            o.push(outlines);
            b.push(bodies);
            None
        }
        None => Some((outlines, bodies)),
    });
    if let Some((o, b)) = now {
        draw_meshes(sh, &[&o], &[&b]);
    }
}

/// Whether the outlines' depth is drawn from the vertices their colour was (RRBTD6_NO_OUTLINEREUSE: sent a second time).
fn outlines_again() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RRBTD6_NO_OUTLINEREUSE").is_none()) && !REUSE_OFF.load(std::sync::atomic::Ordering::Relaxed)
}
/// As `POOL_OFF`, for `outlines_again` (RRBTD6_ALT_REUSE).
pub static REUSE_OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Every outline first, then every body, so no outline is drawn over any part of a tower (also
/// across models that make up one tower, like a Paragon's legs and top).
pub fn draw_meshes(sh: &Shaders, outlines: &[&[PosedMesh]], meshes: &[&[PosedMesh]]) {
    // A pass per cull (a material switch flushes the batch), each in the order given.
    const CULLS: [CullFace; 3] = [CullFace::Nothing, CullFace::Front, CullFace::Back];
    let depth = OUTLINE_DEPTH.load(std::sync::atomic::Ordering::Relaxed) || FX_QUEUE.with(|q| !q.borrow().is_empty());
    let again = depth && outlines_again();
    // Per cull: the draw calls of its outlines, for their depth below.
    let mut calls = [const { 0..0 }; 3];
    // Where the outlines lie whose vertices their bodies use too.
    let mut places: std::collections::HashMap<(u32, u32), macroquad::MeshAt> = std::collections::HashMap::new();
    let next_call = || unsafe { get_internal_gl().quad_gl.next_call() };
    let bodies = |bare: bool, places: &std::collections::HashMap<(u32, u32), macroquad::MeshAt>| for (c, cull) in CULLS.into_iter().enumerate() {
        // The material set: (of `white`, of `under`).
        let mut set: Option<(bool, bool)> = None;
        for m in meshes.iter().flat_map(|x| x.iter()).filter(|m| m.cull == cull && m.bare == bare) {
            if let Some(at) = m.shared.and_then(|s| places.get(&s)) {
                if set != Some((true, m.under)) {
                    gl_use_material(if m.under { &sh.under[c][1] } else { sh.white(cull) });
                    set = Some((true, m.under));
                }
                unsafe { get_internal_gl().quad_gl.mesh_again(at, m.texture.as_ref().map(|t| t.raw_miniquad_id())); }
                continue;
            }
            if set != Some((false, m.under)) {
                // (A mod's `models` override in a match's world pass: mod_shaders.)
                let ov = crate::mod_shaders::model_override(c);
                gl_use_material(ov.as_ref().unwrap_or(match (m.under, bare) {
                    (true, _) => &sh.under[c][if bare { 2 } else { 0 }],
                    (_, true) => &sh.bare[c],
                    _ => sh.for_cull(cull).0,
                }));
                set = Some((false, m.under));
            }
            crate::render3d::draw_geometry(&m.vertices,&m.indices,m.texture.as_ref());
        }
    };
    // (Bodies without the towers' stencil first: the outlines lie over them. Real va_SniperMonkey_paragon, the gun over its platform.)
    bodies(true, &places);
    for (c, cull) in CULLS.into_iter().enumerate() {
        let mat = sh.for_cull(cull).1;
        let from = if again { next_call() } else { 0 };
        let mut using = false;
        for m in outlines.iter().flat_map(|x| x.iter()).filter(|m| m.cull == cull) {
            if !using {
                gl_use_material(mat);
                mat.set_uniform("Forward", sh.forward);
                using = true;
            }
            crate::render3d::draw_geometry(&m.vertices,&m.indices,m.texture.as_ref());
            if let Some(at) = m.shared { places.insert(at, unsafe { get_internal_gl().quad_gl.last_mesh(m.indices.len()) }); }
        }
        if again { calls[c] = from..next_call(); }
    }
    bodies(false, &places);
    if again {
        for (calls, mat) in calls.into_iter().zip(&sh.outline_depth).filter(|(c, _)| !c.is_empty()) {
            gl_use_material(mat);
            mat.set_uniform("Forward", sh.forward);
            unsafe { get_internal_gl().quad_gl.repeat_calls(calls); }
        }
    } else if depth {
        for (cull, mat) in CULLS.into_iter().zip(&sh.outline_depth) {
            let mut using = false;
            for m in outlines.iter().flat_map(|x| x.iter()).filter(|m| m.cull == cull) {
                if !using {
                    gl_use_material(mat);
                    mat.set_uniform("Forward", sh.forward);
                    using = true;
                }
                crate::render3d::draw_geometry(&m.vertices, &m.indices, m.texture.as_ref());
            }
        }
    }
    gl_use_default_material();
}

/// Opt-in A/B check against the original macroquad mesh submission. No readback
/// or profiling occurs during ordinary play.
pub async fn verify_draw_submission(root:&Path){
    fn reference(sh:&Shaders,outlines:&[PosedMesh],meshes:&[PosedMesh]){
        gl_use_material(&sh.outline);sh.outline.set_uniform("Forward",sh.forward);
        for m in outlines{draw_mesh(&Mesh{vertices:m.vertices.clone(),indices:m.indices.to_vec(),texture:m.texture.clone()});}
        gl_use_material(&sh.unlit);
        for m in meshes{draw_mesh(&Mesh{vertices:m.vertices.clone(),indices:m.indices.to_vec(),texture:m.texture.clone()});}
        gl_use_default_material();
    }
    let shaders=Shaders::new();let rt=render_target_ex(256,256,RenderTargetParams{sample_count:1,depth:true});
    let mut camera=crate::render3d::camera([0.0,0.0],256.0,256.0);camera.fovy=70.0;camera.render_target=Some(rt.clone());
    let dir=root.join("models/DartMonkey/tiers");let index:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("index.json")).unwrap()).unwrap();
    let mut cases=0;
    for tier in ["000","500"]{
        let mut model=AnimModel::load(&dir.join(index[tier].as_str().unwrap())).await.expect("Dart tier model");
        for variant in 0..4{
            model.tilt=if variant==3{Some((0.2,-0.1,1.2))}else{None};
            let clip=if variant%2==0{model.idle_clip()}else{model.attack_clip().unwrap_or_else(||model.idle_clip())};
            let (body,outlines)=model.meshes(clip,0.137,[0.0,0.0,0.0],variant as f32*0.7,0.7,variant%2==0,if variant==2{Some([255;4])}else{None});
            let (old_body,old_outlines)=model.meshes_inner(clip,0.137,[0.0,0.0,0.0],variant as f32*0.7,0.7,variant%2==0,if variant==2{Some([255;4])}else{None},false);
            for (old,new) in old_body.iter().chain(&old_outlines).zip(body.iter().chain(&outlines)){
                assert_eq!(old.vertices.len(),new.vertices.len());
                for (a,b) in old.vertices.iter().zip(&new.vertices){
                    assert_eq!(a.position.to_array().map(f32::to_bits),b.position.to_array().map(f32::to_bits));
                    assert_eq!(a.normal.to_array().map(f32::to_bits),b.normal.to_array().map(f32::to_bits));
                    assert_eq!(a.uv.to_array().map(f32::to_bits),b.uv.to_array().map(f32::to_bits));assert_eq!(a.color,b.color);
                }
            }
            for outline in &outlines{assert!(body.iter().any(|m|std::sync::Arc::ptr_eq(&m.indices,&outline.indices)),"body and outline must share index storage");}
            set_camera(&camera);clear_background(BLACK);reference(&shaders,&old_outlines,&old_body);set_default_camera();
            let expected=rt.texture.get_texture_data();
            set_camera(&camera);clear_background(BLACK);draw_meshes(&shaders,&[&outlines],&[&body]);set_default_camera();
            assert_eq!(expected.bytes,rt.texture.get_texture_data().bytes,"GPU pixels changed at tier {tier}, case {variant}");
            assert!(expected.bytes.chunks_exact(4).any(|p|p[0]!=0||p[1]!=0||p[2]!=0),"comparison must draw visible geometry");cases+=1;
        }
        let (mut body,_)=model.meshes(model.idle_clip(),0.1,[0.0;3],0.0,0.7,false,None);
        let mut times=[0.0f64;2];
        for sample in 0..24{
            set_camera(&camera);clear_background(BLACK);gl_use_material(&shaders.unlit);
            let legacy=sample%2==0;let began=std::time::Instant::now();
            for _ in 0..80{for m in &mut body{
                if legacy{
                    // Move/recover the vertex buffer to isolate the old per-draw
                    // index allocation/copy, without adding a vertex clone.
                    let old=Mesh{vertices:std::mem::take(&mut m.vertices),indices:m.indices.to_vec(),texture:m.texture.clone()};
                    draw_mesh(&old);m.vertices=old.vertices;
                }else{crate::render3d::draw_geometry(&m.vertices,&m.indices,m.texture.as_ref());}
            }}
            if sample>=4{times[(!legacy) as usize]+=began.elapsed().as_secs_f64();}gl_use_default_material();set_default_camera();next_frame().await;
        }
        eprintln!("render submission tier {tier}: legacy {:.3} ms, shared {:.3} ms per 80 model submissions",times[0]*1000.0/10.0,times[1]*1000.0/10.0);
    }
    eprintln!("render equivalence: {cases} real-model GPU pixel comparisons passed");
}

/// Background model loading: `request` stages a model directory on its own thread; `load`
/// uploads it when it's needed, waiting only for whatever reading is still left (or loading
/// it on the spot if it was never requested).
#[derive(Default)]
pub struct Prefetch {
    pending: std::collections::HashMap<std::path::PathBuf, std::thread::JoinHandle<Option<Staged>>>,
    warming: Option<(std::path::PathBuf, std::pin::Pin<Box<dyn std::future::Future<Output=AnimModel>>>)>,
}

impl Prefetch {
    fn can_request(&self,dir:&Path)->bool{
        self.pending.len()+usize::from(self.warming.is_some())<4&&!self.pending.contains_key(dir)
            &&self.warming.as_ref().is_none_or(|(path,_)|path!=dir)
    }

    pub fn request(&mut self, dir: std::path::PathBuf) {
        // Completed workers retain their decoded images until consumed, so the
        // pending count bounds both parallel work and retained staging memory.
        if self.can_request(&dir) {
            let d = dir.clone();
            self.pending.insert(dir, std::thread::spawn(move || AnimModel::stage(&d)));
        }
    }

    /// Borrow the persistent prediction path; allocate only when admitting a job.
    pub fn request_path(&mut self,dir:&Path){if self.can_request(dir){self.request(dir.to_owned());}}

    /// Completed obsolete predictions can be dropped. Running jobs still count
    /// toward the limit until they finish; never detach workers while retargeting.
    pub fn retire(&mut self,mut relevant:impl FnMut(&Path)->bool)->usize{
        let before=self.pending.len();
        self.pending.retain(|path,worker|relevant(path)||!worker.is_finished());
        before-self.pending.len()
    }

    pub fn load(&mut self, dir: &Path) -> Option<AnimModel> {
        let _trace=crate::load_work::Trace::new("animation",dir);
        if self.warming.as_ref().is_some_and(|(path,_)|path==dir){
            let (_,mut task)=self.warming.take().unwrap();
            let mut cx=std::task::Context::from_waker(std::task::Waker::noop());
            loop{if let std::task::Poll::Ready(model)=task.as_mut().poll(&mut cx){return Some(model);}std::thread::yield_now();}
        }
        let staged = match self.pending.remove(dir) {
            Some(h) => joined(dir, h),
            None => AnimModel::stage(dir),
        };
        staged.map(AnimModel::from_staged)
    }

    pub async fn load_cooperative(&mut self,dir:&Path)->Option<AnimModel>{
        if self.warming.as_ref().is_some_and(|(path,_)|path==dir){return Some(self.warming.take().unwrap().1.await);}
        let handle=self.pending.remove(dir).unwrap_or_else(||{let path=dir.to_owned();std::thread::spawn(move||AnimModel::stage(&path))});
        while !handle.is_finished(){crate::load_work::yield_once().await;}
        let staged=joined(dir,handle)?;
        Some(AnimModel::from_staged_cooperative(staged).await)
    }

    /// Advance at most one cooperative upload per frame. Disk/decode jobs are
    /// joined only when finished; the normal load path can take over any partial
    /// upload when a display is required immediately, without omitting a frame.
    pub fn advance(&mut self, directory:&Path)->Option<(std::path::PathBuf,Option<AnimModel>)>{
        self.advance_where(|path|path.parent()==Some(directory))
    }

    /// `advance` for the finished jobs `wanted` picks. An upload already in progress is only
    /// polled by a caller that wants it, so two callers never take each other's model.
    pub fn advance_where(&mut self, mut wanted:impl FnMut(&Path)->bool)->Option<(std::path::PathBuf,Option<AnimModel>)>{
        if self.warming.as_ref().is_some_and(|(path,_)|!wanted(path)){return None;}
        if self.warming.is_none(){
            let path=self.pending.iter().filter(|(path,job)|wanted(path)&&job.is_finished())
                .map(|(path,_)|path).min().cloned()?;
            let staged=joined(&path,self.pending.remove(&path).unwrap());
            let Some(staged)=staged else{return Some((path,None));};
            self.warming=Some((path,Box::pin(AnimModel::from_staged_cooperative(staged))));
        }
        let (path,task)=self.warming.as_mut().unwrap();
        let mut cx=std::task::Context::from_waker(std::task::Waker::noop());
        if let std::task::Poll::Ready(model)=task.as_mut().poll(&mut cx){
            let path=path.clone();self.warming=None;Some((path,Some(model)))
        }else{None}
    }
}

/// A loading thread's model; one that couldn't be loaded is named, as it is drawn flat or not at all.
fn joined(dir:&Path,job:std::thread::JoinHandle<Option<Staged>>)->Option<Staged>{
    let end=job.join();
    match &end{
        Err(e)=>eprintln!("model {}: loading crashed: {}",dir.display(),e.downcast_ref::<String>().map(String::as_str).or_else(||e.downcast_ref::<&str>().copied()).unwrap_or("?")),
        Ok(None) if dir.join("meta.json").is_file()=>eprintln!("model {}: not loaded",dir.display()),
        _=>{}
    }
    end.ok().flatten()
}

pub async fn verify_prefetch(root:&Path){
    let directory=root.join("models/bloons");
    let shaders=Shaders::new();
    let target=render_target_ex(256,256,RenderTargetParams{sample_count:1,depth:true});
    let mut camera=crate::render3d::camera([0.0,0.0],256.0,256.0);
    camera.fovy=160.0;camera.render_target=Some(target.clone());
    for name in ["MoabFortified3D","BadFortified3D"]{
        let path=directory.join(name);
        for takeover in [false,true]{
            let mut loader=Prefetch::default();loader.request(path.clone());
            while !loader.pending.get(&path).unwrap().is_finished(){next_frame().await;}
            let mut prepared=if takeover{
                // Start a cooperative upload, then demand this exact model.
                match loader.advance(&directory){Some((_,model))=>model.unwrap(),None=>loader.load(&path).unwrap()}
            }else{loop{if let Some((_,model))=loader.advance(&directory){break model.unwrap();}next_frame().await;}};
            let mut reference=AnimModel::load(&path).await.unwrap();
            set_camera(&camera);clear_background(BLACK);
            reference.draw(&shaders,reference.idle_clip(),0.137,[0.0;3],0.7,0.7,false,None);
            set_default_camera();let expected=target.texture.get_texture_data();
            set_camera(&camera);clear_background(BLACK);
            prepared.draw(&shaders,prepared.idle_clip(),0.137,[0.0;3],0.7,0.7,false,None);
            set_default_camera();assert_eq!(expected.bytes,target.texture.get_texture_data().bytes,"prefetch pixels: {name} takeover={takeover}");
            assert!(expected.bytes.chunks_exact(4).any(|p|p[0]!=0||p[1]!=0||p[2]!=0));
            assert!(loader.pending.is_empty());assert!(loader.warming.is_none());
        }
    }
    eprintln!("prefetch equivalence: 4 exact GPU comparisons passed (background and immediate takeover)");
}

#[cfg(test)]mod prefetch_tests{
    use super::*;
    #[test]fn cancelled_prediction_returns_its_claim_even_after_pixels_move_into_an_upload(){
        let key=("__cancelled_prediction_claim".into(),4,true);
        assert!(crate::render3d::claim_tex(&key));
        let mut tex=StagedTex{key:key.clone(),path:Default::default(),img:Some(Image::gen_image_color(1,1,WHITE)),claimed:true};
        let pixels=tex.img.take();drop(tex);
        assert!(crate::render3d::claim_tex(&key),"a later background job must be able to decode the cancelled prediction");
        crate::render3d::release_decode_claim(&key);drop(pixels);
    }
    #[test]fn retiring_predictions_keeps_running_workers_until_they_finish(){
        let path=std::path::PathBuf::from("__obsolete_prediction");
        let barrier=std::sync::Arc::new(std::sync::Barrier::new(2));let other=barrier.clone();
        let mut p=Prefetch::default();p.pending.insert(path.clone(),std::thread::spawn(move||{other.wait();None}));
        assert_eq!(p.retire(|_|false),0);assert_eq!(p.pending.len(),1);
        barrier.wait();while !p.pending[&path].is_finished(){std::thread::yield_now();}
        assert_eq!(p.retire(|_|false),1);assert!(p.pending.is_empty());
    }
    #[test]fn obsolete_finished_predictions_free_slots_without_exceeding_the_limit(){
        let mut p=Prefetch::default();let paths:Vec<_>=(0..4).map(|i|std::path::PathBuf::from(format!("__prediction_{i}"))).collect();
        for path in &paths{p.request_path(path);}
        while p.pending.values().any(|h|!h.is_finished()){std::thread::yield_now();}
        assert_eq!(p.retire(|path|path==paths[0].as_path()),3);assert!(p.pending.contains_key(&paths[0]));
        for i in 0..8{p.request(std::path::PathBuf::from(format!("__replacement_{i}")));}
        assert_eq!(p.pending.len(),4);
    }
    #[test]fn background_advance_never_joins_a_running_worker(){
        let path=std::path::PathBuf::from("prefetch-test/model");
        let barrier=std::sync::Arc::new(std::sync::Barrier::new(2));let worker_barrier=barrier.clone();
        let mut loader=Prefetch::default();
        loader.pending.insert(path.clone(),std::thread::spawn(move||{worker_barrier.wait();None}));
        assert!(loader.advance(Path::new("prefetch-test")).is_none());
        barrier.wait();assert!(loader.load(&path).is_none());
    }
    #[test]fn posed_buffers_reuse_storage_only_after_mesh_drop(){
        POSE_POOL.with(|p|*p.borrow_mut()=PosePool::default());
        let vertices=take_pose_vertices(128);let pointer=vertices.as_ptr();
        let mesh=PosedMesh{vertices,indices:std::sync::Arc::from([0,1,2]),texture:None,cull:CullFace::Nothing, bare: false, under: false, owed: None, shared: None };
        let other=take_pose_vertices(128);assert_ne!(pointer,other.as_ptr());
        drop(mesh);let reused=take_pose_vertices(128);assert_eq!(pointer,reused.as_ptr());assert!(reused.is_empty());
        recycle_pose_vertices(reused);recycle_pose_vertices(other);
    }
    #[test]fn posed_buffer_cache_has_a_hard_byte_and_entry_limit(){
        POSE_POOL.with(|p|*p.borrow_mut()=PosePool::default());
        for _ in 0..300{recycle_pose_vertices(Vec::with_capacity(4096));}
        POSE_POOL.with(|p|{let p=p.borrow();assert!(p.bytes<=POSE_POOL_BYTES);assert!(p.entries<=256);assert_eq!(p.bytes,p.buffers.iter().flatten().map(|v|v.capacity()*std::mem::size_of::<Vertex>()).sum::<usize>());});
    }
    #[test]fn identical_animation_payloads_share_without_changing_sampling(){
        let bytes=[1,2,3,4,5,6,127,0,129,0,11,12,13,14,15,16,64,63,192,0];let bounds=Some(([-2.0,3.0,4.0],[8.0,9.0,10.0]));
        let a=shared_frames(&bytes,bounds);let b=shared_frames(&bytes,bounds);
        assert!(std::sync::Arc::ptr_eq(&a,&b));
        let decoded=Frames::from_q(&bytes,bounds.unwrap().0,bounds.unwrap().1);
        for blend in [0.0,0.25,0.37,0.75,1.0]{assert_eq!(a.lerp(0,1,blend),decoded.lerp(0,1,blend));}
        let different=shared_frames(&bytes,Some(([0.0;3],[1.0;3])));
        assert!(!std::sync::Arc::ptr_eq(&a,&different));assert_ne!(a.lerp(0,0,0.0),different.lerp(0,0,0.0));
        let mut changed=bytes;changed[0]=9;assert!(!std::sync::Arc::ptr_eq(&a,&shared_frames(&changed,bounds)));
    }
    #[test]fn repeated_frames_share_memory_with_exact_interpolation(){
        let a=[1,2,3,4,5,6,127,0,129,0,11,12,13,14,15,16,64,63,192,0];
        let mut b=a;b[0]=99;
        let source:Vec<u8>=[a,a,a,b,a,b,a,a].into_iter().flatten().collect();
        let direct=Frames::from_q(&source,[-2.0;3],[7.0;3]);
        let compact=shared_frames_for_model(&source,Some(([-2.0;3],[7.0;3])),2);
        assert_eq!(compact.q.len(),4);
        assert!(compact.frame_bases.is_some());
        for f0 in 0..8{for f1 in 0..8{for v in 0..2{for u in [0.0,0.125,0.37,0.5,1.0]{
            assert_eq!(direct.lerp(f0*2+v,f1*2+v,u),compact.lerp(compact.frame_base(f0,2)+v,compact.frame_base(f1,2)+v,u));
        }}}}
    }
    #[test]fn offline_quantization_matches_the_previous_float_runtime(){
        let values:Vec<f32>=(0..1200).map(|i|(i as f32*0.17).sin()*40.0).collect();
        let source:Vec<u8>=values.iter().flat_map(|x|x.to_le_bytes()).collect();
        let mut bytes=Vec::new();let (lo,hi,hash)=write_runtime_quantized(&source,&mut bytes).unwrap();
        assert_eq!(hash,blake3::hash(&bytes));
        let direct=Frames::from_f32(&source);let q=Frames::from_q(&bytes,lo,hi);
        let mut reference_lo=[f32::MAX;3];let mut reference_hi=[f32::MIN;3];
        for c in values.chunks_exact(6){for k in 0..3{reference_lo[k]=reference_lo[k].min(c[k]);reference_hi[k]=reference_hi[k].max(c[k]);}}
        assert_eq!(lo,reference_lo);assert_eq!(hi,reference_hi);
        let span:[f32;3]=[0,1,2].map(|k|(hi[k]-lo[k]).max(1e-9));
        for (i,c) in values.chunks_exact(6).enumerate(){
            for k in 0..3{assert_eq!(q.q[i].p[k],(((c[k]-lo[k])/span[k])*65535.0).round().clamp(0.0,65535.0) as u16);}
            for k in 0..3{assert_eq!(q.q[i].n[k],(c[k+3].clamp(-1.0,1.0)*127.0).round() as i8);}
            for u in [0.0,0.37,1.0]{assert_eq!(direct.lerp(i,(i+1)%q.q.len(),u),q.lerp(i,(i+1)%q.q.len(),u));}
        }
    }
    /// RRBTD6_POSE_MODELS=<a models folder>: every model there (its turning parts, crossfades, inner poses, outlines) is drawn the same
    /// from frames worked out one at a time as from all of them (what RRBTD6_ALL_FRAMES=1 loads).
    #[test]
    #[ignore]
    fn models_pose_the_same_from_single_frames(){
        fn folders(dir:&Path,out:&mut Vec<std::path::PathBuf>){
            for e in std::fs::read_dir(dir).into_iter().flatten().flatten(){
                if e.file_type().is_ok_and(|t|t.is_dir()){folders(&e.path(),out);}
                else if e.file_name()=="skin.bin"{out.push(dir.to_path_buf());}
            }
        }
        let mut dirs=Vec::new();folders(Path::new(&std::env::var("RRBTD6_POSE_MODELS").expect("RRBTD6_POSE_MODELS")),&mut dirs);dirs.sort();
        // (No graphics here: the models go without their pictures.)
        let model=|dir:&Path|{let mut s=AnimModel::stage(dir)?;s.shadow.clear();for p in &mut s.parts{p.tex=None;p.fx_spec=None;}Some(AnimModel::from_staged(s))};
        let (mut models,mut turning,mut moved,mut poses,mut vertices)=(0,0,0,0usize,0usize);
        for dir in &dirs{
            let (Some(mut one),Some(mut all))=(model(dir),model(dir)) else{eprintln!("not loaded: {}",dir.display());continue};
            if one.frames.skin.is_none(){continue;}
            let (nv,count)=one.frames.skin.as_ref().unwrap().skin.size();
            let meta:serde_json::Value=serde_json::from_slice(&std::fs::read(dir.join("meta.json")).unwrap()).unwrap();
            let bound=|k:&str|->[f32;3]{std::array::from_fn(|i|meta["quant"][k][i].as_f64().unwrap() as f32)};
            let bytes=crate::animation_storage::read(dir,"anim_q.bin",(nv*count*10) as u64).unwrap();
            all.frames=shared_frames_for_model(&bytes,Some((bound("min"),bound("max"))),nv);
            assert!(all.frames.skin.is_none()&&one.frames.skin.is_some());
            let mut draw=|c:usize,t:f32,age:f32,blend:Option<(usize,f32,f32)>|->Vec<[u32;13]>{
                let mut two=[&mut one,&mut all].map(|m|{
                    m.blend=blend;m.inner_age=Some(age);
                    let (body,outline)=m.meshes(c,t,[3.0,0.0,-7.0],0.6,0.7,true,None);
                    body.iter().chain(&outline).flat_map(|m|&m.vertices).map(|v|{
                        let mut a=[0u32;13];
                        for (a,b) in a.iter_mut().zip(v.position.to_array().into_iter().chain(v.uv.to_array()).chain(v.normal.to_array()).map(f32::to_bits).chain(v.color.map(u32::from))){*a=b;}
                        a
                    }).collect::<Vec<_>>()
                });
                assert!(two[0]==two[1],"{} clip {c} at {t}, age {age}, blend {blend:?}",dir.display());
                poses+=1;vertices+=two[0].len();
                std::mem::take(&mut two[0])
            };
            let clips=all_clips(&meta);
            for c in 0..clips{
                for (k,t) in [0.0f32,0.137,0.71,2.33].into_iter().enumerate(){
                    let age=[0.0,0.4,1.9,31.7][k];
                    draw(c,t,age,None);
                    draw(c,t,age,Some(((c+1)%clips,t*0.5,0.35)));
                }
            }
            let has_turns=dir.join("turns.json").exists();
            if has_turns{turning+=1;if draw(0,0.137,0.0,None)!=draw(0,0.137,0.37,None){moved+=1;}}
            models+=1;
        }
        eprintln!("single frames: {models} models drawn the same, {turning} with turning parts ({moved} of them turned), {poses} poses, {vertices} vertices");
        assert!(models>0);
    }
    fn all_clips(meta:&serde_json::Value)->usize{meta["anims"].as_array().map_or(0,|a|a.len())}
    #[cfg(target_arch="x86_64")]
    #[test]fn plain_poses_are_the_same_either_way(){
        let mut r=0x9e37_79b9_7f4a_7c15u64;let mut next=||{r^=r<<13;r^=r>>7;r^=r<<17;r};
        let mut row=||->Vec<QVert>{(0..257).map(|i|{let x=next();let n=if i%50==0{[0;3]}else{[(x>>40) as i8,(x>>48) as i8,(x>>56) as i8]};QVert{p:[x as u16,(x>>16) as u16,(x>>32) as u16],n}}).collect()};
        let (a,b)=(row(),row());let uv:Vec<Vec2>=(0..257).map(|i|vec2(i as f32*0.01,0.3)).collect();
        let f=Frames{q:Vec::new(),frame_bases:None,lo:[-11.3,0.2,-7.7],step:[3.1e-4,2.7e-4,3.3e-4],skin:None};
        let widths:Vec<([u8;4],f32)>=(0..200).map(|i|([i as u8,1,2,255],0.1*i as f32)).collect();
        let bits=|v:&[Vertex]|->Vec<([u32;9],[u8;4])>{v.iter().map(|v|{let (p,n)=(v.position,v.normal);
            // (-0 and 0 are one number.)
            ([p.x,p.y,p.z,v.uv.x,v.uv.y,n.x,n.y,n.z,n.w].map(|x|(x+0.0).to_bits()),v.color)}).collect()};
        for k in 0..400{
            let t=k as f32*0.137;let (s,co)=t.sin_cos();let (u,ds)=((t*3.1).fract(),if k%3==0{1.0}else{0.83});let pos=[t%300.0-150.0,3.0*(k%2) as f32,t%200.0-100.0];
            let color=if k%2==0{Some([9;4])}else{None};
            let (mut body,mut hull)=(Vec::new(),Vec::new());
            pose_plain(&f,&a,&b,&uv,&PlainLook{u,turn:(s,co),scale:ds,pos,color:[1,2,3,4]},&mut body,Some(Hull{of:&widths,all:([7;4],0.5),color,scale:0.7,out:Some(&mut hull)}));
            // (One set for both: the outline's, with the body's texture places.)
            let mut both=Vec::new();
            pose_plain(&f,&a,&b,&uv,&PlainLook{u,turn:(s,co),scale:ds,pos,color:[255;4]},&mut both,Some(Hull{of:&widths,all:([7;4],0.5),color,scale:0.7,out:None}));
            let (mut body1,mut hull1)=(Vec::new(),Vec::new());
            for i in 0..a.len(){
                let (vp,vn)=f.mix(&a[i],&b[i],u);let rot=|x:f32,z:f32|(x*co+z*s,-x*s+z*co);
                let ((px,pz),(nx,nz))=(rot(vp[0],vp[2]),rot(vn[0],vn[2]));
                let p=gl(px*ds+pos[0],vp[1]*ds+pos[1],pz*ds+pos[2]);let n=gl(nx,vn[1],nz).normalize_or_zero();
                let (col,w)=widths.get(i).copied().unwrap_or(([7;4],0.5));
                hull1.push(Vertex{position:p,uv:Vec2::ZERO,color:color.unwrap_or(col),normal:n.extend(w*0.7)});
                body1.push(Vertex{position:p,uv:uv[i],color:[1,2,3,4],normal:n.extend(0.0)});
            }
            assert!(bits(&body)==bits(&body1)&&bits(&hull)==bits(&hull1),"pose {k}");
            let hull2:Vec<Vertex>=hull1.iter().zip(&uv).map(|(v,&uv)|Vertex{uv,..*v}).collect();
            assert!(bits(&both)==bits(&hull2),"shared pose {k}");
        }
    }
    /// A clip of no frames plays one: at the end of the animation that was the frame after the last.
    #[test]fn a_clip_of_no_frames_at_the_end_shows_the_last_frame(){
        let dir=std::env::temp_dir().join(format!("rrbtd6-empty-clip-{}",std::process::id()));std::fs::create_dir_all(&dir).unwrap();
        let clip=|name:&str,offset:u32,frames:u32|serde_json::json!({"name":name,"offset":offset,"frames":frames,"fps":30,"loop":false,"duration":1});
        let meta=serde_json::json!({"vertex_count":3,"quant":{"min":[0,0,0],"max":[1,1,1]},"parts":[],"anims":[clip("idle",0,2),clip("empty",2,0)]});
        for (file,bytes) in [("meta.json",meta.to_string().into_bytes()),("verts.bin",vec![0;24]),("idx.bin",vec![]),("anim_q.bin",vec![0;60])]{std::fs::write(dir.join(file),bytes).unwrap();}
        let st=AnimModel::stage(&dir).expect("still loads");
        assert_eq!(st.clips.iter().map(|c|(c.offset,c.frames)).collect::<Vec<_>>(),[(0,2),(1,1)]);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]fn frames_in_use_stay_and_old_ones_go_when_room_runs_out(){
        assert_eq!(frame_age_limit(&[10,10,10,10,10],100),5);
        assert_eq!(frame_age_limit(&[10,10,10,10,10],45),4);
        assert_eq!(frame_age_limit(&[50,50,50,10,10],45),3,"the last two seconds' always stay");
    }
    #[test]fn changing_frames_keep_the_direct_layout(){
        let source:Vec<u8>=(0..40).collect();
        let compact=shared_frames_for_model(&source,Some(([0.0;3],[1.0;3])),2);
        assert!(compact.frame_bases.is_none());
        assert_eq!(compact.frame_base(1,2),2);
    }
    #[test]fn shared_animation_cache_does_not_keep_unused_frames_alive(){
        let a=shared_frames(&[99,87,65,43,21,9,12,23,34,0],Some(([12.0;3],[34.0;3])));
        let weak=std::sync::Arc::downgrade(&a);drop(a);assert!(weak.upgrade().is_none());
    }
    #[test]fn concurrent_staging_reuses_one_animation_allocation(){
        let handles:Vec<_>=(0..8).map(|_|std::thread::spawn(||shared_frames(&[78,56,34,12,1,2,3,4,5,0],Some(([45.0;3],[67.0;3]))))).collect();
        let frames:Vec<_>=handles.into_iter().map(|h|h.join().unwrap()).collect();
        assert!(frames.iter().all(|f|std::sync::Arc::ptr_eq(&frames[0],f)));
    }
    #[test]
    #[ignore="requires an unconverted local float animation"]
    fn local_float_representation(){
        let dir=std::env::var_os("RRBTD6_FLOAT_FIXTURE").unwrap();let path=std::path::Path::new(&dir);
        let meta:serde_json::Value=serde_json::from_slice(&std::fs::read(path.join("meta.json")).unwrap()).unwrap();
        assert!(meta.get("quant").is_none());
        let count=meta["anims"].as_array().unwrap().iter().map(|a|a["offset"].as_u64().unwrap()+a["frames"].as_u64().unwrap()).max().unwrap();
        let source=crate::animation_storage::read(path,"anim.bin",count*meta["vertex_count"].as_u64().unwrap()*24).unwrap();
        let start=std::time::Instant::now();let direct=Frames::from_f32(&source);let old=start.elapsed();
        let mut bytes=Vec::new();let (lo,hi,_)=write_runtime_quantized(&source,&mut bytes).unwrap();
        let start=std::time::Instant::now();let canonical=Frames::from_q(&bytes,lo,hi);let new=start.elapsed();
        assert_eq!(direct.q.len(),canonical.q.len());assert_eq!(direct.lo,canonical.lo);assert_eq!(direct.step,canonical.step);
        for (a,b) in direct.q.iter().zip(&canonical.q){assert_eq!(a.p,b.p);assert_eq!(a.n,b.n);}
        eprintln!("Float representation: {} -> {} bytes decoded; conversion {:.2} -> {:.2} ms; every runtime position/normal exact",source.len(),bytes.len(),old.as_secs_f64()*1000.0,new.as_secs_f64()*1000.0);
    }
    #[test]
    #[ignore="requires local MonkeyVillage assets"]
    fn local_repeated_frame_ram(){
        let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../local_extracted/models/MonkeyVillage");
        let meta:serde_json::Value=serde_json::from_slice(&std::fs::read(path.join("meta.json")).unwrap()).unwrap();
        let nverts=meta["vertex_count"].as_u64().unwrap() as usize;
        let count=meta["anims"].as_array().unwrap().iter().map(|a|a["offset"].as_u64().unwrap()+a["frames"].as_u64().unwrap()).max().unwrap() as usize;
        let source=crate::animation_storage::read(&path,"anim_q.bin",(count*nverts*10) as u64).unwrap();
        let bound=|k:&str|[0,1,2].map(|i|meta["quant"][k][i].as_f64().unwrap() as f32);
        let direct=Frames::from_q(&source,bound("min"),bound("max"));
        let compact=shared_frames_for_model(&source,Some((bound("min"),bound("max"))),nverts);
        for frame in 0..count{for v in 0..nverts{for u in [0.0,0.37,1.0]{
            let next=(frame+1)%count;
            assert_eq!(direct.lerp(frame*nverts+v,next*nverts+v,u),compact.lerp(compact.frame_base(frame,nverts)+v,compact.frame_base(next,nverts)+v,u));
        }}}
        let before=direct.q.len()*std::mem::size_of::<QVert>();
        let after=compact.q.len()*std::mem::size_of::<QVert>()+compact.frame_bases.as_ref().map_or(0,|x|x.len()*std::mem::size_of::<usize>());
        assert!(after<before);
        eprintln!("Village animation RAM: {before} -> {after} bytes; all frames/vertices and three interpolation weights exact");
    }
    #[test]
    #[ignore="requires local exported Desperado tier assets"]
    fn shared_exported_animations(){
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../local_extracted/models/Desperado/tiers");
        let frames:Vec<_>=["500","501","502","510","520"].into_iter().map(|tier|{
            let path=root.join(format!("{tier}-Desperado"));
            let meta:serde_json::Value=serde_json::from_slice(&std::fs::read(path.join("meta.json")).unwrap()).unwrap();
            let bounds=|key:&str|[0,1,2].map(|i|meta["quant"][key][i].as_f64().unwrap() as f32);
            shared_frames(&crate::animation_storage::read(&path,"anim_q.bin",meta["anims"].as_array().unwrap().iter().map(|a|a["offset"].as_u64().unwrap()+a["frames"].as_u64().unwrap()).max().unwrap()*meta["vertex_count"].as_u64().unwrap()*10).unwrap(),Some((bounds("min"),bounds("max"))))
        }).collect();
        assert!(frames.iter().all(|f|std::sync::Arc::ptr_eq(&frames[0],f)));
        let bytes=frames[0].q.len()*std::mem::size_of::<QVert>();
        eprintln!("Identical exported animations: 5 models share {:.1} MiB, avoiding {:.1} MiB of copies",bytes as f64/1048576.0,4.0*bytes as f64/1048576.0);
    }
    #[test]fn finished_workers_still_count_toward_the_staging_limit(){
        let mut p=Prefetch::default();
        let paths:Vec<_>=(0..16).map(|i|std::path::PathBuf::from(format!("__missing_prefetch_test_{i}"))).collect();
        for path in &paths{p.request(path.clone());}
        assert_eq!(p.pending.len(),4);
        for path in paths{assert!(p.load(&path).is_none());}
        assert!(p.pending.is_empty());
    }
}

#[cfg(test)]
mod state_clip_tests {
    use super::*;
    /// Models re-exported 2026-11-17 for their missing state clips (VISUALS.md): each stages from
    /// disk, every state names a clip it has, and state_flags.json has one entry per state.
    #[test]
    fn reexported_models_have_every_state_clip() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../local_extracted/models");
        if !root.exists() {
            return;
        }
        let dirs = [
            "Druid/tiers/HeartOfVengeance",
            "Druid/tiers/301-Druid",
            "air/011-HeliPilot",
            "BananaFarmerPro/tiers/BananaFarmerPro010",
            "Desperado/tiers/000-Desperado",
            "Desperado/tiers/030-Desperado",
            "Skywarden/tiers/SkyWarden140",
            "BombShooter/tiers/BOMBParagonLvl3",
            "DartlingGunner/tiers/031-DartlingGunner",
            "air/003-Bloonscrapper",
            "air/004-Bloonscrapper",
            "air/005-Bloonscrapper",
        ];
        for d in dirs {
            let st = AnimModel::stage(&root.join(d)).unwrap_or_else(|| panic!("{d} doesn't stage"));
            assert!(!st.states.is_empty(), "{d}: no states.json");
            for s in st.states.iter().flatten() {
                assert!(st.clips.iter().any(|c| &c.name == s), "{d}: state clip {s:?} missing");
            }
            assert_eq!(st.state_flags.len(), st.states.len(), "{d}: state_flags.json");
        }
    }
}

#[cfg(test)]
mod spin_tests {
    /// spin.json (tools/assets/export_spin.py) reaches the staged parts: a Chinook's two rotors
    /// turn (the rear one backwards), its body doesn't. Skipped without the local assets.
    #[test]
    fn heli_rotors_are_staged_spinning() {
        let dir = crate::root().join("models/air/041-HeliPilot");
        if !dir.join("spin.json").exists() {
            eprintln!("skipped: no {}", dir.display());
            return;
        }
        let st = super::AnimModel::stage(&dir).expect("stages");
        let spins: Vec<Option<(f32, f32)>> = st.parts.iter().map(|p| p.spin).collect();
        let rps: Vec<f32> = spins.iter().flatten().map(|s| s.0).collect();
        assert!(rps.contains(&2.0) && rps.contains(&-2.0), "{spins:?}");
        assert!(spins.iter().any(|s| s.is_none()), "the body doesn't spin: {spins:?}");
    }
}

#[cfg(test)]
mod boss_model_tests {
    /// Every boss model setup made loads: one that doesn't is drawn as a flat picture (seen 2026-12-28).
    /// Skipped without the local assets.
    #[test]
    fn every_boss_model_loads() {
        let Ok(dirs) = std::fs::read_dir(crate::root().join("models/bosses")) else { return };
        let bad: Vec<String> = dirs.flatten().filter(|d| d.path().join("meta.json").is_file())
            .filter(|d| super::AnimModel::stage(&d.path()).is_none()).map(|d| d.file_name().to_string_lossy().into_owned()).collect();
        assert!(bad.is_empty(), "these don't load: {bad:?}");
    }
}

#[cfg(test)]
mod triggered_tests {
    use super::*;
    fn turn(j: &str) -> crate::render3d::TweenAnim { crate::render3d::TweenAnim::parse(&serde_json::from_str(j).unwrap()).unwrap() }
    #[test]
    fn an_apaches_guns_spin_up_and_kick() {
        let still = r#"{"keys":[],"axis":[0,1,0]}"#;
        let kick = r#"{"keys":[[0,0,4.9100661,4.9100661],[0.2653913,1.0098705,-1.3851423,-1.3851423],[1,0,-0.757403,-0.757403]],"duration":0.3,"loop":false,"axis":[0,1,0]}"#;
        let t = Turns {
            list: vec![(vec![0], Quat::IDENTITY, turn(still)), (vec![1], Quat::IDENTITY, turn(kick))],
            rotors: vec![None, None],
            triggers: vec![Some((3, Called::SpinUp { start: Vec3::ZERO, min: Vec3::ZERO, max: vec3(0.0, 0.0, 780.0), accel: vec3(0.0, 0.0, 330.0), down_after: Some(0.5) })),
                Some((2, Called::Shift(Vec3::ZERO, vec3(0.0, 0.0, -2.5))))],
            anchors: vec![Affine3A::IDENTITY; 2],
        };
        let mut st = Triggered::default();
        // A new display's guns kick once by themselves; the nose gun waits for a shot.
        t.run(&mut st, &[], 100);
        let k = t.run(&mut st, &[], 105);
        assert!((k[1].1.z + 2.5).abs() < 0.05, "{:?}", k[1]);
        assert_eq!(st.turns[0].speed.z, 0.0);
        assert_eq!(t.run(&mut st, &[], 130)[1].1.z, 0.0);
        // One call: 30 steps up, then down again; calls that go on: up to 780 and no further.
        t.run(&mut st, &[(131, 3)], 160);
        assert!((st.turns[0].speed.z - 165.0).abs() < 6.0, "{}", st.turns[0].speed.z);
        t.run(&mut st, &[(131, 3)], 200);
        assert_eq!(st.turns[0].speed.z, 0.0);
        for s in 201..400 { t.run(&mut st, &[(s, 3)], s); }
        assert_eq!(st.turns[0].speed.z, 780.0);
        // The wing guns' own trigger; the nose gun's is another.
        assert!(t.run(&mut st, &[(401, 2)], 405)[1].1.z < -2.0);
    }
}
