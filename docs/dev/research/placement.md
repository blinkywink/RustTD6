# Placing a tower: BTD6 58.2 against ours

Written 2026-12-29 from decompiles of 58.2 (`research/dumps/decomp/InputManager/`, `InGame/`, `ItemPurchaseButton/`,
`TowerPurchaseButton/`, `ShopMenu/`, `MenuManager/`) and our source at c270d8bb0. **No row has been proven by a
recording or by pressing it in either game.** Proof column: **code** = read in the decompile on the game's side and in
our source; **part** = one step of the chain is inferred (said in the row); **unknown** = not established.
Constants were read from GameAssembly.dll or the game data, none guessed. Addresses are 58.2. `main.rs`, `hud.rs` and so
on are in `renderer/src/`. "In hand" = in placement mode; "primed" = chosen in the shop, not yet on the map.

## How the game does it, per frame

`InputManager.Update` 0x180dbf520, in this order:

1. The cursor's ground point (no offset between cursor and tower exists anywhere in it) and `cursorInWorld`.
2. `CursorDown` 0x180db6fe0 / `CursorUp` 0x180db73c0 on the left button's edges.
3. The cursor was in the world last frame and isn't now: `CancelAllPlacementActions` 0x180db4500.
4. `CheckPrimes` 0x180db4ba0: a primed tower whose cursor is in the world enters the hand (`EnterPlacementMode` 0x180db8a90).
5. `entityPositionWorld` follows `cursorMode`: 0 = at the cursor, 1 = moves by 0.33 x the cursor's movement, 2 = stays.
6. The spot is checked (`QueryPlacementPosition` 0x1812c2be0), snapping kept up, the colour set.

So a press or release acts on the position worked out in the **previous** frame.

`cursorInWorld` = `IsCursorInWorld` 0x180dd5cd0: only "is the cursor inside the map rectangle", the 3:2 area beside the
shop (`InGameMapRect.UpdateRect` 0x180b65c30). UI drawn over the map does not count against it.

| Constant | Value | Where |
|---|---|---|
| Pick up again instead of nudging | nearer than 10 units (squared 100) | 0x1843efeb8, `CursorDown` |
| Nudge movement scale | 0.33 | 0x1843f0258, `Update` |
| Snapping: last free spot is dropped | farther than 40 units | `GameData.towerSnappingData.towerSnappingDistance` |
| Snapping: "already there" | 1e-10 (squared) | 0x1843efcf8, `TryPlace` |
| Selection range | 20 | 0x1843efc48 |
| Global colour, spot free / blocked | (1,1,1,1) / (1,0,0,1) | 0x1843efc80 / 0x1843f0130 |

## The table

### Taking a tower

| Action | BTD6 58.2 | Ours | Proof |
|---|---|---|---|
| Press a shop button | The tower is primed on the **press**: `OnPointerDown` 0x180e31c60 -> `ButtonActivated` 0x180e441d0 -> `PrimeTower` 0x180dbc280, which first cancels whatever was in hand and sets `ignoreFirstUp` | Same: primed on the press (`ShopList`, placing.rs; `Action::Prime`) | part: the virtual call to `ButtonActivated` is inferred from the slot order |
| Click a shop button, then click the map | The release over the shop does not cancel (`ignoreFirstUp`: `CheckPrimesOnCursorUp` 0x180db4860). The tower is in hand as soon as the cursor reaches the map; the next click places it | Same (placing.rs) | code (press: as above) |
| Press, drag to the map, release | In hand on reaching the map; the release runs `TryPlace` 0x180dbe8f0 | Same | code |
| Same, but the drag starts along the list or steeper than 45 degrees | Still primed: enters the hand on reaching the map, whatever the path | Same: any path; the list still scrolls | code |
| The list scrolled during the press, released over the shop | `ShopMenu.MenuScrolled` 0x180e37ed0 clears `ignoreFirstUp`, so this release un-primes | Same: `Hand::scrolled` | code |
| Double click on a shop button | Opens the upgrade tree (0x180e44e90), window 0.75 s | Upgrades screen: hud.rs (`shop_tap`) | code |
| Shop button that can't be bought | Does nothing (`GetLockedState` 0x180e44820 is not 5: locked, limit reached or hero out, too expensive, being dragged) | Neither tap nor pull starts it: hud.rs:1640-1651 | code |
| Drop & Lock (Lock & Drop) on | Release never places; only the Confirm button does (`ConfirmPlacementClicked` 0x180db5890) | Same: main.rs:5073, 5092, `placement_buttons.rs` | code |

### Letting go

