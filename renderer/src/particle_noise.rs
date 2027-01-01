//! Unity's particle noise (NoiseModule), as UnityPlayer.dll 6000.3.28f1 computes it: the curl of three samples of gradient noise, from the
//! noise's own derivatives. Curl 0x1814a6270 (high quality), 0x1814a2be0 (medium), 0x18149f540 (low); derivatives 0x181497870 (3D),
//! 0x181496ff0 (2D), 0x181496d40 (1D); octaves 0x18149ca50. docs/dev/research/unity-particles.md.
use macroquad::prelude::*;

/// 0x181df1250 (there twice over).
const PERM: [u8; 256] = [
    151, 160, 137, 91, 90, 15, 131, 13, 201, 95, 96, 53, 194, 233, 7, 225,
    140, 36, 103, 30, 69, 142, 8, 99, 37, 240, 21, 10, 23, 190, 6, 148,
    247, 120, 234, 75, 0, 26, 197, 62, 94, 252, 219, 203, 117, 35, 11, 32,
    57, 177, 33, 88, 237, 149, 56, 87, 174, 20, 125, 136, 171, 168, 68, 175,
    74, 165, 71, 134, 139, 48, 27, 166, 77, 146, 158, 231, 83, 111, 229, 122,
    60, 211, 133, 230, 220, 105, 92, 41, 55, 46, 245, 40, 244, 102, 143, 54,
    65, 25, 63, 161, 1, 216, 80, 73, 209, 76, 132, 187, 208, 89, 18, 169,
    200, 196, 135, 130, 116, 188, 159, 86, 164, 100, 109, 198, 173, 186, 3, 64,
    52, 217, 226, 250, 124, 123, 5, 202, 38, 147, 118, 126, 255, 82, 85, 212,
    207, 206, 59, 227, 47, 16, 58, 17, 182, 189, 28, 42, 223, 183, 170, 213,
    119, 248, 152, 2, 44, 154, 163, 70, 221, 153, 101, 155, 167, 43, 172, 9,
    129, 22, 39, 253, 19, 98, 108, 110, 79, 113, 224, 232, 178, 185, 112, 104,
    218, 246, 97, 228, 251, 34, 242, 193, 238, 210, 144, 12, 191, 179, 162, 241,
    81, 51, 145, 235, 249, 14, 239, 107, 49, 192, 214, 31, 181, 199, 106, 157,
    184, 84, 204, 176, 115, 121, 50, 45, 127, 4, 150, 254, 138, 236, 205, 93,
    222, 114, 67, 29, 24, 72, 243, 141, 128, 195, 78, 66, 215, 61, 156, 180,
];
/// 0x182187b30.
const G3: [[f32; 3]; 16] = [
    [1.0, 1.0, 0.0], [-1.0, 1.0, 0.0], [1.0, -1.0, 0.0], [-1.0, -1.0, 0.0], [1.0, 0.0, 1.0], [-1.0, 0.0, 1.0], [1.0, 0.0, -1.0], [-1.0, 0.0, -1.0],
    [0.0, 1.0, 1.0], [0.0, -1.0, 1.0], [0.0, 1.0, -1.0], [0.0, -1.0, -1.0], [1.0, 1.0, 0.0], [-1.0, 1.0, 0.0], [0.0, -1.0, 1.0], [0.0, -1.0, -1.0],
];
const R: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// 0x182187af0 (the diagonals are filled in when the engine starts).
const G2: [[f32; 2]; 8] = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0], [R, R], [-R, R], [R, -R], [-R, -R]];

fn perm(i: usize) -> usize {
    PERM[i & 255] as usize
}

/// A coordinate's cell, the place in it, the fade 6t^5 - 15t^4 + 10t^3 and its slope.
fn cell(v: f32) -> (usize, f32, f32, f32) {
    let i = v.floor();
    let t = v - i;
    ((i as i32 & 255) as usize, t, t * t * t * (t * (t * 6.0 - 15.0) + 10.0), 30.0 * t * t * (t * (t - 2.0) + 1.0))
}

