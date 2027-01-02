//! A map's removeables and map events (Map.SellRemoveable, Triggers.MapEvent and its triggers and
//! actions), from map.json's "logic" (tools/assets/export_map_mechanics.py). A child of game.rs.
//!
//! VERIFIED-DISASM: Map.SellRemoveable @0x180f5e810, MapEvent.IsTriggered, AfterRoundTrigger.TriggerCond
//! @0x180f7a5b0 and OnRoundEnd, PreBloonSpawnTrigger.OnPreBloonSpawn, Map.CreateArea. Not run against a
//! recording of these maps. Not modelled: the triggers and actions the export leaves out (clicks, sim
//! time, start of round, moving areas, projectiles...), towers removed by a new area
//! (FindAndDestroyTowersIfInInvalidLocations), RegenRemovable.

use super::*;
use crate::data::{Area, MapPath};
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct LogicDef {
    #[serde(default)]
    pub removeables: Vec<RemoveableDef>,
    #[serde(default)]
    pub events: Vec<EventDef>,
    /// EnablePathTargetZoneActions: position (clone frame), range, enableOnInit.
    #[serde(default)]
    pub target_zones: Vec<TargetZoneDef>,
    /// ShipCaptureController: each side's path ids.
    #[serde(default)]
    pub ship_capture: Option<ShipCaptureDef>,
    /// RegenRemovables: id and isActive at the start.
    #[serde(default)]
    pub regens: Vec<RegenDef>,
    /// MovingPlatformActions (Sanctuary).
    #[serde(default)]
    pub platforms: Vec<PlatformDef>,
    /// Map props the player taps (map_clicks.rs).
    #[serde(default)]
    pub clicks: Vec<ClickDef>,
    /// Every prop the player can tap, those of `clicks` too.
    #[serde(default)]
    pub props: Vec<ClickHandlerDef>,
    /// The scene's objects that events switch on and off (map_props.rs).
    #[serde(default)]
    pub toggles: Vec<ToggleDef>,
    /// SetOpenAnimationDuringRound (VERIFIED-DECOMP 58.2 @0x180527540): the Animators whose "RoundIsActive" follows the round.
    #[serde(default)]
    pub round_anims: Vec<String>,
    /// MapGizmos (map_gizmos.rs).
    #[serde(default)]
    pub gizmos: Vec<super::map_gizmos::GizmoDef>,
    /// ApplyTowerFreeze (Glacial Trail): stunFrequencyRounds, stunDurationRounds, ignoreList.
    #[serde(default)]
    pub tower_freeze: Option<TowerFreezeDef>,
}

#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct TowerFreezeDef {
    pub every: i32,
    pub rounds: u32,
    #[serde(default)]
    pub ignore: Vec<String>,
    #[serde(default)]
    pub sound: Vec<String>,
}

/// An OnClickHandler the player taps: its component id, GameObject, ground point (clone frame) and
/// clicksBeforeActivate / activationsTillDestroy / activationLockTime / clickInterval.
#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct ClickHandlerDef {
    pub id: i64,
    #[allow(dead_code)]
    pub go: i64,
    pub at: [f32; 2],
    pub clicks: i32,
    pub till: i32,
    pub lock: f32,
    pub interval: f32,
    /// PlayAnimationOnClick (VERIFIED-DECOMP 58.2 OnActivate @0x180525090): on activation,
    /// SetTrigger(trigger) on each Animator under it (map_clicks.rs `anims`, map_motion.rs).
    #[serde(default)]
    pub anim: Option<ClickAnimDef>,
    #[serde(default, rename = "box")]
    pub collider: Option<BoxDef>,
    /// Its scene path, and whether that box is off until an animation switches it on (map_motion.rs `tappable`).
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub shut: bool,
    /// The toggles it is under: tappable while they are all on.
    #[serde(default)]
    pub under: Vec<i64>,
    #[serde(default)]
    pub fx: Option<TapFxDef>,
    #[serde(default)]
    pub turn: Option<TurnDef>,
    #[serde(flatten)]
    pub sound: PlayedDef,
}

/// The handler's BoxCollider in Unity's world: centre, rotation, half its size.
#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct BoxDef {
    pub center: [f32; 3],
    pub rot: [f32; 4],
    pub half: [f32; 3],
}

/// RotateObjectOnClick: where the object stands and is turned (Unity's world), and by how much a tap turns it.
#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct TurnDef {
    pub path: String,
    #[serde(default)]
    pub pivot: [f32; 3],
    #[serde(default)]
    pub rot: [f32; 4],
    pub axis: [f32; 3],
    pub angle: f32,
    pub speed: f32,
    pub curve: Vec<[f32; 4]>,
}

/// PlayEffectOnClick's effect and the prop's place.
#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct TapFxDef {
    pub effect: String,
    pub pos: [f32; 3],
}

/// The sounds of a tap or an event (audio/map_sounds.json has their names under its id): every clip of a track,
/// or one of `any`. `same_speed`: PlayInteractableAudio.ignoreFastForward.
#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct PlayedDef {
    #[serde(default)]
    pub track: Vec<PlayedClip>,
    #[serde(default)]
    pub any: Vec<PlayedClip>,
    #[serde(default)]
    pub same_speed: bool,
}

#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct PlayedClip {}

/// A scene object that events switch: on as a match starts, the map model's parts below it.
#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct ToggleDef {
    pub id: i64,
    pub on: bool,
    #[serde(default)]
    pub parts: Vec<usize>,
}

#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct ClickAnimDef {
    pub trigger: String,
    /// The Animators' scene paths (map_motion.rs rigs by path).
    pub paths: Vec<String>,
}

/// A name Map.InteractableClicked gets: an InteractableClick's (its wired handler flattened in), or
/// an InteractableClickSequence's (its steps, timeToBreakSequence).
#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct ClickDef {
    pub name: String,
    #[serde(default)]
    pub handler: Option<ClickHandlerDef>,
    #[serde(default)]
    pub steps: Vec<ClickHandlerDef>,
    #[serde(default, rename = "break")]
    pub break_after: f32,
    #[serde(default)]
    pub id: i64,
    /// A sequence the simulation isn't told about (syncToSimulation off).
    #[serde(default)]
    pub local: bool,
    /// A sequence's sounds: per right step, a tap out of turn at its start, one that breaks it.
    #[serde(default)]
    pub step_sounds: Vec<Vec<PlayedClip>>,
    #[serde(default)]
    pub regular_sound: Vec<PlayedClip>,
    #[serde(default)]
    pub fail_sound: Vec<PlayedClip>,
    /// Untappable until an event's ClickActive turns it on (VERIFIED-DECOMP P-CLICKGATE, SetToOriginalState @0x181824200, see
    /// `map_click`).
    #[serde(default)]
    pub inactive: bool,
}

/// A MovingPlatformAction: its areas, triggerNumToStateNum, stateTimes, the x / z position and y
/// rotation AnimationCurves ([time, value, inSlope, outSlope] keys) and the areas' authored
/// outlines.
#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct PlatformDef {
    pub id: i64,
    pub areas: Vec<i64>,
    pub map: Vec<usize>,
    pub times: Vec<f32>,
    /// startingState (GotoPreAction's; not run at a game's start: recording
    /// map_features_new/map_sanctuary_platforms_r40, the catch-up from the authored pose alone
    /// gives the game's outlines to the bit).
    #[serde(default)]
    #[allow(dead_code)]
    pub start: usize,
    #[serde(default)]
    pub x: Vec<[f32; 4]>,
    #[serde(default)]
    pub z: Vec<[f32; 4]>,
    #[serde(default)]
    pub r: Vec<[f32; 4]>,
    #[serde(default)]
    pub authored: Vec<AuthoredArea>,
}

/// An Area's outline as the scene has it: local (x, z) points and its Transform's world position.
#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct AuthoredArea {
    pub id: i64,
    pub pos: [f32; 3],
    #[serde(default)]
    pub rot: Option<[f32; 4]>,
    #[serde(default)]
    pub scale: Option<[f32; 3]>,
    pub points: Vec<[f32; 2]>,
    #[serde(default)]
    pub holes: Vec<Vec<[f32; 2]>>,
}

/// One MovingPlatformAction's state: currentTime, destinationTime (doubles), triggerCount,
/// processMovement, needToUpdateThrowCache.
#[derive(Clone, Copy, Default, Debug, rrbtd6_snap::Snap)]
struct PlatformState {
    current: f64,
    dest: f64,
    count: i32,
    process: bool,
    need_end: bool,
}

/// AnimationCurve.Evaluate for a curve of plain (unweighted, finite-tangent) keys, clamped
/// outside them (pre / postWrapMode Clamp). HYPOTHESIS P-CURVEEVAL: Unity's segment cache
/// (dx = max(rhs.time - lhs.time, 0.0001), dy, length = 1 / dx^2, d1 = outSlope x dx, d2 = inSlope x
/// dx, c0 = (d1 + d2 - dy - dy) x length / dx, c1 = (dy + dy + dy - d1 - d1 - d2) x length,
/// c2 = outSlope, c3 = value; t' = t - lhs.time; ((c0 t' + c1) t' + c2) t' + c3) in f32;
/// RRBTD6_HERMITE_BASIS evaluates the Hermite basis form instead. An empty curve is 0
/// (MoveSimAreas reads a missing curve as 0).
pub(crate) fn curve_eval(keys: &[[f32; 4]], t: f32) -> f32 {
    if keys.is_empty() {
        return 0.0;
    }
    if keys.len() == 1 || t <= keys[0][0] {
        return keys[0][1];
    }
    let last = keys[keys.len() - 1];
    if t >= last[0] {
        return last[1];
    }
    let i = keys.iter().rposition(|k| k[0] <= t).unwrap_or(0).min(keys.len() - 2);
    let (lhs, rhs) = (keys[i], keys[i + 1]);
    if env_flag!("RRBTD6_HERMITE_BASIS") {
        let dx = rhs[0] - lhs[0];
        let u = (t - lhs[0]) / dx;
        let (u2, m0, m1) = (u * u, lhs[3] * dx, rhs[2] * dx);
        let u3 = u2 * u;
        return (2.0 * u3 - 3.0 * u2 + 1.0) * lhs[1] + (u3 - 2.0 * u2 + u) * m0 + (u3 - u2) * m1 + (-2.0 * u3 + 3.0 * u2) * rhs[1];
    }
    let dx = (rhs[0] - lhs[0]).max(0.0001);
    let dy = rhs[1] - lhs[1];
    // P-CURVEINV (VERIFIED-DISASM UnityPlayer.dll of 58.2 @0x18057e2dc, the curve's cached segment: divss once, then its square; more_combo/cmb2681: the 59 frames Sanctuary's PlatformLH1 carries a Spike Factory,
    // every position exact; 1 / (dx x dx) and the division by dx gave 44): 1 / dx once, squared. RRBTD6_NO_CURVEINV.
    let inv = 1.0 / dx;
    let old = env_flag!("RRBTD6_NO_CURVEINV");
    let length = if old { 1.0 / (dx * dx) } else { inv * inv };
    let (d1, d2) = (lhs[3] * dx, rhs[2] * dx);
    let c0 = (d1 + d2 - dy - dy) * length;
    let c0 = if old { c0 / dx } else { c0 * inv };
    let c1 = (dy + dy + dy - d1 - d1 - d2) * length;
    let tt = t - lhs[0];
    if env_flag!("RRBTD6_CURVE_FMA") {
        return tt.mul_add(tt.mul_add(tt.mul_add(c0, c1), lhs[3]), lhs[1]);
    }
    (tt * (tt * (tt * c0 + c1) + lhs[3])) + lhs[1]
}

#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct RegenDef {
    pub id: i64,
    /// Its GameObject's name (the RegenRemovableModel's name).
    #[serde(default)]
    #[allow(dead_code)]
    pub name: String,
    pub active: bool,
    /// The Area under its GameObject (MapLoader.GatherMapAreasAndBlockers @0x18180e920:
    /// GetComponentInParent<RegenRemovable> -> RegenRemovableModel.areaId); 0: none.
    #[serde(default)]
    pub area: i64,
    /// RegenRemovableModel.setInactiveOnRemoved.
    #[serde(default)]
    pub inactive_on_removed: bool,
    /// RegenRemovable.popupTextLocKey: the panel's text ("AncientPortalSwitch" = "Realign Portal").
    #[serde(default)]
    pub text_key: Option<String>,
    /// LinearRoundBasedCost; none: free (Ancient Portal's switches).
    #[serde(default)]
    pub cost: Option<RegenCost>,
}

/// LinearRoundBasedCostModel: defaultCost, costIncrease, firstRoundForIncrease, roundsBetweenIncreases.
#[derive(Deserialize, Clone, Copy, Debug, Default, rrbtd6_snap::Snap)]
pub struct RegenCost {
    pub base: f32,
    pub inc: f32,
    pub first: i32,
    pub between: i32,
}

#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct RemoveableDef {
    pub id: i64,
    #[allow(dead_code)]
    pub name: String,
    pub cost: i32,
    pub active: bool,
    pub destroy_area: bool,
    /// The Area scripts below it (Map.GetAreasLinkedToRemovable).
    pub areas: Vec<i64>,
    /// Parts of the map's model that go when it's sold.
    pub hide: Vec<usize>,
    /// Seconds the display keeps them after the sale (HideObjectOnRemoveableSold.delay, display
    /// only: Map.SellRemoveable VERIFIED-DECOMP @0x180f5e810 destroys the removeable at once).
    #[serde(default)]
    pub hide_delay: f32,
    /// Display-side sale scripts (Unity map scripts on OnRemoveableSold; nothing in the sim):
    /// PlayAnimationOnRemoveableSold (Cracked's pickaxe worker) and PlayEffectOnRemoveableSold.
    #[serde(default)]
    pub sold_anims: Vec<SoldAnim>,
    #[serde(default)]
    pub sold_fx: Vec<SoldFx>,
    /// Removeable.textKey: the panel's localized text ("Build Map Object" = "Build for ${0}" on
    /// High Finance, recording obstacle_buy_highfinance); none: "Removable Cost".
    #[serde(default)]
    pub text_key: Option<String>,
    /// RemoveableModel.position: x, z (clone frame) and the height; the panel opens there.
    #[serde(default)]
    pub at: Option<[f32; 3]>,
    /// CreateObjectOnRemoveableSold: parts of the map's model (exported "inactive", hidden at load)
    /// shown `show_delay` s after the sale (High Finance's finished building).
    #[serde(default)]
    pub show: Vec<usize>,
    #[serde(default)]
    pub show_delay: f32,
    /// RoundRemoveable (Three Mines Around's ore): the rounds it takes after the sale (durationRounds; 0: a plain
    /// one), what it pays then (cashReward), and where and how long its text shows (display only).
    #[serde(default)]
    pub rounds: i32,
    #[serde(default)]
    pub reward: i32,
    #[serde(default)]
    pub reward_secs: f32,
    #[serde(default)]
    pub reward_pos: [f32; 3],
    /// The scene's inactive objects that are there while it is removed, playing from its start
    /// (ShowObjectOnRoundRemoveableStarted: the miners).
    #[serde(default)]
    pub start_anims: Vec<SoldAnim>,
    /// The map model's parts that are there only while it is removed (the largest vein's three miners).
    #[serde(default)]
    pub start_show: Vec<usize>,
    /// removealCostIncreaseModifier: each sale adds it to the map's price multiplier (Scrapyard Derby: $500, $1,000, $1,500 ...).
    #[serde(default)]
    pub cost_increase: f32,
    /// denySellIfStackedTowers: no panel opens while a tower stands on its areas.
    #[serde(default)]
    pub deny_stacked: bool,
    /// CustomMushroomGrottoRemoveable: for sale once no plain removeable is left.
    #[serde(default)]
    pub after_others: bool,
}

/// PlayAnimationOnRemoveableSold (PerformAction VERIFIED-DECOMP @0x181829630, Update @0x181829ad0):
/// the scene's inactive object at `path` is activated at world `pos` / rotation `rot` (Unity space,
/// quaternion x y z w), its PlayableAnimatorSimple clip played from 0, and deactivated once
/// `length` seconds have passed.
#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct SoldAnim { pub path: String, pub pos: [f32; 3], pub rot: [f32; 4], #[serde(default)] pub length: f32 }

/// PlayEffectOnRemoveableSold: the effect (effects/<effect>) at world `pos` / rotation `rot` (Unity
/// quaternion x y z w; PerformAction @0x181829e60 keeps both) after `delay` seconds. Peninsula's
/// splash sits offset in its prefab, so only the rotation puts it on the kelp (recording
/// obstacle_buy_peninsula).
#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct SoldFx { pub effect: String, pub pos: [f32; 3], #[serde(default)] pub rot: Option<[f32; 4]>, pub delay: f32 }

#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct EventDef {
    pub id: i64,
    pub once: bool,
    pub all: bool,
    pub active: bool,
    pub triggers: Vec<Trigger>,
    pub actions: Vec<Action>,
}

