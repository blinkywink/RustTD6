# Visual parity (placeholders and per-tower status)

Branch claude/visual-parity-f9edbe (2026-12-14). Scenarios for real-game screenshots + fx captures:
`tools/mod/scenarios/visual/vis_<tower>_<tiers>.json` (270; recorded by the main session into
UserData/SimRecorder/vis_*; compare with RRBTD6_AUTOTEST screenshots / RRBTD6_FXDUMP).

## Placeholders removed (render-only)
- Bomb / mortar / cluster explosion discs, Ring of Fire disc, brew-splash disc: gone. The game's own
  effects (contact / expire / fraction fx, the shot's display prefab) already play; FXDUMP shows
  ExplosionSmall (Bomb Shooter), RingOfFire/Flame + HotSpotGlow (Tack 5-x).
- Plain Line-emission tracer (no LineEffectModel) and the particle-only area disc: removed. A 24-tower x
  3-path scan never reached the area disc; the game draws nothing for them.

## Placeholders kept, with reason
- Ice Monkey frost blast disc: gone (bursts are never filled); the real Permafrost effect plays from the
  eject effect (fx_audit IceMonkey 500/050/005 clean; vis_icemonkey_000 has Permafrost).
- Heli height 40 (P-HELIHEIGHT): closed 2026-12-17 (vis_heli_pos: HM z 250; screenshot at rec frame 210 puts the
  heli at its sim ground position, 504 px predicted vs ~480-490 seen). The tilt shift cancels the height, so any
  height shows the same; only draw order depends on it.
- Frozen / glued bloon tints: checked 2026-12-17 against vis_frozen_ice / vis_glued_glue (22 screenshots each): the
  real frozen bloon has the ice cap overlay and the glued one the goo overlay; the clone draws the same overlays
  (the tint is only a fallback when an overlay prefab is missing). Nothing to change.
- Sentries grey copies: 2D debug view only; 3D draws their own displays (checked, Engineer 0-5-x).
- Mortar marker size, others in main.rs: listed with their reasons in the code.

## Per-tower status
Pending the vis_* recordings; Bloonscrapper hover (x-x-3+) in progress (white streaks at vehicle centres).

## Findings 2026-12-15 (tools/mod/fx_audit.py: real vis_* .fx effect roots vs ours)
- EjectEffectModel muzzle flashes were only played for range-linked shots; now Game.muzzle_fx (all aimed
  weapons, turned to the shot; blazing_fx for the Desperado 5-x-x). Sniper / Mortar / Dartling / Desperado flashes appear.
- Effect names the game gives as projectile-display prefabs (FireballExplosionSmall...) resolve to effects/proj_<name>
  (particles::effect_dir); extract_all `particles` 8 also exports every [effect, scale] of *_fx lists (GlueSplatter,
  FireballExplosionSmall...).
- Fixed 2026-12-15 (batch 5): aircraft displays play their air_<display> particles (Ace SkyShredder smoke trails);
  sub-tower displays play sub_<model> (new exporter job `sub:`: Engineer Sentry Paragon turret lightning, Wizard Lord
  Phoenix); exporter picks the Effects-folder prefab of a name with variants (GlueSplatter, IceShards, SuperBrittle,
  CallToArms) and, for a projectile whose own prefab has no particles, the same-named Effects prefab (Druid
  BallLightning); particles: EmissionModule.rateOverDistance implemented (PermaChargeRang's trail emits only while it
  moves). extract_all `particles` is step 11 (rebuild the hosted data pack).
- Fixed 2026-12-15 (batch 6): WallOfFireExit also at a kept wall's lifespan end; fraction effects also fire on the
  pierce used and when the projectile goes (UltraJuggernautCloud, Ace pineapple ExplosionLarge); Mermonkey tentacle
  puddles (attack displays' joint particles) and the 5xx base whirlpool (extra displays, particles step 12); horizontal
  billboards drawn at size/sqrt(2) (BakeMesh quads; affects every flat glow / swirl / shockwave).
- Not missing after all (the 3-tower autotest was the cause; fx_audit now places the one tower where the scenario had
  it): Ray of Doom hit/beam effects, Bomb ExplosionXL, Dartling ExplosionBloontoniumMad.
- Fixed 2026-12-16 (batch 7; game_data 47, particles 13): Spikeageddon / Super Mines ExplosionMedium
  (CreateProjectileOnExhaustPierceModel's own assetId, `cpoep_fx`); Pouakai PouakaiFx (GyrfalconPatternModel
  noGrabEffectModel when a strike leaves nothing held, turned to the bird's heading); Village 5-0-0 Shuriken trail
  (same-named prefabs now get their own effect by display GUID; all-prewarm effects prewarm on spawn); Sub
  SubmergeEffect (SubmergeModel.attackDisplayPath stays on the Sub while under; pulses only SubmergeEffectModel's).
  fx_audit loads the scenario's map.
- Still open:
  - Super 5-x-x TempleArcaneBlast / TempleStormBlast / GoldenPlane: already exported; the capture's Temple has
    every sacrifice although one tower was placed, so the comparison needs a scenario that really sacrifices.
  - Skywarden arrows: proj_Sky* exported and indexed; the real captures have particles on only 9 lines
    (SkyArrow5xx WindTrail), none for the Ice / LightningArc arrows. Nothing to change in the data.
  - (closed) WaterPop: a Trophy Store pop cosmetic the recording account has equipped
    (Assets/Bloons/Graphics/Effects/TrophyStorePops), shown by the clone when enabled there.
  - (fixed 2026-12-16) a projectile's trail no longer lingers after the projectile.
- Common-tower audit (2026-12-16): Dart, Boomerang, Tack, Bomb, Ninja top/signature tiers match but
  for WaterPop (cosmetic) and ability timing. Open: Tack 5-0-0 `InfernoRingLoop` is drawn by the clone
  but absent from the real capture, although CreateEffectWhileAttacking.Process @1810f0990 spawns it
  while the attack is attacking; needs a longer capture to settle. (UltraJuggernautCloud is fine.)
- Ours-only (not in the real capture; mostly timing: abilities / placement variants): StrongerStimulant,
  BananaResearchFacilty, PlacementEffectLarge, Suction-400, MoabAssassin, ClusterExplosion, Embrittlement, IceShards.

## Track arrows (2026-12-16)

- Done: `renderer/src/game/track_arrows.rs` (display only) with `tools/assets/export_track_arrows.py`
  (game_data 48): TrackArrowData timing and colours, the TrackArrow prefab sprite, per-map overrides
  (Spa Pits 400 / 20 arrows, Sunset Gulch's two hidden paths). Rules from TrackArrowManager /
  TrackArrow are in the module's header.
- Size (game_data 49): sprite rect / ppu = 11.11 units; `Scene.PresentModels` overwrites the prefab
  root's 0.6 with the entity scale. Projectile sprites follow the same
  rule (extended_towers 11; 3 of 814 were affected: the Bomb Paragon cluster bombs, glue splatter
  layers). Mesh and particle prefabs with a scaled root are not audited.
- Not handled: MapEvent `trackArrowsOnTrigger` (Erosion, Skulltweak, Spa Pits show them again on a
  map event).
- Not checked against the real game: SimRecorder starts its round at once, so no capture shows the
  arrows. `RRBTD6_NOSTART=1` keeps the autotest before the round.

## Captures 2026-12-17 (tools/mod/scenarios/visual/vis_{arrows_*,frozen_ice,glued_glue,tack500_long,temple_sac*,heli_pos})
- SimRecorder got `pre_shots` (ms after the simulation appears; the round start waits for the last): screenshots
  `<name>_pre_<ms>.png` before the round, for the track arrows.
- Track arrows: real Tutorial / Spa Pits screenshots vs the clone: chevron size relative to the track and the
  spacing match (size fix of game_data 49 confirmed). Nothing more to change.
- Tack 5-0-0 over 1800 frames: real has no InfernoRingLoop / InfernoRingLoopExit at all (InfernoRing/Flame is the
  tower's own display; meteors, HotSpotGlow, LaveBallExplosion match). The clone no longer spawns the loop
  (main.rs); cause in the game unresolved (HasValidTarget @1810d80f0 false for the tack attack?).
- Temple (Super 3-0-0 -> 4 at frame 900 with 7 towers around -> 5 at 1500; also round 30): real plays
  ConsumeMonkeyEffect, SunTempleTransformationFx, TrueSunGodTransformationFx (the clone already plays all three,
  game.rs place_fx). No TempleArcaneBlast / TempleStormBlast / MagicBlast systems appear in either capture
  although the Temple fired projectiles, so those blasts are not shown by the game in these scenarios.

## Hero effect audit 2026-12-21 (fx_audit with RRBTD6_HERO_LEVEL, `fx_audit.py <Hero> 0 l20`)
- New debug env RRBTD6_HERO_LEVEL=<n> (looks only); fx_audit passes it for tiers `lNN` and ignores real systems with no
  live particles (the S line's last field 0: e.g. Quincy's ArrowTrail, nothing drawn).
- l20 (and l10 for Corvus, Etienne, Sauda, Pat, Benjamin, Brickell, Churchill, Jones, Silas, Rosalia): real-only roots left are
  the recording account's cosmetics (Pet*Display / PetPlacementEffect, WaterPop, skins Galaxili / Voidora / Psimbals /
  Mountain Obyn / Circus Gwen, Churchill SleighTankShell). Ours-only ones are abilities and 900 vs 330 frames.
- OPEN (Rosalia): the real hero shows RosaliaLvl1/7/20Laser while the clone shows the AirUnitModel display
  (RosaliaLvlNFlightBoostGrenade / Grenade). RosaliaMovementModel carries idleLaserPrefab, hoveringLaserPrefab,
  hoveringGrenadePrefab, flightBoostLaserPrefab, flightBoostGrenadePrefab (the AirUnit display GUID is the last one);
  RosaliaMovement.UpdatePrefabDisplay (called every Process; not in research/dumps/decomp) picks among them. Needs that
  function decompiled plus an exporter change (models/air for the Laser / hover prefabs, extended_towers step bump).
- FIXED 2026-12-21 (Rosalia): RosaliaMovement.UpdatePrefabDisplay (decompiled @0x1810b7e00): display id =
  hoveringLaserPrefab (hoveringGrenadePrefab only while SwapProjectile.isProjectileBActive, false from Initialise);
  flightBoostLaserPrefab while emitBoth (Flight Boost). Exporter: air.display = hoveringLaser, air.boost_display =
  flightBoostLaser (game_data 53, extended_towers 12, particles 17); main.rs draws boost_display while rm_emit_both.
  fx_audit Rosalia l10 / l20 clean.

## Static audit 2026-12-21 (game.json tower tiers vs extracted assets; no captures)
- Every prefab name a tower tier references exists as an effect / model, except: Druid Paragon per-degree Cyclone T3 / T4 / T5 /
  WrathT4 and Spike Factory Paragon spirit objects MMMCarpetOfSpikes1-4 (never exported; fixed: particles step 18 now
  also exports `per_degree` lists and `spirit.objects`). BeserkerBrewBuff (yellow ground glow) and AcidicMixtureBubbleBuff play on the brewed tower (vis_look_t3_11); never exported before 2026-12-24.
- OPEN: game_bossfx.json names 349 prefabs without an exported effect (Bad* buffs, BFBSyphonFunds ...) and bosses.json 14
  (BlastapopoulosFireball / MagmaPool / VortexTowerStun ...): bosses come after towers; needs a boss-effect exporter pass.
- FIXED 2026-12-21: mutator overlays on bloons were only exported for dot / slow / mark / gold effects; the carry (Ice
  Icicles), emit, unstable (Alchemist Unstable Concoction), pop, destroy_emit and brittle effects now carry their
  overlayType too (game_data 54, bloon_models 11), so BlueIcicles etc. are exported and drawn.
- 2026-12-21 bosses: bosses.json names 12 effect prefabs no exporter collected (MagmaTowerEffect, BlastapopoulosFireball,
  MagmaPool, BlastapopoulosFullScreenOverheat, ProjectileBurnupEffect, BlastapopoulosBurnoffFx, BlastapopoulosRockCrumble,
  VortexTowerStun, VortexStunRange, DestroyProjectilesElectricStun, LychTowerDebuff, PhayzePortalEffect, RemoveCamoDebuff).
  particles step 19 now exports every boss behaviour's effect key. Drawn so far: StunTowersInRadius's towerStunEffect on each
  stunned tower for the freeze (Tower.boss_stun_fx, display only). OPEN: the rest need sim hooks (Blastapopoulos' Fireball /
  Overheat actions are not simulated yet; VortexStunRange / DestroyProjectilesElectricStun are CreateEffect / destroy events).
- OPEN overlays (bloon overlay types in the game's table with no effect in game.json, so never drawn): Galvanised / 2 / 3
  (GalvanizedModel), Chilled / 2 / 3, Windlash / 2 / 3, BenjaminTrojan, BenjaminSyphon, CamoBlock, HauntDecryptor,
  KineticChargeDisplay, RimeOverlay, ShieldedOverlay, PhayzeOverlay, PsiBase, SniperStun, SheriffDynamiteOverlay,
  SniperSingleOutOverlay, VortexBloonSpeedBuff, MonkeySubRadiation, BloonariusChildren, LychChildren, EziliHex/Voodoo
  Galaxili+SmudgeCatt (skins). Each needs its own model's overlayType in the exported effect plus the stage rule.

## Boss captures 2026-12-22 (real game vs clone; tools/mod/boss_pair.py, scenarios/visual/vis_boss_*.json)
- Real captures: research/dumps/visual_caps/ (git-ignored; vis_boss_<family>_<frame>.png + .fx, 150-frame steps).
- Clone side: `RRBTD6_BOSS=<family>[:elite[:spawnRounds]]` (+ RRBTD6_ROUND, RRBTD6_SEED) starts a boss game in the autotest
  (looks only); `python tools/mod/boss_pair.py <Family> <frames...>` writes $TEMP/bosspair/<family>_<frame>.png.
- FIXED: bosses were drawn as their base MOAB (blue Moab with damage states). boss_round_start now gives the boss def its tier
  model (models/bosses/<model>, main.rs bloon_model_dir) and drops the base damage states. Vortex now matches at rt 300/450
  (plane + rider + spiked mines); still missing: the swirl ring (VortexTrackFx...), animation states / spawn-death clips.
- OPEN Phayze: the model draws as a dark green blob (real: black pods with a red eye); portal / purple screen edge missing.
- OPEN: boss portrait in the HUD is a white box; more than one placed tower ends the clone look in a Defeat screen by frame 300.

## Audit 2026-12-22 (Turbo/Perma Charge, Rosalia grenades, models/extra, Phayze)
- Turbo / Perma Charge (Boomerang 0-4-0 / 0-5-0 ability, scenarios vis_boomerangmonkey_040_abil / 050_abil, real capture
  `ability: 120`): real plays TurboChargeBuff / PermaChargeBuff (Glow looping, node at height 3, size 30, pink 0.49 alpha,
  from CreateEffectOnAbilityModel) for the whole ability; the clone spawns the same effect (place_fx at activation,
  game.rs "CreateEffectOnAbilityModel") and a faint arc is visible, but the real halo is a clearly visible orange/pink
  disc around the tower. OPEN: compare Glow size/colour-over-lifetime with the real S/q lines (fx_summary.py).
- Rosalia RosaliaLvl{1,7,13,20}Grenade: used only while SwapProjectile.isProjectileBActive, which
  SwapProjectile.OnTsmThemeAction (@0x180c944d0, decomp/SwapProjectile) sets/clears from a tower-selection-menu theme
  action (UI toggle); the clone has no such toggle (nothing sets it), so the grenade look can't show. Needs the TSM
  action's string ids (statics 0x184fca068 / 0x184fca7b8) and a sim-side flag + UI button (main's call).
- models/extra entries nothing names (118): DiamondbackStandard/Elite{Head,Middle,Tail}Lvl1-5 (Diamondback is a 7th boss
  family: home_events / jukebox list it, game.json has Diamondback1-5 + DiamondbackDiamondBloon1-4 bloons, but
  wired since 2026-12-28 with game_data 184 and bloon_models 20: research/diamondback.md), TechBotPro* + PlaceableItemTechBot,
  MasterBuilderSentry*, Tombstone/UnpoppedArmy spawn variants (named by pattern), SpiritRiftFx, SkywardenTarget,
  Sentry*, BlueLight/GreenLight..., HookPortal*, Spikeageddon super mine (paragon, waits on sim-paragons).
- Phayze material: the model's texture is the shared 256x256 DXT1 cloud texture (green clouds on black, correct as
  decoded); the real look (black pods, eyes, circuit, red lines) comes from the PhayzeStandardMat shader, which the
  exporter does not translate (ANIM_TRANSLATED lacks it). Needs the material's shader name/props exported
  (export_animated translated()) and a renderer path; extraction in a scratch copy.
- Phayze / Lych / Vortex shaders (2026-12-22, bloon_models step 12): PhayzeStandardMat = "Shader Graphs/PhayzeCamoDownURP"
  (translated now: scratch root shows black pods with eye + circuit like the real capture), LychStandardMat/EliteMat =
  "Shader Graphs/Ethereal", Vortex lightning layers = "Shader Graphs/WindBoost" (both added to export_model.TRANSLATED;
  Ethereal exports, WindBoost untested). Other boss materials use NinjaKiwi/SimpleUnlitOutline (the normal bloon
  shader). RRBTD6_SHADER_LOG=1 with export_animated prints untranslated shaders.
- CLOSED (boss size, 2026-12-22): not a bug. The dev settings (local_extracted/settings.json) had "boss_scale": 0.6
  (the Boss Size slider), which draws bosses at 0.6 (1/0.6 = the 1.67x seen against the real captures). Bloon scale
  is globalBloonScale x baseScale x trackScale (Bloon.Process @1812f42b0); the display's own scale is the prefab's
  (the exporter keeps the root scale; DisplayModel.scale is 1.0 for Lych1: dumped from the decoded objects). The
  prefab's node lossy scales match the real capture (BodySmokeFX 1.2859 vs 1.2857). RULE for captures and boss
  pairs: reset boss_scale / bloon_scale / tower_scale to 1 (or use a clean settings file) before comparing sizes.
  Height 180 for isBoss (BOSSES.md) in the MOAB draw changes nothing visible (the camera is orthographic).
  Boss attached particle effects (BodySmokeFX, CenserFX) are not played by the clone.
- Turbo/Perma Charge glow: numbers match the real capture (Glow sizes 28-30 and 13, colours 208,2,78 / 255,39,156).

## Boss display scale and attached effects: rules (for every boss incl. Diamondback)
- Scale: nothing to add. The display's size is the prefab's (export_animated keeps the root scale; bloon DisplayModel.scale is
  1.0 for all 235 BloonModel DisplayModels, checked on the decoded objects; Bloon.Process scales by globalBloonScale x
  baseScale x trackScale = 1). Compare sizes with boss_scale / bloon_scale / tower_scale = 1 in settings.json.
  Collision radii stay the sim's (bosses.json radius).
- Attached effects: a boss prefab carries its own particle systems (Lych BodySmokeFX x4 Smoke01, CenserFX, ...: 69 systems in
  LychStandardLvl1). export_particles.py `boss:<prefab>` writes them as effects/boss_<model> (extract_all particles step 20, one
  job per 12 models from models/bosses); main.rs plays boss_<model> per boss bloon id and puts each system on its joint with
  anim attach_mats (as pets / air / sub displays). Same rule for a new family: the exporter picks every model folder in
  models/bosses, so Diamondback's models need only to be exported there (not models/extra).
- STATE: the effects spawn and attach in a scratch root (Lych: BodySmokeFX systems alive), but nothing draws yet: Smoke01 is a
  trail-only system (renderer material EmptyTrail, tint alpha 0; trail material BombCloudCircle, world space), while the real
  capture shows n=1 cyan (0,255,177,205) quads of 56-68 units per system (the green rings of vis_boss_lych_300). OPEN: why the
  clone's trail of a boss-attached system draws no quad (trail history of a system moved by attach overrides?).

## Boss minions (a8fc669c3) and open items, 2026-12-22
- boss_minions.json now has `model` (display prefab, folder in models/extra); build compiles; NOT yet seen on screen: autotest runs
  (RRBTD6_BOSS=Lych:1:5, no/with towers) show the boss gone or killed before a skull trigger (with towers the dev-settings darts
  kill it; with none the boss was not in view at frame 400/800 and lives stayed full: find out whether it leaks/despawns).
- extract_all.py has no dependency table (particles' boss:<prefab> jobs read models/bosses: run particles after bloon_models).
- Open: trail-only systems draw no quad (Lych Smoke01); list of other exported effects with trail-only systems not made yet.
- Open: Tech Bot top (models/extra/PlaceableItemTechBot), Jungle vines (JungleVineWrap*/Grow*), Druid lightning sprites,
  Bloon Trap full display (BloonTrapTrapFull, XXLBloonTrapFull), TechBotPro*/MasterBuilderSentry* checks.
- Autotest hook (resolved): `RRBTD6_BOSS=<fam>:<elite>:<tier>` sets game.round to the tier's spawn round (e.g. 79), past the
  40-round mode of the tutorial map, so no boss event happens; `RRBTD6_BOSS=Lych:1` with RRBTD6_ROUND=40 spawns the boss
  (tier 1, 30000 hp, visible at frame 700-1000). Not a sim bug. Skull triggers (minions) need the boss damaged: use a hero /
  towers that hurt it, then shoot just after the skull; not done yet.
- Correction on the Lych "green rings" (vis_boss_lych_300): they are huge (hundreds of px, an expanding wave at the boss's
  position), far bigger than the BodySmokeFX Smoke01 quads (56-68 units = ~300 px at 1080p), so they are probably a different effect
  (a Lych ability/phase wave), not the attached smoke. The small cyan blob at the capture's top-left may be the smoke. Check the
  real .fx for the ring's path before assuming it is the attached BodySmokeFX.

## Trail-only systems (2026-12-22)
Effects whose systems have a trail and a hidden main renderer (mode None / EmptyTrail / tint alpha 0): 78 of the exported ones.
sub_* 30, map_* 9 (map_geared_2..7, map_castlerevenge_5...), tier_* 6, ChristmasTreeTotemSparks01-05, DiamondbackDeathVFX*/PlaceVFX* (20),
ExplosionMagma-x5x, HeroDarkMagicPlacementFX/UpgradeFX(+Lvl20), RingLeaderVFX, Suction / Suction Wide / Suction-030. The trail path
works in some of them (sub_ and map_ draw), so the Lych miss is not "trail-only never draws". For boss_LychStandardLvl1 the FXDUMP
shows the 69 systems spawned but NO particle rows for BodySmokeFX/Smoke01 at all (not even invisible ones): they emit nothing. Next
check: whether `set_attach` overrides (node matrices from attach_mats, world space systems with a moving parent) leave the emitter
off-screen/inactive, e.g. by logging sys.emission state and the instance's `at`/`overrides` for Smoke01.
Minion picture: first skull passes at hp 83% (rc720-840 invulnerable); no minions seen at frame 2450; sim-bosses to say whether
Lych's first skull makes minions.
- Minions (2026-12-22, frame 2200 / rc 720-840 of RRBTD6_BOSS=Lych:0:1 with 6 Super 3-0-0 at RRBTD6_PLACE=150..245): the sim has
  them (RRBTD6_BOSS_LOG lists "minion MiniLych hp 495 pos [-51,58] model Some(LychMini)", Tombstone, ...), defs carry `model`
  now (data: boss_minions.json with "model"; the hook reads the data beside the exe), models load ("bloon models [... LychMini true,
  TombstoneSpawnMMM true]"), but NOTHING is drawn at their positions. Not yet found why; idle_clip fallback "Alive" added (LychMini's
  first clip is the one-shot Spawn) did not change it. Next: log in the bloon draw loop (model_name, pos, size, m.draw args) for a minion.
- Minions drawn (correction, same run): the new RRBTD6_BOSS_LOG "bosslog draw" lines (main.rs bloon loop) show the Tombstone (TombstoneSpawnMMM)
  and the MiniLychs (LychMini) go through m.draw, loaded, at x = -146..-190: that is LEFT of the tutorial map's visible area
  (the window's left edge is about x = -144), i.e. on the offscreen part of the entrance path. So "nothing drawn" was the minions
  being offscreen. A picture needs the middle MiniLych (x about -51) at a sampled frame, or a map whose entrance is on screen.

## Next pieces: what each needs (2026-12-22, not started)
- Six Paragon abilities: sim already queues their effects (paragon_abilities.rs place_fx / magus_fx), but the shared game.json has no
  rebirth/metamorphosis/primordial/... data yet (build_game_data.py lines ~3023-3034 write it; needs main's data step), so the fx names
  can't be listed or checked against effects/ until it is rebuilt. Then: check each fx name exists as effects/<name> (else add to
  export_particles), then look at a clone run per ability.
- Jungle's Bounty vines: game.vine_fx -> particles.spawn_display(front/back "JungleVineWrap*/Grow*"), but those exist only as
  animated MODELS (models/extra/JungleVine*, with anim states End = state 2), and the effect player (particles.rs) has no mesh
  display. Needs either an exporter producing effects/<name> with a mesh+clip node type, or a main.rs path drawing the animated
  model at `at` with set_anim_state semantics (front over, back under the bloons). Design call, not a one-liner.
- Tech Bot top (PlaceableItemTechBot), Bloon Trap full (BloonTrapTrapFull/XXL): animated models in models/extra, nothing names them
  in game.json; need the sim-side trigger (which state/tier shows them) before drawing.
- Druid lightning sprites (LightningSmall/Medium/Large*, LightningBolt, PurpleAvatarOfWrathBolt): see bolts.rs path (CreateLightningEffect
  bolts draw LightningLarge2/3 via proj index); the other names need the projectile index entries exported (export_projectiles).
- Plasma Accelerator beam (f77754c3a stand-in replaced): the strip now bakes the translated fragment code of Shader_Graphs_BeamLightMesh
  (u across the quad; _Glow_Light/_Glow_Dark/_Beam_Colour; _Beam_Width; pulse averaged over its cycle; opaque, normal blend like the
  material's SrcAlpha/OneMinusSrcAlpha). Not compared with a real Plasma Accelerator capture yet.
- Parts with a null texture whose shader computes the picture (all models/*): Shader Graphs/BeamLightMesh x1 (PlasmaAcceleratorBeam, done),
  NinjaKiwi/BTD6/Gradient_3Color x3 (JuggernautSnowball, UltraJuggernautSnowball, SpikeOPultSnowball: check they aren't flat/black),
  Shader Graphs/WaterRipples x3 (map_editor Fountain, FxChocolateRipple, FxWaterRipples).

## Paragon ability displays vs data step 87 (2026-12-22; data from rrbtd6-data87/game/game.json copied into a scratch root only)
- Magus Perfectus (Arcane Metamorphosis + Phoenix Rebirth): fx names MetamorphosisWizardFx, MetamorphosisPhoenixFx,
  PhoenixRebirthExplosionFx, PhoenixExplosionFX, WingsMagusPerfectusLvl1-5 all exist in effects/; a clone run (WizardMonkey x3,
  RRBTD6_PARAGON=1, RRBTD6_ABILITY=300, frame 330) shows the dark Phoenix, the purple floor glow, the orbs and the ghosts. DONE, nothing to add.
- Primordial Wrath (Druid): fx RootOfAllNatureSwitchWrathFX / RootOfAllNatureSwitchFX exist; tree_fx is null in the data (nothing to draw
  per tree); not shot yet.
- Spikeageddon: SpikeageddonExplosion / ExplosionExhaust / FxDown / FxUp exist in effects/, the super mine is sub_SpikeageddonSuperMine
  (+ models/extra/SpikeageddonSuperMine). Not shot yet.
- Overcharge (Boomerang paragon): data = a BuffIndicatorModel only (icon); nothing on the map.
- Carpet Bomb (Ace paragon): NOT drawable yet: bomber prefab AceParagonBomber and the markers PatrolPointMarker / PatrolPointLineMarker(Green/Red)
  are in the catalog but exported nowhere (no models/extra or effects entry). Needs an exporter run (models/extra list + effects) and then
  the sim's bomber positions per drop (CarpetBomb: count, delay, eject locations) as display events; main.rs:3482 handles the selection input only.

## Jungle's Bounty vines (2026-12-22)
The vine displays (vine_display = [JungleVineWrapGreen, JungleVineGrowGreen]) are sprite-display effect prefabs, not meshes: the effect
player already draws them. They were simply never exported (particles step listed *_fx only). extract_all.particles now collects
`vine_display` names (STEP_VERSIONS particles 21). Checked with a scratch export of both prefabs (export_particles.py into a private
effects folder): in a Druid 1-1-1 clone run the vines wrap and grow on the track (screenshot). No animated-model path needed.
Needs from main: run the particles step (21).

## Druid lightning, Tech Bot top, full Bloon Trap (2026-12-22)
- Druid / Geraldo / Spear lightning bolt sprites: the exporter chain never planned them (plan_catalog_displays.py exists but extract_all
  didn't call it; no display_plans/_catalog.json). Now called in extended_towers (step 13). Dry run on a scratch copy with game.json 87: 58 displays
  planned, 0 without a prefab (LightningSmall/Medium/Large1-3 incl. duplicates by name, GeraldoLightning*, SpearLightning*, SpikeageddonSuperMine
  + SpikeageddonSpikeBall_1-4, SilasIceMonkeyProjectile, MMMFactoryMiniSpike_1-10, Spear, EnergyBlade...). The export and the bolts' look are not run.
- Tech Bot top (models/extra/PlaceableItemTechBot): the Tech Bot's ability is ActivateTechBot.Activate (VERIFIED location, decomp/ActivateTechBot/Activate@181143f60.c)
  and TechBotLink.Activate (@181194b80); the visible top is a display swap on activation. I did not trace which display call it makes; the sim event
  to show it needs is "TechBot ability activated on tower X" (type: ActivateTechBot / TechBotLink, method Activate). Owner: the powers' owner.
- Full Bloon Trap (BloonTrapTrapFull / XXLBloonTrapFull): the trap's display changes when it is full of bloons (stored count reached its capacity).
  I did not find its sim class in the decomp dump by name (no "BloonTrap" class: grep'd decomp/ and Assembly-CSharp.txt), so the exact type is still to find
  (look for the Engineer's trap behaviour holding a bloon count: its "full" test is the display trigger). Needs a sim event "trap full / emptied" with tower id.
## Paragon abilities: what each shows (`data::Ability` fields, `game::paragon_abilities::State` on `Tower.pab`)
- Turbo Charge (`overcharge`): the tower effect `ability.fx` TurboChargeBuff while stacks are left; buff icon `overcharge.buff_icon`, stacks from `pab.overcharge`.
- Spikeageddon (`spikeageddon.projectile.along`): `fire_fx` SpikeageddonFxUp, `land_fx` SpikeageddonFxDown, the mine `projectile.display`, then its `expire_fx` / on_contact `cpoep_fx` SpikeageddonExplosion; `explode_anim` on the tower. Carpet Bomb (`carpet`): the `bomber` plane, `marker` / `line` while aiming, `projectile.fraction_fx` CarpetBombExplosion as each bomb falls. To draw: `Game::carpet_bombers()` = each plane out now (`pos`, height `z`, heading `rot` in game degrees, `flying`: the strafing run's, else the drop off the Ace, still, `age` frames of its 300); `Game::carpet_aim(name, ability_from, cursor)` while aiming = `points` for `marker`, `valid` (Green `line[0]` / Red `line[1]`), `dots` where the line markers go. Each bomb is a projectile (pid `ProjectileFallingEffect`, 1.5 s); its CarpetBombExplosion is already queued in `place_fx` by `fraction_fx`.
- Primordial Wrath (`primordial`, on while `pab.primordial` is some): pairs [starts, ends] `fx` (tower), `tree_fx` (each tree; none in 58.2: PrimordialWrathModel's effectSubtowerModel and effectEndSubtowerModel are null in the game's own data, only the trees' projectile look changes), `sounds`, and `display` = the [tower's, trees'] projectile model meanwhile.
- Arcane Metamorphosis (`metamorphosis`, on while `pab.metamorphosis` is some): `displays` the tower's winged model by degree level (1-5), pairs `fx` (tower) and `phoenix_fx` (its Dark Phoenix), `end_anim`.
- Phoenix Rebirth (`rebirth`): `fx` on the tower, `phoenix_fx` [as the Phoenix goes, as it comes back], `zomg.display` the zombie ZOMG, its `on_exhaust[].projectile.display` the BFBs, `exhaust_fx` UnpoppablePhoenixExplosion.

## Carpet Bomb assets, Primordial tree_fx, snowballs (2026-12-22)
- Primordial Wrath tree_fx: effectSubtowerModel / effectEndSubtowerModel are `null` in the decoded PrimordialWrathModel (objects.jsonl), only
  effectTowerModel / effectEndTowerModel are set: the game's data has no effect on the trees. Exporter is right.
- Carpet Bomb: export_pending_models.py now also takes CarpetBombAbilityModel.bombersPrefab (AceParagonBomber -> models/extra),
  targetDisplay (PatrolPointMarker) and lineDisplayGreen/RedIndicator (PatrolPointLineMarkerGreen/Red) (meshless ones go to effects/);
  extract_all pending_models +1. NOT run (it scans the whole decoded dump and exports every pending model); drawing waits for the
  sim's bomber position / heading / flying and the two aim points (valid / not valid) from claude/sim-paragons.
- Juggernaut / Ultra Juggernaut / Spike-o-pult snowballs (Gradient_3Color, no texture): seasonal skin shots; not reachable in the autotest
  (a Spike Factory 0-4-0 / 0-5-0 fires normal spiked balls), so not looked at. Needs the skin (Trophy Store / Christmas) forced on.

## Proofs for extended_towers 13 / pending_models +1 / particles 21 (2026-12-22, private roots in $TEMP, shared data untouched)
- export_pending_models.py takes `--only A,B` (GAME first: `export_pending_models.py GAME --only AceParagonBomber,PatrolPointMarker,...`, run from a folder whose
  local_extracted has catalog_prefabs.json + all_container_paths.json + cab_index.json, with `tools` reachable). The unfiltered run is unchanged
  except the four Carpet Bomb fields and SPRITE_EFFECTS (the three marker prefabs have no mesh, so they also export as effects/).
  Result: models/extra/AceParagonBomber (271 vertices, texture ParagonBomber_28487.png, clips CarpetBomberDeploy 173 f / CarpetBomberFly 60 f);
  effects/PatrolPointMarker (sprites BeaconMarker, CircleSoftRing, GlowRound), PatrolPointLineMarkerGreen / Red (sprite DottedLineMarkerGreen / Red).
- plan_catalog_displays.py + export_projectiles.py for its 58 GUIDs (51 names): every folder has a non-empty sprite.png or verts.bin, all 58 GUIDs
  are in models/projectiles/index.json. Skips with a message when game.json / catalog files are missing; catalog_guids.json optional.
- Order: STEPS runs game_data before extended_towers in a fresh install and in an update (same list), so game.json exists when it runs.
- Clone pictures with the new data: a Druid 0-0-0-0 shows a thin purple bolt line from its top tower; no bloons were in range in my shots, so
  no bolts / Spikeageddon mine / Silas shot picture yet.

## Tech Bot top: the display call (decomp, 2026-12-22)
The Tech Bot tower's own display is the "rotating display" (TechBotLink.GetRotatingDisplay) and is driven in TechBotLink (Simulation.Towers.Behaviors.Abilities.Behaviors):
- `Process` (@0x181198f50, every frame) ends with `LookAtLinkedTower` -> `SetRotation(rotation)`: turn the display toward the linked tower being served;
  it calls `ProcessLinkedTower` (@0x181198c10) per linked tower, which calls `UpdateTravelEffect` (the travelling effect to that tower).
- `TryActivateLinkedAbility` (@0x181199cf0, after `Ability.Activate` on the linked tower's ability): `SetAnimation(techBotLinkModel+0x68 int)` = the
  model's activate animation state (clips in models/extra/PlaceableItemTechBot: TechBotPlacement 50 f, TechBotConnect 30, TechBotConnectIdle 59 loop?,
  TechBotActivate 30, TechBotDisconnect 22, TechBotDisconnectIdle 9) and the travel effect (+0x50) from the linked tower's position.
- `LinkTower` (@0x181196bd0) shows linked-tower displays / dots (`ShowLinkedTowerDisplays`, `PlotPointsToLinkedTowers`) when selected;
  `UnlinkTower` (@0x18119a5d0) removes them (`RemoveDots`, `RemoveLinkedTowerDisplay`, `HideActionButtons`) -> SetAnimation Disconnect.
So the sim flag the renderer needs per Tech Bot: `linked_count > 0` (Connect / ConnectIdle vs DisconnectIdle), an "activated this frame" pulse
(TechBotActivate), a rotation (LookAtLinkedTower: the linked tower's direction) and the placement clip on place. The state-to-clip index map
(techBotLinkModel int at +0x68 etc.) still has to be read from the decoded TechBotLinkModel (activation animation state field name is not in the dump I read).

## Tech Bot top drawn (2026-12-22)
main.rs draws models/extra/PlaceableItemTechBot (head: antenna, eyes) on every "TechBot" tower (Tech Bot Prime has its own TechBotPro* tops): turned
toward its first linked tower (game.tech_links; LookAtLinkedTower), Connect / Disconnect clip when the link count turns on / off, then ConnectIdle /
DisconnectIdle. Clip ints from the display's Animator (export_display_states.py, run in a scratch root: entry DisconnectIdle, 1 Connect, 2 Activate,
3 Placement, 4 Disconnect; TechBotLinkModel: linkAnimationState 1, activateAnimationState 2, idleAnimationState 4). Not drawn: Activate (needs
a display-only sim event where TryActivateLinkedAbility fires) and the Placement clip. Screenshot: unlinked bots show the blue head with the red eye
over the legs. The facing convention (pi/2 - atan2) is the same as the Paragon top's; not compared with the real game.
(A test-only bolt print was tried and dropped: not landed.)
- Tech Bot top, follow-up: Connect / Disconnect / Activate use the tower's own clock (idle_t: pause and speed aware). Activate plays when
  Game::tech_activated fires (TECH_PULSES, a display-only static queue in powers.rs drained by `take_tech_pulses`, like Game.bolts: outside saves and the digest).
  Placement is not drawn. Test scene: RRBTD6_TECHLINK=<tower index> links the first Tech Bot's Link on that tower (`activate_ability_on("Link")`; the target needs an
  ability: TOWERS=TechBot,DartMonkey PATHS=1111 gives the Fan Club). Screenshot: the linked bot shows the green eye and antenna, the unlinked one the red eye.
  Facing toward the linked tower not compared with a real capture.

### Carpet Bomb planes drawn (2026-12-22)
- main.rs draws `Game::carpet_bombers()` with models/extra/AceParagonBomber (loaded when an Ace is on the map): flying planes loop
  CarpetBomberFly, the drop from the Ace plays CarpetBomberDeploy by its age; hover-style pose (height 250 + z, camera-tilt shift,
  yaw PI - rot). Test: `RRBTD6_TOWERS=MonkeyAce RRBTD6_PARAGON=1 RRBTD6_ABILITY=300` now uses line abilities along track 200..420.
  Seen in a screenshot (planes with exhaust trails over the track). Not done: the aiming markers (`carpet_aim`: PatrolPointMarker,
  line dots) and the real-game comparison of plane scale.

### Real captures 2026-12-22 (tools/mod/scenarios/visual/vis_cap_{lightning_techbot,spikeageddon,primordial}; shots in research/dumps/visual_caps/vis_cap_*)
- One pc_game batch (3 launches, 2.5 min). Druid 2-0-0 / 5-0-0 round 20 (frames 330-450): the real bolt is a thin jagged purple line with a white
  core, long, next to the tornado; ours not yet compared in the same scene (own runs caught no bolt frame).
- Spikeageddon (Spike Factory paragon, ability frame 420, shot 480): the real track is covered by heaps of black spikes with purple tips; ours at 480
  (ability via RRBTD6_ABILITY=420) shows single spikes and one small pile: check that our ability fired (log line not seen) and the spike count.
- Primordial Wrath (Druid paragon, shot 480): real crystals match ours in look; the real tower turns into a dark red/black flaming form, ours still shows
  the green paragon: tower display during the ability unchecked/missing.
- Tech Bot (TechBotPrime linked to the Dart 2-0-0 at frame 60): the real top shows the red eye and antenna in all shots and faces down, not toward the
  lower-left target: either the link did not take (no .rec saved to check) or the top does not follow the target the way ours does. Unsettled.

### Primordial Wrath's tower look (2026-12-22)
- PrimordialWrathModel.displayDegreePaths = 5 AssetPathModels RootOfAllNatureWrathLvl1-5 (the dark, antlered form with flames in the real capture
  vis_cap_primordial_480). They are mesh prefabs reached only through AssetPathModel (an effect field), so export_pending_models.py now exports
  them as models/extra (WRATH_DISPLAYS); build_game_data.py writes them as `primordial.displays`; main.rs `wrath_look` shows the one of the tower's
  display level as its look (the fan_models path) while `pab.primordial` is on. Steps: pending_models +1, game_data +1 (main runs them).
- Not seen working yet: in my private test root the Primordial ability reported "used true" but `primordial_toggle` was never reached
  (no log line), so `pab.primordial` stayed None and no picture of the form exists. Cause unknown (data 87 copy in the test root?); verify
  after the data step.
- Spikeageddon capture vs ours: the real scenario had the Spike Factory trio (5-0-0 paragon + 0-5-0 + 0-0-5), so its black heaps are the 0-5-0's
  carpet plus the paragon's mines; my autotest (`RRBTD6_TOWERS=SpikeFactory RRBTD6_PARAGON=1`) has the paragon alone, hence only its yellow mines
  and a few single spikes. Same-set comparison still needs the 0-5-0 beside it (not done).
- Primordial's pink flames / ragged bubble (2026-12-22, from the effect prefabs, nothing changed yet): RootOfAllNatureWrathLvlN has no flame
  particles of its own (only four `Lightning*` systems on the hands; no ParticleSystem for flames). The while-on effect is the
  ToggleEffectWhileAbilityActive pair RootOfAllNatureCycloneWrathT1T2 (on) / CycloneT1T2 (off): its `OuterSwirl` uses
  `Shader Graphs/Dissolve_Particle_Alpha` (VortexWindSwirl.png), whose GLSL isn't translated (export_particles.py TRANSLATED = Molotov only), so
  our swirl is a plain alpha disc: that is the smooth bubble edge. Its `Lightning` systems use the `Lightning` shader (shaders/Lightning.json
  exists, material RootOfAllNatureLightning has no texture). The switch effect RootOfAllNatureSwitchWrathFX has FireMid (Molotov, exported with
  shader_file; the likely pink wisp) plus Lightning, Glow, SmokeMid, LeavesVertical/Radial. To do: translate Dissolve_Particle_Alpha (+ wire
  Lightning) in export_particles.py, then compare the FireMid colours with the real shot frame by frame (needs fx dumps of both).
- Done 2026-12-28 (see "Rules found 2026-12-28"; the brown ring came from the values Unity fills in itself). First try: TRANSLATED += "Shader Graphs/Dissolve_Particle_Alpha": dxbc_glsl translates it (shaders/Shader_Graphs_Dissolve_Particle_Alpha(.uvzw).json)
  and RootOfAllNatureCycloneWrathT1T2 exports with shader_file; the game draws it without errors, but the swirl then shows as a wide brown ring
  around the tower, not like the real purple bubble's ragged edge, so props/streams of that shader need a check (dissolve threshold from a
  custom vertex stream?) before it lands. The real pink flame is not this swirl. Run: tools/assets/export_particles.py GAME OUT
  Assets/Monkeys/Druid/Graphics/Effects/RootOfAllNatureCycloneWrathT1T2.prefab (from a copy of tools/assets in a private root).

### Particle shaders by exported effects (2026-12-22; count of effects/*/effect.json with a particle system whose renderer uses it)
2398 effects. Translated (shader_file): Shader Graphs/Molotov 78. Drawn natively by particles.rs (not translated, no shader_file): URP Particles/Unlit 2161,
no shader name (default material) 944. Everything else is untranslated (so it draws like the closest native mode):
Legacy Shaders/Particles/Alpha Blended Premultiply 181, Shader Graphs/ParticleGlow 90, Particles/Standard Unlit 43, Shader Graphs/LegacyAlphaBlendedParticles 36,
Lightning 16 (shaders/Lightning.json exists), Shader Graphs/Dissolve_Particle_Alpha 12, NinjaKiwi/BTD6/GodRay 12, Legacy Particles/Additive 12,
BTD6/CartoonAddictive 11, Inferno 10, NinjaKiwi/BTD6/UnlitWithDiffuse 10, URP/Unlit 7, Sprites/Default 6, FireStorm 5, BTD6/Lit 4, Mobile Alpha Blended 4,
VFX/Butterfly 4, Shader Graphs/BeamLight 3, ParticleAlphaNoZTest 3, UI/SolidShadowGrayscale 3, MatrixRune 3, ParticleOneOneMinusSrcAlpha 2, and one each:
DiscoBall, FireballCore, Dissolve_Particle_Additive, CartoonParticle, Legacy Alpha Blended, Mobile Additive.
Dissolve_Particle_Alpha is in only 12, so it stays as noted above; the larger groups (ParticleGlow 90, LegacyAlphaBlendedParticles 36, Lightning 16)
are the ones that could matter if they look wrong against real shots (not checked: they may already map to the right blend mode).

### Particle shader checks (2026-12-22)
- Shader Graphs/ParticleGlow (90 effects): its fragment (shaders/Shader_Graphs_ParticleGlow.json, UnityPerMaterial _Tint, _Glow, _pow) is
  colour = tex^_pow x _Tint x (vertex colour x _Glow x 2), blend SrcAlpha One (state src 5 / dst 1, ZWrite off). We drew tex x `_TintColor`/`_Color`
  (the materials' stale legacy colour, e.g. white) x vertex colour: no _Tint, no _Glow x 2 (e.g. PulseSparks: _Tint 0.726 / a 0.5, _Glow 3.02, _pow 1.39
  = about 4.4x colour, 3x alpha). export_particles.py now writes tint = _Tint x _Glow x 2 (tint_x2 off) and `glow_pow` (_pow, not applied: the
  renderer has no per-material texture curve). particles.rs clamps colour x tint to 0..1 per vertex (bytes), so the >1 brightness saturates
  at texture x 1: brighter than before, not the full real range. Unverified against a real shot (no real capture shows a ParticleGlow effect
  that I know of); particles step 22. A fuller version would draw an additive quad's colour above 1 (or bake _pow) in the Fx path.
- Legacy Shaders/Particles/Alpha Blended Premultiply (181): legacy formula 2 x _TintColor x vertex colour x tex, Blend One OneMinusSrcAlpha =
  `tint_x2` + `premul`, which is what the exporter sets: same as the shader, not checked further.
- ParticleGlow, done right (replaces the tint trick above): export_particles.py TRANSLATED += "Shader Graphs/ParticleGlow", so its 90 effects draw with
  the game's own fragment code through fx.rs (as Molotov does): tex^_pow x _Tint x (vertex colour x _Glow x 2), clamped at the end, blend from the shader
  state (SrcAlpha One). A missing shader file or an old effect.json without shader_file draws as before (fx.rs `Fx::new` returns None; RRBTD6_NOFX=ParticleGlow
  forces it). Hand values (tex t, vertex colour v=1): PulseSparks (_Tint .726/.5, _Glow 3.02, _pow 1.39): t .25 -> rgb .639 a .44, t .5 -> 1 / 1;
  Sparks (BenJammin placement: _Tint .5, _Glow 4.6, _pow 2.47): t .25 -> .15, t .5 -> .83, t 1 -> 1; with v=.3 and t=.5: PulseSparks .502 (the per-vertex tint trick
  gave 1.0, white), Sparks .249. Sparks' real tint is grey (.5), not the stale orange the old export used. Screenshot (Benjamin placement frame 25):
  the translated path differs from the plain one by a stronger yellow glow, no errors. Particles step 22.

### Spikeageddon scene: what the replay holds (2026-12-23)
- `RRBTD6_REC_PROJLOG=60,120,200,300` (compare_recording, game.rs): prints every projectile (pid, display, pos, pierce, vel) at those sim frames.
  paragon/spike_paragon_r40 (3 factories 500/050/005, upgrade at 60, Hard round 40; data `RRBTD6_REC_DATA=~/rrbtd6-data/current`) holds:
  rt 60: 72 projectiles (12 landed), rt 120: 93 (80 landed), rt 200 and 300: 93, all landed (vel 0), all pid "Projectile", display `Some("")`
  (the look is `pierce_sprites[ceil(pierce) - 1]`, main.rs ~5434), most with pierce 10 (a few 18 / 50), no bursts, 0-1 bloons.
- The autotest scene (RRBTD6_ROUND 20/30, same spots, PARAGON=1) holds only 3 projectiles from frame 100 to 900 and 0 bloons: it is NOT that
  scene (round 40's Hard bloons and the upgrade at 60 give the piles; ROUND=40 ends in Victory after ~100 render frames). So a drawing comparison
  at rt 300 needs the replay's 93 piles in a drawn scene; the autotest can't make them.
- Pictures by sim frame: `RRBTD6_SIMFRAMES=<n>` (main.rs ~7794) takes the autotest shot at that sim frame; `RRBTD6_FRAMES` counts render frames
  (100 of them were only ~42 sim steps at 1x in my autotest). Use SIMFRAMES for anything compared with a recording.
- RRBTD6_PLAY_REC=<file.rec> (main.rs, autotest only): the drawn game takes the `Game` that `game/rec_replay.rs::replay_one` has after the replay
  reaches sim frame RRBTD6_SIMFRAMES (that file is compare_recording's own body, moved out of the test module and shared; `compare_one` is now a wrapper
  with no stop frame, so the regression is unchanged: spike_paragon_r40 still MATCH on the Mac). Needs RRBTD6_MAP=<the recording's map>, no
  RRBTD6_TOWERS, data from RRBTD6_REC_DATA or local_extracted beside the exe; the sim stays frozen at that frame. Check: spike_paragon_r40 at 60 / 120 / 300
  gives 72 / 93 / 93 projectiles, like the replay. Picture at 300 (research/dumps/visual_caps/ours_spike_replay_300.png): ~93 piles of 10 spikes cover
  the track like the real shot's black heaps, so Spikeageddon's DRAWING is fine; the earlier few-shards pictures were the autotest scene (paragon bought
  at frame 0, bloons die before the factories lay anything), not a sim or display fault. In a normal game with a bloon in range the factories lay piles
  (autotest with PATHS=00000,11111,22222: projectiles 3 -> 11 over 500 frames).
- Spikeageddon: closed. The drawing is right (the replay's 93 piles look like the real heaps); the old few-shard pictures were of another scene (the autotest's).

### Survey: ace_paragon_r40_carpet at sim 300 (real shot vs PLAY_REC, 2026-12-23)
Side by side: research/dumps/visual_caps/sbs_carpet_300_real_vs_ours.png (real left; its CHIMPS dialog is a recorder artifact: the real shot was taken
with the start-up popup still open). Differences by size:
1. FIXED: the Goliath Doomship (Ace Paragon's air unit) was not drawn at all (a grey cube): its display `GoliathDoomshipLvl1` is exported as a tier model
   (models/MonkeyAce/tiers/), not under models/air/. main.rs now falls back to models/<tower>/tiers/<name> for an air display. Pose and position now equal the
   real shot's (bottom centre, same bank).
2. OPEN: a row of ~8 white spiky starbursts along the track entrance (x -150..-40, drawn in ours only, static: identical at sim 300, 1200 and 1260).
   Not a particle system of the FXDUMP list (only 4 ExplosionSmall/Explosion quads + missile smoke trails), not a projectile (4 ExplosionSmall projectiles), not
   game.bursts (0). The real shot has a round white cloud (BombCloudCircle) over the base instead.
   First appears between sim 200 and 240 (PLAY_REC frames: 200 clean, 240 three white stars beside the explosions at the bloons), so it grows with
   the missile explosions (ExplosionSmall/Explosion flash = a big white star, yellow in its other stage); at 300 the real left half shows one round
   white cloud (TopSmoke, BombCloudCircle) over the base and yellow stars, and the middle of the real shot is hidden by the dialog. To settle it: the same
   frame from a real shot without the dialog, then ExplosionSmall frame by frame (flash colour over lifetime, the cloud's start).
3. OPEN: the missiles' smoke trails (GoliathDoomshipMissile/TrailContainer/SmokeTrail) are far shorter in ours (a small puff); the real shows long dotted
   green / purple trails.
4. PLAY_REC artefact fixed: the replay queues every one-shot effect (paragon finish burst = a big rainbow dome) for the first drawn frame; main.rs now clears
   those queues (sacrifices, upgrade/place/muzzle/vine/text fx, sfx) after taking the replayed game.
Also: the replay's ability_at points are read only once sim-types' P-ABILITYPOINTS lands (carpet planes at 1260: 3 drawn, aim not checked against a real shot).

### Survey: vis_primordial and vis_lightning_techbot (PLAY_REC vs the recorder's shots, 2026-12-23)
Recordings: ~/rrbtd6-train/research/dumps/recordings/pending/visual/ (vis_*.rec + shots). The replay matches them (cash equal at 300 for primordial; 4 off
in lightning at 390). Needs data: wrath displays (game_data 113 / pending_models) in the data root, else the Primordial form is the plain Druid.
vis_primordial (480 / 540: Wrath on), biggest first:
1. Crystal trails: real shows ~30 purple crystals along the track from the tower (and a rainbow ring over the tower at 300); ours only the one tree crystal
   at the top. The sim agrees with the recording (2 towers: the paragon and one Tree at (9.3,69.3); no projectiles, no P lines in the .rec), so the
   crystals are effects or a display of the paragon's attack 0 (BaseProjectile, range 50, rate 0.5) that we don't draw: to find (the first PLAY_REC
   version cleared the queued fx, which can hide them: see PLAY_LEAD below).
2. Pink flame wisps around the Wrath form (known), the "+$260" text popup at the tower in ours only.
vis_lightning_techbot (390): real = a round blue Tech Bot with a red eye at the top and a purple vortex + white spiral over the Druid; ours = two crossed
blue blades instead of the Tech Bot body (its model/idle clip missing or a wrong part), the Druid figure standing visible, a different purple swirl.

### Display scan (2026-12-23): game.json displays no loader finds
Scan (every 32-hex display GUID in game.json against models/projectiles + models/extra indexes; every named display against models/*/ and models/*/tiers/):
all named displays resolve (only Battle Cat's PlaceableItemBattleCatAbility does not). Unresolved GUIDs: lightning bolts (`bolts.displays`, Druid/Geraldo/Skywarden: sprites,
drawn by the bolt code), effect ids (degreeTextEffectId, buffDisplayPath), paragon `base_display` (all 14 exist as models/<tower>/tiers/<name>), and
**Sniper Paragon's ability beam `line_fx.beam` 823c3f79… = effects/SniperParagonLaserAim (a mesh effect, not a projectile: main.rs only draws beams found in
the projectile index, so this beam is never drawn)**; only its start/end effects could show. Open.

### Carpet survey follow-up (2026-12-23): starbursts and smoke trails closed
Both were PLAY_REC artefacts: the drawn game was frozen at the replay's sim frame, so one-shot explosion sprites sat on their first (white star) frame and
world-space smoke trails had only emitted for the few drawn frames. With RRBTD6_PLAY_LEAD (default 150: the drawn game steps the last 150 sim frames itself)
vis_carpet at sim 300 shows no starbursts and long dotted green/purple trails like the real shot. Remaining differences there: the missile positions differ
from the real shot (ours cluster around the Doomship, the real spreads over the map: sim-side question for the scatter, not drawn), and the base turret
shows yellow lights on top in ours only.

### Survey correction (2026-12-23, after PLAY_LEAD): vis_primordial / vis_lightning_techbot
- Primordial: the ~30 crystal trails ARE drawn once the drawn game steps the last frames itself (the earlier "only one crystal" was the frozen-sim artefact); the
  tower's Wrath form is the remaining difference and the data is missing: models/extra has no RootOfAllNatureWrathLvl* in local_extracted (needs main's
  pending_models + game_data steps). PLAY_REC applies recorded inputs only up to (shot frame - PLAY_LEAD), so an ability in that window (Wrath at 420) is not
  on in the picture: use RRBTD6_PLAY_LEAD=45 for ability scenes.
- Lightning/Tech Bot (390): Tech Bot top drawn as two crossed blue blades instead of the round blue body with a red eye (PlaceableItemTechBot: 4 parts
  Antenna/GreenEye/Head 2/RedEye, 248 verts, skinned; clips exist in meta; cause not found yet: pose or head mesh); the Druid is hidden by the vortex in the
  real shot but standing in ours; three bottom-left HUD icons are white squares in this scene (textures missing) while the primordial scene's show.

### Survey 2026-12-23: the 22 *_t5p scenes (PLAY_REC with PLAY_LEAD=45 beside the recorder's real shots)
Towers' bodies and poses match well. Differences, biggest first:
1. Druid 0-0-5: projectile SuperStormTornado (effect proj_SuperStormTornado): real = tall dark purple funnel (translucent rings on top) with a brown dust cloud; ours =
   a flat purple blob + white/yellow curved plates lying on the ground (the WhiteWindEffect mesh, node Tornado rotated -150 deg about X, mesh align 2): funnel
   missing / mesh orientation wrong. BallLightning (proj_BallLightning): real = bright white-pink sphere in a glass bubble with lightning lines; ours = pink
   disc with a white oval with a magenta ring (the Lightning cube mesh or the missing 'Ball' node, which has no renderer in the export).
2. Ice paragon: a white snowflake whirl ring round the tower is not drawn.
3. Dartling 5-0-0 Ray of Doom: real beam red/orange with white core; ours solid yellow (BeamLight shader not exported; INFERRED additive in main.rs).
4. HUD ability buttons (bottom left) for paragons: wrong icon and a grey square for the second ability (Bomb paragon ISABM); real shows one ring button with the paragon's icon.
5. Banana Farm paragon: CashUp popup (FIXED: now the CashUp effect, brown outline rgb 115,17,2, N0 format); still missing: the glass dome + sparkle over the bowl.
6. Wizard paragon: the raven is flat/top-down (real tilted, bigger); purple aura under the wizard missing (ours has a thin yellow ring).
7. Smaller: Ace base shows yellow lights (real plain stripes); Boomerang/Buccaneer paragons show a blue face icon with "1" above them in the real shots only;
   alchemist potion cloud size/colour and bloon tint; one-shot effects (paragon finish flash/dome: engineer, wizard, buccaneer at ~frame 130) are cleared by PLAY_REC.
Not yet looked at: sniper, spike, super, tack, ninja, mortar, village, glue, heli, mermonkey, bloons, bosses, heroes.

### Ray of Doom beam (2026-12-23): Shader Graphs/BeamLight translated
BeamLight (asset_library bundle, path id 2220692530545936058; translated with dxbc_glsl.translate into a scratch folder) is the beam of RayOfDoomBeam
(material DartlingRayOfDoom: _Color1 (0.5,0,0.009), _Color2 (1,0.2,0), _Color1Power 1.19, _Float 20, _BeamPower 4.53, _sinSpeed 19.28, texture blue channel added).
main.rs bakes it like BeamLightMesh (formula in the code comment): red edges, white core, matching the real vis_dartlinggunner_t5p shot at frame 126.
Needs extended_towers step 14 (export_model.py TRANSLATED + `props` in RayOfDoomBeam/meta.json; listed in shared_rebuild_checklist.txt); without the props the old drawing stays.

### Sniper Paragon laser beam (2026-12-23): measured; drawn since 2026-12-28, see "Rules found 2026-12-28"
effects/SniperParagonLaserAim = one plane (BeamQuad, shader BeamLightMesh): x 0..39354 times node scale 0.002206 = 86.83 (= line_fx.len), z +-3880 times 9.99e-5 = +-0.388, so a
0.78-wide line whose centre is the prefab origin (like RayOfDoomBeam, tiled once at lineDisplayLength/2 from the eject point). To draw it as a beam the data lacks two things:
(1) game.json line_fx has only the beam GUID (823c3f79...), no prefab name (add `beam_name` = prefab_name(lineDisplayPath) in build_game_data.py's line_fx; game_data step);
(2) the effect export drops the material's props (_Glow_Light/_Glow_Dark/_Beam_Colour, _Beam_Width: needed by the BeamLightMesh bake), so the colour would be a guess.
No real capture shows the beam either (vis_snipermonkey_t5p shots 50-600 have no laser on screen). Left undone until a capture of the ability exists.

### Stale shared data explains part of the survey (2026-12-23)
local_extracted/.extract_state.json is at particles 20, extended_towers 13, game_data 56 while the code is at 21+, 14, 124. Checked in a private scratch root (export_particles.py run on single prefabs):
- Ice paragon whirl: sub_HeraldOfEverfrostArcticWindSnow's BlizzardRing nodes have SpriteRenderers (BlizzardParticles / BlizzardParticlesSmall); the shared effect.json lacks them, the current exporter writes them, and ours then shows the whirl + flakes like the real shot. No renderer change.
- BallLightning: node `Ball` has a sprite in a fresh export (the glass bubble), none in the shared data.
- SuperStormTornado: fresh export == shared effect.json (identical), so the flat blob is a renderer question: needs a real FX capture (S/q/m lines) of the Wind node (mesh WhiteWindEffect: a ribbon arch y 8..20, z +-16.9, spun about Y by rotation-over-lifetime 25 rad/s, rising 12 u/s along local Y; the node chain gives Wind a net -90 deg X rotation, so the funnel axis is Unity -Z).

### Tech Bot Prime top (2026-12-23)
The "crossed blades" in vis_lightning_techbot were the Prime's four legs alone (TechBotPrime tier models are TechBotProLegs*): main.rs only drew the top for the "TechBot" tower (PlaceableItemTechBot). The Prime's top is models/extra/TechBotPro<tier key> (000: TechBotPro; clips Connect, Disconnected, ConnectIdle / FloatingConnectedIdle (001+), DisconnectedIdle). Now drawn (`techbot_top`), turned toward its link like the Tech Bot's.
Open: the face colour. Real shows red at shots 150/300 (unlinked? the Prime's sim state there is not checked), ours always green: TechBotProRed / TechBotProGreen / GreenRed / RedGreen are 1-3 frame clips that probably switch the face texture region, which the model animation does not play.

### Correction + exporter fixes (2026-12-23, fresh private install in %TEMP%\scr18)
A full private install (extract_all --root scr18, ~35 min) showed the two "stale data" claims above were only half right: the fresh install still lacks the Ice whirl and BallLightning ball, because
(1) sub_<model> effects are exported with parts=False (sprites left out) and a fresh install runs particles BEFORE pending_models, so ~150 sub_* effects (Herald's snow whirl...) were not exported at all
(22 sub_ in a fresh install vs 173 in the old shared data); (2) proj_BallLightning's `Ball` SpriteRenderer (the glass ball, scale 0 + animator) is dropped by parts=False.
Fixed in the exporters (particles +2, pending_models +2): export_pending_models.py exports sub_<model> effects for the models it exports; export_particles.py keeps sprites of sub_ effects whose
model has no mesh, and of proj_BallLightning / proj_ChristmasBallLightning. Checked: the glass ball effect alone in ours matches the real shot (white-pink sphere, lightning, pale rim).


### Druid tornado: real capture vs ours (2026-12-23, branch only, NOT fixed)
Real capture (recorder fx_druid_superstorm frame 330): camera = ortho, rot 60 deg about X, size 100.46. Tornado/Wind world quat (0,.966,.259,0) = root Rx(60) Rz(180) x local Rx(-150) (checked numerically); scale 2; Wind 22 particles, mesh 22 verts each; m bounds are renderer-LOCAL: x -24.7..23.7, y 0.4..51.9, z 0.2..48.0.
Wind: mesh WhiteWindEffect, align Local, rotation-over-lifetime y 25.1 rad/s, velocity y 12/s local, lifetime 2 s, size 0.7 x curve 0->1, colour random between two purples, shader Sprites-Default premul.
Ours: a moving projectile's effect used the plain spawn (no display rotation), so the funnel axis pointed down: flat disc. particles.rs spawn_tagged now gives sprite displays with oriented mesh particles the display rotation (angle 180): the picture changes to stacked white/zebra rings, wide end at the bottom: still not the real tall purple funnel (wide top, point at the bottom, purple tint). Open: colour (ours white) and rise direction / size growth. Only the two tornado effects (proj_SuperStormTornado, proj_ChristmasSuperStormTornado) have such mesh systems, so no other effect is touched.

Numbers side by side (Wind mesh particles, real frame 330 vs ours with `ml` lines = RRBTD6_FXDUMP bounds in the system's own axes, origin at the effect):
- real (m, renderer-local): x -24.7..23.7, y 0.4..51.9, z 0.2..48.0 (484 verts = 22 x 22).   ours (ml): x -24..25, y -10.9..8.7, z -26..25 (462 verts).
- Width matches (mesh z +-16.9 x size 0.7 x curve to 1 x scale 2 = +-23.7). Real y max 52 = mesh y 20.3 x 1.4 + 24 (rise 12/s x 2 s), min 0.4 = births at ~0 size: the funnel rises along +Y by 24.
  Ours reaches only 8.7 at the top: the Wind particles rise the WRONG way (about -20 along local Y), so the funnel hangs down / draws inverted (wide end on screen bottom). Local velocity y=+12 is rotated by inst.rot * sd.rot in particles.rs (1688/1699), the same product the axes use, so the sign flip is not found yet.
- real z 0.2..48 is asymmetric (+24 centre) while x is symmetric: something not modelled offsets the funnel along local Z by +24 (an emission shape? the system's `shape` is not in effect.json: 'unsupported' is empty, so check export_particles for the ShapeModule of Wind).
Next: print p.pos/p.vel of one Wind particle per frame, and read the prefab's ShapeModule.

### Druid tornado, later the same day: height and orientation now match
The earlier "rises the wrong way" reading was wrong: the replay renders particles only for the frames shown, so with PLAY_LEAD 45 the Wind particles were 0.75 s old (lifetime 2 s). With RRBTD6_PLAY_LEAD=150 (effect aged) ours rises along +Y as the real one.
Remaining numbers: real local y 0.4..51.9 vs ours 24 (rise 12 x 2 s) + 4.5 = 27.6: Hierarchy scaling (node scale 2) also scales a local-space particle's velocity, so the real rise is 48. Fixed for mesh particles only (particles.rs, velocity over lifetime x sd.scale when sd.pmesh && space 0 && scaling 0); ours then 0.8..51.0 (real 0.4..51.9).
Not applied to the other 196 systems (scaled node + local velocity: boss ExplosionRocks/SoulBurst etc.), since none was compared with a real capture: if one of them is checked and the rule holds, move it to all local-space systems.
Still different: the Wind blades are near white / yellow-green at the top where the real ones are pale translucent purple (start colour random between rgb .75/.43/.76 and .31/.11/.34 a .87; Sprites-Default premul), the real funnel is darker overall, and the real z extent 0.2..48 is offset +24 (ours -26..24).

Colour (same day): Sprites/Default and the premultiplied particle mode multiply the colour by its alpha in the shader before One/OneMinusSrcAlpha, but PART_FS only does tex x vertex colour, so a fading blade (alpha < 1, which is most of a Wind blade's life: its alpha curve ramps 0 -> 1 -> 0) was added too bright (near-white). particles.rs now multiplies rgb by alpha for MESH particles with a premultiplied blend: the blades become translucent lilac like the real top ring. Billboard premul systems were left alone (verified against recordings before); they most likely have the same missing factor: check one with a real capture before extending. Still different: the real funnel interior is darker and denser.

**Particle speeds follow the system scale (2026-12-23, `vscale`):** a local-space system with Hierarchy or Local scaling moves its particles by the same scale its positions take: start speed, velocity / force over lifetime, noise, radial, speed limit (speed-driven size / rotation / colour read the speed back in local units). World space: unchanged. (Shape scaling: 2026-12-26 below.) Real capture: Dreadbloon ExplosionRocks (speed 90, node scale 3.5, bounds radius grows ~350/s = 90 x 3.5 + gravity). Numbers (span of the particle centres, real vs ours without / with): ExplosionSmall TopSmoke (scale 0.6, speed 35) at 0.05/0.15/0.3 s real 8.5/16.8/28.5, 10.6/24.5/43.1 -> 7.8/16.1/27.3; ShellShockExplosionXXL SmokeTop (1.25, speed 40) real 47.4/67.1/75.3, 45.5/61.5/66.8 -> 47.5/67.5/74.2; tornado Wind as before. Not verified: TempleStormBlast StarsBase (scale 0.04, speed 800: real quads all degenerate, no motion visible), the 80 map / 60 boss / 43 sub systems (no real shot), gravity (left unscaled until measured). `RRBTD6_NO_PSPEEDSCALE=1` turns it off.

## Eject effects: where they play (2026-12-23, VERIFIED-DECOMP 58.2)
EjectEffect.ProjectilesCreated @0x180f99c50 -> Simulation.SpawnEffect @0x180bfa7e0. Exported as weapons'
`eject_rules` (game_data 142, parallel to `eject_fx`), applied in Game::eject_effects, drawn from Game.eject_shots.
- Position, first that applies: EffectModel.useTransformPosition (the tower's, followed), useCenterPosition
  (Vector3.zero), useEmittedFrom (Projectile.emittedFrom, one per projectile), useEjectPoint
  (Weapon.GetEjectPosition), else Tower.Position.
- Rotation: rotateToWeapon -> the attack's transform (useMainAttackRotation: the tower's first Attack's), else 0,
  which shows as yaw 180. Lifespan: EffectModel.lifespan (AgeingDestroyModel).
- EjectEffectWithOffsets @0x180f99540 (Mortar 0-4-x / 0-5-x): emittedFrom + Tower.Position, its markers being laid
  out from (0, 0).
- AlternatingEjectEffect @0x180f8e9e0: the second effect every other shot; no 58.2 model has one.
- Scale 0 (Sun Temple's TempleStormBlast) shows nothing: vis_supermonkey_420 / _500 .fx, lossyScale 0.

## Effect animators the export dropped (2026-12-24, VERIFIED-DECOMP 58.2)

`export_particles.py` kept only the colour, scale and rotation animators of an effect prefab, so the
Mortar's launched shell never rose. A scan of every exported effect's components found four more
classes, 65 effects in all, now in `effect.json` (`anims` kinds `move`, `spin`, `frames`, and `clip`):

- `CustomMoveAnimator` (UpdateAnimation @0x18051c2a0): 8. MortarMuzzleFlash, -Heavy, -BigOne, -Burny;
  MegaMineLV10FXDown, MegaMineLV20FXDown, MegaMineLevel10Exhaust, MegaMineLevel20Exhaust.
- `CustomRotationSimple` (Update @0x18051cab0): 34. The four Mortar flashes; EtnBeamDownPlacement,
  -Upgrade, -UpgradeLvl20; SpiritWalkFx, SpiritWalkRadius; WingsMagusPerfectusLvl1-5;
  DiamondbackPlaceVFX and DiamondbackDeathVFX (plain, 2-5, Elite, Elite2-5).
- `CustomSpriteFrameAnimator` (Update @0x18186b0c0): 16. SparkHit, SparkHitBoss, GlintHit, the eight
  trophy pops (Hearts, Bone, BloonOMonkeys, Confetti, Pewpew, Snowflakes, Flowers, Pow),
  DowndraftGust, LaserCharged, GrenadeCharged, PineappleCountdown, DynamiteBloonCountdown.
- `PlayableAnimatorSimple` (Init @0x1818739a0: the Animator loses its controller): 11.
  AdoraLevel20SunGod, -Vengeful, DropPodPlacement, -Upgrade, -UpgradeLvl20, JiangshiSpookyPlacement,
  LegendOfTheNightFX, MatrixBenjaminPlacement, ParadropPlacementEffect, TheAntiBloonSacrificeFX,
  TrueSunGod555TransformationFx.

Still not played: `ScrollTexture` on effects (RiptideAura, RogueWaveFullScreenEffect; the maps' own play), `MPB_LerpFloatOnEnable`
(MatrixBenjaminPlacement), `FaceCamera` (MMMCarpetOfSpikes1-4), and which Diamondback parts
`GameObjectEnabler` turns on. particles.rs draws no skinned mesh: the one-clip animators of
AdoraLevel20SunGod(-Vengeful) and MatrixBenjaminPlacement move no part it draws, so they show nothing yet.

### Switched-off particle systems, and SparkHit (2026-12-24)

- When a clip switches off the object that holds a particle system, its particles vanish at once and
  nothing more is emitted; switched on again, it plays from the start. `particles.rs` does this for the
  81 effects that switch a system off, but not where a model's animation places the nodes (`overrides`).
- 77 effects hold systems under objects that start inactive and that a clip switches on
  (BombBlitzAbilityExplosion 66 systems, PopAndAweAbilityFX 66, TrueSunGodTransformationFx 15,
  SunTempleTransformationFx 12, FirestormFullScreenEffect 2). The loader skipped them; now it keeps them.
- SparkHit is not a hit effect: it belongs to the immune branch of Bloon.Damage (VERIFIED-DECOMP 58.2
  @0x1812ef7f0). When a shot is destroyed by an immune bloon, each of BloonModel.depletionEffects plays
  at the bloon's Position, turned at random (`depletion_fx`: 29 SparkHit, 11 GlintHit, 10 SparkHitBoss).
  Real captures: 4 frames of about 1/24 s, size 23.7, height 20. Needs game_data 146 and particles 23.
- SparkHit is a throwaway effect: Scene.PresentThrowawayEffects (VERIFIED-DECOMP 58.2 @0x18187a750) leaves
  it out where one started less than 1/3 s ago in the same 5 x 5 cell (EffectAreaLimiter @0x18186de80), so
  the Super Monkey shows 38 sparks for 100 shots.
- CreateEffectOnExhaustFraction (VERIFIED-DECOMP 58.2 @0x180fc5400) has two thresholds: `fraction` for the
  pierce used and `durationFraction` for the time flown (negative: never). PineappleCountdown and
  MortarShellProjectileDown have 0.7 and 0: they start at launch (`fraction_rule`, game_data 148).
- Heli Downdraft's DowndraftGust sits on the air unit's transform (CreateEffectOnAirUnit.CreateEffect,
  VERIFIED-DECOMP 58.2 @0x18103de00): at its height (250) and turned with it, not flat on the ground.

## Draw order: sorting layers, blimps and bloons (2026-12-24)
- Unity sorting layers of 58.2 (globalgamemanagers TagManager.m_SortingLayers, first = drawn first): Default, Ground,
  Projectiles, Bloons, BossBloons, ProjectilesOverBloons, ProjectilesOverBloons2, TransparentMapProps, BadMoab, DdtMoab,
  ZomgMoab, BfbMoab, Moabs, Pops, OverlayEffects, FullscreenEffects, PolySpatial, PolySpatialUI.
- (Corrected 2026-12-24, evening: sortingOrder = (layer + 20 * entity id) % 65534, a bloon's layer -40 (2026-12-25: every bloon of vz_battle_a 463), so newer is in front but the count starts over every 3277
  entities; +0x7c is the entity id, negative only with node+0x80 set. Proof: press_battle 600, yellow 2771 over pinks 4858..5287. Ours: id x 9 in
  play, the recording's ids in replay pictures. The slider_meadow recording does not match in the simulation from step 21 on, press_battle does.)
- Sprite bloons (Sprites/Default, layer Bloons): sortingOrder = -(layer + 20 * n) (Scene.PresentModels @0x181879930,
  DisplayBehavior.UpdatedModel: node+0x78 layer, +0x7c entity value); in the real vis_blimp_crowd dump ascending order runs
  in spawn order, i.e. the NEWER bloon is in front (rainbow over black, ceramic over green).
- Blimp meshes (NinjaKiwi/BTD6/3DMoab*, asset_library bundle): queue Geometry-1 (Outline Geometry+1), ZWrite on, ZTest LEqual,
  Stencil Ref 3 Comp NotEqual, the Stencil/Overlay/Outline variants Pass Replace. Real pictures: the class drawn first (BAD, DDT,
  ZOMG, BFB, MOAB) is on top of the later ones with no intersection (DDT over MOAB at crowd 309, BAD over BFB at 420), so ours
  lifts each blimp towards the camera by class rank (main.rs `blimp_lift`), then by id. Bloons stay under blimps by depth.
- Pixel diff real vs ours (tools/pixdiff.py, skin-free scenes): crowd 200/300/309/420 5.9/8.9/8.6/9.9 %, overtake 205/334 6.5/5.2 %,
  pile 184/303 6.5/6.1 %.

## Picture timing: a real picture lies between two steps
- The game draws place + speed x the time left over since the last step (UnityDisplayNode.SetPosition; the rule is under "Between two steps the game moves
  its displays on"). Ours does too in play (glide.rs).
- A replay (RRBTD6_PLAY_REC) stops on a step with nothing left over. Real pictures with the recorder's `visual_seed` have nothing left over either; older ones
  and those without it have a fixed part of a step per run. `RRBTD6_PLAY_LEFT=<part>` draws the replay with it.
- To find the part: shift of each bloon between our steps n and n+1 against its shift from our n to the real picture; the ratio is the same for slow and fast
  bloons. The front page's battle (vis_press_battle picture 600 = step 613): 0.277, sideways 0.00.

## Status note (2026-12-24, WIP hand-over)

Done and committed earlier: draw order of bloons and blimps (sorting layers, blimp lift, outline pass), picture-timing finding, `tools/pixdiff.py`, Helipad/runway lights export (`tools/assets/export_toggle.py`, `gpu_assets` step 13, toggle.json run by main).

In this WIP commit (built in `BTD6.exe`, **not yet verified in a replay**):
- Lights: `anim.rs` `Toggle` (CustomRendererToggleAnimator @0x18051c5b0: off while the curve < 1, Mathf.Repeat of elapsed/duration). Clock per tower: `main.rs` `set_toggle_clock(sim_elapsed - max(placed_elapsed, 19))/60`. The 19 is data-derived: in the real base_05 / t3_15 pictures the pad lights come on at frame 319 (label 301), base_06 / t3_16 at frame 177 (label 159), i.e. 60-frame period; towers pre-placed by a recording count from the first shown frame (19). Ace runway lights (dur 2 s, 5 keys) use the same clock, unchecked.
- First-pass hide: `Game::first_pass_spent` (game.rs, read-only) + a skip in the projectile draw loop in `main.rs`. The Super Monkey's dart on a Lead is collided and destroyed in its creation frame in the game (P/HP/X in one frame); the clone removes it a step later, which showed one frame of it. Hidden only when it is made this step, its pierce is <= 1 and it already overlaps a bloon it can hit. `RRBTD6_NO_FIRSTPASSHIDE=1` turns it off.
- Debug env: `RRBTD6_REC_ANGLES=1` (tower angle + game_rot per sim frame) and `born`/`hits` in `RRBTD6_REC_PROJLOG`.

Facing: the sim already matches the recorded W rotations (snaps); nothing to change.

To check next: base_01 labels 151/152/153/154 (no dart on 151/154, Dart Monkey's dart on 152/153 unchanged); base_05 lights at labels 20/150/154/158 off and 301..309 on; one Ace runway (t3_16 / base_06: on at 159). Cursor hand in the real pictures is a screenshot artifact (mask). Hit sparks and Sniper flash belong to the eject-fx branch. Not started: slider pair, Cubism look scenes (replay with `RRBTD6_MAP=cubism`), tower sets t3_17 / t5_08 / t5_09 / t3_15 / t5_15 (main: not today).

## Which sim step a real picture shows (2026-12-24, vis_blimp_crowd, exe 73a96b0ed)

Ours rendered at F-2 .. F+4 (F = the F line of the label; F - label = 19 for the whole recording), masked diff in %:

| label | F-2 | F-1 | F | F+1 | F+2 | F+3 | F+4 |
|---|---|---|---|---|---|---|---|
| 309 | 10.4 | 9.5 | 8.2 | **6.3** | 7.5 | 8.9 | 9.9 |
| 200 | 6.1 | **4.8** | 5.6 | 6.6 | 7.4 | 8.0 | 8.4 |

The best step overlaps the real picture exactly (50 % blend of 309 at F+1 and of 200 at F-1: blimps and bloons sharp, no double edges), so a whole sim step fits each picture and nothing is left over from drawing between steps. But the step is not the same for every picture: +1 at 309, -1 at 200 (earlier: +1 helps 300 and 420, not 200). The F-label mapping itself is constant, so this is the capture: the real game ran 0, 1 or 2 simulation steps in the Unity frame a picture was taken in. **Rule: no fixed offset. For each real picture render ours at F-2 .. F+4 and take the step whose overlay is sharp (lowest diff)**; use that step for a slider pair or a comparison. The remaining diff of the best step is the missing sparks / cursor / skin-free-but-not-identical details, not position.

## Slider pair: how to make it (2026-12-24, end of session)

Capture: C:/Users/Admin/rusttd6_manager/notes/slider_meadow/ (vis_slider_meadow.rec + _<label>.png at 400,412,...,508 and others); best frame: label 448 (towers spread over the middle, 2 MOABs, bloons along the whole track, $2,994, 100 lives). Scenario + generator: tools/mod/scenarios/_visual/vis_slider_meadow.json, tools/rec/gen_slider.py.
Our side (from a full install with the redone effects, e.g. rrbtd6-fresh; copy the new BTD6.exe there), for each step S in F-2..F+4 (F = the F line whose 2nd field is 448 = 466) take the one whose 50 % overlay with the real picture is sharpest:

    RRBTD6_AUTOTEST=<out>.png RRBTD6_SETTINGS=<settings with the slider layout> RRBTD6_WINDOW=1920x1080 RRBTD6_SPEED=1 RRBTD6_PLAY_REC=C:/Users/Admin/rusttd6_manager/notes/slider_meadow/vis_slider_meadow.rec RRBTD6_SIMFRAMES=S RRBTD6_PLAY_LEAD=4 RRBTD6_REC_DATA=<install>/local_extracted RRBTD6_MAP=tutorial RRBTD6_NOSELECT=1 RRBTD6_DECORATIONS=0 ./BTD6.exe

Crop both to x < 1640 (no shop panel) and the same box; the real picture has the game's hand cursor only if the mouse was left on the map (parked in the shop strip here). The rec's spawn lines need PLAY_LEAD >= 4 (rec_replay applies # spawn lines).
Open: hit sparks / Sniper flash (effects export), Ace runway light one frame early (real pictures end at label 159, window start unknown), Cubism look scenes, t3_17 / t5_08 / t5_09 / t3_15 / t5_15 not compared, Heli display height 250 built but not checked in a picture.

## Drawing rules found against the visual_look pictures (2026-12-24, session 2)

Method: `RRBTD6_SIMSHOTS=140,141,...` writes one picture per sim step from a single replay (with `RRBTD6_AUTOTEST`, `RRBTD6_SIMFRAMES` = last
step + 1); compare each label with F-2 .. F+3. Screen at 1920x1080: x = 842 + 5.375 * simx, y = 540 + 4.655 * simy (sin 60). The `.fx` files'
renderer dumps (`RD path type enabled visible texture shader layer order minx miny minz maxx maxy maxz`, labels 150-159) give every real
renderer's place: the quickest check of heights, layers and which effect plays.

- **Step numbers that did nothing (important):** `next_step.sh particles` handed out 22 and 23 while the step already stood at 25 (its
  `max()` lines and `+= 1` loops add up), so no install ever exported the animators of effects: SparkHit froze on its first frame for a
  second, move / spin / sprite-frame animators were missing everywhere. Now 26, and next_step.sh adds up the `+= 1` lines too.
- **Heights:** SpawnEffect keeps the Position's z. Hit, exhaust, expire and pop effects stand at the bloon's (20, blimps 120) or the shot's
  own height (`Game::hit_fx`); on the ground the lower half of an explosion was cut off by the map.
- **CreateEffectOnContact.Collide** (VERIFIED-DECOMP 58.2 @0x180fc5100): the effect stands at the bloon, at the projectile only when the bloon is gone.
- **Projectile order:** sorting layer, then 20 x entity id + the prefab's sortingOrder (45 of 45 pairs in the dumps); layers under Bloons draw
  before the bloon sprites. `models/projectiles/sorting.json` (export_projectile_sorting.py). OffsetTowardsCamera SETS its node's local
  position to offset x (0, .866, -.5), whatever it was. RRBTD6_NO_PROJSORT: the old order.
- **Shots named like a tower** (Laser Cannon, Hot Shot, Flash Bomb): build_display_plan.py took the tower's prefab of the two with one name,
  so a Dartling Gunner threw Dartling Gunners. It now takes the one under Projectiles/.
- **Particles with their own shader** (Lightning, Inferno, Puke, MatrixRune, FireballCore, GodRay): no plain texture, so nothing was drawn; now
  translated like Molotov (`TRANSLATED` in export_particles.py). 60 effects.
- **Idle clock** (MonkeyAnimationController.SelectIdleHighQuality @0x181526070, OnPlayableLoop @0x181525f20, PlayableAnimator.Update
  @0x18152acc0): the state an attack returns to starts at its first frame; AttackIdle within 2.0 s of the attack, else idle or a variant by
  weight, picked again at each loop end. `anim::IdlePick`, one per tower, attack display, pet and sub-tower, on the game's clock.
- **Pickup text** (CreateTextEffect.CreateText 58.2 @0x180fd4af0): at the projectile, or its tower with useTowerPosition, x clamped to the
  world's edges - 20, y >= top + 50; prefab per model (CashUp, CashUpSniper, LivesUp, BananiteUp; `cash.text`, game_data 153). Its rise, scale and
  fade are the prefab's legacy Animation (TextFloatUp), up its own axis tilted at the camera. Lives show the lives added; salvage shows its cash.
- **MOAB Takedown rope** (CreateRopeEffect.ReBuildLine 58.2 @0x180fd2db0): one quad 8 wide from 12 behind the hook to the launch point, the
  chain texture once per 12 of the whole length, at height 50. Chain and hook had exported without any mesh: nothing was drawn (`models/ropes`).
- The mortar's target marker is 390 px / 10.8 = 36.1 wide. No tint on frozen or glued bloons (only the overlay displays show it); the Ice Monkey's
  burst disc is gone (Permafrost / IceShards are the game's own effects).
- Heli at height 250: matches the real pictures of t5_15 and t3_15.
- **Whole-class checks without pictures** (`RD` lines of the 50 visual_look dumps against our exports): 256 visible particle renderers, every
  texture / material the same; the only ones never exported were the Alchemist brews' BeserkerBrewBuff / AcidicMixtureBubbleBuff.
- **TrailRenderer** (never exported before; 245 prefabs: Juggernaut, Hydra and M.A.D. rockets, Skywarden arrows, scrapper jets, bosses): node
  `line` in effect.json, `Instance::update_lines` + `line_ribbon` in particles.rs. A point stays once minVertexDistance from the last; width and colour
  run from the head by length; the width doesn't take the node's scale.
- **Empty texture slot:** Sprites/Default, URP Unlit and Particles/Unlit default to "white": drawn in plain colours (the Druid tornado's white wind
  arcs, confetti), not our soft dot.
- **Additive sprites:** 20 projectiles (plasma blasts, Sun Temple, laser fists) use Sprites-Additive / GlowSunTemple (SrcAlpha, One): fifth value in sorting.json.
- **Effects made by other steps** (364: hero placements, weather, CashUpSniper, pets) are skipped by them once they exist: the particles step
  re-exports them too, or an updated install would keep the old files.
- **Shape arc mode** (ShapeModule arc.mode: 0 random, 1 loop, 2 ping-pong, 3 burst spread; never exported before): a burst with mode 3 stands evenly
  round the arc (Ring of Fire's 14 flames; ours were scattered). `emit_shape` in particles.rs.
- **Custom particle shaders:** FireStorm, CartoonAddictive, CartoonParticle cut the shape out of a texture channel between two levels
  (_AlphaMin.._AlphaMax). Drawn as a plain texture, Gwendolin's Firestorm quads were hard-edged red boxes. In export_particles.py TRANSLATED now.
- **Target markers:** TargetSelectedPoint.StartDraw (58.2 @0x18111d2e0): the selected tower's point wears `TargetSelectedPointModel.display` at `scale`
  (game.json `point_marker`): Mortar 0.444 or 1, Dartling 0.4 to 1.4, green ring for Spike Factory / Engineer / Wizard, always shown for the last two.
- **Which cosmetics a recording has:** a `# no_trophy ...` header line means they were off. notes/press_battle has none: its bloons pop as water
  (Trophy Store "Water Bloon", effect WaterPop), so it only compares with that item enabled in ours; notes/slider_meadow was recorded without.
- **A projectile's own effect turns with it:** display yaw = heading + 90 degrees (heading = atan2 of the game's direction, y down; TempleArcaneBlast
  4760 of 4848 captured steps). At rest it is 180 whichever way it was thrown (Wall of Fire 2718 of 2718). Ours used the bare heading for
  resting ones (walls seen edge-on) and no turn for moving ones.
- **Replay pictures (RRBTD6_PLAY_REC) before 2026-12-24 evening** looked up tower models and tower effects in the menu game's tower order (chosen
  hero first): heroes and tower-attached effects before Quincy in the alphabet could be wrong or missing. Don't judge those from older pictures.
- **One texture set per shader and frame (fixed 2026-12-24):** macroquad kept a material's textures per pipeline, not per queued draw, so all effects
  and models sharing a translated shader in a frame showed the last one's textures (Ring of Fire's barrel wore the Wall of Fire's flame).
  vendor/macroquad quad_gl.rs keeps them per draw call, like the uniforms.
- **Mesh particles are exact:** world offset = root yaw 180 x node rotation x node scale x start rotation (+40 about x) x mesh, zero error for all
  four Wall of Fire flames (vis_mortarmonkey_005.fx `m` bounds).
- **Pops (2026-12-24):** PopEffect.CreateEffect (VERIFIED-DECOMP 58.2 @0x18135d600) spawns the effect at the bloon (height 20) with scale
  0.9 - 0.2 r and rotation 360 r, r from the simulation's BufferedRandom; 1176 recorded WaterPops spread evenly over both. Pop.prefab's own root
  scale 0.9 does not count (measured on real pictures: 0.70, 0.70, 0.76, 0.87). Ours had one fixed "tuned" size without a turn, 4 units off, and
  Trophy Store pops at ground height, where the map cut off their lower half.
- **Root scale:** Scene.PresentModels calls UnityDisplayNode.set_Scale (@0x181880c30) for every display, which overwrites the prefab root's
  localScale with entity scale x DisplayModel.scale. Effects: particles.rs sets the root to 1 (DropPodPlacement was 8.6 times too big).
- **Shader Graphs/LegacyAlphaBlendedParticles** (75 systems: WaterPop, ActivationEffect, Phayze ...): 2 x _TintColor x colour x texture, times alpha
  once more; was exported as plain with _BaseColor (half as bright). **Legacy Shaders/Particles/Additive** (21 map systems): its pass always
  adds; stale _SrcBlend / _DstBlend made it alpha-blended.
- **Resting shots keep their rotation:** Caltrops lie at the heading they flew at (press_battle: 77, 53, 30 degrees, as thrown), Spike Factory and
  Buoy piles at RandomRotationWeaponBehavior's draw x 360 (@0x180c90320, the draws were already made for the simulation). Ours reset them to 0.
- **Arcs (HeightOffsetProjectile.Process @0x180fe6af0):** Position.z += samples at ArriveAtTarget's share of the time (Spike Factory piles, bananas,
  Engineer / Brickell / DanD throws: 239 weapons). A display's height never moves it on screen, only what it passes in front of: the Perma-Spike's ball
  went behind its own tower. Data: projectiles' arrive.height (game_data 156), drawn through Projectile::shown_z. The simulation's own z stays without it.
- **Mermonkey 5-x-x pools (CreateNearbyWater, 58.2):** every other water tower standing on land within 32 shows WaterPlatform's whirlpool, twice (0 and
  1 high: DisplayModel + ShowDisplayForTerrainModel). Missing before. Simulation note, not done: ZoneEnter also calls PlacementAreaTypeRangeBuff.ApplyBuff
  (@0x1810dc570) and the mutator adds areaType 6, so a Mermonkey on land in the pool gets its water range (RANGE x rangeMultiplier).
- **Display root scale (2026-12-30):** both model exporters now drop the root scale of every prefab under Assets/Monkeys (UnityDisplayNode.set_Scale).
  Changed: Spike-o-pult shots (0.8), GreenGlueSplatter (1.2), Bomb paragon clusters 2 and 3 (0.8, 0.6), SmudgeCatt (0.9), LifeguardBrickellBuoylvl1
  (0.7, proven on real skin_AdmiralBrickell_LifeguardBrickell_l20). PetChameleonDisplay (1.106; made again by the frontend step, meta.json root_unscaled).

### 2026-12-24 evening: layers, pops, outlines, facings
- **Effects have sorting layers.** Unity's: 0 Default, 1 Ground, 2 Projectiles, 3 Bloons, 4 BossBloons, 5 ProjectilesOverBloons, 6 its second,
  7 TransparentMapProps, 8-12 blimps, 13 Pops, 14 OverlayEffects, 15 FullscreenEffects. The exporter dropped them, so every effect lay over the bloons.
  effect.json's renderers now carry `layer` (particles step 27); particles.rs draws items on layers under 3 before the bloons (`draw_back`). An
  old export without it counts as 13. Example: RingOfFireBurst (0 / 1 / 2) lies under bloons and spike piles.
- **One pop effect per bloon and frame** (PopEffect.PreDegrade 58.2 @0x18135da30, `lastEffect`), at the bloon's Position; the layers that go within
  one hit show none. Captures: splashes = bloons that broke (10 of 10, 6 of 6). Ours made one per layer, 4 units low.
- **Projectile outlines.** 206 of 221 mesh projectiles (missiles, grenades, potions, shurikens, crates, the undead blimps) had none: export_model.py now
  writes hull.bin (normal, rgb, width; the rules of export_animated.py: SimpleUnlitOutline 0.7 x vertex alpha x _OutlineColor.a, the 3DMoabOutline
  material past the submeshes _OutlineThickness), render3d.rs `draw_hulls` draws it before the parts. Needs export_projectiles.py rerun (its signature is 2).
- **Sub-towers without a turret** (Phoenix, Marine, Sun Avatar minis, Spirit, Beast pets, Ball of Light) are stored as the "stand" and were drawn facing
  up for ever; they turn with the tower's rotation now (vis_look_t5_08: the Phoenix along its flight).
- **An effect's particles turn with it.** Prewarmed local-space particles were made before the effect's rotation was set and stayed behind: the Druid 3-0-0
  tornado was seen end-on (vis_look_t3_10 label 300). particles.rs `turn`.
- **Riptide's split wave** starts at its parent's scale (ScaleProjectileOverTime's instance baseScale @+0x88, set by CreateBonusProjectile), not the model's 20.
- **Line shots' beams** (LineProjectileEmission.Emit 58.2 @0x180f342f0): displayPath at the middle of the line, turned along it, z scaled by length /
  displayLength, for displayLifetime seconds: Desperado x5x, Sniper Paragon laser, Wizard Paragon drain, Adora's Ball of Light. Data `line_fx.beam_fx`.
- **MOAB Takedown** (Process @0x180ff3440, Collide @0x180ff2a40, SetTarget @0x180ff3b80): the caught blimp's display is carried along at its offset; the
  portal `displayAtEjectId` stands at the rope's start until the hook ends.
- **Also shown now:** Fan Club leader's model, hand blur and plasma shots (MonkeyFanClub Mutator.Mutate @0x18117bad0), the Great White's thrash splash and
  retreat (@0x18102d5f0, @0x18102d440), the Bomb Paragon's repeated blast, the Tack Paragon's eruption glow (@0x181163330).
- **Evidence for the pool's range (simulation, not done):** vis_look_t5_18: the Mermonkey 0-0-5's trance ring on land in the 5-0-0's pool measures 45
  units in the real picture, 36 in ours; 38 x 1.3 = 49 against 38.
- **Press picture (vis_press_battle, label 600 = our step 613):** render with RRBTD6_PLAY_LEAD 90 or more and the "Water Bloon" pop effect enabled.
- **An attack's models stand at the attack's offset** (AttackModel.offsetX / Y / Z, Attack.Initialise 58.2 @0x1810d8430, UpdatePositionFromParent
  @0x181378d80): y towards the tower's front, x mirrored in our model frame, turned with the tower only on a base that turns (Brickell's boat). Captured:
  vis_look_t3_18's eight tentacles, 0.1 exact. Ours stacked them all on the tower's middle. (The game's y points down, ours and Unity's z up.)
- **The Navarch's six deck guns** (NavarchGuns) were never drawn: a Paragon's own attack models are now in attack.json under "paragon"
  (build_display_plan.py `paragon_attack_displays`; tower_models step).
- **Path marks of the selected tower** (Game::path_marks): Ace patterns 30 dots, Centered also its point, the Heli's locked spot, the
  Bloonscrapper's patrol (12 apart from 18 in, one more every 0.05 s). Needs effects/PatrolPointLineMarker (pending_models step).
  Gameplay gap seen: the Heli Pilot's own Patrol Points target mode (PatrolPointsSettingModel, 64 tiers) isn't in ours at all.
- **Pickup texts** keep 50 below the map's top edge (CreateText @0x180fd4af0): vis_look_t5_09's "+$70" starts at 66, not at the farm's 90.
- BonusLivesPerRound (Monkey Wall Street) shows no text in the game although its model names one.
- **Merged Beast Handlers' dots** (BeastHandlerLeash.StartDraw 58.2 @0x1810276c0 while it is the selected tower, DrawContributions @0x181022080,
  PlotPointsBetweenTowers @0x181025ba0, WrappedMovement.Process @0x18137a2b0; Game::beast_lines): BeastLineMarkerIn from every handler merged into it (and
  theirs, the same beast), BeastLineMarkerOut to each it gave a beast; 10 in from both ends, 6 apart, 15 a second, 10 above the ground line.
- **Darkshift's ring** (RepositionTowerInput.EnterInputMode @0x180e0c2f0): placementZoneAsset at the tower, scale = its Attack.range / 40; the
  jump is limited to that range too (GetCustomInputData @0x181159b80, P-DARKSHIFTRANGE; ours took the picture's 40).
- **The red mark** (displayInvalid, SelectPointInput.Update @0x180e10b10) replaces the target mark while the cursor is on a spot it can't take.
- **The Sentry Expert's box** wears its sentry's type (CreateTypedTower.DetermineTowerTypeAndUpdateDisplay @0x180fd7260; `typed_displays`).
- **Slider scenes, checked 2026-12-24 22:15:** press_battle label 600 = step 613 lines up in a 50 % overlay (mean difference 5.37; single flames differ, they are
  random). slider_meadow can't: its simulation differs from roundTime 21.
- **The bird's mark** (StartDraw again; Game::bird_mark): TargetBirdGreen, turned 180, at GetDestinationPathSegment's point while its handler is selected.
- **Still missing:** the bird mark while its spot is picked (TargetBirdRed), the Sniper Paragon's aim beam, NoGrabFx-*, CashUpExtra, MagusTextFloat, CountDown,
  BeastBuffedTextFloat, the Magus graveyard's displays, SelectedTowerMarker, AmmoVFXOnTower.
- **Pixel comparison (2026-12-25):** how both sides are brought to the same moment, the particle engine and the texture sizes: unity-particles.md.
  tools/rec/visual_bench.py makes the scenes, our pictures and the table. Our picture belongs to the sim step in the VT line's last field, not the shot's name.
- **Every display turns in steps of 1/3 degree** (RotationCache.GetRotation 58.2 @0x181878580: yaw = 180 - rotation, wrapped, x 3, cut; 171 of 171 display nodes):
  game::shown_yaw.
- **A shot's rotation** (Game::spin_heading): Rotate.Process adds angle / 60 a frame to the rotation it was made with (ours started at 0 and turned the other way);
  TrackTarget.Process, later in the list, sets the direction's unless overrideRotation (seek.keep_look). The Ninja's five seeking shurikens are a fan, not one star.
- **A shot's size on screen** (Projectile::look_scale; ScaleProjectile.Process @0x181000ca0, FadeProjectile.Process @0x180fe2920): the curve along its way; the
  last frames before its lifespan (vine roots 30 of 270).
- **Blinking** (EyesBlink.Update @0x18186e540): shut 6 frames, 300 to 699 frames from one to the next (ours was a fixed 4 s).
- Towers play their clips through PlayableAnimator, not Unity's Animator: recorder VL lines (path, state, clip, seconds), VS for PlayableAnimatorSimple.
- **Between two steps the game moves its displays on** (UnityDisplayNode.SetPosition @0x18187eec0): shown = place + speed x the time left over
  (InGame.stepTarget / 60, TimeManager.EndSimulate). At 60 fps that is a fixed part of a step per match (0.22 and 0.62 in two runs), up to 1.3 units for a
  Ceramic; above 60 fps it is what makes movement smooth. Ours: renderer/src/glide.rs (bloons, shots, aircraft; not orbiting glaives). The recorder pins it to 0 for picture scenes.
  The rule, complete: shown = pos + v x left (v from the frame before). In a frame with n > 0 steps, after that: same place as at the last step (squared
  distance < 1e-10): v = 0; else new v = (pos - last pos) x 60 / n, but 0 when the old v isn't 0 and |new^2 - old^2| > 2 old^2 or new . old < 0 (a jump or a
  turn back). Scene.PresentModels @0x181879930 asks for it; previews (placing, input modes) don't.
- **Pine trees stood still on 8 maps** (50 trees, Monkey Meadow too): their renderer lists one bone more than the mesh uses, and map_motion.rs dropped them.
- **Recorder, picture scenes** (SimRecorder.cs `Visual`; fields visual_seed, full_textures, event_fire / event_hit / event_from / event_tail): the simulation stands
  still until the towers' models are loaded (2 s), then every particle system, animator and clip player starts again at one tick (`# visual_restart`), the
  shaders' clock at 100 s (VC lines), stepTarget 0. Two real runs: every display at the same place; 91 to 94 % of the pixels the same, 0.1 to 0.3 % off by
  more than 32 (one run was a tick off, fixed since). It was 84 to 89 % before. Build it with NO_INSTALL=1: build.sh installs into the game otherwise.
- **First table** (vz_battle, 7 shots, playing field, ours against the real one): same 90 to 93 %, off by more than 32: 1.8 to 3.6 %. Left: the Inferno Ring's
  flames, pop marks, capes (their own clip players inside the tower, not exported), the Wizard's fire, the real cursor in the picture.
- **Simulation.unsyncedRandom** (a second BufferedRandom on the match's seed; Game::look_draw) decides how things look, so it can be exact: a pop mark draws
  size 0.9 - 0.2 r, then angle 360 r (PopEffect.CreateEffect @0x18135d600; 14 of 14 captured marks are neighbouring draws). Its other callers (16, by their
  calls in GameAssembly): Bloon.Damage / DepleteProjectile (SparkHit), CreateEffectOnExhausted / OnExpire / OnExhaustFraction / OnAbility and
  ToggleEffectWhileAbilityActive (each only with randomRotation), BigSqueezeFortifiedEffect, Wander, SpiritOfTheForest.AddObjectAtPosition,
  CreateSoundOnTowerPlace. Done: pops, SparkHit, exhaust and expire effects (`exhaust_turned`, `expire_turned`, game_data 164: 11 explosions of bombs and
  missiles, upright in ours before). Not yet: the abilities' and fraction effects, Wander, the vines, so after one of those the marks differ from the real ones.
- **Lightning** (CreateLightningEffect @0x180fc7a70) draws Next(0, 2) for its bolt, before the hit's own draws (Lightning.Process @0x180ff06d0): the third of each
  length's three displays never shows (HeMan's marks are four draws apart, and every bolt is the one the draw says).
- **Heroes' captures start at another draw** than ours (`off` = real index - ours, first picture on, constant per hero in 50 skin captures, towers of it alike):
  -1 for Brickell, Churchill, Corvus, Ezili, Geraldo, Gwendolin, Pat, Psi, Quincy, Sauda; Rosalia 0, Etienne +1, Adora and Obyn +3, DanD +5. Not explained
  (the recorder places them, then Hero.UpgradeToLevel); so their pop marks' size and angle differ in those pictures. Later steps, also open: Spirit Walk +2,
  Rosalia and Churchill grow with their shots. CreateEffectOnAbility.randomRotation (only Glue Strike / Glue Storm's radial) isn't exported.
- **Clip players inside a tower** (PlayableAnimatorSimple on a rig of its own: capes, scarves, hair, coats, flags; 512 prefabs): each runs its clip on its own
  clock from the display's birth, on top of the body's pose. export_inner_clips.py writes them (inner.json, inner_anchor.bin, inner<k>/; step anim_states 6),
  anim.rs `Inner` draws body matrix x inner pose. Ours had them stand still.
  Particle systems on such a rig go with its clip too (inner<k>/attach.bin, step anim_states 14): the flames on Circus Gwendolin's hat bells hung
  7 pixels beside them. The same nodes: Galaxili, SmudgeCatt, the Druid's Avatar of Wrath.
- **Summoned flyers come from the display factory** (Drone Swarm, any sub-tower that flies): real skin_Etienne_*_abilities, no drone in the step after the
  cast, there 2 steps later. Ours drew them at once (`RRBTD6_NO_AIRLOAD`): Book Wyrm's "extra wings", ET'n's "extra domes".
- **Untranslated shaders drew their noise texture as the picture**: NinjaKiwi/BTD6/CircusGunFire (Circus Gwendolin's gun) and /Flame (Joan of Arc's
  head), export_animated.ANIM_TRANSLATED. Still untranslated, looks unchecked: LitTransparentScroll (Portable Lake), ScrollingCutOut (EnergyNetTrap).
- **The vis_* pictures of 2026-12-15** were taken with Half textures, map decorations off and the Water Bloon pop effect worn: draw them with VB_HALF=1,
  VB_DECORATIONS=1, RRBTD6_TROPHIES=BloonsAllBloonsPopsWaterbloon. A picture without a `VT` line is of step frame + first - count (no +1).
- **Cracked bloons** (Bloon.UpdateDisplay @0x1812f5830): the last of damageDisplayStates whose share of health isn't below the bloon's (`damage_displays`).
  Ceramics and lead never cracked in ours where they are drawn as sprites.
- **Effects under the bloons were one step late** (and a new one missed its first picture): main.rs moved the effects after it had drawn that layer. Found because
  the ages in RRBTD6_FXDUMP were the real ones while the picture's were not; the whole block now runs before the layer.
- **A clip of n sixtieths has ended at its n-th step** (Unity adds 0.016666668 s): the Ninja's AttackIdle held its last pose one step too long.

### 2026-12-25 morning: what the battle pair still showed
- **The real game shows a new effect a frame late the first time** (its prefab is still loading): the Wall of Fire's exit burst is missing in shot 300, there in 301;
  the second time (570) it is there at once. First wall 3 frames, a wall when the pool has no free one 1 frame. Not a fault of ours; compare later uses.
- **Pictures repeat byte for byte between launches** (vz_battle_a 300, 450, 466, 470), but not between the first and second scene of one launch.
- **Three draws of the unsynced generator per pop:** the sound (PopEffect.PlayPopSound 58.2 @0x18135d860, Next(4)), then size and angle. Every CreateSoundOn...
  behaviour that picks a sound draws one, before AudioLimiterManager looks for room; Upgrade, Sell, Attached, EndOfRound and Pickup don't. The recorder writes each
  draw with `unsynced_log` ("RU kind value @callers"), ours with RRBTD6_LOOK_LOG.
- **Outlines write depth:** flames behind a tower stop at its outline (Inferno Ring); ours were painted over it. anim.rs `outline_depth`.
- **A black line along the map's top and bottom edge** (ours): the map border was switched on by a terrain that ends under the shop panel.
- Open: the HUD's cash and round numbers are 2 % wider in the real game (pitch 27.2 against 26.6 px); the title "Round" is the same.
- **Shader literals had six decimals:** the exported GLSL came from a disassembly that prints 1/289 as 0.003460, so every noise made with it was another
  noise (the flames of Wall of Fire, Inferno Ring's gun: Shader Graphs/Molotov). dxbc_disasm prints them exactly now (`exact`), exact_shaders.py upgrades existing
  exports in setup's finish step. The same step's rebuild wiped the custom vertex streams from two _uvzw variants (Molotov, ParticleGlow).
- **Attack-ready idle to idle fades for 0.2 s** (SetUpHighQualityAnimator 58.2 @0x181871fe0, PlayableAnimator.Play @0x181874d20 / Update @0x1818762f0): only
  between the idles, the target goes on from where it was left. Ours mixes vertices, not joints.
- **One pop sound per hit bloon**, none for the layers popped through; no mark where DamageModel.createPopEffect is off (Druid's vines, which play one of four
  sounds as they end). With that, ours draws from the unsynced generator as the real game in every step of vz_battle_a up to 640, the vines apart.
- **Lasting effects (a tower's own, the map's) were two steps behind** the picture; the recorder writes particle times before the frame's own update.
- **Pop marks pass the EffectAreaLimiter** (they are throwaway effects, PopEffect.CreateEffect @0x18135d600; `area_free`): vz_battle_a 450 made 90 and shows 13
  (1.52 -> 1.01 % of pixels >32). RRBTD6_NO_POPLIMIT.
- **Uneven scale of particle systems** (365 names in the export): a billboard's sides both go by X (Inferno Ring's centre flame, 19.4 x 25.1 x 17.2, square and equal
  in the picture). Mesh particles: the full scale, along the system's axes after the particle's turn (picked by picture, not read from code: vz_battle_a 600
  0.71 -> 0.54 % of pixels >32, round the Wizard 7.7 -> 1.5; best of four ways in all seven shots). Mesh particles without a 3D turn: not measured.
- **The Wall of Fire's first step is right in ours** (at the hand at 339, in place at 340, as recorded). vz_battle_a 300 differs only because the real game shows
  WallOfFireExit a step late the first time it is used; at the second change (570) both show it in the same step. In our effects dump `U <step>` CLOSES a step's lines.
- **Edge smoothing is mirrored top to bottom in the real game** (Unity draws into a target, stored upside down): 40 edges of vz_battle_a 600 fit the mirrored
  4-sample pattern (misfit 1.1, plain 4.0), ours drawn to the window the plain one. The world drawn into our own 4x target has the mirrored one:
  RRBTD6_WORLD_RT=1, off by default until its cost is measured. Bench of the 27 towers at 000: 29 -> 131 of 213 pictures within 0.3 % (with the pop marks,
  the flames' size and the mouse kept out).
- **The offscreen view was copied with its own alpha** (render_scale other than 1 without sharpening): glows came out too dim. Now an opaque copy.
- **Pictures of a replayed recording keep this window's mouse out** (it steered the Heli and the Dartlings).

### 2026-12-25: the score for the tower alone, and what it found

- **`tools/rec/visual_area.py`** scores only what isn't map (tower, shots, effects, bloons), ours against the real run and the real run against a second one.
  The whole-screen share hid most of it: lone towers are 0.2 to 2 % off on the screen, 3 to 44 % of their own area.
- **Two launches of the real game** (200 distinct pairs): 133 with the map clock equal, 89 of them identical and 34 off only in a few faint map pixels;
  67 with the clock a step apart, where all that idles differs. At an equal clock only effects appear a step early or late.
- **First use:** the simulation has the shot, the picture object comes 1 to 4 steps later (vb_NinjaMonkey_000 steps 12, 13; vb_MortarMonkey_000's explosion
  34, 35). Both launches show it. `visual_area.py` leaves those pictures out, before the scene's first visible shot only.
- **Billboards aligned Local** lie in their system's plane (763 of 763 real quads of ParagonFlash and BallPulse; 44 late pictures better, 22 worse,
  the worse ones by age, not by place). World ones: no picture has one; still towards the camera.
- **RotateDisplayModel** (@0x1804ee020): the angle counts from Start and takes the grandparent's yaw off: 12 degrees a step at any heading.
- **Prefab roots:** the root's own place and turn never show, the display stands at its entity (HeliPad: y 0 in the recording, 1.5 in the prefab;
  TrueSunGodBase: plain heading in the recording, turned 180 in the prefab). `ROOTED_MODELS` in extract_all.py. Worst: 36 Desperado crosspaths (`*-Desperado Variant`) and Silas
  from level 3 stood backwards (their Generated prefabs' roots are turned 180; the plain tiers' are not: z -12.5..14.6 against -14.6..12.5).
  Tiers come from `Assets/Generated/Assets/...`, not from the prefab of the same name in asset_library: read roots there.
- **Display factory (why our effects ran ahead; `Factory` in particles.rs, `RRBTD6_NO_FACTORY`, lifespans in game/effect_lives.json):** `tools/rec/visual_ages.py` has ours 1 step ahead most often, 2 to 4 for first uses.
  Factory.CreateAsync (@0x18186e8f0) hands over a pooled object in the call itself; otherwise FindAndSetupPrototypeAsync (@0x18186ef20) takes the
  loaded prefab's finished handle, whose callback comes an update later, or loads it (InstantiateAsync). Measured in vb_* scenes: from the pool 0 steps
  (Skywarden's arrows, second shot on), a new copy while the first is still in use 1 (Mortar's second explosion), a first use 2 (most), 3 to 4 (Wizard).
  An object goes back to the pool when its entity ends, not when its particles do. DecayPools (@0x18186ec50): destroyed after 600 steps in the pool.
  Projectiles' own pictures: see "A shot's display" below.
- **Buccaneer's hull** stood 180 degrees off after its first shot (additionalRotation subtracted on the display; `RRBTD6_NO_HULLSIDE`).
- **Heli rotor:** since e2e722f6e a constant 30 degrees (mod 90) off at eight steps: the recorder's hold before the
  visual restart, in which the real rotor turns on. Only the bench corrects it (`SPIN` in visual_bench.py).

### 2026-12-25, after the first v25 scores (pictures vb_*, 58.2)

- **Bodies show the tower's Rotation** (yaw = 180 - Rotation, 271 of 271 samples), not the angle of the newest target: `facing` in main.rs draws
  `game_rot`. Against 722,099 recorded frames (Mac, one-tower recordings) `game_rot` is right in 99.31 %, the old `angle` in 96.87 %
  (Bloonscrapper 86, Ice 90, Beast Handler 93, Skywarden 94, Glue and Sub 95). Still wrong in both: Buccaneer xx5 (22 %), a tank's hull.
- **A Heli's body** shows HeliMovement's rotation, also while it shoots (it used to snap to the aim for a second).
- **First looks**: a bloon display used for the first time in a match comes one step late; the old one stays at its old place, a new child isn't
  there yet. 159 of 159 first uses, 0 of 34 later ones, whether or not a copy is free (so not the pool rule of the effects). The pop star the
  same. `FirstLooks` in main.rs, `RRBTD6_NO_FIRSTLOOK`. Not seen yet: MOAB-class first looks and damage states (same rule assumed for the class).
- **CreateEffectWhileAttacking** (@0x1810f0990): without a target the effect plays on for delayUntilExitEffect (1 s with an exit effect, else 0),
  and a new target calls the end off. The Bloonscrapper's suction ran anew with SuctionExpire at each pop; it also turns with the tower.
- An effect's object is still in use in the step its lifespan ends (second mortar explosion 120 steps after the first: a new copy, 1 step late).
- Test clock only: `restart_lasting` restarts every playing effect; the pads' lights count from the restart.

### 2026-12-25, third batch (v27; not scored yet when written)

- **A shot's display** (`ShotLoads` in main.rs, `RRBTD6_NO_SHOTLOAD`; `Particles::shot_made`): used for the first time in a match it is loaded
  first, and every shot made meanwhile is seen 2 steps later. Displays matched by name and place: 110 of 112 samples. Later shots are there at
  once (93 of 93), **also without a free copy (15 of 15)**: the effects' "a new copy comes 1 step late" does not hold for shots. Count only
  scenes whose capture has the shot's own display (`VN` lists only some): a first count over all scenes was wrong for that reason.
- **LineEffect** (Process @0x180fa23a0, UpdateEffect @0x180fa2910): with useRotateToPointer (Dartling 4xx, 5xx) the beam and its two end effects
  exist from when the tower stands until it is stunned, moved every step. EmitLine puts a line's display at 0.49 of it (@0x1843f01e0), not 0.5.
- **Beam shaders** (BeamLight, BeamLightMesh) move with _Time: pictures need `RRBTD6_SHADER_TIME`. In a capture with a visual seed that clock restarts at 100 s, so visual_bench.py takes it from `VC`, not `VT` (it did until v29: Ray of Doom's glow stood 0.36 of its length off).
- **EffectModel.useTransformPosition**: the effect stands at the projectile, not at the bloon (`contact_own`; Glue, ExplosionLarge / XL).
- **Shots of rotation 0** (ZeroRotationModel, ProjectileZeroRotationModel): `zero_rot`, `RRBTD6_NO_ZEROROT`.
- **Sprites in effects** were cut to their packed rect; the pivot belongs to the full m_Rect (98 effects, particles 30).
- Bench only: a tower made upgraded in a replay kept its placement clip; the real ones never show it (60 of 62, not the Beast Handler).
  That spoilt most tier 5 bodies' scores up to v26.
- Dumps up to v25 wrote back-pass effects' lines one step early. One step's difference at an effect's first use in a scene (0, 1 or 2 in the
  real game) is load time: left alone.

### 2026-12-25 evening: v28 to v32

Average area difference (visual_area.py, before the ability buttons were masked): tier 5 v27 14.30, v28 15.86, v29 11.87 %; tier 0 v27 5.67, v29 5.50 %.
Each of v28's changes off, nine scenes on v29 (7.13): animation player 11.92, draw order 11.01, camera-facing sprites 7.62, first-load timing 7.13.

- **Display order** (Scene.PresentModels @0x181879930): a shot's display has the sorting order -32767 + 20 x its entity's number (mod 3277), effects 0:
  a newer shot lies over an older one.
- **Shots and particle systems share one order inside a layer** (2026-12-27, real vqd_Blastapopoulos 1029: layer 14, True Sun God's newer blasts over the
  temple's arcane ones): each shot first lets the systems with a lower key be drawn (`Particles::draw_under(shot_key)`), the keys gathered once a frame.
- **maxParticleSize is a share of the map view's width** (3:2, 301.4 units across), for every billboard mode, with no factor √2: the Tack Paragon's ring (size 160, limit 0.5) is drawn 1.0567 times larger than with the height's limit (measured 150.1, expected 150.7), and Lych's drain rings (460, 500; limit 2 = 603) are whole.
- **Averaging all pictures of a set** (real mean against ours) takes the random particles out and shows steady faults only: Vortex' clouds, the missing glow below.
- **A display used before** (the game's pool) keeps its animated scales: True Sun God's blast has its wide glow in its first picture unless its display was made for it (99 of 100 pictures against 0 of 4). `ShotLoads::made`.
  Which one (58.2, 2026-12-29): `Factory.pool` is a stack per name. Tidy (@0x18186f660) walks the displays in use from the newest to the oldest, so the oldest
  shot of a step is put back last and CreateAsync takes it first. Ours kept one leftover age per name, chosen by a HashMap's order: the glow changed from run
  to run (vq5_Vortex 2700, vq5_Lych 4170: 7.9 and 11.0 % of the pixels off in two builds). `ShotLoads::free`.
- **Effect texts** ('Immune', TextFloatGeneric) are renderers in the shots' sorting layer at order 0: a shot covers them or not by its own order (vq_Dreadbloon_elite 595, 1195). Exported as the text's `layer`/`order`.
- **Turned child under an uneven scale** is sheared (full matrices for effect sprites and meshes): VortexAmbientMapFx, LegendOfTheNightFX, TheAntiBloonSacrificeFX.
- **OffsetTowardsCamera in a boss' rig** (`toward` in rig.json): Bloonarius' entrance fog stands 50 nearer the camera and covers him. A boss'
  see-through mesh parts (Cloud02, WindBoost, Molotov eyes) are sorted by distance among the particle systems of layer Default.
- **Crossfades**: an exit-time transition of an effect's Animator crosses for its duration (`fade`); a GameObject is on while either state has it
  on (real vq_Lych_elite 654: the tombstone's ring).
- **Mesh particles aligned to their velocity** (align 4: only Phayze's charge trail and the butterflies): Z along it, X level (real vqd_Phayze 1134).
- **Sub-emitters from the display's own space into the world** start where the parent's particle is in the world (Blastapopoulos' skull rocks, elite
  Vortex, DartTimeMatrixFX: they rose at the map's centre). `Lightning` and `VFX/Butterfly` write colour only (ColorMask RGB): no alpha darkening.
- **Lightning bolts** (CreateLightningEffect.CreateEffect @0x180fc7a70): up to 20 units a small one, up to 50 a medium one, else a large one, one of three each at random; halfway between the ends, at the shot's Position.z, stretched by distance / displayLengths (17.96, 50, 85.19 for the Druid), layer ProjectilesOverBloons at order 0. None of them was exported on a fresh install: `plan_catalog_displays.py` ran before game.json was there; `export_tower_assets.py` runs it now.
- **Final Strike** (Sub paragon): `CountDown` over the tower each second with its tick, the launch sound at missileLaunchTime.
- **Temple round cash**: each PerRoundCashBonusTowerModel shows its own amount with its own assetId (a Sun God: up to three `CashUpExtra`, not one summed `CashUp`).
- **Phayze's portal**: a new one at each skull (ChangeBloonSpawn @0x18131d1e0 removes the old behaviour, whose OnDestroy plays portalExpiryEffect); the last closes as the body goes; height 2.
- **Heights**: a tower on a Flagship's deck and a hero a temple has raised (heroOverlapYAdjustment 7, P-HEROLIFT) show at their own spot on the screen, only nearer the camera. MonkeyTempleModel.heroEffectModel is never read by the game; transformationEffect / theAntiBloonSacrificeEffect / legendOfTheNightSacrificeEffect belong to the knowledge "There Can Be Only One" (checkForThereCanOnlyBeOne), whose rule isn't built.
- **Object space in shaders**: a boss' vertices reach the translated shaders posed in the world, so `unity_WorldToObject` was the identity. Three pixel shaders read it: Lych's Dissolve (spawn; alpha by the body's own height against `_Swipe`: the body stayed invisible for the clip's 3 s) and Phayze's two CamoDown ones (his circuit pattern: plain grey instead of black). Now each part's own inverse (`object` in meta.json: a skinned mesh's root bone, taken without its scale).
- **Material curves of a swapped-in material** (Lych's `_Swipe`) were dropped by export_boss_rig.py: only the resting materials' property names were known.
- **Bloons a boss throws** (MoveWithAnimator.Process @0x181359cc0) are drawn at their flight's height (over the boss, up to 235) and with the curve's scale (display scale +0x1fc, 1 once down).
- **RRBTD6_PLAY_REC** plays the recording's `# tability`, `# upgrade`, `# merge` and `# geraldo` lines in the drawn steps too (before, ability scenes showed no ability).
- **Never drawn until now** (found by listing every prefab the models name that has no data here): CreateEffectOnGeraldoItemModel (9 items: `use_fx`), the "+n" of BonusLivesPerRound / LifeRegen / Healthy Bananas (`lives_fx`), Rejuv Potion's text, Benjamin's own cash text (`round_cash_fx`), the beasts' "Buffed" (UpdatePowerMutator @0x1810284a0). Still open: PetRabbitMerge's BunnyTransform (our rabbits merge at once, the game's walk together first), BankDeposits' CashDeposit and EmergencyUnlock's buff (Monkey Knowledge), SkeletorCashUp.
- **Monkey Fan Club**: otherDisplayModel (the cloud) only on the other fans, not on the leader.
- Method: compare effect names per scene (real `VP`/`VN` roots against our dump's `M` lines): it finds what is never drawn at all, which a percentage hides.
- **CreateEffectOnExhaustFraction's time** is a share of the AgeModel's lifespan, as for its projectiles: the Ultra-Juggernaut's two clouds come together
  at its end (real vq_Dreadbloon_elite 354).
- Not faults: the boss bar's Animators (skulls, rock edge) run 1.54 times as fast in the captures, as they take unscaled time and the pictures hold the
  game up (`VT` columns 5 and 7); a boss' first load is up to 14 steps late (`display:<name>` in <capture>.waits.json, scratch tool bwait.py).
- **DisplayModel.positionOffset** decodes as `?None@2`, `?None@3`, `positionOffset` (x, y, z). Only Arctic Wind's snow has one; it and its effects are
  scaled by range / displayRadius (2x at range 40). GlaiveLordGlaiveOrbit: the sprite hangs 4 above its display.
- **ScaleProjectile.Process** (@0x181000ca0) reads its mover's progress: before the mover in the behaviour list it has the last step's (`look_now`;
  Spike Factory 0-5-0's sizes exact).
- **AnimateOnBeastHandler.SetUpAttack** (@0x180dab0f0): the pet's attack sets its Handler's state min + n % (max - min + 1) and turns it to the pet
  (`handler_states`, `RRBTD6_NO_HANDLERTURN`; the step is lost during Placement).
- **RotateToMiddleOfTargets** turns only the display: a Robo Monkey's body stands between its arms' targets (258 with both arms at 250).
- **AttackIdle after Placement**: any throw in the last 2 s counts, also one whose own pose was swallowed.
- **A Bloonscrapper banks** (`HoverState.tilt`): it was worked out but never drawn. Circling and flying sub-towers are drawn at height 250.
- **Mermonkey tentacles 2 to 8** have an AnimatorOverrideController: their entry clip is TentacleRespawnN (`entry_of`, export_animated.py).
- **Effect Animators** (`clip`) are one update ahead of the effect's particle systems, in a newly made object only (2026-12-26) (all four Mortar shells and muzzle flashes; the only effects
  with clips in the captures).
- **Mesh parts of effects** had their picture upside down (a Mortar shell was red instead of grey).
- **Two shadows**: 11 Dart Monkey tiers (3xx+) and every Geraldo have two shadow sprites; the export kept the first. meta.json `shadows`.
- Bench: first loads are taken system by system, only for shots' effects (`<name>.waits.json`); prewarmed systems get their step after a restart;
  scenes that start at step 39 are restarted too; the ability buttons are masked (they still slide in while the first shots fly).
  A flash from a throw before the recording starts (Mortar 0-5-0's first picture) can't be there in ours.
- **A display's scale counts twice for its pulsing sprite**: UnityDisplayNode.set_Scale (@0x181880c30) also makes it the RootScale of the display's
  first CustomScaleAnimator (Awake: `customScaleAnimator`). True Sun God's glow: radius 55.2 measured, 36.0 x 1.528. `twice` in sorting.json; effects in `pose`.
- **Glue Storm's hose** (the ability's attack display) is always there, turned as the tower, not only during the ability.
- **Prewarmed systems** are a step behind the others only in the object of their prefab's first load; in later ones they are level (`loaded` in `spawn`).
- **The two beam shaders** (Ray of Doom; Plasma Accelerator, sentry beam, Sniper paragon's aim) were translated from the variant without keywords, whose
  alpha is 1. Their materials have _SURFACE_TYPE_TRANSPARENT: alpha = (u(1-u) - _EdgeClip) x 10 + glow, soft sides. The other translated shaders with
  alpha 1 (Cloud1, Ethereal, FireballCore, PhayzeCamoDownURP, Swirl, WaterPanning) have no such surface switch.
- Tack 0-5-0's first blades turn 18 degrees (one step) behind ours: their display's load took 3 steps, not 2. Load time, left alone.
- **Clips step by step** (every tower body's clip and time, 852 shots against VL lines): attack clips were right to the step. Wrong were:
  the drop-in one step early in every tower and the idle before the first throw one step late (both at 0 the step after the placement); throws
  during the drop-in played on after it (they are lost); idle loops took their length, not a step more (Alchemist 119 steps every 120, Moab
  Mauler 44 every 45, Inferno Ring 17.5 every 18.5, the left-over kept); the Beast Handler's IdleBirdGo / IdleBirdCome (states 8, 9) broke the drop-in.
- GetCurrentAnimationTime is the time modulo the length: an ended clip's last step reads 0 there, its pose is the last.
- Ultra Juggernaut's 12 small balls start at a random turn (CustomRotationAnimator.randomizeAngle): no exact picture possible.

### 2026-12-25 evening: turns, by table (rotation of every display against the real `.fx`)

- **Self-spinning shots turned the wrong way** (boomerangs, glaives, shurikens, golden blades, the Glaive Lord's orbit): Rotate adds
  angle / 60 to the game's rotation, and a display's yaw is 180 - that rotation. Heading = made + spin x age (it was minus). Real
  vb_BoomerangMonkey_000: yaw 34, 58, 82 at ages 6, 7, 8.
- **A shot's end:** Projectile.Expire (58.2 @0x180fb1d20) runs every behaviour's Expired, then always Exhausted (@0x180fb1b00). So exhaust sounds and
  effects come at a time-out too, and expire sounds not for a spent shot. The sound's draw comes after the effect's: with it missing every
  later random turn was another one (vb_MortarMonkey_000's second explosion 169 degrees off).
- **A resting shot's own effect** has the shot's rotation (Lightning Rod, acid puddle: the tower's at the throw), 180 only where that is 0.
- **Potions and caltrops** (ArriveAtTarget without rotateToTarget) keep the rotation of their throw, not the way they fly.
- **alwaysIgnoreParentRotation** (Mermonkey's tentacles; RotateToTargetAttackOffset.Process 58.2 @0x181110d20): back at the starting rotation every step;
  turned to the target in the step of the throw only.
- **World-space emitters** give birth along the way they came in the step (Mortar shell's smoke: 9 puffs evenly apart, 1.5 steps each).
- **The offscreen picture had a 16-bit depth buffer** over 12000 units (steps of 0.18): the Mortar's hat stripe and grass tufts flickered
  through. 24 bits now (vendor/miniquad gl.rs).
- **useTransformPosition** effects and the shots they make stand where the shot was before the step's move (`shot.prev`): Glue 050 / 500, Bomb 005, Tack 500.
- **Bloonscrapper x-x-5's hover** plays VehicleAttack from its last throw, not on the global clock.
- **The tentacles' clips** (`VA` lines: Unity's own Animators are recorded). Controller TentacleBase: Respawn, idle over and over; a throw: Submerge at
  speed 2, Submerged at 0.75, Respawn; no fades, left-over time carried on (`AnimModel::tentacle_pose`). They had only idled.
- **AttackIdle needs a running round** (SetAttackReadyParam @0x181526180) and a state set in the last 2 s whose index lies in the model's
  `animationStates` (SetState @0x1815264c0): a throw or an ability, not the placement (`placementConfigs`: Mortar and Mermonkey 000 idle plainly
  after it). A Mermonkey the recorder places as xx5 stands in AttackIdle after its drop-in though no weapon fired: what set it is not known; it
  can't happen in play (every tower is placed as 000).

### 2026-12-26: marks, built-in meshes, the real clock

- **Shape scaling**: a system with scalingMode Shape scales its emitter's shape alone, not its particles. (Towers, bloons, pets, maps only: see "Scaling, solid particles, sorting groups" below.)
- **Flat particles turn in 3D** (a billboard's rotation is about the view, a mesh or horizontal one's about its own axes); plane bodies pitch before they bank.
- **SortingGroup**: a prefab whose root has a `LodGroup` with dontAddSortingGroup off gets one (VERIFIED-DECOMP 58.2 @0x181870b60): its renderers draw
  as one, at the root's order. `sorting_group` in effect.json. RRBTD6_NO_SORTGROUP.
  To everything outside, all of it is on the group's own layer: Default, order 0 (orderInLayer is 0 in all 315; per-shot orders reach only the renderers,
  UnityDisplayNode.set_SortingOrder @0x181880d60). Real vqd_Phayze 1410: the golden plane's smoke (Projectiles) under the portal (Ground).
- **Pops** (layer 13, order 0) go under the shots of OverlayEffects: bananas, golden homing missiles, sun and arcane blasts.
- **Map grass (queue 1967 to 1988) lies under the towers' ground shadow** (1999, ZTest Always).
- **useUnscaledTime**: 219 of 10681 particle systems run by the real clock, not the game's speed (Super Monkey 0-0-5's hand blurs). `unscaled` in the
  export; the bench takes 0.01 s a step (`RRBTD6_REAL_DT`), what the captures had.
- **Velocity over lifetime of a world-space system** turns with its emitter's node as it is now, not with its rest pose (Desperado 5-0-0's revolvers).
- **A display's sorting layer** comes from its sprites and meshes; its particle systems have their own (the acid puddle lies under the bloons).
- **Built-in meshes** (Plane, Sphere, Quad of "unity default resources") were left out of models and projectiles: the fire on Desperado x-x-5's coat
  (15 models), Rogue Wave's balls of water, Root of All Nature's thorn. `mesh_object` in export_model.py. Maps still leave them out: unchecked.
- **Marks on bloons** the simulation keeps apart from its effects list were never drawn, nor their pictures exported: Galvanised, Chilled and Windlash
  1 to 3, PsiBase, SniperStun (Cripple / Maim MOAB), BenjaminTrojan, BenjaminSyphon, CamoBlock, MonkeySubRadiation, RimeOverlay (`state_overlay`,
  `Bloon::stage_overlays`; 148 more prefabs in plan_overlays.py). An overlay prefab's particle systems play too (`overlay_fx`). Still missing:
  VortexBloonSpeedBuff, SheriffDynamiteOverlay, KineticChargeDisplay.
- **Carrier planes' shots** (Buccaneer 4xx+) fly at 250 + the height of the shot that launched the plane (P-FIGHTERZ, simulation; every P line of three
  recordings: 251, 251, 253.5). At 0 they flickered in the ground.
- **An effect's Animators are one update ahead only in a new object**; a used one's are level with its particles (Mortar 0-5-0, shot 120).
- **Stepped keys** (m_IsActive, colours) came a frame late where the key time rounds up to float32 (20 / 60): KEY_MARGIN in mecanim_clip.py.
- **The third-of-a-degree table** (`shown_yaw`): the margin was 1e-3, which put the Alchemist's -71.33328 a step on; 1e-4. Every tower body of the
  bench now has the real yaw, at step shot + 39.

### 2026-12-26, later: births, nested Animators, order of solid shots

- **Births along the way** hold for every world-space emitter: a particle born part of a step ago starts where the display AND its node were then
  (`emit_step`'s `went`). A step as long as the cycle emits the whole cycle. Prewarm: see unity-particles.md; a new match starts them again.
- **A new copy** of an effect is there at once, like a shot's (19 of 19 in the vb_* captures; "1 step late" above came from comparing ages only),
  and shows its first step at ages 0 and 1; a used one is a step further. Only a prefab still loading comes late.
- **New objects' scripts** (rotation, scale, frames) are an update ahead like their Animators (Ice 050's snow ring: 144.4 degrees, ours 137.8).
- **Trimmed sprites**: a sprite's `textureRect` can be smaller than its `m_Rect`; the image must be padded to the rect or it is stretched or stands
  off centre. Data exported before `full_rect_image` had 74 effects wrong (True Sun God's beams 2:1, the snow ring, the lightning ball 5 % too big), Pop's four frames up to 2 texels off
  (`export_effect_sprites.py`, misc_art 8). `next_step.sh` doesn't count extract_all.py's loop: misc_art stood at 7 already.
- **Sub-towers' models load too**: the first of a kind comes 1 to 5 steps late and its placement clip starts then (real Sentry Paragon: 3). `Particles::display_age`.
- **Nested Animators** with their own controller (all Druids' capes, Dart fan club's, Geraldo's bag, Ice's scarf, PortableLakePro) play their default
  clip from when the display was made, whatever the body does. `inner` in the export. An empty clip counts as none.
- **RotateDisplayModel** (@0x1804ee020): local yaw = start + turns x 360 x t LESS the grandparent's world yaw. A clip that sways the mount (Special
  Poperations' front rotor: 121.6 at rest, 128 in its attack) does not sway the rotor. `Turns::rotors`.
- **CustomRotationSimple** turns mesh shots too (Sticky Bombs, Rosalia's grenades, Perma-Spike's gears, plane propellers): tweens.json. On the prefab's root it
  replaces the shot's heading, its particles' with it (Village's Shuriken 72, 96, 120 at ages 3, 4, 5). A 0..360 start (Dark Champion's blades) is
  the real game's own chance: those pictures never match exactly.
- **DisplayModel.ignoreRotation**: extra displays that keep facing 180 (Mermonkey bases, Snowstorm, Superstorm cloud). `TierExtra.still`.
- **Solid shots come before the towers' shadows**: everything up to queue 2500 is one pass, by sorting layer and order; a shot's order is -32767 + 20 x id,
  a tower's 0. So the shadow (no depth test) lies on the XXL trap, and a tower covers the trap's outline. `draw_shots!(true)`.
- **A spent shot's exhaust-fraction effect** stands where the shot was before the step's move, as its other effects (Bomb 005: 3.0 back; Tack 500: 1.667).
- **A banked display has its exact yaw**, not the third-of-a-degree table's (planes, Bloonscrapper x-x-5, Etienne's drones; no Heli).
- **Clip players on a rig that isn't theirs alone.** PlayableAnimatorSimple's `animator` may be another object's (the Village flags' player
  sits on a child of `RedFlag`): its rig is that Animator's transform. A mesh shared with the body (the Phoenix wings of Wizard 050, 204
  vertices of 1750) is split by vertex: those that hang wholly from the rig play its clip (`some` in inner.json). `anim_states` 9.
- **Private data folders for tests are full of links to the shared `local_extracted`.** An exporter run in one writes through them. Copy
  each target for real first and check with realpath that nothing resolves into the shared folder (done wrong on 2026-12-26: 147 files).
- **A tower's extra displays without a mesh** (storm cloud, ink whirlpool, Arctic Wind's rings) have a yaw too: 180, or the tower's without
  ignoreRotation. Ours stood at 0 (`extra_yaw`).
- **Clips of a new copy** run on: restarting them with its systems in the second step was tried and is wrong (v41 pictures: Ice 0-5-0's snow
  0.1 to 30, Mortar 0-5-0 @49 9 to 20, Beast Handler 0-0-5, Buccaneer 5-0-0, Engineer 5-0-0 worse).
- **Tower shadows over water (open):** on Logs a tower on land has its shadow, a Mermonkey none on the water but one on its base (0.71 in the middle; the
  base is ordered -28707, before the shadow). Ours leaves the base bright, and the xx5 totem's shadow lies on the water. Not the whole ground: shd_Logs, shd_Cubism.

## Bosses (2026-12-26, `renderer/src/boss_look.rs`, `tools/assets/export_boss_rig.py`)
- Until now a boss played its idle clip only. Missing in all six families, most visible first: the death (3 to 9 s of clip, explosion, what goes when),
  the entrance, damage stages 1 to 4 (Bloonarius: other parts; the rest: other materials), attack / skull / dash clips, their effects' on and off.
- The game's boss Animator has 3 to 7 layers, each with a state of its own; "Attacks" layers are additive (reference: the clip's own first frame),
  Bloonarius' is masked to 10 nodes. An any-state transition onto itself fires every frame: a damage stage stays at its first frame (captures 2026-12-26: time 0 in every picture). Clip events `EnableObject` / `DisableObject <name>` switch the explosion, roar, trail... objects.
  Material curves: attribute = low 28 bits of crc32(property), the channel above them (4 to 7 r g b a, 8 a float).
- Exported as a rig (node tree, clips at 60 a second, controller), mixed when drawn. Idle poses equal the baked ones to 1e-5.
- Triggers: PlayAnimTrigger / AbsorbTowerBuffs triggerName, DashForwards dashAnimationName, Phayze's four camo names, Overheat animTriggerId,
  SpawnDeathAnim's two labels (death clears the step's others first). `State` = int((1 - health / max) x 5); ArmourState @0x1812f5670.
- Now also drawn: fireballs (height and size by the BlastFireball curve), magma pools, the overheat's full screen, stuns' MagmaTowerEffect, rocks and their
  crumble, Phayze's portal and its end, burnt shots, RemoveCamoDebuff. Vortex' ShieldOn: while its 6 s ReflectProjectiles runs (SetShieldAnimation @0x18137cc30). LychTowerDebuff is in the data, but PerformAction never uses it.
- Death: the pop sound (BossBloonariusDeath...) and the Pop mark come at 0 health, before the body's clip (Bloon.Degrade @0x1812e91a0: PreDegrade, then LayersExhaused).
- What a boss spawns wears its look: AddBossSkinMutator's overlay (BloonariusChildren, LychChildren), Vortex' wind on sped-up bloons (VortexBloonSpeedBuff).
- Minions: damageDisplayStates of tombstones, undead MOABs and rocks (boss_minions.json `damage_models`; an undead's share is of its health override), rigs for LychMini and the
  tombstones (TombstoneSpawn), their own particle systems (`sub_<model>`), no turning where rotateToFollowPath is off, TombstoneExpireFx when popped or rushed.
  The rocks (DreadRockBloon*) are a sprite and dust, no mesh: they were not drawn at all.
- Blastapopoulos: BlastapopoulosBurnoffFx only when a damage over time was removed (@0x18131de20), and it moves with him.
- **A boss' own overlays:** its `...Overlays` node holds `keysToGameObjects` (24 overlayTypes: glue, fire, stuns, Chilled 1 to 3, ...) to
  switched-off child groups; those types draw the group (rig.json `overlays`), not the MOAB overlay. Their nested Animators (`inner`) and turning nodes (`spin`) too.
- **Map effects:** a boss match has `<Family>TrackFx` at GetBossSpawnLocation (+0.5 up) and `<Family>AmbientMapFx` from its start
  (InGame.CheckGameType @0x180dc99d0, MapLoader.AddBossAmbientFx @0x18180db40); the map's own tagged ambient effects are off.
- **Boss bar** (`boss_hud.rs`; BossUI.Update @0x180eb9500, UpdateHealthAndShield @0x180eb8460, UpdateHeat @0x180eb8e50, Initialise @0x180ec7c60):
  unlit stars are black at 0.396; the timer only with bossRankedMode; armour bar per family (edge at width x fill - width / 2), an ethereal
  Lych's filled by its MiniLychs' health; heart grey while the boss is invulnerable; badge and text for the TowerSet immunity; with no boss out
  "Boss Appears In: n Rounds". The Diamondback's bar shows health (GetBehavior<DiamondbackBehavior>).
- The bar and the "Boss Appears In" panel each slide on one switch (VisibleState): one comes as the other goes, both leave while a tower is being placed
  (HideShowOnPlacement @0x180eb69f0). The camo mark = the boss' model isCamo now. A boss match's round label has no "/ last" (RoundDisplay.OnUpdate @0x180e34c80).
- A boss' effect systems sit on objects its clips switch on: the loader must keep those that start inactive (it dropped them all until 2026-12-26).
  The entrance cue comes one step after the bloon. Phayze: TogglePhayzeTimerEffects @0x181362e60, UpdateCamoState @0x181363200 (gain: enterCamo, loss: exitCamo).
- Dreadbloon's rocks and Lych's tombstones have no Animator: no rig, only the baked model.
- The captures' replays are exact on the Mac (5/5), but the picture bench itself lands one sniper shot otherwise on Bloonarius: compare his later bleeds by clip, not by step.
- Pictures with a boss: the dev settings' Boss Size (`boss_scale` 0.6 in local_extracted/settings.json) makes ours 0.6 of the game's; set 1.0 first.

### Carrier planes' bank and roll, rolling Juggernauts, flipbook rounding (2026-12-26)

- **Carrier planes bank and roll** (FighterMovement.Process, 58.2 @0x1810521e0): each step `lastBank = LerpAngle(lastBank, clamp((new - old
  rotation) / (turningSpeed x 60) x bankAngleMax), bankSmoothness)`, 70 degrees and 0.025 for every plane; real vb_MonkeyBuccaneer_500 has
  -15.66 then -17.02 at sims 51 and 52, which is exactly that. The barrel roll (2.3 s, one turn) uses no random number: once a second, further
  than 100 from its point, it starts when `(seconds since the last - 12) x 0.02 > 0.5` (37 s). A pooled FighterMovement keeps its bank and
  roll clocks. The loop's fields are not used by the game. They had lain flat.
- **Juggernaut and Ultra-Juggernaut balls** roll about the MAP's x axis (CustomRotationAnimator with `useLocalCoordinateSustem` false sets
  the world rotation); nothing else uses it.
- **Flipbooks**: the frame is `floor((age + 1e-3) x fps)`: float rounding kept each frame a step too long (pops, sampled clips).
- **First looks**: the bench also gives ours the real game's first load of mesh shots and of the pop (37 of 61 captures one step, 24 two).
- **Permanent Brew's pot stands still**: its clip player's clock runs in the real game, yet the mesh keeps its rest pose in all of
  vb_Alchemist_500's pictures; the exporter leaves that player out (export_animated.py STILL). Its renderer is below its Animator and the body's
  clips do not touch its nodes, so neither explains it: why is open.
- Checked and right as they are: only Bloonarius and Lych have child tags (BossData.bossChildrenOverlay names one for every boss, but
  bloonOverlayData knows just those two); Legend of the Night's blades start at a random angle. Open: Grandmaster Ninja shows its attack's last
  pose one step longer when AttackIdle starts (five other hand-overs do not: Mortar 005/500, Spike Factory 005/050/500).

### Bosses against the elite and damage captures (2026-12-26, second batch)

- **Auto start** sent the next round one step early (InGame's round end -> the next frame's start): every later shot and ability of a boss picture
  sat one step off. Fixed as P-AUTOIDLE (`history/sim-fixes-done.md`), app and co-op.
- **Phayze from 75 % health** (damage stages 1 to 4, death included) was black and green: its damaged materials use the Shader Graph
  `PhayzeCamoDownDamage`, which was not translated. The same for Lych's `Dissolve` (its SpawnMaterial clip). `export_model.py` TRANSLATED.
- **Blastapopoulos' rocks** stand on the ground (the game's nodes are at y 0), whatever the land's height: ours put the second circle on top of the
  first, 200 and 300 up and off the screen. Their crumble has the rocks' scale (propScale) and turn (180 - the rock's).
- **Boss bar**: a graphic with `m_Maskable` 0 is not cut by masks above it (49 of BossUi's; the RectMask2D's padding is 0); without that Dreadbloon's ceramic icon under the armour bar was
  cut away and the lead one showed. The immunity text's glow is off until the idle clip.
- **Particles**: `UnlitWithDiffuse(Transparent)` ignores the particle's colour and fade (Bloonarius' roar, the flying rocks). A particle with a
  translated shader must not get the material's tint a second time. `ParticleAlphaNoZTest` follows the picture's-own-alpha rule too (a - a^2 dark, 2026-12-27; it was no second black layer): smoke 0.34 x its colour,
  1.8 x the cover (Blastapopoulos' and Dreadbloon's map smoke).
- **"Immune" and "Resist"** (Tower.ShowTowerEffect @0x180d15340 from Bloon.PreCheckDamageOutcome @0x1812f3d20): GameData.towerEffectText
  (TextFloatGeneric) over the attacking tower, 1 s, a tower's next no sooner than 60 steps on. Ours showed none (`tower_says`).
- **A shot's end effects go at their EffectModel's lifespan** (game/effect_lives.json), not when their particles are gone: the overheat's
  ProjectileBurnupEffect 0.2 s (OverheatMutator.Mutate @0x1814dede0, 0x1843efc20; real vqd_Blastapopoulos), missile pods' launch flashes 0.3 s.
- **Bench trap**: the autotest's buying bot acts in any step without a round; since P-AUTOIDLE there is one between rounds. Off with PLAY_REC.
- **Maim marks**: a boss, BAD or miniboss that is maimed shows SniperStun's sparks (`state_overlay`).
- **Not faults**: the boss bar's Animators run on unscaled time, so in captures (about 2.5 x slower than play) a burning skull or the immunity text looks
  further along; a boss prefab's first load took 10 (Lych) and 13 (Vortex) steps in the captures (`waits.json`).

### Bosses, second pass (2026-12-26, pictures of v48 against the game's)

- **Shots and effects are sorted together by layer**: a True Sun God's blasts (layer 14) lie over the explosions' clouds (5), pops on 13. `Renderer::draw_under`,
  `draw_shots!`; solid meshes first.
- **The wood around the UI rect** is its own prefab, BlackBars (`InGameUi/Prefabs`, wood tile, gradient, 12-unit edge), not RightPanel's ExtraSide: in InGame's
  order after the tower panel, shop and bloon menu, before the Powers. Left strip against the real picture: mean difference 12.6 -> 0.9.
- **CustomAnimationComponent.useUnscaledTime** (Update @0x180521830): the overheat's red corners fade by the real clock (`unscaled` in effect.json's anims).
- Effects on the sorting layers under "Bloons" (the maim crosses, entrance fog) draw after every solid body, depth-tested: they lay under the boss.
- Parts with the game's own shaders are drawn where they are posed (`anim::draw_fx` after the bosses and again after the shots); they waited for the next
  frame's towers. Phayze's light grey outline (the only such part with one) was left out.
- A boss' effects step after its pose (`Particles::update_posed`): everything a clip switches on was a step behind, on all six.
- An Animator's running crossfade is not interrupted (no boss controller has an interruption source): a trigger set meanwhile waits for its end.
- RemoveCamoDebuff only on towers whose camo sight was given (`Buff::camo_jammed`; the mutator returns false before it adds the icon otherwise).
- Scripted animators' clocks survive their display's pooling unless `resetOnEnable` (CustomAnimationComponent.OnEnable @0x180521770).
- Unity turns a renderer's front face round when its transform mirrors it: the exporters turn the triangles (`export_model.wound`).
- `scratchpad` comparisons with a tolerance of 0.02 s hide exactly one step: compare clocks in steps.
- **The world picture's alpha counts**: the game lays its world over black by it. A hand-written shader with `Blend SrcAlpha OneMinusSrcAlpha` (Cloud02,
  Lightning, FireStorm, GodRay, MatrixRune, Gradient_3Color, CartoonParticle, Butterfly, BenjaminMatrix; no Shader Graph or URP one, nor the opaque queue's
  ParticleAlphaNoZTest: measured, plain)
  blends the alpha too, so what it covers by `a` comes out times a * a + 1 - a. Bloonarius' fog: within 0.005 over 820 patches (`fx::through_alpha`).
- An Animator inside a boss model whose clip moves a material is the rig's (`inner`, from its node's activation): the fog's _CloudBrightness.
- **Animator timing**: one look at the triggers with no time passed as the display comes; a transition with an exit time is taken inside the step, the
  next state gets the rest of it, and a trigger another layer has used is gone (Lych's body plays no Spawn clip). AttackDeflection 339 + 197.5 = 536.5.
- **A boss is drawn at height 180** (blimps 120, all else 20, a bloon with a height of its own there: a BAD out of Bloonarius sinks from 180), as the
  simulation has it: at 120 every explosion and shot covered the rocks and hull that hide it in the game (`Game::bloon_height`).
- **A boss' outline covers no tower**: bosses have the towers' shader (SimpleUnlitOutline, one stencil), so they are drawn in the towers' own batch.
- **Effect texts**: a clip's `m_AnchoredPosition` moves them ("Immune" rises 16 units; attr 8), the outline has the letters' alpha once, not twice.
  "Crit!" is CritText.prefab itself now; the hand-drawn one stood 18 units too high (its clip's position replaces the node's own).
- **Eclipse of Fimbulwinter's night**: AbilityTriggerEclipse (Process @0x1811242a0) drives the render feature "Night" (URP renderer, event 550: over the
  world, under the UI; material NightTime, float `_NightIntensity`): `mix(c, mix(luminance, c, 0.3) * tint, intensity)`, up in 300 frames to 0.8, held 1200, off
  in 60 (`Game::night`, `render3d::draw_night`, `night` in game.json). The intensity is times the picture's own alpha: what blends its alpha
  like its colour (`fx::own_alpha`: ParticleAlphaNoZTest, Mobile Alpha Blended, ...) lowers it, so the paragon's corner clouds stay pale over the night. The result is solid. Legends uses it besides, and Mushroom Grotto (its own NightModeSettings; its light discs raise the picture's alpha, which the night goes by).
- **URP Particles/Unlit's colour mode** is the material's keyword, not its `_ColorMode` number (WedgeSoftBig says 1 and multiplies): additive, overlay
  (Dark Magic hero effects, AuraBloonVFX) and colour (all SnowflakeQuad snow: hue and saturation of the particle at the texture's value), Particles.hlsl MixParticleColor.
- **A billboard with sizes per axis (startSize3D) takes its place's scale per axis**, others only X: the bosses' death clouds are squashed by their clip.

### Open after the hand-over of 2026-12-27 (bosses)

- A boss' stun lightning is on the planes themselves too (height 250, not turned with them; real vqd_Vortex 885). Fixed.
- Dreadbloon 570: a cloud of DreadbloonAmbientMapFx (layer 14, order 0) stands over the True Sun God's blasts in ours, not in the real picture. Real
  blast orders there run from -31145 to 31389, so either order can be right for one blast: not proven to be a fault.
- The tier 5 sets (vq5_*) differ far more than the others (mean 17 to 32 with v52); not looked into: steady fault or random particles.
- True Sun God: thin edge lines on head and arm in every set (a small pose offset, no wrong part).
- Not captured yet: vi_GeraldoItems, vi_TempleHero, vi_Lives, vi_BeastBuff. Not drawn yet: BunnyTransform, CashDeposit, EmergencyUnlockBuff,
  SkeletorCashUp. Skull ice waits for blockNextBossSkull.

### Angles, outlines, scales and clocks (2026-12-27, evening)

Tool trap first: a camera-facing shot display (`isSprite`) has the rotation Rx(-30) * Ry(yaw) * Rx(90), so its yaw is NOT
2 * atan2(y, w) but 2 * atan2(sqrt(3) * y, w). Read plainly, True Sun God's blasts, bombs, cannonballs, buckshot and others seem up
to 31 degrees wrong; on the whole quaternion 14 of the 15 tilted displays are 0.0 degrees off in every picture (only ScatterMissileTarget is really off).

- A FollowPath shot (Sun Temple's glaives) starts at its Rotation, the angle it is thrown at. RetargetOnContact sets the Rotation to the new
  way, and Rotate's turn goes on from there. Map-border and blocker bounces turn the Direction only: the Ultra-Juggernaut's balls kept their
  angle in 138 of 141 pictures after a bounce; the other 3 are Vortex reflections, which add the turn before its damping (155.4 and 145 degrees).
- A shot made in place without a direction lies the way from the map's middle to it (12 Super Mines within 0.24 degrees, 3 glue splatters within
  0.5), 0 in the middle itself. Emission.GetDirection (0x180f2e790): the emission behaviours' angle, else without an emitting tower the rotation of
  the place itself, else an air unit's rotation (the Ace Paragon's ExplosionSmall), else the tower's. Ours had 90 or 270 there.
- Still off: SeaMineLvl1 (constant per mine, rule unknown), Rosalia's
  ScatterMissileTarget and KineticChargeDrone (real: rotation 0), SniperPlaneParagonAmmo, crates after they are collected, SaudaChargeLvl20,
  UnpoppedPhoenixZomg's turn, RogueWaveIceBallUpgraded after a bounce (to be seen again with the bounce rule).
- Outlines: SimpleUnlitOutline's body writes stencil 2 and its outline pass is ref 1 GreaterEqual, so a body whose shader writes no stencil
  (URP Unlit/Lit, UnlitWithDiffuse, Flag, Pool; not Phayze: his third material, 3DMoabStencil, marks him) is drawn over by the outlines (`"stencil": false` in meta.json).
- A reused shot display shows its first picture at the scale its last shot ended with (True Sun God's glow, 195 to 300 px edge).
- What runs on unscaled time (boss skulls, some effects) follows the capture's own clock on the bench: RRBTD6_REAL_CLOCK (visual_bench.py).
- A flying unit's display scale is set back to 1 by AirUnit.UpdatedModel (0x18100d5b0).
- Open: the Ultra-Juggernaut's cloud lies over the overheat corner smoke in the game, under it in ours (one case, no cause found); the order of
  two ability buttons that appear in the same step.
- A boss (height 180) covers every blimp (120). Our blimp order lifts each rank 80 towards the camera, so from the second blimp on they came through
  the boss; with a boss out the pile is pressed flat along the view (`blimp_press`), which moves nothing on the screen.

### Scaling, solid particles, sorting groups (2026-12-27, night)

- **scalingMode** (VERIFIED-DECOMP 58.2 Factory.FindAndSetupPrototypeAsync's callback @0x18187d110): a display of DisplayCategory Projectile (0x10) or
  Effect (0x20) gets `scalingMode = Hierarchy` on every particle system when its prototype is loaded. Towers, sub-towers, bloons, pets and scene objects
  keep the prefab's. So Blastapopoulos' rock (a sub-tower at scale 2) keeps its Local Dustcloud's size and its crumble effect doubles it. About 1200
  systems in effects and shots have Local or Shape under a scale that isn't 1 (muzzle flashes, explosions, placement and upgrade effects).
- **Particles in the opaque queues** (337 systems: UnlitWithDiffuse rocks, ParticleAlphaNoZTest clouds; material queue -1 = the shader's own) draw with
  everything solid, before every see-through renderer of any sorting layer: Dreadbloon's and Blastapopoulos' corner clouds, layer 14, lie under the sun
  god's glow.
- **SortingGroup in the prefab**: 'Immune', the hero upgrades', lives', cash and paragon degree texts have their renderer on Default but a group on
  OverlayEffects (order 0 or 3), which decides against everything else. Exported as the text's layer / order; also `group` on the node.
- **First-load waits of a boss set** have to be measured before its tables are read: `visual_bench.py fires <real> <ours>`, and the bosses' own displays
  (vq5 Blastapopoulos and Dreadbloon 15 steps, vq_Lych 10, vq_Vortex 14, vq7_Bloonarius 7, vq_Bloonarius_elite 6).
- **Not faults**: the arcane spheres' colour (their first load one step late); the burning skull on the bar bursting early (unscaled time in a slow
  capture, `RRBTD6_REAL_CLOCK`); a Juggernaut's roll (random); sun gods at height 100 in vq5_Blastapopoulos (forced into the tree area by the scene, their
  height is read again once his magma has hit them: a tower placed by hand has its ground's height already).
- vq5_Bloonarius from about 2200 and vq5_Vortex from about 2900 on differ by simulation: read their visual share from the pictures before that.

### Poses and clocks (2026-12-28)

- **Tools:** `RRBTD6_FXDUMP` lines `B` (towers' bodies, tops, attack displays) and `C` (planes and hovering displays) hold every clip and its time; the real
  `.fx` has them in `VL` (Playable clips) and `VA` (Animators). Comparing the two by display finds a wrong pose without a picture.
- **A state reaches the animator only when it changes** (VERIFIED-DECOMP 58.2 UnityDisplayNode.set_AnimationState @0x18187fc90). Scene.PresentModels
  @0x181879930 puts the node back to 0 after each frame, so a state set in every step (Elite Defender, Plasma Monkey Fan Club) plays once and then idles.
- **Ability.Activate** (@0x180df7e20) sets AbilityModel.animation only if the ability's entity holds no Attack, or `alwaysSetAnimationState`; an
  ability with ActivateAttackModel leaves the pose to that attack's weapons. `animateOnMainAttackDisplay`: on the own display of the tower's first
  attack, or not at all (Psi; the Mermonkey has none).
- **Who else sets a throw's state:** AlternateProjectile.GetAnimation @0x180f8e240 (Pat's slap, DanD's stomp), EmissionClosestOffset.Emit @0x180f29820
  (origin state + marker: Brickell's ship), EjectAnimation @0x180f993b0 (Buckshot), SwapProjectile @0x180fb9610 with Change- and
  DuplicateProjectilePerEmit (Rosalia: 4 each shot, 7 or 6 the tenth, 5 the one before), CreateProjectilesAlongPathWhenClose (Spike Paragon, 3 per
  launch). A Paragon's body on legs follows its first attack's throws, not the tower's.
- **Copies:** an animated shot's first copy (it had to load) runs at age - late + 1, every later one at age + 1.
- **Hovering displays' idle** begins where their attack ended and anew on another display. Ace Paragon bombers have their own clocks.
- game_mk is built from game.json at the start: after patching game.json by hand delete `game_mk.key`, or the old numbers stay.
- OPEN: the start of the plain idle on some bodies (Churchill's base +31 steps, Brickell -31, Glaive Dominus -18; between AttackIdle and Idle 17 to 22
  steps are unexplained); Corvus' placement clip at the end of Spirit Walk; the ship's and base's idles after a level.

### Effects tied to abilities, copies of displays (2026-12-28)

- **Display copies:** a copy newly made of a loaded prefab is there at once, but its particle systems start again an update later (one step younger than its
  age); a reused one isn't. A copy is free again at the end of its effect's own `lifespan`, given per behaviour (`exhaust_life`, `expire_life`,
  effect_lives.json). INFERRED from pictures: a reused copy that was last beyond the screen's edge starts a step late too (vqd_Lych, Temple Arcane Blast
  volleys: 26, 12 and 27 of 28 late where 28, 13 and 28 had flown out). A plane's own systems (`air_`) are a step younger than the plane.
- **CreateEffectOnExhaustFraction** (CheckFraction @0x180fc5400, Process @0x180fc5750) runs after the step's collisions: the effect is at the hit.
- **Effects that end with their ability:** DestroyOnAbilityEnd.Process @0x181365ec0; MorphTower.Activate @0x181173be0 and FinishActivation @0x181174510
  (start, during and end effects). Churchill's hull and Brickell's ship turn (ChurchillBaseRotation.Process @0x181032f00, RotateToTarget.ApplyRotation
  @0x18110ce60). Drone lights: DroneIdle.UpdateLight @0x181049fd0.
- **Tech Bot:** TryActivateLinkedAbility @0x181199cf0 plays the flash at the bot and sends TechBotTravelTrail to the linked tower (UpdateTravelEffect
  @0x18119aca0: 300 units a second, 0.2 s more after it arrives). Redeploy: SpawnRedeployEffect @0x181188cf0 at the tower it takes, before the move.
- **Adora as the Sun God:** Transform @0x18100c3e0, model "Adora 20" only. **Big Squeeze:** BigSqueezeFortifiedEffect.Collide @0x180fadd60 drops the metal
  band (its place at the bloon is INFERRED).
- **Never play in 58.2:** MonkeyTemple.heroEffectModel (never read); transformationEffect, theAntiBloonSacrificeEffect and legendOfTheNightSacrificeEffect
  (checkForThereCanOnlyBeOne is false in every model), so Adora's dark look too; ControlledZoneController and GiddyUp (only the unused tower "Sheriff").
- **Off the screen counts by what is seen:** a shot whose smoke trail is still on the picture is not "unseen", so its copy starts on time after (golden
  homing missiles, vq5_*). INFERRED from pictures, like the rule above.
- **A tower's own effects are displays of their own:** one that begins or ends doesn't restart the others (vq5_Vortex: a brew's bubbles go on through the
  next brew).
- **Planes that bank:** the quads of world-space smoke aligned to the display (Local) take the plane's bank too (vq5_Phayze 2100, 45 and 22.6 degrees).
- **Flyers' lean:** UpdateTilt; the length of the speed goes through DetMath, as the unit tests ask of game.rs.
- **Stunned towers:** AbilityButton.CheckEnabled @0x180ec9740: the button is grey and has no cooldown ring while the tower is stunned or frozen.
- **CreateProjectileOnExpire.useRotation** @0x180fca970: supply crates and Brickell's sea mines lie turned as they were thrown.
- **Outline stencil:** a renderer that also wears a 3DMoabStencil material marks its whole mesh, so nothing behind it shows an outline (Phayze).
- **Loop length**: a display on Ninja Kiwi's PlayableAnimator (states.json) loops at its clip's length plus one step; one on a plain Unity Animator or
  PlayableAnimatorSimple at the clip's length exactly (`loop_length`). Real va_WizardMonkey_050: the Phoenix 239 steps, the Lava Phoenix 240.
- **Shadows over separate displays**: a tower's base, platform and attack displays have sorting order -32767 + 20 * id, its shadow 0 without a depth
  test, its body comes after. So the shadow darkens the base (Mermonkey 0-5-0's x 0.788) and not the body. Ours marks those displays in the stencil
  (`PosedMesh::under`) and draws the shadows once more where the mark is left. Not yet measured (2026-12-28).
- **Homeland Defense's flash runs on the real clock** (UnscaledTime Animator): a capture's pictures hold the game up, so its flash has faded after fewer
  steps than ours (va_MonkeyVillage_050 246 to 262). Not a fault.

### Buffs, destroyed sub towers, plane size (2026-12-28, vi_* captures)

- A buff on a tower is an effect of rotation 0: its root stands turned by 180 (11 buffs in the captures), whichever way the tower looks. StunEffect is a flat display (Rx 60) instead.
- TowerManager.DestroyTower (@0x180e20150) runs Tower.OnExpire: a merged beast shows its CreateEffectOnExpire / CreateEffectOnAirUnitDestroy (vi_BeastBuff 203: SellEffect where the owl flew). CreateEffectOnSell only runs in SellTower. Shown for sold parents' children too (from the code, no capture yet).
- A finished take-off leaves a plane at 0.956; any later AirUnit.UpdatedModel puts 1 back. A plane bought as a Paragon after its take-off is at 1 (vi_ParagonAce), before it at 0.956 (va_MonkeyAce_paragon).
- RejuvPotionTextUp runs on the real clock: far ahead in captures, not a fault.
- New scenes need `visual_bench.py fires` (first-load waits) and a second run before their numbers count; the Paragon, Temple and Phoenix changes start 3 to 7 steps late in the captures.

## Rules found 2026-12-28 (tier 5 towers, heroes, paragons)

- **State changes on a standing display** (`set_anim_state_next`): a newly set AnimationState is entered at 0 in the step that sets it and plays from the
  next one. Magic Barrier and the Bloon Trap's light both show it.
- **maxParticleSize** shrinks both sides of a billboard by the same factor, not only the longer one.
- **Trails**: the width takes the system's clip-animated scale; with inherit colour the trail has the particle's colour of now, colour over lifetime included.
- **Magic Barrier** keeps its systems' own scalingMode (`OWN_SCALING`), as towers' and bosses' displays do.
- **Shader Graphs/Dissolve_Particle_Alpha / _Additive** are drawn with the game's own shader. Their sprite variant multiplies by `_RendererColor`,
  `unity_SpriteColor` and `unity_SpriteProps`, which Unity fills in itself (1, 1 and (1, 1, -1, 0)); left at 0 the effect draws nothing. The picture
  share went DOWN then, as nothing is closer than something wrong: look at the pictures too, not only at the table.
- **CustomSpriteFrameAnimator** on a shot's effect (Ball Lightning): the effect draws its sprites, the shot's own layers are not drawn beside it.
- **Darkshift.HideTower** (DanD's Leaping Smash) gives the hero's display scale 0; the leap's effects show their own hero.
- **Sniper Paragon's Single Out**: animationStateWhileCharging (3) from the charge's start; SniperParagonLaserAim (the line, scaled by length / 86.83),
  SniperParagonLaserAbilityCharge at the gun, SniperParagonLaserAimReticle on the target until the shot. The gun turns from its own eject height
  (RotateToTarget.ApplyRotation 58.2 @0x18110ce60, useThrowMarkerHeight; `RRBTD6_NO_ROTMARKER`). The line ends where the target was when the tower
  acted, not where it is after the bloons moved; its quad lies 1.65 below the display's origin.
- **A spell's attack display** (Corvus: AncestralHandSingle, MalevolenceFx) is there from the start with its particles running, at scale 0 while the
  attack is paused (45 of 45 pictures of va_Corvus_l20). Ours showed both all the time: the pink hand, the green ring and streaks.
- **BeamLightMesh's edge** starts at `_EdgeClip + 0.07`: thinner beams. Seen in the Single Out pictures; the Plasma Accelerator's and the Sentry's beams
  use the same shader and follow from its code.

- **Effects with a skinned model** (58 shared ones, a scan of every prefab for active SkinnedMeshRenderers): the hero in DanD's and Sauda's leaps, Super
  Monkey Storm's monkeys, hero and skin placements, the Vengeful Sun God, Diamondback's entrances and deaths. export_effect_models.py bakes each
  into effects/<name>/anim, `Particles::models` lists those on screen and main.rs draws them by the effect's age. Plain meshes the model has too
  (the eyelids) are left out of the effect. Not compared with real pictures yet: Super Monkey Storm (full screen), the placements.

Open: In the Sniper Paragon scene the bullets resume too late after Single Out (rule).

### Object check over every pair, and what it led to (2026-12-28/29)

`tools/rec/visual_objects.py` measures each tower, hero, bloon, shot, effect, map cell and interface part by itself (offset, sharpness, colour);
limits come from the real game against itself (`--noise`), pictures after a recording's first differing step (`--steps`) are "not comparable".
Before the fixes below (v77 / v69 / v79): outside the interface the median picture has 89.0 % of its objects within the limits (real against real:
100 %), 4 of 4,047 pictures all of them (real: 136 of 213); the interface none of 133,032 parts. Causes found:

- Wood frame, shop cards: the game's overlay canvases aren't multisampled, our window is. Edges at 25.4 covered two fifths of a pixel column.
  `ui::draw_quad` ends upright pictures on whole pixels and samples where it did.
- Letters: TMP stretches a letter's atlas rectangle (whole pixels) over its metric size ("U" 20 over 20.75), with ShaderUtilities.GetPadding
  (@0x183dcf1b0: reach x gradient scale + 1.25, at most the gradient scale) around both; and 945 kerning pairs in the title font. `font_data.py`.
- CustomFlyoverAnimator (Sniper supply planes), CustomScaleAnimator (localScale = 1 x curve, not the prefab's scale: Ace bombs, stun stars),
  Animators on UnscaledTime (25 effects), a prefab root saved switched off is still shown (Etienne's drone lights).
- Etienne's drones: AbilityDroneController starts in DroneStart (1 s), the spawn effect is at 250, where the drone is drawn.
- Lych's chain and censer (standard 5, every elite), the elite Phayze's fins: PlayableAnimatorSimple players inside a boss belong in its rig
  (`export_boss_rig`), counting from the boss's first step (real: 0.2333 s at step 54, boss from 40); the smoke hangs from the chain's last link.
- The replay's real clock (`RRBTD6_REAL_CLOCK`): seven tenths of a picture's stall pass at the step after it. Only the check, not the game.

Tier 5 bosses and deaths, 16 pictures by eye at equal steps: models, backdrops, bars and minions agree; vqd_Blastapopoulos 1695 to 1800 differ by the
towers' shots (simulation). Missing real capture: Dreadbloon's death (Diamondback's are in pending/_vis_dia on the Mac, 10 scenes, compared in ac1eeceb3).

**Drawn against simulated place, the real game** (VN against B lines at the same step, 71 `va` scenes, 9,624 bloon places): the same, 0.0000 steps
apart. Nothing lags; between two steps a display runs ahead by speed x the time left over (rule above, glide.rs has it). The front page's real
picture stands 0.277 of a step after step 613: bloons moving left, right and down are all further along in it than in ours, which was a replay
picture without time left over.

**The shop, 23 parts x 32 pictures, by cause**: letters 11 parts (10 prices, "Upgrades"; 407 to 1,643 pixels each over 2 levels, up to 123);
half-covered edge lines 20 parts (10 cards, 10 price strips; up to 76); the Tack Shooter's card (2,374 pixels, up to 186): its icon is a picture of
its own, 000-TackShooter, not the atlas's TackShooterIcon. Without these at most 4 levels are left,
but for 53 pixels of the Sniper's card (up to 30, likely a broken edge line). Not in the check yet: lives, cash, round,
health bar, ability buttons, tower panel.

**After the card, frame and letter fixes (v80, 5 pictures)**: cards and the two round buttons at most 2 to 4 levels off; the letters were still
0.13 px too far left: a line ends before its last letter's spacing (GenerateTextMesh @0x183df658b, maxAdvance), a preferred width after it.
The interface's pictures are half size too where the game loads its Half set (Screen.width < 0x781), its font atlases not: ui.rs drawn_ui. The
Tack Shooter's card stayed wrong in the test copy only, whose game_mk.json was older than its game.json; an install rebuilds it (extract_all drops the key).

**Shots saved away from their place** (v80, real vt_MonkeyAce_050): the real bombs stand on their simulated place, ours 40 px off in a direction
that turned with the bomb. Its mesh has an OffsetTowardsCamera and was saved at the place that gives it (0, 10, -17.32); the script sets the
position anew every frame, straight toward the camera, so it never shows. Such a node now stands at its parent's place in the exports
(export_model.camera_offsets, export_tweens.place). Of 44 shots with the script only the bomb and four Firework missiles were saved with one.

**Confirmed with v81 (5 pictures)**: bombs on their place (vt_MonkeyAce_050 120: 0.63 % of the pixels off, now 0.02); prices, "Upgrades", round, cash,
settings and all cards 1 to 5 levels off at most, but for a few pixels (round 11, cash 28, the Ice Monkey's price 64 beside the locked Desperado). The lives text was 0.07 px off: TMP finds the size of a text that sizes itself by halving,
rounded to a twentieth (uitree.rs auto_size); ours stopped within 0.5. The game's Half interface pictures are Lanczos (3 lobes), not the mean
(render3d.rs half_lanczos); textures with sides of powers of two fit either.

## Ability and Paragon scenes of Magic (without Super Monkey), Military and Support (2026-12-30, va_* / vi_*)

Compared at the same step with pixdiff, plus two checks on the dumps: systems with live particles only on one side, and systems turned another way.
- **Sorting layers:** Default is below Ground, so a sprite or model on Ground lies OVER an effect on Default. The Druid Paragon's vines and the Spirit
  of the Forest's go to the very bottom of their layer (`set_lowest`), under every effect.
- **A sub-tower put aside keeps its clock** (the Dark Phoenix during Arcane Metamorphosis): its clips and particles go on. Its smoke stops for good once
  Unity has seen it leave the screen (looping world-space system, automatic culling), as our `off_screen` does.
- **PointLineEffect** (Process 58.2 @0x1810dccc0) lasts effectDuration, 0.05 s for every Skywarden: 3 steps.
- **Magus graveyard effect** (@0x181066830, @0x181065930): stars from the rate threshold, the glow once Phoenix Rebirth's mana for every ZOMG is there.
  The same moment puts the tombstone on Phoenix Rebirth's button (@0x1807feca0). Display level 1 has a ground cloud and no joints.
- **Every ability button glows from behind while its ability is under way** (activeEffect, StackedAbilityButton.UpdateButton @0x180ed6680). The button
  stands for the first ready copy, else the one with the least cooldown left (GetAbility @0x180ed61c0).
- **Paragon sacrifice orbs** fly by 2^((t - 1) x investmentEffectExponent), not e^: exact at all nine steps of vi_ParagonAce.
- **Risen blimps:** each has a depth slice for its body and its outline (which lies 40 behind it along the view), so outlines lie on the next blimp.
- **RotateToTargetAttackOffset** (Process @0x18110ca30) puts an attack back to its startRotation only with alwaysIgnore (the Mermonkey's tentacles). The
  Navarch's guns stay with the ship until their first throw and then as thrown.
- **Zone displays on towers** (Thunder's Decree) turn with their tower. The Druid Paragon's cyclone stands at yaw 180.
- **Engineer Paragon:** its body turns with the hull until it aims again; a thrown sentry plays its idle from the throw's first step.
- **Not faults:** an effect's or display's FIRST use in a match shows 1 to 2 steps late in the real game (it loads); the Heli's rotor phase; the
  Bloonscrapper's second ability ring (the recorder's forced use restarts only the linked ability).

Later the same day (committed, the first comparison by picture still open):
- Attack displays with a height stand at the ship's or hero's height as they are: no extra shift by height / tan 60 (main.rs,
  `with_ship` part). Real positions in va_MonkeyBuccaneer_paragon and va_AdmiralBrickell_l20: ship z -9, Brickell -13, height 18.2.
- Phoenix Rebirth's button flashes white as the tombstone comes: Glow2 scale 1 -> 1.2 -> 1, alpha 16u^3 - 12u^2 + 1, 0.5 s
  (tower_abilities.rs `button_marks`).
- Eyelid meshes: of 891 meshes looked through, one was missed by the blink rule, the pet kangaroo's `closedeyemesh` (anim.rs `blink_only`).

### First pictures, effect meshes' V, Carpet Bomb's heading (2026-12-30; from the d3 redraw's worst steps)
- A model's CustomScaleAnimator has not run in a shot's first picture: a new display has the prefab's scale, a used one its last shot's end
  (`Tween::matrix`, as `ProjLayer::scale_at` had it for sprites). Real va_WizardMonkey_paragon 840: 56 risen BFBs, whole; ours had size 0.
- A sub-tower whose prefab is loaded already shows its Animator's first state in the picture of the step it is made, and its placement clip
  starts in the next (`Particles::placed_for`). One case only: va_Druid_paragon's second tree, Idle at 0 at 750, placement 0.2333 at 765.
- Translated shaders turn V themselves (`1.0 - texcoord.y`), so an effect's mesh gives them V down like every other mesh. It gave V up, with the
  pictures turned over to hide it: right for a plain picture, wrong for what reads V (the Wrath flame's noise moved its base, not its tip).
- Carpet Bomb's three dropped planes have one heading, bomberDropRotation, set as the sequence starts (58.2 @0x18114f620, used @0x18114edb0).
- Blimps risen from a broken one, in their first picture (before TravelAlongPath.Process turns them, from 0): the ones of CreateProjectileOnExpire
  with useRotation lie as the broken one did (270, 0, 78), the others as Emission.GetDirection says without an emitting tower, the way from the map's
  middle to them (281.7, 276.7, 284.0, 313.7, 330.3 at five places; real va_WizardMonkey_paragon 840). `emit_at_path`, `Exhaust::src_turn`.

## Pictures of a recording: what drives them, and two rules of screens and map effects (2026-12-29)
- **The regression replay itself takes each step of the drawn game** (`rec_replay.rs` `Lent` / `Borrowed`, main.rs `rec_game`): the replay runs in its own thread and lends
  its `Game` after every step. Before, the drawn run took only some of a recording's actions: automatic abilities (`# ability_auto`), Paragon degrees (`# degree`) and a
  round start in the same frame were missing, so the main and elite Diamondback pictures showed another fight. Any older table of such a scene doesn't count.
- **Our window in picture runs** opens on the second screen, disabled and without the focus (`visual_bench.py` `run_aside`, `RRBTD6_NO_FOCUS`).
- **A screen clip's sprite channels take no number slot** (`export_ui_runtime.py` `curves_and_swaps`): Mecanim streams them behind the float curves. Read as one, they moved
  every later channel by one: FortfiedBarIdle's m_Color.a came out empty, the brown shield bar of the Diamondback drew teal. 42 clips had it (BossUi, RightPanel, TowerUpgradesUI, ...).
- **Particle noise and culling**: unity-particles.md.

## Glows, blimps, reused displays, thrown bloons (2026-12-29, the ten Diamondback scenes)
- **Legacy "Alpha Blended Premultiply" particles** (277 systems): the shader returns colour x texture x the particle's alpha, all four channels. Ours left the last factor
  out for billboards: every fading glow too bright. Real vis_boss_diamondback_elite 990, runway at (1130, 935): real 169 167 146, formula 167 166 144, ours 255. This replaces the
  "billboards keep their look" note above. Sprites/Default multiplies the colour only.
- **Blimps** (corrects "Draw order"; materials read from asset_library 58.2): each blimp has three, 3DMoab (Ref 3, NotEqual, writes no mark), 3DMoabStencil
  (the mark, over all its parts) and 3DMoabOutline (its own depth, marks too). So one blimp after the other, on top first: body, mark, outline
  (`Instancer::flush_blimps`), each at its own depth, before the towers' and bosses' outlines, which show on none. (Marking part by part hid Fortified's bands.)
- **Thrown bloons** (MoveWithAnimator): the display's size is one step behind its height (bloon 24827 rises 14.527 between frames 3 and 9, its size is the curve's at 2 and 8).
- **Ace Paragon**: its plane is the display of the Paragon's level (`tops`; degree 100: GoliathDoomshipLvl5). Ours always flew level 1.
- **A reused shot display** keeps its animated scale until its first Update; one seen in a single picture had none (Sun Temple blasts: 240 px, ours 310).
- **Solid parts of effects** with NinjaKiwi/SimpleUnlitOutline have the towers' dark outline (0.7 x vertex alpha x _OutlineColor.a); 77 effects had none. export_particles.py `part_outline`.
- **Diamondback's snake** in entrance and death: its Animator is two steps further than the effect.
- **First loads in a recording**: the snake came 7 to 8 steps late in 9 of 10 scenes, a Phoenix 9: `visual_bench.py fires` reads that from the `VA` / `VS` clocks
  (`snake:<name>`, `start:<name>` in waits.json).
- **Clocks of shots' scripts** (CustomRotationAnimator without `resetOnEnable`, CustomRotationSimple, which has only Start and Update) go on when the display is used
  for another shot: tweens.json `kept`, `ShotLoads::before`.
- **Ace Paragon**: the Carpet Bomb planes carry effects/sub_AceParagonBomber (smoke, the purple StreakTrail); the plane's own smoke at level 4 and 5 is
  effects/tier_MonkeyAce_GoliathDoomshipLvl<n>; its spotlights are see-through URP Unlit.
- **Shots with one prefab name in several folders** (Ace / Dartling Gunner Dart, Quincy's Arrow, the Village's Shuriken): hosted_plans.py `OWN_NAMES`, else one tower drew another's shot.
- Not fixed: the order of the Skywarden's rings (RadialBlast (2) to (6), all at one distance) differs between runs of the real game itself.

- **Map props moved by the game's own scripts** (not by an Animator) stood still on about 48 maps: Town Centre's windmill, Cargo's boats,
  Candy Falls' water mill, High Finance's fans and crane, hedge leaves and flowers everywhere. A script sets the rotation, it doesn't add to the scene's:
  Spillway's barrel (CustomRotationAnimator, world coordinates) lay 136 degrees off all match long. export_map_motion.py `script_of` -> motion.json
  "scripts", map_motion.rs `Script`; objects that share a path have "slots". Leaves and flowers have random speeds (and flowers a random angle), so
  no exact picture of those; SimRecorder's `visual_restart` doesn't reset these clocks yet (needed for the boats and mills).
- **A looping system of which nothing is on the picture stands still** counts its particles' trails as seen too: Diamondback's light bands (Sand_(1)) are
  trails whose heads are often all beyond the edge; ours froze from step 70 on, the real one never does (real dia, sandr.py).
- **Sprites in the map scenes were never exported**: about 40 maps lacked every SpriteRenderer (soft shadows under props, Encrypted's 34 candle rings,
  OneTwoTree's and Quiet Street's fairy lights, lizards, sharks, bats). export_map_sprites.py adds them to the map's model as parts ("sprite", last).
  Found with a signed difference picture (128 + 8 x (ours - real)): Spillway's ground 10 levels too light at both edges, in every picture.
- **Trail colours go by the way along the trail**, not by the point's number: a prewarm lays points 0.2 s apart, the match one a step, so an old trail's
  long part fell into its faded end for the first 2 s of a boss's map effect. In a steady trail both are the same.
- **`ScrollTexture` on 16 maps** (rock ripples, waves, Sulfur Springs' lava, Workshop's belts, Tinkerton's pipes, Spillway's channel) stood still. Start
  @0x18182d210: scroll = min; Update @0x18182d220: scroll += dt x rate, past max back to min (a negative rate just runs on), then the material's _ScrollX or
  _ScrollY and _FlipX / _FlipY. Spillway's waves are flipped by it too. Not done: the reverse modes' ScrollTextureChangeAction.
- **A procedural prewarm keeps its dead particles until its end**, so the system's maximum counts them: Spillway's ripples (50 a second, at most 30 and 10)
  begin a match with the two left of the first 30 and 10 and fill up from there (real vis_boss_diamondback_elite, VP counts 4, 7, 15, 25, 30).
- **Chance, proven:** a True Sun God's shot starts its ring at a random turn (its prefab's CustomRotationSimple: starting offset 0 to 360, 22 a second),
  so that part of a picture cannot match without the recording naming the angle.
- **Nothing to draw, although a renderer is there:** Downstream's (and 7 maps') WhiteFlower_Geo and Off the Coast's Ripple1..5 have no mesh in the game's
  own scene; LineNode, Start, Leak Point and the like stand under Map/Data.

## Why the picture checks passed the wrong shots (Ninja, Ace, Quincy; 2026-12-29)

- `visual_bench.py table` gives a share of the whole picture. The Ace 0-0-5 scene with every dart wrong scored 98.98 % right.
- `visual_objects.py` did flag the darts, but it lists places, and 4,043 of 4,047 pictures had something over its limit: buried.
- The capture and our dump agreed on the names. Prefabs of different towers share them (Dart, Arrow, Shuriken), so an equal name proves nothing.
- Before/after tables show what a change did. A fault that was always there never appears in them.
- Quincy's base arrow had real pictures and no picture of ours beside them: nothing compares a capture that ours was never drawn for.

`visual_shots.py` closes the first three: a median per tower and display name. Every display counts, so explosions, ground effects and sub-towers do too.
Its cut of 32 pixels missed trails (Quincy's arrow without its fire: 0.07), so it now has `<name> around` (13.4 without the fire, 0.13 with it) and
`<name>/<particle system>`. It still can't see: effects of the map and the camera, menus, things only ours draws (all only in its last line, the share of
wrong pixels outside every place), a display with no capture, and one hidden in all of its pictures (the cluster bomb behind its explosions: 0.00 with the
wrong art). A 0.00 is only worth something where the display shows.

## Rules found while drawing Dark Adora's Temple and the bosses (2026-12-30)

- **A clear only clears the stencil bits the last pipeline may write** (OpenGL). A marked shadow's pipeline writes none, so the marks stayed from
  frame to frame and MOABs, whose drawing tests them, came out partly missing. `gl.rs clear()` opens the masks first.
- **An effect that holds models also switches them off**: TrueSunGod555TransformFX hides the golden monkey and the golden base (`TrueSunGodMonkey`,
  `TrueSunGodBase`) at 2.75 s, the effect itself stays 10 s. Ours kept the golden base over the dark temple for 7 s. `Instance::model_parts_off`; 12
  other effects with models have such switches (Super Monkey Storm, Etienne's and Brickell's placement, the sacrifices).
- **Adora's three buttons turn round as she turns dark**: her abilities are made anew in one step, and equal ages list last first, as a Paragon's do.
- **Real pictures with Half textures**: the recorder read `full_textures` of a batch's first scene only. secret_adoras_temple_dark_r60 (2026-12-29) and the
  eight shot_* sets were taken with the Half bundles: only 23 % of pixels equal ours at full size, all of it a faint grain (mean 0.5 of 255). Draw ours
  with `VB_HALF=1`. The recorder now looks at the whole batch and writes `# textures Full` (or Half) into the .rec.
- **A recording with only some Monkey Knowledge needs its own data** (`game/mk/<masks>.json`, tools/rec/mk_subset.py): without it the replay stopped and
  pictures of an ordinary match came out. visual_bench.py now refuses those.
- **The Desperado's 36 crosspath models had no states.json**: the prefab is "013-Desperado Variant", our folder "013-Desperado_Variant", and
  export_anim_states.py looked for the folder's name. Without the list a throw played the clip called Attack, which hides the shotgun, where the game
  plays Pistol005 and AttackShotgun. No comparison set had a Desperado crosspath. The dark temple's two models lacked it as well (made after that step).

### The temple's change and what lies over the towers (2026-12-30)

- **A sliced sprite keeps its edges** (SpriteRenderer.drawMode 1, the sprite's m_Border): SunGodBeamBig is a 256x128 picture (23.7 units wide, 11.4 of it
  border on each side) shown 94.8 wide, so nearly all of it is the middle; ours stretched the whole picture, so the white core of the light columns was a few pixels
  wide. Only the seven change effects of the Sun Gods have one. `sprite_cuts` in particles.rs; tiled sprites (mode 2) repeat.
- **See-through parts of a map are drawn after everything solid**, towers included (render queue above 2500: Adora's Temple's light beam, godrays, tree
  crowns, lamp glow). `Model::over` holds those that reach above y 15, and `queue_over` lets them wait as effects of queue > 2500 do.
- **A tower's sprite display faces the camera at 180 degrees** (UnityDisplayNode of a sprite, root tag 20008): Adora's Ball of Light, 23 of 23 captures.
- **UnityDisplayNode.set_SortingOrder numbers every Renderer below it**, trails too: prefab order + 20 x display id - 32767.
- **Shader Graphs/BeamLight** (Adora's Ball of Light's beams, the Magus' draining beam) was never exported for effects: they came out as a dark tint. The
  exporter also has to hand on the material's keywords: _SURFACE_TYPE_TRANSPARENT is another program (its alpha isn't 1).
- **A trail with its particle's own ParticleGlow material glows as it does** (_Glow, _Tint, _pow; _TintColor is left over and never read): "Sparks", in 214
  systems, all bosses' entrances and FxSparks.
- **GoldenPlane555's smoke**: `air_<display>` was exported for the planes in the tower models, not for what the Dark Temple puts in their place.
- **The game's own change comes 6 to 19 frames after ours** and its models up to 80 steps: files being read. Ours shows them at once and stays so.
- Shaders effects still use without a program of their own (they fall back to texture x tint): ParticleOneOneMinusSrcAlpha (ArcticWind, WindVacuum),
  Explosion (MountainCloud, TotemExhaustMountain), WaterRipples, DiscoBall, Swirl (FxPortal), UnlitWithDiffuseScrolling (RiptideAura),
  LegacyAlphaBlendedParticles as a trail (HeMan's and MasquedMacaque's swords).
- **Corvus's Spirit has Unity's own Animator** (controller Spirit), not a PlayableAnimator: a throw is one step at speed 100 ("Basic Attack"), then
  AnimatorRandomIdleSelector picks SpiritAttack1 or SpiritAttack2, 1:1; its idle alternates with one of four variants. Ours had played the clip named
  "...Attack" (the spear thrust). `AnimModel::spirit_pose`. The only controller with such a stop on the way among 892 (the 900 MB bundle
  asset_references wasn't searched). In a comparison the real picks come from the .fx (RRBTD6_REAL_PICKS). Open: "Fly" while it moves (Spirit Walk).

### 2026-12-30: Tier 5 attack scenes (vt_*, 57 of my 19 towers, 9 pictures each)

Most pictures are at the background's 0.20 % (the real mouse pointer is 0.18 of it). Fixed:
- **Sprites of one sorting order draw from the farthest to the nearest** (Unity's transparent sorting): an undead bloon's glow stands 2.3 behind
  the bloon in the prefab (new sprite_depths.json, export_projectile_sorting.py; it decides the order in 4 displays, all undead bloons); ours covered it in white for its first 0.3 s (`far_first`; real vt_WizardMonkey_005 30, 120).
- **A helicopter's display has states of its own**: AnimateAirUnitOnFire.ProjectilesCreated (VERIFIED-DECOMP 58.2 @0x180f8f2c0) sets
  animationState on the air unit, below 1 none; the weapon's `animation` goes to the tower's display, the pad. Differs for the Heli 4-x-x / 5-x-x
  (the missiles play MissileAttack, not the darts) and x-x-4 with its mini-helicopters. Data: weapons' `air_anim` (game_data 221). `Tower::air_log`.
- **A thrown sentry** stands (legs, shadow, gun until it first aims) in its shot's rotation (useProjectileRotation: every Engineer sentry).
Not faults: the Heli's rotor angle and BeastUpgradeFx / the Phoenix's MolotovExplosion at step 30 (the bench clears effects made before the
restart), Mermonkey xx5 / x5x / 5xx in AttackIdle after a direct placement, a new Wall of Fire's or explosion's first step.

### 2026-12-30: an Apache's guns

SetTriggerOnAirUnitFire (VERIFIED-DECOMP 58.2 @0x180fb6350; Heli 4-x-x / 5-x-x) sets off the event trigger of a state of the helicopter's display:
2 calls CustomMoveAnimator.Trigger on the wing guns, 3 SpinUpDisplayModel.SpinUp on the nose gun. Data: weapons' `air_trigger` (game_data 222),
turns.json's turns with a `trigger` (anim_states 11); runtime `AnimModel::run_triggers`, one Update a step.
- **SpinUp** (@0x1805278c0, Update @0x180527950): speed + 330 degrees/s2 while it spins up, - 330 after 0.5 s without a call, between 0 and 780; the angle
  about z is their sum and replaces the rest rotation.
- **The kick** (CustomMoveAnimator @0x18051c2a0): 2 (Prime) or 2.5 back along z in 0.3 s by the curve cut at 0 and 1. A new display kicks once by itself:
  resetOnEnable calls Reset (@0x18051b9d0), which sets it playing.

### 2026-12-31: risen blimps, Mortar shells, beasts, ability cash

- **Blimps raised by the Wizard Paragon** are drawn as blimps are (first drawn keeps its pixels), oldest first by uid, not by the shots' key, which
  wraps. The Dark Phoenix (`orbit_tower`) flies at 250 like every other Phoenix, so its wings lie over them (real va_WizardMonkey_paragon 840, 900).
- **A sprite animation's frame** gives way only once its time is strictly past (VERIFIED-DECOMP CustomSpriteFrameAnimator.Update @0x18186b0c0).
- **EffectModel.useTransfromRotation** (SpawnEffect @0x180bfa7e0) turns the effect with its shot: all 64 Mortar shell models set it, and the rule goes
  by the effect's name (MortarShellProjectileDown). Open, the data doesn't carry the field: PatSlamFX, BloonSlapFX, TrustyPickaxeSlamFX,
  RecreationalHorseSlamFX, Churchill's, Brickell's and the crate drop's effects.
- **Beasts and birds play a clip "Placement" as they appear**, and their first bite or snatch ends it (real gap_2_tier_BeastHandler_b 40,
  vt_BeastHandler_005 60). A tower's own placement clip plays over its first shots instead.
- **An ability's or a bank's cash text** is a step older than one paid within the step (real shot_BananaFarm 243, va_Druid_050 255).
- Not faults: beasts' and birds' clocks 2 to 9 steps off in gap_2_tier_BeastHandler_c (the real game loads their models one after the other);
  SubmergeEffect's ring at step 40 of gap_2_tier_MonkeySub_a (a Sub placed at tier 3 by the script; an upgrade starts it here too).
