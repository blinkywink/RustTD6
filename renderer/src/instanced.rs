//! MOAB-class bloon models drawn as GPU instances. Every bloon of one model shares the frame's pose
//! (same idle clip, same time), so it's posed once at the origin and the GPU places each copy (its
//! position and yaw) instead of the CPU re-posing and re-sending every vertex per bloon: with 6,000
//! ZOMGs, bloon drawing went from 59 ms a frame to 0.9 ms (8 fps to the 144 fps cap).
//!
//! A run of consecutive MOAB-class bloons (in draw order) draws every outline, then every body, as
//! `anim::draw_meshes` does for one tower's models; regular bloons between runs keep their place in
//! the painter's order. MOABs apart look exactly as drawn one by one (RRBTD6_INSTANCE_CHECK: 0 of
//! 44,526 pixels differ); where they overlap, an outline no longer draws over the body of a MOAB drawn
//! before it (254 of 28,339 pixels). Which of the two the game does isn't verified.
//! Turned off with RRBTD6_NO_INSTANCED_BLOONS (or off the OpenGL backend).
use macroquad::{miniquad as mq, miniquad::CullFace, prelude::*};
use crate::fast_map::{HashMap, HashSet};

use crate::anim::{AnimModel, PosedMesh, Shaders};

/// `TOON_VS` / `OUTLINE_VS` with the CPU path's placement (anim.rs `meshes_inner`: yaw about +y in
/// Unity space, then `render3d::gl`) applied to the origin-posed vertex.
const PLACE: &str = r#"
attribute vec4 inst;
vec3 turn(vec3 g) {
    float s = sin(inst.w);
    float c = cos(inst.w);
    return vec3(g.x * c - g.z * s, g.y, g.x * s + g.z * c);
}
vec3 place(vec3 g) { return turn(g) + vec3(inst.x, inst.y, -inst.z); }
"#;

/// The instanced body program with its mod-shader markers (`models`, fragment hooks only).
const BODY_VS: &str = r#"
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
    gl_Position = Projection * Model * vec4(place(position), 1);
    color = color0 / 255.0;
    uv = texcoord;
    n = normal.xyz;
    // @rtd6-hook vertex_out
}"#;
/// The whole marked body vertex program (as `Program::new` compiles it).
pub(crate) fn body_vs() -> String { format!("#version 100\n{PLACE}{BODY_VS}") }

const OUTLINE_VS: &str = r#"
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
uniform vec3 Forward;
void main() {
    vec3 n = normalize(turn(normal.xyz));
    vec3 side = n - dot(n, Forward) * Forward;
    // Pushed back 40 along the camera's view direction (pitch 60): behind its own body, in front of the next blimp's (3DMoabOutline ZWrite On).
    gl_Position = Projection * Model * vec4(place(position) + side * normal.w + vec3(0.0, -0.866025, -0.5) * 40.0, 1);
    color = color0 / 255.0;
}"#;

#[repr(C)]
struct BodyUniforms {
    model: [f32; 16],
    projection: [f32; 16],
}
#[repr(C)]
struct OutlineUniforms {
    model: [f32; 16],
    projection: [f32; 16],
    forward: [f32; 3],
}

struct Program {
    pipeline: mq::Pipeline,
    shader: mq::ShaderId,
}

