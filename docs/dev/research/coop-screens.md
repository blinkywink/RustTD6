# Co-op screens, host and guest (2026-12-30)

Every screen a host and a guest see, in our own rooms with drawn games on the Mac (2 and 4 players, a scripted
tour: `RRBTD6_COOP_TOUR`, `coop_play.rs`), against the game's code (58.2). There are no pictures of the real
game's co-op: "same" means the same prefab and the same rules in the decompile, not a picture diff.
Pictures: the manager's `notes/menus_1224/coop_1230/`.

| Screen | Players | Against BTD6 | Wrong, and how | Now | Picture |
|---|---|---|---|---|---|
| Lobby, host | 2, 4 | same after the fix | Close Slot stood on every empty slot | one Close Slot (the last empty one), one Open Slot (the first closed) (RefreshOpenCloseButtons @0x180d6d030) | victory_4_players_and_lobby |
| Lobby, guest | 2, 4 | same after the fix | had Ready, the rules' arrows, the map's plus and the split's arrows | only the host has them (UpdateButtonStates @0x180d6f730); the host's Ready starts the match, guests report by themselves once mods and map are here | victory_4_players_and_lobby |
| Loading | - | the solo loading screen, as the game | - | not pictured in co-op | - |
| HUD, own cash | 2, 4 | same | - | - | 2_players |
| Players panel: name, icon, cash, Give (20 %), Request | 2, 4 | same after the fix | the "!" stayed on a row after giving cash | gone at once (GiveCashClicked @0x180d631f0) | 2_players, 4_players |
| ... with Max Monkeys | 2 | same after the fix | the count of monkeys left was missing | shown (Update @0x180d63f70) | - |
| ... in Deflation | 2 | same after the fix | Give and Request could be pressed | gray | deflation |
| Request seen by the others | 2, 4 | same | - | - | 2_players, 4_players |
| Emotes panel | 2, 4 | same | - | - | 2_players |
| Own tower, another player's tower | 2, 4 | same | - | - | 2_players, 4_players |
| Pause and settings in a match | 2 | same (no Restart) | - | - | 2_players |
| A player drops, leaves, is removed, comes back | 2, 4 | same after the fix | "Name disconnected" on the board and again in the blue bar, also about oneself; the removed player's row kept Remove | the icon and "has left the game" / "has been removed from the game" / "has rejoined the game", once, never about oneself; no Remove (PlayerRemoved @0x180d63b80) | player_left, 4_players |
| Rejoining..., Disconnected (guest) | 2 | same panels | - | - | rejoining_disconnected |
| Defeat, Review Map, Continue, "Game Continued" for the others | 2 | same panels; Continue free is ours on purpose | - | - | defeat_continue |
| Victory, Next, Freeplay | 2, 4 | same | - | - | victory_4_players_and_lobby |

Not proven here: 4-player defeat (the panel is the 2-player one, no per-player part). The low-connection icon:
the game shows it for 5 s when one's own latency passes 2 s (LatencyConfig), but the exported CoopManager prefab has
no such icon, so there is nothing to draw yet. The cash-request bubble's place is still a stand-in.
Proven by earlier passes and not repeated: hotkeys in a match, each emote, freeplay waiting for the others.
