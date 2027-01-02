# Saved games (BTD6-style map saves)

Status 2026-12-17: wired. Saving after the round-ending step (sim_thread::run_steps ->
saved_games::after_step); removed on loss / victory (no freeplay) / Restart / a new game on the
map. Front end: the map's Continue marker and the difficulty screen's ContinueSavedGame show own
saves; a new game on a saved map asks "Overwrite save heading" / "Overwrite save details"
(CommonPopup), as ModeButton.ButtonClicked @0x180c07510 (HasSavedMap: one save per map, keyed by
InGameData.Editable's map) -> PopupScreen.ShowPopup -> OverrideSavedGame @0x180c07af0
(RemoveSavedMap). Continue refuses a save whose fingerprint differs (note popup).

## Decompile (BTD6 58.2 build; decompiles in research/dumps/decomp)
- Trigger: `InGame.RoundEnd` @0x180dddb60 -> `InGame.CreateMapSave` @0x180dcd270 after every round
  ending with the match not lost; skipped for the match-winning round (matchWon, index 99).
- Removed by `InGame.OnVictory` @0x180a81730, `InGame.Lose` @0x180a801f0, `InGame.Restart`
  @0x180abf410 (`RemoveCurrentMapSave` / `ProfileModel.RemoveSavedMap`, keyed by
  `InGame.MapDataSaveId`).
- `MapSaveLoader.CreateMapSaveData` @0x1807b1170 -> MapSaveDataModel (field list in
  research/dumps/field_offsets.json): round, health, shield, extraShield, players' cash, loans,
  freeplayRoundSeed, map/difficulty/mode names, placedTowers, bloons, placedProjectiles,
  mutators, gizmo/map-event data, tower history, mods.
- `Tower.GetSaveData` @0x180d0bed0 / `SetSaveData` @0x180d14270: TowerSaveDataModel (position,
  tiers, targetType, worth, damageDealt, cashEarned, pops, livesGained, heroXpInCurrentLevel,
  flags) + each behaviour's metaData. `Ability.GetSaveMetaData` @0x181125f50 / `SetSaveMetaData`
  @0x181127d80: cooldownTimeRemaining, currentAdditionalCharges, frameAdded.
- `MapSaveLoader.LoadMapSaveData` @0x1807b46a0: SetRound, SetHealth, SetShieldIgnoreMax, SetCash,
  CreateTower + SetSaveData per tower, Bloon/Projectile SetSaveData, loans, mutators.

## RustTD6
Saved: round, health, shield, cash, debt, freeplay flag/seed, per tower id/kind/position/tiers/
target/worth/damage/cash earned/pops/lives gained/hero XP in level/ability cooldowns. Towers are
rebuilt by place + upgrade (cash restored after). Account Monkey XP is not match state.
Files: `<profile root>/saved-games/<map key>.json`, written through `save_file::write` (temp file,
flushed, renamed over the old save: a crash or full disk mid-save keeps the previous one).
Invalidation: `fingerprint` is the Monkey Knowledge only (format 3). Formats 1 and 2 hashed game.json, which most updates
re-export (game_data 133 -> 138 alone), so every save of the last release would have been refused; their fingerprint is
dropped on load. BTD6 keeps saves across versions; `restore` refuses a tower or bloon the data lacks, and then moves the
save to `.damaged.json` (the new match on the map would write over it). Open: the game's MapSaveDataModel stores
`activeKnowledge` (+0x178), probably loading with it; we refuse a save when the knowledge differs.
Format: `format` (saved_games::FORMAT, now 3). A save of an older format is converted on load
(`upgrade`, one step per format; 1 -> 2 drops the old fingerprint, which mixed the build in, so a
format 1 save loads and `restore` still refuses towers or bloons the game data lacks). A file that
can't be read (damaged, or a newer format) shows its Continue anyway; Continue says "This save
couldn't be loaded (it may be from a different version or damaged)" and offers Start Fresh, which
moves it to `<map key>.damaged.json` (a new game over it does the same). Tests: saved_games.rs.

Mods: the save keeps the mod setup (settings "mods", "mod_switches", "mod_settings") and
`mod_history` (first round, setup) for each stretch of the match. The fingerprint holds only
game.json and Monkey Knowledge; a different mod setup opens the choice popup on the
map screen's Continue only (`mod_choice`, tests in saved_games.rs): the save's mods (missing ones
downloaded from the catalogue index, greyed out if not listed) or the current ones. The defeat
screen never asks.

Also saved per tower: Bank cash, selected point, camo priority, hand and second target,
submerged, focus stance, timed mutators (MutatorSaveDataModel: their effects are read from the
list), patrol points, Bloonscrapper hover deploy point, Banana Farmer regrow link, Tech Bot
trigger / spawn point. A hero's level is restored through add_hero_xp (the level-ups' unlocks,
abilities, pets), then its in-level XP (test `a_hero_s_level_and_xp_are_restored`). Mod towers
save by their registered tower id. Bloons on screen (BloonSaveDataModel: modelId, hp, pathId,
distanceTraveled; camo and regrow state) are spawned again at their distance
(`spawn_on_unheld`).