| Action | BTD6 58.2 | Ours | Proof |
|---|---|---|---|
| Free spot | Placed, hand empty | Same: main.rs:5053-5057 | code |
| Blocked: track, another tower, water for a land tower, land for a water tower, a removable | All alike: `CanPlaceTowerAt` 0x1812c0e80 says no, with no reason, message or sound. The tower **stays in hand, resting red on that spot** (`cursorMode` 2) | Same: main.rs:5091-5100 | code |
| The next press after that | Within 10 units: it follows the cursor again. Elsewhere: dragging nudges it at 0.33. Every release tries again | Same: main.rs:5076-5083, 5016-5024 | code |
| Blocked, Tower Placement Snapping on, a free spot was passed within 40 units | Jumps back to the **last free position it had** (no search for the nearest one), plays UISnap, isn't placed; the next release places it | Same: `snap_place` main.rs:10879, 5029, 5095-5099 | code |
| Blocked, snapping off (default) | No snapping or sliding of any kind | Same | code |
| Over the shop, with a tower that had been on the map | Already cancelled when the cursor left the map | Same | code |
| Over a panel, ability button, pause button, cash or lives drawn on the map | Counts as the map: tries to place under the panel | Same; a mod's own panel keeps the release (ours) | code for the test used; whether a button under the cursor also fires on that release is **unknown** |
| Over the Cancel (X) button | Its click cancels (`CancelClicked` 0x180db47f0). A press on it neither picks up nor nudges | Same: main.rs:5067, 5079, `placement_buttons.rs` | code |
| Cursor leaves the map rectangle, button held or not, also while the tower rests on a blocked spot | **Cancelled at once**; coming back does not bring it back | Same (`Hand::follow`). Menus and popups count as off the map | code |
| Outside the window | Any reported position outside the map rectangle cancels | Same for reported positions | part: whether Unity reports positions outside the window is **unknown** |
| Not enough cash any more at the release | The spot check ignores cash, so the ghost stays "free". On release `CreateTowerAt` 0x1812c1180 returns nothing: the **hand is emptied, nothing placed**, no message (0x180dfc320) | Same: ring ignores cash (`can_place_spot`), the release empties the hand; co-op also shows our "Not enough cash" | code |
| Co-op: blocked spot or too little cash | No message found in the placing code | Helper text "Can't place tower there" / "Not enough cash": main.rs:5043-5051 | part: a message sent from elsewhere isn't ruled out |
| Co-op: another player's area | Areas are shown while placing (`EnterPlacementMode`) | Checked by `coop_area_allows`, `game/coop_areas.rs:82` | game side's exact check here: **unknown** |
| After placing | Nothing selected after a click or a drag (recording ctl_place_ways, 2026-12-29); only the controller path calls `SetSelected` 0x180dbcc00 (0x180dfc320), `TryPlace` 0x180dbe8f0 doesn't | Same (`placing::selects_placed`; `RRBTD6_NO_PLACENOSELECT` for the old way). No tower asks for its point by itself (see "Choosing a spot"). Keyboard placement (hotkey, then click) goes the same way here and may differ if BTD6 does: not recorded | code + recording |
| Keep placing with a modifier key | None: every placement leaves the mode (only the map editor stays in it) | None | code |

### Cancelling and keys

