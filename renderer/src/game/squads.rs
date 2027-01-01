//! Squads: a mod's tower that is a whole group of the game's own towers (the `squad` content edit,
//! `mod_squads.rs`; the army-war example mod uses it for its six squads).
//!
//! The placed tower is the squad's anchor: what the player selects, targets, upgrades and sells. It
//! doesn't attack. Its members are ordinary sub-towers made from the game's own tower tiers, so every
//! one aims, fires, uses its abilities and is drawn exactly as the real tower is. They go when the
//! anchor is sold (`SubTowerSpec::with_parent`) and their pops are the anchor's (`credit_parent`).
//!
//! Members follow the anchor's tier state: `sync_squads` remakes them when it changes. Nothing here
//! runs in a game whose data has no squad (`Book::on`).
use super::{Game, TargetMode};
use std::collections::{BTreeMap, HashMap};
use std::collections::BTreeSet;
use std::sync::Arc;

/// A squad's roster: who stands in it at each tier state, and what each next upgrade costs there.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct Squad {
    /// Leaders first: they stand in the middle, the last entries on the outside.
    pub roster: Vec<Entry>,
    /// The ground it takes; members stand within this less 4.
    pub radius: f32,
    /// By tier state, the next upgrade's price per path before the difficulty's multiplier (none: no
    /// such upgrade).
    pub costs: HashMap<String, [Option<f64>; 3]>,
    /// A lucky dip: each member is drawn from the roster's entries that grow with the same path, instead of
    /// one from each in turn, another draw for each squad placed. (Its price stays the even mix's.)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dip: bool,
    /// How far each of its members that attack sees at the least.
    #[serde(default)]
    pub sight: f32,
}

/// `count` towers of one kind at `tiers`, each by the squad's tier on one of its paths.
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, rrbtd6_snap::Snap)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub tower: String,
    pub count: [u16; 6],
    #[serde(default)]
    pub count_by: usize,
    /// Tier states ("302").
    pub tiers: [String; 6],
    #[serde(default = "stronger")]
    pub tiers_by: usize,
    /// Its range, its attacks' and its buffs' times this (a base camp's village covers the squads
    /// around it).
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub reach: f32,
    /// The ground one of them takes (its tower's own radius, filled in when the mod is loaded).
    #[serde(default)]
    pub room: f32,
    /// While its own path (`tiers_by`) is at 0 and another at 3 or more, it stands at its tier 1 state: those
    /// beside a path's monkeys grow a little with them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub helped: bool,
}
fn stronger() -> usize { 1 }
fn one() -> f32 { 1.0 }
fn is_one(v: &f32) -> bool { *v == 1.0 }

impl Entry {
    /// How many stand, and at which tiers, in tier state `t`.
    pub fn at(&self, t: [u8; 3]) -> (usize, &str) {
        let mut own = t[self.tiers_by].min(5);
        if self.helped && own == 0 && (0..3).any(|p| p != self.tiers_by && t[p] >= 3) { own = 1; }
        (self.count[t[self.count_by].min(5) as usize] as usize, &self.tiers[own as usize])
    }
}

/// One member of a squad's line-up.
pub(super) struct Member<'a> {
    pub(super) tower: &'a str,
    tiers: &'a str,
    reach: f32,
    /// Where it stands from the anchor.
    pub(super) at: [f32; 2],
    /// Which one of the squad it is, the same through its upgrades, and the ground it takes.
    key: u32,
    room: f32,
}

impl Squad {
    /// The line-up in tier state `t`: about as far apart as staggered rows in a circle, each a little off
    /// its place, and who stands where drawn from `look`, so it is a crowd and no two squads are the same.
    /// More members stand closer together on the same ground.
    pub(super) fn line_up(&self, t: [u8; 3], look: u64) -> Vec<Member<'_>> {
        let who: Vec<(&Entry, &str, u32)> = self.roster.iter().enumerate().flat_map(|(k, e)| {
            (0..e.at(t).0).map(move |i| {
                let key = (k * 1000 + i) as u32;
                // (By its own place in the roster, so whoever was drawn stays through the squad's upgrades.)
                let e = if self.dip { self.drawn(e.count_by, look, key as u64) } else { e };
                (e, e.at(t).1, key)
            })
        }).collect();
        let spots = formation(&who.iter().map(|w| w.0.room).collect::<Vec<_>>(), self.radius, look);
        who.into_iter().zip(spots).map(|((e, tiers, key), at)| Member { tower: &e.tower, tiers, reach: e.reach, at, key, room: e.room }).collect()
    }
}

impl Squad {
    /// The roster entry that place `at` of a lucky dip holds, of those that grow with path `by`.
    fn drawn(&self, by: usize, look: u64, at: u64) -> &Entry {
        let all: Vec<&Entry> = self.roster.iter().filter(|e| e.count_by == by).collect();
        let mut state = look ^ at.wrapping_mul(0xd6e8_feb8_6659_fd93);
        all[(draw(&mut state) % all.len() as u64) as usize]
    }
}

