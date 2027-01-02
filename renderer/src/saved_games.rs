//! BTD6-style saved games: a snapshot of the match as a won round ended, rebuilt on Continue
//! (docs/dev/research/saved-games.md).
//!
//! VERIFIED-DECOMP (BTD6 58.2 build):
//! - Trigger: InGame.RoundEnd @0x180dddb60 calls InGame.CreateMapSave @0x180dcd270 after a round
//!   ends with the match not lost (returns early on matchLost / health <= 0), except the round that
//!   wins the match (matchWon, round index 99). InGame.OnVictory @0x180a81730, InGame.Lose
//!   @0x180a801f0 and InGame.Restart @0x180abf410 remove the map's save.
//! - Content: MapSaveLoader.CreateMapSaveData @0x1807b1170 -> MapSaveDataModel (round, health,
//!   shield, extraShield, players' cash, loans, freeplayRoundSeed, mapName, mapDifficulty,
//!   modeName, placedTowers, bloons, placedProjectiles, mutators, gizmos, ...). Each tower:
//!   Tower.GetSaveData @0x180d0bed0 -> TowerSaveDataModel (position, rotation, baseId, path tiers,
//!   targetType, worth, damageDealt, cashEarned, pops, livesGained, createdOnRound,
//!   heroXpInCurrentLevel, flags) plus each behaviour's metaData; an ability's
//!   Ability.GetSaveMetaData @0x181125f50 keeps cooldownTimeRemaining, currentAdditionalCharges
//!   and frameAdded under its model name.
//! - Load: MapSaveLoader.LoadMapSaveData @0x1807b46a0: Spawner.SetRound, Simulation.SetHealth,
//!   SetShieldIgnoreMax, SetCash, TowerManager.CreateTower for each saved tower then
//!   Tower.SetSaveData @0x180d14270 (uniqueId, damageDealt, cashEarned, worth, pops, livesGained,
//!   SetTargetType, ...) and Ability.SetSaveMetaData @0x181127d80 (cooldownTimeRemaining), then
//!   loans and mutators. The match then waits for the player to start the next round.
//!
//! Account Monkey XP is not match state (drained into the profile at each round end) and is not
//! saved; a hero's in-match XP is (heroXpInCurrentLevel).
use crate::game::Game;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The save file's format. Each change gets the next number and a step in `upgrade`, so a save
/// written by any older RustTD6 still loads (converted on load, never refused for its version).
/// 1: the first saves (the fingerprint mixed the build's version in with the game data).
/// 2: `version` names the build that wrote it; the fingerprint covers the game data and Monkey
///    Knowledge only, so a new RustTD6 version keeps the saves of the one before.
pub const FORMAT: u32 = 3;

/// What `open` says about a save file that is there but can't be used.
#[derive(Debug, PartialEq)]
pub enum Unreadable {
    /// Not a save at all: empty, cut short by a crash, not JSON, or missing what a save needs.
    Damaged(String),
    /// Written by a newer RustTD6 whose format this build doesn't know.
    Newer(u32),
}
impl std::fmt::Display for Unreadable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unreadable::Damaged(why) => write!(f, "damaged ({why})"),
            Unreadable::Newer(format) => write!(f, "format {format}, from a newer RustTD6 (this one reads up to {FORMAT})"),
        }
    }
}

/// The message for a save that `open` couldn't read (the popup offers a new game in its place).
/// The unreadable save popup's body: the message, then what Start Fresh does.
pub fn unreadable_body() -> String {
    use crate::lang::ours;
    format!("{}\n\n{} {}", ours("This save couldn't be loaded (it may be from a different version or damaged)."),
        ours("Start fresh?"), ours("The old file is kept beside your saves as a .damaged.json copy."))
}

/// The single-player Custom match's one save slot: its own file, apart from the per-map saves.
pub const CUSTOM_KEY: &str = "_custom_match";

/// The community challenge played last: BTD6 keeps one such save too, whichever challenge it is (DailyChallengeExtensions.GetMapSaveId
/// @0x1813f8ff0: "UPDC" for a player's challenge; InGame.get_CanUseSaveFile @0x180de5d90 allows it).
pub const CHALLENGE_KEY: &str = "_community_challenge";

/// A Custom match's whole setup (the rules editor's: rules, map or custom map, mods), kept in its
/// save so Continue reapplies all of it, whatever the player's own mods are now.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CustomSetup {
    pub rules: rrbtd6_coop::Challenge,
    /// game.json's mode name the match runs in.
    pub mode: String,
    /// The map's directory key (a custom map's `custommap:<code>` key).
    pub map: String,
    /// The mods added to the match (their ids, as the editor lists them).
    pub mods: Vec<String>,
    /// A boss event's game: its boss. Its save is the family's slot (`boss_key`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<rrbtd6_coop::ChallengeBoss>,
    /// A community challenge: its code. Its save is the one slot they share (`CHALLENGE_KEY`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community: Option<String>,
}
impl CustomSetup {
    /// The player's own Custom match: not a boss event, nor a community challenge.
    pub fn is_own(&self) -> bool { self.event.is_none() && self.community.is_none() }
    pub fn key(&self) -> String {
        if self.community.is_some() { return CHALLENGE_KEY.into(); }
        self.event.as_ref().map_or_else(|| CUSTOM_KEY.to_owned(), |b| boss_key(&b.family))
    }
}

/// A boss event's save slot: one per boss, Normal and Elite together (BossEventScreen.GetChallengeSave
/// @0x180d1e580: DailyChallengeExtensions.GetMapSaveId of the boss type).
pub fn boss_key(family: &str) -> String {
    format!("_boss_{}", family.to_ascii_lowercase())
}

/// TowerSaveDataModel's fields RustTD6 models.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TowerSave {
    /// uniqueId.
    pub id: u64,
    /// baseId (the tower's id in the shop).
    pub kind: String,
    pub position: [f32; 2],
    /// pathOneTier / pathTwoTier / pathThreeTier (a hero's level in the first).
    pub tiers: [u8; 3],
    /// targetType (TARGETS code, coop_game).
    pub target: u8,
    /// worth.
    pub worth: f64,
    /// damageDealt, cashEarned, pops, livesGained.
    pub damage: u64,
    pub cash_earned: f64,
    pub pops: u64,
    /// Its named monkey's counters so far (the game's saved analytics).
    #[serde(default)]
    pub counts: crate::game::TowerCounts,
    pub lives_gained: f64,
    /// heroXpInCurrentLevel.
    pub hero_xp: f32,
    /// Each ability's cooldownTimeRemaining (metaData under its name).
    pub cooldowns: Vec<(String, f32)>,
    /// Behaviour metaData RustTD6 models: Bank's cash, TargetSelectedPoint's point, TargetCamo,
    /// TargetLeftHand/RightHand (hand and the second target), SubmergedTarget, ToggleFocusStance.
    #[serde(default)]
    pub bank: f32,
    #[serde(default)]
    pub point: Option<[f32; 2]>,
    #[serde(default)]
    pub camo_prio: bool,
    /// DamageUpPerAbilityActivate's activations (its own metaData).
    #[serde(default)]
    pub damage_uses: u32,
    /// (TargetDesperado's second flag; saves from before it have it off.)
    #[serde(default)]
    pub marked_prio: bool,
    #[serde(default)]
    pub left_hand: bool,
    /// P-SAVESTAND: what it stands on (the ship or Power whose deck, its height, which deck) and its own height; none in older
    /// saves, where the spot decides.
    #[serde(default)]
    pub stand: Option<(Option<(u64, f32, usize)>, Option<f32>)>,
    #[serde(default)]
    pub left_target: u8,
    #[serde(default)]
    pub submerged: bool,
    #[serde(default)]
    pub focus: bool,
    /// SwapProjectile's isProjectileBActive (Rosalia).
    #[serde(default)]
    pub weapon_b: bool,
    /// ToggeableAbilityBehavior's toggled, flipped (Sniper 0-4-0+: Ammo Swap on).
    #[serde(default)]
    pub ability_swap: bool,
    /// RosaliaMovement's metaData: where she is, pursuit, a jump under way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rosalia: Option<crate::game::RosaliaSave>,
    /// MutatorSaveDataModel (towerId, framesLeft): the tower's timed mutators (id, kind, value,
    /// frames left); their effects are read from this list, so restoring it restores them.
    #[serde(default)]
    pub mutators: Vec<(String, String, f32, i64)>,
    /// PatrolPointsSetting (the two points, set), HoverMovement's deploy point (Bloonscrapper),
    /// BananaFarmerRegrowBananas' linked farm, TechBotTriggerToggle, TechBotLink's spawn point.
    #[serde(default)]
    pub patrol: Option<[[f32; 2]; 2]>,
    /// EmergencyUnlockPointX / Y: the point a Dartling goes back to when Emergency Unlock is switched off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlocked_from: Option<[f32; 2]>,
    #[serde(default)]
    pub hover_deploy: Option<[f32; 2]>,
    #[serde(default)]
    pub regrow_link: Option<u64>,
    #[serde(default)]
    pub tech_manual: bool,
    #[serde(default)]
    pub tech_spawn: Option<[f32; 2]>,
    /// A Tech Bot's linked towers and its Ambush Tech spot (P-SAVETECHLINKS).
    #[serde(default)]
    pub tech_links: Vec<u64>,
    #[serde(default)]
    pub tech_ambush: Option<[f32; 2]>,
    /// rotation (Tower.SetSaveData puts it back: @0x180d14270, TowerSaveDataModel+0x5c): the
    /// game-frame rotation emissions start from, and the body's aim.
    #[serde(default)]
    pub rotation: Option<f32>,
    /// RotateToPointer's metaData where each gun turns by itself (Dartling 0-0-4 / 0-0-5).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gun_rots: Vec<f32>,
    #[serde(default)]
    pub aim: f32,
    /// HoverMovement's save metaData (P-SAVEHOVER): the hover's position, rotation, currentSpeed,
    /// currentChargeCooldown.
    #[serde(default)]
    pub hover: Option<([f32; 2], f32, f32, i32)>,
    /// isParagon: the degree and what its abilities have running (`Game::paragon_save`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paragon: Option<crate::game::paragon_abilities::ParagonSave>,
    /// Geraldo items on it: (item, rounds left).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<(usize, u32)>,
    /// Ultraboost's permanent stacks: (count, rate, Village range per stack), and its icon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ultra: Option<(u32, f32, f32)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ultra_icon: Option<(String, String, i32)>,
    /// Monkeyopolis, once it has taken in the farms: (cash per crate, frame it took them).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mopolis: Option<(f32, u64)>,
    /// MonkeyTemple's metadata: the sacrifice groups a Sun Temple / True Sun God earned.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub temple: Vec<crate::game::TempleSave>,
    /// Its sacrifices each worth more than 50,000 (a Sun Temple); "DarkTemple", or Adora's isDark; Adora's isTransformed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub temple_max: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vengeful: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sun_god: bool,
    /// P-SAVEPOWER: what a Power tower's own behaviours keep (`Game::power_save`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power: Option<crate::game::PowerSave>,
    /// TowerSaveDataModel's area it was placed on (Tower.areaPlacedOn; none: no area, or a save from before).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<i64>,
    /// What its other behaviours keep (`Game::behaviour_save`); none: nothing of theirs, or a save from before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub behaviours: Option<crate::game::BehaviourSave>,
}

/// A sub-tower (TowerSaveDataModel with parentTowerId: MapSaveLoader.LoadMapSaveData @0x1807b46a0
/// makes it again under its parent): Engineer sentries, Beast Handler pets, Phoenix. Its model is
/// found again in the parent's tier by name and baseId.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SubSave {
    pub id: u64,
    pub parent: u64,
    pub name: String,
    pub base: String,
    pub pet: bool,
    pub position: [f32; 2],
    pub rotation: Option<f32>,
    /// Tower.Rotation, which its shots' angles start from (an Engineer sentry keeps its throw's). P-SAVESUBBASE.
    #[serde(default)]
    pub base_rot: f32,
    /// The rotation its projectile made it with (Tower.sub_base): its shots' angles go through it. P-SAVESUBBASE.
    #[serde(default)]
    pub sub_base: Option<f32>,
    pub aim: f32,
    pub target: u8,
    pub damage: u64,
    pub cash_earned: f64,
    pub pops: u64,
    pub cooldowns: Vec<(String, f32)>,
    /// SubTower's state: frames left, age, rounds left, path index, height, birth round time
    /// (createdAtRoundTime), orbit, merge power, flying back.
    /// (Infinite for one that stays: JSON has no infinity, serde_json writes null.)
    #[serde(deserialize_with = "null_is_forever")]
    pub frames_left: f32,
    pub age: f32,
    pub rounds_left: u32,
    pub path_index: Option<usize>,
    pub z: f32,
    pub born: i64,
    pub orbit_turns: u32,
    pub orbit_dir: [f32; 2],
    pub power: i32,
    pub back: bool,
    #[serde(default)]
    pub remodeled: bool,
    #[serde(default)]
    pub path_remodeled: Option<bool>,
    /// The tower that made it, where that isn't its parent (a Paragon sentry's own sentries: they go with it). P-SAVESUBNESTED.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maker: Option<u64>,
    /// The kind of its maker, which may be sold, and the level of Geraldo's item it is of. P-SAVESUBANY.
    #[serde(default)]
    pub of: String,
    #[serde(default)]
    pub item_level: Option<u32>,
    /// TowerSaveDataModel's area it was placed on (Tower.areaPlacedOn; none: no area, or a save from before).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub area: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub behaviours: Option<crate::game::BehaviourSave>,
}

/// BloonSaveDataModel's fields RustTD6 models (Bloon.SetSaveData): modelId, hp, pathId,
/// distanceTraveled; the camo / regrow state.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BloonSave {
    pub model: String,
    pub path: u8,
    /// BloonSaveDataModel.pathId (P-SAVEPATHID): which path `path` was; none in a save from before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path_id: Option<i64>,
    pub dist: f32,
    pub hp: i32,
    pub decamo: bool,
    pub camo_mut: bool,
    pub grow_t: u32,
    pub grow_ceiling: u32,
    /// spawnRound (none: a save from before).
    #[serde(default)]
    pub spawn_round: Option<u32>,
}