| Action | BTD6 58.2 | Ours | Proof |
|---|---|---|---|
| Esc | Cancels, also when only primed; the pause menu does not open (`MenuManager.ProcessEscape` 0x1818152a0) | Cancels: main.rs:4736 | code |
| Right click | No placing code reads the right button | Cancels: main.rs:4736, wide_view.rs:77 | **unknown**: an input action bound elsewhere isn't ruled out |
| Tower hotkey, empty hand | Same as pressing the shop button; in hand once the cursor is on the map | Same | code |
| Hotkey **held** | Taken again as soon as the hand is empty: holding the key places tower after tower (`CheckShortcutKeys` 0x180dcad80) | Same | code |
| Same hotkey again | Primed anew: the tower goes back to the cursor (`cursorMode` 0). No toggle off | Same | code |
| Another tower's hotkey | Swaps | Swaps | code |
| Hotkey of a tower that can't be bought | Ignored, the tower in hand stays | Same | code |
| Hero hotkey, hero placed | Cancels what is in hand and selects the hero (`HandleHeroShorcutKey` 0x180dd4270) | Same: drops the hand, selects the hero (the next one of several) | code; its blocked case with a selected tower (field +0x28) is **unknown** |
| Pause or any menu or popup opens | Cancels (`InGame.Update` 0x180de4f10) | Cancels: main.rs:10337 | code |
| Round starts | Stays in hand (`RoundStart` 0x180dde4a0 doesn't touch it) | Stays | code |
| Defeat | Nothing in `Lose` 0x180dd6d50; the defeat screen cancels as a menu | Cancelled when that menu opens: main.rs:10337 | part: that the defeat screen counts as an open menu is inferred |

### What is shown

| Action | BTD6 58.2 | Ours | Proof |
|---|---|---|---|
| Tower against cursor | Exactly at the cursor's ground point | Same: main.rs:5017 | code |
| Range circle, free / blocked | Coloured by the valid flag | `range_colours`, render3d.rs:1816 | code (colours: `accessibility-settings.md`); rim width of ours is a guess, render3d.rs:1832 |
| Tower model on a blocked spot | A global shader colour is set to red, `Scene.SetShaderColor` 0x18187acd0 | The model is drawn untinted: main.rs:9357 | **unknown** which shaders use that colour, so whether the model really turns red |
| Copy at the last free spot (snapping on) | Shown while blocked (0x180dbf170) | Same: main.rs:6305-6321 | code |
| UI hidden while placing | Powers menu, abilities, rush, bloon menu, boss UI (`HidePlacementBlockingUI` 0x180dbaed0) | Not compared | **unknown** for ours |
| Sound on a blocked spot | None in this code (only UISnap with snapping) | None | code |

### Edges, touch, controller

| Action | BTD6 58.2 | Ours | Proof |
|---|---|---|---|
| Footprints, track, water, other towers | `Map.CanPlace`, called by `CanPlaceTowerAt` | `Game::can_place`, game.rs:21737, ported from it | code, from earlier work; recorded towers cover spots that were accepted, not refused ones near an edge |
| Water's edge | | P-WATERCLEAR, still open | **unknown** |
| Map edge | Only the nudge is clamped to `Constants.worldXMin/Max`, `worldZMin/Max`; other limits not traced | Same clamp: main.rs:5018-5022 | code for the clamp, rest **unknown** |
| Removables, moving map parts | Not traced for this table | game.rs:21737 | **unknown** |
| Touch, or Disable Nudge Mode on | A release on a blocked spot with snapping on goes to the last free spot **and places there** at once; without it the tower keeps following | Disable Nudge Mode: as the game (2027-01-01, `Frame.no_nudge`). Touch without it: always nudges | code |
| Controller | Nudge off, Drop & Lock ignored, the first release after taking a tower is skipped, the placed tower is selected | Own path (`controller*`) | game: code; ours not compared: **unknown** |

## Differences

The seven certain ones (click in shop then on map; drags along the list; leaving the map; release over UI; cash short;
hotkeys; last frame's position) were made as the game does them on 2026-12-29: `renderer/src/placing.rs`, played frame by
frame in `placing_tests.rs`. Still none played against the real game. A controller keeps its old path (unknown). The hero
key held with its tower already in hand does not prime it again (the game does, every 5 ticks).

Probable, to be recorded first: right click cancels only in ours; a placed tower is selected only in ours; our co-op
messages. None of these is in `docs/DEVIATIONS.md`.

## Testing ours through the real input path

`placing_tests.rs` drives `Hand` and `ShopList` a frame at a time; main.rs's own glue (the map rectangle test, hotkeys,
menus) is not in it. In the whole game `RRBTD6_AUTOTEST_INPUT` (main.rs, needs `RRBTD6_AUTOTEST`) queues mouse moves,
buttons and keys through `macroquad::autotest::push`; a drag is `60:click@1800@400*30,70:move@1500@420,80:move@900@500`.

## Proving BTD6's side with the recorder

SimRecorder **can't do it today**. While it records, `NoPlayerPlacementPatch` (SimRecorder.cs:6135) stops
`EnterPlacementMode`, `IsHotkeyPressed` and `IsHotkeyDown` always read false, and towers are made directly with the
simulation's `CreateTowerAt` (SimRecorder.cs:726), past all of the code above.

A scenario would need:

- A list of steps: frame, cursor (map or screen position), left / right button, keys, shop press by tower id, shop scroll.
- Those three patches off for such a scenario, with the hotkeys answered from the list (0x180df07b0, 0x180df0790).
- The cursor and buttons answered from the list: `InputManager.GetCursorPosition` 0x180dbace0,
  `InputSystemController.GetMouseButtonDown` 0x180521980 and `GetMouseButton` 0x180521ac0. The real mouse must not reach it.
- Shop press: `OnPointerDown` on the button (it also proves the inferred virtual call); scroll: `MenuScrolled`.
- One line per frame from `InputManager`: placement mode, tower mode, tower model, `cursorInWorld` +0x129, `cursorDown` +0x12a,
  `ignoreFirstUp` +0x12c, `cursorPositionWorld` +0x130, `entityPositionWorld` +0x140, `lastValidPosition` +0x148, `cursorMode`
  +0x160, `selected` +0x1f0, and the tower count and cash.

UI clicks go through Unity's EventSystem, not these methods, so "release over a button on the map" and right click need real
window input to be settled.

## The scenarios through our window input (2026-12-29)

`python3 tools/rec/placing_compare.py --play <btd6-game>` plays `tools/mod/scenarios/ctl_place_*.json` through our real input
(`renderer/src/pointer_play.rs`, RRBTD6_PLACE_PLAY with RRBTD6_AUTOTEST) and compares with `research/dumps/recordings/<name>.rec`.
It needs a window and a full local_extracted (HUD and map models) beside the exe: on the Mac, not the regression data.
All 15 ran; **no game recording of them existed yet, so nothing is compared**. Stand-ins are listed in pointer_play.rs; the
cursor over the shop is not compared (ours has no ground point there).

## Towers on supports: what happens (2026-12-29)

Every rule below was read in 58.2's code; the ones ours lacked were made the same day, each with its switch (`RRBTD6_NO_<NAME>`, the
P-NAME in the row), tests in `renderer/src/game/support_tests.rs`. "Ours" names the function in `renderer/src/game.rs`.
Proof: a recording's name, or **unproven** (code only) with the scenario that would settle it (`tools/mod/scenarios/ctl_sup_*.json`,
real towers only). Pontoon, Portable Lake and the Pro Powers are never recorded anew (they would be spent), so their rows stay as they are.

