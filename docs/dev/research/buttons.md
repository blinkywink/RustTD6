# Every button of BTD6 58.2's screens, beside ours

Written by `tools/ui/button_table.py` from `button_calls.py` (the game's scenes) and `press_all.py` (each of our buttons pressed in a run of its own).
341 pressed and answering, 19 pressed without an answer, 494 read in the code, 312 not in ours for the reason given, 0 not found in ours.

## MainMenuUi (main)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Button | MainMenu/Achievements | MainMenu.achievementsBtn | left out: online account and platform services |
| Button | CoOp/CoopAnim | CoOp.coopBtn, MainMenu.coopBtn | read; 10 of our 10 of this name answer |
| Button | Heroes/HeroesAnim | MainMenu.heroesBtn | read; 10 of our 10 of this name answer |
| Button | Knowledge/KnowledgeAnim | MainMenu.knowledgeBtn | read; 10 of our 10 of this name answer |
| Button | Legends/LegendsAnim | MainMenu.legendsBtn | left out: Legends and Odysseys |
| Button | Monkeys/MonkeysAnim | MainMenu.monkeysBtn | read; 10 of our 10 of this name answer |
| Button | Play/PlayAnim | MainMenu.playBtn | read; 10 of our 10 of this name answer |
| Button | Powers/PowersAnim | MainMenu.powersBtn | read; 10 of our 10 of this name answer |
| Button | MainMenu/ExitButton | ExitButton.button, MainMenu.exitBtn | read; 10 of our 10 of this name answer |
| Button | MainMenu/LoadGame | MainMenu.saveButton | read; 10 of our 10 of this name answer |
| MailboxButton | PlayerInfo/Group | MailboxButton.mailboxButton, MainMenu.mailBtn | pressed: 1 of 1 answer |
| Panel | Group/MailboxButton | - | read |
| PlayerAvatar | MainMenu/PlayerInfo | MainMenu.playerInfoBtn | pressed: 1 of 1 answer |
| Button | MainMenu/Settings | MainMenu.settingsBtn | read; 10 of our 10 of this name answer |
| Button | MainMenu/Store | MainMenu.storeBtn | read; 10 of our 10 of this name answer |
| Button | TopGroup/SocialSeasonsGoalPanel | SocialSeasonsGoalPanel.button | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| Button | MainMenu/TrophyStore | MainMenu.trophyStoreBtn | read; 10 of our 10 of this name answer |
| Button | SocialSeasonsButton | SocialSeasonsButton.button | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| Button | SweepStakesButton | SweepStakesButton.button | left out: events, seasons, teams, leaderboards (DEVIATIONS) |

## SettingsUI (settings)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Button | ButtonsBottomRight/NexusButton | NexusButton.button, SettingsScreen.nexusBtn | left out: online account and platform services |
| Button | ButtonsBottomRight/PrivacySettings | SettingsScreen.privacySettingsBtn | left out: online account and platform services |
| Button | ButtonsBottomRight/SupportTools | SettingsScreen.supportToolsBtn | read; 6 of our 6 of this name answer |
| Button | ButtonsBottomRight/TwitchButton | SettingsScreen.twitchBtn, TwitchButton.button | left out: online account and platform services |
| Button | FrontierGroup/FrontierStuck | SettingsScreen.frontierStuckBtn | left out: Legends and Odysseys |
| Button | Buttons/Accessibility | SettingsScreen.accessibilityBtn | read; 6 of our 6 of this name answer |
| Button | Buttons/BackupButton | SettingsScreen.backupBtn | read; 6 of our 6 of this name answer |
| Button | Buttons/ExtraSettingsButton | SettingsScreen.extraSettingsBtn | read; 6 of our 6 of this name answer |
| Button | Buttons/HotkeysButton | SettingsScreen.hotkeysBtn | read; 6 of our 6 of this name answer |
| Button | Buttons/LanguageButton | SettingsScreen.langBtn | read; 6 of our 6 of this name answer |
| Button | Buttons/LogoutButton | SettingsScreen.logoutBtn | read; 6 of our 6 of this name answer |
| Button | Buttons/Notifications | SettingsScreen.notificationsBtn | read; 6 of our 6 of this name answer |
| Button | Buttons/ProfileButton | SettingsScreen.profileBtn | read; 6 of our 6 of this name answer |
| ReviewButton | AddtionalSettings/Analytics | SettingsScreen.analyticsConsentReviewBtn | left out: online account and platform services |
| ReviewButton | AddtionalSettings/DataConsent | SettingsScreen.dataConsentReviewBtn | left out: online account and platform services |
| EnableCheck | AddtionalSettings/Notifications | - | read; 1 of our 1 of this name answer |
| EnableCheck | MainSettings/Jukebox | SettingsScreen.jukeBoxCheckBtn | read; 1 of our 1 of this name answer |
| JukeboxButton | MainSettings/Jukebox | SettingsScreen.jukeBoxBtn | pressed: 1 of 1 answer |
| Icon | SFX/CursorScale (+4) | .OnButtonPressed | pressed: 3 of 3 answer |
| GamepadBackButton | JewelBar/BackButton (+4) | GamepadContext.BackButtonClicked | gamepad prompt: ours has its own controller keys (controller.rs) |
| decJewelBarBtn | JewelBar/dec (+4) | GamepadSliderStep.Dec | gamepad prompt: ours has its own controller keys (controller.rs) |
| incJewelBarBtn | JewelBar/inc (+4) | GamepadSliderStep.Inc | gamepad prompt: ours has its own controller keys (controller.rs) |
| Slider | SFX/CursorScale | SettingsScreen.OnCursorScaleChanged | ours: the cursor size slider (DEVIATIONS) |
| Slider | SFX/CursorSpeed | SettingsScreen.OnCursorSpeedChanged | ours: the cursor size slider (DEVIATIONS) |
| Slider | SFX/FXBG (+1) | FXVolumeControl.OnSliderChanged | read; 3 of our 3 of this name answer |
| Slider | SFX/MusicBG | MusicVolumeControl.OnSliderChanged | read; 3 of our 3 of this name answer |
| ResetCurrentRogueCampaign | Canvas/SettingsScreen | SettingsScreen.rogueResetBtn | left out: Legends and Odysseys |
| ArrowButton | SettingsScreen/ScreenSizePanel | .ShowDropDown | later: the owner put the display picker after 1.0 |
| ListItemPrefab | ScreenSizePanel/Dropdown | .OnTickboxCheck | later: the owner put the display picker after 1.0 |
| 60fps | Dropdown/Panel | ScreenSizeDropDown.On60FpsCheck | later: the owner put the display picker after 1.0 |
| Fullscreen | Dropdown/Panel | .OnFullscreenCheck | read |
| GamepadBackButton | Dropdown/Panel | ScreenSizeDropDown.GamepadBackButton | gamepad prompt: ours has its own controller keys (controller.rs) |
| OKButton | Dropdown/Panel | .OkButton | read |
| Item | Mask/Content | .OnTickboxCheck | read |
| Item (1) | Mask/Content | .OnTickboxCheck | read |
| Item (2) | Mask/Content | .OnTickboxCheck | read |
| Item (3) | Mask/Content | .OnTickboxCheck | read |
| Item (4) | Mask/Content | .OnTickboxCheck | read |
| Item (5) | Mask/Content | .OnTickboxCheck | read |
| Item (6) | Mask/Content | .OnTickboxCheck | read |
| Item (7) | Mask/Content | .OnTickboxCheck | read |
| Item (8) | Mask/Content | .OnTickboxCheck | read |
| Button | SettingsScreen/UpdateButton | .ShowUpdateNotes | read; 6 of our 6 of this name answer |
| Back | ours: settings | - | pressed: 1 of 1 answer |

## AccessibilitySettingsUI (advanced)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Close | Canvas/AccessibilitySettings | AccessibilitySettingsUI.OkClicked | pressed: 1 of 1 answer |
| OkBtn | AccessibilitySettings/Panel | AccessibilitySettingsUI.OkClicked | pressed: 1 of 1 answer |
| HitBox | Ambient/Anim | .ToggleDoubleCash | read; 3 of our 3 of this name answer |
| Icon | AmbientMapFx/Ambient (+1) | EffectScaleControl.OnSliderToggle | read |
| HitBox | ToggleGroup/Anim | AccessibilitySettings.cashSpentCounterToggle | read; 3 of our 3 of this name answer |
| Slider | EffectsScale/FxSlider | EffectScaleControl.OnSliderChanged | read; 1 of our 1 of this name answer |
| HitBox | NumericalAbilityTimers/Anim | AccessibilitySettings.abilityTimersToggle | read; 3 of our 3 of this name answer |
| CBHighContrast | Textures/OptionsGroup | AccessibilitySettings.towerRangeAll, CBHighContrast.button | pressed: 1 of 1 answer |
| ColourBlind | Textures/OptionsGroup | AccessibilitySettings.towerRangeColorBlind, ColourBlind.button | pressed: 1 of 1 answer |
| DefaultTexture | Textures/OptionsGroup | AccessibilitySettings.towerRangeDefault, DefaultTexture.button | pressed: 0 of 1 answer (already chosen) |
| HighContrast | Textures/OptionsGroup | AccessibilitySettings.towerRangeHighContrast, HighContrast.button | pressed: 1 of 1 answer |
| HitBox | ToggleGroup/Anim | AccessibilitySettings.memoryOptimizationToggle | read; 3 of our 3 of this name answer |
| Icon | Stereo/StereoSlider | StereoScaleControl.OnSliderToggle | read |
| Slider | Stereo/StereoSlider | StereoScaleControl.OnSliderChanged | read; 1 of our 1 of this name answer |
| HitBox | TowerSnapping/Anim | AccessibilitySettings.towerPlacementSnappingToggle | read; 3 of our 3 of this name answer |
| Section0 | ours: advanced | - | pressed: 0 of 1 answer (already chosen) |
| Section1 | ours: advanced | - | pressed: 1 of 1 answer |
| Section2 | ours: advanced | - | pressed: 1 of 1 answer |
| Section3 | ours: advanced | - | pressed: 1 of 1 answer |
| Section4 | ours: advanced | - | pressed: 1 of 1 answer |
| Section5 | ours: advanced | - | pressed: 1 of 1 answer |
| Section6 | ours: advanced | - | pressed: 1 of 1 answer |
| Section7 | ours: advanced | - | pressed: 1 of 1 answer |
| Back | ours: advanced | - | pressed: 1 of 1 answer |

## HotkeysUI (hotkeys)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| RestoreBtn | Canvas/HotkeysScreen | .RestoreDefaults | pressed: 0 of 1 answer (nothing to restore) |
| Button | GameplayAdvanced/HotkeyItem (+5) | .OnUiButtonPressed | pressed: 28 of 28 answer |
| ToggleButton | Content/CollapsiblePanel | CollapsiblePanel.toggleBtn | read |
| LargeSoftwareCursorToggle | Cursor/Bg  | HotkeysScreen.largeCursorToggle | pressed: 1 of 1 answer |
| NormalCursorToggle | Cursor/Bg  | HotkeysScreen.standardCursorToggle | pressed: 1 of 1 answer |
| NormalCursorToggle (1) | Cursor/Bg  | - | ours: the cursor size slider (DEVIATIONS) |
| XLargeSoftwareCursorToggle | Cursor/Bg  | HotkeysScreen.xLargeCursorToggle | pressed: 1 of 1 answer |
| Slider | ours: hotkeys | - | pressed: 1 of 1 answer |
| Back | ours: hotkeys | - | pressed: 1 of 1 answer |

## ExtraSettingsUI (extras)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| HitBox | BigBloonsPanel/Anim (+3) | .ToggleDoubleCash | read; 7 of our 7 of this name answer |
| HitBox | DoubleCashPanel/Anim | DoubleCashPanel.toggle | read; 7 of our 7 of this name answer |
| HitBox | FastTrackPanel/Anim (+1) | . | read; 7 of our 7 of this name answer |
| Back | ours: extras | - | pressed: 1 of 1 answer |

## LanguageSelectUI (language)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| LanguageButtonPrefab | Canvas/LanguageSelectScreen | .Clicked, .CloseAndTransitionToSeq(SettingsUI), .Refresh | a row the game copies: ours copies it under a name of its own |
| English | ours: language | - | pressed: 1 of 1 answer |
| German | ours: language | - | pressed: 1 of 1 answer |
| French | ours: language | - | pressed: 1 of 1 answer |
| Spanish | ours: language | - | pressed: 1 of 1 answer |
| Spanish_LATAM | ours: language | - | pressed: 1 of 1 answer |
| Italian | ours: language | - | pressed: 1 of 1 answer |
| Portuguese_Brazil | ours: language | - | pressed: 1 of 1 answer |
| Norwegian | ours: language | - | pressed: 1 of 1 answer |
| Swedish | ours: language | - | pressed: 1 of 1 answer |
| Finnish | ours: language | - | pressed: 1 of 1 answer |
| Danish | ours: language | - | pressed: 1 of 1 answer |
| Dutch | ours: language | - | pressed: 1 of 1 answer |
| Russian | ours: language | - | pressed: 1 of 1 answer |
| Turkish | ours: language | - | pressed: 1 of 1 answer |
| Korean | ours: language | - | pressed: 1 of 1 answer |
| Japanese | ours: language | - | pressed: 1 of 1 answer |
| ChineseSimplified | ours: language | - | pressed: 1 of 1 answer |
| ChineseTraditional | ours: language | - | pressed: 1 of 1 answer |
| Polish | ours: language | - | pressed: 1 of 1 answer |
| Thai | ours: language | - | pressed: 1 of 1 answer |
| Arabic | ours: language | - | pressed: 1 of 1 answer |
| MonkeyCipher | ours: language | - | pressed: 1 of 1 answer |
| Back | ours: language | - | pressed: 1 of 1 answer |

## MapSelectUI (maps, custommaps)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| CommunityBtn | MapSelectCanvas/MapSelectScreen | MapSelectScreen.communityButton, Maps.communityButton | pressed: 1 of 1 answer |
| CommunityToggle [Future Update] | MapSelectCanvas/MapSelectScreen | MapSelectTransition.SetDifficultyIndex(5) | not shown in the game either |
| Map_1 | Maps/Map_1 | .OnClick | pressed: 2 of 2 answer |
| CoopIcon | Map_1/CoopPlayersInfo (+5) | - | no script of the game uses it |
| Map_2 | Maps/Map_2 | .OnClick | pressed: 2 of 2 answer |
| Map_3 | Maps/Map_3 | .OnClick | pressed: 2 of 2 answer |
| Map_4 | Maps/Map_4 | .OnClick | pressed: 2 of 2 answer |
| Map_5 | Maps/Map_5 | .OnClick | pressed: 2 of 2 answer |
| Map_6 | Maps/Map_6 | .OnClick | pressed: 2 of 2 answer |
| CancelButton | SearchPanel/Bg | Maps.cancelSearchButton | read |
| CollectionEventButton | Bg/EventFilterButtons | Maps.collectionEventButton | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| GoldenBloonButton | Bg/EventFilterButtons | Maps.goldenBloonButton | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| MonkeyTeamsButton | Bg/EventFilterButtons | Maps.monkeyTeamsButton | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| GamepadButton | Bg/SearchBar | Maps.searchBarButton, SearchBar.gamepadButton | read |
| AdvancedBtn | MapSelectScreen/MapDifficulties | MapSelectTransition.SetDifficultyIndex(2) | pressed: 2 of 2 answer |
| BeginnerBtn | MapSelectScreen/MapDifficulties | MapSelectTransition.SetDifficultyIndex | pressed: 2 of 2 answer |
| ExpertBtn | MapSelectScreen/MapDifficulties | MapSelectTransition.SetDifficultyIndex(3) | pressed: 2 of 2 answer |
| IntermediateBtn | MapSelectScreen/MapDifficulties | MapSelectTransition.SetDifficultyIndex(1) | pressed: 2 of 2 answer |
| DeleteButton | Background/LeftSideIcons (+5) | MapTemplate.deleteBtn | read |
| AccoladeDisplay | Background/RightSideIcons (+5) | - | read |
| FavouriteToggle | Background/SecondaryActions (+5) | MapTemplate.favouriteTgl | read |
| LikeToggle | Background/SecondaryActions (+5) | MapTemplate.likeTgl | read |
| TrophyImgTgl | Background/SecondaryActions (+5) | MapTemplate.winPercTgl, TrophyImgTgl.theToggle | read |
| AddBtn | MapTemplate/PlayButton (+5) | MapTemplate.addBtn | read |
| ContinueBtn | MapTemplate/PlayButton (+5) | PlayButton.continueBtn | read |
| PlayBtn | MapTemplate/PlayButton (+5) | PlayButton.playBtn | read |
| ReplayBtn | MapTemplate/PlayButton (+5) | PlayButton.replayBtn | read |
| Button | MapSelectScreen/PageLeftBtn | .PrevPage | read; 4 of our 4 of this name answer |
| Button | MapSelectScreen/PageRightBtn | .NextPage | read; 4 of our 4 of this name answer |
| SearchButton | MapSelectScreen/SearchBtnObject | Maps.searchButton, SearchButton.button | pressed: 2 of 2 answer |
| Pip0 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip1 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip2 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip3 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip4 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip5 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip6 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip7 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip8 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip9 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip10 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip11 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip12 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip13 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip14 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip15 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Pip16 | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Btn | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| Back | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| ModManagerButton | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| ChangeHeroButton | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| DoubleCashMode | ours: maps, custommaps | - | pressed: 1 of 1 answer |
| FastTrackMode | ours: maps, custommaps | - | pressed: 0 of 1 answer (only its tick changes: seen in the picture) |
| Mods | ours: maps, custommaps | - | pressed: 0 of 1 answer (only its tick changes: seen in the picture) |

## HeroDetailsUI (heroes)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| BuyButton | BuyHeroStoreBundleLarge/Container | HeroDetailsScreen.buyHeroStoreBundleLargeButton | left out: nothing to buy, all is unlocked |
| SwitchContextButton | HeroDetail/HeroPortraitDouble | HeroDetailsScreen.reverseDoublePortraitBtn | read |
| BuyButton | HeroSelectCosts/Buy Hero Requirements | HeroDetailsScreen.buyHeroButton | left out: nothing to buy, all is unlocked |
| Icon | Quest/QuestIcon | HeroDetailsScreen.questButton, Quest.button | read |
| SelectHero | HeroDetailsScreen/HeroSelectCosts | HeroDetailsScreen.selectButton | read |
| HeroFocusButton | HeroDetailsScreen/JewelBar | HeroDetailsScreen.gamepadHeroMode, HeroFocus.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| InfoFocusButton | HeroDetailsScreen/JewelBar | HeroDetailsScreen.gamepadInfoMode, InfoFocus.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| RogueModeButton | HeroDetailsScreen/JewelBar | HeroDetailsScreen.rogueMode, RogueMode.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| SkinFocusButton | HeroDetailsScreen/JewelBar | HeroDetailsScreen.gamepadSkinMode, HeroDetailsScreen.rightSide, SkinFocus.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| HeroBtn | SelectHero/Heroes | .OnClick | a row the game copies: ours copies it under a name of its own |
| BuyButton | BuyHeroStoreBundle/Container | HeroDetailsScreen.heroBundleBtn | left out: nothing to buy, all is unlocked |
| SkinBtn | Viewport/Content | .OnClick | read |
| RogueInstaDisplayIcon | Content/Slot1 | - | left out: Legends and Odysseys |
| RogueInstaDisplayIcon | Content/Slot2 | RogueInstaDisplayIcon.button | left out: Legends and Odysseys |
| ArtifactDisplay | Content/Slot3 | ArtifactDisplay.selectBtn | left out: Legends and Odysseys |
| AddBtn | Slot3/ArtifactDisplay | ArtifactDisplay.addBtn | read |
| RemoveBtn | Slot3/ArtifactDisplay | ArtifactDisplay.removeBtn | read |
| Button | UpgradesScrollExpand/SwapInfo | .SwapInfoClicked | pressed: 1 of 1 answer |
| Button (1) | UpgradesScrollExpand/SwapInfo | .SwapInfoClicked | read |
| UpgradePanel | Viewport/Upgrades | HeroUpgradeButton.Highlight | pressed: 0 of 1 answer (already chosen) |
| UpgradePanel (1) | Viewport/Upgrades | HeroUpgradeButton.Highlight | pressed: 1 of 1 answer |
| UpgradePanel (10) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (11) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (12) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (13) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (14) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (15) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (16) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (17) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (18) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (19) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (2) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (3) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (4) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (5) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (6) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (7) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (8) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (9) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| Hero0 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero1 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero2 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero3 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero4 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero5 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero6 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero7 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero8 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero9 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero10 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero11 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero12 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero13 | ours: heroes | - | pressed: 1 of 1 answer |
| Hero14 | ours: heroes | - | pressed: 1 of 1 answer |
| Skin0 | ours: heroes | - | pressed: 0 of 1 answer (already chosen) |
| Skin1 | ours: heroes | - | pressed: 1 of 1 answer |
| Skin2 | ours: heroes | - | pressed: 1 of 1 answer |
| Skin3 | ours: heroes | - | pressed: 1 of 1 answer |
| Back | ours: heroes | - | pressed: 1 of 1 answer |

## MonkeySelectUI (monkeys)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Button | MonkeySelectScreen/PageLeftBtn | MonkeySelectScreen.buttonLeft | read; 9 of our 9 of this name answer |
| Button | MonkeySelectScreen/PageRightBtn | MonkeySelectScreen.buttonRight | read; 9 of our 9 of this name answer |
| Magic | MonkeySelectScreen/TowerSetButtons | Magic.button | pressed: 1 of 1 answer |
| Military | MonkeySelectScreen/TowerSetButtons | Military.button | pressed: 1 of 1 answer |
| Primary | MonkeySelectScreen/TowerSetButtons | Primary.button | pressed: 1 of 1 answer |
| Support | MonkeySelectScreen/TowerSetButtons | Support.button | pressed: 1 of 1 answer |
| Button | BottomRow/Monkey_5 (+7) | .OnClick | read; 9 of our 9 of this name answer |
| Back | ours: monkeys | - | pressed: 1 of 1 answer |

## DifficultySelectUI (difficulty)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Continue | DifficultySelectScreen/ContinueSavedGame | .ContinueClicked | read |
| Replay | DifficultySelectScreen/ContinueSavedGame | ContinueGamePanel.ReplayClicked | read |
| Button | Difficulties/Easy | .OnEasyClicked | read; 3 of our 3 of this name answer |
| Button | Difficulties/Hard | .OnHardClicked | read; 3 of our 3 of this name answer |
| Button | Difficulties/Medium | .OnMediumClicked | read; 3 of our 3 of this name answer |
| FriendsButton | DifficultySelectCanvas/DifficultySelectScreen | - | read |
| Back | ours: difficulty | - | pressed: 1 of 1 answer |
| ModManagerButton | ours: difficulty | - | pressed: 1 of 1 answer |
| ChangeHeroButton | ours: difficulty | - | pressed: 1 of 1 answer |
| DoubleCashMode | ours: difficulty | - | pressed: 1 of 1 answer |
| FastTrackMode | ours: difficulty | - | pressed: 1 of 1 answer |
| Mods | ours: difficulty | - | pressed: 1 of 1 answer |

## ModeSelectUI (modes, modes_hard)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Deflation | ModeSelectScreen/EasyModes | .ButtonClicked | read |
| PrimaryOnly | ModeSelectScreen/EasyModes | .ButtonClicked | read |
| Sandbox | ModeSelectScreen/EasyModes (+2) | .ButtonClicked | pressed: 2 of 2 answer |
| Standard | ModeSelectScreen/EasyModes (+2) | .ButtonClicked | pressed: 2 of 2 answer |
| AlternateBloonsRounds | ModeSelectScreen/HardModes | .ButtonClicked | pressed: 1 of 1 answer |
| Clicks | ModeSelectScreen/HardModes | .ButtonClicked | pressed: 1 of 1 answer |
| DoubleHpMoabs | ModeSelectScreen/HardModes | .ButtonClicked | pressed: 1 of 1 answer |
| HalfCash | ModeSelectScreen/HardModes | .ButtonClicked | pressed: 1 of 1 answer |
| Impoppable | ModeSelectScreen/HardModes | .ButtonClicked | pressed: 1 of 1 answer |
| MagicOnly | ModeSelectScreen/HardModes | .ButtonClicked | pressed: 1 of 1 answer |
| Apopalypse | ModeSelectScreen/MediumModes | .ButtonClicked | pressed: 1 of 1 answer |
| MilitaryOnly | ModeSelectScreen/MediumModes | .ButtonClicked | pressed: 1 of 1 answer |
| Reverse | ModeSelectScreen/MediumModes | .ButtonClicked | pressed: 1 of 1 answer |
| Back | ours: modes, modes_hard | - | pressed: 1 of 1 answer |
| ModManagerButton | ours: modes, modes_hard | - | pressed: 1 of 1 answer |
| ChangeHeroButton | ours: modes, modes_hard | - | pressed: 1 of 1 answer |
| DoubleCashMode | ours: modes, modes_hard | - | pressed: 1 of 1 answer |
| FastTrackMode | ours: modes, modes_hard | - | pressed: 1 of 1 answer |
| Mods | ours: modes, modes_hard | - | pressed: 1 of 1 answer |

## KnowledgeMainUI (knowledge)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Button | Buttons/HeroesBtn | .OpenPage(4) | read; 6 of our 6 of this name answer |
| Button | Buttons/MagicBtn | .OpenPage(2) | read; 6 of our 6 of this name answer |
| Button | Buttons/MilitaryBtn | .OpenPage(1) | read; 6 of our 6 of this name answer |
| Button | Buttons/PowersBtn | .OpenPage(5) | read; 6 of our 6 of this name answer |
| Button | Buttons/PrimaryBtn | .OpenPage | read; 6 of our 6 of this name answer |
| Button | Buttons/SupportBtn | .OpenPage(3) | read; 6 of our 6 of this name answer |
| OnOffHitBox | EnableDisableAllMK/MKOnOffToggle | KnowledgeMain.DisableToggleValueChanged | pressed: 1 of 1 answer |
| StoreButtonFakeBtn | KnowledgeMain/JewelBar | KnowledgeMain.storeButtonsBtn, StoreButtons.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| Button | LevelLockInfo/StoreBanner | .AutoLevelUpPurchased | left out: nothing to buy, all is unlocked |
| Button | KnowledgeMain/RespecAllMK | .PurchaseHero | left out: nothing to buy, all is unlocked |
| Back | ours: knowledge | - | pressed: 1 of 1 answer |

## KnowledgeSkillTreeUI (knowledge_tree)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| StoreButtonsFakeBtn | KnowledgeSkillTree/JewelBar | KnowledgeSkillTree.storeButtonsBtn, StoreButtons.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| ScrollingObject | Pages/Page1 (+5) | - | pressed: 0 of 1 answer (gamepad prompt) |
| Icon | 4And4/KnowledgeTreeBtn (+145) | KnowledgeTreeBtn.button | pressed: 32 of 32 answer |
| AddPointButton | Panel/LayoutGroup | KnowledgeSkillTree.selectedPanelAddPointsBtn | read |
| EnableCheck | Panel/LayoutGroup | KnowledgeSkillTree.enableButton | read |
| SkillIcon | SelectedPanel/Panel | - | read |
| Button | TitleBox/PageLeftBtn | KnowledgeSkillTree.pageLeftBtn | read; 2 of our 2 of this name answer |
| Button | TitleBox/PageRightBtn | KnowledgeSkillTree.pageRightBtn | read; 2 of our 2 of this name answer |
| Back | ours: knowledge_tree | - | pressed: 1 of 1 answer |

## PowersSelectUI (powers)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| BuyInstaMonkeysButton | InstaTowerScreen/BuyInstaObj | BuyInstaMonkeysButton.button, InstaTowerScreen.buyInstasBtn | left out: nothing to buy, all is unlocked |
| CollectionViewToggle | Canvas/InstaTowerScreen | CollectionViewToggle.toggle, InstaTowerScreen.collectionViewToggle | read |
| InstaMonkeyCollectionPrefab | InstaTowerScreen/Selections | - | read |
| InstaMonkeyCollectionSiloutte | InstaTowerScreen/Selections | - | read |
| InstaMonkeyTypePrefab | InstaTowerScreen/Selections | InstaMonkeyTypePrefab.selectButton | read |
| Button | SubTitleBox/PageLeftBtn | InstaTowerScreen.arrowLeftBtn | read |
| Button | SubTitleBox/PageRightBtn | InstaTowerScreen.arrowRightBtn | read |
| FakeToggleTopTabBtn | PowersSelectScreen/JewelBar | PowersSelectScreen.toggleModeBtn, ToggleTopTabBtn.button | pressed: 1 of 1 answer |
| Close | PowersSelectScreen/PowersInfoPopup | - | read |
| ScrollFakeBtn | PowersInfoPopup/JewelBar | Scroll.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| OKButton | PowersInfoPopup/Panel | - | read |
| BaseUpgrade | Panel/Upgrades | PowersSelectScreen.baseUpgrade | left out: Power Pros |
| PowerProUpgrade001 | Upgrades/TiersLayout | PowersSelectScreen.path3UpgradeButtons[] | left out: Power Pros |
| PowerProUpgrade002 | Upgrades/TiersLayout | PowersSelectScreen.path3UpgradeButtons[] | left out: Power Pros |
| PowerProUpgrade003 | Upgrades/TiersLayout | PowersSelectScreen.path3UpgradeButtons[] | left out: Power Pros |
| PowerProUpgrade010 | Upgrades/TiersLayout | PowersSelectScreen.path2UpgradeButtons[] | left out: Power Pros |
| PowerProUpgrade020 | Upgrades/TiersLayout | PowersSelectScreen.path2UpgradeButtons[] | left out: Power Pros |
| PowerProUpgrade030 | Upgrades/TiersLayout | PowersSelectScreen.path2UpgradeButtons[] | left out: Power Pros |
| PowerProUpgrade100 | Upgrades/TiersLayout | PowersSelectScreen.path1UpgradeButtons[] | left out: Power Pros |
| PowerProUpgrade200 | Upgrades/TiersLayout | PowersSelectScreen.path1UpgradeButtons[] | left out: Power Pros |
| PowerProUpgrade300 | Upgrades/TiersLayout | PowersSelectScreen.path1UpgradeButtons[] | left out: Power Pros |
| BuyButton | SafeArea/IapPackButton | IapPackButton.iapBannerButton | left out: nothing to buy, all is unlocked |
| AllTab | ScrollGroup/Tabs | PowersSelectScreen.allFilterToggle | pressed: 1 of 1 answer |
| PrevTabBtn | Tabs/AllTab | PowersSelectScreen.prevTabBtn | pressed: 1 of 1 answer |
| Powers | ScrollGroup/Tabs | PowersSelectScreen.powerFilterToggle | pressed: 1 of 1 answer |
| Pro | ScrollGroup/Tabs | PowersSelectScreen.powerProFilterToggle | pressed: 1 of 1 answer |
| NextTabBtn | Tabs/Pro | PowersSelectScreen.nextTabBtn | pressed: 1 of 1 answer |
| PowerPurchaseButton | Viewport/Powers | PowerPurchaseButton.toggle | read |
| AddButton | SideInfo/Info | GamepadButton.button, PowersSelectScreen.purchaseButton | pressed: 1 of 1 answer |
| IapStoreButton | SideInfo/Info | PowersSelectScreen.storeButton | read |
| Button | Info/ProLockedMessage | PowersSelectScreen.proTooltipButton | read |
| Button | Info/ProUnlockRegular | PowersSelectScreen.shortTooltipButton | read |
| ProUpgradesButton | SideInfo/Info | PowersSelectScreen.proUpgradesButton, Upgrade.button | read |
| InfoBtn | SafeArea/TopInfo | InfoBtn.button | pressed: 1 of 1 answer |
| InstaTowerMenuBtn | Canvas/TopTabs | - | pressed: 1 of 1 answer |
| PowersTitle | Canvas/TopTabs | - | pressed: 1 of 1 answer |
| Power0 | ours: powers | - | pressed: 1 of 1 answer |
| Power1 | ours: powers | - | pressed: 1 of 1 answer |
| Power2 | ours: powers | - | pressed: 1 of 1 answer |
| Power3 | ours: powers | - | pressed: 1 of 1 answer |
| Power4 | ours: powers | - | pressed: 1 of 1 answer |
| Power5 | ours: powers | - | pressed: 1 of 1 answer |
| Power6 | ours: powers | - | pressed: 1 of 1 answer |
| Power7 | ours: powers | - | pressed: 1 of 1 answer |
| Power8 | ours: powers | - | pressed: 1 of 1 answer |
| Power9 | ours: powers | - | pressed: 1 of 1 answer |
| Power10 | ours: powers | - | pressed: 1 of 1 answer |
| Power11 | ours: powers | - | pressed: 1 of 1 answer |
| Power12 | ours: powers | - | pressed: 1 of 1 answer |
| Power13 | ours: powers | - | pressed: 1 of 1 answer |
| Power14 | ours: powers | - | pressed: 1 of 1 answer |
| Power15 | ours: powers | - | pressed: 1 of 1 answer |
| Power16 | ours: powers | - | pressed: 1 of 1 answer |
| Power17 | ours: powers | - | pressed: 1 of 1 answer |
| Power18 | ours: powers | - | pressed: 1 of 1 answer |
| Power19 | ours: powers | - | pressed: 1 of 1 answer |
| Back | ours: powers | - | pressed: 1 of 1 answer |

## StoreUI (store)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Button | ButtonLayout/NexusButtonContainer | NexusButtonContainer.button, StoreScreen.nexusButton | read |
| InstaStore | StoreScreen/FilterTabs | StoreScreen.instaStoreBtn | left out: nothing to buy, all is unlocked |
| TabHeroesAndMonkeys | StoreScreen/FilterTabs | StoreScreen.heroesMonkeysTab | read |
| TabLegends | StoreScreen/FilterTabs | StoreScreen.legendsTab | read |
| TabModesAndMore | StoreScreen/FilterTabs | StoreScreen.modesTab | read |
| TabMonkeyMoney | StoreScreen/FilterTabs | StoreScreen.monkeyMoneyTab | read |
| TabPopular | StoreScreen/FilterTabs | StoreScreen.popularTab | read |
| RestoreButton | StoreScreen/TopInfo | .RestorePurchases | left out: nothing to buy, all is unlocked |
| Buy | LegendExtraLargeProductPanel/BuyGroup | LegendExtraLargeProductPanel.button | left out: Legends and Odysseys |
| PopupButton | LegendExtraLargeProductPanel | LegendExtraLargeProductPanel.buyButtonArea | left out: Legends and Odysseys |
| Buy | LegendLargeProductPanel/BuyGroup | LegendLargeProductPanel.button | left out: Legends and Odysseys |
| PopupButton | LegendLargeProductPanel | LegendLargeProductPanel.buyButtonArea | left out: Legends and Odysseys |
| Buy | ProductTemplateLarge/BuyGroup | ProductTemplateLarge.button | a row the game copies: ours copies it under a name of its own |
| PopupButton | ProductTemplateLarge | ProductTemplateLarge.buyButtonArea | a row the game copies: ours copies it under a name of its own |
| Buy | ProductTemplateSmall/BuyGroup | ProductTemplateSmall.button | a row the game copies: ours copies it under a name of its own |
| PopupButton | ProductTemplateSmall | ProductTemplateSmall.buyButtonArea | a row the game copies: ours copies it under a name of its own |

## TrophyStoreUI (trophy_store)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| AddButton | Container/BottomInfo | TrophyStoreScreen.purchaseButton | read |
| EnableCheck | BottomInfo/PurchasedGroup | TrophyStoreScreen.enableButton | read |
| FavouriteCheck | BottomInfo/PurchasedGroup | TrophyStoreScreen.favoriteButton | read |
| QuestButton | Container/BottomInfo | TrophyStoreScreen.questButton | read |
| NextSubTabBtn | Container/Panel | TrophyStoreScreen.nextSubTabBtn | pressed: 0 of 1 answer (gamepad prompt) |
| NextTabBtn | Container/Panel | TrophyStoreScreen.nextTabBtn | pressed: 0 of 1 answer (gamepad prompt) |
| PrevSubTabBtn | Container/Panel | TrophyStoreScreen.prevSubTabBtn | pressed: 0 of 1 answer (gamepad prompt) |
| PrevTabBtn | Container/Panel | TrophyStoreScreen.prevTabBtn | pressed: 0 of 1 answer (gamepad prompt) |
| RandomToggle | Scroll/LayoutGroup | TrophyStoreScreen.randomizeButton | read |
| All | TrophyStoreBg/Tabs | TrophyStoreScreen.inventoryTab | read |
| Bloons | TrophyStoreBg/Tabs | TrophyStoreScreen.OnSelectTab(bloons) | pressed: 1 of 1 answer |
| Co-Op | TrophyStoreBg/Tabs | TrophyStoreScreen.coopTab | pressed: 1 of 1 answer |
| Favourites | TrophyStoreBg/Tabs | TrophyStoreScreen.favoritesTab | pressed: 1 of 1 answer |
| Featured | TrophyStoreBg/Tabs | TrophyStoreScreen.featuredTab | pressed: 0 of 1 answer (already chosen) |
| GameAndUI | TrophyStoreBg/Tabs | TrophyStoreScreen.gameuiTab | pressed: 1 of 1 answer |
| Heroes | TrophyStoreBg/Tabs | TrophyStoreScreen.heroesTab | pressed: 1 of 1 answer |
| Monkeys | TrophyStoreBg/Tabs | TrophyStoreScreen.monkeysTab | pressed: 1 of 1 answer |
| InfoButton | TopInfo/InfoButton | InfoButton.button, TrophyStoreScreen.infoButton | pressed: 1 of 1 answer |
| InventoryTab | TopInfo/TopTabs | TrophyStoreScreen.inventoryToggle | pressed: 1 of 1 answer |
| TrophyStoreTab | TopInfo/TopTabs | TrophyStoreScreen.trophyStoreToggle | pressed: 0 of 1 answer (already chosen) |
| FakeToggleTopTabButton | TrophyStoreScreen/JewelBar | ToggleTopTabButton.button, TrophyStoreScreen.toggleModeBtn | gamepad prompt: ours has its own controller keys (controller.rs) |
| FakeToggle | JewelBar/FavouriteToggle | FavouriteToggle.toggle | pressed: 0 of 1 answer (gamepad prompt) |
| SubFilterButtonPrefab |  | SubFilterButtonPrefab.toggle | a row the game copies: ours copies it under a name of its own |
| TrophyStoreItem |  | TrophyStoreItem.button | a row the game copies: ours copies it under a name of its own |
| Icon | QuestIcon/Scale | - | read |
| FavouriteToggle | TrophyStoreItem/Purchased | TrophyStoreItem.favoriteToggle | read |
| Back | ours: trophy_store | - | pressed: 1 of 1 answer |

## PlayerStatsUI (profile)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| ContextSwitchButton | PlayerStatsScreen/JewelBar | ContextSwitch.button, PlayerStatsScreen.gamepadToggleContextBtn | read |
| Bg | PlayerStatsScreen/SettingsMenu (+1) | - | read |
| Buy | SettingsMenu/Panel | PlayerStatsScreen.buyBtn | read |
| Cancel | SettingsMenu/Panel | PlayerStatsScreen.cancelBtn | read |
| Confirm | SettingsMenu/Panel | PlayerStatsScreen.okBtn | read |
| GoBtn | SettingsMenu/Panel | PlayerStatsScreen.goBtn | read |
| IapBuy | SettingsMenu/Panel | PlayerStatsScreen.buyIAPbtn | read |
| Quest | SettingsMenu/Panel | PlayerStatsScreen.questBtn | read |
| Remove | SettingsMenu/Panel | PlayerStatsScreen.removeButton | read |
| Avatars | Panel/Tabs | PlayerStatsScreen.avatarsTab, ToggleJewel.toggle | read |
| Banners | Panel/Tabs | PlayerStatsScreen.bannersTab, ToggleJewel.toggle | read |
| AccoladeReceivedDisplay | Layout/AccoladesRecievedBtn | AccoladesRecievedBtn.displayPopupButton | left out: online account and platform services |
| AccoladeDisplayPopup | Panel/AccoladesGroup (+1) | - | left out: online account and platform services |
| AccoladeSentDisplay | Layout/AccoladesSentBtn | AccoladesSentBtn.displayPopupButton | left out: online account and platform services |
| Toggle | Accolades/PrivatePublicCheck (+1) | .Select | pressed: 6 of 7 answer |
| OpenPurchaseNamedMonkeysBtn | Stats/NamedMonkeysMenu | PlayerStatsScreen.namedMonkeyBannerBtn | read |
| NamedMonkeyPanel | Content/Option | .Select | pressed: 10 of 10 answer |
| RenameMonkeyBtn | Stats/NamedMonkeysMenu | PlayerStatsScreen.renameMonkeyBtn, RenameMonkeyBtn.button | read |
| FollowBtn | Stats/Others | PlayerStatsScreen.followBtn | read |
| InviteFriendBtn | Stats/Others | PlayerStatsScreen.inviteFriendBtn | read |
| NonInteractableBtn | Others/InviteFriendBtn | InviteFriendBtn.nonInteractableButton | left out: online account and platform services |
| InviteToTeamBtn | Stats/Others | PlayerStatsScreen.inviteToTeamBtn | read |
| NonInteractableBtn | Others/InviteToTeamBtn | InviteToTeamBtn.nonInteractableButton | left out: online account and platform services |
| Item | Viewport/Content | - | read |
| HideStatusToggle | Own/OnlineStatus | LinkFriendsScreen.OnToggleYourFriendCodeVisibility | left out: online account and platform services |
| PublicSwapButton | Stats/Own | .OnClickPreviewPublic | pressed: 1 of 1 answer |
| SettingsBtn | Stats/Own | PlayerStatsScreen.settingsBtn | read; 2 of our 2 of this name answer |
| BannerSettingsBtn | Stats/TopInfo | PlayerStatsScreen.bannerButton | pressed: 1 of 1 answer |
| SettingsBtn | TopInfo/PlayerAvatar | PlayerStatsScreen.avatarSettingsBtn | read; 2 of our 2 of this name answer |
| ShowXBoxGamercardBtn | Stats/Xbox | PlayerStatsScreen.showXBoxGamercardButton | left out: online account and platform services |
| XboxReportBtn | Stats/Xbox | PlayerStatsScreen.xboxReportBtn | left out: online account and platform services |
| AvatarItem |  | AvatarItem.activeTgl | a row the game copies: ours copies it under a name of its own |
| IapStoreLock | AvatarItem (+1) | - | read |
| TrophyStoreCost | AvatarItem (+1) | - | read |
| BannerItem |  | BannerItem.activeTgl | a row the game copies: ours copies it under a name of its own |
| TeamBannerItem |  | TeamBannerItem.activeTgl | a row the game copies: ours copies it under a name of its own |
| StatCategoryDropdown | ours: profile | - | pressed: 0 of 1 answer (one category left (DEVIATIONS)) |
| Back | ours: profile | - | pressed: 1 of 1 answer |

## JukeboxUI (jukebox)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| AddAllBtn | AvailableTracks/AddAllBtn | AddAllBtn.button, JukeboxScreen.addAllBtn | pressed: 2 of 2 answer |
| Icon | EditTrack/EditDownBtn | EditDownBtn.button, JukeboxScreen.moveTrackDownBtn | read |
| Icon | EditTrack/EditUpBtn | EditUpBtn.button, JukeboxScreen.moveTrackUpBtn | read |
| RemoveAllBtn | Playlist/RemoveAllBtn | JukeboxScreen.removeAllBtn, RemoveAllBtn.button | pressed: 1 of 1 answer |
| NextTrack | JukeboxScreen/TrackPlayer | JukeboxScreen.nextTrackBtn | pressed: 1 of 1 answer |
| PlayButton | JukeboxScreen/TrackPlayer | JukeboxScreen.previewBtn, PlayButton.button | pressed: 1 of 1 answer |
| PreviousTrack | JukeboxScreen/TrackPlayer | JukeboxScreen.prevTrackBtn | pressed: 1 of 1 answer |
| AddButton | TrackItem | TrackItem.addBtn | pressed: 8 of 8 answer |
| RemoveButton | TrackItem | TrackItem.minusBtn | read |
| BtnOnject | TrackItem/SelectTrackButton | TrackItem.selectTrackBtn | pressed: 8 of 8 answer |
| TrackIcon | TrackItem | - | pressed: 7 of 7 answer |
| TrophyLockBtn | TrackItem | TrackItem.trophyStoreBtn | read |
| Track0 | ours: jukebox | - | pressed: 1 of 1 answer |
| Track1 | ours: jukebox | - | pressed: 1 of 1 answer |
| Track2 | ours: jukebox | - | pressed: 1 of 1 answer |
| Track3 | ours: jukebox | - | pressed: 1 of 1 answer |
| Track4 | ours: jukebox | - | pressed: 1 of 1 answer |
| Track5 | ours: jukebox | - | pressed: 1 of 1 answer |
| Track6 | ours: jukebox | - | pressed: 1 of 1 answer |
| Track7 | ours: jukebox | - | pressed: 1 of 1 answer |
| Back | ours: jukebox | - | pressed: 1 of 1 answer |

## MailboxUI (mailbox)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| BinToggle | Mailbox/Container | Mailbox.deleteToggle | shows the bins on read letters (unit tests) |
| Button | Container/CodeRedeemButton | Mailbox.giftCodeRedemptionBtn | read |
| HideDeleteBtn | Mailbox/Container | - | read |
| Image | Container/HideDeleteBtn (+1) | - | read |
| BinBtn | LetterTemplate_Discord/MailActionContainer | LetterTemplate_Discord.binButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| ClaimBtn | ClaimButtonContainer/Claim | LetterTemplate_Discord.claimButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| OpenBtn | OpenButtonContainer/Open | LetterTemplate_Discord.openButton, LetterTemplate_Discord.visibleOpenButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| PanelButton | Content/LetterTemplate_Discord | LetterTemplate_Discord.invisibleOpenButton, LetterTemplate_Discord.panelButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| BinBtn | LetterTemplate_Event/MailActionContainer | LetterTemplate_Event.binButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| OpenBtn | OpenButtonContainer/View | LetterTemplate_Event.visibleOpenButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| PanelButton | Content/LetterTemplate_Event | LetterTemplate_Event.invisibleOpenButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| BinBtn | LetterTemplate_Generic/MailActionContainer | LetterTemplate_Generic.binButton | our letters (mailbox_ui.rs; unit tests) |
| OpenBtn | OpenButtonContainer/Open | LetterTemplate_Generic.visibleOpenButton | our letters (mailbox_ui.rs; unit tests) |
| PanelButton | Content/LetterTemplate_Generic | LetterTemplate_Generic.invisibleOpenButton | our letters (mailbox_ui.rs; unit tests) |
| BinBtn | LetterTemplate_Gift/MailActionContainer | LetterTemplate_Gift.binButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| ClaimBtn | ClaimButtonContainer/Claim | LetterTemplate_Gift.claimButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| OpenBtn | OpenButtonContainer/Open | LetterTemplate_Gift.openButton, LetterTemplate_Gift.visibleOpenButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| PanelButton | Content/LetterTemplate_Gift | LetterTemplate_Gift.invisibleOpenButton, LetterTemplate_Gift.panelButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| BinBtn | LetterTemplate_NK/MailActionContainer | LetterTemplate_NK.binButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| OpenBtn | OpenButtonContainer/View | LetterTemplate_NK.visibleOpenButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| PanelButton | Content/LetterTemplate_NK | LetterTemplate_NK.invisibleOpenButton | left out: our letters are generic or patch notes (DEVIATIONS) |
| BinBtn | LetterTemplate_PatchNotes/MailActionContainer | LetterTemplate_PatchNotes.binButton | our letters (mailbox_ui.rs; unit tests) |
| OpenBtn | OpenButtonContainer/View | LetterTemplate_PatchNotes.visibleOpenButton | our letters (mailbox_ui.rs; unit tests) |
| PanelButton | Content/LetterTemplate_PatchNotes | LetterTemplate_PatchNotes.invisibleOpenButton | our letters (mailbox_ui.rs; unit tests) |
| BinBtn | LetterTemplate_SocialSeason/MailActionContainer | LetterTemplate_SocialSeason.binButton | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| OpenBtn | OpenButtonContainer/View | LetterTemplate_SocialSeason.visibleOpenButton | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| PanelButton | Content/LetterTemplate_SocialSeason | LetterTemplate_SocialSeason.invisibleOpenButton | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| BinBtn | LetterTemplate_Sweepstakes/MailActionContainer | LetterTemplate_Sweepstakes.binButton | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| OpenBtn | OpenButtonContainer/Open | LetterTemplate_Sweepstakes.visibleOpenButton | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| PanelButton | Content/LetterTemplate_Sweepstakes | LetterTemplate_Sweepstakes.invisibleOpenButton | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| BinBtn | LetterTemplate_WebStore/MailActionContainer | LetterTemplate_WebStore.binButton | left out: nothing to buy, all is unlocked |
| ClaimBtn | ClaimButtonContainer/Claim | LetterTemplate_WebStore.claimButton | left out: nothing to buy, all is unlocked |
| OpenBtn | OpenButtonContainer/Open | LetterTemplate_WebStore.openButton, LetterTemplate_WebStore.visibleOpenButton | left out: nothing to buy, all is unlocked |
| PanelButton | Content/LetterTemplate_WebStore | LetterTemplate_WebStore.invisibleOpenButton, LetterTemplate_WebStore.panelButton | left out: nothing to buy, all is unlocked |
| ShowDeleteBtn | Mailbox/Container | - | read |
| FakeButton | JewelBar/Scroll | Scroll.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| Back | ours: mailbox | - | pressed: 1 of 1 answer |

## BossEventUI (boss_event)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Close | BossEventScreen/BossChallenegeInfoPopup | BossEventScreen.challengeInfoBackgroundCloseBtn | read |
| OKButton | BossChallenegeInfoPopup/Panel | BossEventScreen.challengeInfoOkBtn | read |
| Bg | BossEventScreen/BossChallengeMapSelect | - | read |
| HideDefeated  | BossChallengeMapSelect/BottomBar | BossChallengeMapSelect.filterDefeatedBtn, HideDefeated.toggle | read |
| AdvancedBtn | BottomBar/MapDifficulties | BossChallengeMapSelect.advancedTog, BossChallengeMapSelect.difficultyToggles[] | read |
| BeginnerBtn | BottomBar/MapDifficulties | BossChallengeMapSelect.beginnerTog, BossChallengeMapSelect.difficultyToggles[] | read |
| ExpertBtn | BottomBar/MapDifficulties | BossChallengeMapSelect.difficultyToggles[], BossChallengeMapSelect.expertTog | read |
| IntermediateBtn | BottomBar/MapDifficulties | BossChallengeMapSelect.difficultyToggles[], BossChallengeMapSelect.intermedTog | read |
| NextDifficultyBtn | BossChallengeMapSelect/BottomBar | MapSelectPanel.IncreaseDifficulty | read |
| PrevDifficultyBtn | BossChallengeMapSelect/BottomBar | MapSelectPanel.DecreaseDifficulty | read |
| MapDisplayPrefab | BossEventScreen/BossChallengeMapSelect | MapDisplayPrefab.button | read |
| ContinueBtn | BottomBar2/Buttons | BossEventScreen.loadBossChallenge | read |
| StartBossChallengeBtn | BottomBar2/Buttons | BossEventScreen.startBossChallenge | pressed: 1 of 1 answer |
| ChangeBossBtn | BottomBar2/ChangeBossObject | BossEventScreen.selectBoss | pressed: 1 of 1 answer |
| CoopBtn | BossChallengeMode/Coop | BossEventScreen.coopBossChallengeBtn | read; 1 of our 1 of this name answer |
| CoopBtn | BossChallengeMode/CouchCoop | BossEventScreen.couchBossChallengeBtn | left out: several players on one computer |
| SaveBtn | BossChallengeMode/CurrentSave | BossEventScreen.savedGameBtn | read |
| BCRankedMode | BossChallengeMode/RightPanel | BossEventScreen.recordsToggle | pressed: 1 of 1 answer |
| MapButton | RightPanel/Map | BossEventScreen.selectMapBtn | pressed: 1 of 1 answer |
| Item | Viewport/Content | - | read |
| GameTime | RecordToggles/DisplayGroup | BossEventScreen.gameTimeTog | read |
| LeastCash | RecordToggles/DisplayGroup | BossEventScreen.leastCashTog | read |
| LeastTiers | RecordToggles/DisplayGroup | BossEventScreen.leastTiersTog | read |
| ChallengeBtn | BossEventScreen/BossModeButtons | BossEventScreen.bossChallengeBtn | read |
| EventButton | BossEventScreen/BossModeButtons | BossEventScreen.bossEventBtn | read; 0 of our 1 of this name answer |
| Close | BossEventScreen/BossSelectPanel | BossSelectPanel.closeButton | read |
| EventButton | BossSelectPanel/Panel | BossSelectPanel.goToEventBtn | read; 0 of our 1 of this name answer |
| OKButton | BossSelectPanel/Panel | BossEventScreen.selectBossOkBtn, BossSelectPanel.okButton | read |
| BossButton | Mask/Content | BossButton.button | read |
| Elite | BottomBar/DifficultyTabs | BossEventScreen.eliteTog | pressed: 1 of 1 answer |
| Normal | BottomBar/DifficultyTabs | BossEventScreen.normalTog | pressed: 0 of 1 answer (already chosen) |
| Leaderboards | BossEventScreen/BottomBar | BossEventScreen.leaderboardBtn | left out: ranked bosses and leaderboards (DEVIATIONS); hidden since 2026-12-31 |
| RankedMode | BossEventScreen/BottomBar | BossEventScreen.rankedToggle | left out: ranked bosses and leaderboards (DEVIATIONS); hidden since 2026-12-31 |
| StartBossEventBtn | BossEventScreen/BottomBar | BossEventScreen.startBossEventBtn | read |
| DoubleCashMode | BossEventScreen/ExtraSettings | ExtraSettings.doubleCashToggle | pressed: 1 of 1 answer |
| FastTrackMode | BossEventScreen/ExtraSettings | ExtraSettings.fastTrackToggle | pressed: 1 of 1 answer |
| SocialSeasonPerks | BossEventScreen/ExtraSettings | ExtraSettings.socialPerksToggle | read |
| Close | BossEventScreen/FirstTimeInfoPopup | BossEventScreen.bossInfoBackgroundCloseBtn | read |
| OKButton | FirstTimeInfoPopup/Panel | BossEventScreen.bossInfoOkBtn | read |
| IntroPanelButton | BossEventScreen/TopInfo | BossEventScreen.bossInfoOpenBtn | read |
| IntroPanelButtonChallenge | BossEventScreen/TopInfo | BossEventScreen.bossChallengeInfoOpenBtn, Info.button | pressed: 1 of 1 answer |
| Back | ours: boss_event | - | pressed: 1 of 1 answer |
| ChangeHeroButton | ours: boss_event | - | pressed: 1 of 1 answer |

## BossEventPlayUI (boss_play)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| InvisibleBackBtn | Canvas/BossEventPlayScreen | BossEventPlayScreen.backgroundCloseBtn | pressed: 1 of 1 answer |
| ContinueBtn | Panel/Buttons | BossEventPlayScreen.continueBtn | read |
| CoopBtn | Panel/Buttons | BossEventPlayScreen.coopBtn | pressed: 1 of 1 answer |
| CouchCoopBtn | Panel/Buttons | BossEventPlayScreen.couchBtn | read |
| PlayBtn | Panel/Buttons | BossEventPlayScreen.playBtn | pressed: 1 of 1 answer |
| RulesButton | Panel/ChallengeRules | .ShowChallengeRules | pressed: 1 of 1 answer |
| Back | ours: boss_play | - | pressed: 1 of 1 answer |
| ChangeHeroButton | ours: boss_play | - | pressed: 1 of 1 answer |
| IntroPanelButtonChallenge | ours: boss_play | - | pressed: 1 of 1 answer |

## ChallengeRulesUI (boss_rules, boss_elite_rules)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| ClickBlock | Canvas/ChallengeRulesScreen | .OnClose | read |
| RulesModDetailsTemplate | ChallengeRulesScreen/Content | - | read |
| AnyHeroPrefab | TowerContainer/TowerContent | - | read |
| TowerPrefab | TowerContainer/TowerContent | - | read |
| ToggleContextBtn | ChallengeRulesScreen/JewelBar | ChallengeRulesScreen.toggleBtn, ToggleContext.button | pressed: 1 of 2 answer |
| Back | ours: boss_rules, boss_elite_rules | - | pressed: 1 of 1 answer |

## ChallengeEditor (custommatch)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Bg | ChallengeEditor/ChallengeMapSelect (+1) | - | read |
| HideDefeated  | ChallengeMapSelect/BottomBar | ChallengeMapSelect.filterDefeatedBtn | read |
| AdvancedBtn | BottomBar/MapDifficulties | ChallengeMapSelect.advancedTog, ChallengeMapSelect.difficultyToggles[] | read |
| BeginnerBtn | BottomBar/MapDifficulties | ChallengeMapSelect.beginnerTog, ChallengeMapSelect.difficultyToggles[] | read |
| ExpertBtn | BottomBar/MapDifficulties | ChallengeMapSelect.difficultyToggles[], ChallengeMapSelect.expertTog | read |
| IntermediateBtn | BottomBar/MapDifficulties | ChallengeMapSelect.difficultyToggles[], ChallengeMapSelect.intermedTog | read |
| NextDifficultyBtn | ChallengeMapSelect/BottomBar | MapSelectPanel.IncreaseDifficulty | read |
| PrevDifficultyBtn | ChallengeMapSelect/BottomBar | MapSelectPanel.DecreaseDifficulty | read |
| MapDisplayPrefab | ChallengeEditor/ChallengeMapSelect | MapDisplayPrefab.button | a row the game copies: ours copies it under a name of its own |
| Bg | ChallengeEditor/ChallengeModifierSettings | ChallengeModifierSettings.bgClose | read |
| RemoveBtn | Content/InfoPanel | ChallengeModifierSettings.removeAllButton, RemoveAll.button | read |
| AddBtn | ExcludedSlots/CamoToggle | CamoToggle.includeToggle, ToggleJewel.toggle | read |
| BG | ExcludedSlots/CamoToggle | CamoToggle.selectButton | read |
| RemoveBtn | ExcludedSlots/CamoToggle (+7) | - | read |
| AddBtn | ExcludedSlots/ContinueToggle | ContinueToggle.includeToggle, ToggleJewel.toggle | read |
| BG | ExcludedSlots/ContinueToggle | ContinueToggle.selectButton | read |
| AddBtn | ExcludedSlots/DoubleCashToggle | DoubleCashToggle.includeToggle, ToggleJewel.toggle | read |
| BG | ExcludedSlots/DoubleCashToggle | DoubleCashToggle.selectButton | read |
| AddBtn | ExcludedSlots/FastTrackToggle | FastTrackToggle.includeToggle, ToggleJewel.toggle | read |
| BG | ExcludedSlots/FastTrackToggle | FastTrackToggle.selectButton | read |
| AddBtn | ExcludedSlots/MKToggle | MKToggle.includeToggle, ToggleJewel.toggle | read |
| BG | ExcludedSlots/MKToggle | MKToggle.selectButton | read |
| AddBtn | ExcludedSlots/PowersToggle | PowersToggle.includeToggle, ToggleJewel.toggle | read |
| BG | ExcludedSlots/PowersToggle | PowersToggle.selectButton | read |
| AddBtn | ExcludedSlots/RegenToggle | RegenToggle.includeToggle, ToggleJewel.toggle | read |
| BG | ExcludedSlots/RegenToggle | RegenToggle.selectButton | read |
| AddBtn | ExcludedSlots/SellingToggle | SellingToggle.includeToggle, ToggleJewel.toggle | read |
| BG | ExcludedSlots/SellingToggle | SellingToggle.selectButton | read |
| SwitchTabButton | ChallengeModifierSettings/JewelBar | ChallengeModifierSettings.switchTabButton, SwitchTab.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| AddBtn | CollapsibleArea/AddModsSettingsDisplay | ChallengeEditorModifierSettings.OpenEditPopup | read |
| ChallengeEditorModCell | Viewport/Content | ChallengeEditorModCell.button | read |
| RemoveBtn | Content/ChallengeEditorModCell | ChallengeEditorModCell.removeBtn | read |
| AccoladeDisplay | ChallengeEditorModCell/Thumb | AccoladeDisplay.hoverBtn | read |
| EditBtn | CollapsibleArea/AddModsSettingsDisplay (+1) | ChallengeEditorModifierSettings.OpenEditPopup | read |
| DefaultBtn | Sliders/BloonSpeedSlider | BloonSpeedSlider.defaultBtn | read |
| LeftBtn | Sliders/BloonSpeedSlider | BloonSpeedSlider.leftBtn | read |
| RightBtn | Sliders/BloonSpeedSlider | BloonSpeedSlider.rightBtn | read |
| DefaultBtn | Sliders/CeramicHealthSlider | CeramicHealthSlider.defaultBtn | read |
| LeftBtn | Sliders/CeramicHealthSlider | CeramicHealthSlider.leftBtn | read |
| RightBtn | Sliders/CeramicHealthSlider | CeramicHealthSlider.rightBtn | read |
| DefaultBtn | Sliders/CooldownReductionSlider | CooldownReductionSlider.defaultBtn | read |
| LeftBtn | Sliders/CooldownReductionSlider | CooldownReductionSlider.leftBtn | read |
| RightBtn | Sliders/CooldownReductionSlider | CooldownReductionSlider.rightBtn | read |
| DefaultBtn | Sliders/MoabHealthSlider | MoabHealthSlider.defaultBtn | read |
| LeftBtn | Sliders/MoabHealthSlider | MoabHealthSlider.leftBtn | read |
| RightBtn | Sliders/MoabHealthSlider | MoabHealthSlider.rightBtn | read |
| DefaultBtn | Sliders/MoabSpeedSlider | MoabSpeedSlider.defaultBtn | read |
| LeftBtn | Sliders/MoabSpeedSlider | MoabSpeedSlider.leftBtn | read |
| RightBtn | Sliders/MoabSpeedSlider | MoabSpeedSlider.rightBtn | read |
| DefaultBtn | Sliders/RegrowSlider | RegrowSlider.defaultBtn | read |
| LeftBtn | Sliders/RegrowSlider | RegrowSlider.leftBtn | read |
| RightBtn | Sliders/RegrowSlider | RegrowSlider.rightBtn | read |
| DefaultBtn | Sliders/RemoveableCostSlider | RemoveableCostSlider.defaultBtn | read |
| LeftBtn | Sliders/RemoveableCostSlider | RemoveableCostSlider.leftBtn | read |
| RightBtn | Sliders/RemoveableCostSlider | RemoveableCostSlider.rightBtn | read |
| Icon | CollapsibleArea/ModifierSettingsDisplay | Icon.button | read |
| TowerBtn | TowerScrollRect/AddMonkeyButton | ChallengeEditor.towerBtn | read, as AddMonkeyButton |
| AddRestrictionsButton | Towers/TowerScrollRect | ChallengeEditor.towerRestrictionBtn | read |
| TowerRestrictionButton_DELETE | TowerScrollRect/AddRestrictionsButton | - | not shown in the game either |
| Item | Viewport/Content (+3) | - | read |
| Button | GameModeRules/EndRoundInput | EndRoundInput.gamepadButton | gamepad prompt: ours has its own controller keys (controller.rs) |
| Button | GameModeRules/MaxLivesInput | MaxLivesInput.gamepadButton | gamepad prompt: ours has its own controller keys (controller.rs) |
| SpecialConditionAutoToggle | GameModeRules/SpecialConditionInputGroup | ChallengeEditor.specialConditionAutoset | read |
| Button | SpecialConditionInputGroup/SpecialConditionInput | SpecialConditionInput.gamepadButton | gamepad prompt: ours has its own controller keys (controller.rs) |
| Button | GameModeRules/StartRoundInput | StartRoundInput.gamepadButton | gamepad prompt: ours has its own controller keys (controller.rs) |
| Button | GameModeRules/StartingCashInput | StartingCashInput.gamepadButton | gamepad prompt: ours has its own controller keys (controller.rs) |
| Button | GameModeRules/StartingLivesInput | StartingLivesInput.gamepadButton | gamepad prompt: ours has its own controller keys (controller.rs) |
| MapMask | TopArea/MapSelect | ChallengeEditor.mapBtn | read |
| RandomBtn | Everything/TopArea | ChallengeEditor.randomBtn | read |
| Button | Title/NameInput | NameInput.gamepadButton | gamepad prompt: ours has its own controller keys (controller.rs) |
| UndoChangesBtn | Everything/TopArea | ChallengeEditor.undoBtn | read |
| SetDefault | ChallengeEditor/JewelBar | ChallengeEditor.resetJewelBarBtn, SetDefaultBtn.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| AdvancedBtn | MapSelect/MapDifficulties | - | read |
| BeginnerBtn | MapSelect/MapDifficulties | - | read |
| ExpertBtn | MapSelect/MapDifficulties | - | read |
| IntermediateBtn | MapSelect/MapDifficulties | - | read |
| MapDisplayPrefab | ChallengeEditor/MapSelect (+1) | - | a row the game copies: ours copies it under a name of its own |
| NextDifficultyBtn | ChallengeEditor/MapSelect | - | read |
| PrevDifficultyBtn | ChallengeEditor/MapSelect | - | read |
| MapDisplayPrefab (1) | ScrollRect/Content | - | a row the game copies: ours copies it under a name of its own |
| MapDisplayPrefab (2) | ScrollRect/Content | - | a row the game copies: ours copies it under a name of its own |
| MapDisplayPrefab (3) | ScrollRect/Content | - | a row the game copies: ours copies it under a name of its own |
| MapDisplayPrefab (4) | ScrollRect/Content | - | a row the game copies: ours copies it under a name of its own |
| Close | ChallengeEditor/ModListPopup | ModListPopup.backdrop | read |
| CancelButton | Panel/Buttons | ModListPopup.cancelBtn | read |
| OkButton | Panel/Buttons | ModListPopup.okBtn | read |
| MoveDownButton | ModGameAsset/ListOrderButtons | - | left out: the Creator Hub's library, NK's editor (DEVIATIONS) |
| MoveUpButton | ModGameAsset/ListOrderButtons | - | left out: the Creator Hub's library, NK's editor (DEVIATIONS) |
| ModEnabledToggle | AllAssets/ModGameAsset | ModGameAsset.enabledToggle | read |
| DeleteButton | ModGameAsset/RightSide | - | left out: the Creator Hub's library, NK's editor (DEVIATIONS) |
| ExpandBtn | ChallengeEditorModItem/ModInfo | ChallengeEditorModItem.expandBtn | read |
| MoveDownButton | ModInfo/ListOrderButtons | ChallengeEditorModItem.moveDownBtn | a row the game copies: ours copies it under a name of its own |
| MoveUpButton | ModInfo/ListOrderButtons | ChallengeEditorModItem.moveUpBtn | a row the game copies: ours copies it under a name of its own |
| DeleteButton | ModInfo/RightSide | ChallengeEditorModItem.deleteBtn | a row the game copies: ours copies it under a name of its own |
| InspectButton | ModInfo/RightSide | ChallengeEditorModItem.inspectBtn | a row the game copies: ours copies it under a name of its own |
| PlayBtn | ChallengeEditor/Play | - | read |
| ClearBtn | ChallengeEditor/Reset | ChallengeEditor.clearBtn | read |
| BG | ChallengeEditor/SelectedHeroPrefab | SelectedHeroPrefab.addRemoveBtn | a row the game copies: ours copies it under a name of its own |
| MinusBtn | ChallengeEditor/SelectedHeroPrefab | SelectedHeroPrefab.minusBtn | a row the game copies: ours copies it under a name of its own |
| PlusBtn | ChallengeEditor/SelectedHeroPrefab | SelectedHeroPrefab.plusBtn | a row the game copies: ours copies it under a name of its own |
| BG | ChallengeEditor/TowerPrefab | TowerPrefab.addRemoveBtn | a row the game copies: ours copies it under a name of its own |
| MinusBtn | ChallengeEditor/TowerPrefab (+1) | TowerPrefab.minusBtn | a row the game copies: ours copies it under a name of its own |
| PlusBtn | ChallengeEditor/TowerPrefab (+1) | TowerPrefab.plusBtn | a row the game copies: ours copies it under a name of its own |
| Bg | ChallengeEditor/TowerRestrictions | ChallengeEditor.towerRestrictionBackBtn, TowerRestrictions.bckgroundBackBtn | read |
| ToggleModeButton | TowerRestrictions/JewelBar | ToggleMode.button, TowerRestrictions.toggleSelectEditBtn | gamepad prompt: ours has its own controller keys (controller.rs) |
| ApplyAllButton | Paths/Buttons | ApplyAllButton.button, TowerRestrictions.applyAllBtn | read |
| ApplyButton | Paths/Buttons | ApplyButton.button | hidden in the game's scene: Apply All and Reset All stand there |
| ResetAllButton | Paths/Buttons | ResetAllButton.button, TowerRestrictions.resetAllBtn | read |
| ResetButton | Paths/Buttons | ResetButton.button | read |
| UpgradeButton | ParagonPanel/Upgrade | .OnClick | read |
| UpgradeButton | Upgrades/Upgrade (1) (+2) | Upgrade (1).zeroButton, Upgrade (2).zeroButton, Upgrade (3).zeroButton, Upgrade (4).zeroButton, Upgrade (5).zeroButton | read |
| UpgradeButton | Upgrades/Upgrade (2) (+11) | - | read |
| Button | TowerRestrictions/TowerPrefab | - | a row the game copies: ours copies it under a name of its own |
| Bg | ChallengeEditor/TowerSelect | ChallengeEditor.towerSelectBGBackBtn | read |
| Background | IncludedTowers/TowerPrefab | TowerPrefab.addRemoveBtn | read |
| DecFakeBtn | TowerSelect/JewelBar | Dec.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| IncFakeBtn | TowerSelect/JewelBar | Inc.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| ToggleAddRemoveBtn | TowerSelect/JewelBar | ChallengeEditor.toggleAddRemoveBtn, ToggleAddRemove.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| MaxTowersInput | TowerSelect/MaxMonkeysBanner | .OnTextFieldChanged | read |
| Button | MaxMonkeysBanner/MaxTowersInput | MaxMonkeys.button, MaxTowersInput.gamepadButton | gamepad prompt: ours has its own controller keys (controller.rs) |
| CustomMapTile |  | - | a row the game copies: ours copies it under a name of its own |
| Back | ours: custommatch | - | pressed: 1 of 1 answer |
| ModManagerButton | ours: custommatch | - | pressed: 1 of 1 answer |
| ChangeHeroButton | ours: custommatch | - | pressed: 1 of 1 answer |
| DoubleCashMode | ours: custommatch | - | pressed: 1 of 1 answer |
| FastTrackMode | ours: custommatch | - | pressed: 1 of 1 answer |
| Mods | ours: custommatch | - | pressed: 1 of 1 answer |

## CoopJoinMatchUI (join_match)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Button | Code/CodeInput | CodeInput.gamepadButton, CoopJoinScreen.btnInputField | gamepad prompt: ours has its own controller keys (controller.rs) |
| GoButton | BgPanel/Code | CoopJoinScreen.btnOk | read; 1 of our 1 of this name answer |
| Button | LoadingObject/LoadingGame | CoopJoinScreen.btnCancel | read; 0 of our 1 of this name answer |
| LocalRefreshButton | CoopJoinMatchCanvas/CoopJoinScreen | CoopJoinScreen.btnLocalLobbyRefresh, LocalRefreshButton.button | hidden in the game's scene |
| GoButton | CoopLocalGamePanel | CoopLocalGamePanel.goBtn | open: a row for a local game on the join screen, not looked into; ours has none |
| CodeInput | ours: join_match | - | pressed: 0 of 1 answer (waits for typing) |
| Back | ours: join_match | - | pressed: 1 of 1 answer |

## PlaySocialUI (social)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Close | PlaySocialScreen/AccoladeNotificationsPanel | AccoladeNotificationsPanel.closeBackground | left out: online account and platform services |
| Close | AccoladeNotificationsPanel/NexusPlayerCreatorPopup | - | left out: online account and platform services |
| Confirm | NexusPlayerCreatorPopup/Panel (+1) | .OKClicked | read |
| CopyToClipboardBtn | Panel/TopSection | NexusPlayerCreatorPopup.copyToClipboardBtn | left out: online account and platform services |
| NexusButton | Panel/TopSection | NexusPlayerCreatorPopup.openBrowserButton | left out: online account and platform services |
| AccoladeDisplayBtn | AccoladeDisplayBtnGroup/Layout | AccoladeDisplayBtnGroup.displayPopupButton | left out: online account and platform services |
| AccoladeDisplay | Layout/AccoladeDisplayBtn (+1) | - | read |
| AccoladeDisplayPopup | Panel/AccoladesGroup | - | left out: online account and platform services |
| AccoladeStoreBtn | AccoladeDisplayBtnGroup/Layout | AccoladeDisplayBtnGroup.storePopupButton | left out: online account and platform services |
| Rules7 | Viewport/Content | AccoladeNotificationsPanel.guideTermsButton | left out: online account and platform services |
| OKButton | Panel/Info | AccoladeNotificationsPanel.infoOkButton | read |
| NexusButton | NexusStuff/NexusObject | AccoladeNotificationsPanel.nexusSignInButton | left out: online account and platform services |
| ContinueBtn | Content/NotificationTemplate | NotificationTemplate.openContentButton | read |
| InfoButton | LayoutGroup/SupportCreatorInfo | AccoladeNotificationsPanel.infoButton | read |
| NotificationsToggle | AccoladeNotificationsPanel/Panel | AccoladeNotificationsPanel.hideNotifToggle | left out: online account and platform services |
| ArrowNext | FeaturedGroup/Buttons | FeaturedGroup.nextButton | read |
| ArrowPrev | FeaturedGroup/Buttons | FeaturedGroup.previousButton | read |
| PipObject | FeaturedGroup/PagePips | - | read |
| Create | Content/TopButtons | PlaySocialScreen.createBtn | read |
| Play | Content/TopButtons | PlaySocialScreen.playBtn | read |
| CouchCoopButton | Buttons/CouchCoop | PlaySocialScreen.couchCoopBtn | left out: several players on one computer |
| CreateMatchButton | Buttons/CreateMatch | PlaySocialScreen.createGameBtn | read, as CreateMatch |
| JoinMatchButton | Buttons/JoinMatch | PlaySocialScreen.joinGameBtn | read |
| QuickMatchButton | Buttons/QuickMatch | PlaySocialScreen.quickGameBtn | read |
| BossEventCard | Content/Events | BossEventCard.button, PlaySocialScreen.bossEventBtn | left out: events and teams |
| CoopCard | Content/Events | CoopCard.panelBtn, PlaySocialScreen.coopChallengeBtn | left out: events and teams |
| BossRushCard | Viewport/TeamEvents | BossRushCard.button, PlaySocialScreen.bossRushBtn | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| ContestedTerritoryCard | Viewport/TeamEvents | ContestedTerritoryCard.button, PlaySocialScreen.ctBtn | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| SocialSeasonsCard | Viewport/TeamEvents | PlaySocialScreen.socialSeasonsBtn, SocialSeasonsCard.button | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| JoinButton | TeamInfo/JoinGroup | PlaySocialScreen.joinTeamBtn | left out: events and teams |
| MyTeamButton | TeamInfo/MyTeam | MyTeamBtn.button, PlaySocialScreen.myTeamBtn | left out: events and teams |
| TeamIslandButton | TeamInfo/TeamIsland | PlaySocialScreen.teamIslandBtn | left out: events and teams |
| CouchCoopButton | Buttons/CouchCoop | - | left out: several players on one computer |
| CreateMatch | SocialAmazonKids/Buttons | PlaySocialScreen.createGameAmazonKidsBtn | read |
| JoinMatch | SocialAmazonKids/Buttons | PlaySocialScreen.joinGameAmazonKidsBtn | read |
| NexusButton | Inner/AccoladeNexusBtnGroup | AccoladeNexusBtnGroup.nexusBtn | left out: online account and platform services |
| NotificationsButton | Inner/AccoladeNexusBtnGroup | AccoladeDisplay.hoverBtn, AccoladeNexusBtnGroup.notifPanelBtn | read |

## CoopLobbyUI (coop_lobby)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| EliteToggle | BossMatchUI/EliteText | CoopLobbyScreen.bossEliteTog | ours: a boss row of its own; no public matches (DEVIATIONS) |
| RankedToggle | BossMatchUI/RankedText | CoopLobbyScreen.bossRankedTog | ours: a boss row of its own; no public matches (DEVIATIONS) |
| GameTime | ScoringTypeToggles/DisplayGroup | CoopLobbyScreen.timeTog | read |
| LeastCash | ScoringTypeToggles/DisplayGroup | CoopLobbyScreen.cashTog | read |
| LeastTiers | ScoringTypeToggles/DisplayGroup | CoopLobbyScreen.tiersTog | read |
| HideCodeToggle | BgPanel/Code | CoopLobbyScreen.OnToggleYourLobbyCodeVisibility | read |
| SocialShareBtn | BgPanel/Code | CoopLobbyScreen.shareSocialBtn | read |
| Item | Viewport/Content (+2) | - | read |
| LeftBtn | MapGroup/CoopDivision | CoopLobbyScreen.coopDivisionLeftBtn, LeftBtn.button | read |
| RightBtn | MapGroup/CoopDivision | CoopLobbyScreen.coopDivisionRightBtn, RightBtn.button | read |
| MapInfoPane | BgPanel/MapGroup | CoopLobbyScreen.mapSelectBtn | read |
| BossSelectButton | BgPanel/TopRightButtonGroup | CoopLobbyScreen.changeBossButton | read |
| RulesButton | TopRightButtonGroup/ChallengeRules | CoopLobbyScreen.challengeRulesBtn | read |
| Bg | CoopLobbyScreen/BossChallengeMapSelect (+1) | - | read |
| HideDefeated  | BossChallengeMapSelect/BottomBar | BossChallengeMapSelect.filterDefeatedBtn, HideDefeated.toggle | read |
| AdvancedBtn | BottomBar/MapDifficulties | BossChallengeMapSelect.advancedTog, BossChallengeMapSelect.difficultyToggles[] | read |
| BeginnerBtn | BottomBar/MapDifficulties | BossChallengeMapSelect.beginnerTog, BossChallengeMapSelect.difficultyToggles[] | read |
| ExpertBtn | BottomBar/MapDifficulties | BossChallengeMapSelect.difficultyToggles[], BossChallengeMapSelect.expertTog | read |
| IntermediateBtn | BottomBar/MapDifficulties | BossChallengeMapSelect.difficultyToggles[], BossChallengeMapSelect.intermedTog | read |
| NextDifficultyBtn | BossChallengeMapSelect/BottomBar | MapSelectPanel.IncreaseDifficulty | read |
| PrevDifficultyBtn | BossChallengeMapSelect/BottomBar | MapSelectPanel.DecreaseDifficulty | read |
| MapDisplayPrefab | CoopLobbyScreen/BossChallengeMapSelect | MapDisplayPrefab.button | read |
| Close | CoopLobbyScreen/BossSelectPanel | BossSelectPanel.closeButton | read |
| EventButton | BossSelectPanel/Panel | BossSelectPanel.goToEventBtn | read |
| OKButton | BossSelectPanel/Panel | BossSelectPanel.okButton | read |
| BossButton | Mask/Content | BossButton.button | read |
| OpenSlotBtn | PlayerSlot1/ClosedSlot | PlayerSlot1.openSlotBtn | read |
| CloseSlotBtn | PlayerSlot1/EmptySlot | PlayerSlot1.closeSlotBtn | read |
| InviteFriend | PlayerSlot1/EmptySlot | PlayerSlot1.inviteBtn | left out: online account and platform services |
| InfoButton | PlayerSlot1/OccupiedState | PlayerSlot1.infoBtn | read |
| OpenSlotBtn | PlayerSlot2/ClosedSlot | PlayerSlot2.openSlotBtn | read |
| CloseSlotBtn | PlayerSlot2/EmptySlot | PlayerSlot2.closeSlotBtn | read |
| InviteFriend | PlayerSlot2/EmptySlot | PlayerSlot2.inviteBtn | left out: online account and platform services |
| InfoButton | PlayerSlot2/OccupiedState | PlayerSlot2.infoBtn | read |
| OpenSlotBtn | PlayerSlot3/ClosedSlot | PlayerSlot3.openSlotBtn | read |
| CloseSlotBtn | PlayerSlot3/EmptySlot | PlayerSlot3.closeSlotBtn | read |
| InviteFriend | PlayerSlot3/EmptySlot | PlayerSlot3.inviteBtn | left out: online account and platform services |
| InfoButton | PlayerSlot3/OccupiedState | PlayerSlot3.infoBtn | read |
| OpenSlotBtn | PlayerSlot4/ClosedSlot | PlayerSlot4.openSlotBtn | read |
| CloseSlotBtn | PlayerSlot4/EmptySlot | PlayerSlot4.closeSlotBtn | read |
| InviteFriend | PlayerSlot4/EmptySlot | PlayerSlot4.inviteBtn | left out: online account and platform services |
| InfoButton | PlayerSlot4/OccupiedState | PlayerSlot4.infoBtn | read |
| DebugStartGame | Canvas/CoopLobbyScreen | .OnReadyClicked | read |
| Button | LoadingObject/LoadingGame | .OnCancel | read |
| PublicButton | CoopLobbyScreen/SelectionButton | CoopLobbyScreen.publicBtn | read |
| InfoButton | SelectionButton/PublicButton | CoopLobbyScreen.lockedInfoBtn | ours: a boss row of its own; no public matches (DEVIATIONS) |
| PublicLockedPanel | SelectionButton/PublicButton | CoopLobbyScreen.lockedInfoCloseButton | ours: a boss row of its own; no public matches (DEVIATIONS) |
| ReadyButton | CoopLobbyScreen/SelectionButton | CoopLobbyScreen.readyBtn | read |

## ContentBrowserUI (content, mods)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Close | ContentBrowser/AccoladeNotificationsPanel | AccoladeNotificationsPanel.closeBackground | left out: online account and platform services |
| Close | AccoladeNotificationsPanel/NexusPlayerCreatorPopup | - | left out: online account and platform services |
| Confirm | NexusPlayerCreatorPopup/Panel (+1) | .OKClicked | read |
| CopyToClipboardBtn | Panel/TopSection | NexusPlayerCreatorPopup.copyToClipboardBtn | left out: online account and platform services |
| NexusButton | Panel/TopSection | NexusPlayerCreatorPopup.openBrowserButton | left out: online account and platform services |
| AccoladeDisplayBtn | AccoladeDisplayBtnGroup/Layout | AccoladeDisplayBtnGroup.displayPopupButton | left out: online account and platform services |
| AccoladeDisplay | Layout/AccoladeDisplayBtn (+3) | - | left out: online account and platform services |
| AccoladeDisplayPopup | Panel/AccoladesGroup | - | left out: online account and platform services |
| AccoladeStoreBtn | AccoladeDisplayBtnGroup/Layout | AccoladeDisplayBtnGroup.storePopupButton | left out: online account and platform services |
| Rules7 | Viewport/Content | AccoladeNotificationsPanel.guideTermsButton | left out: online account and platform services |
| OKButton | Panel/Info | AccoladeNotificationsPanel.infoOkButton | read |
| NexusButton | NexusStuff/NexusObject | AccoladeNotificationsPanel.nexusSignInButton | left out: online account and platform services |
| ContinueBtn | Content/NotificationTemplate | NotificationTemplate.openContentButton | a row the game copies: ours copies it under a name of its own |
| InfoButton | LayoutGroup/SupportCreatorInfo | AccoladeNotificationsPanel.infoButton | read |
| NotificationsToggle | AccoladeNotificationsPanel/Panel | AccoladeNotificationsPanel.hideNotifToggle | left out: online account and platform services |
| NexusButton | Container/AccoladeNexusBtnGroup | AccoladeNexusBtnGroup.nexusBtn | left out: online account and platform services |
| NotificationsButton | Container/AccoladeNexusBtnGroup | AccoladeDisplay.hoverBtn, AccoladeNexusBtnGroup.notifPanelBtn | read |
| ContinueBtn | Container/ButtonsGroup | ContentBrowser.continueBtn | read |
| CreateBtn | Container/ButtonsGroup | ContentBrowser.createBtn | read |
| CurationBtn | Container/ButtonsGroup | ContentBrowser.mapCurationBtn | read |
| ApplyBtn | AdvancedSearchPanel/ButtonRow | AdvancedSearchPanel.applyBtn | left out: the advanced search (DEVIATIONS) |
| CloseBtn | AdvancedSearchPanel/ButtonRow | AdvancedSearchPanel.closeBtn | read |
| ResetBtn | AdvancedSearchPanel/ButtonRow | AdvancedSearchPanel.resetBtn | read |
| ClickCloser | CenterGroup/AdvancedSearchPanel | AdvancedSearchPanel.clickOutsidePanelCloserBtn, Back.button | left out: the advanced search (DEVIATIONS) |
| AllowCopyingToggle | VerticalLayoutGroup/AllowCopying | AdvancedSearchPanel.allowCopyingTog | left out: the advanced search (DEVIATIONS) |
| AllToggle | AuthorGroup/All | AdvancedSearchPanel.allAuthorsTog | left out: the advanced search (DEVIATIONS) |
| MineToggle | AuthorGroup/Mine | AdvancedSearchPanel.mineTog | left out: the advanced search (DEVIATIONS) |
| CustomMapToggle | VerticalLayoutGroup/CustomMap | AdvancedSearchPanel.customMapTog | left out: the advanced search (DEVIATIONS) |
| HideCompletedToggle | VerticalLayoutGroup/HideCompleted | AdvancedSearchPanel.hideCompletedTog | left out: the advanced search (DEVIATIONS) |
| IncludeOldVersionToggle | VerticalLayoutGroup/IncludeOldVersion | AdvancedSearchPanel.includeOldVersionsTog | left out: the advanced search (DEVIATIONS) |
| LeftBtn | MaxRounds/TopGroup | AdvancedSearchPanel.maxRoundsLeftBtn, DecMax.button | left out: the advanced search (DEVIATIONS) |
| RightBtn | MaxRounds/TopGroup | AdvancedSearchPanel.maxRoundsRightBtn, IncMax.button | left out: the advanced search (DEVIATIONS) |
| LeftBtn | MinRounds/TopGroup | AdvancedSearchPanel.minRoundsLeftBtn, DecMin.button | left out: the advanced search (DEVIATIONS) |
| RightBtn | MinRounds/TopGroup | AdvancedSearchPanel.minRoundsRightBtn, IncMin.button | left out: the advanced search (DEVIATIONS) |
| AllToggle | ModContent/All | AdvancedSearchPanel.allModContentTog | left out: the advanced search (DEVIATIONS) |
| CosmeticOnlyToggle | ModContent/Cosmetic Only | AdvancedSearchPanel.cosmeticOnlyTog | left out: the advanced search (DEVIATIONS) |
| GameplayToggle | ModContent/Gameplay | AdvancedSearchPanel.gameplayTog | left out: the advanced search (DEVIATIONS) |
| AllToggle | Mods/All | AdvancedSearchPanel.allModsTog | left out: the advanced search (DEVIATIONS) |
| HasModsToggle | Mods/Has Mods | AdvancedSearchPanel.hasModsTog | left out: the advanced search (DEVIATIONS) |
| NoModsToggle | Mods/No Mods | AdvancedSearchPanel.noModsTog | left out: the advanced search (DEVIATIONS) |
| OpenUseToggle | VerticalLayoutGroup/OpenUse | AdvancedSearchPanel.openUseTog | left out: the advanced search (DEVIATIONS) |
| Toggle24 | TimeToggleGroup/24hs | AdvancedSearchPanel.last24HoursTog | left out: the advanced search (DEVIATIONS) |
| ToggleAllTime | TimeToggleGroup/AllTime | AdvancedSearchPanel.allTimeTog | left out: the advanced search (DEVIATIONS) |
| ToggleMonth | TimeToggleGroup/Month | AdvancedSearchPanel.lastMonthTog | left out: the advanced search (DEVIATIONS) |
| ToggleWeek | TimeToggleGroup/Week | AdvancedSearchPanel.lastWeekTog | left out: the advanced search (DEVIATIONS) |
| ChallengesTog | FiltersBar/FiltersLayout | ContentBrowser.challengeTog | read |
| Item | Viewport/Content (+2) | - | read |
| MapsTog | FiltersBar/FiltersLayout | ContentBrowser.mapTog | read |
| ModsTog | FiltersBar/FiltersLayout | ContentBrowser.modTog | read |
| OdysseysTog | FiltersBar/FiltersLayout | ContentBrowser.odysseyTog | read |
| NextTabBtn | VerticalLayout/FiltersBar | ContentBrowser.nextTabBtn | gamepad prompt: ours has its own controller keys (controller.rs) |
| PrevTabBtn | VerticalLayout/FiltersBar | ContentBrowser.previousTabBtn | gamepad prompt: ours has its own controller keys (controller.rs) |
| AdvancedSearchBtn | VerticalLayout/SearchBar | ContentBrowser.advancedSearchBtn | read |
| GamepadButton | SearchPanel/SearchField | SearchField.gamepadButton | read |
| ToggleFilterModeBtn | Container/JewelBar | ContentBrowser.gamepadToggleFilterModeBtn, ToggleFilterMode.button | gamepad prompt: ours has its own controller keys (controller.rs) |
| NextPageBtn | Container/Pagination | ContentBrowser.nextPageBtn | read |
| PreviousPageBtn | Container/Pagination | ContentBrowser.previousPageBtn | read |
| RefreshBtn | ContentBrowser/Container | ContentBrowser.refreshBtn | pressed: 1 of 1 answer |
| ContentBrowserTab | Container/TopTabs | ContentBrowser.contentBrowserTab | read |
| LibraryTab | Container/TopTabs | ContentBrowser.libraryTab | read |
| DeleteButton | Background/LeftSideIcons | ChallengeTemplate.deleteBtn | a row the game copies: ours copies it under a name of its own |
| AccoladeDisplay | Background/RightSideIcons (+1) | AccoladeDisplay.hoverBtn | left out: online account and platform services |
| FavouriteToggle | Background/SecondaryActions | ChallengeTemplate.favouriteTgl | a row the game copies: ours copies it under a name of its own |
| LikeToggle | Background/SecondaryActions | ChallengeTemplate.likeTgl | a row the game copies: ours copies it under a name of its own |
| TrophyImgTgl | Background/SecondaryActions | ChallengeTemplate.winPercTgl, TrophyImgTgl.theToggle | a row the game copies: ours copies it under a name of its own |
| ContinueBtn | ChallengeTemplate/PlayButton (+2) | PlayButton.continueBtn | a row the game copies: ours copies it under a name of its own |
| PlayBtn | ChallengeTemplate/PlayButton (+2) | PlayButton.playBtn | read |
| ReplayBtn | ChallengeTemplate/PlayButton (+2) | PlayButton.replayBtn | read |
| DeleteButton | Background/LeftSideIcons | MapTemplate.deleteBtn | a row the game copies: ours copies it under a name of its own |
| FavouriteToggle | Background/SecondaryActions | MapTemplate.favouriteTgl | a row the game copies: ours copies it under a name of its own |
| LikeToggle | Background/SecondaryActions | MapTemplate.likeTgl | a row the game copies: ours copies it under a name of its own |
| TrophyImgTgl | Background/SecondaryActions | MapTemplate.winPercTgl, TrophyImgTgl.theToggle | a row the game copies: ours copies it under a name of its own |
| AddBtn | MapTemplate/PlayButton | MapTemplate.addBtn | read |
| Background | ModTemplate | ModTemplate.openBtn | read |
| DeleteButton | Background/LeftSideIcons | ModTemplate.deleteBtn | a row the game copies: ours copies it under a name of its own |
| FavouriteToggle | Background/SecondaryActions | ModTemplate.favouriteTgl | a row the game copies: ours copies it under a name of its own |
| LikeToggle | Background/SecondaryActions | ModTemplate.likeTgl | a row the game copies: ours copies it under a name of its own |
| AddToChallengeBtn | ModTemplate/Buttons | ModTemplate.addToChallengeBtn | a row the game copies: ours copies it under a name of its own |
| DeleteButton | Background/LeftSideIcons | OdysseyChallengeTemplate.deleteBtn | left out: Legends and Odysseys |
| FavouriteToggle | Background/SecondaryActions | OdysseyChallengeTemplate.favouriteTgl | left out: Legends and Odysseys |
| LikeToggle | Background/SecondaryActions | OdysseyChallengeTemplate.likeTgl | left out: Legends and Odysseys |
| TrophyImgTgl | Background/SecondaryActions | OdysseyChallengeTemplate.winPercTgl, TrophyImgTgl.theToggle | left out: Legends and Odysseys |
| OpenFolderBtn | ours: content, mods | - | pressed: 1 of 1 answer |
| OkButton | ours: content, mods | - | pressed: 1 of 1 answer |
| HitBox | ours: content, mods | - | pressed: 1 of 1 answer |
| Button | ours: content, mods | - | pressed: 19 of 19 answer |
| MoveUpButton | ours: content, mods | - | pressed: 7 of 7 answer |
| MoveDownButton | ours: content, mods | - | pressed: 7 of 7 answer |
| ModEnabledToggle | ours: content, mods | - | pressed: 7 of 7 answer |
| Back | ours: content, mods | - | pressed: 1 of 1 answer |
| PlayerAvatar | ours: content, mods | - | pressed: 2 of 2 answer |
| MailboxButton | ours: content, mods | - | pressed: 2 of 2 answer |

## CreatorHubUI (creator)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Close | CreatorHub/AccoladeNotificationsPanel | AccoladeNotificationsPanel.closeBackground | left out: online account and platform services |
| Close | AccoladeNotificationsPanel/NexusPlayerCreatorPopup (+1) | - | left out: online account and platform services |
| Confirm | NexusPlayerCreatorPopup/Panel (+1) | .OKClicked | read |
| CopyToClipboardBtn | Panel/TopSection | NexusPlayerCreatorPopup.copyToClipboardBtn | left out: online account and platform services |
| NexusButton | Panel/TopSection | NexusPlayerCreatorPopup.openBrowserButton | left out: online account and platform services |
| AccoladeDisplayBtn | AccoladeDisplayBtnGroup/Layout | AccoladeDisplayBtnGroup.displayPopupButton | left out: online account and platform services |
| AccoladeDisplay | Layout/AccoladeDisplayBtn (+1) | - | left out: online account and platform services |
| AccoladeDisplayPopup | Panel/AccoladesGroup | - | left out: online account and platform services |
| AccoladeStoreBtn | AccoladeDisplayBtnGroup/Layout | AccoladeDisplayBtnGroup.storePopupButton | left out: online account and platform services |
| Rules7 | Viewport/Content | AccoladeNotificationsPanel.guideTermsButton | left out: online account and platform services |
| OKButton | Panel/Info | AccoladeNotificationsPanel.infoOkButton | left out: online account and platform services |
| NexusButton | NexusStuff/NexusObject | AccoladeNotificationsPanel.nexusSignInButton | left out: online account and platform services |
| ContinueBtn | Content/NotificationTemplate | NotificationTemplate.openContentButton | read |
| InfoButton | LayoutGroup/SupportCreatorInfo | AccoladeNotificationsPanel.infoButton | read |
| NotificationsToggle | AccoladeNotificationsPanel/Panel | AccoladeNotificationsPanel.hideNotifToggle | left out: online account and platform services |
| NexusButton | Content/AccoladeNexusBtnGroup | AccoladeNexusBtnGroup.nexusBtn | left out: online account and platform services |
| NotificationsButton | Content/AccoladeNexusBtnGroup | AccoladeDisplay.hoverBtn, AccoladeNexusBtnGroup.notifPanelBtn | read |
| ContinueCard | Detail/Content | Panel.continueButton | read |
| EditButton | ContinueCard/Buttons | Panel.editButton | read |
| PlayButton | ContinueCard/Buttons | Panel.playButton | read |
| AccoladeDisplay | ContinueCard/Thumb (+15) | AccoladeDisplay.hoverBtn | left out: online account and platform services |
| DeleteButton | Thumb/Fit | Panel.continueDeleteButton | read |
| CreatorHubDraftCell | Content/DraftGrid (+14) | CreatorHubDraftCell.openButton | read |
| DeleteButton | CreatorHubDraftCell/Thumb (+14) | CreatorHubDraftCell.deleteButton | read |
| MoreCell | Content/DraftGrid | Panel.moreButton | read |
| NewCellBtn | Content/DraftGrid | Panel.newButton | read |
| CreatorHubRailRow | HubRoot/Rail (+3) | CreatorHubRailRow.selectButton | read, as HUB_ROWS (mod_browser.rs) |
| EditedTog | LibraryRoot/Header | Panel.libraryEditedToggle | left out: the Creator Hub's library, NK's editor (DEVIATIONS) |
| FilterTog | LibraryRoot/Header | Panel.libraryPublishedToggle | left out: the Creator Hub's library, NK's editor (DEVIATIONS) |
| UnpublishedTog | LibraryRoot/Header | Panel.libraryUnpublishedToggle | left out: the Creator Hub's library, NK's editor (DEVIATIONS) |
| NewCellBtn | Viewport/Content | Panel.libraryNewButton | read |
| InfoPanelButton | Content/TopInfo | CreatorHub.infoButton | read |
| ArrowNext | Info/Buttons | ModEditorFirstTimeInfoPopup.nextButton | read |
| ArrowPrev | Info/Buttons | ModEditorFirstTimeInfoPopup.previousButton | read |
| PipObject | Info/PagePips | - | read |
| OKButton | ModEditorFirstTimeInfoPopup/Panel | ModEditorFirstTimeInfoPopup.okButton | left out: the Creator Hub's library, NK's editor (DEVIATIONS) |

## TowerUpgradesUI (g_upgrades)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| GamepadInfoButton | MainMenuCanvas/UpgradeScreen | GamepadInfoButton.button, UpgradeScreen.gamepadInfoButton | read |
| PurchaseAllTowerBtnTemp | JewelBar/PurchaseAllTowerUpgradesButtonSet | PurchaseAllTowerUpgradesButtonSet.buttons[] | gamepad prompt: ours has its own controller keys (controller.rs) |
| PurchaseAllTowerUpgradesButton | UpgradeScreen/PurchaseButtons | .StartPurchase | left out: nothing to buy, all is unlocked |
| PurchaseButtonTowerGiftUnlock | UpgradeScreen/PurchaseButtons | PurchaseAllTowerUpgradesButtonSet.buttons[], UpgradeScreen.towerGiftGetNowButton | left out: nothing to buy, all is unlocked |
| PurchaseOnlyParagonTowerUpgradesButton | UpgradeScreen/PurchaseButtons | .StartPurchase | left out: nothing to buy, all is unlocked |
| PurchaseTowerUpgradesIncludingParagonButton | UpgradeScreen/PurchaseButtons | .StartPurchase | left out: nothing to buy, all is unlocked |
| GiftboxButton | UpgradeScreen/TowerGiftUnlock | UpgradeScreen.towerGiftGoButton | left out: nothing to buy, all is unlocked |
| Button | TowerInfo/NextTower | .NextTower | read; 2 of our 2 of this name answer |
| Button | TowerInfo/PrevTower | .PrevTower | read; 2 of our 2 of this name answer |
| PurchaseTowerXPButton | TowerInfo/PurchaseTowerXPButton | TowerProductButton.StartPurchase | read |
| UpgradeButton | ParagonPanel/Upgrade (+1) | .OnClick | pressed: 16 of 16 answer |
| UpgradeUnlockButton | LayoutGroup/ButtonGroup | UpgradeDetails.aquireButton | read |
| Back | ours: g_upgrades | - | pressed: 1 of 1 answer |

## HeroInGameUI (g_hero_levels)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| HeroBooster | HeroDescriptions/HeroBoosterSpacer | .OnHeroBoosterButtonClicked | left out: nothing to buy, all is unlocked |
| UpgradePanel | Viewport/Upgrades | HeroUpgradeButton.Highlight | pressed: 1 of 1 answer |
| UpgradePanel (1) | Viewport/Upgrades | HeroUpgradeButton.Highlight | pressed: 1 of 1 answer |
| UpgradePanel (10) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (11) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (12) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (13) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (14) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (15) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (16) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (17) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (18) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (19) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (2) | Viewport/Upgrades | HeroUpgradeButton.Highlight | pressed: 1 of 1 answer |
| UpgradePanel (3) | Viewport/Upgrades | HeroUpgradeButton.Highlight | pressed: 1 of 1 answer |
| UpgradePanel (4) | Viewport/Upgrades | HeroUpgradeButton.Highlight | pressed: 1 of 1 answer |
| UpgradePanel (5) | Viewport/Upgrades | HeroUpgradeButton.Highlight | pressed: 1 of 1 answer |
| UpgradePanel (6) | Viewport/Upgrades | HeroUpgradeButton.Highlight | pressed: 1 of 1 answer |
| UpgradePanel (7) | Viewport/Upgrades | HeroUpgradeButton.Highlight | pressed: 1 of 1 answer |
| UpgradePanel (8) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| UpgradePanel (9) | Viewport/Upgrades | HeroUpgradeButton.Highlight | read |
| SwitchContextButton | HeroDetail/HeroPortraitDouble | HeroInGameScreen.reverseDoublePortraitBtn | read |
| BuyButton | LayoutGroup/UnlockBtnSpacer | . | left out: nothing to buy, all is unlocked |
| Back | ours: g_hero_levels | - | pressed: 1 of 1 answer |

## PauseScreenUI (g_pause)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| BossRushTryAgainMM | Bg/Buttons | PauseMenuPanel.restartBossRushBtnMM | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| BossRushTryAgainTicket | Bg/Buttons | PauseMenuPanel.restartBossRushBtn | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| ConsoleControls | Bg/Buttons | PauseMenuPanel.consoleControlsButton | read |
| ContinueBtn | Bg/Buttons | PauseMenuPanel.continueButton | pressed: 1 of 1 answer |
| Home | Bg/Buttons | PauseMenuPanel.homeButton | pressed: 1 of 1 answer |
| PurchaseRaceTickets | Bg/Buttons | PauseMenuPanel.buyRacePassesButton | read |
| ResetMap | Bg/Buttons | - | left out: the map editor |
| Restart | Bg/Buttons | PauseMenuPanel.restartButton | pressed: 1 of 1 answer |
| RetryForMMButton | Bg/Buttons | PauseMenuPanel.retryForMMButton | left out: nothing to buy, all is unlocked |
| RetryFromCheckpointBtn | Bg/Buttons | PauseMenuPanel.retryFromCheckpointButton | read |
| SaveMap | Bg/Buttons | PauseMenuPanel.editorSaveExitButton | left out: the map editor |
| Store | Bg/Buttons | PauseMenuPanel.storeButton | pressed: 1 of 1 answer |
| RulesButton | Bg/ChallengeRules | PauseMenuPanel.challengeRulesButton | read |
| ContinuousPlayHitBox | Bg/ContinuousPlay | PauseScreen.ToggleContinuousPlay | pressed: 1 of 1 answer |
| DragAndDropHitBox | Bg/DragAndDrop | PauseScreen.ToggleDragAndDrop | pressed: 1 of 1 answer |
| Icon | Bg/FXBG (+2) | .OnButtonPressed | pressed: 3 of 3 answer |
| decJewelBarBtn | JewelBar/dec (+2) | GamepadSliderStep.Dec | gamepad prompt: ours has its own controller keys (controller.rs) |
| incJewelBarBtn | JewelBar/inc (+2) | GamepadSliderStep.Inc | gamepad prompt: ours has its own controller keys (controller.rs) |
| Slider | Bg/FXBG (+1) | FXVolumeControl.OnSliderChanged | read; 3 of our 3 of this name answer |
| GameHintsHitBox | Bg/GameHints | PauseScreen.ToggleGameHints | left out: the hints toggle (DEVIATIONS) |
| DisableNudgeHitBox | DisableNudgeModeObject/DisableNudgeMode | PauseMenuPanel.disableNudgeModeToggle | built 2027-01-01 (menus.rs). PauseScreen.SetupNudgeLogic (58.2 @0x180903aa0) shows it in InputSystemMode.Standard, so with mouse and keyboard on a computer too, and not with a controller |
| PetSoundsHitBox | PetSoundsObject/PetSounds | PetSoundsObject.petSoundToggleButton | pressed: 1 of 1 answer |
| LoopTrackButton | Jukebox/Controls | Jukebox.loopTrackBtn, ToggleLoopTrack.toggle | read |
| NextTrack | Jukebox/Controls | Jukebox.nextTrackBtn, NextTrack.button | read |
| PlayButton | Jukebox/Controls | - | read |
| PreviousTrack | Jukebox/Controls | Jukebox.prevTrackBtn, PreviousTrack.button | read |
| ShufflePlaylistBtn | Jukebox/Controls | Jukebox.shufflePlaylistBtn, ToggleShufflePlaylist.toggle | read |
| Slider | Bg/MusicBG | MusicVolumeControl.OnSliderChanged | read; 3 of our 3 of this name answer |
| Accessibility | SidePanel/ButtonGroup | PauseMenuPanel.accessibilityButton | pressed: 1 of 1 answer |
| Hotkeys | SidePanel/ButtonGroup | PauseMenuPanel.hotkeysButton | pressed: 1 of 1 answer |
| TwitchButton | SidePanel/ButtonGroup | PauseMenuPanel.twitchButton, TwitchButton.button | read |
| Mods | SidePanelR/ButtonGroup | PauseMenuPanel.modsButton | read |
| Perks | SidePanelR/ButtonGroup | PauseMenuPanel.perksButton | read |
| ClickBG | Canvas/PauseMenuPanel | PauseMenuPanel.backgroundBtn | pressed: 1 of 1 answer |
| ReportButton | Canvas/PauseMenuPanel | PauseMenuPanel.reportButton, ReportButton.reportButton | read |
| Close | PauseMenuPanel/ReportConfirmPopup | ReportConfirmPopup.closeButtons[] | read |
| Cancel | ReportConfirmPopup/Panel | ReportConfirmPopup.closeButtons[] | read |
| Confirm | ReportConfirmPopup/Panel | ReportConfirmPopup.confirmButton | read |
| Option1 | Panel/Content | ReportConfirmPopup.options[].toggle | read |
| Option2 | Panel/Content | ReportConfirmPopup.options[].toggle | read |
| Option3 | Panel/Content | ReportConfirmPopup.options[].toggle | read |
| Option4 | Panel/Content | ReportConfirmPopup.options[].toggle | read |
| Option5 | Panel/Content | ReportConfirmPopup.options[].toggle | read |
| Option6 | Panel/Content | ReportConfirmPopup.options[].toggle | read |
| Option7 | Panel/Content | ReportConfirmPopup.options[].toggle | read |
| ChimpsOn | PauseMenuPanel/RogueStagePause | - | left out: Legends and Odysseys |
| InfoBtn | PauseMenuPanel/RogueStagePause | - | read |
| HealthGroup | ours: g_pause | - | pressed: 1 of 1 answer |
| CashGroup | ours: g_pause | - | pressed: 1 of 1 answer |
| Value | ours: g_pause | - | pressed: 1 of 1 answer |
| Button | ours: g_pause | - | pressed: 13 of 13 answer |
| PowersButton | ours: g_pause | - | pressed: 1 of 1 answer |
| UpgradeTreeButton | ours: g_pause | - | pressed: 1 of 1 answer |
| FastFoward-Go | ours: g_pause | - | pressed: 1 of 1 answer |
| AbilitiesButton | ours: g_pause | - | pressed: 1 of 1 answer |
| B0 | ours: g_pause | - | pressed: 1 of 1 answer |

## InGameUi (g_hud, g_tower, g_hero, g_sandbox)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Button | GameHints/MessagePanel | InGame.roundHintButton | pressed: 50 of 52 answer |
| CashIconFloat | ControlPadPlayerMenu/CashTextFloat | ControlPadPlayerMenu.cashButton | couch co-op's controller menu (ours: coop_hud.rs, one player a computer) |
| btnNext | Content/Heading | - | couch co-op's controller menu (ours: coop_hud.rs, one player a computer) |
| btnPrev | Content/Heading | - | couch co-op's controller menu (ours: coop_hud.rs, one player a computer) |
| DownButton | Content/ScrollButtons | ScrollButtons.downButton | couch co-op's controller menu (ours: coop_hud.rs, one player a computer) |
| UpButton | Content/ScrollButtons | ScrollButtons.upButton | couch co-op's controller menu (ours: coop_hud.rs, one player a computer) |
| TabAbility | Content/Tabs | ControlPadPlayerMenu.tabs.abilityTab | couch co-op's controller menu (ours: coop_hud.rs, one player a computer) |
| TabEmote | Content/Tabs | ControlPadPlayerMenu.tabs.emotesTab | couch co-op's controller menu (ours: coop_hud.rs, one player a computer) |
| TabGift | Content/Tabs | ControlPadPlayerMenu.tabs.giftTab | couch co-op's controller menu (ours: coop_hud.rs, one player a computer) |
| TabInsta | Content/Tabs | ControlPadPlayerMenu.tabs.instaTab | couch co-op's controller menu (ours: coop_hud.rs, one player a computer) |
| TabPower | Content/Tabs | ControlPadPlayerMenu.tabs.powersTab | couch co-op's controller menu (ours: coop_hud.rs, one player a computer) |
| TabSandbox | Content/Tabs | ControlPadPlayerMenu.tabs.sandboxTab | couch co-op's controller menu (ours: coop_hud.rs, one player a computer) |
| TabTower | Content/Tabs | ControlPadPlayerMenu.tabs.towersTab | couch co-op's controller menu (ours: coop_hud.rs, one player a computer) |
| ReviewMapBtn | ControlPadPlayerMenu/ReviewMapReturn | ShopMenu.OnShowSummaryScreenClickedClicked | read |
| Ability 1 | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| CloseButton | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| InfoToggleButton | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| UpgradeToggleButton | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| BackwardsButton | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| ForwardsButton | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| UnlockNextLevel | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Sell | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| HealthGroup | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| CashGroup | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Value | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| PowersButton | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| UpgradeTreeButton | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| FastFoward-Go | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| AbilitiesButton | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| B0 | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 0 of 1 answer (already chosen) |
| EditButton | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| CamoTargetPriorityToggle | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| NextUpgrade | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 2 of 2 answer |
| ResetDamageBtn | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| ResetCooldownsBtn | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| DestroyBloonsBtn | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| DestroyMonkeysBtn | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| SBPowersBtn | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| RoundSpawn | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Go | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| BloonCount | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| BloonRate | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| CamoToggle | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Regen Toggle | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Fortified Toggle | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| TestBloon | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| TestBloonMoab | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Red | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Blue | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Green | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Yellow | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Pink | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Black | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| White | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Purple | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Lead | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Zebra | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Rainbow | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Ceramic | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Moab | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Bfb | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Zomg | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Ddt | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |
| Bad | ours: g_hud, g_tower, g_hero, g_sandbox | - | pressed: 1 of 1 answer |

## VictoryUI (g_victory)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| AccoladeDisplayBtn | AccoladeDisplayButtons/Layout | AccoladeDisplayButtons.displayPopupButton | left out: online account and platform services |
| AccoladeDisplay | Layout/AccoladeDisplayBtn | - | read |
| AccoladeDisplayPopup | Panel/AccoladesGroup | - | left out: online account and platform services |
| AccoladeStoreBtn | AccoladeDisplayButtons/Layout | AccoladeDisplayButtons.storePopupButton | left out: online account and platform services |
| FavouriteToggle | Background/UserChalObject | VictoryPanel.favouriteTgl | read |
| LikeToggle | Background/UserChalObject | VictoryPanel.likeTgl | read |
| FreePlayBtn | Container/Buttons | VictoryPanel.freePlayBtn | read |
| HomeBtn | Container/Buttons | VictoryPanel.homeBtn | read |
| ReviewMapBtn | Container/Buttons | VictoryPanel.reviewMapBtn | read |
| NextButton | Container/NextButton | .OnNextClicked | pressed: 1 of 1 answer |
| Lightbox | Canvas/VictoryPanel | - | pressed: 1 of 1 answer |
| HealthGroup | ours: g_victory | - | pressed: 1 of 1 answer |
| CashGroup | ours: g_victory | - | pressed: 1 of 1 answer |
| Value | ours: g_victory | - | pressed: 1 of 1 answer |
| Button | ours: g_victory | - | pressed: 13 of 13 answer |
| PowersButton | ours: g_victory | - | pressed: 1 of 1 answer |
| UpgradeTreeButton | ours: g_victory | - | pressed: 1 of 1 answer |
| FastFoward-Go | ours: g_victory | - | pressed: 1 of 1 answer |
| AbilitiesButton | ours: g_victory | - | pressed: 1 of 1 answer |
| B0 | ours: g_victory | - | pressed: 1 of 1 answer |

## DefeatUI (g_defeat)

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| ContinueButton | Container/Buttons | DefeatPanel.continueButton | pressed: 8 of 8 answer |
| HomeButton | Container/Buttons | DefeatPanel.homeBtn | pressed: 8 of 8 answer |
| PurchaseRaceTickets | Container/Buttons | DefeatPanel.buyRacePassesButton | read |
| RetryButton | Container/Buttons | DefeatPanel.restartButton | pressed: 8 of 8 answer |
| RetryForMMButton | Container/Buttons | DefeatPanel.retryForMMButton | left out: nothing to buy, all is unlocked |
| RetryLastRound | Container/Buttons | DefeatPanel.retryLastRoundButton | read |
| RetryNoMMRaceButton | Container/Buttons | - | left out: events, seasons, teams, leaderboards (DEVIATIONS) |
| ReviewMapBtn | Container/Buttons | DefeatPanel.reviewMapBtn | pressed: 8 of 8 answer |
| AccoladeDisplayBtn | AccoladeDisplayBtnGroup/Layout | AccoladeDisplayBtnGroup.displayPopupButton | left out: online account and platform services |
| AccoladeDisplay | Layout/AccoladeDisplayBtn | - | read |
| AccoladeDisplayPopup | Panel/AccoladesGroup | - | left out: online account and platform services |
| AccoladeStoreBtn | AccoladeDisplayBtnGroup/Layout | AccoladeDisplayBtnGroup.storePopupButton | left out: online account and platform services |
| FavouriteToggle | Container/UserChalObject | DefeatPanel.favouriteTgl | read |
| LikeToggle | Container/UserChalObject | DefeatPanel.likeTgl | read |
| Lightbox | Canvas/DefeatPanel | - | pressed: 1 of 1 answer |
| NextButton | StatsContainer/NextButton | .OnNextClicked | read |
| HealthGroup | ours: g_defeat | - | pressed: 1 of 1 answer |
| CashGroup | ours: g_defeat | - | pressed: 1 of 1 answer |
| Value | ours: g_defeat | - | pressed: 1 of 1 answer |
| Button | ours: g_defeat | - | pressed: 13 of 13 answer |
| PowersButton | ours: g_defeat | - | pressed: 1 of 1 answer |
| UpgradeTreeButton | ours: g_defeat | - | pressed: 1 of 1 answer |
| FastFoward-Go | ours: g_defeat | - | pressed: 1 of 1 answer |
| AbilitiesButton | ours: g_defeat | - | pressed: 1 of 1 answer |
| B0 | ours: g_defeat | - | pressed: 1 of 1 answer |

## CoopVictoryUI

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| NextButton | Container/Buttons | .OnNextClicked | read |
| FreeplayButton | FreeplayBackground/Buttons | CoopVictoryScreen.freeplayButton | read |
| HomeButton | FreeplayBackground/Buttons | CoopVictoryScreen.homeBtn | read |
| ReviewMapBtn | FreeplayBackground/Buttons | CoopVictoryScreen.reviewMapBtn | read |
| InviteFriendBtn | CoopPlayer_1/Player1 | Player1.inviteFriendBtn | left out: online account and platform services |
| NonInteractableBtn | Player1/InviteFriendBtn (+3) | InviteFriendBtn.nonInteractableButton | left out: online account and platform services |
| InviteFriendBtn | CoopPlayer_2/Player2 | Player2.inviteFriendBtn | left out: online account and platform services |
| InviteFriendBtn | CoopPlayer_3/Player3 | Player3.inviteFriendBtn | left out: online account and platform services |
| InviteFriendBtn | CoopPlayer_4/Player4 | Player4.inviteFriendBtn | left out: online account and platform services |
| Lightbox | Canvas/CoopVictoryScreen | - | read |

## CoopDefeatUI

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| ContinueButton | Container/Buttons | CoopDefeatPanel.continueButton | read |
| HomeButton | Container/Buttons | CoopDefeatPanel.homeBtn | read |
| RetryButton | Container/Buttons | CoopDefeatPanel.restartButton | read |
| RetryForMMButton | Container/Buttons | - | left out: nothing to buy, all is unlocked |
| RetryLastRound | Container/Buttons | CoopDefeatPanel.retryLastRoundButton | read |
| ReviewMapBtn | Container/Buttons | CoopDefeatPanel.reviewMapBtn | read |
| Lightbox | Canvas/CoopDefeatPanel | - | read |
| Button | LoadingObject/LoadingGame | .OnCancel | read |
| NextButton | StatsContainer/NextButton | .OnNextClicked | read |

## BossVictoryUI

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| NextButton | Container/Buttons | .OnNextClicked | read |
| HomeButton | FreeplayBackground/Buttons | BossVictoryPanel.homeBtn | read |
| LeaderboardBtn | FreeplayBackground/Buttons | BossVictoryPanel.leaderboardBtn | read |
| PlayAgain | FreeplayBackground/Buttons | BossVictoryPanel.playAgainBtn | read |
| ReviewMapBtn | FreeplayBackground/Buttons | BossVictoryPanel.reviewMapBtn | read |
| Lightbox | Canvas/BossVictoryPanel | - | read |

## BossDefeatUI

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| ContinueButton | Container/Buttons | BossDefeatPanel.continueButton | read |
| HomeButton | Container/Buttons | BossDefeatPanel.homeBtn | read |
| LeaderboardBtn | Container/Buttons | BossDefeatPanel.leaderboardBtn | read |
| RetryButton | Container/Buttons | BossDefeatPanel.restartButton | read |
| RetryLastRound | Container/Buttons | BossDefeatPanel.retryButton | read |
| ReviewMapBtn | Container/Buttons | BossDefeatPanel.reviewMapBtn | read |
| Lightbox | Canvas/BossDefeatPanel | - | read |
| NextButton | StatsContainer/NextButton | BossDefeatScreen.OnNextClicked | read |

## BossCoopVictoryUI

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| HomeButton | FreeplayBackground/Buttons | BossCoopVictoryScreen.homeBtn | read |
| LeaderboardBtn | FreeplayBackground/Buttons | BossCoopVictoryScreen.leaderboardBtn | read |
| PlayAgain | FreeplayBackground/Buttons | BossCoopVictoryScreen.playAgainBtn | read |
| ReviewMapBtn | FreeplayBackground/Buttons | BossCoopVictoryScreen.reviewMapBtn | read |
| InviteFriendBtn | CoopPlayer_1/Player1 | Player1.inviteFriendBtn | left out: online account and platform services |
| NonInteractableBtn | Player1/InviteFriendBtn (+3) | InviteFriendBtn.nonInteractableButton | left out: online account and platform services |
| InviteFriendBtn | CoopPlayer_2/Player2 | Player2.inviteFriendBtn | left out: online account and platform services |
| InviteFriendBtn | CoopPlayer_3/Player3 | Player3.inviteFriendBtn | left out: online account and platform services |
| InviteFriendBtn | CoopPlayer_4/Player4 | Player4.inviteFriendBtn | left out: online account and platform services |
| NextButton | StatsBackground/Buttons | BossVictoryScreen.OnNextClicked | read |
| Lightbox | Canvas/BossCoopVictoryScreen | - | read |

## InstaTowerUI

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| BuyInstaMonkeysButton | InstaTowerScreen/BuyInstaObj | BuyInstaMonkeysButton.button, InstaTowerScreen.buyInstasBtn | left out: nothing to buy, all is unlocked |
| CollectionViewToggle | Canvas/InstaTowerScreen | CollectionViewToggle.toggle, InstaTowerScreen.collectionViewToggle | read |
| InstaMonkeyCollectionPrefab | InstaTowerScreen/Selections | - | read |
| InstaMonkeyCollectionSiloutte | InstaTowerScreen/Selections | - | read |
| InstaMonkeyTypePrefab | InstaTowerScreen/Selections | InstaMonkeyTypePrefab.selectButton | read |
| Button | SubTitleBox/PageLeftBtn | InstaTowerScreen.arrowLeftBtn | read |
| Button | SubTitleBox/PageRightBtn | InstaTowerScreen.arrowRightBtn | read |

## LevelUpUI

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| NextBtn | LevelUpScreen/JewelBar | LevelUpScreen.OpenNextUnlockScreen | gamepad prompt: ours has its own controller keys (controller.rs) |
| Lightbox1 | LevelUpCanvas/LevelUpScreen | LevelUpScreen.OpenNextUnlockScreen | read (level_up.rs: a click anywhere goes on) |

## CommonForegroundUI

| Button | Where | What the game does | Ours, checked how |
|---|---|---|---|
| Back | ForegroundScreen/Back | Back.button, ForegroundScreen.backBtn | read |
| ChangeHeroButton | ForegroundScreen/ButtonsLayoutGroup | ChangeHero.button, ForegroundScreen.changeHeroButtonBtn | read |
| ModManagerButton | ButtonsLayoutGroup/ModManager | ForegroundScreen.modManagerButton | read |
| PerksButton | ButtonsLayoutGroup/Perks | ForegroundScreen.perksButton, Perks.button | read |
| DEBUGBtn | ForegroundScreen/CashInfo | CashInfo.debugBtn | read |
| Button | CashInfo/MoreBtn | .MoreMonkeyMoneyClicked | read |
| Bg | ForegroundScreen/CoopLobbyPanel | - | read |
| DoubleCashMode | ForegroundScreen/ExtraSettings | ExtraSettings.doubleCashToggle | read |
| FastTrackMode | ForegroundScreen/ExtraSettings | ExtraSettings.fastTrackToggle | read |
| Mods | ForegroundScreen/ExtraSettings | ExtraSettings.modsToggle | read |
| SocialSeasonPerks | ForegroundScreen/ExtraSettings | ExtraSettings.socialPerksToggle | read |
| FriendsButton | ForegroundScreen/Friends | Friends.button | read |
| Button | Knowledge/MorePointsBtn | .BuyKnowledgeClicked | read |
| Button | SocialSeasonsEndGameUI/SocialSeasonsButton | SocialSeasonsEndGameUI.button | left out: events, seasons, teams, leaderboards (DEVIATIONS) |

## Screens left out

Features RustTD6 doesn't have (docs/DEVIATIONS.md), cutscenes and platform screens: AccountManagementUI, AchievementsUI, AdmiralBrickellUnlockUI, AdoraSheRaUnlockUI, AdoraUnlockUI, BeastHandlerUnlockUI, BenjaminUnlockUI, BloonscrapperUnlockUI, BossEventCoopUI, BossRushMapUI, BossRushPlayUI, BossRushVictoryUI, BossTierRewardUI, CTDefeatUI, CaptainChurchillUnlockUI, ChallengeEditorPlay, CollectionEventRewardsUI, CollectionEventUI, ContestedTerritoryMapUI, ContestedTerritoryTileDetailsUI, ContestedTerritoryVictoryUI, CoopMapSelectUI, CoopQuickMatchUI, CoopReplayUI, CorvusUnlockUI, CouchHeroSelectUI, CouchPlaySocialUI, DailyChallengeUI, DailyRewardUI, DanDMonkeHeManUnlockUI, DanDMonkeUnlockUI, DartlingGunnerUnlockUI, DataConflictUI, DesperadoUnlockUI, EtienneUnlockUI, EziliUnlockUI, FeatsUI, FrontierCampfireUI, FrontierCollectionUI, FrontierEncountersUI, FrontierEncountersUpgradesUI, FrontierFastTravelUI, FrontierHomesteadUI, FrontierMainMenuUI, FrontierMapUI, FrontierPosseDetailsUI, FrontierPosseUI, FrontierSaloonEntryUI, FrontierSaloonUI, FrontierSheriffSelectUI, FrontierStoreUI, FrontierTileDefeatUI, FrontierTileVictoryUI, GameEventsUI, GameTypeUI, GeraldoUnlockUI, GwendolinUnlockUI, HeroSkinPurchaseUI, InstaFeaturedMapPlayUI, InstaPowersCollectionUI, LeaderboardRewardsUI, LeaderboardUI, LegendsMainMenuUI, LegendsSelectUI, LevelUpKnowledgeUnlockUI, LevelUpMonkeyMoneyUI, LevelUpTowerUnlockUI, LinkAccountUI, LinkFriendsUI, MapCurationUI, MapEditorUI, MermonkeyUnlockUI, NotificationSettingsUI, ObynGreenfootUnlockUI, ObynSkeletorUnlockUI, OdysseyEditorUI, OdysseyEventUI, OdysseyMapRulesUI, OdysseyVictoryUI, PatFustyUnlockUI, PerksUI, PsiUnlockUI, QuestBrowserUI, QuestSingleUI, QuestUI, QuestVictoryUI, RaceEventUI, RaceVictoryUI, RewardsUI, RogueHeroStatsUI, RogueMainMenuUI, RogueMapUI, RogueNewGameUI, RogueTileDefeatUI, RogueTileVictoryUI, RosaliaUnlockUI, SaudaUnlockUI, SilasUnlockUI, SkywardenUnlockUI, SocialSeasonsEventUI, SocialSeasonsGoalsUI, SocialSeasonsRewardCutsceneUI, StorePurchaseCutsceneUI, StrikerJonesUnlockUI, SupportTools, SweepStakesEventUI, SweepstakesEventEndedUI, TeamEventTitleScreenUI, TeamsBrowserUI, TeamsCreateUI, TeamsStoreUI, TeamsUI, TitleScreenUI, TowerGiftBoxUI, TutorialScreenUI, TwitchSettingsUI, UpdateAnnouncementUI, WebviewBackground.