The save's mods are for that match only: settings "mods_restore" keeps the player's setup while
switched; MenuAction::Home and the next start put it back (`restore_own_mods`, main.rs).

## Defeat screen
DefeatScreen.RunContinue @0x180b73400 and RunRestart @0x180b73440 go through the bridge
(ContinueAction: in-simulation, game/continue_game.rs, VERIFIED UnityToSimulation.ContinueAction_Impl
@0x181582d90; Restart: a new match, InGame.Restart removes the save). Neither loads the map save;
InGame.Lose has already removed it, and the next won round saves again. RetryForMMClicked
@0x180b72e00 is the race / event retry (CanRaceAgain, startMethod), and only BossDefeatScreen /
CTDefeatScreen have RestoreMapSaves (bosses / Contested Territory, not modelled here).
RRBTD6_SAVEDUMP=<file> appends a JSON line (event saved / loaded / defeat-continue, sim_elapsed,
the snapshot) for comparison with recordings.

## Boss games (BTD6 58.2, 2026-12-22, P-BOSSSAVE)

The game saves boss events (also ranked and elite). VERIFIED-DECOMP unless marked:

- **Slot:** one per boss type, Normal and Elite together: DailyChallengeExtensions.GetMapSaveId(0xd, 0, boss type). The
  save's metaData holds BossEventIsElite / BossEventIsRanked. CreateMapSave refuses only gameType 4 with
  GetBossBloonTier > 5.
- **Continue button** (BossEventScreen.SetSavedGameButtons @0x180d21a50): shown when the save's map is the event's and its
  elite / ranked are the picked ones; any other save there makes New Game ask before it overwrites.
  ContinueClicked @0x180d1a950 sets the boss up from the event and loads the save.
- **Saved:** LoadMapSaveData sets time / roundTime first. Per bloon (Bloon.GetSaveData): model id, hp, emissionIndex,
  spawnRound, path, distance, lowestLayer, cosmetic, armour, TowerSetImmunity, and the metaData of behaviours that
  implement Get/LateSetSaveMetaData. BossBloonManager: tier, bossTimes, penaltyTime.
- **Lost in the real game on load, and here too:** queued SpawnBloons, minions in flight, the entrance and death
  animations, bloon mutators (slows, damage over time, timed PauseMovement), TimeTrigger pauses, Lych's queued tombstones,
  exitEtherealAt and pause counts, a tombstone's queued spawns, the Undead model's speed / maxHealth overrides.
  isSpeedChanged is saved only for the untimed SetSpeedPercent; Redirect only while roundsRemaining >= 1.
- A boss's stuns on towers are saved with the frames left (GetMutatorSaveData @0x1807b2d00), here too (P-SAVESTUN).