/// Where one more that takes `room` goes among `taken` (spot and room) without anybody moving: where the most
/// ground is left around it, inside the squad's circle, and of equals nearest the middle. (Sums, products and
/// square roots only: the same on every computer.)
fn gap(taken: &[([f32; 2], f32)], room: f32, radius: f32) -> [f32; 2] {
    let most = (radius - room).max(0.0);
    let steps = most as i32;
    let mut best = ([0.0f32; 2], f32::NEG_INFINITY, 0.0f32);
    for i in -steps..=steps {
        for j in -steps..=steps {
            let p = [i as f32, j as f32];
            let far = p[0] * p[0] + p[1] * p[1];
            if far > most * most { continue; }
            let free = taken.iter().map(|&(q, r)| ((p[0] - q[0]) * (p[0] - q[0]) + (p[1] - q[1]) * (p[1] - q[1])).sqrt() - r - room).fold(radius, f32::min);
            if free > best.1 || free == best.1 && far < best.2 { best = (p, free, far); }
        }
    }
    best.0
}

/// The next of a row of numbers that `state` stands for (SplitMix64: whole numbers, the same on every computer).
pub(super) fn draw(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let z = (*state ^ (*state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// `spots` in an order drawn from `look`, each moved by up to a quarter of the way to its neighbour and kept
/// within `within` of the middle. (Its own numbers, from whole-number steps: the same on every computer, and
/// none of the match's random draws are used up.)
fn mingle(mut spots: Vec<[f32; 2]>, within: f32, look: u64) -> Vec<[f32; 2]> {
    let mut state = look;
    let mut next = || draw(&mut state);
    for i in (1..spots.len()).rev() {
        spots.swap(i, (next() % (i as u64 + 1)) as usize);
    }
    let Some((&first, rest)) = spots.split_first() else { return spots };
    let apart = |a: [f32; 2], b: [f32; 2]| ((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1])).sqrt();
    let off = rest.iter().map(|&p| apart(first, p)).fold(f32::INFINITY, f32::min).min(within) * 0.25;
    for p in &mut spots {
        for v in p.iter_mut() {
            *v += ((next() >> 48) as f32 / 32768.0 - 1.0) * off;
        }
        let far = (p[0] * p[0] + p[1] * p[1]).sqrt();
        if far > within { *p = p.map(|v| v * within / far); }
    }
    spots
}

/// The ground left free between two members where the squad has it, before each one's own bit more or less.
const APART: f32 = 3.0;

/// Where members that take `room` stand in a squad of `radius`: one of five formations (rows, a loose crowd, a ring, a
/// wedge, two blocks) with uneven gaps, both drawn from `look`.
fn formation(room: &[f32], radius: f32, look: u64) -> Vec<[f32; 2]> {
    let (n, within) = (room.len(), radius - 4.0);
    let mut state = look ^ 0x5bf0_3635_dcd1_9f4b;
    let kind = draw(&mut state) % 5;
    let mut part = || (draw(&mut state) >> 48) as f32 / 65536.0;
    // Which way it faces, a point of the circle (by sums and quotients only).
    let mut turn = |half: bool| {
        let t = part() * 2.0 - 1.0;
        let (c, s) = ((1.0 - t * t) / (1.0 + t * t), 2.0 * t / (1.0 + t * t));
        if half { [-c, s] } else { [c, s] }
    };
    let face = turn(look & 1 == 1);
    let spots: Vec<[f32; 2]> = match kind {
        1 => (0..n).map(|k| { let c = turn(k % 2 == 1); let d = within * ((k as f32 + 0.5) / n as f32).sqrt(); [c[0] * d, c[1] * d] }).collect(),
        // (A third stand inside it.)
        2 => (0..n).map(|k| { let c = turn(k % 2 == 1); let d = if k % 3 == 2 { 0.3 } else { 0.95 } * within; [c[0] * d, c[1] * d] }).collect(),
        3 => {
            let rows = (1..).find(|r| r * (r + 1) / 2 >= n).unwrap_or(1);
            let step = within * 1.5 / rows as f32;
            (0..n).map(|k| {
                let r = (0..rows).find(|r| k < (r + 1) * (r + 2) / 2).unwrap_or(0);
                let c = k - r * (r + 1) / 2;
                [within * 0.85 - r as f32 * step, (c as f32 - r as f32 * 0.5) * step * 1.15]
            }).collect()
        }
        4 => ranks(n, within * 0.8).into_iter().map(|p| [p[0], p[1] + if p[1] >= 0.0 { within * 0.2 } else { -within * 0.2 }]).collect(),
        _ => ranks(n, within),
    };
    let spots = spots.into_iter().map(|p| [p[0] * face[0] - p[1] * face[1], p[0] * face[1] + p[1] * face[0]]).collect();
    let mut spots = mingle(spots, within, look);
    let own: Vec<f32> = room.iter().enumerate().map(|(k, r)| { let mut s = look ^ (k as u64 + 1).wrapping_mul(0xd6e8_feb8_6659_fd93); r + (draw(&mut s) >> 48) as f32 / 65536.0 * 5.0 }).collect();
    make_room(&mut spots, room, &own, radius);
    spots
}

/// Moves members off each other: a village needs more ground than a monkey, and nobody stands on another's feet. Each
/// round every pair that is too close steps apart, inside the squad's circle. (Only sums, products and square roots:
/// the same on every computer.)
fn make_room(spots: &mut [[f32; 2]], room: &[f32], own: &[f32], radius: f32) {
    for turn in 0..200 {
        // (First as far apart as asked; a full squad settles for less.)
        let (room, gap) = if turn < 100 { (own, APART) } else { (room, 2.0) };
        let mut moved = false;
        for i in 1..spots.len() {
            for j in 0..i {
                let (dx, dy) = (spots[i][0] - spots[j][0], spots[i][1] - spots[j][1]);
                let want = room[i] + room[j] + gap;
                let d = (dx * dx + dy * dy).sqrt();
                if d >= want - 0.01 { continue; }
                let (ux, uy) = if d > 0.01 { (dx / d, dy / d) } else { (1.0, 0.0) };
                let by = (want - d) * 0.5;
                spots[i] = [spots[i][0] + ux * by, spots[i][1] + uy * by];
                spots[j] = [spots[j][0] - ux * by, spots[j][1] - uy * by];
                moved = true;
            }
        }
        for (p, r) in spots.iter_mut().zip(room) {
            let (far, most) = ((p[0] * p[0] + p[1] * p[1]).sqrt(), (radius - r).max(0.0));
            if far > most { *p = p.map(|v| v * most / far); moved = true; }
        }
        if !moved { break; }
    }
}

/// `n` places in rows within `within` of the middle, as far apart as they go (at most 17): each row
/// centred, its neighbours one more or fewer, and the ends of the rows left out in pairs where there is
/// room for more.
fn ranks(n: usize, within: f32) -> Vec<[f32; 2]> {
    let mut step = 17.0f32;
    while n > 0 && step > 0.5 {
        let height = |row: usize, rows: usize| (row as f32 - (rows - 1) as f32 * 0.5) * step * 0.866_025_4;
        let mut best: Option<(usize, Vec<usize>)> = None;
        for rows in 1..=24usize {
            if height(rows - 1, rows) > within { break; }
            for odd in 0..2usize {
                // The most that fit in each row, odd and even in turn.
                let fit: Vec<usize> = (0..rows).map(|r| {
                    let y = height(r, rows);
                    let most = ((within * within - y * y).sqrt() * 2.0 / step) as usize + 1;
                    if most % 2 == (r + odd) % 2 { most } else { most - 1 }
                }).collect();
                let room: usize = fit.iter().sum();
                if room >= n && (room - n) % 2 == 0 && best.as_ref().is_none_or(|b| room < b.0) { best = Some((room, fit)); }
            }
        }
        if let Some((mut room, mut fit)) = best {
            let rows = fit.len();
            let end = |r: usize, k: usize| { let (x, y) = ((k - 1) as f32 * 0.5 * step, height(r, rows)); x * x + y * y };
            while room > n {
                // (The furthest pair of ends goes; the first of equals.)
                let Some(r) = (0..rows).filter(|&r| fit[r] > 1).reduce(|a, b| if end(b, fit[b]) > end(a, fit[a]) { b } else { a }) else { break };
                fit[r] -= 2;
                room -= 2;
            }
            if room == n {
                return fit.iter().enumerate().flat_map(|(r, &k)| (0..k).map(move |c| [(c as f32 - (k - 1) as f32 * 0.5) * step, height(r, rows)])).collect();
            }
        }
        step *= 0.98;
    }
    vec![[0.0; 2]; n]
}

/// Members reload a touch faster or slower in turn (1 on average), so a crowd doesn't fire as one: it
/// looks alive, and the work is spread over the frames.
const PACE: [f32; 5] = [1.0, 1.03, 0.97, 1.015, 0.985];

/// What a squad's members were last made for.
#[derive(Clone, Debug, PartialEq, rrbtd6_snap::Snap)]
pub struct Made {
    tiers: [u8; 3],
    target: TargetMode,
    point: Option<[u32; 2]>,
}

/// What a saved game keeps of its squads: the members themselves are made again from the squad's state, each where
/// it stood.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SquadsSave {
    placed: u64,
    /// By anchor id: what it was drawn from, and each member's place.
    squads: Vec<(u64, u64, Vec<(u32, [f32; 2])>)>,
    /// By anchor id: the members that left for good.
    #[serde(default)]
    lost: Vec<(u64, Vec<u32>)>,
}

/// What the match keeps of its squads.
#[derive(Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct Book {
    /// The game data has squads (nothing below runs otherwise).
    pub(super) on: bool,
    /// What each squad's members were last made for, by anchor id.
    made: BTreeMap<u64, Made>,
    /// How many squads were placed, and which of them each anchor was: what its members' places are drawn from.
    placed: u64,
    looks: BTreeMap<u64, u64>,
    /// By anchor id, each member's place in the squad: which one it is, its tower id and where it stands from
    /// the anchor. An upgrade leaves everyone there and puts the new ones between them.
    stands: BTreeMap<u64, Vec<(u32, u64, [f32; 2])>>,
    /// By anchor id, the members that left it for good (sacrificed for a Paragon).
    lost: BTreeMap<u64, BTreeSet<u32>>,
    /// A larger world's strays (`world::WorldSize::strays`): how many of a hundred bloons, and the tracks they take.
    strays: Option<(u8, Vec<usize>)>,
    /// And the tracks its blimps and bosses take (`world::BIG`).
    big: Vec<usize>,
    /// The members' sub-tower models by tower def and tiers.
    #[snap(skip = "looked up again when missing")]
    specs: Specs,
}
#[derive(Clone, Default)]
struct Specs(HashMap<(usize, String, u32, usize), Arc<crate::data::SubTowerSpec>>);
impl std::fmt::Debug for Specs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} member models", self.0.len())
    }
}
impl Book {
    pub fn of(tiers: &super::Shared<Vec<Option<crate::data::TowerTiers>>>) -> Book {
        Book { on: tiers.iter().flatten().any(|t| t.squad.is_some()), ..Default::default() }
    }
    pub fn with_big(self, big: Vec<usize>) -> Book { Book { big, ..self } }
    pub fn with_strays(self, strays: Option<(u8, Vec<usize>)>) -> Book { Book { strays: strays.filter(|s| !s.1.is_empty()), ..self } }
}

