//! Corvus's CorvusManager (mana, Attunement, his castable spells) and the 16 spells
//! (P-CORVUSSPELLS, 58.2 decompile; docs/dev/research/corvus-spells.md).
//!
//! VERIFIED-DECOMP: one manager per player (CorvusManager.Initialise @0x1812d8630), reset once its
//! Corvus is gone (GetCorvus @0x1812d6ea0 -> ResetManager @0x1812dbb30); here one per Corvus tower.
//! No recording casts a spell yet. RRBTD6_NO_CORVUSSPELLS: no spell can be cast.
use super::*;
use crate::data::CorvusSpell;

/// Spell ids (CorvusSpellType).
pub mod spell {
    pub const AGGRESSION: u8 = 0;
    pub const MALEVOLENCE: u8 = 1;
    pub const SPEAR: u8 = 2;
    pub const STORM: u8 = 3;
    pub const ANCESTRAL_MIGHT: u8 = 4;
    pub const RECOVERY: u8 = 5;
    pub const SOUL_BARRIER: u8 = 6;
    pub const FROSTBOUND: u8 = 7;
    pub const EMBER: u8 = 8;
    pub const OVERLOAD: u8 = 9;
    pub const REPEL: u8 = 10;
    pub const HASTE: u8 = 11;
    pub const ECHO: u8 = 12;
    pub const TRAMPLE: u8 = 13;
    pub const NOURISHMENT: u8 = 14;
    pub const VISION: u8 = 15;
}

pub const CORVUS_MANA_MAX: i32 = 800;

/// What the spellbook shows for a spell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellState {
    /// Corvus's level is below the spell's.
    Locked,
    Ready,
    /// On (continuous) or running (instant): `left` of `total` seconds; a continuous spell can be
    /// cast again to end it.
    Active,
    Cooldown,
    /// Corvus is in Recovery: nothing but Recovery can be cast.
    Recovery,
    NoMana,
    /// Not now for another reason (no round running, Corvus or the Spirit stunned, Echo while the
    /// Spirit is absorbed, Nourishment in Deflation and Clicks, another active spell that rules it out).
    Unavailable,
}

/// One spell for the spellbook (`Game::corvus_spells`).
#[derive(Clone, Debug, PartialEq)]
pub struct SpellView {
    pub id: u8,
    /// The spell's text key ("Spear": its name and description in the game's text table).
    pub name: String,
    /// The icon sprite's name.
    pub icon: String,
    /// The Corvus level that has it.
    pub level: u8,
    pub cost: i32,
    /// Mana per second while on (continuous spells).
    pub upkeep: i32,
    pub continuous: bool,
    pub state: SpellState,
    /// `Game::corvus_cast` would act now (for an active continuous spell: end it).
    pub castable: bool,
    /// Seconds left and in all: of the spell while Active (a continuous one: until its next mana
    /// drain), of the cooldown while on Cooldown, else 0.
    pub left: f32,
    pub total: f32,
}

/// CorvusInstantSpellTiming / CorvusCooldownSpellTiming (framesActive of total) or
/// CorvusContinuousSpellTiming (frames counted down, total its interval).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, rrbtd6_snap::Snap)]
pub struct SpellTiming {
    pub frames: i32,
    pub total: i32,
}

/// A .NET Dictionary of spells in its enumeration order: a removed entry's place is taken by the
/// next one added, the last freed first.
#[derive(Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct SpellDict {
    slots: Vec<Option<(u8, SpellTiming)>>,
    free: Vec<usize>,
}

impl SpellDict {
    pub fn get(&self, id: u8) -> Option<SpellTiming> {
        self.slots.iter().flatten().find(|e| e.0 == id).map(|e| e.1)
    }
    fn get_mut(&mut self, id: u8) -> Option<&mut SpellTiming> {
        self.slots.iter_mut().flatten().find(|e| e.0 == id).map(|e| &mut e.1)
    }
    pub fn has(&self, id: u8) -> bool {
        self.get(id).is_some()
    }
    pub fn insert(&mut self, id: u8, t: SpellTiming) {
        if let Some(x) = self.get_mut(id) {
            *x = t;
        } else if let Some(k) = self.free.pop() {
            self.slots[k] = Some((id, t));
        } else {
            self.slots.push(Some((id, t)));
        }
    }
    fn remove(&mut self, id: u8) -> bool {
        let Some(k) = self.slots.iter().position(|e| e.is_some_and(|e| e.0 == id)) else { return false };
        self.slots[k] = None;
        self.free.push(k);
        true
    }
    pub fn ids(&self) -> Vec<u8> {
        self.slots.iter().flatten().map(|e| e.0).collect()
    }
    pub fn entries(&self) -> Vec<(u8, SpellTiming)> {
        self.slots.iter().flatten().copied().collect()
    }
    fn is_empty(&self) -> bool {
        self.slots.iter().all(|e| e.is_none())
    }
}

/// P-ATTUNEMODEL: the Spirit's tower models by their projectile's damage, as (which model, the mana last written into it): the base
/// one is 0. `live` is the tower's model now, `weapon` the one its Weapon was made from.
#[derive(Clone, Debug, Default, rrbtd6_snap::Snap)]
struct AttuneModels {
    /// The supports Corvus himself was in the zone of (P-CORVUSLEAVES).
    his: Vec<String>,
    /// P-SPIRITLISTS: the supports of the zones the Spirit itself is in (`his`: those Corvus hands on), and where Corvus stood.
    own: Vec<String>,
    at: Option<[f32; 2]>,
    /// All of Corvus's own supports, those that leave sub-towers out too.
    all: Vec<String>,
    level: u8,
    base: i32,
    live: (u32, i32),
    weapon: (u32, i32),
    /// P-MANAZERO: AddMana was called since the last look at the models, whether or not the mana changed.
    wrote: bool,
    made: u32,
    mana: i32,
    buff: Option<Box<Buff>>,
    /// P-MODELCACHE: the supports on him in the order they came, and the models made so far: (supports, damage), the base one first.
    order: Vec<String>,
    cache: Vec<(Vec<String>, i32)>,
    /// The buff each list of supports gave when first seen (another one on top of it makes another model).
    seen: Vec<(Vec<String>, Box<Buff>)>,
    /// P-HEATMODEL: whose Heat It Up pierce mutator is the oldest and whose the newest on the Spirit.
    heat: Option<(String, String)>,
}

impl AttuneModels {
    /// P-MODELCACHE: the model with the supports `ids` (and the buff `full`), as (its place in `cache`, its damage).
    fn cached(&mut self, ids: &[String], full: &Buff) -> (u32, i32) {
        if self.cache.is_empty() {
            self.cache.push((Vec::new(), 0));
        }
        // HYPOTHESIS P-NOOPMODEL (off): a mutator whose Mutate gives false makes no model, the one it was given goes on (BehaviorMutator.MutateFromCache
        // 58.2 @0x1812703c0), and Silas's FreezeDurationSupport (@0x181067640) gives false where the tower has no freeze, as the Spirit. Recording
        // _toplevel/rt_0698 rt 59 to 180 needs it: out of the Village's zone and back the Spirit has the model of before, with the mana of 59
        // in it. Where Silas's support is alone on him the recordings say otherwise: rt_0130 and deep_corvus14_then_silas19, deep_silas19_then_corvus14,
        // deep_silas15_then_corvus15 (so neither the order of placing nor the level matters): his mana isn't in the base model then, which Homeland
        // Defense's is made from at 893 (his body does 15 to a MOAB at 936, not 23). So alone it counts as a model of its own, beside others as none:
        // no reason for that found in the code. RRBTD6_NOOPMODEL turns it on.
        let noop = env_flag!("RRBTD6_NOOPMODEL") && ids.iter().any(|x| !x.contains("FreezeDuration"));
        let mut key: Vec<String> = ids.iter().filter(|x| !(noop && x.contains("FreezeDuration"))).cloned().collect();
        // VERIFIED-DECOMP P-CACHERANGE: each mutator keeps the models it made (BehaviorMutator.MutateFromCache 58.2 @0x1812703c0), so the
        // same supports give the same model; the sums ours takes a range from (their order, their bases) are no part of it. Recording
        // rt_0020 rt 88: a Skywarden's range alone, then a Village's too, then alone again: the Spirit keeps his body. RRBTD6_NO_CACHERANGE.
        let mut full = full.clone();
        if noop {
            full.freeze_pct = 0.0;
        }
        if !env_flag!("RRBTD6_NO_CACHERANGE") {
            full.range_ops = None;
            full.range_ms.clear();
            full.life_ms.clear();
            (full.range_m, full.range_base, full.range_own_first, full.range_village, full.range_add_first) = Default::default();
        }
        match self.seen.iter().find(|x| x.0 == key) {
            _ if self.heat.is_some() => key.push(format!("{full:?} {:?}", self.heat)),
            Some((_, b)) if **b != full => {
                #[cfg(test)]
                if env_flag!("DBGREBODY") {
                    let (o, n) = (format!("{b:?}"), format!("{full:?}"));
                    let diff: Vec<String> = o.split(", ").zip(n.split(", ")).filter(|(a, b)| a != b).map(|(a, b)| format!("{a} -> {b}")).collect();
                    eprintln!("DBGCACHE {ids:?}: {}", diff.join("; "));
                }
                key.push(format!("{full:?}"))
            }
            Some(_) => {}
            None => self.seen.push((key.clone(), Box::new(full))),
        }
        let mut at = 0;
        for n in 1..=key.len() {
            at = match self.cache.iter().position(|x| x.0[..] == key[..n]) {
                Some(k) => k,
                None => {
                    let d = self.cache[at].1;
                    self.cache.push((key[..n].to_vec(), d));
                    self.cache.len() - 1
                }
            };
        }
        (at as u32, self.cache[at].1)
    }

    /// VERIFIED-DECOMP P-MODELEACH: Mutable.AddMutator (58.2 @0x181275420) and RemoveMutator (@0x181277250) each end in ApplyMutation, so
    /// of several supports that come or go in one frame every list in between makes its model too, with the damage the base one has
    /// then. Recording _toplevel/rt_0020 rt 88: a Village's range goes before its rate, the model of the rate alone is made without
    /// mana; back at 2473 (the rate first) the Spirit hits for 4 by it, not 5. RRBTD6_NO_MODELEACH.
    fn made_between(&mut self) {
        if self.cache.is_empty() {
            return;
        }
        let mut key: Vec<String> = Vec::with_capacity(self.order.len());
        for x in &self.order {
            // (P-NOOPMODEL.)
            if key.contains(x) || x.contains("FreezeDuration") && env_flag!("RRBTD6_NOOPMODEL") {
                continue;
            }
            let d = self.cache.iter().find(|c| c.0 == key).map_or(0, |c| c.1);
            key.push(x.clone());
            if !self.cache.iter().any(|c| c.0 == key) {
                self.cache.push((key.clone(), d));
            }
        }
    }

    fn write(&mut self, mana: i32) {
        self.weapon.1 = mana;
        if self.live.0 == self.weapon.0 {
            self.live.1 = mana;
        }
        if self.weapon.0 == 0 {
            self.base = mana;
        }
    }
}

/// A CorvusManager.
#[derive(Clone, Debug, rrbtd6_snap::Snap)]
pub struct CorvusMgr {
    /// availableMana (0 ..= 800).
    pub mana: i32,
    /// SpiritualWill.framesSinceLastManaGain.
    pub(super) will: i32,
    /// Attunement's multipliers once Attunement.Process activated it.
    pub(super) attune: Option<[f32; 2]>,
    /// P-ATTUNEWAITS: the multipliers last activated, and the mana he had then: in effect from the next change of it on.
    attune_next: Option<[f32; 2]>,
    attune_at: i32,
    /// manaGenerationEquation once Balance.Process set it (its BalanceModel).
    pub(super) balance: Option<[f32; 4]>,
    /// hauntedBloonMana (-1: none).
    pub(super) haunt_mana: i32,
    /// activeContinuousSpells, activeInstantSpells, instantSpellsOnCooldown.
    pub continuous: SpellDict,
    pub instant: SpellDict,
    pub cooldown: SpellDict,
    /// isRecovering, recoveryFramesActive.
    pub recovering: bool,
    pub recovery_frames: i32,
    /// soulBarrierLivesAbsorbed, soulBarrierMaxLivesAbsorbed.
    pub barrier_absorbed: i32,
    pub barrier_max: i32,
    /// spiritAbsorptionState (0 out, 1 on its way to Corvus, 2 absorbed), frameToAbsorbOn.
    pub absorb: u8,
    pub absorb_at: i64,
    /// duplicateSpiritSubTower: Echo's second Spirit (tower id); a cast of Echo waiting for its
    /// Process (DeferCast).
    pub duplicate: Option<u64>,
    /// The mana when it was made (P-ECHOATTUNE).
    pub(super) dup_mana: i32,
    pub(super) echo_due: bool,
    /// queuedEvents: Overload's CancelAllSpellsExceptOverload, on this step.
    pub(super) cancel_at: Option<i64>,
    /// The spells' emittedProjectiles and emittedProjectilesBySpell: (spell, projectile uid, from
    /// Echo's Spirit).
    pub(super) shots: Vec<(u8, u64, bool)>,
    /// The Spirit's body Aggression has grown, and CorvusManager.scale (its size on Echo's).
    pub(super) grown: Option<u64>,
    pub(super) dup_grown: Option<(u64, f32)>,
    /// P-SPIRITREBODY: the Spirit's buffs when last looked at, and the step its body went for a change of them.
    spirit_buff: Option<Box<Buff>>,
    /// P-ATTUNEMODEL.
    att: AttuneModels,
    /// P-SPIRITOWNZONE: Corvus has a support the Spirit's own place isn't in the zone of.
    spirit_out: bool,
    /// The supports only Corvus is in the zone of, as of the last turn (P-LEAVEZONE).
    spirit_lone: Vec<String>,
    body_gone: u64,
    /// P-HEATMODEL: the step a pulse older than the Spirit's body reached him.
    pulse_step: u64,
    /// The Spirit's body (its uid) and the step it was first there after the towers' turns (P-REBODYZONE).
    body_seen: (u64, u64),
}

impl Default for CorvusMgr {
    fn default() -> Self {
        CorvusMgr {
            mana: 0,
            will: 0,
            attune: None,
            attune_next: None,
            attune_at: 0,
            balance: None,
            haunt_mana: -1,
            continuous: SpellDict::default(),
            instant: SpellDict::default(),
            cooldown: SpellDict::default(),
            recovering: false,
            recovery_frames: 0,
            barrier_absorbed: 0,
            barrier_max: 0,
            absorb: 0,
            absorb_at: -1,
            duplicate: None,
            dup_mana: 0,
            echo_due: false,
            cancel_at: None,
            shots: Vec::new(),
            grown: None,
            dup_grown: None,
            spirit_buff: None,
            att: AttuneModels::default(),
            spirit_out: false,
            spirit_lone: Vec::new(),
            body_gone: u64::MAX,
            pulse_step: u64::MAX,
            body_seen: (0, 0),
        }
    }
}

