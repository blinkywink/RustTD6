//! Geraldo's shop (GeraldoItemModel): items bought with cash while Geraldo is on the map, each
//! with its own stock that refills every few rounds and a hero level that unlocks it. Using an
//! item places a tower, drops a projectile on the track, gives a tower a timed boost, turns a
//! Dart Monkey into a Super Monkey (Worn Hero's Cape) or restores lives.

use super::*;
use crate::data::GeraldoItem;

/// One item's shop state (GeraldoStockItem).
#[derive(Clone, rrbtd6_snap::Snap)]
pub struct ItemStock {
    /// quantity (+0x24).
    pub qty: u32,
    /// The round its refill countdown last started (+0x28); -1 until the item is unlocked.
    last: i32,
    /// The round it was unlocked (+0x2c; the Rare Quincy action figure's price grows from it).
    start: i32,
}

/// One player's shop as a save keeps it: each item's (stock, countdown round, unlock round), and
/// whether level 20 has restocked it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct ShopSave {
    pub stock: Vec<(u32, i32, i32)>,
    pub restocked: bool,
}

/// The Pet Rabbit's place, by Assets.Scripts.Simulation.Towers.Pets.Wander (pets.rs has the drawn pets'), in the
/// sim's frame (game x, -game y), as `Game::areas`.
#[derive(Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct Wander {
    pub pos: [f32; 2],
    target: [f32; 2],
    /// 1 Idle, 2 FindTarget, 3 Movement.
    state: u8,
    /// leaveIdleIn, elapsedMovementTime, totalMovementTime.
    left: i32,
    elapsed: i32,
    total: i32,
    /// WanderModel: Speed, InnerRadius, OuterRadius, IdleTimeMin / Max in frames.
    speed: f32,
    inner: f32,
    outer: f32,
    idle: (i32, i32),
    /// The step it was last processed in.
    at: Option<u64>,
    /// startPosition, where this walk began.
    start: [f32; 2],
    /// WanderModel.MotionCurve's keys (time, value, inSlope, outSlope).
    curve: Vec<[f32; 4]>,
    weights: Vec<[f32; 2]>,
    /// PetRabbitMerge.isMerging (P-RABBITHOP).
    merging: bool,
    /// Its mergingRabbits as the merge target (isMergeTarget): the others still on their way (P-RABBITHOP).
    merge: Option<Vec<u64>>,
}

/// P-WERELEAP: TargetWererabbit's teleportAwayAt, nextAttackAt, idleAt (-1: none yet) and previousPosition.
#[derive(Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct Were {
    away: i64,
    attack: i64,
    idle: i64,
    prev: [f32; 2],
    /// The weapon's place among his.
    weapon: usize,
    /// The step it was last processed in.
    at: Option<u64>,
}

impl Were {
    /// TargetWererabbit.GetSaveMetaData / SetSaveMetaData (VERIFIED-DECOMP 58.2 @0x181132c60, @0x181133c30): teleportAwayAt, nextAttackAt,
    /// idleAt, previousPosition, its weapon.
    pub(super) fn saved(&self) -> (i64, i64, i64, [f32; 2], usize) {
        (self.away, self.attack, self.idle, self.prev, self.weapon)
    }
    pub(super) fn loaded((away, attack, idle, prev, weapon): (i64, i64, i64, [f32; 2], usize)) -> Self {
        Were { away, attack, idle, prev, weapon, at: None }
    }
}

/// The Pet Rabbit's WanderModel.MotionCurve in 58.2.
const RABBIT_CURVE: [[f32; 4]; 4] = [[0.0, 0.0, 0.0, 0.0], [0.15, 0.1, 1.054_084_7, 1.054_084_7], [0.85, 0.9, 1.062_913_4, 1.062_913_4], [1.0, 1.0, 0.0, 0.0]];
/// Its keys' inWeight, outWeight (P-CURVEWEIGHTED), in data without them.
const RABBIT_WEIGHTS: [[f32; 2]; 4] = [[0.0, 0.067_385_44], [0.564_465_17, 0.078_738_54], [0.069_201, 0.333_333_34], [0.0, 0.0]];

impl Wander {
    /// SwitchState(Movement) / SetMovementTarget (VERIFIED-DECOMP 58.2 @0x180e2c7b0): off to `target` from where it is.
    fn walk_to(&mut self, target: [f32; 2]) {
        self.start = self.pos;
        self.target = target;
        self.elapsed = 0;
        self.total = (((target[0] - self.pos[0]).powi(2) + (target[1] - self.pos[1]).powi(2)).sqrt() / self.speed * 60.0) as i32;
        self.state = 3;
    }
}

/// A tower model's AttackModels, its abilities' ActivateAttacks' too.
fn item_attacks(tier: &crate::data::Tier) -> impl Iterator<Item = &crate::data::Attack> {
    tier.attacks.iter().chain(tier.abilities.iter().flat_map(|a| a.activate.iter().flat_map(|x| x.attacks.iter())))
}

/// It has a DamageModel whose immuneBloonProperties is the stone's sharpProperty: Lead and Frozen, no more.
pub(super) fn item_sharp(tier: &crate::data::Tier) -> bool {
    const SHARP: u32 = 17;
    fn proj(p: &Proj) -> bool {
        p.immune == SHARP || p.nested_immunes.contains(&SHARP)
            || p.on_contact.iter().any(|c| proj(&c.projectile)) || p.on_exhaust.iter().any(|c| proj(&c.projectile))
            || p.windlash.as_ref().and_then(|w| w.arrow.as_ref()).is_some_and(proj)
    }
    item_attacks(tier).flat_map(|a| a.weapons.iter())
        .any(|w| proj(&w.projectile) || w.alternate.iter().any(|a| proj(&a.projectile)) || w.alternates.iter().any(|a| proj(&a.projectile)))
        || tier.scrapper.as_ref().and_then(|s| s.shred_hit.as_ref()).is_some_and(|p| proj(p))
}

impl Game {
    /// VERIFIED-DECOMP P-RABBITWANDER: the Pet Rabbit's PetModelSynced has a WanderModel with useSyncedRandom, so Wander.get_Rng
    /// (@0x180c34d90) gives it the simulation's synced random: Next(240, 600) as it is placed and at the end of each walk, two
    /// NextDoubles per try for a spot. Recordings cov_shop/cov_geraldo_3 rt 120, _4 and _5 rt 520: later draws of every tower
    /// were one off. RRBTD6_NO_RABBITWANDER.
    /// The level of Geraldo's item a sub-tower is of (TowerSaveDataModel +0x88), while its model is the item's own.
    pub(crate) fn item_level_of(&self, spec: &std::sync::Arc<crate::data::SubTowerSpec>) -> Option<u32> {
        self.geraldo_items.iter().chain(self.worn.iter().flat_map(|w| w.items.iter())).flat_map(|it| &it.towers).find(|(_, s)| std::sync::Arc::ptr_eq(s, spec)).map(|x| x.0)
    }

    /// Item tower `name` of a level (GeraldoItemModel.GetGeraldoItemTowerModel), or his level's; a Wererabbit.
    pub(crate) fn item_tower(&self, name: &str, id: &str, level: Option<u32>) -> Option<std::sync::Arc<crate::data::SubTowerSpec>> {
        let hit = |s: &std::sync::Arc<crate::data::SubTowerSpec>| s.name == name && s.id == id;
        self.items_worn().iter().find_map(|it| {
            let own = || it.towers.iter().filter(|x| hit(&x.1));
            level
                .and_then(|l| own().find(|x| x.0 == l).map(|x| x.1.clone()))
                .or_else(|| self.for_level(&it.towers).filter(hit))
                .or_else(|| own().next().map(|x| x.1.clone()))
                .or_else(|| it.merge.as_ref().map(|m| m.1.clone()).filter(hit))
        })
    }

