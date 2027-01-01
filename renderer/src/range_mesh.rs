//! The range display's shape (VERIFIED-DECOMP 58.2, InputManager.GetRangeMeshes @0x1812c2310): the tower's circle, drawn in
//! the "invalid" colour behind the map's blockers (RangeMesh.GetMeshStatically @0x181374f20, `spokes`), and for a tower that
//! shoots across the map (TowerModel.isGlobalRange) also everything on the map it can't see (GlobalRangeMesh
//! .CalculateVisibilityPolygon @0x1813693c0, `hidden`). TowerModel.ignoreBlockers: neither.
//! STAND-IN: areas switched off (AreaModel.isDisabled) are left out as in the simulation; the game's two loops don't ask.
use crate::data::Area;
use crate::game::world;

/// How far past Constants.worldXMin/Max and worldZMin/Max the global mesh reaches.
const PAST: f32 = 75.0;

/// One line from the tower outwards: its direction, how far it is clear, and whether a wall ends it there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spoke {
    pub dir: [f32; 2],
    pub clear: f32,
    pub blocked: bool,
}

/// What `render3d::range_display` draws: the circle's spokes in order round the tower (closed), and the hidden ground as pairs
/// (where the view ends, the edge of the world behind it), in order too.
#[derive(Clone, Default)]
pub struct Shape {
    pub spokes: Vec<Spoke>,
    pub hidden: Vec<([f32; 2], [f32; 2])>,
}

fn standing(areas: &[Area], z: f32) -> impl Iterator<Item = &Area> {
    areas.iter().filter(move |a| a.is_blocker && !a.is_disabled && a.height > z && a.points.len() > 1)
}

