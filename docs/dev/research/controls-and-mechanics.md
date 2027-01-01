# Everything a player can press, switch, fill or combine (58.2)

Owner's worry (2026-12-28): a big tower missing a whole mechanic or button. NOT_BUILT.md's "works"
came from name checks, so this table is built from the game's data and code instead.

**Sources:** (a) every TowerModel's `targetTypes` and `towerSelectionMenuThemeId` against what our
game offers for the same tier (temporary dump test over 1678 tower tiers); (b) every class with
`OnTsmThemeAction` (the simulation side of a tower menu button, 25 of them); (c) our panel code.

**Proof column:** *test* = a unit test uses it; *recording* = replay handles it from a real-game
recording; *read* = only code was read; *none*.

## 1. Owner's examples and what the first pass found

| Mechanic | State | Proof |
|---|---|---|
| Bloonscrapper x-4-x / x-5-x **deposit button** ($1000 buys 500 scrap, overfill to 2x; `Bloonscrapper.OnTsmThemeAction` @0x18102c710, `get_DepositAmount` @0x18102d4f0) | FIXED (RRBTD6_NO_SCRAPDEPOSIT); Tower.additionalCashSpent += amount (P-ADDSPENT, section 3) | test |
| Wizard Paragon **mana toggle** (`DrainingBeamToggleButton`; `MagusPerfectusGraveyardStateManager.OnTsmThemeAction` @0x181065bd0 swaps consuming and generating) | FIXED (RRBTD6_NO_MAGUSTOGGLE): 60-frame cooldown, consuming with room or generating with mana | test |
| Heli Pilot **Patrol Points** (every Heli tier, Portable Lake Pro 3-0-0) | FIXED (P-HELIPATROL, RRBTD6_NO_HELIPATROL) | test; recorder scenarios wait |
| Dartling 0-0-4+ (and x-x-5) **Independent** targeting | FIXED (P-INDEPENDENT, RRBTD6_NO_TARGETTYPES, game_data 190): each barrel aims by its own First/Last/Close/Strong | ctl_dart_indep, ctl_modes_dartling MATCH (P-INDEPSUPPLIER, P-DARTLOCKLAST, P-DARTPOINTGONE; game_data 194) |
| Skywarden (tiers without the point ability) | FIXED (RRBTD6_NO_TARGETTYPES, game_data 190: the tier's own targetTypes) | export check |
| Monkey Ace flight patterns | FIXED (same switch and step) | export check |
| Tack Shooter 5-x-x targeting | FIXED (same switch and step) | export check |
| Tech Bot `AmbushPoints` / `NoAmbushPoints` | FIXED (P-AMBUSHPOINTS), section 4 | test |
| Monkey Bank deposit (Knowledge "Bank Deposits", 50% of the free space) and collect | there | read |
| Bigger Banks (+$2500 capacity) | there (Knowledge model variant) | read |
| Camo priority toggle | there | recording |
| Desperado bounty hunter button and camo priority | there | test, recording (`sets`) |
| Druid Paragon targeting | same as the game (no mode button exists) | data compare |
| Beast Handler merge and move | there | recording |
| Paragon sacrifice / creation | there | test |
| Other menu buttons: Sub submerge, Super Monkey / Boomerang hand, Ace reverse, Quincy and Skywarden stance, Mermonkey select point, Tech Bot manual, Unpopped Army pick, dungeon statue upgrade, map prop removal | a handler exists in ours for each | read |

## 2. Not yet checked (next passes)

Each control after a stun, and during a move, in a real recording (section 4 read the code only); the target locks and sale
blocks of a boss's fireball and `DisableTowersInRange`; the picks `AbilityCreateTower.HideTower` and `ChangeSuspendedState` block; drawing of the
Ambush Tech zone; boosts of Geraldo's on selectable sub-towers (Sentries: the game allows them, ours does not).

## 3. Cash, sale, Paragon and Knowledge audit (2026-12-29)

| Mechanic | State | Proof |
|---|---|---|
| **IMF Loan and Monkey-Nomics debts** (`ImfLoan.Activate` @0x181169b80, `Simulation.AddLoan` @0x180bee950, `AddCash` @0x180bee580, `ImfLoanCollection.AddCashTransform` @0x181251d30): each loan is its own, the oldest alone takes its rate of any income; Monkey-Nomics' rate is 0, so it is a gift | FIXED (P-LOANLIST, RRBTD6_NO_LOANLIST): ours kept one debt and one rate, so Monkey-Nomics stopped an IMF loan's repayment and a later IMF use made the gift repayable; a loaded game never repaid. Co-op's wallets too | test |
| No second IMF Loan while the Farm's last one is owed (`ImfLoan.CanUseAbility` @0x181169ea0, `HasImfLoanDebt` @0x181169ec0) | FIXED (P-LOANCANUSE, RRBTD6_NO_LOANCANUSE) | test |
| A sale and a new loan's cash repay an older loan (`SellTower` @0x180e251a0: AddCash type 0; only type 4 skips loans) | FIXED (P-LOANLIST) | test (income), read (sale) |
| A loan counts in the Farm's Cash Earned | FIXED | test |
| **Banks in Half Cash** (`ModifyAllCashModModel.Mutate` @0x181489920 scales the CashModel filling the bank; `Bank.Collect` @0x1810206a0 pays what is held) | FIXED (P-BANKCASHMOD, RRBTD6_NO_BANKCASHMOD): ours filled in full and paid half, so a full bank paid half its capacity and a deposit lost half | test (collect), read (fill) |
| Bank deposit, interest, auto-collect: a deposit that fills the bank only clamps (`BankDeposits.OnTsmThemeAction` @0x181020300); auto-collect is `PayInterest`'s (@0x181020f50) | same as the game (`collect_on_full` is a mod's field, never in the game's data) | read |
| **Paragon slider's cash** (`StartSacrifice` @0x181085370, `GetDegreePrediction` @0x181081030): / 1.05, rounded up | FIXED (P-PARAPENALTY, RRBTD6_NO_PARAPENALTY; field `paidContributionPenalty`, 0.05 by default until game_data is made again) | test |
| Slider's end: 4.2 x the cost, whatever the towers bring (`TowerSelectionMenu.UpgradeTower` @0x180ee0f00); arrows a hundredth of it | FIXED (P-PARASLIDERMAX, RRBTD6_NO_PARASLIDERMAX) | test (end), read (arrows) |
| Paragon's worth: the upgrade's cost without the slider's cash (`TowerManager.UpgradeTower` @0x180e26990) | FIXED (P-PARAEXTRAWORTH, RRBTD6_NO_PARAEXTRAWORTH) | test |
| Degree shown in the popup: only with "Degrees Of Insight", at most the highest reached with that Paragon, then "N+" (`ParagonConfirmationPopup.UpdateCurrentInvestment` @0x180b67120, `OnConfirm` @0x180b66d10) | FIXED (P-DEGREEINSIGHT, RRBTD6_NO_DEGREEINSIGHT; profile `paragon_degrees`) | none (screen not looked at) |
| Paragon power's other parts (pops / 180, cash earned x 4, tiers, the 4th tier 5 on, totems; `GetTowerInvestment` @0x1810820b0) | same as the game | recording (degree sets), read |
| Tower.additionalCashSpent (+0x18c): only the panel's Cash Spent reads it (`GetAdvancedStat` @0x180ed7520); written by the scrap deposit and Geraldo's shop. No effect on sale or degree | FIXED (P-ADDSPENT) | test; every method scanned for the offset |
| Sale value (`get_SaleValue` @0x180d19150, `TransformSellAmount` @0x180e258f0), sell zones and Knowledge's | same as the game | read |
| Central Market, Merchantmen / Trade Empire, Monkeyopolis (absorb @0x1810769f0, cost @0x181076050, block @0x181076400), per-round cash (@0x1810a6c60), Rosalia's worth buff (@0x18102ef70) | there | read |
| Geraldo's stock, refill, prices; Corvus's mana, spells and Soul Barrier; Beast Handler merge | compared: section 4 | read |
| Temple / True Sun God sacrifices (`MonkeyTemple`: groups, StartSacrifice, order, saves) | compared: section 4. The Vengeful True Sun God (Knowledge "There Can Be Only One") is not on this branch: commit 6563b452c has it | test (sacrifice, question) |
| Stored charges, ammo and heat of towers | section 4 | test |
| **Selling while a Lych is out pays 35% instead of 70%** (`WorthReductionModel` 0.35 off the share, `TowerManager.TransformSellAmount` @0x180e258f0, second loop); its `SellTrigger` only plays an animation | FIXED (P-LYCHWORTH, RRBTD6_NO_LYCHWORTH) | test |

**The 145 Knowledge items**, by mutator type (but for "There Can Be Only One", above): every one that changes a tower, bloon, upgrade, Power or
the match is applied (`mk_mutate.py`, `mk_sim`), read only. Mo' Monkey Money (x 1.1 on a win's
Monkey Money, `Game.GetMonkeyMoneyReward` @0x1816e6390) was missing: FIXED (P-MOMONEY,
RRBTD6_NO_MOMONEY; test). Left out: Grand Prix Spree (races, which
the clone has not got), Elite Military Training's one-time XP, and icons (`AddBuffIcon`).