impl Program {
    /// `vertex`: the whole vertex program (`#version 100`, PLACE and the body).
    fn new(vertex: &str, fragment: &str, outline: bool, cull: CullFace, mask: Option<(mq::StencilState, bool)>) -> Option<Self> {
        let mut uniforms = vec![mq::UniformDesc::new("Model", mq::UniformType::Mat4), mq::UniformDesc::new("Projection", mq::UniformType::Mat4)];
        if outline {
            uniforms.push(mq::UniformDesc::new("Forward", mq::UniformType::Float3));
        }
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let shader = ctx
            .new_shader(mq::ShaderSource::Glsl { vertex, fragment }, mq::ShaderMeta { images: vec!["Texture".into()], uniforms: mq::UniformBlockLayout { uniforms } })
            .map_err(|e| eprintln!("instanced bloon shader: {e:?}"))
            .ok()?;
        // As anim::Shaders: the body writes depth, the outline doesn't (the body covers it after).
        // (`mask`: the stencil, and whether the pass draws anything but its mark.)
        let shows = mask.is_none_or(|m| m.1);
        let params = mq::PipelineParams { depth_test: mq::Comparison::LessOrEqual, depth_write: shows, color_write: (shows, shows, shows, shows), cull_face: cull, stencil_test: mask.map(|m| m.0), ..Default::default() };
        let pipeline = ctx.new_pipeline(
            &[mq::BufferLayout::default(), mq::BufferLayout { step_func: mq::VertexStep::PerInstance, ..Default::default() }],
            &[
                mq::VertexAttribute::new("position", mq::VertexFormat::Float3),
                mq::VertexAttribute::new("texcoord", mq::VertexFormat::Float2),
                mq::VertexAttribute::new("color0", mq::VertexFormat::Byte4),
                mq::VertexAttribute::new("normal", mq::VertexFormat::Float4),
                mq::VertexAttribute::with_buffer("inst", mq::VertexFormat::Float4, 1),
            ],
            shader,
            params,
        );
        Some(Self { pipeline, shader })
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        let ctx = unsafe { get_internal_gl() }.quad_context;
        ctx.delete_pipeline(self.pipeline);
        ctx.delete_shader(self.shader);
    }
}

/// A stream buffer, grown when a frame needs more.
struct Stream {
    id: mq::BufferId,
    cap: usize,
}

fn stream<T>(pool: &mut Vec<Stream>, slot: usize, kind: mq::BufferType, data: &[T]) -> mq::BufferId {
    let ctx = unsafe { get_internal_gl() }.quad_context;
    if pool.len() <= slot {
        pool.push(Stream { id: ctx.new_buffer(kind, mq::BufferUsage::Stream, mq::BufferSource::empty::<T>(data.len().max(1))), cap: data.len().max(1) });
    } else if pool[slot].cap < data.len() {
        ctx.delete_buffer(pool[slot].id);
        let cap = data.len().next_power_of_two();
        pool[slot] = Stream { id: ctx.new_buffer(kind, mq::BufferUsage::Stream, mq::BufferSource::empty::<T>(cap)), cap };
    }
    ctx.buffer_update(pool[slot].id, mq::BufferSource::slice(data));
    pool[slot].id
}

/// Blimps of one draw, none over another (`Instancer::blimps`).
struct Blimps {
    /// Its model, posed at the origin; None: posed on its own (`own`), at its place.
    model: Option<String>,
    inst: Vec<[f32; 4]>,
    own: Option<(Vec<PosedMesh>, Vec<PosedMesh>)>,
}

pub struct Instancer {
    /// Per cull (Nothing, Front, Back): body and outline.
    programs: Vec<(Program, Program)>,
    /// Per cull, the three materials of a blimp (NinjaKiwi/BTD6/3DMoab, 3DMoabStencil, 3DMoabOutline; asset_library 58.2): all draw only where
    /// the stencil isn't 3; the second marks the body's pixels with 3, the outline its own as well.
    masked: Vec<[Program; 3]>,
    /// Blimps in the order the game draws them, the one on top first (`push_blimp`).
    blimps: Vec<Blimps>,
    own_vbs: Vec<Stream>,
    /// Put before the projection: identity, or the press that keeps blimps under a boss (main.rs `blimp_press`).
    pub model: Mat4,
    vertices: Vec<Stream>,
    instances: Vec<Stream>,
    /// Index buffers by the posed meshes' shared index storage (it lives as long as the model).
    indices: HashMap<usize, (mq::BufferId, std::sync::Arc<[u16]>)>,
    /// This run: model name -> (Unity position, yaw) per bloon, in order of first appearance.
    run: Vec<(String, Vec<[f32; 4]>)>,
    /// Instances already queued this run (model index, bits): an exact copy draws the same pixels
    /// again (same triangles, colours and depth), so it's skipped. A sandbox send with no spacing
    /// stacks thousands of identical MOABs on one spot.
    seen: HashSet<(usize, [u32; 4])>,
    /// Per model: the pose for (time, outline scale) bits and its parts' vertex buffers. A frame
    /// flushes many runs (regular bloons between MOABs end them); each model is posed and uploaded
    /// once for that time instead of once per run.
    posed: HashMap<String, Posed>,
}

