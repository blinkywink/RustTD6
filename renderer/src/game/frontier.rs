//! VERIFIED-DECOMP P-FRONTIER: the behaviours of Frontier's bloons (58.2), which mods send out: Aura (BloonSpeedUpZone), Diamond
//! (CapReceivedDamage, IncreasePierceConsumption), Glass (GlassBloonBehavior), Dynamite (DynamiteBloonBehavior), Retribution
//! (RetributionBloonBehavior) and Ringleader (RingleaderBloonBehavior). Any bloon a mod gives one has it.
//! docs/dev/research/mods-import.md "Frontier's bloons". RRBTD6_NO_FRONTIER.
use super::*;
use crate::data::BloonBehaviors;

/// One such bloon's own state, by its layer.
#[derive(Clone, Default, rrbtd6_snap::Snap)]
pub struct FrontierBloon {
    layer: u64,
    /// The bloon's id, kept through its pops.
    id: u64,
    /// Its zone's inZone list (bloon ids) and the mutator it gives.
    inside: Vec<u64>,
    /// DynamiteBloonBehavior.ignitedAt, lastCollidedTower, towerIgnitedWith and isDetonated.
    lit: Option<u64>,
    touched: u64,
    lit_by: u64,
    blown: bool,
    /// RetributionBloonBehavior.currentHitCount.
    hits: i32,
    /// RingleaderBloonBehavior.currentBarrierHealth and barrierBrokenAt.
    barrier: f32,
    broken: Option<u64>,
}

/// BloonSpeedMutator's and SpeedCapMutator's id here (one of an id counts, as for any mutator).
const SPEED: &str = "BloonSpeedUpZone";
pub(super) const CAP: &str = "RingleaderSpeedCap";

impl Game {
    fn frontier_of(&self, kind: usize) -> Option<&BloonBehaviors> {
        self.defs[kind].frontier.as_deref().filter(|_| !env_flag!("RRBTD6_NO_FRONTIER"))
    }

    fn frontier_state(&mut self, i: usize) -> &mut FrontierBloon {
        let (layer, id) = (self.bloons[i].layer, self.bloons[i].id);
        let k = match self.frontier.iter().position(|f| f.layer == layer) {
            Some(k) => k,
            None => {
                let barrier = self.defs[self.bloons[i].kind].frontier.as_ref().and_then(|b| b.ringleader.as_ref()).map_or(0.0, |r| r.health);
                self.frontier.push(FrontierBloon { layer, id, barrier, ..Default::default() });
                self.frontier.len() - 1
            }
        };
        &mut self.frontier[k]
    }

    /// IncreasePierceConsumption.addition of a bloon of `kind`.
    pub(super) fn frontier_pierce_add(&self, kind: usize) -> Option<f32> {
        self.frontier_of(kind)?.pierce_add
    }

    /// Bloon.GetModifiedBloonDamage's part of these: CapReceivedDamage (@0x181320100: only a larger hit) and IncreaseDamageFromType
    /// (@0x181353b10: `amount` when the shot's original immunity mask is one of its types').
    pub(super) fn frontier_modified_damage(&self, i: usize, dmg: i32) -> i32 {
        let Some(b) = self.frontier_of(self.bloons[i].kind) else { return dmg };
        let mut dmg = dmg;
        if let Some((amount, masks)) = b.type_bonus.as_ref().filter(|b| b.1.contains(&self.hit_orig_imm) && self.pop_depth == 0) {
            let _ = masks;
            dmg = dmg.saturating_add(*amount as i32);
        }
        match b.cap {
            Some(c) if dmg as f32 > c => c as i32,
            _ => dmg,
        }
    }

