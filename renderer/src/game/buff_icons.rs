//! The buff icons under a selected tower whose buffs are no support in the game data, for `Game::buff_icons_shown`.
//!
//! Tower.UpdateBuffs (VERIFIED-DECOMP 58.2 @0x180d16290) shows the BuffIndicatorModel of every mutator on the tower; each of these
//! mutators' constructors is given its model's own (the address behind each case below). Display only: what is asked here is the
//! state the simulation keeps for the buff itself, so an icon comes and goes with it.
use super::*;

/// `Buff::shown`: which of the buffs that every tower works out anyway are on.
pub(super) const FLAGSHIP: u8 = 1;
pub(super) const COME_RATE: u8 = 2;
pub(super) const PARAGON_POWER: u8 = 4;

/// The BuffIndicatorModels with dontShowX that carry a count (all of the 58.2 model's; BuffIcon.Show @0x180a41020): the number alone.
pub(super) const NUMBER_ONLY: [&str; 3] = ["BuffIconPiranha", "BuffIconMicroraptor", "BuffIconGyrfalcon"];

/// BuffQuery as `buff_icons_shown` groups it: (icon, buffName, maxStackSize, copies, availableBuffCount, canCurrentlyBuff).
pub(super) type Query = (String, String, i32, u32, u32, bool);

impl Game {
    /// Whether a support's icon shows on tower `t`, which its zone reaches: with onlyShowBuffIfMutated only when the mutator
    /// changed the tower's model (BehaviorMutator.WasModelMutated @0x181271560).
    pub(super) fn support_icon_on(&self, t: usize, sp: &crate::data::Support) -> bool {
        // (P-CENTRALTIER: BananaCentralBuff.TestTower and CentralMarketBuff.TestTower, as in compute_buffs.)
        let tiers = self.towers[t].tiers;
        if sp.id == "BananaCentralBuff" && tiers[0] != 4 || sp.id == "CentralMarketBuff" && tiers[2] < 3 {
            return false;
        }
        sp.icon_needs.as_deref().is_none_or(|k| self.icon_has(t, k))
    }

    fn icon_has(&self, t: usize, what: &str) -> bool {
        self.tier(t).is_some_and(|x| x.icon_has.iter().any(|k| k == what))
    }

    fn model_icon(&self, model: &str, copies: u32, avail: u32) -> Option<Query> {
        let i = self.model_icons.get(model)?;
        Some((i.icon.clone(), i.buff_name.clone(), i.buff_max, copies, avail, true))
    }