    /// VERIFIED-DECOMP P-IDOLWIND: the Creepy Idol's WindyZone, which had no part in our sim. BloonEnter (58.2 @0x1810ec020), once for a
    /// bloon coming into its towerModel.range: not one carried off the track, a BAD or miniboss, one that isn't valid for a push
    /// (CheckFilters @0x1810ec490: IsBloonValidForPushback, FilterInvisible) or is immune to slows. Of the others (not MOABs) the
    /// first and each fourth (oneInHowMany, bloonIndex counted after) draws once and is blown 100 to 200 back (the "Wind" mutator,
    /// get_WindMutator @0x1815b8e50). With the durations of the V2 and V3 idols a MOAB, BFB, ZOMG or DDT counts first, so the fourth
    /// is the first taken: two draws and "WindZoneSlow" (speed 0, get_SlowMutator @0x1815b8da0) for 3, 2, 1, 1 s. The numbers are
    /// WindyZoneModel's (our data has the towers without it). Recording mech_idol_v1_r40; none for the V2 and V3.
    /// RRBTD6_NO_IDOLWIND.
    pub(super) fn idol_wind(&mut self, t: usize) {
        let Some(stun) = self.towers[t].sub.as_ref().and_then(|s| match s.spec.name.as_str() {
            "CreepyIdolTower" => Some([0.0; 3]),
            "CreepyIdolTowerV2" | "CreepyIdolTowerV3" => Some([180.0, 120.0, 60.0]),
            _ => None,
        }).filter(|_| !env_flag!("RRBTD6_NO_IDOLWIND")) else { return };
        let (id, p, r) = (self.towers[t].id, self.towers[t].pos, self.range(t));
        let sees = self.buffs.get(t).is_some_and(|b| b.camo);
        let wind = crate::data::Wind { first: false, min: 100.0, max: 200.0, chance: 1.0, moabs: false, tag_scale: 1.0, tags: Vec::new(), speed_mult: 1.0,
            constant_speed: 0.0, tag_filter: Vec::new(), tag_inclusive: false };
        // VERIFIED-DECOMP P-IDOLFILTER: Initialise (58.2 @0x1810ec700) hands the zone CheckFilters as its filter, so a bloon in reach that fails
        // it isn't in yet: it comes in when it passes. Recording mech_idol_v1_r40 rt 1882: Black 661, in reach since 1866, is blown back once
        // it is far enough on for a push. RRBTD6_NO_IDOLFILTER.
        let filt = !env_flag!("RRBTD6_NO_IDOLFILTER");
        let inside: Vec<u32> = (0..self.bloons.len()).filter(|&i| {
            let b = &self.bloons[i];
            (b.pos[0] - p[0]).powi(2) + (b.pos[1] - p[1]).powi(2) <= r * r
                && (!filt || self.wind_valid(i, &wind) && (sees || !b.camo(&self.defs[b.kind])))
        }).map(|i| self.bloons[i].obj).collect();
        let was: FastSet<u32> = self.idol_in.iter().filter(|x| x.0 == id).map(|x| x.1).collect();
        let live: FastSet<u64> = self.towers.iter().map(|o| o.id).collect();
        self.idol_in.retain(|x| x.0 != id && live.contains(&x.0));
        self.idol_n.retain(|k, _| live.contains(k));
        self.idol_in.extend(inside.iter().map(|&o| (id, o)));
        let mut n = self.idol_n.get(&id).copied().unwrap_or(0);
        for o in inside.into_iter().filter(|o| !was.contains(o)) {
            let Some(i) = self.bloons.iter().position(|b| b.obj == o) else { continue };
            let d = &self.defs[self.bloons[i].kind];
            if d.is_immune_to_slow || !self.wind_valid(i, &wind) || self.bloons[i].camo(d) && !sees {
                continue;
            }
            let has = |x: &str| d.tags.iter().any(|t| t == x);
            if !has("Moabs") {
                if n % 4 == 0 && self.synced_tagged("idol") < 1.0 {
                    if !Self::bad_immune_def(&self.defs[self.bloons[i].kind], &self.mutator_data, "Wind") {
                        self.wind_push_waiting(i, &wind);
                    }
                }
                n += 1;
                continue;
            }
            let kinds = [has("Moab"), has("Bfb"), has("Zomg") || has("Ddt")];
            let mut frames = 0.0;
            for (f, _) in stun.iter().zip(kinds).filter(|(f, on)| **f > 0.0 && *on) {
                n += 1;
                if n % 4 == 0 && self.synced_tagged("idol") < 1.0 {
                    frames = *f;
                }
            }
            if frames > 0.0 && self.synced_tagged("idol") < 1.0 && !self.bad_immune_to(self.bloons[i].kind, "WindZoneSlow") {
                let (seq, now) = (self.next_effect_seq(), self.sim_elapsed as u64);
                let b = &mut self.bloons[i];
                b.effects.retain(|e| *e.id != *"WindZoneSlow");
                let e = Effect { mutr: 0, orig: 0, model: 0, glue: 0, src: 0, overlay: Default::default(), seq, kind: EffectKind::Slow { mult: 0.0, glue: 0, bonus: 0.0, tm: None },
                    id: "WindZoneSlow".into(), frames_left: frames, total: frames, added: now, layers: u32::MAX, owner: 0, distribute: (true, false), keep: false };
                let k = b.slot_for(&e, seq, now);
                b.effects.insert(k, e);
            }
        }
        self.idol_n.insert(id, n);
    }

    /// A pet rabbit made by a load wanders on (Wander has nothing in the save: OnPlace again).
    pub(crate) fn item_restored(&mut self, name: &str) {
        if let Some(i) = self.geraldo_items.iter().position(|it| it.kind == "rabbit" && it.towers.iter().any(|x| x.1.name == name)) {
            self.wander_start(i);
        }
    }

    fn wander_start(&mut self, i: usize) {
        if env_flag!("RRBTD6_NO_RABBITWANDER") {
            return;
        }
        let or = |v: f32, d: f32| if v > 0.0 { v } else { d };
        // (The 58.2 values where game.json hasn't got them.)
        let (speed, inner, outer) = (or(self.param(i, "wanderSpeed"), 90.0), or(self.param(i, "wanderInner"), 15.0), or(self.param(i, "wanderOuter"), 70.0));
        let idle = ((or(self.param(i, "wanderIdleMin"), 4.0) * 60.0) as i32, (or(self.param(i, "wanderIdleMax"), 10.0) * 60.0) as i32);
        let curve = self.geraldo_items[i].params.get("wanderCurve").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_else(|| RABBIT_CURVE.to_vec());
        let weights = self.geraldo_items[i].params.get("wanderWeights").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_else(|| RABBIT_WEIGHTS.to_vec());
        let left = self.synced_range(idle.0, idle.1);
        let Some(tw) = self.towers.last_mut() else { return };
        let pos = tw.pos;
        tw.wander = Some(Box::new(Wander { pos, target: pos, state: 1, left, elapsed: 0, total: 0, speed, inner, outer, idle, at: None, start: pos, curve, weights, merging: false, merge: None }));
    }

    /// Wander.Process (@0x180c34210), once a frame in the tower's turn.
    pub(super) fn wander_step(&mut self, t: usize) {
        if self.towers[t].wander.as_ref().is_none_or(|w| w.at == Some(self.sim_elapsed)) {
            return;
        }
        let Some(mut w) = self.towers[t].wander.take() else { return };
        w.at = Some(self.sim_elapsed);
        match w.state {
            1 => {
                if w.left >= 0 {
                    w.left -= 1;
                    if w.left < 1 {
                        w.state = 2;
                    }
                }
            }
            2 => {
                let home = self.towers[t].pos;
                if let Some(target) = self.wander_target(&w, home) {
                    w.walk_to(target);
                }
            }
            _ => {
                let old = w.elapsed;
                w.elapsed += 1;
                if old > w.total {
                    // (Wander.Process 58.2 @0x180e2c1f0 leaves it where the last frame of the walk put it, start + (target - start), which can
                    // be a rounding step off the target.)
                    if env_flag!("RRBTD6_NO_RABBITHOP") {
                        w.pos = w.target;
                    }
                    w.left = self.synced_range(w.idle.0, w.idle.1);
                    w.state = 1;
                } else {
                    let t = (w.elapsed as f32 / w.total as f32).clamp(0.0, 1.0);
                    // (P-CURVEWEIGHTED, RRBTD6_NO_CURVEWEIGHTED.)
                    let k = if env_flag!("RRBTD6_NO_CURVEWEIGHTED") { crate::pets::curve(&w.curve, t) } else { crate::pets::curve_weighted(&w.curve, &w.weights, t) };
                    w.pos = [w.start[0] + (w.target[0] - w.start[0]) * k, w.start[1] + (w.target[1] - w.start[1]) * k];
                }
            }
        }
        self.towers[t].wander = Some(w);
    }

    /// VERIFIED-DECOMP P-RABBITHOP: PetRabbitMerge.Process (58.2 @0x1810a78e0), once a frame in the rabbit's turn. CheckToStartMerge
    /// (@0x1810a6fe0): with mergeAmountRequired rabbits of its owner's not merging yet, the first of the sorted list stays and every other
    /// pet walks to its Position (Wander.SetMovementTarget @0x180e2c7b0). The target destroys each whose pet is no longer walking, and once
    /// it is alone the Wererabbit is made at its place and it goes too. Recording cov_shop/cov_geraldo_rabbits4 rt 7795: the fourth,
    /// 5216, is the target (VERIFIED-RECORDING: the newest first), 552 goes at 7803, 2665 at 7814, 878 at 7828 with Wererabbit 5257 at
    /// 5216's -80.82, -46.9; each arrival draws its idle time. RRBTD6_NO_RABBITHOP: all at once as the last is placed.
    pub(super) fn rabbit_merge(&mut self, t: usize) {
        if env_flag!("RRBTD6_NO_RABBITHOP") {
            return;
        }
        let Some((merging, name, parent)) = self.towers[t].wander.as_ref().zip(self.towers[t].sub.as_ref()).map(|(w, s)| (w.merging, s.spec.name.clone(), s.parent)) else { return };
        let Some((need, _)) = self.geraldo_items.iter().find(|it| it.kind == "rabbit" && it.towers.iter().any(|x| x.1.name == name)).and_then(|it| it.merge.clone()) else { return };
        if !merging {
            let owner = self.item_owner(parent);
            let mut free: Vec<usize> = (0..self.towers.len())
                .filter(|&o| self.towers[o].wander.as_ref().is_some_and(|w| !w.merging) && self.towers[o].sub.as_ref().is_some_and(|s| s.parent == parent || self.item_owner(s.parent) == owner))
                .collect();
            if free.len() as u32 >= need.dmax(1) {
                free.sort_by_key(|&o| std::cmp::Reverse(self.towers[o].id));
                let to = self.towers[free[0]].pos;
                for (k, &o) in free.iter().enumerate() {
                    if let Some(w) = self.towers[o].wander.as_mut() {
                        w.merging = true;
                        if k > 0 {
                            w.walk_to(to);
                        }
                    }
                }
                let rest = free[1..].iter().map(|&o| self.towers[o].id).collect();
                if let Some(w) = self.towers[free[0]].wander.as_mut() {
                    w.merge = Some(rest);
                }
                self.rabbit_merge_fx(to);
            }
        }
    }

