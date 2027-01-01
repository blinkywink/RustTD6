//! Every path segment by its distance from the exit (`Game::seg_until_leak`), the order an attack's First and
//! Last brackets are sorted in. It is the same for every tower, so it is sorted once and each attack takes the
//! segments in its range out of it, instead of sorting them itself every step.

use super::{FastMap, Shared, area_list::Stamp, seg_rank::SegRank};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

/// Attacks remembered at most: past it they all start anew.
const CAP: usize = 4096;
/// How an attack sorts its segments: by the distance from the exit (First, Last) or from the tower (Close: `List.Sort`; an
/// air unit's: stable).
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum By { First, Last, Close, CloseAir }
/// What an attack asked: the order, from where, how far.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Asked(By, [u32; 3]);
impl Asked {
    pub(crate) fn new(by: By, pos: [f32; 2], reach: f32) -> Asked {
        Asked(by, [pos[0].to_bits(), pos[1].to_bits(), reach.to_bits()])
    }
}
/// The attack asking: tower, attack, hand.
type Who = (u64, usize, bool);
/// The map's segments and which of them can be targeted.
type Map = (Shared<Vec<Vec<[f32; 2]>>>, Shared<Vec<Vec<bool>>>);

/// Which segments an attack sees from where it stands past the areas in the way, as they are asked for (`Game::eye_clear`): by path
/// and segment 0 not yet, 1 not, 2 seen.
pub(crate) type Sight = Arc<Vec<Vec<AtomicU8>>>;
/// `known`, or `work`ed out and kept.
pub(crate) fn sees(sight: Option<&Sight>, pi: usize, k: usize, work: impl FnOnce() -> bool) -> bool {
    let Some(slot) = sight.and_then(|s| s.get(pi)).and_then(|s| s.get(k)) else { return work() };
    match slot.load(Relaxed) {
        0 => {
            let v = work();
            slot.store(1 + v as u8, Relaxed);
            v
        }
        v => v == 2,
    }
}

#[derive(Default)]
struct Sights {
    /// What each attack looked from last (place, eye: bits), and what it sees from the second time on.
    by: FastMap<Who, ([u32; 6], Option<Sight>)>,
    /// The segments and areas they are of.
    of: Option<(Shared<Vec<Vec<[f32; 2]>>>, Stamp)>,
}

#[derive(Default)]
pub(crate) struct SegOrder {
    sights: std::cell::RefCell<Sights>,
    /// What the order was made from, by path: the leak distance, the path's length, its segments.
    from: Vec<(Option<u32>, u32, usize)>,
    /// (path, segment, distance from the exit), nearest first; equal ones by path, then segment.
    pub(crate) order: Vec<(u8, usize, f32)>,
    /// What each attack asked last, and its places from the second time on: they only change with
    /// `order`, the question and the map, so a tower that stands still doesn't look through every segment every step.
    ranks: FastMap<Who, (Asked, Option<Arc<SegRank>>)>,
    /// The map they are of. (Held, so a change makes another list of it.)
    of: Option<Map>,
}

/// A copy starts empty: it is made again when asked for, and the drawing's copy of the game never asks.
impl Clone for SegOrder {
    fn clone(&self) -> Self {
        SegOrder::default()
    }
}

impl SegOrder {
    /// `paths`: each path's leak distance (None: no such track), length and number of segments.
    /// `until_leak(path, segment)` is only asked when they have changed; it may depend on nothing else.
    pub(crate) fn refresh(&mut self, paths: impl Iterator<Item = (Option<f32>, f32, usize)>, until_leak: impl Fn(usize, usize) -> f32) {
        let (mut n, mut same) = (0, true);
        for (leak, len, segs) in paths {
            let e = (leak.map(f32::to_bits), len.to_bits(), segs);
            if self.from.get(n) != Some(&e) {
                same = false;
                self.from.truncate(n);
                self.from.push(e);
            }
            n += 1;
        }
        if same && n == self.from.len() {
            return;
        }
        self.from.truncate(n);
        self.ranks.clear();
        self.order.clear();
        for (pi, e) in self.from.iter().enumerate() {
            self.order.extend((0..e.2).map(|k| (pi as u8, k, until_leak(pi, k))));
        }
        // (Stable, as the attack's own sort was: what is left of it for some of the segments is their own order.)
        self.order.sort_by(|a, b| a.2.total_cmp(&b.2));
    }

