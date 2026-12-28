//! World size: a mod can make the map `scale` times larger than the game's 300 x 232 arena (the
//! `world` content edit, `mod_world.rs`), while towers, bloons, ranges and speeds keep their real
//! sizes. A match on it plays like the normal game seen from further out.
//!
//! The map's own numbers (tracks, areas, heights, terrain) are scaled once, before the match is made
//! (`WorldSize::apply`); the few places in the simulation that know the arena's bounds ask `x()` and
//! `z()`; the renderer draws the map model and frames the camera by `scale()`. At scale 1 every one
//! of them is the number it always was.
use crate::data::{MapData, MapPath};

/// `Constants.worldXMin/Max`, `worldZMin/Max` (the wide-screen flag that adds 28 to X is
/// compiled to `false`).
const WORLD_X: f32 = 150.0;
const WORLD_Z: f32 = 116.0;

// One match at a time in the game (its simulation may be on another thread than the renderer);
// tests run many matches side by side, each on its own thread.
#[cfg(not(test))]
static SCALE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3f80_0000);
#[cfg(test)]
thread_local! { static SCALE: std::cell::Cell<f32> = const { std::cell::Cell::new(1.0f32) }; }

/// How much larger than their real size the monkeys are drawn: on a larger map the picture is taken from further away, and
/// they were too small to make out (owner, 2026-12-26). Display only.
pub fn monkey_size() -> f32 {
    if scale() != 1.0 { 1.08 } else { 1.0 }
}

/// How many times larger than the game's arena the world is (1: the game's).
#[inline]
pub fn scale() -> f32 {
    #[cfg(not(test))]
    return f32::from_bits(SCALE.load(std::sync::atomic::Ordering::Relaxed));
    #[cfg(test)]
    return SCALE.with(|s| s.get());
}
pub(super) fn set_scale(k: f32) {
    #[cfg(not(test))]
    SCALE.store(k.to_bits(), std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    SCALE.with(|s| s.set(k));
}
/// Half the world's width and depth.
#[inline]
pub fn x() -> f32 { WORLD_X * scale() }
#[inline]
pub fn z() -> f32 { WORLD_Z * scale() }
/// The collision grid's cells across and down (40 x 33 on the game's arena).
pub(super) fn cells() -> (i32, i32) {
    (((x() * 2.0 + 104.0) / 10.0) as i32, ((z() * 2.0 + 104.0) / 10.0) as i32)
}

/// The `world` content edit.
#[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WorldSize {
    /// 1 to 5.
    pub scale: f32,
    /// Each track becomes this many side by side (1 to 9, odd), so a crowd fills the road.
    #[serde(default = "one")]
    pub lanes: u8,
    /// World units between neighbouring lanes.
    #[serde(default)]
    pub gap: f32,
    /// Out of a hundred bloons, about this many (0 to 50) leave the road for a stretch and cut a bend.
    #[serde(default)]
    pub strays: u8,
    /// Each lane wanders this far to either side of its line (0 to 40).
    #[serde(default)]
    pub weave: f32,
}
fn one() -> u8 { 1 }

/// The name of the ways the strays go: no spawner sends a bloon there in turn (`squads::Book::stray`).
pub(super) const STRAY: &str = "Stray";
/// How many ways a road has for them.
const STRAYS: usize = 4;
/// The ways that blimps and bosses take: a few straight ones well apart (the middle one first), so they are seen,
/// while the crowd wanders round them.
pub(super) const BIG: &str = "Big";
const BIG_OFF: [f32; 3] = [0.0, -34.0, 34.0];

impl WorldSize {
    pub fn validate(&self) -> Result<(), String> {
        if !(1.0..=5.0).contains(&self.scale) || !(1..=9).contains(&self.lanes) || self.lanes % 2 == 0 || !(0.0..=40.0).contains(&self.gap) || !(0.0..=40.0).contains(&self.weave) || self.strays > 50 || (self.strays > 0 && self.lanes == 1) {
            return Err("World size needs scale 1 to 5, lanes 1, 3, 5, 7 or 9, gap and weave 0 to 40 and strays 0 to 50 (with 3 lanes or more)".into());
        }
        Ok(())
    }

