//! Game UI primitives: TextMeshPro SDF fonts (tools/assets/export_font.py) rendered with the
//! TMP_SDF shader maths and the game's material settings, and a sprite library over the
//! exported atlases (tools/assets/export_sprites.py) with 9-slice borders.

use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams};
use macroquad::prelude::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const SDF_VS: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec4 color;
varying highp vec2 uv;
varying highp vec2 at;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    vec4 p = Model * vec4(position, 1.0);
    gl_Position = Projection * p;
    color = color0 / 255.0;
    uv = texcoord;
    at = p.xy;
}
"#;

// Pictures inside a soft-edged mask (SoftEdge).
const SOFT_FS: &str = r#"#version 100
precision highp float;
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
varying highp vec2 at;
uniform highp vec4 Soft;
uniform highp vec4 SoftK;
highp float soft_edge() {
    highp vec2 m = clamp(min(at - Soft.xy, Soft.zw - at) * SoftK.xy, 0.0, 1.0);
    return m.x * m.y;
}
void main() {
    vec4 c = texture2D(Texture, uv) * color;
    gl_FragColor = vec4(c.rgb, c.a * soft_edge());
}
"#;

// TMP_SDF.shader fragment: GetColor() face/outline blend plus the underlay pass. Output is
// premultiplied alpha. P0 = (scale, bias, outline, softness); U = (uv offset, bScale, bBias).
const SDF_FS: &str = r#"#version 100
precision highp float;
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec4 P0;
uniform vec4 FaceColor;
uniform vec4 OutlineColor;
uniform vec4 UnderlayColor;
uniform vec4 U;
varying highp vec2 at;
uniform highp vec4 Soft;
uniform highp vec4 SoftK;
highp float soft_edge() {
    highp vec2 m = clamp(min(at - Soft.xy, Soft.zw - at) * SoftK.xy, 0.0, 1.0);
    return m.x * m.y;
}
void main() {
    float c = texture2D(Texture, uv).a;
    float sd = (P0.y - c) * P0.x;
    float outline = P0.z;
    float softness = P0.w;
    vec4 face = FaceColor * color;
    vec4 oc = OutlineColor;
    oc.a *= color.a;
    float faceAlpha = 1.0 - clamp((sd - outline * 0.5 + softness * 0.5) / (1.0 + softness), 0.0, 1.0);
    float outlineAlpha = clamp(sd + outline * 0.5, 0.0, 1.0) * sqrt(min(1.0, outline));
    face.rgb *= face.a;
    oc.rgb *= oc.a;
    face = mix(face, oc, outlineAlpha);
    face *= faceAlpha;
    if (UnderlayColor.a > 0.0) {
        float d = texture2D(Texture, uv + U.xy).a * U.z;
        vec4 ul = UnderlayColor;
        ul.rgb *= ul.a;
        ul *= color.a;
        face += ul * clamp(d - U.w, 0.0, 1.0) * (1.0 - face.a);
    }
    gl_FragColor = face * soft_edge();
}
"#;

// SDF_FS with TMP_SDF's _FaceTex / _OutlineTex: the vertex colour carries the glyph quad's uv2
// (TMP's Character mapping: 0..1 across the quad, x right, y down here; TMP's v is up) and Tint
// the text colour. FaceST / OutlineST: the textures' scale (xy) and offset (zw), Unity v-up.
const SDF_TEX_FS: &str = r#"#version 100
precision highp float;
varying lowp vec4 color;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform sampler2D FaceTex;
uniform sampler2D OutlineTex;
uniform vec4 P0;
uniform vec4 FaceColor;
uniform vec4 OutlineColor;
uniform vec4 UnderlayColor;
uniform vec4 U;
uniform vec4 Tint;
uniform vec4 FaceST;
uniform vec4 OutlineST;
uniform vec4 G0;
uniform vec4 G1;
uniform vec4 G2;
uniform vec4 G3;
varying highp vec2 at;
uniform highp vec4 Soft;
uniform highp vec4 SoftK;
highp float soft_edge() {
    highp vec2 m = clamp(min(at - Soft.xy, Soft.zw - at) * SoftK.xy, 0.0, 1.0);
    return m.x * m.y;
}
vec2 st(vec2 g, vec4 t) {
    vec2 v = vec2(g.x, 1.0 - g.y) * t.xy + t.zw;
    return vec2(v.x, 1.0 - v.y);
}
void main() {
    vec2 g = color.rg;
    // The vertex gradient (TL, TR, BL, BR), as the quad's two triangles interpolate it.
    vec4 grad = g.x + g.y <= 1.0
        ? G0 + g.x * (G1 - G0) + g.y * (G2 - G0)
        : G3 + (1.0 - g.x) * (G2 - G3) + (1.0 - g.y) * (G1 - G3);
    vec4 tint = Tint * grad;
    float c = texture2D(Texture, uv).a;
    float sd = (P0.y - c) * P0.x;
    float outline = P0.z;
    float softness = P0.w;
    vec4 face = FaceColor * tint * texture2D(FaceTex, st(g, FaceST));
    vec4 oc = OutlineColor * texture2D(OutlineTex, st(g, OutlineST));
    oc.a *= tint.a;
    float faceAlpha = 1.0 - clamp((sd - outline * 0.5 + softness * 0.5) / (1.0 + softness), 0.0, 1.0);
    float outlineAlpha = clamp(sd + outline * 0.5, 0.0, 1.0) * sqrt(min(1.0, outline));
    face.rgb *= face.a;
    oc.rgb *= oc.a;
    face = mix(face, oc, outlineAlpha);
    face *= faceAlpha;
    if (UnderlayColor.a > 0.0) {
        float d = texture2D(Texture, uv + U.xy).a * U.z;
        vec4 ul = UnderlayColor;
        ul.rgb *= ul.a;
        ul *= tint.a;
        face += ul * clamp(d - U.w, 0.0, 1.0) * (1.0 - face.a);
    }
    gl_FragColor = face * soft_edge();
}
"#;

/// A TMP material's _FaceTex / _OutlineTex (fonts/faces, export_font_faces.py): the texture and
/// its scale / offset; a missing one is white.
struct FaceTextures {
    face: (Texture2D, Vec4),
    outline: (Texture2D, Vec4),
}

/// TMP material properties (dumped per text by dump_ui_prefab.py).
#[derive(Clone, Debug)]
pub struct TmpStyle {
    /// The material's name (fonts/faces/faces.json's key).
    pub name: String,
    pub face: Color,
    pub outline: Color,
    pub outline_width: f32,
    pub outline_softness: f32,
    pub face_dilate: f32,
    pub underlay: Option<(Color, Vec2, f32, f32)>,
    pub gradient_scale: f32,
    pub ratio_a: f32,
    pub ratio_c: f32,
    pub weight_normal: f32,
    pub weight_bold: f32,
    /// TMP FontStyles 2 (the text's, not the material's): each letter's quad leans by the font asset's
    /// italicStyle, 35 in the game's fonts.
    pub italic: bool,
}

impl Default for TmpStyle {
    fn default() -> Self {
        Self {
            name: String::new(),
            face: WHITE,
            outline: BLACK,
            outline_width: 0.0,
            outline_softness: 0.0,
            face_dilate: 0.0,
            underlay: None,
            gradient_scale: 6.0,
            ratio_a: 1.0,
            ratio_c: 1.0,
            weight_normal: 0.0,
            weight_bold: 0.75,
            italic: false,
        }
    }
}

pub fn color(v: &serde_json::Value) -> Option<Color> {
    let a = v.as_array()?;
    let f = |i: usize| a.get(i).and_then(|x| x.as_f64()).unwrap_or(1.0) as f32;
    Some(Color::new(f(0), f(1), f(2), f(3)))
}

impl TmpStyle {
    pub fn from_json(m: &serde_json::Value) -> Self {
        let mut s = Self::default();
        let f = |k: &str, d: f32| m[k].as_f64().map(|x| x as f32).unwrap_or(d);
        let keywords: Vec<&str> = m["keywords"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default();
        s.name = m["name"].as_str().unwrap_or_default().to_string();
        s.face = color(&m["_FaceColor"]).unwrap_or(WHITE);
        s.outline = color(&m["_OutlineColor"]).unwrap_or(BLACK);
        s.outline_width = f("_OutlineWidth", 0.0);
        s.outline_softness = f("_OutlineSoftness", 0.0);
        s.face_dilate = f("_FaceDilate", 0.0);
        s.gradient_scale = f("_GradientScale", 6.0);
        s.ratio_a = f("_ScaleRatioA", 1.0);
        s.ratio_c = f("_ScaleRatioC", 1.0);
        s.weight_normal = f("_WeightNormal", 0.0);
        s.weight_bold = f("_WeightBold", 0.75);
        if keywords.contains(&"UNDERLAY_ON") {
            s.underlay = Some((
                color(&m["_UnderlayColor"]).unwrap_or(BLACK),
                vec2(f("_UnderlayOffsetX", 0.0), f("_UnderlayOffsetY", 0.0)),
                f("_UnderlayDilate", 0.0),
                f("_UnderlaySoftness", 0.0),
            ));
        }
        s
    }
}

/// A font's glyphs by character, looked up twice a letter for every text of every frame: the character's
/// number, spread over the table by one multiplication (the standard hash cost more than the letter's quad).
type Glyphs = HashMap<char, Glyph, std::hash::BuildHasherDefault<CharHash>>;
#[derive(Default)]
struct CharHash(u64);
impl std::hash::Hasher for CharHash {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u32(b as u32);
        }
    }
    fn write_u32(&mut self, c: u32) {
        let h = (self.0 ^ c as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = h ^ (h >> 32);
    }
}

#[derive(Clone)]
struct Glyph {
    src: Rect,
    /// In the font's own units (a fallback font's glyph scaled to them).
    bearing: Vec2,
    advance: f32,
    /// Its font's normalSpacingOffset, part of `advance`.
    offset: f32,
    /// Atlas: 0 the font's own, k its k-th fallback's (SdfFont::extra).
    tex: usize,
    /// The glyph's font point size over this font's: 1 for its own glyphs.
    scale: f32,
    /// Its atlas' padding.
    pad: f32,
    /// The letter's own width and height, in its atlas' units: what its rectangle there, whole pixels, is stretched over.
    size: Vec2,
}
/// Pairs of letters that stand closer or further apart (TMP_FontFeatureTable): the font of the chain they are of; place and advance of the first,
/// place and advance of the second.
type Pairs = HashMap<(char, char), (usize, [f32; 4])>;

