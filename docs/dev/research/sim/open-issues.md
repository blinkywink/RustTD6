# Open issues

<!-- Moved verbatim from docs/dev/HANDOFF.md on 2026-12-02 (handoff split). Historical and
     detailed notes: current status and priorities live in docs/dev/HANDOFF.md. Append new
     findings for this topic here, newest at the end of the matching section. -->

### STRICT STATE COMPARE (2026-11-30)
- **cmb0131_sky_scrapper_silas rt 2389** (cause known, 2026-12-26): held and carried copy 6112's list is [chipping, Wind, Wind, Lash, Wind], so its suction
  steps before the wind; ours always lets a copy's wind go first (P-SCRAPWINDTIE, `b.wind_seq == s.seq`). Its parent 5756 has [Wind, chipping, Lash, Wind,
  Wind]. Fix: keep the chip's place in the lash's list too (`held_list` / `WlTok`, copied one by one at len / 2) and store on the copy which of the two is first.
- **cmb1332_dart_ice_beast_pat rt 3464** (45 min, parked): "deplete 2" at 3462 takes the freeze of BlackRegrow 20001 off in the game (so copy 20458 gets the new
  90 frames); ours has 3 layers on it and keeps 1. The 3 is the pooled bloon object's leftover chargedMutators count (AddMutatorForNumLayers 58.2 @0x1812ee900,
  ResetMutatorChargeCountForId @0x1812f49a0): the game's must be 2 or less, so another pooled object or another leftover.
- MATCH now also needs every frame's cash (F field 4), lives (F field 5, recordings from 2026-11-30),
  bloon health (B field 6), projectile pierce (P field 4; a game projectile with a clone one at the same
  bits) and no frame-count drift. SimRecorder also writes BM lines (every bloon mutator id:removeAt).
- Baseline run (1219 recordings): 53 matched only before; now 1206/1219 (2026-11-30). FIXED: pickups /
  traps spend pierce (CollideBloon); the Full trap's own pierce 500; a PierceSupport % (Shinobi) leaves
  ActivateAttack attacks; "Ice" state counts Arctic Wind's zone slow (Bloon.ice_zone); Paragon money is
  worth / the difficulty-scaled Paragon cost, and CreateTowerAt towers start at worth 0; Takedown cash x the
  round's income multiplier. Open:
  - ninja_050 / 052 / 250, glue_250, mortar_040: MOAB health (unlooked).
    (2026-12-01) glue_250 FIXED: Bloon.Damage -> ExecuteDamageTask -> GetModifiedBloonDamage (VERIFIED-DECOMP
    @0x180fb33b0) adds BloonModel.bonusDamagePerHit (+0xcc; AddBonusDamagePerHitToBloonModel's Mutator.Mutate
    @0x1811cb8e0 raises it) to every Damage, so DamageOverTime ticks (and the zone-exit ticks) take it too: Glue
    Storm's 1-damage CorrosiveDot takes 3 off the MOAB under its DamageBoost (+2). RRBTD6_NO_DOTBONUS.
    (2026-12-01) mortar_040 rt 191: shell 787 expires and its Explosion 995 (radius 20, damage 2, pierce 25) hits MOAB
    446 (centre 43.7 away) in the game, by the back circle (0, -11, r 13.18): with the MOAB's own heading (rot 90,
    moving +x) that circle is 31.6 from the blast (< 33.18). The clone's blast hits nothing: its circle_off uses the
    family rotation `mrot` (kind_rot), which must not be 90 there (another family member's last SetRotation). Same
    family-rotation theme as the DDT bolt note; check kind_rot's value at 190 and who set it.
    (later) Not the rotation: kind_rot is 90 there. It's the broad phase: grid_hit's centre test uses blast radius +
    BloonModel.radius (20 + 21 = 41 < 43.66), while the back circle reaches 24.18 from the centre. TRIED: the
    MOAB's circle extent as the broad-phase radius: mortar_040 MATCH but 634 others break (2409 -> 1776). So the game's
    CollisionGrid reaches this MOAB some other way (its bucket span / the blast's instant first pass).
    TRIED 2: a per-circle grid_hit (each MOAB circle offset tested with its own radius): mortar_040 MATCH again but 636
    break (2411 -> 1776), e.g. wizard_032 rt 218 MOAB health 112 vs clone 110 (pierce 5 vs 4: an extra hit) and
    ability_ace_040 "0 vs 36 throws". Extra MOAB hits are wrong in general: the game's broad phase must be the
    centre test, and this blast reaches 446 through something else (its position, or a second bucket pass).
  - wizard_040 rt 1075: a bloon at 0 health hit again before it goes (pendingDamageTasks, see Obyn).
  - ezili_l10_r40 rt 464 / l20_r80 rt 1087: round-end cash (game +521, clone +141; l20 +1400.2 vs
    +180.2, the difference 1220 = that frame's HX amount at l20).
  - sky_052 (and likely sky_320 / sky_rod_super): an Explosion hits a bloon already at 0 health (as
    wizard_040).
    (2026-12-01) sky_052 rt 436 in detail: Skywarden 0-5-2 shot 896 expires at frame 453 and makes ThunderLightning
    916 (hits Black 889 to 0 health, "HB 889 Black True") and Explosion 925 (model pierce 10, P shows 10.5) at
    889's spot. 925 first collides in frame 454 (H lines after F 453: 889 at 0 health, no pierce cost, then Black
    909 10.5 -> 9.5); 889 stays in the L lists through rt 437. The clone's state at rt 436 has two projectiles
    there, pierce 1.0 and 6.0: its Explosion collided in its creation frame (4.5 spent) and the game's 739 (pierce
    1, z 20, at the same spot) is still listed. Next: when an Explosion made by an expiring shot's on-expire
    projectile first collides, and what removes 739.
    (later) Not timing: the Explosion's pierce. CreateDistanceProjectileOnExhaustFraction measures the tower to the
    shot's Target; the clone found no Target when the shot's hit had destroyed it and used n = 0. Fixed by
    P-PERDISTGONE (RRBTD6_NO_PERDISTGONE): sky_052 and sky_rod_super MATCH, full Mac regression 2347 -> 2349. sky_320 rt 2541 is something else: Windlash arrows 1857 / 1878 (radius 2, 675
    speed, parallel 2.3 apart, made 2539): in the game 1857 hits only Yellow 1383 and 1878 hits Red 1067 and Blue
    1273; the clone's 1857 also takes one of them (game 3 / 2 pierce, clone 2 / 3). Next: the arrows' first-frame
    collision sweep (spawn spot to moved spot) against those bloons.
    druid_upgrades_r30 rt 2310: tornado 1831's first hit (no damage) a frame apart.
    (2026-12-01) Detail: 1831 (pierce 60, radius 7, made 2309 at (-121.04, -33.17), PT 1742 valid) hits its Target, Black
    1742 at (-140.32, -22.9), 22.7 away, in its first pass at 2310 (H 1831 1742 1 59) before shot 1860 pops it. The
    clone's tornado (uid 115) has no Target and its grid query at its prev spot finds no candidate. Next: how the
    tornado meets its Target at that distance (a Target-collision behaviour on the Druid's tornado, or its emission).
    (later, 2026-12-01) Not a Target rule: projectile ORDER. All five weapons threw at 2306 (animationOffset 3) and
    released at 2309; the game made them as Weapon (1757-1813), Lightning (1821), Tornado (1831, attack 1),
    BallLightning (1847), SuperstormTornado (1860): W index order (attack 0: Weapon, Lightning, BallLightning,
    Superstorm; attack 1: Tornado) is NOT the release order. The release follows the process list: Lightning came with
    the 2xx upgrade, the Tornado Attack with 3xx, BallLightning 4xx and Superstorm 5xx are weapons added to the kept
    attack 0 later (P-NEWWEAPONS' weapon_born stamps). So the Tornado collides before the Superstorm and gets Black
    1742 first. The clone emits attack 0's weapons, then attack 1, so its Superstorm (uid 113) pops 1742 before its
    tornado (uid 115) looks. Fix to do: release delayed throws (and fire weapons) in stamp order across attacks
    (weapon_born / attack_born), i.e. the towers_phase attack loop iterating (attack, weapon) by process-list stamp.
    FIXED (2026-12-01, HYPOTHESIS P-RELEASEORDER, RRBTD6_NO_RELEASEORDER): after a tower's attack loop the shots it made
    that turn are stably reordered by their weapon's stamp (weapon_born, else attack_born) when it has several attacks
    and a young weapon; uid / cseq handed out again in that order. druid 35/35; full regression nothing lost (the
    Sanctuary map recordings that differ are the map-features agent's work in progress: they differ with it off too).
  - combo2_big rt 410: StickyBombExplosion (model pierce 10) has 13 in the game (Stronger Stimulant's +3?);
    adding pierce_all to effects[].projectile didn't change it (the clone's 10 comes another way) and
    pushed combo7_lotus to 13 where the game has 10: reverted (RRBTD6_NO_PIERCEEFFECTS draft).
  - combo_abilities rt 243: Berserker Brew (+1 dmg, 40 shots) still on shot 751 in the clone, off in the
    game (739 does 3, 751 does 2 to ZOMG 516); one state frame.
  - map_haunted_beast_402_r60 rt 3135: a Zebra-regrow pop's cash, game +19.000000476837 (f32 just above
    19, as 95 x 0.2f32 in f32), clone +19.0.
  - Grand Sabotage FIXED (ActivateDamageModifierSupportZoneModel, kind tag_damage). DanD's level-11+
    zone of that type has a DamageModifierForBloonStateModel with no states (bloonStates []): no effect
    in dand_l11-l14, left unported.
  - map_sanctuary_rosalia (hero_maps_bm) rt 474: Kinetic Charge 212 spends its pierce a frame early in
    the clone (bloons agree).
- Lives set pending/lives (2026-11-30, 41 recordings, one late-round scenario per tower set, F lines with
  lives + BM lines): 41/41 strict after two fixes it found: abilities' livesCost (Sacrificial Totem 10)
  and Hex pops paying every layer (ezili_l10 rt 464). Add `lives` to the regression run.
- Lives batch 2 (pending/lives, +34: every hero *_l20_r80 and *_l10_mk): FIXED Benjamin's Skimming
  (SkimBloons.OnBloonCreate, +1 a spawned bloon) and a Trojan-stripped bloon leaking its own leakDamage
  only (benjamin_l10_mk). lives 72/75 + those. OPEN dand_l10_mk rt 3062: Green 963 (a Black's copy, last
  hit at 2422 by LightningProj 1271, no BM statuses at all) leaks for 2 lives in the game, 3 in the clone;
  later Green leaks cost 3 on both sides. Look at GetModifiedTotalLeakDamage for a copy (its lowestLayer /
  layer bookkeeping; 2026-11-30 later: likely 1 extra shield point instead, see below). Not ReduceLeakDamage (the Taunt's 0.5 mark isn't on it); a draft for that mark
  (half, ceil) changed nothing here and was dropped.
  (2026-11-30, LEAKDBG on a Mac copy) The clone's Green has lowest 3 = its layer (no regrow), so a leak counted to
  lowest (as cash_in_paid) changes nothing. Likelier the shield: the MOAB at rt 1898 (the round 39 -> 40 frame) costs
  616 before the shield in the clone, 591 after in both, so a 25 shield empties there. A 2-life Green means the game
  had 1 shield point again by 3062. ShieldPerRound.OnRoundStart (@0x180f29c40) is the clone's rule (skip when
  Simulation +0x260 hasTakenLeakDamage). So check which round the 1898 leak counts for in the game (before or after
  RoundStart in that frame) and the MK shield numbers (mk_shield: starting / max / perRound).
- (2026-11-30 later) Ruled out for the DanD shield family: ProjectileCreateShieldOnPop is only on DanDMonke
  19 / 20 (shield_on_pop [1, 100]), and DanDMonke 10's model graph has no behaviour type naming shield /
  lives / leak / health. dand_quad (map_quad_dand_l10_r40, level 10, no knowledge, CHIMPS) still
  absorbs 5. Next: GameModel / the CHIMPS mode's shield fields, and DanD's level 1-10 abilities.
  No shield exists there without knowledge (modes: no shield fields; mk_sim empty), so read the 6 as
  LEAK DAMAGE instead: 6 = Black 1 + ONE Pink 5 (the clone's 11 = 1 + 5 + 5). Look at
  Bloon.GetModifiedTotalLeakDamage / leak-damage children walk for a bloon a DanD effect touched
  (or a child already counted / despawned that frame), not at shields.
  FOUND (decomp research/dumps/decomp/Bloon/GetModifiedTotalLeakDamage@180fb3710.c): the leak is
  BloonDegradeStepper.GetStep(bloon).GetEffectiveHealth(), the CURRENT DEGRADE STEP's effective health,
  not a children sum. A Black's single chain Black>Pink>Yellow>Green>Blue>Red is exactly 6 layers: the
  game's 6 for Black 411, while 434 cost 11. Next: decompile BloonDegradeStepper.GetStep /
  BloonDegradeStep.GetEffectiveHealth and see why 411's step (spawned 871, never hit) differs from 434's
  (a step cache keyed by model, a shared stepper reset by a DanD effect?). The same rule likely gives
  dand_l10_mk's Green leaking 2 vs 3.
  Decompiled both (research/dumps/decomp/BloonDegradeStep/GetEffectiveHealth@180faf9f0.c,
  BloonDegradeStepper/GetStep@180fc7e10.c): GetStep looks the step up by the bloon MODEL NAME
  (bloonDegradeStepsByName); GetEffectiveHealth = maxHealth + every descendant step's, computed ONCE and
  cached in the step (effectiveHealth != -1). So a plain Black is 11; 411's 6 means its model name maps to
  a step whose chain has one Pink (a different Black model, e.g. one made by a mutation / DanD effect), or
  the cached value was computed while that model's children list was different. Check 411's model name in
  the recording (M / PO lines around its spawn at 871) against 434's.
- dand_l10_mk extra shield point (2026-11-30): set_Shield (@0x180b534e0) is called only by
  MapSaveLoader.LoadMapSaveData and ProjectileCreateShieldOnPop.OnBloonDegrade (ported; DanD 19-20 only).
  GainShieldOnAttackModel is SwordOfPower's. So the point comes from a direct write to the shield field
  (TakeDamage / ShieldPerRound inline) or the leak value; next: xrefs on Simulation's shield field.
- (2026-12-02, [read] run) dand_l10_mk rt 3062 / dand_quad rt 1281 port plan. Read Bloon.Leaked (@0x180fb48b0) and
  Simulation.TakeDamage (@0x180b50840, re-read in full). Leaked: leak = BloonModel.GetTotalLeakDamage ->
  CalcDamageFromBloon; Tower.OnPreLivesLost per tower, LeakDamageMultiplier.CheckMutator (if any true the leak is
  recomputed), then Tower.GetModifiedLeakLivesLost per tower, CalcDamageFromBloon again, then
  max(x, 0) -> TakeDamage(leak x the product of the bloon's behaviours' multipliers (type at +0x130 check)).
  NEW: Simulation has TWO shields: shield (+0x270) and extraShield (+0x278). TakeDamage order: shield > 0 or
  extraShield > 0 enters the shield branch: shield -= dmg; if shield < 0 the overflow goes to extraShield
  (extraShield -= overflow; a still-negative extraShield zeroes and its overflow hits health); shield is then
  set to 0. NOTE the branch is entered when only extraShield > 0 (shield 0): shield goes to -dmg, overflow = dmg,
  so extraShield absorbs it. The clone (game.rs ~29455) models shield only ("extraShield is never set here").
  No decompiled Simulation method writes +0x278 (set_Shield writes +0x270 only, capped by GetModifiedMaxShield =
  maxShield + max(maxShieldMods)); RoundStart / RoundEnd / ResetHealth don't touch it either. So who fills
  extraShield is the open question; the missing 1 point (dand_l10_mk) and 5 points (dand_quad, no knowledge)
  fit extraShield, not leak math. PORT PLAN: (1) find the writer: grep the decomp for stores at +0x278 on a
  Simulation (candidates: ProjectileCreateShieldOnPop / Bloon.Degrade / Tower sell or Mana Shield code via a
  KonFuze set_Value on `extraShield`; also the Simulation constructor and MapSaveLoader); (2) add
  `extra_shield: f32` to Game, applied in the leak path exactly as TakeDamage above (shield first, then
  extra, then health; noLivesLost bookkeeping unchanged); (3) set it where the writer does, behind
  RRBTD6_NO_EXTRASHIELD; check with `sh tools/rec/compare.sh lives` and mk_up (dand_l10_mk, dand_quad).
- FIXED round-end / leak cash family (2026-11-30): Desperado's Vigilante (OnBloonLeaked pays 2x worth,
  GetModifiedLeakLivesLost caps Rainbow-and-under leaks at 1, lives-lost hooks only on a real loss).
- Mermonkey damage multiplier (mermonkey_040_mk rt 623, mermonkey_050_mk rt 607): no statuses on the MOAB
  (BM), base 8 + Moabs 8 (040) / 15 + 15 (050); the clone's hit is 17.6 = 16 x 1.1 / 33.75 = 30 x 1.125, the
  game's 18 < d <= 19 / 37.5 (= 30 x 1.25). Look at the Mermonkey damage scaling the clone applies (where the
  1.1 / 1.125 come from) against the game's. Found: ScaleDamageWithTime (scale_damage [1, 0.75, 3]):
  GetDamageMultiplier (VERIFIED-DISASM @0x180cd98c0) = clamp(base + (Simulation.time - startedAt + 1) x
  scalePerSecond / 60, low, max); Initialise (@0x180cd9a10) sets startedAt = Simulation.time and base = the
  model's +0x38. The game's multiplier fits 20 frames (050) / 10-15 (040) where the clone's pr.age gives 10 / 8;
  adding just the +1 breaks mermonkey_032, so the clone's age start differs (a pooled object's Initialise, a
  returning trident's restart?).
- supermonkey_500_mk (mk_t5 / lives, Standard): pop cash +142.5 at rt 290 = three Ceramics x 1.5. BM lines
  show BonusCash on bloons: the Sun Temple's Support group (TempleTowerMutatorGroupTierOne/Two
  Support_15001: AddBehaviorToTowerMutator with BonusCashZoneModel x1.5, stackName TempleBonusCash /
  TrueTempleBonusCash; range = towerModel.range, BonusCashZone.GetRange @0x180c36130). The clone's
  temple_created presets Support's worth to 0; giving it 40001 (with the zone exported into TempleMut)
  turned the zone on but also the group's other mutators, which the game doesn't show (weapon 5 throws
  55 vs 11), so reverted. RESOLVED which group: MonkeyTemple.OnInstaPlacement (@0x180d3fb40) presets the
  4xx model's sets 1/2/4 at the preset and 8 (Support) at 0 (as the clone), and for a tier 5 the 5xx model's
  all four: the zone is the True Sun God's tier-two Support group, which the clone already applies; only its
  BonusCashZone (TempleMut cash_zones) is missing. Semantics from the BM lines (rt 270-290): the zone's
  mutator stays on a bloon while within towerModel.range (70 with knowledge; the MOAB at 69.8 keeps it); a
  degrade that keeps the object (MOAB 1088 -> its first Ceramic) removes it BEFORE that layer's cash (the
  MOAB layer pays 1, not 1.5) and the zone doesn't give it back to that object while it stays in; the new
  children (1727 / 1737 / 1747) get it at the zone's next tick (same frame as made) and pay 1.5 x their
  worth when popped. Needs per-object zone membership (enter / exit), not a range test at pop time.
- Round-end cash family (older notes) (mk_up desperado_022/202_mk +762, supermonkey_500_mk (mk_t5) +190,
  druid_paragon_mk +100, sniper_paragon_mk +200, bananafarm_022/202_mk +22.1): cash stays flat through the
  round on both sides and jumps at the round change. desperado_022_mk rt 1837: MOAB (hp 113, dist 1098 =
  the leak point) leaks; the clone pays nothing (no staged cash), the game 762 = 2 x 381. Lead:
  AbilityCancelLeakModel / ActivateNearbyOnLeakAbilitiesOnAbilityModel (45 / 22 with all knowledge vs
  18 / 11 base): a knowledge pre-leak ability cancelling the leak and paying the bloon's worth.
  supermonkey_500_mk rt 292: the clone stages 380 for the four Ceramics popped that frame, the game 570.
- Mac-only DIFFs are gone: the PC gives the Mac's results (mk_maptowers, t5_maps, mk_t5); RRBTD6_REC_FD
  prints a per-frame sim digest for future platform diffs.
- Game self-nondeterminism: same-seed re-records (pending/hero_maps_bm) of 14 hero_maps DIFFs: the
  game's own bloon states part between launches in 7 (peninsula_psi 2802, cargo_silas 2030,
  erosion_corvus 2462, fourcircles_etienne 1000, resort_etienne 763, encrypted_etienne 829,
  muddypuddles_obyn 1786); past those frames an old recording can't be matched. map_peninsula_psi
  MATCHES its re-record. Reproducible (clone bugs): dand_quad, sanctuary_rosalia, chutes_corvus,
  coveredgarden_corvus, erosion_etienne, endoftheroad_etienne, firingrange_etienne.
- dand_quad (hero_maps_bm, 2026-11-30 later): first difference now rt 1281, lives. Game losses: 616 (MOAB, rt 851),
  then Black 411 (spawned 871, never hit: no HP / M / S lines) costs 6 at 1281 and Black 434 costs 11 at 1283; another
  6 at 2123. The clone charges 11 for both. So 5 of 411's 11 are absorbed: a 5-point lives shield present in a
  no-knowledge CHIMPS game (dand_l10_mk's 25-shield / 1-point puzzle is the same family). TRIED: DanD's Taunt
  (ReduceLeakDamage mark x0.5, ceil) on the leaking bloon: the clone's Blacks carry no effects and the game's 411 was
  never hit, so not that. Next: what gives a shield without knowledge (GameModel / CHIMPS startingShield? DanD level
  1-10 behaviours? set_Shield callers besides ProjectileCreateShieldOnPop) and when it refills (ShieldPerRound).
- dand_quad rt 2684: DanD's lightning (targetLast off) asks for TargetType.random (static 0xa8);
  the game's bounce picks [1736, 1503] skipping 1743 (prev_dist 196.0033, 0.0033 into segment 28).
  (2026-12-01) DONE, HYPOTHESIS P-LTNTPREV: Quad's path 0 is nonTargetable to point 166 (dist 196.14); 1743 is newer
  than the bolt, so at the bounce it still has the flag its last Bloon.Process set (frame-start 196.0033, in the
  tunnel); the clone read it at its moved 196.52. The bounce's nonTargetable test now uses prev_dist for bloons
  newer than the bolt. map_quad_dand (hero_maps, hero_maps_bm) MATCH; full Mac regression 2341 -> 2343.
  RRBTD6_NO_LTNTPREV.

### REGRESSIONS ON THE MAC (2026-11-29)
- Builds / regressions run on the owner's Mac (~/rrbtd6-regress, ssh -i ~/.ssh/verity_mac
  evan@10.1.10.221; sync the repo with `git ls-files -z | tar --null -cf - -T - | ssh ... tar -xf -`, the
  .rec files the same way; RRBTD6_JOBS=8). After a tools/assets/build_game_data.py change, rebuild the knowledge subsets the harness reads (`python -I tools/rec/mk_subset.py build <masks> --force`, the full set ffffffff,3fffffff,3fffff,1fffff,1fff,7fff included) and game_mk_all.json: `python -I tools/assets/mk_mutate.py local_extracted local_extracted/decoded_mk_engine` then `RRBTD6_DECODED=local_extracted/decoded_mk_engine RRBTD6_GAME_JSON=game_mk_all.json python -I tools/assets/build_game_data.py local_extracted tutorial <root>`, compact it, and copy it (and game.json) to the Mac's local_extracted/game (refreshed 2026-11-29; the Mac's was from 11-28; MK counts unchanged). Mac baseline (0.697, with DetMath: sim trig / powf return Windows' CRT bits) matches the PC's except mk_maptowers 24/26, mk_t5 74/75, t5_maps 24/25 (left Mac-only differences, check on the PC before chasing). The root sets (dart, boomerang) aren't copied.

### OPEN one-frame differences (2026-11-28, small leads)
- monkeyace_040_ab_mk / monkeyace_050_ab_mk rt 401: the Ace's PM spot the frame after the ability
  (steps 0.93, 1.12, 0.75, 0.94: two steps' worth over 401 + 402, so only the logged spot at 401 is
  ahead; the non-knowledge ace_040 / 050 match). Look at what knowledge does at Ground Zero / Tsar.
  (2026-12-15, SETTLED as P-GZPMSWITCH, sim-fixes-done.md) Not knowledge: every Ground Zero / Tsar Bomba cast does it
  (types_t*/ace_040 rt 693 -> 694, 2793 -> 2794). The ability's GroundZeroBombBuff.Activate (58.2 @0x181169890) adds a
  tower mutator; the plane is off its path the next Process, as after the boss stun / Glacial freeze mutators. Open:
  which call under Tower.UpdatedModel (@0x180d17cb0) clears the supplier. (The MK recordings more_mk / mkt_military
  ace_0x0 match with the patched game.json alone.)
  (2026-12-02, read lane) What knowledge changes (research/dumps/mk/all.mkdump, MonkeyAce-040/-050 `AbilityModel`):
  only the ability's attack (`ActivateAttackModel`/`AttackAirUnitModel` weapon): projectile pierce +1 (and the
  explosion child +1, Tsar's SlowModel lifespan 480 frames), ability cooldown x0.97 (35 -> 33.95), and the weapon
  rate scaled (99999 -> 87299, rateFrames 5999940 -> 5237947). Nothing touches the plane's PathMovement, speed or
  the AirUnit; the main attack gets Wingmonkey (+1 targetType, WingmonkeyPatternModel, offsetStart 180, faster
  dart, rate x0.873) and the bomb attack pierce +1 / rate x0.873. ActivateAttack.Activate (@0x180e01df0) sets each
  weapon's lastEmission to INT_MIN then Weapon.ApplyStartingCooldown (@0x180c4e660: only if model+0x71, lastEmission
  = now, + startingCooldownFrames - rateFrames when startingCooldownFrames > 0), so the only timing knowledge feeds
  into the ability is the weapon's rateFrames (5237947, not 5999940) and cooldown; neither moves a plane. The game's
  PM at 396-404 is smooth (tpf 0.0019894 constant, steps 0.99-1.00, no kink at 400-402; the recording is the same
  track as mk_t4/monkeyace_040_mk shifted one frame, so nothing happens in the game at the ability). So the lead is
  a clone-side extra/irregular step (the clone's steps 0.93 / 1.12 / 0.75 / 0.94 are not the game's constant 1.0).
  Plan: run the clone on monkeyace_040_ab_mk with the PM dump and print its PathMovement `t` per frame 398-403: if
  its tpf changes at 400-402 the cause is the ability's Process order (an Attack added at the ability activation
  moving/priming the plane, "Attacks the tower has when its plane first moves come before its PathMovement"); if t
  stays linear the difference is the heading/position truncation (TruncateVector2) after the ability's Ground Zero
  (fires from the tower, not the plane). Not a knowledge-model gap.
  (2026-12-02, research lane, plan run; NO PORT, cause pinned down but not its trigger.) The game's PM lines
  of monkeyace_040_ab_mk / _050_ab_mk, frames 399-403: t is linear (tpf 0.0019894368 every frame, so the clone's
  linear t is right; the earlier "steps 0.93/1.12/0.75/0.94" are the GAME's position steps), but at rt 401 the
  plane's heading is `110.843` and x/y are 3-decimal values (-140.636, -105.906) while the on-path frames have
  float-noise values and headings (ace_040 at the same index: `110.84375`, -140.82341, -105.836). That is the
  OFF-path branch of PathMovement.Process (@0x180d58bd0 line ~187-278: step catchUp x speed x DT = 1.2 along the
  heading, TruncateVector2(3), heading truncated to 3 places) which then rejoined in the same frame (onPath 1 in
  the logged line, goal within the step and < 25 deg), so the next frame is on the path again (0.752 step back to
  the circle). So at the START of Process 401 the game's onPath was false. Only two things clear it in the
  decompile: (a) FindCurrSupplier (@0x180d583f0, called every Process via SetupPathSuppliers @0x180d599b0) found
  the current supplier's target id no longer equal to the tower's target id (+0xc8) and re-picked one (onPath = 0,
  tpf recomputed to the same value, t untouched); (b) Process line 61-71: the current supplier's vcall +0x9e8
  returned true (onPath = 0, tpf recomputed, t untouched). The clone has neither (a)'s transient mismatch nor (b)
  (fly_pattern only resets on pm_switch / pattern change). Facts that narrow the trigger: it happens only with
  Monkey Knowledge (the non-MK ace_040/050 ability at rt 120 has no hiccup; no other MK recording has an Ace
  ability, so it is MK + ability at rt 400 -> off-path at 401); MK gives the Ace a 4th TargetType "Wingmonkey"
  (intID -1) plus the Wingmonkey pattern on the attack (mkdump), and Tower.UpdateTargetType (@0x180c19880) is
  the only code that rewrites the tower's target id (callers: Tower.Initialise / UpdatedModel / SetSaveData /
  SwitchTargetSupplierOnUpgrade / Submerge / CreateTower...; none is the ability path in the decompile).
  Open: the vtable slot +0x9e8 of PathSupplier subclasses (CirclePattern has no decompiled override; the slot's
  name is unknown, needs the il2cpp dump of PathSupplier's vtable) and whether the ability activation calls
  Tower.UpdatedModel (MK ability cooldown x0.97 mutation). Without that the one-frame off-path would be a
  recording-fit; not ported. Next step (new read chunk): map vtable +0x9e8 / +0x8f8 of PathSupplier to names.
  (2026-12-02, read lane, slots NAMED; no port.) Vtable offset = 0x138 + 16 x slot (slot numbers from
  `python tools/il2cpp/methods_of.py <Type>`, live 58.0 build; NB research/dumps/methods-all.jsonl and
  addr_map.json VAs are an older build: disassembling or decompiling those VAs gives garbage, use methods_of /
  `decompile.py Type::Method`). So in PathMovement: +0x8f8 = slot 124 = `GetName` (string, first TargetSupplier
  virtual; every PathSupplier subclass overrides it, CirclePattern @0x1810e8530 / WingmonkeyPattern @0x181131670
  just return a cached string literal); FindCurrSupplier compares it (String.Equals) with the target id (the
  PathMovementModel +0x60 string when non-empty, else the tower's +0xc8). +0x9d8 = slot 138 = `GetPathLength`
  (float, the tpf divisor). **+0x9e8 = slot 139 = `PathSupplier.RecalculatePathSpeed`** (bool); the next slot
  140 is `UseTowerPosition` (overridden only by CenterElipsePattern and FigureEightPattern, reads the model
  +0x4c), 141 `GetPathPosition`. Nothing overrides slot 139 in CirclePattern, CenterElipse, FigureEight,
  FighterPilot, PathMovementFromScreenCenter, PathSupplierHeli, TakeOffPath or WingmonkeyPattern (checked slot=139
  in each type's methods_of), and the base `RecalculatePathSpeed` @0x18052be90 is a folded `return 0`. So
  branch (b) of the rt 401 note (Process line 61-71, vcall +0x9e8) is DEAD in 58.0: it can never set onPath = 0;
  the only possible trigger for the one-frame off-path is (a), FindCurrSupplier re-picking because
  GetName(current) != target id, i.e. the tower's +0xc8 target id (rewritten only by Tower.UpdateTargetType,
  which Tower.UpdatedModel @0x180c1a0d0 line 302 calls) changed at rt 400-401. Ability.Activate @0x180df7e20
  and ActivateAttack.Activate @0x180e01df0 contain no Tower.UpdatedModel / UpdateTargetType call (their calls are
  Tower.OnPreLivesLost/OnLivesLost, ApplyStartingCooldown, AddProcess); callers of Tower.UpdatedModel are not in
  the decompiled set (it is reached through the model-updated callback, e.g. a mutator/knowledge re-apply), so
  whether the MK ability path ends in UpdatedModel is still unread. NB `+0x8f8` in ActivateAttack / Attack /
  HeliMovement decompiles is a different class's slot (Attack.SetActiveTargetSupplier etc. call TargetSupplier
  GetName on a TargetSupplier); only the PathMovement uses name PathSupplier slots. Remaining open (needs a
  recording or the Wingmonkey/target-type reads, nothing portable now): which call rewrites the Ace tower's
  target id around rt 400 with MK (Wingmonkey is the 4th target type, mkdump).
  (2026-12-02, read lane, callers of Tower.UpdatedModel / UpdateTargetType; 58.0 VAs Tower.UpdatedModel 0x180d2bc10,
  UpdateTargetType 0x180d2b3c0, PathMovement.UpdatedModel 0x18109fb80, decompiled with decompile.py; 57.4 twins
  @0x180c1a0d0 / 0x180c19880 / 0x180d59ed0 read the same.) NB `xrefs.py` takes the INSTALLED build's VAs: with the
  57.4 VAs it prints nothing. Direct callers of UpdateTargetType (58.0): Tower.Initialise (0x180d21620),
  Tower.LateSetSaveData (0x180d22d90, save load) and Tower.UpdatedModel itself; so at run time it only follows
  UpdatedModel. UpdatedModel has NO direct caller: it is Tower vtable slot 20 (+0x278 = 0x138 + 20*16), called by
  Mutable.ApplyMutation (57.4 @0x180f353b0 ~line 213, and via Mutable.UpdateModelIfDifferent) whenever the mutated
  model differs, i.e. after a mutator add / remove / expiry (AddMutator, RemoveMutator, RemoveExpiredMutators,
  RemoveMutatorsById, CopyMutatorsFrom call ApplyMutation). Ability.Activate / ActivateAttack.Activate add and remove
  no mutator, so an MK Ace ability only reaches UpdatedModel if some mutator on the Ace changes at rt ~400 (none known).
  And even then it cannot move the plane: UpdateTargetType keeps the current id (+0xc8, or lostTargetType +0x208) when
  the model's targetTypes still contain it (`String.op_Inequality(+0xc8, id)` false -> return; Wingmonkey only ADDS a
  4th type), and PathMovement.UpdatedModel only stores the new model at +0x50 (no re-pick, no t reset). So the UpdatedModel
  route is ruled out as the off-path trigger; the rt 401 one-frame diff stays open (needs a recording with PathMovement
  fields logged at 399-402). No port.
- monkeysub_050_mk rt 2205: projectile 3328 (no target at 2204) snaps onto White 3358, a child made
  that frame, in the game; the clone's takes no target that frame.
- map_quad_dand_l10_r40 rt 2685 (2026-11-29): LightningProj 1757 (made 2683, PT Red 1503, 1 bounce
  left) hits 1503 at 2684 and sits at its spot at 2685; the clone's bolt (uid 67, DBGE "DBGAIM
  bounce rt 2684") bounces on to copy 1743 (clone 444) instead, so the Red and the bolt swap spots.
  The game's LG line has the family's shared list as 1740, 1755 (two layers); the clone's has only
  [202]: a sibling bolt of the family claimed another layer in the game (1740, likely one of 1503's
  copies 1736 / 1743 / 1750 made 2681) that the clone's family never claims. Next: list the family's
  bolts and splits at 2683-2684 in both.
  (2026-12-02, read lane, Lightning.Process @0x180cc84d0 / CreateSplit @0x180cc7cc0 / Initialise @0x180cc82d0 /
  HaveAlreadyCollidedWithBloonInLineage @0x180cc80a0 / BloonFilter @0x180cc7c60.) sharedCollidedWith is the
  behaviour's field +0x90, a list of LAYER IDS (Bloon +0x170 layerId; Bloon +0x180 is its lineage list of layerIds,
  Bloon.UpdateLayerId @0x180fb72d0). Initialise does NOT set +0x90 (it sets only lightningModel +0x68), so the list
  comes from somewhere unread (a field initializer / the projectile copy path; no decompile of it in the dump).
  The only place the list is passed on is CreateSplit: the split's Lightning gets `+0x90 = parent's +0x90` (same
  reference), after `+0x198` (the projectile's owner / generation int) is copied and before the split's own Process
  runs. Process (after delayFrames, hitTarget off): GetTargets(BloonFilter, lightningModel +0x30 count, range at
  lightningModel +0xa8 / +0x30 by targetLast); the FIRST valid target becomes this bolt's own Target (SetTarget) and
  its layerId is added to +0x90; every further target gets a CreateSplit(...) (called BEFORE that target's layerId is
  added to +0x90) and then its layerId is added. BloonFilter rejects a bloon when HaveAlready... is true: any id of
  the bloon's lineage list (+0x180) equals any id in the shared list (so a bloon whose lineage contains a family
  layer is skipped, children of a hit layer too), then the usual filter list (+0x178 models). So within a family
  every bolt, split and split-of-split shares ONE list and adds every picked layer to it; a bolt not made by
  CreateSplit (a fresh LightningProj made by CreateProjectileOn*/Emission) is a different family with its own list.
  The clone does the same in `lt_shared` keyed by `lt_group` (game.rs ~9929 / ~10053, extend(layers) for all n
  picked), so the model matches the decompile; the 2685 difference is WHICH bolts belong to one family. Game list
  [1740, 1755] = two layerIds (1740 is a 1503 copy's layer; the layerId of a copy 1736/1743/1750 made 2681 is
  the layer it was made as), so in the game 1757 shares a list with a bolt that picked 1740 (a sibling of 1757's
  family, made from the same contact), while the clone's 1757 (uid 67) has group list [202] alone: its
  `lt_group` came from a different parent. Port plan: print `lt_group` of uid 67 and the bolts around 2681-2683
  (DBGAIM line) and compare with the game's LG lines (the family = bolts whose LG shared lists are the same
  ref); the clone must assign `lt_group` from the parent bolt ONLY in CreateSplit, and must NOT inherit it when a
  LightningProj is made by CreateProjectileOnContact / OnExhaust (DanD's BasePlusLightning); check where the clone
  copies `lt_group` into a child (grep lt_group) and whether a bolt made by a copy of the parent projectile (the
  "projectile copy" path) shares the list in the game (unread: the +0x90 field's initialisation, Lightning
  ctor / Clone not in research/dumps/decomp/Lightning; decompile `Lightning::.ctor` or `ProjectileBehavior::Clone`
  first).
  (2026-12-02, read lane, +0x90 init read on the INSTALLED 58.0 build: the Lightning decomps with `@180cc..`
  addresses are 57.4 vintage, the 58.0 ones are `@180fe9..`/`@180fea..`; I decompiled the 58.0 Process
  @0x180fe9e50, CreateSplit @0x180fe9660, Initialise @0x180fe9c50, UpdatedModel @0x180fea910, OnDestroy
  @0x180fe9e10, .ctor @0x180fea990, BloonFilter @0x180fe9600: same logic as 57.4.) Result, negative:
  * .ctor sets only `hitTarget (+0x88) = 1` plus the Entity base's event list (+0x30); NO `+0x90` store.
  * Initialise = ProjectileBehaviorOnEmit.Initialise (@0x180c897d0: EntityBehavior.Initialise, projectile +0x60)
    + `lightningModel (+0x68)`; UpdatedModel only stores +0x50; OnDestroy only clears effectMaker (+0x80).
  * Process writes +0x80 (effectMaker, lazily from projectile +0x48 GetBehavior), +0x78 (delay), +0x88; reads
    +0x90 with a null test whose null branch is the NRE throw (swi(3)), so a Lightning that reaches its first
    Process always has a non-null list: it is created by the code that builds the projectile / its behaviours
    (not Lightning's own methods; not in any decomp we have, grepping the decomp dir for sharedCollidedWith
    hits only Lightning). CreateSplit (58.0 @0x180fe9660) emits the split projectiles through the model's
    emission (+0x70) using the PARENT projectile's model (+0x158) and, for each emitted projectile i:
    `child.+0x198 = parent.projectile.+0x198`, then `GetBehavior<Lightning>(child.+0x48).+0x90 = this.+0x90`
    (same reference). Nothing else assigns the field, so a root LightningProj made by CreateProjectileOnContact /
    OnExhaust / a weapon has whatever the projectile builder gave it; it cannot share with the parent bolt unless
    that builder passes the parent's list (no evidence of it in Lightning's code).
  * Clone check: game.rs 9929 uses `lt_group == 0 ? own uid : lt_group` (lazy per-root list) and 10114 sets
    `pr.lt_group = group` only on CreateSplit children; 34424 inits 0. That equals the decompile (root = own
    list, split = parent's). So 1757 sharing [1740, 1755] means 1757 IS a CreateSplit child (or parent) of a
    bolt that picked 1740 first. The remaining step is runtime, not reading: print `lt_group`/uid of the
    DBGAIM bolts at 2681-2683 and check which clone bolt CreateSplit-ed 1757 (maybe the clone makes 1757
    as a root from a contact/emission where the game's Process split it: an emission-vs-split difference).
    Tool: `python tools/_tmp_fo.py Behaviors.Lightning` prints a type's field offsets.
- helipilot_040_ab_mk rt 3585 (3 bloon frames from 3588, 2026-11-29): Projectile 8624 (PO 3584, speed
  256.8, D (-0.798, -0.603), PT 7061) and a second one start 0.3 off ((5.30, 12.00) vs the clone's
  (5.01, 12.09)); no W line threw at 3584 (an ability / sub-tower shot). Heli 420's HM rotation
  turns -113.87 -> -111.09 over 3580-3584, then jumps to -127.06 at 3585, so the eject offset's
  rotation is the suspect. Next: which behaviour fires 8624, and its origin.
  (2026-12-02, read lane, EmissionWithOffsets.Emit @0x180c3d170) The rotation is fixed per Emit call, not per emission:
  `rot` (uVar15) is set once before the offset loop = FUN_1824b5050(tower, DAT_184f34ce8) (the tower's rotation getter),
  overridden by param_7's chain +0x60 -> +0x48 -> +0x50 -> +0x60 -> +0x10 (a float, when the chain is non-null), and
  again by the loop over the tower's components at param_6[9] (type DAT_184f730a0; each item's component DAT_184f85750
  gives a spot and a rotation, the LAST valid item wins: spot = FUN_181e23380, rot = FUN_181e23490). Every emission i
  then does offset = model.offsets[projectileCount % n] (+0x28/+0x2c/+0x30), `Vector2.Rotate(offset, rot)`,
  AddDisplaySpaceHeight, and Emission.BaseEmit at tower pos + offset. So two shots of ONE Emit call share `rot`; direction
  (+0x3c false) = normalised (target pos - tower pos), same for all. A 0.8 deg difference between the two offsets
  therefore means either two separate Emit calls (second at a different HM rotation) or the component loop yields a
  different spot/rot (display-node eject point). Port plan: in the clone's emit for helis, compute `rot` once per call and
  apply to all offsets of that call; check whether the clone rotates offset i by a rotation re-read per emission (heli
  rotation moved -111.09 -> -127.06 within 3585). Still to read: FUN_1824b5050, the +0x60 chain owner, the component type.
  (2026-11-29) It is weapon 0 (W 420 0 last 3585, rate 33; PO 3584): two shots, 8617 from (-7.96, 29.55) and 8624 from
  (5.30, 12.00), both D (-0.798, -0.603) at 7061, heli at (11.28, 34.28). The clone's 8617 matches; its 8624 is
  (5.01, 12.09): same 23.07 from the heli, 0.8 deg round (-105.8 vs -105.0). So the second emission's eject offset
  is turned by another rotation than the first's (the heli snapping toward its target between them? HM -111.09
  -> -127.06 that frame). Next: print the clone's rotation per emission of that throw.
  (2026-12-02, research lane) STALE LEAD, can't be tested on this recording any more. (1) The clone now diverges
  at rt 2229, 1350 frames before 3585: Yellow 4051 is blown back by Downdraft for 38 WM steps; the game's 38th
  step moves 0 and it is back on the track at 2230 (dist 427.0092), the clone moves it a 38th time (y -64.12 vs
  -62.46). That is the 58.0 MoveWithWind landing limit (speed x speedMultiplier x 1.2, VERIFIED-DECOMP
  @0x1813535c0, game.rs ~29238) against 57.4's 3 x speedFrames that this Nov-28 recording was made under
  (RRBTD6_WIND57 = the old rule; not run: no env prefix in this runner). helipilot_050_ab_mk differs the same way
  (mk_ab 21/25). (2) The per-emission question is answered from the code: game.rs sets `emit_rot` once per
  weapon throw (~27545; a heli's rotation is `fighter_rot` = hm_rot, read once at the throw) and Emission
  rotates every offset of that throw by it (~34103), the same as the decompile's one `rot` per Emit call. So no
  port: the 0.8 deg gap between 8617 and 8624 cannot come from a per-emission re-read in the clone. If it
  survives a 58.0 re-recording of helipilot_040_ab_mk, the cause is the game's two Emit calls (two throws, or the
  component loop at param_6[9] giving a different rot), which needs the unread FUN_1824b5050 / +0x60 chain.
  (2026-12-02, read lane, 58.0 reads: EmissionWithOffsets.Emit @0x180f3d350, Weapon.Emit @0x180f50450, Weapon.SpawnDart
  @0x180f52e40, FireFromAirUnit.EmitPosition @0x180f96160 / EmitRotation @0x180f96270; the 57.4 Emit @0x180c3d170 has the
  same logic.) Emit is (this, def, eject, target, elapsed, owner, weapon, created, doubleShot). (1) ONE EMIT PER THROW:
  SpawnDart calls Weapon.Emit once (doubleShot 0), then once more per whole 1.0 left in missedRate (`while (1 < missedRate)
  { missedRate -= 1; Emit(..., doubleShot 1) }`); a heli weapon at rate 33 frames has no missed frames, so 8617 and 8624
  are the two offsets of ONE Emit call (the model's loop count at +0x40; the two shots lie exactly perpendicular to the
  throw direction D, i.e. a left and a right gun), not two throws. (2) The offset index is the emission's projectileCount
  (+0x84): `if (!doubleShot && (model +0x4c/0x44 || i == 0)) projectileCount++` before the offset is taken, so a
  doubleShot Emit re-uses the marker the throw just used; game.rs ~27371 does the same for `emission.markers`
  ((emits-1) % n, no +double; `abs_markers` is the separate throw-marker path, mortar_040). (3) `rot` (one value per call)
  = the owner Tower's rotation (FUN_182abb470 = tower +0xa0 -> +0x60 -> +0x10, a boxed float), replaced by the weapon's
  owner-transform rotation chain (param_7 +0x60 -> +0x48 -> +0x50 = TransformBehavior -> +0x60 = `rotation` -> +0x10,
  only when non-null), then replaced by each IWeaponBehavior found through the owner's behaviours (param_6[9] =
  Entity.behaviors +0x48 via a LINQ-style filter, FUN_181b8c360) whose EmitPosition (vtable slot 124, +0x8f8) and
  EmitRotation (slot 123, +0x8e8) are both Some; the LAST such behaviour wins. FUN_1823905d0 / FUN_182389c50 are just
  Nullable<float>.Value / Nullable<Vector3>.Value. The only overrides in 58.0: FireFromAirUnit (BOTH: position = the
  AirUnit's transform position via vcall +0x558, rotation = `AirUnit.Rotation` read now, `airUnit` cached at +0x70 on
  first use), UseAttackRotation (rotation only), FlipFollowPath / SwapProjectile / UseParentEject (position only, so this
  loop skips them). So a HeliPilot's offsets turn by the AirUnit rotation at Emit time, and `spot` (the air unit
  position) only gives the direction `Normalize(target - spot)` when the target is valid (else the unit vector turned by
  `rot`). Per emission: currentEjectOffset (+0x78) = the model offset (x, y, z), Vector2.Rotate(rot),
  AddDisplaySpaceHeight(.., z at +0x80), BaseEmit at ejectPoint + that; then the projectile's rotation is set, plus
  `Vector3Boxed.Rotate(random * spread - spread * c)` when model +0x48 != 0. (4) VERDICT: nothing in the decompile can
  rotate the two offsets of one call differently, so the 0.8 deg gap on 8624 alone is neither a rotation nor a
  per-emission re-read. Remaining candidates (need a 58.0 re-recording; the stale Downdraft divergence above blocks this
  one): the second offset's model z (AddDisplaySpaceHeight moves y only, but the gap is mostly x: (5.30,12.00) vs
  (5.01,12.09)), or the clone using a different offset vector (offsets[projectileCount % n], count start after the
  weapon was rebuilt by the ability/MK). No port, no new chunk: the lead stays stale until a 58.0 recording.
- (2026-12-01) etienne_l03_mk MATCH, two causes. (1) Hero XP under knowledge: DistributeXpToHeroes (@0x180b45920)
  passes the share through Tower.TransformXp (@0x180c17c40) before Hero.AddXp: each TransformTowerXp behaviour
  (TowerXpModModel; heroes: MonkeyEducation 0.08 then SelfTaughtHeroes 0.1) does xp x m + xp (@0x180dbd130).
  HX 1248: 420 -> 498.96 (x 1.05 MonkeysTogetherStrong = 523.908), HX 3168 levels him 3 -> 4. Exported as the hero's
  `xp_transform` (build_game_data.py; mk/*.json and game_mk.json rebuilt). The level-up at 3168 is what strips
  Range:Etienne from the pet (P-SYNCFROM: sup_sig(3) == sup_sig(4)). (2) The harness re-ran sync_pets on the placed
  hero after place_at (meant for towers placed at a tier), which counted as a sync at level 3: with EmpoweredHeroes
  he is made at 3, so from 3 -> 3, the support stripped and darts 29 frames from rt 2 (game 32). Heroes now skip that
  call, and `# herolevel` at the level he already has does nothing (Hero.UpgradeToLevel @0x180d2eec0 returns
  before any upgrade when no level is gained).
- (old) etienne_l03_mk rt 3199 (first bloon diff 3270, 2026-11-29): drone 473's BaseProjectile 1949 (made 3169,
  speed 250, lifespan 0.48 s) expires after 29 frames in the game; the clone's lives 32 (0.5333 s),
  because the drone carries Etienne's own RangeSupport "Range:Etienne" (x1.1, range_life; inherited
  from the parent's supports in buff_for). The game's drone has it too (ATR 473 66 from rt 1) but
  loses it at the round start of 3168 (ATR 66 -> 60), not at the one of 1249; Etienne doesn't level
  (DBGXP: level 3 both times) and the drone stays ~22 from him (range 62). Find what removes the
  BiggerRadiusBuff from a drone at a round start (SyncMutators? the swarm drones of 401 gone by
  then?) and drop the inherited support then.
- churchill_l14_r60 / l15 rt 3287 (1 bloon frame each, 2026-11-29): the clone's lingering Explosion
  (uid 612) sits at (-87.58, 32.56), the game's 9958 at (-87.32, 34.11), 1.6 nearer the track, so it
  reaches Purple 9878 (at -111.57) a frame early. The spot comes from the shell, whose path already
  drifts from rt 1118 (projectile 2946 starts 0.2 off: the turret angle). Fix the turret angle first
  (see the Churchill turret notes); these follow.
- mk_up/bucc_paragon_mk (first bloon diff 109, 2026-11-29): the clone's Paragon makes a plane at 62 that
  the game's doesn't (the game's first comes at 183), and that plane pops a MOAB early. Cause: (1) weapons
  carry through the upgrade by (name, nth among the tower's weapons); the 5-0-0's Plane Spawner "Weapon" is
  its 2nd "Weapon" but the Paragon's 1st, so the Paragon's spawner starts fresh (NEVER) and fires at 61;
  the game keeps it with its Attack (W 232 0 last 59, rate 73, paused to 181, plane at 183). (2) The
  upgraded tower's OLD model still acts in the purchase frame before the switch: in bucc_paragon_r40 (no
  MK) the 5-0-0's spawner (rate 60, last 1) fires at 61 and that throw makes the Paragon's plane 807 at
  62, and the Paragon's spawner shows last 61. The clone switches before rt 61's weapons, which matched
  r40 only because a fresh spawner also fires at 61. TRIED: keying by (attack, name, nth in attack):
  bucc_paragon_mk 109 -> 186, but r40 breaks (no plane at 62). Fix both together: let the upgraded
  tower's old model act in the purchase frame, then rebuild its weapons keyed by attack. (Note: the
  game's W lines list a kept weapon first: slot numbers in the throw report differ from the clone's.)
  (later 2026-11-29) TRIED P-PARAGONLATE (old model acts in the purchase frame, its subs removed at that
  frame's start, weapons kept by attack): engineer / tack / wizard / kartsndarts paragons (exact) break
  and bucc r40 still lacks the plane, so the old model does NOT act. A rule fitting both bucc recordings:
  the kept Plane Spawner keeps its old READY time (last + the old rate): r40 1 + 60 = 61 = the purchase
  frame (not paused), so it fires and plane 807 comes at 62; MK 59 + 58 = 117, inside the pause, so it
  fires at 181 and the plane comes at 183. The W line still shows lastEmission 59 at 61 (MK), so the
  game's Weapon keeps a separate cooldown / next-fire time through Weapon.UpdatedModel. Next: decompile
  Weapon.UpdatedModel / Weapon.Process for the field it counts down; then keep weapons by attack and
  carry that.
  (2026-11-29) HYPOTHESIS P-PARAGONRATE, in: Weapon.UpdatedModel (@0x180c51b50) leaves rateFrames
  (+0xa0) alone, so on the Paragon purchase a weapon is kept with its Attack (attack + weapon name, nth
  within it) and a tower-making one (max_subs) holds its old rateFrames until it next fires (WeaponState
  ::hold_rate). bucc_paragon_r40 still matches, bucc_paragon_mk 1926 -> 1689 bloon frames (first 109 ->
  186); boomerang_paragon_mk shows a non-spawner weapon must NOT hold it. RRBTD6_NO_PARAGONRATE.
  Next (bucc_paragon_mk from rt 181): the Navarch's ten Grapple attacks (AttackModel_Grapple1_.. _10_, range
  9999999, Moabs only, rate 0.06 s) are exported as plain attacks: build_game_data only exports MOAB Takedown
  (TargetGrapplableModel + MoabTakedownModel -> `takedown`) inside ActivateAttackModel (the x-4-x / x-5-x
  ability), so the clone's grapples throw every 4 frames (11 throws of Grapple1 by 3600; the game's one at 181,
  MOAB 501 tagged GrappleTagMutator 30 frames at 180, destroyed at 185). Port: export the takedown fields on a
  tier's own attacks too and run Game::takedown for them (hooks, the tag, its hold), then re-check
  bucc_paragon_r40 / _mk and map_*_bucc_paragon recordings.
  (Raw model: AttackModel_Grapple1_ (object 210181) has its TargetGrapplableModel as the attack's targetProvider,
  hooks 1, zomgHooksRequired 2, badHooksRequired 9999999; the export's ability path looks in behaviors.)
  (2026-11-30, decompiled with Ghidra 12.2) MultiHookManager (the Navarch's tower behaviour; fields hooks +0x70,
  availableHooks +0x80, model +0x68, hookReelSpeedFrames +0x78, hookDestroyBloonRadius +0x7c):
  - CanFireAtBloon(bloon, model) @0x180d49b20: n = TargetGrapplable.GetHooksRequired; counts hooks whose
    availableAt (+200) <= Simulation time (+0x38 -> +0x10); fires only when count >= n.
  - SetHooksNoLongerAvailable(bloon, model, ..) @0x180d4a020: for the first n available hooks: availableAt = now +
    model+0x34 + (int)((Distance(from, bloon.Position.xy) - hookDestroyBloonRadius) / hookReelSpeedFrames); every
    other one (index >= n) gets now + model+0x2c (a shared short reload).
  - GetTimeUntilBloonDestroy @0x180d49dd0: (int)((Distance - hookDestroyBloonRadius) / hookReelSpeedFrames).
  - UpdateHooks @0x180d4a610: builds the hook list once from the tower's display (its hook nodes).
  Port plan: tier.multi_hook {count, reel_frames, destroy_radius, reload (+0x2c), extra (+0x34)} from the
  MultiHookManagerModel; per-tower Vec<i64> availableAt; a Grapple attack (export `grapple` = the takedown fields
  from its TargetGrapplableModel + projectile MoabTakedownModel) fires only if CanFireAtBloon, then books the hooks
  and throws a Hook (Game::takedown's hook) instead of a projectile; its target filter skips grappled bloons
  (GrappleTagMutator, 30 frames). Check against bucc_paragon_mk (one hook at 181, MOAB 501 gone at 185, cash 381).
  DONE 2026-12-22 (P-HOOKBOOK, 58.2): the hooks ARE the ten grapple Weapons and +200 is Weapon.blockEmissionUntil,
  which Weapon.Process checks; the used ones are held at 999999999 and all ten come back 600 + reel frames after the
  last free ones are taken. bad/bucc_paragon_bad: Grapple1 at 958, Grapple2 at 1018, Grapple4 at 1078. Saved.
  Model values: MultiHookManagerModel minTimeBetweenHooks 1.0 s, reloadTime 10.0 s (so +0x2c / +0x34 are likely
  their frame counts, 60 / 600). SetHooksNoLongerAvailable's two branches: n == the number of available hooks ->
  EVERY hook in `hooks` gets now + 600 + reel; else the available hooks from index n on get now + 60 and the first n
  aren't touched there, so something else (the hook projectile in flight?) must hold them. Find that before
  porting (decompile the Grapple weapon's projectile behaviours / GrappleEmission.Emit's hook bookkeeping), or the
  port won't give the recording's single hook in 3600 frames. ANSWERED: GrappleEmission.Emit @0x180c41090 calls
  SetHooksNoLongerAvailable(manager, bloon, model, eject) when it fires; with a manager and a live bloon (+0x21 == 0)
  the hooks needed are 1. So with several free hooks the used one stays free and the rest wait 60 frames; when the
  last free one goes, every hook waits 600 + reel. TargetGrapplable.FilterBloon @0x180de4010 counts free hooks
  (availableAt <= now) >= needed, as CanFireAtBloon. In bucc_paragon_mk only MOAB 501 is hookable and the hook
  destroys it at 185, so the port's essentials are the hook (Game::takedown's Hook from the weapon's eject) and the
  grappled filter; the booking only matters with several MOAB-class bloons out. Clone anchor: after the weapon's emit chain in
  towers_phase (before "Once per SpawnDart"), swap the new projectiles for a Hook (Game::takedown's), and a grapple
  check in visible_spot (it already finds the tower by pos).
- combo3_engineer_sniper_mk rt 1760, combo4_beast_mermonkey_mk rt 1404: one projectile frame each.
  (2026-12-02, read lane, from the .rec, no decompile needed) combo4_beast_mermonkey_mk's lead is STALE: the
  recording was re-recorded for 58.0 (Dec 2) and uids 1109 / 1887 / 1403 no longer exist in it; re-check it against
  the new file before reading anything (Mermonkey is on the 58.0 impact list).
  combo3_engineer_sniper_mk (recorded Nov 28, tower not 58.0-impacted): the sentry 9774 shots 10903 / 10910
  (rec lines 240174-240179, D (0.73025, 0.68318) = 43.07 deg, z 7.78) are explained by ONE angle: take each
  offset (game (4.75, -2.10) / (2.70, 0.09), clone (4.20, -1.23) / (1.76, 0.52)) minus the display-height shift
  (0, -z/tan60 = -4.49, i.e. add +4.49 to y): lengths are 5.32 / 5.32 on BOTH sides (so the markers and the shift
  match), the angles are game 26.7 / 59.5 deg (mean 43.1 = the shot direction D), clone 37.8 / 70.6 (mean 54.2).
  So the clone rotates the two eject markers 11.1 deg further than the game, which rotates them by exactly the aim
  direction D (the sentry's W rot 21.78 is constant and unrelated). Not an offset-table or height problem.
  Port plan (for the [research] chunk): run `RRBTD6_DBGR=1 sh tools/rec/compare.sh --one pending/mk_combo/
  combo3_engineer_sniper_mk.rec` and read the `DBGAIM EM rt 1760` line for the sentry: which of `grot` /
  `fighter_rot` / `body_rot` / `dir` / `face` gives 54.2 (likely the sentry's stored base rotation from its previous
  target, i.e. a turn applied after the throw, or `face` used where the game uses D). The game's value is the
  throw's own aim direction; use that for the sentry's eject rotation only if the same rule already holds for the
  non-MK combo3_engineer_sniper (check it still matches).
- OPEN mk_up/sniper_paragon_mk rt 593 (2026-11-29): the Paragon's weapon 0 fired at 181 (rate 7.275, leakDanger 1)
  waits 412 frames in the game, 413 in the clone: its danger at 181 is 0.05805 (r 6.8759 s); 412 needs >= 0.05947.
  That frame the leading MOAB 553 (235.47 at 180) pops into Ceramics (553 at 235.995, 742 at 229.32); even the
  Ceramic's next-frame 237.3 gives only ~0.0585.
  SOLVED (HYPOTHESIS P-DANGERLIVE): Tutorial's spawn 183.6 / leak 1077.22; GetRate works PercThroughMap out live, and
  the Paragon, newer than the bloons in the process list, sees this frame's moves: the Ceramic at 235.995 gives
  0.05889, 6.8704 s, 412 frames. The clone now calls compute_danger at the rate calc. First bloon diff 593 -> 1473
  (2988 -> 1981 frames), nothing else changes. RRBTD6_NO_DANGERLIVE. Next there: rt 1471, the shot that makes six
  Shrapnel leaves Black 1748 (509.2) whole in the game; the clone pops it.
  Detail: bullet 2201 (not instant, speed 48.27) bounces at 1470 to Black 1578 (rotation -90) and pops it at 1471;
  its six Shrapnel fan -112.5..-67.5 as the clone's (heading 180, grots the same) and move 6 a frame from 1472->1473
  (P lines). Black 1748 is 5.86 from the hit (radius 8 + 0.2), yet no hit in the game: the game's Shrapnel are
  already out when it collides. The clone's have vel 0 at their first collision (rt 1472, their adora step skips
  born-this-frame projectiles) and hit it at the origin. Tried (reverted): letting collision-pass births (phase 0)
  step that frame: both sniper_paragon_mk (first 614) and sniper_paragon_r40 (662) much worse. Next: whether
  the Shrapnel's first collision is skipped (Projectile created during the CollisionChecker not checked until
  after its first move) rather than moved.
  SOLVED (HYPOTHESIS P-PASSBORNSKIP): a TrackTargetAfterDelay projectile made in the last frame's collision pass
  (born == (now - 1) x 4, vel still 0) skips this pass's collisions but ages (frames_left / age). sniper_paragon_mk
  MATCH (mk_up 94 -> 95), nothing else changes (paragon_probe 8/10 as before: its r40 / _pool 60 position frames
  are older). RRBTD6_NO_PASSBORNSKIP.
- paragon_probe/sniper_paragon_r40 and _pool rt 2952 (60 position frames, older): projectile 5517 (pierce 10, z 20, D
  (-0.888, -0.460), PT -1) sits 60 frames at (-145.79, -75.58), where Shrapnel 5138 was destroyed (X destroy, no
  hit, not an expire) at 2951; these probes have no PO lines, so its maker is unknown. The clone has nothing there.
- (2026-11-29) HYPOTHESIS P-CELLCIRCLE: CreateProjectileOnInterval's carried bloons (BloonGrid query) come only from
  cells whose centre is within range + half a cell diagonal (7.07) of the point: mk_up/druid_400_mk rt 2673, carried
  Black 2969 in cell (7, 14), centre 51.96 from the Ball Lightning, isn't zapped at range 43 (its cell's nearest
  corner 44.97); druid_502_strong rt 1903, cell (6, 14) at 49.3 (nearest corner 43.11) is taken. druid_400_mk
  831 -> 320 bloon frames (first 2674 -> 3040), nothing else changes. RRBTD6_NO_CELLCIRCLE. (A plain cell-square
  vs circle test breaks druid_502_strong; the real rule may be another, both fit this.)
  (2026-12-01) druid_400_mk now to rt 3571 (bloon frames 320 -> 27). Fixed:
  - rt 3040: a lightning split (CreateSplit) was stamped `born` = frame x 4 (phase 0), so Yellows a
    lightning pop made earlier in the same pass (phase 2, lower cseq) counted as newer and the hit
    rolled them back to their frame-start spot. Splits now take the current phase, so cseq orders
    them (game ids: Yellows 4256 / 4264 < split 4272). RRBTD6_NO_SPLITPHASE.
  - rt 3312 HYPOTHESIS P-LTWINDPREV: a bounce's carried (wind) candidates are tested at their spot at
    the bolt's turn, the frame-start one when their MoveWithWind is newer than the bolt (as
    `carried_key` already sorted them): split 5099 leaves Yellows 4643 / 4635 51.18 / 51.19 away
    (range 43 + radius 8), split 5221 takes them. RRBTD6_NO_LTWINDPREV.
  - rt 3408 P-CELLCIRCLE's limit is now range + the bloon's radius (8), not + half a cell's diagonal
    (7.07): Blue 5584's cell centre 50.1 from Ball 4880 is taken in the game (2673's 51.96 is
    still left, druid_502_strong's 49.3 taken). RRBTD6_CELLHALFDIAG restores the old limit.
  - OPEN rt 3571: split 6234 (clone uid 371, from -120.63) bounces to carried Blue 1075 (game, at
    -86.89 after the move), the clone to 1077 (-93.56): both in grid cell (11, 14) with 1080 in
    (10, 14); same-cell order (slot / P-OFFCELL) or the hit-by list differs. DBGE=1 prints the
    candidates ("DBGAIM bounce").
    (2026-12-22, VERIFIED-DECOMP, replaces the 2026-12-02 notes that no address exists) The query is readable:
    Targetting.GetTargets @0x18131ac50 walks the grid through the GetInRange state (ctor @0x182abfc50, init
    @0x182ac0640, MoveNext @0x182ac0880): cells nearest first, each in its list's order; only the distance test uses
    the bloon's position now. The refill @0x182abf670 clears every cell and files the live bloons in Path.bloonsList
    order by their position then; @0x181b48e30 hooks it on the CollisionChecker's process event. So a carried bloon
    goes by the cell it started the frame in, then its list place: P-LTCELLFILE (RRBTD6_NO_LTCELLFILE); mkt_magic/druid_300_mk_off
    and types_t44/druid_300_t44 match with it, Druid set 679 -> 690 of 996, none lost; rt 3571 not rechecked with it.
- DONE (2026-12-01, P-DOTSAMEMODEL, RRBTD6_NO_DOTSAMEMODEL) combo4_dartling_sky_mk (ZOMG 5238 vs 5239 at rt 244): a
  DamageOverTime put on again by the same model (same damage, interval and lifespan) refreshes the mutator it has
  (M lines "LaserShock1 ... before 48 after 60"), which keeps its own damage and tag modifiers: the Laser Shock from
  rt 130 carries the acid dip's +1 vs MOABs and ticks 3 after the dip ran out. Another model with the id (Blazing
  Sun's 363 / 723-frame burns, desperado_502_village_r102) still goes in as its own copy. combo4_dartling_sky_mk and
  glue_205_village_r102 MATCH; full Mac regression 2345 -> 2347.
- (was) OPEN mk_combo/combo4_dartling_sky_mk (first bloon diff 942, 2026-11-29): DDTs 4180 / 4830 have 6 more health in the
  clone at 940 (139 vs 133, 29 vs 23): one Dartling bullet hit (damage 6) missing. First position diff 533: bullet
  3682 (clone uid 270, made 512 at (-123.87, -24.84), Dartling 2-0-4 Projectile, lifespan 99999, no edge expire)
  flies on to (-244.6, 129.7) at 534 in the game; the clone's is destroyed at rt 517 by blocker_hit from its frame
  start (-141.12, -2.76 game). No Tutorial tree circle is within its radius of that point (nearest: Entrance
  (-155.1, -7.26) r 3.98 at 14.7), so it is the `k == 0` rule (any blocker listed in the projectile's own cell).
  The game's bullets heading straight left do end at x -150..-160 and the up-left ones at ~(-240, 130) (hits or
  none). (Wrong guess: it isn't a blocker.)
  FIXED (0.709) with two: HYPOTHESIS P-BREWLASTSHOT, the shots that spend a brew's last charge are still made from its
  mutated model (the 0-0-4's pellets released at 512, the brew's 40th shot, keep the runtime TravelStraitSlowdown
  copy: maxDistance 200 under the village, not 182; the clone dropped the brew before building them). And the 6
  missing health was HYPOTHESIS P-ACIDDOT: the Acidic Mixture dip's lead-popping reaches the shot's DamageOverTime
  (LaserShock1, immune 1) too, so its 2 + 1 ticks land on the DDTs (rt 834). mk_combo 14 -> 15, no losses.
  RRBTD6_NO_BREWLASTSHOT / RRBTD6_NO_ACIDDOT.
- combo_open/combo4_dartling_sky (no MK; 4 position frames, 2026-11-29): at rt 919 Chilled.EmitIceShrapnel gives two
  IceShards (5864 / 5873 from (-69.04, -22.9), rotation -90) in the game; the clone makes a third, at (-72.17, -16.09)
  by 921 (heading ~114 deg): one more bloon within shrapnelRange of the projectile in the clone (or the hit one not
  left out). Check the range test (<= vs <, centre vs radius) against the shard targets.
  (2026-12-02, read lane: Chilled.EmitIceShrapnel @0x180c9a170, Chilled.BloonFilter @0x180c99ba0, BloonManager.GetTargets
  @0x180fcacc0, Targetting.GetTargets @0x180fdbe70.) The shard targets are NOT "the N closest bloons by distance":
  EmitIceShrapnel calls BloonManager.GetTargets(count = chilledModel +0x5c, range = +0x60, position = the projectile's
  position, filter = Chilled.BloonFilter, three bool flags all 0). Chilled.BloonFilter rejects a Bloon whose model has
  TypedTags bit 0x1000 or 0x8000 (the same two bits IsBossOrImmune tests) and otherwise accepts it only when
  model +0x93 == 0 (a per-bloon-model flag, name unread). Targetting.GetTargets then (1) runs GetGlobalBest (the tower's
  targeting strategy, not the nearest) and adds that bloon first via AddTemporaryTarget(count), (2) walks the path
  segments in range (PathManager.GetPathSegmentsInRange, brackets, bracket ordering CompareBracketClose) and per bloon
  skips isDestroyed (+0x21), +0x43 (held-type flag) and vfunc 0x778, skips camo (model +0x8a) unless the camo flag
  (param_8 = 0 here) is set, then tests the filter; the first `count` accepted fill the list (bracket order, not a
  sort by distance), (3) only when the segment path lacks enough (+0x69 flag) falls back to a plain bloon list with
  the isTargetLineClear test. The clone (game.rs ~32140) sorts every non-held bloon by squared distance <= range^2
  and takes `count`: it does not apply the boss / tag / +0x93 filter, the camo skip, the isDestroyed check, or the
  bracket order. So the third IceShard at (-72.17, -16.09) can be a camo, a filtered type, or a bracket-order pick.
  Port plan (new [research] chunk): print the clone's shard candidates at rt 919 with kind + camo + distance; if the
  extra bloon is camo or a 0x1000 / 0x8000-tagged / +0x93 type, add that filter to the clone's `c` list (small,
  decompile-backed); the bracket-order claim needs CompareBracketClose @0x180fc9650 read first.
  (2026-12-02, read lane, second pass: CompareBracketClose @0x180fc9650, BloonManager.GetTargets @0x180fcacc0 lines
  107-190, Targetting.GetTargets @0x180fdbe70 lines 149-282, PathSegment.IsInRange @0x180f6ced0.) RULES, and two
  corrections to the paragraph above:
  1. Bracket order. BloonManager.GetTargets fills `brackets` (one 16-byte struct per segment from
     PathManager.GetPathSegmentsInRange(range + 40 when param_7 == 0, else range)) and sorts it by the target type, a
     List.Sort(Comparison) (the static TargetType strings at +0x18 / +0x30 / +0x48; +0x48 is the one Chilled passes, so
     it is Close; the other two are First / Last by order, unconfirmed): First and Last compare PathSegment.distanceUntilLeak
     (+0x38) ascending / descending (Attack.CompareBracketFirst / Last @0x180dacb90 / 0x180dacbe0, mirrored); Close first
     stores the query position in compareClosePosition (+0x80) and compares Vector2.DistanceSquared(segment.point (+0x2c),
     position) ascending (CompareBracketClose; equal keys return 0, Sort is unstable above 16 entries, insertion below);
     any other type (Strong) is not sorted. It is the SEGMENT POINT, never the bloon, that is measured.
  2. Per bloon, no distance test at all. The bracket's byte0 = PathSegment.IsInRange(position, range + 2.0)
     (DistanceSquared(point, pos) <= (range+2)^2, the clone's `near`). byte1 = !param_8, byte2 = 1. In
     Targetting.GetTargets a bracket with byte0 set accepts EVERY bloon on the segment that passes isDestroyed (+0x21),
     held (+0x43), vfunc 0x778, camo (below) and the filter; a bracket with byte0 clear (segment only inside range + 40)
     accepts only MOAB-class bloons (model +0x88) that pass Targetting.CanHitMoab (circle test), non-MOABs there are
     skipped. This is what the clone's `typed_target_from_ex` already does (reach = range + 40, near = range + 2).
  3. CORRECTION: the camo test is `model.+0x8a == 0 || byte1 != 0` and byte1 = !param_8; Chilled passes param_8 = 0,
     so byte1 = 1 and camo bloons are NOT skipped. The shard list needs no camo filter (the earlier "can be a camo" guess
     is out). Likewise BM.GetTargets' param_2 is the RANGE and param_5 the COUNT (call: this, chilledModel +0x5c, type,
     position, +0x60, filter); +0x5c / +0x60 are shrapnelRange / shrapnelCount (field_offsets 100 / 104 minus 8).
  4. Chilled.BloonFilter (@0x180c99ba0) is static in effect (uses only the bloon: tags 0x1000 / 0x8000 reject, else
     model +0x93 == 0); EmitIceShrapnel lines 176-237 do not compare against param_2 (the hit bloon, kept in
     shrapnelEmittingBloon +0xb0), so the hit bloon is NOT excluded by what was read: it sits on the closest segment and
     would be first in Close order, taking one of the shrapnelCount slots. The clone drops it (`b.id != hid`). Unread:
     EmitIceShrapnel past line 237 (does the emission skip a target equal to param_2?).
  Port plan (the [research] chunk "combo4_dartling_sky shard bracket walk"): replace the `c` list at game.rs ~32140 (sort
  all by bloon distance <= range^2) with the typed_target_from_ex walk for Close that collects `count` accepted bloons
  instead of one: segments with dd <= (range+40)^2 sorted by dd ascending (stable), per segment bloons in list order,
  `near` => all, else MOAB circle test, filter = not off-track, not held, tags 0x1000 / 0x8000 absent, +0x93 clear; no
  camo skip; the hit bloon included unless the unread tail excludes it (print both variants at rt 919, the recording has
  two shards, the clone three). Behind RRBTD6_NO_SHARDBRACKET, HYPOTHESIS P-SHARDBRACKET; compare sky / combo4_dartling_sky
  with RRBTD6_BASELINE.

  (2026-12-02, read lane, EmitIceShrapnel @0x180c9a170 read to the end, 477 lines: the "unread tail" is answered.)
  The hit bloon is NOT excluded from the target list. Flow: shrapnelEmittingBloon (+0xb0) = param_2; a new
  List<int> holding param_2's +0x170 (the bloon's layerId, as in Lightning) is passed to the emission's virtual
  (+0x298, the 10th argument); BloonManager.GetTargets(chilledModel +0x5c range, type, position, +0x60 count, a
  BloonFilter delegate) returns the list; the first loop (no compare with param_2 anywhere) emits one shard per
  target; the second loop (label a920, over the created projectiles) turns each toward its Target.Position (starting
  from the hit bloon: SetStartPosition), and finally calls FUN_180006ea0(projectile +0x160, param_2 +0x170) = adds
  the hit bloon's layerId to the shard's collided list (the clone's `q.hit.push(hlayer)` already does this). So the
  hit bloon, being on the closest segment, takes a shrapnelCount slot as a target and its shard just cannot hit it
  (this fits "the game has two shards, the clone three" at rt 919: one slot is spent on the hit bloon). Port plan
  update for P-SHARDBRACKET: do not filter `b.id != hid` in the walk (game.rs ~32143); the shard for that target is
  still created, aimed at the hit bloon's own position (d = 0, so no heading is set: the game's `fVar15 < len` test
  is skipped), with hlayer already in its `hit`. Open detail: with d = 0 the game keeps the emission's rotation and
  the clone leaves `dir` as emitted; check both before comparing.
  **CORRECTION (2026-12-02, read lane, 58.0 re-read; the two notes above are void on these points).** (1) The
  delegate EmitIceShrapnel passes to BloonManager.GetTargets is NOT `Chilled.BloonFilter`: the MethodInfo slot
  `0x1856c67a8` (live 58.0 EmitIceShrapnel @0x180fb96a0 line 162; `python tools/il2cpp/type_usage.py 0x1856c67a8`)
  is **`Chilled.ShrapnelFilter` @0x180fbacd0** (method def 9661). ShrapnelFilter = BloonFilter plus a first test
  `candidate == this.shrapnelEmittingBloon (+0xb0)` -> reject. So the hit bloon IS excluded from the shard targets
  (the old clone `b.id != hid` was right and the "addendum: keep the hit bloon as a candidate" plan is WRONG; do not
  port it). The remaining tests are as before, with 58.0 offsets (57.4 is 8 lower): reject TypedTagsBitmask bits
  0x1000 / 0x8000, then accept iff `BloonModel.isImmuneToSlow` (+0x9b, 57.4 +0x93) is false. (2) The "+0x93 flag,
  name unread" IS `isImmuneToSlow`: in the 58.0 data (local_extracted/decoded) it is true for the Tombstone family
  (Tombstone, Tombstone1-5, TombstoneElite1-5; the boss Tombstone is also isBoss) and DiamondBloon and
  RetributionBloon, false for every other bloon model. So the shard filter only ever drops a shard target that is
  one of those (and tag 0x1000 / 0x8000 bloons, the same tags IsBossOrImmune tests). (3) 58.0 Targetting.GetTargets
  is @0x181313c00 (the @0x180fdbe70 read was an older build; same flow): ClearTemporaryTargets, GetGlobalBest
  (filter delegate = param_6) added first via AddTemporaryTarget, then the bracket walk skips the global best
  (`plStack_118 != candidate`), isDestroyed (+0x21), +0x43, vfunc +0x778, camo (model +0x92 isCamo) unless the camo
  flag, then `isMoab` (+0x90) -> CanHitMoab. Offsets: engine/src/data.rs already carries `is_immune_to_slow`
  (export_bloons.py), the renderer's Bloon def does not read it (the game.rs ~32234 "isn't exported" comment is stale).
  So the rt 919 third shard (-72.17, -16.09) is not the hit bloon and not an isImmuneToSlow bloon unless the round has a
  Tombstone/Diamond; the camo skip and the bracket order remain the candidates. Port plan: see the new [research]
  chunk "Chilled shard filter".

### LONG RECORDINGS (2026-11-29, pending/long, tools/mod/scenarios/long_*.json)
- Full games for late-round drift: Tutorial Hard, seeded, abilities auto, 19 towers (Dart Paragon, Adora l20, Village
  2-2-0, Alchemist 4-0-1, 15 mixed tier 4/5). long_mixed_r1 rounds 1-80 (127000 frames, 2.84 GB); long_mixed_r1_mk the
  same with all knowledge; long_freeplay_r75 from 75 through the round-80 victory into freeplay (SimRecorder
  `freeplay`: StartFreePlay at the blocked victory). The harness streams the file (BufReader): 127000 frames compare
  in 22.6 s / 752 MB on the Mac. Not in the regular regression yet (size); copy with scp to the Mac's pending/long.
  Freeplay is NOT recorded yet: SimRecorder's `freeplay` (StartFreePlay at the blocked victory, then StartRound)
  still leaves the game waiting on its freeplay/rewards screen (the user clicked it once: that run was thrown
  away). Next: press the VictoryScreen's FreeplayClick (or what it calls) from the mod. 2026-12-08 (branch
  claude/recorder-features-592163): `freeplay` now mirrors EnterFreeplay_Impl (also blockAutoPlay on, matchJustWon
  off, which StartFreePlay alone left set) and presses a VictoryScreen if one opens; test with test_freeplay. Meanwhile late rounds come
  from long_imp_r81 (Impoppable 81 -> ~99, no end screen).
- OPEN long_mixed_r1: the synced RNG IS in step (RRBTD6_RNG_LOG: the clone's 201 setup draws at rt 0 are before the
  recording's first R line; from there all 3799 draws, d and r alike, match through ~rt 1692). The first difference
  is Engineer 2-0-4's sentry-deploy throw at rt 1: projectile 1118 leaves from offset (-11.04, -1.29) of the Engineer
  (-62.8, 4.47) in the game, (-11.77, -2.62) in the clone (~6 deg and 0.9 longer), so its random target point (and
  the sentry it makes) differs. Lead: the point's radius from the Engineer's range, buffed by Village 2-2-0 placed
  before it: is the buff on at rt 1 in the clone? The first bloon diff (rt 1055, Red 7259 at x -158) follows: the
  clone's sentry shot (uid 544, at (-168.84, 29.02)) pops it; the game's sentry sits at (-116.37, -49.15) and its
  8-way shots fly off far away.
  (2026-11-30) The 201 RES draws (synced, before the .rec opens: 200 `m 102 k` from 0x180f32c85, one `r 5 6`) match
  the clone's 201 rt-0 draws one for one, so the whole stream is in step. The game's first sentry (tower 1237, W
  from rt 11) stands at (-82.41, 0.58), 19.99 from the Engineer at -168.8 deg; no pair of synced doubles (setup or
  rt 0-11) gives it as min + (max - min) x d1, d2 x 360 (8 / 40, either sign, lin or sqrt). So the spawner's point
  isn't RandomPositionBasic on two fresh draws here: look at the Engineer 2-0-4 spawner model (its
  RandomPosition / track-point mode) and compare with what the clone throws at rt 1.
  (2026-11-30) It is RandomPosition (decomp RandomPosition/: CalculatePossibleOffsets, UpdateValidPositions,
  CheckPositions, GetTargets), not Basic: a precomputed offset grid, filtered by what is placeable, taken from the
  32-shuffle (`r 0..k 32` at rt 1, random_pos_init / random_pos_target). So on this crowded board the valid set
  differs (another tower's footprint, the Paragon's, the forced Adora's no-area, the track): print the clone's
  valid offsets and the pick at rt 1 against the game's (-82.41, 0.58). long_imp_r81 (Impoppable 81-98, 736 MB)
  starts with the same rt-1 difference (first bloon diff 547).
  SOLVED (2026-11-30, 0.711 P-CRITATMAKE): the valid set was right (13 unblocked near spots, the same as the game's:
  its sentries from rt 1 to 3901 visit all 13 once, in order, and the order is the clone's shuffle). The shuffle was
  one draw off. The game's first setup draw, `RES r 5 6 5`, is CritMultiplier.Initialise (@0x180c71590, a crit
  weapon on a tower made before the Engineer) and comes BEFORE the 200 `m 102` draws. The clone rolled crits when it
  first built weapons (rt-1 towers phase), so its shuffle took that draw. Now crit_preroll rolls each tower's crit
  weapons (then its ability weapons') when the tower is made, before its RandomPosition shuffle. Also
  P-RANDPOSCANPLACE: CheckPositions' "blocked" uses can_place's tower rule (overlaps_towers: sub-towers,
  rectangles, doesntBlockTowerPlacement); no change in these recordings. Now: long_mixed_r1 positions first differ at
  rt 61 (the Paragon purchase at frame 60), long_imp_r81 at rt 158, long_mixed_r1_mk still at rt 1 (Dartling-area
  projectiles near (-25, 7), an MK path). Full Mac regression unchanged.
  OPEN long_mixed_r1 rt 61 (2026-11-30): the Paragon purchase (after frame 60) makes projectile 1651 (z 250, at the
  5-0-0's spot), which pops Red 1513 at once (HP/H lines in the rt-60 block, health 0, pierce 11 -> 10). Yet in frame
  61 Adora's older bolts (1153, 1161, 1193, all aimed at 1513) still turn and decelerate toward it (P/D: 4.67 ->
  4.33, then 4.67 at 62 with PT -1); PT says 1513 0 at the end of 61. So a bloon popped between frames still counts
  as a valid Target in the next frame's Process for shots older than it (destroyed on its own Process?). The clone
  makes the Paragon's twin (uid 54) in frame 61, pops 1513 in that frame's collide pass, then adora_step sees no
  target and accelerates. Probe idea: a TV line (Target.get_IsValid per tracking shot) or the bloon's IsDestroyed
  frame for 1513.
  READ (2026-12-02, [read] lane, 58.0 decompiles @0xfa4420 Process, @0xfa4ca0 UpdateVelocity, @0xd1aac0 Target.get_IsValid,
  @0x1812e91a0 Bloon.Degrade, @0x181279ce0 RootObject.Destroy; same logic as the 57.4 ones): STALE for the current
  recording, and the rule the clone has is already the decompile's. (1) long_mixed_r1.rec was re-recorded on 58.0
  (2026-12-02 15:25): no PT/bloon 1513 in it, `compare.sh --one long_mixed_r1.rec` now matches through rt 111 (first
  position diff rt 112, first state diff rt 389), so the rt 61 mismatch no longer exists. (2) AdoraTrackTarget.Process:
  stage 1 only runs Projectile.FilterBloon (lineage/behaviour filters) + Map.IsTargetLineClear on the Target bloon, NO
  destroyed test; a failing Target is reset to a zero Target. The every-5-frames branch calls Target.get_IsValid and
  searches again if false. UpdateVelocity then calls Target.get_IsValid on the (possibly new) Target: false =>
  `accelerating = true`, true => angle test. Target.get_IsValid: bloon null => (+8 != 0 true, else +0x20 byte or the
  parent's !isDestroyed); bloon set => false when isDestroyed (+0x21), else false when the id check
  (func @0x180533a40(bloon.id, Target+0x40)) fails, else !vfunc+0x778 (the bloon's invulnerable/untargetable test).
  (3) Destruction is synchronous: Bloon.Damage -> ExecuteDamageTask -> RecieveDamage -> Degrade, which for a
  child-less pop sets health 0 and calls RootObject.Destroy (sets +0x20/+0x21 = 1 at once, unless a bloonBehavior's
  slot-7 delegate vetoes). So a popped bloon is NOT a valid Target for any bolt whose Process runs after the pop; a
  bolt can only still turn for it if its Process ran BEFORE the pop in the same frame (older process-list entry,
  pop done by something processed later): the clone models this (leaked_q, P-LATEKILL destroyed_late for towers
  newer than the bolt). The old rt 61 symptom was therefore a process-order effect of the purchase (the Paragon's
  projectile pops 1513 later in the frame than the bolts' Process in the game), not a validity rule. No port.
  NEW first diff of long_mixed_r1 (58.0): rt 112, 8 far-out projectiles (y 267 ... -92, x -49 ... -437; a ring of 8,
  probably the Tack Shooter 2-0-5 or a blast ring) about 1 unit different from the clone each (game x -49.24, clone
  x -48.29 for the first), and rt 389 pierce 25 vs 28 at (-116, -49). See the new [research] chunk in HANDOFF.
  OPEN long_imp_r81 rt 158: Adora bolt 2480 (Long Arm, adora_mult 2: accel 0.667/frame) decelerates 6 -> 5.33 ->
  4.67, then HOLDS 4.67 for the 158 move, then 5.33. The clone goes 4.67 -> 4.0 (angle 10.02, between accel_in 5
  and decel_gt 30: flag stays false). Process (@0x180c84eb0) always calls UpdateVelocity (+-accel, clamp min 2.33),
  so the hold is unexplained; frame 157 has a repeat CollideBloon of 2480 on BFB 2577 (H 619 -> 619, pierce stays 21)
  right after its real hit at 156. Check whether a no-damage repeat collision changes the frame's Process (e.g. the
  TravelStrait move uses the speed from before UpdateVelocity on a collision frame).
  READ (2026-12-02, [read] lane; decompile AdoraTrackTarget Process/UpdateVelocity/UpdateRotation/Collide, no port): no decompiled
  path explains a hold. Every Process path (target valid, target invalid + every-5-frames GetNewTarget, a failed search)
  ends in exactly one UpdateVelocity; it sets `accelerating` only when angle < accelIn (true) or angle >= decelGt and
  != (false), else keeps the old flag, then vel = clamp(vel +- accel, min, max) and moves pos += dir*vel. Collide
  (@0x180c84860) only zeroes lastTargetSearchElapsed when the collided bloon is the Target (delays the next search),
  it never touches currentVelocity or the flag. UpdateRotation never writes velocity. So a net-zero frame (4.67 -> 4.67)
  needs either (a) a frame where Process did not run / ran in a different order than the clone's (the sequence is off
  by one frame: game 6, 5.33, 4.67 at 155-157 vs clone shifted), or (b) the measured "velocity" is a position delta
  that includes a second displacement on the 157 collision frame. Port plan: first read the frame 154-159 positions
  of bolt 2480 straight from long_imp_r81 (step lengths, not the P/D line) to see which frames really have 6/5.33/4.67
  and whether the 157 repeat CollideBloon frame moved the bolt twice; if the steps match the clone shifted by one
  frame, the fix is in the process order (adora_step vs the collide pass at 157, game.rs ~10559 / ~35515), not in
  UpdateVelocity. No decompile-backed change is possible before that check.
  FIXED long_mixed_r1_mk rt 1 (0.712 P-RECPOINTER): its first frame has the InputManager cursor active at (58.02,
  96.65) (IN line; inactive after). The Dartling 2-0-4 (Normal = TargetPointer, BADS guns turning on their own) turns
  for it at rt 1, then holds: RotateToPointer.Process (@0x180dd6270) returns while the cursor is inactive / ignored
  (unless positionOverride). The harness now sets `pointer` from an active on-map cursor (None when inactive), and
  per-gun turners with no pointer / point hold. Now rt 61, as long_mixed_r1.
- (2026-11-30) hero_maps_bm re-recordings (same seeds), first differences on the reproducible ones (HEAD 522fcb96):
  chutes_corvus 2502 / coveredgarden_corvus 3472 (the Spirit's 1-decimal spot 0.1 off at the map edge: the known
  Spirit edge-target lead), erosion_etienne 754, endoftheroad_etienne 688 (drone HM spots), firingrange_etienne 930:
  drone 7 (HM 668) matches to 929 and its velocity is (23.236, -35.809) vs the game's (23.288, -35.781) at 930. Its
  pursuit point (DBGHELI HELIF) jumps (-71.98, 34) -> (-80.68, 34) at 929 and moves to (-80.58, 34) at 930 (the target
  bloon 0.1 a frame along y = 34); the game's point at 930 is a little further on. Try the bloon's frame-end spot vs
  prev for the drone's pursuit point, or a different target that frame. sanctuary_rosalia re-record: rt 602 (her
  map-edge destination, above), and a state diff at rt 474 (pierce 9999999 vs the clone's 9999998 at (-11.71, 11.71),
  from the new pickup-pierce rule).
- MK near-misses (2026-11-29, position frames only): monkeyace_040 / 050_ab_mk rt 401: plane 420's PM spot steps
  1.122 then 0.752 (normally 0.94) while its path t advances evenly, so only rt 401's position is off (+0.19 along);
  the clone steps evenly. combo4_beast_mermonkey_mk rt 1404: TridentAOE 1887 (PO 1403, PT Bfb 1109) sits at 1109's
  spot after 1109 is moved back 232.8 -> 157.5 at 1403 (-105.35, -22.69); the clone's is at (-63.07, -6.71) (its
  trident 1879 hits 890 / 1109 / 1738 as the game's). combo3_engineer_sniper_mk rt 1760, combo3_druid_spike_mk rt
  1590: LightningProj 3494's split onto DdtFortifiedCamo 3105 (at (-49.75, -67.90)) carries the front circle (0, 10.4)
  turned to (-10.40, 0) in the game, the clone the rear (0, -9.6) at (-9.60, 0): the family's shared rotation `mrot`
  (kind_rot, the model's last SetRotation) is 180 off at the bolt's turn, i.e. another DDT of the family set it last.
  combo3_engineer_sniper_mk rt 1760 (1 position frame): sentry 9774 at (-101.21, -7.63) (W rot 21.78, last 1760, rate
  57) throws two shots at 9702 (D (0.730, 0.683), rot 46.91, z 7.78) from (-96.46, -9.73) / (-98.51, -7.54): offsets
  (4.75, -2.10) / (2.70, 0.09) in the game, (4.20, -1.23) / (1.76, 0.52) in the clone, so their lengths differ too
  (5.19 / 2.70 vs 4.38 / 1.84), not only the turn: check the MK sentry's eject points. combo3_mortar_heli_mk: 1e-5
  float only.
- churchill_l10_mk rt 1307 (2026-12-01: bloons now exact, 9 position frames left): the shell is 0.5 deg
  off because the base is one step ahead since rt 797. Game W: the base steps at 797 (-81.67) and is
  paused from 798; the clone steps once more (-81.17). Both sides have the same bloons: Blue 2367
  popped at 796, 2395 at 797's collisions. ChurchillBaseRotation.Process (decomp) steps, then pauses
  when BloonManager.GetGlobalBest(tower position, 99999, ...) is null (current build: range literal
  99999.0 at 0x1843e910c, capped to 2000.0 (0x1843e8dbc) inside GetGlobalBest @0x181303a70, so
  distance is no factor). GetGlobalBest (decomp @0x180fca710) only looks at PathManager.targets' ONE
  bloon of the type and fails if that one is destroyed (+0x21). So at game 797 the filed best was
  presumably still 2367, destroyed at 796. Tried (reverted): "the First after this frame's moves,
  still alive" for Churchill's turn: churchill_l10_mk 9 -> 18 position frames and churchill_l03_mk
  breaks (non-mk sets still match). Next: find when PathManager files `targets` (PathManager.Process
  / FindGlobalBest) and which type key the base's call passes (static at +0x18..0x28), and whether
  a popped First's object (the first child keeps it) still counts.
  (2026-12-02, [read] run) READ: how `targets` is filed and what GetGlobalBest tests (decomp
  PathManager/Process@180f6c720, FindGlobalBest@180f6a7d0, Path/Process@180f6fe60, AddBloon@180f6d270,
  FindBestBloon@180f8d160, BloonManager/GetGlobalBest@180fca710, ChurchillBaseRotation/Process@180d07d20):
  1. PathManager.Process (a RootBehavior of the Map root, so it runs inside the Simulation process-list pass
     like any root, Simulate@180b4e390 ~l.156-175) clears `targets` (Dictionary<int key, BloonTargetProxy>) and
     for each Path runs Path.Process, then FindGlobalBest(path). Path.Process clears its segments and 12 bests
     (bestFirst/Last/Strong x All / NonMoab / NonCamo / NonMoabNonCamo), walks the Path's bloonsList and for
     every bloon with isDestroyed (+0x21) == 0 and bloon.path (+0x160) == this path: AddBloon (only if
     offTrackCount +0x224 == 0, else hasOfftrackBloons), FindBestBloon updates the bests; the per-path bests
     are written to path.targets[key]. FindBestBloon skips a bloon that is destroyed, for which the virtual at
     vtable +0x778 is true (the same call PreCheckDamageOutcome gates on with ignoreImmune) or whose byte
     +0x218 is set (the param_9 gate there, probably nonTargetable). First = larger path distance
     (`distance < new`), so the FIRST bloon is the one furthest along, ties keep the earlier-listed one.
     FindGlobalBest then merges every path's bests into PathManager.targets with the target comparer
     (cmp(new, old) == -1 replaces), for the four key variants key / key+NonMoabKey / key+NonCamoKey / both.
  2. BloonManager.GetGlobalBest(pos, range, TargetType, filter, camoFlag, moabFlag) reads ONLY
     PathManager.targets[type key + camo/moab offsets]; the answer is that one proxy's bloon, or null when
     (a) nothing was filed, (b) that bloon is destroyed (+0x21) at CALL time (not when filed), (c) its
     distance^2 from `pos` is > min(range, 2000)^2, (d) the optional filter delegate rejects it. It never
     falls back to the next bloon.
  3. Churchill's call (both the resume test after the 240-frame pause and the per-step test) passes
     TargetType = the static at +0x18 (key 0x24 = First), range literal 99999 (capped to 2000), no filter,
     camo/moab flags 0: i.e. targets[First-All]. The per-step order is MoveTowardsAngle first, then
     `reached target || GetGlobalBest == null` pauses (elapsedPaused = frame): matches base_rotation_step.
  So the game's "any bloon" test is "the First bloon of the frame-start list (targetable, on-track, not
  immune) is still not destroyed and within 2000". It differs from the clone's `!bloons.is_empty()` when
  (i) the frame-start First was popped dead earlier in the frame while other bloons remain (game: paused),
  (ii) the only bloons are off-track / untargetable / immune at frame start (game: nothing filed),
  (iii) a spawn this frame (game: not yet filed, which the clone's P-BASESEEN `seen` already models for
  the Paragon), (iv) the First is > 2000 away (maps are smaller).
  PORT PLAN (new [research] chunk in HANDOFF): at the top of the frame (before spawns and before any tower
  or projectile acts) record `first_seen: Option<bloon id>` = the on-track, targetable, non-immune bloon
  with the greatest path distance (the clone already has a First sort key for towers; reuse it); the base's
  test becomes `first_seen.is_some_and(|id| that bloon is still alive)` for Churchill, Brickell, the Dart
  Paragon and the paused resume test, behind HYPOTHESIS P-GLOBALBEST (RRBTD6_NO_GLOBALBEST) replacing
  P-BASESEEN's `seen`. Verify with compare.sh on churchill, brickell, paragon, mk_up, geraldo (all must
  stay) and churchill_l10_mk (9 -> fewer position frames). Not yet read: the process-list order
  (is the Map root registered before towers? it decides whether Churchill's test sees frame-start or
  frame-end state; the clone's "turn a frame ahead for Churchill" note suggests the order differs from the
  clone's phase order) and the identity of +0x778 / +0x218: new [read] chunk.
  (2026-12-02, [read] run, live 58.0 build; decomp RootObject/Create@181279bf0, add_process@18127a790, Destroy@180f414c0,
  ProcessRootObject@180f415e0, Simulation/Simulate@180c0c130 l.149-175, FlushProcessList@180c04020, Map/InitialiseMap@180c06680,
  Map/Initialise@181294200 l.94-106, PathManager/.ctor@1812a51b0, Path/FindBestBloon@1812a6ce0, unknown/0x1822feae0 + 0x182606650.)
  PROCESS LIST (answers the [read] chunk):
  a. Simulation +0x138 `process` is a `LockList<RootObject>` (+0x10 inner List, +0x18 queue of ILockAction, +0x20 lock count).
     Simulate runs two passes over it per frame under a lock (the lock is the enumerable's ctor/Dispose): pass 1 calls
     UnHold (holdUntilNextProcess = 0) on every entry, pass 2 calls RootObject.ProcessRootObject(root, time) in LIST ORDER.
     ProcessRootObject runs the root's `processInternal` delegates (subscription order) only if !isDestroyed, !hold,
     !isPaused, pauseCount < 1; it stops early if a delegate destroys the root.
  b. Appending: RootObject.Create(sim) and `add_process` (a root subscribing a `process` delegate) both do
     LockList.Add(root) when !processAdded (Create only if the root already has >= 1 subscriber, else it sets
     hold = 1 and the first add_process adds it). An Add while the pass holds the lock is queued (LockActionAdd) and
     applied at the lock's Dispose, in order: so every root created during a frame (projectiles, bloons from the
     Spawner, sub-towers, effects) joins the END of the list after the whole pass and first runs the NEXT frame.
     add_process on a root already in the list sets hold = 1 (skip until the next pass 1).
     Order in the list = creation order, NOT type phases: a bloon created before a tower is processed before it.
  c. Removing: RootObject.Destroy sets isDestroyed and removes the root immediately (ordered Remove, keeps the others'
     order) ONLY when its byte +0x28 `isProcessOrderImportant` is set (towers, per tower-parity.md l.105); every other
     destroyed root stays in the list (skipped by isDestroyed) until Simulation.FlushProcessList, every 60th frame
     (elapsedSinceFlush > 59), which clears processAdded of destroyed entries and RemoveAlls them.
  d. The Map: Simulation.InitialiseMap makes the Map root at sim start; Map.Initialise adds its behaviours with
     Entity.AddBehaviorFromModels and reads back `pathManager` (+0x98) then `spawner` (+0xa0). PathManager is itself a
     RootBehavior (a RootObject): its `.ctor` inlines add_process(Process) and adds itself to Sim.process (the decompile
     reads Sim +0x18 inside the ctor, which looks null before Create; unresolved, but the order is unaffected). Both exist
     before any tower, bloon or projectile, so PathManager.Process runs FIRST in every frame, then the Spawner (created
     right after it, not read further), then everything created later in creation order.
  e. Consequence for the P-GLOBALBEST plan: `PathManager.targets` is filed at the very start of the frame, before any
     bloon moves, pops or spawns that frame: it is the frame-start state, so `first_seen` (taken at the top of step) is
     right. The CALL-time test (destroyed flag +0x21, distance <= 2000) runs inside Churchill's own Process, i.e. after
     every root created before the tower processed this frame: bloons alive when the tower was placed (they can leak or
     be destroyed earlier in the frame) but NOT bloons spawned after the placement nor projectiles launched after it
     (those run after it). So "popped earlier this frame" only counts roots older than the tower. The clone's
     step_native order is bloons -> towers_phase -> projectiles: equal to the game's only for bloons older than the
     tower; for a bloon younger than a tower (every round-start spawn) the game processes the tower first. Keep the plan
     (frame-start First still alive at the base's call; the clone's order approximates the call-time part) and check
     churchill_l10_mk; a general creation-ordered process list in the clone is a much bigger change, not planned.
  BLOON VIRTUAL +0x778 / FLAG +0x218 (FindBestBloon skip gates, Path/FindBestBloon@1812a6ce0 l.19-28):
  +0x778 = slot (0x778-0x138)/16 = 100 = `Bloon.get_IsInvulnerable` (methods_of Bloon): true when Bloon +0x241 `isInvunerable`
  (set_IsInvulnerable, slot 101; Initialise zeroes it) or the BloonModel's isInvulnerable (+0x97); NOT tower-set immunity.
  +0x218 = `Bloon.nonTargetable` (get_NonTargetable@1812f02e0), the tunnel flag the Bloon takes from the path's PointInfo
  bloonsInvulnerable/moabsInvulnerable (the clone has it: `bloon_nontarget`, `track_inv`, MAP_FEATURES.md l.27).
  So the per-path First/Last/Strong bests skip invulnerable and in-tunnel bloons: the P-GLOBALBEST `first_seen` must skip
  both (and destroyed ones), with no ignoreNonTargetable exception.
- map_alpinerun_adora rt 623: shot 1311 (made 622) hits 926 / 991 / 88 / 744 / 983 / 975 and keeps
  pierce; Black 753, 0.9 from Green 926, is never hit in the game (a candidate-list question: the
  shot sweeps from Adora at (-18, 36) to (-34.4, 8.4) by 623).

### OPEN etienne_l20_r80 (pending/hero_new, 2026-11-29): first diff rt 1308 (planes), bloons 1481
- (2026-11-30) SOLVED 1308 / 1315 (0.751): the game's 540 heads for Bfb 8687 for exactly rt 1308-1310, the frames
  8696 (prev_dist 231.04 from 1307) and 8687 (237.85-237.98) are both on segment 33 by the frame-start distance; 8687 is
  listed first, so Close (no GetGlobalBest leader; BloonManager.GetTargets @0x180fcacc0 brackets sorted by
  CompareBracketClose @0x180fc9650, PathSegment.point (+0x2c) to compareClosePosition = the parent) takes it until 8687
  moves to 34. HYPOTHESIS P-CLOSESEGNOW: a drone's Close reads the frame-start segments (prev_dist), not seg_dist
  (RRBTD6_NO_CLOSESEGNOW; First / Last keep seg_dist, no recording tells them apart since their leader decides).
  rt 1315: the drone's attack (its supplier is the PursuitSettingCustom) fires at 8696, nearest Etienne, not 599
  nearest the drone: HYPOTHESIS P-DRONECLOSEPARENT, the attack's Close brackets ranked from the parent at range 99999
  (RRBTD6_NO_DRONECLOSEPARENT). bloon frames 2118 -> 1618, positions 2293 -> 2000; mk_hero 49 -> 50.
  NEXT rt 1600: UCAV 2647 is replaced by 15567 in one frame (Deactivate + Activate again, as 573 -> 2647 at rt 400);
  the game's new weapon (W lastEmission MinValue at 1600) fires at 1601, the clone's at 1600 (10 UCAVMissiles at
  (-72.41, 127.65) a frame early). Check the clone's order there: UCAV.Deactivate runs in the destroy pass and the
  re-Activate's `uav` search skips spec.ucav towers.
  (2026-12-01) SOLVED, etienne_l20_r80 MATCH: no re-Activate at 1600; 15567 is level 20's permanent UCAV made again by
  UCAV.Deactivate (W lastEmission MinValue, PM = 2647's of 1599, listed after the swarm drones). UCAV.Process
  (VERIFIED-DECOMP @0x180e7c9a0) deactivates in Etienne's turn, so the tower it makes gets no turn that frame
  (no move, no fire); the clone's expire_subs made it before the tower pass, so it fired at 1600. HYPOTHESIS
  P-UCAVBACKTURN (Game::ucav_back, RRBTD6_NO_UCAVBACKTURN): that tower skips its turn in the frame it is made.
  Etienne's three base recordings (l03 / l10 / l20) all MATCH: moved from pending/hero_new to pending/etienne
  (`sh tools/rec/compare.sh etienne`; website/count_progress.py counts the folder).
- Swarm drone 540 (Close, group offset (12.99, -7.5)) reverses at 1308 in the game (HM x velocity
  -7.05 -> +2.80 -> +12.78), its twin 512 (Last, same offset y +7.5) keeps easing as in the clone.
  The clone's Close and Last drones both pursue BFB 8696 (clone 18, 230.9 along; DBGHELI p
  (-42.82, 18.9), dest (-29.83, -26.40)). Only four BFBs are out (599 / 8678 / 8687 / 8696, x -82 to
  -103) and none is made or popped then; AT 540 is 599 throughout. Measured from Etienne
  (-112.8, 30.9) 8696 is the nearest (54.7 vs 61.7); from the drone 599 is (53.7 vs 74). So the
  game's Close pursuit switched at 1308 (to 599?) while the clone's stays. Next: PursuitSetting
  Custom.GetTarget for Close (from which point, how often it re-picks) and back-solve the 1308
  destination from the HM velocities.
- (2026-11-30, HEAD f0db5db3, DBGHELI) The clone's pets at 1308: 1 First / 2 Strong / 6, 7 Strong / 8 First on 599
  (clone 9), 3 Last / 9 Last / 4 Close on 8696 (clone 18; seg_dist 230.91 -> seg 32, prev_dist 231.04 -> seg 33:
  1308 is the first frame its two segment lists differ). From Etienne (clone (-112.8, 30.9)) 8696 is 13.1 away, 8687
  18.8, 599 31.6, so a plain Close from the parent can't leave 8696. The game's 540 jumps +9.84 in x velocity in one
  frame (others ease by about 1.6), so its destination moved well to the right: 599's (dest x about -9.3) or 8687's
  (about -22.9); both lie right of the drone at -28.9. Since the switch comes exactly when 8696's lagging segment
  differs from its current one, test: Close's GetTargets misses a bloon whose seg_dist and prev_dist segments differ
  that frame (moving between the bracket lists), so 8687 is the nearest; Last keeps it (the 2026-11-25 entry).
  TRIED (Mac-only, not committed): skipping such a bloon in a drone's Close (full_filter): first diff 1308 -> 130
  (another pet, plane at -142.2), so not as a blanket rule.
  Decomp (PursuitSettingCustom.GetTargets @0x180dd0b40): currentTargetType Strong (TargetType +0x78) ->
  BloonManager.GetTargets then a List.Sort with a comparer; Close (+0x48) with the model's +0x40 (useParentForClose)
  -> BloonManager.GetTargets from parentTower's position; else from the drone. Targetting.GetTargets puts
  GetGlobalBest first, but Path.FindBestBloon keeps only bestFirst / bestLast / bestStrong (All / NonMoab), so Close
  has no leader. Still unexplained; next: BloonManager.GetTargets' Close bracket walk (which segments it lists from
  the point and in what order) (answered below, 2026-12-02) against the clone's typed_target_from_ex.
- (2026-12-02, read lane) PursuitSettingCustom pursuit rules, all VERIFIED-DECOMP, and the clone already has them
  (rt 1308 is SOLVED above; this answers the "from which point, how often" question for the record):
  - How often: every frame, no cache. HeliMovement.Process (@0x180d2c950) calls the current path supplier's
    GetPath (vtable +0x9a8 = PursuitSetting.GetPath @0x180dd15e0) whenever customMovement is off; that calls
    GetPursuitTarget (vtable +0xa18: PursuitSettingCustom @0x180dd0aa0 = virtual GetTargets (+0x928) then
    FirstOrDefault; plain PursuitSetting @0x180dd1c40 = PathSupplierHeli.Targets), then GetPursuitDestination
    (@0x180dd1730), then the virtual FinalTweak (+0xa28). Invalid target (Target.IsValid false, or bloon +0x21
    set) -> lastDestination (+0xb0) kept and targetBloon (+0xc8) cleared.
  - GetTargets (@0x180dd0b40) by currentTargetType (+0xd8): Strong -> BloonManager.GetTargets with the static
    TargetType First (+0x18..+0x28) from the drone's transform (+0x58), then Enumerable.OrderByDescending
    (OrderByStrong); Close -> same call with Close from the PARENT tower's position when model +0x40
    (useParentForClose), else from the drone; any other type (First / Last) -> BloonManager.GetTargets from the
    drone with the type as is. Range is 999999999 in all three, filter = BloonFilter(attack model, +0xa1 / +0xa2
    of the attack model as the camo / flag bytes). No re-sort for First / Last / Close, so BloonManager's
    bracket order (CompareBracketClose etc.) decides; nothing else re-picks.
  - FinalTweak (@0x180dd0700, model +0x41 mustBeInRangeOfParent): destination within parent range^2 (TowerModel
    range, +0x5c) -> kept and stored in lastPositionInsideParent; else the stored spot, first set to the target
    bloon if it is inside that range, else the parent's position. game.rs drone_final_tweak matches this.
  - Port plan: none needed (typed_target_from_ex / pursuit_target / drone_final_tweak cover all three branches).

### BAD SET (pending/bad, round 100 BAD vs every tier 5 / paragon / level-20 hero, 2026-12-09)
- Fixed: P-ZONEBAD (SlowBloonsZone mutators filtered by BadImmunity: silas_l20 matches; scrapper_005,
  ice_050, obyn_l20 now only projectile/state frames differ), P-GALVBAD (Galvanized stun not on a BAD:
  sky_050 bloon frames 0), HYPOTHESIS P-STATEBAD (a shot's own filtered mutator doesn't count for
  DamageModifierForBloonState on a BAD). bad 68 -> 69/112.
- Fixed 2 (ability_auto timing; the recorder's `AB tower model` lines give the game's auto activations):
  P-SWITCHACTIVE (SwitchDisplay.IsActive @0x18118fca0 while its mutator lasts: wizard_050's Lord Phoenix
  recast at 1320 not 892; weapons now match, first diff rt 935 = the known Phoenix 1-ulp drift, a
  BaseProjectile hit a frame late), P-CANCELNOTARGET (ActivateAttack.CanUseAbility @0x181129f80 with
  cancelIfNoTargets: an Attack of the tower with fireWithoutTarget or Attack.CanHaveTarget
  @0x1810d58b0; TargetSelectedPointOrDefault @0x18112be60 default = a bloon inside the world bounds;
  Ability.Activate @0x1811248c0 checks IsReady + CanUseAbility even forced, and forced never sets the
  cooldown: mermonkey_050's 120 Snowstorm refused (BAD off screen), first diff now rt 3592 (a pierce
  240 vs 9999999 at the tower)), P-EXHAUSTPASS (CreateProjectileOnExhaustFraction.CheckFraction
  @0x180fc9470, passOnCollidedWith +0x52: children take the shot's collidedWith; tack_paragon's
  SubProjectiles meet the BAD for 0, 6480 of 7393 first contacts; first diff rt 198 -> 1280, a Zomg 20
  health). Set count unchanged at 69/112 (each recording now diverges later, on another cause). Data: tools/rec/patch_activate_cancel.py
  and patch_exhaust_pass.py patch built game.json (build_game_data.py exports both).
- Open, leads:
  - churchill_l20 rt 597: the game's Armor Piercing Shells auto-cast is at 1449 / 3249 (MOAB Barrage
    593 / 2393); the clone casts both at 594. The forced APS at 400 is still on at 593 (IsActive of its
    ChangeDamageType / MutateProjectileOnAbility, 720 frames, not modelled), but 1449 is unexplained.
  - desperado_050 rt 507: the game's shot 552 and its Explosion crit (x6, 288) at 506, the clone's
    don't (48): CritRollWithDistance chance = 0.025 + 0.0025 x round(tower-to-Target distance); check
    the Target.Position (collision circle) the BAD gives.
  - druid_paragon: (FIXED P-BOUNTYCANUSE: CHIMPS, CanUseAbility false) the clone's ability_auto activated Jungle's Bounty (PassiveAbility, cooldown 0)
    every frame, the game never (no AB line); rt 262 -25 from the Far / Medium SpiritOfTheForest DoTs.
  - sniper_005 rt 540: Retaliation's auto-cast frame (game AB 539) skips a hit in the game.
  - engineer_paragon rt 1308 (ProjectileAtEnd 1012, 100, made 1307), spike_050 rt 1050 (one spike, 10),
    ice_paragon rt 5462 (FIXED P-ABILITYSLOWZONE, below).
  - Cash/children at the BAD's pop: sniper_paragon rt 292, wizard_paragon rt 567, super_050 rt 2395,
    bucc_paragon rt 950 (pierce 28 vs 10).

- Fixed 3 (2026-12-10): VERIFIED-DECOMP P-ABILITYSLOWZONE (ActivateSlowZoneOnAbility: Activate @0x181143090 makes a
  zone, FilterBloon @0x1811433c0 = IsImmuneByTowerSet, the zone's filters, then bloonTag / bloonTags / inclusive as
  SlowBloonsZone; BloonEnter @0x181143260 adds the mutator, BloonExit @0x181143330 removes it, Process @0x1811439b0
  destroys the zone once its timer reaches lifetime x 60). The Ice Paragon's Eclipse of Fimbulwinter has three
  (IceParagon:Eclipse: BAD x0.9, Boss x0.95, the rest x0.7, 25 s). Timing from ice_paragon_bad: cast at rt 5460,
  the mutator on the BAD at 5461, the first slowed move at 5462, the last at 6960 (activation + 1500).
  RRBTD6_NO_ABILITYSLOWZONE; data tools/rec/patch_ability_slow_zone.py (patched on the PC and the shared Mac data;
  build_game_data.py exports `slow_zones`). ice_paragon_bad bloon frames 1939 -> 0, still DIFF on 78 position
  frames: from rt 965 the Shard ring the paragon's spawner makes on expiry (CreateProjectileOnExpireModel,
  ArcEmission 6 / offset 45, useRotation false) starts at -4.4767 deg in the game, -4.537 in the clone. Set counts
  unchanged (bad + types_t* + lives + hero_levels 3787/4438, the 183 Ice recordings 166).
- Fixed 4 (2026-12-10): VERIFIED-DECOMP P-PICKUPTRAVEL (Pickup.Process 58.2 @0x180ff5180 runs before
  ArriveAtTarget.Process @0x180face00, which places the projectile absolutely on its curve until arrivedAtTarget:
  a cursor-found cash pickup still flying counts its collect frames but shows the 0.25 lerp only once arrived;
  village_005_bad rt 52-73, a Monkeyopolis crate; RRBTD6_NO_PICKUPTRAVEL). VERIFIED-DECOMP P-STEPPERCASH
  (Bloon.RecieveDamage @0x1812f43d0 passes the distribute flag to BloonDegradeStepper.UpdateDamageResult
  @0x181308e40; a bloon whose children differ in total health (the BAD) goes to
  UpdateDamageResultForDifferentTotalHealths @0x1813088b0: each damage point takes 1 off every current step, a
  step at 0 counts and adds its children's steps; cash = GetCashForLayers(model, count, lowest) @0x181307330, its
  own cash + each child's for count - 1. A BAD popped through its DDTs pays its whole tree, the untouched ZOMGs
  included: bomb_050_bad rt 2602 +1334.6; RRBTD6_NO_STEPPERCASH). Newly match village_005_bad, bomb_050_bad,
  bananafarm_001/002 in t17, t20 and t22 (bad + types_t* + lives + hero_levels + 363 farm / village / heli
  recordings: 8 newly match, none newly differ).
- Fixed 5 (2026-12-10): VERIFIED-DECOMP P-WILLDESTROYMOAB (Bloon.WillDestroyBloon 58.2 @0x1812f6770 is false
  for an isMoab bloon unless the DamageModel has overrideDistributeBlocker, so SpawnZombieOnBloonDestroyed makes
  no zombie on a MOAB pop: wizard_paragon_bad rt 566, 17 zombies on 31 popped MOABs popped 52 Ceramics; bloon
  and weapon frames now all match, only 106 projectile position frames (1e-5 drift from rt 5);
  RRBTD6_NO_WILLDESTROYMOAB). VERIFIED-DECOMP P-TADUNINIT (TrackTargetAfterDelay's completedIntialDelay is false
  from creation: shrapnel made in a collision pass, before its first Process, meet nothing; sniper_paragon_bad
  rt 292, four Shrapnel no longer pop DDT 776 at their spawn point; bloon frames 297 -> 0, one Ceramic health
  frame at rt 588 and shrapnel position drift left; RRBTD6_NO_TADUNINIT). VERIFIED-DECOMP P-WITHINANGLE
  (FilterBloonsToWithinAngle.FilterBloon @0x180e16520, the Buccaneer Paragon turrets' attack filter: origin the
  tower position (useTowerOrigin, set once), Vector2.forward turned by originDegrees, |AngleBetween| <=
  angleDegrees x 0.5 (0.5 = 0x3f000000 @0x1843efc28); the axis is fitted to the recording: (1, 0)
  counter-clockwise in the recorder frame; data: tools/rec/patch_within_angle.py, build_game_data.py
  `within_angle`; RRBTD6_NO_WITHINANGLE). bucc_paragon_bad: Right1-3 / Left1-2 now hold fire as the game's do;
  (TurretLeft3 at rt 942: fixed 2026-12-22 by P-TURRETAXIS, the axis; the turrets' shots leave from the turret,
  P-EJECTATTACK, Weapon.GetEjectPosition 58.2 @0x180f40cb0 with useAttackPosition.) Its first state diff (rt 950, a pierce 28 vs 10 at the BAD) is a
  separate cause. Before/after: bad + types_t* + lives + hero_levels + Wizard / Sniper / Buccaneer recordings
  (4769 + 217): nothing newly differs.
- Fixed 6 (2026-12-10): VERIFIED-DECOMP P-SUPPORTZONEACTIVE (ActivateTowerSupportZone.IsActive @0x180b34430 =
  isActive +0x80, set by Activate @0x181145400 with the start time, cleared by Process @0x181145d80 once the
  model's lifespan frames < time - start; Ability.IsReady refuses meanwhile): ice_050's Absolute Zero forced at
  120 keeps its 10 s rate zone, cooldown ready at 495, ability_auto's cast at 720. ice_050_bad, ninja_050_bad,
  sky_050_bad and 7 types_t* 0-5-0s now match. CallToArms left out (its own class). RRBTD6_NO_SUPPORTZONEACTIVE.
  VERIFIED-DECOMP P-ALTOVERTIME (AlternateProjectile.GetEmission @0x180c69170 makes and keeps its own Emission,
  +0x78): each alternate's EmissionOverTime has its own delayCompleted. dand_l20: the 2-shot alternate's first
  volley (thrown 274) made at 275 / 278, its next (334) at once; the 3-shot one's first (304) at 305. First diff
  rt 304 -> 606. RRBTD6_NO_ALTOVERTIME.
  dand_l20 next: Transform's morph abilities (Warcry, LeapingSmash) go off at 577 in the clone, right as the
  15 s Transform ends; the game's Warcry is at 891 (2700 x 0.33), LeapingSmash at 1613.
- Fixed 7 (2026-12-10): more IsActive classes that keep Ability.IsReady refusing after the scenario's forced cast
  (compare the game's AB lines with DBGE's DBGAB: same cast, 0.33 x cooldown in the clone, cast + lifespan in
  the game). VERIFIED-DECOMP P-FLIGHTBOOSTACTIVE (FlightBoostAbility.IsActive @0x181167ac0: time < lifespanFrames
  + activation time), P-CTAACTIVE (CallToArms.IsActive: lifespan +0x78 > 0, Process @0x18114d720 counts it
  down), P-DMGTYPEACTIVE (ChangeDamageType.IsActive @0x181156590: its mutatorId on the tower; Churchill's Armor
  Piercing Shells, 1050 frames), P-UCAVACTIVE (UCAV.IsActive = isActive +0x74, cleared by Process @0x1811a29c0 at
  activatedAt + lifespan: etienne_l20's UCAV casts now at 1599 / 6099). P-ROSAEJECT: Rosalia's Scatter Missile weapon has no FireFromAirUnit, so its
  OriginProjectile starts at the tower's spot. P-BOOSTRECAST: Mutable.AddMutator resets a boost of the same id
  on a recast. HYPOTHESIS P-BARRAGESTACK: a MOAB Barrage recast keeps the earlier bloon behaviour too (churchill
  rt 597 / 654 hit cadences). rosalia_l20_bad and village_050_bad now match; churchill_l20 first diff 597 -> 879.
  Left: churchill_l20 rt 879: every Churchill L20 MachineGunProjectile hit on a DdtCamo is 24 in the game (bad and
  types_t93/churchill_l20_t93, barraged or not), 16 + 4 in the clone; CeramicRegrowCamo / Bfb / Moab / Zomg / Bad
  get 20 / 16 / 16 / 16 / 16 in both. Ruled out: the barrage mutator, BloonModel/Tag enum (58.2 values are single
  bits, Ddt 0x800, Lead 0x2: no combined value), BloonModel.HasTag(string) @0x1814b78c0 (plain tags array;
  DdtCamo's raw tags are Ddt / Moabs / Camo, bloonProperties 3), DamageModifierForTagModel.DoesApplyBonus
  @0x18152eb80 special cases ("Grow" with "Lych", "Camo" via Bloon.ReceivesCamoBonusDamage). Next: the raw
  MachineGunProjectile's behaviour list (a modifier the extractor drops?) and the Stun state mod (+4, must_mod). heli_050: the
  ability_auto Marine at 499 stands at (-34.08, 7.90), 10 from the heli at (2.4, -9.7), while the forced and the
  1995 ones stand 10 straight up (CreateTower.Exhausted @0x180caef70: no valid Target, so the projectile's spot
  + the model's +0x38 offset; the recorder sets no preset); the clone reuses the forced cast's spot. sniper_050:
  FIXED 2026-12-22 (P-TOGGLESYNC): the game's Supply Drop auto-cast is at 5519 (119 + 5400), the clone's at 5400 (cooldown from rt 0, full start);
  IsReady / IsActive / ActivateAbilitiesOnAbility (other towers only) don't explain it. etienne_l20: Drone Swarm
  (game 2062 / 5062, clone 990 / 3990) is DroneSwarm.IsActive (+0x74, same stub), set by Activate @0x181160c70 and
  cleared only when the drones are back (Process @0x181161350 / StartMovingBack @0x181162390), 1662 frames after
  the forced 400; needs the return flight (P-SWARMACTIVE from the visuals session is on master: check whether
- Bloonscrapper 5-x-x suction centre: FIXED 2026-12-18 by P-TURNBEFORECLEAR + P-RELEASECLEARED (sim-fixes-done).
- Skywarden 5-0-0 knowledge set (mkt_magic/sky_500_mk*, more_mk/sky_500_mkhalf*, 7 recordings): first differ at rt 2292 /
  2300 (a White the game pushes 11-12 further). The rt 2240 stage-1 push is solved (P-WLNESTED), sky_400's rt 2287 too
  (P-WLCOPYENTER).
- Bloonscrapper buffed 0-0-x (2026-12-19, after P-FILTERDMGMUT): scrapper_002_v030_t28 rt 25: the game's 0-0-2 Base
  and Suction both hit Lead 462 and the suction takes it; the clone's Base hits at rt 26 and the suction never does.
  Check whether the village's DamageTypeSupport mask reaches the suction's filter / secondary emission. Also open:
  scrapper_000_a200_t28 rt 205, scrapper_020_a200_t62 rt 28.
- Bloonscrapper 0-5-0 round-end ScrapToCash short (2026-12-18; FIXED 2026-12-21 by P-SCRAPDEGRADE + P-SCRAPABILITY for the gaps_boss five): gaps_boss vortex / blasta / dread / phayze _scrapper_050 at the round-40 end, game +774 vs clone +262 (vortex: clone scrap 122). 58.2 adds AddToScrapper.OnBloonDegrade (VERIFIED-DISASM @0x180fa9dc0; Initialise @0x180fa9a30 subscribes it when giveScrapOnDamage (+0x50) is off, OnBloonDamaged when on; no 58.2 model has it on): from Bloon.Degrade (@0x1812f0160) -> BloonManager.BloonDegrade(projectile, bloon, tower, damageResult), with isScrapMode (+0x48) and the projectile its own: tower's Bloonscrapper.AddScrap(scrapPerLayer (+0x4c) x damageResult.nonRegrowDamage (+0x2c)). The clone has no such hook. Tried in the hit macro (scrapPerLayer x the damage tally when n > 0): no match changed over 60 scrapper 0-3..0-5 recordings and blasta overshot (game 757, clone 457 -> 883), so the tally is not nonRegrowDamage here or another projectile carries the model; check which projectiles of 0-5-0 have the AddToScrapperModel and the per-degrade nonRegrowDamage before retrying. (2026-12-18 later: only attacks[0].weapons[0]'s secondary emission has it, isScrapMode, scrapPerLayer 2. 58.2 Collide (@0x180fa9490, disasm 0x180fa9903 / 0x180fa9956) = the clone's: non-MOAB (1 + camo/regrow stripped) x scrapPerLayer, MOAB (+0x92) scrapPerLayer. So the overshoot is in the degrade side: which hits raise Bloon.Degrade with that projectile (the held bloons' shredding may not run through the hit macro) and its nonRegrowDamage.)
  what's left is the flight itself). scrapper_050: game AB 4619 (ScrapCash only), clone 1485 for both abilities.
  The game's 0-5-0 ScrapCash cast times vary with play: mkt_military 906 (no forced cast), r33 1484, types_t42
  1299, t44 1403, t60 3163, t62 3044; ScrapProjectile is never auto-cast in bad/types. The clone lacks
  BloonscrapperAbilityBehavior.ModifyAbilityCooldownScale (VERIFIED-DECOMP 58.2 @0x18114c4d0): while
  Bloonscrapper.scrap (+0x78) > BloonscrapperModel.maxCapacity (+0x30) and overfillPercentage (+0x64) != 0,
  scale += (int)((scrap - maxCapacity) / (MaxCapacityWithOverfill - maxCapacity) / percentThreshold (+0x30) x 100)
  x percentCooldownPerThreshold (+0x34) / 100 (overfill only, so not the BAD case). ScrapToCash.AbilityAvailable
  (@0x18118b9f0) is cashMultiplier != 0 (always). sniper_050 / scrapper_050 bad both look like a full cooldown
  from rt 119 (5519 = 119 + 5400, 4619 = 119 + 4500) though Ability.Activate(true) @0x1811248c0 doesn't set it.
  heli_050 Marine: TowerManager.CreateTower @0x180e1f3d0 doesn't move an overlapping tower; the 499 Marine's spot
  (10 from the heli, the first Marine still at the 10-up spot) has no source in the recording yet.
  (2026-12-15) CreateTower.Exhausted (58.2 @0x180fd4f30): with createTowerModel +0x44 the spot is the projectile's
  Target.Position (Target.get_IsValid is read and ignored), else the projectile's position; +0x40 goes on z only.
  gaps_boss *_heli_050 (ability_auto only, no pick): Marine 2153 at (-92.96, -28.49), 20 from the heli at the tower
  spot, from projectile 2145 (exhausted at elapsed 502); no bloon near it. UsePresetTarget.SetTarget (@0x1811379f0)
  has no direct caller (virtual slot 93): find who sets the Special Poperations attack's target without a pick.
- alch_050 ability_auto recasts (gaps_boss *_alch_050 rt 3194, mkt_magic/alch_050_mk_off, bad/alch_050_bad, more_mk
  mkhalf*, types_t62): the game's Total Transforming Tonic is used again 2401 frames later (AB 792 -> 3193, 1319 ->
  3720 -> 6121), the clone's 2400, and its Transformed Attack throws one frame longer (419 vs 418, the game's #401 at
  1993; ATR back to 45 in the 1993 block). Ruled out: rounds inactive (the clone never pauses; bloons on through
  1099), Ability.UpdatedModel's cooldown x (left / frames) float round trip (exact for 2400 / 1200 / 2094 +-1),
  Ability.Process's abilityUpdated branch (only AbilitiesChanged, then ticks). Next: whether the mutated (transformed)
  tower model's AbilityModel has other cooldownFrames (UpdatedModel scales by the old model, sets by the new), and
  ActivateAttack createdAt vs the clone's temp attack frames.
  Not a general ability-timing rule: ability_auto recasts elsewhere are exactly the cooldown (gaps_boss bloonarius_*:
  ace_050 692 -> 2792, beast_050 496 -> 1996 -> 3496, bomb_050 every 600, boomerang_050 891 -> 3591, desperado_050
  593 -> 2393). The Tonic is the only ability with IncreaseRange (Tower.AddMutatorIncludeSubTowers, 58.2
  @0x18116c000) plus turnOffExisting; keeping its range_up through the last frame changes nothing (tested). Its
  Transformed Attack is on the tower from rt 1 (ATR index 2, lastEmission int.MinValue), where other ActivateAttack
  attacks aren't listed before use. ActivateAttack.Activate (@0x1811293d0) sets createdAt and AddProcess
  (@0x181129860) subscribes the attacks to its own root; Process (@0x18112a930) removes them once
  time - createdAt >= lifespanFrames.
- P-PRELEAKCD (darkdungeons_dand_l10_r40): the 399 barriers (objects 26e37e92b40 / 900 / 6c0 / 000, 26e474b6d80)
  are destroyed at elapsed 652 and not reused before 1149, so CreateProjectileOnAbilityActivate.IsActive (58.2
  @0x181158060: spawnedProjectiles.Count > 0, Process @0x181158210 drops destroyed ones) is false after it.
  Ability.IsReady's other refusal (model +0x8d, round time >= 10800 frames) does not apply. Still open: the forcing
  also activates Transform (a morph), which may give Magic Barrier a fresh object or cooldown.

### GAPS_LOS SET (pending/gaps_los: Tack / Bomb / Boomer / Wizard / Ninja 2-0-0 on every map, 410/410, 2026-12-10)
- FIXED (P-QUATMULVEC, VERIFIED-DUMP) spillway_* (all 5): not a LOS rule but the track points, 1 ulp off from
  Spillway's rotated "Curve" levels (localRotation (0, 0.70710683, 0, 0.70710683), scale (-1, 1, -1) / (1, 1, 1)).
  SimRecorder's `node` lines (b7287d65: every path node's Transform.position bits, recorded with
  los_probe/spillway_nodes) settle it: Unity's native quatMulVec in f32, u + u.x m0 + u.y m1 + u.z m2 with
  m0..m2 the columns of (R - I), per level (p x scale, rotated, + localPosition): 0 of 270 node components
  off (C#'s Quaternion * Vector3 matrix 15, the old double rotation more); with the exact nodes the spline
  gives 0 of 1959 points off. export_map.qrot_f32; RRBTD6_NO_QUATMULVEC. Also fixes area corners against the
  dumps on Ascent (3), Dark Path (22), Mushroom Grotto (33). rounds_maps 8 / map_mechanics 19 re-export the 7
  maps with a rotated level (extract_all.QUATMULVEC_MAPS); local data patched with only the changed values.
  Spillway recordings: 30 / 31 match (map_spillway_silas_l10_r40 differs as before, a Silas lead).
- FIXED (P-THROWCACHEZ, VERIFIED-DECOMP) coveredgarden_boomer / _ninja and los_probe/coveredgarden_boomerang_0..5:
  not the eject rule. The towers stand on WindowLowerLeft (type 3, isDisabled but active, 200 high), so
  Position.z = 200 (Map.GetAreaAtPoint 58.2 @0x181297940 never checks isDisabled). Attack keeps its
  PathSegmentInRange list (FindTarget @0x1810d6030 rebuilds it only while isThrowCacheInitialised is unset;
  Initialise, UpdatedModel, Tower.UpdateThrowCache from Map.BlockersChanged / UpdateActivePaths / ... clear it).
  At rt 1260 the window goes: Map.DestroyArea (@0x181295230) sets the towers' z to 0 but calls BlockersChanged
  only when blockers went, so the 200-high lines of sight stay and the 30-high HedgeBlocking never blocks
  (75 of 210 probe throws on segments behind it). Height term (vtable 0x228) =
  TowerModel.GetPrimaryWeaponThrowMarkerHeight @0x1814ff900: the first attack's first weapon's ejectZ when
  WeaponModel.UseThrowMarker (@0x18151ec00: eject != 0), as the clone had. Tower.los_z; RRBTD6_NO_THROWCACHEZ.
- FIXED P-FIRSTBRACKETSORT (VERIFIED-DECOMP): encrypted_ninja and los_probe/encrypted_ninja_0..4. A placed tower's
  First / Last brackets come from Attack.SetVisiblePathSegments (58.2 @0x1810d8ca0): GetPathSegmentsInRange
  (paths in order, segments ascending) LINQ OrderBy (stable) by distanceUntilLeak (b__48_0 @0x1810ea560), Last
  that list backwards. Encrypted's 3 paths share a length, so equal segments go path 0 first (rt 2883 Black 795
  over path 1's Pink 835; rt 3013 Black 827 over Green 1466); the clone broke ties by path-list rank. An
  on-the-move tower's GetPathSegmentsInRangeFast (@0x1810d6270) uses List.Sort (dotnet_sort). Only with more
  than one path. RRBTD6_NO_FIRSTBRACKETSORT.
- FIXED P-STARTWROT: geared_tack rt 715. The recorder's start tower on Geared's caught-up gear has Tower.Rotation
  -1530.0001 (W lines); the clone took its position from the first W line but kept rotation 0, so the 2-0-0's
  tack ring went out at exact angles (low bits off). The rotation comes from the W line too (test harness only).
  RRBTD6_NO_STARTWROT.
- FIXED HYPOTHESIS P-SEEKROUTESEG: bloonariusprime_wizard rt 1470. For TrackTarget's GetClosestTarget a bloon a
  route took to another path this frame is still on its old path's segment (Path.Process @0x1812af4b0 refiles
  by path and distance; projectiles see the lists from before the move), while a tower attack sees it on the new
  path (P-ROUTESEG, pending_574 map_balance_benjamin rt 3140: Black 953 routed that frame at 0.6 is among the
  Trojan's targets). The bolt, with no target, doesn't turn for Black 421 just routed from path 1's end to
  path 2's start 6 from it. Bloon.routed_from; RRBTD6_NO_SEEKROUTESEG.

### TYPE SETS (pending/types_t<round>, one single-path tier or hero level 10/20 per recording on Tutorial, abilities auto, 2026-12-10)
- Brickell (2026-12-15): 6 of 7 failing type recordings fixed (P-MINEFIRSTOPEN, P-BLASTFREEZETWICE, P-BLASTMEGA (replaced P-BLASTANYTRAVEL in the merge),
  P-PLACESIMTIME, sim-fixes-done.md; also gaps_abil/brickell_l20_a1_rstart, update58/hr_admiralbrickell_l10_team). OPEN types_t60/brickell_l20_t60 rt 1768: the Explosion 1088 of SeaMineSeeking 927
  (at (-22.43, -37.78), radius 35, pierce 20) hits 11 bloons in the game, the 11th Ceramic 1079 (prev (-33.78, -73.09),
  cell_pos (-35.08, -73.09), 37.09 away, inside 35 + 8) last; the clone has 1079 among its grid candidates and hits the
  other ten in the same order, then a hit test refuses 1079 (grid_hit passes it; likely `GameGrid::visits`, not
  checked). Probably a CollisionGrid bucket-walk question
  (GetInRange / MoveNext), not Brickell's; check against the grid recordings (mortar_025, map_erosion_mortar_502) first.
- Sets: types_t17 (regrow), types_t20 (black),
  types_t22 (white). Some t20 scenarios add a DartMonkey-205 helper (alchemist). Scenarios tools/mod/scenarios/types/t<round>/.
- Fixed (2026-12-10): HYPOTHESIS P-WINDGROW (a MoveWithWind-carried bloon whose wind came after it grows before
  the carry steps it: scrapper_100_t17 rt 263, the ejected RedRegrow turns Blue and steps 0.729 x 2.9);
  VERIFIED-DECOMP P-TAGSANY (FilterWithTags @0x180f42900 passes any of its tags; data now "Grow|Purple",
  tools/rec/patch_tags_any.py patches built game.json / mk subsets; Ezili's Heartstopper had never fired);
  HYPOTHESIS P-ACTOWN (ActivateAttack.CanUseAbility asks only the ability's own attacks, a track-fallback
  supplier counting as able: ezili_l10_t17's Heartstopper auto-cast at 3188 = the first Regrow, MOAB Hex never
  without MOABs; obyn_l20_t17's Brambles at 2393 with no bloon on screen, its AT line "-1 1").
  Counts: types_t17 340 -> 347/385, types_t20 344 -> 346, types_t22 339 -> 341, bad 69 -> 70 (corvus_l20_bad);
  newly match also heli_030_t17, heli_040_t22, ninja_010_t17, scrapper_{010,020,100,200,300}_t17, corvus_l10/l20_t20.
  No set dropped (scrapper, _scrapper_582, the 16 cancel-no-target towers' sets, lives, hero_levels, mk_hero, sky).
- Fixed (2026-12-10, types_t42 rainbow 142 -> 215/286): VERIFIED-DECOMP P-EMITABS (Spawner.AddEmissions
  @0x180f71bf0 adds (float)Simulation.time.elapsed to each emission time in f32, Process compares with
  (float)elapsed: round 44's third Zebra group, 16.833334 s x 60 = 1010.00006, comes on round frame 1010 when the
  absolute sum rounds down; every super_* t42 and most spike/sniper/tack/wizard t42); VERIFIED-DECOMP P-HITREGROWN
  (Bloon.Degrade @0x180fb1ad0 calls CreatedChildren once per Damage over the final children with the hit bloon's
  layerNumber / lowestLayerNumber: under a regrown hit bloon every new child of the cascade gets lowest 0;
  boomerang_003_t42 rt 533); HYPOTHESIS P-BIRDGROW (a Gyrfalcon pet hits in its own Process: a regrow bloon sent
  in or before the pet's first frame has had its Grow that frame, so a snatch at the ceiling starts the timer a
  frame later; beast_003_t42 rt 78 -> 258).
- Fixed (2026-12-10, t44/t46 tower pass): VERIFIED-DECOMP P-FREEZEHITTAGS (Freeze.Collide 58.2 @0x180fe4020 reads
  the FreezeModifierForTags tags of the bloon hit only, and AddMutatorForNumLayers cascades that lifespan to the copies
  the hit made: ice_040 Snowstorm on a Zebra, its White copy keeps 360 frames, not White x0.5; RRBTD6_NO_FREEZEHITTAGS);
  VERIFIED-DECOMP P-CHILLMOABONLY (Chilled.Collide @0x180fb9180: slowMutator on a non-MOAB only without affectMoab
  (ChilledModel +0x58), moabSlowMutator on a MOAB only with it: sky_004 / sky_005 slow no non-MOAB, the game's
  ChilledSlow only on MOABs; RRBTD6_NO_CHILLMOABONLY). Newly match ice_040_t42/t44, sky_004_t42/t46,
  sky_005_t42/t46; t42 215 -> 218, t44 222 -> 223, t46 224 -> 226; none newly differ (t17..t60, bad, lives,
  hero_levels).
- Fixed (2026-12-10, t60 MOAB-class pass): VERIFIED-DECOMP P-TAKEDOWNOFFMAP (TargetGrapplable.GetTargets
  @0x180de4610: BloonManager.GetTargets over the range + FilterBloon, no screen bound: bucc_040/050_t60 hook the BFB
  at x -175.9; RRBTD6_NO_TAKEDOWNOFFMAP); HYPOTHESIS P-DISTSETDEEP (DistributeToChildrenBloonModifier's 1-layer
  mutator is copied to the hit's copies, so every layer passes overkill on: super_040/050_t60, Tech Terror's 2000 on
  a BFB destroys the whole tree, HB "Bfb True", +920; RRBTD6_NO_DISTSETDEEP); VERIFIED-DECOMP P-MOABCANCEL
  (TargetMoab as the only supplier, <GetTargets>d__4.MoveNext 58.2 @0x18111eb10 = Attack.GetVisibleTargets of
  MOAB-class bloons: a cancelIfNoTargets ability (MOAB Assassin / Eliminator) waits for a MOAB in sight; bomb_040/050_t60
  first auto-cast at 238, not 199; RRBTD6_NO_MOABCANCEL).
- Open, leads:
  - scrapper_* in t62 / t93 / t33. FIXED part (P-SECLINK): the x-x-3/x-x-4 SuctionProjectile (the
    MultiEmission's secondary) has its own LinkProjectileRadiusToTowerRange, so its radius is the tower's
    range (60), not the model's 30 (game suction hits reach 59.99 past the bloon's edge; game_data 33
    range_radius on the secondary). First difference now scrapper_003_t62 rt 96 (was 8), _t33 rt 2167 (was
    2078). Next lead: the third held pair (Purples 528/536, sucked in at rt 43-44) is shredded at rt 97 in
    the game, rt 96 in the clone (pairs at 61 / 79 match, 54 frames after the suction hit): compare the
    held bloon's move to the suction centre (game WC lines) with ScrapperBloonBehavior's Move / the
    arrival frame (+0x90). The 0-x-x scrapper diffs (030, 040, 050, 300-500) are something else.
  - ice_004 / ice_005 (t44, t46). Mutable.AddMutator (58.2 @0x180f34f20) on an id already there resets it to that
    mutator's own total (+0x28), and a copied mutator's total is what was left at the copy; Bloon.AddMutator
    (@0x180fb0520) cascades to childrenCreatedOut. That explains Black copy 682's 45 but not the White copies' fresh 90.: a hit on a frozen Rainbow (ice_004_t46 rt 287, Ice:Regular:Freeze 45 left): the
    game's White copies get a fresh 90, the Black copy keeps the inherited 45, the hit bloon 90; the clone gives every
    copy the inherited 45 (a freeze-immune copy doesn't take the parent's freeze, then the cascade adds it fresh?
    needs Bloon.CopyMutatorsFromBloon / AddMutator cascade read).
  - mermonkey_050_t46 rt 131: the 6-frame targetless weapon (pierce 240) fires again in the game (PO 293), not in the
    clone (one shot at 125). Mermonkey-specific.
  - The t44/t46 tower diffs have no one shared type cause: first diffs differ per tower (druid_050 weapon 2 at 596,
    alch_050 / village_040 a last-frame throw, desperado, engineer_004, dart_040, scrapper set gap, sky_050).
  - heli_030_t42 rt 434: a ZebraRegrow Downdraft blew back to the entrance (173.6) leaves it a frame early in the
    clone. druid_040_t42 rt 122: FIXED 2026-12-15 (Vine Crush's MultiInstantEmission, P-MULTIINSTANT).
  - t42 rest (71): untriaged; many heroes (adora, brickell, churchill, corvus, dand, etienne, jones, obyn, psi,
    rosalia, sauda, silas, gwen), desperado_*, druid_*, mermonkey_*, scrapper_*, heli_*, ice_*, engineer_*.
  - Alchemist, every tier in t20 (5-6 state frames): the potion's target is popped by the helper Dart in the
    same frame (alchemist_001_t20 rt 553): the game expires the potion and makes its AcidSplash that frame
    (pierce 15 at the bloon's spot), the clone jumps the potion there (ArriveAtTarget.OnBloonDestroyEvent) and
    splashes a frame later. Not a type rule; the exhaust order vs the Dart's collision. FIXED 2026-12-10 by
    P-ARRIVENOW (58-leads.md); the t20 set was not re-run.
  - sky_400_t20 rt 244: Windlash re-blows Yellow 698 (a copy made by a 2-layer hit on Black 653 at 213, WI
    lines for both) 30 frames later; the clone doesn't re-blow the copy (windlash_step / wl state of copies).
  - ezili_l10_t17: Heartstopper's auto-cast shot is one frame early in the clone (3188 vs 3189: the game's
    processOnActivate shot after an ability_auto cast waits a frame) and its pierce is 10000000 vs 9999999
    (a +1 pierce buff, Sacrificial Totem?, on the ability attack in the clone only).
  - scrapper_003/004 (both sets): the hover air unit, the known scrapper set gap (scrapper 14/17).
    2026-12-14, types_t17/scrapper_003_t17 (first position diff 92 -> 2709): FIXED P-HOVERDIST3D (the hover's
    speed boost range test is 3D: a held bloon at z 260 never boosts a stayInTowerRange hover), P-HOVERZONENOW
    (the hover's followAirUnit slow zone meets bloons moved after the towers from the hover's new spot),
    P-ZONESAMEID (a zone slow with an id a hit slow already holds adds nothing), P-CHARGEHELD (HYPOTHESIS: the
    charge's GetTarget finds held bloons near the hover; since backed: GetClosestTarget @0x181309fb0 falls back
    to a grid query over off-track bloons when offTrackCount +0x224 >= 1, ScrapperBloonBehavior.Attatched raises
    it, Path.Process @0x1812af4b0 leaves them out of the segments; the centre-point test is INFERRED and
    wind/trance off-track bloons are not added yet).
    Then FIXED: P-CHARGEREMAKE (Bloonscrapper.UpdatedModel @0x18102d2f0 always calls UpdateProjectile
    @0x18102d200: the charge's model update remakes the ShredHitProjectile), P-CHARGESUCTION (ChargeMutator.Mutate
    @0x18104ec90 x3 suctionSpeed +0x34 while charging), P-SHARECD (AbilityShareCooldownWithAbility.Activate
    @0x1811233f0: the other abilities named in abilityIds start their own cooldown; data field Ability.share_cd
    from build_game_data.py; existing game.json patched with tools/rec/patch_share_cooldown.py, so hosted data
    needs a rebuild), P-SCRAPSTRIP (AddToScrapper.Collide @0x180fa9490 strips Camo/Regrow from a non-MOAB base id).
    Newly match: scrapper_003_t17/t22, 004_t17, 030_t17/t33/t46, 040_t20/t22/t33/t44/t46/t60, 050_bad/t42/t44.
    OPEN: scrapper_040_t17 rt 124 ScrapProjectile 675 hits Red 663 one frame early (pierce 9999998 vs 9999999;
    bloons all match); the charge mutator's expiry remake (UpdatedModel at removal) is not modelled.
    2026-12-15 FIXED P-CHARGELEAK (HoverMovement.OnBloonLeaked @0x18105cd10: cd -= chargeRefreshAfterLeakFrames,
    0-0-4 45 s, 0-0-3 0) and P-CHARGETOWER (the charge's GetClosestTarget is centred on the owner proxy +0x58 =
    the tower, no filter: segments within 27 of the tower, else held / off-track bloons within 25 + radius 8 = 33
    of it; t20 / t22 / t42 0-0-4 charge frames fit to 0.1). P-CHARGEHELD's hover-centred test is now only the
    RRBTD6_NO_CHARGETOWER fallback. Newly match scrapper_003_t20/t60/t93, 004_t20/t22, cmb0209, cmb0354; none newly differ (28 sets).
    Charge times in each recording: ShredHitProjectile destroys (`X destroy 402`) = charges; lives drops = leaks.
    FIXED 2026-12-17 scrapper_500 rotation (P-SCRAPTURN, HYPOTHESIS): the W lines carry the tower rotation every
    frame. types_t62/scrapper_500_t62: the 5-0-0's throw started at rt 11 turns the tower at rt 12 to Purple 446
    where it is held (-144.38, -22.9) = -66.42551 (the old "99 - angle / one slowed step" reading was wrong), AT 393 0
    stays 446 at rt 12-13 and drops at 14, after the bloon's first suction Move at 13; scrapper_500 rt 77-79 and t42
    rt 14-16 the same (capture, then two frames). The clone refused the off-track target at once. Left after it:
    a 1-ulp turn at the throw's end (t42 rt 19: the clone turns -67.616646 -> -67.61665 in attack 1, the
    MoabCloseAttack (useMainAttackRotation), not in the point-Target branch; the game keeps it; cmb3019 rt 46, cmb2072 rt 31, cmb0419 rt 385 are 1e-6 the same way).
    Other first diffs (post-c5d628b8): 003/004_t28 rt 151 hover shot 0.05 off; 003/004_t62 rt 81 and 003/004_t46
    rt 183 bloon positions; 004_t60 rt 358 / 004_t93 rt 326 a Bfb 0.03-0.05 off; 004_t42 rt 62; 004_t44 rt 1372;
    003/004_t33 rt 2655 / 3060; 003_t44 rt 657; 003_t42 rt 118.
  - bananafarm_001/002 (31 position frames in both sets): not type-specific.
  - FIXED 2026-12-15 Etienne (P-UAVRESYNC, RRBTD6_NO_UAVRESYNC; heroes.md P-ETIENNEBUFF): drones keep his
    Range:Etienne until the UAV / UCAV's arrival re-syncs them. Newly match etienne_l10_t17/t20/t22/t28/t42/t44/
    t46/t60/t62/t93, etienne_l20_t17/t20/t22/t33/t42/t60; nothing newly differs. OPEN: etienne_l10_t33 rt 2098 and
    etienne_l20_t28 rt 2269 (a drone's HM y 2e-6 off: heli repulsion float order), etienne_l20_t93 rt 1195 (drone
    463 sets off with vy 0.01226 vs game 0.0075; its 4 neighbours 15 away in a ring, sums match, so the goal or
    the neighbour list differs), etienne_l20_t44 rt 402 (the 10 UCAVMissiles made 400 off by ~0.015: homing),
    etienne_l20_t46 / t62 / bad untriaged.
  - CLAIMED by the hero session (claude/visual-gaps-cae426, 2026-12-10): every hero recording in types_t17..t46
    (169 differ on 2026-12-10's master + f82f630d / b42a5d87: adora, benjamin, brickell, churchill, corvus, dand,
    etienne, ezili, gwen, jones, obyn, pat, psi, rosalia, sauda, silas at l10 / l20). The type researcher takes the
    towers. Set counts then: t17 347/385, t20 345, t22 341, t28 347, t33 352, t42 139/286, t44 220, t46 222.
  - OBYN l10 (2026-12-15): P-WALLCASH (heroes.md); left obyn_l10_t93 (the expiring Totem's zone, heroes.md OPEN), t62 (20 position frames).
  - SAUDA l20 / NINJA 0-4-0 (2026-12-15): P-SAUDALV19 (heroes.md), P-SABOTAGERT (ninja.md). ninja_040_t17 / t42 / t62 FIXED
    2026-12-16 (P-SABOTAGEFRAMES / P-WINDGROWCOPY, ninja.md). (2026-12-15, later) Sauda's lv7 / lv11 bonuses ported (P-SAUDALV7); the Sauda-only failures were Sword
    Charge's ClearHitBloonsWhenNoLongerColliding (HYPOTHESIS P-FORGETGRID, heroes.md): sauda_l20_bad / a1_early match;
    OPEN sauda_l10_t62 rt 1022 (MOAB re-hit the rule doesn't give), sauda_l20_t62 rt 1035, sauda_l20_t93 rt 982.
  - EZILI (2026-12-16): P-IGNMUTATOR (Heartstopper's IgnoreDmgImmunity mutator) / P-HEXJUMP (MOAB Hex jumps
    on pop), heroes.md EZILI. Left: l10_t22 / t46 (Heartstopper pierce, rt 3586), l10_t60 / t93 / l20_t60
    (list order only), l10_t62 / l20_t62 (position only), l20_t93 (bloons exact after P-CLEANSEMORE,
    2026-12-16; list order from rt 776 and one health frame at 812 left: heroes.md).
  - CORVUS l20 (2026-12-16): FIXED VERIFIED-DECOMP P-HAUNTPURPLE (RRBTD6_NO_HAUNTPURPLE): Haunt.Initialise
    (58.2 @0x1813518d0) clears bit 8 (Purple) of the haunted bloon's model bloonProperties (+0x80), which
    Bloon.PreCheckDamageOutcome (@0x1812f3d20) tests (types_t62/corvus_l20_t62 rt 26: the Spirit, immune 73,
    pops haunted Purple 533). Newly match corvus_l10_t22 / l10_t62 / l20_t60. Left: corvus_l20_t62 rt 2463
    only (Spirit pops MOAB 1263 at the track end into Ceramics at 1093.28 - 6.675 k; the 1093.28 one leaks
    at once in both; Ceramic 3046 at 1086.60 (radius 8, past the Ceramic leak point 1076.2-1077.5) is hit
    at rt 2464 by the Spirit and by the Haunt Explosion made at 2463 before it leaks in the game, while
    the clone moves / leaks it first (rt 2464 DBGDMG: Explosion hits only 3055 and Purple 635). Look at
    how a bloon made in a tower's turn takes its first Bloon.Process leak check); l20 t22 rt 1721, t33 1939, t42 526, t46 1086:
    the Spirit's projectile 0.3-0.8 off (the Spirit movement family, heroes.md).
  - T5 WIZARD / ALCH / SPIKE (2026-12-16): P-CREATEDACTS / P-MORPHAGAIN / P-LASTTHROWKEEP / P-RECASTSAME (sim-fixes-done.md), +48. Left:
    spike_050 rt 1024 (the second Spike Storm volley picks different random spots from the passive one; the game lands both identically),
    wizard_050_t60 (clone auto-casts Summon between frames at 1319; game casts in frame 1320 after the Wall of Fire throws),
    heli_050 (the Marine's spawn spot from CreateTower.Exhausted @0x180fd4f30 unexplained).
  - Untriaged (first look only): heroes adora, benjamin, brickell, corvus, dand, etienne, jones, rosalia, silas,
    churchill (t20; claimed above); towers desperado_004/040, druid_040 (all 9 FIXED 2026-12-15: P-CANCELFILTERS / P-MULTIINSTANT / P-VINEOWNWEAPON / P-INSTANTGRIDMARGIN), druid_400, engineer_400_t20,
    mermonkey_003/004, mermonkey_040 (9/11 FIXED 2026-12-15, P-TEMPANIMKEEP / P-PODPREV), mortar_040, ninja_040_t17, sky_020_t17, village_040, ace_040 (FIXED 2026-12-15, P-GZPMSWITCH).
  - FIXED 2026-12-15 mermonkey_040_t17/t20/t22/t28/t44/t60/t62/t93 (t33 already matched): Riptide Champion's
    ActivateAttack weapons keep animationStartedAt between activations (P-TEMPANIMKEEP: the throw the last 3 s
    cut short spawns as the next activation's first throw starts, Weapon.Process 58.2 @0x180f41f80); and
    TargetSelectedPointOrDefault keeps the default bloon's spot from the last throw and aims there once no bloon
    is left (P-PODPREV, <GetTargets>d__26.MoveNext @0x181135590; default bloon only inside the world bounds).
    The reset of that point (Process clears it while the Attack is paused) is cleared at the activation's end in
    the clone: HYPOTHESIS.
  - OPEN mermonkey_040_t42 rt 322: ZebraRegrow 310 (degraded at 142 from Rainbow 245 the ability's freeze hit,
    "M copy 310 from 245") regrows at 322 in the game (142 + 180) with no BM line, i.e. no freeze mutator on the
    Zebras; the clone keeps "Ice: MermonkeyFreeze" (layers 2) on the immune Zebras, so Bloon::frozen() pauses
    Grow (the hold is already off by P-FREEZEIMMUNE). Find where the game drops the copied freeze on an immune
    child (FreezeModel.Mutator.Mutate 58.2 @0x181537f40 has no immunity check; Freeze.Collide @0x180fe4020
    checks IsImmuneByProperty only on the hit) before porting.
  - OPEN mermonkey_040_t46 rt 3033: four Whites ~1 unit behind in the game (untriaged).
  - FIXED 2026-12-14 desperado_040 (P-MTPGETTARGET, RRBTD6_NO_MTPGETTARGET): MarkedToPop.Process asks
    Attack.GetTarget (58.2 @0x1810d7550, a fresh supplier query), not hadValidTarget; an unmarked bloon in
    sight at the activation keeps the marking phase. Plus the throw-slot bookkeeping skips an ability with no
    ActivateAttack weapons (Take Aim; RRBTD6_NO_EMPTYABILSLOT). desperado_040_t17/t22/t60 + desperado_050_t42 match.
  - FIXED 2026-12-15 desperado_040 (HYPOTHESIS P-MTPENDLATE, RRBTD6_NO_MTPENDLATE): when MarkedToPop ends (the
    execution weapon ready with no target or its time up) the tower's other attacks stay paused that frame and act
    from the next (types_t62/desperado_040_t62: last execution shot rt 271, the rifle at 275 in the game, 274 in the
    clone). desperado_040_t20 / t28 / a1_moab match; OPEN desperado_040_t62 rt 2926 (MoabFortified health 200 vs
    240), desperado_040_t93 rt 298 (BfbFortified health 1644 vs 1654).
  - OPEN mortar_040_t17 rt 276: Explosion 1641 (r 20) hits Blue(Regrow) 1607 28.72 away (bloon r 8). Read
    58.2 CollisionState.MoveNext (0x182ac0880, the bloon enumerator in the HS stacks; GetInRange 0x182abfc50 /
    0x182ac0640): override -1.0 (DAT_1843efc70) so the object's Radius (Bloon+0x150 = BloonModel.radius,
    UpdatedModel @0x1812f6220); only the query's own bucket or an in-box bucket skips the distance test.
    Game-only data (tools: scratch scan of H vs B lines): Explosion first-frame hits past 28 are 28.24, 28.52,
    28.72, 29.78, all bloons in cell (4,14) (x -152..-162, path dist ~174-179, just past the entrance) with the
    blast in (7,14)/(7,15); non-hits there at 29.47, 29.96, 30.13+ and elsewhere at 28.35-28.6. So a
    near-entrance radius / position effect (trackScale? Bloon.Process sets display scale from
    DistanceToExtraPointInfoBloon; whether the grid radius uses it is unread). No clone change.

- OPEN silas_l10/l20 in types_t* (23 recordings), 2026-12-14: types_t17/silas_l10_t17 rt 1100, a frozen
  (Ice:Regular:Freeze 66/97 left) twice-rimed Blue hit by the main shot (damage 0 + Rime bonus) loses two
  layers in the game (M deplete 1, two `R d` draws, HB Red destroyed; no Explosion PO, no freeze re-add),
  one in the clone (Red left). The same projectile and mutators at silas_l03_r20 rt 179 (Pink) lose one
  layer and emit the Explosion. Counting every Rime stack (no dedup) breaks rt 177. 58.2 SilasApplyRime.Collide
  @0x1810020b0 has a freezeEnablePercentChangeToFreeze NextDouble branch, but the decoded models have it off.
  Next: find what draws the two randoms on that hit (Bloon.Damage of a frozen bloon? the freeze's
  layer deplete?).

- Rosalia in types_t* (2026-12-14): P-INSTANTLASTPOS fixed rosalia_l20_t17; P-KCFIRSTPREV (HYPOTHESIS, a charge
  cast between frames meets the bloons at `prev` on its first check) fixed rosalia_l20_t20's rt 1188 pierce.
  rosalia_l10_t17 / l10_t20 already matched on the pubsync merge. OPEN rosalia_l20_t20 rt 3593 (last 3 frames):
  the game's ability_auto Scatter Missile goes off after rt 3592 (2701 after the 891 cast; t17's after 3591,
  2700), the clone's after 3591. Its attack (First/Last/Close/Strong, FilterOffscreen without radius, range
  9999999) has one candidate, YellowRegrow 9377 at x -153.34 (3591) / -151.67 (3592) / -150 (3593): both cast
  frames are off the map by WORLD_X 150, so the clone's cancelIfNoTargets check (activate_can_target, no
  offscreen filter) lets it through and the game's refuses one frame longer. Needs the FilterOffscreen bounds
  the supplier's GetTarget uses (not 150 flat?) before changing activate_can_target.
- Rosalia in types_t* (2026-12-16): P-KCCAMO (recording-backed: the charge's touch skips Camo while its
  FilterInvisibleModel is on; rosalia_l10_t33's resting charge takes nothing from RedCamo/YellowCamo for 1700
  frames) newly matches rosalia_l10/l20 t33, t42, t44 and l10_t46. OPEN: rosalia_l10_t62 rt 461 (game -2 as the
  charge flies at MOAB 558: the HP lines drop Purple 938 from charge 912's hit list at 459-460, when it's 10.4 /
  11.9 away, and list it again at 461; clearing every untouched bloon (tried, P-KCREHIT) breaks l20_t20 / l20_t46,
  so it's flight-only or something else), l10_t93 rt 638, l20_t60 rt 1249 (one pierce each), l20_t46 rt 3482,
  l10_t60 rt 1738 (Scatter Missile 0.015 off), l20_t93 rt 1249 (missile).
- DanD in types_t* (2026-12-15): the links do apply (the earlier "577" casts were a misread: SimRecorder
  writes AB lines before their frame's F line, so an AB under "F n" went off after frame n + 1). Fixed:
  P-MORPHLINKPRE, P-LEAKCDRLAST, P-DARKSHIFTFINISH, P-DARKSHIFTHIDE, P-PRELEAKUSED (heroes.md DanD). The
  Mac's game.json was patched with tools/rec/patch_darkshift_finish.py (darkshift finish / hide).
  dand_l10_t17 first diff rt 610 -> 1190. DONE since (Warcry is modelled: P-WARCRY* rules). Then: Warcry (WarcryModel, 58.2 Warcry.Activate @0x181256e80,
  Process @0x181258240, ProcessAttack @0x181257c90, GetTarget @0x181257120, End @0x181257000; decompiles in
  research/dumps/decomp/Warcry) is not exported or modelled: the clone's Warcry does nothing. The game's
  (cast after rt 1189) hides the tower (pausedAttacks) and sends a WarcryProjectile (pierce 18, damage 30,
  TravelStrait 500 for 0.138 s, radius 10) every attackIntervalFrames 12 for up to maxDurationFrames 720
  (projectileTravelDistance 69, targetRange 9999999); the first one appears at rt 1190 at (-8.23, 32.97),
  the tower at (0, 0). BlockAbilityDuringAbility: LeapingSmash and Warcry block each other while active.
  Same swap took rosalia_l10_t22 state frames 861 -> 86: refresh that folder's game.json and re-baseline.

### UPDATE58 hr_*_team (hero + Super 5-0-0 / Bomb 4-2-0 / Village 3-2-0 on Tutorial, 2026-12-15)

57 of 80 differ. Leads, most shared first:
- FOUND frame-1 supports on a levelled hero (2026-12-22): P-LEVELATTACKS, sim-fixes-done.md. Not the hero's own attack:
  the rt-1 shots are the attacks his levels add (Icewall, NetTrap, Totem, UAV spawner), new Attacks after every tower.
- FOUND hr_strikerjones_l10/15/20_team rt 283 (2026-12-21): the pierce x1.25 is Striker Jones's level 8
  RateSupportBombExpertModel, which the exporter skipped, not Artillery Command: P-BOMBEXPERT, sim-fixes-done.md.
- FOUND hr_rosalia_l5..l20_team, hr_sauda_l20_team +3 pierce (2026-12-22): P-PIERCEDESC2.
- OPEN hr_psi_l15/l20_team rt 329: the clone's True Sun God throws two shots at 329, the game's next are at 338 (then
  pierce 1 vs 9 is only the two pairs compared). Psi's held Ceramic 1209 goes at 329, the seven others at 330; what the
  clone's Super Monkey aims at on 329 needs a trace.
### MORE_COMBO (pending/more_combo0-7, 2-5 towers + hero, checked placement, 2026-12-16)
- ~1340 differ on main 0.865. Failure grows with round (61-79 about half). Fixed: P-PASTENDWIN (rounds past endRound
  end the game: every Medium combo past 60 and Hard Standard / Reverse / ABR past 80 that ends a round froze the frame
  count) and P-STARTWID (Geared start spots), see sim-fixes-done.md.
- First diffs of the 133 two-tower DIFFs: rt 2 cash in Druid combos (cmb1204 / 2874 / 3797: game +240, clone +360 /
  +480 at rt 2), rt 7 Alchemist projectile positions (cmb1613 / 1700 / 1843 / 2779), Reverse rt 1 bloon spots
  (cmb0346 / 1669 / 2098), Village pierce at rt 2092 (cmb0720 / 1985 / 3422), regrow children at rt 715,
  cmb0091_boomerang_ace_gwen rt 373 (one extra clone projectile), cmb0112 (Reverse, BFB health at rt 1001).
  Druid rt 2 fixed (P-AUTOONCE).
- Village x-5-x (Homeland Defense) in CHIMPS combos, rt 2092 (cmb0720 / 1985 / 3422): the clone keeps the other
  fixed by P-CTAEND (sim-fixes-done.md). Ruled out (45 min each, no fix): cmb1669_ace_alch Reverse rt 1 (clone's Red 3
  frames ahead, round 2, tower 0 refused), cmb0091_boomerang_ace_gwen rt 373 (boomerang 1388 expires in the game, not
  the clone), Alchemist rt 7 (ArriveAtTarget alt_speed 250 first-frame fraction, game 0.861 vs clone 0.752).
- Alchemist rt 7 (cmb1613 / 1700 / 1843 / 2779, the alch with a second tower): the first potion's first move is
  shorter in the clone (cmb2779 projectile 133 from (-16.36, -100.36): game 5.76, clone 5.03), equal again at rt 8.
- Clusters at 8f521b9a (first divergence of the 1,253 DIFFs, `~/cmbfirst` on the Mac): 37 Reverse at rt <= 2 (bloon spawn
  spots), ~60 more at rt <= 10 (projectiles, mostly CHIMPS), the rest spread from rt 60 on.
- Reverse rt 1 (2026-12-16): (a) FIXED by P-REVSPLITTER (sim-fixes-done.md, +23 of the 426 Reverse recordings). P-REVSPAWNPOINT (sim-fixes-done.md) fixes the spawn distance on maps with a LeakPoint
  (Midnight Mansion, Dark Dungeons, Dark Castle). (a) was the reversed spawn PATH order (Balance's first Green on
  reversed PathLHEnd, Dark Dungeons PathRight): the reverse splitter is now exported and used (commit 5a0e1ed1).
  Still open: (b) Midnight Mansion reversed speeds (cmb0353 / 1201 / 3887,
  rt 12): from rt 11 the game's Zebra keeps a constant 1.1199 a frame past reversed point 4 (speed 5 -> 1), and
  the clone slows to 0.9375. Not explained by the point speeds; ruled out a shifted speed table.
- Other clusters (2026-12-16, first projectile owner at the first position difference, `~/cmbpid` on the Mac):
  Bloonscrapper ~40 (a held bloon's suction step 0.01-0.5 off, e.g. cmb0809 rt 9 (0-0-3): game step (1.5415, 1.3338),
  clone (1.5267, 1.3264) from (-154.38, -22.9); the known suction-precision lead in towers/bloonscrapper.md; 2026-12-17
  P-HOVERTURN (hover moves in its tower's turn) / P-SCRAPTURN (throw keeps turning to an unmoved held bloon) fixed
  cmb0052 and moved cmb0809 9->62, cmb3369 9->270, scrapper_500_t62 13->210. Left: cmb0809 rt 61 the game shreds Red
  526 one frame before the clone (arrival Move 32, shredRateFrames 30; Bloonscrapper.Process after the collisions;
  Trident-degrade boost ruled out); cmb3374 rt 2 the 0-0-3's shredHit projectile 103 shows the hover's previous-frame
  spot (-112.321434, 82.16258) in the clone; 1-ulp turns (scrapper_500_t42 rt 19, cmb3019 46, cmb2072 31, cmb0419
  385; TAN60 and ucrt sinf/cosf ruled out); cmb0160 rt 43 projectile positions;
  2026-12-17 x-5-0-1 lead: _scrapper_582/scrapper_501 (and scrapper_5xx in gaps_boss, rt 88-93) differ only in
  positions from rt 88: the game turns the tower once more (-66.74579 -> -66.65286) in the frame its
  MoabCloseAttack lets the held MOAB 446 go (AT 393 1 -1), the clone keeps -66.74579, so the suction centre
  (offset turned by the rotation) and the MOAB's pull drift 8e-4. The held-MOAB turns rt 79-87 don't come
  from the P-ROTALWAYS block (a fallback to rot_held there turned to -70.35, reverted); find the clone path
  that turns it while held and let it run on the release frame), Spike
  Factory x-5-0 ~18 at rt 1024 (the second Spike Storm volley: cmb0347, game 4 identical pairs, clone 4 at the game's
  spots + 4 at the spots the game uses at 1026), Geared rt 4 ~8 (P-STARTWROTAFTER fixed cmb0602 / 1954; cmb1205 / 1576 / 3073 / 0365 still 0.0005-0.4
  off at rt 4: the turn after rt 1 is 1.11771 in the clone and 1.11128 in the game (-89.582275 -> -88.47099), so some
  turn state from before rt 1 (smoothing / the gear's share) is missing. Was cmb0602 / 1205 / 1576 / 1954 / 2898 / 3073 /
  0365, mostly position-only: a tower on a gear turns to its target a frame early; cmb0602 game 133.59668 ->
  133.142 -> 133.13318, clone 133.14388 -> 133.1332; cmb1205's Dartling -89.58 -> -84.86 over rt 1-4, the clone's
  -84.41 at rt 4), Sniper x-3-x bounce ~6 (FIXED by P-BOUNCEKEEPOFF; was cmb3115 rt 192: the game's bullet moves 5.28 toward its next target,
  the clone's jumps onto it), and Desperado / Alchemist / Wizard x-5-0 pairs.
  Spike Storm recast (45 min, unresolved; also types_t46/spike_050_t46): ability_auto recasts it after frame 1022
  while the last storm has 1 frame left (P-RECASTSAME replaces it). The game makes one missed-frame double per
  storm weapon in frame 1023 (8 spikes, angles 122.5 / -120.0 / 126.9 / 135.3), then the next double at 1026.
  The clone makes those 8 plus one more single per weapon at 1023 (angles 170.5 / -155.8 / 150.3 / 124.7, near the
  game's 1026 ones), so its 1026 volley is short. Suspects: the between-frames activation pass
  (use_ability_after_event, towers_phase(Some(t))) and frame 1023's pass both fire the recast weapon (last = NEVER
  plus the kept missedRate). Ruled out RRBTD6_NO_RECASTSAME / NO_ONCEREMOVED / NO_ACTIVATEFRAME (no change).
  Desperado 0-0-3 (4: cmb1589 rt 572, 1690 rt 871, 2429 rt 757, 2439 rt 1887; first look only): a three-shot fan made
  away from the tower (cmb2439: P 2876/2884/2892 created at (-34.66, -88.20) etc., speed 8.43). The clone's fan has
  the same shape, moved by one offset ((-4.55, +3.85) in cmb2439), so its creation point (a bloon's position?) is off.

### GAPS_BOSS Blastapopoulos (2026-12-17)

- First diffs of the 60 differing blastapopoulos_* are scattered (rt 61-3417; most a cash / skull-health step), no big cluster.
  P-BLASTSLOWLIFE (sim-fixes-done.md) fixed sky_500. OPEN mortar_005 (3 position frames): the game's Wall of Fire
  shots 482 / 555 (clearHits / refreshPierce 0.1 s) touch Blastapopoulos1 every frame from 178 and are destroyed
  (Purple immune, DestroysProjectilesIfImmune) only at 184, their first hit-list clear after the entrance; the clone
  destroys them at 182, its first frame with the boss valid. Ruled out: IsCollisionValid @0x180fb2dc0 rejects an
  invulnerable bloon before CollideBloon adds it to collidedWith (so the entrance touches can't fill the list), and
  boss damage lands from rt 181 in 13 other recordings. Not yet read: why 182 / 183 are invalid in the game.
  (2026-12-22: blastapopoulos_druid_050's vine, also a 6-frame clearHits shot on the boss through the entrance, hits it at
  181, between two clears, so the list is empty then; Bloon.Damage's immune branch @0x1812ef7f0 depletes the shot without
  any pierce test.)
  (2026-12-23: OT 413 ends at 180 here too. Not the lineage test either: 15 other gaps_boss recordings (gwen, ninja, rosalia,
  spike_005 ...) damage the boss at 181 with a shot whose hit list holds the Moab. Bloon +0x218 in IsCollisionValid is
  nonTargetable, ProjectileModel +0x80 ignoreNonTargetable, +0x4e canCollisionBeBlockedByMapLos (off here).)
  Overheat is ported (P-OVERHEAT, P-OVERHEATBURN; sim-fixes-done.md).
### UPDATE58 (2026-12-18)
- update58 926/1179 after P-SLOWMUTATETAGS. Remaining DIFFs by name: lg_* 64, rt_* 43, hr_*_team ~50 (see "UPDATE58
  hr_*_team" above), bucc 10, druid 8, ice 6, engineer 4, ninja / dartling 3, mode_hard_magiconly_wizard 2, desperado /
  boomerang / alchemist 2 (alchemist_015/025: 4 position frames only), mp_sanctuary_sub (rt 741: one extra clone
  projectile, throw #2 game 747 vs clone 738). lg_42 / rt_0011 / rt_0024 give no result (also before).
- lg / rt grouping (2026-12-18, at 44e01398, 110 DIFFs; owner of the first clone-only projectile at the first position
  difference, from a temporary DBGFIRSTPID print, removed): no projectile (bloon / state / cash first, mostly rt > 100)
  36; MonkeyAce 13; Alchemist 10; Dartling 7; Wizard 7; Ice / Super 4 each; Engineer / Bloonscrapper / Sub 3; the
  rest 1-2. By frame: rt 1-2 9, rt 7 7 (Alchemist x6 + Bloonscrapper rt_0021), rt 17 3 (Alchemist), the rest spread.
  - PARTLY DONE 2026-12-18 (P-AIRATTACH / P-PMONTHEMOVE, sim-fixes-done.md): rt_0026 now first differs at rt 4
    (another tower), rt_0030 at rt 2; lg_29 (Heli-102 at (8, 86) on Sanctuary: plane 8.0 vs game 7.982911), rt_0017
    and rt_0044 still at rt 1: a non-PathMovement air unit (HeliMovement) on a moved area; extend air_follow_unattached
    (map_logic.rs) once its Attatched timing is checked. DONE 2026-12-22: P-HELIGROUNDED / P-PLANEGROUNDED
    (rt_0017 and rt_0044 still differ at rt 1, see the last section).
  - Ace rt 1 (lg_29, rt_0017, rt_0026, rt_0030, rt_0044; Ace with a 0-0-x weapon placed before the round): its 8
    radial MainProjectiles start from a different spot. rt_0026: tower at (19.97561, -106), plane (19.976686, 106); the
    game's darts start at (19.97561, 88.0356) (tower x), the clone's at (20.0, 88.0356). rt_0044: y 89.28 game vs
    121.88 clone; lg_29: (92.32, 68.18) vs (92, 68.04). Looks like the clone emits from an older / unsnapped spot (the
    placement input?) rather than the tower's final position; not traced (find the 0-0-x radial weapon's origin).
  - Alchemist rt 7 / 17 (lg_17, 22, 57, 64, 75, rt_0000, rt_0018, rt_0035, rt_0053; lg_37 rt 6015): the first
    potion's first move, the MORE_COMBO "Alchemist rt 7" lead above (ruled out once after 45 min).
- "No projectile" 36 regrouped (2026-12-18, at 5adb29a12, update58 926/1179; first state / bloon diff <= first position
  diff, from `compare.sh --one` per recording on the Mac). Groups by the first state line:
  - A. DONE 2026-12-18 (P-FALLTERRAIN, sim-fixes-done.md): not the Age; FallToGround's groundHeight is
    Map.GetTerrainHeight under the start + offset + 2 (58.2 @0x180fe2d00), the clone had 0. Was: Ace Exploding Pineapple bursts early in the game (4): lg_91 rt 265, lg_93 362, rt_0015 399, rt_0016 537 ("pierce
    game 40/52/32/40 clone [1.0]", then a clone-only proj). The game's pierce-1 pineapple (PineappleWeapon, lifespan 2.0,
    on_exhaust Explosion) is replaced by its Explosion while its last P field (falls 250 -> 0 by 2.0667 a frame) is still
    53.67 (lg_91) / 26.80 (rt_0015), i.e. 26 / 12 frames before its 2 s lifespan; no bloon near (rt_0015). XS stack
    (58.1 map, methods-58.1.jsonl): Projectile.Expire @0x180fb50c0 -> Projectile.Exhausted @0x180fb4ea0, called through a
    delegate from RootObject.ProcessRootObject @0x181285f30 <- Simulation.Simulate (rt_0015 also TimeManager.Update
    @0x180d231b0 below it). So a lifespan expiry, not a hit: something shortens the pineapple's lifespan / age (read
    Projectile.Process's lifespan check and who writes Projectile lifespan/age; the 4 have Ace x-2+-x / x-3-x / x-5-x).
  - B. DONE 2026-12-22 (58.1 behaviour, `data_as_58_1`). Absolute Zero pulse spends pierce on its first frame (4): rt_0004 rt 118 (MOAB health 183/182), lg_25 139, lg_87 428,
    lg_99 196: Ice x-5-x GlobalProjectile at the tower (y - 4.04) "game 999 clone [300, 996]" (the game's base 300 and pulse
    999 both exist; the clone's pulse hits 1-16 bloons, the game's 0-1). The 58-leads.md 6d family (pulse collision
    varies), not settled by the 58.2 ice set.
    2026-12-18 (45 min, not settled): rt_0004 (Ice 0-5-2 at (-8, 14)). The game's blast (2318, 300) and pulse (2330, 999)
    both appear at rt 117, neither spends pierce at 118, both spend 1 at 119; Moab 1751 (-14.6, 124.7) stays 183, Moabs 913
    (y 77.8) / 1203 (y -109) take no pulse hit. The clone's pulse at 118 passes its filters for exactly those three Moabs
    (DBGPULSE trace: no other bloon passes) and hits all three. The real 0-5-2 GlobalProjectile (decoded objects): radius
    9999999, canCollideWithBloons, filters FilterInvisible (inactive) + FilterOveridingMutatedTarget only (no FilterFrozen /
    damage-type filter at x-x-2), FreezeModel canFreezeMoabs false (collisionPass 1), DamageModel 1, immune Lead|White.
    FilterOveridingMutatedTarget.FilterBloon (58.2 @0x180f31300) is the clone's overriding_mutated exactly. So nothing in
    the model keeps it off Moabs: the next read is CollisionChecker's pass handling (collisionPass 0 / 1: does a projectile
    whose pass-1 behaviour (the freeze) can't apply to a Moab still count the pass-0 collision?) and why the game's pulse
    hits nothing at all at 118.
  - C. "pierce game 1 clone [2.0 x5]", no position diff (2): lg_58 rt 5590, rt_0039 782 (both Skywarden + Sniper).
  - D. one bloon's layer / child differs, cash +-1..7 (about 12): lg_01, lg_14, lg_15, lg_27, lg_35, lg_71, rt_0031,
    lg_02, lg_46, lg_68, lg_70 (Ceramic, cash -95), rt_0040 / rt_0048 / rt_0054 (a bloon only in one side).
  - E. bloon progress / position small offsets first (about 10): lg_06, lg_19, lg_23, lg_39 (rt 36), lg_47, lg_53, lg_87,
    lg_98, rt_0059, lg_26 / lg_41 (pierce 12 vs [1, 16, 6] / 2 vs 3), lg_73 (rt 7419), rt_0017 (Ace rt 1, above).

### GAPS_BOSS leads 2026-12-21
- **Copies' freeze charges** (lych_ice_005 rt 580): White 1364's parent 1221 (copied from 585 at 535 after a
  1-layer pop, freeze charge 2 of 3) loses the freeze to a 2-layer pop ("before -1"), the clone keeps it: it
  puts the hit's freeze on copies with full layers. But ~88% of such copies in the boss ice recordings do keep it
  (charge reset to 3), 12% don't. Read so far: AddMutator @0x1812eec30 passes the add to childrenCreatedOut,
  ResetMutatorChargeCountForId resets the first entry with the id only, CopyMutatorsFromBloon copies the entries
  as they are, RemovedMutator @0x1812f48c0 drops an entry by mutator reference (OnDestroy clears the list, so not
  pooling). Next: Mutable.RemoveMutator's match and whether two projectiles share a Freeze mutator object.
- phayze_corvus_l20 rt 2880: the Phayze's throw (ThrowBloonsAction, addCamo) comes in the boss's Process, before the Spirit's; the clone runs boss TimeTriggers after every tower, so the Spirit loses its now-Camo target a frame late. Needs the boss's Process at its place in the process list.
- vortex_sub_050: order of the 60-frame path-list flush against the boss's destroy. Parked.
- The Bloonscrapper 0-5-0 ScrapToCash entry above is FIXED by P-SCRAPDEGRADE; bloonscrapper.md's lych_scrapper_005 lead by P-HOVERMINRANGE.
- P-FREEZEKIDIMM replaces part of P-FREEZEIMMUNE's reading: the game's Mutate has no immunity check, the hit bloon's own test is the only one, so immune copies of a frozen bloon stay frozen.
- lych_dartling_500 rt 999 (one recording): the hit that takes the Lych to its skull drops LaserShock4 and puts it on again; its old tick, due that frame, still takes 20 (9332 -> 9312). The clone's new one starts its interval and doesn't.
- Next by first diff (b4 build, older than half of the batch): rosalia (bloonarius 721, blasta 980, vortex 2166, phayze 461), etienne (lych 1475, vortex 1628, phayze 1440, blasta 207), churchill_l20 (ChurchillBaseRotation while the boss isn't filed), wizard_005 (clone's graveyard pool larger than the game's: dreadbloon reaches 100 at rt 2677, the game at 2739), sky_050 / sky_500, blasta / phayze / bloonarius super_500.

### Parked 2026-12-21 (sim-heroes-maps)

- Silas's ice fragments: ported (P-ICEFRAGMENTS); open: who calls SilasIceFragments.SetStunned @0x1810c04a0.
- Not exported (see tools/assets/audit_behaviors.py): Sniper x-5-x / Paragon TargetSupplierSupport (global, filter base id,
  mutatorId EliteSupport / SniperParagonElite, supplier TargetEliteTargetting 0.75): DONE 2026-12-24, P-ELITESUPPORT. (Corvus's SpiritTowerSupport does nothing in the sim: only Initialise / UpdatedModel.)
- Necromancer zone: NecromancerZone.GetRange @0x18107bb20 follows range mutators, but md_apopalypse_cargo's Yellow popped at
  102.85 one frame after entering the buffed 104 isn't counted by the game (md_halfcash_cargo needs 104). Suspect:
  P-GRAVET5 "every degrade is heard" is about bloons already entered in the zone.
- hr_adora_cargo_l15 rt 1188 (bolt 1702 turns for Blue 2137): keeping the Ball of Light's line kills alive for every
  bolt's search that frame did not fix it and broke three Adora maps.
- Dark Dungeons light (adora_l20 rt 608): when a bolt kills its target in the same step it moves to y 88.685, clone 89.050.
- Polyphemus rt 10784: a Sub dart aimed slightly differently.
- Modes batch leftovers (2026-12-21):
  - engineer_005 x 5 (more_modes) rt 2634 / 2685: the second XXXL trap is one frame early in the clone (2510 + 124, game + 125).
    LimitProjectile.FilterEmission (58.2 @0x180fa15f0) counts live projectiles and CreateEmissionDelay (@0x180fa15b0) sets
    limitEmissionUntilTime = now + delayInFrames. Counting a trap that ages out this frame for one more frame was tried
    (P-LIMITAGEORDER, dropped): the recordings come out the same with it on or off, so trace the emit path first.
  - scrapper_050 x 5 (more_modes): the game auto-casts ScrapCash at 902 / 906 / 1260 and is paid the scrap; the clone never casts it
    in 3600 frames. Needs ModifyAbilityCooldownScale (entry above) plus ScrapToCash.Activate's payout (58.2 @0x18118b660: scrap x
    scrapToCashValue x cashMultiplier, scrap := 0, same as the round end's).
  - takeaim_030/040_census rt 1671: a bounced Sniper bullet ends at its dead target's position one frame older in the clone
    (RRBTD6_DBGINST). takeaim_030/040_super rt 307: a MOAB popped at the track's end leaks both Ceramics in 306, the game the
    second in 307 (RRBTD6_DBGLEAK). bucc_050_abr / _reverse: Takedown throws no hook in the clone at 2186 / 3533
    (RRBTD6_DBGTAKEDOWN). alch_050 rt 3194: a recast keeps the old activation's throw time one frame early.
  - (Done: the "a bloon listed twice in collision candidates" panic, P-CANDBYID in sim-fixes-done.)
- PathMovement planes hop one 1.2 catch-up step off their path when a buff goes on or off (True Sun God in hr_{benjamin,gwendolin,ezili}_l*_team),
  but doing it for every mutator broke etienne_l11..l19 (P-PLANEMUTATOR, dropped 2026-12-22). Find what clears the path supplier.
- (2026-12-22) super_500_mk* below: all 8 match with sim-modes' P-ROUNDBLOONFLUSH + P-TARGETREUSED (build 14cf91df1, tested
  together; not landed yet). super_400_mk* (4, more_mk) still differ first at rt 2194, position frames 122 -> 61.
- **super_500_mk* (mkt_magic, more_mk; 8 recordings) rt 2540, one volley (2026-12-21, PARKED):** the only difference is
  four True Golden Glaives thrown in the frame the recording's FIRST MOAB (14795) is made: from (-123.60314, -52.57628)
  the game aims at its centre (-176.26, -22.9: -60.5953 deg, then +-7.33), the clone at x -160.003, its front circle
  (CanHitMoab, + 16.257). A frame later the main beam matches with the clone's aim. The game's glaive attacks and both
  avatars have the MOAB as target at 2540, the main attack (0) only from 2541. Ruled out (decomp 58.2):
  SingleEmmisionTowardsTarget.GetDirection @0x180f3ea50 uses Target.Position (circle included); Bloon.SetPath
  @0x1812f4c10 -> SetRotation @0x1812f4e20 turns the shared offsets (AdditionalCollisions @0x1812eef40, on the
  BloonModel) at once. The centre is 63.9 from the tower (range 65), segment 22's point 67.27 (> 67). Open: whether the
  spawn frame files the bloon on another segment (plain target), or the first MOAB's offsets are still 0. Next: a
  recording with a second MOAB made in a frame a glaive is ready.
- OPEN (2026-12-22, with sim-types, P-STALECHARGE; their rule makes cmb0895 match) mkt_primary/ice_005_mk_off rt 2456, one bloon,
  one frame: copy 18765 loses its freeze to a 2-layer pop at 2411. Likely two chargedMutators entries for one id:
  CopyMutatorsFromBloon (58.2 @0x1812ef650) appends the parent's behind one left in the pooled object, the cascade's
  ResetMutatorChargeCountForId (@0x1812f49a0, third argument 1) resets only the first, DepleteMutatorsForNumLayers
  (@0x1812f0aa0) lowers all, last first. Not tested in the clone.
- OPEN (2026-12-22) more_combo5/cmb2894 rt 1209 (first difference with P-LTCELLFILE on, build 3022ffee4; 153 without it): the
  0-3-0 Dart Monkey's three darts (game 6530 / 6537 / 6544, clone uids 334-336, pierce 2, same place at 1208) each pop two
  Zebras or their Blacks in the game (6345 + 6356, 6198 + 6226 twice). The clone hits only the first of each pair, for 1 damage
  (DBGDMG), and has 0 pierce left at the hit; all four Zebras are still whole at 1209. Not traced: why the pop doesn't take, and
  the second pierce.
- OPEN (2026-12-22, sim-types has the rule, P-CASCADECHARGE) layer charges of a freeze on a hit's copies, read off the M lines
  of cmb0895, cmb2375, cmb2700, cmb3357, ice_004_t44 with a replay of chargedMutators: 871 of 915 pops predicted. A hit resets
  the hit bloon's entry (never a second one); a copy without the freeze gets it fresh (604 of 613), one that has it keeps its
  old timer (253 of 253); a copy without an entry isn't depleted (kept in 19 of 20 pops of 5 or 6 layers); an entry the copy
  took over is reset. All 44 misses are freezes the game loses and this keeps, never the reverse, so something else also takes
  them off: many are MOAB-class pops (cmb2375); the rest no cause found: cmb0895 Rainbow 4792 (1888, 6 layers, copied a frame
  before; its parent's earlier freeze had run out at 1857), 5771 (2057), White 7724 (2295), 14279 (3145); cmb2700 Whites 5837
  (885), 13230 (1875). A timer expiry that left its entry behind would explain 4792 but gets 12 of cmb2375 wrong, and
  RemoveExpiredMutators @0x181277070 calls Bloon.RemovedMutator (vslot 38), which drops it.
- OPEN (2026-12-22) types_t44/ice_004_t44 rt 3235 (first difference with P-FREEZECASCADE on): a copied freeze's layer
  charges. Black 3345 (freeze from 3100, 3 layers) loses 2 at 3145, copy 3653 is made with 1 of 3 left, then the hit's
  freeze cascades to it. At 3190 one blast takes 2 layers off both, both with their freeze still running (3345 has 45
  frames left, 3653 has 1): 3345 "add before 45 after 90" kept its freeze, 3653 "before -1 after 90" had lost it. So
  3653's charges weren't reset at 3145, though ResetMutatorChargeCountForId in Bloon.AddMutator's tail (58.2
  @0x1812eec30), called on the copy too, reads as left = total (3). sim-combo2's cmb2700 shows the opposite (White 1865,
  copied at 343 with 1 left, survives a 2-layer pop at 388). Not told apart yet; no rule written.

### MORE_COMBO4-7: rules left off and parked leads (2026-12-22)
Two rules are in the code but off (set the switch to 1 to try them).
- `RRBTD6_LTCELLIN` (cmb0615): replaced by P-LTCELLFILE (on; cmb0615 still matches), never turn it on.
- (P-SCRAPSTALE is on now, corrected; RRBTD6_NO_SCRAPSTALE.)
Two rules are in the code but off: each made one matching recording differ (set the switch to 1 to try them).
- `RRBTD6_LTCELLIN` (cmb0615): replaced by P-LTCELLFILE (on; cmb0615 still matches), never turn it on.
Parked after a look:
- P-POINTRAISE leaves out abilities' own attacks (cmb3379's Spike Storm on Ascent): why the game doesn't raise those isn't known.
- P-DEFERORDER is the Phoenix only: with Etienne's drones it was wrong (cmb3402 rt 1145, cmb3673 rt 1263).
- cmb2414: Skywarden projectile does 4 or 5 layers with a synced draw per hit; no simple threshold (5 at r .0068 .112
  .931 .800 .724 .571 .205 .456; 4 at .822 .708 .888 .489 .731 .347 .276 .448 .344 .265). See P-DMGROUND.
- cmb2919: Glue 0-2-4 SplatOnPop pierce not spent on some hits. cmb2707: Boomerang 5-0-0 glaives off at rt 3372.
- P-TONICLATE: why the Tonics cool down one frame longer isn't known.
- Map.CanPlace has an unported `prohibitTrackPlacement` rule (AreaModel +0x96).
- No cause found: cmb 2098 2626 2657 2010 2894 2543 2294 2252 2874 2761 2034 2209 2353 2395 2485 2952 2050 2133 2175
  2276 2319 2425 2431 2524 2590 2603 2608 2784 2796 2948 2949 2982 2988 2279 2298 2444 2644 2099 2388 2191 2171 2109
  2335 2439 2488 2438 2312 2418 2455 2492 2234 2101 2434 2121 2356 2134 2193 2514 2776 2777 2522 2349 2856.
- SOLVED by P-ABILPOINTMODES (2026-12-25), was parked 2026-12-22: update58/hr_ezili_cargo_l15 rt 1784 (2 position frames, nothing else): Ezili's Sacrificial Totem goes to
  (-42.20, -50.93), PathStandard's segment nearest the tower; the clone takes PathSpecial's nearer (-38.40, -33.20), a path
  opened at rt 30 by the first MOAB. So the ability attack's list is the one from before the path opened. Read: the list is
  sorted by distance (SetVisiblePathSegments @0x1810d8ca0, b__48_1), TargetSelectedPoint.Process (@0x18111c5b0) takes its first;
  Tower.UpdateThrowCache (@0x180d17790) refreshes GetBehaviorsInDependants<Attack>. Not the trucks' area (attack through
  walls, both points cross it). Next: whether GetBehaviorsInDependants reaches an Ability's ActivateAttack attacks
  (ActivateAttack.Attatched @0x181129d20 raises their PauseCount).
- NOT A BUG hero_maps/map_cargo_silas_l10_r40 rt 449, map_frozenover_silas_l10_r40 rt 461: 58.1's FilterWithTags.CantTargetMoab
  (Ice Wall), on the 58.2 re-record list.
- Thunder Charge auto-cast one frame late in the game (2026-12-22): more_modes/sky_050_abr rt 594 (siblings 593), _tsky/sky_050_t42 second cast rt 2461 is matched by the clone but its bloons differ. Ability.IsReady / CanUseAbility / Process read, no cause found.
### DRUID PARAGON vs BAD: what is left (pending/bad/druid_paragon_bad, 2026-12-22)
### DRUID PARAGON vs BAD (pending/bad/druid_paragon_bad)

- DONE P-ZONECASH (rt 262, vines 300 against 275): each vine zone's DamageOverTimeCustomModel has three
  DamageModifierForCashAmountModels (x1.25 / 1.5 / 2 from $1M / 2.5M / 5M), then its tag multiplier and addition
  (DamageOverTimeCustom.DealDamage 58.2 @0x1813235a0): 15 x 2 + 150, 10 x 2 + 100.
- DONE P-EJECTTOWER (rt 428, a Tree's first shot): Weapon.GetEjectPosition (@0x180f40cb0) turns the eject by the attack
  entity's DisplayNode, or without a DisplayBehavior by the tower's Rotation; the Tree's is 0 (rotateTower off).

### PARAGON DEGREE: what `Game::paragon_tier` leaves out (2026-12-22, decompile read, not built)
Every Paragon over degree 1. PowerDegreeMutator.MutateTower (58.2 @0x18157f700), its values from ParagonTower.
GetDegreeMutator (@0x181080c30). pct = degree damage percent x 0.01, flat = the damage increase:
- `flat` is truncated ((float)(int)), the clone keeps 0.1 per degree (degree 100: 10, not 10.9).
- Boss bonus: (degree / bonusBossDamagePerDegrees, 20) x bonusBossDamagePercent (0.25), integer division. A projectile
  with a DamageModel over 0 has its first "Boss" tag modifier's damageMultiplier set to 1 + bonus, or gets a new one
  ("BonusBossDamage"); at any degree it also gets ("FinalEliteBossDamageBonus") tag "Elite" x 2. The clone has neither.
- damageAddative + damageAddative x pct on DamageModifierForTag / ForBloonState / ForModifiers / ForBloonType models;
  DamageModifierWrath's rbeThreshold less (int)(it x pct).
- AddBehaviorToBloon's and DamageOverTimeZone's DamageOverTimeModel: damage + damage x pct + flat, their tag modifiers'
  damageAddative as above, a new Boss (with a bonus) and Elite modifier each.
- It takes every ProjectileModel of the tower; `paragon_tier` only an attack weapon's own, its on_contact / on_exhaust /
  along ones and Carpet Bomb's, Spikeageddon's and Phoenix Rebirth's. Not ability attacks (`Ability.activate`), alternates,
  emission line ends, zombies, on_interval, Final Strike, Submerge, zones. Open: whether created towers (trees, planes,
  the Dark Phoenix) take it from the model or as the parent's mutator (never both).

- bfp_pro_top rt 3352 (one Banana Peel pierce, state only): ClearHitBloonsWhenNoLongerColliding (58.2 @0x180fc1d90; its lastClear is
  never written, so the interval gates nothing) keeps Green 9774 on the hit list at 10.11 / 10.80 of 11; the clone's `forget_untouched`
  asks at `cell_pos`, a frame older, 11.006 away. P-FORGETPREV (on since 2026-12-24, proven) asks at `prev`.
- pro_lakepro_path0 rt 2850: the 2-0-3 Heli's place is a last-bit off for 990 frames (88.90442 / 88.90441), bloons and weapons match.
- dand_l20_a0_early rt 403 (PARKED 2026-12-22, one recording, forced casts only): Transform at 393, every ability forced at 400.
  Ability.Activate(true) still asks CanUseAbility (58.2 @0x1811248c0), so of LeapingSmash and Warcry only the first goes off:
  the game's is Warcry, the clone's LeapingSmash (the tier's model order). The morphed tower's behaviour order after
  UpdatedModel is not known; the other DanD recordings only morph with the forcing itself.
### LEAD Moving platforms (Sanctuary), combo sets, 2026-12-22
- more_combo5/cmb2982 rt 1: an Alchemist x-x-4 on PlatformLH2. TargetTrackOrDefaultAcidPool.GetTargets calls GeneratePoints
  whenever useOnTheMoveTargetting is on (@0x181136290, Attack +0xa4), as the Spike's supplier already does in
  `track_supply_touch`. The game shuffles its 20 points twice before the first frame (Close order from the UNMOVED spot),
  throws at the second of the second list ([-106.66, 47.97]), and shuffles 24 points at rt 59 and again at 60 as the
  platform stops. The clone's `acid_pts` shuffles once.
  (2026-12-26, rt 6, parked after 40 min: the shuffles match since P-ACIDMOVED. The first throw (-106.66, 47.97) is at place 1 of the second list, from the Close
  order of the UNMOVED spot (-112, 82); ours takes place 0 from the moved one. But the throws of 97, 193, .. take places 1, 2, 3 .. of the last list (13 at 1345,
  15 at 1537 with one between), so the index is 1 after the first throw, not 2, and MoveNext (58.2 @0x181136290) adds one per enumeration. Not explained, no rule.)
  (2026-12-27, six real variants of the scene, `v2982_*`: the lone Alchemist 0-0-4 differs too. With the Alchemist 3-0-0 of (15, 96) there the first throw is place 1 of the second list (unmoved Close order) in both games
  that have other draws; without it place 7 of that list. No other start order, nor the second shuffle going on from the first, gives one place for all three.)
- more_combo6/cmb3374 rt 7: a Bloonscrapper 0-0-3 on the same platform starts its Suction from where it stood when the attack
  began ((-112.33, 83.66), rotation -3.5); the game's from where it is at the emission ((-114.23, 84.66), 6.5).
- cmb3982 (parked 2026-12-23): a Spike Factory on PlatformLH1's neighbour (platform 0, the one with keys at 2.0167 and 4.0167) rides
  1 ulp off from rt 3, 7.6e-6 by rt 3106. Tower.RotateAroundPivot / Vector2.RotateAroundPoint (58.2 @0x1812857c0) are as in the clone; what
  is left is AnimationCurve.Evaluate's rounding (P-CURVEEVAL). Tried on the tower's first 58 frames: our segment cache 3 right, Hermite basis 13,
  normalised u = t / dx Horner 15-21, u*u*u*A + u*u*B + u*m0 + p0 with A = 2p0 + m0 - 2p1 + m1, B = -3p0 - 2m0 + 3p1 - m1: 32. None is exact.
### DRUID 0-5-0, one Red gone a frame early (more_mk/druid_050_mkhalf0, more_modes/druid_050_halfcash, rt 237; parked 2026-12-22)
- Both differ in one frame only: the clone has one Red more (at 167.24) and one pop's cash less at rt 237, level again at 238.
- mkhalf0: Blacks 818, 827, 836, 845 each leave the same Red child in step 236 (Close 235, Far / Medium never ticked). 836's, Red 1766,
  is the one gone at 237. It holds the object of Black 806, popped earlier in that step (`PT 1202 806` becomes `PT 1202 1766`, valid 0).
- Not the cause: the Collidable shot 1202 hits it, but as it hits 818 / 827 / 836 / 845, which stay (`HB ... Red False`).
- Unread: what still acts on 806's object after its pop (the recording shows no X or HB line that ends 1766).
- 2026-12-26: not the shot (halfcash rt 236: H 2143 2711 leaves pierce 9999998 and the Red at 1; letting the shot pop it makes a second thorn burst, 61 frames
  differ), not JungleVineEffect (58.2 Collide @0x180fe8250, Process @0x180fe8fc0: displays and the limiter only). Next guess, unread: the dead bloon's own
  SpiritOfTheForest DamageOverTimes (BD 1735, lastTick 234), still in the process list, tick on the new bloon in its object.
### PARAGON DEGREE: P-PARADEGREE (game/paragon_degree.rs, RRBTD6_NO_PARADEGREE)
PowerDegreeMutator.Mutate (58.2 @0x181582900) runs MutateTower (@0x18157f700) once on the Paragon's TowerModel, each TowerModel in
it (planes, trees, sentries, Phoenixes) and each in those: created towers take it from the model, never as a mutator (UpdateDegree
@0x181087860 uses Tower.AddParagonMutator, not the IncludeSubTowers one). Every projectile, dot, damage zone and modifier addend
changes; the flat damage is cut to a whole number (nothing below degree 11); bosses x (1 + 0.25 per 20 degrees), elites x 2 at any
degree. No recording has a Paragon over degree 1 that tells: the update58 *_inv* / *_totem* / *_hi* ones run the same with the
switch on and off, so this rests on the decompile and a unit test. Not done: SniperParagonAbilityWeaponBehaviorModel (Single Out isn't built): damageIncreasePerSecondPercentage p += 9 x
p x damage %, damageIncreasePerFrame = (int)(baseShootingDamage x p / 60).

## Paragon recordings made before 2026-12-22 all have degree 1

- `update58/*_paragon_inv1..6_r40` and `*_paragon_auto_hi_r40`: SimRecorder's paragon_investment ran
  ParagonTower.UpdateDegree (58.2 @0x181087860) with the old degree (+0xe4) and displayDegree (+0xe8) still set,
  so the Paragon stayed at degree 1 and only its sub-towers were made again at frame 90. Their differences there
  are the recorder's, not the clone's. SimRecorder now unsets both and writes `# degree <tower> <n>`; to be
  re-recorded (rerecord_58_2.txt). P-PARADEGREE itself is decompile only until then.
- Etienne drone idle start, _etchk_rec/cmb3272_alch_boomerang_farm_bucc_etienne rt 160 (recorder, 2026-12-22): drone 365
  (level 11, at its spawn spot since rt 1, Strong, no target) sets off with game velocity (-3.085, -3.743), clone (-1.814,
  -4.484); draws agree (IdleMove's six NextDouble + Next(min, max) at rt 160). Ruled out: none of the three IdleMove spots
  (parent (24, 78), radius 7, range 60 or 66) lies on the game's heading (-129.5 deg); repulsion (both neighbours 10.35
  away, k 9.82 x dt) moves it under 1 deg. So the game's destination is not an idle spot: check whether its drone has a
  pursuit target or another custom move at rt 160.

- Etienne Last drone and a pop's new child, _etchk_rec/cmb3322_dart_sniper_etienne rt 2 (recorder, 2026-12-22): Purple 413
  pops to Yellow 413 + new Yellow 524 (32.28, behind); the game's third drone (Last, level 18) heads for 413 + its offset
  (0, -15) (velocity direction exact), the clone's for 524. Ruled out: HYPOTHESIS P-CHILDNOSEG (a pop's new object on no path
  segment until its first move, so the drones' segment search skips it): cmb3322 still differs, and 7 newly differ
  (_etchk_rec cmb1786, cmb2431; etienne_l20_r80; hero_levels etienne_l12..l15_r60). Reverted. Next: which list the Last
  drone's GetGlobalBest / brackets read for a bloon made in this frame's collision pass (Path.bloonsList order or timing).

- Etienne drones set off 3 frames late, _etchk_rec/cmb1598_super_desperado_glue_dartling_etienne rt 118 (recorder,
  2026-12-22): Etienne level 12 at (-60, 18), three drones resting at their spawn spots. The clone's drones start pursuing Blue
  674 at rt 118 (FilterParentTowerRange: its segment 20, prev_dist 140.26, in range + 2); the game's start at rt 121, with the
  Blue on that same segment 20 the whole time (dist 140.99 -> 143.18). So segment visibility doesn't explain the delay. Next:
  when the parent's Attack refreshes the visible-target list FilterParentTowerRange reads (its own Process cadence, a
  cached list, or the parent attack's target search waiting on its weapon), against DroneIdle.Process @0x180d1dfd0.

## PARKED (2026-12-22): two Spirits of the Forest, a copy's vines tick at once (gaps_abil/druid_050_a0_twin, a1_twin rt 143)

- Game (BD / BM lines): MOAB 553 in both druids' zones, its three vine DamageOverTimes last ticked at 123, pops at 142; Ceramic
  copies 833 and 845 have lastTick -999999999 on all three at 143 (Far, Medium, Close) and tick all of them that frame. The clone's
  copies keep 123 on the first (PostDegrade), so Medium and Close tick first.
- With one druid the child's first DamageOverTime does keep the parent's last one's tick, through later zone entries too
  (druid_050, _abr, _reverse: every pattern looked at).
- Established: `mutator_slot` insertion reproduces the lists exactly (parent MFCMCF -> copies FMFMFCMCFCCM -> their copies
  MMCCCMCFMFFF); Mutable.ApplyMutation (58.2 @0x1812758b0) counts a mutator's limiters from the list's front or back by a flag, the
  behaviours' order here is the front's; the copy's first Far never changes hands when the zones are entered, its first Close does.
- DamageOverTime.UpdatedModel (@0x181324460) sets lastTick -999999999 under triggerImmediate, but only for a model that isn't equal
  (DamageOverTimeModel.IsEqualAfterReferenceCheck @0x1814c1020, by value): two equal druids' models should be. Tried and removed:
  a reset when the first mutator of the id changes owner (no effect on either recording).
- Next: why F's behaviour is new or updated there: BehaviorMutator.MutateFromCache (@0x1812703c0) clones the model it is given.
- CAUSE FOUND 2026-12-26 (proof-hunt), not written yet. Recorded again with TZ lines: the two Druids' zones share one DamageOverTimeModel each (`TZ 393 5 4;5;6`, `TZ 473 5
  11;5;6`), and DamageOverTimeZone/Mutator.Mutate (58.2 @0x18104e170) writes the entering zone's tower id into it (+0x30): 393 at 62, 473 at 93 (Far, Close), Medium 473 at 143, then back.
  The equality (@0x1814c1020) compares that field, so a copy whose model is made while the other Druid's id stands there has another model than its parent's behaviours: UpdatedModel
  resets lastTick on all three. One Druid never differs. The writes are few (only a model input not seen before runs Mutate, MutateFromCache),
  so the rule needs the bloon models' cache by mutator list: which id each made model holds. Nothing in our code keeps that yet.
- Switches tried one at a time, 2026-12-26: combo5_water (rt 739) stays the same with all of them (game.rs' 2,511, then the other files' 810; harness names like REC_LIST left out);
  druid_050_a0_twin and druid_050_mkhalf0 with the other files' 810 (game.rs' 2,511 not tried on these two).

- PARKED gaps_stack/wizardmonkey_drumsbrew rt 3344 (2026-12-22, 21 frames): the 3-0-2's bolt 13693 looks at 3339 and 3344 without a target. At 3344 the clone gives it the new MoabFortified 13746 (its front circle 94.653 from the bolt, limit 80 + 14.7), the game nothing. Already checked: the look's cadence (hits at 3332 and 3333 match), the round time, CanHitMoab's test (58.2 @0x181319ff0), the segment's reach, other MOABs' shared rotation (all in range too). Not checked: the range GetNewTarget passes (its arguments are lost in the decompile), and the SetRotation order in the frame (a rotation under 0 degrees by 1 would be enough).
## Rosalia and Adora vs bosses, one each (2026-12-22)

- gaps_boss/blastapopoulos_rosalia_l20 rt 1600: Flight Boost ends in the tick it is used again. Both step unboosted that frame
  (|dv| 6.55), but the game heads along (0.526, 0.850), the clone along (0.869, 0.495) (Black 11140, dest (-26.6, -18.9)). Her other
  eight recordings fly exactly (compare the RM lines with `DBGROSA=1`; the harness doesn't compare RM). First seen at the laser of 1621.
- gaps_boss/lych_adora_l20 rt 2075, 2117, 2159 (Lych on path segment 40, range 118): the game aims at the Lych's centre (a plain
  target), the clone at its front circle, so the clone's segment test says no there though no blocker is near. Before (segment 39) both
  take the centre.

- gaps_boss/lych_dand_l20 rt 3013 (parked 2026-12-22): DanD's MoabSmack (attack 1, first throw since the Transform at 2994) goes for
  UndeadMoab 4696 at 3013, the clone's a frame later. 4696 crosses into path segment 43 (dist 301.09) at 3012, so the game has it
  in range at the next filing; the clone's prev_dist / segment lag for boss-made bloons is the suspect. Not traced.
- OPEN (2026-12-22) mk_hero/psi_l20_mk rt 401 is 58.1's Psionic Scream (listed in rerecord_58_2.txt), no clone bug.
- PARKED (2026-12-22) update58/hr_rosalia_l15_team rt 1610: Rosalia's flying Kinetic Charge after its Target dies; P-KCGONEAT (its last
  layer's place) was tried and doesn't fit.
- Dreadbloon rock before the round's bloon, gaps_boss/dreadbloon_ninja_005 rt 1295 (bosses, 2026-12-22): the rock (1307) and
  round 41's Black (1315) come the same frame, rock first; in x_boss_dreadbloon rt 719 the Black comes first, as the clone
  has it always. Spawner.Process (58.2 @0x1812b3e60) walks `roundData`, a dictionary by round, and AddEmissions appends in one
  round's list, so two different keys are needed: rocks use GetCurrentRound (map.spawner+0xf8), the round spawnedRound (+0x58),
  and a removed entry's slot is reused. In ninja_005 the rocks start (573) before round 41 (1255), in x_boss after it (287 / 68).
  Not read: the predicate on emissionsRemoveList (static lambda, call @FUN_181c2e950) that keeps a round's entry, and when
  +0xf8 changes. One recording only.
- **Late bloon types (2026-12-22, sim-types), parked:**
  - silas_l10_t93 / l20_t93 rt 838: Rime's Explosion (immune 5: Lead + White) damages a DdtCamo (properties 3: Lead + Black)
    that has RemoveBloonProperty (bits 4) and Rime; ours refuses it for the Lead bit. Leads with the same mutators stay
    immune (0 of 5), DDTs don't (37 of 42). RemoveBloonPropertyMutator.Mutate @0x181360190 only clears its own bits. Next: what
    else clears a DDT's Lead bit.
  - churchill_l20_t93 rt 772: his Explosion does 75 to a DdtCamo, ours 71; his machine gun 24, not 20. As if the +4 for
    Lead counted on a DDT (tags Ddt, Moabs, Camo). Level 10, without that bonus, matches.
  - sky_050_t60 rt 680: a rod's ThunderLightning hits 1 bloon (pierce 49 left), ours 2.
  - pat_l20_t62 rt 408.
- **Silas, left after the 2026-12-22 batch** (sim-knowledge). Frozen Cascade one frame late in the game (SOLVED 2026-12-23, P-BOOSTROUND): types_t17/silas_l20_t17 (second
  use at rt 3592, 3591 in the other types_* ones) and update58/hr_silas_l10_team (1188, not 1187); held clock frames don't explain it
  (t20 has four between the uses and isn't late). Old recordings, not clone faults: lives/silas_l20_r80 is 58.1 (silas/silas_l20_r80,
  the same setup on 58.2, matches: its Ice Wall touches the ZOMG at rt 617); hero_maps cargo / frozenover and update58/hr_silas_* have
  the same shape or an older build's code addresses. update58/ice_150 (rt 944) and ice_051 (rt 1515) likewise look like 58.0 ones.

### lg_* / rt_* left (sim-random, 2026-12-22)

First differences at build 617dee1df. Rules in sim-fixes-done.md, "The lg_* and rt_* recordings".

- **rt_0010 rt 2** (DONE, matches: P-ROSALIAMOVE): an Ace-020 with Rosalia near flies at 1.2 x speed from rt 2 (take-off step -111.9927, clone -111.99391). The
  buff's source isn't found.
- **rt_0048 rt 90, lg_47 rt 401** (towers): Desperado-013. rt_0048: the burst's first shot at 90 kills Pink 1299 (W last 50, rate 46), the
  clone's doesn't. lg_47: the clone fires a burst at 401, the game at 407. lg_47 and lg_70 also need claude/sim-types' P-VAGRANTOWN and
  P-MTPOWNID, whose branch conflicts with this one in game.rs.
- **rt_0013 rt 80, lg_90 rt 330** (DONE, both match: P-BIRDGONETOWER, P-SNATCHROUTE, P-GRABHOLD, P-SEEKGRIDZ): the Gyrfalcon leaves for another target than the clone's.
- **rt_0007 rt 335**: an Apache missile keeps Zebra 1237, held by a Gyrfalcon; the clone's 5-frame look takes Black 1339.
- **rt_0006 rt 152** (DONE, matches: P-ONLYCAMO, P-BASETURN, P-MARKORDER): the clone makes one Black Resistance draw (IgnoreDmgImmunity.PreCollision 58.2 @0x181353600) that the
  game doesn't: AdmiralBrickell's projectile 727 beside LeadRegrowFortifiedCamo 925. Next: where PreCollision sits in
  Projectile.CollideBloon (@0x180fb0f30) against the filters.
- **lg_23 rt 595**: a projectile at Skywarden-250 (-124, -74) that the game doesn't have.
- **rt_0017, rt_0044, rt_0003 rt 1**: rt_0017's Ace darts start one ulp off (67.99981), and one projectile has pierce 3, not 1.
- **lg_81 rt 894**: an ability's support zone reaches older towers a frame late in the game; the decompile says at once (P-NEWAFTERZONE).
- **Off until a decompile settles them** (`RRBTD6_<NAME>=1`): MTPPRESPAWN (lg_70, lg_98 rt 994), MORPHROUNDTIME / RANGEROUNDTIME (lg_61 rt 1991),
- **Off until a decompile settles them** (`RRBTD6_<NAME>=1`): IDLESEGZ (rt_0018 rt 6), MTPPRESPAWN (lg_70, lg_98 rt 994), (MORPHROUNDTIME / RANGEROUNDTIME, lg_61 rt 1991: settled and on since 2026-12-23),
- **Off until a decompile settles them** (`RRBTD6_<NAME>=1`): IDLESEGZ (rt_0018 rt 6), MTPPRESPAWN (lg_70, lg_98 rt 994),
  (PHXZONEPOS: on since 2026-12-23). Each fits its recordings; what is missing is the code that sets the order or the clock.
  Each fits its recordings; what is missing is the code that sets the order or the clock.
- **lg_31 rt 1015** (Desperado-052): of two marked bloons its second shot takes 8923 (dist 607), the clone's 8481 (475).
### Parked 2026-12-22 (sim-knowledge)

- **P-ONLYMOABCAST** (on since 2026-12-23, not proven wide; read in QuickTargetCheck 58.2 @0x18131b7a0): a no-MOAB ability attack has no
  target while the path had only MOABs at the frame's start. Gains nothing yet; written for druid_050_t60 rt 767, druid_250_t60 rt 738.
- **P-LTMOABCIRCLE**: now P-LTOFFCIRCLE (sim-combo2, on by default; cmb1252 rt 1111). Its old switch is gone.
- **cmb0721**: next first difference rt 1852, a projectile 1.04 apart (P-WRATHSPAWN fixed rt 1538).
- **P-LTMOABCIRCLE** (on since 2026-12-23, not proven wide; was off, `RRBTD6_LTMOABCIRCLE=1`): a lightning bounce reaches a carried MOAB only through its circles. Never
  replayed; may not explain its lead (druid_500_t62 rt 2237), DBGLTC prints the circles.
- cmb0721: matches since P-SPLITMROT.
- **Full games (fullgame_hard), leads left 2026-12-22** (sim-fullgame):
  - geared 96804: P-LINEFILL is written and OFF (RRBTD6_LINEFILL=1), compiled, never replayed: the Ray of Doom's line should read the
    grid filled after the collision pass (CB list at rt 96803 holds the pass's fourteen new Blues, the clone finds twelve).
  - Dead or reused targets of seeking shots (claude/reaim-rule's area): quad 84531, adorastemple 93569, midnightmansion 48496
    (PT goes 0, then 584293 at 48495), spapits 45951 (PT -1 from 45950: the game flies straight on, the clone turns).
  - glacialtrail 56418: Pop and Awe's projectile comes one frame early in the clone, the only use of nine that is late in the game
    (60 x 60 frames after the last one in every other gap).
  - Not looked into yet: mushroomgrotto 104733, protecttheyacht 128200, shipcapture 85655, underground 69025, skulltweak 82162,
    sunsetgulch 95564, middleoftheroad 121971 (one ulp).
  - fullgame_chimps, fullgame_abr and full140 have not been run by this session.
### The real game doesn't always repeat a seeded run (recorder, 2026-12-22)
cmb2425_farm_dart_tack_engineer_sub_etienne recorded three times with seed 777127 (Dec 15, a detailed run, a plain
re-record; pending/more_combo4, pending/detail, pending/_rerun_check): bloon positions agree up to frame 1722 (ids
already differ at 1675, the order of two Moabs at 1015); from 1723 the detailed run, from 1815 the plain one, differ.
At frame 1662 the same +10.7 cash lands with different float rounding (the plain run's is 1e-6 off), so the game adds
cash in another order or in other pieces. The clone's first difference moves with it (1931 on Dec 15, 1776 on the
detailed run). Consequence: a detailed re-record's window comes from the old first difference but has to be checked
against the new run's own one; unknown which towers make a run unrepeatable (a farm is the first suspect).

## Parked by sim-heroes-maps, 2026-12-23

- **x_hero_corvus rt 318, 412** (Corvus 20 beside a 5-0-0 Super Monkey): the Spirit's MainProjectile is destroyed and made again a frame later, and the
  clone keeps it. At 318 Corvus gets his first mana (0 -> 66, also the frame round 59 ends), at 412 Spirit Walk (396) has just ended. P-SPIRITREBODY /
  P-SPIRITOWNZONE don't fire: the Spirit is 56.6 and 54.8 from the Super Monkey, inside its 70, so his buffs never change (pierce 9 before and after).
  In update58/hr_corvus_l15_team2 the first mana inside the zone costs him nothing. CorvusManager.UpdateAttunmentRates @0x1812de0d0 only writes the damage.
- **mk_hero/psi_l20_mk rt 400**: with all Monkey Knowledge on, the Psionic Scream (pierce 2000) never touches the ZOMG the Psychic Blast hit in the same
  frame; without knowledge (psi_l20_r80 rt 400) it hits it on each of its three frames. The model's filters are the same (FilterWithTags Moabs, Golden, Bad,
  Boss, Frontier, inclusive); only two DamageModifierForTag (Fortified, Ceramic) are added. No other recording has it on a MOAB-class bloon with knowledge.
- Dark Path, shots in the lower left corner (more_combo4/cmb2109, more_combo2/cmb1114): explained 2026-12-23, P-WRAPBLOCKER.
  Left over from the same check of the .map dumps: Midnight Mansion's game list has 17 blocker circles of areas our map data marks
  disabled (Blocker-MagicFireLeft and its twin; dump: isDisabled True, isActive True) at the start. Not looked into.
### P-NECROBOSSPATH: a Necromancer's undead pass over MuddyPuddles' PathBoss (sim-combo2, 2026-12-22, parked)
more_combo7/cmb3978 rt 3074 (Wizard-005 at -72 -106, no bloon ahead of any in-range segment): the undead rise on Path1, Path2,
Path1, Path2 at 2983 / 3028 / 3073 / 3118, so pathsInRange has two paths. The clone counts three: PathBoss is active, shown and has
Path2's very points (also in 22 other maps). No answer in GeneratePoints (58.2 @0x1810fcb20, List.Contains; Path has no Equals of its
own), GetTargets (@0x1810fd170) or PathManager.GetPathSegmentsInRange (@0x1812ab0a0: skips byte +0x21 without +0x20). The Prince's
weapon doesn't fire in between. Unknown: PathBoss's flags at run time. No rule made.
### P-SNATCHGRAVE: a bloon snatched from outside the graveyard's range (sim-combo2, 2026-12-24, parked)
more_combo*/cmb1623 (Wizard-205 placed first, Beast Handler-205), rt 282: the Necromancer's rate goes to 63 frames (pool >= 300) in the
frame the Gyrfalcon takes Ceramic 502 (94.3 along, 105 from the Wizard, range 80) to 56 from it and pops it to a Yellow; the clone
counts only Ceramic 427 (95) and has 298. 502's ~62 layers would also give the next step (400 at rt 374, the clone at 420). But
GyrfalconPattern.SnatchBloon (58.2 @0x1810f87c0) sets the path, the mutator, the air unit and deals the damage in one call, after the
Wizard's turn, so no BloonEnter should have subscribed it. Unknown: when Zoned<Bloon>.Process runs. First shot that differs: rt 341
(damage 3 a step late). No rule made.
### P-NECROT5GONE: a Prince of Darkness stops being the graveyard manager's tier 5 (sim-combo2, 2026-12-23, parked)
more_combo5/cmb2590 rt 2242 (Wizard-005, Super-010, Mermonkey-300): from rt 2233 on every pop within the Wizard's 80 makes a draw
"R m 0 0"; up to 2021 none does, nor in the other Prince recordings. It is NecromancerZone.OnBloonDegrade's (58.2 @0x18107beb0)
Next(count - 1) over the other Necromancers, which one Wizard only reaches with SimNecromancerGraveyardManager.towerNecroTier5
(+0x68) null (pool ~1400 of 3000, so not an overflow). Only OnTowerUpgraded (@0x18126a410, sets it again) and OnPostTowerDestroyed
(@0x18126a280) clear it, or a manager made anew. Nothing in the recording happens to the Wizard between 2021 and 2233. No rule made.
- **more_mk/ice_004_mkhalf0-2** rt 1601: one Blue thaws a freeze early in the clone. Blues 10586 / 10608 / 10642 / 10676 are copies made at
  rt 1511 (M copy from 7210 / 7219 / 7228 / 7237, all with the same history). The pop at 1556 ends the freeze of 10586, 10608 and 10676 in the
  game ("before -1 after 90") and not 10642's ("before 1 after 45"); the clone's 4350 / 4354 / 4358 / 4362 have 3 / 1 / 3 / 1 charge
  layers, so its 4350 (= 10586) keeps it. So 10586's reused object has a leftover chargedMutators entry (P-STALECHARGE) in the game that the
  clone's hasn't: look at which pool object it gets, and at the leftovers (DBGCHARGE=1). Same cluster: ice_025_t46, ice_025_t62, ice_205_t60.
- **cmb1671** (from sim-combo2; Druid-520 + Beast Handler-004): the clone's Ball Lightning bolts PurpleRegrowCamo 1598 in the step the Gyrfalcon
  grabs it (F 1882 -> 1883, popped to Green), the game's one step later (R d after F 1883, bolt from (-17.75, 0.25)). Not range: 47.6 from the
  ball before the grab, 43.5 after, reach 51. So the ball looks before the pop (Purple still immune), or the bloon isn't off the track for
  that look yet. Needs a second recording of a grab beside a ball.
  (2026-12-25: still so with P-INTVHELDPREV, whose spot is the bird's in the step of the snatch: 48.4 from the ball, reach 50. SnatchBloon @0x1810f87c0 bites at once,
  so by the bird's turn it is Green and off the track; off/on of the INTV*, SNATCHPLACED, SNATCHPOS, CARRYLAG, BIRDTURN switches changes nothing.)
- **cmb3818** (from sim-combo2; Druid-400): the clone misses a bolt at carried Red 9002 after F 1785. Replay with P-INTVWINDPREV on data 115 first.
- **Dark Path, shots in the lower left corner (2026-12-22, more_combo4/cmb2109 rt 584, parked):** the game destroys Sniper Shrapnel on the first
  frame after its position is in blocker-grid column 2 (x < -172), rows 28 and 29; none lives past it in the 6 sets checked. The clone
  does so in row 28 (CliffNonPlace's r 2.0 circle at -175.168, 115.312), but its map data has no circle in cell (2, 29). On other maps
  Shrapnel flies on to x -235, so it isn't a map bound. Next: a dump of the game's blocker buckets on this map.
### A re-record isn't the same game: the recorder's start phase (recorder, 2026-12-22, SOLVED cause)
The real game is deterministic; the recorder starts it at a varying simulation frame. FactoryFactory.Flush runs at
Simulation.time.elapsed = 59 (mod 60), and the first recorded frame (the F line's absolute frame) lands anywhere from 4
to 15 depending on how long the start took. Test (pending/_repeat, tools/rec/rec_pair.py): pairs with the same first
absolute frame are identical to the end (etienne_l20_r80 fresh 14/14, sniper_paragon_r40 batch 5/5); pairs that differ
part (sniper fresh 15/14 at frame 654, fresh vs batch 15/5 at 227; etienne batch 4/5 at 1496; cmb2425 6/14, 4/5, 6/4
at 1723, ids from about 1010); batch vs fresh launch makes no difference by itself. Each recording is consistent with
itself (the replay sets sim_elapsed from its first F, game.rs "The game's frame count when the recording starts"), so
matching is unaffected; but a re-record or a detailed run of an old recording plays another game unless it starts at
the same phase. Fix: SimRecorder start_phase (hold the round start until the phase matches).

## Sub 4-0-0 behind Enchanted Glade's wall: whose rotation turns the MOAB's circles (more_combo7/cmb3502 rt 1119, open, 2026-12-23)

Past bearing -79.5 the segment has no line of sight, so MoabFortified 1131 is taken by a circle. The game keeps 1131 (AT lines); the clone
finds no clear circle and takes 1146, plain. Solving the Sub's rotation (its eject offset from the plain throws): the game aims at 1131 +
(-11 @ -165.5) or (6.3 @ 40.5), the same offset for the burst's four frames, and again for 1164 at rt 1164 (-165.8 / 40.0). The newest MOAB
moving (2060, 101 degrees) gives neither. -165.5 is 1131's own heading (-165.7); 40 is that of the MOAB 30 along the track (2034, then 2069),
with two newer ones behind it still at 8 to 20. Not decided which.
### Types, parked (2026-12-23)
- _corvus_hero/cmb2988 rt 2022: the bird (older) snatches Blue 3656 in the frame it would leak: in the game the bird's Process comes
  first, so the Blue is hit, held and never leaks; the clone moves and leaks every bloon before the birds. Needs the leak of a bloon
  newer than a bird put off until the birds have run.
- gaps_abil/ace_050_a0_rstart rt 2626 (and 2 of 3 other frames): when Ace x-5-x's ring and its pineapple come out in one frame, the
  game's projectile list has the ring first, the clone's the pineapple; at 606 the clone is right. Only the list order differs.
  2026-12-26 (sim-modes): P-OVERTIMETURN2 is written for this very frame but changes nothing here (off or on: first difference 2641, still pineapple 325 before the ring's 326 to 333 in our list);
  nor do RRBTD6_NO_RELEASEORDER, _OVERTIMEPLACE, _OVERTIMECHAIN. The ring is attack 0, the volley attack 1 (wi 1). Next: trace whether `ot_late` gets it at 2626.
- more_combo0/cmb0073 rt 2516: Sentry 3265 (88.44, -33.62), the only one near Silas (25.9 away), takes Lead 3710 down two layers; the clone's
  nail is Lead-immune. The Lead stands 24 from Silas (his slow aura reaches 30) and has no BM line. Every later Lead popped by a
  Sentry's nail there is this Sentry's too. What gives the nail its damage is not known (no knowledge, no round buff).
- more_combo/cmb1247 rt 1303: the 2-0-4 Sub's Airburst dart 6505, made at 1302, hits PurpleCamo 5066 9.1 away for two layers; the clone's
  dart doesn't hit it. Another cause than cmb0073 (Silas is 143 away).
- cmb0480 rt 3240 and bad/engineer_paragon_bad rt 3171: one f32 step in the direction of a Bomb's frags / one shot (109.50637 degrees).

### A bird moves its held bloons before a newer tower aims (types, 2026-12-23, parked; Beast Handler)
more_combo7/cmb3811 rt 1213: the Engineer 1-0-5's Sentry 2101 (made that frame) aims at Green 1969, held by the Beast Handler
0-0-3's bird, where it is after that frame's flight (18.72, 37.52), ours where it was before (20.05, 37.55). The bird is older
than the Sentry, so its Process comes first; ours flies every bird after all the towers (`fly_birds` then `hold_bird_bloons`).
Needs: each bird flown, and its held bloons moved, before the first tower or attack newer than it (after
`process_bloons_before` with the bird's own stamp). Costs one bloon frame at 1223 and 15 position frames here.
- **more_combo*/cmb0356 rt 1105 (2026-12-23, parked):** Black copy 7962, made with 1 freeze layer left, loses its freeze to a
  2-layer pop at 1150; most such copies keep theirs (the pop's refresh resets the entry to 3: 60 recordings, about 45 of 60 stay). Fits
  P-STALECHARGE if 7962's object had a leftover entry of its own (the reset takes the first entry only); the clone gives it an object
  without one, though its leftovers up to there agree with the M lines (`DBGCHARGE=1`). So the pool's order is what to look at (`Game::fact`).
  Same: more_combo*/cmb0521 rt 1218 (Rainbow copy 10882, 2 layers left at the copy, loses its freeze to a 2-layer pop 45 frames on). 700 ice
  recordings: of the refrozen parents' copies with 1 or 2 of 3 layers left at the copy, about 295 keep it through a 2-layer hit and 75
  lose it, nearly all of those from single-copy pops; the time left is the same in both, so it isn't the timer.
- **more_combo2/cmb1303 rt 1364 (2026-12-23, parked):** a Druid 3-0-0 Tornado (7393) whose Target it has just blown away takes Red 4950
  (396.93, place 94 in the path's list), the clone Ceramic 6235 (398.60, place 11): both on segment 56, not hit by it before,
  neither carried. 4950 came onto the segment first (9 frames ago, 6235 5). Not checked: the line of sight to 6235 (Ascent has blockers).
- **more_combo1/cmb0812 rt 2130 (parked):** first difference is the Beast Handler 0-1-5's bird (plane 77.87 -77.29, clone 78.06 -75.19).
## _save leftovers (2026-12-23)

- save_patrol_{mid,between}: solved, both match (P-SAVEPATROL, build 2c1e150d0).
- save_mod_*: need the recorded mod installed on the machine that compares.

## P-BOSSEMITPATH: no recording shows it yet (2026-12-23)

Which path a boss action's bloons take is from the game's code only (Spawner.AddEmissions 58.2 @0x1812b14c0,
Dreadbloon SpawnInitialPack @0x181377950): every boss recording so far is on a map with one path. When recording is
allowed again, one scenario on a map with several paths (Quad or Cargo) settles it:
- boss Dreadbloon, tier 1, normal: its opening rocks (rock k should take path k), towers out of reach, to the boss's leak
  or 1200 frames; then the same with Bloonarius (its bleed and skull spawns), one tower strong enough for a skull.
- compare the bloons' positions in the frame each group appears. Switch: RRBTD6_NO_BOSSEMITPATH.

## bad set leftovers (2026-12-23)

- engineer_paragon_bad: 45 frames, one shot at a time a last digit off. First rt 3171: sentry 9068 at (11.92, 60.84), rotation
  10.145287, target DDT 18959; game shot angle -131.74979, clone -131.7498 (one f32 step). The other 162 of its throws agree.
  Not the plain atan2 to the target, so the eject offset is in the aim; not looked into further.
- sniper_paragon_bad: rt 577 two shots 0.015 / 0.025 off, rt 588 a Ceramic 60 against 55 (Sniper's owner).
- cmb2202 rt 1779 (OffTheCoast, parked): Sub-400 on First aims at Red 1658 (dist 275.82), not Blue 1465 (277.24), both on
  segment 39, in range, no mutators, offTrackCount 0. 1465 was held and blown back twice by the Bloonscrapper. Unexplained.
- OPEN (2026-12-23, with sim-types, P-CASCADECHARGE / P-STALECHARGE) several GlueDegradeSplat / GlueDegradeSplatEffect on one bloon,
  more_combo6/cmb3818 rt 1613 -> 1914 (first seen at 2048: a White's copies leave no splat). Zebra 6760 carries four of each (782, 723,
  483, 366 frames left) and takes two Glue 0-2-4 hits in one frame ("M deplete 6760 1" twice). Game after it, 6760 and its copy 10110:
  splats 1080, 483, 366; splat effects 1080, 723, 366. So the entry that runs out takes the FIRST TimedMutator with the shared mutator
  (Bloon.DepleteMutatorsForNumLayers 58.2 @0x1812f0aa0 -> Mutable.RemoveMutator), not its own; the clone keeps 1080, 782, 723. At rt
  1913 "M deplete 10110 3" takes Glue 186 / 783 and SuperGlue 783 but none of the splats or effects, so the copy has no entry for
  those; the clone gives its splats 3, 2 and 1 layers and drops all. The splat effects are one mutator in the clone (no pop_emit_dup).
- **gaps_boss/blastapopoulos_druid_050** rt 2299 (from sim-bosses, build 4c76e147e, data 110j): Zebra 16183 arrives at 2298 (173.6); the clone's
  SpiritOfTheForestClose / Medium / Far go on at 2299 and tick that same step, the game's do no damage by 2299. Not the
  zones: the game's Druid is out from 2277 to 2365 (no AB line, range 41.4 -> 32.4, zones off the boss), the clone's isn't (build
  8cce2a930); no target from 2256 already. Sent back to sim-bosses. Looked at on 2026-12-23, not solved: (1) bloonarius_druid_500 rt 2551: the ball's shot
  5362 is made that frame in both; the game has it at (-54.62, 62.32) and it pops Green 5179 at 2552, still at 558.06 in that frame's
  list; the clone lists it at 2551 already, at (-54.26, 62.14), and has no Green at 2552. (2) phayze_druid_500 differs first at rt 1469, not
  2926: bolt 2996 (-85.5) goes to WhiteCamo 3047, a copy of the Zebra 2878 popped that frame; the clone's two copies (1116 / 1118,
  prev_dist 243.91; the game's are at 250.95 / 255.27) were taken by an earlier bolt (178 at -143.51), so it takes the Green. The game's
  picks before it that frame are layers 2944 and 3066, neither of them a copy listed at 1469. Next: why the copies' prev_dist is
  243.91.
- **cmb0415** rt 120 (from sim-types; Skywarden-110 at (-32, -58), TheCabin): shot 636 (made 109) is at (-96.01, -154.52) in F 120 and expires after it, pierce 1;
  the clone drops it a step earlier. 3673 (made on the same line) is last listed at the same spot, rt 2008. Not the screen edge (|y| 116 passed at 115). Cause not
  found; not ruled out: the forest blocker area 2.
- more_combo4/cmb2426_ice_scrapper_bucc rt 241 (sim-modes): the Bloonscrapper's ShredHitProjectile 427 takes two frozen LeadFortified (hp 3,
  Embrittlement on) down to Yellow, three layers, with Shards from each; the clone goes two layers and makes none.
- more_combo1/cmb0604 rt 1187 (sim-modes): the 0-0-5 Bomb Shooter's ability goes off; frozen CeramicFortified 4827 (hp 5) dies that frame,
  after its move and with no H line, and throws three Shards; the clone makes none.
- Leads from sim-heroes-maps (build 823b287c7, 2026-12-23, not looked at; sim-knowledge): more_combo5/cmb2991 rt 469 (Mermonkey 0-2-4 TridentAOE
  pierce 6 in the game, 12 in the clone, at -119.5, -17.7); _tice/cmb3415 rt 892 (Mermonkey 0-5-0 beside Village 0-5-0: pierce 19999998 in
  the game, 9999999 in the clone); _tice/cmb0423 rt 1187 (Skywarden 0-1-1 shot 1925 kills a Yellow and a Pink outright, the clone takes one
  layer; both once under MermonkeyFreeze); lives/map_peninsula_mermonkey_204_r40 rt 487 (the clone's Moab stops at 312.84);
  combo4_beast_mermonkey rt 619 (extra clone shot at -80.8, -30.9); Ball Lightning: cmb3549 rt 579, cmb1944 rt 1363, cmb1671 rt 1883.
- Leads from sim-modes (_modes90, build a12a7579e, 2026-12-23; sim-knowledge): cmb1325 rt 513 (Ice 4-0-1 Shard strips Regrow and Camo off a
  LeadFortified it can't damage); cmb3604 rt 2481 (Mermonkey 0-0-4 trident 3862 loses its target at 2478; the clone turns to tranced Blue
  3855, 40 to 36.6 away, at once, the game only at 2484, 39.8 away: a retarget delay or a grid cell test).
- _toplevel/rt_0122 rt 2581 (sim-modes 2026-12-26; the note above about "no bloons" is wrong): shot 25381 is a WindlashArrow of the Skywarden 4-1-0
  under Thunder Charge. TravelStraitSlowdown.Process (58.2 @0x18101c3c0) ends it at maxDistance: this one after 80.5, so with the loaded reach, the five others of
  Thunder Charge after 116.25 (reach made again from the raised speed, P-THUNDERSLOWLIFE). The only thing that is new: the tower's DamageBasedAttackSpeed step (rate 93 to
  89 frames) at 2566, the arrow is made at 2573. By the list rule (new at count / 2) something still stands behind the speed mutator then, so it isn't the order alone.
- _modes91/dartlinggunner_040_mk rt 49 (2026-12-26): not a bug, the RECORDING is older than 58.0: its rockets lose 2 pierce a hit (CollideExtraPierceReduction without a tag,
  a no-op since 58.0); mk_sub/dartlinggunner_040_mks0 and lives/dartlinggunner_050_mk lose 1. To re-record or leave out.
- 2026-12-26 (sim-modes), same: the zone's bloon mutator writes its tower's id into the zone's own model and adds that very object (Mutate 58.2 @0x18104e170), so a stamp
  alone gives no reason for a reset by a mark that lies behind either.
- gaps_abil/druid_050_a0_twin, _a1_twin rt 143 (sim-knowledge, parked 2026-12-23): MOAB 553's two Ceramics have Far / Medium / Close all due at once
  (-999999999), the clone's Far keeps the MOAB's 123 (PostDegrade's hand-on to the first behaviour). The mark order matches the clone's exactly
  (F M F M F C M C F C C M, len / 2 inserts), and in it no Far goes in ahead of the first one, so P-ZONETWIN doesn't reset it. A single Druid's
  copies keep the handed tick through re-entries (druid_050_t60: 105 + 41 cases). Open: a reset by another Druid's mark behind, or the tick handed to Close.
- cmb1151 rt 403 (Gyrfalcon, Beast Handler x-x-4: sim-heroes-maps): Green 495, snatched, is still a Green in the game and a Red at 433; the clone takes
  the two layers at once at 403.
- cmb0411 rt 2067 (Spike Factory 5-0-0: sim-bosses): pile 2334 (pierce 18, scale 3.68) at (-51.94, -43.25) pops RainbowCamo 2303 at (-50.8, -53.12); the
  clone's pile doesn't meet it.
- P-UNFILED (off by default): between frames, does an ability see the Ceramics of a MOAB popped in the last frame? By the decompile
  (PathManager.Process fills the segments and onlyHasMoabs before the pops) no, and cmb2388 rt 629, cmb3313 rt 3078, cmb1715 rt 1455 (58.2)
  agree; druid_050_abr rt 2298 (a recording of an older build: its RES lines show other addresses) has Vine Crush go off at once. Next step:
  record druid_050_abr again on 58.2; if it goes a frame later there, turn the rule on.

- gaps_boss/blastapopoulos_mortar_005 rt 182-184 (2026-12-23, parked, 3 frames): two WallOfFire clouds (Fire, immune 8) that hit the
  spawn-side MOAB at 179 meet the immune boss once it is vulnerable: the clone's go at 182 (P: immune Purple destroys them), the game's
  stay at pierce 19 until their 6-frame reset, then the boss exhausts them at pierce 20 (X lines at 184). The five other bosses' clouds
  do hit at 181 (pierce 18). IsCollisionValid (@0x180fb6170) has only IsInvulnerable, nonTargetable, FilterBloon; which one refuses the
  boss at 182-184 is not known.

- gaps_boss/bloonarius_super_050 rt 1808 (36 position frames) and bloonarius_desperado_005 rt 676: one shot's start differs by
  one float step (y -27.219429, the clone -27.219427) with the same tower rotation (-59.09539), shot rotation and direction; every
  other shot of the recording is exact, so a rounding in the eject offset's turn. Parked (2026-12-23).

### PARKED x_boss_bloonarius_leak (boss_582): list order from rt 7620, probably the recording itself (2026-12-23)
The leaked bloon 1448's slot stays in the game's list until the 60-frame flush at 7619; the clone's forced flush at the round end (7564) has
dropped it. All four round ends of this recording skip a frame (2083, 5962, 7564, 8917), write no forced flush and leave the round at 39.
Not a rule for leaks with a boss out: blastapopoulos_bananafarm_500 rt 2082 has the same leak (616 lives, +140) and its forced flush.
In a fifth of gaps_boss plus boss and those two (164 round ends) only this recording lacks it. Next: record it again.
- **cmb2360 rt 1104 (parked, sim-knowledge 2026-12-23):** Ball 3246 at (-142.22, -22.9), range 43, splits on DDT 675 only; the clone also takes
  wind-carried BFB 666 at -70.2 (72 away) through a circle 12 nearer at heading 90. So the BFB family's shared rotation is not 90 at that
  bolt's turn in the game (centre 72 > 63.04). Ball 3298 then takes 666 and 639, and 3308 takes 621. Look at what turns a blown BFB
  (`mrot_at`; the DDTs' rotation there is 450 / 720 / 900).
- **cmb0593 rt 341 (parked, sim-knowledge 2026-12-23), Druid 0-5-2 zone exit:** Ceramics 882 / 891 / 900 (10 health, Medium and Far put on a frame
  before) leave both zones: the game takes 1 layer, then 2 off the first child, the clone 1 and 1. The ones that stay take 1 and 1 in
  both. DamageOverTimeZone.BloonExit (58.2 @0x181046290) destroys the behaviour (OnDestroy @0x181324270 -> CheckTick, which deals the
  damage) BEFORE it takes the mutator off the list, so the pop inside it sees that mutator still there. Guess, not proven: Far's 10
  pops the Ceramic, the first child gets a new Far behaviour that is due at once (2), and PostDegrade (@0x1813242c0, first
  DamageOverTime only) gives Medium "now", so it isn't due. The Yellow of map_kartsndarts_druid_052_r40 rt 542 (3 layers) speaks against it.
- **ice_004_mkhalf0/1/2 rt 1601, ice_025_t46 rt 1317, ice_025_t62 rt 1218, ice_205_t60 rt 3358:** a freeze that ends or stays with a pop, i.e. the
  leftover layer counts of a reused bloon object (P-STALECHARGE). ice_004_mkhalf0: of four Yellows made at 1511, 10586 (from 7210) loses its
  freeze in the 2-layer pop at 1556, in the clone it keeps it. `DBGCHARGE=1` prints the clone's counts.
- sky_050_abr rt 595: the game's ability goes off one frame later (594, 2394) than in every similar recording; one-off, parked.
- cmb3916 rt 1309 (Make A Splash, one 0-0-4 Mermonkey): the TridentAOE (radius 4) takes a Rainbow 12.232 away, so its radius is over 4.23 and
  under 5.2; one 3% stack is 4.12, two 4.24. The totem's base id is TranceTotem (not counted), the Mermonkey model has one TridentAOE, the
  stack's mutator id is one per support (SelfStackingSupportCompounding 58.2 @0x1810bc410). Only recording with that knowledge and tier; parked.

- **Birds fly after every tower (2026-12-23, more_combo6/cmb3201 rt 1337, parked).** Phoenix 668 (made at 891) aims at MOAB 530 where
  Gyrfalcon 354 (made at 1) has put it that frame; the clone runs `fly_birds` after the whole tower loop, so the shot aims at 530's spot
  on the track. P-SNATCHPLACED alone can't help there. Needs the bird's turn at its own place among the towers (its bites and draws too).
- Rosalia's discount zone and sell bonus have tier filters by tower (FilterInTowerTiers forTowerIds) that `discount_zones` doesn't export.
- cmb3712_sky_sky_spike_bucc_churchill: rt 1790's turns are Galvanized bloons' magnets (done); rt 1806 is open: shot 8098 (of 1803, PT -1 1) at (7.842, 26.998)
  turns 2.12 degrees to the right; ours not at all (no aim, so toward (0, 0)). About 18 bloons are
  Galvanized then, so the number of turns is not known. HYPOTHESIS: two turns of 0.3 make the Target's bearing 3.198 degrees, which is a point 57.95 from the
  tower (9.48, -18.99) along its own heading (-0.96); the Attack's range is 58 (3.179). The tower has no bloon as Target since 1795 (AT -1 1 from 1796, no ATP
  line) and still throws at 1802. No bloon alive or just gone lies at 6.1, nor (from 1786) at 1.16, the bearing if many turned it. Open: who makes that Target.
  Not the tower's locked point (P-MAGNETPOINT changed nothing).
- SOLVED 2026-12-25 (P-EATCLEANSED) Bloon Trap total, more_combo/cmb0956 (= _simk_l132) rt 759, Engineer 0-2-4 beside Druid 5-0-0: the clone's trap is full (501 of 500)
  at the 15th LeadFortified, the game's goes on to the 17th at 861 and fills then. Eaten till 844: 16 LeadFortified, 7 BlackRegrow, 3 PinkRegrow,
  4 YellowRegrow, 2 GreenRegrow, 1 RedRegrow. With 11 a Black that fits a LeadFortified worth 23 or 24, not 4 + 22 = 26 (or Blacks worth less).
  GetEffectiveHealth (@0x180faf9f0) adds BloonDegradeStep.maxHealth (+0x20, from BloonModel +0xb8) of the step and every descendant; why
  a LeadFortified's would be 1 isn't known (its H lines say 4 health). cmb1636 (4 Ceramics, 4 LeadFortified) fits both. Next: the .ctor of
  BloonDegradeStep and GetImmediateChildSteps.
- PARKED (2026-12-23) more_combo3/cmb3230 rt 510 (927, 945, 963 the same), Desperado 0-5-0 + Bloonscrapper 0-4-0: a marked PinkRegrow that SuctionProjectile
  takes to Blue pays the plain 3, no DesperadoCashGain (clone 6). Marked and hit by it: a Blue it destroys (909) and a Zebra left Yellow (3484) do
  pay double; the shredder's partial pop of a marked PinkRegrow too (cmb3225 rt 1720). What the failing ones share: a Regrow bloon that lives on,
  with Bloonscrapper:Slow put on for the first time by BaseProjectile in the same frame. GiveCashOnPop.PreDegrade (@0x18132eeb0) leaves only without a
  tower or with 0 cash; Bloon.UpdatedModel (@0x1812f6220) and SlowMutator.Mutate (@0x18154c560) show no reason yet.
- Sentry spots (parked 2026-12-23): _toplevel/rt_0667 (Hedge, Engineer 1-0-1): the clone's list has (-45.22, -64.86) before
  (-54.17, -80.42), where the game's first lands. DBGRANDPOS=1 prints the lists.
  2026-12-27, 15 real variants of the first frames (`v667_*`): it matches without the Super Monkey 5-2-0 beside the Engineer or alone, differs with any other tower taken out. The 5-2-0
  has full sacrifices and its zone gives the Engineer x0.81 (486 frames, not 600), one frame after the first turn in ours. Lists and draws are the same in both; with it the first throw takes place 2,
  without it place 1. Not simply 'a new model asks again': Attack.UpdatedModel (58.2 @0x1810da040) asks for no target, and rt_0547's Engineer changes its rate six times without a skip.
  What rt_0547 and rt_0667 share: a Sun Temple / True Sun God within 30 of the Engineer.
  2026-12-24: the lists are right (recomputed from the recorded draws; the remake of rt 1992 lands B, A, C as our rule says). The game looked
  once more before the first throw (index 1 -> 2); why isn't known, one recording. cov_pair_057's Sentries now match. rt_0531 (Sanctuary): the
  Skywarden 0-5-1 on the moving platform is at (60.88, 79.32) in the clone at rt 1, (76.01, 86.00) in the game, so other spots count as blocked.
- gaps_boss/lych_bucc_005 rt 1323 (sim-bosses, 35 position frames, one shot): the 0-0-5 Buccaneer's main throw at UndeadMoab 424 in the frame that
  bloon turns a corner (555.43) goes out at -161.613 in the game, -164.945 in the clone; the throws at 1293 and 1353 match. The bloon's centre is at
  -161.655 from the tower, so the game aims almost at the centre, the clone 4.4 to the side. Not looked at: the shared circle offsets, a second
  UndeadMoab (738, rotation 90) is on the track since about 1320.
- **A bird drops onto an inactive path (2026-12-23, more_combo2/cmb1226 rt 1236, Ancient Portal, parked).** GetDestinationPathSegment
  (58.2 @0x1810f51c0) takes PathManager.GetPathSegmentsInRange, which skips only paths hidden and inactive, so PathBoss (not active, not
  hidden) counts: its segment 13 (94.5) has the longest way to the leak within the Handler's 60, and the snatched bloon goes on along
  PathBoss. The clone's `bird_dest_segment` knows only `track_segs`, and a bloon can't walk an `idle_tracks` path yet.
- types_t60/adora_l10_t60 rt 1357: order of bloons made in the same collision pass (Zebra copies before White ones); clone by `order`.

### PARKED 2026-12-23 (heroes / Beast Handler / Village session)
- **more_combo1/cmb0780 rt 1294** (bird turn): towers fire before the birds move in the clone's step. A tower made after a
  bird's handler (Giganotosaurus 556, bird 528) throws at Rainbow 3305 at 1294; in the game the Pouakai has already
  snatched it, so the pet's target is -1 and it waits till 1320. Needs the later towers' aim after the bird's Process.
- **types_t93/pat_l10_t93 rt 1597**: the Big Squeeze shot is made at 1597 in both, but the clone shows it that frame.
- **more_combo2/cmb1748 rt 1656**: the game refuses the Beast Handler's 402 to 502 upgrade (cash unchanged), the clone takes it.
- **gaps_boss/vortex_beast_050 rt 1925**: the T-Rex pet's weapon starts a frame late after Vortex's stun.
- **more_combo5/cmb2700 rt 885**: Icicle Impale's new freeze (90) is on the popped White's second Yellow too; the clone's
  child keeps the parent's old one (47). Ice.
- **_corvus_hero/cmb1990 rt 2934**: Primary Expertise's ballista 4095 (hit at 2931, 3 frames' delay) retargets at (-164.97, -2.98), distance 90:
  the game finds nothing, the clone (a frame later) takes the wind-carried Blue 8392 at 84.4 and passes over the two wind-carried
  Ceramics at 70. GetClosestTarget 58.2 @0x181309fb0 and BloonFilter @0x180ffdd00 give no reason for either; cmb2117 rt 1615 does
  take a wind-carried Red.

### Parked 2026-12-23 (sim-modes)
- cmb1963 rt 2577: the game's SuctionProjectile 3848 (cone 45 degrees, rotation -28.76, at -52, -106) takes Yellow 3415, 21.99 degrees off its axis, one step
  after its wind ended; the clone never does. NO_TOWERGRID / WINDCELL / SCRAPLATE / WINDLATE / SHREDDEAD / EXTRAPIERCE / SCRAPPOOL change nothing.
- cmb2346 rt 2512: a Bomb Shooter 5-0-0's shot is made 0.00005 off (16 frames, nothing else differs). It aims at a MoabFortified's circle, turned by the
  family's shared offset (game 0.7302445, 6.257535); a rounding of that rotation, not found.
### Bloonscrapper 0-0-4: first shot a hover step late (rt_0376 rt 6, open, 2026-12-23)
Placed at the start, first throw at rt 1, shot out at 6: the game's leaves from the hover's place after 7 steps (108.11442, -76.16493, heading 7.966),
the clone's from the place after 6 (108.0836, -76.4281, heading 6.8), its own place a frame later. No upgrade, so P-HOVERPLACE doesn't apply. rt_0321's
0-0-4 differs only later (another cause).
### Chain bolts and held bloons in one frame (rt_0321 rt 106, open, 2026-12-23)
After P-SHREDSPARK / P-LTSCRAP: bolt 1207 (made at 97) hits Green 1277 (its hold made at 98) before that hold's own step: 1277 draws no chip place at 107 and the
bolt lands on its old spot. 1107 (hold older than the bolt) steps first, at 102. The clone runs lightning_phase after all the holds' steps
(scrap_bloon_step), so 1277 still draws and every later draw is three out. Needs the bolts run in between by creation (hold seq against bolt cseq).
- PARKED 2026-12-23 sky_205_village_r102 rt 1047 (18 position frames, nothing else): bolts 843 (thrown 1009) and 955 (1245) go 90 (12 lifespan
  frames x 7.5), bolt 545 (563) 97.5 (13 frames, the village's x1.1); the clone gives all of them 97.5. Rates at the throws 93 / 69 / 78, so it isn't
  the speed stacks alone. TravelStraitSlowdown.Initialise (58.2 @0x18101c2f0) resets the distance, so no pooled leftover. maxDistance is set only in the model's
  Clone, so it depends on whether the tower's model is copied after the RangeMutator ran. Not read yet: Mutable.AddMutator (@0x181275420) / removal,
  and StatePoppedBasedPierce's mutator, first on between 545 and 843.
- PARKED 2026-12-23 cmb0110 rt 3316 (2 position frames): an arrow's last step ends 0.028 short of its moving target (99.92 % of the way) and still expires there.

- **Copied freeze goes at the next pop (more_combo cmb0356 rt 1195, cmb2700 rt 933), parked 2026-12-23.** Ice's freeze on 7 copies (of about 90) goes with
  the next 2-layer pop in the game ("deplete 2", "add ... before -1 after 90"); the clone's stays. No other shot takes a layer in between. The game's leftover adds
  ("before -1 after -1") agree with the clone's `DBGCHARGE ... leftover` lines frame by frame up to the first difference, so it is which pooled bloon object
  the copy gets (its leftover chargedMutators), INFERRED: no recording line names a bloon's object. Needs the Bloon factory's order after layers that are made and popped in one hit.
- **A Rainbow popped to a Zebra in Arctic Wind moves one step with both slows (more_combo cmb3219 rt 914), parked 2026-12-23.** Zebra 6300 (first child, Permafrost just on) moves 0.28125
  (0.9375 x 0.5 x 0.6) and has no ArcticWind in that frame's BM line; the same pop at rt 1022 and 1130 moves 0.46875 (Permafrost only), as the clone. Not the zone's edge (20.2 and 20.4 from the
  tower; range not checked). Only difference seen: at 913 the same shot popped a Purple (6498, copy 6687) before it. Not explained.

- **cmb3262 rt 742 (parked 2026-12-23, sim-knowledge): which Wind stands first in a copy's list.** A copy is pushed by the first Wind of its own list. 1093's
  list is Wind x3, SkywardenLash, Wind, the copy 1209's Wind, SkywardenLash, Wind x4, and the game pushes it 20 + u x 20 (a vacuum's Wind first), the
  clone 10 + u x 10 (the lash's). The clone keeps the place of one Wind (`wind_before`), not of each; it needs every Wind as an entry of its own.

### cmb0593 rt 341: the second vine exit tick takes two layers (parked 2026-12-23, sim-knowledge)
P-ZONEEXITNOW gives the copies right. Left: Ceramics 882 / 891 / 900 leave Far and Medium in one frame. The Far exit takes
10 (one layer, copy 1003 off it), then a tick in the Medium zone's turn takes TWO layers (`M deplete 882 2`), where Medium's
damage on a Rainbow is 1 (909, still inside, takes 1). It is before the move (copies at 301.2042 - n x 6.675), so it isn't a
leftover Far burn's Process (OnDestroy 58.2 @0x181324270 leaves lastTick 0). Only other case of both exits in a frame:
map_kartsndarts_druid_052_r40 rt 541, Yellow 335 takes 2 then 1, as the clone does. Unread: Entity.RemoveBehavior,
RemoveMutatorsById with the sibling cascade (1003 enters Medium first and hands it to 882).
- fg_chimps_glacialtrail (18 position frames): a Dartling 5-0-2's throw pending as the round changes (thrown 23915, elapsed 23948; F 23916 comes
  twice) is let go at 23951 in the game without a ray (W column 5 back to -1, no P line). The clone seems to keep it (`WeaponState.anim`) and lets
  it go together with the next throw, 27003, which then leaves 3 frames early. Where it is kept isn't found.
- more_combo cmb3427 rt 1067 (Sub 2-0-3 at (32, 62) on Four Circles, First; 2 position frames, all else exact): the game keeps Moab 167 (443.44)
  when it re-picks at its throw and takes 2063 (446.88, faster, it passed 167 about rt 1062) only at the throw at rt 1082; the clone
  takes 2063 at 1067. Both are on the 441-448 segment then and 167 came onto it first, so the order inside that segment's list is the lead.

- OPEN (2026-12-23) Target Focus's pointer aiming: Striker Jones's ActivateTempTargetPrioSupportZone also gives the Mortars in reach the target supplier
  "FollowTouch" for its 15 s, so they follow the player's pointer. Only the 30% smaller scatter is in (P-TARGETFOCUS). Recordings: `_zz_tf`.
- OPEN Pierce order on a Sun Temple's planes: P-PIERCESLOT (2026-12-25) has rt_0454 (6 x 1.25 + 3) and hr_strikerjones_l10_team ((6 + 3) x 1.25) right;
  x_hero_strikerjones rt 302 (Jones 20, not 10; the same list in ours) is 6 x 1.25 + 3.

- OPEN (2026-12-23) Pierce order on a Sun Temple's planes: rt_0454 rt 307 has 10.5 = 6 x 1.25 + 3, hr_strikerjones_l10_team rt 283 has 11.25 = (6 + 3) x 1.25.
  Which buff went on first in the temple's own mutator list should decide; `RRBTD6_PLANEPIERCE=1` does the first for all.
  (2026-12-25: the plane gets its parent's mutators one by one, each inserted at len / 2 among equals, so the order on the plane goes by the
  parent's whole list, not by the two alone. No TM lines in either recording; needs a recording that writes a tower's mutator list.)
- OPEN (2026-12-23) rt_0665: its abilities go off at 395 in the recording, 396 in the clone; every other cast in 152 uses is at 396.
- OPEN (2026-12-23) rt_0353 rt 1834: Super Monkey 1-0-1 (id 641) aims at Moab 10343, game -103.61127, clone -103.60386. Cause not found.
- **cmb0253 rt 2845** (Druid 1-5-0 at (-58, 83.8), Tutorial; build 856570952): the game's lightning weapon starts its throw at 2845 on Moab 7498
  (AT / ATP: front circle (-0.8019, -66.7791), 59.68 from the tower), has no target at 2846 and 2847 although that circle is nearer then (59.4),
  and takes it again at 2848 for the thorns. The clone first has it at 2847 (59.07), thorns at 2848, so the bolt comes at 2851 instead of 2847.
  Not range alone; the circle's angle at 2845 (2.7 degrees) is not the clone's at its first throw (4.7). First visible at 2849 (Moab 178 / 180).
- **cov_pair_110 rt 1739** (sim-types): a bird earlier in the process list takes the bloon in its own turn, so a Sentry later in the list
  aims at the new held spot; the clone flies the birds after every tower. P-SNATCHPLACED covers part of it; recheck on a newer build.

### OPEN cov_pair_103 (Brickell 7, 2026-12-23): Blast Chain's mines go in another order, rt 3594
- Cast at rt 3591. Mines (id, made at, freeze under the cast): 5792 (855, 4 frames), 7251 (1011, 0), 14520 (1344, 0), 14909 (1452, 0). The P lines
  list them 14909, 14520, 5792, 7251; the MOAB meets 14909 at 3593, then 7251 at 3594 (after the seeker 24460), 5792 at 3595, 14520 not by 3599.
  The clone takes 14520 at 3594 (list order). All three are in reach (29.0, 20.9, 19.0). As if the collision list held 14909, 7251, 5792, 14520.

## Zoned behaviours that miss one object (parked 2026-12-23)

- cov_pairs/cov_pair_176: the Buccaneer 5-1-0 (tower id 73) never gets its own Flagship buff (main guns at 9 frames, plane at 11), all match long.
  The other 128 recordings with a 5-x-x Buccaneer have it (7 / 9). jones_l05_r40's Black 1771 without BlackResist looks the same.
- HYPOTHESIS: the pooled zone (Zoned<T>, tracked objects keyed by Id) keeps an Id from an earlier match in the same process, so the new object
  with that Id counts as already in. A clone can't know that; not a rule to add. The recording can't match unless it is made again.
- **cov_pair_010 rt 1800** (Rosalia, First, 26 / -96): the game heads for BFB 21695 (the leader, segment 37) at 1800, back to 23119 (segment 36) at 1801, then 21695 from 1802; the clone changes to 21695 only at 1802. Both are 67-74 from her placement, so the leader's circle test (P-ROSALEADMOAB) or the frame's leader cache decides it.
- **cov_pair_130 rt 631** (Alchemist 5-0-1's potion): its Yellow is popped to a Red by the collision pass and killed by an older Skywarden's instant ThunderLightning in the same frame, so the potion is retimed (0.9966 of the way) and bursts a frame later. The clone lets it arrive after the pass (`arrive_now`), before the towers' turns.
- **cov_pair_087 rt 2157** (Rosalia 68 / 58, a Druid 4-0-1's gusts): with every bloon in her range carried by a wind the clone has no target and turns home; the game goes on after carried ones. Her acceleration fits 8489 (distance 661.8) at 2157-2158 and 8518 (719.6, carried since 2156) from 2159, 36 ahead of each one's distance. So her GetTarget's lists still hold gust-carried bloons, as Etienne's drones' do (P-DRONEWIND); which segment they stay filed under isn't worked out.
## Druid Paragon: its damage zones made again by a rage stack (parked 2026-12-24, sim-bosses)

WRITTEN 2026-12-26 (proof-hunt; P-ZONESTAMP, on by default): the missing list was recorded (TM / TZ lines, sim-fixes-done.md batch 7) and
explains every remake in six recordings, the "still open" ones of lych_t3 below too. The Paragon's stack is IncreaseAttackSpeedWhileAttacking's (`pab.stack`),
whose mutators have DamageBasedAttackSpeed's names. The rest of this section is the way there.

CAUSE FOUND 2026-12-24 (P-ZONESTAMP, sim-knowledge): the first bloon a zone's mutator touches writes the tower's id into the
zone model (Mutate @0x18104e170), and IsEqual compares it. Mutators cache what they made of each input model, so a zone is made
again when a new combination of buffs gives an unstamped model, and stays when it was stamped. Offline model against the
recordings: every change in cov_par_druid_high explained, _mid all but one zone (rt 2365, Medium keeps 8 of 14).
STILL OPEN: cov_boss_lych_t3 is made again at rt 483, 959, 1275 and 1907, where the model says it stays. Its rates and ranges
match earlier combinations that were kept, so something else in the tower's model must have changed; ruled out: any
one-to-three extra constant mutators, and insertion before / after / in the middle of equal priorities.

PROVEN 2026-12-25 (sim-bosses, 58.2 decompiles; cov_boss_blastapopoulos_t5 rt 484 / 515 is the same thing):
- DamageBasedAttackSpeed: stack 0 is a mutator too, on from Attatched (@0x181044ee0); its Mutate (@0x18104e340) always returns true, so
  it clones. One mutator object per stack count, kept (CreateMutators @0x1810450b0), all priority 1. UpdateRate (@0x181045880) removes the
  old one and then adds the new one, each with its own ApplyMutation (@0x181277250, @0x181275420): the zones also see the model
  without any stack. Primordial Wrath's buff is one kept object, priority 1; the degree's has priority 999999999 (always first).
- A new mutator goes in at the binary search's slot (`sorted_slot`), so removing and adding the stack changes the order.
- A zone whose model is equal keeps the OLD model object, and that one gets the stamp.
- Offline model of this (~/bosses_zs.py, bosses_zp.py, bosses_zq.py on the Mac): every loss is at a stack or Wrath change. The list
  [degree, stack, one more of priority 1 or 0] explains blastapopoulos_t5 but for rt 1188, 1540 (or 644), 5165, 5364 and lych_t3 but for
  383, 1276, 1908. Without the step in between, [stack] alone leaves 3 and 4 changes. The cov_par ones need the root model stamped
  (bloons in the zone as the Paragon is made). Missing: the Paragon's real mutator list (record Tower.mutators' ids at each change).


- cov_boss_dreadbloon_t5 rt 1918 (2026-12-26) is this too: the zones go at 1892, 1908, 2224, 2540, 2596, 3173, 3806, 4438, 5060, 5070, 5386 (stack 0 -> 1 at 1892).
  Made at 1892 / 1908, they are newer than Moab 29601 and see it after its move (143.58 from the tower), a frame sooner than ours. RRBTD6_ZONESTAMP=1 has none of
  the first two; P-ZONECHARGE and P-ZONERINGFIRST don't touch it.
- 2026-12-26 (sim-modes): the missing mutator was IncreaseAttackSpeedWhileAttacking's (the 5% a throw), see P-ZONESTAMP, second form. The notes below are older.
  What is left in cov_boss_lych_t3 (W = Primordial Wrath, s1 / s2 = that stack; only frames with a bloon in the Far zone): made again at 224 +s1, 483 +s1 (W on), 511 s2 (W on),
  832 s2, 959 +W, 1275 -W, 1907 -W; kept at 382 +s1 (W on), 643 -W, 685 +s1, 981 +s1 (W on), 1011, 1184, 1215, 1536 +s1, 1567, 1591 +W, 1862, 1871 s2 (W on), 1902, 1995, 2025, 2223 +W +s1.
  Stamped / unstamped by the tower's id explains all but 483, 959, 1275, 1871 and 1907: a model first made after [degree] was stamped is stamped, so +W or -W alone could not differ. Tried in
  an offline model: a new mutator first, last or at the binary search's slot; one constant extra mutator of priority 1 or 0; the root stamped. Not looked at: Wrath puts a second mutator on, the
  MutatorCashGen of its cashModZone (PrimordialWrath.Activate 58.2 @0x181182570, AddDebuff @0x181183450), perhaps on the Paragon too; MutateFromCache's dictionary (@0x1812703c0) is keyed by the
  input model, so if Model compares by value a stamped input can miss its own entry. cov_boss_blastapopoulos_t5 now differs at 1311, dreadbloon_t5 at 2626, cov_par_druid_mid at 516.
- cov_boss_lych_t3 rt 224: the DamageBasedAttackSpeed stack goes 0 -> 1 (W 955 0 / 1 rate 18 / 352 -> 17 / 335); in that frame every bloon
  in the SpiritOfTheForest zones loses both mutators, has them back a frame later with lastTick -999999999, and is ticked the frame
  after (the clone keeps them; the next tick comes 30 frames after the last one). Also rt 483, 511, 832, 959, 1275, 1907.
- NOT at every change. Tables of (Attack range, both rates) against "lost" over cov_bosses and cov_paragons fit a model cache: lost
  the first time a set of mutators comes up, kept when it comes back (blastapopoulos_t5: 18 new sets at 3634-3824 all lost, the
  old ones after 3855 all kept; cov_par_druid_mid: 1648-1791 lost, the same sets at 2198-2364 kept, the one new set at 2365 lost).
  BehaviorMutator.MutateFromCache (58.2 @0x1812703c0) is that cache; Mutable.ApplyMutation (@0x1812758b0) calls UpdatedModel only when
  Model.IsEqual (@0x1813ae950) says the models differ; DamageOverTimeZone.UpdatedModel (@0x181046770) makes the zone again.
- The same in a plain Druid 1-5-0: pending/cov_late/cov_late_r101 rt 1136: ZOMG 16454 loses the Medium and Far mutators, has them back at 1137
  and is ticked at 1138 (then 1168, 1198); the clone keeps ticking at 1095, 1125, 1155. First health difference rt 1305 (clone 15 less).
- What is missing: why some games never lose them (bad/druid_paragon_bad, cov_par_druid_high after rt 90, cov_par_druid_mid
  before rt 833), new set or not. IDEA, not tested: only while a mutator that comes after the rage's in the chain copies the zone's
  model. The next step is the order of the Paragon's mutators (SortMutators @0x181277880) and which of them touch the zone.
- rt_0530 rt 1209 (parked 2026-12-23): blown DdtCamo 1477, stuck at 1031, blown again at 1179, is popped by its MasterSticky tick before its MoveWithWind steps; the game's StickyBombExplosion 2571 is where the DDT was (-85.609, 49.779), the clone's where the first Ceramic is after that frame's step (-86.177, 50.086). The only two makers are damage()'s `on_destroy` (pp0) and tick_bloon_effects' `emits` (b.pos), both read before the step: print which one makes it.
- rt_0122 (Geared, Silas 4 levelled before the first frame): both 14-point Ice Wall shuffles agree, but the game's first wall (rt 1) is on the FIRST
  list's first point (idx 11) and the second (rt 601) on the second list's THIRD (idx 5); the clone takes the second list's 1st and, remade at 601, 11.
  Suggests GetTargets asked once between the two lists (frameTarget kept for the frame) and once more before 601, only on the gear. One recording only.
- OPEN (2026-12-23, sim-combo2) rt_0633 rt 3631: an 8-layer Ice freeze stays on 13 copies whose pops add up to 8 layers (1 by a hit, 5 by a hit, 2 with
  no HP line, so probably the Mortar burn's tick); the clone takes it off. 28 other recordings: 'add' freezes emptied without an HP line go (5 of 5), no
  other copy emptied that way. NO_DUPLAYERS / NO_CHARGEORDER change nothing.
- OPEN (2026-12-23, sim-combo2) rt_0325 rt 4394 (1 position frame): Wizard 4-0-2 turns to 106.97, clone 109.33, at Black 49901, popped twice that same
  frame. The clone's earlier throws aim at the bloon's spot before the move, this one at the spot after it; the game's angle fits the spot before (estimate).

### SIM-MODES HAND-OVER (2026-12-24)
First differences on builds 3cbbe1c41 / 07364f862, data 145, unless another build is named. "Suspicion" is a guess, "traced" was followed in the recording.
- **cov_mode_reverse_1 rt 2191** (a freeze's layers): 17679 (copied from Pink 16857 at 2164) gets Ice:Regular:Freeze (3 layers) at 2171 and is still frozen after its
  third pop (2186, 2188, 2190); the other 16 such freezes in the recording go at the third. Ours alone has a leftover entry (Freeze -1) copied to it from 16857
  (DBGCHARGE, rt 2165) and drops that at the add. Read: DepleteMutatorsForNumLayers, RemovedMutator, AddMutator's reset, CopyMutatorsFromBloon: none gives a
  fourth layer. Next: which of Bloon.AddMutator's callers adds the entry when the list already holds that id.
- **cov_pair_082 rt 207** (order of a blast's hits): shot 2737 (pierce 7) takes 2571, 2581, 2591, 2601, 2611, then 2661 and 2671 forty units away; ours goes on with 2621
  and 2631, which stand on the very spot of the first five. All are copies made at 198 from 2328, eight held and seven let go; the held ones crossed y -40 the step
  before. So a cell list's order after copies and moves: not looked into further.
  cov_pair_058 rt 1115 is the same (Quincy beside a Bloonscrapper 3-0-1): both of his arrows (15242, 15266, pierce 7) skip held Blues 15140 and 15204 and
  take the seven others in list order. 15140 is explained (it crossed y -58, so another cell; ours too); 15204 stood on the spot of 15216 and 15227 the
  frame before, which are taken. No earlier hit, no shared layer id, no mutator of its own. Seen but not explained: the two skipped are the
  nearest to the arrow before its move (4.1 and 4.4) and the highest (z 12.3 and 12.5, the others under 12). In 082 heights and spots are equal.
- **cov_pair_114 rt 2897** (heroes): DanDMonke turns level 4 at 2896, the frame his Transform ends and round 63 starts. The game throws the new Net Trap at
  2897 (28 points, AttackModel_NetTrap_); ours has the weapon but never shuffles a point list for it, so it never throws.
- **cmb0131 rt 2389** (Bloonscrapper with Skywarden 0-5-x): White 6112, a copy made at 2388 with chipping_mutator, Wind, Wind, SkywardenLash, Wind, ends 0.2 off; every
  other held bloon is right that frame, so the draws are the same and only their order inside this copy differs.
- **cmb3073 rt 4** (Dartling 5-0-0 on Geared's gear): its beam's first rotation, 97.39307, isn't in the recording's start lines (float, 1e-4).
- **cmb1416 rt 821** (Spike Factory 1-4-0 at (16, 30)): spikes 3050 land 0.2 from where they start; the game's direction is -18.40 degrees, ours -19.98, so
  the landing spot is about 0.005 off. **cmb2994 rt 2766** (Engineer 4-0-2's Sentry): a shot starts one float step off in x (-19.909191, ours -19.909193).
- **Rules from recordings only, OFF (`RRBTD6_<NAME>=1`), what each still needs is its decompile proof.** One recording needs it (build 94f1a7858):
  (RAYDEADFILL is proven and on.) MAPRAISE cmb0650 (356),
  LTREFUSEDLAG cmb1096 (1159), CARRIEDFLAG cmb2433 (state only). (GONEEFFECTBUFF is proven and on.) No recording alone: TICKPATHLIST, WLCOPYFIRST, FPPSIEND.
  Batch 10's five (RETARGETEXHAUST, PARAGONORBIT, SPAWNGLOBALLAST, DOTKILLWHOLE = DESTROYNOEMIT, SCRAPPOPFILED) are proven and on.
  NOMOABS has its proof but makes cov_pair_122 (47) and rt_0677 (533) differ earlier: something it relies on is missing.
- **Decompile facts to use:** Entity.AddBehaviorsOrUpdateModels @0x1812735f0 calls a behaviour's UpdatedModel only if its own model differs by value
  (Model.IsEqual), appends new ones, removes gone ones. Every behaviour checked joins Simulation +0x138's process list in its .ctor. Mutators run by falling
  priority, a new one before or among its equals (@0x181277880, @0x181275420), each on a fresh clone (@0x1812703c0).
- **cov_modes (build 6f623abd1):** standard_easy_1, magiconly_0 and primaryonly_1 match. deflation_1 now first differs at rt 782 (was 737). magiconly_1
  rt 580: order of a copy's equal mutators and their layers; P-COPYLAYERS (off) moves it to 587 but loses cmb3818 rt 2079, so part of the order is missing.
  militaryonly_0 rt 4305: P-ROSAUNFILED. reverse_1 rt 1709 (sim-combo2): the Dartling's shot leaves at -10.38, which fits its third draw
  (0.04867 - 0.5) x 23; ours at -3.97, which fits none of the frame's draws.
  Apopalypse: P-APOPSOR moves only the round-start rate buff; the rest of begin_round (ability uses per round, missedRate, shields, routers) still comes at
  the frame's end, after the towers. The game does it before them (Spawner.Process @0x1812b3e60).
- **Looked at on build 1ffe65af6 (2026-12-24 afternoon), open:**
  rt_0104 rt 2610: the Bomb 0-5-1's MOAB Eliminator goes off a frame after the 0-5-2's (AT lines: it finds Moab 22256 a frame later); both went off
  together at 2010 with the MOAB in the same place, so it isn't line of sight. Not checked: its cooldown.
  cov_par_bombshooter_mid rt 1358 (state only, 4 frames): shot 21569 (pierce 12, 250 frames) hits 30 Purples for 0 and keeps its 12; ours drops to 3.
  It keeps its pierce on a BAD and on DDTs too, and loses it on a BFB / ZOMG until 7.
  rt_0076 rt 572: the Boomerang 5-0-0's Orbit loses Yellow 4887, popped whole in that frame's collision pass; ours goes on speeding up for a frame though it
  pops it in the same pass. `DBGORB=1` prints what it sees.
  rt_0662 rt 408: "ignite" draws (IgnoreDmgImmunity) that the game doesn't make until 412; Psi / Silas, heroes' side.
- **cov_target_3 matches** (P-STRONGOFFCAMO). Suspicion: First / Last / Close with camo priority have the same gap for a carried bloon; no recording seen.
- **cov_economy:** cov_cash_07 rt 44564 was the replay tool buying a refused upgrade (P-RECSAMEFRAME). cov_cash_02 rt 16884: P-DRONEWEAPONKEEP.
  cov_cash_04 rt 71766: the Alchemist's AcidSplash 116880 expires at 71765 in the game, in ours it lives on with 5 pierce and 417 frames.
  cov_cash_06 rt 40873: the Sub's dart 51257 (Target 51214) turns the frame after it gets a new Target, ours flies straight on.
  P-UPSUPPORTNEXT covers supports an upgrade adds, not ones it keeps or takes away; proven for Shinobi Tactics, the other support classes weren't read.
- **Bloonscrapper:** rt_0697 rt 1498, 4-0-1's stuck projectile 33728 expires after 6 frames, ours lives on; cmb3230 rt 511, a DesperadoCashGain mark popped by the
  0-4-0's SuctionProjectile pays once (3), ours 3 + 3; coveredgarden_r40 rt 94, two "Slow" mutators on Moab 991 (75%); phayze_elite_t1 rt 188, 0-5-2's shot
  pierce 15, ours 1 / 7.5 / 12; rt_0539 rt 267; cmb0018 rt 1178.
- **Ninja:** cov_boss_lych_t5 rt 609, ours draws too often (game's next at 620, 651), and rt 13 pierce 1 in the game, 50 in ours, at (109.16, -99.57);
  cov_boss_dreadbloon_t3 rt 264, 0-1-5's StickyBombExplosion pierce 12.5, ours 10; blastapopoulos_t5 rt 2 (0-0-5).
- **Bomb, Boomerang, Dartling:** bombshooter_mid rt 1358 (same positions, another count); blastapopoulos_t4 rt 125 (Bomb 5-1-0); vortex_t2 rt 812 (Bomb 0-5-2's
  Frag); blastapopoulos_elite_t3 rt 427 (Boomerang 5-0-0); boomerangmonkey_low rt 2371; cov_pair_176, Dartling 0-4-2's rocket direction; vortex_elite_t5 rt 191 (Dartling 5-1-0).
- **Not assigned to a tower yet:** cov_pair 073 rt 1188, 082 rt 58, 086 rt 1970, 096 rt 1106, 106 rt 519; cornfield_r78 rt 913 (projectile only in ours at (-4.15, -13.99));
  cov_boss_phayze_t5 rt 1205; cov_boss_dreadbloon_t5 rt 1920; rt_0321 rt 108; rt_0636 rt 486.
- P-SPEEDSLOWLIFE leaves out a Dartling that has only the Totem's own mutators.
- Not done: the P-DEGREEAFTER compare over cov_paragons (Boomerang, Bomb, Ninja).
- Unit tests with a train.sh binary on the Mac aren't valid: they read the shared train folder's sources and data.
## Leads left open by sim-combo2 (2026-12-24, build b8b7f12f2, data 145)

- `_toplevel/rt_0416` rt 3454 (2607 to 3231 fixed: P-SPEEDSLOWLIFE, P-ARROWBUFF, P-HEXBOOST, P-CAMOCLONEKIDS): cash, game 10005165, clone 10005171: the clone pops a BlueCamo (49.77) and two PinkCamos (6.19)
  that the game still has. The order in one frame: at 3452 Psi's BaseProjectile 15030 hits as it is thrown and its Splash 15042 is made at once, before the Mortar 3-0-1's shell ends (Explosion 15051, Stun, Shockwave);
  the clone makes that Splash after them (uid 1047 after 1044 to 1046), so it hits last. To do: make what an instant shot leaves on its hit within the tower's own turn (DBGDMG=1 at 3453..3454 shows it).
- `cov_knowledge/cov_mkcash_05..07`: need game/mk files of their masks (not in data 148; `mk_subset.py build`). 05 rt 11242 on Geared: Quincy on the turning gear throws at Blue 4257 a frame before the clone does,
  which is 53.5 away (range 50 + 8), so probably its line of sight as the gear turns; RRBTD6_NO_LOSOFFSIGN / MARKERHEIGHT / THROWCACHEZ change nothing. (06 rt 7057, the Cash Drop's crate: P-POWERPICKAGE.)
- (Solved 2026-12-26: P-CHIMPSNOBONUS.) `_toplevel/rt_0554` rt 2261 (CHIMPS): a Buccaneer 2-0-4 beside a 2-0-5 pays nothing at the round's end, the clone the 20 of cashPerRoundPerFavouredTrades.
- `_toplevel/rt_0181` rt 1061: the Phoenix of a Wizard 0-4-1 throws at Blue 8905 in the frame an older Gyrfalcon snatches it: the game's shot goes for its
  spot in the claws, ours for the one on the track. `fly_birds` runs after every tower's throws; the game goes by age (the process list).
  The same in `_toplevel/rt_0286` rt 4614: a Desperado 2-1-0, its weapons made anew after an Alchemist 1-5-0's transformation, fires after the
  Gyrfalcon's snatch, at one bloon fewer in its zone (32 frames of reload, ours 30). A bird older than a young attack would have to fly before it, but some forty P-BIRD rules count on it flying after all bloons moved.
- `_toplevel/rt_0278` rt 3690: only the shown pierce of the standing ShredHitProjectile (1 against 0).
- `_toplevel/rt_0416` rt 3296: a MonkeySub 2-4-0's MissileExplosion hits 8 camo bloons or more, ours one.
- `_toplevel/rt_0425` rt 1276, `rt_0263` rt 1826: Rosalia's Kinetic Charge flies a hair's breadth off (heroes).
- `update58/rt_0003` rt 6: an Alchemist 2-0-3's throw on Sanctuary's moving platform.
  Read in 58.2 and as the clone has it: TradeEmpireBuff.Process / UpdateMutators, the tier 3 / 4 count lambdas, TradeEmpireBuffMutator.Mutate, PerRoundCashBonusTower
  (its UpdatedModel does take the new model), ChimpsModModel (zeroes +0x48 only, not +0x4c), Simulation.AddCash. No other recording has both ships in CHIMPS.
- `_toplevel/rt_0454` rt 307: the 5-0-1's plane has pierce 6 x 1.25 + 3, not (6 + 3) x 1.25: the mutator list's order on a new sub-tower (P-PLANEPIERCE, off).
- _toplevel/rt_0099 rt 1202 (Sanctuary, Wizard 0-5-0, Phoenix 11221 made at 892): the Village 1-5-0's range reaches it (ATR 9999999 -> 10999999) and it flies on to
  point 178, 179; ours takes the closest point again (177) as at a first model change (P-PHXFIRSTMODEL). So it has had its target type before: some mutator between 892 and
  1201 that changes neither range nor rate. Ruled out: every support ours measures (none within reach until 1201), an earlier Phoenix (none), its own summoning turn.
- cov_late/cov_late_r107 rt 411 (Skywarden 0-1-5 under a Village 5-2-0): the bolt of 398 ends past 67.5 (6 frames x 11.25, the loaded maxDistance), those of 95 and 164
  past 78.75 (7, with the Village's +10% range, copied by a later mutator's TravelStraitSlowdownModel.Clone, P-SPEEDSLOWLIFE); ours always has 78.75. So the range mutator is
  the last of the list by 398. In between: the stacks of DamageBasedAttackSpeed (0, 3, dropped at 293, 9). Its range is 52.8 throughout. Not known: what re-orders the list.
- `_toplevel/rt_0454` rt 307: the 5-0-1's plane has pierce 6 x 1.25 + 3, not (6 + 3) x 1.25: the mutator list's order on a new sub-tower (written: P-JONESSLOT, sim-fixes-done.md).
- `_toplevel/rt_0121` rt 3: a Buccaneer 5-2-0's carrier planes shoot from rt 3 in the clone, from rt 78 in the game. rt_0542 and cov_pair_172
  have a clone-only pair of shots at rt 3 too (not traced, maybe the same). Sent to sim-heroes-maps.
- `cov_pairs/cov_pair_052` rt 2404: MOAB 641 (game 4825), popped by an Explosion of 51 while under Rubber to Gold, pays no GiveCashOnPop in the clone (0.1
  short); MOAB 615, hit by the same shot, pays. The effect is on it at 2403; not P-RAWGOLD. `RRBTD6_REC_POPS=1` prints a GOLDS line per such hit.
- `_toplevel/rt_0163` rt 157: a Ceramic just popped out of a MOAB steps 1.5365, not 0.9219, in its first frame: without Obyn's totem slow (x0.6),
  by the arithmetic of the steps. Sent to sim-heroes-maps.
- Exporter gap: tools/assets/build_game_data.py writes `nested_immunes` for Sharp / Shatter only; the Lightning Rod lacks Energy / Plasma.
- Filters listed only in ProjectileModel.filters do nothing in a hit check (P-SINGLEFREE). 323 projectile models have such filters, most of them
  FilterAllModel; with other filters: 20 "Explosion" (FilterInvisible), 19 "IceFragment", 12 + 2 Stomp, 13 Taunt, 7 "FireSplash", 2 "Explosion" (FilterMoab).
  Not checked against the clone or recordings.
- cov_pairs/cov_pair_110 rt 1740 (sim-types, 2026-12-24, parked): a Sentry behind the Condor turns to 106.07 for Yellow 4630, the clone's to 111.45;
  the bird's spot before its move doesn't explain it (tried as P-SNATCHBEHIND).

## P-SPEEDFIRST's order on a new sentry (sim-types, 2026-12-24)

rt_0593 rt 943 / 1149 (2 position frames): a 0.25 s sentry shot, made at 930 in a Skywarden 1-4-0's Thunder Charge (891), lives 15
frames, so the + 200 speed is on before the + 3 range. lg_24 rt 6319: the sentry 5503, made at 6310 in one used at 6291, has a 0.6 s
shot that lives 37, so range first. The rule takes "made after the ability = range first", right for lg_24 only. Same Skywarden tiers,
the Engineer newer in both. Not looked at: the villages (0-4-2 / 2-3-0), what the sentry's mutator list holds in each.
Ruled out (sim-combo2, 2026-12-24): the villages. Neither reaches its sentry (lg_24's is 75 away, range 48; ATR 50 then 53, no x 1.1), so both lists hold
only the two buffs, and an insert at len / 2 puts the later one first: the + 200 came after the + 3 in rt_0593 and before it in lg_24. Left: when
ActivateProjectileSpeedSupportZone gives it to a tower made 39 (rt_0593) or 19 (lg_24) frames after the ability.

## cmb0956: SOLVED 2026-12-25 (P-EATCLEANSED: the trap strips Fortified before it eats)

- **A bird's snatch and newer towers (2026-12-24, cov_late/cov_late_r150 rt 1018; Beast Handler, not fixed):** a Pouakai (tower 1112) takes ZOMGs 1891
  and 4618 in its Process and lets them go the next frame. The two phoenixes (sub-towers 1140 and 17047, made after it) fire that same frame at
  the bloon on the bird (-56.03, -45.72), the clone at its old spot (-59.12, -47.43): `fly_birds` runs after every tower. As P-BIRDLETSGO, but the
  snatch isn't known until the bird has moved.
- SOLVED (2026-12-27, P-FLAGBLANKID: Striker Jones beside it) cov_pair_176 rt 12: a Buccaneer 5-1-0 on End of the Road whose Flagship buff never comes on: its own weapons stay at 9 / 3 / 12 / 75
  frames and its plane at 11 / 60 / 90 (W lines), where 18 other recordings with a 5-x-x have 7 / 3 / 10 / 60 and 9 / 48 / 72 from the start. FlagshipAttackSpeedIncrease
  (58.2 @0x180f9cfa0 ff.) only leaves it off for a suspended ship; nothing in the recording says it is one. The clone gives the buff.
- OPEN (2026-12-24, sim-heroes) cov_pair_030 rt 1227: Etienne's drone has another destination for one frame (its velocity changes by the full 3.5 towards
  (0.75, 0.66)): Ceramic 3928 had just come onto the next path segment (162.2 / 7 = 23) and is pushed back off it the frame after, so First gives 3928 for that
  frame, over the wind-carried 3797 whose `wind_seg` the clone sorts first.

## Hand-over of the heroes / maps / Beast Handler / Village / Sub / Buccaneer leads (2026-12-24, sim-heroes)

First difference by roundTime, seen on builds of 2026-12-23/24 (batch claude/heroes-hand2); older frames may have moved. "?" = nothing known but the frame.

With a cause or a suspicion:
- cov_cash_04 rt 94902: an AcidSplash made in frame 94899 at (127.30, -0.35) lives 3 frames in the game, one more in the clone; its bottle 185698 expired at age 8
  beside a RubberSplash (185763) expiring in the same frame. The acid of 94803 (bottle's age 9) is right. Next step: a clone run with
  `RRBTD6_REC_AT=94890..94903`.
- rt_0099 (from sim-combo2) rt 1026, 1447, 2078: the Sub 1-5-0's Preemptive Strike blast ("Explosion", TargetDamage's end) has pierce 200, at rt 816 and in the data 100.
  Admiral Brickell 18, Village 1-5-0 and an Engineer 2-3-0 in the file; its abilities (Naval Tactics too) were first used at rt 891 / 990. Suspicion: a
  pierce buff of one of those, taken by the ability's own shot.
- cov_pair_010 rt 1800, cov_pair_087 rt 2157 (Rosalia): a BFB's collision circles go in and out of her range from frame to frame.
- P-TROJANNOEXTRA is on since 2026-12-24 (BloonWorthMutator.Mutate 58.2 @0x18153cd90). Left (build 1023b443c, data 148): cov_pair_047 rt 3482 (one shot
  120 up, 0.34 / 1.53 off in its first frame); cov_late_r107 rt 411; rt_0365 rt 230: the Trojan picks among 2 bloons (Next(1), Next(2)), ours among 3
  (RainbowRegrow 915, ZebraRegrow 816 = the pick, ZebraRegrow 1159 on Quad's path 1, segment 27): one is not visible from Benjamin in the game.
- cov_pair_047 rt 644, rt_0365 rt 230: Benjamin's Trojan. P-TROJANNOEXTRA (on, BloonWorthMutator.Mutate @0x18153cd90) moves cov_late_r107 46 -> 411.
- cov_pair_155: 4 position frames left. The Dartling 0-4-1's second Rocket Storm comes at 3592, ours at 3591: one mutator event of the Alchemist's brews (rt 1200 to 3379)
  counted differently by P-CDREFRAC's rounding; one recording can't say which.
- cov_pair_048 rt 1499: an instant shot (made at 1498, start (-74.22, 80.54)) has pierce 1 in the game, 8 in ours, and does no damage to a White. Thrower not known.
- cov_pair_173 rt 1361: Rosalia's grenade aims at its target again 4 frames after its retargeting hits (1360, 1365), 2 of 121 turns. Not in RetargetOnContact, not useDelay.
- cov_pair_030 rt 1227: the hover (`HM 834`) goes 0.044 elsewhere; how the game chose that point isn't known.
- cov_pair_053 rt 1149: Rosalia's First with range 99999 goes to BloonManager.GetTarget's off-track fallback from the tower's cell (18, 12). The game takes 11932 or 11716 (both at
  0.926), ours 9248, first in cell (26, 14), which it enters in that very step. GetBloonTarget 58.2 @0x1810b3ff0. Open: the cells the grid holds then, or the walk of such a
  range (CollisionGrid.GetInRange @0x182abfc50, MoveNext @0x182ac0880; 58-leads.md).
- cov_pair_146 rt 2781: the game takes Blue 11270 at 477.5, ours 3454. 100 matches with RRBTD6_CDREFRACTURN=1.
  171 needs data only (map.json's pivot, map_mechanics 33).
- cov_pair_047 rt 644, rt_0365 rt 230: Benjamin's Trojan. P-TROJANNOEXTRA (off, `RRBTD6_TROJANNOEXTRA=1`) moves cov_late_r107 46 -> 411 but the decompile doesn't show why.
- rt_0051 rt 216, rt_0282 rt 1299: the Village's ballista. rt_0288 rt 894, rt_0363 rt 1226, rt_0202 rt 1830: Dan D. Monke. rt_0443 rt 2601, rt_0226 rt 1074: Etienne.
- cmb0142 rt 231: Gyrfalcon. Birds too: rt_0399 rt 62, rt_0280 rt 59, rt_0682 rt 1007, rt_0317 rt 407, rt_0648 rt 199, cov_pair_048.
- Beast Handler: rt_0555 rt 1574, rt_0503 rt 59, rt_0147 rt 560, cov_pair_131 rt 786, rt_0110 rt 329, rt_0600 rt 2410; vis_look_t5_17 idle frame 20: the dragon in another pose and place.
- phayze_elite_t3 rt 1663 / 4374: Psi; rt_0329 rt 983 the same hero.
- cov_pair_208 rt 2268 (2 frames): a Monkey Sub 3-0-2's dart at BFB 12585 leaves with the sub turned about 3.4 degrees otherwise: another aim circle or a frame older.
- cov_pair_009: only the throw list differs (a MOAB Assassin used at 1849 and again at 1850 after Jones's Artillery Command); every position and bloon is equal.
- cov_pair_110 rt 1740: a sentry's shot aims at a bloon thrown back to the start of its layer in that very step. cov_pair_144 rt 1542: a Wizard 3-2-0's shot turns for
  Yellow 9309 a frame before its PT line has it, the step 9309 is popped (1 of 175 looks). cov_map_peninsula_r40 rt 7182: Ezili's Totem costs 10 lives in the game only.
- cov_map_coveredgarden_r40 rt 6394, its last difference: Churchill aims at a Blue (40840) popped at 6382. The game's dead target stays at -154.9, where it was
  at 6381, though its last B line has -154.35. (rt 94 to 5656: P-GALVZONESLOT, P-SHREDGALVPOS, P-SCRAPBETWEENBOLTS. Only the first slow of an id counts.)
- cov_pair_173 rt 1723 (2026-12-27, parked): the shot is Rosalia's EnergyProjectile 6507, which seeks nothing: Galvanized Ceramic 4408 turns it 0.3 of the way to its Target 5162 each
  frame. A Bloonscrapper takes both at 1721; the magnet still turns it at 1722, not at 1723 to 1725, and again from 1726. All that time it is 12.7 to 17.3 from 4408 (radius 30), the angle
  that IsTargetInSeekAngleRange asks is 61 (of 160), its Target valid, and Galvanized is listed. UpdatedModel only stores the model. So the behaviour's zone (+0x88) is empty for those
  three frames; why isn't known.
- cov_pair_186, its last difference (one frame, state only; every bloon and position is equal over 3,600): a Skywarden's Thunder Charge used at 3591 has the
  Bloonscrapper's shredHit projectile made again at 3592 (PO line; so too 891 / 892), ours is a frame later (P-BUFFREMAKE sees it in `buffs`). Only visible
  when the old one's pierce is spent (game 1, ours -166 at 3593).
- cov_map_peninsula_r40 rt 7182 (the only frame): the Totem's second use, 5400 frames after the first, comes a frame late: 0.0007 is left of its cooldown after 20
  brew landings and ends (P-CDREFRAC's roundings; the game's sum ends at 1 or less at 7181). No single one left out gives that.
- rt_0399 rt 125: a bird's first step 0.004 off.
- cov_pair_185 rt 3556: the falcon takes 42 bloons, ours a 43rd: a MOAB at the edge of its reach, by a circle turned with the family's rotation.
- cov_pair_000 rt 1792: Mermonkey 1-5-0's ability shots freeze for 4 layers in the first 0.8 s (made 913-949), then 3 as its model and 13 other recordings say; what adds one isn't found.
- cov_pair_196 rt 1193: after Biohack's shut-off the bird moves a frame before the towers shoot (1194); in 068, 085 and 161 both start together.
- cov_pair_048 rt 1500: the game's own fault: blast 15294 (made 1498) never expires, touches ~100 bloons every frame without hurting any, and goes only as the round ends (3436); ours is a normal blast. Leave it.
- cov_pair_108 rt 2165: a 5-1-0 Buccaneer's third plane, its target gone at 2162, looks for a new one a frame after ours (2165, not 2164), when Red 31590 is no longer picked.
- cov_pair_053 rt 1920: a Kinetic Charge sets off for a target a frame early (and to a slightly different spot).
- cov_pair_207 rt 3593: eight projectiles made at 3592, the frame after Ezili's (1422) Summon Lord Phoenix at 3591, stand at another spot: not looked at.
- cov_map_coveredgarden_r78 rt 5676 (after P-CYCLEFORWARD), cov_powers_0 rt 1214 (a Black missing, a weapon 1 throw at 1214 for 1217), cov_powers_3 rt 1305 (an Ace
  2-0-3's dart 0.005 off), cov_powers_4 rt 1699 (pierce 30 for 29): not looked at.

Off by default because nothing in the decompile was found for them; find their place first: P-KEPTEXPIRE, P-BIRDTHAWMOVE, P-BIRDCOPYTICK, P-CDREFRACTURN
P-KEPTEXPIRE, P-BIRDTHAWMOVE, P-BIRDCOPYTICK and P-TROJANNOEXTRA are proven and on since 2026-12-24 (`unproven-rules.md`); P-CDREFRACTURN is on since 2026-12-25 for a younger supporter
(`RRBTD6_<NAME>=1`).

?: cov_pair 003 rt 1243, 021 rt 1490, 085 rt 1074, 104 rt 1788, 122 rt 1134, 142 rt 1392, 161 rt 911 (Bfb 2403), 179, 210 rt 3174 (position); cov_late r113 rt 2704 / 2769 / 2892,
r188 rt 268 / 439 / 559, r200 rt 692 and a plane at 1671; rt_0051, 0070 rt 539, 0113 rt 2, 0119 rt 146, 0157 rt 1192, 0170 rt 245, 0235 rt 147, 0250 rt 2159, 0291 rt 2708, 0354 rt 71,
0361 rt 1673, 0384 rt 4562, 0393 rt 1031, 0416, 0486, 0509 rt 4433, 0526 rt 856, 0556 rt 3719, 0560 rt 359, 0598 rt 1245, 0605 rt 4980, 0659 rt 959, 0688 rt 908.
Not started: vis_heroes_1_l20 to 5_l20 (Mac set `visual`), the hero lines of `cov_bosses`, `mk_still_differ_137.txt`.
## sim-types: open leads at the end of 2026-12-24

First difference (roundTime) and suspicion. Seen on builds up to b2250a100 (before the merge with claude/heroes-hand), data 145p.

- cov_late/cov_late_r163, 440: Skywarden 2-0-5's Frozen Remains have pierce 12 in the game (6 x 1.5 + 3, brew), 9 in the clone. P-DESCMORE
  (heroes-hand) adds the 3; not replayed since.
- cov_late/cov_late_r135, 427: the Skywarden's burst shot at a DDT in Pat's Big Squeeze goes along his facing; P-INVULNTARGET as widened
  there should cover it, not replayed. Next: 515, ZomgFortified health 24824 against 24804; 656, three CeramicRegrowCamo too many in the clone.
- cov_late/cov_late_r141, 1172: a ZOMG with the Desperado's marks pays double (P-PSIKEEPMARK, not replayed alone). Next 1185, Pink against Rainbow.
- (SOLVED 2026-12-28, the recording matches in full on 6da9d36f0) cov_late/cov_late_r150, 1020: a bird's snatch and newer towers (the entry above). Next: 1051, ZOMG health 48683 against 48703; 1189, a ZOMG's place.
- _toplevel/rt_0064, 467: a stripped Ceramic with Bloonscrapper:Slow is carried by a Downdraft at half speed: P-WINDUNRAW
  (RRBTD6_WINDUNRAW=1), off by default until replayed. Next: 482 and 508, not looked into.
- _toplevel/rt_0531, 237: a Buccaneer 0-2-5's throw is missing in the clone (his weapon 1: 10 throws against 9). Beasts and boats, not types.
- cov_pointer/cov_pointer_11: newly matched with the rules of 2870b2605; look here first if it differs again after a merge.
- cov_pair_164, 1227: Bfb health 346 against 348. rt_0665, 1117: Sauda's Leaping Sword (lv 12: 3, + 3 on a stunned one) does 3 to Black 16049, then 6 to
  Zebras 16625 and 16645, all under the Mortar 5-1-0's Stun:Shockwave, which Black and Zebra tags prevent. SlowMutator.Mutate (58.2 @0x18154c560) writes
  didMutatorAffectBloon (+0x91) on the mutator object, and SaudaAfflictionDamageModifier.GetDamageAdditive (@0x180ffe880) reads it there. SlowModel.get_Mutator
  (@0x18154c000) makes one mutator and keeps it (+0x78), so the bloons it hit share it (INFERRED that Slow.Collide adds that very object), and the flag is the last Mutate's of any of them: the Black's Green children turn it on. Ours keeps it
  per bloon (`affl_snap`: mult != 1), 3 each. Not built; it needs every UpdatedModel of a carrier in order.
- cov_map_coveredgarden_r78, 4930: a last-digit position difference; bloons differ from 5676.
- cov_map_floodedvalley_r78, 44: Silas's immunity-removal draw is missing in the clone.
- cov_pair_164, 1227: Bfb health 346 against 348. rt_0665, 1117: see its own entry (2026-12-26).
- cov_bosses blastapopoulos_elite_t4 146 and phayze_elite_t4 358: not explained. vortex_t5, bloonarius_t4, dreadbloon_t4: not looked at.
- P-ROTSQUEEZE and P-AIMBIRDDROP fixed nothing on their own targets when replayed: candidates for off by default.
### Leads from the rt_ sweep (sim-combo2, 2026-12-24, parked)
- rt_0070 rt 539 (Beast Handler 0-0-1, Covered Garden): the grab's order (3221, 3231, 2488; 2511 left) fits only if the bird's target was Red 2488 at
  384.98; ours goes for Red 3221 at 392.41. BloonManager.GetTargets (58.2 @0x18130b070) sorts by segment point as ours does. Look at bird_target.
- (Solved 2026-12-26: P-WLZONENEXT on, P-LASHFILED.) rt_0588 rt 2405 (Skywarden 3-0-2): the lash's Wind on copies 20504 / 20516, each with several BlackResist, waits a frame (P-WLNESTED) until the next
  BlackResist goes on; ours pushes them the frame they are made.
- rt_0147 rt 614: a Mermonkey 2-0-3's projectile hits a lash-carried Ceramic that goes that frame, one pierce draw more in the game.
- rt_0127: Dan D. Monke's net trap spots are remade at 1777 after a teleport during Transform and at 2690, 14 frames after the one at 2676; ours at
  1778, wrongly 1792, and not at 2691.
- rt_0237 rt 823: the bird takes 17 in the game, 19 in ours.

- rt_0365 rt 1074 (2026-12-24, parked): Mermonkey 523 (transformed by the Alchemist 0-5-0, a shot every 2 frames) fires at 1070, 1072 and here at
  1074 at PinkRegrow 23008; the game's doesn't, and its `AT` line stays the stale `22990 0` from 1073 to 1079, though a ready Attack that finds
  nothing shows `-1` (1066). Not the position (it fires at the same spot at 1016), nor the range. The newer Alchemist 547 takes 23008 that frame.
  Explained 2026-12-26: Biohack's shut-off, P-SHUTOFFBEFORE.
- rt_0379 rt 3039 (2026-12-24, parked): Green 40246, copied at 3034 from held 40081 ([Slow 3, Slow 20, zone Slow -1, chipping]), is
  [Slow 21, zone -1, Wind, Slow 4] and keeps its x0.5 as the 4 runs out; ours goes to the zone's x0.75, so ours has the two timed ones the other way
  round ([4, 21], the zone behind the 4 only, P-ZONEAHEAD). Suspect: the parent's own slot (P-CHIPSLOT / P-ZONELATEORDER) when 21 is put on; the
  copying itself (`copy_order`, sorted_slot) gives the game's order from the game's parent list.
- rt_0384 rt 4562 (2026-12-24, parked): DanDMonke's Magic Barrier goes off 722 frames after the last one (3841), over a round change, its barriers
  gone since 4140; 26 of the 27 other such casts with a Transform and a round change in between take 721 (720 without the round change), as ours. Ruled
  out: the old barriers' objects taken up by another shot (PO / XO addresses, none), the morph costing Magic Barrier a count (P-MORPHKEPTCD holds).

- rt_0682 rt 2684 (parked 2026-12-24): Beast Handler 1-0-4's Gyrfalcon grabs PurpleCamo 8171 (Ezili's Heartstopper on it) and it becomes Green: 3 damage, ours 2 (Yellow).
  The two Purples it grabs at 2926 take 2 in the game as well. No other projectile hit in that frame; what adds the one is open.
- rt_0336 rt 876 (Ancient Portal, parked 2026-12-24): Corvus's resting Spirit sets off along -29.449 degrees, exactly at (97.84932, -70.19986): Red 10909 where it was
  at 875 (or Red 9381 after its move at 876, the same spot). Ours goes for Pink 11310 (320.73, before its move). At 875 the order is Pink 12074 321.04, Pink 11310 320.73, Red 9876
  319.16, Red 10909 319.01; 11310 goes through the portal at 876 (0.97 of the next path), 12074 is gone from this path as well. So the game leaves out the two that change path
  that frame, and prefers 10909 to 9876 (segment list order?).

### sim-types, 2026-12-24: update58 leads looked at and left
- update58/lg_23 rt 794: Skywarden-101 (691), 10 attack-speed stacks (x1.5) as two Alchemists' Total Transformation (0-5-2, 0-5-0) comes at 792 under
  a Skywarden 2-5-0's Thunder (used 594): the form fires at the plain 0.03 (missed + 0.111 a shot), the clone's at 0.02 (P-MORPHKEEPRAGE, from
  rt_0421, where a x1.75 stays on the form; no Thunder there). DamageBasedAttackSpeed's mutator has priority 1 (CreateMutators 58.2 @0x1810450b0),
  the morph's the model's (MorphMutator..ctor @0x1815e3d00). Ruled out: the stacks weren't lost before (W rate 62 till 792); with equal priorities and
  a new one put in before the probed middle, the stack's stays last whatever Thunder adds, so its place in the list alone doesn't explain it.
- update58/rt_0024 rt 413 (Druid 1-5-0's zones): copies 4571 and 4582 with the Medium zone's mutator take one more damage in the frame the Ceramic
  pops; the clone's Close tick is left at -1e9 where the game's had ticked. DBGDOT=1.
- update58/rt_0003 rt 6 (Sanctuary's moving platform): projectile 772 of an Alchemist 2-0-3 starts at (29.31, 99.91) rot 116.71, the clone's at
  (28.52, 97.53) rot 130.65: aimed from another spot of the platform.
- rt_0012 rt 253: two Lingers swap places in the list. RedRegrow 1748 (blown, solver put on before the Wind) and 1757 (not blown,
  solver put on one place earlier) die of the same step's ticks; the game ticks 1757 first (its DamageOverTime is older), the
  clone deals a blown bloon's older ticks (`expiry_dots`) before every unblown one's (`deal_dots`). To be right both kinds need
  one list in `seq` order, each dealt after its own bloon's Process where that comes first.

- **update58/lg_14 rt 8966** (sim-types, 2026-12-24): a raptor takes Pinks 27715, 27752 and 27760; Yellow 25104, on the same segment (693-700) and
  before them in the path's list, is left. Ruled out: another bird's target, offTrackCount, the Gyrfalcon mutator, a different segment. The clone
  takes 25104 in 27760's place.
- **cov_late_r163 rt 1260** (2026-12-24): the Ice Monkey 0-1-5's "CryoIce:Regular:Freeze" goes on with 3 layers up to rt 681 and with 4 from 1163 on
  (M lines; same 105 frames), so Black 37250 stays frozen in the game. What adds the layer is not known (FreezeModifierForTags has extraFreezeLayers).
### Desperado's bounty hunter toggle: BUILT 2026-12-28 (P-BOUNTYHUNTER, `RRBTD6_NO_BOUNTYHUNTER`; no recording has it on yet)

The exact rule, 58.2:
- `prioritiseMarked` is off at Initialise @0x181112a80 and flipped by OnTsmThemeAction "SetBountyHunterToggleOn" @0x181112f90.
- SortTarget @0x1811131a0: 1000 for a camo bloon with the camo toggle on + 10000 for one with a DesperadoMarkModel with this one on; Strong's
  @0x181112760 adds the bloon's danger. MaxOrDefaultBy over Attack.GetVisibleTargets in the mode's order: the first with the highest key.
- The button (UpdateCanTargetMarked @0x181113250) is there with canTargetMarked of the tower's own TargetDesperadoModel (x-4-x, x-5-x), or of ANY other
  Desperado's: it takes Model.GetDescendant<TargetDesperadoModel> of every other tower with base id "Desperado" and asks nothing about this one's tiers
  (corrected 2026-12-28: the note of 12-24 had path 2 at tier 2 or 3 only; that is the BountyHunterZone mutator, Mutate @0x181559990, which sets the same
  flag on those tiers' models). So a 0-0-0 beside an x-4-x or x-5-x has the button too. Worked out again when a Desperado is made, upgraded or gone
  (@0x181112e20, @0x181112f10, @0x181112e90); with none left prioritiseMarked goes off as well.
- NOT IN OURS, a quirk after a sale (read 2026-12-28, 58.2): with the only x-4-x sold, others can keep the button (and the priority) for a while. TowerManager.DestroyTower
  @0x180e20150 raises OnTowerDestroyed before RootObject.Destroy, so a Desperado below path 2 tier 2 still finds a 0-2-0 whose model carries the zone's mutator, and keeps it;
  then Support.OnDestroy @0x1810cffd0 (set_Mutator @0x1810d03d0) takes the mutator off tower by tower, and each one's UpdatedModel @0x1811135d0 still finds the later ones, so only the
  last loses the button. The rest keep it until their model changes again (any buff coming or going) or, below tier 2, until a Desperado is made, upgraded or gone. Ours takes it off
  all of them at once: to copy it, every UpdatedModel of a tower must be known (`model_gen` counts brews only). Recording 3 below would show it.
- In ours: `Tower.marked_prio`, `Game::can_target_marked` / `set_marked_prio`, `TowerChange::MarkedPriority`, the save's `marked_prio`, SimRecorder's tower
  key `"marked": true` (writes `# marked k`).
- Built already: the camo toggle did nothing for a Desperado either (P-DESPERADOCAMO, `RRBTD6_NO_DESPERADOCAMO`).

### The Sniper Paragon's target mode for other Snipers: BUILT 2026-12-28 (P-SNIPERPARAGONTARGET, `RRBTD6_NO_SNIPERPARAGONTARGET`; recordings sniper_paragon_target_close / _strong match)
- The Paragon's TargetSupplierSupport (mutatorId SniperParagonElite) works as P-ELITESUPPORT does, but the mode it adds to every Sniper is TargetSniperParagonTargeting
  (58.2 GetTargets @0x18112e430). On its first search it looks through the towers for a Paragon (isTargetTowerParagon) with base id SniperMonkey and keeps it, then that
  tower's Attack whose model name contains "SniperParagonAttack"; from then on its targets are that Attack's own (Attack.GetTargets), in the Paragon's order and mode. No Paragon: no targets.
- OnSwitchedTo @0x18112ea80 puts a unique, endless SniperParagonTargetingMutator on the Sniper, OnSwitchedFrom @0x18112ea20 takes it off. Its Mutate @0x18112b7e0: TowerModel.ignoreBlockers = true
  and the FilterInvisible models' isActive = false, so the Sniper sees camo while on this mode.
- The Paragon gone: UpdateTargetType (@0x180d17460) puts the Sniper back on First, as with Elite.
- TowerModel.ignoreBlockers only makes Tower.UpdatedModel (@0x180d17cb0) fill the throw cache again: the Sniper's own shot still meets blockers as before.
- The panel's text is TT_SniperParagonElite (GetName @0x18112e400). Neither this mode nor Elite goes to a Paragon (Support.Filter @0x1810cfab0, Tower.AddMutator @0x180d084c0).

#### Recordings that would prove both (2026-12-28; nine scenarios written in tools/mod/scenarios, none recorded yet)
SimRecorder and the replay can now change a tower's mode or press the bounty hunter button during a recording (tower key `sets`: `[{"frame", "target", "marked"}]`, lines `# set`).
1. `bounty_040_first`, `_last`, `_close`, `_strong`: a 0-4-0 with the button on, round 50 on; `bounty_040_first_camo` with the camo toggle as well.
2. `bounty_040_beside`: a 0-2-0 and a 0-0-0 beside it with their buttons pressed at frame 30 (that the 0-0-0 has one at all is the claim to check).
3. `bounty_040_sold`: the same and a 0-3-0, the 0-4-0 sold at 1200: who keeps the priority, and for how long (the quirk above, not in ours).
4. `sniper_paragon_target_strong`, `_close`: a Sniper Paragon made at 60, a 0-0-0 and a 2-0-5 far away on its target from 120, the Paragon's own mode changed at 1500, round 63 on.
Not covered by these: the Paragon gone, and a map with line of sight blockers.
### Skywarden 0-1-5's slowing shots under a village (2026-12-24, claude/sim-knowledge, not solved)
- cov_late/cov_late_r107, Skywarden 0-1-5 at (0, 104), Village 5-2-0: shots made at rt 101 and 170 go 78.75 (7 frames x 11.25, the village's x1.1), every one from
  404 to the end 67.5 (6 x 11.25), whatever the attack-speed stacks are then. So it is NOT "stacks up or down". Ours keeps 78.75 (`runtime_copy` in game.rs).
- Known: each DamageBasedAttackSpeed RateMutator (0 stacks too) clones the model (Mutate @0x18104e340 always returns 1), and UpdateRate (@0x181045880) takes the
  old one off and puts the new one on. Only a clone made AFTER the range mutator's gives the longer reach, so the list order must change between 267 and 404
  (the stacks run out at 293). Remove and re-add alone gives the same place each time: some other mutator must come or go. Not found which.
## SOLVED (2026-12-29, P-ZONESPAWNREUSED): a new bloon popped by Carpet of Spikes in the frame it is made (cov_boss_dreadbloon_elite_t4 rt 2697)

- The Spike Factory Paragon's CarpetSpikes burn normally pops a new Purple the frame after it is made. In recording frame 2698 three bloons are made
  (path list `L`: 8994, 9002, 9010) and Purple 8994 is popped at once (cash + 0.3), 9002 and 9010 are not. Ours pops it a frame later.
- 2698 is a list flush frame (every 60: 2578, 2638, 2698); no bloons were made in the two before. One sample only, no rule made.
- Same recording: the zone remade at 2878 (cov-bosses-first-differences.md) is the next difference, so this alone does not make it match.

## PARKED (2026-12-24): vine mutators drop for one frame at some Druid Paragon rate changes (cov_boss_lych_t3 rt 225)

The BFB's SpiritOfTheForestFar / Medium go at 225 and are back at 226 with a fresh, immediate tick, which pops it. It is the frame DamageBasedAttackSpeed
changes the paragon's rate (352 -> 335). Also at 484, 512, 833 and cov_boss_lych_t4 263, but not at the other rate changes with a bloon in the vines (lych_t3
383, 686, 982, 1185, ...; lych_elite_t5; vortex_t4). Ruled out: SpiritOfTheForest / DamageOverTimeZone.UpdatedModel (58.2 @0x1810c7240, @0x181046770, they only
store the model), DamageOverTimeZone.FilterBloon (@0x1810462c0: camo, stun), the range, the bloon's distance and the time since its last tick.
Likely P-ZONETOWERFIELD's mechanism (`zones_turbo`): each stack's mutator keeps one copy of the tower model (BehaviorMutator.MutateFromCache @0x1812703c0), made
at its first use, and the zone is made again when the copy's DamageOverTimeModel.tower differs. That alone gives 225, 383 and 512 (stack 1 first used at 132, stack 2 at
136, before any bloon had entered at 181) but not 484 and 833; the paragon's tower-count mutator (a new DruidParagonTree before 833) may renew the copies.

## PARKED (2026-12-24): a Boomerang 5-0-2's glaive bounces twice in a frame at a boss (cov_boss_vortex_t2 rt 1094, 1158)

At age 36 a delayed bounce falls due in the frame ClearHitBloons (0.6 s) empties the hit list. The glaive steps toward Zebra 5918 as ours does, but ends the frame aimed
at the Vortex it is inside, from where it is after the step (D -0.25016 -0.96820, PT 445). Shots 5477 and 6587, both at age 36. A 5-0-1's glaives in the same case beside
ordinary MOABs bounce once (cov_pairs/cov_pair_009 rt 2068: 15743, inside MoabFortified 15698; also rt 2020, 2356). Not in RetargetOnContact.Collide / Process / Retarget
(58.2 @0x180ffde40, @0x180ffdf80, @0x180ffdfe0) nor ClearHitBloons.Process (@0x180fc25a0), which retargets nothing.
- rt_0421 rt 2200 (1 frame, 0.0005 off): dart 27009 pops its Target Black 26084 and looks again (26102) in the same step. The game moves it by
  -0.009205 in x (its step before: -0.009231), ours by -0.008697, the direction it had at 2199 (D -0.0026089). Neither its old nor its new direction gives
  the game's step; ruled out: a plain turn at the dead Black's last spot. Perhaps the Galvanized turn (P-GALVLATE) between the two.

## rt_0549 rt 663: a Skywarden 5-1-0's bolts under a Village end at 90, not 101.25 (sim-combo2, 2026-12-25)

All five bolts that hit nothing (made at 653, 668, 684, 700, 2937) live 10 frames, 86.25 far, so their maxDistance is the loaded 90 = 8 x 11.25;
the clone's go 11 (9 x 11.25, `runtime_copy`: the Village 0-2-4 beside it, ATR 63.8 = 58 x 1.1). sky_205_village_r102 rt 601 has the opposite,
97.5 = 13 x 7.5, with a 1-0-2. Ruled out: the DamageBasedAttackSpeed mutator only being there with stacks (UpdateRate 58.2 @0x181045880 and
CreateMutators @0x1810450b0: one from 0 stacks on, priority 1). By the list order (insert at len / 2) the range mutator should have others
after it in both. Not looked at: the priority of each Village support's mutator, a 4-x-0 / 5-x-0 Skywarden beside other Villages.

## rt_0699 rt 3839: a Wizard 3-0-0's bolt turns faster than its turn rate for two frames (sim-combo2, 2026-12-25)

Shot 29367 (360 a second, 6 degrees a frame) loses its Target 22518, which leaks, and takes 27367 on its look of 3839, as the clone does. Its
direction (D lines) and its steps (P lines): 41.22 at 3838, moved at 32.97, 26.98 at 3839, moved at 15.79, 9.79 at 3840, then straight on. So the
6 of TrackTarget each frame and 8.25 / 11.19 more ahead of the move, from something else. The clone moves at 41.22 and turns by 6. Not found: what
turns it (beside a Skywarden 0-3-2, 27 away, and a Monkey Ace 0-1-2's planes).


## rt_0450 rt 2100 and rt_0110 rt 329 (sim-combo2, 2026-12-25)
- rt_0450 rt 2100, cause known: the Skywarden 0-2-4's Explosion (5 pierce + 1 per 10 units flown, 39.6 here) under its own StatePoppedBasedPierce (x 1.5)
  and Ezili's totem (+ 1, in reach since 2090): the game has (5 x 1.5 + 1) + 3 = 11.5, ours (5 + 1) x 1.5 + 3 = 12. The tower's mutator list decides
  (a new one goes in at len / 2, P-RANGEORDER); pierce has no such order yet, `pierce_x` always comes after `pierce_add`.
- rt_0110 rt 329: the Druid 2-1-0's lightning pops GreenRegrow 1324 at (-86.0, 77.57) in ours, not in the game (cash + 0.6). The recording has no HP
  lines for lightning, so which bloon the game's chain took instead isn't known.

- OPEN (2026-12-25, heroes) rt_0416 rt 3295: MissileExplosion 13747 hits three Blues with PsiBloonMutator and spends no pierce on them (40 -> 40, H lines), spends 1 on
  each without it, and hits the three again the next frame at health 0. The clone spends it the other way round (39 left, the game 35).
- OPEN (2026-12-25) rt_0593 rt 958 and 1163: shots of a sentry made during Thunder Charge live 15 frames, the clone's 16: the Skywarden's + 3 range divides by 500
  there, not 300 (P-SPEEDFIRST's exception for a tower made since the ability, from lg_24 rt 6319, 37 frames, goes the other way). Both sentries stand in the same
  four supports of the Skywarden; rt_0593's also fires 1.5 times as fast (W rate 38, as under Call to Arms). The order in the sentry's own mutator list decides
  (SortedListLite.Add @0x1825c0700 puts each at len / 2), so the number on it before the range one matters; which go on first isn't known.
- OPEN (2026-12-25) rt_0497 rt 1080: a Bloonscrapper 0-0-3's delayed shot leaves from where the hover is after that frame's move; to rt 943, and in every other 0-0-3
  recording looked at (rt_0607, rt_0687, rt_0153, scrapper_003 with 3 to 7 pauses each), from before it. It stays so to about 2754. Between the two throws the attack only
  waits (943 to 1074); a pause (SetMainAttackPaused @0x18102cea0, RootObject.set_PauseCount @0x181281ad0) doesn't move it in the process list.
- Heroes: rt_0219 rt 2769 (DanDMonke's Collidable starts a hair off), rt_0285 rt 1298 (Rosalia's grenade in flight).
- Heroes: rt_0344 rt 2516 (Obyn's Brambles), rt_0564 rt 1598 (DanDMonke's TransformAbility at 1596, a LightningSpawner at 0, 0). Beast Handler: rt_0166 rt 1751 (a beast
  grabs Blue 23349 in the clone, not in the game).

## PARKED (2026-12-24): Ezili's totem list is shuffled again two frames after Paragons are made (cov_boss_blastapopoulos_t4 rt 12)

The Ninja (657) and Sniper (763) become Paragons at rt 10 / 11; at rt 12 the game shuffles the 40 points of Ezili 20's AttackModel_TotemSpawner_ again, ours not before
rt 1828 (when camo first reaches her). The random sequence is out of step from there. Ruled out: a late support (NinjaParagonVisibility reaches every tower at step 12 in
ours too), her camo filters (all six FilterInvisibleModel have isActive false), the Sniper Paragon's TargetSupplierSupport (Sniper Monkeys only). Not known: which mutator
makes the game build her model again.

## OPEN (2026-12-25): cov_bosses, looked at and not settled
- bloonarius_t4 rt 362: a shot of pierce 4 (20447, from (-82.4, 32.1), life begun at 355) passes over a hundred Zebras a frame without a hit, then takes three of
  them (11328, 11436 and one more) in 362; ours takes one. Which of the crowd it may hit isn't known (lineage or the grid's order).
- vortex_t2 rt 1094 / 1158 (Boomerang 5-0-2) as above; lych_t2 rt 1188, vortex_t3 after 404: only the first differences read.
- dreadbloon_t4 rt 1310 (Sniper Paragon, for its owner): Shrapnel 59110 of the batch made at 1298 draws another "Random" target. TrackTargetAfterDelay.Initialise seeds
  its System.Random with emmisionIndex + time, and the index is the pooled object's old one (`pool_emit`), so ours has another object from the pool there.

- cov_boss_dreadbloon_t4 cash 1560 (2026-12-25, not solved): the game earns 9.50 more in that one step, twice a Ceramic's 95 layers at 0.05, and never
  again until 3475. Eight Ceramics go in that step in both (71343, 71352 to tower 1; 71151, 71160 to the Super Monkey 0-1-5; four to 4866), ours pays 8,
  the game 10. 71151 and 71160 are special only in that two more darts of the same Super Monkey (69681, 69670) hit them once dead, pierce kept. Ruled
  out: DesperadoCashGain or any other mutator on them (BM lines empty), dead hits as such (365 in this recording, Purples hit dead by two to four
  darts at 796-804, 70185 at 1547: no cash apart).
- cov_boss_bloonarius_t3 1691 (2026-12-25): the Bomb Shooter-owned homing shot 22633 (made 1536) takes Pink 24170 as new Target in the step its own
  CarpetSpikes burn destroys it; ours has no Target. P-DOTKILLLATE/P-LATEKILLSEEK should give it, but in ours the burn isn't what takes it: DBGDOTGONE is silent for it, it goes between the throws and the shots' looks.
## Etienne's drones, still open (2026-12-25)

cmb0483 rt 1529 (P-DOTYOUNGTURN, off); cov_pair_030 rt 419; cov_mode_deflation_1 rt 842 (targets on a segment boundary); rt_0226 rt 1074;
rt_0336 rt 876; cmb3726 rt 2526; cmb1848 rt 1404 (the Gyrfalcon's idle draw comes before the drones'); rt_0074 rt 3674; lg_46 rt 3158;
ch_census_heroes rt 178; cmb0290 rt 1 (a plane's place at the start).
- cmb0290 rt 1814 (Geared, 2026-12-26): the gear's first turn carries all eight of Etienne's drones, resting or not, 0.1875 degrees a frame about (0, 18.75); ours
  leaves them. Those of rt 992 as well, so it isn't the save's grounding (AirUnit.LateSetSaveMetaData, RosaliaMovement.EndJump are the callers found of
  Map.TryToGroundAirUnit @0x1812a02b0). DroneSupport.SpawnDrones @0x18104b2f0 makes them on Etienne's area; what turns the air unit is not found (HeliMovement,
  DroneIdle and AirUnit have no reposition handler). P-DRONEAREA, off by default (RRBTD6_DRONEAREA=1). The only recording found with Etienne on moving ground.
- cov_pair_086 rt 2169: a resting shot at the Ice Monkey's spot (-52, 18) sets off a frame later than ours. Not looked into. cov_pair_186 rt 3062: a shot's place, same.
- rt_0641: "pierce 9999998 vs 50" is the comparison's own: a grapple hook, not in our shot list, stands on an explosion's spot. First real difference rt 2895.
- rt_0451 rt 825 (cash last digits only, 866.600014567 vs 866.600008845): ten Blacks' Mortar burns (DamageOverTime, made at 750) and one shot in one frame; appliedCash is an f32 sum, so
  the order counts. The game's burns go 11865, 12078, 11622, 12110, 11847 .. (when they were made), ours in list order. P-LTPAYORDER sorts only a Lightning's. Not done.
- rt_0383 rt 2078 (2026-12-25; Druid; explained by P-STRIPTWINDUE, replay pending): Druids 1-5-0 and 2-5-0, Moabs 24839 (1 hp) and 24849 (4 hp), both in the middle zone (its DoT last ticked at 2072), are popped by a vine's 5
  damage at the middle zone's edge and stand 6.6 further on, out of it, in the next frame. The first child has 5 hp at once, not 10, for both (so no overflow; the three copies have 10 and take their first
  tick, 5, a frame later): one more middle tick (1 + 4 on a Ceramic) at the pop. 24859 at 2081 the same. Also cash in its last digits from 1012. Not looked at: whether the exit or a re-entry ticks.
- rt_0328 rt 1201 (Heroes): Obyn's shot 6115 leaves from another spot than ours with the same two draws: game (5.55, -0.55) from him, ours (4.80, 0.17). rt_0173 rt 3866 (Heroes): Etienne's drone shot 0.19 off.
- rt_0415 rt 3615 (2026-12-25, past P-ZEROSTATE): what a bloon's Process makes and what a projectile's makes in one frame come in creation order of their makers (process list 58.2 @0x181280dc0); the clone makes all the bloons' first. Mortar shell 64959 (made 3585) leaves its Explosion 65753 before the DestructiveResonances 65767 to 65781 of Psi's holds on the younger Greens 65478 on, so it takes four Blues at 3616 that the resonances would else take. Needs the frame's new projectiles sorted by their maker's `cseq`.
- rt_0602 rt 2621 (Druid 0-5-1, SpiritOfTheForest): seven Reds 179.84 away get the far zone's DamageOverTime at 2620, ours at 2621. The ring's sum (55 + 0.05 a frame, f32) passes 186 at 2620 in both; ours lets the zones see it the frame after (P-UPGRADEZONE's order, zones made inside Initialise). INFERRED, not proven: by then this Druid's zones were made again (UpdatedModel) and so run after the spirit's own Process. Candidate: P-ZONESTAMP's idea for plain towers (brew on at 1, acid at 481, first bloon in at 589: the tower's models were copied before the zone model got the tower's id). No frame between 589 and 2620 shows a reset lastTick, so the frame it happened is open.
- _toplevel/rt_0246 rt 3441 (2026-12-25, Engineers 4-0-2 and 1-0-5, Village 2-0-5): two Stun:Weak live side by side on one bloon; ours keeps one. Rainbow 46817
  (BM `Stun:Weak:58`) hit at 3382: "M add layers 2 before 58 after 60, deplete 1", then `[59, 57]` (new one ahead, old one kept, as its charge isn't
  empty); its sibling 46948, copied from 44963 at 3381, has `[58, 60]`. At 3396 a nail with layers 3 hits both ("before 46 after 46" / "before 44 after 44",
  deplete 2): 46817 is left with 43 (the older), 46948 with 59 (a fresh 60). Ours has one of 46 on both and gives both 59. Look at `unique` in the
  effects' add (P-PINMODEL, P-PINMUTR): the old one goes only when its charge is empty. Not solved: which of the two the third nail refreshes.
- _toplevel/rt_0549 rt 663 (2026-12-25; 11 position frames, all else matches): the slowing shot of a Skywarden 5-1-0 (rage on, 2 Villages near by the header, range 63.8)
  ends past 90, not past 9 frames x 11.25 = 101.25 as the clone has it under a Village's range (sky_open/sky_205_village_r102 rt 601: 97.5, Village 0-2-0). Each
  mutator clones the model (TravelStraitSlowdownModel.Clone 58.2 @0x181550320 works maxDistance out again), so it depends on whether one comes behind the
  range mutator in the tower's list. The rage's has priority 1 (DamageBasedAttackSpeed.CreateMutators @0x1810450b0). Wanted: a recording with the towers' mutator lists.

- **cov_pairs/cov_pair_194 rt 1230**: the same as cov_pair_048 below: sub-tower 876 (at (-62.49, -59.24)) throws shot 10696 at 1229; it stays at (-88.33, -80) with pierce 1,
  touches bloons nearly every frame without hurting any, and goes at 2617. Its object was a `Projectile` before (1116 to 1143). Both look like a reused shot object of the game; leave.
- **cov_pairs/cov_pair_048 rt 1499**: a sub-tower's shot (tower 1191 at (-74.22, 84.58), range 20; shot 15294, made at 1498) meets its bloon, does nothing to it and
  loses no pierce, then stays at (-49.6, 75.4) to at least rt 3256, touching bloons every frame. Its earlier shots (522, 582, 642, 733, 1154) made their Splash in the frame
  they were made; ours does so at 1499 too. No cause found; perhaps a game glitch of a reused shot object (last used at 1210 as a ProjectileDowndraft). Not proven.
- **x_stack_skywarden rt 1179** (four Skywardens 5-0-0, each under three of the others' range supports): shot 12323 of the fourth (thrown 1146) ends at
  distance 90 = 12 frames x 7.5, ours at 97.5 = 13. 1736 of the second (thrown 114) does go 97.5, and so does sky_205_village_r102's of 568. The end is
  the last TravelStraitSlowdownModel.Clone's lifespan, so it hangs on where the rage's mutator (re-made at each change of stacks,
  DamageBasedAttackSpeed.UpdateRate 58.2 @0x181045880) stands among the equal range mutators: with it in the middle only two of the three
  count (12.4 -> 12 frames). Why the second tower's differs isn't known; towers' mutator lists aren't in the recordings.
- **x_chain_skywarden rt 553**: the first real difference is the throw at 547: the game aims 111.104 at the Moab (ours 111.653), 108.628 at 552 (ours
  108.796); the throw at 537 agrees. Neither of the Moab's two circles at its rotation of this or the neighbouring frames gives those angles. (2026-12-27: ours
  aims at the first circle, 6.3 at 112.2 degrees from the Moab's spot of the frame before; its headings were 103.9 at 547, 105.9, 108.0, 110.7, 113.2 before that. On the straight, from 562 on,
  nothing differs. So the question is how old a rotation the aim takes on a bend; the thrower's side offset of about 5.4 is in the recorded angle.)
- Heroes' own shots, not looked into further: rt_0232 rt 4964 (Corvus: a shot 36 frames too long), cov_pair_017 rt 2926 (Etienne's UCAV missiles hit a
  Blue that an older shot pops first in the game), cov_pair_114 rt 2897 (a throw of DanDMonke's missing). rt_0603 rt 3200: a Druid x-x-5's spirit.
- **_toplevel/rt_0143 rt 501** (CastleRevenge): shot 3756 of the Skywarden 3-1-0 (MainWeapon, no TrackTarget; made at 498, pierce 2 left) turns 43 degrees at (-37.37, -73.72), away from
  every bloon, and is destroyed by CollisionChecker.Process (+0x43b) in the next frame without a hit. No random draw differs up to there. Ours flies on. Not explained.
- **cov_pairs/cov_pair_185 rt 3556**: the Pouakai's grab (radius 45 round (-12.93, 13.71)) takes MOAB 10025 in ours by 0.088 of its second circle, not in the game. That needs a shared circle rotation of 272.77 or
  less; ours is 13902's 273.26, last moved. A frame earlier it was about 272. Not explained.
- (Solved 2026-12-26: P-CHIMPSNOBONUS.) **_toplevel/rt_0554 rt 2261** (Clicks = CHIMPS money rules; Buccaneers 2-0-4 and 2-0-5, 2026-12-25): the round ends with 153.5 in the game, 173.5 in ours. The 20 is the
  Favored Trades' share of the Trade Empire's bonus, which ChimpsModModel.Mutate (58.2 @0x181483230) does not seem to zero: only one 4-byte 0 at +0x48 (cashPerRoundPerMechantship),
  none at +0x4c. UpdateMutators @0x1810e5f60, the mutator's Mutate @0x1810e4950 (cashPerRound += cashBonus) and OnRoundComplete @0x1810a6c60 as modelled. The first recording of
  this case. Everything else in it matches. The address above is not 58.2's; the 58.2 one (@0x18147c990) does the same.
  2026-12-26 (sim-modes), ruled out in 58.2: the two counts (<UpdateMutators>b__9_2 @0x1810ea620 tier 4 x +0x4c cashPerRoundPerFavouredTrades, b__9_3 @0x1810ea670 tier 3 x +0x48);
  the behaviour's model (UpdatedModel @0x1810a6f60 does write +0x68, which OnRoundComplete reads; Ghidra leaves that out, the raw code has it). Not looked at: the simulation behaviours
  AddCash (@0x180c00ce0) runs over the amount (cash type 0, source 1), and whether CHIMPS's mod is put on a tower's model once more after its mutators.
- update58/rt_0044 (2026-12-26, sim-modes; past rt 3 with P-STARTPLANEFLIES): Corvus level 5, no Attunement yet. The Spirit's body 6771 (made 658) goes at 897, the next is
  made at 898; its range buff (53) is off only at 899. Ours keeps the body one frame longer (898). RRBTD6_REBODYTURN=1 changes nothing. Its first bloon difference, rt 1544
  (a Black missing in ours) follows from it: every later body clears its hits a frame later than the game's (1520, ours 1521), so its six pierce take other Ceramics.
- _toplevel/rt_0665 rt 1116 (2026-12-26, open, one hit): Sauda's Leaping Sword (3, + 3 on a stunned one) does 3 to Black 16049, then 6 to Zebras 16625 and
  16645; ours 3 to all. The Mortar 5-1-0's Shockwave stun doesn't affect Black or Zebra ("prevent"), so by itself neither gets the + 3. SlowMutator.Mutate
  (58.2 @0x18154c560) keeps didMutatorAffectBloon (+0x91) on the one mutator object all bloons of that shot share, so GetDamageAdditive (@0x180ffe880) sees
  what the last Mutate said: the Black's pop makes a Green that is affected, and the Zebras hit after it get the + 3. Not explained: the flag is off as the
  Black is hit, though the Bfb was stunned last (1114), and AddMutator (@0x181275420) runs ApplyMutation at once. Something mutated a Black or Zebra after it.
- (fixed by P-EMPTYRAISEROUND, 2026-12-26) _toplevel/rt_0420 rt 374 (one float step in one shot, all else matches): the Skywarden 5-1-0 (0, -94) throws at 368 with no target (AT -1 since 367) and its rotation
  goes from -122.51022 (its last turn, 358) to -122.51024; the shot at 374 leaves by the new one. So the throw turns the tower again towards the kept spot; ours leaves it as it was.
- rt_0698 rt 60 (Corvus): the Spirit's MainProjectile 1425 is destroyed at 59 and a new one thrown at 65; ours keeps it, as in x_hero_corvus rt 318.
- **_toplevel/rt_0074 rt 3673** (2026-12-25, 3 frames): a Beast Handler 0-2-5's Gyrfalcon hits MOAB 52893 (its InstantDamage shot 54441, Splash 54449 at the
  MOAB's spot 40.54, -63.69) and then, later in the same frame (M deplete, R d lines), snatches three MOABs down to Ceramics. Ours snatches first
  (`bird_turn`), and the shot of the instant pass after the towers finds the Ceramic at 39.70, -60.93. Wanted: a pet's instant hits in its own turn,
  before its pattern (as P-SPIRITINSTANT), checked against every Gyrfalcon recording.
- **rt_0659 rt 1189** (2026-12-25, parked): Silas (level 9) casts Frostbite at 593 and Frozen Cascade at 1187, ours a frame later: P-CDREFRACBOOST rounds 115 / 3600 up as
  Frostbite ends at 1074. RRBTD6_NO_CDREFRACBOOST gives this one (next difference 3593), yet update58/hr_silas_l10_team, with the same casts, has 1188. Only difference seen: a Village
  0-5-1's Homeland Defense on Silas from 891. More than one renewal rounds to the same value, so that isn't it.
- **_toplevel/rt_0228 rt 3593** (Desperado 0-4-2, FrozenOver): Marked to Pop goes off again 2701 frames after 892, not 2700. The only bloon at 3591 is a Rainbow sent that
  frame at 198.21 (x -158), popped at 3592. Either the Rainbow is no valid target yet, or Take Aim (2394 to 3294) cost the cooldown a rounding step (f32 2700 x (298 / 2700)
  gives none). No other recording has both abilities on one Desperado. Parked.
- **_toplevel/rt_0588 rt 2434** (Skywarden 3-0-2): Pink 20773, popped off Black 20448 at 182.90 by a dart, is pushed to 156.49, ours to 159.04. Same frame, another draw or
  another start; see P-WLZONENEXT and sim-knowledge's P-WLIGNDOT.
- **cov_pairs/cov_pair_106 rt 1077**: ours slows BfbFortified 3554 from 0.1458 to 0.0233 a frame (x 0.16), the game doesn't (three frames after the towers' shut-off at 1074):
  a Comanche's shove, or a zone, that shouldn't start there. For `move_bloon`'s owner.
- **_toplevel/rt_0656 rt 3545** (after P-FREEZEDEEP): Ceramic 36967's 7-layer freeze of a Skywarden 0-2-4 runs out after 5 + 3 layers in the game; ours stays. The entry on its
  object is a leftover of the blast of 3308, whose `freeze_model` mark differs only by Call to Arms (`pierce_x` 1.5, at 3490 1.0). In the game that blast has pierce 6 both times: the
  buff doesn't reach it. Either the FreezeModel is shared as in P-FREEZESECONDARY, or the object had no leftover; the decompile hasn't been read for this one.
  2026-12-26 (sim-modes): FreezeModel.Clone (58.2 @0x181534780) leaves _mutator out, so a buffed model has its own; Call to Arms does reach the Frozen Remains that make the blast (pierce 9 at 3307).
  So the mark is right and the object had no leftover: our pool gives 36967 another object than the game does. The recording has no object numbers for bloons (BO is a flag); parked.
- **_toplevel/rt_0275 rt 1072** isn't a line-of-sight question: the shot at the BFB is the Mermonkey's weapon 2, which passes walls, at a BFB 104 away.
- **cov_pairs/cov_pair_085 rt 2471** (first cause at 2460): Buccaneer plane 793 (its oldest) looks at 2460 and takes the point (-30.131, -77.86): the spot at 2459 of
  CeramicFortified 10493, which a Gyrfalcon is still carrying (dist 108.5), though Ceramics further along are on the track (planes 104 and 1385 take those at 2459 and 2471).
  P-FIGHTERLEAKER's note calls 10493 a leaker; it isn't (carried by Gyrfalcon 759 from 2447 on, offTrackCount 1 throughout, let go at 2525 or later). Ours (`DBGFIGHT`)
  takes 10886, the leader on the track, at 622.67. Ruled out: another targeting mode or parent (planes 104 and 1385 have the same parent and took 10886 at 2459 and 2456),
  a different search (FighterPilotPattern.SearchForTarget 58.2 @0x1810f20c0 is BloonManager.GetTarget, the first of the usual GetTargets), a kept target (its last was
  9136, popped by 2446). Open: why GetTargets gives the carried one first in that one frame; no other line of 2459 to 2461 differs for either bloon.
- **_toplevel/rt_0636 rt 3362** (3 frames, position only): a Druid's bolt 70205, made at 3361, stands where a scrapped Ceramic (carried since 3357) is after that frame's step, ours where
  it was before. The rest of the recording matches (P-ADORAHEAT). LTSCRAPPREV, LTREFUSEDLAG, LTSTUNNED, LTONCE change nothing.
- **_toplevel/rt_0697 rt 2160** (Super 3-2-0, Skywarden 0-3-0): from here Galvanized Moab 1627 turns shots 53935 and 53943, made after it was galvanized, 0.51 of the way each
  frame (0.3 twice), ours 0.3 (D lines 2159 to 2162). The shots made before it get 0.3 in the same frames, and so do newer ones at 802 to 811; only 1627 has the mutator (BM lines). Ruled out 2026-12-26: a leftover zone of a reused behaviour (ZoneBase.OnDestroy 58.2 @0x1829ab2a0 -> @0x1828b2580 clears its lists and unregisters).
- **_toplevel/rt_0547 rt 2985** (position only): the Engineer's sentry thrown at 2985 goes to the eighth spot of its list (-84.55, -85.32), ours to the seventh (-141.68, -85.12)
  (`DBGRANDPOS=1`: list of rt 601; every sentry before is at its place). The game never uses the seventh; the following ones (landed 3151, 3759, 4361) go on from the ninth.
  Between 2385 and 2985 one index more is used or that spot is refused. ("Never thrown" at 2984 is only weapons that had no bloon.) The weapon itself throws every 600 frames without a miss and no area
  or tower comes near the seventh spot, so GetTargets seems asked once more there, as in rt_0667, rt_0531 and rt_0122 (Silas's walls). By what isn't known.
  Between 2385 and 2985 one index more is used or that spot is refused. Every tower's weapon has "never thrown" as its last emission at 2984, not looked into.
- (Solved 2026-12-26: P-OWNSTACKSLOT.) **_toplevel/rt_0122 rt 2581** (position only, 3 frames): the Skywarden 4-1-0's bolt 25381 of rt 2574 ends after 6 frames at 80.5 (TravelStraitSlowdown.Process 58.2 @0x18101c3c0:
  distanceTraveled >= maxDistance), so its maxDistance is the loaded 90; ours has 8 x 14.583 = 116.7. It starts at the sped-up 14.25 a frame, so Thunder Charge (rt 2393) is still on it.
  The bolts of 2418 and 2434 did go 116.7. New since 2566: its first DamageBasedAttackSpeed stack (rate 93 to 89). RateMutator has priority 1 (CreateMutators @0x1810450b0), which
  should put it ahead of Thunder Charge's [Speed, Damage, Ricochet] (0) and change nothing: so either the order is another or the copy isn't made. Look for a second case first
  (a Skywarden 4-x-x with a stack under Thunder Charge; cmb0018 has a 4-0-0).
- **_toplevel/rt_0588 rt 2448** (after P-WLZONETURN): Pink 20572 (a lashed White's copy of 2416, off its Wind at 2443, popped at 2444) gets no second push in the game up to 2475 at least;
  ours pushes it 11.9 back at 2448, 32 frames after it was made (and a Red 17 back). Not P-WLLISTADD, P-WLZONENEXT or P-WLZONETURN (switches off: the same). Its WindlashBehavior is
  object 1bebafe0c80, before that 19487's of 2329. Look at its windActive flag (P-WLWINDLIST) and its pooled interval.
- **cov_pairs/cov_pair_196 rt 1193**: the Beast Handler 0-3-1's bird flies on a frame earlier than the end of Benjamin's shut-off (Biohack at 593, level 15: every weapon
  is ready at 1194). In cov_pair_068 (level 10) the same bird, also the newest tower, starts exactly with the others (1074), as ours does. Not P-BIRDSTUNLAST (that bird
  has no own turn, `bird_turn`, as nothing newer attacks), not a sub-tower made after the cast (P-SUBHACKEND: 862 is older).
- **cov_pairs/cov_pair_122 rt 2929** (seen at 2990): Red 18608 got its freeze (no layer count) from its parent at 2841 (Silas's shot 18351); his shot 18771 refreshes it
  at 2928 ("before 64 after 150", 3 layers), 3 layers go at 2929, and the freeze stays (BM Freeze:91 at 2987). So the two shots' FreezeModel mutators
  are two objects, though nothing seen changes Silas between 2792 and 2876 (rate, pierce and range the same). Ours takes it off with the count.
  (The freeze is SilasApplyRimeModel.get_freezeMutator's, one per model object, SilasApplyRime.Collide 58.2 @0x1810020b0, `silas_rime_hit` here, which has no
  model signature as `freeze_model`. Open: what remakes Silas's model between 2792 and 2876; pierce 10 on both shots.)
- **cov_pairs/cov_pair_073 rt 1188** (2026-12-25): BfbFortified 632, held and drawn along at 0.46 a frame (OT 1, no Wind, beside a Bloonscrapper 4-0-2), is destroyed whole as ability 342 (cast at
  1187) takes it; an Alchemist's potion 5380 of 1173 still makes its own step to (88.006, -13.437) that frame and is put on the bloon's spot the next, ours in the same one
  (`bloon_destroyed` places a shot again whatever destroyed it). The lead: what destroys it comes after the potion in the process list.
- **cov_pairs/cov_pair_171 rt 601** (2026-12-25, Geared): the 2-4-0 Engineer's third Sentry skips the spot (10.83, -52.27) of its list, which goes on as ours after it (61.22, -81.87;
  45.03, -54.72; ...). No tower within 18; its circle (6) is 4.5 from the edge of GearArea (1) in the file's orientation: the area's turned polygon at rt 1 is the lead.
- **rt_0527 rt 4439** (2026-12-25): a Druid 5-0-2 storm's ball (10767, at -194.68, -78.10, off the map) makes a BallLightningProj at (-183.595, -68.526), where no bloon is;
  its target is the blown MoabFortified 3198 at (-133.49, -91.5), 62.7 from the ball (range 43). Perhaps an old stored collision circle's position. Not solved.
- **x_hero_strikerjones rt 302** (2026-12-25, open): the 5-0-0 Sun God's plane has 6 x 1.25 + 3 = 10.5 (as rt_0454 rt 307), hr_strikerjones_l10_team rt 283's (6 + 3) x 1.25; both have
  Jones first, the temple second. The place of the two equal-priority mutators on the plane depends on the temple's whole list (P-PLANEPIERCE, off).
- **x_stack_mermonkey rt 1** (2026-12-25, open): the first of four Mermonkeys 5-0-0 in a row on Tutorial, which has no water, has the water range (41.6), the others 32; x_sell_mermonkey's
  on the same spot 32.
  (2026-12-26: the other three were forced and stand on no area (`placedarea ... null`), which can't happen in a real game: a test artifact, leave it.)
- **rt_0431 rt 982** (2026-12-25, open; Druid 0-5-1): a MoabFortified in the middle and far SpiritOfTheForest zones pops in the collision pass of 980; its three new Ceramics have
  [Medium, Medium, Far, Far] (BM) and take 10 in their first turn, ours take one Medium's 5. Those of rt 412 (same list) match. None of the zone switches moves it.
- **rt_0260 rt 2621** (2026-12-25, open): the Trance Totem of a Mermonkey 1-0-4 on water beside a Skywarden 3-0-1 has ATR 48.9125 = (32 + 3) x 1.3 x 1.075 at rt 1 and 56.0478 =
  ((32 + 3) x 1.3 + 3) x 1.075 x 1.075 from rt 2: the + 3 twice. Ours 52.58, once, as its Mermonkey (52.2665). cov_pair_006's totem (Skywarden after the Mermonkey in the list, here before) has it
  once: 37.4. The totem gets hers by TranceTotemSpawner.SyncMutators (58.2 @0x1810e7fa0, HasMutator first), so the second is the zone's own on it; why not in cov_pair_006 isn't known.
- **rt_0568 rt 3643**: one float step in a homing Glaive's flight. **rt_0671 rt 1189**: Psi's scream blows CeramicRegrow 5721 back 11, ours 116 (heroes).

- **_toplevel/x_int_h_rosalia5, 6 rt 180** (2026-12-26; one frame, one object, all else matches): the Bloonscrapper 0-0-0 set down at 180 (tower 789) already has its standing
  ShredHitProjectile (799, ten ids on, pierce 1) in that frame's snapshot; 828 takes its place a frame later, once Rosalia's TinkerTargetPierce is on. Ours makes the first one in the
  tower's first turn, a frame later. Open: what calls Bloonscrapper.UpdatedModel @0x18102d2f0 at the placement; Tower.Initialise, OnPlace and CreateTower don't.
- **cov_pairs/cov_pair_058 rt 3117** (2026-12-26): seven Pinks a Bloonscrapper let go, each with three Wind mutators copied down two splits, go another way in ours. Not traced further.
- (SOLVED 2027-01-01, P-PODOFFTRACK) **rt_0275 rt 1072** (2026-12-25, open; first difference 1192): Mermonkey 0-5-2 at (32, -34) on Sunken Columns throws at BfbFortified 10409 (21.24
  along, two segment points inside its 55.9 + 40), the game has no target from 1066 to 1100 and throws on straight. The BFB is hittable. Ruled out:
  a wrong last target, the attack's range (55.9 in both). Not checked: line of sight to segment 3 (the line crosses a height-50 area).
- **rt_0258 rt 947** (2026-12-25, open): Sniper 0-4-1's bounced bullet 5343 pops frozen GreenCamo 5323 (two Mermonkey freezes) without Shrapnel;
  ours makes five. EmitOnDamage.Collide (58.2 @0x180fe17a0) asks WillDamageBloon (@0x1812f66c0: destroyed, invulnerable, nonTargetable, the model's
  properties, damage >= 1). Its other hits, on unfrozen bloons, all emit. To check: how the bullet hurts a frozen bloon at all.
- spike_paragon_totem0/1/2_r40 rt 123 (display only, 6 frames): Geraldo's bolt 4037 and the Spike Paragon's CarpetSpikes are both of step 122; the game's bolt hits
  Green 3012 at 123 and makes its Explosion, then the burn kills the 22 Greens; ours burns first. P-DOTKILLLATE only covers a bolt of an earlier frame.
- rt_0488 rt 770: a Ceramic at 10 takes the Kylie's (2533) third 1-damage hit in the game, not in ours (its hits at 758 and 764 agree). Not looked into.
- cov_pair_085 rt 2446, rt_0433 rt 853: 1 too few in ours, no hit line shows it.
- cov_boss_phayze_elite_t3 rt 4416 (2026-12-25, parked): Mermonkey trident 82600 loses the Phayze it hit and looks again at once (range 80);
  MoabFortified 79549, pulled in by MoveToBoss (on it since 4321, the shot is of 4401), is 99.97 away after this frame's pull, 100.29 before it,
  reach 100. The game finds nothing till its next look at 4421, ours takes it. No blocker on the line; CollisionState.MoveNext (58.2
  @0x182ac0880) reads the live Position, so the pull would have to run after the shot although it is older.
- cov_boss_blastapopoulos_elite_t2 rt 1904 (2026-12-25, parked): the game's Overheat (every tower but the Mermonkey stops firing until 2143) comes 1 to 3
  frames before ours: ours holds 6493.5 heat at 1905, 6499.3 at 1907 and the 6500 maximum at 1908, so about 7 to 12 heat is missing after 1,900
  frames. The recording has no heat values. The Desperado's extra throw at 1906 and the 20 health follow from it.
  Ruled out since (DBGHEAT, 2026-12-25): the hits on the boss (same count per projectile up to 1904), OverheatTrigger.Process's losses (same formula as
  58.2 @0x181373d00), Mermonkey's one Snowstorm (-10 at 1026, game hits too), abilities (+450 at 683), rt 1326's +25%. Not read yet: whether the game counts
  the tries on the boss before it can be hurt (many H lines before 182; PreCheckDamageOutcome 58.2 @0x1812f3d20 says no). Ours is about 7 to 15 short of 6500.
  The Ace's path gives the exact frames (2026-12-26): picked again at 1904 (stun on), 1906, 2143 (stun off, 240 on) and 3106 (heat off, 1200 after 1906).

- rt_0219 rt 2768 (2026-12-25, open): DanDMonke's level 4 brings NetTrap. The game shuffles its 11 points before the Alchemist's 12 brew draws of that
  frame (tower 3, he is tower 10), once, and throws after them; ours shuffles after them. Same numbers, so the net goes to another point.
  Ruled out: TargetTrack.Initialise (@0x1811325b0) only sets generatePoints, TrackTargetSupplier.Process (@0x1811347d0) makes the list;
  P-ABILLISTLATE, P-TRACKLATE and P-TRACKINTURN off change nothing. Not looked at: who calls ThrowCacheUpdated (@0x181134800).
### Aircraft and paragon leads looked at 2026-12-25 (sim-modes), not solved
- ch_census_heroes rt 178: drone 1594 of Etienne sets off to a constant point near (-139, 24); ours finds no target (only MOAB 1760 is on the map).
- ch_paragon_sniper rt 2322: the Sniper paragon's shrapnel is missing in ours.
- power_lakepro_hover_tw / power_lakepro_hoversell_tw rt 31: the Hovercraft's movement comes after the MOAB's in the frame it transforms; ours aims a frame older.
- x_buff_helipilot rt 2175: not looked into.
- Heroes, looked at 2026-12-25, not solved:
  - cov_mk_24 rt 1268, rt_0365 rt 230: which bloon Benjamin's Trojan picks. The draws agree; cov_mk_24: 54 of 54 candidates, the game's 41st is a White at 104.4 where
    ours has 44 further along; rt_0365: two candidates in the game, three in ours (a Zebra at 190.4 more).
  - cov_mk_30 rt 20 (SpaPits): Etienne's drones, made before the first frame, throw a frame sooner at a Lead of frame 1 that leaves the invulnerable entrance: perhaps
    they come after that bloon in the process list. One recording only.
  - cov_map_highfinance_r78 rt 845: Silas's orbiting fragments made at some moments pop White and Zebra whatever the 0.5 draw says; a brew on the Ice Monkey 2-0-3?
  - cov_pair_000 rt 1792: Mermonkey 1-5-0's freeze has 4 layers at some casts, 3 at others (data 3).
  - cov_pair_093 rt 1505: a Ceramic of [Slow, Knockback, Slow] goes back 1.95 a frame, ours 3.8 (Pat's slap).
  - x_hero_captainchurchill rt 4018: one shot's angle 0.5 degrees off, 5 frames, display only.
  - Old 57.4 recordings that can't match: hero_new/etienne_l10_r40, etienne_l20_r80, combo4_quincy, combo4_quincy_mk, pending/hero_maps_bm/map_encrypted_etienne_l10_r40,
    map_firingrange_etienne_l10_r40; late_super_500_r98 has no seed.
### Bosses, 2026-12-25 (sim-bosses), not solved
- cov_boss_phayze_elite_t4 rt 1546: Sniper Paragon shards 40431/40442/40453 lose a dead Target at once (PT -1) and so hit the dashing boss, 40398/40409/40420
  keep it and are expired. TrackTargetAfterDelay.Process 58.2 @0x181016180 empties it when Projectile.FilterBloon (@0x180fb1f10) fails: about 55 of 2,150
  cases, constant per shard. Not it: line of sight, look timing, new or reused pool object, its previous model, age, killer order.
- A Weapon an upgrade adds to an Attack that stays (Tack Paragon's second one, bought at rt 11) has its own place at the end of the process list: Captain
  Churchill's machine gun fires between the Tack Paragon's two throws. cov_boss_blastapopoulos_elite_t4 rt 182, 188, 194. Ours throws both in the Attack's
  turn (`weapon_born` only does helis and releases). Changes the order projectiles are made in; not what parts that recording at 1220.
- cov_boss_bloonarius_t5 rt 812, 819, 872: the game makes an Explosion's five Clusters right after it, ours after the other shots of the frame.
  cov_boss_blastapopoulos_elite_t5 rt 215: MainProjectile 4842's child before a StickyBombExplosion, ours after. Order only.

### Bloonscrapper: MoabCloseAttack's facing in the frame a stun ends (parked 2026-12-25, sim-bosses)
cov_boss_blastapopoulos_elite_t5 rt 4330 (first difference 4331): the MoabDamageProjectile keeps the tower's old rotation (-0.057),
though the main attack starts its throw in that frame (W 15.757 after); its 58.5 cone misses the boss, ours (P-ROTMAINLAG with the main
attack's turn included) hits. Same at 1432 (the stun before, no effect) and in cov_pairs/cov_pair_203 rt 3054 (no stun known there: first target since 1254).
Over 40 recordings with 3-x-x up: main already in its throw 1035 of 1035 clear cases with the main attack's turn, main starting its throw 146 with it and
only these 3 without. Ruled out: crosspath (501 and 301 do both), attack order (at 4345 the main shot is still made first), a new target against a held one.

### Skywarden 0-0-5: a Winter's Mercy stack ends early (parked 2026-12-25, sim-bosses)
gaps_boss/lych_sky_005 rt 1662 (first difference, health; the bloons at 2845 follow from it). Damage to the Lych per shot, game: 1414 13, 1476 14,
1538 14, 1600 11, 1662 10; ours 11 at 1662 and 1725, 10 from 1787. Ours: three stacks from 1233 (to 1593) and one from 1420 (to 1780); the game's
last one is gone by 1661. Ruled out: a frozen bloon in the zone (none in the BM lines 1421-1665, so no new tier), the Lych's drain (heals at 901,
1441, 1981: the stack is still there at 1476 to 1600). Read: WintersMercyTowerBuff Process / UpdateDamage / OnBloonDestroy 58.2 (0x180e2e080, 0x180e2e140, 0x180e2dd90).

## Ruled out / parked (2026-12-25, sim-types)
- rt_0647 rt 2421: Red 25031 is stunned again (Stun:Weak 48) with no hit line at all; ours isn't.
- x_buff_helipilot rt 2175: weapon 2 (its target in range) doesn't fire in the frame weapon 1 spends the last brewed shot.
- cmb2368: rt 1291 (retake) is P-COMANCHESPIN. Next, rt 1292: the mini's first shot 2293 starts at its TOWER's spot after that frame's turn
  (200.41408, -43.859005), ours at its air unit's of 1291; the unit's own move from there is right. Only seen here, function not found. more_combo4's copy first differs at 2422, a helicopter 0.00015 off (last-bit family).
- *_paragon_totem2_r40 (wizard, spike, sub, sniper) rt 62: the game bought one of the two totems (28080 each); ace and tack bought both.
- x_int_h_rosalia5/6 rt 90: only the frame a plane is placed (harness).
## Looked at, not solved (2026-12-25, sim-modes, second half)
- cov_pair_196 rt 1193: the Gyrfalcon sets off one frame before all the towers at the end of Biohack's shut-off (cast 593); 085, 161 and rt_0682 agree.
- cov_pair_172 rt 769: the same as 085 below: game -44.173, ours -44.068, the plane's spot and the shots' offsets (+-2.5, 10) are exact. The plane
  turns 3.4 degrees a frame, so it isn't a frame's turn, nor the truncation.
- cmb1671 rt 1883: Ball Lightning 1575 shoots at Green 1598 a frame after a Gyrfalcon took it (Purple, popped as it is taken), ours in that very
  frame. In reach by its old spot (50.4 of 51) and its new one (48.4), off the track and Green by then as we have it, so distance isn't the
  reason. (An earlier note here counted from another ball.) Not looked at: the filter's Purple immunity in that frame, the bird's turn after the ball's.
- cov_pair_085 rt 2471: two darts of a carrier plane leave 0.2 degrees off the plane's heading; not the target, not a whole frame of turning.
- rt_0033 rt 3467: a shot turned by nine magnets at once ends 0.016 off; its Target 53149 has been dead since 3465.
  In numbers: the game turns shot 53911 four times before its move and once after, ours twice and once. Turning by 0.3 each fits exactly. Galvanized near
  it: 53676, 53685 (ours), 48440 (dies in that frame), 53694 (30.12 from the shot's spot of the frame before, zone radius 30), 53949 (after).
- cov_pair_073 rt 1188: potion 5380's Bfb 632, held by a scrapper since 818, ends that frame; the game's potion makes its normal step and is used up
  the frame after, ours arrives at once. Not P-ARRIVETURN, P-ARRIVEDOTKILL or P-ARRIVENOW.
- cov_pair_058 rt 1116, 021 rt 1490, 056 rt 1374 (one ulp), 106 rt 1074, rt_0143 rt 228: no cause found.

## Hero recordings looked at and left (2026-12-25, heroes-next)
- pat_l10_t93 rt 1597: Big Squeeze comes back a frame early in ours (1200 against 1201). The Roar's end is not the cause: no rounding of its counts gives it.
- rt_0184 rt 3523 (Dark Castle), rt_0501 rt 2113 (Ancient Portal): Splitter.Rout (@0x180f62e40, nextPathIndex round robin) is one step off when a blown MOAB or a popped MOAB's front
  child is put on a branch. All positions match before, so some earlier call that shows nowhere advanced the counter in one of the two.
- cov_pair_114 rt 3424: DanDMonke (level 4 in ours) takes all three layers of nine Greens with his first knife since 2654; ours has damage 2 (3 from level 6).
- rt_0145 rt 1060: matches with the recording-only rule RRBTD6_ZONELATEMOAB=1, which is off.
- x_hero_strikerjones rt 302: pierce 10.5 / 11.5 of a True Sun God's mini avatars beside Striker Jones level 20 (Super Monkey, not the hero).
- In the lists as hero recordings, but the first difference is another tower's: Bloonscrapper (cmb0131 2449, cmb0961 849: which bloon its shot reaches; cmb2188 1555: its slow a frame
  early in ours; also in cmb2211, cmb1715), Skywarden 4-1-0's shot turning at 1806 (cmb3712), Desperado (cov_map_cornfield_r78 6303, cov_map_coveredgarden_r78 5676), Druid
  1-5-0's lightning (cmb0253 2848).
- rt_0232 rt 4964 (Corvus): Gwendolin's Heat It Up put on the Spirit a second time takes its body in the same frame (its first one, rt 4792, a frame
  later). Likely the old mutator's removal remakes the model at once, back to the plain cached one with an older mana. No decompile read yet.
- rt_0143 rt 228 (parked 2026-12-25, Psi level 4 beside an Alchemist 1-0-3): her direct shot (data pierce 1, maxPierce 1) takes only its Target at 226, though two of its
  children overlap it, and her splash the next 3; ours takes 1 + 2 with the direct one. At 780 the direct one takes 4 (3 of them a frame later) and the splash 5 more. So what
  raises its pierce isn't there yet at 226 or is capped then; PsiEffect.Collide (58.2 @0x180ff96f0) doesn't touch pierce. Two of the recording's other direct shots take 4 too.

- rt_0354 rt 70 (Ancient Portal): Corvus in BuffZoneA (camo, "Area:Mib"). His Spirit's body, thrown at rt 1 and never made again, does nothing to Leads (immune 73 as in the model) for 1400 frames; ours has the zone's damage type. Not known: whether the Spirit never gets the area's mutators or only that first body was made before them (set_AreaPlacedOn runs AddMutatorIncludeSubTowers). Solved 2026-12-26 (P-SPIRITNOAREA): this Corvus was placed on no area (`# placedarea 10 ... null`), and the Spirit is made on none.
- update58/lg_23 rt 5772: a Wizard 0-0-5's graveyard keeps more RBE than ours once round 72 starts (rt 5744): its damage is 9, then 8 (pool about
  2400), ours 5 (1220). Next: print the `grave` buckets at each spend and decay (PrinceOfDarknessEmission.Emit 58.2 @0x180f3ad70, P-PRINCEBUCKETS).
- cov_late_r107 rt 410: a Skywarden 0-1-5's bolts end at 7 x 11.25 (its village's + 10 % range) at rt 100 and 169, but at 6 x 11.25 = 67.5 from rt 403 on;
  ours always at 78.75. So a mutator that copies the model comes after the range one at first and not later. Ruled out: a buff that comes or goes
  (rate and range fit throughout), and the stack's own place (taken out and put back, it lands in the same slot each time). Needs Tower.mutators' ids.
- update58/lg_67 rt 2568: a "Projectile" with one pierce, 1 damage, made and used in one frame on a MOAB, by no attack that fired then; ours has none.
- _toplevel/lg_97 rt 2394: The Anti-Bloon goes off one step later than ours, only the second time (steps 594, 2398, 4199, 6001, 7803).
- **rt_0260 rt 2621, Mermonkey 1-0-4's Trance Totem range** (2026-12-25, not solved): beside a Skywarden's +3 and two x1.075 the totem's ATR is 48.9125 = (32 + 3) x 1.3 x 1.075 at rt 1 and
  56.047817 = ((32 + 3) x 1.3 + 3) x 1.075 x 1.075 from rt 2 on; ours stays at 52.580944, without the second + 3 (its own, after the one copied with its tower's mutators). Its pulse's radius is that range.
- lg_72 rt 4 (2026-12-25): on Ravine the Mortar 0-1-4's default point (Map.GetTrackStartPoint(40)) lies on the other branch of Path1's exit splitter than ours, so
  something asked that splitter once more before (Path.DistanceToPath, Rout). Not Ravine or the Mortar in general: mp_ravine_mortar, cmb3365, cmb3087 (a farm before
  it, too) match. The only such recording; lg_72's other first differences (rt 4265) all come from it.
  2026-12-27: not our bug. lg_72__582_1210 (58.2, same seed and scene, made 2026-12-10) has the point where ours has it (100.28, -42.32 at rt 4) and matches in full:
  the real game gives both, by what happened before the first recorded frame.
  Cause found 2026-12-27 (also fullgame_chimps/fg_chimps_ravine rt 1): the arrows on the track. TrackArrow.Process (58.2 @0x1812b58e0) walks its path with
  Path.DistanceToPath, so a spawn arrow that comes to the end of Path1 uses up one turn of its exit splitter, before the Mortar asks it. They run on Path1 only when
  the mode's first round spawns there (CHIMPS from round 6; Hard from round 3 has Path2: fg_hard_ravine matches). By the F lines: 4 steps before the round (cmb3365,
  cmb3087) no turn used, 7 and 8 (lg_72, fg_chimps_ravine) one. An arrow needs 9 steps from spawnDist - 5 to the end, so the arrows began before the recorder's restart;
  their phase isn't in the recordings. `game/track_arrows.rs` only draws them. To do it: have them in the simulation, turning `routs`, and a header line for the phase.
- lg_14 rt 8966 (2026-12-25): the Beast Handler 0-4-1's bird takes Pink 27715 and, around it, Pinks 27752 (696.93) and 27760 (693.59) but not Yellow 25104 (697.72), on the same
  7-long segment; ours lists 25104, the older one, before them. Not a tag of the other bird (GY lines: both hover), not a sibling's mutator (no BM line). So Path.bloonsList has
  25104 behind bloons made after it, or it is left out for a reason not found. No list order lines (PL is the projectiles).
- rt_0671 rt 1201 (2026-12-25): a second Skywarden lash's Wind (first in the list, "Wind, SkywardenLash") leaves CeramicRegrow 5721 walking; ours carries it back 16. The same bloon's
  two Winds of 1185-1196 had just ended. For whoever has the lash (P-WLWAITWIND, P-WLNESTED).
- 2026-12-26: cov_pair_085 (P-FIGHTERSNATCHED), rt_0636 rt 3362 (P-LTSCRAPLATE), cov_pair_104 rt 2163 (P-WLIGNFIRST), rt_0367 rt 3593 (P-PHXCTATYPE), rt_0272 rt 2502 (P-NECRODECAY) have a rule each, replay pending.
- **cov_pairs/cov_pair_172 rt 1742** (one frame, position only): resting projectile 21576 (radius 120) stands on Pat's tower (-46, -22) for that frame and is back at (-75.028, 22.778) the next; ours stays.
  21576 is a Sub 2-3-0's missile (Instant.Process 58.2 @0x180fe79d0: on its Target while that is valid, else on lastBloonPosition); Moab 4678 was grabbed at 1732, ten frames before. Open: what makes the
  Target valid in 1742 alone (PT says 0 at the frame's end; its BM, OT and M lines show nothing).
- _toplevel/rt_0531 rt 237 (2026-12-26; one throw, nothing else differs): the "Weapon Secondary" of a Buccaneer 0-2-5 fires, though no bloon is in its arc (nearest 49.6 of 45 degrees). It fits if its
  look of 207 did not reach the Grape Shot secondary's filter: that one (last look 177, 41 frames) then looks itself at 222 and hands its true back, 15 frames old at 237. The clone shares both ways,
  since the tower's own Trade Empire mutator makes `Buff::touched` true (FilterTargetAngleFilter.UpdatedModel 58.2 @0x180f9c250 gathers all filters of the attack). Not found: why it doesn't here.
- **more_combo1/cmb0865 is spoilt** (2026-12-26): at rt 1725 the Heli Pilot 0-4-0 is upgraded in the real game (cash -800 = Quad Darts on Medium, four darts a throw from then on). Not a sim difference.
- rt_0143 rt 606 (2026-12-25): a Dartling 2-0-3's shot turns 0.37 degrees in the frame after its Target 4013 died (603; the PT line still says 4013). None of our magnets
  reaches it. Found 2026-12-26: Galvanized 4049's, toward 4013's spot of 598 (P-GALVLOSTTHROW).
- cov_boss_bloonarius_t3 rt 1691 (2026-12-25): a homing shot (22633, from (37.67, 38.5), a new target every 5 frames, taking many that die in that very step) takes Pink
  24170, which a Bloonscrapper held (MoveWithAnimator, BO) until 1689 and which is free at 1690 and dead in 1691. Ours keeps flying straight. The other 15 picks are equal, so
  look at when ours lets it go, or at what keeps a just freed bloon out of the search.
- cov_pair_104 rt 2182 (2026-12-26, state only): Ceramic 9997 takes 1 + 2 (Camo bonus) at 2181, ours 1. The game's list is [Heartstopper, RemoveBloonProperty,
  HeartstopperBreakPurple x 36, CamoBlock, HeartstopperBreakPurple, Heartstopper x 36]: Ezili's ability puts a new mutator on every 6 frames, all stay, and only the first of
  an id works, so nothing behind CamoBlock does. Ours keeps one of each id, HeartstopperBreakPurple and RemoveBloonProperty behind CamoBlock, so P-BLOCKEDBONUS says no.
  To do: keep them all, or their first one's place.
- cov_pair_009 (2026-12-26): only the throw list differs and nothing in play: MOAB Assassin and Artillery Command go off in one frame (1849), whose mutator (ArtilleryCommand.Activate
  58.2 @0x181148fe0) puts the tower's weapons on a new model, so the game's W line has no last shot at 1850. Ours notes one (`weapons[..].last`).
- cmb1332 rt 3464 (2026-12-26, after the thaw fix): copy 20458 of BlackRegrow 20001 (its Freeze at 1) made at 3462 in the collision pass and frozen anew there (Freeze:90) stands
  still; ours goes one step of 1.667 between 3463 and 3464.

- **lg_67 rt 2513 (Desperado 1-1-0's rate, first seen at rt 2630)**: BloonDistanceRateBonus gives 56 frames in the game, 57 in ours. The nearest
  bloon, MOAB 56575 (26.69 away, its own target), gives 56.83; the next, MOAB 57173 (28.42 away), gives 56.06. So the game most likely counted
  57173 at that shot. All its earlier shots since rt 2300 agree, and those at 2519 and 2575 have the same cooldown in both. Not explained:
  why GetVisibleTarget (58.2 @0x180dae830, type Close) passes over 56575. Not checked: whether it changes track segment that frame. The late
  shot shows at rt 2629, where two bullets hit Green 59859 and ours has only the Sniper's.

- **rt_0416 rt 3295 (Psi, first seen at rt 3297)**: two differences in one frame. (1) DestructiveResonance 13756 hits held Blues 13597, 13605, 13613,
  which show PsiBloonMutator:1, their last held frame: its pierce stays 10 (H lines). Ours takes one for each. A frame later the same three, at
  0 health, cost nothing in either. (2) The game has MissileExplosion 13747 before resonance 13756 (ids and HP lines), so the Rainbow's Pinks
  come from the explosion; in ours the resonance goes first and pops the Rainbow. Not traced further: which process makes the resonance.

- **lg_81 rt 6797**: shot 23984 ("Projectile", pierce 1, made at 6795 from 80.544556, 60.658775) flies at -98.755 degrees; ours goes elsewhere: 0.66 apart
  after one move. Only this one position differs first. Tower and target not looked at yet.

- **lg_06 rt 6653 (Bloonscrapper 1-0-1, room for copies)**: held 20236, 21511, 21499, 19807 and 21321, which dies in the Process pass of 6652 before
  its chip (no HP line; probably an acid tick). At 6653 Ceramic 20236 is popped to a Zebra and three copies: the game keeps two (21874, 21884) and lets
  21894 out; ours keeps one, 21321's dead entry (clone 3606) still being in the list. So the game counts 4 entries there, not 5. Read: HasRoom
  @0x18102bfd0 counts every entry; Process @0x18102c820 drops an entry whose bloon is gone or destroyed, and the tower's turn comes before a newer
  tick; ScrapperBloonBehavior.OnDestroy @0x181300210 doesn't touch the list. Ruled out: a reused behaviour object (HasBehavior), the flush is at
  step 6660 = rt 6654. Open: what takes the dead entry out in the same frame.

- **lg_39 rt 4481 (hidden behind roundings; the report says rt 4486)**: White 66363 has its Wind first in the list [Wind, acid 181, 273, 147] and steps
  before its acid's tick at 4480; ours has all three acids ahead and ticks first. It comes from parent 65433, blown out of the Bloonscrapper at 4383:
  game [Freeze, acid, Wind, Slow, ArcticWind, acid], the middle of the five entries (SortedListLite.Add 58.2 @0x1825c0700); ours [Freeze, Wind, acid,
  acid], as `zone_before` is empty (debug: before = the Freeze only). Why (DBGZONE):
  at 4371 it comes back into two zones while held, and ours puts the zones' slow second, the chipping mutator not counted, as `zone_n` still has the
  two zones it was made in (4367). P-ZONEFROZENHELD is written for that, not replayed yet.

- **rt_0122 rt 2581 (3 frames, the only difference left)**: shot 25381 ("Projectile", from (-87.18, 37.21), z 20, pierce 3, damage 2, ours with a life of
  100000 s, slowing down by itself) expires at 2580 after 7 frames, three after the last bloon on the map is gone (2577); its siblings 24542, 24615
  and 25223 end after 9, as ours does. Not the round's end: ten other shots without rounds left stay. Tower not identified yet (a Dart Monkey
  0-5-1 stands 23 below). Next: name the tower, then its behaviour's test for "no bloons".

### Order of a tower's own pierce buffs around StatePoppedBasedPierce (sim-bosses, parked)
cov_boss_vortex_elite_t1 rt 328 (pierce only; the next difference, 1081, is Obyn's and separate): Skywarden 1-0-5 beside Obyn level 20 throws a shot
of 19 after a hit on a frozen bloon, ours 19.5. Without the buff both have 13 = 10 + 1 (PierceDruid) + 2 (NaturesWrath). 19 = (10 + 2) x 1.5 + 1, so
the 1.5 stands between Obyn's two in the mutator list. Reading (not proven): equal priorities go in at the binary search's middle (`sorted_slot`), so
the place depends on how many mutators the tower has. It needs one ordered list of all of a tower's supports; we keep sums (`pierce_add`, `pierce_x`).
- _bosses_vortex/x_boss_vortex_long (list order only, from rt 3884): the game keeps the dead bloons listed over round 40's end (3848, the boss out) until
  the 60-frame flush at 3885. 58.2's Spawner.CheckForRoundEnd flushes there (P-BOSSROUNDFLUSH, three recordings), and this recording's header has none
  of the newer `# profile_` lines, so probably an older game's (INFERRED). To be made again, not matched.
- cov_boss_vortex_elite_t3 rt 4900 (the only frame that differs): a Super Monkey 2-0-5's shot under Thunder Charge (+ 200 speed) and a Skywarden's + 3 range
  lives 37 frames, ours 36. The range is divided by the speed before Thunder Charge (3 / 4.17), so it is ahead of the speed in the tower's mutator list; with
  the supports alone (`range_before_speed`) the speed would go in front. Some mutator that is no support stands in that list (a Vortex one?); no line shows it.

- Creation order inside a frame (cov_bosses, 2026-12-26; PO lines against RRBTD6_POLOG). It shows only through the pooled object's old emmisionIndex, i.e.
  the random targets of the Sniper's Shrapnel; first differences behind it: dreadbloon_t4 1310, bloonarius_t4 567. The classes seen, none fixed but P-CRATEPLACE:
  1. A sentry's BeforeExplosion (TowerExpire) comes in the sentry's own place, after the shots of older towers; ours in expire_subs, before every tower:
     lych_elite_t2 2124, lych_t5 2302, dreadbloon_t3 2636, vortex_t4 3011, dreadbloon_elite_t3 1819.
  2. What a shot leaves as it expires comes before the shot of a tower made after it; ours after all towers: blastapopoulos_t3 726 (five Clusters, then a
     BaseProjectile), bloonarius_t5 812, phayze_elite_t3 1152. `expired_first` is the tool for it.
  3. dreadbloon_t4 588: the StickyBombExplosion comes after what 14582 to 14702 leave as they expire, ours before. INFERRED: the splash's
     ProjectileOverTime has its place from when it stuck, not the bloon's (the boss 1129 is older than those shots).
  4. bloonarius_t4 436: 18531, out of pierce in the collision pass, leaves its Projectile before that pass's SplatOnPop; ours after. Not explained.
- cov_pair_108 rt 2165 (Buccaneer 5-1-0): plane 3966 fires 0.04 off. Its target 35160 died at 2162; ours searches again at 2164 by FighterMovement's 15-frame timer and takes the leader Red 31590, the game's target at 2165 is Pink 35151 (plane 2232 the same, and ours too when it searches at 2165). Not the target's remembered spot (FighterMovement doesn't read it). Open: why the leader changes between 2164 and 2165 with both on the same segments (DBGFP=1).
- rt_0401 rt 721: an engineer sentry's shot (tower 795) turns for Pink 4296 as its dead Target 3834's pooled object comes back as that copy; ours flies straight on. Sentries: sim-knowledge.
- quincy_l12_r60_cm: not a mismatch; its CanHitMoab hook makes the game aim at the BFB's centre (see research/heroes.md).
- Ability cooldowns a frame off (2026-12-26, one cause behind four recordings?): a mutator leaving the tower rounds cooldownFrames x (left / cooldownFrames) either before or
  after that frame's Ability count, and what decides which isn't known. (Later that day: for Biohack's end it is P-CDREFRACSAME, whether the ability's model holds a projectile: Bomb Blitz and Turbo Charge don't and aren't rounded at all, Marked To Pop does; P-CDREFRACTURBO.) `DBGCD=1` prints every rounding. After the count: rt_0617 (Bomb Blitz, 115 -> 114 of 3600 as the Biohack of rt 593 ends), rt_0581
- (Mostly solved: what decides is whether the ability holds a projectile, P-CDREFRACSAME / BLITZ / TURBO.) Ability cooldowns a frame off (2026-12-26, one cause behind four recordings?): a mutator leaving the tower rounds cooldownFrames x (left / cooldownFrames) either before or
  after that frame's Ability count, and what decides which isn't known. `DBGCD=1` prints every rounding. After the count: rt_0617 (Bomb Blitz, 115 -> 114 of 3600 as the Biohack of rt 593 ends), rt_0581
  rt 2754 (Boomerang 0-4-1's Turbo Charge, 958 -> 957 of 2700). Before it: the same frame's Desperado 1-4-0 (Marked To Pop, a frame later), cov_pair_142 (an Alchemist made after
  Benjamin). rt_0226 rt 1194: Biohack's shut-off end rounds 14 of 3300 up. One too many in the clone: rt_0659 rt 1788 (Homeland Defense, 1805 of 2700, five frames after Ezili's
  Totem) and rt 1074 (Frozen Cascade, 115 of 3600, as Frostbite's two end). Ruled out: Take Aim's end (60 s), "every tower older than Benjamin" (P-CDREFRACHACK, off).

- **more_combo0/cmb0410 rt 2572 (Sniper 0-5-0's bullet, parked 2026-12-26).** Bullet 16615 pops its second Target, Red 16700, at 2571 (pierce 3 -> 2) and is destroyed the frame after, at age 15; ours waits the 6 frames for its next bounce. After its first Target (16591, popped at 2564) the game's waits too. Ruled out: destroyIfInvalid (the first wait), bounces used up (20212 has four Targets), Age (others reach 32). 22347 (second Target popped by something else) also ends the frame after.
- **rt_0232 rt 4963 (P-REBODYTURN, off).** The remake of Corvus' Spirit in the same frame is Heat It Up put on again (the old mutator's removal remakes the model at once). In rt_0150, 0276, 0424, 0442, 0672 the supporting tower is older than Corvus, whose zone check sees the Spirit's move a frame later, so the rule as written breaks them.
- cov_boss_vortex_elite_t3 rt 4900 (2026-12-26, parked; the recording's only differing frame): a Super Monkey 2-0-5's shot of 4864, reflected by the
  Vortex, lives 37 frames in the game, 36 ours. It has a Skywarden's + 3 range (3 / 4.1667 = 0.72 frames, so 37) and Thunder Charge's + 200 speed (3 / 7.5 =
  0.4, so 36): in the game the range mutator stands before the speed one (P-SPEEDSLOT), ours lists [Speed, Damage, Ricochet, Range]. Ruled out as what moves
  it: Biohack of 4194 (both its mutators have priority 1, so the range stays last). Darkshift, used every 15 frames without a point, removes the mutators whose
  +0x50 flag is set (StartDarkshift 58.2 @0x18115ac60); the supports' constructors leave it 0. Not read: Tower.OnPlace (EndDarkshift @0x1811594f0 calls it) and the
  Zoned<Tower> process, whether the tower leaves and enters the zone again there.
  2026-12-27: Tower.OnPlace (58.2 @0x180d10a40) only calls each tower behaviour's OnPlace, and none is known for Support, so not that; Support.TowerSuspendedStateChanged
  (@0x1810d0160) goes by the supporter's own suspension. The shot is one of the few after a stun of the Super Monkey alone (no throws 4735 to 4853, the Skywarden's area not
  hit), and the only 7.5-speed one that lives to its end, so whether the order was so before the stun isn't known. For the range to stand first it must have gone on again
  while the speed was there. Next: Zoned<Tower>.Process on a stunned tower.
  Or something older stands behind the range on that tower, as the one without an id on cov_boss_vortex_elite_t1's Skywarden (HYPOTHESIS; both games have a Ninja 1-5-0): count / 2
  then puts the speed behind the range. CAUSE FOUND 2026-12-27, a repeat recording with `towermuts`: rt 4433 the Super Monkey has
  [SkyWarden:RangeSupport, Biohack-Delay, ThunderAbilityRicochet, ThunderAbilityDamage, ThunderAbilitySpeed, Biohack-Damage, Camo_Override], all of priority 1. `Camo_Override`, always there,
  stands behind the range; ours doesn't have it in `mutator_list`. Rule not written: next, which tower gives Camo_Override and when it goes on. ANSWER 2026-12-27: the Super Monkey itself, x-x-2 and up (OverrideCamoDetection.FirstUpdate 58.2 @0x18107f870, in its first Process, for good). Lists: tm_cov_boss_vortex_elite_t3.txt in the side-session notes.

### cov_bosses, left after 2026-12-26

- vortex_t5 rt 2297: Corvus's Spirit loses its body, has a new one the same frame, gone at 2298, next at 2357 (rate 60 frames). Which model change does it is not
  known (`corvus_rebody`); heroes'.
- bloonarius_elite_t5 rt 1592: Ddt 72648, blown back by a Superstorm (76636, 100 damage) at 1591, loses 160 more at 1592; TD credits the Druid 5-0-0, no H
  line and no projectile made for it, its only DamageOverTime is CarpetSpikes (last tick 1590).
- Object pool check: Factory`1.Flush in 58.2 is @0x181eaaa50, Create @0x181eaa170 (shared generic code). A replay of the recording's PO / X destroy / FF
  lines through that rule gives the game's objects to the last one (15831 of lych_elite_t5); a pointer seen before with an empty pool is a new object at a
  freed address.
- **x_hero_strikerjones rt 302 (2026-12-26): P-JONESSLOT is right in kind but finds nothing here** (replayed: 11.25 with it on and off, the game 10.5). Lists of a repeat recording (TM lines, `id;priority;number`):
  the Super Monkey 5-0-0 at rt 1 [StrikerJonesProjectileRadiusBuff 11, "" 10, RateSupportBombExpert 9, "" 8, TempleBonusCashMajor 3], from rt 2 [11, "" 10, "" 15, 9, "" 8, 3]; its plane when made (298) [10, 9, 3, 8, 15, 11], which is
  the parent's list put in one by one at len / 2; a frame later its own zones' go in at the middle: [10, 9, 3, TrueTempleRange, TrueTemplePierce, ...], so x 1.25 comes before + 3. Ours has the parent as
  [BombExpert, AddBehaviorToTowerSupport, SupportRemoveFilterOutTag] (DBGMUTLIST): TempleBonusCashMajor, the radius buff and the nameless 15 are missing (the first isn't in game.json at all, the
  second is, as `proj_radius`), and the order they came in is radius, 8, 10, 9. All six are needed: with five the plane's x 1.25 falls behind the + 3 again.
  The radius buff is `bases: [MortarMonkey]` in game.json, so our lists only have it on Mortars; the game's list has it on every tower. The nameless 15 comes at rt 2, from the frame after the
  temple's others. rt_0454 rt 307 is the same case: P-LEVELSUPORDER (sim-bosses-cov) breaks it (matches with RRBTD6_NO_LEVELSUPORDER=1), most likely because the right order over
  a list with entries missing gives the wrong place; before, two mistakes cancelled out.
  (SOLVED 2026-12-31: P-JONESLIST. The nameless ones of rt 2 are the filters that towers with his AddBehavior one first in their list give all the others.)
  (Open: that list says his entries come in his present level's model order, also on a tower that stood there before he levelled up in the same step: cov_boss_phayze_elite_t1, rt_0454.
  P-JONESBURN takes level order there, which cov_pair_044's burning Mortar needs. One of the two is incomplete; TM lines of a Mortar placed before a levelled Jones would tell.)
  (SOLVED 2026-12-31: P-JONESBURNLIST. Model order holds; that Mortar had the Skywarden's range buff first.)
  (2026-12-30, with P-JONESBURN) Jones's own entries are known now: a tower placed beside a levelled Jones gets them in his model's order, each at count / 2: Rate (Bombs and Mortars),
  the radius buff, "" (tag filter), "" (AddBehaviorToTowerSupportModel, within his range), RateSupportBombExpert; jones_l10_artillery_r40's TM lines fit in full. So in the Super Monkey's list 8 is the
  tag filter's and 10 the AddBehavior one's. Still unknown: the nameless one of rt 2. In the jones_* recordings Jones himself and the Bomb Shooter (61 away, out of range) get it too, the
  Mortar 27 away doesn't. That and TempleBonusCashMajor are what is missing for x_hero_strikerjones; the plane's order follows from the six entries as noted above.
- (SOLVED 2026-12-28, the recording matches in full on 6da9d36f0) **update58/rt_0024 rt 532 (2026-12-26, cause found, not fixed): a direct hit before a later tower's zones.** The Dartling 4-1-0 (placed before the Druid 1-5-0) pops Green 6345 to a Blue
  in its own turn; then the bloon comes within 66 of the Druid and gets the Medium zone and a second Far (mutator list [Close, Far, Medium, LaserShock, Far], which only the
  order shot, Far, Medium gives). Ours takes it into the zones first and deals the direct hit in `instant_pass` after the bloons, so the pop hands Far the new Medium's lastTick
  (-999999999) and Far ticks at once (DBGTICK rt 532: Far prev -1e9; the game keeps 531). Same family as rt_0007 below. A fix has to undo a zone's entries of this frame before a direct hit
  of an older tower and make them after it, for the copies too.
- **rt_0226 rt 2874** (2026-12-26, open): Ace 21765 makes its longer step (1.79 for 1.49) at 2874, ours at 2875; path position 0.763021 on a table edge, looks like rounding.
- **cov_late_r163 rt 2326** (2026-12-26, open): eight frags of the Bomb 5-0-2 (92831-92915, made at 2324 at (37.76, 1.99), radius 3, pierce 7) don't touch CeramicRegrowFortified 82689 (31.0, 4.64; 7.3 away) on their first check, only on the next, though older shots (92752, 92790, 92806) hit it in that very frame; ours touch it at once. 92915 doesn't touch it at 2326 either, from 7.6 away, while 92831 touches 82739 from 10.7, so it isn't the radius.
- **cov_pair_114 rt 3425** (2026-12-26, open): DanD level 3, transformed: his third throw's BaseProjectile (35342, pierce 9, data damage 2) takes three layers off each of nine Greens (TD of tower 471 goes up by 27, no Red left), ours two. No mutator on him (no M line for 471), pierce unbuffed, no taunt or brittle on the Greens (BM: Slow, chipping, Wind), and the `wrath` field isn't in the data for that level. Only shot of its kind in the recording that meets more than one layer; the next one (36507) meets Reds.
- **x_chain_monkeybuccaneer rt 603** (2026-12-26, open; before P-UPGRADEPLANES 421): the Carrier's planes take over gone planes' FighterMovement objects. Made 363 with 604's (gone 300), 483 with 1247's, 543 with 1716's, but 603 is a new one (timer 15) although 888's (gone 420, timer 11) should be left; ours (`fm_pool`) gives it 888's. The generic factory's Flush is not decompiled (FactoryFactory.Flush 58.2 @0x1812e0580 only calls it): decompile that to see what happens to the first of two objects flushed together.
- **_etchk/cmb0758 rt 3193** (2026-12-26, cause known, parked): the Total Transforming Tonic takes the Super Monkey 0-2-3's model, its Darkshift goes and Darkshift.OnDestroy (58.2 @0x18115a500) destroys its `appearEffect`, a stale pointer: the pool had long given that Entity to dart 12143, which vanishes. Only a model of the Entity pool could tell which.
- **_toplevel/rt_0332 rt 2557** (2026-12-26, parked): Corvus' Spirit leaves the zones of a Skywarden 1-5-0 (its own range support and the three Thunder ones of 2393); the game takes his body at 2557, ours at 2558 with all four off. Not simply 'a zone newer than the Spirit sees his move in the same frame': going in, the body goes at 2440 in both. 2557 is also a frame of Corvus' Spirit Walk (every 15 frames), 2440 isn't: look at what his jump does to the Spirit's mutators.
- **cov_pairs/cov_pair_172 rt 761** (2026-12-26): the carrier planes' missiles of 760 at MOAB 421, held by Pat till that frame, start along 0 in the game and turn slowly; ours turn about 153 degrees in their first frame.
- **benjamin_l10_t93 rt 741** (2026-12-26): not a mismatch. The Mac's data set 166 has no `syphon_model`, so P-SYPHONDDT falls back to BADs only; on 172_test it matches. Any Syphon Funding recording needs that set. The other 39 open hero leads first differ at the same frame on both.
- **_toplevel/rt_0232 rt 4964, timing explained** (2026-12-26): DestroyProjectileIfModelChanged.Process (58.2 @0x180fdde40) runs in the body's own place. The wave of 4791 (34263) is newer than body 17378, which goes a frame later; that of 4964 (Heat It Up 37732) is older than body 37754, which goes in the same frame. Open: why Heat It Up put on again changes the model at all (Mutable.ApplyMutation leaves an equal one); perhaps its two mutators, each taken off and put back at len / 2, end in another order (P-MODELORDER). The only recording of 16 with Corvus and Gwendolin that shows it, so no rule.
- **cov_pairs/cov_pair_051 rt 625** (2026-12-26): not Pat: a homing shot of the Monkey Ace 2-0-3 turns for its next target (696) in the frame it hits, ours a frame later.
- **_toplevel/x_hero_strikerjones rt 302** (2026-12-26, parked; P-JONESSLOT): both planes of the True Sun God have 6 x 1.25 + 3 = 10.5, ours (6 + 3) x 1.25. In update58/hr_strikerjones_l20_team rt 285 the same planes have 11.25, yet our mutator lists (DBGMUTLIST=1) are the same in both: AddBehavior, Range, Damage, Pierce, Unfilter, Expert. The pierce lands behind Jones's when the copied list is [Expert, Unfilter] and before it when it is [Unfilter, Expert], so the question is what turns those two round on the temple (Dart 5-0-0 and Bomb 5-0-0 there, Bomb 4-2-0 and a far Village here). rt_0454 matches.
- **more_combo/cmb3666 rt 2005** is the Heli 5-x-0's shot point, one unit in the last place (16.516796 / 16.516798); **cmb0131 rt 2389** Skywarden against Bloonscrapper: neither is a hero's.
- (OPEN; matches with RRBTD6_NOOPMODEL=1, see "P-NOOPMODEL" at the end) **_toplevel/rt_0698 rt 1669** (2026-12-26; was 60, 102, 164): the Spirit's body thrown at 1572, as he flies out of the Village's zone under Homeland Defense, does 17 to a MOAB, ours 15. So the model it is made from had 84 to 132 mana in it; ours is a new order without any (DBGREBODY=1: [Homeland, Range, Visibility, Ddt, DamageType, Rate, silas], cache 33). Orders that would do: 20 ([Range, Visibility, Ddt, Homeland, DamageType, Rate, silas], mana 104) or 27, the one he had (132), if all five came off before any went back on; P-LEAVEEACH's recordings speak against that one.
- (SOLVED 2026-12-28, the recording matches in full on 6da9d36f0) update58/rt_0024 rt 532 (2026-12-26, Druid 1-5-0, Dartling 4-1-0): Green 6345 (a copy made at 527, Close and Far on it, both last ticked at 531) is popped to a Blue by the Dartling's new shot 6691,
  gets LaserShock, and only then the Medium zone and a second Far (BM lists Far twice, BD has Medium at -999999999 behind LaserShock). Neither has ticked at 532. Ours pops it twice more in that frame,
  probably those two ticking at once (not traced). Rules off one by one: only P-ZONESPAWNOWN / P-ZONESPAWNORDER change it, both for the worse.
- _toplevel/rt_0602 rt 2621 (2026-12-26): our Druid gets AcidicMixturePerma at 24 and BerserkerBrewPerma at 519 without a remake of its zones; the first bloon is in a zone at 589, so a remake before that would
  not show in the recording. RRBTD6_ZONERINGFIRST / RRBTD6_ZONECHARGE do not move it (they only reach zones P-ZONECHARGE made again). cov_late_r101: both on 1861 -> 2133.
- **rt_0007 rt 943 (2026-12-26): a direct hit before the target's own burn.** The Microraptor's shot 3141 hits Pink 2865 at (-26.4, -54.92) in its tower's turn, then the bloon's
  own Process pops it by burn (Yellow at another spot). In the clone every direct hit is dealt in `instant_pass`, after the bloons, so the Splash lands 3.7 off, at the Yellow. Needs the
  direct hits of a tower older than the bloon dealt before that bloon's damage over time; one recording so far.
- (SOLVED 2026-12-28, the recording matches in full on 6da9d36f0) **cov_late_r141 rt 1857 (2026-12-26, parked): six ice shards, not ten.** Skywarden 1-0-5's shot 36440 hits a Chilled BAD and EmitIceShrapnel (58.2 @0x180fb96a0) finds 6 targets of the
  10 it wants; the clone also takes DDTs 21525, 28704, 29704 and 31646 (dist 88.6 to 94.6, 30 to 40 from the shot, damaged by it two frames earlier). Every other event with fewer than ten fits.
  Ruled out: their mutators (two Glues, Chilled: chosen elsewhere), early track (segments 5 to 15 are chosen at other times), the filter (BloonFilter @0x180fb90d0: Bad, Miniboss, model +0x9b).
- **cov_late_r107 rt 411 (2026-12-26, parked): a Skywarden 0-1-5's arrow under a Village stops at 67.5, not 78.75.** Shots of rt 101 and 170 go 78.75 (7 frames x 11.25, the village's x1.1), all
  23 from 404 on 67.5 (the loaded maxDistance). Between them the WintersMercyTowerBuff zone's tier goes 0 -> 2 -> 0 (rt 192, 193), so its mutator is put on again (UpdateDamage 58.2 @0x180e2e140):
  probably another place in the mutator order, so that no Clone comes after the range one. Not proven. TravelStraitSlowdown.Process @0x18101c3c0 expires it.
- **cov_pair_194 rt 1229** (2026-12-26): a Microraptor's bite at CeramicFortified 8791, let go by a Gyrfalcon at 1227, hits nothing and stays to the end (10696), Target valid. No shot takes health off 8791 from 1227 to 1235,
  the clone's neither, but the clone's bite is gone. A second bite (29732, rt 2540) stays too: its target had popped in that frame. P-BITEREUSED covers only a reused object.
- **cmb3712 rt 1806** (2026-12-26): shot 8098 of the Skywarden 4-1-0 turns 2.12 degrees once, ten frames out (-0.96 to 1.16), as it meets Yellow 5301; the only shot in the recording that ever turns, and nothing in its model steers.
- **cov_pair_104 rt 2181**: the game puts CamoBlock behind RemoveBloonProperty and HeartstopperBreakPurple, ours at place 1: the clone's `effects` hold each Heartstopper once, the game's list a dozen, so the middle is elsewhere.
- **cmb0702 rt 891** (two sets): the Wizard 0-5-0's Lord Phoenix goes off at 892 in the game, 891 in ours (3591 the second time). Some thirty other 0-5-0 recordings match. It is P-CDREFRACLANDALL (off: matches): the dip lands
  in step 35, where the fraction taken after the count (856.00006 of 2700) loses the remainder; before the count (857) keeps it. But cov_late_r135 (step 36, Heli: 460.00003 of 1500 before, 459 after) and rt_0302
  (step 1462: 1732 of 2400 before, 1731 after) want it after. The potion's last P line is one step before in all three. Its comment's "855.00006" is a step late. Not explained.
- **cov_pair_114 rt 3424** (2026-12-26, heroes): DanDMonke (471, NetTrap since 2896) fires BaseProjectile 35342 at 3424; it destroys nine Greens outright (H .. 0), so it deals 3 or more; ours deals 2 and leaves nine Reds. The hits before it (579 a Blue gone, 1448-3197 Reds) don't show more than 2. Not traced: a level's or a support's damage.
- (Solved 2026-12-26: P-LTUNMOVEHELD.) **rt_0286 rt 4614** (birds): BlackRegrow 76867, popped to Green by 78812 at 4613 and taken by a Gyrfalcon in that frame, stands at 199.5 in the game, 301.83 in ours.
- **_toplevel/rt_0431 rt 3481 (list order only, everything else matches).** Druid 0-5-1's bolt 52560, made in the Druid's turn at 3480, is older than copy 52573, made by a burn's
  tick later in that step. At 3481 the game's bolt pops 50638 (copy 52585) before 52573's own burns tick (copy 52604); ours deals every burn left (`deal_dots`, end of the frame's
  moves) before `lightning_phase`. P-LTDOTLATER only covers what the bolt sees. Needs bolts and burns in one process list.
- **x_boss_{lych,phayze,vortex,dreadbloon,blastapopoulos}_long: list order only, NOT our bug.** These recordings' RoundEnd was aborted with the boss out (BOSSES.md, P-BOSSROUNDFLUSH), so the
  path lists were never flushed. Checked 2026-12-26: the round stays 39 for all 9000 frames and a frame is missing at each round end (vortex 212, 3121, 3864, 4669, 6130), where gaps_boss's go on to 40 with none missing. Being recorded again; don't fit a rule to them.
- 2026-12-26, looked at and left (Ace / Heli / Sniper / late sets):
  - rt_0416 rt 3500: an instant shot of the Sub 2-4-0 whose Target 15332 it destroyed as it was made (15468) lies on the Target's last place at 3499 and 3517 only, on its own start point in between and after; ours stays on the last place. All else matches.
  - cov_pair_172 rt 1742: the Sub's missile 21576 is on Moab 4678, held in Pat's Big Squeeze since 1733, for that one frame, so the Moab was hittable for a moment ten frames in. All else matches.
  - rt_0587 rt 1: the Heli on Geared's gear starts one rounding step off (its speed is the same), from the rotation before the recording, as cmb3073.
  - rt_0675 rt 1222, cmb1247 rt 1746, rt_0026 rt 25, 33, 99, 108: single shots start one rounding step off; 4 of 332 in rt_0026.
  - cmb2507 rt 788: our list's first Wind is a x 2 one where the game carries the bloon at x 1 (P-WINDPOPFIRST doesn't cover it).
  - rt_0147 rt 2195 (a Mermonkey's homing shot 32743 turns back in ours), cov_pair_058 rt 3117 (seven Pinks at the track's start, pushed): not looked into.
  - For heroes: rt_0665 rt 922 (Sauda's Sword Charge, a frame too long), rt_0020 rt 88 and rt_0332 rt 2557 (Corvus' spirit).
  - more_combo4/cmb2368 rt 2423 (Heli 1-0-4 on a turning area, only positions differ): in the first frame its Comanche is in repulsion range our velocity lacks (-0.00067, 0.00117), in the next (-0.00034, 0.00059): at right angles to its way to the destination, not along the repulsion, so not the order of the area's turn and the minis' moves.
  - cov_boss_blastapopoulos_t4 rt 11 (first seen at 125, a Mortar's spread): the game shuffles a list of 40 points again as the Ninja and Sniper paragons are made (at 10; also at 1768, 3147, 3156 ..), ours doesn't. At rt 1 and 2 that list is the Beast Handler 1-5-0's animal's. All later draws are 40 off. For sim-modes.
  - cov_boss_vortex_t4 rt 1682 (Silas's spot off by 0.23): the Beast Handler 5-2-0's fish draws a frame earlier in the game (at 1675 and 1679, ours 1676 and 1680), so Silas gets the wrong two draws. For sim-modes.
  - cov_boss_phayze_t2 rt 961: a Ball Lightning under a Monkey Intelligence Bureau takes a Zebra: P-CANTHITMODEL.
  - cov_boss_dreadbloon_t5 rt 1917 (Druid Paragon) and cov_boss_bloonarius_elite_t5 rt 1229 (Druid 0-0-5): a bloon enters the far Spirit of the Forest zone (BM line) in the frame its ring grows, ours a frame later,
    so its first tick (160; a Ceramic whole) is late too. As P-ZONERINGFIRST, but RRBTD6_ZONERINGFIRST=1, with ZONECHARGE=1 or ZONESTAMP=1, changes neither. In dreadbloon_t5 the zones are made again at 1907,
    the frame after Primordial Wrath (one frame without the mutator), in ours not. For the Druid's session.
  - cov_late_r121 rt 4140: it is Rosalia's shot, not the Phoenix's. After her boost, with only tranced MOABs in reach, she turns to the next one a frame earlier than ours (RM lines, from rt 4108: Bloon 91721 to 102173). Reach 50 + 21: the game asks with the tranced MOABs already moved that frame (91721 at x 28.86, 71.19 away), ours before their move, though the trance (3884) is newer than she is and her boost ended at 3593. Parked 2026-12-27: why her turn comes later isn't known. Also cov_mkcash_01 rt 35462 (2026-12-28): standing at (-92, -78), throw due, only tranced Blue 21568 in reach (25.3 away since long before); the game shoots at it that frame along its spot before the move (38.4264), ours a frame later. No off-track / trance switch changes it.
  - more_combo1/cmb0758 rt 3193 (left, a pooling accident of the game): Total Transformation morphs the Super Monkey 0-2-3, its Darkshift ability goes, and Darkshift.OnDestroy (58.2 @0x18115a500)
    destroys `appearEffect`, kept since the shift of 2389; that object has been used again and is now dart 12143. Needs the game's whole object pool. (XS lines name the caller: tools/il2cpp/who.py.)
  - cov_boss_vortex_t5 rt 2413: Corvus' spirit (MainProjectile 653388) damages two Ceramics that ours leaves. For the heroes.
  - x_int_h_rosalia6 rt 179: Rosalia's ShredHitProjectile 805 comes at (26, 8.2), none in ours. For the heroes.
- _toplevel/rt_0038 rt 2818 (looked at 2026-12-26, left): the Bloonscrapper 0-2-0 at (84, 18) tracks Red 48359 at -93.14857, ours -93.148575, one unit in the last place;
  its suction centre turns with it, so held Pink 60435 is 2.5e-6 off. The frames before and after are equal. The aim's formula with the weapon's ejectX is where to look.
- more_combo2/cmb1332 rt 3463 (2026-12-26, parked): Black 20001, a copy of Rainbow 19426 made at 3372, loses its Freeze to a hit of two layers ("deplete 20001 2",
  then "M add ... Freeze before -1"), so one of its chargedMutators entries had two layers or fewer left. Ours has one entry, put back to 3 by the cascade
  (Bloon.AddMutator 58.2 @0x1812eec30 -> ResetMutatorChargeCountForId @0x1812f49a0, the first entry only), so the Freeze stays and its copy 20458 gets
  a refresh to its own total of 1 frame instead of 90. Ruled out: the time left (a freeze with 45 to go is lost the same way at 897, 1572, 3417) and every COPY / KID /
  THAW / FREEZE switch. Left: a leftover entry of the pooled bloon object (`ObjCharges::own`), which no recorded line shows.
- rt_0383 rt 4060 (cause found 2026-12-27: P-IGNCASCADE; 2026-12-26, after P-ZONESPAWNTWIN): copies 52775 / 52785 / 52795 a vine tick makes at 4059 under two Druids' Far zones are blown back to the parent's spot at 4060, get both zones' Far
  again there (list [WhiteResist, RemoveBloonProperty, Far, WhiteResist, Far, Far, Far]) and burn at once (BD line 4060); ours keep the copied beat of 4059.
- cov_late_r135: rt 653 (P-ADORASQUEEZEEND) and rt 2282 (P-ARROWEXHAUST) solved; next is rt 4212. Pat's Rallying Roar (rt 3591) runs out at 4193; the Wizard 0-5-1's Phoenix flies up to
  Pat again (31.2 off at 4192, 32.7 at 4190) and its shot of 4192 (171658) deals 20 in the game, 23 in ours: a sub-tower entering the zone in its last frames gets no roar. Not solved.
- _toplevel/rt_0147: next is rt 2855, one shot at (-5.898, 45.939) in the game, (-7.278, 46.231) in ours; then the pierce at 3433.
  Cause known: shot 42762 arrives and expires in its own turn, its Explosion 43110 pops lashed Ceramic 42198 at once (45 to 0), and the newer Instant shot 42886 on it finds its Target
  invalid and stays (Instant.Process 58.2 @0x180fe79d0), as P-INSTANTBOLT has it for bolts. Ours places it before the blast. To do: go back to `inst_back`'s spot in `instant_pass` when the
  expiring shot is older than the Instant shot; the blast must carry its maker's place in the list. Only this recording so far.
- more_combo4/cmb2211 rt 2308: Etienne's two base drones rest from 2294; the held Moab 11844 pops to a Ceramic back on the track (7.5, -83.7), which their attack keeps as its
  target, but they don't move for it till 2350 (the Ceramic held again from 2345). Ours start at 2308. Not the segment filing (tried). rt_0675 rt 1222, cmb2994 rt 2766, rt_0587: shots start one last bit off (known family, no cause found).
- cov_paragons/cov_par_icemonkey_high rt 3228 (2026-12-26; P-SLOWREACHSLOT brought it from 909 to here): the Alchemist 0-5-2's potion 54304 (made 3220) turns for its dead MOAB's
  spot a frame later than ours. The Ice paragon's BeamHitProjectile 54376, made in step 3227, takes MOAB 52088 in that step, after the potion's turn; ours in the tower's
  own turn, before it (`bloon_destroyed`, arrive_now). To find: who emits BeamHitProjectile (a beam shot newer than the potion?), and give the kill that place.
- **_modes91/long_mixed_r1_mk rt 4193** (Adora's Ball of Light): answered 2026-12-26: a potion leaves an ability without a projectile alone (P-CDREFRACBREWBARE), so there is no fraction.
  own turn, before it (`bloon_destroyed`, arrive_now). Cause: the beam goes off in the Process of BaseProjectile 54349, newer than the potion (P-BEAMTURN, not replayed yet).
- **_modes91/long_mixed_r1_mk rt 4193** (2026-12-26): Adora's second Ball of Light is used at 4178 in the game, 3142 frames after the first (cooldownFrames 3142), a frame later in ours. Ours gets
  its remainder at rt 2276: an Acidic Mixture lands on her (potion 17176, gone at 2275), P-CDREFRACLANDALL takes the fraction of 1903 after the count = 1903.0001. Of 1904 (before the count) or
  of 1902 it stays whole, and without any fraction too. Open: whether that ability's model changes at all with the mixture (AddAcidicMixtureToProjectileMutator.Mutate 58.2 @0x181504640 against
  Model.IsEqual @0x1813ae950); Ezili's Totem (cov_map_peninsula_r40 rt 19) does take the fraction from the same potion.
- _zz_wide/mermonkey_old__mermonkey_004 rt 598: a recording of an older version (`*_old`), not a bug to chase.
- **play_geared rt 33590** (2026-12-26, open; 45 minutes not spent): the first shot thrown while Geared's gear turns. Tower 5972 (range 40, interval 68) at
  (-82.01673, 48.128212) then; the game's shot leaves (-88.46134, 36.517937) turned -134.65714, which is also the tower's W rotation of that frame. Ours leaves
  (-88.34587, 36.767097) turned -134.827 and the tower stands at -135.0145, 0.1875 (one frame of the gear) further: ours throws from the spot before the turn
  and turns after, the game's radius (13.279 from the new spot, ours 13.2865 from the old) fits neither spot exactly.
- **cov_pair_072 rt 402** (2026-12-26, throw list only, nothing in play): the Desperado 5-0-1's interval goes 7 -> 13 (lastEmission 395 -> 392) at 402, ours
  7 -> 10 at 402 and 13 at 405; from 405 on both have the same timers. Which part of its rate (distance, standoff, Wanderer, sun) is a shot late isn't known.
- **_toplevel/rt_0232 rt 4964** (2026-12-26): the Spirit's body 37754 (made 4961) goes as Heat It Up 37732 (made 4960) ends at 4963, ours lives 36 frames more. The buff is
  a renewal (480 frames, every 360), so nothing of ours changes; at 4791, as it comes on for the first time, body 17378 goes a frame later in both. Creation order explains
  the frame, not why a renewal gives his weapon another model: perhaps the renewed mutators' place in the list, or the cached model's mana. Tried and taken out: a rule for new buffs only.
- **cov_paragons/cov_par_druid_low rt 521**: one shot in one frame, left. Tried: P-RINGDOTBORN counting towers without `attack_born` stamps from their placing (no change).
- **engineer_paragon_bad rt 3171** (2026-12-26, worked out in f32): the Sentry aims from its spot raised 10 at DDT 18959 before its move, -46.84432 + 10.4; the exact
  angle is 0.27 of a step from ours, so it isn't the arc tangent's rounding. The game's -131.74979 needs a target one or two float steps further left. Not found where from.

### Blastapopoulos overheats some frames late (cov_boss_blastapopoulos_elite_t2 rt 1904), parked 2026-12-26

- Game (label = our rt + 1): the towers' last shots are at 1904, the Ace 1-0-5 (280) catches up at 1905, 1907, 2144 and 3107, and the shots burn up from
  2144 to 3105. So it overheats at about 1903: 240 frames of stun, 1200 of heat. Ours (819b98af0, `DBGHEAT=1`) is full at 1908: about 15 to 20 of 6500 short.
- Compared hit by hit with the recording (H lines): every health drop has its +1 in ours (a DoT tick shows one frame later in the H lines), every
  purple-immune first hit from 182 on its +2. The skull's +1625 (1326), the Skywarden's ability +450 (683) and the Snowstorm's -10 (1026) are there.
- Ruled out by code: the Mortar 1-0-5's Explosion asks nothing (RemoveBloonModifiers.Collide 58.2 @0x180ffb6a0 returns on the tag Bad first), its
  StripExplosion and burns have no DamageModel (AddBehaviorToBloon.Collide @0x180fa6400), Sauda's bleed isn't applyOnlyIfDamaged, and hits while the boss
  is invulnerable return before the immunity (PreCheckDamageOutcome @0x1812f3d20). BOSSZEROHEAT and WILLDAMAGEHEAT off change nothing.
- Not checked: Mermonkey 0-5-1's ability at 1025 (abilityTowerFilter), the frames of the skull (1326 to 1447), the decay at tier 2's maximum.
- cov_boss_blastapopoulos_elite_t4 rt 1220 is another cause (ours holds no overheat before 4735): the Ace 5-0-0 (834) catches up at 1221 and 1243, after the
  boss's debuff at 1199.
- cov_boss_bloonarius_elite_t5 rt 1592 (nobody's until now): Ddt 72648, in the Druid 0-5-0's Far zone since 1574, is caught by a Wind in step 1591, which moves
  its distance from 230.92 to 157.79 (same spot, another loop of the track). BM lines: Far gone at 1591, still gone at 1592, on again at 1593. Ours: on at 1591,
  gone at 1592, on at 1593. The game takes 160 off it (166 -> 6) from 1591 to 1592, no HP line; 160 is that zone's first tick (Moabs at 1142 to 1157, MoabFortified
  80680 at 1672, each one step after the zone goes on). Ours deals it at 1594 only and leaves a CeramicRegrow. The exit fits "the zone reads the segment lists after the
  collisions"; the tick at 1592 without the zone's mutator in either snapshot isn't explained. Next: Zoned.Run against the wind's new segment.
- cov_boss_bloonarius_elite_t4 rt 472: not looked at (a shot 0.006 off).
- rt_0038 rt 2818: one frame of 3500: Pink 60435, held by a Bloonscrapper (chipping_mutator, being taken in), at y 11.693133, ours 11.6931305 (x equal, 2817 and 2819 equal). Rounding in the held bloon's spot.
- cov_boss_bloonarius_elite_t4 rt 471, more: shot 15573 (ShardSpawnerSpawner, the Ice Monkey Paragon's), Target Bloonarius 652, leaves (-83.45, 31.06) at -133.83, ours at -134.02;
  the boss's spots agree in both at 466 to 473. So the aim point differs, not the boss.
  On Geared: the child is one gear turn (-0.1875) past its parent 15489 (-133.644) in the game, two in ours. `spawn_exhausted` reads the tower's `game_rot` after `logic_spin` has turned it
  that step. CAUSE FOUND: the attack's own rotation, which follows the tower's a turn later (P-ATTACKTURN).
- x_boss_{blastapopoulos,phayze,lych,dreadbloon}_long (_zz_rtf, _zz_ph2; list order only, from rt 840, 3044, 3108, 3947): as x_boss_vortex_long above. blastapopoulos and phayze looked at: the game's
  list turns back to front when dead bloons leave it at a 60-frame flush, ours had dropped them earlier. All five have no `# profile_` header lines, so probably an older
  game's (INFERRED, not proven). To be made again on 58.2, not matched; if a new one still differs, P-BOSSROUNDFLUSH is wrong for these.
- **rt_0549 rt 3430** (2026-12-26, not solved): the T Rex's Stomp (Beast Handler 0-4-0) is cast after 3429, ours after 3431. It is the cooldown, not a target: 40 s take
  2636 frames (793 to 3429), 236 of them probably lost to renewed models (P-CDREFRAC); ours has two more such renewals of the beast. Which ones isn't known.
  2026-12-29: the 236 are Biohack's two shut-offs (cast 593 and 2393), not renewed models: ours holds the count for 119 frames each (1075-1193, 2875-2993), the game's sum is 118 each (or 119 and 117). The other towers it hits
  start again at 1194 as ours do. A beast isn't always held 118: cov_boss_bloonarius_t3's Giga STOMP (1500) comes after 1620, 1619 and 1619, so 119 there (and one rounding). Open: what tells the two apart (there a 0-5-1; here a 0-4-0 in a Village 3-0-1's range).
- **cov_pair_058 rt 3117** (2026-12-26, Skywarden 4-0-2 beside a Bloonscrapper 3-0-1): Rainbow 42672 [Wind, Slow, Wind, Lash, chipping] loses 3 layers at 3115, seven copies. The first two (42910, 42921, still chipped) circle with the lash (offTrackCount 2); the other five (42932 .. 42976, not chipped, [Slow, Lash, Wind, Wind, Wind]) have offTrackCount 1 and go straight to the track's start at 4.10 a frame, 3 x their speed (WM), ours at 1 x. All seven got a WindlashBehavior (WI, applyWind True). The 3 x is the Bloonscrapper's eject wind (P-SCRAPKIDFIRST). Open: why those five aren't held.
- **rt_0332 rt 2557, rt_0232 rt 4964** (2026-12-26, Corvus): the Spirit's body goes a step or more before ours. rt_0332: as he flies out of a Skywarden 1-5-0's zone in Stormbringer, his ranges change only at 2558 (DBGATT the same), the body went in step 2557. rt_0232: with a second Heat It Up on him (put on at 4481 and 4961), ours keeps the body. Both want the Spirit's mutator list (recordings with `towermuts`).
- **P-BIRDSTUNALOFT** (2026-12-26, off; RRBTD6_BIRDSTUNALOFT=1): a flying bird free of its handler's shut-off a frame sooner takes cov_pair_196 from rt 1193 to 2993, but cov_boss_bloonarius_t3 differs at 1253 with it, not 1691. What tells the two birds apart isn't known (one was over no tower).
- **Slowing shots that stop short: cause found, rule not written yet** (2026-12-26; cov_late_r107 rt 411, rt_0549 rt 663, cov_mk_19 rt 2756). `TM` lines of the real game (towermuts): TravelStraitSlowdownModel.Clone (58.2 @0x181550320) works maxDistance out anew and every mutator changes a Clone of the model before it (BehaviorMutator.MutateFromCache @0x1812703c0), so the range that goes on LAST in the list isn't in maxDistance; one with any mutator behind it is. cov_late_r107's Skywarden 245: Range:Support last at 411 (67.5), FrozenBloonInRadiusDamageBuff0 behind it at 101 and 170 (78.75); rt_0549's 754 and 632: Range:Support last; cov_mk_19's 237: SilasColdchainRangeBuff last. P-SLOWREACHSLOT is the same rule for Thunder Charge only. Needs each Skywarden's own list kept over time (DamageBasedAttackSpeedN, StatePoppedBasedPierce and FrozenBloonInRadiusDamageBuffN come off and go in again at half the list), as `ZoneModels.list` does for Druids. Not the cause of sky_205_village_r102 (its Range:Support is never last).
- cov_bosses/cov_boss_dreadbloon_elite_t5 rt 1309/1310 (looked at 2026-12-26, left; Spike Factory 0-5-0's CarpetSpikes burn): 14.25 less than the game, exactly three whole Ceramics
  (95 layers x 0.05 each), and three Ceramics too many, at the entrance. In the game the Ceramics 21846, 24264, 24275, 24286 (made in the frame before; the copies' CarpetSpikes last
  tick is -999999999, so they burn at once) and 24100, 24111, 24122 (Moabs popped in this frame) are all gone: 7. Ours pops 4 with pay; its copies 4119-4121 carry last tick 1260, not "none".
- more_combo5/cmb2507 rt 787/788 (looked at 2026-12-26, left; Skywarden 4-0-2): Blue 2329, popped from White in the collision pass by five wind shots, moves one wind step (0.73), ours two; its
  mutators go from [Lash, Wind, Wind] to [Wind, Lash, Wind].
- cov_bosses/cov_boss_bloonarius_elite_t4 rt 471, 1035: why a shot made after the gear's first turn still gives the tower's rotation from before this frame's turn while its beam's first
  projectile stands at the turned place isn't settled from the code (P-SPINSHOTROT follows the recording).

### btd6mod_boh_dartling rt 6: a modded Dartling's homing shot (parked 2026-12-26)

- The mod gives the Dartling's shot TrackTarget (distance 2000, 360 degrees a second, no constant search). rt 4 is solved (P-PTRTHROWHOLD).
- Its Target has no bloon but is valid (PT 423 -1 1): the aimed spot. TrackTarget.Process (58.2 @0x18101a570) steers for any valid Target, so in its
  second frame it turns a little (0.02 degrees at rt 6; shot 465 5.5 degrees at rt 126) and then flies straight. Ours has no spot for a seeking shot.
- Not explained: from rt 15 it turns 6 degrees every frame, counterclockwise in the recording, on and on (PT now "-1 0"), away from both the only bloon (416)
  and the pointer (11.52, -5.8). It looks for a Target every 5 frames only. Next: CalculateDirection @0x181019aa0 and GetNewTarget @0x181019de0.
- No unmodded Dartling shot seeks, so only mods are affected.
- cov_boss_blastapopoulos_elite_t5 rt 4331 (2026-12-26, looked at only): the Bloonscrapper 5-0-1's MoabDamageProjectile 233462, its first after a pause since before
  4200, meets the boss in three frames (HP / H lines, PT 1082 1) without spending its pierce or doing its 50; the next (4346) and every earlier one does. Ours hits.
- cov_boss_blastapopoulos_t4 rt 12 again: everything to rt 124 follows from Ezili's 40 points not shuffled there (the Mortar's shell at 125 is the next synced draw).
- rt_0332, rt_0232 (2026-12-26): recorded again with `towermuts` they are other games (rt_0332's Spirit changes no range at 2558 and its list not between 2499 and 2598), so those lists say nothing about the originals. Still open.
- **x_hero_strikerjones rt 302, a Temple's plane: 6 x 1.25 + 3 = 10.5** (2026-12-26; TM lines): the plane starts with its Temple's list and what its own place gives goes in at the middle. Here it starts with six ([?, x 1.25, cash, ?, ?, radius]), so the + 3 pierce goes behind the x 1.25; hr_strikerjones_l20_team's has five ([?, ?, cash, x 1.25, radius]), so in front: 11.25. The sixth is a mutator without an id that another tower gives the Temple at step 2 (Dart 5-0-0 or Bomb 5-0-0 beside it). A rule without that count (always behind) took x_hero_strikerjones to 4081 but broke hr_strikerjones_l10, _l15 and _l20_team. Needs Jones' radius, both nameless ones and the Temple's cash in the inherited list.
- **Slowing shots, what P-SLOWOWNLIST leaves open** (2026-12-26): an x-x-4/5 Skywarden with upgrades on the first path (cov_boss_vortex_elite_t1, 1-0-5): a mutator without an id stands behind Range:Support from the first step on, another tower's (tm_sky105, a 1-0-5 alone, has none), whose isn't known. All other first-path cases are explained by six more list recordings (tm_cov_pair_104, _058, tm_rt_0438, _0310, tm_x_stack_skywarden, tm_x_chain_skywarden): RangeBasedDamage goes in behind the older towers' supports, and each tower's support has an entry of its own.

## Two Druids 0-5-0: new children popped a frame early (gaps_abil/druid_050_a0_twin rt 144)

- Ceramic 833 pops at rt 143 into children (918 ...) copied with its burns, all three behaviours unticked (BD -999999999).
- In the game each pops exactly two layers at rt 144 (Green left, list order Medium, Close, Far, still shown unticked) and is gone at rt 145; in ours they are gone at 144.
- NO_ZONETWIN (204) and NO_ZONESPAWNTWIN (250) make it worse (145 with all on); no other zone, burn or list switch changes it. Same tower: more_modes/druid_050_halfcash rt 237, one frame, a 0.1 of cash.
- cov_boss_bloonarius_t3 rt 2117 (2026-12-26, sim-types; Beast Handler 0-5-1's Giga STOMP under Benjamin's Biohack of 593): the stomp of 497 goes off again 1620 frames
  later (1500 + 120 shut off), ours 1619: Biohack's boost ends at 1133 with 864 of 1500 left and ours rounds that down (863.99994). No rounding, or one after the count (863 -> 863.00006),
  gives the game's frame. The next two gaps are 1619 in both. So the end of the boost doesn't round a beast's ability before its count; why isn't known (the P-CDREFRAC group).
- cov_boss_vortex_elite_t3 rt 4900 (its only difference, build cd51): Super Monkey 2-0-5's shot 24678 lives 37 frames, ours 36 (every shot of that tower from 4728 on; only
  this one lives long enough to show). Thunder Charge (cast 4431) makes it 7.5 a frame, the Skywarden's + 3 range adds 3 / 4.1667 or 3 / 7.5 of a frame: in the game the
  range stands before the speed in the tower's mutator list. Ours (DBGMUTLIST): [ThunderAbilitySpeed, Damage, Ricochet, SkyWarden:RangeSupport]. Ruled out: the reflection (it
  keeps the life), Darkshift (ATR stays 60). A first mutator can never lose its last place, so either something was on the tower before the range, or the range was put on
  again while an odd number was there (Benjamin's Biohack at 4193 adds two of priority 1, BiohackModel.get_DamageMutator 58.2 @0x1815d4450, which `mutators_here` leaves
  out; its shut-off alone, then range, then speed would do). Next: TM lines of a recording with a Skywarden and Thunder Charge.

### cov_knowledge/cov_mkcash_05 after rt 11242 (2026-12-26, sim-modes, build 1501c644e)

- rt 11242 is solved (P-TOWERSPINORDER). First difference now rt 48757, which comes twice (round 25 -> 26): the Bloonscrapper placed at elapsed 48782 (38, -40)
  is there in the first of the two in the game, in the second in ours; the same from then on. Only the snapshot of the placing frame.
- Next real one: rt 72410, White at 126.9 in the game, popped to two Pinks in ours (cash 1968 / 1969). Not looked at yet.

### cov_paragons/cov_par_druid_mid rt 2013: a seeker turns once more after its Target died (parked 2026-12-26, sim-modes, build 64574c895)

- Shot 26991 (seeking, made at 1871) turns 6 degrees each frame until the state of 2013 (76.9 -> 82.9), then flies straight; ours stops at 76.9.
- Its Target 27370 (CeramicRegrow, 41 health left) is destroyed at once by AcidSplash 28005 (listed under F 2012, the only event of that step; the splash was
  made in the step before by Explosion 27990). PT is "27370 0" from 2012 on and "-1 0" from 2017 (the look every 5 frames).
- Not it (off, the same frame differs): SEEKKILLED, SEEKKILLEDLOOK, SEEKFLAGLAG, DOTKIDSEEK, SEEKDOTLATER, SEEKEXPIREHIT. SEEKLATEKILL, DOTGONESEEK and DOTKIDALIVE are
  needed earlier (521). Next: does the splash hit in its own turn, after the older seeker's (P-SEEKLATEKILL goes by towers only)?
- The state differences from 2105 on may only follow from this shot.
- cov_boss_dreadbloon_t5 rt 2726 (Spike Paragon): a SpikeageddonSpikePile hit of 0 damage changes the Dreadbloon's health by + 1 (again at 3373; elite_t4 + 2 at
  2905, elite_t5 - 4 at 3373; a Projectile of pierce 20000006 + 1 at 5356; at 3488 0). 62 such hits on the Bloonarius: 0. Looks like float rounding of the
  health, only on the Dreadbloon. Not found: Bloon.UpdatedModel's rescale, GetModifiedBloonDamage 58.2 @0x1812f1a10, HealthPercentTrigger @0x1813582a0 to look at.
- cov_boss_dreadbloon_t4 rt 4793: Shrapnel 215458's six targets hang on its pooled object's old emmisionIndex: the creation order class above.
- SOLVED 2026-12-29, P-ZONESPAWNREUSED; cov_boss_dreadbloon_elite_t4 rt 2697: cash 0.3 off, same frame a Purple too many is popped or kept in the list; not looked into further.
- (SOLVED 2026-12-28, the recording matches in full on 6da9d36f0) **rt_0147 rt 2431** (2026-12-27, build c76b38abb; 2855 with RRBTD6_NO_FOLLOWPLACE=1): follower 35479 ends on Moab 34176 and leaves Explosion 35816 and BloonFollowProjectile 35825 at (68.198, 24.247). The game's stay there that frame; ours has one at (67.636, 24.511), where 35825 is to go next. `arrive_follow` skips shots made this frame, so another step moves it; which one isn't found.
- rt_0451 rt 825, rt_0603 rt 3197 (2026-12-27): the last digit of the cash. P-DOTPAYORDER moves neither. In rt_0603 (a Druid's forest) one tick has no made time in ours (-1e9), so it is paid outside the order; the game's 5.4000002 needs another order of 0.4, 0.6, 0.8, 0.8.

## Whole game: fg_hard_protecttheyacht rt 128200 (2026-12-27, claude/sim-types-fg): open, P-SPACEDFLAG didn't fix it

- The only two frames that differ. A CeramicFortified blown to 16 Reds at one spot (139.97, 61.34) at rt 128199; the next frame shot 1685943 (pierce 40, z 55.5) goes
  through all 16 in list order: the first six are popped (pierce 34), the other ten refused (H: health 1, pierce stays), and its twin 1685952 is refused by the same ten.
  1685822, which popped the Ceramic, is refused by all. The clone pops five, not in order (the 1st, 2nd, 3rd, 5th, 9th). Same for all 16: place, radius, z, Wind mutator, lineage
  as recorded (BL), no draws. Not found: what the ten have (their rotation differs, WC lines). No code read yet beyond that.
### Bloonscrapper's MoabDamageProjectile fired before the main attack turns the tower (cov_boss_blastapopoulos_elite_t5 rt 4330), parked 2026-12-27
- The recording's only difference: 50 health on the boss from 4331 on. Shot 233462 has rotation -0.057 (the tower's from before), the boss is 30.0 degrees off, its cone is 58.5 / 2:
  refused on 4330, 4331, 4332. Ours has the main attack turn the tower first (15.757, as P-ROTMAINLAG says is usual), so the shot hits.
- Same thing at rt 1432 of it and cov_pair_203 rt 3054 (matches anyway): main and MoabClose attack both throw on that frame, the shot keeps the old rotation. But at 320, 1265, 1972,
  3057 and all 16 of cov_pair_018 (also first shots, tower idle before) it has the new one. 13 older recordings with a 3-x-x and up were looked at.
- Ruled out: a swapped process order for good (4345 has the turned rotation again); range or rate changing that frame (4330 yes, 1432 and cov_pair_203 no);
  RotateToTarget.updateWeapons (+0x78, set by UpdatedModel 58.2 @0x18110da70: Process @0x18110d630 only lists the weapons again, then turns as ever).
- Not looked at: what stopped the tower before (1310-1432 with its target kept, so paused), Weapon.Process's throw start against the pause's end.

### Silas's Ice Wall list made again too early in the frame (cov_boss_vortex_t4 rt 4175), 2026-12-27
- First real difference: his wall of rt 4201 stands at (79.89, -23.55), ours (76.71, -29.78); the later ones (4575's Blue, his spot) come after it. (rt 3718 is a last digit.)
- Same draws, other owner: the game's label 4175 has the six of the newer sentry 72034 at (0, 0) (our tower 17), then the 14 of the wall's 14-point list; ours shuffles before
  the towers' turns, so the list takes the first six and the sentry the last. His other two remakes (736, 1324) have no other draws that frame.
- Not known: which mutator changes at 4175 (not the stun, camo, totem, shut-off or timed ones: their switches leave the remake there; so `Buff::model_hash` or `brew_up`).
  Next: print model_hash's fields at 4174 / 4175, then give the remake that mutator's place (as LISTS_TURN does for a support's).
- long_mixed_r1_mk rt 26069 (Dart Monkey 5-0-0, tower 425, three shots 216 position frames, no bloon differs): its target dies in the collisions of step 26067, a windup of 4 frames after the throw of 26065.
  Aims: -70.11239 at (-150.89, -22.9), -69.6498 at -149.95, -69.18722 at -149.02 (where it died). The game's Tower.Rotation (W lines) stays -70.11239 from 25825 on, and the volleys of 26000 and 26034, with
  the very same target frame by frame, leave at -69.6498; in step 26067 alone it turns to -69.6498 and that volley leaves at -69.18722. Ours keeps -69.6498 from 26031 on and shoots with it (P-GONEEJECT's branch,
  `lost`). The B, HP, H, AT and W lines of 26031 and 26066 are the same, so what differs is in RotateToTarget itself; read its Process and ApplyRotation (58.2 @0x18110ce60) with that in mind.
  RotateToTarget.Process (58.2 @0x18110d630) turns only while a weapon is in its throw; ApplyRotation (@0x18110ce60) returns without Attack.HasValidTarget: look for what keeps the dead target valid in 26067 alone.
- (OPEN; matches with RRBTD6_NOOPMODEL=1, see "P-NOOPMODEL" at the end) **rt_0698 rt 103, Corvus' Spirit (2026-12-27, parked):** his body goes at 59 and 102 and stays at 120. UpdateAttunmentRates (58.2 @0x1812de0d0) writes the mana's damage into the active projectile's own model; writing it into the
  Spirit's live model instead (P-ATTUNELIVE, RRBTD6_ATTUNELIVE=1) fits all of rt_0698 but not rt_0020 rt 88 (TM lines: list empty again, body 902 of 60 stays). Both fit if the body made in the tick's own frame (60) gets the
  mana as well and the model from before the first zone is the plain one; no caller found that does it (only AddMana, ConsumeMana, the spells, OnBloonDegrade; neither body hit anything in between).
- **rt_0697 rt 2160 (2026-12-27):** P-GALVZONETWICE (a shot of the step after the galvanizing counts twice) was wrong: it broke 12 recordings (rt_0222, rt_0554, cov_pair_036, ..) and rt_0697 itself at 945. Taken out.

## One float step in a shot's angle: cov_boss_lych_t5, engineer_paragon_bad (sim-bosses, 2026-12-27)

- 2026-12-30, P-ROTSUM: the sum IS the rule, with the tower's own rotation; the notes below that rule it out compared raw recorded angles. "By tower" was the Sentry's facing, one step off from the throw that made it.
  It also gives engineer_paragon_bad rt 3171 and 3175 (Sentry 9068, 180 of 180).

- All that lych_t5 (from rt 1752) and engineer_paragon_bad (rt 3171, 3175) still differ in. Counted on single throws of towers standing turned: ours equal in 1668 of 1684
  (lych_t5) and 814 of 816; the others are a float step or two too low, never too high (e.g. rt 1752 sentry 31233, tower 5.073166: game -125.433586, ours -125.4336).
- Decompile: RotateToTarget.ApplyRotation (58.2 @0x18110ce60) sets parentRotationOffset = (additionalRotation + rotation) - tower rotation; TransformBehavior.UpdatePositionFromParent
  (@0x18137f060) adds the parent's back. Taken as it stands, tower + (r - tower) with the W line's rotation: only 1642 and 705 equal (it does give 3171's). Wrapped to +-180 or 0-360: fewer.
- With P-ATAN2F (2026-12-27) the same shots are left, and it goes by tower: Sentries 44582 (lych_t5, 9 of 9 throws) and 9068 (engineer_paragon_bad, 112 of 112) shoot at
  tower + (r - tower) with the W line's rotation, r alone gives 4 and 110; 11689 (137 of 137), 7278 (124 of 124) and 19943 (104 of 104) at r, the sum gives 127, 98 and 88. All are
  Sentries with the same attack (range 50). 31233's two shots of rt 1752 fit neither, nor a rotation some whole or quarter turns away, nor the last throw's. So the tower rotation that
  ApplyRotation reads isn't always the one of the W lines. Next: what sets the two kinds of Sentry apart (who made them, and what Rotation they were made with).
  2026-12-29 (sim-modes): cov_boss_vortex_t4 rt 3718 belongs here (sentry 72697, tower 40.870415: game -88.10371, ours -88.103714; tower + (r - tower) gives the game's). But don't make the sum a rule:
  ApplyRotation (subtracts) and UpdatePositionFromParent (adds) always go through it, yet the sentries at -49 to -162 shoot at angles finer than that sum can give (7278: 33 of 187, 140282: 15 of 129). "By tower" rests on 1 to 5 shots
  each, all with the game's angle a step or two higher, which a sum wouldn't favour. Ruled out: the W rotation + 90 / 180 / 270 / 360 either way. Next: the exact inputs of the plain angle (origin, height, Target) for those shots.
  So the rotation it goes by isn't the W line's in most throws, or not every throw goes that way. Next: whether the odd throws follow a change of Target or of the tower's own rotation.
- **_toplevel/rt_0286, only `weapons` differ (2026-12-27, nothing visible):** Total Transformation ends at 1993, three Desperados with Vagrant get new weapons and shoot at 1994. Their burst sets lastEmission from the rate just worked out: game 50 and 29 frames, ours 66 and 31.
  Those are the rates with no towers near (1.2 / 1.45; x the 5 bloons' and the distance bonus for tower 3): the bloon zone is filled for that shot, the tower zone not yet (2000: 66 and 32, as ours). Not in the code yet found (Zoned base Process 58.1 @0x1828be8d0).
- **cov_pairs/cov_pair_072, only `weapons` differ (2026-12-27, nothing visible):** the Desperado 5-0-1's rate after its shot of 402 is 13 frames in the game, 10 in ours (one 1.333 bonus more, as at 399 and 408); same throws before and after, so next to nothing depends on it.
- **engineer_paragon_bad rt 3171 (2026-12-27, one f32 step on one shot):** the paragon's Sentry (11.92, 60.84, z 0) turns to -131.74979, ours -131.7498. That needs an aimed x of -36.444324; the DDT's -46.84432 + its front circle's 10.4 is -36.444321 (an exact tie, rounded to even). y and the atan2f don't matter.

## Druid Paragon's Spawner skips one spot: cov_boss_blastapopoulos_t5 rt 5377 (sim-bosses, 2026-12-27)

- All that recording still differs in (24 frames, one shot). Its sixteen throws up to rt 5115 take spots 1 to 16 of our first list (192 spots, worked out at rt 131), as ours do;
  at 5377 the game throws at spot 18 (111.66, 87.7), heading 61.766, ours at 17 (92.25, 54.44).
- So one spot at or before 17 has left its list, or its index went on once more without a throw. Not the trees: they don't block (no_block, radius 1; the nearest is 7.24 from spot 17,
  6 + 1 needed), and four of them stand on spots 13 to 16, which would shift it by more. No tower with a weapon comes or goes from 5115 to 5377 but the trees of 5199.
- Ours works the list out again at rt 5115 with no blocking tower come or gone since rt 131 (DBGRANDWHY), so an area change or a blocker that came and went; the list stays the same.
  Not looked at: whether something asks GetTargets once more without a throw while the main attack has no Target (rt 5171 to 5283).
- RandomPosition.UpdatedModel (58.2 @0x181108b90) sets needsToCalcPositions too, so a rate change of the Paragon may work the list out again; ours doesn't do that.

## Whole games: where sim-types stopped (2026-12-27, branch claude/sim-types-fg)
- fg_hard_protecttheyacht rt 128200, open: of a Ceramic's 16 Reds blown to one spot at 128199 the game hits the first six (placed at 173.08 to 162.71) and
  not the ten from 161.04 on. Ours hits the 1st, 2nd, 3rd, 5th, 9th: that fits the distance they were blown back TO, not the one they were placed at.
  P-SPACEDFLAG (cell_dist set in the placing loop) changed nothing; not found out whether the copies miss that code or the hit asks
  another branch of `bloon_nontarget_now` than P-SETPATHFLAG's. Next: print processed / wind_direct / wind_seg / cell_dist of the sixteen there.
- P-SLOWWINTER: done, on beside Villages alone (2026-12-27, sim-fixes-done.md).
- rt_0530 rt 1209 is P-WINDDOTTURN (sim-bosses has it).
- Tried and taken out: P-LTPAYSEQ (druid_250_t60 rt 1065 still differs, rt_0657 newly differed).
- Open: rt_0226__tcrec against rt_0226 (the same scenario, two real runs differ; not looked at); fg_chimps_ravine rt 1 (track arrows).
- Replayed again 2026-12-29 (87ce1be42): match now rt_0021, rt_0059, lg_59, engineer_002_a200_t62, rt_0024, rt_0039, lg_46, rt_0007, cov_map_coveredgarden_r78. Still differ: lg_23 5821, lg_67 2569, druid_502_t93 2901,
  lg_39 3762, engineer_paragon_bad 3171, rt_0003 6, rt_0058 4492, druid_250_t60 1065, vis_icemonkey_t5p 61, rt_0016 3866, rt_0549 3430.
- First differences left of the 49, by cd65 (cd66 not listed again): druid_250_t60 1065; rt_0016 3866; rt_0059 2212; lg_59 8862; rt_0021 3179;
  lg_23 5821; lg_67 2569; druid_050_a0/a1_twin 144; engineer_002_a200_t62 472; druid_502_t93 2902; rt_0024 532; vis_icemonkey_t5p 61; lg_39 3856;
  engineer_paragon_bad 3171; rt_0003 6; rt_0039 2316; lg_46 8550; cov_map_coveredgarden_r78 6791; rt_0007 707; rt_0058 4492.
- **_toplevel/rt_0603 rt 3200 (2026-12-27; the cash sum of 3197 is solved, P-HELDPAYORDER):** Blue 32969, second child of White 32554, is burnt by its Spirit's Far ring at 3200 (lastTick -999999999), ours isn't. Its parent's list is the same as ours but for
  the Bloonscrapper 0-0-4's zone slow, on it twice (BM: Far, Far, Slow -1, Glue, Corrosive, Embrittlement, Slow 16, Slow -1, DamageBoost). Ours keeps zone slows beside `effects` (`zone_n`) and knows the place of one only, so the copy's order comes out as [Far, .., Corrosive, ..]
  and not [Slow, Corrosive, Far, Far, ..]: Far takes the first behaviour's 3195 instead of Corrosive. Needs zone slows in the list itself, with one more each time a copy comes into the zone again.
- **_toplevel/rt_0143 rt 1751 (2026-12-27):** Green 9702, a copy with [Galvanized, Lash, Wind, Wind, Galvanized, Wind, Wind] it inherited, turns three shots (0.3 of the way to (0, 0), their empty Target). It measures its zone from its spot before the wind's step, so its magnet is older than its MoveWithWind;
  ours has it the other way round (`wind_later`). (P-GALVCOPYWIND, out again, only took a copy galvanized by the hit itself.) Needs Galvanized in `WlState::list` (`WlTok`), which for this copy is [Wind, Lash, Wind, Wind, Wind].

## exam_a, graded games of sim-types' group (2026-12-27, branch claude/sim-types-fg)
Cut to just past the first difference (recordings are plain lines; stop at the F line after it), each replays in a minute or two and shows the same difference.
- 005, 001, 036 (rt 54623, 65389, 98504): P-GUNBASE. With it the cuts of 005 and 001 match whole; 036's positions match, its cash is still 5 off from rt 34604
  (game 1195, ours 1190; not looked at).
- 022 (rt 178161), 021 (rt 88454): P-CRITUPGRADE, a Dart Monkey bought x-x-4, `Next(10, 11)` at the upgrade. Not replayed yet; 021 only by its draw at 88444.
- 008 rt 27503, open: Skywarden 6415 at (-28, 56), throw begun 27497, shots out at 27502. The game's W rotation goes on following Red 9157 through the throw
  (-133.7355 at 27499, -133.67091 at 27502, the shot's angle); ours stays at the throw's start, -133.82344. Next: why ours doesn't turn during this throw
  when earlier ones match.
- 012 rt 86735, open: not the Glue Gunner's own fault. Its target, Yellow 76526, is at 483.09155 on the path at rt 86728, ours at 483.25497, so it turns to
  166.391, not 166.447. The replay's bloon check doesn't report 0.16. Next: the first frame where that bloon's distance differs.

## exam_a, sim-bosses' open points (2026-12-27, branch claude/sim-bosses-cov)
- 030: P-NESTLATEATTACK (rt 104547) and P-MARKUNRAW (rt 193527) written, not replayed.
- 026: P-PURSUITINVULN (rt 91026) written, not replayed. The bloon difference at 91053 may follow from it.
- 048 rt 113643, open: Wizard 13016's weapon 3 (rate 90, the Necromancer's by its rate) throws for the first time in the game; ours has no undead then. DBGNECRO's first line is at step 115754
  (that is `sim_elapsed`, not rt). Next: when the game's weapon 3 first stands in the W lines, and what is in our graveyard at that frame. The bloon difference at 113966 may follow.
- 041 rt 242473, open: Projectile 1326503 (BaseProjectile) pops three Moabs (1325667, 1325658, 1325587) in one hit, ours leaves other bloons (first bloon difference 242474; a shot's pierce at
  (24.1, 7.3) is 198 in the game, 195 in ours). Not looked at further. The projectile difference at 105894 is one last digit.
- Churchill's shell with its target gone, exam_a_047 rt 155137: it leaves 0.5 degrees short of the turret (one step of the hull). Ruled out: a lag of the attack behind the
  hull (rt 42337, target dead at 42327, hull still until the shot's own frame: no lag; rt 29446: none seen, the hull turned in both frames). What is
  different at 155137: the dead Target's Bloon object was taken again (AT 667213 -> 0 at 155129, the hull's first step, -> 669259 at 155132); aiming at it once
  more at 155129 gives the angle. Next: what Attack.HasValidTarget (58.2 @0x1810d80f0) says of an object just taken from the pool. (Read 2026-12-27: valid = not destroyed and the
  object's Id (+0x14) still the one kept with frameTarget (+0xf0), so a taken object isn't; the AT line has 0 there. Open: what aims it that once.)
  (2026-12-28: the shell itself leaves in frame 155138 at -102.67446, the base of before that frame's step + 5.509. The Bloon object stays the shell's Target to the end, Ceramic by then.)
  (2026-12-29: frameTarget and the kept Id (+0xb0, +0xf0) are written by Attack.FindTarget (58.2 @0x1810d6030) alone, and only with newTarget (+0xa5) set, which ClearTarget (@0x1810d5a80) does; nothing found
  that calls it in that frame. The same "valid for one frame more" is long_mixed_r1_mk rt 26067. Parked: one shot, 0.5 degrees.)
  (2026-12-29, also ruled out: a reused object that looks valid for a moment. RootObject.Create (58.2 @0x181280bb0) clears the destroyed mark (+0x21) and sets the new
  Id (+0x14) in one call, Destroy (@0x181280ca0) only sets the mark. Next needs a recording with the attack's own fields (+0xb0, +0xf0, +0xa5) each frame.)

  (game 1195, ours 1190): the Beast Handler's Gyrfalcon, bought at Impoppable (F 34633: 1420 to 1195), is 225 in the game, 230 in ours (190 x 1.2 = 228, rounded to 5).
  Its Horned Owl at 39883 is 1030 in both. No other line of that frame gives cash. 225 needs a base of 189 or less, or a small discount. Next: the same purchase in another
  Impoppable recording, and the game's own price (UpgradeModel cost against our 190).
- 022 (rt 178161), 021 (rt 88454): P-CRITUPGRADE, a Dart Monkey bought x-x-4, `Next(10, 11)` at the upgrade. The cuts of both match whole.
- 008 (rt 27503): P-ROTLISTANY, a Skywarden upgraded to 0-2-0. Not replayed yet.
- 012 rt 86735: solved by P-SIBRELEASED.

### Exam games, what sim-types left open (2026-12-27)
- Next first differences on c43074834 (2026-12-27, not looked into unless said):
  - exam_a_012 rt 201801 (one shot's place); rt 202490: Ceramic 727252 takes 1 from AirburstSplit 727216 at 202489 (58 to 57), ours is at 56.
  - exam_a_036 rt 203478: a shot at (-15.837, -8.828), ours (-15.852, -9.767); rt 212567: ours has Red, White, White too many.
  - exam_a_059 rt 155311: seven Pinks at other distances, then cash 0.2 apart at 155314.
  - exam_a_058: every frame matches, only the throws of tower 1's weapons 2 and 3 are swapped (84 / 75 and 3 / 13). Perhaps P-LEVELABILORDER, not replayed.
- exam_a_008 rt 65804 (45 min, parked): Permafrost stays on Black 47459, popped by three layers. Its object has [Permafrost 2, Freeze 2] left from rt 64725 by the same Ice Monkey 5549;
  ours takes the Permafrost off. The game's entry must belong to another mutator object (the Ice Monkey was upgraded at 63389) or another pooled bloon object.
  (2027-01-01, 45 min more: of 111 Permafrosts popped by two or more layers between rt 62000 and 73000, 108 go as they should; only 47459 and 55950 (rt 68643) keep theirs. Between the leftover entry of 64724 and the freeze
  of 65658 the Ice Monkey had a Heat It Up (+1 pierce, immunities; freeze of 65150) and lost it, so its projectile model was replaced and put back. By ApplyMutation's empty-list branch the root model, and so the same SlowModel,
  comes back; the recording says another. Next: which SlowModel object the Weapon holds after a buff ends (Weapon.UpdatedModel @0x180f43470).)

## exam_a games that can't be compared to the end
- exam_a_017: not comparable from rt 44780, where the game sends a Golden Bloon (left out of this version on purpose, docs/DEVIATIONS.md). Everything before it matches: bloons, positions,
  list order, throws, cash (build 3ac5981e7, data 201). List it apart, never as a match.

## Exam games with a hero, left open after hand-over 18

- (Solved: exam_a_024 rt 72695 P-MIBLIST, exam_a_007 rt 137722 P-WEAPONTURN, exam_a_009 rt 118793 P-VAGRANTPUTOFF.)
- (Solved up to hand-over 28: 007 and 012 match whole, 036 every bloon frame; first bloon difference 009 rt 254792, 056 rt 182487.)
- (Solved: exam_a_009, whole since hand-over 29: rt 192073 P-AIMCELLSPAN, 193498 P-HITENDSLIST, 208767 P-HELDPOPROT, 209487 P-CDREFRACTURBOSELF, 221486
  P-BOUNCESPAWNROT, 254732 P-BIRDIDLEROUND, 306436 P-WINLISTS.)
- exam_a_036, small: list order at rt 221233, a position's last digit at 237037, a ShredHitProjectile's pierce at 238738 (0, ours 1).
- (Solved: exam_a_056 rt 150791 P-CDREFRACUCAV, 162389 P-CAMOBLOCKLASH, 162526 P-WLPREADD, 177038 P-DOTBEFORELASHEND, 182485 P-LATCHLASTTHRASH, 189274
  P-BLOCKEDWIND, 189613 P-BLOCKEDTWINWIND, 207782 P-LINEENDDIPDOT, 227544 P-DIPTURN, 164133 P-UCAVNEWLEVEL.) Bloons, cash and lists match whole. Left: rt 224868, 598 frames of the place of
  Etienne's own drone 2188 (not a swarm one): at (-97.1, -58.0), slowing down, its speed across gets a kick of 0.076 in one frame (0.477 to 0.506, 0.430 expected),
  two frames after the last swarm drones of 1171211 / 1171239 begin to go.
- exam_a_024 rt 75964: Yellow 129491 on a wind, Totem's and a Scrapper's slow on it, x 1 ulp off (-106.951645); the first real difference is a MOAB at 102197.
- (Solved: exam_a_055 rt 237445, P-INSTANTALLGRID.)
- exam_a_024 rt 72695 (seen 72713): Obyn's new level gives three 12-point lists, then the Village's 2-3-0 (new: Village:DamageType,
  Village:DdtDamageModifier) two more; ours makes none for it. The Totem's attack has no DamageModel, so why its list is made again
  too isn't clear (game: 60 draws, ours 36).
- exam_a_024 rt 72695, 2026-12-28: the first extra list is P-MIBLIST (level 9 Brambles have immunities, level 20 ones don't). The second list of 12 is the Totem spawner's own (P-SPAWNERLIST, on: a CreateTowerModel never equals another, so its attack is updated after every cloning mutator).
  Ruled out: the Village's range, rate and camo supports and their BuffIndicatorModels are equal by value for 2-2-0 and 2-3-0; Obyn has no FilterOutTagModel for
  Village:DdtDamageModifier (@0x1810bad70); the Totem has no DamageModel; a level alone (60168, 96652) makes only 2 + the round's.
- exam_a_007 rt 137722: the Druid 4-2-0's tornado goes out at heading -59.07 (Ceramic 217086), ours near -164. The game has no target
  in 137721 (its last one, 217710, died), ours takes 217086 a frame earlier.
- exam_a_009 rt 118793: not looked at yet. exam_a_055 rt 237445: the Wall of Fire misses four children made in the same pass; the
  grid holds them (`DBGFILT missed`: fresh, no cell), so it is the pass, not the grid.
- Sauda's swing at a stunned MOAB, exam_a_053 rt 184148 (ours 184149): 27 off MoabFortified 478469, ours 7: the shared flag of Stun:Weak (P-SLOWAFFECTED)
  is on in the game. Ours turns it off at 184143, when the Mortar's blast meets that MOAB last. Ruled out: Arctic Wind as part of the
  model (P-SLOWZONECHAIN; the Reds' models behind it were met at 180512 and 184143). Between the two: Zebra 492440 stunned (60 and 84 frames) and popped to
  Red at 184146, Pinks 492667 / 676 / 685 at 184147, Zebra 492450 at 184148.

## Boss and late-round recordings, open after batch 5 (sim-bosses, 2026-12-28, build 6e35911d5)

- gaps_boss/blastapopoulos_mortar_005 rt 182 (2026-12-28, cause found, left): the boss (413) and the round's first Moab (435) have the same layerId, 441 (BL lines), so a WallOfFire that has hit the Moab takes the boss for
  hit already (HaveAlreadyCollidedWithBloonInLineage 58.2 @0x180fb2840) until its hits are cleared at 184. A boss made in step 1 right after the tower's placement gets its ids from the counter and the counter then goes back by the
  boss's own number (31), so the next entities use the same ones (also blastapopoulos_ninja_005: 436 / 464, then 445). One recording of the set clashes; needs the game's id counter.
- (Solved: cov_boss_blastapopoulos_elite_t4 rt 1784, P-MAGMAPETONCE.)
- cov_late_r141 rt 2001: Glue Gunner 2-5-0 (715) throws at Ceramic 40336, which it glued itself at 1988; ours finds it only at 2003.
- SOLVED 2026-12-29, P-ZONESPAWNREUSED; cov_boss_dreadbloon_elite_t4 rt 2697: one Purple at the track start is popped in its first frame in the game, a frame later in ours.
- lg_23 rt 5821: a seeking shot turns .0318 degrees in the game, .0175 in ours, at one look. lg_59 rt 8862: three shots of a Super 5-2-0 at (74.916, -44.245), ours (74.882, -44.340); not looked into.
- First random draw out of step (the draws before it all agree), ours / the game's: vortex_elite_t1 2826 / 2876 (Engineer 8), vortex_t4 4285 / 4287 (Beast Handler 11), bloonarius_elite_t5 2932 / 2935 (Etienne),
  bloonarius_elite_t4 1009 / 1011, blastapopoulos_elite_t2 1906 / 2143 (Heli 0), cov_late_r121 4257 / 4252 (Beast Handler 11), cov_late_r150 4410 / 4413 (Beast Handler 10), lych_sky_005 2845 / 2901, lg_39 3875 / 3877,
  lg_67 3529 / 3514 (Desperado 1), lg_72 4270 / 4265 (a bloon's draw), blastapopoulos_t4 12 (Ezili's list, above).
  In step to the end: blastapopoulos_elite_t5, blastapopoulos_t2, cov_late_r101, lg_46.

- cov_boss_blastapopoulos_elite_t2 rt 1904 (2026-12-29, build c71cee2d7): the plane of the Ace 1-0-5 (280) makes two catch-up steps (1.2) in the game, at 1904 and 1906; ours the same pair at 1908 and 1910, so one
  event of the boss comes 4 frames late. The second is BOSSPMSWITCH's (gone with RRBTD6_NO_BOSSPMSWITCH), the first isn't, nor AIRMUTATOR's or PLANEREPUT's. No magma pool starts or ends there. Next: the overheat's start.
  (PM lines are labelled one frame higher than the clone's.)
- cov_boss_blastapopoulos_elite_t4 rt 2660 (2026-12-29, build acb51a09a, goes on from 2618 since P-MAGMAOWNPLANE and P-MAGMAVOIDEND): a fireball hits the Skywarden (game 1182) in both, but in the game the Ace Paragon, Bomb and
  Dart Monkey (834, 1144, 1221) are slowed in the same frame (ATR lines), until 4221. All three stand within 30 of Captain Churchill (1023, 54,-44) and none of the Skywarden, and 4221 is 900 after the hit on him at 3321: it looks like his pool from
  a hit at 2659, but his own range stays whole to 3321, and FireballTower (58.2 @0x1813154a0) puts the slow-down on every tower it hits. Not a neighbour's old pool (his ended at 2627), not the stun (resumes at 2733 for all of them).
- (SOLVED 2027-01-01, P-BLOCKEDCHARGE) cmb1332 (simk, Ice Monkey 0-0-5) rt 3462 (2026-12-28): copy 20458 freezes for a fresh 90 in the game; ours copies the parent's freeze with 1 frame left,
  whose refresh gives back that 1 (P-COPYTOTAL). In the game the 2-layer pop has taken the parent's freeze first ("before -1"), as it does for its sibling
  19979 at 3417; both were copied from Rainbow 19426 at 3372, whose entries were [3 (its object's leftover), 2] in ours. The copies must have two entries
  ([3 after the reset, -2]), so their objects had a leftover too; ours gives them objects without one (890, last used by a bloon that died unfrozen), though 31
  bloons popped earlier in that frame left one each. Ruled out: ResetMutatorChargeCountForId (58.2 @0x1812f49a0: the first entry only, back to its own count),
  DepleteMutatorsForNumLayers, CopyMutatorsFromBloon: as ours. Next: the order in which the bloon pool hands its objects out within one hit.
- rt_0003__582_1224 and cmb2982 (Sanctuary, seen at rt 6; 2026-12-28): an acid-pool Alchemist's (x-x-3, 0-0-4) first throw goes to another track point. The draws
  agree (two shuffles, P-ACIDMOVED). The game's target is index 1 (rt_0003: 44.024, 87.721) and index 3 (cmb2982: -106.664, 47.969) of our second freshly
  sorted list; ours takes index 0. Ruled out: shuffles on top of each other, the first list, the unsorted list.
  2026-12-29: the index is proven (the W lines' rotation while the platform moves gives the target to rms 4e-6: cmb2982 (-106.669, 47.969 + 5.77)). The iterator (58.2 @0x181136290) hands out one
  point per look and moves the index on, so the game looked once (rt_0003, Alchemist 2-0-3) and three times (cmb2982, 0-0-4) before the first throw at rt 1. Not walls (Sanctuary has no blockers), not range.
  The other Sanctuary / Geared recordings throw no acid at the start (cmb1641, cmb3170, cmb0841, vortex_elite_t2 match). To do: who looks before rt 1 on a platform (one look per acid model the tower had?);
  a recording each of an Alchemist 0-0-3, 0-0-4 and 0-0-5 there would tell.
- SOLVED 2026-12-29, P-ZONESPAWNREUSED; cov_boss_dreadbloon_elite_t4 rt 2697 (cash 0.3, one frame; 2026-12-28): Purple 8985 goes by its CarpetSpikes burn, copied and never ticked, a frame before ours.
- btd6mod_boh_dartling rt 5 (a mod; 2026-12-28): the game turns the shot by 0.022 degrees once, ours doesn't.
- cov_mkcash_00 rt 19198 (2026-12-28): a Projectile (PO 4883, rot 84.9, at -67.6, -98.1) near the Beast Handler and Engineer that ours doesn't have.
- custom_maps/custommap_zmywrov_bomb_040 (2026-12-28): not a mismatch, the recording is broken: no W, AT or PO line in its 5400 frames, neither tower is there (its siblings lie in _broken_0719). Record it anew or move it there.
- cov_boss_blastapopoulos_t3 rt 4931 (2026-12-28, open): one shot (152700, radius 8, 4.67 a frame, made at 4930 at (6.08, 23.11)) starts 5e-7 off: its rotation is -109.74456, ours
  -109.744576. The same tower's shot two frames before (-109.728745) is exact, and no bloon's position differs. Not looked into: which bloon it aimed at.
- cov_boss_phayze_t3 rt 1824: solved 2026-12-29 (P-SYPHONWRATH: Primordial Wrath's cash mutator sets Syphon's multiplier to 1).
- cov_boss_lych_elite_t5 rt 4119 (2026-12-28, open, after P-DRAINAMMO): only the order of the lists for 3 frames, no bloon differs.
- exam_a_053 rt 229847 (2026-12-28, open, after P-STRIPGRIP, P-SIBFRESH; cause likely): every shot's hits of the frame before are ours, but each stripped bloon (968035, 968026, 968017,
  967933, 966981) loses one layer more in the game, with no H line: GyrfalconPattern.UpdateGrappleDamage (@0x1810f8d00) on what heldBloons still lists. Ours takes a stripped bloon off
  the bird's list (`scrap_collide`). To do: keep it listed (damage, pierce, the end of the grapple) without moving it, and read what ReleaseBloons (@0x1810f80c0) does with it.
- cov_boss_blastapopoulos_t2 rt 4259 (2026-12-28): with game_data step 182 no bloon differs, only one drone's position for 33 frames (-107.88052 for -107.8807).
- update58/lg_39 rt 3762 (2026-12-28, looked at, not fixed): one float step of a carried Yellow's speed, 0.7500001 in the game. Its copy's list is [Wind, Bloonscrapper:Slow, acid]; Arctic Wind, entered a frame
  later, goes in at len / 2 = 1 (Mutable.AddMutator 58.2 @0x181275420), so ahead of the Bloonscrapper's slow; `Bloon.slow_srcs` (P-SLOWLISTSEQ) puts a new zone last. Needs the places of all of a bloon's mutators.
- x_boss_blastapopoulos rt 1025 (2026-12-28, after P-OVERHEATONESPLIT and P-OVERHEATAGELAST; bloons match until 1705): one of the six shots of the overheated Ultra-Juggernaut's split, 24700, starts the same
  (-36.54796, -4.515049, direction -0.83995044 0.5426631) and rebounds one frame later 4e-7 apart: the game goes on along (0.946413, 0.32295898), ours (0.9464131, 0.3229585). A rounding in the rebound, not looked into.
- (SOLVED 2026-12-28, the recording matches in full on 6da9d36f0) update58/lg_59 rt 8871 (2026-12-28, only shots, 81 frames; bloons match to the end): shots 71586..71808 steer at Zebra 69289, held by the Gyrfalcon, lashed and blown (BM [Gyrfalcon, SkywardenLash, Wind]). The game
  always turns for the spot of the frame before; ours does until 8869, then, in the two frames its burn pops it, for a spot of the same frame. P-HELDMOVEDPOP alone doesn't change it. DBGSPOT=1 prints the spots.
- _toplevel/rt_0016 rt 3866 (2026-12-28, open): Rosalia's second Scatter Missile (ability_auto, 2700 frames) comes 2701 frames after the first (AB 911, 3612), ours 2700, so all its explosions lag from there. As
  P-CDREFRACVIGIL: one rounding of her cooldown would do it, but only at certain frames (left: 23, 29, 45, 46, 58, ... of 2700). Not the ends of Rallying Roar / Flight Boost (1488-1496, 3280-3300: no effect). Find what else updates her model.
  2026-12-29: her other uses (593, 2393, 4193, exactly 1800 apart) rule out frames that would round Flight Boost too. Of what happens in the recording only two events are at a frame that fits: 2779-2781, the start of round 44
  (831 left; both heroes get their XP there), and 2794, two frames after the Ace's Ground Zero. Ours rounds nothing of hers from 911 to 3612. A recording with `towermuts` over a round start would tell.
- exam_open/exam_a_053 rt 250594 (2026-12-28, open): Sauda's shot 1187977 takes 6, not 3, off Yellow 1177671 [Bloonscrapper:Slow, ArcticWind, Wind], so that slow's flag (P-SLOWZONECHAIN) is on by then. Over the whole
  recording the only new list in front of that slow about then is Black's [Wind, ArcticWind], of 1187847 (our 254244), Zebra [Wind, Slow] the frame before. Ours sets the flag on it some lines after Sauda's hit, as the
  bloon moves. Open: is the zone's slow put on before the frame's hits (the Druids' zones look after them), or does a copy's half-made list (its mutators go on one by one) set it? The cache's purge (rounds past 80) is not it.
  2026-12-29, ruled out: the zone's turn. Sauda (placed second) is older than the Ice Monkey (sixth), so her strike comes before the Black goes into Arctic Wind; doing that entry in the zone's turn, for towers newer
  than it, changed nothing (removed again). So the flag goes on in the collision pass, before 1187977's first hit. The game's events there, in order: 1187884 pops Black 1177671 (copy 1188013, [Wind, ArcticWind, Slow] at
  the frame's end), Rainbow 1187741 (1188023) and Zebra 1187847 (1188033); 1187891 pops Pink 1177671, Blue 1184636 and Zebra 1187741 (1188045). Next: which of these copies puts the slow on a model it hasn't met, by
  the order CopyMutatorsFromBloon adds them; the frame-end lists don't show the kinds in between.
- cov_boss_phayze_t3 (2026-12-29, build cbfd4c3b7, after P-AIMPULLED leaves out same-frame copies): cash from rt 1824 as above; two shots' places from 3632; tower 32's first throw a frame late (3831), bloons from 3845.
  x_boss_phayze_long__582_1210 rt 3044: 6 frames of list order only, the same on c9c5d1b6e.
- cov_bosses/cov_boss_vortex_t4 rt 3718 (2026-12-29, open): (see the Sentries under P-ATAN2F, same cause) one shot of the sentry at (15.7, 12.37) starts at y 7.9497414, ours 7.94974, its angle -88.10371 for -88.103714, all others alike: a rounding in how the angle is put together.
- cov_boss_vortex_t5 rt 2772: solved 2026-12-29 (P-STUNGRANDCHILD). Next: rt 3595 (open). The Spirit's body made at 3593 hits for 89, ours 94: the Attunement damage of 514 mana, not 580 / 589.
  Game's bodies: 893 (Homeland Defense on, 514 mana) 89; written up to 93 (580) until 2092; the base model again 89, from 2152 94; stunned by the Vortex from 2292, still 94; 3593 (Homeland again, stunned) 89 until
  3915, where the body goes; from 3929 94; 4444, 4474, 4504 (789 mana) 89 again, each for one frame. Ours has one Homeland model (580). HYPOTHESIS, fits all but the end at 3915: the Spirit has two Homeland
  mutators, Corvus's and its own, each with a model of its own (MutateFromCache 58.2 @0x1812703c0), both made at 893; added at len / 2 (SortedListLite.Add @0x1825c0700) its own comes first, but with the stun in
  the list Corvus's does, whose model still has 514, and the stun keeps its own copy of that one. Needs the stun and both copies in `AttuneModels.order` (corvus.rs drops the second of a name). Not known: what ends at
  3915 (Corvus's own stun lasts until 4060). `DBGREBODY=1` prints ours.
  The game's towers in the radius are still until 3916. DBGLOS now prints whom ours stuns and why a sub-tower is paused.
- cov_boss_phayze_t3 rt 2510: P-STRIPWORTH (2026-12-29).
- cov_boss_phayze_t3 rt 2510 (2026-12-29; P-WORTHTWIN, 2026-12-30): Moab 25200, with two TrojanIncreaseWorth and under StripChildren, goes by Projectile 26753 at 2509: the game pays 20.2, ours 0.2. RRBTD6_REC_POPS prints "WORTH".
- cov_boss_phayze_t3 rt 2510 (2026-12-29, open): Moab 25200, with two TrojanIncreaseWorth and under StripChildren, goes by Projectile 26753 at 2509: the game pays 20.2, ours 0.2. RRBTD6_REC_POPS prints "WORTH".
- secret_vengeful_* (2026-12-29): avatar spots, glaive order and the last digit of the cash solved: P-TIERFOOT, P-TEMPLEREMADE, P-TOWNEACH in sim-fixes-done.md.

### exam_a_030, exam_a_033: solved leads (2027-01-01)

The mark that didn't come back is P-STRIPMODEL (the slow of a 2-4-0 spares Moabs, so its end makes no other model); the copies the drones see are P-VISFILLED (made in the collision pass: in the grid; in a tower's
turn: not). P-JAWSCOPYSEG (off) is refuted.
exam_a_030 matches. Open in exam_a_033: rt 189132, Etienne's drones after his upgrade at 189083: their shots made at 189102, 189135 and 189168 live 32 frames (first drone) and 33 (the other two), 30 before the upgrade; ours go
before the frame of 189132. Then a Ceramic's health at 191081. Open in exam_a_048: rt 235277, shot 716742 turned by a Galvanized bloon less sharply than ours (65.2896 against 65.6283); bloons from 248419.

- OPEN secret_vengeful_* (2026-12-29; the god came in _r90 and lotus_trees_vengeful only; every random draw is in step since P-TEMPLESPOTS): the spot of a Sun Temple's mini avatar.
  secret_vengeful_cheap_r60 rt 440 (the first one), secret_vengeful_r60 rt 2800 (the second; the first at 999 is right). Look at which spots RandomPosition.CheckPositions
  (58.2 @0x1811077c0) lists, and when. (secret_vengeful_r90 rt 1009 and secret_lotus_trees_vengeful_r55 rt 1024 were P-GODHOLD.) Not traced yet, perhaps the same:
  secret_adoras_temple_dark_r60 rt 706 (pierce 47, ours 17). Cash differs in the last digit only from rt 1099 (order of adding up).
  Measured since (exe fac72f96b, DBGRANDPOS, four recordings, 21 avatars): 19 land on our list's next spot. Twice the game passes over one: secret_vengeful_cheap_r60 rt 440,
  (16.74, -24.44), 1.7 from the Spike Factory sacrificed at 200; secret_vengeful_r60 rt 2800, (-19.99, -2.2), 0.2 from the Bomb Shooter sacrificed at 700. Spots 3.5 from the
  Ace's old place (19.5, -54.49) and 8 from the Druid's (-27.99, -1.91) are taken. So not the old tower's whole footprint, nor an extra step of the index. CanPlace (@0x181290f00) only
  asks the towers there are, OnTowerCreated (at 300) has the list made again. Cause not found; next: what a sacrifice leaves at the spot, and who filters GetTargets' spots.

## Homing shots pick another target (secret_vengeful_no_legend_r60 rt 1008, 2026-12-29)

Two shots of the sacrificed temple (7746 and 7895, thrown at 1001, both at angle -77.26 until 1007) turn at 1008: in the game 7746 to -91.5,
both going on to the left; ours turn one down-left and one straight up. Everything up to 1007 matches. Not looked into: which target each takes when its old one is gone.
- diamondback/ (2026-12-30, 58.2; 22 of 27 match on 0cf5aaa00), first differences left:
  defence_normal_t3 rt 3056 SOLVED 2026-12-29 (P-ZONESTACKTURN; 21 of 27 match): Blue 99118 walks into the vines' Far zone; in the game its burn is put on that frame and ticks (pops it) the next, ours at once. The only frame that differs. defence_normal_t4 SOLVED 2026-12-30 (P-NONTARGETEMIT).
  defence_elite_t5 rt 2788 (2686 was the Ace Paragon: P-UCAVENDPARAGON): Ceramic 173331 lands on the frame its Spirit of the Forest tick is due and dies; ours has the tick before the landing (4 bloon frames). defence_elite_t4 rt 3181: a BfbFortified's health 2100, ours 2030, then three BFBs' places at 3182; not looked into.
  defence_normal_t5 rt 1260 (1225: P-ROTSUM, 1244: P-CLEAREDLIFT): a Ceramic at 381.5 popped in the game only, with two shots at (-53.28, -23.26); not looked into. defence_elite_t3 rt 2320: a shot's x in the last digit, then a Diamond
  Bloon's health 28 / 27 at 2679. (2026-12-30: 2320 is an Ice Shard, the first of a ring of six at a bloon: direction x -8.742278E-08, rotation -180; ours and the 19 other rings of the game have
  +8.742278E-08 and 180, the other five shards alike. An Explosion and a LightningRod stand on that spot. Not known what turns the sign; too small to cause 2679.) split rt 1885: Shrapnel 136479 (its target died at 1882) turns to Blue 132732 at (-96.8, -60.5), 140 away; ours turns to another bloon.
- cov_boss_vortex_t5 rt 3595 (2026-12-30, parked): the Corvus Spirit's body made as Homeland Defense comes on a second time (used 3591) hits for 89, ours 94. The
  Attunement damage in it is that of 522 mana or less; ours takes the model cached at 893, last written at 580. The base model had 514 from 840 to 2095 and 589 since
  2280, so neither explains it. Bodies made at 894-2093 and 2153 are right. Ruled out: the mutator (CallToArmsModel.get_Mutator 58.2 @0x1815d6860 keeps one), the
  Vortex's stun (2292-4060, nothing on a Spirit), another support (none in reach). Not ruled out: Spirit Walk, used every 15 frames up to 2286 and stunned after,
  giving the Spirit a new root model each time (P-SPIRITLISTS has that only where Corvus's supports change). No TM lines here: a recording with them would settle it.

### A fireball on one tower slows three others too (cov_boss_blastapopoulos_elite_t4 rt 2660), parked 2026-12-30

- Shows as the Ace Paragon's catch-up step at 2660. ATR and W lines: at 2659 the Skywarden (38, -78) is hit (skull 2612), and in the same frame the Ace (80, -42), the Bomb Shooter
  (74, -24) and the Dart Monkey (56, -28) are slowed too; they stay so to 4220 (Churchill's next pool, 3320 + 900). Ours slows the Skywarden only (label 2660, ours is always one more).
- Ruled out: a pool of radius 30 around any spot (the three without Churchill (54, -44) and the Desperado (92, -24) fit only Churchill's own pool, which leaves himself out); a second
  fireball (nobody but the Skywarden is stunned, heat 31% gives one); the Super Monkey's Darkshift moving its pool (its W lines keep (72, -92)); the Skywarden's sub-towers (no stun).
- Odd: a pool's neighbours otherwise come a frame after the hit (1197 / 1198, 1774 / 1775), here in the same one. Churchill's pool (hit 1727) ended at 2627 in ours; the three were all in
  it. Next: what else a MagmaPool does when a tower's model is remade (MagmaPool.Initialise 58.2 @0x1810641a0), and Churchill's list of mutators (a recording with `towermuts`).
- Seen on the way, not proven: P-MAGMAEXITALL marks a tower as lost for every other pool, also ones it isn't in; that matters only when a pool's tower moves.

### The older of two Heat It Ups runs out: a new point list (diamondback_defence_normal_t5 rt 1462), parked 2026-12-30

- First seen as other landing spots of six bloons at 1464; every draw agrees up to 1462 (ours logs it as 1463), where the game shuffles 69 points once more in the Ninja 0-5-2's turn (its Caltrops' list). Ours doesn't.
- Gwendolin's Heat It Up reached the Ninja at 983 (both shuffle 38), a second pulse came at 1421 (no shuffle in either), both lists are shuffled again at 1900. 983 + 479 = 1462: the first one's end.
- The game keeps two entries (VERIFIED-DECOMP Tower.AddMutatorIncludeSubTowers 58.2 @0x180d08150 passes updateDuration 0; Mutable.AddMutator @0x181275420 adds to the end of the list). ApplyMutation
  (@0x1812758b0) goes through the list in order, and one of the same id counts once. When the first goes (RemoveExpiredMutators @0x181277070) the second takes its place, now BEHIND whatever was put on
  in between (at 1189: Fire Storm and a range +10), so the finished model can be unequal to the last (Model.IsEqual) and everything is made new.
- Without anything in between nothing happens: cov_pair_119, pulses at 2783, 3143, 3503 for 480 frames, no catch-up step at 3263 or 3623.
- Not proven: which two mutators don't commute here (two that each add a behaviour to a projectile would). Once that is known the rule is: old entry ends, another one was put on since, both touch the same model.
- Tool: `/tmp/bs_rngdiff.py` on the Mac finds the first different draw; kept as `tools/rec/rng_first_diff.py`.
- diamondback_defence_elite_t4 rt 3202 (2026-12-30, build 040ada95a; was 3181), parked: the two Yellows 59598 and 59607, the first the head and tail throw 60 frames after a
  skull, start (0.0275, 0.0016) and (0.0028, 0.0019) from ours: the origin looks one frame older in the game. The throws up to 3142 agree. Nothing to see; the first wrong random draw is 4788.
- coop_bosses/coop2_bloonarius_normal_t1 rt 595 (2026-12-30, 1545cdfdd; not a co-op cause): Take Aim, Biohack at 593 give the Desperado 2-5-0's rifle a new model; the game's
  Standoff then counts two bloons (85 frames, the next shot at 670), ours one or none (80, 665). From there on the games part. coop2_diamondback_normal_t1 has the
  same abilities at the same time and agrees (80). To look at: which range and which segments that count takes (P-RATESEGS, P-RATESEGSMOAB), and the bloons its filter leaves.
- cov_boss_bloonarius_elite_t5 rt 2968 / 3444 (2026-12-30, dd9606243): cause known, not changed. Heli 0-2-5's three Comanches (ids 794, 833, 872) are made in its own first turn, before Etienne's
  drones (1198-1286, his turn, later in the list); ours come after all towers' turns (`comanche_defence`), behind the drones, whose places `drones_last` gives before the first frame. So a drone's
  shot is made before the Comanches' and hits first. Only when both towers have their first turn in one frame: a recording's start, hardly in play. A fix is for the replay's set-up
  (`drones_last` leaving room for the minis), in cseq and in the towers' order both.
- coop2_bloonarius_normal_t1 rt 595, parked after 45 minutes (2026-12-30, 7bcd0ef08): the change is Biohack's (P-BOOSTRATE, the `model_changed` place). Q lines at 593: distance 3.18 -> 2.12 (x 1.5, the
  whole bonus, as ours), Standoff 2.12 -> 1.4133 (two in sight; ours 1.6, one: only the boss, 88.4 off, in range by its size). At the shot of 585 the game counts one too. So the second
  is as far off as the boss, or is the boss again (P-VISTWICE's two passes?); 31 small bloons within 84 are out of sight in ours, and the full distance bonus says in the game as well.
  The shotgun has no part in it (AT -1 all along). Next: Standoff.GetRate 58.2 @0x180fb8300, and other recordings with a boss in a Desperado's sight as its model changes.
### WHAT IS LEFT OF THE 96 (claude/match-rest, 2026-12-31)
- cmb0758 rt 3193: Alchemist shot 12143 is destroyed by Darkshift.OnDestroy (58.2 @0x18115a500), which destroys its old appearEffect entity; the pool had given that Entity to the shot. Needs
  the game's Entity pool.
- cmb0253 rt 2845: Druid 1-5-0 has a MOAB in reach at 2845, not at 2846 and 2847, again at 2848; ours from 2847. The draws agree; the distance alone (59.68 in, 59.6 out) doesn't explain it.
- x_boss_blastapopoulos_elite rt 2344: the Super Monkey's two sub-planes take the overheat's catch-up step at 2344, ours at 2346.
- vq5c_Blastapopoulos rt 2688: the Sun Temples' planes take a catch-up step on another frame, as x_boss_blastapopoulos_elite and cov_boss_blastapopoulos_elite_t2 rt 1904: one cause, the overheat's start.
- diamondback_defence_elite_t3 rt 2319: one ring of Ice shards in 23 starts at -180 degrees instead of 180 (D -8.7e-8), 1 float step at 2320; the bloons differ from 2698. What turns it: unknown.
- diamondback_split rt 1885: shrapnel 136479 takes its new target on another frame. bloonarius_super_050: last digit of y.
- vis_boss_diamondback rt 2127: positions written to 0.1 only. sound_moabs, sound_abilities rt 1: a Mortar on Geared, turned 5e-4 degrees off as the test starts.
- rt_0603 rt 3200: Blue 32969, a copy of 32545, has its glue burn first and the Spirit's Far burn second, so Far starts fresh and pops it; ours has both Fars ahead of the glue, as zone slows (Bloonscrapper:Slow) aren't entries of our mutator list (P-ZONEORDER approximates). Needs zone mutators in the list.
- druid_250_t60 rt 1065: a bolt's split made before the bloons the step's burns leave was tried and changes nothing; only the cash's last digits differ.
- Not looked at: fg_chimps_ravine (differs from rt 1; all seven towers stand on one spot, 154,000 frames), coop2_diamondback_normal_t1 (list order of Blacks from rt 162).
- Not recordings to go by: lg_72 (its copy matches), custommap_zmywrov_bomb_040 (no W / AT / PO rows), x_stack_mermonkey (artificial), popup_4_state_ouch_towers (no map "#ouch").
- **P-NOOPMODEL, rt_0698 against rt_0130 (2027-01-01):** Silas's FreezeDurationSupport should make no model on Corvus' Spirit (no SpiritTower model of any level has a FreezeModel or ChilledModel; Mutate gives false, MutateFromCache hands
  its input on). rt_0698 (Silas 15 placed first, Corvus 15) fits that and only that. rt_0130 (Corvus 14 placed first, then Silas 19) has that support alone on the Spirit and 450 mana written, and the model Homeland Defense makes at 893 has
  none of it, so the base hadn't got it. Without Silas the base gets it (vortex_t5). `a model for it where it stands alone, none beside others` fits all 424 Corvus recordings, without a reason.
  New recordings (mech_0101: deep_corvus14_then_silas19, deep_silas19_then_corvus14, deep_silas15_then_corvus15): all three match by default and show the same as rt_0130 (20 throws, no mana in the model of 893),
  so neither the order of placing nor the level decides it; what sets rt_0698 apart is the Village's supports beside Silas's. RRBTD6_NOOPMODEL is now the rule in quotes, still off: ApplyMutation 58.2 @0x1812758b0 and
  MutateFromCache keep the root model where no mutator changes it, alone or not. Control wanted: deep_corvus14_no_silas (recq/deep.txt).
- (SOLVED 2027-01-01, P-GALVWINDLIST) exam_a_048 rt 204427, two Galvanized and a Wind in one list. Still not modelled: the second Galvanized's own magnet and chain lightning (AddBehaviorsOrUpdateModels @0x1812735f0 makes a behaviour for each).

## Left after match-rest-4 (2027-01-01)

Solved and no longer open, whatever is said above: ctl_lych_sell, cov_late_r121, cov_pair_072, cov_geraldo_rabbits4, cov_boss_bloonarius_elite_t5, cov_boss_lych_elite_t5,
diamondback_defence_normal_t5, coop2_bloonarius_normal_t1 (history/sim-fixes-done.md, match-rest-4).
- **Blastapopoulos overheats some frames early in the game** (cov_boss_blastapopoulos_elite_t2 rt 1904: game 1903, ours 1908, 15-20 of 6500 heat short; vq5c_Blastapopoulos 2688
  the same). Ruled out: OverheatTrigger.Process / AddHeat / the 25 % of a skull (equal to the decompile); the number of hits on the boss per kind of shot (equal but for those while
  it can't be hit); Mortar's StripExplosion / Explosion (spare `Bad`, and the boss is one), its burns (no DamageModel, AddBehaviorToBloon.Collide @0x180fa6400 asks nothing); the
  Desperado's Blazing Sun area (264 hits by then: one question each would be far too much). Every WillDamageBloon heats the boss once more; its callers in 58.2 are listed by
  scripts/xref.py 0x1812f66c0. A recording with a line per heat change would settle it: no field says the heat now.
- druid_250_t60 rt 1065 / cov_boss_vortex_t4 rt 5240: the order the f32 cash of one frame is added in, one ulp (game 3.0, ours 3.0000002). Each Pink's 0.8 added as one sum gives
  the game's number here; as a rule for all (P-LTPAYSEQ) it broke rt_0657, so it is out.
- diamondback_split rt 1885: the index a pooled shot has (System.Random seeded 1871 + index). diamondback_defence_elite_t4 rt 3202: the boss's turning is one step older in the
  game (Bloon.Process LerpAngle @0x1812f42b0). cov_boss_blastapopoulos_elite_t4 rt 2660: three random draws at 2608 by nobody known (MagmaPool @0x1810641a0, FireballTower @0x18130f870 read).
- Not checked in any recording: on a boss's death (RemoveAllMutators) a sticky bomb's last splash (ProjectileOverTime.OnDestroy); ours has none.
- Not recordings to go by: cmb0758 (a pooled entity's leftover), vis_boss_diamondback (places to 0.1 only), sound_abilities / sound_moabs (a Mortar had begun before the test),
  fg_chimps_ravine (the map's arrows ran before the recorder's restart), rt_0286 (weapon frames only), dartling_400_unlock_mk (an unlock while it runs).
- Need real data 223 or a fresh import of the mod, and match with it: ace_wingmonkey_group / _solo, btd6mod_mph_magic, btd6mod_mry_quincy17, btd6mod_ucf_ultrakill, rp_mod_ucf_ultrakill.
- diamondback_defence_elite_t3: all equal but one Ice Shard at rt 2320-2326 (x by 1e-6). Its rotation is -180 in the game, 180 in ours and in the six other rings of that recording (1831-2171); the other
  five shards of the ring are equal. So the sign of a zero in the ring's first direction; not the pooled shot's last rotation (-10.65), not the killer's (a blast on the same spot, -113.7). EmitOnPop.PreDegrade
  @0x18132bef0 gives no target; Emission.GetDirection @0x180f2e790 then turns (0, 1) by the tower's rotation. Not found.

## Left after match-rest-5 (2027-01-01)

Solved of the above: the older of two Heat It Ups (P-WAVEBEHIND, now proven); "overheats some frames early" for cov_boss_blastapopoulos_elite_t2 (P-DOTIMMUNEHEAT: a burn the boss is immune to heats it).
vq5c_Blastapopoulos was never heat but its planes (P-PLANEZONEGIVER, P-STUNNEDNOZONE).
- cov_boss_blastapopoulos_elite_t2 matches now (P-DOTIMMUNEHEAT, P-OVERHEATSCALE, P-OVERHEATAGESEEK).
- cov_boss_blastapopoulos_t5__tmrec rt 4194 (3434 and 3436 solved: P-BEASTFIRESTUN, P-MAGMAHANDLER): five or more shots near (-45, 107) elsewhere. Not looked into.
- vq5c_Blastapopoulos rt 3586: the magma on the temple (hit 2687) ends while the overheat (3457-3696) stuns everything; its two planes find their path again in ours, not in the game. Then a Fortified Ceramic
  with 120 against 84 health at 4576.
- cov_boss_blastapopoulos_elite_t5 and y_blastapopoulos_elite_t5 rt 4331 (also at a stun's end, rt 1433): the Bloonscrapper 5-0-1's MoabCloseAttack. In the frame its range cut or stun ends, the shot goes by the rotation from before
  attack 0's turn of that frame (heading -0.0572, not 15.757: the boss at 29.87 degrees is outside the cone's half of 29.25, no damage); in all other frames by the turned one (P-ROTMAINLAG). Read:
  RotateToTarget.Process @0x18110d630, UpdatedModel @0x18110da70, Attack.UpdatedModel @0x1810da040. The cause isn't in them.
- cov_boss_blastapopoulos_elite_t4 rt 2660: the three towers are slowed exactly as by Churchill's own pool, 33 frames after it ended, without a hit on him. Open.
- btd6mod_kgb_alch_glue: solved (P-CRITDESC). Of the mod recordings vsc_primary and wgl_rounds_boomer still differ (mods-import.md, "What still differs, and why").
- P-SPARKHEAT is from the decompile only; no recording decides it.
- The V2 and V3 Creepy Idol and the V2 and V3 turret, bottle and the rest: the recorder's CreateTowerAt makes the item's first tower whatever level it is asked for ("ShootyTurretTowerV2" throws every 90 frames,
  the first one's rate; V2 has 48). Only buying them through Geraldo at that level would record them.
- Queued (recq/sanct_alch.txt): sanct_alch_003, _004, _005, _203 for the Sanctuary's acid pools (rt_0003, cmb2982).
