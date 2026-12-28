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
| Main menu (MainMenuUI) | 2026-12-22 | no | - |
| Map select (MapSelectUI) | 2026-12-22 | no | - |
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
| Heroes | 2026-12-22 | no | - |
| Monkey Knowledge | 2026-12-22 | no | - |
| Powers | 2026-12-22 | no | - |
| Insta monkeys | 2026-12-22 | no | - |
| Trophy store | 2026-12-22 | no | - |
| Achievements | 2026-12-22 | no | - |
| Events | 2026-12-22 | no | - |
| Upgrades (tower upgrade screen) | 2026-12-22 (unloaded placeholders: frame layout only) | 2026-12-28 (all 14 paragon pages, ours) | frame matches; all 14 draw with portrait, name, cost, no missing sprite; no ability badge on a paragon card is the game's (PopulateParagon @0x18054f690 gives it the base tower's abilities); no loaded real picture to diff against |
| Co-op lobby | none | no | - |
| Boss event screen | 2026-12-23 (uip2: no event data, challenge mode) | no | not comparable to our event-mode autotest |
| Challenge screens | none | no | - |
| Accessibility / Advanced | 2026-12-23 (uip2) | 2026-12-23 | two-pane layout and title are DEVIATIONS "Settings" |
| Extra settings | 2026-12-23 (uip2) | 2026-12-23 | title banner (see below); Small Bosses row: ExtraSettingsScreen.Open shows each row by the profile's unlock (the capture profile lacks it; everything is unlocked here) |
| Hotkeys | 2026-12-23 (uip2) | 2026-12-23 | fixed 2026-12-23: HotkeysData.Default keys and columns, red unbound buttons, PowersPatternBg; chords (755a736ea: HotkeysData.Default Ctrl / Shift chords, HotkeyButton modifier match); the three cursor toggles (Assets.Cursor configs: Normal 32 px, NOT MEASURED yet: the real cursor needs reading over the game window at 100 / 125 / 150 % and on a Retina Mac; Large 48, X-Large 76; misc_art 5) plus our size slider under them (an intended extra, DEVIATIONS: keep it; misc_art 6 HandCursorHD for sizes above 76) |
| Language | 2026-12-23 (uip2) | 2026-12-23 | none after the backdrop fix |
| Monkeys (collection) | 2026-12-23 (uip2) | 2026-12-23 | XP and the locked Desperado are profile state (everything unlocked here) |
| Play Social | 2026-12-23 (uip2) | 2026-12-23 | DEVIATIONS "Co-op" (Social screen); accolade button hidden (89cd7ec33) |
| Content browser | 2026-12-23 (uip2) | no | - |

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