struct Posed {
    key: (u32, u32),
    body: Vec<PosedMesh>,
    outlines: Vec<PosedMesh>,
    body_vbs: Vec<Stream>,
    outline_vbs: Vec<Stream>,
}

/// The render pass the instances are drawn in, begun after what the batcher still holds.
struct Pass { projection: [f32; 16] }
impl Pass {
    fn begin(viewport: Option<(i32, i32, i32, i32)>) -> Self {
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let projection = gl.quad_gl.get_projection_matrix().to_cols_array();
        let pass = gl.quad_gl.get_active_render_pass();
        let ctx = &mut gl.quad_context;
        let (w, h) = pass.map(|p| ctx.texture_size(ctx.render_pass_texture(p))).unwrap_or_else(|| {
            let (w, h) = mq::window::screen_size();
            (w as u32, h as u32)
        });
        let (x, y, vw, vh) = viewport.unwrap_or((0, 0, w as i32, h as i32));
        ctx.begin_pass(pass, mq::PassAction::Nothing);
        ctx.apply_viewport(x, y, vw, vh);
        ctx.apply_scissor_rect(0, 0, w as i32, h as i32);
        Self { projection }
    }
}

const CULLS: [CullFace; 3] = [CullFace::Nothing, CullFace::Front, CullFace::Back];

impl Instancer {
    pub fn new() -> Option<Self> {
        let info = unsafe { get_internal_gl() }.quad_context.info();
        if std::env::var_os("RRBTD6_NO_INSTANCED_BLOONS").is_some() || info.backend != mq::Backend::OpenGl || !info.features.instancing {
            return None;
        }
        let (mut programs, mut masked) = (Vec::new(), Vec::new());
        for cull in CULLS {
            let body = crate::mod_shaders::stock(&body_vs(), crate::mod_shaders::Stage::Vertex);
            programs.push((Program::new(&body, crate::anim::toon_fs(), false, cull, None)?, Program::new(&format!("#version 100\n{PLACE}{OUTLINE_VS}"), crate::anim::OUTLINE_FS, true, cull, None)?));
            // (Its own depth: the mark keeps it off its body.)
            let line = format!("#version 100\n{PLACE}{OUTLINE_VS}").replace(" * 40.0", " * 0.0");
            masked.push([
                Program::new(&body, crate::anim::toon_fs(), false, cull, Some((crate::anim::blimp_stencil(false), true)))?,
                Program::new(&body, crate::anim::toon_fs(), false, cull, Some((crate::anim::blimp_stencil(true), false)))?,
                Program::new(&line, crate::anim::OUTLINE_FS, true, cull, Some((crate::anim::blimp_stencil(true), true)))?,
            ]);
        }
        Some(Self { programs, masked, blimps: Vec::new(), own_vbs: Vec::new(), model: Mat4::IDENTITY, vertices: Vec::new(), instances: Vec::new(), indices: HashMap::default(), run: Vec::new(), seen: Default::default(), posed: HashMap::default() })
    }

