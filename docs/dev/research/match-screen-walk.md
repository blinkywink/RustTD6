# The match screen, used as a player does (solo)

`tools/match_walk.py` plays the hidden app through its own mouse, keys and touch (`renderer/src/drive.rs`, RRBTD6_DRIVE) from the
home screen, and checks screen, match and sounds after every step. One case: `--only <case>`; a script of one's own: `--script`.
On the Mac: build the app, then `python3 -I tools/match_walk.py --exe <btd6-game> --data <local_extracted> --out <folder>`.
`monkey` presses at random (often two things in a frame) and checks what must always hold; its trail is in `monkey.trail.txt`.

## Faults, biggest for a player first

| What a player saw | Cause | State |
|---|---|---|
| Review Map on the end screen, back, then Continue or Freeplay: no shop, no Go button, the match can't go on | hud.rs hid them for the review and never showed them again | FIXED, `defeat` and `victory` cases |
| After a Sun Temple's sacrifices the panel closes or shows another tower; Sell and Upgrade would act on that one | the selection was a place in the tower list, and sacrifices didn't tell it they had left | FIXED (`same_tower`), `temple` case, unit test |
| Pause, or Cancel in the Paragon question, closes the tower's panel | a menu cleared the selection. 58.2: MenuManager.OpenPauseMenu @0x181814c60 and InputManager.CancelAllPlacementActions @0x180db4500 leave it | FIXED, `panel` and `paragon` cases |
| Escape with Geraldo's shop open closes only the shop; Corvus's spellbook and panel go together | a branch of our own. 58.2: MenuManager.ProcessEscape @0x1818152a0 calls CancelSelection @0x180db4850 once | FIXED, `hero_books` case |
| Beast Handler's button to move a beast is an empty white square | the prefab's picture is empty, the game sets BeastHandlerPetModel.genericIcon: TSMThemeBeastHandler.UpdateMoveButtonVisibility @0x180ee4d50 | FIXED, seen in `beasts`' picture |
| Sandbox with its Powers open: a click on a Power sends a bloon, even a MOAB | the bloon list behind the panel took the click too | FIXED, `sandbox` case |
| Boss match begun again: until the first round it says when the lost match's boss was due ("1 Round", not 39) | the text was only renewed while a round ran | FIXED, `boss_end` case |
| Co-op: pop-ups, pause and end screens cut to the map's area | coop_hud.rs left its clip on | FIXED, every `coop_*` case checks the clip |
| Co-op: "Game Continued" / "Game Restarted" unseen under an open menu | drawn after the menu had ended the frame | FIXED (PopupScreen.ShowPopup is above the menus), `coop_interrupted` |
| Co-op: the connection goes while the pause menu, Upgrades or an end screen is open: no "Rejoining...", no "Disconnected", no Rejoin | the same: `coop_popups!` in main.rs is now drawn over the menu too, which takes nothing meanwhile | FIXED, `coop_cut`, `coop_lost` |
| Co-op: cut off on the Defeat screen: "Disconnected" without Rejoin, though the others can Continue | the ticket went with the loss and only came back with the Continue | FIXED, `coop_lost` |
| Co-op: "Connection was lost: you now follow X's game" gone at once | "has rejoined the game" of the same moment took its place | FIXED (stays 6 s), tools/coop_soak/follow.py |
| Co-op: a player loads for more than 30 s (its Knowledge models being built): every guest is dropped as the match starts | the host's "my own game stands still" clock (GAME_STILL) ran while it waited for them; and the start itself gave up after 45 s | FIXED (the clock runs from the match's start; LOADING 240 s), `coop_slow_load`, coop test a_match_starts_after_a_player_loaded_for_long |
| Lock & Drop: confirm / cancel "off screen" in Sandbox and Half Cash | no fault: hidden until the pointer is over the map (BTD6's Idle clip parks them outside); then in the same place in every mode, and both work | `confirm_buttons` |

## Walked, as 58.2

- Shop: tile, change, Escape, too dear, last cash; two clicks in a frame place one tower; a double click on a tile opens its upgrades (the game has TowerPurchaseButton.OnItemDoubleClickedEvent @0x180e44e90).
- Panel: prices, last cash, too dear, click and key in one frame, targeting both ways, five clicks on Sell, Sell and upgrade in one frame.
- Go, speed, Space, Auto Start on and off, pause stands still, wild clicks on pause.
- Defeat: Review Map, Continue with Cancel and repeated OK. CHIMPS: no Powers, no sale, no Continue.
- Hero: one only, levels at their price, repeated clicks, sale, bought again.
- A game closed in a round: offered, and played on from the round's start with its towers and lives.

- Paragon question: repeated upgrade clicks stop at it, Cancel buys nothing, repeated OK buys one.
- Hero abilities: refused while they cool down after a level, then used once, with their sound.
- Bank (repeated Collect pays once), Mortar Set Target and Escape, ways to target of Ace, Heli and Dartling: `panels` case.
- Sandbox: bloons, a round, Destroy Bloons and Monkeys, its Powers open. Touch: tap and drag to place, panel, upgrade, Go, pause.
- Geraldo: an item in the hand is free, placed it is paid once and gone from the shop. Corvus: no cast without mana, a cast takes it (`hero_books`).
- Two Beast Handlers: a beast moved, Merge from the info panel. Boss Challenge from the home screen: counted down, comes at 40, pause, beaten, the next told.
- Freeplay at rounds 60, 99 and 139: the rounds go on, round and cash shown right.
- Every Power of the profile used in a match (`powers`), all but the Pontoon, which needs water; Cave Monkey is silent, as its 58.2 model.
- Bloonscrapper: targeting, scrap, deposit. Bosses at 40, 60, 80, 100; "X has defeated you" is said even when the bloons before it won, as BossDefeatScreen.Open @0x180b5a500.
- Victory: Next, Review Map and back, repeated Freeplay clicks. Every mode in `MODES`: cash, lives, rounds, Home.

"Walked" means it did what the case expects. Only rows and lines that name a method were compared with the game's code.

## Co-op (two copies where nothing else is said, `coop_*` cases)

- Place, look, upgrade, sell with the other's panel open; Go; abilities of both; a pause is one's own.
- Continue by the guest and by the host, Restart; with the other in pause, Review Map, the question, a tower in the hand, Upgrades.
- Continue with the guest or the host missing; the guest back into the continued match. Host or guest leaves for good.
- Victory: Next, Review Map and back, Freeplay once both pressed it.
- `boss_last`: the fifth boss beaten (the driver lowers its health, `set` boss), victory screen, Review Map, Home.
- `coop_paragon`, `coop_temple`: towers of both players go in, only the presser pays, the other's panel closes with its tower.
- `coop_tower_looks`, `coop_tower_looks_back`: each Bomb Shooter in its owner's shot skin on both screens; the second with the guest
  out and back by Rejoin, who must get the match's state itself.
- `coop_looks`: one player's bee MOABs and the other's boats: in turns, the same ones for both.
- `coop_boss_elite`: an elite boss match of two, the guest 300 ms late with 5 % lost.
- `coop_hero`, `coop_powers`: levels and abilities in both games; the other's Sell and level buttons do nothing, the level button is grey (UpdateUnlockCost 58.2 @0x180ee0830: interactable with the cash and on one's own hero only); Powers cost no cash and nobody's own supply.
- `coop_line2`, `coop_line3`, `coop_line4`: 300 ms/5 %, 200 ms/5 %, 150 ms/3 % loss through start, round 20, defeat and the last guest's Continue.
- `coop_boss_lost`: lost to the first boss, the guest's Continue is for both. `coop_boss_won`: five bosses beaten by the towers alone (two Paragons each).
- tools/coop_soak/roster.py with ROSTER_BUILD (own_builds.sh makes the players): three and four copies, each its own Knowledge, one slow, 5 minutes.
- Not in 58.2: "Disconnected" also over the Defeat screen. InGame.TriggerCoopDisconnectDefeat @0x180de2b00 returns once the match is lost;
  ours shows it, as Continue would do nothing there without a connection.

