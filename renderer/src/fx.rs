//! Map materials drawn with the game's own shaders (animated water, waterfalls, god rays...).
//! tools/assets/dxbc_glsl.py translates each shader's D3D11 bytecode to GLSL 330 at export time
//! (local_extracted/shaders/<name>.json, with its constant-buffer layout and render state); here
//! the constant buffers are filled the way Unity fills them: material properties by name, plus
//! the globals these shaders read (time, the camera's view-projection, identity object matrices).

use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, CullFace, Equation, PipelineParams, TextureWrap};
use macroquad::prelude::*;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

/// One constant buffer of one stage: `uniform vec4 <uniform>[regs]`.
struct Cb {
    uniform: String,
    regs: usize,
    /// (property, byte offset, components)
    vectors: Vec<(String, usize, usize)>,
    /// (property, byte offset): 4 registers, column-major.
    matrices: Vec<(String, usize)>,
}

pub struct FxShader {
    mat: Material,
    vs: Vec<Cb>,
    fs: Vec<Cb>,
    /// (material texture property, sampler slot)
    textures: Vec<(String, usize)>,
    texture_defaults: Value,
    /// Drawn with `through_alpha`; this is the same with its own blend, for a picture whose alpha is read (`own_alpha`).
    own: Option<Material>,
    /// Drawn after the opaque map (Unity's Transparent queue or no depth write).
    pub transparent: bool,
    pub queue: i32,
    /// It leaves its blend to the material.
    open: bool,
}

/// A part's material: its shader and its constant-buffer contents from the material.
pub struct Fx {
    pub shader: Rc<FxShader>,
    /// Register contents per constant buffer (vertex then fragment); the time / camera
    /// globals are rewritten each draw.
    regs: std::cell::RefCell<Vec<Vec<Vec4>>>,
    textures: Vec<(String, Texture2D)>,
    pub queue: i32,
    /// A map part that moves its vertices from its object's own place (`waves`): that place at rest and now (map_motion.rs), Unity world.
    home: Option<Mat4>,
    /// A map part drawn after everything else in the world (`Model::draw_over`).
    pub over: bool,
    placed: std::cell::Cell<Option<Mat4>>,
}

/// Byte offset of the beams' _EdgeClip in their material buffer.
fn edge_clip_at(name: &str) -> Option<usize> {
    match name {
        "Shader Graphs/BeamLight" => Some(80),
        "Shader Graphs/BeamLightMesh" => Some(56),
        _ => None,
    }
}

fn cbs(v: &Value) -> Vec<Cb> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let slot = c["slot"].as_u64()?;
            Some(Cb {
                uniform: slot.to_string(),
                regs: c["regs"].as_u64()? as usize,
                vectors: c["vectors"]
                    .as_array()?
                    .iter()
                    .filter_map(|x| Some((x[0].as_str()?.to_string(), x[1].as_u64()? as usize, x[2].as_u64()? as usize)))
                    .collect(),
                matrices: c["matrices"].as_array()?.iter().filter_map(|x| Some((x[0].as_str()?.to_string(), x[1].as_u64()? as usize))).collect(),
            })
        })
        .collect()
}

/// UnityEngine.Rendering.BlendMode -> miniquad.
/// The game's world is a picture with an alpha of its own, laid over black by it. A hand-written shader's `Blend SrcAlpha OneMinusSrcAlpha`
/// blends the alpha too (the Shader Graphs' and URP's keep it at 1), so where it covers a share `a` the picture's alpha is a * a + 1 - a and
/// everything there comes out that much darker. Drawn here in one go: (a c + (1 - a) behind) * that. Real vq_Bloonarius, the entrance's fog
/// (Cloud02): 820 patches of 25 to 80 % cover, its colour 0.51 to 0.61 of ours, within 0.005 of this. (Exact over solid ground; where two
/// such things overlap, to a few parts in a hundred.) The boss screen's scene isn't laid over black that way (`plain_alpha`).
fn through_alpha(fs: &str) -> Option<String> {
    let at = fs.rfind("fragColor = o0;")?;
    let main = fs.find("void main()").filter(|m| *m < at)?;
    Some(format!("{}uniform float u_plain;\n{}vec4 c1 = clamp(o0, 0.0, 1.0);\n    float f1 = c1.a * c1.a + 1.0 - c1.a;\n    f1 = mix(f1, 1.0, u_plain);\n    fragColor = vec4(c1.rgb * c1.a * f1, 1.0 - f1 * (1.0 - c1.a));{}", &fs[..main], &fs[main..at], &fs[at + 15..]))
}

