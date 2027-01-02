//! What a save keeps of the towers' behaviours (their GetSaveMetaData / SetSaveMetaData) that isn't in `TowerSave` / `SubSave`
//! themselves, and of the match's own state. Every field is optional: a save without it loads as before it was kept.
//!
//! All addresses are BTD6 58.2. Times are kept as they are: LoadMapSaveData (@0x1807b46a0) puts Simulation.time and roundTime back
//! first. What the game does not save is lost here too: ordinary ability attacks under way (`ActivateAttackModel.isSaved` is set on
//! the Battle Cat's only), timed buffs but the ones of `GetMutatorSaveData`, a weapon's last shot (but the ones that start in
//! cooldown).
use super::*;
use crate::saved_games::{meta_float, meta_point};
use serde::{Deserialize, Serialize};

/// An AirUnit's (GetSaveMetaData @0x18100ca40): position, rotation and time on its path, here with its height flag.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AirSave {
    pub pos: [f32; 2],
    pub rot: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_path: Option<f32>,
    /// FollowTouchSetting.currentPosition (@0x1810f3750), PursuitSetting.lastDestination (@0x181106cb0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub touch: Option<[f32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pursuit: Option<[f32; 2]>,
    /// GyrfalconPattern (@0x1810f55b0): the handler it hovers over, cooldownStartedAt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bird: Option<(Option<u64>, i64)>,
}

/// One weapon's counters, for the `nth` weapon of its name in the attack.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, rrbtd6_snap::Snap)]
pub struct WeaponSave {
    pub attack: String,
    pub name: String,
    pub nth: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub life_from: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pierce_from: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change_n: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dup_n: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sun: Option<(i32, i64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upgrades: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<i64>,
}

/// Overclock or Take Aim on a tower: [interval, Village range, range, frames left], Take Aim's own, what shows it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoostSave {
    pub boost: (f32, f32, f32, f32),
    #[serde(default)]
    pub take_aim: Option<[f32; 2]>,
    #[serde(default)]
    pub fx: Option<String>,
    #[serde(default)]
    pub icon: Option<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CarrySave {
    /// Redeploy: the tower it flies to, the one it carries, where to, that tower's wait.
    pub to: Option<u64>,
    pub carry: Option<u64>,
    pub place: Option<[f32; 2]>,
    pub wait: Option<(u64, i32)>,
    /// On the carried tower: its attacks paused, isBeingRedeployed.
    pub paused: bool,
    pub carried: bool,
    /// DoorGunner: the tower it flies to, the one on board.
    pub gunner_to: Option<u64>,
    pub gunner: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BehaviourSave {
    /// Bank's depositedCash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bank: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub air: Option<AirSave>,
    /// PathSupplier.reverse.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reverse: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_at: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rounds_passed: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free_rounds: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peel: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vigilante_at: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heal_leak: Option<(f64, i32)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spirit_radius: Option<f32>,
    /// NecromancerEmission's graveyard: (round, RBE).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub graveyard: Vec<(usize, f32)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub weapons: Vec<WeaponSave>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overclock: Option<BoostSave>,
    /// BloodSacrificeBuff.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blood: Option<(f32, f32, f32)>,
    /// A boss's TowerStun: frames left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stun: Option<f32>,
    /// ApplyTowerFreeze (Glacial Trail): the round of its next freeze, the rounds the one on it has left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub freeze: Option<(i32, u32)>,
    /// MorphTower (its form worn; the frame its change started).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub morphed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub morph_at: Option<u64>,
    /// MarkedToPop: phase, executionStartedAt, its two lengths.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marked: Option<(u8, i64, [f32; 2])>,
    /// MutateRemoveAllAttacksOnAbilityActivate: frames left.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub muted: Option<f32>,
    /// LeapingSword's landing spot; SwordCharge waiting to start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leap: Option<[f32; 2]>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub charge: bool,
    /// FinalStrike: countingFrom, currentMissileIndex, lastMissileFiredAt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_strike: Option<(u64, i32, i64)>,
    /// ActivateTempTargetPrioSupportZone (Striker Jones' Concussive Shell focus): under way.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub focus_zone: bool,
    /// Bloonscrapper's scrap and depositedScrap; the Wererabbit's next leaps (`geraldo::Were`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scrap: Option<(f32, f32)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub were: Option<(i64, i64, i64, [f32; 2], usize)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carry: Option<CarrySave>,
    /// The Pet Rabbit the others hop to: those still on their way (P-SAVERABBITS).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rabbits: Option<Vec<u64>>,
    /// The Rare Quincy action figure's originalPurchasePrice (P-SAVEFIGURE).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub figure: Option<i32>,
    /// An item tower's Tower.worth (P-SAVEITEMWORTH).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worth: Option<f64>,
}

/// The match's own: Simulation.GetSaveMetaData (@0x180bf2ce0) and MapSaveDataModel's players.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MatchSave {
    /// sharedAbilityCooldowns.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shared_cooldowns: Vec<(String, f32)>,
    /// PlayerSaveData.freeTowers, and the uses left of each of its towerDiscounts, in order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free_towers: Option<Vec<(String, i32)>>,
    #[serde(default)]
    pub discount_uses: Vec<i32>,
    /// hasTakenLeakDamageLastRound.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub leaked: bool,
    /// BeastHandlerLeash's contributors: (handler, beast, the handler that gave its own), in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merges: Vec<(u64, String, u64)>,
}

/// Sub-towers whose TowerModel has no SavedSubTowerModel: `CreateMapSaveData` (@0x1807b1170) keeps a sub-tower only with one.
/// (Corvus' Spirit, the fifth, is the running spell's.) The UCAV and the swarm's drones come back with their ability (UCAV
/// @0x1811a2730, DroneSwarm @0x181160d00), so they are kept as they are.
fn comes_back(name: &str, swarm: bool) -> bool {
    match name {
        "ComancheDefenceHeli" | "BallOfLightTower" => false,
        "Drone" => swarm,
        _ => true,
    }
}

impl Game {
    /// VERIFIED-DECOMP P-SAVESUBKIND: whether a save keeps sub-tower `t` (`comes_back`). Etienne's own drone is made again by
    /// DroneSupport, Comanche Defence's helis and Adora's Ball of Light are lost. RRBTD6_NO_SAVESUBKIND: every one is kept.
    pub(crate) fn sub_is_saved(&self, t: &Tower) -> bool {
        let Some(s) = t.sub.as_ref() else { return true };
        let swarm = self.towers.iter().any(|o| o.sub.as_ref().is_some_and(|x| x.parent == s.parent && x.spec.name == "DroneSwarmDrone"));
        env_flag!("RRBTD6_NO_SAVESUBKIND") || comes_back(&s.spec.name, swarm)
    }