Two kinds of support:

- **Areas a tower makes** (`AddMakeshiftArea`: `CreateArea` 0x18100a740 -> `Map.CreateArea` 0x181292a80): Flagship and Navarch (two decks each),
  Pontoon, Portable Lake, Lake Pro (pool, High Dive, mud). The area remembers its maker; a tower remembers the area it stands on.
- **Zones that change what is there** (`FreezeNearbyWater`, `CreateNearbyWater`): the Ice Monkey's, Silas's and the Ice Paragon's ice on water, the
  5-x-x Mermonkey's water on land. Nothing is made; a tower that leaves the zone is tested again.

### Who may stand there

| Case | BTD6 58.2 | Ours | Proof |
|---|---|---|---|
| Flagship / Navarch decks | Land; small and medium towers; not Banana Farm, Ace, Heli Pilot. `Map.CanPlace` 0x181290f00, `CanHaveTowerSize` 0x18128fe80 (the name **contains** an entry) | Same; it compared the name's end: P-DECKEXCLUDE, `deck_hit_but` | unproven: ctl_sup_flagship_who |
| Edge of a deck | 0.75 x the radius (or a box 0.75 as wide for box footprints) may not cross the outline; 0x1843eff60, 0x1843f02d8 | Ours took any spot whose middle was on it: P-DECKEDGE, `deck_clear` | unproven: ctl_sup_flagship_edges |
| The water's and the ice's edge, box footprints at any edge | The same walk for every area | None for water towers and on ice, circles only: P-WATEREDGE, P-EDGEBOX, `area_half` | unproven for refusals: ctl_sup_ice_sell, ctl_place_grid_water |
| Other towers | Only those less than 5 in height from the area block (deck 37.7 / 21.8, Navarch 16): the ship and the water below don't | P-DECKLEVEL, `overlaps_towers_at` | power_lakepro_refuse_tw (the refused list); decks unproven: ctl_sup_flagship_paragon |
| Height it gets | Area height + the maker's own | The maker's was left out on raised ground: P-DECKHEIGHT | unproven |
| Pontoon: land (not on it: Portable Lake); Lake: water (not: Pontoon); Lake Pro pool: both (not: Pontoon, either Lake) | areaTypes and filterOut of each model | Same | power_lakepro_areas_tw, power_lakepro_refuse_tw; Pontoon, Portable Lake unproven |
| Support on a support: lake on lake, pontoon on pontoon | Refused by the filter; side by side they only need not overlap | Same | power_lakepro_refuse_tw; pontoons unproven |
| Two areas under one spot | The newest one decides (put first in the list) | Same | power_lakepro_areaorder |
| Ice | Water within the zone counts as ice: land towers yes, water towers still yes. Radius 25 (Arctic Wind; 32 with a crosspath), 35 / 42, 45 / 52; other Ice Monkeys only their own spot | Same: `frozen_water_in` | mapmech_frozenover_* use the map's ice, so they don't prove this; cov_pair_198 (a Marine on Arctic Wind's ice) |
| Mermonkey 5-x-x water, radius 32 | Land counts as water too | Same: `made_water_in` | cov_late_r175 (a Piranha) |
| Map platforms (Sanctuary) | Ordinary areas; lifted or gone, `Map.DestroyArea` 0x181295230 | Same: map_logic.rs | map_sanctuary_platforms_r40: one Dart on one platform, two refused |
| Removables | `RemoveableModel` areas block until bought; nothing stands on them | Same | unproven: ctl_place_grid_removables |

### What happens to the towers on it

| Case | BTD6 58.2 | Ours | Proof |
|---|---|---|---|
| Flagship / Navarch sold | Ship paid first, then every tower on it is sold for its own worth, each to its owner. `SellTower` 0x180e251a0, `OnDestroy` 0x18100afd0 | Towers were sold before the ship: P-DECKSOLDLAST, `tops_left` | unproven: ctl_sup_flagship_sell, _topfirst |
| ... with a Super Monkey 4-x-x or 5-x-x on it | It stays, in the air (ignoreAreaChanges): 0x181295230 | It was sold: P-IGNOREAREA, `ignores_areas` | fg_hard_erosion (a Sun Temple on eroding ground); deck unproven: ctl_sup_flagship_super |
| ... in CHIMPS | Nothing can be sold by the player, the ship neither | A ship with towers on it could be: P-DECKSOLDLAST | unproven (the recorder sells past the button) |
| 5-0-0 to 5-1-0 / 5-0-1 | Same outline: nothing changes, 0x18100b140 | Same | unproven: ctl_sup_flagship_paragon |
| Flagship made a Navarch, bought on the ship itself | The decks move; towers stay where and as high as they were (dontDestroyTowersWhenAreaChanges) and still belong to the ship | Same | unproven: ctl_sup_flagship_paragon |
| Flagship given up for a Navarch bought on another ship | Destroyed, not sold; its deck's towers **are** sold, with cash. 0x181085370 | They were left floating: P-DECKSOLDLAST, `remove_sacrificed` | unproven: ctl_sup_flagship_given |
| Flagship or Ice Monkey given to a temple | As above, one tower after the other: 0x181073f00. A temple standing on a ship doesn't take that ship | As above, `temple_upgraded` | unproven: ctl_sup_temple |
| Ship turned by its target, or moved by the map | Decks and towers turn along, 0x180d13750 | Same | unproven: ctl_sup_flagship_turns |
| Pontoon, Lake, Lake Pro sold or used up | Each tower on it is tested again at its spot: it stays if it may stand on what is below (or another area), else it is sold (destroyTowersOnAreaWhenSold off) | All were sold: P-DECKSTAYS | code; power_lakepro_hoversell_tw only shows the carried Dart. Pontoon and Portable Lake **stay unproven** |
| Ice Monkey sold or destroyed | Towers on its ice tested again: land towers sold with cash; those on land, or in another's ice, stay. `ZoneExit` 0x181053c70 | They stayed on the water: P-ICESOLD, `zone_tops` | rt_0584 at 2195 (a Mortar beside a sold Ice 5-0-0 is sold); more: ctl_sup_ice_sell, _two |
| Ice Monkey upgraded | The zone only grows; nobody leaves | Same | unproven: ctl_sup_ice_up |
| Ice Monkey made a Paragon | Its zone is the whole map: towers on the ice of the given-up ones stay too | Same | unproven: ctl_sup_ice_paragon, _given |
| Ice Monkey or Mermonkey carried by a Support Chinook | The zone goes with it, so what it leaves is sold (the Mermonkey's water keeps them while it is carried) | Nothing happened: P-ICESOLD, `lift_tops` | unproven: ctl_sup_ice_lifted. The Flagship, Pontoon and both Lakes can't be carried |
| Mermonkey 5-x-x sold | Water towers on its water on land are sold | They stayed: P-ICESOLD | unproven: ctl_sup_mermonkey |
| The tower on top sold | Only it; its spot is free at once | Same | unproven: ctl_sup_flagship_topfirst |
| The tower on top upgraded, made a Paragon, or given up | No placement test: it stays whatever its size | Same | unproven: ctl_sup_flagship_paragon, ctl_sup_ice_top_up |
| Save and load | Area and tower remember each other (0x18100ae80 / 0x18100b080) | The deck and height were lost: P-SAVESTAND, saved_games.rs | test `random_play_on_supports` |
| Co-op: another player's towers on your ship | You may sell it; theirs are sold and paid to them. No mode or owner test in 0x180e251a0 | The sale was refused: P-COOPDECKSOLD, coop_game.rs | unproven: ctl_sup_coop_flagship |

## Shop and mouse: the rest (2026-12-29)

What the tables above and `ctl_place_*.json` don't cover.

| Action | BTD6 58.2 | Ours | Proof |
|---|---|---|---|
| Cash changes | Each shop tile re-reads its state on the next frame: `ShopMenu.CashChanged` 0x180e358c0, `TowerPurchaseButton.Update` 0x180e45b00 | Every frame, hud.rs | code |
| Too expensive | Tile and icon grey, price red: `TowerPurchaseButton2D.SetNotEnoughCash` 0x180e3f1d0 | Same | code |
| Hero out, or a challenge's limit for the tower reached | Tile and icon grey, **no price**, can't be taken: `GetLockedState` 0x180e44820 gives 3, `SetUnavailable` 0x180e3f240 | The price stayed, and a tower at its limit was not grey and could be taken: P-SHOPUNAVAILABLE | code |
| Locked by a mode or mod | Lock over the tile, no price | Same | code |
| Cash falls below the price with the tower in hand | See "Not enough cash any more" above | Same | ctl_place_cash_spent (not recorded yet) |
| Hero slot, hero in hand, sold again | Free again after the sale (`TowerDestroyed` 0x180e3b430 marks the tiles) | Same | code |
| Clicking a tower | See "Selecting" below | | |
| Click the tower panel's Sell | `Sell` 0x180edc000 -> `InGame.SellTower` 0x180ddea10. No question asked | Same | code |
| Sell in CHIMPS, or a tower that can't be sold | Button grey (`UpdateTower` 0x180edfb80); key and button do nothing, the tower stays selected | Button lit, and the tower was deselected: P-SELLGREY | code |
| Sold in CHIMPS all the same | canAlwaysBeSold: Marine, Paragon Sentries, Creepy Idol, and three Power towers | Refused: P-ALWAYSSOLD | code and the game model |
| Upgrade by key or click | Only when the path's button shows 3 (buy the unlock) or 5 (affordable): `UpgradeTower` 0x180ee0f00, `GetUpgradeStatus` 0x180ef10d0. Too expensive: nothing, no sound. Upgrades with a warning (Sun Temple) ask first | Same (no unlocks here) | code |
| Upgrade button as cash changes | Turns buyable at once, 0x180ef05a0 | Same | code |
| Selecting another tower with one in hand | A click places or nudges; it never selects | Same | ctl_place_select: `selected` equal throughout |
| Tower taken with a tower selected | The selection ends (`EnterPlacementMode`) | Same: main.rs | code |
| Keys while a menu or popup is open, or a talking head speaks | None work: `CheckShortcutKeys` 0x180dcad80 | Menus and popups the same | code; talking heads not compared |
| Pause key with a tower in hand | Opens the pause menu, which empties the hand (Esc only empties the hand) | Same | code |
| Menu opened by its button with a tower in hand | Empties the hand | Same | code |
| Round starts or ends with a tower in hand | Nothing: `RoundEnd` 0x180e3a620 only marks the tiles | Same | code |
| Paused (Drop & Lock or speed) | The hand works by drawn frames, not simulation steps; a pause is always a menu, so nothing is in hand | Same | code |
| Scrolling with the wheel, over the shop | Unity's ScrollRect | Same in kind | speed and glide **unknown** |
| Hover on a shop tile | No code reads it on these buttons (`ItemPurchaseButton` only has press, release, exit, click) | None | code; whether a tooltip is set in the scene is **unknown** |

Certain differences left: none known in these two tables. Not settled: right click (see above).

### A Support Chinook on its way to a tower that is sold

| Case | BTD6 58.2 | Ours | Proof |
|---|---|---|---|
| The tower a Redeploy was going to fetch is sold first | It is sold and paid as usual. For one frame the Heli flies towards (0, 0): its goal is the sold tower's position, zeroed by `TransformBehavior.OnDestroy` 0x181378be0. Then `Redeploy.Process` 0x181188320 ends the trip (`EndRedeploy` 0x1811864f0) and it goes back to its own flight | It flew to the old spot for that frame: P-REDEPLOYGONE, `move_one_heli` | ctl_carried_sell_air, frame 980 (the sale, asked for after 976, lands there: P-RECSELLLANDS in the replay) |

### Start spots where the game's answer and ours differed (DBGCANPLACE, settled 2026-12-29)

Two were ours (P-TIERFOOT), four no question of the spot at all, two a hero who wasn't the chosen one. (The two Super Monkey
maps were named wrongly here before.) DBGCANPLACE now asks with the tower's tiers and says "not asked" for unchecked ones.

| Spot | BTD6 58.2 | Ours |
|---|---|---|
| Glacial Trail, Super Monkey 5-0-1 at (-86, -100), diamondback_defence_elite_t4 | Refused: its own radius is 25, and 0.75 x 25 = 18.75 reaches the ice spikes 15.7 away | Took it with the 0-0-0's radius 11; now refused: P-TIERFOOT, `tier_foot` |
| Dark Castle, Super Monkey 5-2-0 at (-26, -70), diamondback_defence_normal_t4 | Refused: the track is 16.3 away | The same |
| Ascent, Rosalia at (-32, 22), rosalia_l20_tier_price and _discount | Not the spot's doing: she wasn't the profile's hero (no `# profile_hero`), so `TowerInventory.HasInventory` says no in `CreateTowerAt` 0x1812c1180. rosalia_l20_tier_price2, same spot without the placement check: refused too (`# forced 0`) | Takes the spot, right by the code: 21 from every edge. Where she was the hero and the spot was refused (cmb1325, cmb1587, cmb1916) ours refuses it too |
| Monkey Meadow, Darts at (110, -15), (120, -15), (50, -75), (50, -85), power_lakepro_areas_tw slots 5, 6, 8, 9 | Never asked: no `# checked`, so ignorePlacementChecks was on. Each is 5 from the Dart before it (they need 12) | Refuses them: right |

P-TIERFOOT: `Map.CanPlace` 0x181290f00 and `OverlapsOtherEntity` 0x18129cec0 read radius and footprint from the TowerModel in hand and
from the present model of each tower that stands. The export has them for every tier, hero level and Paragon whose own differ from the
0-0-0's (`place_radius`, `foot`; `own_place` in build_game_data.py, game_data step 209), so an update or a mod that changes one needs no code.
In 58.2, of 2088 tiers and 14 Paragons, only the Super Monkey's 4-x-x (radius 20) and 5-x-x (25) differ, both with a box of 37 x 40.
So a standing Sun Temple also keeps more room free than ours did (a Dart 24.5 to its side, not 17), and an Insta Monkey of those
tiers needs more. Proof of the standing half: rt_0667 (cut 582 to 1209), an Engineer 16 from a True Sun God: his throw's position
matches only with the rule. (sim-types, baf3976ba, also names the mini avatars of secret_vengeful_r60 and _r90; on this branch both play the same with and without it.)

## Selecting (2026-12-29)

Read in 58.2; ours: `renderer/src/selecting.rs` (the button), `renderer/src/game/selection.rs` (what is under it), tests in both.

**When** (P-SELECTUP, `RRBTD6_NO_SELECTUP`):

| Case | BTD6 58.2 | Proof |
|---|---|---|
| Press | Selects nothing: `CursorDown` 0x180db6fe0 remembers that it was on the map with no mode on (`wasDownOnScene`) and what was there. The tower pressed on shows its range and outline while the button is down (`SetHovered` 0x180dbc9f0, `UpdateRangeMeshes` 0x180dbefc0) | code; ctl_place_quick step 7 |
| Release | `CursorUp` 0x180db73c0 selects the tower under the cursor **now**, whatever was pressed. No drag distance is looked at | code; ctl_place_quick step 8 |
| Pressed on one tower, released on another | The second | code |
| Released on empty ground | Deselects | code; ctl_place_quick step 14 |
| Released on what is selected | Deselects (`SetSelected` 0x180dbcc00) | code |
| A removable or map machine | Only if the press was on the same one; else deselects | code |
| Pressed or released on UI or off the map | Nothing changes (`HitScene` 0x180dd4be0) | code |
| The click that placed a tower or ended an aiming mode | Selects nothing | code; ctl_place_ways |
| Held on the selected tower over 0.4 s (0x1843efd10) | Its panel closes until the button is let go or leaves it; it stays selected | code |
| `OnSceneHit` (Powers menu, bloon menu, tapped map props) | On the release too, whatever was selected | code |

**What** (P-PICKRADIUS, `RRBTD6_NO_PICKRADIUS`): `Map.GetSelection`, inlined in `Simulation.GetSelection` 0x180bf3240. No collider or mesh: distances
on the ground from the tower's position.

- Reach 20 (0x1843efc48) for every tower, hero and Paragon, whatever its size; the nearest wins, the earlier in the list at an equal distance.
  ctl_place_cash step 15 (16 away: yes), ctl_place_quick step 14 (32: no).
- `(20 - TowerModel.bonusSelectionRadius)` squared: only Portable Lake Pro has one, 75, so 55.
- Planes and helicopters are picked at their runway or pad, not in the air. Only Rosalia (`AirUnitModel.isAirUnitSelectable`) is picked at either place.
- Never: `ignoreTowerForSelection` (drones, carrier planes, Phoenixes, Spectres, the Gyrfalcon ...), and while selection is blocked (P-SELECTBLOCKED).
- Beast Handler pets and the Trance Totem select their parent (P-PICKPARENT, `RRBTD6_NO_PICKPARENT`).
- On supports: the same, height is not looked at. So a tower on a ship's deck is told from the ship by distance only.
- A removable, regrowing removable or machine whose area holds the point is at distance 0: it goes before a tower, but for one standing exactly at the point (popup_4_state_cracked_towers). A `CustomRemoveable` only when
  nothing else is there. An input-blocking area on top (Covered Garden's closed windows) lets nothing through.
- Overclock, Redeploy, Tech Bot, Blood Sacrifice and Door Gunner ask the same method with the same radius.

Data: game_data 210 (`pick_bonus`, `pick_air`, `no_pick` on tiers, `select_parent` on sub-towers). Without it Portable Lake Pro, Rosalia in the air and the
Trance Totem go by the plain rule.

**Mouse and finger**: the same path, `Input.GetMouseButton` for both; nothing in selecting asks which it is. The one branch by platform in
`InputManager.Update` is its last lines: where it is compiled for touch the simulation's cursor is only active while the finger is down (inferred: the check
is a constant in the Windows build). Ours keeps the cursor active; not changed. Placing has its own difference (nudge mode, above).

Compared (`selected` in ten ctl_place_* recordings, lines that differ, switches off -> on): cash 23 -> 0, select 69 -> 0, cash_spent 3 -> 0,
quick 4 -> 3, leave 34 -> 34, the other five 0. What is left in quick (from step 11) and leave (step 42) is placing: ours takes a tower from the
shop there and the game doesn't, and the other way round, so the tower counts already differ.

Aiming acts on the release too since 2026-12-30: "Choosing a spot". Open: Geraldo's items keep the old reach (their check isn't read). `denySellIfStackedTowers` removables with towers on them can't be picked in the game; our
map data has no such field. Order at an exactly equal distance is taken as creation order. Everything marked only "code" has no recording:
`ctl_place_pick.json` (reach 19.5 / 20.5, press and release apart, the hold) is ready.