/// What a squad can be told to aim at (`Game::squad_modes`).
const MODES: [TargetMode; 4] = [TargetMode::First, TargetMode::Last, TargetMode::Close, TargetMode::Strong];

/// Frames between two looks for where a squad's mortars aim.
const SPOT: usize = 40;

/// The target modes the members of a squad on First / Close / Last / Strong take in turn, so a crowd
/// isn't all shot at its first bloon: half keep the squad's own mode.
fn spread(mode: TargetMode, k: usize) -> TargetMode {
    use TargetMode::*;
    let rest: [TargetMode; 3] = match mode {
        First => [Close, Strong, Last],
        Last => [Close, Strong, First],
        Close => [First, Strong, Last],
        Strong => [First, Close, Last],
        other => return other,
    };
    match k % 6 {
        1 => rest[0],
        3 => rest[1],
        5 => rest[2],
        _ => mode,
    }
}

impl Game {
    /// The ids of the towers that are squads (none without a squads mod).
    pub(crate) fn squad_names(&self) -> Vec<String> {
        self.tower_defs.iter().zip(self.tower_tiers.iter()).filter(|(_, t)| t.as_ref().is_some_and(|t| t.squad.is_some())).map(|((id, _), _)| id.clone()).collect()
    }

    /// The squad tower `t` is (none: an ordinary tower).
    pub fn squad_of(&self, t: usize) -> Option<&Squad> {
        let tw = self.towers.get(t).filter(|tw| tw.sub.is_none())?;
        self.tower_tiers[tw.def].as_ref()?.squad.as_ref()
    }