/// A TMP font asset's font.json and its fallback chain (m_FallbackFontAssetTable, depth first, each
/// font once): `dir`'s, then the fallbacks' (fonts/lang/<name>, export_languages.py).
pub fn font_chain(dir: &Path) -> Vec<(PathBuf, serde_json::Value)> {
    fn walk(dir: &Path, lang_root: Option<&Path>, out: &mut Vec<(PathBuf, serde_json::Value)>) {
        if out.iter().any(|(d, _)| d == dir) {
            return;
        }
        let Some(meta) = std::fs::read_to_string(dir.join("font.json")).ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()) else { return };
        let fallbacks: Vec<String> = meta["fallbacks"].as_array().map(|a| a.iter().filter_map(|f| f.as_str().map(str::to_string)).collect()).unwrap_or_default();
        out.push((dir.to_owned(), meta));
        if let Some(root) = lang_root {
            for f in fallbacks {
                walk(&root.join(f), Some(root), out);
            }
        }
    }
    let lang_root = dir.ancestors().find(|a| a.file_name().is_some_and(|n| n == "lang")).map(Path::to_path_buf);
    let mut out = Vec::new();
    walk(dir, lang_root.as_deref(), &mut out);
    out
}

/// Every glyph the chain draws: TMP's lookup, the font's own first, then each fallback's, scaled
/// by the point sizes (TMP_Text: a fallback glyph's scale is fontSize / its font's point size).
/// Arabic presentation forms a font lacks draw its letter (lang::shape_rtl emits every form).
fn chain_glyphs(chain: &[(PathBuf, serde_json::Value)]) -> Glyphs {
    let mut glyphs = Glyphs::default();
    let point = chain.first().and_then(|(_, m)| m["point_size"].as_f64()).unwrap_or(1.0) as f32;
    for (k, (_, meta)) in chain.iter().enumerate() {
        let scale = point / (meta["point_size"].as_f64().unwrap_or(point as f64) as f32).max(1e-3);
        let pad = meta["padding"].as_f64().unwrap_or(0.0) as f32;
        // (TMP_Text.CalculatePreferredValues @0x183da4b70: every letter's own font adds its normalSpacingOffset,
        // in hundredths of the text's size; Luckiest Guy has 1.2.)
        let offset = meta["spacing"].as_f64().unwrap_or(0.0) as f32 * 0.01 * point;
        let Some(table) = meta["glyphs"].as_object() else { continue };
        for (key, g) in table {
            let Some(c) = key.parse::<u32>().ok().and_then(char::from_u32) else { continue };
            let f = |i: usize| g[i].as_f64().unwrap_or(0.0) as f32;
            glyphs.entry(c).or_insert(Glyph { src: Rect::new(f(0), f(1), f(2), f(3)), bearing: vec2(f(4), f(5)) * scale, advance: f(6) * scale + offset, offset, tex: k, scale, pad, size: if g[8].is_number() { vec2(f(7), f(8)) } else { vec2(f(2), f(3)) } });
        }
    }
    for (form, letter) in crate::lang::presentation_bases() {
        if !glyphs.contains_key(&form)
            && let Some(g) = glyphs.get(&letter).cloned() {
                glyphs.insert(form, g);
            }
    }
    glyphs
}

fn chain_pairs(chain: &[(PathBuf, serde_json::Value)]) -> Pairs {
    let mut pairs = Pairs::default();
    let point = chain.first().and_then(|(_, m)| m["point_size"].as_f64()).unwrap_or(1.0) as f32;
    for (k, (_, meta)) in chain.iter().enumerate() {
        let scale = point / (meta["point_size"].as_f64().unwrap_or(point as f64) as f32).max(1e-3);
        for (key, v) in meta["kerning"].as_object().into_iter().flatten() {
            let letter = |s: &str| s.parse::<u32>().ok().and_then(char::from_u32);
            if let Some((a, b)) = key.split_once(',').and_then(|(a, b)| Some((letter(a)?, letter(b)?))) {
                pairs.entry((a, b)).or_insert((k, std::array::from_fn(|i| v[i].as_f64().unwrap_or(0.0) as f32 * scale)));
            }
        }
    }
    pairs
}

pub struct SdfFont {
    identity:u64,
    tex: Texture2D,
    /// The fallback fonts' atlases (Glyph::tex 1..).
    extra: Vec<Texture2D>,
    glyphs: Glyphs,
    pairs: Pairs,
    pub point: f32,
    pub ascent: f32,
    pub descent: f32,
    pub line_height: f32,
    padding: f32,
    atlas: Vec2,
    /// The Latin title atlas (fonts/title or fonts/lang/Latin/title): the one faces.json's
    /// textures were exported for.
    latin_title: bool,
}

impl SdfFont {
    pub async fn load(dir: &Path) -> Option<Self> {
        let latin_title = dir.ends_with("fonts/title") || dir.ends_with("fonts/lang/Latin/title");
        let dir=dir.to_owned();let (chain,images)=crate::load_work::spawn(move||{
            let chain=font_chain(&dir);
            let images=chain.iter().map(|(d,_)|std::fs::read(d.join("atlas.png")).ok().and_then(|b|Image::from_file_with_format(&b,Some(ImageFormat::Png)).ok())).collect::<Vec<_>>();
            (!chain.is_empty()&&images[0].is_some()).then_some((chain,images))
        }).await?;
        let mut texs = Vec::new();
        for image in &images {
            let tex = match image { Some(i) => crate::render3d::upload_cooperative(i, false).await, None => Texture2D::empty() };
            tex.set_filter(FilterMode::Linear);
            texs.push(tex);
        }
        let glyphs = chain_glyphs(&chain);
        let pairs = chain_pairs(&chain);
        let meta = &chain[0].1;
        let tex = texs.remove(0);
        let f = |k: &str| meta[k].as_f64().unwrap_or(0.0) as f32;
        Some(Self {
            identity:{static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed)},
            tex,
            extra: texs,
            glyphs,
            pairs,
            point: f("point_size"),
            ascent: f("ascent"),
            descent: f("descent"),
            line_height: f("line_height"),
            padding: f("padding"),
            atlas: vec2(meta["atlas"][0].as_f64()? as f32, meta["atlas"][1].as_f64()? as f32),
            latin_title,
        })
    }

    /// A text's character spacing in font units: TMP's is in hundredths of the size.
    fn spacing(&self, spacing: f32) -> f32 {
        spacing * 0.01 * self.point
    }

    /// Width of one line in font units (multiply by size / point).
    pub fn line_width(&self, text: &str, spacing: f32) -> f32 {
        let spacing = self.spacing(spacing);
        let mut before = None;
        text.chars().map(|c| {
            let near = before.replace(c).map_or(0.0, |b| self.pair(b, c).map_or(0.0, |p| p[1] + p[3]));
            near + if c == WORDMARK_CHAR { self.wordmark_size().x + spacing } else { self.glyphs.get(&c).map_or(0.0, |g| g.advance + spacing) }
        }).sum()
    }

    /// Where a line ends for its alignment: TextMeshProUGUI.GenerateTextMesh (@0x183defc20, lineInfo.maxAdvance at 0x183df658b) takes the last
    /// letter's spacing off again, normalSpacingOffset, character and bold spacing; a text's preferred width keeps it (`line_width`).
    fn line_end(&self, text: &str, spacing: f32) -> f32 {
        let text = text.trim_end_matches(' ');
        let last = text.chars().last().map_or(0.0, |c| self.glyphs.get(&c).map_or(0.0, |g| g.offset) + self.spacing(spacing));
        self.line_width(text, spacing) - last
    }

    /// TMP_Text.GenerateTextMesh's glyph adjustments of two letters in a row, both of the font the pair is of.
    fn pair(&self, a: char, b: char) -> Option<[f32; 4]> {
        if self.pairs.is_empty() {
            return None;
        }
        let (k, v) = self.pairs.get(&(a, b))?;
        [a, b].iter().all(|c| self.glyphs.get(c).is_some_and(|g| g.tex == *k)).then_some(*v)
    }

    /// The inline wordmark's size in font units: as tall as the capital letters (plus the lettering's outline).
    fn wordmark_size(&self) -> Vec2 {
        let cap = self.glyphs.get(&'H').map_or(self.point * 0.7, |g| g.bearing.y);
        let h = cap * 1.18;
        vec2(h * WORDMARK_ASPECT, h)
    }
}

/// A title string holding this character shows the RustTD6 wordmark (assets/brand) in its place, as
/// tall as the font's capitals: "Welcome to <U+E000>!" (write it as a {E000} escape). Text elsewhere never contains it.
const WORDMARK_CHAR: char = '\u{E000}';
/// width / height of assets/brand/rusttd6-wordmark-640.png (640 x 115).
const WORDMARK_ASPECT: f32 = 640.0 / 115.0;
const ADVANCED_ICON_PNG: &[u8] = include_bytes!("../../assets/brand/advanced-icon.png");
/// The empty Custom slots of the profile pickers (tools/assets/make_custom_slot.py).
const CUSTOM_SLOTS: [(&str, &[u8]); 2] = [
    ("CustomAvatarSlot", include_bytes!("../../assets/brand/custom-avatar-slot.png")),
    ("CustomBannerSlot", include_bytes!("../../assets/brand/custom-banner-slot.png")),
];
const WORDMARK_PNG: &[u8] = include_bytes!("../../assets/brand/rusttd6-wordmark-640.png");

