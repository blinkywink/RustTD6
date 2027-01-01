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