    /// Tower `t` stands for itself: placed by the player or a squad's member, not a sub-tower of
    /// another (nor a squad's anchor, which only holds its members).
    pub(super) fn real_tower(&self, t: usize) -> bool {
        match &self.towers[t].sub {
            Some(s) => s.spec.squad,
            None => !self.squads.on || self.squad_of(t).is_none(),
        }
    }

    /// What tower `def` in hand shows at `at`: itself, or a squad's first line-up (tower def, tier
    /// state, where).
    pub fn in_hand(&self, def: usize, at: [f32; 2]) -> Vec<(usize, String, [f32; 2])> {
        let Some(squad) = self.tower_tiers[def].as_ref().and_then(|t| t.squad.as_ref()) else { return vec![(def, "000".into(), at)] };
        squad.line_up([0; 3], self.squad_look(self.squads.placed)).into_iter().filter_map(|m| {
            Some((self.tower_defs.iter().position(|d| d.0 == m.tower)?, m.tiers.to_owned(), [at[0] + m.at[0], at[1] + m.at[1]]))
        }).collect()
    }

    /// What the `n`th squad placed is drawn from: another in every match (its seed, the same for all its players).
    fn squad_look(&self, n: u64) -> u64 {
        (self.freeplay_seed as u64).wrapping_mul(0x2545_f491_4f6c_dd1d).wrapping_add(n.wrapping_mul(0xa076_1d64_78bd_642f))
    }

    /// The way off the road that the `n`th bloon of this round's takes, if it is one of the strays: drawn from the
    /// match's seed and the round, so the same for all its players. (A boss keeps to the road.)
    pub(super) fn stray_path(&self, n: u32, big: bool, boss: bool) -> Option<u8> {
        // (Blimps take the big ways in turn; a boss walks down the middle.)
        let ways_of_blimps = &self.squads.big;
        if (big || boss) && !ways_of_blimps.is_empty() { return Some(ways_of_blimps[if boss { 0 } else { n as usize % ways_of_blimps.len() }] as u8); }
        let (share, ways) = self.squads.strays.as_ref().filter(|_| !boss)?;
        let mut state = self.squad_look((u64::from(self.round as u32) << 32) | u64::from(n));
        let r = draw(&mut state);
        (r % 100 < u64::from(*share)).then(|| ways[(r / 100 % ways.len() as u64) as usize] as u8)
    }