    /// Draws a triangle without an area with every program into a picture nobody sees: the driver finishes a program at its first draw,
    /// which held up the frame with the first MOAB for 20 ms.
    pub fn warm(&self) {
        let target = render_target_ex(4, 4, RenderTargetParams { sample_count: 1, depth: true });
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        let vertices = [Vertex { position: Vec3::ZERO, uv: Vec2::ZERO, color: [0; 4], normal: Vec4::ZERO }; 3];
        let vb = ctx.new_buffer(mq::BufferType::VertexBuffer, mq::BufferUsage::Immutable, mq::BufferSource::slice(&vertices));
        let ib = ctx.new_buffer(mq::BufferType::IndexBuffer, mq::BufferUsage::Immutable, mq::BufferSource::slice(&[0u16, 1, 2]));
        let inst = ctx.new_buffer(mq::BufferType::VertexBuffer, mq::BufferUsage::Immutable, mq::BufferSource::slice(&[[0.0f32; 4]]));
        let blank = Texture2D::from_rgba8(1, 1, &[255; 4]);
        let bindings = mq::Bindings { vertex_buffers: vec![vb, inst], index_buffer: ib, images: vec![blank.raw_miniquad_id()] };
        let one = Mat4::IDENTITY.to_cols_array();
        ctx.begin_pass(Some(target.render_pass.raw_miniquad_id()), mq::PassAction::Nothing);
        for (body, outline) in &self.programs {
            ctx.apply_pipeline(&outline.pipeline);
            ctx.apply_bindings(&bindings);
            ctx.apply_uniforms(mq::UniformsSource::table(&OutlineUniforms { model: one, projection: one, forward: [0.0, 0.0, 1.0] }));
            ctx.draw(0, 3, 1);
            ctx.apply_pipeline(&body.pipeline);
            ctx.apply_bindings(&bindings);
            ctx.apply_uniforms(mq::UniformsSource::table(&BodyUniforms { model: one, projection: one }));
            ctx.draw(0, 3, 1);
        }
        ctx.end_render_pass();
        for b in [vb, ib, inst] {
            ctx.delete_buffer(b);
        }
    }

    /// Queues a bloon drawn with `model` at `pos` (Unity world) turned by `yaw`.
    pub fn push(&mut self, model: &str, pos: [f32; 3], yaw: f32) {
        let inst = [pos[0], pos[1], pos[2], yaw];
        let k = match self.run.iter().position(|(m, _)| m == model) {
            Some(k) => k,
            None => {
                self.run.push((model.to_string(), Vec::new()));
                self.run.len() - 1
            }
        };
        if self.seen.insert((k, inst.map(f32::to_bits))) {
            self.run[k].1.push(inst);
        }
    }

    /// Queues a blimp in the game's order. One that touches none of the last draw's joins it; so do all from the 400th draw on, whose
    /// order among each other goes by depth.
    pub fn push_blimp(&mut self, model: &str, pos: [f32; 3], yaw: f32) {
        const APART: f32 = 90.0;
        let inst = [pos[0], pos[1], pos[2], yaw];
        // (The same blimp again in the same place: the same pixels.)
        if self.blimps.iter().rev().take(4).any(|b| b.model.as_deref() == Some(model) && b.inst.contains(&inst)) { return; }
        let many = self.blimps.len() >= 400;
        let apart = |b: &Blimps| b.inst.len() < 64 && b.inst.iter().all(|i| (i[0] - inst[0]).abs().max((i[2] - inst[2]).abs()) > APART);
        let k = if many { self.blimps.iter().skip(400).position(|b| b.model.as_deref() == Some(model)).map(|k| k + 400) }
            else { self.blimps.len().checked_sub(1).filter(|&k| self.blimps[k].model.as_deref() == Some(model) && apart(&self.blimps[k])) };
        match k {
            Some(k) => self.blimps[k].inst.push(inst),
            None => self.blimps.push(Blimps { model: Some(model.to_string()), inst: vec![inst], own: None }),
        }
    }