/// MapSaveDataModel's fields RustTD6 models, with what must match to rebuild the match.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Save {
    pub format: u32,
    /// The RustTD6 version that wrote it (empty: a format 1 save, from before versions were kept).
    #[serde(default)]
    pub version: String,
    /// Of the Monkey Knowledge it was made with (`fingerprint`): read by RustTD6 versions before `knowledge` only.
    pub fingerprint: String,
    /// MapSaveDataModel.activeKnowledge: the Monkey Knowledge the match is played with, whatever the profile's is
    /// now. None (saves before 2026-12-28): the profile's, as the game does for a save without it.
    #[serde(default)]
    pub knowledge: Option<Vec<String>>,
    /// Map directory key (mapName), the game.json mode, and BTD6's mapDifficulty / modeName.
    pub map: String,
    pub mode: String,
    pub map_difficulty: String,
    pub mode_name: String,
    pub hero: Option<String>,
    /// The mod setup as saved (MapSaveDataModel.mods): the enabled mods (empty: no mods) and the
    /// mods' settings.
    #[serde(default)]
    pub mods: ModSetup,
    /// The mods each stretch of the match was played with: (first round, setup), a new entry when
    /// a Continue switched them.
    #[serde(default)]
    pub mod_history: Vec<(usize, ModSetup)>,
    /// A Custom match's setup (its save is `CUSTOM_KEY`'s); none: a map's own save.
    #[serde(default)]
    pub custom: Option<CustomSetup>,
    /// round: the next round to play.
    pub round: usize,
    pub health: f64,
    pub shield: f32,
    #[serde(default)]
    pub extra_shield: f32,
    pub cash: f64,
    /// loans (the IMF Loan's debt).
    pub debt: f64,
    /// Each loan with its tower and rate (older saves: only `debt`).
    #[serde(default)]
    pub loans: Vec<rrbtd6_coop::economy::Loan>,
    pub freeplay: bool,
    pub freeplay_seed: i32,
    pub towers: Vec<TowerSave>,
    /// The map's sold removeables (activeRemoveablesByName: the ones left), by index.
    #[serde(default)]
    pub removeables_sold: Vec<usize>,
    /// Those being removed over some rounds (RoundRemoveable's save data), with the rounds left.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removeables_removing: Vec<(usize, i32)>,
    /// The map's events, triggers and machines (P-SAVEMAP; none: a save from before, or a map without any).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_state: Option<crate::game::map_logic::MapSave>,
    /// The bloons on screen (rounds sent early), in order.
    #[serde(default)]
    pub bloons: Vec<BloonSave>,
    /// Sub-towers, in creation order (P-SAVESUBS).
    #[serde(default)]
    pub subs: Vec<SubSave>,
    /// syncedObjectId: the next object id (P-SAVESYNCID; save_hero_mid: the game's bloons after
    /// Continue take ids from the saved 1056 on, in its path list order).
    #[serde(default)]
    pub next_id: u64,
    /// CorvusManager.GetSaveMetaData, for each Corvus (P-CORVUSSPELLS).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub corvus: Vec<crate::game::corvus::CorvusSave>,
    /// Geraldo's shop: each item's stock (GeraldoShopInventory's saved geraldoShopItems).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub geraldo: Vec<crate::game::ShopSave>,
    /// The projectiles the game keeps (P-SAVEPROJ), in order; none: a save from before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projectiles: Option<Vec<crate::game::ProjSave>>,
    /// The towers with a 5-x-x Alchemist's Permanent Brew (P-SAVEPERMABREW).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub perma_brews: Vec<u64>,
    /// A squads mod's: each squad's members and where they stand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub squads: Option<crate::game::squads::SquadsSave>,
    /// timeStep, roundTimeStep: Simulation.time and roundTime (P-SAVECLOCK; 0: a save from before).
    #[serde(default)]
    pub time: u64,
    #[serde(default)]
    pub round_time: i64,
    /// The boss game's state (P-BOSSSAVE); none: no boss game, or a save from before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boss: Option<crate::game::BossSave>,
    /// Simulation.cashSpent and the tiers used (0: a save from before).
    #[serde(default)]
    pub cash_spent: f64,
    #[serde(default)]
    pub tiers_used: u32,
    /// The match's own state (`Game::match_save`); none: a save from before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<crate::game::MatchSave>,
}

/// What a single-player match's saves carry besides the game (main.rs builds it as the match
/// starts).
#[derive(Clone, Debug, PartialEq)]
pub struct Meta {
    pub map: String,
    pub mode: String,
    pub hero: Option<String>,
    pub fingerprint: String,
    /// The items this match is played with, sorted.
    pub knowledge: Vec<String>,
    pub mods: ModSetup,
    pub mod_history: Vec<(usize, ModSetup)>,
    /// A Custom match or a boss event's game: its setup, saved in its own slot.
    pub custom: Option<CustomSetup>,
}
impl Meta {
    /// The match's save slot.
    pub fn key(&self) -> String {
        self.custom.as_ref().map_or_else(|| self.map.clone(), CustomSetup::key)
    }
}

/// settings.json's mod keys: "mods" (enabled ids, in order), "mod_settings". (A save from before
/// the RustTD6 Utility mod was removed also has its switches and maybe its ID: both are dropped as
/// it loads.)
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ModSetup {
    #[serde(deserialize_with = "without_old_utility")]
    pub mods: Vec<String>,
    #[serde(default, rename = "switches", skip_serializing, deserialize_with = "ignored")]
    _old_switches: (),
    #[serde(default)]
    pub settings: serde_json::Value,
    /// Name (and the Content Browser's code) of each mod, for the player: only the save's own copy has them.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub about: std::collections::BTreeMap<String, ModAbout>,
    /// The same ids in the order they apply (the Mod Manager's list); empty in a save from before this and with one mod.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<String>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ModAbout {
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub code: String,
}
fn ignored<'de, D: serde::Deserializer<'de>>(d: D) -> Result<(), D::Error> {
    serde::de::IgnoredAny::deserialize(d).map(|_| ())
}
/// `SubSave::frames_left` of a sub-tower that stays (Dark Phoenix, Spectre, a Beast Handler's beasts).
fn null_is_forever<'de, D: serde::Deserializer<'de>>(d: D) -> Result<f32, D::Error> {
    Ok(Option::<f32>::deserialize(d)?.unwrap_or(f32::INFINITY))
}
fn without_old_utility<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    let mut mods = Vec::<String>::deserialize(d)?;
    mods.retain(|m| m != crate::modding::OLD_UTILITY_ID);
    Ok(mods)
}
impl ModSetup {
    pub fn of(settings: &serde_json::Value) -> Self {
        Self {
            mods: settings["mods"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect(),
            settings: settings["mod_settings"].clone(),
            ..Default::default()
        }
    }
    /// With what the installed mods are called, for a save.
    pub fn described(mut self, root: &Path, custom: Option<&CustomSetup>) -> Self {
        let dir = crate::modding::directory(root);
        self.about = crate::modding::Catalog::scan(&dir).entries.iter().filter_map(|e| e.manifest.as_ref().ok()).filter(|m| self.mods.contains(&m.id) || custom.is_some_and(|c| c.mods.contains(&m.id)))
            .map(|m| (m.id.clone(), ModAbout { name: m.name.clone(), code: crate::community_mods::code_of(&dir.join(&m.id)).unwrap_or_default() })).collect();
        self
    }
    /// A mod's name, its id when the save doesn't know it.
    fn name<'a>(&'a self, id: &'a str) -> &'a str {
        self.about.get(id).map(|a| a.name.as_str()).filter(|n| !n.is_empty()).unwrap_or(id)
    }
    /// SaveNeedsMissingModsX for a Custom match or boss whose own mods aren't all installed: it doesn't continue without them
    /// (RuntimeModService's blocked run). `text`: the game's text for a key.
    pub fn missing_body(&self, root: &Path, mods: &[String], text: impl Fn(&str) -> Option<String>) -> Option<String> {
        let dir = crate::modding::directory(root);
        let gone: Vec<String> = mods.iter().filter(|m| !dir.join(m).join("mod.json").is_file()).map(|m| match self.about.get(m).filter(|a| !a.code.is_empty()) {
            Some(a) => format!("{} ({})", self.name(m), a.code),
            None => self.name(m).to_owned(),
        }).collect();
        let t = text("SaveNeedsMissingModsX").unwrap_or_else(|| "This save needs mods that are not installed:\n{0}\n\nInstall them, then continue the game.".into());
        (!gone.is_empty()).then(|| t.replace("<b>", "").replace("</b>", "").replace("\\n", "\n").replace("{0}", &gone.join("\n")))
    }
    /// The setup a match started now plays with, its order too.
    pub fn now(root: &std::path::Path) -> Self {
        let mut s = Self::of(&crate::read_settings(root));
        if s.mods.len() > 1 {
            s.order = crate::modding::enabled_order(root);
        }
        s
    }
    /// The same setup (a missing or empty object counts as none).
    pub fn same(&self, o: &Self) -> bool {
        let empty = |v: &serde_json::Value| v.is_null() || v.as_object().is_some_and(|m| m.is_empty()) || v.as_array().is_some_and(|a| a.is_empty());
        let eq = |a: &serde_json::Value, b: &serde_json::Value| a == b || (empty(a) && empty(b));
        let order = self.order.is_empty() || o.order.is_empty() || self.order == o.order;
        self.mods == o.mods && order && eq(&self.settings, &o.settings)
    }
}

/// Continue with a save whose mod setup isn't the current one: the player picks (main.rs).
#[derive(Clone, Debug, PartialEq)]
pub enum ModChoice {
    Same,
    Differ {
        /// The save's mods that aren't installed.
        missing: Vec<String>,
        /// Whether the save's setup can be used: everything installed, or the missing ones in the
        /// mod catalogue (downloaded first).
        saved_available: bool,
    },
}
pub fn mod_choice(save: &ModSetup, current: &ModSetup, installed: &[String], in_catalogue: &[String]) -> ModChoice {
    if save.same(current) {
        return ModChoice::Same;
    }
    let missing: Vec<String> = save.mods.iter().filter(|m| !installed.contains(m)).cloned().collect();
    let saved_available = missing.iter().all(|m| in_catalogue.contains(m));
    ModChoice::Differ { missing, saved_available }
}
/// The popup's text (CommonPopup body).
pub fn mod_choice_body(save: &ModSetup, choice: &ModChoice) -> String {
    use crate::lang::{ours, ours_fmt};
    let list = if save.mods.is_empty() { ours("No mods") } else { save.mods.iter().map(|m| save.name(m)).collect::<Vec<_>>().join("\n") };
    let mut body = ours_fmt("This game was created with these mods:\n{0}", &[&list]);
    if let ModChoice::Differ { missing, saved_available } = choice
        && !missing.is_empty() {
            // (A mod of the Content Browser's own list isn't in the catalogue, but its code adds it.)
            let coded = |m: &&String| !*saved_available && save.about.get(*m).is_some_and(|a| !a.code.is_empty());
            let by_code = missing.iter().filter(coded).map(|m| format!("{} ({})", save.name(m), save.about[m].code)).collect::<Vec<_>>().join(", ");
            let names = missing.iter().filter(|m| !coded(m)).map(|m| save.name(m)).collect::<Vec<_>>().join(", ");
            if !names.is_empty() {
                body += "\n\n";
                body += &if *saved_available {
                    ours_fmt("Not installed, will be downloaded: {0}", &[&names])
                } else {
                    ours_fmt("Not installed and not in the mod catalogue: {0}", &[&names])
                };
            }
            if !by_code.is_empty() {
                body += "\n\n";
                body += &ours_fmt("Not installed. Add them with their codes in the Content Browser: {0}", &[&by_code]);
            }
        }
    format!("{body}\n\n{}", ours("The save's mods are used for this match only. Loading a save with a different mod setup can break the game."))
}

/// The map loaded for the match is game.json's stand-in (its own file didn't load).
static MAP_BROKEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn set_map_broken(broken: bool) {
    MAP_BROKEN.store(broken, std::sync::atomic::Ordering::Relaxed);
}

/// The match's last map save, kept in memory past the defeat that removes the file (InGame.mapSaveFile,
/// GetLastRoundMapSaveData 58.2 @0x180dd29e0): what Retry Last Round goes back to, by its slot, and whether that was
/// asked about in this match (InGameData +0x110: only the first retry asks).
static LAST_ROUND: std::sync::Mutex<Option<(String, Box<Save>, bool)>> = std::sync::Mutex::new(None);
fn last_round_slot() -> std::sync::MutexGuard<'static, Option<(String, Box<Save>, bool)>> {
    LAST_ROUND.lock().unwrap_or_else(|e| e.into_inner())
}
/// A match starts: over again (None) or from a save.
pub fn start_last_round(key: &str, save: Option<&Save>) {
    *last_round_slot() = save.map(|s| (key.to_owned(), Box::new(s.clone()), false));
}
fn keep_last_round(key: &str, save: &Save) {
    let mut l = last_round_slot();
    let asked = l.as_ref().is_some_and(|x| x.0 == key && x.2);
    *l = Some((key.to_owned(), Box::new(save.clone()), asked));
}
fn past_last_round(chimps: bool, round: usize, end_round: usize) -> bool {
    chimps && round >= end_round
}
/// Retry Last Round confirmed: the save to go back to; it doesn't ask again in this match.
pub fn retry_last_round(key: &str) -> Option<Save> {
    let mut l = last_round_slot();
    let l = l.as_mut().filter(|x| x.0 == key)?;
    l.2 = true;
    Some((*l.1).clone())
}
/// DefeatScreen.Open (VERIFIED-DECOMP 58.2 @0x180b81060): Retry Last Round shows for a defeat past CHIMPS's last round
/// (endRound - 1 < finalRound, the round's index; quests aside). None: it doesn't; Some(asks): it does, and whether
/// SummaryScreen.RetryLastRound (@0x180b932b0) asks first.
pub fn can_retry_last_round(chimps: bool, round: usize, end_round: usize) -> Option<bool> {
    if !past_last_round(chimps, round, end_round) {
        return None;
    }
    last_round_slot().as_ref().map(|l| !l.2)
}

/// After each step of a saved match (sim_thread::run_steps): InGame.RoundEnd's CreateMapSave as a
/// round is won; InGame.Lose / OnVictory's RemoveCurrentMapSave as the match is lost or won.
pub fn after_step(root: &Path, meta: &Meta, g: &Game, round_before: usize, over_before: bool) {
    let key = &meta.key();
    // (A match on stand-in map data never replaces the save made on the real map.)
    if g.round != round_before && saves_now_as(g, meta.custom.is_some()) && !MAP_BROKEN.load(std::sync::atomic::Ordering::Relaxed) {
        let mut s = snapshot(g, &meta.map, &meta.mode, meta.hero.as_deref(), &meta.fingerprint);
        s.knowledge = Some(meta.knowledge.clone());
        s.mods = meta.mods.clone();
        s.mod_history = meta.mod_history.clone();
        s.custom = meta.custom.clone();
        keep_last_round(key, &s);
        if let Err(e) = write_as(root, key, &s) {
            crate::shader_guard::save_failed(e);
        }
        dump(g, "saved");
    } else if !over_before && ((g.game_over && !g.won) || (g.won && !g.freeplay)) {
        remove(root, key);
    }
}

/// The game.json mode -> (BTD6 difficulty, mode) names (frontend MODE_BUTTONS).
pub fn names(mode: &str) -> (String, String) {
    for (d, buttons) in crate::frontend::MODE_BUTTONS.iter().enumerate() {
        if let Some((id, _)) = buttons.iter().find(|(_, m)| *m == mode) {
            return (["Easy", "Medium", "Hard"][d].to_owned(), (*id).to_owned());
        }
    }
    ("Medium".into(), "Standard".into())
}