/// The manager's part of a save (CorvusManager.GetSaveMetaData, VERIFIED-DECOMP @0x1812d71d0 /
/// SetSaveMetaData @0x1812dc250): attunement, mana, recovery, the Soul Barrier's lives, the spells' timings
/// and the Spirit's absorption.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CorvusSave {
    pub corvus: u64,
    pub mana: i32,
    pub attune: Option<[f32; 2]>,
    pub recovering: bool,
    pub recovery_frames: i32,
    pub barrier_absorbed: i32,
    pub barrier_max: i32,
    pub continuous: Vec<(u8, SpellTiming)>,
    pub instant: Vec<(u8, SpellTiming)>,
    pub cooldown: Vec<(u8, SpellTiming)>,
    pub absorb: u8,
    /// Steps left until frameToAbsorbOn, and until Overload's CancelAllSpellsExceptOverload.
    pub absorb_in: Option<i64>,
    pub cancel_in: Option<i64>,
}

/// CorvusManager.spellRestrictions (VERIFIED-DECOMP, .ctor @0x1812de260; read by CanSpellBeCast
/// @0x1812d3290): while the first is active the others can't be cast.
const RESTRICTIONS: [(u8, &[u8]); 4] = [
    (spell::TRAMPLE, &[spell::MALEVOLENCE, spell::ANCESTRAL_MIGHT, spell::RECOVERY, spell::ECHO]),
    (spell::MALEVOLENCE, &[spell::EMBER, spell::REPEL, spell::FROSTBOUND, spell::HASTE, spell::ECHO, spell::TRAMPLE, spell::AGGRESSION]),
    (spell::ANCESTRAL_MIGHT, &[spell::EMBER, spell::REPEL, spell::FROSTBOUND, spell::HASTE, spell::ECHO, spell::TRAMPLE, spell::AGGRESSION, spell::MALEVOLENCE]),
    (
        spell::OVERLOAD,
        &[
            spell::AGGRESSION,
            spell::MALEVOLENCE,
            spell::SPEAR,
            spell::STORM,
            spell::ANCESTRAL_MIGHT,
            spell::FROSTBOUND,
            spell::EMBER,
            spell::REPEL,
            spell::HASTE,
            spell::ECHO,
            spell::TRAMPLE,
            spell::VISION,
        ],
    ),
];

/// CorvusSpellTiming's total: (int)(seconds x 60).
fn frames(seconds: f32) -> i32 {
    (seconds * 60.0) as i32
}

impl Game {
    /// The Corvus a tower's mana goes to: itself, or the parent of his Spirit.
    pub(super) fn corvus_id(&self, id: u64) -> u64 {
        self.towers.iter().find(|t| t.id == id).and_then(|t| t.sub.as_ref()).map_or(id, |s| s.parent)
    }

    pub(super) fn corvus_of(&self, id: u64) -> Option<&CorvusMgr> {
        self.corvus.get(&self.corvus_id(id))
    }

    pub(super) fn corvus_mut(&mut self, id: u64) -> &mut CorvusMgr {
        let k = self.corvus_id(id);
        self.corvus.entry(k).or_default()
    }

    /// Corvus `id`'s mana (CorvusManager.availableMana).
    pub fn corvus_mana(&self, id: u64) -> i32 {
        self.corvus_of(id).map_or(0, |c| c.mana)
    }

    /// The first Corvus's mana (compare_recording's).
    #[allow(dead_code)]
    pub(super) fn corvus_first_mana(&self) -> i32 {
        self.corvus.values().next().map_or(0, |c| c.mana)
    }

    /// Attunement's maxDamageMultiplier and the mana, of the Corvus whose tower `id` is.
    pub(super) fn corvus_attuned(&self, id: u64) -> Option<(f32, i32)> {
        if self.corvus.is_empty() {
            return None;
        }
        self.corvus_of(id).and_then(|c| Some((c.attune_now()?[1], c.mana)))
    }

    /// P-SPIRITMODELDMG (with P-ATTUNEMODEL, P-MODELCACHE; CorvusManager.UpdateAttunmentRates VERIFIED-DECOMP 58.2 @0x1812de0d0 writes
    /// Attunement's damage into the body's own model as the mana changes): a body made from a model that has it from less mana
    /// hits with that until the next mana. Recording cov_pairs/cov_pair_201 rt 3079: 307 mana, the Spirit back in a Skywarden's
    /// range since 3045 on the model written at 172, a WhiteRegrow takes 5, not 6. RRBTD6_NO_SPIRITMODELDMG.
    pub(super) fn corvus_model_mana(&self, id: u64, by: u64) -> Option<i32> {
        if self.corvus_is_duplicate(by) && !env_flag!("RRBTD6_NO_ECHOATTUNE") {
            return Some(0);
        }
        if env_flag!("RRBTD6_NO_SPIRITMODELDMG") || env_flag!("RRBTD6_NO_ATTUNEMODEL") || env_flag!("RRBTD6_NO_MODELCACHE") || env_flag!("RRBTD6_NO_SPIRITREBODY") {
            return None;
        }
        let a = &self.corvus_of(id)?.att;
        // (P-MANAZERO: this frame's first hit has already written it.)
        if a.wrote && a.weapon.0 == a.live.0 {
            return None;
        }
        (self.corvus_spirit(self.corvus_id(id)).is_some_and(|s| self.towers[s].id == by) && a.weapon.1 != a.mana).then_some(a.weapon.1)
    }

    /// Whether a spell's attack `name` on tower `t` (Corvus or his Spirit) acts: its spell runs.
    pub(crate) fn corvus_attack_on(&self, t: usize, name: &str) -> bool {
        let Some(c) = self.corvus_of(self.towers[t].id) else { return false };
        if c.continuous.is_empty() && c.instant.is_empty() {
            return false;
        }
        let id = self.corvus_id(self.towers[t].id);
        self.towers.iter().position(|x| x.id == id).and_then(|h| self.tier(h)).is_some_and(|tr| {
            tr.spells.iter().any(|s| s.attack.as_deref() == Some(name) && (c.continuous.has(s.id) || c.instant.has(s.id)))
        })
    }

    /// VERIFIED-DECOMP P-ECHOMIGHT (EchoMutator.Mutate 58.2 @0x1814a3b60, put on Corvus and taken off by AncestralMight.Process
    /// @0x1812edd00 while Echo runs too): the first weapon of Might's attack has half its rate, twice the shots. That weapon's place
    /// among the tower's. No recording yet (scene echo_might). RRBTD6_NO_ECHOMIGHT.
    pub(super) fn corvus_echo_might(&self, t: usize) -> Option<usize> {
        let c = self.corvus.get(&self.towers[t].id)?;
        if !c.instant.has(spell::ECHO) || !c.instant.has(spell::ANCESTRAL_MIGHT) || env_flag!("RRBTD6_NO_ECHOMIGHT") {
            return None;
        }
        let tr = self.tier(t)?;
        let name = tr.spells.iter().find(|s| s.id == spell::ANCESTRAL_MIGHT)?.attack.as_deref()?;
        let k = tr.attacks.iter().position(|a| a.model_name == *name)?;
        Some(tr.attacks[..k].iter().map(|a| a.weapons.len()).sum())
    }

    pub(super) fn corvus_passives(&mut self, t: usize) {
        let Some(cs) = self.tier(t).and_then(|tr| tr.corvus.clone()) else { return };
        let id = self.towers[t].id;
        let on = self.round_active && !self.pending.is_empty();
        // VERIFIED-DECOMP P-WILLSTUN: SpiritualWill.Process (58.2 @0x181301710) does nothing while CorvusManager.IsStunned: Corvus or the
        // Spirit. Recording cov_bosses/cov_boss_vortex_t5 rt 2292: the Vortex's skull stuns them, 589 mana until 4060 (ours 591 at 2341),
        // and the 11 frames already counted go on then (4109). RRBTD6_NO_WILLSTUN.
        let stunned = !env_flag!("RRBTD6_NO_WILLSTUN") && (self.corvus_stunned(t) || self.corvus_spirit(id).is_some_and(|s| self.corvus_stunned(s)));
        let c = self.corvus_mut(id);
        // VERIFIED-DECOMP P-ATTUNEWAITS: CorvusManager.ActivateAttunement (58.2 @0x1812d2520) only keeps the multipliers; UpdateAttunmentRates, which
        // sets the speed and the damage by the mana, comes with the next change of it (AddMana @0x1812d2540 does nothing at 800). Recording
        // exam_open/exam_a_059 rt 152967: level 11 with 800 mana, the Spirit still goes 1.667 a frame at 153591. RRBTD6_NO_ATTUNEWAITS.
        c.attune = c.attune_now();
        if let Some(a) = cs.attune {
            if c.attune_next != Some(a) {
                (c.attune_next, c.attune_at) = (Some(a), c.mana);
            }
            if c.mana == 0 || env_flag!("RRBTD6_NO_ATTUNEWAITS") {
                c.attune = Some(a);
            }
        }
        if let Some(b) = cs.balance {
            c.balance = Some(b);
        }
        if cs.will > 0 && !stunned {
            if on {
                c.will += 1;
            }
            if c.will > 59 {
                c.add_mana(cs.will);
                c.will -= 60;
            }
        }
    }

    /// `v` (a speed or an acceleration) by the Spirit's scaleBonusesToSpeed, one after the other:
    /// Attunement's (CorvusManager.UpdateAttunmentRates, VERIFIED-DECOMP @0x180f9ec60: availableMana /
    /// 800 x (maxSpeedMultiplier - 1) + 1), then Haste's while it runs (Haste.Cast @0x1812fb9a0). Haste's
    /// turning bonus goes in scaleBonusesToTurning (+0xe8): `corvus_turning`.
    pub(super) fn corvus_speed(&self, id: u64, v: f32) -> f32 {
        let Some(c) = self.corvus_of(id) else { return v };
        // VERIFIED-DECOMP P-ECHOATTUNE (UpdateAttunmentRates 58.2 @0x1812de0d0: GetSpiritTower, the original alone; CopyMovementFromOriginal
        // @0x1812d45e0): Echo's Spirit keeps the bonus the original had when it was made, and none of the damage (`corvus_model_mana`).
        // Recording ctl_corvus_echo rt 7009: mana 18 -> 24, its top speed stays 1.67. RRBTD6_NO_ECHOATTUNE.
        let mana = if c.duplicate == Some(id) && !env_flag!("RRBTD6_NO_ECHOATTUNE") { c.dup_mana } else { c.mana };
        let v = match c.attune_now() {
            Some([s, _]) => v * ((mana as f32 / 800.0) * (s - 1.0) + 1.0),
            None => v,
        };
        if !c.instant.has(spell::HASTE) {
            return v;
        }
        let cid = self.corvus_id(id);
        let haste = self.towers.iter().position(|t| t.id == cid).and_then(|t| self.corvus_spell_model(t, spell::HASTE)).map_or(1.0, |m| m.speed);
        v * haste
    }

    /// P-HASTETURN: the Spirit's scaleBonusesToTurning, read by SpiritTowerMovement.GetAccelerationState (58.2 @0x1810c79e0) alone.
    pub(super) fn corvus_turning(&self, id: u64) -> f32 {
        if !self.corvus_of(id).is_some_and(|c| c.instant.has(spell::HASTE)) || env_flag!("RRBTD6_NO_HASTETURN") {
            return 1.0;
        }
        let cid = self.corvus_id(id);
        self.towers.iter().position(|t| t.id == cid).and_then(|t| self.corvus_spell_model(t, spell::HASTE)).map_or(1.0, |m| m.turn)
    }

    /// Whether tower `t` is a Corvus with castable spells.
    pub fn is_corvus(&self, t: usize) -> bool {
        self.towers.get(t).is_some_and(|x| x.sub.is_none()) && self.tier(t).is_some_and(|tr| !tr.spells.is_empty())
    }

    fn corvus_spell_model(&self, t: usize, spell: u8) -> Option<CorvusSpell> {
        self.tier(t)?.spells.iter().find(|s| s.id == spell).cloned()
    }

    /// His Spirit (CorvusManager.GetSpiritTower), not Echo's second one.
    pub(super) fn corvus_spirit(&self, corvus: u64) -> Option<usize> {
        self.towers.iter().position(|t| t.sub.as_ref().is_some_and(|s| s.pet && s.parent == corvus && s.spec.id == "Spirit-Tower"))
    }

    /// The Spirit's model while Aggression runs (Aggression.UpdateDisplayMutators, VERIFIED-DECOMP 58.2 @0x1812ed020: a display mutator on
    /// him and on Echo's second one), in Corvus's skin.
    pub fn spirit_look(&self, tw: &Tower) -> Option<&String> {
        let parent = tw.sub.as_ref().filter(|s| s.spec.id == "Spirit-Tower")?.parent;
        self.corvus.get(&parent).filter(|c| c.continuous.has(spell::AGGRESSION))?;
        let corvus = self.towers.iter().find(|t| t.id == parent)?;
        self.tier_of(corvus)?.spells.iter().find(|s| s.id == spell::AGGRESSION)?.swap.as_ref()
    }