/// A RectMask2D's soft edges (m_Softness; UI-Default.shader's _UIMaskSoftness: a pixel's alpha is
/// twice its distance to the nearest edge over the softness, per axis), for everything drawn while set.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct SoftEdge {
    /// The mask's rect and softness, in screen px.
    pub rect: Rect,
    pub soft: Vec2,
}
impl SoftEdge {
    fn uniforms(edge: Option<SoftEdge>) -> (Vec4, Vec4) {
        let k = |s: f32| if s > 0.0 { 2.0 / s } else { 1e4 };
        match edge {
            Some(e) => (vec4(e.rect.x, e.rect.y, e.rect.right(), e.rect.bottom()), vec4(k(e.soft.x), k(e.soft.y), 0.0, 0.0)),
            None => (vec4(-1e6, -1e6, 1e6, 1e6), vec4(1.0, 1.0, 0.0, 0.0)),
        }
    }
    /// How much of a point shows (the shader's sum).
    #[cfg(test)]
    fn alpha(self, at: Vec2) -> f32 {
        let (r, k) = Self::uniforms(Some(self));
        let m = ((at - vec2(r.x, r.y)).min(vec2(r.z, r.w) - at) * vec2(k.x, k.y)).clamp(Vec2::ZERO, Vec2::ONE);
        m.x * m.y
    }
}
thread_local! {
    static SOFT: std::cell::Cell<Option<SoftEdge>> = const { std::cell::Cell::new(None) };
    static SOFT_MAT: std::cell::OnceCell<Option<Material>> = const { std::cell::OnceCell::new() };
}
/// The soft edge from here on (None: none); the one before it.
pub(crate) fn soft_edge(edge: Option<SoftEdge>) -> Option<SoftEdge> {
    let old = SOFT.replace(edge);
    if old != edge {
        plain_material();
    }
    old
}
/// Gives `mat` (a material with the Soft / SoftK uniforms) the soft edge now set.
pub(crate) fn set_soft_edge(mat: &Material) {
    let (rect, k) = SoftEdge::uniforms(SOFT.get());
    mat.set_uniform("Soft", rect);
    mat.set_uniform("SoftK", k);
}
/// The UI's plain picture material: the default one, or its copy with soft edges inside a soft mask.
pub(crate) fn plain_material() {
    if SOFT.get().is_none() {
        gl_use_default_material();
        return;
    }
    SOFT_MAT.with(|m| {
        let m = m.get_or_init(|| load_material(ShaderSource::Glsl { vertex: SDF_VS, fragment: SOFT_FS }, MaterialParams {
            pipeline_params: PipelineParams {
                color_blend: Some(BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha))),
                ..Default::default()
            },
            uniforms: ["Soft", "SoftK"].map(|u| UniformDesc::new(u, UniformType::Float4)).to_vec(),
            ..Default::default()
        }).ok());
        match m {
            Some(m) => {
                set_soft_edge(m);
                gl_use_material(m);
            }
            None => gl_use_default_material(),
        }
    });
}

pub struct Fonts {
    pub fonts: HashMap<String, SdfFont>,
    mat: Material,
    /// SDF_TEX_FS, for the materials in `faces`.
    mat_tex: Option<Material>,
    faces: HashMap<String, FaceTextures>,
    wordmark: Texture2D,
}

/// Text layout request in screen pixels (y down).
pub struct TextBox<'a> {
    pub text: &'a str,
    pub rect: Rect,
    pub size: f32,
    pub color: Color,
    pub h_align: i64,
    pub v_align: i64,
    pub style: &'a TmpStyle,
    pub bold: bool,
    pub spacing: f32,
    /// TMP vertex gradient corners (TL, TR, BL, BR), each multiplied by `color` per glyph quad.
    pub gradient: Option<[Color; 4]>,
}

/// fonts/faces/faces.json: {material: {"face" / "outline": [texture, sx, sy, ox, oy]}} and the
/// textures beside it.
fn load_faces(dir: &Path) -> HashMap<String, FaceTextures> {
    let Some(v) = std::fs::read_to_string(dir.join("faces.json")).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) else { return HashMap::new() };
    let white = || Texture2D::from_rgba8(1, 1, &[255; 4]);
    let mut cache: HashMap<String, Texture2D> = HashMap::new();
    let mut load = |e: &serde_json::Value| -> Option<(Texture2D, Vec4)> {
        let name = e[0].as_str()?;
        let f = |i: usize| e[i].as_f64().unwrap_or(0.0) as f32;
        let tex = match cache.get(name) {
            Some(t) => t.clone(),
            None => {
                let t = Texture2D::from_image(&Image::from_file_with_format(&std::fs::read(dir.join(format!("{name}.png"))).ok()?, Some(ImageFormat::Png)).ok()?);
                t.set_filter(FilterMode::Linear);
                cache.insert(name.to_string(), t.clone());
                t
            }
        };
        Some((tex, vec4(f(1), f(2), f(3), f(4))))
    };
    v.as_object().into_iter().flatten().filter_map(|(mat, e)| {
        let face = load(&e["face"]);
        let outline = load(&e["outline"]);
        (face.is_some() || outline.is_some()).then(|| (mat.clone(), FaceTextures {
            face: face.unwrap_or_else(|| (white(), vec4(1.0, 1.0, 0.0, 0.0))),
            outline: outline.unwrap_or_else(|| (white(), vec4(1.0, 1.0, 0.0, 0.0))),
        }))
    }).collect()
}

