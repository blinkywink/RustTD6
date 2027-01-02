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

/// The power towers without showPowerTowerBuffs (TowerModel +0x118; all of the 58.2 model's): BuffIndicatorUi.Show (@0x180dae740)
/// and UpdatePlacedTowerBuffs (@0x180daed70) show nothing for them.
pub(super) const NO_POWER_BUFFS: [&str; 4] = ["SheRa", "Pontoon", "PortableLake", "DungeonStatue"];

/// One FullName's icon as BuffIndicatorUi.GroupStackableBuffs leaves it.
pub(super) struct Grouped {
    pub full: String,
    pub icon: String,
    max: i32,
    /// availableBuffCount, unavailableBuffCount and canCurrentlyBuff.
    pub n: u32,
    pub full_n: u32,
    pub active: bool,
}

/// An icon for `Hud::draw_buffs` (BuffIcon.Show @0x180dac260).
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub icon: String,
    /// "x" + it, from 1.
    pub n: u32,
    /// The Active image, else the Inactive one.
    pub active: bool,
    /// Without `n`: the number alone.
    pub rounds: u32,
    /// Without `n`: "x" + it in red (unavailableBuffCount: no more of these fit).
    pub full: u32,
}

impl From<(String, u32, bool, u32)> for Shown {
    fn from((icon, n, active, rounds): (String, u32, bool, u32)) -> Self {
        Shown { icon, n, active, rounds, full: 0 }
    }
}

/// A tower in hand (InputManager.inPlacementMode): its tiers, or the placed one that is being moved (Redeploy, Darkshift).
#[derive(Clone, Copy)]
pub struct InHand {
    pub def: usize,
    pub tiers: [u8; 3],
    pub moved: Option<usize>,
    /// entityPositionWorld: where it is held, not where Tower Placement Snapping shows its copy.
    pub at: [f32; 2],
}

/// Where on the ground a tower's icons stand (BuffIndicatorUi.ShiftPositionOnBoundaries @0x180dae6f0; upperBoundary 85 and
/// sideBoundary 130, .ctor @0x180daf360): 35 lower near the top edge, 10 inwards near the sides. For placed towers and one in hand.
pub fn icons_at(p: [f32; 2]) -> [f32; 2] {
    let x = if p[0] < -130.0 { p[0] + 10.0 } else { p[0] };
    [if x > 130.0 { x - 10.0 } else { x }, if p[1] < -85.0 { p[1] + 35.0 } else { p[1] }]
}

