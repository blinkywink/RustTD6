# Named Monkeys (Trophy Store item `GameUIUpgradesDisplayNamedMonkeys`)

Built (renderer/src/named_monkeys.rs, DEVIATIONS.md "Named Monkeys"). Everything is owned here, so
every player has it. What the game does (decompiled, Steam build, 2026-11-28):

## Behaviour

- One name per Monkey Tower **type**, stored in the profile. In each game the **first placed** monkey
  of a type is the named one and records its own lifetime stats (localisation
  `GameUIUpgradesDisplayNamedMonkeysDescription`).
- `TSMThemeDefault.UpdateName(name, canName)` (@0x180b90300): the theme's `namedMonkeyInput`
  (`TSMNamedMonkeysInput`) is active when the tower has a name and shows it; `namedMonkeyButton`
  (`EditButton`) is active when the tower can be named. `TowerNameText` otherwise shows the tower's
  localised name (as `hud.rs` does now).
- `InGame.SetNamedMonkeyName(towerId, key)` (@0x180a87ea0): stores `selectedNamedMonkeyKey` and
  opens `PopupScreen.ShowSetNamePopup(title, body, callback, currentName)` with
  `MonkeyNameHeader` ("Edit Monkey Name") and `MonkeyNameInstruction` (20 characters, 2 lines,
  Space separates lines); the current name from `UnityToSimulation.GetMonkeyName`.
- `InappropriateNamedMonkeyName` is shown for a rejected name (the game's profanity filter).
- The sim side: `Tower.namedMonkeyKey`, `UnityToSimulation.TryGetNamedMonkeyName`; co-op goes
  through `NetworkedUnityToSimulation.GetNamedMonkeyName` (each player's own names).
- Stats: `AnalyticsTrackerSim.AddNamedMonkey` / `TryGetNamedMonkeyStats`, `NamedMonkeyStats`
  (`SetName`, `Combine`); the profile screen's Named Monkeys menu (`PlayerStatsScreen
  .PopulateNamedMonkeyStats`, `OnSelectNamedMonkey`, `OnSetNamedMonkeyName`) lists them
  (`account_preview::bind_named_monkeys` already lays the menu out).

- Added with the Overall Stats (research/overall-stats.md): what is new since the last time, at a loss, a win, a boss tier
  or on leaving; not from matches with mods, Sandbox or players' challenges and maps.

## Keys (TowerManager.CreateTower, VERIFIED-DISASM @0x180c27b54)

- A hero: its skin's English name (LocalizationManager.GetTextEnglish of the skin's name).
- Any other tower that isn't a sub-tower, Power or Geraldo item: its base id followed by its owner's
  TowerInventory count of that base id after it was counted (TowerInventory.CreatedTower adds one,
  DestroyedTower takes one away): "DartMonkey1" while it's the owner's only Dart Monkey.
- ProfileModel.ValidateNamedMonkeys gives every base tower (GameModel's list) "<id>1" with its
  localised name and NamedMonkeyStats.Default, and every hero skin its English name; SetMonkeyName
  only changes a key it already has, and not to an empty name. So only "<id>1" towers have a name
  to show and edit.
- Names are changed only in game (the profile only lists them; PlayerStatsScreen.OnSelectNamedMonkey
  has a rename branch, but the player doesn't see one there). The banner lies exactly over
  TowerNameText, so it replaces the tower name while shown.

## Not done

- `canName` (58.2 TowerSelectionMenuThemeManager.ShowCustomNameAsync @0x180eef350, arguments isHero and isOwnMonkey): the
  player's own tower, not a hero, not in co-op, not a child account, the store item owned, and the last character of the
  key not a digit other than 1. Ported but for one quirk: the 11th, 21st... tower of a kind gets a pencil in the game too.
- OPEN: for a hero the same code calls UpdateName(its skin's English name, no pencil), so the name banner should show over
  every hero, a skin's name included ("Cyber Quincy"). Here heroes have the plain name. Needs one picture of the real game.
- Golden Bloons popped stays 0 (not in this version). A sold tower's counters are lost when the game is saved and loaded.
- The profanity check (PlayerStatsScreen.CheckForProfanity).