## Choosing a spot (2026-12-30)

Read in 58.2; ours: `renderer/src/aiming.rs` (one state for every such mode, with tests). Read from code first; proven since by the recordings `ctl_target_*`
(2026-12-30, the replay plays their mouse through aiming.rs: `renderer/src/game/rec_pointer.rs`, P-RECAIM, `RRBTD6_NO_RECAIM`). **Not proven: Redeploy.**
ctl_target_redeploy pressed 2 (Support Drop, not ready); the recorder answers for Shift + 2 as well, so it put down a MOAB Mine. `ctl_target_redeploy1.json` presses 1: to record.
The recorder's `escape` key never reaches the game (the mode went on in _mortar and _patrol), so Escape is from code only.
Scenarios ready: `ctl_target_*.json` (their panel buttons are `map_actions` of kind "press", abilities are number keys).

**No targeting starts by itself.** Every aiming mode goes through `PrimeCustomInput` 0x180dbbea0, and only panel buttons and abilities call it. Ours asked for a
point right after placing a set-point tower: removed.

| Tower | First spot | How it is changed | Helper text | Mode ends | Ours |
|---|---|---|---|---|---|
| Mortar | `Map.GetTrackStartPoint(40)`, by itself | Target button, one release | MortarMessage | After one valid spot | Same (was: asked after placing, acted on the press) |
| Dartling "Locked", Sentry Paragon | Where the pointer was last | Target button | MortarMessage | One spot | Same |
| Heli Lock In Place | 10 ahead of the helicopter | Target button | MortarMessage | One spot | Same |
| Heli, Bloonscrapper Patrol Points | Lake Pro: tower -/+ range; others the map's thirds, y 0 | Target button, two releases; the first is marked | Patrol Message | After the second | Same |
| Ace Centered Path | Map centre | Target button, one release, anywhere | Set Center | One spot | Same |
| Spike Factory set target, Mermonkey, other set points with a default | Set point: visible track in range where `startWithClosestTrackPoint`; else none until set | Target button, inside the range only | MortarMessage | One spot | Same |
| Necromancer, Magus Perfectus | None set (first spot not checked for this table) | Own button, inside the range only; the old mark is hidden meanwhile | MortarMessage | One spot | Same |
| Beast Handler | None until set | Spot button; moving and merging have their own buttons | own | One valid pick | Same, but no pet ghost in hand |
| Tech Bot ambush | None | Panel button | TechBotSetAmbushInstruction | One spot | Same |
| Desperado, Village | No spot to set | | | | Same |
| Hero and other abilities with a spot, Powers, items | | Ability button or key; Powers can be dragged out | own | One valid spot | On the release now; Geraldo's item mode (0x180db8560) not read |