    /// VERIFIED-DECOMP P-SAVETIMEDMUT: GetMutatorSaveData (@0x1807b2d00) lists the mutators a save keeps: none of the timed buffs of
    /// `Tower::timed_muts` (Heat It Up, Artillery Command, Tech Terror's camo ...) but Emergency Unlock's, which its ability saves
    /// (@0x181162900). A mod's own stay. RRBTD6_NO_SAVETIMEDMUT: all are kept.
    pub(crate) fn saved_mutators(&self, t: &Tower) -> Vec<(String, String, f32, i64)> {
        let lost = |id: &str| matches!(id, "ArtilleryCommand" | "DetectCamoOnAbility") || id.starts_with("HeatItUp") || id.starts_with("PierceUp");
        t.timed_muts.iter().filter(|m| env_flag!("RRBTD6_NO_SAVETIMEDMUT") || !lost(&m.0)).cloned().collect()
    }

    pub(crate) fn match_save(&self) -> MatchSave {
        MatchSave {
            shared_cooldowns: self.shared_cd_left.iter().map(|(k, v)| (k.clone(), *v)).collect(),
            free_towers: Some(self.free_towers.clone()),
            discount_uses: self.sim_discounts.iter().map(|d| d.4).collect(),
            leaked: self.took_leak_damage,
            merges: self.merges.clone(),
        }
    }

    /// The match's own state, once the towers are there.
    pub(crate) fn match_restore(&mut self, s: &MatchSave) {
        // VERIFIED-DECOMP P-SAVESHAREDCD: Simulation.SetSaveMetaData (@0x180bf9200) reads SharedAbilityCooldowns. RRBTD6_NO_SAVESHAREDCD.
        if !env_flag!("RRBTD6_NO_SAVESHAREDCD") {
            self.shared_cd_left = s.shared_cooldowns.iter().cloned().collect();
        }
        // VERIFIED-DECOMP P-SAVEFREETOWERS: TowerInventory.SetFreeTowersSaveData (@0x1812ea6e0) and SetTowerDiscountSaveData
        // (@0x1812eaed0): what was used stays used (Bonus Monkey gave another free Dart after every load), what was saved up stays.
        // RRBTD6_NO_SAVEFREETOWERS: what the towers put back left of a new match's.
        if let Some(free) = s.free_towers.as_ref().filter(|_| !env_flag!("RRBTD6_NO_SAVEFREETOWERS")) {
            self.free_towers = free.clone();
            for (d, n) in self.sim_discounts.iter_mut().zip(&s.discount_uses) {
                d.4 = *n;
            }
        }
        // VERIFIED-DECOMP P-SAVELEAKED: MapSaveDataModel.hasTakenLeakDamageLastRound (+0x5c; @0x1807b1170, @0x1807b46a0): no shield
        // for the next round. RRBTD6_NO_SAVELEAKED.
        if !env_flag!("RRBTD6_NO_SAVELEAKED") {
            self.took_leak_damage = s.leaked;
        }
        // VERIFIED-DECOMP P-SAVEMERGES: BeastHandlerLeash.GetSaveMetaData / LateSetSaveMetaData (@0x181022a50, @0x181024ab0) keep
        // contributingHandlersByBeast and beastsLostThroughContribution. Without them a continued match's merged beasts went back to
        // their handlers and the big one lost their power. RRBTD6_NO_SAVEMERGES.
        if !env_flag!("RRBTD6_NO_SAVEMERGES") {
            let there = |id: u64| self.towers.iter().any(|t| t.id == id);
            self.merges = s.merges.iter().filter(|m| there(m.0) && there(m.2)).cloned().collect();
            self.leash_sets.clear();
            for (to, beast, from) in &self.merges {
                self.leash_sets.entry((*to, beast.clone())).or_default().0.push(Some(*from));
            }
        }
    }

