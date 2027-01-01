# Gap hunt (2026-12-30, on 7cffb63b0): what a player would notice before we do

How it was done: the 58.2 data and code against ours, value by value. **What "not yet compared with a real picture" means in the rows below: proven from the game's code, but no recording of the real game shows it.**
**"Works" here means the value was followed in our code from the click to its
use.** Nothing in table 1 was pressed in a running match for this list; where a test or a recording covers it, that is named.
Size: BIG = most players of that thing notice, MID = noticed when looked for, SMALL = detail.

## The count: what a player would notice (2026-12-30)

30 gaps found that a player can see, hear or play into, each proven from 58.2's data or code. 28 are fixed in this branch or stack/after, 2 are not:

| Size | Fixed | Not yet | Which are not |
|---|---|---|---|
| BIG | 5 (MOAB Barrage; Overall Stats, 460da8d98; hero skins in a match started from the menus; 26 buff icons, 06669f076; **a boss event's own boss health and speed**) | 2 | 23 co-op emotes, the emote list with a Trophy item on (menus-coop) |
| MID | 14 (Rosalia's Grenade; markers and link lines, af83f5da4; boss health in co-op; Silas's shots; the sold Alchemist's brews; towers a challenge keeps from their Paragon; a Bombardment ends at Mortar 0-5-0; Power hotkeys; a challenge's or event's own seed; its "no Double Cash" and "no Fast Track"; Ancestral Might with Echo, c1fcd3b65; the Pet Rabbits' merge, step 216; Beacon 0-0-3 and Mortar 0-5-0's +1 to BADs, step 215) | 0 | |
| SMALL | 9 (challenges without a tower limit stopped at 99; Power skins' sounds; BAD Pinata; Mermonkey's circles; Pat Fusty on water; a potion in the air as its target is sold; low-connection icon; dark Adora's portrait, 490df31c3; the full Bloon Trap's look; Trophy projectile skins' cluster bomb, coffin traps and hooks) | 0 | - |

Not in the count: 13 animation and height types nobody has checked against ours. The Great White's and the eagle's missing effects are counted in visual-parity.md. Section 3 is what could still hide more: 324 tower looks, 82 maps and
every ability below tier 5 have no real picture to compare. Looked at and no gap: the Chinook's crates at the map's edge, `Stonks`' sound.

## 1. Choices: do they do anything?

### Gaps

| Thing | State | Proof | Size | Who |
|---|---|---|---|---|
| Hero skins in a match | fixed, be373f791 | a match started from the menus never called `set_hero_skin` (only a restart did) | BIG | hero-skins |
| Profile, Overall Stats: 29 of 34 rows, and the top heroes and towers | were always 0 and empty; fixed by proof-hunt, 460da8d98 | `local_profile.rs` fills `stats` with gamesPlayed and gamesLost alone; `account_preview.rs` OVERALL_STATS asks for the rest; `TowerCounts` (game.rs) already counts most of them per tower | BIG | given to the manager |
| Co-op emotes that aren't Trophy items: 23 (GG, Hi, Thanks, Thumbs Up / Down, Ready, Sorry, MOAB, Camo, Lead, the hero's face...) | missing | 75 EmotesUI prefabs in the game, 52 belong to Trophy items; `export_trophy_changes.py` `export_emotes` walks only those | BIG in co-op | menus-coop |
| The emote list with any Trophy item on | half | `coop_hud.rs` filters by the enabled items of every kind: a pet on and no emote on empties the list | BIG in co-op | menus-coop, with the row above |
| Picking a tower for an ability (Blood Sacrifice, Tech Bot link, Redeploy, Door Gunner, Banana Farmer Pro) | fixed, af83f5da4 (no real picture: the pictures of an ability being aimed need a mouse in the real game) | `game.rs` `ability_marker` reads `overclock` alone; each model has its `selectionObjectPath`; two marker prefabs never exported | MID | setup |
| Link line from a Tech Bot / Banana Farmer Pro to its tower | fixed, af83f5da4 (same: no real picture) | `TechBotLineMarker` is exported, nothing names it | MID | setup |
| Hotkeys for the 14 Powers, and the 5 Pro Powers' rows | fixed here, 2026-12-30 | `HotkeysData.Default` @0x180decaf0: Shift + 1 to 0, -, =, [ and ] in the game's order; the Pro ones have no key until given one. A key presses the Power's button, the menu open or not (`InGame.CheckShortcutKeys` @0x180dcad80, `PowerButton.ButtonActivated` @0x180e51740): the tick, then the Power in the hand if its button could be used. Send Next Round stays out (races) | MID | this branch |
| **What NK's challenge and event data says and we skipped**: its `seed` (every player of a challenge or boss event gets the same rolls and freeplay rounds) | fixed here | LoadGame @0x180841fd0 +0x4b28: with a DailyChallengeModel, `GameModel.randomSeed` is its `seed`; ours took a new one each match, co-op rooms too | MID | this branch |
| ... `disableDoubleCash` (29 of 72 saved challenges) and `disableFastTrack` (5 of the saved events' and dailies' models) | fixed here | IsDoubleCashAllowed @0x180e0a220, IsFastTrackAllowed @0x180e0a2c0; the rules were in our game, nothing filled them from the data | MID | this branch |
| ... "no limit" of towers and Paragons, 9999 and 10 in Open Data, were read as 99 and 10 | fixed here | the co-op daily 740 has -1 and -1 in the game's own data | SMALL | this branch |
| Corvus: Aggression's Spirit look, Ancestral Might's with Echo | fixed, c1f3df07d and c1fcd3b65 | `swap` in game.json, read by nothing in the renderer; both models never exported | MID | hero-skins |
| **A boss event's own boss health and speed** (`healthMultipliers.boss`, `bossSpeedMultiplier`) | fixed here, P-BOSSEVENTMODS | ApplyDCToGameModel b__81_4 @0x18140a9b0, b__81_6 @0x18140abc0. The live Diamondback event (2026-12) has x1.25 health on Normal, x0.35 health and x0.5 speed on Elite: ours gave the Elite boss nearly 3 times its health at twice its speed | BIG | this branch |
| Boss health in co-op (x by players) | fixed here, P-BOSSCOOP | LoadGame @0x180841fd0: health, armour, and with the event's own the Dreadbloon's rocks. x1 / 1.2 / 1.4 / 1.6, from NK's live event settings (`local_extracted/online/events.json`, `coopHealthMultipliers`), fixed in game/boss_health.rs | MID in co-op | this branch |
| Power skins' own sounds: 16 on 13 skins | fixed here | `power_skins_of` never read `audioSwaps` | SMALL | this branch |
| BAD Pinata: its own pop and sounds | fixed here | only `applyGlobal` pop effects were used; `ApplyCosmeticsToBloonModels` @0x18139c760 looks the bloon up first | SMALL | this branch |
| Dark Sun God Adora's panel portrait | the plain one | fixed by 490df31c3 (`dark_portrait`) | SMALL | done |
| Trophy projectile skins, parts of them | those parts keep the plain look | of the 15 swaps without an exported replacement, 10 replace a prefab no 58.2 tower model names (ReallyBigFrag and ClusterBombMid (Fireworks and Pumpkin), the Druid's GreenAvatarOfWratBolt, Wind and PurpleAvatarOfWrathBolt, FoamSplash, UnpoppedArmyZomg, UnpoppedPhoenixMoab) and never show. The other 5: FireworkClusterBomb (projectile, named by the catalog since tower_models 11 / frontend 25), the two coffin traps and the Flavoured hooks (models/extra, exported by anim_states' `--after-pending` pass, d2f8cc455). Export proof (2026-12-30, that pass run on the game's files into a scratch folder): all 12 models came out, the cluster bomb, both coffins and both hooks among them; none of the skins has been compared by picture | SMALL | gaps |
| A full Bloon Trap | kept the closed trap's look, with or without a skin | `Game::full_trap_display` existed but nothing drew it; P-TRAPFULLLOOK draws models/extra BloonTrapTrapFull / XXLBloonTrapFull and a skin's coffin. Seen in our game 2026-12-30 (replay of rerec_engineer/engineer_004, 0-0-4: the closed box with the green light); no real picture of a full trap is recorded; 0-0-5 never filled in 9,000 frames (same code), and the start and heading of its clip are assumed | SMALL | done || Stonks (Thrive skin): its sound | no gap | the swap's `original` and `swapToo` are the same clip (guid 7a7abcfb...): BTD6 plays Thrive's own sound too | - | - |
| Low-connection icon in co-op | fixed here; not yet compared with a real picture | UiCoopManager.PostInitialised 58.2 @0x180daab70 puts `HostConnectionIndicator` in the round panel; shown when a round trip takes over 2 s (ConnectionConfig .ctor @0x1816ae610; INFERRED: that BTD6 keeps this default) until 5 s after the last (ShowNetworkWarningForSelfAsync @0x180da8f00) | SMALL | this branch |
| Imported challenges: `restrictParagon` | fixed here, P-RESTRICTPARAGON | of 72 real challenges (the top of our index by plays, upvotes and date, 2026-12-30) 14 set it, 7 of them on a tower that could become a Paragon otherwise. TowerInventory.IsParagonLocked @0x1812ea4b0; that restrictParagon sets its limit to 0 is INFERRED | MID | this branch |
| Imported challenges: `allFortified`, `cashModifiers`, `revives`, `coopDivisionType` | not read, no gap seen | none of the same 72 sets one; `coopDivisionType` is on co-op daily challenges only | - | - |

### Followed to its use

| Choice | Result | Kept over restart / Continue / co-op |
|---|---|---|
| Trophy Store: bloon looks, decals, global pops, tower and hero props, pets, tower effects and sounds, Power looks and icons | works, but for the rows above | profile / read again at load / each player's own towers and pets; the co-op split of bloon looks and settings is with polish |
| Music, jukebox (playlist, shuffle, loop) | works; 18 Trophy tracks are there | settings / - / - |
| Avatars, banners, own pictures | drawn in menus and lobby | profile / - / sent |
| Named monkeys | works (`named_monkeys.rs`) | profile / by its key / own towers only |
| Insta Monkeys | works (unit tests in `local_profile.rs`, `saved_games.rs`) | profile / yes / yes |
| Advanced, Accessibility, Extra settings | every setting is read somewhere; stereo width does nothing on a mono output, as in BTD6 | settings / live / own |
| The 72 hotkey rows we have | all used (Copy is hidden: map editor) | settings |
| Every field of a DailyChallengeModel (challenges, dailies, boss events; 72 saved challenges, 68 models in `online/events.json`), 2026-12-30 | read, but for these: `allFortified` (now read; no saved data sets it). Nothing in the saved data sets, and ours has not: `startRules.revives`, `cashModifiers`, `simulationBehaviorsMod`, `temporaryUnlocked*`, `disableHeroBoosting`, `overriddenPlayerCosmetics`, `maxPowers`. No effect on a match: `powers` (ValidatePowerSet @0x1813e1ac0 puts a Power at 0 back to no limit), `rewards`, `noInstaReward`, `displayIncluded*`, `disableTowerXp`, names, ids, play counts. Only for what we don't have: `numberOfPlayers` and `coopDivisionType` (the co-op daily), a boss event's `penaltyGraceTime`, `penaltyRoundMultiplier` and scoring types (its ranked leaderboard) | gap-hunt |
| Custom Match and Challenge rules | every field is used at the match's start | presets / saved with the game / host's |
| Monkey Knowledge | works through the changed model; 41 knowledge recordings touch all 145 | profile / the save keeps its own / host's |
| Targeting, special buttons, banks, Paragon modes | `controls-and-mechanics.md` (2026-12-28) went through them one by one | see there and `saved-games.md` |
| Map editor | not in ours (DEVIATIONS) | - |
| Main settings page: volumes, mute icons, jukebox tick, language, the buttons | works | settings |
| Double Cash, Fast Track, rules, boss, Knowledge, mods, sandbox | set again by a restart and a load; co-op takes each from the room (`main.rs`, the load worker and `MenuAction::Restart`) | yes |

### Newest content in our hard-written lists

Towers, heroes, Paragons and bosses compared with the data, 2026-12-30. No list the shipped game uses lacks one. Test tools did: `random_play.rs`
(DanDMonke, Diamondback, "Churchill"), `coop_play.rs` PARAGONS (4 of 14), `mk_subset_scenarios.py` (Bloonscrapper, Skywarden): fixed.
`coop_soak.rs` `every_tower_and_hero_can_come_up` now fails when a list falls behind. Left as samples: `gen_scenarios.py`, `make_gap_scenarios.py` (no Mermonkey).

## Buff icons against real pictures (2026-12-30)

36 of the 40 recorded pictures compared with ours (a Mac picture cut to 16:9; `buff_icon_pictures.py`). Every icon that shows in a real picture shows in ours,
same size and the same place over its tower (within the 1 to 3 px the screen fit allows). One fault, fixed: our numbers (x4, 1) had no dark outline (9c7225199).
Not proven, each with its reason:

- `buff_icons_shots` and `buff_icons_adora`, recorded again and compared the same evening (7 pictures): Overcharge x10, Blood Sacrifice and the Boomerang Paragon's icon match in place and size; the Dart Monkey beside Adora has none in either. The Sniper ammo icon shows in neither game at that moment (step 120, ability at 60), so the icon itself is still in no real picture; nor is Gwendolin's.
- Found in the same pictures and fixed: at Blood Sacrifice Adora didn't play her clip (nor did the user of Overclock, Take Aim or a Tech Bot's Link: Ability.Activate @0x1811248c0; those three from the code alone, no picture), her buff's glow (BloodSacrificeBuff) and the placement effect where the sacrificed tower stood were missing. "+XP" had a black outline (fixed 2026-12-31: every effect's text has the outline and shadow colour of its own material, `text_outline` in particles.rs: "Level Up!" brown, "Max Level!" and "+XP" white, lives green, cash / crit / drains red).
- The Mac's shared effect files (19 to 25 December) lack the text's rise and the YellowSolarSpark trail: pictures made with them show faults ours doesn't have.
- Creepy Idol, Genie Bottle, Paragon Power Totem: the recorder's `select` opens Geraldo instead of the tower, so the real pictures don't show them.
- Come On Everybody (2 icons): missing from our picture because the Mac's Knowledge data file is older than step 217; matched by proof-hunt with a rebuilt one.
- Paragon of Power: the recorded Knowledge set lacks it (Support bit 21). Vigilante (no life leaked), Naval Tactics, Heat It Up: in no real picture.

## 2. In the game's data, never shown

`python -I tools/assets/audit_unhandled.py [--data <local_extracted>]` walks every tower, hero, bloon, Power, Geraldo item, buff and knowledge of the
decoded model and prints each behaviour type our source never mentions, and each prefab, effect, picture or sound never exported or named nowhere.
Reviewed ones, with the reason, are in `tools/assets/audit_unhandled.json`; `tools/tests/test_audit_unhandled.py` fails on a new one. It knows names
only: "mentioned" isn't "right". Not covered: what a map moves by script (NOT_BUILT.md has the counts).

Run 2026-12-30 on the PC's data: 181 names nothing of ours handles; 147 are explained, 34 are open (13 + 10 + 8 + 3 below):

| Open | Names |
|---|---|
| an animation or height we don't play (visual only by its name, not decompiled) | 13 |
| no note of ours says what it does or that ours does it | 10 |
| listed in visual-parity.md as still missing | 8 |
| the Corvus Spirit's look in Ancestral Might with Echo, given to hero-skins 2026-12-30 | 1 |
| exported, but no code or table of ours names it; not looked into | 1 |
| Piercing Wind's companion type (DamageUpPerAbilityActivateModifierModel), not decompiled; its damage is in (step 215) | 1 |

**New, and real:**

| Thing | State | Proof | Size | Who |
|---|---|---|---|---|
| Super Monkey Beacon 0-0-3, Piercing Wind: "damage increases permanently every time it is used" | missing | DamageUpPerAbilityActivateModel (0.25 per use, up to 150) is in neither our data nor our code; its class is decompiled since (DamageUpPerAbilityActivate). The recording pro_beacon_path2 matches all the same, so it doesn't show it | MID | given to the manager |
| Silas's shots: AttackIce01 to 05, one at random as a shot sets off | FIXED 2026-12-30 (P-SILASSOUND); the clips are in the data already | SilasTrackTarget.Process 58.2 @0x181003150: once a shot, on the first step after its wait; group SilasAutoAttackSounds, 5 at once, 2 frames apart | MID | gap-hunt |
| Mortar 0-5-0 (Pop and Awe): every other Mortar at 0-4-0 or better, anywhere, does +1 to a BAD (`PopAndAweSupport`: DamageModifierSupportModel, Bad +1, not on itself) | FIXED, step 215 (DamageModifierSupportModel) | the type is in neither our exporter nor our code; bad/mortar_050_bad has one Mortar, so it can't show it | MID | given to the manager |
| Geraldo's four Pet Rabbits: they hop together with an effect (BunnyTransform) and the Wererabbit appears at the rabbit they went to | FIXED, step 216 and P-RABBITHOP | PetRabbitMerge.CheckToStartMerge 58.2 @0x1810a6fe0, Process @0x1810a78e0 | MID | given to the manager |
| Churchill's MOAB Barrage: 16 missiles fall on each target, each with an explosion and one of five sounds | FIXED 2026-12-30 (P-BARRAGEFX, game_data 212); not yet compared with a real picture | MoabBarrageBloonBehavior.CheckMissileTick 58.2 @0x181357e50, CheckExplosionTick @0x181357ac0 | BIG | gap-hunt |
| Rosalia with her Grenade picked (the weapon button): she holds it, in the air and under Flight Boost | FIXED 2026-12-30 (P-ROSAGRENADE, game_data 214, extended_towers 21, particles 47): she kept the Laser's look; not yet compared with a real picture | RosaliaMovement.UpdatePrefabDisplay 58.2 @0x1810b7e00 | MID | gap-hunt |
| Buff icons in the tower panel: 26 of the game's 87 (without the Legends' Sheriff) can never appear. Ninja 0-3-0 (Shinobi Tactics, with its count), Buccaneer 5-0-0, Sub 5-0-0, Mermonkey 0-0-1, Wizard 0-0-5, Farm 5-0-0, 0-0-4 and Monkey Bank, Gwendolin, Benjamin's Biohack, Obyn, Rosalia, DanD, Brickell, Adora's Blood Sacrifice, Sniper ammo, Creepy Idol, Genie Bottle, Paragon Totem, Portable Lake Pro (5), Regrow Bananas | missing | `build_game_data.py` keeps `buffIconName` only where the model has `showBuffIcon`; TowerBehaviorBuffModel, the base of 11 of them, has no such field and always gives its icon (SupportShinobiTactics.CreateMutator 58.2 @0x1810ce610 calls GetBuffIndicatorModel); no name of the 26 is in game.json, game_mk_all.json or our code | BIG (seen on every panel of such a tower) | given to the manager |
| Alchemist 5-0-0 sold: its Permanent Brew and Acidic Mixture come off every tower they are on | FIXED 2026-12-30 (P-BREWSOLD) | RemovePermaBrew.OnSold 58.2 @0x1810b29c0; AddBerserkerBrewToProjectile.Exhausted @0x180fa81e0 fills its list | MID | gap-hunt |
| Mermonkey 0-0-4 and 0-0-5 selected or pressed on: its Trance Totem's own range circle, and the totem's white outline | FIXED 2026-12-30; not yet compared with a real picture | DrawSubtowerRangeCircle.OnSelectionChanged 58.2 @0x181048f50 (the outline), GetAdditionalDisplayMeshes' MoveNext @0x18104e630 (the circle) | SMALL | gap-hunt |
| Pat Fusty placed on water: drawn 5 lower | FIXED 2026-12-30; not yet compared with a real picture | PlacementAreaTypeHeightSetting.OnPlace 58.2 @0x1810dc370 | SMALL | gap-hunt |
| An Acidic Mixture Dip or Brew in the air as its tower is sold is gone | FIXED 2026-12-30 (P-DIPLOST) | DestroyIfTargetLost.Process 58.2 @0x180fddbb0 | SMALL | gap-hunt |
| Mortar 0-4-0 to 0-5-0 ends a running Bombardment | FIXED 2026-12-30 (P-TURBOUPGRADE) | RemoveMutatorOnUpgrade.OnUpgraded 58.2 @0x1810b2260 | MID | gap-hunt |