Carried and support towers have no rule of their own.

In every mode:

| Case | BTD6 58.2 | Ours |
|---|---|---|
| Button | The release (`CursorUp` 0x180db73c0), wherever it was pressed; the click that opened the mode doesn't count, a dragged Power's does. Redeploy's and Door Gunner's tower: the press (`CursorDown`) | Same: `RRBTD6_NO_AIMUP`, `RRBTD6_NO_PICKPRESS` |
| Refused spot | InvalidTarget (0x180e10330), the mode stays | Same |
| Selection | Taken away while aiming, back at the end (`EnterCustomMode` 0x180db8380, `ExitCustomMode` 0x180db9a90); a Power drops it for good (0x180db8c70) | Same |
| Another tower clicked | Only sets the spot there | Same |
| Same button again | Starts over (`CancelAllPlacementActions` 0x180db4500 first) | Same |
| Shop, Escape, Cancel button, cursor off the map | Cancel; the old spot stays | Same: `RRBTD6_NO_AIMLEAVE` for the last |
| Right click | Nothing in the code reads it | Cancels (kept as it was) |
| Drawn | Marker at the cursor, its invalid picture on a refused spot, the old spot's marker, the range where only spots in range count; no line | Same |
| Tower deselected, not aiming | Marker hidden | Same |
| Mouse and finger | One path; with a finger the marker shows only while it is down (inferred) | One path; the marker stays |