    pub(crate) fn behaviour_save(&self, t: usize) -> Option<BehaviourSave> {
        let tw = &self.towers[t];
        let tier = self.tier(t)?;
        let own = tw.sub.is_none();
        let clock = tier.air.as_ref().is_some_and(|a| !a.patterns.is_empty());
        // (Rosalia's, the Spirit's and the drones' places are kept with the rest of theirs.)
        let air = tw.air.as_ref().filter(|a| a.sp.is_none() && !tier.air.as_ref().is_some_and(|s| s.rosalia.is_some() || s.spirit_move.is_some())).map(|a| AirSave {
            pos: meta_point(a.pos),
            rot: meta_float(if clock { a.pm_rot } else if tier.grapple.is_some() { a.angle * RAD2DEG + 90.0 } else if tier.air.as_ref().is_some_and(|s| s.fighter.is_some()) { a.fp_rot } else { a.hm_rot }),
            on_path: (clock && a.pm_cur != PM_NONE).then(|| meta_float(a.pm_t)),
            touch: (own && !clock).then(|| meta_point(a.touch)),
            pursuit: a.pursuit_last.map(meta_point),
            bird: tier.grapple.as_ref().map(|_| (a.gy.hover.then_some(a.gy.hov), a.gy.cd_start)),
        });
        let s = BehaviourSave {
            bank: (tw.bank_deposited != 0.0).then(|| meta_float(tw.bank_deposited)),
            air,
            rabbits: self.rabbits_save(t),
            figure: self.figure_price.get(&tw.id).copied(),
            worth: (!own && tw.invested != 0.0).then_some(tw.invested),
            reverse: tw.air_reverse,
            auto_at: (tier.auto_ability.is_some() && tw.auto_t > -1.0e9).then_some(tw.auto_t),
            rounds_passed: (tw.rounds_passed > 0).then_some(tw.rounds_passed),
            free_rounds: (tw.city_rounds != 0).then_some(tw.city_rounds),
            peel: (tw.peel_credit > 0).then_some(tw.peel_credit),
            vigilante_at: tw.vigilante_at,
            heal_leak: (tw.heal_leak.0 > 0.0).then_some(tw.heal_leak),
            spirit_radius: tw.spirit_v.as_ref().filter(|_| tw.paragon.is_none()).map(|v| meta_float(v.0)),
            graveyard: if tw.paragon.is_none() { tw.grave.clone() } else { Vec::new() },
            weapons: self.weapon_saves(t),
            overclock: tw.overclock.filter(|b| b.3.is_finite() && b.3 > 0.0).map(|boost| BoostSave { boost, take_aim: tw.take_aim, fx: tw.overclock_fx.clone(), icon: tw.overclock_icon.clone() }),
            blood: tw.blood.filter(|b| b.2.is_finite()),
            stun: (self.boss_game.is_some() && tw.boss_stun > 0.0 && tw.boss_stun.is_finite()).then_some(tw.boss_stun),
            freeze: (tw.freeze_next >= 0 || tw.map_freeze > 0).then_some((tw.freeze_next, tw.map_freeze)),
            morphed: tw.morph.as_ref().is_some_and(|m| m.2.is_infinite()),
            morph_at: tw.morph_wait.as_ref().map(|w| w.1),
            marked: tw.mtp.as_ref().filter(|m| m.phase == 1 || m.phase == 2).map(|m| (m.phase, m.exec_at, m.frames)),
            muted: (tw.mute > 0.0 && tw.mute.is_finite()).then_some(tw.mute),
            leap: tw.leap.as_ref().filter(|l| l.land_at >= 0).map(|l| meta_point(l.at)),
            charge: tw.charge.as_ref().is_some_and(|c| c.active && c.initial_at >= 0),
            final_strike: tw.fstrike,
            scrap: self.scrappers.get(&tw.id).map(|s| (s.scrap, s.deposited)).filter(|s| *s != (0.0, 0.0)),
            were: tw.were.as_ref().map(|w| w.saved()),
            focus_zone: tw.temp_supports.iter().any(|(sp, left, _)| sp.kind == "point_spread" && *left > 0.0),
            carry: Some(CarrySave {
                to: tw.rd_target,
                carry: tw.rd_carry,
                place: tw.rd_ph,
                wait: tw.rd_wait,
                paused: tw.rd_paused,
                carried: tw.redeploying,
                gunner_to: tw.hover_target,
                gunner: tw.hover_carry,
            })
            .filter(|c| *c != CarrySave::default()),
        };
        (s != BehaviourSave::default()).then_some(s)
    }

    fn weapon_saves(&self, t: usize) -> Vec<WeaponSave> {
        // (Saved again before its first step after a load: what waits for its weapons.)
        if let Some(s) = self.saved_weapons.iter().find(|s| s.0 == self.towers[t].id) {
            return s.1.clone();
        }
        let Some(tier) = self.tier(t) else { return Vec::new() };
        let mut out: Vec<WeaponSave> = Vec::new();
        for (w, st) in tier.attacks.iter().flat_map(|a| a.weapons.iter()).zip(&self.towers[t].weapons) {
            if st.key.0 != w.name {
                continue;
            }
            let nth = self.towers[t].weapons.iter().take_while(|o| !std::ptr::eq(*o, st)).filter(|o| o.attack == st.attack && o.key.0 == st.key.0).count() as u32;
            let s = WeaponSave {
                attack: st.attack.clone(),
                name: st.key.0.clone(),
                nth,
                life_from: w.life_speed.and(Some(st.life_from)).filter(|v| *v != i32::MIN),
                pierce_from: w.life_pierce.and(Some(st.pierce_from)).filter(|v| *v != i32::MIN),
                clip: w.burst.as_ref().filter(|b| !b.over_time && st.burst_left != b.count).map(|_| st.burst_left),
                change_n: w.change_emit.as_ref().map(|_| st.change_n).filter(|n| *n != 0),
                dup_n: w.dup_emit.as_ref().map(|_| st.dup_n).filter(|n| *n != 0),
                sun: w.blazing_sun.and((st.sun_stacks != 0).then_some((st.sun_stacks, st.sun_last))),
                upgrades: (!w.upgrades.is_empty() && st.upg_count > 0).then_some(st.upg_count),
                last: (w.start_cooldown && st.last > NEVER).then_some(st.last),
            };
            if (WeaponSave { attack: String::new(), name: String::new(), nth: 0, ..s.clone() }) != WeaponSave::default() {
                out.push(s);
            }
        }
        out
    }

