//! The 3D scene behind the boss screen: BossEventScreen.LoadBossBackground (58.2 @0x180d1ea50)
//! instantiates the boss's world prefab (BossData +0x20) and its title (+0x28) and tells the
//! world's Animator the difficulty ("Difficulty" 1 Normal, 2 Elite: each state plays the boss's
//! idle and shows its island, the two between them the change). The prefab's own camera is the one
//! registered as the screen's background. Data: tools/assets/export_boss_worlds.py.
use crate::map_motion::{MapMotion, Script};
use crate::particles::Particles;
use crate::render3d::Model;
use macroquad::prelude::*;
use std::path::Path;

#[derive(serde::Deserialize)]
struct Ratios { ratio4_3: f32, ratio16_9: f32 }
#[derive(serde::Deserialize)]
struct CameraData { pos: [f32; 3], rot: [f32; 4], near: f32, far: f32, background: [f32; 4], ratios: Option<Ratios> }
#[derive(serde::Deserialize)]
struct WorldData { camera: CameraData, #[serde(default)] scripts: Vec<Script> }
#[derive(serde::Deserialize)]
struct EffectData { effect: String, path: String, pos: [f32; 3] }
struct Effect { data: EffectData, tag: u64, on: bool }

/// The sounds of the scene's animation clips from one difficulty to the other (AnimationEvents of `<boss>WorldNormal2Elite`
/// and `...Elite2Normal`, 58.2 bundles): (seconds into the clip, sound clip).
fn switch_sounds(boss: &str, elite: bool) -> &'static [(f32, &'static str)] {
    match boss {
        "Bloonarius" => &[(0.083, "BossBloonariusSubmerge"), (0.75, "BossBloonariusEmerge")],
        "Lych" => if elite { &[(0.0, "BossLychEtherealize")] } else { &[(0.067, "BossLychEtherealize")] },
        "Vortex" => &[(0.0, "VortexSpawn")],
        "Dreadbloon" => &[(0.0, "BossDreadBloonSceneSwap")],
        "Phayze" => &[(0.0, "BossPhayzeSwitch")],
        "Blastapopoulos" => &[(0.0, "BossBlastapopoulosSwitch")],
        "Diamondback" => if elite { &[(0.0, "BossDiamondbackSwitchEclipse"), (1.167, "BossDiamondbackSwitch")] }
            else { &[(0.0, "BossDiamondbackSwitchSun"), (1.167, "BossDiamondbackSwitch")] },
        _ => &[],
    }
}

pub(super) struct BossWorld {
    pub boss: String,
    model: Model,
    motion: Option<MapMotion>,
    data: WorldData,
    /// The scene's root object: its Animator has the "Difficulty" parameter.
    root: String,
    particles: Particles,
    effects: Vec<Effect>,
    scrolls: Vec<(Script, Vec<usize>, f32)>,
    shaders: crate::anim::Shaders,
    opaque: Material,
    began: f64,
    last: f64,
    /// The difficulty it was last drawn with.
    elite: Option<bool>,
}

/// (RatioFovSetter picks by the screen's shape: the wide field of view from 14:9 on, as at home.)
fn fov_degrees(camera: &CameraData, aspect: f32) -> f32 {
    let Some(r) = &camera.ratios else { return 21.7 };
    if aspect - 1.555_555_6 > -0.01 { r.ratio16_9 } else { r.ratio4_3 }
}

/// Writes alpha 1 and no colour.
fn alpha_only() -> Option<Material> {
    use macroquad::miniquad::{BlendFactor, BlendState, Equation, PipelineParams};
    load_material(ShaderSource::Glsl {
        vertex: "#version 100\nattribute vec3 position; uniform mat4 Model; uniform mat4 Projection; void main() { gl_Position = Projection * Model * vec4(position, 1.0); }",
        fragment: "#version 100\nprecision mediump float; void main() { gl_FragColor = vec4(0.0, 0.0, 0.0, 1.0); }",
    }, MaterialParams { pipeline_params: PipelineParams {
        color_blend: Some(BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One)),
        alpha_blend: Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::Zero)),
        ..Default::default()
    }, ..Default::default() }).ok()
}

