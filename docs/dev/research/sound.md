# Sound: how BTD6 58.2 plays it, and what ours lacks

From the 58.2 code and the decoded GameModel (44,546 SoundModels), 2026-12-28. Not by ear. Every simulation sound goes through one of two calls
(105 call sites of the first, 87 of the second, all read):

- **AudioLimiterManager.PlaySound** @0x1813812e0 (clip, volume, group, limiter key, limit, frames, delay, type, pitch). A limiter key that has just played
  is shut for `frames` simulation frames (Process @0x1813815a0 counts them, so fast forward doesn't change them): the next can start `frames` + 1 frames later.
- **AudioManagerSim.PlaySound** @0x181381a10: the same without the limiter.

Then AudioFactory (ExecuteTask's MoveNext @0x181897e00, FindFreeSource @0x181882250): a group with `limit` or more sources gives the new sound the one that has
played longest (it is cut off, the new sound is heard); `limit` -1 = no limit; 200 sources in all, a sound that finds none is dropped. Volume = the sound's x the slider of its type:
0 effects, 2 hero voice (its own slider and mute), 3 pets (their own). Delays are real seconds.

## Limits (group | limiter key if another | limit | frames; "-" = no limiter)

| Sound | Group | Limit | Frames |
|---|---|---|---|
| Weapon fires (@0x180f95700) | "ProjectileCreatedSounds" + the model's type | 1; QuickFire, FireBurst, Ice, IceWall 2; Sword 3 (volume 0.5); SuperMonkeyBeacon 4 | 5; QuickFire 3; FireBurst, Ice 10; Sword, SuperMonkeyBeacon 12; IceWall, Sniper 15; PsychicBlast 25; Trance 120 |
| Shot hits, shot runs out | tower's base id + "ProjectileCollisionSounds" | 2 | 5 |
| Shot expires | "ProjectileExpireSounds" | 1 | the model's |
| Shot hits, delayed | "ProjectileDelayedCollisionSounds" | 3 | - (the model's delay) |
| Pickup | "PickupSounds" | 1 | - |
| Pop | PopEffectModel's own (group, limit, frames, frames in fast forward) | | |
| Immune hit | GameData's own | | |
| Bloon damaged | bloon id + "DS", key "BloonDamageSounds" | 1 | 5 |
| Bloon damage over time, MOAB barrage | id + "DoTSounds" | 2 | 5 |
| Boss entrance | bloon id's own | 1 | 5 |
| Armour hit / broken | id + "DS" / "ABS", key "ArmourBreakSounds" | 2 / 1 | the model's / 5 |
| Boss actions, fireball | id + "AS" | 3 | 5 |
| Placed | "TowerGenericPlaceSounds" | 1 | 5 |
| Upgraded | "TowerUpgradeSounds" | -1 | - |
| Sold, expired, attached, end of round | "TowerSellSounds", "TowerExpireSounds", "PlayOnAttachedSound", "TowerEndOfRoundSounds" | 1 | - |
| Ability | "TowerAbilitySounds" | 1 | - |
| Ability, hero's line | "HeroAbilitySound" (Brickell, Adora, DanD, Corvus: "HeroSpeech") | 1 | 15 |
| Hero placed / upgraded | "HeroSpeech", key the hero's / "HeroOverride" | 1 | 20, after 0.15 s / 0.4 s |
| Hero answers another | "HeroReactSpeech" | 1 | 20, after the model's delay |
| Hero selected / again | "HeroSpeech", key "HeroSelect" | 1 | 60 / 140 |
| Leak, MOAB killed | "HeroSpeech", keys "BloonLeakSpeech", "BloonDestroyedOnHeroKillSounds" | 1 | 2400 / its own |
| Corvus's spells | "CorvusSpellSounds", key the spell's | 1 | 100 |
| Powers, Geraldo's items | "PowerupSounds", "HeroSpeech" | 1 | - |
| Nuke count down / launch | "NuclearCountDownSound" / "NuclearLaunchSound" | 1 | 30 / 0 |
| Jungle's Bounty vines, bloon trap | "JunglePop", "BloonTrapSound_" + kind | 1 | 1, 5 |
| Pets | "PetGenericSounds" (type 3) | 1 | - |

## State (P-SOUNDGROUP, 2026-12-28)

Built: renderer/src/game/sounds.rs (groups, limiter keys, frames, fast forward; which line a hero says) and audio.rs (sources: the oldest of a full group is cut,
200 in all). Clips from game_data 186: `sounds.more` / `more_sounds` ("Type.field": NAMED_SOUNDS in build_game_data.py), `voice`, `water`, `react`, `fire_type`, `fire_alt`,
`spawn_sounds`, `end_sound`, the trap's `open_sound` / `close_sound`. With older game data those are silent, as before.

What was wrong before: every sound limited by its clip's name, 3 at once and 3 real frames apart, a full group dropping the new sound; silent: hero lines of
abilities (63 clips) and on selecting, Dark Adora's, heroes answering a He-Man skin, Paragon fanfares, all boss entrances, water placing, Dark Shift, chinook, door gunner, tech bot
link, Emergency Unlock, sword charge and leap, Submerge, Rosalia's jumps and swap, the Wizard Paragon's switch, Sniper Paragon's charge, trap opening and shutting, Geraldo's and
Corvus's shop, Corvus's spell end; pets on the effects slider's limits; swords twice as loud.

Checked against the code, nothing to do: menu clicks (ui_sound.rs), jukebox, map and boss music (audio.rs, jukebox.rs), skins' and trophies' own clips (trophy_cosmetics.rs).

Left:
- Nothing known but the next line. Done 2026-12-28: Benjamin's MOAB lines count his Trojan's kills; the recharge button sounds; heroes answer in co-op (a
  player's hero skin goes with the profile). The five "AttackSnowStorm" clips are the Ice Paragon's Snowstorm shots (`fire_alt`: the exporter read a field that
  doesn't exist until game_data 189, so it had the Ice sound); the Snow Storm ability itself has one sound only.
- Ringleader's barrier (not in our version), Vengeful True Sun God's own (NOT_BUILT.md).

## Coverage by clip, 2026-12-29 (all 2698 clips of the game's catalogue)

Compared by data: each clip name against the game's model, a fresh `game.json` (game_data 186) and our other data and code.
"Present" means our data or code names it and reads the field: not that the moment and loudness are proven. Those need a log
from the real game (below). Note: a `game.json` older than 186 lacks most hero lines; run setup again.

| Clips | Present | Missing |
|---|---|---|
| Named by the game model (towers, abilities, heroes, bloons): 1114 | 1086 | 28 |
| Outside the model (menus, skins, props, bosses, modes): 1584 | 420 | 1164 |

Missing, worst first:

1. (Not a gap: UIStar is the Odyssey screen's; UISuccess, UITextTick, UIHeroUnlock are in no screen field.)
2. Boss fights: ShieldDamaged/Destroyed (named only by diamondback.rs), BossBloonariusEmerge, BossLychEtherealize,
   BossBlastapopoulosSwitch, BossPhayzeSwitch, BossDreadBloonSceneSwap.
3. Some games: HitImmuneGolden, IceBreak/IceCrack, MapFreeze, map props (RemovableShipDepart/Dock, WoodPlanks, SwirlingSword,
   UIPropKiwiFoot, UIPropMagicImpact).
4. Hero skins (built 2026-12-29): SkinData.SwapAudioContainer (export_skin_audio.py, audio/skin_swaps.json: 33 skins, 1236 swaps, 1023
   clips, all already exported) replaces the clips of the skinned hero's own model; a clip it doesn't name keeps the default
   (CosmeticHelper.ApplyTowerSkinToTowerModel @0x18139e270). Not proven by ear or against a real-game sound log.
5. Unaccounted, 28 model clips whose behaviour nothing references (check the owner in the real game): Snow Storm (5), Magnum and
   WaterJet shots (10), Sheriff (2), VineRupture (4), power sounds (5), Ringleader (2, not in our version), EmergencyUnlock (1).
6. Not in 1.0: Legends, Contested Territory tiles, quests, Christmas.

To prove moment and loudness, the recorder has to log, per call, with the simulation frame: AudioManagerSim.PlaySound
(58.2 @0x181381a10) and AudioLimiterManager.PlaySound (@0x1813812e0): clip name, volume, group, limiter key, limit, frames,
delay, type, pitch; and for menus the UI's SoundManager call with the clip name and the button or screen.

## Comparing with the real game

Scenarios: `tools/mod/scenarios/sound/` (basics with upgrades and sells, MOAB deaths, Quincy, Gwendolin, ability towers with
Adora, a Lych fight, Cornfield props, defeat, win). Ours: `RRBTD6_SOUND_LOG=<file>` on a replay (every `start_sound` call and
UI click). Theirs: the recorder's log in the same columns. `python -I tools/mod/sound_compare.py theirs ours`.
Columns: `sim  frame  clip  volume  limit  limiter-frames  delay  slider  heard` or `ui  0  clip  volume  button`.

## Open, 2026-12-29

- Boss phase and shield clips: no owner found. Not in the model or the UI fields; a byte scan of the boss bundles
  (`Assets/BossBloons`, `BossBloonEffects`) only met the four switch / emerge names in the asset catalogue. The recorder
  log of `sound_boss*` should give their moments.
- The 28 model clips nothing names, and map removable prop sounds: not looked at yet.
- Hero skins: non-hero towers' clips that a skin also swaps stay default at the place and fire sites only; other sites
  were not checked for that.

## Props, leftovers and music, 2026-12-29

- The "28 unaccounted" clips: 5 are Power sounds and do play (powers.json). VineRupture (4) and EmergencyUnlock sit on relic
  mod models (not in 1.0), Ringleader (2) isn't in the version, and Magnum / WaterJet (10), Sheriff (2), SnowStorm (5) are on
  behaviours no model holds. Nothing to add unless a recorder log hears one.
- Map sounds: sales, taps, click sequences and PlaySoundUnityAction were there; added Ship Capture's dock / planks /
  depart / break (UpdateShips @0x180f8f160) and Glacial Trail's freeze (FreezeTower @0x181259ec0). The pick among a ship's
  three clips and each group's limit are assumed (random, one). The rotating areas' start loop and stop clip
  (RotateAreaAction.Process @0x180f8d720, AudioFactory.PlaySoundFromUnity) play since 2026-12-29: `AudioEngine::set_loops`
  (map_mechanics step 39, audio step 16). The loop holds while the match steps; not yet compared by ear or log, and no stop clip has been seen in an export.
- Music: the factory's changes (jukebox, a map's switch, a boss coming and going) are built as the code has them; in the
  dumps only the boss handlers and PlayMusicUnityAction change tracks, none at victory or defeat. Not checked by ear.

## Real logs against ours, and animation sounds (2027-01-01)

- The 14 `sound_*` recordings hold the real game's calls (`SND` lines). Replayed with `RRBTD6_SOUND_LOG` and laid beside them, every
  sim sound of the towers, shots, pops, upgrades, sales and boss actions matches call for call. The recorder's frame count runs a few
  behind ours; it ran at fast speed (FF limiter frames); the recording account wears water balloon pops (PopEffectSplash, which also
  replace Ceramic and MOAB pops) and hero skins, which a replay doesn't. Blanket differences from those are not faults.
- Fixed from them: Blastapopoulos' fireball throw (FireballAction's actionIds), impacts (FireballTower @0x18130f870) and overheat
  (PerformHeatActions @0x181373550); armour sounds' groups and limit 2; a limiter key per boss action.
- Sounds no model field holds: animation events (`AnimationAudio` / `PlayInteractableAudio` on AnimationClips, each clip named by an
  `AnimationEventAudio` asset with its group, limit 1). Built by clip name: boss attacks (boss_look.rs), map animations
  (game/sounds.rs), the boss screen's difficulty switch (boss_world.rs), the title screen's opening (startup.rs). Left: chest, gift and
  unlock screens (we have none of those unlocks), Alchemist's possum pet, map ambient critters (kiwi, snom, pickaxes), the entry
  animations of tower unlocks.
- The table of all clips: `tools/assets/sound_coverage.py` (its doc says how). Open: Alchemist potion's expire sound is limited 30
  frames in the game, our data says 0; whether the map and boss-screen animation sounds run shorter under fast forward.

## Proof by our own log (2027-01-01, second round)

- Delayed clips wait on scaled game time: TimeManager.Update (@0x180d07760) sets Time.timeScale to 3 in fast forward and 0
  paused; AudioFactory counts its delayed tasks by Time.timeSinceLevelLoad (@0x1818839f0 into @0x1818835e0).
- CreateSoundOnProjectileExpire (@0x180fd4570): limiter frames = the model's `limiter`, 30 when 0.
- Groups held against the data and the real logs: `tools/assets/sound_groups.py`. Replaying every recording plus the test
  `every_tower_says_its_lines` plays 913 of 1128 data clips; where a real log names the same clip and group, volume and group
  limit agree.
- Not drawn, so silent: tap animations of the kiwi (Bloody Puddles), Snom (Dark Dungeons), froggo (Carved).

## Small gaps (2027-01-01)

- Map clips' own events (kiwi's feet, Snom up / down, Carved's frog, which dives by itself): motion.json clips' "sounds"
  (export_map_motion.py `sounds_of`), map_motion.rs `take_sounds`. The five map-event animations stay in game/sounds.rs.
- Dreadbloon / Phayze / Bloonarius dash-out clips: their Animators enter them on the trigger "Exit" alone. The only code
  that sets it in a match is `BossRushBehavior.OnLivesLost` (58.2 @0x18131efb0), and Boss Rush isn't built, so silence is
  right. Proven by the ignored test `the_exit_trigger_sounds_the_dash_out` on the exported rigs.

## The 215 clips no test had played (2027-01-01, third round)

All callers of the two PlaySound functions (182 in 58.2) read and laid beside ours. Found and fixed:
- AudioLimiterManager.OnRoundStart (@0x1813812a0) opens every limiter key at a round's start; ours kept them shut, so a hero's leak and MOAB
  lines (2400 and 7200 frames) were missing in later rounds. Not in gameType 10 (Boss Rush).
- CreateSoundOnBloonDestroyed.PlayBloonDegradeSound (@0x181040ed0): 7200 + Next(0, 600) frames, a second unsynced draw after the line's.
- ComancheDefence.PlaySound (@0x181038fa0, group "ComancheSummonSounds"): was silent. Each of the three comings (@0x181039080), not the
  x-x-5's immediate helis. Needs game_data 224.
- TechBotLink.CanUseAbility (@0x181194ca0) plays activateSound ("TechBotClickedSounds"): at the Link button and again as it is used.
- EmergencyUnlock.Activate (@0x181162710): switched off it plays disableSound, which is empty; ours played the "on" sound.
- CreateSoundOnSelected.Process (@0x181042900): after the second annoyed line the count starts over. Geraldo, Brickell, Adora, Rosalia and
  Corvus have no limiter on selecting.
- CreateSoundOnBloonEnterTrack: each hero counts by itself (several heroes in co-op).
- SniperParagonAbilityWeaponBehavior.OnDestroy (@0x180fb7090) ends the 16 s charge sound as the tower is sold.
- A weapon that fires without a target was silent: CreateSoundOnProjectileCreated.ProjectilesCreated (@0x180f95c20) asks for none. Psi's Psychic
  Blast pulse, the Sword of Power, the Comanche's Support Drop crates, the Super Monkey Beacon's later storms.
- WallOfTrees.EmitCash (@0x18101d160) ends in Projectile.Expire: a full wall plays its expire sound and effect (InactivatedWallOfTrees,
  TreeWallExhaust); ours ended it as a spent shot, without either.
- BeastHandlerLeash.OnUpgraded (@0x181025970) calls Tower.OnUpgrade on the beast of the path bought: its new tier's own sound beside the
  handler's. Not at a path's first tier: the beast is made after.
- UnityToSimulation.SpawnBloons (@0x1807e6690) goes through Spawner.AddEmissions: a bloon from the sandbox's menu enters the track like a
  round's, so the heroes warn of it (and Pre-emptive Strikes fire).

Nothing else in 58.2 changes pitch but GiveCashOnBloonHit (Dosh Bloon), which isn't in this version; no crit has a sound (critSound is null), nor
have Blood Sacrifice, PlaceProjectileAt and SetInvulnerableAction. Music: UpdateMusicFactory (@0x180520dd0) has no other change than the
boss's coming and going; nothing at victory or defeat.

Never played by BTD6 here: HitGolden, PopGolden, SpawnGolden (no Golden Bloons in this version); PlacePatMaxLvl (only Pat's level 20 model has
it for its placing, and heroes are placed at level 1); PlaceMonkeyMud (the same with the 0-0-2 Portable Lake Pro, placed as 0-0-0);
PlaceBeastHandlerDinoSmall02 and SelectBeastHandlerFishMedium01 (the upgrade sound of a path's first beast, which isn't out yet).
Tests: `the_rarer_sounds_are_heard` (ignored, by hand) asks for every clip whose list had none played: 1106 of 1128 played now, 12 never by BTD6 (above), the last 10 are variants drawn
at random from lists that do play.
