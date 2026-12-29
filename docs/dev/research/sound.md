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
- Heroes' MOAB lines count only the hero's own kills; BTD6 also Benjamin's Trojan's.
- Snow Storm's alternatives (a random one per cast); Monkey Money recharge (Totem); co-op: a hero doesn't answer (nobody's skin is known in the simulation).
- Ringleader's barrier (not in our version), Vengeful True Sun God's own (NOT_BUILT.md).