/// Whether the real game saves this match as a round ends (RoundEnd's early returns; a sandbox,
/// co-op or challenge match is not given a map save here).
#[allow(dead_code)]
pub fn saves_now(g: &Game) -> bool {
    saves_now_as(g, false)
}
/// `saves_now`, or for a Custom match (RustTD6's own: its rules are a challenge's, yet it saves).
pub fn saves_now_as(g: &Game, custom: bool) -> bool {
    !g.sandbox && !g.game_over && g.lives > 0.0 && !(g.won && !g.freeplay) && g.match_result.is_none() && (custom || g.challenge.is_none())
}

/// P-SAVETEXT: a float a behaviour writes into its metaData: SerializationUtils.Serialize(float)
/// (VERIFIED-DECOMP 58.2 @0x180bed500) is ToString("0.###", invariant): 7 significant digits, then 3
/// decimals, half away from zero. Recordings _save/save_apop_fortified_*, a Mortar's target point and
/// rotation a float step off after the load. RRBTD6_NO_SAVETEXT: as it is.
pub(crate) fn meta_float(x: f32) -> f32 {
    if !x.is_finite() || std::env::var_os("RRBTD6_NO_SAVETEXT").is_some() {
        return x;
    }
    let seven: f64 = format!("{x:.6e}").parse().unwrap_or(x as f64);
    // (Half away on the decimal digits: a hair over what the binary double may be under.)
    let k = (seven.abs() * 1000.0 + 0.5 + 1e-7).floor() / 1000.0;
    format!("{k:.3}").parse::<f32>().map_or(x, |v| v.copysign(x))
}
pub(crate) fn meta_point(p: [f32; 2]) -> [f32; 2] {
    [meta_float(p[0]), meta_float(p[1])]
}

/// Whether the tower itself turns by a RotateToPointer (its rotation is in that behaviour's
/// metaData too, and SetSaveMetaData @0x18110bb20 sets it after the tower's own).
fn turns_by_pointer(g: &Game, t: usize) -> bool {
    g.tier(t).is_some_and(|tr| tr.attacks.iter().any(|a| a.turn_rate.is_some_and(|r| r >= 1e5 || a.turn_tower)))
}

/// The end of a cooldown entry's name that holds currentAdditionalCharges instead (Ability.GetSaveMetaData saves both; an entry only
/// with charges, so a save without them reads as before).
const CHARGES: &str = "#charges";

fn saved_charges(t: &crate::game::Tower) -> impl Iterator<Item = (String, f32)> + '_ {
    t.ability_charges.iter().filter(|(_, n)| **n > 0).map(|(k, n)| (format!("{k}{CHARGES}"), *n as f32))
}

fn load_cooldown(t: &mut crate::game::Tower, name: &str, v: f32) {
    match name.strip_suffix(CHARGES) {
        Some(ability) => t.ability_charges.insert(ability.to_string(), v as i32).map(|_| ()),
        None => t.ability_cd.insert(name.to_string(), v).map(|_| ()),
    };
}

/// MapSaveLoader.CreateMapSaveData: the snapshot as the round ended.
pub fn snapshot(g: &Game, map: &str, mode: &str, hero: Option<&str>, fingerprint: &str) -> Save {
    let (map_difficulty, mode_name) = names(mode);
    let towers = g
        .towers
        .iter()
        .enumerate()
        .filter(|(_, t)| t.sub.is_none())
        .map(|(ti, t)| {
            let mut cooldowns: Vec<(String, f32)> = t.ability_cd.iter().map(|(k, v)| (k.clone(), *v)).chain(saved_charges(t)).collect();
            cooldowns.sort_by(|a, b| a.0.cmp(&b.0));
            TowerSave {
                id: t.id,
                kind: g.tower_defs[t.def].0.clone(),
                position: t.pos,
                tiers: t.tiers,
                target: crate::coop_game::target_code(t.target),
                worth: t.invested,
                damage: t.damage,
                cash_earned: t.cash_earned,
                pops: t.pops,
                counts: crate::game::TowerCounts { credit: 0, ..g.tower_counts.get(&t.id).copied().unwrap_or_default() },
                lives_gained: t.lives_gained,
                hero_xp: t.xp,
                cooldowns,
                bank: meta_float(t.bank),
                point: t.point.map(meta_point),
                camo_prio: t.camo_prio,
                damage_uses: t.damage_uses,
                marked_prio: t.marked_prio,
                left_hand: t.flip,
                stand: Some((t.deck.zip(t.area_on).map(|(d, a)| (d.0, d.1, a.1)), t.z_area)),
                left_target: crate::coop_game::target_code(t.left_target),
                submerged: t.submerged,
                focus: t.focus,
                weapon_b: t.weapon_b,
                ability_swap: t.ability_swap,
                rosalia: g.rosalia_save(ti),
                mutators: g.saved_mutators(t),
                patrol: t.patrol_set.then_some(t.patrol.map(meta_point)),
                // (SetSaveMetaData, VERIFIED-DECOMP 58.2 @0x181162f00: AddSavedTower only with a point.)
                unlocked_from: t.unlocked_from.filter(|p| *p != [0.0; 2]).map(meta_point),
                hover_deploy: t.hover_deploy,
                regrow_link: t.regrow_link,
                tech_manual: t.tech_manual,
                tech_spawn: t.tech_spawn,
                tech_links: g.tech_links.iter().find(|l| l.0 == t.id).map_or(Vec::new(), |l| l.1.clone()),
                tech_ambush: g.tech_links.iter().find(|l| l.0 == t.id).and_then(|l| l.2).map(meta_point),
                rotation: if turns_by_pointer(g, ti) { t.game_rot.map(meta_float) } else { t.game_rot },
                gun_rots: t.aim_rots.iter().map(|r| meta_float(r.0)).collect(),
                aim: t.aim,
                hover: t.hover.as_ref().map(|h| (meta_point(h.pos), meta_float(h.heading), meta_float(h.speed), h.charge_cd)),
                paragon: g.paragon_save(ti),
                items: t.items.clone(),
                ultra: (t.ultra.0 > 0).then_some(t.ultra),
                ultra_icon: t.ultra_icon.clone(),
                mopolis: t.mopolis_cash.filter(|_| t.mopolis_done).map(|c| (c, t.mopolis_at)),
                temple: g.temple_save(ti),
                temple_max: t.temple_max,
                vengeful: t.vengeful,
                sun_god: t.sun_god,
                power: g.power_save(t.id),
                area: g.area_of.get(&t.id).copied(),
                behaviours: g.behaviour_save(ti),
            }
        })
        .collect();
    Save {
        format: FORMAT,
        version: env!("RRBTD6_VERSION").into(),
        fingerprint: fingerprint.into(),
        knowledge: None,
        map: map.into(),
        mode: mode.into(),
        map_difficulty,
        mode_name,
        hero: hero.map(str::to_owned),
        mods: ModSetup::default(),
        mod_history: Vec::new(),
        custom: None,
        round: g.round,
        health: g.lives,
        shield: g.shield,
        extra_shield: g.extra_shield,
        cash: g.cash,
        debt: g.debt,
        loans: g.loans.clone(),
        freeplay: g.freeplay,
        freeplay_seed: g.freeplay_seed,
        towers,
        removeables_sold: g.sold_removeables(),
        removeables_removing: g.removing_removeables(),
        map_state: g.map_save(),
        next_id: g.next_id,
        corvus: g.corvus_save(),
        geraldo: g.geraldo_save(),
        projectiles: std::env::var_os("RRBTD6_NO_SAVEPROJ").is_none().then(|| g.projectiles_save()),
        perma_brews: if std::env::var_os("RRBTD6_NO_SAVEPERMABREW").is_none() { g.perma_brews_save() } else { Vec::new() },
        squads: g.squads_save(),
        time: g.sim_elapsed,
        round_time: g.round_clock,
        cash_spent: g.stats.cash_spent,
        tiers_used: g.stats.tiers_used,
        state: Some(g.match_save()),
        boss: g.boss_save(&g.bloons.iter().filter(|b| !g.diamond_segment(b.id) && g.bloon_name(b.kind).is_some()).map(|b| b.id).collect::<Vec<_>>()).filter(|_| std::env::var_os("RRBTD6_NO_BOSSSAVE").is_none()),
        subs: g
            .towers
            .iter()
            .enumerate()
            .filter_map(|(ti, t)| {
                // (Echo's Spirit is made again by the running spell.)
                let s = t.sub.as_ref().filter(|s| !s.spec.squad && !g.corvus_is_duplicate(t.id) && g.sub_is_saved(t))?;
                let mut cooldowns: Vec<(String, f32)> = t.ability_cd.iter().map(|(k, v)| (k.clone(), *v)).chain(saved_charges(t)).collect();
                cooldowns.sort_by(|a, b| a.0.cmp(&b.0));
                Some(SubSave {
                    id: t.id,
                    parent: s.parent,
                    name: s.spec.name.clone(),
                    base: s.spec.id.clone(),
                    pet: s.pet,
                    position: t.pos,
                    rotation: t.game_rot,
                    base_rot: t.base_rot,
                    sub_base: t.sub_base,
                    aim: t.aim,
                    target: crate::coop_game::target_code(t.target),
                    damage: t.damage,
                    cash_earned: t.cash_earned,
                    pops: t.pops,
                    cooldowns,
                    frames_left: s.frames_left,
                    age: s.age,
                    rounds_left: s.rounds_left,
                    path_index: s.path_index,
                    z: s.z,
                    born: s.born,
                    orbit_turns: s.orbit_turns,
                    orbit_dir: s.orbit_dir,
                    power: s.power,
                    back: s.back,
                    maker: (s.maker != s.parent).then_some(s.maker),
                    remodeled: s.remodeled,
                    path_remodeled: Some(s.path_remodeled),
                    of: g.tower_defs[t.def].0.clone(),
                    item_level: g.item_level_of(&s.spec),
                    area: g.area_of.get(&t.id).copied(),
                    behaviours: g.behaviour_save(ti),
                })
            })
            .collect(),
        // (P-SAVENOBLOONS: only a boss event's.)
        bloons: g
            .saved_bloons()
            .map(|(b, name)| {
                BloonSave { model: name.to_owned(), path: b.path, path_id: g.save_path_id(b.path), dist: b.dist, hp: b.hp, decamo: b.decamo, camo_mut: b.camo_mut, grow_t: b.grow_t, grow_ceiling: b.grow_ceiling, spawn_round: Some(b.spawn_round) }
            })
            .collect(),
    }
}

/// MapSaveLoader.LoadMapSaveData into a match freshly built from the save's map, mode and hero.
/// Towers are created with their saved tiers (CreateTower with the tiered model: here placed and
/// upgraded, the cash put back after), then Tower.SetSaveData's fields. Err: a tower that can't
/// be rebuilt.
/// The largest object id a save may hold. Real ids count up from 1 per tower and projectile, so
/// a save past this is damaged; refusing it keeps id arithmetic (`id + 1`) from overflowing.
const MAX_SAVED_ID: u64 = 1 << 53;
/// The longest match time a save may hold, in simulation frames: over 500 years. A longer one is a damaged save.
const MAX_SAVED_TIME: u64 = 1 << 40;