    /// The queries of tower `t`'s buffs that are no support.
    pub(super) fn own_buff_queries(&self, t: usize) -> Vec<Query> {
        let mut out: Vec<Query> = Vec::new();
        let tw = &self.towers[t];
        let Some(tier) = self.tier(t) else { return out };
        // (A Paragon takes none but AddParagonMutator's: Tower.AddMutator, P-OLDMUTATORS.)
        let takes = !self.refuses_mutators(t);
        let mut put = |on: bool, model: &str| {
            if on {
                out.extend(self.model_icon(model, 1, 0));
            }
        };
        let shown = self.buffs.get(t).map_or(0, |b| b.shown);
        // FlagshipAttackSpeedIncrease/Mutator.ctor @0x180fa42f0; the Navarch's own one on other Paragons too.
        put(shown & FLAGSHIP != 0, "FlagshipAttackSpeedIncreaseModel");
        // ComeOnEverybodyModel.get_RateMutator @0x1813d7aa0, ParagonOfPowerModel.get_RateMutator @0x1813e7100.
        put(shown & COME_RATE != 0, "ComeOnEverybodyModModel:BuffIconComeOnEverybodyRate");
        put(shown & PARAGON_POWER != 0, "ParagonOfPowerModModel");
        // get_PriceMutator @0x1813d7980: on the owner's Primary towers while each of them is tier 3 or 4 (CheckBuffs @0x1812480b0).
        if self.come_on_everybody.is_some() {
            let primary = |o: usize| self.towers[o].sub.is_none() && self.tier(o).is_some_and(|x| x.set & 1 != 0);
            put(primary(t) && (0..self.towers.len()).filter(|&o| primary(o) && self.same_player(self.towers[o].id, tw.id))
                .all(|o| matches!(self.towers[o].tiers.iter().max(), Some(3 | 4))), "ComeOnEverybodyModModel:BuffIconComeOnEverybodyPrice");
        }
        // PrinceOfDarknessZombieBuffMutator.ctor @0x1810ac000; TowerEnter @0x1810ac8c0: Wizards with undead, the Prince himself too.
        put(takes && self.def_kind(tw.def) == "WizardMonkey" && tier.attacks.iter().any(|a| a.necro.is_some())
            && (0..self.towers.len()).any(|o| self.tier(o).is_some_and(|x| x.zombie_buff.is_some())), "PrinceOfDarknessZombieBuffModel");
        // ObynBuffMutator.ctor @0x18107cf70.
        put(self.obyn_buffed(t), "ObynBuffModel");
        // RegrowBananasMutator (get_MutatorStrong / Weak @0x181555a70 / @0x181555b30), CamoBananaMutator (get_Mutator @0x181554e80).
        put(self.regrow_per(t) > 0, "BananaFarmerRegrowBananasModel");
        put(self.camo_banana_weapon(t).is_some(), "BananaFarmerCamoBananasModel");
        // VigilanteMutator (get_Mutator @0x1815b7d20).
        put(self.vigilante_active(t), "VigilanteTowerBehaviorModel");
        // BiohackDamageMutator (get_DamageMutator @0x1815d4450): not in the shut-off after it, whose mutator has no indicator. A beast has
        // its handler's (BeastHandlerLeash.SyncMutators @0x181027b40).
        let hacked = |w: &Tower| w.biohacked > w.hack_stun;
        put(hacked(tw) || tw.sub.as_ref().filter(|s| s.pet).is_some_and(|s| self.towers.iter().any(|o| o.id == s.parent && hacked(o))), "BiohackModel");
        // BloodSacrificeModel.GetMutator @0x1815d4940, BrickellFreezeMinesAbilityBuffModel.get_Mutator @0x1815d5d40,
        // SniperAmmoSwapMutator.ctor @0x1815ffc20 (on the tower once the crate has landed, DoAbility @0x18118c460).
        put(tw.blood.is_some(), "BloodSacrificeModel");
        put(tw.blast.is_some_and(|b| b.1 > self.round_clock), "BrickellFreezeMinesAbilityBuffModel");
        put(tw.ammo.as_ref().is_some_and(|a| a.0 <= 0.0), "SniperAmmoSwapBehaviorModel");
        // HeatItUpDamageBuffModel.get_Mutator @0x181536b40 (her pierce wave, PierceUpTowersModel, has no indicator).
        put(tw.timed_muts.iter().any(|m| m.0 == "HeatItUp:Damage" && m.3 > 0), "HeatItUpDamageBuffModel");
        // MutatorCashGen.ctor @0x18117b070, onlyShowBuffIfMutated: where it took some income away.
        put(self.wrath_cut_cash(t), "PrimordialWrathModel");
        // ContributionMutator.ctor @0x18155f0a0: BeastHandlerLeash.Process keeps the power mutator on a handler, for each beast of its
        // tier whether it is out or not (a Piranha handler without water, one whose beast is merged away), and on the beast
        // (UpdateContributionBuffForPet @0x181028320, UpdatePowerMutator @0x1810284a0). Its number is the power, StackCount():
        // the total up to the beast's max; dontShowX leaves out only the "x" (NUMBER_ONLY). Real pictures buff_icons_beasts: "1".
        let beasts: Vec<(u64, &str)> = match &tw.sub {
            Some(s) if s.pet => vec![(s.parent, s.spec.id.as_str())],
            Some(_) => Vec::new(),
            None => tier.pets.iter().map(|p| (tw.id, p.id.as_str())).collect(),
        };
        for (handler, b) in beasts {
            let max = self.towers.iter().position(|o| o.id == handler).and_then(|o| self.tier(o)?.leash_power.get(b)).map_or(0, |p| p.max);
            let power = self.beast_power(handler, b).min(max).max(0) as u32;
            if power > 0 {
                out.extend(self.model_icon(&format!("BeastHandlerLeashModel:BuffIcon{b}"), 1, power));
            }
        }
        // MonkeyBankerModel.get_MutatorStacking @0x181578110, one per banker (get_MutatorBase has no indicator).
        for b in self.bankers_holding(t) {
            if let Some(i) = self.tier(b).and_then(|x| x.own_icon.as_ref()) {
                out.push((i.icon.clone(), i.buff_name.clone(), i.buff_max, 1, 0, true));
            }
        }
        // SupportStackCounter.CreateMutator @0x1810cea50: each Paragon Power Totem counts all of them (filter: its own baseId).
        let totem = |w: &Tower| w.sub.as_ref().is_some_and(|s| s.spec.id == "ParagonPowerTotem") || self.tower_defs[w.def].0 == "ParagonPowerTotem";
        if totem(tw) {
            out.extend(self.model_icon("SupportStackCounterModel", self.towers.iter().filter(|w| totem(w)).count() as u32, 0));
        }
        // BuffTowerSellValueInRadius.GetBuffs (MoveNext @0x181036c70): "x" + its stacks, none at 0.
        if let Some((n, _)) = self.worth_stacks(t) {
            out.extend(self.model_icon("BuffTowerSellValueInRadiusModel", 1, n as u32));
        }
        // TowerExpire.GetBuffs (MoveNext @0x1810e9600): "x" + the rounds left (Creepy Idol, Genie Bottle).
        if let (Some(i), Some(s)) = (&tier.own_icon, &tw.sub) {
            if tier.submerge.is_none() && tier.banker.is_none() {
                out.push((i.icon.clone(), i.buff_name.clone(), i.buff_max, 1, s.rounds_left, true));
            }
        }
        // The supports a submerged Sub makes (Submerge.UpdateSupports @0x1810cd5a0), not for itself: AbilityCooldownScaleSupports in
        // range, on water only (Filter @0x1810067f0), and map-wide, both with onlyShowBuffIfMutated (.ctor @0x181538aa0); a HeroXpScaleSupport
        // in range (Filter @0x181059800: heroes).
        if takes {
            for (o, w) in self.towers.iter().enumerate().filter(|(o, w)| w.submerged && *o != t) {
                let Some((sm, i)) = self.tier(o).and_then(|x| x.submerge.as_ref().zip(x.own_icon.as_ref())) else { continue };
                let r = self.range(o);
                let near = (w.pos[0] - tw.pos[0]).powi(2) + (w.pos[1] - tw.pos[1]).powi(2) <= r * r;
                let ability = self.icon_has(t, "ability");
                if ability && (sm.cooldown_scale_global != 1.0 || near && sm.cooldown_scale != 1.0 && self.water_tower(t))
                    || near && sm.hero_xp != 1.0 && tw.sub.is_none() && self.hero_def(tw.def).is_some() {
                    out.push((i.icon.clone(), i.buff_name.clone(), i.buff_max, 1, 0, true));
                }
            }
        }
        out
    }

    /// AbilityCooldownScaleSupport.Filter's affectsOnlyWater: an amphibious tower on water, or a water-based one.
    pub(super) fn water_tower(&self, t: usize) -> bool {
        let a = &self.tower_defs[self.towers[t].def].1.areas;
        a.contains(&1) && (!a.contains(&2) || self.placed_on_water(t))
    }
}