RustTD6: `Save.boss` (renderer/src/game/bosses/save.rs) with `time`, `round_time` and the bloons' `spawn_round`; an event's
save is `_boss_<family>`, its setup in `custom.event`. A save without `boss` finds the boss among its bloons, with the
skulls its health has passed. `RRBTD6_NO_BOSSSAVE`, `RRBTD6_NO_SAVECLOCK`. Real-game recordings:
`_save/save_boss_bloonarius`, `_save/save_boss_blastapopoulos`. Tests: game/bosses/save/tests.rs.

## Projectiles and potions (2026-12-26, P-SAVEPROJ, P-SAVEPERMABREW; renderer/src/game/saved_projectiles.rs)
- CreateMapSaveData (58.2 @0x1807b1170) saves a projectile only if its model has a PowerProjectileModel (Road Spikes, Glue Trap,
  MOAB Mine, Camo Trap) or a `saveId`. Ordinary spike piles (0-0-0 to 0-0-4), bananas and crates are lost in the game too.
- With a saveId: the 0-0-5 Spike Factory's piles, its Paragon's piles and ability piles, Obyn's Brambles and Wall of Trees,
  Brickell's mines, Geraldo's blade traps / nails / glue tubes, Bloon Traps (filling and full), Sauda's Leaping Sword, the Sub
  Paragon's fallout, Bloonscrapper's magma, Pre Game Prep's spikes. Our data has no saveId: `save_id` tells it from the model.
- Kept: position, rotation, pierce, owner, age, rounds left, the trap's and wall's counters (GetSaveData @0x180fb23e0, SetSaveData
  @0x180fb3c10). Not kept: what it has hit. A pile saved in flight lies where it was. Model: by saveId in the tower that made it
  as it is now, else the first in the whole model; one model for each saveId. PreGamePrep.OnMatchReady (@0x181255330) puts no new
  spikes down in a resumed match.
- Potions: GetMutatorSaveData (@0x1807b2d00) has none, so Berserker Brew, Stronger Stimulant and Acidic Mixture Dip are lost in
  the game too. LoadAlchemistBrewInfo (5-x-x only; @0x181063bb0, @0x181063ec0, ApplyToTower @0x1810639f0) saves the towers with
  Permanent Brew and puts it back, always with the permanent Acidic Mixture.
- Of those that move, kept since 2027-01-01: Phoenix Rebirth's zombie ZOMG and BFB (P-SAVEZOMBIES: path, distance, age; TravelAlongPath
  @0x18101b3c0 / @0x18101b9a0) and Rosalia's Kinetic Charge (P-SAVEKINETIC: KineticChargeProjectile @0x180feabb0 / @0x180feb2a0).
  **OPEN:** still lost: Rosalia's Scatter Missile origin, Dan D'Monke's lightning spawner and magic barrier, QuickThinkingProjectileBloon,
  Spikey Geddy's small spikes, the Piranha's, Corvus' and the Ace Paragon's; whether the loaded model has the tower's buffs (ours: not) has no recording.

## Found by random play (2026-12-29, game/random_play.rs)

