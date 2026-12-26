//! A Paragon's degree on its tower model: ParagonTower.GetDegreeMutator (VERIFIED-DECOMP 58.2
//! @0x181080c30) works out the changes, ParagonTowerModel.PowerDegreeMutator.Mutate (@0x181582900) runs
//! MutateTower (@0x18157f700) on the Paragon's own TowerModel, on every TowerModel in it (its planes,
//! trees, sentries, Phoenixes) and on every one in those. GetDescendants stops at a nested TowerModel,
//! so each is changed once.

use crate::data::{Ability, Attack, Contact, EffectSpec, Emission, Exhaust, ParagonDegree, Proj, StateMod, SubTowerSpec, TagMod, Tier, TypeMod};
use super::DetMinMax as _;
use std::sync::Arc;

pub(super) struct DegreeMutator {
    /// 1 / (1 + attackCooldownReductionPercent x 0.01).
    speed: f32,
    /// percentPierceUp, additionalPierceUp, percentDamageUp, additionalDamageUp.
    pierce_pct: f32,
    pierce: f32,
    damage_pct: f32,
    damage: f32,
    /// bonusBossDamagePercent (0 below degree 20).
    boss: f32,
    /// P-PARADEGREE (RRBTD6_NO_PARADEGREE): off, only the attacks' own projectiles change, without the
    /// boss modifiers, and the flat damage isn't cut to a whole number.
    full: bool,
}

impl DegreeMutator {
    pub(super) fn new(pd: &ParagonDegree, d: u32) -> Self {
        let full = !env_flag!("RRBTD6_NO_PARADEGREE");
        let e = d.saturating_sub(1) as f32;
        let x = (e * pd.attack_cooldown_reduction_x).dmax(0.0).sqrt() * 10.0;
        // Math.Round away from zero, to 0.1.
        let cdr = (if x.fract() == 0.5 { x.trunc() + 1.0 } else { (x + 0.5).floor() }) / 10.0;
        let (mut pp, mut pa, mut dp) = (e * pd.pierce_percent_per_degree, e * pd.pierce_increase_per_degree, e * pd.damage_percent_per_degree);
        let mut da = e / pd.damage_increase_for_degrees * pd.damage_increase_per_degree;
        if d >= pd.degree_count {
            pp += pd.pierce_percent_per_degree;
            pa += pd.pierce_increase_per_degree;
            dp += pd.damage_percent_per_degree;
            da += pd.damage_increase_per_degree;
        }
        let boss = (d / pd.bonus_boss_damage_per_degrees.dmax(1)) as f32 * pd.bonus_boss_damage_percent;
        Self {
            speed: 1.0 / (1.0 + 0.01 * cdr),
            pierce_pct: pp,
            pierce: pa,
            damage_pct: dp,
            damage: if full { da.trunc() } else { da },
            boss: if full { boss } else { 0.0 },
            full,
        }
    }

    fn pct(&self, v: &mut f32) {
        *v += *v * self.damage_pct * 0.01;
    }

    /// The DamageModifierForTagModels it adds: "BonusBossDamage" (x (1 + boss)) and, at every degree,
    /// "FinalEliteBossDamageBonus" (x 2).
    fn boss_mods(&self, mods: &mut Vec<TagMod>, reuse: bool) {
        let tag = |tag: &str, mult: f32| TagMod { tag: tag.into(), mult, add: 0.0, all: false, moab_add: None, sauda: None, over: false, custom: false, bounced: false };
        if self.boss > 0.0 {
            // (A DamageModel's: the first modifier with the Boss tag takes the multiplier instead.)
            match mods.iter_mut().find(|m| reuse && m.tag.split(',').any(|t| t.trim() == "Boss")) {
                Some(m) => m.mult = self.boss + 1.0,
                None => mods.push(tag("Boss", self.boss + 1.0)),
            }
        }
        mods.push(tag("Elite", 2.0));
    }

