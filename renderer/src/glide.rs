//! Movement between two simulation steps, as the game draws it (UnityDisplayNode.SetPosition, VERIFIED-DISASM 58.2 @0x18187eec0): a display
//! stands at its simulated place + its speed over the last step x the time left over since that step. At 60 frames a second and speed 1 that is
//! a fixed shift; on a faster screen it is what makes movement smooth. RRBTD6_NO_GLIDE: the steps' own places.
//!
//! The places are moved in the game the world is drawn from, for the drawing only: `shift` before it, `restore` after it. Places only: no
//! simulation runs in between, and `restore` puts the saved values back, so nothing is added to and taken off a float.

use crate::game::Game;
use std::collections::HashMap;

#[derive(Clone, Copy)]
struct Node {
    at: [f32; 3],
    /// Units a second.
    v: [f32; 3],
    frame: u64,
}

#[derive(Default)]
pub struct Glide {
    nodes: HashMap<(u8, u64), Node>,
    saved: Vec<[f32; 3]>,
    frame: u64,
    step: u64,
    off: bool,
}

/// The new speed after `n` steps moved the display from `old.at` to `at` (SetPosition's second half).
fn speed(old: &Node, at: [f32; 3], n: u64) -> [f32; 3] {
    let d = [0, 1, 2].map(|i| at[i] - old.at[i]);
    let sq = |a: [f32; 3]| a[0] * a[0] + a[1] * a[1] + a[2] * a[2];
    if sq(d) < 1e-10 {
        return [0.0; 3];
    }
    let v = d.map(|d| d * 60.0 / n as f32);
    let (was, now) = (sq(old.v), sq(v));
    let dot = v[0] * old.v[0] + v[1] * old.v[1] + v[2] * old.v[2];
    // (A jump or a turn back: it stands for this step.)
    if was > 0.0 && ((now - was).abs() > 2.0 * was || dot < 0.0) { [0.0; 3] } else { v }
}

/// Every place that moves, always in the same order: (kind, id), [x, y, height].
fn each(game: &mut Game, mut f: impl FnMut((u8, u64), &mut [f32; 2], Option<&mut f32>)) {
    for b in &mut game.bloons {
        f((0, b.id), &mut b.pos, None);
    }
    for p in &mut game.projectiles {
        f((1, p.uid), &mut p.pos, Some(&mut p.z));
    }
    for t in &mut game.towers {
        f((2, t.id), &mut t.pos, None);
        if let Some(a) = &mut t.air {
            f((3, t.id), &mut a.pos, Some(&mut a.height));
        }
        if let Some(h) = &mut t.hover {
            f((4, t.id), &mut h.pos, Some(&mut h.z));
        }
    }
}

impl Glide {
    pub fn new() -> Glide {
        Glide { off: std::env::var_os("RRBTD6_NO_GLIDE").is_some(), ..Default::default() }
    }

    /// `left`: seconds since the step `game` shows.
    pub fn shift(&mut self, game: &mut Game, left: f32) {
        if self.off {
            return;
        }
        let left = left.clamp(0.0, 1.0 / 60.0);
        if game.sim_elapsed < self.step {
            self.nodes.clear();
        }
        let n = game.sim_elapsed.saturating_sub(self.step);
        self.step = game.sim_elapsed;
        self.frame += 1;
        let (nodes, saved, frame) = (&mut self.nodes, &mut self.saved, self.frame);
        saved.clear();
        each(game, |key, xy, z| {
            let at = [xy[0], xy[1], z.as_ref().map_or(0.0, |z| **z)];
            saved.push(at);
            let node = nodes.entry(key).or_insert(Node { at, v: [0.0; 3], frame });
            node.frame = frame;
            if left > 0.0 {
                *xy = [at[0] + node.v[0] * left, at[1] + node.v[1] * left];
                if let Some(z) = z {
                    *z = at[2] + node.v[2] * left;
                }
            }
            if n > 0 {
                node.v = speed(node, at, n);
                node.at = at;
            }
        });
        if n > 0 {
            nodes.retain(|_, n| n.frame == frame);
        }
    }

    /// A bloon's simulated place while `shift` holds (its display turns by that one).
    pub fn bloon(&self, id: u64) -> Option<[f32; 2]> {
        self.nodes.get(&(0, id)).filter(|_| !self.off).map(|n| [n.at[0], n.at[1]])
    }

    /// The simulated places again. A no-op when `shift` hasn't run since.
    pub fn restore(&mut self, game: &mut Game) {
        if self.saved.is_empty() {
            return;
        }
        let mut i = 0;
        let saved = std::mem::take(&mut self.saved);
        each(game, |_, xy, z| {
            if let Some(at) = saved.get(i) {
                *xy = [at[0], at[1]];
                if let Some(z) = z {
                    *z = at[2];
                }
            }
            i += 1;
        });
        debug_assert_eq!(i, saved.len());
    }

    /// The shifted game was a copy that is gone (the steps ran on the sim thread).
    pub fn forget(&mut self) {
        self.saved.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_follows_set_position() {
        let node = |v| Node { at: [10.0, 0.0, 0.0], v, frame: 0 };
        assert_eq!(speed(&node([0.0; 3]), [11.0, 0.0, 0.0], 1), [60.0, 0.0, 0.0]);
        assert_eq!(speed(&node([60.0, 0.0, 0.0]), [12.0, 0.0, 0.0], 2), [60.0, 0.0, 0.0]);
        // Standing, turned back, far quicker than before.
        assert_eq!(speed(&node([60.0, 0.0, 0.0]), [10.0, 0.0, 0.0], 1), [0.0; 3]);
        assert_eq!(speed(&node([60.0, 0.0, 0.0]), [9.0, 0.0, 0.0], 1), [0.0; 3]);
        assert_eq!(speed(&node([60.0, 0.0, 0.0]), [40.0, 0.0, 0.0], 1), [0.0; 3]);
    }
}
