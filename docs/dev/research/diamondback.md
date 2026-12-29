# Diamondback boss (58.2)

Released content: BossType has it as the 7th value, all 10 tiers are in the data, and the online
events feed (`local_extracted/online/events.json`) lists a "Diamondback8" event. Addresses are
58.2's. **No recording has checked any of this**; the ones to make are in
`research/dumps/wip/rerecord_58_2.txt`. Code: `renderer/src/game/diamondback.rs` (switch
`RRBTD6_NO_DIAMONDBACK`), tests `diamondback_tests.rs`.

## Bloons

- **Core** `Diamondback1-5`, `DiamondbackElite1-5`: BossBloonManager's boss. Display EmptyPrefab,
  isInvulnerable always, speed 2, radius 30. Health 20k / 95k / 444k / 900k / 3.8M; elite 95k / 550k /
  4M / 15M / 65M. SpawnDeathAnim 7 s in, 5 s out. Skulls (HealthPercentTrigger, preventFallthrough, no
  actionIds) at sixths; elite at eighths. Its SmallSpawn / LargeSpawn SpawnBloonsActions are named by no
  trigger or behaviour of the model: unused data, not run.
- **Segments** `DiamondbackHead / Middle / Tail[Elite]<n>`: 5 middles, elite 7. Fixed health
  999999999, speed 0, BadImmunity, not saved. IncreasePierceConsumption: head 10000, middle 2, tail none.
- **Diamond bloons** `DiamondbackDiamondBloon[Elite]<n>` (spawned by Skull actions): speed 20 (elite
  30), health 20 / 30 / 40 / 50 / 80 (elite 50 / 60 / 70 / 80 / 100), child CeramicFortified, leakDamageSet 214,
  pierce consumption +4, CapReceivedDamage 1 (every hit does 1: GetModifiedDamage @0x181320100,
  remainingHits -1 @0x181320220).

## DiamondbackBehavior (on the core)

| Method | What it does |
|---|---|
| Initialise @0x181325340 (read by disassembly: the decompile drops most of it) | segment models; tailShieldBrokenAt -1, damageModifier 1, invulnerableUntil -1; subscribes OnBossSkull |
| OnSpawn @0x181325bd0, SpawnSegments @0x181326260 | head at 40; middle k at 40 - 10 - count x 22, put second in allSegments; tail last. Head / middle DamageTakenTrigger amount = 1% of the core's health (half to even), tail shield (int)(10% of maxHealth) |
| Process @0x181325f30 | SetInvulnerable(override or time < invulnerableUntil), UpdateHealth, UpdateSegmentPositions(true), UpdateTailShield, UpdateTraverseEffect |
| UpdateHealth @0x181327450 | forDamageMax = damage to the next skull; sums what the segments lost, refills them, core.Damage((int)(sum x damageModifier), ignoreInvulnerable) |
| UpdateSegmentPositions @0x1813279a0 | segment i at the core's distance - i x 22 (- 10 but for the head); rotation lerped by half the core's step |
| UpdateTailShield @0x181327c80 | 60 s after the break: TailShieldRegenerate actions |
| OnTailShieldBroken @0x181325d30 | damageModifier 2 (all segments' damage), TailShieldBroken actions (the core's PlayAnimTriggerAction pauses it 12 s) |
| OnTailShieldRestored @0x181325d90 | damageModifier 1 |
| OnBossSkull @0x181325870 | BreakMiddleSegment (@0x181325010, the rearmost), Skull actions, a full new shield, 3 s invulnerable |
| TriggerActions @0x181326e10 | the core's actions of an id, then each segment's in allSegments order |
| PostDegrade @0x181325da0, OnDestroy @0x1813259b0 | the segments die / go with the core |