    /// (effectDuringMerge: BunnyTransform, there until the Wererabbit is.)
    fn rabbit_merge_fx(&mut self, to: [f32; 2]) {
        if let Some(fx) = self.geraldo_items.iter().find(|it| it.kind == "rabbit").and_then(|it| it.params.get("merge_fx")).and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
            let fx = fx.to_string();
            self.place_fx.push((to, fx, 1.0));
        }
    }

    /// VERIFIED-DECOMP P-SAVERABBITS: PetRabbitMerge.GetSaveMetaData (58.2 @0x1810a7660) keeps, for the rabbit the others hop to
    /// (isMergeTarget), the ids of its mergingRabbits. SetSaveMetaData (@0x1810a7fd0) has each found again merging, all but the target
    /// off to its Position (Wander.SetMovementTarget) from where its pet is now, its tower's own place, and the effect there again.
    /// RRBTD6_NO_SAVERABBITS: they meet anew as the match goes on, by their ids.
    pub(super) fn rabbits_save(&self, t: usize) -> Option<Vec<u64>> {
        self.towers[t].wander.as_ref().and_then(|w| w.merge.clone())
    }

    pub(super) fn rabbits_restore(&mut self, t: usize, others: &[u64]) {
        if env_flag!("RRBTD6_NO_SAVERABBITS") || self.towers[t].wander.is_none() {
            return;
        }
        let to = self.towers[t].pos;
        let mut rest = Vec::new();
        for o in self.towers.iter_mut().filter(|o| others.contains(&o.id)) {
            if let Some(w) = o.wander.as_mut() {
                w.merging = true;
                w.walk_to(to);
                rest.push(o.id);
            }
        }
        if let Some(w) = self.towers[t].wander.as_mut() {
            (w.merging, w.merge) = (true, Some(rest));
        }
        self.rabbit_merge_fx(to);
    }

    /// (P-RABBITHOP: the target's part, after the towers' turns, so that none is taken out of the list while they run.)
    pub(super) fn rabbit_merge_end(&mut self) {
        let Some(t) = self.towers.iter().position(|o| o.wander.as_ref().is_some_and(|w| w.merge.is_some())) else { return };
        let Some(rest) = self.towers[t].wander.as_mut().and_then(|w| w.merge.take()) else { return };
        let Some((name, parent)) = self.towers[t].sub.as_ref().map(|s| (s.spec.name.clone(), s.parent)) else { return };
        let Some((_, were)) = self.geraldo_items.iter().find(|it| it.kind == "rabbit" && it.towers.iter().any(|x| x.1.name == name)).and_then(|it| it.merge.clone()) else { return };
        let me = self.towers[t].id;
        let mut left = Vec::new();
        for id in rest {
            match self.towers.iter().find(|o| o.id == id).and_then(|o| o.wander.as_ref()).map(|w| w.state) {
                Some(3) => left.push(id),
                Some(_) => self.destroy_sub(id),
                None => {}
            }
        }
        let Some(t) = self.towers.iter().position(|o| o.id == me) else { return };
        if !left.is_empty() {
            if let Some(w) = self.towers[t].wander.as_mut() {
                w.merge = Some(left);
            }
            return;
        }
        let (def, p) = (self.towers[t].def, self.towers[t].pos);
        self.spawn_sub_as(def, were, p, parent, false);
        if let Some(tw) = self.towers.last_mut() {
            tw.were = Some(Box::new(Were { away: -1, attack: -1, idle: -1, prev: p, weapon: 0, at: None }));
        }
        self.destroy_sub(me);
    }

    /// TargetWererabbit.Zip (58.2 @0x181133f50): turned the way he goes, he is there at once.
    fn were_zip(&mut self, t: usize, to: [f32; 2]) {
        let tw = &mut self.towers[t];
        let r = RAD2DEG * crt_atan2(to[0] - tw.pos[0], tw.pos[1] - to[1]);
        tw.game_rot = Some(r);
        tw.angle = (r - 90.0) * DEG2RAD;
        // (P-POSITIONTOWER: rabbits4 rt 8944, from 22.72594 to -22.9 he stands at -22.899998.)
        tw.pos = super::powers::position_tower(tw.pos, to);
    }

    /// A spot `lo` to `hi` from `around` in any direction, on the map; up to positionInCircleMaxAttempts (100) tries, each two draws.
    fn were_spot(&mut self, around: [f32; 2], lo: i32, hi: i32) -> Option<[f32; 2]> {
        for _ in 0..100 {
            let r = self.synced_range(lo, hi) as f32;
            let turn = (self.synced_double() * 360.0) as f32;
            // Vector2.Rotate (58.2 @0x181285890) of (0, r).
            let (sn, cs) = crt_sin_cos(DEG2RAD * -turn);
            let p = [around[0] - sn * r, around[1] - cs * r];
            if on_map(p, 0.0) {
                return Some(p);
            }
        }
        None
    }

    /// VERIFIED-DECOMP P-WERELEAP: TargetWererabbit.GetTarget (58.2 @0x181132e30) puts the Wererabbit on his target as he throws; the weapon
    /// rests (WererabbitEmission.Emit @0x180f442e0 pauses it) until twice its rate has gone by. Recording cov_shop/cov_geraldo_rabbits4 rt 7840:
    /// the blast at Green 5274's spot, its eject 7 up (4.04 further on in y). RRBTD6_NO_WERELEAP: he stays, the blast is on the target.
    pub(super) fn were_leap(&mut self, t: usize, w: usize, target: [f32; 2], eject_z: f32, first: usize) {
        if env_flag!("RRBTD6_NO_WERELEAP") {
            return;
        }
        let (now, idle) = (self.round_clock, self.were_idle());
        let prev = self.towers[t].pos;
        self.were_zip(t, target);
        let at = self.towers[t].pos;
        let z = self.terrain_height(target, true);
        for pr in &mut self.projectiles[first..] {
            pr.pos = [at[0], at[1] + eject_z / TAN60];
            pr.z = z + eject_z;
        }
        let st = &mut self.towers[t].weapons[w];
        let rate = st.rate_frames;
        st.paused = true;
        self.towers[t].were = Some(Box::new(Were { away: now + rate, attack: now + 2 * rate, idle: now + idle, prev, weapon: w, at: Some(self.sim_elapsed as u64) }));
    }

    /// TargetWererabbitModel.timeUntilIdle in frames (2 s in 58.2, where game.json hasn't got it).
    fn were_idle(&self) -> i64 {
        let s = self.geraldo_items.iter().find(|it| it.kind == "rabbit").and_then(|it| it.params.get("wereIdle")).and_then(|v| v.as_f64()).filter(|&s| s > 0.0).unwrap_or(2.0);
        (s as f32 * 60.0) as i64
    }

    /// TargetWererabbit.Process (58.2 @0x1811335d0), once a frame in his turn, by Simulation.roundTime (+0x38; recording rt 8848 to 8896, a round
    /// between them: 48 in round time): his rate after a leap he is off again to a spot 0.4 to 0.9 of
    /// his range away, as long after that the weapon may throw; timeUntilIdle later without a new leap he goes back near Geraldo, as he does
    /// when he has been idle for as long outside Geraldo's range (CheckIfStuck @0x181132a20). (P-WERELEAP.)
    pub(super) fn were_step(&mut self, t: usize) {
        let step = self.sim_elapsed as u64;
        let Some(mut w) = self.towers[t].were.take().filter(|_| !env_flag!("RRBTD6_NO_WERELEAP")) else { return };
        if w.at == Some(step) {
            self.towers[t].were = Some(w);
            return;
        }
        w.at = Some(step);
        let (now, idle) = (self.round_clock, self.were_idle());
        let mut rate = 0;
        if let Some(st) = self.towers[t].weapons.get_mut(w.weapon) {
            rate = st.rate_frames;
            if now == w.attack {
                st.last = -rate;
                st.paused = false;
            }
        }
        if w.away == now {
            let range = self.tier(t).map_or(0.0, |x| x.range);
            if let Some(p) = self.were_spot(self.towers[t].pos, (range * 0.4) as i32, (range * 0.9) as i32) {
                w.prev = p;
            }
            self.were_zip(t, w.prev);
            w.idle = now + idle;
        }
        let parent = self.towers[t].sub.as_ref().map(|s| s.parent).and_then(|id| self.towers.iter().position(|o| o.id == id));
        if let Some(g) = parent {
            // (GetTarget goes by Geraldo's targeting.)
            self.towers[t].target = self.towers[g].target;
            let (home, range) = (self.towers[g].pos, self.tier(g).map_or(0.0, |x| x.range));
            if self.rounds_active() && now - w.away >= rate && now - w.attack >= rate && now - w.idle >= idle {
                let d = [home[0] - self.towers[t].pos[0], home[1] - self.towers[t].pos[1]];
                if d[0] * d[0] + d[1] * d[1] >= range * range {
                    w.idle = now;
                }
            }
            if w.idle == now {
                let radius = self.tower_defs[self.towers[g].def].1.radius as f64;
                let p = self.were_spot(home, (radius * 0.5 + radius) as i32, (range * 0.5) as i32).unwrap_or(home);
                self.were_zip(t, p);
                w.prev = p;
            }
        }
        self.towers[t].were = Some(w);
    }

    /// Wander.FindTargetPosition (@0x180c33730), StayInArea on.
    fn wander_target(&mut self, w: &Wander, home: [f32; 2]) -> Option<[f32; 2]> {
        let r = (self.synced_double() as f32).sqrt();
        let a = self.synced_double() as f32;
        let a = (a + a) * std::f32::consts::PI;
        // VERIFIED-DISASM P-WANDERRADIUS: cos x (sqrt x OuterRadius) + home (58.2 @0x180e2b8ae, @0x180e2b8fe), not (cos x sqrt) x OuterRadius. Recording
        // cov_shop/cov_geraldo_rabbits4 rt 5584: a rabbit sets off from another last digit and the point 10 from home it gets is taken.
        // RRBTD6_NO_WANDERRADIUS.
        let mut target = if env_flag!("RRBTD6_NO_WANDERRADIUS") { [a.dcos() * r * w.outer + home[0], home[1] - a.dsin() * r * w.outer] } else { [a.dcos() * (r * w.outer) + home[0], home[1] - a.dsin() * (r * w.outer)] };
        if target[0].abs() > 150.0 || target[1].abs() > 116.0 {
            return None;
        }
        // P-RABBITHOME (VERIFIED-DECOMP): FindTargetPosition (58.2 @0x180e2b710) starts from the tower itself where the area under the
        // pet isn't the one of the tower's areaPlacedOn (+0x1e8), and an item's rabbit never has a match (PetRabbitBehavior.Activate 58.2 @0x1812e4570 gives CreateTower ObjectId.Invalid as its area). Recording cov_shop/cov_geraldo_3: all 8 tries and 6 walks of the rabbit fit, none past the
        // first with its own spot. RRBTD6_NO_RABBITHOME.
        let by_home = !env_flag!("RRBTD6_NO_RABBITHOME");
        let mut start = w.pos;
        if w.inner > 0.0 {
            let (code, hit) = crate::pets::line_circle(start, target, home, w.inner);
            if code == 1 || code == 2 {
                target = hit;
            }
        }
        let areas: Vec<(Vec<[f32; 2]>, Vec<Vec<[f32; 2]>>)> = self.areas.iter().filter(|a| !a.is_disabled).map(|a| (a.points.clone(), a.holes.clone())).collect();
        // Map.GetAreaAtPoint: a scene area first, else the base.
        let at = |p: [f32; 2]| (1..areas.len()).find(|&i| crate::pets::in_area(p, &areas[i]));
        if by_home || at(w.pos) != at(home) {
            start = home;
        }
        for area in &areas {
            if let Some(h) = crate::pets::area_intersects_closest(area, start, target) {
                target = h;
            }
        }
        let back = [start[0] - target[0], start[1] - target[1]];
        // (Vector2.Normalized 58.2 @0x181285590, get_Magnitude @0x181285aa0: the length in single precision.)
        let len = if env_flag!("RRBTD6_NO_RABBITHOP") { back[0].dhypot(back[1]) } else { (back[0] * back[0] + back[1] * back[1]).sqrt() };
        if len > 0.0 {
            target = [target[0] + back[0] / len * 5.0, target[1] + back[1] / len * 5.0];
        }
        let d = [target[0] - start[0], target[1] - start[1]];
        #[cfg(test)]
        if env_flag!("DBGRABBIT") {
            eprintln!("DBGRABBIT rt {} pos {:?} home {home:?} start {start:?} target {target:?} back {back:?} len {len:?} d2 {:?}", self.round_clock, w.pos, d[0] * d[0] + d[1] * d[1]);
        }
        // (DBGRABBITMIN: another limit, to get past a spot whose last digit differs: cov_shop/cov_geraldo_rabbits4 rt 5584, 99.99998 in ours, taken there.)
        #[cfg(test)]
        if let Some(min) = std::env::var("DBGRABBITMIN").ok().and_then(|v| v.parse::<f32>().ok()) {
            return (d[0] * d[0] + d[1] * d[1] >= min).then_some(target);
        }
        (d[0] * d[0] + d[1] * d[1] >= 100.0).then_some(target)
    }

    /// Co-op: the acting player (GeraldoPurchaseManager's inputId), or between actions the local
    /// player the HUD shows; None in single player.
    fn item_player(&self) -> Option<u8> {
        self.coop_wallets.as_ref().and_then(|w| w.actor.or(self.coop_view))
    }

    /// Co-op: the player who owns tower id `id`.
    fn item_owner(&self, id: u64) -> Option<u8> {
        self.coop_wallets.as_ref().and_then(|w| w.owners.get(&id).copied())
    }

    /// Index of `player`'s placed Geraldo (GeraldoPurchaseManager.GetGeraldoTower(inputId)); in
    /// single player (None) the placed Geraldo.
    fn geraldo_of(&self, player: Option<u8>) -> Option<usize> {
        (0..self.towers.len()).find(|&t| {
            self.towers[t].sub.is_none()
                && self.def_kind(self.towers[t].def) == "Geraldo"
                && (player.is_none() || self.item_owner(self.towers[t].id) == player)
        })
    }

    /// Index of the placed Geraldo, if any (co-op: the acting player's own).
    pub fn geraldo(&self) -> Option<usize> {
        self.geraldo_of(self.item_player())
    }

    /// The shop stock in use: the acting player's (Simulation.GetGeraldoShopInventory(inputId)).
    pub(super) fn stock_slot(&self) -> usize {
        self.item_player().unwrap_or(0) as usize
    }

    /// Geraldo's hero level (0 without him).
    pub fn geraldo_level(&self) -> u32 {
        self.geraldo().map_or(0, |t| self.towers[t].tiers[0] as u32)
    }

    pub fn geraldo_items(&self) -> &[GeraldoItem] {
        &self.geraldo_items
    }

    /// The items as the acting player's Geraldo has them: his skin's looks (CosmeticHelper.ApplyCoopPlayerCosmeticsToGeraldoItemModel).
    fn items_worn(&self) -> &[GeraldoItem] {
        let player = self.item_player();
        match self.worn.iter().find(|w| w.slot == player && !w.items.is_empty()) {
            Some(w) => &w.items,
            None => &self.geraldo_items,
        }
    }

    /// Stock of item `i` (each player's shop starts with every item's startingQuantity).
    pub fn item_stock(&self, i: usize) -> u32 {
        self.geraldo_stock.get(self.stock_slot()).and_then(|v| v.get(i)).map_or(self.geraldo_items[i].start, |s| s.qty)
    }

    pub(crate) fn geraldo_save(&self) -> Vec<ShopSave> {
        self.geraldo_stock
            .iter()
            .enumerate()
            .map(|(slot, v)| ShopSave { stock: v.iter().map(|s| (s.qty, s.last, s.start)).collect(), restocked: self.geraldo_restocked.get(slot).copied().unwrap_or(false) })
            .collect()
    }

    /// After the towers (loading Geraldo levels him, which stocks the shop afresh).
    pub(crate) fn geraldo_load(&mut self, saved: &[ShopSave]) {
        if saved.is_empty() {
            return;
        }
        let n = self.geraldo_items.len();
        self.geraldo_stock = saved
            .iter()
            .map(|s| {
                let mut v: Vec<ItemStock> = s.stock.iter().take(n).map(|&(qty, last, start)| ItemStock { qty, last, start }).collect();
                // (An item the data has gained since starts unused.)
                if !v.is_empty() {
                    v.extend(self.geraldo_items.iter().skip(v.len()).map(|it| ItemStock { qty: it.start, last: -1, start: -1 }));
                }
                v
            })
            .collect();
        self.geraldo_restocked = saved.iter().map(|s| s.restocked).collect();
    }

    /// GeraldoShopInventory.ResetStock (@0x180f7f870, from Init): each item at its
    /// startingQuantity, its countdown not started (-1).
    fn ensure_stock_for(&mut self, slot: usize) {
        if self.geraldo_stock.len() <= slot {
            self.geraldo_stock.resize(slot + 1, Vec::new());
        }
        if self.geraldo_stock[slot].is_empty() {
            self.geraldo_stock[slot] = self.geraldo_items.iter().map(|it| ItemStock { qty: it.start, last: -1, start: -1 }).collect();
        }
    }

    pub(super) fn ensure_stock(&mut self) {
        self.ensure_stock_for(self.stock_slot());
    }

    /// GeraldoShopInventory.CheckInitialReplenishFromRound (@0x180f7e310, from OnTowerCreated /
    /// OnTowerUpgraded when tower `t` is its owner's Geraldo): each item whose countdown hasn't
    /// started and whose levelUnlockedAt the Geraldo's level reaches starts it at `round`
    /// (GetCurrentRound; HYPOTHESIS P-ITEMUNLOCKROUND: OnTowerUpgraded's +1 flag is off for a
    /// level-up: recording geraldo_item_RareQuincyActionFigure_r40, unlocked on Hard's round
    /// index 2 where the recorder levels Geraldo, then priced from it).
    /// `upgraded`: a level-up, whose tier's RestockGeraldoInventoryOnUpgrade (level 20) then
    /// stocks the shop to the maximum once (`restock_items`).
    pub(crate) fn geraldo_unlock_items(&mut self, t: usize, round: i32, upgraded: bool) {
        if self.towers[t].sub.is_some() || self.def_kind(self.towers[t].def) != "Geraldo" {
            return;
        }
        let slot = self.item_owner(self.towers[t].id).or(self.item_player()).unwrap_or(0) as usize;
        self.ensure_stock_for(slot);
        let level = self.towers[t].tiers[0] as u32;
        for (s, it) in self.geraldo_stock[slot].iter_mut().zip(self.geraldo_items.iter()) {
            if s.last == -1 && it.unlock <= level {
                s.last = round;
                s.start = round;
            }
        }
        if upgraded && self.tier(t).is_some_and(|x| x.restock_items) {
            self.stock_to_max(slot, round);
        }
    }

    /// GeraldoShopInventory.SetStockToMax (VERIFIED-DECOMP @0x180f7fd90) with the level-20 flag:
    /// once per shop, every item at its maxQuantity and its countdown started at `round`, but for
    /// an onlyReplenishIfNonePlaced item whose tower its player has placed (recording
    /// dart_paragon_totem2_r40: the second Paragon Power Totem of a 1-stock item is bought).
    fn stock_to_max(&mut self, slot: usize, round: i32) {
        if self.geraldo_restocked.len() <= slot {
            self.geraldo_restocked.resize(slot + 1, false);
        }
        if self.geraldo_restocked[slot] {
            return;
        }
        self.geraldo_restocked[slot] = true;
        let coop = self.coop_wallets.is_some();
        for i in 0..self.geraldo_stock[slot].len() {
            let it = &self.geraldo_items[i];
            let placed = it.only_if_none
                && it.kind == "tower"
                && self.towers.iter().any(|t| {
                    t.sub.as_ref().is_some_and(|sb| {
                        (!coop || self.item_owner(sb.parent) == Some(slot as u8)) && it.towers.iter().any(|(_, sp)| sp.name == sb.spec.name)
                    })
                });
            if !placed {
                let max = it.max;
                let s = &mut self.geraldo_stock[slot][i];
                s.qty = max;
                s.last = round;
            }
        }
    }

    /// levelUnlockedAt reached and not banned in this mode (bannedForModes, by mode name: the action figure in CHIMPS
    /// and Deflation, Fertilizer in CHIMPS).
    /// VERIFIED-DECOMP P-ITEMMODE: GeraldoShopMenuItemUi.ModeDisabled (58.2 @0x180ed12c0) greys out the Rare Quincy action figure
    /// where towers can't be sold (GameModel.towerSellEnabled), too, and an item with a GeraldoChangeTowerBehavior whose target
    /// has no towerCount left in the towerSet (Worn Hero's Cape in Military Only and Magic Monkeys Only, which lock the Dart
    /// Monkey). RRBTD6_NO_ITEMMODE.
    pub fn item_unlocked(&self, i: usize) -> bool {
        let it = &self.geraldo_items[i];
        let mode = self.game_mode();
        let off = !env_flag!("RRBTD6_NO_ITEMMODE")
            && (self.no_sell && it.name.contains("RareQuincyActionFigure") || it.name == "WornHerosCape" && self.locked.iter().any(|l| l == "DartMonkey"));
        self.geraldo_level() >= it.unlock && !off && !it.banned.iter().any(|m| m == mode)
    }

    /// GeraldoShopInventory.GetModifiedCost (VERIFIED-DECOMP @0x180f7e770): the item's int cost
    /// as GlobalCostModModel.Mutate left it (+ (int)((multiplier - 1) x cost)), x the Rare Quincy
    /// action figure's worth multiplier, capped at 1e7, then CostHelper's rounding to 5 (@0x180521800:
    /// x / 5 half to even, x 5, truncated).
    pub fn item_cost(&self, i: usize) -> f64 {
        let it = &self.geraldo_items[i];
        let c = it.cost as i32;
        let mut f = super::scaled_int(c, self.cost_mult) as f32;
        if let Some(w) = it.worth.filter(|_| it.name.contains("RareQuincyActionFigure")) {
            let start = self.geraldo_stock.get(self.stock_slot()).and_then(|v| v.get(i)).map_or(-1, |s| s.start);
            f *= Self::worth_multiplier(w, self.round as i32, start);
        }
        if f < 0.0 {
            return 0.0;
        }
        round_cost(f.dmin(1.0e7f32), 0.0)
    }

    /// VERIFIED-DECOMP P-ITEMWORTH: TowerManager.CreateTower (58.2 @0x180e1f3d0) gives an item's tower without a TowerExpireModel
    /// (the Shooty Turret, the Rare Quincy action figure, the Paragon Power Totem) the item's GetModifiedCost, without the figure's
    /// growth, as its worth, so it sells for a share of that. Its TowerExpireModel leaves the idols and the Genie worth nothing.
    /// RRBTD6_NO_ITEMWORTH: all of them sold for 0.
    fn item_worth(&mut self, i: usize, id: u64, expires: bool) {
        if env_flag!("RRBTD6_NO_ITEMWORTH") || expires {
            return;
        }
        let it = &self.items_worn()[i];
        let (worth, figure) = (round_cost((super::scaled_int(it.cost as i32, self.cost_mult) as f32).clamp(0.0, 1.0e7), 0.0), it.worth.is_some());
        // (IncreaseTowerWorthOverRounds.Process 58.2 @0x18105f0a0, its first: GetModifiedCost with the growth, what was just paid.)
        let price = self.item_cost(i) as i32;
        let Some(t) = self.towers.iter_mut().rfind(|t| t.id == id) else { return };
        t.invested = worth;
        if figure {
            self.figure_price.insert(id, price);
        }
    }

    /// VERIFIED-DECOMP P-FIGUREWORTH: TowerManager.TransformSellAmount's IncreaseTowerWorthOverRounds branch (58.2 @0x180e258f0, read off
    /// the disassembly at 0x180e26767): the figure's share is sellMultiplier + its sellbackModifierAdd, x GetWorthMultiplier from the round
    /// its stock started at (0 when it hasn't) to this one; no CashbackZone counts and no cap. RRBTD6_NO_FIGUREWORTH: no growth.
    pub(super) fn figure_share(&self, t: usize, share: f32) -> Option<f32> {
        let name = &self.towers[t].sub.as_ref()?.spec.name;
        let i = self.geraldo_items.iter().position(|it| it.worth.is_some() && it.towers.iter().any(|x| x.1.name == *name))?;
        let w = self.geraldo_items[i].worth.filter(|_| !env_flag!("RRBTD6_NO_FIGUREWORTH"))?;
        let start = self.geraldo_stock.get(self.stock_slot()).and_then(|v| v.get(i)).map_or(0, |s| s.start.dmax(0));
        Some(share + (Self::worth_multiplier(w, self.round as i32, start) - 1.0) * share)
    }

    /// VERIFIED-DECOMP P-FIGUREEARNED: IncreaseTowerWorthOverRounds.OnSold (58.2 @0x18105ef40): what the figure brings over its
    /// originalPurchasePrice counts as cash its Geraldo earned. RRBTD6_NO_FIGUREEARNED.
    pub(super) fn figure_sold(&mut self, t: usize) {
        let Some(price) = self.figure_price.remove(&self.towers[t].id).filter(|_| !env_flag!("RRBTD6_NO_FIGUREEARNED")) else { return };
        let gain = self.sale_value(t) as i32 - price;
        let parent = self.towers[t].sub.as_ref().map(|s| s.parent);
        if let Some(g) = self.towers.iter_mut().find(|o| gain >= 1 && Some(o.id) == parent) {
            g.cash_earned += gain as f64;
        }
    }

    /// IncreaseTowerWorthOverRoundsModel.GetWorthMultiplier (VERIFIED-DISASM @0x1812191d0): from
    /// round `s` to `r`, (1 + bracket1)^rounds up to bracket2Round, x (1 + bracket2)^rounds from
    /// there up to bracket3Round, x (1 + bracket3)^rounds after; 1 when r - s < 1. Its pow (@0x18048c8e0) is the CRT powf.
    fn worth_multiplier(w: (f32, f32, f32, i32, i32), r: i32, s: i32) -> f32 {
        let (p1, p2, p3, b2, b3) = w;
        if r - s < 1 {
            return 1.0;
        }
        let mut m = 1.0f32;
        if s <= b2 {
            let from = s.dmax(0);
            m = (p1 + 1.0).dpowf((r - from).dmin(b2 - from) as f32);
        }
        if s <= b3 && b2 < r {
            let from = s.dmax(b2);
            m *= (p2 + 1.0).dpowf((r - from).dmin(b3 - from) as f32);
        }
        if b3 < r {
            m *= (p3 + 1.0).dpowf((r - s.dmax(b3)) as f32);
        }
        m
    }

    /// Supported here (every kind the export knows).
    pub fn item_supported(&self, i: usize) -> bool {
        self.geraldo_items[i].kind != "self"
    }

    /// Can be bought now: Geraldo placed, unlocked, in stock, affordable, and nothing it's
    /// blocked by (blockPurchaseIfTowerPlaced) on the map.
    pub fn item_ready(&self, i: usize) -> bool {
        self.geraldo().is_some()
            && self.item_supported(i)
            && self.item_unlocked(i)
            && self.item_stock(i) > 0
            && self.cash >= self.item_cost(i)
            && !self.item_restricted(i)
    }

    /// A tower of the item's blockPurchaseIfTowerPlaced name is on the map (GeraldoItem.CheckLocation,
    /// @0x180fa4030: only the buyer's own towers of that name block it).
    pub fn item_restricted(&self, i: usize) -> bool {
        let it = &self.geraldo_items[i];
        !it.block_if_placed.is_empty()
            && self.towers.iter().any(|t| t.sub.as_ref().is_some_and(|s| s.spec.name == it.block_if_placed && (self.item_player().is_none() || self.item_owner(s.parent) == self.item_player())))
    }

    /// The item is used on the map (a point or a tower) rather than at once.
    pub fn item_needs_target(&self, i: usize) -> bool {
        self.geraldo_items[i].kind != "rejuv"
    }

    /// The entry of `list` for Geraldo's level: the highest level reached.
    fn for_level<T: Clone>(&self, list: &[(u32, T)]) -> Option<T> {
        let lv = self.geraldo_level();
        list.iter().filter(|(l, _)| *l <= lv).max_by_key(|(l, _)| *l).map(|(_, v)| v.clone())
    }

    fn param(&self, i: usize, k: &str) -> f32 {
        self.geraldo_items[i].params.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32
    }

    /// Whether item `i` could be used at `p` now, as `use_item`'s checks, without using it: the
    /// placement icon's colour (InGameObjects.IconUpdate @0x1815b7330: white where it can go, red
    /// (1, 0, 0) where it can't).
    pub fn item_spot_ok(&self, i: usize, p: [f32; 2]) -> bool {
        if !self.item_ready(i) {
            return false;
        }
        let it = &self.geraldo_items[i];
        let Some(g) = self.geraldo() else { return false };
        match it.kind.as_str() {
            "tower" => self.for_level(&it.towers).is_some_and(|spec| {
                self.land_clear(p, spec.radius)
                    && !self.towers.iter().any(|t| t.sub.is_none() && self.on_tower(t, p, spec.radius))
            }),
            "track" => self.for_level(&it.projectiles).is_some() && self.track_within(p, 10.0),
            "sauce" => match (self.tower_under(p), self.for_level(&it.towers)) {
                (Some(t), Some(spec)) => self.item_sub_ok(t) && self.item_takes(i, t)
                    && !self.towers.iter().any(|o| o.sub.as_ref().is_some_and(|s| s.parent == self.towers[t].id && s.spec.name == spec.name)),
                _ => false,
            },
            "rabbit" => self.for_level(&it.towers).is_some() && (self.land_clear(p, 0.0) || self.track_within(p, 10.0)) && {
                let (gp, r) = (self.towers[g].pos, self.tier(g).map_or(0.0, |t| t.range));
                (gp[0] - p[0]).powi(2) + (gp[1] - p[1]).powi(2) <= r * r
            },
            "rejuv" => true,
            "cape" => self.tower_under(p).is_some_and(|t| {
                self.item_takes(i, t) && self.tower_defs[self.towers[t].def].0 == it.params.get("targetTowerBaseId").and_then(|v| v.as_str()).unwrap_or("DartMonkey")
                    && (0..3).all(|k| self.towers[t].tiers[k] as f32 <= self.param(i, &format!("path{}TierMax", k + 1)))
                    && self.tower_defs.iter().any(|(n, _)| n == it.params.get("resultingTowerName").and_then(|v| v.as_str()).unwrap_or("SuperMonkey"))
            }),
            "pickles" | "stone" | "potion" | "fertilizer" => self.tower_under(p).is_some_and(|t| self.item_sub_ok(t) && self.item_takes(i, t)),
            _ => false,
        }
    }

    /// The version of a boost's mutator Geraldo at `level` gives (GetMutator's index, by the item's own levels).
    fn item_version(&self, i: usize, level: u32) -> u8 {
        let from = |k: &str| { let at = self.param(i, k); at > 0.0 && level as f32 >= at };
        match self.geraldo_items[i].kind.as_str() {
            "pickles" => if from("bonusFortDamageAtV2") { 2 } else { from("bonusFortDamageAt") as u8 },
            "potion" => if from("upgradeV3At") { 2 } else { from("upgradeV2At") as u8 },
            "stone" => from("bonusPierceAtLevel") as u8,
            _ => 0,
        }
    }

    /// The boost items' tower test: Tower.IsSelectable (VERIFIED-DECOMP 58.2 @0x180d19050), which every item behaviour's
    /// IsPositionValid / IsTowerValid asks, so a Sentry takes them. A Beast Handler's beasts are picked as their handler.
    /// RRBTD6_NO_ITEMSENTRY: no sub-tower.
    fn item_sub_ok(&self, t: usize) -> bool {
        let Some(sb) = self.towers[t].sub.as_ref() else { return true };
        sb.spec.selectable
            && !env_flag!("RRBTD6_NO_ITEMSENTRY")
            && self.towers.iter().find(|x| x.id == sb.parent).is_some_and(|x| self.tower_defs[x.def].0 != "BeastHandler")
    }

    /// VERIFIED-DECOMP P-ITEMTAKES: the towers the shop lets an item be used on, its behaviour's IsPositionValid (58.2: JarOfPickles
    /// @0x1812e3ef0 and IsTowerValid @0x1812e4190, SharpeningStone @0x1812e7e70, @0x1812e8060 and the model's @0x1814943e0,
    /// SeeInvisibilityPotion @0x1812e7580, Fertilizer @0x1812e15c0 and the model's @0x181482620, BottleHotSauceBehaviorModel
    /// @0x18147bb50, GeraldoChangeTowerBehavior.CheckLocation @0x180fa2f20). None on a Paragon, none on a tower that has as good a
    /// one. Pickles: a tower with a weapon, or a Beast Handler with a beast, but no Banana Farm; the stone: one with damage that
    /// Lead and Frozen are immune to; the potion below level 14: one that can't see all Camo; fertilizer: a Banana Farm; the
    /// cape: the new tower must be allowed too. Bought by the recorder it isn't asked (`purchase_item`).
    /// RRBTD6_NO_ITEMTAKES: any tower.
    fn item_takes(&self, i: usize, t: usize) -> bool {
        if env_flag!("RRBTD6_NO_ITEMTAKES") {
            return true;
        }
        let (tw, it) = (&self.towers[t], &self.geraldo_items[i]);
        let name = self.tower_defs[tw.def].0.as_str();
        let kind = it.kind.as_str();
        if kind == "cape" {
            let to = it.params.get("resultingTowerName").and_then(|v| v.as_str()).unwrap_or("SuperMonkey");
            return self.tower_defs.iter().position(|(n, _)| n == to)
                .is_some_and(|d| self.challenge_room(d) != Some(0) && !self.locked.iter().any(|x| x == to)) && self.challenge_tiers_left();
        }
        let old = tw.items.iter().any(|(k, _)| *k == i).then(|| self.item_version(i, self.item_levels.get(&(tw.id, i)).copied().unwrap_or(0)));
        if self.paragon_rooted(t) || old.is_some_and(|v| v >= self.item_version(i, self.geraldo_level())) {
            return false;
        }
        let Some(tier) = self.tier(t) else { return false };
        // (IgnoreAllMutatorsTowerModel.)
        if matches!(kind, "stone" | "sauce" | "fertilizer") && self.power_ignore_mutators.contains(&tw.def) {
            return false;
        }
        if kind != "fertilizer" && matches!(name, "DungeonStatue" | "TranceTotem") {
            return false;
        }
        // (A Beast Handler: its beasts.)
        let models = || std::iter::once(tier).chain(tier.pets.iter().map(|p| p.tier.as_ref()));
        match kind {
            "pickles" => name != "BananaFarm" && item_attacks(tier).any(|a| !a.weapons.is_empty()) || name == "BeastHandler" && !tier.pets.is_empty(),
            "stone" => models().any(item_sharp),
            "potion" => (name == "BeastHandler" || item_attacks(tier).any(|a| !a.weapons.is_empty()))
                && (self.item_version(i, self.geraldo_level()) > 0 || models().any(|m| item_attacks(m).any(|a| !a.camo))),
            "fertilizer" => name == "BananaFarm",
            _ => true,
        }
    }

    /// Buys item `i` and uses it at `p` (a spot for towers and track items, the tower there
    /// for boosts). False (nothing spent) when it can't be used there.
    /// CreateSoundOnGeraldoItemModel.
    fn item_sound(&mut self, i: usize) {
        if let Some(name) = self.geraldo_items[i].sound.clone() {
            self.start_sound(&name, Room::ITEM, 0.0);
        }
    }

    /// CreateEffectOnGeraldoItem.Activate (VERIFIED-DECOMP 58.2 @0x1812df6b0): its effect where the item is used, whatever its other
    /// behaviours made of it (display only).
    fn item_use_fx(&mut self, i: usize, p: [f32; 2]) {
        for fx in self.items_worn()[i].use_fx.clone() {
            self.place_fx.push((p, fx, 1.0));
        }
    }

    pub fn use_item(&mut self, i: usize, p: [f32; 2]) -> bool {
        if !self.item_ready(i) {
            return false;
        }
        // (The shop only sends a cape aimed where its CheckLocation allows: IsPositionValid.)
        // (The Pet Rabbit's too, P-RABBITANYWHERE.)
        // (The boosts': P-ITEMTAKES.)
        if matches!(self.geraldo_items[i].kind.as_str(), "cape" | "rabbit" | "pickles" | "stone" | "potion" | "fertilizer" | "sauce") && !self.item_spot_ok(i, p) {
            return false;
        }
        self.ensure_stock();
        let ok = self.item_effect(i, p);
        if ok {
            self.pay_item(i);
            self.item_sound(i);
            self.item_use_fx(i, p);
        }
        ok
    }

    /// PurchaseGeraldoItemAction (UnityToSimulation.PurchaseGeraldoItem_Impl @0x18158e210):
    /// GeraldoPurchaseManager.CanPurchase (@0x180f34000: the modified cost within the player's
    /// cash, stock left), then Activate (@0x180f33c50): the cost paid, the stock taken, then the
    /// item's GeraldoItemBehaviors' own Activate, which find their target themselves and may do
    /// nothing. No behaviour places an item's towerId tower (GeraldoItem.Activate is empty;
    /// the shop places those like a bought tower: GeraldoShopMenuUi.StartPlacement): bought this
    /// way it is only paid for (recordings geraldo_item_ShootyTurret / GenieBottle /
    /// dart_paragon_totem*: no such tower). False when it couldn't be bought.
    /// (Activate also adds the cost to Geraldo's additionalCashSpent (+0x18c), a statistic: `pay_item`.)
    pub fn purchase_item(&mut self, i: usize, p: [f32; 2]) -> bool {
        if self.geraldo().is_none() || self.item_stock(i) == 0 || self.cash < self.item_cost(i) {
            return false;
        }
        self.ensure_stock();
        self.pay_item(i);
        self.item_sound(i);
        if self.geraldo_items[i].kind != "tower" {
            self.item_effect(i, p);
        }
        self.item_use_fx(i, p);
        true
    }

    /// The purchase itself: cash, then GeraldoShopInventory.DeductStock (@0x180f7e6b0): bought
    /// from a full stock, its refill countdown starts over at the current round.
    fn pay_item(&mut self, i: usize) {
        let cost = self.item_cost(i);
        // GeraldoPurchaseManager.Activate: Simulation.RemoveCash(cost, CashSource.GeraldoPurchase),
        // which counts in Simulation.cashSpent (the Cash Spent Tracker, the end screen's Cash Spent).
        self.cash -= cost;
        if cost > 0.0 {
            self.stats.cash_spent += cost;
            // (Geraldo's additionalCashSpent: P-ADDSPENT, `cash_spent_on`.)
            if let Some(id) = self.geraldo().map(|g| self.towers[g].id) {
                self.tower_counts.entry(id).or_default().extra_spent += cost;
            }
        }
        let (slot, max, round) = (self.stock_slot(), self.geraldo_items[i].max, self.round as i32);
        if let Some(s) = self.geraldo_stock.get_mut(slot).and_then(|v| v.get_mut(i)) {
            if s.qty >= 1 {
                if s.qty == max {
                    s.last = round;
                }
                s.qty -= 1;
            }
        }
    }

    /// Item `i`'s own Activate at `p`: false (nothing done) when its spot doesn't take it.
    fn item_effect(&mut self, i: usize, p: [f32; 2]) -> bool {
        let it = self.items_worn()[i].clone();
        let Some(g) = self.geraldo() else { return false };
        let gid = self.towers[g].id;
        // Tower items may go on any player's tower: JarOfPicklesBehavior.IsTowerValid
        // (@0x180fa4da0), GeraldoChangeTowerBehavior.IsPositionValid (@0x180fa30c0) and
        // BottleHotSauceBehavior.CheckLocation (@0x180f92d00) check no owner.
        let ok = match it.kind.as_str() {
            "tower" => match self.for_level(&it.towers) {
                // HYPOTHESIS P-ITEMTOWER: placed like a land tower of its footprint, owned by
                // Geraldo (pops credited to him when its model says so).
                Some(spec) if self.land_clear(p, spec.radius) && !self.towers.iter().any(|t| t.sub.is_none() && self.on_tower(t, p, spec.radius)) => {
                    let (made, expires) = (self.next_id, spec.expires);
                    self.spawn_sub(spec, p, gid, false);
                    self.item_worth(i, made, expires);
                    true
                }
                _ => false,
            },
            "track" => match self.for_level(&it.projectiles) {
                // On the track: within 10 units of it.
                Some(proj) if self.track_within(p, 10.0) => {
                    // GeraldoCreateProjectile.CreateProjectile (VERIFIED-DECOMP @0x180fa38b0): its
                    // Rotation 0, or with randomRotation syncedRandom.Next(0, 360) degrees.
                    let rot = if it.params.get("random_rotation").and_then(|v| v.as_bool()).unwrap_or(false) {
                        self.synced_range(0, 360) as f32
                    } else {
                        0.0
                    };
                    let dir = 0.0;
                    let single = Emission { closest_anim: 0, closest_fx: None, track_exit: None, at_tower: false, kind: "Single".into(), adora_between: None, cone: 0.0, main_rot: false, line_grow: None, line_end: None, line_end_shares: false, line_target_end: false, line_initial: None, line_fx: None, eject_random: 0.0, use_speed: false, speed_min: 1.0, speed_max: 1.0, count: 1, angle: 0.0, spread: 0.0, offset_start: 0.0, target_spread: 0.0, markers: Vec::new(), secondary: None, random_angle: 0.0, offset: 0.0, dir_off: None, arc_off: None, line_plain: false, line_tower_rot: false, line_ignore_blockers: false, line_from_target: None, pool_every: 0, with_tower: None, air_rot: false, proj_rot: false, towards: false, over_time: None, supply: Vec::new(), closest: Vec::new()};
                    let tiers = self.towers[g].tiers;
                    let saved = self.emit_rot;
                    self.emit_rot = Some(rot);
                    self.emit(&Origin::Tower, p, dir, &single, &proj, None, tiers, gid);
                    self.emit_rot = saved;
                    true
                }
                _ => false,
            },
            // BottleHotSauceBehavior: a fire-breathing creature orbits the tower for 5 rounds
            // (pops credited to it). CheckLocation (VERIFIED-DECOMP @0x180f92d00): not a tower
            // already mutated by "BottleHotSauce" (one sauce at a time), not Paragon-based, and
            // BottleHotSauceBehaviorModel.IsTowerModelValid (VERIFIED-DISASM @0x181117b70):
            // TechBot / GenieBottle yes; a Paragon, a Beast Handler pet, DungeonStatue,
            // Spirit-Tower, TranceTotem no (pets and the Spirit are sub-towers here); else
            // without one behaviour type (unresolved; STAND-IN: any other tower).
            "sauce" => match (self.tower_under(p), self.for_level(&it.towers)) {
                (Some(t), Some(spec))
                    if self.item_sub_ok(t)
                        && !self.paragon_rooted(t)
                        && !matches!(self.tower_defs[self.towers[t].def].0.as_str(), "DungeonStatue" | "TranceTotem")
                        && !self.towers.iter().any(|o| o.sub.as_ref().is_some_and(|s| s.parent == self.towers[t].id && s.spec.name == spec.name)) =>
                {
                    let (pos, id) = (self.towers[t].pos, self.towers[t].id);
                    self.spawn_sub(spec, pos, id, false);
                    true
                }
                _ => false,
            },
            // PetRabbitBehavior: a pet rabbit on land or track (its footprint blocks nothing);
            // PetRabbitMergeModel: once there are enough they become a Wererabbit.
            // (P-RABBITHOP, `rabbit_merge`; with its switch, where the last rabbit went.)
            // PetRabbitBehavior.CheckLocation (@0x180fa5330): within Geraldo's range (his
            // towerModel.range, squared distance) as well as Map.CanPlace.
            "rabbit" => match self.for_level(&it.towers) {
                // P-RABBITANYWHERE (VERIFIED-DECOMP PetRabbitBehavior.Activate 58.2 @0x1812e4570: only CheckLocation @0x1812e4720 asks the distance): that is the shop's check (`item_spot_ok`); Activate itself places it
                // anywhere. Recordings cov_shop/cov_geraldo_4 and _5 rt 520: 82 and 65 from him. RRBTD6_NO_RABBITANYWHERE.
                Some(spec) if !env_flag!("RRBTD6_NO_RABBITANYWHERE") || (self.land_clear(p, 0.0) || self.track_within(p, 10.0)) && {
                    let (gp, r) = (self.towers[g].pos, self.tier(g).map_or(0.0, |t| t.range));
                    (gp[0] - p[0]).powi(2) + (gp[1] - p[1]).powi(2) <= r * r
                } => {
                    let name = spec.name.clone();
                    self.spawn_sub(spec, p, gid, false);
                    self.wander_start(i);
                    if let Some((n, were)) = it.merge.clone().filter(|_| env_flag!("RRBTD6_NO_RABBITHOP")) {
                        let rabbits: Vec<usize> = (0..self.towers.len())
                            .filter(|&t| self.towers[t].sub.as_ref().is_some_and(|s| s.parent == gid && s.spec.name == name))
                            .collect();
                        if rabbits.len() as u32 >= n.dmax(1) {
                            for &t in rabbits.iter().rev() {
                                self.towers.remove(t);
                                self.removed.push((t, usize::MAX));
                            }
                            self.spawn_sub(were, p, gid, false);
                        }
                    }
                    true
                }
                _ => false,
            },
            "rejuv" => {
                let before = self.lives;
                self.add_lives(self.param(i, "lives") as f64);
                // (RejuvPotionBehavior.Activate 58.2 @0x1812e6e20: the lives gained, 0 too, at the map's centre.)
                if let Some(fx) = it.params.get("text_fx").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
                    self.text_fx.push(([0.0, 0.0], fx.into(), format!("+{}", (self.lives - before) as i64), self.param(i, "text_life"), 0.0));
                }
                true
            }
            // GeraldoChangeTowerBehavior.Activate (VERIFIED-DECOMP @0x180fa23b0) takes whatever
            // tower is there (the Dart Monkey / tier checks are only its CheckLocation's, the
            // shop's): recording geraldo_item_WornHerosCape_r40 aims it at Geraldo, who becomes a
            // Super Monkey.
            "cape" => match self.tower_under(p) {
                Some(t) => self.cape_change(i, t),
                None => false,
            },
            "pickles" | "stone" | "potion" | "fertilizer" => match self.tower_under(p) {
                Some(t) if self.item_sub_ok(t) => {
                    let mut rounds = self.param(i, "rounds").dmax(1.0);
                    // See Invisibility Potion: lasts roundsUpgradedTo from upgradeV2At.
                    if it.kind == "potion" && self.geraldo_level() as f32 >= self.param(i, "upgradeV2At") && self.param(i, "upgradeV2At") > 0.0 {
                        rounds = self.param(i, "roundsUpgradedTo").dmax(rounds);
                    }
                    let level = self.geraldo_level();
                    let tw = &mut self.towers[t];
                    tw.items.retain(|(k, _)| *k != i);
                    tw.items.push((i, rounds as u32));
                    let id = tw.id;
                    if let Some(me) = self.item_player() {
                        self.item_buyers.insert((id, i), me);
                    }
                    self.item_levels.insert((id, i), level);
                    true
                }
                _ => false,
            },
            _ => false,
        };
        ok
    }

    /// GeraldoChangeTowerBehavior.Activate on tower `t` (VERIFIED-DECOMP @0x180fa23b0): a new
    /// tower of resultingTowerName (GameModel.GetTowerWithName: the 0-0-0 Super Monkey; or
    /// upgradedTowerName from Geraldo's upgradedTowerUnlockedAt) made where `t` stands
    /// (TowerManager.CreateTower, at the end of the list), its timed mutators carried over
    /// (here: Geraldo items' boosts; HYPOTHESIS P-CAPEMUTATORS: none on the ban lists), its
    /// damageDealt and cashEarned copied, worth = the item's cost (GeraldoItemModel.cost as the
    /// difficulty left it) + `t`'s, the upgrade blocker capping its paths at
    /// resultingPathNTierMax when any pathNTierMax is set, `t`'s targeting; then `t` is
    /// destroyed (TowerManager.DestroyTower: not sold).
    fn cape_change(&mut self, i: usize, t: usize) -> bool {
        let it = self.geraldo_items[i].clone();
        let pstr = |k: &str| it.params.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let mut to = pstr("resultingTowerName");
        let upgraded = pstr("upgradedTowerName");
        if !upgraded.is_empty() && self.geraldo().is_some() && self.geraldo_level() as f32 >= self.param(i, "upgradedTowerUnlockedAt") {
            to = upgraded;
        }
        let Some(def) = self.tower_defs.iter().position(|(n, _)| *n == to) else { return false };
        let old = &self.towers[t];
        let (pos, old_id, worth, damage, cash_earned, target, items) =
            (old.pos, old.id, old.invested, old.damage, old.cash_earned, old.target, old.items.clone());
        // (CreateTower is free: the place's own cost and statistics undone.)
        let (cash, placed) = (self.cash, self.stats.towers_placed);
        self.cash = f64::MAX;
        let id0 = self.next_id;
        let made = self.place_at(def, pos, false);
        self.cash = cash;
        self.stats.towers_placed = placed;
        let Some(nt) = made.then(|| self.towers.iter().rposition(|x| x.sub.is_none() && x.id >= id0)).flatten() else { return false };
        let c = it.cost as i32;
        let cost = super::scaled_int(c, self.cost_mult) as f32;
        let tw = &mut self.towers[nt];
        tw.invested = (cost + worth as f32) as f64;
        tw.damage = damage;
        tw.cash_earned = cash_earned;
        tw.target = target;
        tw.items = items;
        let new_id = tw.id;
        for &(k, _) in &self.towers[nt].items.clone() {
            if let Some(b) = self.item_buyers.get(&(old_id, k)).copied() {
                self.item_buyers.insert((new_id, k), b);
            }
            if let Some(l) = self.item_levels.get(&(old_id, k)).copied() {
                self.item_levels.insert((new_id, k), l);
            }
        }
        // (Co-op: CreateTower with `t`'s owner.)
        if let Some(o) = self.item_owner(old_id) {
            if let Some(w) = self.coop_wallets.as_mut() {
                w.owners.insert(new_id, o);
            }
        }
        if (1..=3).any(|k| self.param(i, &format!("path{k}TierMax")) >= 0.0) {
            self.towers[nt].tier_cap = self.param(i, "resultingPath1TierMax").dmax(0.0) as u8;
        }
        // Then Simulation.SpawnEffect (VERIFIED-DECOMP Activate @0x180fa23b0) of the model's
        // effectAtTowerId (WornHerosCapeTransformation, game.json params.effect_fx) at the new
        // tower. Display only (place_fx); UpgradeEffect on data from before effect_fx.
        let fx = pstr("effect_fx");
        self.place_fx.push((pos, if fx.is_empty() { "UpgradeEffect".into() } else { fx }, 1.0));
        // TowerManager.DestroyTower: gone, with what goes with it.
        if let Some(t) = self.towers.iter().position(|x| x.id == old_id) {
            let tw = self.towers.remove(t);
            self.towers.retain(|o| !o.sub.as_ref().is_some_and(|s| (s.pet || s.spec.with_parent) && s.parent == tw.id));
        }
        true
    }

    /// The boosts of Geraldo items on tower `t`, into its buffs.
    pub(super) fn item_buffs(&self, t: usize, b: &mut Buff) {
        // P-ITEMSUBS: the item behaviours' Activate goes through Tower.AddMutatorIncludeSubTowers (VERIFIED-DECOMP: pickles 58.2
        // @0x1812e3af0, stone @0x1812e7b10, potion @0x1812e70f0, fertilizer @0x1812e1380), so the tower's sub-towers have them too, a
        // Beast Handler's pets as with P-STUNPET. Recording cov_shop/cov_geraldo_0: a Jar of Pickles at rt 1320, the Microraptor
        // bites every 68 frames from its bite of 1295, not 51. RRBTD6_NO_ITEMSUBS.
        let t = match self.towers[t].sub.as_ref() {
            Some(s) if (s.pet || !s.spec.no_parent_mutators) && !env_flag!("RRBTD6_NO_ITEMSUBS") => self.tower_by_id(s.parent).unwrap_or(t),
            _ => t,
        };
        // Co-op: the level of the buyer's Geraldo (GeraldoItemBehavior.GetGeraldo(inputId)).
        let coop = self.coop_wallets.is_some();
        let level = |i: usize| -> f32 {
            if let Some(&l) = self.item_levels.get(&(self.towers[t].id, i)) {
                return l as f32;
            }
            let buyer = if coop { self.item_buyers.get(&(self.towers[t].id, i)).copied() } else { None };
            if coop && buyer.is_none() { return 0.0; }
            self.geraldo_of(buyer).map_or(0, |g| self.towers[g].tiers[0] as u32) as f32
        };
        for &(i, _) in &self.towers[t].items {
            let Some(it) = self.geraldo_items.get(i) else { continue };
            match it.kind.as_str() {
                // JarOfPicklesMutator.Mutate (VERIFIED-DECOMP @0x181123150): every WeaponModel's
                // rate x (1 / attackSpeedScale) (slower: 0.75 -> x1.333; recording
                // geraldo_item_JarOfPickles_r40, 27 Dart throws where x0.75 gave 48), every
                // DamageModel +damageIncrease.
                // JarOfPicklesBehavior.Activate (@0x180fa4700) picks the mutator by Geraldo's
                // level: from bonusFortDamageAt (version 1) / bonusFortDamageAtV2 (version 2) every
                // damaging ProjectileModel also gets fortModifier / fortModifierV2, a
                // DamageModifierForTagModel "Fortified" x1 + bonusFortDamage / bonusFortDamageV2
                // (JarOfPicklesBehaviorModel..ctor @0x181122d40).
                "pickles" => {
                    b.rate_mult *= 1.0 / self.param(i, "attackSpeedScale").dmax(0.01);
                    b.damage_add += self.param(i, "damageIncrease");
                    if !env_flag!("RRBTD6_NO_PICKLESDESC") {
                        b.damage_desc += self.param(i, "damageIncrease"); // (P-PICKLESDESC: every DamageModel.)
                    }
                    let lv = level(i);
                    let add = if lv >= self.param(i, "bonusFortDamageAtV2") {
                        Some(self.param(i, "bonusFortDamageV2"))
                    } else if lv >= self.param(i, "bonusFortDamageAt") {
                        Some(self.param(i, "bonusFortDamage"))
                    } else {
                        None
                    };
                    if let Some(add) = add {
                        b.tag_mods.push(crate::data::TagMod { tag: "Fortified".into(), mult: 1.0, add, all: false, moab_add: None, sauda: None, over: false, custom: false, bounced: false });
                    }
                }
                // SharpeningStoneBehaviorModel: +pierceIncrease (+bonusPierce from bonusPierceAtLevel).
                "stone" => {
                    b.pierce_add += self.param(i, "pierceIncrease");
                    if level(i) >= self.param(i, "bonusPierceAtLevel") && self.param(i, "bonusPierceAtLevel") > 0.0 {
                        b.pierce_add += self.param(i, "bonusPierce");
                    }
                }
                // SeeInvisibilityPotionBehaviorModel: camo detection (range x upgradedRangeScale
                // from upgradeV2At).
                // SeeInvisibilityPotionMutator.Mutate (VERIFIED-DECOMP @0x18112f5b0), its version by
                // Geraldo's level at Activate (@0x180fa7cf0): from upgradeV2At the tower's range and
                // each attack's without fixedRange x upgradedRangeScale, each attack's first
                // TravelStrait lifespan + (scale - 1) x the unmutated one's (recording
                // geraldo_item_SeeInvisibilityPotion_r40: the buffed darts live a frame longer);
                // from upgradeV3At every damaging ProjectileModel gets camoModifier, "Camo" x1 +
                // bonusCamoDamage (SeeInvisibilityPotionBehaviorModel..ctor @0x18112ef70).
                "potion" => {
                    b.camo = true;
                    let lv = level(i);
                    if lv >= self.param(i, "upgradeV2At") && self.param(i, "upgradeV2At") > 0.0 {
                        let scale = self.param(i, "upgradedRangeScale");
                        b.range_m *= scale;
                        b.range_life_mult += scale - 1.0;
                    }
                    if lv >= self.param(i, "upgradeV3At") && self.param(i, "upgradeV3At") > 0.0 {
                        b.tag_mods.push(crate::data::TagMod { tag: "Camo".into(), mult: 1.0, add: self.param(i, "bonusCamoDamage"), all: false, moab_add: None, sauda: None, over: false, custom: false, bounced: false });
                    }
                }
                // FertilizerBehaviorModel: income x cashScale.
                "fertilizer" => b.income_mult *= self.param(i, "cashScale").dmax(0.0),
                _ => {}
            }
        }
    }

    /// A player left and `to` got their Geraldo (Simulation.RedistributePlayerInventory ->
    /// GeraldoShopInventory.CombineStock, VERIFIED-DECOMP @0x180f7e500): each item's stock is
    /// added, capped at the item's maximum; the unlock round (except the Rare Quincy action
    /// figure's: kept, or theirs when unset) and the countdown keep the earlier of the two set ones.
    pub(crate) fn combine_item_stock(&mut self, from: u8, to: u8) {
        let (f, t) = (from as usize, to as usize);
        let Some(theirs) = self.geraldo_stock.get(f).cloned().filter(|v| !v.is_empty()) else { return };
        self.ensure_stock_for(t);
        let earlier = |a: i32, b: i32| {
            let x = if a >= 0 { a } else { b };
            let y = if b >= 0 { b } else { a };
            y.dmin(x)
        };
        for (i, s) in theirs.iter().enumerate() {
            let (max, quincy) = (self.geraldo_items[i].max, self.geraldo_items[i].name.contains("RareQuincyActionFigure"));
            let mine = &mut self.geraldo_stock[t][i];
            mine.qty = (mine.qty + s.qty).dmin(max);
            if !quincy {
                mine.start = earlier(mine.start, s.start);
            } else if mine.start == -1 && s.start != -1 {
                mine.start = s.start;
            }
            mine.last = earlier(mine.last, s.last);
        }
        self.geraldo_stock[f].clear();
    }

    /// Round end: boosts count down; then GeraldoShopInventory.OnRoundEnd (VERIFIED-DECOMP
    /// @0x180f7f3b0, an OnEarlyRoundEnd delegate, every player's shop, Geraldo placed or not), with
    /// r the next round: each unlocked item below its maxQuantity refills amountToReplenish (up
    /// to the maximum) once r reaches its countdown start + roundsToReplenish, and the countdown
    /// starts over at r; an onlyReplenishIfNonePlaced item with a towerId whose tower its player
    /// has placed only starts over. An item at its maximum keeps restarting the countdown.
    pub(super) fn items_round_end(&mut self) {
        for tw in &mut self.towers {
            tw.items.retain_mut(|(_, r)| {
                *r = r.saturating_sub(1);
                *r > 0
            });
        }
        let r = self.round as i32;
        let coop = self.coop_wallets.is_some();
        for slot in 0..self.geraldo_stock.len() {
            for i in 0..self.geraldo_stock[slot].len() {
                let it = &self.geraldo_items[i];
                let s = &self.geraldo_stock[slot][i];
                if s.last == -1 {
                    continue;
                }
                if s.qty >= it.max {
                    self.geraldo_stock[slot][i].last = r;
                    continue;
                }
                if r < s.last + it.every as i32 {
                    continue;
                }
                // (GeraldoItemModel.DoesTowerIdMatch over the player's towers: the item's
                // towers are its sub-towers here, owned by their Geraldo's player.)
                let placed = it.only_if_none
                    && it.kind == "tower"
                    && self.towers.iter().any(|t| {
                        t.sub.as_ref().is_some_and(|sb| {
                            (!coop || self.item_owner(sb.parent) == Some(slot as u8)) && it.towers.iter().any(|(_, sp)| sp.name == sb.spec.name)
                        })
                    });
                let (amount, max) = (it.amount, it.max);
                let s = &mut self.geraldo_stock[slot][i];
                if !placed {
                    s.qty = (s.qty + amount).dmin(max);
                }
                s.last = r;
            }
        }
    }
}
