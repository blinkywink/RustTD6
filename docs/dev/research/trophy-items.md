# Trophy Store: every item of 58.2

From `game/trophy_changes.json` (449 items). "Shown" is read from our code. The Result columns come from BTD6's own pictures of the scenes
`trophy_1_looks_01..23`, `trophy_1_blimps_01..02`, `trophy_2_blimps_03..10` and `trophy_2_skins_1..5` (2026-12-30) beside ours, by eye.
BTD6 refused every hero but Etienne in those games (`cannot place`), so what hangs on a hero has no real picture yet: nine scenes that place them at the start
of the match are written by `tools/mod/gen_trophy_scenarios.py <out> heroes`. The four Powers games weren't recorded.

| Kind | Items | Seen in | Do we show it | Compared with BTD6 |
|---|---|---|---|---|
| Blimp looks | 31 | a match | yes, by the item's models (`apply_bloon_skins`) | 31 same (Old Timey after a fix) |
| Bloon decals | 23 | a match | yes (`bloon_decals`) | 23 same (the blimps' hats had a red tint and an outline over the blimp: fixed) |
| Pop effects | 11 | a match | yes, with their sounds (`global_pop_fx`, `apply_pop_sounds`) | 11 same |
| Tower props | 12 | a match | yes (`tower_props`) | 12 same |
| Pets | 47 | a match | yes (a flying one's height is in its model: PETS.md) | 26 same (the Possum after a fix), 21 heroes' not proven |
| Tower and hero effects, projectiles | 41 | a match | yes (`tower_effect_swaps`, `tower_skin_models`, `hero_animation_models`) | 26 without a fault in their scenes, 15 heroes' not proven (Adora's Sunbeam was a black square: fixed from its shader and size curves) |
| Power skins | 19 | a match | yes (`power_skins`) | not proven by a real picture |
| Avatars | 131 | menus | yes, a flat picture | no |
| Banners | 69 | menus | yes, a flat picture | no |
| Co-op emotes | 46 | co-op | yes, canvas and full-screen ones | no |
| Music | 18 | sound only | yes | no |
| Named Monkeys | 1 | menus | yes (NAMED_MONKEYS.md) | no |

## How BTD6 can show an item the player doesn't own

In memory only, at the place `no_trophy` already uses. A match asks once, while loading, for the player's looks (`Btd6Player.GetPlayerCosmetics` ->
`CosmeticHelper.GetPlayerCosmetics` @0x1813a23d0), and that ends in `CosmeticHelper.InternalGatherCosmetics(info, enabled item ids)`. The ids are
plain texts; the looks behind them come from the game's own data. A prefix there can hand over a list of our ids in place of the player's, and a
hero's skin in `info.towerCosmetics[hero].fullSkin`. Nothing is bought, claimed or equipped; the profile isn't touched, and the recorder's profile lock
blocks every save of the run besides. InternalGatherCosmetics (@0x1813a2d10) asks
nothing about ownership: each id goes through `TrophyStoreItems.GetStoreItem` (the game's own list) and on to AddTowerAssetChange, AddPet,
AddBloonAssetChange, AddBloonDecal, AddBloonPopFX, AddPowerAssetChange or AddProp. SimRecorder does this since 2026-12-30: scenario fields `trophy` (item ids) and `skins` (hero -> skin), refused without the profile lock; built, not run yet. The `.rec` says what came out
(`# trophy ...`), so an item that didn't show can't pass for "same". Avatars, banners, emotes, music and Named Monkeys don't go through it.

One game holds one decal, one pop effect and one look per blimp, tower and Power. `tools/mod/gen_trophy_scenarios.py` writes 42 games: 23 with a decal each and the
pets, props and effects spread over them, 10 for the blimp looks, 4 for the Powers' skins alone (they use the Powers in the match, so they can be left out), 5 for the
34 hero skins.

## Blimp looks (31)

| Item | Id | For | Result |
|---|---|---|---|
| Old Timey MOAB-class Bloons | `BloonsAllMOABSepia` | Bad, BadFortified, Bfb, BfbFortified, Ddt, DdtFortified, Moab, MoabFortified, Zomg, ZomgFortified, DdtCamo, DdtFortifiedCamo | same, after a fix (their grey, scratched colours) (trophy_1_blimps_01) |
| Skeleton BAD | `BloonsBADSkinBones` | Bad, BadFortified | same (trophy_1_blimps_02) |
| Piñata BAD | `BloonsBADSkinPinata` | Bad, BadFortified | same (trophy_2_blimps_03) |
| BAD Scarab | `BloonsBADSkinScarab` | Bad, BadFortified | same (trophy_2_blimps_04) |
| BAD Whale | `BloonsBADSkinWhale` | Bad, BadFortified | same (trophy_2_blimps_05) |
| BTD4 Retro BFB | `BloonsBFBSkinBtd4Retro` | Bfb, BfbFortified | same (trophy_1_blimps_02) |
| Chocolate Egg BFB | `BloonsBFBSkinChocolate` | Bfb, BfbFortified | same (trophy_2_blimps_03) |
| Lantern BFB | `BloonsBFBSkinLantern` | Bfb, BfbFortified | same (trophy_2_blimps_04) |
| Lobster BFB | `BloonsBFBSkinLobster` | Bfb, BfbFortified | same (trophy_2_blimps_05) |
| Pizza BFB | `BloonsBFBSkinPizza` | Bfb, BfbFortified | same (trophy_2_blimps_06) |
| Sci Fi BFB | `BloonsBFBSkinSciFi` | Bfb, BfbFortified | same (trophy_2_blimps_07) |
| Bat BFB | `BloonsBfbSkinBat` | Bfb, BfbFortified | same (trophy_2_blimps_08) |
| Magpie DDT | `BloonsDDTSkinMagpie` | Ddt, DdtFortified, DdtCamo, DdtFortifiedCamo | same (trophy_1_blimps_02) |
| Shark DDT | `BloonsDDTSkinShark` | Ddt, DdtFortified, DdtCamo, DdtFortifiedCamo | same (trophy_2_blimps_03) |
| Doomsleigh DDT | `BloonsDDTSkinSleigh` | Ddt, DdtFortified, DdtCamo, DdtFortifiedCamo | same (trophy_2_blimps_04) |
| Spider DDT | `BloonsDDTSkinSpider` | Ddt, DdtFortified, DdtCamo, DdtFortifiedCamo | same (trophy_2_blimps_05) |
| Neon DDT | `BloonsDDTSkinTron` | Ddt, DdtFortified, DdtCamo, DdtFortifiedCamo | same (trophy_2_blimps_06) |
| MOAB Bee | `BloonsMOABSkinBee` | Moab, MoabFortified | same (trophy_1_blimps_02) |
| Boat MOAB | `BloonsMOABSkinBoat` | Moab, MoabFortified | same (trophy_2_blimps_03) |
| BTD4 Retro MOAB | `BloonsMOABSkinBtd4Retro` | Moab, MoabFortified | same (trophy_2_blimps_04) |
| Campervan MOAB | `BloonsMOABSkinCampervan` | Moab, MoabFortified | same (trophy_2_blimps_05) |
| Chocolate Egg MOAB | `BloonsMOABSkinChocolate` | Moab, MoabFortified | same (trophy_2_blimps_06) |
| Gridiron Football MOAB | `BloonsMOABSkinFootball` | Moab, MoabFortified | same (trophy_2_blimps_07) |
| Frozen Glacier MOAB | `BloonsMOABSkinGlacier` | Moab, MoabFortified | same (trophy_2_blimps_08) |
| Mauler MOAB | `BloonsMOABSkinMauler` | Moab, MoabFortified | same (trophy_2_blimps_09) |
| Puffer Fish MOAB | `BloonsMOABSkinPufferFish` | Moab, MoabFortified | same (trophy_2_blimps_10) |
| Ancient ZOMG | `BloonsZOMGAncient` | Zomg, ZomgFortified | same (trophy_1_blimps_02) |
| Pirate Turtle ZOMG | `BloonsZOMGPirateTurtle` | Zomg, ZomgFortified | same (trophy_2_blimps_03) |
| Jack-o-Lantern ZOMG | `BloonsZOMGSkinJackOLantern` | Zomg, ZomgFortified | same (trophy_2_blimps_04) |
| Steampunk ZOMG | `BloonsZOMGSkinSteampunk` | Zomg, ZomgFortified | same (trophy_2_blimps_05) |
| Watermelon ZOMG | `BloonsZOMGSkinWatermelon` | Zomg, ZomgFortified | same (trophy_2_blimps_06) |

## Bloon decals (23)

| Item | Id | For | Result |
|---|---|---|---|
| Beard Bloons | `BloonsAllBloonsBeards` | - | same (trophy_1_looks_01) |
| Bucket Hat Bloons | `BloonsAllBloonsBucketHat` | - | same (trophy_1_looks_02) |
| Bumper Sticker Bloons | `BloonsAllBloonsBumperStickers` | - | same (trophy_1_looks_03) |
| Bunny Ear Bloons | `BloonsAllBloonsBunnyEars` | - | same (trophy_1_looks_04) |
| Cat Ear Bloons | `BloonsAllBloonsCatEar` | - | same (trophy_1_looks_05) |
| Clown Wigs Bloons | `BloonsAllBloonsClownWigs` | - | same (trophy_1_looks_06) |
| Cowboy Hat Bloons | `BloonsAllBloonsCowboyHat` | - | same (trophy_1_looks_07) |
| Daisy Chain Bloons | `BloonsAllBloonsDaisyChain` | - | same (trophy_1_looks_08) |
| Hatchet Bloons | `BloonsAllBloonsDecalAxe` | - | same (trophy_1_looks_09) |
| Googly Eyed Bloons | `BloonsAllBloonsDecalGooglyEyes` | - | same (trophy_1_looks_10) |
| Disguise Glasses Bloons | `BloonsAllBloonsDisguiseGlasses` | - | same (trophy_1_looks_11) |
| Elf Hat Bloons | `BloonsAllBloonsElfHat` | - | same (trophy_1_looks_12) |
| Heart Glasses Bloons | `BloonsAllBloonsHeartGlasses` | - | same (trophy_1_looks_13) |
| Mohawk Bloons | `BloonsAllBloonsMohawks` | - | same (trophy_1_looks_14) |
| Nightcap Bloons | `BloonsAllBloonsNightcap` | - | same (trophy_1_looks_15) |
| Party Hat Bloons | `BloonsAllBloonsPartyHat` | - | same (trophy_1_looks_16) |
| Red Nose Decal | `BloonsAllBloonsRudolphNose` | - | same (trophy_1_looks_17) |
| Santa Hats | `BloonsAllBloonsSantaHats` | - | same (trophy_1_looks_18) |
| Sunglasses Bloons | `BloonsAllBloonsSunglasses` | - | same (trophy_1_looks_19) |
| Top Hat Bloons | `BloonsAllBloonsTopHats` | - | same (trophy_1_looks_20) |
| Trucker Hats | `BloonsAllBloonsTruckerHats` | - | same (trophy_1_looks_21) |
| Vampire Cape Bloons | `BloonsAllBloonsVampireCapes` | - | same (trophy_1_looks_22) |
| Beanie Bloons | `BloonsAllBloonsWinterHat` | - | same (trophy_1_looks_23) |

## Pop effects (11)

| Item | Id | For | Result |
|---|---|---|---|
| Mo' Monkeys Pop FX | `BloonsAllBloonsPopsBarrelOfMonkeys` | - | same (trophy_1_looks_01) |
| Bones Pop FX | `BloonsAllBloonsPopsBones` | - | same (trophy_1_looks_02) |
| Confetti Pop FX | `BloonsAllBloonsPopsConfetti` | - | same (trophy_1_looks_03) |
| Flowers Pop FX | `BloonsAllBloonsPopsFlowers` | - | same (trophy_1_looks_04) |
| Hearts Pop FX | `BloonsAllBloonsPopsHearts` | - | same (trophy_1_looks_05) |
| Sparkles Pop FX | `BloonsAllBloonsPopsHoliday` | - | same (trophy_1_looks_06) |
| Pew pew Pop FX | `BloonsAllBloonsPopsPewpew` | - | same (trophy_1_looks_07) |
| Pow Pop FX | `BloonsAllBloonsPopsPow` | - | same (trophy_1_looks_08) |
| Snowflakes Pop FX | `BloonsAllBloonsPopsSnowflakes` | - | same (trophy_1_looks_09) |
| Water Bloon Pop FX | `BloonsAllBloonsPopsWaterbloon` | - | same (trophy_1_looks_10) |
| Frontier Pop FX | `BloonsAllBloonsPopsWestern` | - | same (trophy_1_looks_11) |

## Tower props (12)

| Item | Id | For | Result |
|---|---|---|---|
| Monkey Village Pirate Flag | `TProp-VillagePirateFlag` | MonkeyVillage | same (trophy_1_looks_12) |
| Monkey Village Australia Flag | `TowerPropMonkeyVillageAustralianFlag` | MonkeyVillage | same (trophy_1_looks_20) |
| Monkey Village Banana Flag | `TowerPropMonkeyVillageBananaFlag` | MonkeyVillage | same (trophy_1_looks_21) |
| Monkey Village Brazil Flag | `TowerPropMonkeyVillageBrazilFlag` | MonkeyVillage | same (trophy_1_looks_22) |
| Monkey Village Canada Flag | `TowerPropMonkeyVillageCanadianFlag` | MonkeyVillage | same (trophy_1_looks_23) |
| Monkey Village Germany Flag | `TowerPropMonkeyVillageGermanyFlag` | MonkeyVillage | same (trophy_1_looks_01) |
| Monkey Village New Zealand Flag | `TowerPropMonkeyVillageNZFlag` | MonkeyVillage | same (trophy_1_looks_02) |
| Monkey Village Pride Flag | `TowerPropMonkeyVillagePrideFlag` | MonkeyVillage | same (trophy_1_looks_03) |
| Monkey Village Scotland Flag | `TowerPropMonkeyVillageScotlandFlag` | MonkeyVillage | same (trophy_1_looks_04) |
| Monkey Village Sweden Flag | `TowerPropMonkeyVillageSwedenFlag` | MonkeyVillage | same (trophy_1_looks_05) |
| Monkey Village UK Flag | `TowerPropMonkeyVillageUKFlag` | MonkeyVillage | same (trophy_1_looks_06) |
| Monkey Village USA Flag | `TowerPropMonkeyVillageUSAFlag` | MonkeyVillage | same (trophy_1_looks_07) |

## Pets (47)

| Item | Id | For | Result |
|---|---|---|---|
| Brickell Parrot Pet | `HeroesAdmiralBrickellPetParrot` | AdmiralBrickell | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Benjamin Mouse Pet | `HeroesBenjaminPetMouse` | Benjamin | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Churchill Reindeer Pet | `HeroesChurchillPetReindeer` | CaptainChurchill | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Churchill Drone Pet | `HeroesChurchillSentaiSkinPetDrone` | CaptainChurchill | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Corvus Owl Pet | `HeroesCorvusPetOwl` | Corvus | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Etienne Roomba Pet | `HeroesEtiennePetRoomba` | Etienne | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Ezili Frog Pet | `HeroesEziliPetFrog` | Ezili | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Geraldo Pack Mule Pet | `HeroesGeraldoPetPackMule` | Geraldo | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Gwendolin Firefox Pet | `HeroesGwendolinPetFirefox` | Gwendolin | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Adora Dragon Pet | `HeroesJoanOfArcAdoraPetDragon` | Adora | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Obyn Balfrog Pet | `HeroesMountainObynPetBalfrog` | ObynGreenfoot | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Obyn Bunny Pet | `HeroesObynPetBunny` | ObynGreenfoot | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Obyn Ghost Wolf Pet | `HeroesObynPetWolf` | ObynGreenfoot | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Pat Fusty Pig Pet | `HeroesPatFustyPetPig` | PatFusty | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Fusty the Snowman Penguin Pet | `HeroesPatPetPenguin` | PatFusty | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Psi Bison Pet | `HeroesPsiPetBison` | Psi | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Quincy, Dad of Quincy Pet | `HeroesQuincyPetDadOfQuincy` | Quincy | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Rosalia's Border Collie Pet, Kora | `HeroesRosaliaPetCollie` | Rosalia | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Sauda Crane Pet | `HeroesSaudaPetCrane` | Sauda | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Silas Polar Bear Pet | `HeroesSilasPetPolarBear` | Silas | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Striker Jones German Shepherd Pet | `HeroesStrikerJonesPetGermanShepherd` | StrikerJones | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Wizard Monkey Sheep Pet | `TPWizardSheep` | WizardMonkey | same (trophy_1_looks_20) |
| Bloonscrapper Bloonchipper Pet | `TPetBloonscrapperBloonchipper` | Bloonscrapper | same (trophy_1_looks_21) |
| Bomb Shooter Bestboy Pet | `TPetBombshooterBestboy` | BombShooter | same (trophy_1_looks_22) |
| Dart Monkey Wumpus Pet | `TPetDartMonkeyDiscord` | DartMonkey | same (trophy_1_looks_23) |
| Dart Monkey Wind Up Dart Monkey Pet | `TPetDartMonkeyWindUpOG` | DartMonkey | same (trophy_1_looks_01) |
| Alchemist Possum Pet | `TowerPetAlchemistPossum` | Alchemist | same, after a fix (both of its bodies showed) (trophy_1_looks_02) |
| Alchemist Slime Cube Pet | `TowerPetAlchemistSlimeCube` | Alchemist | same (trophy_1_looks_03) |
| Banana Farm Chicken | `TowerPetBananaFarmChicken` | BananaFarm | same (trophy_1_looks_04) |
| Bomb Shooter Tortoise Pet | `TowerPetBombshooterTortoise` | BombShooter | same (trophy_1_looks_05) |
| Boomerang Kangaroo Pet | `TowerPetBoomerangKangaroo` | BoomerangMonkey | same (trophy_1_looks_06) |
| Desperado Armadillo Pet | `TowerPetDesperadoArmadillo` | Desperado | same (trophy_1_looks_07) |
| Druid Capybara Pet | `TowerPetDruidCapybara` | Druid | same (trophy_1_looks_08) |
| Engineer Palbot Pet | `TowerPetEngineerBot` | EngineerMonkey | same (trophy_1_looks_09) |
| Glue Gunner Rat Pet | `TowerPetGlueGunnerRat` | GlueGunner | same (trophy_1_looks_10) |
| Heli Pilot Hummingbird Pet | `TowerPetHeliPilotHummingbird` | HeliPilot | same (trophy_1_looks_11) |
| Ice Monkey Snowman Pet | `TowerPetIceMonkeySnowman` | IceMonkey | same (trophy_1_looks_12) |
| Ice Monkey Walrus Pet | `TowerPetIceMonkeyWalrus` | IceMonkey | same (trophy_1_looks_13) |
| Monkey Ace Dragonfly Pet | `TowerPetMonkeyAceDragonfly` | MonkeyAce | same (trophy_1_looks_20) |
| Monkey Buccaneer Narwhal Pet | `TowerPetMonkeyBuccaneerNarwhal` | MonkeyBuccaneer | same (trophy_1_looks_21) |
| Monkey Sub Rubber Ducky Pet | `TowerPetMonkeySubRubberDuck` | MonkeySub | same (trophy_1_looks_22) |
| Monkey Village Elf Pet | `TowerPetMonkeyVillageElf` | MonkeyVillage | same (trophy_1_looks_23) |
| Mortar Monkey Safety Mole Pet | `TowerPetMortarMonkeySafetyMole` | MortarMonkey | same (trophy_1_looks_23) |
| Ninja Monkey Kiwi Pet | `TowerPetNinjaMonkeyKiwi` | NinjaMonkey | same (trophy_1_looks_01) |
| Sniper Monkey Chameleon Pet | `TowerPetSniperMonkeyChameleon` | SniperMonkey | same (trophy_1_looks_14) |
| Super Monkey Bat Pet | `TowerPetSupermonkeyBat` | SuperMonkey | same (trophy_1_looks_02) |
| Tack Shooter Hedgehog Pet | `TowerPetTackShooterHedgehog` | TackShooter | same (trophy_1_looks_03) |

## Tower and hero effects, projectiles (41)

| Item | Id | For | Result |
|---|---|---|---|
| Jiangshi Sauda Coffin Place & Upgrade | `H-JiangshiPlacementSpooky` | Sauda | no fault seen in its scene (trophy_1_looks_03); a short effect isn't always in the pictures |
| Admiral Brickell Aerial Deployment Place & Upgrade | `HeroesAdmiralBrickellPlacementAerialDeployment` | AdmiralBrickell | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Adora Sunbeam Place & Upgrade | `HeroesAdoraPlacementSunbeam` | Adora | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Dark Magic Place & Upgrade | `HeroesAllPlacementDarkMagic` | Hero | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Benjamin Matrix Place & Upgrade | `HeroesBenjaminPlacementMatrix` | Benjamin | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| DJ Benjammin Party Lights Place & Upgrade | `HeroesBenjamminDJSkinPlacementPartyLights` | Benjamin | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Churchill Tank Drop Place & Upgrade | `HeroesChurchillPlacementTankDrop` | CaptainChurchill | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| ET-n Beam Down Place & Upgrade | `HeroesETnPlacementBeamDown` | Etienne | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Ezili Glyph Materialization Place & Upgrade | `HeroesEziliPlacementGlyph` | Ezili | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Gwendolin Fireball Place & Upgrade | `HeroesGwendolinPlacementFireball` | Gwendolin | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Obyn Wolf Dance Place & Upgrade | `HeroesObynPlacementWolf` | ObynGreenfoot | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Pat Super Jump Place & Upgrade | `HeroesPatFustyPlacementSuperjump` | PatFusty | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Cyber Quincy Fireworks Place & Upgrade | `HeroesQuincyCyberQuincyPlacementFireworks` | Quincy | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Quincy Spec Ops Drop In Place & Upgrade | `HeroesQuincyPlacementSpecialForces` | Quincy | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Biker Bones Infernal Rift Place & Upgrade | `HeroesStrikerJonesBikerBonesPlacementHellrift` | StrikerJones | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Striker Jones Paradrop Place & Upgrade | `HeroesStrikerJonesPlacementParadrop` | StrikerJones | drawn in ours; BTD6 refused the scene's hero, not proven by a real picture |
| Snowflakes Upgrade and Placement Effects | `TEAMPU-Snowflakes` | Primary,Military,Magic,Support | no fault seen in its scene (trophy_1_looks_14); a short effect isn't always in the pictures |
| Bomb Shooter Fireworks Projectiles | `TPBombshooterFireworks` | BombShooter | no fault seen in its scene (trophy_1_looks_22); a short effect isn't always in the pictures |
| Bats Placement and Upgrade Effects | `TowerEffectAllMonkeysPlacementUpgradesBats` | Primary,Military,Magic,Support | no fault seen in its scene (trophy_1_looks_15); a short effect isn't always in the pictures |
| Butterflies Placement and Upgrade Effects | `TowerEffectAllMonkeysPlacementUpgradesButterflies` | Primary,Military,Magic,Support | no fault seen in its scene (trophy_1_looks_16); a short effect isn't always in the pictures |
| Fireworks Placement and Upgrade Effects | `TowerEffectAllMonkeysPlacementUpgradesFireworks` | Primary,Military,Magic,Support | no fault seen in its scene (trophy_1_looks_17); a short effect isn't always in the pictures |
| Ghosts Placement and Upgrade Effects | `TowerEffectAllMonkeysPlacementUpgradesGhosts` | Primary,Military,Magic,Support | no fault seen in its scene (trophy_1_looks_18); a short effect isn't always in the pictures |
| Presents Placement and Upgrades Effects | `TowerEffectAllMonkeysPlacementUpgradesPresents` | Primary,Military,Magic,Support | no fault seen in its scene (trophy_1_looks_19); a short effect isn't always in the pictures |
| Alchemist Monkey Flower Projectiles | `TowerProjectileAlchemistSpringFlowers` | Alchemist | no fault seen in its scene (trophy_1_looks_02); a short effect isn't always in the pictures |
| Banana Farm Candy Corn 'nanas | `TowerProjectileBananaFarmCandyCorn` | BananaFarm | no fault seen in its scene (trophy_1_looks_04); a short effect isn't always in the pictures |
| Banana Farm Present Bananas | `TowerProjectileBananaFarmPresents` | BananaFarm | no fault seen in its scene (trophy_1_looks_08); a short effect isn't always in the pictures |
| Bomb Shooter Pumpkin Bombs | `TowerProjectileBombshooterPumpkin` | BombShooter | no fault seen in its scene (trophy_1_looks_05); a short effect isn't always in the pictures |
| Boomerang Monkey Candy Cane 'Rangs | `TowerProjectileBoomerangCandyCane` | BoomerangMonkey | no fault seen in its scene (trophy_1_looks_06); a short effect isn't always in the pictures |
| Dart Monkey Pumpkin Projectiles | `TowerProjectileDartMonkeyPumpkins` | DartMonkey | no fault seen in its scene (trophy_1_looks_23); a short effect isn't always in the pictures |
| Dart Monkey Snowballs Projectile | `TowerProjectileDartMonkeySnowballs` | DartMonkey | no fault seen in its scene (trophy_1_looks_01); a short effect isn't always in the pictures |
| Dartling Easter Egg Pellets | `TowerProjectileDartlingEasterEggs` | DartlingGunner | no fault seen in its scene (trophy_1_looks_09); a short effect isn't always in the pictures |
| Druid Holiday Projectiles | `TowerProjectileDruidChristmas` | Druid | no fault seen in its scene (trophy_1_looks_08); a short effect isn't always in the pictures |
| Vampire Hunter Engineer Projectiles | `TowerProjectileEngineerVampireHunter` | EngineerMonkey | no fault seen in its scene (trophy_1_looks_09); a short effect isn't always in the pictures |
| Monkey Ace Bone Darts | `TowerProjectileMonkeyAceBones` | MonkeyAce | no fault seen in its scene (trophy_1_looks_20); a short effect isn't always in the pictures |
| Buccaneer Flavored Trades Projectiles | `TowerProjectileMonkeyBuccaneerFlavouredTrades` | MonkeyBuccaneer | no fault seen in its scene (trophy_1_looks_21); a short effect isn't always in the pictures |
| Mortar Monkey Snow Projectile | `TowerProjectileMortarSnow` | MortarMonkey | no fault seen in its scene (trophy_1_looks_23); a short effect isn't always in the pictures |
| Ninja Monkey Snowflakes Projectile | `TowerProjectileNinjaMonkeySnowflakes` | NinjaMonkey | no fault seen in its scene (trophy_1_looks_01); a short effect isn't always in the pictures |
| Spike Factory Pineapples | `TowerProjectileSpikeFactoryPineapples` | SpikeFactory | no fault seen in its scene (trophy_1_looks_10); a short effect isn't always in the pictures |
| Tack Shooter Icicles and Snowflakes Projectile | `TowerProjectileTackShooterIcicles` | TackShooter | no fault seen in its scene (trophy_1_looks_11); a short effect isn't always in the pictures |
| Wizard Fireworks | `TowerProjectileWizardMonkeyFireworks` | WizardMonkey | no fault seen in its scene (trophy_1_looks_20); a short effect isn't always in the pictures |
| Wizard Necromancer Zombie Bloons | `TowerProjectileWizardZombies` | WizardMonkey | no fault seen in its scene (trophy_1_looks_11); a short effect isn't always in the pictures |

## Power skins (19)

| Item | Id | For | Result |
|---|---|---|---|
| Custom Power - Banana Farmer Banana Costume | `GameUIPowerSkinBananaFarmerBananaCostume` | BananaFarmer | exported and drawn; not proven by a real picture |
| Custom Power - Bauble Mine | `GameUIPowerSkinBaubleMine` | MoabMine | exported and drawn; not proven by a real picture |
| Custom Power - Lawn Sprinkler Camo Trap | `GameUIPowerSkinCamoTrapSprinkler` | CamoTrap | exported and drawn; not proven by a real picture |
| Custom Power - Chocolate Bar Pontoon | `GameUIPowerSkinChocolatePontoon` | Pontoon | exported and drawn; not proven by a real picture |
| Custom Power - Coffin Drop | `GameUIPowerSkinCoffinDrop` | CashDrop | exported and drawn; not proven by a real picture |
| Custom Power - Dart Time Stop | `GameUIPowerSkinDartTimeMatrix` | DartTime | exported and drawn; not proven by a real picture |
| Custom Power - Christmas Tree Energizing Totem | `GameUIPowerSkinEnergisingTotemChristmasTree` | EnergisingTotem | exported and drawn; not proven by a real picture |
| Custom Power - Honey Bee Glue Trap | `GameUIPowerSkinGlueTrapHoneyTrap` | GlueTrap | exported and drawn; not proven by a real picture |
| Custom Power - The Grim Farmer | `GameUIPowerSkinHalloweenFarmer` | BananaFarmer | exported and drawn; not proven by a real picture |
| Custom Power - Iceberg Pontoon | `GameUIPowerSkinIcebergPontoon` | Pontoon | exported and drawn; not proven by a real picture |
| Custom Power - Portable Lava Lake | `GameUIPowerSkinLavaLake` | PortableLake | exported and drawn; not proven by a real picture |
| Custom Power - Fireworks Monkey Boost | `GameUIPowerSkinMonkeyBoostFireworks` | MonkeyBoost | exported and drawn; not proven by a real picture |
| Custom Power - Sugar Rush Monkey Boost | `GameUIPowerSkinMonkeyBoostSugarRush` | MonkeyBoost | exported and drawn; not proven by a real picture |
| Custom Power - Pinata Cash Drop | `GameUIPowerSkinPinataCashDrop` | CashDrop | exported and drawn; not proven by a real picture |
| Custom Power - Retro Tech Bot | `GameUIPowerSkinRetroTechbot` | TechBot | exported and drawn; not proven by a real picture |
| Custom Power - Flower Patch Road Spikes | `GameUIPowerSkinRoadSpikesFlowerPatch` | RoadSpikes | exported and drawn; not proven by a real picture |
| Custom Power - Super Vampire Storm | `GameUIPowerSkinSuperVampireStorm` | SuperMonkeyStorm | exported and drawn; not proven by a real picture |
| Custom Power - Thrive Stonks | `GameUIPowerSkinThriveStonks` | Thrive | exported and drawn; not proven by a real picture |
| Spell Book Camo Trap | `PSkin-CamoTrapDarkMagic` | CamoTrap | exported and drawn; not proven by a real picture |

## Avatars (131)

| Item | Id | For | Result |
|---|---|---|---|
| Custom Avatar - Epic Beast Handler | `GameUIProfileAvatar100` | - | menu picture, not compared one by one |
| Custom Avatar - Tricky Ghosts | `GameUIProfileAvatar101` | - | menu picture, not compared one by one |
| Custom Avatar - Pack of Pets | `GameUIProfileAvatar102` | - | menu picture, not compared one by one |
| Custom Avatar - Christmas Snowmonkey | `GameUIProfileAvatar103` | - | menu picture, not compared one by one |
| Custom Avatar - Epic Battle Cat | `GameUIProfileAvatar104` | - | menu picture, not compared one by one |
| Custom Avatar - The Legend Begins | `GameUIProfileAvatar105` | - | menu picture, not compared one by one |
| Custom Avatar - Rogue Legend | `GameUIProfileAvatar106` | - | menu picture, not compared one by one |
| Custom Toy Avatar - Red Sauda | `GameUIProfileAvatar107` | - | menu picture, not compared one by one |
| Custom Avatar - Blastapopoulos from the Past | `GameUIProfileAvatar108` | - | menu picture, not compared one by one |
| Custom Avatar - Year of the Snake | `GameUIProfileAvatar109` | - | menu picture, not compared one by one |
| Custom Avatar - Epic She-Ra | `GameUIProfileAvatar110` | - | menu picture, not compared one by one |
| Custom Avatar - Spike Factory Paragon | `GameUIProfileAvatar111` | - | menu picture, not compared one by one |
| Custom Avatar - Epic Desperado | `GameUIProfileAvatar112` | - | menu picture, not compared one by one |
| Custom Avatar - Focused Tinkerfairy | `GameUIProfileAvatar113` | - | menu picture, not compared one by one |
| Custom Avatar - Super Duper Monkey | `GameUIProfileAvatar114` | - | menu picture, not compared one by one |
| Custom Avatar - Epic Skeletor | `GameUIProfileAvatar115` | - | menu picture, not compared one by one |
| Custom Avatar - Halloween Magic | `GameUIProfileAvatar116` | - | menu picture, not compared one by one |
| Custom Avatar - Frontier Legend | `GameUIProfileAvatar117` | - | menu picture, not compared one by one |
| Custom Avatar - Sheriff Profile | `GameUIProfileAvatar118` | - | menu picture, not compared one by one |
| Custom Avatar - Snowy Vacation | `GameUIProfileAvatar119` | - | menu picture, not compared one by one |
| Custom Avatar - Cupcake Heroes | `GameUIProfileAvatar120` | - | menu picture, not compared one by one |
| Custom Avatar - Firecracker Gwen | `GameUIProfileAvatar121` | - | menu picture, not compared one by one |
| Custom Avatar - Spring Time For Monkeys | `GameUIProfileAvatar122` | - | menu picture, not compared one by one |
| Custom Avatar - Super Monkey Cutout | `GameUIProfileAvatar123` | - | menu picture, not compared one by one |
| Custom Avatar - Low Res Dart Monkey | `GameUIProfileAvatar124` | - | menu picture, not compared one by one |
| Custom Avatar - Action Dart Monkey | `GameUIProfileAvatar125` | - | menu picture, not compared one by one |
| Custom Avatar - Action Boomer | `GameUIProfileAvatar126` | - | menu picture, not compared one by one |
| Custom Avatar - Epic He-Man | `GameUIProfileAvatar127` | - | menu picture, not compared one by one |
| Custom Avatar - Shuriken Ninja | `GameUIProfileAvatar128` | - | menu picture, not compared one by one |
| Custom Avatar - Special Dart | `GameUIProfileAvatar129` | - | menu picture, not compared one by one |
| Custom Avatar - Biker Bones | `GameUIProfileAvatar13` | - | menu picture, not compared one by one |
| Custom Avatar - Retro Monkey Ace | `GameUIProfileAvatar130` | - | menu picture, not compared one by one |
| Custom Avatar - The Good | `GameUIProfileAvatar131` | - | menu picture, not compared one by one |
| Custom Avatar - The Bad | `GameUIProfileAvatar132` | - | menu picture, not compared one by one |
| Custom Avatar - The Ugly | `GameUIProfileAvatar133` | - | menu picture, not compared one by one |
| Custom Avatar - Epic Skywarden | `GameUIProfileAvatar134` | - | menu picture, not compared one by one |
| Custom Avatar - Frosty Monkey | `GameUIProfileAvatar135` | - | menu picture, not compared one by one |
| Custom Avatar - Post-Apopalypse Monkey | `GameUIProfileAvatar136` | - | menu picture, not compared one by one |
| Custom Avatar - Terrific Tech Terror | `GameUIProfileAvatar137` | - | menu picture, not compared one by one |
| Custom Avatar - Take Aim | `GameUIProfileAvatar138` | - | menu picture, not compared one by one |
| Custom Avatar - Fright Monkey | `GameUIProfileAvatar139` | - | menu picture, not compared one by one |
| Custom Avatar - Transform Tonic Alchemist | `GameUIProfileAvatar14` | - | menu picture, not compared one by one |
| Custom Avatar - Epic Bloonscrapper | `GameUIProfileAvatar140` | - | menu picture, not compared one by one |
| Custom Avatar - Snow Monkey | `GameUIProfileAvatar141` | - | menu picture, not compared one by one |
| Custom Avatar - Tack Ambush | `GameUIProfileAvatar142` | - | menu picture, not compared one by one |
| Custom Avatar - Taekwondo Monkey | `GameUIProfileAvatar143` | - | menu picture, not compared one by one |
| Custom Avatar - Forest Spirit Druid | `GameUIProfileAvatar15` | - | menu picture, not compared one by one |
| Custom Avatar - Get Them! Pat | `GameUIProfileAvatar16` | - | menu picture, not compared one by one |
| Custom Avatar - Slick Profile Ezili | `GameUIProfileAvatar17` | - | menu picture, not compared one by one |
| Custom Avatar - Churchill In Action | `GameUIProfileAvatar18` | - | menu picture, not compared one by one |
| Custom Avatar - Adora Resting Face | `GameUIProfileAvatar19` | - | menu picture, not compared one by one |
| Custom Avatar - Yes We Can Engineer | `GameUIProfileAvatar20` | - | menu picture, not compared one by one |
| Custom Avatar - B&W Brickell | `GameUIProfileAvatar21` | - | menu picture, not compared one by one |
| Custom Avatar - Iconic DJ Ben | `GameUIProfileAvatar22` | - | menu picture, not compared one by one |
| Custom Avatar - Bright Etienne | `GameUIProfileAvatar23` | - | menu picture, not compared one by one |
| Custom Avatar - Mortar QA | `GameUIProfileAvatar24` | - | menu picture, not compared one by one |
| Custom Avatar - Frankenmonkey | `GameUIProfileAvatar25` | - | menu picture, not compared one by one |
| Custom Avatar - Wolf Monkey | `GameUIProfileAvatar26` | - | menu picture, not compared one by one |
| Custom Avatar - Monkey Ace | `GameUIProfileAvatar27` | - | menu picture, not compared one by one |
| Custom Avatar - Dartling Gunner | `GameUIProfileAvatar28` | - | menu picture, not compared one by one |
| Custom Avatar - Winter Ninja | `GameUIProfileAvatar29` | - | menu picture, not compared one by one |
| Custom Avatar - Holiday Patch | `GameUIProfileAvatar30` | - | menu picture, not compared one by one |
| Custom Avatar - Kabuki Ninja | `GameUIProfileAvatar31` | - | menu picture, not compared one by one |
| Custom Avatar - Heli Pilot | `GameUIProfileAvatar32` | - | menu picture, not compared one by one |
| Custom Avatar - Obyn's Eggs | `GameUIProfileAvatar33` | - | menu picture, not compared one by one |
| Custom Avatar - Tack Monkey | `GameUIProfileAvatar34` | - | menu picture, not compared one by one |
| Custom Avatar - Powerful Sentai | `GameUIProfileAvatar35` | - | menu picture, not compared one by one |
| Custom Avatar - Intense Wizard | `GameUIProfileAvatar36` | - | menu picture, not compared one by one |
| Custom Avatar - Sharp Sauda | `GameUIProfileAvatar37` | - | menu picture, not compared one by one |
| Custom Avatar - Penguin Friend | `GameUIProfileAvatar38` | - | menu picture, not compared one by one |
| Custom Avatar - Gloo Gunner | `GameUIProfileAvatar39` | - | menu picture, not compared one by one |
| Custom Avatar - Harlegwen PFP | `GameUIProfileAvatar40` | - | menu picture, not compared one by one |
| Custom Avatar - Flash Bomb Ninja | `GameUIProfileAvatar41` | - | menu picture, not compared one by one |
| Custom Avatar - Corporate Patch | `GameUIProfileAvatar42` | - | menu picture, not compared one by one |
| Custom Avatar - Fireworks Bomb Shooter | `GameUIProfileAvatar43` | - | menu picture, not compared one by one |
| Custom Avatar - SAS Monkey | `GameUIProfileAvatar44` | - | menu picture, not compared one by one |
| Custom Avatar - Blueprint | `GameUIProfileAvatar45` | - | menu picture, not compared one by one |
| Custom Avatar - Masked Ezili | `GameUIProfileAvatar46` | - | menu picture, not compared one by one |
| Custom Avatar - Spiked Ball | `GameUIProfileAvatar47` | - | menu picture, not compared one by one |
| Custom Avatar - Hockey Mask Monkey | `GameUIProfileAvatar48` | - | menu picture, not compared one by one |
| Custom Avatar - Lead Zeppelin | `GameUIProfileAvatar49` | - | menu picture, not compared one by one |
| Custom Avatar - Best Ben | `GameUIProfileAvatar50` | - | menu picture, not compared one by one |
| Custom Avatar - Action Psi | `GameUIProfileAvatar51` | - | menu picture, not compared one by one |
| Custom Avatar - Boomerang | `GameUIProfileAvatar52` | - | menu picture, not compared one by one |
| Custom Avatar - Pirate Captain | `GameUIProfileAvatar53` | - | menu picture, not compared one by one |
| Custom Avatar - Geometric Quincy | `GameUIProfileAvatar54` | - | menu picture, not compared one by one |
| Custom Avatar - Star Topper Adora | `GameUIProfileAvatar55` | - | menu picture, not compared one by one |
| Druid Spring Flowers Avatar | `GameUIProfileAvatar56` | - | menu picture, not compared one by one |
| Explorer Monkey Sub Avatar | `GameUIProfileAvatar57` | - | menu picture, not compared one by one |
| Fusty the Snowman Ice Cream Avatar | `GameUIProfileAvatar58` | - | menu picture, not compared one by one |
| Super Monkey Avatar | `GameUIProfileAvatar59` | - | menu picture, not compared one by one |
| Striker Jones Avatar | `GameUIProfileAvatar60` | - | menu picture, not compared one by one |
| Dart Monkey Avatar | `GameUIProfileAvatar61` | - | menu picture, not compared one by one |
| Geraldo Avatar | `GameUIProfileAvatar62` | - | menu picture, not compared one by one |
| Custom Avatar - The Scream | `GameUIProfileAvatar63` | - | menu picture, not compared one by one |
| Custom Avatar - Monkey Brains | `GameUIProfileAvatar64` | - | menu picture, not compared one by one |
| Custom Avatar - Christmas Wreath | `GameUIProfileAvatar65` | - | menu picture, not compared one by one |
| Custom Avatar - Avatar of Wrath | `GameUIProfileAvatar66` | - | menu picture, not compared one by one |
| Custom Avatar - Happy Holidays | `GameUIProfileAvatar67` | - | menu picture, not compared one by one |
| Custom Avatar - Absolute Zero | `GameUIProfileAvatar68` | - | menu picture, not compared one by one |
| Custom Avatar - Bloonarius | `GameUIProfileAvatar69` | - | menu picture, not compared one by one |
| Custom Avatar - Studious Patch | `GameUIProfileAvatar70` | - | menu picture, not compared one by one |
| Custom Avatar - Just A Little Monkey | `GameUIProfileAvatar71` | - | menu picture, not compared one by one |
| Custom Avatar - Happy Banana Farmer | `GameUIProfileAvatar72` | - | menu picture, not compared one by one |
| Custom Avatar - Necromancer | `GameUIProfileAvatar73` | - | menu picture, not compared one by one |
| Custom Avatar - Darts | `GameUIProfileAvatar74` | - | menu picture, not compared one by one |
| Custom Avatar - Gravelord Lych | `GameUIProfileAvatar75` | - | menu picture, not compared one by one |
| Custom Avatar - Sun Hat Adora | `GameUIProfileAvatar76` | - | menu picture, not compared one by one |
| Custom Avatar - GG Nexus | `GameUIProfileAvatar77` | - | menu picture, not compared one by one |
| Custom Avatar - Vortex Avatar | `GameUIProfileAvatar78` | - | menu picture, not compared one by one |
| Custom Avatar - 5th Anniversary | `GameUIProfileAvatar79` | - | menu picture, not compared one by one |
| Custom Avatar - Beast Friends Forever | `GameUIProfileAvatar80` | - | menu picture, not compared one by one |
| Custom Avatar - Greenfoot Fields | `GameUIProfileAvatar81` | - | menu picture, not compared one by one |
| Custom Avatar - What a Suspicious Looking Monkey | `GameUIProfileAvatar82` | - | menu picture, not compared one by one |
| Custom Avatar - Tea Time Sauda | `GameUIProfileAvatar83` | - | menu picture, not compared one by one |
| Custom Avatar - Down, Not Out | `GameUIProfileAvatar84` | - | menu picture, not compared one by one |
| Custom Avatar - The Admiral and the Doves | `GameUIProfileAvatar85` | - | menu picture, not compared one by one |
| Custom Avatar - Pancake- I CANNOT SEE | `GameUIProfileAvatar86` | - | menu picture, not compared one by one |
| Custom Avatar - Mortar Shot | `GameUIProfileAvatar87` | - | menu picture, not compared one by one |
| Custom Avatar - Sushi Ben | `GameUIProfileAvatar88` | - | menu picture, not compared one by one |
| Custom Avatar - Dread Rising | `GameUIProfileAvatar89` | - | menu picture, not compared one by one |
| Custom Avatar - Flower Friends | `GameUIProfileAvatar90` | - | menu picture, not compared one by one |
| Custom Avatar - Space Phayze | `GameUIProfileAvatar91` | - | menu picture, not compared one by one |
| Custom Avatar - Catzili | `GameUIProfileAvatar92` | - | menu picture, not compared one by one |
| Custom Avatar - This Is A Bloon | `GameUIProfileAvatar93` | - | menu picture, not compared one by one |
| Custom Avatar - Everyday Monkey | `GameUIProfileAvatar94` | - | menu picture, not compared one by one |
| Custom Avatar - Distinguished Gentlemonkey | `GameUIProfileAvatar95` | - | menu picture, not compared one by one |
| Custom Avatar - Druid of the Rainbow | `GameUIProfileAvatar96` | - | menu picture, not compared one by one |
| Custom Avatar - Rosalia | `GameUIProfileAvatar97` | - | menu picture, not compared one by one |
| Custom Avatar - Epic Mermonkey | `GameUIProfileAvatar98` | - | menu picture, not compared one by one |
| Custom Avatar - Epic Dartling Gunner | `GameUIProfileAvatar99` | - | menu picture, not compared one by one |

## Banners (69)

| Item | Id | For | Result |
|---|---|---|---|
| Aerials Profile Banner | `GameUIProfileBanner1` | - | menu picture, not compared one by one |
| Doodle Brilliance Profile Banner | `GameUIProfileBanner10` | - | menu picture, not compared one by one |
| Arcanum Necronicom Profile Banner | `GameUIProfileBanner11` | - | menu picture, not compared one by one |
| So Buzzed Profile Banner | `GameUIProfileBanner12` | - | menu picture, not compared one by one |
| Arrival Profile Banner | `GameUIProfileBanner13` | - | menu picture, not compared one by one |
| Beneath the Waters Profile Banner | `GameUIProfileBanner14` | - | menu picture, not compared one by one |
| OG BTD Style Banner | `GameUIProfileBanner15` | - | menu picture, not compared one by one |
| Spirit of the Forest Banner | `GameUIProfileBanner16` | - | menu picture, not compared one by one |
| Grand Master Ninja Profile Banner | `GameUIProfileBanner17` | - | menu picture, not compared one by one |
| Engineer Foam Profile Banner | `GameUIProfileBanner18` | - | menu picture, not compared one by one |
| Patchwork Profile Banner | `GameUIProfileBanner19` | - | menu picture, not compared one by one |
| Spirit Wolf Profile Banner | `GameUIProfileBanner2` | - | menu picture, not compared one by one |
| Sun Rays Profile Banner | `GameUIProfileBanner20` | - | menu picture, not compared one by one |
| Star Burst Profile Banner | `GameUIProfileBanner21` | - | menu picture, not compared one by one |
| Haunted Hallway Profile Banner | `GameUIProfileBanner22` | - | menu picture, not compared one by one |
| Season's Greetings Profile Banner | `GameUIProfileBanner23` | - | menu picture, not compared one by one |
| Boomerang Glaives Profile Banner | `GameUIProfileBanner24` | - | menu picture, not compared one by one |
| Glyphs Profile Banner | `GameUIProfileBanner25` | - | menu picture, not compared one by one |
| Glue Storm Profile Banner | `GameUIProfileBanner26` | - | menu picture, not compared one by one |
| Wizard Lord Phoenix Profile Banner | `GameUIProfileBanner27` | - | menu picture, not compared one by one |
| Farm Chicken Profile Banner | `GameUIProfileBanner28` | - | menu picture, not compared one by one |
| Avatar of Darkness Profile Banner | `GameUIProfileBanner29` | - | menu picture, not compared one by one |
| Incoming Profile Banner | `GameUIProfileBanner3` | - | menu picture, not compared one by one |
| Blossom Temple Profile Banner | `GameUIProfileBanner30` | - | menu picture, not compared one by one |
| Cyber Arrows Profile Banner | `GameUIProfileBanner31` | - | menu picture, not compared one by one |
| 5th Anniversary Profile Banner | `GameUIProfileBanner32` | - | menu picture, not compared one by one |
| Sunset Strip Profile Banner | `GameUIProfileBanner33` | - | menu picture, not compared one by one |
| Pumpkin Patch Profile Banner | `GameUIProfileBanner34` | - | menu picture, not compared one by one |
| Cyberdart Graffiti Profile Banner | `GameUIProfileBanner35` | - | menu picture, not compared one by one |
| Year of the Wood Dragon Profile Banner | `GameUIProfileBanner36` | - | menu picture, not compared one by one |
| Gentle Rain Over Banana Lake Profile Banner | `GameUIProfileBanner37` | - | menu picture, not compared one by one |
| Protect The Yacht Profile Banner | `GameUIProfileBanner38` | - | menu picture, not compared one by one |
| Boomer and 'Roo Profile Banner | `GameUIProfileBanner39` | - | menu picture, not compared one by one |
| Dart Storm Profile Banner | `GameUIProfileBanner4` | - | menu picture, not compared one by one |
| Prestigious Mermonkey Profile Banner | `GameUIProfileBanner40` | - | menu picture, not compared one by one |
| Prestigious Dartling Gunner Profile Banner | `GameUIProfileBanner41` | - | menu picture, not compared one by one |
| Prestigious Beast Handler Profile Banner | `GameUIProfileBanner42` | - | menu picture, not compared one by one |
| Spooky Night Profile Banner | `GameUIProfileBanner43` | - | menu picture, not compared one by one |
| The Gang's All Here Profile Banner | `GameUIProfileBanner44` | - | menu picture, not compared one by one |
| Magical Christmas Profile Banner | `GameUIProfileBanner45` | - | menu picture, not compared one by one |
| Prestigious Battle Cat Profile Banner | `GameUIProfileBanner46` | - | menu picture, not compared one by one |
| The Banner of Rogue Legends | `GameUIProfileBanner47` | - | menu picture, not compared one by one |
| Rogue Legends Victory Banner | `GameUIProfileBanner48` | - | menu picture, not compared one by one |
| Corvus Summons Profile Banner | `GameUIProfileBanner49` | - | menu picture, not compared one by one |
| Reactive Profile Banner | `GameUIProfileBanner5` | - | menu picture, not compared one by one |
| Prestigious She-Ra Profile Banner | `GameUIProfileBanner50` | - | menu picture, not compared one by one |
| Spring Time Rosalia Profile Banner | `GameUIProfileBanner51` | - | menu picture, not compared one by one |
| Prestigious Desperado Profile Banner | `GameUIProfileBanner52` | - | menu picture, not compared one by one |
| Enchanted Glade Profile Banner | `GameUIProfileBanner53` | - | menu picture, not compared one by one |
| Dream Sheep Profile Banner | `GameUIProfileBanner54` | - | menu picture, not compared one by one |
| Prestigious Skeletor Profile Banner | `GameUIProfileBanner55` | - | menu picture, not compared one by one |
| Bloon Fall Profile Banner | `GameUIProfileBanner56` | - | menu picture, not compared one by one |
| Fishing Legend Profile Banner | `GameUIProfileBanner57` | - | menu picture, not compared one by one |
| Frontier Standoff Profile Banner | `GameUIProfileBanner58` | - | menu picture, not compared one by one |
| Present Stealers Profile Banner | `GameUIProfileBanner59` | - | menu picture, not compared one by one |
| Sun Temple Profile Banner | `GameUIProfileBanner6` | - | menu picture, not compared one by one |
| Silas Lights Profile Banner | `GameUIProfileBanner60` | - | menu picture, not compared one by one |
| Lunar New Year Fireworks Profile Banner | `GameUIProfileBanner61` | - | menu picture, not compared one by one |
| Spring Fields Profile Banner | `GameUIProfileBanner62` | - | menu picture, not compared one by one |
| Temple Power Profile Banner | `GameUIProfileBanner63` | - | menu picture, not compared one by one |
| Prestigious He-Man Profile Banner | `GameUIProfileBanner64` | - | menu picture, not compared one by one |
| Wistful Quincy Profile Banner | `GameUIProfileBanner65` | - | menu picture, not compared one by one |
| Prestigious Skywarden Profile Banner | `GameUIProfileBanner66` | - | menu picture, not compared one by one |
| Bloons Monkey Tales Profile Banner | `GameUIProfileBanner67` | - | menu picture, not compared one by one |
| Prestigious Bloonscrapper Profile Banner | `GameUIProfileBanner68` | - | menu picture, not compared one by one |
| Snowy Playtime Profile Banner | `GameUIProfileBanner69` | - | menu picture, not compared one by one |
| Ghosts'n'Candy Profile Banner | `GameUIProfileBanner7` | - | menu picture, not compared one by one |
| Leaping Into Space Profile Banner | `GameUIProfileBanner8` | - | menu picture, not compared one by one |
| Face The Sun Profile Banner | `GameUIProfileBanner9` | - | menu picture, not compared one by one |

## Co-op emotes (46)

| Item | Id | For | Result |
|---|---|---|---|
| Pleeeease Monkey Emote | `CoopEmoteAnimationBeggingMonkey` | - | no real picture |
| Cool Ben Emote | `CoopEmoteAnimationBenCool` | - | no real picture |
| Biker Bones Rage Emote | `CoopEmoteAnimationBikerBonesRage` | - | no real picture |
| Celebration Emote | `CoopEmoteAnimationCelebration` | - | no real picture |
| Confetti Cannon Animation | `CoopEmoteAnimationConfetti` | - | no real picture |
| Disco Ball Animation | `CoopEmoteAnimationDiscoBall` | - | no real picture |
| Facepalm Emote | `CoopEmoteAnimationFacepalm` | - | no real picture |
| Fist Pump Animation | `CoopEmoteAnimationFistpump` | - | no real picture |
| Blooming Flowers Emote | `CoopEmoteAnimationFlowerBloom` | - | no real picture |
| Happy Holidays Emote | `CoopEmoteAnimationHappyHolidays` | - | no real picture |
| Love Hearts Animation | `CoopEmoteAnimationLoveHearts` | - | no real picture |
| Mind Blown Emote | `CoopEmoteAnimationMindBlown` | - | no real picture |
| Obyn Peace Emote | `CoopEmoteAnimationObynPeace` | - | no real picture |
| Panic Monkey Emote | `CoopEmoteAnimationPanicMonkey` | - | no real picture |
| Paragon Emote | `CoopEmoteAnimationParagon` | - | no real picture |
| Pat Flex Emote | `CoopEmoteAnimationPatFlex` | - | no real picture |
| Dancing Monkey Emote | `CoopEmoteAnimationPixelMonkeyDance` | - | no real picture |
| Player Numbers Emote | `CoopEmoteAnimationPlayerNumbers` | - | no real picture |
| Psigh Emote | `CoopEmoteAnimationPsigh` | - | no real picture |
| Rainbow Animation | `CoopEmoteAnimationRainbow` | - | no real picture |
| Siren Sound Effect | `CoopEmoteAnimationSiren` | - | no real picture |
| Snow and Sleighbells Animation | `CoopEmoteAnimationSleighbells` | - | no real picture |
| Sparkling Hearts Emote | `CoopEmoteAnimationSparklingHearts` | - | no real picture |
| Thinking Monkey Emote | `CoopEmoteAnimationThinkingMonkey` | - | no real picture |
| Tower Types Emotes | `CoopEmoteAnimationTowerType` | - | no real picture |
| Trophy Winner Emote | `CoopEmoteAnimationTrophy` | - | no real picture |
| Tumbleweed Animation | `CoopEmoteAnimationTumbleweed` | - | no real picture |
| Yeehaw Animation | `CoopEmoteAnimationYeehaw` | - | no real picture |
| Danger Icon Emote | `CoopEmoteIconDanger` | - | no real picture |
| No Cash Drops Icon Emote | `CoopEmoteIconNoCashDrops` | - | no real picture |
| Skull and Crossbones Emote | `CoopEmoteIconSkullAndCrossbones` | - | no real picture |
| Stop Icon Emote | `CoopEmoteIconStop` | - | no real picture |
| Airhorn Sound Effect | `CoopEmoteSoundAirhorn` | - | no real picture |
| Crickets Sound Effect | `CoopEmoteSoundCrickets` | - | no real picture |
| Scream Sound Effect | `CoopEmoteSoundScream` | - | no real picture |
| Activate! Emote | `CoopEmoteTextActivate` | - | no real picture |
| All Is Fine Text Emote | `CoopEmoteTextAllIsFine` | - | no real picture |
| Amazing Text Emote | `CoopEmoteTextAmazing` | - | no real picture |
| Howdy Emote | `CoopEmoteTextHowdy` | - | no real picture |
| I'm The Problem Text Emote | `CoopEmoteTextImTheProblem` | - | no real picture |
| Let's Go Text Emote | `CoopEmoteTextLetsGo` | - | no real picture |
| Need More! Text Emote | `CoopEmoteTextNeedMore` | - | no real picture |
| Next Round! Scary! Text Emote | `CoopEmoteTextNextRoundScary` | - | no real picture |
| OK Text Emote | `CoopEmoteTextOK` | - | no real picture |
| Perfect Timing Text Emote | `CoopEmoteTextPerfectTiming` | - | no real picture |
| Why?! Text Emote | `CoopEmoteTextWhy` | - | no real picture |

## Music (18)

| Item | Id | For | Result |
|---|---|---|---|
| Jukebox: BMC Street Party | `GameUIMusicTrackMusicBMCStreetParty` | - | sound, no picture |
| Jukebox: Fiesta Flamenco - Helium Heights Mix | `GameUIMusicTrackMusicFiestaHeliumHeightsMix` | - | sound, no picture |
| Jukebox: Fiesta Flamenco - Synthwave Mix | `GameUIMusicTrackMusicFiestaSynthwaveMix` | - | sound, no picture |
| Jukebox: Haunted House | `GameUIMusicTrackMusicHaunted` | - | sound, no picture |
| Jukebox: Jingle Bloons | `GameUIMusicTrackMusicJingleBloons` | - | sound, no picture |
| Jukebox: Sunset Samba - 64 Mix | `GameUIMusicTrackMusicSunset64Mix` | - | sound, no picture |
| Jukebox: Sunset Samba - Silent Night Mix | `GameUIMusicTrackMusicSunsetSilentNightMix` | - | sound, no picture |
| Jukebox: Sunshine Serenade - Fiesta Remix | `GameUIMusicTrackMusicSunshineFiestaMix` | - | sound, no picture |
| Jukebox: Sunshine Serenade - Gameboy Mix | `GameUIMusicTrackMusicSunshineGameboyMix` | - | sound, no picture |
| Jukebox: Main Theme - Fiesta Mix | `GameUIMusicTrackMusicTitleFiestaMix` | - | sound, no picture |
| Jukebox: Tribes & Tribulations - Funked Mix | `GameUIMusicTrackMusicTribesFunkedMix` | - | sound, no picture |
| Jukebox: Tribes & Tribulations - Jaloon Remix | `GameUIMusicTrackMusicTribesJaloonMix` | - | sound, no picture |
| Jukebox: Tropical Carnival - Classy Brass Mix | `GameUIMusicTrackMusicTropicalClassyBrassMix` | - | sound, no picture |
| Jukebox: Tropical Carnival - Complextro Mix | `GameUIMusicTrackMusicTropicalComplextroMix` | - | sound, no picture |
| Jukebox: Tropical Carnival - Octopus Mix | `GameUIMusicTrackMusicTropicalOctopusMix` | - | sound, no picture |
| Jukebox: Winter Nights - Chilled Remix | `GameUIMusicTrackMusicWinterChilledMix` | - | sound, no picture |
| Jukebox: Winter is Coming - Tonk Mix | `GameUIMusicTrackMusicWinterTonkMix` | - | sound, no picture |
| Jukebox: Frontier Legends | `UIMusic-FrontierMain` | - | sound, no picture |

## Named Monkeys (1)

| Item | Id | For | Result |
|---|---|---|---|
| Monkey Names | `GameUIUpgradesDisplayNamedMonkeys` | - | no real picture |

## Hero skins, 34 (not Trophy Store items, chosen on the hero screen)

| Hero | Skins besides the default |
|---|---|
| AdmiralBrickell | DreadPirateBrickell, LifeguardBrickell |
| Adora | JoanOfArcAdora, Voidora, AdoraSheRa |
| Benjamin | BenJammin, SushiBento |
| CaptainChurchill | Sentai Captain Churchill, Sleigh Captain Churchill |
| Etienne | ETnEtienne, BookWyrmEtienne |
| Ezili | Galaxili, SmudgeCatt |
| Geraldo | GeraldoGentlemanGadgeteer |
| Gwendolin | CircusGwendolin, Scientist Gwendolin, FirecrackerGwendolin |
| ObynGreenfoot | MoltenObyn, ObynOceanGuardian, ObynSkeletor |
| PatFusty | FustyTheSnowman, KaijuPat |
| Psi | Psimbals, DreamstatePsi |
| Quincy | Cyber Quincy, Wolfpack Quincy |
| Sauda | VikingSauda, JiangshiSauda, RedSauda |
| StrikerJones | Biker Bones, Octo Jones |
| Corvus | CorvusDecryptor |
| Rosalia | RosaliaTinkerfairy |
| DanDMonke | DanDMonkeHeMan |