Load bugs, ours, all fixed; `saves_of_the_seeds_that_failed` replays them:
- A hero's drones made as it was placed again stood before it: a stale index (crash).
- Sub-towers of sub-towers (a Paragon sentry's sentries) were read before their parent.
- P-SAVEORPHAN (VERIFIED-DECOMP 58.2 LoadMapSaveData @0x1807b46a0): a saved sub-tower whose parent is gone is made
  all the same, from its own model. We dropped them.
- A Sun Temple's sacrifice groups' sub-towers weren't found; a group earned before a crosspath upgrade lost its step.
- P-SAVETEMPID: temporary ids during the load collided with saved ones (placing Corvus took a Village along).
- A sold removeable a new match doesn't offer yet refused the whole save.

The format is unchanged: older saves load the same way. Co-op doesn't use this loader.

## Every type with GetSaveMetaData (2027-01-01, renderer/src/game/saved_behaviours.rs)

All 195 types (58.2) were read. The table, by type with addresses, fields, state and test: the manager's `coverage/saves.csv`.
- New and kept now, each with its RRBTD6_NO_<NAME>: SAVEBANK (interest counts from the cash loaded), SAVEAIR (planes and helis fly
  on), SAVEREVERSE, SAVEWEAPONS (counters; lastEmission of a weapon that starts in cooldown only), SAVECOUNTS, SAVEAUTO, SAVEGRAVE,
  SAVEOVERCLOCK (Overclock, Take Aim, Blood Sacrifice), SAVESTUN, SAVEFREEZE, SAVECARRY, SAVEABILITIES, SAVEFOCUSZONE, SAVESPIRIT,
  SAVEMERGES, SAVEFREETOWERS, SAVELEAKED, SAVESHAREDCD.
- Since then (game/saved_rest_tests.rs): SAVESINGLEOUT (the Sniper Paragon's gathered charge: SniperParagonAbilityWeaponBehavior
  @0x180fb6bb0 / @0x180fb7cb0), SAVERABBITS (PetRabbitMerge @0x1810a7660 / @0x1810a7fd0), SAVEFIGURE (the Rare Quincy figure's stock price),
  SAVEITEMWORTH (what a Geraldo tower is worth).
- Lost in the game, so here too: SAVETIMEDMUT (Heat It Up, Artillery Command, Tech Terror's camo), SAVESUBKIND (a sub-tower without a
  SavedSubTowerModel: Comanche Defence, Ball of Light; Etienne's drone is made again).
- SAVETIERS: a load sets the tiers without buying them. What only the purchase did: a Druid x-5-x's vines. All else in
  `upgrade_bought`, `make_paragon` and the hero levels is a saved field, made lazily or timing of that frame.
- SAVEAREA: the load makes a tower under a temporary id, and its area (`area_of`) stayed under that one: no area buffs after Continue.
- Ordinary ability attacks under way are lost in the game (`ActivateAttackModel.isSaved`: the Battle Cat's only), and so are potions, a
  weapon's last shot, bloon slows and damage over time, farm loans. That is part of why a loaded match parts from one that was never saved.
- The rest of it, measured (`a_loaded_game_against_an_uninterrupted_one`, 8 seeds, parting 11 to 130 frames after the save): the weapons'
  last shots and turns, the synced random's place, Simulation.elapsedSinceFlush (+0x228: the flush every 60 frames counts anew;
  Simulate 58.2 @0x180bf99d0), and the factories' recycled objects and list orders. Given those, all 8 play the same to the end.

## Open
- Bloons: effects (status mutators: slow, freeze, DoT, stun...), children / layer state,
  emissionIndex and the Spawner's progress when the next round was already sent (that round's
  remaining spawns are lost; the round is not running after load).
- Paragons are back (P-SAVEPARAGON, `Game::paragon_save` / `paragon_restore`): the degree, the rest of the sacrifice, the
  graveyard, the vines' / spikes' radius, Turbo Charge, Arcane Metamorphosis and Phoenix Rebirth under way, Carpet Bomb's
  line. As in the game's own saves, Primordial Wrath is off after loading. Lost: mines and bombers under way.
- Still lost, kept by BTD6: the damage the Sniper Paragon's charged shot has gathered, a Pet Rabbits' merge under way, the moving
  projectiles with a saveId. Not checked: the Rare Quincy figure's purchase price.
- extraShield, gizmos / map events, regen removeables, tower history and max-placed counts.
  (Sold removeables are restored before the towers, untested on a map that has them.)

## Three load bugs, ours (2026-12-24)

- A sub-tower that stays (Dark Phoenix, permanent Phoenix, a Beast Handler's beast, Comanche Defence, totems) has `frames_left`
  infinite; serde_json writes that as `null`, and no such save could be read ("damaged"). `null_is_forever` reads `null` as
  infinite, so files already written load too. Co-op state for a joining player is raw float bits (rrbtd6_snap), not this JSON.
- The match's clock (`sim_elapsed`, `flush_from`, `round_clock`) was set after the towers, so what is counted from it (a Paragon's
  running abilities) was put back on the new match's clock. `restore` sets it first, as LoadMapSaveData does.
- Comanche Defence's helis weren't found in the Heli Pilot's tier (`sub_spec_for`) and were dropped; new ones took their place.
- Tests (saved_games.rs): `saves_hold_only_numbers_json_can_and_permanent_sub_towers_stay` (every tower at tier 5 of each path and
  every Paragon; any infinite or NaN number in the save), `a_loaded_match_plays_the_same_at_any_clock` (one save loaded with its
  clock as it is and 100000 frames later, compared over 1800 frames).

## Ground-truth recordings (SimRecorder, 2026-12-17)
Scenario fields (tools/mod/SimRecorder/SimRecorder.cs, Scenario): `save_exit` (frame) or `save_exit_round`
(+ `save_exit_delay` frames) leave as the pause menu's Home does (PauseScreen.QuitToMenu @0x180901ff0 ->
Game.CheckMapDataAndSave @0x1816e5cb0: the round end's mapSaveFile -> ProfileModel.SetSavedMap, SaveNow; NOT
InGame.QuitToMainMenu @0x180dda0c0, which runs RemoveCurrentMapSave(true) and drops the save: the first 16
recordings, 2026-12-17, all ended "no save"; `# save_menu has_save` is checked on the menu); `save_continue` (default true) re-enters as
ContinueGamePanel.ContinueClicked @0x180f783d0 (Editable difficulty/mode/gameType from the save, UI.LoadGame
with the MapSaveDataModel); `save_start_round` (default true) starts the next round after the loaded snapshot;
`defeat_action` continue / restart lets InGame.Lose run and calls DefeatScreen.RunContinue / RunRestart (the
Monkey Money popup of ContinueClick is skipped: nothing is spent). Header lines: `# save_exit`, `# save_found`,
`# save_continue`, `# save_loaded` (+ `_tower` / `_ability` lines), `# defeat`, `# defeat_<action>`,
`# defeat_after`; each snapshot line ends with has_save (ProfileModel.GetSavedMap for the map). Frame
numbers keep counting across the exit. Scenarios: tools/mod/scenarios/save_*.json, defeat_*.json; the
name list is docs/dev/research/saved-games-recordings.txt. Mid-round variants exit 300 frames after the
round-20 end; between-round ones at the first frame after it (rounds start on their own in recordings).

## Custom Match save (RustTD6, 2026-12-17)

Single-player Custom Match (frontend.rs `SoloCustom`, main.rs `solo_custom`; DEVIATIONS.md). It plays
as a solo challenge (`FrontAction::PlayCustom`) but, unlike challenges, saves: `Meta.custom` is its
`CustomSetup` (rules, game.json mode, map key incl. `custommap:<code>`, mod ids) and
`saved_games::saves_now_as(g, true)` allows the challenge. The one slot is `CUSTOM_KEY`
(`saved-games/_custom_match.json`, `Save.custom` set); map saves are untouched. Continue
(`FrontAction::ContinueCustom`, main.rs) reads the setup from the save: rules, map and mods are
reapplied, the player's own mods are not used, no mod-choice popup.
With one of the setup's mods gone it doesn't start (2026-12-29): the game's "Mods Missing" text (SaveNeedsMissingModsX,
`ModSetup.missing_body`) lists them by name, with the Content Browser code when known (`ModSetup.about`, only in saves
made since; an older save shows ids). A new one over a saved one asks
through the overwrite popup (`custom_saved`). Tests: saved_games.rs `the_custom_match_has_one_slot...`.