#[derive(Deserialize, Clone, Debug, PartialEq, rrbtd6_snap::Snap)]
#[serde(tag = "kind")]
pub enum Trigger {
    /// missed: triggerOnceIfRoundMissed (TriggerCond: a round index past `round` fires it once).
    AfterRound { round: i32, nth: i32, primes: bool, #[serde(default)] missed: bool },
    StartMap,
    PreBloonSpawn { tag: String },
    RemoveableSold { id: i64 },
    StartRound { round: i32, nth: i32, primes: bool, from_start: bool },
    /// Frames of play, or of round time.
    SimTime { frames: u32, round_time: bool },
    /// percent: of the starting lives, instead of `lives`.
    LivesLower { lives: i32, percent: Option<f64> },
    /// OnMapLoadedWithActiveRegenRemovableTrigger: only on loading a save (SetSaveData), so never here.
    RegenLoad { apply_inactive: bool },
    /// RepeatableTrigger: Init (@0x1812cb3e0) adds CheckIfTriggered to its triggeredBy
    /// RegenRemovableModel's OnRemoved (+0x60), invoked by RegenRemovable.Remove (a sale).
    RegenRemoved { id: i64 },
    /// InteractableClickTrigger.OnClick (VERIFIED-DECOMP @0x1812c3c10): Map.InteractableClicked's name
    /// equals the InteractableClick's GameObject name; with cooldownDurationFrames > 0, ignored until
    /// roundTime >= lastFrameActivated + cooldown (lastFrameActivated starts at -cooldown,
    /// Initialise @0x1812c3b30), then lastFrameActivated = roundTime. Also
    /// InteractableClickSequenceTrigger.SeqComplete (@0x1812c3900): the sequence's name, cd 0.
    /// Only while its event is active (Init subscribes, DeInit unsubscribes).
    Click { name: String, cd: u32 },
    /// TowerPlacedTrigger.CheckTower (VERIFIED-DECOMP 58.2 @0x1812d0940), run by OnTowerCreated /
    /// OnTowerUpgraded / OnTowerMutated (all @0x1812d0e50) while its event is active (Init
    /// @0x1812d0c60 subscribes): the tower's baseId is `tower` (any when empty), its tier on each
    /// path >= tiers[i], and mutated by one of `mutators` (all of them with `all_mutators`).
    /// (Mutators aren't modelled: a trigger that lists any never fires; none of the maps lists one.)
    TowerPlaced { tower: String, tiers: Vec<i32>, #[serde(default)] mutators: Vec<String>, #[serde(default)] all_mutators: bool },
    /// OnProjectileHitTrigger (VERIFIED-DECOMP 58.2 Init @0x1812c8490, OnHit @0x1812c8700): a
    /// MapItemVsProjectileBehavior circle at `at`; each projectile with the chip tag that enters it
    /// adds 1 to hitCount, and min <= hitCount <= max triggers.
    ProjHit { at: [f32; 2], radius: f32, min: i32, max: i32, tag: String },
    /// TowerInAreaTrigger.CheckTower (VERIFIED-DECOMP 58.2 @0x1812d0370), as TowerPlaced for a tower that stands in `area`
    /// (AreaModel.IsPointInside).
    TowerInArea { area: i64, tower: String, tiers: Vec<i32>, #[serde(default)] mutators: Vec<String> },
    /// AdoraSunGodDarkMapTrigger: an Adora has gone dark (`vengeful_step`).
    AdoraDark,
    /// BloonsPoppedTrigger (`logic_popped`): `need` pops within `radius` of `at`; Ancient Portal's bomb wants 15000.
    Popped { at: [f32; 2], radius: f32, need: i32, cd: f32 },
    /// EncryptedTrigger (`encrypted_sacrificed` / `encrypted_temple`): areas and graves in the order
    /// primary, military, magic, support.
    Encrypted { areas: [i64; 4], water: i64, middle: i64, graves: [i64; 4] },
    /// A newer export's kind: never fires, and the map still loads.
    #[serde(other)]
    Other,
}

#[derive(Deserialize, Clone, Debug, Default, rrbtd6_snap::Snap)]
pub struct ShipCaptureDef {
    pub left: Vec<i64>,
    pub right: Vec<i64>,
    /// UpdateShips' clip lists (empty on older data).
    #[serde(default)]
    pub dock_sounds: Vec<String>,
    #[serde(default)]
    pub planks_sounds: Vec<String>,
    #[serde(default)]
    pub depart_sounds: Vec<String>,
    #[serde(default)]
    pub break_sounds: Vec<String>,
    /// The Animators' scene paths: left ship, right ship, left planks, right planks (empty on older data: no ships seen).
    #[serde(default)]
    pub anims: Vec<String>,
}

#[derive(Deserialize, Clone, Debug, rrbtd6_snap::Snap)]
pub struct TargetZoneDef {
    pub id: i64,
    pub pos: [f32; 2],
    pub range: f32,
    #[serde(default)]
    pub init: bool,
}

#[derive(Deserialize, Clone, Debug, rrbtd6_snap::Snap)]
#[serde(tag = "kind")]
pub enum Action {
    /// EnableGameObjectAction (delay 0) over a tappable prop's GameObject: SetActive(turnOn) at once
    /// (PerformAction / ShowGameObjects, VERIFIED-DECOMP 58.2 @0x181824100 / @0x1818242c0), so the
    /// prop can be tapped from then (VERIFIED-DECOMP P-CLICKGATE, SetToOriginalState @0x181824200, `map_click`).
    ClickActive { name: String, active: bool },
    /// DarkDungeonsFireTriggerAction: the statue notes fire `fire` (0 left, 1 right) lit for
    /// `duration` seconds of real time (DarkDungeonsStatue.OnFireActivated @0x1812a4170,
    /// Time.realtimeSinceStartup): only its popup reads it (map_gizmos.rs statue_fires).
    StatueFire { fire: usize, duration: f32 },
    Path { id: i64, active: bool },
    Area { ids: Vec<i64>, create: bool },
    Removeable { id: i64, active: bool },
    Sell { id: i64 },
    Event { id: i64, active: bool },
    /// RotateAreaAction: `area` turns `rotation` degrees (Unity's sense) over `duration` seconds
    /// about `pivot` (clone frame), with the towers on it.
    RotateArea { id: i64, area: i64, rotation: f32, duration: f32, pivot: [f32; 2] },
    /// CycleAreasAction: one of `ids` off (invert) or on, the rest the other way, turning with the round.
    CycleAreas { ids: Vec<i64>, invert: bool, from_start: bool, per: i32 },
    /// EnablePathTargetZoneAction: the zone `id` of LogicDef::target_zones.
    EnableTargetZone { id: i64 },
    /// Tower.UpdateThrowCache for every tower (ToggleSplitterAction.PerformAction's end).
    ThrowCache,
    /// SetAreaActiveAction: the area's Area.isActive.
    AreaActive { id: i64, active: bool },
    /// SuspendTowersOnAreaAction: Tower.Suspend (Unsuspend with `unsuspend`) for every tower
    /// whose areaPlacedOn is `area`.
    Suspend {
        area: i64,
        #[serde(default)]
        unsuspend: bool,
    },
    /// SetRegenRemovableActiveAction: the RegenRemovable's isActive.
    RegenActive { id: i64, active: bool },
    /// MovingPlatformAction: LogicDef::platforms' `id`.
    MovingPlatform { id: i64 },
    /// Shown or sounded by the renderer only (map_props.rs), through `LogicState::cues`: EnableGameObjectAction,
    /// PlayEffectAction, and PlaySoundUnityAction every `every` rounds from `offset`.
    Show {
        ids: Vec<i64>,
        on: bool,
        #[serde(default)]
        delay: f32,
    },
    Effect {
        ids: Vec<i64>,
        #[serde(default)]
        delay: f32,
    },
    /// AdjustShaderAction (VERIFIED-DECOMP 58.2 @0x181820e80, Update @0x1818210d0): the shader property `prop` of the renderers
    /// at `paths` (and under them, with `under`) goes from 0 to 1 over `time` seconds; caught up (@0x181820e50), 1 at once.
    Shade {
        prop: String,
        paths: Vec<String>,
        #[serde(default)]
        under: bool,
        #[serde(default)]
        time: f32,
    },
    Sound {
        id: i64,
        #[serde(default)]
        offset: i32,
        #[serde(default)]
        every: i32,
        #[serde(flatten)]
        played: PlayedDef,
    },
    /// ChangeSimTimeElapsedTriggerAction.PerformAction (VERIFIED-DECOMP 58.2 @0x1812ba570): SimTimeElapsedTrigger.ReduceTime.
    CutTime { event: i64, frames: u32 },
    /// ChangeEmitProjectileAction.PerformAction (VERIFIED-DECOMP 58.2 @0x1812ba2b0): the event's EmitProjectileActions
    /// make this action's newProjectile (game.json map_projectiles "<the Emit's key>:<id>").
    ChangeEmit { event: i64, id: i64 },
    /// PlayMusicUnityAction: InGameMusicFactory.SwitchNewMusicTrack(id) (`LogicState::music`).
    Music { id: String },
    /// PlayAnimationAction (VERIFIED-DECOMP 58.2): PerformAction (@0x181829480) is the Animator at
    /// `path` SetTrigger(trigger); GotoPostAction (@0x1818293f0, an event caught up at the start:
    /// MapEvent.PostTrigger -> MapEventModel.GotoPostActions) SetTrigger(post). Cosmetic: only
    /// `LogicState::anims` (the renderer's map_motion.rs plays it).
    Anim { id: i64, path: String, trigger: String, post: String },
    /// CycleAnimationsAction (VERIFIED-DECOMP 58.2 PerformAction @0x181823450, GotoPostAction
    /// @0x181823330): index i = (currentRound [- startRound with fromStartingRound] - 1) /
    /// Max(1, roundsPerRotate); unchanged from lastRotationIndex (-1 at first, .ctor @0x181823560),
    /// nothing; else animations[i % m].SetTrigger(triggers[i % n]) (posts when caught up). The
    /// round is `LogicState::anim_round`. Cosmetic: only `LogicState::anims`.
    CycleAnim { id: i64, paths: Vec<Option<String>>, triggers: Vec<String>, posts: Vec<String>, from_start: bool, per: i32 },
    /// EmitProjectileAction (`logic_emit`): game.json map_projectiles[proj] at `pos` (clone frame,
    /// height `z`) after `delay` frames; setDirection / emitRotationDegrees; targetPriority and
    /// targetRange.
    Emit {
        proj: String,
        pos: [f32; 2],
        #[serde(default)]
        z: f32,
        #[serde(default)]
        delay: i64,
        #[serde(default)]
        set_dir: bool,
        #[serde(default)]
        rot: f32,
        #[serde(default)]
        priority: String,
        #[serde(default)]
        range: f32,
    },
    /// CreateTowerAction (`logic_create_tower`): `tower` at the marker `at`, or with `force` off at a
    /// random placeable spot `min`..`max` from it, `delay` frames later.
    CreateTower {
        id: i64,
        tower: String,
        at: [f32; 2],
        at_rev: Option<[f32; 2]>,
        force: bool,
        min: f32,
        max: f32,
        step: f32,
        ideal: f32,
        delay: i64,
        rot: f32,
    },
    /// A newer export's kind: does nothing, and the map still loads.
    #[serde(other)]
    Other,
}

/// A save's map state (`Game::map_save`): indices are LogicDef's events and their triggers, ids the scene's.
#[derive(serde::Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct MapSave {
    /// The towers suspended as it was saved (none: a save from before 2026-12-29).
    #[serde(default)]
    pub suspended: Option<Vec<u64>>,
    pub fired: Vec<(i64, u32)>,
    pub active: Vec<i64>,
    pub triggered: Vec<Vec<bool>>,
    /// Event, trigger, startedCountingAt: play frames before the save, round time.
    pub since: Vec<(usize, usize, i64, u32)>,
    pub cut: Vec<(usize, u32)>,
    pub clicked: Vec<((usize, usize), i64)>,
    pub hits: Vec<((usize, usize), i32)>,
    pub pops: Vec<((usize, usize), (i32, i32))>,
    pub clicks_off: Vec<String>,
    pub new_shots: Vec<(i64, i64)>,
    pub regens: Vec<(i64, bool)>,
    /// The RegenRemovables that are bought and not back yet (their area is off).
    pub regens_gone: Vec<i64>,
    pub unlocked: Vec<i64>,
    pub fires: [(u32, f32); 2],
    pub graves: [bool; 4],
    pub releases: Vec<(i64, Option<u64>, [f32; 2], f32, String)>,
    pub gizmos: Vec<Vec<crate::game::map_gizmos::GizmoState>>,
}

impl MapSave {
    /// A damaged file's numbers would overflow the sums made with them.
    pub fn sane(&self, max_time: u64) -> bool {
        let max = max_time.min(i64::MAX as u64 / 4) as i64;
        let time = |t: i64| (-max..=max).contains(&t);
        let count = |n: i32| (0..1 << 20).contains(&n);
        self.since.iter().all(|x| time(x.2))
            && self.cut.iter().all(|x| x.1 < 1 << 20) && self.cut.len() < 1000
            && self.clicked.iter().all(|x| time(x.1))
            && self.hits.iter().all(|x| count(x.1))
            && self.pops.iter().all(|x| count(x.1.0) && x.1.1 >= 0)
            && self.fired.iter().all(|x| x.1 < u32::MAX)
            && self.fires.iter().all(|x| x.0 < 1 << 20)
            && self.releases.iter().all(|r| r.1.is_none_or(|t| time(t.min(i64::MAX as u64) as i64)))
            && self.gizmos.iter().flatten().all(|g| (0..1000).contains(&g.times) && time(g.until) && time(g.last_sent) && g.release_at.is_none_or(time))
    }
}

/// One removeable's state in `LogicState::removeables`.
#[derive(Clone, Copy, Default, rrbtd6_snap::Snap)]
struct RemoveableState {
    active: bool,
    sold: bool,
    /// RoundRemoveable.isRemoving with its roundsRemaining.
    removing: Option<i32>,
}

/// VERIFIED-DECOMP P-TURNRAD2DEG: Tower.RotateTower (58.2 @0x180d13750) adds the angle x SMath.Math.get_Rad2Deg (57.29578), one
/// float step above 180 / pi. Recording cov_pairs/cov_pair_165 rt 386: a Mermonkey on Sanctuary's platform is at -146.63889,
/// not -146.6389. RRBTD6_NO_TURNRAD2DEG.
fn turn_rad2deg() -> f32 {
    if env_flag!("RRBTD6_NO_TURNRAD2DEG") { 180.0 / std::f32::consts::PI } else { 57.29578 }
}

#[derive(Clone, Default, rrbtd6_snap::Snap)]
pub struct LogicState {
    pub def: crate::game::Shared<LogicDef>,
    removeables: Vec<RemoveableState>,
    events_active: Vec<bool>,
    /// MapTrigger.triggered per event, per trigger.
    triggered: Vec<Vec<bool>>,
    /// AfterRoundTrigger hasTriggeredFromRoundSkip and its trigger count (CheckIfTriggered), per
    /// event, per trigger (filled on first use).
    round_skip: Vec<Vec<(bool, i32)>>,
    /// Every Area of the map: DestroyArea and CreateArea move them out of and into `Game::areas`.
    pub(super) pool: crate::game::Shared<Vec<Area>>,
    /// The active paths' data (parallel to `Game::tracks`), and paths not yet on the map.
    pub(crate) paths: crate::game::Shared<Vec<MapPath>>,
    pub(crate) dormant: crate::game::Shared<Vec<MapPath>>,
    /// Path.MaxDistUntilSpawn per track (P-UNTILSPAWNALL).
    pub(super) spawn_until: crate::game::Shared<Vec<f32>>,
    /// Every path's id in the map's order (Splitter.paths: UpdateActivePaths keeps that order).
    pub(super) path_order: Vec<i64>,
    splitter_ids: Vec<i64>,
    spawner: Option<crate::map_routes::SpawnerDef>,
    /// The spawn splitter's overrideBossPath (P-BOSSPATHDATA).
    boss_path: Option<i64>,
    /// P-BOSSPATHOFF: the paths that are tracks only for a boss or a bird's drop (P-BIRDIDLEPATH), still off on the map.
    boss_only: Vec<i64>,
    pub(super) reversed: bool,
    /// Model parts newly hidden; the renderer takes them.
    pub hide_parts: Vec<usize>,
    /// The music track a PlayMusicUnityAction last switched to (the renderer follows it).
    pub music: Option<String>,
    /// Every Animator.SetTrigger the map's PlayAnimationActions made, (animator path, label), in
    /// order: the renderer plays the ones it hasn't (map_motion.rs). Nothing in the simulation reads it.
    pub anims: Vec<(String, String)>,
    /// Every Show, Effect and Sound of the map's events, in order, and whether its event was only caught up at the
    /// start (GotoPostAction): the renderer plays the ones it hasn't (map_props.rs).
    pub cues: Vec<(Action, bool)>,
    /// Dark Dungeons' statue has woken (`statue_wakes`): only looks.
    pub statue_awake: bool,
    /// ChangeSimTimeElapsedTriggerAction: frames taken off an event's (its index) SimTimeElapsedTriggers.
    time_cut: Vec<(usize, u32)>,
    /// ChangeEmitProjectileAction: an event's id and the action whose projectile its EmitProjectileActions now make.
    emit_new: Vec<(i64, i64)>,
    /// Lives leaked since the last step's check (a leak happens while its bloon is borrowed).
    pub lives_lost: f64,
    /// RotateAreaAction per action id: (area, pivot, rotationPerFrame (radians), durationFrames,
    /// spinList (start frames), currRotation).
    spins: Vec<(i64, i64, [f32; 2], f32, i64, Vec<i64>, f32)>,
    /// Each RotateAreaAction's first turn (action id, Simulation.time): its Process joins the list then
    /// (P-SPINORDER).
    spin_born: std::collections::HashMap<i64, u64>,
    /// This frame's turns the helis older than the action take after their own move: tower id, pivot, angle.
    air_turns: Vec<(u64, [f32; 2], f32, u64)>,
    /// P-BODYSPIN: the spots this frame's spin turned towers away from, by the id of a body shot older than the spin's first turn.
    pub body_spots: Vec<(u64, [f32; 2])>,
    /// P-ATTACKTURN: the Rotation the towers had before this frame's spin, until their next turn.
    pub attack_rot: Vec<(u64, f32)>,
    /// The step those turns were made in (P-ATTACKTURNHIT).
    pub attack_rot_step: u64,
    /// The sub-towers this frame's spin has turned already (P-SUBSPINORDER).
    turned_new: Vec<u64>,
    /// The towers turned last: tower id, its rotation and place before, the step, the action's first turn (P-SPINSHOTROT).
    turned_from: Vec<(u64, Option<f32>, [f32; 2], u64, u64)>,
    /// Those whose air unit was turned with them (P-SPINNEWSHOT).
    turned_air: Vec<u64>,
    /// While logic_start runs: each caught-up event's trigger count.
    catch_up: Option<Vec<(i64, i32)>>,
    /// Areas a caught-up RotateAreaAction turned (GotoPostAction: Map.RotateArea with
    /// updateThrowCache off), with the step: towers on them then are on the move.
    caught_areas: Vec<(i64, u64)>,
    /// ShipCaptureController.left/rightShipLastState (ShipState: 0 None, 1 Arriving, 2 Docked,
    /// 3 Leaving).
    ship_states: (i32, i32),
    /// The round it last showed (-1: none yet) and how often a round was set.
    ship_shown: (i32, u32),
    /// Path ids Map.ChangePathActiveness turned off: not routed to (Splitter.activePaths).
    inactive: Vec<i64>,
    /// CycleAreasAction.lastRotationIndex per action (keyed by its first area id).
    cycle_last: Vec<(i64, i32)>,
    /// CycleAnimationsAction.currentRound / startRound (every one gets the same: MapLoader.UpdateRound
    /// / SetStartRound @0x181811dd0 / @0x181811590 call each MapUnityAction's): at load
    /// GameModel.startRound for both (_LoadGameEnumerator_d__8.MoveNext @0x180841fd0, a new game);
    /// InGame.RoundEnd (@0x180dddb60) sets highestCompletedRound + 2 (UI.UpdateRoundForMap
    /// @0x18084c2f0, isSet false), after the map's AfterRound events ran: Simulation.RoundEnd
    /// (@0x180bf7d60) runs the map triggers before its (round, highestCompletedRound) event.
    anim_round: i32,
    anim_start: i32,
    /// CycleAnimationsAction.lastRotationIndex per action id.
    anim_last: Vec<(i64, i32)>,
    /// While logic_round_end runs.
    in_round_end: bool,
    /// Areas SetAreaActiveAction turned off (Area.isActive false): out of `Game::areas` (every
    /// Map.areas walk skips them), their blockers kept.
    area_off: Vec<i64>,
    /// RegenRemovable isActive per id.
    regen_active: Vec<(i64, bool)>,
    /// SimTimeElapsedTrigger.startedCountingAt (play frames, round frames) per (event, trigger):
    /// Init, when MapEvent.SetActive turns the event on (@0x1812c6500); none: 0.
    sim_start: Vec<((usize, usize), (i64, u32))>,
    /// InteractableClickTrigger.lastFrameActivated per (event, trigger).
    click_last: Vec<((usize, usize), i64)>,
    /// Tappable props' names that can't be tapped now (ClickDef.inactive, ClickActive).
    clicks_off: Vec<String>,
    /// Per LogicDef::gizmos, per behaviour (map_gizmos.rs).
    pub(super) gizmos: Vec<Vec<super::map_gizmos::GizmoState>>,
    /// DarkDungeonsFireTriggerActions run per fire, with the last duration.
    pub(super) statue_fires: [(u32, f32); 2],
    /// Per LogicDef::platforms.
    platforms: Vec<PlatformState>,
    /// The platforms' authored outlines are in place.
    platforms_placed: bool,
    /// EmitProjectileAction.emitProjectileAt (Simulation.time, `sim_elapsed`) per action (by its
    /// `proj` key), with the action: a delayed emit waiting for `logic_emit_process`.
    emit_at: Vec<(u64, Action)>,
    /// OnProjectileHitTrigger.hitCount per (event, trigger).
    proj_hits: Vec<((usize, usize), i32)>,
    /// BloonsPoppedTrigger per (event, trigger): bloonsAbsorbed, absorbingPausedAt (none: 0, the cooldown's frames).
    pops: Vec<((usize, usize), (i32, i32))>,
    /// Each event that has fired: its id and how often (MapEvent.triggerCount), the last to fire last.
    fired: Vec<(i64, u32)>,
    /// (event, trigger, projectile uid) already in a trigger's circle.
    proj_in: Vec<(usize, usize, u64)>,
    /// CreateTowerActionSimBehavior per action id: releaseAt (none: released), destination, rotation, tower.
    pub(super) releases: Vec<(i64, Option<u64>, [f32; 2], f32, String)>,
    /// EncryptedTrigger.areasWithValidTower.
    egg_areas: [bool; 4],
    /// MonkeyTemple: (tower id, Simulation.time its TempleCreated is due).
    pub(super) temples_due: Vec<(u64, u64)>,
    /// Temples that check for the Vengeful True Sun God, and when (P-VENGEFUL).
    pub(super) vengeful_due: Vec<(u64, u64)>,
}

impl LogicState {
    /// Removeable `i` (of def.removeables) has been sold (the display's sale scripts).
    pub fn removeable_sold(&self, i: usize) -> bool {
        self.removeables.get(i).is_some_and(|r| r.sold)
    }

    pub fn new(map: &crate::data::MapData, paths: Vec<MapPath>, splitter_ids: Vec<i64>, reversed: bool) -> Self {
        let def = map.logic.clone().unwrap_or_default();
        LogicState {
            removeables: def.removeables.iter().map(|r| RemoveableState { active: r.active && !r.after_others, ..Default::default() }).collect(),
            events_active: def.events.iter().map(|e| e.active).collect(),
            triggered: def.events.iter().map(|e| vec![false; e.triggers.len()]).collect(),
            round_skip: Vec::new(),
            spins: Vec::new(),
            spin_born: Default::default(),
            air_turns: Vec::new(),
            body_spots: Vec::new(),
            attack_rot: Vec::new(),
            attack_rot_step: 0,
            turned_new: Vec::new(),
            turned_from: Vec::new(),
            turned_air: Vec::new(),
            catch_up: None,
            caught_areas: Vec::new(),
            ship_states: (0, 0),
            ship_shown: (-1, 0),
            inactive: Vec::new(),
            cycle_last: Vec::new(),
            anim_round: -1,
            anim_start: -1,
            anim_last: Vec::new(),
            in_round_end: false,
            area_off: Vec::new(),
            regen_active: def.regens.iter().map(|r| (r.id, r.active)).collect(),
            sim_start: Vec::new(),
            click_last: Vec::new(),
            clicks_off: def.clicks.iter().filter(|c| c.inactive).map(|c| c.name.replace(' ', "_")).collect(),
            gizmos: def.gizmos.iter().map(|g| vec![Default::default(); g.behaviors.len()]).collect(),
            statue_fires: [(0, 0.0); 2],
            platforms: vec![PlatformState::default(); def.platforms.len()],
            platforms_placed: false,
            emit_at: Vec::new(),
            proj_hits: Vec::new(),
            pops: Vec::new(),
            fired: Vec::new(),
            proj_in: Vec::new(),
            releases: Vec::new(),
            egg_areas: [false; 4],
            temples_due: Vec::new(),
            vengeful_due: Vec::new(),
            pool: map.areas.clone().into(),
            paths: paths.into(),
            spawn_until: Vec::new().into(),
            dormant: map.paths.iter().filter(|p| !p.active && p.points.len() > 1).cloned().collect(),
            path_order: map.paths.iter().map(|p| p.id).collect(),
            splitter_ids,
            spawner: map.spawner_for(reversed).cloned(),
            boss_path: if reversed { map.reverse_boss_path } else { map.boss_path },
            boss_only: Vec::new(),
            reversed,
            hide_parts: Vec::new(),
            music: None,
            anims: Vec::new(),
            cues: Vec::new(),
            statue_awake: false,
            time_cut: Vec::new(),
            emit_new: Vec::new(),
            lives_lost: 0.0,
            def: def.into(),
        }
    }

    /// AfterRoundTrigger.TriggerCond for round index `r` with triggerOnceIfRoundMissed
    /// (VERIFIED-DECOMP @0x180f7a5b0): once the skip has fired, a count of 0 always fires; before
    /// it, an index past `round` fires and sets it; otherwise the plain condition.
    fn after_round_cond(r: i32, round: i32, nth: i32, primes: bool, missed: bool, skip: &mut (bool, i32)) -> bool {
        if missed {
            if skip.0 {
                if skip.1 == 0 {
                    return true;
                }
            } else if r > round {
                skip.0 = true;
                return true;
            }
        }
        LogicState::after_round(r, round, nth, primes)
    }

    /// AfterRoundTrigger.GetTriggerCount's count for round index `r` (CheckIfTriggered @0x180f79f20).
    fn after_round_count(r: i32, round: i32, nth: i32, primes: bool) -> i32 {
        if primes {
            return (1..=r + 1).filter(|&k| LogicState::after_round(k, i32::MAX, 0, true)).count() as i32;
        }
        if round > r {
            return 0;
        }
        if nth > 0 { (r - round) / nth + 1 } else { 1 }
    }

    /// AfterRoundTrigger.TriggerCond for round index `r` (without triggerOnceIfRoundMissed).
    fn after_round(r: i32, round: i32, nth: i32, primes: bool) -> bool {
        if r == round {
            return true;
        }
        if r > round && nth > 0 {
            return (r - round) % nth == 0;
        }
        primes && r >= 2 && (2..r).take_while(|d| d * d <= r).all(|d| r % d != 0)
    }
}

/// VERIFIED-DECOMP P-ARSPAWNERROUND: AfterRoundTrigger.TriggerCond(k) (58.2 @0x1812b9cf0) tests
/// Spawner.get_CurrentRound (@0x1812b5370, a KonFuze int) + k - 1, and CheckIfTriggered's count
/// (@0x1812b9660) uses CurrentRound - 1 as the round index: the Spawner's round is 1-based (round
/// index + 1; Spawner.SetRound(n) @0x1812b4c10 stores n and n - 1 as the emitting index). At load
/// and on a round set CheckIfTriggered tests index and index + 1; at a round's end the Spawner is
/// already on the next round (index + 2). Recordings: map_polyphemus_suspend_r45 (Standard, round 45):
/// TriggerEyeClose (round 6, every 10) fires as round index 44 ends (46); at load in CHIMPS (index
/// 5: 6) it fires (_water_r40, _eye_r6), on Hard (index 2: 3) not; mp_quarry_sub (round 39, set to
/// index 39) fires at the set. RRBTD6_NO_ARSPAWNERROUND: the round index as before.
fn ar_spawner_offset(k: i32) -> i32 {
    if env_flag!("RRBTD6_NO_ARSPAWNERROUND") { 0 } else { k }
}

impl Game {
    /// Map.GetAreaAtPoint (VERIFIED-DECOMP @0x180f57ea0) as TowerManager.GetAreaDiscount calls it:
    /// the first active scene area (not type 5) holding `p`, else the base area.
    pub(crate) fn area_at_point(&self, p: [f32; 2]) -> Option<&Area> {
        self.areas
            .iter()
            .skip(1)
            .find(|a| a.kind != crate::data::AREA_SKIPPED && Self::in_area(p, a))
            .or_else(|| self.areas.first().filter(|a| Self::in_area(p, a)))
    }

    /// TowerManager.GetAreaDiscount (VERIFIED-DECOMP @0x180c28530): the PriceAreaBuffModels of the
    /// area at `p` (Map.GetAreaAtPoint), their multipliers summed in f32 (One Two Tree's plots
    /// 0.1, Polyphemus's water 0.15).
    pub(crate) fn area_discount(&self, p: [f32; 2]) -> f32 {
        let mut d = 0.0f32;
        if let Some(a) = self.area_at_point(p) {
            for b in a.buffs.iter().filter(|b| b.kind == "Price") {
                d += b.value;
            }
        }
        d
    }

    /// The area mutators on tower `t` (Tower.set_AreaPlacedOn, VERIFIED-DECOMP @0x180c1b740): its
    /// areaPlacedOn's AreaModel.buffs whose filterInTowerSets is empty or holds the tower's
    /// towerSet (TowerSetHelpers.ContainsFlags); a sub-tower placed on no area takes its parent's
    /// area. Tower.AddMutatorIncludeSubTowers also puts the parent's onto its sub-towers; a
    /// mutator id already on the tower (Mutable.IsMutatedBy) isn't added twice. Price buffs act
    /// through GetAreaDiscount instead (AreaTowerPriceMutator.Mutate is empty, @0x1804ee640).
    pub(crate) fn area_buffs_on(&self, t: usize) -> Vec<crate::data::AreaBuff> {
        let mut out: Vec<crate::data::AreaBuff> = Vec::new();
        if !self.areas.iter().any(|a| !a.buffs.is_empty()) {
            return out;
        }
        let parent = self.towers[t].sub.as_ref().map(|s| s.parent).and_then(|p| self.towers.iter().position(|o| o.id == p));
        let area_buffs = |k: usize| -> Option<(&Vec<crate::data::AreaBuff>, u32)> {
            let id = *self.area_of.get(&self.towers[k].id)?;
            let a = self.areas.iter().find(|a| a.id == id)?;
            Some((&a.buffs, self.tier(k).map_or(0, |tr| tr.set)))
        };
        let own = area_buffs(t).or_else(|| parent.and_then(|p| area_buffs(p)));
        let from_parent = parent.and_then(|p| area_buffs(p));
        for (buffs, set) in own.into_iter().chain(from_parent) {
            for b in buffs {
                if b.kind == "Price" || (b.sets != 0 && b.sets & set == 0) {
                    continue;
                }
                if !out.iter().any(|x| x.id == b.id && x.kind == b.kind) {
                    out.push(b.clone());
                }
            }
        }
        out
    }

    /// The area mutators' changes to tower `t`'s models (RRBTD6_NO_AREABUFFS turns them off):
    /// - AreaTowerDamageMutator.Mutate (VERIFIED-DECOMP @0x1810fb3a0): every DamageModel's damage
    ///   + increase;
    /// - AreaTowerPierceMutator.Mutate (@0x1810fb890): every ProjectileModel's pierce + pierce
    ///   (sub-projectiles too);
    /// - AreaTowerRateMutator.Mutate (@0x1810fc100): every WeaponModel's rate x multiplier;
    /// - AreaTowerRangeMutator.Mutate (@0x1810fbc20): range + the base model's range x multiplier,
    ///   the same on each attack without fixedRange, whose first TravelStrait's lifespan grows by
    ///   the base one's x multiplier (RangeSupport's MutatorTower shape);
    /// - AreaTowerCamoDetectMutator.Mutate (@0x1810fb0f0): every FilterInvisibleModel off;
    /// - AbilityCooldownAreaBuffMutator.BuffTowerModel (@0x1810f9190): each ability's
    ///   cooldownSpeedScale + (multiplier - 1);
    /// - DamageTypeAreaBuffModel.MutatorTower.Mutate (@0x181106000): every DamageModel's
    ///   immuneBloonProperties & the damage type's mask.
    /// HeroXpAreaBuff is in add_hero_xp (P-AREAXP). STAND-IN: the mutators go in this fixed
    /// order with the tower's other buffs, not by their priority among the tower's mutators.
    pub(crate) fn apply_area_buffs(&self, t: usize, b: &mut Buff) {
        if env_flag!("RRBTD6_NO_AREABUFFS") {
            return;
        }
        for ab in self.area_buffs_on(t) {
            match ab.kind.as_str() {
                "Damage" => b.damage_add += ab.value,
                "Pierce" => b.pierce_all += ab.value,
                "Rate" => b.rate_mult *= ab.value,
                "Range" => {
                    b.range_mult += ab.value;
                    b.range_life_mult += ab.value;
                }
                "CamoDetect" => b.camo = true,
                "AbilityCooldown" => b.ability_cd_mult += ab.value - 1.0,
                "DamageType" => b.immune = Some(b.immune.unwrap_or(u32::MAX) & ab.value as u32),
                _ => {}
            }
        }
    }

    /// EnablePathTargetZoneAction.EnablePathTargetZone (@0x180f7c900): every path segment whose
    /// point is within the zone's range (PathManager.GetPathSegmentsInRange, distance^2 <
    /// range^2) gets canTargetSegment; then Tower.UpdateThrowCache for every tower (recording
    /// map_mushroomgrotto_dart_205_r40: the dark track is targetable only where the centre
    /// mushroom's init zone of 45 reaches).
    fn logic_enable_zone(&mut self, z: &TargetZoneDef) {
        let r2 = z.range * z.range;
        for (pi, sg) in self.track_segs.iter().enumerate() {
            for (k, q) in sg.iter().enumerate() {
                if (q[0] - z.pos[0]).powi(2) + (q[1] - z.pos[1]).powi(2) < r2 {
                    if let Some(v) = self.track_seg_ok.get_mut(pi).and_then(|v| v.get_mut(k)) {
                        *v = true;
                    }
                }
            }
        }
        for t in 0..self.towers.len() {
            for set in self.towers[t].track_sets.iter_mut() {
                set.sig = 0;
                if let Some(sp) = set.supply.as_mut() {
                    sp.2 = [9; 3];
                }
            }
        }
    }

    /// MapAction.Init: enableOnInit zones.
    pub(crate) fn logic_init_zones(&mut self) {
        let zones: Vec<TargetZoneDef> = self.logic.def.target_zones.iter().filter(|z| z.init).cloned().collect();
        for z in zones {
            self.logic_enable_zone(&z);
        }
    }

    /// StartMapTrigger and the catch-up of AfterRoundTrigger.CheckIfTriggered at a later start round.
    pub(super) fn logic_start(&mut self) {
        self.rebuild_spawn_until();
        let round = self.round as i32;
        // MapLoader.SetStartRound(GameModel.startRound) / UpdateRound(the round loaded at: startRound,
        // a save's round; 1-based) at load.
        self.logic.anim_start = self.start_round as i32 + 1;
        self.logic.anim_round = self.round as i32 + 1;
        // MovingPlatformAction (on by default since 2026-12-10: every Sanctuary recording is no
        // worse with it; RRBTD6_NO_PLATFORMS: off).
        if !env_flag!("RRBTD6_NO_PLATFORMS") {
            self.logic_platforms_authored();
            self.logic_platforms_goto(round, false);
        }
        // CheckIfTriggered: TriggerCond(0) || TriggerCond(1), then the trigger count.
        let round = round + ar_spawner_offset(1);
        let hits = self.logic_after_round_hits(|r, at, nth, primes, missed, skip| {
            let hit = LogicState::after_round_cond(r - 1, at, nth, primes, missed, skip)
                || LogicState::after_round_cond(r, at, nth, primes, missed, skip);
            if hit {
                skip.1 = LogicState::after_round_count(r - 1, at, nth, primes);
            }
            hit
        }, round);
        // (A RotateAreaAction caught up here turns at once: GotoPostAction with the trigger count.)
        self.logic.catch_up = Some(hits.iter().map(|&(e, i)| (self.logic.def.events[e].id, self.logic.round_skip[e][i].1)).collect());
        // INFERRED P-STARTMAPFIRST: the StartMap events run before the AfterRound catch-up. The
        // catch-up isn't in AfterRoundTrigger.Init (VERIFIED-DECOMP 58.2 @0x1812b99b0: it only
        // subscribes OnRoundEnd / OnRoundSet); OnRoundSet (@0x1812b9c40) queues it as a process, and
        // StartMapTrigger fires from its own Process (@0x1812cf500). Recordings pending_574/
        // map_features/map_polyphemus_water_r40 and _eye_r6 (CHIMPS, loaded at round 6):
        // TriggerEyeClose's AreaActive(EyeClickArea, true) stays, after map start's "false" (the Sub
        // on the water gets no Water buffs). RRBTD6_NO_STARTMAPFIRST: both in one event pass.
        if !env_flag!("RRBTD6_NO_STARTMAPFIRST") {
            self.logic_trigger_at(|_, _, t| matches!(t, Trigger::StartMap));
            self.logic_trigger_at(|e, i, _| hits.contains(&(e, i)));
        } else {
            self.logic_trigger_at(|e, i, t| matches!(t, Trigger::StartMap) || hits.contains(&(e, i)));
        }
        self.logic.catch_up = None;
        // (P-REGENLOAD is gone: OnMapLoadedWithActiveRegenRemovableTrigger fires only from SetSaveData,
        // VERIFIED-DECOMP 58.2 @0x1812c8220, when a saved game is loaded; never in a new game.
        // What it stood for is P-ARSPAWNERROUND + P-STARTMAPFIRST.)
    }

    /// The (event, trigger) pairs of AfterRound triggers `cond` passes for round `r`.
    fn logic_after_round_hits(&mut self, mut cond: impl FnMut(i32, i32, i32, bool, bool, &mut (bool, i32)) -> bool, r: i32) -> Vec<(usize, usize)> {
        let l = &mut self.logic;
        if l.round_skip.len() != l.def.events.len() {
            l.round_skip = l.def.events.iter().map(|e| vec![(false, 0); e.triggers.len()]).collect();
        }
        let mut hits = Vec::new();
        for (e, ev) in l.def.events.iter().enumerate() {
            for (i, t) in ev.triggers.iter().enumerate() {
                if let Trigger::AfterRound { round: at, nth, primes, missed } = t {
                    if cond(r, *at, *nth, *primes, *missed, &mut l.round_skip[e][i]) {
                        hits.push((e, i));
                    }
                }
            }
        }
        hits
    }

    /// VERIFIED-DECOMP P-ROUNDREMOVE: RoundRemoveable.OnRoundEnd (58.2 @0x1812b0ea0, on the OnEarlyRoundEnd event): while it
    /// is being removed, one round less; at 0 AddSharedCash(cashReward) (not doubled by Double Cash), its "$n" text, the
    /// sold event and Map.DestroyRemoveable.
    fn logic_round_removeables(&mut self) {
        for i in 0..self.logic.removeables.len() {
            let Some(left) = self.logic.removeables[i].removing.map(|n| n - 1) else { continue };
            self.logic.removeables[i].removing = Some(left);
            if left > 0 {
                continue;
            }
            self.logic.removeables[i].removing = None;
            let (reward, p, secs) = { let d = &self.logic.def.removeables[i]; (d.reward, d.reward_pos, d.reward_secs) };
            // VERIFIED-DECOMP P-REMOVEREWARD: cashReward is the map's own number, which no mode's Mutate reaches
            // (ModifyAllCashModModel 58.2 @0x181489920 scales the GameModel's): whole in Half Cash, and paid in Deflation.
            // RRBTD6_NO_REMOVEREWARD.
            if std::env::var_os("RRBTD6_NO_REMOVEREWARD").is_some() { self.earn(reward as f64); } else { self.add_cash_shared(reward as f64); }
            self.text_fx.push(([p[0], p[2]], "CashUpThreeMines".into(), format!("${}", crate::tower_xp::format_n0(reward as f64)), secs, p[1]));
            self.logic_destroy_removeable(i);
        }
    }

    /// CustomMushroomGrottoRemoveable.OnRemoveableSold / LoadStartingLight (VERIFIED-DECOMP P-LASTMUSHROOM, 58.2 @0x18128c240 /
    /// @0x18128bed0): for sale once no removeable but its own kind is left. RRBTD6_NO_LASTMUSHROOM: never.
    fn logic_last_mushroom(&mut self) {
        let left = self.logic.def.removeables.iter().zip(self.logic.removeables.iter()).any(|(d, s)| !d.after_others && !s.sold);
        for i in 0..self.logic.removeables.len() {
            if self.logic.def.removeables[i].after_others && !env_flag!("RRBTD6_NO_LASTMUSHROOM") {
                self.logic.removeables[i].active = !left;
            }
        }
    }

    /// The rounds removeable `i` still needs, once bought (RoundRemoveable).
    pub fn removeable_rounds(&self, i: usize) -> Option<i32> {
        self.logic.removeables.get(i)?.removing
    }

    /// Those being removed, with the rounds they still need (a map save's).
    pub(crate) fn removing_removeables(&self) -> Vec<(usize, i32)> {
        self.logic.removeables.iter().enumerate().filter_map(|(i, r)| Some((i, r.removing?))).collect()
    }

    /// A loaded save's removeable `i`, still `left` rounds from gone.
    pub(crate) fn restore_removing(&mut self, i: usize, left: i32) -> bool {
        let known = self.logic.def.removeables.get(i).is_some_and(|d| d.rounds > 0) && !self.logic.removeables[i].sold;
        if known {
            self.logic.removeables[i].removing = Some(left);
        }
        known
    }

    /// AfterRoundTrigger.OnRoundEnd: TriggerCond(1) is the round index that just finished.
    pub(super) fn logic_round_end(&mut self) {
        self.logic_round_removeables();
        // (Pre-increment here: self.round is the round index that just ended; the Spawner's round is
        // already the next one, 1-based: + 2.)
        let round = self.round as i32 + ar_spawner_offset(2);
        let hits = self.logic_after_round_hits(|r, at, nth, primes, missed, skip| LogicState::after_round_cond(r, at, nth, primes, missed, skip), round);
        self.logic.in_round_end = true;
        self.logic_trigger_at(|e, i, _| hits.contains(&(e, i)));
        self.logic.in_round_end = false;
        // InGame.RoundEnd -> UpdateRoundForMap(highestCompletedRound + 2, false) (VERIFIED-DECOMP 58.2).
        self.logic.anim_round = self.round as i32 + 2;
    }

    /// AfterRoundTrigger.OnRoundSet (VERIFIED-DECOMP @0x180f7a500): the round set (a later start,
    /// sandbox Set Round) checks TriggerCond(1), the round index now (recording
    /// map_coveredgarden_dart_205_r40: the game set to round 40 has cycled its windows to round
    /// index 39's).
    /// (A RotateAreaAction turns at once here too, to the trigger count: recording
    /// map_geared_dart_205_r40, no spin before round 40's end.)
    /// ShipCaptureControllerModel.GetLeftShipStatus / GetRightShipStatus (@0x181131a10 /
    /// @0x181131a20) for round index `r`.
    fn ship_status(r: i32, left: bool) -> i32 {
        let by10 = |k: i32| match k { 0..=3 | 9 => 2, 4..=7 => 3, 8 => 1, _ => 0 };
        let by15 = |k: i32| match k { 0..=8 | 14 => 2, 9..=12 => 3, 13 => 1, _ => 0 };
        if r > 38 {
            let (a, b) = if left { (30, 15) } else { (40, 25) };
            let v = if r - a < 0 { r - b } else { r - a };
            by15(v % 15)
        } else if left {
            by10((r + 5) % 10)
        } else {
            by10(r % 10)
        }
    }

    /// ShipCaptureController's four Animators, whether each has "Arriving" on (VERIFIED-DECOMP 58.2 UpdateShips @0x1812ce700,
    /// ShipAnimHandler.Arrive / Leave @0x18182dc80 / @0x18182dd50): a ship arriving or docked, the planks with a docked ship only.
    /// With them the round they are for and the count of rounds set: OnRoundStart (@0x1812ce4a0) moves them on from the round before
    /// and snaps them after any other, MatchReady and OnRoundSet always snap.
    pub fn ship_anims(&self) -> Option<([(&str, bool); 4], (i32, u32))> {
        let [ls, rs, lp, rp] = self.logic.def.ship_capture.as_ref()?.anims.as_slice() else { return None };
        let (r, sets) = self.logic.ship_shown;
        let r = if r < 0 { self.round as i32 } else { r };
        let (l, rt) = (Self::ship_status(r, true), Self::ship_status(r, false));
        let on = |s: i32| s == 1 || s == 2;
        Some(([(ls, on(l)), (rs, on(rt)), (lp, l == 2), (rp, rt == 2)], (r, sets)))
    }

    /// ShipCaptureController.UpdateShips -> UpdateActivePaths (@0x180f8f010): a side whose ship's
    /// state changed has its paths made active iff docked (recording map_shipcapture_dart_205_r40:
    /// round 40 runs on the right ship's two paths only, TR / BR alternately).
    fn logic_ship_capture(&mut self, r: i32, heard: bool) {
        let Some(sc) = self.logic.def.ship_capture.clone() else { return };
        let (l, rt) = (Self::ship_status(r, true), Self::ship_status(r, false));
        let (ol, orr) = self.logic.ship_states;
        if l != ol {
            for &id in &sc.left {
                self.logic_action(Action::Path { id, active: l == 2 });
            }
        }
        if rt != orr {
            for &id in &sc.right {
                self.logic_action(Action::Path { id, active: rt == 2 });
            }
        }
        self.logic.ship_states = (l, rt);
        self.logic.ship_shown = (r, self.logic.ship_shown.1 + !heard as u32);
        // (UpdateShips @0x180f8f160: each side whose state changed as a round starts; setting the round says nothing.)
        for (now, was) in [(l, ol), (rt, orr)] {
            // (MatchReady @0x1812ce480 has set the states by the first round's start: that one says nothing.)
            if !heard || now == was || was == 0 {
                continue;
            }
            if now == 1 {
                self.sound(&sc.dock_sounds, Room::plain("ShipDock", 1));
            } else if now == 2 {
                self.sound(&sc.planks_sounds, Room::plain("PlanksDeployed", 1));
            } else if now == 3 {
                self.sound(&sc.depart_sounds, Room::plain("ShipDepart", 1));
                self.sound(&sc.break_sounds, Room::plain("PlanksBreak", 1));
            }
        }
        // (Its Map.UpdateActivePaths runs whether or not a side changed.)
        self.logic_throw_caches();
    }

    /// VERIFIED-DECOMP P-PATHTHROWCACHE: Map.UpdateActivePaths (58.2 @0x1812a0580, from PathActiveAction
    /// @0x1812c8860 and ShipCaptureController) and Map.BlockersChanged (@0x18128fb80, an area with
    /// blockers coming or going) call Tower.UpdateThrowCache on every tower: each Attack's
    /// TrackTargetSupplier.ThrowCacheUpdated (@0x181134800) sets generatePoints, so its next Process
    /// makes and shuffles its points again. Recordings fullgame_hard/fg_hard_shipcapture rt 1004,
    /// fg_hard_onetwotree 1007, fg_hard_midnightmansion 2134: the Ninja's 67 / 28 / 57 Caltrops points
    /// shuffled as each round starts; fg_hard_quarry from round 40, whose path opens;
    /// more_combo7/cmb3916 rt 189, Quarry's MOAB path: the Spike Factory's 24 points become 48.
    /// RRBTD6_NO_PATHTHROWCACHE.
    /// P-ROUNDTHROWCACHE: a list the round's own event makes (onlyTargetPathsWithBloons) is flagged too and made a second
    /// time in its Process: recording rt_0297 (ShipCapture) rt 1473, 3602, 4355: Spike Storm's four lists and Silas's Ice Wall's
    /// at the round set, then the main list, its throw, and the five again; SkullTweak's rt_0092 rt 1744 only the first time.
    /// RRBTD6_NO_ROUNDTHROWCACHE.
    /// VERIFIED-DECOMP P-ABILTHROWCACHE: Tower.UpdateThrowCache (58.2 @0x180d17790) walks the getter ActivateAttack.Activate
    /// uses to reach the weapons under its attacks, so the abilities' attacks too, used or not. Recordings hr_gwendolin_cargo_l15
    /// and hr_ezili_cargo_l15 rt 29 (no list but the ability's: 4 -> 12 and 8 -> 18 points), more_combo3/cmb1767 rt 2422 and
    /// cmb1281 rt 1034 (Spike Storm's four after the tower's own). RRBTD6_NO_ABILTHROWCACHE.
    fn logic_throw_caches(&mut self) {
        if env_flag!("RRBTD6_NO_PATHTHROWCACHE") {
            return;
        }
        self.acid_throw_caches();
        for t in 0..self.towers.len() {
            let Some(keys) = self.tier(t).map(|tr| {
                let abil = tr.abilities.iter().flat_map(|a| a.activate.iter()).flat_map(|x| x.attacks.iter()).filter(|_| !env_flag!("RRBTD6_NO_ABILTHROWCACHE"));
                tr.attacks.iter().chain(abil).filter(|a| !a.track_only_bloons).map(|a| a.model_name.clone()).collect::<Vec<_>>()
            }) else { continue };
            let round_lists = !env_flag!("RRBTD6_NO_ROUNDTHROWCACHE");
            for set in self.towers[t].track_sets.iter_mut() {
                if !keys.contains(&set.key) {
                    set.cache_pending |= round_lists;
                    continue;
                }
                set.sig = 0;
                if let Some(sp) = set.supply.as_mut() {
                    sp.2 = [9; 3];
                }
            }
        }
    }

    /// P-ACIDTHROWCACHE: the Alchemist's TargetTrackOrDefaultAcidPool too makes and shuffles its points again on
    /// Tower.UpdateThrowCache (its ThrowCacheUpdated is TrackTargetSupplier's, as P-ACIDMODEL): combo cmb3521 rt 2147,
    /// OneTwoTree, a blocker plot goes as the round starts and the 0-1-4's 12 points are drawn anew.
    /// RRBTD6_NO_ACIDTHROWCACHE.
    pub(crate) fn acid_throw_caches(&mut self) {
        if env_flag!("RRBTD6_NO_ACIDTHROWCACHE") {
            return;
        }
        for a in self.towers.iter_mut().filter_map(|t| t.acid_pts.as_mut()) {
            a.2.1 = u32::MAX;
        }
    }

    pub(crate) fn logic_round_set(&mut self) {
        let round = self.round as i32;
        let ar = round + ar_spawner_offset(1);
        if !env_flag!("RRBTD6_NO_PLATFORMS") {
            self.logic_platforms_goto(round, true);
            // P-PHOENIXNOAREA: TowerCreateTower.Process makes the Phoenix in its tower's first turn, so where the round set has
            // just put that tower: _toplevel/rt_0099 rt 1, both at (90.81, 92.55), the Wizard placed at (76, 86).
            if !env_flag!("RRBTD6_NO_PHOENIXNOAREA") {
                for t in 0..self.towers.len() {
                    let Some(par) = self.towers[t].sub.as_ref().filter(|s| s.spec.circle.is_some() && s.age < 0.0).map(|s| s.parent) else { continue };
                    if let Some(at) = self.towers.iter().find(|x| x.id == par).map(|x| x.pos) {
                        self.towers[t].pos = at;
                    }
                }
            }
        }
        // ShipCaptureController.OnRoundSet (@0x180f8eef0): the ships for the round now.
        self.logic_ship_capture(round, false);
        // P-ARSPAWNERROUND: as at the start, CheckIfTriggered (TriggerCond(0) || TriggerCond(1), the
        // count from CurrentRound - 1) with the 1-based Spawner round: the round index or the next
        // (recording mp_quarry_sub, CHIMPS set to index 39: the round-39 event has taken the
        // Removable away by frame 0). Off: TriggerCond(1) on the round index, as before.
        let spawner = ar != round;
        let hits = self.logic_after_round_hits(
            |r, at, nth, primes, missed, skip| {
                (spawner && LogicState::after_round_cond(r - 1, at, nth, primes, missed, skip)) || LogicState::after_round_cond(r, at, nth, primes, missed, skip)
            },
            ar,
        );
        let counts: Vec<(i64, i32)> = hits
            .iter()
            .filter_map(|&(e, i)| match self.logic.def.events[e].triggers[i] {
                Trigger::AfterRound { round: at, nth, primes, .. } => Some((self.logic.def.events[e].id, LogicState::after_round_count(round, at, nth, primes))),
                _ => None,
            })
            .collect();
        self.logic.catch_up = Some(counts);
        self.logic_trigger_at(|e, i, _| hits.contains(&(e, i)));
        self.logic.catch_up = None;
    }

    /// StartRoundTrigger.OnRoundStart (TriggerCond): `round` is the round starting, counted from the
    /// game's start round with countFromStartRound.
    pub(super) fn logic_round_start(&mut self, start_round: i32) {
        let current = self.round as i32;
        // ShipCaptureController.OnRoundStart (@0x180f8ef00).
        self.logic_ship_capture(current, true);
        // P-STARTROUNDONE (VERIFIED-DECOMP 58.2 StartRoundTrigger.TriggerCond @0x1812cfb90, Spawner.StartRound @0x1812b4cb0,
        // SetRound @0x1812b4c10): it tests Spawner.spawnedRound, which StartRound has just raised: the round index + 1 (less
        // GameModel.startRound - 1), and with usePrimeNumbers one more. Recording gaps_play/play_sanctuary rt 1: Sanctuary's
        // platforms ("round 1, every round") move in the first round already. RRBTD6_NO_STARTROUNDONE.
        let one = !env_flag!("RRBTD6_NO_STARTROUNDONE") as i32;
        self.logic_trigger(|t| matches!(t, Trigger::StartRound { round, nth, primes, from_start }
            if {
                let r = current + one - if *from_start { start_round } else { 0 };
                LogicState::after_round(r, *round, *nth, false) || *primes && LogicState::after_round(r + one, i32::MAX, 0, true)
            }));
    }

    /// SimTimeElapsedTrigger.Process, each frame. `play` and `round_time` are the frame counts it
    /// reads. STAND-IN: counts from the game's start and doesn't restart after firing, so an event
    /// that repeats fires once per frame only if it isn't `once`; RepeatableTrigger isn't modelled.
    pub(super) fn logic_sim_time(&mut self, play: u32, round_time: u32) {
        if self.logic.def.events.is_empty() {
            // (A map with gizmos and no map events: TrickyTracks' trains.)
            self.gizmos_process();
            return;
        }
        // MovingPlatformAction.Process runs before the towers' attacks (recording
        // map_features_new/map_sanctuary_platforms_r40: the riding Dart throws at rt 320 from where
        // the platform has carried it that frame; after the towers it throws a frame late).
        // RRBTD6_PLAT_LATE: after the towers, as RotateAreaAction.
        if !env_flag!("RRBTD6_NO_PLATFORMS") && !env_flag!("RRBTD6_PLAT_LATE") && !env_flag!("RRBTD6_PLAT_NOPROC") {
            self.logic_platforms_process();
        }
        let lost = std::mem::take(&mut self.logic.lives_lost);
        if lost > 0.0 {
            self.logic_lives_lost(lost, self.start_lives);
        }
        self.gizmos_process();
        self.logic_releases_process();
        // SimTimeElapsedTrigger.Process (VERIFIED-DECOMP @0x1812cf210): clock - startedCountingAt >= timeFrames.
        let starts = std::mem::take(&mut self.logic.sim_start);
        let cut = self.logic.time_cut.clone();
        let cut = |e: usize| cut.iter().filter(|c| c.0 == e).map(|c| c.1).sum::<u32>();
        let since = |e: usize, i: usize| starts.iter().find(|s| s.0 == (e, i)).map_or((0, 0), |s| s.1);
        self.logic_trigger_at(|e, i, t| {
            matches!(t, Trigger::SimTime { frames, round_time: rt } if { let s = since(e, i); if *rt { round_time.saturating_sub(s.1) } else { (play as i64).saturating_sub(s.0).clamp(0, u32::MAX as i64) as u32 } } >= frames.saturating_sub(cut(e)))
        });
        if self.logic.sim_start.is_empty() {
            self.logic.sim_start = starts;
        } else {
            // (An action in there turned an event on: keep both, the newer first.)
            let newer = std::mem::take(&mut self.logic.sim_start);
            self.logic.sim_start = newer.iter().cloned().chain(starts.into_iter().filter(|s| !newer.iter().any(|n| n.0 == s.0))).collect();
        }
    }

    /// Map.InteractableClicked (a player's tap on a map prop, or a finished click sequence): the
    /// active events' Click triggers of that name (spaces or underscores alike). RRBTD6_NO_MAPCLICK:
    /// none.
    /// Frames since the game's start.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// The map's tappable props (map_clicks.rs).
    pub fn map_clicks(&self) -> &[ClickDef] {
        &self.logic.def.clicks
    }

    /// map_click by index in `map_clicks` (co-op's MapClick action).
    pub fn map_click_index(&mut self, i: usize) -> bool {
        match self.logic.def.clicks.get(i).map(|c| c.name.clone()) {
            Some(n) => self.map_click(&n),
            None => false,
        }
    }

    pub fn map_click(&mut self, name: &str) -> bool {
        if env_flag!("RRBTD6_NO_MAPCLICK") {
            return false;
        }
        let key = name.replace(' ', "_");
        // VERIFIED-DECOMP P-CLICKGATE (SetToOriginalState @0x181824200): a prop only an event's EnableGameObjectAction turns on starts
        // inactive (EnableGameObjectAction.SetToOriginalState @0x181824200 turns a turnOn action's
        // objects off) and can't be tapped (SimRecorder: "# mapitem click DoorClick ... active 0" and
        // "# mapclick_inactive" before Luminous Cove's cave is ready, mapmech_luminouscove_*) until
        // the event runs (ClickActive). RRBTD6_NO_CLICKGATE: always tappable.
        if self.logic.clicks_off.contains(&key) && !env_flag!("RRBTD6_NO_CLICKGATE") {
            return false;
        }
        let now = self.round_clock;
        let mut any = false;
        for e in 0..self.logic.def.events.len() {
            for i in 0..self.logic.def.events[e].triggers.len() {
                let Trigger::Click { name: n, cd } = &self.logic.def.events[e].triggers[i] else { continue };
                if !self.logic.events_active[e] || n.replace(' ', "_") != key {
                    continue;
                }
                let cd = *cd as i64;
                let last = self.logic.click_last.iter().find(|c| c.0 == (e, i)).map_or(-cd, |c| c.1);
                if cd > 0 && now < cd + last {
                    continue;
                }
                match self.logic.click_last.iter_mut().find(|c| c.0 == (e, i)) {
                    Some(c) => c.1 = now,
                    None => self.logic.click_last.push(((e, i), now)),
                }
                any = true;
                self.logic.triggered[e][i] = true;
                self.logic_check_event(e);
            }
        }
        any
    }

    /// The RotateAreaActions turning their area now: their loop sound plays (Process @0x180f8d720).
    pub fn turning_areas(&self) -> Vec<i64> {
        let now = self.steps as i64;
        self.logic.spins.iter().filter(|s| s.5.iter().any(|&at| at <= now && now - at < s.4)).map(|s| s.0).collect()
    }

    /// The map's events have a RotateAreaAction (towers can move with an area).
    #[allow(dead_code)]
    pub(crate) fn logic_turns_areas(&self) -> bool {
        self.logic.def.events.iter().any(|e| e.actions.iter().any(|a| matches!(a, Action::RotateArea { .. })))
    }

    /// RotateAreaAction.Process (VERIFIED-DECOMP @0x180f8d720), each frame: spins that have run
    /// durationFrames end; the rest turn the area by their count x rotationPerFrame
    /// (Map.RotateArea @0x180f5e130: the area's outline and holes about its pivot, then each
    /// tower on it: Tower.RotateAroundPivot @0x180c159d0, RotateTower adds the angle in degrees
    /// to its rotation, Vector2.RotateAroundPoint @0x180f45c20 turns its position by -angle).
    /// STAND-IN: a tower is on the area when the area is the first holding its centre; pets,
    /// grounded air units, the tower's own created areas and the catch-up at a later start round
    /// (GotoPostAction) aren't modelled.
    /// (After the towers' turn: recording map_geared_spike_204_r40, every throw during a turn
    /// ejects from where the tower stood before that frame's step.)
    pub(crate) fn logic_spin(&mut self) {
        if self.logic.def.events.is_empty() {
            return;
        }
        if !env_flag!("RRBTD6_NO_PLATFORMS") && env_flag!("RRBTD6_PLAT_LATE") {
            self.logic_platforms_process();
        }
        let now = self.steps as i64;
        for k in 0..self.logic.spins.len() {
            let (action, area, pivot, per, dur, _, _) = self.logic.spins[k];
            // VERIFIED-DECOMP P-SPINDROP: Process (@0x180f8d720) takes the first spin that has run out off its list and
            // returns: nothing turns that frame, a second spin still running included. Recording
            // fullgame_hard/fg_hard_geared rt 48103 (round 40, two spins at once). RRBTD6_NO_SPINDROP.
            if !env_flag!("RRBTD6_NO_SPINDROP") {
                if let Some(i) = self.logic.spins[k].5.iter().position(|&s| dur <= now - s) {
                    self.logic.spins[k].5.remove(i);
                    continue;
                }
            }
            // (updateThrowCache on the latest spin's last frame: (frame - its start) + 1 ==
            // durationFrames.)
            let last = self.logic.spins[k].5.last().is_some_and(|&s| now - s + 1 == dur);
            self.logic.spins[k].5.retain(|&s| dur > now - s);
            let n = self.logic.spins[k].5.iter().filter(|&&s| s <= now).count();
            if n == 0 {
                continue;
            }
            let a = n as f32 * per;
            self.logic.spins[k].6 += a;
            let born = self.logic.spin_born.get(&action).copied().unwrap_or(0);
            // P-PLANESPINORDER (as P-SPINORDER): a plane made before the action's first turn has its PathMovement (@0x1810a57a0) before
            // the gear turns it and, in the last frame, takes it off its path. Recording _toplevel/rt_0168 rt 1489: the Ace at its path's
            // point and 0.48 on about the gear's pivot, each frame of the turn, heading 50.7, then 27.6; rt 1728.
            // RRBTD6_NO_PLANESPINORDER.
            for t in 0..self.towers.len() {
                let now = self.sim_elapsed;
                if env_flag!("RRBTD6_NO_PLANESPINORDER") || !self.towers[t].air.as_ref().is_some_and(|x| x.pm_moved != u64::MAX && x.pm_moved != now && x.hm_born < born) || !self.on_area(t, area) {
                    continue;
                }
                let spec = self.tier(t).filter(|tr| tr.grapple.is_none()).and_then(|tr| tr.air.clone()).filter(|x| !x.patterns.is_empty());
                if let Some(spec) = spec {
                    self.fly_pattern(t, &spec);
                }
            }
            self.logic_turn_area(area, pivot, a, Some(born));
            if last {
                self.logic_throw_cache(area);
            }
        }
        self.logic.turned_new.clear();
        self.logic.turned_air.clear();
    }

    /// VERIFIED-RECORDING P-SPINSHOTROT: what a shot leaves as it is spent goes by its tower's rotation and place from before the gear
    /// turned it this frame, also for a shot made since the gear's first turn (359). Recording cov_bosses/cov_boss_bloonarius_elite_t4
    /// (Geared) rt 471 and 1035: the Ice Paragon's ShardSpawnerSpawner leaves at -133.83124, the tower's rotation at 470, not -134.01874.
    /// `made`: the frame the shot was made in; one made since the first turn gives only the rotation (`newer`): the beam's first BeamHitProjectile
    /// stands at the tower's turned place, (-77.73097, 40.76095). Off by default (no code found yet): RRBTD6_SPINSHOTROT=1; RRBTD6_NO_SPINSHOTNEW.
    pub(crate) fn logic_before_turn(&self, tower: u64, made: u64, newer: bool) -> Option<(Option<f32>, [f32; 2])> {
        self.logic.turned_from.iter().find(|x| x.0 == tower && x.3 == self.sim_elapsed && (made < x.4 || newer && !env_flag!("RRBTD6_NO_SPINSHOTNEW")) && env_flag!("RRBTD6_SPINSHOTROT")).map(|x| (x.1, x.2))
    }

    /// Whether a spin is on whose action first turned after `made`.
    pub(crate) fn logic_spin_newer(&self, made: u64) -> bool {
        self.logic.spins.iter().any(|s| !s.5.is_empty() && self.logic.spin_born.get(&s.0).is_some_and(|&b| b > made))
    }

    /// P-SPINBETWEEN (the process list's order, as P-SPINORDER): the action's turn is due before a heli made since its first one moves,
    /// so that one is pushed off the older helis where the gear has left them. Recording more_combo4/cmb2368 rt 2422: the Comanche of
    /// 2306 comes within 30 of the Heli of rt 1; its velocity has the Heli's place after the turn. RRBTD6_NO_SPINBETWEEN.
    pub(crate) fn logic_air_turns_before(&mut self, t: usize) {
        if self.logic.air_turns.is_empty() || env_flag!("RRBTD6_NO_SPINBETWEEN") {
            return;
        }
        let made = self.towers[t].air.as_ref().map_or(0, |a| a.hm_born);
        if self.logic.air_turns.iter().all(|x| x.3 <= made) {
            self.logic_air_turns();
        }
    }

    /// VERIFIED-DECOMP P-COMANCHESPIN (as P-SPINORDER; RootObject.add_process 58.2 @0x181281750 lists a RotateAreaAction with its first
    /// turn, ComancheDefence.Process @0x181039080 comes in its tower's place): a mini made in the frame of a turn is on the gear by
    /// then when its Heli is older than the action's first turn, and turns with it. Recording retake/cmb2368 rt 1291 (Geared): the mini
    /// is first at (200.208, -44.515), heading -77.461, not at its spot of (200, -45.169). RRBTD6_NO_COMANCHESPIN.
    pub(crate) fn logic_spin_older_than_due(&self) -> bool {
        !self.comanche_due.is_empty() && !self.logic.spins.is_empty() && !env_flag!("RRBTD6_NO_COMANCHESPIN")
            && self.comanche_due.iter().all(|x| self.towers.get(x.0).is_some_and(|tw| self.logic.spins.iter()
                .all(|sp| self.logic.spin_born.get(&sp.0).is_some_and(|&b| tw.placed_elapsed < b))))
    }

    /// The turns P-SPINORDER left for after the helis' own move.
    pub(crate) fn logic_air_turns(&mut self) {
        for (id, pivot, a, _) in std::mem::take(&mut self.logic.air_turns) {
            let (sn, cs) = crt_sin_cos(-a);
            let pv = [pivot[0], -pivot[1]];
            let Some(u) = self.towers.iter_mut().find(|x| x.id == id).and_then(|x| x.air.as_mut()) else { continue };
            let (dx, dy) = (u.pos[0] - pv[0], -u.pos[1] - pv[1]);
            u.pos = [dx * cs - dy * sn + pv[0], -(dy * cs + dx * sn + pv[1])];
            u.hm_rot += a * turn_rad2deg();
            u.pm_rot += a * turn_rad2deg();
            if env_flag!("DBGR") {
                eprintln!("DBGAIRTURN rt {} tower {id} by {} pos {:?} rot {}", self.round_clock, a * turn_rad2deg(), u.pos, u.hm_rot);
            }
        }
    }

    /// A tower placed on an area the start's catch-up turned this step: in the game it was placed
    /// first and GotoPostAction moved it with updateThrowCache off (SimRecorder OM lines: a tower
    /// on Geared's gear is on the move from rt 1, none on Tutorial). STAND-IN for that order.
    pub(crate) fn logic_placed_on_caught_area(&mut self, id: u64) {
        let step = self.steps as u64;
        let Some(t) = self.towers.iter().position(|x| x.id == id) else { return };
        let pos = self.towers[t].pos;
        let area = self.areas.iter().find(|ar| ar.id != 0 && Self::in_area(pos, ar)).map(|ar| ar.id);
        if area.is_some_and(|a| self.logic.caught_areas.iter().any(|&(c, s)| c == a && s == step)) {
            self.towers[t].on_the_move = true;
            self.pm_tower_repositioned(t);
        }
    }

    /// HYPOTHESIS P-AIRATTACH (timing from the recording; the copy VERIFIED-DECOMP): AirUnit.Attatched
    /// (58.2 @0x18100c7d0) does TransformBehavior.Set (@0x181378d10: copies position and rotation)
    /// from the tower's transform, and Map.MoveArea / RotateArea (@0x180f5ce40 / @0x180f5e130) move
    /// only towers and grounded air units (Map.TryToGroundAirUnit: save loading and Rosalia only).
    /// Yet a plane its PathMovement hasn't moved yet (or made this frame) starts where an area move
    /// has put its tower: recording update58/rt_0026, the Ace on Sanctuary's platform carried from
    /// 20 to 19.97561 in the first frame, its 8 radial darts leave from x 19.97561 (the clone's from
    /// 20); so its Attatched copy comes after that move. RRBTD6_NO_AIRATTACH.
    fn air_follow_unattached(&mut self, t: usize) {
        if env_flag!("RRBTD6_NO_AIRATTACH") {
            return;
        }
        let now = self.sim_elapsed;
        let (pos, rot) = (self.towers[t].pos, self.towers[t].game_rot.unwrap_or(0.0));
        let patterns = self.tier(t).and_then(|x| x.air.as_ref()).is_some_and(|a| !a.patterns.is_empty());
        if patterns && self.areas.iter().any(|ar| self.air_grounded(t, ar.id)) {
            return;
        }
        if let Some(a) = self.towers[t].air.as_mut().filter(|a| a.hm_born == now || (patterns && a.pm_moved == u64::MAX)) {
            a.pos = pos;
            if patterns {
                a.pm_rot = rot;
            }
        }
    }

    /// PathMovement.TowerRepositioned (VERIFIED-DECOMP 58.2 @0x1810a69e0, Tower.towerRepositioned
    /// fired at the end of Tower.MoveTower / PositionTower with !updateThrowCache): going on the
    /// move it keeps the tower's (moved) position as beforeOnTheMovePos; coming off it, onPath and
    /// onTheMove go false. PathMovement.Process lays the path from beforeOnTheMovePos while on the
    /// move: recording update58/rt_0026, the Ace's plane on Sanctuary's moving platform at rt 2
    /// is at 19.97561 + its take-off step (19.981697), not from the tower's new 19.903526.
    /// P-PMONTHEMOVE, RRBTD6_NO_PMONTHEMOVE.
    fn pm_tower_repositioned(&mut self, t: usize) {
        if env_flag!("RRBTD6_NO_PMONTHEMOVE") || !self.tier(t).and_then(|x| x.air.as_ref()).is_some_and(|a| !a.patterns.is_empty()) {
            return;
        }
        let (on, pos) = (self.towers[t].on_the_move, self.towers[t].pos);
        if let Some(a) = self.towers[t].air.as_mut() {
            if !a.pm_otm && on {
                a.pm_otm_pos = pos;
                a.pm_otm = true;
            } else if a.pm_otm && !on {
                a.on_path = false;
                a.pm_otm = false;
            }
        }
    }

    /// P-HELIGROUNDED (VERIFIED-DECOMP 58.2): AirUnit.LateSetSaveMetaData (@0x18100d200) grounds every air unit of
    /// a loaded save on the area under it (Map.TryToGroundAirUnit @0x1812a02b0, groundedAirUnits), and Map.MoveArea /
    /// RotateArea then move it too (AirUnit.GroundedMoveBy @0x18100cd10 / GroundedRotateAroundPivot @0x18100cdd0).
    /// Recording lg_29, a Heli on Sanctuary's platform: each of its 8998 frames' steps is the tower's + velocity / 60;
    /// rt_0044 on Geared turns about the gear's pivot.
    /// P-PLANEGROUNDED: planes too: the shots leave from the moved spot and PathMovement.Process then takes its heading
    /// from there to the path's (lg_29 rt 2: Ace-005's darts 0.3293, 0.1455 off its spot of rt 1, heading -114.18), so
    /// a plane with no Process yet doesn't copy its tower's spot (P-AIRATTACH). RRBTD6_NO_PLANEGROUNDED: helis only.
    /// P-HOVERGROUNDED: a Bloonscrapper's too, an AirUnit as well (the same LateSetSaveMetaData, Map.MoveArea and RotateArea):
    /// lg_29 rt 7, the 0-0-4's first shot leaves from a spot 0.6636, 0.1418 on, what its platform has moved. Also cmb3374 rt 7-61 (Sanctuary). RRBTD6_NO_HOVERGROUNDED.
    /// `grounded_air`: those there at the start of a recording. RRBTD6_NO_HELIGROUNDED.
    fn air_grounded(&self, t: usize, area: i64) -> bool {
        if self.towers[t].hover.is_some() && !env_flag!("RRBTD6_NO_HOVERGROUNDED") {
            return self.grounded_air.contains(&self.towers[t].id) && self.on_area(t, area);
        }
        // VERIFIED-DECOMP P-BIRDGROUNDED (P-HELIGROUNDED's): a Beast Handler's bird of that save is an AirUnit too, grounded where its
        // handler stands. Recording cmb3953 (Sanctuary) rt 2..60 and 1237..: the 0-0-4's bird goes the platform's steps while it
        // rests, its resting place with it. RRBTD6_NO_BIRDGROUNDED.
        if self.grounded_air.contains(&self.towers[t].id) && self.towers[t].sub.as_ref().is_some_and(|s| s.spec.id == "Gyrfalcon") {
            return self.on_area(t, area) && !env_flag!("RRBTD6_NO_BIRDGROUNDED");
        }
        self.grounded_air.contains(&self.towers[t].id) && self.tier(t).and_then(|x| x.air.as_ref()).is_some_and(|x| x.heli.is_some() || (!x.patterns.is_empty() && !env_flag!("RRBTD6_NO_PLANEGROUNDED"))) && self.on_area(t, area) && !env_flag!("RRBTD6_NO_HELIGROUNDED")
    }

    /// The tower is in Map.areaTowers of `area`: the area it was made on (`Game::area_of`), else the
    /// first holding its centre now.
    /// Whether tower `t` stands on an area a MovingPlatformAction moves.
    pub(crate) fn on_platform(&self, t: usize) -> bool {
        self.logic.def.platforms.iter().any(|p| p.areas.iter().any(|&a| self.on_area(t, a)))
    }

    /// P-FORCEDSTILL (harness): a start tower the recorder forced stands on no area (`# placedarea k id -1`), so the
    /// start's GotoPostAction (@0x180f8d190 -> Map.RotateArea) never puts it on the move, though its spot is on the gear.
    pub(crate) fn logic_forced_still(&mut self, t: usize) {
        if self.towers[t].on_the_move && !env_flag!("RRBTD6_NO_FORCEDSTILL") {
            self.towers[t].on_the_move = false;
            self.pm_tower_repositioned(t);
        }
    }

    fn on_area(&self, t: usize, area: i64) -> bool {
        match self.area_of.get(&self.towers[t].id) {
            Some(&a) => a == area,
            None => self.areas.iter().find(|ar| ar.id != 0 && Self::in_area(self.towers[t].pos, ar)).is_some_and(|ar| ar.id == area),
        }
    }

    /// Tower.UpdateThrowCache for the towers on `area` (Map.RotateArea's updateThrowCache, the
    /// spin's last frame): each TrackTargetSupplier's ThrowCacheUpdated (@0x180e09ec0) sets
    /// generatePoints, so its next Process remakes and reshuffles its points (recording
    /// map_geared_spike_204_r40: a 10-point shuffle at the end of each turn of the gear).
    fn logic_throw_cache(&mut self, area: i64) {
        let on: Vec<usize> = (0..self.towers.len())
            .filter(|&t| self.on_area(t, area))
            .collect();
        for t in on {
            self.throw_cache_tower(t);
            // VERIFIED-DECOMP P-TURNSPOTS: the last frame of the turn (updateThrowCache) positions the tower with Tower.UpdateThrowLocation
            // (Tower.PositionTower @0x180c15230, 58.2 @0x180d17960), so its random spots are worked out again, as after a platform's
            // ride. Recordings _toplevel/rt_0168 rt 1801 (turn 1489 to 1728), cmb2942 rt 1201, cmb2994 rt 1501. RRBTD6_NO_TURNSPOTS.
            if !env_flag!("RRBTD6_NO_TURNSPOTS") {
                self.random_pos_moved(t);
            }
        }
    }

    /// `logic_throw_cache` for one tower.
    pub(crate) fn throw_cache_tower(&mut self, t: usize) {
        {
            self.towers[t].on_the_move = false;
            self.pm_tower_repositioned(t);
            // HYPOTHESIS P-THROWCACHEPOS: GeneratePoints measures from where the tower is now; the
            // supplier's stored centre (`args.0`, from its last pick) is stale after the gear has
            // carried the tower (recording map_geared_spike_204_mk rt 1158: 8 points from
            // (-86.7, -27.3), not 3 from the rt-1096 spot; its on-the-move picks between turns were
            // all under 8). RRBTD6_NO_THROWCACHEPOS.
            let here = self.towers[t].pos;
            let keep = env_flag!("RRBTD6_NO_THROWCACHEPOS");
            for set in self.towers[t].track_sets.iter_mut() {
                if !keep {
                    set.args.0 = here;
                }
                set.sig = 0;
                if let Some(sp) = set.supply.as_mut() {
                    sp.2 = [9; 3];
                }
            }
            // (And GeneratePoints runs at once, in that frame, as well as at the next Process: the
            // game's two 8-point shuffles at 1158 and 1159.)
            if !keep {
                for k in 0..self.towers[t].track_sets.len() {
                    if self.towers[t].track_sets[k].supply.is_some() {
                        self.track_supply_refresh_one(t, k);
                        self.towers[t].track_sets[k].sig = 0;
                        if let Some(sp) = self.towers[t].track_sets[k].supply.as_mut() {
                            sp.2 = [9; 3];
                        }
                    }
                }
            }
        }
    }

    /// P-PLANETURNSPOT (harness; VERIFIED-DECOMP AirUnit.GroundedRotateAroundPivot 58.2 @0x18100cdd0 sets the turned point,
    /// Tower.PositionTower adds a delta): where the opening turn (count x rotation at once) left an air unit placed at `from`,
    /// when the same turn puts its tower exactly at `tower`.
    pub(crate) fn opening_turn_spot(&self, from: [f32; 2], tower: [f32; 2]) -> Option<[f32; 2]> {
        for act in self.logic.def.events.iter().flat_map(|e| e.actions.iter()) {
            let Action::RotateArea { rotation, pivot, .. } = act else { continue };
            for n in 1..400 {
                let (sn, cs) = crt_sin_cos(n as f32 * (rotation * (std::f32::consts::PI / 180.0)));
                let pv = [pivot[0], -pivot[1]];
                let (dx, dy) = (from[0] - pv[0], -from[1] - pv[1]);
                let new = [dx * cs - dy * sn + pv[0], dy * cs + dx * sn + pv[1]];
                let at = [(new[0] - from[0]) + from[0], -((new[1] + from[1]) - from[1])];
                if at == tower {
                    return Some([new[0], -new[1]]);
                }
            }
        }
        None
    }

    /// Tower.RotateAroundPivot for one tower of a turning area.
    fn logic_turn_tower(&mut self, t: usize, pivot: [f32; 2], a: f32) {
        // (Tower.PositionTower with updateThrowCache off: on the move.)
        self.towers[t].on_the_move = true;
        // Tower.PositionTower (VERIFIED-DECOMP @0x180c15230): delta = new - Position, then
        // MoveTower's Position += delta, in the game's frame (recording
        // map_features_new/map_sanctuary_platforms_r40: the riding Dart's y). RRBTD6_NO_POSDELTA.
        let old = self.towers[t].pos;
        let turn = |old: [f32; 2]| {
            let (sn, cs) = crt_sin_cos(-a);
            let pv = [pivot[0], -pivot[1]];
            let (dx, dy) = (old[0] - pv[0], -old[1] - pv[1]);
            [dx * cs - dy * sn + pv[0], -(dy * cs + dx * sn + pv[1])]
        };
        let new = turn(old);
        // VERIFIED-DECOMP P-ROSAPIVOT: Rosalia, on the ground from her placement (Map.TryToGroundAirUnit), is turned by herself:
        // AirUnit.GroundedRotateAroundPivot (58.2 @0x18100cdd0) sets the turned point, without PositionTower's delta. Recording
        // cov_pairs/cov_pair_056 rt 1 (Geared): she is at y 24.75176, her tower at 24.751762. RRBTD6_NO_ROSAPIVOT.
        let now = self.sim_elapsed;
        let own = (self.tower_defs[self.towers[t].def].0 == "Rosalia" && !env_flag!("RRBTD6_NO_ROSAPIVOT"))
            .then(|| self.towers[t].air.as_ref().filter(|x| x.hm_born == now).map(|x| turn(x.pos)))
            .flatten();
        self.towers[t].pos = if env_flag!("RRBTD6_NO_POSDELTA") {
            new
        } else {
            let (gx, gy) = (old[0], -old[1]);
            let (dx, dy) = (new[0] - gx, -new[1] - gy);
            [dx + gx, -(dy + gy)]
        };
        self.pm_tower_repositioned(t);
        self.air_follow_unattached(t);
        // Tower.RotateTower (VERIFIED-DECOMP 58.2 @0x180d13750): TowerModel.doesntRotate
        // skips the turn unless forced, and RotateAroundPivot (@0x180d135f0) doesn't force
        // it (r9b 0; every other caller passes 1). RRBTD6_NO_DOESNTROTATE.
        if !self.tier(t).is_some_and(|x| x.doesnt_rotate) || env_flag!("RRBTD6_NO_DOESNTROTATE") {
            // VERIFIED-DECOMP P-SUBBASETURN: a sentry's Rotation starts as its projectile's (P-SENTRYPARAGON's useProjectileRotation) and
            // turns with the area, and its turret aims relative to it as it is (RotateToTarget.ApplyRotation 58.2 @0x18110ce60: aim less
            // Tower.Rotation, read back on top). Recording more_combo5/cmb2994 rt 2766: from -27.331978 it has turned to -72.33198,
            // the shot goes along -156.04643, not -156.04642. RRBTD6_NO_SUBBASETURN.
            // VERIFIED-DECOMP P-GUNDISPLAY: RotateToPointer.SetRotation (58.2 @0x18110b8a0) turns only the attack when its Entity has a display
            // behaviour (a DisplayModel of its own: Dartling 5-x-x, x-x-1 to x-x-3), rotateTower or not: parentRotationOffset = the
            // angle less Tower.Rotation, read back on top of what the area has turned the tower by. Recording fullgame_chimps/
            // fg_chimps_geared: W stays 0, then -0.1875 a frame; the beam at W + 14.79914, 8.986639 at rt 1154, not 8.98664.
            // RRBTD6_NO_GUNDISPLAY.
            let gun = !env_flag!("RRBTD6_NO_GUNDISPLAY")
                && self.tier(t).is_some_and(|x| x.attacks.iter().any(|a| a.own_display && a.turn_tower && !a.turn_on_emit && a.turn_rate.is_some_and(|r| r < 1e5)));
            let tw = &mut self.towers[t];
            let turned = a * turn_rad2deg();
            if gun {
                // (P-GUNBASE: turned before its gun's first turn.)
                if tw.gun_rel.is_none() && !env_flag!("RRBTD6_NO_GUNBASE") {
                    tw.gun_base = tw.game_rot.unwrap_or(0.0);
                }
                let rel = tw.gun_rel.unwrap_or(tw.game_rot.unwrap_or(0.0) - tw.gun_base);
                tw.gun_rel = Some(rel);
                tw.gun_base += turned;
            }
            match tw.sub_base.filter(|_| !env_flag!("RRBTD6_NO_SUBBASETURN")) {
                Some(b) => {
                    tw.sub_base = Some(b + turned);
                    tw.base_rot = b + turned;
                    tw.game_rot = tw.game_rot.map(|r| r + turned);
                }
                None if gun => tw.game_rot = Some(tw.gun_base + tw.gun_rel.unwrap_or(0.0)),
                None => tw.game_rot = Some(tw.game_rot.unwrap_or(0.0) + turned),
            }
            self.air_follow_unattached(t);
        }
        if let (Some(q), Some(x)) = (own, self.towers[t].air.as_mut()) {
            x.pos = q;
        }
        // VERIFIED-RECORDING P-MINIHELITURN (HM lines): a mini Comanche made this frame has its facing turned with the area too, as its place
        // is. Recording retake/cmb2368 rt 1291: made facing -77.273445 (the way out to it), it stands at -77.460945, and its first
        // missile leaves along -77.648445 a frame later. Off by default (seen only in recordings): RRBTD6_MINIHELITURN=1.
        if self.comanche_home.contains_key(&self.towers[t].id) && env_flag!("RRBTD6_MINIHELITURN") {
            if let Some(x) = self.towers[t].air.as_mut().filter(|x| x.hm_born == now) {
                x.hm_rot += a * turn_rad2deg();
            }
        }
    }

    /// P-SUBSPINORDER (as P-SPINORDER, the process list's order): RotateAreaAction.Process joins the list with the action's first turn,
    /// so a sub-tower made since is turned before its own turn and shoots from its new spot; an older one shoots first. Recordings
    /// more_combo5/cmb2994 rt 1224 (a Sentry of 1210, first turn 1126), cmb2942 rt 2669 (of 2414; 486). RRBTD6_NO_SUBSPINORDER.
    pub(crate) fn logic_spin_new(&mut self) {
        // (P-ATTACKTURN: the attacks' transforms follow their towers now.)
        self.logic.attack_rot.clear();
        if self.logic.spins.is_empty() || env_flag!("RRBTD6_NO_SUBSPINORDER") {
            return;
        }
        let now = self.steps as i64;
        for k in 0..self.logic.spins.len() {
            let (action, area, pivot, per, dur, _, _) = self.logic.spins[k];
            let list = &self.logic.spins[k].5;
            // (logic_spin: nothing turns in the frame a spin that has run out is dropped, P-SPINDROP.)
            if !env_flag!("RRBTD6_NO_SPINDROP") && list.iter().any(|&s| dur <= now - s) {
                continue;
            }
            let n = list.iter().filter(|&&s| s <= now && dur > now - s).count();
            if n == 0 {
                continue;
            }
            let ahead = std::mem::take(&mut self.logic.air_turns);
            let age = self.sim_elapsed as i64 - self.logic.spin_born.get(&action).copied().unwrap_or(0) as i64;
            for t in 0..self.towers.len() {
                // VERIFIED-DECOMP P-TOWERSPINORDER (Simulation.Simulate 58.2 @0x180bf99d0 runs the process list in creation order, as
                // P-SUBSPINORDER): a tower placed since the first turn, too. Recordings gaps_play/play_geared rt 33590 (Bomb Shooter of
                // 24211: its shot leaves the turned spot), cov_knowledge/cov_mkcash_05 rt 11242 (Quincy of 3526 sees Blue 4257 from the
                // turned spot, a frame earlier). Not one in the air: P-SPINORDER has those. RRBTD6_NO_TOWERSPINORDER.
                let tw = &self.towers[t];
                let newer = match tw.sub.as_ref() {
                    Some(s) => self.round_clock - s.born < age,
                    None => tw.air.is_none() && !env_flag!("RRBTD6_NO_TOWERSPINORDER") && self.logic.spin_born.get(&action).is_some_and(|&b| tw.placed_elapsed > b),
                };
                if newer && self.on_area(t, area) {
                    self.logic_turn_tower(t, pivot, n as f32 * per);
                    let id = self.towers[t].id;
                    self.logic.turned_new.push(id);
                    // VERIFIED-DECOMP P-SPINNEWSHOT (as P-SUBSPINORDER, Simulate 58.2 @0x180bf99d0: creation order): a mini Comanche made since is turned in the air too before it
                    // shoots, not only before it moves. Recording retake/cmb2368 rt 1292: made at 1291, its missile leaves
                    // (200.41408, -43.859005), where the gear has it by then, and it stands at (150, -43.96). RRBTD6_NO_SPINNEWSHOT.
                    let heli = self.tier(t).and_then(|x| x.air.as_ref()).is_some_and(|x| x.heli.is_some());
                    if heli && self.air_grounded(t, area) && !env_flag!("RRBTD6_NO_SPINNEWSHOT") {
                        self.logic.air_turns.push((id, pivot, n as f32 * per, 0));
                        self.logic.turned_air.push(id);
                    }
                }
            }
            self.logic_air_turns();
            self.logic.air_turns = ahead;
        }
    }

    /// VERIFIED-DECOMP P-ATTACKTURN: the direction of what a shot makes starts from its emittedBy Attack's own transform (Emission.GetDirection
    /// 58.2 @0x180f2e790: the attack's entity +0x48, transformBehaviorCache +0x50, rotation +0x60), and that follows the tower's once a
    /// frame in its own process (TransformBehavior.UpdatePositionFromParent @0x181378d80), before the gear turns the tower: until the
    /// tower's next turn it is one turn behind. Only the line of a LineProjectileEmission goes by Tower.Rotation itself. Recording
    /// cov_bosses/cov_boss_bloonarius_elite_t4 rt 471 (Geared): the Ice Paragon, turned to -134.01874, leaves its line shot along that,
    /// the line's first hit and the ShardSpawnerSpawner along -133.83124. RRBTD6_NO_ATTACKTURN.
    pub(crate) fn attack_rot(&self, owner: u64) -> Option<f32> {
        if self.logic.attack_rot.is_empty() || env_flag!("RRBTD6_NO_ATTACKTURN") {
            return None;
        }
        self.logic.attack_rot.iter().find(|x| x.0 == owner).map(|x| x.1)
    }

    /// P-ATTACKTURNHIT (P-ATTACKTURN's Emission.GetDirection 58.2 @0x180f2e790): what a hit makes (CreateProjectileOnContact) goes by that
    /// same transform. Recording exam_a_027 rt 77025 (Sanctuary): a Bomb Shooter 0-0-2 rides a platform that turns it by 0.23 a frame; the
    /// frags of a hit in that frame start from 131.10431, its rotation before the turn, not 131.3349. RRBTD6_NO_ATTACKTURNHIT.
    /// Only a turn of this very step: the hits come before the next one. Recording cov_boss_bloonarius_elite_t4 rt 404 (Geared): the
    /// Shurikens of the Ascended Shadow's flash bomb go by its rotation as the last step ended, -123.93225.
    pub(crate) fn attack_rot_hit(&self, owner: u64) -> Option<f32> {
        if env_flag!("RRBTD6_NO_ATTACKTURNHIT") || self.logic.attack_rot_step != self.steps as u64 { None } else { self.attack_rot(owner) }
    }

    /// Map.RotateArea (@0x180f5e130): area `area`'s outline and holes, then (with `towers`) the
    /// towers on it, turned by `a` radians about `pivot`.
    /// `towers`: the action's first turn (`spin_born`); None: the outline only.
    fn logic_turn_area(&mut self, area: i64, pivot: [f32; 2], a: f32, towers: Option<u64>) {
        {
            // In the game's frame (y up): x' = dx cos(-a) - dy sin(-a) + px, y' = dx sin(-a) + dy cos(-a) + py.
            let (sn, cs) = crt_sin_cos(-a);
            let pv = [pivot[0], -pivot[1]];
            let turn = |p: [f32; 2]| -> [f32; 2] {
                let (dx, dy) = (p[0] - pv[0], -p[1] - pv[1]);
                [dx * cs - dy * sn + pv[0], -(dy * cs + dx * sn + pv[1])]
            };
            let on: Vec<usize> = (0..self.towers.len())
                // (Map.areaTowers holds sub-towers too: recording map_geared_engineer_204_r40, the
                // Sentries on the gear turn with it.)
                .filter(|_| towers.is_some())
                // (The clone's base land, id 0, is first in its list; the game's BaseArea is last.)
                .filter(|&t| self.on_area(t, area))
                // (No hero rule: a tower the recorder forced in is on area -1, `area_of`; recordings
                // hero_maps/map_geared_churchill_l10_r40 and map_geared_farm_200_r40.)
                .collect();
            for ar in self.areas.iter_mut().chain(self.logic.pool.iter_mut()).filter(|ar| ar.id == area) {
                ar.points = ar.points.iter().map(|&p| turn(p)).collect();
                ar.holes = ar.holes.iter().map(|h| h.iter().map(|&p| turn(p)).collect()).collect();
            }
            let deg = a * turn_rad2deg();
            let on_ids: Vec<u64> = if self.comanche_home.is_empty() { Vec::new() } else { on.iter().map(|&t| self.towers[t].id).collect() };
            for t in on {
                if !self.logic.turned_new.contains(&self.towers[t].id) {
                    // VERIFIED-DECOMP P-BODYSPIN (as P-SHREDSPIN; SyncProjectileMovementToTower.Process @0x180ce0f90 copies its tower's place): a
                    // Spirit's body made before the action's first turn is ahead of it in the list and takes his spot before the turn.
                    // Recording update58/rt_0044 rt 2861 (Geared): body 33563 of 2818 is at (-97.6, -27.8), under him unturned.
                    // RRBTD6_NO_BODYSPIN.
                    if let Some(b) = towers.filter(|_| self.towers[t].sub.is_some() && !env_flag!("RRBTD6_NO_BODYSPIN")) {
                        let (id, at) = (self.towers[t].id, self.towers[t].pos);
                        for p in self.projectiles.iter().filter(|p| p.emitted_by == id && p.spec.sync_tower && p.born / 4 < b) {
                            if !self.logic.body_spots.iter().any(|x| x.0 == p.uid) {
                                self.logic.body_spots.push((p.uid, at));
                            }
                        }
                    }
                    if let Some(r) = self.towers[t].game_rot.filter(|_| towers.is_some()) {
                        let id = self.towers[t].id;
                        if !self.logic.attack_rot.iter().any(|x| x.0 == id) {
                            self.logic.attack_rot.push((id, r));
                            self.logic.attack_rot_step = self.steps as u64;
                        }
                    }
                    let (tw, now) = (&self.towers[t], self.sim_elapsed);
                    let was = (tw.id, tw.game_rot, tw.pos, now, towers.unwrap_or(0));
                    self.logic.turned_from.retain(|x| x.3 == now);
                    self.logic.turned_from.push(was);
                    self.logic_turn_tower(t, pivot, a);
                }
                // VERIFIED-DECOMP P-SHREDSPIN (as P-SPINORDER; RootObject.add_process 58.2 @0x181281750 lists an object once, as its first
                // process comes, and TransformBehavior.SetParent @0x18137ef90 adds UpdatePositionFromParent to the projectile's own): a shred
                // projectile made since the action's first turn is behind it in the list and stands where the scrapper is, an older one
                // where it was. Recording _toplevel/rt_0450 (Geared, first turn 1992): 10147 of 1786 a frame behind, 13256 of 2172
                // level from 2174 on, in the turn of 3057 too. RRBTD6_NO_SHREDSPIN.
                if let Some(u) = self.scrappers.get(&self.towers[t].id).and_then(|s| s.proj).filter(|_| !env_flag!("RRBTD6_NO_SHREDSPIN")) {
                    let (pos, now) = (self.towers[t].pos, self.sim_elapsed);
                    if let Some(p) = self.projectiles.iter_mut().find(|p| p.uid == u && p.born / 4 < now && towers.is_some_and(|b| p.born / 4 >= b)) {
                        p.pos = pos;
                        p.prev = pos;
                    }
                }
            }
            // VERIFIED-DECOMP P-TRANCESPIN (as P-SHREDSPIN): TranceBloon.Process (58.2 @0x18101b220) sets the projectile's Position to its
            // tower's, after the gear's turn when it was made since the action's first one. Recording
            // cov_bosses/cov_boss_bloonarius_elite_t4 (Geared, first turn 359) rt 543: the Trance Totem's 20169 of 541 goes two
            // turns on in its first Process. RRBTD6_NO_TRANCESPIN.
            if let Some(b) = towers.filter(|_| !env_flag!("RRBTD6_NO_TRANCESPIN")) {
                let now = self.sim_elapsed;
                for p in 0..self.projectiles.len() {
                    let pr = &self.projectiles[p];
                    if pr.born / 4 >= now || pr.born / 4 < b || !pr.spec.effects.iter().any(|e| e.kind == "trance") {
                        continue;
                    }
                    if let Some(pos) = self.towers.iter().find(|w| w.id == pr.owner).map(|w| w.pos) {
                        self.projectiles[p].pos = pos;
                    }
                }
            }
            for t in 0..self.towers.len() {
                if towers.is_some() && self.air_grounded(t, area) && !self.logic.turned_air.contains(&self.towers[t].id) {
                    // HYPOTHESIS P-SPINORDER (the process list's order; from a recording): RotateAreaAction.Process
                    // joins the list with the action's first turn, so a heli made before it moves first and is turned
                    // after, one made later is turned first (more_combo4/cmb2368: at rt 561 and 1072 the helis
                    // of rt 1, 136 and 508 only turn; at 3351 the one of rt 2306 already steers back).
                    // RRBTD6_NO_SPINORDER.
                    let (now, id) = (self.sim_elapsed, self.towers[t].id);
                    let heli = self.tier(t).and_then(|x| x.air.as_ref()).is_some_and(|x| x.heli.is_some());
                    let air = self.towers[t].air.as_ref();
                    if heli && air.is_some_and(|x| x.hm_step != now && Some(x.hm_born) < towers) && !env_flag!("RRBTD6_NO_SPINORDER") {
                        self.logic.air_turns.push((id, pivot, a, towers.unwrap_or(0)));
                        continue;
                    }
                    if let Some(h) = self.towers[t].hover.as_mut() {
                        h.pos = turn(h.pos);
                        h.heading += deg;
                    }
                    // (P-COMANCHESPIN: a mini made this frame has its tower's turned spot already, `air_follow_unattached`.)
                    let fresh = !env_flag!("RRBTD6_NO_COMANCHESPIN") && self.comanche_home.contains_key(&id) && on_ids.contains(&id);
                    let Some(a) = self.towers[t].air.as_mut() else { continue };
                    if !(fresh && a.hm_born == now) {
                        a.pos = turn(a.pos);
                    }
                    // (P-BIRDGROUNDED.)
                    if let Some(q) = a.gy.idle.as_mut().filter(|_| a.gy.hover && matches!(a.gy.target, GyrTarget::None)) {
                        *q = turn(*q);
                    }
                    a.hm_rot += deg;
                    a.pm_rot += deg;
                }
            }
        }
    }

    /// The MovingPlatformActions' areas get the outline the scene authors (Area.ToModel: the
    /// Transform's world point of each local point, Vector3.ToSimulationSpace: y = -z - y / tan60),
    /// for currentTime 0; map.json's outlines are a dump taken mid-game. (Only Transforms without
    /// rotation or scale, as Sanctuary's.)
    fn logic_platforms_authored(&mut self) {
        if self.logic.platforms_placed || env_flag!("RRBTD6_PLAT_NOAUTH") {
            return;
        }
        self.logic.platforms_placed = true;
        let defs = self.logic.def.platforms.clone();
        for a in defs.iter().flat_map(|p| p.authored.iter()) {
            let plain = a.rot.is_none_or(|q| q == [0.0, 0.0, 0.0, 1.0]) && a.scale.is_none_or(|s| s == [1.0, 1.0, 1.0]);
            if !plain || a.points.len() < 3 {
                continue;
            }
            let [px, py, pz] = a.pos;
            let conv = |q: &[f32; 2]| -> [f32; 2] {
                let (wx, wz) = (q[0] + px, q[1] + pz);
                let sim_y = -wz - py / TAN60;
                [wx, -sim_y]
            };
            let pts: Vec<[f32; 2]> = a.points.iter().map(conv).collect();
            let holes: Vec<Vec<[f32; 2]>> = a.holes.iter().map(|h| h.iter().map(conv).collect()).collect();
            for ar in self.areas.iter_mut().chain(self.logic.pool.iter_mut()).filter(|ar| ar.id == a.id) {
                ar.points = pts.clone();
                ar.holes = holes.clone();
            }
        }
    }

    /// P-PLATFORMSCENE (replays): the platforms back in the scene's own pose, as before `logic_platforms_goto` at the game's
    /// making, when `at` (the first corner of each of a recording's areas) has every platform that had moved there. The round set then carries
    /// the start towers from there.
    pub(crate) fn logic_platforms_scene(&mut self, at: &[[f32; 2]]) {
        let moved: Vec<usize> = (0..self.logic.def.platforms.len()).filter(|&k| {
            let def = &self.logic.def.platforms[k];
            (curve_eval(&def.x, self.logic.platforms[k].current as f32) - curve_eval(&def.x, 0.0)).abs() > 1.0
        }).collect();
        let there = |k: &usize| self.logic.def.platforms[*k].authored.iter().any(|a| a.points.first().is_some_and(|c| at.iter().any(|q| (q[0] - a.pos[0] - c[0]).abs() < 0.01)));
        if moved.is_empty() || !moved.iter().all(there) {
            return;
        }
        // (It sets them out once a map.)
        self.logic.platforms_placed = false;
        self.logic_platforms_authored();
        for st in &mut self.logic.platforms {
            *st = PlatformState::default();
        }
    }

    /// MovingPlatformAction.GotoPostAction (VERIFIED-DECOMP @0x180f87bb0) for every platform whose
    /// event has a StartRound trigger, with that trigger's count at round index `r` (the round
    /// index for Sanctuary's every-round triggers: recording map_features_new/
    /// map_sanctuary_platforms_r40, a CHIMPS game made at index 5 and set to 39 starts its platforms
    /// at triggerNumToStateNum[4 % n] and then [38 % n]): triggerCount = count, destinationTime =
    /// stateTimes[triggerNumToStateNum[(count - 1) mod n]], MoveSimAreas from currentTime with the
    /// towers when `towers` (the round set; none on the map at its creation), currentTime = it.
    fn logic_platforms_goto(&mut self, r: i32, towers: bool) {
        for k in 0..self.logic.def.platforms.len() {
            let id = self.logic.def.platforms[k].id;
            let trig = self.logic.def.events.iter().find(|e| e.actions.iter().any(|a| matches!(a, Action::MovingPlatform { id: i } if *i == id))).and_then(|e| {
                e.triggers.iter().find_map(|t| match t {
                    Trigger::StartRound { round, nth, primes, from_start } => Some((*round, *nth, *primes, *from_start)),
                    _ => None,
                })
            });
            let Some((at, nth, primes, from_start)) = trig else { continue };
            let rr = r - if from_start { self.start_round as i32 } else { 0 };
            let count = LogicState::after_round_count(rr, at, nth, primes);
            let def = &self.logic.def.platforms[k];
            if def.map.is_empty() {
                continue;
            }
            let n = def.map.len() as i32;
            let idx = (count - 1).rem_euclid(n) as usize;
            let Some(&dest) = def.times.get(def.map[idx]) else { continue };
            let cur = self.logic.platforms[k].current as f32;
            self.logic.platforms[k].count = count;
            self.logic.platforms[k].dest = dest as f64;
            self.logic_platform_move(k, cur, dest, towers, false);
            self.logic.platforms[k].current = dest as f64;
            if env_flag!("RRBTD6_DBGPLAT") {
                for &a in &self.logic.def.platforms[k].areas {
                    if let Some(ar) = self.areas.iter().find(|ar| ar.id == a) {
                        eprintln!("GOTO {} {} {} {:?}", count, a, dest, ar.points.iter().map(|p| (p[0], -p[1])).collect::<Vec<_>>());
                    }
                }
            }
        }
    }

    /// MovingPlatformAction.Process (VERIFIED-DISASM @0x180f88680), each frame after the towers:
    /// while processMovement, currentTime steps (double) by +-1 x (1/60 f32) toward the destination
    /// (overshooting: clamped, and that step updates the towers' throw cache), MoveSimAreas from the
    /// old time to the new; once there, processMovement off and EndTowerMovementOnArea on its
    /// areas (Map @0x180f56b70: their towers' UpdateThrowLocation, on-the-move targeting off).
    fn logic_platforms_process(&mut self) {
        for k in 0..self.logic.platforms.len() {
            let st = self.logic.platforms[k];
            if !st.process {
                continue;
            }
            if st.current != st.dest {
                let sign: f32 = if st.dest > st.current || st.current == st.dest { 1.0 } else { -1.0 };
                let old = st.current;
                let mut new = (sign * (1.0f32 / 60.0)) as f64 + old;
                let under = if st.dest <= old && old != st.dest { st.dest < new } else { new < st.dest };
                let clamp = !under && new != st.dest;
                if clamp {
                    new = st.dest;
                }
                self.logic.platforms[k].current = new;
                self.logic_platform_move(k, old as f32, new as f32, true, clamp);
                self.logic.platforms[k].need_end = true;
                if env_flag!("RRBTD6_DBGPLAT") {
                    for &a in &self.logic.def.platforms[k].areas {
                        if let Some(ar) = self.areas.iter().find(|ar| ar.id == a) {
                            eprintln!("PLAT {} {} {} {:?}", self.round_clock, a, new, ar.points.iter().map(|p| (p[0], -p[1])).collect::<Vec<_>>());
                            for t in 0..self.towers.len() {
                                if self.on_area(t, a) {
                                    eprintln!("PTW {} {} {} {} {:?}", self.round_clock, self.towers[t].id, self.towers[t].pos[0], -self.towers[t].pos[1], self.towers[t].game_rot);
                                }
                            }
                        }
                    }
                }
                continue;
            }
            self.logic.platforms[k].process = false;
            if st.need_end {
                let areas = self.logic.def.platforms[k].areas.clone();
                for a in areas {
                    for t in 0..self.towers.len() {
                        if self.on_area(t, a) {
                            self.towers[t].on_the_move = false;
                            self.pm_tower_repositioned(t);
                            self.random_pos_moved(t);
                            // P-PLATTHROWCACHE (VERIFIED-DECOMP 58.2): the ride's last step (MovingPlatformAction.Process @0x1812c7ca0,
                            // updateThrowCache) goes through Tower.UpdateThrowLocation (@0x180d17960, UpdateThrowCache first) for its
                            // turn and again for its move (Tower.PositionTower / MoveTower @0x180d0f700), and the frame after through
                            // Map.EndTowerMovementOnArea (@0x181296600): each remakes the track lists at once, as the tower's own turn
                            // then does (recording more_combo*/cmb2681, a Spike Factory on PlatformLH1, which turns: 3 shuffles at
                            // rt 59, 2 at 60; cmb3953, a Ninja on one that only moves: 2 and 2). RRBTD6_NO_PLATTHROWCACHE.
                            if !env_flag!("RRBTD6_NO_PLATTHROWCACHE") {
                                self.throw_cache_tower(t);
                            }
                        }
                    }
                }
                self.logic.platforms[k].need_end = false;
            }
        }
    }

    /// MovingPlatformAction.MoveSimAreas (VERIFIED-DECOMP @0x180f88220): the curves at `t0` and
    /// `t1`; a rotation of (r1 - r0) x 0.017453292 x -1 turns each area about (x0, -z0)
    /// (Map.RotateAreaAroundPivot @0x180f5dca0: Polygon.Rotate, the outline only, then the area's
    /// towers by Tower.RotateAroundPivot); then a move of (x1 - x0, -(z1 - z0)) (Map.MoveArea
    /// @0x180f5ce40: outline and holes, then Tower.MoveTower @0x180c11a30, position += delta,
    /// UpdateThrowLocation when `update`, on-the-move targeting = !update). Not modelled: pets,
    /// grounded air units and created areas carried along, UpdateThrowLocation itself.
    fn logic_platform_move(&mut self, k: usize, t0: f32, t1: f32, towers: bool, update: bool) {
        let def = self.logic.def.platforms[k].clone();
        let (x0, x1) = (curve_eval(&def.x, t0), curve_eval(&def.x, t1));
        let (z0, z1) = (curve_eval(&def.z, t0), curve_eval(&def.z, t1));
        let (r0, r1) = (curve_eval(&def.r, t0), curve_eval(&def.r, t1));
        let rot = (r1 - r0) * 0.017453292f32 * -1.0f32;
        if rot != 0.0 {
            for &a in &def.areas {
                // (Pivot (x0, -z0) in the game's frame: (x0, z0) in the clone's.)
                let holes: Vec<(usize, Vec<Vec<[f32; 2]>>)> = self.areas.iter().enumerate().filter(|(_, ar)| ar.id == a).map(|(i, ar)| (i, ar.holes.clone())).collect();
                let pool_holes: Vec<(usize, Vec<Vec<[f32; 2]>>)> = self.logic.pool.iter().enumerate().filter(|(_, ar)| ar.id == a).map(|(i, ar)| (i, ar.holes.clone())).collect();
                self.logic_turn_area(a, [x0, z0], rot, towers.then_some(0));
                // (Polygon.Rotate turns the outline only.)
                for (i, h) in holes {
                    self.areas[i].holes = h;
                }
                for (i, h) in pool_holes {
                    self.logic.pool[i].holes = h;
                }
                if towers {
                    for t in 0..self.towers.len() {
                        if self.on_area(t, a) {
                            self.towers[t].on_the_move = !update;
                            self.pm_tower_repositioned(t);
                            if update && !env_flag!("RRBTD6_NO_PLATTHROWCACHE") {
                                self.throw_cache_tower(t);
                            }
                        }
                    }
                }
            }
        }
        let (dx, dy) = (x1 - x0, -(z1 - z0));
        if (dx * dx + dy * dy).sqrt() != 0.0 {
            for &a in &def.areas {
                // (Game y = -clone y: +dy there is -dy here.)
                for ar in self.areas.iter_mut().chain(self.logic.pool.iter_mut()).filter(|ar| ar.id == a) {
                    for p in ar.points.iter_mut().chain(ar.holes.iter_mut().flatten()) {
                        *p = [p[0] + dx, -(-p[1] + dy)];
                    }
                }
                if towers {
                    for t in 0..self.towers.len() {
                        if self.on_area(t, a) {
                            let p = self.towers[t].pos;
                            self.towers[t].pos = [dx + p[0], -(dy + -p[1])];
                            // HYPOTHESIS P-RANDPOSPLATFORM: a tower a platform moved works its
                            // RandomPosition spots out again (no decompiled path found for it yet;
                            // Geared's turning wheels don't, P-RANDPOSDIRTY): recordings
                            // more_combo1/cmb0940 rt 601 and more_combo2/cmb1031 rt 301 (Sanctuary), an
                            // Engineer's second Sentry goes round where he is now.
                            // RRBTD6_NO_RANDPOSPLATFORM.
                            if !env_flag!("RRBTD6_NO_RANDPOSPLATFORM") {
                                for (_, rp) in &mut self.towers[t].randpos {
                                    rp.dirty = true;
                                }
                            }
                            self.towers[t].on_the_move = !update;
                            self.pm_tower_repositioned(t);
                            if update {
                                self.random_pos_moved(t);
                                if !env_flag!("RRBTD6_NO_PLATTHROWCACHE") {
                                    self.throw_cache_tower(t);
                                }
                            }
                            // P-PLATHELIONCE: a grounded Heli moves with its area (below), once, not with its tower as well.
                            // Recording _toplevel/rt_0613: the Heli of (20, 106) starts at -9.5756 as its tower, not at -39.18.
                            // VERIFIED-DECOMP Map.MoveArea 58.2 @0x18129c780. RRBTD6_NO_PLATHELIONCE.
                            if env_flag!("RRBTD6_NO_PLATHELIONCE") || !self.air_grounded(t, a) {
                                self.air_follow_unattached(t);
                            }
                        }
                        if self.air_grounded(t, a) {
                            if let Some(h) = self.towers[t].hover.as_mut() {
                                h.pos = [dx + h.pos[0], -(dy + -h.pos[1])];
                            }
                            let Some(h) = self.towers[t].air.as_mut() else { continue };
                            h.pos = [dx + h.pos[0], -(dy + -h.pos[1])];
                            // (P-BIRDGROUNDED.)
                            if let Some(q) = h.gy.idle.as_mut().filter(|_| h.gy.hover && matches!(h.gy.target, GyrTarget::None)) {
                                *q = [dx + q[0], -(dy + -q[1])];
                            }
                        }
                    }
                }
            }
        }
    }

    /// On a map with MovingPlatformActions a tower keeps the Position.z it was placed at: a
    /// platform moving under it or carrying it changes no tower's z (Map.MoveArea /
    /// RotateAreaAroundPivot move x and y only; recording maps/map_sanctuary_dart_205_r40, a Dart
    /// on the ground a platform sweeps under first throws at rt 44 as from z 0).
    pub(crate) fn logic_platform_fix_z(&mut self, t: usize) {
        if env_flag!("RRBTD6_NO_PLATFORMS") || self.logic.def.platforms.is_empty() || self.towers[t].z_fixed.is_some() {
            return;
        }
        let z = self.terrain_z(self.towers[t].pos);
        self.towers[t].z_fixed = Some(z);
        // (And one placed on the base area stays there: Map.areaTowers is by areaPlacedOn, so a
        // platform sweeping under it doesn't carry it; recording maps/map_sanctuary_dart_205_r40.)
        let id = self.towers[t].id;
        self.area_of.entry(id).or_insert(0);
    }

    /// LivesLowerThanTrigger.OnLivesLost: the health went from above the limit to at or below it.
    pub(super) fn logic_lives_lost(&mut self, lost: f64, starting: f64) {
        let health = self.lives;
        self.logic_trigger(|t| match t {
            Trigger::LivesLower { lives, percent } => {
                let limit = percent.map_or(*lives as f64, |p| p * starting);
                health <= limit && health + lost > limit
            }
            _ => false,
        });
    }

    /// PreBloonSpawnTrigger: before Spawner.Emit routes this bloon.
    pub(super) fn logic_pre_spawn(&mut self, bloon: usize) {
        if self.logic.def.events.is_empty() {
            return;
        }
        let tags = self.defs[bloon].tags.clone();
        self.logic_trigger(|t| matches!(t, Trigger::PreBloonSpawn { tag } if tags.contains(tag)));
    }

    /// Sets the triggers `hit` selects, then runs each active event that is now triggered
    /// (MapEvent.TriggerTriggered, IsTriggered: any trigger, or all with allTriggersRequired).
    fn logic_trigger(&mut self, hit: impl Fn(&Trigger) -> bool) {
        self.logic_trigger_at(|_, _, t| hit(t));
    }

    fn logic_trigger_at(&mut self, hit: impl Fn(usize, usize, &Trigger) -> bool) {
        for e in 0..self.logic.def.events.len() {
            let mut any = false;
            for (i, t) in self.logic.def.events[e].triggers.iter().enumerate() {
                if hit(e, i, t) {
                    self.logic.triggered[e][i] = true;
                    any = true;
                }
            }
            if any {
                self.logic_check_event(e);
            }
        }
    }

    /// EmitProjectileAction.PerformAction (VERIFIED-DECOMP @0x1812bbe60): delayFrames < 1 emits at
    /// once; otherwise emitProjectileAt = delayFrames + Simulation.time and its Process is taken
    /// off and added again (a second trigger while it waits moves the time on).
    fn logic_emit_perform(&mut self, a: Action) {
        let Action::Emit { proj, delay, .. } = &a else { return };
        if *delay < 1 {
            self.logic_emit(&a);
            return;
        }
        let at = self.sim_elapsed + *delay as u64;
        let key = proj.clone();
        self.logic.emit_at.retain(|(_, x)| !matches!(x, Action::Emit { proj, .. } if *proj == key));
        self.logic.emit_at.push((at, a));
    }

    /// EmitProjectileAction.Process (VERIFIED-DECOMP @0x1812bbf70): once emitProjectileAt <=
    /// Simulation.time, EmitProjectile, and the process taken off.
    pub(crate) fn logic_emit_process(&mut self) {
        if self.logic.emit_at.is_empty() {
            return;
        }
        let now = self.sim_elapsed;
        let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut self.logic.emit_at).into_iter().partition(|(at, _)| *at <= now);
        self.logic.emit_at = wait;
        for (_, a) in due {
            self.logic_emit(&a);
        }
    }

    /// EmitProjectileAction.EmitProjectile (VERIFIED-DECOMP @0x1812bb4b0): the emission model's
    /// Emit (vtable +0x298) of the projectile model at the model's position with no Target, no
    /// tower and no weapon; then each projectile made: with setDirection its direction is
    /// Vector3.forward ((0, 1, 0), Vector3 .cctor @0x181288320) turned emitRotationDegrees
    /// (Vector2.Rotate) and its rotation that direction's (`emit_rot`, as an emission's own
    /// rotation); with a targetPriority, Projectile.SetTarget (vtable +0x7e8) of a Target on
    /// `logic_emit_target`'s bloon. Owner 0: no tower's.
    fn logic_emit(&mut self, a: &Action) {
        let Action::Emit { proj, pos, z, set_dir, rot, priority, range, .. } = a else { return };
        let Some(mp) = self.map_projectiles.get(proj).cloned() else { return };
        let start = self.projectiles.len();
        let saved = (self.emit_rot, self.emit_z);
        self.emit_rot = set_dir.then_some(*rot);
        self.emit_z = *z;
        self.emit(&crate::game::Origin::Tower, *pos, 0.0, &mp.emission, &mp.projectile, None, [0; 3], 0);
        (self.emit_rot, self.emit_z) = saved;
        // A player's input (a removeable / regen sale, a click: outside a step here) runs from the
        // bridge's queue before the frame's Simulation.time increment, so RefreshPierce /
        // ClearHitBloons.Initialise's lastRefresh / lastClear (Simulation.time, VERIFIED-DECOMP
        // RefreshPierce.Initialise @0x180cd53f0) is the clone's clock less one (as the gizmos'
        // activation clock, map_gizmos.rs). Recording-backed, P-INPUTCLOCK (RRBTD6_NO_INPUTCLOCK):
        // map_castlerevenge_engine_tw, the engine's projectile made by the sale at rt 4500
        // refreshes its pierce at rt 4716, 4836, 4956, 4980 (0.4 s = 24 frames from rt 4500).
        if !self.in_step && !env_flag!("RRBTD6_NO_INPUTCLOCK") {
            for pr in &mut self.projectiles[start..] {
                pr.refresh_t -= 1.0;
                pr.clear_t -= 1.0;
            }
        }
        if priority.is_empty() {
            return;
        }
        for k in start..self.projectiles.len() {
            let tgt = self.logic_emit_target(*pos, priority, *range);
            let cache = tgt.and_then(|id| bloon_idx(&self.bloons, &self.bidx, id)).map(|j| self.bloons[j].pos);
            let pr = &mut self.projectiles[k];
            pr.aim = tgt;
            pr.aim_cache = cache;
            if pr.spec.only_target && !pr.spec.instant {
                pr.cot = tgt;
            }
            if pr.spec.seek.is_some() {
                pr.seek = tgt;
            }
        }
    }

    /// EmitProjectile's Target: TargetType(targetPriority); targetRange >= 800 (.rdata
    /// 0x1843f04cc) takes BloonManager.GetGlobalBest(position, targetRange, the type, no filter,
    /// flags off) (VERIFIED-DECOMP @0x18130aac0): the type's global best (Targetting's cache, here
    /// as `strong_target_from`'s leader for Strong and `drone_global_lead` for First / Last), when
    /// Vector3.DistanceSquared2 to its Position is within min(range, 2000) (.rdata 0x1843efdb0).
    /// STAND-IN P-MAPEMITTARGET: a range under 800 (BloonManager.GetTarget) and the other target
    /// types give none (no map has them: Ravine's sword and Tinkerton's missile are Strong, 2000);
    /// the flags-off key taken as the non-camo leader.
    fn logic_emit_target(&self, pos: [f32; 2], priority: &str, range: f32) -> Option<u64> {
        if range < 800.0 {
            return None;
        }
        let ok = |g: &Self, b: &Bloon| b.hp > 0 && !b.camo(&g.defs[b.kind]);
        let id = match priority {
            "Strong" => {
                let rank = |b: &Bloon| self.path_rank.get(&b.id).map_or(u32::MAX, |r| r.1);
                let mut by_rank: Vec<&Bloon> = self.bloons.iter().filter(|b| !b.off_track()).collect();
                by_rank.sort_by_key(|b| rank(b));
                let mut best: Option<(f32, f32, u64)> = None;
                for b in by_rank {
                    if !ok(self, b) {
                        continue;
                    }
                    let d = &self.defs[b.kind];
                    if best.is_none_or(|(bd, bs, _)| d.danger > bd || (d.danger == bd && b.prev_dist > bs)) {
                        best = Some((d.danger, b.prev_dist, b.id));
                    }
                }
                best.map(|x| x.2)
            }
            "First" | "Last" => self.drone_global_lead(priority == "Last", false, &ok).map(|i| self.bloons[i].id),
            _ => None,
        }?;
        let b = &self.bloons[bloon_idx(&self.bloons, &self.bidx, id)?];
        let r = range.dmin(2000.0);
        let (dx, dy) = (b.pos[0] - pos[0], b.pos[1] - pos[1]);
        (dx * dx + dy * dy <= r * r).then_some(id)
    }

    fn logic_check_event(&mut self, e: usize) {
        if !self.logic.events_active[e] {
            return;
        }
        let def = &self.logic.def.events[e];
        let flags = &self.logic.triggered[e];
        let fire = if def.all { flags.iter().all(|&f| f) } else { flags.iter().any(|&f| f) };
        if !fire {
            return;
        }
        let actions = def.actions.clone();
        // PostTrigger: a repeating event waits for its triggers again; oneTimeEvent ends.
        if def.once {
            self.logic.events_active[e] = false;
        }
        self.logic.triggered[e].iter_mut().for_each(|f| *f = false);
        let (id, cues) = (self.logic.def.events[e].id, self.logic.cues.len());
        let count = self.logic.fired.iter().position(|f| f.0 == id).map_or(0, |k| self.logic.fired.remove(k).1);
        self.logic.fired.push((id, count + 1));
        let new = self.logic.emit_new.iter().find(|x| x.0 == id).map(|x| x.1);
        for mut a in actions {
            if let (Action::Emit { proj, .. }, Some(new)) = (&mut a, new) {
                *proj = format!("{proj}:{new}");
            }
            self.logic_action(a);
        }
        if self.logic.catch_up.as_ref().is_some_and(|c| c.iter().any(|x| x.0 == id)) {
            self.logic.cues[cues..].iter_mut().for_each(|c| c.1 = true);
        }
    }

    /// AdoraSunGodTransformation.CheckTransformation (VERIFIED-DECOMP 58.2 @0x18100bb30), on each tower made or
    /// upgraded: a SuperMonkey at path 1 tier 5 within Adora's range, or she within its, transforms her for good. Only level 20
    /// has the behaviour, and only the Super Monkey's own event asks: with the temple there first she stays as she is (recording
    /// hr_adora_l20_team: her level comes after the 5-0-0, no bonus). P-SUNGODBONUS: her damage and pierce (`sun_god_tier`), and
    /// weaponDelay without a shot (CanFire @0x18100b9c0). RRBTD6_NO_SUNGODBONUS: at any level, looks only.
    fn adora_sun_god(&mut self, t: usize) {
        let is = |g: &Self, i: usize, n: &str| g.tower_defs[g.towers[i].def].0 == n;
        let reach = |g: &Self, i: usize| {
            let base = g.tier(i).map_or(0.0, |tr| tr.range);
            g.buffs.get(i).map_or(base, |b| b.range(base))
        };
        let bonus = !env_flag!("RRBTD6_NO_SUNGODBONUS");
        if bonus && !is(self, t, "SuperMonkey") {
            return;
        }
        for a in 0..self.towers.len() {
            if self.towers[a].sun_god || !is(self, a, "Adora") || bonus && (a == t || self.tier(a).is_none_or(|x| x.sun_god_look.is_none())) {
                continue;
            }
            let near = (0..self.towers.len()).any(|s| {
                (s == t || a == t) && is(self, s, "SuperMonkey") && self.towers[s].tiers[0] >= 5 && {
                    let (p, q) = (self.towers[a].pos, self.towers[s].pos);
                    let d = (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2);
                    d <= reach(self, a).powi(2) || d <= reach(self, s).powi(2)
                }
            });
            if near {
                self.towers[a].sun_god = true;
                if bonus {
                    let wait = self.tier(a).and_then(|x| x.sun_god_look.as_ref()).map_or(0.0, |x| x.delay);
                    // VERIFIED-DECOMP P-ADORANOHOLD: CanFire (58.2 @0x18100b9c0) adds weaponDelayFrames (+0x50) to lastTransformed. Only the model's
                    // constructor (@0x18153c8e0) works that out; the loader (GameModelLoader.Set_v_AdoraSunGodTransformationModel_Fields @0x1811b24c0)
                    // fills weaponDelay (+0x4c) alone, so it is 0: no wait at all. Recordings shot_adoras_temple_dark(2): transformed at rt 700,
                    // throws at 703, 32 after her last; secret_adoras_temple_dark_r60 at 706, 32 after hers. RRBTD6_NO_ADORANOHOLD: 5 frames;
                    // with RRBTD6_NO_ADORAHOLD too: 5 s.
                    let wait = match (env_flag!("RRBTD6_NO_ADORANOHOLD"), env_flag!("RRBTD6_NO_ADORAHOLD")) {
                        (false, _) => 0.0,
                        (true, false) => wait,
                        (true, true) => wait * FPS,
                    };
                    self.towers[a].mute = self.towers[a].mute.dmax(wait);
                    self.sun_god_tier(a);
                }
                // (AdoraSunGodTransformation.PlaySound, VERIFIED-DISASM 58.2: her line four seconds on.)
                let line = self.named_of(a, &["AdoraTransformSound.transformSound"]);
                self.sound_later(&line, Room::plain("HeroSpeech", 1).spoken(), 4.0);
                self.sun_god_shown(a);
            }
        }
    }

    /// AdoraSunGodTransformation.Transform's looks (@0x18100c3e0): the new model in its upgradeAnimation, effectModel at her place.
    pub(crate) fn sun_god_shown(&mut self, t: usize) {
        let Some(look) = self.tier(t).and_then(|tr| tr.sun_god_look.clone()) else { return };
        let (anim, fx) = if self.towers[t].vengeful { (look.dark_anim, look.dark_fx) } else { (look.anim, look.fx) };
        self.towers[t].show = Some((format!("@state{anim}"), crate::anim::NEW_DISPLAY));
        if let Some(fx) = fx {
            self.place_fx.push((self.towers[t].pos, fx, 1.0));
        }
    }

    /// TowerPlacedTrigger (Trigger::TowerPlaced): OnTowerCreated / OnTowerUpgraded / OnTowerMutated
    /// for tower `t`. RRBTD6_NO_TOWERPLACEDTRIG: none.
    pub(crate) fn logic_tower_placed(&mut self, t: usize) {
        self.adora_sun_god(t);
        self.logic_tower_mutated(t);
    }

    /// The same two triggers' OnTowerMutated: a Vengeful True Sun God has the mutator "TCBOO", which Lotus Island asks for.
    pub(crate) fn logic_tower_mutated(&mut self, t: usize) {
        let ours = |x: &Trigger| matches!(x, Trigger::TowerPlaced { .. } | Trigger::TowerInArea { .. });
        if env_flag!("RRBTD6_NO_TOWERPLACEDTRIG") || !self.logic.def.events.iter().any(|e| e.triggers.iter().any(ours)) {
            return;
        }
        // P-TOWERINAREA (Lotus Island's middle platform). RRBTD6_NO_TOWERINAREA.
        let mut standing: Vec<i64> = Vec::new();
        if !env_flag!("RRBTD6_NO_TOWERINAREA") {
            let at = self.towers[t].pos;
            standing.extend(self.logic.def.events.iter().flat_map(|e| &e.triggers).filter_map(|x| match x {
                Trigger::TowerInArea { area, .. } if self.logic_area_holds(*area, at) => Some(*area),
                _ => None,
            }));
        }
        let base = self.tower_defs[self.towers[t].def].0.clone();
        let tiers = self.towers[t].tiers;
        let vengeful = self.towers[t].vengeful;
        let active = self.logic.events_active.clone();
        self.logic_trigger_at(|e, _, x| {
            let (Trigger::TowerPlaced { tower, tiers: need, mutators, .. } | Trigger::TowerInArea { tower, tiers: need, mutators, .. }) = x else { return false };
            if matches!(x, Trigger::TowerInArea { area, .. } if !standing.contains(area)) {
                return false;
            }
            // (CheckTower: the tier loop stops at the shorter list.)
            active[e] && (tower.is_empty() || *tower == base) && (mutators.is_empty() || vengeful && mutators.iter().any(|m| m == "TCBOO"))
                && need.iter().zip(tiers.iter()).all(|(n, &h)| h as i32 >= *n)
        });
    }

    /// VERIFIED-DECOMP P-MAPPOPS: BloonsPoppedTrigger.OnBloonPopped (58.2 @0x1812ba040), on every OnBloonDegrade message
    /// (BloonManager.BloonDegrade @0x181309830: once per bloon a hit pops, however many layers go): from absorbingPausedAt + the
    /// cooldown on (Simulation.time; Init @0x1812b9f10 starts it at the cooldown itself), one within `radius` (the edge counts)
    /// adds 1 to bloonsAbsorbed; at `need` it fires and pauses. Init, as its event is turned on, starts both again.
    /// RRBTD6_NO_MAPPOPS.
    pub(crate) fn logic_popped(&mut self, at: [f32; 2]) {
        if !self.logic.def.events.iter().any(|e| e.triggers.iter().any(|t| matches!(t, Trigger::Popped { .. }))) || env_flag!("RRBTD6_NO_MAPPOPS") {
            return;
        }
        let now = self.sim_elapsed as f32;
        for e in 0..self.logic.def.events.len() {
            for i in 0..self.logic.def.events[e].triggers.len() {
                let Trigger::Popped { at: p, radius, need, cd } = self.logic.def.events[e].triggers[i] else { continue };
                if !self.logic.events_active[e] {
                    continue;
                }
                let k = self.logic.pops.iter().position(|x| x.0 == (e, i)).unwrap_or_else(|| {
                    self.logic.pops.push(((e, i), (0, (cd * 60.0) as i32)));
                    self.logic.pops.len() - 1
                });
                let (dx, dy) = (at[0] - p[0], at[1] - p[1]);
                if now < cd * 60.0 + self.logic.pops[k].1.1 as f32 || dx * dx + dy * dy > radius * radius {
                    continue;
                }
                let st = &mut self.logic.pops[k].1;
                st.0 += 1;
                if env_flag!("RRBTD6_REC_POPS") && st.0 % 50 == 0 {
                    println!("DBGMAPPOPS step {} event {e} count {}", self.sim_elapsed, st.0);
                }
                if st.0 >= need {
                    st.1 = self.sim_elapsed as i32;
                    self.logic.triggered[e][i] = true;
                    self.logic_check_event(e);
                }
            }
        }
    }

    /// The map's part of a save (Map.GetGizmoSaveData, GetMapEventSaveData, activeRegenRemovables); none: nothing to keep.
    pub(crate) fn map_save(&self) -> Option<MapSave> {
        let l = &self.logic;
        if l.def.events.is_empty() && l.def.gizmos.is_empty() && l.def.regens.is_empty() || env_flag!("RRBTD6_NO_SAVEMAP") {
            return None;
        }
        let steps = self.steps as i64;
        let mut gizmos = l.gizmos.clone();
        for st in gizmos.iter_mut().flatten() {
            st.release_at = st.release_at.map(|at| at - steps);
        }
        Some(MapSave {
            fired: l.fired.clone(),
            active: l.def.events.iter().zip(&l.events_active).filter(|x| *x.1).map(|x| x.0.id).collect(),
            triggered: l.triggered.clone(),
            since: l.sim_start.iter().map(|s| (s.0.0, s.0.1, s.1.0 - steps, s.1.1)).collect(),
            cut: l.time_cut.clone(),
            clicked: l.click_last.clone(),
            hits: l.proj_hits.clone(),
            pops: l.pops.clone(),
            clicks_off: l.clicks_off.clone(),
            new_shots: l.emit_new.clone(),
            regens: l.regen_active.clone(),
            regens_gone: l.def.regens.iter().filter(|r| l.area_off.contains(&r.area)).map(|r| r.id).collect(),
            unlocked: l.def.removeables.iter().zip(&l.removeables).filter(|(_, r)| r.active || r.sold).map(|(d, _)| d.id).collect(),
            fires: l.statue_fires,
            graves: l.egg_areas,
            releases: l.releases.clone(),
            suspended: Some(self.towers.iter().filter(|t| t.suspended).map(|t| t.id).collect()),
            gizmos,
        })
    }

    /// VERIFIED-DECOMP P-SAVEMAP: Map.SetSaveData (58.2 @0x18129ef00), after the round is set and before the obstacles and the
    /// towers: what the map's fired events left, in the order they last fired (each MapEvent.CheckIfTriggered @0x1812c4b30 ->
    /// PostTrigger -> GotoPostActions: no shot, no new tower, the props as they ended), and the machines (MapGizmo.LoadSaveData
    /// @0x1812a6360). What goes by the round (rotating or changing areas, platforms) is there already. RRBTD6_NO_SAVEMAP.
    pub(crate) fn map_restore(&mut self, s: &MapSave) {
        if env_flag!("RRBTD6_NO_SAVEMAP") {
            return;
        }
        for &(id, count) in &s.fired {
            let Some(ev) = self.logic.def.events.iter().find(|e| e.id == id) else { continue };
            if ev.triggers.iter().all(|t| matches!(t, Trigger::AfterRound { .. } | Trigger::StartMap | Trigger::StartRound { .. })) {
                continue;
            }
            let actions = ev.actions.clone();
            self.logic.catch_up = Some(vec![(id, count as i32)]);
            let cues = self.logic.cues.len();
            for a in actions {
                match a {
                    Action::Emit { .. } | Action::CreateTower { .. } | Action::Sell { .. } | Action::StatueFire { .. } | Action::Event { .. }
                    | Action::Suspend { .. } | Action::CutTime { .. } | Action::ChangeEmit { .. } | Action::RotateArea { .. }
                    | Action::MovingPlatform { .. } | Action::CycleAreas { .. } => {}
                    a => self.logic_action(a),
                }
            }
            self.logic.cues[cues..].iter_mut().for_each(|c| c.1 = true);
            self.logic.catch_up = None;
        }
        for (id, area) in self.logic.def.regens.iter().map(|r| (r.id, r.area)).collect::<Vec<_>>() {
            self.logic_area_active(area, !s.regens_gone.contains(&id));
        }
        for (i, d) in self.logic.def.removeables.iter().enumerate() {
            self.logic.removeables[i].active |= s.unlocked.contains(&d.id);
        }
        // (A sale as the save is put back must not set its event off again.)
        self.logic.events_active.iter_mut().for_each(|a| *a = false);
        if self.logic.gizmos.len() == s.gizmos.len() && self.logic.gizmos.iter().zip(&s.gizmos).all(|(a, b)| a.len() == b.len()) {
            self.gizmos_restore(&s.gizmos);
        }
    }

    /// The rest of `map_restore`, once the towers are there: the events' own state (MapEvent.SetSaveData @0x1812c6520 and each
    /// trigger's) and Tower.Suspend.
    pub(crate) fn map_restore_events(&mut self, s: &MapSave) {
        if env_flag!("RRBTD6_NO_SAVEMAP") {
            return;
        }
        // P-SAVESUSPEND (VERIFIED-DECOMP Tower.SetSaveData 58.2 @0x180d14270: Tower.Suspend for a tower saved suspended). The fired
        // events' own Suspend again took a beast that had been made anew on Polyphemus's water (random play, seed 4789).
        // RRBTD6_NO_SAVESUSPEND.
        let each = s.suspended.as_ref().filter(|_| !env_flag!("RRBTD6_NO_SAVESUSPEND"));
        for &id in each.into_iter().flatten() {
            self.tower_suspend(id);
        }
        for (id, _) in s.fired.iter().filter(|_| each.is_none()) {
            let Some(ev) = self.logic.def.events.iter().find(|e| e.id == *id) else { continue };
            for a in ev.actions.clone() {
                if let Action::Suspend { .. } = a {
                    self.logic_action(a);
                }
            }
        }
        let steps = self.steps as i64;
        let ev: Vec<usize> = self.logic.def.events.iter().map(|e| e.triggers.len()).collect();
        let l = &mut self.logic;
        let there = |e: usize, i: usize| ev.get(e).is_some_and(|n| i < *n);
        l.fired = s.fired.clone();
        l.events_active = l.def.events.iter().map(|e| s.active.contains(&e.id)).collect();
        if s.triggered.len() == ev.len() && s.triggered.iter().zip(&ev).all(|(a, n)| a.len() == *n) {
            l.triggered = s.triggered.clone();
        }
        l.sim_start = s.since.iter().filter(|x| there(x.0, x.1)).map(|x| ((x.0, x.1), (x.2.saturating_add(steps), x.3))).collect();
        l.time_cut = s.cut.iter().filter(|x| x.0 < ev.len()).copied().collect();
        l.click_last = s.clicked.iter().filter(|x| there(x.0.0, x.0.1)).copied().collect();
        l.proj_hits = s.hits.iter().filter(|x| there(x.0.0, x.0.1)).copied().collect();
        l.pops = s.pops.iter().filter(|x| there(x.0.0, x.0.1)).copied().collect();
        l.clicks_off = s.clicks_off.clone();
        l.emit_new = s.new_shots.clone();
        l.statue_fires = s.fires;
        l.egg_areas = s.graves;
        l.releases = s.releases.clone();
        for r in &mut l.regen_active {
            if let Some(x) = s.regens.iter().find(|x| x.0 == r.0) {
                r.1 = x.1;
            }
        }
    }

    /// AdoraSunGodDarkMapTrigger.OnAdoraDarkModeActivated (VERIFIED-DECOMP 58.2 @0x1812b95b0): Adora's Temple.
    pub(crate) fn logic_adora_dark(&mut self) {
        self.logic_trigger(|t| matches!(t, Trigger::AdoraDark));
    }

    /// The map has an OnProjectileHitTrigger.
    pub(crate) fn logic_has_proj_hit(&self) -> bool {
        self.logic.def.events.iter().any(|e| e.triggers.iter().any(|t| matches!(t, Trigger::ProjHit { .. })))
            && !env_flag!("RRBTD6_NO_MAPPROJHIT")
    }

    /// P-MAPPROJHIT: projectile `uid` with chip tag `tag`, a circle of radius `r` at `p`, in this
    /// collision pass (MapItemVsProjectileBehavior, FilterProjectile @0x181252370: its first
    /// ChipMapBasedObjectModel's chipTag equals the trigger's; OnProjectileEnterZone once per stay).
    pub(crate) fn logic_proj_hit(&mut self, uid: u64, tag: &str, p: [f32; 2], r: f32) {
        let mut hits = Vec::new();
        for (e, ev) in self.logic.def.events.iter().enumerate() {
            if !self.logic.events_active[e] {
                continue;
            }
            for (i, t) in ev.triggers.iter().enumerate() {
                let Trigger::ProjHit { at, radius, tag: want, .. } = t else { continue };
                let (dx, dy, rr) = (p[0] - at[0], p[1] - at[1], r + radius);
                if want == tag && dx * dx + dy * dy < rr * rr {
                    hits.push((e, i));
                }
            }
        }
        for (e, i) in hits {
            if self.logic.proj_in.contains(&(e, i, uid)) {
                continue;
            }
            // (Only live shots matter: a uid never comes back.)
            if self.logic.proj_in.len() > 256 {
                self.logic.proj_in.drain(..128);
            }
            self.logic.proj_in.push((e, i, uid));
            let n = match self.logic.proj_hits.iter_mut().find(|h| h.0 == (e, i)) {
                Some(h) => {
                    h.1 += 1;
                    h.1
                }
                None => {
                    self.logic.proj_hits.push(((e, i), 1));
                    1
                }
            };
            self.logic_trigger_at(|a, b, t| (a, b) == (e, i) && matches!(t, Trigger::ProjHit { min, max, .. } if *min <= n && n <= *max));
        }
    }

    /// CreateTowerActionSimBehavior.PerformAction (VERIFIED-DECOMP 58.2 @0x18124ac50), P-CREATETOWER:
    /// nothing once released or waiting. Without forceReleaseMarker: CalculatePossibleOffsets
    /// (@0x181249950, RandomPosition's rings: `rand_pos_offsets`), CheckPositions (@0x181249cd0):
    /// marker + offset on the map, a path segment within idealDistanceWithinTrack, then
    /// Map.CanPlace for the tower (inRangeUnblocked) or for its model that ignores blocking
    /// (inRangeBlocked), the marker alone when both are empty; each list shuffled (Next(n) for n =
    /// count..2, swapped with n - 1), and the first of the first non-empty one taken. INFERRED: the
    /// second model skips Map.CanPlace's areas and towers and keeps the map border by its radius
    /// (recordings mapmech_frozenover_mortar_*: 54 unblocked and 144 blocked of the 230 offsets, the
    /// spot exact in all five). delayFrames < 1 makes the tower at once.
    fn logic_create_tower(&mut self, a: Action) {
        let Action::CreateTower { id, tower, at, at_rev, force, min, max, step, ideal, delay, rot } = a else { return };
        if env_flag!("RRBTD6_NO_CREATETOWER") || self.logic.releases.iter().any(|r| r.0 == id) {
            return;
        }
        let Some(def) = self.tower_defs.iter().position(|(n, _)| *n == tower) else { return };
        let mark = if self.logic.reversed { at_rev.unwrap_or(at) } else { at };
        let mut dest = mark;
        if !force {
            let radius = self.tower_defs[def].1.radius;
            let (mut open, mut blocked) = (Vec::new(), Vec::new());
            for o in crate::game::ring_offsets(min, max, step) {
                let p = [mark[0] + o[0], -(-mark[1] + o[1])];
                if !on_map(p, 0.0) || (ideal != 0.0 && !self.path_seg_near(p, ideal)) {
                    continue;
                }
                if self.can_place(def, p) {
                    open.push(p);
                } else if on_map(p, -radius) {
                    blocked.push(p);
                }
            }
            if open.is_empty() && blocked.is_empty() {
                open.push(mark);
            }
            for l in [&mut open, &mut blocked] {
                for n in (2..=l.len()).rev() {
                    let j = self.synced_range(0, n as i32) as usize;
                    l.swap(j, n - 1);
                }
            }
            dest = open.first().or(blocked.first()).copied().unwrap_or(mark);
        }
        let now = self.sim_elapsed;
        self.logic.releases.push((id, (delay >= 1).then_some(now + delay as u64), dest, rot, tower));
        if delay < 1 {
            self.logic_release_tower(dest, rot, def);
        }
    }

    /// CreateTowerActionSimBehavior.Process (VERIFIED-DECOMP 58.2 @0x18124b230): SpawnTower once
    /// releaseAt <= Simulation.time.
    pub(super) fn logic_releases_process(&mut self) {
        let now = self.sim_elapsed;
        for k in 0..self.logic.releases.len() {
            if self.logic.releases[k].1.is_some_and(|at| at <= now) {
                self.logic.releases[k].1 = None;
                let (_, _, p, rot, tower) = self.logic.releases[k].clone();
                if let Some(def) = self.tower_defs.iter().position(|(n, _)| *n == tower) {
                    self.logic_release_tower(p, rot, def);
                }
            }
        }
    }

    /// SpawnTower: TowerManager.CreateTower at the destination with rotationY (as map_gizmos.rs's statue).
    fn logic_release_tower(&mut self, p: [f32; 2], rot: f32, def: usize) {
        if self.place_at(def, p, false) {
            let t = self.towers.len() - 1;
            self.towers[t].game_rot = Some(rot);
            if !env_flag!("RRBTD6_NO_CREATETOWERLATE") {
                let id = self.towers[t].id;
                self.late_made.push(id);
            }
        }
    }

    fn logic_encrypted(&self) -> Option<(usize, usize, Trigger)> {
        if env_flag!("RRBTD6_NO_ENCRYPTEDEGG") {
            return None;
        }
        self.logic.def.events.iter().enumerate().find_map(|(e, ev)| {
            let i = ev.triggers.iter().position(|t| matches!(t, Trigger::Encrypted { .. }))?;
            self.logic.events_active[e].then(|| (e, i, ev.triggers[i].clone()))
        })
    }

    /// The map area `id` holds `p` (AreaModel.IsPointInside: made or not).
    fn logic_area_holds(&self, id: i64, p: [f32; 2]) -> bool {
        id != 0 && self.logic.pool.iter().any(|a| a.id == id && Self::in_area(p, a))
    }

    /// P-ENCRYPTEDEGG: EncryptedTrigger.OnTowerSacrificed (VERIFIED-DECOMP 58.2 @0x1812bd1c0) for a
    /// tower of `tier` at `p`: with CheckStep1 (@0x1812bc5f0: each grave holds a tower of its
    /// set, `on_map` = every tower's set and spot, the sacrificed ones still there) and tier >= 5, the
    /// areas it stands in are marked.
    pub(super) fn encrypted_sacrificed(&mut self, tier: i32, p: [f32; 2], on_map: &[(u32, [f32; 2])]) {
        let Some((_, _, Trigger::Encrypted { areas, water, graves, .. })) = self.logic_encrypted() else { return };
        let step1 = (0..4).all(|k| on_map.iter().any(|(set, q)| *set == 1 << k && self.logic_area_holds(graves[k], *q)));
        if !step1 || tier < 5 {
            return;
        }
        for k in 0..4 {
            if self.logic_area_holds(areas[k], p) || (k == 1 && self.logic_area_holds(water, p)) {
                self.logic.egg_areas[k] = true;
            }
        }
    }

    /// MonkeyTemple.Process (VERIFIED-DECOMP 58.2 @0x181071df0): lastSacrificed + weaponDelayFrames <=
    /// Simulation.time invokes TowerManager.TempleCreated once; EncryptedTrigger.OnTempleCreated
    /// (@0x1812bcfc0): a Super Monkey of path 1 tier 4 in the middle area with every area marked
    /// triggers, then TowerManager.SellTower sells the temple.
    pub(crate) fn logic_temples_process(&mut self) {
        if self.logic.temples_due.is_empty() {
            return;
        }
        let now = self.sim_elapsed;
        let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut self.logic.temples_due).into_iter().partition(|x| x.1 <= now);
        self.logic.temples_due = wait;
        for (id, _) in due {
            let Some((e, i, Trigger::Encrypted { middle, .. })) = self.logic_encrypted() else { return };
            let Some(t) = self.towers.iter().position(|x| x.id == id) else { continue };
            let tw = &self.towers[t];
            if self.tower_defs[tw.def].0 != "SuperMonkey" || tw.tiers[0] != 4 || !self.logic_area_holds(middle, tw.pos) || self.logic.egg_areas.contains(&false) {
                continue;
            }
            self.logic_trigger_at(|a, b, _| (a, b) == (e, i));
            if let Some(t) = self.towers.iter().position(|x| x.id == id) {
                self.sell_forced(t);
            }
        }
    }