    /// The same for one posed on its own (a size, a tint, parts of its own).
    pub fn push_posed(&mut self, body: Vec<PosedMesh>, outlines: Vec<PosedMesh>) {
        self.blimps.push(Blimps { model: None, inst: vec![[0.0; 4]], own: Some((body, outlines)) });
    }

    /// Draws the queued blimps: each its body, its mark, its outline, then the next.
    pub fn flush_blimps(&mut self, models: &mut HashMap<String, Option<AnimModel>>, sh: &Shaders, time: f32, outline_scale: f32, viewport: Option<(i32, i32, i32, i32)>) {
        let blimps = std::mem::take(&mut self.blimps);
        if blimps.is_empty() { return; }
        for name in blimps.iter().filter_map(|b| b.model.as_ref()) {
            self.pose(name, models, time, outline_scale);
        }
        let start = Pass::begin(viewport);
        let (projection, model) = (start.projection, self.model.to_cols_array());
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let empty = Texture2D::empty();
        // (A buffer per mesh posed on its own, filled before the draws: body meshes first, then the outlines.)
        let mut slot = 0;
        let mut slots = Vec::with_capacity(blimps.len());
        for b in &blimps {
            slots.push(slot);
            if let Some((body, lines)) = &b.own {
                for m in body.iter().chain(lines) {
                    stream(&mut self.own_vbs, slot, mq::BufferType::VertexBuffer, &m.vertices);
                    slot += 1;
                }
            }
        }
        let insts: Vec<mq::BufferId> = blimps.iter().enumerate().map(|(i, b)| stream(&mut self.instances, i, mq::BufferType::VertexBuffer, &b.inst)).collect();
        for (i, b) in blimps.iter().enumerate() {
            let posed = b.model.as_ref().and_then(|n| self.posed.get(n));
            for pass in 0..3 {
                let outline = pass == 2;
                let (meshes, first): (&[PosedMesh], usize) = match (&b.own, posed) {
                    (Some((body, lines)), _) => if outline { (lines, slots[i] + body.len()) } else { (body, slots[i]) },
                    (None, Some(p)) => (if outline { &p.outlines } else { &p.body }, 0),
                    _ => continue,
                };
                for (mi, m) in meshes.iter().enumerate() {
                    let c = CULLS.iter().position(|c| *c == m.cull).unwrap_or(0);
                    ctx.apply_pipeline(&self.masked[c][pass].pipeline);
                    let vb = match posed { Some(p) if b.own.is_none() => if outline { p.outline_vbs[mi].id } else { p.body_vbs[mi].id }, _ => self.own_vbs[first + mi].id };
                    let key = std::sync::Arc::as_ptr(&m.indices) as *const u16 as usize;
                    let ib = self.indices.entry(key)
                        .or_insert_with(|| (ctx.new_buffer(mq::BufferType::IndexBuffer, mq::BufferUsage::Immutable, mq::BufferSource::slice(&m.indices)), m.indices.clone())).0;
                    let tex = m.texture.as_ref().unwrap_or(&empty).raw_miniquad_id();
                    ctx.apply_bindings(&mq::Bindings { vertex_buffers: vec![vb, insts[i]], index_buffer: ib, images: vec![tex] });
                    if outline {
                        ctx.apply_uniforms(mq::UniformsSource::table(&OutlineUniforms { model, projection, forward: sh.forward.to_array() }));
                    } else {
                        ctx.apply_uniforms(mq::UniformsSource::table(&BodyUniforms { model, projection }));
                    }
                    ctx.draw(0, m.indices.len() as i32, b.inst.len() as i32);
                }
            }
        }
        ctx.end_render_pass();
    }

    pub fn pending(&self) -> bool {
        !self.run.is_empty()
    }

