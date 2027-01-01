# Co-op against single player: every place found in BTD6 58.2 (2026-12-28)

How the places were found: every function of the 58.2 GameAssembly that tests `InGame.coopGame` (+0xe0, also through
get_IsCoop @0x180de6a70), `selectedCoopMode` (+0x3c), the player count, or uses a co-op text or scene (121 functions); the
callers of UiCoopManager and the overrides in NetworkedUnityToSimulation; and every UI function that compares a tower's
owner with the player's inputId. Read as machine code. "(inferred)" marks what was not read directly. "Not checked" in the
"ours" column: the real side is read, ours was not compared. Already verified things are in ../COOP.md and only named here.

Files are in renderer/src unless said otherwise.

## Start of the match

| Place | The real game in co-op | Ours | Our file:line | Noticeable |
|---|---|---|---|---|
| `<LoadGameEnumerator>d__8::MoveNext` @0x180841fd0 (starting cash) | With more than 1 player adds the mod `CoopStandardCash<N>`, or `CoopDeflationCash<N>` when the mods hold Deflation. Totals (modes.json): 1100 / 1500 / 1800 for 2 / 3 / 4 players, Deflation 24000 / 25500 / 28000, then split. Real game's log, couch co-op, 2 players, Easy, 2026-12-28: "coop cash as the game split it: 550 550". (That Half Cash's x0.5 still applies on top: inferred) | different: 650 (Deflation 20000) split, so 325 each with 2, 216-217 with 3, 162-163 with 4 | game/coop_cash.rs:12, coop/src/economy.rs:17; the mods are not in game.json | yes |
| same (boss health) | Every boss model (isBoss or tagged Boss, no fixed health): (int)(health x `BossSettings.coopHealthMultipliers[players]`), armour too (AddArmourLayer @0x1812ee7a0). 1 / 1.2 / 1.4 / 1.6 in NK's live event settings (events.json, 2026-12) | same since 2026-12-30 (P-BOSSCOOP) | game/boss_health.rs | yes |
| `UI::ApplyFastTrack` @0x18084b0c0 | The first player's Fast Track counts, hero XP / players | same | main.rs:3320, 3347 | no |
| `Simulation::DistributeCash` @0x180bf00e0 (Double Cash) | Each player's own Double Cash | same (double-cash-fast-track.md) | main.rs:3322, 3348 | no |
| `UiCoopManager::ShowYourAreaOnLoadPopup` @0x180dab3f0 | "Co-op" popup with difficulty and mode after 1 s, not when rejoining | same | mode_popup.rs:23, 151 | no |
| `<PlaceTowerHere>d__34::MoveNext` @0x180da7400 | Hint "Build your monkey towers in the green area" and the area shown for 5 s, not alone or in Free For All | same | main.rs:9661-9666 | no |
| `InputManager::ShowCoopPlacementArea` @0x180dbd840, `ExitPlacementMode` @0x180dba450 | The player's area while placing | same (COOP.md, colours noted there) | main.rs:6137-6143 | no |
| `InGame::ShowPopupForCoopDeflation` @0x180de0200 | Deflation popup with round and cash, alone too | same | mode_popup.rs:5 | no |
| `CosmeticHelper::ClearCosmeticsForCoopPlayers` (in `NetworkedUnityToSimulation::.ctor` @0x1807f61b0) | Each player's own Trophy Store items | same (COOP.md) | COOP.md | no |

## Autoplay, speed, pause menu