**Sounds, the whole list:** of the 1,123 clips the models name, 25 are nowhere in the PC's data: 5 of the Ice Paragon's Snowstorm (in the exporter since, not in that data), and the rest are the Sheriff's, the Ringleader's (Legends) and three Powers' (they are in powers.json).

"Open: no note of ours" is a list to read, not a list of faults: none of them was compared with a recording for this.

## 3. Never compared by pixels

Counted 2026-12-30 from the seeded captures in the visuals session's folder (a `.rec` beside its pictures); "by eye" from `ui-parity.md` and the unseeded
`vis_*` captures. A capture there means the comparison was possible and tables were made, not that it matched: the scores are in `visual-parity.md`.

| Group | Seeded, by pixels | Less (by eye, or captured without the seed) | Nothing | Scenes |
|---|---|---|---|---|
| Towers, tiers on one path (27 x 16) | tier 0: 27, tier 5: 81 | - | **tiers 1 to 4: 324**, but for 4 (Bomb and Dart 003, Dartling 003 and 004) | `gap_2_tier_*` |
| Towers, crosspaths | Desperado 013 | 4 each captured without the seed (024, 203, 302, 420) | the rest | - |
| Heroes, looks by level (1, 3, 7, 10, 20) | level 20: 18 of 18 | levels 1 and 10 captured without the seed | **levels 3 and 7** | `gap_3_hero_*` |
| Hero skins | none | - | all | with hero-skins |
| Abilities | the middle path's 27 tier 5s, Bomb, Sniper and Super 005; heroes 17 of 18 (not Geraldo) | - | **every ability below tier 5** | - |
| Paragons, ability | 12 of 14 (not Dart, not Ninja) | - | 2 | - |
| Paragons, own attack | Ace, Dart (attack buffs) | - | **12** | `gap_3_paragon_*` |
| Bloons | only those in the tower and battle scenes | - | **no scene of each kind** (camo, regrow, fortified) | `gap_1_bloons_*` |
| Bosses | 7 of 7, normal and Elite; deaths 5 of 7 (not Dreadbloon, Diamondback) | - | tiers 2 to 5 of the first six | - |
| Maps (91) | 9: Monkey Meadow, Adora's Temple, Cracked, Cubism, Hedge, In The Loop, Logs, Resort, Tinkerton | - | **the other 82** | `gap_1_map_*` |
| Powers, Insta Monkeys | none | - | all; not recorded on purpose (they'd be spent) | - |
| Geraldo's items | one scene | - | most of the 16 singly | - |
| Trophy Store looks | none yet | - | all; 42 `trophy_*` scenes wait in the queue | visuals' plan |
| Menus (32 screens in `ui-parity.md`) | none | 21 | 11: main menu, map select, Insta Monkeys, Trophy Store, Achievements, Events, boss event (captured, never compared); round-end cash, co-op victory, co-op lobby, challenge screens (no picture) | - |

254 scenes (87 first, 81 second, 86 third; about 41 minutes of game time at speed 1) were put into the manager's queue on 2026-12-30; none is recorded yet. They come from `python tools/rec/gen_gap_scenes.py <out>`; the number is the order they are worth recording in.