    /// The bloon's behaviours hear of a hit before it takes the health (Bloon.ExecuteDamageTask @0x1812f1020), and of its pop
    /// (PreDegrade). A layer a stronger hit goes through is no bloon (BloonDegradeStepper).
    pub(super) fn frontier_hit(&mut self, i: usize, dmg: i32) {
        if self.pop_depth > 0 || self.frontier_of(self.bloons[i].kind).is_none() {
            return;
        }
        // VERIFIED-DECOMP P-BAREHIT: a shot's hit reaches Bloon.Damage from its Damage behaviour alone (Damage.Collide 58.2 @0x180fdca20), so
        // one without a DamageModel is no hit to RetributionBloonBehavior.Damage (@0x1813602b0, one more currentHitCount each). Recording
        // btd6mod_vrw_diamondback_r100 rt 240: winds 1467 and 1482 blow Retribution Bloons 1102, 1207 and 1240 back, and the next zap's
        // sound is drawn at 257. RRBTD6_NO_BAREHIT.
        if self.hit_bare && dmg <= 0 && !env_flag!("RRBTD6_NO_BAREHIT") {
            return;
        }
        let Some(b) = self.defs[self.bloons[i].kind].frontier.clone() else { return };
        let left = self.bloons[i].hp as i64 - dmg as i64;
        let by = self.hit_tower.unwrap_or(0);
        let now = self.sim_elapsed;
        if let Some(d) = b.dynamite.as_ref() {
            let s = self.frontier_state(i);
            // (PreCollision @0x18132a830: the tower of the last shot that would damage it.)
            if by != 0 {
                s.touched = by;
            }
            // Damage @0x1813298f0, Ignite @0x18132a060.
            if s.lit.is_none() && left as f32 <= d.trigger {
                s.lit = Some(now);
                s.lit_by = s.touched;
            }
            if left <= 0 {
                self.frontier_detonate(i);
            }
        }
        if let Some(r) = b.retribution.as_ref() {
            // Damage @0x1813602b0, PreDegrade @0x1813603b0.
            let s = self.frontier_state(i);
            s.hits += 1;
            if left < 1 {
                self.frontier_zap(by, r.pop_stun, &r.stun_fx);
            } else if s.hits >= r.hits {
                s.hits -= r.hits;
                self.frontier_zap(by, r.hit_stun, &r.stun_fx);
                // (Its sound is one of zapSounds by syncedRandom.Next(0, count), a tower stunned or not; the pop's isn't drawn. Recording
                // btd6mod_vrw_diamondback_r100: "R r 0 5" at rt 39 and 43, and every later random number moves on with it.)
                if r.sounds > 0 {
                    self.synced_range(0, r.sounds);
                }
            }
        }
    }

    /// RetributionBloonBehavior.Zap (@0x181360440): the tower that hit, a beast's handler for a beast, unless its model ignores stuns.
    fn frontier_zap(&mut self, tower: u64, secs: f32, fx: &str) {
        let Some(t) = self.towers.iter().position(|t| t.id == tower) else { return };
        let id = match &self.towers[t].sub {
            Some(s) if s.pet => s.parent,
            _ => tower,
        };
        let frames = (secs * 60.0) as i32 as f32;
        // VERIFIED-DECOMP P-ZAPALONE: Zap (58.2 @0x181360440) calls AddMutator itself (Tower vtable +0x2a8, 58.2 @0x180d084c0) with its
        // sub-tower argument 0, where AddMutatorIncludeSubTowers (@0x180d08150) passes 1 after giving each sub-tower its own: the tower's
        // sub-towers go on, and one made during the stun doesn't get it from TowerManager.CreateTower (P-SUBTIMEDMUT). Recording
        // btd6mod_vrw_diamondback_r100: a stunned Sun Temple's Spectre, made at rt 238, throws at 239. RRBTD6_NO_ZAPALONE.
        if env_flag!("RRBTD6_NO_ZAPALONE") {
            self.stun_with_subs(id, frames, fx);
            return;
        }
        let Some(t) = self.towers.iter().position(|t| t.id == id).filter(|&t| !self.ignores_stun(t)) else { return };
        let tw = &mut self.towers[t];
        (tw.boss_stun, tw.boss_stun_fx, tw.stun_alone) = (frames, fx.to_string(), true);
        if let Some(a) = tw.air.as_mut() {
            a.pm_switch = true;
        }
    }

    /// DynamiteBloonBehavior.Detonate (@0x181329960), once: its projectile, which passes over the bloon itself, credited to the tower
    /// that lit it, then StunTowersInRadiusAction.
    fn frontier_detonate(&mut self, i: usize) {
        let Some(d) = self.defs[self.bloons[i].kind].frontier.as_ref().and_then(|b| b.dynamite.clone()) else { return };
        let s = self.frontier_state(i);
        if std::mem::replace(&mut s.blown, true) {
            return;
        }
        let owner = s.lit_by;
        let b = &self.bloons[i];
        self.pop_emits.push((b.pos, d.projectile.clone(), d.emission.clone(), owner, 0.0, b.layer, b.height));
        self.boss_stun_towers(i, d.radius, d.stun, 1.0, &d.stun_fx);
    }