| Place | The real game in co-op | Ours | Our file:line | Noticeable |
|---|---|---|---|---|
| `NetworkedUnityToSimulation::SetAutoplay_Impl` @0x1807f4690 | Every player has their own autoplay switch; rounds start by themselves while any connected player's is on (the flags are OR-ed) | same (../COOP.md "Autoplay") | coop_game.rs autoplay_on | yes |
| `NetworkedUnityToSimulation::SetFastForward_Impl` @0x1807f4950 | Anyone's press changes the speed for all | same | coop_game.rs:402 | no |
| `PauseScreen::TryQuitToMenu` @0x180904d80 | Home asks "Quit Game?": "You won't be able to rejoin this game if you leave now. Are you sure?", OK / Cancel | same question; the body is our own words | hud.rs coop_ask_quit | yes |
| `PauseScreen::CanShowRestartButton` @0x1809009d0 | No Restart button | same | menus.rs:595 | no |
| `PauseScreen::get_CanUseCheckpoint` @0x180905af0 | No checkpoint from the pause menu | on purpose (no checkpoints in our game) | menus.rs:704 | no |
| `PauseScreen::OpenPerksScene` @0x180901380 | Season perks of all players | on purpose (no seasons) | - | no |
| `SimulationGarbageManager::get_CanDelayAutoPlay` @0x1807fc7a0 | Autoplay never waits for memory clean-up | on purpose (nothing like it here) | - | no |

## Messages, cash, emotes

| Place | The real game in co-op | Ours | Our file:line | Noticeable |
|---|---|---|---|---|
| `NetworkedUnityToSimulation::CoopShowPopUpForOtherPlayers` @0x1807ef310 (from `ExecuteRestart` @0x1807effd0, `ContinueAction_Impl` @0x1807ef0f0, `ExecuteContinueFromCheckpoint` @0x1807ef590) | The players who didn't press get a popup "Game Restarted" or "Game Continued" with OK. Both use the text "Game has been continued by another player." | same | hud.rs coop_resumed | yes |
| `CoopPlayerSliderPanel::ReceivedCash` @0x180d7f970 | Message board: the giver's icon and "$N", with a sound | same | main.rs, coop_message | yes |
| `CoopPlayerSliderPanel::ReceivedNotification` @0x180d7faf0, `MoneyReminderTimer` @0x180d7f260 | A cash request shows the notice and a glow; with the panel closed a 30 s reminder animation starts; opening the panel clears it | same timing (notice, glow, 30 s); where the reminder bubble sits and that its jiggle loops: stand-in | coop_hud.rs CashAsks | yes |
| same (muted players) | A muted player's request shows and sounds nothing | same | coop_hud.rs CashAsks | yes |
| `CoopPlayerSliderPanel::AnimateIn` @0x180d7e6a0 | Request button off in Deflation (a second condition from coopGame not resolved) | same for Deflation (the second condition not resolved) | coop_hud.rs | yes |
| `UiCoopManager::ShowNetworkWarningForSelfAsync` @0x180dab340 | Low-connection icon on the HUD for a while after a latency warning | same since 2026-12-30: over 2 s, until 5 s after the last | coop_hud.rs low_connection_icon | yes |
| `UiCoopManager::PlayerLeftGame` @0x180daa900, `PlayerRemovedFromGame` @0x180daaa70, `PlayerRejoinedGame` @0x180daaa00 | Message board, sound when someone goes | same | main.rs:9441-9485 | no |
| `EmotesManager::EmoteClicked` @0x180e4cc60, `ReceiveMessage` @0x180e4d5e0 | Emotes: the 22 standard ones and the players' hero faces for everyone, the Trophy Store's when enabled; words first, bought before standard; one at a time per player; not from muted players; the panel closes on a send | same since 2026-12-30 (before: only Trophy Store ones, a new one replaced the last, no emote sounds) | coop_emotes.rs | yes |
| `CoopInGamePlayerPanel::Initialise` @0x180d63360, `RemoveClicked` @0x180d63c30 | Player rows, host mark, Remove for one who is gone | same | coop_hud.rs:121-150 | no |
| `NetworkedUnityToSimulation::SendCash_Impl` @0x1807f4310 | Giving cash | same (COOP.md) | coop_hud.rs:152-156 | no |
| `UiCoopManager::OnEnterTowerPlacementMode` @0x180daa600 | Players button slides away while placing | same (with the upgrade panel too: on purpose) | coop_hud.rs | no |
| Click sounds of the players panel: `UiCoopManager::OnCoopButtonClicked` @0x180daa5e0, `CoopPlayerSliderPanel::OnRequestActionClicked` @0x180d7f890, `SwitchPanels` @0x180d7fdf0, `CloseMenu` @0x180d7e960, `CoopInGamePlayerPanel::MuteButtonClicked` @0x180d63930, `GiveCashClicked` @0x180d631f0, `EmotesManager::EmoteClicked` @0x180e4cc60 | No click sound: no handler plays one and the prefab's buttons carry no call | ours clicks (UIClick01), but for Give | coop_hud.rs `ui_sound::play("MenuManager.buttonClickSound"` | yes |
| `CoopInGamePlayerPanel::Update` @0x180d63f70 | With a limit on towers a player's row shows how many monkeys they have left | same | coop_hud.rs | no |