/// LoadMapSaveData: puts a saved match into the new Game; an error leaves it unusable.
pub fn restore(g: &mut Game, s: &Save) -> Result<(), String> {
    if s.next_id > MAX_SAVED_ID || s.towers.iter().map(|t| t.id).chain(s.subs.iter().map(|t| t.id)).any(|id| id > MAX_SAVED_ID) {
        return Err("an object id is out of range".into());
    }
    // (A damaged time would overflow the clock on the next step: fuzz_inputs input 280, 2026-12-27.)
    if s.time > MAX_SAVED_TIME || s.round_time.unsigned_abs() > MAX_SAVED_TIME {
        return Err("the saved time is out of range".into());
    }
    // LoadMapSaveData's first act: Simulation.time and roundTime. RRBTD6_NO_SAVECLOCK: the new match's (0).
    // (First: the towers and what they have running keep their ends on this clock.)
    if s.time > 0 && std::env::var_os("RRBTD6_NO_SAVECLOCK").is_none() {
        g.sim_elapsed = s.time;
        if std::env::var_os("RRBTD6_NO_SAVEFLUSH").is_none() {
            g.flush_from = s.time;
        }
        g.round_clock = s.round_time;
    }
    g.freeplay_seed = s.freeplay_seed;
    g.cash = 1e12;
    // VERIFIED-DECOMP P-SAVEROUNDFIRST: Spawner.SetRound comes first (LoadMapSaveData 58.2 @0x1807b46a0), so the map is as in that
    // round (Erosion, Geared, Sanctuary, Covered Garden, Cargo ...) before a tower is put on it. RRBTD6_NO_SAVEROUNDFIRST.
    if s.round != g.round && std::env::var_os("RRBTD6_NO_SAVEROUNDFIRST").is_none() {
        g.round = s.round;
        g.logic_round_set();
    }
    if let Some(m) = &s.map_state {
        if !m.sane(MAX_SAVED_TIME) {
            return Err("the map's state is out of range".into());
        }
        g.map_restore(m);
    }
    // The removeables bought before (their areas free for the towers on them).
    for &i in &s.removeables_sold {
        if !g.resell_removeable(i) {
            return Err(format!("removeable {i} can't be removed again"));
        }
    }
    for &(i, left) in &s.removeables_removing {
        if !g.restore_removing(i, left) {
            return Err(format!("removeable {i} can't be removed again"));
        }
    }
    // P-SAVETEMPID (also hunt seeds 2263 and 2361): what is made below holds an id of its own until it gets the saved one, and it lay among the saved ones: the
    // lookups by id then found the other tower (random play seed 31: placing Corvus took a Village with it). They start past all
    // of them. RRBTD6_NO_SAVETEMPID.
    let past = s.towers.iter().map(|t| t.id + 1).chain(s.subs.iter().map(|t| t.id + 1)).max().unwrap_or(0).max(s.next_id).max(g.next_id);
    let temp_ids = std::env::var_os("RRBTD6_NO_SAVETEMPID").is_none();
    if temp_ids {
        g.next_id = past;
    }
    for t in &s.towers {
        let def = g.tower_defs.iter().position(|(id, _)| *id == t.kind).ok_or_else(|| format!("unknown tower {}", t.kind))?;
        // P-SAVELOADDIRECT: the load makes each tower at its saved spot and tiered model in one go
        // (MapSaveLoader -> CreateTower with the tiered model, no placement test and no upgrade
        // purchases), as SimRecorder's CreateTowerAt (compare_recording's place_tower). Recordings
        // save_farm_*: three farms 22.6 apart (CreateTowerAt, no overlap test) all back after the
        // game's Continue; place() refused the second ("can't be placed again"); save_beast_*:
        // BeastHandler-200 "can't reach tiers" through upgrade(). RRBTD6_NO_SAVELOADDIRECT: place +
        // upgrade as before.
        let direct = std::env::var_os("RRBTD6_NO_SAVELOADDIRECT").is_none();
        g.loading_save = true;
        let placed = if direct { g.place_at(def, t.position, false) } else { g.place(def, t.position) };
        g.loading_save = false;
        if !placed {
            return Err(format!("{} can't be placed again", t.kind));
        }
        let i = g.towers.iter().rposition(|x| x.sub.is_none()).ok_or("no tower")?;
        if direct && g.hero_def(def).is_none() {
            g.towers[i].tiers = t.tiers;
            g.logic_tower_placed(i);
            g.tiers_loaded(i);
        }
        // A hero: its level through the level-up path (Game::add_hero_xp with exactly the XP the
        // levels cost; the level-ups' unlocks, abilities and pets as in play), then its XP.
        if let Some(h) = g.hero_def(def).cloned() {
            // (Empowered Heroes and Fast Track lift the first hero placed: a later one, saved below that, starts from level 1.)
            if g.towers[i].tiers[0] > t.tiers[0] {
                g.towers[i].tiers = [1, 0, 0];
            }
            let need: f32 = h.levels.iter().filter(|l| l.level > g.towers[i].tiers[0] && l.level <= t.tiers[0]).map(|l| l.xp).sum();
            if need > 0.0 {
                let rate = g.towers[i].mod_xp_rate;
                g.towers[i].mod_xp_rate = 0.0;
                g.towers[i].xp = need;
                g.add_hero_xp(i, 1.0);
                g.towers[i].mod_xp_rate = rate;
            }
            if g.towers[i].tiers[0] != t.tiers[0] {
                return Err(format!("{} can't reach level {}", t.kind, t.tiers[0]));
            }
        }
        // (Lower tiers first, then the crosspath, as BTD6's tier order.)
        for path in 0..3 {
            while g.towers[i].tiers[path] < t.tiers[path] {
                if !g.upgrade(i, path) {
                    return Err(format!("{} can't reach tiers {:?}", t.kind, t.tiers));
                }
            }
        }
        // (What it brought along, Etienne's drones, goes: the save has its own below. With another id than the saved one they stayed, of
        // no tower that is there: a drone more after each Continue. Hunt seeds 2006 and 2018. A save without sub-towers: they're its.)
        let made = g.towers[i].id;
        let mut i = i;
        if s.subs.is_empty() || std::env::var_os("RRBTD6_NO_SAVESUBS").is_some() {
            for sub in g.towers.iter_mut().filter_map(|x| x.sub.as_mut()).filter(|x| x.parent == made) {
                sub.parent = t.id;
            }
        } else {
            // (Those gone may have stood before it: its place is looked up again. Random play seeds 31, 133, 163: a crash on load.)
            // (But his own drone where the save has none of his: DroneSupport makes it again, P-SAVESUBKIND.)
            let again = s.state.is_some() && !s.subs.iter().any(|u| u.parent == t.id && u.name == "Drone");
            g.towers.retain(|x| x.sub.as_ref().is_none_or(|b| b.parent != made || again && b.spec.name == "Drone"));
            for sub in g.towers.iter_mut().filter_map(|x| x.sub.as_mut()).filter(|x| x.parent == made) {
                sub.parent = t.id;
            }
        }
        let i = g.towers.iter().rposition(|x| x.sub.is_none()).ok_or("no tower")?;
        g.towers[i].id = t.id;
        g.area_loaded(made, t.id, s.state.as_ref().map(|_| t.area));
        // P-SAVEPARAGON. RRBTD6_NO_SAVEPARAGON: the tier 5 it was.
        if let Some(p) = t.paragon.as_ref().filter(|_| std::env::var_os("RRBTD6_NO_SAVEPARAGON").is_none()) {
            if !g.paragon_restore(i, p) {
                return Err(format!("{} has no Paragon in this game's data", t.kind));
            }
        }
        let x = &mut g.towers[i];
        x.invested = t.worth;
        x.damage = t.damage;
        x.cash_earned = t.cash_earned;
        x.pops = t.pops;
        if t.counts != Default::default() {
            g.tower_counts.insert(x.id, t.counts);
        }
        x.lives_gained = t.lives_gained;
        x.xp = t.hero_xp;
        if let Some(m) = crate::coop_game::target_from_code(t.target) {
            x.target = m;
        }
        // (Ability.GetSaveMetaData, VERIFIED-DECOMP 58.2 @0x181125f50, writes every ability's cooldownTimeRemaining, 0 too; SetSaveMetaData
        // @0x181127d80 sets it. Ours has no entry for a ready one: no new tower's start cooldown then.)
        x.ability_cd.clear();
        x.ability_charges.clear();
        for (name, cd) in &t.cooldowns {
            load_cooldown(x, name, *cd);
        }
        x.bank = t.bank;
        x.point = t.point;
        x.camo_prio = t.camo_prio;
        x.damage_uses = t.damage_uses;
        x.marked_prio = t.marked_prio;
        x.flip = t.left_hand;
        // VERIFIED-DECOMP P-SAVESTAND (AddMakeshiftArea.GetSaveMetaData 58.2 @0x18100ae80 keeps its area's id): a tower stands on what it was
        // put on, not on the deck that came over it or at the new height after the ship's Paragon. RRBTD6_NO_SAVESTAND.
        if let Some((deck, z)) = t.stand.filter(|_| std::env::var_os("RRBTD6_NO_SAVESTAND").is_none()) {
            x.deck = deck.map(|d| (d.0, d.1));
            x.area_on = deck.map(|d| (d.0, d.2));
            x.z_area = z;
        }
        if let Some(m) = crate::coop_game::target_from_code(t.left_target) {
            x.left_target = m;
        }
        x.submerged = t.submerged;
        x.timed_muts = t.mutators.clone();
        x.items = t.items.clone();
        if let Some(u) = t.ultra {
            x.ultra = u;
            x.ultra_icon = t.ultra_icon.clone();
        }
        if let Some((cash, at)) = t.mopolis {
            x.mopolis_done = true;
            x.mopolis_cash = Some(cash);
            x.mopolis_at = at;
        }
        x.unlocked_from = t.unlocked_from;
        if let Some(p) = t.patrol {
            x.patrol = p;
            x.patrol_set = true;
        } else if x.target == crate::game::TargetMode::Patrol && std::env::var_os("RRBTD6_NO_SAVEPATROL").is_none() {
            // P-SAVEPATROL: no points chosen (needsTargets still set): switching to the TargetType on
            // load runs PatrolPointsSetting.OnSwitchedTo -> SetDefaultPath (VERIFIED-DECOMP 58.2
            // @0x1811006f0, @0x181100a60). Without it the hover flew to (0, 0): recording
            // save_patrol_between from rt 822. RRBTD6_NO_SAVEPATROL.
            g.set_target(i, crate::game::TargetMode::Patrol);
        }
        let x = &mut g.towers[i];
        x.hover_deploy = t.hover_deploy;
        x.regrow_link = t.regrow_link;
        x.tech_manual = t.tech_manual;
        x.weapon_b = t.weapon_b;
        x.ability_swap = t.ability_swap;
        x.tech_spawn = t.tech_spawn;
        // VERIFIED-DECOMP P-SAVETECHLINKS: TechBotLink.GetSaveMetaData / LateSetSaveMetaData (58.2 @0x181195d50, @0x181196870) and
        // AmbushTech's (@0x181146990, @0x181146e20) keep the links and the zone. RRBTD6_NO_SAVETECHLINKS: lost on load.
        if (!t.tech_links.is_empty() || t.tech_ambush.is_some()) && std::env::var_os("RRBTD6_NO_SAVETECHLINKS").is_none() {
            let id = x.id;
            // (LateSetSaveMetaData goes through the towers in order.)
            let mut links = t.tech_links.clone();
            links.sort_unstable();
            g.tech_links.push((id, links, t.tech_ambush));
        }
        let x = &mut g.towers[i];
        // P-SAVEROTATION. RRBTD6_NO_SAVEROTATION: the new tower's own.
        if std::env::var_os("RRBTD6_NO_SAVEROTATION").is_none() {
            x.game_rot = t.rotation;
            x.aim_rots = t.gun_rots.iter().map(|&r| (r, 0.0)).collect();
            x.aim = t.aim;
        }
        // (TargetSelectedPoint.SetSaveMetaData @0x18111cbd0: the point at Map.GetTerrainHeight.)
        if let Some(p) = t.point.filter(|_| std::env::var_os("RRBTD6_NO_SAVETEXT").is_none()) {
            let z = g.terrain_z(p);
            g.towers[i].point_z = z;
        }
        let x = &mut g.towers[i];
        if x.focus != t.focus {
            g.toggle_stance(i);
        }
        if let Some(r) = &t.rosalia {
            g.rosalia_restore(i, r);
        }
        // RRBTD6_NO_SAVEHOVER: the hover starts again from the tower's spot.
        if let Some((p, heading, speed, cd)) = t.hover
            && std::env::var_os("RRBTD6_NO_SAVEHOVER").is_none()
        {
            g.restore_hover(i, p, heading, speed, cd);
        }
        g.power_restore(i, t.power);
    }
    // (Before the sub-towers: what the sacrifices added makes some of them, Spectres.)
    for t in s.towers.iter().filter(|t| !t.temple.is_empty()) {
        if let Some(i) = g.towers.iter().position(|x| x.id == t.id) {
            g.temple_restore(i, &t.temple);
        }
    }
    // P-SAVESUBS: the sub-towers again under their parents (LoadMapSaveData makes each saved tower
    // with a parentTowerId as a sub-tower of it). RRBTD6_NO_SAVESUBS: none (the parents make new ones).
    if std::env::var_os("RRBTD6_NO_SAVESUBS").is_none() {
        // P-SAVESUBID: the ids the sub-towers are first made with lie past every saved one: the second could be made
        // with the id the first was given back, and overwrite it (_save/save_engineer_mid: sentry 775's state went to 461).
        let ids = g.next_id;
        if std::env::var_os("RRBTD6_NO_SAVESUBID").is_none() {
            g.next_id = s.towers.iter().map(|t| t.id + 1).chain(s.subs.iter().map(|t| t.id + 1)).max().unwrap_or(0).max(s.next_id).max(ids);
        }
        // (A sub-tower's own sub-towers, a Paragon sentry's sentries, wait until it is back. Random play seeds 97, 123, 160.)
        let mut waiting: std::collections::VecDeque<_> = s.subs.iter().collect();
        let mut passed = 0;
        while let Some(u) = waiting.pop_front() {
            let pi = g.towers.iter().position(|x| x.id == u.parent);
            if pi.is_none() && passed < waiting.len() && waiting.iter().any(|o| o.id == u.parent) {
                passed += 1;
                waiting.push_back(u);
                continue;
            }
            passed = 0;
            // P-SAVEORPHAN (VERIFIED-DECOMP 58.2 LoadMapSaveData @0x1807b46a0: GetTowerById of parentTowerId finds nothing, and the
            // tower is made from its own model all the same): a sentry whose Engineer was sold, or whose sentry ran out, stays.
            // RRBTD6_NO_SAVEORPHAN (or RRBTD6_NO_SAVESUBANY): it is dropped.
            let own = pi.and_then(|pi| Some((g.towers[pi].def, g.sub_spec_for(pi, &u.name, &u.base)?)));
            let any = || {
                let off = std::env::var_os("RRBTD6_NO_SAVESUBANY").is_some() || std::env::var_os("RRBTD6_NO_SAVEORPHAN").is_some();
                if off { None } else { g.sub_spec_any(&u.name, &u.base, &u.of, u.item_level) }
            };
            let Some((of, spec)) = own.or_else(any) else {
                eprintln!("saved game: sub-tower {} ({}): no model for it (parent {})", u.id, u.name, u.parent);
                continue;
            };
            let of = pi.map_or(of, |pi| g.towers[pi].def);
            let id0 = g.next_id;
            // (TowerCreateParagonTower's one tower is made: not another as the parent acts.)
            if let Some(pi) = pi.filter(|&pi| g.tier(pi).is_some_and(|tr| tr.paragon_towers.iter().any(|p| p.name == spec.name && p.id == spec.id))) {
                g.towers[pi].paragon_tower_made = true;
            }
            g.spawn_sub_as(of, spec, u.position, u.parent, u.pet);
            g.item_restored(&u.name);
            let Some(i) = g.towers.iter().position(|x| x.id == id0) else { continue };
            let x = &mut g.towers[i];
            x.id = u.id;
            g.area_loaded(id0, u.id, s.state.as_ref().map(|_| u.area));
            let x = &mut g.towers[i];
            x.game_rot = u.rotation;
            // P-SAVESUBBASE: recording _save/save_engineer_mid, W lines: sentry 461 at -166.30128 before the exit and after
            // the continue; from 0 its shot at rt 1333 is a last digit off. RRBTD6_NO_SAVESUBBASE.
            if std::env::var_os("RRBTD6_NO_SAVESUBBASE").is_none() {
                x.base_rot = u.base_rot;
                x.sub_base = u.sub_base;
            }
            x.aim = u.aim;
            if let Some(m) = crate::coop_game::target_from_code(u.target) {
                x.target = m;
            }
            x.damage = u.damage;
            x.cash_earned = u.cash_earned;
            x.pops = u.pops;
            x.ability_cd.clear();
            x.ability_charges.clear();
            for (name, cd) in &u.cooldowns {
                load_cooldown(x, name, *cd);
            }
            if let Some(sb) = x.sub.as_mut() {
                sb.frames_left = u.frames_left;
                sb.age = u.age;
                sb.rounds_left = u.rounds_left;
                sb.path_index = u.path_index;
                sb.remodeled = u.remodeled;
                sb.path_remodeled = u.path_remodeled.unwrap_or(u.remodeled);
                sb.z = u.z;
                sb.born = u.born;
                sb.orbit_turns = u.orbit_turns;
                sb.orbit_dir = u.orbit_dir;
                sb.power = u.power;
                sb.back = u.back;
                if let Some(m) = u.maker.filter(|_| std::env::var_os("RRBTD6_NO_SAVESUBNESTED").is_none()) {
                    sb.maker = m;
                }
            }
        }
        if std::env::var_os("RRBTD6_NO_SAVESUBID").is_none() {
            g.next_id = ids;
        }
    }
    for (id, b) in s.towers.iter().map(|t| (t.id, &t.behaviours)).chain(s.subs.iter().map(|u| (u.id, &u.behaviours))) {
        if let (Some(i), Some(b)) = (g.towers.iter().position(|x| x.id == id), b) {
            g.behaviour_restore(i, b);
        }
    }
    if s.state.is_some() {
        g.banks_loaded();
    }
    for (t, p) in s.towers.iter().filter_map(|t| Some((t.id, t.paragon.as_ref()?))) {
        if let Some(i) = g.towers.iter().position(|x| x.id == t) {
            g.paragon_restore_late(i, p);
        }
    }
    if s.state.is_some() {
        let saved: Vec<u64> = s.towers.iter().map(|t| t.id).chain(s.subs.iter().map(|t| t.id)).collect();
        g.next_id = g.new_drone_ids(&saved, s.next_id.max(saved.iter().max().map_or(0, |m| m + 1)));
    }
    // (The temporary ids are free again, unless something kept one.)
    if temp_ids {
        g.next_id = g.towers.iter().map(|t| t.id + 1).max().unwrap_or(0).max(past);
    }
    g.next_id = g.next_id.max(s.towers.iter().map(|t| t.id + 1).chain(s.subs.iter().map(|t| t.id + 1)).max().unwrap_or(0));
    // RRBTD6_NO_SAVESYNCID: past the towers' ids only.
    if std::env::var_os("RRBTD6_NO_SAVESYNCID").is_none() {
        g.next_id = g.next_id.max(s.next_id);
    }
    // MonkeyTemple.LateSetSaveMetaData (58.2 @0x1810702f0) and AdoraSunGodTransformation.SetSaveMetaData (@0x18100c2f0).
    for t in s.towers.iter().filter(|t| t.temple_max || t.vengeful || t.sun_god) {
        if let Some(i) = g.towers.iter().position(|x| x.id == t.id) {
            g.towers[i].temple_max = t.temple_max;
            if t.sun_god && !g.towers[i].sun_god {
                g.towers[i].sun_god = true;
                g.sun_god_tier(i);
            }
            if t.vengeful && t.sun_god {
                g.adora_dark(i);
            } else if t.vengeful {
                g.make_vengeful(i);
            }
        }
    }
    g.geraldo_load(&s.geraldo);
    g.corvus_load(&s.corvus);
    let mut charges = Vec::new();
    if let Some(p) = s.projectiles.as_ref().filter(|_| std::env::var_os("RRBTD6_NO_SAVEPROJ").is_none()) {
        charges = g.projectiles_restore(p);
    }
    if std::env::var_os("RRBTD6_NO_SAVEPERMABREW").is_none() {
        g.perma_brews_restore(&s.perma_brews);
    }
    if let Some(q) = &s.squads {
        g.squads_restore(q);
    }
    // Bloon.SetSaveData: each bloon on its path at its distance, with its health.
    let mut bloon_ids = Vec::new();
    for b in &s.bloons {
        let kind = g.bloon_kind(&b.model).ok_or_else(|| format!("unknown bloon {}", b.model))?;
        let path = g.load_path(b.path_id, b.path);
        g.spawn_on_unheld(kind, b.dist, path);
        let x = g.bloons.last_mut().ok_or("no bloon")?;
        x.hp = b.hp;
        x.decamo = b.decamo;
        x.camo_mut = b.camo_mut;
        x.grow_t = b.grow_t;
        x.grow_ceiling = b.grow_ceiling;
        if let Some(r) = b.spawn_round {
            x.spawn_round = r;
        }
        // P-SAVEBORN: LoadMapSaveData makes the towers before the bloons, so their Attacks process first and
        // aim at where a loaded bloon was before its move (recording _save/save_boss_bloonarius: the Glue
        // Gunner's rotation at rt 2085 is for the boss's spot of 2084). A tie with the Attacks' first
        // stamp isn't older, as P-BOSSBORN. RRBTD6_NO_SAVEBORN.
        if std::env::var_os("RRBTD6_NO_SAVEBORN").is_none() {
            x.born = x.born.max((g.sim_elapsed + 1) * 4);
        }
        bloon_ids.push(x.id);
    }
    g.kinetic_restore(charges, &bloon_ids);
    if std::env::var_os("RRBTD6_NO_BOSSSAVE").is_none() {
        match &s.boss {
            Some(b) => g.boss_restore(b, &bloon_ids)?,
            None => g.boss_relink(),
        }
    }
    if let Some(m) = &s.map_state {
        g.map_restore_events(m);
    }
    (g.stats.cash_spent, g.stats.tiers_used) = (s.cash_spent, s.tiers_used);
    if let Some(m) = &s.state {
        g.match_restore(m);
    }
    // Spawner.SetRound, SetHealth, SetShieldIgnoreMax, SetCash, loans.
    g.round = s.round;
    g.lives = s.health;
    g.last_set_health = s.health;
    g.shield = s.shield;
    g.extra_shield = s.extra_shield;
    g.cash = s.cash;
    g.debt = s.debt;
    g.loans = s.loans.clone();
    // (An older save: one loan at the IMF Loan's rate.)
    if g.loans.is_empty() && s.debt > 0.0 {
        g.add_loan(0, s.debt, 0.5);
    }
    g.debt = rrbtd6_coop::economy::owed(&g.loans, 0);
    g.freeplay = s.freeplay;
    g.round_active = false;
    g.block_auto = true;
    g.xp_account = 0.0;
    g.xp_towers.clear();
    Ok(())
}