impl BossWorld {
    pub async fn load(root: &Path, boss: &str) -> Option<Self> {
        let dir = root.join("models/boss_worlds").join(boss);
        let data: WorldData = match serde_json::from_str(&std::fs::read_to_string(dir.join("world.json")).ok()?) {
            Ok(d) => d,
            Err(e) => { eprintln!("boss scene {boss}: {e}"); return None; }
        };
        let model = Model::load(&dir).await?;
        let mut motion = MapMotion::load(&dir, &model);
        if let Some(m) = &mut motion { data.scripts.iter().for_each(|s| m.add_script(s)); }
        let scrolls = data.scripts.iter().filter(|s| s.kind == "scroll").map(|s| (s.clone(), model.parts_at_path(&s.path), 0.0)).collect();
        let effects: Vec<EffectData> = std::fs::read(root.join(format!("effects/world_{boss}World.json"))).ok()
            .and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let effects = effects.into_iter().enumerate().map(|(i, data)| Effect { data, tag: i as u64 + 1, on: false }).collect();
        let now = get_time();
        Some(Self { boss: boss.to_owned(), model, motion, data, root: format!("{boss}World"), particles: Particles::new(root), effects, scrolls,
            shaders: crate::anim::Shaders::new(), opaque: alpha_only()?, began: now, last: now, elite: None })
    }

    /// Draws the scene over the whole screen, its Animator told the difficulty.
    pub fn draw(&mut self, elite: bool) {
        let now = get_time();
        let dt = ((now - self.last) as f32).clamp(0.0, 0.1);
        self.last = now;
        let time = (now - self.began) as f32;
        if self.elite.replace(elite).is_some_and(|was| was != elite) {
            for &(at, clip) in switch_sounds(&self.boss, elite) {
                crate::ui_sound::queue(clip, 1.0, at, "boss screen switch");
            }
        }
        if let Some(m) = &mut self.motion {
            m.set_param(&self.root, "Difficulty", if elite { 2.0 } else { 1.0 });
            m.update(&mut self.model, time);
        }
        for (s, parts, at) in &mut self.scrolls {
            *at += dt * s.speed;
            if *at > s.range[1] { *at = s.range[0]; }
            for fx in parts.iter().filter_map(|&p| self.model.fx[p].as_ref()) { fx.set_prop("_MainTex_ST", 2, *at); }
        }
        for e in &mut self.effects {
            let (at, on) = match self.motion.as_ref().and_then(|m| m.node(&e.data.path)) {
                Some((m, on)) => (m.w_axis.truncate().to_array(), on),
                None => (e.data.pos, true),
            };
            if on && !e.on { self.particles.spawn_scene_tagged(&e.data.effect, at, e.tag); }
            if !on && e.on { self.particles.kill(e.tag); }
            if on {
                self.particles.set_pos(e.tag, at);
                if let Some(m) = &self.motion {
                    let (set, times) = (m.colour(&e.data.path, "m_Color"), m.colour(&e.data.path, "_Color"));
                    if set.iter().chain(&times).any(Option::is_some) { self.particles.set_paint(e.tag, set, times.map(|v| v.unwrap_or(1.0))); }
                }
            }
            e.on = on;
        }
        self.particles.update(dt, 1.0);
        // (Developer only: which effects and parts show.)
        if std::env::var_os("RRBTD6_BOSS_NOTES").is_some() && time > 3.0 && time - dt <= 3.0 {
            for e in &self.effects { eprintln!("boss scene: effect {} {} {}", e.data.effect, e.data.path, e.on); }
            eprintln!("boss scene: {}", self.model.shown_note());
        }

        let c = &self.data.camera;
        let gl = crate::render3d::gl;
        let rot = Quat::from_array(c.rot).normalize();
        let axis = |v: Vec3| { let v = rot * v; gl(v.x, v.y, v.z) };
        let (forward, up) = (axis(Vec3::Z), axis(Vec3::Y));
        let position = gl(c.pos[0], c.pos[1], c.pos[2]);
        let aspect = screen_width() / screen_height().max(1.0);
        let fovy = fov_degrees(c, aspect).to_radians();
        clear_background(Color::from_vec(Vec4::from_array(c.background)));
        let camera = Camera3D { position, target: position + forward, up, fovy, aspect: Some(aspect), projection: Projection::Perspective,
            z_near: c.near, z_far: c.far, ..Default::default() };
        set_camera(&camera);
        crate::fx::set_camera(&camera);
        crate::fx::plain_alpha(true);
        self.model.draw_outlined_scene(&self.shaders, forward, time);
        let right = forward.cross(up);
        if std::env::var_os("RRBTD6_BOSS_NOFX").is_none() { self.particles.draw_scene(right, up, screen_height() / (2.0 * (fovy * 0.5).tan() * 421.0), screen_height()); }
        crate::fx::plain_alpha(false);
        set_default_camera();
        // (The scene's materials write alphas of their own, some 0: the window and a screenshot of it stay opaque.)
        gl_use_material(&self.opaque);
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), WHITE);
        gl_use_default_material();
    }
}
