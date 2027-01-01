//! Lets go of loaded models nothing on the map uses any more: a tower's lower tiers after its upgrades, a sold tower's. They stay
//! loaded a while first, so that one bought again soon doesn't load again.
use crate::fast_map::{HashMap, HashSet};
use std::hash::Hash;

/// Seconds a model nothing uses stays loaded.
const RESERVE_SECS: f64 = 45.0;
/// The most unused models kept that long: beyond them the longest unused go after `SHORT_SECS`.
const RESERVE_MODELS: usize = 24;
const SHORT_SECS: f64 = 10.0;

pub struct Reserve<K> {
    /// When each model was last in use.
    used_at: HashMap<K, f64>,
    last: f64,
    /// The most let go of in a second, so no frame has to free many (more only when many wait: an eighth of them).
    at_once: usize,
}
impl<K> Reserve<K> {
    pub fn new(at_once: usize) -> Self { Self { used_at: HashMap::default(), last: f64::NEG_INFINITY, at_once } }
}

/// RRBTD6_KEEP_MODELS=1: nothing goes, as before (to compare).
fn keep_all() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RRBTD6_KEEP_MODELS").is_some())
}

impl<K: Hash + Eq + Clone> Reserve<K> {
    /// Call every frame; looks once a second. `in_use` adds those of `held` in use now, `may_go` says which may go at all;
    /// `gone` gets the ones let go of.
    pub fn tick<M>(&mut self, now: f64, held: &mut HashMap<K, M>, in_use: impl FnOnce(&HashMap<K, M>, &mut HashSet<K>), may_go: impl Fn(&M) -> bool, gone: &mut Vec<K>) {
        if now - self.last < 1.0 || keep_all() { return; }
        self.last = now;
        let mut used = HashSet::default();
        in_use(held, &mut used);
        self.used_at.retain(|k, _| held.contains_key(k));
        for k in held.iter().filter(|(_, m)| may_go(m)).map(|(k, _)| k) {
            if used.contains(k) || !self.used_at.contains_key(k) { self.used_at.insert(k.clone(), now); }
        }
        let mut old: Vec<(f64, K)> = self.used_at.iter().filter(|&(_, t)| now > *t).map(|(k, t)| (*t, k.clone())).collect();
        old.sort_by(|a, b| a.0.total_cmp(&b.0));
        let over = old.len().saturating_sub(RESERVE_MODELS);
        let mut at = 0..;
        old.retain(|(t, _)| now - t > if at.next().is_some_and(|k| k < over) { SHORT_SECS } else { RESERVE_SECS });
        let n = self.at_once.max(old.len() / 8);
        for (_, k) in old.into_iter().take(n) {
            held.remove(&k);
            self.used_at.remove(&k);
            gone.push(k);
        }
    }
}

/// Lets go of one loaded model that `stays` doesn't name; false when there is none left. (A missing model's `None` stays: it only
/// says not to look again.)
pub fn one_goes<K: Hash + Eq + Clone, M>(held: &mut HashMap<K, Option<M>>, stays: impl Fn(&K) -> bool) -> bool {
    let next = held.iter().find(|(k, m)| m.is_some() && !stays(k)).map(|(k, _)| k.clone());
    next.is_some_and(|k| held.remove(&k).is_some())
}

#[cfg(test)]
mod tests {
    #[test]
    fn one_goes_at_a_time_and_the_warm_ones_stay() {
        let mut held: HashMap<&str, Option<u8>> = HashMap::default();
        held.extend([("shop", Some(1)), ("tier5", Some(2)), ("plane", Some(3)), ("missing", None)]);
        let mut n = 0;
        while one_goes(&mut held, |k| *k == "shop") { n += 1; }
        assert_eq!((n, held.len()), (2, 2));
        assert!(held["shop"].is_some() && held["missing"].is_none());
    }

    use super::*;

    #[test]
    fn unused_models_go_after_a_while_one_at_a_time() {
        let mut held: HashMap<&str, Option<u8>> = [("shown", Some(1)), ("old tier", Some(2)), ("sold", Some(3)), ("missing", None)].into_iter().collect();
        let mut r = Reserve::new(1);
        let mut left = Vec::new();
        for s in 0..120 {
            r.tick(s as f64, &mut held, |_, u| { u.insert("shown"); if s < 30 { u.insert("sold"); } }, |m| m.is_some(), &mut Vec::new());
            left.push(held.len());
        }
        assert_eq!(left[40], 4, "a reserve first");
        assert_eq!(left[50], 3, "the replaced tier goes");
        assert_eq!(left[60], 3, "the sold one was used until later");
        let mut names: Vec<_> = held.into_keys().collect();
        names.sort();
        assert_eq!(names, ["missing", "shown"]);
    }

    #[test]
    fn a_long_queue_goes_faster() {
        let mut held: HashMap<u32, Option<u8>> = (0..300).map(|k| (k, Some(1))).collect();
        let mut r = Reserve::new(1);
        for s in 0..90 { r.tick(s as f64, &mut held, |_, _| {}, |m| m.is_some(), &mut Vec::new()); }
        assert!(held.len() < 10, "{} left", held.len());
    }

    #[test]
    fn a_crowd_of_unused_ones_goes_sooner() {
        let mut held: HashMap<u32, Option<u8>> = (0..100).map(|k| (k, Some(1))).collect();
        let mut r = Reserve::new(1);
        let mut left = Vec::new();
        for s in 0..60 { r.tick(s as f64, &mut held, |_, _| {}, |m| m.is_some(), &mut Vec::new()); left.push(held.len()); }
        assert_eq!(left[10], 100, "none before the short time");
        assert_eq!(left[44], RESERVE_MODELS, "the reserve stays its full time");
        assert!(left[59] < RESERVE_MODELS);
    }

    #[test]
    fn one_used_again_in_time_stays() {
        let mut held: HashMap<&str, Option<u8>> = [("a", Some(1))].into_iter().collect();
        let mut r = Reserve::new(1);
        for s in 0..300 { r.tick(s as f64, &mut held, |_, u| if s % 40 == 0 { u.insert("a"); }, |m| m.is_some(), &mut Vec::new()); }
        assert_eq!(held.len(), 1);
    }
}
