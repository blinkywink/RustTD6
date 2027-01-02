// SimRecorder: a MelonLoader mod that plays one scripted scenario in the real BTD6 and records the
// simulation frame by frame, so the clone can be compared against it (tools/mod/README.md).
//
// Reads <game>/UserData/SimRecorder/scenario.json, starts that map from the main menu, places the
// towers, starts the round and, every Simulation.Simulate, writes the state to
// <game>/UserData/SimRecorder/<name>.rec. Quits the game when done.
using System;
using MelonLoader.NativeUtils;
using Il2CppInterop.Common;
using System.Runtime.InteropServices;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.Json;
using HarmonyLib;
using Il2CppAssets.Scripts;
using Il2CppAssets.Scripts.Simulation;
using Il2CppAssets.Scripts.Simulation.Bloons;
using Il2CppAssets.Scripts.Simulation.Towers;
using Il2CppAssets.Scripts.Simulation.Towers.Projectiles;
using Il2CppAssets.Scripts.Simulation.Towers.Weapons;
using Il2CppAssets.Scripts.Unity;
using Il2CppAssets.Scripts.Unity.UI_New;
using Il2CppAssets.Scripts.Unity.UI_New.InGame;
using Il2CppInterop.Runtime;
using MelonLoader;
using UnityEngine;

[assembly: MelonInfo(typeof(SimRecorder.Recorder), "SimRecorder", "1.0.0", "rrbtd6")]
[assembly: MelonGame("Ninja Kiwi", "BloonsTD6")]
[assembly: MelonGame("Ninja Kiwi", "BloonsTD6-Epic")]

namespace SimRecorder;

public class TowerSpec
{
    /// Co-op (Scenario.coop_players): the player (0-3) who places it and so owns it.
    public int owner { get; set; } = 0;
    /// Co-op: the player who presses Sell (-1: the owner).
    public int sell_by { get; set; } = -1;
    public string id { get; set; } = "DartMonkey";
    public float x { get; set; }
    public float y { get; set; }
    /// Targeting mode to set after placing ("First", "Last", "Close", "Strong"); empty keeps the default.
    public string target { get; set; } = "";
    /// A hero's level, set after placing (Hero.UpgradeToLevel); 0 keeps the level it is placed at.
    public int level { get; set; } = 0;
    /// Camo priority on (TargetCamo.prioritiseCamo on the tower's attacks).
    public bool camo { get; set; } = false;
    /// The Desperado's bounty hunter toggle on (TargetDesperado.prioritiseMarked on the tower's attacks).
    public bool marked { get; set; } = false;
    /// Throws with the left hand (the Boomerang's "UseLeftHand" tower-menu action, FlipFollowPath).
    public bool flip { get; set; } = false;
    /// Target point for TargetSelectedPoint attacks (Mortar, Dartling, Skywarden...): [x, y];
    /// empty keeps the default. Set again after each upgrade.
    public List<float> point { get; set; } = new();
    /// Upgrades bought between recorded frames: after frame `frame`, path `path` (0-2); a path
    /// already at tier 5 with the paragon's towers placed buys the paragon.
    public List<UpgradeSpec> upgrades { get; set; } = new();
    /// Target mode changes and bounty hunter presses during the recording.
    public List<SetSpec> sets { get; set; } = new();
    /// Placed between recorded frames instead of at the start: after frame `place_frame`
    /// (InputManager.CreateTowerAt, as at the start; -1 = at the start). List such towers last
    /// (the upgrade indices count placed towers in creation order).
    public int place_frame { get; set; } = -1;
    /// Beast Handler merges (the TSM "MergeButton" / "MergeButtonSecond" input): after frame
    /// `frame`, this handler's leash slot `slot` beast goes into handler `into` (both counted among
    /// the placed towers that aren't sub-towers, in creation order).
    public List<MergeSpec> merges { get; set; } = new();
    /// Sold between recorded frames: after frame `sell_frame` (UnityToSimulation.SellTower, the
    /// sell button's call), counted among the placed non-sub towers in creation order at that
    /// time; -1 never.
    public int sell_frame { get; set; } = -1;
    /// Placed at a round's start instead of a frame: after the first recorded frame whose round
    /// (the F line's, GetCurrentRound + 1 = the round number the game shows) is >= `place_round`;
    /// 0 never. Written to the body as "# place k frame" when done (the harness reads it anywhere).
    public int place_round { get; set; } = 0;
    /// Sold at a round's start (as place_round); 0 never. Always this spec's own tower; written as
    /// "# sell <its index among the non-sub towers then> frame" when done.
    public int sell_round { get; set; } = 0;
    /// This tower's own abilities, each after its frame or at its round's start (AbilitySpec);
    /// always this spec's tower. Each use writes "# tability <non-sub index> <ability model name>
    /// <frame> <force 0/1> <ok>" (the harness activates that tower's ability after the frame).
    public List<AbilitySpec> abilities { get; set; } = new();
    /// Placed through the game's own placement check: InputManager.CreateTowerAt with
    /// ignorePlacementChecks false (param_7 = 0: CanPlaceTowerAt(pos, model, .., isTryPlacing 1) first,
    /// VERIFIED-DECOMP @0x1812c6880), at the start, place_frame or place_round. Writes
    /// "# checked k frame ok cash C" (frame -1: at the start); refused, "# refused k" (never forced:
    /// forcePlace leaves it out), so the harness leaves that tower out too.
    public bool @checked { get; set; } = false;
}

/// A tower-menu change between recorded frames, after frame `frame`, on this spec's own tower: its target
/// mode (a TargetType id, for one only there later: "SniperParagonElite") and / or a press of the
/// Desperado's bounty hunter button, and / or a press of any other tower-menu button by its
/// TSMButton buttonId ("Deposit": a bank's or the Bloonscrapper's; "DrainingBeamToggle": the Wizard
/// Paragon's mana). Writes "# set <k> <frame> target <id> <ok>" / "... marked 1 <ok>" / "... press <id> <ok>" /
/// "... patrol x1,y1;x2,y2 <ok>" (two Patrol Points, game coordinates: ApplyTargetTypeData on the
/// current TargetType, so give `target` "PatrolPoints" in the same or an earlier set).
public class SetSpec
{
    public int frame { get; set; }
    public string target { get; set; } = "";
    public bool marked { get; set; } = false;
    public string press { get; set; } = "";
    public List<List<float>> patrol { get; set; } = new();
}

public class UpgradeSpec
{
    public int by { get; set; } = -1;
    public int frame { get; set; }
    public int path { get; set; }
    /// > 0: bought at that round's start instead of at `frame` (see TowerSpec.place_round), on this
    /// spec's own tower; written as "# upgrade <non-sub index then> path frame" when done.
    public int round { get; set; } = 0;
}

/// One tower's ability (TowerSpec.abilities): after recorded frame `frame` (-1: not by frame) or
/// at round `round`'s start (> 0), the `index`-th of this tower's abilities (UnityToSimulation
/// .GetAllAbilities' order, this tower's only), or the first whose model name contains `name`
/// when given. `force`: Ability.Activate(true), cooldown ignored (as Scenario.ability); false:
/// only when IsReady and CanUseAbility, then Activate(false) (as ability_auto).
/// Scenario.select: the tower menu opened for scenario tower `tower` (the tower standing nearest its x,y: a merged
/// Paragon too) at recorded frame `frame`, as a click would (InputManager.SetSelected), and closed at `close`
/// (InputManager.CancelSelection; default frame + 120). UI only. With shot_after >= 0 a screenshot
/// <name>_select_<tower>_<frame>.png that many recorded frames after it opens (default 30).
public class SelectSpec
{
    public int tower { get; set; }
    public int frame { get; set; }
    public int close { get; set; } = -1;
    public int shot_after { get; set; } = 30;
}

public class AbilitySpec
{
    public int by { get; set; } = -1;
    public int frame { get; set; } = -1;
    public int round { get; set; } = 0;
    public int index { get; set; } = 0;
    public string name { get; set; } = "";
    public bool force { get; set; } = true;
    /// A targeted use (Portable Lake Pro's Hovercraft: DoorGunner picks up a tower, Deploy drops it
    /// at a point): `target` = another spec tower (its index in `towers`, -1 none) and/or `point`
    /// [x, y] (game coordinates) go into a CustomInputData (objectIdValue = that tower's Id,
    /// vector2Value = the point) and the bridge's UnityToSimulation.ApplyAbilityCustomInputData, the
    /// input-data action, whose _Impl calls Ability.ApplyCustomInputData then ActivateAbility
    /// (VERIFIED-DECOMP @0x1807d3930); `force` is not used. Writes "# tabilityat <non-sub index>
    /// <model> <frame> <target's non-sub index or -1> <x> <y> <ok>", ok = activationsThisGame went up.
    public int target { get; set; } = -1;
    public List<float> point { get; set; } = new();
    /// With `target` / `point`: do the game UI's own checks first and send nothing when they refuse,
    /// as a player's click there does nothing. The target must be in the ability's CIData
    /// validTowerIds (Ability.GetCustomInputData: RedeployCIData / OverclockCIData / DoorGunnerCIData /
    /// BloodSacrificeCIData / TechBotCIData / BeastHandlerCIData; RedeployInput.CursorDown
    /// @0x180e0b1c0 selects only a listed tower). With a target and a point (Support Chinook's
    /// Redeploy), the point must pass the drop's placement check: RedeployInput.Update
    /// (@0x180e0b860) enters placement mode with a Duplicate of the tower's model with AreaType ice (4)
    /// and waterMermonkey (6) removed (ArrayExt Remove @0x181aad5e0) and isPrimedForRedeploy set, the
    /// picked tower's own Id ignored; InputManager.TryPlace (@0x180dbe8f0) -> UnityToSimulation
    /// .CanPlaceTowerAt -> TowerPlacementSuccess (@0x180e0b730) -> ApplyCustomInputData(tower Id, point).
    /// Always written (ui or not): "# tabilityat_ui <non-sub index> <model> <frame> valid <0/1/-> place
    /// <0/1/-> list <the valid towers' non-sub indices, comma-separated, or ->", and with `ui` and a
    /// refusal "# tabilityat_refused <non-sub index> <model> <frame>" instead of the input.
    public bool ui { get; set; } = false;
    /// A multi-point input (the Ace Paragon's Carpet Bomb line, [[x1, y1], [x2, y2]] in game
    /// coordinates), sent before the activation as ParagonCarpetBombSelectMultiPoint
    /// .OnValidPositionCursorUp (@0x180e056b0) does: UnityToSimulation.ApplyTargetTypeData(tower's
    /// TargetType, points) then SetAbilityCustomInputData(tower, ability, vector2ValueArr = points)
    /// (_Impl @0x1807e4ce0: Ability.ApplyCustomInputData, no activation; CarpetBombAbility keeps them as
    /// TargetLocations). The activation then runs as usual (`force`). Writes "# tabilitypoints
    /// <non-sub index> <model> <frame> x1,y1;x2,y2;...". (The game UI needs as many points as the
    /// model's count; not checked here.)
    public List<List<float>> points { get; set; } = new();
}

/// A map interaction after recorded frame `frame` (Scenario.map_actions). The map's candidates are
/// listed at the start as "# mapitem ..." header lines.
/// kind "click": the `index`-th OnClickHandler whose GameObject is named `name` gets OnActivate(inputId),
/// as OnSceneHit does when the player's tap passes its click count / lock (VERIFIED-DECOMP
/// OnClickHandler.OnActivate @0x1805244a0: onActivated(inputId, gameObject) -> InteractableClick.OnClick
/// @0x181827c00 -> UnityToSimulation.InteractableClicked(inputId, gameObject.name) -> Map.InteractableClicked
/// -> OnInteractableClicked -> InteractableClickTrigger). A `name` that is an InteractableClickSequence's
/// GameObject (InteractableClickSequence) activates each handler of its `sequence` in order instead (the
/// sequence sends its GameObject name when complete, @0x181827310). A handler that is `locked` is skipped (a tap does nothing).
/// kind "buy": a gizmo named `name` (Map.gizmos, MapGizmoModel.name: Workshop power core / reverse motor,
/// Tricky Tracks trains, Dark Dungeons statue) -> UnityToSimulation.OnInteractWithGizmo(inputId, gizmo);
/// else the `index`-th RemoveableModel / RegenRemovableModel named `name` in the map model: the player's
/// click at its position (Simulation.GetSelection(position, 20), InputManager.CursorUp's radius
/// @0x1843efc48) -> UnityToSimulation.SellRemoveable / SellRegenRemovable(inputId, it).
/// kind "theme" / "sell": the `index`-th live tower whose baseId is `name` (a map-made tower: Dark
/// Dungeons' DungeonStatue): its TSM theme button (PerformTsmThemeAction) / its sell button
/// (InGame.SellTower); see MapActions.TowerAction.
/// kind "select": the player's tap at `point` without buying: InputManager.CursorUp (@0x180db73c0)
/// takes UnityToSimulation.GetSelection(cursorPositionWorld, 20) and InputManager.SetSelected(it),
/// which opens the selection menu (a removeable's purchase popup). "# mapselect frame type".
/// kind "press": the visible Button whose GameObject is named `name` (the `index`-th; with a "/": whose path ends so), its onClick as
/// a click; "# mappress name frame found interactable" (not found: the button list as list_buttons).
/// kind "panel": the obstacle purchase popup, RemovablePanel (UI_New.InGame.Removables, shown by
/// OnSelectionChanged @0x180e57c70 for the selected MapInteractable): `name` "confirm" / "cancel"
/// presses its confirmBtn / cancelBtn (onClick -> OnConfirmClicked @0x180e575f0: the interactable's
/// purchase with the player's input id, then the selection cleared; OnCancelClicked @0x180e57420).
/// "# mappanel name frame shown costTxt interactable path".
/// kind "online_look": couch co-op's HUD as an online match shows it (UiCoopManager.coopPlayer on, couchPlayers off).
/// kind "list_buttons": every active Button, "# button frame interactable path x y w h" (screen rect).
public class MapActionSpec
{
    public int frame { get; set; } = 0;
    public string kind { get; set; } = "click";
    public string name { get; set; } = "";
    public int index { get; set; } = 0;
    /// buy: the player's click point [x, y] (game coordinates) for a removeable / regen instead of its
    /// model's position brought to the ground (y - z / tan 60: Cracked's rock model (-22.2, 58.9, 100)
    /// -> (-22.2, 1.2), the centroid of its area). Map.GetDistanceFromRemovable /
    /// GetDistanceFromRegenRemovable (@0x181298cb0 / @0x181298b70) test the linked areas with
    /// AreaModel.IsPointInside, so any point inside the area selects it.
    public List<float> point { get; set; } = new();
    /// press: screenshots <name>_press_<button>_<ms>.png this many real seconds after the press. A menu the button opens can
    /// stop the game's frames (a hero's level screen does), so these don't count them.
    public List<double> shots { get; set; } = new();
    /// press: the menu the button opened is closed again (MenuManager.CloseCurrentMenu) once its shots are taken.
    public bool close { get; set; } = false;
}

public class MergeSpec
{
    public int frame { get; set; }
    public int into { get; set; }
    public int slot { get; set; }
}

/// A Power used at a frame (UnityToSimulation.ActivatePower at the point, game coordinates).
public class PowerSpec
{
    public string id { get; set; } = "";
    public int frame { get; set; } = 0;
    public float x { get; set; } = 0;
    public float y { get; set; } = 0;
}

/// A Geraldo shop item bought at a frame (UnityToSimulation.PurchaseGeraldoItem: the player's input
/// id, the point in game coordinates, the GameModel's GeraldoItemModel by name; a Geraldo must be placed).
public class GeraldoSpec
{
    public string item { get; set; } = "";
    public int frame { get; set; } = 0;
    public float x { get; set; } = 0;
    public float y { get; set; } = 0;
}

public class SpawnSend
{
    public int frame { get; set; }
    public string id { get; set; } = "";
    public int count { get; set; } = 1;
}

/// Co-op: player `from` sends `amount` cash to player `to` (players 0-3) after frame `frame`.
public class SendSpec
{
    public int frame { get; set; } = -1;
    public int round { get; set; } = 0;
    public int from { get; set; }
    public int to { get; set; } = 1;
    public double amount { get; set; }
}

/// One pointer step: after simulation frame `frame`, one step per InputManager.Update call. op: move, down, up,
/// rdown, rup (right button), shop (press tower's shop button), drag (that button's StartDragging), cancel
/// (CancelClicked), keydown / keyup (the hotkey bound to `key`, e.g. "q"). The point: map x, y, or sx, sy as fractions of the window (0,0 bottom left; over the shop).
public class PointerStep
{
    public int frame { get; set; } = 0;
    public string op { get; set; } = "move";
    public string tower { get; set; } = "";
    public string key { get; set; } = "";
    public float? x { get; set; }
    public float? y { get; set; }
    public float? sx { get; set; }
    public float? sy { get; set; }
}

public class Scenario
{
    /// The player's pointer played into the game's own input code (PointerPlay); the real mouse is not read.
    /// One "PTR ..." line per InputManager.Update while the steps run, and 30 after.
    public List<PointerStep> mouse_steps { get; set; } = new();
    /// 2-4: the game's own couch co-op (one game, no room; Coop below). 0: single player.
    public int coop_players { get; set; } = 0;
    public List<string> coop_heroes { get; set; } = new();
    public List<SendSpec> sends { get; set; } = new();
    public string name { get; set; } = "scenario";
    public string map { get; set; } = "Tutorial";
    public string difficulty { get; set; } = "Easy";
    public string mode { get; set; } = "Standard";
    public int round { get; set; } = 1;
    public int frames { get; set; } = 1800;
    public double cash { get; set; } = -1;
    public List<TowerSpec> towers { get; set; } = new();
    /// Powers used after their frame (as `ability`): "# power frame id x y".
    public List<PowerSpec> powers { get; set; } = new();
    /// Geraldo items bought after their frame: "# geraldo frame item x y".
    public List<GeraldoSpec> geraldo { get; set; } = new();
    /// Map interactions after their frame (MapActionSpec): clicks on map interactables and map
    /// purchases (removeables, RegenRemovables, gizmos), through the player's own path.
    public List<MapActionSpec> map_actions { get; set; } = new();
    /// The sound log ("SND frame kind args..."): every call of the simulation's and the menus' sound
    /// methods (SoundLog* patches). Nothing about what plays or the saved settings changes.
    public bool sound_log { get; set; } = false;
    public bool quit { get; set; } = true;
    public bool fast { get; set; } = true;
    /// A long recording past the last round: at the blocked victory, what the victory screen's
    /// Freeplay button does (VictoryScreen.FreeplayClick -> NetworkedUnityToSimulation
    /// .EnterFreeplay_Impl @0x18159d240: InGame.StartFreePlay, then Simulation.blockAutoPlay = true
    /// and matchJustWon = false, the bridge's allowFreeplay / allowContinueOrRestart cleared), then
    /// pressed on the next OnUpdate (outside Simulation.Simulate, as a click is), StartRound the update
    /// after; game time is unpaused if anything pauses it; a VictoryScreen that opens anyway is
    /// pressed (FreeplayClick) for 20 s. Writes "# freeplay frame" (the victory's frame) to the body.
    public bool freeplay { get; set; } = false;
    /// Monkey Knowledge: write every field where the game's modded tower models (Simulation.model,
    /// GameModel.CreateModded with this game's knowledge) differ from Game.instance.model's, to
    /// <name>.mkdump ("MD tower path base modded" / "MS tower path baseCount moddedCount").
    public bool mkdump { get; set; } = false;
    /// Play with the owner's acquired Monkey Knowledge even while the profile has it switched off
    /// (`ActiveKnowledgePatch`; the profile is never changed).
    public bool mk { get; set; } = false;
    /// With `mk`: the knowledge masks to play with (six hex masks, comma-separated, one per
    /// category; KnowledgeModel idx is the bit; tools/rec/mk_subset.py), instead of the owner's set.
    public string mk_masks { get; set; } = null;
    /// Monkey Knowledge by node: these KnowledgeModel names (GameModel.allKnowledge, case ignored)
    /// and no others; the masks are built from each model's category (the mask) and idx (the bit)
    /// and used as `mk_masks` (implies `mk`). An unknown name ends the run ("error: unknown
    /// knowledge"). The masks are in the "# knowledge" header as always.
    public List<string> mk_nodes { get; set; } = new();
    /// Towers by spec index: the frame-timed `upgrades` and `sell_frame` act on the tower that
    /// spec made (not the n-th tower in creation order), so several sells / upgrades after sells
    /// work. Each is then written to the body when done, as "# upgrade <non-sub index then> path
    /// frame" / "# sell <non-sub index then> frame" (no header lines for them). Round-timed
    /// actions and TowerSpec.abilities always work this way.
    public bool spec_index { get; set; } = false;
    /// A tower the placement UI refuses (CHIMPS: Banana Farm) is made by TowerManager.CreateTower.
    public bool forcePlace { get; set; } = true;
    /// A boss event game: BossType name (Bloonarius, Lych, Vortex, Dreadbloon, Phayze,
    /// Blastapopoulos), empty for none. InGameData.gameType = BossBloon with a BossGameData whose
    /// spawnRounds are BossGameData.DefaultSpawnRounds (Spawner.Init makes the BossBloonManager).
    public string boss { get; set; } = "";
    /// The spawner's end round (0-based; Simulation.GetEndRound), set before the header is written. Default for a
    /// boss scenario: 139, as the real boss events (BossBloonManager.OnRoundEnd @0x18128a6b0 loses the game when a
    /// round ends with the boss alive at or past it: on Medium, 59, every boss from tier 2 lost at its first round
    /// end). -1: the mode's own.
    public int end_round { get; set; } = -1;
    /// A Ninja Kiwi community map by its code (with "map": "CustomMap"), played as the Content
    /// Browser's Play does (MapEditorScreen.StartNewGame @0x180e9c070): the game's own download,
    /// PlayerContentManager.DownloadContentData(code, Map, false) (one CDN request for
    /// appdocs/11/es/maps/<code>, its DecompressAndDeserialise and CleanupMapModel), then
    /// InGameData.CreateNewInstance, SetupMapEditorPlayMode(customMapModel, mode, difficulty,
    /// challengeType, null) (@0x180e00f20: a default editor DailyChallengeModel carrying the map,
    /// gameType 0, subGameType 7), UI.LoadGame. The header gets " custom_map=<CODE>"; the map dump
    /// goes to CustomMap_<CODE>.map.
    public string custom_map { get; set; } = "";
    /// BTD6 Mod Maker mods to play with, by content code (share code; one version of a mod): the
    /// game's own download, PlayerContentManager.DownloadContentData(code, Mod, false), and its
    /// package put in InGameData.modPackage (+0xe8) before UI.LoadGame. RuntimeModService
    /// .ResolveRunMods (@0x18061b6f0) then plays exactly that package (`Whole`), not the Mod
    /// Manager's enabled list, when the Mod Manager is on and the game type allows mods (no boss
    /// games: RunsNoMods). One mod only (modPackage holds one). The header gets " btd6_mods=<CODE>".
    public List<string> btd6_mods { get; set; } = new();
    public bool boss_elite { get; set; } = false;
    /// Double Cash / Fast Track for the run (docs/dev/research/double-cash-fast-track.md): the
    /// profile's ProfileModel.inGameSettings.doubleCash / fastTrackActive set before the game
    /// loads (LoadGameEnumerator builds the PlayerInfo from them), put back once it has loaded.
    /// "# double_cash" / "# fast_track" give what the match has.
    public bool double_cash { get; set; } = false;
    public bool fast_track { get; set; } = false;
    /// "<doubleCash 0|1> <fastTrack 0|1>": the owner's own profile values, written to
    /// UserData/SimRecorder/profile_extras_owner.txt before the run (the values every run puts back).
    /// Normally empty (a missing file means both off).
    public string owner_profile_extras { get; set; } = "";
    /// The run's hero (a hero id, "Quincy"): ProfileModel.primaryHero for the run, which
    /// PlayerInfoExtensions.CreatePlayerInfo (58.2 @0x181493ea0) makes PlayerInfo.hero, which
    /// Simulation.DistributeInventory (@0x180bf03d0) -> StockStandardTowerInventory stocks: a hero
    /// that isn't it isn't in the TowerInventory, and CreateTowerAt refuses it mid-game
    /// (extras_fast_hero_late: "# place_check Quincy ... inventory False"). The owner's is put back
    /// as Double Cash / Fast Track are. "# profile_hero <hero> were <owner's>".
    public string hero { get; set; } = "";
    /// Every Pro power's upgrades unlocked for the run (default on): ProfileModel.powersProSaveData
    /// .dataByPower[id].unlockedTier (a KonFuze) set to 3, the max (PowersProDataHelper
    /// .IsMaxTierUnlockedForPowerPro 58.2 @0x1814539d0: unlockedTier > 2), so a Pro tower's tier
    /// 2-3 upgrades aren't refused ("PortableLakePro-100 -> PortableLakePro-100"). The owner's tiers
    /// are put back with Double Cash / Fast Track. "# profile_pro_unlock <id>:<was> ...".
    public bool pro_unlock { get; set; } = true;
    /// After this many recorded frames every ability is activated (Ability.Activate(true): cooldown
    /// ignored); -1 never.
    public int ability { get; set; } = -1;
    /// With `ability`: only abilities whose model name contains this (empty: all).
    public string ability_only { get; set; } = "";
    // Every frame (after it, as `ability`), Activate(false) on every ability: each goes off whenever
    // its cooldown allows (to record cooldown effects such as Submerge's).
    public bool ability_auto { get; set; }
    /// Recorded frames [first, last] to log the bloon grid's buckets for (GB lines).
    public int[] gridlog { get; set; }
    /// GameModel.randomSeed to start the simulation with (Simulation.Initialise seeds syncedRandom
    /// from it), to replay a recording's game; -1 leaves the game's own.
    public long seed { get; set; } = -1;
    /// Recorded frames [first, last] whose synced NextDouble draws (R d lines) also list their
    /// native callers (GameAssembly RVAs + 0x180000000).
    public int[] rstack { get; set; }
    /// Every draw of Simulation.unsyncedRandom (sounds, pop marks, turned effects) after the first frame: "RU kind value @callers".
    public bool unsynced_log { get; set; }
    /// Recorded frames [first, last] the whole-run probes (rotprobe, canhitmoab, pmprobe, bloonscale)
    /// write in; unset: every frame (tools/rec/make_detailed.py sets it with rstack and the other windows).
    public int[] detail { get; set; }
    /// >= 0: the round start waits until the first recorded frame's Simulation.time.elapsed (the F
    /// line's absolute frame) is this mod 60, the phase of FactoryFactory.Flush (every 60 frames, at 59
    /// mod 60): a re-record then plays the same game as the recording it repeats (open-issues "A
    /// re-record isn't the same game"). Give the old recording's first absolute frame (any value; only
    /// mod 60 counts). Writes "# start_elapsed <elapsed at the round start request> <wanted or -1>".
    public int start_phase { get; set; } = -1;
    /// Frames from the round start request to the first recorded frame (measured: start_elapsed to
    /// the first F line).
    public int start_gap { get; set; } = 1;
    public bool bloonfactory { get; set; }
    /// Effect capture (<name>.fx): every rendered frame while fx_from <= recorded frames <= fx_to,
    /// the camera and each active particle system (with its particles), sprite and TextMeshPro
    /// text whose hierarchy path contains one of fx_filter (all when empty). Use with fast false.
    public bool fx { get; set; } = false;
    public int fx_from { get; set; } = 0;
    public int fx_to { get; set; } = 600;
    public List<string> fx_filter { get; set; } = new();
    /// > 0: everything random in the picture repeats (class Visual): UnityEngine.Random seeded each drawn frame, and each
    /// particle system's own seed fixed by its prefab path, so two runs draw the same. With each shot the whole visual state
    /// at that moment goes to the .fx file (VT / VP / VA / VN lines).
    public int visual_seed { get; set; } = 0;
    /// The Full bundles' textures at any window size (the game takes the Half ones up to 1920 px wide; chosen once per launch,
    /// from the first scenario).
    public bool full_textures { get; set; } = false;
    /// At recorded frame lab_frame, every particle system whose path contains one of lab_filter (loaded prefabs) is copied,
    /// seeded with each of lab_seeds and stepped lab_steps times by 1/60 s, its particles and generator states written after
    /// each step (LB / LS lines): the truth for our own particles, no picture needed.
    public int lab_frame { get; set; } = -1;
    public List<string> lab_filter { get; set; } = new();
    public List<uint> lab_seeds { get; set; } = new() { 1, 2, 12345 };
    public int lab_steps { get; set; } = 30;
    /// Screenshots (<name>_<frame>.png) at these recorded frames.
    public List<int> shots { get; set; } = new();
    /// Pictures where something happens instead of at listed frames (added to `shots` as it does): frames after the first projectile
    /// made since recorded frame event_from (`event_fire`), and after the towers' first damage (`event_hit`: impact and pop).
    /// '# event fire|hit f'. The recording ends event_tail frames after the last of them (at `frames` at the latest).
    public List<int> event_fire { get; set; } = new();
    public List<int> event_hit { get; set; } = new();
    public int event_from { get; set; } = 5;
    public int event_tail { get; set; } = 10;
    /// Tower menus opened during the run (SelectSpec).
    public List<SelectSpec> select { get; set; } = new();
    /// The pause menu opened at this recorded frame (the game stops), a screenshot <name>_pause_<frame>.png
    /// pause_shot_delay real seconds later, and closed again pause_seconds after it opened (the game goes on).
    public int pause_frame { get; set; } = -1;
    /// false (default): the real mouse never reaches the simulation while the scenario sets up or records
    /// (SimCursorBlock); true lets it through, as before 2026-12-23.
    public bool real_cursor { get; set; } = false;
    /// Test of SimCursorBlock: from this frame on, the player's simulation InputManager.SetCursor(20, 20, active).
    public int cursor_test_frame { get; set; } = -1;
    /// A scripted pointer: [frame, x, y, active] entries (active 1 or 0), frame ascending; each holds from its
    /// recorded frame (F's second field) until the next entry. Before the first entry: no cursor (0, 0, 0).
    /// Set on the player's simulation InputManager before each frame and in place of every SetCursor
    /// (SimCursorBlock); the IN lines show it. With real_cursor the real mouse goes through instead.
    public List<List<double>> pointer { get; set; } = new();
    public double pause_shot_delay { get; set; } = 1;
    public double pause_seconds { get; set; } = 2.5;
    /// Screenshots (<name>_pre_<n>.png) while the map settles before the round starts, at these milliseconds after the simulation appeared.
    public List<int> pre_shots { get; set; } = new();
    /// Screenshot resolution multiple (ScreenCapture superSize): close detail without a camera zoom.
    public int shot_scale { get; set; } = 1;
    /// At recorded frame paragon_investment_frame, every Paragon's investmentInfo.totalInvestment
    /// becomes this and ParagonTower.UpdateDegree runs (its degree and display level); negative never.
    public double paragon_investment { get; set; } = -1;
    public int paragon_investment_frame { get; set; } = -1;
    /// Also each particle (ParticleSystem.GetParticles; off by default: suspected of crashing the
    /// game when the interop's Particle layout differs from the engine's).
    public bool fx_particles { get; set; } = false;
    /// [from, to] recorded frames: every active Renderer ("RD path type enabled visible material shader sortingLayer
    /// order bounds min max"), Canvas ("CV path renderMode sortingOrder enabled scale") and UI Graphic ("UG path type
    /// material color screen-rect") written to the .fx file each rendered frame in that range (2026-12-23: what
    /// covers part of a shot).
    public List<int> renderer_dump { get; set; } = new();
    /// [{frame, id, count}]: at that recorded frame `count` of the bloon `id` (a BloonModel id) are sent at once,
    /// all on the track start (UnityToSimulation.SpawnBloons, what the sandbox's send does), so they overlap
    /// (2026-12-23: MOAB layering for the visuals). '# spawn f id count' in the .rec. A picture aid: the sends
    /// change the game, so these recordings aren't for matching.
    public List<SpawnSend> spawn { get; set; } = new();
    /// The player's equipped cosmetics hidden from this game, in memory only (2026-12-23: pixel comparisons; the owner
    /// wants no Trophy Store items): CosmeticHelper.InternalGatherCosmetics (called by GetPlayerCosmetics @0x1813a23d0 in 58.2) gives an empty
    /// PlayerCosmeticInfo, which is what its own disablePlayerCosmetics=true path gives without a skin override (no
    /// selected tower skins, no InternalGatherCosmetics over the enabled Trophy Store items: bloon/MOAB asset changes,
    /// decals, pop FX, power asset changes, tower cosmetics). Nothing is unequipped and nothing is written; the
    /// profile lock stays. Default (null): on when the scenario takes shots. '# no_trophy ...' lists what was hidden.
    public bool? no_trophy { get; set; } = null;
    /// Trophy Store items this match shows (their ids, docs/dev/research/trophy-items.md) in place of the player's enabled ones, owned or
    /// not: only the id list handed to CosmeticHelper.InternalGatherCosmetics is replaced, in memory. Nothing is bought, claimed or equipped;
    /// only with the profile lock on. '# trophy ...' says what the game took of them; an id it doesn't know ends as "unknown". Wins over no_trophy.
    public List<string> trophy { get; set; } = new();
    /// The same for hero and tower skins: base tower id -> skin id (TowerCosmetics.fullSkin).
    public Dictionary<string, string> skins { get; set; } = new();
    /// A pop-up over the board stays open for the pictures (by default a scenario with shots closes it): what the game says when it
    /// refuses an obstacle's sale (state_*_towers).
    public bool keep_popups { get; set; } = false;
    /// Log every Targetting.CanHitMoab call (CM lines).
    public bool canhitmoab { get; set; } = false;
    /// "# cg" lines: each BloonModel's collisionGroup array pointer.
    public bool cgprobe { get; set; } = false;
    // PathManager.targets each frame: "PMT key bloonId distanceTraveled PercThroughMap".
    public bool pmprobe { get; set; } = false;
    /// Read-only: "TM tower id:priority ..." whenever a tower's mutator list (Mutable.mutators' order) differs from its last line.
    public bool towermuts { get; set; } = false;
    /// DroneIdle each frame (after it ran), in the detail window: "DI tower framesSinceValidTarget
    /// framesOutsideOfRange framesSinceIdleReposition currentIdleRepositionFrames inactiveFrames
    /// ignoreTargetingFrames mainAttack.HasValidTarget targetBloonId" (DroneIdle.Process @0x180d1dfd0).
    public bool droneidle { get; set; } = false;
    /// RotateToTarget.ApplyRotation probe (RP / RQ lines).
    public bool rotprobe { get; set; } = false;
    /// Read-only: log Attack.GetPathSegmentsInRangeFast's PathSegmentInRange flags between
    /// recorded frames segprobe_from..segprobe_to (SG lines).
    public bool segprobe { get; set; } = false;
    /// Read-only: map area changes and the tower re-check they run (AZ / ACP / AC lines).
    public bool areaprobe { get; set; } = false;
    /// Read-only: each bloon's scales and Radius every recorded frame (BS lines).
    public bool bloonscale { get; set; } = false;
    /// Read-only: at the start of recorded frames proclist_from..proclist_to, Simulation.process
    /// in order (PR lines: "PR index type id destroyed").
    public int proclist_from { get; set; } = -1;
    public int proclist_to { get; set; } = -1;
    public int segprobe_from { get; set; } = 0;
    public int segprobe_to { get; set; } = 0;
    /// "victory" / "defeat": at recorded frame end_frame open that end screen as InGame does
    /// (OnVictory: ShowVictoryScreen(GetVictorySceneName, GetVictoryScreenData); Lose:
    /// MenuManager.QueueMenu(GetDefeatSceneName, GetDefeatSceneData)) without their rewards,
    /// stats or saves, then screenshot it (<name>_end_<ms>.png) at end_shots seconds after.
    public string end { get; set; } = "";
    public int end_frame { get; set; } = 60;
    public List<double> end_shots { get; set; } = new() { 0.25, 0.5, 1, 2, 4 };
    /// Seconds after opening the end screen to press its Next button (SummaryScreen.OnNextClicked);
    /// negative never. Shots are timed from the open either way.
    public double end_next { get; set; } = -1;
    /// Defeat: the cause-of-defeat entries to show ([bloon id, damage], ...), in display order
    /// (BloonCauseOfDefeat.FinalizeDeath's: ascending damage, at most three).
    public List<List<string>> end_leaks { get; set; } = new();
    /// A menu to open from the main menu instead of playing (MenuManager.OpenMenu(menu, null)),
    /// screenshot (<name>_menu_<ms>.png) at menu_shots seconds after; no game is started.
    public string menu { get; set; } = "";
    /// The map and difficulty chosen before the menu opens (InGameData.Editable): ModeSelectUI shows no buttons without them.
    public string menu_map { get; set; } = "";
    public string menu_difficulty { get; set; } = "";
    public List<double> menu_shots { get; set; } = new() { 1, 2, 4 };
    /// Objects to press one second after the menu opens, by GameObject name (its Button's
    /// onClick, else its Toggle switched on), in order, half a second apart ("boss:<n>": a boss of the boss screen's list; "scroll:<name>:<y>": a list scrolled).
    public List<string> menu_clicks { get; set; } = new();
    /// Performance run: once `perf_after` frames are recorded (towers placed, upgrades and the
    /// paragon investment done), every patch of this mod comes off (each patched call crosses into
    /// managed code: with thousands of bloons that alone would slow the game), the frame cap and
    /// vsync go, and <name>.perf gets a line per rendered frame, CPU / RAM once a second and an FPS
    /// summary at the end (format: docs/dev/research/recording-rules.md "Perf file format").
    /// InGame.OnVictory / Lose stay blocked (re-patched alone; `freeplay` still continues).
    /// `perf_spawn` (a BloonModel id) x `perf_spawn_count` is sent at once
    /// (UnityToSimulation.SpawnBloons, what the sandbox's send does) `perf_spawn_frame` frames in;
    /// the run ends 60 frames after they are all popped, after `perf_frames` frames, or once the
    /// round shown reaches `perf_until_round` (> 0).
    public bool perf { get; set; } = false;
    public int perf_after { get; set; } = 150;
    public int perf_frames { get; set; } = 3000;
    public string perf_spawn { get; set; } = "";
    public int perf_spawn_count { get; set; } = 0;
    public int perf_spawn_frame { get; set; } = 60;
    public int perf_until_round { get; set; } = 0;
    /// Outside perf: end the recording once round `until_round` (as shown) is finished.
    public int until_round { get; set; } = 0;
    /// A full game: ends ("defeat: lives") once lives reach 0 (Lose is blocked, so it would sit there).
    public bool end_on_defeat { get; set; } = false;
    /// Lives kept at this (Simulation.SetHealth, past the soft cap); negative leaves them.
    public double lives { get; set; } = -1;
    /// Saved games (ground truth for RustTD6's save / load, docs/dev/research/saved-games.md). At
    /// recorded frame `save_exit` (> 0) the game is left as the pause menu's Home does
    /// (InGame.QuitToMainMenu): "# save_exit" plus a snapshot of the live state ("# save_exit_*"
    /// lines) and whether the profile holds a save for the map (ProfileModel.HasSavedMap; the save
    /// is the one InGame.RoundEnd -> CreateMapSave wrote at the last round end).
    public int save_exit { get; set; } = 0;
    /// Or (> 0): leave at the first recorded frame after round `save_exit_round` (as shown) has
    /// ended, i.e. right after its RoundEnd wrote the save (rounds start on their own here).
    public int save_exit_round { get; set; } = 0;
    /// With save_exit_round: leave this many recorded frames after that round's end instead (a
    /// mid-round exit: the save is still the round end's, the round's progress since is lost).
    public int save_exit_delay { get; set; } = 0;
    /// After save_exit: back on the main menu, re-enter the map as its Continue does
    /// (ContinueGamePanel.ContinueClicked, VERIFIED-DECOMP 58.2 @0x180f783d0: InGameData.Editable
    /// .selectedDifficulty / selectedMode / gameType from the save's mapDifficulty / modeName /
    /// gameType, then UI.LoadGame(null, null, save, ...); the save from ProfileModel.GetSavedMap, as
    /// ContinueGamePanel.Initialise @0x180f784b0). "# save_continue" when it is pressed, then the
    /// loaded state ("# save_loaded*" lines: every tower with its ability cooldowns) at the loaded
    /// game's first frame, and recording goes on (frame numbers keep counting) to `frames`. Spec
    /// actions that name towers (upgrades, abilities by spec) belong before save_exit: the loaded
    /// towers are new objects. false: the recording ends on the main menu ("ok: exited").
    public bool save_continue { get; set; } = true;
    /// With save_continue: after the snapshot, start the next round (the save is between rounds).
    public bool save_start_round { get; set; } = true;
    /// With btd6_mods and save_continue: false leaves the package out of InGameData.modPackage on
    /// the continue (as the game's own Continue, which sets only map/mode/difficulty/gameType:
    /// ContinueGamePanel.ContinueClicked @0x180f783d0), true puts it back (ModLoadGamePatch).
    /// save_mod_between/mid (true) never loaded, 2026-12-17; the _nopkg variants try false.
    public bool save_mod_package { get; set; } = true;
    /// "continue" / "restart": once lives reach 0, InGame.Lose runs (only in these scenarios; it
    /// removes the map's save and opens the DefeatScreen), then that screen's button is pressed as
    /// its confirmation popup's OK does: DefeatScreen.RunContinue (VERIFIED-DECOMP 58.2 @0x180b73400:
    /// the bridge's ContinueAction; ContinueClick @0x180b72100's Monkey Money popup is skipped, so
    /// nothing is spent) / DefeatScreen.RunRestart (@0x180b73440). "# defeat" with a snapshot
    /// ("# defeat_*"), "# defeat_<action>" when pressed, the state that follows ("# defeat_after*")
    /// once a simulation runs again, then recording goes on to `frames` (a restart's new match
    /// keeps the frame numbers counting).
    public string defeat_action { get; set; } = "";
}

/// Co-op through the game's couch co-op: InGameData.SetupCouchCoop, new Btd6CoopGameCouch and
/// UI.LoadGame, as CouchHeroSelectUI.OnNext (58.2 @0x180d84bf0) does. No network. The scenario's
/// players are 0-3, the game's input ids 1-4.
static class Coop
{
    internal static bool On => Recorder.Sc != null && Recorder.Sc.coop_players > 1;
    internal static int Players => Recorder.Sc.coop_players;
    // The game's own errors into our log: an exception in the loading coroutine leaves the loading screen up, "stuck", without a word.
    internal static bool LogHooked;
    static UnityEngine.Application.LogCallback logHook;
    internal static void HookLog()
    {
        LogHooked = true;
        logHook = new Action<string, string, UnityEngine.LogType>((m, st, t) =>
        {
            if (t == UnityEngine.LogType.Exception || t == UnityEngine.LogType.Error) MelonLogger.Msg($"game {t}: {m} | {(st ?? "").Replace("\n", " < ")}");
        });
        UnityEngine.Application.add_logMessageReceived(logHook);
    }
    /// The input id that acts for scenario player `p`; in single player the game's own.
    internal static int Input(int p) => On ? p + 1 : InGame.instance.bridge.GetInputId();
    /// GetCash's index for player `p`; -1 (the game's only one) in single player.
    internal static double CashOf(Simulation sim, int p) => sim.GetCash(On ? p + 1 : -1);
    /// The recording's "cash": every player's together.
    internal static double Total(Simulation sim)
    {
        if (!On) return sim.GetCash(-1);
        double all = 0;
        for (int p = 0; p < Players; p++) all += sim.GetCash(p + 1);
        return all;
    }
    internal static string Each(Simulation sim) =>
        string.Join(" ", Enumerable.Range(0, Players).Select(p => sim.GetCash(p + 1).ToString("R", CultureInfo.InvariantCulture)));
    static string Hero(int p) => p < Recorder.Sc.coop_heroes.Count ? Recorder.Sc.coop_heroes[p] : "Quincy";

    /// InGame's listeners to the simulation's messages throw for player 2 (their HUD has no lists of its own: CashChanged,
    /// TowerCreated), inside Simulation.CallCallbacks, so every frame of the simulation broke off there: these are the screen's
    /// alone, their errors stay with them, each named once in the log.
    static bool guarded;
    static readonly HashSet<string> guardTold = new();
    static Exception GuardFinalizer(Exception __exception, System.Reflection.MethodBase __originalMethod)
    {
        if (__exception != null && On)
        {
            if (guardTold.Add(__originalMethod.Name)) MelonLogger.Msg($"SimRecorder couch co-op: InGame.{__originalMethod.Name} failed, its display only: {__exception.Message.Split('\n')[0]}");
            return null;
        }
        return __exception;
    }
    static void Guard()
    {
        if (guarded) return;
        guarded = true;
        var h = new HarmonyLib.Harmony("SimRecorder.CoopGuard");
        var fin = new HarmonyMethod(typeof(Coop).GetMethod(nameof(GuardFinalizer), System.Reflection.BindingFlags.Static | System.Reflection.BindingFlags.NonPublic));
        foreach (var n in new[] { "CashChanged", "TowerCreated", "TowerUpgraded", "TowerDestroyed", "UpdateLeaks", "XpChanged" })
        {
            var m = typeof(InGame).GetMethods().Where(x => x.Name == n).ToArray();
            foreach (var x in m)
                try { h.Patch(x, finalizer: fin); } catch (Exception e) { MelonLogger.Msg($"SimRecorder couch co-op: no guard on {n}: {e.Message}"); }
        }
    }

    internal static void Load()
    {
        Guard();
        var sc = Recorder.Sc;
        var d = InGameData.Editable;
        d.SetupCouchCoop(sc.coop_players);
        d.selectedMap = sc.map;
        d.selectedDifficulty = sc.difficulty;
        d.selectedMode = sc.mode;
        // (The map screen sets the division when the map is picked.)
        d.coopDivisionType = Il2CppAssets.Scripts.Data.GameData.Instance.mapSet.GetMapDetails(sc.map).coopMapDivisionType;
        var players = d.couchCoopData.players;
        for (int i = 0; i < players.Length; i++)
        {
            var p = players[i];
            p.inputId = i + 1;
            p.isParticipating = i < sc.coop_players;
            p.hero = Hero(i);
            p.skin = Hero(i);
            players[i] = p;
        }
        var game = new Il2CppAssets.Scripts.Unity.Network.Btd6CoopGameCouch(d.couchCoopData);
        MelonLogger.Msg($"SimRecorder couch co-op: {sc.coop_players} players, {players.Length} slots, division {d.coopDivisionType}");
        UI.instance.LoadGame(game.Cast<Il2CppAssets.Scripts.Unity.Network.Btd6CoopGame>(), null, null, false, false);
    }

    /// "# coop n", each player's hero and each listed tower's owner: the replay acts as them.
    internal static void Header(TextWriter w)
    {
        var sc = Recorder.Sc;
        // (A boss game says DEFAULT, which is the map's own.)
        var div = InGameData.CurrentGame?.coopDivisionType.ToString();
        if (div == null || div == "DEFAULT") div = Il2CppAssets.Scripts.Data.GameData.Instance.mapSet.GetMapDetails(sc.map).coopMapDivisionType.ToString();
        w.WriteLine($"# coop {sc.coop_players} division {div}");
        w.WriteLine("# coop_heroes " + string.Join(" ", Enumerable.Range(0, Players).Select(Hero)));
        for (int k = 0; k < sc.towers.Count; k++) w.WriteLine($"# coop_owner {k} {sc.towers[k].owner}");
    }

    internal static void Sends(Simulation sim, int f, Func<int, string, bool> roundHit)
    {
        if (!On) return;
        for (int q = 0; q < Recorder.Sc.sends.Count; q++)
        {
            var send = Recorder.Sc.sends[q];
            if (!(send.round > 0 ? roundHit(send.round, "send " + q) : send.frame == f)) continue;
            string before = Each(sim);
            InGame.instance.bridge.SendCash(send.from + 1, send.to + 1, send.amount);
            Recorder.Out?.WriteLine($"# send {send.from} {send.to} {send.amount.ToString("R", CultureInfo.InvariantCulture)} {f}");
            MelonLogger.Msg($"SimRecorder send {send.amount} from {send.from} to {send.to} at frame {f}: {before} -> {Each(sim)}");
        }
    }
}

/// Couch co-op gives every player the local profile's Monkey Knowledge; a scenario without
/// knowledge plays without it.
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Unity.Network.PlayerInfoExtensions), "CreatePlayerInfo")]
static class CoopKnowledgePatch
{
    static void Postfix(Il2CppAssets.Scripts.Models.PlayerInfo __result)
    {
        if (!Coop.On) return;
        MelonLogger.Msg($"SimRecorder couch co-op: a player's knowledge, {__result?.requestedMods?.Count ?? -1} mods{(Recorder.Sc.mk ? "" : " cleared")}");
        if (!Recorder.Sc.mk) __result?.requestedMods?.Clear();
    }
}

/// The game's couch co-op copies player 1's HUD halves to the other players' contexts (InGame.Initialise
/// 58.2 @0x180df4ce0, step after the menus) before it has loaded the HUD (step 0xf fills player 1's alone), so
/// InputManager.Init @0x180dbb060 (hudLeft/hudRight's Button.onClick) throws for player 2 and the match never
/// starts. The same copy again, once the HUD is there. UI only.
[HarmonyPatch(typeof(InputManager), "Init")]
static class CoopHudPatch
{
    static void Prefix(InputManager __instance, InGame ig)
    {
        if (!Coop.On) return;
        var c = __instance.playerContext?.context;
        var one = ig?.PlayerOne?.context;
        if (c == null || one == null) { MelonLogger.Msg("SimRecorder couch co-op: InputManager.Init without a player context"); return; }
        MelonLogger.Msg($"SimRecorder couch co-op: player {c.playerIndex} input {c.inputId} hudLeft {c.hudLeft != null} hudRight {c.hudRight != null}; player 1's {one.hudLeft != null} {one.hudRight != null}");
        if (c.hudLeft == null) c.hudLeft = one.hudLeft;
        if (c.hudRight == null) c.hudRight = one.hudRight;
    }
}

public class Recorder : MelonMod
{
    static string coopSplit = "";
    /// TargetSelectedPoint(OrDefault).SetTargetPosition on every point supplier of the tower.
    /// Each tower's last "TM" line (Sc.towermuts).
    public static readonly System.Collections.Generic.Dictionary<string, string> TowerMuts = new();
    public static void SetPoint(Tower tw, TowerSpec spec, int k)
    {
        if (spec.point.Count != 2) return;
        var pos = new Il2CppAssets.Scripts.Simulation.SMath.Vector3(spec.point[0], spec.point[1], 0);
        var abs = tw.attackBehaviorsInDependants.list;
        int n = 0;
        for (int j = 0; j < abs.Count; j++)
        {
            var a = abs[j]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.TargetSelectedPoint>();
            if (a != null) { a.SetTargetPosition(pos, true); n++; continue; }
            var b = abs[j]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.TargetSelectedPointOrDefault>();
            if (b != null) { b.SetTargetPosition(pos, true); n++; }
        }
        MelonLogger.Msg($"tower {k} point {spec.point[0]},{spec.point[1]} on {n} suppliers");
    }

    internal static Scenario Sc;
    internal static bool NoTrophy => Sc != null && !ShowTrophy && (Sc.no_trophy ?? Sc.shots.Count + Sc.event_fire.Count + Sc.event_hit.Count > 0);
    internal static string CosmeticNote = "";
    internal static bool ShowTrophy => Sc != null && Sc.trophy.Count + Sc.skins.Count > 0;
    /// Set at the blocked victory of a `freeplay` scenario: the next frame starts the next round.
    internal static bool FreeplayKick;
    /// Freeplay entered (once per game); frames left to press a VictoryScreen's Freeplay button.
    internal static bool FreeplayEntered;
    internal static int FreeplayWatch;
    /// Set at the blocked victory: the Freeplay button's sequence runs on the next OnUpdate, outside
    /// Simulation.Simulate (the button is pressed between frames, never inside RoundEnd's OnVictory).
    internal static bool FreeplayPending;
    /// No-progress watchdog: a recording whose frame count stays put this many real seconds ends
    /// with "# end error: stuck" (diagnostics in the log) so one hang can't stall a batch.
    const float StuckSeconds = 60f;
    internal static int SimCalls;
    static int stuckFrame = -1;
    static float stuckSince;
    /// Spec index -> Tower.Id.Id of the tower that spec placed (start or late placement).
    internal static readonly Dictionary<int, int> SpecIds = new();
    /// Round-timed actions already done ("p k", "s k", "u k j", "a k j").
    internal static readonly HashSet<string> RoundDone = new();
    /// Result checks for queued bridge actions (ActivateAbility, SellRemoveable, OnInteractWithGizmo,
    /// InteractableClicked run when the simulation takes its input queue, after the call returns):
    /// each runs at the first SpecActions with Recorded >= due.
    internal static readonly List<(int due, Action act)> Later = new();

    /// The recorder's placement: InputManager.CreateTowerAt(pos, model, Invalid, insta false,
    /// ignoreInventoryChecks true, ignorePlacementChecks = !t.checked, editor false, -1, deductCash
    /// false, -1). (Unchecked or checked, it refuses when cash < cost: not an insta/editor tower.)
    internal static bool PlaceAt(Simulation sim, TowerSpec t, Il2CppAssets.Scripts.Models.Towers.TowerModel model)
    {
        int input = Coop.Input(t.owner);
        bool ok = sim.GetInputManager(input).CreateTowerAt(new Il2CppAssets.Scripts.Simulation.SMath.Vector2(t.x, t.y), model, ObjectId.Invalid, false, true, !t.@checked, false, -1, false, -1);
        if (!ok && model != null)
        {
            // What InputManager.CreateTowerAt (@0x1812c1180) checks besides CanPlaceTowerAt: the player's
            // TowerInventory.HasInventory(model) (a hero not in the inventory is refused) and the cash.
            string inv = "?";
            try { inv = sim.GetTowerInventory(input)?.HasInventory(model).ToString() ?? "none"; } catch (Exception e) { inv = "err:" + e.GetType().Name; }
            Out?.WriteLine($"# place_check {t.id} {Recorded} inventory {inv} cash {Coop.CashOf(sim, t.owner)} cost {model.cost} hero {(model.IsHero() ? 1 : 0)}");
            MelonLogger.Msg($"SimRecorder placement {t.id} at {t.x},{t.y} frame {Recorded}: CreateTowerAt false; inventory {inv}, cash {Coop.CashOf(sim, t.owner)}, cost {model.cost}");
        }
        return ok;
    }

    /// A checked placement's "# checked k frame ok cash C" line (null for an unchecked one).
    internal static string CheckedLine(Simulation sim, int k, TowerSpec t, int frame, bool ok)
    {
        if (!t.@checked) return null;
        var line = $"# checked {k} {frame} {(ok ? 1 : 0)} cash {Coop.CashOf(sim, t.owner)}";
        MelonLogger.Msg($"SimRecorder checked placement {t.id} at {t.x},{t.y} frame {frame}: {(ok ? "accepted" : "refused")}, cash {Coop.CashOf(sim, t.owner)}");
        return line;
    }

    /// A spec id's TowerModel in this match's model. "X-000" is the base tower, whose model is
    /// named "X" (GetTowerFromId("DartMonkey-000") is null: CreateTowerAt(null) threw the
    /// NullReferenceException that ended every x_int_* / lg_* / rt_* scenario with a 0-0-0 tower
    /// at the start, and a late 0-0-0 placement was silently skipped).
    internal static Il2CppAssets.Scripts.Models.Towers.TowerModel ModelFor(Simulation sim, string id)
    {
        var m = sim.model.GetTowerFromId(id);
        if (m == null && id.EndsWith("-000")) m = sim.model.GetTowerFromId(id.Substring(0, id.Length - 4));
        if (m == null) MelonLogger.Error($"SimRecorder: no tower model {id}");
        return m;
    }

    internal static List<Tower> AllTowers(Simulation sim)
    {
        var l = sim.factory.GetFactory<Tower>().up.list;
        var r = new List<Tower>();
        for (int j = 0; j < l.Count; j++)
        {
            var tw = l[j];
            if (tw != null && !tw.IsDestroyed) r.Add(tw);
        }
        return r;
    }

    /// The placed towers that aren't sub-towers, in creation order (what "# sell" / "# upgrade" /
    /// "# merge" indices count, in the harness too).
    internal static List<Tower> Mains(Simulation sim)
    {
        var r = new List<Tower>();
        foreach (var tw in AllTowers(sim))
            if (tw.towerModel != null && !tw.towerModel.isSubTower) r.Add(tw);
        return r;
    }

    /// AbilitySpec.ui: the ability's CIData validTowerIds (null for an ability without a tower
    /// list): ("1"/"0" whether `target` is listed, or "-" with no target or no list; the listed
    /// towers' non-sub indices, or "-").
    internal static (string, string) UiValidTargets(Simulation sim, Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Abilities.Ability ab, Tower target)
    {
        var cid = ab.GetCustomInputData();
        if (cid == null) return ("-", "-");
        Il2CppSystem.Collections.Generic.List<ObjectId> ids = null;
        var r = cid.TryCast<Il2CppAssets.Scripts.Models.Towers.RedeployCIData>();
        if (r != null) ids = r.validTowerIds;
        var o = cid.TryCast<Il2CppAssets.Scripts.Models.Towers.OverclockCIData>();
        if (o != null) ids = o.validTowerIds;
        var d = cid.TryCast<Il2CppAssets.Scripts.Models.Towers.DoorGunnerCIData>();
        if (d != null) ids = d.validTowerIds;
        var b = cid.TryCast<Il2CppAssets.Scripts.Models.Towers.BloodSacrificeCIData>();
        if (b != null) ids = b.validTowerIds;
        var t = cid.TryCast<Il2CppAssets.Scripts.Models.Towers.TechBotCIData>();
        if (t != null) ids = t.validTowerIds;
        var h = cid.TryCast<Il2CppAssets.Scripts.Models.Towers.BeastHandlerCIData>();
        if (h != null) ids = h.validTowerIds;
        if (ids == null) return ("-", "-");
        var mains = Mains(sim);
        var parts = new List<string>();
        bool hit = false;
        for (int i = 0; i < ids.Count; i++)
        {
            int id = ids[i].Id;
            if (target != null && target.Id.Id == id) hit = true;
            int k = -1;
            for (int j = 0; j < mains.Count; j++) if (mains[j].Id.Id == id) { k = j; break; }
            parts.Add(k >= 0 ? k.ToString() : "id" + id);
        }
        return (target == null ? "-" : hit ? "1" : "0", parts.Count == 0 ? "-" : string.Join(",", parts));
    }

    /// AbilitySpec.ui: Support Chinook's drop check (see AbilitySpec.ui): CanPlaceTowerAt with a
    /// Duplicate of the picked tower's model, AreaType ice / waterMermonkey removed,
    /// isPrimedForRedeploy set, the tower itself ignored.
    internal static bool UiCanDrop(Tower tw, float x, float y)
    {
        if (tw == null) return false;
        var bridge = InGame.instance.bridge;
        var pm = tw.towerModel.Clone().Cast<Il2CppAssets.Scripts.Models.Towers.TowerModel>();
        var keep = new List<Il2CppAssets.Scripts.Models.Map.AreaType>();
        foreach (var at in pm.areaTypes)
            if (at != Il2CppAssets.Scripts.Models.Map.AreaType.ice && at != Il2CppAssets.Scripts.Models.Map.AreaType.waterMermonkey) keep.Add(at);
        pm.areaTypes = keep.ToArray();
        pm.isPrimedForRedeploy = true;
        return bridge.CanPlaceTowerAt(new UnityEngine.Vector2(x, y), pm, bridge.GetInputId(), tw.Id);
    }

    internal static int MainIndex(Simulation sim, Tower tw)
    {
        var m = Mains(sim);
        for (int i = 0; i < m.Count; i++)
            if (m[i].Id.Id == tw.Id.Id) return i;
        return -1;
    }

    internal static HashSet<int> TowerIds(Simulation sim)
    {
        var s = new HashSet<int>();
        foreach (var tw in AllTowers(sim)) s.Add(tw.Id.Id);
        return s;
    }

    /// Spec k's tower: the first new non-sub tower since `before`.
    internal static bool Remember(Simulation sim, int k, HashSet<int> before)
    {
        foreach (var tw in AllTowers(sim))
            if (!before.Contains(tw.Id.Id) && tw.towerModel != null && !tw.towerModel.isSubTower)
            {
                SpecIds[k] = tw.Id.Id;
                return true;
            }
        return false;
    }

    internal static Tower SpecTower(Simulation sim, int k)
    {
        if (!SpecIds.TryGetValue(k, out var id)) return null;
        foreach (var tw in AllTowers(sim))
            if (tw.Id.Id == id) return tw;
        return null;
    }

    /// The `knowledge` masks for Scenario.mk_nodes, from GameModel.allKnowledge.
    internal static string MasksOf(List<string> nodes)
    {
        var all = Game.instance.model.allKnowledge;
        var m = new ulong[6];
        foreach (var n in nodes)
        {
            Il2CppAssets.Scripts.Models.Knowledge.KnowledgeModel km = null;
            for (int i = 0; all != null && i < all.Length && km == null; i++)
                if (all[i] != null && string.Equals(all[i].name, n.Trim(), StringComparison.OrdinalIgnoreCase)) km = all[i];
            if (km == null) throw new Exception("unknown knowledge " + n);
            int c = (int)km.category;
            if (c < 0 || c >= m.Length || km.idx < 0 || km.idx > 63) throw new Exception($"knowledge {n}: category {c} idx {km.idx}");
            m[c] |= 1UL << km.idx;
            MelonLogger.Msg($"knowledge {km.name}: category {c} idx {km.idx}");
        }
        return string.Join(",", m.Select(x => x.ToString("x")));
    }
    /// The masks `mk` plays with: Scenario.mk_masks, else the owner's whole acquired set.
    internal static ulong[] ExpectedMasks()
    {
        if (!string.IsNullOrEmpty(Sc?.mk_masks))
            return System.Array.ConvertAll(Sc.mk_masks.Split(','), x => System.Convert.ToUInt64(x.Trim(), 16));
        return new ulong[] { 0xffffffff, 0x3fffffff, 0x3fffff, 0x1fffff, 0x1fff, 0x7fff };
    }
    /// Set once the mode is picked: ActiveKnowledgePatch replaces only the in-game knowledge.
    /// Scenario.detail: inside its window (or no window).
    internal static bool InDetail => Sc?.detail == null || Sc.detail.Length < 2 || (Recorded >= Sc.detail[0] && Recorded <= Sc.detail[1]);
    internal static bool MkArmed;
    internal static StreamWriter Out;
    internal static System.Collections.Generic.List<string> PreLines = new();
    public static System.Collections.Generic.List<string> LastAreas = new System.Collections.Generic.List<string>();
    internal static StreamWriter FxOut;
    /// `# herolevel` lines made while placing, written with the header.
    internal static readonly List<string> HeroLevelLines = new();
    static readonly HashSet<int> shotTaken = new();
    static readonly HashSet<int> spawnDone = new();
    static readonly HashSet<string> uiDone = new();
    internal static readonly HashSet<string> weaponNamed = new();
    /// Objects numbered as they are first seen (TM / TW / TZ lines), and each line's last text.
    internal static readonly Dictionary<IntPtr, int> ptrNos = new();
    /// TC lines: a tower's abilities.
    internal static List<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Abilities.Ability> TowerAbilities(Simulation sim, int id)
    {
        var r = new List<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Abilities.Ability>();
        var all = InGame.instance.bridge.GetAllAbilities(InGame.instance.bridge.GetInputId(), true);
        for (int q = 0; all != null && q < all.Count; q++)
            if (all[q]?.ability?.tower != null && all[q].ability.tower.Id.Id == id) r.Add(all[q].ability);
        return r;
    }
    /// TC lines: each ability's cooldown at the frame before.
    internal static readonly Dictionary<IntPtr, float> cdLast = new();
    internal static readonly Dictionary<string, string> lastText = new();
    internal static int PtrNo(IntPtr p) => p == IntPtr.Zero ? -1 : ptrNos.TryGetValue(p, out var n) ? n : ptrNos[p] = ptrNos.Count;
    internal static bool Changed(string key, string text)
    {
        if (lastText.TryGetValue(key, out var o) && o == text) return false;
        lastText[key] = text;
        return true;
    }
    internal static int Recorded;
    static int phase, wait;
    /// Scenario.save_exit / defeat_action progress (phases 10-12).
    static bool saveExited, defeatSeen;
    /// save_exit: the pause menu is opened on purpose (NoPauseMenuPatch lets it through).
    internal static bool AllowPause;
    static IntPtr loadSim;
    static int loadWait;
    static double loadHealth;
    static int saveExitAt = -1;
    static IntPtr defeatSim;
    /// Setting up or recording a scenario (phases 1 and 2): no pause menu then (NoPauseMenuPatch).
    internal static bool Running => Sc != null && (phase == 1 || phase == 2);
    /// spec_index upgrades asked for, judged after the next frame: (tower id, model before, index, path, frame, check id).
    internal static readonly List<(int id, string before, int mi, int path, int f, int cid)> UpgradeChecks = new();
    /// The game's own answer per check id: the bridge callback's bool (UnityToSimulation.UpgradeTower_Impl,
    /// decomp 58.2 @0x1807e7320: true only when TowerManager.CanUpgradeTower passed and UpgradeTower ran).
    internal static readonly Dictionary<int, bool> UpgradeAnswers = new();
    internal static int upgradeCid;
    internal static void JudgeUpgrades(Simulation sim)
    {
        if (UpgradeChecks.Count == 0) return;
        foreach (var c in UpgradeChecks)
        {
            // (By the game's answer: two upgrades of one tower in one frame both had the same model
            // before, so the second, refused for cash, was judged done by the first's new model,
            // 2026-12-24 cov_cash_01. The model is only the fallback when no answer came.)
            bool done;
            if (UpgradeAnswers.TryGetValue(c.cid, out var ans)) done = ans;
            else
            {
                string now = null;
                foreach (var tw in AllTowers(sim)) if (tw.Id.Id == c.id && !tw.IsDestroyed) now = tw.towerModel.name;
                done = now != c.before;
                Out?.WriteLine($"# upgrade_noanswer {c.mi} {c.path} {c.f}");
            }
            if (done) Out?.WriteLine($"# upgrade {c.mi} {c.path} {c.f}");
            else Out?.WriteLine($"# upgrade_refused {c.mi} {c.path} {c.f} {c.before.Replace(' ', '_')}");
        }
        UpgradeChecks.Clear();
        UpgradeAnswers.Clear();
    }
    /// The simulation phase 1 is settling on, and since when (real seconds): a custom map's game
    /// replaces its first simulation after the scene loads, and with an unlimited frame rate the
    /// 180-frame settle took 0.4 s (custommap_zmywrov_bomb_040: towers placed into the first one,
    /// ids 31 / 54, none in the recording).
    static IntPtr settleSim;
    static float settleSince;
    /// Phase 2's first frame checks the placed towers are still in the simulation.
    static bool checkPlaced;
    /// PropsCreatedPatch: the map's props are in (custom maps place only after).
    internal static bool PropsCreated;
    internal static float PropsCreatedAt;
    static string dir;
    static readonly HashSet<int> preShotsDone = new();
    static bool menu, pressed;
    // Scenario.custom_map: the game's download task while it runs.
    static Il2CppSystem.Threading.Tasks.Task<Il2CppAssets.Scripts.Models.ContentBrowser.IContentBrowserData> customTask;
    static Il2CppSystem.Threading.Tasks.Task<Il2CppAssets.Scripts.Models.ContentBrowser.IContentBrowserData> modTask;
    static int modWait;
    /// The scenario's btd6_mods package (ModLoadGamePatch puts it in InGameData.modPackage).
    internal static Il2CppAssets.Scripts.Unity.GameEditor.Modding.ModPackageModel ModPackage;
    static int shots;
    /// Batch mode (record.sh RECORD_BATCH): no scenario.json, but UserData/SimRecorder/batch/*.json,
    /// played in name order in one launch. Each file is deleted once its recording is done; the next
    /// starts from the main menu (InGame.QuitToMainMenu) with the per-scenario state reset.
    static bool batch;
    static float phaseWaitSince = -1f;
    static bool phaseMissed;
    static string batchFile;
    /// UserData/SimRecorder/speed.txt (record.sh RECORD_SPEED): TimeManager.replayTimeScaleMultiplier
    /// while recording (TimeManager.Update @0x180c09810: Time.timeScale = replayTimeScaleMultiplier x
    /// fast forward scale, clamped) and no frame cap. The simulation's own steps are unchanged; the
    /// recorder's timed actions run inside Simulation.Simulate by recorded frame.
    static double Speed = 1;

    public override void OnSceneWasInitialized(int buildIndex, string sceneName)
    {
        LoggerInstance.Msg($"scene {buildIndex} {sceneName}");
        if (sceneName == "MainMenuUi") menu = true;
        if (sceneName == "LoadingUI") pressed = true;
        if (sceneName == "DefeatUI" && phase == 2 && string.IsNullOrEmpty(Sc.end)) Done("defeat");
        // A won game (OnVictory blocked) still opens the rewards scene (insta monkey reward) and
        // pauses the game until the stuck check fires 60 s later: end the recording there.
        if (sceneName == "RewardsUI" && phase == 2 && string.IsNullOrEmpty(Sc.end) && !Sc.freeplay) Done("victory");
    }

    public override void OnInitializeMelon()
    {
        dir = Path.Combine(MelonLoader.Utils.MelonEnvironment.UserDataDirectory, "SimRecorder");
        Directory.CreateDirectory(dir);
        var path = Path.Combine(dir, "scenario.json");
        // A capture launch without a scenario (menus, screenshots): UserData/SimRecorder/profile_lock.txt.
        var marker = Path.Combine(dir, "profile_lock.txt");
        string src = File.Exists(path) ? path : NextBatchFile();
        batch = !File.Exists(path) && src != null;
        bool capture = src == null && File.Exists(marker);
        if (src == null && !capture)
        {
            LoggerInstance.Msg("no scenario.json; idle");
            phase = -1;
            return;
        }
        if (capture) src = marker;
        // Only a file made for this launch counts (record.sh / pc_game.sh write it right before): an older one is
        // left behind by a crash, and the owner's next game must save as normal.
        var age = ProfileLock.AgeMinutes(src);
        if (age >= ProfileLock.MaxAgeMinutes)
        {
            LoggerInstance.Msg($"{Path.GetFileName(src)} is {age:F0} minutes old (left behind?): idle, the profile saves as normal");
            batch = false;
            phase = -1;
            return;
        }
        // From here on the owner's profile is never written in this process (ProfileLock); quit when that can't be
        // made sure of, before the menu and any match (the saves are already skipped by then).
        if (!ProfileLock.Start(HarmonyInstance, dir))
        {
            LoggerInstance.Error("SimRecorder: profile lock not in place: no scenario, quitting before any match");
            batch = false;
            phase = -1;
            Application.Quit();
            return;
        }
        if (capture)
        {
            LoggerInstance.Msg($"profile_lock.txt ({age:F1} minutes old): a capture launch, the profile is not saved; no scenario");
            phase = -1;
            return;
        }
        try
        {
            var sp = Path.Combine(dir, "speed.txt");
            if (File.Exists(sp)) Speed = Math.Max(1, double.Parse(File.ReadAllText(sp).Trim(), CultureInfo.InvariantCulture));
        }
        catch (Exception e) { LoggerInstance.Msg("speed.txt: " + e.Message); }
        if (batch)
        {
            batchFile = NextBatchFile();
            Sc = JsonSerializer.Deserialize<Scenario>(File.ReadAllText(batchFile));
        }
        else
            Sc = JsonSerializer.Deserialize<Scenario>(File.ReadAllText(path));
        // (The size is chosen as things load, so once per launch: for a whole batch as soon as one of its scenes takes pictures. Only the first
        // scene's own word counted before, and the eight shot_* sets of 2026-12-29 came out with the Half bundles.)
        if (Sc.full_textures || Sc.shots.Count > 0 || batch && Directory.GetFiles(Path.Combine(dir, "batch"), "*.json").Any(PicturesIn))
        {
            var full = new Il2CppSystem.Nullable<Il2CppAssets.Scripts.Unity.Display.AssetScale>(Il2CppAssets.Scripts.Unity.Display.AssetScale.Full);
            Il2CppAssets.Scripts.Unity.Display.DeviceScaleCheck.deviceScale = full;
            Il2CppAssets.Scripts.Unity.Display.DeviceScaleCheck.desiredDeviceScale = full;
            LoggerInstance.Msg($"full textures: {Il2CppAssets.Scripts.Unity.Display.DeviceScaleCheck.DeviceScale}");
        }
        // Keep simulating while the window is in the background.
        Application.runInBackground = true;
        // Recording runs are silent (user's rule): AudioListener.volume is runtime only, the player's
        // saved BTD6 audio settings stay as they are. Not when idle (no scenario.json): normal play.
        AudioListener.volume = 0f;
        LoggerInstance.Msg($"scenario {Sc.name}: {Sc.map} {Sc.difficulty} round {Sc.round}, {Sc.towers.Count} towers, {Sc.frames} frames" + (batch ? " (batch)" : "") + (Speed > 1 ? $" speed {Speed}" : ""));
    }

    static bool PicturesIn(string file)
    {
        try { var s = JsonSerializer.Deserialize<Scenario>(File.ReadAllText(file)); return s.full_textures || s.shots.Count > 0; }
        catch (Exception) { return false; }
    }

    static string NextBatchFile()
    {
        var bd = Path.Combine(dir, "batch");
        if (!Directory.Exists(bd)) return null;
        var files = Directory.GetFiles(bd, "*.json");
        if (files.Length == 0) return null;
        Array.Sort(files, StringComparer.Ordinal);
        return files[0];
    }

    // The next batch scenario: everything one recording leaves behind goes, as a fresh launch has it.
    void ResetForNext()
    {
        if (Time.captureDeltaTime != 0f) Time.captureDeltaTime = 0f;
        FreeplayKick = false;
        FreeplayEntered = false;
        FreeplayWatch = 0;
        FreeplayPending = false;
        stuckFrame = -1;
        customTask = null;
        modTask = null;
        modWait = 0;
        ModPackage = null;
        SpecIds.Clear();
        checkPlaced = false;
        PropsCreated = false;
        saveExited = false;
        AllowPause = false;
        loadSim = IntPtr.Zero;
        saveExitAt = -1;
        defeatSeen = false;
        defeatSim = IntPtr.Zero;
        RoundDone.Clear();
        Later.Clear();
        MkArmed = false;
        Recorded = 0;
        PreLines.Clear();
        LastAreas.Clear();
        HeroLevelLines.Clear();
        shotTaken.Clear();
        spawnDone.Clear();
        CosmeticNote = "";
        UpgradeChecks.Clear(); UpgradeAnswers.Clear();
        uiDone.Clear();
        weaponNamed.Clear(); ptrNos.Clear(); lastText.Clear(); cdLast.Clear();
        stageFailed.Clear();
        stageStarted.Clear();
        probe = true;
        baked = null;
        ending = false;
        shots = 0;
        perfStarted = perfSpawned = false;
        perfFrames = perfEmpty = 0;
        ZoneProbe.Done = false;
        HitStack.Count = 0;
        SimulatePatch.Reset();
        SyncedRandomLog.Reset();
        Il2CppAssets.Scripts.Simulation.TimeManager.FastForwardActive = false;
    }

    // Phase 40: out of the finished game to the main menu; phase 41: once there, the next scenario.
    void BatchStep()
    {
        if (phase == 40)
        {
            if (++wait < 30) return;
            menu = false;
            pressed = true;
            var ig = InGame.instance;
            if (ig != null)
            {
                var q = typeof(InGame).GetMethod("QuitToMainMenu");
                var ps = q.GetParameters();
                var args = new object[ps.Length];
                for (int k = 0; k < ps.Length; k++)
                    args[k] = ps[k].HasDefaultValue ? ps[k].DefaultValue : (ps[k].ParameterType.IsValueType ? Activator.CreateInstance(ps[k].ParameterType) : null);
                LoggerInstance.Msg("batch: QuitToMainMenu(" + string.Join(", ", ps.Select(x => x.ParameterType.Name)) + ")");
                // A throw here is logged as a batch line, not a second scenario result (Done already ran).
                try { q.Invoke(ig, args); }
                catch (Exception e) { LoggerInstance.Msg("batch: QuitToMainMenu threw " + (e.InnerException ?? e).GetType().Name + ": " + (e.InnerException ?? e).Message.Split('\n')[0]); }
            }
            phase = 41;
            wait = 0;
            return;
        }
        if (++wait > 60 * 120) { LoggerInstance.Msg("batch: no main menu; quitting"); Application.Quit(); phase = -1; return; }
        if (!menu || InGame.instance != null) return;
        ResetForNext();
        batchFile = NextBatchFile();
        if (batchFile == null) { Application.Quit(); phase = -1; return; }
        Sc = JsonSerializer.Deserialize<Scenario>(File.ReadAllText(batchFile));
        LoggerInstance.Msg($"scenario {Sc.name}: {Sc.map} {Sc.difficulty} round {Sc.round}, {Sc.towers.Count} towers, {Sc.frames} frames (batch)" + (Speed > 1 ? $" speed {Speed}" : ""));
        phase = 0;
        // (phase 0 waits 900 frames on the menu after a launch; the menu has settled by now.)
        wait = 600;
    }

    public override void OnUpdate()
    {
        if (phase < 0) return;
        Application.runInBackground = true;
        if (AudioListener.volume != 0f) AudioListener.volume = 0f;
        try
        {
            Step();
        }
        catch (Exception e)
        {
            LoggerInstance.Error("SimRecorder: " + e);
            // (The stack also to <name>.err: Latest.log is overwritten by the next launch.)
            try { File.WriteAllText(Path.Combine(dir, (Sc?.name ?? "scenario") + ".err"), e.ToString()); } catch (Exception) { }
            Done("error: " + e.GetType().Name + ": " + e.Message + " @ " + (e.StackTrace ?? "").Split('\n').FirstOrDefault()?.Trim());
        }
    }

    void Step()
    {
        if (phase >= 40) { BatchStep(); return; }
        if (Sc != null && Sc.visual_seed > 0 && phase >= 1) Stage("visual seeds", () => Visual.Seed(Sc.visual_seed, phase == 2 ? Recorded : 0));
        // A scene with shots: each drawn frame is 1/60 s of game time (Time.captureDeltaTime), as the simulation's own
        // step, so particles and animations advance as at 60 fps however long a frame with a PNG save takes
        // (2026-12-24: Super Monkey's 0.1 s hand blur lived one picture). Back to 0 when the scene ends.
        if (phase == 2 && Sc.shots.Count + Sc.event_fire.Count + Sc.event_hit.Count > 0 && !Sc.perf && Time.captureDeltaTime != 1f / 60f)
        {
            Time.captureDeltaTime = 1f / 60f;
            LoggerInstance.Msg($"SimRecorder: captureDeltaTime 1/60 (shots) at recorded frame {Recorded}");
            Out?.WriteLine($"# capture_dt 1/60 {Recorded}");
        }
        if (phase == 2 && Sc.visual_seed > 0 && !uiDone.Contains("visual_restart") && Visual.Hold()) return;
        if (phase == 2 && Sc.visual_seed > 0) { if (uiDone.Add("visual_restart")) Stage("visual restart", () => Visual.Restart(HarmonyInstance, Out)); else Visual.Tick(); }
        else Visual.Clock = -1f;
        if (phase == 2 && Speed > 1 && !Sc.fx && !Sc.perf && Sc.mouse_steps.Count == 0)
        {
            Il2CppAssets.Scripts.Simulation.TimeManager.replayTimeScaleMultiplier = Speed;
            if (QualitySettings.vSyncCount != 0) QualitySettings.vSyncCount = 0;
            if (Application.targetFrameRate != -1) Application.targetFrameRate = -1;
        }
        // While waiting, a picture of the game's frame every 20 s (UserData/SimRecorder/wait_N.png).
        if (phase < 2 && Time.frameCount % 1200 == 0 && shots++ < 30)
        {
            // What's on screen: active objects named like popups / panels.
            var names = new List<string>();
            foreach (var t in UnityEngine.Object.FindObjectsOfType<RectTransform>())
            {
                var n = t.gameObject.name;
                if (t.gameObject.activeInHierarchy && (n.Contains("Popup") || n.Contains("Panel") || n.Contains("Screen")) && names.Count < 40)
                    names.Add(n);
            }
            LoggerInstance.Msg("on screen: " + string.Join(", ", names));
        }
        if (phase == 2 && !ending && Sc != null)
        {
            float now = Time.realtimeSinceStartup;
            // (A perf run's patches are off: Recorded stops; its rendered frames count instead.)
            int progress = perfStarted ? perfFrames : Recorded;
            if (progress != stuckFrame) { stuckFrame = progress; stuckSince = now; }
            else if (now - stuckSince > StuckSeconds)
            {
                LogStuck();
                Done("error: stuck");
                return;
            }
        }
        // A couch co-op game opens with a first-time panel that pauses it (the profile lock keeps the game
        // from remembering it was seen): its button.
        if (Coop.On && !Coop.LogHooked)
        {
            try { Coop.HookLog(); } catch (Exception e) { LoggerInstance.Msg("log hook: " + e.Message); }
        }
        if (Coop.On && InGame.instance != null && Time.frameCount % 60 == 0)
        {
            var panel = UnityEngine.GameObject.Find("FirstTimePanel(Clone)");
            var ok = panel != null && panel.activeInHierarchy ? panel.GetComponentsInChildren<UnityEngine.UI.Button>().FirstOrDefault(x => x.interactable && x.gameObject.activeInHierarchy) : null;
            if (ok != null) { LoggerInstance.Msg("first-time panel in the game: pressing " + ok.gameObject.name); ok.onClick.Invoke(); }
        }
        switch (phase)
        {
            case 0: // main menu up? Press Play on the title screen until it is.
                // The mod loader's startup popup (and similar notices) wait for Continue / OK.
                if (!menu && Time.frameCount % 120 == 0)
                {
                    foreach (var btn in UnityEngine.Object.FindObjectsOfType<UnityEngine.UI.Button>())
                    {
                        if (!btn.gameObject.activeInHierarchy || !btn.interactable) continue;
                        var label = btn.GetComponentInChildren<Il2CppTMPro.TMP_Text>();
                        var text = label == null ? "" : label.text.Trim().ToLowerInvariant();
                        if (text == "continue" || text == "ok")
                        {
                            LoggerInstance.Msg($"pressing '{label.text}' ({btn.gameObject.name})");
                            btn.onClick.Invoke();
                        }
                    }
                }
                if (!menu && ++wait % 180 == 0 && !pressed)
                {
                    var title = UnityEngine.Object.FindObjectOfType<Il2CppAssets.Scripts.Unity.Scenes.TitleScreen>();
                    if (title != null)
                    {
                        LoggerInstance.Msg("title screen: Play");
                        title.OnPlayButtonClicked();
                    }
                }
                // A mode's "first time" intro panel left over the main menu (a scenario that quit in
                // its first second, before the game it opened had loaded): the menu never counts as
                // ready under it. In a game it is harmless and stays untouched (InGame.instance set).
                if (Time.frameCount % 120 == 0 && InGame.instance == null)
                {
                    var ftp = UnityEngine.GameObject.Find("FirstTimePanel(Clone)");
                    if (ftp != null && ftp.activeInHierarchy)
                    {
                        var b = ftp.GetComponentsInChildren<UnityEngine.UI.Button>().FirstOrDefault(x => x.interactable && x.gameObject.activeInHierarchy);
                        LoggerInstance.Msg("first-time panel over the menu: " + (b != null ? "pressing " + b.gameObject.name : "hiding it"));
                        if (b != null) b.onClick.Invoke(); else ftp.SetActive(false);
                    }
                }
                if (!menu) return;
                if (UI.instance == null || InGame.instance != null || Game.instance == null || Game.instance.model == null) return;
                var mm = Il2CppAssets.Scripts.Unity.Menu.MenuManager.instance;
                if (mm == null || mm.IsTransitioning) return;
                // Main menu announcements (Frontier Legends etc.): their own Close buttons.
                if (Time.frameCount % 60 == 0) ClosePopups();
                if (++wait < 900) return;
                if (!string.IsNullOrEmpty(Sc.menu))
                {
                    Out = new StreamWriter(Path.Combine(dir, Sc.name + ".rec"), false, new UTF8Encoding(false));
                    if (Sc.sound_log) SoundLog.Patch(HarmonyInstance);
                    Out.WriteLine("# SimRecorder " + Sc.name + " menu=" + Sc.menu);
                    LoggerInstance.Msg("opening " + Sc.menu);
                    if (Sc.menu_map != "") InGameData.Editable.selectedMap = Sc.menu_map;
                    if (Sc.menu_difficulty != "") InGameData.Editable.selectedDifficulty = Sc.menu_difficulty;
                    mm.OpenMenu(Sc.menu, null, false);
                    phase = 30;
                    MelonCoroutines.Start(MenuShots());
                    return;
                }
                // A map given by any case (an export key such as "intheloop"): the game's own id.
                try
                {
                    var items = Il2CppAssets.Scripts.Data.GameData.Instance.mapSet.Maps.items;
                    for (int k = 0; items != null && k < items.Length; k++)
                        if (items[k] != null && string.Equals(items[k].id, Sc.map, StringComparison.OrdinalIgnoreCase)) { Sc.map = items[k].id; break; }
                }
                catch (Exception e) { LoggerInstance.Msg("map id lookup: " + e.Message); }
                // Before any load (mods, custom maps, bosses too): the scenario's Double Cash / Fast Track.
                SetProfileExtras();
                if (Sc.btd6_mods != null && Sc.btd6_mods.Count > 0 && ModPackage == null)
                {
                    if (Sc.btd6_mods.Count > 1) { Done("error: btd6_mods: one mod per recording (InGameData.modPackage holds one package)"); return; }
                    if (!string.IsNullOrEmpty(Sc.boss) || !string.IsNullOrEmpty(Sc.custom_map)) { Done("error: btd6_mods: not with boss or custom_map"); return; }
                    var code = Sc.btd6_mods[0].Trim();
                    if (modTask == null)
                    {
                        try
                        {
                            var ctT = typeof(Il2CppNinjaKiwi.GUTS.Models.ContentBrowser.ContentType);
                            var ct = (Il2CppNinjaKiwi.GUTS.Models.ContentBrowser.ContentType)Enum.Parse(ctT, "Mod", true);
                            LoggerInstance.Msg($"btd6 mod {code}: downloading (ContentType {ct})");
                            modTask = Il2CppAssets.Scripts.Unity.UI_New.ChallengeEditor.PlayerContentManager.DownloadContentData(code, ct, false);
                            modWait = 0;
                        }
                        catch (Exception e) { Done("error: btd6 mod download: " + e.Message); return; }
                    }
                    if (!modTask.IsCompleted)
                    {
                        if (++modWait % 600 == 0) LoggerInstance.Msg($"btd6 mod {code}: still downloading");
                        if (modWait > 60 * 90) Done("error: btd6 mod download timed out");
                        return;
                    }
                    if (modTask.IsFaulted || modTask.IsCanceled) { Done("error: btd6 mod download failed: " + (modTask.Exception?.ToString() ?? "canceled").Split('\n')[0]); return; }
                    try
                    {
                        var data = modTask.Result;
                        ModPackage = data?.TryCast<Il2CppAssets.Scripts.Models.ContentBrowser.ModContentModel>()?.modPackage
                            ?? data?.TryCast<Il2CppAssets.Scripts.Unity.GameEditor.Modding.ModPackageModel>();
                        if (ModPackage == null) { Done($"error: btd6 mod {code}: no package ({(data == null ? "null" : data.Cast<Il2CppSystem.Object>().GetIl2CppType().Name)})"); return; }
                        LoggerInstance.Msg($"btd6 mod {code}: package ({data.Cast<Il2CppSystem.Object>().GetIl2CppType().Name})");
                    }
                    catch (Exception e) { Done("error: btd6 mod package: " + e); return; }
                }
                if (!string.IsNullOrEmpty(Sc.custom_map))
                {
                    try
                    {
                        var ctT = typeof(Il2CppNinjaKiwi.GUTS.Models.ContentBrowser.ContentType);
                        var ct = (Il2CppNinjaKiwi.GUTS.Models.ContentBrowser.ContentType)Enum.Parse(ctT, "Map", true);
                        LoggerInstance.Msg($"custom map {Sc.custom_map}: downloading (ContentType {ct}; names {string.Join(",", Enum.GetNames(ctT))})");
                        customTask = Il2CppAssets.Scripts.Unity.UI_New.ChallengeEditor.PlayerContentManager.DownloadContentData(Sc.custom_map, ct, false);
                    }
                    catch (Exception e) { Done("error: custom map download: " + e.Message); return; }
                    phase = 6;
                    wait = 0;
                    break;
                }
                if (!string.IsNullOrEmpty(Sc.boss))
                {
                    // A boss event game as BossEventScreenPlayPanel.StartNewSinglePlayerGame (@0x1809be890)
                    // starts one: InGameData.CreateNewInstance, SetupBoss(eventId, bossType, elite,
                    // ranked, spawnRounds, DailyChallengeModel, scoringType) (@0x180a9c010), UI.LoadGame.
                    // The event's DailyChallengeModel comes from the server; here
                    // DailyChallengeModel.CreateDefaultEditorModel (every tower, no limits) with the
                    // scenario's map, difficulty and mode.
                    try
                    {
                        var bt = SetupBossGame(Sc.map, Sc.difficulty, Sc.mode);
                        // (With several players: InGameData.SetupCouchCoop, VERIFIED-DECOMP 58.2 @0x180dffe00, only sets couchCoopData.)
                        if (Sc.coop_players > 1)
                        {
                            if (Sc.coop_players > 4 || Sc.mk) { Done("error: coop takes 2-4 players, without knowledge"); return; }
                            LoggerInstance.Msg($"boss game: {bt} elite {Sc.boss_elite}, {Sc.coop_players} players");
                            Coop.Load();
                            phase = 1;
                            wait = 0;
                            break;
                        }
                        var load = typeof(UI).GetMethod("LoadGame");
                        var lps = load.GetParameters();
                        LoggerInstance.Msg("LoadGame(" + string.Join(", ", lps.Select(x => x.ParameterType.Name + " " + x.Name)) + ")");
                        var largs = new object[lps.Length];
                        for (int k = 0; k < lps.Length; k++)
                        {
                            var t = lps[k].ParameterType;
                            // (StartNewSinglePlayerGame passes 0, 0, 0, false, true, 0.)
                            largs[k] = t == typeof(bool) ? (object)(k == 4) : (t.IsValueType ? Activator.CreateInstance(t) : null);
                        }
                        LoggerInstance.Msg($"boss game: {bt} elite {Sc.boss_elite} on {Sc.map} {Sc.difficulty} {Sc.mode}");
                        load.Invoke(UI.instance, largs);
                        phase = 1;
                        wait = 0;
                        break;
                    }
                    catch (Exception e) { Done("boss setup: " + e); return; }
                }
                if (Sc.mk_nodes != null && Sc.mk_nodes.Count > 0)
                {
                    try
                    {
                        Sc.mk_masks = MasksOf(Sc.mk_nodes);
                        Sc.mk = true;
                        LoggerInstance.Msg("mk_nodes masks " + Sc.mk_masks);
                    }
                    catch (Exception e) { Done("error: " + e.Message); return; }
                }
                // CHIMPS ("Clicks") never asks the profile for knowledge: LoadGame's enumerator
                // (_LoadGameEnumerator_d__7.MoveNext @0x18052c760) sets InGame's ActiveKnowledge to
                // ActiveKnowledge.NoKnowledge for that mode, so ActiveKnowledgePatch can't apply.
                if (Sc.mk && string.Equals(Sc.mode, "Clicks", StringComparison.OrdinalIgnoreCase))
                { Done("error: knowledge: mode Clicks (CHIMPS) plays without Monkey Knowledge; use Standard"); return; }
                if (Sc.coop_players > 1)
                {
                    if (Sc.coop_players > 4 || Sc.mk) { Done("error: coop takes 2-4 players, without knowledge"); return; }
                    try { Coop.Load(); }
                    catch (Exception e) { LoggerInstance.Error(e.ToString()); Done("error: coop: " + e.Message); return; }
                    phase = 1;
                    wait = 0;
                    break;
                }
                var d = InGameData.Editable;
                d.selectedMap = Sc.map;
                d.selectedDifficulty = Sc.difficulty;
                if (Sc.save_exit > 0 || Sc.save_exit_round > 0) ClearMapSaves();
                LoggerInstance.Msg("opening ModeSelectUI for " + Sc.map + " " + Sc.difficulty);
                mm.OpenMenu("ModeSelectUI", null, false);
                phase = 5;
                wait = 0;
                break;
            case 6: // a custom map's document: then start it as the Content Browser's Play does
            {
                if (customTask == null) { Done("error: custom map: no download"); return; }
                if (!customTask.IsCompleted)
                {
                    if (++wait % 600 == 0) LoggerInstance.Msg($"custom map {Sc.custom_map}: still downloading");
                    if (wait > 60 * 90) Done("error: custom map download timed out");
                    return;
                }
                var task = customTask;
                customTask = null;
                if (task.IsFaulted || task.IsCanceled)
                {
                    Done("error: custom map download failed: " + (task.Exception?.ToString() ?? "canceled").Split('\n')[0]);
                    return;
                }
                try
                {
                    var data = task.Result;
                    var me = data?.TryCast<Il2CppAssets.Scripts.Models.ContentBrowser.MapEditorModel>();
                    var cmm = me?.customMapModel;
                    if (cmm == null) { Done($"error: custom map {Sc.custom_map}: no map document ({(data == null ? "null" : data.Cast<Il2CppSystem.Object>().GetIl2CppType().Name)})"); return; }
                    LoggerInstance.Msg($"custom map {Sc.custom_map}: '{me.name}' (document mode {me.mode}, difficulty {me.difficulty}); paths {cmm.PathData?.Count ?? -1}, areas {cmm.AreaData?.Count ?? -1}");
                    InGameData.CreateNewInstance();
                    var setup = typeof(InGameData).GetMethod("SetupMapEditorPlayMode");
                    var ps = setup.GetParameters();
                    LoggerInstance.Msg("SetupMapEditorPlayMode(" + string.Join(", ", ps.Select(x => x.ParameterType.Name + " " + x.Name)) + ")");
                    var args = new object[ps.Length];
                    int strs = 0;
                    for (int k = 0; k < ps.Length; k++)
                    {
                        var t = ps[k].ParameterType;
                        if (t == cmm.GetType()) args[k] = cmm;
                        else if (t == typeof(string)) args[k] = strs++ == 0 ? Sc.mode : Sc.difficulty;
                        else if (t.IsEnum) args[k] = Enum.ToObject(t, 0);
                        else args[k] = t.IsValueType ? Activator.CreateInstance(t) : null;
                    }
                    setup.Invoke(InGameData.Editable, args);
                    var load = typeof(UI).GetMethod("LoadGame");
                    var lps = load.GetParameters();
                    // (StartNewGame: LoadGame(null, null, null, false, false) for someone else's map.)
                    var largs = lps.Select(x => x.ParameterType == typeof(bool) ? (object)false : (x.ParameterType.IsValueType ? Activator.CreateInstance(x.ParameterType) : null)).ToArray();
                    LoggerInstance.Msg($"custom map game: {Sc.custom_map} selectedMap {InGameData.Editable.selectedMap} {Sc.difficulty} {Sc.mode}");
                    MkArmed = Sc.mk;
                    load.Invoke(UI.instance, largs);
                }
                catch (Exception e) { Done("error: custom map setup: " + e); return; }
                phase = 1;
                wait = 0;
                break;
            }
            case 5: // the mode screen: pick the mode as a click does
                var ms = UnityEngine.Object.FindObjectOfType<Il2CppAssets.Scripts.Unity.UI_New.Main.ModeSelect.ModeScreen>();
                if (ms == null || Il2CppAssets.Scripts.Unity.Menu.MenuManager.instance.IsTransitioning) { if (++wait > 60 * 60) Done("no mode screen"); return; }
                if (++wait < 120) return;
                LoggerInstance.Msg("mode " + Sc.mode);
                MkArmed = Sc.mk;
                ms.OnModeSelected(Sc.mode, false);
                phase = 1;
                wait = 0;
                break;
            case 1: // in game and simulating?
                if (++wait % 600 == 0)
                    LoggerInstance.Msg($"waiting for game: InGame={InGame.instance != null} bridge={InGame.instance?.bridge != null} sim={InGame.instance?.bridge?.simulation != null}");
                if (wait > 60 * 180) { Done("timeout waiting for the map"); return; }
                if (InGame.instance == null || InGame.instance.bridge == null || InGame.instance.bridge.simulation == null) return;
                if (wait < 180) wait = 180;
                if (InGame.instance.bridge.simulation.Pointer != settleSim)
                {
                    settleSim = InGame.instance.bridge.simulation.Pointer;
                    settleSince = Time.realtimeSinceStartup;
                    wait = 180;
                }
                // Before the round starts (track arrows): screenshots at pre_shots milliseconds after the
                // simulation appeared, each once; the round start waits for the last.
                {
                    int preMs = (int)((Time.realtimeSinceStartup - settleSince) * 1000f);
                    int last = 0;
                    foreach (var ps in Sc.pre_shots)
                    {
                        last = Math.Max(last, ps);
                        if (preMs >= ps && preShotsDone.Add(ps)) MelonCoroutines.Start(Shot(Path.Combine(dir, Sc.name + "_pre_" + ps + ".png")));
                    }
                    if (preMs < last + 300) { ++wait; return; }
                }
                if (++wait < 360) return;
                // (Custom maps: 3 s of the same simulation, whatever the frame rate, and 1 s past
                // PropManager.CreateProps: towers placed before the props went in were sold by their
                // areas at frame 0, custommap_zfuydad_dart_bomb_020 / custommap_zfgtgvp_sub_dart_020.)
                if (!string.IsNullOrEmpty(Sc.custom_map))
                {
                    if (Time.realtimeSinceStartup - settleSince < 3f) return;
                    if (!PropsCreated)
                    {
                        if (wait % 600 == 0) LoggerInstance.Msg("custom map: waiting for PropManager.CreateProps");
                        if (Time.realtimeSinceStartup - settleSince > 60f) { Done("error: custom map props never created"); return; }
                        return;
                    }
                    if (Time.realtimeSinceStartup - PropsCreatedAt < 1f) return;
                }
                var sim = InGame.instance.bridge.simulation;
                // (Scenario.start_phase: wait for the flush phase; given up, and said so, after 10 s.)
                if (Sc.start_phase >= 0 && (sim.time.elapsed + Sc.start_gap) % 60 != Sc.start_phase % 60)
                {
                    if (phaseWaitSince < 0) phaseWaitSince = Time.realtimeSinceStartup;
                    if (Time.realtimeSinceStartup - phaseWaitSince < 10f) return;
                    LoggerInstance.Msg($"start_phase {Sc.start_phase}: not reached in 10 s (elapsed {sim.time.elapsed}); starting anyway");
                    phaseMissed = true;
                }
                else phaseMissed = false;
                phaseWaitSince = -1f;
                if (Coop.On) { coopSplit = Coop.Each(sim); LoggerInstance.Msg($"coop cash as the game split it: {coopSplit}; the model starts with {sim.model.cash}, start round {sim.model.startRound}"); }
                if (Sc.cash >= 0)
                {
                    if (!Coop.On) sim.SetCash(Sc.cash, -1);
                    else
                        for (int p = 0; p < Coop.Players; p++) sim.SetCash(Sc.cash, p + 1);
                }
                // Plenty of lives so a leak doesn't end the recording; fast forward (the
                // simulation steps the same, just more per frame).
                sim.MaxHealth = 1000000f;
                sim.MaxSoftcapHealth = 1000000f;
                sim.SetHealth(1000000f, true);
                if (Sc.fast) Il2CppAssets.Scripts.Simulation.TimeManager.FastForwardActive = true;
                if (Sc.map_actions.Count > 0)
                    try { MapActions.List(sim, HeroLevelLines); }
                    catch (Exception e) { LoggerInstance.Error("map items: " + e); }
                for (int ti = 0; ti < Sc.towers.Count; ti++)
                {
                    var t = Sc.towers[ti];
                    if (t.place_frame >= 0 || t.place_round > 0) continue;
                    // This match's own (mutated) model, as the placement UI uses.
                    var model = ModelFor(sim, t.id);
                    if (model == null) { Done($"error: no tower model {t.id}"); return; }
                    var before = TowerIds(sim);
                    // (A throw in either placement call used to end the whole run as "error: ..."
                    // (a null model did: "X-000" ids, see ModelFor); now that tower alone is logged,
                    // "# placeerr k type", and left out ("# refused k") when no tower was made.)
                    string err = null;
                    bool ok = false;
                    try { ok = PlaceAt(sim, t, model); }
                    catch (Exception e) { err = e.GetType().Name; LoggerInstance.Error($"place {ti} {t.id}: {e}"); }
                    LoggerInstance.Msg($"placed {t.id} at {t.x},{t.y}: {ok}");
                    if (CheckedLine(sim, ti, t, -1, ok) is string cl) HeroLevelLines.Add(cl);
                    // CHIMPS refuses some towers in the UI's placement (Banana Farm: no income);
                    // the simulation's own TowerManager.CreateTower makes it anyway, as the clone's
                    // harness does.
                    // (Refused and not forced: the game has no such tower; "# refused k" so the harness
                    // leaves it out too.)
                    // (A checked placement the game refused is never forced.)
                    if (!ok && (!Sc.forcePlace || t.@checked || Coop.On)) HeroLevelLines.Add($"# refused {ti}");
                    if (!ok && Sc.forcePlace && !t.@checked && !Coop.On)
                    {
                        // (The harness gives a forced tower Position.z 0 and no area: "# forced k".)
                        HeroLevelLines.Add($"# forced {ti}");
                        try
                        {
                            var made = sim.towerManager.CreateTower(model, new Il2CppAssets.Scripts.Simulation.SMath.Vector3(t.x, t.y, 0f), InGame.instance.bridge.GetInputId(), ObjectId.Invalid, ObjectId.Invalid, null, false, false, 0f, false, -1, -1);
                            LoggerInstance.Msg($"forced {t.id} at {t.x},{t.y}: {made != null}");
                        }
                        catch (Exception e) { err = e.GetType().Name; LoggerInstance.Error($"force {ti} {t.id}: {e}"); }
                    }
                    bool have = Remember(sim, ti, before);
                    if (err != null)
                    {
                        HeroLevelLines.Add($"# placeerr {ti} {err} {(have ? "made" : "none")}");
                        if (!have && Sc.forcePlace) HeroLevelLines.Add($"# refused {ti}");
                    }
                }
                // Targeting modes, in placement order (the factory's list keeps creation order).
                var placed = sim.factory.GetFactory<Tower>().up.list;
                // Read-only: where each start tower stands as the map sees it, "# placedarea k towerId
                // areaPlacedOn areaName z" (a forced tower has areaPlacedOn -1: no area buffs, no
                // suspension, it doesn't ride a moving area).
                try
                {
                    for (int k = 0; k < placed.Count; k++)
                    {
                        var pt = placed[k];
                        if (pt == null || pt.IsDestroyed) continue;
                        string an = "-";
                        try { an = AreaProbe.Name(pt.GetAreaTowerIsPlacedOn()); } catch (System.Exception e) { an = "err " + e.GetType().Name; }
                        HeroLevelLines.Add($"# placedarea {k} {pt.Id.Id} {pt.areaPlacedOn} {an?.Replace(' ', '_')} {Recorder.F(pt.Position.Z)}");
                    }
                }
                catch (System.Exception e) { HeroLevelLines.Add("# placedarea err " + e.GetType().Name); }
                // Each spec's own tower (placed[k] counted sub-towers too: a Beast Handler's beast
                // put every later spec one off, "tower k is not a hero"); null if it has none (yet).
                var specT = new Tower[Sc.towers.Count];
                for (int k = 0; k < Sc.towers.Count; k++) specT[k] = SpecTower(sim, k);
                // Hero levels: Hero.UpgradeToLevel(level, input, no effect, tiers counted).
                for (int k = 0; k < Sc.towers.Count; k++)
                {
                    if (Sc.towers[k].level <= 1 || specT[k] == null) continue;
                    Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Hero hero = null;
                    var tbs = specT[k].Behaviors.list;
                    for (int j = 0; j < tbs.Count && hero == null; j++)
                        hero = tbs[j]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Hero>();
                    if (hero == null) throw new Exception("tower " + k + " is not a hero");
                    bool up;
                    try { up = hero.UpgradeToLevel(Sc.towers[k].level, Coop.Input(Sc.towers[k].owner), false, false); }
                    catch (Exception e) { LoggerInstance.Error($"hero level {k}: {e}"); HeroLevelLines.Add($"# herolevelerr {k} {e.GetType().Name}"); continue; }
                    LoggerInstance.Msg($"tower {k} hero level {Sc.towers[k].level}: {up} -> {specT[k].towerModel.name}");
                    HeroLevelLines.Add($"# herolevel {k} {Sc.towers[k].level} {specT[k].towerModel.name} xp {Recorder.F(hero.xp)}");
                }
                for (int k = 0; k < Sc.towers.Count; k++)
                {
                    var name = Sc.towers[k].target;
                    if (string.IsNullOrEmpty(name) || specT[k] == null) continue;
                    // The tower model's own TargetType whose id is the mode's name.
                    Il2CppAssets.Scripts.Models.Towers.TargetType tt = null;
                    var tts = specT[k].towerModel.targetTypes;
                    for (int j = 0; j < tts.Length; j++)
                        if (tts[j].id == name) tt = tts[j];
                    if (tt == null)
                    {
                        // A scenario error, not a recorder crash: the tower's own modes listed.
                        var have = new List<string>();
                        for (int j = 0; j < tts.Length; j++) have.Add(tts[j].id);
                        Done($"error: scenario: tower {k} {Sc.towers[k].id} has no target {name} (has {string.Join(",", have)})");
                        return;
                    }
                    specT[k].SetTargetType(tt);
                    LoggerInstance.Msg($"tower {k} target {name}");
                }
                // Camo priority: every TargetCamo supplier on the tower's attacks.
                for (int k = 0; k < Sc.towers.Count; k++)
                {
                    if (!Sc.towers[k].camo || specT[k] == null) continue;
                    var abs = specT[k].attackBehaviorsInDependants.list;
                    int n = 0;
                    for (int j = 0; j < abs.Count; j++)
                    {
                        var tc = abs[j]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.TargetCamo>();
                        if (tc == null) continue;
                        tc.prioritiseCamo = true;
                        n++;
                    }
                    LoggerInstance.Msg($"tower {k} camo priority on {n} suppliers");
                }
                // Bounty hunter: every TargetDesperado supplier that may (canTargetMarked), as OnTsmThemeAction flips them.
                for (int k = 0; k < Sc.towers.Count; k++)
                {
                    if (!Sc.towers[k].marked || specT[k] == null) continue;
                    var abs = specT[k].attackBehaviorsInDependants.list;
                    int n = 0;
                    for (int j = 0; j < abs.Count; j++)
                    {
                        var td = abs[j]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.TargetDesperado>();
                        if (td == null || !td.canTargetMarked) continue;
                        td.prioritiseMarked = true;
                        n++;
                    }
                    LoggerInstance.Msg($"tower {k} bounty hunter on {n} suppliers");
                }
                // Left hand: the tower menu's theme action, as the hand button sends it.
                for (int k = 0; k < Sc.towers.Count; k++)
                {
                    if (!Sc.towers[k].flip || specT[k] == null) continue;
                    specT[k].OnTsmThemeAction("UseLeftHand", null);
                    LoggerInstance.Msg($"tower {k} left hand");
                }
                for (int k = 0; k < Sc.towers.Count; k++)
                    if (specT[k] != null) Recorder.SetPoint(specT[k], Sc.towers[k], k);
                // A scenario that asks for knowledge must play with exactly those masks, or no
                // recording at all (CHIMPS games got ActiveKnowledge.NoKnowledge and empty headers).
                if (Sc.mk)
                {
                    var want = string.Join(",", ExpectedMasks().Select(x => x.ToString("x")));
                    var ak = InGame.instance.ActiveKnowledge;
                    var got = ak == null || ak.masks == null ? "none" : string.Join(",", Enumerable.Range(0, ak.masks.Length).Select(i => ak.masks[i].ToString("x")));
                    if (got != want) { Done($"error: knowledge: scenario asks for {want}, the game plays with {got}"); return; }
                }
                DumpMap(sim);
                if (Sc.mkdump)
                {
                    try { ModelDiff.Dump(Game.instance.model, sim.model, Path.Combine(dir, Sc.name + ".mkdump")); }
                    catch (Exception e) { LoggerInstance.Msg("mkdump failed: " + e); }
                }
                // Each placed tower's own model (Tower.towerModel) against Simulation.model's by name:
                // what placement changes ("MD tower path model placed"), to <name>.mkplaced.
                if (Sc.mkdump || Sc.mk)
                {
                    try
                    {
                        var pl = new List<(Il2CppAssets.Scripts.Models.Towers.TowerModel, Il2CppAssets.Scripts.Models.Towers.TowerModel)>();
                        for (int k = 0; k < placed.Count; k++)
                            if (placed[k] != null && placed[k].towerModel != null)
                                pl.Add((sim.model.GetTowerFromId(placed[k].towerModel.name), placed[k].towerModel));
                        ModelDiff.DumpPairs(pl, Path.Combine(dir, Sc.name + ".mkplaced"));
                    }
                    catch (Exception e) { LoggerInstance.Msg("mkplaced failed: " + e); }
                }
                Out = new StreamWriter(Path.Combine(dir, Sc.name + ".rec"), false, new UTF8Encoding(false));
                if (Sc.mouse_steps.Count > 0) PointerPlay.Patch(HarmonyInstance);
                if (Sc.sound_log) SoundLog.Patch(HarmonyInstance);
                Out.WriteLine($"# SimRecorder {Sc.name} map={Sc.map} difficulty={Sc.difficulty} round={Sc.round} mode={Sc.mode}" + (string.IsNullOrEmpty(Sc.custom_map) ? "" : $" custom_map={Sc.custom_map}")
                    + (Sc.btd6_mods == null || Sc.btd6_mods.Count == 0 ? "" : " btd6_mods=" + string.Join(",", Sc.btd6_mods.Select(c => c.Trim()))));
                // GameModel.randomSeed seeds Simulation.syncedRandom / unsyncedRandom
                // (Simulation.Initialise: two BufferedRandom(seed)).
                TowerMuts.Clear();
                Out.WriteLine($"# seed {sim.model.randomSeed}");
                if (Coop.On)
                {
                    Coop.Header(Out);
                    Out.WriteLine($"# coop_split {coopSplit}");
                    Out.WriteLine($"# coop_start {(Sc.cash >= 0 ? 1 : 0)} {Coop.Each(sim)}");
                }
                if (sim.model.goldenBloonActive) Out.WriteLine("# golden");
                // "# double_cash <0|1> allowed <0|1>" (Simulation.WasDoubleCashUsed: DistributeCash doubled
                // the start; GameModel.doubleCashAllowed) and "# fast_track <0|1> startRound <n> cash <c>"
                // (GameModel.wasFastTrackApplied, the start round and cash it left).
                try
                {
                    if (Sc.double_cash) Out.WriteLine($"# double_cash {(sim.WasDoubleCashUsed ? 1 : 0)} allowed {(sim.model.doubleCashAllowed ? 1 : 0)}");
                    if (Sc.fast_track) Out.WriteLine($"# fast_track {(sim.model.wasFastTrackApplied ? 1 : 0)} startRound {sim.model.startRound} cash {F((float)sim.model.cash)}");
                }
                catch (Exception e) { Out.WriteLine("# extras_error " + e.Message); }
                if (extrasLine != null) Out.WriteLine(extrasLine);
                RestoreProfileExtras();
                // A boss game: "# boss type elite spawnRounds" (InGameData.bossData as the match has it).
                try
                {
                    var bd = InGameData.CurrentGame?.bossData;
                    if (bd != null)
                    {
                        var sr = new List<string>();
                        for (int k = 0; bd.spawnRounds != null && k < bd.spawnRounds.Length; k++) sr.Add(bd.spawnRounds[k].ToString());
                        Out.WriteLine($"# boss {bd.bossBloon} {(bd.bossEliteMode ? 1 : 0)} {string.Join(",", sr)} gameType {sim.model.gameType}");
                    }
                }
                catch (Exception e) { LoggerInstance.Msg("boss header: " + e.Message); }
                SyncedRandomLog.Flush(sim);
                try
                {
                    int er = Sc.end_round >= 0 ? Sc.end_round : (!string.IsNullOrEmpty(Sc.boss) ? 139 : -1);
                    if (er >= 0) { LoggerInstance.Msg($"SimRecorder: endRound {sim.map.spawner.endRound} -> {er}"); sim.map.spawner.endRound = er; }
                }
                catch (Exception e) { LoggerInstance.Msg("end_round: " + e.Message); }
                // Simulation.DistributeXp's inputs: the map difficulty's XP scale and the rating.
                var xs = Simulation.trackDifficultyXpScale;
                var xsl = new List<string>();
                for (int k = 0; xs != null && k < xs.Length; k++) xsl.Add(F(xs[k]));
                if (ShowTrophy) Out.WriteLine("# trophy " + (CosmeticNote == "" ? "(InternalGatherCosmetics not called before the start)" : CosmeticNote));
                if (NoTrophy) Out.WriteLine("# no_trophy " + (CosmeticNote == "" ? "(GetPlayerCosmetics not called before the start)" : CosmeticNote));
                try { Out.WriteLine("# seasonal_props " + (InGameData.CurrentGame != null && InGameData.CurrentGame.DisableMapSeasonalProps ? "off" : "on")); } catch (Exception e) { Out.WriteLine("# seasonal_props err " + e.Message); }
                Out.WriteLine($"# xpscale {string.Join(",", xsl)} map {sim.model.map.mapDifficulty} rating {F(sim.model.selectedDifficultyRating)} endRound {sim.map.spawner.endRound}");
                Out.WriteLine($"# textures {Il2CppAssets.Scripts.Unity.Display.DeviceScaleCheck.DeviceScale}");
                // With cgprobe: "# cg bloonId arrayPointer": which BloonModels share one
                // collisionGroup array (CollisionGroupData.precalculatedOffset is per array).
                if (Sc.cgprobe)
                {
                    try
                    {
                        var bms = sim.model.bloons;
                        for (int q = 0; q < bms.Length; q++)
                        {
                            var bm = bms[q];
                            var cgm = bm?.collisionGroup;
                            if (cgm == null) continue;
                            var arr = cgm.collisionGroup;
                            Out.WriteLine($"# cg {bm.id} {cgm.Pointer.ToInt64():x} {(arr == null ? 0 : arr.Pointer.ToInt64()):x} {(arr == null || arr.Length == 0 ? 0 : arr[0].Pointer.ToInt64()):x}");
                        }
                    }
                    catch (Exception e) { Out.WriteLine($"# cg error {e.Message}"); }
                }
                foreach (var t in Sc.towers) Out.WriteLine($"# tower {t.id} {F(t.x)} {F(t.y)}");
                // segprobe lines from before the file was open (the towers' first segment lists).
                foreach (var l in PreLines) Out.WriteLine(l);
                PreLines.Clear();
                foreach (var l in HeroLevelLines) Out.WriteLine(l);
                // The map's areas as the simulation holds them: "# area index name active blocker height points".
                try
                {
                    var ars = sim.map.areas;
                    for (int k = 0; ars != null && k < ars.Count; k++)
                    {
                        var a = ars[k];
                        var am = a.areaModel;
                        var pts = am?.polygon?.points;
                        Out.WriteLine($"# area {k} {a.name} {a.isActive} {am?.isBlocker} {F(am != null ? am.height : 0f)} {(pts != null ? pts.Length : -1)} {(pts != null && pts.Length > 0 ? F(pts[0].x) + "," + F(pts[0].y) : "")}");
                        // (With areaprobe: the whole outline as the round starts, "# areapts k x,y ...",
                        // for picking spots on areas that move or appear by round: Sanctuary's
                        // platforms, One Two Tree's plots.)
                        if (Sc.areaprobe && pts != null)
                        {
                            var sbp = new StringBuilder($"# areapts {k}");
                            for (int q = 0; q < pts.Length; q++) sbp.Append($" {F(pts[q].x)},{F(pts[q].y)}");
                            Out.WriteLine(sbp.ToString());
                        }
                    }
                }
                catch (System.Exception e) { Out.WriteLine("# area err " + e.Message); }
                HeroLevelLines.Clear();
                for (int k = 0; k < Sc.towers.Count; k++)
                    if (!string.IsNullOrEmpty(Sc.towers[k].target)) Out.WriteLine($"# target {k} {Sc.towers[k].target}");
                if (Sc.ability >= 0) Out.WriteLine($"# ability {Sc.ability}");
                if (!string.IsNullOrEmpty(Sc.ability_only)) Out.WriteLine($"# ability_only {Sc.ability_only}");
                foreach (var pw in Sc.powers) Out.WriteLine($"# power {pw.frame} {pw.id} {Recorder.F(pw.x)} {Recorder.F(pw.y)}");
                foreach (var gi in Sc.geraldo) Out.WriteLine($"# geraldo {gi.frame} {gi.item} {Recorder.F(gi.x)} {Recorder.F(gi.y)}");
                if (Sc.ability_auto) Out.WriteLine("# ability_auto");
                for (int k = 0; k < Sc.towers.Count; k++)
                {
                    if (Sc.towers[k].camo) Out.WriteLine($"# camo {k}");
                    if (Sc.towers[k].marked) Out.WriteLine($"# marked {k}");
                    if (Sc.towers[k].flip) Out.WriteLine($"# flip {k}");
                    if (Sc.towers[k].point.Count == 2) Out.WriteLine($"# point {k} {F(Sc.towers[k].point[0])} {F(Sc.towers[k].point[1])}");
                    // (Round-timed ones, and all with spec_index, go in the body when done.)
                    foreach (var u in Sc.towers[k].upgrades) if (u.round <= 0 && !Sc.spec_index) Out.WriteLine($"# upgrade {k} {u.path} {u.frame}");
                    foreach (var m in Sc.towers[k].merges) Out.WriteLine($"# merge {k} {m.into} {m.slot} {m.frame}");
                    if (Sc.towers[k].place_frame >= 0) Out.WriteLine($"# place {k} {Sc.towers[k].place_frame}");
                    if (Sc.towers[k].sell_frame >= 0 && !Sc.spec_index) Out.WriteLine($"# sell {k} {Sc.towers[k].sell_frame}");
                }
                if (Sc.fx || Sc.shots.Count + Sc.event_fire.Count + Sc.event_hit.Count > 0)
                {
                    FxOut = new StreamWriter(Path.Combine(dir, Sc.name + ".fx"), false, new UTF8Encoding(false));
                    FxOut.WriteLine($"# SimRecorder effects {Sc.name}: U unityFrame recordedFrame time screenW screenH; C camera name depth cullingMask pos rot fov ortho orthoSize aspect; S path pos rot lossyScale count playing simSpace; q quad corners(4 x xyz) u0 v0 u1 v1 rgba (BakeMesh, world); m mesh-mode vertexCount triCount boundsMin boundsMax; R sprite path pos rot lossyScale sprite size color order; T text path pos rot lossyScale fontSize color text");
                }
                // Monkey Knowledge this game plays with (InGame.ActiveKnowledge's bit masks; all
                // zero when it's switched off): the clone has none, so recordings must have none.
                {
                    var ak = InGame.instance.ActiveKnowledge;
                    var bits = new List<string>();
                    if (ak != null && ak.masks != null)
                        for (int i = 0; i < ak.masks.Length; i++) bits.Add(ak.masks[i].ToString("x"));
                    LoggerInstance.Msg("knowledge masks: " + (ak == null ? "none" : string.Join(",", bits)));
                    Out.WriteLine("# knowledge " + (ak == null ? "none" : string.Join(",", bits)));
                }
                // (Nothing may hold the game paused at the start: custom maps' pause menu opened by the
                // bake's frame hitch left it at timeScale 0, "stuck 60s at frame 0".)
                if (Il2CppAssets.Scripts.Simulation.TimeManager.gamePaused)
                {
                    LoggerInstance.Msg("game paused before the round start; unpausing");
                    Il2CppAssets.Scripts.Simulation.TimeManager.gamePaused = false;
                }
                // Start lives (not perf, which keeps them topped up instead): set once before the
                // first round and written as `# lives` so the clone starts with the same.
                if (Sc.lives > 0 && !Sc.perf)
                {
                    sim.SetHealth((float)Sc.lives, true);
                    Out?.WriteLine("# lives " + Sc.lives.ToString("R", System.Globalization.CultureInfo.InvariantCulture));
                }
                Out?.WriteLine($"# start_elapsed {sim.time.elapsed} {(Sc.start_phase >= 0 ? (Sc.start_phase % 60).ToString() : "-1")}{(phaseMissed ? " missed" : "")}");
                InGame.instance.bridge.SetRound(Sc.round - 1, false);
                InGame.instance.bridge.StartRound();
                LoggerInstance.Msg($"round set {Sc.round - 1}, start requested at elapsed {sim.time.elapsed}; current {sim.GetCurrentRound()}");
                phase = 2;
                checkPlaced = true;
                break;
            case 13: // save_exit: the pause menu's Home (PauseScreen.QuitToMenu)
            {
                if (++wait > 60 * 60) { Out?.WriteLine($"# save_popup {PopupTexts()}"); Done("error: save_exit: no pause screen"); return; }
                var pz = UnityEngine.Object.FindObjectOfType<Il2CppAssets.Scripts.Unity.UI_New.Pause.PauseScreen>();
                // (MenuManager.OpenPauseMenu @0x181814c60 opens nothing while a menu or popup shows
                // (IsAnyMenuOrPopupShowing) or InGame.CanPause / OverrideOpenPauseMenu refuse: all 6
                // save_apop_* first recordings, "no pause screen". The open popup is logged, hints and
                // popups dismissed (as InGame.QuitToMainMenu: PopupScreen.DismissAllHints /
                // HideAllPopups) and the menu asked for again each second.)
                if ((pz == null || !pz.gameObject.activeInHierarchy) && wait % 60 == 0)
                {
                    if (wait == 60) Out?.WriteLine($"# save_exit_blocked {Recorded} {PopupTexts()}");
                    try
                    {
                        var ps = Il2CppAssets.Scripts.Unity.UI_New.Popups.PopupScreen.instance;
                        if (ps != null) { ps.DismissAllHints(); ps.HideAllPopups(); }
                    }
                    catch (Exception e) { LoggerInstance.Msg("SimRecorder: save_exit popups: " + e.Message); }
                    Il2CppAssets.Scripts.Unity.Menu.MenuManager.instance.OpenPauseMenu();
                    return;
                }
                if (pz == null || !pz.gameObject.activeInHierarchy || Il2CppAssets.Scripts.Unity.Menu.MenuManager.instance.IsTransitioning || wait < 60) return;
                Out?.WriteLine($"# save_exit_home {Recorded}");
                LoggerInstance.Msg($"SimRecorder: save_exit: PauseScreen.QuitToMenu");
                pz.QuitToMenu();
                phase = 10;
                wait = 0;
                return;
            }
            case 10: // save_exit: back on the main menu, then the map's Continue
            {
                if (++wait > 60 * 180) { Done("error: save_exit: no main menu"); return; }
                var mm2 = Il2CppAssets.Scripts.Unity.Menu.MenuManager.instance;
                if (InGame.instance != null || mm2 == null || mm2.IsTransitioning || UI.instance == null) return;
                if (wait < 300) return;
                AllowPause = false;
                {
                    string has = "?";
                    try { has = SavedMap(out _) != null ? "1" : "0"; } catch (Exception e) { has = "error_" + e.GetType().Name; }
                    Out?.WriteLine($"# save_menu has_save {has}");
                }
                if (!Sc.save_continue) { Done("ok: exited"); return; }
                SaveContinue();
                return;
            }
            case 11: // the continued game's first frame: its loaded state
            {
                if (++wait > 60 * 180)
                {
                    // (A modded save's mods come back from its stamps: RuntimeModService.ResolveRunMods ->
                    // FromStamps @0x180619c90 looks each up in ModRegistry / the fetched published versions
                    // and leaves out or blocks (RunBlock, ShowBlockedRun) what it can't find; the recorder's
                    // btd6_mods package is never installed. The open popup's text, if any.)
                    Out?.WriteLine($"# save_popup {PopupTexts()}");
                    Done("error: save_continue: the game never loaded");
                    return;
                }
                var b2 = InGame.instance?.bridge;
                if (b2?.simulation == null) return;
                // (The new match's sim exists a few frames before the save is put in it: the first
                // recordings' save_loaded read round 2, cash 650, no towers. Wait until its health is
                // the save's (the recorder's lives are never the mode's 100 there), at most 10 s.)
                {
                    var s2 = b2.simulation;
                    if (loadSim != s2.Pointer) { loadSim = s2.Pointer; loadWait = 0; }
                    if (Math.Abs(s2.Health - loadHealth) > 0.5 && ++loadWait < 600) return;
                    Out?.WriteLine($"# save_loaded_after {loadWait}");
                }
                WriteState("save_loaded");
                if (Sc.save_start_round)
                {
                    b2.StartRound();
                    Out?.WriteLine($"# save_start_round {Recorded}");
                }
                phase = 2;
                return;
            }
            case 12: // defeat_action: the DefeatScreen's button once it is up, then the state after
            {
                if (++wait > 60 * 180) { Done("error: defeat_action: no defeat screen / no game after it"); return; }
                if (wait == 1 || defeatSim != IntPtr.Zero)
                {
                    var ds = UnityEngine.Object.FindObjectOfType<Il2CppAssets.Scripts.Unity.UI_New.GameOver.DefeatScreen>();
                    if (ds == null || !ds.gameObject.activeInHierarchy || Il2CppAssets.Scripts.Unity.Menu.MenuManager.instance.IsTransitioning) return;
                    if (wait < 120) return;
                    Out?.WriteLine($"# defeat_{Sc.defeat_action} {Recorded}");
                    LoggerInstance.Msg($"SimRecorder: defeat screen: Run{(Sc.defeat_action == "continue" ? "Continue" : "Restart")} at frame {Recorded}");
                    if (Sc.defeat_action == "continue") ds.RunContinue(); else ds.RunRestart();
                    defeatSim = IntPtr.Zero;
                    wait = 1;
                    return;
                }
                var b3 = InGame.instance?.bridge;
                if (b3?.simulation == null || wait < 120) return;
                if (Sc.defeat_action == "continue" && b3.simulation.Health <= 0) return;
                WriteState("defeat_after");
                if (Sc.defeat_action == "restart") b3.StartRound();
                phase = 2;
                return;
            }
            case 2:
                if (checkPlaced && InGame.instance?.bridge?.simulation != null)
                {
                    // Towers placed but gone at the first recorded frame (a replaced simulation): an
                    // error, not a recording without them.
                    checkPlaced = false;
                    var now = TowerIds(InGame.instance.bridge.simulation);
                    var lost = SpecIds.Where(kv => !now.Contains(kv.Value)).Select(kv => kv.Key).ToList();
                    if (lost.Count > 0) { Done($"error: placed towers gone before recording: {string.Join(",", lost)}"); return; }
                }
                if (FreeplayPending && InGame.instance != null)
                {
                    FreeplayPending = false;
                    EnterFreeplay();
                    FreeplayKick = true;
                    FreeplayWatch = 1200;
                    if (!Sc.perf) break; // (a perf run still measures this frame)
                }
                // After freeplay is entered nothing may hold the game paused (TimeManager.Update
                // @0x180c09810: gamePaused -> Time.timeScale 0, the simulation stops stepping).
                if (FreeplayEntered && Il2CppAssets.Scripts.Simulation.TimeManager.gamePaused)
                {
                    LoggerInstance.Msg("SimRecorder: freeplay: TimeManager.gamePaused set; unpausing");
                    Il2CppAssets.Scripts.Simulation.TimeManager.gamePaused = false;
                }
                if (FreeplayKick && InGame.instance != null)
                {
                    FreeplayKick = false;
                    InGame.instance.bridge.StartRound();
                    LoggerInstance.Msg("SimRecorder: freeplay StartRound");
                }
                // A victory screen up after entering freeplay: its own Freeplay button.
                if (FreeplayWatch > 0)
                {
                    FreeplayWatch--;
                    if (FreeplayWatch % 30 == 0)
                    {
                        var vs = UnityEngine.Object.FindObjectOfType<Il2CppAssets.Scripts.Unity.UI_New.GameOver.VictoryScreen>();
                        if (vs != null && vs.gameObject.activeInHierarchy)
                        {
                            LoggerInstance.Msg("SimRecorder: VictoryScreen up; FreeplayClick");
                            try { vs.FreeplayClick(); } catch (Exception e) { LoggerInstance.Msg("FreeplayClick: " + e.Message); }
                        }
                        // The "continue to freeplay" confirmation (or any notice) that holds the game:
                        // its own button, as a click.
                        PressButtons(t => t == "ok" || t == "continue" || t.Contains("freeplay") || t.Contains("free play"));
                    }
                }
                if (Sc.perf && Recorded >= Sc.perf_after)
                {
                    PerfFrame();
                    break;
                }
                if (Recorded == 60 || Recorded == 600)
                {
                    var sim2 = InGame.instance.bridge.simulation;
                    int nb = 0, np = 0;
                    nb = Count(InGame.instance.bridge.GetAllBloons());
                    np = Count(InGame.instance.bridge.GetAllProjectiles());
                    LoggerInstance.Msg($"frame {Recorded}: round {sim2.GetCurrentRound()} bridge bloons {nb} projectiles {np} lives {sim2.Health}");
                }
                if (!saveExited && Sc.save_exit_round > 0 && saveExitAt < 0 && InGame.instance.bridge.simulation.GetCurrentRound() + 1 > Sc.save_exit_round)
                {
                    saveExitAt = Recorded + Math.Max(0, Sc.save_exit_delay);
                    Out?.WriteLine($"# save_round_ended {Sc.save_exit_round} {Recorded}");
                }
                for (int si = 0; si < Sc.spawn.Count; si++)
                {
                    var sp = Sc.spawn[si];
                    if (string.IsNullOrEmpty(sp.id) || spawnDone.Contains(si) || Recorded < sp.frame) continue;
                    spawnDone.Add(si);
                    try
                    {
                        int cnt = Math.Max(1, sp.count);
                        var sarr = new Il2CppInterop.Runtime.InteropTypes.Arrays.Il2CppReferenceArray<Il2CppAssets.Scripts.Models.Rounds.BloonEmissionModel>(cnt);
                        for (int i = 0; i < cnt; i++)
                            sarr[i] = new Il2CppAssets.Scripts.Models.Rounds.BloonEmissionModel(sp.id, 0f, sp.id, false, (Il2CppAssets.Scripts.Models.TowerSets.TowerSet)0);
                        InGame.instance.bridge.SpawnBloons(sarr, InGame.instance.bridge.simulation.GetCurrentRound(), 0);
                        Out?.WriteLine($"# spawn {Recorded} {sp.id} {cnt}");
                        LoggerInstance.Msg($"SimRecorder: sent {cnt} {sp.id} at recorded frame {Recorded}");
                    }
                    catch (Exception e) { LoggerInstance.Msg("spawn: " + e.Message); Out?.WriteLine("# spawn err " + e.Message); }
                }
                UiActions();
                if (!saveExited && ((Sc.save_exit > 0 && Recorded >= Sc.save_exit) || (saveExitAt >= 0 && Recorded >= saveExitAt)))
                {
                    SaveExit();
                    break;
                }
                if ((Sc.defeat_action == "continue" || Sc.defeat_action == "restart") && !defeatSeen && InGame.instance.bridge.simulation.Health <= 0)
                {
                    defeatSeen = true;
                    WriteState("defeat");
                    defeatSim = InGame.instance.bridge.simulation.Pointer;
                    phase = 12;
                    wait = 0;
                    break;
                }
                if (!string.IsNullOrEmpty(Sc.end))
                {
                    if (Recorded >= Sc.end_frame && !ending)
                    {
                        ending = true;
                        MelonCoroutines.Start(EndScreen());
                    }
                    break;
                }
                if (Recorded >= Sc.frames) Done("ok");
                // `until_round`: done once the round shown passes it (round `until_round` finished).
                else if (Sc.until_round > 0 && InGame.instance.bridge.simulation.GetCurrentRound() + 1 > Sc.until_round) Done("ok: round " + Sc.until_round);
                // A start-lives run that still runs out (Lose is blocked, so nothing would move again).
                else if ((Sc.lives > 0 || Sc.end_on_defeat) && !Sc.perf && InGame.instance.bridge.simulation.Health <= 0) Done("defeat: lives");
                break;
        }
    }

    public override void OnLateUpdate()
    {
        if (phase != 2 || Sc == null || FxOut == null) return;
        try
        {
            RecordFx();
        }
        catch (Exception e)
        {
            LoggerInstance.Error("SimRecorder fx: " + e);
            FxOut.WriteLine("# fx error " + e.Message);
            FxOut.Flush();
            FxOut.Dispose();
            FxOut = null;
        }
    }

    // A transform's names from its root ("Root/Child/..."), spaces as '_' (one token per field).
    static string PathOf(Transform t)
    {
        var names = new List<string>();
        for (; t != null; t = t.parent) names.Add(t.gameObject.name.Replace(' ', '_'));
        names.Reverse();
        return string.Join("/", names);
    }

    static bool Wanted(string path)
    {
        if (Sc.fx_filter.Count == 0) return true;
        foreach (var f in Sc.fx_filter)
            if (path.Contains(f)) return true;
        return false;
    }

    static string V(UnityEngine.Vector3 v) => $"{F(v.x)} {F(v.y)} {F(v.z)}";
    static string Q(Quaternion q) => $"{F(q.x)} {F(q.y)} {F(q.z)} {F(q.w)}";

    // What the effects look like this rendered frame (Scenario.fx), and the screenshots.
    void RecordFx()
    {
        int f = Recorded;
        // A scenario with shots: a pop-up the game opens over the board (CHIMPS' mode-info panel at the start,
        // 2026-12-23: it covered ace_paragon_r40_carpet's frame-300 picture) is closed as soon as it shows, as its OK
        // would close it (PopupScreen.HideAllPopups, hints too). UI only; the simulation never waits on it.
        if (Sc.shots.Count > shotTaken.Count && !Sc.keep_popups)
        {
            try
            {
                var pop = Il2CppAssets.Scripts.Unity.UI_New.Popups.PopupScreen.instance;
                if (pop != null && pop.IsPopupActive())
                {
                    pop.DismissAllHints(); pop.HideAllPopups();
                    LoggerInstance.Msg($"SimRecorder: pop-up closed at recorded frame {f} (shots pending)");
                    FxOut?.WriteLine($"# popup_closed {f}");
                }
            }
            catch (Exception e) { LoggerInstance.Msg("popup close: " + e.Message); }
        }
        // Each listed frame once, on the first rendered frame at or after it: at speed > 1 Recorded moves several
        // frames per rendered frame, so an exact match was mostly never met (no shots saved). The file keeps the
        // listed frame's name; the frame really shown is logged (and written to the .fx file).
        if (Sc.event_fire.Count + Sc.event_hit.Count > 0) Stage("events", () => Events(f));
        foreach (var s in Sc.shots)
            if (s <= f && shotTaken.Add(s))
            {
                LoggerInstance.Msg($"SimRecorder: shot {s} taken at recorded frame {f}");
                FxOut?.WriteLine($"# shot {s} {f}");
                bool covered = false;
                try { covered = Il2CppAssets.Scripts.Unity.UI_New.Popups.PopupScreen.instance?.IsPopupActive() ?? false; } catch (Exception) { }
                if (covered) { LoggerInstance.Msg($"SimRecorder: shot {s}: a pop-up is still open"); FxOut?.WriteLine($"# shot_covered {s} {f}"); }
                MelonCoroutines.Start(Shot(Path.Combine(dir, Sc.name + "_" + s + ".png"), Sc.visual_seed > 0 ? s : -1));
            }
        if (Sc.lab_frame >= 0 && f >= Sc.lab_frame && uiDone.Add("lab"))
            Stage("particle lab", () => Visual.Lab(FxOut, Sc));
        if (Sc.renderer_dump.Count == 2 && f >= Sc.renderer_dump[0] && f <= Sc.renderer_dump[1])
            try { var rb = new StringBuilder(); RendererDump(rb, f); FxOut?.Write(rb.ToString()); } catch (Exception e) { FxOut?.WriteLine("# renderer_dump err " + e.Message); }
        if (!Sc.fx || f < Sc.fx_from || f > Sc.fx_to) return;
        var sb = new StringBuilder();
        sb.Append("U ").Append(Time.frameCount).Append(' ').Append(f).Append(' ').Append(F(Time.time)).Append(' ')
          .Append(Screen.width).Append(' ').Append(Screen.height).Append('\n');
        Stage("camera", () => FxCamera(sb));
        foreach (var ps in UnityEngine.Object.FindObjectsOfType<ParticleSystem>())
        {
            if (ps == null || !ps.gameObject.activeInHierarchy) continue;
            var path = PathOf(ps.transform);
            if (!Wanted(path)) continue;
            Stage("system", () => FxSystem(sb, ps, path));
            if (Sc.fx_particles) Stage("particles", () => FxParticles(sb, ps));
        }
        Stage("sprites", () => FxSprites(sb));
        Stage("texts", () => FxTexts(sb));
        FxOut.Write(sb.ToString());
    }

    // Scenario.event_fire / event_hit.
    string eventsOf;
    int eventProj, eventFire, eventHit;
    long eventDamage;
    void Events(int f)
    {
        var sim = InGame.instance.bridge.simulation;
        int top = -1; long damage = 0;
        var ps = sim.factory.GetFactory<Projectile>().up.list;
        for (int k = 0; k < ps.Count; k++) { var p = ps[k]; if (p != null && !p.IsDestroyed) top = Math.Max(top, (int)p.Id.Id); }
        var ts = sim.factory.GetFactory<Tower>().up.list;
        for (int k = 0; k < ts.Count; k++) { var t = ts[k]; if (t != null && !t.IsDestroyed) damage += t.damageDealt; }
        if (eventsOf != Sc.name) { eventsOf = Sc.name; eventProj = top; eventDamage = damage; eventFire = eventHit = -1; }
        if (f < Sc.event_from) { eventProj = Math.Max(eventProj, top); eventDamage = damage; return; }
        void At(string what, List<int> after)
        {
            Out?.WriteLine($"# event {what} {f}");
            foreach (var a in after) if (!Sc.shots.Contains(f + a)) Sc.shots.Add(f + a);
        }
        if (eventFire < 0 && Sc.event_fire.Count > 0 && top > eventProj) { eventFire = f; At("fire", Sc.event_fire); }
        if (eventHit < 0 && Sc.event_hit.Count > 0 && damage > eventDamage) { eventHit = f; At("hit", Sc.event_hit); }
        bool all = (eventFire >= 0 || Sc.event_fire.Count == 0) && (eventHit >= 0 || Sc.event_hit.Count == 0);
        if (all && Sc.shots.Count > 0) Sc.frames = Math.Min(Sc.frames, Sc.shots.Max() + Sc.event_tail);
    }

    // Each capture step in its own method: an interop member the runtime lacks fails when its
    // method is compiled, so only that step is lost (logged once) and the rest still records.
    static readonly HashSet<string> stageFailed = new();

    static readonly HashSet<string> stageStarted = new();

    void Stage(string name, Action a)
    {
        if (stageFailed.Contains(name)) return;
        // (Logged before a step first runs: a crash inside the game leaves its name last.)
        if (stageStarted.Add(name)) LoggerInstance.Msg("SimRecorder fx stage " + name + " first run");
        try
        {
            a();
        }
        catch (Exception e)
        {
            stageFailed.Add(name);
            LoggerInstance.Error("SimRecorder fx stage " + name + ": " + e);
            FxOut?.WriteLine("# fx stage " + name + " failed: " + e.GetType().Name + " " + e.Message);
        }
    }

    // Every enabled camera ("C name depth cullingMask pos rot fov ortho orthoSize aspect"):
    // BTD6 tags none MainCamera (Camera.main is null).
    static void FxCamera(StringBuilder sb)
    {
        foreach (var cam in Camera.allCameras)
        {
            if (cam == null || !cam.enabled) continue;
            var ct = cam.transform;
            sb.Append("C ").Append(cam.gameObject.name.Replace(' ', '_')).Append(' ').Append(F(cam.depth)).Append(' ').Append(cam.cullingMask).Append(' ')
              .Append(V(ct.position)).Append(' ').Append(Q(ct.rotation)).Append(' ').Append(F(cam.fieldOfView)).Append(' ')
              .Append(cam.orthographic).Append(' ').Append(F(cam.orthographicSize)).Append(' ').Append(F(cam.aspect)).Append('\n');
        }
    }

    // The camera that draws layer `layer` (its culling mask has it), the deepest of those.
    static Camera CameraFor(int layer)
    {
        Camera best = null;
        foreach (var cam in Camera.allCameras)
            if (cam != null && cam.enabled && (cam.cullingMask & (1 << layer)) != 0 && (best == null || cam.depth > best.depth))
                best = cam;
        return best;
    }

    static void FxSystem(StringBuilder sb, ParticleSystem ps, string path)
    {
        var t = ps.transform;
        sb.Append("S ").Append(path).Append(' ').Append(V(t.position)).Append(' ').Append(Q(t.rotation)).Append(' ').Append(V(t.lossyScale))
          .Append(' ').Append(ps.particleCount).Append(' ').Append(ps.isPlaying).Append(' ').Append((int)ps.main.simulationSpace).Append('\n');
    }

    static bool probe = true;
    static Mesh baked;

    // The particles as Unity draws them: ParticleSystemRenderer.BakeMesh (world space, this camera)
    // gives the rendered geometry, so every quad's corners, UVs and vertex colour are what's on
    // screen (GetParticles froze the game through the interop). "q" lines: 4 corners (x y z),
    // u0 v0 u1 v1, r g b a; a mesh-mode system writes "m" with its vertex and triangle counts and
    // its vertices' bounds instead.
    static void FxParticles(StringBuilder sb, ParticleSystem ps)
    {
        if (ps.particleCount <= 0) return;
        var pr = ps.GetComponent<ParticleSystemRenderer>();
        if (pr == null || !pr.enabled) return;
        bool first = probe;
        probe = false;
        if (baked == null) baked = new Mesh();
        if (first) MelonLogger.Msg("SimRecorder particles: BakeMesh");
        var cam = CameraFor(ps.gameObject.layer);
        if (cam == null) return;
        pr.BakeMesh(baked, cam, true);
        if (first) MelonLogger.Msg("SimRecorder particles: baked " + baked.vertexCount + " vertices");
        int vc = baked.vertexCount;
        if (vc == 0) return;
        var v = baked.vertices;
        var uv = baked.uv;
        var col = baked.colors32;
        if (pr.renderMode == ParticleSystemRenderMode.Mesh)
        {
            var lo = v[0];
            var hi = v[0];
            for (int i = 1; i < vc; i++)
            {
                lo = UnityEngine.Vector3.Min(lo, v[i]);
                hi = UnityEngine.Vector3.Max(hi, v[i]);
            }
            sb.Append("m ").Append(vc).Append(' ').Append(baked.triangles.Length / 3).Append(' ').Append(V(lo)).Append(' ').Append(V(hi)).Append('\n');
            // Small systems also each vertex ("mv x y z u v"), in the mesh's order: a Quad particle's
            // four corners give its full orientation (3D start rotation, alignment).
            if (vc <= 64)
                for (int i = 0; i < vc; i++)
                    sb.Append("mv ").Append(V(v[i])).Append(' ').Append(uv != null && i < uv.Length ? F(uv[i].x) + " " + F(uv[i].y) : "0 0").Append('\n');
            return;
        }
        for (int q = 0; q + 3 < vc; q += 4)
        {
            float u0 = float.MaxValue, v0 = float.MaxValue, u1 = float.MinValue, v1 = float.MinValue;
            for (int k = 0; k < 4 && uv != null && q + k < uv.Length; k++)
            {
                var t = uv[q + k];
                u0 = Math.Min(u0, t.x); v0 = Math.Min(v0, t.y); u1 = Math.Max(u1, t.x); v1 = Math.Max(v1, t.y);
            }
            var c = col != null && q < col.Length ? col[q] : new Color32(255, 255, 255, 255);
            sb.Append("q ").Append(V(v[q])).Append(' ').Append(V(v[q + 1])).Append(' ').Append(V(v[q + 2])).Append(' ').Append(V(v[q + 3])).Append(' ')
              .Append(F(u0)).Append(' ').Append(F(v0)).Append(' ').Append(F(u1)).Append(' ').Append(F(v1)).Append(' ')
              .Append(c.r).Append(' ').Append(c.g).Append(' ').Append(c.b).Append(' ').Append(c.a).Append('\n');
        }
    }

    static void RendererDump(StringBuilder sb, int f)
    {
        sb.Append("# renderer_dump ").Append(f).Append(' ').Append(Time.frameCount).Append('\n');
        foreach (var r in UnityEngine.Object.FindObjectsOfType<Renderer>())
        {
            if (r == null || !r.gameObject.activeInHierarchy) continue;
            var m = r.sharedMaterial;
            var b = r.bounds;
            sb.Append("RD ").Append(PathOf(r.transform)).Append(' ').Append(r.GetIl2CppType().Name).Append(' ').Append(r.enabled ? 1 : 0).Append(' ').Append(r.isVisible ? 1 : 0).Append(' ')
              .Append(m == null ? "-" : m.name.Replace(' ', '_')).Append(' ').Append(m?.shader == null ? "-" : m.shader.name.Replace(' ', '_')).Append(' ')
              .Append(r.sortingLayerName.Replace(' ', '_')).Append(' ').Append(r.sortingOrder).Append(' ').Append(V(b.min)).Append(' ').Append(V(b.max)).Append('\n');
        }
        foreach (var c in UnityEngine.Object.FindObjectsOfType<Canvas>())
        {
            if (c == null || !c.gameObject.activeInHierarchy) continue;
            sb.Append("CV ").Append(PathOf(c.transform)).Append(' ').Append((int)c.renderMode).Append(' ').Append(c.sortingOrder).Append(' ').Append(c.enabled ? 1 : 0).Append(' ').Append(F(c.scaleFactor)).Append('\n');
        }
        foreach (var g in UnityEngine.Object.FindObjectsOfType<UnityEngine.UI.Graphic>())
        {
            if (g == null || !g.enabled || !g.gameObject.activeInHierarchy || g.canvas == null) continue;
            var rt = g.rectTransform; var cs = new Il2CppInterop.Runtime.InteropTypes.Arrays.Il2CppStructArray<Vector3>(4); rt.GetWorldCorners(cs);
            var cam = g.canvas.renderMode == RenderMode.ScreenSpaceOverlay ? null : g.canvas.worldCamera;
            var a = RectTransformUtility.WorldToScreenPoint(cam, cs[0]); var z = RectTransformUtility.WorldToScreenPoint(cam, cs[2]);
            var col = g.color;
            sb.Append("UG ").Append(PathOf(g.transform)).Append(' ').Append(g.GetIl2CppType().Name).Append(' ').Append(g.material == null ? "-" : g.material.name.Replace(' ', '_')).Append(' ')
              .Append(F(col.r)).Append(' ').Append(F(col.g)).Append(' ').Append(F(col.b)).Append(' ').Append(F(col.a)).Append(' ')
              .Append(F(a.x)).Append(' ').Append(F(a.y)).Append(' ').Append(F(z.x)).Append(' ').Append(F(z.y)).Append('\n');
        }
    }

    static void FxSprites(StringBuilder sb)
    {
        foreach (var sr in UnityEngine.Object.FindObjectsOfType<SpriteRenderer>())
        {
            if (sr == null || !sr.enabled || !sr.gameObject.activeInHierarchy || sr.sprite == null) continue;
            var path = PathOf(sr.transform);
            if (!Wanted(path)) continue;
            var t = sr.transform;
            var sz = sr.sprite.bounds.size;
            var c = sr.color;
            sb.Append("R ").Append(path).Append(' ').Append(V(t.position)).Append(' ').Append(Q(t.rotation)).Append(' ').Append(V(t.lossyScale)).Append(' ')
              .Append(sr.sprite.name.Replace(' ', '_')).Append(' ').Append(F(sz.x)).Append(' ').Append(F(sz.y)).Append(' ')
              .Append(F(c.r)).Append(' ').Append(F(c.g)).Append(' ').Append(F(c.b)).Append(' ').Append(F(c.a)).Append(' ').Append(sr.sortingOrder).Append('\n');
        }
    }

    static void FxTexts(StringBuilder sb)
    {
        foreach (var tm in UnityEngine.Object.FindObjectsOfType<Il2CppTMPro.TextMeshPro>())
        {
            if (tm == null || !tm.enabled || !tm.gameObject.activeInHierarchy) continue;
            var path = PathOf(tm.transform);
            if (!Wanted(path)) continue;
            var t = tm.transform;
            var c = tm.color;
            sb.Append("T ").Append(path).Append(' ').Append(V(t.position)).Append(' ').Append(Q(t.rotation)).Append(' ').Append(V(t.lossyScale)).Append(' ')
              .Append(F(tm.fontSize)).Append(' ').Append(F(c.r)).Append(' ').Append(F(c.g)).Append(' ').Append(F(c.b)).Append(' ').Append(F(c.a)).Append(' ')
              .Append((tm.text ?? "").Replace('\n', ' ')).Append('\n');
        }
    }

    // A screenshot once the frame is drawn (WaitForEndOfFrame): CaptureScreenshotAsTexture, its
    // pixels written as a PNG here (ScreenCapture.CaptureScreenshot's file name can't be passed:
    // the runtime lacks the span method that string marshalling needs).
    /// Scenario.select / pause_frame, once each, on the first rendered frame at or after their frame.
    void UiActions()
    {
        int f = Recorded;
        foreach (var s in Sc.select)
        {
            string key = $"sel {s.tower} {s.frame}", ckey = "close " + key;
            if (f >= s.frame && uiDone.Add(key))
            {
                try
                {
                    var tw = s.tower >= 0 && s.tower < Sc.towers.Count ? Sc.towers[s.tower] : null;
                    // The scenario tower's own simulation id (SpecIds, start and mid-run placements); a tower
                    // that is gone (merged into a Paragon) is found as the one standing nearest its place.
                    int want = SpecIds.TryGetValue(s.tower, out var sid) ? sid : -1;
                    Il2CppAssets.Scripts.Unity.Bridge.TowerToSimulation best = null, byId = null; double bd = double.MaxValue;
                    var e = InGame.instance.bridge.GetAllTowers().GetEnumerator().Cast<Il2CppSystem.Collections.IEnumerator>();
                    while (e.MoveNext())
                    {
                        var tts = e.Current.Cast<Il2CppAssets.Scripts.Unity.Bridge.TowerToSimulation>();
                        if (tts.tower == null) continue;
                        if (tts.tower.Id.Id == want) byId = tts;
                        if (tw == null) continue;
                        var pos = tts.tower.Position;
                        double d = (pos.X - tw.x) * (pos.X - tw.x) + (pos.Y - tw.y) * (pos.Y - tw.y);
                        if (d < bd) { bd = d; best = tts; }
                    }
                    if (byId != null) best = byId;
                    if (best == null) { LoggerInstance.Msg($"SimRecorder select {s.tower}: no tower"); Out?.WriteLine($"# select_missing {s.tower} {f}"); continue; }
                    LocalInput()?.SetSelected(best);
                    LoggerInstance.Msg($"SimRecorder select {s.tower}: id {want}, {(byId != null ? "found" : "gone, nearest")} #{best.tower.Id.Id}");
                    LoggerInstance.Msg($"SimRecorder select {s.tower} ({best.tower.towerModel.name}) at frame {f}");
                    Out?.WriteLine($"# selected {s.tower} {best.tower.towerModel.name.Replace(' ', '_')} {f}");

                }
                catch (Exception ex) { LoggerInstance.Msg($"select {s.tower}: {ex.Message}"); }
            }
            // The shot shot_after recorded frames after it opened (the run is faster than real time even at speed 1).
            if (s.shot_after >= 0 && f >= s.frame + s.shot_after && uiDone.Contains(key) && uiDone.Add("shot " + key))
            {
                string now = "none";
                try { var st = LocalInput()?.SelectedTower; if (st?.tower != null) now = st.tower.towerModel.name.Replace(' ', '_') + "#" + st.tower.Id.Id; } catch (Exception) { }
                Out?.WriteLine($"# select_shot {s.tower} {s.frame} {f} {now}");
                LoggerInstance.Msg($"SimRecorder select shot {s.tower}: selected now {now}");
                MelonCoroutines.Start(Shot(Path.Combine(dir, $"{Sc.name}_select_{s.tower}_{s.frame}.png")));
            }
            if (f >= (s.close >= 0 ? s.close : s.frame + 120) && uiDone.Contains(key) && uiDone.Add(ckey))
            {
                try { LocalInput()?.CancelSelection(); Out?.WriteLine($"# deselected {s.tower} {f}"); }
                catch (Exception ex) { LoggerInstance.Msg($"deselect {s.tower}: {ex.Message}"); }
            }
        }
        if (Sc.cursor_test_frame >= 0 && f >= Sc.cursor_test_frame)
            try { var sim = InGame.instance.bridge.simulation; var im = sim.GetInputManager(InGame.instance.bridge.GetInputId()); im?.SetCursor(20f, 20f, true, false); }
            catch (Exception ex) { if (uiDone.Add("cursortest")) LoggerInstance.Msg("cursor test: " + ex.Message); }
        if (Sc.pause_frame >= 0 && f >= Sc.pause_frame && uiDone.Add("pause"))
            MelonCoroutines.Start(PauseFor(f));
    }

    /// The local player's InputManager (InGame.InputManagers: the local player's first).
    static Il2CppAssets.Scripts.Unity.UI_New.InGame.InputManager LocalInput()
    {
        var en = InGame.instance.InputManagers.GetEnumerator().Cast<Il2CppSystem.Collections.IEnumerator>();
        return en.MoveNext() ? en.Current.Cast<Il2CppAssets.Scripts.Unity.UI_New.InGame.InputManager>() : null;
    }

    System.Collections.IEnumerator PauseFor(int f)
    {
        AllowPause = true;
        try { Il2CppAssets.Scripts.Unity.Menu.MenuManager.instance.OpenPauseMenu(); } catch (Exception ex) { LoggerInstance.Msg("pause: " + ex.Message); }
        AllowPause = false;
        LoggerInstance.Msg($"SimRecorder pause menu at frame {f}");
        Out?.WriteLine($"# paused {f}");
        float t0 = Time.realtimeSinceStartup; bool shot = Sc.pause_shot_delay < 0;
        while (Time.realtimeSinceStartup - t0 < Sc.pause_seconds)
        {
            if (!shot && Time.realtimeSinceStartup - t0 >= Sc.pause_shot_delay) { shot = true; MelonCoroutines.Start(Shot(Path.Combine(dir, $"{Sc.name}_pause_{f}.png"))); }
            yield return null;
        }
        try { Il2CppAssets.Scripts.Unity.Menu.MenuManager.instance.CloseCurrentMenu(); } catch (Exception ex) { LoggerInstance.Msg("unpause: " + ex.Message); }
        Out?.WriteLine($"# unpaused {Recorded}");
    }

    /// MapActionSpec.shots / close, on the real clock.
    internal static System.Collections.IEnumerator PressShots(MapActionSpec a)
    {
        float t0 = Time.realtimeSinceStartup;
        foreach (var at in a.shots.OrderBy(x => x))
        {
            while (Time.realtimeSinceStartup - t0 < at) yield return null;
            MelonCoroutines.Start(Shot(Path.Combine(dir, $"{Sc.name}_press_{a.name.Replace('/', '-')}_{(int)(at * 1000)}.png")));
        }
        float t1 = Time.realtimeSinceStartup;
        while (Time.realtimeSinceStartup - t1 < 0.5f) yield return null;
        if (!a.close) yield break;
        try { Il2CppAssets.Scripts.Unity.Menu.MenuManager.instance.CloseCurrentMenu(); } catch (Exception ex) { MelonLogger.Msg("press close: " + ex.Message); }
    }

    static System.Collections.IEnumerator Shot(string path, int state = -1)
    {
        yield return new WaitForEndOfFrame();
        if (state >= 0 && FxOut != null)
            try { Visual.State(FxOut, state, Recorded); } catch (Exception e) { FxOut?.WriteLine("# visual state err " + e.Message); }
        Texture2D tex = null;
        try
        {
            tex = ScreenCapture.CaptureScreenshotAsTexture(Math.Max(1, Sc.shot_scale));
            int w = tex.width, h = tex.height;
            var px = tex.GetPixels32();
            var rgba = new byte[w * h * 4];
            for (int y = 0; y < h; y++)
            {
                // Unity's rows run bottom up.
                int src = (h - 1 - y) * w, dst = y * w * 4;
                for (int x = 0; x < w; x++)
                {
                    var c = px[src + x];
                    rgba[dst + x * 4] = c.r;
                    rgba[dst + x * 4 + 1] = c.g;
                    rgba[dst + x * 4 + 2] = c.b;
                    rgba[dst + x * 4 + 3] = 255;
                }
            }
            File.WriteAllBytes(path, Png(w, h, rgba));
            MelonLogger.Msg("SimRecorder shot " + path);
        }
        catch (Exception e)
        {
            MelonLogger.Error("SimRecorder shot: " + e);
        }
        if (tex != null) UnityEngine.Object.Destroy(tex);
    }

    // RGBA8 -> PNG (filter 0 rows, zlib).
    static byte[] Png(int w, int h, byte[] rgba)
    {
        var raw = new MemoryStream();
        using (var z = new System.IO.Compression.ZLibStream(raw, System.IO.Compression.CompressionLevel.Fastest, true))
        {
            for (int y = 0; y < h; y++)
            {
                z.WriteByte(0);
                z.Write(rgba, y * w * 4, w * 4);
            }
        }
        var o = new MemoryStream();
        o.Write(new byte[] { 137, 80, 78, 71, 13, 10, 26, 10 });
        var ihdr = new byte[13];
        BE(ihdr, 0, (uint)w);
        BE(ihdr, 4, (uint)h);
        ihdr[8] = 8;
        ihdr[9] = 6;
        Chunk(o, "IHDR", ihdr);
        Chunk(o, "IDAT", raw.ToArray());
        Chunk(o, "IEND", Array.Empty<byte>());
        return o.ToArray();
    }

    static void BE(byte[] b, int i, uint v)
    {
        b[i] = (byte)(v >> 24);
        b[i + 1] = (byte)(v >> 16);
        b[i + 2] = (byte)(v >> 8);
        b[i + 3] = (byte)v;
    }

    static uint[] crcTable;

    static void Chunk(Stream o, string type, byte[] data)
    {
        if (crcTable == null)
        {
            crcTable = new uint[256];
            for (uint n = 0; n < 256; n++)
            {
                uint c = n;
                for (int k = 0; k < 8; k++) c = (c & 1) != 0 ? 0xEDB88320u ^ (c >> 1) : c >> 1;
                crcTable[n] = c;
            }
        }
        var len = new byte[4];
        BE(len, 0, (uint)data.Length);
        o.Write(len);
        var td = Encoding.ASCII.GetBytes(type);
        o.Write(td);
        o.Write(data);
        uint crc = 0xFFFFFFFFu;
        foreach (var x in td) crc = crcTable[(crc ^ x) & 0xFF] ^ (crc >> 8);
        foreach (var x in data) crc = crcTable[(crc ^ x) & 0xFF] ^ (crc >> 8);
        var cb = new byte[4];
        BE(cb, 0, crc ^ 0xFFFFFFFFu);
        o.Write(cb);
    }

    // Il2Cpp IEnumerable<T>: its enumerator's MoveNext lives on the non-generic interface.
    static int Count<T>(Il2CppSystem.Collections.Generic.IEnumerable<T> xs)
    {
        if (xs == null) return -1;
        var e = xs.GetEnumerator().Cast<Il2CppSystem.Collections.IEnumerator>();
        int n = 0;
        while (e.MoveNext()) n++;
        return n;
    }

    // The map as the simulation has it: world bounds, and each path's spawn / leak distance and
    // model points (with their per-point modifiers), to UserData/SimRecorder/<map>.map.
    void DumpMap(Simulation sim)
    {
        var mapFile = string.IsNullOrEmpty(Sc.custom_map) ? Sc.map : "CustomMap_" + Sc.custom_map;
        using var m = new StreamWriter(Path.Combine(dir, mapFile + ".map"), false, new UTF8Encoding(false));
        m.WriteLine($"world {F(Il2CppAssets.Scripts.Constants.worldXMin)} {F(Il2CppAssets.Scripts.Constants.worldXMax)} {F(Il2CppAssets.Scripts.Constants.worldZMin)} {F(Il2CppAssets.Scripts.Constants.worldZMax)}");
        m.WriteLine($"cache {F(Il2CppAssets.Scripts.Simulation.Track.Path.CacheDistance)} {F(Il2CppAssets.Scripts.Simulation.Track.Path.MaxSegmentSize)}");
        var paths = sim.map.pathManager.paths;
        for (int i = 0; i < paths.Count; i++)
        {
            var pa = paths[i];
            var pts = pa.def.points;
            m.WriteLine($"path {pa.def.pathId} active={pa.isActive} hidden={pa.isHidden} spawn={F(pa.spawnDist)} leak={F(pa.leakDist)} untilLeak={F(pa.maximumDistanceUntilLeak)} points={pts.Length}");
            for (int k = 0; k < pts.Length; k++)
            {
                var q = pts[k];
                // Last: disablePathTargeting (PathSegment.GatherPathInfoData: a segment whose
                // centre falls on such a point can't be targeted).
                m.WriteLine($"p {F(q.point.x)} {F(q.point.y)} {F(q.point.z)} {F(q.distance)} {F(q.bloonSpeedMultiplier)} {q.bloonsInvulnerable} {q.moabsInvulnerable} {F(q.bloonScale)} {q.disablePathTargeting} {F(q.moabScale)}");
            }
            // Path.pointInfos: the point every CacheDistance along the path that a distance is
            // looked up in (Path.DistanceToPointInfo).
            var qs = pa.pointInfos;
            var qb = new StringBuilder();
            qb.Append("quick ").Append(qs.Length);
            for (int k = 0; k < qs.Length; k++)
            {
                var q = qs[k];
                qb.Append("\nq ").Append(q.pointIndex).Append(' ').Append(F(q.point.x)).Append(' ').Append(F(q.point.y)).Append(' ').Append(F(q.point.z)).Append(' ').Append(F(q.rotation));
            }
            m.WriteLine(qb.ToString());
            // PathSegment state as the simulation has it: min, max, centre and the targeting flags.
            var segs = pa.segments;
            for (int k = 0; k < segs.Length; k++)
            {
                var sg = segs[k];
                m.WriteLine($"seg {k} {F(sg.min)} {F(sg.max)} {F(sg.centre)} {sg.canTargetSegment} {sg.bloonsInvulnerable} {sg.moabsInvulnerable} {F(sg.point.x)} {F(sg.point.y)} {sim.map.IsPointOnMap(sg.point, 0f)}");
            }
        }
        // Map.areas in order: what blocker rebounds bounce off (their polygons and holes).
        var ars = sim.map.areas;
        for (int k = 0; k < ars.Count; k++)
        {
            var am = ars[k].areaModel;
            m.WriteLine($"area {k} {am.isBlocker} {F(am.height)} {(int)am.type} {am.isDisabled} {ars[k].isActive} {ars[k].name}");
            m.WriteLine($"areaflags {k} prohibitTrackPlacement {am.prohibitTrackPlacement} ignoreZAxisTowerCollision {am.ignoreZAxisTowerCollision} renderHeightOffset {F(am.renderHeightOffset)}");
            var pb = new StringBuilder("poly");
            var pts = am.polygon.points;
            for (int j = 0; j < pts.Length; j++) pb.Append(' ').Append(F(pts[j].x)).Append(',').Append(F(pts[j].y));
            m.WriteLine(pb.ToString());
            if (am.holes == null) continue;
            for (int h = 0; h < am.holes.Length; h++)
            {
                var hb = new StringBuilder("hole");
                var hp = am.holes[h].points;
                for (int j = 0; j < hp.Length; j++) hb.Append(' ').Append(F(hp[j].x)).Append(',').Append(F(hp[j].y));
                m.WriteLine(hb.ToString());
            }
        }
        // Map.blockers: what stops projectiles (CollisionChecker's MapBlockerGrid).
        var bl = sim.map.blockers;
        for (int k = 0; k < bl.Count; k++)
        {
            var b = bl[k];
            var bp = b.Position;
            m.WriteLine($"blocker {F(bp.X)} {F(bp.Y)} {F(bp.Z)} {F(b.Radius)} {F(b.VsBlockerRadius)}");
        }
        // The blocker grid's buckets: centre, largest radius and cell span, and what each holds.
        var bg = sim.collisionChecker.MapBlockerGrid;
        m.WriteLine($"blockergrid {bg.bucketsW} {bg.bucketsH}");
        var bb = bg.buckets;
        for (int k = 0; k < bb.Length; k++)
        {
            var bk = bb[k];
            if (bk == null || bk.collidables == null || bk.collidables.Count == 0) continue;
            var sbk = new StringBuilder();
            sbk.Append($"bucket {k} {F(bk.centre.x)} {F(bk.centre.y)} {F(bk.largestRadius)} {bk.largestCellSpan}");
            for (int j = 0; j < bk.collidables.Count; j++)
            {
                var o = bk.collidables[j];
                sbk.Append($" {F(o.Position.X)},{F(o.Position.Y)},{F(o.Radius)}");
            }
            m.WriteLine(sbk.ToString());
        }
        // The bloon collision grid: size, bounds and the neighbour offset order its queries use.
        var grid = sim.collisionChecker.BloonGrid;
        m.WriteLine($"grid {grid.bucketsW} {grid.bucketsH} {F(Il2CppAssets.Scripts.Simulation.Physics.CollisionGrid<Bloon>.collisionMargin)} {F(Il2CppAssets.Scripts.Simulation.Physics.CollisionGrid<Bloon>.collisionXMin)} {F(Il2CppAssets.Scripts.Simulation.Physics.CollisionGrid<Bloon>.collisionYMin)}");
        var offs = grid.orderedNeighborOffsets;
        var sb = new StringBuilder("offsets");
        for (int k = 0; k < grid.orderedNeighborOffsetsLength * 2 && k < offs.Length; k++) sb.Append(' ').Append(offs[k]);
        m.WriteLine(sb.ToString());
        // GetInLine's iterator MoveNext (a shared generic, no static address): its GameAssembly
        // address, from the class of the object GetInLine returns.
        try
        {
            var it = grid.GetInLine(new Il2CppAssets.Scripts.Simulation.SMath.Vector3(0, 0, 0), new Il2CppAssets.Scripts.Simulation.SMath.Vector3(1, 0, 0), 1f);
            var obj = (Il2CppSystem.Object)it.Cast<Il2CppSystem.Object>();
            IntPtr klass = Il2CppInterop.Runtime.IL2CPP.il2cpp_object_get_class(obj.Pointer);
            IntPtr mi = Il2CppInterop.Runtime.IL2CPP.il2cpp_class_get_method_from_name(klass, "MoveNext", 0);
            long fp = System.Runtime.InteropServices.Marshal.ReadIntPtr(mi).ToInt64();
            long gbase = System.Diagnostics.Process.GetCurrentProcess().Modules.Cast<System.Diagnostics.ProcessModule>().First(x => x.ModuleName == "GameAssembly.dll").BaseAddress.ToInt64();
            m.WriteLine($"getinline_movenext 0x{fp - gbase + 0x180000000:x} {System.Runtime.InteropServices.Marshal.PtrToStringAnsi(Il2CppInterop.Runtime.IL2CPP.il2cpp_class_get_name(klass))}");
        }
        catch (Exception e) { m.WriteLine("getinline_movenext error " + e.Message); }
        // GetInRange's CollisionState (a shared generic): its MoveNext / Initialize addresses, and
        // GetInRange's own, from the classes.
        try
        {
            var st = grid.GetInRange(0f, 0f, 10f, 0f, -1f);
            IntPtr klass = Il2CppInterop.Runtime.IL2CPP.il2cpp_object_get_class(st.Pointer);
            long gbase = System.Diagnostics.Process.GetCurrentProcess().Modules.Cast<System.Diagnostics.ProcessModule>().First(x => x.ModuleName == "GameAssembly.dll").BaseAddress.ToInt64();
            foreach (var (mn, ac) in new[] { ("MoveNext", 0), ("Initialize", -1), ("Reset", 0) })
            {
                IntPtr mi = ac >= 0 ? Il2CppInterop.Runtime.IL2CPP.il2cpp_class_get_method_from_name(klass, mn, ac) : Il2CppInterop.Runtime.IL2CPP.il2cpp_class_get_method_from_name(klass, mn, -1);
                if (mi == IntPtr.Zero) { m.WriteLine($"collisionstate_method {mn} missing"); continue; }
                long fp = System.Runtime.InteropServices.Marshal.ReadIntPtr(mi).ToInt64();
                m.WriteLine($"collisionstate_method {mn} 0x{fp - gbase + 0x180000000:x}");
            }
            IntPtr gk = Il2CppInterop.Runtime.IL2CPP.il2cpp_object_get_class(grid.Pointer);
            foreach (var mn in new[] { "GetInRange", "Fill", "GetBucket", "GetBucketIndex" })
            {
                IntPtr mi = Il2CppInterop.Runtime.IL2CPP.il2cpp_class_get_method_from_name(gk, mn, -1);
                if (mi == IntPtr.Zero) { m.WriteLine($"grid_method {mn} missing"); continue; }
                long fp = System.Runtime.InteropServices.Marshal.ReadIntPtr(mi).ToInt64();
                m.WriteLine($"grid_method {mn} 0x{fp - gbase + 0x180000000:x}");
            }
        }
        catch (Exception e) { m.WriteLine("collisionstate_method error " + e.Message); }
        // Factory`1's methods for WindlashBehavior (shared generics, no static address).
        try
        {
            var fac = sim.factory.GetFactory<Il2CppAssets.Scripts.Simulation.Bloons.Behaviors.WindlashBehavior>();
            IntPtr klass = Il2CppInterop.Runtime.IL2CPP.il2cpp_object_get_class(fac.Pointer);
            long gbase = System.Diagnostics.Process.GetCurrentProcess().Modules.Cast<System.Diagnostics.ProcessModule>().First(x => x.ModuleName == "GameAssembly.dll").BaseAddress.ToInt64();
            foreach (var (mn, ac) in new[] { ("Flush", 1), ("Create", 1), ("CreateBehavior", 1), ("Clear", 0), ("get_PooledCount", 0) })
            {
                IntPtr mi = Il2CppInterop.Runtime.IL2CPP.il2cpp_class_get_method_from_name(klass, mn, ac);
                if (mi == IntPtr.Zero) { m.WriteLine($"factory_method {mn} missing"); continue; }
                long fp = System.Runtime.InteropServices.Marshal.ReadIntPtr(mi).ToInt64();
                m.WriteLine($"factory_method {mn} 0x{fp - gbase + 0x180000000:x}");
            }
        }
        catch (Exception e) { m.WriteLine("factory_method error " + e.Message); }
        // Path node transforms, captured by LineNodesCapturePatch while the map loads (the path
        // GameObjects are gone by now): see there.
        m.WriteLine($"nodes {LineNodesCapturePatch.Lines.Count} sources {LineNodesCapturePatch.Seen.Count}");
        foreach (var l in LineNodesCapturePatch.Lines) m.WriteLine(l);
        LoggerInstance.Msg("map dumped: " + paths.Count + " paths");
    }

    /// Scenario.save_exit: the live state, whether the map has a save, then InGame.QuitToMainMenu.
    void SaveExit()
    {
        saveExited = true;
        WriteState("save_exit");
        // The pause menu's Home, not InGame.QuitToMainMenu: that one runs RemoveCurrentMapSave(true)
        // (VERIFIED-DECOMP 58.2 @0x180dda0c0 -> @0x180ddacb0: ProfileModel.RemoveSavedMap and an empty
        // mapSaveFile), so the map's save is gone (all 16 first save_* recordings: "no save").
        // PauseScreen.QuitToMenu (@0x180901ff0, the popup's OK after TryQuitToMenu) does not; it runs
        // Game.CheckMapDataAndSave (@0x1816e5cb0: Game.LoadMapSave -> ProfileModel.SetSavedMap ->
        // Player.SaveNow), which puts the round end's mapSaveFile into the profile.
        AllowPause = true;
        LoggerInstance.Msg($"SimRecorder: save_exit at frame {Recorded}: opening the pause menu");
        Il2CppAssets.Scripts.Unity.Menu.MenuManager.instance.OpenPauseMenu();
        phase = 13;
        wait = 0;
    }

    /// Every profile save of the scenario's map (any key: a boss event's save is filed under its own
    /// savedMapsId, Game.CheckMapDataAndSave VERIFIED-DECOMP 58.2 @0x1816e5cb0 -> SetSavedMap(
    /// save.savedMapsId +0x60, save)), as (key, save).
    static List<(string, Il2CppAssets.Scripts.Models.Profile.MapSaveDataModel)> MapSaves()
    {
        var all = new List<(string, Il2CppAssets.Scripts.Models.Profile.MapSaveDataModel)>();
        try
        {
            foreach (var kv in Il2CppAssets.Scripts.Unity.Game.Player.Data.AllSavedMaps)
                if (kv.Value != null && (kv.Key == Sc.map || kv.Value.mapName == Sc.map)) all.Add((kv.Key, kv.Value));
        }
        catch (Exception) { }
        return all;
    }

    /// A save scenario starts with no save of its map (ProfileModel.RemoveSavedMap each), so a
    /// Continue can't pick up an earlier run's: "# save_cleared <keys>".
    void ClearMapSaves()
    {
        var keys = MapSaves().Select(x => x.Item1).ToList();
        foreach (var k in keys)
        {
            try { Il2CppAssets.Scripts.Unity.Game.Player.Data.RemoveSavedMap(k); } catch (Exception e) { LoggerInstance.Msg("RemoveSavedMap " + k + ": " + e.Message); }
        }
        Out?.WriteLine($"# save_cleared {string.Join(",", keys)}");
    }

    /// ProfileModel.GetSavedMap(map, out save) (as ContinueGamePanel.Initialise); `found` the key
    /// that answered (the scenario's map id), else the map's save under another key (a boss event's).
    static Il2CppAssets.Scripts.Models.Profile.MapSaveDataModel SavedMap(out string found)
    {
        found = null;
        var other = MapSaves().Where(x => x.Item1 != Sc.map).ToList();
        if (other.Count > 0)
        {
            found = other[0].Item1;
            return other[0].Item2;
        }
        var prof = Il2CppAssets.Scripts.Unity.Game.Player.Data;
        var get = prof.GetType().GetMethod("GetSavedMap");
        foreach (var key in new[] { InGameData.Editable?.selectedMap, Sc.map })
        {
            if (string.IsNullOrEmpty(key)) continue;
            var args = new object[get.GetParameters().Length];
            args[0] = key;
            var ok = get.Invoke(prof, args);
            if (ok is bool b && b && args[1] is Il2CppAssets.Scripts.Models.Profile.MapSaveDataModel s) { found = key; return s; }
        }
        return null;
    }

    /// Scenario.save_continue: ContinueGamePanel.ContinueClicked's steps for the map's save.
    /// The texts of what's showing under a "Popup" object (hints, popups), " | " joined.
    static string PopupTexts()
    {
        var texts = new List<string>();
        try
        {
            foreach (var tx in UnityEngine.Object.FindObjectsOfType<Il2CppTMPro.TextMeshProUGUI>())
            {
                if (tx == null || !tx.gameObject.activeInHierarchy || string.IsNullOrWhiteSpace(tx.text)) continue;
                var tr = tx.transform; bool pop = false;
                for (int k = 0; k < 12 && tr != null && !pop; k++, tr = tr.parent) pop = tr.name.IndexOf("Popup", StringComparison.OrdinalIgnoreCase) >= 0 || tr.name.IndexOf("Hint", StringComparison.OrdinalIgnoreCase) >= 0;
                if (pop) texts.Add(tx.text.Replace("\n", " ").Replace("\r", " "));
            }
        }
        catch (Exception e) { texts.Add("error_" + e.GetType().Name); }
        try { texts.Add("menu_or_popup " + (Il2CppAssets.Scripts.Unity.UI_New.Popups.PopupScreen.instance?.IsPopupActive() ?? false)); } catch (Exception) { }
        return string.Join(" | ", texts.Take(12));
    }

    /// The profile's Double Cash / Fast Track (ProfileModel.inGameSettings.doubleCash,
    /// ProfileModel.fastTrackActive). Every run sets the scenario's (off unless it asks) before the
    /// game loads, and saves the profile (Btd6Player.SaveNow @0x1817ae110: the game itself saves
    /// during a run, so values only put back in memory never reached the disk, 2026-12-18). Whatever
    /// ends the run (Done, header, quit) puts back the owner's values from profile_extras_owner.txt
    /// (both off when missing; Scenario.owner_profile_extras sets it) and
    /// saves again.
    static bool? ownerDouble, ownerFast;
    static bool extrasChanged;
    static string OwnerExtrasFile => Path.Combine(dir, "profile_extras_owner.txt");
    static string extrasLine;
    static string proLine;
    static string ownerHero;
    /// The owner's unlockedTier per Pro power id, while `pro_unlock` holds them at 3.
    static Dictionary<string, double> ownerProTiers;
    void SetProfileExtras()
    {
        if (extrasChanged) return;
        try
        {
            if (Sc.pro_unlock)
            {
                var pd = Il2CppAssets.Scripts.Unity.Game.Player.Data.powersProSaveData?.dataByPower;
                var models = Il2CppAssets.Scripts.Unity.Game.instance.model.powersPro;
                ownerProTiers = new Dictionary<string, double>();
                var parts = new List<string>();
                if (pd != null && models != null)
                    foreach (var m in models)
                    {
                        if (m == null) continue;
                        string id = m.name;
                        if (!pd.ContainsKey(id) || pd[id] == null) { parts.Add(id + ":none"); continue; }
                        var sd = pd[id];
                        double was = sd.unlockedTier?.Value ?? 0;
                        ownerProTiers[id] = was;
                        if (sd.unlockedTier == null) sd.unlockedTier = new Il2CppAssets.Scripts.Utils.KonFuze(3);
                        else sd.unlockedTier.Value = 3;
                        parts.Add(id + ":" + was);
                    }
                LoggerInstance.Msg("profile pro unlock: " + string.Join(" ", parts));
                proLine = "# profile_pro_unlock " + string.Join(" ", parts);
            }
        }
        catch (Exception e) { LoggerInstance.Msg("profile pro unlock: " + e.Message); }
        try
        {
            if (!string.IsNullOrEmpty(Sc.hero))
            {
                var pr = Il2CppAssets.Scripts.Unity.Game.Player.Data;
                ownerHero = pr.primaryHero;
                pr.primaryHero = Sc.hero;
                LoggerInstance.Msg($"profile hero: {Sc.hero} (was {ownerHero})");
            }
        }
        catch (Exception e) { LoggerInstance.Msg("profile hero: " + e.Message); }
        try
        {
            var player = Il2CppAssets.Scripts.Unity.Game.Player;
            var prof = player.Data;
            if (!string.IsNullOrWhiteSpace(Sc.owner_profile_extras))
                File.WriteAllText(OwnerExtrasFile, Sc.owner_profile_extras.Trim());
            // (No file: both off. The profile itself can't be trusted here: the extras_* runs of
            // 2026-12-17 left it with both on, and every recording before them matched the clone's
            // undoubled cash at the round they asked for, so the owner had both off.)
            if (!File.Exists(OwnerExtrasFile))
                File.WriteAllText(OwnerExtrasFile, "0 0");
            var f = File.ReadAllText(OwnerExtrasFile).Split((char[])null, StringSplitOptions.RemoveEmptyEntries);
            ownerDouble = f.Length > 0 && f[0] == "1";
            ownerFast = f.Length > 1 && f[1] == "1";
            bool wasD = prof.inGameSettings.doubleCash, wasF = prof.fastTrackActive;
            prof.inGameSettings.doubleCash = Sc.double_cash;
            prof.fastTrackActive = Sc.fast_track;
            extrasChanged = true;
            player.SaveNow();
            LoggerInstance.Msg($"profile extras: doubleCash {Sc.double_cash} fastTrack {Sc.fast_track} (were {wasD} {wasF}; owner {ownerDouble} {ownerFast})");
            if (proLine != null) extrasLine = proLine + "\n";
            if (ownerHero != null) extrasLine = (extrasLine ?? "") + $"# profile_hero {Sc.hero} were {ownerHero}\n";
            extrasLine = (extrasLine ?? "") + ($"# profile_extras double_cash {(Sc.double_cash ? 1 : 0)} fast_track {(Sc.fast_track ? 1 : 0)} were {(wasD ? 1 : 0)} {(wasF ? 1 : 0)} owner {(ownerDouble == true ? 1 : 0)} {(ownerFast == true ? 1 : 0)}");
        }
        catch (Exception e) { LoggerInstance.Msg("profile extras: " + e.Message); }
    }
    static void RestoreProfileExtras()
    {
        if (!extrasChanged || !ownerDouble.HasValue) return;
        try
        {
            var player = Il2CppAssets.Scripts.Unity.Game.Player;
            var prof = player.Data;
            prof.inGameSettings.doubleCash = ownerDouble.Value;
            prof.fastTrackActive = ownerFast ?? false;
            if (ownerHero != null) prof.primaryHero = ownerHero;
            if (ownerProTiers != null)
            {
                var pd = prof.powersProSaveData?.dataByPower;
                if (pd != null)
                    foreach (var kv in ownerProTiers)
                        if (pd.ContainsKey(kv.Key) && pd[kv.Key]?.unlockedTier != null) pd[kv.Key].unlockedTier.Value = kv.Value;
            }
            player.SaveNow();
            MelonLoader.MelonLogger.Msg($"profile extras: put back doubleCash {ownerDouble} fastTrack {ownerFast} (saved)");
        }
        catch (Exception e) { MelonLoader.MelonLogger.Msg("profile extras restore: " + e.Message); }
        extrasChanged = false;
        extrasLine = null;
        ownerHero = null;
        ownerProTiers = null;
        proLine = null;
    }
    public override void OnApplicationQuit()
    {
        RestoreProfileExtras();
        if (ProfileLock.On) ProfileLock.LogTotals("at exit");
    }

    /// InGameData.CreateNewInstance + SetupBoss for the scenario's boss (see phase 0's boss game); the
    /// boss type.
    Il2CppAssets.Scripts.Data.Boss.BossType SetupBossGame(string map, string difficulty, string mode)
    {
        InGameData.CreateNewInstance();
        var dc = Il2CppAssets.Scripts.Models.ServerEvents.DailyChallengeModel.CreateDefaultEditorModel();
        dc.map = map;
        dc.difficulty = difficulty;
        dc.mode = mode;
        var bt = (Il2CppAssets.Scripts.Data.Boss.BossType)Enum.Parse(typeof(Il2CppAssets.Scripts.Data.Boss.BossType), Sc.boss, true);
        var setup = typeof(InGameData).GetMethod("SetupBoss");
        var ps = setup.GetParameters();
        LoggerInstance.Msg("SetupBoss(" + string.Join(", ", ps.Select(x => x.ParameterType.Name + " " + x.Name)) + ")");
        var args = new object[ps.Length];
        int bools = 0;
        for (int k = 0; k < ps.Length; k++)
        {
            var t = ps[k].ParameterType;
            if (t == typeof(string)) args[k] = "rrbtd6";
            else if (t == typeof(Il2CppAssets.Scripts.Data.Boss.BossType)) args[k] = bt;
            // (elite first, then ranked: BossGameData +0x14 / +0x15.)
            else if (t == typeof(bool)) args[k] = bools++ == 0 ? Sc.boss_elite : false;
            else if (t == dc.GetType()) args[k] = dc;
            else if (t.Name.Contains("Int32") || t.Name.Contains("StructArray")) args[k] = Il2CppAssets.Scripts.Unity.UI_New.InGame.BossGameData.DefaultSpawnRounds;
            else if (t.IsEnum) args[k] = Enum.ToObject(t, 0);
            else args[k] = t.IsValueType ? Activator.CreateInstance(t) : null;
        }
        setup.Invoke(InGameData.Editable, args);
        return bt;
    }

    void SaveContinue()
    {
        var d = InGameData.Editable;
        d.selectedMap = Sc.map;
        var save = SavedMap(out var key);
        if (save == null)
        {
            string keys = "?";
            try { var ks = new List<string>(); foreach (var kv in Il2CppAssets.Scripts.Unity.Game.Player.Data.AllSavedMaps) ks.Add(kv.Key); keys = string.Join(",", ks); } catch (Exception) { }
            Done($"error: save_continue: no save for {Sc.map} (saved maps: {keys})");
            return;
        }
        bool compatible = true;
        try { compatible = save.IsCompatible(); } catch (Exception) { }
        loadHealth = save.health;
        Out?.WriteLine($"# save_clock timeStep {save.timeStep} roundTimeStep {save.roundTimeStep} syncedObjectId {save.syncedObjectId} towers {save.placedTowers?.Count ?? -1} bloons {save.bloons?.Count ?? -1} projectiles {save.placedProjectiles?.Count ?? -1}");
        Out?.WriteLine($"# save_found {key} round {save.round} health {F(save.health)} shield {F(save.shield)} mode {save.modeName} difficulty {save.mapDifficulty} gameType {save.gameType} compatible {(compatible ? 1 : 0)} gameVersion {save.gameVersion}");
        if (!compatible) { Done("error: save_continue: save not compatible"); return; }
        // A boss event's save continues into a boss game: InGameData.SetupBoss (VERIFIED-DECOMP 58.2
        // @0x180dff980: gameType 4, bossData, subGameType, checkpointRounds, dcModel, map / mode /
        // difficulty from the DailyChallengeModel) before UI.LoadGame with the save, as the event's
        // play panel does; Editable alone never loaded (save_boss_* "the game never loaded").
        if (!string.IsNullOrEmpty(Sc.boss))
        {
            try { SetupBossGame(Sc.map, save.mapDifficulty, save.modeName); d = InGameData.Editable; d.selectedMap = Sc.map; }
            catch (Exception e) { Done("error: save_continue: boss setup: " + e.Message); return; }
            Out?.WriteLine($"# save_boss {Sc.boss} subGameType {d.subGameType}");
        }
        d.selectedDifficulty = save.mapDifficulty;
        d.selectedMode = save.modeName;
        d.gameType = save.gameType;
        var load = typeof(UI).GetMethod("LoadGame");
        var lps = load.GetParameters();
        var largs = new object[lps.Length];
        for (int k = 0; k < lps.Length; k++)
        {
            var t = lps[k].ParameterType;
            largs[k] = t == save.GetType() || t.IsAssignableFrom(save.GetType()) ? save : t == typeof(bool) ? false : (t.IsValueType ? Activator.CreateInstance(t) : null);
        }
        LoggerInstance.Msg("SimRecorder: save_continue: LoadGame(" + string.Join(", ", lps.Select(x => x.ParameterType.Name + " " + x.Name)) + ")");
        string mods = "?";
        try { mods = save.mods == null ? "none" : save.mods.Count.ToString(); } catch (Exception e) { mods = "error_" + e.GetType().Name; }
        string pkg = "?";
        try { pkg = d.modPackage == null ? "none" : "set"; } catch (Exception) { }
        Out?.WriteLine($"# save_mods save {mods} editable_package {pkg} recorder_package {(ModPackage == null ? "none" : "set")} keep {(Sc.save_mod_package ? 1 : 0)}");
        if (!Sc.save_mod_package) ModPackage = null;
        Out?.WriteLine($"# save_continue {Recorded}");
        MkArmed = Sc.mk;
        settleSim = IntPtr.Zero;
        load.Invoke(UI.instance, largs);
        phase = 11;
        wait = 0;
    }

    /// "# <tag> frame round cash lives towers bloons projectiles has_save" (the profile's save for
    /// the map, ProfileModel.GetSavedMap), one "# <tag>_tower id model x y
    /// worth damage cashEarned" per tower and one "# <tag>_ability towerId model cooldown uses
    /// round-uses charges" per ability (the bridge's list, as the ability bar).
    static void WriteState(string tag)
    {
        var ig = InGame.instance;
        var sim = ig?.bridge?.simulation;
        if (sim == null || Out == null) return;
        var inv = CultureInfo.InvariantCulture;
        int nb = -1, np = -1;
        try { nb = Count(ig.bridge.GetAllBloons()); np = Count(ig.bridge.GetAllProjectiles()); } catch (Exception) { }
        var towers = AllTowers(sim);
        string has = "?";
        try { has = SavedMap(out _) != null ? "1" : "0"; } catch (Exception e) { has = "error_" + e.GetType().Name; }
        Out.WriteLine($"# {tag} frame {Recorded} round {sim.GetCurrentRound()} cash {sim.GetCash(-1).ToString("R", inv)} lives {F(sim.Health)} towers {towers.Count} bloons {nb} projectiles {np} has_save {has}");
        // (Bloons on screen as the save was made: Apopalypse's overlapping rounds, save_apop_*.)
        try
        {
            int k = 0;
            foreach (var bl in sim.factory.GetFactory<Il2CppAssets.Scripts.Simulation.Bloons.Bloon>().up.list)
            {
                if (bl == null) continue;
                if (++k > 400) { Out.WriteLine($"# {tag}_bloon ..."); break; }
                string beh = "?";
                try { beh = bl.bloonBehaviors.Count.ToString(); } catch (Exception) { }
                Out.WriteLine($"# {tag}_bloon {bl.Id.Id} {bl.bloonModel.id} dist {F(bl.distanceTraveled)} health {bl.health} behaviors {beh} spawnRound {bl.spawnRound}");
            }
        }
        catch (Exception e) { Out.WriteLine($"# {tag}_bloon error {e.Message.Split('\n')[0]}"); }
        foreach (var tw in towers)
        {
            try { Out.WriteLine($"# {tag}_tower {tw.Id.Id} {tw.towerModel.name} {F(tw.Position.X)} {F(tw.Position.Y)} worth {F(tw.worth)} damage {tw.damageDealt} cashEarned {F((float)tw.cashEarned)}"); }
            catch (Exception e) { Out.WriteLine($"# {tag}_tower error {e.Message.Split('\n')[0]}"); }
        }
        try
        {
            var alts = ig.bridge.GetAllAbilities(ig.bridge.GetInputId(), true);
            for (int q = 0; q < alts.Count; q++)
            {
                var ab = alts[q]?.ability;
                if (ab == null) continue;
                Out.WriteLine($"# {tag}_ability {(ab.tower == null ? -1 : ab.tower.Id.Id)} {(alts[q].model?.name ?? "?").Replace(' ', '_')} cooldown {F(ab.CooldownRemaining)} uses {ab.activationsThisGame} round {ab.activationsThisRound} charges {ab.currentAdditionalCharges}");
            }
        }
        catch (Exception e) { Out.WriteLine($"# {tag}_ability error {e.Message.Split('\n')[0]}"); }
        Out.Flush();
    }

    void ClosePopups()
    {
        foreach (var btn in UnityEngine.Object.FindObjectsOfType<UnityEngine.UI.Button>())
        {
            if (!btn.gameObject.activeInHierarchy || !btn.interactable) continue;
            var n = btn.gameObject.name;
            if (!n.Contains("Close") && !n.Contains("Exit")) continue;
            var inPopup = false;
            for (var t = btn.transform; t != null; t = t.parent)
                if (t.gameObject.name.Contains("Popup")) { inPopup = true; break; }
            if (!inPopup) continue;
            LoggerInstance.Msg("closing popup via " + n);
            btn.onClick.Invoke();
        }
    }

    internal static string F(float v) => v.ToString("R", CultureInfo.InvariantCulture);
    internal static string Bits(float v) => BitConverter.SingleToInt32Bits(v).ToString("x8");

    static bool ending;

    System.Collections.IEnumerator EndScreen()
    {
        var ig = InGame.instance;
        if (Sc.end == "victory")
        {
            // OnVictory's last step (its rewards / stats / map completion skipped): FadeIn with
            // the victory loot, which opens GetVictorySceneName's menu with GetVictoryScreenData.
            ig.StartCoroutine(ig.ShowVictoryScreen(ig.GetVictoryLoot()));
        }
        else
        {
            // Lose: GetDefeatSceneData(scene, current round, cause of defeat, continue cost)
            // queued on the MenuManager; the cost by round as Lose picks it (round < 21: 100,
            // < 41: 200, < 61: 300, < 81: 400, else 500).
            int round = ig.bridge.GetCurrentRound();
            double cost = round < 21 ? 100 : round < 41 ? 200 : round < 61 ? 300 : round < 81 ? 400 : 500;
            var name = ig.GetDefeatSceneName();
            var cod = new Il2CppSystem.Collections.Generic.List<Il2CppAssets.Scripts.Unity.UI_New.InGame.BloonCoDData>();
            foreach (var e in Sc.end_leaks)
            {
                var d = new Il2CppAssets.Scripts.Unity.UI_New.InGame.BloonCoDData();
                d.id = e[0];
                d.damage = float.Parse(e[1], System.Globalization.CultureInfo.InvariantCulture);
                cod.Add(d);
            }
            var data = ig.GetDefeatSceneData(name, round, cod, new Il2CppAssets.Scripts.Utils.KonFuze(cost));
            Il2CppAssets.Scripts.Unity.Menu.MenuManager.instance.QueueMenu(name, data);
        }
        LoggerInstance.Msg("SimRecorder end screen " + Sc.end);
        float t0 = Time.realtimeSinceStartup;
        double last = 0;
        foreach (var d in Sc.end_shots) last = Math.Max(last, d);
        var shotsLeft = new List<double>(Sc.end_shots);
        bool nextDone = Sc.end_next < 0;
        float nextLog = 0;
        while (Time.realtimeSinceStartup - t0 <= last + 0.05)
        {
            float t = Time.realtimeSinceStartup - t0;
            var screen = UnityEngine.Object.FindObjectOfType<Il2CppAssets.Scripts.Unity.UI_New.GameOver.SummaryScreen>();
            for (int k = shotsLeft.Count - 1; k >= 0; k--)
                if (t >= shotsLeft[k])
                {
                    MelonCoroutines.Start(Shot(Path.Combine(dir, Sc.name + "_end_" + (int)(shotsLeft[k] * 1000) + ".png")));
                    // What the screen says then: every active text under it.
                    if (screen != null)
                        foreach (var tx in screen.GetComponentsInChildren<Il2CppTMPro.TextMeshProUGUI>(false))
                            LoggerInstance.Msg($"end text t={shotsLeft[k]:F2} {PathOf(tx.transform)} = {tx.text.Replace('\n', '|')}");
                    shotsLeft.RemoveAt(k);
                }
            // The screen's Animator: AnimationIndex and the current state (hashes, as
            // Animator.StringToHash: CRC32 of the name; strings don't cross the interop).
            if (t >= nextLog)
            {
                nextLog = t + 0.25f;
                var an = screen != null ? screen.GetComponent<Animator>() : null;
                if (an != null)
                {
                    var st = an.GetCurrentAnimatorStateInfo(0);
                    LoggerInstance.Msg($"end anim t={t:F2} AnimationIndex={an.GetInteger(1140694833)} state={st.shortNameHash} norm={st.normalizedTime:F3}");
                }
                else LoggerInstance.Msg($"end anim t={t:F2} no screen");
            }
            if (!nextDone && t >= Sc.end_next && screen != null)
            {
                nextDone = true;
                screen.OnNextClicked();
                LoggerInstance.Msg($"end next pressed t={t:F2}");
            }
            yield return null;
        }
        float t1 = Time.realtimeSinceStartup;
        while (Time.realtimeSinceStartup - t1 < 1) yield return null;
        Done("ok");
    }

    // Scenario.menu: the menu's screenshots, then the end.
    System.Collections.IEnumerator MenuShots()
    {
        float t0 = Time.realtimeSinceStartup;
        var left = new List<double>(Sc.menu_shots);
        double last = 0;
        foreach (var d in left) last = Math.Max(last, d);
        int clicked = 0;
        while (Time.realtimeSinceStartup - t0 <= last + 0.05)
        {
            float t = Time.realtimeSinceStartup - t0;
            if (clicked < Sc.menu_clicks.Count && t >= 1 + 0.5 * clicked)
            {
                var name = Sc.menu_clicks[clicked++];
                // "boss:<BossType>": that boss chosen in the boss screen's list (BossSelectPanel; its OKButton takes it).
                if (name.StartsWith("boss:"))
                {
                    var pick = UnityEngine.Object.FindObjectOfType<Il2CppAssets.Scripts.Unity.UI_New.DailyChallenge.BossSelectPanel>();
                    if (pick != null) pick.SelectBoss((Il2CppAssets.Scripts.Data.Boss.BossType)int.Parse(name.Substring(5)));
                    LoggerInstance.Msg($"menu click {name}: {(pick != null ? "chosen" : "no list")}");
                    continue;
                }
                // "scroll:<name>:<y>": that ScrollRect to y (verticalNormalizedPosition, 1 at the top).
                if (name.StartsWith("scroll:"))
                {
                    var a = name.Split(':');
                    var sr = GameObject.Find(a[1])?.GetComponent<UnityEngine.UI.ScrollRect>();
                    if (sr != null) sr.verticalNormalizedPosition = float.Parse(a[2], CultureInfo.InvariantCulture);
                    LoggerInstance.Msg($"menu click {name}: {(sr != null ? "scrolled" : "not found")}");
                    continue;
                }
                var go = GameObject.Find(name);
                if (go == null)
                    foreach (var tr in UnityEngine.Object.FindObjectsOfType<Transform>())
                        if (tr.gameObject.activeInHierarchy && tr.name == name) { go = tr.gameObject; break; }
                var btn = go?.GetComponent<UnityEngine.UI.Button>();
                var tog = go?.GetComponent<UnityEngine.UI.Toggle>();
                if (btn != null) btn.onClick.Invoke(); else if (tog != null) tog.isOn = true;
                LoggerInstance.Msg($"menu click {name}: {(btn != null ? "button" : tog != null ? "toggle" : "not found")}");
            }
            for (int k = left.Count - 1; k >= 0; k--)
                if (t >= left[k])
                {
                    MelonCoroutines.Start(Shot(Path.Combine(dir, Sc.name + "_menu_" + (int)(left[k] * 1000) + ".png")));
                    left.RemoveAt(k);
                }
            yield return null;
        }
        float t1 = Time.realtimeSinceStartup;
        while (Time.realtimeSinceStartup - t1 < 1) yield return null;
        Done("ok");
    }

    bool perfStarted, perfSpawned;
    int perfFrames, perfEmpty;
    StreamWriter PerfOut;
    readonly List<float> perfMs = new();
    readonly List<double> perfCpu = new(), perfWs = new(), perfPriv = new();
    int perfBloonsMax;
    float perfT0, perfLastSample;
    TimeSpan perfCpuLast;
    static string P(double v) => v.ToString("F3", CultureInfo.InvariantCulture);

    // One rendered frame of a performance run (Scenario.perf).
    void PerfFrame()
    {
        var ig = InGame.instance;
        if (ig == null || ig.bridge == null || ig.bridge.simulation == null) return;
        var sim = ig.bridge.simulation;
        if (!perfStarted)
        {
            perfStarted = true;
            // Everything of ours comes off except the profile lock's methods, which stay patched throughout (no
            // gap in which a save, on any thread, could get through).
            var lockMethods = new HashSet<System.Reflection.MethodBase>(ProfileLock.Required().Where(x => x.m != null).Select(x => x.m));
            foreach (var m in HarmonyInstance.GetPatchedMethods().ToList())
                if (!ProfileLock.On || !lockMethods.Contains(m)) HarmonyInstance.Unpatch(m, HarmonyPatchType.All, HarmonyInstance.Id);
            // Never the real end of a game: the victory / defeat blocks go back on (called once a
            // game, no per-frame cost).
            try
            {
                HarmonyInstance.CreateClassProcessor(typeof(NoVictoryPatch)).Patch();
                HarmonyInstance.CreateClassProcessor(typeof(NoLosePatch)).Patch();
            }
            catch (Exception e) { LoggerInstance.Msg("perf: re-patch victory/lose: " + e.Message); }
            QualitySettings.vSyncCount = 0;
            Application.targetFrameRate = -1;
            perfMs.Clear(); perfCpu.Clear(); perfWs.Clear(); perfPriv.Clear();
            perfBloonsMax = 0;
            PerfOut = new StreamWriter(Path.Combine(dir, Sc.name + ".perf"), false, new UTF8Encoding(false));
            PerfOut.WriteLine($"# SimRecorder perf v2 {Sc.name}");
            PerfOut.WriteLine($"# meta game=BTD6 version={Application.version} map={Sc.map} difficulty={Sc.difficulty} mode={Sc.mode} round={sim.GetCurrentRound() + 1} " +
                $"towers={Sc.towers.Count} spawn={(string.IsNullOrEmpty(Sc.perf_spawn) ? "none" : Sc.perf_spawn + "x" + Sc.perf_spawn_count)} " +
                $"screen={Screen.width}x{Screen.height} cpus={Environment.ProcessorCount} os={SystemInfo.operatingSystem.Replace(' ', '_')} " +
                $"cpu={SystemInfo.processorType.Trim().Replace(' ', '_')} gpu={SystemInfo.graphicsDeviceName.Trim().Replace(' ', '_')} ram_mb={SystemInfo.systemMemorySize}");
            PerfOut.WriteLine("# f <frame> <ms> <bloons> <round>");
            PerfOut.WriteLine("# s <seconds> <frame> <cpu_pct> <working_set_mb> <private_mb> <bloons>");
            var pr = System.Diagnostics.Process.GetCurrentProcess();
            perfCpuLast = pr.TotalProcessorTime;
            perfT0 = perfLastSample = Time.realtimeSinceStartup;
            LoggerInstance.Msg($"perf: patches removed at recorded frame {Recorded}, measuring");
        }
        perfFrames++;
        if (Sc.lives > 0 && sim.Health < Sc.lives / 2) sim.SetHealth((float)Sc.lives, true);
        if (!perfSpawned && !string.IsNullOrEmpty(Sc.perf_spawn) && perfFrames >= Sc.perf_spawn_frame)
        {
            perfSpawned = true;
            var arr = new Il2CppInterop.Runtime.InteropTypes.Arrays.Il2CppReferenceArray<Il2CppAssets.Scripts.Models.Rounds.BloonEmissionModel>(Sc.perf_spawn_count);
            for (int i = 0; i < Sc.perf_spawn_count; i++)
                arr[i] = new Il2CppAssets.Scripts.Models.Rounds.BloonEmissionModel(Sc.perf_spawn, 0f, Sc.perf_spawn, false, (Il2CppAssets.Scripts.Models.TowerSets.TowerSet)0);
            ig.bridge.SpawnBloons(arr, sim.GetCurrentRound(), 0);
            LoggerInstance.Msg($"perf: sent {Sc.perf_spawn_count} {Sc.perf_spawn} at frame {perfFrames}");
        }
        int nb = sim.factory.GetFactory<Bloon>().up.list.Count;
        if (nb > perfBloonsMax) perfBloonsMax = nb;
        int round = sim.GetCurrentRound() + 1;
        float ms = Time.unscaledDeltaTime * 1000f;
        perfMs.Add(ms);
        PerfOut.WriteLine($"f {perfFrames} {P(ms)} {nb} {round}");
        float now = Time.realtimeSinceStartup;
        if (now - perfLastSample >= 1f)
        {
            var pr = System.Diagnostics.Process.GetCurrentProcess();
            var cpu = pr.TotalProcessorTime;
            double pct = (cpu - perfCpuLast).TotalSeconds / (now - perfLastSample) / Environment.ProcessorCount * 100.0;
            double ws = pr.WorkingSet64 / 1048576.0, priv = pr.PrivateMemorySize64 / 1048576.0;
            perfCpu.Add(pct); perfWs.Add(ws); perfPriv.Add(priv);
            PerfOut.WriteLine($"s {P(now - perfT0)} {perfFrames} {P(pct)} {P(ws)} {P(priv)} {nb}");
            perfCpuLast = cpu;
            perfLastSample = now;
        }
        perfEmpty = perfSpawned && nb == 0 ? perfEmpty + 1 : 0;
        if (perfEmpty > 60) Done("ok: all popped");
        else if (perfFrames >= Sc.perf_frames) Done("ok: frames");
        else if (Sc.perf_until_round > 0 && round >= Sc.perf_until_round) Done("ok: round " + round);
    }

    // The perf summary and end line (Done): FPS average and 1% / 0.1% lows, CPU and RAM.
    void PerfClose(string why)
    {
        if (PerfOut == null) return;
        try
        {
            int n = perfMs.Count;
            double total = 0; foreach (var m in perfMs) total += m;
            var sorted = new List<float>(perfMs); sorted.Sort(); sorted.Reverse();
            double Low(double frac)
            {
                int k = Math.Max(1, (int)Math.Ceiling(n * frac));
                double t = 0; for (int i = 0; i < k && i < n; i++) t += sorted[i];
                return t > 0 ? 1000.0 * k / t : 0;
            }
            double Avg(List<double> l) { double t = 0; foreach (var v in l) t += v; return l.Count > 0 ? t / l.Count : 0; }
            double Max(List<double> l) { double t = 0; foreach (var v in l) t = Math.Max(t, v); return t; }
            if (n > 0)
                PerfOut.WriteLine($"# summary frames={n} seconds={P(total / 1000.0)} fps_avg={P(1000.0 * n / total)} fps_low1={P(Low(0.01))} fps_low01={P(Low(0.001))} " +
                    $"ms_avg={P(total / n)} ms_max={P(sorted[0])} cpu_avg={P(Avg(perfCpu))} cpu_max={P(Max(perfCpu))} ws_avg_mb={P(Avg(perfWs))} ws_max_mb={P(Max(perfWs))} " +
                    $"private_avg_mb={P(Avg(perfPriv))} private_max_mb={P(Max(perfPriv))} bloons_max={perfBloonsMax}");
            PerfOut.WriteLine("# end " + why);
            PerfOut.Flush();
            PerfOut.Dispose();
        }
        catch (Exception e) { LoggerInstance.Msg("perf summary: " + e.Message); }
        PerfOut = null;
    }

    // The Freeplay button (NetworkedUnityToSimulation.EnterFreeplay_Impl @0x18159d240) in its
    // order: InGame.StartFreePlay, the simulation's blockAutoPlay (+0x1de) = 1 and matchJustWon
    // (+0x1da) = 0, the bridge's allowFreeplay / allowContinueOrRestart off.
    void EnterFreeplay()
    {
        InGame.instance.StartFreePlay();
        var bridge = InGame.instance.bridge;
        var sim = bridge?.simulation;
        if (sim != null)
        {
            try { sim.blockAutoPlay = true; sim.matchJustWon = false; }
            catch (Exception e) { LoggerInstance.Msg("freeplay flags: " + e.Message); }
        }
        try
        {
            var nb = bridge?.TryCast<Il2CppAssets.Scripts.Unity.Bridge.NetworkedUnityToSimulation>();
            if (nb != null) { nb.allowFreeplay = false; nb.allowContinueOrRestart = false; }
        }
        catch (Exception e) { LoggerInstance.Msg("freeplay bridge flags: " + e.Message); }
        LoggerInstance.Msg($"SimRecorder: StartFreePlay (scenario freeplay) at frame {Recorded}, matchJustWon off; paused {Il2CppAssets.Scripts.Simulation.TimeManager.gamePaused} timeScale {Time.timeScale}");
    }

    // Visible, interactable buttons whose label (lowercase) passes `want`: onClick, as a click.
    void PressButtons(Func<string, bool> want)
    {
        foreach (var btn in UnityEngine.Object.FindObjectsOfType<UnityEngine.UI.Button>())
        {
            if (!btn.gameObject.activeInHierarchy || !btn.interactable) continue;
            var label = btn.GetComponentInChildren<Il2CppTMPro.TMP_Text>();
            var text = label == null ? "" : label.text.Trim().ToLowerInvariant();
            if (text.Length == 0 || !want(text)) continue;
            LoggerInstance.Msg($"SimRecorder: pressing '{label.text}' ({PathOf(btn.transform)}) at frame {Recorded}");
            Out?.WriteLine($"# pressed {text.Replace(' ', '_')} {Recorded}");
            try { btn.onClick.Invoke(); } catch (Exception e) { LoggerInstance.Msg("press: " + e.Message); }
        }
    }

    // Why a recording made no progress: time, simulation and on-screen state, to the log.
    void LogStuck()
    {
        try
        {
            var sim = InGame.instance?.bridge?.simulation;
            string s = $"SimRecorder: stuck {StuckSeconds}s at frame {Recorded}/{Sc.frames}: timeScale {Time.timeScale} " +
                $"gamePaused {Il2CppAssets.Scripts.Simulation.TimeManager.gamePaused} coopPaused {Il2CppAssets.Scripts.Simulation.TimeManager.coopPaused} " +
                $"inBetweenRounds {Il2CppAssets.Scripts.Simulation.TimeManager.inBetweenRounds} replayMult {Il2CppAssets.Scripts.Simulation.TimeManager.replayTimeScaleMultiplier}";
            if (sim != null)
                s += $" round {sim.GetCurrentRound()} elapsed {sim.time.elapsed} simCalls {SimCalls} matchJustWon {sim.matchJustWon} blockAutoPlay {sim.blockAutoPlay} freeplay {FreeplayEntered}";
            if (InGame.instance != null) s += $" matchStarted {InGame.instance.matchStarted}";
            LoggerInstance.Msg(s);
            var names = new List<string>();
            foreach (var t in UnityEngine.Object.FindObjectsOfType<RectTransform>())
            {
                var n = t.gameObject.name;
                if (t.gameObject.activeInHierarchy && (n.Contains("Popup") || n.Contains("Panel") || n.Contains("Screen")) && names.Count < 40)
                    names.Add(n);
            }
            LoggerInstance.Msg("on screen: " + string.Join(", ", names));
            var buttons = new List<string>();
            foreach (var btn in UnityEngine.Object.FindObjectsOfType<UnityEngine.UI.Button>())
            {
                if (!btn.gameObject.activeInHierarchy || buttons.Count >= 40) continue;
                var label = btn.GetComponentInChildren<Il2CppTMPro.TMP_Text>();
                buttons.Add($"{btn.gameObject.name}='{(label == null ? "" : label.text.Trim())}'{(btn.interactable ? "" : "(off)")}");
            }
            LoggerInstance.Msg("buttons: " + string.Join(", ", buttons));
            Out?.WriteLine("# stuck " + s.Substring("SimRecorder: stuck ".Length));
        }
        catch (Exception e) { LoggerInstance.Msg("stuck diagnostics: " + e.Message); }
    }

    internal void Done(string why)
    {
        // (The profile's Double Cash / Fast Track back as they were, whatever ended the run.)
        RestoreProfileExtras();
        if (Time.captureDeltaTime != 0f) Time.captureDeltaTime = 0f;
        PerfClose(why);
        BakeSnapshotPatch.Flush();
        Out?.WriteLine("# end " + why);
        Out?.Flush();
        LoggerInstance.Msg($"SimRecorder: real cursor kept out {SimCursorBlock.Blocked} times");
        SimCursorBlock.Blocked = 0;
        Out?.Dispose();
        Out = null;
        FxOut?.WriteLine("# end " + why);
        FxOut?.Flush();
        FxOut?.Dispose();
        FxOut = null;
        LoggerInstance.Msg("SimRecorder done: " + why);
        phase = -1;
        if (Speed > 1) Il2CppAssets.Scripts.Simulation.TimeManager.replayTimeScaleMultiplier = 1;
        if (batch && Sc != null)
        {
            LoggerInstance.Msg($"SimRecorder finished {Sc.name}: {why}");
            try { if (batchFile != null) File.Delete(batchFile); } catch (Exception e) { LoggerInstance.Msg("batch delete: " + e.Message); }
            batchFile = null;
            // A performance run removed the recorder's patches: the rest need a fresh launch.
            if (Sc.perf || NextBatchFile() == null) { Application.Quit(); return; }
            phase = 40;
            wait = 0;
            return;
        }
        if (Sc != null && Sc.quit) Application.Quit();
    }
}

// A recording never really ends the game: InGame.OnVictory (map completion, Monkey Money, XP,
// achievements, stats, analytics) and InGame.Lose (stats, analytics) are skipped while a
// scenario runs; end screens come only from Scenario.end, which opens them without either.
/// PropManager.CreateProps (VERIFIED-DECOMP 58.2: PropManager.OnInitialised @0x18127ffa0 calls it outside
/// the editor): a custom map's props go in here, each prop area through Map.CreatePropArea(area, true)
/// @0x181294c80, which sells towers CanPlace now refuses (FindAndDestroyTowersIfInInvalidLocations
/// @0x180f56d30). Phase 1 places a custom map's towers only after it ran.
/// PolyLineNodes / CurvedLineNodes / BezierLineNodes.GetPointInfo (@0x1814b0e80 / @0x1814a81b0 /
/// @0x1814a71c0) read each child node's native Transform.position while the map's paths are built.
/// The prefix records those children (Transform.position and localPosition as raw float bits, plus
/// the parent chain) for DumpMap's `node` lines: export_map.py's world_f32 is checked against them
/// (Spillway's rotated, mirrored "Curve" nodes are 1 ulp off).
[HarmonyPatch]
static class LineNodesCapturePatch
{
    internal static readonly List<string> Lines = new();
    internal static readonly HashSet<IntPtr> Seen = new();
    static IEnumerable<System.Reflection.MethodBase> TargetMethods()
    {
        foreach (var t in new[] { typeof(Il2CppAssets.Scripts.Unity.Map.PolyLineNodes), typeof(Il2CppAssets.Scripts.Unity.Map.CurvedLineNodes), typeof(Il2CppAssets.Scripts.Unity.Map.BezierLineNodes) })
            foreach (var mi in t.GetMethods(System.Reflection.BindingFlags.Instance | System.Reflection.BindingFlags.Public | System.Reflection.BindingFlags.NonPublic | System.Reflection.BindingFlags.DeclaredOnly))
                if (mi.Name == "GetPointInfo") yield return mi;
    }
    static void Prefix(Component __instance)
    {
        try
        {
            if (__instance == null || !Seen.Add(__instance.Pointer)) return;
            var pa = __instance.transform;
            var chain = new StringBuilder();
            for (var up = pa; up != null; up = up.parent) chain.Insert(0, (chain.Length > 0 ? "/" : "") ).Insert(0, up.name);
            string kind = __instance.GetIl2CppType().Name;
            for (int i = 0; i < pa.childCount; i++)
            {
                var tr = pa.GetChild(i);
                var p = tr.position; var l = tr.localPosition;
                Lines.Add($"node {kind} {chain.ToString().Replace(' ', '_')} {i} {Recorder.Bits(p.x)} {Recorder.Bits(p.y)} {Recorder.Bits(p.z)} {Recorder.Bits(l.x)} {Recorder.Bits(l.y)} {Recorder.Bits(l.z)} {Recorder.F(p.x)} {Recorder.F(p.y)} {Recorder.F(p.z)}");
            }
        }
        catch (Exception e) { Lines.Add("node error " + e.Message); }
    }
}

/// Scenario btd6_mods: UI.LoadGame starts the game from InGameData.Editable, so its modPackage
/// (+0xe8) is the downloaded package then (RuntimeModService.ResolveRunMods plays it). A package of
/// ours left there from an earlier batch scenario is taken out again.
[HarmonyPatch]
static class ModLoadGamePatch
{
    static IEnumerable<System.Reflection.MethodBase> TargetMethods() =>
        typeof(UI).GetMethods(System.Reflection.BindingFlags.Instance | System.Reflection.BindingFlags.Public | System.Reflection.BindingFlags.DeclaredOnly).Where(m => m.Name == "LoadGame");
    static Il2CppAssets.Scripts.Unity.GameEditor.Modding.ModPackageModel last;
    static void Prefix()
    {
        try
        {
            var d = InGameData.Editable;
            if (d == null) return;
            if (Recorder.ModPackage != null)
            {
                d.modPackage = Recorder.ModPackage;
                last = Recorder.ModPackage;
                MelonLogger.Msg("SimRecorder: LoadGame with the btd6_mods package");
            }
            else if (last != null && d.modPackage != null && d.modPackage.Pointer == last.Pointer)
            {
                d.modPackage = null;
                last = null;
            }
        }
        catch (Exception e) { MelonLogger.Msg("SimRecorder: modPackage: " + e.Message); }
    }
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.MapEditorBehaviors.PropManager), nameof(Il2CppAssets.Scripts.Simulation.MapEditorBehaviors.PropManager.CreateProps))]
static class PropsCreatedPatch
{
    static void Postfix()
    {
        Recorder.PropsCreated = true;
        Recorder.PropsCreatedAt = Time.realtimeSinceStartup;
    }
}

/// MapEditorSceneController.Bake (@0x180e8bc70): TakeSnapshot (@0x180e8f830) renders the custom map's
/// terrain, areas, paths and stamps into one texture (snapShot), shown on a quad under Environment.
/// Saved read-only as CustomMap_<CODE>_bake.png for the clone's custom-map visuals.
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Unity.UI_New.InGame.EditorMenus.MapEditorSceneController), nameof(Il2CppAssets.Scripts.Unity.UI_New.InGame.EditorMenus.MapEditorSceneController.Bake))]
static class BakeSnapshotPatch
{
    static int bakes;
    static Texture2D pending;
    static string pendingPath;
    /// Writes the last bake's PNG (Recorder.Done).
    internal static void Flush()
    {
        if (pending == null) return;
        try { File.WriteAllBytes(pendingPath, ImageConversion.EncodeToPNG(pending).ToArray()); MelonLogger.Msg("SimRecorder: bake written " + Path.GetFileName(pendingPath)); }
        catch (Exception e) { MelonLogger.Msg("SimRecorder: bake write failed: " + e.GetType().Name + " " + e.Message); }
        UnityEngine.Object.Destroy(pending);
        pending = null;
    }
    static void Postfix(Il2CppAssets.Scripts.Unity.UI_New.InGame.EditorMenus.MapEditorSceneController __instance)
    {
        var code = Recorder.Sc?.custom_map;
        if (string.IsNullOrEmpty(code)) return;
        RenderTexture prev = RenderTexture.active;
        try
        {
            var tex = __instance.snapShot;
            if (tex == null) { MelonLogger.Msg("SimRecorder: bake: no snapShot"); return; }
            int w = tex.width, h = tex.height;
            var rt = tex.TryCast<RenderTexture>();
            RenderTexture tmp = null;
            if (rt == null)
            {
                // (A plain texture: blit it to a temporary RenderTexture to read it.)
                tmp = RenderTexture.GetTemporary(w, h, 0, RenderTextureFormat.ARGB32);
                Graphics.Blit(tex, tmp);
            }
            RenderTexture.active = rt ?? tmp;
            var t2 = new Texture2D(w, h, TextureFormat.RGBA32, false);
            t2.ReadPixels(new Rect(0, 0, w, h), 0, 0);
            RenderTexture.active = prev;
            if (tmp != null) RenderTexture.ReleaseTemporary(tmp);
            var png = Path.Combine(MelonLoader.Utils.MelonEnvironment.UserDataDirectory, "SimRecorder", "CustomMap_" + code + "_bake.png");
            // (Encoded and written when the scenario ends (Flush): the encode is a long frame, and
            // the game opened its pause menu after it.)
            if (pending != null) UnityEngine.Object.Destroy(pending);
            pending = t2;
            pendingPath = png;
            // Row order: ReadPixels and EncodeToPNG keep Unity's orientation (texture row 0 = bottom =
            // the PNG's last row), so the PNG is the texture upright; uvStartsAtTop is the graphics
            // API's own storage order, for reference.
            MelonLogger.Msg($"SimRecorder: bake {++bakes}: {tex.GetIl2CppType().Name} {w}x{h} format {(rt != null ? rt.format.ToString() : "-")} -> {Path.GetFileName(png)} at the end (PNG top row = texture top; uvStartsAtTop {SystemInfo.graphicsUVStartsAtTop})");
        }
        catch (Exception e) { MelonLogger.Msg("SimRecorder: bake save failed: " + e.GetType().Name + " " + e.Message); }
        finally { RenderTexture.active = prev; }
    }
}

/// The boss game's profile / UI / leaderboard side, skipped while recording (a scenario's boss game
/// has no boss event record in the profile; each threw a NullReferenceException out of the bridge,
/// x_boss_*). VERIFIED-DECOMP 58.2, none calls into the simulation or the bridge:
/// - Btd6Player.BossEventBestRound @0x18179d870 (from InGame.RoundEnd): the record's best round.
/// - InGame.BossDefeated @0x180dc4d50 (BridgeMessagingDelegates.OnBossDefeatedEvent): achievements,
///   HasDefeatedBossTier / DefeatedBossTier, leaderboard score submission (online), analytics, menus.
/// - InGame.CheckForMissedBossTierRewards @0x180dc93a0: Btd6Player.DefeatedBossTier only.
/// - InGame.CheckBossScoreEventSubmission / CheckBossTierEventSubmission: social-season stats.
/// - Btd6Player.HasDefeatedBossTier (false) / DefeatedBossTier / CompleteBossEvent: the record itself.
[HarmonyPatch]
static class NoBossProfilePatch
{
    static readonly HashSet<string> logged = new();
    static IEnumerable<System.Reflection.MethodBase> TargetMethods()
    {
        var p = typeof(Il2CppAssets.Scripts.Unity.Player.Btd6Player);
        foreach (var n in new[] { "BossEventBestRound", "DefeatedBossTier", "CompleteBossEvent" })
            yield return AccessTools.Method(p, n);
        foreach (var n in new[] { "BossDefeated", "CheckForMissedBossTierRewards", "CheckBossScoreEventSubmission", "CheckBossTierEventSubmission" })
            yield return AccessTools.Method(typeof(InGame), n);
    }
    static bool Prefix(System.Reflection.MethodBase __originalMethod)
    {
        if (Recorder.Sc == null) return true;
        if (logged.Add(__originalMethod.Name)) MelonLogger.Msg($"SimRecorder: skipped {__originalMethod.DeclaringType.Name}.{__originalMethod.Name} (boss profile/UI only)");
        return false;
    }
}

/// InGame.EndTrackAnalytics (@0x180dcdce0, from InGame.Quit) while a scenario is loaded (incl. the batch's
/// QuitToMainMenu, phase 40): analytics only (bridge reads, AnalyticsManager posts). Its
/// RetrieveTopScoreAndPostAnalytics (@0x180ddcdb0) reads the boss event record and threw on x_boss_*.
/// (On InternalGatherCosmetics, not GetPlayerCosmetics: Il2CppInterop's trampoline for GetPlayerCosmetics fails on
/// its Nullable<bool> argument (NullReferenceException in Buffer.Memmove, 2026-12-24: every map load timed out).
/// GetPlayerCosmetics' normal path fills the selected tower skins into the info, then returns
/// InternalGatherCosmetics(info, enabled Trophy Store items); an empty info from there is its
/// disablePlayerCosmetics result.)
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Models.CosmeticHelper), "InternalGatherCosmetics")]
static class NoTrophyCosmeticsPatch
{
    static int N(Il2CppSystem.Object d) { try { return d == null ? 0 : d.Cast<Il2CppSystem.Collections.ICollection>().Count; } catch (Exception) { return -1; } }
    /// A scenario's own items (trophy, skins): @0x1813a2d10 looks each id up (TrophyStoreItems.GetStoreItem) and adds its looks; it never asks
    /// whether the player owns it (GetPlayerCosmetics hands it the enabled ones). A fresh info, so none of the profile's skins shows.
    static void Prefix(ref Il2CppAssets.Scripts.Models.PlayerCosmeticInfo cosmetics, ref Il2CppSystem.Collections.Generic.IEnumerable<string> enabledStoreItems)
    {
        if (!Recorder.ShowTrophy) return;
        if (!ProfileLock.On) { Recorder.CosmeticNote = "refused: no profile lock"; MelonLogger.Error("SimRecorder: trophy items refused, no profile lock"); return; }
        var store = Il2CppAssets.Scripts.Data.GameData.Instance.trophyStoreItems;
        var ids = new Il2CppSystem.Collections.Generic.List<string>();
        unknown.Clear();
        foreach (var id in Recorder.Sc.trophy) { if (store.GetStoreItem(id) == null) unknown.Add(id); else ids.Add(id); }
        var info = new Il2CppAssets.Scripts.Models.PlayerCosmeticInfo();
        worn = "";
        foreach (var kv in Recorder.Sc.skins)
        {
            var id = SkinId(kv.Key, kv.Value);
            if (id == null) { unknown.Add(kv.Key + "=" + kv.Value); continue; }
            var t = new Il2CppAssets.Scripts.Models.TowerCosmetics();
            t.fullSkin = id;
            info.towerCosmetics[kv.Key] = t;
            worn += $" worn {kv.Key}={kv.Value}";
        }
        cosmetics = info;
        enabledStoreItems = ids.Cast<Il2CppSystem.Collections.Generic.IEnumerable<string>>();
    }
    static readonly List<string> unknown = new();
    static string worn = "";

    /// A scenario names a skin by its SkinData.skinName ("CyberQuincySkinName"), but the game's skin id is the asset's name ("Cyber Quincy":
    /// HeroSkinButton.UpdateVisuals @0x180c1e920 compares the player's selected skin with Object.name). With an id SkinManager.GetSkin
    /// doesn't know, ApplyCosmeticsToTowerModel (@0x18139d310) hands a null skin on and the match never loads. Null = no such skin (not worn).
    static string SkinId(string hero, string skin)
    {
        foreach (var d in Il2CppAssets.Scripts.Data.GameData.Instance.skinsData.SkinList.items)
            if (d != null && d.baseTowerName == hero && (d.skinName == skin || d.name == skin))
                return Il2CppAssets.Scripts.Data.Skins.SkinManager.GetSkin(d.name) != null ? d.name : null;
        return null;
    }

    static void Postfix(ref Il2CppAssets.Scripts.Models.PlayerCosmeticInfo __result)
    {
        if (!Recorder.NoTrophy && !Recorder.ShowTrophy || __result == null) return;
        var r = __result;
        string skins = "";
        try { if (r.towerCosmetics != null) foreach (var kv in r.towerCosmetics) skins += (skins == "" ? "" : ",") + kv.Key; } catch (Exception) { }
        Recorder.CosmeticNote = $"towerCosmetics {N(r.towerCosmetics)} [{skins}] bloonAssetChanges {N(r.bloonAssetChanges)} bloonDecals {N(r.bloonDecals)} bloonPopFX {N(r.bloonPopFX)} globalBloonPopFX {(string.IsNullOrEmpty(r.globalBloonPopFX) ? "-" : r.globalBloonPopFX)} powerAssetChanges {N(r.powerAssetChanges)} frontier {N(r.frontierTowerCosmetics)}";
        if (Recorder.ShowTrophy)
        {
            if (ProfileLock.On) Recorder.CosmeticNote = $"asked {Recorder.Sc.trophy.Count} skins {Recorder.Sc.skins.Count} unknown [{string.Join(",", unknown)}] " + Recorder.CosmeticNote + worn;
            else Recorder.CosmeticNote = "refused: no profile lock";
            MelonLogger.Msg("SimRecorder: Trophy Store items shown in memory only: " + Recorder.CosmeticNote);
            return;
        }
        MelonLogger.Msg("SimRecorder: player cosmetics hidden (no_trophy): " + Recorder.CosmeticNote);
        __result = new Il2CppAssets.Scripts.Models.PlayerCosmeticInfo();
    }
}

[HarmonyPatch(typeof(InGame), "EndTrackAnalytics")]
static class NoEndAnalyticsPatch
{
    static bool logged;
    static bool Prefix()
    {
        if (Recorder.Sc == null) return true;
        if (!logged) { logged = true; MelonLogger.Msg("SimRecorder: skipped InGame.EndTrackAnalytics (analytics only)"); }
        return false;
    }
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Unity.Player.Btd6Player), nameof(Il2CppAssets.Scripts.Unity.Player.Btd6Player.HasDefeatedBossTier))]
static class NoBossTierQueryPatch
{
    static bool Prefix(ref bool __result)
    {
        if (Recorder.Sc == null) return true;
        __result = false;
        return false;
    }
}

/// The real mouse kept out of the game (2026-12-23: 179 of the differing recordings had cursor frames, which
/// steer Heli Pilot / Dartling / Ace / Chinook through FollowTouchSetting): while a scenario sets up or records,
/// Simulation.Input.InputManager.SetCursor gets an inactive cursor at 0,0 (the state of a run with the mouse off
/// the window), unless the scenario sets real_cursor. Counted; a frame whose cursor is still active writes
/// "# cursor_leak".
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Input.InputManager), nameof(Il2CppAssets.Scripts.Simulation.Input.InputManager.SetCursor))]
static class SimCursorBlock
{
    internal static int Blocked;
    internal static bool Setting;
    /// The scripted pointer for recorded frame n: (x, y, active).
    internal static (float x, float y, bool on) At(int n)
    {
        var pts = Recorder.Sc?.pointer;
        (float, float, bool) r = (0f, 0f, false);
        if (pts == null) return r;
        foreach (var e in pts)
        {
            if (e == null || e.Count < 4 || e[0] > n) break;
            r = ((float)e[1], (float)e[2], e[3] != 0);
        }
        return r;
    }
    /// Before each simulated frame (SimFramePatch prefix): the pointer for the frame about to run.
    internal static void Apply(Simulation sim, int next)
    {
        if (Recorder.Sc == null || Recorder.Sc.real_cursor || Recorder.Sc.mouse_steps.Count == 0) return;
        var (x, y, on) = At(next);
        var im = sim.GetInputManager(InGame.instance.bridge.GetInputId());
        if (im == null) return;
        Setting = true;
        try { im.SetCursor(x, y, on, false); } finally { Setting = false; }
    }
    static void Prefix(ref float __0, ref float __1, ref bool __2)
    {
        if (Recorder.Sc == null || Recorder.Sc.real_cursor) return;
        var (x, y, on) = At(Recorder.Recorded + 1);
        if (!Setting && (__2 != on || __0 != x || __1 != y)) Blocked++;
        __0 = x; __1 = y; __2 = on;
    }
}

/// MenuManager.OpenPauseMenu while a scenario sets up or records: skipped (the 6 custom maps stuck at
/// frame 0 paused, PauseScreenUI loaded ~1 s after the bake PNG's frame hitch). The caller is logged.
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Unity.Menu.MenuManager), nameof(Il2CppAssets.Scripts.Unity.Menu.MenuManager.OpenPauseMenu))]
static class NoPauseMenuPatch
{
    static bool Prefix()
    {
        if (!Recorder.Running || Recorder.AllowPause) return true;
        var st = Environment.StackTrace.Split('\n').Skip(1).Take(8).Select(x => x.Trim());
        MelonLogger.Msg("SimRecorder: blocked MenuManager.OpenPauseMenu while recording; from " + string.Join(" | ", st));
        return false;
    }
}

/// A recording or capture launch never writes the owner's profile (2026-12-22: tonight's runs overwrote the Tutorial
/// save, removed the Logs / BB ones and added XP, tower XP, games played and unlock progress). Every change a run makes
/// to ProfileModel stays in memory and is gone when the game exits. On (ProfileLock.On, never cleared in the process)
/// from OnInitializeMelon, before login and the first save, when a scenario.json, a batch/ file or a profile_lock.txt
/// marker younger than 15 minutes is there; an older one (left behind by a crash) leaves the game idle with saving on.
///  1. The saves skipped: Btd6Player.SaveNow (@0x1817ae110); OnlineProfileManager.Upload / RunUpload (the server;
///     a completed Task returned); LiNK FileKeyValueStorage.Save(key, bytes) (@0x1833b5200, where every LiNK file
///     save ends: GetFilePath then File.WriteAllBytes) and PlayerPrefsKeyValueStorage.Save. (Player<T>.SaveAndGetBinary
///     is not patched: its local write goes through the storage Save, and the string it returns stays the real one.)
///  2. The disk under them, for a path inside a LiNK profile folder (...\local\link\...): File.WriteAll* /
///     AppendAll* and File.Move / Copy / Replace / Delete do nothing. A FileStream constructor that writes (a FileAccess
///     with Write, or no FileAccess and a FileMode other than Open / OpenOrCreate) is sent to
///     UserData/SimRecorder/profile_sink/ through `ref string __0`, if the self-test shows that takes effect;
///     otherwise such a FileStream logs an error and ends the process before the constructor runs. (Rewriting
///     __args has no effect on these native calls: profile-lock-1, 2026-12-22.) Reads are never touched.
///  3. A self-test before the menu, required for the start: every target found and patched; WriteAllBytes on a test
///     path of the same shape does nothing, also over an existing file; that file still reads back with its own
///     content (ReadAllBytes, OpenRead, FileStream Open/Read); Copy / Move / Delete leave it alone; a skipped Upload
///     is a completed Task. (The FileStream redirect is tried and logged, not required.) Anything wrong: logged, no
///     scenario, Application.Quit (with layer 1 already on).
static class ProfileLock
{
    internal static bool On, Patching;
    /// FileStream: 0 trying (the self-test), 1 the redirect takes effect, -1 it doesn't (a write ends the process).
    internal static int FsRedirect;
    internal static string Sink;
    internal static readonly Type[] Classes = { typeof(ProfileLockSaves), typeof(ProfileLockUpload), typeof(ProfileLockFileStream), typeof(ProfileLockFileWrite), typeof(ProfileLockFileOps) };
    /// Applies the lock's patches (the first time here, again after a perf run's UnpatchSelf).
    internal static void Apply(HarmonyLib.Harmony h)
    {
        Patching = true;
        foreach (var c in Classes) h.CreateClassProcessor(c, true).Patch();   // (allowUnannotatedType)
    }
    internal static int Redirected, Skipped, Saves;
    internal const double MaxAgeMinutes = 15;
    internal static double AgeMinutes(string p) => (DateTime.UtcNow - File.GetLastWriteTimeUtc(p)).TotalMinutes;
    internal static bool InProfile(string p) => p != null && p.Replace('/', '\\').IndexOf("\\local\\link\\", StringComparison.OrdinalIgnoreCase) >= 0;
    internal static string Redirect(string p, string how)
    {
        if (!On || !InProfile(p)) return p;
        Redirected++;
        MelonLogger.Msg($"SimRecorder: profile write sent to the sink ({how} {Path.GetFileName(p)})");
        return Path.Combine(Sink, Path.GetFileName(p));
    }
    internal static bool Allow(string op, string a, string b = null)
    {
        if (!On || (!InProfile(a) && !InProfile(b))) return true;
        Skipped++;
        MelonLogger.Msg($"SimRecorder: profile file {op} skipped ({Path.GetFileName(a)}{(b != null ? " -> " + Path.GetFileName(b) : "")})");
        return false;
    }
    internal static bool Skip(System.Reflection.MethodBase m)
    {
        if (!On) return true;
        Saves++;
        MelonLogger.Msg("SimRecorder: profile save skipped (" + m.DeclaringType?.Name + "." + m.Name + ")");
        return false;
    }
    internal static void LogTotals(string when) =>
        MelonLogger.Msg($"SimRecorder: profile lock {when}: saves skipped {Saves}, writes sent to the sink {Redirected}, file operations skipped {Skipped}");

    static Type T(string n) => AccessTools.TypeByName(n);
    /// Every method the lock must have patched (null entries = not found).
    internal static List<(string name, System.Reflection.MethodBase m)> Required()
    {
        var r = new List<(string, System.Reflection.MethodBase)>();
        void Add(string n, System.Reflection.MethodBase m) => r.Add((n, m));
        Add("Btd6Player.SaveNow", AccessTools.Method(typeof(Il2CppAssets.Scripts.Unity.Player.Btd6Player), "SaveNow"));
        Add("OnlineProfileManager.Upload", AccessTools.Method(typeof(Il2CppAssets.Scripts.Utils.OnlineProfileManager), "Upload"));
        Add("OnlineProfileManager.RunUpload", AccessTools.Method(typeof(Il2CppAssets.Scripts.Utils.OnlineProfileManager), "RunUpload"));
        var fk = T("Il2CppNinjaKiwi.LiNK.Client.LocalStorage.FileKeyValueStorage");
        Add("FileKeyValueStorage.Save", fk == null ? null : AccessTools.Method(fk, "Save", new[] { typeof(string), typeof(Il2CppInterop.Runtime.InteropTypes.Arrays.Il2CppStructArray<byte>) }));
        var pp = T("Il2CppNinjaKiwi.LiNK.Client.LocalStorage.PlayerPrefsKeyValueStorage");
        Add("PlayerPrefsKeyValueStorage.Save", pp == null ? null : AccessTools.Method(pp, "Save", new[] { typeof(string), typeof(Il2CppInterop.Runtime.InteropTypes.Arrays.Il2CppStructArray<byte>) }));
        Add("File.WriteAllBytes", AccessTools.Method(typeof(Il2CppSystem.IO.File), "WriteAllBytes", new[] { typeof(string), typeof(Il2CppInterop.Runtime.InteropTypes.Arrays.Il2CppStructArray<byte>) }));
        foreach (var m in ProfileLockFileOps.Targets()) Add("File." + m.Name + "/" + m.GetParameters().Length, m);
        foreach (var c in ProfileLockFileStream.Targets()) Add("FileStream.ctor/" + c.GetParameters().Length, c);
        return r;
    }

    /// Turns the lock on, then proves it; false = quit now.
    internal static bool Start(HarmonyLib.Harmony h, string dir)
    {
        // Order: nothing hooked yet, patch, then On, then the checks and the self-test.
        bool early = false;
        try
        {
            foreach (var (name, m) in Required())
            {
                var info = m == null ? null : HarmonyLib.Harmony.GetPatchInfo(m);
                if (info != null && info.Prefixes.Any(p => p.owner == h.Id)) { MelonLogger.Error("SimRecorder: profile lock: hooked before the start: " + name); early = true; }
            }
            if (!early) MelonLogger.Msg("SimRecorder: profile lock: nothing hooked before the start");
        }
        catch (Exception e) { MelonLogger.Error("SimRecorder: profile lock: the before-start check threw " + e.Message); }
        try { Apply(h); }
        catch (Exception e) { MelonLogger.Error("SimRecorder: profile lock: patching threw " + e.GetType().Name + ": " + e.Message); }
        On = true;
        Sink = Path.Combine(dir, "profile_sink");
        try
        {
            if (Directory.Exists(Sink)) Directory.Delete(Sink, true);
            Directory.CreateDirectory(Sink);
            bool ok = true;
            var req = Required();
            int nFs = req.Count(x => x.name.StartsWith("FileStream")), nOps = req.Count(x => x.name.StartsWith("File.") && !x.name.StartsWith("File.WriteAllBytes"));
            MelonLogger.Msg($"SimRecorder: profile lock: {nFs} FileStream constructors, {nOps} File operations");
            if (nFs < 5 || nOps < 5) { MelonLogger.Error("SimRecorder: profile lock: fewer than 5 FileStream constructors or File operations found"); ok = false; }
            foreach (var (name, m) in req)
            {
                var info = m == null ? null : HarmonyLib.Harmony.GetPatchInfo(m);
                if (info == null || !info.Prefixes.Any(p => p.owner == h.Id)) { MelonLogger.Error("SimRecorder: profile lock: not patched: " + name + (m == null ? " (not found)" : "")); ok = false; }
            }
            MelonLogger.Msg($"SimRecorder: profile lock: {req.Count} methods checked");

            // The test folder has the profile folder's shape; it is never the owner's. keep.Save is made again
            // before each check, so one failure doesn't fail the others.
            var pd = Path.Combine(dir, "profile_lock_selftest", "960090", "local", "link", "PRODUCTION", "current");
            if (Directory.Exists(pd)) Directory.Delete(pd, true);
            Directory.CreateDirectory(pd);
            var keep = Path.Combine(pd, "keep.Save");
            var content = new byte[] { 7, 8, 9, 10 };
            string P(string n) => Path.Combine(pd, n);
            void Fresh() { foreach (var f in Directory.GetFiles(pd)) File.Delete(f); File.WriteAllBytes(keep, content); }   // (System.IO: never patched)
            bool Same(byte[] a) => a != null && a.SequenceEqual(content);
            bool Check(string what, bool c) { MelonLogger.Msg($"SimRecorder: profile lock self-test {what}: {(c ? "ok" : "FAILED")}"); return c; }
            var one = new Il2CppInterop.Runtime.InteropTypes.Arrays.Il2CppStructArray<byte>(1);
            byte[] ReadStream(Il2CppSystem.IO.FileStream s) { var b = new List<byte>(); int x; while ((x = s.ReadByte()) >= 0) b.Add((byte)x); s.Close(); return b.ToArray(); }

            Fresh(); Il2CppSystem.IO.File.WriteAllBytes(P("a.tmp"), one);
            ok &= Check("WriteAllBytes skipped", !File.Exists(P("a.tmp")));
            Fresh(); Il2CppSystem.IO.File.WriteAllBytes(keep, one);
            ok &= Check("WriteAllBytes over a file", Same(File.ReadAllBytes(keep)));
            Fresh(); ok &= Check("ReadAllBytes", Same(Il2CppSystem.IO.File.ReadAllBytes(keep)));
            Fresh(); ok &= Check("OpenRead", Same(ReadStream(Il2CppSystem.IO.File.OpenRead(keep))));
            Fresh(); ok &= Check("FileStream Open Read", Same(ReadStream(new Il2CppSystem.IO.FileStream(keep, Il2CppSystem.IO.FileMode.Open, Il2CppSystem.IO.FileAccess.Read, Il2CppSystem.IO.FileShare.Read))));
            Fresh(); Il2CppSystem.IO.File.Copy(keep, P("d.tmp"), true);
            ok &= Check("Copy", Same(File.ReadAllBytes(keep)) && !File.Exists(P("d.tmp")));
            Fresh(); Il2CppSystem.IO.File.Move(keep, P("e.tmp"));
            ok &= Check("Move", File.Exists(keep) && Same(File.ReadAllBytes(keep)) && !File.Exists(P("e.tmp")));
            Fresh(); Il2CppSystem.IO.File.Delete(keep);
            ok &= Check("Delete", File.Exists(keep) && Same(File.ReadAllBytes(keep)));
            var t = Il2CppAssets.Scripts.Utils.OnlineProfileManager.Upload(null, null);
            ok &= Check("Upload returns a completed Task", t != null && t.IsCompleted);

            // Tried, not required: does `ref string __0` move a FileStream write to the sink? (FsRedirect 0 = trying.)
            FsRedirect = 0;
            Fresh();
            var fs = new Il2CppSystem.IO.FileStream(P("b.tmp"), Il2CppSystem.IO.FileMode.Create); fs.WriteByte(1); fs.Close();
            fs = new Il2CppSystem.IO.FileStream(P("c.tmp"), Il2CppSystem.IO.FileMode.OpenOrCreate, Il2CppSystem.IO.FileAccess.Write, Il2CppSystem.IO.FileShare.None); fs.WriteByte(1); fs.Close();
            bool redirects = !File.Exists(P("b.tmp")) && !File.Exists(P("c.tmp")) && File.Exists(Path.Combine(Sink, "b.tmp")) && File.Exists(Path.Combine(Sink, "c.tmp"));
            FsRedirect = redirects ? 1 : -1;
            MelonLogger.Msg(redirects ? "SimRecorder: profile lock: FileStream writes to a profile path go to the sink"
                                      : "SimRecorder: profile lock: the FileStream redirect doesn't take effect: a FileStream write to a profile path ends the game");
            Fresh();
            MelonLogger.Msg("SimRecorder: profile lock self-test " + (ok ? "ok" : "FAILED"));
            Redirected = Skipped = Saves = 0;
            if (Directory.Exists(Sink)) foreach (var f in Directory.GetFiles(Sink)) File.Delete(f);
            return ok;
        }
        catch (Exception e) { MelonLogger.Error("SimRecorder: profile lock self-test threw " + e.GetType().Name + ": " + e.Message); return false; }
    }
}

/// Saves that return nothing: skipped.
// (No [HarmonyPatch]: MelonLoader's PatchAll never sees it; only ProfileLock.Apply patches it, so an idle game hooks nothing.)
static class ProfileLockSaves
{
    static bool Prepare() => ProfileLock.Patching;
    static IEnumerable<System.Reflection.MethodBase> TargetMethods()
    {
        yield return AccessTools.Method(typeof(Il2CppAssets.Scripts.Unity.Player.Btd6Player), "SaveNow");
        var arr = typeof(Il2CppInterop.Runtime.InteropTypes.Arrays.Il2CppStructArray<byte>);
        foreach (var n in new[] { "Il2CppNinjaKiwi.LiNK.Client.LocalStorage.FileKeyValueStorage", "Il2CppNinjaKiwi.LiNK.Client.LocalStorage.PlayerPrefsKeyValueStorage" })
        {
            var t = AccessTools.TypeByName(n);
            var m = t == null ? null : AccessTools.Method(t, "Save", new[] { typeof(string), arr });
            if (m != null) yield return m;   // (a missing one fails the self-test)
        }
    }
    static bool Prefix(System.Reflection.MethodBase __originalMethod) => ProfileLock.Skip(__originalMethod);
}

/// OnlineProfileManager.Upload / RunUpload (static, return Il2CppSystem.Threading.Tasks.Task; Upload's only caller
/// is SaveNow, which awaits nothing but is skipped too, RunUpload's is Upload): skipped with a completed Task, so
/// anything that waits on it goes on at once.
// (No [HarmonyPatch]: MelonLoader's PatchAll never sees it; only ProfileLock.Apply patches it, so an idle game hooks nothing.)
static class ProfileLockUpload
{
    static bool Prepare() => ProfileLock.Patching;
    static IEnumerable<System.Reflection.MethodBase> TargetMethods()
    {
        yield return AccessTools.Method(typeof(Il2CppAssets.Scripts.Utils.OnlineProfileManager), "Upload");
        yield return AccessTools.Method(typeof(Il2CppAssets.Scripts.Utils.OnlineProfileManager), "RunUpload");
    }
    static bool Prefix(System.Reflection.MethodBase __originalMethod, ref Il2CppSystem.Threading.Tasks.Task __result)
    {
        if (ProfileLock.Skip(__originalMethod)) return true;
        __result = Il2CppSystem.Threading.Tasks.Task.CompletedTask;
        return false;
    }
}

/// FileStream(path, mode[, access, share, ...]): a write into a profile folder goes to the sink; reads stay.
// (No [HarmonyPatch]: MelonLoader's PatchAll never sees it; only ProfileLock.Apply patches it, so an idle game hooks nothing.)
static class ProfileLockFileStream
{
    static bool Prepare() => ProfileLock.Patching;
    internal static IEnumerable<System.Reflection.MethodBase> Targets() =>
        AccessTools.GetDeclaredConstructors(typeof(Il2CppSystem.IO.FileStream))
            .Where(c => { var p = c.GetParameters(); return p.Length >= 2 && p[0].ParameterType == typeof(string) && p[1].ParameterType == typeof(Il2CppSystem.IO.FileMode); });
    static IEnumerable<System.Reflection.MethodBase> TargetMethods() => Targets();
    static void Prefix(ref string __0, object[] __args)
    {
        if (!ProfileLock.On || __args.Length < 2 || !ProfileLock.InProfile(__0)) return;
        try
        {
            int mode = Convert.ToInt32(__args[1]);
            // FileMode: 1 CreateNew, 2 Create, 3 Open, 4 OpenOrCreate, 5 Truncate, 6 Append; FileAccess: 1 Read, 2 Write, 3 ReadWrite.
            bool writes = __args.Length >= 3 ? (Convert.ToInt32(__args[2]) & 2) != 0 : mode != 3 && mode != 4;
            if (!writes)
            {
                if (__args.Length == 2 && mode == 4) MelonLogger.Msg("SimRecorder: profile FileStream OpenOrCreate (read/write) left in place: " + Path.GetFileName(__0));
                return;
            }
            if (ProfileLock.FsRedirect >= 0) { __0 = ProfileLock.Redirect(__0, "FileStream"); return; }
            // The redirect doesn't take effect: the constructor would write the owner's file, so the game ends here,
            // before it runs (Application.Quit would let it run and save on the way out).
            MelonLogger.Error("SimRecorder: profile lock: a FileStream write to the profile (" + Path.GetFileName(__0) + "): ending the game now");
            ProfileLock.LogTotals("at the forced end");
            System.Diagnostics.Process.GetCurrentProcess().Kill();
        }
        catch (Exception e) { MelonLogger.Error("SimRecorder: profile lock FileStream prefix: " + e.Message); }
    }
}

/// File.WriteAllBytes / WriteAllText / WriteAllLines / AppendAll* on a profile path: nothing happens.
// (No [HarmonyPatch]: MelonLoader's PatchAll never sees it; only ProfileLock.Apply patches it, so an idle game hooks nothing.)
static class ProfileLockFileWrite
{
    static bool Prepare() => ProfileLock.Patching;
    static IEnumerable<System.Reflection.MethodBase> TargetMethods() =>
        AccessTools.GetDeclaredMethods(typeof(Il2CppSystem.IO.File))
            .Where(m => (m.Name.StartsWith("WriteAll") || m.Name.StartsWith("AppendAll")) && m.GetParameters().Length >= 2
                        && m.GetParameters()[0].ParameterType == typeof(string) && m.ReturnType == typeof(void));
    static bool Prefix(System.Reflection.MethodBase __originalMethod, object[] __args) =>
        ProfileLock.Allow(__originalMethod.Name, __args.Length > 0 ? __args[0] as string : null);
}

/// File.Move / Copy / Replace / Delete on a profile path: nothing happens.
// (No [HarmonyPatch]: MelonLoader's PatchAll never sees it; only ProfileLock.Apply patches it, so an idle game hooks nothing.)
static class ProfileLockFileOps
{
    static bool Prepare() => ProfileLock.Patching;
    internal static IEnumerable<System.Reflection.MethodBase> Targets() =>
        AccessTools.GetDeclaredMethods(typeof(Il2CppSystem.IO.File))
            .Where(m => (m.Name == "Move" || m.Name == "Copy" || m.Name == "Replace" || m.Name == "Delete") && m.ReturnType == typeof(void)
                        && m.GetParameters().Length >= 1 && m.GetParameters()[0].ParameterType == typeof(string));
    static IEnumerable<System.Reflection.MethodBase> TargetMethods() => Targets();
    static bool Prefix(System.Reflection.MethodBase __originalMethod, object[] __args) =>
        ProfileLock.Allow(__originalMethod.Name, __args.Length > 0 ? __args[0] as string : null, __args.Length > 1 ? __args[1] as string : null);
}

[HarmonyPatch(typeof(InGame), nameof(InGame.OnVictory))]
static class NoVictoryPatch
{
    static bool Prefix()
    {
        if (Recorder.Sc == null) return true;
        MelonLogger.Msg("SimRecorder: blocked InGame.OnVictory (no rewards or profile changes)");
        if (Recorder.Sc.freeplay && InGame.instance != null && !Recorder.FreeplayEntered)
        {
            // Pressed as the Freeplay button would be: on the next OnUpdate (Recorder.EnterFreeplay),
            // not here inside Simulation.Simulate's RoundEnd.
            Recorder.FreeplayEntered = true;
            Recorder.FreeplayPending = true;
            Recorder.Out?.WriteLine($"# freeplay {Recorder.Recorded}");
        }
        return false;
    }
}

[HarmonyPatch(typeof(InGame), nameof(InGame.Lose))]
static class NoLosePatch
{
    static bool Prefix()
    {
        if (Recorder.Sc == null) return true;
        if (Recorder.Sc.defeat_action == "continue" || Recorder.Sc.defeat_action == "restart")
        {
            MelonLogger.Msg("SimRecorder: InGame.Lose runs (defeat_action " + Recorder.Sc.defeat_action + ")");
            return true;
        }
        MelonLogger.Msg("SimRecorder: blocked InGame.Lose");
        return false;
    }
}

// Btd6Player.DrainXP (InGame.RoundEnd): what the round earned, the player's rank XP and each
// tower's ("X frame total id:xp ...").
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Unity.Player.Btd6Player), nameof(Il2CppAssets.Scripts.Unity.Player.Btd6Player.DrainXP))]
static class DrainXpPatch
{
    static void Prefix(Il2CppAssets.Scripts.Unity.Bridge.Xp xpToDrain)
    {
        var w = Recorder.Out;
        var xp = xpToDrain;
        if (Recorder.Sc == null || w == null || xp == null) return;
        var sb = new StringBuilder($"X {Recorder.Recorded} {Recorder.F(xp.account)}");
        if (xp.towers != null)
            foreach (var kv in xp.towers) sb.Append(' ').Append(kv.Key).Append(':').Append(Recorder.F(kv.Value));
        w.WriteLine(sb.ToString());
    }
}

// (No Harmony patch on Targetting.CanHitMoab: its by-ref Vector3 offset doesn't survive the
// Il2CppInterop trampoline, and the game then aims at the MOAB's centre (moab_* recordings made with it,
// 2026-11-15, were wrong and re-recorded).)

// RotateToTarget.ApplyRotation (with rotprobe): "RP frame tower targetX targetY targetZ
// towerX towerY rotationBefore" before it runs, and "RQ frame tower rotationAfter" after.
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.RotateToTarget), nameof(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.RotateToTarget.ApplyRotation))]
static class RotProbePatch
{
    static void Prefix(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.RotateToTarget __instance)
    {
        var w = Recorder.Out;
        if (Recorder.Sc == null || w == null || !Recorder.Sc.rotprobe || !Recorder.InDetail) return;
        try
        {
            var at = __instance.attack; var t = at.tower; var tp = at.target.Position;
            w.WriteLine($"RP {Recorder.Recorded} {t.Id.Id} {Recorder.F(tp.x)} {Recorder.F(tp.y)} {Recorder.F(tp.z)} {Recorder.F(t.Position.X)} {Recorder.F(t.Position.Y)} {Recorder.F(t.Rotation)}");
        }
        catch { }
    }
    static void Postfix(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.RotateToTarget __instance)
    {
        var w = Recorder.Out;
        if (Recorder.Sc == null || w == null || !Recorder.Sc.rotprobe || !Recorder.InDetail) return;
        try { var t = __instance.attack.tower; w.WriteLine($"RQ {Recorder.Recorded} {t.Id.Id} {Recorder.F(t.Rotation)}"); } catch { }
    }
}

// Bloon.SetRotation on MOAB-class bloons: "SR frame bloon r rotationAfter" (with canhitmoab).
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Bloons.Bloon), nameof(Il2CppAssets.Scripts.Simulation.Bloons.Bloon.SetRotation))]
static class SetRotationPatch
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Bloons.Bloon __instance, float __0)
    {
        var w = Recorder.Out;
        if (Recorder.Sc == null || w == null || !Recorder.Sc.canhitmoab || !Recorder.InDetail) return;
        try { if (__instance.bloonModel.isMoab) w.WriteLine($"SR {Recorder.Recorded} {__instance.Id.Id} {Recorder.F(__0)} {Recorder.F(__instance.Rotation)}"); } catch { }
    }
}

// Attack.GetPathSegmentsInRangeFast (with segprobe): "SG frame tower range from(x y z) | path:min:inRange:canSeeCamo:lineOfSight ..."
// (read-only postfix: the list it returns).
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Attack), nameof(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Attack.GetPathSegmentsInRangeFast))]
static class SegProbePatch
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Attack __instance, float __0,
        Il2CppSystem.Collections.Generic.List<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.PathSegmentInRange> __result)
    {
        var w = Recorder.Out;
        var sc = Recorder.Sc;
        if (sc == null || !sc.segprobe || (w != null && (Recorder.Recorded < sc.segprobe_from || Recorder.Recorded > sc.segprobe_to))) return;
        try
        {
            var tw = __instance.tower;
            var sb = new StringBuilder($"SG {Recorder.Recorded} {tw?.Id.Id} {Recorder.F(__0)} {Recorder.F(tw.Position.X)} {Recorder.F(tw.Position.Y)} {Recorder.F(tw.Position.Z)} |");
            if (__result != null)
                for (int i = 0; i < __result.Count; i++)
                {
                    var r = __result[i];
                    sb.Append($" {Recorder.F(r.segment.min)}:{(r.inRange ? 1 : 0)}{(r.canSeeCamo ? 1 : 0)}{(r.lineOfSight ? 1 : 0)}");
                }
            if (w != null) w.WriteLine(sb.ToString()); else Recorder.PreLines.Add(sb.ToString());
        }
        catch (System.Exception e) { w?.WriteLine($"SG err {e.GetType().Name} {e.Message}"); }
    }
}

// Map area probe (with areaprobe, read-only): "AC frame create|destroy name id", around
// Map.FindAndDestroyTowersIfInInvalidLocations "AZ frame pre|post area | tower:z:areaPlacedOn ...",
// and each Map.CanPlace with a tower "ACP frame tower result foundAreaName:id".
static class AreaProbe
{
    public static bool On => Recorder.Sc != null && Recorder.Sc.areaprobe;
    public static void Line(string l) { var w = Recorder.Out; if (w != null) w.WriteLine(l); else Recorder.PreLines.Add(l); }
    public static string Towers()
    {
        var sb = new StringBuilder();
        try
        {
            var ts = InGame.instance.bridge.simulation.factory.GetFactory<Il2CppAssets.Scripts.Simulation.Towers.Tower>().up.list;
            for (int j = 0; j < ts.Count; j++)
            {
                var t = ts[j];
                if (t == null || t.IsDestroyed) continue;
                sb.Append($" {t.Id.Id}:{Recorder.F(t.Position.Z)}:{t.areaPlacedOn}");
            }
        }
        catch (System.Exception e) { sb.Append($" err {e.GetType().Name}"); }
        return sb.ToString();
    }
    public static string Name(Il2CppAssets.Scripts.Simulation.Track.Area a)
    {
        if (a == null) return "null";
        try { return $"{a.areaModel?.name}:{a.GetAreaID()}"; } catch { return "?"; }
    }
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Track.Map), nameof(Il2CppAssets.Scripts.Simulation.Track.Map.FindAndDestroyTowersIfInInvalidLocations))]
static class AreaProbeFindPatch
{
    static void Prefix(Il2CppAssets.Scripts.Simulation.Track.Area __0) { if (AreaProbe.On) AreaProbe.Line($"AZ {Recorder.Recorded} pre {AreaProbe.Name(__0)} |{AreaProbe.Towers()}"); }
    static void Postfix(Il2CppAssets.Scripts.Simulation.Track.Area __0) { if (AreaProbe.On) AreaProbe.Line($"AZ {Recorder.Recorded} post {AreaProbe.Name(__0)} |{AreaProbe.Towers()}"); }
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Track.Map), nameof(Il2CppAssets.Scripts.Simulation.Track.Map.CreateArea))]
static class AreaProbeCreatePatch
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Track.Area __result) { if (AreaProbe.On) AreaProbe.Line($"AC {Recorder.Recorded} create {AreaProbe.Name(__result)} |{AreaProbe.Towers()}"); }
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Track.Map), nameof(Il2CppAssets.Scripts.Simulation.Track.Map.CanPlace))]
static class AreaProbeCanPlacePatch
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Towers.Tower __2, object __3, bool __result)
    {
        if (!AreaProbe.On || __2 == null) return;
        string found = "-";
        try
        {
            var r = __3 as Il2CppAssets.Scripts.Simulation.Track.CanPlaceReturnData;
            if (r != null) found = AreaProbe.Name(r.areaPlacedOn);
        }
        catch (System.Exception e) { found = "err " + e.GetType().Name; }
        AreaProbe.Line($"ACP {Recorder.Recorded} {__2.Id.Id} {(__result ? 1 : 0)} {found} z {Recorder.F(__2.Position.Z)} placed {__2.areaPlacedOn}");
    }
}

// Attack.GetPathSegmentsInRange (with segprobe): as SegProbePatch, "SGR ..." (InitTargetPathSegments' list).
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Attack), nameof(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Attack.GetPathSegmentsInRange))]
static class SegProbeRangePatch
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Attack __instance, float __0,
        Il2CppSystem.Collections.Generic.List<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.PathSegmentInRange> __result)
    {
        var w = Recorder.Out;
        var sc = Recorder.Sc;
        if (sc == null || !sc.segprobe || (w != null && (Recorder.Recorded < sc.segprobe_from || Recorder.Recorded > sc.segprobe_to))) return;
        try
        {
            var tw = __instance.tower;
            var sb = new StringBuilder($"SGR {Recorder.Recorded} {tw?.Id.Id} {Recorder.F(__0)} {Recorder.F(tw.Position.X)} {Recorder.F(tw.Position.Y)} {Recorder.F(tw.Position.Z)} |");
            if (__result != null)
                for (int i = 0; i < __result.Count; i++)
                {
                    var r = __result[i];
                    sb.Append($" {Recorder.F(r.segment.min)}:{(r.inRange ? 1 : 0)}{(r.canSeeCamo ? 1 : 0)}{(r.lineOfSight ? 1 : 0)}");
                }
            if (w != null) w.WriteLine(sb.ToString()); else Recorder.PreLines.Add(sb.ToString());
        }
        catch (System.Exception e) { w?.WriteLine($"SGR err {e.GetType().Name} {e.Message}"); }
    }
}

// TargetSupplierSharedRange.PressTheGridsTogether (with segprobe): "SP frame | min:inRange:canSeeCamo:lineOfSight ..."
// (read-only postfix: the pressed list Advanced Intel's attack targets on).
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.TargetSupplierSharedRange), "PressTheGridsTogether")]
static class SharedPressProbe
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.TargetSupplierSharedRange __instance,
        Il2CppSystem.Collections.Generic.List<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.PathSegmentInRange> __result)
    {
        var w = Recorder.Out;
        var sc = Recorder.Sc;
        if (sc == null || !sc.segprobe) return;
        try
        {
            var sb = new StringBuilder($"SP {Recorder.Recorded} |");
            if (__result != null)
                for (int i = 0; i < __result.Count; i++)
                {
                    var r = __result[i];
                    sb.Append($" {Recorder.F(r.segment.min)}:{(r.inRange ? 1 : 0)}{(r.canSeeCamo ? 1 : 0)}{(r.lineOfSight ? 1 : 0)}");
                }
            if (w != null) w.WriteLine(sb.ToString()); else Recorder.PreLines.Add(sb.ToString());
        }
        catch (System.Exception e) { w?.WriteLine($"SP err {e.GetType().Name} {e.Message}"); }
    }
}

// Area.Intersects(from, to, ...) returning true (with segprobe): "AI frame area from(x y) to(x y) ip(x y) edge p0 p1".
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Track.Area), nameof(Il2CppAssets.Scripts.Simulation.Track.Area.Intersects),
    new[] { typeof(Il2CppAssets.Scripts.Simulation.SMath.Vector2), typeof(Il2CppAssets.Scripts.Simulation.SMath.Vector2),
            typeof(Il2CppAssets.Scripts.Simulation.SMath.Vector2), typeof(Il2CppAssets.Scripts.Simulation.SMath.Vector2), typeof(Il2CppAssets.Scripts.Simulation.SMath.Vector2) },
    new[] { ArgumentType.Normal, ArgumentType.Normal, ArgumentType.Ref, ArgumentType.Ref, ArgumentType.Ref })]
static class AreaIntersectsProbe
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Track.Area __instance, Il2CppAssets.Scripts.Simulation.SMath.Vector2 __0,
        Il2CppAssets.Scripts.Simulation.SMath.Vector2 __1, ref Il2CppAssets.Scripts.Simulation.SMath.Vector2 __2,
        ref Il2CppAssets.Scripts.Simulation.SMath.Vector2 __3, ref Il2CppAssets.Scripts.Simulation.SMath.Vector2 __4, bool __result)
    {
        var sc = Recorder.Sc;
        if (sc == null || !sc.segprobe || !__result || Recorder.Out != null) return;
        try
        {
            Recorder.PreLines.Add($"AI {__instance.name} {Recorder.F(__0.x)} {Recorder.F(__0.y)} {Recorder.F(__1.x)} {Recorder.F(__1.y)} ip {Recorder.F(__4.x)} {Recorder.F(__4.y)} edge {Recorder.F(__2.x)} {Recorder.F(__2.y)} {Recorder.F(__3.x)} {Recorder.F(__3.y)}");
        }
        catch { }
    }
}

// RotateToTarget.ApplyRotation (with canhitmoab): "RT frame tower targetPos(x y z) towerRotation"
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.RotateToTarget), nameof(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.RotateToTarget.ApplyRotation))]
static class ApplyRotationPatch
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.RotateToTarget __instance)
    {
        var w = Recorder.Out;
        if (Recorder.Sc == null || w == null || !Recorder.Sc.canhitmoab || !Recorder.InDetail) return;
        try
        {
            var at = __instance.attack; var tw = at?.tower;
            var tp = at.target.Position;
            w.WriteLine($"RT {Recorder.Recorded} {tw?.Id.Id} {Recorder.F(tp.x)} {Recorder.F(tp.y)} {Recorder.F(tp.z)} {Recorder.F(tw.Rotation)} tw {Recorder.F(tw.Position.X)} {Recorder.F(tw.Position.Y)} {Recorder.F(tw.Position.Z)}");
        }
        catch (System.Exception e) { w.WriteLine($"RT err {e.GetType().Name} {e.Message}"); }
    }
}

// Hero.AddXp: "HX frame amount xpBefore xpAfter levelsGainedThisRound heroXpMultiplier
// endOfRoundHeroXpScale" (Simulation.DistributeXpToHeroes scales the round's XP by both).
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Hero), nameof(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Hero.AddXp))]
static class HeroAddXpPatch
{
    static float before;
    static void Prefix(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Hero __instance) { try { before = __instance.xp; } catch { } }
    static void Postfix(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Hero __instance, float amount)
    {
        var w = Recorder.Out;
        if (Recorder.Sc == null || w == null) return;
        try
        {
            var sim = InGame.instance?.bridge?.simulation;
            var m = sim?.model;
            w.WriteLine($"HX {Recorder.Recorded} {Recorder.F(amount)} {Recorder.F(before)} {Recorder.F(__instance.xp)} {__instance.levelsGainedThisRound} {(m != null ? Recorder.F(m.heroXpMultiplier) : "-")} {(sim != null ? Recorder.F(sim.endOfRoundHeroXpScale) : "-")}");
        }
        catch (System.Exception e) { w.WriteLine($"HX {Recorder.Recorded} err {e.GetType().Name}"); }
    }
}

[HarmonyPatch(typeof(Simulation), nameof(Simulation.Simulate))]
static class SimulatePatch
{
    static readonly HashSet<string> reported = new();
    internal static void Reset() => reported.Clear();

    // One section of the frame; its first failure is logged with the cause, the rest skipped.
    static void Part(string name, Action a)
    {
        try { a(); }
        catch (Exception e)
        {
            if (reported.Add(name)) MelonLogger.Error($"SimRecorder {name}: {e}");
        }
    }

    // Round-timed and spec-index actions (TowerSpec place_round / sell_round / upgrades[].round /
    // abilities, Scenario.spec_index), after the frame-timed ones: each on its spec's own tower,
    // each written to the body as the harness's "# place / # upgrade / # sell / # tability" line.
    static void SpecActions(Simulation sim)
    {
        var sc = Recorder.Sc;
        int f = Recorder.Recorded;
        for (int q = 0; q < Recorder.Later.Count; q++)
            if (Recorder.Later[q].due <= f)
            {
                var act = Recorder.Later[q].act;
                Recorder.Later.RemoveAt(q--);
                Part("later", act);
            }
        int shown = -1;
        Part("spec_round", () => shown = sim.GetCurrentRound() + 1);
        bool RoundHit(int r, string key) => r > 0 && shown >= r && Recorder.RoundDone.Add(key);
        Part("sends", () => Coop.Sends(sim, f, RoundHit));
        for (int k = 0; k < sc.towers.Count; k++)
        {
            var ts = sc.towers[k];
            int kk = k;
            if (ts.place_frame < 0 && RoundHit(ts.place_round, "p " + k))
                Part("place_round", () =>
                {
                    var model = Recorder.ModelFor(sim, ts.id);
                    var before = Recorder.TowerIds(sim);
                    var ok = Recorder.PlaceAt(sim, ts, model);
                    Recorder.Remember(sim, kk, before);
                    MelonLogger.Msg($"SimRecorder placed {ts.id} at {ts.x},{ts.y} round {ts.place_round} frame {f}: {ok}");
                    Recorder.Out?.WriteLine($"# place {kk} {f}");
                    Recorder.Out?.WriteLine($"# placed {ts.id} {f} {ok}");
                    if (Recorder.CheckedLine(sim, kk, ts, f, ok) is string cl) Recorder.Out?.WriteLine(cl);
                    if (!ok && ts.@checked) Recorder.Out?.WriteLine($"# refused {kk}");
                });
            for (int j = 0; j < ts.upgrades.Count; j++)
            {
                var u = ts.upgrades[j];
                bool now = u.round > 0 ? RoundHit(u.round, $"u {k} {j}") : (sc.spec_index && u.frame == f);
                if (!now) continue;
                Part("upgrade_spec", () =>
                {
                    var tw = Recorder.SpecTower(sim, kk);
                    if (tw == null) { MelonLogger.Msg($"SimRecorder upgrade spec {kk}: no tower"); return; }
                    int mi = Recorder.MainIndex(sim, tw);
                    var bridge = InGame.instance.bridge;
                    int actor = Coop.Input(u.by >= 0 ? u.by : ts.owner);
                    if (Coop.On && u.by >= 0 && u.by != ts.owner) Recorder.Out?.WriteLine($"# coop_try upgrade {mi} {u.path} {u.by} {f}");
                    var before = tw.towerModel.name;
                    int cid = ++Recorder.upgradeCid;
                    Il2CppSystem.Action<bool> cb = (Il2CppSystem.Action<bool>)(ok => { Recorder.UpgradeAnswers[cid] = ok; MelonLogger.Msg($"SimRecorder upgrade callback {ok}"); });
                    if (u.path == 3)
                    {
                        float cost = 0;
                        bool can = sim.towerManager.CanUpgradeTowerParagon(tw, actor, ref cost, 0);
                        MelonLogger.Msg($"SimRecorder paragon can {can} cost {cost}");
                        bridge.UpgradeTowerParagon(actor, tw.Id, 0, cb);
                    }
                    else bridge.UpgradeTower(actor, tw.Id, u.path, 0, cb);
                    if (!tw.IsDestroyed) Recorder.SetPoint(tw, ts, kk);
                    // (The replay forces every "# upgrade" line: one the game refused (no cash, path closed,
                    // max tier) is written "# upgrade_refused mi path f model" instead, 2026-12-23. The
                    // purchase lands with the next frame, so it is judged then: UpgradeChecks.)
                    Recorder.UpgradeChecks.Add((tw.Id.Id, before, mi, u.path, f, cid));
                    MelonLogger.Msg($"SimRecorder upgrade spec {kk} (tower {mi}) path {u.path} at frame {f}: {before} -> {(tw.IsDestroyed ? "(gone)" : tw.towerModel.name)}");
                });
            }
            bool sellNow = ts.sell_round > 0 ? RoundHit(ts.sell_round, "s " + k) : (sc.spec_index && ts.sell_frame == f);
            if (sellNow)
                Part("sell_spec", () =>
                {
                    var tw = Recorder.SpecTower(sim, kk);
                    if (tw == null) { MelonLogger.Msg($"SimRecorder sell spec {kk}: no tower"); return; }
                    int mi = Recorder.MainIndex(sim, tw);
                    var bridge = InGame.instance.bridge;
                    var name = tw.towerModel.name;
                    double before = Coop.Total(sim);
                    if (Coop.On && ts.sell_by >= 0 && ts.sell_by != ts.owner)
                    {
                        // (Someone else's tower: what the game answers is read two frames on.)
                        bridge.SellTower(Coop.Input(ts.sell_by), tw.Id);
                        Recorder.Out?.WriteLine($"# coop_try sell {mi} {ts.sell_by} {f}");
                        Recorder.Later.Add((f + 2, () => Recorder.Out?.WriteLine($"# coop_result sell {mi} {ts.sell_by} {f} {(tw.IsDestroyed ? 1 : 0)}")));
                        return;
                    }
                    bridge.SellTower(Coop.Input(ts.owner), tw.Id);
                    MelonLogger.Msg($"SimRecorder sold spec {kk} (tower {mi}) {name} at frame {f}: cash {before} -> {Coop.Total(sim)}");
                    Recorder.Out?.WriteLine($"# sell {mi} {f}");
                    Recorder.Out?.WriteLine($"# sold {mi} {name} {f} {tw.IsDestroyed}");
                });
            for (int j = 0; j < ts.abilities.Count; j++)
            {
                var a = ts.abilities[j];
                bool now = a.round > 0 ? RoundHit(a.round, $"a {k} {j}") : a.frame == f;
                if (!now) continue;
                Part("tower_ability", () =>
                {
                    var tw = Recorder.SpecTower(sim, kk);
                    if (tw == null) { MelonLogger.Msg($"SimRecorder ability spec {kk}: no tower"); return; }
                    int mi = Recorder.MainIndex(sim, tw);
                    var bridge = InGame.instance.bridge;
                    int actor = Coop.Input(a.by >= 0 ? a.by : ts.owner);
                    var alts = bridge.GetAllAbilities(actor, true);
                    int seen = 0;
                    for (int q = 0; q < alts.Count; q++)
                    {
                        var at = alts[q];
                        var ab = at?.ability;
                        if (ab == null || ab.tower == null || ab.tower.Id.Id != tw.Id.Id) continue;
                        var mname = at.model?.name ?? "?";
                        bool match = string.IsNullOrEmpty(a.name) ? seen++ == a.index : mname.Contains(a.name);
                        if (!match) continue;
                        if (a.target >= 0 || a.point.Count == 2)
                        {
                            // Targeted: the input-data action (UnityToSimulation.ApplyAbilityCustomInputData).
                            var data = new Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Abilities.CustomInputData();
                            int ti = -1;
                            if (a.target >= 0)
                            {
                                var tt = Recorder.SpecTower(sim, a.target);
                                if (tt == null)
                                {
                                    MelonLogger.Msg($"SimRecorder ability {mname} of spec {kk}: no target tower (spec {a.target})");
                                    Recorder.Out?.WriteLine($"# tability_missing {kk} {f} target {a.target}");
                                    return;
                                }
                                ti = Recorder.MainIndex(sim, tt);
                                data.objectIdValue = tt.Id;
                            }
                            float px = a.point.Count == 2 ? a.point[0] : 0f, py = a.point.Count == 2 ? a.point[1] : 0f;
                            if (a.point.Count == 2) data.vector2Value = new Il2CppAssets.Scripts.Simulation.SMath.Vector2(px, py);
                            {
                                // The UI's checks (AbilitySpec.ui).
                                var (valid, list) = Recorder.UiValidTargets(sim, ab, a.target >= 0 ? Recorder.SpecTower(sim, a.target) : null);
                                string place = "-";
                                if (a.target >= 0 && a.point.Count == 2)
                                    place = Recorder.UiCanDrop(Recorder.SpecTower(sim, a.target), px, py) ? "1" : "0";
                                Recorder.Out?.WriteLine($"# tabilityat_ui {mi} {mname.Replace(' ', '_')} {f} valid {valid} place {place} list {list}");
                                if (a.ui && (valid == "0" || place == "0"))
                                {
                                    Recorder.Out?.WriteLine($"# tabilityat_refused {mi} {mname.Replace(' ', '_')} {f}");
                                    MelonLogger.Msg($"SimRecorder targeted ability {mname} of spec {kk} at frame {f}: refused by the UI checks (valid {valid}, place {place})");
                                    return;
                                }
                            }
                            int uses = ab.activationsThisGame;
                            float cd = ab.CooldownRemaining;
                            bridge.ApplyAbilityCustomInputData(actor, tw.Id, ab.Id, data);
                            // (ActivateAbility is queued: the result is read a frame later.)
                            Recorder.Out?.WriteLine($"# tabilityat {mi} {mname.Replace(' ', '_')} {f} {ti} {Recorder.F(px)} {Recorder.F(py)} -");
                            int towerId = tw.Id.Id;
                            Recorder.Later.Add((f + 1, () =>
                            {
                                bool fired = ab.activationsThisGame > uses;
                                if (fired) Recorder.Out?.WriteLine($"AB {towerId} {mname}");
                                Recorder.Out?.WriteLine($"# tabilityat_result {mi} {mname.Replace(' ', '_')} {f} {(fired ? 1 : 0)} uses {uses} {ab.activationsThisGame} cooldown {Recorder.F(cd)} {Recorder.F(ab.CooldownRemaining)} at {Recorder.Recorded}");
                                MelonLogger.Msg($"SimRecorder targeted ability {mname} of spec {kk} (tower {mi}) at frame {f}, target spec {a.target} (tower {ti}) point {px},{py}: {(fired ? "activated" : "not activated")} by frame {Recorder.Recorded}; uses {uses} -> {ab.activationsThisGame}, cooldown {cd} -> {ab.CooldownRemaining}, active {ab.IsActive}");
                            }));
                            return;
                        }
                        if (a.points.Count > 0)
                        {
                            var arr = new Il2CppInterop.Runtime.InteropTypes.Arrays.Il2CppStructArray<Il2CppAssets.Scripts.Simulation.SMath.Vector2>(a.points.Count);
                            var txt = new List<string>();
                            for (int q2 = 0; q2 < a.points.Count; q2++)
                            {
                                float x = a.points[q2].Count > 0 ? a.points[q2][0] : 0f, y = a.points[q2].Count > 1 ? a.points[q2][1] : 0f;
                                arr[q2] = new Il2CppAssets.Scripts.Simulation.SMath.Vector2(x, y);
                                txt.Add($"{Recorder.F(x)},{Recorder.F(y)}");
                            }
                            bridge.ApplyTargetTypeData(actor, tw.Id, tw.TargetType, arr);
                            var pd = new Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Abilities.CustomInputData();
                            pd.vector2ValueArr = arr;
                            bridge.SetAbilityCustomInputData(actor, tw.Id, ab.Id, pd);
                            Recorder.Out?.WriteLine($"# tabilitypoints {mi} {mname.Replace(' ', '_')} {f} {string.Join(";", txt)}");
                        }
                        bool ok = true;
                        if (a.force) ab.Activate(true);
                        else if (ab.IsReady(false) && ab.CanUseAbility()) ab.Activate(false);
                        else ok = false;
                        if (ok) Recorder.Out?.WriteLine($"AB {tw.Id.Id} {mname}");
                        Recorder.Out?.WriteLine($"# tability {mi} {mname.Replace(' ', '_')} {f} {(a.force ? 1 : 0)} {(ok ? 1 : 0)}");
                        MelonLogger.Msg($"SimRecorder ability {mname} of spec {kk} (tower {mi}) at frame {f} force {a.force}: {ok}");
                        return;
                    }
                    MelonLogger.Msg($"SimRecorder ability spec {kk}: no ability {(string.IsNullOrEmpty(a.name) ? "#" + a.index : a.name)}");
                    Recorder.Out?.WriteLine($"# tability_missing {kk} {f}");
                });
            }
        }
        for (int j = 0; j < sc.map_actions.Count; j++)
        {
            var ma = sc.map_actions[j];
            if (ma.frame != f) continue;
            Part("map_action", () => MapActions.Do(sim, ma, f));
        }
    }

    // Wind-carried bloons as the frame starts: "WC id offTrackCount x y distance" (written before
    // the frame's F line, so it belongs to the frame that F line opens).
    static void Prefix(Simulation __instance)
    {
        Recorder.SimCalls++;
        var w = Recorder.Out;
        if (w == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return;
        try { SimCursorBlock.Apply(__instance, Recorder.Recorded + 1); } catch (Exception) { }
        try
        {
            int rf = Recorder.Recorded;
            if (Recorder.Sc.proclist_from >= 0 && rf >= Recorder.Sc.proclist_from && rf <= Recorder.Sc.proclist_to)
            {
                var pl = __instance.process.list;
                for (int k = 0; k < pl.Count; k++)
                {
                    var o = pl[k];
                    if (o == null) { w.WriteLine($"PR {k} null"); continue; }
                    string tn = o.GetIl2CppType().Name;
                    w.WriteLine($"PR {k} {tn} {o.Id.Id} {o.IsDestroyed}");
                }
            }
            var bs = __instance.factory.GetFactory<Bloon>().up.list;
            for (int k = 0; k < bs.Count; k++)
            {
                var b = bs[k];
                if (b == null || b.IsDestroyed || b.offTrackCount <= 0) continue;
                var p = b.Position;
                w.WriteLine($"WC {b.Id.Id} {b.offTrackCount} {Recorder.F(p.X)} {Recorder.F(p.Y)} {Recorder.F(b.distanceTraveled)}");
            }
        }
        catch (Exception) { }
    }

    static void Postfix(Simulation __instance)
    {
        var w = Recorder.Out;
        if (w == null || Recorder.Recorded >= Recorder.Sc.frames) return;
        try { Recorder.JudgeUpgrades(__instance); } catch (Exception e) { w.WriteLine("# upgrade_check err " + e.GetType().Name); }
        Recorder.Recorded++;
        // Powers too: after their frame, through the bridge.
        foreach (var pw in Recorder.Sc.powers)
        {
            if (pw.frame != Recorder.Recorded) continue;
            var spec = pw;
            Part("power", () =>
            {
                var bridge = InGame.instance.bridge;
                var model = Il2CppAssets.Scripts.Unity.Game.instance.model.GetPowerWithId(spec.id);
                bridge.ActivatePower(bridge.GetInputId(), new UnityEngine.Vector2(spec.x, spec.y), model);
                MelonLogger.Msg($"SimRecorder power {spec.id} at {spec.x},{spec.y} frame {Recorder.Recorded}");
            });
        }
        // Geraldo's shop items: after their frame, through the bridge, from the placed Geraldo.
        foreach (var gi in Recorder.Sc.geraldo)
        {
            if (gi.frame != Recorder.Recorded) continue;
            var spec = gi;
            Part("geraldo", () =>
            {
                var bridge = InGame.instance.bridge;
                Il2CppAssets.Scripts.Models.GeraldoItems.GeraldoItemModel model = null;
                foreach (var m in Il2CppAssets.Scripts.Unity.Game.instance.model.geraldoItemModels)
                    if (m.name == spec.item) model = m;
                int gid = -1;
                var e = bridge.GetAllTowers().GetEnumerator().Cast<Il2CppSystem.Collections.IEnumerator>();
                while (e.MoveNext())
                {
                    var tts = e.Current.Cast<Il2CppAssets.Scripts.Unity.Bridge.TowerToSimulation>();
                    if (tts.tower != null && tts.tower.towerModel.baseId == "Geraldo") gid = tts.tower.Id.Id;
                }
                if (model == null || gid < 0) { MelonLogger.Msg($"SimRecorder geraldo: no item {spec.item} or no Geraldo"); return; }
                // (Its first argument is the player's input id: the action is sent as the player's.)
                bridge.PurchaseGeraldoItem(bridge.GetInputId(), new UnityEngine.Vector2(spec.x, spec.y), model);
                MelonLogger.Msg($"SimRecorder geraldo {spec.item} at {spec.x},{spec.y} frame {Recorder.Recorded}");
            });
        }
        // Abilities go off between frames, after the scenario's frame (the clone does the same).
        if (Recorder.Recorded == Recorder.Sc.ability)
            Part("ability", () =>
            {
                var bridge = InGame.instance.bridge;
                var alts = bridge.GetAllAbilities(bridge.GetInputId(), true);
                for (int k = 0; k < alts.Count; k++)
                {
                    if (!string.IsNullOrEmpty(Recorder.Sc.ability_only) && !alts[k].model.name.Contains(Recorder.Sc.ability_only)) continue;
                    alts[k].ability.Activate(true);
                    MelonLogger.Msg($"SimRecorder ability {alts[k].model.name} activated at frame {Recorder.Recorded}");
                }
            });
        if (Recorder.Sc.ability_auto)
            Part("ability_auto", () =>
            {
                var bridge = InGame.instance.bridge;
                var alts = bridge.GetAllAbilities(bridge.GetInputId(), true);
                for (int k = 0; k < alts.Count; k++)
                {
                    // (Each on its own: one ability that throws used to skip every one after it,
                    // every frame; logged once per ability model.)
                    var ab = alts[k]?.ability;
                    if (ab == null) continue;
                    try
                    {
                        if (!ab.IsReady(false) || !ab.CanUseAbility()) continue;
                        ab.Activate(false);
                        Recorder.Out.WriteLine($"AB {ab.tower?.Id.Id ?? -1} {alts[k].model?.name}");
                    }
                    catch (Exception e)
                    {
                        if (reported.Add("ability_auto " + alts[k].model?.name)) MelonLogger.Error($"SimRecorder ability_auto {alts[k].model?.name}: {e}");
                    }
                }
            });
        if (Recorder.Recorded == Recorder.Sc.paragon_investment_frame && Recorder.Sc.paragon_investment >= 0)
            Part("paragon_investment", () =>
            {
                var list = __instance.factory.GetFactory<Tower>().up.list;
                for (int j = 0; j < list.Count; j++)
                {
                    var tw = list[j];
                    if (tw == null || tw.IsDestroyed) continue;
                    Il2CppAssets.Scripts.Simulation.Towers.Behaviors.ParagonTower pt = null;
                    var tb = tw.towerBehaviors?.list;
                    for (int k = 0; tb != null && k < tb.Count && pt == null; k++)
                        pt = tb[k]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.ParagonTower>();
                    if (pt == null) continue;
                    var info = pt.investmentInfo;
                    info.totalInvestment = (float)Recorder.Sc.paragon_investment;
                    pt.investmentInfo = info;
                    // (UpdateDegree @0x181087860 works with the degree and displayDegree it already has:
                    // unset, they come from the investment again. Until 2026-12-22 every _inv / _auto_hi
                    // recording stayed at degree 1, its sub-towers made again.)
                    pt.degree = -1;
                    pt.displayDegree = -1;
                    pt.UpdateDegree();
                    Recorder.Out.WriteLine($"# degree {tw.Id.Id} {pt.GetCurrentDegree()}");
                    MelonLogger.Msg($"SimRecorder paragon investment {info.totalInvestment} degree {pt.GetCurrentDegree()} at frame {Recorder.Recorded}");
                }
            });
        // Towers with a place_frame go in between frames, as the start's placement does.
        for (int k = 0; k < Recorder.Sc.towers.Count; k++)
            if (Recorder.Sc.towers[k].place_frame == Recorder.Recorded)
            {
                var ps = Recorder.Sc.towers[k];
                Part("place", () =>
                {
                    var model = Recorder.ModelFor(__instance, ps.id);
                    var before = Recorder.TowerIds(__instance);
                    var ok = Recorder.PlaceAt(__instance, ps, model);
                    int pk = Recorder.Sc.towers.IndexOf(ps);
                    Recorder.Remember(__instance, pk, before);
                    MelonLogger.Msg($"SimRecorder placed {ps.id} at {ps.x},{ps.y} frame {Recorder.Recorded}: {ok}");
                    Recorder.Out?.WriteLine($"# placed {ps.id} {Recorder.Recorded} {ok}");
                    if (Recorder.CheckedLine(__instance, pk, ps, Recorder.Recorded, ok) is string cl) Recorder.Out?.WriteLine(cl);
                    if (!ok && ps.@checked) Recorder.Out?.WriteLine($"# refused {pk}");
                });
            }
        // Upgrades go in between frames too, through the same call the upgrade buttons make.
        for (int k = 0; k < Recorder.Sc.towers.Count; k++)
            foreach (var u in Recorder.Sc.towers[k].upgrades)
                if (u.frame == Recorder.Recorded && u.round <= 0 && !Recorder.Sc.spec_index)
                {
                    int kk = k, path = u.path;
                    Part("upgrade", () =>
                    {
                        var bridge = InGame.instance.bridge;
                        var list = __instance.factory.GetFactory<Tower>().up.list;
                        int seen = 0;
                        for (int j = 0; j < list.Count; j++)
                        {
                            var tw = list[j];
                            if (tw == null || tw.IsDestroyed) continue;
                            if (seen++ != kk) continue;
                            var before = tw.towerModel.name;
                            Il2CppSystem.Action<bool> cb = (Il2CppSystem.Action<bool>)(ok => MelonLogger.Msg($"SimRecorder upgrade callback {ok}"));
                            if (path == 3)
                            {
                                // The paragon button: UnityToSimulation.UpgradeTowerParagon.
                                float cost = 0;
                                bool can = __instance.towerManager.CanUpgradeTowerParagon(tw, bridge.GetInputId(), ref cost, 0);
                                MelonLogger.Msg($"SimRecorder paragon can {can} cost {cost}");
                                bridge.UpgradeTowerParagon(bridge.GetInputId(), tw.Id, 0, cb);
                            }
                            else bridge.UpgradeTower(bridge.GetInputId(), tw.Id, path, 0, cb);
                            Recorder.SetPoint(tw, Recorder.Sc.towers[kk], kk);
                            MelonLogger.Msg($"SimRecorder upgrade tower {kk} path {path} at frame {Recorder.Recorded}: {before} -> {tw.towerModel.name} worth {tw.worth}");
                            break;
                        }
                    });
                }
        // Merges: BeastHandlerLeash.ApplyCustomInputData's Merge branch (@0x180cfa7d0) is
        // Contribute(the target's leash, this leash, towerModel / towerModelSecond).
        for (int k = 0; k < Recorder.Sc.towers.Count; k++)
            foreach (var m in Recorder.Sc.towers[k].merges)
                if (m.frame == Recorder.Recorded)
                {
                    int kk = k; var mm = m;
                    Part("merge", () =>
                    {
                        var list = __instance.factory.GetFactory<Tower>().up.list;
                        var mains = new List<Tower>();
                        for (int j = 0; j < list.Count; j++)
                        {
                            var tw = list[j];
                            if (tw == null || tw.IsDestroyed || tw.towerModel.isSubTower) continue;
                            mains.Add(tw);
                        }
                        Il2CppAssets.Scripts.Simulation.Towers.Behaviors.BeastHandlerLeash Leash(Tower tw)
                        {
                            var tb = tw.towerBehaviors?.list;
                            for (int q = 0; tb != null && q < tb.Count; q++)
                            {
                                var l = tb[q]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.BeastHandlerLeash>();
                                if (l != null) return l;
                            }
                            return null;
                        }
                        if (kk >= mains.Count || mm.into >= mains.Count) { MelonLogger.Msg($"SimRecorder merge {kk} -> {mm.into}: no tower"); return; }
                        var src = Leash(mains[kk]);
                        var dst = Leash(mains[mm.into]);
                        if (src == null || dst == null) { MelonLogger.Msg($"SimRecorder merge {kk} -> {mm.into}: no leash"); return; }
                        var lm = src.beastHandlerLeashModel;
                        var pm = mm.slot == 0 ? lm.towerModel : lm.towerModelSecond;
                        bool ok = dst.Contribute(src, pm);
                        MelonLogger.Msg($"SimRecorder merge {kk} slot {mm.slot} -> {mm.into} at frame {Recorder.Recorded}: {ok}");
                        Recorder.Out?.WriteLine($"# merged {kk} {mm.into} {mm.slot} {Recorder.Recorded} {ok}");
                    });
                }
        // Tower-menu changes (SetSpec): the mode as SetTargetType, the button as its theme action.
        for (int k = 0; k < Recorder.Sc.towers.Count; k++)
            foreach (var st in Recorder.Sc.towers[k].sets)
                if (st.frame == Recorder.Recorded)
                {
                    int kk = k;
                    var ss = st;
                    Part("set", () =>
                    {
                        var tw = Recorder.SpecTower(__instance, kk);
                        if (!string.IsNullOrEmpty(ss.target))
                        {
                            Il2CppAssets.Scripts.Models.Towers.TargetType tt = null;
                            var tts = tw?.towerModel.targetTypes;
                            for (int j = 0; tts != null && j < tts.Length; j++)
                                if (tts[j].id == ss.target) tt = tts[j];
                            if (tt != null) tw.SetTargetType(tt);
                            Recorder.Out?.WriteLine($"# set {kk} {Recorder.Recorded} target {ss.target} {tt != null}");
                        }
                        if (ss.marked)
                        {
                            tw?.OnTsmThemeAction("SetBountyHunterToggleOn", null);
                            Recorder.Out?.WriteLine($"# set {kk} {Recorder.Recorded} marked 1 {tw != null}");
                        }
                        // Buttons that are not TSM theme actions, by the calls their game buttons make:
                        // "Spell:<CorvusSpellType number>" (the spellbook: UnityToSimulation.ActivateCorvusSpell) and
                        // "Jump:x,y" (Rosalia: ApplyTowerBehaviorCustomInputData "JumpButton"). The written flag is
                        // whether the call could be made. No Recharge press: its button spends Monkey Money.
                        // "Move:x,y" / "MoveSecond:x,y" (Beast Handler's two move buttons: BeastHandlerLeash.ApplyCustomInputData
                        // @0x181021280 reads the buttonId "MoveButton" / "MoveButtonSecond" and the point).
                        if (ss.press.StartsWith("Spell:") || ss.press.StartsWith("Jump:") || ss.press.StartsWith("Move:") || ss.press.StartsWith("MoveSecond:") || ss.press == "Recharge")
                        {
                            bool made = false;
                            if (tw != null)
                            {
                                var bridge = InGame.instance.bridge;
                                if (ss.press.StartsWith("Spell:"))
                                {
                                    var type = (Il2CppAssets.Scripts.Simulation.Corvus.TowerManager.CorvusSpellType)int.Parse(ss.press.Substring(6));
                                    var spell = __instance.GetCorvusManager(tw.owner)?.LookupSpellByType(type);
                                    var model = spell?.model.TryCast<Il2CppAssets.Scripts.Models.CorvusSpells.CorvusSpellModel>();
                                    if (model != null) { bridge.ActivateCorvusSpell(bridge.GetInputId(), model); made = true; }
                                }
                                else if (ss.press.StartsWith("Jump:"))
                                {
                                    var xy = ss.press.Substring(5).Split(',');
                                    var inv = System.Globalization.CultureInfo.InvariantCulture;
                                    Il2CppAssets.Scripts.Simulation.Towers.Behaviors.RosaliaMovement rm = null;
                                    var list = tw.towerBehaviors?.list;
                                    for (int q = 0; rm == null && list != null && q < list.Count; q++)
                                        rm = list[q]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.RosaliaMovement>();
                                    if (rm != null)
                                    {
                                        var data = new Il2CppAssets.Scripts.Simulation.Towers.CustomInputData();
                                        data.buttonId = "JumpButton";
                                        data.towerBehaviorObjectId = rm.Id;
                                        data.vector2Value = new Il2CppAssets.Scripts.Simulation.SMath.Vector2(float.Parse(xy[0], inv), float.Parse(xy[1], inv));
                                        bridge.ApplyTowerBehaviorCustomInputData(bridge.GetInputId(), tw.Id, data);
                                        made = true;
                                    }
                                }
                                else if (ss.press.StartsWith("Move"))
                                {
                                    var xy = ss.press.Substring(ss.press.IndexOf(':') + 1).Split(',');
                                    var inv = System.Globalization.CultureInfo.InvariantCulture;
                                    Il2CppAssets.Scripts.Simulation.Towers.Behaviors.BeastHandlerLeash leash = null;
                                    var list = tw.towerBehaviors?.list;
                                    for (int q = 0; leash == null && list != null && q < list.Count; q++)
                                        leash = list[q]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.BeastHandlerLeash>();
                                    if (leash != null)
                                    {
                                        var data = new Il2CppAssets.Scripts.Simulation.Towers.CustomInputData();
                                        data.buttonId = ss.press.StartsWith("MoveSecond:") ? "MoveButtonSecond" : "MoveButton";
                                        data.towerBehaviorObjectId = leash.Id;
                                        data.vector2Value = new Il2CppAssets.Scripts.Simulation.SMath.Vector2(float.Parse(xy[0], inv), float.Parse(xy[1], inv));
                                        bridge.ApplyTowerBehaviorCustomInputData(bridge.GetInputId(), tw.Id, data);
                                        made = true;
                                    }
                                }
                            }
                            Recorder.Out?.WriteLine($"# set {kk} {Recorder.Recorded} press {ss.press} {made}");
                        }
                        else if (!string.IsNullOrEmpty(ss.press))
                        {
                            if (tw != null)
                            {
                                var bridge = InGame.instance.bridge;
                                var info = new Il2CppAssets.Scripts.Models.TowerSelectionMenuTheme.TSMInfoModel();
                                info.int1 = bridge.GetInputId();
                                bridge.PerformTsmThemeAction(info.int1, tw.Id, ss.press, info);
                                // The bank's two buttons also collect by their own calls: the theme action alone does nothing
                                // (TSMThemeBananaFarm.OnButtonPress @0x180ee38c0).
                                if (ss.press == "Collect") bridge.CollectFromBank(info.int1, tw.Id);
                                if (ss.press == "CollectAll") bridge.CollectFromAllBanks(info.int1);
                            }
                            Recorder.Out?.WriteLine($"# set {kk} {Recorder.Recorded} press {ss.press} {tw != null}");
                        }
                        if (ss.patrol.Count == 2)
                        {
                            var arr = new Il2CppInterop.Runtime.InteropTypes.Arrays.Il2CppStructArray<Il2CppAssets.Scripts.Simulation.SMath.Vector2>(2);
                            var txt = new List<string>();
                            for (int q = 0; q < 2; q++)
                            {
                                arr[q] = new Il2CppAssets.Scripts.Simulation.SMath.Vector2(ss.patrol[q][0], ss.patrol[q][1]);
                                txt.Add($"{Recorder.F(ss.patrol[q][0])},{Recorder.F(ss.patrol[q][1])}");
                            }
                            if (tw != null)
                            {
                                var bridge = InGame.instance.bridge;
                                bridge.ApplyTargetTypeData(bridge.GetInputId(), tw.Id, tw.TargetType, arr);
                            }
                            Recorder.Out?.WriteLine($"# set {kk} {Recorder.Recorded} patrol {string.Join(";", txt)} {tw != null}");
                        }
                    });
                }
        // Sells: the sell button's UnityToSimulation.SellTower (@0x181591b80 -> SellTower_Impl).
        for (int k = 0; k < Recorder.Sc.towers.Count; k++)
            if (Recorder.Sc.towers[k].sell_frame == Recorder.Recorded && !Recorder.Sc.spec_index)
            {
                int kk = k;
                Part("sell", () =>
                {
                    var list = __instance.factory.GetFactory<Tower>().up.list;
                    var mains = new List<Tower>();
                    for (int j = 0; j < list.Count; j++)
                    {
                        var tw = list[j];
                        if (tw == null || tw.IsDestroyed || tw.towerModel.isSubTower) continue;
                        mains.Add(tw);
                    }
                    if (kk >= mains.Count) { MelonLogger.Msg($"SimRecorder sell {kk}: no tower"); return; }
                    var bridge = InGame.instance.bridge;
                    var name = mains[kk].towerModel.name;
                    double before = __instance.GetCash(-1);
                    bridge.SellTower(bridge.GetInputId(), mains[kk].Id);
                    MelonLogger.Msg($"SimRecorder sold tower {kk} {name} at frame {Recorder.Recorded}: cash {before} -> {__instance.GetCash(-1)}");
                    Recorder.Out?.WriteLine($"# sold {kk} {name} {Recorder.Recorded} {mains[kk].IsDestroyed}");
                });
            }
        SpecActions(__instance);
        var sim = __instance;
        long t = -1, rt = -1; int round = -1; double cash = -1, lives = -1;
        Part("time", () => t = sim.time.elapsed);
        Part("roundTime", () => rt = sim.roundTime.elapsed);
        Part("round", () => round = sim.GetCurrentRound());
        Part("cash", () => cash = Coop.Total(sim));
        // (Lives last: older readers take fields 1-4 only.)
        Part("lives", () => lives = sim.Health);
        w.WriteLine($"F {t} {rt} {round} {cash} {lives}");
        // Co-op: each player's own cash, after the frame's line.
        if (Coop.On) Part("coop_cash", () => w.WriteLine("C " + Coop.Each(sim)));
        // Read-only: map areas whose state changed since the last frame: "AA index name active
        // blocker height firstpoint" (area count changes too: map logic / scripts toggling areas).
        Part("areas", () =>
        {
            var ars = sim.map.areas;
            int n = ars == null ? 0 : ars.Count;
            var cur = new System.Collections.Generic.List<string>(n);
            for (int k = 0; k < n; k++)
            {
                var a = ars[k];
                var am = a.areaModel;
                var pts = am?.polygon?.points;
                var line = $"{a.name} {a.isActive} {am?.isBlocker} {Recorder.F(am != null ? am.height : 0f)} {(pts != null && pts.Length > 0 ? Recorder.F(pts[0].x) + "," + Recorder.F(pts[0].y) : "")}";
                // (With areaprobe the whole outline, as "# areapts": a moving area's every frame.)
                if (Recorder.Sc != null && Recorder.Sc.areaprobe && pts != null)
                    for (int q = 1; q < pts.Length; q++) line += $" {Recorder.F(pts[q].x)},{Recorder.F(pts[q].y)}";
                cur.Add(line);
            }
            for (int k = 0; k < n; k++)
                if (k >= Recorder.LastAreas.Count || Recorder.LastAreas[k] != cur[k]) w.WriteLine($"AA {k} {cur[k]}");
            if (n != Recorder.LastAreas.Count) w.WriteLine($"AN {n}");
            Recorder.LastAreas = cur;
        });
        Part("bloons", () =>
        {
            var bs = sim.factory.GetFactory<Bloon>().up.list;
            for (int k = 0; k < bs.Count; k++)
            {
                var b = bs[k];
                if (b == null || b.IsDestroyed) continue;
                var p = b.Position;
                w.WriteLine($"B {b.Id.Id} {b.bloonModel.id} {Recorder.F(b.distanceTraveled)} {Recorder.F(p.X)} {Recorder.F(p.Y)} {b.health}");
                // Read-only: "BS id trackScale baseScale globalBloonScale Radius" (scenario "bloonscale").
                if (Recorder.Sc.bloonscale && Recorder.InDetail) w.WriteLine($"BS {b.Id.Id} {Recorder.F(b.trackScale)} {Recorder.F(b.baseScale)} {Recorder.F(b.globalBloonScale)} {Recorder.F(b.Radius)}");
                // Off its track (MoveWithWind / WindlashBehavior carries): "OT bloon offTrackCount".
                try { if (b.offTrackCount != 0) w.WriteLine($"OT {b.Id.Id} {b.offTrackCount}"); } catch (Exception) { }
                // Its offTrackCount when carried: "BO id count".
                if (b.offTrackCount > 0) w.WriteLine($"BO {b.Id.Id} {b.offTrackCount}");
                // Its Position.z when that isn't 0: "BZ id z".
                if (p.Z != 0f) w.WriteLine($"BZ {b.Id.Id} {Recorder.F(p.Z)}");
                // Its layerId and lineage: "BL id layer a,b,c".
                try
                {
                    var lin = new StringBuilder();
                    if (b.lineage != null) foreach (var x in b.lineage) lin.Append(x).Append(',');
                    w.WriteLine($"BL {b.Id.Id} {b.layerId} {lin}");
                }
                catch (Exception) { }
                // Its DamageOverTime behaviours in Bloon.bloonBehaviors order: "BD id index lastTick
                // model name" (index among all its behaviours).
                try
                {
                    var bbs = b.bloonBehaviors?.list;
                    for (int j = 0; bbs != null && j < bbs.Count; j++)
                    {
                        var dot = bbs[j]?.TryCast<Il2CppAssets.Scripts.Simulation.Bloons.Behaviors.DamageOverTime>();
                        if (dot == null) continue;
                        w.WriteLine($"BD {b.Id.Id} {j} {dot.lastTick} {dot.damageOverTimeModel?.name}");
                    }
                }
                catch (Exception) { }
            }
        });
        // Every stun-like mutator instance on each bloon that has one: "S bloon id:removeAt ..."
        // (TimedMutator order as in Mutable.mutators).
        Part("stuns", () =>
        {
            var bs = sim.factory.GetFactory<Bloon>().up.list;
            for (int k = 0; k < bs.Count; k++)
            {
                var b = bs[k];
                if (b == null || b.IsDestroyed || b.mutators == null) continue;
                var m = b.mutators;
                string line = $"S {b.Id.Id}";
                bool stun = false;
                for (int j = 0; j < m.Count; j++)
                {
                    var tm = m._items[j];
                    if (tm == null || tm.mutator == null) continue;
                    var id = tm.mutator.id ?? "?";
                    stun |= id.Contains("Stun") || id.Contains("SpiritOfTheForest");
                    line += $" {id}:{tm.removeAt}";
                }
                if (stun) w.WriteLine(line);
                // Every status on it (slows, freezes, camo / regrow / fortify removal, stuns, ...):
                // "BM bloon id:removeAt ..." in Mutable.mutators order, whenever it has any.
                if (m.Count > 0) w.WriteLine("BM" + line.Substring(1));
            }
        });
        if (Recorder.Sc.towermuts) Part("towermuts", () =>
        {
            var ts = sim.factory.GetFactory<Tower>().up.list;
            for (int k = 0; k < ts.Count; k++)
            {
                var t = ts[k];
                if (t == null || t.IsDestroyed || t.mutators == null) continue;
                var m = t.mutators;
                var id = t.Id.Id.ToString();
                var sb = new StringBuilder("TM ").Append(id);
                for (int j = 0; j < m.Count; j++)
                {
                    var tm = m._items[j];
                    if (tm == null || tm.mutator == null) continue;
                    sb.Append(' ').Append((tm.mutator.id ?? "?").Replace(' ', '_')).Append(':').Append(tm.mutator.priority);
                }
                var line = sb.ToString();
                if (Recorder.TowerMuts.TryGetValue(id, out var last) && last == line) continue;
                Recorder.TowerMuts[id] = line;
                w.WriteLine(line);
            }
        });
        if (Recorder.Sc.pmprobe && Recorder.InDetail) Part("pmtargets", () =>
        {
            foreach (var kv in sim.map.pathManager.targets)
            {
                var b = kv.Value.bloon;
                if (b == null) { w.WriteLine($"PMT {kv.Key} -1"); continue; }
                w.WriteLine($"PMT {kv.Key} {b.Id.Id} {Recorder.F(b.distanceTraveled)} {Recorder.F(b.PercThroughMap())}");
            }
        });
        // Each path's bloonsList (Path.Process adds them to its segments in this order).
        Part("paths", () =>
        {
            var paths = sim.map.pathManager.paths;
            for (int i = 0; i < paths.Count; i++)
            {
                var l = paths[i].bloonsList.list;
                var sb = new StringBuilder("L ").Append(i);
                for (int k = 0; k < l.Count; k++) sb.Append(' ').Append(l[k].Id.Id);
                w.WriteLine(sb.ToString());
                // Read-only, frames proclist_from..proclist_to: each path segment's bloons as filed:
                // "SG path segment id,id".
                int rf2 = Recorder.Recorded;
                if (Recorder.Sc.proclist_from >= 0 && rf2 >= Recorder.Sc.proclist_from && rf2 <= Recorder.Sc.proclist_to)
                {
                    var segs = paths[i].segments;
                    for (int k = 0; segs != null && k < segs.Length; k++)
                    {
                        var bl = segs[k].bloons;
                        if (bl == null || bl.Count == 0) continue;
                        var sg = new StringBuilder("SG ").Append(i).Append(' ').Append(k).Append(' ');
                        for (int q = 0; q < bl.Count; q++) sg.Append(q == 0 ? "" : ",").Append(bl[q].bloon == null ? -1 : bl[q].bloon.Id.Id).Append(":").Append(Recorder.F(bl[q].distance));
                        w.WriteLine(sg.ToString());
                    }
                }
            }
        });
        Part("weapons", () =>
        {
            // The player's InputManager cursor (FollowTouchSetting.Process reads it each frame:
            // cursorLocation while cursorActive and not ignoreCursor): "IN x y active ignore index".
            var ts = sim.factory.GetFactory<Tower>().up.list;
            // (By the first tower's owner, as FollowTouchSetting.Process asks.)
            for (int j = 0; j < ts.Count; j++)
            {
                var t0 = ts[j];
                if (t0 == null || t0.IsDestroyed) continue;
                if (sim.InputManagerExists(t0.owner))
                {
                    var im = sim.GetInputManager(t0.owner);
                    if (im != null)
                    {
                        w.WriteLine($"IN {Recorder.F(im.cursorLocation.x)} {Recorder.F(im.cursorLocation.y)} {(im.cursorActive ? 1 : 0)} {(im.ignoreCursor ? 1 : 0)} {t0.owner}");
                        if (!Recorder.Sc.real_cursor)
                        {
                            var want = SimCursorBlock.At(Recorder.Recorded);
                            if (im.cursorActive != want.on || (want.on && (im.cursorLocation.x != want.x || im.cursorLocation.y != want.y))) w.WriteLine("# cursor_leak");
                        }
                    }
                }
                break;
            }
            // Corvus's mana (CorvusManager, by the Corvus's owner): "CM owner availableMana
            // isAttunementActive isRecovering".
            for (int j = 0; j < ts.Count; j++)
            {
                var t0 = ts[j];
                if (t0 == null || t0.IsDestroyed || t0.towerModel?.baseId != "Corvus") continue;
                try
                {
                    var cm = sim.GetCorvusManager(t0.owner);
                    if (cm != null) w.WriteLine($"CM {t0.owner} {cm.availableMana} {(cm.isAttunementActive ? 1 : 0)} {(cm.isRecovering ? 1 : 0)}");
                }
                catch (Exception) { }
                break;
            }
            for (int j = 0; j < ts.Count; j++)
            {
                var t = ts[j];
                if (t == null || t.IsDestroyed || t.attackBehaviorsInDependants == null) continue;
                // Carrier planes' FighterMovement each frame: "FM tower x y rotX rotY targetX targetY timer flyover"
                // (transformPosition is where it was as its Process began).
                Il2CppAssets.Scripts.Simulation.Towers.Behaviors.FighterMovement fm = null;
                var ftb = t.towerBehaviors?.list;
                for (int k = 0; ftb != null && k < ftb.Count && fm == null; k++)
                {
                    var au = ftb[k]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.AirUnit>();
                    var mb = au?.modelBehaviors;
                    for (int q = 0; mb != null && q < mb.Count && fm == null; q++)
                        fm = mb[q]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.FighterMovement>();
                }
                // Each Attack's Target as the frame ends: "AT tower attack bloon(-1 none) valid"
                // (attacks in the tower's behaviour order).
                try
                {
                    int ak = 0;
                    for (int k = 0; ftb != null && k < ftb.Count; k++)
                    {
                        var at = ftb[k]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Attack>();
                        if (at == null) continue;
                        var atg = at.target;
                        var atb = atg._bloon;
                        w.WriteLine($"AT {t.Id.Id} {ak} {(atb == null ? -1 : atb.Id.Id)} {(atg.IsValid ? 1 : 0)}");
                        // "ATE tower attack x y z": the attack entity's TransformBehavior position
                        // (RotateToTarget.ApplyRotation's origin).
                        try
                        {
                            var etb = at.entity?.transformBehaviorCache;
                            if (etb != null) { var ep = etb.position; w.WriteLine($"ATE {t.Id.Id} {ak} {Recorder.F(ep.X)} {Recorder.F(ep.Y)} {Recorder.F(ep.Z)}"); }
                        }
                        catch (Exception) { }
                        // "ATR tower attack range model": Attack.range at run time (Attack.UpdateRange lets a
                        // behaviour override the model's) and the attack model's name.
                        try { w.WriteLine($"ATR {t.Id.Id} {ak} {Recorder.F(at.range)} {at.attackModel?.name}"); } catch (Exception) { }
                        // "ATP tower attack x y z offx offy offz": Target.Position and bloonTargetOffset.
                        if (atb != null)
                        {
                            try
                            {
                                var tp = atg.Position; var to = atg.bloonTargetOffset;
                                w.WriteLine($"ATP {t.Id.Id} {ak} {Recorder.F(tp.x)} {Recorder.F(tp.y)} {Recorder.F(tp.z)} {Recorder.F(to.x)} {Recorder.F(to.y)} {Recorder.F(to.z)}");
                            }
                            catch (Exception) { }
                        }
                        // Read-only: Attack.useOnTheMoveTargetting when set: "OM tower attack".
                        if (at.useOnTheMoveTargetting) w.WriteLine($"OM {t.Id.Id} {ak}");
                        // Read-only: GyrfalconPattern state: "GY tower attack timeOfNextIdleMove targetValid hoveredTower cooldownStartedAt".
                        var abs = at.attackBehaviors;
                        for (int q = 0; abs != null && q < abs.Count; q++)
                        {
                            var gp = abs[q]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.GyrfalconPattern>();
                            if (gp == null) continue;
                            var ct = gp.currentTarget;
                            w.WriteLine($"GY {t.Id.Id} {ak} {gp.timeOfNextIdleMove} {(ct.IsValid ? 1 : 0)} {(gp.hoveredTower == null ? -1 : gp.hoveredTower.Id.Id)} {gp.cooldownStartedAt}");
                        }
                        ak++;
                    }
                }
                catch (Exception) { }
                // Ace-style planes' PathMovement each frame (after it ran): "PM tower x y z rotation
                // scaleX scaleY scaleZ t onPath takingOff tt ttpf pitch lastBank tpf onTheMove"
                // (the AirUnit's TransformBehavior; FireFromAirUnit ejects from it).
                for (int k = 0; ftb != null && k < ftb.Count; k++)
                {
                    var au = ftb[k]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.AirUnit>();
                    var mb = au?.modelBehaviors;
                    for (int q = 0; mb != null && q < mb.Count; q++)
                    {
                        var pm = mb[q]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.PathMovement>();
                        var tr = au.transform;
                        if (pm == null || tr == null) continue;
                        var p = tr.position; var sc = tr.scale;
                        w.WriteLine($"PM {t.Id.Id} {Recorder.F(p.X)} {Recorder.F(p.Y)} {Recorder.F(p.Z)} {Recorder.F(tr.rotation.value)} {Recorder.F(sc.X)} {Recorder.F(sc.Y)} {Recorder.F(sc.Z)} {Recorder.F(pm.t)} {(pm.onPath ? 1 : 0)} {(pm.takingOff ? 1 : 0)} {Recorder.F(pm.tt)} {Recorder.F(pm.ttpf)} {Recorder.F(pm.pitch)} {Recorder.F(pm.lastBank)} {Recorder.F(pm.tpf)} {(pm.onTheMove ? 1 : 0)}");
                    }
                }
                // Magus Perfectus's graveyard each frame: "MG tower state availableMana"
                // (MagusPerfectusGraveyardStateManager.graveyardManaState, AvailableMana).
                for (int k = 0; ftb != null && k < ftb.Count; k++)
                {
                    var mg = ftb[k]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.MagusPerfectusGraveyardStateManager>();
                    if (mg == null) continue;
                    try { w.WriteLine($"MG {t.Id.Id} {mg.graveyardManaState} {mg.AvailableMana}"); } catch (Exception) { }
                }
                // Helis' HeliMovement each frame (after it ran): "HM tower x y z rotation velX velY
                // groupOffX groupOffY pathIndex" (heliTransformBehavior; its attacks shoot from it).
                for (int k = 0; ftb != null && k < ftb.Count; k++)
                {
                    var hm = ftb[k]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.HeliMovement>();
                    var au = ftb[k]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.AirUnit>();
                    var mb = au?.modelBehaviors;
                    for (int q = 0; hm == null && mb != null && q < mb.Count; q++)
                        hm = mb[q]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.HeliMovement>();
                    var tr = hm?.heliTransformBehavior;
                    if (hm == null || tr == null) continue;
                    var p = tr.position;
                    w.WriteLine($"HM {t.Id.Id} {Recorder.F(p.X)} {Recorder.F(p.Y)} {Recorder.F(p.Z)} {Recorder.F(tr.rotation.value)} {Recorder.F(hm.currentVelocity.x)} {Recorder.F(hm.currentVelocity.y)} {Recorder.F(hm.lastGroupOffset.x)} {Recorder.F(hm.lastGroupOffset.y)} {hm.pathIndex}");
                    break;
                }
                // Etienne's drones: DroneIdle's counters each frame ("DI ...", the droneidle field).
                for (int k = 0; Recorder.Sc.droneidle && Recorder.InDetail && ftb != null && k < ftb.Count; k++)
                {
                    var di = ftb[k]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.DroneIdle>();
                    if (di == null) continue;
                    try
                    {
                        string valid = "-", target = "-";
                        try
                        {
                            var ma = di.MainAttack;
                            if (ma != null)
                            {
                                valid = ma.HasValidTarget() ? "1" : "0";
                                var tbl = ma.target.bloon;
                                target = tbl == null ? "-1" : tbl.Id.Id.ToString();
                            }
                        }
                        catch (Exception) { }
                        w.WriteLine($"DI {t.Id.Id} {di.framesSinceValidTarget} {di.framesOutsideOfRange} {di.framesSinceIdleReposition} {di.currentIdleRepositionFrames} {di.inactiveFrames} {di.ignoreTargetingFrames} {valid} {target}");
                    }
                    catch (Exception) { }
                    break;
                }
                // Rosalia's RosaliaMovement each frame (after it ran): "RM tower x y z rotation velX velY
                // groupOffX groupOffY jumpState jumpStartedAt pursuit" (airUnitTransformBehavior; her
                // AttackAirUnit targets from it). (lastDestination / currentJumpDestination, Nullable<Vector2>,
                // read as garbage through the interop: not logged.)
                for (int k = 0; ftb != null && k < ftb.Count; k++)
                {
                    var rm = ftb[k]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.RosaliaMovement>();
                    var tr = rm?.airUnitTransformBehavior;
                    if (rm == null || tr == null) continue;
                    try
                    {
                        var p = tr.position;
                        w.WriteLine($"RM {t.Id.Id} {Recorder.F(p.X)} {Recorder.F(p.Y)} {Recorder.F(p.Z)} {Recorder.F(tr.rotation.value)} {Recorder.F(rm.currentVelocity.x)} {Recorder.F(rm.currentVelocity.y)} {Recorder.F(rm.groupOffset.x)} {Recorder.F(rm.groupOffset.y)} {(int)rm.currentJumpState} {rm.jumpStartedAt} {(rm.isPursuitEnabled ? 1 : 0)}");
                    }
                    catch (Exception) { }
                    break;
                }
                // Corvus's Spirit: "SM tower dirX dirY state speed accelerating nextIdleAt lastSearch
                // lastBloonValid paused targetBloon" (SpiritTowerMovement after it ran).
                for (int k = 0; ftb != null && k < ftb.Count; k++)
                {
                    var sm = ftb[k]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.SpiritTowerMovement>();
                    if (sm == null) continue;
                    try
                    {
                        w.WriteLine($"SM {t.Id.Id} {Recorder.F(sm.movementDirection.x)} {Recorder.F(sm.movementDirection.y)} {(int)sm.targetingState} {Recorder.F(sm.currentSpeedPerFrame)} {(sm.isAccelerating ? 1 : 0)} {sm.nextIdleMovementAt} {sm.lastTargetSearchElapsed} {sm.timeOfLastBloonTargetValid} {(sm.isPaused ? 1 : 0)} {(sm.currentTarget._bloon == null ? -1 : sm.currentTarget._bloon.Id.Id)}");
                    }
                    catch (Exception) { }
                    break;
                }
                if (fm != null)
                    w.WriteLine($"FM {t.Id.Id}{Recorder.F(fm.transformPosition.x)} {Recorder.F(fm.transformPosition.y)} {Recorder.F(fm.rotation.x)} {Recorder.F(fm.rotation.y)} {Recorder.F(fm.targetPosition.x)} {Recorder.F(fm.targetPosition.y)} {fm.timer} {(fm.flyoverEngaged ? 1 : 0)}");
                // "TD tower damageDealt cashEarned": what ParagonTower.GetTowerInvestment reads.
                try { w.WriteLine($"TD {t.Id.Id} {t.damageDealt} {Recorder.F((float)t.cashEarned)}"); } catch (Exception) { }
                // "TC tower ability left": an ability's cooldown whenever it isn't one less than the frame before.
                try
                {
                    foreach (var cq in Recorder.TowerAbilities(sim, t.Id.Id))
                    {
                        if (cq == null) continue;
                        float left = cq.CooldownRemaining;
                        if (!Recorder.cdLast.TryGetValue(cq.Pointer, out var was) || (left != was - 1f && !(left <= 0f && was <= 1f)))
                            w.WriteLine($"TC {t.Id.Id} {(cq.abilityModel?.name ?? "?").Replace(' ', '_')} {left.ToString("R", System.Globalization.CultureInfo.InvariantCulture)}");
                        Recorder.cdLast[cq.Pointer] = left;
                    }
                }
                catch (Exception) { }
                // The tower's own mutators, whenever the list changes, in Mutable.mutators order: "TM tower rootModel tag:list
                // id;priority;mutator object;removeAt ..." and the order they went onto the model in, "TW tower id;object ...".
                // Its damage zones, whenever one's model changes: "TZ tower index zone;zone model;burn model;tower id written into it;range".
                // Objects are numbered in the order they are first seen.
                try
                {
                    var tm = new StringBuilder($"TM {t.Id.Id} {Recorder.PtrNo(t.rootModel?.Pointer ?? IntPtr.Zero)}");
                    var ml = t.mutators;
                    for (int mj = 0; ml != null && mj < ml.Count; mj++)
                    {
                        var tx = ml._items[mj];
                        if (tx?.mutator != null) tm.Append($" {(tx.mutator.id ?? "?").Replace(' ', '_')};{tx.mutator.priority};{Recorder.PtrNo(tx.mutator.Pointer)};{tx.removeAt}");
                    }
                    if (Recorder.Changed($"TM{t.Id.Id}", tm.ToString())) w.WriteLine(tm.ToString());
                    var mw = new StringBuilder($"TW {t.Id.Id}");
                    var wl = t.mutatedWith;
                    for (int mj = 0; wl != null && mj < wl.Count; mj++)
                        if (wl[mj] != null) mw.Append($" {(wl[mj].id ?? "?").Replace(' ', '_')};{Recorder.PtrNo(wl[mj].Pointer)}");
                    if (Recorder.Changed($"TW{t.Id.Id}", mw.ToString())) w.WriteLine(mw.ToString());
                    for (int k = 0; ftb != null && k < ftb.Count; k++)
                    {
                        var dz = ftb[k]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.DamageOverTimeZone>();
                        var zm = dz?.damageOverTimeZoneModel;
                        if (zm == null) continue;
                        string z = $"TZ {t.Id.Id} {k} {Recorder.PtrNo(dz.zone?.Pointer ?? IntPtr.Zero)};{Recorder.PtrNo(zm.Pointer)};{Recorder.PtrNo(zm.behaviorModel?.Pointer ?? IntPtr.Zero)};{zm.behaviorModel?.tower.Id ?? -9};{Recorder.F(zm.range)}";
                        if (Recorder.Changed($"TZ{t.Id.Id}:{k}", z)) w.WriteLine(z);
                    }
                }
                catch (Exception) { }
                int i = 0;
                var l = t.attackBehaviorsInDependants.list;
                for (int k = 0; k < l.Count; k++)
                {
                    var wp = l[k]?.TryCast<Weapon>();
                    if (wp == null) continue;
                    w.WriteLine($"W {t.Id.Id} {i++} {wp.lastEmission} {wp.animationStartedAt} {wp.rateFrames} {Recorder.F(wp.missedRate)} {Recorder.F(t.Rotation)} {Recorder.F(t.Position.X)} {Recorder.F(t.Position.Y)}");
                    // WN tower index weapon attack: each weapon slot's model names, once (maps the W
                    // indices to models, e.g. the Sun Temple's mutator-added attacks).
                    if (Recorder.weaponNamed.Add($"{t.Id.Id}:{i - 1}:{wp.weaponModel?.name}"))
                        w.WriteLine($"WN {t.Id.Id} {i - 1} {wp.weaponModel?.name ?? "-"} {wp.mainAttack?.attackModel?.name ?? "-"}");
                    // FilterTargetAngleFilter's inputs each frame: "FA tower weapon displayRotation towerZ
                    // timeOfLastTargetUpdate lastFireResult" (FilterEmission @0x180c76350 reads
                    // display.node.rotation and the 3D angle from Tower.Position to Bloon.Position).
                    if (wp.weaponBehaviors != null)
                    {
                        var fbl = wp.weaponBehaviors.list;
                        for (int q = 0; q < fbl.Count; q++)
                        {
                            var fa = fbl[q]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Weapons.Behaviors.FilterTargetAngleFilter>();
                            if (fa == null) continue;
                            var node = fa.display?.node;
                            string dr = node == null || node.rotation == null ? "none" : Recorder.F(node.rotation.value);
                            w.WriteLine($"FA {t.Id.Id} {i - 1} {dr} {Recorder.F(t.Position.Z)} {fa.timeOfLastTargetUpdate} {(fa.lastFireResult ? 1 : 0)}");
                            // "FG tower weapon names...": the filters its look is handed to
                            // (filterTargetAngleFilterBehaviors), by weapon model name, when it changes.
                            try
                            {
                                var g = fa.filterTargetAngleFilterBehaviors;
                                var sb = new System.Text.StringBuilder();
                                if (g != null) for (int z = 0; z < g.Count; z++) sb.Append(' ').Append(g[z]?.weapon?.weaponModel?.name ?? "?");
                                var fg = $"FG {t.Id.Id} {i - 1}{sb}";
                                if (Recorder.weaponNamed.Add(fg)) w.WriteLine(fg);
                            }
                            catch (Exception) { }
                        }
                    }
                    // Zoned<Bloon> (Vagrant's bloon zone) methods' addresses, once: "zone_methods IsInZone Process".
                    if (!ZoneProbe.Done && wp.weaponBehaviors != null)
                    {
                        var wbl = wp.weaponBehaviors.list;
                        for (int q = 0; q < wbl.Count; q++)
                        {
                            var vb = wbl[q]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Weapons.Behaviors.VagrantWeaponBehavior>();
                            if (vb == null || vb.bloonZone == null) continue;
                            ZoneProbe.Done = true;
                            IntPtr klass = Il2CppInterop.Runtime.IL2CPP.il2cpp_object_get_class(vb.bloonZone.Pointer);
                            long gbase = System.Diagnostics.Process.GetCurrentProcess().Modules.Cast<System.Diagnostics.ProcessModule>().First(x => x.ModuleName == "GameAssembly.dll").BaseAddress.ToInt64();
                            var sb2 = new StringBuilder("zone_methods");
                            foreach (var (mn, ac) in new[] { ("IsInZone", 2), ("IsInZone", 1), ("Process", 1), ("Filter", 1), ("GetRange", 0) })
                            {
                                IntPtr mi = Il2CppInterop.Runtime.IL2CPP.il2cpp_class_get_method_from_name(klass, mn, ac);
                                long fp = mi == IntPtr.Zero ? 0 : System.Runtime.InteropServices.Marshal.ReadIntPtr(mi).ToInt64();
                                sb2.Append($" {mn}/{ac}=0x{(fp == 0 ? 0 : fp - gbase + 0x180000000):x}");
                            }
                            w.WriteLine(sb2.ToString());
                        }
                    }
                }
                // Orbit state (Glaive Lord / Dominus): "O tower currentSpeed angle bloonInRange active".
                var tb = t.towerBehaviors?.list;
                if (tb != null)
                {
                    for (int k = 0; k < tb.Count; k++)
                    {
                        var ob = tb[k]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Orbit>();
                        if (ob == null) continue;
                        var bl = ob.bloonInRange;
                        // ... then the tower's Position and the bloon's (x y z each; the keep test is
                        // their 3D distance).
                        var tp = t.Position;
                        var bp = bl == null ? tp : bl.Position;
                        w.WriteLine($"O {t.Id.Id} {Recorder.F(ob.currentSpeed)} {Recorder.F(ob.angle)} {(bl == null ? -1 : bl.Id.Id)} {(ob.isActive ? 1 : 0)} {Recorder.F(tp.X)} {Recorder.F(tp.Y)} {Recorder.F(tp.Z)} {Recorder.F(bp.X)} {Recorder.F(bp.Y)} {Recorder.F(bp.Z)}");
                    }
                }
            }
        });
        // The WindlashBehavior factory (pool reuse keeps a stale interval): "WF freePtr
        // createdSinceLastFlush up:obj[x=destroyed],... pool:obj,..." when it has anything.
        Part("windlashfactory", () =>
        {
            var f = sim.factory.GetFactory<Il2CppAssets.Scripts.Simulation.Bloons.Behaviors.WindlashBehavior>();
            if (f == null) return;
            var up = f.up.list;
            int fp = f.freePtr;
            if (up.Count == 0 && fp == 0) return;
            var sb = new StringBuilder($"WF {fp} {f.createdSinceLastFlush} up:");
            for (int k = 0; k < up.Count; k++)
            {
                var q = up[k];
                sb.Append(q == null ? "null" : (q.IsDestroyed ? "x" : "") + q.Pointer.ToInt64().ToString("x")).Append(',');
            }
            sb.Append(" pool:");
            var pool = f.pool;
            for (int k = 0; pool != null && k < pool.Count; k++)
            {
                var q = pool[k];
                sb.Append(q == null ? "null" : q.Pointer.ToInt64().ToString("x")).Append(',');
            }
            w.WriteLine(sb.ToString());
        });
        // The bloon factory (its up list is the bloons' process order): "BF freePtr
        // createdSinceLastFlush id[x=destroyed]:obj,..." for scenarios with "bloonfactory": true.
        if (Recorder.Sc != null && Recorder.Sc.bloonfactory) Part("bloonfactory", () =>
        {
            var f = sim.factory.GetFactory<Il2CppAssets.Scripts.Simulation.Bloons.Bloon>();
            if (f == null) return;
            var up = f.up.list;
            var sb = new StringBuilder($"BF {f.freePtr} {f.createdSinceLastFlush} ");
            for (int k = 0; k < up.Count; k++)
            {
                var q = up[k];
                if (q == null) { sb.Append("null,"); continue; }
                sb.Append(q.IsDestroyed ? "x" : "").Append(q.Id.Id).Append(':').Append(q.Pointer.ToInt64().ToString("x")).Append(',');
            }
            w.WriteLine(sb.ToString());
        });
        Part("projectiles", () =>
        {
            var ps = sim.factory.GetFactory<Projectile>().up.list;
            // The factory list as it is, dead entries included (its flush order).
            var pl = new StringBuilder("PL");
            for (int k = 0; k < ps.Count; k++)
            {
                var q = ps[k];
                pl.Append(' ').Append(q == null ? "null" : (q.IsDestroyed ? "x" : "") + q.Id.Id);
            }
            w.WriteLine(pl.ToString());
            for (int k = 0; k < ps.Count; k++)
            {
                var pr = ps[k];
                if (pr == null || pr.IsDestroyed) continue;
                var p = pr.Position;
                var ef = pr.emittedFrom;
                w.WriteLine($"P {pr.Id.Id} {Recorder.F(p.X)} {Recorder.F(p.Y)} {Recorder.F(pr.pierce)} {Recorder.F(pr.EjectRotation)} {Recorder.F(ef.x)} {Recorder.F(ef.y)} {Recorder.F(ef.z)} {Recorder.F(p.Z)} {Recorder.F(pr.VsBlockerRadius)}");
                // Its Direction: "D projectile x y z".
                try { var dv = pr.Direction; if (dv != null) w.WriteLine($"D {pr.Id.Id} {Recorder.F(dv.X)} {Recorder.F(dv.Y)} {Recorder.F(dv.Z)}"); } catch (Exception) { }
                // A Lightning's state: "LG projectile hitTarget currentDelayFrames shared:a,b collided:c,d".
                try
                {
                    var pbs = pr.projectileBehaviors?.list;
                    for (int j = 0; pbs != null && j < pbs.Count; j++)
                    {
                        var lg = pbs[j]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Behaviors.Lightning>();
                        if (lg == null) continue;
                        var sh = new StringBuilder();
                        if (lg.sharedCollidedWith != null) foreach (var x in lg.sharedCollidedWith) sh.Append(x).Append(',');
                        var cw = new StringBuilder();
                        if (pr.collidedWith != null) foreach (var x in pr.collidedWith) cw.Append(x).Append(',');
                        w.WriteLine($"LG {pr.Id.Id} {(lg.hitTarget ? 1 : 0)} {lg.currentDelayFrames} shared:{sh} collided:{cw}");
                    }
                }
                catch (Exception) { }
                // Its Target: "PT projectile bloon(-1 none) valid".
                try
                {
                    var tg = pr.target;
                    var tb = tg._bloon;
                    w.WriteLine($"PT {pr.Id.Id} {(tb == null ? -1 : tb.Id.Id)} {(tg.IsValid ? 1 : 0)}");
                }
                catch (Exception) { }
                // Read-only: ArriveAtTarget state: "AA projectile targetPos.x targetPos.y arrivedAtTarget"
                // and the Target's bloon Position as this line is written.
                try
                {
                    var pbs = pr.projectileBehaviors?.list;
                    for (int j = 0; pbs != null && j < pbs.Count; j++)
                    {
                        var aa = pbs[j]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Behaviors.ArriveAtTarget>();
                        if (aa == null) continue;
                        var tp = aa.targetPos;
                        w.WriteLine($"AA {pr.Id.Id} {Recorder.F(tp.x)} {Recorder.F(tp.y)} {(aa.arrivedAtTarget ? 1 : 0)}");
                    }
                }
                catch (Exception) { }
            }
        });
    }
}

// Every draw from Simulation.syncedRandom: "R kind value" (kind d = NextDouble, n = Next(),
// m = Next(max), r = Next(min, max)), written before the frame's F line, in draw order.
static class SyncedRandomLog
{
    // Draws before the first frame from any BufferedRandom that isn't (yet) the Simulation's
    // syncedRandom (map setup): "RE kind value @callers" (recording map_bazaar_ninja_204_std: 8 draws
    // the clone doesn't make).
    internal static void Early(Il2CppNinjaKiwi.Common.BufferedRandom r, string what)
    {
        try
        {
            if (Recorder.Sc != null && Recorder.Sc.unsynced_log && Recorder.Recorded > 0 && Recorder.Out != null && Recorder.Recorded < Recorder.Sc.frames)
            {
                var u = InGame.instance?.bridge?.Simulation?.unsyncedRandom;
                if (u != null && u.Pointer == r.Pointer) Recorder.Out.WriteLine($"RU {what} @{HitStack.Callers()}");
                return;
            }
            if (Recorder.Sc == null || Recorder.Recorded > 0 || IsSynced(r)) return;
            // Before the .rec opens (towers placed): kept, with the generator, until Flush.
            if (Recorder.Out == null)
            {
                Buffer.Add((r.Pointer, $"{what} @{HitStack.Callers()}"));
                if (Buffer.Count > 400) Buffer.RemoveAt(0);
                return;
            }
            Recorder.Out.WriteLine($"RE {what} @{HitStack.Callers()}");
        }
        catch (Exception) { }
    }

    static readonly List<(IntPtr, string)> Buffer = new List<(IntPtr, string)>();
    internal static void Reset() => Buffer.Clear();

    // "RES" for a buffered draw from the generator that is now Simulation.syncedRandom, "REU"
    // for unsyncedRandom, "RE" for any other.
    internal static void Flush(Simulation sim)
    {
        try
        {
            var sp = sim?.syncedRandom?.Pointer ?? IntPtr.Zero;
            var up = sim?.unsyncedRandom?.Pointer ?? IntPtr.Zero;
            foreach (var (ptr, line) in Buffer)
                Recorder.Out.WriteLine($"{(ptr == sp ? "RES" : ptr == up ? "REU" : "RE")} {line}");
        }
        catch (Exception) { }
        Buffer.Clear();
    }

    internal static bool IsSynced(Il2CppNinjaKiwi.Common.BufferedRandom r)
    {
        if (Recorder.Out == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return false;
        try
        {
            var sim = InGame.instance?.bridge?.Simulation;
            return sim != null && sim.syncedRandom != null && sim.syncedRandom.Pointer == r.Pointer;
        }
        catch (Exception) { return false; }
    }
}

[HarmonyPatch(typeof(Il2CppNinjaKiwi.Common.BufferedRandom), nameof(Il2CppNinjaKiwi.Common.BufferedRandom.NextDouble))]
static class SyncedNextDoublePatch
{
    static void Postfix(Il2CppNinjaKiwi.Common.BufferedRandom __instance, double __result)
    {
        if (!SyncedRandomLog.IsSynced(__instance)) { SyncedRandomLog.Early(__instance, "d " + __result.ToString("R", CultureInfo.InvariantCulture)); return; }
        var rs = Recorder.Sc?.rstack;
        var extra = rs != null && Recorder.Recorded >= rs[0] && Recorder.Recorded <= rs[1] ? " @" + HitStack.Callers() : "";
        Recorder.Out.WriteLine($"R d {__result.ToString("R", CultureInfo.InvariantCulture)}{extra}");
    }
}

[HarmonyPatch(typeof(Il2CppNinjaKiwi.Common.BufferedRandom), nameof(Il2CppNinjaKiwi.Common.BufferedRandom.Next), new Type[0])]
static class SyncedNextPatch
{
    static void Postfix(Il2CppNinjaKiwi.Common.BufferedRandom __instance, int __result)
    {
        if (SyncedRandomLog.IsSynced(__instance)) Recorder.Out.WriteLine($"R n {__result}");
        else SyncedRandomLog.Early(__instance, $"n {__result}");
    }
}

[HarmonyPatch(typeof(Il2CppNinjaKiwi.Common.BufferedRandom), nameof(Il2CppNinjaKiwi.Common.BufferedRandom.Next), new[] { typeof(int) })]
static class SyncedNextMaxPatch
{
    static void Postfix(Il2CppNinjaKiwi.Common.BufferedRandom __instance, int __0, int __result)
    {
        if (SyncedRandomLog.IsSynced(__instance)) Recorder.Out.WriteLine($"R m {__0} {__result}");
        else SyncedRandomLog.Early(__instance, $"m {__0} {__result}");
    }
}

[HarmonyPatch(typeof(Il2CppNinjaKiwi.Common.BufferedRandom), nameof(Il2CppNinjaKiwi.Common.BufferedRandom.Next), new[] { typeof(int), typeof(int) })]
static class SyncedNextRangePatch
{
    static void Postfix(Il2CppNinjaKiwi.Common.BufferedRandom __instance, int __0, int __1, int __result)
    {
        if (SyncedRandomLog.IsSynced(__instance)) Recorder.Out.WriteLine($"R r {__0} {__1} {__result}");
        else SyncedRandomLog.Early(__instance, $"r {__0} {__1} {__result}");
    }
}

// Every MoveWithWind step: "WM bloon model speedFrames x y" after it moves (twice in a frame would
// mean the step is redone).
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Bloons.Behaviors.MoveWithWind), nameof(Il2CppAssets.Scripts.Simulation.Bloons.Behaviors.MoveWithWind.Process))]
static class MoveWithWindPatch
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Bloons.Behaviors.MoveWithWind __instance)
    {
        var w = Recorder.Out;
        if (w == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return;
        try
        {
            var b = __instance.bloon;
            if (b == null) return;
            var p = b.Position;
            w.WriteLine($"WM {b.Id.Id} {b.bloonModel.id} {Recorder.F(b.bloonModel.speedFrames)} {Recorder.F(p.X)} {Recorder.F(p.Y)}");
        }
        catch (Exception) { }
    }
}

// FactoryFactory.Flush: "FF force" when the simulation flushes its factories.
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Factory.FactoryFactory), "Flush")]
static class FactoryFlushProbe
{
    static void Prefix(bool __0)
    {
        var w = Recorder.Out;
        if (w == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return;
        try { w.WriteLine($"FF {(__0 ? 1 : 0)}"); } catch (Exception) { }
    }
}

// WindlashBehavior (Skywarden): Initialise doesn't reset interval, so a pooled behaviour object
// brings its old one. "WI object interval lifetime bloon" after Initialise, "WD object interval
// windActive bloon" before OnDestroy, "WS object interval bloon" before StartStage1.
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Bloons.Behaviors.WindlashBehavior), "Initialise")]
static class WindlashInitProbe
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Bloons.Behaviors.WindlashBehavior __instance)
    {
        var w = Recorder.Out;
        if (w == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return;
        try
        {
            var b = __instance.bloon;
            w.WriteLine($"WI {__instance.Pointer.ToInt64():x} {Recorder.F(__instance.interval)} {Recorder.F(__instance.lifetime)} {(b == null ? -1 : b.Id.Id)} {__instance.stage} {__instance.applyWind}");
        }
        catch (Exception) { }
    }
}

// (58.0 removed WindlashBehavior.OnDestroy and StartStage1 (AddWindMutator now): their WD / WS probes are gone.)

// TrackTargetAfterDelay.Initialise (Sniper Paragon shrapnel): "TI projectile emmisionIndex time"
// (the inputs of its System.Random seed).
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Behaviors.TrackTargetAfterDelay), "Initialise")]
static class TrackTargetAfterDelayInitProbe
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Behaviors.TrackTargetAfterDelay __instance)
    {
        var w = Recorder.Out;
        if (w == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return;
        try
        {
            var pj = __instance.projectile;
            var sim = InGame.instance?.bridge?.Simulation;
            w.WriteLine($"TI {(pj == null ? -1 : pj.Id.Id)} {(pj == null ? -1 : pj.emmisionIndex)} {(sim == null ? -1 : sim.time.elapsed)} {(sim == null ? -1 : sim.roundTime.elapsed)}");
            if (pj != null) w.WriteLine($"TO {pj.Id.Id} {pj.Pointer.ToInt64():x}");
        }
        catch (Exception) { }
    }
}

// TrackTargetAfterDelay.GetNewTarget (Sniper Paragon shrapnel): "TG projectile roundTime target-after"
// (each Random draw's search, to count them per shot).
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Behaviors.TrackTargetAfterDelay), "GetNewTarget")]
static class TrackTargetAfterDelayNewTargetProbe
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Behaviors.TrackTargetAfterDelay __instance)
    {
        var w = Recorder.Out;
        if (w == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return;
        try
        {
            var pj = __instance.projectile;
            var sim = InGame.instance?.bridge?.Simulation;
            var tb = pj?.target._bloon;
            w.WriteLine($"TG {(pj == null ? -1 : pj.Id.Id)} {(sim == null ? -1 : sim.roundTime.elapsed)} {(tb == null ? -1 : tb.Id.Id)}");
        }
        catch (Exception) { }
    }
}

// Pool probe: every projectile as it is made (Projectile.Initialise): "PO projectile object-pointer
// stale-emmisionIndex model-id" (the factory's allocation order, against the XO lines).
[HarmonyPatch(typeof(Projectile), "Initialise")]
static class ProjectileInitPoolProbe
{
    static void Postfix(Projectile __instance)
    {
        var w = Recorder.Out;
        if (w == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return;
        try { w.WriteLine($"PO {__instance.Id.Id} {__instance.Pointer.ToInt64():x} {__instance.emmisionIndex} {__instance.projectileModel?.id}"); } catch (Exception) { }
    }
}

// Every projectile-bloon collision as the CollisionChecker makes it: "H projectile bloon health-after
// pierce-after" (written before the frame's F line).
[HarmonyPatch(typeof(Projectile), nameof(Projectile.CollideBloon))]
static class CollideBloonPatch
{
    // Before it: "HP projectile bloon health-before model" (what the collision starts from).
    static void Prefix(Projectile __instance, Bloon __0)
    {
        var w = Recorder.Out;
        if (w == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames || __0 == null) return;
        try { w.WriteLine($"HP {__instance.Id.Id} {__0.Id.Id} {__0.health} {__0.bloonModel.id} {__instance.projectileModel?.id}"); } catch (Exception) { }
    }
    static void Postfix(Projectile __instance, Bloon __0)
    {
        var w = Recorder.Out;
        if (w == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return;
        try
        {
            w.WriteLine($"H {__instance.Id.Id} {(__0 == null ? -1 : __0.Id.Id)} {(__0 == null ? 0 : __0.health)} {Recorder.F(__instance.pierce)}");
            // The bloon's state: "HB bloon model destroyed".
            if (__0 != null) w.WriteLine($"HB {__0.Id.Id} {__0.bloonModel?.id} {__0.IsDestroyed} {Recorder.F(__0.Radius)}");
            // A projectile's first collisions (age 0-1): native callers ("HS projectile rva ...").
            if (__instance.Age <= 1 && HitStack.Count++ < 400) w.WriteLine("HS " + __instance.Id.Id + HitStack.Callers());
        }
        catch (Exception) { }
    }
}

// Weapon rate behaviours' GetRate, input and output ("Q kind in out"), written in call order before
// the frame's F line: BloonDistanceRateBonus (distance d = (in / out - 1) / (max x per / max)),
// Standoff and VagrantWeaponBehavior.
static class RateLog
{
    public static void Write(string kind, float rate, float result)
    {
        var w = Recorder.Out;
        if (w == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return;
        try { w.WriteLine($"Q {kind} {Recorder.F(rate)} {Recorder.F(result)}"); } catch (Exception) { }
    }
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Weapons.Behaviors.BloonDistanceRateBonus), "GetRate")]
static class DistanceRatePatch
{
    static void Postfix(float __0, float __result) => RateLog.Write("dist", __0, __result);
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Weapons.Behaviors.Standoff), "GetRate")]
static class StandoffRatePatch
{
    static void Postfix(float __0, float __result) => RateLog.Write("standoff", __0, __result);
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Weapons.Behaviors.VagrantWeaponBehavior), "GetRate")]
static class VagrantRatePatch
{
    static void Postfix(float __0, float __result) => RateLog.Write("vagrant", __0, __result);
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Weapons.Behaviors.BloonsInRangeAttackSpeed), "GetRate")]
static class BloonsInRangeRatePatch
{
    static void Postfix(float __0, float __result) => RateLog.Write("inrange", __0, __result);
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Weapons.Behaviors.LeakDangerAttackSpeed), "GetRate")]
static class LeakDangerRatePatch
{
    static void Postfix(float __0, float __result) => RateLog.Write("leak", __0, __result);
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Weapons.Behaviors.LifeBasedAttackSpeed), "GetRate")]
static class LifeBasedRatePatch
{
    static void Postfix(float __0, float __result) => RateLog.Write("life", __0, __result);
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Weapons.Behaviors.TheBlazingSun), "GetRate")]
static class BlazingSunRatePatch
{
    static void Postfix(float __0, float __result) => RateLog.Write("sun", __0, __result);
}

// Bloon mutator bookkeeping ("M ..."), written before the frame's F line: each
// AddMutatorForNumLayers with the mutator's removeAt before and after, each charge depletion and
// each child copying its parent's mutators.
static class MutatorLog
{
    public static bool On => Recorder.Out != null && Recorder.Sc != null && Recorder.Recorded < Recorder.Sc.frames;
    public static int RemoveAt(Il2CppAssets.Scripts.Simulation.Bloons.Bloon b, string id)
    {
        try { var t = b.GetMutatorById(id); return t == null ? -1 : t.removeAt; } catch (Exception) { return -2; }
    }
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Bloons.Bloon), "AddMutatorForNumLayers")]
static class AddMutatorLayersPatch
{
    static void Prefix(Il2CppAssets.Scripts.Simulation.Bloons.Bloon __instance, Il2CppAssets.Scripts.Simulation.Objects.BehaviorMutator __0, out int __state)
    {
        __state = -3;
        if (!MutatorLog.On || __0 == null) return;
        __state = MutatorLog.RemoveAt(__instance, __0.id);
    }
    static void Postfix(Il2CppAssets.Scripts.Simulation.Bloons.Bloon __instance, Il2CppAssets.Scripts.Simulation.Objects.BehaviorMutator __0, int __1, int __2, int __state)
    {
        if (!MutatorLog.On || __0 == null) return;
        try { Recorder.Out.WriteLine($"M add {__instance.Id.Id} {__0.id} time {__1} layers {__2} before {__state} after {MutatorLog.RemoveAt(__instance, __0.id)}"); } catch (Exception) { }
    }
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Bloons.Bloon), "DepleteMutatorsForNumLayers")]
static class DepleteMutatorsPatch
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Bloons.Bloon __instance, int __0)
    {
        if (!MutatorLog.On) return;
        try { Recorder.Out.WriteLine($"M deplete {__instance.Id.Id} {__0}"); } catch (Exception) { }
    }
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Bloons.Bloon), "CopyMutatorsFromBloon")]
static class CopyMutatorsPatch
{
    static void Postfix(Il2CppAssets.Scripts.Simulation.Bloons.Bloon __instance, Il2CppAssets.Scripts.Simulation.Bloons.Bloon __0)
    {
        if (!MutatorLog.On) return;
        try { Recorder.Out.WriteLine($"M copy {__instance.Id.Id} from {(__0 == null ? -1 : __0.Id.Id)}"); } catch (Exception) { }
    }
}

// Elite targeting's sort keys in the order LINQ asks for them (GetTargets' list order):
// "ES bloon key" (written before the frame's F line).
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Behaviors.Attack.Behaviors.TargetEliteTargetting), "Sort")]
static class EliteSortPatch
{
    static void Postfix(Bloon __0, float __result)
    {
        if (Recorder.Out == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return;
        try { Recorder.Out.WriteLine($"ES {(__0 == null ? -1 : __0.Id.Id)} {Recorder.F(__result)}"); } catch (Exception) { }
    }
}

// Scenario seed: Simulation.Initialise(GameModel, bool) reads GameModel.randomSeed (+0x88) for its
// BufferedRandoms (VERIFIED-DECOMP @0x180b48de0).
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Simulation), "Initialise")]
static class SeedPatch
{
    static void Prefix(Il2CppAssets.Scripts.Models.GameModel __0)
    {
        if (Recorder.Sc == null || Recorder.Sc.seed < 0 || __0 == null) return;
        try { __0.randomSeed = (int)Recorder.Sc.seed; } catch (Exception) { }
    }
}

// The bloon grid as CollisionChecker.Process finds it (before it runs), for frames listed in the
// scenario's gridlog: "GB bucket bloon ..." (written before the frame's F line).
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Physics.CollisionChecker), "Process")]
static class GridLogPatch
{
    static void Prefix(Il2CppAssets.Scripts.Simulation.Physics.CollisionChecker __instance)
    {
        var w = Recorder.Out;
        if (w == null || Recorder.Sc == null || Recorder.Sc.gridlog == null) return;
        int f = Recorder.Recorded;
        if (f < Recorder.Sc.gridlog[0] || f > Recorder.Sc.gridlog[1]) return;
        try
        {
            var bb = __instance.BloonGrid.buckets;
            for (int k = 0; k < bb.Length; k++)
            {
                var bk = bb[k];
                if (bk == null || bk.collidables == null || bk.collidables.Count == 0) continue;
                var sb = new StringBuilder($"GB {k}");
                for (int j = 0; j < bk.collidables.Count; j++) sb.Append(' ').Append(bk.collidables[j].Id.Id);
                w.WriteLine(sb.ToString());
            }
        }
        catch (Exception) { }
    }
}

static class ZoneProbe { public static bool Done; }

static class HitStack
{
    public static int Count;
    [System.Runtime.InteropServices.DllImport("kernel32.dll", CharSet = System.Runtime.InteropServices.CharSet.Unicode)]
    static extern IntPtr GetModuleHandleW(string name);
    public static unsafe string Callers()
    {
        long gbase = GetModuleHandleW("GameAssembly.dll").ToInt64();
        var sb = new StringBuilder();
        long* sp = stackalloc long[1];
        int n = 0;
        for (int i = 0; i < 4096 && n < 8; i++)
        {
            long v = sp[i], a = v - gbase;
            if (a < 0x1000 || a >= 0x3800000) continue;
            byte* c = (byte*)v;
            if (c[-5] == 0xE8 || c[-2] == 0xFF || c[-3] == 0xFF || c[-6] == 0xFF) { sb.Append(" 0x").Append((a + 0x180000000).ToString("x")); n++; }
        }
        return sb.ToString();
    }
}

// How projectiles end ("X how projectile age pierce"), written before the frame's
// F line: Expire (lifespan or an explicit expire), Exhausted (out of pierce), OnDestroy.
static class EndLog
{
    public static void Write(string how, Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Projectile p)
    {
        if (p == null || Recorder.Out == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return;
        try { Recorder.Out.WriteLine($"X {how} {p.Id.Id} {p.Age} {Recorder.F(p.pierce)}"); } catch (Exception) { }
        // Pool probe: "XO projectile object-pointer emmisionIndex" as it is destroyed (which object a
        // later projectile reuses, and the index it leaves there).
        if (how == "destroy") { try { Recorder.Out.WriteLine($"XO {p.Id.Id} {p.Pointer.ToInt64():x} {p.emmisionIndex}"); } catch (Exception) { } }
    }
}

// A line's list collisions (LineProjectileEmission.Emit -> Projectile.CollideBloons): "CB projectile
// count pierce src <class> skip n". The Ray of Doom passes OrderBy(GetInLine(...)).Skip(n), all lazy
// (enumerating it here would run it again), so only the Skip iterator's arguments are read.
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Projectile), "CollideBloons", new Type[] {
    typeof(Il2CppSystem.Collections.Generic.IEnumerable<Il2CppAssets.Scripts.Simulation.Bloons.Bloon>), typeof(int),
    typeof(Il2CppSystem.Collections.Generic.List<Il2CppAssets.Scripts.Simulation.SMath.Vector3>) })]
static class CollideBloonsPatch
{
    static void Prefix(Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Projectile __instance,
        Il2CppSystem.Collections.Generic.IEnumerable<Il2CppAssets.Scripts.Simulation.Bloons.Bloon> __0, int __1)
    {
        if (__instance == null || Recorder.Out == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return;
        try
        {
            var l = __0?.TryCast<Il2CppSystem.Collections.Generic.List<Il2CppAssets.Scripts.Simulation.Bloons.Bloon>>();
            var sb = new StringBuilder($"CB {__instance.Id.Id} {__1} {Recorder.F(__instance.pierce)}");
            int skip = 0;
            if (l == null && __0 != null)
            {
                // Enumerable.Skip's iterator: read its source list and count without enumerating it.
                IntPtr obj = ((Il2CppInterop.Runtime.InteropTypes.Il2CppObjectBase)(object)__0).Pointer;
                // (Not started, state -2: its arguments are in <>3__source @0x30 and <>3__count @0x3c,
                // from the CBFIELDS dump of the object.)
                IntPtr src = System.Runtime.InteropServices.Marshal.ReadIntPtr(obj + 0x30);
                if (src != IntPtr.Zero) l = new Il2CppSystem.Collections.Generic.List<Il2CppAssets.Scripts.Simulation.Bloons.Bloon>(src);
                skip = System.Runtime.InteropServices.Marshal.ReadInt32(obj + 0x3c);
                string cls = src == IntPtr.Zero ? "" : System.Runtime.InteropServices.Marshal.PtrToStringAnsi(Il2CppInterop.Runtime.IL2CPP.il2cpp_class_get_name(Il2CppInterop.Runtime.IL2CPP.il2cpp_object_get_class(src)));
                if (src != IntPtr.Zero) sb.Append(" src ").Append(cls);
                // An OrderedEnumerable (OrderBy over GetInLine): enumerate it as CollideBloons will
                // (a fresh grid query and sort, nothing kept): "id:x,y" per bloon, before the skip.
                if (cls.StartsWith("OrderedEnumerable"))
                {
                    l = null;
                    var en = new Il2CppSystem.Collections.Generic.IEnumerable<Il2CppAssets.Scripts.Simulation.Bloons.Bloon>(src).GetEnumerator();
                    var it = en.Cast<Il2CppSystem.Collections.IEnumerator>();
                    var ids = new StringBuilder();
                    int guard = 0;
                    while (it.MoveNext() && guard++ < 256)
                    {
                        var b = en.Current;
                        if (b == null) { ids.Append(" -1"); continue; }
                        var pos = b.Position;
                        ids.Append(' ').Append(b.Id.Id).Append(':').Append(Recorder.F(pos.X)).Append(',').Append(Recorder.F(pos.Y));
                    }
                    sb.Append(" skip ").Append(System.Runtime.InteropServices.Marshal.ReadInt32(obj + 0x3c)).Append(" list").Append(ids);
                    Recorder.Out.WriteLine(sb.ToString());
                    return;
                }
            }
            sb.Append(" skip ").Append(skip);
            if (l == null) sb.Append(" ?");
            else for (int k = 0; k < l.Count; k++) sb.Append(' ').Append(l[k] == null ? -1 : l[k].Id.Id);
            Recorder.Out.WriteLine(sb.ToString());
        }
        catch (Exception e) { try { Recorder.Out.WriteLine("CBERR " + e.GetType().Name + " " + e.Message.Replace((char)10, (char)32)); } catch (Exception) { } }
    }
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Projectile), "Expire")]
static class ExpirePatch { static void Prefix(Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Projectile __instance) => EndLog.Write("expire", __instance); }

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Projectile), "Exhausted")]
static class ExhaustedPatch { static void Prefix(Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Projectile __instance) => EndLog.Write("exhausted", __instance); }

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Projectile), "OnDestroy")]
static class ProjDestroyPatch
{
    [System.Runtime.InteropServices.DllImport("kernel32.dll")]
    static extern ushort RtlCaptureStackBackTrace(uint skip, uint count, IntPtr[] trace, IntPtr hash);
    [System.Runtime.InteropServices.DllImport("kernel32.dll", CharSet = System.Runtime.InteropServices.CharSet.Unicode)]
    static extern IntPtr GetModuleHandleW(string name);
    static void Prefix(Il2CppAssets.Scripts.Simulation.Towers.Projectiles.Projectile __instance)
    {
        EndLog.Write("destroy", __instance);
        // A projectile destroyed with pierce left before its lifespan: its native callers as
        // GameAssembly RVAs ("XS projectile rva ...").
        try
        {
            if (__instance == null || Recorder.Out == null || Recorder.Sc == null || Recorder.Recorded >= Recorder.Sc.frames) return;
            if (__instance.pierce <= 0 || __instance.Age > 3) return;
            long gbase = GetModuleHandleW("GameAssembly.dll").ToInt64();
            var sb = new StringBuilder($"XS {__instance.Id.Id}");
            // Return addresses on the stack (words pointing just after a call into GameAssembly code).
            unsafe
            {
                long* sp = stackalloc long[1];
                for (int i = 0; i < 4096; i++)
                {
                    long v = sp[i], a = v - gbase;
                    if (a < 0x1000 || a >= 0x3800000) continue;
                    byte* c = (byte*)v;
                    if (c[-5] == 0xE8 || c[-2] == 0xFF || c[-3] == 0xFF || c[-6] == 0xFF)
                        sb.Append(" 0x").Append((a + 0x180000000).ToString("x"));
                }
            }
            Recorder.Out.WriteLine(sb.ToString());
        }
        catch (Exception) { }
    }
}


/// Walks two model graphs side by side (Il2CppInterop properties: fields) and writes where they differ.
static class ModelDiff
{
    static StreamWriter W;
    static HashSet<IntPtr> Seen;
    static string Tower;
    static readonly System.Reflection.BindingFlags BF = System.Reflection.BindingFlags.Instance | System.Reflection.BindingFlags.Public;
    static readonly Dictionary<Type, System.Reflection.PropertyInfo[]> Props = new();

    public static void Dump(Il2CppAssets.Scripts.Models.GameModel baseM, Il2CppAssets.Scripts.Models.GameModel mod, string path)
    {
        using (W = new StreamWriter(path, false, new UTF8Encoding(false)))
        {
            var byName = new Dictionary<string, Il2CppAssets.Scripts.Models.Towers.TowerModel>();
            foreach (var t in baseM.towers) if (t != null) byName[t.name] = t;
            W.WriteLine($"# towers base {baseM.towers.Length} modded {mod.towers.Length}");
            foreach (var t in mod.towers)
            {
                if (t == null) continue;
                Tower = t.name;
                if (!byName.TryGetValue(t.name, out var b)) { W.WriteLine($"MN	{t.name}"); continue; }
                Seen = new HashSet<IntPtr>();
                Walk(b, t, "", 0);
            }
            foreach (var key in new[] { "upgrades" })
            {
                Tower = "#upgrades";
                Seen = new HashSet<IntPtr>();
                for (int i = 0; i < Math.Min(baseM.upgrades.Length, mod.upgrades.Length); i++)
                    Walk(baseM.upgrades[i], mod.upgrades[i], "/" + baseM.upgrades[i].name, 0);
            }
        }
    }

    public static void DumpPairs(List<(Il2CppAssets.Scripts.Models.Towers.TowerModel, Il2CppAssets.Scripts.Models.Towers.TowerModel)> pairs, string path)
    {
        using (W = new StreamWriter(path, false, new UTF8Encoding(false)))
        {
            foreach (var (a, b) in pairs)
            {
                Tower = b.name;
                Seen = new HashSet<IntPtr>();
                W.WriteLine($"# placed {b.name} same-object {(a != null && a.Pointer == b.Pointer)}");
                if (a != null) Walk(a, b, "", 0);
            }
        }
    }

    static string Str(object o) => o switch
    {
        null => "null",
        float f => f.ToString("R", System.Globalization.CultureInfo.InvariantCulture),
        double d => d.ToString("R", System.Globalization.CultureInfo.InvariantCulture),
        string str => "\"" + str.Replace("\n", "\n") + "\"",
        _ => Convert.ToString(o, System.Globalization.CultureInfo.InvariantCulture)
    };

    static readonly Dictionary<string, Type> Managed = new();
    /// The Il2CppInterop wrapper of an object's runtime il2cpp class (array elements come typed as
    /// their declared base, Model).
    static object Down(object o)
    {
        if (o is not Il2CppSystem.Object io) return o;
        try
        {
            var cls = io.GetIl2CppType();
            var full = cls.FullName;
            if (!Managed.TryGetValue(full, out var t))
            {
                t = null;
                foreach (var asm in AppDomain.CurrentDomain.GetAssemblies())
                {
                    t = asm.GetType("Il2Cpp" + full, false) ?? asm.GetType(full, false);
                    if (t != null) break;
                }
                Managed[full] = t;
            }
            if (t == null || t == o.GetType() || !typeof(Il2CppInterop.Runtime.InteropTypes.Il2CppObjectBase).IsAssignableFrom(t)) return o;
            return Activator.CreateInstance(t, io.Pointer);
        }
        catch { return o; }
    }

    /// Every field of an object only the modded model has: "MF tower path value".
    static void Full(object a, string path, int depth)
    {
        if (depth > 40 || a == null) { if (a == null) W.WriteLine($"MF	{Tower}	{path}	null"); return; }
        var ta = a.GetType();
        if (ta.IsPrimitive || a is string || ta.IsEnum || a is Il2CppSystem.String) { W.WriteLine($"MF	{Tower}	{path}	{Str(a is Il2CppSystem.String ? a.ToString() : a)}"); return; }
        if (a is not Il2CppInterop.Runtime.InteropTypes.Il2CppObjectBase) { W.WriteLine($"MF	{Tower}	{path}	{Str(a)}"); return; }
        a = Down(a); ta = a.GetType();
        var oa = (Il2CppInterop.Runtime.InteropTypes.Il2CppObjectBase)a;
        if (!Seen.Add(oa.Pointer)) return;
        if (a is Il2CppAssets.Scripts.Models.Model mm) W.WriteLine($"MF	{Tower}	{path}/$type	{mm.GetIl2CppType().Name}");
        var countP = ta.GetProperty("Length", BF) ?? ta.GetProperty("Count", BF);
        var itemP = ta.GetProperty("Item", BF);
        if (countP != null && itemP != null && itemP.GetIndexParameters().Length == 1 && itemP.GetIndexParameters()[0].ParameterType == typeof(int))
        {
            int n = Convert.ToInt32(countP.GetValue(a));
            W.WriteLine($"MF	{Tower}	{path}/$count	{n}");
            for (int i = 0; i < n; i++) Full(itemP.GetValue(a, new object[] { i }), path + "[" + i + "]", depth + 1);
            return;
        }
        if (!Props.TryGetValue(ta, out var ps))
        {
            var list = new List<System.Reflection.PropertyInfo>();
            foreach (var p in ta.GetProperties(BF))
            {
                if (p.GetIndexParameters().Length != 0 || !p.CanRead || !p.CanWrite) continue;
                if (p.DeclaringType == typeof(Il2CppInterop.Runtime.InteropTypes.Il2CppObjectBase) || p.Name == "Pointer" || p.Name == "WasCollected" || p.Name == "ObjectClass") continue;
                list.Add(p);
            }
            ps = list.ToArray();
            Props[ta] = ps;
        }
        foreach (var p in ps)
        {
            if (p.Name == "childDependants" || p.Name == "parentModel") continue;
            object va;
            try { va = p.GetValue(a); } catch { continue; }
            Full(va, path + "/" + p.Name, depth + 1);
        }
    }

    static void Walk(object a, object b, string path, int depth)
    {
        if (depth > 40) return;
        if (a == null || b == null)
        {
            if ((a == null) != (b == null)) W.WriteLine($"MD	{Tower}	{path}	{(a == null ? "null" : "obj")}	{(b == null ? "null" : "obj")}");
            return;
        }
        var ta = a.GetType();
        if (ta.IsPrimitive || a is string || ta.IsEnum)
        {
            if (!Equals(a, b)) W.WriteLine($"MD	{Tower}	{path}	{Str(a)}	{Str(b)}");
            return;
        }
        if (a is Il2CppInterop.Runtime.InteropTypes.Il2CppObjectBase)
        {
            a = Down(a); b = Down(b); ta = a.GetType();
            var pb = ((Il2CppInterop.Runtime.InteropTypes.Il2CppObjectBase)b).Pointer;
            if (!Seen.Add(pb)) return;
            if (a is Il2CppSystem.String) { var sa = a.ToString(); var sb = b.ToString(); if (sa != sb) W.WriteLine($"MD	{Tower}	{path}	{Str(sa)}	{Str(sb)}"); return; }
            // Arrays / lists: by index.
            var countP = ta.GetProperty("Length", BF) ?? ta.GetProperty("Count", BF);
            var itemP = ta.GetProperty("Item", BF);
            if (countP != null && itemP != null && itemP.GetIndexParameters().Length == 1 && itemP.GetIndexParameters()[0].ParameterType == typeof(int))
            {
                int na = Convert.ToInt32(countP.GetValue(a)), nb = Convert.ToInt32(countP.GetValue(b));
                if (na != nb) W.WriteLine($"MS	{Tower}	{path}	{na}	{nb}");
                for (int i = 0; i < Math.Min(na, nb); i++)
                {
                    object ea = itemP.GetValue(a, new object[] { i }), eb = itemP.GetValue(b, new object[] { i });
                    // (Behaviour lists: name each by its type so inserted ones show up.)
                    Walk(ea, eb, path + "[" + i + (ea is Il2CppAssets.Scripts.Models.Model ma ? ":" + ma.GetIl2CppType().Name : "") + "]", depth + 1);
                }
                for (int i = na; i < nb; i++)
                {
                    var eb = itemP.GetValue(b, new object[] { i });
                    var ip = path + "[" + i + (eb is Il2CppAssets.Scripts.Models.Model mb0 ? ":" + mb0.GetIl2CppType().Name : "") + "]";
                    W.WriteLine($"MA	{Tower}	{ip}	{(eb is Il2CppAssets.Scripts.Models.Model mb ? mb.GetIl2CppType().Name + " " + mb.name : Str(eb))}");
                    Full(eb, ip, depth + 1);
                }
                return;
            }
            if (!Props.TryGetValue(ta, out var ps))
            {
                var list = new List<System.Reflection.PropertyInfo>();
                foreach (var p in ta.GetProperties(BF))
                {
                    if (p.GetIndexParameters().Length != 0 || !p.CanRead || !p.CanWrite) continue;
                    if (p.DeclaringType == typeof(Il2CppInterop.Runtime.InteropTypes.Il2CppObjectBase) || p.Name == "Pointer" || p.Name == "WasCollected" || p.Name == "ObjectClass") continue;
                    list.Add(p);
                }
                ps = list.ToArray();
                Props[ta] = ps;
            }
            foreach (var p in ps)
            {
                if (p.Name == "childDependants" || p.Name == "parentModel") continue;
                object va, vb;
                try { va = p.GetValue(a); vb = p.GetValue(b); } catch { continue; }
                Walk(va, vb, path + "/" + p.Name, depth + 1);
            }
            return;
        }
        if (!Equals(a, b)) W.WriteLine($"MD	{Tower}	{path}	{Str(a)}	{Str(b)}");
    }
}

/// With `mk`: InGame.ActiveKnowledge set to a new ActiveKnowledge holding the owner's acquired masks
/// (every item: ffffffff,3fffffff,3fffff,1fffff,1fff,7fff as recorded with Knowledge on), whatever
/// the profile's on / off switch; the profile itself is never touched.
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Models.Profile.ProfileModel), nameof(Il2CppAssets.Scripts.Models.Profile.ProfileModel.ActiveKnowledge), MethodType.Getter)]
static class ActiveKnowledgePatch
{
    static void Postfix(ref Il2CppAssets.Scripts.Data.Knowledge.ActiveKnowledge __result)
    {
        var value = __result;
        if (Recorder.Sc == null || !Recorder.Sc.mk || !Recorder.MkArmed || value == null) return;
        var ak = new Il2CppAssets.Scripts.Data.Knowledge.ActiveKnowledge();
        var m = Recorder.ExpectedMasks();
        ak.masks = new Il2CppInterop.Runtime.InteropTypes.Arrays.Il2CppStructArray<ulong>(m);
        if (value != null) ak.version = value.version;
        __result = ak;
        MelonLoader.MelonLogger.Msg("SimRecorder: ActiveKnowledge replaced (mk) " + ak.masks.Length);
    }
}

/// While recording, the player's own input can't add towers: hotkeys read as not pressed and the
/// shop's placement mode doesn't start (stray keys from typing elsewhere placed Boomerangs mid-run;
/// the recorder places through the simulation's InputManager.CreateTowerAt, untouched).
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Unity.UI_New.InGame.InputManager), nameof(Il2CppAssets.Scripts.Unity.UI_New.InGame.InputManager.EnterPlacementMode))]
static class NoPlayerPlacementPatch
{
    static bool Prefix() => Recorder.Out == null || PointerPlay.On;
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Unity.UI_New.InGame.Hotkeys), nameof(Il2CppAssets.Scripts.Unity.UI_New.InGame.Hotkeys.IsHotkeyPressed))]
static class NoHotkeyPressedPatch
{
    static bool Prefix(Il2CppAssets.Scripts.Unity.UI_New.InGame.HotkeyButton __0, ref bool __result) { if (Recorder.Out == null) return true; __result = PointerPlay.On && PointerPlay.Key(__0, false); return false; }
}

[HarmonyPatch(typeof(Il2CppAssets.Scripts.Unity.UI_New.InGame.Hotkeys), nameof(Il2CppAssets.Scripts.Unity.UI_New.InGame.Hotkeys.IsHotkeyDown))]
static class NoHotkeyDownPatch
{
    static bool Prefix(Il2CppAssets.Scripts.Unity.UI_New.InGame.HotkeyButton __0, ref bool __result) { if (Recorder.Out == null) return true; __result = PointerPlay.On && PointerPlay.Key(__0, true); return false; }
}


/// Scenario.map_actions (see MapActionSpec).
static class MapActions
{
    static string F(float v) => Recorder.F(v);
    static string N(string s) => string.IsNullOrEmpty(s) ? "-" : s.Replace(' ', '_');

    /// A spec name matches a model's name as listed ("RemoveableModel_CrackedRemovableRock"), without
    /// its "<Type>Model_" prefix ("CrackedRemovableRock"), or a gizmo's area name ("PowerCoreArea").
    static bool Is(string modelName, string want, string area = null)
    {
        if (string.IsNullOrEmpty(want)) return false;
        if (modelName == want || N(modelName) == N(want) || (area != null && (area == want || N(area) == N(want)))) return true;
        if (modelName == null) return false;
        int u = modelName.IndexOf("Model_", StringComparison.Ordinal);
        return u >= 0 && N(modelName.Substring(u + 6)) == N(want);
    }

    /// Every OnClickHandler, inactive ones too (an inactive GameObject can't be tapped: Scrapyard's
    /// crusher is off until MapEventCrusherCooldown's SimTimeElapsed 60 s of round time turns it on).
    static IEnumerable<Il2CppAssets.Scripts.Unity.Map.Effects.InteractableClick> Clicks() =>
        UnityEngine.Resources.FindObjectsOfTypeAll<Il2CppAssets.Scripts.Unity.Map.Effects.InteractableClick>().Where(c => c != null && c.gameObject.scene.IsValid());

    static IEnumerable<Il2Cpp.OnClickHandler> Handlers() =>
        UnityEngine.Resources.FindObjectsOfTypeAll<Il2Cpp.OnClickHandler>().Where(h => h != null && h.gameObject.scene.IsValid());

    /// "# mapitem click <name> clicks C locked L" per OnClickHandler, "# mapitem seq <name> <n>" per
    /// InteractableClickSequence, "# mapitem removeable i <name> cost C x y active A", "# mapitem regen
    /// i <name> x y active A", "# mapitem gizmo i <name> area <areaName> cost C".
    internal static void List(Simulation sim, List<string> outLines)
    {
        foreach (var h in Handlers())
            outLines.Add($"# mapitem click {N(h.gameObject.name)} clicks {h.clicksBeforeActivate} locked {(h.locked ? 1 : 0)} active {(h.isActiveAndEnabled ? 1 : 0)}");
        foreach (var ic in Clicks())
            outLines.Add($"# mapitem iclick {N(ic.gameObject.name)} handler {N(ic.onClickHandler?.gameObject.name)} clicks {ic.onClickHandler?.clicksBeforeActivate ?? -1} active {(ic.onClickHandler != null && ic.onClickHandler.isActiveAndEnabled ? 1 : 0)}");
        foreach (var q in UnityEngine.Object.FindObjectsOfType<Il2CppAssets.Scripts.Unity.Map.Effects.InteractableClickSequence>())
            outLines.Add($"# mapitem seq {N(q.gameObject.name)} {q.sequence?.Length ?? 0} sync {(q.syncToSimulation ? 1 : 0)}");
        var mm = sim.model.map;
        if (mm.removeables != null)
            for (int i = 0; i < mm.removeables.Length; i++)
            {
                var r = mm.removeables[i];
                outLines.Add($"# mapitem removeable {i} {N(r.name)} cost {r.removealCost} {F(r.position.x)} {F(r.position.y)} z {F(r.position.z)} active {(r.isActive ? 1 : 0)}");
            }
        if (mm.regenRemovables != null)
            for (int i = 0; i < mm.regenRemovables.Length; i++)
            {
                var r = mm.regenRemovables[i];
                outLines.Add($"# mapitem regen {i} {N(r.name)} {F(r.position.x)} {F(r.position.y)} z {F(r.position.z)} active {(r.isActive ? 1 : 0)}");
            }
        var gz = sim.map.gizmos;
        if (gz != null)
            for (int i = 0; i < gz.Count; i++)
            {
                var g = gz[i];
                outLines.Add($"# mapitem gizmo {i} {N(g.gizmoModel?.name)} area {N(g.gizmoModel?.areaName)} cost {g.GetActivateCost()}");
            }
    }

    /// Points to click for a removeable / regen: inside its linked areas (Map.GetAreasLinkedToRemovable
    /// @0x181297c90 matches RemoveableModel.ids, RegenRemovableModel.areaId, to Area.areaModel.id), the
    /// polygon's vertex mean first, then the bounds centre, then each vertex pulled 25% / 50% inward;
    /// last the model position on the ground (y - z / tan 60). Regens and scene-made removeables carry
    /// position 0,0, so the area is what the player taps.
    static List<(float x, float y)> BuyPoints(Simulation sim, IEnumerable<int> ids, Il2CppAssets.Scripts.Simulation.SMath.Vector3 p)
    {
        var pts = new List<(float, float)>();
        var want = new HashSet<int>(ids);
        var areas = sim.map.areas;
        if (areas != null && want.Count > 0)
            for (int i = 0; i < areas.Count; i++)
            {
                var am = areas[i]?.areaModel;
                var poly = am?.polygon;
                if (poly == null || !want.Contains(am.id.Id)) continue;
                var v = poly.points;
                if (v == null || v.Length == 0) continue;
                float mx = 0, my = 0;
                for (int k = 0; k < v.Length; k++) { mx += v[k].x; my += v[k].y; }
                mx /= v.Length; my /= v.Length;
                var cands = new List<(float, float)> { (mx, my), ((poly.boundsMin.x + poly.boundsMax.x) / 2, (poly.boundsMin.y + poly.boundsMax.y) / 2) };
                foreach (var t in new[] { 0.25f, 0.5f })
                    for (int k = 0; k < v.Length; k++) cands.Add((v[k].x + (mx - v[k].x) * t, v[k].y + (my - v[k].y) * t));
                foreach (var c in cands)
                    if (am.IsPointInside(new Il2CppAssets.Scripts.Simulation.SMath.Vector2(c.Item1, c.Item2))) pts.Add(c);
            }
        pts.Add((p.x, p.y - p.z / 1.7320509f));
        return pts;
    }

    // A buy whose target can't be selected yet (inactive, e.g. Castle Revenge's engine until its 75 s
    // cooldown, or a removeable a click sequence reveals) is retried every frame for up to this many.
    const int BuyWaitFrames = 7200;

    internal static void Do(Simulation sim, MapActionSpec a, int f) => Do(sim, a, f, f);

    static string PathOf(Transform t)
    {
        var s = t.gameObject.name;
        for (var p = t.parent; p != null; p = p.parent) s = p.gameObject.name + "/" + s;
        return s.Replace(' ', '_');
    }

    /// Every active Button: "# button frame interactable path x y w h" (its screen rect).
    static void ListButtons(int f)
    {
        var corners = new Il2CppInterop.Runtime.InteropTypes.Arrays.Il2CppStructArray<Vector3>(4);
        foreach (var x in UnityEngine.Object.FindObjectsOfType<UnityEngine.UI.Button>())
        {
            if (!x.gameObject.activeInHierarchy) continue;
            float rx = 0, ry = 0, rw = 0, rh = 0;
            var rt = x.GetComponent<RectTransform>();
            if (rt != null)
            {
                rt.GetWorldCorners(corners);
                var cv = x.GetComponentInParent<Canvas>();
                var cam = cv == null || cv.renderMode == RenderMode.ScreenSpaceOverlay ? null : cv.worldCamera;
                var a0 = RectTransformUtility.WorldToScreenPoint(cam, corners[0]);
                var a2 = RectTransformUtility.WorldToScreenPoint(cam, corners[2]);
                rx = a0.x; ry = a0.y; rw = a2.x - a0.x; rh = a2.y - a0.y;
            }
            Recorder.Out?.WriteLine($"# button {f} {(x.interactable ? 1 : 0)} {PathOf(x.transform)} {rx:0} {ry:0} {rw:0} {rh:0}");
        }
    }

    /// kind "theme" / "sell": the `index`-th live tower whose TowerModel.baseId is `name` (factory
    /// order). "theme": its TSM theme button, as TSMThemeSmallUpgradeable.OnButtonPress
    /// (@0x180eebf70) sends it: UnityToSimulation.PerformTsmThemeAction(inputId, towerId, buttonId,
    /// TSMInfoModel{int1 = inputId}) (queued; _Impl @0x1807e0ec0 acts only when Tower.owner ==
    /// inputId, then Tower.OnTsmThemeAction -> HasUpgradeableProjectiles.OnTsmThemeAction). Writes
    /// "# maptheme <name> <index> <frame> - owner <o> input <i> count <upgradeCount> active <0/1>",
    /// then a frame later "# maptheme_result <name> <index> <frame> <ok> cash <c0> <c1> count <n0>
    /// <n1> model <active projectile id> at <frame>". "sell": its sell button, InGame.SellTower
    /// (@0x180ddea10: nothing for blockSelling, else UnityToSimulation.SellTower). Writes "# mapsell
    /// <name> <index> <frame> - block <0/1>", then "# mapsell_result <name> <index> <frame> <sold>
    /// cash <c0> <c1> at <frame>".
    static void TowerAction(Simulation sim, MapActionSpec a, int f, int input, double cash0)
    {
        var list = sim.factory.GetFactory<Tower>().up.list;
        Tower tw = null;
        int seen = 0;
        for (int j = 0; j < list.Count; j++)
        {
            var x = list[j];
            if (x == null || x.IsDestroyed || x.towerModel == null || x.towerModel.baseId != a.name) continue;
            if (seen++ == a.index) { tw = x; break; }
        }
        if (tw == null)
        {
            MelonLogger.Msg($"SimRecorder map {a.kind} {a.name}#{a.index} frame {f}: no such tower");
            Recorder.Out?.WriteLine($"# map{a.kind}_missing {N(a.name)} {a.index} {f}");
            return;
        }
        if (a.kind == "sell")
        {
            bool block = tw.towerModel.blockSelling;
            Il2CppAssets.Scripts.Unity.Bridge.TowerToSimulation tts = null;
            var e = InGame.instance.bridge.GetAllTowers().GetEnumerator().Cast<Il2CppSystem.Collections.IEnumerator>();
            while (e.MoveNext())
            {
                var c = e.Current.Cast<Il2CppAssets.Scripts.Unity.Bridge.TowerToSimulation>();
                if (c.tower != null && c.tower.Id.Id == tw.Id.Id) tts = c;
            }
            if (tts == null) { Recorder.Out?.WriteLine($"# mapsell_missing {N(a.name)} {a.index} {f} tts"); return; }
            InGame.instance.SellTower(input, tts);
            Recorder.Out?.WriteLine($"# mapsell {N(a.name)} {a.index} {f} - block {(block ? 1 : 0)}");
            Recorder.Later.Add((f + 1, () =>
            {
                Recorder.Out?.WriteLine($"# mapsell_result {N(a.name)} {a.index} {f} {(tw.IsDestroyed ? 1 : 0)} cash {cash0} {sim.GetCash(-1)} at {Recorder.Recorded}");
                MelonLogger.Msg($"SimRecorder map sell {a.name}#{a.index} frame {f}: block {block}, destroyed {tw.IsDestroyed}, cash {cash0} -> {sim.GetCash(-1)}");
            }));
            return;
        }
        // (The tower's HasUpgradeableProjectiles, for the log.)
        Il2CppAssets.Scripts.Simulation.Towers.Weapons.Behaviors.HasUpgradeableProjectiles hu = null;
        var l = tw.attackBehaviorsInDependants.list;
        for (int k = 0; k < l.Count && hu == null; k++)
        {
            var wp = l[k]?.TryCast<Weapon>();
            if (wp == null || wp.weaponBehaviors == null) continue;
            var wbl = wp.weaponBehaviors.list;
            for (int q = 0; q < wbl.Count && hu == null; q++)
                hu = wbl[q]?.TryCast<Il2CppAssets.Scripts.Simulation.Towers.Weapons.Behaviors.HasUpgradeableProjectiles>();
        }
        int count0 = hu?.upgradeCount ?? -1;
        bool active0 = hu?.activeProjectile != null && !hu.activeProjectile.IsDestroyed;
        var info = new Il2CppAssets.Scripts.Models.TowerSelectionMenuTheme.TSMInfoModel();
        info.int1 = input;
        InGame.instance.bridge.PerformTsmThemeAction(input, tw.Id, "Upgrade", info);
        Recorder.Out?.WriteLine($"# maptheme {N(a.name)} {a.index} {f} - owner {tw.owner} input {input} count {count0} active {(active0 ? 1 : 0)}");
        Recorder.Later.Add((f + 1, () =>
        {
            int count1 = hu?.upgradeCount ?? -1;
            string model = hu?.activeProjectile?.projectileModel?.id ?? "-";
            double cash1 = sim.GetCash(-1);
            Recorder.Out?.WriteLine($"# maptheme_result {N(a.name)} {a.index} {f} {(count1 != count0 ? 1 : 0)} cash {cash0} {cash1} count {count0} {count1} model {N(model)} at {Recorder.Recorded}");
            MelonLogger.Msg($"SimRecorder map theme {a.name}#{a.index} frame {f}: upgradeCount {count0} -> {count1}, light {model}, cash {cash0} -> {cash1}");
        }));
    }

    static void Do(Simulation sim, MapActionSpec a, int f, int since)
    {
        var bridge = InGame.instance.bridge;
        int input = bridge.GetInputId();
        double cash0 = sim.GetCash(-1);
        if (a.kind == "click")
        {
            var seq = UnityEngine.Object.FindObjectsOfType<Il2CppAssets.Scripts.Unity.Map.Effects.InteractableClickSequence>()
                .FirstOrDefault(q => q.gameObject.name == a.name);
            var hs = new List<Il2Cpp.OnClickHandler>();
            if (seq != null && seq.sequence != null)
                foreach (var h in seq.sequence) hs.Add(h);
            else
            {
                // The handler an InteractableClick is wired to (the one whose activation reaches the
                // simulation; a GameObject can carry several: Ravine's InteractableSword has 1- and
                // 23-click ones), named by the InteractableClick's GameObject (the name the simulation
                // gets) or the handler's; else any handler on a GameObject of that name.
                var wired = Clicks().Where(c => c.onClickHandler != null && (N(c.gameObject.name) == N(a.name) || N(c.onClickHandler.gameObject.name) == N(a.name))).Select(c => c.onClickHandler).ToList();
                var all = wired.Count > 0 ? wired : Handlers().Where(x => N(x.gameObject.name) == N(a.name)).ToList();
                var h = all.Where(x => x.isActiveAndEnabled).Skip(a.index).FirstOrDefault();
                if (h != null) hs.Add(h);
                else if (all.Count > 0)
                {
                    // (Only inactive: a player can't tap it now.)
                    MelonLogger.Msg($"SimRecorder map click {a.name}#{a.index} frame {f}: inactive ({all.Count} found)");
                    Recorder.Out?.WriteLine($"# mapclick_inactive {N(a.name)} {a.index} {f}");
                    return;
                }
            }
            if (hs.Count == 0)
            {
                MelonLogger.Msg($"SimRecorder map click {a.name}#{a.index} frame {f}: not found");
                Recorder.Out?.WriteLine($"# mapclick_missing {N(a.name)} {a.index} {f}");
                return;
            }
            int done = 0;
            foreach (var h in hs)
            {
                if (h == null) continue;
                if (h.locked) { MelonLogger.Msg($"SimRecorder map click {h.gameObject.name}: locked, skipped"); continue; }
                h.OnActivate(input);
                done++;
            }
            Recorder.Out?.WriteLine($"# mapclick {N(a.name)} {a.index} {f} {done}/{hs.Count}");
            MelonLogger.Msg($"SimRecorder map click {a.name}#{a.index} frame {f}: {done}/{hs.Count} handlers activated" + (seq != null ? $", sequence completed {seq.sequenceCompleted} at {seq.currSeq}" : ""));
            Recorder.Later.Add((f + 1, () =>
            {
                Recorder.Out?.WriteLine($"# mapclick_result {N(a.name)} {a.index} {f} cash {cash0} {sim.GetCash(-1)} at {Recorder.Recorded}");
                MelonLogger.Msg($"SimRecorder map click {a.name}#{a.index} frame {f}: cash {cash0} -> {sim.GetCash(-1)} by frame {Recorder.Recorded}");
            }));
            return;
        }
        if (a.kind == "theme" || a.kind == "sell") { TowerAction(sim, a, f, input, cash0); return; }
        if (a.kind == "select")
        {
            float px = a.point.Count == 2 ? a.point[0] : 0, py = a.point.Count == 2 ? a.point[1] : 0;
            var sel = bridge.GetSelection(new UnityEngine.Vector2(px, py), 20f);
            var tn = sel == null ? "nothing" : (sel.TryCast<Il2CppSystem.Object>()?.GetIl2CppType()?.Name ?? "?");
            if (sel != null)
            {
                // (InGame.InputManagers: the local player's first.)
                var en = InGame.instance.InputManagers.GetEnumerator().Cast<Il2CppSystem.Collections.IEnumerator>();
                if (en.MoveNext()) en.Current.Cast<Il2CppAssets.Scripts.Unity.UI_New.InGame.InputManager>().SetSelected(sel);
            }
            Recorder.Out?.WriteLine($"# mapselect {f} {tn} at {px} {py}");
            MelonLogger.Msg($"SimRecorder map select at {px},{py} frame {f}: {tn}");
            return;
        }
        if (a.kind == "list_buttons") { ListButtons(f); return; }
        if (a.kind == "online_look")
        {
            // Couch co-op shows UiCoopManager.couchPlayers in place of coopPlayer (UiCoopManager.Initialise @0x180da3ec0): the online
            // match's own object on instead. Shown only; nothing is sent.
            var cm = UnityEngine.Object.FindObjectOfType<Il2CppAssets.Scripts.Unity.UI_New.Coop.UiCoopManager>();
            if (cm?.coopPlayer != null) cm.coopPlayer.SetActive(true);
            if (cm?.couchPlayers != null) cm.couchPlayers.SetActive(false);
            Recorder.Out?.WriteLine($"# online_look {f} {(cm?.coopPlayer != null ? 1 : 0)} {(cm?.couchPlayers != null ? 1 : 0)}");
            return;
        }
        if (a.kind == "panel")
        {
            var panel = UnityEngine.Object.FindObjectsOfType<Il2CppAssets.Scripts.Unity.UI_New.InGame.Removables.RemovablePanel>().FirstOrDefault();
            var pb = panel == null ? null : (a.name == "cancel" ? panel.cancelBtn : panel.confirmBtn);
            string cost = "-";
            try { cost = panel?.costTxt?.text?.Replace(' ', '_') ?? "-"; } catch (Exception) { }
            bool shown = panel != null && panel.panelRect != null && panel.panelRect.gameObject.activeInHierarchy;
            Recorder.Out?.WriteLine($"# mappanel {a.name} {f} shown {(shown ? 1 : 0)} cost {cost} interactable {(pb != null && pb.interactable ? 1 : 0)} {(pb == null ? "-" : PathOf(pb.transform))}");
            MelonLogger.Msg($"SimRecorder map panel {a.name} frame {f}: panel {(panel != null)} shown {shown} cost {cost} button {(pb == null ? "none" : PathOf(pb.transform))}");
            if (pb == null) { ListButtons(f); return; }
            try { pb.onClick.Invoke(); } catch (Exception e) { MelonLogger.Msg("map panel: " + e.Message); }
            Recorder.Later.Add((f + 1, () => Recorder.Out?.WriteLine($"# mappanel_result {a.name} {f} cash {cash0} {sim.GetCash(-1)} at {Recorder.Recorded}")));
            return;
        }
        if (a.kind == "press")
        {
            var btns = UnityEngine.Object.FindObjectsOfType<UnityEngine.UI.Button>().Where(x => x.gameObject.activeInHierarchy && (a.name.Contains('/') ? PathOf(x.transform).EndsWith("/" + a.name) : x.gameObject.name == a.name)).ToList();
            var btn = btns.Skip(a.index).FirstOrDefault();
            Recorder.Out?.WriteLine($"# mappress {N(a.name)} {f} found {btns.Count} interactable {(btn != null && btn.interactable ? 1 : 0)}");
            if (btn == null) { ListButtons(f); return; }
            try { btn.onClick.Invoke(); } catch (Exception e) { MelonLogger.Msg("map press: " + e.Message); }
            if (a.shots.Count > 0 || a.close) MelonCoroutines.Start(Recorder.PressShots(a));
            Recorder.Later.Add((f + 1, () => Recorder.Out?.WriteLine($"# mappress_result {N(a.name)} {f} cash {cash0} {sim.GetCash(-1)} at {Recorder.Recorded}")));
            return;
        }
        if (a.kind != "buy") { MelonLogger.Msg($"SimRecorder map action kind {a.kind}: unknown"); return; }
        // "gizmo#i" / "removeable#i" / "regen#i": by index in Map.gizmos / MapModel.removeables /
        // regenRemovables (the "# mapitem" order), for names that can't be known before a run.
        string byKind = null; int byIndex = -1;
        int hash = a.name.IndexOf('#');
        if (hash > 0 && int.TryParse(a.name.Substring(hash + 1), out var bi)) { byKind = a.name.Substring(0, hash); byIndex = bi; }
        var gz = sim.map.gizmos;
        if (gz != null && (byKind == null || byKind == "gizmo"))
            for (int i = 0; i < gz.Count; i++)
            {
                var g = gz[i];
                if (byKind != null ? i != byIndex : !Is(g.gizmoModel?.name, a.name, g.gizmoModel?.areaName)) continue;
                int cost = g.GetActivateCost();
                bool can = g.IsInteractable(), off = g.IsDisabled();
                bridge.OnInteractWithGizmo(input, g);
                Recorder.Out?.WriteLine($"# mapbuy gizmo {N(a.name)} {i} {f} - cost {cost}");
                int gi = i;
                Recorder.Later.Add((f + 1, () =>
                {
                    double cash1 = sim.GetCash(-1);
                    // (Workshop's first use is free, firstUseCost 0: ok is any change in cash or the gizmo's
                    // own state, its next cost included.)
                    int cost1 = g.GetActivateCost();
                    bool can1 = g.IsInteractable(), off1 = g.IsDisabled();
                    bool ok = cash1 != cash0 || cost1 != cost || can1 != can || off1 != off;
                    Recorder.Out?.WriteLine($"# mapbuy_result gizmo {N(a.name)} {gi} {f} {(ok ? 1 : 0)} cash {cash0} {cash1} cost {cost} {cost1} interactable {(can ? 1 : 0)} {(can1 ? 1 : 0)} disabled {(off ? 1 : 0)} {(off1 ? 1 : 0)} at {Recorder.Recorded}");
                    MelonLogger.Msg($"SimRecorder map gizmo {a.name} ({gi}) frame {f}: cost {cost} interactable {can} disabled {off} -> interactable {g.IsInteractable()} disabled {g.IsDisabled()}, cash {cash0} -> {cash1} by frame {Recorder.Recorded}");
                }));
                return;
            }
        var mm = sim.model.map;
        bool Try<TM, TS>(string kind, Il2CppInterop.Runtime.InteropTypes.Arrays.Il2CppReferenceArray<TM> models, Func<TM, Il2CppAssets.Scripts.Simulation.SMath.Vector3> pos,
            Func<TM, IEnumerable<int>> areaIds, Func<TS, TM> modelOf, Func<TS, bool> active, Action<TS> sell) where TM : Il2CppAssets.Scripts.Models.Model where TS : Il2CppInterop.Runtime.InteropTypes.Il2CppObjectBase
        {
            if (models == null || (byKind != null && byKind != kind)) return false;
            int seen = 0;
            for (int i = 0; i < models.Length; i++)
            {
                var m = models[i];
                if (byKind != null ? i != byIndex : (!Is(m.name, a.name) || seen++ != a.index)) continue;
                // An explicit point, else inside the linked area, else the model position on the ground.
                var pts = a.point.Count == 2 ? new List<(float x, float y)> { (a.point[0], a.point[1]) } : BuyPoints(sim, areaIds(m), pos(m));
                TS it = null; string got = "nothing"; float cx = 0, cy = 0;
                foreach (var (px, py) in pts)
                {
                    cx = px; cy = py;
                    var sel = sim.GetSelection(new Il2CppAssets.Scripts.Simulation.SMath.Vector2(cx, cy), 20f);
                    var c = sel == null ? null : sel.TryCast<TS>();
                    if (c != null && modelOf(c)?.Pointer == m.Pointer && active(c)) { it = c; break; }
                    var g1 = sel == null ? "nothing" : (c != null && modelOf(c)?.Pointer == m.Pointer ? "it_inactive" : (sel.TryCast<Il2CppSystem.Object>()?.GetIl2CppType()?.Name ?? "?"));
                    if (got != "it_inactive") got = g1;  // (it, inactive, at any point says more than the fallback's pick)
                }
                if (it == null)
                {
                    if (f - since < BuyWaitFrames)
                    {
                        // Not selectable yet: try again next frame (the player taps once it shows).
                        if (f == since)
                        {
                            MelonLogger.Msg($"SimRecorder map {kind} {a.name}#{a.index} frame {f}: {pts.Count} points select {got}, waiting");
                            Recorder.Out?.WriteLine($"# mapbuy_wait {kind} {N(a.name)} {a.index} {f} selects {got}");
                        }
                        Recorder.Later.Add((f + 1, () => Do(sim, a, f + 1, since)));
                        return true;
                    }
                    MelonLogger.Msg($"SimRecorder map {kind} {a.name}#{a.index} frame {f}: a click at {cx},{cy} selects {got}, not it");
                    Recorder.Out?.WriteLine($"# mapbuy_missing {kind} {N(a.name)} {a.index} {f} selects {got}");
                    return true;
                }
                bool was = active(it);
                sell(it);
                Recorder.Out?.WriteLine($"# mapbuy {kind} {N(a.name)} {a.index} {f} - model {i}");
                int mi = i;
                Recorder.Later.Add((f + 1, () =>
                {
                    double cash1 = sim.GetCash(-1);
                    // (Free ones, Ancient Portal's switches and SpaPits' popup, show only in the active flag.)
                    bool now = active(it);
                    Recorder.Out?.WriteLine($"# mapbuy_result {kind} {N(a.name)} {a.index} {f} {(cash1 != cash0 || now != was ? 1 : 0)} cash {cash0} {cash1} active {(was ? 1 : 0)} {(now ? 1 : 0)} at {Recorder.Recorded}");
                    MelonLogger.Msg($"SimRecorder map {kind} {a.name}#{a.index} (model {mi}) frame {f}: active {was} -> {active(it)}, cash {cash0} -> {cash1} by frame {Recorder.Recorded}");
                }));
                return true;
            }
            return false;
        }
        if (Try<Il2CppAssets.Scripts.Models.Map.RemoveableModel, Il2CppAssets.Scripts.Simulation.Track.Removeable>("removeable", mm.removeables, m => m.position,
                m => m.ids == null ? Enumerable.Empty<int>() : Enumerable.Range(0, m.ids.Count).Select(k => m.ids[k].Id).ToList(), r => r.removeableModel, r => r.isActive, r => bridge.SellRemoveable(input, r))) return;
        if (Try<Il2CppAssets.Scripts.Models.Map.RegenRemovableModel, Il2CppAssets.Scripts.Simulation.Map.RegenRemovable>("regen", mm.regenRemovables, m => m.position,
                m => new[] { m.areaId.Id }, r => r.regenRemovableModel, r => r.isActive, r => bridge.SellRegenRemovable(input, r))) return;
        MelonLogger.Msg($"SimRecorder map buy {a.name}#{a.index} frame {f}: no gizmo / removeable / regen of that name");
        Recorder.Out?.WriteLine($"# mapbuy_missing - {N(a.name)} {a.index} {f} none");
    }
}

/// The name the simulation got (Map.InteractableClicked, the input action's target): "# mapclicked <name> <frame>".
[HarmonyPatch(typeof(Il2CppAssets.Scripts.Simulation.Track.Map), nameof(Il2CppAssets.Scripts.Simulation.Track.Map.InteractableClicked))]
static class MapClickedLogPatch
{
    static void Postfix(string interactableName)
    {
        if (Recorder.Sc == null || Recorder.Out == null) return;
        Recorder.Out.WriteLine($"# mapclicked {(string.IsNullOrEmpty(interactableName) ? "-" : interactableName.Replace(' ', '_'))} {Recorder.Recorded}");
        MelonLogger.Msg($"SimRecorder: Map.InteractableClicked {interactableName} frame {Recorder.Recorded}");
    }
}

/// The picture's own state (Scenario.visual_seed, lab_frame): seeds, clocks, particles, animators, display places.
static unsafe class Visual
{
    static readonly HashSet<int> seeded = new();
    static string F(float v) => v.ToString("R", CultureInfo.InvariantCulture);
    static string V(Vector3 v) => F(v.x) + "," + F(v.y) + "," + F(v.z);
    static string Q(Quaternion q) => F(q.x) + "," + F(q.y) + "," + F(q.z) + "," + F(q.w);

    static string PathOf(Transform t)
    {
        var s = t.gameObject.name;
        for (var p = t.parent; p != null; p = p.parent) s = p.gameObject.name + "/" + s;
        return s.Replace(' ', '_');
    }

    // FNV-1a of the system's path below its prefab root ("Name(Clone)"): the same for every copy of a prefab.
    public static uint SeedOf(string path, int salt)
    {
        int cut = 0;
        for (int i = path.IndexOf("(Clone)", StringComparison.Ordinal); i >= 0; i = path.IndexOf("(Clone)", i + 1, StringComparison.Ordinal))
            cut = path.LastIndexOf('/', i) + 1;
        uint h = 2166136261;
        foreach (char ch in path.Substring(cut).Replace("(Clone)", "")) h = (h ^ (byte)ch) * 16777619;
        h = (h ^ (uint)salt) * 16777619;
        return h == 0 ? 1 : h;
    }

    // Each drawn frame: UnityEngine.Random starts from the recorded frame; each particle system not seen before gets its
    // seed once it isn't playing (a pooled copy or a prototype: Unity refuses a new seed while one plays; a map's own system,
    // which plays from the start, is stopped, seeded and started again).
    public static void Seed(int salt, int frame)
    {
        UnityEngine.Random.InitState(salt * 7919 + frame);
        foreach (var ps in Resources.FindObjectsOfTypeAll<ParticleSystem>())
        {
            if (ps == null || !seeded.Add(ps.GetInstanceID())) continue;
            bool on = ps.gameObject.activeInHierarchy && ps.isPlaying;
            if (on) ps.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
            ps.useAutoRandomSeed = false;
            ps.randomSeed = SeedOf(PathOf(ps.transform), salt);
            if (on) ps.Play(false);
        }
    }

    /// The shaders' clock (_Time) while a seeded scene records: RestartClock at its first drawn frame, 1/60 s more each; -1: the game's own.
    public static float Clock = -1f;
    const float RestartClock = 100f;
    static int ticks;
    static bool timePatched;
    public static void Tick() { Clock = RestartClock + ++ticks / 60f; InGame.instance.stepTarget = 0; }

    static float holdSince = -1f;
    static int holdFrames;
    /// Before the restart the simulation stands still until the towers' models are loaded (their number of frames differs per launch).
    /// Then InGame.stepTarget, the time left over between two steps (InGame.UpdateSimulation @0x180de4d00), is 0 and stays it: every
    /// display is drawn at its place + speed x that time (UnityDisplayNode.SetPosition @0x18187eec0), a fixed part of a step off otherwise.
    public static bool Hold()
    {
        if (holdSince < 0f) { holdSince = Time.realtimeSinceStartup; holdFrames = 0; }
        bool wait = ++holdFrames < 60 || Time.realtimeSinceStartup - holdSince < 2f || (Time.deltaTime > 0f && holdFrames < 900); // (the restart's own frame takes no step)
        Il2CppAssets.Scripts.Simulation.TimeManager.gamePaused = wait;
        InGame.instance.stepTarget = wait ? -1000 : 0;
        if (!wait) holdSince = -1f;
        return wait;
    }
    static void ShaderTime(ref float time) { if (Clock >= 0f) time = Clock; }

    // The first drawn frame of a seeded scene: everything that runs since the map loaded (for a time no two launches share)
    // starts again: particle systems, animators (state time 0), PlayableAnimatorSimple (time 0; a random speed becomes 1).
    public static void Restart(HarmonyLib.Harmony h, TextWriter o)
    {
        ticks = 0; Clock = RestartClock;
        // (The hand pointer is a sprite in the scene: it would be in the pictures.)
        foreach (var c in UnityEngine.Object.FindObjectsOfType<Il2CppAssets.Cursor>()) c.gameObject.SetActive(false);
        if (!timePatched)
        {
            timePatched = true;
            var m = AccessTools.Method(typeof(UnityEngine.Rendering.Universal.ScriptableRenderer), "SetShaderTimeValues");
            h.Patch(m, new HarmonyMethod(AccessTools.Method(typeof(Visual), nameof(ShaderTime))));
        }
        int np = 0, na = 0, ns = 0;
        foreach (var ps in UnityEngine.Object.FindObjectsOfType<ParticleSystem>())
        {
            if (ps == null || !ps.isPlaying) continue;
            ps.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
            ps.Play(false); np++;
        }
        foreach (var an in UnityEngine.Object.FindObjectsOfType<Animator>())
        {
            if (an == null || !an.isActiveAndEnabled || an.runtimeAnimatorController == null) continue;
            for (int l = 0; l < an.layerCount; l++) an.Play(an.GetCurrentAnimatorStateInfo(l).fullPathHash, l, 0f);
            na++;
        }
        foreach (var pa in UnityEngine.Object.FindObjectsOfType<Il2CppAssets.Scripts.Unity.Display.Animation.PlayableAnimatorSimple>())
        {
            if (pa == null || !pa.IsInitialized) continue;
            if (pa.randomizeSpeed) pa.PlaybackSpeed = 1f;
            pa.Time = 0; ns++;
        }
        // The towers' own player (no Unity controller): its state from the start; the idle variants, chosen at random, stay out
        // (MonkeyAnimationController.SelectIdleHighQuality: only the attack-ready idle or the plain one).
        int nm = 0;
        foreach (var pa in UnityEngine.Object.FindObjectsOfType<Il2CppAssets.Scripts.Unity.Display.Animation.PlayableAnimator>())
        {
            if (pa == null || !pa.isActiveAndEnabled || pa.currentAnimation == null) continue;
            pa.SetAnimationTime(0f); nm++;
        }
        // The map's own props that scripts move (windmills, boats, leaves) or scroll (water, belts): from the start, at the plain speed, without
        // the random angle. (Not a display's or an effect's, "(Clone)": theirs run from when they were made.)
        int nc = 0;
        bool OfMap(Component x)
        {
            for (var t = x.transform; t != null; t = t.parent)
            {
                if (t.name.EndsWith("(Clone)")) return false;
                if (t.parent == null) return t.name == "Map";
            }
            return false;
        }
        foreach (var ca in UnityEngine.Object.FindObjectsOfType<Il2Cpp.CustomAnimationComponent>())
        {
            if (ca == null || !OfMap(ca)) continue;
            var cr = ca.TryCast<Il2Cpp.CustomRotationAnimator>();
            if (cr != null && cr.randomizeSpeed) cr.speedMultiplier = 1f;
            if (cr != null && cr.randomizeAngle) cr.angleOffset = 0f;
            ca.elapsed = 0f; nc++;
        }
        foreach (var cs in UnityEngine.Object.FindObjectsOfType<Il2Cpp.CustomRotationSimple>())
            if (cs != null && OfMap(cs)) { cs.angle = cs.startingAngle; nc++; }
        foreach (var st in UnityEngine.Object.FindObjectsOfType<Il2CppAssets.Scripts.Unity.Map.ScrollTexture>())
            if (st != null && OfMap(st)) { st.currentScroll = st.min; nc++; }
        // (Eyes blink every 300 to 699 frames at random: open and off.)
        foreach (var eb in UnityEngine.Object.FindObjectsOfType<Il2CppAssets.Scripts.Unity.Display.Animation.EyesBlink>())
            if (eb != null) { eb.EndBlink(); eb.enabled = false; }
        if (!idlePatched)
        {
            idlePatched = true;
            h.Patch(AccessTools.Method(typeof(Il2CppAssets.Scripts.Unity.Display.Animation.MonkeyAnimationController), "SelectIdleHighQuality"),
                postfix: new HarmonyMethod(AccessTools.Method(typeof(Visual), nameof(PlainIdle))));
        }
        o?.WriteLine($"# visual_restart particles {np} animators {na} simple {ns} monkeys {nm} props {nc}");
    }

    static bool idlePatched;
    static void PlainIdle(Il2CppAssets.Scripts.Unity.Display.Animation.MonkeyAnimationController __instance, ref int __result)
    {
        if (Clock >= 0f && __result != 0 && __result != __instance.AttackIdleIndex) __result = 0;
    }

    static IntPtr getParticles, getState, particleClass;
    static int particleSize;

    static string S(IntPtr p) => System.Runtime.InteropServices.Marshal.PtrToStringAnsi(p);

    static void Layout(TextWriter o, IntPtr cls, string name, int depth)
    {
        IntPtr it = IntPtr.Zero, f;
        while ((f = IL2CPP.il2cpp_class_get_fields(cls, ref it)) != IntPtr.Zero)
        {
            if ((IL2CPP.il2cpp_field_get_flags(f) & 0x10) != 0) continue; // static
            var ty = IL2CPP.il2cpp_field_get_type(f);
            // (Offsets count the object header, 16 bytes.)
            o.WriteLine($"LF {name}.{S(IL2CPP.il2cpp_field_get_name(f))} {IL2CPP.il2cpp_field_get_offset(f) - 16} {S(IL2CPP.il2cpp_type_get_name(ty))}");
            var fc = IL2CPP.il2cpp_class_from_type(ty);
            if (depth < 4 && IL2CPP.il2cpp_class_is_valuetype(fc) && S(IL2CPP.il2cpp_class_get_namespace(fc)) != "System")
                Layout(o, fc, name + "." + S(IL2CPP.il2cpp_field_get_name(f)), depth + 1);
        }
    }

    static void Find(TextWriter o)
    {
        if (particleClass != IntPtr.Zero) return;
        var pc = Il2CppInterop.Runtime.Il2CppClassPointerStore<ParticleSystem>.NativeClassPtr;
        IntPtr it = IntPtr.Zero, m;
        while ((m = IL2CPP.il2cpp_class_get_methods(pc, ref it)) != IntPtr.Zero)
        {
            var n = S(IL2CPP.il2cpp_method_get_name(m));
            uint k = IL2CPP.il2cpp_method_get_param_count(m);
            if (n == "GetParticles" && k == 1)
            {
                var pt = IL2CPP.il2cpp_method_get_param(m, 0);
                var tn = S(IL2CPP.il2cpp_type_get_name(pt));
                if (!tn.Contains("[]")) continue;
                getParticles = m;
                particleClass = IL2CPP.il2cpp_class_get_element_class(IL2CPP.il2cpp_class_from_type(pt));
                uint al = 0;
                particleSize = IL2CPP.il2cpp_class_value_size(particleClass, ref al);
            }
            if (n == "GetPlaybackState" && k == 0) getState = m;
        }
        o.WriteLine($"# particle size {particleSize} state {(getState != IntPtr.Zero ? 1 : 0)}");
        if (particleClass != IntPtr.Zero) Layout(o, particleClass, "P", 0);
        if (getState != IntPtr.Zero) Layout(o, IL2CPP.il2cpp_class_from_type(IL2CPP.il2cpp_method_get_return_type(getState)), "S", 0);
    }

    // The living particles as the engine keeps them, base64 (the LF lines name the fields).
    static string Particles(ParticleSystem ps)
    {
        int n = ps.particleCount;
        if (n <= 0 || getParticles == IntPtr.Zero) return "-";
        var arr = IL2CPP.il2cpp_array_new(particleClass, (ulong)n);
        void* a = (void*)arr;
        IntPtr ex = IntPtr.Zero;
        var h = IL2CPP.il2cpp_gchandle_new(arr, true);
        IL2CPP.il2cpp_runtime_invoke(getParticles, IL2CPP.Il2CppObjectBaseToPtrNotNull(ps), &a, ref ex);
        string r = ex != IntPtr.Zero ? "!" : Convert.ToBase64String(new ReadOnlySpan<byte>((byte*)arr + 32, n * particleSize));
        IL2CPP.il2cpp_gchandle_free(h);
        return r;
    }

    static string Playback(ParticleSystem ps)
    {
        if (getState == IntPtr.Zero) return "-";
        IntPtr ex = IntPtr.Zero;
        var b = IL2CPP.il2cpp_runtime_invoke(getState, IL2CPP.Il2CppObjectBaseToPtrNotNull(ps), (void**)null, ref ex);
        if (ex != IntPtr.Zero || b == IntPtr.Zero) return "!";
        uint al = 0;
        int n = IL2CPP.il2cpp_class_value_size(IL2CPP.il2cpp_object_get_class(b), ref al);
        return Convert.ToBase64String(new ReadOnlySpan<byte>((byte*)b + 16, n));
    }

    static void System1(TextWriter o, string tag, ParticleSystem ps, string path)
    {
        var t = ps.transform;
        o.WriteLine($"{tag} {path} {ps.randomSeed} {(ps.useAutoRandomSeed ? 1 : 0)} {F(ps.time)} {ps.particleCount} {(ps.isPlaying ? 1 : 0)} {(ps.isEmitting ? 1 : 0)} "
            + $"{V(t.position)} {Q(t.rotation)} {V(t.lossyScale)} {Playback(ps)} {Particles(ps)}");
    }

    public static void State(TextWriter o, int shot, int frame)
    {
        Find(o);
        o.WriteLine($"VT {shot} {frame} {Time.frameCount} {F(Time.time)} {F(Time.deltaTime)} {F(Time.unscaledTime)} {F(Time.timeScale)} {InGame.instance.bridge.simulation.time.elapsed}");
        o.WriteLine($"VC {shot} {F(Clock)} {ticks}");
        foreach (var ps in UnityEngine.Object.FindObjectsOfType<ParticleSystem>())
            if (ps != null && ps.gameObject.activeInHierarchy) System1(o, "VP", ps, PathOf(ps.transform));
        foreach (var an in UnityEngine.Object.FindObjectsOfType<Animator>())
        {
            if (an == null || !an.isActiveAndEnabled || an.runtimeAnimatorController == null) continue;
            for (int l = 0; l < an.layerCount; l++)
            {
                var st = an.GetCurrentAnimatorStateInfo(l);
                var ci = an.GetCurrentAnimatorClipInfo(l);
                string clip = ci.Length > 0 && ci[0].clip != null ? ci[0].clip.name.Replace(' ', '_') : "-";
                o.WriteLine($"VA {PathOf(an.transform)} {l} {st.shortNameHash} {F(st.normalizedTime)} {F(st.length)} {F(st.speed * st.speedMultiplier)} {F(an.speed)} {clip} {(an.IsInTransition(l) ? 1 : 0)}");
            }
        }
        // VL: PlayableAnimator (path, state, name, seconds, speed); VS: PlayableAnimatorSimple (path, seconds, speed).
        foreach (var pa in UnityEngine.Object.FindObjectsOfType<Il2CppAssets.Scripts.Unity.Display.Animation.PlayableAnimator>())
            if (pa != null && pa.isActiveAndEnabled && pa.currentAnimation != null)
                o.WriteLine($"VL {PathOf(pa.transform)} {pa.currentAnimationState} {(pa.currentAnimation.Name ?? "-").Replace(' ', '_')} {F((float)pa.GetCurrentAnimationTime())} {F(pa.playbackSpeed)}");
        foreach (var pa in UnityEngine.Object.FindObjectsOfType<Il2CppAssets.Scripts.Unity.Display.Animation.PlayableAnimatorSimple>())
            if (pa != null && pa.isActiveAndEnabled && pa.IsInitialized)
                o.WriteLine($"VS {PathOf(pa.transform)} {F((float)pa.Time)} {F(pa.PlaybackSpeed)}");
        foreach (var n in UnityEngine.Object.FindObjectsOfType<Il2CppAssets.Scripts.Unity.Display.UnityDisplayNode>())
        {
            if (n == null || !n.gameObject.activeInHierarchy) continue;
            var t = n.transform;
            // (Last: its first renderer's sorting layer, sortingOrder and material queue.)
            var r = n.GetComponentInChildren<Renderer>();
            string so = r == null ? "- 0 0" : $"{(r.sortingLayerName ?? "-").Replace(' ', '_')} {r.sortingOrder} {(r.sharedMaterial != null ? r.sharedMaterial.renderQueue : 0)}";
            o.WriteLine($"VN {PathOf(t)} {V(t.position)} {Q(t.rotation)} {V(t.lossyScale)} {so}");
        }
        o.Flush();
    }

    public static void Lab(TextWriter o, Scenario sc)
    {
        Find(o);
        o.Flush();
        var done = new HashSet<string>();
        foreach (var src in Resources.FindObjectsOfTypeAll<ParticleSystem>())
        {
            if (src == null) continue;
            var path = PathOf(src.transform);
            if (sc.lab_filter.Count > 0 && !sc.lab_filter.Any(f => path.Contains(f))) continue;
            // (One copy of each: the path below its prefab root.)
            uint key = SeedOf(path, 0);
            if (!done.Add(key.ToString() + src.gameObject.name)) continue;
            // Only this system's own object: its children are systems of their own here.
            var go = UnityEngine.Object.Instantiate(src.gameObject);
            try
            {
                for (int i = go.transform.childCount - 1; i >= 0; i--) UnityEngine.Object.DestroyImmediate(go.transform.GetChild(i).gameObject);
                go.transform.position = Vector3.zero; go.transform.rotation = Quaternion.identity; go.transform.localScale = Vector3.one;
                go.SetActive(true);
                var ps = go.GetComponent<ParticleSystem>();
                foreach (var seed in sc.lab_seeds)
                {
                    ps.Stop(false, ParticleSystemStopBehavior.StopEmittingAndClear);
                    ps.useAutoRandomSeed = false;
                    ps.randomSeed = seed;
                    o.WriteLine($"LB {path} {seed} {sc.lab_steps}");
                    for (int k = 0; k <= sc.lab_steps; k++)
                    {
                        ps.Simulate(k == 0 ? 0f : 1f / 60f, false, k == 0, false);
                        o.WriteLine($"LS {k} {F(ps.time)} {ps.particleCount} {Playback(ps)} {Particles(ps)}");
                    }
                }
            }
            catch (Exception e) { o.WriteLine($"# lab {path}: {e.Message.Split('\n')[0]}"); }
            UnityEngine.Object.DestroyImmediate(go);
            o.Flush();
        }
        o.WriteLine("# lab end");
    }
}

/// Scenario.sound_log. One line per call, arguments in the method's order:
/// "SND frame sim" AudioManagerSim.PlaySound (@0x181381a10): audioClipRef loop unique uniqueId volume pitch delay
/// groupId groupLimit audioType. "SND frame limit open" AudioLimiterManager.PlaySound (@0x1813812e0): soundId loop
/// unique uniqueId volume groupId groupLimitId groupLimit limitCounter delay audioType pitch; open: the key's
/// limiter before the call (canPlaySound 1 = let through, 0 = blocked, new = no limiter yet, so it plays).
/// "SND frame ui selected" / "uiclip selected" AudioFactory.PlaySound / PlaySoundFromUnity: the selected UI object, then
/// the call's arguments.
// Native hooks, not Harmony: the clip argument is a struct passed by value (AudioClipReference, one string),
// and patching such a method through Il2CppInterop killed the game. The hooks read the raw arguments.
static unsafe class SoundLog
{
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    delegate void SimPlay(IntPtr self, IntPtr clip, byte loop, byte unique, IntPtr uniqueId, float volume, float pitch, float delay,
        IntPtr groupId, int groupLimit, int audioType, IntPtr method);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    delegate void LimitPlay(IntPtr self, IntPtr clip, byte loop, byte unique, IntPtr uniqueId, float volume, IntPtr groupId,
        IntPtr groupLimitId, int groupLimit, int limitCounter, float delay, int audioType, float pitch, IntPtr method);
    // (AudioFactory.PlaySound's clip is the key's string; PlaySoundFromUnity's is an AudioClip object.)
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    delegate void UiPlay(IntPtr self, IntPtr clip, IntPtr groupId, int groupLimit, float volume, float delay, byte unique,
        IntPtr uniqueId, byte loop, byte stop, byte play, int audioType, IntPtr method);

    static NativeHook<SimPlay> sim;
    static NativeHook<LimitPlay> limit;
    static NativeHook<UiPlay> ui, uiClip;

    static bool On => Recorder.Out != null && Recorder.Sc != null && Recorder.Sc.sound_log;

    static string Str(IntPtr p) => p == IntPtr.Zero || IL2CPP.Il2CppStringToManaged(p) is not { Length: > 0 } v ? "-" : v.Replace(' ', '_');
    static string Flag(byte b) => b != 0 ? "True" : "False";
    static string Num(float f) => f.ToString(System.Globalization.CultureInfo.InvariantCulture);
    static string Kind(int t) => ((Il2CppAssets.Scripts.Unity.Bridge.AudioType)t).ToString();

    static void Line(Func<string> text)
    {
        try { if (On) Recorder.Out.WriteLine(text()); }
        catch (Exception e) { MelonLogger.Msg("sound log: " + e.Message); }
    }

    static void Sim(IntPtr self, IntPtr clip, byte loop, byte unique, IntPtr uniqueId, float volume, float pitch, float delay,
        IntPtr groupId, int groupLimit, int audioType, IntPtr method)
    {
        Line(() => $"SND {Recorder.Recorded} sim {Str(clip)} {Flag(loop)} {Flag(unique)} {Str(uniqueId)} {Num(volume)} {Num(pitch)} {Num(delay)} {Str(groupId)} {groupLimit} {Kind(audioType)}");
        sim.Trampoline(self, clip, loop, unique, uniqueId, volume, pitch, delay, groupId, groupLimit, audioType, method);
    }

    static void Limit(IntPtr self, IntPtr clip, byte loop, byte unique, IntPtr uniqueId, float volume, IntPtr groupId,
        IntPtr groupLimitId, int groupLimit, int limitCounter, float delay, int audioType, float pitch, IntPtr method)
    {
        Line(() =>
        {
            string open = "?";
            try
            {
                var key = groupLimitId == IntPtr.Zero ? null : IL2CPP.Il2CppStringToManaged(groupLimitId);
                var all = self == IntPtr.Zero ? null : new Il2CppAssets.Scripts.Simulation.Audio.AudioLimiterManager(self).audioLimiters;
                open = key != null && all != null && all.ContainsKey(key) ? (all[key].canPlaySound ? "1" : "0") : "new";
            }
            catch (Exception e) { MelonLogger.Msg("sound log limiter: " + e.Message); }
            return $"SND {Recorder.Recorded} limit {open} {Str(clip)} {Flag(loop)} {Flag(unique)} {Str(uniqueId)} {Num(volume)} {Str(groupId)} {Str(groupLimitId)} {groupLimit} {limitCounter} {Num(delay)} {Kind(audioType)} {Num(pitch)}";
        });
        limit.Trampoline(self, clip, loop, unique, uniqueId, volume, groupId, groupLimitId, groupLimit, limitCounter, delay, audioType, pitch, method);
    }

    static string Ui(string kind, string clip, IntPtr groupId, int groupLimit, float volume, float delay, byte unique,
        IntPtr uniqueId, byte loop, byte stop, byte play, int audioType) =>
        $"SND {Recorder.Recorded} {kind} {Selected()} {clip} {Str(groupId)} {groupLimit} {Num(volume)} {Num(delay)} {Flag(unique)} {Str(uniqueId)} {Flag(loop)} {Flag(stop)} {Flag(play)} {Kind(audioType)}";

    static void UiRef(IntPtr self, IntPtr clip, IntPtr groupId, int groupLimit, float volume, float delay, byte unique,
        IntPtr uniqueId, byte loop, byte stop, byte play, int audioType, IntPtr method)
    {
        Line(() => Ui("ui", Str(clip), groupId, groupLimit, volume, delay, unique, uniqueId, loop, stop, play, audioType));
        ui.Trampoline(self, clip, groupId, groupLimit, volume, delay, unique, uniqueId, loop, stop, play, audioType, method);
    }

    static void UiClip(IntPtr self, IntPtr clip, IntPtr groupId, int groupLimit, float volume, float delay, byte unique,
        IntPtr uniqueId, byte loop, byte stop, byte play, int audioType, IntPtr method)
    {
        Line(() => Ui("uiclip", clip == IntPtr.Zero ? "-" : new UnityEngine.AudioClip(clip).name.Replace(' ', '_'), groupId, groupLimit,
            volume, delay, unique, uniqueId, loop, stop, play, audioType));
        uiClip.Trampoline(self, clip, groupId, groupLimit, volume, delay, unique, uniqueId, loop, stop, play, audioType, method);
    }

    static NativeHook<T> Hook<T>(Type type, string name, T detour) where T : Delegate
    {
        try
        {
            var field = Il2CppInteropUtils.GetIl2CppMethodInfoPointerFieldForGeneratedMethod(AccessTools.Method(type, name));
            var info = (IntPtr)field.GetValue(null);
            var hook = new NativeHook<T>(*(IntPtr*)info, Marshal.GetFunctionPointerForDelegate(detour));
            hook.Attach();
            MelonLogger.Msg($"sound log: hooked {type.Name}.{name}");
            return hook;
        }
        catch (Exception e) { MelonLogger.Error($"sound log: {name} not hooked: {e.Message}"); return null; }
    }

    static bool patched;
    static SimPlay simD;
    static LimitPlay limitD;
    static UiPlay uiD, uiClipD;
    internal static void Patch(HarmonyLib.Harmony harmony)
    {
        if (patched) return;
        patched = true;
        // (The delegates are kept: the native side holds their pointers.)
        (simD, limitD, uiD, uiClipD) = (Sim, Limit, UiRef, UiClip);
        sim = Hook(typeof(Il2CppAssets.Scripts.Simulation.Audio.AudioManagerSim), "PlaySound", simD);
        limit = Hook(typeof(Il2CppAssets.Scripts.Simulation.Audio.AudioLimiterManager), "PlaySound", limitD);
        ui = Hook(typeof(Il2CppAssets.Scripts.Unity.Audio.AudioFactory), "PlaySound", uiD);
        uiClip = Hook(typeof(Il2CppAssets.Scripts.Unity.Audio.AudioFactory), "PlaySoundFromUnity", uiClipD);
    }

    internal static string Selected()
    {
        var o = UnityEngine.EventSystems.EventSystem.current?.currentSelectedGameObject;
        return o == null ? "-" : o.name.Replace(' ', '_');
    }
}

/// Scenario.mouse_steps. Lines: "PTR frame n op | screen sx sy | cursor x y | entity x y | last x y or - | inworld B
/// placing B tower ID or - ignoreup B nudge N selected B | towers N cash C". cursor / entity / last are the game's own
/// cursorPositionWorld, entityPositionWorld, lastValidPosition after that Update.
static class PointerPlay
{
    static int next, tail;
    static bool held, rheld, down, up, rdown, rup;
    static Vector2 screen;
    static string op = "-";
    static string keyHeld, keyEdge;
    public static bool Key(Il2CppAssets.Scripts.Unity.UI_New.InGame.HotkeyButton b, bool edge)
    {
        var k = edge ? keyEdge : keyHeld;
        var path = b?.boundPath;
        return k != null && path != null && path.EndsWith("/" + k, StringComparison.OrdinalIgnoreCase);
    }
    public static bool On => Recorder.Out != null && Recorder.Sc != null && Recorder.Sc.mouse_steps.Count > 0;
    static bool patched;
    // How often the game asked for the scripted values and ran its own handlers since the last step line.
    static int askDown, askHeld, askUp, askCursor, ranPrime, ranEnter, ranCursorDown, ranCursorUp;
    static readonly HashSet<string> logged = new();

    static void Whole(string where, Exception e) { if (logged.Add(where)) MelonLogger.Msg($"pointer {where}: {e}"); }
    static string Safe(string name, Func<object> read)
    {
        try { return Convert.ToString(read(), System.Globalization.CultureInfo.InvariantCulture) ?? "null"; }
        catch (Exception e) { Whole(name, e); return "err"; }
    }
    static void Prime() { if (On) ranPrime++; }
    static void Enter() { if (On) ranEnter++; }
    static void SawDown() { if (On) ranCursorDown++; }
    static void SawUp() { if (On) ranCursorUp++; }

    public static void Patch(HarmonyLib.Harmony h)
    {
        next = 0; tail = 30; held = rheld = down = up = rdown = rup = false; op = "-"; keyHeld = keyEdge = null;
        screen = new Vector2(Screen.width / 2f, Screen.height / 2f);
        if (patched) return;
        patched = true;
        var im = typeof(Il2CppAssets.Scripts.Unity.UI_New.InGame.InputManager);
        var isc = typeof(Il2Cpp.InputSystemController);
        HarmonyLib.HarmonyMethod M(string n) => new HarmonyLib.HarmonyMethod(typeof(PointerPlay).GetMethod(n, System.Reflection.BindingFlags.Static | System.Reflection.BindingFlags.NonPublic));
        h.Patch(im.GetMethod("Update"), prefix: M(nameof(Before)), postfix: M(nameof(After)));
        h.Patch(im.GetMethod("GetCursorPosition"), prefix: M(nameof(Cursor)));
        h.Patch(isc.GetMethod("GetMouseButtonDown"), prefix: M(nameof(Down)));
        h.Patch(isc.GetMethod("GetMouseButton"), prefix: M(nameof(Held)));
        h.Patch(isc.GetMethod("GetMouseButtonUp"), prefix: M(nameof(Up)));
        foreach (var (method, count) in new[] { ("PrimeTower", nameof(Prime)), ("EnterPlacementMode", nameof(Enter)), ("CursorDown", nameof(SawDown)), ("CursorUp", nameof(SawUp)) })
            try { h.Patch(im.GetMethod(method), postfix: M(count)); } catch (Exception e) { Whole("patch " + method, e); }
    }

    static bool Cursor(ref Vector2 __result) { if (!On) return true; askCursor++; __result = screen; return false; }
    static bool Down(int __0, ref bool __result) { if (!On) return true; askDown++; __result = __0 == 0 ? down : __0 == 1 && rdown; return false; }
    static bool Held(int __0, ref bool __result) { if (!On) return true; askHeld++; __result = __0 == 0 ? held : __0 == 1 && rheld; return false; }
    static bool Up(int __0, ref bool __result) { if (!On) return true; askUp++; __result = __0 == 0 ? up : __0 == 1 && rup; return false; }

    static void Before(Il2CppAssets.Scripts.Unity.UI_New.InGame.InputManager __instance)
    {
        if (!On) return;
        down = up = rdown = rup = false;
        keyEdge = null;
        op = "-";
        // A hand is on a shop button before it presses it. Without that, the frame of the press is the frame the cursor leaves
        // the map, and InputManager.Update (58.2 @0x180dbf520) then cancels what ButtonActivated has just primed.
        if (next < Recorder.Sc.mouse_steps.Count && Recorder.Sc.mouse_steps[next] is { sx: not null } h && (h.op == "shop" || h.op == "drag") && h.frame - 3 <= Recorder.Recorded)
            screen = new Vector2(h.sx.Value * Screen.width, (h.sy ?? 0) * Screen.height);
        if (next >= Recorder.Sc.mouse_steps.Count || Recorder.Sc.mouse_steps[next].frame > Recorder.Recorded) return;
        var s = Recorder.Sc.mouse_steps[next++];
        op = s.op;
        try
        {
            var cam = Il2CppAssets.Scripts.Unity.UI_New.InGame.InGame.instance.sceneCamera;
            if (s.sx != null) screen = new Vector2(s.sx.Value * Screen.width, (s.sy ?? 0) * Screen.height);
            else if (s.x != null) { var v = cam.WorldToScreenPoint(new Vector3(s.x.Value, 0, -(s.y ?? 0))); screen = new Vector2(v.x, v.y); }
            switch (s.op)
            {
                case "down": down = held = true; break;
                case "up": up = true; held = false; break;
                case "rdown": rdown = rheld = true; break;
                case "rup": rup = true; rheld = false; break;
                case "cancel": __instance.CancelClicked(); break;
                case "keydown": keyHeld = keyEdge = s.key; break;
                case "keyup": keyHeld = null; break;
                case "shop": case "drag":
                    Il2CppAssets.Scripts.Unity.UI_New.InGame.StoreMenu.TowerPurchaseButton found = null;
                    foreach (var b in UnityEngine.Object.FindObjectsOfType<Il2CppAssets.Scripts.Unity.UI_New.InGame.StoreMenu.TowerPurchaseButton>())
                        if (b.TowerModel != null && b.TowerModel.baseId == s.tower) { found = b; break; }
                    if (found == null) { op += ":no_button"; break; }
                    var button = found;
                    Recorder.Out.WriteLine($"# button {s.tower} locked {Safe("GetLockedState", () => (int)button.GetLockedState())} active {Safe("active", () => button.gameObject.activeInHierarchy)} model {Safe("button model", () => button.TowerModel.name)} focused {Application.isFocused}");
                    // (A real press is the mouse going down too: InputManager.Update sees it, so the release runs CursorUp.)
                    if (!held) down = held = true;
                    if (s.op == "drag") found.StartDragging();
                    else found.ButtonActivated(new UnityEngine.EventSystems.PointerEventData(UnityEngine.EventSystems.EventSystem.current) { position = screen }, false);
                    break;
            }
        }
        catch (Exception e) { op += ":error_" + e.GetType().Name; MelonLogger.Msg("pointer: " + e); }
    }

    static void After(Il2CppAssets.Scripts.Unity.UI_New.InGame.InputManager __instance)
    {
        if (!On) return;
        if (next == 0 || (next >= Recorder.Sc.mouse_steps.Count && op == "-" && tail-- <= 0)) return;
        var im = __instance;
        var ci = System.Globalization.CultureInfo.InvariantCulture;
        string N(float f) => f.ToString("R", ci);
        // First a short line that needs little to work: where a step stops.
        if (op != "-")
        {
            Recorder.Out.WriteLine($"PTRS {Recorder.Recorded} {next} {op} | placing {Safe("inPlacementMode", () => im.inPlacementMode)} model {Safe("placementModel", () => im.placementModel == null ? "-" : im.placementModel.name)} | asked down {askDown} held {askHeld} up {askUp} cursor {askCursor} | ran prime {ranPrime} enter {ranEnter} cursordown {ranCursorDown} cursorup {ranCursorUp} | focused {Application.isFocused}");
            askDown = askHeld = askUp = askCursor = ranPrime = ranEnter = ranCursorDown = ranCursorUp = 0;
        }
        // lastValidPosition (Nullable<Vector2> at +0x148) read as raw memory: the interop getter of an empty one may throw.
        string Last()
        {
            var at = im.Pointer + 0x148;
            if (System.Runtime.InteropServices.Marshal.ReadByte(at) == 0) return "-";
            float F(int o) => BitConverter.Int32BitsToSingle(System.Runtime.InteropServices.Marshal.ReadInt32(at, o));
            return N(F(4)) + " " + N(F(8));
        }
        Il2CppAssets.Scripts.Simulation.Simulation sim = null;
        try { sim = Il2CppAssets.Scripts.Unity.UI_New.InGame.InGame.Bridge.Simulation; } catch (Exception e) { Whole("Simulation", e); }
        string valid = Safe("valid", () => !im.inPlacementMode || im.placementModel == null ? "-"
            : (object)Il2CppAssets.Scripts.Unity.UI_New.InGame.InGame.Bridge.CanPlaceTowerAt(im.entityPositionWorld, im.placementModel, Il2CppAssets.Scripts.Unity.UI_New.InGame.InGame.Bridge.GetInputId(), im.placementEntityId));
        Recorder.Out.WriteLine($"PTR {Recorder.Recorded} {next} {op} | screen {N(screen.x / Screen.width)} {N(screen.y / Screen.height)}"
            + $" | cursor {Safe("cursor", () => N(im.cursorPositionWorld.x) + " " + N(im.cursorPositionWorld.y))}"
            + $" | entity {Safe("entity", () => N(im.entityPositionWorld.x) + " " + N(im.entityPositionWorld.y))}"
            + $" | last {Safe("last", () => Last())}"
            + $" | inworld {Safe("cursorInWorld", () => im.cursorInWorld)} placing {Safe("inPlacementMode2", () => im.inPlacementMode)}"
            + $" tower {Safe("towerModel", () => im.towerModel == null ? "-" : im.towerModel.name)} ignoreup {Safe("ignoreFirstUp", () => im.ignoreFirstUp)}"
            + $" nudge {Safe("cursorMode", () => (int)im.cursorMode)} selected {Safe("selected", () => im.selected != null)}"
            + $" | valid {valid} | towers {Safe("towers", () => Recorder.AllTowers(sim).Count)} cash {Safe("cash", () => N((float)Coop.CashOf(sim, 0)))}");
    }
}