## A teammate's tower selected

| Place | The real game in co-op | Ours | Our file:line | Noticeable |
|---|---|---|---|---|
| `TowerSelectionMenu::UpdateTower` @0x180edfb80 | Sell button greyed | same | hud.rs SELL | yes |
| `TowerSelectionMenu::UpdateTargetType` @0x180ee7e70 | Both targeting arrows hidden, the target text stays | same | hud.rs hide_owner_buttons | yes |
| `TSMThemeWithActionButton::UpdateActionButton` @0x180f03850 and the themes' UpdateFromSimInfo (camo @0x180ee59e0 and others) | Action and toggle buttons hidden | same | hud.rs hide_owner_buttons | yes |
| `TowerSelectionMenu::SelectTower` @0x180edb520 | Geraldo's shop and Corvus's spellbook don't open | same | hud.rs, teammate shop / spellbook | yes |
| `TSMThemeDefault::TowerInfoChanged` @0x180ee71a0 | Owner's player icon | same | hud.rs:1574-1580 | no |
| `<ShowCustomNameAsync>d__8::MoveNext` @0x180eef350 | Owner's own monkey names; renaming only by the owner | same (c617db570) | named_monkeys.rs | no |
| `UpgradeButton::DoesNotOwn` @0x180ef0fa0, `UpgradeObject::CheckCash` @0x180ef4920 | Upgrades locked | same | hud.rs:2212 | no |
| `TowerSelectionMenu::UpdateUnlockCost` @0x180ee0830 | Buying a hero level greyed | same | hud.rs:1782 | no |
| `UpgradeObject::UpdateMergeButton` @0x180ef2970 | Merge for the owner only | same (the press; the look not checked) | main.rs:9600 | no |
| `AbilityButton::SetAbility` @0x180ec99a0 | Abilities beside the tower inactive | same | hud.rs:1582 | no |
| `TowerSelectionMenu::OnUpdate` @0x180eda280 | Tower hotkeys for own towers only | same | hud.rs:1588 | no |
| `TowerSelectionMenu::UpdatePowerProInfo` @0x180ee7b50, `UpdateHeroBooster` @0x180edf100 | Power Pro bar and hero booster hidden | on purpose (Powers rules, DEVIATIONS) | docs/DEVIATIONS.md | no |
| `PropSelectionMenu::get_IsOwner` @0x180e573c0 | Props: owner only | not checked | - | yes |

## Own things in the HUD