    /// The attack of Ancestral Might, the model it has while Echo runs too, in his skin, and whether both run now (AncestralMight.Process,
    /// VERIFIED-DECOMP 58.2 @0x1812edd00: a mutator on Corvus; EchoMutator.Mutate @0x1814a3b60: another display for that attack).
    pub fn might_hand<'a>(&'a self, tw: &'a Tower) -> Option<(&'a str, &'a String, bool)> {
        let m = self.tier_of(tw)?.spells.iter().find(|s| s.id == spell::ANCESTRAL_MIGHT)?;
        let on = self.corvus.get(&tw.id).is_some_and(|c| c.instant.has(spell::ANCESTRAL_MIGHT) && c.instant.has(spell::ECHO));
        Some((m.attack.as_deref()?, m.swap.as_ref()?, on))
    }

    /// Tower.IsStunned, as CanSpellBeCast, CorvusManager.Process and SpiritTowerMovement.Process ask it.
    pub(super) fn corvus_stunned(&self, t: usize) -> bool {
        let w = &self.towers[t];
        w.redeploying || w.boss_stun > 0.0 || w.map_freeze > 0
    }

    /// Whether Recovery holds this tower's attacks (PauseCorvusAttacks, VERIFIED-DECOMP @0x1812da260:
    /// every Attack of Corvus, none of the Spirit's).
    pub(super) fn corvus_attacks_paused(&self, t: usize) -> bool {
        self.corvus.get(&self.towers[t].id).is_some_and(|c| c.recovering)
    }

    /// Vision (VERIFIED-DECOMP @0x181303cb0, VisionMutator.Mutate @0x1813039f0): every
    /// FilterInvisibleModel off on Corvus and his Spirits while it runs.
    pub(super) fn corvus_vision(&self, t: usize) -> bool {
        !self.corvus.is_empty() && self.corvus_of(self.towers[t].id).is_some_and(|c| c.instant.has(spell::VISION))
    }

    /// P-ECHOFIRSTTURN (Echo.Process 58.2 @0x1812fabe0 makes the tower in Corvus's turn; RootObject.Create @0x181280bb0 puts it at the end of the
    /// process list, which is still being gone through): Echo's Spirit, made after tower `last`, has its first turn in that step.
    pub(super) fn corvus_new_duplicate(&self, last: u64) -> Option<usize> {
        if self.corvus.is_empty() || env_flag!("RRBTD6_NO_ECHOFIRSTTURN") {
            return None;
        }
        self.towers.iter().rposition(|t| t.id > last && self.corvus_is_duplicate(t.id))
    }

    pub(crate) fn corvus_is_duplicate(&self, tower: u64) -> bool {
        self.corvus.values().any(|c| c.duplicate == Some(tower))
    }

    /// Corvus `id` gone (CorvusManager.OnDestroy @0x1812d9950, CorvusSpell.OnDestroy @0x1812f9640): his
    /// spells' projectiles and Echo's Spirit with him.
    pub(super) fn corvus_sold(&mut self, id: u64) {
        if self.corvus.contains_key(&id) {
            self.corvus_drop_duplicate(id);
            self.corvus_clear_shots(id, |_| true);
            self.corvus.remove(&id);
        }
    }

    /// Whether projectile `uid` is a spell's own (it outlives the Spirit's level-up).
    pub(super) fn corvus_shot(&self, uid: u64) -> bool {
        self.corvus.values().any(|c| c.shots.iter().any(|s| s.1 == uid))
    }

    /// CorvusManager.CanSpellBeCast (VERIFIED-DECOMP @0x1812d3290): an active continuous spell can
    /// always be ended; otherwise a round is running, Corvus and the Spirit aren't stunned, an instant
    /// spell isn't on cooldown, the mana covers initialManaCost (Nourishment: any mana), and Echo only
    /// while the Spirit isn't absorbed.
    pub fn corvus_can_cast(&self, t: usize, spell: u8) -> bool {
        if env_flag!("RRBTD6_NO_CORVUSSPELLS") {
            return false;
        }
        let Some(m) = self.corvus_spell_model(t, spell) else { return false };
        let none = CorvusMgr::default();
        let c = self.corvus.get(&self.towers[t].id).unwrap_or(&none);
        if m.continuous && c.continuous.has(spell) {
            return true;
        }
        if !self.rounds_active() || self.corvus_stunned(t) || self.corvus_spirit(self.towers[t].id).is_some_and(|s| self.corvus_stunned(s)) {
            return false;
        }
        if !m.continuous && c.cooldown.has(spell) {
            return false;
        }
        if spell == spell::NOURISHMENT {
            // (Not in Deflation, Clicks and game type 14.)
            if c.mana <= 0 || matches!(self.game_mode(), "Deflation" | "Clicks") {
                return false;
            }
        } else if c.mana < m.cost {
            return false;
        }
        (spell != spell::ECHO || c.absorb == 0) && !RESTRICTIONS.iter().any(|(on, no)| no.contains(&spell) && (c.continuous.has(*on) || c.instant.has(*on)))
    }

    /// CorvusManager.CastSpell (VERIFIED-DECOMP @0x1812d4050), for both kinds: an instant spell is
    /// cast, a continuous one switched on, or off when it is on. While recovering only Recovery
    /// passes. False when nothing happened. Call it between steps, as an ability.
    pub fn corvus_cast(&mut self, t: usize, spell: u8) -> bool {
        if t >= self.towers.len() || !self.corvus_can_cast(t, spell) {
            return false;
        }
        let Some(m) = self.corvus_spell_model(t, spell) else { return false };
        let id = self.towers[t].id;
        if self.corvus_mut(id).recovering && spell != spell::RECOVERY {
            return false;
        }
        if m.continuous {
            self.corvus_toggle(id, &m)
        } else {
            self.corvus_cast_instant(id, &m)
        }
    }

    /// The spellbook of Corvus `t`: every spell he learns, in the game's order.
    pub fn corvus_spells(&self, t: usize) -> Vec<SpellView> {
        if !self.is_corvus(t) {
            return Vec::new();
        }
        let tw = &self.towers[t];
        let Some(all) = self.tower_tiers.get(tw.def).and_then(|x| x.as_ref()).and_then(|x| x.tiers.values().max_by_key(|x| x.spells.len())) else { return Vec::new() };
        let none = CorvusMgr::default();
        let c = self.corvus.get(&tw.id).unwrap_or(&none);
        let own = &self.tier(t).unwrap().spells;
        all.spells
            .iter()
            .map(|top| {
                let have = own.iter().find(|s| s.id == top.id);
                let m = have.unwrap_or(top);
                let castable = have.is_some() && self.corvus_can_cast(t, m.id) && (!c.recovering || m.id == spell::RECOVERY);
                let (state, time) = if have.is_none() {
                    (SpellState::Locked, None)
                } else if let Some(x) = c.continuous.get(m.id) {
                    (SpellState::Active, Some((x.frames, x.total)))
                } else if let Some(x) = c.instant.get(m.id) {
                    // (Trample has no length: it runs until its spirits reach the entrance.)
                    (SpellState::Active, (x.total < 999999999).then_some((x.total - x.frames, x.total)))
                } else if let Some(x) = c.cooldown.get(m.id) {
                    (SpellState::Cooldown, Some((x.total - x.frames, x.total)))
                } else if c.recovering {
                    (SpellState::Recovery, None)
                } else if castable {
                    (SpellState::Ready, None)
                } else if c.mana < m.cost.dmax(1) {
                    (SpellState::NoMana, None)
                } else {
                    (SpellState::Unavailable, None)
                };
                let (left, total) = time.map_or((0.0, 0.0), |(l, t)| (l.dmax(0) as f32 / 60.0, t as f32 / 60.0));
                SpellView { id: m.id, name: m.name.clone(), icon: m.icon.clone(), level: m.level, cost: m.cost, upkeep: m.drain, continuous: m.continuous, state, castable, left, total }
            })
            .collect()
    }

    /// Every Corvus's manager for a save.
    pub(crate) fn corvus_save(&self) -> Vec<CorvusSave> {
        let now = self.steps as i64;
        self.corvus
            .iter()
            .filter(|(id, _)| self.towers.iter().any(|t| t.id == **id))
            .map(|(&corvus, c)| CorvusSave {
                corvus,
                mana: c.mana,
                attune: c.attune,
                recovering: c.recovering,
                recovery_frames: c.recovery_frames,
                barrier_absorbed: c.barrier_absorbed,
                barrier_max: c.barrier_max,
                continuous: c.continuous.entries(),
                instant: c.instant.entries(),
                cooldown: c.cooldown.entries(),
                absorb: c.absorb,
                absorb_in: (c.absorb == 1).then(|| (c.absorb_at - now).dmax(0)),
                cancel_in: c.cancel_at.map(|at| (at - now).dmax(0)),
            })
            .collect()
    }

    /// CorvusManager.SetSaveMetaData: an active instant spell with no duration (Trample) comes back on
    /// a new cooldown.
    pub(crate) fn corvus_load(&mut self, saves: &[CorvusSave]) {
        let now = self.steps as i64;
        for s in saves {
            let Some(t) = self.towers.iter().position(|t| t.id == s.corvus) else { continue };
            let models = self.tier(t).map_or(Vec::new(), |tr| tr.spells.clone());
            let known = |l: &[(u8, SpellTiming)]| {
                let mut d = SpellDict::default();
                for &(id, x) in l.iter().filter(|e| models.iter().any(|m| m.id == e.0)) {
                    d.insert(id, x);
                }
                d
            };
            let c = self.corvus_mut(s.corvus);
            c.mana = s.mana.clamp(0, CORVUS_MANA_MAX);
            c.attune = s.attune;
            c.recovering = s.recovering;
            c.recovery_frames = s.recovery_frames;
            c.barrier_absorbed = s.barrier_absorbed;
            c.barrier_max = s.barrier_max;
            c.continuous = known(&s.continuous);
            c.cooldown = known(&s.cooldown);
            c.instant = SpellDict::default();
            for (id, x) in known(&s.instant).entries() {
                let m = models.iter().find(|m| m.id == id).unwrap();
                if m.duration > 0.0 {
                    c.instant.insert(id, x);
                } else if m.cooldown > 0.0 {
                    c.cooldown.insert(id, SpellTiming { frames: 0, total: frames(m.cooldown) });
                }
            }
            // (Echo running: its Spirit is made again.)
            c.echo_due = c.instant.has(spell::ECHO);
            c.absorb = s.absorb.min(2);
            c.absorb_at = if c.absorb == 1 { now + s.absorb_in.unwrap_or(0).clamp(0, 600) } else { -1 };
            c.cancel_at = s.cancel_in.map(|n| now + n.clamp(0, 600));
        }
    }

    /// CorvusManager.ToggleContinuousSpell (VERIFIED-DECOMP @0x1812dd3b0).
    fn corvus_toggle(&mut self, id: u64, m: &CorvusSpell) -> bool {
        let c = self.corvus_mut(id);
        if c.continuous.remove(m.id) {
            self.corvus_spell_off(id, m);
            return true;
        }
        if c.mana < m.cost {
            return false;
        }
        c.mana -= m.cost;
        let total = frames(m.interval);
        c.continuous.insert(m.id, SpellTiming { frames: total, total });
        self.corvus_spell_on(id, m);
        true
    }

    /// CorvusManager.CastInstantSpell (VERIFIED-DECOMP @0x1812d3c90): the mana, Cast(), then its time
    /// (Trample's is 999999999 frames), or with no duration straight to the cooldown.
    fn corvus_cast_instant(&mut self, id: u64, m: &CorvusSpell) -> bool {
        let c = self.corvus_mut(id);
        if c.instant.has(m.id) || c.cooldown.has(m.id) || c.mana < m.cost {
            return false;
        }
        c.mana -= m.cost;
        self.corvus_spell_on(id, m);
        let c = self.corvus_mut(id);
        if m.id == spell::TRAMPLE {
            c.instant.insert(m.id, SpellTiming { frames: 0, total: 999999999 });
        } else if m.duration > 0.0 {
            c.instant.insert(m.id, SpellTiming { frames: 0, total: frames(m.duration) });
        } else if m.cooldown > 0.0 {
            c.cooldown.insert(m.id, SpellTiming { frames: 0, total: frames(m.cooldown) });
        }
        true
    }

    /// CorvusManager.ExpireInstantSpell (VERIFIED-DECOMP @0x1812d69b0): Expire(), then its cooldown.
    pub(super) fn corvus_expire(&mut self, id: u64, spell: u8) {
        let Some(m) = self.towers.iter().position(|t| t.id == id).and_then(|t| self.corvus_spell_model(t, spell)) else { return };
        if !self.corvus_mut(id).instant.remove(spell) {
            return;
        }
        self.corvus_spell_off(id, &m);
        if m.cooldown > 0.0 {
            self.corvus_mut(id).cooldown.insert(spell, SpellTiming { frames: 0, total: frames(m.cooldown) });
        }
    }

    /// CorvusManager.ToggleAllActiveContinuousSpells (@0x1812dd160).
    fn corvus_end_continuous(&mut self, id: u64) {
        let Some(t) = self.towers.iter().position(|t| t.id == id) else { return };
        for s in self.corvus_mut(id).continuous.ids() {
            if let Some(m) = self.corvus_spell_model(t, s).filter(|_| self.corvus_mut(id).continuous.has(s)) {
                self.corvus_toggle(id, &m);
            }
        }
    }

    /// VERIFIED-DECOMP P-CORVUSRESET: the end of UnityToSimulation.ResetAbilityCooldowns (58.2 @0x1807e32a0; Continue and the sandbox's
    /// button) for every Corvus: AddMana(99999) @0x1812d2540, ResetAllSpells @0x1812db580 (the instant spells expire, no cooldowns, the
    /// continuous spells off). RRBTD6_NO_CORVUSRESET.
    pub(super) fn corvus_reset(&mut self) {
        if env_flag!("RRBTD6_NO_CORVUSRESET") {
            return;
        }
        for t in 0..self.towers.len() {
            if !self.is_corvus(t) {
                continue;
            }
            let id = self.towers[t].id;
            self.corvus_mut(id).add_mana(99999);
            for s in self.corvus_mut(id).instant.ids() {
                self.corvus_expire(id, s);
            }
            for s in self.corvus_mut(id).cooldown.ids() {
                self.corvus_mut(id).cooldown.remove(s);
            }
            self.corvus_end_continuous(id);
        }
    }

    /// CorvusManager.Process (VERIFIED-DECOMP @0x1812da9b0) of every Corvus: before the bloons and
    /// towers, the manager being on the Simulation's own process list since the match began. Only while
    /// a round is running: Recovery, the continuous spells' drains, the instant spells' ends, the
    /// cooldowns (one an instant spell started this frame counts at once).
    pub(super) fn corvus_process(&mut self) {
        if self.corvus.is_empty() {
            return;
        }
        // (GetCorvus: a Corvus sold or gone resets his manager.)
        let towers = &self.towers;
        self.corvus.retain(|id, _| towers.iter().any(|t| t.id == *id));
        let ids: Vec<u64> = self.corvus.keys().copied().collect();
        for id in ids {
            let Some(t) = self.towers.iter().position(|t| t.id == id) else { continue };
            if self.corvus_stunned(t) {
                continue;
            }
            // (queuedEvents, between rounds too.)
            if self.corvus_mut(id).cancel_at.is_some_and(|at| at <= self.steps as i64) {
                self.corvus_mut(id).cancel_at = None;
                self.corvus_cancel_all(id);
            }
            if !self.rounds_active() {
                continue;
            }
            self.corvus_absorb_step(id);
            if self.corvus_mut(id).recovering {
                self.corvus_mut(id).recovery_frames += 1;
                self.corvus_recover(id);
            }
            for s in self.corvus_mut(id).continuous.ids() {
                let Some(x) = self.corvus_mut(id).continuous.get_mut(s) else { continue };
                x.frames -= 1;
                if x.frames < 1 {
                    x.frames = x.total;
                    self.corvus_drain(id, t, s);
                }
            }
            for s in self.corvus_mut(id).instant.ids() {
                let Some(x) = self.corvus_mut(id).instant.get_mut(s) else { continue };
                x.frames += 1;
                if x.frames >= x.total {
                    self.corvus_expire(id, s);
                }
            }
            for s in self.corvus_mut(id).cooldown.ids() {
                self.corvus_mut(id).cool(s);
            }
            // (The Spirit absorbed stays on Corvus.)
            if self.corvus_mut(id).absorb == 2 {
                self.corvus_put_spirit(id, self.towers[t].pos);
            }
        }
    }

    /// The spells' own Process, in Corvus's turn: Echo's deferred cast (@0x1812fabe0), Aggression on a
    /// new Spirit body (CorvusContinuousSpell.Process @0x1812f7be0: ToggleOff, ToggleOn) and Trample
    /// (@0x181302900).
    pub(super) fn corvus_spell_turn(&mut self, t: usize) {
        let id = self.towers[t].id;
        if !self.corvus.contains_key(&id) {
            return;
        }
        if !env_flag!("RRBTD6_REBODYTURN") {
            self.corvus_rebody(id);
        }
        if std::mem::take(&mut self.corvus_mut(id).echo_due) && self.corvus_mut(id).instant.has(spell::ECHO) {
            self.corvus_duplicate(id);
        }
        if self.corvus_mut(id).continuous.has(spell::AGGRESSION) {
            if let Some(m) = self.corvus_spell_model(t, spell::AGGRESSION).filter(|m| m.reapply) {
                let body = self.corvus_spirit(id).and_then(|s| self.corvus_body(self.towers[s].id));
                if body.is_some() && body != self.corvus_mut(id).grown {
                    self.corvus_shrink(id, &m);
                    self.corvus_grow(id, &m);
                }
            }
        }
        if self.corvus_mut(id).instant.has(spell::TRAMPLE) {
            self.corvus_trample_step(id, t);
        }
    }

    /// P-ATTUNEMODEL (CorvusManager.UpdateAttunmentRates VERIFIED-DECOMP 58.2 @0x1812de0d0, called by ManaChanged; the rest from
    /// recordings): Attunement writes its damage into the active projectile's own model, which is the one of the tower model
    /// its Weapon was made from. A changed buff mutates the Spirit's model anew from the base one, and the Weapon (with it the body,
    /// P-SPIRITREBODY) is made again only if its damage is another then. So a range buff leaves the body until the next mana
    /// (it writes the old model's damage, not the new one's) or takes it at once when the base model never got the damage. Recordings
    /// _toplevel/rt_0269 (level 14, Skywarden's +3 range): on at 221, the body goes at 240 with the next mana; off at 262, it goes at
    /// once. Explains P-SPIRITOWNZONE's cases too. RRBTD6_NO_ATTUNEMODEL.
    ///
    /// P-MODELCACHE (VERIFIED-DECOMP Mutable.ApplyMutation 58.2 @0x1812758b0: each mutator in turn, BehaviorMutator.MutateFromCache):
    /// a buff that comes back gives the model it made before, with the damage it had then, not a new one from the base model.
    /// Recordings cov_pairs/cov_pair_011 (level 20: a Skywarden's +3 on from the start, off at 21, the first mana at 60 takes the
    /// body, on again at 64: the body goes) and 201 (368, 375). A support he only leaves the zone of goes to the end of his list,
    /// so with others there the model is another one (hr_corvus_l15_team1 rt 329 / 350), alone it is the same (cov_pair_184: the
    /// Village's from rt 7, the body stays at 60). RRBTD6_NO_MODELCACHE.
    ///
    /// P-SPIRITREBODY (VERIFIED-DECOMP HasSpellcastProjectile.OnDestroy 58.2 @0x180f9f560: activeProjectile.Destroy): a
    /// buff coming or going makes the Spirit's weapon again, and its body goes with the old one; the weapon throws the
    /// next when its cooldown is up, not before the next frame. Recordings update58/hr_corvus_l15_team1 rt 1076 (into
    /// the Sun God's range: body destroyed, new one a frame later), 1122 (out: the next at 1137, 60 after the last).
    /// RRBTD6_NO_SPIRITREBODY.
    fn corvus_rebody(&mut self, id: u64) {
        if env_flag!("RRBTD6_NO_SPIRITREBODY") {
            return;
        }
        let Some(s) = self.corvus_spirit(id) else { return };
        let Some(mut now) = self.buffs.get(s).cloned() else { return };
        let models = !env_flag!("RRBTD6_NO_ATTUNEMODEL");
        let plain = now == Default::default();
        let full = now.clone();
        // P-REBODYRANGE (recording rt_0605, ATR lines: the Spirit's range 50 -> 53 at rt 336 and back at 379 as he flies
        // through a Skywarden's +3 range, his body 1461 staying): a range buff changes the Attack's model, not its
        // Weapon's, so the Weapon is kept (Attack.UpdatedModel 58.2 @0x1810da040). RRBTD6_NO_REBODYRANGE.
        if !env_flag!("RRBTD6_NO_REBODYRANGE") {
            (now.range_mult, now.range_add) = (0.0, 0.0);
            // (P-RANGEPLUS's list of the same supports with them: cov_pair_011 rt 21, 109 rt 311, rt_0248, rt_0442 rt 13, rt_0605.)
            now.range_ops = None;
            (now.range_life_mult, now.range_life_add) = (0.0, 0.0);
            // (P-RANGESUM / P-LIFESUM: the same supports one by one.)
            now.range_ms.clear();
            now.life_ms.clear();
            (now.zone_life_mult, now.zone_life_add) = (0.0, 0.0);
        }
        // P-REBODYRATE: nor does what changes only its rate or the cash (recordings rt_0020 rt 48: Jungle Drums' 0.85, the body
        // stays until the mana at 60; rt_0248 rt 395: Monkeyopolis's cash, no Attunement yet, it stays). RRBTD6_NO_REBODYRATE.
        if !env_flag!("RRBTD6_NO_REBODYRATE") {
            let d = Buff::default();
            (now.rate_mult, now.ability_cd_mult, now.move_speed) = (d.rate_mult, d.ability_cd_mult, d.move_speed);
            (now.cash_mult, now.cash_add, now.cash_bonus, now.town_mult, now.town_add, now.town_parts) = (d.cash_mult, d.cash_add, d.cash_bonus, d.town_mult, d.town_add, d.town_parts);
            (now.income_mult, now.income_n, now.te_cash, now.te_icons) = (d.income_mult, d.income_n, d.te_cash, d.te_icons);
        }
        // HYPOTHESIS P-SPIRITOWNZONE: a support Corvus has reaches the Spirit wherever he is (AddMutatorIncludeSubTowers), yet once
        // Corvus has mana (rt 350) and Attunement (level 11, UpdateAttunmentRates makes the Spirit's model anew by it) the Spirit's leaving its zone still costs him his body, the
        // buff staying on. Recordings update58/hr_corvus_l15_team1 rt 350, l20_team1 349, l20_team2 350 (outside since 329 / 343 /
        // 341, the body goes with the first mana), l15_team2 356 (as he leaves); never at levels 5 and 10 (l10_team1 333,
        // l10_team2 372, l5_team2 344). RRBTD6_NO_SPIRITOWNZONE.
        // VERIFIED-DECOMP P-SPIRITLISTS (Support.AddMutator 58.2 @0x1810cf5d0 and RemoveMutator @0x1810d0120 go to the tower and each child, Tower.RemoveMutatorIncludeSubTowers @0x180d12f60, one support at a time; the four rules named here made one): the Spirit's list has each support once for its own zones and
        // once more by way of Corvus (Tower.AddMutatorIncludeSubTowers 58.2 @0x180d08150), but for those that leave sub-towers out (Skywarden's
        // range). Whichever of the two leaves a zone takes the first one of that id off (Mutable.RemoveMutator @0x181277250), and the model is
        // made from the first of each id. TM lines (Mutable.mutators): x_hero_corvus rt 1 to 525, hr_corvus_l15_team1 and _team2 328 / 372,
        // cov_pair_184 rt 2 to 214, rt_0020 rt 54 (a Skywarden's goes though Corvus keeps it). And the Spirit has another root model once
        // Spirit Walk has moved Corvus (cov_late_r188 rt 413, 13 -> 14, its body going with the mana of 420): a copy of the one it
        // had, so the models made from that are made anew. HYPOTHESIS: only where the walk changes Corvus's own supports too (cov_late_r188 takes him into
        // a Skywarden's range; alone on the map, bad/corvus_l20_bad rt 413, the body stays). RRBTD6_NO_SPIRITLISTS: P-SPIRITOWNZONE, P-SPIRITPLAINZONE, P-LEAVEEACH, P-CORVUSLEAVES.
        let lists = models && !env_flag!("RRBTD6_NO_MODELCACHE") && !env_flag!("RRBTD6_NO_SPIRITLISTS");
        let out = !lists && !env_flag!("RRBTD6_NO_SPIRITOWNZONE") && (models || self.corvus_mut(id).mana > 0 && self.corvus_attuned(id).is_some()) && self.towers.iter().position(|o| o.id == id).is_some_and(|c| {
            let ids = |g: &Self, t: usize| g.supports_at_ex(g.towers[t].def, g.towers[t].pos, Some(t), false).into_iter().map(|x| x.0.id).collect::<Vec<_>>();
            let (his, own) = (ids(self, c), ids(self, s));
            his.iter().any(|x| !own.contains(x))
        });
        let mut left = out && !std::mem::replace(&mut self.corvus_mut(id).spirit_out, out);
        let cached = models && !env_flag!("RRBTD6_NO_MODELCACHE");
        let (mut on, mut lone, mut his) = (Vec::new(), Vec::new(), Vec::new());
        // P-SPIRITPLAINZONE (VERIFIED-DECOMP, as P-SPIRITLISTS): a support only Corvus is in the zone of counts too while nothing is on the Spirit.
        // Recording cov_late/cov_late_r188: Spirit Walk takes Corvus into a Skywarden's range at rt 413, the Spirit, outside, loses
        // its body with the next mana at 420; 600 to 951 then follow from the same models. RRBTD6_NO_SPIRITPLAINZONE.
        let (mut own_now, mut all) = (Vec::new(), Vec::new());
        let mut shown = [(false, ""); 2];
        if let Some(c) = self.towers.iter().position(|o| o.id == id).filter(|_| lists) {
            own_now = self.supports_at_ex(self.towers[s].def, self.towers[s].pos, Some(s), false).into_iter().map(|x| x.0.id).collect::<Vec<_>>();
            let of_his = self.supports_at_for(self.towers[c].def, self.towers[c].pos, Some(c), false, Some(s));
            all = of_his.iter().map(|x| x.0.id.to_string()).collect::<Vec<String>>();
            his = of_his.into_iter().filter(|x| !x.0.not_subs).map(|x| x.0.id).collect();
            own_now.dedup();
            his.dedup();
            // (Not Might's: AncestralMight.Process 58.2 @0x1812edd00 puts its look on Corvus, and only while Echo runs too; ctl_corvus_might.)
            // VERIFIED-DECOMP P-SPELLDISPLAY (Aggression.UpdateDisplayMutators 58.2 @0x1812ed020): the spell's look is a
            // mutator on the Spirit, so another model of his. Recording ctl_corvus_mana_a, TM lines: on at rt 1500, the body goes with the
            // next mana (1533); off at 1590, back to the older model, it goes at once. RRBTD6_NO_SPELLDISPLAY.
            if !env_flag!("RRBTD6_NO_SPELLDISPLAY") {
                let c = &self.corvus[&id];
                shown = [(c.continuous.has(spell::AGGRESSION), "AggressionDisplay"), (false, "")];
                own_now.extend(shown.iter().filter(|x| x.0).map(|x| x.1.into()));
            }
        } else if cached && (!plain || out && !env_flag!("RRBTD6_NO_SPIRITPLAINZONE")) {
            if let Some(c) = self.towers.iter().position(|o| o.id == id) {
                let ids = |g: &Self, t: usize| g.supports_at_ex(g.towers[t].def, g.towers[t].pos, Some(t), false).into_iter().map(|x| x.0.id.to_string()).collect::<Vec<_>>();
                on = ids(self, s);
                lone = ids(self, c);
                his = lone.clone();
                lone.retain(|x| !on.contains(x));
                on.extend(lone.iter().cloned());
                on.dedup();
            }
        }
        // VERIFIED-DECOMP P-LEAVEZONE (as P-SPIRITLISTS): he leaves each zone for itself, whatever else only Corvus has. Recording rt_0698 rt 60: Silas's
        // freeze support is Corvus's alone from the start, the Spirit flies out of a Village's zone, its body goes with the first
        // mana. RRBTD6_NO_LEAVEZONE.
        let mut left_ones = lone.clone();
        let before = std::mem::replace(&mut self.corvus_mut(id).spirit_lone, lone.clone());
        let entered: Vec<String> = before.iter().filter(|x| cached && !lone.contains(x) && his.contains(x) && env_flag!("RRBTD6_ENTERZONE")).cloned().collect();
        if cached && !env_flag!("RRBTD6_NO_LEAVEZONE") {
            left_ones.retain(|x| !before.contains(x));
            left = !left_ones.is_empty();
        }
        // VERIFIED-DECOMP P-CTAMODELEND (CallToArms.Process 58.2 @0x18114d720 ends it once, the model follows the one mutator list): Call to Arms goes from the model list with its buff (P-CTAEND), not a frame before. Recording
        // rt_0130 rt 2092: used at 891, the Spirit's body 9337 goes at 2092 as its pierce falls from 12 to 6. RRBTD6_NO_CTAMODELEND.
        if cached && full.cta_x != 1.0 && !env_flag!("RRBTD6_NO_CTAMODELEND") {
            let had = &self.corvus[&id].att.order;
            for (sp, f, _) in self.towers.iter().flat_map(|o| &o.temp_supports) {
                if sp.kind == "cta" && *f > -2.0 && had.iter().any(|x| **x == *sp.id) && !on.iter().any(|x| **x == *sp.id) {
                    on.push(sp.id.to_string());
                    // (P-SPIRITLISTS: in both lists it was in.)
                    let a = &self.corvus[&id].att;
                    if lists && a.his.contains(&sp.id) && !his.contains(&sp.id) {
                        his.push(sp.id.clone());
                    }
                    if lists && a.own.contains(&sp.id) && !own_now.contains(&sp.id) {
                        own_now.push(sp.id.clone());
                    }
                }
            }
        }
        // VERIFIED-DECOMP P-SPIRITCOPYLIST (CreateTower 58.2 @0x180e1f3d0, as P-SUBCOPYRANGE): the new Spirit is given Corvus's mutators of then, one after
        // the other in his list's order, each by the list's own Add. TM lines: cov_pair_184 rt 1 (Corvus [Rate, Range], the Spirit
        // [Range, Rate]), rt_0698 rt 1 ([DamageType, Visibility, silasFreezeDuration, Range, Ddt, Rate] of [Rate, DamageType,
        // silasFreezeDuration, Ddt, Visibility, Range]). VERIFIED-RECORDING: Silas's freeze support comes after that (its place in both
        // lists). Only the supports of towers older than Corvus are on him by then. RRBTD6_NO_SPIRITCOPYLIST.
        let mut copied: Vec<String> = Vec::new();
        if lists && !his.is_empty() && !env_flag!("RRBTD6_NO_SPIRITCOPYLIST") && self.towers[s].placed_step + 4 > self.steps as u64 && self.corvus[&id].att.order.is_empty() {
            let c = self.towers.iter().position(|o| o.id == id).unwrap_or(0);
            let there = |x: &String| !x.contains("FreezeDuration") && (0..c).any(|t| self.tier(t).is_some_and(|tr| tr.supports.iter().any(|sp| *sp.id == **x)));
            let mut list: Vec<String> = Vec::new();
            for x in his.iter().filter(|x| there(x)) {
                list.insert(support_slot(&list, x), x.clone());
            }
            for x in list {
                copied.insert(support_slot(&copied, &x), x);
            }
        }
        // VERIFIED-DECOMP P-HEATMODEL: Heat It Up's mutator is its projectile model's own object (PierceUpTowersModel.get_Mutator 58.2 @0x181542d50,
        // HeatItUpDamageBuffModel.get_Mutator @0x181536b40), each with its own models (BehaviorMutator.MutateFromCache @0x1812703c0), and the
        // list's Add (@0x1825c0700) puts a new pierce one ahead of those there. So a pulse on a Spirit who still has Fire Storm's makes another
        // model, without the mana written since: his body goes (DestroyProjectileIfModelChanged.Process @0x180fdde40), a body newer than
        // the pulse in that very frame. Recording _toplevel/rt_0232 rt 4963 (pulse 37732, body 37754); its repeat with TM lines rt 4987
        // (pulse 37498, body 36902, a frame later). RRBTD6_NO_HEATMODEL.
        // (Only while the buff itself is on: `waves` keeps an ended one a frame longer. Recording _toplevel/rt_0408 rt 1671: Fire Storm ends, the
        // body of 1672 is made from the plain model and stays at the mana of 1694.)
        let heat = if env_flag!("RRBTD6_NO_HEATMODEL") || !self.towers[s].timed_muts.iter().any(|m| m.1 == "pierce") { None } else {
            let mut w = self.towers[s].waves.iter().filter(|w| w.0 == "HeatItUp:Pierce").map(|w| &w.1);
            w.next().map(|a| (a.clone(), w.last().unwrap_or(a).clone()))
        };
        let old = self.corvus_mut(id).spirit_buff.replace(Box::new(now.clone()));
        #[cfg(test)]
        if env_flag!("DBGREBODY") && old.as_ref().is_some_and(|o| **o != now) {
            let (o, n) = (format!("{:?}", old.as_ref().unwrap()), format!("{now:?}"));
            let diff: Vec<String> = o.split(", ").zip(n.split(", ")).filter(|(a, b)| a != b).map(|(a, b)| format!("{a} -> {b}")).collect();
            eprintln!("DBGREBODY rt {} at {:?}: {}", self.round_clock, self.towers[s].pos, diff.join("; "));
        }
        if models {
            let early = self.towers[s].placed_step + 4 > self.steps as u64;
            let level = self.towers.iter().find(|o| o.id == id).map_or(0, |o| o.tiers[0]);
            let body = self.corvus_body(self.towers[s].id);
            let (attuned, mana) = (self.corvus_attuned(id).is_some(), self.corvus_mut(id).mana);
            let weapon = old.as_ref().is_some_and(|o| **o != now);
            #[cfg(test)]
            let now_rc = self.round_clock;
            let corvus_pos = self.towers.iter().find(|o| o.id == id).map_or([0.0; 2], |o| o.pos);
            let a = &mut self.corvus_mut(id).att;
            let changed = a.buff.replace(Box::new(full.clone())).is_none_or(|o| *o != full) || left;
            let changed = a.heat != heat || changed;
            a.heat = heat;
            let mut gone = false;
            let had = a.order.clone();
            let spot = corvus_pos;
            let other = std::mem::replace(&mut a.all, all.clone()) != all;
            // (P-SPELLDISPLAY: CorvusManager.ToggleContinuousSpell 58.2 @0x1812dd3b0 takes the mana first, then the spell goes on, so the cost is
            // written into the model the new one is made from.)
            if shown.iter().any(|x| !x.1.is_empty() && x.0 != a.own.iter().any(|o| **o == *x.1)) && attuned && body.is_some() && a.mana != mana && (a.weapon.0 as usize) < a.cache.len() {
                a.cache[a.weapon.0 as usize].1 = mana;
                a.weapon.1 = mana;
                a.live.1 = a.cache[a.live.0 as usize].1;
                a.mana = mana;
            }
            let moved = lists && a.at.replace(spot).is_some_and(|p| p != spot) && other && !early && a.level == level;
            if lists {
                let each = !env_flag!("RRBTD6_NO_MODELEACH");
                if a.order.is_empty() && !copied.is_empty() {
                    a.his = copied.clone();
                    a.order = std::mem::take(&mut copied);
                }
                let came: Vec<String> = his.iter().filter(|x| !a.his.contains(x)).chain(own_now.iter().filter(|x| !a.own.contains(x))).cloned().collect();
                for x in came {
                    a.order.insert(support_slot(&a.order, &x), x);
                    if each {
                        a.made_between();
                    }
                }
                let went: Vec<String> = a.his.iter().filter(|x| !his.contains(x)).chain(a.own.iter().filter(|x| !own_now.contains(x))).cloned().collect();
                for x in went {
                    if let Some(k) = a.order.iter().position(|y| *y == x) {
                        a.order.remove(k);
                        if each {
                            a.made_between();
                        }
                    }
                }
                a.own = own_now.clone();
                on = a.order.clone();
            }
            a.order.retain(|x| on.contains(x));
            // P-MODELORDER (VERIFIED-DECOMP): Mutable.mutators is a SortedListLite, whose Add (58.2 @0x1825c0700, `mutator_slot`) puts
            // one of equal priority at len / 2, and the models are made in that order. Recording cov_pairs/cov_pair_011 rt 215: a
            // Village's buffs go ahead of the Skywarden's range, so the model starts from the base one again and the body goes.
            // RRBTD6_NO_MODELORDER: at the end.
            let mid = !env_flag!("RRBTD6_NO_MODELORDER");
            // P-LEAVEEACH (VERIFIED-DECOMP, as P-SPIRITLISTS: Mutable.RemoveMutator 58.2 @0x181277250 applies the rest anew each time): each support of the zone he leaves goes and comes back from Corvus on its own, so several
            // of them end in another order, another model. Recordings update58/hr_corvus_l15_team2 rt 356 (a Sun Temple's six: the
            // body goes as he leaves) and hr_corvus_l20_team1 rt 350 (with the first mana). RRBTD6_NO_LEAVEEACH: all at once.
            if mid && left && env_flag!("RRBTD6_NO_LEAVEEACH") {
                a.order.retain(|x| !left_ones.contains(x));
            } else if mid && left {
                for x in &left_ones {
                    if let Some(k) = a.order.iter().position(|y| y == x) {
                        a.order.remove(k);
                        let at = a.order.len() / 2;
                        a.order.insert(at, x.clone());
                    }
                }
            }
            // P-CORVUSLEAVES (VERIFIED-DECOMP, as P-LEAVEEACH the other way round): the supports Corvus leaves the zone of come off
            // the Spirit too and back on from the zone it is still in. Recording x_hero_corvus rt 413: Spirit Walk takes him from
            // a 5-0-0 Super Monkey, the Spirit stays inside, its body goes at once. RRBTD6_NO_CORVUSLEAVES.
            if mid && !lists && !env_flag!("RRBTD6_NO_CORVUSLEAVES") {
                for x in a.his.iter().filter(|x| !his.contains(x) && on.contains(x)) {
                    if let Some(k) = a.order.iter().position(|y| y == x) {
                        a.order.remove(k);
                        let at = a.order.len() / 2;
                        a.order.insert(at, x.clone());
                    }
                }
            }
            // VERIFIED-RECORDING P-ENTERZONE: and the other way round, a zone he flies into puts its supports on him anew. Recording
            // rt_0698 rt 102: 47.2 from the Village (range 48) he left before, his body goes. Not found in the code, so OFF by default; on with RRBTD6_ENTERZONE=1.
            if mid {
                for x in entered.iter().filter(|x| on.contains(x)) {
                    if let Some(k) = a.order.iter().position(|y| y == x) {
                        a.order.remove(k);
                        let at = a.order.len() / 2;
                        a.order.insert(at, x.clone());
                    }
                }
            }
            a.his = his.clone();
            for x in &on {
                if !a.order.contains(x) {
                    let at = if mid { a.order.len() / 2 } else { a.order.len() };
                    a.order.insert(at, x.clone());
                }
            }
            if left && !mid {
                let (stay, went): (Vec<String>, Vec<String>) = std::mem::take(&mut a.order).into_iter().partition(|x| !lone.contains(x));
                a.order = stay.into_iter().chain(went).collect();
            }
            let mut order = a.order.clone();
            if lists {
                let mut k = 0;
                while k < order.len() {
                    if order[..k].contains(&order[k]) { order.remove(k); } else { k += 1; }
                }
            }
            if moved && !a.cache.is_empty() {
                // (The old model the Weapon was made from stays, by no list of supports.)
                a.cache = vec![(Vec::new(), a.cache[0].1), (vec!["(before the walk)".into()], a.weapon.1)];
                a.seen.clear();
                a.weapon.0 = 1;
            }
            let changed = changed || moved;
            if cached {
                if early || a.level != level {
                    *a = AttuneModels { level, buff: a.buff.take(), order: a.order.clone(), his: his.clone(), own: own_now.clone(), at: a.at, all, heat: a.heat.take(), ..Default::default() };
                    a.live = a.cached(&order, &full);
                    a.weapon = a.live;
                } else {
                    if changed || had != order {
                        a.live = a.cached(&order, &full);
                        gone = weapon || (attuned && a.live.1 != a.weapon.1);
                    }
                    if attuned && !gone && body.is_some() && (a.mana != mana || a.wrote) {
                        // (UpdateAttunmentRates 58.2 @0x1812de0d0 writes into the active body's own model; rt_0698 would need P-NOOPMODEL with it.)
                        let w = a.weapon.0 as usize;
                        a.cache[w].1 = mana;
                        a.weapon.1 = a.cache[a.weapon.0 as usize].1;
                        a.live.1 = a.cache[a.live.0 as usize].1;
                        gone = a.live.1 != a.weapon.1;
                    }
                    if gone {
                        a.weapon = a.live;
                    }
                }
            } else if early || a.level != level {
                *a = AttuneModels { level, buff: a.buff.take(), made: a.made + 1, live: if plain { (0, 0) } else { (a.made + 1, 0) }, ..Default::default() };
                a.weapon = a.live;
            } else {
                if changed {
                    a.made += 1;
                    a.live = if plain { (0, a.base) } else { (a.made, a.base) };
                    gone = weapon || (attuned && a.live.1 != a.weapon.1);
                }
                if attuned && !gone && body.is_some() && a.mana != mana {
                    a.write(mana);
                    gone = a.live.1 != a.weapon.1;
                }
                if gone {
                    a.weapon = a.live;
                }
            }
            #[cfg(test)]
            if env_flag!("DBGREBODY") && (changed || a.mana != mana || gone) {
                eprintln!("DBGMODELS on {on:?} lone {lone:?} order {order:?} cache {:?}", a.cache.iter().map(|x| (x.0.len(), x.1)).collect::<Vec<_>>());
                eprintln!("DBGATT rt {} level {} base {} live {:?} weapon {:?} mana {} -> {mana} changed {changed} left {left} weapon {weapon} early {early} body {body:?} gone {gone}", now_rc, a.level, a.base, a.live, a.weapon, a.mana);
            }
            a.mana = mana;
            a.wrote = false;
            if let Some(u) = body.filter(|_| gone) {
                self.projectiles.retain(End::Removed, |p| p.uid != u);
                self.corvus_mut(id).body_gone = self.steps as u64;
            }
            return;
        }
        // (Not in its first frames: what is on him from the start comes a frame late here. Recording
        // gaps_boss/blastapopoulos_corvus_l20 rt 3, the boss's -8% range.)
        if old.is_none_or(|o| *o == now && !left) || self.towers[s].placed_step + 4 > self.steps as u64 {
            return;
        }
        if let Some(u) = self.corvus_body(self.towers[s].id) {
            self.projectiles.retain(End::Removed, |p| p.uid != u);
            self.corvus_mut(id).body_gone = self.steps as u64;
        }
    }

    /// P-HEATMODEL: the pulse `uid` reaches `tower`.
    pub(super) fn corvus_pulse(&mut self, tower: u64, uid: u64) {
        let id = self.corvus_id(tower);
        if id != tower && self.corvus.contains_key(&id) && self.corvus_body(tower).is_some_and(|b| b > uid) && !env_flag!("RRBTD6_NO_HEATMODEL") {
            self.corvus_mut(id).pulse_step = self.steps as u64;
        }
    }

    /// (And once it is on him.)
    pub(super) fn corvus_pulsed(&mut self) {
        let step = self.steps as u64;
        for id in self.corvus.iter().filter(|c| c.1.pulse_step == step).map(|c| *c.0).collect::<Vec<_>>() {
            self.corvus_rebody(id);
        }
    }

    /// The Spirit `tower`'s body went this frame: its LimitProjectile still counts it.
    pub(super) fn corvus_body_gone(&self, tower: u64) -> bool {
        let id = self.corvus_id(tower);
        id != tower && self.corvus.get(&id).is_some_and(|c| c.body_gone == self.steps as u64)
    }

    /// HYPOTHESIS P-REBODYTURN: DestroyProjectileIfModelChanged.Process (58.2 @0x180fdde40) looks at the weapon's model in the
    /// body's own turn, after the towers' it is newer than, so a zone the Spirit flies out of in its turn costs it the body in that very
    /// frame. Recording _toplevel/rt_0232 rt 4963: body 37754 goes then, not at 4964.
    /// Off by default: wrong in rt_0150 (body 20025 goes a frame later than this), rt_0276, rt_0424. RRBTD6_REBODYTURN=1.
    pub(super) fn corvus_rebody_turn(&mut self) {
        if self.corvus.is_empty() || !env_flag!("RRBTD6_REBODYTURN") {
            return;
        }
        for id in self.corvus.keys().copied().collect::<Vec<_>>() {
            if self.towers.iter().any(|t| t.id == id) {
                self.corvus_rebody(id);
            }
        }
    }

    /// VERIFIED-DECOMP P-REBODYZONE: an ability's zone is an object of its own, made at the cast (ActivateTowerSupportZone.Activate
    /// 58.2 @0x181145400; Deactivate @0x181145c30 destroys it), so newer than the Spirit: it sees him cross its edge in that very step,
    /// a tower's own zone, older than he is, in the next. A body made after the zone looks at its model after it
    /// (DestroyProjectileIfModelChanged.Process @0x180fdde40) and goes in that step; an older body a step later. Recordings
    /// _toplevel/rt_0332: Thunder Charge of 2393 (the hits' immunities), the bodies made at 2453 to 2738 go at 2557, 2598, 2631,
    /// 2704 and 2745, his range a frame after each; that of 2393 with the range, at 2440. update58/rt_0044 rt 897. RRBTD6_NO_REBODYZONE.
    pub(super) fn corvus_rebody_zone(&mut self) {
        if self.corvus.is_empty() || env_flag!("RRBTD6_NO_REBODYZONE") {
            return;
        }
        let step = self.steps as u64;
        let bypass = |x: &(crate::data::Support, f32, u64)| x.0.kind == "immune" && !x.0.instant && x.0.id.starts_with("ThunderAbilityDamage");
        let cast = self.towers.iter().flat_map(|w| w.temp_supports.iter()).filter(|x| bypass(x) && x.1 > 0.0).map(|x| x.2).max();
        for id in self.corvus.keys().copied().collect::<Vec<_>>() {
            let Some(s) = self.corvus_spirit(id) else { continue };
            let tower = self.towers[s].id;
            let Some(uid) = self.corvus_body(tower) else { continue };
            let c = self.corvus_mut(id);
            if c.body_seen.0 != uid {
                c.body_seen = (uid, step);
            }
            let made = c.body_seen.1;
            // P-REBODYZONEEND: as it runs out the Skywarden's own turn, before the Spirit's and any body's, takes the zone's mutators
            // off (ActivateTowerSupportZone.Process @0x181145d80, Deactivate). Recording update58/rt_0044 rt 1106: cast at 564, 540
            // frames, the body of 1100 goes a frame before ours. RRBTD6_NO_REBODYZONEEND.
            let over = cast.is_none() && !env_flag!("RRBTD6_NO_REBODYZONEEND");
            if made == step || !over && cast.is_none_or(|at| made <= at) {
                continue;
            }
            let had = self.buffs.get(s).is_some_and(|b| b.bypass != 0);
            let has = self.supports_at_ex(self.towers[s].def, self.towers[s].pos, Some(s), false).iter().any(|x| x.0.id.starts_with("ThunderAbilityDamage"));
            if had != has {
                self.projectiles.retain(End::Removed, |p| p.uid != uid);
                self.corvus_mut(id).body_gone = step;
            }
        }
    }

    /// The Spirit `tower`'s body (HasSpellcastProjectile.activeProjectile), the newest one.
    fn corvus_body(&self, tower: u64) -> Option<u64> {
        self.projectiles.iter().filter(|p| p.emitted_by == tower && &*p.spec.pid == "MainProjectile").map(|p| p.uid).max()
    }

    /// Aggression.ToggleOn (VERIFIED-DECOMP @0x1812ecbe0): the body's radius x sizeMultiplier, its
    /// ClearHitBloons interval shorter by (int)(frames x (1 - rehitCooldownMultiplier)); Echo's body the
    /// same (ScaleDuplicateSize @0x1812dc020, ScaleDuplicateRehitCooldown @0x1812dbf00).
    fn corvus_grow(&mut self, id: u64, m: &CorvusSpell) {
        let grow = |g: &mut Game, tower: u64| -> Option<u64> {
            let u = g.corvus_body(tower)?;
            let p = g.projectiles.iter_mut().find(|p| p.uid == u)?;
            let sp = std::sync::Arc::make_mut(&mut p.spec);
            sp.radius *= m.size;
            if let Some(iv) = sp.clear_hits {
                let n = ((iv * 60.0) as f64).round_ties_even() as i32;
                sp.clear_hits = Some((n - (n as f32 * (1.0 - m.rehit)) as i32) as f32 / 60.0);
            }
            Some(u)
        };
        let body = self.corvus_spirit(id).map(|s| self.towers[s].id).and_then(|s| grow(self, s));
        self.corvus_mut(id).grown = body;
        if let Some(d) = self.corvus_mut(id).duplicate {
            let b = grow(self, d);
            self.corvus_mut(id).dup_grown = b.map(|u| (u, m.size));
        }
    }

    /// Aggression.ToggleOff (VERIFIED-DECOMP @0x1812ec980): the radius back by a division, the interval
    /// the model's; Echo's body by CorvusManager.scale (ResetDuplicateScale @0x1812db9a0).
    fn corvus_shrink(&mut self, id: u64, m: &CorvusSpell) {
        let c = self.corvus_mut(id);
        let (mut a, mut b) = (c.grown.take(), c.dup_grown.take());
        // VERIFIED-DECOMP P-AGGRNEWBODY (CorvusContinuousSpell.Process 58.2 @0x1812f7be0, Aggression.ToggleOff @0x1812ec980): both work on the body
        // he has then. A new one while the spell runs is so divided and multiplied, back at its own radius: only the body he had at the
        // cast is larger. Recording ctl_corvus_mana_a: body 1148, made at rt 1534, passes a Zebra at 16.9 and hits it at 15.9 (8 + 8).
        // RRBTD6_NO_AGGRNEWBODY.
        if !env_flag!("RRBTD6_NO_AGGRNEWBODY") {
            a = self.corvus_spirit(id).and_then(|s| self.corvus_body(self.towers[s].id));
            let scale = b.map_or(1.0, |x| x.1);
            b = self.corvus_mut(id).duplicate.and_then(|d| self.corvus_body(d)).map(|u| (u, scale));
        }
        let base = self.corvus_spirit(id).and_then(|s| self.tier(s)).and_then(|tr| tr.attacks.iter().flat_map(|a| a.weapons.iter()).find(|w| &*w.projectile.pid == "MainProjectile")).and_then(|w| w.projectile.clear_hits);
        for (u, k) in a.map(|u| (u, m.size)).into_iter().chain(b) {
            if let Some(p) = self.projectiles.iter_mut().find(|p| p.uid == u) {
                let sp = std::sync::Arc::make_mut(&mut p.spec);
                sp.radius /= k;
                sp.clear_hits = base;
            }
        }
    }

    /// CorvusSpell.CreateProjectileAt (VERIFIED-DECOMP @0x1812f9160) at the Spirit and, with Echo,
    /// CreateProjectileAtDuplicate (@0x1812d5500): the spell's emission from the Spirit, its projectiles
    /// kept with the spell.
    fn corvus_emit(&mut self, id: u64, m: &CorvusSpell, orig: bool, dup: bool) {
        let (Some(em), Some(proj)) = (&m.emission, &m.projectile) else { return };
        let spirit = self.corvus_spirit(id).map(|s| self.towers[s].id).filter(|_| orig);
        let second = self.corvus_mut(id).duplicate.filter(|_| dup);
        for (by, second) in spirit.map(|s| (s, false)).into_iter().chain(second.map(|s| (s, true))) {
            let Some(s) = self.towers.iter().position(|t| t.id == by) else { continue };
            let (at, tiers) = (self.towers[s].pos, self.towers[s].tiers);
            let rot = self.towers[s].game_rot.unwrap_or(0.0);
            let start = self.projectiles.len();
            self.emit_as(&Origin::Tower, by, at, (rot - 90.0) * DEG2RAD, em, proj, None, tiers, id);
            let new: Vec<(u8, u64, bool)> = self.projectiles[start.min(self.projectiles.len())..].iter().map(|p| (m.id, p.uid, second)).collect();
            self.corvus_mut(id).shots.extend(new);
        }
    }

    /// A spell's projectiles gone (Repel.Expire @0x1812ff5a0 and the like: emittedProjectiles, then
    /// DestroyDuplicateProjectilesForSpell). `dup_only`: every spell's from Echo's Spirit.
    fn corvus_clear_shots(&mut self, id: u64, gone: impl Fn(&(u8, u64, bool)) -> bool) {
        let c = self.corvus_mut(id);
        let out: Vec<u64> = c.shots.iter().filter(|s| gone(s)).map(|s| s.1).collect();
        c.shots.retain(|s| !gone(s));
        if !out.is_empty() {
            self.projectiles.retain(End::Removed, |p| !out.contains(&p.uid));
        }
    }

    /// Echo.CreateDuplicateSpirit (VERIFIED-DECOMP @0x1812fa3e0): duplicateSpiritModel made on Corvus,
    /// his sub-tower; CopyProjectilesFromOriginal (@0x1812d4c50) emits the running projectile spells
    /// (ids by the original's projectiles) at it. Its body is the model's (DuplicateProjectileCreated
    /// @0x1812d5a80), not grown by an Aggression already on.
    fn corvus_duplicate(&mut self, id: u64) {
        if self.corvus_mut(id).duplicate.is_some() {
            return;
        }
        let Some(t) = self.towers.iter().position(|t| t.id == id) else { return };
        let Some(spec) = self.corvus_spell_model(t, spell::ECHO).and_then(|m| m.duplicate) else { return };
        let at = self.towers[t].pos;
        let n = self.towers.len();
        self.spawn_sub(spec, at, id, false);
        if self.towers.len() == n {
            return;
        }
        let dup = self.towers.last().unwrap().id;
        let c = self.corvus_mut(id);
        (c.duplicate, c.dup_mana) = (Some(dup), c.mana);
        let mut on: Vec<u8> = Vec::new();
        for s in &self.corvus[&id].shots {
            if !s.2 && !on.contains(&s.0) && self.projectiles.iter().any(|p| p.uid == s.1) {
                on.push(s.0);
            }
        }
        for s in on {
            if let Some(m) = self.corvus_spell_model(t, s) {
                self.corvus_emit(id, &m, false, true);
            }
        }
    }

    /// CorvusManager.DuplicateSpiritDestroyed (VERIFIED-DECOMP @0x1812d6150): the spells' projectiles from
    /// it, then the tower (with its own body).
    fn corvus_drop_duplicate(&mut self, id: u64) {
        self.corvus_clear_shots(id, |s| s.2);
        let c = self.corvus_mut(id);
        c.dup_grown = None;
        let Some(d) = c.duplicate.take() else { return };
        self.projectiles.retain(End::Removed, |p| !(p.emitted_by == d && p.spec.sync_tower));
        if let Some(t) = self.towers.iter().position(|t| t.id == d) {
            self.fire_on_destroy(t, false);
            self.towers.remove(t);
            self.removed.push((t, usize::MAX));
        }
    }

    /// The Spirit moved to `p` by its manager.
    fn corvus_put_spirit(&mut self, id: u64, p: [f32; 2]) {
        if let Some(s) = self.corvus_spirit(id) {
            self.towers[s].pos = p;
            if let Some(a) = self.towers[s].air.as_mut() {
                a.pos = p;
            }
        }
    }

    /// CorvusManager.TriggerCorvusToAbsorbSpirit (VERIFIED-DECOMP @0x1812dd970): from state 0 only, the
    /// Spirit's own movement stops and it is on Corvus `seconds` from now; 0 seconds: at once.
    fn corvus_absorb(&mut self, id: u64, seconds: f32) {
        let now = self.steps as i64;
        if self.corvus_spirit(id).is_none() {
            return;
        }
        let c = self.corvus_mut(id);
        if c.absorb == 0 {
            c.absorb = 1;
            c.absorb_at = now + (seconds * 60.0) as i64;
        }
        if seconds == 0.0 {
            self.corvus_absorb_step(id);
        }
    }

    /// CorvusManager.ProcessSpiritAbsorption (VERIFIED-DECOMP @0x1812da5a0): the rest of the way by the
    /// frames left, turned to Corvus; on frameToAbsorbOn, on him.
    fn corvus_absorb_step(&mut self, id: u64) {
        let now = self.steps as i64;
        let c = self.corvus_mut(id);
        if c.absorb != 1 || c.absorb_at <= 0 {
            return;
        }
        let at = c.absorb_at;
        let (Some(t), Some(s)) = (self.towers.iter().position(|t| t.id == id), self.corvus_spirit(id)) else { return };
        let to = self.towers[t].pos;
        if now < at {
            let p = self.towers[s].pos;
            let d = [to[0] - p[0], to[1] - p[1]];
            let k = 1.0 / (at - now) as f32;
            self.corvus_put_spirit(id, [p[0] + d[0] * k, p[1] + d[1] * k]);
            // (Vector2.Rotation of the game's (x, y): ours is flipped.)
            let r = crt_atan2(d[0], -d[1]) * RAD2DEG;
            let w = &mut self.towers[s];
            w.game_rot = Some(r);
            if let Some(a) = w.air.as_mut() {
                a.hm_rot = r;
                a.angle = (r - 90.0) * DEG2RAD;
            }
        } else {
            self.corvus_put_spirit(id, to);
            let c = self.corvus_mut(id);
            c.absorb = 2;
            c.absorb_at = -1;
        }
    }

    /// CorvusManager.TriggerCorvusToReleaseSpirit (VERIFIED-DECOMP @0x1812dda10): not while Overload
    /// runs; the Spirit moves on from where it is.
    fn corvus_release(&mut self, id: u64) {
        let c = self.corvus_mut(id);
        if !c.instant.has(spell::OVERLOAD) && c.absorb != 0 {
            c.absorb = 0;
            c.absorb_at = -1;
        }
    }

    /// CancelContinuousSpell (@0x1812d3b50).
    fn corvus_cancel(&mut self, id: u64, spell: u8) {
        if self.corvus_mut(id).continuous.has(spell) {
            if let Some(m) = self.towers.iter().position(|t| t.id == id).and_then(|t| self.corvus_spell_model(t, spell)) {
                self.corvus_toggle(id, &m);
            }
        }
    }

    /// CorvusManager.CancelAllSpellsExceptOverload (VERIFIED-DECOMP @0x1812d37e0).
    fn corvus_cancel_all(&mut self, id: u64) {
        self.corvus_end_continuous(id);
        for s in self.corvus_mut(id).instant.ids() {
            if s != spell::OVERLOAD {
                self.corvus_expire(id, s);
            }
        }
        self.corvus_absorb(id, 0.0);
    }

    /// Trample.Process (VERIFIED-DECOMP @0x181302900): a Spirit whose projectile is gone, or which is
    /// stunned, off the track or has Malevolence or Overload running, stops; the spell ends with both.
    fn corvus_trample_step(&mut self, id: u64, corvus: usize) {
        let c = &self.corvus[&id];
        let held = c.continuous.has(spell::MALEVOLENCE) || c.instant.has(spell::OVERLOAD);
        let pair = [self.corvus_spirit(id), c.duplicate.and_then(|d| self.towers.iter().position(|t| t.id == d))];
        for (s, second) in pair.into_iter().zip([false, true]) {
            let shot = self.corvus[&id].shots.iter().find(|x| x.0 == spell::TRAMPLE && x.2 == second).map(|x| x.1);
            let Some(u) = shot else { continue };
            let on = s.is_some_and(|s| self.towers[s].air.as_ref().and_then(|a| a.sp.as_ref()).is_some_and(|x| x.state == 4) && !self.corvus_stunned(s));
            if held || !on || self.corvus_stunned(corvus) || !self.projectiles.iter().any(|p| p.uid == u) {
                self.corvus_clear_shots(id, |x| x.0 == spell::TRAMPLE && x.2 == second);
                if let Some(s) = s {
                    self.spirit_stop_track(s);
                }
            }
        }
        if !self.corvus[&id].shots.iter().any(|x| x.0 == spell::TRAMPLE) {
            self.corvus_expire(id, spell::TRAMPLE);
        }
    }

    /// Soul Barrier on a leak (SoulBarrier.BloonManager_OnBloonLeaked, VERIFIED-DECOMP @0x181300930):
    /// of the bloon's whole leak damage it takes as much as there is mana (GetEffectiveSoulBarrierStrength
    /// @0x1812d7130), manaPerLife each; the shield, then the lives, are set to what they were before the
    /// leak less the rest. (A shield the rest doesn't touch keeps what the leak took, as in the game.)
    /// The barrier ends at maxLivesAbsorbed or without mana (SoulBarrierAbsorbedLives @0x1812dcfb0).
    pub(super) fn corvus_barrier(&mut self, damage: f32, health: f64, shield: f32) {
        let ids: Vec<u64> = self.corvus.iter().filter(|(_, c)| c.instant.has(spell::SOUL_BARRIER)).map(|(id, _)| *id).collect();
        for id in ids {
            let Some(m) = self.towers.iter().position(|t| t.id == id).and_then(|t| self.corvus_spell_model(t, spell::SOUL_BARRIER)) else { continue };
            // VERIFIED-DISASM P-BARRIERCAP: GetEffectiveSoulBarrierStrength (58.2 @0x1812d7130; its decompile is cut short at the
            // first Math.Min) is the least of the mana, soulBarrierMaxLivesAbsorbed and what is left of that after
            // soulBarrierLivesAbsorbed: the leak that reaches the maximum costs its rest. RRBTD6_NO_BARRIERCAP: the mana alone.
            let c = self.corvus_mut(id);
            let strength = if env_flag!("RRBTD6_NO_BARRIERCAP") { c.mana } else { c.mana.min(c.barrier_max).min(c.barrier_max - c.barrier_absorbed) } as f32;
            let (mut taken, mut new_health, mut new_shield) = (damage, health, shield);
            if strength < damage {
                let rest = damage - strength;
                taken = strength;
                if rest <= shield {
                    new_shield = shield - rest;
                } else {
                    new_shield = 0.0;
                    let r = (rest - shield) as f64;
                    new_health = if r <= health { health - r } else { 0.0 };
                }
            }
            if taken > 0.0 {
                let n = (m.mana_per_life as f32 * taken) as i32;
                let c = self.corvus_mut(id);
                c.barrier_absorbed += n;
                if n <= c.mana {
                    c.mana -= n;
                }
                if c.barrier_absorbed >= c.barrier_max || c.mana <= 0 {
                    self.corvus_expire(id, spell::SOUL_BARRIER);
                }
                if new_shield == shield && new_health == health {
                    // (Tower.OnLivesLost for every tower.)
                    self.vigilante_lives_lost();
                    self.lives_lost_abilities();
                }
            }
            if new_shield != shield {
                self.shield = new_shield;
            }
            if new_health != self.lives {
                self.lives = new_health;
            }
        }
    }

    /// CorvusManager.ConsumeContinuousSpellMana (VERIFIED-DECOMP @0x1812d41c0): while the mana doesn't
    /// cover the spell's ongoingManaCost, the active continuous spell with the smallest one ends (the
    /// first of equals), until it does or the spell itself has ended.
    fn corvus_drain(&mut self, id: u64, t: usize, s: u8) {
        let Some(m) = self.corvus_spell_model(t, s) else { return };
        while self.corvus_mut(id).continuous.has(s) {
            let c = self.corvus_mut(id);
            if m.drain <= c.mana {
                c.mana -= m.drain;
                return;
            }
            let on = c.continuous.ids();
            let Some(least) = on.iter().filter_map(|&s| self.corvus_spell_model(t, s)).min_by_key(|m| m.drain) else { return };
            self.corvus_toggle(id, &least);
        }
    }

    /// CorvusManager.ApplyRecovery (VERIFIED-DECOMP @0x1812d2d90): every cooldown but Nourishment's a
    /// frame further; after 60 frames Recovery ends once no cooldown is left.
    fn corvus_recover(&mut self, id: u64) {
        let c = self.corvus_mut(id);
        if c.recovery_frames > 60 && c.cooldown.is_empty() {
            c.recovering = false;
            c.recovery_frames = 0;
            self.corvus_expire(id, spell::RECOVERY);
            return;
        }
        for s in c.cooldown.ids() {
            if s != spell::NOURISHMENT {
                c.cool(s);
            }
        }
    }

    /// CorvusManager.EnterRecoveryState (VERIFIED-DECOMP @0x1812d6680): every continuous spell off,
    /// every instant one but Recovery and Overload ended.
    fn corvus_enter_recovery(&mut self, id: u64) {
        if self.corvus_mut(id).recovering {
            return;
        }
        self.corvus_mut(id).recovering = true;
        self.corvus_end_continuous(id);
        for s in self.corvus_mut(id).instant.ids() {
            if s != spell::RECOVERY && s != spell::OVERLOAD {
                self.corvus_expire(id, s);
            }
        }
    }

    /// The effects on Corvus and on each of his Spirits, and their animation states (display only).
    fn corvus_show(&mut self, id: u64, spell: u8, during: bool, fx: [&Option<(String, f32)>; 2], anim: [i32; 2]) {
        let spirits: Vec<usize> = [self.corvus_spirit(id), self.corvus.get(&id).and_then(|c| c.duplicate).and_then(|d| self.towers.iter().position(|t| t.id == d))].into_iter().flatten().collect();
        let now = self.sim_elapsed;
        for (k, t) in self.towers.iter().position(|t| t.id == id).map(|t| (0, t)).into_iter().chain(spirits.into_iter().map(|t| (1, t))).collect::<Vec<_>>() {
            if anim[k] >= 1 {
                self.towers[t].set_anim(anim[k], now);
            }
            if let Some((name, life)) = fx[k] {
                self.spell_fx.push(super::SpellFx { corvus: id, spell, tower: self.towers[t].id, fx: name.clone(), life: *life, during });
            }
        }
    }

    /// A spell's Cast() / ToggleOn().
    fn corvus_spell_on(&mut self, id: u64, m: &CorvusSpell) {
        self.corvus_spell_begin(id, m);
        // CorvusManager.AnimateSpellCast (VERIFIED-DECOMP 58.2 @0x1812d2840) and CorvusSpell.CreateCastingEffects (@0x1812f8960).
        self.corvus_show(id, m.id, false, [&m.corvus_fx, &m.spirit_fx], [m.corvus_anim, m.spirit_anim]);
        self.corvus_show(id, m.id, true, [&m.corvus_during_fx, &m.spirit_during_fx], [0, 0]);
    }

    fn corvus_spell_begin(&mut self, id: u64, m: &CorvusSpell) {
        if let Some(s) = m.sound.as_ref().filter(|s| !s.is_empty()) {
            self.start_sound(s, Room::spell(m.id), 0.0);
        }
        match m.id {
            // (@0x1812feeb0)
            spell::RECOVERY => {
                self.corvus_enter_recovery(id);
                self.corvus_absorb(id, m.absorb);
            }
            spell::AGGRESSION => self.corvus_grow(id, m),
            // Malevolence.ToggleOn (@0x1812fccf0): its attack (corvus_attack_on), the Spirit absorbed,
            // Aggression off, Echo's Spirit gone.
            spell::MALEVOLENCE => {
                self.corvus_absorb(id, m.absorb);
                self.corvus_cancel(id, spell::AGGRESSION);
                self.corvus_drop_duplicate(id);
            }
            // AncestralMight.Cast (@0x1812ed660)
            spell::ANCESTRAL_MIGHT => {
                self.corvus_cancel(id, spell::AGGRESSION);
                self.corvus_cancel(id, spell::MALEVOLENCE);
                self.corvus_drop_duplicate(id);
                self.corvus_absorb(id, m.absorb);
            }
            spell::REPEL | spell::FROSTBOUND => self.corvus_emit(id, m, true, true),
            // Overload.Cast (@0x1812fe6f0): its projectile, the Spirit absorbed at once, and in 10 frames
            // every other spell ended.
            spell::OVERLOAD => {
                self.corvus_emit(id, m, true, true);
                self.corvus_absorb(id, 0.0);
                let at = self.steps as i64 + 10;
                self.corvus_mut(id).cancel_at = Some(at);
            }
            spell::ECHO => self.corvus_mut(id).echo_due = true,
            // Trample.Cast (@0x181301d10): SendSpiritsAlongTrack (@0x1812dc1b0: the Spirit from the exit
            // back, Echo's from the entry on), then a projectile on each.
            spell::TRAMPLE => {
                if let Some(s) = self.corvus_spirit(id) {
                    self.spirit_start_track(s, m.trample, true);
                }
                if let Some(d) = self.corvus_mut(id).duplicate.and_then(|d| self.towers.iter().position(|t| t.id == d)) {
                    self.spirit_start_track(d, m.trample, false);
                }
                self.corvus_clear_shots(id, |x| x.0 == spell::TRAMPLE);
                self.corvus_emit(id, m, true, true);
            }
            // SoulBarrier.Cast (@0x181300cc0): SoulBarrierActivated (@0x1812dd0c0).
            spell::SOUL_BARRIER => {
                let c = self.corvus_mut(id);
                c.barrier_absorbed = 0;
                c.barrier_max = m.max_lives;
            }
            // Nourishment.Cast (@0x1812fe080): all the mana, cashPerMana each, to the nearest 5 (half to
            // even).
            spell::NOURISHMENT => {
                let mana = std::mem::take(&mut self.corvus_mut(id).mana);
                let cash = ((mana as f32 * m.cash_per_mana / 5.0) as f64).round_ties_even() * 5.0;
                // VERIFIED-DECOMP P-NOURISHWHOLE: NourishmentModel isn't among the models ModifyAllCashModModel.Mutate (58.2
                // @0x181489920) scales: Half Cash pays all of it. RRBTD6_NO_NOURISHWHOLE.
                if env_flag!("RRBTD6_NO_NOURISHWHOLE") { self.earn_for(id, cash) } else { self.add_cash_for(id, cash) }
                if let Some(t) = self.towers.iter().position(|t| t.id == id) {
                    self.cash_pops.push((self.towers[t].pos, cash));
                }
            }
            // (Spear, Storm, Ember: their attacks, corvus_attack_on; Haste: corvus_speed; Vision:
            // corvus_vision.)
            _ => {}
        }
    }

    /// A spell's Expire() / ToggleOff().
    fn corvus_spell_off(&mut self, id: u64, m: &CorvusSpell) {
        // CorvusSpell.OnSpellCastEnded (@0x1812f99a0: the during effects go), CorvusOnSpellEndEffects.DoEffects (@0x1812f8220).
        self.spell_fx.push(super::SpellFx { corvus: id, spell: m.id, tower: id, fx: String::new(), life: 0.0, during: true });
        self.corvus_show(id, m.id, false, [&m.corvus_end_fx, &m.spirit_end_fx], [m.corvus_end_anim, m.spirit_end_anim]);
        if let Some(s) = &m.end_sound {
            self.start_sound(s, Room::plain("CorvusSpellSounds", 1), 0.0);
        }
        match m.id {
            // (@0x1812ff080: EndRecoveryState, the Spirit released.)
            spell::RECOVERY => {
                let c = self.corvus_mut(id);
                c.recovering = false;
                c.recovery_frames = 0;
                self.corvus_release(id);
            }
            spell::AGGRESSION => self.corvus_shrink(id, m),
            spell::MALEVOLENCE => self.corvus_release(id),
            // AncestralMight.Expire (@0x1812ed980): released; Echo's Spirit again if Echo still runs.
            spell::ANCESTRAL_MIGHT => {
                self.corvus_release(id);
                if self.corvus_mut(id).instant.has(spell::ECHO) {
                    self.corvus_duplicate(id);
                }
            }
            spell::REPEL | spell::FROSTBOUND => self.corvus_clear_shots(id, |x| x.0 == m.id),
            spell::OVERLOAD => {
                self.corvus_mut(id).shots.retain(|x| x.0 != spell::OVERLOAD);
                self.corvus_release(id);
            }
            spell::ECHO => {
                self.corvus_mut(id).echo_due = false;
                self.corvus_drop_duplicate(id);
            }
            spell::TRAMPLE => {
                self.corvus_clear_shots(id, |x| x.0 == spell::TRAMPLE);
                let pair = [self.corvus_spirit(id), self.corvus_mut(id).duplicate.and_then(|d| self.towers.iter().position(|t| t.id == d))];
                for s in pair.into_iter().flatten() {
                    self.spirit_stop_track(s);
                }
            }
            _ => {}
        }
    }
}

