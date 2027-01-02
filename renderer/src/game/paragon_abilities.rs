//! The Paragons' own abilities (tick-based, deterministic: co-op and saves carry their state).

use super::*;

/// What a Paragon's abilities have running on its tower.
#[derive(Clone, Default, rrbtd6_snap::Snap)]
pub struct State {
    pub overcharge: Option<OverchargeState>,
    pub spikeageddon: Option<SpikeageddonState>,
    pub carpet: Option<Box<CarpetState>>,
    /// Carpet Bomb's TargetLocations (rData): the line it was last used along.
    pub carpet_line: Option<[[f32; 2]; 2]>,
    /// CarpetBombAbility.projectiles: the pooled objects of the last run's bombs (P-CARPETSTALE).
    pub carpet_shots: Vec<u32>,
    /// The Engineer's sentry spot (TargetSuppliedPosition's: (0, 0) until one is given) and
    /// CreateSequencedTypedTowerCurrentIndex's currentIndex.
    pub sentry_at: Option<[f32; 2]>,
    pub sentry_next: u32,
    /// The Tower.Rotation that throw left (display only: its legs').
    pub hull_rot: Option<f32>,
    /// Looks only: the body's aim as the hull last turned, and by how much; it stands so until the tower aims again.
    pub body_turn: Option<(f32, f32)>,
    /// Weapon.fractionalPierce of the ability's weapon (P-SENTRYPLACEFRAC).
    pub sentry_frac: f32,
    /// SniperParagonAbilityWeaponBehavior while its shot charges or is about to leave.
    pub single_out: Option<SingleOutState>,
    /// MultiHookManager.hooks: each grapple Weapon's blockEmissionUntil (Simulation.time; empty: none thrown yet).
    pub hooks: Vec<i64>,
    /// PrimordialWrath.active: its model and depletionTimer.
    pub primordial: Option<(std::sync::Arc<crate::data::Primordial>, i32)>,
    /// ArcaneMetamorphosis while isCurrentlyMorphed: its model and morphedUntil (Simulation.time).
    pub metamorphosis: Option<(std::sync::Arc<crate::data::Metamorphosis>, i64)>,
    /// PhoenixRebirth: its model and reactivateAt.
    pub rebirth: Option<(std::sync::Arc<crate::data::Rebirth>, i64)>,
    /// MagusPerfectusGraveyardStateManager.isPhoenixPaused.
    pub phoenix_paused: bool,
    /// The tower's model with the mutators a Primordial Wrath has on it (its own MutatorTower, every
    /// tower's MutatorCashGen), after the model it was made from. P-WRATHMARK (our own bookkeeping, no game code): held, not
    /// marked by its address, which a Temple's or True Sun God's next model often got again (the tower kept the old stats until the
    /// Wrath went off) and which means nothing in a state loaded by another player's program. Co-op drift of 31 Dec (ml1).
    model: Option<(std::sync::Arc<Tier>, std::sync::Arc<Tier>)>,
    wrathful: bool,
    /// The model has the Druid Paragon's ObynBuffMutator.
    obyned: bool,
    /// The MutatorCashGen is in `model` too (P-WRATHZONE).
    cashless: bool,
    /// IncreaseAttackSpeedWhileAttacking: currentStack and framesUntilReset.
    pub stack: i32,
    pub stack_frames: i32,
    /// The step its stack last ran out in, and what it was (P-STACKKEPT).
    pub stack_gone: (u64, i32),
    /// Its mutator on this tower (a sub-tower too): increasePerAttack x stack (0: none).
    pub stack_mult: f32,
    /// What Ability.Process last took off a cooldown.
    pub cd_step: f32,
}

/// SniperParagonAbilityWeaponBehavior: startedChargingAt (Simulation.time), chargeDamage, isCharging and
/// isFiring. Its Target is `rot_held` of the ability's attack.
#[derive(Clone, Copy, Debug, rrbtd6_snap::Snap)]
pub struct SingleOutState {
    pub since: i64,
    pub damage: i32,
    pub charging: bool,
    pub firing: bool,
    /// Where its Target was as the tower was processed, before the bloons moved: its laser ends there. Display only.
    pub aim: Option<[f32; 2]>,
}

/// Spikeageddon (Spike Factory Paragon): isPendingStart and the path projectiles made.
#[derive(Clone, rrbtd6_snap::Snap)]
pub struct SpikeageddonState {
    pub model: std::sync::Arc<crate::data::Spikeageddon>,
    pub pending: bool,
    pub projs: Vec<u64>,
}

/// Carpet Bomb (Ace Paragon) under way. Heights are off the plane's (bombingStartPosition's z).
#[derive(Clone, rrbtd6_snap::Snap)]
pub struct CarpetState {
    pub model: std::sync::Arc<crate::data::CarpetBomb>,
    /// bombingStartPosition, bombingCenterPosition ((end - start) x 0.5, as the game has it),
    /// bombingRunDirection.
    pub start: [f32; 2],
    pub center: [f32; 2],
    pub dir: [f32; 2],
    /// projectileSpawnLocations.
    pub spots: Vec<[f32; 2]>,
    /// timeSinceLastEvent, bombersDropped, individualBombsDropped, bombersClosestApproach.
    pub since: i32,
    pub planes: usize,
    pub bombs: usize,
    pub closest: i32,
    /// frameSpawnBomberStraffingRunSequence / frameSpawnBombProjectileSequence (-1: none).
    pub strafe_at: i64,
    /// The last step it had its Process in (P-CARPETTURN).
    pub ran: i64,
    pub bombs_at: i64,
    /// droppingBombers, waitForBomberToReachDropLocation, spawnDamagingBombProjectiles,
    /// waitingForPlanesToExitScreen.
    pub dropping: bool,
    pub coming: bool,
    pub bombing: bool,
    pub leaving: bool,
    /// bombersToAnimate: x, y, height off the plane's (their rotation: `dir`'s).
    pub bombers: Vec<[f32; 3]>,
    /// The bombers dropped from the plane as it starts (display): position, height off the
    /// plane's, rotation, the Simulation.time frame (5 s each).
    pub dropped: Vec<([f32; 3], f32, u64)>,
}

/// Vector2.get_Rotation (atan2(x, y) in degrees).
pub fn rotation_of(d: [f32; 2]) -> f32 {
    RAD2DEG * crt_atan2(d[0], d[1])
}

/// The same for a direction in the clone's coordinates.
fn run_rotation(d: [f32; 2]) -> f32 {
    rotation_of(if env_flag!("RRBTD6_NO_CARPETSTART") { d } else { [d[0], -d[1]] })
}

/// One of Carpet Bomb's planes to draw (display).
#[allow(dead_code)] // (the visuals session draws them)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarpetBomber {
    pub pos: [f32; 2],
    /// Height: the plane's 250 and its own bomberEjectLocations y.
    pub z: f32,
    /// Heading in the game's degrees (0 up, clockwise).
    pub rot: f32,
    /// True: one of the strafing run's (bombersToAnimate). False: the drop from the Ace as the ability
    /// starts, an effect that stays where it was made (SpawnDropBomber -> Simulation.SpawnEffect).
    pub flying: bool,
    /// Frames since it was made.
    pub age: u64,
}

/// What Carpet Bomb's aiming shows (display).
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub struct CarpetAim {
    /// `carpet.marker` (PatrolPointMarker) at each: the picked start, if any, and the cursor.
    pub points: Vec<[f32; 2]>,
    /// minLengthReached: `carpet.line[0]` (Green), else `line[1]` (Red).
    pub valid: bool,
    /// The line's markers.
    pub dots: Vec<[f32; 2]>,
}

/// Vector2.Rotate by `deg` of a bomberEjectLocations entry, which the game reads (x, z, y): the last is
/// the height; `deg` in the game's degrees, the answer in the clone's coordinates (y the other way round,
/// P-CARPETSTART: visual/vis_carpet's first bomb 5.38, 3.16 off its spot, not 4.54, 4.28).
fn eject_at(e: [f32; 3], deg: f32) -> [f32; 3] {
    let (s, c) = crt_sin_cos(DEG2RAD * -deg);
    let y = c * e[2] + s * e[0];
    [c * e[0] - s * e[2], if env_flag!("RRBTD6_NO_CARPETSTART") { y } else { -y }, e[1]]
}