impl Fonts {
    pub async fn load(root: &Path, names: &[(&str, &str)]) -> Self {
        let mut fonts = HashMap::new();
        for (name, dir) in names {
            if let Some(f) = SdfFont::load(&crate::lang::font_dir(root, dir)).await {
                fonts.insert(name.to_string(), f);
            }
        }
        // The digits of the maps' clocks (map_texts.rs).
        if let Some(f) = SdfFont::load(&root.join("fonts/clock")).await {
            fonts.insert("DS-DIGIB SDF".to_string(), f);
        }
        let mat = load_material(
            ShaderSource::Glsl { vertex: SDF_VS, fragment: SDF_FS },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceAlpha))),
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("P0", UniformType::Float4),
                    UniformDesc::new("FaceColor", UniformType::Float4),
                    UniformDesc::new("OutlineColor", UniformType::Float4),
                    UniformDesc::new("UnderlayColor", UniformType::Float4),
                    UniformDesc::new("U", UniformType::Float4),
                    UniformDesc::new("Soft", UniformType::Float4),
                    UniformDesc::new("SoftK", UniformType::Float4),
                ],
                ..Default::default()
            },
        )
        .expect("tmp sdf shader");
        let wordmark = Texture2D::from_image(&Image::from_file_with_format(WORDMARK_PNG, Some(ImageFormat::Png)).expect("wordmark png"));
        wordmark.set_filter(FilterMode::Linear);
        let mat_tex = load_material(
            ShaderSource::Glsl { vertex: SDF_VS, fragment: SDF_TEX_FS },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::OneMinusValue(BlendValue::SourceAlpha))),
                    ..Default::default()
                },
                uniforms: ["P0", "FaceColor", "OutlineColor", "UnderlayColor", "U", "Tint", "FaceST", "OutlineST", "G0", "G1", "G2", "G3", "Soft", "SoftK"]
                    .map(|u| UniformDesc::new(u, UniformType::Float4)).to_vec(),
                textures: vec!["FaceTex".to_string(), "OutlineTex".to_string()],
                ..Default::default()
            },
        ).ok();
        let faces = load_faces(&root.join("fonts/faces"));
        Self { fonts, mat, mat_tex, faces, wordmark }
    }

    pub fn get(&self, name: &str) -> Option<&SdfFont> {
        // Unresolved external references must not choose a random face each launch.
        self.fonts.get(name)
            .or_else(||self.fonts.get("Btd6FontTitleSDF"))
            .or_else(||self.fonts.get("Btd6FontBodySDF"))
            .or_else(||self.fonts.iter().min_by_key(|(name,_)|*name).map(|(_,font)|font))
    }

    pub(crate) fn layout_identity(&self,name:&str)->(u64,[u32;4]){
        self.get(name).map_or((0,[0;4]),|f|(f.identity,[f.point.to_bits(),f.ascent.to_bits(),f.descent.to_bits(),f.line_height.to_bits()]))
    }

    /// Lines laid out like TMP (no word wrap): returns the size actually used.
    pub fn line_size(&self, font: &str, text: &str, size: f32, spacing: f32) -> Vec2 {
        let Some(f) = self.get(font) else { return Vec2::ZERO };
        let text = &*crate::lang::display(text);
        let k = size / f.point;
        let lines: Vec<&str> = text.trim_end_matches('\n').split('\n').collect();
        let w = lines.iter().map(|l| f.line_width(l, spacing)).fold(0.0, f32::max) * k;
        vec2(w, (f.ascent - f.descent + (lines.len() as f32 - 1.0) * f.line_height) * k)
    }

    /// The space the lines take where TMP checks whether they fit: `line_size` without each line's last spacing.
    pub fn fit_size(&self, font: &str, text: &str, size: f32, spacing: f32) -> Vec2 {
        let Some(f) = self.get(font) else { return Vec2::ZERO };
        let own = &*crate::lang::display(text);
        let w = own.trim_end_matches('\n').split('\n').map(|l| f.line_end(l, spacing)).fold(0.0, f32::max) * size / f.point;
        vec2(w, self.line_size(font, text, size, spacing).y)
    }

    /// Greedy word wrap of each line to `width` (same units as `size`).
    pub fn wrap(&self, font: &str, text: &str, size: f32, spacing: f32, width: f32) -> String {
        let text = &*crate::lang::display(text);
        let mut out = String::new();
        for (i, para) in text.trim_end_matches('\n').split('\n').enumerate() {
            if i > 0 {
                out.push('\n');
            }
            if para.chars().any(crate::lang::is_rtl_char) {
                out.push_str(&wrap_rtl(para, |s| self.fit_size(font, s, size, spacing).x <= width).join("\n"));
                continue;
            }
            let mut line = String::new();
            // (TMP also breaks a line after a hyphen: "Doppel-HP-MOABs".)
            let pieces = para.split(' ').flat_map(|word| word.split_inclusive('-').enumerate().map(|(n, piece)| (if n == 0 { " " } else { "" }, piece)).chain(word.is_empty().then_some((" ", ""))));
            for (gap, word) in pieces {
                let cand = if line.is_empty() { word.to_string() } else { format!("{line}{gap}{word}") };
                if !line.is_empty() && self.fit_size(font, &cand, size, spacing).x > width {
                    out.push_str(&line);
                    out.push('\n');
                    line = word.to_string();
                } else {
                    line = cand;
                }
                // TMP_Text.GenerateTextMesh: a word wider than a line of its own is broken at the
                // character that overflows (character wrap), the rest going on.
                while self.fit_size(font, &line, size, spacing).x > width && line.chars().count() > 1 {
                    let mut head = String::new();
                    for c in line.chars() {
                        head.push(c);
                        if head.chars().count() > 1 && self.fit_size(font, &head, size, spacing).x > width {
                            head.pop();
                            break;
                        }
                    }
                    let rest = line[head.len()..].to_string();
                    if rest.is_empty() {
                        break;
                    }
                    out.push_str(&head);
                    out.push('\n');
                    line = rest;
                }
            }
            out.push_str(&line);
        }
        out
    }

    /// Draws a text as TextMesh Pro does: outline, shadow, wrapping, alignment.
    pub fn draw(&self, font: &str, b: &TextBox) {
        let Some(f) = self.get(font) else { return };
        // Text drawn straight (HUD, popups): in the active language when it is a game text
        // (lang::display; uitree's text already is).
        let shown = crate::lang::display(b.text);
        let b = &TextBox { text: &shown, ..*b };
        let k = b.size / f.point;
        let dpi = screen_dpi_scale();
        let s = b.style;
        // TMP_SDF vertex: scale = screen px per SDF unit; bias/weight from dilate and bold.
        // The material's gradient scale (padding + 1) is for the Latin atlases (padding 5); another
        // language's font keeps its own spread (its folder's same-named material, padding 7-8 for CJK titles / Arabic).
        let gradient_scale = s.gradient_scale * (f.padding + 1.0) / 6.0;
        // (The shader's scale is 1 / length(pixelSize), and a pixel's size is 1/2 on both axes there: the root of 2.)
        let scale = k * dpi * gradient_scale * std::f32::consts::SQRT_2;
        let weight = ((if b.bold { s.weight_bold } else { s.weight_normal }) / 4.0 + s.face_dilate) * s.ratio_a * 0.5;
        let bias = (0.5 - weight) + 0.5 / scale;
        let outline = s.outline_width * s.ratio_a * scale;
        let softness = s.outline_softness * s.ratio_a * scale;
        let (ucol, uoff) = match s.underlay {
            Some((c, off, dilate, soft)) => {
                let bscale = scale / (1.0 + soft * s.ratio_c * scale);
                let bbias = (0.5 - weight) * bscale - 0.5 - dilate * s.ratio_c * 0.5 * bscale;
                // Unity UVs are v-up; the exported atlas is v-down.
                let du = -(off.x * s.ratio_c) * gradient_scale / f.atlas.x;
                let dv = (off.y * s.ratio_c) * gradient_scale / f.atlas.y;
                (c, vec4(du, dv, bscale, bbias))
            }
            None => (Color::new(0.0, 0.0, 0.0, 0.0), vec4(0.0, 0.0, 1.0, 0.0)),
        };
        // A material with face / outline textures (FancyYellow's yellow-to-orange letters):
        // SDF_TEX_FS, each glyph's uv2 in its vertex colour and the text colour in Tint.
        let textured = self.mat_tex.as_ref().filter(|_| f.latin_title).zip(self.faces.get(&s.name));
        let mat = textured.map_or(&self.mat, |(m, _)| m);
        mat.set_uniform("P0", vec4(scale, bias, outline, softness));
        mat.set_uniform("FaceColor", vec4(s.face.r, s.face.g, s.face.b, s.face.a));
        mat.set_uniform("OutlineColor", vec4(s.outline.r, s.outline.g, s.outline.b, s.outline.a));
        mat.set_uniform("UnderlayColor", vec4(ucol.r, ucol.g, ucol.b, ucol.a));
        mat.set_uniform("U", uoff);
        set_soft_edge(mat);
        if let Some((m, ft)) = textured {
            m.set_uniform("Tint", vec4(b.color.r, b.color.g, b.color.b, b.color.a));
            m.set_uniform("FaceST", ft.face.1);
            m.set_uniform("OutlineST", ft.outline.1);
            let w = Color::new(1.0, 1.0, 1.0, 1.0);
            let g = b.gradient.unwrap_or([w; 4]);
            for (i, c) in g.iter().enumerate() {
                m.set_uniform(&format!("G{i}"), vec4(c.r, c.g, c.b, c.a));
            }
            m.set_texture("FaceTex", ft.face.0.clone());
            m.set_texture("OutlineTex", ft.outline.0.clone());
        }
        gl_use_material(mat);
        let lines: Vec<&str> = b.text.trim_end_matches('\n').split('\n').collect();
        let block_h = (f.ascent - f.descent + (lines.len() as f32 - 1.0) * f.line_height) * k;
        // TMP vertical alignment: Top 256, Middle 512, Bottom 1024, Geometry 4096 (the glyphs'
        // own extent centred; one line); others treated as Middle.
        let top = match b.v_align {
            256 => b.rect.y,
            1024 => b.rect.bottom() - block_h,
            4096 if lines.len() == 1 => {
                let gs = lines[0].chars().filter_map(|c| f.glyphs.get(&c)).filter(|g| g.src.h > 1.0);
                let (hi, lo) = gs.fold((f32::MIN, f32::MAX), |(hi, lo), g| (hi.max(g.bearing.y), lo.min(g.bearing.y - g.size.y * g.scale)));
                if hi > lo {
                    // The glyph box [lo, hi] above the baseline, centred in the rect: baseline at
                    // the centre + its middle (screen y down); `top` is the baseline less ascent.
                    b.rect.y + b.rect.h / 2.0 + (hi + lo) / 2.0 * k - f.ascent * k
                } else {
                    b.rect.y + (b.rect.h - block_h) / 2.0
                }
            }
            _ => b.rect.y + (b.rect.h - block_h) / 2.0,
        };
        // ShaderUtilities.GetPadding (VERIFIED-DECOMP 58.2 @0x183dcf1b0): what the material's outline, dilation and shadow reach, times the gradient
        // scale, and 1.25; TMP_Text keeps it within the gradient scale. A letter's quad is its own size and this around it, its texture the atlas
        // rectangle and this around it.
        let reach = {
            let (dilate, all) = (s.face_dilate * s.ratio_a, (s.face_dilate + s.outline_width + s.outline_softness) * s.ratio_a);
            s.underlay.map_or(all, |(_, off, d, soft)| all.max(dilate + (d + soft + off.x.abs().max(off.y.abs())) * s.ratio_c)).clamp(0.0, 1.0)
        };
        let padding = |pad: f32| { let spread = s.gradient_scale * (pad + 1.0) / 6.0; (reach * spread + 1.25).min(spread) };
        let p = padding(f.padding);
        // TMP_Text.SaveGlyphVertexInfo's italic lean: 0.35 of the height over the middle of the capitals.
        let lean = if s.italic { 0.35 } else { 0.0 };
        let mid = f.glyphs.get(&'H').map_or(f.point * 0.7, |g| g.bearing.y) * k / 2.0;
        let corner_colors = b.gradient.or(s.italic.then_some([WHITE; 4]));
        // A gradient (or italic) text's letters go to the batch together, not one mesh each.
        let mut run = Mesh { vertices: Vec::new(), indices: Vec::new(), texture: None };
        let mut run_tex = usize::MAX;
        let mut run_size = (1.0f32, 1.0f32);
        if corner_colors.is_some() && textured.is_none() {
            run.vertices.reserve(b.text.len() * 4);
            run.indices.reserve(b.text.len() * 6);
        }
        let flush = |run: &mut Mesh| {
            if !run.vertices.is_empty() {
                draw_mesh(run);
                run.vertices.clear();
                run.indices.clear();
            }
        };
        for (i, line) in lines.iter().enumerate() {
            let w = f.line_end(line, b.spacing) * k;
            let mut pen = match b.h_align {
                1 | 8 | 16 => b.rect.x,
                4 => b.rect.right() - w,
                _ => b.rect.x + (b.rect.w - w) / 2.0,
            };
            let baseline = top + (f.ascent + i as f32 * f.line_height) * k;
            let mut letters = line.chars().peekable();
            let mut before = None;
            while let Some(c) = letters.next() {
                let after = letters.peek().and_then(|&n| f.pair(c, n)).unwrap_or_default();
                let own = before.replace(c).and_then(|b| f.pair(b, c)).unwrap_or_default();
                let (place, near) = (after[0] + own[2], after[1] + own[3]);
                if c == WORDMARK_CHAR {
                    flush(&mut run);
                    // The wordmark inline: capital height, centred on the capitals, in its own colours.
                    let size = f.wordmark_size() * k;
                    let cap = f.glyphs.get(&'H').map_or(f.point * 0.7, |g| g.bearing.y) * k;
                    plain_material();
                    draw_texture_ex(&self.wordmark, pen, baseline - cap / 2.0 - size.y / 2.0, Color::new(1.0, 1.0, 1.0, b.color.a), DrawTextureParams { dest_size: Some(size), ..Default::default() });
                    gl_use_material(mat);
                    pen += size.x + f.spacing(b.spacing) * k;
                    continue;
                }
                let Some(g) = f.glyphs.get(&c) else { continue };
                if g.src.w > 1.0 {
                    let tex = if g.tex == 0 { &f.tex } else { &f.extra[g.tex - 1] };
                    // (A fallback font's glyph: its own padding, in its own scale.)
                    let (p, k) = if g.tex == 0 { (p, k) } else { (padding(g.pad), k * g.scale) };
                    let src = Rect::new(g.src.x - p, g.src.y - p, g.src.w + 2.0 * p, g.src.h + 2.0 * p);
                    let (x, y) = (pen + ((g.bearing.x + place) / g.scale - p) * k, baseline - (g.bearing.y / g.scale + p) * k);
                    let (gw, gh) = ((g.size.x + 2.0 * p) * k, (g.size.y + 2.0 * p) * k);
                    if textured.is_some() {
                        // TMP's Character uv2 at the quad's corners, through the vertex colour.
                        let (tw, th) = (tex.width(), tex.height());
                        let (w, h) = (gw, gh);
                        let (u0, v0, u1, v1) = (src.x / tw, src.y / th, (src.x + src.w) / tw, (src.y + src.h) / th);
                        let g2 = |x: f32, y: f32| Color::new(x, y, 0.0, 1.0);
                        draw_mesh(&Mesh {
                            vertices: vec![
                                Vertex::new(x, y, 0.0, u0, v0, g2(0.0, 0.0)),
                                Vertex::new(x + w, y, 0.0, u1, v0, g2(1.0, 0.0)),
                                Vertex::new(x, y + h, 0.0, u0, v1, g2(0.0, 1.0)),
                                Vertex::new(x + w, y + h, 0.0, u1, v1, g2(1.0, 1.0)),
                            ],
                            indices: vec![0, 1, 2, 1, 3, 2],
                            texture: Some(tex.clone()),
                        });
                    } else if let Some(corners) = corner_colors {
                        let mul = |c: Color| Color::new(c.r * b.color.r, c.g * b.color.g, c.b * b.color.b, c.a * b.color.a);
                        if run_tex != g.tex || run.vertices.len() > 4000 {
                            flush(&mut run);
                            run.texture = Some(tex.clone());
                            run_tex = g.tex;
                            run_size = (tex.width(), tex.height());
                        }
                        let (tw, th) = run_size;
                        let (w, h) = (gw, gh);
                        let (u0, v0, u1, v1) = (src.x / tw, src.y / th, (src.x + src.w) / tw, (src.y + src.h) / th);
                        let at = run.vertices.len() as u16;
                        let (hi, lo) = ((baseline - y - mid) * lean, (baseline - y - h - mid) * lean);
                        run.vertices.extend_from_slice(&[
                            Vertex::new(x + hi, y, 0.0, u0, v0, mul(corners[0])),
                            Vertex::new(x + w + hi, y, 0.0, u1, v0, mul(corners[1])),
                            Vertex::new(x + lo, y + h, 0.0, u0, v1, mul(corners[2])),
                            Vertex::new(x + w + lo, y + h, 0.0, u1, v1, mul(corners[3])),
                        ]);
                        run.indices.extend_from_slice(&[at, at + 1, at + 2, at + 1, at + 3, at + 2]);
                    } else {
                        draw_texture_ex(tex, x, y, b.color, DrawTextureParams {
                            dest_size: Some(vec2(gw, gh)),
                            source: Some(src),
                            ..Default::default()
                        });
                    }
                }
                pen += (g.advance + near + f.spacing(b.spacing)) * k;
            }
        }
        flush(&mut run);
        plain_material();
    }
}

