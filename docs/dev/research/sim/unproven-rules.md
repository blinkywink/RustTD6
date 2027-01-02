# Unproven simulation rules, read against the decompile (58.2)

Started 2026-12-24 (session proof-hunt). A rule is **proven** when the game's code says it, not when a recording fits. Addresses are 58.2.
Replays: see the last section; a rule turned on here that lost a recording is off again and says so.

## The model that settles most of them

- `Simulation.Simulate` @0x180bf99d0 runs CollisionChecker and PathManager, then `ProcessRootObject` @0x181280dc0 over one list in creation order.
  `RootObject.Create` @0x181280bb0 appends. **Every behaviour is an entry of its own**: an attack, a zone, an ability, a bloon's DamageOverTime or
  Wind, a projectile's Lightning. What an upgrade or a level adds is therefore at the end (`Entity.AddBehaviorsOrUpdateModels` @0x1812735f0).
- A popped bloon's children: `SpawnChildren.CreatedChildren` @0x181362320 makes each child in turn: object, `Bloon.SetPath`, then
  `CopyMutatorsFromBloon` @0x1812ef650 -> `Mutable.CopyMutatorsFrom` @0x181275fb0 (one by one, sorted in) -> `ApplyMutation` @0x1812758b0,
  which makes the behaviours in that list's order. All of it before the next child.

## Proven: now on (`RRBTD6_NO_<NAME>` turns one off)

