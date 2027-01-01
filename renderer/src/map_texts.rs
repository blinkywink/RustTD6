//! Texts standing in a map's scene (models/map_<key>/texts.json, export_model.py): One Two Tree's four signs, Four Circles' clock and the
//! Workshop machines' time left. TextMeshPro in the world: fontSize / 10 units an em, laid out on its own rectangle, seen in perspective
//! with the map.
//!
//! VERIFIED-DECOMP 58.2: DigitalClockFaceAnimator.Update @0x18051e990 (its own time since the scene started, minutes and seconds, each
//! mod 60, two digits); GizmoTimeDisplay.UpdateTimeDisplay @0x181826b20, given (activatedUntilFrame - roundTime) / 60 by
//! WorkshopPowerCore @0x1812b93a0 and WorkshopReverseMotor @0x1812d1ca0.
use crate::ui::{Fonts, TextBox, TmpStyle};
use macroquad::prelude::*;
use std::path::Path;

#[derive(serde::Deserialize)]
struct Outline { color: [f32; 4], width: f32, dilate: f32, ratio_a: f32, ratio_c: f32, underlay: Option<([f32; 4], [f32; 2], f32, f32)> }

#[derive(serde::Deserialize)]
pub struct MapText {
    text: String,
    font: String,
    /// TMP font size.
    size: f32,
    color: [f32; 4],
    h_align: i64,
    v_align: i64,
    rect: [f32; 2],
    pivot: [f32; 2],
    /// Its place in the Unity world, column by column.
    matrix: [f32; 16],
    style: Outline,
    /// It counts the time since the map started.
    #[serde(default)]
    clock: bool,
    /// It shows the seconds left of the machine with this id (GizmoDef::id).
    #[serde(default)]
    gizmo: Option<i64>,
}

pub fn load(dir: &Path) -> Vec<MapText> {
    crate::packed::read_to_string(&dir.join("texts.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// The map's own night, always on (NightModeSettings @0x18178d720, @0x18178da80; only Mushroom Grotto has one): intensity, tint,
/// saturation, for `render3d::draw_night`.
pub fn night(dir: &Path) -> Option<(f32, [f32; 3], f32)> {
    serde_json::from_str(&crate::packed::read_to_string(&dir.join("night.json")).ok()?).ok()
}

/// Minutes and seconds as both clocks write them.
pub fn face(seconds: i64) -> String {
    format!("{:02}:{:02}", seconds / 60 % 60, seconds % 60)
}

/// `left`: a machine's seconds left.
pub fn draw(texts: &[MapText], fonts: &Fonts, view: Mat4, viewport: Vec2, seconds: f32, left: impl Fn(i64) -> i64) {
    for t in texts {
        let text = match t.gizmo {
            Some(id) => face(left(id)),
            None if t.clock => face(seconds as i64),
            None => t.text.clone(),
        };
        let world = Mat4::from_scale(vec3(1.0, 1.0, -1.0)) * Mat4::from_cols_array(&t.matrix);
        // Laid out in screen points (the SDF's edge is a pixel wide), so back from those onto the text's plane.
        let on_screen = |p: Vec3| { let c = view * world * p.extend(1.0); vec2(c.x, c.y) / c.w * 0.5 * viewport };
        let points = on_screen(Vec3::Y).distance(on_screen(Vec3::ZERO));
        if !points.is_finite() || points <= 0.0 { continue; }
        let model = world * Mat4::from_scale(vec3(1.0 / points, -1.0 / points, 1.0));
        let (w, h) = (t.rect[0] * points, t.rect[1] * points);
        let c = |c: [f32; 4]| Color::new(c[0], c[1], c[2], c[3]);
        let style = TmpStyle {
            outline: c(t.style.color), outline_width: t.style.width, face_dilate: t.style.dilate, ratio_a: t.style.ratio_a, ratio_c: t.style.ratio_c,
            underlay: t.style.underlay.map(|(u, off, dilate, soft)| (c(u), Vec2::from_array(off), dilate, soft)),
            ..Default::default()
        };
        unsafe { get_internal_gl() }.quad_gl.push_model_matrix(model);
        fonts.draw(&t.font, &TextBox {
            text: &text, rect: Rect::new(-t.pivot[0] * w, (t.pivot[1] - 1.0) * h, w, h), size: t.size / 10.0 * points, color: c(t.color), gradient: None,
            h_align: t.h_align, v_align: t.v_align, style: &style, bold: false, spacing: 0.0,
        });
        unsafe { get_internal_gl() }.quad_gl.pop_model_matrix();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_clock_shows_minutes_and_seconds() {
        assert_eq!([0, 29, 75, 3600 + 61].map(super::face), ["00:00", "00:29", "01:15", "01:01"]);
    }
}