/// The noise's slopes along the first two of `q`'s axes.
fn slopes(q: Vec3, freq: f32, quality: u8) -> Vec2 {
    let (ix, tx, sx, dx) = cell(q.x * freq);
    if quality == 0 {
        let g = |i: usize| if perm(i) & 1 == 0 { 1.0f32 } else { -1.0 };
        let (g0, g1) = (g(ix), g(ix + 1));
        return vec2((g0 + (g1 - g0) * sx + (g1 * (tx - 1.0) - g0 * tx) * dx) * 2.0 * freq, 0.0);
    }
    let (iy, ty, sy, dy) = cell(q.y * freq);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    // (The gradient's two components and the value at one corner.)
    let layer = |corner: &dyn Fn(usize, usize) -> [f32; 3]| -> [f32; 5] {
        let c = [corner(0, 0), corner(1, 0), corner(0, 1), corner(1, 1)];
        let at = |k: usize| mix(mix(c[0][k], c[1][k], sx), mix(c[2][k], c[3][k], sx), sy);
        [at(0), at(1), at(2), mix(c[1][2] - c[0][2], c[3][2] - c[2][2], sy), mix(c[2][2] - c[0][2], c[3][2] - c[1][2], sx)]
    };
    if quality == 1 {
        let l = layer(&|x, y| {
            let g = G2[perm(perm(ix + x) + iy + y) & 7];
            [g[0], g[1], g[0] * (tx - x as f32) + g[1] * (ty - y as f32)]
        });
        return vec2(l[0] + l[3] * dx, l[1] + l[4] * dy) * std::f32::consts::SQRT_2 * freq;
    }
    let (iz, tz, sz, _) = cell(q.z * freq);
    let l = [0usize, 1].map(|z| {
        layer(&|x, y| {
            let g = G3[perm(perm(perm(ix + x) + iy + y) + iz + z) & 15];
            [g[0], g[1], g[0] * (tx - x as f32) + g[1] * (ty - y as f32) + g[2] * (tz - z as f32)]
        })
    });
    let m = |k: usize| mix(l[0][k], l[1][k], sz);
    vec2(m(0) + m(3) * dx, m(1) + m(4) * dy) * freq
}

/// `octaves`: how many, each one's frequency and weight against the one before.
fn sample(q: Vec3, freq: f32, quality: u8, octaves: (u32, f32, f32)) -> Vec2 {
    let mut sum = slopes(q, freq, quality);
    if octaves.0 > 1 {
        let (mut f, mut amp, mut all) = (freq, 1.0f32, 1.0f32);
        for _ in 1..octaves.0 {
            f *= octaves.1;
            amp *= octaves.2;
            all += amp;
            sum += slopes(q, f, quality) * amp;
        }
        sum /= all;
    }
    sum
}

/// The field at `p` (the system's own space). `field`: the offsets from the system's seed (`offsets`) and how far it has scrolled.
pub fn curl(p: Vec3, field: [f32; 4], freq: f32, quality: u8, octaves: (u32, f32, f32)) -> Vec3 {
    let (x, y, z, s) = (p.x + field[0], p.y + field[1], p.z + field[2], field[3]);
    let q = match quality {
        0 => [vec3(z + s, 0.0, 0.0), vec3(x + 100.0 + s, 0.0, 0.0), vec3(y + s, 0.0, 0.0)],
        1 => [vec3(z, y + s, 0.0), vec3(x + 100.0, z + s, 0.0), vec3(y, x + 100.0 + s, 0.0)],
        _ => [vec3(z, y, x + s), vec3(x + 100.0, z, y + s), vec3(y, x + 100.0, z + s)],
    };
    let [a, b, c] = q.map(|q| sample(q, freq, quality, octaves));
    vec3(c.x - b.y, a.x - c.y, b.x - a.y)
}

/// The first three numbers after the system's seed, x 100.
pub fn offsets(seed: u32) -> [f32; 4] {
    let r = crate::unity_rand::of3(seed, 0);
    [100.0 * r[0], 100.0 * r[1], 100.0 * r[2], 0.0]
}