    /// The weapons of a loaded tower are made in its first step (`Tower::weapons`): what they had counted goes on them then.
    /// VERIFIED-DECOMP P-SAVEWEAPONS, each SetSaveMetaData: LifeBasedAttackSpeed.calculateFrom (@0x180fa12d0), PierceFromLivesGained
    /// .calculateFrom (@0x180fb0420), BurstWeaponBehavior and its IncreasingArc's currentCount (@0x180f917d0, @0x180f92150),
    /// ChangeProjectilePerEmit (@0x180f927e0), DuplicateProjectilePerEmit (@0x180f98b70), TheBlazingSun (@0x180fbbf80),
    /// HasUpgradeableProjectiles (@0x180f9ff50), Weapon.lastEmission of a weapon that starts in cooldown only (@0x180f42c10).
    /// RRBTD6_NO_SAVEWEAPONS: all new.
    pub(crate) fn saved_weapons_on(&mut self, t: usize) {
        let id = self.towers[t].id;
        let Some(k) = self.saved_weapons.iter().position(|s| s.0 == id) else { return };
        for s in self.saved_weapons.swap_remove(k).1 {
            let Some(st) = self.towers[t].weapons.iter_mut().filter(|o| o.attack == s.attack && o.key.0 == s.name).nth(s.nth as usize) else { continue };
            st.life_from = s.life_from.unwrap_or(st.life_from);
            st.pierce_from = s.pierce_from.unwrap_or(st.pierce_from);
            st.burst_left = s.clip.unwrap_or(st.burst_left);
            st.change_n = s.change_n.unwrap_or(st.change_n);
            st.dup_n = s.dup_n.unwrap_or(st.dup_n);
            (st.sun_stacks, st.sun_last) = s.sun.unwrap_or((st.sun_stacks, st.sun_last));
            st.upg_count = s.upgrades.unwrap_or(st.upg_count);
            st.last = s.last.unwrap_or(st.last);
        }
    }

    /// VERIFIED-DECOMP P-SAVEAREA: LoadMapSaveData (58.2 @0x1807b46a0) hands TowerManager.CreateTower (@0x180e1f3d0) the saved areaPlacedOn.
    /// Ours was kept under the id the tower was first made with (`made`), so a continued match's towers had no area: none of its
    /// buffs (Ancient Portal) for the rest of it. RRBTD6_NO_SAVEAREA.
    pub(crate) fn area_loaded(&mut self, made: u64, id: u64, saved: Option<Option<i64>>) {
        if std::env::var_os("RRBTD6_NO_SAVEAREA").is_some() {
            return;
        }
        let now = self.area_of.remove(&made);
        // (`saved` none: a save from before it was kept.)
        if let Some(a) = saved.unwrap_or(now) {
            self.area_of.insert(id, a);
        }
    }

    /// A tower the load made and then gave its tiers: what its model's behaviours do as they are made (Initialise).
    /// P-SAVETIERS, VERIFIED-DECOMP SpiritOfTheForest.Initialise (@0x1810c5a30): a Druid x-5-x of a continued match had no vines at all,
    /// for the rest of the game. RRBTD6_NO_SAVETIERS.
    pub(crate) fn tiers_loaded(&mut self, t: usize) {
        if !env_flag!("RRBTD6_NO_SAVETIERS") {
            self.spirit_init(t);
            self.init_air(t);
        }
    }

    /// (P-SAVEBANK.)
    pub(crate) fn banks_loaded(&mut self) {
        for t in 0..self.towers.len() {
            if !env_flag!("RRBTD6_NO_SAVEBANK") && self.tier(t).is_some_and(|x| x.bank.is_some()) {
                self.towers[t].bank_from = self.towers[t].bank;
            }
        }
    }