    /// A DamageOverTimeModel (an AddBehaviorToBloonModel's, or a DamageOverTimeZoneModel's).
    fn dot(&self, damage: &mut f32, mods: &mut Vec<TagMod>) {
        self.pct(damage);
        *damage += self.damage;
        for m in mods.iter_mut().filter(|m| !m.custom) {
            self.pct(&mut m.add);
        }
        self.boss_mods(mods, false);
    }

    fn effect(&self, e: &mut EffectSpec) {
        if e.kind == "dot" {
            self.dot(&mut e.damage, &mut e.tag_mods);
        }
        if let Some(p) = &mut e.projectile {
            self.proj(Arc::make_mut(p));
        }
        if let Some(em) = &mut e.emission {
            self.emission(em);
        }
    }

    fn emission(&self, e: &mut Emission) {
        for p in [&mut e.secondary, &mut e.line_end, &mut e.line_initial].into_iter().flatten() {
            self.proj(p);
        }
    }

    fn made(&self, p: &mut Proj, e: &mut Emission) {
        self.proj(p);
        if self.full {
            self.emission(e);
        }
    }

    fn proj(&self, p: &mut Proj) {
        // VERIFIED-DECOMP P-DEGREEPIERCE (MutateTower 58.2 @0x18157f700): pierce = ((int)(pierce x percent x 0.01) + pierce) + flat, two
        // additions: 9999999 at degree 100 is 20000006 (cov_bosses/*, their Paragons), 20000008 with the flat part added first.
        // RRBTD6_NO_DEGREEPIERCE.
        let pct = (p.pierce * self.pierce_pct * 0.01).trunc();
        p.pierce = if env_flag!("RRBTD6_NO_DEGREEPIERCE") { p.pierce + (pct + self.pierce) } else { (pct + p.pierce) + self.pierce };
        if self.full {
            // VERIFIED-DECOMP P-BOUNCEDEGREE (MutateTower 58.2 @0x18157f700): it raises DamageModifierForTag / BloonState / BloonType /
            // Modifiers / Wrath models, not DamageModifierOnRetargetModel: at degree 100 the Sniper Paragon's bounce still adds 500 + 24,000
            // (x 4.5 to a Boss: cov_bosses/cov_boss_lych_elite_t5 rt 650, 335,295 for the direct shot's 225,045). RRBTD6_NO_BOUNCEDEGREE.
            let bounce = env_flag!("RRBTD6_NO_BOUNCEDEGREE");
            for TagMod { add, .. } in p.tag_mods.iter_mut().filter(|m| bounce || !m.bounced) {
                self.pct(add);
            }
            for StateMod { add, .. } in &mut p.state_mods {
                self.pct(add);
            }
            for TypeMod { add, .. } in &mut p.type_mods {
                self.pct(add);
            }
            if let Some(m) = &mut p.primordial {
                m.after.iter_mut().for_each(|m| self.pct(&mut m.add));
            }
            if let Some(w) = &mut p.wrath {
                w.damage += (w.damage * self.damage_pct * 0.01).trunc();
            }
        }
        if p.damage > 0.0 {
            self.pct(&mut p.damage);
            p.damage += self.damage;
            if self.full {
                self.boss_mods(&mut p.tag_mods, true);
            }
        }
        for Contact { projectile, emission, .. } in &mut p.on_contact {
            self.made(projectile, emission);
        }
        for Exhaust { projectile, emission, .. } in &mut p.on_exhaust {
            self.made(projectile, emission);
        }
        if let Some(a) = &mut p.along {
            let a = Arc::make_mut(a);
            self.made(&mut a.projectile, &mut a.emission);
        }
        if !self.full {
            return;
        }
        if let Some(x) = &mut p.track_expire {
            self.made(&mut x.projectile, &mut x.emission);
        }
        // P-ZOMBIENODESC (VERIFIED-DECOMP SpawnZombieOnBloonDestroyedModel..ctor 58.2 @0x18154d0e0): zombieProjectile isn't added as a child
        // model, so GetDescendants, and the degree, never reach it. Recording cov_bosses/cov_boss_lych_t4 rt 289: a degree 100 Wizard
        // Paragon's zombies have pierce 50 and do 150. RRBTD6_NO_ZOMBIENODESC.
        if let Some(x) = p.zombie.as_mut().filter(|_| env_flag!("RRBTD6_NO_ZOMBIENODESC")) {
            self.made(&mut x.projectile, &mut x.emission);
        }
        if let Some(x) = &mut p.on_interval {
            self.made(&mut x.projectile, &mut x.emission);
        }
        if let Some(x) = &mut p.area_spawn {
            self.made(&mut x.projectile, &mut x.emission);
        }
        for x in &mut p.state_emits {
            self.proj(&mut x.projectile);
        }
        for e in &mut p.effects {
            self.effect(e);
        }
        for s in &mut p.create_tower {
            self.sub(s);
        }
    }