    /// Scales `map` and splits its tracks into lanes. The map's own events and removable objects
    /// (`logic`) and special track splitters are left out: their numbers aren't scaled.
    pub fn apply(&self, map: &mut MapData) {
        let k = self.scale;
        let p2 = |p: &mut [f32; 2]| { p[0] *= k; p[1] *= k; };
        map.path.iter_mut().for_each(p2);
        for a in &mut map.areas {
            a.points.iter_mut().for_each(p2);
            a.holes.iter_mut().flatten().for_each(p2);
            a.blockers.iter_mut().flatten().for_each(|v| *v *= k);
            a.height *= k;
            a.render_offset *= k;
        }
        if let Some(t) = &mut map.terrain {
            p2(&mut t.min);
            p2(&mut t.max);
        }
        map.logic = None;
        map.reverse_paths.clear();
        for p in &mut map.paths { scale_path(p, k); }
        if self.lanes > 1 {
            map.spawner = None;
            map.reverse_spawner = None;
            if map.paths.iter().filter(|p| p.active && p.points.len() > 1).count() == 0 {
                map.paths = vec![plain(map.path.clone())];
            }
            let one = std::mem::take(&mut map.paths);
            // (Lane order: neighbours in the list are far apart, so bloons sent in turn spread out.)
            let half = i32::from(self.lanes / 2);
            let mut order: Vec<i32> = (-half..=half).collect();
            order.sort_by_key(|&l| ((l + half) * 2 % i32::from(self.lanes), l));
            for (n, l) in order.into_iter().enumerate() {
                let off = l as f32 * self.gap;
                map.paths.extend(one.iter().map(|p| {
                    let mut q = lane(p, off, n as i64);
                    if self.weave > 0.0 { weave(&mut q, p, off, self.weave, n as i64); }
                    q
                }));
            }
            if self.strays > 0 {
                let edge = f32::from(self.lanes / 2) * self.gap;
                for k in 0..STRAYS {
                    map.paths.extend(one.iter().map(|p| stray(p, k, edge, i64::from(self.lanes) + k as i64)));
                }
            }
            for (k, off) in BIG_OFF.into_iter().enumerate() {
                map.paths.extend(one.iter().map(|p| { let mut q = lane(p, off, i64::from(self.lanes) + (STRAYS + k) as i64); q.name = BIG.into(); q }));
            }
            // (The camera, towers and hints read `path` as the middle of the road.)
        }
    }
}

/// A plain route along `points`.
fn plain(points: Vec<[f32; 2]>) -> MapPath {
    serde_json::from_value(serde_json::json!({ "points": points })).expect("a route needs only its points")
}

/// The path's own point caches are dropped: `complete_map_path` makes them again from the points.
fn scale_path(p: &mut MapPath, k: f32) {
    p.points.iter_mut().for_each(|q| { q[0] *= k; q[1] *= k; });
    p.points_z.iter_mut().for_each(|z| *z *= k);
    (p.dists, p.quick, p.quick_rot, p.quick_z) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    (p.spawn, p.leak, p.until_leak) = (None, None, None);
    p.custom_width = p.custom_width.map(|w| w * k);
}

/// Copy `n` of path `p`, moved `off` to its side. Its splitters lead to the same copy's paths.
fn lane(p: &MapPath, off: f32, n: i64) -> MapPath {
    // (Path ids are Unity's: far apart enough that a copy's never meets another's.)
    let id = |i: i64| if i == 0 && n == 0 { 0 } else { i.wrapping_mul(16).wrapping_add(n) };
    let mut q = p.clone();
    q.id = id(p.id);
    q.entry = p.entry.iter().map(|&i| id(i)).collect();
    q.exit = p.exit.iter().map(|&i| id(i)).collect();
    if p.exit_splitter != 0 { q.exit_splitter = id(p.exit_splitter); }
    if p.entry_splitter != 0 { q.entry_splitter = id(p.entry_splitter); }
    if off != 0.0 { q.points = beside(&p.points, off); }
    q
}

/// The road in short steps, each with the point it comes from and how far along it is.
fn steps(p: &MapPath) -> Vec<(usize, [f32; 2], f32)> {
    let mut way: Vec<(usize, [f32; 2], f32)> = vec![(0, p.points[0], 0.0)];
    for i in 1..p.points.len() {
        let (a, b) = (p.points[i - 1], p.points[i]);
        let long = ((b[0] - a[0]) * (b[0] - a[0]) + (b[1] - a[1]) * (b[1] - a[1])).sqrt();
        let parts = (long / 12.0).ceil().max(1.0) as usize;
        let from = way[way.len() - 1].2;
        for j in 1..=parts {
            let t = j as f32 / parts as f32;
            way.push((if j == parts { i } else { i - 1 }, [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], from + long * t));
        }
    }
    way
}

/// `q`, a copy of `p`, goes along `way`; what `p` keeps for each point goes with it.
fn follow(q: &mut MapPath, p: &MapPath, way: Vec<(usize, [f32; 2], f32)>) {
    let from: Vec<usize> = way.iter().map(|w| w.0).collect();
    fn pick<T: Clone>(v: &mut Vec<T>, from: &[usize], n: usize) {
        *v = if v.len() == n { from.iter().map(|&i| v[i].clone()).collect() } else { Vec::new() };
    }
    let n = p.points.len();
    pick(&mut q.points_z, &from, n);
    pick(&mut q.speeds, &from, n);
    pick(&mut q.has_id, &from, n);
    pick(&mut q.invuln, &from, n);
    pick(&mut q.moab_invuln, &from, n);
    q.leak_at = p.leak_at.and_then(|l| from.iter().position(|&i| i >= l));
    q.points = way.into_iter().map(|w| w.1).collect();
    pick(&mut q.no_target, &from, n);
}