impl CorvusMgr {
    /// CorvusCooldownSpellTiming.ProcessFrame (@0x1812f7e20): off cooldown once its frames are up.
    fn cool(&mut self, s: u8) {
        let Some(x) = self.cooldown.get_mut(s) else { return };
        x.frames += 1;
        if x.frames >= x.total {
            self.cooldown.remove(s);
        }
    }

    /// CorvusManager.AddMana (VERIFIED-DECOMP @0x180f92fc0; manaGenerationEquation null): under 800
    /// it adds, capped at 800.
    /// Attunement's multipliers in effect (P-ATTUNEWAITS).
    fn attune_now(&self) -> Option<[f32; 2]> {
        if self.attune_next.is_some() && self.mana != self.attune_at { self.attune_next } else { self.attune }
    }

    pub(super) fn add_mana(&mut self, n: i32) {
        // Balance.ManaGenerationEquation (VERIFIED-DECOMP @0x180faf220) of availableMana / 800,
        // truncated to int, times the amount.
        let n = match self.balance {
            Some([t0, r0, t1, r1]) => {
                let x = self.mana as f32 / 800.0;
                let f = if t0 < x {
                    if x < t1 {
                        let k = (r1 - r0) / (t1 - t0);
                        (r1 - k * t1) + k * x
                    } else {
                        r1
                    }
                } else {
                    r0
                };
                n * f as i32
            }
            None => n,
        };
        if self.mana < CORVUS_MANA_MAX {
            // VERIFIED-DECOMP P-MANAZERO: CorvusManager.AddMana (58.2 @0x1812d2540; AddCorvusMana.Collide @0x180fa8dd0, each hit) calls
            // UpdateAttunmentRates below 800 for no mana as well, so a hit that takes nothing off writes Attunement's damage into the
            // Spirit's new model. Recording rt_0698 rt 1668: 132 mana since 1560, a body of 1573 from a model without it, 17 to a MOAB,
            // not 15. RRBTD6_NO_MANAZERO.
            self.att.wrote |= !env_flag!("RRBTD6_NO_MANAZERO");
            self.attune = self.attune_next.or(self.attune);
            self.mana = (self.mana + n).dmin(CORVUS_MANA_MAX);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::*;
    use super::spell::*;
    use super::*;

    /// A level 20 Corvus with full mana in round 30, 30 steps in; None with a game.json older than 64.
    fn corvus() -> Option<(Game, usize, u64)> {
        let mut g = game();
        g.freeplay_seed = 1;
        let def = g.tower_defs.iter().position(|(n, _)| n == "Corvus")?;
        let t = place_near(&mut g, def, 300.0);
        g.add_hero_xp(t, 1e8);
        if !g.is_corvus(t) {
            eprintln!("game.json has no Corvus spells (older than step 79)");
            return None;
        }
        g.round = 29;
        g.start_round();
        steps(&mut g, 30);
        let id = g.towers[t].id;
        g.corvus_mut(id).mana = 800;
        Some((g, t, id))
    }
    fn steps(g: &mut Game, n: usize) {
        for _ in 0..n {
            // (Between rounds nothing runs out.)
            if !g.rounds_active() {
                g.start_round();
            }
            g.step();
        }
    }
    fn model(g: &Game, t: usize, s: u8) -> CorvusSpell {
        g.corvus_spell_model(t, s).unwrap()
    }
    fn state(g: &Game, t: usize, s: u8) -> SpellState {
        g.corvus_spells(t).into_iter().find(|v| v.id == s).unwrap().state
    }
    fn spirit(g: &Game, id: u64) -> usize {
        g.corvus_spirit(id).expect("spirit")
    }

    macro_rules! spell_test {
        ($name:ident, |$g:ident, $t:ident, $id:ident| $body:block) => {
            #[test]
            #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
            fn $name() {
                let Some((mut $g, $t, $id)) = corvus() else { return };
                $body
            }
        };
    }

    /// A continuous attack spell: cost, drain each second, its attack on only meanwhile, off by a
    /// second cast.
    fn toggled(g: &mut Game, t: usize, id: u64, s: u8) {
        let m = model(g, t, s);
        let on_spirit = s != MALEVOLENCE;
        let i = if on_spirit { spirit(g, id) } else { t };
        let name = m.attack.clone().unwrap();
        assert!(!g.corvus_attack_on(i, &name));
        assert!(g.corvus_cast(t, s));
        assert_eq!(g.corvus_mana(id), 800 - m.cost);
        assert!(g.corvus_attack_on(i, &name));
        assert_eq!(state(g, t, s), SpellState::Active);
        let c = g.corvus_mut(id);
        c.balance = None;
        (c.attune, c.attune_next) = (None, None);
        steps(g, 5);
        assert!(g.corvus_cast(t, s), "off again");
        assert!(!g.corvus_attack_on(i, &name));
        assert_eq!(state(g, t, s), SpellState::Ready);
    }
    spell_test!(spear, |g, t, id| { toggled(&mut g, t, id, SPEAR); });
    spell_test!(storm, |g, t, id| { toggled(&mut g, t, id, STORM); });
    spell_test!(malevolence, |g, t, id| {
        g.corvus_cast(t, AGGRESSION);
        assert!(g.corvus_cast(t, MALEVOLENCE));
        assert!(!g.corvus[&id].continuous.has(AGGRESSION), "Aggression ends");
        steps(&mut g, 19);
        assert_eq!(g.corvus[&id].absorb, 2);
        assert_eq!(g.towers[spirit(&g, id)].pos, g.towers[t].pos);
        assert!(!g.corvus_can_cast(t, ECHO));
        assert!(g.corvus_cast(t, MALEVOLENCE));
        assert_eq!(g.corvus[&id].absorb, 0);
        g.corvus_mut(id).mana = 800;
        toggled(&mut g, t, id, MALEVOLENCE);
    });
    spell_test!(aggression, |g, t, id| {
        let s = g.towers[spirit(&g, id)].id;
        let m = model(&g, t, AGGRESSION);
        let body = |g: &Game| g.projectiles.iter().find(|p| Some(p.uid) == g.corvus_body(s)).map(|p| (p.spec.radius, p.spec.clear_hits)).unwrap();
        let (r, h) = body(&g);
        let look = |g: &Game| g.spirit_look(&g.towers[spirit(g, id)]).cloned();
        assert_eq!(look(&g), None);
        assert!(g.corvus_cast(t, AGGRESSION));
        assert_eq!(look(&g).as_deref(), Some("SpiritTowerAggression"));
        assert_eq!(g.spirit_look(&g.towers[t]), None, "not on Corvus");
        let (r1, h1) = body(&g);
        assert_eq!(r1, r * m.size);
        assert_eq!(h1.unwrap(), h.unwrap() * m.rehit);
        steps(&mut g, 3);
        assert_eq!(body(&g).0, r1, "not grown twice");
        assert!(g.corvus_cast(t, AGGRESSION));
        assert_eq!(look(&g), None);
        assert!((body(&g).0 - r).abs() < 1e-4);
        assert_eq!(body(&g).1, h);
    });
    spell_test!(ancestral_might, |g, t, id| {
        let m = model(&g, t, ANCESTRAL_MIGHT);
        g.corvus_cast(t, MALEVOLENCE);
        assert!(g.corvus[&id].continuous.has(MALEVOLENCE));
        g.corvus_mut(id).mana = 800;
        assert!(g.corvus_cast(t, ANCESTRAL_MIGHT));
        assert!(!g.corvus[&id].continuous.has(MALEVOLENCE));
        assert!(g.corvus_attack_on(t, m.attack.as_deref().unwrap()));
        assert!(!g.might_hand(&g.towers[t]).unwrap().2, "without Echo");
        g.lives = 1e9;
        steps(&mut g, 30);
        assert_eq!(g.corvus[&id].absorb, 2);
        steps(&mut g, (m.duration * 60.0) as usize);
        assert_eq!(g.corvus[&id].absorb, 0);
        assert_eq!(state(&g, t, ANCESTRAL_MIGHT), SpellState::Cooldown);
    });
    // (Its hand is another model while Echo runs too; Echo comes first, Might lets no Echo be cast.)
    spell_test!(ancestral_might_with_echo, |g, t, id| {
        let hand = |g: &Game| g.might_hand(&g.towers[t]).map(|h| (h.1.clone(), h.2));
        g.corvus_mut(id).mana = 800;
        assert!(g.corvus_cast(t, ECHO));
        assert_eq!(hand(&g), Some(("AncestralHand".into(), false)));
        g.corvus_mut(id).mana = 800;
        assert!(g.corvus_cast(t, ANCESTRAL_MIGHT));
        assert_eq!(hand(&g), Some(("AncestralHand".into(), true)));
        assert!(!g.corvus_cast(t, ECHO));
    });
    spell_test!(echo_halves_the_rate_of_ancestral_might, |g, t, id| {
        // Might alone, and in a second game with Echo before it (Might keeps Echo from being cast).
        let (mut h, u, _) = corvus().unwrap();
        h.lives = 1e9;
        g.lives = 1e9;
        assert!(g.corvus_cast(t, ECHO));
        g.corvus_mut(id).mana = 800;
        assert!(g.corvus_cast(t, ANCESTRAL_MIGHT));
        assert!(h.corvus_cast(u, ANCESTRAL_MIGHT));
        steps(&mut g, 2);
        steps(&mut h, 2);
        assert_eq!(h.corvus_echo_might(u), None);
        let k = g.corvus_echo_might(t).expect("both run");
        assert!(h.towers[u].weapons[k].buff_rate > 0.0);
        assert_eq!(g.towers[t].weapons[k].buff_rate, h.towers[u].weapons[k].buff_rate * 0.5);
        steps(&mut g, 3600);
        assert_eq!(g.corvus_echo_might(t), None);
    });
    spell_test!(recovery, |g, t, id| {
        g.corvus_cast(t, HASTE);
        g.corvus_cast(t, SPEAR);
        g.corvus_mut(id).mana = 800;
        assert!(g.corvus_cast(t, RECOVERY));
        let c = &g.corvus[&id];
        assert!(c.recovering && !c.continuous.has(SPEAR) && !c.instant.has(HASTE));
        assert!(g.corvus_attacks_paused(t));
        assert!(!g.corvus_cast(t, SPEAR), "nothing else while recovering");
        assert_eq!(state(&g, t, SPEAR), SpellState::Recovery);
        g.lives = 1e9;
        steps(&mut g, 330);
        assert!(!g.corvus[&id].recovering, "no cooldown left");
        assert_eq!(g.corvus[&id].absorb, 0);
    });
    spell_test!(soul_barrier, |g, t, id| {
        assert!(g.corvus_cast(t, SOUL_BARRIER));
        let (mana, lives, shield) = (g.corvus_mana(id), g.lives, g.shield);
        // Covered: the lives are back, the mana pays.
        g.lives -= 20.0;
        g.corvus_barrier(20.0, lives, shield);
        assert_eq!((g.lives, g.corvus_mana(id)), (lives, mana - 20));
        // Over the mana: the rest costs, and the barrier is over.
        g.corvus_mut(id).mana = 30;
        g.lives -= 50.0;
        g.corvus_barrier(50.0, lives, 0.0);
        assert_eq!((g.lives, g.corvus_mana(id)), (lives - 20.0, 0));
        assert!(!g.corvus[&id].instant.has(SOUL_BARRIER));
    });
    spell_test!(soul_barrier_cap, |g, t, id| {
        // P-BARRIERCAP: 5 lives short of its maximum, a leak of 20 costs 15.
        assert!(g.corvus_cast(t, SOUL_BARRIER));
        g.corvus_mut(id).mana = 100_000;
        let max = g.corvus[&id].barrier_max;
        g.corvus_mut(id).barrier_absorbed = max - 5;
        let lives = g.lives;
        g.lives -= 20.0;
        g.corvus_barrier(20.0, lives, 0.0);
        assert_eq!((g.lives, g.corvus_mana(id)), (lives - 15.0, 100_000 - 5));
        assert!(!g.corvus[&id].instant.has(SOUL_BARRIER));
    });
    /// A spell's projectile on the Spirit, there until it ends.
    fn aura(g: &mut Game, t: usize, id: u64, s: u8) {
        let m = model(g, t, s);
        assert!(g.corvus_cast(t, s));
        let u = g.corvus[&id].shots.iter().find(|x| x.0 == s).expect("projectile").1;
        g.lives = 1e9;
        steps(g, 60);
        let p = g.projectiles.iter().find(|p| p.uid == u).expect("still there").pos;
        let q = g.towers[spirit(g, id)].pos;
        assert!((p[0] - q[0]).abs() < 2.0 && (p[1] - q[1]).abs() < 2.0, "with the Spirit");
        steps(g, (m.duration * 60.0) as usize);
        assert!(!g.projectiles.iter().any(|p| p.uid == u));
        assert_eq!(state(g, t, s), SpellState::Cooldown);
    }
    spell_test!(repel, |g, t, id| { aura(&mut g, t, id, REPEL); });
    spell_test!(frostbound, |g, t, id| { aura(&mut g, t, id, FROSTBOUND); });
    spell_test!(ember, |g, t, id| {
        let m = model(&g, t, EMBER);
        let s = spirit(&g, id);
        assert!(g.corvus_cast(t, EMBER));
        assert!(g.corvus_attack_on(s, m.attack.as_deref().unwrap()));
        g.lives = 1e9;
        steps(&mut g, (m.duration * 60.0) as usize + 1);
        let s = spirit(&g, id);
        assert!(!g.corvus_attack_on(s, m.attack.as_deref().unwrap()));
    });
    spell_test!(overload, |g, t, id| {
        g.corvus_cast(t, SPEAR);
        g.corvus_mut(id).mana = 800;
        assert!(g.corvus_cast(t, OVERLOAD));
        assert_eq!(g.corvus[&id].absorb, 2, "absorbed at once");
        assert!(g.corvus[&id].continuous.has(SPEAR));
        steps(&mut g, 12);
        assert!(!g.corvus[&id].continuous.has(SPEAR), "ended 10 frames later");
        assert!(!g.corvus_can_cast(t, STORM));
        g.lives = 1e9;
        steps(&mut g, 600);
        assert_eq!(g.corvus[&id].absorb, 0);
    });
    spell_test!(haste, |g, t, id| {
        let s = g.towers[spirit(&g, id)].id;
        (g.corvus_mut(id).attune, g.corvus_mut(id).attune_next) = (None, None);
        assert_eq!(g.corvus_speed(s, 2.0), 2.0);
        assert!(g.corvus_cast(t, HASTE));
        assert_eq!(g.corvus_speed(s, 2.0), 2.0 * model(&g, t, HASTE).speed);
    });
    spell_test!(echo, |g, t, id| {
        g.corvus_cast(t, REPEL);
        g.corvus_mut(id).mana = 800;
        assert!(g.corvus_cast(t, ECHO));
        g.lives = 1e9;
        steps(&mut g, 2);
        let d = g.corvus[&id].duplicate.expect("second Spirit");
        assert!(g.towers.iter().any(|x| x.id == d));
        assert!(g.corvus[&id].shots.iter().any(|x| x.0 == REPEL && x.2), "Repel on it too");
        assert_ne!(g.towers[spirit(&g, id)].id, d);
        steps(&mut g, 60);
        assert!(g.corvus_body(d).is_some(), "with its own body");
        steps(&mut g, 1500);
        assert!(g.corvus[&id].duplicate.is_none() && !g.towers.iter().any(|x| x.id == d));
        assert!(!g.projectiles.iter().any(|p| p.emitted_by == d && p.spec.sync_tower));
    });
    spell_test!(trample, |g, t, id| {
        let st = |g: &Game| g.towers[spirit(g, id)].air.as_ref().unwrap().sp.as_ref().unwrap().state;
        assert!(g.corvus_cast(t, TRAMPLE));
        assert_eq!(st(&g), 4);
        assert!(!g.corvus_can_cast(t, MALEVOLENCE));
        g.lives = 1e9;
        steps(&mut g, 3600);
        assert_ne!(st(&g), 4);
        assert!(!g.corvus[&id].instant.has(TRAMPLE));
        assert!(!g.corvus[&id].shots.iter().any(|x| x.0 == TRAMPLE));
    });
    spell_test!(nourishment, |g, t, id| {
        let m = model(&g, t, NOURISHMENT);
        g.corvus_mut(id).mana = 333;
        let cash = g.cash;
        assert!(g.corvus_cast(t, NOURISHMENT));
        assert_eq!(g.cash - cash, ((333.0 * m.cash_per_mana / 5.0) as f64).round_ties_even() * 5.0);
        assert_eq!(g.corvus_mana(id), 0);
        assert!(!g.corvus_cast(t, NOURISHMENT));
    });
    spell_test!(vision, |g, t, id| {
        assert!(g.corvus_cast(t, VISION));
        g.buffs = g.compute_buffs();
        let s = spirit(&g, id);
        assert!(g.buffs[t].camo && g.buffs[s].camo);
        g.lives = 1e9;
        let n = (model(&g, t, VISION).duration * 60.0) as usize + 1;
        steps(&mut g, n);
        g.buffs = g.compute_buffs();
        assert!(!g.corvus_vision(t));
    });

    // CanSpellBeCast (@0x1812d3290) and CastInstantSpell / ToggleContinuousSpell (@0x1812d3c90,
    // @0x1812dd3b0): every spell needs its whole initialManaCost and takes it before its effect, Recovery
    // too (cast with 162 it leaves 22). Only Nourishment differs: any mana above 0, and all of it.
    spell_test!(costs, |g, t, id| {
        for v in g.corvus_spells(t) {
            let cost = if v.id == NOURISHMENT { 1 } else { v.cost };
            assert!(cost > 0, "{}", v.name);
            g.corvus.insert(id, CorvusMgr { mana: cost - 1, ..Default::default() });
            assert!(!g.corvus_can_cast(t, v.id) && !g.corvus_cast(t, v.id), "{} with {}", v.name, cost - 1);
            assert_eq!(g.corvus_mana(id), cost - 1);
            assert_eq!(state(&g, t, v.id), SpellState::NoMana, "{}", v.name);
            g.corvus_mut(id).mana = cost;
            assert!(g.corvus_cast(t, v.id), "{} with {cost}", v.name);
            assert_eq!(g.corvus_mana(id), 0, "{}", v.name);
        }
        g.corvus.insert(id, CorvusMgr { mana: 162, ..Default::default() });
        assert!(g.corvus_cast(t, RECOVERY));
        assert_eq!(g.corvus_mana(id), 22);
    });

    // Two games cast the same spells on the same steps and stay equal; a save has every timing.
    spell_test!(casts_are_deterministic, |g, t, id| {
        let (mut b, _, _) = corvus().unwrap();
        g.lives = 1e9;
        b.lives = 1e9;
        // (The first value that differs, by name.)
        let same = |g: &Game, b: &Game, at: &str| {
            for (x, y) in g.coop_digest_trace().into_iter().zip(b.coop_digest_trace()) {
                assert_eq!(x, y, "{at}");
            }
        };
        same(&g, &b, "start");
        for s in [SPEAR, HASTE, REPEL, ECHO, AGGRESSION, TRAMPLE, OVERLOAD, RECOVERY] {
            for x in [&mut g, &mut b] {
                x.corvus_mut(id).mana = 800;
                x.corvus_cast(t, s);
            }
            for n in 0..40 {
                steps(&mut g, 1);
                steps(&mut b, 1);
                same(&g, &b, &format!("spell {s} step {n}"));
            }
        }
        let s = g.corvus_save();
        b.corvus.clear();
        b.corvus_load(&s);
        assert_eq!(b.corvus_save(), s);
    });
}