### Choosing a tower

Every valid tower wears its model's `selectionObjectPath` while the mode is on; a click looks within 20 of it. A listed tower ends the mode, another only puts up
the message, empty ground does nothing (P-PICKMARK `RRBTD6_NO_PICKMARK`, P-PICKREFUSED `RRBTD6_NO_PICKREFUSED`).

| Input | Marker | Refused |
|---|---|---|
| Overclock, Take Aim | OverclockTowerMarker, TakeAimTowerMarker | InvalidTarget |
| Blood Sacrifice (ends if Adora is gone) | BloodSacrificeTowerMarker | InvalidTarget |
| Redeploy (Heli; Dan D'Monke) until the tower is taken | SelectedTowerMarker | Heli Pilot Redeploy Message Banned; DanDMonkeTeleportInvalidTarget |
| Door Gunner (Heli; Hoverducky) | SelectedTowerMarker | DoorGunnerDenied; HoverduckyDenied |
| Tech Bot Link (lists: `GetCustomInputData` 0x181195690) | TechBotSelectedTowerMarker | Tower is already linked; Tower must have an ability; else Cannot link to this tower |
| Tech Bot Unlink | TechBotSelectedTowerMarker | Cannot link to this tower |
| Banana Farmer Pro (every Banana Farm, owner not asked; none: "Needs Banana Farm", 3 s) | TechBotSelectedTowerMarker | InvalidTarget |
| Beast Handler merge | BeastHandlerSelectedTowerMarker | CannotMergeToTower |

**Link line** (P-LINKLINE, `RRBTD6_NO_LINKLINE`; `CheckConnectedDisplay` 0x1811950e0, 0x1810103a0): with the Tech Bot or farmer selected its linked towers wear the
marker and `TechBotLineMarker` dots run to each; with a linked tower selected only its line shows. Dots stand still, from 6 inside each end, 9 or a little more apart
(`floor(run / 9) + 1`), none where run < 9.

SelectedTowerMarker, BloodSacrificeTowerMarker and TechBotSelectedTowerMarker come with pending_models 18; an older extraction shows no marker for them.

Open: Redeploy, moving a beast and Darkshift put a ghost in the hand (`EnterPlacementMode`), ours only takes the release at the cursor; a release over a panel
drawn on the map counts as the map in the game.