    /// P-SHAREDTHROWCACHE (VERIFIED-DECOMP 58.2): Tower.UpdateThrowCache (@0x180d17790) -> Attack.UpdateThrowCache
    /// (@0x1810d9f10) -> InitTargetPathSegments (@0x1810d8100): the attack's segments and line of sight are found
    /// again and its shared grid entries replaced, though nothing on the tower changed. `id`: that tower's only.
    /// Recording mapmech_polyphemus_suspend_lid_late_r45 rt 10781 (not fixed by it). RRBTD6_NO_SHAREDTHROWCACHE.
    fn shared_lists_stale(&mut self, id: Option<u64>) {
        self.shared_seen = None;
        if env_flag!("RRBTD6_NO_SHAREDTHROWCACHE") {
            return;
        }
        for l in self.shared_lists.iter_mut().filter(|l| id.is_none_or(|i| l.tower == i)) {
            l.sig = 0;
        }
    }

    /// Tower.UpdateThrowCache for every tower: TrackTargetSupplier.ThrowCacheUpdated (58.2 @0x181134800) sets
    /// generatePoints, so each track point list is made again at its attack's next Process.
    fn throw_cache_updated(&mut self) {
        self.acid_throw_caches();
        self.shared_lists_stale(None);
        for t in 0..self.towers.len() {
            // (P-ABILTHROWCACHE: its abilities' lists too; off, P-ABILOLDPATHS kept them.)
            // HYPOTHESIS P-ABILLISTCACHE: but a TargetTrackOrDefault ability list of a tower that has a list of its own for
            // the round's paths is remade (the towers of P-AREATRACK: Obyn). Recording update58/hr_obyngreenfoot_cargo_l15
            // rt 30, Cargo's PathSpecial opening: two 13-point shuffles, the Totem's second; DanD's Net Trap there (no
            // such ability) one. RRBTD6_NO_ABILLISTCACHE.
            let own = !env_flag!("RRBTD6_NO_ABILLISTCACHE") && self.tier(t).is_some_and(|tr| tr.attacks.iter().any(|a| a.track_only_bloons && a.track_target.is_some()));
            let remade = |key: &str| own && self.tier(t).is_some_and(|tr| tr.abilities.iter().flat_map(|a| a.activate.iter()).flat_map(|x| x.attacks.iter()).any(|a| a.track_fallback && !a.track_closest && a.model_name == key));
            let keep: Vec<bool> = self.towers[t].track_sets.iter().map(|s| env_flag!("RRBTD6_NO_ABILTHROWCACHE") && !env_flag!("RRBTD6_NO_ABILOLDPATHS") && self.ability_attack(t, &s.key) && !remade(&s.key)).collect();
            for (set, _) in self.towers[t].track_sets.iter_mut().zip(keep).filter(|x| !x.1) {
                set.sig = 0;
                if let Some(sp) = set.supply.as_mut() {
                    sp.2 = [9; 3];
                }
            }
            // P-ACIDTHROWCACHE: the Alchemist's TargetTrackOrDefaultAcidPool has the same ThrowCacheUpdated (VERIFIED-DECOMP
            // 58.2 @0x181134800, see P-ACIDMODEL). Recording _tice/cmb1081 rt 3326, Sunset Gulch's MOAB path opening: the
            // Alchemist's 35 points shuffled again, then the Spike Factory's 17. RRBTD6_NO_ACIDTHROWCACHE.
            if let Some(a) = self.towers[t].acid_pts.as_mut().filter(|_| !env_flag!("RRBTD6_NO_ACIDTHROWCACHE")) {
                a.2.0 = [9; 3];
            }
        }
    }

