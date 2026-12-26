//! Every path segment by its distance from the exit (`Game::seg_until_leak`), the order an attack's First and
//! Last brackets are sorted in. It is the same for every tower, so it is sorted once and each attack takes the
//! segments in its range out of it, instead of sorting them itself every step.

#[derive(Clone, Default)]
pub(crate) struct SegOrder {
    /// What the order was made from, by path: the leak distance, the path's length, its segments.
    from: Vec<(Option<u32>, u32, usize)>,
    /// (path, segment, distance from the exit), nearest first; equal ones by path, then segment.
    pub(crate) order: Vec<(u8, usize, f32)>,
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
        self.order.clear();
        for (pi, e) in self.from.iter().enumerate() {
            self.order.extend((0..e.2).map(|k| (pi as u8, k, until_leak(pi, k))));
        }
        // (Stable, as the attack's own sort was: what is left of it for some of the segments is their own order.)
        self.order.sort_by(|a, b| a.2.total_cmp(&b.2));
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
}
