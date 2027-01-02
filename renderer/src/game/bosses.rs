//! Boss events (gameType BossBloon): BossBloonManager and the boss bloons' behaviours
//! (game/bosses.json, crate::boss_logic). docs/dev/BOSSES.md has what is known and what's left.

use super::*;

/// Where a rock `turn` degrees round `c` stands (game frame): (0, radius) through Vector2.Rotate, added to the boss's position (P-ROCKANGLE).
fn rock_spot(c: [f32; 2], turn: i32, radius: f32, float: bool) -> [f32; 2] {
    if !float {
        let turn = (turn as f64).to_radians();
        return [c[0] + (turn.dsin() as f32) * radius, c[1] + (turn.dcos() as f32) * radius];
    }
    let (s, k) = super::crt_sin_cos(DEG2RAD * -(turn as f32));
    [c[0] + (k * 0.0 - s * radius), c[1] + (k * radius + s * 0.0)]
}

/// P-ROCKANGLE: the six rocks of recording vqd_Blastapopoulos rt 386, their first corners as its AA lines have them (last made first there).
#[cfg(test)]
#[test]
fn rocks_stand_where_recorded() {
    let area = crate::custom_maps::EditorArea { polygon: vec![[-1.4761479, -7.871903], [1.1517198, -8.58368], [7.315854, -2.0278745]], height: 100.0, kind: 3, is_blocker: true, ..Default::default() };
    let ep = crate::custom_maps::EditorProp { id: 30441, areas: vec![area], ..Default::default() };
    let draws = [0.984432474702798f64, 0.8915900978686242, 0.33949671328975667, 0.6420871627713028, 0.05645143336451214, 0.6738996331924105];
    let want = [[-104.54155f32, 57.68065], [-43.926666, 23.453331], [-39.61032, -65.5913], [-92.784325, -83.76637], [-164.68013, -71.4177], [-149.56563, 15.257087]];
    for (k, (d, w)) in draws.iter().zip(want).enumerate() {
        let p = rock_spot([-108.259995, -22.9], k as i32 * 60, 65.0, true);
        let a = crate::custom_maps::prop_areas(&ep, p, 2.0, (d * 180.0) as f32, 0.0, 1);
        assert_eq!([a[0].points[0][0], -a[0].points[0][1]], w, "rock {k}");
    }
}

/// What a map save keeps of a boss game (P-BOSSSAVE).
mod save;
pub use save::BossSave;

/// A boss event game (InGameData.SetupBoss -> GameModel; Spawner.Init makes a BossBloonManager for
/// gameType BossBloon): the family, elite, BossGameData.spawnRounds, and the boss now out.
#[derive(Clone, Default, rrbtd6_snap::Snap)]
pub struct BossGame {
    /// The instance of a mod's round bosses (no event parts); `next`: the stronger one waiting.
    pub wave: bool,
    pub next: Option<usize>,
    pub family: String,
    pub elite: bool,
    pub spawn_rounds: Vec<i32>,
    /// BossBloonManager.currentBoss: its bloon id and the round clock it was made at.
    pub current: Option<(u64, i64)>,
    /// The boss's animation triggers (DisplayNode.SetAnimTrigger) of the last ten seconds, with the step each was set in: display only.
    pub cues: Vec<(u64, String)>,
    /// Where each fireball was thrown from, by its target tower: display only (its height and size run along the way).
    pub thrown: Vec<(u64, [f32; 2])>,
    /// The rock props out: (step made, place, height, turn in degrees, scale), in the game's frame: display only.
    pub rock_props: Vec<(u64, [f32; 2], f32, f32, f32)>,
    /// The step RemoveAllDotAction last burnt something off the boss (0: never): display only.
    pub burnoff: u64,
    /// P-ECLIPSESKULL: the last Eclipse whose skull was taken (its activation step + 1), and the bosses that have ignored one.
    pub eclipse_used: u64,
    pub skull_ignored: Vec<u64>,
    /// BossBloonManager.bossTimes: frames each tier's boss has been out (Process, VERIFIED-DECOMP
    /// 58.2 @0x18128ab60: +1 a frame to bossTimes[currentBossTier - 1] while currentBoss is set).
    pub times: [u32; 5],
    /// BossBloonManager.penaltyTime (frames) and, while penaltyTimerOn, the simulation time it
    /// counts from (`boss_penalty_step`).
    pub penalty: u32,
    pub penalty_from: Option<u64>,
    /// The round's last bloon was sent (OnRoundEmissionEnd already ran for it).
    pub emission_ended: bool,
    pub cash_paused: bool,
    /// Boss Challenge's Battle Mode (BossGameData.isRanked) and what it is played for
    /// (scoringType: 0 time, 1 least tiers, 2 least cash).
    pub ranked: bool,
    /// Started as a Boss Challenge, not as the event's game: display only (the victory screen's panel).
    pub challenge: bool,
    pub scoring: u8,
    /// The tiers whose boss was beaten this game (bit tier - 1), for the player's save
    /// (Btd6Player.HasDefeatedBossTier, the event screen's completed tiers).
    pub defeated: u8,
    /// game/bosses.json by bloon id.
    pub tiers: std::sync::Arc<HashMap<String, crate::boss_logic::BossTier>>,
    /// The current boss's tier and its HealthPercentTriggers.
    pub tier: Option<crate::boss_logic::BossTier>,
    pub triggers: Vec<crate::boss_logic::HealthTrigger>,
    /// The step of the boss's last skull and the skulls it had left before it (P-WRATHSKULLOLD).
    pub skull_was: Option<(u64, i32)>,
    /// SpawnBloonsAction.spawnTimes: (round clock due, the action model's index in `tier.behaviors`).
    pub spawn_times: Vec<(i64, usize)>,
    /// SpawnBloonsAction.animIndex per action model.
    pub anim_index: HashMap<usize, usize>,
    /// Spawned bloons flying to their track spot (MoveWithAnimator).
    pub flights: Vec<Flight>,
    /// game/anim_curves.json by id (AnimCurve.GetAnimCurveData).
    pub curves: std::sync::Arc<HashMap<String, std::sync::Arc<crate::boss_logic::AnimCurveData>>>,
    /// TimeTrigger per TimeTriggerModel: (behaviour index, lastActivatedAt, timeTriggerPauseCount,
    /// simElapsedLast).
    pub timers: Vec<(usize, i64, i32, i64)>,
    /// WaitForSecondsAction per model: (behaviour index, startingTime) while isTimerOn.
    pub waits: Vec<(usize, i64)>,
    /// The Blastapopoulos's rock prop (MapEditorProp 30441, map_editor.json), when extracted.
    pub rock: std::sync::Arc<Option<crate::custom_maps::EditorProp>>,
    /// CreatePropsOnBloonAction.rockDataList: (simulation time made, its rocks' area ids, the circle's middle in the game's frame) (P-BLASTROCKS).
    pub rocks: Vec<(u64, Vec<i64>, [f32; 2])>,
    /// How often rocks were put on or taken off the map (P-STUNTRACK).
    pub rock_changes: u32,
    /// The next rock area id.
    pub rock_id: i64,
    /// BossBloonManager.checkForVictory (+0x48): the last tier's boss is dead (P-BOSSVICTORY).
    pub victory: bool,
    /// FireballAction.fireBalls: (position, target tower's id), oldest first (P-BLASTFIREBALL).
    pub fireballs: Vec<([f32; 2], u64)>,
    /// Towers with a fireball's MagmaPoolMutator: (tower id, frames left) (P-BLASTFIREBALL).
    pub magma: Vec<(u64, i32)>,
    /// UCAVs / UAVs with their own copy of the parent's magma debuff: (tower id, frames left) (P-UCAVMAGMA).
    pub magma_copies: Vec<(u64, i32)>,
    /// The hit towers whose magma ended in this frame's count, and that frame (P-MAGMAPOOLTURN).
    pub magma_ended: (u64, Vec<u64>),
    /// P-MAGMAEXITALL: (tower, hit tower of a pool that no longer slows it, the frame another pool's end took it off).
    pub magma_lost: Vec<(u64, u64, u64)>,
    /// P-MAGMAPOOLNEXT: the pools (by the tower hit) whose zone hasn't taken its towers in yet, and the step each was made in.
    pub magma_new: Vec<(u64, i64)>,
    /// The round clock `magma` was last counted at (P-MAGMAROUNDTIME).
    pub magma_clock: Option<i64>,
    /// DashForwardsAction while isDashing: (behaviour index, endPos) (P-BOSSDASH).
    pub dash: Option<(usize, f32)>,
    /// SetSpeedPercentAction.isSpeedChanged: the untimed ones run and not reverted (behaviour index;
    /// a map save's, P-BOSSSAVE).
    pub speed_on: Vec<usize>,
    /// The InvulnerableMutator ("Invulnerable") is on the boss: BloonModel.isInvulnerable.
    pub invulnerable: bool,
    /// A round's end with the boss out (`boss_round_ending`).
    pub round_ending: bool,
    /// Flights that ended this frame (sim_elapsed, bloon ids): off track when Path.Process filed
    /// the segments at the frame's start.
    pub landed: (u64, Vec<u64>),
    /// ReflectProjectilesInRadiusAction (by its model's index): finalTick, and the model's
    /// innerRadius^2, outerRadius^2, reflectionDamper, onlyIfImmune.
    pub reflect: Vec<(usize, i64, f32, f32, f32, bool)>,
    /// The frame (sim_elapsed) BuffBloonSpeed.Process last looked at the bloons.
    pub buff_ran: u64,
    /// SpawnDeathAnim.endDeathAnimTime (sim_elapsed; 0: not dying). P-BOSSDEATH.
    pub death_end: u64,
    /// P-BOSSDEADFLUSH: the boss (bloon id, object) whose death animation ended this frame, till the flush.
    pub gone_now: Option<(u64, u32)>,
    /// Bloon.armour (+0x198) on the boss, oldest first: GenerateArmourAction's layers.
    pub armour: Vec<ArmourLayer>,
    /// ApplyTowerSetImmunity: currentImmunityIndex and Bloon.TowerSetImmunity (+0x190; 0: none).
    pub immunity: (usize, u32),
    /// SpawnBloonsUntilArmourBreaksAction per model: (behaviour index, isSpawningBloons,
    /// framesToNextSpawn).
    pub rock_spawn: Vec<(usize, bool, i32)>,
    /// Spawner emissions these actions added, not yet made: (due frame, order, kind, the
    /// BloonEmissionModel's tower-set immunity), made in this order.
    pub emit_imm: Vec<(u32, u64, usize, u32)>,
    /// The shots the boss's own ProjectileOverTime mutators made this step (sim_elapsed, uids): P-SPLASHAFTERSKULL.
    pub splash_new: (u64, Vec<u64>),
    pub emit_seq: u64,
    /// Bloon.TowerSetImmunity of bloons those emissions made, by bloon id.
    pub set_immune: HashMap<u64, u32>,
    /// P-SHOTTOWERSET: the towers' sets by id, those gone since too, and the highest id noted.
    pub tower_sets: (u64, HashMap<u64, u32>),
    /// PhayzeBehavior on the boss (P-PHAYZECAMO).
    pub phayze: PhayzeState,
    /// LychBossSuperScript on the boss (P-LYCH).
    pub lych: LychState,
    /// OverheatTrigger on the boss (P-BLASTHEAT).
    pub heat: HeatState,
    /// game/boss_minions.json by bloon id: the spawned bloons' behaviour models.
    pub minions: std::sync::Arc<HashMap<String, crate::boss_logic::Minion>>,
    /// The tombstones' TombstoneSpawners (and their actions), in creation order (P-LYCHTOMBSPAWNER).
    pub tombs: Vec<Tomb>,
    /// IncreasePierceConsumptionModel.addition by bloon kind (the tombstones', P-LYCHTOMBPIERCE).
    pub pierce_add: Vec<(usize, f32)>,
    /// P-PHAYZEREDIRECT: the RedirectBloonSpawning simulation behaviour a boss's
    /// RedirectBloonSpawnAction added: (that boss's bloon id, path, the origin PathSegment's centre
    /// distance and point).
    pub redirect: Option<(u64, u8, f32, [f32; 2])>,
    /// A redirect set outside the CollisionChecker (the boss's own Process, after this frame's
    /// Spawner.Process), with its frame: the Spawner sees it from the next frame.
    pub redirect_next: Option<(Option<(u64, u8, f32, [f32; 2])>, u64)>,
    /// DiamondbackBehavior on the boss (game/diamondback.rs).
    pub diamond: super::diamondback::DiamondState,
}

/// A tombstone's TombstoneSpawner (fields @+0x88..: spawnInterval, enabled, tombstoneTier,
/// lastProcessElapsed) and its actions' state: SpawnTombstoneBloonsAction's spawnTimes and
/// childModel (per action), healthOverrides and speedMod (Attatched), DestroySelfAction.destroyAt.
#[derive(Clone, rrbtd6_snap::Snap)]
pub struct Tomb {
    pub id: u64,
    /// Its BloonModel id (game/boss_minions.json).
    pub model: String,
    pub interval: i32,
    pub enabled: bool,
    pub tier: i32,
    pub last: i64,
    /// (round clock due, the SpawnTombstoneBloonsActionModel's index in the behaviours).
    pub spawns: Vec<(i64, usize)>,
    /// childModel per SpawnTombstoneBloonsAction (behaviour index, bloon id).
    pub child: Vec<(usize, String)>,
    /// LychBossSuperScriptModel.TombstoneSpawnHealthOverrides (baseId, health).
    pub overrides: Vec<(String, f32)>,
    pub speed_mod: f32,
    /// DestroySelfAction.destroyAt (0: not set).
    pub destroy_at: i64,
    /// TimeTrigger per TimeTriggerModel (the MiniLych's): (behaviour index, lastActivatedAt).
    pub timers: Vec<(usize, i64)>,
}

/// OverheatTrigger's state (fields @+0x78..: heatLevel, heatEffectActive, heatInCooldown,
/// lastAddedHeatAt; Initialise VERIFIED-DECOMP 58.2 @0x181373160 zeroes them) and the model's
/// numbers (OverheatTriggerModel).
#[derive(Clone, Default, rrbtd6_snap::Snap)]
pub struct HeatState {
    /// The boss has an OverheatTriggerModel.
    pub on: bool,
    pub level: f32,
    pub active: bool,
    pub cooldown: bool,
    /// lastAddedHeatAt: Simulation.time (sim_elapsed) of the last AddHeat.
    pub last: i64,
    /// (P-OVERHEATOUTLIVE, P-RANGEOUTLIVE: the frame the boss left, its creation number, when it came.)
    pub gone: Option<(u64, u64, i64)>,
    pub max: f32,
    pub effect_cooldown: f32,
    pub effect_duration: f32,
    pub immune_heat: f32,
    pub damaged_heat: f32,
    pub idle_delay: f32,
    pub passive: f32,
    pub idle: f32,
    pub ice: f32,
    pub decay: f32,
    pub stun: f32,
}

/// The action id of the Lych's ethereal HealthTrigger (EnterEtherealState).
const LYCH_ETHEREAL: &str = "\u{1}LychEthereal";

/// LychBossSuperScript's state (fields @+0x78..: lastProcessElapsed, the drain / regrow /
/// tombstone durations, pause counts and enabled flags, etherealActive, currentSkull) and
/// LychTombstoneSpawnAction's (spawnTimes, tombstoneHealth).
#[derive(Clone, Default, rrbtd6_snap::Snap)]
pub struct LychState {
    /// The boss has a LychBossSuperScriptModel.
    pub on: bool,
    /// lastProcessElapsed (the round clock).
    pub last: i64,
    /// (duration, pauseCount, enabled) for drain, regrow and tombstone.
    pub drain: (i32, i32, bool),
    pub regrow: (i32, i32, bool),
    pub tomb: (i32, i32, bool),
    /// etherealActive.
    pub ethereal: bool,
    /// enterEtherealAt, exitEtherealAt (0 / -1: none), etherealMaxArmour.
    pub enter_at: i64,
    pub exit_at: i64,
    pub max_armour: i32,
    /// LychTombstoneSpawnAction.spawnTimes: (round clock due, the action model's index).
    pub tomb_spawns: Vec<(i64, usize)>,
    /// LychTombstoneSpawnAction.tombstoneHealth (-1: not read yet).
    pub tomb_health: i32,
    /// (frame, MiniLych health taken after the Lych's Process that frame) (P-LYCHLATEPOP).
    pub late: (u64, i32),
}

/// PhayzeBehavior's state (fields @+0x98..: skulls, initialCamoSet, isInCamoImmunityPhase).
#[derive(Clone, Default, rrbtd6_snap::Snap)]
pub struct PhayzeState {
    /// The boss has a PhayzeBehaviorModel.
    pub on: bool,
    /// initialCamoSet: Initialise sets it (0x10001 at +0x9c, VERIFIED-DECOMP 58.2 @0x18135bd70).
    pub initial: bool,
    pub skulls: usize,
    /// (P-BOSSGONERATE: the frame it left, its creation number, the debuff it had out.)
    pub gone_rate: Option<(u64, u64, f32)>,
    /// isInCamoImmunityPhase: RemoveCamo does nothing.
    pub immune: bool,
    /// P-CAMOBONUSKEPT: the mutator lists (ids) whose model has receivesCamoBonusDamage set.
    pub camo_bonus: Vec<Vec<std::sync::Arc<str>>>,
    /// wasRemovingCamoDetection (P-CAMOZONEREMADE).
    pub jammed: bool,
    /// P-CAMOZONENEXT: the frame the towers' models changed in, their CamoBlockZones made again with their next turn.
    pub zones_again: Option<i64>,
}

/// An armour layer (Bloon.AddArmourLayer): the GenerateArmourActionModel's index in
/// `tier.behaviors`, its tags, and the armour left (+0x20; +0x24 the max).
#[derive(Clone, rrbtd6_snap::Snap)]
pub struct ArmourLayer {
    #[expect(dead_code, reason = "mirrors the game's state; not read yet")]
    pub model: usize,
    pub tags: Vec<String>,
    pub hp: i32,
    pub max: i32,
    /// The layer's bloon properties (+0x28): what PreCheckDamageOutcome tests in place of the model's.
    pub props: u32,
}

/// A spawn's MoveWithAnimator: the bloon, startPos (clone frame), its track point, the round clock
/// it was made at, animLengthFrames, and without animateToTrackPosition its curve, startRotation +
/// 180 and speedFrames (it follows the curve, then walks to the track).
#[derive(Clone, rrbtd6_snap::Snap)]
pub struct Flight {
    pub id: u64,
    pub start: [f32; 2],
    pub end: [f32; 2],
    pub t0: i64,
    pub frames: i64,
    pub walk: Option<(std::sync::Arc<crate::boss_logic::AnimCurveData>, f32, f32)>,
    /// P-FLIGHTZ: the curve its height follows, and startPos.z.
    pub zc: Option<(std::sync::Arc<crate::boss_logic::AnimCurveData>, f32)>,
}

/// MoveWithAnimator's curve offset at `t` (Initialise 58.2 @0x1813599b0 / Process @0x181359cc0):
/// Vector3(curvePosX, -curvePosZ, curvePosY), its x and y Vector2.Rotate-d by startRotation + 180
/// (game frame), in the clone's frame (y flipped). The height (curvePosY) isn't kept.
fn curve_offset(c: &crate::boss_logic::AnimCurveData, t: f32, rot: f32) -> [f32; 2] {
    let (x, y) = offset_turned(c.x.evaluate(t), -c.z.evaluate(t), rot);
    [x, -y]
}

/// VERIFIED-DECOMP P-BOSSMUTSLOT (Mutable.AddMutator 58.2 @0x181275420 -> SortedListLite.Add @0x1825c0700): a boss's own speed mutator goes in
/// the one mutator list like any other, at half its length among equals. Recording cov_bosses/cov_boss_bloonarius_elite_t4 rt 609 (BM
/// lines): PauseMovement in front of Dot:Mortar; so DesertPhantomFireDot is ahead of the burn at 759 and a trance deals it alone
/// (68, not 78: P-TRANCEDOTSKIP). RRBTD6_NO_BOSSMUTSLOT: at the end.
fn boss_effect(effects: &mut Vec<Effect>, e: Effect) {
    let at = if env_flag!("RRBTD6_NO_BOSSMUTSLOT") { effects.len() } else { mutator_slot(effects, &e) };
    effects.insert(at, e);
}

impl Game {
    /// The track a boss of kind `k` comes on (`placed`: the map's own for bosses) and that track's own start.
    fn boss_start(&self, k: usize, placed: Option<u8>) -> (u8, f32) {
        let routed = || self.spawn_route.as_ref().filter(|_| !env_flag!("RRBTD6_NO_BOSSPATHDATA")).and_then(|r| r.route(0, 0, &self.defs[k].tags)).map(|p| p as u8);
        let path = placed.or_else(routed).unwrap_or_else(|| self.spawn_tracks.first().copied().unwrap_or(0) as u8);
        (path, self.track_ends.get(path as usize).and_then(|e| e.0).unwrap_or(0.0))
    }

    /// Spawner.GetBossSpawnLocation (58.2 @0x1812b2da0): the track's own point where the first tier's boss comes in. Display only.
    pub fn boss_spawn_point(&self) -> Option<[f32; 2]> {
        let bg = self.boss_game.as_ref()?;
        if let Some(p) = self.boss_idle_point(40.0) {
            return Some(p);
        }
        let (path, start) = self.boss_start(*self.by_name.get(&crate::boss_logic::bloon_id(&bg.family, bg.elite, 1))?, self.boss_track());
        Some(self.tracks.get(path as usize)?.pos(start + 40.0))
    }

    /// BossBloonManager.OnRoundStart (VERIFIED-DECOMP @0x18128a7e0): with no boss out, the tier
    /// whose spawn round this is spawns (SpawnBoss @0x18128b4b0: GameModel.GetBloon(name + "Elite"? +
    /// tier), Spawner.Emit at the path's spawn distance + SpawnDistance). Before the round's own
    /// emissions (recording boss_bloonarius_dart_204: Bloonarius1 is the first bloon of round 40).
    pub(super) fn boss_round_start(&mut self, round: i32) {
        let Some(bg) = self.boss_game.clone() else { return };
        if bg.current.is_some_and(|(id, _)| bloon_idx(&self.bloons, &self.bidx, id).is_some()) {
            return;
        }
        let Some(tier) = crate::boss_logic::tier_spawning(&bg.spawn_rounds, round) else { return };
        let name = crate::boss_logic::bloon_id(&bg.family, bg.elite, tier);
        let Some(&k) = self.by_name.get(&name) else { return };
        self.boss_spawn(k, &name);
    }

    /// A boss a mod's round sends (not a boss event's): the game's boss rules in an instance of its own
    /// (`BossGame::wave`), without the event's parts. One at a time: a weaker newcomer is left out, a
    /// stronger one comes as soon as the boss out is dead. Returns its bloon id, 0 when it isn't out yet.
    pub(super) fn wave_boss_emit(&mut self, kind: usize) -> u64 {
        let health = |g: &Game, k: usize| g.defs[k].max_health as i64;
        let out = self.boss_game.as_ref().and_then(|b| b.current).and_then(|c| bloon_idx(&self.bloons, &self.bidx, c.0)).map(|j| self.bloons[j].kind);
        if let Some(cur) = out {
            let next = self.boss_game.as_ref().and_then(|b| b.next);
            if health(self, kind) > health(self, cur) && next.is_none_or(|n| health(self, kind) > health(self, n)) {
                if let Some(b) = self.boss_game.as_mut() {
                    b.next = Some(kind);
                }
            }
            return 0;
        }
        self.wave_boss_spawn(kind)
    }

    fn wave_boss_spawn(&mut self, kind: usize) -> u64 {
        let (Some(name), Some(bar)) = (self.bloon_name(kind).map(str::to_owned), self.defs[kind].bar.clone()) else { return 0 };
        self.wave_boss_install();
        if let Some(b) = self.boss_game.as_mut() {
            (b.family, b.elite, b.next) = (bar.family, bar.elite, None);
        }
        self.boss_spawn(kind, &name)
    }

    /// Autotest: `name` sent as a round sends it.
    pub fn debug_emit(&mut self, name: &str) -> bool {
        self.by_name.get(name).copied().is_some_and(|k| self.spawn_emitted(k, 0) != 0)
    }

    /// What a boss makes when it makes a `kind`: in a mod's round, the normal game's.
    fn minion_kind(&self, kind: usize) -> usize {
        if !self.boss_game.as_ref().is_some_and(|b| b.wave) {
            return kind;
        }
        self.bloon_name(kind).and_then(|n| self.by_name.get(&format!("{n}{}", crate::boss_event::PLAIN))).copied().unwrap_or(kind)
    }

    fn wave_boss_install(&mut self) {
        if self.boss_game.is_none() {
            self.boss_game = self.wave_boss.clone();
        }
    }

    fn boss_spawn(&mut self, k: usize, name: &str) -> u64 {
        self.boss_displays(k, name);
        // SpawnDistance: GameModel.bossSpawnDistanceOverride unless unset (40, the literal at
        // 0x1843f016c; BossGameData's ctor default 40 too), past the path's spawnDist
        // (Spawner.Emit: spawnDist + distance; recording boss_bloonarius_dart_204: 223.6 =
        // Tutorial's 183.6 + 40).
        // P-BOSSPATHDATA: the splitter's own boss path, else its route for emission 0 of round 0 (SpawnBoss emits with round -1,
        // which Spawner.Emit takes as 0): recordings cov_bosses/* on Ravine, Underground, Cargo, Bloonarius Prime, ...
        // P-BOSSPRESPAWN: Spawner.Emit tells the map of every bloon it emits before it picks the path, a boss too: Bloonarius
        // Prime's PathBoss event waits for the Boss tag, Cargo's and Quarry's for Moabs. Recording cov_bosses/cov_boss_phayze_t4
        // (Cargo): the lists are made again at 2 for the Phayze of 1 and not at 3 for the Bad of 2. RRBTD6_NO_BOSSPRESPAWN.
        if !env_flag!("RRBTD6_NO_BOSSPRESPAWN") {
            self.logic_pre_spawn(k);
        }
        let placed = self.boss_track_placed();
        let (path, start) = self.boss_start(k, placed);
        let id = self.spawn_on(k, start + 40.0, path);
        if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
            let h = self.track_height(path, start + 40.0, self.base_z(k));
            self.bloons[j].height = h;
            self.boss_set_path(j, path, start + 40.0);
            self.bloons[j].boss_off = true;
            // (A boss event's rounds go on past its boss; a mod's round waits for its own.)
            if self.boss_event().is_some() {
                self.bloons[j].spawn_round = u32::MAX;
            }
        }
        // P-BOSSPILES (RRBTD6_NO_BOSSPILES): SpawnBoss's last act (VERIFIED-DECOMP 58.2 @0x18128b4b0) raises
        // OnBossSpawned; ExpireProjectileOnBossSpawned.BossSpawnedEvent (@0x180fe23e0) is RootObject.Destroy on
        // its projectile, not Projectile.Expire: a Spike Factory's piles and Brickell's mines go without a blast.
        if !env_flag!("RRBTD6_NO_BOSSPILES") {
            self.projectiles.retain(End::Removed, |p| !p.spec.boss_expires);
        }
        self.boss_begin(id, name);
        // GenerateArmourAction.OnSpawn (VERIFIED-DECOMP 58.2 @0x181368fb0) runs AddArmour (recording
        // x_boss_dreadbloon: the "Armour:WeightIncrease" mutator from rt 1, 7500 health held under
        // the hits). P-BOSSARMOUR, RRBTD6_NO_BOSSARMOUR.
        if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
            let tier = self.boss_game.as_ref().and_then(|b| b.tier.clone());
            for (ai, a) in tier.iter().flat_map(|t| t.behaviors.iter().enumerate()) {
                if a["type"] == "GenerateArmourActionModel" {
                    self.boss_add_armour(j, ai, a);
                }
                // GenerateShieldAction.OnSpawn (VERIFIED-DECOMP 58.2 @0x181369250) is its AddArmour
                // (@0x181369040): Phayze starts shielded (recording x_boss_phayze: ShieldSpeedBoost
                // from rt 1, health held at 9500 under the hits to the break at rt 933).
                if a["type"] == "GenerateShieldActionModel" {
                    self.boss_add_shield(j, ai, a);
                }
                // ApplyTowerSetImmunity.OnSpawn (VERIFIED-DECOMP 58.2 @0x181364690): index 0's set.
                if a["type"] == "ApplyTowerSetImmunityModel" {
                    self.boss_set_immunity(0, a);
                }
            }
        }
        self.diamond_start(id, path, start, None);
        id
    }

    /// A boss event's game: not the instance a mod's round boss runs in.
    pub fn boss_event(&self) -> Option<&BossGame> {
        self.boss_game.as_ref().filter(|b| !b.wave)
    }

    /// VERIFIED-DECOMP P-BOSSSETPATH (Bloon.SetPath 58.2 @0x1812f4c10): a start past the end of the path given is carried on
    /// (Path.DistanceToPath @0x1812ad580: the exit router's next path, the rest of the distance), but the bloon stands at
    /// that distance along the path given until its first move. Recording cov_bosses/cov_boss_blastapopoulos_elite_t4
    /// (Ravine: spawnDist + 40 = 84.54 on Path2, 71.00 long): 13.539 from rt 1, at (107.18, 150.30), on Path2-split2 from its
    /// first move at 182. RRBTD6_NO_BOSSSETPATH.
    fn boss_set_path(&mut self, j: usize, path: u8, dist: f32) {
        if env_flag!("RRBTD6_NO_BOSSSETPATH") || dist < self.tracks[path as usize].length() {
            return;
        }
        let (on, d) = self.distance_to_path(path as usize, dist);
        let pos = self.tracks[path as usize].bloon_pos(d);
        let b = &mut self.bloons[j];
        (b.path, b.dist, b.pos) = (on as u8, d, pos);
        // VERIFIED-DECOMP P-BOSSSETPATHROT: SetPath then looks that distance up on the path given (Path.DistanceToPointInfoBloon,
        // DistanceToExtraPointInfoBloon) for the heading (prevRot, SetRotation), the height and the speed multiplier too. Same
        // recording rt 182: the first shots meet the boss's circles at 107.4 degrees (Path2 at 13.54), not at its end's 82.
        // RRBTD6_NO_BOSSSETPATHROT.
        if env_flag!("RRBTD6_NO_BOSSSETPATHROT") {
            return;
        }
        let kind = self.bloons[j].kind;
        let (h, m) = (self.track_height(path, d, self.base_z(kind)), self.tracks[path as usize].speed_mult_from(d, 1.0));
        let rot = self.path_rot(path, d).filter(|_| self.defs[kind].rotate_to_follow_path);
        let b = &mut self.bloons[j];
        (b.height, b.track_mult) = (h, m);
        if let Some(r) = rot {
            (b.rot, b.prev_rot) = (r, r);
            self.kind_rot.insert(self.coll_group[kind], r);
        }
    }

    /// The boss's (kind `k`) and its minions' 3D displays, once.
    fn boss_displays(&mut self, k: usize, name: &str) {
        let Some(bg) = self.boss_game.clone() else { return };
        // The boss's own 3D display (models/bosses/<model>; display only).
        if self.defs[k].model.is_none() {
            self.defs[k].model = bg.tiers.get(name).map(|t| t.model.clone()).filter(|m| !m.is_empty());
            // (Not the base MOAB's damage states: a boss's are animation states.)
            self.defs[k].damage_models.clear();
        }
        // The minions' displays (Tombstone*, MiniLych*, Undead*, DreadRockBloon*: models/extra; display only).
        for (mname, m) in bg.minions.iter() {
            let Some(model) = m.model.as_ref().filter(|x| !x.is_empty()) else { continue };
            let plain = format!("{mname}{}", crate::boss_event::PLAIN);
            for mk in [mname.as_str(), &plain].iter().filter_map(|n| self.by_name.get(*n).copied()).collect::<Vec<_>>() {
                if self.defs[mk].model.is_none() {
                    self.defs[mk].model = Some(model.clone());
                    self.defs[mk].damage_models = m.damage_models.clone();
                }
            }
        }
    }

    /// Bloon `id` is the current boss, model `name`: each of its behaviours' Initialise.
    fn boss_begin(&mut self, id: u64, name: &str) {
        let rc = self.round_clock;
        if let Some(b) = self.boss_game.as_mut() {
            b.current = Some((id, rc));
            b.tier = b.tiers.get(name).cloned();
            b.triggers = b.tier.as_ref().map(|t| t.health_triggers()).unwrap_or_default();
            b.skull_was = None;
            b.spawn_times.clear();
            b.anim_index.clear();
            b.waits.clear();
            b.dash = None;
            b.speed_on.clear();
            b.invulnerable = false;
            // TimeTrigger.Initialise (VERIFIED-DECOMP @0x1813782a0, 58.2): lastActivatedAt = roundTime,
            // or with triggerImmediately (int)(interval x -60) (so it fires at its first Process).
            b.reflect.clear();
            b.armour.clear();
            b.immunity = (0, 0);
            b.rock_spawn.clear();
            let on = b.tier.as_ref().is_some_and(|t| t.behaviors.iter().any(|m| m["type"] == "PhayzeBehaviorModel"));
            b.phayze = PhayzeState { on, initial: on, skulls: 0, immune: false, camo_bonus: Vec::new(), jammed: false, zones_again: None, gone_rate: None };
            // LychBossSuperScript.Initialise (VERIFIED-DECOMP 58.2 @0x181355e50): each duration is
            // (int)(its initial interval x 60) (literal 60.0 @0x1843efc50), pause counts 0, enabled,
            // currentSkull 0, lastProcessElapsed = now. P-LYCH, RRBTD6_NO_LYCH.
            b.lych = LychState { tomb_health: -1, ..Default::default() };
            b.fireballs.clear();
            b.heat = HeatState::default();
            if !env_flag!("RRBTD6_NO_BLASTHEAT") {
                if let Some(m) = b.tier.as_ref().and_then(|t| t.first("OverheatTriggerModel")) {
                    let f = |k: &str| m[k].as_f64().unwrap_or(0.0) as f32;
                    b.heat = HeatState {
                        on: true,
                        max: f("maxHeatLevel"),
                        effect_cooldown: f("heatEffectCooldown"),
                        effect_duration: f("heatEffectDuration"),
                        immune_heat: f("immuneHeat"),
                        damaged_heat: f("damagedHeat"),
                        idle_delay: f("heatIdleDelay"),
                        passive: f("passiveHeatReduction"),
                        idle: f("idleHeatReduction"),
                        ice: f("iceHeatReduction"),
                        decay: f("heatDecayStrength"),
                        stun: f("stunDuration"),
                        ..Default::default()
                    };
                }
            }
            if !env_flag!("RRBTD6_NO_LYCH") {
                if let Some(m) = b.tier.as_ref().and_then(|t| t.first("LychBossSuperScriptModel")) {
                    let iv = |k: &str| (m[k].as_f64().unwrap_or(0.0) as f32 * 60.0) as i32;
                    b.lych = LychState {
                        on: true,
                        last: rc,
                        drain: (iv("drainInitialInterval"), 0, true),
                        regrow: (iv("regrowInitialInterval"), 0, true),
                        tomb: (iv("tombstoneInitialInterval"), 0, true),
                        tomb_health: -1,
                        ..Default::default()
                    };
                    // LychBossSuperScript.GetModifiedDamage / Damage (VERIFIED-DECOMP 58.2 @0x1813557e0,
                    // @0x181354c40) are HealthPercentTrigger's over etherealHealthPercentageValues
                    // (same cut, same lowestHealth and threshold tests; Damage sets currentSkull and
                    // runs EnterEtherealState for each value passed; GetModifiedDamage tail
                    // VERIFIED-DISASM: Mathf.Max(1, health - (int)(maxHealth x v))). (FinalRush at
                    // 0 health: P-LYCHFINALRUSH; rushEnabled, the boss rush's, isn't modelled.)
                    let trig = serde_json::json!({
                        "percentageValues": m["etherealHealthPercentageValues"].clone(),
                        "actionIds": [LYCH_ETHEREAL],
                        "preventFallthrough": m["preventFallthrough"].clone(),
                    });
                    let health = b.tier.as_ref().map_or(0, |t| t.health);
                    b.triggers.push(crate::boss_logic::HealthTrigger::new(&trig, health));
                }
            }
            b.timers = b.tier.as_ref().map(|t| t.behaviors.iter().enumerate().filter(|(_, m)| m["type"] == "TimeTriggerModel").map(|(k, m)| {
                let last = if m["triggerImmediately"] == true { (m["interval"].as_f64().unwrap_or(0.0) as f32 * -60.0) as i32 as i64 } else { rc };
                (k, last, 0, rc)
            }).collect()).unwrap_or_default();
        }
        // CreateSoundOnSpawnBloonModel.
        self.boss_behavior_sound("CreateSoundOnSpawnBloonModel");
        // SpawnDeathAnim.OnSpawn's trigger (@0x181362f30).
        let label = self.boss_game.as_ref().and_then(|b| b.tier.as_ref()).and_then(|t| t.first("SpawnDeathAnimModel")).and_then(|m| m["spawnAnimTrigLabel"].as_str().map(String::from));
        self.boss_cue(&label.unwrap_or_default());
    }

    /// SpawnDeathAnim (the boss's spawnAnimLength, 3 s): the boss is off its track (offTrackCount)
    /// and takes no damage for the animation, and moves from the frame after (recording
    /// boss_bloonarius_dart_204: hit from rt 78 at 20000, offTrackCount 1 to rt 180, first move at
    /// 182, first damage 191).
    /// The boss's own Process each frame: the entrance's offTrackCount goes after the animation
    /// (recording boss_bloonarius_dart_204: OT lines to rt 180).
    pub(super) fn boss_step(&mut self) {
        // (P-SHOTTOWERSET: only the new towers of the step.)
        if let Some(upto) = self.boss_game.as_ref().filter(|b| b.immunity.1 != 0 || !b.set_immune.is_empty()).map(|b| b.tower_sets.0) {
            let new: Vec<(u64, u32)> = self.towers.iter().enumerate().filter(|(_, t)| t.id > upto).map(|(k, t)| (t.id, self.tier(k).map_or(0, |x| x.set))).collect();
            let sets = &mut self.boss_game.as_mut().unwrap().tower_sets;
            for (id, set) in new {
                sets.0 = sets.0.max(id);
                sets.1.insert(id, set);
            }
        }
        self.boss_penalty_step();
        if let Some(k) = self.boss_game.as_ref().filter(|b| b.current.is_none_or(|c| bloon_idx(&self.bloons, &self.bidx, c.0).is_none())).and_then(|b| b.next) {
            self.wave_boss_spawn(k);
        }
        self.diamond_step();
        let Some((id, _)) = self.boss_game.as_ref().and_then(|b| b.current) else { return };
        if let Some(bg) = self.boss_game.as_mut() {
            let tier = bg.tier.as_ref().map_or(0, |t| t.tier as usize);
            if let Some(t) = tier.checked_sub(1).and_then(|k| bg.times.get_mut(k)) { *t += 1; }
        }
        if env_flag!("DBGBOSS") {
            let b = bloon_idx(&self.bloons, &self.bidx, id).map(|j| (self.bloons[j].boss_off, self.bloons[j].hp, self.bloons[j].dist));
            let bg = self.boss_game.as_ref().unwrap();
            eprintln!("BOSS rt {} t {:?} {:?} tier {} triggers {} queued {} flights {} heat {}", self.round_clock, self.boss_anim(id), b, bg.tier.is_some(), bg.triggers.len(), bg.spawn_times.len(), bg.flights.len(), bg.heat.level);
        }
        let death_end = self.boss_game.as_ref().map_or(0, |b| b.death_end);
        if death_end > 0 {
            // SpawnDeathAnim.Process (VERIFIED-DECOMP 58.2 @0x181363040): at endDeathAnimTime
            // offTrackCount--, IsInvulnerable off, RootObject.Destroy (no pop, no cash); then
            // BossBloonManager.BloonDestroyed (@0x181289690): currentBoss null (recording
            // x_boss_bloonarius_elite: 0 health at rt 691, offTrackCount to 871, gone from 872).
            if self.sim_elapsed >= death_end {
                if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
                    // P-BOSSGONEPLANE: its zones' mutators go with it, after the older towers' turns: their planes find their
                    // path again the frame after (recording gaps_boss/blastapopoulos_ace_005 rt 3404 / 3405).
                    // RRBTD6_NO_BOSSGONEPLANE.
                    let (seq, now) = (self.bloons[j].cseq, self.sim_elapsed as u64);
                    if !env_flag!("RRBTD6_NO_BOSSGONEPLANE") {
                        for a in self.towers.iter_mut().filter(|t| t.cseq < seq).filter_map(|t| t.air.as_mut()) {
                            a.pm_switch_from = now + 1;
                        }
                    }
                    let obj = self.bloons[j].obj;
                    // (Its portal closes with it: real vqe_Phayze, dead at 2454, at 2634.)
                    if let Some((_, _, _, at)) = self.boss_game.as_ref().and_then(|b| b.redirect).filter(|r| r.0 == id) {
                        self.boss_portal_closes(at);
                    }
                    // P-BOSSGONERATE (VERIFIED-DECOMP SpawnDeathAnim.Process 58.2 @0x181363040: the boss goes in its own Process): so do a
                    // Phayze's rate debuffs, and the older towers have had this frame's turn under them. Recording
                    // cov_bosses/cov_boss_phayze_t4 rt 1331: an Ace and a Spike Factory, due at once at the full rate, fire at 1332.
                    // RRBTD6_NO_BOSSGONERATE.
                    let rate = self.phayze_rate_debuff(usize::MAX).filter(|_| !env_flag!("RRBTD6_NO_BOSSGONERATE"));
                    if let Some(b) = self.boss_game.as_mut() {
                        b.phayze.gone_rate = rate.map(|m| (now, seq, m));
                        b.heat.gone = b.current.map(|c| (now, seq, c.1));
                        b.gone_now = Some((id, obj));
                    }
                    // (P-CDREFRACPHAYZE: and off again.)
                    if rate.is_some() && !env_flag!("RRBTD6_NO_CDREFRACPHAYZE") {
                        for t in 0..self.towers.len() {
                            self.refrac_weapon_cooldowns(t);
                        }
                    }
                    self.remove_bloon(j);
                }
                // P-ROCKSOUTLIVE (VERIFIED-DECOMP SpawnDeathAnim.Process 58.2 @0x181363040, CreatePropsOnBloonAction.OnDestroy @0x18130cf30, as
                // P-BOSSGONERATE): the rocks go with the boss in its own Process, so the older towers have had this frame's turn with them
                // still there; boss_process takes them away. Recording cov_bosses/cov_boss_blastapopoulos_t4, the boss gone at rt 3973:
                // a Boomerang Monkey sees past them, and Ezili has 49 points, not 40, from 3974. RRBTD6_NO_ROCKSOUTLIVE.
                if env_flag!("RRBTD6_NO_ROCKSOUTLIVE") {
                    self.boss_rocks_process(true);
                }
                if let Some(b) = self.boss_game.as_mut() {
                    b.current = None;
                    b.death_end = 0;
                    b.invulnerable = false;
                    if let Some(t) = b.tier.as_ref().map(|t| t.tier as u32).filter(|t| !b.wave && (1..=8).contains(t)) { b.defeated |= 1 << (t - 1); }
                }
                self.boss_destroyed();
            }
            return;
        }
        if self.boss_anim(id).is_some_and(|t| t > self.boss_entrance()) {
            if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
                self.bloons[j].boss_off = false;
            }
        }
    }

    /// BossBloonManager.BloonDestroyed (VERIFIED-DECOMP 58.2 @0x181289690), past the leaving boss:
    /// not lost, and its tier (from 1) the number of spawnRounds below Simulation.GetEndRound (all
    /// of them with gameType 5): currentBossTier++, Spawner.CeaseAllEmissions (@0x1812b1910: every
    /// round's emissions returned to the pool) and checkForVictory, with which AutoStartNextRound
    /// (@0x181289630) sends no more rounds and the round's end (Simulation.RoundEnd 58.2
    /// @0x180bf7d60) is the victory. Recordings gaps_boss/dreadbloon_super_500 rt 2024,
    /// bloonarius_super_050 rt 1987: the round ends in the frame the boss goes, no more bloons,
    /// roundTime stands. P-BOSSVICTORY, RRBTD6_NO_BOSSVICTORY.
    fn boss_destroyed(&mut self) {
        if env_flag!("RRBTD6_NO_BOSSVICTORY") || self.game_over {
            return;
        }
        let last = self.end_round as i32 - 1;
        let Some(b) = self.boss_game.as_mut().filter(|b| !b.wave) else { return };
        let Some(tier) = b.tier.as_ref().map(|t| t.tier as usize) else { return };
        if tier == b.spawn_rounds.iter().filter(|&&r| r < last).count() {
            b.victory = true;
            b.emit_imm.clear();
            // P-VICTORYLASTSPAWN: the Spawner's Process is before the boss's in the process list, so
            // what the round has due this frame still comes (recording gaps_boss/
            // bloonarius_dartling_500 rt 2549: the boss gone, Zebra 13912 made).
            // RRBTD6_NO_VICTORYLASTSPAWN.
            let due = self.round_frame + 1;
            self.pending.retain(|e| e.0 <= due && !env_flag!("RRBTD6_NO_VICTORYLASTSPAWN"));
        }
    }

    /// BossBloonManager.checkForVictory: no next round starts by itself.
    pub fn boss_victory(&self) -> bool {
        self.boss_game.as_ref().is_some_and(|b| b.victory)
    }

    /// SpawnDeathAnim.LayersExhaused (VERIFIED-DECOMP 58.2 @0x181362dc0): a boss whose model has a
    /// death animation (deathAnimTrigLabel) isn't destroyed at 0 health: offTrackCount++,
    /// set_IsInvulnerable(true), RemoveAllMutators, endDeathAnimTime = now + (int)(deathAnimLength
    /// x 60) + 1 (recording x_boss_vortex rt 3211: Vortex1 at health 0 stays where it was, untargeted,
    /// no cash, to the end at 3391). Returns true when it took the hit. P-BOSSDEATH,
    /// RRBTD6_NO_BOSSDEATH.
    pub(super) fn boss_layers_exhausted(&mut self, i: usize, dmg: i32) -> bool {
        if env_flag!("RRBTD6_NO_BOSSDEATH") {
            return false;
        }
        let id = self.bloons[i].id;
        let Some(bg) = self.boss_game.as_ref() else { return false };
        if !bg.current.is_some_and(|c| c.0 == id) || bg.death_end > 0 || dmg < self.bloons[i].hp {
            return false;
        }
        let Some((len, label)) = bg
            .tier
            .as_ref()
            .and_then(|t| t.first("SpawnDeathAnimModel"))
            .filter(|m| m["deathAnimTrigLabel"].as_str().is_some_and(|s| !s.is_empty()))
            .map(|m| (m["deathAnimLength"].as_f64().unwrap_or(0.0) as f32, m["deathAnimTrigLabel"].as_str().unwrap_or("").to_string()))
        else {
            return false;
        };
        // VERIFIED-DECOMP P-BOUNTYBOSSKILL: Bloon.Degrade (58.2 @0x1812f0160) raises the popped-BAD event (P-BOUNTYEVENTS) before anything
        // else, and only its end asks LayersExhaused: a Druid Paragon's Jungle's Bounty pays a skull's share for the boss's last hit too.
        // Recordings cov_bosses/cov_boss_lych_t4 rt 729 (+700), cov_boss_dreadbloon_t5 rt 5358 (+1100). RRBTD6_NO_BOUNTYBOSSKILL.
        let tags = &self.defs[self.bloons[i].kind].tags;
        if tags.iter().any(|t| t == "Bad") && !tags.iter().any(|t| t == "Tombstone") && !env_flag!("RRBTD6_NO_BOUNTYBOSSKILL") {
            self.bounty_event(true);
        }
        // VERIFIED-DECOMP P-BOSSPOPEMIT (the same Degrade 58.2 @0x1812f0160: every behaviour's PreDegrade comes before LayersExhaused): what is on the
        // boss goes off as on a popped bloon (UnstableConcoctionSplash.PreDegrade @0x1813793d0). Recording cov_boss_lych_elite_t5 rt 4119: the Sniper
        // Paragon's last hit, and the Alchemist 0-5-2's MoabExplode 190080 stands on the Lych for three frames. RRBTD6_NO_BOSSPOPEMIT.
        if !env_flag!("RRBTD6_NO_BOSSPOPEMIT") {
            for (pos, proj, emission, owner, rot, layer, z) in self.pop_emits_of(i, 0.0) {
                self.emit_pop(&Origin::Tower, pos, &proj, &emission, owner, rot, layer, z);
            }
        }
        let end = self.sim_elapsed + (len * 60.0) as i32 as u64 + 1;
        let b = &mut self.bloons[i];
        b.hp = 0;
        b.boss_off = true;
        b.effects.clear();
        if !env_flag!("RRBTD6_NO_BARRAGECLEARED") {
            b.barrage.clear();
        }
        let bg = self.boss_game.as_mut().unwrap();
        bg.invulnerable = true;
        bg.death_end = end;
        // (ClearAnimTriggers first: what this step had set doesn't play.)
        let now = self.sim_elapsed as u64;
        bg.cues.retain(|c| c.0 != now);
        self.boss_cue(&label);
        // Bloon.Degrade (VERIFIED-DECOMP 58.2 @0x1812f0160): PopEffect.PreDegrade (its death sound, and the pop mark: real
        // vq_Dreadbloon step 654) goes before LayersExhaused, so they come at 0 health, not when the body goes.
        let (kind, at) = (self.bloons[i].kind, self.bloons[i].pos);
        self.pop_sounds(kind, false, None);
        self.pop_mark(at, kind, None);
        true
    }

    /// A hit on the boss (bloon `i`, its health before the hit): each HealthPercentTrigger
    /// (VERIFIED-DISASM HealthPercentTrigger.Damage) runs all its actions once per threshold passed.
    pub(super) fn boss_hit(&mut self, i: usize, health: i32, dmg: i32) {
        let step = self.sim_elapsed;
        let Some(bg) = self.boss_game.as_mut() else { return };
        let mut runs: Vec<(Vec<String>, bool)> = Vec::new();
        for t in 0..bg.triggers.len() {
            let n = bg.triggers[t].damage(health, dmg);
            if let Some(left) = bg.triggers[t].skulls_left().filter(|_| n > 0) {
                bg.skull_was = Some((step, left + 1));
            }
            for _ in 0..n {
                runs.push((bg.triggers[t].action_ids.clone(), bg.triggers[t].skull_values().is_some()));
            }
        }
        for (ids, skull) in runs {
            if skull {
                if self.boss_skull_ignored(i) {
                    continue;
                }
                self.bounty_event(true);
                self.boss_skull_ice(i);
            }
            self.boss_run_actions(i, &ids);
        }
        if health > 0 && health <= dmg && self.boss_game.as_ref().is_some_and(|b| b.lych.on) && !env_flag!("RRBTD6_NO_LYCHFINALRUSH") {
            self.boss_tomb_final_rush();
        }
    }

    /// VERIFIED-DECOMP P-ECLIPSESKULL: AbilityTriggerEclipse.Process (58.2 @0x1811242a0: the Ice Paragon's Eclipse, fadeInDuration 5 s, then
    /// darkDuration 20 s) sets a flag on the Simulation as it goes dark and clears it at the end; HealthPercentTrigger.Trigger (@0x181352a20;
    /// LychBossSuperScript.EnterEtherealState @0x1813551b0 the same) then takes the ice off and runs no action, nor the skull's event: once
    /// per Eclipse and once per boss (hasIgnoredTrigger). The hit is still cut at the skull. Recording cov_bosses/cov_boss_blastapopoulos_t5:
    /// cast at rt 3180, dark at 3480, the skull at 3650 stops nothing, the next shot of the same frame hurts; the one at 4138 is as usual.
    /// cov_boss_blastapopoulos_elite_t5's at 3318, still fading in, counts. RRBTD6_NO_ECLIPSESKULL.
    pub(super) fn boss_skull_ignored(&mut self, i: usize) -> bool {
        const FADE_IN: u64 = 300;
        const DARK: u64 = 1200;
        if env_flag!("RRBTD6_NO_ECLIPSESKULL") {
            return false;
        }
        let now = self.steps as u64;
        let Some(cast) = self.towers.iter().flat_map(|t| t.ability_slow_zones.iter()).filter(|(z, _)| z.id == "IceParagon:Eclipse").map(|x| x.1).max() else { return false };
        let id = self.bloons[i].id;
        let Some(bg) = self.boss_game.as_mut() else { return false };
        if now < cast + FADE_IN || now >= cast + FADE_IN + DARK || bg.eclipse_used == cast + 1 || bg.skull_ignored.contains(&id) {
            return false;
        }
        bg.eclipse_used = cast + 1;
        bg.skull_ignored.push(id);
        self.boss_skull_ice(i);
        true
    }

    /// VERIFIED-DECOMP P-SKULLICE: HealthPercentTrigger.Trigger (58.2 @0x181352a20), unless repeatFirst, takes every mutator whose
    /// id holds "IceParagon" off the boss (Mutable.RemoveMutatorsByKey @0x1812775d0, String.Contains) before the skull's actions;
    /// a zone's comes back only by coming in again (SlowBloonsZone.BloonEnter @0x1810c0f80). Recording cov_bosses/
    /// cov_boss_blastapopoulos_elite_t5 rt 3318: IceParagon:Eclipse, map-wide, goes with the skull; full speed from 3439.
    /// RRBTD6_NO_SKULLICE.
    pub(super) fn boss_skull_ice(&mut self, i: usize) {
        const KEY: &str = "IceParagon";
        if env_flag!("RRBTD6_NO_SKULLICE") {
            return;
        }
        if self.bloons[i].effects.iter().any(|e| e.id.contains(KEY)) {
            self.boss_dots_gone(i, |e| e.id.contains(KEY));
            self.bloons[i].effects.retain(|e| !e.id.contains(KEY));
        }
        let b = &self.bloons[i];
        let off: Vec<(u64, u32)> = b.zone_in.iter().filter(|z| !b.zone_off.contains(z)
            && self.zones_now.iter().any(|(_, _, n)| n.src == **z && n.id.contains(KEY))).copied().collect();
        self.bloons[i].zone_off.extend(off);
    }

    /// P-LYCHFINALRUSH: LychBossSuperScript.Damage (VERIFIED-DECOMP 58.2 @0x181354c40) at 0 health: tombstoneEnabled off and
    /// every "Tombstone"-tagged bloon's TombstoneSpawner.FinalRush (@0x181363800): tombstoneTier = rushTier, enabled off,
    /// the rushActionIds actions. Recording gaps_boss/lych_ace_005 rt 2553: UndeadMoabs at 2554, 2560, 2566.
    /// RRBTD6_NO_LYCHFINALRUSH.
    fn boss_tomb_final_rush(&mut self) {
        let Some(bg) = self.boss_game.as_mut() else { return };
        bg.lych.tomb.2 = false;
        let (minions, n) = (bg.minions.clone(), bg.tombs.len());
        for k in 0..n {
            let Some(tb) = self.boss_game.as_mut().and_then(|b| b.tombs.get_mut(k)) else { return };
            if bloon_idx(&self.bloons, &self.bidx, tb.id).is_none() {
                continue;
            }
            let Some(m) = minions.get(&tb.model).filter(|m| m.tags.iter().any(|t| t == "Tombstone")) else { continue };
            let Some(sp) = m.behaviors.iter().find(|b| b["type"] == "TombstoneSpawnerModel") else { continue };
            tb.tier = sp["rushTier"].as_i64().unwrap_or(0) as i32;
            tb.enabled = false;
            let ids: Vec<String> = sp["rushActionIds"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
            self.boss_tomb_actions(k, &m.behaviors, &ids);
        }
    }

    /// VERIFIED-DECOMP P-BOSSDOTGONE: DamageOverTime.OnDestroy (58.2 @0x181324270) runs CheckTick, so a boss
    /// action that clears a DamageOverTime deals the tick due that frame first (recording gaps_boss/
    /// lych_dartling_500 rt 999: Laser Shock last ticked at 943, interval 57, the skull at 1000 stops the
    /// hit at 9332 and the shock takes 20 more: 9312; the skulls at 316 and 1804, no tick due, stay at
    /// theirs). RRBTD6_NO_BOSSDOTGONE.
    fn boss_dots_gone(&mut self, i: usize, gone: impl Fn(&Effect) -> bool) {
        if env_flag!("RRBTD6_NO_BOSSDOTGONE") {
            return;
        }
        let clock = self.round_clock;
        let b = &self.bloons[i];
        let dt = dmg_tags(&self.defs[b.kind], b, self.boss_game.as_ref());
        let due: Vec<DotTick> = b
            .effects
            .iter()
            .enumerate()
            .filter(|(k, e)| gone(e) && !b.effects[..*k].iter().any(|x| x.id == e.id))
            .filter_map(|(_, e)| match e.kind {
                EffectKind::Dot { damage, interval, tick, immune, ref mods, by, .. } if clock - tick as i64 >= interval as i32 as i64 => {
                    let dmg = dot_damage(damage, mods, &dt, mods.iter().any(|m| m.sauda.is_some()).then(|| affl_snap(&b.effects)).as_ref());
                    Some((b.id, dmg, immune, e.owner, e.distribute, e.id.clone(), tick as f32, e.seq, by))
                }
                _ => None,
            })
            .collect();
        if due.is_empty() {
            return;
        }
        // (Dealt inside the hit that set the action off: its own state comes back after.)
        let hit = (self.hit_cash, self.hit_tower, self.pop_in_process, self.distribute, self.hit_orig_imm, self.damage_tally);
        let waiting = std::mem::replace(&mut self.expiry_dots, due);
        self.expiry_ticks(&mut Default::default());
        self.expiry_dots = waiting;
        (self.hit_cash, self.hit_tower, self.pop_in_process, self.distribute, self.hit_orig_imm, self.damage_tally) = hit;
    }

    /// BloonBehaviors' PerformAction for every action model with one of these actionIds, in the
    /// boss's behaviour order (Trigger gathers them by id in Initialise).
    pub(super) fn boss_run_actions(&mut self, i: usize, ids: &[String]) {
        let Some(tier) = self.boss_game.as_ref().and_then(|b| b.tier.clone()) else { return };
        for id in ids {
            if id == LYCH_ETHEREAL {
                self.boss_lych_enter_ethereal(i);
                continue;
            }
            for (ai, a) in tier.behaviors.iter().enumerate() {
                if a["actionId"] != id.as_str() {
                    continue;
                }
                self.boss_action(i, ai, a);
            }
        }
    }

    /// Spawner.spawnOverrideThisFrame (P-PHAYZEREDIRECT): the path and distance a Spawner emission
    /// starts at, while a live boss's RedirectBloonSpawning origin is on the map (Map.IsPointOnMap).
    pub(crate) fn spawn_redirect(&self) -> Option<(u8, f32)> {
        let (id, path, c, pt) = self.boss_game.as_ref()?.redirect?;
        bloon_idx(&self.bloons, &self.bidx, id)?;
        on_map(pt, 0.0).then_some((path, c))
    }

    /// One of a boss sound behaviour's clips ("sounds", or "sound"), at most `limit` of its group
    /// at once.
    fn boss_sound(&mut self, b: &serde_json::Value, limit: Option<u32>) {
        let names: Vec<String> = b["sounds"].as_array().into_iter().flatten().chain(Some(&b["sound"])).filter_map(|v| v.as_str().filter(|s| !s.is_empty()).map(String::from)).collect();
        let kind = b["type"].as_str().unwrap_or("");
        let room = match kind {
            "CreateSoundOnActionModel" => Room::action(b["actionId"].as_str().unwrap_or("")),
            "FireballActionModel" => Room::action(b["actionId"].as_str().unwrap_or("")),
            "OverheatTriggerModel" => Room::OVERHEAT,
            "PlaySoundActionModel" => Room::BOSS_PLAY,
            _ => Room::limited(kind, kind, limit.unwrap_or(1) as i32, 5),
        };
        self.sound(&names, room);
    }

    /// The boss's sound behaviour of this type, if its model has one.
    fn boss_behavior_sound(&mut self, kind: &str) {
        let Some(tier) = self.boss_game.as_ref().and_then(|b| b.tier.clone()) else { return };
        for b in tier.behaviors.iter().filter(|b| b["type"] == kind) {
            self.boss_sound(b, b["limit"].as_u64().map(|l| l as u32));
        }
        // (The armour behaviours are the Diamondback's tail's.)
        for b in self.diamond_tail_behaviors(kind) {
            self.boss_sound(&b, b["limit"].as_u64().map(|l| l as u32));
        }
    }

    /// CreateSoundOnDamageArmourModel / CreateSoundOnBreakArmourModel of the boss `kind` (recording sound_boss_phayze: group
    /// "PhayzeDS" limit 2, "PhayzeABS" limit 1, both 5 frames).
    fn boss_armour_sound(&mut self, kind: usize, broke: bool) {
        let Some(tier) = self.boss_game.as_ref().and_then(|b| b.tier.clone()) else { return };
        let (ty, room) = if broke { ("CreateSoundOnBreakArmourModel", Room::ARMOUR_BREAK) } else { ("CreateSoundOnDamageArmourModel", Room::ARMOUR_HIT) };
        let room = room.of(&self.defs[kind].base_id, false);
        for b in tier.behaviors.iter().filter(|b| b["type"] == ty).cloned().chain(self.diamond_tail_behaviors(ty)) {
            let names: Vec<String> = b["sounds"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
            self.sound(&names, room);
        }
    }

    /// What else a boss shows on the map, display only: (its key, effect, place with height, scale). The Blastapopoulos's fireballs
    /// (FireballAction.MoveFireballs, VERIFIED-DECOMP 58.2 @0x1813103c0: height curvePosY and size curveScale at the share of the way
    /// flown) and magma pools (MagmaPoolMutator's display on the tower hit), the Phayze's portal (RedirectBloonSpawning @0x1812657e0).
    pub fn boss_shows(&self) -> Vec<(u64, String, [f32; 3], f32)> {
        let Some(bg) = self.boss_game.as_ref() else { return Vec::new() };
        let Some(tier) = bg.tier.as_ref() else { return Vec::new() };
        let model = |kind: &str| tier.behaviors.iter().find(|m| m["type"] == kind);
        let mut out = Vec::new();
        let tower = |id: u64| self.towers.iter().find(|t| t.id == id).map(|t| t.pos);
        if let Some(m) = model("FireballActionModel") {
            let curve = bg.curves.get(m["animationCurveId"].as_str().unwrap_or(""));
            for (p, id) in &bg.fireballs {
                let (Some(to), Some(fx)) = (tower(*id), m["fireballDisplay"].as_str()) else { continue };
                let from = bg.thrown.iter().find(|t| t.0 == *id).map_or(*p, |t| t.1);
                let way = |a: [f32; 2]| ((a[0] - to[0]).powi(2) + (a[1] - to[1]).powi(2)).sqrt();
                let t = 1.0 - way(*p) / way(from).max(1e-3);
                let (h, k) = curve.map_or((0.0, 1.0), |c| (c.y.evaluate(t), c.scale.evaluate(t)));
                out.push((1 << 40 | *id, fx.to_string(), [p[0], h, p[1]], k));
            }
            for (id, _) in &bg.magma {
                if let (Some(p), Some(fx)) = (tower(*id), m["magmaPoolDisplay"].as_str()) {
                    out.push((2 << 40 | *id, fx.to_string(), [p[0], 0.0, p[1]], 1.0));
                }
            }
        }
        if let (Some(m), Some((id, _))) = (model("RemoveAllDotActionModel"), bg.current) {
            // PlayEffect (VERIFIED-DECOMP 58.2 @0x181317ea0): on the boss's display for effectLifespan (real vq5_Blastapopoulos: where the
            // boss is in every picture, effectOffsetY not seen).
            let life = (m["effectLifespan"].as_f64().unwrap_or(0.0) * 60.0) as u64;
            if let (true, Some(fx), Some(j)) = (bg.burnoff > 0 && self.sim_elapsed as u64 - bg.burnoff.min(self.sim_elapsed as u64) < life, m["effect"].as_str(), bloon_idx(&self.bloons, &self.bidx, id)) {
                let b = &self.bloons[j];
                out.push((5 << 40 | bg.burnoff, fx.to_string(), [b.pos[0], b.height, b.pos[1]], 1.0));
            }
        }
        if let Some((key, fx, p)) = self.diamond_traverse() {
            // (At z 250: _UNK_1843f0154.)
            out.push((6 << 40 | key, fx, [p[0], 250.0, p[1]], 1.0));
        }
        if let (Some((id, _, _, pt)), Some(m)) = (bg.redirect, model("RedirectBloonSpawnActionModel")) {
            // (Another at each place: its opening plays again. Height 2 in every real picture.)
            let place = (pt[0].to_bits() ^ pt[1].to_bits().rotate_left(16)) as u64;
            if let Some(fx) = m["portalAsset"].as_str().filter(|_| bloon_idx(&self.bloons, &self.bidx, id).is_some()) {
                out.push((3 << 40 | place, fx.to_string(), [pt[0], 2.0, pt[1]], 1.0));
            }
        }
        if let Some(fx) = model("PhayzeBehaviorModel").filter(|_| self.phayze_jamming()).and_then(|m| m["camoRemovalTowerDisplay"].as_str()) {
            // (RemoveCamoDetectionTowerMutator.Mutate @0x1814ca2b0 adds the icon last, and returns false before it when a FilterInvisible is
            // on already: only towers whose sight was given wear it. Real vq_Phayze: none of the eight Snipers 5-0-0 does.)
            for (_, tw) in self.towers.iter().enumerate().filter(|&(t, _)| self.buffs.get(t).is_some_and(|b| b.camo_jammed)) {
                out.push((4 << 40 | tw.id, fx.to_string(), [tw.pos[0], 0.0, tw.pos[1]], 1.0));
            }
        }
        out
    }

    /// What a shot burnt up by the overheat leaves (OverheatTriggerModel.projectileExplosionEffect).
    pub(super) fn boss_burn_fx(&self) -> Option<String> {
        let tier = self.boss_game.as_ref()?.tier.as_ref()?;
        let fx = tier.first("OverheatTriggerModel")?["projectileExplosionEffect"].as_str()?;
        Some(fx.to_string()).filter(|f| !f.is_empty())
    }

    /// RedirectBloonSpawning.OnDestroy (VERIFIED-DECOMP 58.2 @0x181265440): portalExpiryEffect where the portal was. Display only.
    pub(super) fn boss_portal_closes(&mut self, at: [f32; 2]) {
        let fx = self.boss_game.as_ref().and_then(|b| b.tier.as_ref()).and_then(|t| {
            let m = t.first("RedirectBloonSpawnActionModel")?;
            Some(m["portalExpiryEffect"]["assetId"].as_str()?.to_string())
        });
        if let Some(fx) = fx {
            self.end_effects(at, 2.0, &[(fx, 1.0)], &[], &[]);
        }
    }

    /// ReflectProjectilesInRadiusAction.Process (VERIFIED-DECOMP 58.2 @0x181376170) sets the display's ShieldOn while its finalTick lasts.
    pub fn boss_shield_on(&self) -> bool {
        self.boss_game.as_ref().is_some_and(|b| b.reflect.iter().any(|r| r.1 >= self.round_clock))
    }

    /// Bloon.UpdateArmourDamageState (VERIFIED-DECOMP 58.2 @0x1812f5670): 1 above three quarters of the armour, 2 above half, 3 above a
    /// quarter, 4 above nothing, 0 without.
    pub fn boss_armour_state(&self) -> i32 {
        let Some(a) = self.boss_game.as_ref().and_then(|b| b.armour.last()) else { return 0 };
        match a.hp as f32 / a.max.max(1) as f32 {
            x if x > 0.75 => 1,
            x if x > 0.5 => 2,
            x if x > 0.25 => 3,
            x if x > 0.0 => 4,
            _ => 0,
        }
    }

    /// DisplayNode.SetAnimTrigger on the boss's display (an empty name: nothing). Display only: boss_look.rs plays it.
    fn boss_cue(&mut self, name: &str) {
        let now = self.sim_elapsed as u64;
        if let Some(bg) = self.boss_game.as_mut().filter(|_| !name.is_empty()) {
            bg.cues.retain(|c| c.0 + 600 > now);
            bg.cues.push((now, name.to_string()));
        }
    }

    /// One action model's PerformAction on the boss (bloon `i`).
    fn boss_action(&mut self, i: usize, ai: usize, a: &serde_json::Value) {
        let rc = self.round_clock;
        let f = |key: &str| a[key].as_f64().unwrap_or(0.0) as f32;
        match a["type"].as_str().unwrap_or("") {
            "PlayAnimTriggerActionModel" | "AbsorbTowerBuffsActionModel" => self.boss_cue(a["triggerName"].as_str().unwrap_or("")),
            "DashForwardsActionModel" => self.boss_cue(a["dashAnimationName"].as_str().unwrap_or("")),
            // (PhayzeBehavior.TogglePhayzeTimerEffects @0x18135cdc0; real vq_Phayze: in at 220, out at 940, in at 1660.)
            "PhayzeTimerActionModel" => self.phayze_cue(if a["restore"] == true { "enterCamoImmunityAnimationName" } else { "exitCamoImmunityAnimationName" }),
            _ => {}
        }
        match a["type"].as_str().unwrap_or("") {
            // P-LYCHABSORB, RRBTD6_NO_LYCHABSORB.
            "AbsorbTowerBuffsActionModel" if !env_flag!("RRBTD6_NO_LYCHABSORB") => self.boss_absorb_buffs(i, f("radius")),
            // SpawnBloonsAction.PerformAction (VERIFIED-DECOMP @0x181330880, 58.2): spawnCount
            // spawn times at now - (int)(i x spawnOverTime x -60) + 1.
            "SpawnBloonsActionModel" => {
                let count = a["spawnCount"].as_i64().unwrap_or(0) as i32;
                let over = f("spawnOverTime");
                let bg = self.boss_game.as_mut().unwrap();
                for k in 0..count {
                    let due = rc - ((k as f32 * over * -60.0) as i32) as i64 + 1;
                    bg.spawn_times.push((due, ai));
                }
            }
            // PlayAnimTriggerAction.PerformAction (VERIFIED-DECOMP @0x181313c40, 58.2): the animation
            // trigger, and with pauseMovementDuration > 0 a PauseMovementMutator ("PauseMovement",
            // Mutate @0x181312ff0: BloonModel.set_Speed(0)) for (int)(duration x 60) frames
            // (recording boss_bloonarius_super_300: PauseMovement:149 the frame after the 75% hit,
            // the boss still for 150 frames).
            "PlayAnimTriggerActionModel" if !env_flag!("RRBTD6_NO_BOSSPAUSE") => {
                let d = f("pauseMovementDuration");
                if d > 0.0 {
                    let frames = (d * 60.0) as i32 as f32;
                    let now = self.sim_elapsed;
                    self.effect_seq += 1;
                    let seq = self.effect_seq;
                    let b = &mut self.bloons[i];
                    b.effects.retain(|e| &*e.id != "PauseMovement");
                    boss_effect(&mut b.effects, Effect { mutr: 0, orig: 0, model: 0, glue: 0, src: 0, overlay: Default::default(), seq, kind: EffectKind::Slow { mult: 0.0, glue: 0, bonus: 0.0, tm: None }, id: "PauseMovement".into(), frames_left: frames, total: frames, added: now, layers: u32::MAX, owner: 0, distribute: (false, false), keep: true });
                }
            }
            // WaitForSecondsAction.PerformAction (VERIFIED-DECOMP @0x1813337b0, 58.2): startingTime =
            // roundTime, isTimerOn (a second PerformAction restarts it).
            "WaitForSecondsActionModel" => {
                let bg = self.boss_game.as_mut().unwrap();
                bg.waits.retain(|w| w.0 != ai);
                bg.waits.push((ai, rc));
            }
            // P-BLASTROCKS: CreatePropsOnBloonAction.SpawnPropsInCircle (VERIFIED-DECOMP 58.2
            // @0x18130d700): rockAmount props (30441) about the boss, rock i at its position + (0,
            // rockCircleRadius) turned i x 360 / rockAmount clockwise (Vector2.Rotate), each one's
            // rotation NextDouble x 180, scale propScale, height the terrain's; PropBase.OnPlace adds
            // its blocker area. Recording gaps_boss/blastapopoulos_dartling_050 rt 484: six draws and
            // six PropBlastRock areas whose first vertices this gives to 1e-4; gone 720 frames on.
            // RRBTD6_NO_BLASTROCKS.
            "CreatePropsOnBloonActionModel" if !env_flag!("RRBTD6_NO_BLASTROCKS") => {
                let c = [self.bloons[i].pos[0], -self.bloons[i].pos[1]];
                let now = self.sim_elapsed;
                self.boss_rock_circle(a, c, now);
            }
            // SECTION: DashForwardsAction
            // P-BOSSDASH: DashForwardsAction.PerformAction (VERIFIED-DECOMP 58.2 @0x1813659e0): endPos
            // = Bloon.PercThroughMap + dashDistance, isDashing; AddSpeedMutator (@0x181365280) takes
            // the "SetSpeedPercent" and "DashSpeed" mutators off and adds the model's Mutator
            // ("DashSpeed", speed x speedMultiplier) for good. Process ends it (`boss_dash_process`).
            // Recording gaps_boss/phayze_ninja_005: the 75% skull at rt 572, SkullDelay's Dash at
            // 692 (SetSpeedPercent gone, DashSpeed on), the Phayze +0.76267 a frame (0.014667 x
            // ShieldSpeedBoost 1.3 x 40) from 693. setSpeed (SetSpeedAmountMutator) is false on
            // all 20 dash models of the 58.2 data, so it isn't ported; PreCollision (@0x181365a30, expires some
            // projectiles meeting the dashing boss) is P-DASHEXPIRE. RRBTD6_NO_BOSSDASH.
            "DashForwardsActionModel" if !env_flag!("RRBTD6_NO_BOSSDASH") => {
                let end = self.perc_through_map(&self.bloons[i]) + f("dashDistance");
                self.boss_game.as_mut().unwrap().dash = Some((ai, end));
                self.boss_dash_speed(i, f("speedMultiplier"));
            }
            // SetInvulnerableAction.SetInvulnerable (VERIFIED-DECOMP @0x181319650, 58.2; not Diamondback
            // or Lych, whose own behaviours take it): set adds the InvulnerableMutator unless the boss
            // has one (Mutate @0x181354390: BloonModel.isInvulnerable), unset removes it.
            "SetInvulnerableActionModel" if !env_flag!("RRBTD6_NO_BOSSINVULN") => {
                self.boss_game.as_mut().unwrap().invulnerable = a["set"] == true;
            }
            // SetSpeedPercentAction.PerformAction (VERIFIED-DECOMP @0x181330610, 58.2): revert removes
            // the "SetSpeedPercent" mutators; else with time or distance 0 the SpeedPercentMutator
            // (Mutate @0x1814ccf30: speed x percent) stays on; else its percent becomes
            // (distance / time) / BloonModel.speed for (int)(time x 60) frames (a negative distance
            // moves the boss back). STAND-IN: isImmuneToSlow (Mutate keeps only speed-ups) isn't
            // exported for bosses; taken as false.
            "SetSpeedPercentActionModel" if !env_flag!("RRBTD6_NO_BOSSSPEED") => {
                if a["revert"] == true {
                    self.bloons[i].effects.retain(|e| &*e.id != "SetSpeedPercent");
                    self.boss_game.as_mut().unwrap().speed_on.clear();
                } else {
                    let (time, dist) = (f("time"), f("distance"));
                    let (mult, frames) = if time == 0.0 || dist == 0.0 {
                        let on = &mut self.boss_game.as_mut().unwrap().speed_on;
                        if !on.contains(&ai) {
                            on.push(ai);
                        }
                        (f("percent"), 999_999_999.0)
                    } else {
                        let speed = self.defs[self.bloons[i].kind].speed;
                        if speed == 0.0 {
                            return;
                        }
                        ((dist / time) / speed, (time * 60.0) as i32 as f32)
                    };
                    let now = self.sim_elapsed;
                    self.effect_seq += 1;
                    let seq = self.effect_seq;
                    let b = &mut self.bloons[i];
                    b.effects.retain(|e| &*e.id != "SetSpeedPercent");
                    boss_effect(&mut b.effects, Effect { mutr: 0, orig: 0, model: 0, glue: 0, src: 0, overlay: Default::default(), seq, kind: EffectKind::Slow { mult, glue: 0, bonus: 0.0, tm: None }, id: "SetSpeedPercent".into(), frames_left: frames, total: frames, added: now, layers: u32::MAX, owner: 0, distribute: (false, false), keep: true });
                }
            }
            // SECTION: StunTowersInRadiusAction
            // StunTowersInRadiusAction.PerformAction (VERIFIED-DECOMP 58.2 @0x181332a10): each tower
            // (Factory order) but a power tower, one suspended (Tower+0xbc, IsSuspended) or
            // whose model has ignoreStun or baseId "Spirit-Tower" (a Beast Handler pet stuns its handler
            // instead), within radius (Vector2.DistanceSquared <= radius^2) of the boss, gets the
            // TowerFreezeMutator for (int)(stunDuration x 60) frames (x paragonStunTimeMultiplier on a
            // paragon) with its sub-towers (AddMutatorIncludeSubTowers). TowerFreezeMutator.Mutate
            // (@0x1814cd850) skips cantBeStunned too, and BehaviorMutator.StunTower (@0x181270ac0) sets
            // every WeaponModel.isStunned, which Weapon.Process (@0x180f41f80) won't fire through
            // (recording x_boss_vortex: no throws from rt 287 to 1246, 16 s).
            "StunTowersInRadiusActionModel" if !env_flag!("RRBTD6_NO_BOSSSTUN") => {
                let (r, dur, pmul) = (f("radius"), f("stunDuration"), f("paragonStunTimeMultiplier"));
                self.boss_stun_towers(i, r, dur, pmul, a["towerStunEffect"].as_str().unwrap_or(""));
            }
            // DestroyProjectilesInRadiusAction.PerformAction (VERIFIED-DECOMP 58.2 @0x18130e260): each
            // projectile (Factory order) but a PowerProjectile (ignorePowerProjectiles) or a
            // DontDestroyOnContinue one, within radius of the boss, is destroyed (its effect is visual)
            // through its vtable 0x808: slot 109 (0x138 + 109 x 16) = Projectile.Expire (@0x180fb1d20:
            // Expired(false), then Exhausted), so its CreateProjectileOnExpire / OnExhaust children are
            // made where it was (recording gaps_boss/vortex_bomb_005 rt 300: the 0-0-5's eight shells
            // leave eight pierce-24 blasts at their spots, which hit Vortex1 at 301). The children come
            // after the walk (it enumerates a copy: the game keeps them, in radius). In a collision
            // pass (main or instant) they're made at the next sweep (INFERRED: the pass's list
            // can't change under it). P-BOSSDESTROYEXPIRE,
            // RRBTD6_NO_BOSSDESTROYEXPIRE (the older stand-in: removed silently).
            "DestroyProjectilesInRadiusActionModel" if !env_flag!("RRBTD6_NO_BOSSDESTROY") => {
                let pos = self.bloons[i].pos;
                let (r, ign) = (f("radius"), a["ignorePowerProjectiles"] == true);
                // (Run from a hit in the CollisionChecker, before the shots move this frame: a
                // shot is where it began the frame (recording x_boss_vortex_elite rt 1385: a Bomb shot
                // 58.19 from VortexElite1 at the frame's start, 60.55 after its move, destroyed;
                // x_boss_vortex rt 1262: shots past the cursor, not moved yet, kept at 83). P-BOSSDESTROYPREV, RRBTD6_NO_BOSSDESTROYPREV.)
                let early = self.in_collide && !env_flag!("RRBTD6_NO_BOSSDESTROYPREV");
                let cursor = self.proj_cursor;
                if early {
                    self.boss_wipe = Some((self.sim_elapsed as u64, pos, r * r));
                }
                let mut gone = Vec::new();
                let mut gone_at: Vec<[f32; 2]> = Vec::new();
                // VERIFIED-DECOMP P-BOSSDESTROYUNMOVED (process list 58.2 @0x181280dc0): run from the boss's own Process (a TimeTrigger), a
                // shot made after the boss comes later in the process list, so it hasn't moved this
                // frame (TravelStrait.Process): it's tested, and expires, where it began the frame
                // (recordings gaps_boss/vortex_dart_500 rt 300: the Ultra-Juggernaut's balls at
                // (-82.63, -2.87), one move short of the clone's; vortex_bomb_005 rt 600: the 0-0-5's
                // cluster bombs). RRBTD6_NO_BOSSDESTROYUNMOVED.
                let unmoved_after = (!self.in_collide && !self.in_instant && !env_flag!("RRBTD6_NO_BOSSDESTROYUNMOVED")).then_some(self.bloons[i].cseq);
                // P-OVERTIMEBORN: a weapon's EmissionOverTime makes its shots in its own Process (VERIFIED-DECOMP
                // @0x180f2a9f0), at its own place in the process list: one made after the boss comes after
                // the boss's Process, so the shot it makes this frame isn't there yet (recording
                // gaps_boss/vortex_dand_l20 rt 2700: DanD's third flying past the tier's 45 s blast).
                // RRBTD6_NO_OVERTIMEBORN.
                let (boss_born, now4) = (self.bloons[i].born, self.sim_elapsed * 4);
                // P-SKULLINSTPREV: an instant shot's hit comes in its tower's own Process (InstantDamageEmission.Emit 58.2 @0x180f33870), so
                // a shot newer than that tower's attack, later in the process list, hasn't moved yet: it is tested, and expires, where it
                // began the frame. Recording cov_bosses/cov_boss_vortex_elite_t5 rt 720: the Sniper Paragon breaks the skull; shot 13765 goes,
                // 59.90 off then and 65.8 after its move, shot 13783, 60.85 and 59.47, stays. RRBTD6_NO_SKULLINSTPREV.
                let shooter = self.in_instant && !env_flag!("RRBTD6_NO_SKULLINSTPREV");
                let inst_after = shooter.then(|| self.projectiles.get(self.proj_cursor).map(|p| p.owner)).flatten()
                    .and_then(|o| self.towers.iter().find(|t| t.id == o)).and_then(|t| t.attack_born.values().copied().min());
                let own = unmoved_after.is_some() && !env_flag!("RRBTD6_NO_OVERTIMEBORN");
                // P-SPLASHAFTERSKULL: a sticky bomb's DamageOverTime ticks before its ProjectileOverTime (P-DOTKILLEMIT): the
                // explosion is made after the skull that tick sets off, so it isn't there yet (recording
                // gaps_boss/vortex_ninja_005 rt 543: it hits at 544). RRBTD6_NO_SPLASHAFTERSKULL.
                let splash = if unmoved_after.is_some() && !env_flag!("RRBTD6_NO_SPLASHAFTERSKULL") {
                    let sn = &self.boss_game.as_ref().unwrap().splash_new;
                    if sn.0 == self.sim_elapsed { sn.1.clone() } else { Vec::new() }
                } else {
                    Vec::new()
                };
                for (pi, p) in self.projectiles.iter_mut().enumerate() {
                    if own && p.born >= now4 && p.ot_born > boss_born || splash.contains(&p.uid) {
                        continue;
                    }
                    let fx = p.spec.boss_fx.unwrap_or([true, false, false, false, false]);
                    if (ign && fx[1]) || fx[3] || p.boss_gone {
                        continue;
                    }
                    // P-ALTEMITLATE (VERIFIED-DECOMP AlternateProjectile.GetEmission @0x180f8e2f0): an alternate's Emission, made
                    // at its first use, comes after a boss made before that, so its shot of this frame isn't there yet.
                    // Recording gaps_boss/vortex_dand_l20 rt 2700. RRBTD6_NO_ALTEMITLATE.
                    if unmoved_after.is_some_and(|c| self.late_shots.iter().any(|s| s.0 == self.sim_elapsed as u64 && s.1 == p.uid && s.2 > c)) && !env_flag!("RRBTD6_NO_ALTEMITLATE") {
                        continue;
                    }
                    // (The pass has moved the shots up to its cursor: those are back at `prev`.)
                    // VERIFIED-DECOMP P-SKULLINSTANT: InstantDamageEmission.Emit (58.2 @0x180f33870) sets the new shot's Position to
                    // Target.get_Position right after BaseEmit, so an instant shot made this frame is on its target already, not at
                    // the muzzle: cov_boss_vortex_t4 rt 900, the Sniper 0-1-5's extra bullet, waiting for the next frame's pass,
                    // goes with the boss's timed blast. RRBTD6_NO_SKULLINSTANT.
                    let placed = p.spec.instant && p.born >= now4 && !env_flag!("RRBTD6_NO_SKULLINSTANT");
                    let unmoved = !placed && (unmoved_after.is_some_and(|c| p.cseq > c) || inst_after.is_some_and(|a| p.born > a));
                    let at = if (early && pi <= cursor) || unmoved { p.prev } else { p.pos };
                    let (dx, dy) = (pos[0] - at[0], pos[1] - at[1]);
                    if !(r * r < dx * dx + dy * dy) {
                        p.boss_gone = true;
                        if unmoved || (early && pi <= cursor && !env_flag!("RRBTD6_NO_BOSSGONEKIDS")) {
                            p.pos = p.prev;
                        }
                        // P-SKULLTARGETSPOT: what it makes at its Target (useTargetPosition) is made in the boss's Process, so a
                        // Target newer than the boss hasn't moved this frame either. Recording gaps_boss/vortex_sub_050 rt
                        // 2100: Black 2128 is hit where it was at 2099. RRBTD6_NO_SKULLTARGETSPOT.
                        if let Some(c) = unmoved_after.filter(|_| p.spec.on_exhaust.iter().any(|e| e.use_target) && !env_flag!("RRBTD6_NO_SKULLTARGETSPOT")) {
                            let b = p.target.and_then(|id| bloon_idx(&self.bloons, &self.bidx, id)).map(|j| &self.bloons[j]);
                            if let Some(b) = b.filter(|b| b.cseq > c && b.prev[0].is_finite()) {
                                p.target_cache = Some([b.prev[0] + p.inst_off[0], b.prev[1] + p.inst_off[1]]);
                                p.target = None;
                                p.target_obj = None;
                            }
                        }
                        gone.push(p.uid);
                        gone_at.push(at);
                    }
                }
                // destroyedItemEffect where each shot was (display only).
                if let Some(fx) = a["destroyedItemEffect"].as_str().filter(|s| !s.is_empty()) {
                    for at in gone_at {
                        self.place_fx.push((at, fx.to_string(), 1.0));
                    }
                }
                if !env_flag!("RRBTD6_NO_BOSSDESTROYEXPIRE") {
                    // (In a collision pass (the main one or the instant hits') the list can't change
                    // under it: made at the sweep after it.)
                    if self.in_collide || self.in_instant || self.emit_busy {
                        self.boss_expire.extend(gone);
                    } else {
                        self.boss_expire_now(gone, unmoved_after.map(|c| (c, boss_born, pos, r * r)));
                    }
                }
            }
            // SECTION: ReflectProjectilesInRadiusAction
            // ReflectProjectilesInRadiusAction.PerformAction (VERIFIED-DECOMP 58.2 @0x181376120):
            // finalTick = roundTime - (int)(lifespan x -60); Initialise squares the radii.
            "ReflectProjectilesInRadiusActionModel" if !env_flag!("RRBTD6_NO_BOSSREFLECT") => {
                let fin = rc - (f("lifespan") * -60.0) as i32 as i64;
                let (inner, outer) = (f("innerRadius"), f("outerRadius"));
                let bg = self.boss_game.as_mut().unwrap();
                bg.reflect.retain(|x| x.0 != ai);
                bg.reflect.push((ai, fin, inner * inner, outer * outer, f("reflectionDamper"), a["onlyIfImmune"] == true));
            }
            // Visual / sound only.
            // SpawnBloonsUntilArmourBreaksAction.PerformAction (VERIFIED-DECOMP 58.2 @0x181377730):
            // isSpawningBloons, framesToNextSpawn 0, SpawnInitialPack (@0x181377950):
            // initialSpawnPackSize emissions of bloonType at i x Math.Max(1, 300 / size) frames, each
            // with the boss's TowerSetImmunity, through Spawner.AddEmissions (recording
            // x_boss_dreadbloon: the 75% skull at rt 286 sends rocks at 286, 346, 406, 466, 526).
            "SpawnBloonsUntilArmourBreaksActionModel" if !env_flag!("RRBTD6_NO_BOSSROCKS") => {
                let n = a["initialSpawnPackSize"].as_i64().unwrap_or(0) as i32;
                let Some(&kind) = a["bloonType"].as_str().and_then(|s| self.by_name.get(s)) else { return };
                // (The clone's Spawner step has run when the hit comes: round_frame counts this frame.)
                let rf = self.round_frame;
                // P-ROCKLATE: only a hit of the CollisionChecker comes before the frame's
                // Spawner.Process; one from a tower's own Process (InstantDamageEmission, a rod zap)
                // or the boss's DamageOverTime finds it done, so the pack's first rock goes the next
                // frame, the rest at their times. The action's own Process has still to come unless the
                // hit is from a tower made after the boss (Adora's Ball of Light) or, applied after
                // `boss_process` here too, a tick. Recordings gaps_boss/dreadbloon_*: rocks 0, 1, 60 ...
                // 242 frames after a projectile's hit; 1, 1, 60 ... 242 dartling_500, sky_050; 1, 2,
                // 60 ... 243 adora_l20, beast_005, churchill_l20, ezili_l20, ninja_005.
                // RRBTD6_NO_ROCKLATE.
                let late = !self.in_collide && !env_flag!("RRBTD6_NO_ROCKLATE");
                let boss_born = self.bloons[i].born;
                let younger = late && self.in_instant && self.projectiles.get(self.proj_cursor).is_some_and(|p| self.tower_made_after(p.owner, boss_born));
                // P-ROCKRAN: not when the boss's own Process has run this frame, ahead of that tower's turn (P-BOSSINTURN): the count
                // starts at 0 then. Recording cov_bosses/cov_boss_dreadbloon_elite_t5 rt 936: the Sniper Paragon, bought after the boss came,
                // breaks the skull; rocks 1 and 2 frames later, not 1 and 3. RRBTD6_NO_ROCKRAN.
                let younger = younger && (self.boss_ran != self.sim_elapsed || env_flag!("RRBTD6_NO_ROCKRAN"));
                let bg = self.boss_game.as_mut().unwrap();
                match bg.rock_spawn.iter_mut().find(|r| r.0 == ai) {
                    Some(r) => { r.1 = true; r.2 = younger as i32; }
                    None => bg.rock_spawn.push((ai, true, younger as i32)),
                }
                let step = (300.0 / n.max(1) as f32).max(1.0);
                let imm = bg.immunity.1;
                for k in 0..n {
                    let due = rf + ((k as f32 * step).ceil() as u32);
                    self.boss_emit(if late { due.max(rf + 1) } else { due }, kind, imm, k as u32);
                }
            }
            // ApplyTowerSetImmunity.PerformAction (VERIFIED-DECOMP 58.2 @0x1813646d0): the next index.
            "ApplyTowerSetImmunityModel" => {
                let k = self.boss_game.as_ref().map_or(0, |b| b.immunity.0) + 1;
                self.boss_set_immunity(k, a);
            }
            // SECTION: GenerateArmourAction, HealSelfAction
            // GenerateArmourAction.PerformAction: AddArmour, as on spawn.
            "GenerateArmourActionModel" if !env_flag!("RRBTD6_NO_BOSSARMOUR") => self.boss_add_armour(i, ai, a),
            "GenerateShieldActionModel" => self.boss_add_shield(i, ai, a),
            // VERIFIED-DECOMP P-PHAYZEREDIRECT: RedirectBloonSpawnAction.PerformAction (58.2
            // @0x181317b40) -> ChangeBloonSpawn(rounds, boss position, snap) (@0x1813174c0): replaces
            // the RedirectBloonSpawning simulation behaviour (RemoveBehavior, AddBehaviorFromModel) and
            // sets its origin to the boss path's PathSegment with the greatest min below the boss's
            // distanceTraveled (+0x21c; segments of 7 from the path's start, Path.Init). Spawner.Process
            // (@0x1812b3e60) takes it as spawnOverrideThisFrame (BloonSpawnOrigin), and Spawner.Emit
            // (@0x1812b2220) puts each bloon it sends on that segment's path at its centre when the
            // segment's point is on the map. The action's OnDestroy (@0x181317ae0) removes the
            // behaviour with the boss; duration / rounds 9999 (Phayze) never run out here. Recordings
            // gaps_boss/phayze_*: a Black at 241.5 (segment 238-245) where the clone sent it at the
            // entrance (173.6). RRBTD6_NO_PHAYZEREDIRECT.
            "RedirectBloonSpawnActionModel" if !env_flag!("RRBTD6_NO_PHAYZEREDIRECT") => {
                let (id, path, d) = (self.bloons[i].id, self.bloons[i].path, self.bloons[i].dist);
                let len = self.tracks[path as usize].length();
                let n = (len / 7.0).ceil() as i64;
                // (min of segment k: k x 7; the largest below d.)
                let k = (((d / 7.0).ceil() as i64) - 1).min(n - 1);
                let seg = if d > 0.0 && k >= 0 {
                    let min = k as f32 * 7.0;
                    let max = ((k + 1) as f32 * 7.0).min(len);
                    let c = if max - min < 7.0 { min + (len - min) * 0.5 } else { min + 3.5 };
                    Some((path, c, self.tracks[path as usize].pos(c)))
                } else {
                    None
                };
                // (Spawner.Process reads the behaviour as its frame starts, after the CollisionChecker
                // (Simulation.Simulate's process list) and before the bloons' own Process: a skull from a
                // DamageOverTime tick redirects from the next frame. Recording gaps_boss/phayze_spike_500
                // rt 471: Fire:Dot takes Phayze1 to 7125, that frame's Black still at 173.6, 490's at 227.5.)
                // VERIFIED-DECOMP P-REDIRECTCACHE: Spawner.Process asks Simulation.GetBehaviors (58.2 @0x180bf1d10), whose behaviorCache
                // Simulate (@0x180bf99d0) fills once as the frame starts: a hit of the CollisionChecker redirects from the next frame
                // too, the old origin (its field outlives OnDestroy @0x181265440) still serving this one. Recording cov_bosses/
                // cov_boss_phayze_t4 rt 664: the skull frame's Purple still at 178.5, 665's at 206.5. RRBTD6_NO_REDIRECTCACHE.
                let (early, now) = (self.in_collide && env_flag!("RRBTD6_NO_REDIRECTCACHE"), self.sim_elapsed);
                if let Some(bg) = self.boss_game.as_mut() {
                    let v = seg.map(|(p, c, pt)| (id, p, c, pt));
                    if early {
                        bg.redirect = v;
                        bg.redirect_next = None;
                    } else {
                        bg.redirect_next = Some((v, now));
                    }
                }
            }
            // PhayzeTimerAction.PerformAction (VERIFIED-DECOMP 58.2 @0x181313ac0, the same code as
            // PhayzeBehavior.TogglePhayzeTimerEffects 58.2 @0x18135cdc0): restore sets
            // isInCamoImmunityPhase, RestoreCamo and UpdateCamoDetectionRemoval (P-PHAYZEJAM);
            // else clears isInCamoImmunityPhase. The boss's TimeTrigger (interval 24,
            // triggerImmediately) runs "TimerEffectsOff" (restore) and 12 s later "TimerEffectsOn"
            // (recording x_boss_phayze: the Shimmer's hits from rt 182 leave the camo to 918; it
            // comes back at 1663). P-PHAYZECAMO, RRBTD6_NO_PHAYZE.
            "PhayzeTimerActionModel" if !env_flag!("RRBTD6_NO_PHAYZE") => {
                let restore = a["restore"] == true;
                if let Some(bg) = self.boss_game.as_mut() {
                    bg.phayze.immune = restore;
                }
                if restore {
                    self.phayze_restore_camo(i);
                }
            }
            // HealSelfAction.PerformAction (VERIFIED-DECOMP 58.2 @0x1813121e0): heal =
            // (int)((GetCurrentBossSkull x bossSkullIncreasePercent + 1) x healPercent x
            // BloonModel.maxHealth) + healAmount, at most maxHealth - health, f32 in that order
            // (literal 1.0 @0x1843efc30). GetCurrentBossSkull (@0x181311d70): the first boss bloon's
            // HealthPercentTrigger currentSkull, or its LychBossSuperScript's (recording
            // lych_tack_050 rt 901: 12192 -> 12402, 210 of 14000; x_boss_lych_long rt 2490 after a
            // skull: +252). P-LYCH, RRBTD6_NO_LYCH.
            "HealSelfActionModel" if !env_flag!("RRBTD6_NO_LYCH") => {
                let Some(bg) = self.boss_game.as_ref() else { return };
                // (The Lych's currentSkull is its ethereal trigger's: `boss_round_start`.)
                let skull = bg.triggers.first().map_or(0, |t| t.skull);
                let max = self.defs[self.bloons[i].kind].max_health;
                let heal = (((skull as f32 * f("bossSkullIncreasePercent") + 1.0) * f("healPercent") * max as f32) as i32
                    + a["healAmount"].as_i64().unwrap_or(0) as i32)
                    .min(max - self.bloons[i].hp);
                self.bloons[i].hp += heal;
            }
            // LychTombstoneSpawnAction.PerformAction (VERIFIED-DECOMP 58.2 @0x181312480): childModel =
            // GameModel.GetBloon(bloonType); spawnCount spawn times at now - (int)(i x spawnOverTime
            // x -60) + 1, as SpawnBloonsAction's. P-LYCH, RRBTD6_NO_LYCH.
            "LychTombstoneSpawnActionModel" if !env_flag!("RRBTD6_NO_LYCH") => {
                let count = a["spawnCount"].as_i64().unwrap_or(0) as i32;
                let over = f("spawnOverTime");
                let bg = self.boss_game.as_mut().unwrap();
                for k in 0..count {
                    let due = rc - ((k as f32 * over * -60.0) as i32) as i64 + 1;
                    bg.lych.tomb_spawns.push((due, ai));
                }
            }
            // RemoveAllMutatorsAction.PerformAction (VERIFIED-DECOMP 58.2 @0x181318510):
            // every mutator on the boss whose id isn't in mutatorsToIgnoreList goes. P-LYCH,
            // RRBTD6_NO_LYCH.
            "RemoveAllMutatorsActionModel" if !env_flag!("RRBTD6_NO_LYCH") => {
                let keep: Vec<&str> = a["mutatorsToIgnoreList"].as_array().into_iter().flatten().filter_map(|v| v.as_str()).collect();
                // VERIFIED-DECOMP P-CLEANSEDOTPLACE (P-PROJPLACE): with the skull taken by a DamageOverTime's tick, all this happens in that
                // behaviour's own Process, whose place is from when it was put on, not the boss's. Recording cov_bosses/cov_boss_lych_t5
                // rt 3985: the bomb's explosion 117367 comes after the shots of every tower. RRBTD6_NO_CLEANSEDOTPLACE.
                // (Looked up before the ticks that come with the cleansing.)
                let b = &self.bloons[i];
                let place = self.dot_now.filter(|d| d.0 == b.id && !env_flag!("RRBTD6_NO_CLEANSEDOTPLACE"))
                    .and_then(|d| b.effects.iter().find(|e| e.seq == d.1)).map_or(b.born, |e| b.born.max(e.added as u64 * 4));
                self.boss_dots_gone(i, |e| !keep.contains(&&*e.id));
                let b = &self.bloons[i];
                let bombs: Vec<(Proj, u64)> = b.effects.iter().enumerate()
                    .filter(|(k, e)| !keep.contains(&&*e.id) && !b.effects[..*k].iter().any(|x| x.id == e.id))
                    // (Cleansed by the tick of an older DamageOverTime, one due this frame never has its own turn, and `emits` has made
                    // that one already: rt 888 of that recording, the Paragon's sticky tick takes the skull, one blast.)
                    .filter(|(_, e)| !(matches!(e.kind, EffectKind::Emit { tick: 0.0, .. }) && e.added != self.sim_elapsed
                        && self.dot_now.is_some_and(|d| d.0 == b.id && d.1 < e.seq)))
                    .filter_map(|(_, e)| match &e.kind { EffectKind::Emit { proj, on_destroy: true, .. } => Some((Proj::clone(proj), e.owner)), _ => None }).collect();
                self.bloons[i].effects.retain(|e| keep.contains(&&*e.id));
                // VERIFIED-DECOMP P-CLEANSEZONE: a slow zone's mutator is one of them, and only coming in puts it on (BloonEnter 58.2
                // @0x181143260 / @0x1810c0f80), so nothing gives it back while the boss stays inside. Only the Lych has this action.
                // RRBTD6_NO_CLEANSEZONE.
                if !env_flag!("RRBTD6_NO_CLEANSEZONE") {
                    let off: Vec<(u64, u32)> = self.bloons[i].zone_in.iter().filter(|z| !self.bloons[i].zone_off.contains(z)
                        && self.zones_now.iter().any(|(_, _, n)| n.src == **z && !keep.contains(&n.id.as_str()))).copied().collect();
                    self.bloons[i].zone_off.extend(off);
                }
                self.boss_cleansed_emits(i, bombs, place);
                // P-BARRAGECLEARED: Churchill's MOAB Barrage is such a mutator too, "MoabBarrage" (recording
                // gaps_boss/lych_churchill_l20 rt 507: BM 462 loses it with the first skull, no 1200 hit
                // at 747). RRBTD6_NO_BARRAGECLEARED.
                if !keep.contains(&"MoabBarrage") && !env_flag!("RRBTD6_NO_BARRAGECLEARED") {
                    self.bloons[i].barrage.clear();
                }
            }
            // SECTION: ThrowBloonsAction
            "ThrowBloonsActionModel" if !env_flag!("RRBTD6_NO_PHAYZETHROW") => self.boss_throw_bloons(i, a),
            // RemoveAllDotAction.PerformAction = RemoveDamageOverTime (VERIFIED-DECOMP 58.2
            // @0x181318100 VERIFIED-DISASM: the type slots name
            // AddBehaviorToBloonModel/Mutator and DamageOverTimeModel, the key literal "Glue"): each
            // AddBehaviorToBloon mutator on the boss whose model has a DamageOverTimeModel goes
            // (RemoveMutatorsById), and if any did, every "Glue"-keyed one too (the Blastapopoulos's
            // 2 s TimeTrigger). P-BLASTREMOVEDOT, RRBTD6_NO_BLASTREMOVEDOT.
            // AddHeatAction.PerformAction (VERIFIED-DECOMP 58.2 @0x181305f40):
            // heatPercent >= 0: AddHeat(heatPercent x maxHeatLevel) on the boss's OverheatTrigger.
            // (A negative heatPercent takes a different branch, not read; none in the data.)
            "AddHeatActionModel" if !env_flag!("RRBTD6_NO_BLASTHEAT") => {
                let p = f("heatPercent");
                let max = self.boss_game.as_ref().map_or(0.0, |b| b.heat.max);
                if p >= 0.0 {
                    self.boss_add_heat(i, p * max);
                }
            }
            "FireballActionModel" if !env_flag!("RRBTD6_NO_BLASTFIREBALL") => self.boss_shoot_fireballs(i, a),
            "RemoveAllDotActionModel" if !env_flag!("RRBTD6_NO_BLASTREMOVEDOT") => {
                // P-DOTZONEKEPT: a DamageOverTimeZone's mutator is no AddBehaviorToBloon one, so it stays (recording
                // gaps_boss/blastapopoulos_druid_050 rt 181: Spirit of the Forest's three). RRBTD6_NO_DOTZONEKEPT.
                let zones: Vec<String> = if env_flag!("RRBTD6_NO_DOTZONEKEPT") {
                    Vec::new()
                } else {
                    (0..self.towers.len()).filter_map(|t| self.tier(t)?.spirit.as_ref()).flat_map(|s| s.zones.iter().map(|z| z.id.clone())).collect()
                };
                let b = &mut self.bloons[i];
                let mut ids: Vec<std::sync::Arc<str>> =
                    b.effects.iter().filter(|e| matches!(e.kind, EffectKind::Dot { .. }) && !zones.iter().any(|z| **z == *e.id)).map(|e| e.id.clone()).collect();
                // P-DOTSKIP: RemoveDamageOverTime (@0x181318100) calls RemoveMutatorsById inside its walk of
                // the mutator list, so the walk steps over whatever moves into the removed one's place
                // (INFERRED from recording _save/save_boss_blastapopoulos rt 301, 421, ...: with Dot:Mortar
                // then CorrosiveDot on the boss only Dot:Mortar goes, 15 times of 15). RRBTD6_NO_DOTSKIP.
                if !env_flag!("RRBTD6_NO_DOTSKIP") {
                    let mut list: Vec<std::sync::Arc<str>> = b.effects.iter().map(|e| e.id.clone()).collect();
                    let dots = std::mem::take(&mut ids);
                    let mut k = 0;
                    while k < list.len() {
                        let id = list[k].clone();
                        k += 1;
                        if dots.contains(&id) {
                            list.retain(|x| *x != id);
                            ids.push(id);
                        }
                    }
                }
                // (RemoveDamageOverTime @0x181318100: PlayEffect only when something went; it moves with the boss, `boss_shows`.)
                if !ids.is_empty() {
                    let now = self.sim_elapsed as u64;
                    if let Some(b) = self.boss_game.as_mut() {
                        b.burnoff = now;
                    }
                }
                self.boss_dots_gone(i, |e| ids.contains(&e.id));
                let b = &mut self.bloons[i];
                if !ids.is_empty() {
                    b.effects.retain(|e| !ids.contains(&e.id) && !matches!(e.kind, EffectKind::Slow { glue: 1.., .. }));
                }
            }
            // SECTION: CreateEffectAction and the rest
            // CreateEffectAction: the effect at the boss (display only; followBloonTransform effects stay put here).
            "CreateEffectActionModel" => {
                if let Some(fx) = a["effect"].as_str().filter(|s| !s.is_empty()) {
                    self.hit_fx.push((self.bloons[i].pos, self.bloons[i].height, fx.to_string(), a["scale"].as_f64().unwrap_or(1.0) as f32));
                }
            }
            "CreateSoundOnActionModel" => self.boss_sound(a, None),
            t => {
                if env_flag!("DBGBOSS") {
                    eprintln!("BOSS rt {rc} action {t} {} not run", a["actionId"]);
                }
            }
        }
    }

    /// CreatePropsOnBloonAction.SpawnPropsInCircle: a circle of rocks round `c` (game frame), made at `made`.
    fn boss_rock_circle(&mut self, a: &serde_json::Value, c: [f32; 2], made: u64) {
        let f = |key: &str| a[key].as_f64().unwrap_or(0.0) as f32;
        let n = a["rockAmount"].as_i64().unwrap_or(0) as i32;
        let (radius, scale) = (f("rockCircleRadius"), f("propScale"));
        // (Simulation space: y up.)
        let mut ids = Vec::new();
        for k in 0..n {
            // VERIFIED-DECOMP P-ROCKANGLE (Vector2.Rotate 58.2 @0x181285890, called by SpawnPropsInCircle @0x18130d700): the angle is a
            // float, -degrees x Deg2Rad, its sine and cosine rounded to floats. Recording vqd_Blastapopoulos rt 386: the first corners of
            // all six rocks to the last digit (AA lines); in double three of them were off, and a ball rebounds elsewhere at 997.
            // RRBTD6_NO_ROCKANGLE.
            let p = rock_spot(c, k * 360 / n, radius, !env_flag!("RRBTD6_NO_ROCKANGLE"));
            let rot = (self.synced_double() * 180.0) as f32;
            let offset = self.terrain_z([p[0], -p[1]]);
            let bg = self.boss_game.as_mut().unwrap();
            bg.rock_props.push((made, p, offset, rot, scale));
            let prop = bg.rock.clone();
            let Some(ep) = &*prop else { continue };
            // (Ids of their own, clear of a map's.)
            let areas = crate::custom_maps::prop_areas(ep, p, scale, rot, offset, 9_000_000 + bg.rock_id);
            bg.rock_id += areas.len() as i64;
            for area in areas {
                ids.push(area.id);
                self.logic_insert_area(area);
            }
        }
        self.boss_game.as_mut().unwrap().rocks.push((made, ids, c));
        self.boss_game.as_mut().unwrap().rock_changes += 1;
    }

    /// CreatePropsOnBloonAction.Process (VERIFIED-DECOMP 58.2 @0x18130d050, P-BLASTROCKS): a circle
    /// of rocks goes (RemovePropCircle) once rockDuration x 60 + the time it was made <= now; with
    /// `all`, OnDestroy (@0x18130cf30): every circle, as the boss goes.
    fn boss_rocks_process(&mut self, all: bool) {
        let now = self.sim_elapsed;
        let Some(bg) = self.boss_game.as_mut() else { return };
        if bg.rocks.is_empty() {
            return;
        }
        let life = bg
            .tier
            .as_ref()
            .and_then(|t| t.first("CreatePropsOnBloonActionModel"))
            .map_or(0.0, |m| m["rockDuration"].as_f64().unwrap_or(0.0) as f32 * 60.0);
        let (gone, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut bg.rocks).into_iter().partition(|r| all || life + r.0 as f32 <= now as f32);
        bg.rocks = keep;
        bg.rock_changes += !gone.is_empty() as u32;
        // (RemovePropCircle: expireEffect at each rock, propScale large and turned with it. Display only.)
        let made: Vec<u64> = gone.iter().map(|r| r.0).collect();
        let rocks: Vec<_> = bg.rock_props.iter().filter(|r| made.contains(&r.0)).map(|r| (r.1, r.3, r.4)).collect();
        bg.rock_props.retain(|r| !made.contains(&r.0));
        let fx = bg.tier.as_ref().and_then(|t| t.first("CreatePropsOnBloonActionModel")).and_then(|m| m["expireEffect"].as_str().map(String::from));
        for (p, turn, k) in rocks {
            if let Some(fx) = fx.clone().filter(|s| !s.is_empty()) {
                // (Turned as its rock, in the display's steps of a third of a degree: VERIFIED-PICTURE, a capture's rocks and crumbles.)
                let rot = ((180.0 - turn).rem_euclid(360.0) * 3.0 + 1e-3).floor() / 3.0;
                self.muzzle_fx.push(([p[0], -p[1]], 0.0, fx, k, rot));
            }
        }
        for id in gone.into_iter().flat_map(|r| r.1) {
            self.logic_destroy_area(id);
        }
    }

    /// DashForwardsAction.AddSpeedMutator.
    fn boss_dash_speed(&mut self, i: usize, mult: f32) {
        let now = self.sim_elapsed;
        self.effect_seq += 1;
        let seq = self.effect_seq;
        // (And every SetSpeedPercentAction's isSpeedChanged off: @0x181365280, else a save would hold the Phayze still.)
        if let Some(bg) = self.boss_game.as_mut() {
            bg.speed_on.clear();
        }
        let b = &mut self.bloons[i];
        b.effects.retain(|e| &*e.id != "SetSpeedPercent" && &*e.id != "DashSpeed");
        boss_effect(&mut b.effects, Effect { mutr: 0, orig: 0, model: 0, glue: 0, src: 0, overlay: Default::default(), seq, kind: EffectKind::Slow { mult, glue: 0, bonus: 0.0, tm: None }, id: "DashSpeed".into(), frames_left: f32::INFINITY, total: f32::INFINITY, added: now, layers: u32::MAX, owner: 0, distribute: (false, false), keep: true });
    }

    /// DashForwardsAction.Process (VERIFIED-DECOMP 58.2 @0x181365b80, P-BOSSDASH): while isDashing,
    /// once Bloon.PercThroughMap >= endPos the "DashSpeed" mutator comes off, isDashing clears and
    /// DashEndActions (@0x1813655d0) runs the model's actionIds (the Phayze's InvulnOff).
    /// (Recording gaps_boss/phayze_ninja_005: DashSpeed and Invulnerable gone at rt 786.)
    fn boss_dash_process(&mut self, i: usize) {
        let Some((ai, end)) = self.boss_game.as_ref().and_then(|b| b.dash) else { return };
        if self.perc_through_map(&self.bloons[i]) < end {
            return;
        }
        self.bloons[i].effects.retain(|e| &*e.id != "DashSpeed");
        let Some(tier) = self.boss_game.as_mut().and_then(|b| {
            b.dash = None;
            b.tier.clone()
        }) else { return };
        let ids = crate::boss_logic::action_ids(&tier.behaviors[ai]);
        self.boss_run_actions(i, &ids);
    }

    /// P-BOSSDESTROYFIRST: the process list runs in creation order (sim/open-issues.md "PROCESS LIST"), so a boss's
    /// TimeTrigger with a DestroyProjectilesInRadius expires a shot made after it before that shot's own Process: one
    /// whose life or flight ends this frame goes from where it began the frame (recording gaps_boss/vortex_alch_005 rt
    /// 299: potion 731, 6 frames of its 5.76-frame flight, bursts at (-82.87, -23.00), not at its target (-82.46,
    /// -22.90)). (INFERRED: the boss's place before its own move of the frame, 0.07 off.) RRBTD6_NO_BOSSDESTROYFIRST.
    pub(super) fn boss_takes_first(&self, pr: &Projectile) -> bool {
        let Some(bg) = self.boss_game.as_ref() else { return false };
        let (Some((id, ..)), Some(tier)) = (bg.current, bg.tier.as_ref()) else { return false };
        if bg.timers.is_empty() || pr.boss_gone || env_flag!("RRBTD6_NO_BOSSDESTROYFIRST") || env_flag!("RRBTD6_NO_BOSSTIMERS") || env_flag!("RRBTD6_NO_BOSSDESTROY") {
            return false;
        }
        let Some(i) = bloon_idx(&self.bloons, &self.bidx, id) else { return false };
        let b = &self.bloons[i];
        if pr.cseq <= b.cseq || self.boss_is_invulnerable_at(b, 1) {
            return false;
        }
        let fx = pr.spec.boss_fx.unwrap_or([true, false, false, false, false]);
        let rc = self.round_clock;
        bg.timers.iter().filter(|t| t.2 <= 0).any(|t| {
            let m = &tier.behaviors[t.0];
            t.1 - (m["interval"].as_f64().unwrap_or(0.0) as f32 * -60.0) as i32 as i64 <= rc
                && crate::boss_logic::action_ids(m).iter().any(|id| {
                    tier.behaviors.iter().filter(|a| a["type"] == "DestroyProjectilesInRadiusActionModel" && a["actionId"] == id.as_str()).any(|a| {
                        let r = a["radius"].as_f64().unwrap_or(0.0) as f32;
                        let (dx, dy) = (b.pos[0] - pr.prev[0], b.pos[1] - pr.prev[1]);
                        !(a["ignorePowerProjectiles"] == true && fx[1] || fx[3]) && !(r * r < dx * dx + dy * dy)
                    })
                })
        })
    }

    /// The boss's TimeTriggers and WaitForSecondsActions, in its Process.
    /// TimeTrigger.Process (VERIFIED-DECOMP @0x1813783a0, 58.2): paused, lastActivatedAt moves on
    /// with roundTime; else when lastActivatedAt - (int)(interval x -60) <= roundTime it runs its
    /// actions and lastActivatedAt = roundTime. WaitForSecondsAction.Process (@0x1813337f0): when
    /// startingTime - (int)(delayTime x -60) <= roundTime, isTimerOn off and its actionIds run.
    fn boss_timers(&mut self, i: usize) {
        if env_flag!("RRBTD6_NO_BOSSTIMERS") {
            return;
        }
        let rc = self.round_clock;
        let Some(tier) = self.boss_game.as_ref().and_then(|b| b.tier.clone()) else { return };
        // (Process asks Bloon.get_IsInvulnerable (vtable 0x778) and fires only when it's false.)
        // VERIFIED-DECOMP P-BOSSTIMERINV: SpawnDeathAnim.Process (58.2 @0x181363040) clears the
        // entrance's isInvunerable once endSpawnAnimTime (OnSpawn @0x181362f30: now + duration x 60
        // + 1) is reached, and it comes before the TimeTriggers in the boss's behaviours, so a
        // TimeTrigger sees it cleared that same frame, a frame before the projectiles do
        // (gaps_boss blastapopoulos_glue_500: the 2 s RemoveAllDot at 181 and 301, the boss's
        // SolverDot gone at 301). RRBTD6_NO_BOSSTIMERINV.
        // VERIFIED-DECOMP P-TIMERORDER: the TimeTriggers and WaitForSecondsActions run in the boss's behaviour order, each one's actions at
        // once: Blastapopoulos's RockTimer (InvulnOff) is listed before its 2 s TimeTrigger, whose Process (58.2 @0x1813783a0) asks
        // get_IsInvulnerable then: held back by a skull it fires in the very frame the boss is let go. Recordings
        // cov_bosses/cov_boss_blastapopoulos_elite_t5 (let go in step 1264, the mortar's burn off in 1384), _elite_t4 (702, 1781, 2416),
        // _elite_t3 (942, 1457). RRBTD6_NO_TIMERORDER.
        if !env_flag!("RRBTD6_NO_TIMERORDER") {
            let id = self.bloons[i].id;
            for (ai, m) in tier.behaviors.iter().enumerate() {
                let timer = m["type"] == "TimeTriggerModel";
                if !timer && m["type"] != "WaitForSecondsActionModel" {
                    continue;
                }
                let Some(i) = bloon_idx(&self.bloons, &self.bidx, id) else { return };
                let inv = timer && self.boss_is_invulnerable_at(&self.bloons[i], if env_flag!("RRBTD6_NO_BOSSTIMERINV") { 0 } else { 1 });
                let Some(bg) = self.boss_game.as_mut() else { return };
                let due = |k: &str, start: i64| start - (m[k].as_f64().unwrap_or(0.0) as f32 * -60.0) as i32 as i64 <= rc;
                let run = if timer {
                    let Some(t) = bg.timers.iter_mut().find(|t| t.0 == ai) else { continue };
                    let paused = t.2 > 0;
                    if paused {
                        t.1 += rc - t.3;
                    }
                    t.3 = rc;
                    let fire = !paused && !inv && due("interval", t.1);
                    if fire {
                        t.1 = rc;
                    }
                    fire
                } else if let Some(k) = bg.waits.iter().position(|w| w.0 == ai && due("delayTime", w.1)) {
                    bg.waits.remove(k);
                    true
                } else {
                    false
                };
                if run {
                    self.boss_run_actions(i, &crate::boss_logic::action_ids(m));
                }
            }
            return;
        }
        let inv = self.boss_is_invulnerable_at(&self.bloons[i], if env_flag!("RRBTD6_NO_BOSSTIMERINV") { 0 } else { 1 });
        let mut runs: Vec<Vec<String>> = Vec::new();
        {
            let bg = self.boss_game.as_mut().unwrap();
            for t in bg.timers.iter_mut() {
                let m = &tier.behaviors[t.0];
                if t.2 > 0 {
                    t.1 += rc - t.3;
                    t.3 = rc;
                    continue;
                }
                t.3 = rc;
                if inv {
                    continue;
                }
                if t.1 - (m["interval"].as_f64().unwrap_or(0.0) as f32 * -60.0) as i32 as i64 <= rc {
                    t.1 = rc;
                    runs.push(crate::boss_logic::action_ids(m));
                }
            }
            let mut k = 0;
            while k < bg.waits.len() {
                let (ai, start) = bg.waits[k];
                let m = &tier.behaviors[ai];
                if start - (m["delayTime"].as_f64().unwrap_or(0.0) as f32 * -60.0) as i32 as i64 <= rc {
                    bg.waits.remove(k);
                    runs.push(crate::boss_logic::action_ids(m));
                } else {
                    k += 1;
                }
            }
        }
        for ids in runs {
            self.boss_run_actions(i, &ids);
        }
    }

    /// Bloon.get_IsInvulnerable (VERIFIED-DECOMP @0x1812f7290, 58.2: isInvunerable, else
    /// BloonModel.isInvulnerable) for the boss and its spawns: SpawnDeathAnim.OnSpawn
    /// (@0x181362f30) sets it for the entrance (vtable slot 101, set_IsInvulnerable @0x1812f79e0) and
    /// Process clears it at endSpawnAnimTime; SetInvulnerableAction's InvulnerableMutator sets the
    /// model's. An invulnerable bloon isn't a valid collision (Projectile.IsCollisionValid): the hit
    /// costs no pierce (recording boss_bloonarius_super_300 rt 78 / 79: the Sun Avatar's three
    /// projectiles touch the entering Bloonarius at pierce 6 and keep it).
    pub(super) fn boss_is_invulnerable(&self, b: &Bloon) -> bool {
        // P-SQUEEZEINVULN: a bloon Pat's Big Squeeze holds is invulnerable till it is let go:
        // DelayBloonChildrenSpawning.Collide (VERIFIED-DECOMP 58.2 @0x180fdd4b0) puts its Mutator on every layer
        // for the 228 frames, whose Mutate (@0x180fedab0) sets BloonModel.isInvulnerable, so
        // Projectile.IsCollisionValid (@0x180fb2dc0) refuses it: no damage, no pierce spent, no Target. Recording
        // hr_patfusty_quad_l15 rt 493: his slam passes the four Ceramics in his hands and pops the Lead (every hit
        // on a held bloon in 20 Pat recordings does 0). RRBTD6_NO_SQUEEZEINVULN.
        // P-SQUEEZESAMESTEP: from the squeezing hit's own frame on, once its collisions are over (phase 1 on): recording cov_pair_051
        // rt 398: the Neva-Miss darts after MOAB 696 have no valid Target in the Process of the frame Pat grabs it, and fly
        // straight on. VERIFIED-DECOMP: DelayBloonChildrenSpawning.Collide 58.2 @0x180fdd4b0 adds its mutator through Bloon.AddMutatorForNumLayers @0x1812ee900 with applyMutation set, so BloonModel.isInvulnerable, which Bloon.get_IsInvulnerable @0x1812f7290 reads, holds at once. RRBTD6_NO_SQUEEZESAMESTEP.
        if !b.squeeze_bare && b.squeeze.is_some_and(|(st, wait, _)| (st <= self.sim_elapsed || st == self.sim_elapsed + 1 && self.phase >= 1 && !env_flag!("RRBTD6_NO_SQUEEZESAMESTEP")) && self.sim_elapsed < st + wait + Self::squeeze_late(b, st)) && !env_flag!("RRBTD6_NO_SQUEEZEINVULN") {
            return true;
        }
        self.boss_is_invulnerable_at(b, 0) || self.grappled(b)
    }

    /// VERIFIED-DECOMP P-GRAPPLEINVULN: GrappleEmission.Emit (58.2 @0x180f32a90) puts a GrappleTagMutator on the
    /// bloon it hooks, whose Mutate (@0x180f33420) sets BloonModel.isInvulnerable: no attack's or projectile's
    /// target and no collision while the hook comes (recording bad/bucc_paragon_bad rt 1019: the four seeking
    /// shots after ZOMG 397, hooked at 1018, fly straight, then take the other at 1020).
    /// RRBTD6_NO_GRAPPLEINVULN.
    fn grappled(&self, b: &Bloon) -> bool {
        (!self.hooks.is_empty() || !self.hook_tags.is_empty()) && !env_flag!("RRBTD6_NO_GRAPPLEINVULN")
            && (self.hooks.iter().any(|h| h.target == b.id && !h.back) || self.hook_tags.iter().any(|h| h.0 == b.id && self.sim_elapsed <= h.1))
    }

    /// P-INVULNTARGET for the other ways a bloon is invulnerable (Attack.HasValidTarget 58.2 @0x1810d80f0 asks
    /// Bloon.IsInvulnerable). P-INVULNGRAPPLE: hooked by a takedown: recording cov_pairs/cov_pair_162 rt 877, the Sub 0-1-4's
    /// dart, thrown at DDT 3803 as the Buccaneer hooks it at 874, leaves along the facing of 874 (W rot 1.603494 on).
    /// RRBTD6_NO_INVULNGRAPPLE. P-INVULNHELD: held by Psi or in Pat's Big Squeeze. RRBTD6_NO_INVULNHELD.
    pub(super) fn target_invulnerable(&self, id: u64) -> bool {
        self.boss_invulnerable(id)
            || bloon_idx(&self.bloons, &self.bidx, id).is_some_and(|j| {
                let b = &self.bloons[j];
                !env_flag!("RRBTD6_NO_INVULNGRAPPLE") && self.grappled(b)
                    || !env_flag!("RRBTD6_NO_INVULNHELD") && (b.psi_held() || b.squeeze_held(self.sim_elapsed))
            })
    }

    /// P-SQUEEZECHILDINV (VERIFIED-DECOMP by P-PROCESSORDER, as P-LTCOPYTICK): the squeezing hit's further children, made after the bloon that carries
    /// on, have their first Process the frame after it, so their DelayBloonChildrenSpawning mutator runs out one frame later; the
    /// hold itself goes by the frame count and ends for all at once. Recording cov_pairs/cov_pair_172 rt 760: MOAB 421 (the BFB
    /// itself, BM ":227" at 533) is hit at 760, its copies 4142, 4151, 4160 (":228") from 761. RRBTD6_NO_SQUEEZECHILDINV.
    fn squeeze_late(b: &Bloon, st: u64) -> u64 {
        u64::from(b.born / 4 + 1 == st && !env_flag!("RRBTD6_NO_SQUEEZECHILDINV"))
    }

    /// `boss_is_invulnerable` with the entrance's end `ahead` frames sooner (P-BOSSTIMERINV).
    pub(super) fn boss_is_invulnerable_at(&self, b: &Bloon, ahead: i64) -> bool {
        // P-SQUEEZEINV: DelayBloonChildrenSpawning.Collide (VERIFIED-DECOMP @0x180fdd4b0) puts its
        // Mutator on every layer for the model's lifespan (3.8 s, 228 frames), and Mutator.Mutate
        // (VERIFIED-DECOMP 58.2 @0x180fedab0) sets BloonModel.isInvulnerable (+0x97, what
        // Bloon.get_IsInvulnerable @0x1812f7290 returns): a Big Squeeze's bloons are no valid
        // collision while held (recording gaps_boss/phayze_pat_l20 rt 398-400: SqueezeStun 772
        // meets the four Ceramics at pierce 40 and keeps it, their health 10; the mutator's last
        // frame 624, a hit lands at 626). Not in the squeezing hit itself, whose damage goes first
        // (dreadbloon_pat_l20 rt 463: the MOAB pops). RRBTD6_NO_SQUEEZEINV.
        if !b.squeeze_bare && b.squeeze.is_some_and(|(st, w, _)| self.sim_elapsed >= st && self.sim_elapsed < st + w + Self::squeeze_late(b, st)) && !env_flag!("RRBTD6_NO_SQUEEZEINV") {
            return true;
        }
        if env_flag!("RRBTD6_NO_BOSSINVCOLL") {
            return false;
        }
        let Some(bg) = self.boss_game.as_ref() else { return false };
        if bg.current.is_some_and(|(id, at)| id == b.id && (bg.invulnerable || self.round_clock - at + ahead <= 181)) {
            return true;
        }
        if self.diamond_invulnerable(b.id, ahead) {
            return true;
        }
        bg.flights.iter().any(|f| f.id == b.id)
    }

    /// A round ends with the boss out (its own bloons gone, AutoStartNextRound): the round's end
    /// work runs (its bonus: recording boss_bloonarius_dart_204 rt 898, +100 + 40; super_300 rt
    /// 272 +141, rt 3148 +142) but the path lists aren't flushed (dart_204 rt 898: the dead
    /// entries stay to the 60-frame flush). STAND-IN P-BOSSROUNDEND: read from the recordings, the
    /// call path (Spawner / Simulation.RoundEnd with a boss out) isn't decompiled yet.
    pub(super) fn boss_round_ending(&mut self, on: bool) {
        if let Some(b) = self.boss_game.as_mut() {
            b.round_ending = on;
        }
    }

    /// The HUD's view of the boss out: (health, maxHealth, tier from 1).
    pub fn boss_status(&self) -> Option<(i32, i32, usize)> {
        let bg = self.boss_game.as_ref()?;
        let (id, _) = bg.current?;
        let j = bloon_idx(&self.bloons, &self.bidx, id)?;
        let t = bg.tier.as_ref()?;
        Some((self.bloons[j].hp as i32, t.health, t.tier as usize))
    }

    /// The camo mark under the boss bar (BossUI.UpdateHealthAndShield @0x180eb8460): the boss' model isCamo right now.
    pub fn boss_camo(&self) -> bool {
        let at = self.boss_game.as_ref().and_then(|bg| bg.current).and_then(|(id, _)| bloon_idx(&self.bloons, &self.bidx, id));
        at.is_some_and(|j| self.bloons[j].camo(&self.defs[self.bloons[j].kind]))
    }

    /// BossUI.ShowSkulls (@0x180eb7770): the skull marks on the boss bar, as fractions of its
    /// width. The first HealthPercentTrigger that isn't repeatFirst; else the Lych's
    /// etherealHealthPercentageValues (its ethereal HealthTrigger, pushed after the others).
    pub fn boss_skulls(&self) -> Vec<f32> {
        let Some(bg) = self.boss_game.as_ref() else { return Vec::new() };
        bg.triggers.iter().find_map(|t| t.skull_values()).map(<[f32]>::to_vec).unwrap_or_default()
    }

    /// The penalty timer (VERIFIED-DECOMP 58.2: BossBloonManager.OnRoundEmissionEnd @0x18128a580, Process
    /// @0x18128ab60): once the round's last bloon was sent it starts after penaltyGraceTimeFrames (600)
    /// + 0.25 s x the round's index; from then on every frame without a boss out adds one, until the
    /// round ends (`boss_round_end`). It counts in a record's time only. P-CASHPAUSE: PauseCashAbilities (VERIFIED-DECOMP 58.2 @0x18128a860)
    /// runs with it: a cash ability that isn't ready doesn't recharge meanwhile (RRBTD6_NO_CASHPAUSE).
    pub(super) fn boss_penalty_step(&mut self) {
        let sent = self.round_active && self.pending.is_empty();
        let (now, round) = (self.sim_elapsed, self.round as u64);
        let Some(bg) = self.boss_game.as_mut().filter(|b| !b.wave) else { return };
        if sent && !bg.emission_ended {
            bg.penalty_from = Some(now + 600 + 15 * round);
        }
        bg.emission_ended = sent;
        if !sent {
            bg.penalty_from = None;
        }
        bg.cash_paused = bg.current.is_none() && bg.penalty_from.is_some_and(|from| now >= from);
        if bg.cash_paused {
            bg.penalty += 1;
        }
    }

    /// Ability.IsCashGenerating (VERIFIED-DECOMP 58.2 @0x181126830): a CashModel, CashPerTowerInRangeModel
    /// or ImfLoanModel anywhere in it, and no WallOfTreesModel.
    pub(super) fn cash_generating(a: &crate::data::Ability) -> bool {
        let shots = || a.activate.iter().flat_map(|x| &x.attacks).flat_map(|x| &x.weapons).map(|w| &w.projectile);
        shots().all(|p| p.wall_cash.is_none())
            && (a.loan.is_some() || a.bounty.is_some() || shots().any(|p| p.cash.is_some() || p.on_exhaust.iter().any(|e| e.projectile.cash.is_some())))
    }

    /// Simulation.GetBossScoreComponents: (the seconds of every boss and the penalty, cash spent, tiers used).
    pub fn boss_score(&self) -> Option<(f64, f64, u32)> {
        let bg = self.boss_game.as_ref()?;
        Some((self.boss_time()? + bg.penalty as f64 / 60.0, self.stats.cash_spent, self.stats.tiers_used))
    }

    /// UnityToSimulation.GetBossTime (@0x1807da5a0): every tier's bossTimes added, in seconds.
    pub fn boss_time(&self) -> Option<f64> {
        self.boss_game.as_ref().map(|b| b.times.iter().map(|&t| t as f64).sum::<f64>() / 60.0)
    }

    /// What the boss bar shows besides health: OverheatTrigger's heat over its most (None: no such behaviour), the armour left
    /// (Bloon.CurrentArmourProportion; None: no armour), Bloon.TowerSetImmunity (0: none) and the Lych's (regrow shown, on). An
    /// ethereal Lych's armour is its MiniLychs' health over the most they had (ProcessEthereal). Display only.
    pub fn boss_bar_state(&self) -> (Option<f32>, Option<f32>, u32, Option<(bool, bool)>) {
        let Some(bg) = self.boss_game.as_ref() else { return (None, None, 0, None) };
        let heat = bg.heat.on.then(|| if bg.heat.max != 0.0 { bg.heat.level / bg.heat.max } else { 0.0 });
        let l = &bg.lych;
        let minis = || self.bloons.iter().filter(|b| self.defs[b.kind].base_id == "MiniLych").map(|b| b.hp).sum::<i32>();
        let armour = if l.ethereal && l.max_armour > 0 {
            Some(minis() as f32 / l.max_armour as f32).filter(|&a| a > 0.0)
        } else {
            bg.armour.last().map(|a| a.hp as f32 / a.max.max(1) as f32)
        };
        // LychBossSuperScript.get_IsRegrowActive (58.2 @0x1813576d0).
        (heat, armour, bg.immunity.1, l.on.then(|| (l.regrow.2, l.regrow.2 && l.regrow.1 < 1 && !l.ethereal && !bg.invulnerable)))
    }

    /// The rounds till the next tier comes, while no boss is out (BossUI.ShowInBetweenBossesUI 58.2 @0x180eb7650: GetNextBossSpawnRound
    /// @0x18128a070, spawnRounds[currentBossTier], less GetCurrentRound); None: a boss is out, or none is left.
    pub fn boss_wait(&self) -> Option<i32> {
        let bg = self.boss_game.as_ref().filter(|_| self.boss_status().is_none())?;
        // (currentBossTier: the last one that came; from a save, the last one beaten.)
        let next = bg.tier.as_ref().map_or(0, |t| t.tier as usize).max(8 - bg.defeated.leading_zeros() as usize);
        bg.spawn_rounds.get(next).map(|r| r - self.round as i32)
    }

    /// BloonModel.isInvulnerable on the current boss (SetInvulnerableAction).
    /// The boss in its death animation (SpawnDeathAnim, P-BOSSDEATH).
    pub(super) fn boss_dying(&self, id: u64) -> bool {
        self.boss_game.as_ref().is_some_and(|b| b.death_end > 0 && b.current.is_some_and(|c| c.0 == id))
    }

    pub(super) fn boss_invulnerable(&self, id: u64) -> bool {
        self.boss_game.as_ref().is_some_and(|b| b.invulnerable && b.current.is_some_and(|c| c.0 == id)) || self.diamond_invulnerable(id, 1)
    }

    /// SpawnBloonsAction.SpawnBloon @0x181330ad0 with spawnTrackMax > 0: a synced NextDouble x (max - min) x (s + l) +
    /// min x (s + l), drawn again while l x max < min + it, then at most l x max (s: the boss's path's MaxDistUntilSpawn,
    /// l: its MaxDistUntilLeak).
    ///
    /// P-SPAWNTRACKLOOP: far along a routed map (s large against l) even the lowest draw is past, and BTD6's loop, the same
    /// here, never ends: the game froze (random play, Lych souls on Workshop at round 41, s 489.7, l 356, 0.1 - 0.15).
    /// Then one draw, at most l x max (docs/DEVIATIONS.md). RRBTD6_NO_SPAWNTRACKLOOP: BTD6's loop.
    pub(super) fn spawn_track_dist(&mut self, s: f32, l: f32, mn: f32, mx: f32) -> f32 {
        let at = |d: f64| (d * ((mx - mn) * (s + l)) as f64 + (mn * (s + l)) as f64) as f32;
        let never = l * mx < mn + at(0.0) && !env_flag!("RRBTD6_NO_SPAWNTRACKLOOP");
        loop {
            let dist = at(self.synced_double());
            if never || !(l * mx < mn + dist) {
                return dist.dmin(l * mx);
            }
        }
    }

    /// The boss's behaviours in its Process, after its move: SpawnBloonsAction.Process (VERIFIED-DECOMP
    /// @0x1813309e0) spawns every queued time <= now (SpawnBloon @0x181330ad0: on the boss's path at
    /// its distance + spawnDistAhead, or with spawnTrackMax > 0 at a synced NextDouble x (max - min)
    /// x (MaxDistUntilSpawn + MaxDistUntilLeak) + min x the same, drawn again while past
    /// MaxDistUntilLeak x max), then each flight's spot. A spawn flies from the boss to its spot for
    /// animationLength along its animation curve (the action's animCurveIds in turn), off its track
    /// and (invulnerableWhileAnimating) taking no damage (recording boss_bloonarius_dart_204: Green 615
    /// made at rt 612 from (-105.13, -7.9), on its track at 702, moving from 703).
    pub(super) fn boss_process(&mut self) {
        self.boss_ran = self.sim_elapsed;
        let Some(bg) = self.boss_game.clone() else { return };
        let Some((boss_id, _)) = bg.current else {
            self.boss_rocks_process(true);
            // (FireballAction.OnDestroy destroys the fireballs in flight; the mutators stay.)
            self.boss_magma_tick();
            if let Some(b) = self.boss_game.as_mut() {
                b.fireballs.clear();
            }
            // (The tombstones outlive the boss.)
            self.boss_tomb_process();
            // P-FLIGHTOUTLIVE: so do the flights, behaviours of the thrown bloons themselves (P-FLIGHTTURN): recording
            // gaps_boss/bloonarius_sub_050 rt 1110, the dead Bloonarius goes, 15 Greens fly on and land in turn.
            // RRBTD6_NO_FLIGHTOUTLIVE.
            if !env_flag!("RRBTD6_NO_FLIGHTOUTLIVE") {
                self.boss_flights(self.boss_in_turn && !env_flag!("RRBTD6_NO_FLIGHTTURN"));
            }
            return;
        };
        self.boss_inv_start = bloon_idx(&self.bloons, &self.bidx, boss_id).map(|j| (self.sim_elapsed, boss_id, self.boss_is_invulnerable(&self.bloons[j])));
        self.boss_magma_tick();
        self.boss_fireballs_process();
        // (CreatePropsOnBloonAction is before the Blastapopoulos's timers, so new rocks wait a frame.)
        self.boss_rocks_process(false);
        let rc = self.round_clock;
        if env_flag!("RRBTD6_BOSS_LOG") && rc % 120 == 0 {
            if let Some(j) = bloon_idx(&self.bloons, &self.bidx, boss_id) {
                let b = &self.bloons[j];
                eprintln!("bosslog rc {rc} hp {} inv_flag {} is_inv {} dist {:.1} flights {} knocked {} psi {}", b.hp, bg.invulnerable,
                    self.boss_is_invulnerable(b), b.dist, bg.flights.len(), b.knocked(), b.psi.is_some());
                for o in self.bloons.iter().filter(|o| o.id != boss_id && self.defs[o.kind].tags.iter().any(|t| t == "Boss" || t == "Rock" || t == "Undead" || t == "Miniboss")) {
                    let d = &self.defs[o.kind];
                    eprintln!("bosslog   minion {} hp {} pos [{:.0},{:.0}] model {:?}", d.base_id, o.hp, o.pos[0], o.pos[1], d.model);
                }
                // (Per tower: distance to the boss against its range, the health its projectiles took off, pops.)
                for (ti, t) in self.towers.iter().enumerate() {
                    let d = ((t.pos[0] - b.pos[0]).powi(2) + (t.pos[1] - b.pos[1]).powi(2)).sqrt();
                    eprintln!("bosslog   tower {ti} tiers {:?} dist {:.1} range {:.1} damage_total {} pops {}", t.tiers, d, self.range(ti), t.damage, t.pops);
                }
            }
        }
        // (PhayzeBehavior is before the TimeTriggers in the boss's behaviour list.)
        if let Some(j) = bloon_idx(&self.bloons, &self.bidx, boss_id) {
            self.boss_phayze_process(j);
        }
        // (LychBossSuperScript is the boss's third behaviour; it has no TimeTriggers.)
        if let Some(j) = bloon_idx(&self.bloons, &self.bidx, boss_id) {
            self.boss_lych_process(j);
        }
        // (OverheatTrigger comes before the TimeTriggers in the Blastapopoulos's behaviours.)
        if let Some(j) = bloon_idx(&self.bloons, &self.bidx, boss_id) {
            self.boss_heat_process(j);
        }
        // (DashForwardsAction is before the WaitForSecondsActions and TimeTriggers in the Phayze's
        // behaviours: a Dash started this frame is first checked the next.)
        if let Some(j) = bloon_idx(&self.bloons, &self.bidx, boss_id) {
            self.boss_dash_process(j);
        }
        if let Some(j) = bloon_idx(&self.bloons, &self.bidx, boss_id) {
            self.boss_timers(j);
        }
        self.boss_rock_process();

        if let Some(j) = bloon_idx(&self.bloons, &self.bidx, boss_id) {
            let (bpos, bdist, bpath, brot) = (self.bloons[j].pos, self.bloons[j].dist, self.bloons[j].path, self.bloons[j].rot);
            let bz = self.bloons[j].height;
            let bg_curves = bg.curves.clone();
            let tier = bg.tier.clone();
            let mut k = 0;
            // P-BOSSSPAWNORDER: each SpawnBloonsAction is a behaviour of its own with its own spawn
            // times, so a frame's spawns come in the boss's behaviour order, not in the order they
            // were queued (recordings gaps_boss/bloonarius_{boomerang_050 rt 1259, wizard_050 rt
            // 1539}, boss/boss_bloonarius_*: StrongSpawn's Ceramic, behaviour 9, before the Greens
            // of 10 and 13 queued earlier). Queued order within one action. RRBTD6_NO_BOSSSPAWNORDER.
            if !env_flag!("RRBTD6_NO_BOSSSPAWNORDER") {
                if let Some(bg) = self.boss_game.as_mut() {
                    bg.spawn_times.sort_by_key(|s| s.1);
                }
            }
            loop {
                let Some(bg) = self.boss_game.as_mut() else { break };
                if k >= bg.spawn_times.len() {
                    break;
                }
                if bg.spawn_times[k].0 > rc {
                    k += 1;
                    continue;
                }
                let (_, ai) = bg.spawn_times.remove(k);
                // (A Diamondback segment's action spawns from that segment.)
                let (a, (bpos, bdist, bpath, brot)) = match self.diamond_action(ai) {
                    Some(x) => x,
                    None => match tier.as_ref().and_then(|t| t.behaviors.get(ai)) {
                        Some(a) => (a.clone(), (bpos, bdist, bpath, brot)),
                        None => continue,
                    },
                };
                let Some(&kind) = a["bloonType"].as_str().and_then(|n| self.by_name.get(n)) else { continue };
                let f = |key: &str| a[key].as_f64().unwrap_or(0.0) as f32;
                let mut dist = bdist + f("spawnDistAhead");
                if f("spawnTrackMax") > 0.0 {
                    let (spawn, leak) = self.track_ends.get(bpath as usize).map_or((None, None), |e| (e.0, e.1));
                    // VERIFIED-DECOMP P-SOULUNTIL: MaxDistUntilSpawn (Path.get_MaxDistUntilSpawn 58.2 @0x1812b0270) is
                    // (totalPathLength - spawnDist) - totalPathLength in f32, not -spawnDist, and both getters count
                    // the routers' paths. Recording cov_bosses/cov_boss_lych_t2 rt 634 (Underground, spawn 205.21): the
                    // three souls are one float up from -spawnDist's. RRBTD6_NO_SOULUNTIL.
                    let (s_until, l_until) = if env_flag!("RRBTD6_NO_SOULUNTIL") {
                        (-spawn.unwrap_or(0.0), leak.unwrap_or(0.0))
                    } else {
                        (self.max_until_spawn(bpath as usize), self.leak_dist(bpath as usize))
                    };
                    let (mn, mx) = (f("spawnTrackMin"), f("spawnTrackMax"));
                    dist = self.spawn_track_dist(s_until, l_until, mn, mx);
                }
                // (SpawnBloon places it with Bloon.SetPath, which doesn't hold it at the entrance; its
                // first Bloon.Move does: recording x_boss_lych rt 261, MiniLych1 7911 made at
                // 121.46, clamped to 133.6 (Tutorial's 183.6 - 1.25 x 40) at 262. P-BOSSSPAWNUNHELD,
                // RRBTD6_NO_BOSSSPAWNUNHELD.)
                let kind = self.minion_kind(kind);
                let id = if env_flag!("RRBTD6_NO_BOSSSPAWNUNHELD") { self.spawn_on(kind, dist, bpath) } else { self.spawn_boss_child(kind, dist, bpath, self.bloons.get(j).map(|b| b.cseq)) };
                // (The spawn's own behaviours: the MiniLych's TimeTrigger + SpawnTombstoneBloonsAction.)
                if let Some(name) = a["bloonType"].as_str() {
                    self.boss_tomb_attach(id, name, kind);
                }
                // (SpawnBloon @0x181330ad0, 58.2: a MOAB-class child (BloonModel +0x90) takes its curve
                // from moabAnimCurveIds with its own moabAnimIndex; when that list is empty the curve
                // stays the last one used. RRBTD6_NO_BOSSMOABCURVE.)
                let moab = self.defs[kind].is_moab && !env_flag!("RRBTD6_NO_BOSSMOABCURVE") && a["moabAnimCurveIds"].as_array().is_some_and(|c| !c.is_empty());
                let list = if moab { "moabAnimCurveIds" } else { "animCurveIds" };
                let curves = a[list].as_array().map_or(0, |c| c.len()).dmax(1);
                let bg = self.boss_game.as_mut().unwrap();
                let ix = bg.anim_index.entry(if moab { ai | 1 << 30 } else { ai }).or_insert(0);
                let curve = *ix % curves;
                *ix = (*ix + 1) % curves;
                // MoveWithAnimator.Initialise (58.2 @0x1813599b0): startPos is the boss's position;
                // with animateToTrackPosition (spawnTrackMax > 0, SpawnBloon) the curve's offset at 0
                // is added to it, startRotation being the boss's (TransformBehavior.rotation, SpawnBloon
                // 58.2 @0x181330ad0). (Matches the start offsets measured before the curves were
                // exported: BleedRight (-5, -15), BleedLeft (0, 16), BleedRear (24, 0.2), boss heading
                // +x.) RRBTD6_NO_BOSSCURVES: no curve offsets.
                let to_track = f("spawnTrackMax") > 0.0;
                let rot = brot + 180.0;
                let cd = if env_flag!("RRBTD6_NO_BOSSCURVES") { None } else { bg_curves.get(a[list][curve].as_str().unwrap_or("")).cloned() };
                let start = match (&cd, to_track) {
                    (Some(c), true) => {
                        let o = curve_offset(c, 0.0, rot);
                        [bpos[0] + o[0], bpos[1] + o[1]]
                    }
                    _ => bpos,
                };
                let frames = (f("animationLength") * 60.0) as i64;
                if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
                    let end = self.bloons[j].pos;
                    self.bloons[j].boss_off = true;
                    self.bloons[j].spawn_round = u32::MAX;
                    // (P-RAMPCOPY.)
                    self.bloons[j].shared_model = Some(self.bloons[j].kind);
                    // (SpawnBloon @0x181330ad0, 58.2: the spawn's lowestLayerNumber (+0x174) = 0, so
                    // DistributeCash.PostDegrade (@0x181328e30) pays nothing for it: recording
                    // boss_bloonarius_dart_204 rt 722, bleed Green 656 popped, cash unchanged.)
                    if !env_flag!("RRBTD6_NO_BOSSSPAWNCASH") {
                        self.bloons[j].lowest = 0;
                        self.mark_always_rec(id);
                    }
                    // INFERRED (recording x_boss_lych rt 262: MiniLych1 7924, made at 440.50 by the
                    // ethereal's SpawnBloonsAction, takes no hit before its first Bloon.Move): a bloon
                    // SetPath placed in the boss's Process isn't in the CollisionGrid until it has
                    // moved (`unplaced`, as the tombstone below). Only without an animator:
                    // SpawnBloon (VERIFIED-DECOMP 58.2 @0x181330ad0) returns before
                    // AddAnimatorMutator when the curve id is empty (the MiniLych souls); one that
                    // flies (Bloonarius's bleeds) is hit on landing (boss_bloonarius_super_300 rt 392).
                    // RRBTD6_NO_BOSSSPAWNUNPLACED.
                    let animated = a[list][curve].as_str().is_some_and(|c| !c.is_empty());
                    if !animated && !env_flag!("RRBTD6_NO_BOSSSPAWNUNPLACED") {
                        self.bloons[j].unplaced = true;
                    }
                    // P-SOULONTRACK (VERIFIED-DECOMP: SpawnBloon 58.2 @0x181330ad0 returns before
                    // AddAnimatorMutator when the curve id is empty, so Bloon.SetPath @0x1812f4c10's
                    // track point is where the soul is, never a Lerp from the boss): recording
                    // gaps_boss/lych_bomb_050 rt 201, MiniLych1 at 436.11 is y -56.453053 (the track
                    // point) in the game, -56.453056 (Lerp(boss, point, 1)) in the clone.
                    // RRBTD6_NO_SOULONTRACK.
                    let start = if !animated && !env_flag!("RRBTD6_NO_SOULONTRACK") { end } else { start };
                    self.bloons[j].pos = start;
                    self.bloons[j].prev = start;
                    // AddAnimatorMutator's animateToTrackPosition is spawnTrackMax > 0 (SpawnBloon
                    // @0x181330ad0); without it MoveWithAnimator.Process (58.2 @0x181359cc0) puts the
                    // spawn at startPos + the curve's offset, then walks it to the track point.
                    // RRBTD6_NO_BOSSWALK: straight to the track like the others.
                    // VERIFIED-DECOMP P-FLIGHTZ: its height is startPos.z (the boss's, with animateToTrackPosition plus the
                    // curve's at 0) + curvePosY(t); at the end it is set down on the track (MoveWithAnimator.Initialise
                    // 58.2 @0x1813599b0, Process @0x181359cc0). Recording visual/vis_boss_bloonarius rt 663-753: 180 + 12.9
                    // + 42.79 = 235.69 at the top, 20 at the end. RRBTD6_NO_FLIGHTZ.
                    let zc = cd.clone().filter(|_| animated && !env_flag!("RRBTD6_NO_FLIGHTZ")).map(|c| {
                        let z = if to_track { bz + c.y.evaluate(0.0) } else { bz };
                        (c, z)
                    });
                    if let Some((_, z)) = &zc {
                        self.bloons[j].height = *z;
                    }
                    let walk = match cd {
                        Some(c) if !to_track && !env_flag!("RRBTD6_NO_BOSSWALK") => Some((c, rot, speed_frames(self.defs[kind].speed))),
                        _ => None,
                    };
                    self.boss_game.as_mut().unwrap().flights.push(Flight { id, start, end, t0: rc, frames, walk, zc });
                    // VERIFIED-DECOMP P-ANIMSLOT (as P-SKINSLOT: SpawnBloon 58.2 @0x181330ad0 -> AddAnimatorMutator, SortedListLite.Add
                    // @0x1825c0700): the throw is a mutator in the bloon's list until it is down (MoveWithAnimator.Process @0x181359cc0), so
                    // what it catches in the air is filed behind it. First in all 1.0 million BM lines that have it. Recording
                    // diamondback_defence_normal_t5 rt 1217: BFBs thrown into the vines have [Medium, Close, Far], not [Far, ...]; their
                    // MOABs' first burn, with the old lastTick, is Far, and Close ticks at once. RRBTD6_NO_ANIMSLOT.
                    if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id).filter(|_| animated && !env_flag!("RRBTD6_NO_ANIMSLOT")) {
                        // (P-ANIMSEQ: a number of its own, lower than that of the first burn it catches; with the same one that burn ticked ahead of the landing,
                        // P-FLIGHTBEFOREDOT. Recording cov_boss_bloonarius_elite_t5 rt 3679: Bad 197219 comes down and its CarpetSpikes' 670 count.
                        // RRBTD6_NO_ANIMSEQ.)
                        let seq = self.effect_seq + u64::from(env_flag!("RRBTD6_NO_ANIMSEQ"));
                        self.effect_seq += 1;
                        let e = Effect { mutr: 0, orig: 0, model: 0, glue: 0, src: 0, overlay: Default::default(), seq, kind: EffectKind::Unarmor { bits: 0 }, id: "MoveWithAnimator".into(),
                            frames_left: f32::INFINITY, total: f32::INFINITY, added: self.sim_elapsed, layers: u32::MAX, owner: 0, distribute: (true, false), keep: false };
                        self.bloons[j].effects.insert(0, e);
                    }
                }
            }
        }
        // LychTombstoneSpawnAction.Process (the boss's 22nd behaviour, after the SpawnBloonsActions).
        if let Some(j) = bloon_idx(&self.bloons, &self.bidx, boss_id) {
            self.boss_lych_tomb_spawns(j);
        }
        // The tombstones' own Process, after the boss's (they are made after it).
        self.boss_tomb_process();
        self.boss_flights(self.boss_in_turn && !env_flag!("RRBTD6_NO_FLIGHTTURN"));
    }

    /// P-FLIGHTTURN: a flight is a behaviour of its own bloon, in that bloon's place in the process list:
    /// with the boss's behaviours run in an attack's turn (P-BOSSINTURN, `in_turn`) only the bloons that
    /// have had theirs fly, the others at the end of the moves (recording gaps_boss/bloonarius_etienne_l20
    /// rt 2945: two older drones steer for a flying Green where it was). RRBTD6_NO_FLIGHTTURN.
    pub(super) fn boss_flights(&mut self, in_turn: bool) {
        self.boss_flights_of(in_turn, None);
    }

    /// VERIFIED-DECOMP P-FLIGHTBEFOREDOT (as P-MTBBEFOREDOT; Simulation.Simulate 58.2 @0x180bf99d0, one process list): a flight older than a burn has
    /// its step before that burn ticks, so on the frame it lands the tick counts. Recording diamondback_defence_elite_t5 rt 2788:
    /// CeramicFortified 173331, thrown before its Spirit of the Forest came on. RRBTD6_NO_FLIGHTBEFOREDOT.
    pub(super) fn flight_before_dot(&mut self, id: u64, dot: u64) {
        if self.boss_game.as_ref().is_none_or(|b| b.flights.is_empty()) || self.flown.0 == self.sim_elapsed && self.flown.1.contains(&id) || env_flag!("RRBTD6_NO_FLIGHTBEFOREDOT") {
            return;
        }
        let due = bloon_idx(&self.bloons, &self.bidx, id)
            .and_then(|j| self.bloons[j].effects.iter().find(|e| &*e.id == "MoveWithAnimator"))
            .is_some_and(|e| e.seq != 0 && e.seq < dot && e.added != self.sim_elapsed);
        if due {
            self.boss_flights_of(false, Some(id));
        }
    }

    /// `only`: that bloon's flight alone.
    fn boss_flights_of(&mut self, in_turn: bool, only: Option<u64>) {
        let rc = self.round_clock;
        // The flights (MoveWithAnimator.Process, 58.2 @0x181359cc0), t = animTimer / animLengthFrames:
        // with animateToTrackPosition Vector3.Lerp(startPos, track point, t), on the track at the end
        // and moving from the frame after; without, startPos + the curve's offset at t, then from the
        // curve's end travelToPath: each frame, within 3 x speedFrames (literal 3.0 @0x1843efd90) of the
        // track point the mutator goes (it stays put that frame), else it steps speedFrames toward it
        // (recording boss_bloonarius_super_300: Ceramic 49367 made at rt 3205 on the boss, on the
        // spew curve to rt 3295, then steps of 1.1458 to its track point).
        let flights = self.boss_game.as_ref().map(|b| b.flights.clone()).unwrap_or_default();
        let mut keep = Vec::new();
        let mut landed = Vec::new();
        if self.flown.0 != self.sim_elapsed {
            self.flown = (self.sim_elapsed, Vec::new());
        }
        for fl in flights {
            if only.is_some_and(|o| o != fl.id) || self.flown.1.contains(&fl.id) || (in_turn && !self.moved_early.contains(&fl.id)) {
                keep.push(fl);
                continue;
            }
            self.flown.1.push(fl.id);
            let Some(j) = bloon_idx(&self.bloons, &self.bidx, fl.id) else { continue };
            let (start, end) = (fl.start, fl.end);
            let t = (rc - fl.t0) as f32 / fl.frames.dmax(1) as f32;
            // (P-FLIGHTZ)
            if let Some((c, z)) = &fl.zc {
                let b = &self.bloons[j];
                self.bloons[j].height = if rc - fl.t0 < fl.frames { c.y.evaluate(t) + z } else { self.track_height(b.path, b.dist, self.base_z(b.kind)) };
            }
            if let Some((c, rot, sf)) = &fl.walk {
                if rc - fl.t0 < fl.frames {
                    let o = curve_offset(c, t, *rot);
                    self.bloons[j].pos = [start[0] + o[0], start[1] + o[1]];
                    keep.push(fl);
                    continue;
                }
                let p = if rc - fl.t0 == fl.frames {
                    let o = curve_offset(c, t, *rot);
                    [start[0] + o[0], start[1] + o[1]]
                } else {
                    self.bloons[j].pos
                };
                let (dx, dy) = (end[0] - p[0], end[1] - p[1]);
                // VERIFIED-DECOMP P-FLIGHTSLOW (MoveWithAnimator.Process, 58.2 @0x181359cc0): both the step and the
                // limit read the bloon's current model (+0x168) .speedFrames (+0xf0), slows and zones included.
                // Recording gaps_boss/bloonarius_scrapper_005 rt 1884: Ceramics 5529 / 5557 with "MoveWithAnimator:-1
                // Bloonscrapper:Slow:-1" walk 0.8594 a frame instead of 1.1458. RRBTD6_NO_FLIGHTSLOW.
                let sf = &if env_flag!("RRBTD6_NO_FLIGHTSLOW") {
                    *sf
                } else {
                    let b = &self.bloons[j];
                    let d = &self.defs[b.kind];
                    speed_frames(b.model_speed(d, b.frozen_speed(d, b.def_speed(d))) * (b.speed_mult(d) * b.zone_mult))
                };
                let lim = sf * 3.0;
                if dx * dx + dy * dy <= lim * lim {
                    self.bloons[j].pos = p;
                    self.bloons[j].boss_off = false;
                    landed.push(fl.id);
                    continue;
                }
                let m = (dx * dx + dy * dy).sqrt();
                self.bloons[j].pos = [p[0] + dx / m * sf, p[1] + dy / m * sf];
                keep.push(fl);
                continue;
            }
            if rc - fl.t0 >= fl.frames {
                // (The last frame keeps t x diff + startPos at t = 1, not the track point itself:
                // recording boss_bloonarius_super_300 rt 391, Green 4247 at y 11.900002, on the track
                // (11.9) from 392. RRBTD6_NO_BOSSLERPEND.)
                self.bloons[j].pos = if env_flag!("RRBTD6_NO_BOSSLERPEND") { end } else { [(end[0] - start[0]) * 1.0 + start[0], (end[1] - start[1]) * 1.0 + start[1]] };
                self.bloons[j].boss_off = false;
                landed.push(fl.id);
                continue;
            }
            self.bloons[j].pos = [t * (end[0] - start[0]) + start[0], t * (end[1] - start[1]) + start[1]];
            keep.push(fl);
        }
        // P-FLIGHTLANDZ: down, it's at its track spot's height at once, not only from its next move. Recording
        // gaps_boss/bloonarius_brickell_l20 rt 2639: Green 2578 lands (BZ 39.7 -> 20) and the mine it meets the frame
        // after sends its SeaMineSeeking up at 20 (1.94 a frame). RRBTD6_NO_FLIGHTLANDZ.
        if !env_flag!("RRBTD6_NO_FLIGHTLANDZ") {
            for &id in &landed {
                if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
                    let (path, dist, kind) = (self.bloons[j].path, self.bloons[j].dist, self.bloons[j].kind);
                    let h = self.track_height(path, dist, self.base_z(kind));
                    self.bloons[j].height = h;
                }
            }
        }
        // (P-ANIMSLOT)
        for &id in &landed {
            if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
                self.bloons[j].effects.retain(|e| &*e.id != "MoveWithAnimator");
            }
        }
        let now = self.sim_elapsed;
        if let Some(bg) = self.boss_game.as_mut() {
            bg.flights = keep;
            if bg.landed.0 == now {
                bg.landed.1.append(&mut landed);
            } else {
                bg.landed = (now, landed);
            }
        }
    }

    /// Off its path's segment lists this frame: Path.Process files the bloons before they move, so
    /// a boss spawn still flying then (offTrackCount, MoveWithAnimator) isn't on one until the frame
    /// after it lands (recording x_boss_bloonarius rt 274: Green 5756 lands and an Archmage bolt
    /// within reach doesn't turn for it). P-BOSSLANDSEG, RRBTD6_NO_BOSSLANDSEG.
    pub(super) fn boss_unfiled(&self, b: &Bloon) -> bool {
        // P-SCRAPUNFILED: nor the bloon object of a held MOAB the Bloonscrapper's shred pops: it was
        // off the track as Path.Process filed the lists (recording gaps_boss/vortex_scrapper_500 rt
        // 154: its Ceramic isn't targeted until 155). RRBTD6_NO_SCRAPUNFILED.
        if self.scrap_popped == (self.sim_elapsed, b.id) && !env_flag!("RRBTD6_NO_SCRAPUNFILED") {
            return true;
        }
        if env_flag!("RRBTD6_NO_BOSSLANDSEG") {
            return false;
        }
        // P-TOMBUNFILED: nor a tombstone made this frame, in the boss's Process after Path.Process
        // filed the lists (recording gaps_boss/lych_ace_005 rt 655: Neva-Miss dart 9423, without a
        // Target, looks that frame and takes Tombstone1 10390 only at its next look, 660).
        // RRBTD6_NO_TOMBUNFILED.
        if self.boss_game.is_some() && b.unplaced && b.born / 4 == self.sim_elapsed && !env_flag!("RRBTD6_NO_TOMBUNFILED") {
            return true;
        }
        b.boss_off || self.boss_game.as_ref().is_some_and(|g| g.landed.0 == self.sim_elapsed && g.landed.1.contains(&b.id))
    }

    /// AddBossSkinMutator on a bloon the boss made (see `Game::always_rec`).
    fn mark_always_rec(&mut self, id: u64) {
        let Some(n) = bloon_idx(&self.bloons, &self.bidx, id) else { return };
        let o = self.bloons[n].obj as usize;
        // VERIFIED-DECOMP P-SKINSLOT (AddBossSkinMutator.Mutate 58.2 @0x18131ce40, SortedListLite.Add @0x1825c0700): it is a mutator in the
        // bloon's list, which shifts where later ones are filed. Recording cov_bosses/cov_boss_bloonarius_elite_t2 rt 2150: Black 5596 is
        // [Cryo, chipping, Icicles, BossSkin], so its copy's Icicle 6517 follows without a lag. RRBTD6_NO_SKINSLOT.
        // VERIFIED-DECOMP P-SKINMOABPOP (as P-CAMOBLOCKKEEP: Bloon.RemoveAllMutators 58.2 @0x1812f46c0 leaves only those with dontRemoveOnBloonDegrade; that this one has no such flag is from the BM lines):
        // a MOAB-class bloon's pop takes it off; a Diamond Bloon's Ceramic keeps it. BM lines of diamondback_defence_elite_t5, _t3 and
        // split: gone at all 433 MOAB-class pops, on at all 306 others; rt 2308 there: with it off the list the copies' Carpet
        // of Spikes comes before the vines and has the popped layer's last tick. RRBTD6_NO_SKINMOABPOP.
        if !env_flag!("RRBTD6_NO_SKINSLOT") && !self.bloons[n].effects.iter().any(|e| &*e.id == "BossSkinMutator") {
            self.effect_seq += 1;
            // (Mutate's AddOverlayToBloonModel: the BossData's overlay type at +0xb8, the boss's slime on its bloons.)
            let look = match self.boss_game.as_ref().and_then(|b| b.tier.as_ref()).map(|t| t.family.as_str()) {
                Some("Bloonarius") => "BloonariusChildren",
                Some("Lych") => "LychChildren",
                _ => "",
            };
            let e = Effect { mutr: 0, orig: 0, model: 0, glue: 0, src: 0, overlay: look.into(), seq: self.effect_seq, kind: EffectKind::Unarmor { bits: 0 }, id: "BossSkinMutator".into(),
                frames_left: f32::INFINITY, total: f32::INFINITY, added: self.sim_elapsed, layers: u32::MAX, owner: 0, distribute: (true, false), keep: env_flag!("RRBTD6_NO_SKINMOABPOP") };
            self.bloons[n].effects.push(e);
        }
        if self.always_rec.len() <= o {
            self.always_rec.resize(o + 1, false);
        }
        self.always_rec[o] = true;
    }

    /// A bloon a boss threw that comes down this frame.
    pub(super) fn boss_landing(&self, id: u64) -> bool {
        self.boss_game.as_ref().is_some_and(|g| g.landed.0 == self.sim_elapsed && g.landed.1.contains(&id))
    }

    /// MoveWithAnimator.Process (58.2 @0x181359cc0): the flying bloon's display scale (+0x1fc) is the curve's scale at t, 1 once down.
    /// The display takes it a step later than the height (real vis_boss_diamondback_skull 1500 / 1506: bloon 24827 rises 14.527 between
    /// frames 3 and 9 while its scale is the curve's at 2 and 8).
    pub fn flight_scale(&self, id: u64) -> f32 {
        let Some(f) = self.boss_game.as_ref().and_then(|b| b.flights.iter().find(|f| f.id == id)) else { return 1.0 };
        let at = self.round_clock - f.t0 - 1;
        f.zc.as_ref().filter(|_| at > 0 && at < f.frames).map_or(1.0, |(c, _)| c.scale.evaluate(at as f32 / f.frames.dmax(1) as f32))
    }

    pub(super) fn boss_flying(&self, id: u64) -> bool {
        self.boss_game.as_ref().is_some_and(|b| b.flights.iter().any(|f| f.id == id))
    }

    /// The current boss's BuffBloonSpeedModel: (speedBoost, debuffInRadius).
    fn boss_speed_buff(&self) -> Option<(f32, f32)> {
        if env_flag!("RRBTD6_NO_BOSSBUFFSPEED") {
            return None;
        }
        let bg = self.boss_game.as_ref()?;
        bg.current?;
        let m = bg.tier.as_ref()?.first("BuffBloonSpeedModel")?;
        Some((m["speedBoost"].as_f64().unwrap_or(1.0) as f32, m["debuffInRadius"].as_f64().unwrap_or(0.0) as f32))
    }

    /// BuffBloonSpeed.OnBloonSpawned (VERIFIED-DECOMP 58.2 @0x18131f740; Attatched subscribes it
    /// when the boss is made): a bloon that isn't a boss (BloonModel.isBoss +0x91) and hasn't the
    /// mutator active gets BloonBuffMutator ("BossBloonBuffSpeed", recording x_boss_vortex's BM
    /// lines) for good (time -1): its speed x speedBoost. P-BOSSBUFFSPEED, RRBTD6_NO_BOSSBUFFSPEED.
    pub(super) fn boss_buff_spawned(&mut self, j: usize) {
        let Some((boost, _)) = self.boss_speed_buff() else { return };
        let b = &self.bloons[j];
        if self.defs[b.kind].is_boss || b.effects.iter().any(|e| &*e.id == "BossBloonBuffSpeed") {
            return;
        }
        self.effect_seq += 1;
        let seq = self.effect_seq;
        let added = self.sim_elapsed;
        self.bloons[j].effects.push(Effect { mutr: 0, orig: 0, model: 0, glue: 0,
            src: 0,
            kind: EffectKind::Slow { mult: boost, glue: 0, bonus: 0.0, tm: None },
            id: "BossBloonBuffSpeed".into(),
            frames_left: f32::INFINITY,
            total: f32::INFINITY,
            added,
            layers: u32::MAX,
            owner: 0,
            distribute: (false, false),
            keep: true,
            // (BuffBloonSpeedModel.speedBoostOverlayGroup.)
            overlay: "VortexBloonSpeedBuff".into(),
            seq,
        });
        // (The Spawner comes before the bloons in the process list, so a frame's spawn is there for
        // the boss's Process that frame, which the clone ran already: its test now; recording
        // x_boss_vortex rt 433, a Black sent out 30 ahead of Vortex on a Process frame never shows
        // the buff. RRBTD6_NO_BOSSBUFFSPAWNPROC.)
        let ran = !env_flag!("RRBTD6_NO_BOSSBUFFSPAWNPROC") && self.boss_game.as_ref().is_some_and(|bg| bg.buff_ran == self.sim_elapsed);
        let boss = self.boss_game.as_ref().and_then(|bg| bg.current).and_then(|(id, _)| bloon_idx(&self.bloons, &self.bidx, id));
        if let (true, Some(i), Some((_, r))) = (ran, boss, self.boss_speed_buff()) {
            let (bpath, bdist, bpos) = (self.bloons[i].path, self.bloons[i].dist, self.bloons[i].pos);
            let b = &self.bloons[j];
            let off = if b.path == bpath {
                !(b.dist < bdist - r)
            } else {
                let (dx, dy) = (b.pos[0] - bpos[0], b.pos[1] - bpos[1]);
                !(r * r < dx * dx + dy * dy)
            };
            if off {
                self.bloons[j].effects.retain(|e| &*e.id != "BossBloonBuffSpeed");
            }
        }
    }

    /// BuffBloonSpeed.Process (VERIFIED-DECOMP 58.2 @0x18131f8a0): on frames divisible by 15, or
    /// by 5 while the boss's TotalSpeedFrames is negative (knocked back), every other bloon with the
    /// mutator loses it when it is on the boss's path and no more than debuffInRadius behind it
    /// (distanceTraveled >= the boss's - radius), or on another path within radius of it.
    /// After bloon `id` moved: the boss's own behaviours that run in its Process after its move.
    /// P-STUNPET: one of Tower.AddMutatorIncludeSubTowers' children (VERIFIED-DECOMP @0x180d08150: TowerManager.
    /// GetChildTowers), a Beast Handler's pets too. Recording gaps_boss/vortex_beast_050 rt 960: the T-Rex stands
    /// still for the 960 frames. RRBTD6_NO_STUNPET.
    /// VERIFIED-DECOMP P-STUNGRANDCHILD (GetChildTowers 58.2 @0x180e20890 goes by the parent id, which CreateTypedTower.CreateTower @0x180fd6d30 takes
    /// from the tower that emitted it; AddParagonMutatorIncludeSubTowers @0x180d087a0 goes one level down): a Paragon Sentry's own Sentries are its children, not the
    /// Engineer Paragon's (`parent` is where their pops go). Recording cov_boss_vortex_t5: the Paragon and its three Sentries stand still from 2297 to 3916,
    /// SentryParagonChild 611479 fires at 2772 and 499949 at 2776. RRBTD6_NO_STUNGRANDCHILD.
    fn boss_child(s: &SubTower, id: u64) -> bool {
        (if env_flag!("RRBTD6_NO_STUNGRANDCHILD") { s.parent } else { s.maker }) == id && if s.pet { !env_flag!("RRBTD6_NO_STUNPET") } else { !s.spec.no_parent_mutators }
    }

    /// StunTowersInRadiusAction (see boss_action).
    /// The TowerFreezeMutator for `frames` on tower `id` and its sub-towers (AddMutatorIncludeSubTowers).
    pub(super) fn stun_with_subs(&mut self, id: u64, frames: f32, fx: &str) {
        self.boss_syncs_drones(id);
        for t in 0..self.towers.len() {
            if (self.towers[t].id == id || self.towers[t].sub.as_ref().is_some_and(|s| Game::boss_child(s, id))) && !self.ignores_stun(t) {
                (self.towers[t].boss_stun, self.towers[t].stun_alone) = (frames, false);
                self.towers[t].boss_stun_fx = fx.to_string();
                if let Some(a) = self.towers[t].air.as_mut() {
                    a.pm_switch = true;
                }
            }
        }
    }

    pub(super) fn boss_stun_towers(&mut self, i: usize, r: f32, dur: f32, pmul: f32, fx: &str) {
        let pos = self.bloons[i].pos;
        let mut hit: Vec<(u64, f32)> = Vec::new();
        for t in 0..self.towers.len() {
            let x = &self.towers[t];
            if self.power_tower_defs.values().any(|&d| d == x.def) || self.def_kind(x.def) == "Spirit-Tower" || x.suspended || self.ignores_stun(t) {
                continue;
            }
            // (A Beast Handler pet: its handler, by distance from the pet (PerformAction @0x181332a10).)
            let tw = match &x.sub {
                Some(s) if s.pet => match self.towers.iter().find(|o| o.id == s.parent) { Some(o) => o, None => x },
                _ => x,
            };
            // VERIFIED-DECOMP P-PARAGONSUBPULSE (was P-SENTRYPULSE): a Paragon's sub-tower is no Paragon itself (TowerModel.isParagon +0x134), so
            // PerformAction (58.2 @0x181332a10) gives it the plain mutator, and AddMutatorIncludeSubTowers (@0x180d08150) returns for one with a
            // Paragon above it (IsParentTowerAParagonRecursive, isParagonMutator +0x52). The Paragon hit itself hands it on (AddParagonMutatorIncludeSubTowers).
            // Recordings cov_boss_vortex_t4 rt 4286, _t5 rt 2298: the Engineer Paragon's Sentries in the radius go on, their Engineer outside it;
            // an Engineer 5-0-1's stop (cov_boss_vortex_t3). RRBTD6_NO_PARAGONSUBPULSE.
            if x.sub.is_some() && tw.paragon.is_none() && self.paragon_rooted(t) && !env_flag!("RRBTD6_NO_PARAGONSUBPULSE") {
                continue;
            }
            // P-STUNPET (VERIFIED-DECOMP 58.2 @0x181332a10): measured from the pet's own place, then its handler gets it.
            // (Corvus's Spirit doesn't: gaps_boss/vortex_corvus_l20 rt 3065, both go on firing.)
            let from = if self.def_kind(tw.def) != "BeastHandler" || env_flag!("RRBTD6_NO_STUNPET") { tw.pos } else { x.pos };
            let (dx, dy) = (pos[0] - from[0], pos[1] - from[1]);
            if r * r < dx * dx + dy * dy {
                continue;
            }
            let frames = if tw.paragon.is_some() { (pmul * dur * 60.0) as i32 } else { (dur * 60.0) as i32 } as f32;
            hit.push((tw.id, frames));
        }
        // P-VORTEXSTUNTURN: as P-STUNCOUNTTURN / P-STUNCOUNTONCE: a tower newer than the boss counts one the frame it lands
        // (recording gaps_boss/vortex_beast_050 rt 1919: the Microraptor, held from 960, fires 959 later).
        // Off: gaps_boss/vortex_super_500 rt 1318 loses by it. HYPOTHESIS, RRBTD6_VORTEXSTUNTURN=1 turns it on.
        let bseq = Some(self.bloons[i].cseq).filter(|_| env_flag!("RRBTD6_VORTEXSTUNTURN"));
        let (in_turn, now) = (self.boss_in_turn && !env_flag!("RRBTD6_NO_STUNCOUNTONCE"), self.sim_elapsed);
        // VERIFIED-DECOMP P-STUNINSTANT (P-STUNCOUNTTURN's count, Mutable.RemoveExpiredMutators 58.2 @0x181277070; Simulation.Simulate @0x180bf99d0, the process
        // list in creation order): an instant shot sets this off in its own tower's turn. A tower made after that one still counts a frame of it
        // in this step; here the shot may land after the next tower's count. Recording vq_Vortex_elite rt 1839: Sniper 489's shot of 759 breaks
        // the skull, the three newer Snipers fire again at 1839, the five others at 1840. RRBTD6_NO_STUNINSTANT.
        // P-STUNINSTANTLATE (the same list; an Attack an upgrade brings is last in it, Entity.AddBehaviorsOrUpdateModels @0x1812735f0): what matters is
        // whether the shot was made before the tower's count, and a Paragon's Attacks come after the towers that were there. Recording
        // vq5c_Vortex rt 989: the Sniper Paragon, placed first, fires after the temples; they all stay stunned the whole 1620 frames.
        // RRBTD6_NO_STUNINSTANTLATE.
        let shooter = Some(self.proj_cursor).filter(|_| self.in_instant && !env_flag!("RRBTD6_NO_STUNINSTANT")).and_then(|c| self.projectiles.get(c)).map(|p| (p.owner, p.uid))
            .and_then(|o| self.towers.iter().find(|x| x.id == o.0).map(|x| (x.cseq, o.1)));
        #[cfg(test)]
        if env_flag!("DBGLOS") {
            eprintln!("DBGLOS rt {} stun from {pos:?} radius {r} hits {:?}", self.round_clock, hit.iter().map(|h| (h.0, h.1, self.towers.iter().find(|x| x.id == h.0).map(|x| (x.pos, x.paragon.is_some())))).collect::<Vec<_>>());
        }
        for (id, frames) in hit {
            self.boss_syncs_drones(id);
            for t in 0..self.towers.len() {
                if self.towers[t].id == id || self.towers[t].sub.as_ref().is_some_and(|s| Game::boss_child(s, id)) {
                    // (HYPOTHESIS: a beast is free in the frame its handler's mutator goes, its model remade before its
                    // own turn: gaps_boss/vortex_beast_050 throws at 1919, 959 frames on.)
                    let pet = self.towers[t].id != id && self.is_beast(t);
                    let tw = &self.towers[t];
                    let counted = bseq.is_some_and(|b| tw.cseq > b) && !(in_turn && tw.stun_counted != now)
                        || shooter.is_some_and(|b| tw.cseq > b.0 && (tw.stun_uid >= b.1 || env_flag!("RRBTD6_NO_STUNINSTANTLATE"))) && tw.stun_counted == now as u64;
                    if !self.ignores_stun(t) {
                        self.towers[t].boss_stun = frames - if counted || pet { 1.0 } else { 0.0 };
                        self.towers[t].boss_stun_fx = fx.to_string();
                        self.towers[t].stun_alone = false;
                    }
                    // (The mutation remakes the tower's behaviours: its plane's PathMovement is a Copy,
                    // which finds its supplier again off its path; recording x_boss_vortex rt 287, the
                    // Ace's plane catching up 1.5 and truncated to 3 places for a frame.)
                    if let Some(a) = self.towers[t].air.as_mut() {
                        a.pm_switch = true;
                    }
                }
            }
        }
    }

    /// HYPOTHESIS P-BOSSDRONESYNC (P-UAVRESYNC for a boss's stun or fireball): the mutator changes Etienne's model, so
    /// DroneSupport.UpdatedModel / Process / SyncMutators (VERIFIED-DECOMP 58.2 @0x18104c640, @0x18104b1f0, @0x18104bbf0) take
    /// his own Range:Etienne off the drones that still have it (recording gaps_boss/blastapopoulos_etienne_l20 rt 2238: the
    /// swarm of 2049, its shots of 2325 live 22 frames, not 27). RRBTD6_NO_BOSSDRONESYNC.
    fn boss_syncs_drones(&mut self, id: u64) {
        if env_flag!("RRBTD6_NO_BOSSDRONESYNC") {
            return;
        }
        for tw in self.towers.iter_mut().filter(|t| t.sub.as_ref().is_some_and(|s| s.parent == id && s.spec.drone.is_some())) {
            if let Some(a) = tw.air.as_mut() {
                a.drone.uav_synced = true;
            }
        }
    }

    /// Removes the projectiles boss actions destroyed.
    /// Projectile.Expire for the shots a DestroyProjectilesInRadius took (P-BOSSDESTROYEXPIRE): each
    /// in turn leaves the list and makes its expire / exhaust children (and sub-towers).
    /// P-BOSSDESTROYTARGET: with `boss`, the boss's own place in the process list (its TimeTrigger): a child made at the shot's
    /// target goes where a target newer than the boss began the frame, as that one hasn't moved yet (P-BOSSDESTROYUNMOVED for
    /// the target). Recording gaps_boss/vortex_sub_050 rt 2100: the Ballistic Missile's blast at (-26.93, -49.84), Black
    /// 2128's spot of 2099. RRBTD6_NO_BOSSDESTROYTARGET.
    /// VERIFIED-DECOMP P-BOSSDESTROYAGED (process list 58.2 @0x181280dc0): a shot in range whose lifespan ends that frame, newer than the boss, hasn't had its Process
    /// yet, so the blast ends it in its turn too, its child between the others' (recording gaps_boss/vortex_rosalia_l20 rt 600:
    /// cluster 2396's Explosion before the PalmBlast's of 2249). RRBTD6_NO_BOSSDESTROYAGED.
    pub(super) fn boss_expire_now(&mut self, uids: Vec<u64>, boss: Option<(u64, u64, [f32; 2], f32)>) {
        let mut aged = Vec::new();
        if let Some((_, born, at, r2)) = boss.filter(|_| !self.boss_aged.is_empty()) {
            let (a, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.boss_aged).into_iter()
                .partition(|e| e.1 > born && !(r2 < (at[0] - e.0.0[0]).powi(2) + (at[1] - e.0.0[1]).powi(2)));
            self.boss_aged = keep;
            aged = a;
        }
        // (In the projectile factory's list order, which its flushes shuffle, as `uids`: rt 1800 of that recording.)
        let mut rank: FastMap<u64, usize> = FastMap::default();
        if !aged.is_empty() {
            rank.extend(self.proj_list.iter().enumerate().map(|(n, u)| (*u, n)));
            aged.sort_by_key(|e| rank.get(&e.0.2.src).copied().unwrap_or(usize::MAX));
        }
        let mut aged = aged.into_iter().map(|e| e.0).peekable();
        for uid in uids {
            let at = rank.get(&uid).copied().unwrap_or(usize::MAX);
            while let Some(e) = aged.next_if(|e| rank.get(&e.2.src).is_some_and(|&r| r < at)) {
                self.spawn_exhausted(vec![e]);
            }
            let Some(k) = self.projectiles.iter().position(|q| q.uid == uid) else { continue };
            let mut pr = self.projectiles.remove(k, End::Expired);
            // VERIFIED-DECOMP P-WIPECRATE: the EmissionOverTime a crate's Collectables come from is a behaviour of the crate (Process 58.2
            // @0x180f2a9f0 reads its entity, OnDestroy @0x180f2a960): nothing more comes once the blast has destroyed that. Recording
            // cov_bosses/cov_boss_vortex_elite_t5 rt 5180: crate 104039's next one was due that frame. RRBTD6_NO_WIPECRATE.
            if !self.over_time.is_empty() && !env_flag!("RRBTD6_NO_WIPECRATE") {
                self.over_time.retain(|_, o| o.of != uid);
            }
            // VERIFIED-DECOMP P-WIPESALVAGE: Projectile.Expire runs Cash.Exhausted (58.2 @0x180fbec90): a pickup not cashed in yet pays its
            // salvage, however it ends. Recording cov_bosses/cov_boss_vortex_elite_t5 rt 5100: the Vortex's timed blast takes two of the
            // Sniper Paragon crate's Collectables, + 400; five at 5180, + 1000. RRBTD6_NO_WIPESALVAGE.
            let salvage = pr.spec.cash.as_ref().filter(|c| c.pickup.is_some()).map_or(0.0, |c| c.salvage);
            if salvage > 0.0 && !env_flag!("RRBTD6_NO_WIPESALVAGE") {
                self.roll_cash(&mut pr);
                self.collect_salvage(&pr, salvage);
            }
            let (mut ex, sub) = self.retire_projectile(&pr);
            let from = boss.filter(|_| !env_flag!("RRBTD6_NO_BOSSDESTROYTARGET"))
                .and_then(|(c, ..)| pr.target.and_then(|id| bloon_idx(&self.bloons, &self.bidx, id)).map(|j| &self.bloons[j]).filter(|b| b.cseq > c && b.prev[0].is_finite()))
                .map(|b| [b.prev[0] + pr.inst_off[0], b.prev[1] + pr.inst_off[1]]);
            // VERIFIED-DECOMP P-WIPECRATEFIRST (P-WIPECRATE's code): nor does a crate that breaks before it has opened throw any. Its Exhausted only sets the
            // EmissionOverTime up, whose first Collectable would come in a Process that never runs. Recording _bosses_vortex/
            // cov_boss_vortex_elite_t5_trial2 rt 1799: crate 32077, 57 of its 90 frames old. RRBTD6_NO_WIPECRATEFIRST.
            if !env_flag!("RRBTD6_NO_WIPECRATEFIRST") {
                ex.retain(|e| e.2.emission.over_time.is_none() || e.2.emission.supply.is_empty());
            }
            if let Some(at) = from {
                for e in ex.iter_mut().filter(|e| e.2.use_target) {
                    e.0 = at;
                }
            }
            self.spawn_exhausted(ex.into_iter().map(|(a, b, c, d, e, f, g, _)| (a, b, c, d, e, f, g)).collect());
            if let Some((spec, pos, parent, _rot, _pt)) = sub {
                self.spawn_sub(spec, pos, parent.0, false);
            }
        }
        self.spawn_exhausted(aged.collect());
    }

    /// AbsorbTowerBuffsAction.PerformAction (VERIFIED-DECOMP 58.2 @0x1813048b0), the Lych's drain: on
    /// every tower within `radius` that isn't suspended, a power or a Beast Handler pet, each
    /// mutator with a time limit, or one in buffsAlwaysRemoved (the Alchemist's brews, Ultraboost,
    /// Absolute Zero), comes off with its sub-towers', but those in ignoredBuffs (the heroes' own). An
    /// Alchemist's ActivateAttacks end (RemoveProcess). Recordings gaps_boss: lych_spike_005 rt 182
    /// (StartOfRoundRateBuff, 91 -> 364 till the next round start), lych_sniper_005 902
    /// (Retaliation, 1 -> 4), lych_boomerang_050 902 (Turbo Charge's +damage), lych_dart_050 1622
    /// (Super Monkey Fan Club, 1 -> 29), lych_alch_050 902 (the Tonic's range and attack).
    fn boss_absorb_buffs(&mut self, i: usize, radius: f32) {
        let pos = self.bloons[i].pos;
        let now = self.sim_elapsed;
        let step = self.steps as u64;
        let hits: Vec<u64> = self
            .towers
            .iter()
            .filter(|x| !x.suspended && !x.sub.as_ref().is_some_and(|s| s.pet) && !self.power_tower_defs.values().any(|&d| d == x.def))
            .filter(|x| (pos[0] - x.pos[0]).powi(2) + (pos[1] - x.pos[1]).powi(2) <= radius * radius)
            .map(|x| x.id)
            .collect();
        for t in 0..self.towers.len() {
            let sub_of = self.towers[t].sub.as_ref().filter(|s| !s.pet).map(|s| s.parent);
            if !hits.contains(&self.towers[t].id) && !sub_of.is_some_and(|p| hits.contains(&p)) {
                continue;
            }
            let def = self.towers[t].def;
            let hero = self.tower_tiers[def].as_ref().is_some_and(|tt| tt.hero.is_some());
            let alch = self.def_kind(def) == "Alchemist";
            let tw = &mut self.towers[t];
            tw.sor_absorbed = now;
            tw.absorbed_step = step;
            // (The heroes' is "TurboHero", ignored.)
            if !hero {
                tw.turbo = None;
            }
            tw.fan = None;
            tw.overclock = None;
            tw.overclock_fx = None;
            tw.overclock_icon = None;
            tw.ultra = (0, 1.0, 1.0);
            // P-DRAINLONGARM: a hero's is Adora's "LongArmOfLight", in ignoredBuffs (recording gaps_boss/lych_adora_l20: her
            // range stays 118 from the use at 1299 to 2200). RRBTD6_NO_DRAINLONGARM.
            if !hero || env_flag!("RRBTD6_NO_DRAINLONGARM") {
                tw.range_up = None;
            }
            // P-DRAINAMMO: nor does the Sniper Paragon keep its Ammo Swap, a mutator with abilityDuration once its delay is over
            // (SniperAmmoSwapBehavior.DoAbility 58.2 @0x18118c460). Recording cov_boss_lych_elite_t5 rt 3570: Shrapnel for 1310, not 1400,
            // from then on; with a Vortex (cov_boss_vortex_elite_t5) it lasts its 12 s. RRBTD6_NO_DRAINAMMO.
            if tw.ammo.as_ref().is_some_and(|(d, _, am)| *d <= 0.0 && am.shots == 0) && !env_flag!("RRBTD6_NO_DRAINAMMO") {
                tw.ammo = None;
            }
            tw.brews.clear();
            if alch {
                tw.temp.clear();
            }
            let id = tw.id;
            self.fan_leaders.retain(|&l| l != id);
        }
    }

    /// Tower `id`'s first Attack was made after the `born` stamp: its Process comes after that
    /// bloon's in the process list.
    pub(super) fn tower_made_after(&self, id: u64, born: u64) -> bool {
        self.towers.iter().any(|t| t.id == id && t.attack_born.values().copied().min().is_some_and(|s| s > born))
    }

    /// A weapon's emission is over: what boss actions destroyed during it goes now.
    pub(super) fn emit_done(&mut self) {
        if std::mem::take(&mut self.emit_busy) && self.boss_game.is_some() && (!self.boss_expire.is_empty() || self.projectiles.iter().any(|p| p.boss_gone)) {
            self.boss_sweep();
        }
    }

    pub(super) fn boss_sweep(&mut self) {
        if !self.boss_expire.is_empty() && !self.in_collide && !self.in_instant && !self.emit_busy {
            let v = std::mem::take(&mut self.boss_expire);
            self.boss_expire_now(v, None);
        }
        if self.projectiles.iter().any(|p| p.boss_gone) {
            self.projectiles.retain(End::Removed, |p| !p.boss_gone);
        }
    }

    /// ReflectProjectilesInRadiusAction.Process (VERIFIED-DECOMP 58.2 @0x181376170), in the boss's
    /// Process: until finalTick < roundTime, each projectile (Factory order) with CanBeReflected
    /// (@0x180fb48b0: canCollideWithBloons, no PowerProjectile or CantBeReflected) within
    /// outerRadius (DistanceSquared <= outer^2; with onlyIfImmune only when no DamageModel of it would
    /// damage the boss: not modelled, false for these bosses) is destroyed inside innerRadius, else
    /// ReflectProjectile (@0x181376630): when ApproximateIfProjectileIsAimingAtBloon (each direction
    /// component beyond +-0.01 points the way of the boss, ApproximateNormalisedDistance @0x181375f10:
    /// 0 within 1), a synced draw r turns its direction by a = ((float)(2r) - 1) x PI / 5 + PI (double
    /// sin / cos, as float), a component then above 0.25 x reflectionDamper unless it has TrackTarget,
    /// and its rotation -= (float)(a / PI) x 180.
    ///
    /// P-REFLECTEXPIRY: a shot made after the boss whose lifespan ends this frame ends in its own
    /// Process, after the boss's, so it still takes its draw (recording gaps_boss/vortex_super_500
    /// rt 1417: one draw with nothing left to show it). RRBTD6_NO_REFLECTEXPIRY.
    /// VERIFIED-DECOMP P-REFLECTSTART: the shots are noted for the Reflect while a Vortex is out, not only once one is on. A
    /// skull's hit comes in the collision pass, PerformAction (58.2 @0x181376120) sets finalTick there, and the same frame's
    /// Process (@0x181376170) reads every shot; one newer than the boss, at the end of its life, has not had its own Process yet
    /// (recording cov_boss_vortex_t3 rt 390: nine draws in the first frame). RRBTD6_NO_REFLECTSTART.
    pub(super) fn boss_reflects(&self) -> bool {
        let Some(bg) = self.boss_game.as_ref() else { return false };
        !bg.reflect.is_empty() || !env_flag!("RRBTD6_NO_REFLECTSTART")
            && bg.current.and_then(|c| bloon_idx(&self.bloons, &self.bidx, c.0)).is_some_and(|k| self.defs[self.bloons[k].kind].base_id.starts_with("Vortex"))
    }

    pub(super) fn reflect_ghost(&mut self, p: &Projectile) {
        if !self.boss_reflects() {
            return;
        }
        let Some(bg) = self.boss_game.as_ref() else { return };
        let Some(id) = bg.current.map(|c| c.0) else { return };
        if p.pierce <= 0.0 || p.frames_left > 0.0 || p.boss_gone || env_flag!("RRBTD6_NO_REFLECTEXPIRY") {
            return;
        }
        let Some(bseq) = bloon_idx(&self.bloons, &self.bidx, id).map(|k| self.bloons[k].cseq) else { return };
        if let (true, Some(d)) = (p.cseq > bseq, Self::reflect_dir(p)) {
            self.reflect_ghosts.push((self.sim_elapsed, p.uid, p.prev, d, p.spec.boss_fx.unwrap_or([true, false, false, false, false])));
        }
    }

    /// VERIFIED-DECOMP P-REFLECTNODIR: every shot has a Direction, a blast or an aura that stands still too: Emission.BaseEmit
    /// (58.2 @0x180f2dd80) stores GetDirection's (@0x180f2e790), which starts from the constant (0, 1). It is read and turned like any other: it takes its draw. Recording cov_bosses/cov_boss_vortex_t3 rt 390:
    /// shots 12397 and 12434, `D 0 1`, two draws. RRBTD6_NO_REFLECTNODIR.
    fn reflect_dir(p: &Projectile) -> Option<[f32; 2]> {
        // P-REFLECTSTILLROT: GetDirection turns that (0, 1) by the tower's rotation, a Sniper's bullet's too. Recording
        // cov_bosses/cov_boss_vortex_elite_t4 rt 1749: Elite Defender's 458616 of the tower at -41.428562, `D -0.6616857 0.7497813`,
        // faces away from the Vortex, no draw. RRBTD6_NO_REFLECTSTILLROT.
        // P-ORPHANROT (`Projectile::orphan`): one with no emitter takes the angle of its spot from (0, 0). Recording
        // cov_bosses/cov_boss_vortex_elite_t5 rt 752: three blasts of the Sniper Paragon's shrapnel at (-77.18, -105.56), rotation -143.827,
        // each reflected as it is made. The undead are made so too and keep it as they walk: all 210 of cov_boss_vortex_elite_t3 and _t5; in
        // the former at rt 1530 one 79.75 from the Vortex faces away, no draw. RRBTD6_NO_ORPHANROT.
        // (A blast its emission gives a direction stands all the same: those three. Its Shrapnel, steered by TrackTargetAfterDelay, moves, though `vel` is 0 and it
        // is back at its spot here: rt 725 to 730, 13729 and 13740 are reflected.)
        // VERIFIED-DECOMP P-REFLECTONCE: ReflectProjectile (58.2 @0x181376630) stores the turned Direction, so the next frame reads that one: a
        // blast that stands draws once, then faces away. Recording cov_bosses/cov_boss_vortex_elite_t5 rt 753: 5 draws, not 8.
        // RRBTD6_NO_REFLECTONCE.
        let turned = p.reflected && !env_flag!("RRBTD6_NO_REFLECTONCE");
        if p.orphan && !turned && (p.dir.is_none() || p.vel == [0.0; 2] && p.pos == p.prev && p.curvy.is_none() && p.spec.slowdown.is_none() && p.spec.adora.is_none() && p.spec.seek.is_none()) && !env_flag!("RRBTD6_NO_ORPHANROT") && !env_flag!("RRBTD6_NO_REFLECTNODIR") {
            let v = game_dir(p.orphan_rot.unwrap_or_else(|| super::spot_rot(p.pos)));
            return Some([v[0], -v[1]]);
        }
        // VERIFIED-DECOMP P-REFLECTAURAROT (GetDirection 58.2 @0x180f2e790, as P-REFLECTSTILLROT): one that isn't instant too. Recording
        // cov_bosses/cov_boss_vortex_elite_t1 rt 1143: the Bloonscrapper's BaseProjectile and SuctionProjectile, `D 0.30558744 0.952164`,
        // face past the Vortex, no draw; (0, 1) took two. RRBTD6_NO_REFLECTAURAROT.
        let still = || p.shot_rot.or(p.still_rot).filter(|_| !env_flag!("RRBTD6_NO_REFLECTSTILLROT")).map(game_dir).map_or([0.0, 1.0], |v| [v[0], -v[1]]);
        p.dir.or_else(|| (!env_flag!("RRBTD6_NO_REFLECTNODIR")).then(still))
    }

    /// A boss's reflecting ring: turns back the projectiles in it (`only`: just these).
    fn boss_reflect(&mut self, j: usize, only: Option<&[u64]>) {
        if env_flag!("RRBTD6_NO_BOSSREFLECT") {
            return;
        }
        let rc = self.round_clock;
        let list: Vec<(usize, i64, f32, f32, f32, bool)> = match self.boss_game.as_ref() {
            Some(bg) if !bg.reflect.is_empty() => bg.reflect.clone(),
            _ => {
                self.reflect_seek.clear();
                self.reflect_ghosts.clear();
                return;
            }
        };
        let bp = self.bloons[j].pos;
        let bseq = self.bloons[j].cseq;
        let now = self.sim_elapsed;
        let seeks = std::mem::take(&mut self.reflect_seek);
        let ghosts: Vec<_> = std::mem::take(&mut self.reflect_ghosts).into_iter().filter(|g| g.0 == now).collect();
        // (In the Factory's order; usize::MAX - n is ghost n.)
        let mut order: Vec<usize> = (0..self.projectiles.len()).filter(|&k| only.is_none_or(|o| o.contains(&self.projectiles[k].uid))).collect();
        if !ghosts.is_empty() {
            let at: FastMap<u64, usize> = self.proj_list.iter().enumerate().map(|(n, u)| (*u, n)).collect();
            order.extend((0..ghosts.len()).map(|n| usize::MAX - n));
            order.sort_by_key(|&k| {
                let uid = if k < self.projectiles.len() { self.projectiles[k].uid } else { ghosts[usize::MAX - k].1 };
                at.get(&uid).copied().unwrap_or(usize::MAX)
            });
        }
        for (_, fin, inner2, outer2, damper, _only_immune) in list {
            if fin < rc {
                continue;
            }
            for &k in &order {
                // (Game frame: y up.)
                let sgn = |v: f32| if v > 0.01 { 1 } else if v >= -0.01 { 0 } else { -1 };
                let near = |pv: f32, bv: f32| if 1.0 <= (pv - bv).abs() { if bv < pv { -1 } else { 1 } } else { 0 };
                let aiming = |d: [f32; 2], at: [f32; 2]| {
                    let (sx, sy) = (sgn(d[0]), sgn(d[1]));
                    let (nx, ny) = (near(at[0], bp[0]), near(-at[1], -bp[1]));
                    (sx == 0 || sx == nx) && (sy == 0 || sy == ny)
                };
                if k >= self.projectiles.len() {
                    let &(_, _, at, d, fx) = &ghosts[usize::MAX - k];
                    let (dx, dy) = (bp[0] - at[0], bp[1] - at[1]);
                    let d2 = dx * dx + dy * dy;
                    if fx[0] && !fx[1] && !fx[2] && d2 <= outer2 && !(d2 < inner2) && aiming(d, at) {
                        self.synced_double();
                    }
                    continue;
                }
                let p = &self.projectiles[k];
                let fx = p.spec.boss_fx.unwrap_or([true, false, false, false, false]);
                if p.boss_gone || !fx[0] || fx[1] || fx[2] {
                    continue;
                }
                // (The process list runs in creation order: a projectile made after the boss moves
                // after its Process, where the clone moved it already in the collision pass; it is
                // seen where it was, and moves along its new direction. Recording x_boss_vortex rt
                // 287: the Ace's ring of rt 286 leaves along the reflected directions.)
                let younger = p.cseq > bseq && !p.fresh;
                let at = if younger { p.prev } else { p.pos };
                let (dx, dy) = (bp[0] - at[0], bp[1] - at[1]);
                let d2 = dx * dx + dy * dy;
                if !(d2 <= outer2) {
                    continue;
                }
                if d2 < inner2 {
                    self.projectiles[k].boss_gone = true;
                    continue;
                }
                let Some(mut d) = Self::reflect_dir(p) else { continue };
                // P-REFLECTSTEER: a shot newer than the boss meets the Reflect before its own Process, so with the direction
                // its TrackTarget hasn't turned yet; that then turns the reflected one to its Target (TrackTarget.Process
                // @0x18101a570, CalculateDirection @0x181019aa0), before or after its move by behaviour order. Recording
                // gaps_boss/vortex_brickell_l20 rt 3546: SeaMineSeeking 3732 flies on at the Vortex 78.6 off, no sign of
                // the turn. RRBTD6_NO_REFLECTSTEER.
                let steer = if younger && !env_flag!("RRBTD6_NO_REFLECTSTEER") { seeks.get(&p.uid).filter(|x| x.0 == now as u64).copied() } else { None };
                if let Some((_, _, d0)) = steer {
                    d = d0;
                }
                // VERIFIED-DECOMP P-REFLECTREBOUND (P-PROCESSORDER): nor has it bounced off the map's edge yet (MapBorderRebound.Process is its own):
                // gaps_boss/vortex_mermonkey_050 rt 1693, ice shard 1140 turns back up at the edge, and is reflected a frame
                // later. RRBTD6_NO_REFLECTREBOUND.
                if let Some((_, _, Some(d0))) = p.pre_rebound.filter(|x| younger && x.0 == now && !env_flag!("RRBTD6_NO_REFLECTREBOUND")) {
                    d = d0;
                }
                // P-REFLECTBLOCKER: nor off a blocker (ProjectileBlockerCollisionRebound.Process, its own too): recording
                // cov_boss_vortex_t3 rt 390, Juggernaut 11329; cov_boss_vortex_elite_t3 rt 1321, the Mermonkey 1-5-0's shard. VERIFIED-DECOMP:
                // that Process (58.2 @0x180ff6fd0) is what sets the shot's Direction (+0xc0), and it is the shot's own behaviour,
                // so it comes at the shot's place in the process list, after an older boss's. RRBTD6_NO_REFLECTBLOCKER.
                if let Some((_, d0)) = p.pre_blocker.filter(|x| younger && x.0 == now && !env_flag!("RRBTD6_NO_REFLECTBLOCKER")) {
                    d = d0;
                }
                #[cfg(test)]
                if env_flag!("DBGREFLECT") {
                    eprintln!("DBGREFLECT rt {} uid {} pid {} at {at:?} dist {} dir {d:?} own {:?} orphan {} {:?} younger {younger} aimed {} made only {}", rc, p.uid, p.spec.pid, d2.sqrt(), p.dir, p.orphan, p.orphan_rot,
                        aiming(d, at), only.is_some());
                }
                if !aiming(d, at) {
                    continue;
                }
                // VERIFIED-DECOMP P-REFLECTWITHIN: ReflectProjectile (58.2 @0x181376630) asks HasBehavior<TrackTarget>, and TrackTargetWithinTime is
                // one (the only class derived from it): the Ninja's seeking shuriken isn't damped. Recording cov_bosses/cov_boss_vortex_t2
                // rt 4554: 50524 goes on at 5 a frame, ours at 3. RRBTD6_NO_REFLECTWITHIN.
                let track = fx[4] || p.spec.seek.as_ref().is_some_and(|s| s.within.is_some()) && !env_flag!("RRBTD6_NO_REFLECTWITHIN");
                let r = self.synced_double();
                let a = (((r + r) as f32 - 1.0) as f64 * std::f64::consts::PI) / 5.0 + std::f64::consts::PI;
                let (sn, cs) = (a.dsin() as f32, a.dcos() as f32);
                let mut x = d[0] * cs - d[1] * sn;
                let mut y = d[1] * cs + d[0] * sn;
                if !track {
                    if 0.25 < x {
                        x *= damper;
                    }
                    if 0.25 < y {
                        y *= damper;
                    }
                }
                let p = &mut self.projectiles[k];
                // VERIFIED-DECOMP P-REFLECTOWNDIR: TrackTargetAfterDelay (not AdoraTrackTarget: gaps_boss/vortex_ace_005) keeps a movementDirection, set in
                // OnEmit; UpdateVelocity (58.2 @0x1810168b0) moves the shot along it and UpdateRotation (@0x1810164c0) writes it back to
                // the Direction. So one whose Process comes after the boss's takes its draw and flies on as it was. Recording
                // cov_bosses/cov_boss_vortex_elite_t5 rt 751: the Sniper Paragon's six shards, five draws, none turned.
                // RRBTD6_NO_REFLECTOWNDIR.
                if younger && p.spec.adora.as_ref().is_some_and(|a| a.after_delay.is_some()) && !env_flag!("RRBTD6_NO_REFLECTOWNDIR") {
                    if p.adora.is_some() {
                        continue;
                    }
                    p.own_dir = Some(d);
                }
                let still = p.dir.is_none();
                p.dir = Some([x, y]);
                p.reflected = true;
                // (P-REFLECTNODIR: nothing moves it.)
                if still {
                    continue;
                }
                // P-REFLECTARRIVE: ArriveAtTarget.Process (VERIFIED-DECOMP 58.2 @0x180face00) never reads the Direction: a
                // lobbed spike flies on along its arc (recording gaps_boss/vortex_spike_050 rt 2764). RRBTD6_NO_REFLECTARRIVE.
                if p.arrive_at.is_some() && !env_flag!("RRBTD6_NO_REFLECTARRIVE") {
                    continue;
                }
                // P-REFLECTSPEED: a shot of a RandomEmission with a random speed keeps it (recording gaps_boss/vortex_desperado_005
                // rt 2782: Shrapnel 10362 goes on at 4.83 a frame, not the model's 5). RRBTD6_NO_REFLECTSPEED.
                let sf = if p.speed_pf > 0.0 { p.speed_pf } else if p.slow.0 > 0.0 && p.spec.slowdown.is_none() && !env_flag!("RRBTD6_NO_REFLECTSPEED") { p.slow.0 } else { p.spec.speed * FRAME_TIME };
                p.vel = [x * sf, -y * sf];
                // VERIFIED-DECOMP P-REFLECTPATHSTRAIGHT: FollowPath.ProcessFrame (58.2 @0x180fe3810) places a Sun Temple's glaive on its path, then its TravelStrait
                // moves it a step along the Direction: the turned one, for a shot newer than the boss. Recording vq5c_Vortex rt 990: glaives
                // 112240, 120355 and four more. RRBTD6_NO_REFLECTPATHSTRAIGHT.
                if let Some(on) = p.path_spot().filter(|_| younger && p.born / 4 != now as u64 && !env_flag!("RRBTD6_NO_REFLECTPATHSTRAIGHT")) {
                    let sf = p.spec.path.as_ref().map_or(0.0, |x| x.straight) * FRAME_TIME;
                    p.pos = [on[0] + x * sf, on[1] - y * sf];
                }
                // (A FollowPath shot keeps the path's step of this frame: recording
                // gaps_boss/vortex_boomerang_050 rt 1263. P-REFLECTPATH, RRBTD6_NO_REFLECTPATH.)
                // (P-REFLECTSTEER: one made this frame has no Process yet: turned, not moved.)
                let made_now = p.born / 4 == now as u64 && !env_flag!("RRBTD6_NO_REFLECTSTEER");
                if younger && !made_now && (p.spec.path.is_none() || env_flag!("RRBTD6_NO_REFLECTPATH")) {
                    p.pos = [at[0] + p.vel[0], at[1] + p.vel[1]];
                    // P-REFLECTBORDER (VERIFIED-DECOMP MapBorderRebound.Process 58.2 @0x180ff2060): lastPosition is where the shot was, not
                    // where the clone's move had put it before the boss turned it: once off the map it doesn't bounce again (recording
                    // gaps_boss/vortex_mermonkey_050 rt 1694: shard 1140 flies on out). RRBTD6_NO_REFLECTBORDER.
                    if p.border_last.is_some() && !env_flag!("RRBTD6_NO_REFLECTBORDER") {
                        p.border_last = Some(if on_map(p.pos, 0.0) { p.pos } else { at });
                    }
                }
                if let (Some((_, q, _)), Some(sk)) = (steer, p.spec.seek.clone()) {
                    let from = if sk.before_travel { at } else { p.pos };
                    let t = [q[0] - from[0], up_from(q[1], from[1])];
                    let mut a = crt_atan2(t[1], t[0]) - crt_atan2(y, x);
                    if a > std::f32::consts::PI {
                        a += -2.0 * std::f32::consts::PI;
                    } else if a < -std::f32::consts::PI {
                        a += 2.0 * std::f32::consts::PI;
                    }
                    let max = if p.turn_pf > 0.0 { p.turn_pf } else { sk.turn_rate * FRAME_TIME };
                    let mut ang = (RAD2DEG * -a).bounded(-max, max);
                    if let Some(w) = sk.within {
                        ang = (ang / w).bounded(-max, max);
                    }
                    if ang.is_finite() {
                        let (sn, cs) = crt_sin_cos(DEG2RAD * -ang);
                        let nd = [cs * x - sn * y, cs * y + sn * x];
                        p.dir = Some(nd);
                        p.vel = [nd[0] * sf, -nd[1] * sf];
                        if sk.before_travel {
                            p.pos = [at[0] + p.vel[0], at[1] + p.vel[1]];
                        }
                    }
                }
                // P-REFLECTPATHROT: only the Direction turns, a FollowPath shot's Rotation, which lays its path
                // (FollowPath.ProcessFrame), stays (recordings gaps_boss/vortex_boomerang_005 rt 1550: 68.688 before
                // and after, it flies on at the bloon; _050 rt 1263, _500 rt 3188 and 3249). RRBTD6_NO_REFLECTPATHROT.
                let keeps = p.spec.path.is_some() && !env_flag!("RRBTD6_NO_REFLECTPATHROT");
                if let Some(g) = p.grot.as_mut().filter(|_| !keeps) {
                    *g -= (a / std::f64::consts::PI) as f32 * 180.0;
                }
                // (The drawn angle turns by the same: real vqd_Vortex, two Juggernaut balls 155.4 and 145 degrees on, while the damped
                // Direction is 4 and 8 degrees off that.)
                if let Some(h) = p.look_h0.as_mut().filter(|_| !keeps) {
                    *h -= a as f32;
                }
                // P-REFLECTTHENBLOCK: the turned shot's own Process comes after the boss's, its move and then its
                // ProjectileBlockerCollisionRebound (58.2 @0x180ff6fd0) with it: off a blocker that move crosses it bounces in the same
                // frame. Recording cov_bosses/cov_boss_vortex_t3 rt 404: Juggernaut 11898, reflected toward (-137.86, -89.14), ends at
                // (-136.58, -87.94), heading (0.870, -0.493). RRBTD6_NO_REFLECTTHENBLOCK.
                if let Some(rb) = p.spec.blocker_rebound.clone().filter(|_| younger && !made_now && !p.spec.ignore_blockers && !env_flag!("RRBTD6_NO_REFLECTTHENBLOCK")) {
                    let z = p.z;
                    if let Some((to, dir)) = self.areas.iter().filter(|a| a.is_blocker && a.height >= z).find_map(|a| blocker_bounce(a, at, p.pos)) {
                        let sf = p.spec.speed * FRAME_TIME;
                        p.pos = to;
                        p.vel = [dir[0] * sf, dir[1] * sf];
                        p.dir = Some([dir[0], -dir[1]]);
                        p.grot = None;
                        p.clear_hits_next |= rb.clear;
                    }
                }
            }
        }
    }

    /// P-REFLECTCONTACT: shots a hit made in the collision pass (CreateProjectileOnContact) are out before the boss's Process,
    /// which reflects them that very frame; the clone makes them after the bloons' moves. Recording
    /// gaps_boss/vortex_rosalia_l20 rt 2444: the five Clusters, two draws; the clone's came a frame late.
    /// RRBTD6_NO_REFLECTCONTACT.
    pub(super) fn boss_reflect_made(&mut self, uids: &[u64]) {
        if uids.is_empty() || env_flag!("RRBTD6_NO_REFLECTCONTACT") || self.boss_game.as_ref().is_none_or(|b| b.reflect.is_empty()) {
            return;
        }
        let Some(id) = self.boss_game.as_ref().and_then(|b| b.current).map(|c| c.0) else { return };
        if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
            self.boss_reflect(j, Some(uids));
        }
        self.boss_sweep();
    }

    pub(super) fn boss_after_move(&mut self, id: u64) {
        if self.boss_game.as_ref().and_then(|b| b.current).is_some_and(|(b, _)| b == id) {
            // (In the boss's behaviour order: the Reflect action before BuffBloonSpeed.)
            if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
                self.boss_reflect(j, None);
            }
            if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
                self.boss_buff_process(j);
            }
            self.diamond_process(id);
        }
    }

    fn boss_buff_process(&mut self, j: usize) {
        let Some((_, r)) = self.boss_speed_buff() else { return };
        let t = self.sim_elapsed as i64;
        if t % 15 != 0 {
            let back = self.bloons[j].speed_mult(&self.defs[self.bloons[j].kind]) < 0.0;
            if !back || t % 5 != 0 {
                return;
            }
        }
        let (bid, bpath, bdist, bpos) = (self.bloons[j].id, self.bloons[j].path, self.bloons[j].dist, self.bloons[j].pos);
        if let Some(bg) = self.boss_game.as_mut() {
            bg.buff_ran = self.sim_elapsed;
        }
        for b in self.bloons.iter_mut().filter(|b| b.id != bid) {
            let Some(k) = b.effects.iter().position(|e| &*e.id == "BossBloonBuffSpeed") else { continue };
            let off = if b.path == bpath {
                !(b.dist < bdist - r)
            } else {
                let (dx, dy) = (b.pos[0] - bpos[0], b.pos[1] - bpos[1]);
                !(r * r < dx * dx + dy * dy)
            };
            if off {
                b.effects.remove(k);
            }
        }
    }

    pub(super) fn boss_anim(&self, id: u64) -> Option<i64> {
        let (bid, at) = self.boss_game.as_ref()?.current?;
        (bid == id).then(|| self.round_clock - at)
    }

}

impl Game {
    /// BossBloonManager.BloonLeaked (VERIFIED-DECOMP @0x181289a20): when the current boss leaks, the
    /// game is lost (sim +0x1e3 set) and Simulation.SetHealth(0). Switch RRBTD6_NO_BOSSLEAK.
    pub(super) fn boss_leaked(&mut self, id: u64) {
        if env_flag!("RRBTD6_NO_BOSSLEAK") {
            return;
        }
        if self.boss_game.as_ref().and_then(|b| b.current).is_some_and(|c| c.0 == id) {
            self.lives = 0.0;
        }
    }
}

impl Game {
    /// GenerateArmourAction.AddArmour (VERIFIED-DECOMP 58.2 @0x181368bd0): a layer with the model's
    /// id, tags and (int)amount as both its armour and max; Bloon.AddArmourLayer (@0x1812ee7a0)
    /// scales those by max(coopMultiplier, 1) x armourMultiplier (when > 0; `boss_layer_amount`; 1 in
    /// single player without an event's own: x_boss_dreadbloon breaks at 3750) and keeps them at least 1;
    /// then the model's slowMutator (id "Armour:WeightIncrease", speedMultiplier, no end; recording BM
    /// lines) goes on the boss. Switch RRBTD6_NO_BOSSARMOUR.
    fn boss_add_armour(&mut self, i: usize, ai: usize, a: &serde_json::Value) {
        if env_flag!("RRBTD6_NO_BOSSARMOUR") {
            return;
        }
        let amount = self.boss_layer_amount(a["amount"].as_f64().unwrap_or(0.0) as f32 as i32);
        let tags: Vec<String> = a["tags"].as_array().map(|v| v.iter().filter_map(|t| t.as_str().map(String::from)).collect()).unwrap_or_default();
        let mult = a["speedMultiplier"].as_f64().unwrap_or(1.0) as f32;
        let Some(bg) = self.boss_game.as_mut() else { return };
        let props = a["properties"].as_u64().unwrap_or(0) as u32;
        bg.armour.push(ArmourLayer { model: ai, tags, hp: amount, max: amount, props });
        self.boss_armour_slow(i, mult);
    }

    /// GenerateArmourActionModel.slowMutator on the boss.
    fn boss_armour_slow(&mut self, i: usize, mult: f32) {
        let now = self.sim_elapsed;
        self.effect_seq += 1;
        let seq = self.effect_seq;
        let b = &mut self.bloons[i];
        b.effects.retain(|e| &*e.id != "Armour:WeightIncrease");
        boss_effect(&mut b.effects, Effect { mutr: 0, orig: 0, model: 0, glue: 0, src: 0, overlay: Default::default(), seq, kind: EffectKind::Slow { mult, glue: 0, bonus: 0.0, tm: None }, id: "Armour:WeightIncrease".into(), frames_left: f32::INFINITY, total: f32::INFINITY, added: now, layers: u32::MAX, owner: 0, distribute: (false, false), keep: true });
    }

    /// GenerateShieldAction.AddArmour (VERIFIED-DECOMP 58.2 @0x181369040): a layer with the model's
    /// id, tags and (int)amount (amountOverride / percentOverride unset), properties 0, through
    /// LychBossSuperScript.Process (VERIFIED-DISASM 58.2 @0x1813565c0): delta = now -
    /// lastProcessElapsed; for drain, regrow and tombstone in turn the duration, while above 0,
    /// loses delta, then with pauseCount < 1, enabled, not etherealActive (and for the tombstone
    /// not rushEnabled), Bloon.get_IsInvulnerable (vtable 0x778) false and the duration < 1 its
    /// Trigger*Ability runs. TriggerDrainAbility (@0x181356d20): duration += (int)(drainInterval x
    /// 60), the drain actions, regrowEnabled, regrowDuration at least (int)(regrowDrainInterval x
    /// 60). TriggerRegrowAbility (@0x181356ee0) / TriggerTombstoneAbility (@0x181357020): duration
    /// += (int)(interval x 60) (literal -60.0 @0x1843f02a4, subtracted), then the actions; the
    /// tombstone's first IncreaseTier-s every Tombstone-tagged bloon's TombstoneSpawner (not
    /// ported). Actions run in the boss's behaviour order (Attatched @0x181354650 gathers them).
    /// Recording lych_dart_500: the first drain at rt 182 (invulnerable to 181) leaves regrow at
    /// 180 - 1, heals at 361 + 540k, the next drain at 902; tombstones at 601 + 1080k.
    /// The ethereal phases (Damage / ProcessEthereal) aren't ported. P-LYCH, RRBTD6_NO_LYCH.
    fn boss_lych_process(&mut self, i: usize) {
        let rc = self.round_clock;
        let Some(bg) = self.boss_game.as_mut() else { return };
        if !bg.lych.on || env_flag!("RRBTD6_NO_LYCH") {
            return;
        }
        let Some(m) = bg.tier.as_ref().and_then(|t| t.first("LychBossSuperScriptModel")).cloned() else { return };
        let iv = |k: &str| (m[k].as_f64().unwrap_or(0.0) as f32 * -60.0) as i32;
        let delta = (rc - bg.lych.last) as i32;
        bg.lych.last = rc;
        for which in 0..3 {
            let Some(bg) = self.boss_game.as_mut() else { return };
            let l = &mut bg.lych;
            let t = match which { 0 => &mut l.drain, 1 => &mut l.regrow, _ => &mut l.tomb };
            if t.0 > 0 {
                t.0 -= delta;
            }
            // (P-HEARTSTOP: a GrowBlock on it pauses the heal.)
            if t.1 >= 1 || !t.2 || l.ethereal || (which == 1 && (super::heartstopped(&self.bloons[i])
                || self.bloons[i].effects.iter().any(|e| &*e.id == "GrowBlock") && !env_flag!("RRBTD6_NO_LYCHGROWBLOCK"))) {
                continue;
            }
            let due = t.0 < 1;
            if self.boss_is_invulnerable(&self.bloons[i]) || !due {
                continue;
            }
            let (interval, ids) = match which { 0 => ("drainInterval", "drainActionIds"), 1 => ("regrowInterval", "regrowActionIds"), _ => ("tombstoneInterval", "tombstoneActionIds") };
            let l = &mut self.boss_game.as_mut().unwrap().lych;
            let t = match which { 0 => &mut l.drain, 1 => &mut l.regrow, _ => &mut l.tomb };
            t.0 -= iv(interval);
            let ids: Vec<String> = m[ids].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
            if which == 2 {
                self.boss_tomb_increase_tier();
            }
            self.boss_lych_actions(i, &ids);
            if which == 0 {
                let l = &mut self.boss_game.as_mut().unwrap().lych;
                l.regrow.2 = true;
                let r = (m["regrowDrainInterval"].as_f64().unwrap_or(0.0) as f32 * 60.0) as i32;
                if l.regrow.0 < r {
                    l.regrow.0 = r;
                }
            }
        }
        // ProcessEthereal (VERIFIED-DECOMP 58.2 @0x1813560c0), while etherealActive: before an exit
        // is due, every bloon whose BloonModel.baseId is "MiniLych" adds its health and maxHealth;
        // etherealMaxArmour = max(itself, the maxHealth sum); with it below 1 the state ends
        // (ExitEtherealState) once 301 frames have passed since enterEtherealAt; else with the
        // health sum below 1 exitEtherealAt = now; else the boss gets an armour layer of the sum
        // (ClearArmour + AddArmourLayer; not ported: the boss is invulnerable meanwhile). With an
        // exit due, more than 60 frames on, ExitEtherealState and exitEtherealAt = -1. Then
        // (Process) the InvulnerableMutator is on exactly while etherealActive (invulnerableOverride
        // isn't set by anything here).
        let Some(bg) = self.boss_game.as_ref() else { return };
        if bg.lych.ethereal {
            if bg.lych.exit_at < 1 {
                let (mut hp, mut max) = (0i32, 0i32);
                for b in &self.bloons {
                    if self.defs[b.kind].base_id == "MiniLych" {
                        hp += b.hp;
                        max += self.defs[b.kind].max_health;
                    }
                }
                // P-LYCHLEAKEXIT: a MiniLych that leaks this frame does so in its own process, after
                // the boss's (made earlier), so its health still counts now and exitEtherealAt is the
                // next frame (recordings gaps_boss/lych_{bomb_005,gwen_l20,tack_005}: the last one
                // leaks, the phase ends 63 frames after it was last seen; popped ones 62).
                // RRBTD6_NO_LYCHLEAKEXIT.
                if !env_flag!("RRBTD6_NO_LYCHLEAKEXIT") {
                    let now = self.sim_elapsed;
                    for (_, b) in self.leaked_snap.iter().filter(|x| x.0 == now) {
                        if self.defs[b.kind].base_id == "MiniLych" {
                            hp += b.hp.max(1);
                        }
                    }
                }
                if bg.lych.late.0 == self.sim_elapsed {
                    hp += bg.lych.late.1;
                }
                let l = &mut self.boss_game.as_mut().unwrap().lych;
                if l.max_armour < max {
                    l.max_armour = max;
                }
                if l.max_armour < 1 {
                    if rc - l.enter_at >= 301 {
                        self.boss_lych_exit_ethereal(i);
                    }
                } else if hp < 1 {
                    l.exit_at = rc;
                }
            } else if rc - bg.lych.exit_at > 60 {
                self.boss_lych_exit_ethereal(i);
                self.boss_game.as_mut().unwrap().lych.exit_at = -1;
            }
        }
        // (`invulnerable` also stands for SpawnDeathAnim's IsInvulnerable, a separate flag in the
        // game: left alone in the death animation.)
        let bg = self.boss_game.as_mut().unwrap();
        if bg.death_end == 0 {
            bg.invulnerable = bg.lych.ethereal;
        }
    }

    /// EnterEtherealState (VERIFIED-DECOMP 58.2 @0x1813551b0), outside the Simulation's
    /// ignore-next-trigger case: the boss's "IceParagon" mutators go, etherealActive, the
    /// etherealEnterActionIds run (the speed cut, RemoveAllMutators, the MiniLych souls),
    /// SetInvulnerable(true), etherealMaxArmour -1, enterEtherealAt = now. P-LYCH, RRBTD6_NO_LYCH.
    fn boss_lych_enter_ethereal(&mut self, i: usize) {
        let Some(bg) = self.boss_game.as_mut() else { return };
        if !bg.lych.on {
            return;
        }
        bg.lych.ethereal = true;
        let ids = bg.tier.as_ref().and_then(|t| t.first("LychBossSuperScriptModel")).map(|m| m["etherealEnterActionIds"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect::<Vec<_>>()).unwrap_or_default();
        self.bloons[i].effects.retain(|e| !e.id.starts_with("IceParagon"));
        self.boss_lych_actions(i, &ids);
        let rc = self.round_clock;
        let bg = self.boss_game.as_mut().unwrap();
        bg.invulnerable = true;
        bg.lych.max_armour = -1;
        bg.lych.enter_at = rc;
    }

    /// ExitEtherealState (VERIFIED-DECOMP 58.2 @0x1813554d0): etherealActive off, the
    /// etherealExitActionIds, then each of the drain / regrow / tombstone durations set to (int)(its
    /// *EtherealExitInterval x 60) when that isn't negative (recording x_boss_lych_long: a
    /// tombstone 88 frames before the heal after the exit: the drain at +30 lifts regrow to 180).
    fn boss_lych_exit_ethereal(&mut self, i: usize) {
        let Some(bg) = self.boss_game.as_mut() else { return };
        bg.lych.ethereal = false;
        let Some(m) = bg.tier.as_ref().and_then(|t| t.first("LychBossSuperScriptModel")).cloned() else { return };
        let ids: Vec<String> = m["etherealExitActionIds"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
        self.boss_lych_actions(i, &ids);
        let l = &mut self.boss_game.as_mut().unwrap().lych;
        for (key, t) in [("drainEtherealExitInterval", &mut l.drain), ("regrowEtherealExitInterval", &mut l.regrow), ("tombstoneEtherealExitInterval", &mut l.tomb)] {
            let v = m[key].as_f64().unwrap_or(-1.0) as f32;
            if 0.0 <= v {
                t.0 = (v * 60.0) as i32;
            }
        }
    }

    /// The actions a LychBossSuperScript list runs: each action model whose actionId is in the
    /// list, in the boss's behaviour order (Attatched @0x181354650).
    fn boss_lych_actions(&mut self, i: usize, ids: &[String]) {
        let Some(tier) = self.boss_game.as_ref().and_then(|b| b.tier.clone()) else { return };
        for (ai, a) in tier.behaviors.iter().enumerate() {
            if a["actionId"].as_str().is_some_and(|id| ids.iter().any(|x| x == id)) {
                self.boss_action(i, ai, a);
            }
        }
    }

    /// LychTombstoneSpawnAction.Process (VERIFIED-DECOMP 58.2 @0x1813125e0): each spawn time <= now
    /// goes and SpawnBloon (@0x1813126d0) runs at the boss's distance: a copy of childModel whose
    /// maxHealth is tombstoneHealth (UpdateTombstoneHealth @0x181312a60: once, (int) the first
    /// boss's LychBossSuperScriptModel.tombstoneHealthOverride), on the boss's path at distance +
    /// spawnDistAhead (spawnTrackMax 0 here: no random spot), lowestLayerNumber 0, the boss's
    /// +0x178 / +0x17c (recording lych_dart_500 rt 601: Tombstone1 at 189.00008, 50 behind,
    /// health 1120). STAND-IN: the clone keeps the health, not a per-bloon maxHealth. P-LYCH,
    /// RRBTD6_NO_LYCH.
    fn boss_lych_tomb_spawns(&mut self, j: usize) {
        let rc = self.round_clock;
        let Some(bg) = self.boss_game.as_ref() else { return };
        if bg.lych.tomb_spawns.is_empty() {
            return;
        }
        let tier = bg.tier.clone();
        let (bdist, bpath, bround) = (self.bloons[j].dist, self.bloons[j].path, self.bloons[j].spawn_round);
        let mut k = 0;
        loop {
            let Some(bg) = self.boss_game.as_mut() else { break };
            if k >= bg.lych.tomb_spawns.len() {
                break;
            }
            if bg.lych.tomb_spawns[k].0 > rc {
                k += 1;
                continue;
            }
            let (_, ai) = bg.lych.tomb_spawns.remove(k);
            if bg.lych.tomb_health < 0 {
                bg.lych.tomb_health = tier.as_ref().and_then(|t| t.first("LychBossSuperScriptModel")).map_or(0.0, |m| m["tombstoneHealthOverride"].as_f64().unwrap_or(0.0) as f32) as i32;
            }
            let health = bg.lych.tomb_health;
            let Some(a) = tier.as_ref().and_then(|t| t.behaviors.get(ai)).cloned() else { continue };
            let Some(&kind) = a["bloonType"].as_str().and_then(|n| self.by_name.get(n)) else { continue };
            let dist = bdist + a["spawnDistAhead"].as_f64().unwrap_or(0.0) as f32;
            let kind = self.minion_kind(kind);
            let id = if env_flag!("RRBTD6_NO_BOSSSPAWNUNHELD") { self.spawn_on(kind, dist, bpath) } else { self.spawn_boss_child(kind, dist, bpath, self.bloons.get(j).map(|b| b.cseq)) };
            if let Some(b) = bloon_idx(&self.bloons, &self.bidx, id).map(|n| &mut self.bloons[n]) {
                b.hp = health;
                b.lowest = 0;
                b.spawn_round = bround;
                // INFERRED (recording lych_ace_500 rt 602: Ace shot 10709, 5.9 from Tombstone1 10728
                // at the frame's start, passes without a hit; the first hit at 616): made in the
                // boss's Process by SetPath, it isn't in the CollisionGrid until its own first
                // Bloon.Move, as a Spawner emission (`unplaced`). RRBTD6_NO_LYCHTOMBUNPLACED.
                if !env_flag!("RRBTD6_NO_LYCHTOMBUNPLACED") {
                    b.unplaced = true;
                }
            }
            self.mark_always_rec(id);
            if let Some(name) = a["bloonType"].as_str() {
                self.boss_tomb_attach(id, name, kind);
            }
        }
    }

    /// The new tombstone's behaviours: TombstoneSpawner.Initialise (VERIFIED-DECOMP 58.2
    /// @0x181363bb0): spawnInterval = (int)(spawnInitialInterval x 60), lastProcessElapsed = now,
    /// enabled, tombstoneTier 0. SpawnTombstoneBloonsAction.Attatched / GetBossTier (VERIFIED-DECOMP
    /// 58.2 @0x181331480 / @0x1813315f0): speedMod 1 and no overrides, unless a bloon whose model
    /// isBoss has a LychBossSuperScript: its model's TombstoneSpawnHealthOverrides (MoveNext 58.2
    /// @0x1814e62c0: UndeadMoab / UndeadBfb / UndeadZomg -> tombstoneMoab / Bfb / ZomgHealthOverride)
    /// and tombstoneSpawnSpeedModifier. Recording lych_ice_500: Tombstone1 575 made at rt 601,
    /// UndeadMoab 628 at 782 (3 s + the next frame), health 100, 0.7333 a frame (20 + 20 x 1.0, x 1.1).
    /// P-LYCHTOMBSPAWNER, RRBTD6_NO_LYCHTOMBSPAWNER.
    fn boss_tomb_attach(&mut self, id: u64, name: &str, kind: usize) {
        if env_flag!("RRBTD6_NO_LYCHTOMBSPAWNER") {
            return;
        }
        let rc = self.round_clock;
        let Some(bg) = self.boss_game.as_mut() else { return };
        let Some(m) = bg.minions.get(name).cloned() else { return };
        // IncreasePierceConsumptionModel (P-LYCHTOMBPIERCE): only with no damageTypes (all exported
        // ones); a typed one would compare the projectile's damage type.
        if !env_flag!("RRBTD6_NO_LYCHTOMBPIERCE") {
            if let Some(ip) = m.behaviors.iter().find(|b| b["type"] == "IncreasePierceConsumptionModel") {
                if ip["damageTypes"].as_array().is_none_or(|t| t.is_empty()) && !bg.pierce_add.iter().any(|e| e.0 == kind) {
                    bg.pierce_add.push((kind, ip["addition"].as_f64().unwrap_or(0.0) as f32));
                }
            }
        }
        let sp = m.behaviors.iter().find(|b| b["type"] == "TombstoneSpawnerModel");
        // TimeTrigger.Initialise (as the boss's, `boss_round_start`): lastActivatedAt = now, or
        // (int)(interval x -60) with triggerImmediately.
        let timers: Vec<(usize, i64)> = m.behaviors.iter().enumerate().filter(|(_, b)| b["type"] == "TimeTriggerModel").map(|(k, b)| (k, if b["triggerImmediately"] == true { (b["interval"].as_f64().unwrap_or(0.0) as f32 * -60.0) as i32 as i64 } else { rc })).collect();
        if sp.is_none() && timers.is_empty() {
            return;
        }
        let lych = bg.tier.as_ref().and_then(|t| t.first("LychBossSuperScriptModel")).cloned();
        let lf = |k: &str| lych.as_ref().map_or(0.0, |l| l[k].as_f64().unwrap_or(0.0) as f32);
        let overrides = if lych.is_some() { vec![("UndeadMoab".to_string(), lf("tombstoneMoabHealthOverride")), ("UndeadBfb".to_string(), lf("tombstoneBfbHealthOverride")), ("UndeadZomg".to_string(), lf("tombstoneZomgHealthOverride"))] } else { Vec::new() };
        bg.tombs.push(Tomb {
            id,
            model: name.to_string(),
            interval: sp.map_or(0, |sp| (sp["spawnInitialInterval"].as_f64().unwrap_or(0.0) as f32 * 60.0) as i32),
            enabled: sp.is_some(),
            tier: 0,
            last: rc,
            spawns: Vec::new(),
            child: Vec::new(),
            overrides,
            speed_mod: if lych.is_some() { lf("tombstoneSpawnSpeedModifier") } else { 1.0 },
            destroy_at: 0,
            timers,
        });
    }

    /// The tombstones' Process, each in creation order, their behaviours in model order:
    /// TombstoneSpawner.Process (VERIFIED-DISASM 58.2 @0x181363ca0): spawnInterval, while above 0,
    /// loses the frames since lastProcessElapsed; enabled and at most 0, TriggerSpawn (@0x181363e50):
    /// spawnInterval += (int)(spawnInterval x 60) (literal -60.0 @0x1843f02a4, subtracted), then
    /// the spawnActionIds actions (Attatched @0x1813634a0 gathers them in behaviour order).
    /// SpawnTombstoneBloonsAction.Process (VERIFIED-DECOMP 58.2 @0x181331ea0): each spawn time <=
    /// now goes and SpawnBloon runs at the tombstone's distance. DestroySelfAction.Process
    /// (VERIFIED-DECOMP 58.2 @0x18130e8d0): destroyAt >= 1 and now >= destroyAt: the tombstone is
    /// destroyed (no pop). P-LYCHTOMBSPAWNER, RRBTD6_NO_LYCHTOMBSPAWNER.
    pub(super) fn boss_tomb_process(&mut self) {
        let rc = self.round_clock;
        let Some(bg) = self.boss_game.as_ref() else { return };
        if bg.tombs.is_empty() {
            return;
        }
        let minions = bg.minions.clone();
        let in_turn = self.boss_in_turn && !env_flag!("RRBTD6_NO_MINILYCHTURN");
        let mut k = 0;
        while let Some(t) = self.boss_game.as_ref().and_then(|b| b.tombs.get(k)).cloned() {
            if bloon_idx(&self.bloons, &self.bidx, t.id).is_none() {
                self.boss_game.as_mut().unwrap().tombs.remove(k);
                continue;
            }
            // P-MINILYCHTURN: a MiniLych's TimeTrigger and SpawnTombstoneBloonsAction are its own
            // behaviours, after its own Bloon.Process: when the boss's run in an attack's turn
            // (P-BOSSINTURN) and it hasn't moved yet, they wait for the end of the moves (recordings
            // gaps_boss/lych_beast_005 rt 2393, lych_corvus_l20 rt 2405: UndeadMoab at 301.899, where
            // the MiniLych is after its move, the clone's at 301.587). RRBTD6_NO_MINILYCHTURN.
            if in_turn && !self.moved_early.contains(&t.id) && bloon_idx(&self.bloons, &self.bidx, t.id).is_some_and(|j| self.defs[self.bloons[j].kind].base_id == "MiniLych") {
                k += 1;
                continue;
            }
            let Some(m) = minions.get(&t.model) else {
                k += 1;
                continue;
            };
            // (TombstoneSpawner.Process / TimeTrigger.Process in their places among the behaviours.)
            for (ai, a) in m.behaviors.iter().enumerate() {
                match a["type"].as_str().unwrap_or("") {
                    "TombstoneSpawnerModel" => {
                        let tb = &mut self.boss_game.as_mut().unwrap().tombs[k];
                        let delta = (rc - tb.last) as i32;
                        tb.last = rc;
                        if tb.interval > 0 {
                            tb.interval -= delta;
                        }
                        if tb.enabled && tb.interval <= 0 {
                            tb.interval -= (a["spawnInterval"].as_f64().unwrap_or(0.0) as f32 * -60.0) as i32;
                            let ids: Vec<String> = a["spawnActionIds"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
                            self.boss_tomb_actions(k, &m.behaviors, &ids);
                        }
                    }
                    // TimeTrigger.Process (VERIFIED-DECOMP 58.2 @0x1813783a0, as the boss's): with the
                    // bloon not invulnerable, when lastActivatedAt - (int)(interval x -60) <= now its
                    // actions run and lastActivatedAt = now (recording x_boss_lych_long: MiniLych1 23262
                    // made at rt 1610 spawns UndeadMoab 31201 at 2151 on itself).
                    "TimeTriggerModel" => {
                        let Some(j) = bloon_idx(&self.bloons, &self.bidx, t.id) else { break };
                        if self.boss_is_invulnerable(&self.bloons[j]) {
                            continue;
                        }
                        let tb = &mut self.boss_game.as_mut().unwrap().tombs[k];
                        let Some(e) = tb.timers.iter_mut().find(|e| e.0 == ai) else { continue };
                        if e.1 - (a["interval"].as_f64().unwrap_or(0.0) as f32 * -60.0) as i32 as i64 <= rc {
                            e.1 = rc;
                            let ids = crate::boss_logic::action_ids(a);
                            self.boss_tomb_actions(k, &m.behaviors, &ids);
                        }
                    }
                    _ => {}
                }
            }
            let mut gone = false;
            for (ai, a) in m.behaviors.iter().enumerate() {
                match a["type"].as_str().unwrap_or("") {
                    "SpawnTombstoneBloonsActionModel" => loop {
                        let tb = &mut self.boss_game.as_mut().unwrap().tombs[k];
                        let Some(n) = tb.spawns.iter().position(|e| e.1 == ai && e.0 <= rc) else { break };
                        tb.spawns.remove(n);
                        self.boss_tomb_spawn(k, ai, a);
                    },
                    "DestroySelfActionModel" => {
                        let at = self.boss_game.as_ref().unwrap().tombs[k].destroy_at;
                        if at >= 1 && rc >= at {
                            if let Some(j) = bloon_idx(&self.bloons, &self.bidx, t.id) {
                                // VERIFIED-DECOMP P-SELFDESTROYLATE (DestroySelfAction 58.2 @0x18130e840 sets destroyAt, its Process destroys; Simulation.Simulate
                                // @0x180bf99d0 runs the process list in creation order): the minion goes in its own turn, so what was made before it has had
                                // this frame's turn with it still there. Recording ctl_lych_sell rt 1857: Tombstone1 41893 goes, its seven older seekers
                                // (41344 to 41827) still turn for it that frame, the newer 42220 doesn't. RRBTD6_NO_SELFDESTROYLATE.
                                if !env_flag!("RRBTD6_NO_SELFDESTROYLATE") {
                                    let b = self.bloons[j].clone();
                                    self.destroyed_late.insert(b.id, (b.pos, b.cseq));
                                    self.destroyed_late_snap.push((b.cseq, b));
                                }
                                self.remove_bloon(j);
                            }
                            self.boss_game.as_mut().unwrap().tombs.remove(k);
                            gone = true;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if !gone {
                k += 1;
            }
        }
    }

    /// A tombstone's action list run (TombstoneSpawner's spawn / rush actions), in behaviour order:
    /// SpawnTombstoneBloonsAction.PerformAction (VERIFIED-DECOMP 58.2 @0x181331ca0): childModel =
    /// GetBloon(bloonTypePerTombstoneTier[Math.Min(count - 1, tombstoneTier)]), then for i below
    /// spawnCount a spawn time now - (int)(i x spawnOverTime x -60) + 1. DestroySelfAction.PerformAction
    /// (VERIFIED-DECOMP 58.2 @0x18130e840): destroyAt = now - (int)(destroyDelay x -60) (0.65: 38
    /// frames), or at once with no delay. CreateEffectAction: display only.
    fn boss_tomb_actions(&mut self, k: usize, behaviors: &[serde_json::Value], ids: &[String]) {
        let rc = self.round_clock;
        for (ai, a) in behaviors.iter().enumerate() {
            if !a["actionId"].as_str().is_some_and(|id| ids.iter().any(|x| x == id)) {
                continue;
            }
            let Some(tb) = self.boss_game.as_mut().and_then(|b| b.tombs.get_mut(k)) else { return };
            match a["type"].as_str().unwrap_or("") {
                "SpawnTombstoneBloonsActionModel" => {
                    let types: Vec<&str> = a["bloonTypePerTombstoneTier"].as_array().into_iter().flatten().filter_map(|v| v.as_str()).collect();
                    let n = (types.len() as i32 - 1).min(tb.tier);
                    if n < 0 {
                        continue;
                    }
                    let name = types[n as usize].to_string();
                    match tb.child.iter_mut().find(|e| e.0 == ai) {
                        Some(e) => e.1 = name,
                        None => tb.child.push((ai, name)),
                    }
                    let over = a["spawnOverTime"].as_f64().unwrap_or(0.0) as f32;
                    for i in 0..a["spawnCount"].as_i64().unwrap_or(0) {
                        tb.spawns.push((rc - ((i as f32 * over * -60.0) as i32) as i64 + 1, ai));
                    }
                }
                "DestroySelfActionModel" => {
                    let delay = a["destroyDelay"].as_f64().unwrap_or(0.0) as f32;
                    if delay <= 0.0 {
                        let id = tb.id;
                        if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
                            self.remove_bloon(j);
                        }
                    } else {
                        tb.destroy_at = rc - (delay * -60.0) as i32 as i64;
                    }
                }
                "CreateEffectActionModel" => {
                    let id = tb.id;
                    if let (Some(fx), Some(j)) = (a["effect"].as_str().filter(|s| !s.is_empty()), bloon_idx(&self.bloons, &self.bidx, id)) {
                        self.hit_fx.push((self.bloons[j].pos, 20.0, fx.to_string(), a["scale"].as_f64().unwrap_or(1.0) as f32));
                    }
                }
                _ => {}
            }
        }
    }

    /// EffectOnPop.PreDegrade (VERIFIED-DECOMP 58.2 @0x18132af80) of a boss's minion: a popped tombstone's TombstoneExpireFx.
    pub(super) fn boss_minion_pop_fx(&mut self, kind: usize, at: [f32; 2]) {
        let Some(bg) = self.boss_game.as_ref() else { return };
        let Some(m) = bg.minions.get(&self.names[kind]) else { return };
        let fxs: Vec<_> = m.behaviors.iter().filter(|b| b["type"] == "CreateEffectOnPopModel").map(|b| &b["effectModel"])
            .filter_map(|e| Some((at, 20.0, e["assetId"].as_str().filter(|s| !s.is_empty())?.to_string(), e["scale"].as_f64().unwrap_or(1.0) as f32))).collect();
        self.hit_fx.extend(fxs);
    }

    /// IncreasePierceConsumption.PreCollision's end (VERIFIED-DECOMP 58.2 @0x181353e30): its fullDepletionEffectModel on the bloon for each
    /// shot it leaves 1 pierce (the tombstones' dust, one per shot spent on them).
    pub(super) fn boss_pierce_spent_fx(&mut self, i: usize) {
        let Some(m) = self.boss_game.as_ref().and_then(|b| b.minions.get(&self.names[self.bloons[i].kind])) else { return };
        let Some(e) = m.behaviors.iter().find(|b| b["type"] == "IncreasePierceConsumptionModel").map(|b| &b["fullDepletionEffectModel"]) else { return };
        let Some(fx) = e["assetId"].as_str().filter(|s| !s.is_empty()) else { return };
        self.hit_fx.push((self.bloons[i].pos, 20.0, fx.to_string(), e["scale"].as_f64().unwrap_or(1.0) as f32));
    }

    /// SpawnTombstoneBloonsAction.SpawnBloon (VERIFIED-DECOMP 58.2 @0x181331f90): a copy of
    /// childModel, maxHealth (int) its healthOverrides entry by baseId when above 0, speed = speed
    /// x speedMod + speed; on the tombstone's path at its distance + spawnDistAhead by Bloon.SetPath
    /// (spawnTrackMax is 0 in every exported model: no random spot), the tombstone's +0x178 /
    /// +0x17c, lowestLayerNumber 0; no curves: no animator. The health override is the spawned
    /// bloon's health, and its model's maxHealth in `boss_model_max`. INFERRED (as the tombstone itself): not in the
    /// CollisionGrid before its first Bloon.Move (`unplaced`).
    fn boss_tomb_spawn(&mut self, k: usize, ai: usize, a: &serde_json::Value) {
        let Some(tb) = self.boss_game.as_ref().and_then(|b| b.tombs.get(k)).cloned() else { return };
        let Some(j) = bloon_idx(&self.bloons, &self.bidx, tb.id) else { return };
        let (dist, path, round) = (self.bloons[j].dist, self.bloons[j].path, self.bloons[j].spawn_round);
        let Some(name) = tb.child.iter().find(|e| e.0 == ai).map(|e| e.1.clone()) else { return };
        let Some(&kind) = self.by_name.get(&name) else { return };
        let dist = dist + a["spawnDistAhead"].as_f64().unwrap_or(0.0) as f32;
        let kind = self.minion_kind(kind);
        let id = if env_flag!("RRBTD6_NO_BOSSSPAWNUNHELD") { self.spawn_on(kind, dist, path) } else { self.spawn_boss_child(kind, dist, path, self.bloons.get(j).map(|b| b.cseq)) };
        let base = self.defs[kind].base_id.clone();
        let health = tb.overrides.iter().find(|e| e.0 == base).map(|e| e.1).filter(|v| *v > 0.0);
        let speed = self.defs[kind].speed;
        if let Some(b) = bloon_idx(&self.bloons, &self.bidx, id).map(|n| &mut self.bloons[n]) {
            if let Some(h) = health {
                b.hp = h as i32;
            }
            b.speed_set = Some(speed * tb.speed_mod + speed);
            b.lowest = 0;
            b.spawn_round = round;
            if !env_flag!("RRBTD6_NO_LYCHTOMBUNPLACED") {
                b.unplaced = true;
            }
        }
        self.mark_always_rec(id);
    }

    /// The health a bloon's damage stages are shares of (display only).
    pub fn look_health(&self, kind: usize) -> f32 {
        let d = &self.defs[kind];
        (if d.base_id.starts_with("Undead") { self.boss_kind_health(kind) } else { d.max_health as i32 }).max(1) as f32
    }

    /// The bosses a mod's normal rounds have on the map, oldest first, for their health bars: (health, full health, bar).
    pub fn wave_bosses(&self) -> Vec<(i32, i32, &crate::data::BossBar)> {
        if self.boss_event().is_some() { return Vec::new(); }
        let mut on: Vec<_> = self.bloons.iter().filter_map(|b| self.defs[b.kind].bar.as_ref().map(|bar| (b.id, b.hp, self.look_health(b.kind) as i32, bar))).collect();
        on.sort_by_key(|b| b.0);
        on.into_iter().take(3).map(|b| (b.1, b.2, b.3)).collect()
    }

    /// The maxHealth of a bloon of `kind`: the Lych's tombstoneMoab / Bfb / ZomgHealthOverride on what its tombstones raise.
    pub(crate) fn boss_kind_health(&self, kind: usize) -> i32 {
        let own = self.defs[kind].max_health as i32;
        let key = match self.defs[kind].base_id.as_str() {
            "UndeadMoab" => "tombstoneMoabHealthOverride",
            "UndeadBfb" => "tombstoneBfbHealthOverride",
            "UndeadZomg" => "tombstoneZomgHealthOverride",
            _ => return own,
        };
        let tier = self.boss_game.as_ref().and_then(|bg| bg.tier.as_ref());
        tier.and_then(|t| t.first("LychBossSuperScriptModel"))
            .and_then(|l| l[key].as_f64())
            .filter(|v| *v > 0.0)
            .map_or(own, |v| v as i32)
    }

    /// The maxHealth of a bloon's own model: the Lych tombstones' undead MOABs have the health override there
    /// (`boss_tomb_spawn`), the others their kind's. P-UNDEADMAX: Hex.Process (VERIFIED-DECOMP 58.2 @0x181353270)
    /// and DamagePercentOfMax read it (recording gaps_boss/lych_ezili_l20 rt 850, 3293, 3350, 3407: the Hex takes
    /// (int)(100 x 0.05) + 1 = 6 off an UndeadMoab, not 11). RRBTD6_NO_UNDEADMAX.
    pub(super) fn boss_model_max(&self, kind: usize) -> i32 {
        let d = &self.defs[kind];
        let key = match &*d.base_id {
            "UndeadMoab" => "tombstoneMoabHealthOverride",
            "UndeadBfb" => "tombstoneBfbHealthOverride",
            "UndeadZomg" => "tombstoneZomgHealthOverride",
            _ => return d.max_health as i32,
        };
        if env_flag!("RRBTD6_NO_UNDEADMAX") {
            return d.max_health as i32;
        }
        self.boss_game
            .as_ref()
            .and_then(|b| b.tier.as_ref())
            .and_then(|t| t.first("LychBossSuperScriptModel"))
            .and_then(|m| m[key].as_f64())
            .filter(|v| *v > 0.0)
            .map_or(d.max_health as i32, |v| v as f32 as i32)
    }

    /// LychBossSuperScript.TriggerTombstoneAbility (VERIFIED-DECOMP 58.2 @0x181357020), before its
    /// tombstoneActions: every bloon with the "Tombstone" tag (literal @0x18574b2b8) has each
    /// TombstoneSpawner IncreaseTier (VERIFIED-DECOMP 58.2 @0x181363a70): tombstoneTier + 1; at
    /// rushTier or more, enabled off and the rushActionIds actions (5 spawns 6 frames apart, the
    /// tombstone gone 38 frames on). P-LYCHTOMBSPAWNER, RRBTD6_NO_LYCHTOMBSPAWNER.
    fn boss_tomb_increase_tier(&mut self) {
        let Some(bg) = self.boss_game.as_ref() else { return };
        let minions = bg.minions.clone();
        let n = bg.tombs.len();
        for k in 0..n {
            let Some(tb) = self.boss_game.as_mut().and_then(|b| b.tombs.get_mut(k)) else { return };
            if bloon_idx(&self.bloons, &self.bidx, tb.id).is_none() {
                continue;
            }
            let Some(m) = minions.get(&tb.model) else { continue };
            if !m.tags.iter().any(|t| t == "Tombstone") {
                continue;
            }
            let Some(sp) = m.behaviors.iter().find(|b| b["type"] == "TombstoneSpawnerModel") else { continue };
            tb.tier += 1;
            if sp["rushTier"].as_i64().unwrap_or(0) as i32 <= tb.tier {
                tb.enabled = false;
                let ids: Vec<String> = sp["rushActionIds"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
                self.boss_tomb_actions(k, &m.behaviors, &ids);
            }
        }
    }

    /// IncreasePierceConsumptionModel.addition of a bloon kind (P-LYCHTOMBPIERCE).
    pub(super) fn boss_pierce_add(&self, kind: usize) -> Option<f32> {
        self.boss_game.as_ref().and_then(|b| b.pierce_add.iter().find(|e| e.0 == kind)).map(|e| e.1).or_else(|| self.frontier_pierce_add(kind))
    }

    /// Bloon.AddArmourLayer as GenerateArmourAction's (above); no slow. P-PHAYZESHIELD,
    /// RRBTD6_NO_PHAYZESHIELD.
    fn boss_add_shield(&mut self, i: usize, ai: usize, a: &serde_json::Value) {
        if env_flag!("RRBTD6_NO_PHAYZESHIELD") || env_flag!("RRBTD6_NO_BOSSARMOUR") {
            return;
        }
        let _ = i;
        let amount = self.boss_layer_amount(a["amount"].as_f64().unwrap_or(0.0) as f32 as i32);
        let tags: Vec<String> = a["tags"].as_array().map(|v| v.iter().filter_map(|t| t.as_str().map(String::from)).collect()).unwrap_or_default();
        let Some(bg) = self.boss_game.as_mut() else { return };
        bg.armour.push(ArmourLayer { model: ai, tags, hp: amount, max: amount, props: 0 });
    }

    /// PhayzeBehavior.RestoreCamo (VERIFIED-DECOMP 58.2 @0x18135caf0): the
    /// model's AddCamoMutator (Mutate @0x1814b59b0: BloonModel.isCamo, the Camo tag) unless it is on.
    /// VERIFIED-DECOMP P-CAMOBONUSKEPT: PhayzeBehavior.RemoveCamo (58.2 @0x18135c930) takes the camo mutator off and sets
    /// receivesCamoBonusDamage (+0x93) on the BloonModel it leaves, which Bloon.get_ReceivesCamoBonusDamage (@0x1812f72c0) reads for a
    /// DamageModifierForTagModel's "Camo" (@0x18152eb80): the bonus goes on, the hit that strips it included. That model is what the
    /// mutators then on the boss make of the root (Mutable.ApplyMutation @0x1812758b0, BehaviorMutator.MutateFromCache), so later ones
    /// come out of it with the flag, and other lists don't. Recording cov_bosses/cov_boss_phayze_t4 rt 909: camo off since 903,
    /// a Ninja 2-5-0's shuriken still does 1 + 2. RRBTD6_NO_CAMOBONUSKEPT.
    pub(super) fn phayze_remove_camo(&mut self, i: usize) {
        if self.bloons[i].camo_mut {
            self.phayze_cue("exitCamoAnimationName");
        }
        self.bloons[i].camo_mut = false;
        let list: Vec<std::sync::Arc<str>> = self.bloons[i].effects.iter().map(|e| e.id.clone()).collect();
        if let Some(bg) = self.boss_game.as_mut().filter(|g| g.current.is_some_and(|c| c.0 == self.bloons[i].id)) {
            if !bg.phayze.camo_bonus.contains(&list) {
                bg.phayze.camo_bonus.push(list);
            }
        }
    }

    /// One of PhayzeBehaviorModel's animation names, played.
    fn phayze_cue(&mut self, key: &str) {
        let name = self.boss_game.as_ref().and_then(|b| b.tier.as_ref()).and_then(|t| t.first("PhayzeBehaviorModel")).and_then(|m| m[key].as_str().map(String::from));
        self.boss_cue(&name.unwrap_or_default());
    }

    fn phayze_restore_camo(&mut self, i: usize) {
        if !self.bloons[i].camo_mut {
            self.phayze_cue("enterCamoAnimationName");
        }
        self.bloons[i].camo_mut = true;
    }

    /// ThrowBloonsAction.PerformAction (VERIFIED-DECOMP 58.2 @0x181332f60), the Phayze's
    /// TimeTrigger (interval 24) "ThrowBloonsAction": over the bloon factory's list, each bloon
    /// with offTrackCount (+0x224) 0 that isn't the boss and whose distanceTravelled <= the boss's
    /// + offsetMin: its "Knockback" mutators go (RemoveMutatorsByKey, literal @0x1856cb3a8), with
    /// addCamo a model not isCamo (+0x92) takes name + "Camo" when GameModel.DoesBloonExist
    /// (UpdateRootModel), then AddMutator(model.mutator): ThrowBloonsActionModel.get_mutator
    /// (@0x1814cd700) is AddBehaviorToBloonMutator "MoveToBoss" (Mutate @0x1814b5340: a
    /// MoveToBossModel(speedMultiplier, offsetMin, offsetMax)), Attatched at once (see
    /// move_to_boss_attach). Recording phayze_ace_005 rt 1440: Zebra 8936 at 176.07 becomes
    /// ZebraCamo at 253.10031 = 247.61351 + 1 + 0.4985 x 9, "MoveToBoss:-1", OT 1.
    /// HYPOTHESIS P-PHAYZETHROWORDER: the clone runs the boss's TimeTriggers after every bloon's
    /// move; a bloon listed after the boss in the process list (newer cseq) hadn't moved yet in the
    /// game, so it is taken at its frame-start distance and put back at its frame-start spot (its
    /// Bloon.Process then saw offTrackCount 1: rt 1440, 8936 stays at x -157.53, its rt 1439 spot).
    /// P-PHAYZETHROW, RRBTD6_NO_PHAYZETHROW (the action off).
    fn boss_throw_bloons(&mut self, i: usize, a: &serde_json::Value) {
        let f = |key: &str| a[key].as_f64().unwrap_or(0.0) as f32;
        let (mult, min, max, add_camo) = (f("speedMultiplier"), f("offsetMin"), f("offsetMax"), a["addCamo"] == true);
        // (The Spawner ran before the bloons in the process list: this frame's emissions are in
        // the factory list; recording phayze_jones_l20 rt 1440, a Black spawned that frame thrown
        // from the spawn point.)
        if !env_flag!("RRBTD6_NO_PHAYZETHROWORDER") {
            for (k, path) in std::mem::take(&mut self.frame_spawns) {
                self.emit_frame_spawn(k, path);
            }
        }
        let i = bloon_idx(&self.bloons, &self.bidx, self.bloons[i].id).unwrap_or(i);
        let (boss_id, boss_dist, boss_cseq) = (self.bloons[i].id, self.bloons[i].dist, self.bloons[i].cseq);
        let at: FastMap<u32, usize> = self.bloons.iter().enumerate().map(|(k, b)| (b.obj, k)).collect();
        // (The factory's list order; PerformAction @0x181332f60 has no test for a destroyed
        // entry not yet flushed; HYPOTHESIS: the list's enumerator skips it. It would only cost a draw.)
        let ids: Vec<u64> = self.fact.iter().filter(|e| e.1).filter_map(|e| at.get(&e.0).map(|&k| self.bloons[k].id)).collect();
        let late_off = env_flag!("RRBTD6_NO_PHAYZETHROWORDER");
        for id in ids {
            let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) else { continue };
            let b = &self.bloons[j];
            if b.id == boss_id || b.off_track() || b.hp <= 0 {
                continue;
            }
            let late = !late_off && b.cseq > boss_cseq && b.prev[0].is_finite();
            let before = (b.id, b.path, b.dist, b.kind, b.decamo);
            let dist0 = if late { b.prev_dist } else { b.dist };
            if boss_dist + min < dist0 {
                continue;
            }
            if self.thrown_from.0 != self.sim_elapsed {
                self.thrown_from = (self.sim_elapsed, Vec::new());
            }
            self.thrown_from.1.push(before);
            let b = &mut self.bloons[j];
            b.effects.retain(|e| e.id.split(':').next() != Some("Knockback"));
            if late {
                b.pos = b.prev;
                b.dist = b.prev_dist;
            }
            let kind = b.kind;
            // P-THROWRECAMO: the game strips camo by putting the bloon on its plain model, so the
            // throw's camo model is camo again (recording gaps_boss/phayze_engineer_050 rt 2893: a
            // foamed Black thrown at 2880 lets a nail without camo sight by). RRBTD6_NO_THROWRECAMO.
            if add_camo && !env_flag!("RRBTD6_NO_THROWRECAMO") {
                b.decamo = false;
            }
            if add_camo && !self.defs[kind].is_camo {
                let name = format!("{}Camo", self.names[kind]);
                if let Some(&k) = self.by_name.get(&name) {
                    // (Bloon.UpdatedModel: a new maxHealth scales the health.)
                    let (o, n) = (self.defs[kind].max_health, self.defs[k].max_health);
                    let b = &mut self.bloons[j];
                    if o != n && o != 0 {
                        b.hp = ((b.hp as f32 / o as f32) * n as f32) as i32;
                    }
                    b.kind = k;
                    b.look = Some(b.emission); // (ThrowBloonsAction.PerformAction 58.2 @0x181332f60.)
                }
            }
            let now = self.sim_elapsed;
            self.effect_seq += 1;
            let seq = self.effect_seq;
            // VERIFIED-DECOMP P-MTBMOABPOP: the mutator's own Mutate (ThrowBloonsActionModel.AddBehaviorToBloonMutator, 58.2 @0x1814b5340)
            // sets its dontRemoveOnBloonDegrade, which RemoveAllMutators (@0x1812f46c0) leaves alone: a MOAB's Ceramics fly on to the
            // boss (cov_bosses/cov_boss_phayze_elite_t3 rt 4374, 74662; all 368 such pops). RRBTD6_NO_MTBMOABPOP.
            let keep = !env_flag!("RRBTD6_NO_MTBMOABPOP");
            self.bloons[j].effects.push(Effect { mutr: 0, orig: 0, model: 0, glue: 0, overlay: Default::default(), src: 0, seq, kind: EffectKind::MoveToBoss { mult, min, max }, id: "MoveToBoss".into(), frames_left: f32::INFINITY, total: f32::INFINITY, added: now, layers: u32::MAX, owner: 0, distribute: (false, false), keep });
            self.move_to_boss_attach(j);
        }
    }

    /// MoveToBoss.Attatched (VERIFIED-DECOMP 58.2 @0x1813589e0): the first isBoss bloon in the
    /// factory; offTrackCount + 1; offset = (float)syncedRandom.NextDouble x (offsetMax -
    /// offsetMin) + offsetMin; on the boss's path Bloon.Move((boss.distanceTravelled -
    /// distanceTravelled) + offset), else Bloon.SetPath(boss's path, offset + its distance).
    /// No boss: nothing (STAND-IN: the clone drops the mutator then).
    fn move_to_boss_attach(&mut self, j: usize) {
        let Some(k) = self.bloons[j].effects.iter().position(|e| matches!(e.kind, EffectKind::MoveToBoss { .. })) else { return };
        let EffectKind::MoveToBoss { min, max, .. } = self.bloons[j].effects[k].kind else { return };
        let boss = self.boss_game.as_ref().and_then(|g| g.current).and_then(|(id, _)| bloon_idx(&self.bloons, &self.bidx, id));
        let Some(bi) = boss else {
            self.bloons[j].effects.remove(k);
            return;
        };
        let (bdist, bpath, bseq) = (self.bloons[bi].dist, self.bloons[bi].path, self.bloons[bi].cseq);
        let off = self.synced_double() as f32 * (max - min) + min;
        self.create_seq += 1;
        let seq = self.create_seq;
        let b = &mut self.bloons[j];
        b.wind_seq = seq;
        if b.path == bpath {
            b.dist += (bdist - b.dist) + off;
        } else {
            b.path = bpath;
            b.dist = off + bdist;
            // VERIFIED-DECOMP P-MTBSETPATHROT: Bloon.SetPath (58.2 @0x1812f4c10) writes prevRot and SetRotation: a MOAB pulled
            // over from another path is turned to the boss's path at its new distance at once, and flies there so, no Process
            // of its own turning it. (On the same path Bloon.Move turns nothing.) Recording cov_bosses/cov_boss_phayze_t5
            // rt 1441: MoabFortified 37835 from 8.98 to 82.56; 12 of 12 darts then hit its circles at the new heading.
            // RRBTD6_NO_MTBSETPATHROT.
            let (kind, at) = (b.kind, b.dist);
            if self.defs[kind].rotate_to_follow_path && !env_flag!("RRBTD6_NO_MTBSETPATHROT") {
                if let Some(r) = self.path_rot(bpath, at) {
                    self.bloons[j].rot = r;
                    self.bloons[j].prev_rot = r;
                    // (A family bloon newer than the boss, its move after this, has the last word on the shared circles.)
                    let g = self.coll_group[kind];
                    if !(self.kind_rot_moved.get(&g) == Some(&self.steps) && self.kind_rot_cseq.get(&g).is_some_and(|&c| c > bseq && c != self.bloons[j].cseq)) {
                        self.kind_rot.insert(g, r);
                        self.kind_rot_cseq.insert(g, bseq);
                        self.kind_rot_moved.insert(g, self.steps);
                    }
                }
            }
        }
    }

    /// A copy of a bloon with MoveToBoss (CopyMutatorsFrom): a new MoveToBoss, made now (its first
    /// Process next frame), Attatched again with its own draw, from the parent's Position
    /// (recording phayze_ace_050 rt 1458: BlackCamo 2430 popped, Yellow 2572 at 246.25 (the
    /// parent's 252.35 kept by its first child) at the Black's -106.385, moving from 1459).
    pub(super) fn move_to_boss_copy(&mut self, c: usize, at: [f32; 2]) {
        if env_flag!("RRBTD6_NO_PHAYZETHROW") {
            return;
        }
        let now = self.sim_elapsed;
        let Some(e) = self.bloons[c].effects.iter_mut().find(|e| matches!(e.kind, EffectKind::MoveToBoss { .. })) else { return };
        e.added = now;
        let b = &mut self.bloons[c];
        b.pos = at;
        b.prev = at;
        // P-MTBWIND: the copied mutators attach one after the other on each copy (CopyMutatorsFrom):
        // a copied Wind's MoveWithWind draws and pushes first, then MoveToBoss puts it at the boss
        // whatever the push (recording gaps_boss/phayze_sky_500 rt 2938: a ZebraCamo's three
        // YellowCamos, draws wind / boss in turn, all three at the boss + 9 x their second draw).
        // RRBTD6_NO_MTBWIND.
        if !env_flag!("RRBTD6_NO_MTBWIND") {
            let id = self.bloons[c].id;
            if let Some(k) = self.wind_copy_draws.iter().position(|e| e.0 == id) {
                self.wind_copy_draws.remove(k);
                self.synced_double();
            }
        }
        self.move_to_boss_attach(c);
    }

    /// VERIFIED-DECOMP P-CLEANSEEMIT: a mutator the boss's RemoveAllMutatorsAction takes off goes as any other: ProjectileOverTime.OnDestroy
    /// (58.2 @0x18135e540) with emitOnDestroy emits once more, where the bloon is. Recording cov_bosses/cov_boss_lych_t5 rt 1599: the
    /// Ninja Paragon's bomb, 138 frames left, goes off on the Lych as its skull cleanses it; ours made none. RRBTD6_NO_CLEANSEEMIT.
    fn boss_cleansed_emits(&mut self, i: usize, bombs: Vec<(Proj, u64)>, place: u64) {
        if env_flag!("RRBTD6_NO_CLEANSEEMIT") {
            return;
        }
        for (mut proj, owner) in bombs {
            self.effect_proj_buff(&mut proj, owner);
            let tiers = self.towers.iter().find(|t| t.id == owner).map_or([0; 3], |t| t.tiers);
            let single = Emission { closest_anim: 0, closest_fx: None, track_exit: None, at_tower: false, kind: "Single".into(), adora_between: None, cone: 0.0, main_rot: false, line_grow: None, line_end: None, line_end_shares: false, line_target_end: false, line_initial: None, line_fx: None, eject_random: 0.0, use_speed: false, speed_min: 1.0, speed_max: 1.0, count: 1, angle: 0.0, spread: 0.0, offset_start: 0.0, target_spread: 0.0, markers: Vec::new(), secondary: None, random_angle: 0.0, offset: 0.0, dir_off: None, arc_off: None, line_plain: false, line_tower_rot: false, line_ignore_blockers: false, line_from_target: None, pool_every: 0, with_tower: None, air_rot: false, proj_rot: false, towards: false, over_time: None, supply: Vec::new(), closest: Vec::new()};
            let (at, layer, start) = (self.bloons[i].pos, self.bloons[i].layer, self.projectiles.len());
            // (Its place in the process list: P-PROJPLACE.)
            let was = std::mem::replace(&mut self.emit_place, place);
            self.emit(&Origin::Tower, at, 0.0, &single, &proj, None, tiers, owner);
            self.emit_place = was;
            for pr in &mut self.projectiles[start..] {
                pr.hit.push(layer);
            }
        }
    }

    /// VERIFIED-DECOMP P-MTBKEEPZ: what a bloon the Phayze pulls pops into starts at its Position, z too, and MoveToBoss.Process (58.2
    /// @0x181358dc0) takes the 3D way from there: a MOAB's Ceramics come down from 120 as they fly. Recording
    /// cov_bosses/cov_boss_phayze_t5 rt 1505 (BZ lines): three at 120, 2.26 lower a frame; ours were at 20, so there at once.
    /// RRBTD6_NO_MTBKEEPZ.
    pub(super) fn move_to_boss_z(&mut self, j: usize, z: f32) {
        let b = &mut self.bloons[j];
        if z != 0.0 && b.effects.iter().any(|e| matches!(e.kind, EffectKind::MoveToBoss { .. })) && !env_flag!("RRBTD6_NO_MTBKEEPZ") {
            b.height = z;
        }
    }

    /// MoveToBoss.Process (VERIFIED-DECOMP 58.2 @0x181358dc0), its bloon's Process skipping the
    /// track move while offTrackCount > 0: to = Path.DistanceToPointInfoBloon(its distance);
    /// within speedFrames (BloonModel +0xf0) x 3 (literal @0x1843efd90) of it the "MoveToBoss"
    /// mutator goes (RemoveMutatorsById; OnDestroy @0x181358d70: offTrackCount - 1), else
    /// Position + Normalize(to - Position) x speedFrames x speedMultiplier. A behaviour made this
    /// frame waits for the next. Recording phayze_ace_005: 8936 goes +0.825 a frame from rt 1441,
    /// stops at 1532 1.95 short of its spot (3 x 0.825 = 2.475), on the track from 1533.
    /// Its Bloon.Process with offTrackCount > 0: no track move (true while the mutator is on).
    pub(super) fn move_to_boss_hold(&mut self, i: usize) -> bool {
        let b = &mut self.bloons[i];
        if !b.effects.iter().any(|e| matches!(e.kind, EffectKind::MoveToBoss { .. })) {
            return false;
        }
        b.fresh = false;
        b.unplaced = false;
        if env_flag!("RRBTD6_NO_MOVETOBOSSLATE") {
            self.move_to_boss_step(i);
        }
        true
    }

    /// Every MoveToBoss's Process, in creation order (the mutators' `seq`). HYPOTHESIS
    /// P-MOVETOBOSSLATE: after the DamageOverTime ticks of the frame (behaviours made before the
    /// throw): recording phayze_glue_500 rt 1444, a glued GreenCamo the Solver's DoT pops to a Blue
    /// that frame steps 0.3208 (the Blue's glued speed), not the Green's 0.4125), and after the
    /// seekers' TrackTarget (phayze_ace_005 rt 1442: the Spectre's missiles turn toward the thrown
    /// Zebra's spot before its step, -156.705, not -155.88).
    /// RRBTD6_NO_MOVETOBOSSLATE: in the bloon's own Process.
    pub(super) fn move_to_boss_pass(&mut self) {
        if env_flag!("RRBTD6_NO_MOVETOBOSSLATE") {
            return;
        }
        let done = std::mem::take(&mut self.mtb_done);
        let mut l: Vec<(u64, u64)> = self.bloons.iter().filter_map(|b| b.effects.iter().find(|e| matches!(e.kind, EffectKind::MoveToBoss { .. })).map(|e| (e.seq, b.id))).collect();
        if l.is_empty() {
            return;
        }
        l.sort_unstable();
        for (_, id) in l {
            if !done.contains(&id) {
                self.move_to_boss_turn(id);
            }
        }
    }

    /// VERIFIED-RECORDING P-MTBBEFOREDOT (the order of the process list, as P-MOVETOBOSSLATE): a pull made before a burn has its step before that burn
    /// ticks. A copy's behaviours are made anew in its list's order, so there the pull may well be the older one. Recording
    /// cov_bosses/cov_boss_phayze_t3 rt 4376: Moabs 57796, 57808 and 57820 (MoveToBoss, SpiritOfTheForestFar, -Medium) take their own step and are
    /// then popped by the Spirit, the Ceramics from there. RRBTD6_NO_MTBBEFOREDOT.
    pub(super) fn mtb_before_dot(&mut self, id: u64, dot: u64) {
        if self.mtb_done.contains(&id) || env_flag!("RRBTD6_NO_MTBBEFOREDOT") || env_flag!("RRBTD6_NO_MOVETOBOSSLATE") {
            return;
        }
        let now = self.sim_elapsed;
        let due = bloon_idx(&self.bloons, &self.bidx, id)
            .and_then(|j| self.bloons[j].effects.iter().find(|e| matches!(e.kind, EffectKind::MoveToBoss { .. })))
            .is_some_and(|e| e.seq != 0 && e.seq < dot && e.added != now);
        if due {
            self.mtb_done.push(id);
            self.move_to_boss_turn(id);
        }
    }

    fn move_to_boss_turn(&mut self, id: u64) {
        if let Some(j) = bloon_idx(&self.bloons, &self.bidx, id) {
            if self.bloons[j].hp > 0 {
                let was = self.bloons[j].pos;
                self.bloons[j].prev = was;
                self.move_to_boss_step(j);
                // (An Instant made after the throw follows its Target after this step.)
                let (at, seq) = (self.bloons[j].pos, self.bloons[j].wind_seq);
                if at != was && !env_flag!("RRBTD6_NO_MTBSEEK") {
                    for pr in self.projectiles.iter_mut().filter(|pr| pr.target == Some(id) && pr.spec.instant && !pr.spec.lightning && pr.cseq > seq && pr.instant_set && !pr.spec.instant_once) {
                        let q = [at[0] + pr.inst_off[0], at[1] + pr.inst_off[1]];
                        pr.pos = q;
                        pr.instant_pos = Some(q);
                    }
                }
            }
        }
    }

    pub(super) fn move_to_boss_step(&mut self, i: usize) -> bool {
        let Some(k) = self.bloons[i].effects.iter().position(|e| matches!(e.kind, EffectKind::MoveToBoss { .. })) else { return false };
        let now = self.sim_elapsed;
        let b = &mut self.bloons[i];
        let EffectKind::MoveToBoss { mult, .. } = b.effects[k].kind else { return false };
        if b.effects[k].added == now {
            return true;
        }
        // P-MTBZONE: speedFrames is the mutated model's, a slow zone's mutator included (recordings
        // gaps_boss/phayze_silas_l20 rt 1441: 0.7 x 0.825 in Silas's SlowAura; phayze_obyn_l20 rt
        // 2881: the totem's 0.4). RRBTD6_NO_MTBZONE.
        let slow = b.speed_mult(&self.defs[b.kind]) * if env_flag!("RRBTD6_NO_MTBZONE") { 1.0 } else { b.zone_mult };
        let sf = speed_frames(b.frozen_speed(&self.defs[b.kind], self.defs[b.kind].speed) * slow);
        let to = self.tracks[b.path as usize].bloon_pos(b.dist);
        // (The point's z as MoveWithWind's: 180 boss, 120 MOAB, else 20, on the path's own z.)
        let d = &self.defs[b.kind];
        let tz = if d.is_boss { 180.0 } else if d.is_moab { 120.0 } else { 20.0 };
        let tz = tz + self.track_qz.get(b.path as usize).filter(|v| !v.is_empty()).map_or(0.0, |qz| qz[((b.dist / super::cache_distance()) as u32 as usize).dmin(qz.len() - 1)]);
        let z = if b.z_set() { b.height } else { tz };
        let (dx, dy, dz) = (to[0] - b.pos[0], to[1] - b.pos[1], tz - z);
        let lim = sf * 3.0;
        if dx * dx + dy * dy + dz * dz <= lim * lim {
            b.effects.remove(k);
            // (Still off the track with a Wind on it: P-MTBWINDSTEP.)
            if b.wind.is_none() || env_flag!("RRBTD6_NO_MTBWINDSTEP") {
                b.wind_end = now;
            }
            return true;
        }
        let l = (dx * dx + dy * dy + dz * dz).sqrt();
        let (nx, ny, nz) = (dx / l * sf * mult, dy / l * sf * mult, dz / l * sf * mult);
        b.pos = [b.pos[0] + nx, b.pos[1] + ny];
        if b.z_set() {
            b.height = z + nz;
        }
        true
    }

    /// PhayzeBehavior.Process (VERIFIED-DECOMP 58.2 @0x18135c260): the first time RestoreCamo
    /// (initialCamoSet); skulls follow the HealthPercentTrigger's currentSkull (a rise runs
    /// RefreshTowerRateDebuff: not ported); UpdateShieldSpeed (@0x18135d2a0): with armour on and the
    /// model's SpeedMutator (get_SpeedMutator @0x1814c8030: SpeedPercentMutator(shieldSpeedBoost,
    /// "ShieldSpeedBoost")) not on, it goes on; without armour it comes off (recording
    /// x_boss_phayze: 0.021667 a frame from rt 182, 0.8 x 1.3; gone at rt 933 as the shield breaks).
    /// The camo detection removal (UpdateCamoDetectionRemoval): `phayze_jams`. P-PHAYZECAMO /
    /// P-PHAYZESHIELD.
    fn boss_phayze_process(&mut self, i: usize) {
        let Some(bg) = self.boss_game.as_ref() else { return };
        if !bg.phayze.on || env_flag!("RRBTD6_NO_PHAYZE") {
            return;
        }
        let Some(m) = bg.tier.as_ref().and_then(|t| t.first("PhayzeBehaviorModel")).cloned() else { return };
        if bg.phayze.initial {
            // (Before its display is there: it comes camo, without EnterCamo. Real vq_Phayze: PhayzeCamoOn from 40.)
            self.bloons[i].camo_mut = true;
        }
        let armoured = self.boss_armoured(self.bloons[i].id);
        let bg = self.boss_game.as_mut().unwrap();
        bg.phayze.initial = false;
        let skulls = bg.triggers.first().map_or(0, |t| t.skull);
        let new_debuff = skulls != bg.phayze.skulls;
        bg.phayze.skulls = skulls;
        // VERIFIED-DECOMP P-CAMOZONEREMADE: PhayzeBehavior.Process (58.2 @0x18135c260) takes the camo detection removal off every tower
        // the first time isInCamoImmunityPhase is false (RemoveCamoDetectionRemoval @0x18135c7e0), and a skull puts the rate debuff on
        // them; either is a new model, and CamoBlockZone.UpdatedModel (@0x181030b30) ends in InitZone (@0x1810307c0): the zone is
        // destroyed and made again, so a boss standing in it enters anew and loses his camo. Recording cov_bosses/cov_boss_phayze_t4
        // rt 903: the Skywarden 5-0-2 34.9 away; it and the Tack Shooter see him from 904. RRBTD6_NO_CAMOZONEREMADE.
        let freed = bg.phayze.jammed && !bg.phayze.immune;
        bg.phayze.jammed = bg.phayze.immune;
        if (freed || new_debuff) && !env_flag!("RRBTD6_NO_CAMOZONEREMADE") {
            let (obj, cs) = (self.bloons[i].obj, self.bloons[i].cseq);
            // P-CAMOZONENEXT (Simulation.Simulate's creation order): the new model reaches the zone in the tower's own Process, so
            // with an older tower's next turn. Recording cov_bosses/cov_boss_phayze_t4: AddCamoMutator is still on after 902, gone
            // after 903; the Tack Shooter and the Alchemist aim at him from 904. RRBTD6_NO_CAMOZONENEXT.
            let wait = !env_flag!("RRBTD6_NO_CAMOZONENEXT");
            let newer: Vec<u64> = self.towers.iter().filter(|t| !wait || t.cseq > cs).map(|t| t.id).collect();
            self.camo_zone_in.retain(|z| z.1 != obj || !newer.contains(&z.0));
            if wait {
                let now = self.sim_elapsed as i64;
                self.boss_game.as_mut().unwrap().phayze.zones_again = Some(now);
            }
        }
        // VERIFIED-DECOMP P-PHAYZERATENOW (as P-LEAKRATENOW): the debuff's model change works each weapon's rate out there and then
        // (LeakDangerAttackSpeed.GetRate 58.2 @0x180fa0dc0), so with PathManager.targets[First] as it stands at the boss's turn,
        // one destroyed since as well (P-DANGERBEST). Recording cov_bosses/cov_boss_phayze_elite_t4 rt 354: the Sniper Paragon's
        // 30 frames become 43 (Purple 8588 at 78.4, popped that frame), not 39 (the one sent that frame, at 129.5).
        // RRBTD6_NO_PHAYZERATENOW: at the tower's turn. (The towers take the debuff a frame later here, so the danger waits for that.)
        if new_debuff && !env_flag!("RRBTD6_NO_PHAYZERATENOW") {
            let d = self.danger_lead.and_then(|o| {
                self.bloons.iter().find(|b| b.obj == o).or_else(|| self.destroyed_late_snap.iter().map(|(_, b)| b).find(|b| b.obj == o))
            }).map_or(0.0, |b| self.perc_through_map(b));
            for t in 0..self.towers.len() {
                if !self.towers[t].weapons.is_empty() {
                    self.towers[t].leak_rate = Some((self.sim_elapsed + 1, d));
                }
            }
        }
        // VERIFIED-DECOMP P-CDREFRACPHAYZE (as P-CDREFRACHEAT: the debuff is a mutator on every tower, whose new model goes through
        // Ability.UpdatedModel 58.2 @0x181127ef0). Recording cov_bosses/cov_boss_phayze_t2: the 25% skull in frame 2515, DanD's Transform
        // with 99 of 1200 left goes again at 2615, 1201 after 1414. RRBTD6_NO_CDREFRACPHAYZE.
        if new_debuff && !env_flag!("RRBTD6_NO_CDREFRACPHAYZE") {
            for t in 0..self.towers.len() {
                self.refrac_weapon_cooldowns(t);
            }
        }
        if env_flag!("RRBTD6_NO_PHAYZESHIELD") {
            return;
        }
        let on = self.bloons[i].effects.iter().any(|e| &*e.id == "ShieldSpeedBoost");
        if armoured && !on {
            let mult = m["shieldSpeedBoost"].as_f64().unwrap_or(1.0) as f32;
            let now = self.sim_elapsed;
            self.effect_seq += 1;
            let seq = self.effect_seq;
            boss_effect(&mut self.bloons[i].effects, Effect { mutr: 0, orig: 0, model: 0, glue: 0, overlay: Default::default(), src: 0, seq, kind: EffectKind::Slow { mult, glue: 0, bonus: 0.0, tm: None }, id: "ShieldSpeedBoost".into(), frames_left: f32::INFINITY, total: f32::INFINITY, added: now, layers: u32::MAX, owner: 0, distribute: (false, false), keep: true });
        } else if !armoured && on {
            self.bloons[i].effects.retain(|e| &*e.id != "ShieldSpeedBoost");
        }
    }

    /// VERIFIED-DECOMP P-PHAYZEJAM: PhayzeBehavior.Process (58.2 @0x18135c260) runs UpdateCamoDetectionRemoval (@0x18135cee0)
    /// each frame of its isInCamoImmunityPhase and takes it all off after: every tower it tracks (range 99999) and its
    /// sub-towers get the RemoveCamoDetectionTowerMutator.
    pub(super) fn phayze_jamming(&self) -> bool {
        !env_flag!("RRBTD6_NO_PHAYZEJAM") && !env_flag!("RRBTD6_NO_PHAYZE") && self.boss_game.as_ref().is_some_and(|b| b.phayze.on && b.phayze.immune && b.current.is_some())
    }

    /// ... whose Mutate (@0x1814ca2b0) leaves a tower alone when one of its unmutated model's attacks sees camo (no active
    /// FilterInvisibleModel), and otherwise turns every FilterInvisibleModel of the mutated one back on: the sight a Village
    /// or an ability gave is gone, a tower's own stays. Recording cov_boss_phayze_elite_t4: the Mortar 1-5-0 beside the
    /// Village 0-5-1 spends a pierce on the boss with its bursts at 186-196, none from 231 on. Not modelled: the tower kinds
    /// UpdateCamoDetectionRemoval skips (TowerModel @0x1815014a0, Tower +0xbc, Beast Handler's beasts). RRBTD6_NO_PHAYZEJAM.
    pub(super) fn phayze_jams(&self, t: usize) -> bool {
        self.phayze_jamming() && self.tier(t).is_some_and(|tr| !tr.detect_camo && !tr.attacks.iter().any(|a| a.camo))
    }

    /// The Phayze's tower rate debuff now (P-PHAYZERATE): powerLevels[skulls - 1] from its first
    /// skull, as PhayzeBehavior.Process last saw the HealthPercentTrigger's currentSkull, while
    /// the boss is out (OnDestroy takes them off: 58.2 @0x18135c000, not read further).
    /// For tower `t` (P-BOSSGONERATE).
    pub(super) fn phayze_rate_debuff(&self, t: usize) -> Option<f32> {
        if env_flag!("RRBTD6_NO_PHAYZERATE") || env_flag!("RRBTD6_NO_PHAYZE") {
            return None;
        }
        let bg = self.boss_game.as_ref()?;
        if let Some((_, _, m)) = bg.phayze.gone_rate.filter(|g| g.0 == self.sim_elapsed as u64 && self.towers.get(t).is_some_and(|x| x.cseq < g.1)) {
            return Some(m);
        }
        if !bg.phayze.on || bg.phayze.skulls == 0 {
            return None;
        }
        bg.current?;
        let m = bg.tier.as_ref()?.first("PhayzeBehaviorModel")?;
        let l = m["powerLevels"].as_array()?;
        l.get(bg.phayze.skulls - 1).and_then(|v| v.as_f64()).map(|v| v as f32)
    }

    /// OverheatTrigger.Process (VERIFIED-DECOMP 58.2 @0x181373d00
    /// VERIFIED-DISASM, its literals 60.0 @0x1843efc50 and 100.0 @0x1843efeb8; the clock is
    /// Simulation.time, +0x30). Not hot: idle (heatIdleDelay x 60 + lastAddedHeatAt <= time) it
    /// loses idleHeatReduction a frame, else passiveHeatReduction and then
    /// level / max x 100 / heatDecayStrength x passiveHeatReduction. Hot: once (int)duration x 60
    /// + lastAddedHeatAt < time the zone goes and it cools (heatInCooldown); cooling: once
    /// ((int)duration + (int)cooldown) x 60 + lastAddedHeatAt < time it ends, and while heat is
    /// left it loses max / (cooldown x 60) a frame. ReduceHeat: Math.Max(0, level - x).
    /// P-BLASTHEAT, RRBTD6_NO_BLASTHEAT.
    fn boss_heat_process(&mut self, _i: usize) {
        let now = self.sim_elapsed as i64;
        let Some(h) = self.boss_game.as_mut().map(|b| &mut b.heat) else { return };
        if !h.on {
            return;
        }
        let reduce = |h: &mut HeatState, x: f32| h.level = (h.level - x).dmax(0.0);
        if !h.active {
            if h.level > 0.0 || !h.cooldown {
                if h.idle_delay * 60.0 + h.last as i32 as f32 <= now as i32 as f32 {
                    let x = h.idle;
                    reduce(h, x);
                } else {
                    let x = h.passive;
                    reduce(h, x);
                    let x = h.level / h.max * 100.0 / h.decay * h.passive;
                    reduce(h, x);
                }
            }
        } else if (h.effect_duration as i32) * 60 + (h.last as i32) < now as i32 {
            h.active = false;
            h.cooldown = true;
        }
        if h.cooldown {
            if ((h.effect_duration as i32) + (h.effect_cooldown as i32)) * 60 + (h.last as i32) < now as i32 {
                h.cooldown = false;
            }
            if h.level > 0.0 {
                let x = h.max / (h.effect_cooldown * 60.0);
                reduce(h, x);
            }
        }
    }

    /// OverheatTrigger.AddHeat (VERIFIED-DECOMP 58.2 @0x1813727b0): nothing while hot or cooling;
    /// else level = Mathf.Clamp(level + x, 0, max), PerformHeatActions at max, and
    /// lastAddedHeatAt = Simulation.time. (AddHeatAction.PerformAction @0x181305f40 and
    /// OnImmuneFromHit @0x1813734b0 inline the same.)
    pub(super) fn boss_add_heat(&mut self, i: usize, x: f32) {
        let now = self.sim_elapsed as i64;
        let Some(h) = self.boss_game.as_mut().map(|b| &mut b.heat) else { return };
        if !h.on || h.active || h.cooldown {
            return;
        }
        let was = h.level;
        h.level = (h.level + x).dmax(0.0).dmin(h.max);
        let full = h.max <= h.level;
        if env_flag!("DBGHEAT") { eprintln!("DBGHEAT rt {} {was} {x:+} -> {}", self.round_clock, h.level); }
        if full {
            self.boss_heat_actions(i);
        }
        if let Some(h) = self.boss_game.as_mut().map(|b| &mut b.heat) {
            h.last = now;
        }
    }

    /// OverheatTrigger.GetModifiedDamage (VERIFIED-DECOMP 58.2 @0x181372c70
    /// VERIFIED-DISASM, -1.0 @0x1843efc70): AddHeat by the hit's originalImmuneBloonProperties:
    /// White (4) -iceHeatReduction, else Purple (8) immuneHeat, else damagedHeat; the damage as it
    /// is. Bloon.GetModifiedBloonDamage reaches it only when no earlier behaviour (the
    /// HealthPercentTrigger's cut) stopped the pass, and not with armour on.
    pub(super) fn boss_heat_hit(&mut self, i: usize, orig_imm: u32) {
        let Some(h) = self.boss_game.as_ref().map(|b| &b.heat) else { return };
        if !h.on {
            return;
        }
        let x = if orig_imm & 4 != 0 { h.ice * -1.0 } else if orig_imm & 8 != 0 { h.immune_heat } else { h.damaged_heat };
        self.boss_add_heat(i, x);
    }

    /// Bloon.WillDamageBloon (VERIFIED-DECOMP 58.2 @0x1812f66c0) on the boss: a collide behaviour's
    /// question whether the hit would do damage runs GetModifiedBloonDamage (@0x1812f1a10) and so the
    /// OverheatTrigger's GetModifiedDamage too: the same heat once more per question (recording
    /// gaps_boss/blastapopoulos_druid_005: a 0-0-5's thorns, cleanseOnlyIfDamaged, 388 hits to the
    /// skull at 1253: 13% heat with one each, 32% with two, and the fireball that needs 25% comes).
    /// Not when it is destroyed, invulnerable or immune by its properties, nor with armour on.
    /// Returns false for those. P-WILLDAMAGEHEAT, RRBTD6_NO_WILLDAMAGEHEAT.
    pub(super) fn boss_will_damage(&mut self, i: usize, immune: u32, orig: u32, dmg: f32) -> bool {
        let id = self.bloons[i].id;
        if self.boss_game.as_ref().and_then(|b| b.current).is_none_or(|(b, _)| b != id) {
            return true;
        }
        let props = self.bloons[i].properties(&self.defs[self.bloons[i].kind]);
        if self.boss_invulnerable(id) || immune & props != 0 {
            return false;
        }
        if self.boss_armoured(id) || env_flag!("RRBTD6_NO_WILLDAMAGEHEAT") || self.boss_damage_cut(i, dmg as i32) {
            return true;
        }
        self.boss_heat_hit(i, orig);
        true
    }

    /// VERIFIED-DECOMP P-SPARKHEAT (P-WILLDAMAGEHEAT's question by the other behaviours that ask it): Galvanized.Collide (58.2
    /// @0x180fe55d0) asks Bloon.WillDamageBloon on every hit, LightningRodEmit.Collide (@0x180fede90) on each one its cooldown lets
    /// through, AddBehaviorToSingleBloon.Collide (@0x180fa6fe0) once a shot, each with the projectile's DamageModel, and every
    /// question heats a Blastapopoulos. Not decided by a recording (the Skywarden's own sparks can't hurt the
    /// Purple boss, and then the question adds nothing). RRBTD6_NO_SPARKHEAT.
    pub(super) fn boss_asked(&mut self, p: usize, i: usize, dmg: f32) {
        let sp = &self.projectiles[p].spec;
        if self.boss_game.is_none() || !sp.damage_model || dmg < 1.0 || env_flag!("RRBTD6_NO_SPARKHEAT") {
            return;
        }
        let (im, orig) = (sp.immune, sp.immune_orig.unwrap_or(sp.immune));
        self.boss_will_damage(i, im, orig, dmg);
    }

    /// OverheatTrigger.OnAbilityActivated (VERIFIED-DECOMP 58.2 @0x1813732d0): an ability used by a
    /// tower that is no hero, no power tower and not of abilityTowerFilter's: AddHeat(
    /// abilityCooldownHeatModifier x AbilityModel.cooldown), in seconds (recording
    /// gaps_boss/blastapopoulos_spike_050: Spike Storm at rt 1 and 903, a fireball at the first
    /// skull, 1044). P-ABILITYHEAT, RRBTD6_NO_ABILITYHEAT.
    pub(super) fn boss_ability_heat(&mut self, t: usize, cooldown: f32) {
        let Some(bg) = self.boss_game.as_ref() else { return };
        if !bg.heat.on || env_flag!("RRBTD6_NO_ABILITYHEAT") {
            return;
        }
        let Some((id, _)) = bg.current else { return };
        let Some(m) = bg.tier.as_ref().and_then(|t| t.first("OverheatTriggerModel")) else { return };
        let def = self.towers[t].def;
        let name = &self.tower_defs[def].0;
        if self.hero_def(def).is_some()
            || self.power_tower_defs.values().any(|&d| d == def)
            || m["abilityTowerFilter"].as_array().is_some_and(|f| f.iter().any(|v| v.as_str() == Some(name.as_str())))
        {
            return;
        }
        let x = m["abilityCooldownHeatModifier"].as_f64().unwrap_or(0.0) as f32 * cooldown;
        if let Some(i) = bloon_idx(&self.bloons, &self.bidx, id) {
            let stun = self.towers[t].boss_stun;
            self.boss_add_heat(i, x);
            let tw = &mut self.towers[t];
            if stun <= 0.0 && tw.boss_stun > 0.0 && !env_flag!("RRBTD6_NO_STUNFIRSTVOLLEY") {
                tw.stun_first = 2;
            }
        }
    }

    /// VERIFIED-DECOMP P-PROJHEAT: AddHeatToBloon.Collide (58.2 @0x180fa90c0), after the DamageModel in every projectile
    /// that has one (Ice Monkey, Mermonkey, Skywarden, Silas): a bloon still there with an OverheatTrigger gets
    /// AddHeat(heatAmount), whatever the hit did. Recording cov_bosses/cov_boss_blastapopoulos_elite_t1: Absolute Zero's
    /// Snowstorm (-6000) at rt 2316 and 4086 empties the heat, so no fireball at the skulls of 2754 / 4854.
    /// RRBTD6_NO_PROJHEAT.
    pub(super) fn boss_proj_heat(&mut self, p: usize, id: u64) {
        let x = self.projectiles[p].spec.add_heat;
        if x == 0.0 || !self.boss_game.as_ref().is_some_and(|b| b.heat.on && b.current.is_some_and(|(c, _)| c == id)) || env_flag!("RRBTD6_NO_PROJHEAT") {
            return;
        }
        if let Some(i) = bloon_idx(&self.bloons, &self.bidx, id) {
            self.boss_add_heat(i, x);
        }
    }

    /// OverheatTrigger.OnImmuneFromHit (VERIFIED-DECOMP 58.2 @0x1813734b0): AddHeat(immuneHeat).
    pub(super) fn boss_heat_immune(&mut self, id: u64) {
        let Some(bg) = self.boss_game.as_ref() else { return };
        if !bg.heat.on || bg.current.is_none_or(|(b, _)| b != id) {
            return;
        }
        let x = bg.heat.immune_heat;
        if let Some(i) = bloon_idx(&self.bloons, &self.bidx, id) {
            self.boss_add_heat(i, x);
        }
    }

    /// VERIFIED-DECOMP P-DOTIMMUNEHEAT: Bloon.Damage (58.2 @0x1812ef7f0) runs every behaviour's OnImmuneFromHit for a hit the bloon is
    /// immune to whether a projectile made it or not, so each tick of a burn on the Purple Blastapopoulos heats it by immuneHeat
    /// (PreCheckDamageOutcome @0x1812f3d20: nothing while it can't be hit). Recording cov_bosses/
    /// cov_boss_blastapopoulos_elite_t2 rt 1903: the Blazing Sun's burn on the boss. RRBTD6_NO_DOTIMMUNEHEAT.
    pub(super) fn dot_heat_immune(&mut self, i: usize) {
        let id = self.bloons[i].id;
        if self.boss_game.is_none() || self.dot_nontarget(&self.bloons[i]) || self.boss_invulnerable(id) || env_flag!("RRBTD6_NO_DOTIMMUNEHEAT") {
            return;
        }
        self.boss_heat_immune(id);
    }

    /// OverheatTrigger.PerformHeatActions (VERIFIED-DECOMP 58.2 @0x181373550): heatEffectActive,
    /// the tower zone (OverheatMutator, `boss_burn`), then ApplyStunMutatorToTowers: every tower but an
    /// Ice Monkey and a Mermonkey of x-2-x or more (StunTower @0x181374150), sub-towers included,
    /// for (int)(stunDuration x 60) frames; every ability of the towers that aren't
    /// cantBeStunned has its cooldown lengthened (P-HEATCOOLDOWNFULL). Recordings gaps_boss/blastapopoulos_{tack_005 rt 884, engineer_500 1400,
    /// dart_050 1939, dartling_005 2686, super_050 2409}: no throw for 240 frames.
    /// P-OVERHEAT, RRBTD6_NO_OVERHEAT.
    fn boss_heat_actions(&mut self, _i: usize) {
        let Some(h) = self.boss_game.as_mut().map(|b| &mut b.heat) else { return };
        if h.active || h.cooldown {
            return;
        }
        h.active = true;
        if env_flag!("RRBTD6_NO_OVERHEAT") {
            return;
        }
        let Some(m) = self.boss_game.as_ref().and_then(|b| b.tier.as_ref()).and_then(|t| t.first("OverheatTriggerModel")).cloned() else { return };
        let f = |k: &str| m[k].as_f64().unwrap_or(0.0) as f32;
        let cue = m["animTriggerId"].as_str().unwrap_or("").to_string();
        self.boss_sound(&m, None);
        let (stun, more) = ((f("stunDuration") * 60.0) as i32 as f32, f("abilityCooldownAddition") * 60.0);
        self.boss_cue(&cue);
        // (PerformHeatActions: fullscreenEffect for heatEffectDuration.)
        if let Some(fx) = m["fullscreenEffect"].as_str().filter(|s| !s.is_empty() && !self.quiet_bosses) {
            self.place_fx.push(([0.0, 0.0], fx.to_string(), 1.0));
        }
        let stun_fx = m["stunEffect"].as_str().unwrap_or("").to_string();
        let mut synced: Vec<u64> = Vec::new();
        for t in 0..self.towers.len() {
            let tw = &self.towers[t];
            // (A sub-tower goes with its tower.)
            let top = tw.sub.as_ref().filter(|s| !s.pet).and_then(|s| self.towers.iter().find(|o| o.id == s.parent)).unwrap_or(tw);
            let name = &self.tower_defs[top.def].0;
            let cds: Vec<(String, f32)> = self.tier(t).map(|tr| tr.abilities.iter().map(|a| (a.name.clone(), (a.cooldown * 60.0) as i32 as f32)).collect()).unwrap_or_default();
            let stunned = name != "IceMonkey" && !(name == "Mermonkey" && top.tiers[1] > 1);
            // (P-IGNORESTUN: the mutator goes on, its Mutate stuns nothing.)
            let stun = if self.ignores_stun(t) { 0.0 } else { stun };
            let tw = &mut self.towers[t];
            if stunned {
                tw.boss_stun = tw.boss_stun.dmax(stun);
                tw.boss_stun_fx = stun_fx.clone();
                synced.push(tw.id);
                if let Some(a) = tw.air.as_mut() {
                    a.pm_switch = true;
                }
            }
            for (n, cd) in cds {
                let left = tw.ability_cd.get(&n).copied().unwrap_or(0.0);
                // VERIFIED-DECOMP P-HEATCOOLDOWNFULL: PerformHeatActions takes CooldownRemaining x 60 (frames already) + the addition x 60,
                // at most twice cooldownFrames, and Ability.set_CooldownRemaining (58.2 @0x181128800) holds that to cooldownFrames, so in
                // practice each ability starts its cooldown anew. Recording cov_bosses/cov_boss_blastapopoulos_elite_t3, overheated at
                // rt 1438, free at 1678: used at 2758 (900 frames x 1.2), 3116 (left at the time: 201), 3261, 3477. RRBTD6_NO_HEATCOOLDOWNFULL.
                let new = if env_flag!("RRBTD6_NO_HEATCOOLDOWNFULL") { (left + more).dmax(0.0).dmin(cd * 2.0) } else { (left * 60.0 + more).dmax(0.0).dmin(cd * 2.0).dmin(cd) };
                tw.ability_cd.insert(n, new);
            }
        }
        for id in synced {
            self.boss_syncs_drones(id);
        }
    }

    /// OverheatTrigger.OnTowerCreated (VERIFIED-DECOMP 58.2 @0x181373540): a tower or sub-tower made
    /// while the boss is overheated is stunned as in StunTower, by its own base id (recording
    /// gaps_boss/blastapopoulos_engineer_500: the sentries made at 1650, 1950, 2257 and 2560 first
    /// throw 240 frames on, the others the next frame). P-OVERHEATNEWTOWER, RRBTD6_NO_OVERHEATNEWTOWER.
    pub(super) fn boss_tower_created(&mut self, t: usize) {
        let Some(bg) = self.boss_game.as_ref() else { return };
        if !bg.heat.active || bg.current.is_none() || env_flag!("RRBTD6_NO_OVERHEATNEWTOWER") {
            return;
        }
        let Some(m) = bg.tier.as_ref().and_then(|t| t.first("OverheatTriggerModel")) else { return };
        let stun = (m["stunDuration"].as_f64().unwrap_or(0.0) as f32 * 60.0) as i32 as f32;
        let tw = &self.towers[t];
        let name = &self.tower_defs[tw.def].0;
        let own = tw.sub.is_none();
        if own && (name == "IceMonkey" || name == "Mermonkey" && tw.tiers[1] > 1) {
            return;
        }
        if !self.ignores_stun(t) {
            self.towers[t].boss_stun = self.towers[t].boss_stun.dmax(stun);
        }
    }

    /// P-OVERHEATOUTLIVE (VERIFIED-DECOMP SpawnDeathAnim.Process 58.2 @0x181363040, as P-BOSSGONERATE): the overheat goes with the boss in
    /// its own Process, so the older towers have had this frame's turn under it. Recording cov_bosses/cov_boss_blastapopoulos_t4, the boss
    /// gone at rt 3973: Ezili's points are made again once, at 3974, for the overheat and the rocks together (P-ROCKSOUTLIVE).
    /// RRBTD6_NO_OVERHEATOUTLIVE.
    fn overheat_boss(&self, bg: &BossGame, t: usize) -> bool {
        bg.current.is_some()
            || bg.heat.gone.is_some_and(|g| g.0 == self.sim_elapsed as u64 && self.towers.get(t).is_some_and(|x| x.cseq < g.1)) && !env_flag!("RRBTD6_NO_OVERHEATOUTLIVE")
    }

    /// Whether the OverheatMutator is on tower `t` for its plane's path (P-OVERHEATPLANE): PerformHeatActions makes the
    /// Zoned<Tower> (InitialiseZone, VERIFIED-DECOMP @0x181372ea0), whose own Process enters the towers (TowerEnter
    /// @0x181374300) after their turns of the next frame, as P-BLASTZONELATE; the zone goes when the effect ends. Recordings
    /// gaps_boss/blastapopoulos_{ace_005 (overheated at 1388: a catch-up step at 1390, again at 2590), super_500 (787: 789)}.
    /// INFERRED: not on a paragon, as boss_burn. RRBTD6_NO_OVERHEATPLANE.
    pub(super) fn boss_overheat_on(&self, t: usize) -> bool {
        let Some(bg) = self.boss_game.as_ref() else { return false };
        bg.heat.active && self.overheat_boss(bg, t) && bg.heat.last + 2 <= self.sim_elapsed as i64 && self.towers[t].paragon.is_none() && !env_flag!("RRBTD6_NO_OVERHEATPLANE")
    }

    /// OverheatTriggerModel.OverheatMutator.Mutate (VERIFIED-DECOMP 58.2 @0x1814dede0), on every
    /// tower in the zone while the boss is overheated: each ProjectileModel with a TravelStrait,
    /// FollowPath or TravelCurvy model and no Cash or Lives model gets an AgeModel
    /// "OverheatProjectileBurn" of projectileBurnLifespan and loses its CreateProjectileOnExpire and
    /// CreateProjectileOnExhaustFraction models: the frames, for tower `owner`'s shots made now.
    /// Recordings gaps_boss/blastapopoulos_{bucc_500, dartling_005, quincy_l20}: shots expire at
    /// age 12. INFERRED: not on a paragon (TowerEnter adds it with the plain AddMutator).
    /// P-OVERHEATBURN, RRBTD6_NO_OVERHEATBURN.
    pub(super) fn boss_burn(&self, owner: u64) -> Option<f32> {
        let bg = self.boss_game.as_ref()?;
        // P-OVERHEATOVERTIME: an EmissionOverTime's own Process, made after the boss, comes after its zone's and has the
        // mutator on the frame the overheat starts (recording gaps_boss/blastapopoulos_dartling_005 rt 2697: that
        // frame's 12 shots burn up at 2709, as the next volleys'). RRBTD6_NO_OVERHEATOVERTIME.
        // HYPOTHESIS P-OVERHEATNEXTFRAME: a tower's own weapon has the changed model from the second frame on, as its plane does
        // (P-OVERHEATPLANE). Recording x_boss_blastapopoulos: overheated at 769 (all towers stunned from then), the Sub's shot 23240, thrown at
        // 767 and made at 770, lives its whole 162 frames; blastapopoulos_super_500, overheated at 787: those made at 789 live 12.
        // RRBTD6_NO_OVERHEATNEXTFRAME.
        // VERIFIED-DECOMP P-OVERHEATCHILD: OverheatMutator.Mutate (58.2 @0x1814dede0) changes every ProjectileModel among the descendants of the
        // tower's own copy of its model, so what a shot leaves goes by the model that shot was thrown with. Recording
        // x_boss_blastapopoulos_elite rt 789: an Ultra-Juggernaut of 741, thrown before the overheat, splits during it and its twelve balls
        // fly their whole 60 frames, not 12. RRBTD6_NO_OVERHEATCHILD.
        let thrown = self.emit_burnt.filter(|_| !env_flag!("RRBTD6_NO_OVERHEATCHILD"));
        if thrown == Some(false) {
            return None;
        }
        let since = bg.heat.last + if self.over_time_now { -1 } else { !env_flag!("RRBTD6_NO_OVERHEATNEXTFRAME") as i64 };
        if thrown.is_none() && (!bg.heat.active || since >= self.sim_elapsed as i64) || env_flag!("RRBTD6_NO_OVERHEATBURN") {
            return None;
        }
        let t = self.towers.iter().position(|t| t.id == owner)?;
        if !self.overheat_boss(bg, t) || self.towers[t].paragon.is_some() {
            return None;
        }
        let m = bg.tier.as_ref()?.first("OverheatTriggerModel")?;
        let l = m["projectileBurnLifespan"].as_f64()? as f32;
        Some(((l * 60.0) as f64).round_ties_even() as f32)
    }

    /// VERIFIED-DECOMP P-PARAGONSUBZONE: AddDebuff (RangeReductionZone 58.2 @0x18135fce0) uses AddParagonMutator only for a model that is a
    /// Paragon's itself; a sub-tower gets the plain Tower.AddMutator (@0x180d084c0), which one of a Paragon's refuses. Recording
    /// cov_bosses/cov_boss_blastapopoulos_t3 rt 3342: the Engineer Paragon's sentries keep range 70 (ATR), not 64.4, and fire at the
    /// boss 19 frames sooner. Phayze's AddSlowDebuff (@0x18135b990) does the same. RRBTD6_NO_PARAGONSUBZONE.
    pub(super) fn boss_debuff_refused(&self, t: usize) -> bool {
        self.towers[t].paragon.is_none() && self.towers[t].sub.is_some() && !env_flag!("RRBTD6_NO_PARAGONSUBZONE") && self.refuses_mutators(t)
    }

    /// The current boss's RangeReductionZoneModel.rangeMultiplier for tower `t` (P-BLASTRANGE):
    /// the Zoned<Tower> (range 99999) gives every tower the RangeMutator while the boss is out;
    /// RangeMutator.Mutate (VERIFIED-DECOMP 58.2 @0x1814e1290) returns at once for a model whose
    /// baseId is "BeastHandler".
    pub(super) fn boss_range_debuff(&self, t: usize) -> Option<f32> {
        if env_flag!("RRBTD6_NO_BLASTRANGE") {
            return None;
        }
        let bg = self.boss_game.as_ref()?;
        // P-BLASTZONELATE: the Zoned<Tower>'s Init (VERIFIED-DECOMP 58.2 @0x1829aac50) only queues the
        // towers; its own Process (@0x1829ab3a0, base Viewer's @0x1828b26f0) enters them, first run the frame after the boss is
        // made and, a newer process, after the older towers': so their turns see it two frames on
        // (gaps_boss blastapopoulos_obyn_l20 rt 1 and spike_050 rt 2 / 3: the shots as without the
        // debuff; spike_050 matches to rt 1086 from born + 3 on, as with + 4 / + 5).
        // P-RANGEOUTLIVE (VERIFIED-DECOMP SpawnDeathAnim.Process 58.2 @0x181363040, as P-BOSSGONERATE): the zone goes with the boss in its own Process,
        // so the older towers have had this frame's turn with the shorter range. Recording cov_bosses/cov_boss_blastapopoulos_t4, the boss
        // gone at rt 3973: Ezili's points are made again once, at 3974 (range 43.24 -> 47). RRBTD6_NO_RANGEOUTLIVE.
        let left = || bg.heat.gone.filter(|g| g.0 == self.sim_elapsed as u64 && self.towers[t].cseq < g.1 && !env_flag!("RRBTD6_NO_RANGEOUTLIVE")).map(|g| g.2);
        let born = bg.current.map(|c| c.1).or_else(left)?;
        // VERIFIED-DECOMP P-BLASTZONEFRAME (Simulation.Simulate 58.2 @0x180bf99d0: every root's ProcessRootObject @0x181280dc0 in
        // creation order; Attatched @0x18135fdd0 makes the zone with the boss): that Process comes the frame after the boss is made, so the next frame's
        // turns see it (R and ATR lines of cov_bosses/cov_boss_blastapopoulos_t4 and gaps_boss/blastapopoulos_spike_050:
        // ranges cut as rt 1 ends, the shorter point lists shuffled at rt 2, not 3). RRBTD6_NO_BLASTZONEFRAME.
        let wait = if env_flag!("RRBTD6_NO_BLASTZONEFRAME") { 2 } else { 1 };
        if born + wait >= self.round_clock && !env_flag!("RRBTD6_NO_BLASTZONELATE") {
            return None;
        }
        let m = bg.tier.as_ref()?.first("RangeReductionZoneModel")?;
        // (P-BLASTPETRANGE: only the Handler itself; its beasts are towers of another baseId and lose range as the
        // others: recordings gaps_boss/blastapopoulos_beast_005 / _050, attack ranges 60 -> 55.2 and 50 -> 46 with the
        // Handler's own at 60. RRBTD6_NO_BLASTPETRANGE.)
        let tw = &self.towers[t];
        if self.def_kind(tw.def) == "BeastHandler" && (tw.sub.is_none() || env_flag!("RRBTD6_NO_BLASTPETRANGE")) {
            return None;
        }
        // VERIFIED-DECOMP P-PARAGONZONE: ParagonTower.StartSacrifice (58.2 @0x181085370) takes the mutators that aren't a
        // Paragon's off, this one too, after the purchase frame's shots; AddDebuff (@0x18135fce0) puts it on a Paragon with
        // AddParagonMutator, but only as the tower enters the zone, and this one is in it already. Recording cov_bosses/
        // cov_boss_blastapopoulos_elite_t4: the Tack Paragon bought at rt 10 has attack range 999 from 11 on, and its shots from
        // rt 132 on live 15 frames, not 14. RRBTD6_NO_PARAGONZONE.
        if self.boss_zone_shed(tw, born) && !env_flag!("RRBTD6_NO_PARAGONZONE") {
            return None;
        }
        if self.boss_debuff_refused(t) {
            return None;
        }
        m["rangeMultiplier"].as_f64().map(|v| v as f32)
    }

    /// FireballAction.PerformAction (VERIFIED-DECOMP 58.2 @0x181310ac0; ShootFireballs
    /// @0x1813110e0): one fireball per heatPercents entry, in order, up to the OverheatTrigger's
    /// HeatPercent (level / max x 100), stopping at the first target that isn't there; each from
    /// the boss at its target (GetTowerTargettingBasedOnIndex @0x181310000: fireballTargetting in
    /// turn, Close / Far by DistanceSquared from the boss, Expensive by Tower.worth, the later
    /// tower on a tie). FilterTower (@0x18130f690): no sub-tower, none with a fireball on its way.
    /// Its TowerModel getter (@0x1815014a0) is StunTowersInRadiusAction's too: the power towers.
    /// HYPOTHESIS: its two GetTowerBehavior tests (types not named by the dumps) are the Spirit Tower's. P-BLASTFIREBALL.
    fn boss_shoot_fireballs(&mut self, i: usize, a: &serde_json::Value) {
        let Some(h) = self.boss_game.as_ref().map(|b| &b.heat) else { return };
        if !h.on {
            return;
        }
        let percent = h.level / h.max * 100.0;
        let n = a["heatPercents"].as_array().into_iter().flatten().take_while(|v| percent >= v.as_f64().unwrap_or(0.0) as f32).count();
        let modes: Vec<&str> = a["fireballTargetting"].as_array().into_iter().flatten().filter_map(|v| v.as_str()).collect();
        if modes.is_empty() {
            return;
        }
        let pos = self.bloons[i].pos;
        for k in 0..n {
            let mode = modes[k % modes.len()];
            let mut best: Option<(u64, f32)> = None;
            for t in &self.towers {
                if t.sub.is_some() || self.power_tower_defs.values().any(|&d| d == t.def) || self.def_kind(t.def) == "Spirit-Tower" {
                    continue;
                }
                if self.boss_game.as_ref().is_some_and(|b| b.fireballs.iter().any(|f| f.1 == t.id)) {
                    continue;
                }
                let (dx, dy) = (pos[0] - t.pos[0], pos[1] - t.pos[1]);
                let d2 = dx * dx + dy * dy;
                let take = match mode {
                    "Close" => best.is_none_or(|(_, b)| d2 <= b),
                    "Far" => best.is_none_or(|(_, b)| b <= d2),
                    _ => best.is_none_or(|(_, b)| b <= t.invested as f32),
                };
                if take {
                    best = Some((t.id, if mode == "Expensive" { t.invested as f32 } else { d2 }));
                }
            }
            let Some((id, _)) = best else { return };
            if let Some(b) = self.boss_game.as_mut() {
                b.fireballs.push((pos, id));
                b.thrown.retain(|t| t.0 != id);
                b.thrown.push((id, pos));
            }
        }
        // (FireballAction.PerformAction @0x181310ac0, after its throws: the model's actionIds, here "FireballSnd"; none when a
        // target is missing, which returned above.)
        if n > 0 {
            let Some(tier) = self.boss_game.as_ref().and_then(|b| b.tier.clone()) else { return };
            for id in a["actionIds"].as_array().into_iter().flatten() {
                for b in tier.behaviors.iter().filter(|b| b["type"] == "CreateSoundOnActionModel" && b["actionId"] == *id) {
                    self.boss_sound(b, None);
                }
            }
        }
    }

    /// The MagmaPoolMutators' lifespans.
    fn boss_magma_tick(&mut self) {
        // HYPOTHESIS P-MAGMAROUNDTIME: counted on roundTime, as P-TURBOROUNDTIME's mutators: with the clock held after the
        // last boss they never end (recording gaps_boss/blastapopoulos_super_500: hit at step 811, the boss gone at 1340,
        // no model change at 1711; ace_005 / dartling_050, the clock running, 900 on). RRBTD6_NO_MAGMAROUNDTIME.
        let rc = Some(self.round_clock);
        let held = self.boss_game.as_ref().is_some_and(|b| b.magma_clock == rc) && !env_flag!("RRBTD6_NO_MAGMAROUNDTIME");
        if let Some(b) = self.boss_game.as_mut().filter(|_| !held) {
            b.magma_clock = rc;
            for m in &mut b.magma {
                m.1 -= 1;
            }
            b.magma_ended = (self.sim_elapsed as u64, b.magma.iter().filter(|m| m.1 <= 0).map(|m| m.0).collect());
            b.magma.retain(|m| m.1 > 0);
            for m in &mut b.magma_copies {
                m.1 -= 1;
            }
            b.magma_copies.retain(|m| m.1 > 0);
        }
        // VERIFIED-DECOMP P-MAGMAEXITALL (MagmaPool.TowerExit 58.2 @0x181064440 takes every mutator of the id off, whichever pool or hit gave it; the
        // other pools' Zoned<Tower> still have the tower in, so it isn't given back): a pool's end frees each tower in it of the pools beside it
        // too. Recording vqd_Blastapopoulos rt 1666: the Temple and the Bomb Shooter are quick again with the Dart Monkey, hit at 766,
        // not at 1715 with the second pool. RRBTD6_NO_MAGMAEXITALL.
        let now = self.sim_elapsed as u64;
        if let Some(bg) = self.boss_game.as_mut().filter(|b| !env_flag!("RRBTD6_NO_MAGMAEXITALL") && !(b.magma_lost.is_empty() && b.magma_ended.1.is_empty())) {
            let r = bg.tier.as_ref().and_then(|t| t.first("FireballActionModel")).and_then(|m| m["magmaPoolRadius"].as_f64()).unwrap_or(0.0) as f32;
            let left: Vec<u64> = bg.magma.iter().map(|m| m.0).collect();
            // VERIFIED-DECOMP P-MAGMAVOIDEND (P-MAGMAEXITALL's evidence): nor does a pool hold a tower it lost in its own last frame. Recording
            // cov_bosses/cov_boss_blastapopoulos_elite_t4 rt 2627: the Ace Paragon, free since 2141 (ATR lines), keeps its path as its
            // neighbour's pool ends. RRBTD6_NO_MAGMAVOIDEND.
            let over = if bg.magma_ended.0 == now && !env_flag!("RRBTD6_NO_MAGMAVOIDEND") { bg.magma_ended.1.clone() } else { Vec::new() };
            bg.magma_lost.retain(|l| left.contains(&l.1) || over.contains(&l.1));
            if bg.magma_ended.0 == now {
                for p in bg.magma_ended.1.clone() {
                    let Some(at) = self.towers.iter().find(|t| t.id == p).map(|t| t.pos) else { continue };
                    // P-MAGMAOWNHOLD: the pool's own tower stays slowed by the others. VERIFIED-DECOMP that it stays: its pool goes inside
                    // Mutable.RemoveExpiredMutators' ApplyMutation (58.2 @0x181277070 sets activeMutation, +0x6c), where TowerExit (@0x181064440)
                    // applies nothing; that it lasts to the next pool's end is from the recordings: cov_bosses/cov_boss_blastapopoulos_elite_t4
                    // (Dart Monkey 1221, its pool 1240 - 2140, slowed to 2618 with 834's), _vis_boss/vqd_Blastapopoulos (Sub 1213, 814 - 1714,
                    // slowed to 1740 with the Ice Monkey's). RRBTD6_NO_MAGMAOWNHOLD.
                    let hold = !env_flag!("RRBTD6_NO_MAGMAOWNHOLD");
                    let subs = !env_flag!("RRBTD6_NO_MAGMACOUNTTURN");
                    for tw in self.towers.iter().filter(|tw| !hold || tw.id != p && !(subs && tw.sub.as_ref().is_some_and(|s| !s.pet && Game::boss_child(s, p)))) {
                        let (dx, dy) = (at[0] - tw.pos[0], at[1] - tw.pos[1]);
                        if dx * dx + dy * dy <= r * r {
                            for &q in &left {
                                if !bg.magma_lost.iter().any(|l| (l.0, l.1) == (tw.id, q)) {
                                    bg.magma_lost.push((tw.id, q, now));
                                }
                            }
                        }
                    }
                }
            }
        }
        // (P-MAGMAEXIT: which of their sub-towers the pools' zones hold.)
        let Some(bg) = self.boss_game.as_ref().filter(|b| !b.magma.is_empty()) else { return };
        let Some(r) = bg.tier.as_ref().and_then(|t| t.first("FireballActionModel")).and_then(|m| m["magmaPoolRadius"].as_f64()) else { return };
        let pools: Vec<(u64, [f32; 2])> = bg.magma.iter().filter_map(|m| self.towers.iter().find(|t| t.id == m.0).map(|t| (t.id, t.pos))).collect();
        for tw in self.towers.iter_mut() {
            let Some(p) = tw.sub.as_ref().and_then(|s| pools.iter().find(|p| p.0 == s.parent)) else { continue };
            let (dx, dy) = (p.1[0] - tw.pos[0], p.1[1] - tw.pos[1]);
            let inside = dx * dx + dy * dy <= r as f32 * r as f32;
            tw.magma_in |= inside;
            tw.magma_out = !inside;
            tw.magma_timed &= inside || !tw.magma_in;
        }
    }

    /// FireballAction.Process / MoveFireballs (VERIFIED-DECOMP 58.2 @0x1813103c0): each fireball
    /// whose target is gone goes; within projectileSpeed of its target (squared) it hits
    /// (FireballTower @0x18130f870: the MagmaPoolMutator and the magma debuff for
    /// (int)(magmaPoolDuration x 60) frames, the TowerFreezeMutator for (int)(stunDuration x 60),
    /// sub-towers included, a paragon's as paragon mutators); else it moves projectileSpeed toward
    /// it. Recordings gaps_boss/blastapopoulos_dartling_050 (skulls at rt 941 and 1317, the
    /// throws stop to 1060 and 1444), dartling_500 (1504 / 1986: 1641, 2136), druid_005 (1253 /
    /// 2867: 1390, 3057): flight + 90 frames each. P-BLASTFIREBALL, RRBTD6_NO_BLASTFIREBALL.
    fn boss_fireballs_process(&mut self) {
        let Some(bg) = self.boss_game.as_mut() else { return };
        if bg.fireballs.is_empty() {
            return;
        }
        let Some(m) = bg.tier.as_ref().and_then(|t| t.first("FireballActionModel")).cloned() else { return };
        let f = |k: &str| m[k].as_f64().unwrap_or(0.0) as f32;
        let speed = f("projectileSpeed");
        let (stun, pool) = ((f("stunDuration") * 60.0) as i32, (f("magmaPoolDuration") * 60.0) as i32);
        let mut balls = std::mem::take(&mut bg.fireballs);
        let mut hits: Vec<u64> = Vec::new();
        balls.retain_mut(|(p, id)| {
            let Some(t) = self.towers.iter().find(|t| t.id == *id) else { return false };
            let (dx, dy) = (t.pos[0] - p[0], t.pos[1] - p[1]);
            let d2 = dx * dx + dy * dy;
            if d2 <= speed * speed {
                hits.push(*id);
                return false;
            }
            let d = d2.sqrt();
            *p = [p[0] + dx / d * speed, p[1] + dy / d * speed];
            true
        });
        // (FireballAction.FireballTower @0x18130f870: one of the model's sounds for each hit.)
        for _ in &hits {
            self.boss_sound(&m, None);
        }
        if let Some(b) = self.boss_game.as_mut() {
            b.fireballs = balls;
            let now = self.sim_elapsed as i64;
            b.magma_new.retain(|m| m.1 + 1 >= now);
            for &id in &hits {
                if !b.magma.iter().any(|m| m.0 == id) {
                    b.magma_new.push((id, now));
                }
                b.magma.retain(|m| m.0 != id);
                b.magma_lost.retain(|l| l.1 != id);
                b.magma.push((id, pool));
            }
        }
        // P-STUNCOUNTTURN: a mutator's frames count down in its own tower's turn (Mutable.ProcessMute / RemoveExpiredMutators,
        // VERIFIED-DECOMP 58.2 @0x181277070), so a tower newer than the boss counts one the frame it lands. Recording
        // gaps_boss/blastapopoulos_adora_l20 rt 1601: the Ball of Light fires a frame before Adora. RRBTD6_NO_STUNCOUNTTURN.
        let bseq = self.boss_game.as_ref().and_then(|b| b.current).and_then(|c| bloon_idx(&self.bloons, &self.bidx, c.0)).map(|k| self.bloons[k].cseq)
            .filter(|_| !env_flag!("RRBTD6_NO_STUNCOUNTTURN"));
        // P-FIREBALLSUBS: AddMutatorIncludeSubTowers (VERIFIED-DECOMP 58.2 @0x180d08150) skips only the child towers with
        // dontAddMutatorsFromParent (the Beast Handler's), not Etienne's drones (recording gaps_boss/
        // blastapopoulos_etienne_l20 rt 2236-2326). (And the Beast Handler's: P-STUNPET, gaps_boss/blastapopoulos_beast_050 rt 2653.)
        // RRBTD6_NO_FIREBALLSUBS.
        let old = env_flag!("RRBTD6_NO_FIREBALLSUBS");
        for id in hits {
            self.boss_syncs_drones(id);
            for t in 0..self.towers.len() {
                if self.towers[t].id == id || self.towers[t].sub.as_ref().is_some_and(|s| if old { s.parent == id && !s.pet } else { Game::boss_child(s, id) }) {
                    let beast = self.is_beast(t);
                    let sturdy = self.ignores_stun(t);
                    let tw = &mut self.towers[t];
                    // P-STUNCOUNTONCE: one whose turn is still to come this step (the boss ran inside another tower's) counts it
                    // then (recording gaps_boss/blastapopoulos_super_500 rt 557: both planes of the 5-0-0 fire again, not the
                    // second at 556). RRBTD6_NO_STUNCOUNTONCE.
                    let past = tw.stun_counted == self.sim_elapsed as u64 || env_flag!("RRBTD6_NO_STUNCOUNTONCE");
                    // VERIFIED-DECOMP P-BEASTFIRESTUN (BeastHandlerLeash.SyncMutators 58.2 @0x181027b40): a beast gets its stun in the handler's next turn,
                    // whatever its own age, and counts it once in its own turn of that frame. Recording cov_boss_blastapopoulos_t5__tmrec (TM
                    // lines): the handler 120 at rt 3317 and 119 at 3318, its bird, newer than the boss, 118. RRBTD6_NO_BEASTFIRESTUN.
                    let beast_only = tw.id != id && beast && !env_flag!("RRBTD6_NO_BEASTFIRESTUN");
                    let counted = if beast_only { past as i32 } else { (past && bseq.is_some_and(|b| tw.cseq > b)) as i32 + (tw.id != id && beast) as i32 };
                    let was_stunned = tw.boss_stun > 0.0 && !env_flag!("RRBTD6_NO_RESTUNPLANE");
                    tw.boss_stun_fx = m["towerStunEffect"].as_str().unwrap_or("").to_string();
                    if !sturdy {
                        tw.boss_stun = tw.boss_stun.dmax((stun - counted) as f32);
                    }
                    tw.magma_in = false;
                    tw.magma_timed = tw.id != id;
                    tw.magma_early = tw.id != id && bseq.is_some_and(|b| tw.cseq > b);
                    // HYPOTHESIS P-RESTUNPLANE: a fireball on a tower the overheat still stuns: no catch-up step for the tower's
                    // own plane (recording gaps_boss/blastapopoulos_ace_005 rt 1432); a sub-tower's makes one as it hits and one
                    // as its own 90 frames end (super_500 rt 808, 897). RRBTD6_NO_RESTUNPLANE.
                    if was_stunned && tw.sub.is_some() {
                        tw.stun_inner = (stun - counted) as f32;
                    }
                    // P-HITPLANEOLDER (P-BOSSPMOLDER's order, Simulation.Simulate 58.2 @0x180bf99d0): the plane of a tower older than the boss has
                    // moved by then, also when the boss's turn comes early here. Recording cov_bosses/cov_boss_blastapopoulos_elite_t4
                    // rt 1197: the Ace Paragon (834, boss 1418) catches up at 1198. RRBTD6_NO_HITPLANEOLDER.
                    let older = bseq.is_some_and(|b| tw.cseq < b) && !env_flag!("RRBTD6_NO_HITPLANEOLDER");
                    if let Some(a) = tw.air.as_mut().filter(|_| !was_stunned || tw.sub.is_some()) {
                        if older {
                            a.pm_switch_from = self.sim_elapsed as u64 + 1;
                        }
                        a.pm_switch = true;
                    }
                }
            }
        }
    }

    /// The magma debuff on tower `t` (MagmaPoolModel.MagmaMutator.Mutate, VERIFIED-DECOMP 58.2
    /// @0x181574a50: every weapon's rate x rateMultiplier, the tower's and each attack's range and
    /// each TravelStrait's lifespan + base x rangeMultiplier; cantBeStunned models untouched): on
    /// the tower a fireball hit and its sub-towers, and (MagmaPool.TowerEnter @0x181064350, a
    /// Zoned<Tower> of magmaPoolRadius) on every other tower within the pool while it is there.
    /// One mutator id, so once. P-BLASTFIREBALL.
    pub(super) fn boss_magma_debuff(&self, t: usize) -> Option<(f32, f32)> {
        let bg = self.boss_game.as_ref()?;
        // VERIFIED-DECOMP P-MAGMAPOOLTURN: P-MAGMAPOOLEND for a tower newer than the boss, whose turn comes after the boss's count: the pool's
        // zone, newer still, holds it in that frame too. Recording cov_bosses/cov_boss_blastapopoulos_t2 rt 1967: Etienne's UAV (805,
        // boss 641) picks its circle again at 1968, 900 after the pool's zone took it. RRBTD6_NO_MAGMAPOOLTURN.
        let ended: &[u64] = if bg.magma_ended.0 == self.sim_elapsed as u64 && !env_flag!("RRBTD6_NO_MAGMAPOOLTURN") && !env_flag!("RRBTD6_NO_MAGMAPOOLEND") { &bg.magma_ended.1 } else { &[] };
        if bg.magma.is_empty() && bg.magma_copies.is_empty() && ended.is_empty() {
            return None;
        }
        let m = bg.tier.as_ref()?.first("FireballActionModel")?;
        let f = |k: &str| m[k].as_f64().unwrap_or(0.0) as f32;
        let r = f("magmaPoolRadius");
        let tw = &self.towers[t];
        // P-MAGMAEND: the mutators' last frame is over before the towers' turn of that frame, which
        // the clone's boss_magma_tick comes after (recordings gaps_boss/blastapopoulos_{ace_500 rt
        // 3207, bomb_050 2488}: hit at 2307 / 1588, plain again 900 frames on). RRBTD6_NO_MAGMAEND.
        let over = (self.boss_ran != self.sim_elapsed && !env_flag!("RRBTD6_NO_MAGMAEND")) as i32;
        // P-MAGMAEXIT: MagmaPool.TowerExit (VERIFIED-DECOMP 58.2 @0x181064440) takes the same mutator id off a sub-tower
        // that leaves the pool, until it is back in (recording gaps_boss/blastapopoulos_adora_l20: the Ball of Light's
        // rate 5 within 30 of Adora, 3 beyond, from rt 1785). RRBTD6_NO_MAGMAEXIT.
        // (As its zone last ran: the weapon still waits at 1785, the throw is at 1786.)
        let left = tw.magma_in && !env_flag!("RRBTD6_NO_MAGMAEXIT");
        // VERIFIED-DECOMP P-MAGMAPOOLEND: the other towers in the pool are held by its Zoned<Tower> (MagmaPool.Initialise 58.2 @0x1810641a0,
        // TowerExit @0x181064440), which lets go after their turns of the last frame, as P-MAGMAPOOLNEXT has the first. Recording
        // cov_bosses/cov_boss_blastapopoulos_elite_t3: the Sniper hit at rt 1497 and the Tack Shooter beside it are both plain after 2397,
        // but the Tack's ability cooldown misses that frame (ready at 3838, not 3837). RRBTD6_NO_MAGMAPOOLEND.
        let late = !env_flag!("RRBTD6_NO_MAGMAPOOLEND");
        let on = bg.magma.iter().filter(|m| m.1 > over || late && m.1 > 0).copied().chain(ended.iter().map(|&id| (id, 0))).any(|(id, left_frames)| {
            let own = left_frames > over + self.boss_magma_early(t, id);
            // (P-MAGMAEXITALL: in the frame of the end itself still there, as P-MAGMAPOOLTURN.)
            if bg.magma_lost.iter().any(|l| l.0 == tw.id && l.1 == id && l.2 != self.sim_elapsed as u64) {
                return false;
            }
            own && tw.id == id
                || own && !left && tw.sub.as_ref().is_some_and(|s| if env_flag!("RRBTD6_NO_FIREBALLSUBS") { s.parent == id && !s.pet } else { Game::boss_child(s, id) && (env_flag!("RRBTD6_NO_MAGMAPETS") || !self.is_beast(t)) })
                || self.towers.iter().find(|o| o.id == id).is_some_and(|o| {
                    if left && tw.sub.as_ref().is_some_and(|s| s.parent == id) {
                        return own && !tw.magma_out;
                    }
                    // (The one it hit and its sub-towers have the mutator, not the zone's.)
                    if !own && (tw.id == id || tw.sub.as_ref().is_some_and(|s| Game::boss_child(s, id))) {
                        return false;
                    }
                    // VERIFIED-DECOMP P-MAGMAPOOLNEXT (MagmaPool.Initialise 58.2 @0x1810641a0 makes a Zoned<Tower>, whose own Process
                    // lets the towers in, as P-BLASTZONEFRAME): the other towers in the pool have it only after their turns of
                    // the frame after the hit. Recording cov_bosses/cov_boss_blastapopoulos_elite_t2 (ATR and W lines): the
                    // Skywarden hit at rt 1440 has its range cut at once, the Ace and the Dartling by it a frame later.
                    // RRBTD6_NO_MAGMAPOOLNEXT.
                    if bg.magma_new.iter().any(|m| m.0 == id && m.1 + 1 >= self.sim_elapsed as i64) && !env_flag!("RRBTD6_NO_MAGMAPOOLNEXT") {
                        return false;
                    }
                    let (dx, dy) = (o.pos[0] - tw.pos[0], o.pos[1] - tw.pos[1]);
                    dx * dx + dy * dy <= r * r
                })
        });
        let on = on || bg.magma_copies.iter().any(|m| m.0 == tw.id && m.1 > over);
        // P-MAGMAPETS (VERIFIED-DECOMP, as P-STUNPETS): the handler's mutator multiplies the rate of every weapon in its model, its
        // beasts' among them, which BeastHandlerLeash.UpdatedModel hands on, their ranges cut too (at 2908 and 3244 it passes
        // over the first Zebra 45.5 and 46.7 off for one within 33: 50 x 0.72). Not as its child tower as well. Recording
        // gaps_boss/blastapopoulos_beast_050: the Piranha throws every 112 frames, not 75, from 2572 on. RRBTD6_NO_MAGMAPETS.
        let via = tw.sub.as_ref().filter(|_| self.is_beast(t) && !env_flag!("RRBTD6_NO_MAGMAPETS"))
            .and_then(|s| self.towers.iter().position(|o| o.id == s.parent))
            .is_some_and(|p| p != t && self.boss_magma_debuff(p).is_some());
        if via {
            let rate = f("rateMultiplier");
            // VERIFIED-DECOMP P-MAGMAPETONCE (BeastHandlerLeash.SyncMutators 58.2 @0x181027b40 skips what HasMutator @0x181276930 finds, the same
            // object: MagmaPoolModel.get_Mutator @0x1815756e0 makes one): once, also when the beast stands in the pool itself. Recording
            // cov_bosses/cov_boss_blastapopoulos_elite_t4 rt 1775: the Alchemist is hit, the Beast Handler 16 and its Giganto 24 from it; the
            // Giganto's W line goes from 75 to 112 frames, its range from 46 to 36. RRBTD6_NO_MAGMAPETONCE.
            return Some((if on && env_flag!("RRBTD6_NO_MAGMAPETONCE") { rate * rate } else { rate }, f("rangeMultiplier")));
        }
        on.then(|| (f("rateMultiplier"), f("rangeMultiplier")))
    }

    /// VERIFIED-DECOMP P-MAGMAOWNPLANE: whether tower `t` still has the mutator that makes its own magma pool. FireballTower (58.2 @0x18130f870) puts
    /// it on beside the slow-down, for as long, and a pool's TowerExit takes only the slow-down off; as it runs out (RemoveExpiredMutators
    /// @0x181277070, ApplyMutation) the tower's plane finds its supplier again. Both go in one frame, so `over` as boss_magma_debuff. Recording
    /// cov_bosses/cov_boss_blastapopoulos_elite_t4 rt 2618: the Ace Paragon, hit at 1718, its slow-down gone at 2141. RRBTD6_NO_MAGMAOWNPLANE.
    pub(super) fn boss_magma_own(&self, t: usize) -> bool {
        let over = (self.boss_ran != self.sim_elapsed && !env_flag!("RRBTD6_NO_MAGMAEND")) as i32;
        self.boss_game.as_ref().is_some_and(|b| b.magma.iter().any(|m| {
            // (A sub-tower has no pool of its own: only the slow-down, while no pool's TowerExit has taken it off. gaps_boss/blastapopoulos_etienne_l20:
            // the UAV made after the hit flies on at 3137.)
            let child = || self.boss_magma_child(t, m.0) && self.towers[t].magma_timed && !b.magma_lost.iter().any(|l| (l.0, l.1) == (self.towers[t].id, m.0));
            (m.0 == self.towers[t].id || child()) && m.1 > over + self.boss_magma_early(t, m.0)
        }))
            && !env_flag!("RRBTD6_NO_MAGMAOWNPLANE")
    }

    /// VERIFIED-DECOMP P-MAGMACOUNTTURN: the two mutators a fireball gives a sub-tower of the tower it hits (AddMutatorIncludeSubTowers 58.2
    /// @0x180d08150) run out in its own turn (Mutable.RemoveExpiredMutators @0x181277070): one newer than the boss counts the frame of the hit too
    /// (P-STUNCOUNTTURN), so it is a frame ahead of its tower; and as for the tower (P-MAGMAOWNHOLD), neighbours' pools keep it slowed. Recording
    /// x_boss_blastapopoulos_elite (ATR and PM lines): the Temple hit at rt 1444 inside three other pools, its planes find their path again at
    /// 2344, the Ace in its pool at 2346; the Temple and its planes have their range back at 2360, with the next pool's end.
    /// RRBTD6_NO_MAGMACOUNTTURN.
    fn boss_magma_child(&self, t: usize, id: u64) -> bool {
        !env_flag!("RRBTD6_NO_MAGMACOUNTTURN") && !self.is_beast(t) && self.towers[t].sub.as_ref().is_some_and(|s| Game::boss_child(s, id))
    }

    /// The frames the fireball's mutators of tower `id` are ahead of it on its sub-tower `t` (P-MAGMACOUNTTURN).
    fn boss_magma_early(&self, t: usize, id: u64) -> i32 {
        (self.towers[t].magma_early && self.boss_magma_child(t, id)) as i32
    }

    /// Tower `t` is a Beast Handler's beast (whose model its handler's hands on), not another tower's "pet" (Etienne's drones).
    fn is_beast(&self, t: usize) -> bool {
        let tw = &self.towers[t];
        tw.sub.as_ref().is_some_and(|s| s.pet) && self.def_kind(tw.def) == "BeastHandler"
    }

    /// P-UCAVMAGMA: UCAV.Activate / Deactivate (VERIFIED-DECOMP 58.2 @0x1811a1af0, @0x1811a29c0) give the plane they make the
    /// parent's mutators that go to sub-towers, each with its whole length again (INFERRED: TimedMutator +0x18). Recording
    /// gaps_boss/blastapopoulos_etienne_l20: Etienne hit at rt 2237, his UCAV back at 2834, slowed past 3137 to the end (3600).
    /// RRBTD6_NO_UCAVMAGMA.
    pub(super) fn boss_magma_copy(&mut self, parent: u64, to: u64) {
        let Some(bg) = self.boss_game.as_mut().filter(|b| b.magma.iter().any(|m| m.0 == parent)) else { return };
        if env_flag!("RRBTD6_NO_UCAVMAGMA") {
            return;
        }
        let Some(secs) = bg.tier.as_ref().and_then(|t| t.first("FireballActionModel")).and_then(|m| m["magmaPoolDuration"].as_f64()) else { return };
        bg.magma_copies.push((to, (secs as f32 * 60.0) as i32));
    }

    /// VERIFIED-DECOMP P-MAGMAPOOLAGAIN: MagmaPool.TowerEnter (58.2 @0x181064350) puts the debuff's mutator on every tower its zone
    /// takes in, one that has it already too, and Mutable.AddMutator (@0x181275420) goes on to ApplyMutation all the same, so a plane
    /// finds its supplier again (P-PLANEREPUT). How many neighbours' pools hold tower `t` (from the frame of P-MAGMAPOOLNEXT on).
    /// Recording cov_bosses/cov_boss_blastapopoulos_elite_t4: the Ace Paragon is hit at rt 1197, towers 26 and 28 from it after
    /// that; its plane catches up at 1198, 1220 and 1242. RRBTD6_NO_MAGMAPOOLAGAIN.
    pub(super) fn boss_magma_pools(&self, t: usize) -> u32 {
        let Some(bg) = self.boss_game.as_ref().filter(|b| !b.magma.is_empty()) else { return 0 };
        if env_flag!("RRBTD6_NO_MAGMAPOOLAGAIN") {
            return 0;
        }
        let Some(r) = bg.tier.as_ref().and_then(|t| t.first("FireballActionModel")).and_then(|m| m["magmaPoolRadius"].as_f64()) else { return 0 };
        let (r, tw, now) = (r as f32, &self.towers[t], self.sim_elapsed as i64);
        bg.magma.iter().filter(|m| m.1 > 0 && m.0 != tw.id && !tw.sub.as_ref().is_some_and(|s| Game::boss_child(s, m.0)) && !bg.magma_new.iter().any(|n| n.0 == m.0 && n.1 + 1 >= now))
            .filter(|m| self.towers.iter().find(|o| o.id == m.0).is_some_and(|o| {
                let (dx, dy) = (o.pos[0] - tw.pos[0], o.pos[1] - tw.pos[1]);
                dx * dx + dy * dy <= r * r
            }))
            .count() as u32
    }

    /// HYPOTHESIS P-UCAVSUPPORTPICK: while a fireball stuns a UCAV its own support holds nothing: off it 2 frames after the hit, back a
    /// frame after the stun, and its plane finds its path again both times (recording gaps_boss/blastapopoulos_etienne_l20 rt 2239
    /// and 2327, hit at 2237, throwing again at 2326; the Temple's planes, without a support, don't: super_500 rt 702).
    /// RRBTD6_NO_UCAVSUPPORTPICK.
    /// VERIFIED-DECOMP P-STUNNEDNOZONE, the reason: Support.Filter (58.2 @0x1810cfab0) refuses a tower that is suspended (+0xbc), so a stunned
    /// plane leaves every support's zone, whoever gives it. Recording vq5c_Blastapopoulos: the golden planes of a temple with support
    /// sacrifices, hit at rt 2687, find their path again at 2689 (and as the stun ends, 2806, once). Not for the
    /// zones of its own, stunned temple: those let go as the stun begins (TowerSuspendedStateChanged @0x1810d0160): gaps_boss/blastapopoulos_super_500
    /// rt 629, one pick. RRBTD6_NO_STUNNEDNOZONE: its own support only.
    pub(super) fn boss_magma_support_pick(&self, t: usize) -> bool {
        let Some(bg) = self.boss_game.as_ref().filter(|b| !b.magma.is_empty()) else { return false };
        let Some(s) = self.towers[t].sub.as_ref().filter(|s| !env_flag!("RRBTD6_NO_UCAVSUPPORTPICK") && s.spec.drone.is_none()) else { return false };
        let Some(m) = bg.tier.as_ref().and_then(|t| t.first("FireballActionModel")) else { return false };
        let frames = |k: &str| (m[k].as_f64().unwrap_or(0.0) as f32 * 60.0) as i32;
        let (pool, stun) = (frames("magmaPoolDuration"), frames("stunDuration"));
        let zoned = || !env_flag!("RRBTD6_NO_STUNNEDNOZONE") && self.towers[t].air.as_ref().and_then(|a| a.pm_zones.as_ref()).is_some_and(|z| z.2.iter().any(|x| x.1 == 0 && !x.0.starts_with(&format!("\u{1}{} ", s.parent))));
        let own = self.tier(t).is_some_and(|tr| !tr.supports.is_empty());
        bg.magma.iter().any(|m| m.0 == s.parent && m.1 <= pool - 2 && m.1 > pool - stun && (own || zoned()))
    }

    /// Whether the damage zones of tower `t`, hit by a fireball, hold no bloon this frame (P-MAGMAZONE). The zones run
    /// before the boss's Process and the tower's own count, so 1 left is the last frame of either.
    pub(super) fn boss_magma_zone_off(&self, t: usize) -> bool {
        let Some(bg) = self.boss_game.as_ref().filter(|b| !b.magma.is_empty()) else { return false };
        let ran = (self.boss_ran == self.sim_elapsed) as i32;
        bg.magma.iter().any(|m| m.0 == self.towers[t].id && (self.towers[t].boss_stun > 1.0 || m.1 + ran == 1)) && !env_flag!("RRBTD6_NO_MAGMAZONE")
    }

    /// P-PARAGONZONE: whether tower `tw` became a Paragon inside the zones of a boss made at round time `born`, so lost them.
    fn boss_zone_shed(&self, tw: &Tower, born: i64) -> bool {
        let since = self.sim_elapsed as i64 - tw.paragon_first as i64;
        tw.paragon.is_some() && since > 0 && self.round_clock - since > born + 2
    }

    /// The current boss's AbilityCooldownZoneModel.multiplier (P-BLASTCOOLDOWN): every tower's
    /// abilities' cooldownSpeedScale + multiplier while the boss is out (CooldownMutator.Mutate,
    /// VERIFIED-DECOMP 58.2 @0x1814be720 through set_CooldownSpeedScale @0x1815ba850).
    pub(super) fn boss_cooldown_debuff(&self, t: usize) -> f32 {
        if env_flag!("RRBTD6_NO_BLASTCOOLDOWN") {
            return 0.0;
        }
        let Some(bg) = self.boss_game.as_ref() else { return 0.0 };
        let Some((id, born)) = bg.current else { return 0.0 };
        // VERIFIED-DECOMP P-PARAGONCOOLZONE: as P-PARAGONZONE, AbilityCooldownZone.AddDebuff (58.2 @0x1813041a0) putting it on a
        // Paragon with AddParagonMutator only as it enters. Recording cov_bosses/cov_boss_blastapopoulos_t5: the Druid and Ice
        // Paragons bought at rt 10 use their abilities every 316 frames and at 3180, the other towers' run at 1 / 1.3.
        // RRBTD6_NO_PARAGONCOOLZONE.
        if self.boss_zone_shed(&self.towers[t], born) && !env_flag!("RRBTD6_NO_PARAGONCOOLZONE") {
            return 0.0;
        }
        // P-COOLZONESTART: the Zoned<Tower> its Attatched makes first runs the frame after the boss is
        // made, after the towers' Processes, so one of their frames goes by without it (recordings
        // gaps_boss/blastapopoulos_{sub,boomerang,wizard}_050: used at 979, not 980; glue / alch_050 still 871).
        // RRBTD6_NO_COOLZONESTART.
        if !env_flag!("RRBTD6_NO_COOLZONESTART") && bloon_idx(&self.bloons, &self.bidx, id).is_some_and(|k| self.sim_elapsed < self.bloons[k].born / 4 + 1) {
            return 0.0;
        }
        bg.tier.as_ref().and_then(|t| t.first("AbilityCooldownZoneModel")).and_then(|m| m["multiplier"].as_f64()).map_or(0.0, |v| v as f32)
    }

    /// ApplyTowerSetImmunity at index `k`: GetCurrentImmunity (VERIFIED-DECOMP 58.2 @0x181364380;
    /// not Boss Rush) is the model's immunities[k] value, 0 past the end; Bloon.TowerSetImmunity
    /// takes it. P-BOSSSETIMMUNE, RRBTD6_NO_BOSSSETIMMUNE.
    fn boss_set_immunity(&mut self, k: usize, a: &serde_json::Value) {
        let v = a["immunities"].as_array().and_then(|l| l.get(k)).and_then(|e| e["v"].as_u64()).unwrap_or(0) as u32;
        if let Some(bg) = self.boss_game.as_mut() {
            bg.immunity = (k, v);
        }
    }

    /// Bloon.PreCheckDamageOutcome's tower-set test (VERIFIED-DECOMP 58.2 @0x1812f3d20, as
    /// IsImmuneByTowerSet @0x1812f2ab0): with a TowerSetImmunity, a hit by a projectile whose tower
    /// set (Projectile +0x1c0) contains it and equals it, with damage above 0, is an immune hit
    /// (recording x_boss_dreadbloon: the Primary Dart, Bomb and Ice Monkeys do nothing to it in
    /// phase 1, Super Brittle only goes on at rt 341). Armour or not.
    pub(super) fn boss_set_immune(&self, id: u64, tower: u64) -> bool {
        self.boss_set_immune_of(id, tower, false)
    }

    /// `boss_set_immune` for a shot. VERIFIED-DECOMP P-SHOTTOWERSET (Bloon.PreCheckDamageOutcome 58.2 @0x1812f3d20 reads the Projectile's own
    /// tower set, +0x1c0): it stays when the tower goes. Recording cov_bosses/cov_boss_dreadbloon_elite_t5 rt 4284: a sentry's shot of 4277,
    /// the sentry gone at 4283, is destroyed on the Dreadbloon. RRBTD6_NO_SHOTTOWERSET.
    pub(super) fn boss_set_immune_shot(&self, id: u64, tower: u64) -> bool {
        self.boss_set_immune_of(id, tower, !env_flag!("RRBTD6_NO_SHOTTOWERSET"))
    }

    fn boss_set_immune_of(&self, id: u64, tower: u64, gone: bool) -> bool {
        if env_flag!("RRBTD6_NO_BOSSSETIMMUNE") {
            return false;
        }
        let Some(bg) = self.boss_game.as_ref() else { return false };
        let imm = if bg.current.is_some_and(|c| c.0 == id) { bg.immunity.1 } else { bg.set_immune.get(&id).copied().unwrap_or(0) };
        if imm == 0 {
            return false;
        }
        let set = match self.towers.iter().position(|t| t.id == tower) {
            Some(t) => self.tier(t).map_or(0, |t| t.set),
            None if gone => bg.tower_sets.1.get(&tower).copied().unwrap_or(0),
            None => 0,
        };
        set & imm == imm && set == imm
    }

    /// Tower.ShowTowerEffect (VERIFIED-DECOMP 58.2 @0x180d15340), from Bloon.PreCheckDamageOutcome (@0x1812f3d20): GameData's
    /// towerEffectText over the tower for 1 s, "Immune" for the boss's tower set, "Resist" for a Rock bloon (DreadRockBloon) its
    /// damage comes to nothing on; the next no sooner than 60 steps on. Display only.
    pub(super) fn tower_says(&mut self, tower: u64, word: &str) {
        let now = self.sim_elapsed as u64;
        if self.tower_word.get(&tower).is_some_and(|&t| now < t) {
            return;
        }
        let Some(t) = self.towers.iter().position(|t| t.id == tower) else { return };
        self.text_fx.push((self.towers[t].pos, "TextFloatGeneric".into(), word.into(), 1.0, self.tower_height(t)));
        self.tower_word.insert(tower, now + 60);
    }

    /// The damage Bloon.PreCheckDamageOutcome's tower-set test sees is Damage.Collide's, after the
    /// projectile's DamageModifiers: a 0-damage shot with a tag bonus on this bloon counts (recording
    /// gaps_boss/dreadbloon_dartling_050 rt 532: shot 1164, damage 0 + 450 Moabs, meets the
    /// Military-immune Dreadbloon and is gone at pierce 20). P-SETIMMUNEMOD,
    /// RRBTD6_NO_SETIMMUNEMOD.
    pub(super) fn boss_set_hurts(&self, spec: &crate::data::Proj, tags: &[String]) -> bool {
        spec.damage > 0.0
            || (!env_flag!("RRBTD6_NO_SETIMMUNEMOD")
                && spec.tag_mods.iter().filter(|m| tag_match(tags, m)).fold(spec.damage, |d, m| d * m.mult + tag_add(tags, m)) > 0.0)
    }

    /// Bloon.PreCheckDamageOutcome's property mask (VERIFIED-DECOMP 58.2 @0x1812f3d20): with armour,
    /// the last layer's properties, not the model's (the Dreadbloon's Lead, 1, gone while armoured:
    /// recording x_boss_dreadbloon, the armour breaks at rt 283 after its sharp hits counted).
    /// WillDamageBloon (@0x1812f66c0) keeps the model's. P-BOSSARMOUR.
    pub(super) fn boss_hit_props(&self, id: u64, props: u32) -> u32 {
        if env_flag!("RRBTD6_NO_BOSSARMOUR") || !self.boss_armoured(id) {
            return props;
        }
        self.boss_game.as_ref().and_then(|b| b.armour.last()).map_or(props, |l| l.props)
    }

    /// `boss_hit_props` of bloon `i` for a DamageOverTime's tick (P-ARMOURDOTPROPS).
    pub(super) fn dot_props(&self, i: usize) -> u32 {
        let b = &self.bloons[i];
        let props = b.properties(&self.defs[b.kind]);
        if env_flag!("RRBTD6_NO_ARMOURDOTPROPS") { props } else { self.boss_hit_props(b.id, props) }
    }

    /// Spawner.AddEmissions for a boss action: one emission of `kind` due at round frame `due`
    /// (Spawner.Process makes it once its time <= the round's elapsed frames), its bloon getting
    /// TowerSetImmunity `imm`. `n` is its emission index: its place in the AddEmissions call's list
    /// (`emission_path`).
    fn boss_emit(&mut self, due: u32, kind: usize, imm: u32, n: u32) {
        let kind = self.minion_kind(kind);
        let Some(bg) = self.boss_game.as_mut() else { return };
        bg.emit_seq += 1;
        let seq = bg.emit_seq;
        bg.emit_imm.push((due, seq, kind, imm));
        #[cfg(test)]
        if env_flag!("DBGROCK") {
            eprintln!("DBGROCK emit step {} rt {} due {due} frame {} active {}", self.sim_elapsed, self.round_clock, self.round_frame, self.round_active);
        }
        // (Due already: this frame's spawns, made after the collisions as the Spawner's are.)
        if due <= self.round_frame {
            let path = self.emission_path(super::BOSS_EMIT_IDX + n.min(0x7fff), kind);
            self.frame_spawns.push((kind, path));
            return;
        }
        // (Spawner.AddEmissions (VERIFIED-DECOMP 58.2 @0x1812b14c0) appends to the round's emission
        // list, so a round emission due the same frame goes first: recording x_boss_dreadbloon rt
        // 604, the round's Black before the rock. `BOSS_EMIT_IDX` sorts after every round index;
        // its spawn path goes by its place in the pack. P-BOSSROCKS.)
        let idx = if env_flag!("RRBTD6_NO_BOSSROCKS") { 0 } else { super::BOSS_EMIT_IDX + n.min(0x7fff) };
        self.pending.push((due, kind, idx));
        self.pending.sort_by_key(super::pending_key);
    }

    /// The path of a Spawner emission of `kind` with queue index `idx` (Spawner.Emit: the
    /// spawnJunction's SpawnRoute(round, max(emissionIndex, 0), model)). P-BOSSEMITPATH: a boss
    /// action's too. AddEmissions (VERIFIED-DECOMP 58.2 @0x1812b14c0) numbers its list from its
    /// startIndex, 0 for every caller, and SpawnInitialPack (@0x181377950) sends the pack as one
    /// list: rock k has index k, a later single rock 0. RRBTD6_NO_BOSSEMITPATH: the first path.
    pub(super) fn emission_path(&self, idx: u32, kind: usize) -> u8 {
        let mut n = idx;
        if idx >= super::BOSS_EMIT_IDX {
            if env_flag!("RRBTD6_NO_BOSSEMITPATH") {
                return self.spawn_tracks.first().copied().unwrap_or(0) as u8;
            }
            n = (idx - super::BOSS_EMIT_IDX) & !super::BOSS_EMIT_OLD;
        }
        // P-EMITROUNDROUTE: Splitter.SpawnRout takes the emission's own round; Apopalypse sends the next one
        // while the current one's bloons are out (recording update58/md_apopalypse_ravine rt 1633: round 31's
        // Rainbow on Ravine's other path). RRBTD6_NO_EMITROUNDROUTE.
        let round = if self.apopalypse && !env_flag!("RRBTD6_NO_EMITROUNDROUTE") { self.emit_round } else { self.round };
        // P-RULEISBOSS: Bloonarius Prime's boss rule reads isBoss, so a Dreadbloon rock takes the round's path
        // (recording cov_bosses/cov_boss_dreadbloon_t4 rt 382). RRBTD6_NO_RULEISBOSS.
        let d = &self.defs[kind];
        let boss = d.is_boss || (env_flag!("RRBTD6_NO_RULEISBOSS") && d.tags.iter().any(|t| t == "Boss"));
        let routed = self.spawn_route.as_ref().and_then(|r| r.route_boss(n as i32, round as i32, &d.tags, boss));
        // (Blimps, bosses and what bosses throw as rocks keep a steady way: only small bloons weave and cut.)
        let steady = d.is_moab || d.tags.iter().any(|t| t == "Moabs" || t == "Boss");
        if let Some(p) = self.stray_path(n, steady, boss) { return p; }
        routed.or_else(|| self.spawn_tracks.get(n as usize % self.spawn_tracks.len().max(1)).copied()).unwrap_or(0) as u8
    }

    /// P-ROUNDBOSSEMIT: the boss emissions still queued as a round starts, due in its own frames.
    pub(super) fn boss_emit_carry(&mut self) -> Vec<(u32, usize, u32)> {
        if self.boss_game.is_none() || env_flag!("RRBTD6_NO_ROUNDBOSSEMIT") {
            return Vec::new();
        }
        let (at, frame) = self.round_clock_at;
        let gone = frame as u64 + self.sim_elapsed.saturating_sub(at);
        let left = |due: u32| (due as u64).saturating_sub(gone) as u32;
        #[cfg(test)]
        if env_flag!("DBGROCK") {
            eprintln!("DBGROCK carry step {} rt {} at {at} frame {frame} gone {gone} now {} queued {:?}", self.sim_elapsed, self.round_clock, self.round_frame,
                self.pending.iter().filter(|p| p.2 >= super::BOSS_EMIT_IDX).map(|p| p.0).collect::<Vec<_>>());
        }
        if let Some(bg) = self.boss_game.as_mut() {
            for e in &mut bg.emit_imm {
                e.0 = left(e.0);
            }
        }
        let old = if env_flag!("RRBTD6_NO_EMITROUND") { 0 } else { super::BOSS_EMIT_OLD };
        self.pending.iter().filter(|p| p.2 >= super::BOSS_EMIT_IDX).map(|&(due, kind, idx)| (left(due), kind, idx | old)).collect()
    }

    /// A bloon the Spawner made (bloon `j`): if a boss emission of its kind was due, it takes that
    /// emission's TowerSetImmunity (BloonEmissionModel +0x44).
    pub(super) fn boss_emitted(&mut self, j: usize) {
        let (id, kind) = (self.bloons[j].id, self.bloons[j].kind);
        let Some(bg) = self.boss_game.as_mut() else { return };
        let Some(k) = bg.emit_imm.iter().enumerate().filter(|(_, e)| e.2 == kind).min_by_key(|(_, e)| (e.0, e.1)).map(|(k, _)| k) else { return };
        let (_, _, _, imm) = bg.emit_imm.remove(k);
        if imm != 0 {
            bg.set_immune.insert(id, imm);
        }
    }

    /// SpawnBloonsUntilArmourBreaksAction.Process (VERIFIED-DECOMP 58.2 @0x181377760) while
    /// isSpawningBloons: framesToNextSpawn counts down, and at 0 one emission of bloonType goes to
    /// the Spawner (immunity: the boss's with inheritImmunityFromParent, else none) and
    /// framesToNextSpawn = (int)(timeBetweenSpawns x 60) (recording x_boss_dreadbloon: a rock the
    /// frame after the skull's pack, rt 287). OnArmourBroken stops it (`boss_armour_damage`).
    fn boss_rock_process(&mut self) {
        if env_flag!("RRBTD6_NO_BOSSROCKS") {
            return;
        }
        let Some(bg) = self.boss_game.clone() else { return };
        let Some(tier) = bg.tier.as_ref() else { return };
        for (n, &(ai, on, frames)) in bg.rock_spawn.iter().enumerate() {
            if !on {
                continue;
            }
            if frames > 0 {
                self.boss_game.as_mut().unwrap().rock_spawn[n].2 = frames - 1;
                continue;
            }
            let a = &tier.behaviors[ai];
            let Some(&kind) = a["bloonType"].as_str().and_then(|s| self.by_name.get(s)) else { continue };
            let imm = if a["inheritImmunityFromParent"] == true { bg.immunity.1 } else { 0 };
            let due = self.round_frame + 1;
            self.boss_emit(due, kind, imm, 0);
            self.boss_game.as_mut().unwrap().rock_spawn[n].2 = (a["timeBetweenSpawns"].as_f64().unwrap_or(0.0) as f32 * 60.0) as i32;
        }
    }

    /// Whether bloon `id` is the boss with armour on (Bloon.get_HasArmour).
    pub(super) fn boss_armoured(&self, id: u64) -> bool {
        self.boss_game.as_ref().is_some_and(|b| !b.armour.is_empty()) && self.boss_armour_owner() == Some(id)
    }

    /// Bloon.ExecuteDamageTask / RecieveDamage with armour on (VERIFIED-DECOMP 58.2 @0x1812f1020 /
    /// @0x1812f43d0): GetModifiedBloonDamage (@0x1812f1a10) skips the bloon behaviours' modifiers
    /// (the skull cap, DamageReduction), then each of the hitting projectile's
    /// DamageModifierForTag models whose tags meet the layer's (CalculateExtraTagDamageForArmour
    /// @0x1812ef460: mustIncludeAllTags needs all of them, else any; x damageMultiplier when above 1,
    /// + damageAddative when above 0, on the running total) adds to it. The damage comes off the
    /// last layer's armour, not health, and no HealthPercentTrigger runs; at or past what's left the
    /// layer goes (the excess is lost) and OnArmourBroken fires: GenerateArmourAction's handler
    /// (@0x181368d40) takes the slow mutator off. Returns true when the armour took the hit.
    pub(super) fn boss_armour_damage(&mut self, i: usize, dmg: i32) -> bool {
        let id = self.bloons[i].id;
        if env_flag!("RRBTD6_NO_BOSSARMOUR") || !self.boss_armoured(id) {
            return false;
        }
        let mods = std::mem::take(&mut self.armour_mods);
        // VERIFIED-DECOMP P-ARMOURINSIGHT: IncreaseDamageFromAllTypes.GetModifiedDamage (58.2 @0x181353950), the Sniper Paragon's
        // Insights, adds nothing to a bloon with armour on; GetModifiedBloonDamage (@0x1812f1a10) keeps only what is on the bloon's
        // model (+0xd4). Recording cov_bosses/cov_boss_dreadbloon_elite_t5 rt 271..711: every tower's hit on the armour is 5 less,
        // and it breaks at 743, not 711. RRBTD6_NO_ARMOURINSIGHT.
        let insight = if env_flag!("RRBTD6_NO_ARMOURINSIGHT") { 0.0 } else { self.bloons[i].insight_damage() };
        let dmg = dmg.min((dmg - insight as i32).max(0));
        let bg = self.boss_game.as_mut().unwrap();
        let layer = bg.armour.last_mut().unwrap();
        let mut d = dmg as f32;
        for m in &mods {
            let want: Vec<&str> = m.tag.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
            if m.all && !want.iter().all(|w| layer.tags.iter().any(|t| t == w)) {
                continue;
            }
            if layer.tags.iter().any(|t| want.contains(&t.as_str())) {
                let mut v = d;
                if m.mult > 1.0 {
                    v *= m.mult;
                }
                if m.add > 0.0 {
                    v += m.add;
                }
                d += v - d;
            }
        }
        let d = d as i32;
        // P-ARMOURTALLY: RecieveDamage (VERIFIED-DECOMP 58.2 @0x1812f43d0) sets damageResult's
        // damage (+0x24) and nonRegrowDamage (+0x2c) to what the armour took, so AddCorvusMana gives
        // it (recording gaps_boss/dreadbloon_corvus_l20 rt 401: +41 besides two Blacks' 22).
        // RRBTD6_NO_ARMOURTALLY.
        let took = d.min(layer.hp).max(0) as u64;
        let broke = d >= layer.hp;
        if d < layer.hp {
            layer.hp -= d;
        } else {
            bg.armour.pop();
            // (SpawnBloonsUntilArmourBreaksAction.OnArmourBroken: StopSpawningBloons.)
            bg.rock_spawn.iter_mut().for_each(|r| r.1 = false);
            self.bloons[i].effects.retain(|e| &*e.id != "Armour:WeightIncrease");
            self.diamond_shield_broken();
        }
        // CreateSoundOnDamageArmourModel / CreateSoundOnBreakArmourModel.
        if broke || took > 0 {
            self.boss_armour_sound(self.bloons[i].kind, broke);
        }
        if !env_flag!("RRBTD6_NO_ARMOURTALLY") {
            self.damage_tally += took;
            // (This hit's own: the armour returns before Bloon.Damage's reset. Same recording rt 404: +2, not +24.)
            self.hit_nr_damage = took;
        }
        true
    }

    /// Bloon.Damage's BloonBehavior.GetModifiedDamage pass on the boss: each HealthPercentTrigger in
    /// turn (see boss_logic::HealthTrigger::modified_damage). Switch RRBTD6_NO_BOSSFALLTHROUGH.
    pub(super) fn boss_modified_damage(&self, i: usize, dmg: i32, zero: bool) -> i32 {
        if env_flag!("RRBTD6_NO_BOSSFALLTHROUGH") {
            return dmg;
        }
        let Some(bg) = self.boss_game.as_ref() else { return dmg };
        let health = self.bloons[i].hp as i32;
        // DamageReduction.GetModifiedDamage (VERIFIED-DECOMP 58.2 @0x1813245e0): the damage less
        // DamageReductionModel.amount, nothing off with armour on (get_HasArmour); in the model's
        // behaviour order, before its HealthPercentTrigger (recording x_boss_dreadbloon_elite rt 293:
        // a Sun Temple bolt's 80 + Cripple MOAB's 5 takes 84 off DreadbloonElite1, amount 1).
        // P-BOSSDMGREDUCE, RRBTD6_NO_BOSSDMGREDUCE.
        // (Of a hit of 0 only a DamageModel's, `zero` (P-BOSSZEROHIT): recording x_boss_dreadbloon_elite rt 385, the Bloon
        // Crush bombs' 0 hits, no DamageModel, leave the boss's health as it is.)
        let reduce = if env_flag!("RRBTD6_NO_BOSSDMGREDUCE") || dmg <= 0 && !zero || self.boss_armoured(self.bloons[i].id) {
            0.0
        } else {
            bg.tier.iter().flat_map(|t| t.behaviors.iter()).filter(|b| b["type"] == "DamageReductionModel").filter_map(|b| b["amount"].as_f64()).sum::<f64>() as f32
        };
        let mark = self.boss_mark(i, dmg);
        let mut d = dmg as f32 - mark - reduce;
        let mut cut = false;
        for t in &bg.triggers {
            cut |= t.cuts(health, d);
            d = t.modified_damage(health, d);
        }
        (if cut { d } else { d + mark }) as i32
    }

    /// VERIFIED-DECOMP P-MARKAFTERSKULL: of a hit's damage, what the Sniper Paragon's Insights added. Bloon.GetModifiedBloonDamage (58.2
    /// @0x1812f1a10) asks the behaviours in turn until one cuts the hit: HealthPercentTrigger.GetModifiedDamage (@0x1813522e0), on the boss
    /// from the start, weighs it without the + 5, which IncreaseDamageFromAllTypes (@0x181353950) then adds only to a hit that wasn't cut
    /// (P-CAPINSIGHT the same). Recording vq5c_Lych rt 3626: 28 + 5 on 349890 leaves 349857, past the skull at 349860.
    /// RRBTD6_NO_MARKAFTERSKULL.
    fn boss_mark(&self, i: usize, dmg: i32) -> f32 {
        let mark = if env_flag!("RRBTD6_NO_MARKAFTERSKULL") || self.boss_armoured(self.bloons[i].id) { 0.0 } else { self.bloons[i].insight_damage() };
        if dmg as f32 >= mark { mark } else { 0.0 }
    }

    /// VERIFIED-DECOMP P-ROCKREDUCED: Bloon.PreCheckDamageOutcome (58.2 @0x1812f3d20): a hit on a bloon with the Rock tag
    /// (BloonModel.Tag bit 0x80: the Dreadbloon, its rocks) whose GetModifiedBloonDamage is 0 or less is immune, with
    /// destroyProjectile set, as the tower-set branch's. Recording cov_bosses/cov_boss_dreadbloon_t2 rt 614: the Ace 0-1-5's
    /// pineapple blast (damage 1, reduction 1) is gone at pierce 31, its BombExplosion (5) lives on. RRBTD6_NO_ROCKREDUCED.
    pub(super) fn boss_reduced_away(&self, i: usize, dmg: f32) -> bool {
        let b = &self.bloons[i];
        dmg > 0.0
            && self.boss_game.as_ref().is_some_and(|g| g.current.is_some_and(|c| c.0 == b.id))
            && self.defs[b.kind].tags.iter().any(|t| t == "Rock")
            && !env_flag!("RRBTD6_NO_ROCKREDUCED")
            && self.boss_modified_damage(i, dmg.round_ties_even() as i32, false) <= 0
    }

    /// Whether a HealthPercentTrigger cut this hit in GetModifiedBloonDamage's pass (it stops the
    /// pass, so the OverheatTrigger after it adds no heat).
    pub(super) fn boss_damage_cut(&self, i: usize, dmg: i32) -> bool {
        let Some(bg) = self.boss_game.as_ref() else { return false };
        let health = self.bloons[i].hp as i32;
        let reduce = if env_flag!("RRBTD6_NO_BOSSDMGREDUCE") || dmg <= 0 || self.boss_armoured(self.bloons[i].id) {
            0.0
        } else {
            bg.tier.iter().flat_map(|t| t.behaviors.iter()).filter(|b| b["type"] == "DamageReductionModel").filter_map(|b| b["amount"].as_f64()).sum::<f64>() as f32
        };
        let mut d = dmg as f32 - self.boss_mark(i, dmg) - reduce;
        for t in &bg.triggers {
            if t.cuts(health, d) {
                return true;
            }
            d = t.modified_damage(health, d);
        }
        false
    }
}

impl Game {
    /// BossBloonManager.OnRoundEnd (VERIFIED-DECOMP 58.2 @0x18128a6b0) with a boss
    /// out: at or past GetBossMustBeDefeatedByRound (@0x181289d60: currentBossTier, from 1, below the
    /// tier count: spawnRounds[tier] - 1, the round before the next tier; the last tier: its spawn
    /// round + 19), or before it but at or past Simulation.GetEndRound (58.2 @0x180bf2490: the map's
    /// end round index; the mode's last round) unless GameModel.gameType is 5, the game is lost
    /// (defeatByRunningOutOfRounds, gameLost, SetHealth(0)); not once won (gameWon). Recording
    /// x_boss_bloonarius_tier2 (Medium, round 60 = end round 59, tier 2 out): lives 0 at rt 162 as
    /// round 60's own bloons end. Switch RRBTD6_NO_BOSSROUNDLIMIT; RRBTD6_NO_BOSSENDROUND for the
    /// end-round case alone.
    /// Returns whether it lost the game.
    pub(super) fn boss_round_end(&mut self, round: i32) -> bool {
        if env_flag!("RRBTD6_NO_BOSSROUNDLIMIT") || self.won {
            return false;
        }
        let Some(bg) = self.boss_game.as_ref() else { return false };
        if bg.current.is_none_or(|(id, _)| bloon_idx(&self.bloons, &self.bidx, id).is_none()) {
            return false;
        }
        let Some(tier) = bg.tier.as_ref().map(|t| t.tier as usize) else { return false };
        let n = bg.spawn_rounds.len();
        let deadline = if tier < n { bg.spawn_rounds[tier] - 1 } else if tier >= 1 && tier - 1 < n { bg.spawn_rounds[tier - 1] + 19 } else { return false };
        if round < deadline && (round < self.end_round as i32 - 1 || env_flag!("RRBTD6_NO_BOSSENDROUND")) {
            return false;
        }
        self.lives = 0.0;
        true
    }
}

#[cfg(test)]
mod spawn_track_tests {
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_soul_past_reach_on_a_routed_path_takes_one_draw() {
        let mut g = crate::game::tests_support::game();
        // Lych souls on Workshop's P3-Extra: no draw of 0.1 - 0.15 is within reach (P-SPAWNTRACKLOOP).
        let mut other = g.clone();
        assert_eq!(g.spawn_track_dist(489.74603, 356.01672, 0.1, 0.15), 356.01672 * 0.15);
        other.synced_double();
        assert_eq!(g.synced_double(), other.synced_double(), "one draw");
        // Within reach: drawn again until it is, as BTD6.
        for _ in 0..50 {
            let d = g.spawn_track_dist(0.0, 356.0, 0.1, 0.15);
            assert!((35.6..=356.0 * 0.15).contains(&d), "{d}");
        }
    }
}

#[cfg(test)]
mod paragon_sentry_save_tests {
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_paragon_sentrys_own_sentries_have_a_model_on_load() {
        let g = crate::game::tests_support::game();
        let def = g.tower_defs.iter().position(|d| d.0 == "EngineerMonkey").unwrap();
        let tier = &g.tower_tiers[def].as_ref().unwrap().paragon.as_ref().unwrap().tier;
        let top = tier.abilities.iter().flat_map(|a| &a.sentry_place).flat_map(|s| s.projectile.create_tower.iter()).next().unwrap();
        let child = top.tier.attacks.iter().flat_map(|a| &a.weapons).flat_map(|w| w.projectile.create_tower.iter()).find(|s| s.name == "SentryParagonChild").unwrap();
        assert!(g.sub_spec_any(&child.name, &child.id, "EngineerMonkey", None).is_some());
    }
}