fn factor(m: u64) -> BlendFactor {
    match m {
        0 => BlendFactor::Zero,
        1 => BlendFactor::One,
        2 => BlendFactor::Value(BlendValue::DestinationColor),
        3 => BlendFactor::Value(BlendValue::SourceColor),
        4 => BlendFactor::OneMinusValue(BlendValue::DestinationColor),
        5 => BlendFactor::Value(BlendValue::SourceAlpha),
        6 => BlendFactor::OneMinusValue(BlendValue::SourceColor),
        7 => BlendFactor::Value(BlendValue::DestinationAlpha),
        8 => BlendFactor::OneMinusValue(BlendValue::DestinationAlpha),
        9 => BlendFactor::SourceAlphaSaturate,
        _ => BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
    }
}

impl FxShader {
    fn load(path: &Path, own_blend: (u64, u64), cull_face: CullFace) -> Option<FxShader> {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("fx: {} failed to read: {e}", path.display());
                return None;
            }
        };
        let j: Value = serde_json::from_str(&text).ok()?;
        let (mut vs, mut fs) = (cbs(&j["vs_cbuffers"]), cbs(&j["fs_cbuffers"]));
        // (The beams' transparent variant reads _EdgeClip, which the shader's parameter list leaves out: render3d.rs BEAM_FS.)
        if let Some(at) = j["name"].as_str().and_then(edge_clip_at) {
            for c in fs.iter_mut().filter(|c| c.vectors.iter().any(|v| v.0 == "_Color1Power" || v.0 == "_Beam_Width")) {
                c.vectors.push(("_EdgeClip".into(), at, 1));
            }
        }
        for c in &mut vs {
            c.uniform = format!("vs_cb{}", c.uniform);
        }
        for c in &mut fs {
            c.uniform = format!("fs_cb{}", c.uniform);
        }
        let textures: Vec<(String, usize)> =
            j["textures"].as_array()?.iter().filter_map(|t| Some((t[0].as_str()?.to_string(), t[1].as_u64()? as usize))).collect();
        let st = &j["state"];
        let (src, dst) = (st["src"].as_f64().unwrap_or(1.0) as u64, st["dst"].as_f64().unwrap_or(0.0) as u64);
        // (0 and 0 is the shader's stand-in for what the material says: the Goliath Doomship's spotlights were black, real vis_boss_diamondback 1012.)
        let open = (src, dst) == (0, 0);
        let (src, dst) = if open { own_blend } else { (src, dst) };
        let name = j["name"].as_str().unwrap_or("");
        // (These write colours only, ColorMask RGB: they leave the alpha as it was.)
        let rgb_only = matches!(name, "Lightning" | "DartlingLightning" | "NinjaKiwi/BTD6/VFX/Butterfly");
        let own = !rgb_only && src == 5 && dst == 10 && st["src_prop"].as_str().is_none_or(|p| p == "<noninit>") && !name.starts_with("Shader Graphs/") && !name.starts_with("Universal Render Pipeline/");
        let dark = own.then(|| through_alpha(j["fs"].as_str()?)).flatten();
        let src = if dark.is_some() { 1 } else { src };
        let blend = (!(src == 1 && dst == 0)).then(|| BlendState::new(Equation::Add, factor(src), factor(dst)));
        // (The Shader Graphs' and URP's own factors for the alpha; two write no alpha.)
        let alpha_blend = blend.map(|b| if rgb_only { BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One) } else if src == 5 { BlendState::new(Equation::Add, BlendFactor::One, factor(dst)) } else { b });
        let zwrite = st["zwrite"].as_f64().unwrap_or(1.0) != 0.0;
        let ztest = match st["ztest"].as_f64().unwrap_or(4.0) as u64 {
            0 | 8 => Comparison::Always,
            1 => Comparison::Never,
            2 => Comparison::Less,
            3 => Comparison::Equal,
            5 => Comparison::Greater,
            6 => Comparison::NotEqual,
            7 => Comparison::GreaterOrEqual,
            _ => Comparison::LessOrEqual,
        };
        let queue = match st["queue"].as_str().unwrap_or("Geometry") {
            q if q.starts_with("Transparent") => 3000,
            q if q.starts_with("AlphaTest") => 2450,
            q if q.starts_with("Background") => 1000,
            q if q.starts_with("Overlay") => 4000,
            _ => 2000,
        };
        let mut uniforms = Vec::new();
        for c in vs.iter().chain(&fs) {
            uniforms.push(UniformDesc::new(&c.uniform, UniformType::Float4).array(c.regs));
        }
        if dark.is_some() { uniforms.push(UniformDesc::new("u_plain", UniformType::Float1)); }
        let own = dark.is_some().then(|| {
            let blend = Some(BlendState::new(Equation::Add, factor(5), factor(10)));
            load_material(
                ShaderSource::Glsl { vertex: j["vs"].as_str()?, fragment: j["fs"].as_str()? },
                MaterialParams {
                    pipeline_params: PipelineParams { depth_test: ztest, depth_write: zwrite, color_blend: blend, alpha_blend: blend, cull_face, ..Default::default() },
                    uniforms: uniforms[..uniforms.len() - 1].to_vec(),
                    textures: textures.iter().map(|(_, s)| format!("t{s}")).collect(),
                },
            ).ok()
        }).flatten();
        let mat = load_material(
            ShaderSource::Glsl { vertex: j["vs"].as_str()?, fragment: match &dark { Some(d) => d, None => j["fs"].as_str()? } },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: ztest,
                    depth_write: zwrite,
                    color_blend: blend,
                    alpha_blend,
                    cull_face,
                    // (Its own outline pass leaves out what the body marks: Joan of Arc's Ball of Light.)
                    stencil_test: (j["name"] == "NinjaKiwi/BTD6/SpikyBall").then(crate::anim::body_stencil).flatten(),
                    ..Default::default()
                },
                uniforms,
                textures: textures.iter().map(|(_, s)| format!("t{s}")).collect(),
            },
        );
        let mat = match mat {
            Ok(m) => m,
            Err(e) => {
                eprintln!("fx: {} failed to compile: {e:?}", path.display());
                return None;
            }
        };
        Some(FxShader { open, own, texture_defaults: j["texture_defaults"].clone(), mat, vs, fs, textures, transparent: !zwrite || queue >= 2500, queue })
    }
}