| Rule | Recordings | Evidence |
|---|---|---|
| REFLECTSTART | cov_boss_vortex_t3 | ReflectProjectilesInRadiusAction.Process @0x181376170 goes over all live shots from PerformAction's frame @0x181376120 |
| REFLECTBLOCKER | cov_boss_vortex_t3 | ProjectileBlockerCollisionRebound.Process @0x180ff6fd0 is the shot's own, later entry |
| SKULLINSTANT | cov_boss_vortex_t4 | InstantDamageEmission.Emit @0x180f33870 sets Position; DestroyProjectilesInRadiusAction.PerformAction @0x18130e260 |
| SACRIFICEMAKE | cov_boss dreadbloon_elite_t5, bloonarius_t5, vortex_t4 | ParagonTower.Process @0x1810833a0 -> UpdateDegree @0x181087860 -> OnExpire @0x181040770 |
| WRATHOFFPAY (harness) | cov_boss dreadbloon_t5, bloonarius_elite_t5, blastapopoulos_t5, lych_t3 | GetAllAbilities @0x1807d9280, CashPerTowerInRange.CanUseAbility @0x181155bd0, PrimordialWrath.Activate @0x181182570 |
| DEFERAIR | 7 cov_bosses, rt 131 | process list |
| LEVELLISTTURN | cov_boss_blastapopoulos_t4 | process list, ActivateAttack.AddProcess @0x181129860, TrackTargetSupplier.Process @0x1811347d0 |
| BOSSROUNDPILES | cov_boss_bloonarius_t3 | InGame.RoundEnd @0x180dddb60 saves the map (CreateMapSave @0x180dcd270, also with a boss out, up to tier 5); a pile's GetSaveMetaData @0x180fd0080 calls GeneratePoints @0x180fcfb70 |
| TICKPATHLIST | cmb3291 | children model; Path.bloonsList is the bloon factory's own list |
| COPYHOLDEFF | cmb1453 | children model |
| WINDDOTAHEAD (now pubsync's P-WINDDOTLIST, the same rule) | cmb1666, cmb1706, cmb3383 | children model |
| WLCOPYFIRST | cmb3383 | children model |
| BIRDCOPYTICK, BIRDTHAWMOVE | cmb1332 | GyrfalconPattern.Process @0x1810f7b40 / DamageBloon @0x1810f49e0, before a newer bloon's Bloon.Process @0x1812f42b0 |
| SQUEEZESAMESTEP | cov_pair_051 | the hit is in the CollisionChecker, before every Process; Target.get_IsValid @0x180d06b60 |
| FPPSIEND | rt_0533 | Target.get_IsValid; as P-PSIENDTARGET |
| MORPHCLEAR | cmb3721 | MorphTower.FinishActivation @0x181174510 puts the mutator on at once: new Attacks |
| SCRAPAFTERBOLT | rt_0321 | Lightning.Process @0x180ff06d0, ScrapperBloonBehavior.Process @0x181300660 |
| SCRAPAFTERINTERVAL | rt_0636 | CreateProjectileOnInterval.Process @0x180fcb550 |
| LTREFUSEDLAG | cmb1096 | Lightning.Process, MoveWithWind.Process @0x18135a620 |
| RETARGETMROT | cmb0091 | RetargetOnContact.Process @0x180ffdf80; Bloon.SetRotation @0x1812f4e20 turns circles that belong to the shared model |
| KEPTEXPIRE | cov_par_monkeysub_high | Age.Process @0x180fac0c0 -> Projectile.Expire @0x180fb1d20, in the shot's own place |
| MAPRAISE | cmb0650 | CreateProjectileOnBlockerCollide.CollideMap @0x180fc7f90 -> Emission.BaseEmit @0x180f2dd80 |
| ICEKEYFREEZE | silasfreeze_l5_mermonkey040 | IsCheckPassed @0x180fd8f20, GetMutatorsByKey @0x181276510 (had been on; a merge turned it off) |
| ARTILLERYCMD | hr_strikerjones_l10_team | CanUseAbility @0x181149540, Activate @0x181148fe0 |
| WARCRYFIRST | hr_dandmonke_ravine_l15 | Targetting.GetTargets @0x18131ac50 walks the segments |
| FORGETPREV | powers_pro/bfp_pro_top | ClearHitBloonsWhenNoLongerColliding.Process @0x180fc1d90 asks the grid that its own process (@0x181b48e30 -> Fill @0x182abf670) refilled after that frame's collision pass |
| RAYDEADFILL | cmb1478 | the same Fill, before any tower's Process |
| TROJANNOEXTRA | cov_late_r107 (46 -> 411) | BloonWorthMutator.Mutate @0x18153cd90 zeroes additionalCash of a Super bloon (tag 0x20000); GetCashForLayers @0x181307330 reads that model |

## Second round (2026-12-25)

| Rule | Verdict | Evidence |
|---|---|---|
| MTBMOABPOP | proven, on | the mutator's own Mutate (ThrowBloonsActionModel.AddBehaviorToBloonMutator @0x1814b5340) sets its dontRemoveOnBloonDegrade (+0x53 = 1); RemoveAllMutators @0x1812f46c0 skips those |
| SYPHONMOAB, SYPHONTROJAN | replaced by **MOABPLAINPAY** | SpawnChildren.CreatedChildren @0x181362320 runs before DistributeCash.PostDegrade @0x181328e30 and takes all of a MOAB's mutators off, but returns before that when there are no children. So a MOAB that leaves children pays plain, one destroyed outright pays by Syphon and Trojan both |
| SYPHONCASH's x3 | data | SyphonModel.multiplier is 2 at Benjamin 10-19, 3 at 20 (game_data 166, `syphon_model`); BloonWorthMutator.Mutate @0x18159fd30 adds multiplier - 1 |
| **SYPHONDDT** | new | SyphonModel.ignoreTags: below level 18 DDTs aren't downgraded either (Syphon.OnBloonCreate @0x1810d1530) |
| TROJANNOWORTH | its reading was wrong | DistributeCash.UpdatedModel @0x181329130 stores the model in +0x70 too. What CHIMPS takes off isn't read, the condition stays |
| COMMANDERDESC | proven, on | SubCommanderSupport's MutatorTower.Mutate, 58.2 @0x1810b9a60: every DamageModel under the tower whose name doesn't contain "FirstStrike" x damageScale |
| INTVNEWCOPY | proven once corrected, now on | only Path.Process @0x1812af4b0 calls Path.AddBloon @0x1812ac8b0, after the collision pass: that pass's copies are filed, a tower's or a shot's of the same frame aren't. The old version left out both |
| RODLASTFRAME | proven, now on | LightningRodEmit.Collide @0x180fede90 is in the collision pass, before every Process; IsRodAlive @0x1810616d0 only asks for destroyed |
| ZONELATEMOAB, OVERTIMETURN (`RRBTD6_NO_OVERTIMETURN2`) | proven, now on | each behaviour's own place in the process list |
| SHAREDTHROWCACHE | proven, now on | Tower.UpdateThrowCache @0x180d17790 |
| REFRESHRATEEND2, CARRIER_FIRST, WIND57, STANCE57, HERMITE_BASIS, CURVE_FMA, POINTRAISE, BUFFS_AGAIN, TRAIN_EARLY, PLAT_LATE | not rules: switches back to an older or a tried version | can be deleted |

**Decompile trap.** A Ghidra file that says "Changing call to branch" and "Removing unreachable block" has lost what comes after that call.
441 methods in `research/dumps/decomp` are like that. "It never stores X" can't be read off one: look at the raw code.

## Proven different: the exact rule instead

| Old rule | Now |
|---|---|
| TOTEMOWNRANGE | **IGNOREMUTATORS**: IgnoreAllMutatorsTower.FilterMutation @0x18105db90 lets no buff in at all; Ezili's Totem, Obyn's totem, the Buccaneer Paragon's planes and the Paragon sentries have it |
| NOMOABS | right, but FilterWithTags (plural) has no OnlyTargetsMoab of its own (Filter's @0x18052be90 says no), only FilterWithTag @0x180f32600 and FilterMoab @0x180f308e0: a Bloonscrapper's MOAB shot still asks every bloon. That is what cov_pair_122 lost |
| GONEEFFECTBUFF | ProjectileOverTime.Emit @0x18135dcf0: with the tower gone the bomb's own projectile, made at its throw. The clone keeps the buffs the tower had as it went: the same unless they changed in between |
| KCGONEAT | Target.GetPosition @0x180d063e0: a destroyed Target gives lastBloonPosition, set by the constructor @0x180d06610 and by GetPosition itself, but UpdateMovement @0x180fec230 asks a copy (get_target @0x180fb4b00). So the charge heads for where its Target was when the flight began, not for its last layer's place |
| ACIDRESET | only 0-1-2 to an upgrade restarts the count: the potion's emission holds two AcidPoolEmissions, at 0-1-2 one; OnEmit @0x180f260e0 lets the last one decide, AddBehaviorsOrUpdateModels @0x1812735f0 keeps the matching ones and makes the second from 0. So cov_cash_04 resets and cmb2667 doesn't. Data `acid_counters` (152) |

## Still off, and why

| Rule | Verdict |
|---|---|
| DESTROYNOEMIT | the code says the opposite: ProjectileOverTime.OnDestroy @0x18135e540 always calls CheckTick @0x18135db00 (ninja_014 rt 975); cov_boss_lych_t5 rt 332 and gaps_boss/*_ninja_005 show none, cause unknown |
| UNFILED | read (GetTargets @0x18130b070 / @0x18131ac50, PathManager.Process @0x1812abd80) and right, but druid_050_abr loses by it: an older game build. Record that one again on 58.2, then turn it on |
| CDREFRACBEFORE | Ability.UpdatedModel @0x181127ef0, Process @0x181127a00: whether a brew's end or the count comes first is not settled |
| CELLHALFDIAG, GALVSLOT, WINDSLOT, PIERCEINTERVAL, CARRIEDFLAG, CDREFRACENDTURN | replaced by later rules: can be deleted |
| LTCELLIN, ROSASPAWN, BREWAIRRESET, RATEDISTANY, CDREFRACBUFF | wrong: against the code, or against recordings that match |
| VORTEXSTUNTURN | RemoveExpiredMutators @0x181277070 is per tower, in its own turn, so the rule is right in kind; vortex_super_500 rt 1318 needs another cause first |
| LINEFRESH | against the code: the Fill comes after the collision pass (grid process @0x181b48e30), so a copy that pass made is in it. In cmb0569 rt 2170 the pop must have come after the Fill (the Explosion made and hitting in the process pass?): look there |
| CDREFRACTURN | right in kind: a Transform ends in its own tower's turn (RemoveExpiredMutators @0x181277070), and with it the zone goes (Support.OnDestroy @0x1810cffd0), so an older neighbour's ability has counted already (Ability.UpdatedModel @0x181127ef0 rounds after). The clone's version doesn't ask whose zone changed nor whether that tower is the younger: build that, then turn it on |
| SEEKFLAGLAG | right in kind: nonTargetable (+0x218) is a field Bloon.Process @0x1812f42b0 sets after its move, by the kind of then, and a homing shot's search reads it as it stands. It loses hr_adora_quad_l15, also when taken only for bloons that have had a Process: find what the clone's `cell_kind` / `cell_dist` get wrong there |
| SYPHONMOAB, SYPHONTROJAN (2026-12-25) | the shape fits, one link is missing. SpawnChildren.CreatedChildren @0x181362320 takes a MOAB-class bloon's mutators off (RemoveAllMutators) unless its children list is empty, where it returns first: a stripped (Trojan) MOAB would keep Syphon's x multiplier and any other lose it. But DistributeCash.PostDegrade @0x181328e30 pays by the model kept at Initialise (+0x70); UpdatedModel @0x181329130 writes only +0x50, and DoesBehaviorMatchModel @0x181273b50 matches a clone (its name stays empty), so nothing read so far gives +0x70 a mutated model at all, not even for the small bloons' 3 |
| (P-SYPHONCASH, on) | its 3 is hard-coded; SyphonModel.multiplier is 2.0 in the data at most levels, 3.0 in one model: check which recordings have which level before believing it elsewhere |
| MTBMOABPOP (2026-12-25) | against the code: ThrowBloonsActionModel.get_mutator @0x1814cd700 builds "MoveToBoss" with dontRemoveOnBloonDegrade 0 (VERIFIED-DISASM) and it isn't in BloonManager's ignored set (.cctor @0x18130bfb0), so Bloon.RemoveAllMutators @0x1812f46c0 should take it at a MOAB's pop. Yet 368 of 368 pops keep it: look for who puts it back (MoveToBoss.Process @0x181358dc0) |

## Rules on by default without a method

About 300 P-NAMEs are on and marked HYPOTHESIS (371 comments). They match recordings, but nobody has read their method. Not listed one by one here.

Settled by the model above (each object's Process in creation order, @0x181280dc0 / @0x181280bb0): P-LTNTPREV, P-LATEKILL, P-SEEKLEAKED, P-LATEKILLSEEK, P-RELEASEORDER, P-INTVPREMOVE, P-EXPIREORDER, P-TICKORDER, P-BOSSDESTROYUNMOVED, P-BOSSDESTROYAGED, P-BIRDGROW (Grow.Process @0x181350df0, made with its bloon).
Settled by the grid's refill between the collision pass and every Process (@0x181b48e30): P-FORGETGRID, P-LINEFILL.
Same kind, but resting on something not read: P-DOTGONESEEK (a burn is its own entry, made when it is put on, not the bloon's), P-CHILLNEW (when the zone's list is made), P-DOTGONEPSI.

## Replays

Build 1c7033269, game_data with the five fields of step 163 put in, all 38 switches off against on. None newly differ.

- _zz_proof (38 recordings the rules came from), cov_bosses, cov_economy, cov_late, powers_pro, cov_paragons, _hm_team (242): newly match ch_paragon_ninja, cmb0091, cmb1453, cmb1478, cmb3383, cov_par_monkeysub_high, silasfreeze_l5_mermonkey040_r40.
- update58, hero_levels, gaps_abil, gaps_boss, cov_pairs, more_combo5, more_mk, sauda, types_t17 / t20 / t22 / t28 (5,500): newly matches cov_pair_044.
- Unit tests on the Mac: 43 fail, the same 43 as plain pubsync ce75616a5 (files the Mac lacks, and the atan2 in rec_replay.rs, fixed since).
- Again after merging pubsync 1925703eb (build 2af94ed5d, only the 24 switches it lacks; _zz_proof, cov_bosses, cov_economy, cov_paragons, powers_pro, _hm_team, gaps_abil, cov_pairs, gaps_boss, more_combo7, update58): newly match cmb1478, cmb3383, cov_par_monkeysub_high, silasfreeze_l5_mermonkey040_r40; only P-SEEKFLAGLAG lost one, so it is off.

## Still without proof on 2026-12-27 (43 rules marked VERIFIED-RECORDING; the comment at each P-name has its recording)

Tried, with what was found (addresses 58.2):

| Rule | Found so far | Next step |
|---|---|---|
| ZONELASTRUN | TowerExpire.Process @0x1810e38d0 destroys the tower in its own turn; ProcessRootObject @0x181280dc0 skips what is destroyed | does the zone come before TowerExpire in the Totem's behaviours |
| SENTRYPULSE (off) | nothing in PerformAction @0x181332a10, @0x180d08150 or @0x1814cd850 says why | open |
| ENTERZONE (off) | no change on rt_0698 (ATTUNELIVE is taken out) | find a recording that shows it |
| NOOPMODEL (off) | the code says so, rt_0698 fits, rt_0130 speaks against it | both recordings again with TM lines |
| ZONECHARGE (off) | makes cov_late_r101 worse, 210 -> 268 bloon frames | wrong as written |

Nothing noted here beyond the comment (some were looked at before, see verified-recording-rules.md in the session notes): ACIDINDEX, AUTOPLACED, CDREFRACBREWLAND, CDREFRACLANDONCE, CDREFRACTEMPLE, EFFECTDYINGLEAK, FERTPLANE, ICEFRAGLATE (replays only), LATELISTTURN,
MAGMAPETONCE (off), MINIHELITURN (off), OWNMUTSFIRST, POINTPATH, RANGEALTKID, RAYDEADPOS, SCRAPKIDLASHED, SENTRYLATE, SLOWOWNLIST, SPINNEWSHOT (off), SPINSHOTROT, SPIRITRANGE, TRANCECOPYZ,
VOLLEYLISTS, VOLLEYMOVE, WINDTIEPLACE, WLWINDLIST, YOUNGCIRCLE, ZAPNEWKIDS.

Not done: the batch that switches off what stays without proof, with the number of recordings each one costs; switches for the two rules without one of their own
("Heroes only" in P-CDREFRACBREWLAND, Striker Jones's SupportRemoveFilterOutTag beside P-CDREFRACTEMPLE).

Wrong 58.2 addresses: every old body was compared with the 58.2 one and has the same logic; corrected in the comments.

### 2026-12-28: what became of them

Proven, the addresses are in the comment at each P-name: SUBOWNZ, ICEFRAGLATE, FERTPLANE, AUTOPLACED, SLOWOWNLIST, UNITEDSLOT, OWNSLOWSTACK, OWNMUTSFIRST (Obyn's place still from TM lines), LATCHNEW, LEAPLEVEL, LATELISTTURN, ACIDINDEX, EFFECTDYING, EFFECTDYINGLEAK, RANGEALTKID, POINTPATH, BLOCKERDIR, SCRAPKIDLASHED, SENTRYLATE, SPIRITRANGE, TRANCECOPYZ, CDREFRACBREWLAND, CDREFRACLANDONCE, WINDTIEPLACE, WLWINDLIST, ZAPNEWKIDS, POPTRACKMULT, SUBHACKEND, VOLLEYLISTS, VOLLEYMOVE, ROUNDLISTBIRD, YOUNGCIRCLE, SPREADFROMZ, CURVEINV, RAYDEADPOS.

- MIBLISTTOTEM (off) is replaced by P-SPAWNERLIST (on).
- MAGMAPETONCE is on: the leash adds only what HasMutator (the same object) doesn't find.
- FIGHTERCLEARED is on: a carrier plane's attack models have no RotateToTargetModel.
- Removed: SUPPORTBACK (Ezili's Totem has IgnoreAllMutatorsTower, P-IGNOREMUTATORS covers it), GROWBLOCKSTRIP and MORPHENDLIST (off, no recording changed with them).
- Looked at, not settled: CDREFRACTEMPLE (is the Sun God's support on before the first count), SPINSHOTROT.
- exam_a_024 holds to rt 155180 with P-SPAWNERLIST (was 72713): a BFB at 320.5949, ours 322.81784.
- CDREFRACUNFILTER (Striker Jones's SupportRemoveFilterOutTag, now with a switch of its own): its MutatorTower.Mutate among 58.2 @0x1810ba5d0 / @0x1810baa00 / @0x1810bad90 not told apart.
- ZONELASTRUN: TowerExpire.Process @0x1810e38d0 destroys at once; but in the Totem's model TowerExpire stands before both SlowBloonsZones, so its explanation (the zone still runs that step) doesn't hold; the recordings do. Next: how the zone's mutator comes off a copy it never met.
- "Heroes only" in CDREFRACBREWLAND only matters with RRBTD6_NO_CDREFRACLANDALL.
- SENTRYPULSE: solved 2026-12-29 as P-PARAGONSUBPULSE (a Paragon's sub-tower refuses the plain mutator).
- Still open: MINIHELITURN, ENTERZONE, ZONECHARGE (all off).