/// CanBuffIndicator's icon on a tower (58.2 @0x181030d50; its models, isDisabled left out): the Alchemist's brews from Acidic
/// Mixture Dip up, the two Suns' sacrifice, Pat Fusty, the Engineer Paragon.
fn can_buff_icon(name: &str, tiers: [u8; 3], paragon: bool) -> Option<(&'static str, &'static str)> {
    Some(match (name, tiers[0], paragon) {
        ("EngineerMonkey", _, true) => ("BuffIconEngineerParagon", "EngineerMonkeyOverclock"),
        (_, _, true) => return None,
        ("Alchemist", 2, _) => ("BuffIconAlchemistxxx", "AcidicMixtureBuff"),
        ("Alchemist", 3, _) => ("BuffIconAlchemist3xx", "BeserkerBrewBuff"),
        ("Alchemist", 4, _) => ("BuffIconAlchemist4xx", "BeserkerBrewBuff"),
        ("Alchemist", 5, _) => ("BuffIconAlchemist5xx", "BeserkerBrewBuff"),
        ("SuperMonkey", 3 | 4, _) => ("BuffIconTempleSunGod4xx", "SuperMonkeyTemple"),
        ("PatFusty", ..) => ("BuffIconPatFusty", "BuffIconPatFusty"),
        _ => return None,
    })
}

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

    /// BuffIndicatorUi.GroupStackableBuffs (@0x180dade10): a new FullName is stored with its query's availableBuffCount (and
    /// unavailableBuffCount, `queries`' second); a later query with a larger maxStackSize replaces only the stored indicator; a
    /// query with availableBuffCount 0 whose indicator stacks then adds 1 up to the stored maxStackSize, or, with an
    /// unavailableBuffCount, that up to its own (HandleStackingCapability @0x180dae4b0). In `buff_order`, those not in it left out.
    pub(super) fn group_buffs(&self, queries: Vec<(Query, u32)>) -> Vec<Grouped> {
        let mut groups: Vec<Grouped> = Vec::new();
        for ((icon, name, max, copies, n, active), full_n) in queries {
            let full = format!("{icon}{name}");
            let k = match groups.iter().position(|g| g.full == full) {
                Some(k) => k,
                None => {
                    groups.push(Grouped { full, icon, max, n, full_n, active });
                    groups.len() - 1
                }
            };
            let g = &mut groups[k];
            g.max = g.max.dmax(max);
            if max > 1 && n == 0 {
                if full_n > 0 {
                    g.full_n = (g.full_n + full_n).dmin(max as u32);
                } else {
                    for _ in 0..copies {
                        g.n = (g.n + 1).dmin(g.max.dmax(0) as u32);
                    }
                }
            }
        }
        let mut slotted: Vec<(usize, Grouped)> = groups.into_iter().filter_map(|g| Some((self.buff_order.iter().position(|f| *f == g.full)?, g))).collect();
        slotted.sort_by_key(|g| g.0);
        slotted.into_iter().map(|g| g.1).collect()
    }

    /// The icons over the tower in hand, and the placed towers lit up for it. VERIFIED-DECOMP 58.2: InputManager.Update
    /// (@0x180dbf520) calls BuffIndicatorUi.Show (@0x180dae740) every frame of the placement mode, on spots that refuse the tower and
    /// without the cash too; ExitPlacementMode (@0x180dba450) hides them. FindTowersThatWillBuffPlacementTower (@0x180dad040) asks
    /// every placed tower's TowerBehaviorBuffs (TestPlacementTowerBuff, below), then takes the Supports, Portable Lake Pro areas (and
    /// map areas: not exported) of UnityToSimulation.QueryPlacementPosition (@0x1807e17d0). An ability's zone is no Support and shows
    /// nothing. Tower.Hilight (@0x180d0d340) goes on the towers whose TowerBehaviorBuff showed an icon (a Support's query names no
    /// tower, @0x1812c32c0), and for a Village in hand on every tower in its range (GetShouldHighlightAllTowersInRange
    /// @0x180daddc0). Reads only. RRBTD6_NO_HANDBUFFS.
    pub fn buffs_in_hand(&self, h: InHand) -> (Vec<Shown>, Vec<usize>) {
        let name = self.tower_defs[h.def].0.as_str();
        if env_flag!("RRBTD6_NO_HANDBUFFS") || NO_POWER_BUFFS.contains(&name) {
            return Default::default();
        }
        let first = || self.tower_tiers[h.def].as_ref().and_then(|tt| tt.by_tiers(h.tiers).or_else(|| tt.by_tiers([1, 0, 0])));
        let held = match h.moved {
            Some(t) => self.tier(t),
            None => first().map(|x| &**x),
        };
        let Some(held) = held else { return Default::default() };
        // (showBuffs, TowerModel +0x15d, is off on sub-towers only.)
        if h.moved.is_some_and(|t| self.towers[t].sub.is_some()) {
            return Default::default();
        }
        let hero = self.hero_def(h.def).is_some();
        let paragon = h.moved.is_some_and(|t| self.towers[t].paragon.is_some());
        let tiers = if hero { [0; 3] } else { h.moved.map_or(h.tiers, |t| self.towers[t].tiers) };
        let has = |k: &str| held.icon_has.iter().any(|x| x == k);
        let areas = &self.tower_defs[h.def].1.areas;
        let deck = self.deck_hit_but(h.def, h.at, h.moved);
        // Map.GetAreaAtPoint, a tower's own areas before the map's.
        let area = deck.as_ref().and_then(|d| Some(self.tier(d.0)?.decks.get(d.2)?.area)).or_else(|| self.area_kind_at(h.at));
        let far = |s: usize| (self.towers[s].pos[0] - h.at[0]).powi(2) + (self.towers[s].pos[1] - h.at[1]).powi(2);

        // (canEventuallyBuff, canCurrentlyBuff: a query with neither shows nothing.)
        let mut out: Vec<(Query, u32)> = Vec::new();
        let mut lit: Vec<usize> = Vec::new();
        for (s, w) in self.towers.iter().enumerate() {
            // (TowerModel.IsBeastHandlerPet.)
            if w.sub.as_ref().is_some_and(|x| x.pet && self.towers.iter().any(|o| o.id == x.parent && self.def_kind(o.def) == "BeastHandler")) {
                continue;
            }
            let Some(tier) = self.tier(s) else { continue };
            let (own, before) = (self.tower_defs[w.def].0.as_str(), out.len());
            let r = self.zone_range(s, tier);
            let near = far(s) <= r * r;
            let on = !w.suspended;
            // Those with a map-wide indicator (HasGlobalRangeBuffBehavior @0x1807fe550) are asked wherever the tower stands, the
            // others within their tower's range.
            // BananaCentralBuff @0x18100f600 (its own kind), CentralMarketBuff @0x181032260 (Monkey Buccaneers): greyed below the tier.
            for sp in tier.supports.iter().filter(|_| on && w.sub.is_none()) {
                let now = match sp.id.as_str() {
                    "BananaCentralBuff" if name == own => tiers[0] > 3,
                    "CentralMarketBuff" if name == "MonkeyBuccaneer" => tiers[2] > 2,
                    _ => continue,
                };
                if let Some(icon) = &sp.icon {
                    out.push(((icon.clone(), sp.buff_name.clone(), sp.buff_max, 1, 0, now), 0));
                }
            }
            // FlagshipAttackSpeedIncrease @0x180f9d6e0, CanBuff @0x180f9cfc0: an amphibious tower off the water is greyed.
            if on && (tier.flagship.is_some() || tier.flagship_paragon.is_some()) {
                let (water, land) = (areas.contains(&1), areas.contains(&2));
                if let Some(q) = self.model_icon("FlagshipAttackSpeedIncreaseModel", 1, 0).filter(|_| water || name == "MonkeyAce") {
                    out.push(((q.0, q.1, q.2, q.3, q.4, !(water && land) || matches!(area, Some(1 | 7))), 0));
                }
            }
            // PrinceOfDarknessZombieBuff @0x1810ac7d0: Wizards without undead greyed.
            if on && tier.zombie_buff.is_some() && self.def_kind(h.def) == "WizardMonkey" {
                if let Some(q) = self.model_icon("PrinceOfDarknessZombieBuffModel", 1, 0) {
                    out.push(((q.0, q.1, q.2, q.3, q.4, held.attacks.iter().any(|a| a.necro.is_some())), 0));
                }
            }
            // SupportStackingRange @0x1810cf380: Mermonkeys, always greyed; it counts how many there are.
            if name == "Mermonkey" && w.sub.is_none() {
                if let Some((sp, icon)) = tier.supports.iter().filter(|x| x.kind == "range_x").find_map(|x| Some((x, x.icon.as_ref()?))) {
                    out.push(((icon.clone(), sp.buff_name.clone(), sp.buff_max, 1, 0, false), 0));
                }
            }
            // TradeEmpireBuff @0x1810e5a20: Buccaneers below 3 on the other paths. Its number is the merchant ships with this one,
            // or, with no room for it, the room in red (a Favored Trades ship goes before the Merchantmen).
            if let Some((te, icon)) = tier.trade_empire.as_ref().and_then(|x| Some((x, x.icon.as_ref()?))).filter(|_| name == "MonkeyBuccaneer" && tiers[0] < 3 && tiers[1] < 3) {
                let empires = (0..self.towers.len()).filter(|&o| !self.towers[o].suspended && self.tier(o).and_then(|x| x.trade_empire.as_ref()).is_some_and(|x| x.id == te.id)).count();
                let cap = empires * te.cap as usize;
                let ships: Vec<usize> = (0..self.towers.len()).filter(|&o| !self.towers[o].suspended && self.tier(o).is_some_and(|x| x.merchant)).collect();
                let favoured = ships.iter().filter(|&&o| self.towers[o].tiers[2] == 4).count();
                let fits = if tiers[2] == 4 { favoured != 0 && favoured < cap } else { ships.len() < cap };
                let (n, full) = if fits { (ships.len() as u32 + 1, 0) } else { (0, cap as u32) };
                out.push(((icon.clone(), te.buff_name.clone(), te.buff_max, 1, n, fits && tiers[2] > 2), full));
            }
            if near {
                // CanBuffIndicator / PatBuffIndicator @0x181030d50: canEventuallyBuff alone, whatever the tower in hand.
                if let Some((icon, buff)) = can_buff_icon(own, w.tiers, w.paragon.is_some()).filter(|_| w.sub.is_none()) {
                    out.push(((icon.into(), buff.into(), 0, 1, 0, false), 0));
                }
                // PoplustSupport @0x1810aa640, SupportShinobiTactics @0x1810ce870.
                for sp in tier.supports.iter().filter(|x| on && w.sub.is_none() && (x.kind == "poplust" && name == "Druid" || x.id == "ShinobiTactics" && name == "NinjaMonkey")) {
                    if let Some(icon) = &sp.icon {
                        out.push(((icon.clone(), sp.buff_name.clone(), sp.buff_max, 1, 0, true), 0));
                    }
                }
                // BananaFarmerRegrowBananas @0x181011b70: only the Banana Intelligence Bureau's.
                if tier.regrow.as_ref().is_some_and(|x| x.bureau) && name == "BananaFarm" {
                    out.extend(self.model_icon("BananaFarmerRegrowBananasModel", 1, 0).map(|q| (q, 0)));
                }
                // MonkeyBanker @0x18106d660: a Banana Farm with a bank; any other tower gets TowerBehaviorBuff's own answer (@0x1810df530),
                // "x1", although the banker does nothing for it.
                if let Some(i) = tier.own_icon.as_ref().filter(|_| tier.banker.is_some()) {
                    let farm = name == "BananaFarm" && tiers[1] > 2 && on;
                    out.push(((i.icon.clone(), i.buff_name.clone(), i.buff_max, 1, u32::from(!farm), true), 0));
                }
                // CashbackZone @0x181031700.
                for cb in tier.cashback.iter().chain(tier.cashback_more.iter()).filter(|_| on && !paragon) {
                    if let Some(icon) = &cb.icon {
                        out.push(((icon.clone(), cb.buff_name.clone(), cb.buff_max, 1, 0, true), 0));
                    }
                }
                // DiscountZone @0x181048640. (Asked with the zone's own owner, so dontAffectOthersInCoop never leaves one out.)
                for z in tier.discount_zones.iter().filter(|_| on) {
                    let Some(icon) = z.icon.as_ref().filter(|_| z.bases.is_empty() || z.bases.iter().any(|b| b == name)) else { continue };
                    let top = tiers.iter().copied().max().unwrap_or(0) as i32;
                    let model = z.upgrade_id.is_empty() && (z.tier_cap == 0 || tiers == [0; 3]) && z.tier_min <= top;
                    // (Its next upgrades; the tiers are only looked at on the first path.)
                    let next = || self.tower_tiers[h.def].as_ref().is_some_and(|tt| (0..3).any(|p| {
                        let mut k = tiers;
                        k[p] += 1;
                        let at = tiers[p] as i32;
                        tt.by_tiers(k).is_some() && (p == 0 && z.tier_min <= at && at < z.tier_cap
                            || !z.upgrade_id.is_empty() && tt.upgrades.iter().any(|u| u.path == p && u.tier as i32 == at && u.name == z.upgrade_id))
                    }));
                    if model || !paragon && next() {
                        out.push(((icon.clone(), z.buff_name.clone(), z.buff_max, 1, 0, true), 0));
                    }
                }
            }
            if out.len() > before {
                lit.push(s);
            }
        }

        // MakeshiftAreaSupports (AddBuffQueriesFromMakeshiftSupportZones @0x1812c0280; CheckFiltersModelOnly @0x181069b20): the area's
        // tower's, one of each mutatorId.
        let mut ids: Vec<(&str, u32)> = Vec::new();
        if let Some((tier, d)) = deck.as_ref().and_then(|d| self.tier(d.0).and_then(|x| Some((x, x.decks.get(d.2)?)))) {
            for a in tier.area_supports.iter().filter(|a| a.restrict.is_empty() || d.name.ends_with(a.restrict.as_str())) {
                let takes = a.filters.iter().all(|f| area_filter(areas, &f.types, f.exclusive));
                if takes && !ids.iter().any(|x| x.0 == a.id) {
                    ids.push((&a.id, 1));
                    if let Some(icon) = &a.icon {
                        out.push(((icon.clone(), a.buff_name.clone(), 0, 1, 0, true), 0));
                    }
                }
            }
        }
        // AddBuffQueriesFromSupportZones @0x1812c0890: every Support but the moved tower's own whose filters take the model
        // (CheckBehaviorModelOnly @0x1810cf710), in reach (IsInZone @0x1810cff40), up to its mutator's stacks
        // (TowerHasImmunityToMutator @0x1812c2fe0), and whose Mutate changes the model: there the `icon_needs`.
        for (s, w) in self.towers.iter().enumerate().filter(|(s, w)| Some(*s) != h.moved && !w.suspended) {
            let Some(tier) = self.tier(s) else { continue };
            // (EnergisingTotemBehavior.GetRange, as in supports_from.)
            let r = if self.totem_rounds.iter().any(|x| x.0 == w.id && x.1 < 1) { 0.0 } else { self.zone_range(s, tier) };
            for sp in &tier.supports {
                // (TowerBehaviorBuffs, above; the Paragon-only twins have the others' icons.)
                if matches!(sp.kind.as_str(), "poplust" | "range_x") || matches!(sp.id.as_str(), "BananaCentralBuff" | "CentralMarketBuff" | "ShinobiTactics") || sp.only_paragon {
                    continue;
                }
                let Some(icon) = &sp.icon else { continue };
                let r = sp.radius.unwrap_or(r);
                if !sp.global && far(s) > r * r || !self.support_takes_model(sp, h.def, held.set, tiers) || !sp.icon_needs.as_deref().is_none_or(has) {
                    continue;
                }
                match ids.iter_mut().find(|x| x.0 == sp.id) {
                    Some(x) if x.1 >= sp.stacks.dmax(1) => continue,
                    Some(x) => x.1 += 1,
                    None => ids.push((&sp.id, 1)),
                }
                out.push(((icon.clone(), sp.buff_name.clone(), sp.buff_max, 1, 0, true), 0));
                // (MonkeySubParagonSupport.CanShowInactiveBuffIcon @0x18106de50: a second, greyed query, which names its tower.)
                if sp.kind == "subparagon" && !lit.contains(&s) {
                    lit.push(s);
                }
            }
            // The supports a submerged Sub makes (Submerge.UpdateSupports @0x1810cd5a0), as in own_buff_queries but by the model alone, so
            // affectsOnlyWater (Filter @0x1810067f0) isn't asked.
            if let Some((sm, i)) = tier.submerge.as_ref().zip(tier.own_icon.as_ref()).filter(|_| w.submerged) {
                let near = far(s) <= r * r;
                if has("ability") && (sm.cooldown_scale_global != 1.0 || near && sm.cooldown_scale != 1.0) || near && sm.hero_xp != 1.0 && hero {
                    out.push(((i.icon.clone(), i.buff_name.clone(), i.buff_max, 1, 0, true), 0));
                }
            }
        }
        if name == "MonkeyVillage" {
            for s in (0..self.towers.len()).filter(|&s| far(s) <= held.range * held.range) {
                lit.push(s);
                // (A Beast Handler's beasts with it.)
                if self.def_kind(self.towers[s].def) == "BeastHandler" {
                    lit.extend((0..self.towers.len()).filter(|&c| self.towers[c].sub.as_ref().is_some_and(|x| x.pet && x.parent == self.towers[s].id)));
                }
            }
        }
        let icons = self.group_buffs(out).into_iter().map(|g| Shown { icon: g.icon, n: g.n, active: g.active, rounds: 0, full: g.full_n }).collect();
        (icons, lit)
    }

    /// The power tower a Power puts down.
    pub fn power_tower_def(&self, id: &str) -> Option<usize> {
        self.power_tower_defs.get(id).copied()
    }

    /// Whether a support's filters take a tower model (their FilterTowerModel; nothing of a placed tower is asked).
    fn support_takes_model(&self, sp: &crate::data::Support, def: usize, set: u32, tiers: [u8; 3]) -> bool {
        let name = &self.tower_defs[def].0;
        let hero = self.hero_def(def).is_some();
        let areas = &self.tower_defs[def].1.areas;
        let named = |ids: &[String]| ids.is_empty() || ids.iter().any(|x| x == name);
        let top = tiers.iter().copied().max().unwrap_or(0) as i32;
        (sp.sets.is_empty() || sp.sets.iter().any(|&m| m & set != 0))
            && named(&sp.bases)
            && (sp.skins.is_empty() || hero && self.hero_skin.as_ref().is_some_and(|k| sp.skins.contains(k)))
            && (!sp.heroes || hero)
            && (sp.area_types.is_empty() || area_filter(areas, &sp.area_types, false))
            && (sp.area_only.is_empty() || area_filter(areas, &sp.area_only, true))
            && (!named(&sp.min_tiers_ids) || (0..3).all(|k| tiers[k] >= sp.min_tiers[k]))
            && sp.highest_tier.as_ref().is_none_or(|(lo, hi, heroes_too, ids)| !named(ids) || hero && !heroes_too || (*lo..=*hi).contains(&top))
    }
}

/// FilterTowerByPlaceableArea.FilterTowerModel (58.2 @0x180e191d0): one of the model's area types is listed, or with `exclusive` all of
/// them (6 counts as water). The spot itself isn't asked.
fn area_filter(own: &[i32], types: &[i32], exclusive: bool) -> bool {
    if exclusive {
        own.iter().all(|a| types.contains(a) || *a == 6 && types.contains(&1))
    } else {
        types.iter().any(|a| own.contains(a))
    }
}
