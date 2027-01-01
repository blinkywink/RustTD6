# Menu walk: every control of every screen pressed

`tools/menu_walk.py` opens each screen offscreen (Mac, no network) and `renderer/src/walk.rs` presses what the node
tree shows, through the normal input path. `tools/menu_walk_ok.txt` lists what looks like a fault and is none.

    python3 tools/menu_walk.py --exe <game> --data <local_extracted> --out <folder> [--only a,b] [--deep N]

Up to six of a kind are pressed (`--same`). First round: 1920x1080, English, mouse, one press deep.

| Screen | Pressed | Wrong | Fixed | Compared with |
|---|---|---|---|---|
| Custom Rules | 49 | Difficulty and Game Mode of a match alone couldn't be changed (always Medium Standard); presets forgot them | yes | ChallengeEditor.SetupUI @0x180c85630 |
| Rules: Monkeys Available | 132 | + and - only worked on their inner edge | yes | DCModTowerDisplay.PlusClicked |
| Rules: Tower Restrictions | 46 | Lists didn't scroll, limits not each player's | yes | [challenge-editor-towers](challenge-editor-towers.md) |
| Rules: Modifiers, Mods, Presets | 26, 2, 5 | - | | |
| Hotkeys | 86 | Last rows out of reach; a waiting row blocked every other row and Back; a taken key was swapped, not cleared; no Save / Revert | yes | HotkeysScreen.OnStartChangingHotkey @0x1808abaf0, ChangeField @0x1808aad50, OverrideClose @0x1808ac710 |
| Advanced, Extras | 61, 8 | A drag flipped switches; no scrolling by finger | yes | Unity ScrollRect |
| Trophy Store, Inventory: each tab and its items | 74 | The info button did nothing; the heart on a tile did nothing (only the tick below worked) | yes | TrophyStoreScreen.ShowInfoPanel @0x180873be0, TrophyItemPanel.ToggleFavorited @0x180852940 |
| Join Match | 3 | The code field didn't show it was active | yes | TMP_InputField (caret) |
| Main, Maps, Heroes, Monkeys | 12, 39, 43, 14 | - | | |
| Difficulty, Modes (Medium, Hard) | 10, 11, 14 | - | | |
| Settings, Language | 15, 23 | - | | |
| Content Browser, Creator, Mods, Mailbox | 13, 6, 6, 1 | - (no network: lists empty) | | |
| Knowledge, the six trees | 8, 145 | - | | |
| Powers, its info, a Pro power's upgrades | 33, 5, 13 | A Pro power's Upgrades button did nothing | yes | PowersSelectScreen.PopulateProUpgrades @0x180c110f0, SelectUpgrade @0x180c12b40, OverrideClose @0x180c10ff0 |
| Insta Monkeys | 30 | - (a monkey you own nothing of can't be pressed in BTD6 either) | | InstaTowerTypeDisplay.UpdateDisplay @0x180c053f0 |
| Social, Boss rules | 6, 1 | - | | |
| Jukebox | 95 | - (+ and - pressed by hand) | | |
| Co-op lobby | 21 | - | | |
| Profile | 68 | "Shared 0/7" in English everywhere; BTD6 says "Sharing 0/7" in each language | yes | PlayerStatsScreen.PopulateStats @0x180f6a790, text PlayerStatsSharing |

## Hotkeys, as BTD6 does it

- A row clicked reads `<press any key>`; clicking another row gives the first its key back. Escape cancels.
- A key another row has leaves that row empty (red). Changed rows are lit until saved.
- Back cancels the waiting row and leaves; with changes it asks Save / Revert first.
- Ctrl, Shift or Alt pressed: the row reads `Shift + <next>` for 2 seconds, held or not. The next key goes with it; without
  one the modifier itself is bound (BindWithModifier @0x1808aa900, HotkeyTimeout @0x1808aafd0).

## Languages and window shapes (2026-12-30)

All 32 screens opened, nothing cut off, overlapping or out of its box: Finnish, German, Russian (1920x1080), and English at 1440x1080.
(Not each page a press opens.) 2560x1080: 31 of the 32 when this was written. Advanced Options' title is translated now.
Texts equal in English and Finnish were read through (`--english`): only names, keys and our own Mods pages are left.

## Lists against the game's data

| List | Shown | Data |
|---|---|---|
| Heroes | 18 | 18 |
| Rules: monkeys, heroes | 27, 18 | 27, 18 |
| Maps | 17 pages of six | 91 maps, 26 + 27 + 24 + 14: 17 pages |
| Powers | 24 | 26, of which the game hides SpookyCreature and DungeonStatue |
| Bosses in the rules | 6 | 6 |
| Trophy Store, Inventory | 449 | 449 |
| Insta Monkeys | 27 | 27 |
| Knowledge | 32, 32, 25, 28, 13, 15 | 145 |

## Finger and controller

- Finger (`--finger`): Main, Maps, Heroes, Settings, Advanced, Hotkeys, Extras, Powers and the rules with their monkeys and restrictions pressed and scrolled, no fault.
- Controller (`--pad`): the walker's `nopad` only works out where the D-pad would lead, and in long lists it counts a cell's two nodes
  as two places. `RRBTD6_AUTOTEST_PAD=crawl` really presses every way from every button and prints "pad crawl: all ways taken, N of N":
  2026-12-31 rules 44 of 44, their monkeys 101, restrictions 44, modifiers 13, presets 6. So none of the rules' `nopad` entries is a fault,
  but one was found: up in the included monkeys the list stood still once the hand reached its edge, under the banner, where it
  takes no wheel (the list was then given up for good). The hand now waits further inside (`EDGE`, controller/menu.rs).

## Second whole walk (2026-12-30, after part 4)

- Boss event pages with a made-up event of our own (`boss_event()` in menu_walk.py): page, picker, play panel, rules. The page and the
  picker count down to the last start (event end less canStartUpTo), as BossEventScreen.Update @0x180d23ee0 does.
- Fixed: Back on the presets page also pressed the editor's map under it (the release of a press that had already turned the page).
- The walker names seven shared stats as the reason the rest do nothing (PlayerStatsScreen.Stat_OnSelect caps them).

## Controller, the rest (2026-12-31)

- `--pad` over rules, restrictions, boss event and co-op lobby: 117 presses, 0 faults. `RRBTD6_AUTOTEST_PAD=crawl` (the D-pad really pressed):
  rules 44 of 44 buttons reached, towers 101 of 101, restrictions 44 of 44, modifiers 13 of 13, presets 6 of 6, mods 1 of 1.
- The 27 "unreachable" monkeys of the restrictions page were two nodes of one cell, out of sight; the walker counts such a pair once now.
- Fixed: Advanced Options closes on a click beside its panel (the prefab's `AccessibilitySettings/Close` calls OkClicked). Its effects
  icon (OnSliderToggle @0x18083abe0) isn't in our two-pane page (DEVIATIONS "Settings"); the slider at 0 does the same.
- Fixed: the boss event page showed Ranked and Leaderboards buttons that did nothing; both are left out here (DEVIATIONS) and hidden.

## Not walked yet

A phone's window was not opened itself: its shape lies between 1920x1080 and 2560x1080, which were.