fn length3(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// Math.FindIntersectionLineCircle (VERIFIED-DISASM 58.2 @0x18125dfe0) of the line p -> q with the circle of
/// radius `r` round (0, 0): the second point, farther along p -> q; (0, 0) without one.
fn line_circle(p: [f32; 2], q: [f32; 2], r: f32) -> [f32; 2] {
    let d = [q[0] - p[0], q[1] - p[1]];
    let dot = |a: [f32; 2], b: [f32; 2]| a[0] * b[0] + a[1] * b[1];
    let a = dot(d, d);
    let b = dot(p, d);
    let b = b + b;
    let disc = b * b - (dot(p, p) - r * r) * (a * 4.0);
    if disc < 0.0 {
        return [0.0, 0.0];
    }
    let t = (-b + disc.sqrt()) / (a + a);
    [t * d[0] + p[0], t * d[1] + p[1]]
}

/// Every projectile model of a projectile, itself included (GetDescendants<ProjectileModel>).
pub(super) fn each_projectile(p: &mut Proj, f: &mut impl FnMut(&mut Proj)) {
    f(p);
    for c in &mut p.on_contact {
        each_projectile(&mut c.projectile, f);
    }
    for c in &mut p.on_exhaust {
        each_projectile(&mut c.projectile, f);
    }
}

/// VERIFIED-DISASM 58.2 MutatorCashGen.Mutate (@0x181178890): every cash model of the tower pays nothing,
/// i.e. CashPerTowerInRange baseCash / extraCashPerTier 0, PerRoundCashBonusTower 0, TradeEmpireBuff
/// cashPerRoundPerMechantship 0, Cash minimum / maximum 0, SkimBloons 0, ImfLoan amount / incomeRecoveryRate
/// 0, CashIncrease 0, IncreaseBloonWorth cash 0 (x 1), IncreaseBloonWorthWithTier 0, Monkeyopolis
/// cashFromCrate / baseIncome 0, EatBloon and WallOfTrees rbeCashMultiplier 1, GiveCashOnPop 0,
/// MonkeyCityIncomeSupport 0, BonusCashZone x 1, Vigilante bloonLeakValueModifier 0; an ability that then
/// earns nothing (AbilityModel.IsHiddenWhenNoIncome) is hidden. True when something changed.
fn no_cash(tier: &mut Tier) -> bool {
    let mut any = false;
    fn set<T: PartialEq>(v: &mut T, to: T, any: &mut bool) {
        if *v != to {
            *v = to;
            *any = true;
        }
    }
    set(&mut tier.round_cash, 0.0, &mut any);
    set(&mut tier.round_cash_shared, 0.0, &mut any);
    set(&mut tier.skim, 0.0, &mut any);
    set(&mut tier.vigilante_leak, 0.0, &mut any);
    for z in &mut tier.cash_zones {
        set(&mut z.0, 1.0, &mut any);
    }
    if let Some(m) = &mut tier.mopolis {
        set(&mut m.crate_cash, 0.0, &mut any);
        set(&mut m.base, 0, &mut any);
    }
    if let Some(e) = &mut tier.trade_empire {
        set(&mut e.per_ship, 0.0, &mut any);
    }
    // P-SYPHONWRATH: SyphonModel.multiplier 1 (and UpdateMutator @0x1815b2a10), so a bloon Benjamin's Syphon sends in the Wrath's zone keeps a
    // mutator that adds nothing. Recording cov_boss_phayze_t3 rt 1824: MOAB 21055, sent at 1687 with the Wrath on since 1590, pays 76.2, not 228.6;
    // cov_boss_vortex_elite_t3, no Druid, x 3. RRBTD6_NO_SYPHONWRATH.
    if let Some(m) = tier.syphon_model.as_mut().filter(|_| !env_flag!("RRBTD6_NO_SYPHONWRATH")) {
        set(&mut m.multiplier, 1.0, &mut any);
    }
    for s in tier.supports.iter_mut().filter(|s| s.kind == "income" || s.kind == "cash") {
        set(&mut s.mult, 0.0, &mut any);
        if s.kind == "cash" {
            set(&mut s.add, 0.0, &mut any);
        }
    }
    let mut proj = |p: &mut Proj| {
        if let Some(c) = &mut p.cash {
            set(&mut c.min, 0.0, &mut any);
            set(&mut c.max, 0.0, &mut any);
        }
        if let Some(e) = &mut p.eat {
            set(&mut e.cash_mult, 1.0, &mut any);
        }
        if let Some(w) = &mut p.wall_cash {
            set(&mut w.mult, 1.0, &mut any);
        }
        for e in p.effects.iter_mut().filter(|e| e.kind == "gold" || e.kind == "worth") {
            set(&mut e.damage, 0.0, &mut any);
            if e.kind == "gold" {
                set(&mut e.mult, 0.0, &mut any);
            }
        }
    };
    for w in tier.attacks.iter_mut().flat_map(|a| &mut a.weapons) {
        each_projectile(&mut w.projectile, &mut proj);
    }
    for w in tier.abilities.iter_mut().flat_map(|a| &mut a.activate).flat_map(|a| &mut a.attacks).flat_map(|a| &mut a.weapons) {
        each_projectile(&mut w.projectile, &mut proj);
    }
    for a in &mut tier.abilities {
        if let Some(b) = &mut a.bounty {
            set(&mut b.base, 0.0, &mut any);
            b.per_tier.iter_mut().for_each(|v| set(v, 0.0, &mut any));
            set(&mut a.hidden, true, &mut any);
        }
        if let Some(l) = &mut a.loan {
            set(&mut l.amount, 0.0, &mut any);
            set(&mut l.rate, 0.0, &mut any);
            set(&mut a.hidden, true, &mut any);
        }
    }
    any
}

/// VERIFIED-DISASM 58.2 PrimordialWrath's MutatorTower.Mutate (@0x18117b450): the tower's range and its first
/// AttackModel's x rangeMultiplier, its OffsetModel's range x attackSpreadMultiplier, every
/// DamageModifierPrimordialWrathModel active. (The projectiles' displays, too: Primordial.display. The trees'
/// MutatorSubTower @0x18117b120 changes nothing else.)
fn wrath_on(tier: &mut Tier, m: &crate::data::Primordial) {
    tier.range *= m.range;
    if let Some(a) = tier.attacks.first_mut() {
        a.range *= m.range;
    }
    if let Some(o) = tier.attacks.iter_mut().flat_map(|a| &mut a.weapons).find_map(|w| w.offset_model.as_mut()) {
        o[0] *= m.spread;
    }
    for w in tier.attacks.iter_mut().flat_map(|a| &mut a.weapons) {
        each_projectile(&mut w.projectile, &mut |p| {
            if let Some(d) = &mut p.primordial {
                d.active = true;
            }
        });
    }
}

/// VERIFIED-DECOMP P-OBYNBUFF: ObynBuffMutator.Mutate (58.2 @0x18107c880), which a Druid Paragon's ObynBuff puts on every Obyn, there
/// or placed later (Initialise @0x18107d170, CheckTower @0x18107d070; one id, so one of them counts), until it goes (OnDestroy
/// @0x18107d550). By the attack's name: MainAttack and BramblesAttack get the damage modifier (its tag is null: every bloon) on
/// their first projectile, TreesAttack rbeCapacity x, TotemAttack range x and its first weapon's rate x; AbilityWallOfTrees's
/// cooldownSpeedScale + (1 - the cooldown multiplier). RRBTD6_NO_OBYNBUFF.
fn obyn_on(tier: &mut Tier, m: &crate::data::ObynBuff) {
    for a in tier.attacks.iter_mut().chain(tier.abilities.iter_mut().flat_map(|b| &mut b.activate).flat_map(|x| &mut x.attacks)) {
        let is = |s: &str| a.model_name.contains(s);
        let (main, brambles, trees, totem) = (is("MainAttack"), is("BramblesAttack"), is("TreesAttack"), is("TotemAttack"));
        let Some(w) = a.weapons.first_mut() else { continue };
        if main || brambles {
            w.projectile.tag_mods.push(if main { m.main.clone() } else { m.brambles.clone() });
        } else if trees {
            if let Some(c) = &mut w.projectile.wall_cap {
                *c *= m.trees_capacity;
            }
        } else if totem {
            w.rate *= m.totem_cooldown;
            a.range *= m.totem_radius;
        }
    }
    for b in tier.abilities.iter_mut().filter(|b| b.model.contains("AbilityWallOfTrees")) {
        b.speed_scale += 1.0 - m.trees_cooldown;
    }
}

/// CreateProjectilesAlongPathWhenClose on a path projectile.
#[derive(Clone, rrbtd6_snap::Snap)]
pub struct Along {
    /// path / distanceTraveled: its own, moved beside TravelAlongPath's.
    pub path: usize,
    pub dist: f32,
    /// distancePerProjectile / distanceAtLastProjectile.
    pub per: f32,
    pub last: f32,
    /// currentPathSegmentIndex.
    pub index: usize,
    pub queue: std::collections::VecDeque<[f32; 2]>,
    /// projectileInQueue.
    pub in_queue: bool,
    /// firingProjectileEffectEndsAt / projectileLandingEffectEndsAt (0: none).
    pub fire_at: i64,
    pub land_at: i64,
    /// currentTarget.
    pub current: Option<[f32; 2]>,
}

/// Overcharge (Boomerang Paragon) on a tower: the ability's currentStack / lastStackStartFrame and the
/// OverchargeMutator it put on the tower.
#[derive(Clone, rrbtd6_snap::Snap)]
pub struct OverchargeState {
    pub model: std::sync::Arc<crate::data::Overcharge>,
    /// currentStack (+0x78).
    pub stack: i32,
    /// lastStackStartFrame (+0x7c), on Simulation.time.
    pub start: i64,
    /// The mutator's rate multiplier (+0x70): rateModifierPerStack ^ the stacks it was made with.
    pub mult: f32,
    /// roundTime frames the mutator has left (0: gone), counted once per roundTime frame.
    pub left: i64,
    pub counted: i64,
}

impl OverchargeState {
    /// durationPerStackFrames.
    fn frames(&self) -> i64 {
        (self.model.duration * FPS) as i64
    }
    /// VERIFIED-DECOMP 58.2 Overcharge.UpdateMutator (@0x18117d8e0): the old mutator off, a new one with
    /// (float)Math.Pow(rateModifierPerStack, currentStack) on for durationPerStackFrames
    /// (Tower.AddParagonMutator; AddMutatorIncludeSubTowers on a tower that isn't a Paragon).
    fn update_mutator(&mut self) {
        self.mult = (self.model.rate as f64).dpowf(self.stack as f64) as f32;
        self.left = self.frames();
        self.counted = i64::MIN;
    }
}

impl State {
    pub fn running(&self) -> bool {
        self.overcharge.is_some() || self.primordial.is_some() || self.metamorphosis.is_some() || self.rebirth.is_some() || self.phoenix_paused || self.stack > 0 || self.carpet.is_some() || self.spikeageddon.as_ref().is_some_and(|s| s.pending || !s.projs.is_empty())
    }

    /// An ability's own CanUseAbility / IsActive: CarpetBombAbility.CanUseAbility (VERIFIED-DECOMP 58.2
    /// @0x18114ddf0) is false while its run lasts.
    pub fn active(&self, a: &crate::data::Ability) -> bool {
        a.carpet.is_some() && self.carpet.is_some()
    }

    /// The tower's model with its Primordial Wrath mutators, if it was made from `tier`.
    pub(super) fn mutated(&self, tier: &Tier) -> Option<&std::sync::Arc<Tier>> {
        self.model.as_ref().filter(|m| std::ptr::eq(&*m.0, tier)).map(|m| &m.1)
    }

    /// Every value of the running abilities (the co-op checksum).
    pub fn digest(&self, mut feed: impl FnMut(i64)) {
        if let Some(o) = &self.overcharge {
            [1, o.stack as i64, o.start, o.mult.to_bits() as i64, o.left].into_iter().for_each(&mut feed);
        }
        if self.stack > 0 {
            [9, self.stack as i64, self.stack_frames as i64].into_iter().for_each(&mut feed);
        }
        if let Some((_, timer)) = &self.primordial {
            [4, *timer as i64].into_iter().for_each(&mut feed);
        }
        let (morph, back) = (self.metamorphosis.as_ref().map_or(-1, |m| m.1), self.rebirth.as_ref().map_or(-1, |r| r.1));
        if morph >= 0 || back >= 0 || self.phoenix_paused {
            [5, morph, back, self.phoenix_paused as i64].into_iter().for_each(&mut feed);
        }
        if let Some(c) = &self.carpet {
            [3, c.since as i64, c.planes as i64, c.bombs as i64, c.closest as i64, c.strafe_at, c.bombs_at, c.leaving as i64].into_iter()
                .chain(c.start.iter().chain(&c.dir).chain(c.bombers.iter().flatten()).map(|v| v.to_bits() as i64)).for_each(&mut feed);
        }
        self.hooks.iter().for_each(|&h| [12, h].into_iter().for_each(&mut feed));
        if let Some(s) = &self.single_out {
            [11, s.since, s.damage as i64, s.charging as i64, s.firing as i64].into_iter().for_each(&mut feed);
        }
        if self.sentry_frac != 0.0 {
            [21, self.sentry_frac.to_bits() as i64].into_iter().for_each(&mut feed);
        }
        if self.sentry_next > 0 {
            [10, self.sentry_next as i64].into_iter().for_each(&mut feed);
        }
        if let Some(s) = &self.spikeageddon {
            [2, s.pending as i64].into_iter().chain(s.projs.iter().map(|&u| u as i64)).for_each(&mut feed);
        }
    }

    /// The interval multiplier of the mutator on now. (On its last roundTime frame ProcessMute takes it off
    /// before the weapons, P-OCLASTTICK: the ability's Process, after them, puts the next one on.)
    pub fn overcharge_mult(&self) -> Option<f32> {
        self.overcharge.as_ref().filter(|o| o.left > 1).map(|o| o.mult)
    }

    /// Overcharge.GetBuffs @0x18117d380: availableBuffCount = currentStack (its mutator has no indicator, UpdateMutator @0x18117d8e0).
    pub fn overcharge_icon(&self) -> Option<(String, String, u32)> {
        let o = self.overcharge.as_ref().filter(|o| o.left > 0)?;
        Some((o.model.buff_icon.clone()?, o.model.buff_name.clone(), o.stack.dmax(0) as u32))
    }

    /// VERIFIED-DECOMP 58.2 Overcharge.Process (@0x18117d5f0), `now` Simulation.time's frame, `rc` roundTime:
    /// while it has stacks (or the mutator) and rounds are active, durationPerStackFrames after
    /// lastStackStartFrame the stacks drop by stacksLostPerDuration and the mutator is made again, or
    /// taken off at 0. (Simulation.time also counts the frames between rounds, the mutator's timer
    /// doesn't.)
    pub fn overcharge_step(&mut self, now: i64, rc: i64, rounds_on: bool) {
        let Some(o) = self.overcharge.as_mut() else { return };
        if o.counted != rc && o.left > 0 {
            o.counted = rc;
            o.left -= 1;
        }
        if rounds_on && (o.stack >= 1 || o.left > 0) && o.frames() <= now - o.start {
            o.stack -= o.model.lost;
            if o.stack > 0 {
                o.update_mutator();
                o.counted = rc;
                o.start = now;
            } else {
                o.left = 0;
            }
        }
        if o.stack < 1 && o.left <= 0 {
            self.overcharge = None;
        }
    }
}

/// A Paragon in a saved match: what ParagonTower and its ability behaviours put in the tower's metaData. Times are
/// frames from the save (the match read back has its own clock).
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ParagonSave {
    pub degree: u32,
    /// Frames until its sacrifice ends (activeAt).
    pub inactive: u64,
    /// MagusPerfectusGraveyardStateManager: graveyardManaState and its mana.
    pub graveyard: Option<(u8, f32)>,
    /// SpiritOfTheForest / SpikeParagonDamageZone currentRadius.
    pub zone: Option<f32>,
    /// Overcharge: currentStack, frames since lastStackStartFrame.
    pub overcharge: Option<(i32, i64)>,
    /// Carpet Bomb's rData line.
    pub carpet_line: Option<[[f32; 2]; 2]>,
    /// CreateSequencedTypedTowerCurrentIndex's index.
    pub sentry_next: u32,
    /// ActivateAttackUntillXAttacks is active (Single Out): it is used again on loading.
    pub single_out: bool,
    /// SniperParagonAbilityWeaponBehavior's chargeDamage, frames since startedChargingAt (P-SAVESINGLEOUT).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub single_out_charge: Option<(i32, i64)>,
    /// MultiHookManager's hooks: how long each is still blocked.
    #[serde(default)]
    pub hooks: Vec<i64>,
    /// Frames until morphedUntil / reactivateAt.
    pub metamorphosis: Option<i64>,
    pub rebirth: Option<i64>,
}

/// VERIFIED-DECOMP 58.2 LandProjectile / Process take the waiting target with @0x181c303b0 (get_Item
/// and RemoveAt of Count - 1), QueueProjectile adds at the end: the newest first, the older ones only once the path projectile
/// queues no more. Recording vis_cap_spikeageddon (rt 492): the second pile at (18.1, 49), by the path
/// projectile then, not at the second spot queued (-16.2, 71.3). RRBTD6_NO_ALONGSTACK.
fn along_pop(q: &mut std::collections::VecDeque<[f32; 2]>) -> Option<[f32; 2]> {
    if env_flag!("RRBTD6_NO_ALONGSTACK") {
        return q.pop_front();
    }
    q.pop_back()
}

/// The model's own line, (-100, -75) to (100, 75) in the game's coordinates; the clone's y is the other way round
/// (P-CARPETSTART: recording visual/vis_carpet rt 593, the first bomb at (-105.38, -78.16) in the game's).
fn carpet_default() -> [[f32; 2]; 2] {
    if env_flag!("RRBTD6_NO_CARPETSTART") { [[-100.0, -75.0], [100.0, 75.0]] } else { [[-100.0, 75.0], [100.0, -75.0]] }
}

impl Game {
    /// VERIFIED-DECOMP 58.2 GetSaveMetaData of ParagonTower (@0x181081c60: the investments, whose degree is kept here,
    /// and activeAt), Overcharge (@0x18117d400), ArcaneMetamorphosis (@0x1811478e0), PhoenixRebirth (@0x181180a50),
    /// CarpetBombAbility (@0x18114e050, only its line), CreateSequencedTypedTowerCurrentIndex (@0x180f95160), MagusPerfectusGraveyardStateManager (@0x181064fc0),
    /// SpikeParagonDamageZone (@0x1810c36c0). PrimordialWrath (@0x1811836d0) keeps its depletionTimer but not that it is
    /// on, and Spikeageddon nothing: a match read back has the Wrath off and no mines or bombers under way.
    pub(crate) fn paragon_save(&self, t: usize) -> Option<ParagonSave> {
        let (tw, now) = (&self.towers[t], self.sim_elapsed as i64);
        let (degree, tier) = tw.paragon.as_ref()?;
        Some(ParagonSave {
            degree: *degree,
            inactive: tw.paragon_active_at.saturating_sub(self.sim_elapsed),
            graveyard: tier.magus.as_ref().map(|_| (tw.magus_state, tw.magus_pool)),
            zone: tw.spirit_v.as_ref().map(|v| v.0),
            overcharge: tw.pab.overcharge.as_ref().filter(|o| o.stack > 0).map(|o| (o.stack, now - o.start)),
            carpet_line: tw.pab.carpet_line,
            sentry_next: tw.pab.sentry_next,
            single_out: tw.temp.iter().any(|x| x.until),
            single_out_charge: tw.pab.single_out.filter(|o| o.firing && !env_flag!("RRBTD6_NO_SAVESINGLEOUT")).filter(|o| {
                tier.abilities.iter().flat_map(|a| &a.activate).flat_map(|x| &x.attacks).flat_map(|a| &a.weapons).find_map(|w| w.single_out.as_ref()).is_some_and(|m| o.damage != m.base)
            }).map(|o| (o.damage, now - o.since)),
            hooks: tw.pab.hooks.iter().map(|h| (h - now).dmax(0)).collect(),
            metamorphosis: tw.pab.metamorphosis.as_ref().map(|m| m.1 - now),
            rebirth: tw.pab.rebirth.as_ref().map(|r| r.1 - now),
        })
    }

    /// Tower `t` of a saved match, a tier 5 so far, is its Paragon again (ParagonTower.SetSaveMetaData 58.2
    /// @0x181084000, UpdateDegree). False: this game's data has none.
    pub(crate) fn paragon_restore(&mut self, t: usize, s: &ParagonSave) -> bool {
        let Some(pdef) = self.tower_tiers[self.towers[t].def].as_ref().and_then(|x| x.paragon.clone()) else { return false };
        let now = self.sim_elapsed as i64;
        self.make_paragon(t, &pdef, s.degree.dmax(1), self.sim_elapsed + s.inactive, 0.0);
        self.towers[t].paragon_first = self.sim_elapsed;
        if let (Some((state, pool)), Some(m)) = (s.graveyard, pdef.tier.magus.as_ref()) {
            self.towers[t].magus_pool = pool;
            if state < 3 {
                self.magus_switch(t, state, m);
            }
        }
        if let (Some(r), Some(v)) = (s.zone, self.towers[t].spirit_v.as_mut()) {
            v.0 = r;
        }
        self.towers[t].pab.carpet_line = s.carpet_line;
        self.towers[t].pab.sentry_next = s.sentry_next;
        // (MultiHookManager.SetSaveMetaData 58.2 @0x181077da0.)
        self.towers[t].pab.hooks = s.hooks.iter().map(|h| h + now).collect();
        // (Overcharge.SetSaveMetaData 58.2 @0x18117d7a0: with stacks left it runs Activate, whose mutator is made with
        // every stack, then puts currentStack and lastStackStartFrame back.)
        if let Some((stack, since)) = s.overcharge {
            if let Some(model) = pdef.tier.abilities.iter().find_map(|a| a.overcharge.clone()) {
                let mut o = OverchargeState { stack: model.stacks, start: now, mult: 1.0, left: 0, counted: i64::MIN, model };
                o.update_mutator();
                (o.stack, o.start) = (stack, now - since);
                self.towers[t].pab.overcharge = Some(o);
            }
        }
        true
    }

    /// LateSetSaveMetaData, once its Dark Phoenix is back: ArcaneMetamorphosis (58.2 @0x181147ae0) Morphs again while
    /// morphedUntil is ahead, PhoenixRebirth (@0x181180d20) suspends the phoenix until reactivateAt.
    pub(crate) fn paragon_restore_late(&mut self, t: usize, s: &ParagonSave) {
        let now = self.sim_elapsed as i64;
        let Some(tier) = self.towers[t].paragon.as_ref().map(|p| p.1.clone()) else { return };
        // ActivateAttackUntillXAttacks.SetSaveMetaData (58.2 @0x18113eb40): Activate again, a new charge.
        if s.single_out {
            let mut slot = 0;
            for x in tier.abilities.iter().flat_map(|a| &a.activate) {
                for at in &x.attacks {
                    if x.until_attacks > 0 {
                        self.towers[t].temp.push(TempAttack {
                            attack: at.clone(), frames_left: f32::INFINITY, one_shot: false, pauses: x.turn_off_existing, delay: 0.0,
                            now: false, counted: None, round_end: x.end_on_round_end, until: true, once: false, slot,
                            made: self.sim_elapsed,
                            count_first: false,
                        });
                    }
                    slot += at.weapons.len();
                }
            }
            // VERIFIED-DECOMP P-SAVESINGLEOUT: SniperParagonAbilityWeaponBehavior.GetSaveMetaData (58.2 @0x180fb6bb0) keeps
            // chargeDamage and startedChargingAt only once the charge is over and the shot waits for a Target (isFiring, more than
            // the base damage); SetSaveMetaData (@0x180fb7cb0), after the ability's own Activate, puts both back with isCharging on,
            // so the damage goes on up until Process ends the charge again. RRBTD6_NO_SAVESINGLEOUT: a new charge.
            if let Some((damage, since)) = s.single_out_charge.filter(|_| !env_flag!("RRBTD6_NO_SAVESINGLEOUT")) {
                self.towers[t].pab.single_out = Some(SingleOutState { since: now - since, damage, charging: true, firing: false, aim: None });
            }
        }
        let Some(ph) = self.dark_phoenix(t).map(|p| self.towers[p].id) else { return };
        if let Some(left) = s.metamorphosis.filter(|l| *l > 0) {
            if let Some(model) = tier.abilities.iter().find_map(|a| a.metamorphosis.clone()) {
                self.towers[t].pab.metamorphosis = Some((model, now + left));
                if let Some(m) = &tier.magus {
                    self.magus_switch(t, 2, m);
                }
                self.tower_suspend(ph);
            }
        }
        if let Some(left) = s.rebirth {
            if let Some(model) = tier.abilities.iter().find_map(|a| a.rebirth.clone()) {
                self.towers[t].pab.rebirth = Some((model, now + left));
                self.tower_suspend(ph);
            }
        }
    }

    /// VERIFIED-DECOMP 58.2 P-SINGLEOUT, SniperParagonAbilityWeaponBehavior.GetSingleOutTarget (@0x180fb6c70): the
    /// first of Attack.GetTargets (TargetStrong) that isn't immune to Military towers; it is the attack's Target.
    fn single_out_target(&mut self, t: usize, at: &crate::data::Attack) {
        let buff = self.buffs.get(t).cloned().unwrap_or_default();
        let (ap, id) = (self.attack_pos(t), self.towers[t].id);
        let (range, camo, no_moab) = (buff.attack_range(at), at.camo || buff.camo, attack_no_moab(at));
        let spot = |g: &Game, b: &Bloon| g.visible_spot(b, ap, range, camo, no_moab, at).map(|x| x.1);
        let ok = |g: &Game, b: &Bloon| b.hp > 0 && !g.bloon_nontarget(b) && !g.boss_set_immune(b.id, id) && g.attack_filters_ok(at, b) && spot(g, b).is_some();
        let found = self.strong_target_from(ap, range, &ok, true)
            .and_then(|i| self.bloons.iter().find(|b| b.id == i))
            .and_then(|b| spot(self, b).map(|q| (b.id, [q[0] - b.pos[0], q[1] - b.pos[1]])));
        match found {
            Some(h) => { self.towers[t].rot_held.insert(at.model_name.clone(), h); }
            None => { self.towers[t].rot_held.remove(&at.model_name); }
        }
    }

    /// SniperParagonAbilityWeaponBehavior.CanFire (@0x180fb6760), which Weapon.Process (@0x180f41f80) asks before its
    /// cooldown and Attack.FindTarget: the first call starts the charge at baseShootingDamage and takes the Target; once
    /// the charge is over (`single_out_process`) a call puts the damage on the shot (SingleOutProjectileMutator
    /// @0x180fb64a0), and from the next one it fires while the Target is valid, at the Strong bloon found then.
    /// No recording has it used (rerecord_58_2.txt). RRBTD6_NO_SINGLEOUT: no charge, the shot at once for nothing.
    pub(super) fn single_out_can_fire(&mut self, t: usize, at: &crate::data::Attack) -> bool {
        if env_flag!("RRBTD6_NO_SINGLEOUT") {
            return true;
        }
        let Some(model) = at.weapons.iter().find_map(|w| w.single_out.as_ref()) else { return true };
        let Some(mut st) = self.towers[t].pab.single_out else {
            self.towers[t].pab.single_out = Some(SingleOutState { since: self.sim_elapsed as i64, damage: model.base, charging: true, firing: false, aim: None });
            self.towers[t].set_anim(model.anim, self.sim_elapsed);
            self.named_sound(t, "SniperParagonAbilityWeaponBehavior.chargeSound", Room::plain("SniperChargeSounds", 1));
            self.single_out_target(t, at);
            return false;
        };
        if st.charging {
            return false;
        }
        if st.firing {
            let held = self.towers[t].rot_held.get(&at.model_name).map(|h| h.0);
            return held.is_some_and(|id| self.bloons.iter().any(|b| b.id == id && b.hp > 0));
        }
        st.firing = true;
        self.towers[t].pab.single_out = Some(st);
        self.single_out_rate(t);
        for w in self.towers[t].temp.iter_mut().filter(|x| x.until).flat_map(|x| &mut x.attack.weapons) {
            w.projectile.damage = st.damage as f32;
            // (Collide doesn't ask the projectile's damage modifiers.)
            w.projectile.tag_mods.clear();
        }
        false
    }

    /// VERIFIED-DECOMP 58.2 P-SINGLEOUTRATE: the charged damage is a mutator on the whole tower: CanFire (@0x180fb6760) puts it on with
    /// Tower.AddParagonMutator as the charge is over, ProjectilesCreated (@0x180fb7be0) takes it off (Mutable.RemoveMutatorsById) as the
    /// shot leaves. Each is a new model, so the gun's rate is worked out there (LeakDangerAttackSpeed.GetRate @0x180fa0dc0) with the first
    /// bloon where it is then. Recording va_SniperMonkey_paragon rt 901 / 902, `Q leak 7.5 5.9065676`, `7.5 5.901324`: 451 frames
    /// become 354, so the gun, last fired at 575, does so again at 929; ours at 1026. RRBTD6_NO_SINGLEOUTRATE.
    fn single_out_rate(&mut self, t: usize) {
        if env_flag!("RRBTD6_NO_SINGLEOUTRATE") {
            return;
        }
        let before = self.danger;
        self.compute_danger();
        self.towers[t].leak_rate = Some((self.sim_elapsed, self.danger));
        self.danger = before;
    }

    /// SniperParagonAbilityWeaponBehavior.Process (@0x180fb71b0), after its weapon's: the damage goes up by
    /// (int)(base x damageIncreasePerSecondPercentage / 60) a frame; from minimumShootingDelay on the charge ends as the
    /// Target is gone (another taken), is maximumPercentageThroughMapBeforeFiring along, has been charged at for over
    /// maximumShotingDelay, would be popped whole, or is a boss whose next skull the damage reaches.
    /// The weapon that charges and its target's place, while it has one. Display only.
    pub(super) fn single_out_aim(&self, t: usize) -> Option<(&crate::data::Weapon, [f32; 2])> {
        let tw = &self.towers[t];
        tw.pab.single_out.as_ref()?;
        let at = &tw.temp.iter().find(|x| x.until)?.attack;
        let held = tw.rot_held.get(&at.model_name)?.0;
        let b = self.bloons.iter().find(|b| b.id == held && b.hp > 0)?;
        // (Not where it has moved to since: real va_SniperMonkey_paragon 750, the reticle at -61.18 and the bloon at -60.18.)
        let to = tw.pab.single_out.as_ref().and_then(|s| s.aim).unwrap_or(b.pos);
        Some((at.weapons.iter().find(|w| w.single_out.is_some())?, to))
    }

    pub(super) fn single_out_process(&mut self, t: usize) {
        let Some(at) = self.towers[t].temp.iter().find(|x| x.until).map(|x| x.attack.clone()) else {
            self.towers[t].pab.single_out = None;
            return;
        };
        let Some(model) = at.weapons.iter().find_map(|w| w.single_out.as_ref()) else { return };
        // (ProjectilesCreated @0x180fb7be0: all back to the start.)
        if self.towers[t].weapons.len() >= at.weapons.len() && self.towers[t].pab.single_out.is_some_and(|s| s.firing) {
            let extra: usize = self.towers[t].temp.iter().rev().take_while(|x| !x.until).map(|x| x.attack.weapons.len()).sum();
            let k = self.towers[t].weapons.len().checked_sub(extra + 1);
            if k.is_some_and(|k| self.towers[t].weapons[k].last != NEVER) {
                self.towers[t].pab.single_out = None;
                self.stop_group(Room::plain("SniperChargeSounds", 1));
                self.single_out_rate(t);
                return;
            }
        }
        let Some(mut st) = self.towers[t].pab.single_out else { return };
        if st.charging {
            st.damage = st.damage.saturating_add((model.base as f32 * model.per_second * (1.0 / 60.0)) as i32);
        }
        let held = self.towers[t].rot_held.get(&at.model_name).map(|h| h.0);
        st.aim = held.and_then(|h| self.bloons.iter().find(|b| b.id == h && b.hp > 0)).map(|b| b.pos);
        let took = self.sim_elapsed as i64 - st.since;
        if took >= (model.min * 60.0) as i64 {
            let id = self.towers[t].id;
            match held.and_then(|h| self.bloons.iter().position(|b| b.id == h && b.hp > 0)).filter(|&i| !self.boss_set_immune(self.bloons[i].id, id)) {
                None => {
                    self.single_out_target(t, &at);
                    st.charging = false;
                }
                Some(i) => {
                    let skull = self.boss_game.as_ref().filter(|bg| bg.current.is_some_and(|c| c.0 == self.bloons[i].id)).and_then(|bg| {
                        let armour: i32 = bg.armour.iter().map(|a| a.hp).sum();
                        bg.triggers.first().map(|x| x.damage_until_next(self.bloons[i].hp as i32).saturating_add(armour))
                    });
                    if self.perc_through_map(&self.bloons[i]) >= model.max_perc
                        || took > (model.max * 60.0) as i64
                        || skull.is_some_and(|d| d <= st.damage)
                        || self.total_bloon_health(i) <= st.damage
                    {
                        st.charging = false;
                    }
                }
            }
        }
        self.towers[t].pab.single_out = Some(st);
    }

    /// The Activate of a Paragon's own ability behaviours.
    pub(super) fn paragon_ability(&mut self, t: usize, a: &crate::data::Ability) {
        // VERIFIED-DECOMP 58.2 Overcharge.Activate (@0x18117d340): lastStackStartFrame = Simulation.time,
        // currentStack = maxStacks, UpdateMutator. RRBTD6_NO_OVERCHARGE. (Recording
        // update58/boomerang_paragon_auto_r40: used after rt 2760, the 180-frame press at 63, then 70 /
        // 77 / 86 / 96 from rt 2940 / 3120 / 3299 / 3479.)
        if let Some(model) = a.overcharge.clone().filter(|_| !env_flag!("RRBTD6_NO_OVERCHARGE")) {
            let mut o = OverchargeState { stack: model.stacks, start: self.sim_elapsed as i64, mult: 1.0, left: 0, counted: i64::MIN, model };
            o.update_mutator();
            self.towers[t].pab.overcharge = Some(o);
        }
        if let Some(model) = a.spikeageddon.clone().filter(|_| !env_flag!("RRBTD6_NO_SPIKEAGEDDON")) {
            let st = self.towers[t].pab.spikeageddon.get_or_insert_with(|| SpikeageddonState { model: model.clone(), pending: false, projs: Vec::new() });
            st.model = model;
            self.spikeageddon_start(t);
        }
        if let Some(model) = a.primordial.clone().filter(|_| !env_flag!("RRBTD6_NO_PRIMORDIAL")) {
            self.primordial_toggle(t, model);
        }
        if let Some(model) = a.metamorphosis.clone().filter(|_| !env_flag!("RRBTD6_NO_METAMORPHOSIS")) {
            self.metamorphosis_start(t, model);
        }
        if let Some(model) = a.rebirth.clone().filter(|_| !env_flag!("RRBTD6_NO_REBIRTH")) {
            self.rebirth_start(t, model);
        }
        if let Some(model) = a.carpet.clone().filter(|m| m.count > 0.0 && !m.eject.is_empty() && !env_flag!("RRBTD6_NO_CARPETBOMB")) {
            self.carpet_start(t, model);
        }
        if let Some(model) = a.sentry_place.clone().filter(|_| !env_flag!("RRBTD6_NO_SENTRYPARAGON")) {
            self.sentry_place(t, &model);
        }
    }

    /// VERIFIED-DECOMP P-SENTRYPARAGON, the Engineer Paragon's ability: ActivateAttackCreateTowerPlacement.Activate
    /// (58.2 @0x181139f70) unpauses its attack, clears each weapon's lastEmission and runs Weapon.Process, then
    /// pauses it: one shot at the supplied position (TargetSuppliedPosition @0x181130280), the tower turned to it.
    /// The attack's offsetX is not the shot's (useAttackPosition off). CreateSequencedTypedTowerCurrentIndex.
    /// ProjectilesCreated (@0x180f95300) gives it the towers' currentIndex % their count, then + 1; where it lands
    /// CreateTowersInSequence (@0x180fafd20) makes that tower (see `subs` in `step`). Recordings
    /// update58/engineer_paragon_auto_r40, bad/engineer_paragon_bad: thrown at rt 1260 to (0, 0), the tower at
    /// 71.991936, sentry 1575 there at 1304; the next at 2460 / 2504. RRBTD6_NO_SENTRYPARAGON.
    fn sentry_place(&mut self, t: usize, model: &crate::data::SentryPlace) {
        let (to, at, z) = (self.towers[t].pab.sentry_at.unwrap_or([0.0; 2]), self.towers[t].pos, self.stand_z(self.towers[t].pos));
        let from = [at[0], aim_origin_y(at[1], z, DISPLAY_TOWER_HEIGHT)];
        let rot = RAD2DEG * crt_atan2(to[0] - from[0], up_from(to[1], from[1]));
        let throw_rt = self.round_clock;
        let tw = &mut self.towers[t];
        // (Display only: what stands on the tower turns with it until it aims again; real va_EngineerMonkey_paragon 721, legs 180 -> 108,
        // body 240.7 -> 168.7.)
        let turn = (rot - tw.pab.hull_rot.unwrap_or(0.0)) * DEG2RAD;
        tw.pab.hull_rot = Some(rot);
        for a in &mut tw.aims {
            a.0 += turn;
        }
        tw.pab.body_turn = Some((tw.aim, turn));
        tw.game_rot = Some(rot);
        tw.angle = (rot - 90.0) * DEG2RAD;
        let (tiers, owner) = (tw.tiers, tw.id);
        // (Its ActivateAttackCreateTowerPlacement weapon's throw, after the tower's own weapons: `W 393 3 1260`.)
        let slot = tw.weapons.len();
        tw.takedown_throws.push((slot, throw_rt));
        let k = tw.pab.sentry_next;
        tw.pab.sentry_next = k.wrapping_add(1);
        let kinds = model.projectile.create_tower.len().max(1);
        let mut proj = model.projectile.clone();
        if let Some(Some(d)) = model.displays.get(k as usize % kinds) {
            proj.display = Some(d.clone());
        }
        let start = self.projectiles.len();
        (self.emit_rot, self.emit_z) = (Some(rot), z);
        self.emit(&Origin::Tower, at, (rot - 90.0) * DEG2RAD, &model.emission, &proj, None, tiers, owner);
        (self.emit_rot, self.emit_z) = (None, 0.0);
        // (Made between frames: at the tower at rt 1260 / 2460, a frame along at 1261 / 2461.)
        let now = self.sim_elapsed;
        let speed = proj.arrive.as_ref().map_or(160.0, |a| a.alt_speed);
        for pr in &mut self.projectiles[start..] {
            (pr.pos, pr.vel, pr.grot, pr.typed) = (at, [0.0; 2], Some(rot), Some(k as usize % kinds));
            let (dx, dy) = (to[0] - at[0], to[1] - at[1]);
            // VERIFIED-DECOMP P-SENTRYPLACEZ: ApplyCustomInputData (58.2 @0x18113a1d0) gives the weapon's supplier the point at z 0,
            // and ArriveAtTarget.SetTarget (@0x180fa6f60) times the throw by the 3D distance, so from higher ground it takes longer:
            // recording cov_paragons/cov_par_engineermonkey_mid rt 858-901, from 27.9 up. RRBTD6_NO_SENTRYPLACEZ.
            let tz = if env_flag!("RRBTD6_NO_SENTRYPLACEZ") { z } else { 0.0 };
            let take = (dx * dx + dy * dy + (z - tz) * (z - tz)).sqrt() / speed;
            let mut n = (take * FPS).floor().dmax(1.0);
            while (n * (1.0f32 / 60.0)) / take < 1.0 {
                n += 1.0;
            }
            pr.point_target = Some(to);
            (pr.arrive_at, pr.arrive_z0, pr.arrive_tz, pr.arrive_time) = (Some((now, at, to)), z, tz, take);
            (pr.moving, pr.frames_left) = (n + 1.0, n);
        }
        // P-SENTRYPLACEFRAC: the ability's weapon stays the same one, so what its shots' pierce has over (Weapon.fractionalPierce, as
        // every weapon's in `step`) counts on from one use to the next: recordings cov_paragons/cov_par_engineermonkey_low rt 954 /
        // 1840 / 2726, thrown sentries at 3.5, 4.5, 3.5; _mid 6.5, 7.5, 6.5, 7.5. VERIFIED-DECOMP ActivateAttackCreateTowerPlacement.Initialise 58.2 @0x18113ac00, Activate @0x181139f70. RRBTD6_NO_SENTRYPLACEFRAC.
        if !env_flag!("RRBTD6_NO_SENTRYPLACEFRAC") {
            for p in start..self.projectiles.len() {
                let pr = &mut self.projectiles[p];
                if pr.pierce.is_finite() && pr.pierce < 1e6 {
                    let f = (pr.pierce - (pr.pierce as i32) as f32) + self.towers[t].pab.sentry_frac;
                    self.towers[t].pab.sentry_frac = f;
                    if 1.0 <= f {
                        self.towers[t].pab.sentry_frac = f - 1.0;
                        pr.pierce += 1.0;
                    }
                }
            }
        }
    }

    /// The Navarch's hooks are its TargetGrapplable attacks' Weapons (MultiHookManager.UpdateHooks 58.2
    /// @0x181077ed0), free while Weapon.blockEmissionUntil <= Simulation.time: which one `attack` has, how many.
    fn grapple_weapon(&self, t: usize, attack: &crate::data::Attack) -> Option<(usize, usize)> {
        attack.grapple.as_ref()?;
        if env_flag!("RRBTD6_NO_HOOKBOOK") {
            return None;
        }
        let tier = self.tier(t)?;
        let mut names = tier.attacks.iter().filter(|a| a.grapple.is_some()).map(|a| &a.model_name);
        let k = names.position(|n| *n == attack.model_name)?;
        Some((k, k + 1 + names.count()))
    }

    /// TargetGrapplable.GetHooksRequired (58.2 @0x1811164e0).
    pub(super) fn hooks_required(&self, g: &crate::data::Takedown, kind: usize) -> usize {
        let has = |x: &str| self.defs[kind].tags.iter().any(|y| y == x);
        (if has("Zomg") { g.zomg } else if has("Bad") || has("Miniboss") { g.bad } else { 1 }) as usize
    }

    /// Weapon.Process (58.2 @0x180f41f80): nothing while blockEmissionUntil is ahead.
    pub(super) fn hook_blocked(&self, t: usize, attack: &crate::data::Attack) -> bool {
        self.grapple_weapon(t, attack).is_some_and(|(k, _)| self.towers[t].pab.hooks.get(k).is_some_and(|&x| x > self.sim_elapsed as i64))
    }

    /// VERIFIED-DECOMP P-HOOKBOOK: MultiHookManager.CanFireAtBloon (58.2 @0x1810773f0), in TargetGrapplable
    /// .FilterBloon (@0x181116400): false with fewer hooks free than the bloon needs. RRBTD6_NO_HOOKBOOK.
    pub(super) fn hooks_short(&self, t: usize, attack: &crate::data::Attack, kind: usize) -> bool {
        let (Some(g), Some((_, n))) = (attack.grapple.as_ref(), self.grapple_weapon(t, attack)) else { return false };
        let now = self.sim_elapsed as i64;
        let used = self.towers[t].pab.hooks.iter().filter(|&&x| x > now).count();
        self.hooks_required(g, kind) > n.saturating_sub(used)
    }

    /// TargetGrapplable.GetTarget (58.2 @0x1811165c0): of the bloons its filter lets through, First's order, the
    /// first with the highest BloonModel.danger.
    pub(super) fn grapple_target(&self, t: usize, attack: &crate::data::Attack, pos: [f32; 2], range: f32, camo: bool) -> Option<(u64, [f32; 2])> {
        self.grapple_weapon(t, attack)?;
        let no_moab = attack_no_moab(attack);
        let ok = |g: &Game, b: &Bloon| b.hp > 0 && !g.bloon_nontarget(b) && g.visible_spot(b, pos, range, camo, no_moab, attack).is_some();
        let mut best: Option<(f32, u64, [f32; 2])> = None;
        for id in self.first_targets_from(pos, range, camo, &ok) {
            let Some(b) = self.bloons.iter().find(|b| b.id == id) else { continue };
            let danger = self.defs[b.kind].danger;
            if danger > best.map_or(0.0, |x| x.0) {
                best = Some((danger, id, b.pos));
            }
        }
        best.map(|b| (b.1, b.2))
    }

    /// VERIFIED-DECOMP P-HOOKBOOK: GrappleEmission.Emit (58.2 @0x180f32a90) -> MultiHookManager
    /// .SetHooksNoLongerAvailable (@0x1810778f0): the first free hooks the bloon needs are held for good (999999999)
    /// and every other free one for minTimeBetweenHooksFrames (60); once it takes the last free ones all of them come
    /// back together, reloadTimeFrames (600) + the time to reel it in ((distance - destroyBloonRadius 6) /
    /// TravelTowardsEmitTower's 2.5 a frame) later. Recording bad/bucc_paragon_bad: Grapple1 at rt 958 (a DDT),
    /// Grapple2 at 1018 and Grapple4 at 1078 (a ZOMG, two hooks, each).
    pub(super) fn book_hooks(&mut self, t: usize, attack: &crate::data::Attack, kind: usize, from: [f32; 2], at: [f32; 2]) {
        let (Some(g), Some((_, n))) = (attack.grapple.as_ref(), self.grapple_weapon(t, attack)) else { return };
        let (need, now) = (self.hooks_required(g, kind), self.sim_elapsed as i64);
        let hooks = &mut self.towers[t].pab.hooks;
        hooks.resize(n, 0);
        let free: Vec<usize> = (0..n).filter(|&k| hooks[k] <= now).collect();
        if need == free.len() {
            let (dx, dy) = (at[0] - from[0], at[1] - from[1]);
            let reel = (((dx * dx + dy * dy).sqrt() - 6.0) / 2.5) as i64;
            hooks.fill(now + 600 + reel);
        } else {
            for (i, &k) in free.iter().enumerate() {
                hooks[k] = if i < need { 999_999_999 } else { now + 60 };
            }
        }
    }

    /// The next tower ability `name` makes, for SubTowerDeployInput's placement mode (EnterInputMode 58.2
    /// @0x180e11750 -> InputManager.EnterPlacementMode with it).
    pub fn ability_places(&self, name: &str) -> Option<std::sync::Arc<crate::data::SubTowerSpec>> {
        self.ability_towers().into_iter().find_map(|t| {
            let s = self.tier(t)?.abilities.iter().find(|a| a.name == name)?.sentry_place.as_ref()?;
            let n = s.projectile.create_tower.len();
            s.projectile.create_tower.get(self.towers[t].pab.sentry_next as usize % n.max(1)).cloned()
        })
    }

    /// The Engineer Paragon's Sentry icon: the next sentry's (display). CreateTowersInSequenceAbilityIcon.GetAbilityIcon
    /// (VERIFIED-DECOMP 58.2 @0x181158fc0): icons[current index % the sequence's towers].
    pub fn next_sentry_icon<'a>(&self, t: usize, a: &'a crate::data::Ability) -> Option<&'a str> {
        let s = a.sentry_place.as_ref()?;
        let next = self.towers[t].pab.sentry_next as usize % s.projectile.create_tower.len().max(1);
        s.icons.get(next)?.as_deref().filter(|n| !n.is_empty())
    }

    /// Placement mode takes `p` for ability `name` (true for one that places nothing).
    pub fn ability_place_ok(&self, name: &str, p: [f32; 2]) -> bool {
        self.ability_places(name).is_none_or(|s| self.sub_can_stand(&s, p))
    }

    /// VERIFIED-DECOMP 58.2 MagusPerfectusGraveyardStateManager.get_DarkPhoenix (@0x181067240; PhoenixRebirth's own
    /// @0x1811815c0): the paragon's child tower that is its Dark Phoenix.
    pub(super) fn dark_phoenix(&self, t: usize) -> Option<usize> {
        let id = self.towers[t].id;
        self.towers.iter().position(|w| w.sub.as_ref().is_some_and(|s| s.parent == id && s.spec.id == "DarkPhoenix"))
    }

    /// VERIFIED-DECOMP 58.2 ArcaneMetamorphosis.CanUseAbility (@0x181147750): not morphed, AvailableMana at
    /// manaPerSecond or more, and a Dark Phoenix that isn't suspended (Tower +0xbc). PhoenixRebirth.CanUseAbility
    /// (@0x1811809e0): such a phoenix.
    fn magus_can_use(&self, t: usize, a: &crate::data::Ability) -> bool {
        let phoenix = || self.dark_phoenix(t).is_some_and(|p| !self.towers[p].suspended);
        if let Some(m) = a.metamorphosis.as_ref().filter(|_| !env_flag!("RRBTD6_NO_METAMORPHOSIS")) {
            return self.towers[t].pab.metamorphosis.is_none() && self.towers[t].magus_pool as i32 >= m.mana && phoenix();
        }
        a.rebirth.is_none() || env_flag!("RRBTD6_NO_REBIRTH") || phoenix()
    }

    /// VERIFIED-DECOMP 58.2 ArcaneMetamorphosis.IsActive (@0x181147a20): morphed, without a phoenix, or with it
    /// suspended. PhoenixRebirth.IsActive (@0x181180cb0): with it suspended.
    pub(super) fn magus_ability_active(&self, t: usize, a: &crate::data::Ability) -> bool {
        let phoenix = || self.dark_phoenix(t).map(|p| self.towers[p].suspended);
        (a.metamorphosis.is_some() && !env_flag!("RRBTD6_NO_METAMORPHOSIS") && (self.towers[t].pab.metamorphosis.is_some() || phoenix().unwrap_or(true)))
            || (a.rebirth.is_some() && !env_flag!("RRBTD6_NO_REBIRTH") && phoenix().unwrap_or(false))
    }

    /// VERIFIED-DECOMP 58.2 IncreaseAttackSpeedWhileAttacking.OnProjectilesCreated (@0x18105e850), once per
    /// emission: framesUntilReset = maxTimeInFramesWithoutAttacking, one more stack up to maxStacks, UpdateRate
    /// (@0x18105ea50: the old stack's mutator off the tower and its sub-towers, the new one, stack x
    /// increasePerAttack, on). A sub-tower made later has none until the next change. True if the rate changed.
    /// Recordings pending/bad/druid_paragon_bad (30 -> 29 at rt 246, 27 at 275 ... 15) and update58/
    /// druid_paragon_auto_r40 (rt 180, off at 211). RRBTD6_NO_ATTACKSTACK.
    /// VERIFIED-DECOMP P-STACKKEPT: a Paragon keeps its tower's Attack of the same name (AddBehaviorsOrUpdateModels 58.2
    /// @0x1812735f0), so that one is before the stack's behaviour in the process list and the Paragon's new ones after it: at
    /// a kept Attack's throw (`kept`) the stack's Process of that frame is still to come. Recording _zz_ph2/
    /// cov_par_druid_high: off 30 frames after each throw of the main attack (1525 -> 1555, just before the Spawner would
    /// be due at the faster rate), 31 after a Spawner's (868 -> 899). RRBTD6_NO_STACKKEPT.
    pub(super) fn attack_stack_created(&mut self, t: usize, kept: bool) -> bool {
        let Some((per, max, frames)) = self.tier(t).and_then(|tr| tr.attack_stack).filter(|_| !env_flag!("RRBTD6_NO_ATTACKSTACK")) else { return false };
        let (now, kept) = (self.sim_elapsed as u64, kept && !env_flag!("RRBTD6_NO_STACKKEPT"));
        let p = &mut self.towers[t].pab;
        p.stack_frames = frames - kept as i32;
        // (Its throw came before the Process that would have taken the stack off this frame.)
        if kept && p.stack == 0 && p.stack_gone.1 > 0 && p.stack_gone.0 == now {
            p.stack = p.stack_gone.1;
        }
        if max <= p.stack {
            return false;
        }
        p.stack += 1;
        let v = p.stack as f32 * per;
        // (Tower.UpdatedModel for the mutator taken off, if there was one, and the one put on, in this
        // frame before Ability.Process, whose count the clone has taken already.)
        let (n, step) = (if p.stack > 1 { 2 } else { 1 }, p.cd_step);
        self.attack_stack_set(t, v, n, step);
        let id = self.towers[t].id;
        if self.towers.iter().any(|w| w.sub.as_ref().is_some_and(|s| s.parent == id)) {
            let raw = self.compute_buffs_raw(&self.support_sources(), None);
            for o in (0..self.towers.len()).filter(|&o| self.towers[o].sub.as_ref().is_some_and(|s| s.parent == id)) {
                if let (Some(b), Some(r)) = (self.buffs.get_mut(o), raw.get(o)) {
                    b.rate_mult = r.rate_mult;
                }
            }
        }
        true
    }

    /// VERIFIED-DECOMP 58.2 IncreaseAttackSpeedWhileAttacking.Process (@0x18105e8a0), before the tower's attacks:
    /// with a mutator on, framesUntilReset counts down; found at 0 (or less) every stack goes.
    pub(super) fn attack_stack_process(&mut self) {
        let now = self.sim_elapsed as u64;
        for t in 0..self.towers.len() {
            let p = &mut self.towers[t].pab;
            if p.stack == 0 {
                continue;
            }
            let was = p.stack_frames;
            p.stack_frames -= 1;
            if was < 1 {
                p.stack_gone = (now, p.stack);
                p.stack = 0;
                self.attack_stack_set(t, 0.0, 1, 0.0);
            }
        }
    }

    /// The stack's mutator on tower `t` and its sub-towers; Ability.UpdatedModel (@0x181127ef0, P-CDREFRAC) puts
    /// each running cooldown at cooldownFrames x (left / cooldownFrames), `n` times, `step` of it taken already.
    fn attack_stack_set(&mut self, t: usize, v: f32, n: u32, step: f32) {
        let id = self.towers[t].id;
        for w in &mut self.towers {
            if w.id == id || w.sub.as_ref().is_some_and(|s| s.parent == id) {
                w.pab.stack_mult = v;
            }
        }
        self.zone_stack(t, self.towers[t].pab.stack as u32);
        let frames: Vec<(String, f32)> = self.tier(t).map(|tr| tr.abilities.iter().map(|a| (a.name.clone(), (a.cooldown * FPS) as i32 as f32)).collect()).unwrap_or_default();
        for (name, nf) in frames.into_iter().filter(|x| x.1 > 0.0) {
            let Some(cd) = self.towers[t].ability_cd.get_mut(&name).filter(|cd| **cd > 0.0) else { continue };
            let mut left = *cd + step;
            for _ in 0..n {
                left = nf * (left / nf);
            }
            *cd = (left - step).dmax(0.0);
        }
    }

    /// The end of VERIFIED-DECOMP 58.2 MagusPerfectusGraveyardStateManager.Process (@0x181065e50), every frame:
    /// UpdatePhoenixAttackState (@0x181066b60), the Dark Phoenix's Attacks paused in Generating and resumed in the
    /// other states, all of them (its Dark Flaming Balls, which take no mana, too), and
    /// UpdateGraveyardFillThreshold (@0x181066830), the rate mutator by how full the graveyard is now.
    /// RRBTD6_NO_PHOENIXPAUSE / RRBTD6_NO_MAGUSFILL (only at a switch, as before).
    pub(super) fn magus_process(&mut self, t: usize, m: &crate::data::Magus) {
        let paused = self.towers[t].magus_state == 1;
        if paused != self.towers[t].pab.phoenix_paused && self.dark_phoenix(t).is_some() && !env_flag!("RRBTD6_NO_PHOENIXPAUSE") {
            self.towers[t].pab.phoenix_paused = paused;
        }
        if m.max > 0 && !env_flag!("RRBTD6_NO_MAGUSFILL") {
            let on = self.towers[t].magus_pool / m.max as f32 >= m.rate_threshold;
            let was = std::mem::replace(&mut self.towers[t].magus_rate, on);
            // VERIFIED-DECOMP P-CDREFRACMAGUS (as P-CDREFRAC): the rate mutator put on or taken off is an UpdatedModel, so Ability.UpdatedModel
            // (58.2 @0x181127ef0) takes the fraction of what the cooldowns have left, before that frame's count. Recording
            // diamondback_defence_elite_t3 rt 2065: the graveyard half full, Phoenix Rebirth's 763 of 1408 left become 763.00006, used at 2828,
            // not 2827. RRBTD6_NO_CDREFRACMAGUS.
            if on != was && !env_flag!("RRBTD6_NO_CDREFRACMAGUS") {
                self.refrac_cooldowns(t);
            }
        }
    }

    /// VERIFIED-DECOMP 58.2 ArcaneMetamorphosis.Activate (@0x1811472b0): the effects on its child towers and the
    /// tower, then Morph(-1) (@0x181147b90): with a Dark Phoenix, displayDegreePaths[degree tier] on the tower (its
    /// look only), morphedUntil = Simulation.time + 60, ArcaneMetamorphosisStarted (@0x181064550: the graveyard to
    /// DrainingOverTime, whose attacks, Flamethrower and Walls of Fire, run instead of the others) and the phoenix
    /// suspended (Tower.Suspend). RRBTD6_NO_METAMORPHOSIS.
    fn metamorphosis_start(&mut self, t: usize, model: std::sync::Arc<crate::data::Metamorphosis>) {
        self.magus_fx(t, &model.phoenix_fx[0], &model.fx[0]);
        if self.towers[t].pab.metamorphosis.is_some() {
            return;
        }
        let Some(ph) = self.dark_phoenix(t) else { return };
        let ph = self.towers[ph].id;
        self.towers[t].pab.metamorphosis = Some((model, self.sim_elapsed as i64 + 60));
        if let Some(m) = self.tier(t).and_then(|tr| tr.magus.clone()) {
            self.magus_switch(t, 2, &m);
        }
        self.tower_suspend(ph);
    }

    /// An effect on each of the paragon's child towers and one on itself.
    fn magus_fx(&mut self, t: usize, child: &Option<String>, own: &Option<String>) {
        let id = self.towers[t].id;
        if let Some(fx) = child {
            // (At the child's own height, the Dark Phoenix's 250: real va_WizardMonkey_paragon 243, 900.)
            let at: Vec<usize> = (0..self.towers.len()).filter(|&w| self.towers[w].sub.as_ref().is_some_and(|s| s.parent == id)).collect();
            for w in at {
                self.fx_once(&Some((fx.clone(), 1.0)), self.towers[w].pos, self.tower_height(w), 0.0);
            }
        }
        if let Some(fx) = own {
            let p = self.towers[t].pos;
            self.place_fx.push((p, fx.clone(), 1.0));
        }
    }

    /// VERIFIED-DECOMP 58.2 ArcaneMetamorphosis.Process (@0x181147e70): morphed, once Simulation.time reaches
    /// morphedUntil: manaPerSecond is taken from the graveyard (ConsumeMana @0x181064930) and morphedUntil is 60
    /// frames on; with less in it, Unmorph (@0x181147fe0): the look off, the graveyard to Generating, the phoenix
    /// back (Tower.Unsuspend), the ending effects and endAnimationState. Not morphed but still
    /// DrainingOverTime: the graveyard to Generating.
    pub(super) fn metamorphosis_step(&mut self) {
        self.metamorphosis_turn(0..self.towers.len());
    }

    /// VERIFIED-DECOMP P-PHXBACKTURN: the paragon's behaviours run in its model's order, the graveyard's manager [7]
    /// (UpdatePhoenixAttackState) before the abilities [13] / [14] that end here, and the Dark Phoenix's own turn
    /// comes after the paragon's: back this frame, it isn't paused until the next, and its Dark Flaming Balls (no
    /// Target asked) go off once. Recordings cov_boss_vortex_elite_t3 rt 3607 (used at 3427), _elite_t5 rt 3705
    /// (3585): eight balls. So both ends are looked at in the phoenix's turn, before it acts. RRBTD6_NO_PHXBACKTURN.
    pub(super) fn phoenix_back_turn(&mut self, ph: usize) {
        let Some(parent) = self.towers[ph].sub.as_ref().filter(|s| s.spec.id == "DarkPhoenix").map(|s| s.parent) else { return };
        if !self.towers[ph].suspended || env_flag!("RRBTD6_NO_PHXBACKTURN") {
            return;
        }
        if let Some(t) = self.towers[..ph].iter().position(|w| w.id == parent) {
            self.metamorphosis_turn(t..t + 1);
            self.rebirth_turn(t..t + 1);
        }
    }

    fn metamorphosis_turn(&mut self, which: std::ops::Range<usize>) {
        let now = self.sim_elapsed as i64;
        for t in which {
            let Some((model, until)) = self.towers[t].pab.metamorphosis.clone() else {
                if self.towers[t].magus_state == 2 {
                    if let Some(m) = self.tier(t).and_then(|tr| tr.magus.clone()) {
                        self.magus_switch(t, 1, &m);
                    }
                }
                continue;
            };
            if now < until {
                continue;
            }
            if self.towers[t].magus_pool as i32 >= model.mana {
                self.towers[t].magus_pool -= model.mana as f32;
                self.towers[t].pab.metamorphosis = Some((model, now + 60));
                continue;
            }
            self.towers[t].pab.metamorphosis = None;
            if let Some(m) = self.tier(t).and_then(|tr| tr.magus.clone()) {
                self.magus_switch(t, 1, &m);
            }
            if let Some(ph) = self.dark_phoenix(t).map(|p| self.towers[p].id) {
                self.tower_set_suspended(ph, false);
            }
            self.magus_fx(t, &model.phoenix_fx[1], &model.fx[1]);
            if model.end_anim >= 0 {
                self.towers[t].set_anim(model.end_anim, self.sim_elapsed);
            }
        }
    }

    /// VERIFIED-DECOMP 58.2 PhoenixRebirth.Activate (@0x181180560): reactivateAt = Simulation.time + (int)(duration x
    /// 60); TriggerManaExplosion (@0x181066790) takes all the mana the graveyard holds; the phoenix's effect, its
    /// Suspend, the tower's effect; projectileExplosionModel through the single emission where the phoenix is.
    /// SpawnZombieZOMGs (@0x181180fa0): with a PathSegment in the paragon's range (PathManager.
    /// GetPathSegmentsInRange), while the mana is over manaPerZombieZOMG and fewer than maxZombieZOMGs are made,
    /// that much less mana and a projectileZOMG at a syncedRandom.Next(0, count) segment, its TravelAlongPath
    /// given that path and distance. RRBTD6_NO_REBIRTH.
    fn rebirth_start(&mut self, t: usize, model: std::sync::Arc<crate::data::Rebirth>) {
        let Some(ph) = self.dark_phoenix(t) else { return };
        let (tiers, owner, pos) = (self.towers[t].tiers, self.towers[t].id, self.towers[t].pos);
        // (TowerModel.range, not the widest attack's: recording wizard_paragon_auto_r40 rt 2459, 49 segments.)
        let range = self.tier(t).map_or(0.0, |tr| tr.range);
        let range = self.buffs.get(t).map_or(range, |b| b.range(range));
        let (ph_id, at) = (self.towers[ph].id, self.towers[ph].pos);
        self.towers[t].pab.rebirth = Some((model.clone(), self.sim_elapsed as i64 + (model.duration * FPS) as i64));
        let mut mana = std::mem::take(&mut self.towers[t].magus_pool) as i32;
        // (ConsumeMana @0x181064930 with its text: textDisplayPrefab for 2 s, "-" and the mana, where there is any.)
        if mana > 0 {
            self.text_fx.push((pos, "MagusTextFloat".into(), format!("-{mana}"), 2.0, 0.0));
        }
        if let Some(fx) = &model.phoenix_fx[0] {
            self.fx_once(&Some((fx.clone(), 1.0)), at, self.tower_height(ph), 0.0);
        }
        self.tower_suspend(ph_id);
        if let Some(fx) = &model.fx {
            self.place_fx.push((pos, fx.clone(), 1.0));
        }
        self.emit(&Origin::Tower, at, 0.0, &model.emission, &model.explosion, None, tiers, owner);
        let segs = self.segments_within(pos, range);
        if segs.is_empty() {
            return;
        }
        for _ in 0..model.max {
            if mana <= model.mana {
                break;
            }
            mana -= model.mana;
            let (k, s) = segs[self.synced_range(0, segs.len() as i32) as usize];
            let p = self.track_segs[k as usize][s];
            let Some(d) = self.seg_span(k as usize, s).map(|x| x.0) else { continue };
            let start = self.projectiles.len();
            self.emit(&Origin::Tower, p, 0.0, &model.emission, &model.zomg, None, tiers, owner);
            self.put_on_path(start, p, k, d);
        }
    }

    /// The projectiles from `start` on stand at `p`, their TravelAlongPath on path `k` at distance `d`.
    fn put_on_path(&mut self, start: usize, p: [f32; 2], k: u8, d: f32) {
        for pr in &mut self.projectiles[start..] {
            (pr.pos, pr.prev, pr.vel) = (p, p, [0.0; 2]);
            // (P-ORPHANROT, undead.)
            pr.orphan = true;
            pr.orphan_rot = Some(super::spot_rot([p[0], p[1]]));
            pr.on_track = Some((k, d));
            pr.track_off = [0.0; 2];
            if let Some(tt) = &pr.spec.track_travel {
                pr.frames_left = tt.lifespan_frames();
            }
        }
    }

    /// VERIFIED-DECOMP 58.2 PhoenixRebirth.Process (@0x181180de0): once Simulation.time reaches reactivateAt the
    /// phoenix is back (Tower.Unsuspend) with its ending effect.
    pub(super) fn rebirth_step(&mut self) {
        self.rebirth_turn(0..self.towers.len());
    }

    fn rebirth_turn(&mut self, which: std::ops::Range<usize>) {
        let now = self.sim_elapsed as i64;
        for t in which {
            let Some((model, _)) = self.towers[t].pab.rebirth.clone().filter(|r| now >= r.1) else { continue };
            self.towers[t].pab.rebirth = None;
            let Some(ph) = self.dark_phoenix(t) else { continue };
            let (id, at) = (self.towers[ph].id, self.towers[ph].pos);
            self.tower_set_suspended(id, false);
            if let Some(fx) = &model.phoenix_fx[1] {
                self.fx_once(&Some((fx.clone(), 1.0)), at, self.tower_height(ph), 0.0);
            }
        }
    }

    /// VERIFIED-DECOMP 58.2 EmissionAtClosestPathSegment.Emit (@0x180f27ea0): of the path segments in range (the
    /// constant 99999: any) the one nearest `at`; `count` shots made at `at`, their TravelAlongPath on its path
    /// at its distance - i x spacing. RRBTD6_NO_ATCLOSESTPATH (they stay where they are made).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn emit_at_path(&mut self, origin: &Origin, at: [f32; 2], count: u32, spacing: f32, ex: &crate::data::Exhaust, tiers: [u8; 3], owner: u64) {
        let far = |s: &(u8, usize)| {
            let q = self.track_segs[s.0 as usize][s.1];
            (q[0] - at[0]) * (q[0] - at[0]) + (q[1] - at[1]) * (q[1] - at[1])
        };
        let near = self.segments_within(at, 99999.0).into_iter().fold(None, |b: Option<((u8, usize), f32)>, s| {
            let d = far(&s);
            if b.is_none_or(|b| d < b.1) { Some((s, d)) } else { b }
        });
        let Some(((k, s), _)) = near else { return };
        let Some(d) = self.seg_span(k as usize, s).map(|x| x.0) else { return };
        let one = Emission { count: 1, ..ex.emission.clone() };
        for i in 0..count {
            let start = self.projectiles.len();
            // VERIFIED-DECOMP P-PATHINDEX: each goes through BaseEmit with its own place in the emission (58.2 @0x180f27ea0), which its pooled object
            // keeps (as P-NECROINDEX). Recording _bosses_vortex/cov_boss_vortex_elite_t5_trial2: the Magus Perfectus' 80 undead BFBs of rt 2080, 0 1 2 3
            // each, whose objects seed the Sniper Paragon's Shrapnel from rt 2458 on (its targets, 2555). RRBTD6_NO_PATHINDEX.
            self.emit_first = if env_flag!("RRBTD6_NO_PATHINDEX") { 0 } else { i };
            self.emit(origin, at, 0.0, &one, &ex.projectile, None, tiers, owner);
            self.emit_first = 0;
            self.put_on_path(start, at, k, d - i as f32 * spacing);
            // How it lies in its first picture: with useRotation as the expired one did (CreateProjectileOnExpire.Expired 58.2 @0x180fca970), else
            // Emission.GetDirection's (@0x180f2e790) way from the map's middle to it. Real va_WizardMonkey_paragon 840: of each ZOMG's 8 BFBs 4 and 4.
            let made = at[1].datan2(at[0]).to_degrees() + 90.0;
            let lies = ex.src_turn.filter(|_| ex.use_rotation).unwrap_or(if at == [0.0, 0.0] { 0.0 } else { made });
            for n in start..self.projectiles.len() {
                self.look_turn(self.projectiles[n].uid, lies);
            }
            for pr in &mut self.projectiles[start..] {
                pr.fresh = false;
                pr.src_born = ex.src_born;
                pr.src_cseq = ex.src_cseq;
                pr.hit.extend_from_slice(&ex.inherited);
            }
        }
    }

    /// VERIFIED-DECOMP 58.2 PrimordialWrath.CanUseAbility (@0x181183520): to turn it off always, else with the
    /// owner's cash at cashPerSecondMin or more. (The Magus Perfectus's: `magus_can_use`.)
    pub(super) fn paragon_can_use(&self, t: usize, a: &crate::data::Ability) -> bool {
        if !self.magus_can_use(t, a) {
            return false;
        }
        let Some(m) = &a.primordial else { return true };
        self.towers[t].pab.primordial.is_some() || self.cash_for_tower(self.towers[t].id) >= m.min as f64 || env_flag!("RRBTD6_NO_PRIMORDIAL")
    }

    /// VERIFIED-DECOMP 58.2 PrimordialWrath.Activate (@0x181182570): active flips. On: each tree's effect and
    /// mutator (its look only), the tower's effect, its MutatorTower, the zone (range 99999, ZoneRange) whose
    /// towers get MutatorCashGen (AddDebuff @0x181183450), depletionTimer 0. Off: all of them removed, the
    /// ending effects. RRBTD6_NO_PRIMORDIAL. (Recording update58/druid_paragon_auto_r40: used at rt 600, the
    /// attack's range 50 -> 67.5 at once, 10000 cash gone at 661, 722, 783...)
    fn primordial_toggle(&mut self, t: usize, model: std::sync::Arc<crate::data::Primordial>) {
        let on = self.towers[t].pab.primordial.is_none();
        // VERIFIED-DECOMP P-WRATHZONE (P-PROCESSORDER): MutatorCashGen comes from a Zone (InitializeZone 58.2 @0x181183a10), whose first
        // turn is after the abilities': the Jungle's Bounty used right behind the Wrath still pays. Recordings
        // cov_boss_dreadbloon_t5, bloonarius_elite_t5 rt 327 (+ 260, + 1 life). RRBTD6_NO_WRATHZONE.
        let cashless = env_flag!("RRBTD6_NO_WRATHZONE") || self.towers.iter().any(|w| w.pab.primordial.is_some());
        self.towers[t].pab.primordial = on.then(|| (model.clone(), 0));
        let i = !on as usize;
        let id = self.towers[t].id;
        self.sound(&model.sounds[i], Room::WRATH);
        if let Some(fx) = &model.tree_fx[i] {
            let trees: Vec<[f32; 2]> = self.towers.iter().filter(|w| w.sub.as_ref().is_some_and(|s| s.parent == id && s.spec.id == model.tree)).map(|w| w.pos).collect();
            self.place_fx.extend(trees.into_iter().map(|p| (p, fx.clone(), 1.0)));
        }
        if let Some(fx) = &model.fx[i] {
            let p = self.towers[t].pos;
            self.place_fx.push((p, fx.clone(), 1.0));
        }
        self.primordial_models(cashless);
        self.zone_wrath(t, on);
    }

    /// Whether the Primordial Wraths on now took income off tower `t` (MutatorCashGen.Mutate @0x181178890: true when it did).
    pub(super) fn wrath_cut_cash(&self, t: usize) -> bool {
        let pab = &self.towers[t].pab;
        pab.cashless && self.tier_plain(&self.towers[t]).is_some_and(|x| pab.mutated(x).is_some() && no_cash(&mut x.clone()))
    }

    /// Whether tower `t`'s model went through the Primordial Wrath's income mutator, changed by it or not.
    pub(super) fn wrath_cashless(&self, t: usize) -> bool {
        let pab = &self.towers[t].pab;
        pab.cashless && self.tier_plain(&self.towers[t]).is_some_and(|x| pab.mutated(x).is_some())
    }

    /// Whether tower `t` (Obyn) has the Druid Paragon's ObynBuffMutator.
    pub(super) fn obyn_buffed(&self, t: usize) -> bool {
        let pab = &self.towers[t].pab;
        pab.obyned && self.tier_plain(&self.towers[t]).is_some_and(|x| pab.mutated(x).is_some())
    }

    /// Every tower's model with the mutators the Primordial Wraths on now, and a Druid Paragon's ObynBuff, have on it.
    pub(super) fn primordial_models(&mut self, cashless: bool) {
        self.shover_seen = None;
        let on = self.towers.iter().any(|w| w.pab.primordial.is_some());
        let cashless = cashless && on;
        let obyn = self.towers.iter().find_map(|w| w.paragon.as_ref()?.1.obyn_buff.clone()).filter(|_| !env_flag!("RRBTD6_NO_OBYNBUFF"));
        for t in 0..self.towers.len() {
            let obyned = obyn.is_some() && self.towers[t].sub.is_none() && self.def_kind(self.towers[t].def) == "ObynGreenfoot";
            if !on && !obyned {
                self.towers[t].pab.model = None;
                continue;
            }
            let tw = &self.towers[t];
            let Some(tier) = self.tier_plain_arc(tw) else { continue };
            if tw.pab.mutated(tier).is_some() && tw.pab.primordial.is_some() == tw.pab.wrathful && tw.pab.cashless == cashless && tw.pab.obyned == obyned {
                continue;
            }
            let mut m = (**tier).clone();
            if let Some((p, _)) = &tw.pab.primordial {
                wrath_on(&mut m, p);
            }
            if cashless {
                no_cash(&mut m);
            }
            if let Some(o) = obyn.as_ref().filter(|_| obyned) {
                obyn_on(&mut m, o);
            }
            let (from, wrathful) = (tier.clone(), tw.pab.primordial.is_some());
            let pab = &mut self.towers[t].pab;
            pab.obyned = obyned;
            (pab.model, pab.wrathful, pab.cashless) = (Some((from, std::sync::Arc::new(m))), wrathful, cashless);
        }
    }

    /// GetTotalRbeOfActiveBloons(false) (@0x18130b8f0: UpdateBloonCounts' count without bosses, once a frame)
    /// and DamageModifierPrimordialWrath.GetBossSkullsRemaining (@0x180fdae60: the boss's
    /// HealthPercentTrigger, one that doesn't repeatFirst: its percentages less currentSkull).
    pub(super) fn primordial_count(&mut self) {
        if !self.towers.iter().any(|w| w.pab.primordial.is_some()) {
            return;
        }
        let bosses: f32 = self.bloons.iter().filter(|b| self.defs[b.kind].is_boss).map(|b| self.defs[b.kind].max_health as f32).sum();
        let skulls = self.boss_game.as_ref().filter(|b| b.current.is_some()).map_or(0, |b| b.triggers.iter().find_map(|t| t.skulls_left()).unwrap_or(0));
        self.primordial_rbe = (self.active_rbe - bosses, skulls);
    }

    /// Tower `t`'s Primordial Wrath is on (the ability bar's icon follows it).
    pub fn primordial_on(&self, t: usize) -> bool {
        self.towers[t].pab.primordial.is_some()
    }

    /// VERIFIED-DECOMP 58.2 PrimordialWrath.Process (@0x181183d20), while active and rounds are: with less than
    /// cashPerSecondMin cash it turns off (Activate itself: no cooldown); every 61st frame depletionTimer
    /// reaches 61 and cash x depletionPercent, from cashPerSecondMin to cashPerSecondMax, goes
    /// (Simulation.RemoveCash).
    pub(super) fn primordial_step(&mut self) {
        if !self.rounds_active() {
            return;
        }
        for t in 0..self.towers.len() {
            let Some((model, timer)) = self.towers[t].pab.primordial.clone() else { continue };
            let id = self.towers[t].id;
            let cash = self.cash_for_tower(id);
            if cash < model.min as f64 {
                self.primordial_toggle(t, model);
                continue;
            }
            let timer = if timer + 1 < 0x3d { timer + 1 } else { 0 };
            self.towers[t].pab.primordial = Some((model.clone(), timer));
            if timer == 0 {
                let (min, max) = (model.min as f32, model.max as f32);
                // (x depletionAsMultiplier, depletionPercent / 100 (+0xe8): 1% of the cash, not all of
                // it. Recording ctl_wrath_poor rt 660. RRBTD6_NO_WRATHPERCENT.)
                let share = if env_flag!("RRBTD6_NO_WRATHPERCENT") { model.percent } else { model.percent * 0.01 };
                let v = cash as f32 * share;
                let v = if v < min { min } else if max < v { max } else { v };
                self.coop_save_actor();
                match self.cash_owner(id) {
                    Some(s) if self.coop_wallets.is_some() => self.coop_wallets.as_mut().unwrap().balances[s as usize] -= v as f64,
                    _ => self.cash -= v as f64,
                }
                self.coop_restore_cash();
            }
        }
    }

    /// The shortest line ability `name` can be used along; None for one that takes no line.
    pub fn ability_line_min(&self, name: &str) -> Option<f32> {
        self.ability_towers().into_iter().find_map(|t| self.tier(t)?.abilities.iter().find(|a| a.name == name)?.carpet.as_ref().map(|c| c.min_dist))
    }

    /// Carpet Bomb's planes out now, every Ace Paragon's (display; nothing here changes the match).
    #[allow(dead_code)]
    pub fn carpet_bombers(&self) -> Vec<CarpetBomber> {
        let mut out = Vec::new();
        for st in self.towers.iter().filter_map(|w| w.pab.carpet.as_ref()) {
            // (An effect of 5 s.)
            out.extend(st.dropped.iter().filter(|d| self.sim_elapsed.saturating_sub(d.2) < 300).map(|&(p, rot, at)| CarpetBomber {
                pos: [p[0], p[1]], z: 250.0 + p[2], rot, flying: false, age: self.sim_elapsed.saturating_sub(at),
            }));
            let rot = run_rotation(st.dir);
            out.extend(st.bombers.iter().map(|b| CarpetBomber { pos: [b[0], b[1]], z: 250.0 + b[2], rot, flying: true, age: self.sim_elapsed.saturating_sub(st.strafe_at.max(0) as u64) }));
        }
        out
    }

    /// The markers while ability `name` waits for its line, `from` the point picked already (display):
    /// ParagonCarpetBombSelectMultiPoint.Update (VERIFIED-DECOMP 58.2 @0x180e06670; its dots
    /// SpawnConnectingDots @0x180e05f70, RepositionConnectingDots @0x180e05af0): u = the length less
    /// dotOffset x 1.5, floor(u / dotSpacing) + 1 of them u / that apart from dotOffset on.
    /// None: it takes no line.
    #[allow(dead_code)]
    pub fn carpet_aim(&self, name: &str, from: Option<[f32; 2]>, cursor: [f32; 2]) -> Option<CarpetAim> {
        let c = self.ability_towers().into_iter().find_map(|t| self.tier(t)?.abilities.iter().find(|a| a.name == name)?.carpet.clone())?;
        let Some(a) = from else { return Some(CarpetAim { points: vec![cursor], valid: false, dots: Vec::new() }) };
        let d = [cursor[0] - a[0], cursor[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let u = (len - c.dot_offset * 1.5).dmax(0.0);
        let mut dots = Vec::new();
        if c.dot_spacing > 0.0 && u >= c.dot_spacing {
            let n = (u / c.dot_spacing).floor() as usize + 1;
            dots.extend((0..n).map(|i| c.dot_offset + i as f32 / n as f32 * u).map(|s| [a[0] + d[0] / len * s, a[1] + d[1] / len * s]));
        }
        Some(CarpetAim { points: vec![a, cursor], valid: line_long_enough(a, cursor, c.min_dist), dots })
    }

    /// The player's: the first ready tower with ability `name` uses it along `from` -> `to`.
    pub fn player_ability_line(&mut self, name: &str, from: [f32; 2], to: [f32; 2]) -> bool {
        if self.mod_before_ability(None, name, Some(to), None) {
            return false;
        }
        self.ability_towers().into_iter().any(|t| self.ability_line_tower(t, name, from, to))
    }

    /// One tower's (co-op's too): CarpetBombAbility.ApplyCustomInputData (VERIFIED-DECOMP 58.2 @0x18114ddc0:
    /// rData, the two points), then the ability as any other.
    pub(crate) fn ability_line_tower(&mut self, t: usize, name: &str, from: [f32; 2], to: [f32; 2]) -> bool {
        let Some(min) = self.tier(t).and_then(|tr| tr.abilities.iter().find(|a| a.name == name)).and_then(|a| a.carpet.as_ref()).map(|c| c.min_dist) else { return false };
        if !line_long_enough(from, to, min) {
            return false;
        }
        let was = self.towers[t].pab.carpet_line.replace([from, to]);
        let id = self.towers[t].id;
        if self.ability_on_tower_plain(t, name) {
            return true;
        }
        if let Some(tw) = self.towers.iter_mut().find(|w| w.id == id) {
            tw.pab.carpet_line = was;
        }
        false
    }

    /// VERIFIED-DECOMP 58.2 CarpetBombAbility.Activate (@0x18114d840) -> StartCarpetBombSequence
    /// (@0x18114f620): along TargetLocations (the input's points, else DefaultTargetPositions (-100, -75) and
    /// (100, 75), ctor @0x181150220) numProjectiles spots |end - start| / numProjectiles apart from the start;
    /// the first bomber drops from the plane at once (SpawnDropBomber @0x18114edb0, at the plane's
    /// Rotation). RRBTD6_NO_CARPETBOMB.
    fn carpet_start(&mut self, t: usize, model: std::sync::Arc<crate::data::CarpetBomb>) {
        let [a, b] = self.towers[t].pab.carpet_line.unwrap_or(carpet_default());
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let step = (len / model.count).dmax(0.0);
        let dir = if len < 1e-5 { [0.0, 0.0] } else { [d[0] / len, d[1] / len] };
        let mut spots = Vec::new();
        let mut i = 0;
        while (i as f32) < model.count {
            let s = i as f32 * step;
            spots.push([a[0] + dir[0] * s, a[1] + dir[1] * s]);
            i += 1;
        }
        // VERIFIED-DECOMP P-CARPETSTALE: Activate destroys what its list `projectiles` (+0x78) holds from the last use, objects
        // that have gone back to the pool since: a shot made from one is lost. Recording cov_bosses/cov_boss_lych_elite_t4 rt 4235:
        // the bomb of 2319's is another shot, made at 4106, by then, gone after 129 of its 210 frames. RRBTD6_NO_CARPETSTALE.
        let shots = std::mem::take(&mut self.towers[t].pab.carpet_shots);
        if !env_flag!("RRBTD6_NO_CARPETSTALE") {
            let gone: Vec<u64> = self.projectiles.iter().filter(|p| self.proj_obj.get(&p.uid).is_some_and(|o| shots.contains(o))).map(|p| p.uid).collect();
            if !gone.is_empty() {
                self.projectiles.retain(End::Removed, |p| !gone.contains(&p.uid));
            }
        }
        self.towers[t].pab.carpet = Some(Box::new(CarpetState {
            model, start: a, center: [d[0] * 0.5, d[1] * 0.5], dir, spots, since: 0, planes: 0, bombs: 0, closest: i32::MAX,
            strafe_at: -1, bombs_at: -1, ran: -1, dropping: true, coming: false, bombing: false, leaving: false, bombers: Vec::new(), dropped: Vec::new(),
        }));
        self.carpet_drop(t);
    }

    /// SpawnDropBomber (@0x18114edb0): the next of bomberEjectLocations falls from the plane (display); past the
    /// last the strafing run is set for (int)(bomberDropDelay x 3 x 60 + now).
    fn carpet_drop(&mut self, t: usize) {
        let now = self.sim_elapsed;
        let (at, rot) = self.towers[t].air.as_ref().map_or((self.towers[t].pos, 0.0), |a| (a.pos, a.pm_rot));
        let Some(st) = self.towers[t].pab.carpet.as_mut() else { return };
        if let Some(&e) = st.model.eject.get(st.planes) {
            // (VERIFIED-DECOMP 58.2: bomberDropRotation, the plane's as the sequence starts (StartCarpetBombSequence @0x18114f620), for all of them.
            // Real va_MonkeyAce_paragon: three at one heading while the plane turns.)
            let rot = st.dropped.first().map_or(rot, |d| d.1);
            let e = eject_at(e, rot);
            st.dropped.push(([at[0] + e[0], at[1] + e[1], e[2]], rot, now));
            st.planes += 1;
        } else {
            st.dropping = false;
            (st.since, st.planes) = (0, 0);
            st.strafe_at = (st.model.delay * 3.0 * FPS + now as f32) as i64;
        }
    }

    /// VERIFIED-DECOMP 58.2 CarpetBombAbility.Process (@0x18114e600), the ability's, after the tower's attacks.
    pub(super) fn carpet_step(&mut self) {
        for t in 0..self.towers.len() {
            self.carpet_turn(t);
        }
    }

    /// Whether tower `t`'s Carpet Bomb is on (P-CARPETPLACE).
    pub(super) fn carpet_on(&self, t: usize) -> bool {
        self.towers[t].pab.carpet.is_some()
    }

    /// One tower's, once a frame.
    pub(super) fn carpet_turn(&mut self, t: usize) {
        {
            let now = self.sim_elapsed as i64;
            let Some(st) = self.towers[t].pab.carpet.as_mut().filter(|st| st.ran != now) else { return };
            st.ran = now;
            // AnimateBombers (@0x18114db80): bombingRunDirection x 5 a frame.
            for b in &mut st.bombers {
                b[0] += st.dir[0] * 5.0;
                b[1] += st.dir[1] * 5.0;
            }
            if st.dropping {
                st.since += 1;
                if st.model.delay / 5.0 * FPS < st.since as f32 {
                    self.carpet_drop(t);
                    if let Some(st) = self.towers[t].pab.carpet.as_mut() {
                        st.since = 0;
                    }
                }
            }
            let Some(st) = self.towers[t].pab.carpet.as_mut() else { return };
            if st.strafe_at == now {
                // SpawnStraffingRun (@0x18114f0e0): the bombers start where the line, run back past its start,
                // meets the circle of 350 round the map's centre.
                // P-CARPETSTART: bombingStartPosition is set here, from TargetLocations as they are now; the spots and
                // the direction stay the activation's (visual/vis_carpet: the line came in after it).
                let [start, end] = self.towers[t].pab.carpet_line.unwrap_or(carpet_default());
                let st = self.towers[t].pab.carpet.as_mut().unwrap();
                if !env_flag!("RRBTD6_NO_CARPETSTART") {
                    st.start = start;
                }
                let from = line_circle(end, st.start, 350.0);
                let rot = run_rotation(st.dir);
                st.bombers = st.model.eject.iter().map(|&e| eject_at(e, rot)).map(|e| [e[0] + from[0], e[1] + from[1], e[2]]).collect();
                (st.since, st.planes, st.coming) = (0, 0, true);
            }
            let st = self.towers[t].pab.carpet.as_mut().unwrap();
            if st.coming {
                // WaitForBomberToReachDropLocation (@0x18114fdd0): the first bomber's distance from the start,
                // rounded up (3D: its height counts); as it grows again the bombs are due in
                // (int)(bomberDropDelay x 0.5 x 60 + now).
                let b = st.bombers[0];
                let d = (length3([b[0] - st.start[0], b[1] - st.start[1], b[2]]) as f64).ceil() as i32;
                if d <= st.closest {
                    st.closest = d;
                } else {
                    st.coming = false;
                    st.closest = i32::MAX;
                    st.bombs_at = (st.model.delay * 0.5 * FPS + now as f32) as i64;
                }
            }
            if st.bombing || st.bombs_at == now {
                st.since += 1;
                st.bombing = true;
                if st.bombs == 0 || st.model.delay / 10.0 * FPS < st.since as f32 {
                    self.carpet_bomb(t);
                    if let Some(st) = self.towers[t].pab.carpet.as_mut() {
                        st.since = 0;
                    }
                }
            }
            // WaitForPlanesToLeaveScreen (@0x18114ffa0): over once the first bomber is more than 350 from
            // bombingCenterPosition.
            let Some(st) = self.towers[t].pab.carpet.as_ref() else { return };
            let b = st.bombers.first().copied().unwrap_or([0.0; 3]);
            if st.leaving && length3([b[0] - st.center[0], b[1] - st.center[1], b[2]]) > 350.0 {
                self.towers[t].pab.carpet = None;
            }
        }
    }

    /// SpawnDamagingBombProjectiles (@0x18114e9c0): the next spot less its bomber's turned eject offset gets
    /// projectileModel through the emission; past the last, waitingForPlanesToExitScreen.
    fn carpet_bomb(&mut self, t: usize) {
        let (tiers, owner) = (self.towers[t].tiers, self.towers[t].id);
        let Some(st) = self.towers[t].pab.carpet.as_mut() else { return };
        let Some(&s) = st.spots.get(st.bombs) else {
            (st.bombing, st.leaving) = (false, true);
            return;
        };
        let e = eject_at(st.model.eject[st.bombs % st.model.eject.len()], run_rotation(st.dir));
        st.bombs += 1;
        let model = st.model.clone();
        let at = [s[0] - e[0], s[1] - e[1]];
        let start = self.projectiles.len();
        self.emit_z = 250.0 - e[2];
        self.emit(&Origin::Tower, at, 0.0, &model.emission, &model.projectile, None, tiers, owner);
        self.emit_z = 0.0;
        let made: Vec<u32> = self.projectiles[start..].iter().filter_map(|p| self.proj_obj.get(&p.uid).copied()).collect();
        self.towers[t].pab.carpet_shots.extend(made);
        for pr in &mut self.projectiles[start..] {
            (pr.pos, pr.prev, pr.vel) = (at, at, [0.0; 2]);
        }
    }

    /// VERIFIED-DECOMP 58.2 Spikeageddon.StartAttack (@0x18118f4c0; Activate @0x18118e830 is the same):
    /// between rounds isPendingStart. With any projectile about whose model id contains
    /// "SpikeageddonSpikePile" (<StartAttack>b__9_0 @0x1811a19b0: anyone's) every one is Expired
    /// (vfunc 0x808) and the tower plays explodeProjectilesAnimationState; with none,
    /// CreateBaseProjectiles (@0x18118e840): the old path projectiles destroyed, then for each
    /// PathManager.GetValidExitPaths path CreateProjectile(path, path.leakDist).
    /// RRBTD6_NO_SPIKEAGEDDON.
    fn spikeageddon_start(&mut self, t: usize) {
        let rounds = self.rounds_active();
        let now = self.sim_elapsed;
        let Some(st) = self.towers[t].pab.spikeageddon.as_mut() else { return };
        if !rounds {
            st.pending = true;
            return;
        }
        if self.projectiles.iter().any(|p| p.spec.pid.contains("SpikeageddonSpikePile") && p.frames_left > 0.0 && p.pierce > 0.0) {
            let n = st.model.explode_anim;
            self.towers[t].set_anim(n, now);
            // VERIFIED-DECOMP P-SPIKEAGEDDONNOW: Expire is called there and then, in the projectile factory's list order: the
            // blasts and spikes are made in the cast's frame. Recording cov_bosses/cov_boss_phayze_t4 rt 5291: the second cast,
            // 13 blasts of 250 pierce that frame (ours came the frame after). RRBTD6_NO_SPIKEAGEDDONNOW.
            if env_flag!("RRBTD6_NO_SPIKEAGEDDONNOW") {
                for p in self.projectiles.iter_mut().filter(|p| p.spec.pid.contains("SpikeageddonSpikePile")) {
                    p.frames_left = 0.0;
                }
                return;
            }
            let mut piles: FastMap<u64, usize> = self.projectiles.iter()
                .filter(|p| p.spec.pid.contains("SpikeageddonSpikePile") && p.frames_left > 0.0 && p.pierce > 0.0).map(|p| (p.uid, usize::MAX)).collect();
            for (n, u) in self.proj_list.iter().enumerate() {
                if let Some(r) = piles.get_mut(u) {
                    *r = n;
                }
            }
            let mut piles: Vec<(usize, u64)> = piles.into_iter().map(|(u, n)| (n, u)).collect();
            piles.sort_unstable();
            self.boss_expire_now(piles.into_iter().map(|p| p.1).collect(), None);
            return;
        }
        let old = std::mem::take(&mut st.projs);
        self.projectiles.retain(End::Removed, |p| !old.contains(&p.uid));
        for k in 0..self.tracks.len() {
            if let Some(leak) = self.track_ends.get(k).and_then(|e| e.1) {
                self.spikeageddon_projectile(t, k, leak);
            }
        }
    }

    /// VERIFIED-DECOMP 58.2 Spikeageddon.CreateProjectile (@0x18118ebe0): projectileModel through the
    /// single emission at Path.DistanceToPoint(path, distance), its TravelAlongPath and its
    /// CreateProjectilesAlongPathWhenClose both given path and distance.
    fn spikeageddon_projectile(&mut self, t: usize, k: usize, d: f32) {
        let Some(st) = self.towers[t].pab.spikeageddon.as_ref() else { return };
        let model = st.model.clone();
        let (tiers, owner) = (self.towers[t].tiers, self.towers[t].id);
        let p0 = self.tracks[k].pos(d);
        let start = self.projectiles.len();
        self.emit(&Origin::Tower, p0, 0.0, &model.emission, &model.projectile, None, tiers, owner);
        let mut made = Vec::new();
        for pr in &mut self.projectiles[start..] {
            pr.pos = p0;
            pr.vel = [0.0; 2];
            pr.on_track = Some((k as u8, d));
            pr.charge_cb = Some(owner);
            if let Some(tt) = &model.projectile.track_travel {
                pr.frames_left = tt.lifespan_frames();
            }
            pr.along = Some(Box::new(Along { path: k, dist: d, per: 0.0, last: 0.0, index: 0, queue: Default::default(), in_queue: false, fire_at: 0, land_at: 0, current: None }));
            made.push(pr.uid);
        }
        if let Some(st) = self.towers[t].pab.spikeageddon.as_mut() {
            st.projs.extend(made);
        }
    }

    /// VERIFIED-DECOMP 58.2 Spikeageddon.OnProjectilePathChanged (@0x18118f220), as SwordCharge's: with an
    /// entry router on the old path, every other path of it gets a projectile from its end.
    pub(super) fn spikeageddon_path_changed(&mut self, uid: u64, tower: u64, old: usize, new: usize) {
        let Some(t) = self.towers.iter().position(|w| w.id == tower && w.pab.spikeageddon.as_ref().is_some_and(|s| s.projs.contains(&uid))) else { return };
        let Some((to, _)) = self.track_entry.get(old).cloned() else { return };
        let mut with = vec![old, new];
        for k in to {
            if !with.contains(&k) {
                let len = self.tracks[k].length();
                self.spikeageddon_projectile(t, k, len);
                with.push(k);
            }
        }
    }

    /// VERIFIED-DECOMP 58.2 Spikeageddon.Process (@0x18118f3d0), the ability's, after the tower's attacks: a
    /// pending start once rounds are active; destroyed path projectiles leave the list.
    pub(super) fn spikeageddon_step(&mut self) {
        let rounds = self.rounds_active();
        for t in 0..self.towers.len() {
            let projectiles = &self.projectiles;
            let Some(st) = self.towers[t].pab.spikeageddon.as_mut() else { continue };
            if rounds && st.pending {
                st.pending = false;
                self.spikeageddon_start(t);
                continue;
            }
            st.projs.retain(|u| projectiles.iter().any(|p| p.uid == *u));
        }
    }

    /// VERIFIED-DECOMP 58.2 CreateProjectilesAlongPathWhenClose.Process (@0x180fcd8c0) for projectile `p`,
    /// after its TravelAlongPath. distanceTraveled moves by speedFrames and Path.DistanceToPath gives the
    /// path; on a new path (the queue is cleared) and at the first Process distancePerProjectile =
    /// path.leakDist / amountOfProjectilesPerPath and a projectile is queued, then one each time that
    /// distance is covered; nothing at the path's start (Path.IsStartOfMap). While projectileInQueue one
    /// is on its way at a time: StartProjectileLaunch (@0x180fcde80: the effect and animation at the
    /// tower, projectileCreationDelay), LandProjectile (@0x180fcd320: the newest one queued is
    /// currentTarget, its landing effect, projectileLandingEffectDelay), CreateQueuedProjectile
    /// (@0x180fcc6a0: the pile emitted at the target; projectileInQueue off with the queue empty).
    /// INFERRED: the delays count on Simulation.time (sim +0x30's elapsed), as the other effect timers.
    pub(super) fn along_step(&mut self, p: usize) {
        let Some(al) = self.projectiles[p].spec.along.clone() else { return };
        let Some(tt) = self.projectiles[p].spec.track_travel.clone() else { return };
        let Some(mut st) = self.projectiles[p].along.take() else { return };
        let uid = self.projectiles[p].uid;
        self.along_process(p, &al, &tt, &mut st);
        if let Some(pr) = self.projectiles.iter_mut().find(|q| q.uid == uid) {
            pr.along = Some(st);
        }
    }

    fn along_process(&mut self, p: usize, al: &crate::data::AlongPath, tt: &crate::data::TrackTravel, st: &mut Along) {
        let v = if tt.reverse { -tt.speed_frames() } else { tt.speed_frames() };
        let (cur, nd) = distance_to_path(&self.tracks, &self.track_exit, &self.track_entry, &mut self.routs, st.path, st.dist + v);
        let changed = cur != st.path;
        let mut due = 0u8;
        (st.path, st.dist) = (cur, nd);
        let (spawn, leak) = self.track_ends.get(cur).copied().unwrap_or((None, None));
        if changed || st.per == 0.0 {
            if changed {
                st.queue.clear();
            }
            // VERIFIED-DECOMP P-ALONGOFFSET: (leakDist - pathOffset) / count, with pathOffset 60 from Initialise (58.2
            // @0x180fcd0a0, +0xa4). Recording cov_bosses/cov_boss_dreadbloon_elite_t4 rt 2652: a spike each 13 frames,
            // not 15. RRBTD6_NO_ALONGOFFSET.
            let off = if env_flag!("RRBTD6_NO_ALONGOFFSET") { 0.0 } else { 60.0 };
            st.per = (leak.unwrap_or(-1.0) - off) / al.count as f32;
            if tt.reverse {
                st.last = st.dist;
            }
            due += 1;
        }
        let ended = if tt.reverse {
            self.track_entry.get(cur).is_none_or(|e| e.0.is_empty()) && (nd == 0.0 || spawn == Some(nd))
        } else {
            self.track_exit.get(cur).is_none_or(|e| e.0.is_empty()) && (nd == self.tracks[cur].length() || leak == Some(nd))
        };
        if !ended && st.per <= if tt.reverse { st.last - st.dist } else { st.dist - st.last } {
            due += 1;
            st.last = st.dist;
        }
        // VERIFIED-DECOMP P-ALONGTURN: Simulation.Simulate (58.2 @0x180bf99d0) runs the roots in creation order, so what it draws for its next spot
        // comes after the turns of the towers and the boss older than the shot. Recording cov_bosses/cov_boss_bloonarius_elite_t3 rt
        // 2688, 2690: the seven segments after the Skywarden's three, the 33 after Bloonarius's own (its Ceramic lands at 217.3, not
        // 171.2). RRBTD6_NO_ALONGTURN.
        // P-ALONGORDER, the landing too: what it fires or lands this frame is the same Process, so the piles are made in the shots' order.
        // Recording cov_bosses/cov_boss_bloonarius_elite_t3 rt 2796: piles 90756 (of the oldest shot) and 90828 (of the youngest) hit in
        // turn at 2822.
        let now = self.sim_elapsed as i64;
        let acts = !ended && st.in_queue && (st.fire_at > 0 && st.fire_at <= now || st.land_at > 0 && st.land_at <= now) && !env_flag!("RRBTD6_NO_ALONGORDER");
        if (due > 0 || acts) && !env_flag!("RRBTD6_NO_ALONGTURN") {
            let pr = &self.projectiles[p];
            self.along_late.push((pr.born, pr.uid, due, ended));
            return;
        }
        self.along_rest(p, al, st, due, ended);
    }

    /// P-ALONGTURN: the steps of `along_late` for the shots made before `stamp`.
    pub(super) fn along_due(&mut self, stamp: u64) {
        if self.along_late.is_empty() {
            return;
        }
        let (mut now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.along_late).into_iter().partition(|l| l.0 < stamp);
        // VERIFIED-DECOMP P-ALONGORDER: several carpet shots draw in the order they were made (Simulation.Simulate 58.2 @0x180bf99d0, the
        // roots in creation order), not in our list's. Recording cov_bosses/cov_boss_bloonarius_elite_t3 rt 2728: shuffles of 40, 5,
        // 8 and 40 segments, not 40, 8, 5, 40. RRBTD6_NO_ALONGORDER.
        if now.len() > 1 && !env_flag!("RRBTD6_NO_ALONGORDER") {
            now.sort_by_key(|l| (l.0, l.1));
        }
        self.along_late = later;
        for (_, uid, due, ended) in now {
            let Some(p) = self.projectiles.iter().position(|q| q.uid == uid) else { continue };
            let Some(al) = self.projectiles[p].spec.along.clone() else { continue };
            let Some(mut st) = self.projectiles[p].along.take() else { continue };
            self.along_rest(p, &al, &mut st, due, ended);
            if let Some(pr) = self.projectiles.iter_mut().find(|q| q.uid == uid) {
                pr.along = Some(st);
            }
        }
    }

    fn along_rest(&mut self, p: usize, al: &crate::data::AlongPath, st: &mut Along, due: u8, ended: bool) {
        for _ in 0..due {
            self.along_queue(p, al, st);
        }
        if ended || !st.in_queue {
            return;
        }
        let now = self.sim_elapsed as i64;
        if st.fire_at > 0 && st.fire_at <= now {
            self.along_land(p, al, st);
        }
        if st.land_at > 0 {
            if st.land_at > now {
                return;
            }
            let at = st.current.take().or_else(|| along_pop(&mut st.queue));
            self.along_create(p, al, st, at);
        }
        if st.fire_at < 1 && st.in_queue {
            let owner = self.projectiles[p].owner;
            if al.create > 0 {
                st.fire_at = now + al.create;
                if let Some(t) = self.towers.iter().position(|w| w.id == owner) {
                    if let Some((fx, k)) = &al.fire_fx {
                        self.place_fx.push((self.towers[t].pos, fx.clone(), *k));
                    }
                    self.towers[t].set_anim(al.anim, now as u64);
                }
            } else {
                self.along_land(p, al, st);
            }
        }
    }

    /// QueueProjectile (@0x180fcdcc0): GeneratePoints (@0x180fccb80: the segments within range of the
    /// projectile, shuffled with syncedRandom), then GetTarget (@0x180fccf80: the next by
    /// currentPathSegmentIndex, from 0 past the end) twice: the first only as the check, the second is
    /// queued.
    fn along_queue(&mut self, p: usize, al: &crate::data::AlongPath, st: &mut Along) {
        let segs = self.segments_shuffled(self.projectiles[p].pos, al.range);
        if segs.is_empty() {
            st.index = 0;
            return;
        }
        let mut next = || {
            if segs.len() <= st.index {
                st.index = 0;
            }
            st.index += 1;
            segs[st.index - 1]
        };
        next();
        let (k, i) = next();
        st.in_queue = true;
        #[cfg(test)]
        if std::env::var_os("DBGALONG").is_some() {
            eprintln!("DBGALONG rt {} uid {} pos {:?} n {} index {} pick {k}/{i} at {:?} segs {:?}", self.round_clock, self.projectiles[p].uid, self.projectiles[p].pos, segs.len(), st.index,
                self.track_segs[k as usize][i], segs.iter().map(|&(k, i)| (k, i, self.track_segs[k as usize][i])).collect::<Vec<_>>());
        }
        st.queue.push_back(self.track_segs[k as usize][i]);
    }

    fn along_land(&mut self, p: usize, al: &crate::data::AlongPath, st: &mut Along) {
        st.fire_at = 0;
        let at = along_pop(&mut st.queue);
        if al.land < 1 {
            self.along_create(p, al, st, at);
            return;
        }
        st.land_at = self.sim_elapsed as i64 + al.land;
        st.current = at;
        if let (Some(q), Some((fx, k))) = (at, &al.land_fx) {
            self.place_fx.push((q, fx.clone(), *k));
        }
    }

    fn along_create(&mut self, p: usize, al: &crate::data::AlongPath, st: &mut Along, at: Option<[f32; 2]>) {
        (st.fire_at, st.land_at) = (0, 0);
        let Some(q) = at else {
            st.in_queue = false;
            return;
        };
        let pr = &self.projectiles[p];
        let (origin, tiers, owner, by) = (Origin::of(pr), pr.tiers, pr.owner, pr.emitted_by);
        let saved = (self.emit_by.replace((owner, by)), self.emit_z);
        let start = self.projectiles.len();
        self.emit_z = 2.0;
        self.emit(&origin, q, 0.0, &al.emission, &al.projectile, None, tiers, owner);
        (self.emit_by, self.emit_z) = saved;
        self.arrive_from(start, q, q, 2.0);
        if st.queue.is_empty() {
            st.in_queue = false;
        }
        self.sound(&al.sounds, Room::ABILITY);
    }

    /// The projectiles from index `start` on begin at `from` and ArriveAtTarget at the segment point `to`
    /// (`tz` up; ArriveAtTarget.SetTarget: timeToTake, else the distance over altSpeed).
    fn arrive_from(&mut self, start: usize, from: [f32; 2], to: [f32; 2], tz: f32) {
        let now = self.sim_elapsed;
        // CreateProjectilesOnTrackOnExhaustFraction.Initialise, as each is made (as a weapon's shots).
        for p in start..self.projectiles.len() {
            let r = self.projectiles[p].spec.track_exhaust_range;
            if r > 0.0 {
                self.pile_segments(p, [0.0, 0.0], r);
            }
        }
        for pr in &mut self.projectiles[start..] {
            (pr.pos, pr.prev, pr.vel) = (from, from, [0.0; 2]);
            pr.point_target = Some(to);
            let Some(ar) = pr.spec.arrive.as_ref() else { continue };
            let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
            let take = if ar.time > 0.0 { ar.time } else if ar.alt_speed > 0.0 { (dx * dx + dy * dy + (pr.z - tz) * (pr.z - tz)).sqrt() / ar.alt_speed } else { 0.0 };
            let expire = ar.expire;
            let mut k = (take * FPS).floor().dmax(1.0);
            while (k * (1.0f32 / 60.0)) / take < 1.0 {
                k += 1.0;
            }
            pr.arrive_at = Some((now, from, to));
            (pr.arrive_z0, pr.arrive_tz, pr.arrive_time) = (pr.z, tz, take);
            pr.moving = k + 1.0;
            if expire {
                pr.frames_left = k;
            }
        }
    }

    /// VERIFIED-DECOMP 58.2 CreateProjectilesOnTrackOnExhaustFraction.CheckFraction (@0x180fcf190): GeneratePoints
    /// (@0x180fcfb70: the targetable segments within `range` of the shot's Target `at`, shuffled), then
    /// amtOfEmissions times the emission at `at` with the next segment (GetTarget @0x180fd0200, from the
    /// first again past the end) as its Target. With no segment nothing. Recording
    /// bad/spike_paragon_bad (rt 687): pile 2155 out of pierce draws 12 segments, then ten MiniSpikes, each with its AgeRandom,
    /// from its spot to a segment point at altSpeed 150. RRBTD6_NO_MINISPIKES.
    pub(super) fn emit_on_track(&mut self, origin: &Origin, at: [f32; 2], range: f32, count: u32, ex: &crate::data::Exhaust, tiers: [u8; 3], owner: u64) {
        if env_flag!("RRBTD6_NO_MINISPIKES") {
            return;
        }
        // (P-TRACKDRAWSFIRST: drawn already, in the hit that spent the pile.)
        let segs = if ex.draws.is_empty() { self.segments_shuffled(at, range) } else {
            let mut segs = self.segments_within(at, range);
            let n = segs.len();
            for (i, d) in ex.draws.iter().enumerate().take(n) {
                segs.swap(i, (i + (d * (n - i) as f64) as usize).dmin(n - 1));
            }
            self.predrawn_age = ex.draws.iter().skip(n).copied().collect();
            segs
        };
        if segs.is_empty() {
            self.predrawn_age.clear();
            return;
        }
        // VERIFIED-DECOMP P-MINISPIKEZ: GetTarget (58.2 @0x180fd0200) is PathSegment.ToVector3, its point's height, and `pos` the pile's own
        // Target's; BaseEmit (@0x180f2dd80, as P-ARRIVERAISED) starts each at the higher of the two, and SetTarget (@0x180fad7e0) times it
        // over the 3D distance. Recording cov_bosses/cov_boss_bloonarius_elite_t5 rt 2799 (Ship Capture): from a pile at 21.8 to a point at
        // 19.31 0.435 of the way in the first frame, to one at 24.26 (from 24.26) 0.496. RRBTD6_NO_MINISPIKEZ.
        let flat = env_flag!("RRBTD6_NO_MINISPIKEZ");
        let z0 = if flat { 2.0 } else { self.seg_point_height(at) };
        for i in 0..count as usize {
            let (k, s) = segs[i % segs.len()];
            let to = self.track_segs[k as usize][s];
            let tz = if flat { 2.0 } else { self.seg_point_height(to) };
            let start = self.projectiles.len();
            self.emit_z = z0.dmax(tz);
            self.emit(origin, at, 0.0, &ex.emission, &ex.projectile, None, tiers, owner);
            self.emit_z = 0.0;
            self.arrive_from(start, at, to, tz);
            for pr in &mut self.projectiles[start..] {
                pr.fresh = false;
                pr.src_born = ex.src_born;
                pr.src_cseq = ex.src_cseq;
                pr.hit.extend_from_slice(&ex.inherited);
            }
        }
        self.predrawn_age.clear();
    }
}

/// ParagonCarpetBombSelectMultiPoint's minLengthReached.
pub fn line_long_enough(a: [f32; 2], b: [f32; 2], min: f32) -> bool {
    (a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1]) >= min * min
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests_support::place_near;

    /// A sandbox game with the tower's degree 1 Paragon and its ability `name`; None with game data from
    /// before game_data step 65.
    fn paragon(id: &str, name: &str, has: impl Fn(&crate::data::Ability) -> bool) -> Option<(Game, usize, crate::data::Ability)> {
        let root = std::env::var("RRBTD6_REC_DATA").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").to_string());
        let d: crate::data::GameData = serde_json::from_str(&std::fs::read_to_string(format!("{root}/game/game.json")).expect("game.json")).unwrap();
        let mut g = Game::new(d);
        g.cash = 1e9;
        g.sandbox = true;
        let def = g.tower_defs.iter().position(|(n, _)| n == id).unwrap();
        let tier = g.tower_tiers[def].as_ref().unwrap().paragon.as_ref().unwrap().tier.clone();
        let Some(a) = tier.abilities.iter().find(|a| a.name == name).filter(|a| has(a)).cloned() else {
            eprintln!("{id}: the game data has no {name} (game_data step 65)");
            return None;
        };
        let t = place_near(&mut g, def, 300.0);
        g.towers[t].tiers = [5, 0, 0];
        g.towers[t].paragon = Some((1, std::sync::Arc::new(g.paragon_tier(&tier, 1))));
        Some((g, t, a))
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    // Overcharge.Activate @0x18117d340 / Process @0x18117d5f0: 10 stacks, one lost every 3 s, 0.9 each.
    fn overcharge() {
        let Some((mut g, t, a)) = paragon("BoomerangMonkey", "Overcharge", |a| a.overcharge.is_some()) else { return };
        let m = a.overcharge.clone().unwrap();
        assert_eq!((m.stacks, m.duration, m.lost, m.rate), (10, 3.0, 1, 0.9));
        g.step();
        g.towers[t].ability_cd.clear();
        assert!(g.ability_on_tower_plain(t, "Overcharge"));
        let start = g.sim_elapsed;
        for left in (1..=m.stacks).rev() {
            let o = g.towers[t].pab.overcharge.as_ref().unwrap();
            assert_eq!(o.stack, left);
            assert_eq!(o.mult, (m.rate as f64).dpowf(left as f64) as f32);
            while g.sim_elapsed - start < (m.stacks - left + 1) as u64 * 180 {
                g.step();
            }
        }
        g.step();
        assert!(g.towers[t].pab.overcharge.is_none() && !g.towers[t].pab.running());
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn spikeageddon() {
        let Some((mut g, t, a)) = paragon("SpikeFactory", "Spikeageddon", |a| a.spikeageddon.is_some()) else { return };
        let m = a.spikeageddon.clone().unwrap();
        let id = g.towers[t].id;
        assert!(g.ability_on_tower_plain(t, "Spikeageddon"));
        for _ in 0..30 {
            g.step();
        }
        let made: Vec<_> = g.projectiles.iter().filter(|p| p.owner == id && p.spec.pid == m.projectile.pid).collect();
        assert_eq!(made.len(), 1, "one path projectile per active path");
        let al = m.projectile.along.as_ref().expect("CreateProjectilesAlongPathWhenCloseModel");
        let per = made[0].along.as_ref().unwrap().per;
        assert_eq!(per, (g.track_ends[0].1.unwrap() - 60.0) / al.count as f32, "projectileCount piles share the path's leakDist less 60 (P-ALONGOFFSET)");
        for _ in 0..20 * 60 {
            g.step();
        }
        let piles = g.projectiles.iter().filter(|p| p.owner == id && p.spec.pid == al.projectile.pid).count();
        assert!(piles > 0, "no piles landed");
        assert!(!g.towers[t].pab.spikeageddon.as_ref().unwrap().pending);
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn carpet_bomb() {
        let Some((mut g, t, a)) = paragon("MonkeyAce", "Carpet Bomb", |a| a.carpet.is_some()) else { return };
        let m = a.carpet.clone().unwrap();
        assert_eq!((m.count, m.delay, m.eject.len(), m.min_dist), (8.0, 0.5, 3, 10.0));
        assert!(!g.player_ability_line("Carpet Bomb", [0.0, 0.0], [5.0, 0.0]), "shorter than minPathDistance");
        let (from, to) = ([-80.0, 10.0], [80.0, 10.0]);
        assert!(g.player_ability_line("Carpet Bomb", from, to));
        assert!(!g.ability_on_tower_plain(t, "Carpet Bomb"), "active");
        let (id, start) = (g.towers[t].id, g.sim_elapsed as i64);
        let (mut seen, mut spots) = (std::collections::BTreeSet::new(), Vec::new());
        let mut planes = (0, 0);
        let mut strafe = None;
        for _ in 0..900 {
            g.step();
            if let Some(c) = &g.towers[t].pab.carpet {
                if strafe.is_none() && !c.bombers.is_empty() {
                    strafe = Some(g.sim_elapsed as i64 - start);
                }
            }
            let out = g.carpet_bombers();
            let flying = out.iter().filter(|b| b.flying).count();
            planes = (planes.0.max(out.len() - flying), planes.1.max(flying));
            for p in g.projectiles.iter().filter(|p| p.owner == id && p.spec.pid == m.projectile.pid) {
                if seen.insert(p.uid) {
                    spots.push((g.sim_elapsed as i64, p.pos));
                }
            }
        }
        assert_eq!(spots.len(), 8);
        assert!(g.towers[t].pab.carpet.is_none());
        assert_eq!(planes, (3, 3));
        let aim = g.carpet_aim("Carpet Bomb", Some([0.0, 0.0]), [100.0, 0.0]).unwrap();
        // u = 100 - 27 = 73: 7 markers 73 / 7 apart from 18.
        assert!(aim.valid && aim.points.len() == 2 && aim.dots.len() == 7 && (aim.dots[1][0] - (18.0 + 73.0 / 7.0)).abs() < 0.01);
        assert!(!g.carpet_aim("Carpet Bomb", Some([0.0, 0.0]), [9.0, 0.0]).unwrap().valid);
        // Three bombers 7 frames apart, the last call that finds none sets the run 90 frames on.
        assert_eq!(strafe, Some(21 + 90));
        let e = &m.eject;
        for (i, (at, p)) in spots.iter().enumerate() {
            // Along +x the offsets (x right, z ahead) turn 90 degrees clockwise (in the clone's y, P-CARPETSTART).
            let e = e[i % 3];
            let want = [from[0] + 20.0 * i as f32 - e[2], from[1] - e[0]];
            assert!((p[0] - want[0]).abs() < 0.01 && (p[1] - want[1]).abs() < 0.01, "{i}: {p:?}, not {want:?}");
            assert_eq!(at - spots[0].0, 4 * i as i64);
        }
    }

    /// Single Out: 3 s of charging at the strongest bloon, the others paused, then the one shot.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn single_out() {
        let Some((mut g, t, a)) = paragon("SniperMonkey", "SingleOut", |a| a.activate.iter().any(|x| x.until_attacks > 0)) else {
            eprintln!("the game data has no single_out (game_data step 97)");
            return;
        };
        g.start_round();
        let kind = g.defs.iter().position(|d| d.base_id == "Bad").unwrap();
        g.spawn(kind, 60.0);
        for _ in 0..2 {
            g.step();
        }
        g.towers[t].ability_cd.clear();
        assert!(g.activate_ability(&a.name));
        let s = g.towers[t].pab.single_out.expect("charging from the activation");
        assert_eq!((s.damage, s.charging), (150000, true));
        let mut frames = 0;
        while g.towers[t].pab.single_out.is_some() && frames < 400 {
            g.step();
            frames += 1;
            if frames == 180 {
                assert!(!g.towers[t].pab.single_out.unwrap().charging);
                assert_eq!(g.towers[t].pab.single_out.unwrap().damage, 150000 + 180 * 1250);
            }
        }
        assert_eq!(frames, 182);
        assert!(!g.towers[t].temp.iter().any(|x| x.until));
        assert!(!g.bloons.iter().any(|b| b.kind == kind), "popped whole");
    }

    /// P-SINGLEOUTRATE: the gun, paused through the charge, comes back at the rate for how far the bloons have come meanwhile.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn single_out_remakes_the_guns_rate() {
        let Some((mut g, t, a)) = paragon("SniperMonkey", "SingleOut", |a| a.activate.iter().any(|x| x.until_attacks > 0)) else { return };
        g.start_round();
        let kind = g.defs.iter().position(|d| d.base_id == "Bad").unwrap();
        g.spawn(kind, 60.0);
        for _ in 0..2 {
            g.step();
        }
        let gun = |g: &Game| g.towers[t].weapons[0].rate_frames;
        let before = gun(&g);
        g.towers[t].ability_cd.clear();
        assert!(g.activate_ability(&a.name));
        // (Far along when the charge ends.)
        for b in g.bloons.iter_mut() {
            b.dist += 200.0;
        }
        for _ in 0..179 {
            g.step();
        }
        assert_eq!(gun(&g), before, "not while it charges");
        for _ in 0..5 {
            g.step();
        }
        assert!(gun(&g) < before, "{} frames, {before} before", gun(&g));
    }

    /// The Engineer Paragon's sentries: Green, Red, Blue in turn; a second Green takes the first one's place.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn sentry_paragon() {
        let root = std::env::var("RRBTD6_REC_DATA").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").to_string());
        let d: crate::data::GameData = serde_json::from_str(&std::fs::read_to_string(format!("{root}/game/game.json")).expect("game.json")).unwrap();
        let name = d.tower_tiers.values().filter_map(|x| x.paragon.as_ref()).flat_map(|p| &p.tier.abilities).find(|a| a.sentry_place.is_some()).map(|a| a.name.clone());
        let Some(name) = name else { eprintln!("the game data has no sentry_place (game_data step 96)"); return };
        let (mut g, t, _) = paragon("EngineerMonkey", &name, |a| a.sentry_place.is_some()).unwrap();
        let id = g.towers[t].id;
        g.step();
        assert!(g.ability_targets_point(&name) && !g.ability_place_ok(&name, [5000.0, 0.0]));
        let mut spots = (-9..=9).flat_map(|x| (-7..=7).map(move |y| [x as f32 * 12.0, y as f32 * 12.0])).collect::<Vec<_>>().into_iter();
        let mut made = Vec::new();
        for icon in ["SentryGreenAAIcon", "SentryRedAAIcon", "SentryBlueAAIcon", "SentryGreenAAIcon"] {
            let t = g.towers.iter().position(|w| w.id == id).unwrap();
            // The button shows the sentry that comes next.
            let a = g.tier(t).unwrap().abilities.iter().find(|a| a.name == name).unwrap();
            assert_eq!(g.next_sentry_icon(t, a), Some(icon));
            g.towers[t].ability_cd.clear();
            let at = spots.find(|&p| g.ability_place_ok(&name, p)).unwrap();
            assert!(g.activate_ability_at(&name, at));
            for _ in 0..200 {
                g.step();
            }
            let new = g.towers.iter().filter(|w| w.sub.as_ref().is_some_and(|s| s.parent == id && s.spec.name != "SentryParagonChild")).max_by_key(|w| w.id).unwrap();
            assert_eq!(new.pos, at);
            made.push((new.id, new.sub.as_ref().unwrap().spec.name.clone()));
        }
        assert_eq!(made.iter().map(|m| m.1.as_str()).collect::<Vec<_>>(), ["SentryParagonGreen", "SentryParagonRed", "SentryParagonBlue", "SentryParagonGreen"]);
        assert!(!g.towers.iter().any(|w| w.id == made[0].0) && g.towers.iter().any(|w| w.id == made[1].0));
        // Sold, its sentries go with it.
        let t = g.towers.iter().position(|w| w.id == id).unwrap();
        g.sell(t);
        assert!(g.towers.iter().all(|w| w.sub.is_none()));
    }

    /// P-OBYNBUFF: a Druid Paragon's buff on Obyn, and none once it is gone.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn obyn_buff() {
        let Some((mut g, t, _)) = paragon("Druid", "Primordial Wrath", |a| a.primordial.is_some()) else { return };
        if g.tier(t).unwrap().obyn_buff.is_none() {
            return eprintln!("the game data has no obyn_buff (game_data step 163)");
        }
        let def = g.tower_defs.iter().position(|(n, _)| n == "ObynGreenfoot").unwrap();
        let o = place_near(&mut g, def, 700.0);
        g.towers[o].tiers = [20, 0, 0];
        let plain = g.tier(o).unwrap().clone();
        let trees = |x: &Tier| {
            let a = x.abilities.iter().find(|a| a.name == "Wall of Trees").unwrap();
            (a.speed_scale, a.activate[0].attacks[0].weapons[0].projectile.wall_cap.unwrap())
        };
        g.primordial_models(true);
        let on = g.tier(o).unwrap().clone();
        assert_eq!(on.attacks[0].weapons[0].projectile.tag_mods.last().unwrap().mult, 11.0);
        assert_eq!((on.attacks[1].range, on.attacks[1].weapons[0].rate), (plain.attacks[1].range * 2.0, plain.attacks[1].weapons[0].rate * 0.35));
        assert_eq!(trees(&plain), (0.0, 7500.0));
        assert_eq!(trees(&on), (1.0 - 0.35, 22500.0));
        g.towers[t].paragon = None;
        g.primordial_models(true);
        assert_eq!(trees(g.tier(o).unwrap()), (0.0, 7500.0));
    }

    /// P-WORTHBUFF, with the zones' tier filters (RRBTD6_NO_ZONEFILTER): Rosalia level 20 beside a Tack Shooter worth 27,000 and one worth 500,000.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn worth_buff() {
        let Some((mut g, _, _)) = paragon("Druid", "Primordial Wrath", |a| a.primordial.is_some()) else { return };
        let def = |g: &Game, id: &str| g.tower_defs.iter().position(|(n, _)| n == id).unwrap();
        let (rosa, tack, sup) = (def(&g, "Rosalia"), def(&g, "TackShooter"), def(&g, "SuperMonkey"));
        let r = place_near(&mut g, rosa, 700.0);
        g.towers[r].tiers = [20, 0, 0];
        if g.tier(r).unwrap().worth_buff.is_none() {
            return eprintln!("the game data has no worth_buff (game_data step 163)");
        }
        g.worth_buff_process();
        let base = g.compute_buffs()[r].rate_mult;
        let p = g.towers[r].pos;
        let a = place_near(&mut g, tack, 700.0);
        g.towers[a].pos = [p[0] + 20.0, p[1]];
        g.towers[a].invested = 27_000.0;
        g.worth_buff_process();
        assert_eq!(g.worth_on, vec![(g.towers[r].id, 5)]);
        assert_eq!(g.compute_buffs()[r].rate_mult, base / (5.0 * 0.05 + 1.0));
        // Its own 10% and, for a fifth tier, 1% a stack.
        assert_eq!(g.discount(tack, g.towers[a].pos, Some(a), Some(0), 5, "") as f32, 0.1 + 5.0 * 0.01);
        assert_eq!(g.discount(tack, g.towers[a].pos, Some(a), Some(0), 4, "") as f32, 0.1);
        let b = place_near(&mut g, tack, 300.0);
        g.towers[b].pos = [p[0] - 20.0, p[1]];
        g.towers[b].invested = 500_000.0;
        g.worth_buff_process();
        assert_eq!(g.worth_on, vec![(g.towers[r].id, 20)]);
        // A Super Monkey needs its fourth tier on path 2.
        let s = place_near(&mut g, sup, 300.0);
        g.towers[s].pos = [p[0], p[1] + 20.0];
        g.towers[s].tiers = [3, 0, 0];
        assert_eq!(g.discount(sup, g.towers[s].pos, Some(s), Some(0), 4, ""), 0.0);
        g.towers[s].tiers = [0, 4, 0];
        assert_eq!(g.discount(sup, g.towers[s].pos, Some(s), Some(0), 1, "") as f32, 0.1);
    }

    /// The Druid Paragon's IncreaseAttackSpeedWhileAttacking: 5% a throw up to 20, gone 31 frames after the last.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn attack_stack() {
        let Some((mut g, t, _)) = paragon("Druid", "Primordial Wrath", |a| a.primordial.is_some()) else { return };
        assert_eq!(g.tier(t).unwrap().attack_stack, Some((0.05, 20, 30)));
        let rate = |g: &Game| g.compute_buffs()[t].rate_mult;
        let base = rate(&g);
        for n in 1..=20 {
            assert!(g.attack_stack_created(t, false));
            assert!((rate(&g) - base / (1.0 + 0.05 * n as f32)).abs() < 1e-5);
        }
        assert!(!g.attack_stack_created(t, false), "maxStacks");
        for _ in 0..30 {
            g.attack_stack_process();
        }
        assert_eq!(g.towers[t].pab.stack, 20);
        g.attack_stack_process();
        assert_eq!((g.towers[t].pab.stack, rate(&g)), (0, base));
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn primordial_wrath() {
        let Some((mut g, t, a)) = paragon("Druid", "Primordial Wrath", |a| a.primordial.is_some()) else { return };
        let m = a.primordial.clone().unwrap();
        assert_eq!((m.min, m.max, m.percent, m.range, m.spread), (1000, 10000, 1.0, 1.35, 0.2));
        let farm = g.tower_defs.iter().position(|(n, _)| n == "BananaFarm").unwrap();
        let farm = place_near(&mut g, farm, 700.0);
        let banana = |g: &Game| g.tier(farm).unwrap().attacks.iter().flat_map(|a| &a.weapons).find_map(|w| w.projectile.cash.as_ref()).unwrap().min;
        assert!(banana(&g) > 0.0);
        g.cash = 999.0;
        assert!(!g.ability_on_tower_plain(t, "Primordial Wrath"), "less than cashPerSecondMin");
        g.cash = 21_500.0;
        let (range, reach) = (g.tier(t).unwrap().range, g.tier(t).unwrap().attacks[0].range);
        assert!(g.ability_on_tower_plain(t, "Primordial Wrath"));
        assert_eq!((g.tier(t).unwrap().range, g.tier(t).unwrap().attacks[0].range), (range * 1.35, reach * 1.35));
        assert!(banana(&g) > 0.0, "the zone stops cash from its first turn (P-WRATHZONE)");
        let p = g.tier(t).unwrap().attacks[0].weapons[0].projectile.primordial.clone().unwrap();
        assert!(p.active && p.after.len() == 1);
        assert_eq!([(0.0, 0), (29_999.0, 0), (30_000.0, 0), (0.0, 1), (1e7, 0)].map(|(r, s)| p.multiplier(r, s)), [1.0, 1.0, 1.5, 1.5, 5.0]);
        // (1% of the cash, 1000 at least and 10000 at most, every 61 frames: recording ctl_wrath_poor.)
        for (frames, set, cash) in [(60, None, 21_500.0), (1, None, 20_500.0), (61, Some(600_000.0), 594_000.0), (61, Some(1_500.0), 500.0)] {
            if let Some(c) = set {
                g.cash = c;
            }
            for _ in 0..frames {
                g.step();
            }
            assert_eq!(g.cash, cash);
            assert_eq!(banana(&g), 0.0);
        }
        g.step();
        assert!(g.towers[t].pab.primordial.is_none(), "off with less than cashPerSecondMin");
        assert_eq!(g.tier(t).unwrap().range, range);
        assert!(banana(&g) > 0.0);
    }

    /// P-WRATHMARK: a temple and a True Sun God upgraded with the Wrath on have the new model's changed copy at once, whatever memory the
    /// new model got (the copy was marked with an address, which a new model can have again).
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn temple_upgraded_under_the_wrath() {
        let Some((mut g, t, _)) = paragon("Druid", "Primordial Wrath", |a| a.primordial.is_some()) else { return };
        let def = g.tower_defs.iter().position(|(n, _)| n == "SuperMonkey").unwrap();
        let s = place_near(&mut g, def, 700.0);
        let id = g.towers[s].id;
        g.towers[t].ability_cd.clear();
        assert!(g.ability_on_tower_plain(t, "Primordial Wrath"));
        g.step();
        let (mut stale, mut seen) = (0, 0);
        for top in [4, 5] {
            for _ in 0..40 {
                let mut g = g.clone();
                let at = |g: &Game| g.towers.iter().position(|w| w.id == id).unwrap();
                for _ in 0..top {
                    let s = at(&g);
                    assert!(g.upgrade(s, 0));
                    g.step();
                }
                for _ in 0..2 {
                    let s = at(&g);
                    assert!(g.towers[s].temple.is_some() && g.upgrade(s, 1));
                    g.step();
                    let s = at(&g);
                    let plain = g.tier_plain(&g.towers[s]).unwrap();
                    seen += 1;
                    let mut fresh = plain.clone();
                    no_cash(&mut fresh);
                    let now = g.tier(s).unwrap();
                    assert!(g.towers[s].pab.mutated(plain).is_some());
                    stale += ((now.range, now.attacks.len(), now.attacks[0].range) != (fresh.range, fresh.attacks.len(), fresh.attacks[0].range)) as u32;
                }
            }
        }
        // (By its address: 160 of 160 on macOS, 131 on Linux.)
        assert_eq!(stale, 0, "of {seen} upgrades kept the old model");
    }

    /// P-WRATHMARK: a match saved with the Wrath on and loaded by another program (its models elsewhere in memory) has the Wrath's models at
    /// once, and plays on the same.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn wrath_loaded_in_another_program() {
        let root = std::path::PathBuf::from(std::env::var("RRBTD6_REC_DATA").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").to_string()));
        let player = |slot: u8| rrbtd6_coop::Player { slot, name: format!("P{slot}"), ready: true, connected: true,
            profile: rrbtd6_coop::PlayerProfile { hero: "Quincy".into(), level: 1, ..Default::default() }, endpoint: String::new(), key_hash: String::new() };
        let settings = rrbtd6_coop::Settings { map: "logs".into(), difficulty: 1, ..Default::default() };
        let setup = rrbtd6_coop::MatchStart { seed: 7, steps_per_frame: rrbtd6_coop::STEPS_PER_FRAME as u8,
            room: rrbtd6_coop::Room { revision: 1, settings, players: (0..2u8).map(player).collect(), mods: Vec::new() } };
        // (Two games built apart share no model.)
        let (mut a, mut ra) = crate::coop_soak::build_game(&root, &setup, 0).unwrap();
        let (mut b, mut rb) = crate::coop_soak::build_game(&root, &setup, 1).unwrap();
        for w in a.coop_wallets.iter_mut().flat_map(|w| &mut w.balances) {
            *w = 1e9;
        }
        a.cash = 1e9;
        a.sandbox = true;
        let def = |id: &str| a.tower_defs.iter().position(|(n, _)| n == id).unwrap();
        let (druid, sup) = (def("Druid"), def("SuperMonkey"));
        let t = place_near(&mut a, druid, 300.0);
        let tier = a.tower_tiers[druid].as_ref().unwrap().paragon.as_ref().unwrap().tier.clone();
        a.towers[t].tiers = [5, 0, 0];
        a.towers[t].paragon = Some((1, std::sync::Arc::new(a.paragon_tier(&tier, 1))));
        let s = place_near(&mut a, sup, 700.0);
        for _ in 0..4 {
            assert!(a.upgrade(s.min(a.towers.len() - 1), 0));
        }
        let frame = |g: &mut Game, r: &mut crate::coop_game::Replica| {
            g.coop_restore_cash();
            r.begin(g, &rrbtd6_coop::Frame { number: r.frame + 1, actions: Vec::new() }).unwrap();
            while !r.step(g) {}
        };
        frame(&mut a, &mut ra);
        let t = a.towers.iter().position(|w| w.def == druid).unwrap();
        a.towers[t].ability_cd.clear();
        assert!(a.ability_on_tower_plain(t, "Primordial Wrath"));
        frame(&mut a, &mut ra);
        assert!(a.towers[t].pab.primordial.is_some());
        let data = crate::saved_state::save(&a, &ra, &crate::saved_state::known(&ra).unwrap()).unwrap();
        crate::saved_state::load(&data, &crate::saved_state::known(&rb).unwrap(), &mut b, &mut rb).unwrap();
        for n in 0..300 {
            for (i, w) in a.towers.iter().enumerate() {
                let (pa, pb) = (a.tier_plain(w).unwrap(), b.tier_plain(&b.towers[i]).unwrap());
                assert_eq!(w.pab.mutated(pa).is_some(), b.towers[i].pab.mutated(pb).is_some(), "frame {n}, tower {i}");
                assert_eq!(a.tier(i).unwrap().range, b.tier(i).unwrap().range, "frame {n}, tower {i}");
            }
            assert!(ra.digest(&a) == rb.digest(&b), "frame {n}");
            frame(&mut a, &mut ra);
            frame(&mut b, &mut rb);
        }
    }

    fn magus(name: &str, has: impl Fn(&crate::data::Ability) -> bool) -> Option<(Game, usize, crate::data::Ability)> {
        let (mut g, t, a) = paragon("WizardMonkey", name, has)?;
        g.towers[t].magus_pool = 99_999.0;
        for _ in 0..5 {
            g.step();
        }
        // (They start on their cooldown.)
        g.towers[t].ability_cd.clear();
        assert_eq!(g.towers[t].magus_state, 0);
        assert!(g.dark_phoenix(t).is_some());
        Some((g, t, a))
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn arcane_metamorphosis() {
        let Some((mut g, t, a)) = magus("Arcane Metamorphosis", |a| a.metamorphosis.is_some()) else { return };
        let m = a.metamorphosis.clone().unwrap();
        assert_eq!((m.mana, m.displays.len(), m.end_anim), (4000, 5, 3));
        let ph = g.towers[g.dark_phoenix(t).unwrap()].id;
        let suspended = |g: &Game| g.towers.iter().find(|w| w.id == ph).unwrap().suspended;
        g.towers[t].magus_pool = 3999.0;
        assert!(!g.ability_on_tower_plain(t, "Arcane Metamorphosis"), "less than manaPerSecond");
        g.towers[t].magus_pool = 9000.0;
        assert!(g.ability_on_tower_plain(t, "Arcane Metamorphosis"));
        assert!(suspended(&g) && g.towers[t].magus_state == 2);
        let runs = |g: &Game| {
            let tw = &g.towers[t];
            g.tier(t).unwrap().attacks.iter().filter(|a| !tw.paused_attacks.contains(&a.model_name)).map(|a| a.model_name.clone()).collect::<Vec<_>>()
        };
        assert_eq!(runs(&g), ["AttackModel_Attack Flamethrower_", "AttackModel_Attack Walls of Fire_"]);
        let start = g.sim_elapsed;
        for (at, pool) in [(59, 9000.0), (60, 5000.0), (119, 5000.0), (120, 1000.0), (179, 1000.0)] {
            while g.sim_elapsed < start + at {
                g.step();
            }
            assert_eq!(g.towers[t].magus_pool, pool, "{at}");
            assert!(g.towers[t].pab.metamorphosis.is_some() && suspended(&g));
        }
        g.step();
        assert!(g.towers[t].pab.metamorphosis.is_none() && !suspended(&g));
        assert_eq!((g.towers[t].magus_state, g.towers[t].magus_pool), (1, 1000.0));
        assert_eq!(runs(&g), ["AttackModel_Attack Draining Beam_"]);
        g.step();
        assert!(g.towers[t].pab.phoenix_paused, "its phoenix waits while the graveyard fills");
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn phoenix_rebirth() {
        let Some((mut g, t, a)) = magus("Phoenix Rebirth", |a| a.rebirth.is_some()) else { return };
        let m = a.rebirth.clone().unwrap();
        assert_eq!((m.duration, m.mana, m.max, m.zomg.damage, m.zomg.pierce), (10.0, 9000, 10, 8000.0, 200.0));
        let bfb: Vec<_> = m.zomg.on_exhaust.iter().map(|e| (e.at_path, e.expire, e.projectile.damage)).collect();
        assert_eq!(bfb, [(Some((4, 6.675)), false, 1400.0), (Some((4, 6.675)), true, 1400.0)]);
        let ph = g.towers[g.dark_phoenix(t).unwrap()].id;
        let suspended = |g: &Game| g.towers.iter().find(|w| w.id == ph).unwrap().suspended;
        let count = |g: &Game, id: &str| g.projectiles.iter().filter(|p| p.spec.pid == id).count();
        g.towers[t].magus_pool = 27_500.0;
        assert!(g.ability_on_tower_plain(t, "Phoenix Rebirth"));
        assert!(suspended(&g) && g.towers[t].magus_pool == 0.0);
        assert_eq!(count(&g, "ZombieZOMGProjectile"), 3, "one per 9000 while more is left");
        assert!(g.projectiles.iter().any(|p| p.spec.radius == 100.0 && !p.spec.effects.is_empty()), "the explosion");
        let start = g.sim_elapsed;
        let from: Vec<f32> = g.projectiles.iter().filter(|p| p.spec.pid == "ZombieZOMGProjectile").map(|p| p.on_track.unwrap().1).collect();
        for _ in 0..30 {
            g.step();
        }
        let to: Vec<f32> = g.projectiles.iter().filter(|p| p.spec.pid == "ZombieZOMGProjectile").map(|p| p.on_track.unwrap().1).collect();
        assert!(!to.is_empty() && to[0] < from[0], "back along the path");
        while g.sim_elapsed < start + 599 {
            g.step();
        }
        assert!(suspended(&g));
        g.step();
        assert!(!suspended(&g) && g.towers[t].pab.rebirth.is_none());
    }

    /// Of a broken ZOMG's eight BFBs four lie as it did and four away from the map's middle in their first picture, all turning from 0 after it.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn rebirth_bfbs_first_heading() {
        let Some((mut g, t, _)) = magus("Phoenix Rebirth", |a| a.rebirth.is_some()) else { return };
        g.towers[t].magus_pool = 10_000.0; // (More than 9000: one ZOMG.)
        assert!(g.ability_on_tower_plain(t, "Phoenix Rebirth"));
        let mut zomg = 0.0;
        for _ in 0..1500 {
            if let Some(p) = g.projectiles.iter().find(|p| p.spec.pid == "ZombieZOMGProjectile") {
                zomg = g.track_heading(p).unwrap();
            }
            g.step();
            let new: Vec<_> = g.projectiles.iter().filter(|p| p.spec.pid == "ZombieBFBProjectile" && p.age == 0.0).collect();
            if new.is_empty() {
                continue;
            }
            assert_eq!(new.len(), 8);
            let near = |a: f32, b: f32| ((a - b).sin().abs() < 0.03) && (a - b).cos() > 0.0;
            let (mid, uids) = (new[0].pos[1].atan2(new[0].pos[0]), new.iter().map(|p| p.uid).collect::<Vec<_>>());
            assert_eq!(new.iter().filter(|p| near(g.track_heading(p).unwrap(), zomg)).count(), 4, "as the ZOMG");
            assert_eq!(new.iter().filter(|p| near(g.track_heading(p).unwrap(), mid)).count(), 4, "from the middle");
            g.step();
            let first: Vec<f32> = g.projectiles.iter().filter(|p| uids.contains(&p.uid)).map(|p| g.track_heading(p).unwrap()).collect();
            // (0.15 of the way from 0 to the path's direction where each is: at a corner they differ. Near the end of the path some are gone already.)
            let turned = |h: f32| (h + std::f32::consts::FRAC_PI_2 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
            assert!(first.iter().all(|h| turned(*h).abs() <= 27.1_f32.to_radians()), "turning from 0: {first:?}");
            return;
        }
        panic!("no BFBs");
    }
}
