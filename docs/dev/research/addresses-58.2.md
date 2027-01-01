# Old addresses in the simulation's comments, compared with BTD6 58.2

Made by `tools/il2cpp/compare_builds.py` (machine code of the old build's method against the installed 58.2's; its head
explains the classes) over game.rs, game/*.rs, game/bosses/*.rs, data.rs, unity_rand.rs, boss_logic.rs, map_logic.rs and
anim.rs. Compared by hand: see "Read by hand". Limits: calls to unnamed functions (generic and
runtime ones) are only counted, a string literal's text is not compared, and a field is known by its offset, not its name.

- same / rearranged: the comment holds for 58.2, only its address is old.
- DIFFERENT: the code changed. Nearly always since 57.4; research/dumps/update/code-diff-*.txt lists what each update changed.
- current?: a 58.2 address whose method's name doesn't stand beside it in the comment.
- no method: a runtime or generic function, or data; not in any build's method list.

## Read by hand

The 62 "DIFFERENT" methods that the update lists (research/dumps/update/code-diff-*.txt) don't name, the 10 without a
counterpart and the 92 "current?" ones. No cited rule is wrong. "Doesn't matter" holds for today's data only. The finding
below is fixed (P-SCRAPNOCAMOBUTTON).

### Finding

**OUR RULE DIFFERS**: the camo priority button of the Bloonscrapper. TargetCamo.GetTsmThemeInfo (58.2 @0x1811103f0: `cmp byte ptr [targetCamoModel + 0x38], 0; jne` -> no info) gives the panel nothing when cantPrioritiseCamoOverride is set, and TSMThemeBloonscrapper.UpdateFromSimInfo (@0x180ee54c0) shows the button only with that info and with info +0x1d (Attack.cantTargetCamo, +0xa2) false. The flag is true on all four Target*PrioCamoModels of all 34 Bloonscrapper tiers that have them. Ours: tools/assets/build_game_data.py:3050 sets prio_camo from the type name alone, renderer/src/hud.rs:2189 shows the button from it, and main.rs / solo_play.rs / game.rs:59900 let it change the target order. Read from code and data, not seen in the game.

### Items 1 and 4: the 62

| method | verdict | why | ours |
| --- | --- | --- | --- |
| AreaTowerRateMutator.Mutate (57.4 0x1810fc100, 58.2 0x1814450c0) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | map_logic.rs:868 |
| GalvanizedBehavior.EmitProjectile (57.4 0x180fede60, 58.2 0x18132cb80) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:16124 |
| BloonDegradeStepper.GetTotalHealthForBloonModel (57.4 0x180fc7ee0, 58.2 0x1813081a0) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:74486 |
| TowerInventory.UseFreeTowerCharge (57.4 0x180fac840, 58.2 0x1812ebb90) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:26734 |
| CrossTheStreamsSimBehavior.GetLineStartAndEndPoints (57.4 0x180e6eaa0, 58.2 0x18124b610) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:19277 |
| Darkshift.EndDarkshift (57.4 0x180e214a0, 58.2 0x1811594f0) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:66596 |
| Darkshift.StartDarkshift (57.4 0x180e22bd0, 58.2 0x18115ac60) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:39160 |
| FrozenBurial.GeneratePositions (57.4 0x180e33470, 58.2 0x181167f40) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:42082 |
| Overclock.Activate (57.4 0x180e49fb0, 58.2 0x18117e390) | refactor | one more argument (0) in the zone-creating call; tier index, hero case and mutator time as before. The callee itself was not reopened (0cfcc9d7f / 47139733a say Zoned is the same) | game.rs:39707 |
| GyrfalconPattern.GetDestinationPathSegment (57.4 0x180dc3fe0, 58.2 0x1810f51c0) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:32067 |
| GyrfalconPattern.UpdateMovement (57.4 0x180dc8130, 58.2 0x1810f92b0) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:30998 |
| CashbackZone.TestPlacementTowerBuff (57.4 0x180d06500, 58.2 0x181031700) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:45204 |
| HeliMovement.ApplyMovement (57.4 0x180d29c30, 58.2 0x1810554d0) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:27947 |
| HeliMovement.GetRepulsionVector (57.4 0x180d2b280, 58.2 0x181056b10) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:30397 |
| LightningRodManager.OnBloonDamaged (57.4 0x180d32ea0, 58.2 0x181061700) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:32946 |
| MoabShoveZone.IsBloonValid (57.4 0x180d3b7b0, 58.2 0x18106b8c0) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:27951 |
| MonkeyTemple.SetTempleSacrificeValuesFromModel (57.4 0x180d42d60, 58.2 0x181073780) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:44237 |
| ParagonTower.CombineInvestments (57.4 0x180d50490, 58.2 0x181080290) | refactor | the same four min() caps in the same order and the uncapped bonus; the degree model is read once instead of four times | game.rs:43330 |
| PathMovementFromScreenCenter.Process (57.4 0x180d578d0, 58.2 0x1810a44b0) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:41976 |
| RosaliaMovement.ApplyMovement (57.4 0x180d81400, 58.2 0x1810b3000) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:29731 |
| RosaliaMovement.EndJump (57.4 0x180d82080, 58.2 0x1810b3c90) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:29914 |
| RosaliaMovement.GetBloonTarget (57.4 0x180d823f0, 58.2 0x1810b3ff0) | changed, we follow it | range 99999 only while isGlobal (+0xc0), else TowerModel.range (+0x64); 57.4 always 99999. Followed in rosalia_track_target; the doc comment on rosalia_target still cites 57.4 | game.rs:29601 |
| SpiritOfTheForest.GeneratePositions (57.4 0x180d93560, 58.2 0x1810c5270) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:25272 |
| SpiritOfTheForest.Update (57.4 0x180d95240, 58.2 0x1810c6f00) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:25331 |
| TradeEmpireBuff.GetMatchingTradeEmpireCount (57.4 0x180da8960, 58.2 0x1810e51c0) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:46040 |
| EmissionRotationOffBloonDirection.OnEmit (57.4 0x180c3b510, 58.2 0x180f2b5d0) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:64068 |
| EmissionClosestOffset.Emit (57.4 0x180c39750, 58.2 0x180f29820) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:63919 |
| CreateProjectilesOnTrackOnExpire.Expired (57.4 0x180caa930, 58.2 0x180fd0850) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:54938 |
| EmitOnDamage.Collide (57.4 0x180cbb8c0, 58.2 0x180fe17a0) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:15144 |
| EmitOnDamageWithState.TryEmit (57.4 0x180cbb160, 58.2 0x180fe1040) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:32880 |
| Pickup.UpdateInputCursorLocation (57.4 0x180ccf840, 58.2 0x180ff5720) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:42642 |
| Windlash.EmitArrows (57.4 0x180cf87d0, 58.2 0x18101e5d0) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:33235 |
| Windlash.EmitWindVacuum (57.4 0x180cf8f10, 58.2 0x18101ed10) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:33294 |
| CritMultiplier.GetProjectile (57.4 0x180c71010, 58.2 0x180f96120) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:14654 |
| CooldownMutator.Mutate (57.4 0x181171710, 58.2 0x1814be720) | refactor | only a stack slot zeroed / two floats copied at once; no branch, call or value differs | game.rs:57245 |
| MermonkeyTrance.PostDegrade (57.4 0x180fbf390, 58.2 0x1812fd9a0) | refactor | adds a call of the empty base method; the copied fields are the same | game.rs:50927 |
| ComeOnEverybody.CheckBuffs (57.4 0x180e6bee0, 58.2 0x1812480b0) | refactor | only a static-class check before TowerSetHelpers.ContainsFlag | game.rs:46322 |
| ComeOnEverybody.GetDiscount (57.4 0x180e6c2d0, 58.2 0x1812484e0) | refactor | as CheckBuffs | game.rs:26269 |
| CashPerTowerInRange.Activate (57.4 0x180e1d820, 58.2 0x181155630) | refactor | Math.Min became its inlined float form; same cash, order and multiplier reset | game.rs:39224 |
| LeapingSword.Finish (57.4 0x180e38070, 58.2 0x18116d470) | refactor | the target is a TrackedBloon (cleared as a struct); pauseCount goes through its setter | game.rs:54461 |
| LeapingSword.Land (57.4 0x180e39230, 58.2 0x18116e610) | refactor | "not destroyed" became TrackedBloon.get_Live, which also compares the ObjectId; ours looks the bloon up by id | game.rs:54459 |
| TargetCamo.Initialise (57.4 0x180dde240, 58.2 0x1811104c0) | changed, doesn't matter | the toggle is copied from the same place; targetCamoModel (+0x68) is new here and is read by GetTsmThemeInfo: see the finding below | game.rs:59896 |
| RosaliaMovement.UpdateMovement (57.4 0x180d85c60, 58.2 0x1810b78f0) | changed, we follow it | no target: destination is the tower Position, 57.4 kept lastDestination (P-ROSAHOME58) | game.rs:29731 |
| StartingShieldModModel.Mutate (57.4 0x1812af060, 58.2 0x181600f30) | refactor | delegate constructor got another address | game.rs:18864 |
| SetAreaActiveAction.PerformAction (57.4 0x180f8e530, 58.2 0x1812cdad0) | refactor | delegate constructor got another address | map_logic.rs:3317 |
| FollowTouchSetting.Attatched (57.4 0x180db8830, 58.2 0x1810f3500) | refactor | an interface call inlined | rec_replay.rs:889 |
| TargetFirstAirUnit.GetTarget (57.4 0x180de26e0, 58.2 0x181114b00) | refactor | Target constructor wrapped in BloonToTarget, which only calls it | game.rs:59498 |
| Spawner.Process (57.4 0x180f745b0, 58.2 0x1812b3e60) | refactor | loops turned round; same emission test, order, tower-set immunity and OnBloonEnterTrack part | game.rs:19920 |
| TowerModel.IsHero (57.4 0x1811b40c0, 58.2 0x181500420) | refactor | ContainsFlag(towerSet, Hero) as before, with a static-class check | game.rs:45148 |
| MermonkeyTrance.Initialise (57.4 0x180fbecb0, 58.2 0x1812fd300) | refactor | calls BloonBehavior.Initialise, which stores the bloon; originalBloonPos still from DistanceToPointInfoBloon (@0x1812fd3d9) | game.rs:1597 |
| Attack.FilterTargetWithLineOfSight (57.4 0x180dacc30, 58.2 0x1810d5d90) | refactor | FilterTarget inlined, then the same IsTargetLineClear | game.rs:25060 |
| RandomPosition.UpdateValidPositions (57.4 0x180dd3470, 58.2 0x181108430) | refactor | TowerModel constructor has one more argument (0) for the dummy placement towers | game.rs:25235 |
| RosaliaMovement.UpdateJump (57.4 0x180d85880, 58.2 0x1810b75f0) | changed, we follow it | one jump state instead of three (P-ROSAJUMP58) | game.rs:29868 |
| TradeEmpireBuff.UpdateMutators (57.4 0x180da9760, 58.2 0x1810e5f60) | refactor | mutator constructor inlined; same cash formula and stack count, field for field | game.rs:46037 |
| Map.SetNumberPlayers (57.4 0x180f5f510, 58.2 0x18129ee30) | refactor | only the jump table bytes; decoded, both give the same cases | coop_areas.rs:4 |
| Spawner.IsRoundOver (57.4 0x180f74180, 58.2 0x1812b3a30) | refactor | closure and delegate differences only | game.rs:85835 |
| Mutator.Mutate (57.4 0x180d79db0, 58.2 0x18104e170) | changed, we follow it | wrong pair: many classes are named Mutator. The real counterpart is RangeMutator.Mutate 0x1811533e0, whose new call our comment there describes (P-ZONERANGELIFE) | game.rs:63508 |
| DailyChallengeModel.ApplyDCToGameModel (57.4 0x18109aa00, 58.2 0x1813d9d50) | refactor | the tier switch moved to TowerData.ReturnMaxTierForPath, + 1: same 5,4,3,2,1 and 0 | challenge.rs:6 |
| LinkProjectileRadiusToTowerRange.OnRangeChanged (57.4 0x180d34730, 58.2 0x181062fa0) | changed, doesn't matter | now picks weapons by Model._name (+0x20) (String.Equals @0x182fe9c90) and sets the display scale; the exporter goes by projectile id. In the 58.2 models no weapon has a matching id and another name or the reverse (304 link models checked) | game.rs:63975 |
| <GetTargets>d__20.MoveNext (57.4 0x180dd9350, 58.2 0x18111de80) | refactor | conditions turned round only | game.rs:25240 |
| PursuitSetting.GetPursuitTarget (57.4 0x180dd1c40, 58.2 0x181106850) | changed, doesn't matter | new: range = tower range with stayInTowerRange, and targets nearer than minimumRange are skipped. In the 58.2 data stayInTowerRange is false in all 78 and no pursuit attack has AttackMinimumRange, so 99999 holds; a mod could set them | game.rs:28532 |
| CashIncrease.OnBloonDamaged (57.4 0x180d05d80, 58.2 0x181030eb0) | changed, we follow it | 57.4 put a mutator on the bloon; 58.2 pays AddCash(nonRegrowLayers x income x multiplier + increase), nothing if cash and increase are 0 (P-TOWN58, pay_hit game.rs:42380). The doc comment still describes 57.4 | game.rs:47546 |

### Item 2: no counterpart

| method | verdict | why | ours |
| --- | --- | --- | --- |
| <GetZoneDiscount>b__6_0 | refactor | now b__8_0 @0x180e2ac80, same comparison | game.rs:47452 |
| <AddDiscountZoneBuffs>d__182 | refactor | now d__184 @0x180e272a0, same code | game.rs:45164 |
| <AddOtherBuffs>d__183 | refactor | now d__185 @0x180e278c0, same but for its own new name | game.rs:45222 |
| <FindDiscountZones>d__180 | refactor | now d__182 @0x180e28a50, same code | game.rs:45169 |
| <GetTowersInRange>d__31 | refactor | now d__33 @0x180e29de0, same code | game.rs:42944 |
| DesperadoMark.PreDegrade | changed, we follow it | gone with popCashMultiplier; DesperadoMarkModel has no such field, the exporter then writes 1 (game.rs:47962 says so). The comment at 14402 still credits it | game.rs:14402 |
| WindlashBehavior.OnDestroy | changed, we follow it | gone: the wind is a mutator of its own and stays (AddWindMutator @0x181379cd0); described at game.rs:33621 | game.rs:33607 |
| WindlashBehavior.ProcessStage1 | changed, we follow it | gone: MoveWithWind carries the bloon | game.rs:33517 |
| WindlashBehavior.StartStage1 | changed, we follow it | now AddWindMutator, same guards (0x2000 unless affectMoab, 0x1000, 0x8000, IsBloonValidForPushback); followed at game.rs:34047. 34022 calls the 57.4 address 58.2 | game.rs:33520 |
| AddBehaviorToBloonInZone.TestBehavior | refactor | now AddMutator @0x181007df0, same AddMutator arguments; the mutator is kept by the zone (+0x78), as P-GROWBLOCKEACH has it. 49926 calls the 57.4 address 58.2 | game.rs:33712, 49926, 51899 |

### Item 3: stale "current?" addresses (the other 90 name the right method)

- 0x180c22180, game.rs:44360: the comment means PierceTowerMutator.Mutate (57.4); in 58.2 it is HeroUpgradeDetails.GamepadAwake.
- 0x180ffeeb0, game.rs:68550: the comment means MoveWithWind.Process (57.4); in 58.2 it is SaudaAfflictionDamageModifier.HasAfflictionTag.

Also wrong: game.rs:59498 calls 0x180de26e0 TargetStrongAirUnit.GetTarget; it is TargetFirstAirUnit.GetTarget. Strong is 57.4 0x180dee870, 58.2 0x18112eeb0, unchanged between the two.

## Table

- current: 1840
- same: 653
- rearranged: 221
- DIFFERENT: 159
- no method: 106
- current (name not beside it): 92
- no counterpart: 10

| result | method | build | old address | 58.2 address | cited at |
| --- | --- | --- | --- | --- | --- |
| DIFFERENT | <GetTargets>d__20::MoveNext | 57.4 | 0x180dd9350 | 0x18111de80 | game.rs:25240 |
| DIFFERENT | AreaTowerRateMutator::Mutate | 57.4 | 0x1810fc100 | 0x1814450c0 | map_logic.rs:868 |
| DIFFERENT | ChimpsModModel::Mutate | 57.4 | 0x1811189b0 | 0x18147c990 | game.rs:42432 |
| DIFFERENT | DailyChallengeModel::ApplyDCToGameModel | 57.4 | 0x18109aa00 | 0x1813d9d50 | challenge.rs:6 |
| DIFFERENT | StartingShieldModModel::Mutate | 57.4 | 0x1812af060 | 0x181600f30 | game.rs:18864 |
| DIFFERENT | WindModel::get_mutator | 57.4 | 0x181203f00 | 0x1815516f0 | game.rs:3231 |
| DIFFERENT | TowerModel::IsHero | 57.4 | 0x1811b40c0 | 0x181500420 | game.rs:45148 |
| DIFFERENT | GalvanizedBehavior::EmitProjectile | 57.4 | 0x180fede60 | 0x18132cb80 | game.rs:16124 |
| DIFFERENT | GalvanizedBehavior::OnBloonDamaged | 57.4 | 0x180feec30 | 0x18132d960 | game.rs:16121 |
| DIFFERENT | GalvanizedBehavior::Process | 57.4 | 0x180feefb0 | 0x18132dd80 | game.rs:67529 |
| DIFFERENT | GiveCashOnPop::PreDegrade | 57.4 | 0x180ff00e0 | 0x18132eeb0 | game.rs:42422 |
| DIFFERENT | Haunt::EmitProjectile | 57.4 | 0x180ff6030 | 0x1813514f0 | game.rs:55176 |
| DIFFERENT | WindlashBehavior::Process | 57.4 | 0x18103c220 | 0x181379f40 | game.rs:33514 |
| DIFFERENT | Bloon::PreCheckDamageOutcome | 57.4 | 0x180fb5650 | 0x1812f3d20 | game.rs:70283 |
| DIFFERENT | Bloon::UpdatedModel | 57.4 | 0x180fb7b40 | 0x1812f6220 | game.rs:765 |
| DIFFERENT | BloonDegradeStepper::GetTotalHealthForBloonModel | 57.4 | 0x180fc7ee0 | 0x1813081a0 | game.rs:74486 |
| DIFFERENT | MermonkeyTrance::Initialise | 57.4 | 0x180fbecb0 | 0x1812fd300 | game.rs:1597 |
| DIFFERENT | MermonkeyTrance::PostDegrade | 57.4 | 0x180fbf390 | 0x1812fd9a0 | game.rs:50927 |
| DIFFERENT | GeraldoShopInventory::CheckInitialReplenishFromRound | 57.4 | 0x180f7e310 | 0x1812bda80 | geraldo.rs:253 |
| DIFFERENT | GeraldoShopInventory::SetStockToMax | 57.4 | 0x180f7fd90 | 0x1812bf490 | geraldo.rs:279 |
| DIFFERENT | TowerInventory::GetFreeTowerCount | 57.4 | 0x180fa9ce0 | 0x1812e90d0 | game.rs:26278 |
| DIFFERENT | TowerInventory::UseFreeTowerCharge | 57.4 | 0x180fac840 | 0x1812ebb90 | game.rs:26734 |
| DIFFERENT | EnablePathTargetZoneAction::EnablePathTargetZone | 57.4 | 0x180f7c900 | 0x1812bc020 | map_logic.rs:900 |
| DIFFERENT | SetAreaActiveAction::PerformAction | 57.4 | 0x180f8e530 | 0x1812cdad0 | map_logic.rs:3317 |
| DIFFERENT | DartTime::Activate | 57.4 | 0x180f32170 | 0x1812726f0 | powers.rs:783 |
| DIFFERENT | Thrive::Activate | 57.4 | 0x180f42a60 | 0x1812826a0 | powers.rs:773 |
| DIFFERENT | TrackPower::CreateProjectile | 57.4 | 0x180f43420 | 0x181282fc0 | powers.rs:792 |
| DIFFERENT | ComeOnEverybody::CheckBuffs | 57.4 | 0x180e6bee0 | 0x1812480b0 | game.rs:46322 |
| DIFFERENT | ComeOnEverybody::GetDiscount | 57.4 | 0x180e6c2d0 | 0x1812484e0 | game.rs:26269 |
| DIFFERENT | CrossTheStreamsSimBehavior::GetLineStartAndEndPoints | 57.4 | 0x180e6eaa0 | 0x18124b610 | game.rs:19277 |
| DIFFERENT | Ability::Process | 57.4 | 0x180dfafc0 | 0x181127a00 | game.rs:57032 |
| DIFFERENT | AbilityDamageAll::Activate | 57.4 | 0x180df6800 | 0x181122d10 | game.rs:41293 |
| DIFFERENT | Biohack::Activate | 57.4 | 0x180e16da0 | 0x18114a250 | game.rs:41751 |
| DIFFERENT | CashPerTowerInRange::Activate | 57.4 | 0x180e1d820 | 0x181155630 | game.rs:39224 |
| DIFFERENT | Darkshift::EndDarkshift | 57.4 | 0x180e214a0 | 0x1811594f0 | game.rs:66596 |
| DIFFERENT | Darkshift::StartDarkshift | 57.4 | 0x180e22bd0 | 0x18115ac60 | game.rs:39160 |
| DIFFERENT | FlightBoostAbility::Activate | 57.4 | 0x180e31f60 | 0x181167350 | game.rs:41527 |
| DIFFERENT | FlightBoostAbility::Deactivate | 57.4 | 0x180e32750 | 0x181167870 | game.rs:29773 |
| DIFFERENT | FrozenBurial::GeneratePositions | 57.4 | 0x180e33470 | 0x181167f40 | game.rs:42082 |
| DIFFERENT | FrozenCascade::Activate | 57.4 | 0x180e34270 | 0x181168d20 | game.rs:42058 |
| DIFFERENT | LeapingSword::Finish | 57.4 | 0x180e38070 | 0x18116d470 | game.rs:54461 |
| DIFFERENT | LeapingSword::Land | 57.4 | 0x180e39230 | 0x18116e610 | game.rs:54459 |
| DIFFERENT | LeapingSword::Process | 57.4 | 0x180e39a10 | 0x18116edd0 | game.rs:54457 |
| DIFFERENT | LeapingSword::StartJumpTo | 57.4 | 0x180e39ff0 | 0x18116f3b0 | game.rs:54406 |
| DIFFERENT | MoabBarrage::Activate | 57.4 | 0x180e3c730 | 0x181171a60 | game.rs:41852 |
| DIFFERENT | MonkeyFanClub::Activate | 57.4 | 0x180e3d400 | 0x181172710 | game.rs:42134 |
| DIFFERENT | MorphTower::Activate | 57.4 | 0x180e3e900 | 0x181173be0 | game.rs:41992 |
| DIFFERENT | MorphTower::FinishActivation | 57.4 | 0x180e3f240 | 0x181174510 | game.rs:42210 |
| DIFFERENT | Overclock::Activate | 57.4 | 0x180e49fb0 | 0x18117e390 | game.rs:39707 |
| DIFFERENT | RicochetMutator::Mutate | 57.4 | 0x180e26bf0 | 0x181153be0 | game.rs:10105 |
| DIFFERENT | SwordCharge::CreateBaseProjectiles | 57.4 | 0x180e5a300 | 0x181190490 | game.rs:54865 |
| DIFFERENT | UCAV::Activate | 57.4 | 0x180e7bab0 | 0x1811a1af0 | game.rs:41945 |
| DIFFERENT | UCAV::Deactivate | 57.4 | 0x180e7c190 | 0x1811a21c0 | game.rs:38170 |
| DIFFERENT | Attack::FilterTargetWithLineOfSight | 57.4 | 0x180dacc30 | 0x1810d5d90 | game.rs:25060 |
| DIFFERENT | Attack::GetPathSegmentsInRange | 57.4 | 0x180dad8f0 | 0x1810d6ab0 | game.rs:25009 |
| DIFFERENT | FollowTouchSetting::Attatched | 57.4 | 0x180db8830 | 0x1810f3500 | rec_replay.rs:889 |
| DIFFERENT | FollowTouchSetting::Process | 57.4 | 0x180db8c70 | 0x1810f39d0 | game.rs:27946 |
| DIFFERENT | GyrfalconPattern::GetDestinationPathSegment | 57.4 | 0x180dc3fe0 | 0x1810f51c0 | game.rs:32067 |
| DIFFERENT | GyrfalconPattern::IsBloonValid | 57.4 | 0x180dc5620 | 0x1810f67d0 | game.rs:31051 |
| DIFFERENT | GyrfalconPattern::UpdateMovement | 57.4 | 0x180dc8130 | 0x1810f92b0 | game.rs:30998 |
| DIFFERENT | PursuitSetting::Attatched | 57.4 | 0x180dd14a0 | 0x181106050 | game.rs:43895 |
| DIFFERENT | PursuitSetting::GetPursuitTarget | 57.4 | 0x180dd1c40 | 0x181106850 | game.rs:28532 |
| DIFFERENT | PursuitSettingCustom::FinalTweakToPursuitDestination | 57.4 | 0x180dd0700 | 0x1811052d0 | game.rs:29101 |
| DIFFERENT | RandomPosition::UpdateValidPositions | 57.4 | 0x180dd3470 | 0x181108430 | game.rs:25235 |
| DIFFERENT | RotateToTarget::ApplyRotation | 57.4 | 0x180dd7930 | 0x18110ce60 | game.rs:5005 |
| DIFFERENT | TargetCamo::Initialise | 57.4 | 0x180dde240 | 0x1811104c0 | game.rs:59896 |
| DIFFERENT | TargetFirstAirUnit::GetTarget | 57.4 | 0x180de26e0 | 0x181114b00 | game.rs:59498 |
| DIFFERENT | TargetSelectedPoint::IsPointInRangeOfAttack | 57.4 | 0x180dec7e0 | 0x18111c0e0 | game.rs:27227 |
| DIFFERENT | BankDeposits::OnTsmThemeAction | 57.4 | 0x180cfa510 | 0x181020300 | game.rs:42553 |
| DIFFERENT | BeastHandlerLeash::Contribute | 57.4 | 0x180cfadf0 | 0x1810218a0 | game.rs:11472 |
| DIFFERENT | CashIncrease::OnBloonDamaged | 57.4 | 0x180d05d80 | 0x181030eb0 | game.rs:47546 |
| DIFFERENT | CashbackZone::TestPlacementTowerBuff | 57.4 | 0x180d06500 | 0x181031700 | game.rs:45204 |
| DIFFERENT | CollectCashZone::Process | 57.4 | 0x180d09440 | 0x181034600 | game.rs:42711 |
| DIFFERENT | HeliMovement::ApplyMovement | 57.4 | 0x180d29c30 | 0x1810554d0 | game.rs:27947 |
| DIFFERENT | HeliMovement::GetRepulsionVector | 57.4 | 0x180d2b280 | 0x181056b10 | game.rs:30397 |
| DIFFERENT | HeliMovement::Process | 57.4 | 0x180d2c950 | 0x1810581b0 | game.rs:27944 |
| DIFFERENT | Hero::AddXp | 57.4 | 0x180d2e210 | 0x181059a60 | game.rs:26502 |
| DIFFERENT | Hero::UpgradeToLevel | 57.4 | 0x180d2eec0 | 0x18105a7f0 | rec_replay.rs:1130 |
| DIFFERENT | LightningRodManager::OnBloonDamaged | 57.4 | 0x180d32ea0 | 0x181061700 | game.rs:32946 |
| DIFFERENT | LinkProjectileRadiusToTowerRange::OnRangeChanged | 57.4 | 0x180d34730 | 0x181062fa0 | game.rs:63975 |
| DIFFERENT | MoabShoveZone::IsBloonValid | 57.4 | 0x180d3b7b0 | 0x18106b8c0 | game.rs:27951 |
| DIFFERENT | MonkeyTemple::SetTempleSacrificeValuesFromModel | 57.4 | 0x180d42d60 | 0x181073780 | game.rs:44237 |
| DIFFERENT | MonkeyTemple::StartSacrifice | 57.4 | 0x180d43510 | 0x181073f00 | game.rs:44096 |
| DIFFERENT | NecromancerZone::OnBloonDegrade | 57.4 | 0x180d4c220 | 0x18107beb0 | game.rs:48674 |
| DIFFERENT | ParagonTower::CombineInvestments | 57.4 | 0x180d50490 | 0x181080290 | game.rs:43330 |
| DIFFERENT | ParagonTower::StartSacrifice | 57.4 | 0x180d54a50 | 0x181085370 | game.rs:43293 |
| DIFFERENT | PathMovementFromScreenCenter::Process | 57.4 | 0x180d578d0 | 0x1810a44b0 | game.rs:41976 |
| DIFFERENT | PerRoundCashBonusTower::OnRoundComplete | 57.4 | 0x180d5a0a0 | 0x1810a6c60 | game.rs:86768 |
| DIFFERENT | RosaliaMovement::ApplyMovement | 57.4 | 0x180d81400 | 0x1810b3000 | game.rs:29731 |
| DIFFERENT | RosaliaMovement::EndJump | 57.4 | 0x180d82080 | 0x1810b3c90 | game.rs:29914 |
| DIFFERENT | RosaliaMovement::GetBloonTarget | 57.4 | 0x180d823f0 | 0x1810b3ff0 | game.rs:29601 |
| DIFFERENT | RosaliaMovement::StartJump | 57.4 | 0x180d85290 | 0x1810b7000 | game.rs:29573 |
| DIFFERENT | RosaliaMovement::UpdateJump | 57.4 | 0x180d85880 | 0x1810b75f0 | game.rs:29868 |
| DIFFERENT | RosaliaMovement::UpdateMovement | 57.4 | 0x180d85c60 | 0x1810b78f0 | game.rs:29731 |
| DIFFERENT | SpiritOfTheForest::GeneratePositions | 57.4 | 0x180d93560 | 0x1810c5270 | game.rs:25272 |
| DIFFERENT | SpiritOfTheForest::Update | 57.4 | 0x180d95240 | 0x1810c6f00 | game.rs:25331 |
| DIFFERENT | TowerCreateParagonTower::Process | 57.4 | 0x180da3fe0 | 0x1810df940 | game.rs:56340 |
| DIFFERENT | TradeEmpireBuff::GetMatchingTradeEmpireCount | 57.4 | 0x180da8960 | 0x1810e51c0 | game.rs:46040 |
| DIFFERENT | TradeEmpireBuff::UpdateMutators | 57.4 | 0x180da9760 | 0x1810e5f60 | game.rs:46037 |
| DIFFERENT | TradeEmpireBuffMutator::Mutate | 57.4 | 0x180dbacf0 | 0x1810e4950 | game.rs:8893 |
| DIFFERENT | VigilanteTowerBehavior::OnBloonLeaked | 57.4 | 0x180dc0f30 | 0x1810eb180 | game.rs:69004 |
| DIFFERENT | EmissionRotationOffBloonDirection::OnEmit | 57.4 | 0x180c3b510 | 0x180f2b5d0 | game.rs:64068 |
| DIFFERENT | EmissionClosestOffset::Emit | 57.4 | 0x180c39750 | 0x180f29820 | game.rs:63919 |
| DIFFERENT | LineProjectileEmission::Emit | 57.4 | 0x180c42910 | 0x180f342f0 | game.rs:65012 |
| DIFFERENT | LineProjectileEmission::Emit | 57.4 | 0x180c43e80 | 0x180f35860 | game.rs:80200 |
| DIFFERENT | ArriveAtTarget::OnBloonDestroyEvent | 57.4 | 0x180c86d60 | 0x180facb50 | game.rs:55253 |
| DIFFERENT | ArriveAtTarget::SetTarget | 57.4 | 0x180c87ad0 | 0x180fad7e0 | game.rs:65726 |
| DIFFERENT | CollideExtraPierceReduction::FilterCollision | 57.4 | 0x180c9ca40 | 0x180fc2880 | game.rs:14188 |
| DIFFERENT | CreateDistanceProjectileOnExhaustFraction::CheckFraction | 57.4 | 0x180c9d8a0 | 0x180fc38a0 | game.rs:79809 |
| DIFFERENT | CreateGreatWhiteEffect::Collide | 57.4 | 0x180ca0a30 | 0x180fc6a30 | game.rs:16544 |
| DIFFERENT | CreateProjectileOnContact::Collide | 57.4 | 0x180ca2a60 | 0x180fc89d0 | game.rs:8019 |
| DIFFERENT | CreateProjectileOnExhaustFraction::CheckFraction | 57.4 | 0x180ca3500 | 0x180fc9470 | game.rs:80019 |
| DIFFERENT | CreateProjectileOnExhaustPierce::Collide | 57.4 | 0x180ca4050 | 0x180fc9fc0 | game.rs:15278 |
| DIFFERENT | CreateProjectileOnInterval::Process | 57.4 | 0x180ca55e0 | 0x180fcb550 | game.rs:81112 |
| DIFFERENT | CreateProjectilesOnTrackOnExpire::Expired | 57.4 | 0x180caa930 | 0x180fd0850 | game.rs:54938 |
| DIFFERENT | Damage::Collide | 57.4 | 0x180cb6b50 | 0x180fdca20 | game.rs:8018 |
| DIFFERENT | EatBloon::Collide | 57.4 | 0x180cb96c0 | 0x180fdf570 | game.rs:14376 |
| DIFFERENT | EmitOnDamage::Collide | 57.4 | 0x180cbb8c0 | 0x180fe17a0 | game.rs:15144 |
| DIFFERENT | EmitOnDamageWithState::TryEmit | 57.4 | 0x180cbb160 | 0x180fe1040 | game.rs:32880 |
| DIFFERENT | JungleVineEffect::Collide | 57.4 | 0x180cc23b0 | 0x180fe8250 | game.rs:17046 |
| DIFFERENT | Lightning::Process | 57.4 | 0x180cc84d0 | 0x180ff06d0 | game.rs:22307 |
| DIFFERENT | LinearTravel::Process | 57.4 | 0x180ccb620 | 0x180ff1410 | game.rs:53327 |
| DIFFERENT | Pickup::Process | 57.4 | 0x180ccf400 | 0x180ff5180 | game.rs:12964 |
| DIFFERENT | Pickup::UpdateInputCursorLocation | 57.4 | 0x180ccf840 | 0x180ff5720 | game.rs:42642 |
| DIFFERENT | SilasApplyRime::Collide | 57.4 | 0x180cdb8c0 | 0x1810020b0 | game.rs:77684 |
| DIFFERENT | Slow::Collide | 57.4 | 0x180cde360 | 0x181004cf0 | game.rs:78017 |
| DIFFERENT | Windlash::EmitArrows | 57.4 | 0x180cf87d0 | 0x18101e5d0 | game.rs:33235 |
| DIFFERENT | Windlash::EmitWindVacuum | 57.4 | 0x180cf8f10 | 0x18101ed10 | game.rs:33294 |
| DIFFERENT | Tower::GetAppliedCash | 57.4 | 0x180c0dbd0 | 0x180d0bb30 | game.rs:42506 |
| DIFFERENT | TowerManager::GetTowerUpgradeCost | 57.4 | 0x180c2acc0 | 0x180e22da0 | game.rs:10867 |
| DIFFERENT | CritMultiplier::GetProjectile | 57.4 | 0x180c71010 | 0x180f96120 | game.rs:14654 |
| DIFFERENT | FlagshipAttackSpeedIncrease::CanBuff | 57.4 | 0x180c77f00 | 0x180f9cfc0 | game.rs:47172 |
| DIFFERENT | Weapon::Emit | 57.4 | 0x180c4ea20 | 0x180f40350 | game.rs:65722 |
| DIFFERENT | Weapon::Process | 57.4 | 0x180c50670 | 0x180f41f80 | game.rs:56107 |
| DIFFERENT | Weapon::UpdatedModel | 57.4 | 0x180c51b50 | 0x180f43470 | game.rs:57997 |
| DIFFERENT | Map::DestroyArea | 57.4 | 0x180f55750 | 0x181295230 | map_logic.rs:3143 |
| DIFFERENT | Map::SellRemoveable | 57.4 | 0x180f5e810 | 0x18129e130 | map_logic.rs:4 |
| DIFFERENT | Map::SetNumberPlayers | 57.4 | 0x180f5f510 | 0x18129ee30 | coop_areas.rs:4 |
| DIFFERENT | Path::DistanceToPointInfo | 57.4 | 0x180f6e0d0 | 0x1812ad730 | game.rs:4620 |
| DIFFERENT | Spawner::IsRoundOver | 57.4 | 0x180f74180 | 0x1812b3a30 | game.rs:85835 |
| DIFFERENT | Spawner::Process | 57.4 | 0x180f745b0 | 0x1812b3e60 | game.rs:19920 |
| DIFFERENT | Spawner::StartRound | 57.4 | 0x180f753e0 | 0x1812b4cb0 | game.rs:19853 |
| DIFFERENT | UnityToSimulation::ContinueAction_Impl | 57.4 | 0x181582d90 | 0x1807d5920 | continue_game.rs:19 |
| DIFFERENT | BuffIndicatorUi::Awake | 57.4 | 0x180a412f0 | 0x180dac530 | game.rs:45092 |
| DIFFERENT | BeserkerBrewMutator::Mutate | 57.4 | 0x1811bf5d0 | 0x18150b720 | game.rs:8800 |
| DIFFERENT | BloonWorthMutator::Mutate | 57.4 | 0x180d03a30 | 0x181520570 | game.rs:47546 |
| DIFFERENT | BloonWorthMutator::Mutate | 57.4 | 0x1811d1d60 | 0x18159fd30 | game.rs:47965 |
| DIFFERENT | CallToArmsMutator::Mutate | 57.4 | 0x181274ad0 | 0x1815d69b0 | game.rs:46754 |
| DIFFERENT | ContributionMutator::Mutate | 57.4 | 0x181208b50 | 0x18155d0b0 | game.rs:37010 |
| DIFFERENT | CooldownMutator::Mutate | 57.4 | 0x181171710 | 0x1814be720 | game.rs:57245 |
| DIFFERENT | LongArmOfLightMutator::Mutate | 57.4 | 0x181287d60 | 0x1815e17d0 | data.rs:2709 |
| DIFFERENT | Mutator::Mutate | 57.4 | 0x180d79db0 | 0x18104e170 | game.rs:63508 |
| DIFFERENT | MutatorTower::Mutate | 57.4 | 0x180d45640 | 0x18107a1d0 | game.rs:8811 |
| DIFFERENT | MutatorTower::Mutate | 57.4 | 0x180d45eb0 | 0x181078910 | game.rs:82118 |
| DIFFERENT | MutatorTower::Mutate | 57.4 | 0x180d910d0 | 0x1810b9a60 | game.rs:10203 |
| DIFFERENT | MutatorTower::Mutate | 57.4 | 0x180d91c50 | 0x1810baa00 | game.rs:46776 |
| DIFFERENT | MutatorTower::Mutate | 57.4 | 0x181106000 | 0x18118ac80 | map_logic.rs:875 |
| DIFFERENT | ProjectileMutator::Mutate | 57.4 | 0x181291870 | 0x1815eaac0 | game.rs:10401 |
| DIFFERENT | VigilanteMutator::Mutate | 57.4 | 0x18124f180 | 0x1815b7000 | game.rs:63348 |
| no counterpart | <>c::<GetZoneDiscount>b__6_0 | 57.4 | 0x180c32c90 | - | game.rs:47452 |
| no counterpart | <AddDiscountZoneBuffs>d__182::MoveNext | 57.4 | 0x180c2f200 | - | game.rs:45164 |
| no counterpart | <AddOtherBuffs>d__183::MoveNext | 57.4 | 0x180c2f870 | - | game.rs:45222 |
| no counterpart | <FindDiscountZones>d__180::MoveNext | 57.4 | 0x180c30a00 | - | game.rs:45169 |
| no counterpart | <GetTowersInRange>d__31::MoveNext | 57.4 | 0x180c31d90 | - | game.rs:42944 |
| no counterpart | DesperadoMark::PreDegrade | 57.4 | 0x180fe5ff0 | - | game.rs:14402 |
| no counterpart | WindlashBehavior::OnDestroy | 57.4 | 0x18103bed0 | - | game.rs:33607 |
| no counterpart | WindlashBehavior::ProcessStage1 | 57.4 | 0x18103bf10 | - | game.rs:33517 |
| no counterpart | WindlashBehavior::StartStage1 | 57.4 | 0x18103c530 | - | game.rs:33520 |
| no counterpart | AddBehaviorToBloonInZone::TestBehavior | 57.4 | 0x180ce36d0 | - | game.rs:33712 |
| no method | (runtime or generic function) | ? | 0x18006d360 | - | boss_logic.rs:96 |
| no method | (runtime or generic function) | ? | 0x18014ca90 | - | game.rs:2066 |
| no method | (runtime or generic function) | ? | 0x180181fa0 | - | game.rs:2325 |
| no method | (runtime or generic function) | ? | 0x18018dac0 | - | game.rs:78787 |
| no method | (runtime or generic function) | ? | 0x1801e8f00 | - | game.rs:4670 |
| no method | (runtime or generic function) | ? | 0x18048c8e0 | - | geraldo.rs:336 |
| no method | (runtime or generic function) | ? | 0x1804dcfc0 | - | game.rs:1240 |
| no method | (runtime or generic function) | ? | 0x180521800 | - | game.rs:75 |
| no method | (runtime or generic function) | ? | 0x18057dac0 | - | boss_logic.rs:97 |
| no method | (runtime or generic function) | ? | 0x18057e2c0 | - | boss_logic.rs:99 |
| no method | (runtime or generic function) | ? | 0x18057e2dc | - | map_logic.rs:243 |
| no method | (runtime or generic function) | ? | 0x180c1352a | - | rec_replay.rs:325 |
| no method | (runtime or generic function) | ? | 0x180c56720 | - | game.rs:64069 |
| no method | (runtime or generic function) | ? | 0x180c61020 | - | game.rs:56222 |
| no method | (runtime or generic function) | ? | 0x180c61370 | - | game.rs:64897 |
| no method | (runtime or generic function) | ? | 0x180c66360 | - | game.rs:74038 |
| no method | (runtime or generic function) | ? | 0x180c67930 | - | game.rs:64125 |
| no method | (runtime or generic function) | ? | 0x180c81de0 | - | anim.rs:460 |
| no method | (runtime or generic function) | ? | 0x180caa480 | - | game.rs:13604 |
| no method | (runtime or generic function) | ? | 0x180cb6b40 | - | game.rs:69198 |
| no method | (runtime or generic function) | ? | 0x180cc1570 | - | game.rs:71476 |
| no method | (runtime or generic function) | ? | 0x180d12ff0 | - | game.rs:24627 |
| no method | (runtime or generic function) | ? | 0x180d1df28 | - | game.rs:36159 |
| no method | (runtime or generic function) | ? | 0x180d1fea8 | - | game.rs:36197 |
| no method | (runtime or generic function) | ? | 0x180d26830 | - | game.rs:54719 |
| no method | (runtime or generic function) | ? | 0x180d73560 | - | game.rs:44719 |
| no method | (runtime or generic function) | ? | 0x180dcb6a0 | - | game.rs:28888 |
| no method | (runtime or generic function) | ? | 0x180ddfa40 | - | game.rs:68894 |
| no method | (runtime or generic function) | ? | 0x180f42111 | - | game.rs:57705 |
| no method | (runtime or generic function) | ? | 0x180f4213e | - | game.rs:57705 |
| no method | (runtime or generic function) | ? | 0x180f431ad | - | game.rs:64993 |
| no method | (runtime or generic function) | ? | 0x180f8bb60 | - | game.rs:74193 |
| no method | (runtime or generic function) | ? | 0x180f8d160 | - | game.rs:21216 |
| no method | (runtime or generic function) | ? | 0x180f8dd90 | - | game.rs:9184 |
| no method | (runtime or generic function) | ? | 0x180f8e970 | - | game.rs:73470 |
| no method | (runtime or generic function) | ? | 0x180fa3023 | - | game.rs:76315 |
| no method | (runtime or generic function) | ? | 0x180fa3083 | - | game.rs:76315 |
| no method | (runtime or generic function) | ? | 0x180fa966c | - | game.rs:76322 |
| no method | (runtime or generic function) | ? | 0x180fa989e | - | game.rs:15049 |
| no method | (runtime or generic function) | ? | 0x180fbedcd | - | game.rs:50926 |
| no method | (runtime or generic function) | ? | 0x180fcaee7 | - | game.rs:28893 |
| no method | (runtime or generic function) | ? | 0x180fd4160 | - | game.rs:14984 |
| no method | (runtime or generic function) | ? | 0x180fd5050 | - | game.rs:51112 |
| no method | (runtime or generic function) | ? | 0x180fdce01 | - | game.rs:14673 |
| no method | (runtime or generic function) | ? | 0x180fea2e3 | - | game.rs:42458 |
| no method | (runtime or generic function) | ? | 0x181003f90 | - | game.rs:77886 |
| no method | (runtime or generic function) | ? | 0x181026145 | - | game.rs:76282 |
| no method | (runtime or generic function) | ? | 0x181027440 | - | game.rs:514 |
| no method | (runtime or generic function) | ? | 0x18102c7f0 | - | game.rs:74733 |
| no method | (runtime or generic function) | ? | 0x1810c5fbc | - | game.rs:51387 |
| no method | (runtime or generic function) | ? | 0x181154740 | - | game.rs:19561 |
| no method | (runtime or generic function) | ? | 0x1811670d5 | - | game.rs:21721 |
| no method | (runtime or generic function) | ? | 0x18121e5a0 | - | game.rs:68632 |
| no method | (runtime or generic function) | ? | 0x181270420 | - | game.rs:9968 |
| no method | (runtime or generic function) | ? | 0x1812744b0 | - | game.rs:74733 |
| no method | (runtime or generic function) | ? | 0x1812f3f6e | - | game.rs:15396 |
| no method | (runtime or generic function) | ? | 0x181325937 | - | diamondback.rs:187 |
| no method | (runtime or generic function) | ? | 0x18147ea70 | - | game.rs:86760 |
| no method | (runtime or generic function) | ? | 0x18147ec34 | - | game.rs:86760 |
| no method | (runtime or generic function) | ? | 0x18182a8f0 | - | game.rs:32958 |
| no method | (runtime or generic function) | ? | 0x1818ba140 | - | game.rs:54114 |
| no method | (runtime or generic function) | ? | 0x1818bc470 | - | game.rs:61704 |
| no method | (runtime or generic function) | ? | 0x1818bce60 | - | game.rs:44650 |
| no method | (runtime or generic function) | ? | 0x181921d10 | - | game.rs:25236 |
| no method | (runtime or generic function) | ? | 0x181b48e30 | - | game.rs:20465 |
| no method | (runtime or generic function) | ? | 0x181c303b0 | - | paragon_abilities.rs:481 |
| no method | (runtime or generic function) | ? | 0x181ffcdb0 | - | game.rs:2066 |
| no method | (runtime or generic function) | ? | 0x182304dd0 | - | game.rs:120 |
| no method | (runtime or generic function) | ? | 0x18239f600 | - | game.rs:66313 |
| no method | (runtime or generic function) | ? | 0x1824b4110 | - | game.rs:4666 |
| no method | (runtime or generic function) | ? | 0x1825c0700 | - | game.rs:2324 |
| no method | (runtime or generic function) | ? | 0x1825db740 | - | game.rs:26177 |
| no method | (runtime or generic function) | ? | 0x1825db980 | - | game.rs:4595 |
| no method | (runtime or generic function) | ? | 0x18281ef30 | - | game.rs:4777 |
| no method | (runtime or generic function) | ? | 0x1828b26f0 | - | game.rs:49937 |
| no method | (runtime or generic function) | ? | 0x1828b28f0 | - | game.rs:51389 |
| no method | (runtime or generic function) | ? | 0x1828be8d0 | - | bosses.rs:4416 |
| no method | (runtime or generic function) | ? | 0x1829aa960 | - | game.rs:49938 |
| no method | (runtime or generic function) | ? | 0x1829aaa40 | - | game.rs:49938 |
| no method | (runtime or generic function) | ? | 0x1829aac50 | - | game.rs:30168 |
| no method | (runtime or generic function) | ? | 0x1829aaf70 | - | game.rs:30181 |
| no method | (runtime or generic function) | ? | 0x1829ab2a0 | - | game.rs:39959 |
| no method | (runtime or generic function) | ? | 0x1829ab3a0 | - | game.rs:30158 |
| no method | (runtime or generic function) | ? | 0x1829b6fc0 | - | bosses.rs:4415 |
| no method | (runtime or generic function) | ? | 0x1829c8be0 | - | game.rs:11764 |
| no method | (runtime or generic function) | ? | 0x1829c94d0 | - | game.rs:4804 |
| no method | (runtime or generic function) | ? | 0x182a86fd0 | - | game.rs:22158 |
| no method | (runtime or generic function) | ? | 0x182ab99a0 | - | game.rs:920 |
| no method | (runtime or generic function) | ? | 0x182abf670 | - | game.rs:3498 |
| no method | (runtime or generic function) | ? | 0x182abfb70 | - | game.rs:65079 |
| no method | (runtime or generic function) | ? | 0x182abfc50 | - | game.rs:13868 |
| no method | (runtime or generic function) | ? | 0x182abfcf0 | - | game.rs:24920 |
| no method | (runtime or generic function) | ? | 0x182ac024b | - | game.rs:13869 |
| no method | (runtime or generic function) | ? | 0x182ac0880 | - | game.rs:4682 |
| no method | (runtime or generic function) | ? | 0x182d717f0 | - | game.rs:11545 |
| no method | (runtime or generic function) | ? | 0x182e777d0 | - | game.rs:15443 |
| no method | (runtime or generic function) | ? | 0x183e4fc30 | - | anim.rs:312 |
| no method | (runtime or generic function) | ? | 0x183e4fc48 | - | game.rs:5200 |
| no method | (runtime or generic function) | ? | 0x183e4fca0 | - | game.rs:13452 |
| no method | (runtime or generic function) | ? | 0x183e4fd48 | - | powers.rs:841 |
| no method | (runtime or generic function) | ? | 0x183e4fe00 | - | game.rs:32877 |
| no method | (runtime or generic function) | ? | 0x183e4fef0 | - | game.rs:34224 |
| no method | (runtime or generic function) | ? | 0x183e4ff98 | - | bosses.rs:384 |
| no method | (runtime or generic function) | ? | 0x183e5005c | - | game.rs:65329 |
| no method | (runtime or generic function) | ? | 0x183e50188 | - | game.rs:60673 |
| no method | (runtime or generic function) | ? | 0x183e501d4 | - | game.rs:44234 |
| current? | <>c::<Activate>b__5_0 | 58.2 | 0x181189cb0 | 0x181189cb0 | game.rs:41865 |
| current? | <>c::<CreateMap>b__37_1 | 58.2 | 0x1812a2ba0 | 0x1812a2ba0 | game.rs:18846 |
| current? | <>c::<Init>b__27_2 | 58.2 | 0x1812b86e0 | 0x1812b86e0 | game.rs:59512 |
| current? | <>c::<IsRoundOver>b__47_0 | 58.2 | 0x180aa67f0 | 0x180aa67f0 | game.rs:85847 |
| current? | <>c::<SetVisiblePathSegments>b__48_0 | 58.2 | 0x1810ea560 | 0x1810ea560 | game.rs:59404 |
| current? | <>c::<StartAttack>b__9_0 | 58.2 | 0x1811a19b0 | 0x1811a19b0 | paragon_abilities.rs:1606 |
| current? | <GetTargets>d__7::MoveNext | 58.2 | 0x1811047e0 | 0x1811047e0 | game.rs:52454 |
| current? | <GetTargets>d__9::MoveNext | 58.2 | 0x181120490 | 0x181120490 | game.rs:60014 |
| current? | <GetTrackTargets>d__12::MoveNext | 58.2 | 0x181137250 | 0x181137250 | game.rs:52454 |
| current? | ChimpsModModel::Mutate | 58.2 | 0x18147c990 | 0x18147c990 | game.rs:86817 |
| current? | BottleHotSauceBehaviorModel::IsTowerModelValid | 58.2 | 0x18147bb50 | 0x18147bb50 | geraldo.rs:458 |
| current? | FertilizerBehaviorModel::IsTowerModelValid | 58.2 | 0x181482620 | 0x181482620 | geraldo.rs:457 |
| current? | SharpeningStoneBehaviorModel::IsTowerModelValid | 58.2 | 0x1814943e0 | 0x1814943e0 | geraldo.rs:456 |
| current? | DartTimeModModel::Mutate | 58.2 | 0x181448f20 | 0x181448f20 | powers.rs:25 |
| current? | MonkeyBoostModModel::Mutate | 58.2 | 0x18144ef80 | 0x18144ef80 | powers.rs:25 |
| current? | SuperMonkeyStormModModel::Mutate | 58.2 | 0x18145b3a0 | 0x18145b3a0 | powers.rs:25 |
| current? | ThriveModModel::Mutate | 58.2 | 0x18145cb80 | 0x18145cb80 | powers.rs:26 |
| current? | AbilityModel::get_IsPassive | 58.2 | 0x1815ba810 | 0x1815ba810 | powers.rs:955 |
| current? | AbilityCreateTowerModel::IsEqualAfterReferenceCheck | 58.2 | 0x1815b95d0 | 0x1815b95d0 | game.rs:56757 |
| current? | ActivateAttackModel::.ctor | 58.2 | 0x1815bbe20 | 0x1815bbe20 | game.rs:52568 |
| current? | LongArmOfLightModel::get_mutator | 58.2 | 0x1815e16b0 | 0x1815e16b0 | game.rs:46271 |
| current? | ProjectileRangePercentageModModel::Mutate | 58.2 | 0x1815fb4d0 | 0x1815fb4d0 | game.rs:10681 |
| current? | TravelAlongPathModel::Clone | 58.2 | 0x18154fbb0 | 0x18154fbb0 | game.rs:73990 |
| current? | TravelAlongPathModel::IsEqualAfterReferenceCheck | 58.2 | 0x18154fc90 | 0x18154fc90 | game.rs:73993 |
| current? | TowerModel::get_isPowerTower | 58.2 | 0x1815014a0 | 0x1815014a0 | bosses.rs:4091 |
| current? | GenerateArmourAction::Bloon_OnArmourBroken | 58.2 | 0x181368d40 | 0x181368d40 | bosses.rs:5053 |
| current? | Bloon::WillPopBloon | 58.2 | 0x1812f6840 | 0x1812f6840 | game.rs:78080 |
| current? | TrackedBloon::get_IsSet | 58.2 | 0x18131cb70 | 0x18131cb70 | game.rs:14160 |
| current? | Recovery::Cast | 58.2 | 0x1812feeb0 | 0x1812feeb0 | corvus.rs:1665 |
| current? | Recovery::Expire | 58.2 | 0x1812ff080 | 0x1812ff080 | corvus.rs:1738 |
| current? | Vision::Cast | 58.2 | 0x181303cb0 | 0x181303cb0 | corvus.rs:535 |
| current? | DarkDungeonsStatue::DarkDungeonsStatueModel_OnFireActivated | 58.2 | 0x1812a4170 | 0x1812a4170 | map_logic.rs:441 |
| current? | HeroXpInjection::OnTowerCreated | 58.2 | 0x181251aa0 | 0x181251aa0 | game.rs:27140 |
| current? | RedirectBloonSpawning::SetBloonSpawnOrigin | 58.2 | 0x1812657e0 | 0x1812657e0 | bosses.rs:945 |
| current? | Ability::get_ShowInAbilityMenu | 58.2 | 0x1811285d0 | 0x1811285d0 | game.rs:38842 |
| current? | DamageMutator::.ctor | 58.2 | 0x181151430 | 0x181151430 | game.rs:2428 |
| current? | Deploy::ShowInAbilityMenu | 58.2 | 0x18115cb30 | 0x18115cb30 | game.rs:38845 |
| current? | PrimordialWrath::GetSaveMetaData | 58.2 | 0x1811836d0 | 0x1811836d0 | paragon_abilities.rs:502 |
| current? | ProjectileSpeedMutator::.ctor | 58.2 | 0x181152d10 | 0x181152d10 | game.rs:2428 |
| current? | RicochetMutator::.ctor | 58.2 | 0x181153fb0 | 0x181153fb0 | game.rs:2428 |
| current? | TechBotLink::<Initialise>b__18_0 | 58.2 | 0x18119a270 | 0x18119a270 | powers.rs:1108 |
| current? | ToggeableAbilityBehavior::GetSaveMetaData | 58.2 | 0x1811a0010 | 0x1811a0010 | controls.rs:155 |
| current? | AnimateOnBeastHandler::SetUpAttack | 58.2 | 0x1810d4280 | 0x1810d4280 | game.rs:62226 |
| current? | TargetDesperado::OnTowerCreated | 58.2 | 0x181112e20 | 0x181112e20 | game.rs:38326 |
| current? | TargetDesperado::OnTowerDestroyed | 58.2 | 0x181112e90 | 0x181112e90 | game.rs:38326 |
| current? | TargetDesperado::OnTowerUpgraded | 58.2 | 0x181112f10 | 0x181112f10 | game.rs:38326 |
| current? | TargetSelectedPointOrDefault::<GetDefaultTarget>b__27_0 | 58.2 | 0x18112e200 | 0x18112e200 | game.rs:39466 |
| current? | TargetSuppliedPosition::GetTarget | 58.2 | 0x181130280 | 0x181130280 | paragon_abilities.rs:762 |
| current? | BankDeposits::OnTsmThemeAction | 58.2 | 0x181020300 | 0x181020300 | game.rs:42571 |
| current? | BloonscrapperDisplayBehavior::get_SuctionCentre | 58.2 | 0x18102b210 | 0x18102b210 | game.rs:75461 |
| current? | PerRoundCashBonusTower::OnRoundComplete | 58.2 | 0x1810a6c60 | 0x1810a6c60 | game.rs:86790 |
| current? | PoplustSupport::ZoneEnter | 58.2 | 0x1810aaa50 | 0x1810aaa50 | game.rs:46928 |
| current? | RateSupportBombExpert::Initialise | 58.2 | 0x1810b1a40 | 0x1810b1a40 | game.rs:46928 |
| current? | RosaliaMovement::GetPursuitDestination | 58.2 | 0x1810b4760 | 0x1810b4760 | game.rs:29971 |
| current? | SpikeParagonDamageZone::GetSaveMetaData | 58.2 | 0x1810c36c0 | 0x1810c36c0 | paragon_abilities.rs:502 |
| current? | TargetSupplierSupport::Initialise | 58.2 | 0x1810d1860 | 0x1810d1860 | game.rs:38308 |
| current? | FilterBloonIfDamageType::FilterBloon | 58.2 | 0x180e16310 | 0x180e16310 | game.rs:8394 |
| current? | FilterWithTag::OnlyTargetsMoab | 58.2 | 0x180f32600 | 0x180f32600 | game.rs:13706 |
| current? | ArriveAtTarget::SetSaveMetaData | 58.2 | 0x180fad780 | 0x180fad780 | saved_projectiles.rs:192 |
| current? | CollideExtraPierceReduction::Collide | 58.2 | 0x180fc2740 | 0x180fc2740 | game.rs:14190 |
| current? | CreateTowersInSequence::Exhausted | 58.2 | 0x180fafd20 | 0x180fafd20 | paragon_abilities.rs:765 |
| current? | FadeProjectile::Process | 58.2 | 0x180fe2920 | 0x180fe2920 | game.rs:9098 |
| current? | SaudaAfflictionDamageModifier::HasAfflictionTag | 58.2 | 0x180ffeeb0 | 0x180ffeeb0 | game.rs:68550 |
| current? | Projectile::get_CanBeReflected | 58.2 | 0x180fb48b0 | 0x180fb48b0 | bosses.rs:2687 |
| current? | Target::.ctor | 58.2 | 0x180d06950 | 0x180d06950 | game.rs:62404 |
| current? | Tower::get_IsSelectable | 58.2 | 0x180d19050 | 0x180d19050 | controls.rs:299 |
| current? | Tower::get_IsStunned | 58.2 | 0x180d190b0 | 0x180d190b0 | game.rs:38704 |
| current? | FilterInTowerByCount::FilterTower | 58.2 | 0x180e179c0 | 0x180e179c0 | game.rs:78158 |
| current? | FilterInTowerHighestTierFirst::FilterTower | 58.2 | 0x180e17d50 | 0x180e17d50 | game.rs:47296 |
| current? | PyrotechnicsSupportFilter::FilterTowerModel | 58.2 | 0x180e1e330 | 0x180e1e330 | game.rs:46696 |
| current? | TowerManager::CanUpgradeTowerParagon | 58.2 | 0x180e1efa0 | 0x180e1efa0 | controls.rs:294 |
| current? | TheBlazingSun::ProjectilesCreated | 58.2 | 0x180fbb670 | 0x180fbb670 | game.rs:81609 |
| current? | BossBloonManager::GetSaveMetaData | 58.2 | 0x18128a170 | 0x18128a170 | save.rs:3 |
| current? | Path::get_MaxDistUntilSpawnFromPathEnd | 58.2 | 0x1812b01e0 | 0x1812b01e0 | map_logic.rs:3566 |
| current? | HeroUpgradeDetails::GamepadAwake | 58.2 | 0x180c22180 | 0x180c22180 | game.rs:44360 |
| current? | ColdChainBuffMutator::Mutate | 58.2 | 0x18155c620 | 0x18155c620 | game.rs:14701 |
| current? | EmissionMutator::Mutate | 58.2 | 0x18156de80 | 0x18156de80 | game.rs:47298 |
| current? | FireRateMutator::Mutate | 58.2 | 0x18156ef10 | 0x18156ef10 | game.rs:46334 |
| current? | FreezeDurationMutator::Mutate | 58.2 | 0x1814f0750 | 0x1814f0750 | game.rs:78159 |
| current? | KnockbackMutator::.ctor | 58.2 | 0x18153f220 | 0x18153f220 | game.rs:2328 |
| current? | Mutator::Mutate | 58.2 | 0x181035330 | 0x181035330 | game.rs:46092 |
| current? | MutatorSubTower::Mutate | 58.2 | 0x18117b120 | 0x18117b120 | paragon_abilities.rs:269 |
| current? | MutatorTower::Mutate | 58.2 | 0x1810bad70 | 0x1810bad70 | game.rs:52578 |
| current? | MutatorTower::Mutate | 58.2 | 0x18118aa20 | 0x18118aa20 | powers.rs:2870 |
| current? | MutatorTower::Mutate | 58.2 | 0x1815a3570 | 0x1815a3570 | game.rs:38356 |
| current? | PierceMutator::Mutate | 58.2 | 0x18157e060 | 0x18157e060 | game.rs:46335 |
| current? | PrinceOfDarknessZombieBuffMutator::Mutate | 58.2 | 0x1810abca0 | 0x1810abca0 | game.rs:73988 |
| current? | RemoveBloonPropertyMutator::.ctor | 58.2 | 0x181360200 | 0x181360200 | game.rs:2329 |
| current? | SetOpenAnimationDuringRound::Update | 58.2 | 0x180527540 | 0x180527540 | map_logic.rs:41 |
| current? | SingleOutProjectileMutator::Mutate | 58.2 | 0x180fb64a0 | 0x180fb64a0 | paragon_abilities.rs:615 |
| current? | SlowMutator::.ctor | 58.2 | 0x18154c8c0 | 0x18154c8c0 | game.rs:2329 |
| current? | TornadoRateMutatorClass::Mutate | 58.2 | 0x181586130 | 0x181586130 | game.rs:46714 |
| rearranged | <>c__DisplayClass20_0::<Emit>b__0 | 57.4 | 0x180c4d880 | 0x180f3f1d0 | game.rs:80208 |
| rearranged | <>c__DisplayClass20_0::<Emit>b__0 | 58.1 | 0x180f58af0 | 0x180f3f1d0 | game.rs:65032 |
| rearranged | <GetBuffs>d__13::MoveNext | 57.4 | 0x180c97370 | 0x180fbc820 | game.rs:45227 |
| rearranged | <GetBuffs>d__6::MoveNext | 57.4 | 0x180d11ab0 | 0x181036ea0 | data.rs:2499 |
| rearranged | <GetTargets>d__9::MoveNext | 57.4 | 0x180df3eb0 | 0x181120490 | game.rs:59287 |
| rearranged | AbilityCooldownAreaBuffMutator::BuffTowerModel | 57.4 | 0x1810f9190 | 0x181442560 | map_logic.rs:873 |
| rearranged | AreaTowerCamoDetectMutator::Mutate | 57.4 | 0x1810fb0f0 | 0x1814440c0 | map_logic.rs:872 |
| rearranged | AreaTowerDamageMutator::Mutate | 57.4 | 0x1810fb3a0 | 0x181444360 | map_logic.rs:864 |
| rearranged | AreaTowerPierceMutator::Mutate | 57.4 | 0x1810fb890 | 0x181444850 | map_logic.rs:866 |
| rearranged | AreaTowerRangeMutator::Mutate | 57.4 | 0x1810fbc20 | 0x181444be0 | map_logic.rs:869 |
| rearranged | GlobalCostModModel::Mutate | 57.4 | 0x181121130 | 0x181484d00 | game.rs:10854 |
| rearranged | ReverseModel::Mutate | 57.4 | 0x18112d0c0 | 0x181490380 | game.rs:812 |
| rearranged | DailyChallengeModel::PreApplyDC | 57.4 | 0x1810a1250 | 0x1813e06e0 | challenge.rs:3 |
| rearranged | AddBehaviorToBloonModel::GetMutatorForTower | 57.4 | 0x1811ba000 | 0x181505c20 | game.rs:4170 |
| rearranged | TransformBehavior::UpdatePositionFromParent | 57.4 | 0x18103ae90 | 0x181378d80 | game.rs:4932 |
| rearranged | TransformBehavior::UpdatePositionFromParent | 58.1 | 0x18137f060 | 0x181378d80 | game.rs:62633 |
| rearranged | DashForwardsAction::AddSpeedMutator | 58.1 | 0x18136b410 | 0x181365280 | bosses.rs:1106 |
| rearranged | DashForwardsAction::DashEndActions | 58.1 | 0x18136b760 | 0x1813655d0 | bosses.rs:1625 |
| rearranged | BuffBloonSpeed::Process | 58.1 | 0x181325630 | 0x18131f8a0 | bosses.rs:2442 |
| rearranged | CarryProjectile::Emit | 57.4 | 0x180fe1630 | 0x1813204a0 | game.rs:78991 |
| rearranged | CreatePropsOnBloonAction::SpawnPropsInCircle | 58.1 | 0x1813132c0 | 0x18130d700 | bosses.rs:1093 |
| rearranged | DamageOverTime::PostDegrade | 57.4 | 0x180fe54d0 | 0x1813242c0 | game.rs:49205 |
| rearranged | FireballAction::FilterTower | 58.1 | 0x1813152b0 | 0x18130f690 | bosses.rs:4456 |
| rearranged | GalvanizedBehavior::IsTargetInSeekAngleRange | 57.4 | 0x180fee990 | 0x18132d6d0 | game.rs:67534 |
| rearranged | GalvanizedBehavior::ProjectileFilter | 57.4 | 0x180fef1f0 | 0x18132dfd0 | game.rs:67532 |
| rearranged | GalvanizedBehavior::UpdateRotation | 57.4 | 0x180fef420 | 0x18132e1f0 | game.rs:64590 |
| rearranged | GiveCashOnPop::PreDegrade | 58.0 | 0x181327e50 | 0x18132eeb0 | game.rs:53879 |
| rearranged | PhayzeBehavior::RemoveCamoDetectionRemoval | 58.1 | 0x181362870 | 0x18135c7e0 | bosses.rs:4023 |
| rearranged | RemoveAllDotAction::RemoveDamageOverTime | 58.1 | 0x18131de20 | 0x181318100 | bosses.rs:1474 |
| rearranged | RemoveAllMutatorsAction::PerformAction | 58.1 | 0x18131e240 | 0x181318510 | bosses.rs:1433 |
| rearranged | SpawnTombstoneBloonsAction::GetBossTier | 58.1 | 0x1813374c0 | 0x1813315f0 | bosses.rs:3298 |
| rearranged | UnstableConcoctionSplash::PreDegrade | 57.4 | 0x18103b4e0 | 0x1813793d0 | game.rs:53001 |
| rearranged | Bloon::Degrade | 57.4 | 0x180fb1ad0 | 0x1812f0160 | game.rs:48076 |
| rearranged | Bloon::GetModifiedBloonDamage | 57.4 | 0x180fb33b0 | 0x1812f1a10 | game.rs:70305 |
| rearranged | Bloon::PreCollision | 57.4 | 0x180fb59f0 | 0x1812f40d0 | game.rs:76652 |
| rearranged | BloonDegradeStepper::GetNonRegrowLayersForLayers | 57.4 | 0x180fc7ab0 | 0x181307d90 | game.rs:42430 |
| rearranged | BloonManager::GetClosestTarget | 57.4 | 0x180fc9bf0 | 0x181309fb0 | game.rs:71089 |
| rearranged | BloonManager::GetTargets | 57.4 | 0x180fcacc0 | 0x18130b070 | game.rs:22564 |
| rearranged | MermonkeyTrance::MoveTowardsTarget | 57.4 | 0x180fbf090 | 0x1812fd6a0 | game.rs:1597 |
| rearranged | MermonkeyTrance::SetOrbitTower | 57.4 | 0x180fbf7e0 | 0x1812fde30 | game.rs:1598 |
| rearranged | ScrapperBloonBehavior::PostDegrade | 58.1 | 0x181305da0 | 0x181300260 | game.rs:74841 |
| rearranged | Targetting::GetGlobalBest | 57.4 | 0x180fdb5f0 | 0x18131a3e0 | game.rs:28439 |
| rearranged | Targetting::GetTargets | 57.4 | 0x180fdbe70 | 0x18131ac50 | game.rs:22566 |
| rearranged | GeraldoChangeTowerBehavior::Activate | 57.4 | 0x180fa23b0 | 0x1812e17e0 | geraldo.rs:686 |
| rearranged | GeraldoCreateProjectile::CreateProjectile | 57.4 | 0x180fa38b0 | 0x1812e2d10 | geraldo.rs:608 |
| rearranged | GeraldoItem::CheckLocation | 57.4 | 0x180fa4030 | 0x1812e3440 | geraldo.rs:374 |
| rearranged | PetRabbitBehavior::CheckLocation | 57.4 | 0x180fa5330 | 0x1812e4720 | geraldo.rs:649 |
| rearranged | GeraldoShopInventory::OnRoundEnd | 57.4 | 0x180f7f3b0 | 0x1812beae0 | geraldo.rs:900 |
| rearranged | GeraldoShopInventory::ResetStock | 57.4 | 0x180f7f870 | 0x1812bef90 | geraldo.rs:238 |
| rearranged | InputManager::CreateTowerAt | 58.1 | 0x1812c6880 | 0x1812c1180 | rec_replay.rs:180 |
| rearranged | TowerInventory::AddFreeTowers | 57.4 | 0x180fa8fc0 | 0x1812e83c0 | game.rs:26362 |
| rearranged | Mutable::GetMutatorsByKey | 57.4 | 0x180f36110 | 0x1812765e0 | game.rs:34250 |
| rearranged | RootObject::ProcessRootObject | 57.4 | 0x180f415e0 | 0x181280dc0 | game.rs:56105 |
| rearranged | CollisionChecker::Process | 57.4 | 0x180f31590 | 0x181271b20 | game.rs:13632 |
| rearranged | DamageAll::Activate | 57.4 | 0x180f31f00 | 0x181272490 | powers.rs:831 |
| rearranged | GeraldoPurchaseManager::Activate | 57.4 | 0x180f33c50 | 0x1812741a0 | geraldo.rs:538 |
| rearranged | MonkeyBoost::Activate | 57.4 | 0x180f34c60 | 0x181275180 | powers.rs:862 |
| rearranged | PowerManager::GetPowerTowerFromId | 57.4 | 0x180f383a0 | 0x181278830 | powers.rs:743 |
| rearranged | TrackPower::CheckLocation | 57.4 | 0x180f43250 | 0x181282e10 | powers.rs:840 |
| rearranged | Simulation::DistributeXpToHeroes | 57.4 | 0x180b45920 | 0x180bf0d10 | game.rs:86599 |
| rearranged | Simulation::GetCashModifierFromSimBehaviors | 57.4 | 0x180b46ae0 | 0x180bf1e90 | powers.rs:942 |
| rearranged | Simulation::GetValidPlacementAreasForPlayer | 57.4 | 0x180b485b0 | 0x180bf3be0 | coop_areas.rs:8 |
| rearranged | Simulation::RoundStart | 57.4 | 0x180b4cd40 | 0x180bf83e0 | game.rs:19859 |
| rearranged | Simulation::Simulate | 58.1 | 0x180c13060 | 0x180bf99d0 | rec_replay.rs:324 |
| rearranged | Simulation::UpdateStagedCash | 57.4 | 0x180b50f80 | 0x180bfc570 | game.rs:42504 |
| rearranged | CrossTheStreamsSimBehavior::Process | 57.4 | 0x180e6f150 | 0x18124bc90 | game.rs:19275 |
| rearranged | HeroXPBonus::OnTowerCreated | 57.4 | 0x180e71500 | 0x181251530 | game.rs:26503 |
| rearranged | ParagonOfPower::CheckBuffs | 57.4 | 0x180e73ed0 | 0x181252ab0 | game.rs:46352 |
| rearranged | SharedTowerGrid::TowerPathSegmentsChanged | 57.4 | 0x180f28f70 | 0x1812690e0 | game.rs:6770 |
| rearranged | SharedTowerGrid::TowerPathSegmentsRemoved | 57.4 | 0x180f295a0 | 0x181269700 | game.rs:55374 |
| rearranged | Ability::OnLivesLost | 57.4 | 0x180dfa4b0 | 0x181126f30 | game.rs:40183 |
| rearranged | Ability::OnPreLivesLost | 57.4 | 0x180dfa8e0 | 0x181127350 | game.rs:40132 |
| rearranged | Ability::get_IsActive | 57.4 | 0x180dfb610 | 0x181128250 | game.rs:40632 |
| rearranged | ActivateAttack::Activate | 57.4 | 0x180e01df0 | 0x1811293d0 | game.rs:6642 |
| rearranged | ActivateLightningRodZap::Emit | 57.4 | 0x180e053c0 | 0x181140620 | game.rs:33144 |
| rearranged | ActivateLightningRodZap::Process | 57.4 | 0x180e059e0 | 0x181140c00 | game.rs:33076 |
| rearranged | BrickellFreezeMinesAbilityBuff::Activate | 57.4 | 0x180e19130 | 0x18114c7f0 | game.rs:41476 |
| rearranged | FinalStrike::StartCountdown | 57.4 | 0x180e30520 | 0x181165920 | game.rs:41271 |
| rearranged | FrozenBurial::Process | 57.4 | 0x180e33d60 | 0x181168820 | game.rs:72493 |
| rearranged | LeapingSword::CanUseAbility | 57.4 | 0x180e37c60 | 0x18116d060 | game.rs:39384 |
| rearranged | LeapingSword::HideTower | 57.4 | 0x180e38a00 | 0x18116ddf0 | game.rs:54409 |
| rearranged | MorphTower::PauseTower | 57.4 | 0x180e40ff0 | 0x1811762a0 | game.rs:56469 |
| rearranged | PlaceProjectileAt::EmitProjectile | 57.4 | 0x180e4d950 | 0x181181d20 | game.rs:40929 |
| rearranged | SwordCharge::CanUseAbility | 57.4 | 0x180e5a0d0 | 0x181190270 | game.rs:39387 |
| rearranged | SwordCharge::CreateProjectile | 57.4 | 0x180e5a790 | 0x181190900 | game.rs:54887 |
| rearranged | SwordCharge::Finish | 57.4 | 0x180e5ab90 | 0x181190ce0 | game.rs:54832 |
| rearranged | SwordCharge::HideTower | 57.4 | 0x180e5b130 | 0x181191270 | game.rs:6288 |
| rearranged | TapTowerAbilityBehavior::GetCustomInputData | 57.4 | 0x180e5d6e0 | 0x181193a30 | game.rs:39667 |
| rearranged | AttackMinimumRange::FilterTarget | 57.4 | 0x180dac2f0 | 0x1810d5460 | game.rs:60241 |
| rearranged | AutoTargetTrack::GeneratePoints | 57.4 | 0x180db19a0 | 0x1810dab70 | game.rs:52779 |
| rearranged | FigureEightPattern::GetPathPosition | 57.4 | 0x180db7a40 | 0x1810f2710 | game.rs:5568 |
| rearranged | GyrfalconPattern::ApplyMovement | 57.4 | 0x180dc2d60 | 0x1810f3f40 | game.rs:30929 |
| rearranged | GyrfalconPattern::GetTowerTarget | 57.4 | 0x180dc4800 | 0x1810f59d0 | game.rs:32069 |
| rearranged | GyrfalconPattern::HoverOverTower | 57.4 | 0x180dc4bd0 | 0x1810f5da0 | game.rs:30947 |
| rearranged | GyrfalconPattern::IsBloonValidAndInsideTowerRange | 57.4 | 0x180dc52a0 | 0x1810f6470 | game.rs:30639 |
| rearranged | NecromancerTargetTrackWithinRange::GeneratePoints | 57.4 | 0x180dcb970 | 0x1810fcb20 | game.rs:59578 |
| rearranged | RandomPosition::CheckPositions | 57.4 | 0x180dd27f0 | 0x1811077c0 | game.rs:25237 |
| rearranged | RotateToMiddleOfTargets::ApplyRotation | 57.4 | 0x180dd5530 | 0x18110a530 | game.rs:61911 |
| rearranged | RotateToPointer::Process | 57.4 | 0x180dd6270 | 0x18110b270 | game.rs:60740 |
| rearranged | SmartTargetTrack::GeneratePoints | 57.4 | 0x180ddcda0 | 0x18110f280 | game.rs:52727 |
| rearranged | TargetSelectedPoint::Initialise | 57.4 | 0x180dec5d0 | 0x18111bed0 | game.rs:27268 |
| rearranged | TargetSupplier::GetTarget | 57.4 | 0x180df0d30 | 0x181131530 | game.rs:59578 |
| rearranged | TargetSupplierSharedRange::PressTheGridsTogether | 57.4 | 0x180df0320 | 0x181130be0 | game.rs:59694 |
| rearranged | BeastHandlerLeash::DoesValidTowerExistForMerge | 57.4 | 0x180cfb440 | 0x181021ef0 | game.rs:36819 |
| rearranged | BeastHandlerLeash::GetTotalPowerForBeast | 57.4 | 0x180cfc560 | 0x181022fd0 | game.rs:36737 |
| rearranged | BeastHandlerLeash::GetTowerBehaviorCustomInputData | 57.4 | 0x180cfc930 | 0x181023390 | game.rs:36644 |
| rearranged | BeastHandlerLeash::OnDestroy | 57.4 | 0x180cfe700 | 0x181025110 | game.rs:36902 |
| rearranged | ComancheDefence::CreateDefenceHeli | 57.4 | 0x180d0a950 | 0x181037bf0 | game.rs:36070 |
| rearranged | DamageBasedAttackSpeed::CreateMutators | 57.4 | 0x180d19990 | 0x1810450b0 | game.rs:82335 |
| rearranged | DroneSupport::SyncMutators | 57.4 | 0x180d20050 | 0x18104bbf0 | game.rs:46418 |
| rearranged | HeliMovement::Attatched | 57.4 | 0x180d2a160 | 0x181055a00 | game.rs:30167 |
| rearranged | HeliMovement::UpdateRotation | 57.4 | 0x180d2d460 | 0x181058c50 | game.rs:30476 |
| rearranged | MagusPerfectusGraveyardStateManager::Initialise | 57.4 | 0x180d368b0 | 0x1810653e0 | game.rs:43547 |
| rearranged | MagusPerfectusGraveyardStateManager::SyncAttacksToGraveyardState | 57.4 | 0x180d37a90 | 0x1810665a0 | game.rs:56325 |
| rearranged | MonkeyTemple::ActOnSacrifice | 57.4 | 0x180d3e140 | 0x18106e1d0 | game.rs:44108 |
| rearranged | Monkeyopolis::Process | 57.4 | 0x180d49350 | 0x1810769f0 | game.rs:43018 |
| rearranged | MonkeyopolisUpgradeCost::GetUpgradeCost | 57.4 | 0x180d489a0 | 0x181076050 | game.rs:43188 |
| rearranged | MonkeyopolisUpgradeCost::IsUpgradeBlocked | 57.4 | 0x180d48d60 | 0x181076400 | game.rs:43188 |
| rearranged | PathMovement::FindCurrSupplier | 57.4 | 0x180d583f0 | 0x1810a4fd0 | game.rs:35149 |
| rearranged | PathMovement::Process | 57.4 | 0x180d58bd0 | 0x1810a57a0 | game.rs:35148 |
| rearranged | RosaliaMovement::GetPursuitDestination | 57.4 | 0x180d82ac0 | 0x1810b4760 | game.rs:29953 |
| rearranged | RosaliaMovement::PauseAttacks | 57.4 | 0x180d844e0 | 0x1810b6250 | game.rs:29595 |
| rearranged | RosaliaMovement::UpdateRotation | 57.4 | 0x180d86320 | 0x1810b7f80 | game.rs:30048 |
| rearranged | SelfStackingSupportCompounding::AddMutator | 57.4 | 0x180d87950 | 0x1810bc410 | game.rs:46778 |
| rearranged | SpiritTowerMovement::GetAccelerationState | 57.4 | 0x180d95d30 | 0x1810c79e0 | game.rs:29494 |
| rearranged | SpiritTowerMovement::IdleReposition | 57.4 | 0x180d969d0 | 0x1810c8660 | game.rs:29457 |
| rearranged | SpiritTowerMovement::TrackTowards | 57.4 | 0x180d97340 | 0x1810c8ff0 | game.rs:29231 |
| rearranged | Submerge::Attatched | 57.4 | 0x180d99ed0 | 0x1810cbb70 | game.rs:43568 |
| rearranged | SwitchTargetSupplierOnUpgrade::Attatched | 57.4 | 0x180d9e5b0 | 0x1810d04d0 | rec_replay.rs:1069 |
| rearranged | TranceTotemSpawner::SyncMutators | 57.4 | 0x180dbc8c0 | 0x1810e7fa0 | game.rs:45973 |
| rearranged | AdoraEmission::GetDirection | 57.4 | 0x180c36770 | 0x180f26360 | game.rs:82009 |
| rearranged | ArcEmission::GetDirection | 57.4 | 0x180c37590 | 0x180f27180 | game.rs:15306 |
| rearranged | EmissionRotationOffBloonDirection::OnGetDirection | 57.4 | 0x180c3b750 | 0x180f2b820 | game.rs:64056 |
| rearranged | Emission::BaseEmit | 57.4 | 0x180c3dce0 | 0x180f2dd80 | game.rs:8123 |
| rearranged | EmissionWithOffsets::Emit | 57.4 | 0x180c3d170 | 0x180f2d230 | game.rs:64486 |
| rearranged | GrappleEmission::Emit | 57.4 | 0x180c41090 | 0x180f32a90 | game.rs:53190 |
| rearranged | RandomArcEmission::GetDirection | 57.4 | 0x180c4a000 | 0x180f3b9b0 | game.rs:81928 |
| rearranged | RandomTargetSpread::Emit | 57.4 | 0x180c4b720 | 0x180f3d0d0 | game.rs:63762 |
| rearranged | SendToBank::Emit | 57.4 | 0x180c4bd30 | 0x180f3d6d0 | game.rs:62573 |
| rearranged | SingleEmissionAtTrackExit::Emit | 57.4 | 0x180c4c320 | 0x180f3dcb0 | data.rs:3005 |
| rearranged | SingleEmmisionTowardsTarget::GetDirection | 57.4 | 0x180c4d0f0 | 0x180f3ea50 | game.rs:82046 |
| rearranged | FilterWithTags::CantTargetMoab | 58.1 | 0x180f4bf30 | 0x180f326b0 | rec_replay.rs:24 |
| rearranged | AdoraTrackTarget::UpdateRotation | 57.4 | 0x180c85340 | 0x180fab130 | game.rs:23622 |
| rearranged | AdoraTrackTarget::UpdateVelocity | 57.4 | 0x180c85730 | 0x180fab520 | game.rs:23621 |
| rearranged | ArriveAtTarget::RotateToTarget | 57.4 | 0x180c87720 | 0x180fad430 | game.rs:13134 |
| rearranged | BrickellFreezeOtherMines::Collide | 57.4 | 0x180c88a10 | 0x180fae990 | game.rs:17100 |
| rearranged | Chilled::EmitIceShrapnel | 57.4 | 0x180c9a170 | 0x180fbff20 | game.rs:77468 |
| rearranged | Chilled::SlowNearby | 57.4 | 0x180c9b870 | 0x180fc1620 | game.rs:77388 |
| rearranged | CreateProjectilesInArea::GetNextProjectilePosition | 57.4 | 0x180ca8ab0 | 0x180fce9f0 | game.rs:80813 |
| rearranged | CreateProjectilesOnTrackOnExhaustFraction::GeneratePoints | 57.4 | 0x180ca9c40 | 0x180fcfb70 | game.rs:86445 |
| rearranged | EatBloon::EmitCash | 57.4 | 0x180cb98d0 | 0x180fdf7d0 | game.rs:14503 |
| rearranged | Galvanized::Initialise | 57.4 | 0x180cbfb40 | 0x180fe5a00 | game.rs:4636 |
| rearranged | HeatItUpDamageBuff::Expired | 57.4 | 0x180cc07e0 | 0x180fe6680 | game.rs:79471 |
| rearranged | KineticChargeProjectile::UpdateMovement | 57.4 | 0x180cc63d0 | 0x180fec230 | game.rs:80565 |
| rearranged | Knockback::Collide | 57.4 | 0x180cc6bd0 | 0x180feca30 | game.rs:16587 |
| rearranged | LightningRod::TryEmitLightning | 57.4 | 0x180cca610 | 0x180feef20 | game.rs:32951 |
| rearranged | MarkedToPopProjectileBehavior::SetTarget | 57.4 | 0x180ccc970 | 0x180ff2760 | game.rs:64878 |
| rearranged | ProjectileBlockerCollisionRebound::Process | 57.4 | 0x180cd1110 | 0x180ff6fd0 | game.rs:13369 |
| rearranged | SpawnZombieOnBloonDestroyed::Collide | 57.4 | 0x180cdfb80 | 0x181013730 | game.rs:15505 |
| rearranged | TrackTarget::Attatched | 57.4 | 0x180cf3ae0 | 0x1810198f0 | game.rs:64091 |
| rearranged | Projectile::CalcCantTargetMoab | 58.1 | 0x180fb3de0 | 0x180fb0ab0 | game.rs:13748 |
| rearranged | Projectile::CollideBloon | 57.4 | 0x180c8b970 | 0x180fb0f30 | game.rs:13967 |
| rearranged | Projectile::CollideBloons | 58.1 | 0x180fb4690 | 0x180fb1320 | game.rs:4773 |
| rearranged | Projectile::Exhausted | 57.4 | 0x180c8c570 | 0x180fb1b00 | game.rs:12855 |
| rearranged | Projectile::FilterBloon | 57.4 | 0x180c8c980 | 0x180fb1f10 | game.rs:81209 |
| rearranged | Tower::IsUpgradeBlocked | 57.4 | 0x180c10d20 | 0x180d0ea00 | game.rs:45168 |
| rearranged | Tower::MoveTower | 57.4 | 0x180c11a30 | 0x180d0f700 | map_logic.rs:2068 |
| rearranged | Tower::TransformXp | 57.4 | 0x180c17c40 | 0x180d15830 | game.rs:86610 |
| rearranged | Tower::UpdateBuffs | 57.4 | 0x180c186b0 | 0x180d16290 | game.rs:45085 |
| rearranged | TowerManager::CreateTower | 58.1 | 0x180e3b390 | 0x180e1f3d0 | rec_replay.rs:988 |
| rearranged | TowerManager::GetAreaDiscount | 57.4 | 0x180c28530 | 0x180e20530 | map_logic.rs:818 |
| rearranged | TowerManager::GetClosestTowers | 57.4 | 0x180c28d60 | 0x180e20d50 | game.rs:41752 |
| rearranged | TowerManager::GetDiscountMultiplier | 57.4 | 0x180c29250 | 0x180e21220 | game.rs:47383 |
| rearranged | TowerManager::GetFreeUpgrade | 57.4 | 0x180c294e0 | 0x180e214a0 | game.rs:47410 |
| rearranged | TowerManager::GetTowerCost | 57.4 | 0x180c2a420 | 0x180e22570 | game.rs:26214 |
| rearranged | TowerManager::TransformSellAmount | 57.4 | 0x180c2d860 | 0x180e258f0 | game.rs:44396 |
| rearranged | AlternateProjectile::GetEmission | 57.4 | 0x180c69170 | 0x180f8e2f0 | game.rs:7001 |
| rearranged | AngleToMapCenter::ProjectilesCreated | 57.4 | 0x180c69c90 | 0x180f8ee00 | game.rs:64538 |
| rearranged | BonusProjectileAfterInterval::ProjectilesCreated | 57.4 | 0x180c6baf0 | 0x180f90c60 | game.rs:65917 |
| rearranged | BurstWeaponBehavior::Process | 57.4 | 0x180c6c250 | 0x180f913d0 | game.rs:4830 |
| rearranged | CheckAirUnitOverTrack::FilterEmission | 57.4 | 0x180c6df80 | 0x180f930f0 | game.rs:61288 |
| rearranged | DuplicateProjectilePerEmit::ProjectilesCreated | 57.4 | 0x180c72ef0 | 0x180f98000 | game.rs:80366 |
| rearranged | EmissionsPerRoundFilter::Process | 57.4 | 0x180c75cb0 | 0x180f9ad80 | game.rs:9048 |
| rearranged | JungleVineLimitProjectile::FilterEmission | 57.4 | 0x180c7b880 | 0x180fa0940 | game.rs:61308 |
| rearranged | Offset::ProjectilesCreated | 57.4 | 0x180c7fa10 | 0x180fa4aa0 | game.rs:25311 |
| rearranged | RandomRotationWeaponBehavior::ProjectilesCreated | 57.4 | 0x180c90320 | 0x180fb5840 | game.rs:65891 |
| rearranged | ResetRateOnInitialise::Initialise | 57.4 | 0x180c90a80 | 0x180fb5f70 | game.rs:58096 |
| rearranged | Spin::ProjectilesCreated | 57.4 | 0x180c92b30 | 0x180fb8050 | game.rs:64632 |
| rearranged | SwapProjectile::GetEmitPositionForProjectile | 57.4 | 0x180c93e10 | 0x180fb92f0 | game.rs:62701 |
| rearranged | UseParentEject::EmitPosition | 57.4 | 0x180c978e0 | 0x180fbcd80 | game.rs:63333 |
| rearranged | Weapon::GetEjectPosition | 57.4 | 0x180c4f390 | 0x180f40cb0 | game.rs:63853 |
| rearranged | BossBloonManager::SpawnBoss | 57.4 | 0x180f4b920 | 0x18128b4b0 | bosses.rs:321 |
| rearranged | Map::BlockedByBlockerZone | 57.4 | 0x180f4fd80 | 0x18128f8c0 | game.rs:26168 |
| rearranged | Map::CanPlace | 57.4 | 0x180f513d0 | 0x181290f00 | game.rs:21788 |
| rearranged | Map::EndTowerMovementOnArea | 57.4 | 0x180f56b70 | 0x181296600 | map_logic.rs:2005 |
| rearranged | Map::GetAreaAtPoint | 57.4 | 0x180f57ea0 | 0x181297940 | map_logic.rs:808 |
| rearranged | Map::GetTrackEndPoints | 57.4 | 0x180f5b100 | 0x18129aac0 | game.rs:17883 |
| rearranged | Map::GetTrackStartPoint | 57.4 | 0x180f5b3a0 | 0x18129ad50 | game.rs:27270 |
| rearranged | Map::IsTargetLineClear | 57.4 | 0x180f5c3b0 | 0x18129bd30 | game.rs:24678 |
| rearranged | PathManager::FindGlobalBest | 57.4 | 0x180f6a7d0 | 0x1812a9ea0 | game.rs:28774 |
| rearranged | PathManager::GetPathSegmentsInRange | 57.4 | 0x180f6ba10 | 0x1812ab0a0 | game.rs:18057 |
| rearranged | PathManager::Reset | 57.4 | 0x180f6c840 | 0x1812abea0 | game.rs:19854 |
| rearranged | MonkeyAnimationController::SetState | 57.4 | 0x1815264c0 | 0x181871c70 | anim.rs:1839 |
| rearranged | BeastHandlerMergeInput::EnterInputMode | 57.4 | 0x180a3e9c0 | 0x180d94250 | data.rs:1239 |
| rearranged | BuffIndicatorUi::GroupStackableBuffs | 57.4 | 0x180a42c00 | 0x180dade10 | game.rs:45087 |
| rearranged | BuffIndicatorUi::UpdatePlacedTowerBuffs | 57.4 | 0x180a43b60 | 0x180daed70 | game.rs:45094 |
| rearranged | HeatItUpDamageMutator::Mutate | 57.4 | 0x1811e40b0 | 0x181536c70 | game.rs:46264 |
| rearranged | JarOfPicklesMutator::Mutate | 57.4 | 0x181123150 | 0x181486a20 | geraldo.rs:810 |
| rearranged | Mutator::Mutate | 57.4 | 0x180c21e70 | 0x180e19e90 | game.rs:44365 |
| rearranged | Mutator::Mutate | 57.4 | 0x180c223c0 | 0x180e1a3e0 | game.rs:44371 |
| rearranged | Mutator::Mutate | 57.4 | 0x180c225f0 | 0x180e1a610 | game.rs:44268 |
| rearranged | Mutator::Mutate | 57.4 | 0x180c22830 | 0x180e1a850 | game.rs:44362 |
| rearranged | Mutator::Mutate | 57.4 | 0x180c22a70 | 0x180e1aa90 | game.rs:44380 |
| rearranged | MutatorTower::Mutate | 57.4 | 0x180d795b0 | 0x1810a3210 | game.rs:46631 |
| rearranged | PierceMutator::Mutate | 57.4 | 0x180d92b80 | 0x1810bb9a0 | game.rs:20242 |
| rearranged | PierceUpMutator::Mutate | 57.4 | 0x1811ea410 | 0x181542560 | game.rs:46263 |
| rearranged | RangeMutator::Mutate | 57.4 | 0x181245af0 | 0x1815a6890 | game.rs:47262 |
| rearranged | RangeMutatorClass::Mutate | 57.4 | 0x18122cb10 | 0x181584380 | game.rs:63406 |
| rearranged | SeeInvisibilityPotionMutator::Mutate | 57.4 | 0x18112f5b0 | 0x181492f10 | geraldo.rs:846 |
| rearranged | RemotingConfiguration::IsWellKnownClientType | 57.4 | 0x182ac0640 | 0x183051350 | game.rs:4670 |
| rearranged | TowerTimeSlowMutatorClass::Mutate | 57.4 | 0x1811138a0 | 0x18145d260 | powers.rs:887 |
| same | <>c::<Init>b__27_1 | 57.4 | 0x180f78ef0 | 0x1812b86a0 | game.rs:28776 |
| same | <>c::<UpdateMutators>b__9_0 | 57.4 | 0x180dc0310 | 0x1810ea580 | game.rs:46038 |
| same | <>c__DisplayClass11_0::<Activate>b__1 | 57.4 | 0x180e43ee0 | 0x181189db0 | game.rs:42218 |
| same | <FindTowersToAffect>d__10::MoveNext | 57.4 | 0x180e43870 | 0x18116c610 | game.rs:42059 |
| same | <GetTargets>d__10::MoveNext | 57.4 | 0x180dbda40 | 0x1810e9820 | game.rs:52782 |
| same | <GetTargets>d__10::MoveNext | 57.4 | 0x180df1360 | 0x18111d810 | game.rs:52730 |
| same | <GetTargets>d__4::MoveNext | 57.4 | 0x180dd9e70 | 0x18111e710 | game.rs:60625 |
| same | <GetTargets>d__4::MoveNext | 57.4 | 0x180df2750 | 0x18111ee80 | game.rs:79340 |
| same | <GetTargets>d__5::MoveNext | 57.4 | 0x180c4d360 | 0x180f3ecb0 | game.rs:35009 |
| same | <GetTargets>d__6::MoveNext | 57.4 | 0x180e0af40 | 0x181136290 | game.rs:60339 |
| same | <GetTargets>d__8::MoveNext | 57.4 | 0x180e0b7d0 | 0x181136dc0 | game.rs:6522 |
| same | <GetValidExitPaths>d__25::MoveNext | 57.4 | 0x180f78680 | 0x1812b7fa0 | game.rs:54867 |
| same | AddAcidicMixtureToProjectileMutator::Mutate | 57.4 | 0x1811b8a00 | 0x181504640 | game.rs:8844 |
| same | AirUnitMutator::Mutate | 58.0 | 0x1815cb250 | 0x1815d2b30 | game.rs:29634 |
| same | DamageOverTimeModel::set_Interval | 57.4 | 0x181173d40 | 0x1814c13d0 | game.rs:69590 |
| same | WindlashBehaviorModel::get_WindMutator | 58.0 | 0x1814df470 | 0x1814e6ca0 | game.rs:34049 |
| same | BloonBehaviorModelWithTowerTracking::GetTower | 57.4 | 0x1811511d0 | 0x1814b6430 | game.rs:42425 |
| same | BloonModel::GetTotalLeakDamage | 57.4 | 0x181151e20 | 0x1814b75f0 | game.rs:68911 |
| same | BuffIndicatorModel::.ctor | 57.4 | 0x181118650 | 0x18147c630 | game.rs:45089 |
| same | BottleHotSauceBehaviorModel::IsTowerModelValid | 57.4 | 0x181117b70 | 0x18147bb50 | geraldo.rs:629 |
| same | JarOfPicklesBehaviorModel::.ctor | 57.4 | 0x181122d40 | 0x181486610 | geraldo.rs:818 |
| same | SeeInvisibilityPotionBehaviorModel::.ctor | 57.4 | 0x18112ef70 | 0x1814928d0 | geraldo.rs:852 |
| same | ShipCaptureControllerModel::GetLeftShipStatus | 57.4 | 0x181131a10 | 0x181495370 | map_logic.rs:1066 |
| same | ShipCaptureControllerModel::GetRightShipStatus | 57.4 | 0x181131a20 | 0x181495380 | map_logic.rs:1067 |
| same | MonkeyBoostModel::.ctor | 57.4 | 0x181105d30 | 0x18144f5d0 | powers.rs:769 |
| same | CallToArmsModel::get_IsHomelandDefense | 57.4 | 0x181274940 | 0x1815d6820 | game.rs:44758 |
| same | CallToArmsModel::get_Mutator | 57.4 | 0x181274980 | 0x1815d6860 | game.rs:9671 |
| same | BeastHandlerLeashModel::.cctor | 57.4 | 0x1811f40b0 | 0x181557340 | game.rs:36805 |
| same | IncreaseTowerWorthOverRoundsModel::GetWorthMultiplier | 57.4 | 0x1812191d0 | 0x1815732d0 | geraldo.rs:334 |
| same | TowerBehaviorBuffModel::GetBuffIndicatorModel | 57.4 | 0x18124c210 | 0x1815b3d30 | data.rs:2395 |
| same | TierFiveCountModModel::Mutate | 57.4 | 0x1812b1eb0 | 0x1816063d0 | game.rs:11258 |
| same | PsiEffectModel::GetFramesUntilBloonCompletelyPopped | 57.4 | 0x1811f6d70 | 0x181543ed0 | game.rs:74498 |
| same | RefreshPierceModel::.ctor | 57.4 | 0x1811f93d0 | 0x1815465f0 | game.rs:13317 |
| same | RotateModel::.ctor | 57.4 | 0x1811faeb0 | 0x181547fc0 | game.rs:81077 |
| same | TravelAlongPathModel::.ctor | 57.4 | 0x181202680 | 0x18154fdd0 | game.rs:13451 |
| same | TravelStraitModel::set_Lifespan | 57.4 | 0x181202b90 | 0x1815502e0 | game.rs:63393 |
| same | TravelStraitSlowdownModel::Clone | 57.4 | 0x181202bd0 | 0x181550320 | game.rs:63564 |
| same | TowerModel::IsAmphibiousBased | 57.4 | 0x1811b3a90 | 0x1814ffd20 | game.rs:47173 |
| same | TowerModel::IsWaterBased | 57.4 | 0x1811b4280 | 0x181500670 | game.rs:47175 |
| same | TowerModel::get_isPowerTower | 58.1 | 0x181507f40 | 0x1815014a0 | bosses.rs:4457 |
| same | GreatWhiteEffect::Process | 57.4 | 0x18102c8a0 | 0x18136a8f0 | game.rs:5020 |
| same | GreatWhiteEffect::SetGrabbedBloon | 57.4 | 0x18102cbd0 | 0x18136ac20 | game.rs:53383 |
| same | GreatWhiteEffect::UpdatePosition | 57.4 | 0x18102d1c0 | 0x18136b210 | game.rs:53529 |
| same | HeliGroupOffset::CalculateAvailableOffsets | 57.4 | 0x18102dbf0 | 0x18136bc40 | game.rs:1466 |
| same | HeliGroupOffset::GetAvailableOffset | 57.4 | 0x18102df90 | 0x18136bfe0 | game.rs:30284 |
| same | TransformBehavior::SetParent | 58.1 | 0x18137ef90 | 0x181378cb0 | game.rs:62634 |
| same | DashForwardsAction::PerformAction | 58.1 | 0x18136bb80 | 0x1813659e0 | bosses.rs:1105 |
| same | DashForwardsAction::PreCollision | 58.1 | 0x18136bbd0 | 0x181365a30 | bosses.rs:1112 |
| same | DashForwardsAction::Process | 58.1 | 0x18136bd20 | 0x181365b80 | bosses.rs:1623 |
| same | GenerateArmourAction::LateSetSaveMetaData | 58.1 | 0x18136f060 | 0x181368e70 | save.rs:292 |
| same | GenerateShieldAction::OnSpawn | 58.1 | 0x18136f440 | 0x181369250 | bosses.rs:424 |
| same | AddHeatAction::PerformAction | 58.1 | 0x18130baa0 | 0x181305f40 | bosses.rs:1479 |
| same | BuffBloonSpeed::OnBloonSpawned | 58.1 | 0x1813254d0 | 0x18131f740 | bosses.rs:2393 |
| same | CreatePropsOnBloonAction::OnDestroy | 58.1 | 0x181312ae0 | 0x18130cf30 | bosses.rs:1577 |
| same | DamageOverTime::OnDestroy | 57.4 | 0x180fe5480 | 0x181324270 | game.rs:51709 |
| same | DesperadoMark::GetModifiedDamage | 57.4 | 0x180fe5ba0 | 0x181324960 | game.rs:47556 |
| same | DesperadoMark::GetModifiedDamage | 58.0 | 0x18131d910 | 0x181324960 | game.rs:14789 |
| same | DistributeCash::PostDegrade | 57.4 | 0x180fea0e0 | 0x181328e30 | game.rs:42372 |
| same | FireballAction::FireballTower | 58.1 | 0x1813154a0 | 0x18130f870 | game.rs:35957 |
| same | FireballAction::GetTowerTargettingBasedOnIndex | 58.1 | 0x181315c40 | 0x181310000 | bosses.rs:4454 |
| same | FireballAction::MoveFireballs | 58.1 | 0x181316000 | 0x1813103c0 | bosses.rs:4562 |
| same | FireballAction::PerformAction | 58.1 | 0x181316710 | 0x181310ac0 | bosses.rs:4451 |
| same | FireballAction::ShootFireballs | 58.1 | 0x181316d40 | 0x1813110e0 | bosses.rs:4452 |
| same | Grow::Process | 57.4 | 0x180ff1b70 | 0x181350df0 | game.rs:52097 |
| same | Haunt::Attatched | 57.4 | 0x180ff5fa0 | 0x181351460 | game.rs:14326 |
| same | Haunt::GetModifiedDamage | 57.4 | 0x180ff63b0 | 0x181351870 | game.rs:4395 |
| same | HealthPercentTrigger::Damage | 58.1 | 0x181357d60 | 0x181351da0 | game.rs:14898 |
| same | HealthPercentTrigger::GetModifiedDamage | 58.1 | 0x1813582a0 | 0x1813522e0 | game.rs:72459 |
| same | Hex::ModifyDamageResult | 57.4 | 0x180ff7980 | 0x181352e70 | game.rs:47808 |
| same | Hex::Process | 57.4 | 0x180ff7d90 | 0x181353270 | game.rs:69436 |
| same | IgnoreDmgImmunity::PreCollision | 57.4 | 0x180ff8120 | 0x181353600 | game.rs:14020 |
| same | IncreaseDamageFromType::GetModifiedDamage | 57.4 | 0x180ff8630 | 0x181353b10 | game.rs:14735 |
| same | InvulnerableMutator::Mutate | 58.1 | 0x18135a370 | 0x181354390 | bosses.rs:1121 |
| same | MoabBarrageBloonBehavior::CheckExplosionTick | 57.4 | 0x180ffc330 | 0x181357ac0 | game.rs:69388 |
| same | MoabBarrageBloonBehavior::DealDamage | 57.4 | 0x180ffc940 | 0x1813580d0 | game.rs:69390 |
| same | MoabBarrageBloonBehavior::Initialise | 57.4 | 0x180ffc9f0 | 0x181358180 | game.rs:4486 |
| same | MoveWithAirUnit::SetAirUnit | 57.4 | 0x180ffddd0 | 0x181359540 | game.rs:7392 |
| same | MoveWithWind::Attatched | 57.4 | 0x180ffec70 | 0x18135a3e0 | game.rs:71861 |
| same | OverheatTrigger::AddHeat | 58.1 | 0x181378a30 | 0x1813727b0 | bosses.rs:4160 |
| same | OverheatTrigger::GetModifiedDamage | 58.1 | 0x181378ef0 | 0x181372c70 | bosses.rs:4182 |
| same | OverheatTrigger::Initialise | 58.1 | 0x1813793e0 | 0x181373160 | bosses.rs:183 |
| same | OverheatTrigger::InitialiseZone | 58.1 | 0x181379120 | 0x181372ea0 | bosses.rs:4360 |
| same | OverheatTrigger::OnImmuneFromHit | 58.1 | 0x181379730 | 0x1813734b0 | bosses.rs:4163 |
| same | OverheatTrigger::OnTowerCreated | 58.1 | 0x1813797c0 | 0x181373540 | bosses.rs:4337 |
| same | OverheatTrigger::Process | 58.1 | 0x181379f80 | 0x181373d00 | bosses.rs:4117 |
| same | OverheatTrigger::TowerEnter | 58.1 | 0x18137a580 | 0x181374300 | bosses.rs:4361 |
| same | PatsBigSqueezeWind::Initialise | 57.4 | 0x1810019d0 | 0x18135b440 | game.rs:68378 |
| same | PatsBigSqueezeWind::Process | 57.4 | 0x181001b80 | 0x18135b5f0 | game.rs:68377 |
| same | PauseMovementMutator::Mutate | 58.1 | 0x181318c60 | 0x181312ff0 | bosses.rs:1070 |
| same | PhayzeBehavior::Initialise | 58.1 | 0x181361de0 | 0x18135bd70 | bosses.rs:242 |
| same | PhayzeBehavior::OnDestroy | 58.1 | 0x181362070 | 0x18135c000 | bosses.rs:4098 |
| same | PhayzeBehavior::RestoreCamo | 58.1 | 0x181362b90 | 0x18135caf0 | bosses.rs:3650 |
| same | PhayzeBehavior::TogglePhayzeTimerEffects | 58.1 | 0x181362e60 | 0x18135cdc0 | bosses.rs:1050 |
| same | PhayzeBehavior::UpdateShieldSpeed | 58.1 | 0x181363360 | 0x18135d2a0 | bosses.rs:4000 |
| same | PhayzeTimerAction::PerformAction | 58.1 | 0x181319740 | 0x181313ac0 | bosses.rs:1388 |
| same | PlayAnimTriggerAction::PerformAction | 58.1 | 0x1813198c0 | 0x181313c40 | bosses.rs:1068 |
| same | ProjectileOverTime::OnDestroy | 57.4 | 0x181004b20 | 0x18135e540 | game.rs:49385 |
| same | RangeReductionZone::Attatched | 58.1 | 0x181365ef0 | 0x18135fdd0 | bosses.rs:4422 |
| same | RedirectBloonSpawnAction::ChangeBloonSpawn | 58.1 | 0x18131d1e0 | 0x1813174c0 | game.rs:83216 |
| same | RedirectBloonSpawnAction::OnDestroy | 58.1 | 0x18131d800 | 0x181317ae0 | bosses.rs:1351 |
| same | RedirectBloonSpawnAction::PerformAction | 58.1 | 0x18131d860 | 0x181317b40 | bosses.rs:1345 |
| same | SetInvulnerableAction::SetInvulnerable | 58.1 | 0x18131f3b0 | 0x181319650 | bosses.rs:1119 |
| same | SetSpeedPercentAction::PerformAction | 58.1 | 0x1813364e0 | 0x181330610 | bosses.rs:1125 |
| same | SpawnBloonsAction::PerformAction | 58.1 | 0x181336750 | 0x181330880 | bosses.rs:1057 |
| same | SpawnBloonsAction::Process | 57.4 | 0x180fda5f0 | 0x1813309e0 | bosses.rs:1959 |
| same | SpawnBloonsAction::SpawnBloon | 57.4 | 0x180fda6e0 | 0x181330ad0 | bosses.rs:1959 |
| same | SpawnBloonsAction::SpawnBloon | 58.1 | 0x1813369a0 | 0x181330ad0 | bosses.rs:2098 |
| same | SpawnChildren::CreatedChildren | 57.4 | 0x181008930 | 0x181362320 | game.rs:761 |
| same | SpawnDeathAnim::OnSpawn | 58.1 | 0x181369050 | 0x181362f30 | bosses.rs:1769 |
| same | SpawnDeathAnim::SetSpecialBloonsInvulnerable | 58.1 | 0x181369250 | 0x181363130 | diamondback.rs:180 |
| same | SpawnTombstoneBloonsAction::Attatched | 58.1 | 0x181337350 | 0x181331480 | bosses.rs:3298 |
| same | TimeTrigger::Initialise | 58.1 | 0x18137e560 | 0x1813782a0 | bosses.rs:512 |
| same | TimeTrigger::Process | 58.1 | 0x18137e660 | 0x1813783a0 | bosses.rs:1673 |
| same | WaitForSecondsAction::PerformAction | 58.1 | 0x1813396a0 | 0x1813337b0 | bosses.rs:1085 |
| same | WaitForSecondsAction::Process | 58.1 | 0x1813396e0 | 0x1813337f0 | bosses.rs:1675 |
| same | WindlashBehavior::Initialise | 57.4 | 0x18103be00 | 0x181379e70 | game.rs:1637 |
| same | Bloon::AddMutator | 57.4 | 0x180fb0520 | 0x1812eec30 | game.rs:31307 |
| same | Bloon::ExecuteDamageTask | 57.4 | 0x180fb29a0 | 0x1812f1020 | game.rs:72240 |
| same | Bloon::IsBloonValidForPushback | 57.4 | 0x180fb4240 | 0x1812f28a0 | game.rs:72215 |
| same | Bloon::PercThroughMap | 57.4 | 0x180fb54f0 | 0x1812f3bc0 | game.rs:73370 |
| same | Bloon::Process | 57.4 | 0x180fb5be0 | 0x1812f42b0 | game.rs:21214 |
| same | Bloon::WillPopBloon | 57.4 | 0x180fb8150 | 0x1812f6840 | game.rs:78077 |
| same | Bloon::get_IsInvulnerable | 57.4 | 0x180fb8bc0 | 0x1812f7290 | game.rs:21360 |
| same | Bloon::get_IsInvulnerable | 58.1 | 0x1812fcd90 | 0x1812f7290 | bosses.rs:1767 |
| same | Bloon::set_IsInvulnerable | 58.1 | 0x1812fd4e0 | 0x1812f79e0 | bosses.rs:1769 |
| same | BloonDegradeStep::GetEffectiveHealth | 57.4 | 0x180faf9f0 | 0x181306860 | game.rs:19549 |
| same | BloonManager::CompareBracketClose | 57.4 | 0x180fc9650 | 0x181309a30 | game.rs:28329 |
| same | MermonkeyTrance::MoveInCirclePattern | 57.4 | 0x180fbee20 | 0x1812fd430 | game.rs:1598 |
| same | MermonkeyTrance::Process | 58.1 | 0x1813036e0 | 0x1812fdbb0 | game.rs:24836 |
| same | ScrapperBloonBehavior::Attatched | 58.0 | 0x1812f8b30 | 0x1812ffb00 | game.rs:61892 |
| same | ScrapperBloonBehavior::Chip | 58.0 | 0x1812f8b60 | 0x1812ffb30 | game.rs:1526 |
| same | ScrapperBloonBehavior::Move | 58.0 | 0x1812f8ec0 | 0x1812ffe90 | game.rs:1526 |
| same | ScrapperBloonBehavior::PostDegrade | 58.0 | 0x1812f9290 | 0x181300260 | game.rs:1526 |
| same | Targetting::CanHitMoab | 57.4 | 0x180fdb200 | 0x181319ff0 | game.rs:22620 |
| same | Balance::ManaGenerationEquation | 57.4 | 0x180faf220 | 0x1812ee560 | corvus.rs:1793 |
| same | CorvusManager::AddMana | 57.4 | 0x180f92fc0 | 0x1812d2540 | corvus.rs:1785 |
| same | CorvusManager::HauntedBloonCreated | 57.4 | 0x180f98fa0 | 0x1812d8490 | game.rs:14329 |
| same | CorvusManager::OnBloonDegrade | 57.4 | 0x180f9a050 | 0x1812d9520 | game.rs:49493 |
| same | CorvusManager::UpdateAttunmentRates | 57.4 | 0x180f9ec60 | 0x1812de0d0 | game.rs:14680 |
| same | BottleHotSauceBehavior::CheckLocation | 57.4 | 0x180f92d00 | 0x1812d2280 | geraldo.rs:591 |
| same | GeraldoChangeTowerBehavior::CheckLocation | 57.4 | 0x180fa2f20 | 0x1812e2350 | geraldo.rs:458 |
| same | GeraldoChangeTowerBehavior::IsPositionValid | 57.4 | 0x180fa30c0 | 0x1812e24f0 | geraldo.rs:590 |
| same | JarOfPicklesBehavior::Activate | 57.4 | 0x180fa4700 | 0x1812e3af0 | game.rs:45283 |
| same | JarOfPicklesBehavior::IsTowerValid | 57.4 | 0x180fa4da0 | 0x1812e4190 | geraldo.rs:590 |
| same | SeeInvisibilityPotionBehavior::Activate | 57.4 | 0x180fa7cf0 | 0x1812e70f0 | geraldo.rs:847 |
| same | GeraldoShopInventory::CombineStock | 57.4 | 0x180f7e500 | 0x1812bdc60 | geraldo.rs:873 |
| same | GeraldoShopInventory::DeductStock | 57.4 | 0x180f7e6b0 | 0x1812bde10 | geraldo.rs:559 |
| same | GeraldoShopInventory::GetModifiedCost | 57.4 | 0x180f7e770 | 0x1812bded0 | geraldo.rs:316 |
| same | InputManager::QueryPlacementPosition | 57.4 | 0x180f83240 | 0x1812c2900 | game.rs:25190 |
| same | TowerInventory::CreatedTower | 57.4 | 0x180fa9740 | 0x1812e8b30 | game.rs:43162 |
| same | CycleAreasAction::PerformAction | 57.4 | 0x180f7b680 | 0x1812bada0 | map_logic.rs:2771 |
| same | MovingPlatformAction::GotoPostAction | 57.4 | 0x180f87bb0 | 0x1812c71d0 | map_logic.rs:1960 |
| same | MovingPlatformAction::MoveSimAreas | 57.4 | 0x180f88220 | 0x1812c7840 | map_logic.rs:2064 |
| same | MovingPlatformAction::PerformAction | 57.4 | 0x180f88600 | 0x1812c7c20 | map_logic.rs:2709 |
| same | MovingPlatformAction::Process | 57.4 | 0x180f88680 | 0x1812c7ca0 | map_logic.rs:2001 |
| same | RotateAreaAction::GotoPostAction | 57.4 | 0x180f8d190 | 0x1812cc730 | map_logic.rs:1546 |
| same | RotateAreaAction::Initialise | 57.4 | 0x180f8d390 | 0x1812cc920 | map_logic.rs:2737 |
| same | RotateAreaAction::PerformAction | 57.4 | 0x180f8d600 | 0x1812ccb90 | map_logic.rs:2741 |
| same | RotateAreaAction::Process | 57.4 | 0x180f8d720 | 0x1812cccb0 | map_logic.rs:1335 |
| same | AfterRoundTrigger::CheckIfTriggered | 57.4 | 0x180f79f20 | 0x1812b9660 | map_logic.rs:771 |
| same | AfterRoundTrigger::OnRoundSet | 57.4 | 0x180f7a500 | 0x1812b9c40 | map_logic.rs:1060 |
| same | AfterRoundTrigger::TriggerCond | 57.4 | 0x180f7a5b0 | 0x1812b9cf0 | map_logic.rs:5 |
| same | ShipCaptureController::OnRoundSet | 57.4 | 0x180f8eef0 | 0x1812ce490 | map_logic.rs:1188 |
| same | ShipCaptureController::OnRoundStart | 57.4 | 0x180f8ef00 | 0x1812ce4a0 | map_logic.rs:1217 |
| same | ShipCaptureController::UpdateActivePaths | 57.4 | 0x180f8f010 | 0x1812ce5b0 | map_logic.rs:1082 |
| same | ShipCaptureController::UpdateShips | 57.4 | 0x180f8f160 | 0x1812ce700 | map_logic.rs:1100 |
| same | BehaviorMutator::.ctor | 57.4 | 0x180f310c0 | 0x181271650 | game.rs:2069 |
| same | Mutable::AddMutator | 57.4 | 0x180f34f20 | 0x181275420 | game.rs:2065 |
| same | Mutable::CopyMutatorsFrom | 57.4 | 0x180f35ac0 | 0x181275fb0 | game.rs:2851 |
| same | Mutable::IsMutatedBy | 57.4 | 0x180f36670 | 0x181276b20 | game.rs:3228 |
| same | Mutable::RemoveMutator | 57.4 | 0x180f36da0 | 0x181277250 | game.rs:78685 |
| same | RootObject::ProcessRootObject | 58.0 | 0x181279e00 | 0x181280dc0 | bosses.rs:4421 |
| same | CashDrop::Activate | 57.4 | 0x180f312d0 | 0x181271860 | powers.rs:780 |
| same | DartTime::BloonSpawned | 57.4 | 0x180f326e0 | 0x181272c50 | powers.rs:914 |
| same | DartTime::Process | 57.4 | 0x180f32900 | 0x181272e70 | powers.rs:882 |
| same | GeraldoPurchaseManager::CanPurchase | 57.4 | 0x180f34000 | 0x181274540 | geraldo.rs:537 |
| same | PowerManager::Activate | 57.4 | 0x180f37920 | 0x181277dd0 | powers.rs:1 |
| same | Thrive::OnRoundStart | 57.4 | 0x180f42ee0 | 0x181282b00 | powers.rs:922 |
| same | Math::CapAngle180 | 57.4 | 0x180f1ec70 | 0x18125dd10 | game.rs:35189 |
| same | Math::DeltaAngle | 57.4 | 0x180f1ed80 | 0x1806b64e0 | game.rs:35189 |
| same | Math::FindIntersectionLineLine | 57.4 | 0x180f1f240 | 0x18125e270 | game.rs:1408 |
| same | Math::LerpAngle | 57.4 | 0x180f1fa80 | 0x18125eaa0 | game.rs:27641 |
| same | Math::PointOnCircleCircumference | 57.4 | 0x180f20770 | 0x18125f790 | game.rs:35183 |
| same | Math::PointOnElipseCircumference | 57.4 | 0x180f207e0 | 0x18125f800 | game.rs:35184 |
| same | Polygon::Intersects | 57.4 | 0x180f233e0 | 0x181262400 | game.rs:26111 |
| same | Vector2::AngleBetween | 57.4 | 0x180f45550 | 0x1812850f0 | game.rs:1426 |
| same | Vector2::Rotate | 57.4 | 0x180f45cf0 | 0x181285890 | game.rs:5579 |
| same | Vector2::RotateAroundPoint | 57.4 | 0x180f45c20 | 0x1812857c0 | map_logic.rs:1339 |
| same | Vector3::AngleBetween | 57.4 | 0x180f475f0 | 0x181287190 | game.rs:73508 |
| same | Vector3::RandomOffsetFromRadius | 57.4 | 0x180f47ff0 | 0x181287b90 | game.rs:63798 |
| same | Vector3::ToDisplaySpace | 57.4 | 0x180f48400 | 0x181287fa0 | game.rs:5006 |
| same | Vector3::ToSimulationSpace | 57.4 | 0x180f485a0 | 0x181288140 | game.rs:5007 |
| same | Simulation::AddCash | 57.4 | 0x180b43190 | 0x180bee580 | game.rs:42426 |
| same | Simulation::AddHealth | 57.4 | 0x180b434b0 | 0x180bee8a0 | rec_replay.rs:742 |
| same | Simulation::DistributePlacementAreaInventory | 57.4 | 0x180b45400 | 0x180bf07f0 | coop_areas.rs:6 |
| same | Simulation::GetIncomeMultiplierForRound | 57.4 | 0x180b47310 | 0x180bf26c0 | game.rs:47552 |
| same | Simulation::StockStandardTowerInventory | 57.4 | 0x180b500d0 | 0x180bfb6d0 | game.rs:12799 |
| same | Simulation::TakeDamage | 57.4 | 0x180b50840 | 0x180bfbe40 | game.rs:68928 |
| same | Simulation::TiersRemaining | 57.4 | 0x180b50b70 | 0x180bfc170 | challenge.rs:230 |
| same | CrossTheStreamsSimBehavior::Initialise | 57.4 | 0x180e6ef10 | 0x18124ba50 | game.rs:19286 |
| same | HeroXpInjection::OnTowerCreated | 57.4 | 0x180e71a90 | 0x181251aa0 | game.rs:27126 |
| same | PreGamePrep::OnMatchReady | 57.4 | 0x180e75480 | 0x181255330 | game.rs:17882 |
| same | ShieldPerRound::OnRoundStart | 57.4 | 0x180f29c40 | 0x181269d90 | game.rs:19859 |
| same | Ability::Activate | 57.4 | 0x180df7e20 | 0x1811248c0 | game.rs:41665 |
| same | Ability::IsReady | 57.4 | 0x180df9e80 | 0x181126900 | game.rs:39207 |
| same | Ability::OnRoundStartSim | 57.4 | 0x180dfacd0 | 0x181127720 | game.rs:19866 |
| same | Ability::RefreshCooldown | 57.4 | 0x180dfb0e0 | 0x181127d20 | game.rs:66573 |
| same | ActivateAttack::CanUseAbility | 57.4 | 0x180e029b0 | 0x181129f80 | game.rs:40548 |
| same | ActivateAttack::Process | 57.4 | 0x180e03360 | 0x18112a930 | game.rs:66429 |
| same | ActivateLightningRodZap::Activate | 57.4 | 0x180e05320 | 0x181140580 | game.rs:41925 |
| same | Biohack::FilterTower | 57.4 | 0x180e17400 | 0x18114a890 | game.rs:41755 |
| same | CallToArms::IsActive | 57.4 | 0x180c75890 | 0x180f9a970 | game.rs:40749 |
| same | CreateProjectileOnAbilityActivate::Activate | 57.4 | 0x180e1f640 | 0x181157cb0 | game.rs:42029 |
| same | CreateProjectileOnAbilityActivate::IsActive | 57.4 | 0x180e1f9f0 | 0x181158060 | game.rs:40827 |
| same | Darkshift::Activate | 57.4 | 0x180e21420 | 0x181159470 | game.rs:41281 |
| same | Darkshift::Process | 57.4 | 0x180e225e0 | 0x18115a680 | game.rs:66559 |
| same | DetectCamoOnAbility::Activate | 57.4 | 0x180e28880 | 0x18115d7c0 | game.rs:41259 |
| same | DroneSwarm::Process | 57.4 | 0x180e2c420 | 0x181161350 | game.rs:36220 |
| same | DroneSwarm::UpdatedModel | 57.4 | 0x180e2d670 | 0x181162590 | game.rs:38018 |
| same | FinalStrike::Activate | 57.4 | 0x180e2f340 | 0x181164790 | game.rs:41271 |
| same | FinalStrike::IsBloonValid | 57.4 | 0x180e2f9f0 | 0x181164e40 | game.rs:54043 |
| same | FinalStrike::LaunchMissile | 57.4 | 0x180e2fa80 | 0x181164ed0 | game.rs:54045 |
| same | FinalStrike::Process | 57.4 | 0x180e30120 | 0x181165520 | game.rs:54040 |
| same | FinalStrike::UpdateMissileLaunching | 57.4 | 0x180e30c60 | 0x181166060 | game.rs:54040 |
| same | FrozenBurial::Activate | 57.4 | 0x180e33420 | 0x181167ef0 | game.rs:42082 |
| same | FrozenCascade::Process | 57.4 | 0x180e348b0 | 0x181169350 | game.rs:72488 |
| same | LeakDamageMultiplier::Activate | 57.4 | 0x180e378b0 | 0x18116c310 | game.rs:40165 |
| same | LeapingSword::Activate | 57.4 | 0x180e37bb0 | 0x18116cfb0 | game.rs:41914 |
| same | LeapingSword::GetTarget | 57.4 | 0x180e38600 | 0x18116d9f0 | game.rs:54110 |
| same | LeapingSword::IsActive | 57.4 | 0x180e39210 | 0x18116e5f0 | game.rs:40814 |
| same | MarkedToPop::Activate | 57.4 | 0x180e3b6d0 | 0x181170a10 | game.rs:6585 |
| same | MonkeyFanClub::<Activate>b__11_0 | 57.4 | 0x180e3e5e0 | 0x1811738c0 | game.rs:42138 |
| same | MonkeyFanClub::Initialise | 57.4 | 0x180e3dd50 | 0x181173040 | game.rs:42220 |
| same | MorphTower::Process | 57.4 | 0x180e412e0 | 0x181176580 | game.rs:57785 |
| same | PlaceProjectileAt::Activate | 57.4 | 0x180e4d340 | 0x181181710 | game.rs:40885 |
| same | PlaceProjectileAt::GetCustomInputData | 57.4 | 0x180e4dcf0 | 0x1811820b0 | game.rs:39016 |
| same | PlaceProjectileAt::Process | 57.4 | 0x180e4dfb0 | 0x181182370 | game.rs:40887 |
| same | ScrapToCash::OnTowerSold | 58.0 | 0x1811849b0 | 0x18118b880 | game.rs:44509 |
| same | SwordCharge::Activate | 57.4 | 0x180e5a0c0 | 0x181190260 | game.rs:41898 |
| same | SwordCharge::IsActive | 57.4 | 0x180e5b930 | 0x181191a70 | game.rs:40823 |
| same | SwordCharge::OnProjectilePathChanged | 57.4 | 0x180e5b950 | 0x181191a90 | game.rs:54917 |
| same | SwordCharge::Process | 57.4 | 0x180e5bcc0 | 0x181191e00 | game.rs:54713 |
| same | SwordCharge::StartCharge | 57.4 | 0x180e5c2c0 | 0x181192400 | game.rs:54679 |
| same | TapTowerAbilityBehavior::IsBanned | 57.4 | 0x180e5dcb0 | 0x181193ff0 | game.rs:39666 |
| same | UCAV::Process | 57.4 | 0x180e7c9a0 | 0x1811a29c0 | game.rs:38111 |
| same | ActivateAbilityAfterInterval::Process | 57.4 | 0x180ce2b60 | 0x1810076f0 | game.rs:40492 |
| same | Attack::CheckFromOffset | 57.4 | 0x180dac780 | 0x1810d58e0 | game.rs:9147 |
| same | Attack::CompareBracketFirst | 57.4 | 0x180dacb90 | 0x1810d5cf0 | game.rs:66841 |
| same | Attack::CompareBracketFirst | 58.0 | 0x1810cede0 | 0x1810d5cf0 | game.rs:59411 |
| same | Attack::CompareBracketLast | 57.4 | 0x180dacbe0 | 0x1810d5d40 | game.rs:28889 |
| same | Attack::GetVisibleTarget | 58.0 | 0x1810d0b30 | 0x1810d7a40 | game.rs:73695 |
| same | Attack::HasValidTarget | 57.4 | 0x180daeee0 | 0x1810d80f0 | game.rs:36446 |
| same | Attack::InitTargetPathSegments | 57.4 | 0x180daeef0 | 0x1810d8100 | game.rs:55368 |
| same | Attack::OnDestroy | 57.4 | 0x180daf600 | 0x1810d8810 | game.rs:55373 |
| same | AutoTargetTrack::ConvertToTargetWithRandomOffset | 57.4 | 0x180db1290 | 0x1810da460 | game.rs:52734 |
| same | AutoTargetTrack::FilterBloon | 57.4 | 0x180db1410 | 0x1810da5e0 | game.rs:52783 |
| same | AutoTargetTrack::FindFutureIntersectingSegmentOfFirstBloon | 57.4 | 0x180db1470 | 0x1810da640 | game.rs:52787 |
| same | AutoTargetTrack::FindSegmentWithFirstBloon | 57.4 | 0x180db17d0 | 0x1810da9a0 | game.rs:52784 |
| same | AutoTargetTrack::OnRoundSet | 57.4 | 0x180db23b0 | 0x1810db570 | game.rs:25612 |
| same | BrewTargetting::FilterTower | 57.4 | 0x180db25c0 | 0x1810ecff0 | game.rs:52109 |
| same | BrewTargetting::GetTarget | 57.4 | 0x180db27f0 | 0x1810ed220 | game.rs:52108 |
| same | CenterElipsePattern::Attatched | 57.4 | 0x180db2ad0 | 0x1810ed500 | game.rs:43561 |
| same | CenterElipsePattern::GetPathLength | 57.4 | 0x180db2b60 | 0x1810ed590 | game.rs:35355 |
| same | CirclePattern::GetPathLength | 57.4 | 0x180db4880 | 0x1810ef470 | game.rs:35354 |
| same | CirclePattern::GetPathPosition | 57.4 | 0x180db48b0 | 0x1810ef4a0 | game.rs:5585 |
| same | FighterPilotPattern::GetTarget | 57.4 | 0x180db7180 | 0x1810f1e50 | game.rs:60406 |
| same | FighterPilotPattern::SearchForTarget | 57.4 | 0x180db73f0 | 0x1810f20c0 | game.rs:27388 |
| same | FigureEightPattern::GetPathLength | 57.4 | 0x180db7950 | 0x1810f2620 | game.rs:35355 |
| same | FollowTouchSetting::OnSwitchedTo | 57.4 | 0x180db8bb0 | 0x1810f3910 | game.rs:72825 |
| same | GyrfalconPattern::IsValidForHovering | 57.4 | 0x180dc5f40 | 0x1810f70e0 | game.rs:32096 |
| same | GyrfalconPattern::Process | 57.4 | 0x180dc69a0 | 0x1810f7b40 | game.rs:30801 |
| same | GyrfalconPattern::SnatchBloon | 57.4 | 0x180dc7620 | 0x1810f87c0 | game.rs:31306 |
| same | PursuitSettingCustom::GetTargets | 57.4 | 0x180dd0b40 | 0x181105700 | game.rs:28581 |
| same | RandomPosition::CalculatePossibleOffsets | 57.4 | 0x180dd23b0 | 0x181107380 | game.rs:2031 |
| same | RandomPosition::Initialise | 57.4 | 0x180dd2fa0 | 0x181107f60 | game.rs:2015 |
| same | RandomPositionBasic::GetTargets | 57.4 | 0x180dd2220 | 0x1811071f0 | game.rs:60648 |
| same | RandomTarget::GetTarget | 57.4 | 0x180dd3fb0 | 0x181108fb0 | game.rs:61626 |
| same | RotateToTarget::ApplyRotation | 58.1 | 0x181111150 | 0x18110ce60 | rec_replay.rs:1352 |
| same | RotateToTarget::Process | 57.4 | 0x180dd80d0 | 0x18110d630 | game.rs:59167 |
| same | RotateToTargetAirUnit::ApplyRotation | 57.4 | 0x180dd6e00 | 0x18110bdf0 | game.rs:30066 |
| same | RotateToTargetAttackOffset::GetOrigin | 57.4 | 0x180ddaf70 | 0x18110c640 | game.rs:4930 |
| same | RotateToTargetAttackOffset::Process | 58.1 | 0x181110d20 | 0x18110ca30 | game.rs:54778 |
| same | RotateToTargetAttackOffset::RotateToStartingPoint | 57.4 | 0x180ddb3f0 | 0x18110ca90 | game.rs:62762 |
| same | RotateToTargetAttackOffset::SetRotation | 57.4 | 0x180ddb500 | 0x18110cba0 | game.rs:61019 |
| same | SmartTargetTrack::FilterBloon | 57.4 | 0x180ddcc50 | 0x18110f130 | game.rs:52731 |
| same | SmartTargetTrack::FindSegAlongPath | 57.4 | 0x180ddccb0 | 0x18110f190 | game.rs:52732 |
| same | TargetClose::GetTargets | 57.4 | 0x180ddf3c0 | 0x1811117c0 | game.rs:68874 |
| same | TargetEliteTargetting::.ctor | 57.4 | 0x180de1c50 | 0x181114080 | game.rs:59882 |
| same | TargetEliteTargetting::Sort | 57.4 | 0x180de19d0 | 0x181113df0 | game.rs:59881 |
| same | TargetFriendly::MutatedOrder | 57.4 | 0x180de3ed0 | 0x1811162c0 | game.rs:79341 |
| same | TargetGrapplable::FilterBloon | 57.4 | 0x180de4010 | 0x181116400 | game.rs:53188 |
| same | TargetGrapplable::GetHooksRequired | 57.4 | 0x180de40f0 | 0x1811164e0 | game.rs:53191 |
| same | TargetGrapplable::GetTargets | 57.4 | 0x180de4610 | 0x181116960 | game.rs:53186 |
| same | TargetInFrontOfAirUnit::GetTarget | 57.4 | 0x180de4fa0 | 0x1811172d0 | game.rs:34888 |
| same | TargetLeftHand::.ctor | 57.4 | 0x180de7b70 | 0x181119e90 | game.rs:27104 |
| same | TargetSelectedPointOrDefault::<GetDefaultTarget>b__27_0 | 57.4 | 0x180deb930 | 0x18112e200 | game.rs:54111 |
| same | TargetSelectedPointOrDefault::OnTsmThemeAction | 57.4 | 0x180dea780 | 0x18112d090 | game.rs:36685 |
| same | TargetSupplierSharedRange::GetTargets | 57.4 | 0x180deff90 | 0x181130850 | game.rs:59860 |
| same | TargetTrack::GeneratePoints | 57.4 | 0x180e07b10 | 0x181132470 | game.rs:52247 |
| same | TargetTrack::Initialise | 57.4 | 0x180e07c50 | 0x1811325b0 | game.rs:25611 |
| same | TargetTrackOrDefault::GeneratePoints | 57.4 | 0x180e07640 | 0x181131fa0 | game.rs:60341 |
| same | TargetTrackOrDefault::Initialise | 57.4 | 0x180e07990 | 0x1811322f0 | game.rs:25720 |
| same | TrackTargetSupplier::Process | 57.4 | 0x180e09e90 | 0x1811347d0 | game.rs:25614 |
| same | TrackTargetSupplier::ThrowCacheUpdated | 57.4 | 0x180e09ec0 | 0x181134800 | map_logic.rs:1562 |
| same | TrackTargetSupplier::UpdatedModel | 57.4 | 0x180e09ed0 | 0x181134810 | game.rs:52380 |
| same | BananaCentralBuff::TestTower | 57.4 | 0x180ceaa80 | 0x18100f6e0 | game.rs:46837 |
| same | Bank::Collect | 57.4 | 0x180ced5a0 | 0x1810206a0 | game.rs:42530 |
| same | Bank::DepositCash | 57.4 | 0x180ceda40 | 0x181020b40 | game.rs:42554 |
| same | Bank::OnDestroy | 57.4 | 0x180ceddb0 | 0x181020eb0 | game.rs:44606 |
| same | Bank::PayInterest | 57.4 | 0x180cede50 | 0x181020f50 | game.rs:86659 |
| same | Bank::set_Cash | 57.4 | 0x180cee130 | 0x181021230 | game.rs:62575 |
| same | BankDeposits::GetDepositAmount | 57.4 | 0x180cfa2e0 | 0x1810200d0 | game.rs:42534 |
| same | BeastHandlerLeash::ApplyCustomInputData | 57.4 | 0x180cfa7d0 | 0x181021280 | game.rs:36678 |
| same | BeastHandlerLeash::GetMatchingBeast | 57.4 | 0x180cfbd30 | 0x1810227b0 | game.rs:36730 |
| same | BeastHandlerLeash::IsBeastLostThroughContribution | 57.4 | 0x180cfd7d0 | 0x181024210 | game.rs:36751 |
| same | BeastHandlerLeash::IsPartOfContributionChain | 57.4 | 0x180cfd930 | 0x181024370 | game.rs:36756 |
| same | BeastHandlerLeash::IsTowerValidForMerge | 57.4 | 0x180cfdc70 | 0x1810246a0 | game.rs:36770 |
| same | BeastHandlerLeash::OnTowerDestroyed | 57.4 | 0x180cfee90 | 0x181025890 | game.rs:36902 |
| same | BeastHandlerLeash::ProcessLeashedTower | 57.4 | 0x180cffd80 | 0x181026760 | game.rs:36925 |
| same | BeastHandlerLeash::RotateToLeashedTower | 57.4 | 0x180d00ae0 | 0x1810274a0 | game.rs:36681 |
| same | BeastHandlerLeash::UpdateContributionBuffForPet | 57.4 | 0x180d01970 | 0x181028320 | game.rs:36925 |
| same | BeastHandlerLeash::UpdatePowerMutator | 57.4 | 0x180d01af0 | 0x1810284a0 | game.rs:36927 |
| same | BeastHandlerLeash::UpdatedModel | 57.4 | 0x180d02300 | 0x181028cb0 | game.rs:37262 |
| same | Bloonscrapper::AddScrap | 58.0 | 0x181024b60 | 0x18102b4e0 | game.rs:76537 |
| same | Bloonscrapper::AddToScrapper | 58.0 | 0x181024cc0 | 0x18102b640 | game.rs:74815 |
| same | Bloonscrapper::ApplyWindToMoab | 58.0 | 0x181024eb0 | 0x18102b830 | game.rs:76281 |
| same | Bloonscrapper::HasRoom | 58.0 | 0x181025650 | 0x18102bfd0 | game.rs:74767 |
| same | Bloonscrapper::OnRoundComplete | 58.1 | 0x18102feb0 | 0x18102c6c0 | data.rs:6167 |
| same | Bloonscrapper::SetMainAttackPaused | 58.0 | 0x1810264d0 | 0x18102cea0 | game.rs:76561 |
| same | Bloonscrapper::UpdateProjectile | 58.0 | 0x181026830 | 0x18102d200 | game.rs:76095 |
| same | Bloonscrapper::get_SuctionCentre | 58.0 | 0x181026d60 | 0x18102d730 | game.rs:75453 |
| same | BloonscrapperDisplayBehavior::get_SuctionCentre | 58.0 | 0x181024890 | 0x18102b210 | game.rs:75454 |
| same | BuffIconPerTowerInRange::Filter | 57.4 | 0x180d04d70 | 0x18102e850 | data.rs:2506 |
| same | BuffIconPerTowerInRange::GetTowerRange | 57.4 | 0x180d04ef0 | 0x18102e9d0 | data.rs:2504 |
| same | CentralMarketBuff::TestTower | 57.4 | 0x180d07140 | 0x181032330 | game.rs:46839 |
| same | ChurchillBaseRotation::Process | 57.4 | 0x180d07d20 | 0x181032f00 | game.rs:54772 |
| same | ComancheDefence::GetMeDaChoppas | 57.4 | 0x180d0b3c0 | 0x181038660 | game.rs:72688 |
| same | ComancheDefence::GetPositionOnEdgeOfMapClosestToo | 57.4 | 0x180d0b600 | 0x1810388a0 | game.rs:72690 |
| same | ComancheDefence::HasRetreated | 57.4 | 0x180d0b850 | 0x181038af0 | game.rs:72788 |
| same | ComancheDefence::Process | 57.4 | 0x180d0bdf0 | 0x181039080 | game.rs:72686 |
| same | ComancheDefence::Retreat | 57.4 | 0x180d0c6a0 | 0x181039930 | game.rs:12491 |
| same | DamageBasedAttackSpeed::OnBloonDamaged | 57.4 | 0x180d19ee0 | 0x181045600 | game.rs:32543 |
| same | DamageBasedAttackSpeed::Process | 57.4 | 0x180d1a0a0 | 0x1810457c0 | game.rs:32544 |
| same | DamageBasedAttackSpeed::UpdateRate | 57.4 | 0x180d1a160 | 0x181045880 | game.rs:32546 |
| same | DroneIdle::IdleMove | 57.4 | 0x180d1d670 | 0x181049230 | game.rs:36487 |
| same | DroneIdle::Process | 57.4 | 0x180d1dfd0 | 0x181049b90 | game.rs:7265 |
| same | DroneSupport::Process | 57.4 | 0x180d1f650 | 0x18104b1f0 | game.rs:27169 |
| same | DroneSupport::SpawnDrones | 57.4 | 0x180d1f750 | 0x18104b2f0 | game.rs:36152 |
| same | DroneSupport::UpdateDroneTargetTypes | 57.4 | 0x180d20770 | 0x18104c300 | game.rs:28983 |
| same | FighterMovement::Process | 57.4 | 0x180d23c90 | 0x1810521e0 | game.rs:27573 |
| same | FreezeNearbyWater::FilterTower | 57.4 | 0x180d24fd0 | 0x1810534e0 | game.rs:21872 |
| same | HeliMovement::HeliEnter | 57.4 | 0x180d2b600 | 0x181056e80 | game.rs:30169 |
| same | HeliMovement::SetCustomMovement | 57.4 | 0x180d2cfd0 | 0x1810587d0 | game.rs:7255 |
| same | HoverMovement::GetSaveMetaData | 58.0 | 0x181055730 | 0x18105c5e0 | game.rs:75032 |
| same | LightningRodManager::Process | 57.4 | 0x180d334c0 | 0x181061d20 | game.rs:84291 |
| same | MagusPerfectusGraveyardStateManager::ConsumeMana | 57.4 | 0x180d35df0 | 0x181064930 | game.rs:64819 |
| same | MagusPerfectusGraveyardStateManager::Process | 57.4 | 0x180d37340 | 0x181065e50 | game.rs:56322 |
| same | MagusPerfectusGraveyardStateManager::SwitchGraveyardManaState | 57.4 | 0x180d37960 | 0x181066470 | game.rs:42961 |
| same | MagusPerfectusGraveyardStateManager::UpdateGraveyardFillThreshold | 57.4 | 0x180d37d30 | 0x181066830 | game.rs:43012 |
| same | MoabShoveZone::Process | 57.4 | 0x180d3bb00 | 0x18106bc00 | game.rs:27949 |
| same | MonkeyCity::OnRoundPassed | 57.4 | 0x180d3dc70 | 0x18106dd00 | game.rs:26360 |
| same | MonkeySubParagonSupport::CanShowInactiveBuffIcon | 57.4 | 0x180d3ddc0 | 0x18106de50 | game.rs:45145 |
| same | MonkeyTemple::CanFire | 57.4 | 0x180d3f010 | 0x18106f0b0 | rec_replay.rs:1076 |
| same | MonkeyTemple::OnInstaPlacement | 57.4 | 0x180d3fb40 | 0x181070480 | game.rs:44232 |
| same | MonkeyTemple::OnTowerCreated | 57.4 | 0x180d405c0 | 0x181070f00 | game.rs:44232 |
| same | MonkeyTemple::SortMutators | 57.4 | 0x180d43130 | 0x181073b30 | game.rs:44276 |
| same | OrbitingTower::Process | 57.4 | 0x180d4f790 | 0x18107f430 | game.rs:37659 |
| same | OverrideCamoDetection::FirstUpdate | 57.4 | 0x180d4fbd0 | 0x18107f870 | game.rs:45787 |
| same | OverrideCamoDetection::Initialise | 57.4 | 0x180d4fcf0 | 0x18107f990 | game.rs:45787 |
| same | ParagonTower::GetTowerInvestment | 57.4 | 0x180d519f0 | 0x1810820b0 | game.rs:43340 |
| same | ParagonTower::Process | 57.4 | 0x180d52a90 | 0x1810833a0 | game.rs:56103 |
| same | PathMovement::.ctor | 57.4 | 0x180d59f80 | 0x1810a6b40 | game.rs:84300 |
| same | PathMovement::Copy | 57.4 | 0x180d58200 | 0x1810a4de0 | game.rs:43910 |
| same | PathMovement::TakeOffAnimation | 57.4 | 0x180d59c80 | 0x1810a6840 | game.rs:35160 |
| same | PreEmptiveStrikeLauncher::Launch | 57.4 | 0x180d5e190 | 0x1810aad50 | game.rs:53969 |
| same | PreEmptiveStrikeLauncher::OnBloonEnterTrack | 57.4 | 0x180d5e670 | 0x1810ab230 | game.rs:53951 |
| same | RosaliaMovement::GetHeight | 57.4 | 0x180d82980 | 0x1810b4620 | game.rs:29548 |
| same | RosaliaMovement::Process | 57.4 | 0x180d84b70 | 0x1810b68e0 | game.rs:29730 |
| same | RosaliaMovement::TogglePursuit | 57.4 | 0x180d85760 | 0x1810b74d0 | game.rs:29554 |
| same | RotateToDefaultPositionTower::OnUpgraded | 57.4 | 0x180d86c70 | 0x1810b88d0 | game.rs:43578 |
| same | RoundBasedAttackSpeed::OnRoundComplete | 57.4 | 0x180d87120 | 0x1810b8d80 | game.rs:47090 |
| same | SkimBloons::OnBloonCreate | 57.4 | 0x180d8c320 | 0x1810c0e60 | game.rs:40088 |
| same | SpikeParagonDamageZone::AddObjectAtPosition | 57.4 | 0x180d8dd10 | 0x1810c2890 | game.rs:25512 |
| same | SpikeParagonDamageZone::Initialise | 57.4 | 0x180d8ebe0 | 0x1810c3740 | game.rs:43590 |
| same | SpiritOfTheForest::AddObjectAtPosition | 57.4 | 0x180d92f10 | 0x1810c4c20 | game.rs:25335 |
| same | SpiritOfTheForest::GetRangeClose | 57.4 | 0x180d93c60 | 0x1810c5950 | game.rs:51346 |
| same | SpiritOfTheForest::GetRangeFar | 57.4 | 0x180cb58b0 | 0x180fdb7b0 | game.rs:51346 |
| same | SpiritOfTheForest::GetRangeMiddle | 57.4 | 0x180d93c90 | 0x1810c5980 | game.rs:51346 |
| same | SpiritOfTheForest::Initialise | 57.4 | 0x180d93d40 | 0x1810c5a30 | game.rs:25270 |
| same | SpiritOfTheForest::Process | 57.4 | 0x180d94c20 | 0x1810c6910 | game.rs:25331 |
| same | SpiritTowerMovement::GetRandomPositionInRangeOfParent | 57.4 | 0x180d96180 | 0x1810c7e10 | game.rs:29135 |
| same | SpiritTowerMovement::GetTarget | 57.4 | 0x180d964c0 | 0x1810c8150 | game.rs:29157 |
| same | SpiritTowerMovement::IsBloonValid | 57.4 | 0x180d96e00 | 0x1810c8ab0 | game.rs:29158 |
| same | SpiritTowerMovement::Process | 57.4 | 0x180d96ef0 | 0x1810c8ba0 | game.rs:29230 |
| same | SpiritTowerMovement::StartRetreat | 57.4 | 0x180d97240 | 0x1810c8ef0 | game.rs:29331 |
| same | SpiritTowerMovement::UpdateTargetingState | 57.4 | 0x180d97cb0 | 0x1810c9950 | game.rs:29231 |
| same | StatePoppedBasedPierce::IsCheckPassed | 57.4 | 0x180d98ea0 | 0x1810cab40 | game.rs:16687 |
| same | StatePoppedBasedPierce::OnBloonDamaged | 57.4 | 0x180d990e0 | 0x1810cad80 | game.rs:16679 |
| same | StatePoppedBasedPierce::Process | 57.4 | 0x180d99210 | 0x1810caeb0 | game.rs:32590 |
| same | Submerge::OnChangeTargetPriority | 57.4 | 0x180d9a610 | 0x1810cc2a0 | game.rs:38651 |
| same | Submerge::UpdateSupports | 57.4 | 0x180d9b910 | 0x1810cd5a0 | game.rs:38235 |
| same | Support::IsInZone | 57.4 | 0x180d9e020 | 0x1810cff40 | game.rs:44787 |
| same | Syphon::OnBloonCreate | 57.4 | 0x180d9f650 | 0x1810d1530 | game.rs:40037 |
| same | TakeOffPath::GetPathPosition | 57.4 | 0x180d5f100 | 0x1810b8ed0 | game.rs:35149 |
| same | ToggleFocusStance::IsValidWeapon | 58.0 | 0x1810d7a90 | 0x1810de9a0 | game.rs:61038 |
| same | ToggleFocusStance::OnTsmThemeAction | 57.4 | 0x180da3320 | 0x1810dec80 | game.rs:34521 |
| same | TowerCreateParagonTower::GetParagonTowerModelTier | 57.4 | 0x180da3cf0 | 0x1810df650 | game.rs:56342 |
| same | TradeEmpireBuff::Process | 57.4 | 0x180da8e70 | 0x1810e5690 | game.rs:46035 |
| same | TransformTowerXp::TransformXp | 57.4 | 0x180dbd130 | 0x1810e8810 | game.rs:86611 |
| same | EmissionArcRotationOffTowerDirection::OnEmit | 57.4 | 0x180c38100 | 0x180f27ce0 | game.rs:82030 |
| same | EmissionSupplyRandomTarget::OnEmit | 57.4 | 0x180c3ce60 | 0x180f2cf20 | game.rs:35008 |
| same | EmissionAtClosestPathSegment::Emit | 57.4 | 0x180c382c0 | 0x180f27ea0 | game.rs:33295 |
| same | EmissionOverTime::Emit | 57.4 | 0x180c3a5b0 | 0x180f2a680 | game.rs:6765 |
| same | EmissionOverTime::Process | 57.4 | 0x180c3a920 | 0x180f2a9f0 | game.rs:6765 |
| same | EmissionWithOffsets::Emit | 58.0 | 0x180f3d350 | 0x180f2d230 | game.rs:63829 |
| same | RandomArcEmission::Emit | 57.4 | 0x180c49d20 | 0x180f3b6d0 | game.rs:81918 |
| same | RandomEmission::Emit | 57.4 | 0x180c4a7a0 | 0x180f3c150 | game.rs:81160 |
| same | FilterConeAngle::FilterBloon | 58.0 | 0x180f3f780 | 0x180f2f660 | game.rs:4905 |
| same | FilterMarkedToPop::FilterBloon | 57.4 | 0x180c1fe30 | 0x180f30570 | game.rs:69063 |
| same | FilterMutatedTarget::FilterBloon | 57.4 | 0x180c20240 | 0x180f30980 | game.rs:3241 |
| same | FilterOfftrack::FilterBloon | 58.0 | 0x180f40cc0 | 0x180f30ba0 | game.rs:14175 |
| same | FilterOutOffscreen::FilterBloon | 57.4 | 0x180c3f5c0 | 0x180f30f60 | game.rs:60202 |
| same | FilterTargetAngle::FilterBloon | 57.4 | 0x180c402b0 | 0x180f31c50 | game.rs:73507 |
| same | FilterWithChance::FilterBloon | 57.4 | 0x180c408a0 | 0x180f32240 | game.rs:14216 |
| same | FilterWithTags::FilterBloon | 58.0 | 0x180f42900 | 0x180f32800 | game.rs:4849 |
| same | CheckTempleUnderLevel::Evaluate | 57.4 | 0x180c1ce10 | 0x180e15130 | game.rs:44178 |
| same | TowerMutator::EvaluateConditional | 57.4 | 0x180c2f1a0 | 0x180e27240 | game.rs:44174 |
| same | Wander::FindTargetPosition | 57.4 | 0x180c33730 | 0x180e2b710 | geraldo.rs:125 |
| same | Wander::Process | 57.4 | 0x180c34210 | 0x180e2c1f0 | geraldo.rs:86 |
| same | Wander::get_Rng | 57.4 | 0x180c34d90 | 0x180e2cd70 | geraldo.rs:69 |
| same | Accelerate::Process | 57.4 | 0x180c80890 | 0x180fa5900 | game.rs:13112 |
| same | AcidPool::Process | 57.4 | 0x180c80c40 | 0x180fa5cb0 | game.rs:17584 |
| same | AddAcidicMixtureToProjectile::Exhausted | 57.4 | 0x180c80ef0 | 0x180fa5f60 | game.rs:79525 |
| same | AddBehaviorToBloon::Collide | 57.4 | 0x180c81390 | 0x180fa6400 | game.rs:78073 |
| same | AddBehaviorToSingleBloon::Collide | 57.4 | 0x180c81f70 | 0x180fa6fe0 | game.rs:16251 |
| same | AddCorvusMana::Collide | 57.4 | 0x180c83d60 | 0x180fa8dd0 | game.rs:16044 |
| same | AddCorvusMana::OnEmit | 57.4 | 0x180c83ee0 | 0x180fa8f50 | game.rs:81520 |
| same | AddToScrapper::Collide | 58.0 | 0x180fa2c10 | 0x180fa9490 | game.rs:16876 |
| same | AddToScrapper::FilterCollision | 58.0 | 0x180fa3100 | 0x180fa9980 | game.rs:14186 |
| same | AdoraTrackTarget::Collide | 57.4 | 0x180c84860 | 0x180faa650 | game.rs:17169 |
| same | AdoraTrackTarget::Process | 57.4 | 0x180c84eb0 | 0x180faaca0 | game.rs:23621 |
| same | AdoraTrackTarget::Process | 58.0 | 0x180fa4420 | 0x180faaca0 | game.rs:23756 |
| same | AgeRandom::Initialise | 57.4 | 0x180c85cd0 | 0x180fabac0 | game.rs:82153 |
| same | ArriveAtTarget::Process | 57.4 | 0x180c870f0 | 0x180face00 | game.rs:13131 |
| same | ArriveAtTarget::SetTarget | 58.0 | 0x180fa6f60 | 0x180fad7e0 | paragon_abilities.rs:805 |
| same | BloonSlap::Collide | 57.4 | 0x180c882b0 | 0x180fae230 | game.rs:16605 |
| same | BrickellFreezeOtherMines::Process | 57.4 | 0x180c88e60 | 0x180faedd0 | game.rs:13639 |
| same | Cash::Exhausted | 57.4 | 0x180c98ee0 | 0x180fbec90 | game.rs:13616 |
| same | Cash::RollAmount | 57.4 | 0x180c999b0 | 0x180fbf760 | game.rs:82120 |
| same | Chilled::BloonFilter | 57.4 | 0x180c99ba0 | 0x180fbf950 | game.rs:77390 |
| same | Chilled::BloonFilter | 58.0 | 0x180fb90d0 | 0x180fbf950 | game.rs:77483 |
| same | Chilled::Collide | 57.4 | 0x180c99c50 | 0x180fbfa00 | game.rs:77369 |
| same | Chilled::EmitIceShrapnel | 58.0 | 0x180fb96a0 | 0x180fbff20 | game.rs:77488 |
| same | Chilled::IsBossOrImmune | 58.0 | 0x180fbabe0 | 0x180fc1460 | game.rs:77644 |
| same | ClearHitBloonsWhenNoLongerColliding::Process | 57.4 | 0x180c9bff0 | 0x180fc1d90 | game.rs:40389 |
| same | CollideOnlyWithTarget::FilterCollision | 57.4 | 0x180c9cbd0 | 0x180fc2bd0 | game.rs:14096 |
| same | CollideOnlyWithTarget::SetTarget | 57.4 | 0x180c9ce60 | 0x180fc2e60 | game.rs:64619 |
| same | CollideReducePierceForBloonState::Collide | 57.4 | 0x180c9cf60 | 0x180fc2f60 | data.rs:3680 |
| same | CreateEffectFromCollisionToCollision::Collide | 57.4 | 0x180c9ea30 | 0x180fc4a30 | game.rs:17206 |
| same | CreateGreatWhiteEffect::CanPullBloon | 57.4 | 0x180ca0890 | 0x180fc6890 | game.rs:53380 |
| same | CreateGreatWhiteEffect::Process | 57.4 | 0x180ca1880 | 0x180fc7870 | game.rs:80041 |
| same | CreateGreatWhiteEffect::UpdateParent | 57.4 | 0x180ca18c0 | 0x180fc78b0 | game.rs:53333 |
| same | CreateProjectileOnInterval::OnEmit | 57.4 | 0x180ca5400 | 0x180fcb370 | game.rs:81085 |
| same | CreateProjectilesInArea::Process | 57.4 | 0x180ca8fa0 | 0x180fceed0 | game.rs:80810 |
| same | CreateProjectilesOnTrackOnExhaustFraction::Initialise | 57.4 | 0x180caa3e0 | 0x180fd0300 | game.rs:65898 |
| same | DamageModifierForBloonState::IsCheckPassed | 57.4 | 0x180cb3000 | 0x180fd8f20 | game.rs:14718 |
| same | DamageModifierUnstableConcoction::GetDamageAdditive | 57.4 | 0x180cb5870 | 0x180fdb770 | game.rs:14918 |
| same | DamagePercentOfMax::OnBloonSpawned | 57.4 | 0x180cb5d40 | 0x180fdbc40 | game.rs:82705 |
| same | DelayBloonChildrenSpawning::Collide | 57.4 | 0x180cb75e0 | 0x180fdd4b0 | bosses.rs:1823 |
| same | DestroyProjectileIfTowerDestroyed::Process | 57.4 | 0x180cb8430 | 0x180fde300 | game.rs:13268 |
| same | DetonateEffect::Collide | 57.4 | 0x180cb8d70 | 0x180fdec30 | game.rs:16066 |
| same | EatBloon::PlayEffect | 57.4 | 0x180cba040 | 0x180fdff40 | game.rs:14531 |
| same | EmitOnDamageWithState::FilterBloonStates | 57.4 | 0x180cba680 | 0x180fe0560 | game.rs:15892 |
| same | EmitOnDamageWithState::OnBloonDegrade | 57.4 | 0x180cbafd0 | 0x180fe0eb0 | game.rs:32901 |
| same | EmitOnDamageWithState::OnBloonDestroy | 57.4 | 0x180cbb010 | 0x180fe0ef0 | game.rs:32902 |
| same | FallToGround::Process | 57.4 | 0x180cbcd50 | 0x180fe2c20 | game.rs:13289 |
| same | FallToGround::SetStartPosition | 57.4 | 0x180cbce30 | 0x180fe2d00 | game.rs:82197 |
| same | Galvanized::Collide | 57.4 | 0x180cbf710 | 0x180fe55d0 | game.rs:32679 |
| same | Instant::Process | 57.4 | 0x180cc1b30 | 0x180fe79d0 | game.rs:84983 |
| same | Instant::SetTarget | 57.4 | 0x180cc21c0 | 0x180fe8060 | game.rs:71657 |
| same | KineticChargeProjectile::Collide | 57.4 | 0x180cc41e0 | 0x180fea050 | game.rs:80561 |
| same | KineticChargeProjectile::GetBloonTarget | 57.4 | 0x180cc4800 | 0x180fea660 | game.rs:80429 |
| same | KineticChargeProjectile::IsBloonValid | 57.4 | 0x180cc5370 | 0x180feb1d0 | game.rs:80431 |
| same | KineticChargeProjectile::Process | 57.4 | 0x180cc5b00 | 0x180feb960 | game.rs:80562 |
| same | KineticChargeProjectile::SetStartPosition | 57.4 | 0x180cc60a0 | 0x180febf00 | game.rs:82240 |
| same | KineticChargeProjectile::StartFlyingTowardsTarget | 57.4 | 0x180cc6270 | 0x180fec0d0 | game.rs:80693 |
| same | LatchToBloon::OnDestroy | 57.4 | 0x180cc7110 | 0x180fecf60 | game.rs:53580 |
| same | LatchToBloon::Process | 57.4 | 0x180cc7200 | 0x180fed050 | game.rs:36962 |
| same | LatchToBloon::SetBeastHandlerIntoCooldown | 57.4 | 0x180cc75b0 | 0x180fed400 | game.rs:53581 |
| same | LatchToBloon::SetTarget | 57.4 | 0x180cc7670 | 0x180fed4c0 | game.rs:53419 |
| same | LightningRod::GetRadius | 57.4 | 0x180cca1f0 | 0x180feeb00 | game.rs:32949 |
| same | LightningRodEmit::Collide | 57.4 | 0x180cc9580 | 0x180fede90 | game.rs:32873 |
| same | Lives::Pickup | 57.4 | 0x180ccbf70 | 0x180ff1d60 | coop_cash.rs:245 |
| same | Lives::get_Amount | 57.4 | 0x180ccc140 | 0x180ff1f30 | coop_cash.rs:245 |
| same | MorphBloon::Collide | 57.4 | 0x180ccec80 | 0x180ff4a00 | game.rs:15725 |
| same | Pickup::.ctor | 57.4 | 0x180ccfa90 | 0x180ff5960 | game.rs:42645 |
| same | ProjectileCreateShieldOnPop::OnBloonDegrade | 57.4 | 0x180cd1c80 | 0x180ff7b20 | game.rs:16011 |
| same | PsiEffect::Collide | 57.4 | 0x180cd3850 | 0x180ff96f0 | game.rs:74497 |
| same | PsiPsionicScream::Collide | 57.4 | 0x180cd3b60 | 0x180ff9a00 | game.rs:74644 |
| same | RandomRangeTravelStrait::Initialise | 57.4 | 0x180cd46c0 | 0x180ffa560 | game.rs:82145 |
| same | RefreshPierce::Initialise | 57.4 | 0x180cd53f0 | 0x180ffb280 | map_logic.rs:2266 |
| same | RefreshPierce::Process | 57.4 | 0x180cd54b0 | 0x180ffb340 | game.rs:13316 |
| same | RemoveBloonModifiers::Collide | 57.4 | 0x180cd5820 | 0x180ffb6a0 | game.rs:15580 |
| same | Rotate::Process | 57.4 | 0x180cd88a0 | 0x180ffe700 | game.rs:81076 |
| same | ScaleDamageWithTime::GetDamageMultiplier | 57.4 | 0x180cd98c0 | 0x180fff710 | game.rs:14859 |
| same | ScaleProjectileOverTime::Process | 57.4 | 0x180cdaa20 | 0x181000870 | game.rs:13422 |
| same | ScrapProjectile::Collide | 58.0 | 0x180ffaac0 | 0x181001340 | game.rs:16847 |
| same | ScrapProjectile::OnEmit | 58.0 | 0x180ffac60 | 0x1810014e0 | game.rs:81873 |
| same | ShowTextOnHit::Collide | 57.4 | 0x180cdb530 | 0x181001d20 | game.rs:14653 |
| same | SilasTrackTarget::UpdateRotation | 57.4 | 0x180cdcd40 | 0x1810036d0 | game.rs:23633 |
| same | SilasTrackTarget::UpdateVelocity | 57.4 | 0x180cdd060 | 0x1810039f0 | game.rs:23633 |
| same | SlowForBloon::Collide | 57.4 | 0x180cdd420 | 0x181003db0 | game.rs:77999 |
| same | SyncProjectileMovementToTower::Process | 57.4 | 0x180ce0f90 | 0x181014b20 | game.rs:85515 |
| same | TrackTarget::Process | 57.4 | 0x180cf4780 | 0x18101a570 | game.rs:64091 |
| same | TrackTargetAfterDelay::FilterCollision | 57.4 | 0x180cefa30 | 0x1810158f0 | game.rs:14118 |
| same | TrackTargetAfterDelay::GetNewTarget | 57.4 | 0x180cefc60 | 0x181015b20 | game.rs:24345 |
| same | TrackTargetAfterDelay::Initialise | 57.4 | 0x180cf0040 | 0x181015f00 | game.rs:23790 |
| same | TrackTargetAfterDelay::Process | 57.4 | 0x180cf02c0 | 0x181016180 | game.rs:13988 |
| same | TranceBloon::Collide | 57.4 | 0x180cf4b30 | 0x18101a920 | game.rs:78257 |
| same | TranceBloon::Process | 57.4 | 0x180cf5420 | 0x18101b220 | game.rs:13439 |
| same | TravelAlongPath::Process | 57.4 | 0x180cf57c0 | 0x18101b5c0 | game.rs:13450 |
| same | WallOfTrees::Collide | 57.4 | 0x180cf7240 | 0x18101d040 | game.rs:14540 |
| same | Windlash::Collide | 57.4 | 0x180cf8360 | 0x18101e160 | game.rs:33234 |
| same | Projectile::IsCollisionValid | 57.4 | 0x180c8d840 | 0x180fb2dc0 | game.rs:14137 |
| same | Target::set_bloon | 57.4 | 0x180c09480 | 0x180d06c90 | game.rs:67567 |
| same | Tower::AddMutator | 57.4 | 0x180c0a530 | 0x180d084c0 | game.rs:44790 |
| same | Tower::AddPoppedCash | 57.4 | 0x180c0ac90 | 0x180d08c40 | game.rs:42459 |
| same | Tower::GetTotalRateModifier | 57.4 | 0x180c0ef90 | 0x180d0ccb0 | game.rs:13319 |
| same | Tower::OnBloonDamaged | 58.0 | 0x180d23e70 | 0x180d0ff10 | game.rs:47632 |
| same | Tower::PositionTower | 57.4 | 0x180c15230 | 0x180d12e80 | map_logic.rs:1572 |
| same | Tower::RotateAroundPivot | 57.4 | 0x180c159d0 | 0x180d135f0 | map_logic.rs:1338 |
| same | Tower::UpdateTargetType | 57.4 | 0x180c19880 | 0x180d17460 | game.rs:27178 |
| same | Tower::get_SaleValue | 57.4 | 0x180c1b520 | 0x180d19150 | game.rs:44467 |
| same | Tower::set_AreaPlacedOn | 57.4 | 0x180c1b740 | 0x180d19370 | map_logic.rs:831 |
| same | FilterTowerByPlaceableArea::FilterTower | 57.4 | 0x180c212f0 | 0x180e19320 | game.rs:26049 |
| same | FilterTowerParent::FilterTower | 57.4 | 0x180c216a0 | 0x180e196d0 | game.rs:44955 |
| same | TowerManager::GetClosestTowerInRange | 57.4 | 0x180c28d00 | 0x180e20cf0 | game.rs:52109 |
| same | TowerManager::GetClosestTowers | 57.4 | 0x180c29140 | 0x180e21110 | game.rs:41752 |
| same | TowerManager::GetTowerUpgradeCost | 58.0 | 0x180e35df0 | 0x180e22da0 | game.rs:43179 |
| same | TowerManager::IsTowerPathTierLocked | 57.4 | 0x180c2c9f0 | 0x180e24aa0 | game.rs:43161 |
| same | TowerManager::SellTower | 57.4 | 0x180c2d0f0 | 0x180e251a0 | game.rs:44605 |
| same | AlternateAnimation::ProjectilesCreated | 57.4 | 0x180c68ff0 | 0x180f8e170 | game.rs:62258 |
| same | AlternateProjectile::GetAnimation | 57.4 | 0x180c690c0 | 0x180f8e240 | game.rs:63013 |
| same | AlternateProjectile::GetProjectile | 57.4 | 0x180c69510 | 0x180f8e680 | game.rs:63188 |
| same | BloonDistanceRateBonus::GetRate | 57.4 | 0x180c6b080 | 0x180f901e0 | game.rs:5397 |
| same | BloonsInRangeAttackSpeed::GetRange | 57.4 | 0x180c6b490 | 0x180f905f0 | game.rs:27829 |
| same | BloonsInRangeAttackSpeed::GetRate | 57.4 | 0x180c6b4d0 | 0x180f90630 | game.rs:62489 |
| same | BurstWeaponIncreasingArcBehavior::Process | 57.4 | 0x180c6cb20 | 0x180f91c90 | game.rs:4822 |
| same | ChangeProjectilePerEmit::GetProjectile | 57.4 | 0x180c6d1a0 | 0x180f92310 | game.rs:64291 |
| same | CritMultiplier::SetNextCrit | 57.4 | 0x180c716b0 | 0x180f967c0 | game.rs:17848 |
| same | EmissionsPerRoundFilter::RoundStart | 57.4 | 0x180c76150 | 0x180f9b210 | game.rs:19953 |
| same | FilterTargetAngleFilter::FilterEmission | 57.4 | 0x180c76350 | 0x180f9b410 | game.rs:61145 |
| same | FireFromAirUnit::EmitPosition | 57.4 | 0x180c77920 | 0x180f9c9e0 | game.rs:73238 |
| same | FireFromAirUnit::EmitRotation | 57.4 | 0x180c77a30 | 0x180f9caf0 | game.rs:62695 |
| same | GreatWhiteLimitProjectile::FilterEmission | 57.4 | 0x180c796a0 | 0x180f9e770 | game.rs:61311 |
| same | GreatWhiteLimitProjectile::OnRoundEnd | 57.4 | 0x180c79630 | 0x180f9e700 | game.rs:86498 |
| same | JungleVineLimitProjectile::AddLimiter | 57.4 | 0x180c7b790 | 0x180fa0850 | game.rs:17050 |
| same | LifeBasedAttackSpeed::Attatched | 57.4 | 0x180c7bf20 | 0x180fa0fe0 | game.rs:58458 |
| same | LifeBasedAttackSpeed::GetRate | 57.4 | 0x180c7bfb0 | 0x180fa1070 | game.rs:58513 |
| same | LimitProjectile::IsCounted | 57.4 | 0x180c7cbd0 | 0x180fa1c70 | game.rs:37700 |
| same | MagusPerfectusGraveyard::FilterEmission | 57.4 | 0x180c7eb40 | 0x180fa3bd0 | game.rs:61806 |
| same | MagusPerfectusGraveyard::ProjectilesCreated | 57.4 | 0x180c7ecf0 | 0x180fa3d80 | game.rs:64818 |
| same | PauseOtherAttacks::Process | 57.4 | 0x180c80270 | 0x180fa52e0 | game.rs:6177 |
| same | PauseOtherAttacks::ProjectilesCreated | 57.4 | 0x180c802d0 | 0x180fa5340 | game.rs:6177 |
| same | PsiLimitProjectile::FilterEmission | 57.4 | 0x180c8fb70 | 0x180fb50a0 | game.rs:61818 |
| same | RandomRate::ProjectilesCreated | 57.4 | 0x180c901a0 | 0x180fb56c0 | game.rs:66166 |
| same | RateBasedAnimationOffset::Initialise | 57.4 | 0x180c908d0 | 0x180fb5dc0 | game.rs:61841 |
| same | Spin::Process | 57.4 | 0x180c92af0 | 0x180fb8010 | game.rs:57133 |
| same | SubTowerFilter::FilterEmission | 57.4 | 0x180c93460 | 0x180fb8950 | game.rs:61282 |
| same | SwapProjectile::ProjectilesCreated | 57.4 | 0x180c94b90 | 0x180fba060 | data.rs:2278 |
| same | TheBlazingSun::EmissionStarted | 57.4 | 0x180c95d90 | 0x180fbb260 | game.rs:62315 |
| same | TheBlazingSun::GetRate | 57.4 | 0x180c95dd0 | 0x180fbb2a0 | game.rs:5390 |
| same | TheBlazingSun::OnBloonDestroy | 57.4 | 0x180c96080 | 0x180fbb550 | game.rs:7415 |
| same | TheBlazingSun::Process | 57.4 | 0x180c96150 | 0x180fbb620 | game.rs:61856 |
| same | TheBlazingSun::ProjectilesCreated | 57.4 | 0x180c961a0 | 0x180fbb670 | game.rs:64003 |
| same | VagrantWeaponBehavior::GetRateBloons | 58.1 | 0x180fc0700 | 0x180fbd200 | game.rs:58585 |
| same | VagrantWeaponBehavior::Process | 58.1 | 0x180fc0f20 | 0x180fbda20 | game.rs:69224 |
| same | Weapon::SetAnimation | 57.4 | 0x180c51220 | 0x180f42b40 | game.rs:5845 |
| same | Weapon::SpawnDart | 57.4 | 0x180c51420 | 0x180f42d40 | game.rs:64988 |
| same | Area::Intersects | 57.4 | 0x180f494b0 | 0x181289050 | game.rs:26111 |
| same | BossBloonManager::AutoStartNextRound | 58.1 | 0x18128e800 | 0x181289630 | bosses.rs:677 |
| same | BossBloonManager::BloonDestroyed | 58.1 | 0x18128e860 | 0x181289690 | bosses.rs:620 |
| same | BossBloonManager::BloonLeaked | 58.1 | 0x18128ebf0 | 0x181289a20 | bosses.rs:3030 |
| same | BossBloonManager::GetBossMustBeDefeatedByRound | 58.1 | 0x18128ef40 | 0x181289d60 | bosses.rs:5174 |
| same | BossBloonManager::OnRoundEmissionEnd | 58.1 | 0x18128f760 | 0x18128a580 | bosses.rs:1881 |
| same | BossBloonManager::OnRoundEnd | 58.1 | 0x18128f890 | 0x18128a6b0 | bosses.rs:5173 |
| same | BossBloonManager::OnRoundStart | 57.4 | 0x180f4ac50 | 0x18128a7e0 | bosses.rs:320 |
| same | BossBloonManager::Process | 58.1 | 0x18128fd40 | 0x18128ab60 | bosses.rs:1882 |
| same | GoldenBloonManager::Init | 57.4 | 0x180f4f410 | 0x18128ef50 | game.rs:71841 |
| same | Map::CheckCoopPlacement | 57.4 | 0x180f52930 | 0x181292450 | coop_areas.rs:9 |
| same | Map::CreateArea | 57.4 | 0x180f52f80 | 0x181292a80 | game.rs:21602 |
| same | Map::GetPointWithinMap | 57.4 | 0x180f5a0c0 | 0x181299a90 | game.rs:30449 |
| same | Map::GetTerrainHeight | 57.4 | 0x180f5b0b0 | 0x18129aa70 | game.rs:25095 |
| same | Map::Initialise | 58.0 | 0x181294200 | 0x18129b1c0 | game.rs:18845 |
| same | Map::MoveArea | 57.4 | 0x180f5ce40 | 0x18129c780 | map_logic.rs:1467 |
| same | Map::OverlapsOtherEntity | 57.4 | 0x180f5d590 | 0x18129cec0 | game.rs:21790 |
| same | Map::RotateArea | 57.4 | 0x180f5e130 | 0x18129da50 | map_logic.rs:1337 |
| same | Map::RotateAreaAroundPivot | 57.4 | 0x180f5dca0 | 0x18129d5c0 | map_logic.rs:2066 |
| same | Map::TowerAreaChanged | 57.4 | 0x180f605d0 | 0x18129fed0 | rec_replay.rs:989 |
| same | Map::WrapLineAroundMapEdge | 57.4 | 0x180f61540 | 0x1812a0e30 | game.rs:1438 |
| same | Map::WrapLineAroundMapEdgeIntersect | 57.4 | 0x180f613f0 | 0x1812a0ce0 | game.rs:1441 |
| same | Path::DistanceToExtraPointInfoBloon | 57.4 | 0x180f6dc40 | 0x1812ad2a0 | game.rs:21215 |
| same | Path::DistanceToPath | 57.4 | 0x180f6df20 | 0x1812ad580 | game.rs:13453 |
| same | Path::DistanceToPointInfoBloon | 57.4 | 0x180f6e030 | 0x1812ad690 | game.rs:21252 |
| same | Path::GetEndDistanceExcludeInvulnerable | 57.4 | 0x180f6eb90 | 0x1812ae1e0 | game.rs:19364 |
| same | Path::IsEndOfMap | 57.4 | 0x180f6f8d0 | 0x1812aef20 | game.rs:13458 |
| same | Path::IsPointOnMap | 58.1 | 0x1812b45c0 | 0x1812aefc0 | game.rs:21174 |
| same | Path::IsSegmentInRange | 57.4 | 0x180f6fa50 | 0x1812af0a0 | game.rs:21481 |
| same | Path::IsStartOfMap | 57.4 | 0x180f6fb70 | 0x1812af1c0 | game.rs:13457 |
| same | Path::Process | 57.4 | 0x180f6fe60 | 0x1812af4b0 | game.rs:39515 |
| same | Path::get_MaxDistUntilLeak | 57.4 | 0x180f70b10 | 0x1812b0160 | game.rs:21127 |
| same | PathManager::Init | 57.4 | 0x180f6c0b0 | 0x1812ab720 | game.rs:20067 |
| same | PathManager::Process | 58.0 | 0x1812a4dc0 | 0x1812abd80 | game.rs:59331 |
| same | PathSegment::.ctor | 57.4 | 0x180f6d050 | 0x1812ac690 | game.rs:44686 |
| same | PathSegment::GatherPathInfoData | 57.4 | 0x180f6ce20 | 0x1812ac460 | game.rs:21479 |
| same | PathSegment::IsInRange | 57.4 | 0x180f6ced0 | 0x1812ac510 | game.rs:22565 |
| same | Spawner::AddEmissions | 57.4 | 0x180f71bf0 | 0x1812b14c0 | game.rs:19912 |
| same | Spawner::GetAllPathsForRound | 57.4 | 0x180f73320 | 0x1812b2be0 | game.rs:52295 |
| same | Splitter::Rout | 57.4 | 0x180f62e40 | 0x1812a2470 | map_logic.rs:3588 |
| same | Splitter::UpdateActivePaths | 57.4 | 0x180f62ed0 | 0x1812a2500 | map_logic.rs:3587 |
| same | Splitter::get_MaxDistUntilLeak | 57.4 | 0x180f62fe0 | 0x1812a2610 | game.rs:21128 |
| same | BeastHandlerToSimulation::CanBeastHandlerMergeBeast | 57.4 | 0x18157dc50 | 0x1807cbe50 | game.rs:36815 |
| same | UnityToSimulation::AddBlockerZone | 57.4 | 0x181580b50 | 0x1807d36f0 | game.rs:26169 |
| same | UnityToSimulation::GetAvailableCash | 57.4 | 0x181586d40 | 0x1807d98e0 | challenge.rs:229 |
| same | UnityToSimulation::PurchaseGeraldoItem_Impl | 57.4 | 0x18158e210 | 0x1807e10d0 | geraldo.rs:536 |
| same | MonkeyAnimationController::Awake | 57.4 | 0x181525850 | 0x181871000 | anim.rs:312 |
| same | MonkeyAnimationController::OnPlayableLoop | 57.4 | 0x181525f20 | 0x1818716d0 | anim.rs:2093 |
| same | MonkeyAnimationController::SelectIdleHighQuality | 57.4 | 0x181526070 | 0x181871820 | anim.rs:299 |
| same | MonkeyAnimationController::SetAttackReadyParam | 57.4 | 0x181526180 | 0x181871930 | anim.rs:298 |
| same | PlayableAnimator::Play | 57.4 | 0x1815296e0 | 0x181874d20 | anim.rs:1846 |
| same | PlayableAnimator::Update | 57.4 | 0x18152acc0 | 0x1818762f0 | anim.rs:2093 |
| same | ChallengeEditor::Open | 58.1 | 0x180c842c0 | 0x180c82ab0 | game.rs:15108 |
| same | BuffIcon::Show | 57.4 | 0x180a41020 | 0x180dac260 | game.rs:45090 |
| same | DeployInput::IsPositionValid | 57.4 | 0x180a59dd0 | 0x180db2c40 | game.rs:36643 |
| same | DeployInput::IsSimTowerValid | 57.4 | 0x180a5a460 | 0x180db32d0 | game.rs:36645 |
| same | InGame::GetContinueCost | 57.4 | 0x180a7a700 | 0x180dd0f10 | continue_game.rs:4 |
| same | TSMThemeBeastHandler::UpdateFromSimInfo | 57.4 | 0x180b8d9b0 | 0x180ee4b40 | game.rs:36630 |
| same | UpgradeButton::CheckDcLocked | 57.4 | 0x180b99790 | 0x180ef0970 | challenge.rs:210 |
| same | UpgradeObject::UpdateSpecialButtons | 57.4 | 0x180b9e6d0 | 0x180ef58d0 | game.rs:36816 |
| same | InGameObjects::IconUpdate | 57.4 | 0x1815b7330 | 0x18080c290 | geraldo.rs:397 |
| same | FriendLoginButton::ShowFriendsScreen | 58.1 | 0x180c1ec30 | 0x180c1c790 | game.rs:60303 |
| same | BloonTimeSlowMutatorClass::Mutate | 57.4 | 0x1810fd010 | 0x1814459f0 | powers.rs:905 |
| same | KnockbackMutator::Mutate | 57.4 | 0x1811e7110 | 0x18153f100 | game.rs:4379 |
| same | Mutator::.ctor | 57.4 | 0x1811cbd20 | 0x1815189b0 | game.rs:2070 |
| same | BufferedRandom::Next | 57.4 | 0x182dc6a30 | 0x18335a8f0 | game.rs:71852 |
| same | PsiBloonMutator::Mutate | 57.4 | 0x1811f6910 | 0x181543a70 | game.rs:4235 |
| same | RangeMutator::Mutate | 58.0 | 0x18159efe0 | 0x1815a6890 | game.rs:9523 |
| same | RotateDisplayModel::Update | 57.4 | 0x1804ee020 | 0x180527170 | anim.rs:798 |
| same | SlowMutator::.ctor | 57.4 | 0x1811ff250 | 0x18154c8c0 | game.rs:2069 |
| same | SocialSeasonStageUI::Bind | 58.0 | 0x180f78eb0 | 0x180f7f730 | game.rs:28776 |
| same | SoulbindTowerMutator::Mutate | 57.4 | 0x1804ee640 | 0x180527790 | game.rs:59815 |
| same | SpeedPercentMutator::Mutate | 58.1 | 0x1814d3950 | 0x1814ccf30 | bosses.rs:1127 |
| same | Mathf::SmoothDamp | 57.4 | 0x183971800 | 0x183f05840 | game.rs:1149 |
