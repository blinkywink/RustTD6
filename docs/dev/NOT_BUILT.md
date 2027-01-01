# What BTD6 58.2 has and RustTD6 doesn't

Rewritten 2026-12-28 on 0fa309e87. How it was checked: the game's own lists (every model type of the 58.2 GameModel, every script
of the 91 map scenes, Powers, Knowledge, Trophy Store items, screens) against the names in `renderer/src` and `tools/assets`, then the
game's code for what was left. "Works" means built and used; whether it is frame-exact is the recordings' business (`research/coverage.md`).
**Not on the list on purpose:** everything in `docs/DEVIATIONS.md` (removed screens and modes, no account, everything unlocked), Golden Bloons, teams.

Size: S = one rule or one screen part, M = a few rules with new data, L = a system of its own.

## Missing: a player can notice

| # | What | How a player notices | Size |
|---|---|---|---|
| 7 | **Diamondback** (the seventh boss) | says it isn't available | L; branch `claude/boss-diamondback` has a start |

## Missing: small or only for the eye

- **Advanced search filters** of the Content Browser (the gear beside the search, `AdvancedSearchPanel`): not built, so the gear is hidden
  (`mod_browser.rs`, manager's decision 2026-12-28). Size M.
- Map display: conveyor / belt textures turning round in Reverse (Workshop, Tinkerton), the Four
  Circles clock, Candy Falls' checker, props that open for a round (Cornfield, Dark Castle, Workshop), Dark Dungeons' statue animation.
- What a map moves by script and not by an Animator (counted 2026-12-29, all only for the eye): `ScrollTexture` (water ripples, lava, belts: 80 on 17 maps; Workshop's
  and Tinkerton's turn round in Reverse, `ScrollTextureChangeAction`), `CustomRotationAnimator` (5,400 leaves and flowers swaying by about 3.6 degrees, 85 maps),
  `CustomMoveAnimator`, `CustomScaleAnimator`, `CustomColorAnimator` (ghosts, wisps; 200), `CustomRotationSimple` and `RotateDisplayModel` (watermills,
  helicopter rotors; 40), `EyesBlink`, Workshop's countdown text (`GizmoTimeDisplay`). map_motion.rs `Script` already plays spin / turn / move for the boss scenes.
- (The Bloonchipper pet Scrapyard gives is unlocked for everyone here. No map uses playOnStart.)
- Tower display: Sniper Paragon's aim beam, the bird's red mark on a bad spot, the "no grab" effect, the beast's "buffed" text, ammo effect on a Sniper, the ring under
  a selected tower, the Great White's growth steps, the hand-over effect of the rabbit; shop sounds of Corvus and Geraldo. Current list: `research/visual-parity.md`.
- Mod Editor: Icon Studio, display picker, round set edits, Advanced editor, new towers, layers (screen by screen: `research/mod-maker-ui.md`).
- Creator Hub: challenges, Odysseys and maps can't be made there (Custom Match makes rules for own games).
- Community maps: some corner and edge art.
- Co-op: the "waiting for other players" pop-up as a guest whose host stalls sees it.
- Only in Legends (removed): Dynamite, Glass, Retribution and Ringleader bloons, Frontier's zones, potions and Sheriff.

## Works

Built 2026-12-28 (was 1, 2, 3, 6, 8, 12, 13; `history/sim-fixes-done.md` "Gaps for 1.0, first batch"): Three Mines Around's ore
veins, Silas's levels 8 and 13, Mushroom Grotto's fifth mushroom, Ancient Portal's hero zone, Fit Farmers, Ambush Tech,
Sun's Enlightenment with the game's own temple window; a saved game keeps the Monkey Knowledge it was made with; and a bought obstacle that stayed visible on about 30 maps.

| Area | State |
|---|---|
| Modes | all 17 of BTD6 (three difficulties, their sub-modes, CHIMPS, sandbox) and freeplay |
| Maps | all 91 of the map set, with obstacles (129 of the 136), moving platforms, regrowing obstacles, machines, trains, secrets that change the game |
| Towers and heroes | 27 towers, all upgrades and crosspaths; 18 heroes, levels 1 to 20; gaps are 2 to 5 above |
| Paragons | all 14, degrees, sacrifices, abilities, degree parts |
| Powers | all but Frontier's two potions, Pro Powers with their upgrades |
| Insta Monkeys | earned, collected, placed in single player and co-op |
| Geraldo's shop | all 16 items |
| Monkey Knowledge | all 145 items have a switch; 160 of their 171 effects are read by name, 6 of the rest are only buff icons (see 13) |
| Bosses | 6 of 7, normal and Elite, five tiers, alone and in co-op, records; not Diamondback |
| Saved games | one per map as BTD6; see 6 |
| Trophy Store | avatars, banners, bloon looks, pops, pets, props, hero and power skins, music, co-op emotes, named monkeys |
| Content Browser | community challenges, maps, mods without an account |
| Medals | per map and mode, black CHIMPS too |
| Settings, hotkeys, languages, pause, end screens, co-op | built; picture by picture state in `research/ui-parity.md` |

## How to check again

`python -I tools/assets/audit_behaviors.py [--heroes]` and `audit_visuals.py --all` (run where `local_extracted` is) list model types nobody
names; a name there is a lead, not a gap: many are read by pattern. For maps compare the `type`s in `maps/<key>/mechanics.json` with
`tools/assets/export_map_mechanics.py`.
Both read the packed model since 2026-12-28 (needs `zstandard`: `tools/.venv`). Until then `audit_visuals.py` skipped its third check without a word, so
its earlier "nothing missing" proves nothing; the 23 effect and display types it names now haven't been looked into one by one.
