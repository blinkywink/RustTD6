# Differences from BTD6

RustTD6 is meant to match BTD6 exactly, apart from the differences listed here, which are all decisions by the
project's owner. Known gaps are at the end.

**For contributors:** never remove something listed here to "match BTD6". If RustTD6 has something BTD6 doesn't
and it isn't listed, keep it and ask. A new difference gets a line here and a check in
`tools/tests/test_custom_features.py`. Technical details are in
[dev/DEVIATIONS_DETAILS.md](dev/DEVIATIONS_DETAILS.md) and the linked docs.

## Store and purchases

- **No in-game purchases.** The store shows blurred and inert under a "Support Ninja Kiwi" popup:
  "Please support ninja kiwi through their official client. They also have an official webstore
  where you can purchase items." Buttons: **Take Me to the Webstore** (btd6store.ninjakiwi.com) and
  **Return Home**. The same popup opens from the pause menu's Store button (either button goes back
  to the pause menu) and the Powers page's pack button.
- The "+" buttons that buy Monkey Money, Knowledge points or Monkey XP are hidden.

## Main menu and home island

- **Removed buttons:** Legends, Shop, Odyssey, daily challenges, Events, races, Contested
  Territory, Boss Rush, Social Seasons, Friends and Achievements. Trophy Store takes the
  Achievements slot.
- **Removed from the island:** Bloons TV, daily chest, quest monkey, tower gift box, event and
  co-op event monkeys, race and Contested Territory props, Odyssey and boss event props.
- **Mailbox** shows RustTD6's own letters (docs/dev/MAILBOX.md) instead of Ninja Kiwi's; "Mailbox
  Empty" until there are any. List, order, pip, glow and deleting work as in BTD6. No gifts, codes or claims.
  Letters dated before a player's first start count as read. Patch notes open in the same popup as
  other letters (BTD6 has a screen of its own for them). A letter's link shows its address and has a
  button beside OK.
- **Boss button always there** (2026-12-23, owner's decision): the event slot on the right of the
  menu, where BTD6 shows a live boss event's button (`<Boss>EventPanelBtn`), always has one boss button
  (offline too): the first boss the install has. It opens the boss screen in
  BTD6's own **Boss Challenge** mode: any boss the install has on any map,
  Normal or Elite, alone or in co-op, with BTD6's generated rules. There are no boss
  events (2027-01-01, owner): no Event button on the boss screen, and every boss can be picked at any time.
  Map Records, Battle Mode, Display in Game and Hide Defeated work as in BTD6 and are kept in the
  player's own save; a match with mods writes no record. Left out: the leaderboards and the ranked
  boss events, which need Ninja Kiwi's service.
- **Mods button** (with Show Mods Button, off by default; 2026-12-23) sits in the bottom-right
  corner and opens the game's Mod Manager. RustTD6's own mods are found, added and updated in the
  Content Browser's **RustTD6 Mods** tab (where BTD6 has Odysseys, which RustTD6 doesn't have).