    /// A tower's or sub-tower's behaviours, all towers there with their saved ids.
    pub(crate) fn behaviour_restore(&mut self, i: usize, s: &BehaviourSave) {
        let id = self.towers[i].id;
        let Some(tier) = self.tier(i).cloned() else { return };
        // VERIFIED-DECOMP P-SAVEBANK: Bank.SetSaveMetaData (@0x181021060): calculateInterestFrom = the cash saved, depositedCash its own.
        // Without them the next round's interest was lost, and a deposit counted as earned. RRBTD6_NO_SAVEBANK.
        // (`banks_loaded` sets the first.)
        if let Some(v) = s.bank.filter(|_| !env_flag!("RRBTD6_NO_SAVEBANK")) {
            self.towers[i].bank_deposited = v;
        }
        // VERIFIED-DECOMP P-SAVEREVERSE: PathSupplier / CenterElipsePattern.SetSaveMetaData (@0x1810ffd30, @0x1810ee050). RRBTD6_NO_SAVEREVERSE.
        if s.reverse && !env_flag!("RRBTD6_NO_SAVEREVERSE") {
            self.towers[i].air_reverse = true;
        }
        if let Some(a) = s.air.as_ref().filter(|_| !env_flag!("RRBTD6_NO_SAVEAIR")) {
            self.air_restore(i, a);
        }
        let tw = &mut self.towers[i];
        // VERIFIED-DECOMP P-SAVEAUTO: ActivateAbilityAfterInterval.lastActivatedAt (@0x181007780), the 5-x-x Spike Factory's. Without it
        // the spikes came at once after every load. RRBTD6_NO_SAVEAUTO.
        if let Some(v) = s.auto_at.filter(|_| !env_flag!("RRBTD6_NO_SAVEAUTO")) {
            tw.auto_t = v;
        }
        // VERIFIED-DECOMP P-SAVECOUNTS: RoundBasedAttackSpeed.numRoundsPassed (@0x1810b8da0), AddFreeTowerAfterRounds.roundCount
        // (@0x181009260), BananaPeelLimitProjectile.amountTowardsEmission (@0x180f8fe80), VigilanteTowerBehavior.lastActivatedAt
        // (@0x1810eafd0), HealLeakOverTime.healthRemaining and tickTimer (@0x1810552c0). RRBTD6_NO_SAVECOUNTS.
        if !env_flag!("RRBTD6_NO_SAVECOUNTS") {
            tw.rounds_passed = s.rounds_passed.unwrap_or(tw.rounds_passed);
            tw.city_rounds = s.free_rounds.unwrap_or(tw.city_rounds);
            tw.peel_credit = s.peel.unwrap_or(tw.peel_credit);
            tw.vigilante_at = s.vigilante_at.or(tw.vigilante_at);
            tw.heal_leak = s.heal_leak.unwrap_or(tw.heal_leak);
        }
        // VERIFIED-DECOMP P-SAVEGRAVE: NecromancerEmission.SetSaveMetaData (@0x180f39e00): the stores by round. RRBTD6_NO_SAVEGRAVE.
        if !s.graveyard.is_empty() && !env_flag!("RRBTD6_NO_SAVEGRAVE") {
            tw.grave = s.graveyard.clone();
        }
        // VERIFIED-DECOMP P-SAVEOVERCLOCK: GetMutatorSaveData / SetMutatorSaveData (@0x1807b2d00, @0x1807b7fb0) keep Overclock, Take Aim
        // and Blood Sacrifice with the frames they have left. RRBTD6_NO_SAVEOVERCLOCK.
        if !env_flag!("RRBTD6_NO_SAVEOVERCLOCK") {
            if let Some(b) = &s.overclock {
                tw.overclock = Some(b.boost);
                tw.take_aim = b.take_aim;
                tw.overclock_fx = b.fx.clone();
                tw.overclock_icon = b.icon.clone();
            }
            tw.blood = s.blood.or(tw.blood);
        }
        // VERIFIED-DECOMP P-SAVESTUN: ... and a boss's TowerStun. RRBTD6_NO_SAVESTUN.
        if let Some(v) = s.stun.filter(|_| !env_flag!("RRBTD6_NO_SAVESTUN")) {
            tw.boss_stun = v;
        }
        // VERIFIED-DECOMP P-SAVEFREEZE: ApplyTowerFreeze's TowerFreezeData (@0x18125a0f0, @0x18125b170): Glacial Trail's freeze went
        // off a tower with a load, and its next one never came at the saved round. RRBTD6_NO_SAVEFREEZE.
        if let Some(v) = s.freeze.filter(|_| !env_flag!("RRBTD6_NO_SAVEFREEZE")) {
            (tw.freeze_next, tw.map_freeze) = v;
        }
        // VERIFIED-DECOMP P-SAVECARRY: Redeploy and DoorGunner.LateSetSaveMetaData (@0x1811874d0, @0x18115f770). RRBTD6_NO_SAVECARRY.
        if let Some(c) = s.carry.as_ref().filter(|_| !env_flag!("RRBTD6_NO_SAVECARRY")) {
            (tw.rd_target, tw.rd_carry, tw.rd_ph, tw.rd_wait) = (c.to, c.carry, c.place, c.wait);
            (tw.rd_paused, tw.redeploying) = (c.paused, c.carried);
            (tw.hover_target, tw.hover_carry) = (c.gunner_to, c.gunner);
        }
        // VERIFIED-DECOMP P-SAVEABILITIES, the abilities that go on after a load: MorphTower (@0x181175890 and the permanent
        // morph_mutator; the Transforming Tonic's isn't saved), MarkedToPop (@0x181171260; activatedAt isn't saved, so the marking is
        // over at once), MutateRemoveAllAttacksOnAbilityActivate (@0x181178420), LeapingSword (StartJumpTo the spot), SwordCharge
        // (@0x181192380: it starts anew), FinalStrike. RRBTD6_NO_SAVEABILITIES: all lost.
        if !env_flag!("RRBTD6_NO_SAVEABILITIES") {
            let form = self.level_tier(i).and_then(|b| b.abilities.iter().find_map(|a| a.morph_self.clone()));
            let sword = tier.abilities.iter().find_map(|a| a.track_charge.clone());
            let leap = tier.abilities.iter().find_map(|a| a.leap.clone());
            let tw = &mut self.towers[i];
            if let Some(ms) = form {
                if s.morphed {
                    tw.morph = Some((ms.tier.clone(), ms.display.clone(), f32::INFINITY));
                }
                tw.morph_wait = s.morph_at.map(|at| (ms, at));
            }
            if let Some((phase, exec_at, frames)) = s.marked {
                tw.mtp = Some(MtpState { phase, act_at: 0, exec_at, frames, lin: [Vec::new(), Vec::new()] });
            }
            tw.mute = s.muted.unwrap_or(tw.mute);
            tw.fstrike = s.final_strike.or(tw.fstrike);
            if let (Some(sc), true) = (sword, s.charge) {
                tw.charge = Some(ChargeState { spec: *sc, pending: true, active: false, iteration: 0, initial_at: -1, end_at: -1, projs: Vec::new() });
            }
            if let (Some(lp), Some(at)) = (leap, s.leap) {
                self.leap_start(i, &lp, at, None);
            }
        }
        // VERIFIED-DECOMP P-SAVESCRAP: Bloonscrapper.SetSaveMetaData (@0x18102d120). RRBTD6_NO_SAVESCRAP.
        if let Some(v) = s.scrap.filter(|_| !env_flag!("RRBTD6_NO_SAVESCRAP")) {
            let st = self.scrappers.entry(id).or_default();
            (st.scrap, st.deposited) = v;
        }
        // VERIFIED-DECOMP P-SAVEWERE: TargetWererabbit.SetSaveMetaData (@0x181133c30). RRBTD6_NO_SAVEWERE: it starts anew.
        if let Some(v) = s.were.filter(|_| !env_flag!("RRBTD6_NO_SAVEWERE")) {
            self.towers[i].were = Some(Box::new(geraldo::Were::loaded(v)));
        }
        // (P-SAVERABBITS.)
        if let Some(v) = &s.rabbits {
            self.rabbits_restore(i, v);
        }
        // VERIFIED-DECOMP P-SAVEFIGURE: IncreaseTowerWorthOverRounds.SetSaveMetaData (58.2 @0x18105f1a0): its originalPurchasePrice. Without
        // it Process would take the price of the round it is loaded in. RRBTD6_NO_SAVEFIGURE: none.
        if let Some(v) = s.figure.filter(|_| !env_flag!("RRBTD6_NO_SAVEFIGURE")) {
            self.figure_price.insert(id, v);
        }
        // VERIFIED-DECOMP P-SAVEITEMWORTH: Tower.SetSaveData (@0x180d14270) gives every tower its worth, an item's too (P-ITEMWORTH).
        // RRBTD6_NO_SAVEITEMWORTH: 0.
        if let Some(v) = s.worth.filter(|_| !env_flag!("RRBTD6_NO_SAVEITEMWORTH")) {
            self.towers[i].invested = v;
        }
        // VERIFIED-DECOMP P-SAVEFOCUSZONE: ActivateTempTargetPrioSupportZone.LateSetSaveMetaData (@0x181144c90): one not run out is
        // activated again, from its start. RRBTD6_NO_SAVEFOCUSZONE: lost.
        if s.focus_zone && !env_flag!("RRBTD6_NO_SAVEFOCUSZONE") {
            let steps = self.steps as u64;
            for sp in tier.abilities.iter().flat_map(|a| &a.supports).filter(|sp| sp.kind == "point_spread") {
                self.towers[i].temp_supports.push((sp.clone(), sp.lifespan * FPS, steps));
            }
        }
        // VERIFIED-DECOMP P-SAVESPIRIT: SpiritOfTheForest.currentRadius (as a Paragon's, P-SAVEPARAGON): the vines of a Druid that had
        // grown them started at his feet again. RRBTD6_NO_SAVESPIRIT.
        if let Some(r) = s.spirit_radius.filter(|_| !env_flag!("RRBTD6_NO_SAVESPIRIT")) {
            if let Some(v) = self.towers[i].spirit_v.as_mut() {
                v.0 = r;
            }
        }
        if !s.weapons.is_empty() && !env_flag!("RRBTD6_NO_SAVEWEAPONS") {
            self.saved_weapons.push((id, s.weapons.clone()));
        }
    }