## With a finger and a controller (2027-01-01)

`--how finger|pad` makes every plain press of a case with a finger or a made-up controller (`RRBTD6_AUTOTEST_PAD`, drive.rs `pad`/`stick`);
`App.press(how, what)` picks the device for one press. `--language 15`: the cases that read no English words.

- `hero_points`, `rosalia`, `hands`, `geraldo_sales`: Set Target, target type rows, the sale of Geraldo's towers, each with the three devices.
  `coop_hero_buttons`, `coop_hands`: the same as guest and host, both games compared. `coop_emotes`: emotes, cash request, its reminder.
- `rewards`: Monkey Money and Knowledge at a rank up, the win's money, round 100's Insta. `jukebox_profile`: what the front walk called dead.
- With every Knowledge item a hero starts at level 3 (Empowered Heroes): Gwendolin has Set Target at once.
- Fixed by them: in co-op Geraldo's towers and sentries couldn't be sold or aimed; an item or Power clicked where it can't go was lost
  from the hand; the "Well Done" emote lay under the co-op button; a sub-tower's panel showed the hero's name and level part; Named
  Monkeys' shared stats went into the overall seven (Stat_OnSelect @0x180f6e340); the Jukebox's Next pressed twice stood still while a track loaded.
- The eighth shared stat: PlayerStatsScreen.Stat_Warning (58.2 @0x180f6e6f0) plays TextBump on the line (`eighth_stat`, profile_menu 4).
- Disable Nudge Mode: `nudge_mode`. The Mod Editor's introduction: `editor_intro`. The D-pad over the sandbox bloon menu: `sandbox --how pad`
  (`controller::cover` takes the targets under a panel away).
- German "Verkaufen" beside the Sell button: the game's own text box is 438 wide on a 418 wide button (size delta +20), auto size 30 to 80,
  without narrower letters, so it reaches past the button there too. Ours follows the same box and sizes; not compared with a picture.
- Not done: who calls LostFocusTap @0x180d7f0f0.

## Open

- Co-op over real internet lines (only delay and loss were simulated).
- Pontoon on a map with water; elite and ranked bosses; other maps than the first page.