    /// `name` posed at the origin and uploaded, once for this time.
    fn pose(&mut self, name: &str, models: &mut HashMap<String, Option<AnimModel>>, time: f32, outline_scale: f32) -> bool {
        let key = (time.to_bits(), outline_scale.to_bits());
        let Some(m) = models.get_mut(name).and_then(|m| m.as_mut()) else { return false };
        let entry = self.posed.entry(name.to_string()).or_insert_with(|| Posed { key: (u32::MAX, u32::MAX), body: Vec::new(), outlines: Vec::new(), body_vbs: Vec::new(), outline_vbs: Vec::new() });
        if entry.key != key {
            let idle = m.idle_clip();
            // (Only unscaled bloons are instanced: posed at size 1 whatever the bloon drawn now has.)
            let size = crate::anim::display_scale();
            crate::anim::set_display_scale(1.0);
            let (body, outlines) = m.meshes(idle, time, [0.0; 3], 0.0, outline_scale, false, None);
            crate::anim::set_display_scale(size);
            for (k, mesh) in body.iter().enumerate() {
                stream(&mut entry.body_vbs, k, mq::BufferType::VertexBuffer, &mesh.vertices);
            }
            for (k, mesh) in outlines.iter().enumerate() {
                stream(&mut entry.outline_vbs, k, mq::BufferType::VertexBuffer, &mesh.vertices);
            }
            entry.body = body;
            entry.outlines = outlines;
            entry.key = key;
        }
        true
    }

    /// Draws the queued run: posed once per model, every outline then every body.
    pub fn flush(&mut self, models: &mut HashMap<String, Option<AnimModel>>, sh: &Shaders, time: f32, outline_scale: f32, viewport: Option<(i32, i32, i32, i32)>) {
        if self.run.is_empty() {
            return;
        }
        let run = std::mem::take(&mut self.run);
        self.seen.clear();
        // Each model of the run posed (and its vertices uploaded) once for this time.
        let mut order: Vec<(usize, String)> = Vec::new();
        for (i, (name, _)) in run.iter().enumerate() {
            if !self.pose(name, models, time, outline_scale) { continue; }
            order.push((i, name.clone()));
        }
        let projection = Pass::begin(viewport).projection;
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let empty = Texture2D::empty();
        let model = self.model.to_cols_array();
        let inst_ids: Vec<mq::BufferId> = run.iter().enumerate().map(|(i, (_, inst))| stream(&mut self.instances, i, mq::BufferType::VertexBuffer, inst)).collect();
        for outline in [true, false] {
            for (ci, cull) in CULLS.into_iter().enumerate() {
                let program = if outline { &self.programs[ci].1 } else { &self.programs[ci].0 };
                let mut applied = false;
                for (k, name) in &order {
                    let (k, count) = (*k, run[*k].1.len());
                    let entry = &self.posed[name];
                    let (meshes, vbs) = if outline { (&entry.outlines, &entry.outline_vbs) } else { (&entry.body, &entry.body_vbs) };
                    for (mi, m) in meshes.iter().enumerate().filter(|(_, m)| m.cull == cull) {
                        if !applied {
                            ctx.apply_pipeline(&program.pipeline);
                            applied = true;
                        }
                        let vb = vbs[mi].id;
                        let key = std::sync::Arc::as_ptr(&m.indices) as *const u16 as usize;
                        let ib = self
                            .indices
                            .entry(key)
                            .or_insert_with(|| (ctx.new_buffer(mq::BufferType::IndexBuffer, mq::BufferUsage::Immutable, mq::BufferSource::slice(&m.indices)), m.indices.clone()))
                            .0;
                        let tex = m.texture.as_ref().unwrap_or(&empty).raw_miniquad_id();
                        ctx.apply_bindings(&mq::Bindings { vertex_buffers: vec![vb, inst_ids[k]], index_buffer: ib, images: vec![tex] });
                        if outline {
                            ctx.apply_uniforms(mq::UniformsSource::table(&OutlineUniforms { model, projection, forward: sh.forward.to_array() }));
                        } else {
                            ctx.apply_uniforms(mq::UniformsSource::table(&BodyUniforms { model, projection }));
                        }
                        ctx.draw(0, m.indices.len() as i32, count as i32);
                    }
                }
            }
        }
        ctx.end_render_pass();
    }
}