pub struct Sprite {
    pub tex: std::rc::Rc<Texture2D>,
    /// left, bottom, right, top (pixels).
    pub border: [f32; 4],
    pub ppu: f32,
}

/// Sprites by name, loaded on first use from the exported atlases and extra texture folders.
pub struct Sprites {
    index: HashMap<String, (PathBuf, [f32; 4], f32)>,
    loaded: HashMap<String, Option<Sprite>>,
    fallbacks:HashMap<String,String>,
    /// The tower panel's portraits (1024 x 1024 each), the one shown last at the end.
    portraits: Vec<String>,
}
/// Portraits that stay loaded: 4 MB each, and a long game shows a hundred of them.
const PORTRAITS_KEPT: usize = 16;

// UI PNGs always use the same linear, non-mipmapped sampling. Reuse uploads
// across screen-local sprite catalogs and aliases. Weak entries preserve the
// screens' existing lifetimes rather than retaining every visited store item.
#[derive(Default)]
struct UiTextures{
    paths:HashMap<PathBuf,blake3::Hash>,
    textures:HashMap<blake3::Hash,std::rc::Weak<Texture2D>>,
}
thread_local!{static UI_TEXTURES:std::cell::RefCell<UiTextures>=Default::default();}
fn shared_ui_texture(path:&Path)->Option<std::rc::Rc<Texture2D>>{
    shared_ui_texture_with(path,None)
}

pub(crate) fn shared_decoded_ui_texture(path:&Path,img:&Image)->Option<std::rc::Rc<Texture2D>>{
    shared_ui_texture_with(path,Some(img))
}

/// A picture of the interface at the size drawn: the game's own are half size where its world's textures are (render3d::half_textures; its Half
/// bundles hold the interface too, but the letters at full size). Not ours and not a mod's.
fn drawn_ui<'a>(path:&Path,img:&'a Image)->std::borrow::Cow<'a,Image>{
    if path.components().any(|c|matches!(c.as_os_str().to_str(),Some("sprites"|"ui")))&&!path.components().any(|c|matches!(c.as_os_str().to_str(),Some("Ours"|"mods"))){crate::render3d::drawn_size(img)}else{std::borrow::Cow::Borrowed(img)}
}

/// The sprite of a picture: a halved one has half the borders and pixels per unit too, as the game's have, and so its size on the screen.
fn sprite_of(path:&Path,tex:std::rc::Rc<Texture2D>,border:[f32;4],ppu:f32)->Sprite{
    let halved=crate::render3d::half_textures()&&png_width(path).is_some_and(|w|tex.width()<w);
    let k=if halved{0.5}else{1.0};
    Sprite{tex,border:border.map(|b|b*k),ppu:ppu*k}
}

fn png_width(path:&Path)->Option<f32>{
    use std::io::Read;
    let mut head=[0u8;24];
    std::fs::File::open(path).ok()?.read_exact(&mut head).ok()?;
    (&head[12..16]==b"IHDR").then(||u32::from_be_bytes([head[16],head[17],head[18],head[19]]) as f32)
}

fn shared_ui_texture_with(path:&Path,decoded:Option<&Image>)->Option<std::rc::Rc<Texture2D>>{
    UI_TEXTURES.with(|cache|{
        let mut cache=cache.borrow_mut();
        if let Some(texture)=cache.paths.get(path).and_then(|key|cache.textures.get(key)).and_then(std::rc::Weak::upgrade){return Some(texture);}
        let bytes=std::fs::read(path).ok()?;let key=blake3::hash(&bytes);
        let texture=if let Some(texture)=cache.textures.get(&key).and_then(std::rc::Weak::upgrade){texture}else{
            let texture=std::rc::Rc::new(match decoded{Some(img)=>Texture2D::from_image(&drawn_ui(path,img)),None=>Texture2D::from_image(&drawn_ui(path,&Image::from_file_with_format(&bytes,Some(ImageFormat::Png)).ok()?))});
            texture.set_filter(FilterMode::Linear);cache.textures.insert(key,std::rc::Rc::downgrade(&texture));texture
        };
        cache.paths.insert(path.to_owned(),key);Some(texture)
    })
}

/// Opt-in renderer smoke check: exercises actual GPU uploads after context creation.
pub fn verify_shared_ui_textures(root:&Path){
    let mut a=Sprites::new(root,&[]);let mut b=Sprites::new(root,&[]);
    let first=a.get("CoinIcon").expect("CoinIcon exported").tex.clone();
    let second=b.get("CoinIcon").expect("CoinIcon exported").tex.clone();
    let path=a.index.get("CoinIcon").unwrap().0.clone();
    let decoded=Image::from_file_with_format(&std::fs::read(&path).unwrap(),Some(ImageFormat::Png)).unwrap();
    assert!(std::rc::Rc::ptr_eq(&first,&shared_decoded_ui_texture(&path,&decoded).unwrap()),"decoded and lazy UI paths must share the upload");
    assert!(std::rc::Rc::ptr_eq(&first,&second),"screen catalogs must share one upload");
    let alias=b.index.iter().find(|(name,(path,_,_))|name.as_str()!="CoinIcon"&&a.index.get("CoinIcon").is_some_and(|(p,_,_)|p==path)).map(|(name,_)|name.clone()).expect("namespaced sprite alias");
    assert!(std::rc::Rc::ptr_eq(&first,&b.get(&alias).unwrap().tex),"aliases must share one upload");
    eprintln!("shared assets: UI catalog and alias upload checks passed");
}

