# UI parity: every screen against a real 1920x1080 capture

Real captures come from `tools/mod/record.sh` scenarios with `menu` / `menu_shots` (front-end
screens), `end` / `end_shots` (end screens) or `shots` (in-game frames), run only through
`pc_game.sh`, with nothing bought, claimed, spent or changed. The captures stay out of the repo,
in the session scratchpad. Ours: an autotest at `RRBTD6_WINDOW=1920x1080` (`RRBTD6_FRONT=...`,
`RRBTD6_MENU=victory|defeat|coop_victory`, `RRBTD6_END_T`). Intended differences (docs/DEVIATIONS.md)
are left out.

"Compared" means the two pictures were put side by side and read; "captured" alone means only the
real picture exists so far.

| Screen | Real capture | Compared | Open differences |
|---|---|---|---|
| Main menu (MainMenuUI) | 2026-12-22 (Christmas) | 2026-12-30 | matches with the clean setup of 2026-12-30: 13 fixed points of the island at 0 pixels (1920x1080, Christmas), trees, windmill and clouds move. Fixed: the clouds were grey-pink (their texture repeats in BTD6, ours was clamped). Off, Halloween, Easter, Fireworks, 4th of July, Bastille Day looked at (fairy lights, shadows, fountain streams in place), no real picture of them: BTD6 shows only the live event |
| Map select (MapSelectUI) | 2026-12-22 | 2026-12-29 | matches: cards, dots, arrows, difficulty row, toggles; Custom Match is ours |
| Difficulty select | 2026-12-23 (uip2) | 2026-12-23 | the real one had a saved game (Continue Saved Game card) and $XXXX rewards (not loaded yet at 4000 frames); otherwise matching |
| Mode select | 2026-12-23 (uip2: Easy, buttons not shown yet) | 2026-12-23 | not comparable: the real frame shows no mode buttons; capture again later in the clip |
| In-game HUD, top bar | 2026-12-22 (boss game, end frames) | 2026-12-23 | none: lives run under the coin as in the game; boss bar skulls match |
| In-game HUD, tower menu (tower, hero, paragon) | 2026-12-23 (uip3: Dart 0-2-4, Geraldo L20, Dart paragon, Ice 2-0-3) | 2026-12-23 | fixed: "Owned" under a bought upgrade (CurrentUpgrade.UpdateVisuals), pop counts no longer wrap (text wrap had no slack at preferred width); left: the purple Named Monkeys banner and names are the recording profile's; the real Ice 2-0-3 targets First because the recorder places it ready-made (our autotest sets tiers on a placed tower) |
| Pause | 2026-12-23 (uip3) | 2026-12-23 | fixed: title "Medium Difficulty" (SetupCTLogic, no map name), Store (support popup, DEVIATIONS "Store and purchases"), Pet Sounds, sharp backdrop under ClickBG; Disable Nudge Mode left hidden (SetupNudgeLogic shows it on a platform/input check; INFERRED touch screen on the recording PC); Twitch / Game Hints / gear icon are DEVIATIONS |
| Victory | 2026-12-23 (uip2, rewards page) | 2026-12-23 | stats page and summary (END_REOPEN) match; the empty Rewards box now shown as in VictoryScreen.Open |
| Defeat | 2026-12-23 (uip2) | 2026-12-23 | matches with END_LEAKS=Red:1,Ceramic:104; Continue $200 vs Free is the profile (free continue used) |
| Round-end cash | none | no | - |
| Boss victory (BossVictoryUI) | 2026-12-27 (event mode: Phayze, Phayze elite, Lych) | 2026-12-27 | title, card, portraits match; a won challenge has the BossChallenge skull panel and no loot (BossVictoryScreen.Open, isEventMode off; from the code, no real picture of it); an event game's Rewards box is left out (DEVIATIONS) |
| Boss defeat (BossDefeatUI) | 2026-12-22 (5 s: title only) | 2026-12-23 | title matches; card / buttons not in the real 5 s frame. Round, price and Retry From Round were the prefab defaults until 84a28f93c; a co-op boss loss opens it too |
| Co-op victory, co-op boss victory | none | no | ours drawn by autotest only (`RRBTD6_MENU=coop_victory`, `RRBTD6_COOP_ME`, `RRBTD6_COOP_NAME`, `RRBTD6_END_REOPEN` for the freeplay page): a 30-letter name breaks at the character as TMP does (fixed 2026-12-23) |
| Settings (+ sub-pages) | 2026-12-22 (main page) | 2026-12-28 (main page; all five pages ours at 16:9, 16:10, 4:3) | fixed: struck-through volume icons at 0% (MusicVolumeControl), panel 13 px too tall (additionalSettingsContainer off on PC), an empty band under Ambient Map Effects (the Stereo row's room); nothing cut at 16:10 / 4:3 (no real captures of those shapes). Open: whether clicking a volume icon mutes (not decompiled) |
| Heroes | 2026-12-22 | 2026-12-28 | fixed: scroll bars, the list's soft edges, glow of the picked skin, name gradient, cost row |
| Monkey Knowledge | 2026-12-22 | 2026-12-28 | matches; no "Respec All" and full counts: everything is unlocked |
| Powers | 2026-12-22 (still opening) | 2026-12-28 | tabs, card and price row match where the real frame shows them |
| Insta monkeys | 2026-12-22 (never loaded) | 2026-12-29 | not comparable: only the Powers tab with an empty item; capture again |
| Trophy store | 2026-12-22 (wrong screen) | 2026-12-29 | not comparable: the clip still shows the main menu; capture again |
| Achievements | 2026-12-22 | no | - |
| Events | 2026-12-22 | no | - |
| Upgrades (tower upgrade screen) | 2026-12-22 (unloaded placeholders: frame layout only) | 2026-12-28 (all 14 paragon pages, ours) | frame matches; all 14 draw with portrait, name, cost, no missing sprite; no ability badge on a paragon card is the game's (PopulateParagon @0x18054f690 gives it the base tower's abilities); no loaded real picture to diff against |
| Co-op lobby | none | no | - |
| Boss event screen | 2026-12-23 | 2026-12-27 | compared with real pictures |
| Challenge screens | none | no | - |
| Accessibility / Advanced | 2026-12-23 (uip2) | 2026-12-23 | two-pane layout and title are DEVIATIONS "Settings" |
| Extra settings | 2026-12-23 (uip2) | 2026-12-23 | title banner (see below); Small Bosses row: ExtraSettingsScreen.Open shows each row by the profile's unlock (the capture profile lacks it; everything is unlocked here) |
| Hotkeys | 2026-12-23 (uip2) | 2026-12-23 | since 2026-12-30 also the rows HotkeysData.Default (58.2 @0x180decaf0) has below the abilities: the 14 Powers (Shift+1 to Shift+]), and in Advanced the 5 Pro Powers and "Tower Panel Inventory 1-16" (Geraldo's items, Corvus's spells; a loop at the end of Default), unbound; the list scrolls to its last row, Advanced open or closed (2fb6a918d; seen in our pictures); code only, the real picture ends at row 10 (scenario menu_hotkeys); fixed 2026-12-23: HotkeysData.Default keys and columns, red unbound buttons, PowersPatternBg; chords (755a736ea: HotkeysData.Default Ctrl / Shift chords, HotkeyButton modifier match); the three cursor toggles (Assets.Cursor configs: Normal 32 px, NOT MEASURED yet: the real cursor needs reading over the game window at 100 / 125 / 150 % and on a Retina Mac; Large 48, X-Large 76; misc_art 5) plus our size slider under them (an intended extra, DEVIATIONS: keep it; misc_art 6 HandCursorHD for sizes above 76) |
| Language | 2026-12-23 (uip2) | 2026-12-23 | none after the backdrop fix |
| Monkeys (collection) | 2026-12-23 (uip2) | 2026-12-28 | XP stays green (ours: a usage stat; BTD6's is grey unless it can buy an upgrade, MonkeyButton.Init @0x180c09600); the locked Desperado is profile state |
| Play Social | 2026-12-23 (uip2) | 2026-12-28 | DEVIATIONS "Co-op" (Social screen); banner with soft edges (RectMask2D.m_Softness) |
| Content browser | 2026-12-23 (uip2) | 2026-12-28 | fixed: position (SafeArea), italic search hint, "Page X of Y", greyed page arrows at the ends; cards 0.9x (DEVIATIONS) |

All blurred-island menus: the backdrop was vignetted (about half as bright at the edges, a tenth in
the corners); CommonBackgroundScreen.Awake gives vignetteMat only to customBackgroundIn/Out, so the
blur has none (fixed 2026-12-23, now within 4/255).

Title banner (CommonForeground Heading): fixed 2026-12-23 (1814622a9): CommonForegroundUI's
ForegroundAnimations HeadingActive pose puts Heading at (0, -105); banner and text rows now match
the real 1080p frame; ours is still 30 px wider (568-1351 vs 583-1336).

Ability bar and portraits (fresh extraction, 2026-12-23): AbilityModel.icon names files exported
under their tower ("TechBotPro__TechbotLinkAA", the Power towers' "...AA" icons), now found by their
own name. 12 portraits game.json names were never exported (Geraldo's items, the Powers' towers,
EziliTotem, Obyn's Totem): bloon_models 15 exports them to ui/portraits/_named.

Tower panel (2026-12-28): UpgradeObject.SetTier @0x180ab5620 greys (Tier k/Restricted) every slot past
min(CheckRestrictedPath, CheckBlockedPath @0x180ef4780: 2 with another path above 2, else 5); "Max Upgrades"
keeps its prefab outline. The green arrow under the "i" (UpgradeToggleButton) shows only while
TowerToSimulation.hero isn't null (UpdateFromSimInfo @0x180ee76b0) and opens HeroInGameUI (hero_in_game.rs:
OnButtonPress @0x180ee00a0, SetupHeroTiers @0x180b64e30, UpdateXpBar @0x180b65850); no real picture of that
screen yet. Its double portrait (DanDMonke only, HeroPortraitDouble) isn't drawn, as on the Heroes screen.

Window shapes and languages (2026-12-28): 16 screens looked at in 1024x768, 1720x720, German and Russian.
Found: the dark layer behind pause, victory and popups stopped 50 units short of the window's edges (its panel's
SafeArea); Lightbox.Update @0x18083af40 gives it the canvas's size every frame, now in uitree for all of them.
The Play Social banner's ends on wide windows are BTD6's own (BannerMask is 4622.7 wide).

**Hero level screen, DanDMonke (2026-12-28):** the only hero with two portraits (HeroUpgradeDetails.IsMultiPortraitHero @0x180c23cf0).
In a match Open and the switch button both call UpdateDisplay(level 0), and GetHeroPortraitForLevel @0x180b63050 makes that 1: always his
level 1 portrait and the Masqued Macaque's level 3 one (He-Man skin: Adam and He-Man), whatever his level. The form that is out is in
front; the button swaps portraits, level texts ("<id>Transformed Level N Description") and ability icons. The Heroes screen has the
same pair and button (UpdateDoublePortraits @0x180c27e00, at the level picked): not built, BindHeroDetails doesn't decompile whole.

**Ability bar beside the upgrade menu (2026-12-28):** TowerSelectionMenu.Show @0x180edcfb0. A menu on the left moves the bar 1000 units
right in 1/6 s (AbilityPanelLeft; back when it closes) and Row1 gives up room (16:9: 1000 units of width, on either side; 4:3: 550 of
height with one ability on the tower, 850 with more).

**Daily challenge screens:** removed on purpose (DEVIATIONS.md "Removed from BTD6"), nothing to compare.

## Buttons that do nothing (2026-12-28)

`RRBTD6_DEAD_BUTTONS=<frame>` in an automatic run lists the visible buttons no code asks about (`dead_buttons.rs`). A listed one is a lead:
a screen may stop at an earlier test, or look at the row around it. Found so: the speaker beside each volume slider (Settings, pause) is a
mute button in BTD6 (`VolumeControl.SharedOnButtonPressed` @0x180f8db00: nothing, then back to the volume before; a slider dragged to nothing
counts as muted), now built; the Content Browser's gear, now hidden. Leads that are fine: the invisible `PrevTabBtn`/`FakeToggle`/`ToggleContextBtn`
(gamepad prompts), the HUD's hearts, cash and round number (buttons in the prefab, nothing on them), `LikeToggle` (no voting: DEVIATIONS).

## Texts in all 22 languages (2026-12-29)

`RRBTD6_TEXT_CHECK=15` in an automatic run (420 frames) shows one screen in every language, 15 frames each, and prints every text with how far
it runs past its box; `tools/ui/text_check.py <logs>` lists those worse than in English. 41 screens, 14,592 texts. Fixed: Enable and All Mods
in the Mod Manager (a long word was broken in Finnish, Russian and Thai: BTD6's least size there is 55, ours goes lower), and our own texts,
which stayed in the old language on screens already built when the language changed (`lang.rs` build_display). Left as BTD6 has them: the
Knowledge titles in German and Dutch, the Trophy Store tab "Game & UI" in Norwegian, the event line in Russian. Still English: the Mod Manager's
lines about imports ("Not imported yet: ...") and its two group titles.

## Every button, and what plays when it is pressed (2026-12-29)

The table is `buttons.md` (made by `tools/ui/button_table.py` from the game's scenes and `tools/ui/press_all.py`'s runs; make it again, don't edit it).
Found by it: the Trophy Store's filter row (`trophyStoreFilterData`, setup step profile_menu 3), Random selection on Favourites, the info button
(ShowInfoPanel @0x180873be0, PopupScreen.popupImagesSR[29]) and the exclusive groups of items with a `walletIdOverride`; a second click on the selected
Knowledge node closes its panel (BtnClicked @0x180b44760).

The screens' own sounds are every caller of AudioFactory.PlaySoundFromUnity (@0x181882e60), read one by one; `ui_sound.rs` names the classes and each
`ui_sound::play` the method. No click sound in BTD6: the Trophy Store's Favourites tab, Enable, Favourite and Random selection; the co-op lobby and players
panel (ours still plays UIClick01 on the panel). Not wired, as nothing in ours calls it: AddPoint (Knowledge is all bought), friends, mail, purchases.