    /// Does one action of a map's logic (areas, clicks, animations, paths).
    pub(super) fn logic_action(&mut self, action: Action) {
        match action {
            Action::Other => {}
            Action::ClickActive { name, active } => {
                let key = name.replace(' ', "_");
                self.logic.clicks_off.retain(|n| *n != key);
                if !active {
                    self.logic.clicks_off.push(key);
                }
            }
            Action::Music { id } => self.logic.music = Some(id),
            // (PlaySoundUnityAction.UpdateRound, VERIFIED-DECOMP 58.2 @0x18182a700: skipRound.)
            Action::Sound { offset, every, .. } if self.logic.anim_round >= 0 && (self.logic.anim_round - offset) % every.max(1) != 0 => {}
            action @ (Action::Show { .. } | Action::Shade { .. } | Action::Effect { .. } | Action::Sound { .. }) => {
                self.logic.cues.push((action, false));
            }
            Action::Anim { id, path, trigger, post } => {
                // Caught up at the start (like RotateArea's GotoPostAction below): the post label.
                let ev = self.logic.def.events.iter().find(|e| e.actions.iter().any(|x| matches!(x, Action::Anim { id: i, .. } if *i == id))).map(|e| e.id);
                let caught = self.logic.catch_up.as_ref().is_some_and(|c| c.iter().any(|x| Some(x.0) == ev));
                let label = if caught { post } else { trigger };
                if !label.is_empty() {
                    self.logic.anims.push((path, label));
                }
            }
            Action::CycleAnim { id, paths, triggers, posts, from_start, per } => {
                let ev = self.logic.def.events.iter().find(|e| e.actions.iter().any(|x| matches!(x, Action::CycleAnim { id: i, .. } if *i == id))).map(|e| e.id);
                let caught = self.logic.catch_up.as_ref().is_some_and(|c| c.iter().any(|x| Some(x.0) == ev));
                let labels = if caught { posts } else { triggers };
                if labels.is_empty() || paths.is_empty() {
                    return;
                }
                let r = self.logic.anim_round - if from_start { self.logic.anim_start } else { 0 };
                let idx = (r - 1) / per.max(1);
                match self.logic.anim_last.iter_mut().find(|c| c.0 == id) {
                    Some(c) if c.1 == idx => return,
                    Some(c) => c.1 = idx,
                    None if idx == -1 => return,
                    None => self.logic.anim_last.push((id, idx)),
                }
                // (C# %: a negative index throws there, nothing plays.)
                let (Ok(l), Ok(a)) = (usize::try_from(idx % labels.len() as i32), usize::try_from(idx % paths.len() as i32)) else { return };
                if let Some(path) = paths[a].clone() {
                    self.logic.anims.push((path, labels[l].clone()));
                }
            }
            a @ Action::CreateTower { .. } => self.logic_create_tower(a),
            Action::Emit { .. } if env_flag!("RRBTD6_NO_MAPEMIT") => {}
            a @ Action::Emit { .. } => self.logic_emit_perform(a),
            Action::AreaActive { id, active } => self.logic_area_active(id, active),
            Action::Suspend { .. } if env_flag!("RRBTD6_NO_SUSPEND") => {}
            Action::Suspend { area, unsuspend } => self.logic_suspend(area, unsuspend),
            Action::MovingPlatform { .. } if env_flag!("RRBTD6_NO_PLATFORMS") => {}
            Action::MovingPlatform { id } => {
                // PerformAction (VERIFIED-DECOMP @0x180f88600): destinationTime =
                // stateTimes[triggerNumToStateNum[triggerCount % n]], triggerCount + 1,
                // processMovement on.
                if let Some(k) = self.logic.def.platforms.iter().position(|p| p.id == id) {
                    let def = &self.logic.def.platforms[k];
                    let st = &mut self.logic.platforms[k];
                    if !def.map.is_empty() {
                        let idx = st.count.rem_euclid(def.map.len() as i32) as usize;
                        if let Some(&tm) = def.times.get(def.map[idx]) {
                            st.dest = tm as f64;
                        }
                    }
                    st.count += 1;
                    st.process = true;
                }
            }
            Action::RegenActive { id, active } => {
                if let Some(r) = self.logic.regen_active.iter_mut().find(|r| r.0 == id) {
                    r.1 = active;
                }
            }
            Action::ThrowCache => self.throw_cache_updated(),
            Action::EnableTargetZone { id } => {
                if let Some(z) = self.logic.def.target_zones.iter().find(|z| z.id == id).cloned() {
                    self.logic_enable_zone(&z);
                }
            }
            Action::RotateArea { id, area, rotation, duration, pivot } => {
                // Initialise (VERIFIED-DECOMP @0x180f8d390): rotationPerFrame = rotation / duration
                // x 1/60, durationFrames = (int)(duration x 60); the model's rotation is radians the
                // other way round (Vector2.RotateAroundPoint turns by its negation; recording
                // map_geared_dart_205_r40: the tower goes +0.1875 deg a frame round the pivot in the
                // game's frame, its own rotation -0.1875). PerformAction (@0x180f8d600): spinList
                // gets the next frame.
                let k = match self.logic.spins.iter().position(|s| s.0 == id) {
                    Some(k) => k,
                    None => {
                        let rad = -rotation * (std::f32::consts::PI / 180.0);
                        self.logic.spins.push((id, area, pivot, rad / duration * (1.0f32 / 60.0), (duration * 60.0) as i64, Vec::new(), 0.0));
                        self.logic.spins.len() - 1
                    }
                };
                // Caught up at the start: GotoPostAction (@0x180f8d190) turns the area at once to
                // count x rotation (no spin). STAND-IN: the count is the event's first caught-up
                // trigger's; recording map_geared_dart_205_r40 starts its gear elsewhere (the tower
                // 90 deg round from its spot, the outline 225 deg from round 1's), so how the game
                // reaches round 40's state isn't settled; the towers placed after don't turn.
                let ev = self.logic.def.events.iter().find(|e| e.actions.iter().any(|x| matches!(x, Action::RotateArea { id: i, .. } if *i == id))).map(|e| e.id);
                if let Some(n) = self.logic.catch_up.as_ref().and_then(|c| c.iter().find(|x| Some(x.0) == ev)).map(|x| x.1) {
                    let rad = -rotation * (std::f32::consts::PI / 180.0);
                    let a = n as f32 * rad - self.logic.spins[k].6;
                    self.logic.spins[k].6 += a;
                    self.logic_turn_area(area, pivot, a, None);
                    let step = self.steps as u64;
                    self.logic.caught_areas.push((area, step));
                    return;
                }
                let at = self.steps as i64 + 1;
                self.logic.spin_born.entry(id).or_insert(self.sim_elapsed);
                self.logic.spins[k].5.push(at);
            }
            Action::CycleAreas { ids, invert, from_start, per } => {
                // PerformAction (VERIFIED-DECOMP @0x180f7b680): index = GetCurrentRound (+ 1 -
                // startRound with fromStartingRound) / roundsPerRotate; unchanged, nothing; else
                // area (k + index) % n for k = 0.. : k = 0 destroyed with invert (else made if
                // missing), the rest made if missing (else destroyed).
                // P-CYCLEFORWARD: (k + index) % n as decompiled: the AA lines of 209 Covered Garden recordings all
                // miss window number GetCurrentRound % 4 of the list (LowerLeft, UpperLeft, UpperRight, LowerRight).
                // RRBTD6_NO_CYCLEFORWARD: (k - index) % n, read off round 40's areas before the round was set.
                let forward = !env_flag!("RRBTD6_NO_CYCLEFORWARD");
                if ids.is_empty() {
                    return;
                }
                // (At a round's end GetCurrentRound is already the next round's index.)
                let cur = self.round as i32 + self.logic.in_round_end as i32;
                let r = cur + if from_start { 1 - self.start_round as i32 } else { 0 };
                let idx = r / per.dmax(1);
                let key = ids[0];
                match self.logic.cycle_last.iter_mut().find(|c| c.0 == key) {
                    Some(c) if c.1 == idx => return,
                    Some(c) => c.1 = idx,
                    None => self.logic.cycle_last.push((key, idx)),
                }
                let n = ids.len() as i32;
                for k in 0..n {
                    let id = ids[(if forward { k + idx } else { k - idx }).rem_euclid(n) as usize];
                    if (k == 0) == invert {
                        self.logic_destroy_area(id);
                    } else {
                        self.logic_create_area(id);
                    }
                }
            }
            Action::Path { id, active } => {
                if active {
                    let was_off = self.logic.inactive.contains(&id);
                    self.logic.inactive.retain(|&x| x != id);
                    self.logic_activate_path(id);
                    if was_off {
                        self.logic_rebuild_routes();
                        self.logic_rebuild_spawn_route();
                    }
                } else if self.logic.paths.iter().any(|p| p.id == id) && !self.logic.inactive.contains(&id) {
                    // (Map.ChangePathActiveness off: Splitter.UpdateActivePaths drops it; bloons on
                    // it carry on. Recording map_shipcapture_dart_205_r40: the left ship's paths.)
                    self.logic.inactive.push(id);
                    self.logic_rebuild_routes();
                    self.logic_rebuild_spawn_route();
                }
                // VERIFIED-DECOMP P-PATHTHROWCACHE: PathActiveAction.PerformAction (58.2 @0x1812c8860) ends with
                // Tower.UpdateThrowCache for every tower. Recording update58/hr_dandmonke_cargo_l15 rt 31: the
                // MOAB sent at 30 opens Cargo's PathSpecial and the Net Trap goes there. RRBTD6_NO_PATHTHROWCACHE.
                if !env_flag!("RRBTD6_NO_PATHTHROWCACHE") {
                    self.throw_cache_updated();
                }
            }
            Action::Area { ids, create } => {
                for id in ids {
                    if create {
                        self.logic_create_area(id);
                    } else {
                        self.logic_destroy_area(id);
                    }
                }
            }
            Action::Removeable { id, active } => {
                if let Some(i) = self.logic.def.removeables.iter().position(|r| r.id == id) {
                    self.logic.removeables[i].active = active;
                }
            }
            Action::Sell { id } => {
                if let Some(i) = self.logic.def.removeables.iter().position(|r| r.id == id) {
                    self.logic_destroy_removeable(i);
                }
            }
            Action::StatueFire { fire, duration } => {
                if let Some(f) = self.logic.statue_fires.get_mut(fire) {
                    f.0 += 1;
                    f.1 = duration;
                }
            }
            Action::ChangeEmit { event, id } => {
                self.logic.emit_new.retain(|x| x.0 != event);
                self.logic.emit_new.push((event, id));
                // (A shot still waiting is made from the model as it is then: the new projectile.)
                let old: Vec<String> = self.logic.def.events.iter().filter(|e| e.id == event).flat_map(|e| &e.actions)
                    .filter_map(|a| if let Action::Emit { proj, .. } = a { Some(proj.clone()) } else { None }).collect();
                for (_, a) in &mut self.logic.emit_at {
                    let Action::Emit { proj, .. } = a else { continue };
                    if let Some(o) = old.iter().find(|o| proj == *o || proj.starts_with(&format!("{o}:"))) {
                        *proj = format!("{o}:{id}");
                    }
                }
            }
            Action::CutTime { event, frames } => {
                let Some(e) = self.logic.def.events.iter().position(|ev| ev.id == event) else { return };
                let before: u32 = self.logic.time_cut.iter().filter(|c| c.0 == e).map(|c| c.1).sum();
                // ReduceTime (VERIFIED-DECOMP 58.2 @0x1812cf280): one with more than the new time still to go counts from now.
                for (i, trigger) in self.logic.def.events[e].triggers.iter().enumerate() {
                    let Trigger::SimTime { frames: time, round_time } = trigger else { continue };
                    let (time, clock) = (time.saturating_sub(before), (self.steps as i64, self.round_clock as u32));
                    let now = |c: (i64, u32)| if *round_time { c.1 as i64 } else { c.0 };
                    let since = self.logic.sim_start.iter().find(|s| s.0 == (e, i)).map_or(0, |s| now(s.1));
                    if (time.saturating_sub(frames) as i64) < (time as i64 + since - now(clock)).max(0) {
                        self.logic.sim_start.retain(|s| s.0 != (e, i));
                        self.logic.sim_start.push(((e, i), clock));
                    }
                }
                self.logic.time_cut.push((e, frames));
            }
            Action::Event { id, active } => {
                if let Some(e) = self.logic.def.events.iter().position(|ev| ev.id == id) {
                    // MapEvent.SetActive (VERIFIED-DECOMP @0x1812c6500): a change on runs each trigger's
                    // Init: SimTimeElapsedTrigger counts from now (Init @0x1812cf010), so a cooldown
                    // event turned on again waits its full time. RRBTD6_NO_EVENT_INIT: off.
                    if active && !self.logic.events_active[e] && !env_flag!("RRBTD6_NO_EVENT_INIT") {
                        let mut clock = (self.steps as i64, self.round_clock as u32);
                        // A player's input runs before the frame's clocks move (P-INPUTCLOCK, see
                        // logic_emit): recording map_ancientportal_portal_tw, the right portal's
                        // sale at rt 1200 turns on its 600-frame cooldown (event 2107), whose
                        // left trigger area is on for the sale at rt 1800.
                        if !self.in_step && !env_flag!("RRBTD6_NO_INPUTCLOCK") {
                            clock = ((clock.0 - 1).max(0), clock.1.saturating_sub(self.round_active as u32));
                        }
                        self.logic.pops.retain(|p| p.0.0 != e);
                        for i in 0..self.logic.def.events[e].triggers.len() {
                            if matches!(self.logic.def.events[e].triggers[i], Trigger::SimTime { .. }) {
                                self.logic.triggered[e][i] = false;
                                self.logic.sim_start.retain(|s| s.0 != (e, i));
                                self.logic.sim_start.push(((e, i), clock));
                            }
                        }
                    }
                    self.logic.events_active[e] = active;
                    if active {
                        self.logic_check_event(e);
                    }
                }
            }
        }
    }