    /// VERIFIED-DECOMP P-SAVEAIR: AirUnit.SetSaveMetaData (@0x18100d2a0): the position and rotation; PathMovement: t, takingOff off, the
    /// supplier found again (SetPositionFromSave @0x1810a60e0 -> SetupPathSuppliers -> FindCurrSupplier), on its path, the take-off's
    /// animation over (tt = 1). Without it every plane of a continued match took off again and every heli stood at its pad.
    /// GyrfalconPattern.LateSetSaveMetaData (@0x1810f7190), FollowTouchSetting (@0x1810f3cf0), PursuitSetting (@0x181106f30).
    /// RRBTD6_NO_SAVEAIR.
    fn air_restore(&mut self, i: usize, s: &AirSave) {
        let Some(spec) = self.tier(i).and_then(|t| t.air.clone()) else { return };
        let grapple = self.tier(i).is_some_and(|t| t.grapple.is_some());
        let target = self.towers[i].target;
        let Some(a) = self.towers[i].air.as_mut() else { return };
        if !spec.patterns.is_empty() {
            let want = spec.patterns.iter().position(|p| pattern_mode(p) == Some(target)).unwrap_or(0);
            a.pm_t = s.on_path.unwrap_or(0.0);
            a.pm_takeoff = false;
            a.pm_cur = want as i32;
            a.pm_tpf = (spec.speed / pattern_length(&spec.patterns[want])) * (1.0 / 60.0);
            a.on_path = true;
            a.tt = 1.0;
            a.pm_rot = s.rot;
        } else if grapple {
            a.gy.init = true;
            if let Some((over, at)) = s.bird {
                a.gy.hover = over.is_some();
                a.gy.hov = over.unwrap_or(0);
                a.gy.cd_start = at;
            }
            a.gy.last_pos = s.pos;
        } else {
            (a.fp_rot, a.hm_rot) = (s.rot, s.rot);
        }
        a.pos = s.pos;
        a.angle = (s.rot - 90.0) * DEG2RAD;
        a.touch = s.touch.unwrap_or(a.touch);
        a.pursuit_last = s.pursuit.or(a.pursuit_last);
    }