    /// GlassBloonBehavior.PreCollision (@0x18132f8b0): a shot that would do it nothing and was fired (Projectile.emittedFrom, +0x188) from outside
    /// flies back towards there, once. Recording btd6mod_vrw_frontier_r61 rt 9: its Direction is that to the bit. True when it is turned.
    pub(super) fn frontier_reflect(&mut self, p: usize, i: usize) -> bool {
        let Some((r, sounds)) = self.frontier_of(self.bloons[i].kind).and_then(|b| Some((b.reflect?, b.reflect_sounds))) else { return false };
        let (b, pr) = (&self.bloons[i], &self.projectiles[p]);
        let d = &self.defs[b.kind];
        if !reflectable(pr) || !pr.spec.damage_model || pr.spec.immune & b.properties(d) == 0 || pr.spec.immune_orig.unwrap_or(pr.spec.immune) == 0 || pr.hit.contains(&b.layer) {
            return false;
        }
        let r = pr.spec.radius + r;
        // (A straight shot's hit is found where both stood as the step began, its own move already made: P-HITLASTZ.)
        let moved = pr.spec.instant || pr.target_moved || (pr.target.is_some() && !pr.spec.only_target);
        let (at, bp) = if moved { (pr.pos, b.pos) } else { (pr.prev, b.prev) };
        let last = pr.emitted_at;
        if (last[0] - bp[0]).powi(2) + (last[1] - bp[1]).powi(2) <= r * r {
            // (One fired from inside goes on collidedWith all the same: through it, no pierce taken. vrw_frontier_r61 rt 18-20.)
            let layer = b.layer;
            self.projectiles[p].hit.push(layer);
            return true;
        }
        let v = [last[0] - at[0], last[1] - at[1]];
        let n = (v[0] * v[0] + v[1] * v[1]).sqrt();
        let layer = b.layer;
        let pr = &mut self.projectiles[p];
        pr.hit.push(layer);
        if n > 0.0 {
            let (x, y) = (v[0] / n, v[1] / n);
            let speed = pr.speed_frames();
            pr.dir = Some([x, -y]);
            pr.vel = [x * speed, y * speed];
            pr.grot = None;
            pr.look_h0 = None;
            pr.reflected = true;
            // (The pass comes before its TravelStrait: this step's move goes the new way.)
            if !moved && pr.spec.travel_strait && pr.spec.path.is_none() {
                pr.pos = [pr.prev[0] + pr.vel[0], pr.prev[1] + pr.vel[1]];
            }
            if sounds > 0 {
                self.synced_range(0, sounds);
            }
        }
        true
    }

    /// Lets go of the bloons in the zones of those gone.
    pub(super) fn frontier_process(&mut self) {
        if self.frontier.is_empty() && !self.bloons.iter().any(|b| self.defs[b.kind].frontier.is_some()) || env_flag!("RRBTD6_NO_FRONTIER") {
            return;
        }
        // (A zone gone with its bloon lets go of those in it: BloonExit.)
        // VERIFIED-DECOMP P-AURAPOPPED: one popped into its next layer lets go in its own turn only (`frontier_popped`).
        let on = !env_flag!("RRBTD6_NO_AURAPOPPED");
        let alive: FastSet<u64> = self.bloons.iter().map(|b| b.layer).collect();
        let ids: FastSet<u64> = self.bloons.iter().filter(|_| on).map(|b| b.id).collect();
        let (keep, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut self.frontier).into_iter().partition(|f| alive.contains(&f.layer) || !f.inside.is_empty() && ids.contains(&f.id));
        self.frontier = keep;
        for g in gone {
            for id in g.inside {
                self.frontier_leave(id);
            }
        }
    }

    /// VERIFIED-DECOMP P-AURAPOPPED: BloonSpeedUpZone.Initialise (58.2 @0x18131de70) puts a Zoned<Bloon> on the bloon's Entity, where it stays as a
    /// pop swaps the model and destroys the BloonSpeedUpZone (OnDestroy @0x18102db20 only ends the picture). Zoned.Process (@0x1829ab3a0, in the
    /// bloon's turn) finds its filter's target destroyed (IsInZone @0x1829aaf70) and lets all go then: the bloons older than the popped
    /// one have moved by then, and are fast for one frame more. Recording btd6mod_vrw_frontier_r61 rt 423, 791. RRBTD6_NO_AURAPOPPED.
    pub(super) fn frontier_popped(&mut self, i: usize) {
        let (layer, id) = (self.bloons[i].layer, self.bloons[i].id);
        while let Some(k) = self.frontier.iter().position(|f| f.id == id && f.layer != layer) {
            for x in self.frontier.remove(k).inside {
                self.frontier_leave(x);
            }
        }
    }

