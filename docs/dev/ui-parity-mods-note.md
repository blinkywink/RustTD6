# Mods pages and Boss button (branch claude/ui-parity-af6454, 2026-12-24)

Owner's decisions: only the game's Mod Manager and Content Browser remain as mod pages; RustTD6's own
Mods page (mods_entry 3) is removed; the Boss button sits in the main menu's event slot on the right.

Done and tested (unit tests: mod_browser, mod_catalog, advanced, settings_migrations, lang,
whatever_takes_a_click, home_, boss; tools/tests/test_custom_features.py):
- The Content Browser's RustTD6 Mods tab (in place of Odysseys, last, plain text "RustTD6 Mods"):
  cards with installed / update marks, Library, search, the mod page (Add / Update / Remove).
- The Mod Manager: a gear per row (the mod's settings, updates, Remove over the list), Open Mods
  Folder and Reload Mods either side of OK; hand-copied mod folders list there.
- Show Mods Button: "show_mods_button", off by default; the old "show_mods" is dropped once;
  installed mods, their on state and settings survive (settings_migrations test).
- The old page's code is removed (toolbar, list rows, online / community rows, search, code field,
  the co-op room view and frontend's mods_room). Its old-page tests were dropped or moved to the
  details / Mod Manager paths. Dropped on purpose (main's OK): the bulk on/off switch and the
  search over installed mods.
- Co-op boss matches: Restart and Continue proven (scratchpad bossclick runs).
- Picture of the plain-text "RustTD6 Mods" tab (notes folder: ui-parity_content_browser_rusttd6_mods_plain.png).

Not tested yet:
- Solo Boss Challenge: Normal and Elite with a boss other than Bloonarius and a map other than
  Monkey Meadow, Restart, leave and Continue from the save (boss, map, Normal/Elite kept), one
  offline start without cached event data. Use a build that includes pubsync's 4d63eac36.

How to do the solo boss checks (left for the next session, not started):
- Map: the Boss Challenge map grid is picked by a pointer press in a scroll view
  (renderer/src/boss_challenge.rs, `choose_map`: `self.scroll.update(..)` then the Map_<id> under
  the pointer), which RRBTD6_AUTOTEST_CLICKS (main.rs ~583 / ~7988, by node name via `clicked`)
  can't reach. Add an autotest-only hook, e.g. RRBTD6_BOSS_MAP=<map id>, in `BossChallenge::open`
  (boss_challenge.rs:40) setting `self.map`. Boss: clicks ChangeBossBtn, Boss_<Name>, OKButton
  (`pick`). Normal/Elite: BottomBar/DifficultyTabs/Normal|Elite (frontend.rs ~2191, fe.boss_elite).
  Start: BottomBar2/Buttons/StartBossChallengeBtn (Out::Start, frontend.rs ~2162); the overwrite
  question comes from fe.save_warning.open_overwrite.
- Log: main.rs ~2587 prints "autotest: front game round .. boss (family, elite, rounds)" at the
  start; it has no map, so add the map id there (or read the save, below).
- Restart (solo): find the in-game Restart button's node and handler (pause / defeat popups in
  main.rs; grep "Restart" in main.rs and hud.rs); the co-op test used RetryButton + ConfirmButton
  (scratchpad bossclick.sh).
- Continue: the boss save is keyed by saved_games::boss_key(boss) and read by
  saved_games::summary (fields "map", "bossElite", "round"; boss_challenge.rs `update`, ContinueBtn
  -> Out::Continue -> FrontAction::ContinueCustom). Check where saved_games writes it during a
  match (renderer/src/saved_games.rs; pubsync's 4d63eac36 changed it) so the run plays long
  enough to save before leaving.
- Offline: start once with no cached event data (move the boss event cache aside in the test
  copy; boss_event.rs `available` / `challenge_body`).

Not tested here: the solo checks above. The home menu lands only after the owner's yes.

## 2026-12-24 (11:50 stop)
- Play Social: Boss card in Quick Match's slot (BloonariusEventIcon, "BOSS"), opens the Boss
  Challenge screen; its Co-op button makes the boss room. Picture: notes folder
  ui-parity_play_social_boss.png. Not yet driven by controller or clicked through in a run.
- Solo boss checks NOT done: autotest clicks never started a match (screens stay on the Boss
  Challenge page; Change Boss / Normal / Start clicks had no effect, even after frame 480). Next:
  check how autotest clicks reach BossEvent (maybe it needs the door open, fe.boss_door), then
  rerun scratchpad solo_boss.sh (A Normal Lych Alpine Run + Restart, B Elite Vortex Cubism,
  C Continue, D offline).
- Unit tests after the pubsync merge: 118 passed (a66cdef26 + hook).
- CommonForegroundUI brown panel: pubsync applied HeadingActive unconditionally; fixed here in
  5a8a77047 (only for a shown Heading). The 77 lost _borders entries are leftovers.

## 2026-12-24 (menus, controller, co-op session)
- **Why autotest clicks did nothing in menus:** RRBTD6_AUTOTEST_CLICKS was only read in the match
  loop. `autotest_menu_frame` (main.rs) now feeds clicks, RRBTD6_PRESENT_SHOTS and the made-up pad
  while a menu shows; frames count from the start of the run.
- **RRBTD6_AUTOTEST_PAD=frame:Button,...** (controller/mod.rs `scripted`): a made-up controller,
  each button held 5 frames; names South East West North L1 R1 L2 R2 Select Start L3 R3 Up Right
  Down Left. Real pads are ignored during such a run.
- **Text alignment:** 262 of 4,844 prefab texts still hold TMP's old m_textAlignment; the game splits
  it at load (TMP_Text.LoadDefaultSettings @0x183db0a90), uitree.rs does the same.
- tools/coop_soak/run.sh: SOAK_MACBIN / SOAK_LINUXBIN pick a binary under ~/rrbtd6-coop.

## 2026-12-24 (evening): controller stops, solo boss, menu walk

- Controller: a card or row is one stop, X goes to its small buttons (CONTROLLER.md). `RRBTD6_AUTOTEST_STOPS=1` with
  `RRBTD6_PRESENT_SHOTS` prints the places the hand can go (stops | small buttons | left out) at each picture.
- Solo boss, checked in the app: Normal and Elite start, Restart, Continue (`RRBTD6_AUTOTEST_SAVES=1`, else an automatic run
  writes no save), and with no online folder. The Boss card on Play Social leads to the boss page and its Co-op button to a room.
- Fixed there: Continue's Glow stayed white over the button, the save's map was in small letters, a boss room said only
  "Custom Rules" (now the boss), the room code ran under the eye button, Emergency Unlock (Dartling Gunner) had no icon, the
  older RustTD6 Mods page cut its empty text.
- `EmergencyUnlockMkOnAA.png` is the picture for the switched-on state: see Emergency Unlock below.
- Co-op, long matches on Windows + Mac + Linux (build 3ab854cbc, 250 towers, paragons, bosses to round 120), both MATCH on every
  common frame: Vortex on Cubism, won at frame 33,920 (compared to 36,920, the last 3,000 stand still); Lych on Spice Islands with
  60 ms and 1% loss, won at 33,540 (compared to 36,540). There Windows lost its connection at 9,000 (back in 0.5 s) and crashed at
  15,000 (back with one state, 185 KB, 31 frames of its own log missing).
- Menu walk on the Mac (44 screens at 16:9 shape checked earlier, then 4:3 and 21:9): `~/rrbtd6-coop/walk` there (`mwalk.py <prefix>
  <WxH> [screens]`, own copy of the small data files, links for the rest). Its pictures have see-through parts: convert with PIL, `sips`
  mixes them with white. Fixed: a picture that keeps its shape lies at its element's pivot (Unity's PreserveSpriteAspectRatio), a popup
  without a title has no title bar. Not faults: the lighter strip beside a sub-screen's dark layer (SafeArea minLeft / minRight 50) and
  Play Social's banner ending before the edges at 21:9 (its mask is 4622.7 wide).
- **Emergency Unlock is a switch in 58 (P-UNLOCKTOGGLE, RRBTD6_NO_UNLOCKTOGGLE; game.rs `emergency_unlock`, decompile addresses
  there):** the first use sends Locked Dartlings to the cursor, the next one locks them on their points again; the ability is only
  there with a Locked Dartling or while on; its green picture (EmergencyUnlockMkOnAA = iconActive) shows while on; the points are
  saved. Recordings dartling_400_unlock_mk and dartling_040_mk match (one use each: no recording has a second use yet).
  A whole class to check the same way: 58 rules read from an older build's decompile (addresses @0x180e...).
- FrontierTraitsTab (its corners follow the pivot now) never shows: our matches have no Frontier mode.
- **Controller, a whole match on a made-up pad** (Mac, picture notes/menus_1224/controller_whole_match.jpg): menus to the map, RB, stick, A, upgrades,
  round start and fast forward, ability, target, sell, pause, home. Fixed: RT with no ability ready left the hand on the upgrade, so A
  bought it. `RRBTD6_AUTOTEST_PAD` also takes `frame:North*45` (held) and `frame:LeftX=-1*8` (stick), runs at 60 frames a second whatever the
  computer does, and the run then buys nothing and starts no rounds by itself. Scratch script: mpad.py in the Mac's ~/rrbtd6-coop/walk.
- tools/coop_soak: SOAK_POWERS=1 and SOAK_KNOWLEDGE=1 (needs game_mk_all.json in each data root) put Powers, all knowledge and Emergency Unlock in the match.
- **Rules read from an older build:** of the methods our comments cite at an address from before 58.2, 111 have a body of another size in 58.2;
  79 of those have no citation of the 58.2 address. List and script (rerun after a game update; paths inside): manager notes/stale_rules_58.txt and
  stale_rules_58.py. A size difference is a lead, not a fault: the sampled Hero.AddXp only gained a stop at the top level, Tower.GetAppliedCash
  lost its CashIncrease factor (CashIncrease.OnBloonDamaged @0x181030eb0 pays it now, as game.rs P-DOUBLECASH does), and FollowTouchSetting / PursuitSetting gained stayInTowerRange.
- Co-op defeat: 58's Retry Last Round button (on in the prefab, so it stood there dead) is hidden. OPEN: the game shows it past CHIMPS's last
  round (free, once asked first) and in creation mode, and reloads the last round's save (SummaryScreen.RetryLastRound @0x180b932b0,
  OnConfirmRetryLastRound @0x180b92210).