impl Drop for Instancer {
    fn drop(&mut self) {
        let ctx = unsafe { get_internal_gl() }.quad_context;
        for s in self.vertices.iter().chain(&self.instances) {
            ctx.delete_buffer(s.id);
        }
        for p in self.posed.values() {
            for s in p.body_vbs.iter().chain(&p.outline_vbs) {
                ctx.delete_buffer(s.id);
            }
        }
        for (id, _) in self.indices.values() {
            ctx.delete_buffer(*id);
        }
    }
}

/// RRBTD6_INSTANCE_CHECK[=<dir> for the images]: real MOAB-class models drawn one by one
/// (`AnimModel::draw`) and as instances, compared on the GPU. Apart, they must match; overlapping,
/// only outlines over another model's body differ.
pub async fn verify(root: &std::path::Path) {
    let Some(mut inst) = Instancer::new() else {
        eprintln!("instance check: instancing unavailable");
        return;
    };
    let sh = Shaders::new();
    let mut models: HashMap<String, Option<AnimModel>> = HashMap::default();
    let names = ["Moab3D", "Bfb3D", "Zomg3D", "Ddt3D"];
    for n in names {
        models.insert(n.to_string(), AnimModel::load(&root.join("models/bloons").join(n)).await);
    }
    let rt = render_target_ex(512, 512, RenderTargetParams { sample_count: 1, depth: true });
    let mut camera = crate::render3d::camera([0.0, 0.0], 512.0, 512.0);
    camera.render_target = Some(rt.clone());
    let time = 0.137;
    for (case, spacing) in [("apart", 75.0f32), ("overlapping", 22.0)] {
        // A 4 x 4 grid at the MOAB height, every model, assorted headings.
        let bloons: Vec<(&str, [f32; 3], f32)> = (0..16)
            .map(|k| {
                let (gx, gz) = ((k % 4) as f32 - 1.5, (k / 4) as f32 - 1.5);
                (names[k % names.len()], [gx * spacing, 120.0, gz * spacing], k as f32 * 0.9)
            })
            .collect();
        set_camera(&camera);
        clear_background(BLACK);
        for &(n, pos, yaw) in &bloons {
            if let Some(m) = models.get_mut(n).and_then(|m| m.as_mut()) {
                let idle = m.idle_clip();
                m.draw(&sh, idle, time, pos, yaw, 0.7, false, None);
            }
        }
        set_default_camera();
        let expected = rt.texture.get_texture_data();
        set_camera(&camera);
        clear_background(BLACK);
        for &(n, pos, yaw) in &bloons {
            inst.push(n, pos, yaw);
        }
        inst.flush(&mut models, &sh, time, 0.7, camera.viewport);
        set_default_camera();
        let got = rt.texture.get_texture_data();
        let drawn = expected.bytes.chunks_exact(4).filter(|p| p[0] != 0 || p[1] != 0 || p[2] != 0).count();
        let differ = expected.bytes.chunks_exact(4).zip(got.bytes.chunks_exact(4)).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 8)).count();
        eprintln!("instance check {case}: {drawn} pixels drawn, {differ} differ");
        // RRBTD6_INSTANCE_CHECK=<dir>: both images, for a look.
        let out = std::path::PathBuf::from(std::env::var_os("RRBTD6_INSTANCE_CHECK").unwrap_or_default());
        if out.is_dir() {
            expected.export_png(&out.join(format!("{case}-each.png")).to_string_lossy());
            got.export_png(&out.join(format!("{case}-instanced.png")).to_string_lossy());
        }
        assert!(drawn > 1000, "the check must draw visible models");
        if case == "apart" {
            assert!(differ * 1000 <= drawn, "instanced MOABs apart must match the per-bloon draw");
        }
        next_frame().await;
    }
}