    /// Etienne's own drones, made with him as the load put him back, take the ids a new one gets in his first Process
    /// (P-SAVESUBKIND). `ids`: the next object id of the save.
    pub(crate) fn new_drone_ids(&mut self, saved: &[u64], mut next: u64) -> u64 {
        for t in &mut self.towers {
            if t.sub.as_ref().is_some_and(|s| s.spec.name == "Drone") && !saved.contains(&t.id) {
                t.id = next;
                next += 1;
            }
        }
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::saved_games::{restore, saves_now, snapshot, Save};

    fn fresh() -> Game {
        let mut g = tests_support::game();
        g.freeplay_seed = 424242;
        g.cash = 1e9;
        g
    }
    fn save(g: &Game) -> Save {
        serde_json::from_slice(&serde_json::to_vec(&snapshot(g, "test", "Medium", None, "fp")).unwrap()).unwrap()
    }
    fn load(s: &Save) -> Game {
        let mut g = fresh();
        restore(&mut g, s).unwrap();
        g
    }
    fn put(g: &mut Game, name: &str, tiers: [u8; 3], d: f32) -> u64 {
        let def = g.tower_defs.iter().position(|x| x.0 == name).unwrap_or_else(|| panic!("no {name}"));
        let t = tests_support::place_near(g, def, d);
        let id = g.towers[t].id;
        for p in 0..3 {
            for _ in 0..tiers[p] {
                let t = g.at(id);
                g.cash = 1e9;
                assert!(g.upgrade(t, p), "{name} {tiers:?}");
            }
        }
        id
    }
    impl Game {
        /// What BTD6 leaves out of a save, from the match the save was made of: the weapons' last shots, the synced random's place, the
        /// order the attacks were made in (a load makes them tower by tower), the ordinary projectiles in the air, and the Powers under way (Monkey Boost, Thrive, Dart Time: none is among
        /// GetMutatorSaveData's, @0x1807b2d00). (For the loaded-match diagnostic of determinism_tests.rs.)
        pub(crate) fn take_unsaved(&mut self, of: &Game) {
            for t in &mut self.towers {
                if let Some(o) = of.towers.iter().find(|o| o.id == t.id) {
                    (t.weapons, t.aim, t.angle, t.pre_crit, t.crit_rolled) = (o.weapons.clone(), o.aim, o.angle, o.pre_crit.clone(), o.crit_rolled);
                    (t.attack_t, t.aims, t.placed_step) = (o.attack_t.clone(), o.aims.clone(), o.placed_step);
                    (t.attack_born, t.weapon_born, t.attack_made, t.cseq) = (o.attack_born.clone(), o.weapon_born.clone(), o.attack_made.clone(), o.cseq);
                    (t.turret_rel, t.shots, t.hit_damage, t.idle_t, t.had_target) = (o.turret_rel, o.shots, o.hit_damage, o.idle_t.clone(), o.had_target.clone());
                }
            }
            // Simulation.elapsedSinceFlush (+0x228; Simulate 58.2 @0x180bf99d0) is not saved: after a load the flush every 60 frames counts anew.
            self.flush_from = of.flush_from;
            self.synced = of.synced.clone();
            self.rng = of.rng;
            (self.projectiles, self.next_uid, self.steps) = (of.projectiles.clone(), of.next_uid, of.steps);
            (self.create_seq, self.weapon_seq) = (of.create_seq, of.weapon_seq);
            // (The factories' recycled objects and the order they list things in: BTD6 makes new factories on a load.)
            (self.grid_ids, self.grid_cand, self.path_rank, self.plist_mark, self.fact,) = (of.grid_ids.clone(), of.grid_cand.clone(), of.path_rank.clone(), of.plist_mark.clone(), of.fact.clone(),);
            (self.fact_at, self.pool, self.fact_created, self.fact_new, self.hit_taken,) = (of.fact_at.clone(), of.pool.clone(), of.fact_created.clone(), of.fact_new.clone(), of.hit_taken.clone(),);
            (self.proj_created, self.fact_mark, self.fill_first_id, self.fill_radius, self.fill_at,) = (of.proj_created.clone(), of.fact_mark.clone(), of.fill_first_id.clone(), of.fill_radius.clone(), of.fill_at.clone(),);
            (self.fill_objs, self.fill_end_id, self.grid_rank_pre, self.plist_rank_pre, self.proj_list,) = (of.fill_objs.clone(), of.fill_end_id.clone(), of.grid_rank_pre.clone(), of.plist_rank_pre.clone(), of.proj_list.clone(),);
            (self.proj_obj, self.proj_pool, self.proj_objs, self.proj_obj_emit, self.proj_objs_start,) = (of.proj_obj.clone(), of.proj_pool.clone(), of.proj_objs.clone(), of.proj_obj_emit.clone(), of.proj_objs_start.clone(),);
            (self.zone_seq0,) = (of.zone_seq0.clone(),);
            (self.power_boosts, self.thrives, self.dart_time) = (of.power_boosts.clone(), of.thrives.clone(), of.dart_time.clone());
        }
        fn at(&self, id: u64) -> usize {
            self.towers.iter().position(|t| t.id == id).unwrap_or_else(|| panic!("tower {id} is gone"))
        }
    }

    /// Every tower at its three tier 5s plays a round with the rest; what the save holds is what a load of it saves again.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn every_towers_save_comes_back_as_it_was() {
        let names: Vec<String> = {
            let g = fresh();
            (0..g.tower_defs.len())
                .filter(|&d| g.hero_def(d).is_none() && g.tower_tiers[d].as_ref().is_some_and(|t| t.tiers.contains_key("500") && t.tiers.contains_key("005")))
                .map(|d| g.tower_defs[d].0.clone())
                .collect()
        };
        assert!(names.len() > 20, "{names:?}");
        let mut wrong = Vec::new();
        for name in &names {
            for path in 0..3 {
                let mut g = fresh();
                let mut tiers = [0; 3];
                tiers[path] = 5;
                let def = g.tower_defs.iter().position(|x| x.0 == *name).unwrap();
                let water = !(0..8).any(|k| g.can_place(def, { let c = g.track.pos(150.0 + k as f32 * 30.0); [c[0] + 34.0, c[1]] }) || g.can_place(def, { let c = g.track.pos(150.0 + k as f32 * 30.0); [c[0], c[1] + 34.0] }));
                if water || name == "MonkeyVillage" && path == 2 {
                    continue;
                }
                // (As far up as it goes alone: a Beast Handler's fifth tier wants more beasts.)
                let id = put(&mut g, name, [0; 3], 220.0);
                while tiers[path] > 0 && g.upgrade(g.at(id), path) {
                    tiers[path] -= 1;
                    g.cash = 1e9;
                }
                g.start_round();
                let mut s = None;
                for _ in 0..20000 {
                    let r = g.round;
                    g.step();
                    if g.round != r && saves_now(&g) {
                        s = Some(save(&g));
                        break;
                    }
                }
                let Some(s) = s else { wrong.push(format!("{name} {path}: no round won")); continue };
                let again = save(&load(&s));
                if again != s {
                    let (a, b) = (serde_json::to_value(&s).unwrap(), serde_json::to_value(&again).unwrap());
                    let mut out = Vec::new();
                    differ(&a, &b, String::new(), &mut out);
                    wrong.push(format!("{name} {path}: {}", out.iter().take(4).cloned().collect::<Vec<_>>().join(" | ")));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
    fn differ(a: &serde_json::Value, b: &serde_json::Value, at: String, out: &mut Vec<String>) {
        use serde_json::Value::{Array, Null, Object};
        match (a, b) {
            (Object(x), Object(y)) => {
                for k in x.keys().chain(y.keys().filter(|k| !x.contains_key(*k))) {
                    differ(x.get(k).unwrap_or(&Null), y.get(k).unwrap_or(&Null), format!("{at}.{k}"), out);
                }
            }
            (Array(x), Array(y)) if x.len() == y.len() => x.iter().zip(y).enumerate().for_each(|(i, (p, q))| differ(p, q, format!("{at}[{i}]"), out)),
            _ if a != b => out.push(format!("{at}: {} / {}", a.to_string().chars().take(90).collect::<String>(), b.to_string().chars().take(90).collect::<String>())),
            _ => {}
        }
    }

    /// The vines of a Druid's fifth tier (lost for good before), grown as far as they were.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn the_spirit_of_the_forest_comes_back() {
        let mut g = fresh();
        let id = put(&mut g, "Druid", [0, 5, 0], 220.0);
        let t = g.at(id);
        g.towers[t].spirit_v.as_mut().expect("vines").0 = 61.5;
        let back = load(&save(&g));
        let (v, w) = (back.towers[back.at(id)].spirit_v.as_ref().expect("no vines after the load"), g.towers[t].spirit_v.as_ref().unwrap());
        assert_eq!((v.0, v.3.len()), (61.5, w.3.len()));
    }

    /// What BTD6 keeps of a tower, set by hand on a few.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn kept_state_comes_back_and_the_rest_is_lost() {
        let mut g = fresh();
        let farm = put(&mut g, "BananaFarm", [0, 3, 0], 200.0);
        let ace = put(&mut g, "MonkeyAce", [0, 0, 0], 320.0);
        let dart = put(&mut g, "DartMonkey", [0, 0, 0], 440.0);
        let (f, d) = (g.at(farm), g.at(dart));
        g.towers[f].bank = 1234.0;
        g.towers[f].bank_deposited = 200.0;
        g.towers[d].overclock = Some((0.6, 1.0, 1.0, 900.0));
        g.towers[d].rounds_passed = 7;
        g.towers[d].timed_muts = vec![("HeatItUp".into(), "a".into(), 1.0, i64::MAX / 2), ("AModsOwn".into(), "b".into(), 1.0, i64::MAX / 2)];
        g.free_towers = vec![("DartMonkey".into(), 2)];
        g.took_leak_damage = true;
        for _ in 0..400 {
            g.step();
        }
        let s = save(&g);
        let back = load(&s);
        let (f, a, d) = (back.at(farm), back.at(ace), back.at(dart));
        assert_eq!((back.towers[f].bank_from, back.towers[f].bank_deposited), (back.towers[f].bank, 200.0));
        let (was, is) = (g.towers[g.at(ace)].air.as_ref().unwrap(), back.towers[a].air.as_ref().unwrap());
        assert!(!is.pm_takeoff && (is.pos[0] - was.pos[0]).abs() < 0.001 && (is.pos[1] - was.pos[1]).abs() < 0.001, "{:?} / {:?}", is.pos, was.pos);
        assert_eq!(back.towers[d].overclock.map(|o| o.3), g.towers[g.at(dart)].overclock.map(|o| o.3));
        assert!(back.towers[d].overclock.is_some() && back.towers[d].rounds_passed == 7);
        assert!(!back.towers[d].timed_muts.iter().any(|m| m.0 == "HeatItUp") && back.towers[d].timed_muts.iter().any(|m| m.0 == "AModsOwn"));
        assert_eq!((back.free_towers, back.took_leak_damage), (vec![("DartMonkey".to_string(), 2)], true));
    }

    /// What a running ability, a carry, a freeze and the like leave on a tower, all at once: a load puts it back, and saves it the same.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn running_abilities_and_carries_come_back() {
        let mut g = fresh();
        let (a, b) = (put(&mut g, "DartMonkey", [0, 0, 0], 200.0), put(&mut g, "TackShooter", [0, 0, 0], 320.0));
        let (i, pos) = (g.at(a), g.towers[g.at(b)].pos);
        let tw = &mut g.towers[i];
        (tw.rd_target, tw.rd_carry, tw.rd_ph, tw.rd_wait) = (Some(b), Some(b), Some([12.5, -3.25]), Some((b, 9)));
        (tw.hover_target, tw.hover_carry) = (Some(b), Some(b));
        tw.mtp = Some(MtpState { phase: 1, act_at: 0, exec_at: 400, frames: [30.0, 60.0], lin: [Vec::new(), Vec::new()] });
        tw.fstrike = Some((500, 3, 480));
        tw.mute = 90.0;
        (tw.freeze_next, tw.map_freeze) = (14, 2);
        (tw.heal_leak, tw.peel_credit, tw.vigilante_at) = ((12.0, 30), 4, Some(77));
        tw.were = Some(Box::new(geraldo::Were::loaded((700, 800, 900, pos, 0))));
        g.scrappers.entry(a).or_default().scrap = 25.0;
        let was = g.behaviour_save(i);
        let back = load(&save(&g));
        assert_eq!(back.behaviour_save(back.at(a)), was);
        let was = was.unwrap();
        assert!(was.carry.is_some() && was.marked.is_some() && was.final_strike.is_some() && was.muted.is_some() && was.freeze == Some((14, 2)));
        assert!(was.were.is_some() && was.scrap == Some((25.0, 0.0)) && was.heal_leak.is_some());
    }

    /// A handler's beast lent to another stays lent.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn merged_beasts_stay_merged() {
        let mut g = fresh();
        let (a, b) = (put(&mut g, "BeastHandler", [0, 3, 0], 200.0), put(&mut g, "BeastHandler", [0, 3, 0], 320.0));
        g.merges = vec![(a, "Velociraptor".into(), b)];
        g.leash_sets.insert((a, "Velociraptor".into()), (vec![Some(b)], Default::default()));
        let back = load(&save(&g));
        assert_eq!(back.merges, g.merges);
        assert_eq!(back.leash_sets.len(), 1);
    }

    /// A save from before these were kept loads as it did: nothing of theirs in it.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_save_without_them_still_loads() {
        let mut g = fresh();
        put(&mut g, "MonkeyAce", [0, 0, 0], 320.0);
        put(&mut g, "Etienne", [0, 0, 0], 200.0);
        for _ in 0..60 {
            g.step();
        }
        let mut v = serde_json::to_value(snapshot(&g, "test", "Medium", None, "fp")).unwrap();
        v.as_object_mut().unwrap().remove("state");
        for k in ["towers", "subs"] {
            for t in v[k].as_array_mut().unwrap() {
                t.as_object_mut().unwrap().remove("behaviours");
            }
        }
        let mut back = load(&serde_json::from_value(v).unwrap());
        for _ in 0..60 {
            back.step();
        }
        assert_eq!(back.towers.iter().filter(|t| t.sub.is_none()).count(), 2);
    }
}
