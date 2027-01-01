//! `Game::areas`: the map's areas with a memo of the two pure questions asked about them over and
//! over (every step, per tower and path segment in late rounds): `Game::line_clear` and
//! `Game::terrain_height`. Their answers depend on the areas and the arguments alone, so any write
//! to the list (every one goes through `DerefMut`) starts the memo afresh. A copy starts empty, and
//! a co-op snapshot leaves it out. `RRBTD6_NO_AREAMEMO=1`: every question worked out again.

use super::{Area, FxHasher};
use std::collections::HashMap;
use std::hash::BuildHasherDefault;
use std::sync::Mutex;

/// Entries kept: a moving tower asks from a new place every frame, so the memo is emptied rather
/// than grown past this.
const CAP: usize = 1 << 16;

#[derive(Default)]
struct Answers {
    /// line_clear by (from, z, to) bits.
    line: HashMap<[u32; 5], bool, BuildHasherDefault<FxHasher>>,
    /// terrain_height by (p bits, skip_input_blocking).
    height: HashMap<[u32; 3], f32, BuildHasherDefault<FxHasher>>,
}

#[derive(Default)]
struct Memo(Mutex<Answers>);
impl Clone for Memo {
    fn clone(&self) -> Self {
        Memo::default()
    }
}

/// Which list this is: every write to one gives it a number no other had. (A copy has its list's: the areas are the same.)
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Stamp(u64);
impl Default for Stamp {
    fn default() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        Stamp(NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }
}

#[derive(Clone, Default, rrbtd6_snap::Snap)]
pub(crate) struct AreaList {
    list: Vec<Area>,
    #[snap(skip = "only tells one list from another")]
    stamp: Stamp,
    #[snap(skip = "answers worked out from the list")]
    memo: Memo,
}

impl From<Vec<Area>> for AreaList {
    fn from(list: Vec<Area>) -> Self {
        AreaList { list, stamp: Stamp::default(), memo: Memo::default() }
    }
}

impl std::ops::Deref for AreaList {
    type Target = Vec<Area>;
    fn deref(&self) -> &Vec<Area> {
        &self.list
    }
}

impl std::ops::DerefMut for AreaList {
    fn deref_mut(&mut self) -> &mut Vec<Area> {
        let a = self.memo.0.get_mut().unwrap_or_else(|e| e.into_inner());
        if !a.line.is_empty() {
            a.line.clear();
        }
        if !a.height.is_empty() {
            a.height.clear();
        }
        self.stamp = Stamp::default();
        &mut self.list
    }
}

impl<'a> IntoIterator for &'a AreaList {
    type Item = &'a Area;
    type IntoIter = std::slice::Iter<'a, Area>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}

impl AreaList {
    pub(crate) fn stamp(&self) -> Stamp {
        self.stamp
    }

    pub(crate) fn line(&self, from: [f32; 2], z: f32, to: [f32; 2], work: impl FnOnce() -> bool) -> bool {
        if env_flag!("RRBTD6_NO_AREAMEMO") {
            return work();
        }
        let key = [from[0].to_bits(), from[1].to_bits(), z.to_bits(), to[0].to_bits(), to[1].to_bits()];
        let mut a = self.memo.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(&v) = a.line.get(&key) {
            return v;
        }
        let v = work();
        if a.line.len() >= CAP {
            a.line.clear();
        }
        a.line.insert(key, v);
        v
    }

    pub(crate) fn height(&self, p: [f32; 2], skip_input_blocking: bool, work: impl FnOnce() -> f32) -> f32 {
        if env_flag!("RRBTD6_NO_AREAMEMO") {
            return work();
        }
        let key = [p[0].to_bits(), p[1].to_bits(), skip_input_blocking as u32];
        let mut a = self.memo.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(&v) = a.height.get(&key) {
            return v;
        }
        let v = work();
        if a.height.len() >= CAP {
            a.height.clear();
        }
        a.height.insert(key, v);
        v
    }
}