/// Lane `q` of road `p`, `off` to its side, wanders up to `by` more to either side as it goes, its own way (`n`): the
/// lanes cross and part, so what walks them is a crowd and no column. (Both ends stay, for the roads they join.)
fn weave(q: &mut MapPath, p: &MapPath, off: f32, by: f32, n: i64) {
    let mut way = steps(p);
    let total = way[way.len() - 1].2;
    let side = beside(&way.iter().map(|w| w.1).collect::<Vec<_>>(), 1.0);
    // (A number from -1 to 1 for every eighty units, and a smooth way from one to the next.)
    let at = |k: u64| {
        let mut state = (n as u64 + 1).wrapping_mul(0xa076_1d64_78bd_642f) ^ k.wrapping_mul(0xd6e8_feb8_6659_fd93);
        (super::squads::draw(&mut state) >> 40) as f32 / 8_388_608.0 - 1.0
    };
    for (w, s) in way.iter_mut().zip(side) {
        let k = w.2 / 80.0;
        let t = k - k.floor();
        let (a, b) = (at(k as u64), at(k as u64 + 1));
        let ends = (w.2.min(total - w.2) / 60.0).clamp(0.0, 1.0);
        let o = off + (a + (b - a) * t * t * (3.0 - 2.0 * t)) * by * ends;
        w.1 = std::array::from_fn(|i| w.1[i] + (s[i] - w.1[i]) * o);
    }
    follow(q, p, way);
}

/// Way `k` of the strays along `p` (copy `n`): in its share of the road it cuts the bend that saves the most, straight
/// across the grass; where there is none it swings out beside the road, whose edge is `edge` from the middle.
fn stray(p: &MapPath, k: usize, edge: f32, n: i64) -> MapPath {
    let mut q = lane(p, 0.0, n);
    q.name = STRAY.into();
    let mut way = steps(p);
    let total = way[way.len() - 1].2;
    let share = |x: f32| total * (0.1 + 0.8 * (k as f32 + x) / STRAYS as f32);
    // (Not into or out of a tunnel.)
    let hidden = |i: usize| [&p.invuln, &p.moab_invuln].iter().any(|v| v.get(i).copied().unwrap_or(false));
    let (mut best, mut cut) = (40.0f32, None);
    for a in 0..way.len() {
        if way[a].2 < share(0.0) || way[a].2 > share(1.0) { continue; }
        for b in a + 1..way.len() {
            let along = way[b].2 - way[a].2;
            if along > 420.0 || way[b].2 > total * 0.93 || hidden(way[b].0) { break; }
            let across = ((way[b].1[0] - way[a].1[0]).powi(2) + (way[b].1[1] - way[a].1[1]).powi(2)).sqrt();
            // (A short way over the grass, and a real bend.)
            if across > 190.0 || across > along * 0.75 { continue; }
            if along - across > best { (best, cut) = (along - across, Some((a, b))); }
        }
    }
    match cut {
        Some((a, b)) => { way.drain(a + 1..b); }
        None => {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let out = beside(&way.iter().map(|w| w.1).collect::<Vec<_>>(), side * (edge + 16.0));
            let (from, long) = (share(0.2), 180.0f32.min(total * 0.12));
            for (w, o) in way.iter_mut().zip(out) {
                let t = (w.2 - from) / long;
                if (0.0..=1.0).contains(&t) && !hidden(w.0) {
                    let k = (4.0 * t * (1.0 - t) * 1.6).min(1.0);
                    w.1 = std::array::from_fn(|i| w.1[i] + (o[i] - w.1[i]) * k);
                }
            }
        }
    }
    follow(&mut q, p, way);
    // (Nothing is laid on the grass: road items and spikes keep to the road.)
    q.no_target = vec![true; q.points.len()];
    q
}