## 4. Heroes above level 1, two-step abilities, stores, shop (2026-12-29)

| Mechanic | State | Proof |
|---|---|---|
| **Dan D'Monke's Teleport** (level 7+) is a `RedeployModel`, not a Darkshift: pick a tower, then its new spot; no air unit, so it goes at once and stops for 15 frames (`Redeploy.StartRedeploy` @0x181188ea0, `Process` @0x181188320) | FIXED (P-TELEPORTTOWER, RRBTD6_NO_TELEPORTTOWER): ours teleported Dan himself | test |
| **Rosalia's panel**: Pursuit on / off, jump, and the weapon buttons (`RosaliaMovement`, `SwapProjectile`) | FIXED (P-ROSACONTROLS, RRBTD6_NO_ROSACONTROLS): none of them was offered | test |
| **Etienne's targeting** (Divide and Conquer from level 7, Zone Defense from 11; `DroneSupport.OnChangeTargetPriority` @0x18104aa50; a new type switches itself on, `TargetDivideAndConquer.Attatched` @0x181113780) | FIXED (P-ETIENNETARGET, RRBTD6_NO_ETIENNETARGET): always the newest, no choice | test |
| **Etienne levels up while his UCAV flies**: the flight time left becomes the new level's (`UCAV.UpdatedModel` @0x1811a2bc0, `Process` @0x1811a29c0). The catch-up step of its path is recorded (exam_a_056 rt 164133) | FIXED (P-UCAVNEWLEVEL, RRBTD6_NO_UCAVNEWLEVEL) | UCAV flight time after a level-up: from the code, no recording |
| **Ambush Tech** (Knowledge's Tech Bot, every Tech Bot Prime but 0-0-1+): Set Ambush with its spot, No Ambush (`NoAmbushSetting.OnSwitchedTo` @0x1810fe340, `AmbushPointsSetting` @0x1810d4110) | FIXED (P-AMBUSHPOINTS, RRBTD6_NO_AMBUSHPOINTS): the zone could not be set | test |
| Sniper's ammo swap (`ToggeableAbilityBehavior`) | FIXED (P-ABILITYTOGGLE) | test |
| Stored charges of the Pro Powers' abilities, their Recharge button; Energising Totem's | FIXED (P-CHARGES) | from the code, not recorded (test `a_pro_powers_ability_stores_charges`: Ability.ClearCooldown @0x1811259b0). Recharge's payment is in the button only (TSMThemeSuperMonkeyBeacon.OnButtonPress @0x180eec3a0: Btd6Player.SpendMonkeyMoney, then PerformCustomUIAction); never recorded |
| Supply / Support Drop also sets off every other ready tower's | FIXED (P-ALSOALL, RRBTD6_NO_ALSOALL) | test |
| Which towers each Geraldo item takes | FIXED (P-ITEMTAKES, RRBTD6_NO_ITEMTAKES) | test |
| Temple / True Sun God: a tower being carried or suspended is not sacrificed (`StartSacrifice` @0x181073f00, Tower +0x197, +0xbc) | FIXED (P-TEMPLECARRIED, RRBTD6_NO_TEMPLECARRIED); which towers it takes compared, the rest of the rule only its notes | from the code, not recorded (read) |
| Geraldo's stock, refill, costs, purchase limits; Corvus's spells, toggles, drain, recovery; Beast Handler merge, move, power, unmerge | same as the game | read |
| A Tech Bot's links and ambush spot in a saved game (`TechBotLink.GetSaveMetaData` @0x181195d50, `LateSetSaveMetaData` @0x181196870) | FIXED (P-SAVETECHLINKS, RRBTD6_NO_SAVETECHLINKS): lost on load | test |
| Every other ability with a second step (Darkshift, Heli Redeploy, Take Aim, Overclock, Ultraboost, Paragon sentries, Carpet Bomb, Mega Mine, Spirit Walk, Blood Sacrifice, Lake Pro's, Comortarated Strike): every tier with the model has it in ours | there | data compare |
| Heat and overheat | bosses only | data compare |
| **Temple radius**: the tower model's 65; a Village's +10% adds nothing (`ctl_temple_village`: a Dart at 66.7 stays) | the code reading (`StartSacrifice` @0x181073f00 reads the mutated model's range) is off: RRBTD6_TEMPLEREACH=1 | recorded (MATCH); the True Sun God's earned range not recorded |
| **Temple: timed mutators end first** (removeAt != -1: brews, Overclock, Biohack, stun; round-counted ones stay) | FIXED (P-TEMPLETIMED, RRBTD6_NO_TEMPLETIMED); a Call to Arms stays on in ours, its mutators live with the Village | `ctl_temple_brew` MATCH |
| Temple: worth per tower set, thresholds (`worth >= (float)cost`), the 3 (Sun Temple) or 4 (True Sun God) richest sets, conditional mutators, presets of a temple placed at its tier (`ActOnSacrifice` @0x18106e1d0, `OnTowerCreated` @0x181070f00), Paragons never taken | same as the game | test, read |
| **Stunned tower**: sale, upgrade, target change and menu buttons go through at once; its abilities are refused, not queued (`IsReady` @0x181126900) | same as the game | test, read |
| Stunned: the Mermonkey's Select Target / Default, the Skywarden's stances, Tech Bot Prime's Auto / Manual are greyed out (`UpdateFromSimInfo` @0x180eeb5e0, @0x180f04300, @0x180eedcc0; the simulation doesn't check) | FIXED (P-STUNBUTTONS, RRBTD6_NO_STUNBUTTONS) | from the code, not recorded (test (rule), read (panel)) |
| **Carried or teleporting tower, one hidden by Warcry, a Paragon not awake yet**: can't be picked, and is deselected (`IsSelectable` @0x180d19050, `SetSelectionBlocked` @0x180d14ed0) | FIXED (P-SELECTBLOCKED, RRBTD6_NO_SELECTBLOCKED) | from the code, not recorded (test) |
| Carried: upgrades refused as "Redeploying" (`IsUpgradeBlocked` @0x180d0ea00); sale and target change aren't checked | FIXED (P-CARRIEDUPGRADE, RRBTD6_NO_CARRIEDUPGRADE) | RECORDED: `ctl_carried_upgrade3` (Redeploy at 960): the upgrades sent at 990 and 1030, the Dart still in the air, were refused, those from 1070 went through. `ctl_carried_sell` proves nothing about selling: the order takes about 5 to 10 frames and the Dart had landed (the free-placed Dart sells for 0). The replay skips refused upgrades by their cash, so the unit test is what checks ours |
| Rosalia's jump and Darkshift | no selection block found, buttons stay | read |
| Targeting hotkey (single player) goes the menu's way, so a lock spot or Pointer is set up too | FIXED | read |

## Recorder scenarios for buttons (to record)

A `sets` entry `{"frame": n, "press": "<buttonId>"}` presses a tower-menu button through
`PerformTsmThemeAction`; replay knows `Deposit`, `DrainingBeamToggle`, `ToggleAbility`, `PursuitOn`, `PursuitOff`, `UseLeftHand` and
`UseRightHand`. Waiting for a recording:
`scrapper_040_deposit`, `wizard_paragon_mana_r40`, `heli_{000,200,005,205}_patrol`, `ctl_rosalia`, `ctl_ammo_swap`,
`ctl_supply_all`, `ctl_etienne_targets`, `ctl_ambush`, `ctl_dan_teleport`, `ctl_charges`,
`ctl_temple_village` (`ctl_temple` is recorded), `ctl_geraldo_stock` (Beast Handler: `beast_merge_*`). Not scriptable: Corvus's spell buttons, Rosalia's jump,
and Recharge (it spends real Monkey Money).

The targeting fixes (RRBTD6_NO_TARGETTYPES) need setup step game_data 190 re-run.

## Druid Paragon's second mode

The second mode is its ability **Primordial Wrath** (`AbilityModel_AbilityPrimordialWrath`, 9 s cooldown, not between
rounds), a switch: on, the tree takes `displayDegreePaths`, range x1.35, spread x0.2, damage up with the RBE on screen
and it drains cash each second (1000 to 10000); pressed again, or with less than 1000 cash, it goes back. The panel
theme is Default and targeting First/Last/Close/Strong, so there is no other button. State: there
(`primordial_toggle`, `primordial_step`). Proof: one recording turns it on (update58/druid_paragon_auto_r40); turning it
off and running out of cash have none. Recorder scenarios: `ctl_wrath`, `ctl_wrath_poor`.

## Camo priority

Towers with the button in our data: Dart, Sniper, Ice (x-0-3 line), Ninja, Wizard, Super, Desperado, Skywarden,
Buccaneer, Bloonscrapper. Recorder scenarios (round 42, button on from the start): `ctl_camo_a`, `ctl_camo_b`.
Not scriptable yet: collecting a bank by hand.

## Results of the ctl_ recordings (2026-12-29)

- Heli, Lock In Place (LockInPlaceSetting.OnSwitchedTo @0x1810fb850): 10 ahead along the heading.
  A Heli that has had a Comanche mini goes to its spot instead, the map's middle if never locked
  (P-MINILOCK): ComancheDefence.CreateDefenceHeli @0x181037bf0 runs
  SetLockedPosition(GetLockedPosition()) on it as it makes a mini. ctl_lock_bought, ctl_patrol_b/c.
  An upgraded Heli's minis come one frame sooner (P-COMANCHEAFTERMOVE): ctl_lock_upgraded.
- sniper_paragon_target_close / _strong: the replay left out setting changes of towers placed
  during the match (P-RECLATESETS, harness); the clone's S.P.I.D.E.R. targeting was right.
- Open: ctl_modes_dartling (first shots differ from rt 301; ctl_dart_plain / locked / indep split it).
- Open: ctl_lych_sell, shot positions from rt 1858 (bloons, cash and throws equal).

## Open: does placing a Pro Power tower report anything? (2026-12-29)

Held until answered: no new recording places a Pro Power tower; stored ability charges stay "from the code, not recorded".

- Stock: Btd6Player.ConsumePower @0x1817a19b0 has one direct caller, PowersMenu.PowerUseSuccess @0x180e53210;
  PowerManager.CheckAndConsumePower @0x1812780d0 is reached from InGame InputManager.CursorUp @0x180db73c0. Both UI.
  InputManager.CreateTowerAt @0x1812c1180 (the recorder's placement) calls neither. Direct calls only were scanned.
- Server, unsettled: CreateTowerAt calls PowerManager.Activate and touches the sim's analytics tracker;
  AnalyticsManager.UsePower @0x1818c2cb0 is called from AnalyticsManager.ReportRoundEvents @0x1818b71e0. Whether
  that sends a power use during a recording is not known (the recorder blocks InGame.EndTrackAnalytics only).