    /// Whether a squad of ships at `p` has water under all of it (any other tower: yes).
    pub(super) fn squad_afloat(&self, def: usize, p: [f32; 2]) -> bool {
        let Some(squad) = self.tower_tiers[def].as_ref().filter(|_| self.squads.on).and_then(|t| t.squad.as_ref()) else { return true };
        let r = squad.radius - 4.0;
        [[1.0, 0.0], [0.7, 0.7], [0.0, 1.0], [-0.7, 0.7], [-1.0, 0.0], [-0.7, -0.7], [0.0, -1.0], [0.7, -0.7]].iter()
            .all(|d| self.water_at([p[0] + d[0] * r, p[1] + d[1] * r]))
    }

    /// What squad `t`'s next upgrade on `path` costs before the difficulty's multiplier (none: `t` is no
    /// squad).
    pub(super) fn squad_cost(&self, t: usize, path: usize) -> Option<f64> {
        self.squad_of(t)?.costs.get(&self.towers[t].tier_key())?[path]
    }

    /// The target modes squad `t` offers: Point too with mortars in it, which then all fire where the
    /// player points.
    pub(super) fn squad_modes(&self, t: usize) -> Vec<TargetMode> {
        let mut modes = MODES.to_vec();
        if self.squad_members(self.towers[t].id).any(|m| self.has_point_attack(m)) { modes.push(TargetMode::Point); }
        modes
    }

    /// The members standing now: tower indices, in the order they were made.
    pub(crate) fn squads_save(&self) -> Option<SquadsSave> {
        self.squads.on.then(|| SquadsSave {
            placed: self.squads.placed,
            lost: self.squads.lost.iter().map(|(&id, v)| (id, v.iter().copied().collect())).collect(),
            squads: self.squads.stands.iter().filter_map(|(&id, v)| Some((id, *self.squads.looks.get(&id)?, v.iter().map(|w| (w.0, w.2)).collect()))).collect(),
        })
    }

    /// After a saved game's towers are back (their members are made at the next step).
    pub(crate) fn squads_restore(&mut self, s: &SquadsSave) {
        self.squads.placed = s.placed;
        self.squads.lost = s.lost.iter().map(|(id, v)| (*id, v.iter().copied().collect())).collect();
        for (id, look, stands) in &s.squads {
            if !stands.iter().all(|w| w.1.iter().all(|v| v.abs() <= 4096.0)) { continue; }
            self.squads.looks.insert(*id, *look);
            self.squads.stands.insert(*id, stands.iter().map(|w| (w.0, 0, w.1)).collect());
        }
    }

    /// The members among `gone` (tower ids) leave their squads: an upgrade doesn't bring them back.
    pub(super) fn squads_lose(&mut self, gone: &[u64]) {
        let Book { stands, lost, .. } = &mut self.squads;
        for (&anchor, v) in stands {
            v.retain(|w| {
                let leaves = gone.contains(&w.1);
                if leaves { lost.entry(anchor).or_default().insert(w.0); }
                !leaves
            });
        }
    }