    /// What `who` sees, looking from `from`; None the first time it looks from there: one that moves all the time keeps nothing.
    pub(crate) fn sight(&self, who: Who, from: [u32; 6], segs: &Shared<Vec<Vec<[f32; 2]>>>, areas: Stamp) -> Option<Sight> {
        let kept = &mut *self.sights.borrow_mut();
        if !kept.of.as_ref().is_some_and(|(s, a)| s.same(segs) && *a == areas) {
            kept.by.clear();
            kept.of = Some((segs.clone(), areas));
        }
        if kept.by.len() >= CAP && !kept.by.contains_key(&who) {
            kept.by.clear();
        }
        let Some(e) = kept.by.get_mut(&who).filter(|e| e.0 == from) else {
            kept.by.insert(who, (from, None));
            return None;
        };
        if e.1.is_none() {
            // (The second time.)
            let new: Vec<Vec<AtomicU8>> = segs.iter().map(|s| s.iter().map(|_| AtomicU8::new(0)).collect()).collect();
            e.1 = Some(Arc::new(new));
        }
        e.1.clone()
    }

    /// The places `who` was given for the same question on the same map; else whether it asked the same the last time
    /// (then what it gets now is kept: `keep`).
    pub(crate) fn known(&mut self, who: Who, asked: Asked, segs: &Shared<Vec<Vec<[f32; 2]>>>, open: &Shared<Vec<Vec<bool>>>) -> Result<Arc<SegRank>, bool> {
        if !self.of.as_ref().is_some_and(|(s, o)| s.same(segs) && o.same(open)) {
            self.ranks.clear();
            self.of = Some((segs.clone(), open.clone()));
        }
        match self.ranks.get(&who) {
            Some((a, Some(r))) if *a == asked => Ok(r.clone()),
            Some((a, None)) => Err(*a == asked),
            _ => Err(false),
        }
    }

    /// `rank` is the answer `known` didn't have; `again` what it said.
    pub(crate) fn keep(&mut self, who: Who, asked: Asked, again: bool, rank: SegRank) -> Arc<SegRank> {
        let r = Arc::new(rank);
        if self.ranks.len() >= CAP {
            self.ranks.clear();
        }
        self.ranks.insert(who, (asked, again.then(|| r.clone())));
        r
    }