    /// The active, unsold removeable whose areas contain `p`: an area the map has lost can't be tapped (SkullTweak's skull once round 1
    /// began, VERIFIED-RECORDING popup_2_sale_skulltweak: "mapselect 420 nothing").
    pub fn removeable_at(&self, p: [f32; 2]) -> Option<usize> {
        let l = &self.logic;
        l.def.removeables.iter().enumerate().find_map(|(i, r)| {
            let live = l.removeables[i].active && !l.removeables[i].sold;
            (live && self.areas.iter().any(|a| r.areas.contains(&a.id) && Self::in_area(p, a))).then_some(i)
        }).or_else(|| self.regen_at(p))
    }

    /// A point inside the first active, unsold removeable's areas (nearest its areas' vertex mean),
    /// for the autotest (RRBTD6_OBSTACLE_TEST=first,...).
    pub fn first_removeable_point(&self) -> Option<[f32; 2]> {
        let l = &self.logic;
        let i = (0..l.def.removeables.len()).find(|&i| l.removeables[i].active && !l.removeables[i].sold
            && l.pool.iter().any(|a| l.def.removeables[i].areas.contains(&a.id)))?;
        let pts: Vec<[f32; 2]> = l.pool.iter().filter(|a| l.def.removeables[i].areas.contains(&a.id)).flat_map(|a| a.points.iter().copied()).collect();
        let n = pts.len() as f32;
        let c = [pts.iter().map(|p| p[0]).sum::<f32>() / n, pts.iter().map(|p| p[1]).sum::<f32>() / n];
        let (lo, hi) = pts.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
        let mut best: Option<([f32; 2], f32)> = None;
        for gx in 0..=40 {
            for gy in 0..=40 {
                let p = [lo[0] + (hi[0] - lo[0]) * gx as f32 / 40.0, lo[1] + (hi[1] - lo[1]) * gy as f32 / 40.0];
                let d = (p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2);
                if self.removeable_at(p) == Some(i) && best.is_none_or(|b| d < b.1) {
                    best = Some((p, d));
                }
            }
        }
        best.map(|b| b.0)
    }