    fn attack(&self, a: &mut Attack) {
        for w in &mut a.weapons {
            w.rate *= self.speed;
            self.made(&mut w.projectile, &mut w.emission);
            if !self.full {
                continue;
            }
            // (Single Out: damageIncreasePerSecondPercentage up by percentDamageUp x 9; its base stays.)
            if let Some(s) = &mut w.single_out {
                s.per_second = self.damage_pct * 9.0 * s.per_second * 0.01 + s.per_second;
            }
            for x in w.alternate.as_deref_mut().into_iter().chain(&mut w.alternates) {
                self.made(&mut x.projectile, &mut x.emission);
            }
            if let Some(x) = &mut w.bonus_after {
                self.made(&mut x.projectile, &mut x.emission);
            }
        }
    }

    fn ability(&self, ab: &mut Ability) {
        ab.cooldown *= self.speed;
        if let Some(s) = &mut ab.sentry_place {
            let s = Arc::make_mut(s);
            self.made(&mut s.projectile, &mut s.emission);
        }
        if let Some(c) = &mut ab.carpet {
            let c = Arc::make_mut(c);
            self.made(&mut c.projectile, &mut c.emission);
        }
        if let Some(s) = &mut ab.spikeageddon {
            let s = Arc::make_mut(s);
            self.made(&mut s.projectile, &mut s.emission);
        }
        if let Some(r) = &mut ab.rebirth {
            let r = Arc::make_mut(r);
            self.proj(&mut r.explosion);
            self.made(&mut r.zomg, &mut r.emission);
        }
        if !self.full {
            return;
        }
        for c in &mut ab.on_activate {
            self.made(&mut c.projectile, &mut c.emission);
        }
        for a in ab.activate.iter_mut().flat_map(|x| &mut x.attacks) {
            self.attack(a);
        }
        if let Some(f) = &mut ab.final_strike {
            self.made(&mut f.projectile, &mut f.emission);
        }
        for s in &mut ab.create_tower {
            self.sub(s);
        }
    }

    fn sub(&self, s: &mut Arc<SubTowerSpec>) {
        let s = Arc::make_mut(s);
        self.tier(Arc::make_mut(&mut s.tier));
        for d in &mut s.on_destroy {
            self.made(&mut d.projectile, &mut d.emission);
        }
    }

    pub(super) fn tier(&self, t: &mut Tier) {
        for a in &mut t.attacks {
            self.attack(a);
        }
        for ab in &mut t.abilities {
            self.ability(ab);
        }
        if !self.full {
            return;
        }
        if let Some(s) = &mut t.submerge {
            self.attack(&mut s.attack);
        }
        if let Some(p) = &mut t.preempt {
            self.proj(p);
        }
        for z in t.spirit.iter_mut().flat_map(|s| &mut s.zones) {
            self.dot(&mut z.damage, &mut z.tag_mods);
        }
        for s in &mut t.paragon_towers {
            self.sub(s);
        }
    }
}