    /// The places of the segments in `reach` of `pos` (of those that can be targeted), nearest the exit first, or furthest
    /// (`last`). `refresh` first.
    pub(crate) fn brackets(&mut self, who: Who, pos: [f32; 2], reach: f32, last: bool, segs: &Shared<Vec<Vec<[f32; 2]>>>, open: &Shared<Vec<Vec<bool>>>) -> Arc<SegRank> {
        let asked = Asked::new(if last { By::Last } else { By::First }, pos, reach);
        let again = match self.known(who, asked, segs, open) {
            Ok(r) => return r,
            Err(again) => again,
        };
        let mut own: Vec<(u8, usize, f32)> = self.order.iter().filter(|s| {
            let (pi, k) = (s.0 as usize, s.1);
            open.get(pi).and_then(|v| v.get(k)).copied().unwrap_or(false)
                && segs[pi].get(k).is_some_and(|q| (q[0] - pos[0]).powi(2) + (q[1] - pos[1]).powi(2) <= reach * reach)
        }).copied().collect();
        if last {
            own.reverse();
        }
        self.keep(who, asked, again, SegRank::new(&own, segs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_of_it_is_that_part_sorted() {
        // Two paths of one length (equal distances) and a longer one; then a path's length changes.
        let mut o = SegOrder::default();
        for lens in [[70.0f32, 70.0, 105.0], [70.0, 84.0, 105.0], [70.0, 84.0, 105.0]] {
            let until = |p: usize, k: usize| lens[p] - (k as f32 * 7.0 + 3.5);
            let n = |p: usize| (lens[p] / 7.0) as usize;
            o.refresh((0..3).map(|p| (Some(lens[p]), lens[p], n(p))), until);
            let keep = |p: usize, k: usize| (p * 5 + k * 3) % 4 != 0;
            let mut own: Vec<(u8, usize, f32)> = (0..3).flat_map(|p| (0..n(p)).map(move |k| (p, k))).filter(|&(p, k)| keep(p, k)).map(|(p, k)| (p as u8, k, until(p, k))).collect();
            own.sort_by(|a, b| a.2.total_cmp(&b.2));
            let part: Vec<_> = o.order.iter().copied().filter(|s| keep(s.0 as usize, s.1)).collect();
            assert_eq!(part, own);
        }
        o.refresh((0..1).map(|_| (Some(7.0), 7.0, 1)), |_, _| 3.5);
        assert_eq!(o.order, vec![(0, 0, 3.5)]);
    }

    #[test]
    fn a_sight_is_of_one_place_and_one_map() {
        let segs: Shared<Vec<Vec<[f32; 2]>>> = vec![vec![[0.0; 2]; 5]; 2].into();
        let (o, areas) = (SegOrder::default(), Stamp::default());
        let (a, b) = ([1u32; 6], [2u32; 6]);
        let who = (7, 0, false);
        assert!(o.sight(who, a, &segs, areas).is_none(), "nothing kept for a first look");
        let s = o.sight(who, a, &segs, areas);
        assert!(!sees(s.as_ref(), 1, 3, || false) && sees(s.as_ref(), 0, 3, || true));
        let s = o.sight(who, a, &segs, areas);
        assert!(!sees(s.as_ref(), 1, 3, || true) && sees(s.as_ref(), 0, 3, || false), "asked again");
        assert!(sees(s.as_ref(), 1, 9, || true) && !sees(s.as_ref(), 9, 0, || false), "past the list: worked out");
        assert!(o.sight(who, b, &segs, areas).is_none(), "another place");
        assert!(o.sight(who, a, &segs, areas).is_none(), "and back");
        assert!(o.sight(who, a, &segs, areas).is_some());
        assert!(o.sight(who, a, &segs, Stamp::default()).is_none(), "the areas changed");
        assert!(o.sight(who, a, &segs.to_vec().into(), areas).is_none(), "the segments changed");
    }

    #[test]
    fn remembered_places_are_the_ones_made_anew() {
        let mut segs: Shared<Vec<Vec<[f32; 2]>>> = (0..3).map(|p| (0..40).map(|k| [k as f32 * 7.0, p as f32 * 30.0]).collect()).collect::<Vec<Vec<_>>>().into();
        let mut open: Shared<Vec<Vec<bool>>> = vec![vec![true; 40]; 3].into();
        let mut kept = SegOrder::default();
        for step in 0..12 {
            // (A tunnel closes, a path is added, the exits move.)
            if step == 5 { open[1][9] = false; }
            if step == 8 { segs.push(vec![[50.0, 50.0]; 12]); open.push(vec![true; 12]); }
            let len = if step < 10 { 280.0 } else { 270.0 };
            for (t, pos) in [(1u64, [60.0f32, 20.0]), (2, [100.0 + step as f32, 40.0])] {
                for (reach, last) in [(50.0f32, false), (50.0, true), (if step > 3 { 80.0 } else { 70.0 }, false), (0.1, false)] {
                    let paths = || segs.iter().map(|s| (Some(len), len, s.len())).collect::<Vec<_>>().into_iter();
                    let until = |_: usize, k: usize| len - (k as f32 * 7.0 + 3.5);
                    kept.refresh(paths(), until);
                    let mut new = SegOrder::default();
                    new.refresh(paths(), until);
                    let who = (t, reach as usize, last);
                    let (a, b) = (kept.brackets(who, pos, reach, last, &segs, &open), new.brackets(who, pos, reach, last, &segs, &open));
                    assert_eq!(a.is_empty(), b.is_empty());
                    for p in 0..5 { for k in 0..45 { assert_eq!(a.get(p, k), b.get(p, k), "step {step} tower {t} path {p} segment {k}"); } }
                }
            }
        }
    }
}