- **Welcome popup** on first run: three cards (your name, what RustTD6 is, what's different).
  It can't be skipped.
- **Splash and title:** our banner with a "not endorsed by Ninja Kiwi" notice replaces the Ninja
  Kiwi splash (3 s). The title screen shows the RustTD6 wordmark and "Built to Go Further." where
  the BTD6 logo was, without the Arcade+ / Kids+ marks.
- **Jukebox: My Music** button opens a `Custom Music` folder. MP3, WAV, FLAC and Ogg files there
  join the song list (2026-10-31).

## Settings

- **Advanced Options** (BTD6: "Accessibility and Advanced Options") is two panes: Accessibility,
  Display, Graphics, Visuals, Interface, Main Menu, Mods, Controller (2026-12-16, owner's
  request). Every row is laid out alike. Its button shows the RustTD6 logo.
- The game's own options are under Accessibility. **Memory Optimization** and **Full Resolution
  Textures** are left out (2026-12-01, owner's request).
- The settings bottom line shows only the version, with no copyright text.

### Display (all ours)

| Setting | Default | What it does |
|---|---|---|
| Fullscreen | off | Also F11 |
| Window Size | Default | 16:9 sizes up to the monitor |
| VSync | on | |
| FPS Limit | 60 | 30 to 360, or Unlimited |
| Limit FPS In Background | on | 30 FPS behind other windows |
| Mute in Background | off | 2026-12-16, owner's request |
| Pause When Unfocused | off | Single player only (2026-12-16, owner's request) |
| Show FPS | off | Shown in the window's title bar, not in the game. No row on macOS |

### Graphics (all ours)

- **Render Scale** (100%), **Sharpening** (on), **Anti-aliasing** (4x).

### Visuals (all ours)

- **Bloon Size**, **Boss Size**, **Monkey Size**: sliders, 0.25x to 3x, default 1x, looks only.
  The game's own Big / Small switches in Settings > Extras are kept, all unlocked
  ([size-modes](dev/research/size-modes.md)).
- **Map Decorations** (default Auto, by the computer's date): Off, Halloween, Christmas, Easter,
  Fireworks / New Year, 4th of July, Bastille Day. BTD6 shows them only during its events. Each
  co-op player sees their own choice. The Christmas Boomerang stays hidden until its tree is
  clicked (owner's choice).

### Interface (all ours)

| Setting | Default | What it does |
|---|---|---|
| Show Performance Stats | off | Frame, CPU and memory panel under lives and cash |
| Show Hotkeys On Shop | off | Each shop tower shows its key (2026-12-09, owner's request) |
| Scroll Maps with Mouse Wheel | off | Turns map select pages (2026-12-16, owner's request) |
| Hide Double Cash Button | off | Turns Double Cash off and hides it |
| Hide Fast Track Button | off | Turns Fast Track off and hides it |
| Show Other Players' Custom Pictures | on | Off: default art for others in co-op |

### Main Menu and Mods (all ours)

| Setting | Default | What it does |
|---|---|---|
| Skip Startup Screen | off | Straight to the title screen's Start button |
| Hide Mailbox Button | off | |
| Hide Boss Button | off | Hides the boss button on the right of the main menu |
| Custom Match Button | shown | The Custom Match button on map select |
| Open Logs Folder | | Opens the folder with game.log and the crash reports; the game makes the log itself when started without the launcher |
| Show Mods Button | off | The home Mods button (the Mod Manager); hiding doesn't switch mods off. The map select's Mod Manager always shows |
| Auto-update Mods | on | Updates downloaded mods in the background (2026-12-16, owner's decision) |

### Controller, hotkeys and cursor

- **Controller support** is our own layout, not the console one. The only thing it adds
  to the screen is the game's X picture on a card whose small buttons X goes to (2026-12-24).
  Its section has cursor speed, swap sticks, dead zones and button layout
  ([CONTROLLER](dev/CONTROLLER.md), 2026-12-22).
- **Cursor size:** the game's three sizes (Normal, Large, X-Large) **and our own size slider**
  (32-128 px, under them on Hotkeys > Cursor). The slider is the owner's feature and stays; a
  preset moves it, and it lights a preset when it sits on that size. The hand stays sharp at every
  size: it is resized to the exact screen pixels from a clean 4x copy made at setup (2026-12-23).
  The box has no "*May Affect Performance" line and no asterisks on Large / X-Large (owner,
  2026-12-23; the performance notes on other settings stay), and the slider runs across the
  three presets' labels.

## In a match

- **Sandbox:** Enter confirms Set Cash / Set Health. Zero lives never ends in defeat.
- **Sandbox memory failsafe:** bloons are cleared with a message before the PC runs out of memory.
  In every mode the game crashes at a hard memory limit instead of freezing the PC.
- **Pause menu:** no Twitch button and no Game Hints switch (there are no hints). A **Reset camera**
  button shows while a mod moves the camera.
- **Owned upgrades:** holding the mouse on one shows its description until you let go (the game
  shows it on hover).
- **Continue** after a defeat is always free: the popup has no price and none of BTD6's words for the first
  one, only "Play this round again with all your lives?".
- **Accolades** (praise for a co-op partner or a creator) aren't there: BTD6 sells them and keeps them on Ninja Kiwi's servers.
- **Mods and rewards:** a win with mods pays Monkey Money and medals. BTD6 holds them back for mods that change the game, and crosses the
  reward out in red on the difficulty and mode screens; that mark isn't used.
- **Larger maps** (a mod's world, as Too Many Monkeys'): the mouse wheel zooms towards the pointer, the right or
  middle button drags the map. Ordinary maps keep BTD6's fixed view.
- **Named Monkeys** and the Mod Editor's rename box have no profanity filter; Enter confirms.

## Maps, modes, custom match and bosses

- **Custom Match** (single player, ours): button on map select. The co-op Custom Rules editor for a
  solo game: difficulty and mode (each difficulty's own modes; BTD6's editor mixes them freely), rules,
  towers, modifiers, mods, any map or community map. No medals or Monkey Money.
  One save of its own (2026-12-17).
  Its first screen is an overview of the match in the Challenge Rules screen's blue panels (2027-01-01): map,
  mode, boss, start values, and only the rules and mods that differ from the standard and the monkeys available, in lists that
  scroll sideways. **Edit Match** is the way to change it; **Continue** and **Start** play it.
- **Custom Rules editor extras:** **Presets** and **Save** (shared by solo and co-op), a **Custom
  Map** button, per-match mod settings (gear on each mod), and modded round sets in the Round Set list.
- **Blons** (and Protect the Yacht) show only in the custom match map picker, at the end.
- **Bosses as a match rule** (2026-12-22): a **Boss** row (boss, Elite) in the Custom Rules editor,
  and co-op boss rooms from the boss event screen. These are not BTD6's online co-op boss events.
- **Boss event rewards** boxes stay empty (everything is already unlocked).
- **Community content:** the Content Browser plays NK community challenges, maps and mods without
  an account. Challenges earn no medals or Monkey Money.
- **Content Browser:** cards are drawn at 0.9 of BTD6's size, so a page's two rows fit without scrolling.
  There are no Odysseys and no advanced search panel.
- **Saved games:** one per map, as BTD6. A save made with other mods asks which mods to use.
- **No golden bloons** (2026-11-28; their data is kept).

## Co-op

- **Private rooms between RustTD6 players**, peer to peer, no account. Codes are 8 characters and
  the lobby copies a rusttd6.com/join link that opens the game into the room. No public
  matchmaking, Quick Match or Public button (owner's decision). Windows, Apple Silicon Mac and
  64-bit Linux players play together.
- **Social screen:** only Play with friends (Create, Join, Boss, Rejoin) and Custom Content (Browse +
  Play, Create + Modify). Boss (2026-12-24, owner) takes Quick Match's card and opens the Boss
  Challenge screen, whose Co-op button makes a room with that boss. No team events, featured banner or season badge (2026-12-09).
- **No split** (2027-01-01, owner): every map starts with the area division off, bosses too; BTD6 starts 36 maps
  on a division of their own. The host can still pick one in the lobby.
- **Host leaves:** the lobby passes to the next player (2026-12-21); a running match goes on after
  a short pause while another player takes over.
- **Rejoin:** answering No keeps a **Rejoin Co-op** card on the Social screen.
- **Connection lost on the Defeat or Victory screen:** Disconnected with Rejoin shows there too (BTD6 says nothing
  once the match is lost; ours needs the line for Continue).
- **Waiting for a returning player:** while the match stands still for one, the others read "Waiting for
  <name> to catch up..." (our own text). Too slow, and the match goes on without them until they keep up.
- **Lobby rows:** Difficulty, Game Mode, **Powers** and **Monkey Knowledge** (All, None). Powers is
  Simple (the default: Banana Farmer, Tech Bot and their Pro versions), All Powers, Powers + Insta Monkeys
  or None. They are infinite in co-op and cost nobody's inventory; each player places the Insta Monkeys they
  have collected (2026-12-26, owner).
- **Freeplay after a win** doesn't wait for a player whose game is gone (a won match can't be rejoined).
- **Custom Rules** (the lobby's Mods button): the host uses the game's Challenge Editor; guests
  view it (2026-11-30, 2026-12-22 layout kept).
- **Room mods:** the host picks them and they apply to everyone. While they are put together the lobby says so; if
  they can't be used, a popup says why and the room stays open. Guests are asked to Download or
  Leave; reviewed mods download without asking. Same RustTD6 version needed.
- **Players button and panel** (2026-12-25, owner): they slide away while the tower upgrade panel is open
  where they are (the right side; on the left too when the window is too narrow for both) and come back
  when it closes. BTD6 slides only the button away, and only while a tower is being placed; ours does that too.
- **Player info** shows the public profile they share, with no Follow, Friend or Team buttons.

## Account, profile, Monkey Money, everything unlocked

- **No Ninja Kiwi account:** no login, cloud save or account import. Your BTD6 save and account are
  never touched (2026-10-28).
- **Local profile:** name, rank, stats, medals (solo and co-op apart). The profile panel (Settings, or the gear on
  your profile) has rename, reset, **Backup** and **Restore**.
- **Everything is unlocked:** all towers, upgrades, heroes, maps, Trophy Store items, Knowledge,
  Double Cash and Fast Track. No tutorial required. Monkey XP only shows how much you use a tower
  (2026-10-31, owner's decision), so the Monkeys screen keeps it green (BTD6 greys it until it can buy an upgrade).
- **Monkey Money** is earned as in the game's amounts, but **never spent**: prices show "Free" (also the button that recharges an ability). You
  start with 0. No trophies.
- **Monkey Knowledge:** all of it, each item can be switched off with its tick. It applies in
  single player except CHIMPS (2026-12-18). The RustTD6 Utility cheats mod is gone.
- **Powers:** buying is free and adds one; using one takes it.
- **Trophy Store:** nothing is priced, limited or hidden.
- **Insta Monkeys:** one collected is there for good: placing it doesn't use it up, so the menu in a
  match shows no count (2026-12-26, owner). Earning them, their rules and the modes without them are BTD6's.
  A tower's panel opening on the right closes the list of Insta Monkeys there, and the list opening closes the
  panel, so they never lie over each other (2026-12-27, owner; BTD6's own order isn't known yet).
- **Custom profile picture and banner** from your own image file (2026-12-16, owner's request).
  Co-op players see them.
- **Profile stats:** Overall Stats only (no Main Game / Rogue / Frontier list).

## Mods

The mod system is RustTD6's own ([mods/README](../mods/README.md), [MOD_EDITOR](dev/MOD_EDITOR.md)).
Mods are data and scripts; no injected DLLs.

- **Two places** (2026-12-23, owner's decision; RustTD6's own Mods page is gone): the **Mod
  Manager** (map / difficulty / mode select, and the home Mods button when shown) switches mods on;
  the **Content Browser** (Social > Browse + Play) is NK community content, and its **RustTD6
  Mods** tab (in place of Odysseys) is RustTD6's online catalogue: install, update, remove.
- **Mod Manager:** BTD6 and RustTD6 mods in one list (hand-copied mod folders too), ordered with
  up / down. A gear on each row opens the mod's settings, updates and Remove over the list; Open
  Mods Folder and Reload Mods sit either side of OK. No likes, cosmetic slots or per-part switches.
- **Mod Editor:** BTD6's editor screens, partly built, no Monkey Money unlock.
- **Content Browser:** no voting, reports, avatars or Preview. Add by share code. The gear beside the search
  (advanced search filters) is hidden until it is built.
- **Group towers in the shop:** a tower a mod makes out of several monkeys (Too Many Monkeys' groups) has a collage of
  them as its shop icon.
- **Another Crosspath Mod** (crosspathing up to 5-5-5) ships with the game, not installed by default (2026-12-11).

## Language and branding

- Name **RustTD6**, our own icon (white gear with a balloon cut out) everywhere. The window title
  is the name and version.
- Our own texts are machine translated; English where a language has none
  ([languages](dev/research/languages.md)).

## Setup, updates, saves

- **Setup** reads your own BTD6 install and builds the game data. No art or sounds are shipped.
  Windows, macOS and Linux ([launcher](../launcher/README.md)).
- **Updates** are checked on launch. When new game data is needed: "Update now" or "Play now,
  update later". The game still starts offline.
- **Safety nets (ours):** crash reports that stay on your computer unless you choose to send one, a plain message when graphics
  can't start, backup and recovery of the settings file, an uninstall entry on Windows.
- **Join links** open the running game instead of a second copy.

## Removed from BTD6

No buttons, screens or downloads for these (2026-10-28, owner's request):
races, Boss Rush, Contested Territory, Odysseys, daily challenges, Social Seasons, Monkey Teams,
Friends, Twitch, Legends modes (Rogue and Frontier), quests and daily reward, Achievements
(2026-10-29). Boss events, boss bloons and co-op are kept.
The map search has no event words for them (GoldenBloons, MonkeyTeams, CollectionEvent, Events).

## Discord status

- **Discord status** (2026-12-29; an added setting, on by default, not on iOS): while Discord is
  open on the same computer, the player's profile shows the RustTD6 logo, what they are doing and a
  timer of that activity. In the menus the wording is BTD6's own status's where it has one ("Browsing
  Powers"), with more screens added. In a match it is ours (owner, 2026-12-31): "Easy on Monkey Meadow •
  Round 9", just the mode's name outside standard games, and the co-op players and mods under it. Sent only to the Discord app over its local connection; the
  game opens no internet connection for it. Never names or file paths. In a co-op lobby with a free
  place (owner, 2026-12-31) friends can be invited from Discord; it then holds the room's code as the invite's
  secret, never as text, until the match starts. Off takes it away at once (`renderer/src/discord_status.rs`, `discord_ipc.rs`).

## BTD6 bugs fixed on purpose

The owner's scope (2026-12-21): only big, obvious BTD6 bugs may be fixed, after
matching them first, and each gets a line here. Small quirks stay.

- A boss's minions that spawn "somewhere along the track" (Lych souls, Bloonarius and Diamondback
  spawns) far along a map whose paths join and split: BTD6's code draws a spot again until one is in
  reach, and there none is, so it would never end. We take one draw and clamp it
  (`spawn_track_dist`, P-SPAWNTRACKLOOP). Read in BTD6's code, not seen in the real game.

## Known gaps, not decisions

Checked in the code on 2026-12-23:

- Official BTD6 co-op games can't be joined.
- The Creator Hub can't make challenges, Odysseys or maps.
- The Mod Editor has only part of the game's editor ([mod-maker-ui](dev/research/mod-maker-ui.md)).