    pub fn removeable(&self, i: usize) -> Option<&RemoveableDef> {
        self.logic.def.removeables.get(i)
    }

    /// LinearRoundBasedCost.CalculateCost (VERIFIED-DECOMP @0x1812a5360): defaultCost, plus costIncrease
    /// for each k = first, first + between, ... while k <= GetCurrentRound + 1; times costMultiplier
    /// (1). None: no FormulaicCost, free.
    pub fn regen_cost(&self, j: usize) -> Option<f32> {
        let c = self.logic.def.regens.get(j)?.cost?;
        let r = self.round as i32 + 1;
        let mut v = c.base;
        if c.first <= r {
            let mut k = c.first;
            loop {
                k += c.between.max(1);
                v += c.inc;
                if k > r {
                    break;
                }
            }
        }
        Some(v)
    }

    /// The active RegenRemovable whose area (active) contains `p` (Map.GetDistanceFromRegenRemovable
    /// @0x181298b70), as a removeable index past the Removeables: removeables.len() + j.
    fn regen_at(&self, p: [f32; 2]) -> Option<usize> {
        let l = &self.logic;
        l.def.regens.iter().enumerate().find_map(|(j, r)| {
            let live = l.regen_active.get(j).is_some_and(|a| a.1) && r.area != 0;
            (live && self.areas.iter().any(|a| a.id == r.area && Self::in_area(p, a))).then_some(l.def.removeables.len() + j)
        })
    }

    #[allow(dead_code)]
    pub fn regen(&self, j: usize) -> Option<&RegenDef> {
        self.logic.def.regens.get(j)
    }

    /// The panel text's localisation key for removeable index `i` (Removeable.textKey, RegenRemovable.popupTextLocKey).
    pub fn removeable_text_key(&self, i: usize) -> Option<&str> {
        let d = &self.logic.def;
        match i.checked_sub(d.removeables.len()) {
            None => d.removeables[i].text_key.as_deref(),
            Some(j) => d.regens.get(j)?.text_key.as_deref(),
        }
    }

    /// Where the panel opens for removeable index `i` (MapInteractable.GetDisplayPosition), as a point on the ground of the clone
    /// frame: a Removeable's position (@0x1807f96c0; height / tan 60 up the screen). A RegenRemovable's is the middle of the map: its
    /// GetCenterPoint (@0x18182ade0) looks for an Area on its own object, and they are all on one below it (recordings
    /// popup_3_state_portal_cancel and popup_2_sale_polyphemus_eye, and the models' positions there and on Castle Revenge).
    pub fn removeable_place(&self, i: usize) -> Option<[f32; 2]> {
        let d = &self.logic.def;
        match i.checked_sub(d.removeables.len()) {
            None => d.removeables[i].at.map(|[x, z, h]| [x, z + h * 0.577_350_26]),
            Some(j) => d.regens.get(j).map(|_| [0.0; 2]),
        }
    }

    /// The mean of an area's points.
    pub fn area_middle(&self, area: i64) -> Option<[f32; 2]> {
        let p = &self.logic.pool.iter().chain(&self.areas).find(|a| a.id == area)?.points;
        (!p.is_empty()).then(|| [0, 1].map(|k| p.iter().map(|q| q[k]).sum::<f32>() / p.len() as f32))
    }

    /// Whether removeable index `i` can still be selected (RemovablePanel.UpdateText closes over one that is gone).
    pub fn removeable_there(&self, i: usize) -> bool {
        self.logic.removeables.get(i).is_none_or(|s| s.active && !s.sold)
    }

    /// What the buy button shows for removeable index `i` (a RegenRemovable past the Removeables):
    /// its cost.
    pub fn removeable_price(&self, i: usize) -> Option<i32> {
        let n = self.logic.def.removeables.len();
        if i < n {
            return self.removeable(i).map(|_| self.removeable_cost(i));
        }
        self.logic.def.regens.get(i - n)?;
        Some(self.regen_cost(i - n).unwrap_or(0.0) as i32)
    }

    /// Removeable.GetCost (VERIFIED-DECOMP 58.2 @0x1812b0750): the cost, times RemovableManager.removalCostMultiplier with
    /// useRemovealCostIncreaseModifier, to the nearest 5. The multiplier starts at 1 and OnSold (@0x1812b0970) adds the sold one's
    /// modifier. Recording popup_2_sale_scrapyardderby.
    fn removeable_cost(&self, i: usize) -> i32 {
        let defs = &self.logic.def.removeables;
        let more: f32 = defs.iter().zip(&self.logic.removeables).filter(|(_, s)| s.sold).map(|(d, _)| d.cost_increase).sum();
        let times = if defs[i].cost_increase > 0.0 { 1.0 + more } else { 1.0 };
        (defs[i].cost as f32 * times / 5.0).round_ties_even() as i32 * 5
    }

    /// RemovableToSimulation.IsDisabled (VERIFIED-DECOMP 58.2 @0x1807f98b0 -> Map.CheckForStackedTowers @0x181292570): its panel doesn't
    /// open while a tower stands on one of its areas.
    pub fn removeable_disabled(&self, i: usize) -> bool {
        self.logic.def.removeables.get(i).is_some_and(|d| d.deny_stacked && self.towers.iter().any(|t| self.area_of.get(&t.id).is_some_and(|a| d.areas.contains(a))))
    }

    /// Map.SellRegenRemovable (VERIFIED-DECOMP @0x18129dfb0): only while active; with a cost
    /// formula, false when the cash is short, else RemoveCash; its area off (Area.isActive), then
    /// RegenRemovable.Remove (@0x1812b0420): OnRemoved (RepeatableTrigger events), then isActive
    /// false with setInactiveOnRemoved. RRBTD6_NO_REGENSELL: not buyable.
    pub fn sell_regen(&mut self, j: usize) -> bool {
        if env_flag!("RRBTD6_NO_REGENSELL") {
            return false;
        }
        let Some(def) = self.logic.def.regens.get(j).cloned() else { return false };
        if !self.logic.regen_active.get(j).is_some_and(|a| a.1) {
            return false;
        }
        if let Some(cost) = self.regen_cost(j) {
            if self.cash < cost as f64 {
                return false;
            }
            self.cash -= cost as f64;
            self.stats.cash_spent += cost as f64;
        }
        if !self.areas.iter().any(|a| a.id == def.area) {
            return false;
        }
        self.logic_area_active(def.area, false);
        self.logic_trigger(|t| matches!(t, Trigger::RegenRemoved { id } if *id == def.id));
        if def.inactive_on_removed {
            self.logic.regen_active[j].1 = false;
        }
        true
    }

    /// The sold removeables' indices (a map save's activeRemoveablesByName, saved_games.rs).
    pub(crate) fn sold_removeables(&self) -> Vec<usize> {
        self.logic.removeables.iter().enumerate().filter(|(_, r)| r.sold).map(|(i, _)| i).collect()
    }

    /// A removeable a loaded save had sold (one that takes rounds goes at once, unpaid).
    pub(crate) fn resell_removeable(&mut self, i: usize) -> bool {
        let Some(rounds) = self.logic.def.removeables.get(i).map(|d| d.rounds) else { return self.sell_removeable(i) };
        // (A new match may have it gone already, or not yet for sale, as one that a round brings: the save had it sold all the same.
        // Random play seeds 120 and 191: the whole save was refused.)
        if rounds > 0 || !self.sell_removeable(i) {
            self.logic_destroy_removeable(i);
        }
        true
    }

    /// Map.SellRemoveable: false without the cash.
    pub fn sell_removeable(&mut self, i: usize) -> bool {
        let n = self.logic.def.removeables.len();
        if i >= n {
            return self.sell_regen(i - n);
        }
        let cost = self.removeable_cost(i) as f64;
        let s = self.logic.removeables[i];
        if !s.active || s.sold || s.removing.is_some() || self.cash < cost {
            return false;
        }
        let rounds = self.logic.def.removeables[i].rounds;
        if rounds > 0 && env_flag!("RRBTD6_NO_ROUNDREMOVE") {
            return false;
        }
        self.cash -= cost;
        self.stats.cash_spent += cost;
        // Map.SellRemoveable (VERIFIED-DECOMP 58.2 @0x18129e130): a RoundRemoveable begins its removal: no sold event yet.
        if rounds > 0 {
            self.logic.removeables[i].removing = Some(rounds);
            return true;
        }
        self.logic_destroy_removeable(i);
        true
    }

    /// Map.DestroyRemoveable, then OnRemoveableSold.
    fn logic_destroy_removeable(&mut self, i: usize) {
        if self.logic.removeables[i].sold {
            return;
        }
        self.logic.removeables[i].sold = true;
        let def = self.logic.def.removeables[i].clone();
        if def.destroy_area {
            for id in &def.areas {
                self.logic_destroy_area(*id);
            }
        }
        self.logic.hide_parts.extend(def.hide);
        self.logic_last_mushroom();
        self.logic_trigger(|t| matches!(t, Trigger::RemoveableSold { id } if *id == def.id));
    }

    /// Map.DestroyArea: takes area `id` away; what stood on it.
    pub(crate) fn logic_destroy_area(&mut self, id: i64) {
        if let Some(i) = self.areas.iter().position(|a| a.id == id && id != 0) {
            // P-THROWCACHEZ: the z the towers on it had (their cached lines of sight keep it unless
            // blockers go with the area: Map.BlockersChanged then rebuilds every tower's).
            let pre: Vec<(u64, f32)> = self.towers.iter().filter(|tw| self.area_of.get(&tw.id) == Some(&id) && tw.sub.is_none()).map(|tw| (tw.id, self.stand_z(tw.pos))).collect();
            let gone = self.areas.remove(i);
            self.random_pos_areas_changed();
            if !env_flag!("RRBTD6_NO_THROWCACHEZ") {
                if !gone.blockers.is_empty() {
                    self.logic_throw_caches();
                    for tw in self.towers.iter_mut() {
                        tw.los_z = None;
                    }
                } else {
                    for (tid, z) in pre {
                        if let Some(tw) = self.towers.iter_mut().find(|tw| tw.id == tid) {
                            if tw.los_z.is_none_or(|l| l.1 != tw.tiers || l.2 != tw.paragon.as_ref().map(|q| q.0)) {
                                tw.los_z = Some((z, tw.tiers, tw.paragon.as_ref().map(|q| q.0)));
                            }
                        }
                    }
                }
            }
            self.logic_rebuild_blockers();
            // (The towers that stay take the area under them now: Tower.set_AreaPlacedOn, which
            // swaps their area buffs' mutators.)
            let moved: Vec<(u64, [f32; 2])> = self.towers.iter().filter(|tw| self.area_of.get(&tw.id) == Some(&id)).map(|tw| (tw.id, tw.pos)).collect();
            let on_gone: Vec<u64> = moved.iter().map(|m| m.0).collect();
            // P-WINDOWUNDER: those with a height of their own below this area's stand under it, not on it (it came after them).
            let under: Vec<u64> = self.towers.iter().filter(|tw| tw.z_area.is_some_and(|z| z < gone.height) && !env_flag!("RRBTD6_NO_WINDOWUNDER")).map(|tw| tw.id).collect();
            for (tid, pos) in moved {
                match self.areas.iter().find(|ar| ar.id != 0 && Self::in_area(pos, ar)).map(|ar| ar.id) {
                    Some(a) => {
                        self.area_of.insert(tid, a);
                    }
                    None => {
                        self.area_of.remove(&tid);
                    }
                }
                // Its Position.z is the new area's height (0 on none) from now on: a window made again
                // under it later doesn't raise it (Map.CreateArea moves no towers; recording
                // lives/map_coveredgarden_dart_205_r40: z 200 -> 0 at round 41's CycleAreas, its darts
                // still from 0 after round 42 makes WindowLowerLeft again). P-BASESKIPID.
                if !env_flag!("RRBTD6_NO_BASESKIPID") {
                    let z = self.terrain_z(pos);
                    if let Some(tw) = self.towers.iter_mut().find(|tw| tw.id == tid) {
                        tw.z_area = Some(z);
                    }
                }
            }
            self.temples_on_terrain();
            // Map.DestroyArea (VERIFIED-DECOMP @0x180f55750): every tower placed on the area is checked with
            // Map.CanPlace where it stands; one that can't stay is sold (TowerManager.SellTower), the others
            // take the area under them now. HYPOTHESIS P-AREASELL: only sub-towers here (Ezili's Sacrificial
            // Totem on Covered Garden's window: recording map_coveredgarden_ezili_l10_r40, totem 823 gone at the
            // round-40 CycleAreas of rt 539; Ezili herself stays), the land test as their placement.
            // RRBTD6_NO_AREASELL.
            // P-AREASELLAIR: which towers stand on it is Tower.AreaPlacedOn (VERIFIED-DECOMP Map.DestroyArea 58.2
            // @0x181295230 compares its id, tower +0x1e8), not where they are, so a Sun Temple's planes flying over
            // it stay (recording fullgame_hard/fg_hard_coveredgarden rt 2044: round 4's CycleAreas; planes 4227 and
            // 4253 fly on). RRBTD6_NO_AREASELLAIR.
            let air_too = env_flag!("RRBTD6_NO_AREASELLAIR");
            if !env_flag!("RRBTD6_NO_AREASELL") {
                let mut k = 0;
                while k < self.towers.len() {
                    let drop = {
                        let tw = &self.towers[k];
                        (air_too || tw.air.is_none()) && tw.sub.as_ref().is_some_and(|s| {
                            let r = s.spec.place_radius.dmax(s.spec.radius);
                            // (Map.CanPlace's Map.OverlapsOtherEntity: another tower's radius + this one's;
                            // the totem 13.9 from Ezili, 6 + 8.)
                            let overlaps = self.towers.iter().enumerate().any(|(j, o)| j != k && {
                                let orad = o.sub.as_ref().map_or_else(|| {
                                    // (A rectangle's corners reach further; the test below has its real shape.)
                                    let (er, ef) = self.tower_place(o);
                                    ef.rect.map_or(er, |[w, h]| er.dmax(crate::game::DetMath::dhypot(w, h) * 0.5))
                                }, |os| os.spec.place_radius.dmax(os.spec.radius));
                                crate::game::DetMath::dhypot(o.pos[0] - tw.pos[0], o.pos[1] - tw.pos[1]) < r + orad
                            });
                            // P-AREASELLSENTRY: that test is Map.OverlapsOtherEntity as for a placement, so towers whose footprint
                            // doesn't block (an Engineer's Sentries, one on another's spot) don't count (recording
                            // _toplevel/rt_0201 rt 1578, the Sentries on Covered Garden's window stay as it goes, two on
                            // each spot). RRBTD6_NO_AREASELLSENTRY.
                            let overlaps = overlaps && (env_flag!("RRBTD6_NO_AREASELLSENTRY") || {
                                let foot = s.spec.foot.clone().unwrap_or_default();
                                !foot.ignore_overlap && self.overlaps_towers(tw.pos, r, &foot, Some(k))
                            });
                            // (A land-only tower on a Track area can't be placed: Map.GetAreaAtPoint finds the
                            // Track before the base land; the clone's id-0 land area sits ahead of it in `areas`.)
                            let on_track = self.areas.iter().any(|a| a.kind == 0 && a.id != 0 && Game::in_area(tw.pos, a));
                            !s.pet && s.spec.areas.contains(&2) && Game::in_area(tw.pos, &gone) && (overlaps || on_track || !self.land_clear(tw.pos, r))
                        })
                    };
                    if drop {
                        self.towers.remove(k);
                        self.removed.push((k, usize::MAX));
                    } else {
                        k += 1;
                    }
                }
            }
            // Main towers too (VERIFIED-DECOMP Map.DestroyArea: every tower on the area failing CanPlace is
            // sold): recordings mortar_0xx..4xx (58.2, Erosion, CHIMPS): the Mortar on LandArea-platform-1
            // (-112.8, -30.9) is gone at frame 1, when round 40's erosion destroys that platform and leaves
            // the base water under it; no tower lines, no shells. Only the area half of CanPlace here (a
            // tower that stood legally doesn't newly overlap). P-AREASELLMAIN, RRBTD6_NO_AREASELLMAIN.
            if !env_flag!("RRBTD6_NO_AREASELLMAIN") {
                for tid in on_gone {
                    let Some(k) = self.towers.iter().position(|tw| tw.id == tid) else { continue };
                    if self.towers[k].sub.is_some() || self.towers[k].deck.is_some() {
                        continue;
                    }
                    let (def, pos) = (self.towers[k].def, self.towers[k].pos);
                    // VERIFIED-DECOMP P-IGNOREAREA: TowerModel.ignoreAreaChanges (+0x131; DestroyArea 58.2 @0x181295230,
                    // RemoveTowersOnArea @0x18129d210) keeps it unsold. Of the 58.2 model's towers only the Super
                    // Monkey's 4-x-x and 5-x-x have it. Recording fullgame_hard/fg_hard_erosion rt 71467: round 53's
                    // erosion sells six towers and leaves the Sun Temple beside them. RRBTD6_NO_IGNOREAREA.
                    if self.ignores_areas(k) {
                        continue;
                    }
                    // (area_of is Tower.AreaPlacedOn: a window made over a standing tower isn't it. Recording
                    // mp_coveredgarden_mortar keeps its Mortar, on the Bench, when the window goes; its start
                    // area comes from `# placedarea`, P-PLACEDAREAOF.)
                    let areas = &self.tower_defs[def].1.areas;
                    let stood = gone.kind == AREA_LAND && (areas.is_empty() || areas.contains(&AREA_LAND)) || areas.contains(&gone.kind);
                    // P-WINDOWSELL: or an overlay above what is left there, which it stood on (its z the overlay's
                    // height). Recording fullgame_hard/fg_hard_coveredgarden, `# placedarea` WindowLowerLeft 200 for
                    // seven towers: round 4's CycleAreas at rt 2044 sells the Village and the Mortar (radius 11, across
                    // the Track's and the hedge's edges) and leaves those of 6 and 7. RRBTD6_NO_WINDOWSELL.
                    // (Not one it came over: update58/mp_coveredgarden_mortar's Mortar on the Bench, z 20, stays.)
                    let stood = stood || !env_flag!("RRBTD6_NO_WINDOWSELL") && gone.height > self.terrain_z(pos) && !under.contains(&tid);
                    if stood && !self.area_allows(def, pos) {
                        // VERIFIED-DECOMP P-ROUNDENDSTAGED: Simulation.Simulate (58.2 @0x180bf99d0) runs UpdateStagedCash
                        // before Spawner.CheckForRoundEnd, so what a tower popped in the round's last frame is paid
                        // before the round end sells it. Recording fullgame_hard/fg_hard_erosion rt 71467: the
                        // Sniper's 2.5 for the last PinkCamo. RRBTD6_NO_ROUNDENDSTAGED.
                        if self.logic.in_round_end && !env_flag!("RRBTD6_NO_ROUNDENDSTAGED") {
                            self.pay_staged_cash();
                        }
                        self.sell_forced(k);
                    }
                }
            }
        }
    }

    /// SuspendTowersOnAreaAction.PerformAction (VERIFIED-DECOMP 58.2 @0x1812cfcf0): the map's area
    /// with the action's id (none: nothing), then each tower of TowerManager.GetTowers (tower
    /// order) whose areaPlacedOn (ObjectId op_Equality) is that area gets Tower.Suspend(scale on,
    /// selection blocked) or Tower.Unsuspend (isUnsuspendAction). Polyphemus: the Water area
    /// (comp 6108) when the eye opens after round index 6, 16, ... (its MapActions run this
    /// before SetAreaActiveAction turns EyeClickArea on), and the unsuspend when the lid
    /// (RegenRemovable) is bought (recordings mapmech_polyphemus_suspend_*: the water Sub and
    /// Buccaneer stop at rt 4002; _lid_late's resume at the purchase). RRBTD6_NO_SUSPEND.
    /// (Its closing step, an analytics / UI delegate when some tower changed, has no sim effect.)
    fn logic_suspend(&mut self, area: i64, unsuspend: bool) {
        if area == 0 || !self.logic.pool.iter().any(|a| a.id == area) && !self.areas.iter().any(|a| a.id == area) {
            return;
        }
        let ids: Vec<u64> = (0..self.towers.len()).filter(|&t| self.on_area(t, area)).map(|t| self.towers[t].id).collect();
        for id in ids {
            if unsuspend {
                self.tower_set_suspended(id, false);
            } else {
                self.tower_suspend(id);
            }
        }
    }

    /// Tower.Suspend (VERIFIED-DECOMP 58.2 @0x180d154d0): a Beast Handler pet
    /// (TowerModel.IsBeastHandlerPet) or a "Spirit-Tower" is destroyed (TowerManager.DestroyTower)
    /// instead; any other tower gets ChangeSuspendedState(true).
    pub(crate) fn tower_suspend(&mut self, id: u64) {
        let Some(t) = self.towers.iter().position(|x| x.id == id) else { return };
        let pet = self.towers[t].sub.as_ref().is_some_and(|s| s.pet);
        if pet || self.tower_defs[self.towers[t].def].0 == "Spirit-Tower" {
            self.sell_or_destroy(t, false);
            return;
        }
        self.tower_set_suspended(id, true);
    }

    /// Tower.ChangeSuspendedState (VERIFIED-DECOMP 58.2 @0x180d09d80), the sim part: nothing when
    /// the state is already `on`; isSuspended = on; then its child towers (TowerManager.
    /// GetChildTowers: the sub-towers it made) follow: suspending, a Geraldo item
    /// (TowerModel.isGeraldoItem) is unsuspended instead and the rest get Tower.Suspend;
    /// unsuspending, all are unsuspended. Then Tower.UpdateThrowCache, and the towers standing on
    /// the areas it made (a ship's deck, `area_on`: INFERRED, the behaviours it walks hold the
    /// created area at +0x70) follow the same way. Not modelled: the display's scale offset, the
    /// ability bar hiding (AbilitiesChanged) and IsSelectionBlocked (UI only).
    pub(crate) fn tower_set_suspended(&mut self, id: u64, on: bool) {
        let Some(t) = self.towers.iter().position(|x| x.id == id) else { return };
        if self.towers[t].suspended == on {
            return;
        }
        self.towers[t].suspended = on;
        let items: Vec<String> = self.geraldo_items().iter().flat_map(|it| it.towers.iter().chain(it.merge.iter()).map(|(_, s)| s.name.clone())).collect();
        let children: Vec<(u64, bool)> = self
            .towers
            .iter()
            .filter(|x| x.sub.as_ref().is_some_and(|s| s.parent == id))
            .map(|x| (x.id, x.sub.as_ref().is_some_and(|s| items.contains(&s.spec.name))))
            .collect();
        for (c, item) in children {
            if on && !item {
                self.tower_suspend(c);
            } else {
                self.tower_set_suspended(c, false);
            }
        }
        if let Some(t) = self.towers.iter().position(|x| x.id == id) {
            for set in self.towers[t].track_sets.iter_mut() {
                set.sig = 0;
                if let Some(sp) = set.supply.as_mut() {
                    sp.2 = [9; 3];
                }
            }
        }
        self.shared_lists_stale(Some(id));
        let decked: Vec<u64> = self.towers.iter().filter(|x| x.area_on.is_some_and(|(s, _)| s == id)).map(|x| x.id).collect();
        for d in decked {
            if on {
                self.tower_suspend(d);
            } else {
                self.tower_set_suspended(d, false);
            }
        }
    }