    /// VERIFIED-DECOMP P-AURAWIND: a blown bloon's move waits for its MoveWithWind's place (58.2 @0x18135a620, made by WindMutator.Mutate
    /// @0x180fedcc0; P-WINDLATE), its zone doesn't: Zoned.Process (@0x1829ab3a0) runs in the bloon's own, ahead of the moves of all those
    /// newer than it. Recording btd6mod_vrw_diamondback_r100 rt 244: Auras 767 and 1148, both blown back, come within 40 (39.63) and are
    /// fast at 245; rt 260: the blown 767 takes 1113 in before its move, which stays fast. RRBTD6_NO_AURAWIND. True when bloon `i`'s own
    /// has run so.
    pub(super) fn frontier_due_before(&mut self, i: usize) -> bool {
        if env_flag!("RRBTD6_NO_FRONTIER") || env_flag!("RRBTD6_NO_AURAWIND") {
            return false;
        }
        if self.frontier_due.0 != self.sim_elapsed {
            let due = self.bloons.iter().filter(|b| b.wind.is_some() && !b.held && b.scrap.is_none() && (b.born / 4 < self.sim_elapsed || b.lineage.is_none()) && self.defs[b.kind].frontier.is_some())
                .map(|b| (b.born, b.cseq, b.id, false)).collect();
            self.frontier_due = (self.sim_elapsed, due);
        }
        if self.frontier_due.1.is_empty() {
            return false;
        }
        let (at, id) = ((self.bloons[i].born, self.bloons[i].cseq), self.bloons[i].id);
        let mut now = Vec::new();
        for d in self.frontier_due.1.iter_mut().filter(|d| !d.3 && (d.0, d.1) <= at) {
            d.3 = true;
            now.push((d.0, d.1, d.2));
        }
        now.sort_unstable();
        for &(_, _, b) in &now {
            if let Some(k) = self.bloons.iter().position(|x| x.id == b) {
                let layer = self.bloons[k].layer;
                self.frontier_popped(k);
                self.frontier_turn(layer);
            }
        }
        self.frontier_due.1.iter().any(|d| d.2 == id)
    }

    /// Its bloon's behaviours, right after the bloon's own move: they stand behind it in the process list (Bloon.Process @0x1812f42b0
    /// only moves), so an Aura's zone counts for the move of a bloon behind it in the same frame. Recording btd6mod_vrw_frontier_r61
    /// rt 2: the Glass spawned after the Aura moves 2.475 at once, the Zebra spawned before it one frame later.
    pub(super) fn frontier_turn(&mut self, layer: u64) {
        if env_flag!("RRBTD6_NO_FRONTIER") {
            return;
        }
        let now = self.sim_elapsed;
        {
            let Some(i) = self.bloons.iter().position(|b| b.layer == layer) else { return };
            let Some(b) = self.defs[self.bloons[i].kind].frontier.clone() else { return };
            if let Some(z) = b.speed_zone.as_ref() {
                self.frontier_zone(i, z.range, z.on_self, SPEED, z.mult, &z.overlay);
            }
            if let Some(r) = b.ringleader.as_ref() {
                self.frontier_barrier(i, r);
                // (BarrierRange @0x181360c60: 0 while it is broken.)
                let range = if self.frontier_state(i).broken.is_some() { 0.0 } else { r.radius };
                self.frontier_zone(i, range, false, CAP, r.speed_cap, &r.overlay);
            }
            // DynamiteBloonBehavior.Process @0x18132a9a0: the fuse done, it goes off and the bloon takes the health it has left.
            if let Some(d) = b.dynamite.as_ref() {
                if self.frontier_state(i).lit.is_some_and(|at| now as i64 - at as i64 >= (d.fuse * 60.0) as i64) {
                    self.frontier_detonate(i);
                    let (hp, by) = (self.bloons[i].hp as i32, self.frontier_state(i).touched);
                    let saved = (self.distribute, self.hit_tower);
                    (self.distribute, self.hit_tower) = ((false, false), Some(by).filter(|b| *b != 0));
                    self.damage(i, hp, &mut Vec::new());
                    (self.distribute, self.hit_tower) = saved;
                }
            }
        }
    }