/// RRBTD6_SAVEDUMP=<file>: appends `{"event": .., "state": snapshot}` (one JSON line) for a
/// written save, a loaded one, and the Defeat screen's Continue, to compare with recordings.
pub fn dump(g: &Game, event: &str) {
    let Some(path) = std::env::var_os("RRBTD6_SAVEDUMP") else { return };
    let line = serde_json::json!({"event": event, "sim_elapsed": g.sim_elapsed, "state": snapshot(g, "", &g.mode_name, None, "")});
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}

pub fn dir(root: &Path) -> PathBuf {
    root.join("saved-games")
}
fn file(root: &Path, map: &str) -> PathBuf {
    let safe: String = map.chars().map(|c| if c.is_ascii_alphanumeric() || "-_".contains(c) { c } else { '_' }).collect();
    dir(root).join(format!("{safe}.json"))
}
/// Writes atomically under the RustTD6 profile folder (save_file::write: a temporary file flushed to
/// the disk, then renamed over the old save), so a crash or a full disk mid-save leaves the previous
/// save as it was.
#[cfg(test)]
pub fn write(root: &Path, save: &Save) -> std::io::Result<()> {
    write_as(root, &save.map, save)
}
/// `write` into the slot `key` (a map's, or `CUSTOM_KEY`).
pub fn write_as(root: &Path, key: &str, save: &Save) -> std::io::Result<()> {
    let bytes = serde_json::to_vec(save)?;
    // (JSON has no infinity: a number that isn't finite makes a save that can't be read, and the last good one would be gone.)
    parse(&bytes).map_err(|e| std::io::Error::other(e.to_string()))?;
    crate::save_file::write(&file(root, key), &bytes)?;
    set_summary(key, Some(summary_of(save)));
    Ok(())
}
/// The save markers' view of each map's save (as account_preview's imported savedGames
/// entries: map, round, mapDifficulty, modeName), read once and kept up to date by write/remove.
static SUMMARIES: std::sync::Mutex<Option<std::collections::HashMap<String, Option<serde_json::Value>>>> = std::sync::Mutex::new(None);
/// `round` as BTD6's save and its Continue panel have it: the one the match goes on with, as the round display counts (from 1).
/// VERIFIED-DECOMP 58.2 MapSaveLoader.LoadMapSaveData @0x1807b46a0 (SetRound(round - 1)), RoundDisplay.OnUpdate @0x180e34c80
/// (current round + 1), ContinueGamePanel.Initialise @0x180f784b0 (shows `round` as it is). Our own saves count from 0.
fn summary_of(s: &Save) -> serde_json::Value {
    let elite = s.custom.as_ref().and_then(|c| c.event.as_ref()).map(|b| b.elite);
    serde_json::json!({"map": s.map, "round": s.round + 1, "mapDifficulty": s.map_difficulty, "modeName": s.mode_name, "own": true, "bossElite": elite,
        "community": s.custom.as_ref().and_then(|c| c.community.as_ref())})
}
/// A save that can't be read still has a summary (marked "unreadable", with what can be made out of
/// it), so its Continue button shows and the player hears why it can't be continued.
pub fn summary(root: &Path, map: &str) -> Option<serde_json::Value> {
    let mut cache = SUMMARIES.lock().unwrap_or_else(|e| e.into_inner());
    cache.get_or_insert_with(Default::default).entry(map.to_owned()).or_insert_with(|| match open(root, map) {
        Ok(save) => save.map(|s| summary_of(&s)),
        Err(_) => Some(unreadable_summary(root, map)),
    }).clone()
}
fn unreadable_summary(root: &Path, map: &str) -> serde_json::Value {
    let v: serde_json::Value = std::fs::read(file(root, map)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    serde_json::json!({"map": v["map"].as_str().unwrap_or(map), "round": v["round"].as_u64().map_or(0, |r| r.saturating_add(1)),
        "mapDifficulty": v["map_difficulty"].as_str().unwrap_or(""), "modeName": v["mode_name"].as_str().unwrap_or(""),
        "own": true, "unreadable": true})
}
fn set_summary(map: &str, v: Option<serde_json::Value>) {
    let mut cache = SUMMARIES.lock().unwrap_or_else(|e| e.into_inner());
    cache.get_or_insert_with(Default::default).insert(map.to_owned(), v);
}
/// The save in slot `map`: Ok(None) when there is none, Err when the file is there but can't be
/// used. An older format is converted (`upgrade`); nothing here panics on a bad file.
pub fn open(root: &Path, map: &str) -> Result<Option<Save>, Unreadable> {
    match std::fs::read(file(root, map)) {
        Ok(bytes) => parse(&bytes).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        // (There, but it can't be opened, now or at all: not an empty slot a new game may take.)
        Err(e) => Err(Unreadable::Damaged(e.to_string())),
    }
}
/// `open`, with an unreadable save counted as none.
#[cfg(test)]
pub fn load(root: &Path, map: &str) -> Option<Save> {
    open(root, map).ok().flatten()
}
/// A save file's bytes, converted to the current format.
pub fn parse(bytes: &[u8]) -> Result<Save, Unreadable> {
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| Unreadable::Damaged(e.to_string()))?;
    let value = upgrade(value)?;
    serde_json::from_value(value).map_err(|e| Unreadable::Damaged(e.to_string()))
}
/// Converts a save of any older format, one step at a time, to `FORMAT`. A save from a newer
/// RustTD6 is refused (`Unreadable::Newer`), never guessed at.
pub fn upgrade(mut value: serde_json::Value) -> Result<serde_json::Value, Unreadable> {
    let Some(object) = value.as_object_mut() else { return Err(Unreadable::Damaged("not a JSON object".into())) };
    let format = match object.get("format") {
        Some(f) => f.as_u64().and_then(|f| u32::try_from(f).ok()).ok_or_else(|| Unreadable::Damaged("format is not a number".into()))?,
        None => return Err(Unreadable::Damaged("no format".into())),
    };
    if format == 0 {
        return Err(Unreadable::Damaged("format 0".into()));
    }
    if format > FORMAT {
        return Err(Unreadable::Newer(format));
    }
    if format < 2 {
        // 1 -> 2: the writing build isn't known.
        object.insert("version".into(), "".into());
    }
    if format < 3 {
        // 2 -> 3: the older fingerprints hashed the game data (format 1's the build's version too),
        // which every update changes, so there is nothing in them to check: dropped.
        object.insert("fingerprint".into(), "".into());
    }
    object.insert("format".into(), FORMAT.into());
    Ok(value)
}
/// The Custom match's save (its slot holds only saves that carry a setup).
#[cfg(test)]
pub fn load_custom(root: &Path) -> Option<Save> {
    load(root, CUSTOM_KEY).filter(|s| s.custom.is_some())
}
/// `open` for the Custom match's slot or a boss event's; a save there without a setup counts as unreadable.
pub fn open_custom(root: &Path, key: &str) -> Result<Option<Save>, Unreadable> {
    match open(root, key)? {
        Some(s) if s.custom.is_none() => Err(Unreadable::Damaged("a Custom match save without its setup".into())),
        // (A challenge without mods runs the player's own: those of the save, RuntimeModService.FromStamps.)
        Some(mut s) if s.custom.as_ref().is_some_and(|c| c.community.is_some() && c.mods.is_empty()) => {
            let mods = s.mods.mods.clone();
            if let Some(c) = &mut s.custom { c.mods = mods; }
            Ok(Some(s))
        }
        other => Ok(other),
    }
}
/// Moves an unreadable save out of its slot, to `<slot>.damaged.json` beside it (replacing an older
/// such copy), so a new game can start there without throwing away what the player had. Returns
/// the copy's file name.
pub fn set_aside(root: &Path, map: &str) -> Option<String> {
    let path = file(root, map);
    let kept = crate::save_file::damaged_copy(&path);
    let _ = std::fs::remove_file(&kept);
    let moved = std::fs::rename(&path, &kept).is_ok();
    set_summary(map, None);
    moved.then(|| kept.file_name().unwrap_or_default().to_string_lossy().into_owned())
}
/// Whether starting a new Custom match would replace a saved one (the overwrite popup).
pub fn custom_saved(root: &Path) -> bool {
    summary(root, CUSTOM_KEY).is_some()
}
/// Removes the save in slot `map` (lost, won, or a new game over it). One that can't be read is set
/// aside instead (`set_aside`), so a file this build couldn't read isn't thrown away.
pub fn remove(root: &Path, map: &str) {
    if open(root, map).is_err() {
        set_aside(root, map);
        return;
    }
    let _ = std::fs::remove_file(file(root, map));
    set_summary(map, None);
}