Clock: `time` (Simulation+0x30, the clone's `sim_elapsed`); SpawnBloonsAction uses roundTime.

Supporting rules: Bloon.RemoveArmor @0x1812f4870 is silent (no OnArmourBroken); a hit past the shield's
rest is lost (RecieveDamage @0x1812f43d0); DamageTakenTrigger.Damage @0x18134f5b0 counts min(damage,
forDamageMax), keeps the remainder, chance 0 (no draw); GetDamageUntilNextSkull @0x181352050 gives 0 while the
health stands exactly on a skull, so nothing is spat then; isBossSegment has no reader in targeting.

## Hypotheses and gaps

- HYPOTHESIS: the entrance and death frame counts follow the other bosses' recorded rule with 7 s.
- HYPOTHESIS: maps with splitting paths. The decompile moves each segment by the core's distance on the
  segment's *own* path, so after the core changes path they go back to their path's start. Ported so.
  Maps with exit routers: Ancient Portal, Balance, Bloonarius Prime, Castle Revenge, Dark Castle, Ravine,
  Sanctuary, Workshop.
- HYPOTHESIS: a segment hit for its whole 999999999 keeps 1 health instead of popping (nothing known does that to a boss).
- Not ported: Boss Rush (DiamondbackRushBehavior @0x1813283f0 / @0x181328600; RustTD6 has no Boss Rush, DEVIATIONS.md); a
  Diamondback emitted by a round (mods) without a boss event has no segments.
- Data: `export_bosses.py` (bloon_models step 20) writes the tiers to bosses.json and segments and
  diamonds to boss_minions.json; game_data step 184 gives leakDamageSet bloons their leak damage.

## Display (2026-12-29; seen in our own game only, tier 1 normal and elite and elite tier 5; not compared with the real game)

- **Segments:** models/extra/Diamondback<Standard|Elite><Part>Lvl<n> with their rig (boss_look.rs). Each segment keeps the triggers it
  got (`Segment::cues`): Placement as it is made, TailShieldBroken / TailShieldRegenerate / Skull from its PlayAnimTriggerActions, Die
  (SpawnDeathAnim.LayersExhaused clears the others first), TailFortified4..1 on the tail (UpdateTailShield @0x181327c80:
  tailShieldDamageStates[min(n - 1, (int)(n x share of the shield))] as it changes). State = (int)((1 - core's health / max) x 5):
  UpdateHealth's end hands AnimDamageState (@0x181322e30) the core's health for every segment. DieFinal and Exit are set by nothing known.
- **Entrance and death effects** (BloonSpawnEffect.OnSpawn @0x18131dab0, BloonDeathEffect.LayersExhaused @0x18131d7a0): DiamondbackPlaceVFX<n>
  at the map's middle for 5 s, DiamondbackDeathVFX<n> on the core, turned with it, for 3 s. Each prefab holds a whole animated snake
  (skinned: particles.rs can't): export_bosses.py exports it like a boss (models/extra/Diamondback*VFX*), main.rs `SnakeFx` plays it
  beside the effect's particles. Its nested Animators (death: head and tail; Elite 3 entrance: a middle) run every layer's default state.
- **UpdateTraverseEffect** (@0x181327e60): DiamondbackRepairFx from head to tail at height 250 during the 3 s after a skull.
- **HUD:** DiamondbackTailBar = GetTailSegmentShieldPercent, DiamondbackHealthBar = the boss's health (UpdateHealthAndShield @0x180eb8460);
  both Animators get "Empty" at 0 and "Refill" back at 1 (UpdateTail @0x180eb9340).
- **Turning parts** (boss_look.rs `Turner`, rig.json `turns`, bloon_models 22; VERIFIED-DECOMP CustomRotationAnimator @0x1804e3600, CustomRotationSimple @0x18051cab0): the whole
  segment rocks by 1.4 degrees in 3 s, the sand mouths turn once in 5 s, the propellers once in 0.5 s. The propellers (radius 5.7) sit inside the bodies (10 to 12) and don't
  show from the game's camera; that they turn is only tested (`turning_nodes_run_only_while_their_object_is_on`). The same parts turn on Bloonarius (its rotor seen
  moving), Dreadbloon, Lych and Vortex.
- **A red ball in place of a diamond bloon** means an old game/game_mk.json without its display; setup builds that file again after game_data.
- **Diamond bloons:** sprites with 4 damage stages and GlintHit, from game.json. **Sounds:** the core's, the tail's shield, the segments' hits and pops.

## What it needs to land (2026-12-22)

Not blocking (it only runs when a Diamondback event does): everything under "Hypotheses and gaps" and "Display".
1. Its tests (`diamondback_tests`) pass on data with the tiers (`RRBTD6_DIAMOND_DATA`: game/game.json, bosses.json,
   boss_minions.json, anim_curves.json from this branch's `export_bosses.py --data-only` and `build_game_data.py`).
2. The six other bosses' data and gaps_boss don't change with its code (their tiers go through the same `export_bosses.py`).
3. Data steps game_data 184, bloon_models 22 and particles 41 (reserved).
4. Recordings of the real game (none exists; scenarios written 2026-12-28, not run yet): `tools/mod/scenarios/diamondback/`, 26:
   first `diamondback_normal_t1` (entrance, segment places, bleed), `diamondback_tail_break` (shield, x2, 12 s stop) and
   `diamondback_skull`; then the other tiers alone (`diamondback_<normal|elite>_t<n>`), `_death`, `_leak`, `_diamonds`, `_split`
   (Bloonarius Prime; `_defence_normal_t4` is on Dark Castle) and `_defence_<normal|elite>_t<n>`. Beside them `save_boss_diamondback`
   and, with pictures, `_visual/vis_boss_diamondback` and `_elite`. Co-op needs the co-op recorder: one two-player T1 game.