- **The stale rules are all checked** (78 methods against 58.2, result: manager notes/stale_rules_58_result.md). Real differences: Rosalia's
  discount from level 17 (DiscountZone.Filter, RRBTD6_NO_ZONEFILTER, game_data 159: Super Monkeys only with 4 tiers on path 2, Dartlings
  only from tier 4; scenario rosalia_l20_tier_discount to record) and Named Monkeys' pencil, which never shows in co-op. OPEN: the name banner over
  heroes (NAMED_MONKEYS.md) and the Powers menu's own place with a gamepad (BasePowersMenu.Open @0x180e48c70, animationStateOpenGamepad = 6,
  clip PowersSlideOutOpenGamepad: 188 further left, 363 lower): part of the game's console layout, which ours doesn't have.
- **Retry Last Round, solo** (DefeatScreen.Open's state machine 58.2 @0x180b81060; saved_games.rs `can_retry_last_round`): after a defeat past
  CHIMPS's last round, free; the first press in a match asks (rlr_CHIMPStitle), then the last round's map save is loaded. The save is kept in
  memory, since the defeat removes the file. Quests' paid retry isn't here (no quests). Co-op still hides it (no round-start save there).
- **Long co-op match v_1** (Mac host, Windows, Linux; 49b7a1c77; Powers, all knowledge, 3 paragons, 3 heroes, 350 towers, SpiceIslands, to round 150):
  no difference and no resync. Windows dropped at 7,000 and crashed at 14,000, Linux crashed at 22,000, both came back. The Mac reached the
  script's own 6,600 s limit at frame 35,961 and left; Windows took over as host and finished the 42,000 with Linux (41,925 common frames equal).
  A match this full runs at 5 frames a second on them (steps of 65 to 200 ms), so give 42,000 frames SOAK_TIMEOUT=9000.