    /// SetAreaActiveAction.PerformAction (VERIFIED-DECOMP @0x180f8e530): Area.isActive (+0xa4) set,
    /// nothing else (no tower checks, blockers as they were). Map.GetAreaAtPoint (@0x180f57ea0) and
    /// the placement walks skip an inactive area, so here it leaves `Game::areas` and comes back
    /// at its place in the map's order (Polyphemus: the EyeClickArea over the water is turned off
    /// by the OnMapCreated event, on again when the eye closes after round index 6, 16, ...).
    fn logic_area_active(&mut self, id: i64, active: bool) {
        if id == 0 {
            return;
        }
        if !active {
            if let Some(i) = self.areas.iter().position(|a| a.id == id) {
                self.areas.remove(i);
                self.logic.area_off.push(id);
                self.logic_rebuild_blockers();
            }
            return;
        }
        let Some(k) = self.logic.area_off.iter().position(|&x| x == id) else { return };
        self.logic.area_off.remove(k);
        let Some(order) = self.logic.pool.iter().position(|a| a.id == id) else { return };
        let mut area = self.logic.pool[order].clone();
        area.is_disabled = false;
        let pool = &self.logic.pool;
        // SetAreaActiveAction only flips Area.isActive: the area keeps its place in Map.areas, which
        // CreateMap sorted by height (P-AREASORT, game.rs). RRBTD6_NO_AREAREINSERT: the map.json index. So it goes back at its rank in the
        // pool sorted the same way (stable, height descending), not at its map.json index
        // (recording map_polyphemus_eye_r6: EyeClickArea, 45, on again at the start, is ahead of
        // Water, 0.1, so the sub placed there stands at 45 and its darts fly over the trees).
        let sorted = !env_flag!("RRBTD6_NO_AREASORT") && !env_flag!("RRBTD6_NO_AREAREINSERT");
        let rank = |id: i64| -> Option<usize> {
            let o = pool.iter().position(|q| q.id == id)?;
            if !sorted {
                return Some(o);
            }
            let h = pool[o].height;
            Some(pool.iter().enumerate().filter(|(j, q)| q.height > h || (q.height == h && *j < o)).count())
        };
        let me = rank(id).unwrap_or(order);
        let at = self
            .areas
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, a)| rank(a.id).is_some_and(|o| o > me))
            .map_or(self.areas.len(), |(i, _)| i);
        self.areas.insert(at, area);
        self.logic_rebuild_blockers();
    }

    /// Map.InsertArea for an area made in play (a prop's: PropBase.OnAddAreas). The towers under it
    /// stay (dontRemoveExistingTowers) and keep their Position.z.
    pub(crate) fn logic_insert_area(&mut self, area: Area) {
        let under: Vec<(u64, f32)> = self.towers.iter().filter(|tw| tw.z_area.is_none() && Self::in_area(tw.pos, &area)).map(|tw| (tw.id, self.stand_z(tw.pos))).collect();
        for (id, z) in under {
            if let Some(tw) = self.towers.iter_mut().find(|tw| tw.id == id) {
                tw.z_area = Some(z);
            }
        }
        if !area.blockers.is_empty() {
            for tw in self.towers.iter_mut() {
                tw.los_z = None;
            }
        }
        // VERIFIED-DECOMP P-ROCKBASEFIRST (Map.InsertArea 58.2 @0x18129b340, as P-AREABASEFIRST): a boss's rock goes after the base land
        // too, which is index 0 here and last in the game; before it, the whole map was open land from the first rock on. Recording
        // cov_bosses/cov_boss_blastapopoulos_elite_t4 rt 828: Darkshift to (0, 0), under Ravine's bridge, is refused every time;
        // ours went there once the rocks were down. RRBTD6_NO_ROCKBASEFIRST.
        let base = usize::from(!env_flag!("RRBTD6_NO_ROCKBASEFIRST") && self.areas.first().is_some_and(|a| a.id == 0));
        let at = base + area_insert_index(&self.areas[base..], area.height);
        self.areas.insert(at, area);
        // VERIFIED-DECOMP P-ROCKSPOTS: PropBase.OnAddAreas (58.2 @0x18127ab40) -> Map.CreatePropArea (@0x181294c80) invokes OnAreasChanged too, so
        // a rock going down has the RandomPosition spots worked out again, those under it left out. Recording cov_bosses/
        // cov_boss_blastapopoulos_t5 rt 5377: rocks of 5281, the next spot but one. RRBTD6_NO_ROCKSPOTS.
        if !env_flag!("RRBTD6_NO_ROCKSPOTS") {
            self.random_pos_areas_changed();
        }
        self.logic_rebuild_blockers();
        self.temples_on_terrain();
    }

    /// VERIFIED-DECOMP P-TEMPLEZ: KeepTowerZAtTerrainHeight.OnAreasChanged (58.2 @0x181060d90, on Map.OnAreasChanged), a behaviour of the
    /// ten Super Monkey 4-x-x and 5-x-x models alone: Position.z = Map.GetTerrainHeight there (passing over isInputBlocking areas) as any
    /// area comes or goes. Recording and pictures vq5_Blastapopoulos: a True Sun God stands and shoots 100 higher while one of the boss's
    /// rocks covers its middle (1110 to 1800 and three times more). RRBTD6_NO_TEMPLEZ.
    fn temples_on_terrain(&mut self) {
        if env_flag!("RRBTD6_NO_TEMPLEZ") {
            return;
        }
        for t in 0..self.towers.len() {
            if self.towers[t].sub.is_none() && self.towers[t].paragon.is_none() && self.tier(t).is_some_and(|x| x.temple.is_some()) {
                let z = self.terrain_height(self.towers[t].pos, true);
                (self.towers[t].z_fixed, self.towers[t].z_area) = (None, Some(z));
            }
        }
    }

    /// Map.CreateArea -> InsertArea.
    fn logic_create_area(&mut self, id: i64) {
        if self.areas.iter().any(|a| a.id == id) {
            return;
        }
        let Some(mut area) = self.logic.pool.iter().find(|a| a.id == id).cloned() else { return };
        area.is_disabled = false;
        // (Map.CreateBlockers -> BlockersChanged: every tower's lines of sight again. P-THROWCACHEZ.)
        if !area.blockers.is_empty() {
            for tw in self.towers.iter_mut() {
                tw.los_z = None;
            }
            self.logic_throw_caches();
        }
        // P-AREABASEFIRST: Map.areas keeps the BaseArea (height 0) last; the clone keeps it at index 0 and
        // searches it last, so a created area of height 0 or more goes after it, not in front of it
        // (recording more_combo4/cmb2829, OneTwoTree: with a LandPlot in front, the base area,
        // unplaceable, came before "Land - Bottom" (2) and refused every Sentry spot there; the
        // game's first lands at (-105.98, 98.54)). RRBTD6_NO_AREABASEFIRST.
        let base = usize::from(!env_flag!("RRBTD6_NO_AREABASEFIRST") && self.areas.first().is_some_and(|a| a.id == 0));
        let at = base + area_insert_index(&self.areas[base..], area.height);
        // P-CREATEKEEPZ (the other half of P-BASESKIPID): Map.CreateArea moves no towers, so one that
        // stood there before the area came keeps its Position.z (recording more_combo7/cmb3687 rt 513,
        // Covered Garden: the Alchemist on the bench at 20 throws from 27, not from the window's 200
        // over it). RRBTD6_NO_CREATEKEEPZ.
        // P-SUBKEEPZ: a sub-tower too (VERIFIED-DECOMP: InsertArea 58.2 @0x18129b340 touches no tower at all). Recording cov_maps/cov_map_coveredgarden_r78
        // rt 6278: the Sentry put at (-48.26, 21.35) at 5720 shoots from 7.78 after round 78 closes the window over it (6042), so
        // its shot comes back off HedgeBottomBlocking (100); ours went over it from 207.78. RRBTD6_NO_SUBKEEPZ.
        if !env_flag!("RRBTD6_NO_CREATEKEEPZ") {
            let keep: Vec<(usize, f32)> = (0..self.towers.len())
                .filter(|&i| {
                    let tw = &self.towers[i];
                    (tw.sub.is_none() || tw.stands_sub() && !env_flag!("RRBTD6_NO_SUBKEEPZ")) && tw.z_fixed.is_none() && tw.z_area.is_none() && Self::in_area(tw.pos, &area)
                })
                .map(|i| (i, self.stand_z(self.towers[i].pos)))
                .collect();
            for (i, z) in keep {
                self.towers[i].z_area = Some(z);
            }
        }
        self.areas.insert(at, area);
        self.random_pos_areas_changed();
        self.logic_rebuild_blockers();
        self.temples_on_terrain();
    }

    /// Map.CreateBlockers / DestroyArea: the blockers of the areas on the map now.
    fn logic_rebuild_blockers(&mut self) {
        if self.logic.area_off.is_empty() {
            self.blockers = self.areas.iter().flat_map(|a| a.blockers.iter().map(move |&c| (c, a.is_disabled))).collect();
            self.blocker_grid = (blocker_grid(&self.areas)).into();
            return;
        }
        // (An inactive area's blockers stay: SetAreaActiveAction touches only Area.isActive.)
        let off: Vec<Area> = self.logic.pool.iter().filter(|a| self.logic.area_off.contains(&a.id)).cloned().collect();
        let all: Vec<Area> = self.areas.iter().cloned().chain(off).collect();
        self.blockers = all.iter().flat_map(|a| a.blockers.iter().map(move |&c| (c, a.is_disabled))).collect();
        self.blocker_grid = (blocker_grid(&all)).into();
    }

    /// Map.ChangePathActiveness: the path joins the tracks (existing indices stay) and every
    /// splitter's active paths are worked out again (Splitter.UpdateActivePaths).
    fn logic_activate_path(&mut self, id: i64) {
        let at = self.logic.dormant.iter().position(|p| p.id == id);
        // (P-BOSSPATHOFF: a boss's path is a track already.)
        if at.is_none() && !self.logic.boss_only.contains(&id) {
            return;
        }
        self.logic.boss_only.retain(|b| *b != id);
        // (Map.UpdateActivePaths -> Tower.UpdateThrowCache on every tower. P-THROWCACHEZ.)
        for tw in self.towers.iter_mut() {
            tw.los_z = None;
            // (P-ABILOLDPATHS: its abilities' attacks keep the lists they have.)
            let (tiers, para) = (tw.tiers, tw.paragon.as_ref().map(|q| q.0));
            match tw.new_paths.as_mut().filter(|n| n.1 == tiers && n.2 == para) {
                Some(n) => n.0.push(id),
                None => tw.new_paths = Some((vec![id], tiers, para)),
            }
        }
        self.logic_throw_caches();
        if let Some(i) = at {
            self.logic_add_path(i);
        }
    }

    /// `logic.dormant`'s path `i` joins the tracks.
    fn logic_add_path(&mut self, i: usize) {
        let mut p = self.logic.dormant.remove(i);
        // VERIFIED-DECOMP P-REVACTIVATE: Reverse mode turned every map path round at load
        // (Map.Path.ReverseAllPoints @0x181817400, inactive ones too), so a path the map turns on
        // later is the reversed path with its own pointInfos and spawnDist, as the ones on from the
        // start (recording more_combo4/cmb2279 (Bloonarius Prime Reverse, prime round 61): the
        // ZebraRegrow spawns at 207.05 on reversed PathPrime2; the clone kept the forward tables with
        // the points turned round and spawned it at 0). RRBTD6_NO_REVACTIVATE: the old flip.
        if self.logic.reversed && !env_flag!("RRBTD6_NO_REVACTIVATE") {
            reverse_map_path(&mut p);
        } else if self.logic.reversed {
            (p.spawn, p.leak, p.until_leak) = (None, None, None);
            p.points.reverse();
            std::mem::swap(&mut p.entry, &mut p.exit);
            std::mem::swap(&mut p.entry_splitter, &mut p.exit_splitter);
        }
        let track = Track::with_info(p.points.clone(), &p.dists, &p.speeds, &p.quick).with_ids(&p);
        // (Its spawn / leak distances and segment tables too: recording map_cargo_dart_205_r40, the
        // round-40 MOAB on the path turned on at the start is held at PathSpecial's spawnDistance
        // 132.49 - radius x 1.25, 106.24, like any path's.)
        self.track_ends.push(Game::path_ends(&p));
        self.track_until.push(p.until_leak);
        self.track_inv.push(Game::path_inv(&p));
        self.track_segs.push(track.segments());
        self.track_rot.push(p.quick_rot.clone());
        self.track_qz.push(p.quick_z.clone());
        self.track_seg_ok.push(Game::path_seg_ok(&p));
        self.track_seg_inv.push(Game::path_seg_invs(&p));
        // P-ROUTNEWPATH: MoabOnlySplitter.Rout knows a path turned on later too (`rout_pick` looks its id up). Recording
        // more_combo/cmb0368 rt 241 (Workshop in Reverse, round 75): the MOAB leaves PathMiddle3 by MoabRamp, which the first
        // MOAB sent turned on. RRBTD6_NO_ROUTNEWPATH.
        if !env_flag!("RRBTD6_NO_ROUTNEWPATH") {
            self.track_ids.push(p.id);
        }
        self.tracks.push(track);
        self.logic.paths.push(p);
        self.logic_rebuild_routes();
        // PathSegment..ctor (VERIFIED-DECOMP @0x180f6d050): distanceUntilLeak = Path +0x60 - centre,
        // +0x60 being leakDist without an exit router, else the router path's own (virtual) plus
        // this path's length: worked out from the map's paths, on or off. A path the map turns on
        // later chains through its exit paths like one on from the start (recording
        // hero_maps6/map_bloonariusprime_benjamin_l10_r40 rt 1789: PathPrime1's segments, exiting
        // into PathPrime2, come after all of PathPrime2's in the First list, so the Trojan's 5th
        // of 11 is Black 597). RRBTD6_NO_ACTIVEUNTIL: the turned-on path's own until_leak (none).
        if !env_flag!("RRBTD6_NO_ACTIVEUNTIL") {
            let reversed = self.logic.reversed;
            let all: Vec<crate::data::MapPath> = self.logic.paths.iter().cloned()
                .chain(self.logic.dormant.iter().filter(|_| !reversed).cloned()).collect();
            let exits: Vec<(Vec<usize>, usize)> = all.iter()
                .map(|q| (q.exit.iter().filter_map(|t| all.iter().position(|o| o.id == *t)).collect(), 0)).collect();
            let mut until = Game::path_until_leaks(&all, &exits);
            until.truncate(self.logic.paths.len());
            self.track_until = until.into();
        }
        self.rebuild_spawn_until();
        self.logic_rebuild_spawn_route();
    }

    /// VERIFIED-DECOMP P-UNTILSPAWNALL (as P-UNTILLEAKALL): Path.get_MaxDistUntilSpawn (58.2 @0x1812b0270) and
    /// Splitter.get_MaxDistUntilSpawn (@0x1812a26b0) take the longest way in over all a splitter's paths, inactive
    /// ones too. Recording fullgame_hard/fg_hard_workshop rt 56883 (`W 991`, missedRate): a Zebra 8.7 along
    /// PathMiddle2 is 0.465 through the map, past the closed belts P1-Extra and P2-Extra; the ways that are
    /// open gave 0.193, and no extra bullet at rt 56888. RRBTD6_NO_UNTILSPAWNALL.
    fn rebuild_spawn_until(&mut self) {
        let reversed = self.logic.reversed;
        let all: Vec<MapPath> = self.logic.paths.iter().cloned()
            .chain(self.logic.dormant.iter().cloned().map(|mut p| {
                if reversed {
                    crate::game::reverse_map_path(&mut p);
                }
                p
            }))
            .collect();
        // MaxDistUntilSpawnFromPathEnd (@0x1812b01e0).
        fn from_end(i: usize, all: &[MapPath], memo: &mut [Option<f32>], depth: u32) -> f32 {
            if let Some(v) = memo[i] {
                return v;
            }
            let total = all[i].dists.last().copied().unwrap_or(0.0);
            let into: Vec<usize> = all[i].entry.iter().filter_map(|id| all.iter().position(|q| q.id == *id)).collect();
            let v = if into.is_empty() || depth > 64 {
                total - Game::path_ends(&all[i]).0.unwrap_or(0.0)
            } else {
                into.iter().map(|&k| from_end(k, all, memo, depth + 1)).fold(f32::MIN, f32::max) + total
            };
            memo[i] = Some(v);
            v
        }
        let mut memo = vec![None; all.len()];
        let n = self.logic.paths.len();
        let out: Vec<f32> = (0..n).map(|i| from_end(i, &all, &mut memo, 0) - all[i].dists.last().copied().unwrap_or(0.0)).collect();
        self.logic.spawn_until = out.into();
    }

    /// Splitter.UpdateActivePaths (VERIFIED-DECOMP @0x180f62ed0): each splitter's activePaths are its
    /// paths with isActive, in order; Rout (@0x180f62e40) takes nextPathIndex (kept; wraps to 0 past
    /// the end) from them. So a path turned off drops out of the routes too (recording
    /// map_workshop_powercore_tw rt 325: after the PowerCore, bloons take P4-Extra, not P4).
    /// RRBTD6_NO_ROUTE_ACTIVE: turned-off paths stay in the routes.
    fn logic_rebuild_routes(&mut self) {
        let paths = &self.logic.paths;
        let off: &[i64] = if env_flag!("RRBTD6_NO_ROUTE_ACTIVE") { &[] } else { &self.logic.inactive };
        let ids = &mut self.logic.splitter_ids;
        let mut route = |to: &[i64], splitter: i64| -> (Vec<usize>, usize) {
            let list = to.iter().filter(|t| !off.contains(t)).filter_map(|t| paths.iter().position(|q| q.id == *t)).collect();
            let s = ids.iter().position(|x| *x == splitter).unwrap_or_else(|| {
                ids.push(splitter);
                ids.len() - 1
            });
            (list, s)
        };
        self.track_exit = paths.iter().map(|q| route(&q.exit, q.exit_splitter)).collect();
        self.track_entry = paths.iter().map(|q| route(&q.entry, q.entry_splitter)).collect();
        // P-ROUTEIDS: P-MOABROUT goes by the tracks' ids, a path that turned on since the start too: recording
        // update58/lg_90 rt 1819 (Workshop), two Ceramics put back past PathMiddle3's start both go to PathMiddle2,
        // neither to the open MoabRamp. RRBTD6_NO_ROUTEIDS.
        if !env_flag!("RRBTD6_NO_ROUTEIDS") {
            self.track_ids = paths.iter().map(|q| q.id).collect::<Vec<_>>().into();
        }
        self.routs.resize(ids.len().dmax(self.routs.len()), 0);
    }

    /// The track the spawn splitter keeps for a boss (SplitterModel.overriddenBossPath), if it is one of the tracks.
    /// VERIFIED-DECOMP P-BOSSPATHDATA: Spawner.Emit (58.2 @0x1812b2220) looks an isBoss bloon's up in PathManager.paths by that id;
    /// with none, it goes by the splitter as any bloon does. RRBTD6_NO_BOSSPATHDATA.
    pub(super) fn boss_track(&self) -> Option<u8> {
        let id = self.logic.boss_path.filter(|_| !env_flag!("RRBTD6_NO_BOSSPATHDATA"))?;
        self.logic.paths.iter().position(|p| p.id == id).map(|k| k as u8)
    }

    /// The point `from` past the spawn distance of the boss's own path while that path is still off (`boss_track_placed` turns it on). Display only.
    pub(super) fn boss_idle_point(&self, from: f32) -> Option<[f32; 2]> {
        let mut p = self.logic.dormant.iter().find(|p| Some(p.id) == self.logic.boss_path)?.clone();
        if self.logic.reversed {
            reverse_map_path(&mut p);
        }
        let start = Game::path_ends(&p).0.unwrap_or(0.0);
        Some(Track::with_info(p.points.clone(), &p.dists, &p.speeds, &p.quick).with_ids(&p).pos(start + from))
    }

    /// P-BOSSPATHOFF: `boss_track` for a boss the splitter places now: PathManager.paths holds the inactive paths too, so
    /// one that is off joins the tracks here, still off for every splitter (recordings cov_bosses/{lych_t3,phayze_t4,
    /// dreadbloon_t4}: Ancient Portal's PathBoss, Cargo's PathSpecial, Bloonarius Prime's PathBoss). RRBTD6_NO_BOSSPATHOFF.
    pub(super) fn boss_track_placed(&mut self) -> Option<u8> {
        if let Some(id) = self.logic.boss_path {
            let off = self.logic.dormant.iter().position(|p| p.id == id);
            if let Some(i) = off.filter(|_| !env_flag!("RRBTD6_NO_BOSSPATHDATA") && !env_flag!("RRBTD6_NO_BOSSPATHOFF")) {
                self.logic.inactive.push(id);
                self.logic.boss_only.push(id);
                self.logic_add_path(i);
            }
        }
        self.boss_track()
    }

    /// Track `k`'s path is off on the map (Path.isActive false): a track for the bloons on it only (P-BOSSPATHOFF, P-BIRDIDLEPATH).
    pub(super) fn track_is_off(&self, k: usize) -> bool {
        self.track_ids.get(k).is_some_and(|id| self.logic.inactive.contains(id))
    }

    /// VERIFIED-DECOMP P-BIRDIDLEPATH: GyrfalconPattern.GetDestinationPathSegment (@0x1810f51c0) asks PathManager.GetPathSegmentsInRange
    /// (58.2 @0x1812ab0a0), which leaves out only paths that are hidden and inactive: a bird carries its bloons to an inactive path's
    /// segment too, and they go on along that path. Such a path within the handler's reach joins the tracks as P-BOSSPATHOFF's does.
    /// Recording cmb1226 rt 1236 (Ancient Portal): Zebra 1842 goes to 94.5 of PathBoss. RRBTD6_NO_BIRDIDLEPATH.
    pub(super) fn open_idle_paths(&mut self, c: [f32; 2], range: f32) {
        while let Some(i) = self.logic.dormant.iter().position(|p| {
            !p.hidden && self.idle_segs.iter().find(|s| s.0 == p.id).is_some_and(|(_, sg, ok)| {
                sg.iter().zip(ok).any(|(q, ok)| *ok && (q[0] - c[0]).powi(2) + (q[1] - c[1]).powi(2) < range * range)
            })
        }) {
            let id = self.logic.dormant[i].id;
            self.logic.inactive.push(id);
            self.logic.boss_only.push(id);
            self.logic_add_path(i);
        }
    }

    /// The id of track `k`'s path, as a save keeps it.
    pub(crate) fn save_path_id(&self, k: u8) -> Option<i64> {
        self.track_ids.get(k as usize).copied()
    }

    /// The track a saved path is now. VERIFIED-DECOMP P-SAVEPATHID: Bloon.GetSaveData (58.2 @0x1812f1db0) writes the path's
    /// id and SetSaveData (@0x1812f4f10) asks PathManager.GetPath for it, among all the paths, on or off. Tracks are in the
    /// order the match turned them on (a bird's reach, a boss's own path, a map event), so the place in that list is not the
    /// path: a loaded bloon went to another one, or past the end and the game closed. A path the loaded match hasn't turned
    /// on joins as an off path does (P-BOSSPATHOFF). A save without ids keeps its place where there is one, else the first
    /// spawn track. RRBTD6_NO_SAVEPATHID: the place only.
    pub(crate) fn load_path(&mut self, id: Option<i64>, k: u8) -> u8 {
        if let Some(id) = id.filter(|_| !env_flag!("RRBTD6_NO_SAVEPATHID")) {
            if self.track_ids.get(k as usize) == Some(&id) {
                return k;
            }
            if let Some(i) = self.track_ids.iter().position(|&t| t == id) {
                return i as u8;
            }
            if let Some(i) = self.logic.dormant.iter().position(|p| p.id == id && p.points.len() > 1) {
                self.logic.inactive.push(id);
                self.logic.boss_only.push(id);
                self.logic_add_path(i);
                return (self.tracks.len() - 1) as u8;
            }
        }
        if (k as usize) < self.tracks.len() { k } else { self.spawn_tracks.first().map_or(0, |&t| t as u8) }
    }

    /// The spawn tracks and the spawner's route over the active paths.
    fn logic_rebuild_spawn_route(&mut self) {
        let paths = &self.logic.paths;
        let off = &self.logic.inactive;
        self.spawn_tracks = (0..paths.len()).filter(|&k| paths[k].entry.is_empty() && !paths[k].name.contains("Boss") && !off.contains(&paths[k].id)).collect();
        // Splitter.UpdateActivePaths (VERIFIED-DECOMP @0x180f62ed0) filters its paths list, the
        // map's order, not the order the paths came on (tracks are appended as they turn on):
        // recording map_spapits_sequence_tw, after the tar-pit switch round 41's Blacks go PathE,
        // A, B, C, D (map order), though the event turns on A, B, C, D, E. RRBTD6_NO_PATHORDER.
        if !env_flag!("RRBTD6_NO_PATHORDER") {
            let order = &self.logic.path_order;
            self.spawn_tracks.sort_by_key(|&k| order.iter().position(|id| *id == paths[k].id).unwrap_or(usize::MAX));
        }
        if self.spawn_tracks.is_empty() {
            self.spawn_tracks.push(0);
        }
        self.spawn_route = self.logic.spawner.as_ref().and_then(|s| {
            crate::map_routes::SpawnRoute::new(s, |id| if off.contains(&id) { None } else { self.logic.paths.iter().position(|t| t.id == id) })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// P-SAVEPATHID: a bloon on a path the match turned on later (Workshop's side paths join as a bird reaches them) loads
    /// on that path, whatever else the loaded match has turned on; a save from before the ids keeps the match going.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted (run setup)")]
    fn a_save_loads_bloons_on_paths_turned_on_in_play() {
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted"));
        if !root.join("maps/workshop/map.json").exists() {
            return;
        }
        let player = |slot: u8| rrbtd6_coop::Player { slot, name: format!("P{slot}"), ready: true, connected: true,
            profile: rrbtd6_coop::PlayerProfile { hero: "Quincy".into(), level: 1, ..Default::default() }, endpoint: String::new(), key_hash: String::new() };
        let setup = rrbtd6_coop::MatchStart { seed: 1, steps_per_frame: rrbtd6_coop::STEPS_PER_FRAME as u8,
            room: rrbtd6_coop::Room { revision: 1, settings: rrbtd6_coop::Settings { map: "workshop".into(), ..Default::default() }, players: (0..2u8).map(player).collect(), mods: Vec::new() } };
        let (mut g, _) = crate::coop_soak::build_game(root, &setup, 0).unwrap();
        // (Bloons are saved in boss matches only, P-SAVENOBLOONS.)
        g.boss_game = Some(crate::game::BossGame::default());
        let start = g.clone();
        g.open_idle_paths([0.0, 0.0], 10_000.0);
        assert!(g.tracks.len() > start.tracks.len() + 1, "Workshop has side paths");
        let last = (g.tracks.len() - 1) as u8;
        let red = g.by_name["Red"];
        g.spawn_on_unheld(red, 50.0, last);
        let want = g.save_path_id(last).unwrap();
        let mut save = crate::saved_games::snapshot(&g, "workshop", "Medium", None, "test");
        let mut loaded = start.clone();
        crate::saved_games::restore(&mut loaded, &save).unwrap();
        assert_eq!(loaded.save_path_id(loaded.bloons[0].path), Some(want));
        assert_eq!(loaded.bloons[0].pos, g.bloons[0].pos);
        save.bloons[0].path_id = None;
        let mut old = start.clone();
        crate::saved_games::restore(&mut old, &save).unwrap();
        assert!((old.bloons[0].path as usize) < old.tracks.len());
    }

    fn area(id: i64, height: f32) -> Area {
        Area { id, kind: 3, points: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]], holes: Vec::new(), height, render_offset: 0.0, blockers: Vec::new(), is_disabled: false, is_blocker: false, is_input_blocking: false, does_not_highlight: false, buffs: Vec::new(), takes: None }
    }

    fn game_with(logic: LogicDef, areas: Vec<Area>) -> Game {
        let mut g = super::tests_support::game();
        g.logic = LogicState {
            removeables: logic.removeables.iter().map(|r| RemoveableState { active: r.active && !r.after_others, ..Default::default() }).collect(),
            events_active: logic.events.iter().map(|e| e.active).collect(),
            triggered: logic.events.iter().map(|e| vec![false; e.triggers.len()]).collect(),
            regen_active: logic.regens.iter().map(|r| (r.id, r.active)).collect(),
            pool: areas.clone().into(),
            def: logic.into(),
            ..Default::default()
        };
        // (Only these areas: the test game's game.json embeds its map's own since game_data 16.)
        g.areas.retain(|a| a.id == 0);
        g.areas.extend(areas);
        g
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn selling_takes_the_cash_and_the_areas_and_fires_events() {
        let tree = RemoveableDef { id: 1, name: "Tree".into(), cost: 500, active: true, destroy_area: true, areas: vec![10], hide: vec![3], hide_delay: 0.0, sold_anims: vec![], sold_fx: vec![], ..Default::default() };
        let event = EventDef { id: 2, once: true, all: false, active: true, triggers: vec![Trigger::RemoveableSold { id: 1 }], actions: vec![Action::Area { ids: vec![11], create: false }] };
        let mut g = game_with(LogicDef { removeables: vec![tree], events: vec![event], target_zones: vec![], ship_capture: None, regens: vec![], platforms: vec![], clicks: vec![], gizmos: vec![], tower_freeze: None, ..Default::default() }, vec![area(10, 1.0), area(11, 1.0)]);
        assert_eq!(g.removeable_at([5.0, 5.0]), Some(0));
        g.cash = 499.0;
        assert!(!g.sell_removeable(0), "not enough cash");
        assert_eq!(g.areas.iter().filter(|a| a.id != 0).count(), 2);
        g.cash = 700.0;
        assert!(g.sell_removeable(0));
        assert_eq!(g.cash, 200.0);
        assert_eq!(g.areas.iter().filter(|a| a.id != 0).count(), 0, "its area and the event's");
        assert_eq!(g.logic.hide_parts, vec![3]);
        assert_eq!(g.removeable_at([5.0, 5.0]), None);
        assert!(!g.sell_removeable(0), "only once");
    }

    /// Ship Capture: the right ship alone lies there at the start, leaves as round 5 starts and is back in round 9, its planks out in round 10.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn the_pirate_ships_come_and_go() {
        let ship = ShipCaptureDef { anims: ["l", "r", "lp", "rp"].map(String::from).to_vec(), ..Default::default() };
        let mut g = game_with(LogicDef { ship_capture: Some(ship), ..Default::default() }, vec![]);
        let at = |g: &Game| { let (a, r) = g.ship_anims().unwrap(); (a.map(|x| x.1), r) };
        assert_eq!(at(&g), ([false, true, false, true], (0, 0)));
        g.logic_ship_capture(4, true);
        assert_eq!(at(&g), ([true, false, true, false], (4, 0)), "the left one has docked, the right one has gone");
        g.logic_ship_capture(8, true);
        assert_eq!(at(&g), ([true, true, true, false], (8, 0)), "docking, no planks yet");
        g.logic_ship_capture(9, false);
        assert_eq!(at(&g), ([false, true, false, true], (9, 1)));
    }

    /// Scrapyard Derby's guard rails: 500, 1,000, 1,500 (recording popup_2_sale_scrapyardderby).
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn each_guard_rail_sold_makes_the_next_dearer() {
        let rail = |id| RemoveableDef { id, cost: 500, active: true, cost_increase: 1.0, ..Default::default() };
        let mut g = game_with(LogicDef { removeables: vec![rail(1), rail(2), rail(3)], ..Default::default() }, vec![]);
        g.cash = 2999.0;
        assert_eq!(g.removeable_price(1), Some(500));
        assert!(g.sell_removeable(1));
        assert_eq!((g.cash, g.removeable_price(0)), (2499.0, Some(1000)));
        assert!(g.sell_removeable(0));
        assert_eq!((g.cash, g.removeable_price(2)), (1499.0, Some(1500)));
        assert!(!g.sell_removeable(2), "not enough");
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn an_ore_vein_pays_after_its_rounds() {
        let mut g = game_with(LogicDef { removeables: vec![RemoveableDef { id: 7, cost: 435, active: true, rounds: 3, reward: 870, hide: vec![4], ..Default::default() }], ..Default::default() }, vec![]);
        g.cash = 1000.0;
        assert!(g.sell_removeable(0));
        assert_eq!((g.cash, g.removeable_rounds(0), g.logic.hide_parts.len()), (565.0, Some(3), 0));
        assert!(!g.sell_removeable(0), "it is being mined already");
        assert_eq!(g.removing_removeables(), vec![(0, 3)]);
        g.logic_round_end();
        g.logic_round_end();
        assert_eq!((g.cash, g.removeable_rounds(0)), (565.0, Some(1)));
        // (As a loaded save has it.)
        let mut g = game_with(LogicDef { removeables: vec![RemoveableDef { id: 7, cost: 435, active: true, rounds: 3, reward: 870, hide: vec![4], ..Default::default() }], ..Default::default() }, vec![]);
        g.cash = 565.0;
        assert!(g.restore_removing(0, 1));
        g.logic_round_end();
        assert_eq!((g.cash, g.removeable_rounds(0), g.logic.hide_parts.clone()), (1435.0, None, vec![4]));
        assert!(!g.removeable_there(0) && g.sold_removeables() == vec![0]);
        g.logic_round_end();
        assert_eq!(g.cash, 1435.0, "once");
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn the_last_mushroom_waits_for_the_others() {
        let one = |id, after_others| RemoveableDef { id, cost: 250, active: true, after_others, ..Default::default() };
        let mut g = game_with(LogicDef { removeables: vec![one(1, false), one(2, false), one(3, true)], ..Default::default() }, vec![]);
        g.cash = 1e9;
        assert!(!g.sell_removeable(2) && g.sell_removeable(0) && !g.sell_removeable(2) && g.sell_removeable(1));
        assert!(g.sell_removeable(2) && !g.sell_removeable(2));
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_play_music_action_switches_the_map_music_when_its_event_fires() {
        // Skull Peak: selling the volcano's removeable erupts it, and its PlayMusicUnityAction
        // switches the music (SwitchNewMusicTrack).
        let volcano = RemoveableDef { id: 1, name: "Volcano".into(), cost: 10, active: true, destroy_area: false, areas: vec![10], hide: vec![], hide_delay: 0.0, sold_anims: vec![], sold_fx: vec![], ..Default::default() };
        let event = EventDef { id: 2, once: true, all: false, active: true, triggers: vec![Trigger::RemoveableSold { id: 1 }], actions: vec![Action::Music { id: "MusicTribesJaloonMix".into() }] };
        let mut g = game_with(LogicDef { removeables: vec![volcano], events: vec![event], target_zones: vec![], ship_capture: None, regens: vec![], platforms: vec![], clicks: vec![], gizmos: vec![], tower_freeze: None, ..Default::default() }, vec![area(10, 1.0)]);
        assert_eq!(g.logic.music, None);
        g.cash = 10.0;
        assert!(g.sell_removeable(0));
        assert_eq!(g.logic.music.as_deref(), Some("MusicTribesJaloonMix"));
    }

    /// P-ARSPAWNERROUND: at a round's end the 1-based Spawner round is already the next one, so a
    /// round-39 trigger fires as round index 37 ends.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn after_round_fires_at_the_end_of_that_round_index() {
        let hidden = RemoveableDef { id: 1, name: "Late".into(), cost: 1, active: false, destroy_area: false, areas: vec![10], hide: vec![], hide_delay: 0.0, sold_anims: vec![], sold_fx: vec![], ..Default::default() };
        let event = EventDef { id: 2, once: true, all: false, active: true, triggers: vec![Trigger::AfterRound { round: 39, nth: 0, primes: false, missed: false }], actions: vec![Action::Removeable { id: 1, active: true }] };
        let mut g = game_with(LogicDef { removeables: vec![hidden], events: vec![event], target_zones: vec![], ship_capture: None, regens: vec![], platforms: vec![], clicks: vec![], gizmos: vec![], tower_freeze: None, ..Default::default() }, vec![area(10, 1.0)]);
        g.round = 36;
        g.logic_round_end();
        assert_eq!(g.removeable_at([5.0, 5.0]), None);
        g.round = 37;
        g.logic_round_end();
        assert_eq!(g.removeable_at([5.0, 5.0]), Some(0));
    }

    /// triggerOnceIfRoundMissed: a game started past the round fires it at the start (Erosion:
    /// round 40 starts with the round-18 land gone; the game refused a tower there).
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn missed_after_round_fires_once_at_a_later_start() {
        let mk = |missed| EventDef { id: 2, once: true, all: false, active: true, triggers: vec![Trigger::AfterRound { round: 18, nth: 0, primes: false, missed }], actions: vec![Action::Area { ids: vec![10], create: false }] };
        for missed in [false, true] {
            let mut g = game_with(LogicDef { removeables: vec![], events: vec![mk(missed)], target_zones: vec![], ship_capture: None, regens: vec![], platforms: vec![], clicks: vec![], gizmos: vec![], tower_freeze: None, ..Default::default() }, vec![area(10, 1.0)]);
            g.round = 40;
            g.logic_start();
            assert_eq!(g.areas.iter().any(|a| a.id == 10), !missed, "missed {missed}");
        }
    }

    /// Ancient Portal's bomb: the pops near it arm it, its tap starts the count again; a save keeps the count.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn pops_near_the_bomb_arm_it() {
        let def = || LogicDef {
            events: vec![
                EventDef { id: 1, once: false, all: false, active: true, triggers: vec![Trigger::Popped { at: [50.0, 0.0], radius: 70.0, need: 3, cd: 1.0 }], actions: vec![Action::Event { id: 2, active: true }, Action::Event { id: 1, active: false }] },
                EventDef { id: 2, once: false, all: false, active: false, triggers: vec![Trigger::Click { name: "Bomb".into(), cd: 0 }], actions: vec![Action::Event { id: 2, active: false }, Action::Event { id: 1, active: true }] },
            ],
            ..Default::default()
        };
        let mut g = game_with(def(), vec![]);
        g.sim_elapsed = 119;
        g.logic_popped([50.0, 0.0]);
        g.sim_elapsed = 120;
        g.logic_popped([120.1, 0.0]);
        assert_eq!(g.logic.pops[0].1.0, 0, "too early, then too far");
        g.logic_popped([120.0, 0.0]);
        g.logic_popped([50.0, 0.0]);
        assert!(!g.map_click("Bomb"), "two aren't enough");
        let mut save = crate::saved_games::snapshot(&g, "test", "Medium", None, "fp");
        save = crate::saved_games::parse(&serde_json::to_vec(&save).unwrap()).unwrap();
        let mut g = game_with(def(), vec![]);
        crate::saved_games::restore(&mut g, &save).unwrap();
        g.logic_popped([50.0, 0.0]);
        assert!(g.map_click("Bomb") && !g.map_click("Bomb"));
        assert!(g.logic.pops.is_empty(), "counts from the start");
    }

    /// In play each popped bloon counts once, however many of its layers go.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn towers_pops_are_counted() {
        let far = Trigger::Popped { at: [0.0, 0.0], radius: 9999.0, need: 1 << 20, cd: 0.0 };
        let mut g = game_with(LogicDef { events: vec![EventDef { id: 1, once: false, all: false, active: true, triggers: vec![far], actions: vec![] }], ..Default::default() }, vec![]);
        let dart = g.tower_defs.iter().position(|d| d.0 == "DartMonkey").unwrap();
        crate::game::tests_support::place_near(&mut g, dart, 180.0);
        assert!(g.debug_spawn("Red", 5, 60.0));
        let there = g.bloons.len() as i32;
        for _ in 0..3000 {
            g.step();
        }
        let n = g.logic.pops.first().map_or(0, |p| p.1.0);
        assert!((1..=there).contains(&n), "{n} of {there}");
    }

    /// A match on an exported map (none: not extracted here).
    fn on_map(key: &str) -> Option<Game> {
        let text = std::fs::read_to_string(format!("{}/../local_extracted/maps/{key}/map.json", env!("CARGO_MANIFEST_DIR"))).ok()?;
        let map: crate::data::MapData = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{key}: {e}"));
        let mut g = super::tests_support::game();
        let active: Vec<MapPath> = map.paths.iter().filter(|p| p.active && p.points.len() > 1).cloned().collect();
        g.tracks = active.iter().map(|p| Track::with_info(p.points.clone(), &p.dists, &p.speeds, &p.quick)).collect();
        g.track_exit = (vec![(Vec::new(), 0); active.len()]).into();
        g.track_entry = (vec![(Vec::new(), 0); active.len()]).into();
        g.logic = LogicState::new(&map, active, Vec::new(), false);
        g.areas = map.areas.iter().filter(|a| !a.is_disabled).cloned().collect::<Vec<_>>().into();
        g.freeplay_seed = 424242;
        g.logic_start();
        Some(g)
    }

    /// Lotus Island: a Vengeful True Sun God on the platform turns the five trees dark (P-VENGEFUL); a plain one doesn't.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_vengeful_temple_turns_the_lotus_trees_dark() {
        let Some(mut g) = on_map("lotusisland") else { return };
        g.cash = 1e9;
        let sm = g.tower_defs.iter().position(|x| x.0 == "SuperMonkey").unwrap();
        // (Data from before the trigger was exported: nothing to check.)
        if !g.logic.def.events.iter().flat_map(|e| &e.triggers).any(|x| matches!(x, Trigger::TowerInArea { mutators, .. } if !mutators.is_empty())) {
            return;
        }
        // (As a load puts it: the other tests' map lies under the footprint test here.)
        assert!(g.place_at(sm, [0.7, 38.6], false));
        for _ in 0..5 {
            assert!(g.upgrade(0, 0));
        }
        assert!(g.logic.emit_new.is_empty());
        g.towers[0].vengeful = true;
        g.logic_tower_mutated(0);
        assert_eq!(g.logic.emit_new.len(), 5);
    }

    /// A prop's cooldown that began long before the save has as much left after it (hunt seeds 4189, 4229).
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_cooldown_runs_on_through_a_save() {
        let def = || {
            let cool = EventDef { id: 2, once: false, all: false, active: true, triggers: vec![Trigger::SimTime { frames: 3600, round_time: false }], actions: vec![] };
            LogicDef { events: vec![cool], ..Default::default() }
        };
        let mut g = game_with(def(), vec![]);
        g.steps = 9000;
        g.logic.sim_start = vec![((0, 0), (6000, 0))];
        let save = crate::saved_games::snapshot(&g, "test", "Medium", None, "fp");
        let mut back = game_with(def(), vec![]);
        crate::saved_games::restore(&mut back, &crate::saved_games::parse(&serde_json::to_vec(&save).unwrap()).unwrap()).unwrap();
        assert_eq!(back.steps as i64 - back.logic.sim_start[0].1.0, 3000);
    }

    /// What the maps' own shots do to a bloon in reach (docs/dev/research/map-secrets.md): health off, frames stopped, frames run back.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn what_the_maps_own_shots_do() {
        let mut wrong = Vec::new();
        for (key, event, bloon, hurt, still, back) in [
            ("ancientportal", 2143, "Moab", 50, 540, false),
            ("ancientportal", 2143, "Red", 50, 540, false),
            ("castlerevenge", 3679, "Ceramic", 0, 0, true),
            ("castlerevenge", 3679, "Moab", 0, 0, false),
            ("darkdungeons", 3062, "Ceramic", 10, 60, false),
            ("darkdungeons", 3249, "Lead", 5, 60, false),
            ("darkdungeons", 3249, "Moab", 0, 0, false),
            ("lotusisland", 3129, "Lead", 0, 180, false),
            ("lotusisland", 3129, "Moab", 0, 60, false),
            ("ravine", 2465, "Moab", 3, 0, false),
            ("scrapyard", 3655, "Ceramic", 10, 360, false),
            ("scrapyard", 3655, "Red", 5, 360, false),
            ("scrapyard", 3655, "Moab", 0, 0, false),
            ("tinkerton", 2073, "Moab", 53, 180, false),
        ] {
            let Some(mut g) = on_map(key) else { continue };
            let Some(kind) = g.bloon_kind(bloon) else { panic!("{bloon}") };
            let Some(ev) = g.logic.def.events.iter().find(|e| e.id == event).cloned() else { wrong.push(format!("{key}: no event {event}")); continue };
            let at = ev.actions.iter().find_map(|a| if let Action::Emit { pos, .. } = a { Some(*pos) } else { None }).unwrap();
            // The spot of the track nearest to it, a little before it.
            let mut best = (f32::MAX, 0.0, 0);
            let mut scan = on_map(key).unwrap();
            for path in 0..scan.tracks.len() as u8 {
                for d in 0..700 {
                    scan.spawn_on_unheld(kind, d as f32 * 3.0, path);
                    let Some(b) = scan.bloons.pop() else { continue };
                    let q = (b.pos[0] - at[0]).powi(2) + (b.pos[1] - at[1]).powi(2);
                    if q >= best.0 {
                        continue;
                    }
                    // (Not where the track ends: Scrapyard's crusher stands there.)
                    let id = scan.spawn_on_unheld(kind, b.dist + 20.0, path);
                    scan.lives = scan.lives.max(1e6);
                    scan.step();
                    if scan.bloons.iter().any(|b| b.id == id) {
                        best = (q, b.dist, path);
                    }
                    scan.bloons.clear();
                }
            }
            g.spawn_on_unheld(kind, best.1, best.2);
            let id = g.bloons[0].id;
            g.bloons[0].hp = 1000;
            for a in ev.actions {
                g.logic_action(a);
            }
            let (mut was, mut still_for, mut ran_back, mut hp) = (best.1, 0, false, 1000);
            let mut seen = 0;
            for _ in 0..700 {
                g.step();
                let Some(b) = g.bloons.iter().find(|b| b.id == id) else { break };
                seen += 1;
                still_for += i32::from(b.dist == was);
                ran_back |= b.dist < was;
                (was, hp) = (b.dist, b.hp);
            }
            let got = (1000 - hp, still_for, ran_back);
            if got.0 != hurt || (got.1 - still).abs() > 2 || got.2 != back {
                wrong.push(format!("{key} {event} {bloon}: {got:?}, not {:?} ({} from it at {}, there for {seen} frames)", (hurt, still, back), best.0.sqrt(), best.1));
            }
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    /// P-SAVEMAP, P-SAVEROUNDFIRST: every map, some rounds in, everything tapped and bought, comes back as it was.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn every_map_comes_back_as_it_was_left() {
        let mut wrong = Vec::new();
        for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/maps")).into_iter().flatten().flatten() {
            let key = entry.file_name().to_string_lossy().into_owned();
            for round in [0, 13, 40] {
                let Some(mut g) = on_map(&key) else { continue };
                if round > 0 {
                    g.round = round;
                    g.logic_round_set();
                }
                (g.round_clock, g.sim_elapsed) = (20_000, 21_000);
                g.cash = 1e9;
                for i in 0..g.logic.def.clicks.len() {
                    g.map_click_index(i);
                }
                for i in 0..g.logic.def.removeables.len() + g.logic.def.regens.len() {
                    g.sell_removeable(i);
                }
                for i in 0..g.gizmo_count() {
                    g.buy_gizmo(i);
                }
                // (A save is written between rounds: what was shot or is on its way isn't the map's.)
                let save = crate::saved_games::snapshot(&g, &key, "Medium", None, "fp");
                let save = crate::saved_games::parse(&serde_json::to_vec(&save).unwrap()).unwrap();
                let mut back = on_map(&key).unwrap();
                if let Err(e) = crate::saved_games::restore(&mut back, &save) {
                    wrong.push(format!("{key} at {round}: {e}"));
                    continue;
                }
                let areas = |g: &Game| { let mut a: Vec<i64> = g.areas.iter().map(|a| a.id).collect(); a.sort(); a };
                let paths = |g: &Game| { let mut p: Vec<i64> = g.logic.paths.iter().filter(|p| p.active).map(|p| p.id).collect(); p.sort(); p };
                if areas(&g) != areas(&back) {
                    wrong.push(format!("{key} at {round}: areas {:?} / {:?}", areas(&g), areas(&back)));
                }
                if paths(&g) != paths(&back) || g.map_speed != back.map_speed {
                    wrong.push(format!("{key} at {round}: paths {:?} / {:?}", paths(&g), paths(&back)));
                }
                if g.sold_removeables() != back.sold_removeables() {
                    wrong.push(format!("{key} at {round}: obstacles"));
                }
                let (mut a, mut b) = (g.map_save(), back.map_save());
                for s in [&mut a, &mut b].into_iter().flatten() {
                    s.gizmos.iter_mut().flatten().for_each(|g| (g.sending, g.waiting) = (false, false));
                }
                if a != b {
                    wrong.push(format!("{key} at {round}: {a:?} / {b:?}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.iter().map(|w| w.chars().take(500).collect::<String>()).collect::<Vec<_>>().join("\n"));
    }

    /// Every exported map loads (one that doesn't silently plays game.json's map instead) and its
    /// logic runs: every removeable bought, every round ended, every path turned on with bloons routed.
    #[test]
    fn every_exported_map_loads_and_runs() {
        let maps = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../local_extracted/maps");
        let Ok(dir) = std::fs::read_dir(&maps) else { return };
        let (mut loaded, mut with_logic) = (0, 0);
        for entry in dir.flatten() {
            let Ok(text) = std::fs::read_to_string(entry.path().join("map.json")) else { continue };
            let name = entry.file_name().to_string_lossy().into_owned();
            let map: crate::data::MapData = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
            loaded += 1;
            if map.logic.is_none() && map.spawner.is_none() {
                continue;
            }
            with_logic += 1;
            let mut g = super::tests_support::game();
            let active: Vec<MapPath> = map.paths.iter().filter(|p| p.active && p.points.len() > 1).cloned().collect();
            let live: Vec<Area> = map.areas.iter().filter(|a| !a.is_disabled).cloned().collect();
            g.tracks = active.iter().map(|p| Track::with_info(p.points.clone(), &p.dists, &p.speeds, &p.quick)).collect();
            g.track_exit = (vec![(Vec::new(), 0); active.len()]).into();
            g.track_entry = (vec![(Vec::new(), 0); active.len()]).into();
            g.logic = LogicState::new(&map, active, Vec::new(), false);
            g.areas.extend(live);
            g.logic_start();
            g.cash = 1e9;
            for round in 0..200 {
                g.round = round;
                let bloon = round % g.defs.len();
                g.logic_pre_spawn(bloon);
                g.logic_round_end();
                for i in 0..g.logic.def.removeables.len() {
                    g.sell_removeable(i);
                }
                for &to in &g.spawn_tracks {
                    assert!(to < g.tracks.len(), "{name}: spawn track");
                }
                if let Some(route) = &g.spawn_route {
                    for e in 0..4 {
                        let tags = g.defs[bloon].tags.clone();
                        assert!(route.route(e, round as i32, &tags).is_none_or(|t| t < g.tracks.len()), "{name}: route");
                    }
                }
            }
        }
        if loaded > 0 {
            eprintln!("{loaded} maps loaded, {with_logic} with logic or a spawner");
        }
    }

    /// The shared path grid is kept from one waiting attack to the next while every attack it goes by is as it was
    /// (`shared_seen`). Here towers are placed, sold, moved and upgraded, removeables bought, areas taken away and paths
    /// opened between the steps of a busy round, and `shared_grid_update` goes by everything again each time it would
    /// have kept its lists: it panics if one of them comes out different.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn the_kept_path_grid_is_what_a_fresh_look_gives() {
        use super::tests_support::{SHARED_AGAIN, SHARED_SAME};
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted");
        let text = std::fs::read_to_string(format!("{root}/game/game.json")).unwrap();
        SHARED_AGAIN.set(true);
        let (mut maps, mut done, mut calls) = (0, [0usize; 7], 0);
        for name in ["quarry", "cargo", "sunsetgulch", "sanctuary", "onetwotree", "spillway"] {
            let Ok(map) = std::fs::read_to_string(format!("{root}/maps/{name}/map.json")) else { continue };
            maps += 1;
            let mut d: crate::data::GameData = serde_json::from_str(&text).unwrap();
            d.map = serde_json::from_str(&map).unwrap();
            let mut g = Game::new(d);
            (g.cash, g.lives, g.freeplay_seed) = (1e12, 1e9, 7);
            let shares = |g: &Game, d: usize, k: &str| g.tower_tiers[d].as_ref().and_then(|t| t.tiers.get(k)).is_some_and(|t| t.attacks.iter().any(|a| a.adds_shared));
            let mut defs: Vec<usize> = (0..g.tower_defs.len()).filter(|&d| ["000", "204", "402"].iter().any(|k| shares(&g, d, k))).collect();
            defs.sort_by(|a, b| g.tower_defs[*a].0.cmp(&g.tower_defs[*b].0));
            assert!(!defs.is_empty(), "no tower adds to the shared grid");
            // The next free spot of a walk over the map.
            let mut spot = 0usize;
            let mut place = |g: &mut Game| (0..400).any(|_| {
                spot += 1;
                g.place(defs[spot % defs.len()], [-140.0 + (spot * 37 % 281) as f32, -105.0 + (spot * 53 % 211) as f32])
            });
            for _ in 0..24 {
                place(&mut g);
            }
            assert!(g.towers.len() >= 8, "{name}: {} towers", g.towers.len());
            g.round = 40;
            g.start_round();
            SHARED_SAME.set(0);
            for n in 0..280usize {
                if n % 5 == 0 {
                    g.debug_spawn("Ceramic", 1, 0.0);
                }
                let own: Vec<usize> = (0..g.towers.len()).filter(|&t| g.towers[t].sub.is_none()).collect();
                let t = own.get(n * 7 % own.len().max(1)).copied();
                // (Two changes before one step now and then: a sale and a new tower keep the number of towers.)
                for kind in [Some(n % 7), (n % 3 == 0).then_some((n / 3) % 7)].into_iter().flatten() {
                    let t = t.filter(|&t| t < g.towers.len());
                    done[kind] += match (kind, t) {
                        (0, _) => place(&mut g),
                        (1, Some(t)) if own.len() > 6 && g.towers[t].sub.is_none() => { g.sell(t); true }
                        (2, Some(t)) => { let p = g.towers[t].pos; g.towers[t].pos = [p[0] + 2.5, p[1] - 1.5]; true }
                        (3, Some(t)) if g.towers[t].sub.is_none() => {
                            g.towers[t].tiers = if g.towers[t].tiers == [2, 0, 4] { [4, 0, 2] } else { [2, 0, 4] };
                            g.shover_seen = None;
                            true
                        }
                        (4, _) => (0..g.logic.def.removeables.len()).any(|i| g.sell_removeable(i)),
                        (5, _) => match g.logic.dormant.first().map(|p| p.id) { Some(id) if n > 60 => { g.logic_activate_path(id); true } _ => false },
                        (6, _) if n > 90 => match g.areas.iter().find(|a| a.id != 0 && !a.blockers.is_empty()).map(|a| a.id) { Some(id) => { g.logic_destroy_area(id); true } None => false },
                        _ => false,
                    } as usize;
                }
                g.step();
                // (In a game only an attack that shoots by the grid asks for it.)
                g.shared_grid_update();
            }
            assert!(!g.shared_lists.is_empty(), "{name}: no lists");
            eprintln!("{name}: {} towers, {} lists, kept {} times in 280 steps", g.towers.len(), g.shared_lists.len(), SHARED_SAME.get());
            calls += SHARED_SAME.get();
        }
        SHARED_AGAIN.set(false);
        eprintln!("placed, sold, moved, upgraded, bought, path opened, area gone: {done:?} on {maps} maps");
        if maps == 6 {
            assert!(done.iter().all(|&n| n > 0), "{done:?}");
            assert!(calls > 280, "the lists were kept only {calls} times");
        }
    }

    #[test]
    fn a_newer_exports_kinds_do_not_stop_a_map_loading() {
        let def: LogicDef = serde_json::from_value(serde_json::json!({"removeables":[],"events":[{"id":1,"once":true,"all":false,"active":true,
            "triggers":[{"kind":"SomethingNew","x":1},{"kind":"StartMap"}],"actions":[{"kind":"AlsoNew"}]}]})).unwrap();
        assert_eq!(def.events[0].triggers, vec![Trigger::Other, Trigger::StartMap]);
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn start_round_and_lives_triggers_fire_at_their_moment() {
        let hidden = |id| RemoveableDef { id, name: "Late".into(), cost: 1, active: false, destroy_area: false, areas: vec![10], hide: vec![], hide_delay: 0.0, sold_anims: vec![], sold_fx: vec![], ..Default::default() };
        let event = |id, trigger, target| EventDef { id, once: true, all: false, active: true, triggers: vec![trigger], actions: vec![Action::Removeable { id: target, active: true }] };
        let logic = LogicDef { removeables: vec![hidden(1)], events: vec![event(2, Trigger::StartRound { round: 5, nth: 0, primes: false, from_start: false }, 1)], target_zones: vec![], ship_capture: None, regens: vec![], platforms: vec![], clicks: vec![], gizmos: vec![], tower_freeze: None, ..Default::default() };
        let mut g = game_with(logic, vec![area(10, 1.0)]);
        g.round = 3;
        g.logic_round_start(0);
        assert_eq!(g.removeable_at([5.0, 5.0]), None);
        g.round = 4;
        g.logic_round_start(0);
        assert_eq!(g.removeable_at([5.0, 5.0]), Some(0));

        let logic = LogicDef { removeables: vec![hidden(1)], events: vec![event(2, Trigger::LivesLower { lives: 0, percent: Some(0.5) }, 1)], target_zones: vec![], ship_capture: None, regens: vec![], platforms: vec![], clicks: vec![], gizmos: vec![], tower_freeze: None, ..Default::default() };
        let mut g = game_with(logic, vec![area(10, 1.0)]);
        g.lives = 60.0;
        g.logic_lives_lost(10.0, 100.0);
        assert_eq!(g.removeable_at([5.0, 5.0]), None);
        g.lives = 50.0;
        g.logic_lives_lost(10.0, 100.0);
        assert_eq!(g.removeable_at([5.0, 5.0]), Some(0));
    }

    /// SetAreaActiveAction: an area turned off leaves the walks and comes back at its place in the
    /// map's order; GetAreaDiscount sums the Price buffs of the area at the point.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn area_active_and_price_buffs() {
        let mut water = area(11, 0.1);
        water.buffs = vec![
            crate::data::AreaBuff { kind: "Price".into(), value: 0.15, sets: 0, id: "Area:Price".into(), priority: 0 },
            crate::data::AreaBuff { kind: "Rate".into(), value: 0.85, sets: 0, id: "Area:Rate".into(), priority: 0 },
        ];
        let lid = area(10, 45.0);
        let off = EventDef { id: 2, once: false, all: false, active: true, triggers: vec![Trigger::StartMap], actions: vec![Action::AreaActive { id: 10, active: false }] };
        let on = EventDef { id: 3, once: true, all: false, active: true, triggers: vec![Trigger::AfterRound { round: 6, nth: 10, primes: false, missed: false }], actions: vec![Action::AreaActive { id: 10, active: true }] };
        let mut g = game_with(LogicDef { removeables: vec![], events: vec![off, on], target_zones: vec![], ship_capture: None, regens: vec![], platforms: vec![], clicks: vec![], gizmos: vec![], tower_freeze: None, ..Default::default() }, vec![lid, water]);
        assert_eq!(g.area_at_point([5.0, 5.0]).map(|a| a.id), Some(10));
        assert_eq!(g.area_discount([5.0, 5.0]), 0.0);
        g.logic_start();
        assert_eq!(g.area_at_point([5.0, 5.0]).map(|a| a.id), Some(11), "the lid is off");
        assert_eq!(g.area_discount([5.0, 5.0]), 0.15);
        g.round = 4;
        g.logic_round_end();
        let order: Vec<i64> = g.areas.iter().map(|a| a.id).filter(|&i| i != 0).collect();
        assert_eq!(order, vec![10, 11], "back in its place");
        assert_eq!(g.area_discount([5.0, 5.0]), 0.0);
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn regen_sale_cost_area_and_event() {
        // Polyphemus's eye lid: 0 + 500 at rounds 16, 26, 36 (<= GetCurrentRound + 1 = 40).
        let lid = RegenDef { id: 1, name: "Lid".into(), active: true, text_key: None, area: 10, inactive_on_removed: true, cost: Some(RegenCost { base: 0.0, inc: 500.0, first: 16, between: 10 }) };
        let ev = EventDef { id: 2, once: false, all: false, active: true, triggers: vec![Trigger::RegenRemoved { id: 1 }], actions: vec![Action::AreaActive { id: 11, active: false }] };
        let mut g = game_with(LogicDef { removeables: vec![], events: vec![ev], target_zones: vec![], ship_capture: None, regens: vec![lid], platforms: vec![], clicks: vec![], gizmos: vec![], tower_freeze: None, ..Default::default() }, vec![area(10, 1.0), area(11, 1.0)]);
        g.round = 39;
        assert_eq!(g.regen_cost(0), Some(1500.0));
        assert_eq!(g.removeable_at([5.0, 5.0]), Some(0));
        g.cash = 1000.0;
        assert!(!g.sell_removeable(0), "not enough cash");
        g.cash = 2000.0;
        assert!(g.sell_removeable(0));
        assert_eq!(g.cash, 500.0);
        assert!(!g.areas.iter().any(|a| a.id == 10 || a.id == 11), "its area off, and the event ran");
        assert!(!g.sell_removeable(0), "inactive after the sale");
    }

    /// Tricky Tracks: the sender bought starts, the others go on cooldown at once and it does once the train has gone; all are ready
    /// again after the cooldown (TrickyTracksTrainController.SendTrain, DeActivate, RefreshCooldowns).
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn trains_show_who_is_on_cooldown() {
        use super::super::map_gizmos::{GizmoBehavior, GizmoDef};
        let look = |i: i32, x: &str| vec![Action::Anim { id: 9, path: format!("S{i}"), trigger: x.into(), post: String::new() }];
        let sender = |i: i32| GizmoDef { id: i as i64, behaviors: vec![GizmoBehavior::TrainSender { index: i, track: vec![[0.0; 3], [9.0, 0.0, 0.0]] }],
            on: look(i, "Send"), off: look(i, "Cooldown"), ready: look(i, "Reset"), ..Default::default() };
        let control = GizmoDef { id: 9, behaviors: vec![GizmoBehavior::TrainController { proj: "none".into(), delay: 1.0, wait: 3.0, cooldown: 60.0, cost: 2500, cost_increase: 2500 }], ..Default::default() };
        let mut g = game_with(LogicDef { gizmos: vec![sender(1), control, sender(2)], ..Default::default() }, vec![]);
        g.logic.gizmos = vec![vec![Default::default()]; 3];
        g.cash = 1e6;
        g.round_clock = 100;
        assert!(g.buy_gizmo(2));
        let news = |g: &mut Game| std::mem::take(&mut g.logic.anims).into_iter().map(|a| a.0 + a.1.as_str()).collect::<Vec<_>>();
        assert_eq!(news(&mut g), ["S2Send", "S1Cooldown"]);
        for (at, want) in [(340, vec![]), (341, vec!["S2Cooldown"]), (3700, vec![]), (3701, vec!["S1Reset", "S2Reset"]), (3800, vec![])] {
            g.round_clock = at;
            g.trains_process();
            assert_eq!(news(&mut g), want, "at {at}");
        }
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn workshop_gizmo_cost_and_duration() {
        use super::super::map_gizmos::{GizmoBehavior, GizmoDef};
        let look = |x: &str| Action::Anim { id: 9, path: "Motor".into(), trigger: x.into(), post: String::new() };
        let motor = GizmoDef { id: 1, name: "ReverseMotor".into(), area: 0, behaviors: vec![GizmoBehavior::ReverseMotor { duration: 0.5, first: 0, round_cost: 50, tier: 10, per_use: 50, speed: 1.0 }], on: vec![look("On")], off: vec![look("Off")], ..Default::default() };
        let mut g = game_with(LogicDef { gizmos: vec![motor], ..Default::default() }, vec![]);
        g.logic.gizmos = vec![vec![Default::default()]];
        g.map_speed = 1.5;
        g.cash = 1000.0;
        g.round = 25;
        assert_eq!(g.gizmo_cost(0), 0, "firstUseCost");
        assert!(g.buy_gizmo(0));
        assert_eq!(g.map_speed, 1.0);
        assert!(!g.gizmo_interactable(0) && !g.buy_gizmo(0), "not while active");
        // (25 / 10 + 1) x 50 + 50 x 1
        assert_eq!(g.gizmo_cost(0), 200);
        let until = g.logic.gizmos[0][0].until;
        g.round_clock = until - 1;
        g.gizmos_process();
        assert_eq!(g.map_speed, 1.0);
        g.round_clock = until;
        g.gizmos_process();
        assert_eq!(g.map_speed, 1.5, "speed back once the duration is over");
        assert_eq!(g.logic.anims.iter().map(|a| a.1.as_str()).collect::<Vec<_>>(), ["On", "Off"], "MapGizmo.OnActivate, OnDeactivate");
        assert!(g.buy_gizmo(0));
        assert_eq!(g.cash, 800.0);
    }

    #[test]
    fn gated_click_opens_with_click_active() {
        let ready = EventDef { id: 1, once: true, all: false, active: true, triggers: vec![Trigger::Click { name: "Debris1".into(), cd: 0 }], actions: vec![Action::ClickActive { name: "DoorClick".into(), active: true }] };
        let door = EventDef { id: 2, once: true, all: false, active: true, triggers: vec![Trigger::Click { name: "DoorClick".into(), cd: 0 }], actions: vec![Action::Area { ids: vec![10], create: false }] };
        let mut g = game_with(LogicDef { removeables: vec![], events: vec![ready, door], target_zones: vec![], ship_capture: None, regens: vec![], platforms: vec![], clicks: vec![], gizmos: vec![], tower_freeze: None, ..Default::default() }, vec![area(10, 1.0)]);
        g.logic.clicks_off = vec!["DoorClick".into()];
        assert!(!g.map_click("DoorClick"), "inactive at the start");
        assert!(g.areas.iter().any(|a| a.id == 10));
        assert!(g.map_click("Debris1"));
        assert!(g.map_click("DoorClick"));
        assert!(!g.areas.iter().any(|a| a.id == 10));
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn click_cooldown_and_cooldown_event_restart() {
        // Dark Dungeons' fire trap: a 60 s click cooldown; Scrapyard's crusher: a cooldown event
        // turned on by the click counts its 60 s from then (SimTimeElapsedTrigger.Init).
        let click = EventDef { id: 1, once: false, all: false, active: true, triggers: vec![Trigger::Click { name: "Fire Left".into(), cd: 3600 }], actions: vec![Action::Event { id: 2, active: true }] };
        let cool = EventDef { id: 2, once: false, all: false, active: false, triggers: vec![Trigger::SimTime { frames: 3600, round_time: true }], actions: vec![Action::AreaActive { id: 10, active: false }, Action::Event { id: 2, active: false }] };
        let mut g = game_with(LogicDef { removeables: vec![], events: vec![click, cool], target_zones: vec![], ship_capture: None, regens: vec![], platforms: vec![], clicks: vec![], gizmos: vec![], tower_freeze: None, ..Default::default() }, vec![area(10, 1.0)]);
        g.round_clock = 300;
        assert!(g.map_click("Fire_Left"), "first click, any time");
        g.round_clock = 1000;
        assert!(!g.map_click("Fire Left"), "cooling down");
        g.logic_sim_time(4000, 3800);
        assert!(g.areas.iter().any(|a| a.id == 10), "the cooldown event counts from its start, 300");
        g.logic_sim_time(4100, 3900);
        assert!(!g.areas.iter().any(|a| a.id == 10));
        g.round_clock = 3900;
        assert!(g.map_click("Fire Left"));
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_tower_on_the_platform_cuts_a_cooldown() {
        // Lotus Island: a 5-x-x Super Monkey on the platform takes 60 s off the trees' cooldowns.
        let d = super::tests_support::game().tower_defs.iter().position(|x| x.0 == "DartMonkey").unwrap();
        for (inside, tier, cut) in [(true, 3, true), (true, 2, false), (false, 3, false)] {
            let stand = EventDef { id: 1, once: true, all: false, active: true,
                triggers: vec![Trigger::TowerInArea { area: 10, tower: "DartMonkey".into(), tiers: vec![3, 0, 0], mutators: vec![] }],
                actions: vec![Action::CutTime { event: 2, frames: 3600 }] };
            let cool = EventDef { id: 2, once: false, all: false, active: true, triggers: vec![Trigger::SimTime { frames: 7200, round_time: true }], actions: vec![] };
            // (Placed on the test map as it is; then these events are its map's.)
            let mut g = super::tests_support::game();
            let t = super::tests_support::place_near(&mut g, d, 300.0);
            g.logic = game_with(LogicDef { events: vec![stand, cool], ..Default::default() }, vec![]).logic;
            let p = g.towers[t].pos;
            let q = if inside { p } else { [p[0] + 100.0, p[1]] };
            let square = vec![[q[0] - 5.0, q[1] - 5.0], [q[0] + 5.0, q[1] - 5.0], [q[0] + 5.0, q[1] + 5.0], [q[0] - 5.0, q[1] + 5.0]];
            g.logic.pool = vec![Area { points: square, ..area(10, 0.0) }].into();
            g.towers[t].tiers = [tier, 0, 0];
            g.round_clock = 1000;
            g.logic_tower_placed(t);
            assert_eq!(!g.logic.time_cut.is_empty(), cut, "inside {inside}, tier {tier}");
            // 6200 frames to go is more than the new 3600: they count from now.
            assert_eq!(g.logic.sim_start.iter().any(|s| s.0 == (1, 0) && s.1.1 == 1000), cut);
        }
    }

    #[test]
    fn repeating_after_round_and_primes() {
        assert!(LogicState::after_round(5, 2, 1, false));
        assert!(!LogicState::after_round(4, 2, 3, false));
        assert!(LogicState::after_round(5, 2, 3, false));
        assert!(!LogicState::after_round(1, 2, 0, false));
        assert!(LogicState::after_round(7, 100, 0, true));
        assert!(!LogicState::after_round(9, 100, 0, true));
    }
}