impl Sprites {
    /// Indexes `<root>/sprites/<Atlas>/*.png` (with `_borders.json`) and each extra dir's PNGs.
    fn build_index(root: &Path, extra: &[PathBuf]) -> HashMap<String,(PathBuf,[f32;4],f32)> {
        let mut index = HashMap::new();
        // Sorted: a plain name shared by atlases goes to the same one on every platform.
        let mut atlases: Vec<_> = std::fs::read_dir(root.join("sprites")).into_iter().flatten().flatten().collect();
        atlases.sort_by_key(|a| a.file_name());
        for atlas in atlases {
            let dir = atlas.path();
            let meta: HashMap<String, Vec<f32>> = std::fs::read_to_string(dir.join("_borders.json"))
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default();
            for f in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let name = f.file_name().to_string_lossy().to_string();
                if let Some(stem) = name.strip_suffix(".png") {
                    let m = meta.get(stem);
                    let b = m.and_then(|v| v.get(..4)).map(|v| [v[0], v[1], v[2], v[3]]).unwrap_or([0.0; 4]);
                    let ppu = m.and_then(|v| v.get(4).copied()).unwrap_or(10.8);
                    index.entry(stem.to_string()).or_insert((f.path(), b, ppu));
                    // Also "Atlas/Name": atlases share sprite names (Bloons/Zebra, UiEmoteIcons/Zebra).
                    index.insert(format!("{}/{stem}", atlas.file_name().to_string_lossy()), (f.path(), b, ppu));
                }
            }
        }
        for dir in extra {
            for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let name = f.file_name().to_string_lossy().to_string();
                if let Some(stem) = name.strip_suffix(".png") {
                    index.insert(stem.to_string(), (f.path(), [0.0; 4], 10.8));
                    // (A Pro Power's upgrade icon, "<Power>__<name>": a BTD6 mod names it alone. Never over another sprite.)
                    if let Some((_, own)) = stem.split_once("__") {
                        index.entry(own.to_string()).or_insert((f.path(), [0.0; 4], 10.8));
                    }
                }
            }
        }
        // Advanced Options' icon is ours (docs/DEVIATIONS.md): assets/brand/advanced-icon.png, baked by
        // tools/assets/make_advanced_icon.py, written beside the extracted sprites and used for the game's
        // AccessibilityIcon (the Settings button and the pause menu's).
        let ours = root.join("sprites").join("Ours");
        let icon = ours.join("AccessibilityIcon.png");
        if std::fs::read(&icon).ok().as_deref() != Some(ADVANCED_ICON_PNG) {
            let _ = std::fs::create_dir_all(&ours);
            let _ = std::fs::write(&icon, ADVANCED_ICON_PNG);
        }
        if icon.exists() {
            for key in ["AccessibilityIcon", "Ui/AccessibilityIcon"] {
                index.insert(key.to_string(), (icon.clone(), [0.0; 4], 10.8));
            }
        }
        for (name, png) in CUSTOM_SLOTS {
            let file = ours.join(format!("{name}.png"));
            if std::fs::read(&file).ok().as_deref() != Some(png) { let _ = std::fs::create_dir_all(&ours); let _ = std::fs::write(&file, png); }
            if file.exists() { index.insert(name.to_string(), (file, [0.0; 4], 10.8)); }
        }
        crate::mod_assets::register_sprites(root, &mut index);
        crate::custom_picture::init(root);
        index
    }

    pub fn new(root:&Path,extra:&[PathBuf])->Self{Self{index:Self::build_index(root,extra),loaded:HashMap::new(),fallbacks:HashMap::new(),portraits:Vec::new()}}
    pub async fn load(root:&Path,extra:&[PathBuf])->Self{
        let root=root.to_owned();let extra=extra.to_vec();
        let index=crate::load_work::spawn(move||Self::build_index(&root,&extra)).await;
        Self{index,loaded:HashMap::new(),fallbacks:HashMap::new(),portraits:Vec::new()}
    }

    /// Mods changed: forget the sprites loaded from the mods folder so they reload.
    pub fn clear_mod_files(&mut self) {
        let stale: Vec<String> = self.index.iter().filter(|(_, (p, _, _))| p.components().any(|c| c.as_os_str() == "mods")).map(|(n, _)| n.clone()).collect();
        for n in &stale {
            if let Some((path, _, _)) = self.index.get(n) {
                UI_TEXTURES.with(|cache| { cache.borrow_mut().paths.remove(path); });
            }
            self.loaded.remove(n);
        }
    }

    pub fn refresh_mod_files(&mut self, root: &Path) {
        self.clear_mod_files();
        crate::mod_assets::register_sprites(root, &mut self.index);
    }

    /// Index optional artwork without uploading offscreen mod icons.
    pub(crate) fn register_file(&mut self,name:&str,path:&Path,fallback:&str){
        UI_TEXTURES.with(|cache|{cache.borrow_mut().paths.remove(path);});
        self.index.insert(name.to_owned(),(path.to_owned(),[0.0;4],10.8));
        self.fallbacks.insert(name.to_owned(),fallback.to_owned());self.loaded.remove(name);
    }

    /// Makes the sprite `name` (300 x 300) of other sprites, each at (middle x, middle y, size of its longer side),
    /// the first behind. False: one of them has no picture.
    pub(crate) fn compose(&mut self, name: &str, parts: &[(String, [f32; 3])]) -> bool {
        const N: usize = 300;
        let mut out = vec![[0.0f32; 4]; N * N]; // premultiplied
        for (part, [cx, cy, size]) in parts {
            let Some(img) = self.record(part).and_then(|r| std::fs::read(&r.0).ok()).and_then(|b| Image::from_file_with_format(&b, Some(ImageFormat::Png)).ok()) else { return false };
            let (w, h) = (img.width as usize, img.height as usize);
            let px = |x: usize, y: usize| { let i = (y * w + x) * 4; let p = &img.bytes[i..i + 4]; let a = p[3] as f32 / 255.0; [p[0] as f32 / 255.0 * a, p[1] as f32 / 255.0 * a, p[2] as f32 / 255.0 * a, a] };
            // (Its drawn part: the icons have empty edges of different widths.)
            let seen: Vec<(usize, usize)> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| img.bytes[(y * w + x) * 4 + 3] > 8).collect();
            let (Some(x0), Some(x1)) = (seen.iter().map(|p| p.0).min(), seen.iter().map(|p| p.0).max()) else { return false };
            let (y0, y1) = (seen.iter().map(|p| p.1).min().unwrap(), seen.iter().map(|p| p.1).max().unwrap());
            let (bw, bh) = ((x1 - x0 + 1) as f32, (y1 - y0 + 1) as f32);
            let k = bw.max(bh) / size;
            let (left, top) = (cx - bw / k / 2.0, cy - bh / k / 2.0);
            for y in 0..N {
                for x in 0..N {
                    // Sixteen samples a pixel.
                    let mut c = [0.0f32; 4];
                    for s in 0..16 {
                        let u = (x as f32 + (s % 4) as f32 / 4.0 + 0.125 - left) * k;
                        let v = (y as f32 + (s / 4) as f32 / 4.0 + 0.125 - top) * k;
                        if u < 0.0 || v < 0.0 || u >= bw || v >= bh { continue; }
                        let p = px((x0 + u as usize).min(w - 1), (y0 + v as usize).min(h - 1));
                        for i in 0..4 { c[i] += p[i] / 16.0; }
                    }
                    let o = &mut out[y * N + x];
                    for i in 0..4 { o[i] = c[i] + o[i] * (1.0 - c[3]); }
                }
            }
        }
        let bytes = out.iter().flat_map(|p| {
            let a = p[3].max(1e-6);
            [p[0] / a, p[1] / a, p[2] / a, p[3]].map(|v| (v * 255.0 + 0.5).clamp(0.0, 255.0) as u8)
        }).collect();
        let tex = Texture2D::from_image(&Image { bytes, width: N as u16, height: N as u16 });
        tex.set_filter(FilterMode::Linear);
        self.loaded.insert(name.to_owned(), Some(Sprite { tex: std::rc::Rc::new(tex), border: [0.0; 4], ppu: 10.8 }));
        true
    }

    /// A sprite of this name exists.
    pub fn has(&self, name: &str) -> bool {
        self.record(name).is_some() || crate::custom_picture::lookup(name).is_some()
    }

    /// The file behind a name. An atlas-qualified name ("Ui/PowersIcon", a prefab's own sprite)
    /// whose atlas wasn't exported falls back to the plain name.
    fn record(&self, name: &str) -> Option<&(PathBuf, [f32; 4], f32)> {
        self.index.get(name).or_else(|| self.index.get(name.rsplit_once('/')?.1))
    }

    /// Own the preparation records so another UI can keep drawing while these
    /// textures decode/upload. At most four decoded images are in flight.
    pub fn prepare(&self, names: &[String]) -> std::pin::Pin<Box<dyn std::future::Future<Output=Vec<(String, Option<Sprite>)>>>> {
        let records: Vec<_> = names.iter().filter(|name| !self.loaded.contains_key(*name))
            .filter_map(|name| self.record(name).map(|record| (name.clone(), record.clone()))).collect();
        Box::pin(async move {
            let mut prepared = Vec::with_capacity(records.len());
            let mut budget = crate::load_work::Budget::new();
            for chunk in records.chunks(4) {
                let jobs: Vec<_> = chunk.iter().map(|(_, (path, _, _))| {
                    let path = path.clone();
                    crate::load_work::spawn(move || {
                        let bytes = std::fs::read(&path).ok()?;
                        let key = blake3::hash(&bytes);
                        let image = Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).ok()?;
                        let halved = match drawn_ui(&path, &image) { std::borrow::Cow::Owned(i) => Some(i), _ => None };
                        Some((key, halved.unwrap_or(image)))
                    })
                }).collect();
                for ((name, (path, border, ppu)), job) in chunk.iter().zip(jobs) {
                    let sprite = match job.await {
                        Some((key, image)) => {
                            let existing = UI_TEXTURES.with(|cache| cache.borrow().textures.get(&key).and_then(std::rc::Weak::upgrade));
                            let texture = match existing {
                                Some(texture) => texture,
                                None => std::rc::Rc::new(crate::render3d::upload_cooperative(&image, false).await),
                            };
                            UI_TEXTURES.with(|cache| {
                                let mut cache = cache.borrow_mut();
                                cache.paths.insert(path.clone(), key);
                                cache.textures.insert(key, std::rc::Rc::downgrade(&texture));
                            });
                            Some(sprite_of(path, texture, *border, *ppu))
                        }
                        None => None,
                    };
                    prepared.push((name.clone(), sprite));
                    budget.checkpoint().await;
                }
            }
            prepared
        })
    }

    pub fn install_prepared(&mut self, sprites: Vec<(String, Option<Sprite>)>) {
        for (name, sprite) in sprites { self.loaded.entry(name).or_insert(sprite); }
    }

    /// The portrait `name` is shown, or about to be: of the others the longest unseen goes when there are too many.
    pub fn portrait_used(&mut self, name: &str) {
        if self.portraits.last().is_some_and(|p| p == name) { return; }
        self.portraits.retain(|p| p != name);
        self.portraits.push(name.to_owned());
        if self.portraits.len() > PORTRAITS_KEPT {
            let old = self.portraits.remove(0);
            self.loaded.remove(&old);
        }
    }

    pub fn get(&mut self, name: &str) -> Option<&Sprite> {
        if !self.loaded.contains_key(name) {
            if std::env::var_os("RRBTD6_UI_MISS_TRACE").is_some() { eprintln!("ui-lazy-load: {name}"); }
            // (A custom profile picture: a file in the picture cache, which may arrive later; until then not remembered as missing.)
            let record = self.record(name).cloned().or_else(|| crate::custom_picture::lookup(name));
            if record.is_none() && rrbtd6_coop::pictures::is_sprite_name(name) { return None; }
            let s = record.and_then(|(path, border, ppu)| {
                let tex = shared_ui_texture(&path)?;
                Some(sprite_of(&path, tex, border, ppu))
            });
            let s=s.or_else(||{
                let fallback=self.fallbacks.get(name)?.clone();
                self.get(&fallback).map(|s|Sprite{tex:s.tex.clone(),border:s.border,ppu:s.ppu})
            });
            self.loaded.insert(name.to_string(), s);
        }
        self.loaded[name].as_ref()
    }
}