    /// RingleaderBloonBehavior.UpdateBarrier (@0x1813613c0): a shot come in from outside is used up and its damage taken off the barrier.
    fn frontier_barrier(&mut self, i: usize, r: &crate::data::Ringleader) {
        let now = self.sim_elapsed;
        if let Some(at) = self.frontier_state(i).broken {
            if now as i64 - at as i64 >= (r.restore * 60.0) as i64 {
                let s = self.frontier_state(i);
                (s.broken, s.barrier) = (None, r.health);
            }
            return;
        }
        let (at, layer, r2) = (self.bloons[i].pos, self.bloons[i].layer, r.radius * r.radius);
        let far = |p: [f32; 2]| (p[0] - at[0]).powi(2) + (p[1] - at[1]).powi(2) > r2;
        for k in 0..self.projectiles.len() {
            let p = &self.projectiles[k];
            if p.pierce <= 0.0 || !reflectable(p) || !far(p.prev) || far(p.pos) || p.hit.contains(&layer) {
                continue;
            }
            let dmg = if p.spec.damage_model { p.spec.damage } else { 0.0 };
            let p = &mut self.projectiles[k];
            p.hit.push(layer);
            p.pierce = 0.0;
            let s = self.frontier_state(i);
            s.barrier -= dmg;
            if s.barrier <= 0.0 {
                (s.barrier, s.broken) = (0.0, Some(now));
                return;
            }
        }
    }

    /// Zoned.Run round bloon `i`: BloonEnter for one newly in, BloonExit for one it had.
    fn frontier_zone(&mut self, i: usize, range: f32, on_self: bool, id: &str, value: f32, overlay: &str) {
        // (P-AURAWIND: one its wind has carried already, in an older tower's turn, stands where the last frame left it.)
        let (cseq, me) = (self.bloons[i].cseq, self.bloons[i].id);
        let on = !env_flag!("RRBTD6_NO_AURAWIND");
        let seen = |g: &Self, b: &Bloon| if on && b.id != me && Self::wind_later(b, cseq) && g.moved_early.contains(&b.id) { b.prev } else { b.pos };
        let at = self.bloons[i].pos;
        let mut inside = std::mem::take(&mut self.frontier_state(i).inside);
        let now = self.sim_elapsed;
        let mut left = Vec::new();
        for k in 0..self.bloons.len() {
            let b = &self.bloons[k];
            let is_in = range > 0.0 && (on_self || b.id != me) && { let p = seen(self, b); (p[0] - at[0]).powi(2) + (p[1] - at[1]).powi(2) <= range * range };
            match (is_in, inside.iter().position(|x| *x == b.id)) {
                (true, None) => {
                    inside.push(b.id);
                    self.effect_seq += 1;
                    let seq = self.effect_seq;
                    self.bloons[k].effects.push(Effect { mutr: 0, orig: 0, model: 0, glue: 0, src: 0,
                        kind: EffectKind::Slow { mult: if id == CAP { 1.0 } else { value }, glue: 0, bonus: if id == CAP { value } else { 0.0 }, tm: None },
                        id: id.into(), frames_left: f32::INFINITY, total: f32::INFINITY, added: now, layers: u32::MAX, owner: 0,
                        distribute: (false, false), keep: true, overlay: overlay.into(), seq });
                }
                (false, Some(n)) => {
                    left.push(inside.remove(n));
                }
                _ => {}
            }
        }
        self.frontier_state(i).inside = inside;
        for x in left {
            self.frontier_leave_id(x, id);
        }
    }

    fn frontier_leave(&mut self, bloon: u64) {
        for id in [SPEED, CAP] {
            self.frontier_leave_id(bloon, id);
        }
    }

    fn frontier_leave_id(&mut self, bloon: u64, id: &str) {
        if let Some(b) = self.bloons.iter_mut().find(|b| b.id == bloon) {
            if let Some(k) = b.effects.iter().position(|e| &*e.id == id) {
                b.effects.remove(k);
            }
        }
    }
}