/// The Monkey Knowledge's fingerprint: an older RustTD6 loads a save only where its own is the same. This one goes by
/// `Save::knowledge`. The game data or the RustTD6 version don't have to match (BTD6 keeps its saves across updates, and `restore` refuses a tower or bloon the
/// data no longer has), and the mods are the player's choice, `mod_choice`.
pub fn fingerprint(knowledge: &[String]) -> String {
    let mut k = knowledge.to_vec();
    k.sort();
    blake3::hash(k.join(",").as_bytes()).to_hex().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{tests_support, DetMath, TargetMode};

    fn fresh() -> Game {
        let mut g = tests_support::game();
        g.freeplay_seed = 424242;
        g
    }

    /// DefeatScreen.Open: endRound - 1 < finalRound (the index), CHIMPS alone.
    #[test]
    fn retry_last_round_only_past_chimps_last_round() {
        assert!(!past_last_round(true, 98, 100) && !past_last_round(true, 99, 100));
        assert!(past_last_round(true, 100, 100) && past_last_round(true, 140, 100));
        assert!(!past_last_round(false, 140, 100));
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_save_round_trips_and_the_match_plays_on() {
        let mut g = fresh();
        let dart = g.tower_defs.iter().position(|(id, _)| id == "DartMonkey").unwrap();
        let a = tests_support::place_near(&mut g, dart, 180.0);
        let b = tests_support::place_near(&mut g, dart, 320.0);
        assert!(g.upgrade(a, 0) && g.upgrade(a, 0) && g.upgrade(a, 2));
        assert!(g.upgrade(b, 1));
        g.set_target(a, TargetMode::Strong);
        g.start_round();
        // Play until two rounds are won.
        let mut saved = None;
        for _ in 0..40000 {
            let before = g.round;
            g.step();
            if g.round != before && saves_now(&g) {
                saved = Some(snapshot(&g, "test", "Medium", None, "fp"));
                if g.round >= 2 {
                    break;
                }
                g.start_round();
            }
        }
        let s = saved.expect("a round was won");
        let s: Save = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
        let mut c = fresh();
        restore(&mut c, &s).unwrap();
        // Every saved field round-trips.
        assert_eq!(snapshot(&c, "test", "Medium", None, "fp"), s);
        // (A won round's end with bloons on screen, nothing to restore in this test.)
        assert!(!c.round_active && c.block_auto, "the next round waits for the player");
        // The match plays on.
        let (round, popped) = (c.round, c.popped);
        c.start_round();
        for _ in 0..3000 {
            c.step();
        }
        assert!(c.popped > popped && (c.round > round || c.round_active));
    }

    /// A placed Insta Monkey is saved as it stands: its tiers, worth nothing, a temple's sacrifices with it.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn insta_monkeys_are_saved() {
        let mut g = fresh();
        let def = |g: &Game, id: &str| g.tower_defs.iter().position(|(n, _)| n == id).unwrap();
        for (id, tiers, d) in [("SuperMonkey", [5, 0, 0], 180.0), ("DartMonkey", [0, 2, 4], 330.0)] {
            let (d0, c) = (def(&g, id), g.track.pos(d));
            let at = (0..96).map(|k| {
                let (a, r) = ((k % 24) as f32 / 24.0 * std::f32::consts::TAU, 24.0 + 14.0 * (k / 24) as f32);
                [c[0] + r * a.cos(), c[1] + r * a.sin()]
            }).find(|&p| g.can_place_insta(d0, tiers, p)).unwrap();
            assert!(g.place_insta(d0, tiers, at));
        }
        let s = snapshot(&g, "test", "Medium", None, "fp");
        let s: Save = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
        let mut c = fresh();
        restore(&mut c, &s).unwrap();
        assert_eq!(snapshot(&c, "test", "Medium", None, "fp"), s);
        let made = |g: &Game| g.towers.iter().filter(|t| t.sub.is_none()).map(|t| (t.def, t.tiers, t.invested, t.temple.is_some())).collect::<Vec<_>>();
        assert_eq!(made(&c), made(&g));
        assert!(made(&c).len() == 2 && made(&c)[0].3);
        assert_eq!(c.stats.tiers_used, g.stats.tiers_used);
    }

    /// A Paragon saved mid-ability: its degree, the graveyard and the Metamorphosis / Rebirth under way with the Dark
    /// Phoenix away, and Turbo Charge's stacks; both go on to their ends.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn paragons_are_restored_mid_ability() {
        let paragon = |g: &mut Game, id: &str, at: f32, degree: u32| {
            let def = g.tower_defs.iter().position(|(n, _)| n == id).unwrap();
            let t = tests_support::place_near(g, def, at);
            g.towers[t].tiers = [5, 0, 0];
            let pdef = g.tower_tiers[def].as_ref().unwrap().paragon.clone().unwrap();
            g.make_paragon(t, &pdef, degree, 0, 0.0);
            g.towers[t].id
        };
        for ability in ["metamorphosis", "rebirth"] {
            let mut g = fresh();
            // (Ability.IsReady refuses them between rounds; sandbox counts as a round, and a save doesn't keep it.)
            g.sandbox = true;
            let (w, b) = (paragon(&mut g, "WizardMonkey", 200.0, 47), paragon(&mut g, "BoomerangMonkey", 420.0, 100));
            for _ in 0..5 {
                g.step();
            }
            let at = |g: &Game, id: u64| g.towers.iter().position(|t| t.id == id).unwrap();
            let (wi, bi) = (at(&g, w), at(&g, b));
            let find = |g: &Game, t: usize, f: &dyn Fn(&crate::data::Ability) -> bool| g.tier(t).unwrap().abilities.iter().find(|a| f(a)).map(|a| a.name.clone());
            let Some(name) = find(&g, wi, &|a| if ability == "rebirth" { a.rebirth.is_some() } else { a.metamorphosis.is_some() }) else { return };
            let over = find(&g, bi, &|a| a.overcharge.is_some()).unwrap();
            g.towers[wi].ability_cd.clear();
            g.towers[bi].ability_cd.clear();
            assert!(g.ability_on_tower_plain(wi, &name) && g.ability_on_tower_plain(bi, &over));
            for _ in 0..30 {
                g.step();
            }
            let s = snapshot(&g, "test", "Medium", None, "fp");
            let s: Save = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
            let mut c = fresh();
            c.sandbox = true;
            restore(&mut c, &s).unwrap();
            assert_eq!(snapshot(&c, "test", "Medium", None, "fp"), s, "{ability}");
            let (wi, bi) = (at(&c, w), at(&c, b));
            assert_eq!(c.towers[wi].paragon.as_ref().unwrap().0, 47);
            assert_eq!(c.tier(bi).unwrap().attacks[0].weapons[0].rate, g.tier(at(&g, b)).unwrap().attacks[0].weapons[0].rate);
            let phoenix = |g: &Game| g.towers.iter().filter(|t| t.sub.as_ref().is_some_and(|s| s.parent == w)).map(|t| t.suspended).collect::<Vec<_>>();
            assert_eq!(phoenix(&c), [true], "{ability}: one Dark Phoenix, away");
            let left = if ability == "rebirth" { c.towers[wi].pab.rebirth.as_ref().unwrap().1 } else { 60 * 200 };
            for _ in 0..left + 2 {
                c.step();
                if phoenix(&c) == [false] {
                    break;
                }
            }
            assert_eq!(phoenix(&c), [false], "{ability}: back at its end");
            for _ in 0..1800 {
                c.step();
            }
            assert!(c.towers[at(&c, b)].pab.overcharge.is_none(), "the stacks run out");
        }
    }

    /// The save as its file gives it back.
    fn through_the_file(s: &Save) -> Save {
        parse(&serde_json::to_vec(s).unwrap()).unwrap_or_else(|e| panic!("the save can't be read: {e:?}"))
    }

    /// The infinite and NaN numbers in a save, with what stands before each: serde_json writes them as null.
    fn non_finite(s: &Save) -> Vec<String> {
        let text = format!("{s:?}");
        let mut found = Vec::new();
        for word in ["inf", "NaN"] {
            for (at, _) in text.match_indices(word) {
                let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != '_' && c != '"');
                if edge(text[..at].chars().next_back()) && edge(text[at + word.len()..].chars().next()) {
                    let from = text[..at].char_indices().rev().nth(40).map_or(0, |x| x.0);
                    found.push(text[from..at + word.len()].to_owned());
                }
            }
        }
        found
    }

    /// A match in round 60 with every tower at tier 5 of `path` (or its Paragon: path 3), BADs on the track, 900 frames in, then
    /// every ability pressed and 45 frames more.
    fn busy(path: usize) -> Game {
        let mut g = fresh();
        g.sandbox = true;
        let mut d = 60.0;
        // (The True Sun God sacrifices the towers around it: one of each class, for what it makes from them, then the rest.)
        let mut defs: Vec<usize> = Vec::new();
        for name in ["DartMonkey", "SniperMonkey", "WizardMonkey", "SpikeFactory"].iter().filter(|_| path == 0).chain(&["SuperMonkey"]) {
            defs.extend(g.tower_defs.iter().position(|(id, _)| id == name));
        }
        let first = *defs.last().unwrap();
        defs.extend((0..g.tower_defs.len()).filter(|&d| d != first));
        for def in defs {
            if g.hero_def(def).is_some() || (path == 3 && g.tower_tiers[def].as_ref().is_none_or(|t| t.paragon.is_none())) {
                continue;
            }
            // (Unchecked, as a load places them: water towers too.)
            let c = g.track.pos(d);
            if !g.place_at(def, [c[0], c[1] + 30.0], false) {
                continue;
            }
            d += 25.0;
            let t = g.towers.iter().rposition(|t| t.sub.is_none()).unwrap();
            if path == 3 {
                g.towers[t].tiers = [5, 0, 0];
                let pdef = g.tower_tiers[def].as_ref().unwrap().paragon.clone().unwrap();
                g.make_paragon(t, &pdef, 60, 0, 0.0);
            } else {
                let id = g.towers[t].id;
                for _ in 0..5 {
                    if let Some(t) = g.towers.iter().position(|t| t.id == id) {
                        g.upgrade(t, path);
                    }
                }
            }
        }
        let made = g.towers.iter().filter(|t| t.sub.is_none()).count();
        g.round = 60;
        g.start_round();
        // (Sandbox rounds send nothing: bloons for the towers to fight, then some they don't pop at once, to be saved too.)
        let send = |g: &mut Game| {
            for n in 0..12 {
                for model in ["Bad", "CeramicFortified"] {
                    let kind = g.bloon_kind(model).unwrap();
                    g.spawn_on_unheld(kind, 20.0 + 20.0 * n as f32, 0);
                }
            }
        };
        send(&mut g);
        for _ in 0..900 {
            g.step();
        }
        send(&mut g);
        for _ in 0..15 {
            g.step();
        }
        let owners: Vec<u64> = g.towers.iter().filter(|t| t.sub.is_none()).map(|t| t.id).collect();
        for id in owners {
            let at = |g: &Game| g.towers.iter().position(|t| t.id == id);
            let names: Vec<String> = at(&g).and_then(|t| g.tier(t)).map(|t| t.abilities.iter().map(|a| a.name.clone()).collect()).unwrap_or_default();
            for n in names {
                if let Some(t) = at(&g) {
                    g.ability_on_tower_plain(t, &n);
                }
            }
        }
        for _ in 0..45 {
            g.step();
        }
        // (The Paragons leave no bloon.)
        assert!(made >= 14 && !g.game_over && (path == 3 || !g.bloons.is_empty()) && !g.projectiles.is_empty(), "path {path}: {made} towers, {} bloons", g.bloons.len());
        g
    }

    /// Every permanent sub-tower (JSON has no infinity: their `frames_left` was a null no save could be read back with),
    /// and any other number a save can't hold. The match plays on, the sub-towers staying.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn saves_hold_only_numbers_json_can_and_permanent_sub_towers_stay() {
        let mut kinds = std::collections::BTreeSet::new();
        for path in 0..4 {
            let g = busy(path);
            let s = snapshot(&g, "test", "Medium", None, "fp");
            let odd: Vec<String> = non_finite(&s).into_iter().filter(|x| !x.ends_with("frames_left: inf")).collect();
            assert!(odd.is_empty(), "path {path}: {odd:?}");
            let stay: Vec<&SubSave> = s.subs.iter().filter(|x| x.frames_left.is_infinite()).collect();
            let text = serde_json::to_string(&s).unwrap();
            // (Such a file as earlier versions wrote it, too: null.)
            assert_eq!(text.matches("\"frames_left\":null").count(), stay.len());
            let back = through_the_file(&s);
            assert!(serde_json::to_value(&back).unwrap() == serde_json::to_value(&s).unwrap(), "path {path}: the save changed");
            let mut c = fresh();
            c.sandbox = true;
            restore(&mut c, &back).unwrap();
            for x in &stay {
                let sub = c.towers.iter().find(|t| t.id == x.id).and_then(|t| t.sub.as_ref()).unwrap_or_else(|| panic!("{} is gone", x.name));
                assert!(sub.frames_left.is_infinite(), "{}", x.name);
                let parent = s.towers.iter().find(|t| t.id == x.parent).map_or("", |t| t.kind.as_str());
                kinds.insert(format!("{parent} {}", x.name));
            }
            for _ in 0..600 {
                c.step();
            }
            for x in &stay {
                assert!(c.towers.iter().any(|t| t.id == x.id), "path {path}: {} left", x.name);
            }
        }
        for (tower, part) in [("WizardMonkey", "DarkPhoenix"), ("WizardMonkey", "PermaPhoenix"), ("BeastHandler", "")] {
            assert!(kinds.iter().any(|k| k.starts_with(tower) && k.contains(part)), "no {tower} {part} among {kinds:?}");
        }
    }

    /// A ready ability is ready after Continue, and a sentry from before its Engineer's upgrade comes back.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn ready_abilities_and_an_older_tiers_sentries_come_back() {
        let mut g = fresh();
        let def = |g: &Game, id: &str| g.tower_defs.iter().position(|x| x.0 == id).unwrap();
        let (sauda, engineer) = (def(&g, "Sauda"), def(&g, "EngineerMonkey"));
        let t = tests_support::place_near(&mut g, sauda, 300.0);
        g.towers[t].tiers = [3, 0, 0];
        g.towers[t].ability_cd.clear();
        let hero = g.towers[t].id;
        let t = tests_support::place_near(&mut g, engineer, 180.0);
        g.towers[t].tiers = [2, 0, 0];
        let (id, pos) = (g.towers[t].id, g.towers[t].pos);
        let spec = g.tier(t).unwrap().attacks.iter().flat_map(|a| &a.weapons).flat_map(|w| w.projectile.create_tower.iter()).next().cloned().expect("his sentry");
        g.spawn_sub(spec, [pos[0] + 12.0, pos[1]], id, false);
        let t = g.towers.iter().position(|x| x.id == id).unwrap();
        g.towers[t].tiers = [3, 0, 0];
        let s = snapshot(&g, "test", "Medium", None, "fp");
        assert!(s.towers.iter().find(|x| x.id == hero).unwrap().cooldowns.is_empty() && s.subs.len() == 1);
        let mut back = fresh();
        restore(&mut back, &through_the_file(&s)).unwrap();
        let sauda = back.towers.iter().find(|x| x.id == hero).unwrap();
        assert!(sauda.ability_cd.values().all(|&cd| cd <= 0.0), "{:?}", sauda.ability_cd);
        assert_eq!(back.towers.iter().filter(|x| x.sub.as_ref().is_some_and(|b| b.parent == id)).count(), 1);
    }

    /// The area a tower was placed on, whose buffs it has (Ancient Portal's zones) and which carries it, stays its own; a save from
    /// before it was kept takes the one under it.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn towers_keep_their_areas() {
        let mut g = fresh();
        let dart = g.tower_defs.iter().position(|x| x.0 == "DartMonkey").unwrap();
        let t = tests_support::place_near(&mut g, dart, 300.0);
        let id = g.towers[t].id;
        g.area_of.insert(id, 77);
        let mut s = through_the_file(&snapshot(&g, "test", "Medium", None, "fp"));
        let mut back = fresh();
        restore(&mut back, &s).unwrap();
        assert_eq!(back.area_of.get(&id), Some(&77));
        // (No area left behind under the id it was made with.)
        assert_eq!(back.area_of.len(), 1);
        (s.towers[0].area, s.state) = (None, None);
        let mut old = fresh();
        old.area_loaded(5, 6, None);
        assert!(old.area_of.is_empty());
        old.area_of.insert(5, 12);
        old.area_loaded(5, 6, None);
        assert_eq!(old.area_of.iter().collect::<Vec<_>>(), vec![(&6, &12)]);
        restore(&mut old, &s).unwrap();
    }

    /// Etienne placed after another tower was sold: his id is another one than the load's first, and he comes back with one drone.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn etienne_comes_back_with_one_drone() {
        for sold in [0, 1, 3] {
            let mut g = fresh();
            let (dart, etienne) = (g.tower_defs.iter().position(|x| x.0 == "DartMonkey").unwrap(), g.tower_defs.iter().position(|x| x.0 == "Etienne").unwrap());
            for _ in 0..sold {
                let t = crate::game::tests_support::place_near(&mut g, dart, 300.0);
                g.sell(t);
            }
            crate::game::tests_support::place_near(&mut g, etienne, 300.0);
            for _ in 0..30 {
                g.step();
            }
            let drones = |g: &Game| g.towers.iter().filter_map(|t| t.sub.as_ref().map(|s| (t.id, s.parent))).collect::<Vec<_>>();
            assert_eq!(drones(&g).len(), 1);
            let mut back = fresh();
            restore(&mut back, &through_the_file(&snapshot(&g, "test", "Medium", None, "fp"))).unwrap();
            assert_eq!(drones(&back).iter().map(|d| d.1).collect::<Vec<_>>(), drones(&g).iter().map(|d| d.1).collect::<Vec<_>>(), "{sold} sold before");
        }
    }

    /// A sentry whose Engineer was sold, a Temple's Spectres and Geraldo's idol are there again after a load (hunt seeds 2195, 2279, 2363).
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn sub_towers_without_their_parents_tier_come_back() {
        let mut g = fresh();
        let def = |g: &Game, id: &str| g.tower_defs.iter().position(|x| x.0 == id).unwrap();
        let (geraldo, engineer) = (def(&g, "Geraldo"), def(&g, "EngineerMonkey"));
        let t = tests_support::place_near(&mut g, geraldo, 300.0);
        let (gid, at) = (g.towers[t].id, g.towers[t].pos);
        let idol = g.item_tower("CreepyIdolTower", "CreepyIdol", None).expect("the idol");
        g.spawn_sub(idol, [at[0] + 20.0, at[1]], gid, false);
        let t = tests_support::place_near(&mut g, engineer, 180.0);
        g.towers[t].tiers = [1, 0, 0];
        let (id, pos) = (g.towers[t].id, g.towers[t].pos);
        let spec = g.tier(t).unwrap().attacks.iter().flat_map(|a| &a.weapons).flat_map(|w| w.projectile.create_tower.iter()).next().cloned().expect("a sentry");
        g.spawn_sub(spec, [pos[0] + 12.0, pos[1]], id, false);
        g.towers.retain(|x| x.id != id);
        let list = |g: &Game| {
            let mut v: Vec<_> = g.towers.iter().filter_map(|t| t.sub.as_ref().map(|s| (t.id, s.parent, s.spec.name.clone(), t.def))).collect();
            v.sort();
            v
        };
        assert_eq!(list(&g).len(), 2);
        let mut back = fresh();
        restore(&mut back, &through_the_file(&snapshot(&g, "test", "Medium", None, "fp"))).unwrap();
        assert_eq!(list(&back), list(&g));
        for _ in 0..120 {
            back.step();
        }
    }

    /// Two towers with sub-towers where the second's first id in the load is the first's saved one (hunt seeds 2263, 2361).
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_loaded_towers_first_id_is_no_saved_one() {
        let mut g = fresh();
        let etienne = g.tower_defs.iter().position(|x| x.0 == "Etienne").unwrap();
        let dart = g.tower_defs.iter().position(|x| x.0 == "DartMonkey").unwrap();
        for d in [etienne, dart, dart, dart] {
            tests_support::place_near(&mut g, d, 300.0);
        }
        let s = snapshot(&g, "test", "Medium", None, "fp");
        for shift in 0..12 {
            let mut s = s.clone();
            let was = s.towers[0].id;
            s.towers[0].id = 100 + shift;
            s.subs.iter_mut().filter(|x| x.parent == was).for_each(|x| x.parent = 100 + shift);
            let mut back = fresh();
            back.next_id = 97;
            restore(&mut back, &s).unwrap();
            let ids = |v: &[u64]| { let mut v = v.to_vec(); v.sort(); v };
            assert_eq!(ids(&back.towers.iter().map(|t| t.id).collect::<Vec<_>>()), ids(&s.towers.iter().map(|t| t.id).chain(s.subs.iter().map(|t| t.id)).chain(back.towers.iter().filter(|t| t.sub.as_ref().is_some_and(|x| x.spec.name == "Drone")).map(|t| t.id)).collect::<Vec<_>>()), "{shift}");
        }
    }

    /// What a load sets from the match's clock is right at any clock: the same save with the match 100000 frames older plays
    /// on the same, frame by frame.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_loaded_match_plays_the_same_at_any_clock() {
        let state = |g: &Game| {
            let towers: Vec<_> = g.towers.iter().map(|t| {
                let mut cd: Vec<_> = t.ability_cd.iter().map(|(k, v)| (k.clone(), v.to_bits())).collect();
                cd.sort();
                (t.id, t.shots, t.suspended, t.damage, t.temp.len(), cd, t.sub.as_ref().map(|s| s.frames_left.to_bits()))
            }).collect();
            let shots: Vec<_> = g.projectiles.iter().map(|p| (p.uid, p.pos.map(f32::to_bits), p.frames_left.to_bits())).collect();
            let bloons: Vec<_> = g.bloons.iter().map(|b| (b.id, b.dist.to_bits(), b.hp)).collect();
            (g.cash.to_bits(), g.lives.to_bits(), towers, bloons, shots)
        };
        for path in 0..4 {
            let g = busy(path);
            let s = snapshot(&g, "test", "Medium", None, "fp");
            let mut later = s.clone();
            later.time += 100_000;
            // (lastActivatedAt is a round time, P-GAMEUSES: the round's clock is the same in both.)
            let load = |s: &Save| {
                let mut c = fresh();
                c.sandbox = true;
                restore(&mut c, &through_the_file(s)).unwrap();
                c.start_round();
                c
            };
            let (mut a, mut b) = (load(&s), load(&later));
            for f in 0..1800 {
                let (x, y) = (state(&a), state(&b));
                if x != y {
                    let t = x.2.iter().zip(&y.2).find(|(p, q)| p != q).map(|(p, q)| {
                        (a.towers.iter().find(|t| t.id == p.0).map(|t| a.tower_defs[t.def].0.clone()), format!("{p:?} / {q:?}"))
                    });
                    let shot = x.4.iter().zip(&y.4).find(|(p, q)| p != q).map(|(p, _)| {
                        a.projectiles.iter().find(|q| q.uid == p.0).map(|q| (q.spec.pid.clone(), a.towers.iter().find(|t| t.id == q.owner).map(|t| a.tower_defs[t.def].0.clone())))
                    });
                    panic!("path {path}, frame {f}: the older match plays differently: tower {t:?}, shot {shot:?}, bloons {}, shots {} / {}", x.3 != y.3, x.4.len(), y.4.len());
                }
                a.step();
                b.step();
            }
        }
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_hero_s_level_and_xp_are_restored() {
        let mut g = fresh();
        let quincy = g.tower_defs.iter().position(|(id, _)| id == "Quincy").unwrap();
        let q = tests_support::place_near(&mut g, quincy, 200.0);
        let first = g.towers[q].tiers[0];
        let h = g.hero_def(quincy).cloned().unwrap();
        let need: f32 = h.levels.iter().filter(|l| l.level > first && l.level <= 7).map(|l| l.xp).sum();
        g.add_hero_xp(q, need + 10.0);
        let (level, xp) = (g.towers[q].tiers[0], g.towers[q].xp);
        assert!(level >= 7, "level {level}");
        let s = snapshot(&g, "test", "Medium", Some("Quincy"), "fp");
        let mut c = fresh();
        restore(&mut c, &s).unwrap();
        let r = c.towers.iter().find(|t| t.sub.is_none() && c.hero_def(t.def).is_some()).unwrap();
        assert_eq!((r.tiers[0], r.xp), (level, xp));
        // The level-ups' abilities came with them.
        assert_eq!(snapshot(&c, "test", "Medium", Some("Quincy"), "fp").towers, s.towers);
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn bloons_on_screen_are_restored() {
        let mut g = fresh();
        g.round = 30;
        g.start_round();
        for _ in 0..400 {
            g.step();
        }
        assert!(!g.bloons.is_empty());
        let s = snapshot(&g, "test", "Medium", None, "fp");
        let mut c = fresh();
        restore(&mut c, &s).unwrap();
        assert_eq!(snapshot(&c, "test", "Medium", None, "fp").bloons, s.bloons);
        for _ in 0..60 {
            c.step();
        }
    }

    #[test]
    fn mod_choice_offers_the_save_s_mods_when_installed_or_downloadable() {
        let setup = |m: &[&str]| ModSetup { mods: m.iter().map(|s| s.to_string()).collect(), ..Default::default() };
        let none = setup(&[]);
        let a = setup(&["a"]);
        // (A save from before the RustTD6 Utility mod went: its switches and ID are dropped.)
        let old: ModSetup = serde_json::from_value(serde_json::json!({"mods": ["a", "rusttd6-utility"], "switches": {"rusttd6-utility": {"infinite_cash": true}}, "settings": {}})).unwrap();
        assert_eq!(old.mods, vec!["a".to_string()]);
        assert_eq!(mod_choice(&old, &a, &["a".into()], &[]), ModChoice::Same);
        assert_eq!(mod_choice(&none, &none, &[], &[]), ModChoice::Same);
        // Mods to none, none to mods, different mods.
        assert_eq!(mod_choice(&none, &a, &["a".into()], &[]), ModChoice::Differ { missing: vec![], saved_available: true });
        assert_eq!(mod_choice(&a, &none, &["a".into()], &[]), ModChoice::Differ { missing: vec![], saved_available: true });
        assert_eq!(mod_choice(&setup(&["b"]), &a, &["a".into()], &["b".into()]), ModChoice::Differ { missing: vec!["b".into()], saved_available: true });
        assert_eq!(mod_choice(&setup(&["b", "c"]), &a, &["a".into()], &["b".into()]), ModChoice::Differ { missing: vec!["b".into(), "c".into()], saved_available: false });
        // Same mods in another order; a save from before the order was kept has none.
        let ordered = |m: &[&str], o: &[&str]| ModSetup { order: o.iter().map(|s| s.to_string()).collect(), ..setup(m) };
        let (ab, ba) = (ordered(&["a", "b"], &["a", "b"]), ordered(&["a", "b"], &["b", "a"]));
        let both = ["a".to_string(), "b".into()];
        assert_eq!(mod_choice(&ab, &ba, &both, &[]), ModChoice::Differ { missing: vec![], saved_available: true });
        assert_eq!(mod_choice(&setup(&["a", "b"]), &ba, &both, &[]), ModChoice::Same);
        // Same mods, other settings.
        let mut a3 = a.clone();
        a3.settings = serde_json::json!({"a": {"x": 1}});
        assert!(matches!(mod_choice(&a3, &a, &["a".into()], &[]), ModChoice::Differ { .. }));
        let body = mod_choice_body(&none, &mod_choice(&none, &a, &[], &[]));
        assert!(body.starts_with("This game was created with these mods:\nNo mods") && body.contains("can break the game"));
        // The mods by name; one of the Content Browser's that is gone with the code that brings it back.
        let mut named = setup(&["btd6-1", "b"]);
        named.about.insert("btd6-1".into(), ModAbout { name: "Fast Darts".into(), code: "ZFVDGSC".into() });
        assert!(named.same(&setup(&["btd6-1", "b"])));
        let root = std::env::temp_dir().join(format!("rrbtd6-missing-mods-{}", std::process::id()));
        let mods = crate::modding::directory(&root);
        std::fs::create_dir_all(mods.join("b")).unwrap();
        std::fs::write(mods.join("b/mod.json"), "{}").unwrap();
        let gone = |m: &[&str]| named.missing_body(&root, &m.iter().map(|s| s.to_string()).collect::<Vec<_>>(), |_| Some("<b>Mods Missing</b>\\n{0}".into()));
        assert_eq!((gone(&["b"]), gone(&["btd6-1", "b", "c"])), (None, Some("Mods Missing\nFast Darts (ZFVDGSC)\nc".into())));
        let _ = std::fs::remove_dir_all(&root);
        let body = mod_choice_body(&named, &mod_choice(&named, &none, &[], &[]));
        assert!(body.starts_with("This game was created with these mods:\nFast Darts\nb\n") && body.contains("mod catalogue: b\n") && body.contains("Content Browser: Fast Darts (ZFVDGSC)"), "{body}");
        assert!(mod_choice_body(&setup(&["b"]), &ModChoice::Differ { missing: vec!["b".into()], saved_available: false }).contains("not in the mod catalogue"));
    }

    fn custom_setup() -> CustomSetup {
        CustomSetup {
            rules: rrbtd6_coop::Challenge { cash: 500, lives: 20, ..Default::default() },
            mode: "Medium".into(),
            map: "custommap:abcdefg".into(),
            mods: vec!["mod-a".into(), "mod-b".into()], event: None, community: None,
        }
    }

    #[test]
    fn a_custom_setup_round_trips_and_an_old_save_has_none() {
        let c = custom_setup();
        let back: CustomSetup = serde_json::from_slice(&serde_json::to_vec(&c).unwrap()).unwrap();
        assert_eq!(back, c);
        // (A save written before the Custom match: no setup, it stays a map's save.)
        let mut v = serde_json::json!({"custom": serde_json::to_value(&c).unwrap()});
        assert_eq!(serde_json::from_value::<Option<CustomSetup>>(v["custom"].take()).unwrap(), Some(c));
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn the_custom_match_has_one_slot_apart_from_the_map_saves() {
        let root = std::env::temp_dir().join(format!("rrbtd6-custom-saves-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let g = fresh();
        assert!(!custom_saved(&root) && load_custom(&root).is_none());
        // A map's own save is no Custom save.
        let map_save = snapshot(&g, "MonkeyMeadow", "Medium", None, "fp");
        write(&root, &map_save).unwrap();
        assert!(!custom_saved(&root) && load_custom(&root).is_none());
        let mut first = snapshot(&g, "custommap:abcdefg", "Medium", None, "fp");
        first.custom = Some(custom_setup());
        write_as(&root, CUSTOM_KEY, &first).unwrap();
        assert!(custom_saved(&root), "a saved Custom match asks before a new one replaces it");
        assert_eq!(load_custom(&root), Some(first.clone()));
        // The map's save is untouched, and the Custom setup comes back whole.
        assert_eq!(load(&root, "MonkeyMeadow"), Some(map_save));
        assert_eq!(load_custom(&root).unwrap().custom, Some(custom_setup()));
        // Overwrite: the new match takes the one slot.
        let mut second = snapshot(&g, "MonkeyMeadow", "Medium", None, "fp");
        second.round = first.round + 3;
        second.custom = Some(CustomSetup { map: "MonkeyMeadow".into(), mods: Vec::new(), ..custom_setup() });
        write_as(&root, CUSTOM_KEY, &second).unwrap();
        assert_eq!(load_custom(&root), Some(second));
        assert_eq!(summary(&root, CUSTOM_KEY).unwrap()["round"], first.round + 3 + 1);
        // Losing or winning removes it, never the map's save.
        remove(&root, CUSTOM_KEY);
        assert!(!custom_saved(&root) && load_custom(&root).is_none() && load(&root, "MonkeyMeadow").is_some());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A save as RustTD6 0.873 wrote it (format 1: the build's version hashed into the fingerprint,
    /// no `version`), with a tower, a bloon on screen and a mod setup.
    const FORMAT_1_SAVE: &str = r#"{"format":1,"fingerprint":"5f1c0b7e4a9d2c3b8e6f0a1d2c3b4a5f6e7d8c9b0a1f2e3d4c5b6a7980f1e2d3","map":"MonkeyMeadow","mode":"Medium","map_difficulty":"Medium","mode_name":"Standard","hero":"Quincy","mods":{"mods":["mod-a"],"switches":{},"settings":{}},"mod_history":[[0,{"mods":["mod-a"],"switches":{},"settings":{}}]],"custom":null,"round":12,"health":150.0,"shield":0.0,"cash":845.5,"debt":0.0,"freeplay":false,"freeplay_seed":0,"towers":[{"id":3,"kind":"DartMonkey","position":[120.0,88.5],"tiers":[2,0,3],"target":0,"worth":615.0,"damage":420,"cash_earned":0.0,"pops":420,"lives_gained":0.0,"hero_xp":0.0,"cooldowns":[["Ability",4.5]],"bank":0.0,"point":null,"camo_prio":false,"left_hand":false,"left_target":0,"submerged":false,"focus":false,"mutators":[],"patrol":null,"hover_deploy":null,"regrow_link":null,"tech_manual":false,"tech_spawn":null}],"removeables_sold":[1],"bloons":[{"model":"Red","path":0,"dist":35.5,"hp":1,"decamo":false,"camo_mut":false,"grow_t":0,"grow_ceiling":0}]}"#;

    /// An early format 1 save, from before mods, Custom matches, sold removeables and bloons on
    /// screen were kept.
    const EARLY_FORMAT_1_SAVE: &str = r#"{"format":1,"fingerprint":"abc","map":"Logs","mode":"Easy","map_difficulty":"Easy","mode_name":"Standard","hero":null,"round":3,"health":200.0,"shield":0.0,"cash":120.0,"debt":0.0,"freeplay":false,"freeplay_seed":0,"towers":[]}"#;

    /// A save without game data: what `snapshot` makes, filled in by hand.
    fn plain_save(map: &str) -> Save {
        let mut s = parse(EARLY_FORMAT_1_SAVE.as_bytes()).unwrap();
        s.map = map.into();
        s.version = env!("RRBTD6_VERSION").into();
        s.fingerprint = "fp".into();
        s
    }

    fn slot_bytes(root: &Path, key: &str) -> Option<Vec<u8>> {
        std::fs::read(file(root, key)).ok()
    }

    /// Continue keeps what a match has earned: a Sun Temple's sacrifices, Geraldo's items on a
    /// tower and his shop, permanent Ultraboosts and a Monkeyopolis's cash.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn continue_keeps_temples_items_boosts_and_the_shop() {
        let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted"));
        let json = std::fs::read_to_string(root.join("game/game.json")).unwrap();
        let new = || Game::new(crate::game_data_with(root, &json, Some("Geraldo"), "MonkeyMeadow", false, false));
        let mut g = new();
        g.cash = 1e9;
        let def = |g: &Game, n: &str| g.tower_defs.iter().position(|(x, _)| x == n).unwrap();
        let near = |g: &Game, d: usize, at: [f32; 2]| {
            (6..120)
                .flat_map(|r| (0..24).map(move |k| {
                    let a = k as f32 / 24.0 * std::f32::consts::TAU;
                    [at[0] + r as f32 * a.cos(), at[1] + r as f32 * a.sin()]
                }))
                .find(|&p| g.can_place(d, p))
                .unwrap()
        };
        let (su, dart, hero) = (def(&g, "SuperMonkey"), def(&g, "DartMonkey"), def(&g, "Geraldo"));
        let c = near(&g, su, g.track.pos(300.0));
        assert!(g.place(su, c));
        for _ in 0..3 {
            assert!(g.upgrade(0, 0));
        }
        for d in [dart, dart, hero] {
            let p = near(&g, d, c);
            assert!(g.place(d, p));
        }
        // (Enough spent on them for every group they can give.)
        g.towers[1].invested = 60000.0;
        assert!(g.upgrade(0, 0), "the Sun Temple");
        let temple = g.temple_save(0);
        assert!(!temple.is_empty(), "the darts were sacrificed");
        assert_eq!(g.tower_defs[g.towers[1].def].0, "Geraldo", "the sacrificed darts are gone");
        g.towers[1].items = vec![(0, 3)];
        g.towers[1].ultra = (4, 0.96, 1.015);
        g.towers[0].mopolis_done = true;
        g.towers[0].mopolis_cash = Some(37.5);
        g.towers[0].marked_prio = true;
        let mut shop = g.geraldo_save();
        assert!(!shop.is_empty(), "Geraldo stocked his shop");
        shop[0].stock[0].0 = 0;
        shop[0].restocked = true;
        g.geraldo_load(&shop);
        let s = through_the_file(&snapshot(&g, "MonkeyMeadow", "Medium", Some("Geraldo"), "fp"));
        let mut back = new();
        restore(&mut back, &s).unwrap();
        assert_eq!(back.temple_save(0), temple);
        assert_eq!(back.geraldo_save(), shop);
        assert_eq!(back.towers[1].items, vec![(0, 3)]);
        assert_eq!(back.towers[1].ultra, (4, 0.96, 1.015));
        assert_eq!((back.towers[0].mopolis_done, back.towers[0].mopolis_cash), (true, Some(37.5)));
        assert!(back.towers[0].marked_prio && !back.towers[1].marked_prio);
        let tier = |g: &Game| g.towers[0].temple.as_ref().map(|(_, t)| (t.attacks.len(), t.supports.len(), t.range));
        assert_eq!(tier(&back), tier(&g));
        // Made at 4-0-1, whose second group has a condition no other crosspath has, then upgraded to 4-0-2.
        back.towers[0].tiers = [4, 0, 2];
        let made = vec![crate::game::TempleSave { set: 2, cost: 10001.0, two: false, kept: vec![(2, 35001.0)] }];
        back.temple_restore(0, &made);
        assert_eq!(back.temple_save(0), made);
    }

    /// SerializationUtils.Serialize(float): "0.###".
    #[test]
    fn behaviours_floats_are_kept_to_three_decimals() {
        for (x, y) in [(-102.478043f32, -102.478f32), (0.0005, 0.001), (-0.0004, 0.0), (179.76027, 179.76), (1234567.8, 1234568.0), (40.0, 40.0), (2.6665, 2.667)] {
            assert_eq!(super::meta_float(x), y, "{x}");
        }
    }

    #[test]
    fn a_format_1_save_is_converted_and_keeps_everything() {
        let s = parse(FORMAT_1_SAVE.as_bytes()).expect("an older save loads");
        assert_eq!((s.format, s.version.as_str(), s.fingerprint.as_str()), (FORMAT, "", ""));
        assert_eq!(s.knowledge, None, "an older save plays with the profile's Knowledge");
        assert_eq!((s.map.as_str(), s.mode.as_str(), s.hero.as_deref(), s.round), ("MonkeyMeadow", "Medium", Some("Quincy"), 12));
        assert_eq!((s.health, s.cash), (150.0, 845.5));
        assert_eq!(s.mods.mods, vec!["mod-a".to_owned()]);
        let t = &s.towers[0];
        assert_eq!((t.kind.as_str(), t.tiers, t.position, t.worth), ("DartMonkey", [2, 0, 3], [120.0, 88.5], 615.0));
        assert_eq!(t.cooldowns, vec![("Ability".to_owned(), 4.5)]);
        assert!(!t.marked_prio, "the bounty hunter toggle came later: off");
        assert_eq!((s.removeables_sold.clone(), s.bloons[0].model.as_str()), (vec![1], "Red"));
        // Written back, it is a current save.
        let again = parse(&serde_json::to_vec(&s).unwrap()).unwrap();
        assert_eq!(again, s);
        let early = parse(EARLY_FORMAT_1_SAVE.as_bytes()).expect("the earliest saves load too");
        assert!(early.mods.mods.is_empty() && early.custom.is_none() && early.bloons.is_empty() && early.removeables_sold.is_empty());
    }

    #[test]
    fn the_fingerprint_is_the_knowledge_only() {
        let a = fingerprint(&["b".into(), "a".into()]);
        assert_eq!(a, fingerprint(&["a".into(), "b".into()]));
        assert_ne!(a, fingerprint(&["a".into()]));
        let mut s = plain_save("x");
        s.fingerprint = a;
        // A format 2 save's fingerprint (it hashed the game data) is dropped as it loads.
        s.format = 2;
        assert_eq!(parse(&serde_json::to_vec(&s).unwrap()).unwrap().fingerprint, "");
        s.format = FORMAT;
        s.knowledge = Some(vec!["a".into(), "b".into()]);
        assert_eq!(parse(&serde_json::to_vec(&s).unwrap()).unwrap().knowledge, s.knowledge);
    }

    #[test]
    fn saves_that_cant_be_read_are_errors_never_panics() {
        for bytes in crate::save_file::tests::DAMAGE {
            assert!(matches!(parse(bytes), Err(Unreadable::Damaged(_))), "{bytes:?}");
        }
        for bad in ["[]", "1", "{}", r#"{"format":"two"}"#, r#"{"format":0}"#, r#"{"format":-1}"#, r#"{"format":1}"#,
            r#"{"format":2,"map":"x"}"#] {
            assert!(matches!(parse(bad.as_bytes()), Err(Unreadable::Damaged(_))), "{bad}");
        }
        let newer = FORMAT_1_SAVE.replace("\"format\":1", "\"format\":99");
        assert_eq!(parse(newer.as_bytes()), Err(Unreadable::Newer(99)));
        assert!(Unreadable::Newer(99).to_string().contains("newer RustTD6"));
    }

    #[test]
    fn an_unreadable_save_shows_and_starting_fresh_keeps_a_copy() {
        let root = crate::save_file::tests::folder("unreadable-save");
        let key = "UnreadableMap";
        assert_eq!(open(&root, key), Ok(None), "no save yet");
        std::fs::create_dir_all(dir(&root)).unwrap();
        let newer = FORMAT_1_SAVE.replace("\"format\":1", "\"format\":7");
        std::fs::write(file(&root, key), &newer).unwrap();
        assert_eq!(open(&root, key), Err(Unreadable::Newer(7)));
        // Its Continue shows, with what can be made out of it, so the player is told.
        let shown = summary(&root, key).expect("an unreadable save still shows");
        assert_eq!((shown["unreadable"].as_bool(), shown["round"].as_u64(), shown["modeName"].as_str()), (Some(true), Some(13), Some("Standard")));
        // Start Fresh: the slot is empty and the file is kept beside it, as it was.
        assert_eq!(set_aside(&root, key).as_deref(), Some("UnreadableMap.damaged.json"));
        assert_eq!(open(&root, key), Ok(None));
        assert!(summary(&root, key).is_none());
        assert_eq!(std::fs::read_to_string(dir(&root).join("UnreadableMap.damaged.json")).unwrap(), newer);
        // A new game over an unreadable save (remove) sets it aside too, never deletes it.
        std::fs::write(file(&root, key), b"{\"format\":1,\"map\":").unwrap();
        remove(&root, key);
        assert_eq!(open(&root, key), Ok(None));
        assert_eq!(std::fs::read(dir(&root).join("UnreadableMap.damaged.json")).unwrap(), b"{\"format\":1,\"map\":");
        // Garbage that isn't JSON still shows, with nothing made out of it.
        std::fs::write(file(&root, key), b"\xff\xfe").unwrap();
        SUMMARIES.lock().unwrap().as_mut().unwrap().remove(key); // (as at the next start)
        let shown = summary(&root, key).unwrap();
        assert_eq!((shown["unreadable"].as_bool(), shown["round"].as_u64()), (Some(true), Some(0)));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_custom_slot_save_without_its_setup_is_unreadable() {
        let root = crate::save_file::tests::folder("custom-slot");
        assert_eq!(open_custom(&root, CUSTOM_KEY), Ok(None));
        let s = plain_save("Logs");
        write_as(&root, CUSTOM_KEY, &s).unwrap();
        assert!(matches!(open_custom(&root, CUSTOM_KEY), Err(Unreadable::Damaged(_))));
        let mut with = s.clone();
        with.custom = Some(custom_setup());
        write_as(&root, CUSTOM_KEY, &with).unwrap();
        assert_eq!(open_custom(&root, CUSTOM_KEY), Ok(Some(with)));
        remove(&root, CUSTOM_KEY);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_save_that_fails_midway_leaves_the_previous_one() {
        let root = crate::save_file::tests::folder("save-fails");
        let key = "SaveFailsMap";
        let first = plain_save(key);
        write_as(&root, key, &first).unwrap();
        assert_eq!(open(&root, key), Ok(Some(first.clone())));
        assert_eq!(first.format, FORMAT);
        let before = slot_bytes(&root, key).unwrap();
        // The temporary file's name is taken (as when the disk is full or the game is killed while
        // writing it): the new save fails, and the old one is still there, whole.
        let mut tmp = file(&root, key).into_os_string();
        tmp.push(".tmp");
        std::fs::create_dir(&tmp).unwrap();
        let mut second = first.clone();
        second.round += 5;
        assert!(write_as(&root, key, &second).is_err());
        assert_eq!(slot_bytes(&root, key).unwrap(), before);
        assert_eq!(open(&root, key), Ok(Some(first)));
        std::fs::remove_dir(&tmp).unwrap();
        write_as(&root, key, &second).unwrap();
        assert_eq!(open(&root, key), Ok(Some(second)));
        assert_eq!(std::fs::read_dir(dir(&root)).unwrap().count(), 1, "no temporary file left");
        let _ = std::fs::remove_dir_all(root);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_full_disk_leaves_the_previous_save() {
        // /dev/full takes nothing: writing a save into it fails like a full disk.
        let Ok(full) = std::fs::OpenOptions::new().write(true).open("/dev/full") else { return };
        drop(full);
        let root = crate::save_file::tests::folder("save-full");
        let key = "FullDiskMap";
        let first = plain_save(key);
        write_as(&root, key, &first).unwrap();
        let before = slot_bytes(&root, key).unwrap();
        let mut tmp = file(&root, key).into_os_string();
        tmp.push(".tmp");
        std::os::unix::fs::symlink("/dev/full", &tmp).unwrap();
        let mut second = first.clone();
        second.round += 1;
        assert!(write_as(&root, key, &second).is_err());
        assert_eq!(slot_bytes(&root, key).unwrap(), before);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn files_are_written_atomically_and_removed() {
        let root = std::env::temp_dir().join(format!("rrbtd6-saves-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let g = fresh();
        let s = snapshot(&g, "MonkeyMeadow", "CHIMPS", Some("Quincy"), "fp");
        assert_eq!((s.map_difficulty.as_str(), s.mode_name.as_str()), ("Hard", "Clicks"));
        write(&root, &s).unwrap();
        assert_eq!(std::fs::read_dir(dir(&root)).unwrap().count(), 1, "no temporary file left");
        assert_eq!(load(&root, "MonkeyMeadow"), Some(s));
        remove(&root, "MonkeyMeadow");
        assert_eq!(load(&root, "MonkeyMeadow"), None);
        let _ = std::fs::remove_dir_all(&root);
    }
}