    pub fn squad_members(&self, id: u64) -> impl Iterator<Item = usize> + '_ {
        self.towers.iter().enumerate().filter(move |(_, t)| t.sub.as_ref().is_some_and(|s| s.parent == id && s.spec.squad)).map(|(i, _)| i)
    }

    /// Makes, remakes or removes the members of every squad whose state changed since they were made.
    pub(crate) fn sync_squads(&mut self) {
        if !self.squads.on {
            return;
        }
        if self.steps as usize % SPOT == 0 {
            self.spot();
        }
        let mut now: Vec<(u64, Made)> = Vec::new();
        for (t, tw) in self.towers.iter().enumerate() {
            if self.squad_of(t).is_some() {
                now.push((tw.id, Made { tiers: tw.tiers, target: tw.target, point: tw.point.map(|p| p.map(f32::to_bits)) }));
            }
        }
        if self.squads.made.len() == now.len() && now.iter().all(|(id, m)| self.squads.made.get(id) == Some(m)) {
            return;
        }
        let was = std::mem::take(&mut self.squads.made);
        for (id, made) in &now {
            match was.get(id) {
                Some(old) if old == made => {}
                Some(old) if old.tiers == made.tiers => self.squad_orders(*id, made.target),
                _ => self.muster(*id),
            }
        }
        if was.keys().any(|id| now.iter().all(|(n, _)| n != id)) {
            // A squad left with its members; what the members had made (a carrier's planes) goes too.
            let ids: std::collections::HashSet<u64> = self.towers.iter().map(|t| t.id).collect();
            for i in (0..self.towers.len()).rev() {
                if self.towers[i].sub.as_ref().is_some_and(|s| (s.pet || s.spec.with_parent) && !ids.contains(&s.parent)) {
                    self.towers.remove(i);
                    self.removed.push((i, usize::MAX));
                }
            }
        }
        self.squads.made = now.into_iter().collect();
        let Book { made, looks, stands, lost, .. } = &mut self.squads;
        lost.retain(|id, _| made.contains_key(id));
        looks.retain(|id, _| made.contains_key(id));
        stands.retain(|id, _| made.contains_key(id));
    }

    /// Makes squad `id`'s members for its state. Each stays where it has stood since it came (the first
    /// line-up is the squad's formation; later ones go into its gaps), and one whose tower and tiers are
    /// the same stays as it is, with its cooldowns.
    fn muster(&mut self, id: u64) {
        let Some(t) = self.towers.iter().position(|x| x.id == id) else { return };
        let (at, target, tiers) = (self.towers[t].pos, self.towers[t].target, self.towers[t].tiers);
        let next = self.squads.placed;
        let which = *self.squads.looks.entry(id).or_insert(next);
        if which == next { self.squads.placed += 1; }
        let look = self.squad_look(which);
        let sight = self.squad_of(t).map_or(0.0, |s| s.sight);
        let Some((mut members, radius)) = self.squad_of(t).map(|s| (s.line_up(tiers, look).into_iter()
            .map(|m| (m.tower.to_owned(), m.tiers.to_owned(), m.reach, m.at, m.key, m.room)).collect::<Vec<_>>(), s.radius)) else { return };
        let was = self.squads.stands.remove(&id).unwrap_or_default();
        if let Some(lost) = self.squads.lost.get(&id) { members.retain(|m| !lost.contains(&m.4)); }
        if !was.is_empty() {
            let stood = |key: u32| was.iter().find(|w| w.0 == key);
            let mut taken: Vec<([f32; 2], f32)> = members.iter().filter_map(|m| stood(m.4).map(|w| (w.2, m.5))).collect();
            // (Those the upgrade takes away leave their places to who comes: a promoted monkey stands where
            // it stood. Its own kind's place first.)
            let mut freed: Vec<([f32; 2], Option<&str>)> = was.iter().filter(|w| members.iter().all(|m| m.4 != w.0)).map(|w| {
                (w.2, self.towers.iter().find(|x| x.id == w.1).map(|x| self.tower_defs[x.def].0.as_str()))
            }).collect();
            for m in &mut members {
                m.3 = match stood(m.4) {
                    Some(w) => w.2,
                    None if !freed.is_empty() => {
                        let k = freed.iter().position(|f| f.1 == Some(m.0.as_str())).unwrap_or(0);
                        let p = freed.remove(k).0;
                        taken.push((p, m.5));
                        p
                    }
                    None => {
                        let p = gap(&taken, m.5, radius - 4.0);
                        taken.push((p, m.5));
                        p
                    }
                };
            }
        }
        let mut standing: std::collections::BTreeSet<u64> = self.squad_members(id).map(|i| self.towers[i].id).collect();
        let (mut fresh, mut places) = (Vec::new(), Vec::new());
        for m in members {
            let p = [at[0] + m.3[0], at[1] + m.3[1]];
            let same = was.iter().find(|w| w.0 == m.4).map(|w| w.1).filter(|old| {
                standing.contains(old) && self.towers.iter().any(|x| x.id == *old && self.tower_defs[x.def].0 == m.0 && x.tier_key() == m.1)
            });
            match same {
                Some(old) => { standing.remove(&old); places.push((m.4, old, m.3)); }
                None => fresh.push((m, p)),
            }
        }
        let gone: std::collections::HashSet<u64> = standing.into_iter().collect();
        for &id in &gone { self.unmerge_handler(id); }
        // (A member's own sub-towers, an Engineer's sentries, go with it.)
        for i in (0..self.towers.len()).rev() {
            let o = &self.towers[i];
            if gone.contains(&o.id) || o.sub.as_ref().is_some_and(|s| gone.contains(&s.parent)) {
                self.towers.remove(i);
                self.removed.push((i, usize::MAX));
            }
        }
        // (One placement sound and effect for the lot: the anchor's.)
        let fx = self.place_fx.len();
        self.snd.mute = true;
        for (k, ((tower, tiers, reach, spot, key, _), p)) in fresh.into_iter().enumerate() {
            let Some(def) = self.tower_defs.iter().position(|d| d.0 == tower) else { continue };
            let Some(tier) = self.tower_tiers[def].as_ref().and_then(|x| x.tiers.get(&tiers)).cloned() else { continue };
            let Some(spec) = self.member_spec(def, &tiers, reach, sight, k % PACE.len(), tier) else { continue };
            let made = self.next_id;
            self.spawn_sub(spec, p, id, false);
            let Some(i) = self.towers.iter().rposition(|x| x.id == made) else { continue };
            places.push((key, made, spot));
            // (Its own kind: buffs, tower sets and the renderer read these as for a placed tower.)
            let b = tiers.as_bytes();
            self.towers[i].def = def;
            self.towers[i].tiers = [b[0] - b'0', b[1] - b'0', b[2] - b'0'];
            // What a placed tower's making does and a sub-tower's leaves out.
            self.crit_preroll(i);
            self.random_pos_init(i);
            self.spirit_init(i);
            self.sync_pets(i);
            if let Some(&m) = self.target_modes(i).first() {
                self.towers[i].target = m;
            }
            self.init_point(i);
        }
        self.place_fx.truncate(fx);
        self.snd.mute = false;
        self.squads.stands.insert(id, places);
        self.squad_orders(id, target);
    }

    /// The members' target modes and point from the anchor's.
    fn squad_orders(&mut self, id: u64, mode: TargetMode) {
        let Some(point) = self.towers.iter().find(|x| x.id == id).map(|x| x.point) else { return };
        let all: Vec<usize> = self.squad_members(id).collect();
        for (k, i) in all.into_iter().enumerate() {
            let modes = self.target_modes(i);
            let want = spread(mode, k);
            // (A helicopter that can follows the bloons, and whoever would follow the mouse or wait for a
            // point gets one on the crowd, `spot`.)
            if !modes.contains(&want) && modes.contains(&TargetMode::Pursuit) {
                self.set_target(i, TargetMode::Pursuit);
            } else if !modes.contains(&want) && modes.contains(&TargetMode::Point) {
                self.set_target(i, TargetMode::Point);
            } else if modes.contains(&want) {
                self.set_target(i, want);
            } else if modes.contains(&mode) {
                self.set_target(i, mode);
            } else if let Some(&m) = modes.first() && !modes.contains(&self.towers[i].target) {
                self.set_target(i, m);
            }
            if point.is_some() && mode == TargetMode::Point && self.has_point_attack(i) {
                self.towers[i].point = point;
            }
        }
    }

    /// A squad's Beast Handlers put their beasts together by themselves: the weaker ones go into the strongest
    /// that still takes one, as far as the game's own merging allows (`merge_ok`), and the rest make the next.
    fn merge_squad_beasts(&mut self) {
        loop {
            let handlers: Vec<usize> = (0..self.towers.len()).filter(|&i| {
                self.towers[i].sub.as_ref().is_some_and(|s| s.spec.squad) && self.tower_defs[self.towers[i].def].0 == "BeastHandler"
            }).collect();
            if handlers.len() < 2 { return; }
            let slots = |g: &Self, t: usize| g.tier(t).map_or(0, |x| x.pets.len());
            let mut order: Vec<usize> = handlers.clone();
            order.sort_by_key(|&i| {
                let id = self.towers[i].id;
                let power: i32 = self.tier(i).map_or(0, |x| x.pets.iter().map(|p| self.beast_power(id, &p.id)).sum());
                (std::cmp::Reverse(self.towers[i].tiers.iter().copied().max()), std::cmp::Reverse(power), id)
            });
            let found = order.iter().find_map(|&dst| order.iter().rev().find_map(|&src| {
                (0..slots(self, src)).find(|&slot| !self.gave_beast(src, slot) && self.merge_ok(src, slot, dst)).map(|slot| (src, slot, dst))
            }));
            match found {
                Some((src, slot, dst)) if self.merge_beast(src, slot, dst) => {}
                _ => return,
            }
        }
    }

    /// Whether handler `t` has already put slot `slot`'s beast into another (`merge_ok` alone still allows it, and
    /// the merge itself then refuses).
    pub(crate) fn gave_beast(&self, t: usize, slot: usize) -> bool {
        self.tier(t).and_then(|x| x.pets.get(slot)).is_some_and(|p| self.beast_lost(self.towers[t].id, &p.id))
    }

    /// And each beast that can be moved goes where the crowd is, within its handler's reach.
    fn walk_squad_beasts(&mut self) {
        let mut crowd: Vec<(f32, usize, u64)> = self.bloons.iter().filter(|b| !b.off_track() && !self.bloon_nontarget(b)).map(|b| (b.dist, b.path as usize, b.id)).collect();
        if crowd.is_empty() { return; }
        crowd.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
        let (dist, path, _) = crowd[crowd.len() / 3];
        let Some(want) = self.tracks.get(path).map(|t| t.pos(dist + 25.0)) else { return };
        let handlers: Vec<usize> = (0..self.towers.len()).filter(|&i| {
            self.towers[i].sub.as_ref().is_some_and(|s| s.spec.squad) && self.tower_defs[self.towers[i].def].0 == "BeastHandler"
        }).collect();
        for t in handlers {
            for slot in 0..self.tier(t).map_or(0, |x| x.pets.len()) {
                if self.pet_move_state(t, slot) != Some(0.0) { continue; }
                let Some(pi) = self.leashed_pet(t, slot) else { continue };
                let (h, at, r) = (self.towers[t].pos, self.towers[pi].pos, self.range(t) - 1.0);
                let off = [want[0] - h[0], want[1] - h[1]];
                let far = (off[0] * off[0] + off[1] * off[1]).sqrt();
                // (As far toward it as the leash goes, and short of that where the beast may not stand.)
                let spot = (0..8).map(|k| {
                    let f = (r / far.max(1.0)).min(1.0) * (1.0 - k as f32 / 8.0);
                    [h[0] + off[0] * f, h[1] + off[1] * f]
                }).find(|&p| self.pet_move_ok(t, slot, p));
                if let Some(p) = spot && (p[0] - at[0]).abs() + (p[1] - at[1]).abs() > 30.0 {
                    self.move_pet(t, slot, p);
                }
            }
        }
    }

    /// Members that fire at a set point (mortars) get one on the crowd, each its own share of it, a
    /// little ahead of the bloon it was taken from. While the squad itself is on Point they all take
    /// the player's.
    fn spot(&mut self) {
        let aiming: Vec<usize> = (0..self.towers.len()).filter(|&i| {
            self.towers[i].sub.as_ref().is_some_and(|s| s.spec.squad && self.towers.iter().find(|a| a.id == s.parent).is_some_and(|a| a.point.is_none() || a.target != TargetMode::Point))
                && (self.has_point_attack(i) || self.target_modes(i).contains(&TargetMode::Point))
        }).collect();
        self.merge_squad_beasts();
        self.walk_squad_beasts();
        if aiming.is_empty() {
            return;
        }
        let mut crowd: Vec<(f32, usize, u64)> = self.bloons.iter().filter(|b| !b.off_track() && !self.bloon_nontarget(b)).map(|b| (b.dist, b.path as usize, b.id)).collect();
        if crowd.is_empty() {
            return;
        }
        crowd.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
        // (Two thirds at the front half of the crowd.)
        for (k, i) in aiming.into_iter().enumerate() {
            let share = (k * 7 % 12) as f32 / 12.0;
            let (dist, path, _) = crowd[(share * share * crowd.len() as f32) as usize];
            let Some(track) = self.tracks.get(path) else { continue };
            self.towers[i].point = Some(track.pos(dist + 25.0));
        }
    }

    /// The sub-tower model of a member: one per kind, tiers and pace, shared by every squad.
    fn member_spec(&mut self, def: usize, tiers: &str, reach: f32, sight: f32, pace: usize, mut tier: Arc<crate::data::Tier>) -> Option<Arc<crate::data::SubTowerSpec>> {
        let key = (def, tiers.to_owned(), reach.to_bits() ^ sight.to_bits().rotate_left(7), pace);
        if let Some(s) = self.squads.specs.0.get(&key) {
            return Some(s.clone());
        }
        let (name, d) = &self.tower_defs[def];
        // (Every other field is what the game's data leaves out: `SubTowerSpec`'s defaults.)
        let mut spec: crate::data::SubTowerSpec = serde_json::from_value(serde_json::json!({
            "name": name, "id": name, "radius": d.radius, "place_radius": 0.0, "lifespan": 0.0,
            "tier": {"range": 0.0, "attacks": []}, "credit_parent": true, "with_parent": true, "squad": true, "selectable": false,
        })).ok()?;
        if reach != 1.0 || PACE[pace] != 1.0 || sight > 0.0 {
            let own = Arc::make_mut(&mut tier);
            // (Not one that sees the whole map already, nor one that only helps its neighbours.)
            let far = |r: f32| if r > 0.0 && r < 400.0 { (r * reach).max(sight) } else { r * reach };
            own.range = if own.attacks.is_empty() { own.range * reach } else { far(own.range) };
            for a in &mut own.attacks {
                a.range = far(a.range);
                let to = a.range + 12.0;
                for w in &mut a.weapons {
                    w.rate *= PACE[pace];
                    // (A shot flies as far as its monkey sees.)
                    let p = &mut w.projectile;
                    if sight > 0.0 && a.range < 400.0 && p.travel_strait && p.speed > 0.0 && p.speed * p.lifespan < to { p.lifespan = to / p.speed; }
                }
            }
        }
        spec.tier = tier;
        let spec = Arc::new(spec);
        self.squads.specs.0.insert(key, spec.clone());
        Some(spec)
    }
}