/// Projectile.CanBeReflected (@0x180fb48b0).
fn reflectable(p: &Projectile) -> bool {
    let fx = p.spec.boss_fx.unwrap_or([true, false, false, false, false]);
    fx[0] && !fx[1] && !fx[2] && !p.boss_gone
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::game;
    use super::*;

    fn with(kind: &str, b: BloonBehaviors) -> (Game, usize) {
        let mut g = game();
        let k = g.names.iter().position(|n| n == kind).unwrap();
        g.defs[k].frontier = Some(Box::new(b));
        (g, k)
    }

    fn none() -> BloonBehaviors {
        BloonBehaviors { speed_zone: None, cap: None, pierce_add: None, type_bonus: None, reflect: None, reflect_sounds: 0, dynamite: None, retribution: None, ringleader: None }
    }

    fn at<'a>(g: &'a Game, id: u64) -> &'a Bloon {
        g.bloons.iter().find(|b| b.id == id).unwrap()
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn an_aura_bloon_speeds_up_those_near_it_only_while_it_is_there() {
        let (mut g, aura) = with("Yellow", BloonBehaviors {
            speed_zone: Some(crate::data::SpeedZone { mult: 1.35, range: 40.0, on_self: false, overlay: String::new() }), ..none() });
        let red = g.names.iter().position(|n| n == "Red").unwrap();
        let a = g.spawn_at(aura, 300.0, 0, Birth::New);
        let (near, far) = (g.spawn_at(red, 290.0, 0, Birth::New), g.spawn_at(red, 100.0, 0, Birth::New));
        g.step();
        let sped = |g: &Game, id| at(g, id).speed_mult(&g.defs[red]);
        assert_eq!((sped(&g, near), sped(&g, far)), (1.35, 1.0));
        assert_eq!(at(&g, a).speed_mult(&g.defs[aura]), 1.0);
        let i = g.bloons.iter().position(|b| b.id == a).unwrap();
        g.remove_bloon(i);
        g.step();
        assert_eq!(sped(&g, near), 1.0);
        assert!(g.frontier.is_empty());
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_ringleader_slows_the_fast_ones_to_its_cap() {
        let (mut g, ring) = with("Yellow", BloonBehaviors {
            ringleader: Some(crate::data::Ringleader { health: 80.0, restore: 6.0, speed_cap: 30.0, radius: 50.0, overlay: String::new() }), ..none() });
        let pink = g.names.iter().position(|n| n == "Pink").unwrap();
        g.spawn_at(ring, 300.0, 0, Birth::New);
        let p = g.spawn_at(pink, 295.0, 0, Birth::New);
        g.step();
        let v = at(&g, p).speed_mult(&g.defs[pink]) * g.defs[pink].speed;
        assert!((v - 30.0).abs() < 1e-3, "{v}");
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_diamond_takes_one_a_hit_and_retribution_stuns_the_tower() {
        let (mut g, k) = with("Moab", BloonBehaviors { cap: Some(1.0),
            retribution: Some(crate::data::Retribution { hits: 5, hit_stun: 1.5, pop_stun: 6.0, stun_fx: String::new(), sounds: 0 }), ..none() });
        g.cash = 1e6;
        let t = super::super::button_tests::tower(&mut g, "DartMonkey", [0; 3]);
        let id = g.spawn_at(k, 300.0, 0, Birth::New);
        let i = g.bloons.iter().position(|b| b.id == id).unwrap();
        let hp = g.bloons[i].hp;
        g.hit_tower = Some(g.towers[t].id);
        for n in 1..=5 {
            g.damage(i, 50, &mut Vec::new());
            assert_eq!(g.bloons[i].hp, hp - n as f32 as i32);
            assert_eq!(g.towers[t].boss_stun, if n == 5 { 90.0 } else { 0.0 });
        }
    }

    /// P-ZAPALONE: a Retribution bloon stuns the tower that hit it, not its sub-towers, nor one made during the stun.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn retribution_leaves_the_sub_towers_alone() {
        let (mut g, _) = with("Moab", none());
        g.cash = 1e6;
        let t = super::super::button_tests::tower(&mut g, "EngineerMonkey", [1, 0, 0]);
        let id = g.towers[t].id;
        g.start_round();
        let subs = |g: &Game| g.towers.iter().filter(|t| t.sub.is_some()).map(|t| t.boss_stun).collect::<Vec<_>>();
        for _ in 0..1200 {
            g.step();
            if !subs(&g).is_empty() {
                break;
            }
        }
        g.frontier_zap(id, 6.0, "");
        assert_eq!(g.towers.iter().find(|t| t.id == id).unwrap().boss_stun, 360.0);
        assert!(!subs(&g).is_empty() && subs(&g).iter().all(|&s| s == 0.0), "{:?}", subs(&g));
        g.stun_with_subs(id, 360.0, "");
        assert!(subs(&g).iter().all(|&s| s == 360.0), "a boss's stun takes them in: {:?}", subs(&g));
    }
}