/// Draws `t` stretched into `r` (screen px), optionally sliced with borders given in screen px,
/// mirrored per axis.
thread_local! {
    /// How many turned parents (uitree::turn_about) what is drawn now hangs in.
    pub static TURNED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// The span `x`, `w` as the whole pixels whose middle it covers.
pub fn whole_span(x: f32, w: f32, d: f32) -> (f32, f32) {
    let at = |v: f32| (v * d - 0.5).ceil() / d;
    (at(x), at(x + w) - at(x))
}

/// draw_texture_ex as the game's overlay canvases have it: not multisampled, so an edge covers a pixel or it doesn't, while our window has four
/// samples a pixel and mixed the cards' edges with what lies under them. The quad ends on whole pixels; each pixel reads the texture where it did.
pub fn draw_quad(t: &Texture2D, x: f32, y: f32, tint: Color, mut p: DrawTextureParams) {
    let size = p.dest_size.unwrap_or(vec2(t.width(), t.height()));
    if p.rotation != 0.0 || TURNED.with(|c| c.get()) > 0 || size.x <= 0.0 || size.y <= 0.0 {
        return draw_texture_ex(t, x, y, tint, p);
    }
    let d = screen_dpi_scale();
    let ((nx, nw), (ny, nh)) = (whole_span(x, size.x, d), whole_span(y, size.y, d));
    if nw <= 0.0 || nh <= 0.0 {
        return;
    }
    let src = p.source.unwrap_or(Rect::new(0.0, 0.0, t.width(), t.height()));
    let part = |flip: bool, x: f32, w: f32, nx: f32, nw: f32, s: f32, sw: f32| {
        let before = if flip { x + w - nx - nw } else { nx - x };
        (s + before / w * sw, nw / w * sw)
    };
    let (sx, sw) = part(p.flip_x, x, size.x, nx, nw, src.x, src.w);
    let (sy, sh) = part(p.flip_y, y, size.y, ny, nh, src.y, src.h);
    p.source = Some(Rect::new(sx, sy, sw, sh));
    p.dest_size = Some(vec2(nw, nh));
    draw_texture_ex(t, nx, ny, tint, p);
}

pub fn draw_sliced(t: &Texture2D, r: Rect, border_px: [f32; 4], border_dst: [f32; 4], fill_center: bool, tint: Color, flip: [bool; 2]) {
    let (tw, th) = (t.width(), t.height());
    let [l, b, rr, top] = border_px;
    let [dl, db, dr, dt] = border_dst;
    let fit = |a: f32, c: f32, total: f32| {
        let k = if a + c > total && a + c > 0.0 { total / (a + c) } else { 1.0 };
        (a * k, c * k)
    };
    let (cl, cr) = fit(dl, dr, r.w);
    let (ct, cb) = fit(dt, db, r.h);
    let cols = [(0.0, l, cl), (l, tw - l - rr, r.w - cl - cr), (tw - rr, rr, cr)];
    let rows = [(0.0, top, ct), (top, th - top - b, r.h - ct - cb), (th - b, b, cb)];
    let mut y = r.y;
    for (j, &(sy, sh, dh)) in rows.iter().enumerate() {
        let mut x = r.x;
        for (i, &(sx, sw, dw)) in cols.iter().enumerate() {
            if sw > 0.0 && sh > 0.0 && dw > 0.0 && dh > 0.0 && (fill_center || i != 1 || j != 1) {
                let dx = if flip[0] { 2.0 * r.x + r.w - x - dw } else { x };
                let dy = if flip[1] { 2.0 * r.y + r.h - y - dh } else { y };
                draw_quad(t, dx, dy, tint, DrawTextureParams {
                    dest_size: Some(vec2(dw, dh)),
                    source: Some(Rect::new(sx, sy, sw, sh)),
                    flip_x: flip[0],
                    flip_y: flip[1],
                    ..Default::default()
                });
            }
            x += dw;
        }
        y += dh;
    }
}

/// Upgrade icon sprite name for an upgrade ("Crossbow Master" -> "CrossBowMasterUpgradeIcon"),
/// matched case-insensitively against the exported icons.
pub fn icon_key(s: &str) -> String {
    s.trim_end_matches("UpgradeIcon").chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_lowercase()
}

/// The icon for upgrade `name` (tier `tier`, 0-based, on `path`) of tower `tower`. Some upgrades
/// carry the tower's name ("Alchemist Faster Throwing") while their icon doesn't
/// (FasterThrowingUpgradeIcon); the Desperado's icons are named by tier code, exported as
/// Desperado100UpgradeIcon.
/// Upgrades whose icon file has another name (INFERRED from each tower's UpgradeIcons folder: the
/// one icon left over; UpgradeModel.icon is a sprite GUID the catalogs don't resolve).
const ICON_ALIASES: &[(&str, &str)] = &[
    ("Large Calibre", "LongCalibre"),
    ("Supply Drop", "CashDrop"),
    ("Spectre", "Specter"),
    ("Centered Path", "FlightOrders"),
    ("Hydra Rocket Pods", "HydraRockets"),
    ("Monkeyopolis", "Metropolis"),
    ("Pouakai", "PouakaiUpgradeIcon"),
];

/// UpgradeModel.icon sprite by upgrade name (ui/runtime/upgrade_icons.json), set when the HUD loads.
pub static UPGRADE_ICONS: std::sync::OnceLock<std::collections::HashMap<String, String>> = std::sync::OnceLock::new();

pub fn find_icon(icons: &std::collections::HashMap<String, String>, name: &str, tower: &str, path: usize, tier: usize) -> Option<String> {
    // The upgrade's own icon reference first; the name matching below only covers what wasn't exported.
    // (Only when that sprite was exported: a stale entry falls through to the name matching.)
    // (A mod's squad names its upgrades "<squad><path><tier>-<the game's upgrade>".)
    // (A tower a BTD6 mod adds names its upgrades "mod_<id>_<the game's upgrade>".)
    let (name, tower) = (crate::lang::unscoped(name), crate::lang::unscoped(tower));
    let shown = name.split_once('-').map_or(name, |x| x.1);
    if let Some(icon) = UPGRADE_ICONS.get().and_then(|m| m.get(name).or_else(|| m.get(shown))).and_then(|i| icons.get(&icon_key(i))) {
        return Some(icon.clone());
    }
    // The tower's own copy of a name several towers share ("TackShooter__FasterShooting...").
    let folder = match tower {
        "DartlingGunner" => "DartlingMonkey",
        "Druid" => "DruidMonkey",
        "Skywarden" => "SkyWarden",
        t => t,
    };
    // ...also by the name without its tower prefix ("Buccaneer-Faster Shooting",
    // "Mortar Faster Reload").
    let bare = name.split_once('-').map(|x| x.1).or_else(|| {
        name.split_once(' ').filter(|(w, _)| w.len() > 3 && tower.to_lowercase().starts_with(&w.to_lowercase())).map(|x| x.1)
    });
    for n in std::iter::once(name).chain(bare) {
        if let Some(i) = icons.get(&icon_key(&format!("{folder}{n}"))) {
            return Some(i.clone());
        }
    }
    if let Some((_, a)) = ICON_ALIASES.iter().find(|(n, _)| *n == name)
        && let Some(i) = icons.get(&icon_key(a)) {
            return Some(i.clone());
        }
    let mut code = [b'0'; 3];
    if path < 3 {
        code[path] = b'1' + tier.min(8) as u8;
    }
    icons
        .get(&icon_key(name))
        .or_else(|| name.split_once(' ').and_then(|(_, rest)| icons.get(&icon_key(rest))))
        // "Buccaneer-Faster Shooting": FasterShootingUpgradeIcon.
        .or_else(|| name.split_once('-').and_then(|(_, rest)| icons.get(&icon_key(rest))))
        .or_else(|| icons.get(&icon_key(&format!("{tower}{}", String::from_utf8_lossy(&code)))))
        // "DartMonkey Paragon": DartMonkeyParagonIcon.
        .or_else(|| icons.get(&format!("{}icon", icon_key(name))))
        // The game's own misspellings ("GuildedMagic" for Guided Magic): one letter off.
        .or_else(|| {
            let k = icon_key(name);
            (k.len() > 6).then(|| icons.iter().find(|(n, _)| one_edit(n, &k)).map(|(_, v)| v)).flatten()
        })
        // Shortened icon names ("XXXL Trap": XXXLUpgradeIcon): the longest icon name the
        // upgrade name starts with.
        .or_else(|| {
            let k = icon_key(name);
            icons.iter().filter(|(n, _)| n.len() >= 4 && k.starts_with(n.as_str())).max_by_key(|(n, _)| n.len()).map(|(_, v)| v)
        })
        .cloned()
}

/// `a` and `b` differ by at most one inserted, deleted or changed character.
fn one_edit(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let (s, l) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if l.len() - s.len() > 1 {
        return false;
    }
    let p = s.iter().zip(l).take_while(|(x, y)| x == y).count();
    if s.len() == l.len() {
        s[p..].iter().skip(1).eq(l[p..].iter().skip(1))
    } else {
        s[p..] == l[p + 1..]
    }
}

/// Ability icon stems whose sprite name differs from `AbilityModel.displayName` / upgrade name
/// (verified against `research/dumps/towers/*`, `local_extracted/catalog_sprite_paths.json`, and
/// `local_extracted/ui/upgrades/`).
const ABILITY_ALIASES: &[(&str, &str)] = &[
    // Bloonscrapper 040 / 050
    ("ScrapCash", "AAIcon004ScrapCash"),
    ("ScrapT5Cash", "AAIcon004ScrapCash"),
    ("ScrapProjectile", "AAIcon004ScrapProjectile"),
    ("ScrapT5Projectile", "AAIcon005ScrapProjectile"),
    // SniperMonkey 040 / 050 supply drop & ammo swap
    ("Supply Drop", "CashDropT4AAIcon"),
    ("Supply Drop 5", "CashDropT5AAIcon"),
    ("AmmoSwap", "AmmoDropT4AAIcon"),
    ("Tier5AmmoSwap", "AmmoDropT5AAIcon"),
    // DartlingGunner 050
    ("RocketStormMAD", "MADUpgradeIconAA"),
    // Monkey Knowledge's Dartling ability (its file is named after the knowledge)
    ("Emergency Unlock", "EmergencyUnlockMkAA"),
    // Desperado 040 / 050
    ("TakeAim2", "TakeAimAATier4Icon"),
    ("Marked To Pop2", "MarkedToPopAATier5Icon"),
    // Mermonkey 040 / 050
    ("MermonkyAbility", "RogueWaveAAIcon"),
    ("MermonkyAbilityBig", "RogueWaveUpgradedAAIcon"),
    // Inherited T4->T5 upgrades whose ability entry keeps the T4 upgrade name
    ("Plasma Monkey Fan Club", "PlasmaMonkeyFanClubUpgradeIcon"),
    ("Monkey-Nomics", "MonkeyNomicsUpgradeIcon"),
    ("Moab Eliminator", "MoabEliminatorUpgradeIcon"),
    ("Glue Storm", "GlueStormUpgradeIcon"),
    ("Homeland Defense", "HomelandDefenseUpgradeIcon"),
    ("Ultraboost", "UltraboostUpgradeIcon"),
    // Paragons
    ("Indomitable Surface-to-Air Ballistic Missile", "BombParagonOblivionMissileSiloAA"),
    ("Primordial Wrath", "RootOfAllNatureWrathIconAA"),
    ("SentryParagonSpawner", "SentryGreenAAIcon"),
    ("Paragon Overclock", "PowerGloveAAIcon"),
    ("Eclipse of Fimbulwinter", "EclipseAA"),
    ("Large BAD Harpoon", "NavarchOfTheSeasAAIcon"),
    ("SniperParaogonAmmoSwap", "ParagonAmmoSwapAAIcon"),
    ("Controlled Burst", "SpikeFactoryParagonControlledBurstAA"),
    ("Spikeageddon", "SpikeFactoryParagonSpikeageddonAA"),
    ("Eruption", "TackShooterParagonEruptionAA"),
    ("Meteor Impact", "TackShooterParagonMeteorAA"),
    // NinjaMonkey 040 / 050
    ("Sabotage", "BloonSabotageUpgradeIcon"),
    ("Grand Sabotage", "GrandSaboteurUpgradeIcon"),
    // WizardMonkey 040 / 050
    ("Summon Pheonix", "SummonPhoenixUpgradeIcon"),
    ("Summon Lord Phoenix", "WizardLordPhoenixUpgradeIcon"),
    // SuperMonkey 003 / 004 Darkshift
    ("Darkshift", "DarkKnightUpgradeIconAA"),
    ("ChampionDarkshift", "DarkChampionUpgradeIconAA"),
    // Alchemist 050
    ("Total Transforming Tonic", "TotalTransformationUpgradeIconAA"),
    // HeliPilot 040
    ("Redeploy", "DeployUpgradeIconAA"),
    ("Support Drop", "SupportChinookUpgradeIconAA"),
    // Skywarden 040 / 050 (SkyWarden only exports the 15 upgrade icons)
    ("ThunderCharge", "ThundersDecree"),
    ("BigThunderAbility", "StormwrathArchon"),
    // MonkeySub 050
    ("Preemp First Strike Capability", "PreEmptiveStrikeAAIcon"),
    // MonkeyBuccaneer 040 / 050
    ("MOAB Takedown", "MonkeyPiratesUpgradeIconAA"),
    ("ZOMG Takedown", "PirateLordUpgradeIconAA"),
    // Heroes (`hero_levels.json` and HUD ability bar)
    ("Syphon Funding", "SyphonfundsIconAA"),
    ("Blast Chain Ability", "BlastChainAA"),
    ("Leaping Sword Attack", "LeapingSwordAA"),
    ("Frostbite", "HypothermiaAA"),
    ("Transform Ability", "TransformationAA"),
];

/// Resolves an ability's icon sprite stem from the `...AA` map or verified aliases backed by `icons`.
pub fn find_ability_icon(
    ability_icons: &std::collections::HashMap<String, String>,
    icons: &std::collections::HashMap<String, String>,
    name: &str,
) -> Option<String> {
    let k = icon_key(name);
    if k.is_empty() {
        return None;
    }
    ability_icons.get(&k).cloned().or_else(|| {
        ABILITY_ALIASES
            .iter()
            .find(|(alias, _)| icon_key(alias) == k)
            .and_then(|(_, stem)| icons.get(&icon_key(stem)).cloned())
    })
}

#[cfg(test)]
mod ability_icon_tests {
    use super::*;

    #[test]
    fn bloonscrapper_and_alias_ability_icons_resolve() {
        let mut icons = std::collections::HashMap::new();
        let mut ability_icons = std::collections::HashMap::new();
        for (_, stem) in ABILITY_ALIASES {
            icons.insert(icon_key(stem), (*stem).to_string());
        }
        ability_icons.insert("rallyingroar".to_string(), "RallyingRoarAA".to_string());

        assert_eq!(find_ability_icon(&ability_icons, &icons, "ScrapCash").as_deref(), Some("AAIcon004ScrapCash"));
        assert_eq!(find_ability_icon(&ability_icons, &icons, "ScrapProjectile").as_deref(), Some("AAIcon004ScrapProjectile"));
        assert_eq!(find_ability_icon(&ability_icons, &icons, "ScrapT5Cash").as_deref(), Some("AAIcon004ScrapCash"));
        assert_eq!(find_ability_icon(&ability_icons, &icons, "ScrapT5Projectile").as_deref(), Some("AAIcon005ScrapProjectile"));
        assert_eq!(find_ability_icon(&ability_icons, &icons, "RocketStormMAD").as_deref(), Some("MADUpgradeIconAA"));
        assert_eq!(find_ability_icon(&ability_icons, &icons, "TakeAim2").as_deref(), Some("TakeAimAATier4Icon"));
        assert_eq!(find_ability_icon(&ability_icons, &icons, "MermonkyAbility").as_deref(), Some("RogueWaveAAIcon"));
        assert_eq!(find_ability_icon(&ability_icons, &icons, "MermonkyAbilityBig").as_deref(), Some("RogueWaveUpgradedAAIcon"));
        assert_eq!(find_ability_icon(&ability_icons, &icons, "Eclipse of Fimbulwinter").as_deref(), Some("EclipseAA"));
        assert_eq!(find_ability_icon(&ability_icons, &icons, "Eruption").as_deref(), Some("TackShooterParagonEruptionAA"));
        assert_eq!(find_ability_icon(&ability_icons, &icons, "Rallying Roar").as_deref(), Some("RallyingRoarAA"));
        assert_eq!(find_ability_icon(&ability_icons, &icons, ""), None);

        let mut upgrade_icons = std::collections::HashMap::new();
        upgrade_icons.insert(icon_key("PouakaiUpgradeIcon"), "PouakaiUpgradeIcon".to_string());
        assert_eq!(
            find_icon(&upgrade_icons, "Pouakai", "BeastHandler", 2, 4).as_deref(),
            Some("PouakaiUpgradeIcon")
        );
    }

    #[test]
    #[cfg_attr(not(rrbtd6_ui_data), ignore = "needs local_extracted/ui (run setup)")]
    fn all_ability_aliases_exist_in_extracted_upgrades() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/ui/upgrades");
        let mut icons = std::collections::HashMap::new();
        let mut ability_icons = std::collections::HashMap::new();
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let f = e.file_name().to_string_lossy().to_string();
            if let Some(stem) = f.strip_suffix(".png") {
                icons.insert(icon_key(stem), stem.to_string());
                if stem.contains("AA") {
                    let k = icon_key(&stem.replace("UpgradeIcon", "").replace("Icon", "").replace("AA", ""));
                    ability_icons.entry(k).or_insert_with(|| stem.to_string());
                }
            }
        }
        for (name, expected_stem) in ABILITY_ALIASES {
            assert_eq!(
                find_ability_icon(&ability_icons, &icons, name).as_deref(),
                Some(*expected_stem),
                "missing or mismatched icon for ability {name:?}"
            );
        }
    }
}

