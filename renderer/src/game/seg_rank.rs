//! The place of each path segment in an attack's bracket order (`towers_phase`): a table by path and
//! segment instead of a hash map, which was filled anew for every attack of every step.

/// (path, segment) -> place in the order it was made from.
#[derive(Default)]
pub struct SegRank {
    /// Where each path's segments start in `rank`.
    start: Vec<u32>,
    /// u32::MAX: not in the order.
    rank: Vec<u32>,
    empty: bool,
}

impl SegRank {
    pub fn none() -> SegRank {
        SegRank { empty: true, ..Default::default() }
    }

    /// `segs` in order; `track_segs`: every path's segments (for their numbers only).
    pub fn new<T>(segs: &[(u8, usize, f32)], track_segs: &[Vec<T>]) -> SegRank {
        if segs.is_empty() {
            return SegRank::none();
        }
        let mut start = Vec::with_capacity(track_segs.len() + 1);
        let mut n = 0u32;
        start.push(0);
        for s in track_segs {
            n += s.len() as u32;
            start.push(n);
        }
        let mut rank = vec![u32::MAX; n as usize];
        for (r, s) in segs.iter().enumerate() {
            rank[start[s.0 as usize] as usize + s.1] = r as u32;
        }
        SegRank { start, rank, empty: false }
    }

    pub fn is_empty(&self) -> bool {
        self.empty
    }

    pub fn get(&self, path: u8, seg: usize) -> Option<usize> {
        let (p, seg) = (path as usize, seg);
        let (a, b) = (*self.start.get(p)? as usize, *self.start.get(p + 1)? as usize);
        let r = *self.rank.get(a..b)?.get(seg)?;
        (r != u32::MAX).then_some(r as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_as_a_map() {
        let paths = [vec![(); 4], vec![], vec![(); 3]];
        let segs = [(2u8, 1usize, 0.0f32), (0, 3, 1.0), (0, 0, 2.0), (2, 2, 2.0)];
        let map: std::collections::HashMap<(u8, usize), usize> = segs.iter().enumerate().map(|(r, s)| ((s.0, s.1), r)).collect();
        let t = SegRank::new(&segs, &paths);
        assert!(!t.is_empty());
        for p in 0..5u8 {
            for k in 0..6 {
                assert_eq!(t.get(p, k), map.get(&(p, k)).copied(), "path {p} segment {k}");
            }
        }
        assert!(SegRank::new(&[], &paths).is_empty() && SegRank::none().get(0, 0).is_none());
    }
}
