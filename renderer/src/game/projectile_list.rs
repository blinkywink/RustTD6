//! `Game::projectiles`: the projectile list, with one way out. Every removal names an `End`, as
//! every emission names its `Origin`, so a new removal site can't compile without choosing, and
//! each removed projectile is recorded once for `on_projectile_end` (Mod API 2,
//! `docs/dev/research/mod-api-v2.md`). The list derefs to a slice (index, iterate, sort); `Vec`'s
//! removing methods are only here.
use super::Projectile;
use crate::mod_events::{EXPIRED, MAX_NOTES, PIERCE, REMOVED};

/// Why projectiles leave the list (`on_projectile_end`'s `reason`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Out of pierce.
    Pierce,
    /// Its lifespan (or rounds) ran out.
    Expired,
    /// Anything else: collected, replaced, hit the map, its tower changed, a sandbox clear.
    Removed,
    /// Whichever it is now: pierce if it has none left, else expired if out of time, else
    /// removed (a projectile retired with its exhaust and expire projectiles).
    Spent,
}
impl End {
    fn code(self, p: &Projectile) -> u8 {
        match self {
            End::Pierce => PIERCE,
            End::Expired => EXPIRED,
            End::Removed => REMOVED,
            End::Spent => crate::mod_events::end_reason(p),
        }
    }
}

#[derive(Clone, Default, rrbtd6_snap::Snap)]
pub struct Projectiles {
    list: Vec<Projectile>,
    /// Projectiles removed since the last drain, with their reason, in order (at most `MAX_NOTES`,
    /// the same on every player). `Game::mod_drain_events` takes them; without an api 2 script
    /// they are dropped as each step starts. Always kept (a push per removal), so no removal can
    /// miss them, whatever state the mod runtime is in.
    pub(crate) ends: Vec<(u64, u8)>,
    /// Whether some projectile here has an `on_interval` (`any_interval`); None: look.
    #[snap(skip = "looked up again when missing")]
    interval: Option<bool>,
    /// (Tests: the source lines of the removals that recorded something, and how many.)
    #[cfg(test)]
    pub(crate) sites: std::collections::BTreeMap<u32, usize>,
}
impl std::ops::Deref for Projectiles {
    type Target = [Projectile];
    fn deref(&self) -> &[Projectile] { &self.list }
}
impl std::ops::DerefMut for Projectiles {
    fn deref_mut(&mut self) -> &mut [Projectile] { &mut self.list }
}
impl<'a> IntoIterator for &'a Projectiles {
    type Item = &'a Projectile;
    type IntoIter = std::slice::Iter<'a, Projectile>;
    fn into_iter(self) -> Self::IntoIter { self.list.iter() }
}
impl<'a> IntoIterator for &'a mut Projectiles {
    type Item = &'a mut Projectile;
    type IntoIter = std::slice::IterMut<'a, Projectile>;
    fn into_iter(self) -> Self::IntoIter { self.list.iter_mut() }
}
impl Projectiles {
    pub fn with_capacity(n: usize) -> Self { Self { list: Vec::with_capacity(n), ..Self::default() } }
    pub fn push(&mut self, p: Projectile) {
        if p.spec.on_interval.is_some() { self.interval = Some(true); }
        self.list.push(p);
    }
    pub fn extend(&mut self, ps: impl IntoIterator<Item = Projectile>) {
        self.interval = None;
        self.list.extend(ps);
    }
    /// Whether some projectile may have an `on_interval` model (yes also a while after the last one went).
    /// RRBTD6_SHOVER_CHECK compares a no with a fresh look.
    pub fn any_interval(&mut self) -> bool {
        let look = |l: &[Projectile]| l.iter().any(|p| p.spec.on_interval.is_some());
        let any = *self.interval.get_or_insert_with(|| look(&self.list));
        if !any && env_flag!("RRBTD6_SHOVER_CHECK") { assert!(!look(&self.list), "any_interval"); }
        any
    }
    /// A projectile here has another model, or a new frame's look is due.
    pub fn interval_again(&mut self) { self.interval = None; }

    #[track_caller]
    #[inline]
    fn note(&mut self, p: &Projectile, why: End) {
        note(&mut self.ends, p, why);
        #[cfg(test)] { *self.sites.entry(std::panic::Location::caller().line()).or_default() += 1; dbg_removed(p, why); }
    }
    #[track_caller]
    pub fn remove(&mut self, i: usize, why: End) -> Projectile {
        let p = self.list.remove(i);
        self.note(&p, why);
        p
    }
    #[track_caller]
    pub fn swap_remove(&mut self, i: usize, why: End) -> Projectile {
        let p = self.list.swap_remove(i);
        self.note(&p, why);
        p
    }
    #[track_caller]
    pub fn retain(&mut self, why: End, mut keep: impl FnMut(&Projectile) -> bool) {
        self.retain_mut(why, |p| keep(p));
    }
    #[track_caller]
    pub fn retain_mut(&mut self, why: End, mut keep: impl FnMut(&mut Projectile) -> bool) {
        #[cfg(test)] let line = std::panic::Location::caller().line();
        let ends = &mut self.ends;
        let mut n = 0usize;
        self.list.retain_mut(|p| {
            let k = keep(p);
            if !k {
                note(ends, p, why); n += 1;
                #[cfg(test)] if dbg_uid() == Some(p.uid) { eprintln!("DBGREM uid {} {} {why:?} line {line} pierce {} left {} at {:?}", p.uid, p.spec.pid, p.pierce, p.frames_left, p.pos); }
            }
            k
        });
        #[cfg(test)] if n > 0 { *self.sites.entry(line).or_default() += n; }
        let _ = n;
    }
    #[track_caller]
    pub fn truncate(&mut self, len: usize, why: End) {
        for k in len..self.list.len() {
            note(&mut self.ends, &self.list[k], why);
            #[cfg(test)] { *self.sites.entry(std::panic::Location::caller().line()).or_default() += 1; dbg_removed(&self.list[k], why); }
        }
        self.list.truncate(len);
    }
    #[track_caller]
    pub fn clear(&mut self, why: End) { self.truncate(0, why); }
}
#[inline]
fn note(ends: &mut Vec<(u64, u8)>, p: &Projectile, why: End) {
    if ends.len() < MAX_NOTES { ends.push((p.uid, why.code(p))); }
}

/// (Tests) `DBGREM=<uid>`: prints which source line takes that projectile out of the list.
#[cfg(test)]
fn dbg_uid() -> Option<u64> {
    static U: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    *U.get_or_init(|| std::env::var("DBGREM").ok().and_then(|v| v.parse().ok()))
}
#[cfg(test)]
#[track_caller]
fn dbg_removed(p: &Projectile, why: End) {
    if dbg_uid() == Some(p.uid) { eprintln!("DBGREM uid {} {} {why:?} line {}", p.uid, p.spec.pid, std::panic::Location::caller().line()); }
}