/// A squad's members stand apart inside its circle, the same for one draw and another way for the next.
#[test]
fn a_squad_mingles() {
    for n in 1..=100 {
        let at = |look| mingle(ranks(n, 26.0), 26.0, look);
        let v = at(7);
        assert_eq!(v, at(7));
        assert_eq!(v.len(), n);
        assert!(v.iter().all(|p| p[0] * p[0] + p[1] * p[1] < 26.1 * 26.1));
        if n > 2 { assert_ne!(v, at(8), "{n}"); }
        for (k, a) in v.iter().enumerate() {
            assert!(v[..k].iter().all(|b| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() > 0.8), "{n}: two on one spot");
        }
    }
}

/// Big and small together: nobody stands on another's ground, all inside the circle.
#[test]
fn members_have_room() {
    let room: Vec<f32> = [vec![11.0; 3], vec![6.5; 16]].concat();
    for look in 0..200u64 {
        let v = formation(&room, 48.0, look.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        for (i, a) in v.iter().enumerate() {
            assert!((a[0] * a[0] + a[1] * a[1]).sqrt() + room[i] < 48.1);
            for (j, b) in v[..i].iter().enumerate() {
                let d = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
                assert!(d > room[i] + room[j] + 0.5, "{look}: {i} and {j} are {d} apart");
            }
        }
    }
}

/// Every size of squad stands in rows that are the same left and right, inside its circle.
#[test]
fn ranks_are_even() {
    for n in 1..=200 {
        let v = ranks(n, 26.0);
        assert_eq!(v.len(), n);
        for p in &v {
            assert!(p[0] * p[0] + p[1] * p[1] < 26.1 * 26.1, "{n}: {p:?}");
            assert!(v.iter().any(|q| (q[0] + p[0]).abs() < 0.01 && (q[1] - p[1]).abs() < 0.01), "{n}: {p:?} has no twin");
            assert_eq!(v.iter().filter(|q| (q[0] - p[0]).abs() < 0.3 && (q[1] - p[1]).abs() < 0.3).count(), 1, "{n}: two on one spot");
        }
    }
}
