//! `Game::fact_new`: the factory objects made new in the pop at hand, as a list that also knows
//! how often each object is on it. A pool object taken again is struck off the list (`remove_all`),
//! which most aren't on: without the count every such take scanned the whole list (a BAD flood's
//! worst steps make thousands of objects).

#[derive(Clone, Default, rrbtd6_snap::Snap)]
pub(crate) struct ObjList {
    list: Vec<u32>,
    /// By object: its entries in `list`.
    on: Vec<u32>,
}

impl ObjList {
    pub(crate) fn push(&mut self, o: u32) {
        if self.on.len() <= o as usize {
            self.on.resize(o as usize + 1, 0);
        }
        self.on[o as usize] += 1;
        self.list.push(o);
    }

    pub(crate) fn clear(&mut self) {
        for &o in &self.list {
            self.on[o as usize] = 0;
        }
        self.list.clear();
    }

    /// Every entry of `o` goes, the others keeping their order.
    pub(crate) fn remove_all(&mut self, o: u32) {
        if self.on.get(o as usize).is_some_and(|&n| n != 0) {
            self.list.retain(|&x| x != o);
            self.on[o as usize] = 0;
        }
    }

    /// The first entry of `o` goes, the last taking its place; false when there is none.
    pub(crate) fn swap_remove_one(&mut self, o: u32) -> bool {
        if self.on.get(o as usize).is_none_or(|&n| n == 0) {
            return false;
        }
        let Some(n) = self.list.iter().position(|&x| x == o) else { return false };
        self.list.swap_remove(n);
        self.on[o as usize] -= 1;
        true
    }
}