/// The in-game camera as Unity's shader globals see it (Unity world space): unity_MatrixV,
/// _WorldSpaceCameraPos and unity_OrthoParams (half width, half height, 0, 1 for orthographic).
/// View-dependent shaders (the Wizard Lord Phoenix's fresnel lava ball) read them.
#[derive(Clone, Copy)]
struct CamGlobals {
    view: Mat4,
    pos: Vec3,
    ortho: [f32; 4],
}

thread_local! {
    static CAMERA: std::cell::Cell<CamGlobals> = std::cell::Cell::new(CamGlobals { view: Mat4::IDENTITY, pos: Vec3::ZERO, ortho: [1.0, 1.0, 0.0, 1.0] });
}

thread_local! {
    static PLAIN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static OWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// While true, what blends its own alpha does so in the picture drawn into, instead of being darkened by it: `render3d::draw_night` reads it.
pub fn set_own_alpha(on: bool) {
    OWN.with(|p| p.set(on));
}
pub fn own_alpha() -> bool {
    OWN.with(|p| p.get())
}

/// While true, what blends its own alpha is drawn as a plain blend: the boss screen's scenes, whose fog and ghosts the real screen shows
/// undarkened (VERIFIED-PICTURE: Blastapopoulos, Lych; a match's stay as `through_alpha` says).
pub fn plain_alpha(on: bool) {
    PLAIN.with(|p| p.set(on));
}

/// Sets the camera globals from the 3D camera (GL space, render3d::gl: z negated).
thread_local! {
    static NOW: std::cell::Cell<Option<f32>> = const { std::cell::Cell::new(None) };
}

/// The shaders' _Time during a match: Time.time, so it runs with the game's speed and stands still while paused. None outside one.
pub fn set_now(t: Option<f32>) {
    NOW.with(|n| n.set(t));
}

/// The time the game's shaders read, seconds.
pub fn now() -> f32 {
    NOW.with(|n| n.get()).unwrap_or_else(|| get_time() as f32)
}

pub fn set_camera(cam: &Camera3D) {
    let flip = Mat4::from_scale(vec3(1.0, 1.0, -1.0));
    let view = Mat4::look_at_rh(cam.position, cam.target, cam.up) * flip;
    let pos = vec3(cam.position.x, cam.position.y, -cam.position.z);
    let half_h = cam.fovy / 2.0;
    // (unity_OrthoParams.w: 1 orthographic, 0 perspective: a mod camera's.)
    let ortho = [half_h * cam.aspect.unwrap_or(1.0), half_h, 0.0, if matches!(cam.projection, Projection::Perspective) { 0.0 } else { 1.0 }];
    CAMERA.with(|c| c.set(CamGlobals { view, pos, ortho }));
}

thread_local! {
    static SHADERS: std::cell::RefCell<HashMap<(std::path::PathBuf, (u64, u64), u8), Option<Rc<FxShader>>>> = Default::default();
}

/// `blend`: the material's own factors (_SrcBlend, _DstBlend), for a shader that leaves them to it.
pub fn shader(path: &Path, blend: (u64, u64)) -> Option<Rc<FxShader>> {
    culled_shader(path, blend, CullFace::Nothing)
}

fn culled_shader(path: &Path, blend: (u64, u64), cull: CullFace) -> Option<Rc<FxShader>> {
    let kind = match cull { CullFace::Nothing => 0, CullFace::Front => 1, CullFace::Back => 2 };
    SHADERS.with(|s| s.borrow_mut().entry((path.to_path_buf(), blend, kind)).or_insert_with(|| FxShader::load(path, blend, cull).map(Rc::new)).clone())
}

/// Every shader the game's materials use, compiled ahead (two dozen, 2 to 20 ms each): not in the frame that first shows one.
pub async fn prepare_all(root: &Path) {
    let mut files: Vec<_> = std::fs::read_dir(root.join("shaders")).into_iter().flatten().flatten().map(|e| e.file_name()).filter(|n| n.to_string_lossy().ends_with(".json")).collect();
    files.sort();
    let mut budget = crate::load_work::Budget::new();
    for f in files {
        shader(&root.join("shaders").join(f), (1, 0));
        budget.checkpoint().await;
    }
}

/// Writes `v` (n components) at byte offset `off` of a register array.
fn put(regs: &mut [Vec4], off: usize, v: &[f32]) {
    for (i, x) in v.iter().enumerate() {
        let o = off / 4 + i;
        if let Some(r) = regs.get_mut(o / 4) {
            r[o % 4] = *x;
        }
    }
}

fn fill(c: &Cb, props: &Value, tex_size: &HashMap<String, (f32, f32)>) -> Vec<Vec4> {
    let mut regs = vec![Vec4::ZERO; c.regs];
    for (name, off, dim) in &c.vectors {
        // (A material can keep an old number under a colour's name, and the other way round: the shader's own kind counts. Quarry's waterfall was
        // black by it.)
        let float = props["floats"][name].as_f64().filter(|_| *dim == 1 || !props["colors"][name].is_array());
        let v: Option<Vec<f32>> = if let Some(f) = float {
            Some(vec![f as f32])
        } else if let Some(a) = props["colors"][name].as_array() {
            Some(a.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect())
        } else if let Some(t) = name.strip_suffix("_ST").map(|t| &props["textures"][t]).filter(|t| t.is_object()) {
            let s = |k: &str, i: usize| t[k][i].as_f64().unwrap_or(0.0) as f32;
            Some(vec![s("scale", 0), s("scale", 1), s("offset", 0), s("offset", 1)])
        } else if let Some(&(w, h)) = name.strip_suffix("_TexelSize").and_then(|t| tex_size.get(t)) {
            Some(vec![1.0 / w, 1.0 / h, w, h])
        } else {
            None
        };
        if let Some(v) = v {
            put(&mut regs, *off, &v[..v.len().min(*dim)]);
        }
    }
    for (name, off) in &c.matrices {
        if matches!(name.as_str(), "unity_ObjectToWorld" | "unity_WorldToObject" | "unity_MatrixM" | "unity_MatrixInvM") {
            put(&mut regs, *off, &Mat4::IDENTITY.to_cols_array());
        }
    }
    regs
}

/// Resolves `<extracted_root>/shaders/<file>` from a model directory (without traversing `..`
/// across non-existent placeholder components, which fails with ENOENT on macOS/Linux).
fn shader_path(models_dir: &Path, file: &str) -> std::path::PathBuf {
    models_dir
        .ancestors()
        .find(|a| a.join("shaders").is_dir())
        .map(|r| r.join("shaders").join(file))
        .unwrap_or_else(|| models_dir.join("..").join("..").join("shaders").join(file))
}

impl Fx {
    /// The part's material, if its shader was translated. `tex` loads a texture file of the model.
    pub fn new(models_dir: &Path, part: &Value, tex: impl FnMut(&str) -> Option<Texture2D>) -> Option<Fx> {
        Self::culled(models_dir, part, CullFace::Nothing, tex)
    }

    /// The same with its hidden faces left out (`cull`: OpenGL's side).
    pub fn culled(models_dir: &Path, part: &Value, cull: CullFace, mut tex: impl FnMut(&str) -> Option<Texture2D>) -> Option<Fx> {
        let file = part["shader_file"].as_str()?;
        // RRBTD6_NOFX=<text>: shaders whose file name contains it draw as plain textures (debug).
        if std::env::var("RRBTD6_NOFX").is_ok_and(|x| !x.is_empty() && file.contains(x.as_str())) {
            return None;
        }
        let props = &part["props"];
        let factor = |k: &str, d: f64| props["floats"][k].as_f64().unwrap_or(d) as u64;
        let path = shader_path(models_dir, file);
        let mut shader = culled_shader(&path, (1, 0), cull)?;
        if shader.open {
            shader = culled_shader(&path, (factor("_SrcBlend", 1.0), factor("_DstBlend", 0.0)), cull)?;
        }
        let mut textures = Vec::new();
        let mut sizes = HashMap::default();
        for (prop, slot) in &shader.textures {
            let t = &props["textures"][prop];
            let Some(tx) = t["file"].as_str().and_then(&mut tex) else {
                // (A property the material leaves empty: the shader's own default, "white" and so on.)
                let c = match shader.texture_defaults[prop.as_str()].as_str() {
                    Some("white") => [255; 4], Some("black") => [0, 0, 0, 255], Some("gray" | "grey") => [128, 128, 128, 255], _ => continue,
                };
                textures.push((format!("t{slot}"), Texture2D::from_rgba8(1, 1, &c)));
                continue;
            };
            let wrap = |i: usize| if t["wrap"][i].as_u64().unwrap_or(0) == 0 { TextureWrap::Repeat } else { TextureWrap::Clamp };
            let ctx = unsafe { get_internal_gl() }.quad_context;
            ctx.texture_set_wrap(tx.raw_miniquad_id(), wrap(0), wrap(1));
            sizes.insert(prop.clone(), (tx.width(), tx.height()));
            textures.push((format!("t{slot}"), tx));
        }
        let regs = shader.vs.iter().chain(&shader.fs).map(|c| fill(c, props, &sizes)).collect();
        let custom = part["queue"].as_i64().unwrap_or(-1);
        let queue = if custom > 0 { custom as i32 } else { shader.queue };
        let home = part["object"].as_array().filter(|a| a.len() == 16).map(|a| Mat4::from_cols_array(&std::array::from_fn(|i| a[i].as_f64().unwrap_or(0.0) as f32)));
        Some(Fx { shader, regs: std::cell::RefCell::new(regs), textures, queue, home, over: queue >= 4000 && models_dir.file_name().is_some_and(|n| n.to_string_lossy().starts_with("map_")), placed: std::cell::Cell::new(home) })
    }

    /// A material property's component (`comp` 0-3, a float -1) as the material set it, if a
    /// constant buffer reads it.
    pub fn prop(&self, name: &str, comp: i32) -> Option<f32> {
        let c = comp.max(0) as usize;
        let all = self.regs.borrow();
        for (cb, regs) in self.shader.vs.iter().chain(&self.shader.fs).zip(all.iter()) {
            if let Some((_, off, _)) = cb.vectors.iter().find(|(n, _, dim)| n == name && c < *dim) {
                let o = off / 4 + c;
                return regs.get(o / 4).map(|r| r[o % 4]);
            }
        }
        None
    }

    /// A material property's component (`comp` 0-3, a float -1) set to `value` in every constant
    /// buffer that reads it (an AnimationClip's material curve, map_motion.rs).
    pub fn set_prop(&self, name: &str, comp: i32, value: f32) {
        let c = comp.max(0) as usize;
        let mut all = self.regs.borrow_mut();
        for (cb, regs) in self.shader.vs.iter().chain(&self.shader.fs).zip(all.iter_mut()) {
            for (n, off, dim) in &cb.vectors {
                if n == name && c < *dim {
                    put(regs, off + c * 4, &[value]);
                }
            }
        }
    }

    /// Whether a pixel's colour depends on its place in the object's own space.
    pub fn reads_object(&self) -> bool {
        self.shader.fs.iter().any(|c| c.matrices.iter().any(|m| m.0 == "unity_WorldToObject"))
    }

    /// Whether it moves its vertices along the object's own axes: the flags' wave, sin(_Frequency (u - _Speed t)) u^_Stiffness _Amplitude
    /// along z; a waterfall's stretch about its origin (_Overall_Displacement).
    pub fn waves(&self) -> bool {
        self.shader.vs.iter().any(|c| c.vectors.iter().any(|v| v.0 == "_Stiffness" || v.0 == "_Overall_Displacement"))
    }

    /// Its object has moved by `by` from its rest.
    pub fn moved(&self, by: Mat4) {
        if let Some(home) = self.home {
            self.placed.set(Some(by * home));
        }
    }

    /// The vertices of a part that `waves` go to its shader in the object's own space.
    pub fn to_object(&self, vertices: &mut [Vertex], m: Mat4) {
        for v in vertices {
            let p = m.transform_point3(vec3(v.position.x, v.position.y, -v.position.z));
            v.position = vec3(p.x, p.y, -p.z);
        }
    }

    /// From the drawn world into the object's own space, for the next draw (None: the same). The vertices come posed in the world, so it
    /// is the pixel's matrix only, but for a part that `waves` (`to_object`).
    pub fn set_object(&self, m: Option<Mat4>) {
        let waves = self.waves();
        if !waves && !self.reads_object() {
            return;
        }
        let mut all = self.regs.borrow_mut();
        if waves {
            for (c, regs) in self.shader.vs.iter().zip(all.iter_mut()) {
                for (_, off) in c.matrices.iter().filter(|m| m.0 == "unity_ObjectToWorld") {
                    put(regs, *off, &m.map_or(Mat4::IDENTITY, |m| m.inverse()).to_cols_array());
                }
            }
        }
        for (c, regs) in self.shader.fs.iter().zip(all.iter_mut().skip(self.shader.vs.len())) {
            for (_, off) in c.matrices.iter().filter(|m| m.0 == "unity_WorldToObject") {
                put(regs, *off, &m.unwrap_or(Mat4::IDENTITY).to_cols_array());
            }
        }
    }

    /// Draws `mesh` with this material. `vp`: the camera's view-projection in Unity world space.
    pub fn draw(&self, mesh: &Mesh, vp: Mat4, time: f32) {
        let own;
        let mesh = match self.placed.get().filter(|_| self.waves()).map(|m| m.inverse()).filter(|m| m.is_finite()) {
            Some(m) => {
                self.set_object(Some(m));
                own = Mesh { vertices: { let mut v = mesh.vertices.clone(); self.to_object(&mut v, m); v }, indices: mesh.indices.clone(), texture: mesh.texture.clone() };
                &own
            }
            None => mesh,
        };
        let t = [time, time.sin(), time.cos(), 0.0];
        let unity_time = [time / 20.0, time, time * 2.0, time * 3.0];
        let sh = &self.shader;
        let mat = sh.own.as_ref().filter(|_| own_alpha()).unwrap_or(&sh.mat);
        let cam = CAMERA.with(|c| c.get());
        let mut all = self.regs.borrow_mut();
        for (c, regs) in sh.vs.iter().chain(&sh.fs).zip(all.iter_mut()) {
            for (name, off, _) in &c.vectors {
                match name.as_str() {
                    "_TimeParameters" => put(regs, *off, &t),
                    // (A shader graph's sprite variant: what Unity gives a renderer that is no sprite.)
                    "_RendererColor" | "unity_SpriteColor" => put(regs, *off, &[1.0; 4]),
                    "unity_SpriteProps" => put(regs, *off, &[1.0, 1.0, -1.0, 0.0]),
                    "_Time" => put(regs, *off, &unity_time),
                    "_SinTime" => put(regs, *off, &[(time / 8.0).sin(), (time / 4.0).sin(), (time / 2.0).sin(), time.sin()]),
                    "_CosTime" => put(regs, *off, &[(time / 8.0).cos(), (time / 4.0).cos(), (time / 2.0).cos(), time.cos()]),
                    "_ProjectionParams" => put(regs, *off, &[1.0, 0.1, 2000.0, 1.0 / 2000.0]),
                    "_WorldSpaceCameraPos" => put(regs, *off, &cam.pos.to_array()),
                    "unity_OrthoParams" => put(regs, *off, &cam.ortho),
                    // (No light in these scenes: URP's default direction. At zero the clouds under Vortex lost their bright side.)
                    "_MainLightPosition" => put(regs, *off, &[0.0, 0.0, 1.0, 0.0]),
                    _ => {}
                }
            }
            for (name, off) in &c.matrices {
                if matches!(name.as_str(), "unity_MatrixVP" | "unity_MatrixVPGL" | "glstate_matrix_projection") {
                    put(regs, *off, &vp.to_cols_array());
                }
                if name == "unity_MatrixV" {
                    put(regs, *off, &cam.view.to_cols_array());
                }
            }
            mat.set_uniform_array(&c.uniform, &regs[..]);
        }
        if sh.own.is_some() && !own_alpha() { sh.mat.set_uniform("u_plain", if PLAIN.with(|p| p.get()) { 1.0f32 } else { 0.0 }); }
        for (name, tx) in &self.textures {
            mat.set_texture(name, tx.clone());
        }
        gl_use_material(mat);
        draw_mesh(mesh);
        gl_use_default_material();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shader_path_avoids_nonexistent_parent_traversal() {
        let root = std::env::temp_dir().join(format!("rrbtd6-fx-path-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("shaders")).unwrap();
        std::fs::create_dir_all(root.join("models/projectiles/Wizard")).unwrap();
        let resolved = shader_path(&root.join("models/_"), "Shader_Graphs_WaterPanning.json");
        assert_eq!(resolved, root.join("shaders/Shader_Graphs_WaterPanning.json"));
        let nested = shader_path(&root.join("models/projectiles/Wizard"), "Shader_Graphs_WaterPanning.json");
        assert_eq!(nested, root.join("shaders/Shader_Graphs_WaterPanning.json"));
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod double_tests {
    #[test]
    fn a_name_kept_as_number_and_colour_goes_by_the_shaders_kind() {
        let c = super::Cb { vectors: vec![("_Top".into(), 0, 4), ("_Alpha".into(), 16, 1)], regs: 2, uniform: String::new(), matrices: Vec::new() };
        let props = serde_json::json!({"floats": {"_Top": 0.0, "_Alpha": 0.2}, "colors": {"_Top": [0.5, 1.0, 0.25, 1.0], "_Alpha": [1.0, 1.0, 1.0, 1.0]}});
        let r = super::fill(&c, &props, &Default::default());
        assert_eq!((r[0], r[1].x), (macroquad::prelude::vec4(0.5, 1.0, 0.25, 1.0), 0.2));
    }
}