## Save/load against the game's Continue (2026-12-17, recordings save_*, pubsync ce50b23a6 + efc927ee6)

compare_recording replays a `# save_continue` recording to the frame the game's time goes back, makes
our save at the last round end before it (saved_games::snapshot), restores it into a fresh match
(saved_games::restore, plus the save's clocks) and goes on (`RRBTD6_SAVECMP=1` prints the restore).
With `# save_start_round` the round starts as the load opens, as SimRecorder did.

- Fixed: P-SAVELOADDIRECT (towers made at their spot and tiered model, no placement test or
  upgrade purchases: farms placed overlapping by CreateTowerAt and BeastHandler-200 failed to
  restore); P-SAVEROTATION (TowerSaveDataModel.rotation, put back by Tower.SetSaveData @0x180d14270).
- The game's load starts weapons fresh: W lines' last-fire frame becomes int.MinValue and AT's
  field goes 0 -> -1 after Continue; ours (new towers) do the same.
- Results: save_hero_mid matches; save_hero_between differs only by 7 projectile-position frames
  (~0.01). save_basic_exitonly matches. Others diverge later (basic rt 852, farm rt 1427) or
  before the save (abilities rt 282: not save/load).
- Sub-towers, patrol spots and shots were added later (P-SAVESUBS, P-SAVESUBANY, P-SAVEHOVER, P-SAVEPROJ: `../history/sim-fixes-done.md`).
- The first save_* recordings' `# save_loaded` was written before the load (round 2, cash 650);
  SimRecorder 63a13852b waits for the save's health and adds `# save_clock`.
- Modded saves (save_mod_*, _nopkg too: "# save_mods save 1 ... keep 0", "the game never loaded", no
  exception): the save keeps mod stamps (CreateMapSaveData: RunMods.StampsForSave -> mods +0x1a8);
  the load resolves them (RuntimeModService.ResolveRunMods @0x18061b6f0 -> FromStamps @0x180619c90:
  ModRegistry.FindById or a fetched PublishedVersion, else LeaveOut, or a RunBlock ->
  ShowBlockedRun popup). SimRecorder's btd6_mods package is only put in InGameData.modPackage, never
  installed in ModRegistry, so the Continue most likely stops at a blocked-run popup. The game's
  own Continue doesn't refuse modded saves; it needs the mod installed. SimRecorder now writes
  `# save_popup <texts>` on that timeout. Recording a modded continue needs the mod installed
  (ModRegistry) first: not done.
- 2026-12-17 (rerecorded with 63a13852b): P-SAVESUBS (sub-towers saved with their parent id and
  made again under it, model from the parent tier's pets / weapon CreateTower / ability
  CreateTower): save_beast_* now match bloons, positions, weapons and state (path-list order only);
  save_engineer_* throws equal (45 vs 45), first difference rt 1333 projectile ~0.1 off, sentry
  pierce at rt 1396. P-SAVEHOVER (HoverMovement.GetSaveMetaData @0x181055730 / SetSaveMetaData
  @0x1810568d0: hover x/y, rotation, currentSpeed, currentChargeCooldown; not pathIndex):
  save_patrol_* first projectile 0.0004 off (was 53 units). P-SAVESYNCID (syncedObjectId).
- Path-list order (L lines) differs after Continue in save_hero_mid / save_beast_* with all the
  save switches off too (game Blue 228, 203, 181; clone 181 first at rt 406): not save data.
- Bloons in a save: the save is made at RoundEnd, which in Standard waits for the round's bloons
  to be gone (ours too: round_active until none hold the round), so only Apopalypse's
  overlapping rounds put bloons in it. Scenarios save_apop_{many,fortified,camo_regrow}_{between,mid}
  (Hard Apopalypse from rounds 45 / 63 / 76; Glue Gunner 200 for slow, Mortar 002 for burn, Dart
  020); SimRecorder writes `# <tag>_bloon id model dist health behaviors spawnRound` with each
  state snapshot. Our BloonSave has no status effects (glue, burn) yet.
- save_apop_* (16e72e0e9; the exit was blocked by the Apopalypse intro hint): the game saves NO
  bloons (`# save_clock ... bloons 0` with 20 to 323 on screen; none after Continue).
  CreateMapSaveData @0x1807b1170 adds a bloon only when GameModel.subGameType is 4/10/11/12/13
  (boss events: BOSSES.md 11/12) and BloonModel.isSaved. P-SAVENOBLOONS: our snapshot keeps
  bloons only in a boss game (RRBTD6_NO_SAVENOBLOONS: all). Result: fortified/camo_regrow
  between/mid match after Continue (bloons, lists, weapons, state; a projectile 1e-5 off);
  many_* diverge before the save (cash at rt 2184: not save/load). Glue/burn on saved bloons
  matters only for boss games' isSaved bloons: not covered by a recording.