#[cfg(test)]
mod soft_edge_tests {
    use super::*;
    #[test]
    fn a_soft_mask_fades_over_half_its_softness() {
        // Play Social's banner: softness 100 x 500.
        let e = SoftEdge { rect: Rect::new(0.0, 0.0, 1000.0, 2000.0), soft: vec2(100.0, 500.0) };
        assert_eq!(e.alpha(vec2(500.0, 1000.0)), 1.0);
        assert_eq!(e.alpha(vec2(500.0, 1750.0)), 1.0);
        assert!((e.alpha(vec2(500.0, 1875.0)) - 0.5).abs() < 1e-5);
        assert!((e.alpha(vec2(25.0, 1000.0)) - 0.5).abs() < 1e-5);
        assert_eq!(e.alpha(vec2(500.0, 2001.0)), 0.0);
        // An axis without softness ends sharply.
        let hard = SoftEdge { soft: vec2(0.0, 80.0), ..e };
        assert_eq!(hard.alpha(vec2(0.5, 1000.0)), 1.0);
    }
}

#[cfg(test)]
mod font_chain_tests {
    use super::*;

    fn write(dir: &Path, point: f64, fallbacks: &[&str], glyphs: serde_json::Value) {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("font.json"), serde_json::json!({"point_size": point, "padding": 5, "atlas": [64, 64],
            "ascent": 30, "descent": -8, "line_height": 40, "glyphs": glyphs, "fallbacks": fallbacks}).to_string()).unwrap();
    }

    #[test]
    fn cjk_glyph_resolves_through_the_fallback_font() {
        let root = std::env::temp_dir().join(format!("rrbtd6_fonts_{}", std::process::id())).join("fonts/lang");
        // A Latin-only primary whose fallback holds the CJK glyph at another point size.
        write(&root.join("Main/body"), 40.0, &["Cjk/body", "Extras"], serde_json::json!({"65": [0, 0, 10, 10, 1, 9, 12]}));
        write(&root.join("Cjk/body"), 20.0, &["Extras"], serde_json::json!({"20013": [10, 0, 20, 20, 2, 18, 22], "65": [0, 0, 1, 1, 0, 0, 1]}));
        write(&root.join("Extras"), 40.0, &[], serde_json::json!({"8734": [0, 30, 8, 8, 0, 8, 9]}));
        let chain = font_chain(&root.join("Main/body"));
        assert_eq!(chain.len(), 3, "each font once, depth first");
        let g = chain_glyphs(&chain);
        assert_eq!(g[&'A'].tex, 0, "the font's own glyph first");
        let cjk = &g[&'中'];
        assert_eq!((cjk.tex, cjk.scale), (1, 2.0));
        assert_eq!(cjk.advance, 44.0, "in the primary font's units");
        assert_eq!(g[&'∞'].tex, 2);
        let _ = std::fs::remove_dir_all(root.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn exported_cjk_fonts_draw_their_tables_and_ours() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../local_extracted");
        if !root.join("fonts/lang/ChineseSimplified/body/font.json").is_file() {
            return;
        }
        let g = chain_glyphs(&font_chain(&root.join("fonts/lang/ChineseSimplified/body")));
        assert_eq!(g[&'猴'].tex, 0);
        // CurrencyExtras (the CJK fonts' fallback) draws what the CJK atlas lacks.
        let extras = chain_glyphs(&font_chain(&root.join("fonts/lang/CurrencyExtras")));
        let only_fallback = extras.keys().find(|c| g.get(c).is_some_and(|x| x.tex == 1)).copied();
        assert!(only_fallback.is_some(), "a CurrencyExtras glyph resolves through the fallback");
        // Every translation of ours draws in its language's fonts.
        let mut gaps = Vec::new();
        for l in crate::lang::LANGUAGES.iter() {
            for kind in ["title", "body"] {
                let g = chain_glyphs(&font_chain(&crate::lang::font_dir_for(&root, &format!("fonts/{kind}"), l)));
                for (english, _) in crate::lang_ours::OURS {
                    let t = crate::lang::ours_in(english, l);
                    let missing: String = t.chars().filter(|c| !c.is_whitespace() && !g.contains_key(c)).collect();
                    if !missing.is_empty() { gaps.push(format!("{} {kind}: {english:?} lacks {missing:?}", l.name)); }
                }
            }
        }
        assert!(gaps.is_empty(), "translations the fonts can't draw:\n{}", gaps.join("\n"));
    }
}

/// Right-to-left text reaches `wrap` already in drawing order (lang::shape_rtl), so its first
/// words are at the right end: lines fill from there, top line first.
fn wrap_rtl(para: &str, fits: impl Fn(&str) -> bool) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in para.rsplit(' ') {
        let cand = if line.is_empty() { word.to_string() } else { format!("{word} {line}") };
        if !line.is_empty() && !fits(&cand) {
            lines.push(std::mem::replace(&mut line, word.to_string()));
        } else {
            line = cand;
        }
        // A word wider than a line: its right end (the start of the word) stays on top.
        while !fits(&line) && line.chars().count() > 1 {
            let cut = line.char_indices().map(|(i, _)| i).skip(1).find(|&i| fits(&line[i..])).unwrap_or(line.len() - line.chars().last().map_or(0, char::len_utf8));
            lines.push(line.split_off(cut));
        }
    }
    lines.push(line);
    lines
}

#[cfg(test)]
mod wrap_rtl_tests {
    use super::wrap_rtl;

    #[test]
    fn the_first_word_read_is_on_the_top_line() {
        // Drawing order: the word read first stands last.
        assert_eq!(wrap_rtl("CC BB AA", |s| s.len() <= 5), ["BB AA", "CC"]);
        assert_eq!(wrap_rtl("DCBA", |s| s.len() <= 2), ["BA", "DC"]);
    }
}