/// Math.FindSideOfLineFromPoint (@0x18125e3c0) of `p` is negative: right of a -> b in the game's frame, whose y runs the
/// other way, so left of it here. The blockers' rings run so that this is their outside.
fn outside(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> bool {
    (p[1] - a[1]) * (b[0] - a[0]) - (p[0] - a[0]) * (b[1] - a[1]) > 0.0
}

/// Where the line from `o` along `d` (any length) crosses a - b, in lengths of `d`.
fn crossing(o: [f32; 2], d: [f32; 2], a: [f32; 2], b: [f32; 2]) -> Option<f32> {
    let e = [b[0] - a[0], b[1] - a[1]];
    let den = d[0] * e[1] - d[1] * e[0];
    if den.abs() < 1e-6 {
        return None;
    }
    let g = [a[0] - o[0], a[1] - o[1]];
    let (t, u) = ((g[0] * e[1] - g[1] * e[0]) / den, (g[0] * d[1] - g[1] * d[0]) / den);
    (t >= 0.0 && (0.0..=1.0).contains(&u)).then_some(t)
}

/// RangeMesh.GetMeshStatically: a spoke every 8 degrees, and two (a thousandth of a degree apart) at each corner of a wall
/// where the view past it opens or closes; each ends at the nearest wall (CheckLine @0x181374ab0).
pub fn spokes(areas: &[Area], at: [f32; 2], z: f32, range: f32, through: bool) -> Vec<Spoke> {
    // Map.GetBlockerWallsInRange (@0x181297f80): the edges in range that face the tower, or follow one that does.
    let (mut walls, mut corners) = (Vec::new(), Vec::new());
    for a in standing(areas, z).filter(|_| !through) {
        let n = a.points.len();
        for i in 0..n {
            let (prev, p, next) = (a.points[(i + n - 1) % n], a.points[i], a.points[(i + 1) % n]);
            let (d, l) = ([next[0] - p[0], next[1] - p[1]], [at[0] - p[0], at[1] - p[1]]);
            let k = ((l[0] * d[0] + l[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-9)).clamp(0.0, 1.0);
            let c = [l[0] - d[0] * k, l[1] - d[1] * k];
            if c[0] * c[0] + c[1] * c[1] > range * range {
                continue;
            }
            let (this, before) = (outside(at, p, next), outside(at, prev, p));
            if !this && !before {
                continue;
            }
            walls.push((p, next));
            // (BlockerWall.side is not 0, or its internalAngle.)
            if this != before || outside(next, prev, p) {
                corners.push((p[1] - at[1]).atan2(p[0] - at[0]).rem_euclid(std::f32::consts::TAU));
            }
        }
    }
    let mut angles: Vec<f32> = (0..45).map(|k| (k as f32 * 8.0).to_radians()).collect();
    for c in corners {
        angles.extend([c - 0.001f32.to_radians(), c]);
    }
    angles.sort_by(f32::total_cmp);
    angles
        .into_iter()
        .map(|a| {
            let dir = [a.cos(), a.sin()];
            let hit = walls.iter().filter_map(|w| crossing(at, dir, w.0, w.1)).filter(|&t| t <= range).fold(f32::MAX, f32::min);
            Spoke { dir, clear: hit.min(range), blocked: hit <= range }
        })
        .collect()
}

/// CalculateVisibilityPolygonPointsJob.Execute (@0x1813647a0): three lines past the start of every wall, each from the first
/// wall it meets to the edge of the world. An area that `doesNotHighlight` is no wall here.
pub fn hidden(areas: &[Area], at: [f32; 2], z: f32) -> Vec<([f32; 2], [f32; 2])> {
    let mut walls = Vec::new();
    for a in standing(areas, z).filter(|a| !a.does_not_highlight) {
        walls.extend((0..a.points.len()).map(|i| (a.points[i], a.points[(i + 1) % a.points.len()])));
    }
    let (x, y) = (world::x() + PAST, world::z() + PAST);
    let world = [([-x, -y], [x, -y]), ([x, -y], [x, y]), ([x, y], [-x, y]), ([-x, y], [-x, -y])];
    walls.extend(world);
    let mut out: Vec<(f32, [f32; 2], [f32; 2])> = Vec::with_capacity(walls.len() * 3);
    for w in &walls {
        let a = (w.0[1] - at[1]).atan2(w.0[0] - at[0]);
        for k in [-1e-4f32, 0.0, 1e-4] {
            let d = [(a + k).cos(), (a + k).sin()];
            let near = |walls: &[([f32; 2], [f32; 2])]| walls.iter().filter_map(|w| crossing(at, d, w.0, w.1)).fold(f32::MAX, f32::min);
            let (t, far) = (near(&walls), near(&world));
            if far < f32::MAX {
                let p = |t: f32| [at[0] + d[0] * t, at[1] + d[1] * t];
                out.push((d[1].atan2(d[0]), p(t), p(far)));
            }
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.into_iter().map(|o| (o.1, o.2)).collect()
}

/// The display of a tower at `at`; kept while nothing about it changes (a map can have 500 walls).
pub fn shape(areas: &[Area], at: [f32; 2], z: f32, range: f32, through: bool, global: bool) -> std::rc::Rc<Shape> {
    use std::hash::{Hash, Hasher};
    thread_local!(static LAST: std::cell::RefCell<Vec<(u64, std::rc::Rc<Shape>)>> = const { std::cell::RefCell::new(Vec::new()) });
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (at.map(f32::to_bits), z.to_bits(), range.to_bits(), through, global).hash(&mut h);
    if !through {
        for a in standing(areas, z) {
            (a.points.len(), a.height.to_bits(), a.points[0].map(f32::to_bits), a.points[1].map(f32::to_bits)).hash(&mut h);
        }
    }
    let key = h.finish();
    LAST.with_borrow_mut(|last| {
        if let Some(s) = last.iter().find(|s| s.0 == key) {
            return s.1.clone();
        }
        let s = std::rc::Rc::new(Shape {
            spokes: spokes(areas, at, z, range, through),
            hidden: if global && !through { hidden(areas, at, z) } else { Vec::new() },
        });
        if last.len() >= 4 {
            last.remove(0);
        }
        last.push((key, s.clone()));
        s
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 10 x 10 block 20 to the right, its ring running as the maps' do (clockwise here).
    fn block(height: f32) -> Vec<Area> {
        vec![Area { is_blocker: true, height, points: vec![[20.0, -5.0], [20.0, 5.0], [30.0, 5.0], [30.0, -5.0]], ..Default::default() }]
    }

    #[test]
    fn a_wall_cuts_the_circle_behind_it() {
        let s = spokes(&block(10.0), [0.0, 0.0], 0.0, 40.0, false);
        let right = s.iter().find(|s| s.dir == [1.0, 0.0]).unwrap();
        assert!(right.blocked && (right.clear - 20.0).abs() < 1e-3, "{right:?}");
        assert!(s.iter().filter(|s| s.dir[0] < 0.5).all(|s| !s.blocked && s.clear == 40.0));
        // The near corners at 14.04 degrees each open a spoke pair: blocked on one side of it only.
        let corner = 5.0f32.atan2(20.0);
        let near: Vec<bool> = s.iter().filter(|s| (s.dir[1].atan2(s.dir[0]).abs() - corner).abs() < 1e-3).map(|s| s.blocked).collect();
        assert_eq!(near.len(), 4, "{near:?}");
        assert!(near.contains(&true) && s.windows(2).all(|w| w[0].dir != w[1].dir));
    }

    #[test]
    fn nothing_is_in_the_way_of_a_higher_tower_or_one_that_ignores_blockers() {
        for s in [spokes(&block(10.0), [0.0, 0.0], 10.0, 40.0, false), spokes(&block(10.0), [0.0, 0.0], 0.0, 40.0, true)] {
            assert!(s.len() == 45 && s.iter().all(|s| !s.blocked));
        }
        // Out of range: a plain circle again.
        assert_eq!(spokes(&block(10.0), [0.0, 0.0], 0.0, 19.0, false).len(), 45);
    }

    #[test]
    fn a_global_tower_marks_what_it_cannot_see() {
        let area = |h: &[([f32; 2], [f32; 2])]| {
            let cross = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() / 2.0;
            (0..h.len()).map(|i| (h[i], h[(i + 1) % h.len()])).map(|(a, b)| cross(a.0, a.1, b.1) + cross(a.0, b.1, b.0)).sum::<f32>()
        };
        // Behind the block to the edge of the world at 225: a wedge of half width 1/4, less the near triangle.
        let want = 225.0 * 225.0 / 4.0 - 20.0 * 5.0;
        let got = area(&hidden(&block(10.0), [0.0, 0.0], 0.0));
        assert!((got / want - 1.0).abs() < 0.01, "{got} {want}");
        assert!(area(&hidden(&block(10.0), [0.0, 0.0], 10.0)) < 1.0);
        let mut quiet = block(10.0);
        quiet[0].does_not_highlight = true;
        assert!(area(&hidden(&quiet, [0.0, 0.0], 0.0)) < 1.0);
    }
}