| Place | The real game in co-op | Ours | Our file:line | Noticeable |
|---|---|---|---|---|
| `AbilityMenu::RebuildAbilities` @0x180eb1da0, `UnityToSimulation::GetAllAbilities` @0x1807d9280 | Ability bar holds your own towers' abilities only | same | game.rs:37653 | no |
| `InGame::HandleHeroShorcutKey` @0x180dd4270 | Hero key goes through your own heroes only | same for placing; going through placed heroes not checked | main.rs:4507 | no |
| `MainHudLeftAlign::OnCashChanged` @0x18080ceb0, `TowerPurchaseButton::GetLockedState` @0x180e44820 | Own cash, own free and limited towers | same (COOP.md) | game/coop_cash.rs:27 | no |
| `InputManager::ShowGeraldoRangeCircle` @0x180dbdbd0 | Own Geraldo only | not checked | - | yes |
| `RemovablePanel` @0x180e575f0 | The buyer pays | same | coop_game.rs (Action::Removeable) | no |
| `PowerButton::IsAvailable` @0x180e51950 | Co-op rules for Powers | on purpose (infinite Powers) | docs/DEVIATIONS.md | no |
| `BloonMenu::OnClickedDestroyMonkeys` @0x180eb4380, `OnClickedResetAbilityCooldowns` @0x180eb4400 | Sandbox buttons work on your own towers | on purpose (our rooms have no Sandbox) | coop_menu.rs:407 | no |

## End of the match and records

| Place | The real game in co-op | Ours | Our file:line | Noticeable |
|---|---|---|---|---|
| `InGame::GetVictorySceneName` @0x180dd3a40, `Lose` @0x180dd6d50 | Own victory, boss victory and defeat screens | same | coop_end.rs, coop_defeat.rs | no |
| `UnityToSimulation::ContinueAction_Impl` @0x1807d5920 | Only the presser pays, everyone continues | same (COOP.md) | menus.rs:1350 | no |
| `NetworkedUnityToSimulation::EnterFreeplay_Impl` @0x1807ef560 | Freeplay once all agree | same (not waiting for gone players: on purpose) | coop_game.rs:404 | no |
| `NetworkedUnityToSimulation::Lose` @0x1807f2b20, `Win` @0x1807f60b0 | The host decides, resyncs first if needed | on purpose (ours is lockstep) | coop_game.rs | no |
| `InGame::get_CanUseSaveFile` @0x180de5d90 | No saved games in co-op but for bosses | same for normal games; boss saves missing (see next) | main.rs:3435 | no |
| `InGame::get_MapDataSaveId` @0x180de7130 (id + "C"), `HasCheckpointSaves` @0x1813ac9f0 | A co-op boss game is saved and can be continued | on purpose (no checkpoints in our game) | menus.rs:704 | yes |
| `InGame::OnVictory` @0x180dd83d0 | Co-op medals apart | same (COOP.md) | local_profile.rs:215 | no |
| `BossVictoryScreen::Open` @0x180b6b430, `BossDefeatScreen::Awake` @0x180b58de0 | Records per number of players | same | boss_records.rs:20, main.rs:9914 | no |
| `BossDefeatScreen::OpenLeaderboard` @0x180b5a180, `InGame::BossDefeated` @0x180dc4d50 | Leaderboard per number of players | on purpose (no leaderboards) | menus.rs:704 | no |
| `InGame::Lose` @0x180dd6d50 (cause of defeat) | Leaks counted up to 60 steps earlier than alone | not checked | coop_defeat.rs:131 | no |
| `CheckpointDefeatScreen::ShowPayToContinuePopup` @0x180b62780 | Too little Monkey Money: "Not enough Monkey Money!" instead of the store | on purpose (no store, no checkpoints) | docs/DEVIATIONS.md | no |
| `UnityToSimulation::DrainXp` @0x1807d8030 | Couch co-op adds up all players' XP | on purpose (couch only) | - | no |
| `PlayerStatsScreen` @0x180f60390 | Co-op pops counted apart | same | account_preview.rs:532 | no |
| `InGame::SetRichPresenceStatus` @0x180ddf720 | Steam and Discord status shows the player count | Discord: the game's wording and the count (`discord_status.rs`, our extra lines in DEVIATIONS.md), no join or code; no Steam status | - | yes |

## Not covered

- Couch-only code (ConsolePlayerMenu, CouchPlayerCash, gamepad menus): another work item.
- Lobby and matchmaking screens beyond COOP.md.
- The second condition of the Request button.
- Differences that never test co-op or an owner in code (only in scenes, prefabs or animations) can't be found this way.
- Nothing here was run or seen on screen, but for the starting cash line from the real game's log.
