# Challenge Editor: Monkeys Available (58.2 decompile)

Applied in renderer/src/challenge_editor.rs (editor), game/challenge.rs (match), hud.rs (upgrade panel).

## Confirmed (decompile)

- DCModTowerDisplay.PlusClicked @0x180d4b3c0 / MinusClicked @0x180d4b140: max +1 / -1, 0 skipped
  (-1 <-> 1), range -1..99. The count text is "∞" (literal @0x18572afe0) for -1, else the number.
- DCModTowerDisplay.ShowTowerCounts @0x180d4b4f0: count badge and +/- shown only for a non-hero
  (TowerData.isHero forces them off). Path text: TowerData.GetPathDisplayText(true) @0x181406e30,
  empty when no tier is blocked (and the paragon isn't restricted), else "5-5-3"; a hero's is empty.
- ChallengeEditor.AddRemoveTower @0x180c80ce0: to Excluded: max 0, blocked tiers 0,
  restrictParagon false. To Included: blocked 0, max -1 (hero: 1), and the first other included
  hero goes to Excluded with max 0: one hero at most.
- DisplayTowers @0x180c81900 / TowerSelectClicked: the chosen-hero entry
  (DailyChallengeExtensions.IsChosenHero, "ChosenPrimaryHero") uses SelectedHeroPrefab.
- ShopMenu.RebuildTowerSet @0x180e39d90 makes buttons from UnityToSimulation.GetTowerInventoryMaxes
  (TowerInventory.SetTowerMaxes from the DCM towers).
- UpgradeButton.GetUpgradeStatus @0x180b99ef0 -> CheckDcLocked @0x180b99790: UpgradeStatus.DcLocked
  (2); UpdateVisuals @0x180ef3210: upgrade icon cleared, restrictedIcon on, lockedText
  "UpgradeRestricted" ("Upgrade Restricted").

## Not confirmed / not done

- That SetTowerMaxes leaves max-0 towers out of towerMaxes (so out of the shop): read from
  RebuildTowerSet's source only; the loop body wasn't decoded.
- Per-tower restrictParagon (TowerData +0x29, the restrictions popup's paragon toggle) is not in
  rrbtd6_coop::ChallengeTower yet.
- Whether a never-started blocked path shows "Path Closed" / "PathRestricted" instead of the
  DcLocked button: ours shows DcLocked.
- A new challenge's default tower list (ChallengeEditor.Clear): ours is every tower plus the
  chosen hero.

## Lists, order and sliders (decompile + prefab, 2026-12-30)

- ScrollRects, all elastic with inertia (deceleration 0.135) and no scrollbar: TowerSelect Included and
  Excluded (vertical, sensitivity 150), TowerRestrictions (vertical, 150, its own rect is the view), the
  TowerScrollRect strip (horizontal, 300). ScrollableElement (OnBeginDrag @0x181720490) hands drags on to the
  parent list. `list_scroll.rs`: wheel, drag, throw, spring back; a click acts on release, not after a drag.
- Order (SortInListOrder @0x180c86390, and 9 saved 58.x challenges): ChosenPrimaryHero, the heroes, then the
  towers in shop order, ending with Beast Handler and Bloonscrapper.
- Restrictions page (OnEnable @0x180d4cba0): only available towers and no hero; opens on the first one;
  its tiles always say 5-5-5. The strip's Add Restrictions button is off without such a tower.
- Path sliders: value 0..4 for tiers 1..5, no tier = more than 100 px left of the first button; a drag starts
  after 35 px. ButtonClicked @0x180d4f3a0: a blocked tier's button allows up to it, an allowed one blocks it
  and those after it.
- Apply All / Reset All ask first (ChallengeEditorConfirmApplyAll / ConfirmResetAll), and reach only the
  available towers that are not heroes.
- Count badges: on every tile with a maximum once one tower has a limit (DisplayTowers @0x180c81900).
- Maximum of all towers: empty or not a number is -1, shown as EditorInfiniteMaxTowers ("Unlimited").
- Assumed: both TowerSelect grids are filled up with blank slots to the number of all towers (the code that
  fills excludedTowerSlots / includedTowerSlots was not found).

## Panel and sub-screens (prefab, 2026-12-17)

- The editor canvas is RatioCanvasScaler's 3840 x 2600 (Steam), not the prefab's 3840 x 2160:
  at 16:9 the canvas is 4622 x 2600, so Container (3840 wide, centred) leaves side margins.
  Container/Background (MainBGPanelBlue, sliced): stretch, sizeDelta (-45, -190.4), pos y -172.65,
  inside the editor's SafeArea (minBottom 50): top 268 units under the screen top, bottom 27.5
  units under the screen bottom. The game's panel runs off the bottom edge too.
- TowerSelect / TowerRestrictions / ChallengeModifierSettings have no panel of their own: each is
  SetActive over the whole editor (TowerSelectClicked @0x180c86af0, CloseTowerSelect
  @0x180c81870), its Bg Lightbox (0.069, 0.080, 0.088, 0.498; scale y 1.5) dimming the rules,
  TopInfo and Play / Reset beneath. Ours used to hide the rules (an empty band under the boxes).

## Per-match mod settings (ours, not BTD6)

- Challenge::mod_settings (mod id -> key -> value) holds a Custom match's own values of its
  mods' RustTD6 settings. modding::match_overrides puts them over settings.json's
  `mod_settings` for that match only; match_packages / room_packages_with bake them into the
  room's packages (solo Custom match in main.rs, the co-op host via Session::match_mod_settings).
  Saved with the match (CustomSetup.rules) and in presets (Preset.rules).
- The gear (sprite SettingsBtn) on a mod's cell in the mods strip (host only, mods with `settings`
  beyond Sandbox cash/lives) opens Sub::ModSettings: mod_browser's RowProtos::setting_rows (the
  Mod Manager's rows) over the modifiers screen's Bg, - / + stepping the match copy
  (step_match_setting); Use My Settings drops the match's values; settings.json is never written.

## Co-op: a hero the room's rules leave out (ours, 2026-12-17)

- UNCONFIRMED: the game's hero selection with a challenge active (whether the game switches,
  hides or refuses a hero the challenge excludes) isn't in the dump (no decompile of the hero
  select / CoopLobbyScreen hero path). Ours, the owner's choice: the hero is not switched; it
  can't be placed (Game::challenge_room is 0: no own entry, no ChosenPrimaryHero entry); the
  lobby slot shows OdysseyNoHeroIcon. Room::hero_blocked / Challenge::excludes_hero compute
  the mark on every peer from the room's rules and the player's profile hero (no protocol
  change, VERSION stays 32).

## In a co-op match: the limits are each player's own (VERIFIED-DECOMP)

- Simulation.DistributeInventory @0x180bf03d0 gives every player a TowerInventory with all of the rules' maximums, and
  TowerInventory.HasInventory @0x1812e9bc0 counts the buyer's towers only. Ours: Game::challenge_room (test
  `a_rooms_tower_limits_are_each_players_own`).