/// The line `off` to the left of `pts`: each point moved along the mean of its two sides' normals
/// (at most twice `off` at a sharp corner), so lanes keep their distance round bends.
fn beside(pts: &[[f32; 2]], off: f32) -> Vec<[f32; 2]> {
    let normal = |a: [f32; 2], b: [f32; 2]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = (dx * dx + dy * dy).sqrt();
        (l > 1e-4).then(|| [-dy / l, dx / l])
    };
    let n = pts.len();
    (0..n).map(|i| {
        let before = (0..i).rev().find_map(|j| normal(pts[j], pts[i]));
        let after = (i + 1..n).find_map(|j| normal(pts[i], pts[j]));
        let (u, v) = match (before, after) {
            (Some(u), Some(v)) => (u, v),
            (Some(u), None) | (None, Some(u)) => (u, u),
            (None, None) => return pts[i],
        };
        let m = [u[0] + v[0], u[1] + v[1]];
        let l2 = m[0] * m[0] + m[1] * m[1];
        // (The mitre: 2 / |u + v|^2 of u + v; a turn back on itself keeps the way it came.)
        let k = if l2 < 0.5 { return [pts[i][0] + u[0] * off, pts[i][1] + u[1] * off] } else { 2.0 / l2 };
        [pts[i][0] + m[0] * k * off, pts[i][1] + m[1] * k * off]
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_games_arena_is_unchanged_at_scale_one() {
        assert_eq!((scale(), x(), z(), cells()), (1.0, 150.0, 116.0, (40, 33)));
        let text = r#"{"path":[[-158,-20],[0,-20],[0,60],[158,60]],"areas":[{"type":2,"points":[[-150,-116],[150,-116],[150,116]],"height":2}]}"#;
        let mut map: MapData = serde_json::from_str(text).unwrap();
        WorldSize { scale: 1.0, lanes: 1, gap: 0.0, strays: 0, weave: 0.0 }.apply(&mut map);
        assert_eq!(map.path, vec![[-158.0, -20.0], [0.0, -20.0], [0.0, 60.0], [158.0, 60.0]]);
        assert_eq!((map.areas[0].points[2], map.areas[0].height, map.paths.len()), ([150.0, 116.0], 2.0, 0));
    }
    #[test]
    fn lanes_keep_their_distance_round_a_corner() {
        let mut map: MapData = serde_json::from_str(r#"{"path":[[-158,-20],[0,-20],[0,60],[158,60]],"areas":[]}"#).unwrap();
        WorldSize { scale: 4.0, lanes: 5, gap: 9.0, strays: 0, weave: 0.0 }.apply(&mut map);
        assert_eq!(map.paths.len(), 8);
        let ids: std::collections::HashSet<i64> = map.paths.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), 8, "each lane is its own route");
        map.paths.truncate(5);
        // Corner (0, -80): the outermost lanes pass 18 either side of it on both legs.
        let mut corner: Vec<[f32; 2]> = map.paths.iter().map(|p| p.points[1]).collect();
        corner.sort_by(|a, b| a[0].total_cmp(&b[0]));
        assert_eq!(corner[0], [-18.0, -62.0]);
        assert_eq!(corner[4], [18.0, -98.0]);
        // The strays' ways: the same ends, and one cuts the corner.
        let mut map: MapData = serde_json::from_str(r#"{"path":[[-158,-20],[0,-20],[0,60],[158,60]],"areas":[]}"#).unwrap();
        WorldSize { scale: 4.0, lanes: 5, gap: 9.0, strays: 6, weave: 0.0 }.apply(&mut map);
        let long = |p: &MapPath| p.points.windows(2).map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt()).sum::<f32>();
        let ways: Vec<&MapPath> = map.paths.iter().filter(|p| p.name == STRAY).collect();
        assert_eq!((ways.len(), map.paths.len()), (4, 12));
        // Blimps have straight ways of their own, the first down the middle.
        let big: Vec<&MapPath> = map.paths.iter().filter(|p| p.name == BIG).collect();
        assert_eq!((big.len(), &big[0].points), (3, &map.path));
        assert!(ways.iter().all(|w| w.points[0] == map.path[0] && w.points.last() == map.path.last()));
        assert!(ways.iter().any(|w| long(w) < 1584.0 - 40.0) && ways.iter().all(|w| long(w) > 1584.0 - 230.0), "{:?}", ways.iter().map(|w| long(w)).collect::<Vec<_>>());
        // Weaving lanes keep their ends and stay near the road.
        let mut woven: MapData = serde_json::from_str(r#"{"path":[[-158,-20],[0,-20],[0,60],[158,60]],"areas":[]}"#).unwrap();
        WorldSize { scale: 4.0, lanes: 5, gap: 9.0, strays: 0, weave: 10.0 }.apply(&mut woven);
        for (w, l) in woven.paths.iter().zip(&map.paths).take(5) {
            assert_eq!(w.points[0], l.points[0]);
            let ys: Vec<f32> = w.points.iter().filter(|q| q[0] < -40.0 && q[1] < 0.0).map(|q| q[1] - l.points[0][1]).collect();
            assert!(ys.iter().all(|y| y.abs() <= 10.1) && ys.iter().any(|y| y.abs() > 2.0), "{ys:?}");
        }
        map.paths.truncate(5);
        // Lanes sent one after the other aren't neighbours.
        assert!(map.paths.windows(2).all(|w| (w[0].points[0][1] - w[1].points[0][1]).abs() > 9.5));
    }
}
