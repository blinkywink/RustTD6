# Co-op: status and verified rules

Private co-op is deterministic lockstep: the host orders every player's inputs into frames
(`coop/src/match_flow.rs` `Action`), every client applies them with `renderer/src/coop_game.rs`
`Replica::apply_action` (tower actions only on the player's own towers) and acknowledges a state
digest. Money goes through per-player wallets (`game/coop_cash.rs`): during an action
`coop_actor(slot)` makes `game.cash` that player's balance. Protocol version: `coop/src/lib.rs`
`VERSION` (34: a desynced guest is resynced, below; 24: lobby profiles carry Monkey Knowledge, 20: 13 Beast Handler pets, 14 emotes, 15 Named Monkey names, 16 reconnecting, 17 host takeover, 18 a host that lost everyone joins whoever took over, 19 lobby medals, 20 public profiles, host slot and Remove).

Clients on different platforms agree because the simulation's maths never calls the platform
libm for floats: `game.rs` `DetMath` (`dsin`, `dcos`, `datan2`, `dhypot`, `dasin`, `dpowf`) gives
Windows' C runtime bits everywhere (sinf / cosf / powf are copies of ucrtbase's, `game/crt_powf.rs`;
atan2 / asin / hypot go through f64 and round, where the libms agree). Iteration order never
depends on a `HashMap` (its order is random per map). Float `max` / `min` are `dmax` / `dmin`
(`game/det_minmax.rs`: Windows' rule for an equal zero's sign, which aarch64 gives the other way)
and a run-time `powi` is `dpowi` (Windows lowers it to powf). A new sim maths call uses `DetMath` /
`DetMinMax`.

## Synchronised

Place, upgrade, sell, target, point, abilities, start round, speed, auto start, freeplay, cash
pickup, donations / cash requests, the tower selection menu's settings (camo priority, submerge,
reverse, hand, second target, default point, stance, bank collect, Collect All), map obstacles,
heroes, Paragons, Sun Temple upgrades, Geraldo's items, Powers, mod widget buttons, Beast
Handler pets, Trophy Store emotes and Named Monkey names.

## Verified rules

- **Heroes.** `Simulation.StockStandardTowerInventory(inventory, playerHero)` (@0x180b500d0):
  each player's own tower inventory holds only their lobby hero, one of it. Two players may pick
  the same hero. Clone: `Replica::heroes` (from the lobby profiles), `Action::Place` checks it;
  `Game::place_at`'s one-hero-per-game rule is off in co-op. Each player's shop shows their own hero.
- **Paragons.**
  - `TowerManager.CanUpgradeTowerParagon(tower, inputId, ...)` (@0x180c26fb0): only the tower's
    owner can buy it, with their own cash (`Simulation.GetCash(inputId)`).
  - `Tower.CanUpgradeToParagon` (@0x180c0b7c0): the "a tier 5 on every path" requirement takes
    the highest tier per path over every tower with the same `towerModel.baseId`, whoever owns
    it, so teammates' tier 5s count; an existing Paragon of that base makes it false.
  - `ParagonTower.StartSacrifice` (@0x180d54a50): every tower of the base ID is sacrificed,
    whoever owns it.
  - `TowerManager.IsParagonLocked` (@0x180c2c8e0) is a challenge restriction on the owner's
    inventory: nothing to do (no challenges).
  - Clone: the confirmation popup sends `Action::Paragon{tower, extra}`.
- **Sun Temple.** `MonkeyTemple.StartSacrifice` (@0x180d43510): the towers in range come from
  `TowerManager.GetTowersInRange` with no owner check; each is destroyed for its own owner
  (`Simulation.DestroyTower(tower, tower.owner)`). The temple popup then sends `Action::Upgrade`.
- **Hero XP.** `Simulation.DistributeXpToHeroes` (@0x180b45920): without
  `GameModel.equalHeroXpDistribution` (no mode sets it) each Hero gets the round's XP divided by
  the number of Heroes in the game, so co-op heroes level slower with more heroes out.
- **Monkey Knowledge.** ON in co-op, every player's combined, for everyone (VERIFIED-DISASM,
  2026-11-29; the old note here said off). `PlayerInfoExtensions.CreatePlayerInfo` (@0x181473750)
  sends each player's `ProfileModel.acquiredKnowledge` as `PlayerInfo.requestedMods` (an empty list
  when `knowledgeDisabled`; the per-item `disabledKnowledge` isn't consulted there).
  `UI.<LoadGameEnumerator>d__7.MoveNext` (@0x18052c760): with `isCoop` it adds every player's
  `requestedMods` to the match's `activeMods` (each once), skipping the single-player path that adds
  the local profile's `ActiveKnowledge`; `InGame.ActiveKnowledge` is then `NoKnowledge` (that is
  only what the save / replay record). `GameModel.CreateModded(activeMods, ...)` builds the one
  GameModel every player's towers use, so one player's knowledge applies to all towers. E.g.
  Master Double Cross (`TierFiveCountModModel`, DartMonkey path 3 tier 5 maxCountAdditive) owned by
  anyone lets every player have two Crossbow Masters (the tier-5 limit is per player:
  `TowerManager.IsTowerPathTierLocked` asks the buyer's `TowerInventory`). Clone: each lobby
  profile carries the player's knowledge (`PlayerProfile::knowledge`, protocol 24); the match takes
  `match_knowledge` (every player's, once, sorted) and the loader waits for game_mk built from that
  set (main.rs `knowledge_json_wait`, build_mk.py) so every client starts from the same models; a
  client that can't build it starts on the base models and the initial-state check stops the match.
  No knowledge at all (co-op's merge included) when the selected mode is "Clicks" (CHIMPS), the
  game type is FeaturedMap (15), or a daily challenge turns it off (DailyChallengeModel.PreApplyDC's
  out flag): those three checks come before the co-op branch (VERIFIED-DISASM, the mode literal
  resolved by tools/il2cpp/literal.py 0x184f5eea8).
  How each kind acts in co-op (the shared GameModel holds everyone's; per-player state is keyed
  as the game keys it):
  - Tower / bloon / power model mutators (most items): on everyone's towers alike (one model).
  - Free towers (FreeTowerModModel: Bonus Monkey...) and first-buy discounts
    (SimTowerDiscountModModel): each player's own, with their own charges.
    `Simulation.StockStandardTowerInventory` (@0x180b500d0) stocks every player's inventory
    (AddFreeTowers, AddTowerDiscount). Clone: `coop_free` / `coop_discounts`, seeded for each
    player by `coop_init_cash`.
  - Tier-5 limits (Master Double Cross's TierFiveCountModModel: towerTierRestrictions, per
    inventory via SetTowerTierRestrictions): 1 + maxCountAdditive per player.
  - Empowered Heroes (HeroXpInjection.OnTowerCreated @0x180e71a90: it keeps the owners it raised a
    hero for): each player's first hero. Clone: `hero_injected` bitmask by the placing player.
  - ComeOnEverybody (CheckBuffs @0x180e6bee0 / GetDiscount @0x180e6c2d0 compare Tower.owner):
    the buff and the discount look at the owner's / buyer's own Primary towers only.
  - Match-wide: starting cash (every wallet starts from it), Mana Shield (the shared lives),
    PreGamePrep (its spikes once), CrossTheStreams (any two Dartlings: no owner check),
    HeroXPBonus (every hero placed counts), Healthy Bananas (farm lives into the shared lives).
  - ParagonOfPower isn't applied (P-POPOFF; it compares owners, to do with it).
  - Profile-side (Monkey Money earned, the Monkey Money knowledge): each player's own profile.
- **Cosmetics.** `CosmeticHelper.ApplyCoopPlayerCosmeticsToTowerModel` (58.2 @0x18139c3a0, VERIFIED-DECOMP): the
  local player's towers use their own Trophy Store items; another player's towers are made from the plain model
  with that player's items on it (hero skin, pet, props, then the four kept TowerAssetChanges), a Power likewise
  (ApplyCoopPlayerCosmeticsToPowerModel @0x18139bf90). Here: each player's profile carries their enabled items
  (`PlayerProfile.trophies`, protocol 47: also TowerAssetChange and PowerAssetChange). Props and pets:
  `trophy_cosmetics::player_tower_cosmetics`. Shots, effects, sounds, models and Power skins: `TowerLooks` per
  player, worn through `Game::wear_looks` (game/owner_looks.rs) on a copy of the tier. They were written into each
  player's game data until 2026-12-31: every tower showed the viewer's own items, and two players with different ones
  had different match starts, so no state was sent to one who came back (they replayed). Nothing of a look is in the
  match's start, its state's `known` hash or the checksum.
- **Per-player limits and discounts.**
  - `LimitProjectile.IsCounted` (@0x180c7cbd0): with `globalForPlayer` (only Engineer x-x-5's
    XXXL Trap) every trap of the player counts, from any of their towers: one XXXL Trap per player
    (in single player too). Without it, only the tower's own.
  - `DiscountZoneModel.dontAffectOthersInCoop` (only Rosalia's discount on The Anti-Bloon):
    only the zone tower's owner gets it.
- **Owner's inventory and cash.** Monkey City's free Dart Monkeys go to its owner's
  TowerInventory (`MonkeyCity.OnRoundPassed`: `GetTowerInventory(owner)`; `Game::coop_free`,
  swapped in as that player acts). Round-end bounties (`CashPerTowerInRange.Activate`) pay the
  owner (`AddCash(.., owner)`). Corvus's mana and spells are per player in the game
  (`GetCorvusManager(owner)`); here each Corvus tower has its own (`Game::corvus`, by tower id), the
  same as long as a player has one.
- **Abilities** (`Action::Ability`, `AbilityLine`; `coop_ability` in coop_state.rs). They run single
  player's own functions (`own_ability*`, `player_ability*`) for the presser. The ability bar's
  button (`any`) goes to the first of their towers that can use it when the action runs, a button
  beside a tower to that tower only. `Game::ability_towers` keeps every search for a tower with the
  ability to the presser's (UnityToSimulation.GetAllAbilities @0x1807d9280); never call it from the
  match's own step: outside an action it follows the local screen. Redeploy sends its tower and
  its spot. A Beast Handler's beasts are sub-towers and take it too. Blood Sacrifice, Redeploy, the
  Hovercraft's gunner and a Tech Bot's link refuse a teammate's tower (each IsBanned's owner test;
  RRBTD6_NO_BLOODSACOWNER); Overclock takes it.
- **Patrol points** go together, `TowerChange::Patrol` (the first one is held on screen).
- **Everything a player can do**, alone against as host and as guest: `game/coop_action_tests.rs`.
- **A teammate's tower selected.** The tower menu shows its owner's player icon
  (TSMThemeDefault.TowerInfoChanged: `TSMCoopPlayerID/PlayerIcon{n}`), its upgrades show locked
  (TowerManager.CanUpgradeTower: owner only) and its buttons do nothing (Hud::coop_selected_owner).
  UNVERIFIED: whether the game greys the Sell button too.
- **Owner-only picks** (Tower.get_owner compared):
  - Done: Monkeyopolis takes and prices only its owner's farms (`Monkeyopolis.Process`,
    `MonkeyopolisUpgradeCost.GetUpgradeCost`); a Beast Handler's beast merges only into its owner's
    handlers (`BeastHandlerLeash.IsTowerValidForMerge`). `Game::same_player`.
  - For when they're made (not in RustTD6 yet): Adora's Blood Sacrifice only the owner's towers
    (`BloodSacrifice.IsBanned`); the Support Chinook's Redeploy and the Tech Bot's link likewise
    (`Redeploy.IsBanned`, `TechBotLink.IsBanned`, `DoorGunner.IsBanned`); Striker Jones's
    Artillery Command and Target Focus (kind `point_spread`) and Silas's level 13+ support only buff the owner's towers
    (`FilterInOwnedByModel`, the only 22 uses).
  - Not owner-only: Overclock (any tower), Banana Central (`BananaCentralBuff.TestTower`), Sun
    Temple and Paragon sacrifices.
- **Geraldo.** `GeraldoPurchaseManager.GetGeraldoTower(inputId)` and
  `Simulation.GetGeraldoShopInventory(index)`: each player has their own Geraldo and stock.
  Clone: `game/geraldo.rs` (`geraldo_of`, `geraldo_stock` per slot; the HUD shows the local
  player's via `coop_view`). `GeraldoItem.CheckLocation` (@0x180fa4030): "blocked while placed"
  counts only the buyer's own towers. Tower items may go on anyone's tower (no owner check in
  `JarOfPicklesBehavior.IsTowerValid` @0x180fa4da0, `GeraldoChangeTowerBehavior.IsPositionValid`
  @0x180fa30c0, `BottleHotSauceBehavior.CheckLocation` @0x180f92d00); their level is the buyer's
  Geraldo's (`Game::item_buyers`).
  Item towers don't use co-op areas: `PetRabbitBehavior.CheckLocation` (@0x180fa5330) uses
  `Map.CanPlace`, which takes no player, plus "within the buyer's Geraldo's range" (also in
  single player).
- **Powers.** `Action::Power{id, at}`; the power's behaviours come from game/powers.json on every
  client; the user's own profile pays once the match used it (`Replica::powers_used`). As in single
  player it acts at the start of the next step (`Game::queue_power`, P-POWERQUEUE), as the player who
  used it: a Cash Drop crate pays them (`Game::power_owner`) and a Power tower is theirs (the wallet's
  owners, picked up by `Replica::step`).
- **Modes and divisions.** Every Standard-match mode works. The divisions' areas are the same
  for every map (`tools/assets/export_coop_areas.py` -> game/coop_areas.json, from
  `Game.coopLayouts`; `game/coop_areas.rs`):
  - `Map.SetNumberPlayers` (@0x180f5f510): two-player layout for 1-2 players, four-player for 3-4.
  - `Simulation.DistributePlacementAreaInventory` (@0x180b45400): area i is player i+1's when
    they are in the match, else open to anyone; Free For All opens every area.
  - `Map.CheckCoopPlacement` (@0x180f52930): a tower must stand in one of the player's areas
    (towers with `ignoreCoopAreas`: only AmbushBot, SheRa, Skeletor and some sub towers).
- **A player leaving.** The match goes on: the host sends `Action::Leave` in their sequence and
  stops waiting for their acknowledgements (`Flow::drop_player`). `Simulation.RemovePlayer`
  (@0x180b4c1e0): their cash is split evenly over the players left, their debt goes.
  `RedistributeTowers` (@0x180b4a5a0): their towers, most `worth` first (OrderByDescending),
  are dealt snake-fashion to the remaining players in input order; sub towers and projectiles
  follow; `destroyTowerOnRedistribution` towers (only RareQuincyActionFigure) are destroyed.
  `RedistributePlayerInventory`: whoever gets their Geraldo combines his stock
  (`GeraldoShopInventory.CombineStock`, capped at each item's max). `RedistributePlacementAreaInventory`:
  their areas open to everyone. The host leaving ends the room; nobody can rejoin a running
  match (no state transfer).

## Mods in co-op

The host picks the room's mods in the lobby (its Mods button: `mod_browser` pick mode, then
`coop_session.select_mods`, until the match starts; a room starts with none); joiners get `coop_mods_popup` (Download keeps a disabled copy in a
folder marked `ROOM`, Leave leaves; a joiner can't ready up until every file is there). A set
whose every mod is on mods/trusted.json (ModPackage::trust_key: manifest and art hashes) is
downloaded without asking.

- Data and event scripts travel in the manifest. Scripts run in the lockstep simulation (rhai
  built with `no_time`); widget buttons are `Action::ModEvent`.
- Model art: the host lists each mod's `assets/<asset>/<file>` by hash (`ModPackage.assets`,
  128 files / 32 MiB per room); joiners fetch it in 40 KiB chunks (`Wire::AssetRequest` /
  `AssetChunk`, paced under the host's 64-messages-a-second limit) and check the hash. A mod
  with art must be in a folder named after its ID.

## Desyncs: detection and resync

Every client acknowledges every frame with its state digest (`Replica::digest`: `Game::coop_digest`
plus the replica's own state). The host compares each guest's against its own
(`match_flow.rs` `check_digests`) and records the first frame that differed (`Desync{slot,frame}`).
Then, while the guest has resyncs left (`MAX_RESYNCS`, 2 a match), the host resyncs it rather than
taking it out: its acknowledgements in flight are forgotten, it counts as away (frames don't wait
for it; the others see it away), and it gets `Wire::Resync{frame}`. The guest's connection hands
the game every frame so far (`Event::Resync{frame,history}`); the game rebuilds as the match
began (`Replica::resync`, from `Replica::start`), replays them as a backlog (the rejoin catch-up)
and acknowledges each; the first frame still awaited that it acknowledges brings it back, its
digest checked again. A desync that comes back after the resyncs are used up takes the guest out
with the frame named ("went out of sync with the match at frame N"). A player already gone or away is
not checked: it can't be resynced, and taking it out again used to end the match for everyone. Far into a match the rebuilt
game takes the host's state instead of replaying to the end ("Saved state" below).
Tests: `match_flow` (detection, budget, forgotten acknowledgements), `transport` (real loopback
connections: a guest resynced and playing on, one taken out after its resyncs, a desync while
another guest's connection drops and comes back), `coop_game`
`a_desynced_client_rebuilds_from_the_match_frames_and_agrees_again` (two clients on stand-in data,
no game data).

## Saved state (since 2026-12-22)

A match's whole state as bytes, for a player who comes back late or went out of sync. Replaying a long
match takes minutes (soak match x4b on the PC, no drawing: 60 frames/s at first, 26 near frame
40,000; 20 minutes in all, while the match itself makes 10 a second, 30 at speed 3).

- `snap/` (crate `rrbtd6-snap`): `#[derive(Snap)]` writes and reads every field a type has, so a new
  field is in by itself and one that can't be saved doesn't compile. `#[snap(skip = "why")]` leaves a
  field out; `#[snap(local = "why")]` keeps this player's own (the shop with their hero).
- `renderer/src/saved_state.rs`: `save` / `load` for `Game` + `Replica`, between two frames. Models and
  tables both sides have since the match began go as numbers (`Known`, whose hash must agree); the rest
  goes bit for bit, maps sorted, zstd. A load writes the state again and compares the bytes, and
  changes nothing when it fails. Lengths, numbers, nesting and memory are checked (not to be trusted).
- Matches whose mods run scripts can't be saved (`Writer::refuse`): they replay.
- Proof: `coop_replay_tests` (a loaded game plays on beside the others, every byte equal each frame), and
  for a recorded match `coop_soak::replay` with `SOAK_SNAP=<frames>`, then in a new process
  `SOAK_SNAP_LOAD=<file>`; `SOAK_FULL=1` hashes the whole state every frame into `whole.log`, and
  `SOAK_SNAP_DIFF=<a>,<b>` names the fields that differ.
- "No state for player N: their game's data differs" on the host: the two games' starts don't have the same
  content (the guest replays instead). `RRBTD6_COOP_DEBUG=1` on both prints a hash per part ("co-op start: ..."):
  diff them. 2026-12-23: a hand-copied data folder with a `game_mk.json` built from an older `game.json` (its key
  lists only the knowledge items; setup deletes the key when it rebuilds `game.json`).
- A player who loaded the state is waited for at once, up to 900 frames behind (`STATE_LAG`, match_flow.rs): the others'
  match pauses until it has played the frames since, and says who for. The first wait lasts at most 10 s (`CATCH_UP_WAIT`,
  transport.rs). A player not there by then gets one more state, for which the match holds still, and has
  20 s in all to load it and play 40 frames with the others (`PACE`: about 2 to 3 a second; soak `slow`). After that
  (`STATE_WAITS`) the match goes on without it; it is back once it has kept up by itself for as long. A player whose connection
  is lost again within 5 minutes (`DROPS_AGAIN`) is noticed after 3 s, not 5, and gets no wait at all: it comes back in the
  background. Display queues (`#[snap(skip)]`) are not in the state.
- The state is only ever sent between players, never saved to a file. Its header's hash holds the build's field layout
  (`RRBTD6_STATE_LAYOUT`, renderer/build.rs): another layout is refused and the guest replays. Builds that aren't
  releases carry it as their commit, so two that differ refuse to join.
- Soak: a round standing still for 3,000 frames fails the run (`SOAK_STILL`, compare.py's STANDSTILL).
- On the wire (VERSION 40; the state since 39): a guest with more than 150 frames to catch up on (a rejoin, a resync) sends
  `Wire::WantState` with the hash of what its game has since the start, and replays meanwhile. The host
  sends every old frame first (compressed, up to 2,000 a message, `pack_frames`), then has its game write its state between two frames (about 4 ms, packed on
  another thread; `coop_game::States`), and sends it in 40 KB pieces (`Wire::State`, about 140 KB late
  in a match). The guest loads it, drops the frames up to it and acknowledges that frame, whose digest
  the host checks as any other. Until then it is away and nobody waits for it (`Flow::load`).
  A refused, damaged, late or missing state leaves the replay going. Every player still has every frame,
  for a host takeover.

## Autoplay

NetworkedUnityToSimulation::SetAutoplay_Impl @0x1807f4690: each peer has its own switch. A press sets the
presser's and then the simulation's flag to the OR of the switches of the peers that are not disconnected
(CoopPlayerInfo.IsDisconnected). So when players disagree, rounds start by themselves while any one of
them has it on, and the pause menu shows each player their own switch.

Ours (protocol 43): `Replica::autoplay` per player, set by their AutoStart in the frame stream;
`autoplay_on` ORs them over the players still in the match and not in `away`. Who is disconnected goes
into the same stream (Action::Away, sent by the first connected player, checked by the host), so every
game changes on the same frame and both are in the state hash. Nothing can flicker: what a match does is
a function of the frames, and no game answers another's switch with one of its own.

Speed (SetFastForward_Impl @0x1807f4950) stays one value for all: the last press in the frame order.

## Dropping out and rejoining

As the game (NetworkedUnityToSimulation.OnOtherPlayerLeft / OnOtherPlayerRejoined): a guest whose
connection drops, or whose game closes, is AWOL, not removed. The match goes on without waiting for
them (`Flow::set_away`: their acknowledgements aren't awaited) and their towers and cash stay theirs.
Only leaving on purpose (`Bye`) removes them (RemovePeerPermanently: their towers and cash go to the
others).

- Rejoining: each guest gets a secret 128-bit rejoin key in `Welcome` (compared in constant time);
  `Rejoin` carries it with the first frame it lacks and its recent acknowledgements. The host keeps
  every frame of the match and sends `Resume` (the last input it has from them), then, for a player
  back after closing the game, the match start (`Prepare`, `Running`), then the frames in batches of
  `REJOIN_BATCH`; live frames reach them once they have all of them. Their first acknowledgement of a
  frame still awaited (or of the latest) brings them back (FinishRejoining). A rejoin key also
  replaces a connection the host hasn't seen drop yet. The replaced one is told so (`SEAT_TAKEN`) and
  stays out, so two windows with the same ticket don't take the seat from each other for ever.
- A dropped connection rejoins by itself (ConnectionSettings.reconnect: 20 attempts, a second apart):
  CoopReconnectMessage meanwhile, and inputs sent meanwhile arrive.
- After closing the game: the rejoin ticket (invite, slot, key) is saved in the data folder
  (`coop-rejoin.json`) once the match runs, and forgotten when it ends, the player leaves on purpose,
  or the host says the slot is gone (YouWereRemoved). Home and Social check the saved seat with
  the host and possible successors in the background. Only an affirmative reply enables the
  once-per-run Home prompt and separate button below the Social cards. An unanswered check hides
  both and keeps the ticket for a retry. The displayed offer expires after 16 seconds without
  confirmation. A host from before CheckRejoin cannot confirm a seat. The match replays from
  its start as fast as a frame's time allows ("Rejoining..."), then goes on live.
- A match that stops by itself (the reconnect attempts run out, the host refuses this player back,
  or the match can't go on): as InGame.TriggerCoopDisconnectDefeat @0x180de2b00, the match stops
  under CoopDisconnectedPopup (`coop_lost.rs`; prefab from core_menus step 6): "Disconnected",
  "Connection lost. Rejoin your co-op game?", Cancel and Rejoin. The connection is suspended, not
  left, so the ticket stays (before 2026-12-21 the ticket was deleted here and no rejoin was
  offered after). Rejoin (OnRejoinClicked) shows "Rejoining..." with the throbber, rejoins from
  the ticket at once (`Session::rejoin_now`, no host check first) and, once the host sends the
  match, loads it from the main menu (FrontAction::Coop) and replays it; a failure brings the
  buttons back with the reason. Cancel asks "Quit Game?" / ConfirmQuitCoopMessage (OnCloseClicked);
  OK forgets the ticket and goes to the main menu. With no ticket left (YouWereRemoved) the reason
  is the body and Rejoin is hidden.
- While this player's own connection comes back, and while the rejoined match catches up:
  CoopReconnectingPopup (`coop_lost.rs` `CoopRejoining`; core_menus step 7), as
  NetworkedUnityToSimulation.OnYouRejoined @0x1807f3310 -> ShowCoopRejoiningPopup, closed on
  FinishRejoining -> InGame.OnReconnected. "Rejoining...", the spinner and Home. The body is
  CoopReconnectMessage ("Reconnecting to your game ..."), not the prefab's WaitingEndRound ("Waiting
  for the end of the current round"): NK's server lets a player back at a round's end, ours at once.
  Home asks "Quit Game" / ConfirmQuitCoopMessage (ReturnHomeClicked); OK leaves the match for good
  (ticket forgotten, Leave sent) and goes home. Before 2026-12-21 this was only a helper-bar line.
- Host leaving the lobby before the match: BTD6 sends everyone out of it (coop-flow's finding,
  2026-12-21; the earlier note here that its lobby survives was wrong). Ours goes on, on purpose
  (docs/DEVIATIONS.md "Co-op"; transport.rs take_over_room,
  2026-12-21): on the host's goodbye, or its silence with no answer when asked again, the lowest
  player left hosts the room in slot 0 with a new invite and code; the others come over with their
  rejoin keys (LOBBY_RETURN 30 s each: one who missed the goodbye notices 15 to 20 s later) to their own seats. Everyone readies again. A room with mods
  that have files loses its mods (the new host may not have them all to give on).
- The game's join texts CoopLobbyNotFound / CoopLobbyIsFull / CoopHostDisconnected are not used by
  any 58.2 code (no reference to their literal slots), so join failures keep RustTD6's own texts.
- A player out of the match for good shows to the others as "<name> has left the game"
  (UiCoopManager.PlayerLeftGame @0x180daa900, CoopPlayerLeftMessage) or, after Remove, "<name> has
  been removed from the game" (PlayerRemovedFromGame @0x180daaa70, PlayerKickedFromGame), with the
  disconnected sound (read from the frames' Leave / Remove actions as they arrive, `Session::departures`;
  not during a catch-up replay).
- Not built, our own notes stand for it ("Waiting for the other players...", "Waiting for {0} to catch up..."): CoopSyncingPopup ("Waiting for other players ..." with the culprit's name and a
  countdown; InGame.Initialise's <>c__DisplayClass184_0.<Initialise>b__3 @0x180dfbe30 ->
  ShowDarkBlueCoopSyncingPopup). Its countdown and trigger come from NK's lobby server, which this
  lockstep doesn't have; ours come after 3 s of standstill.
- The others see "<name> disconnected" and "<name> has rejoined the game" (PlayerRejoinedGame) in the
  helper message.
- Tested over the relays: `tools/tests/test_coop_transport.py <coop-probe> --match --drop` (the
  connection drops at frame 30) and `--match --crash` (the guest's process ends at frame 30 and a new
  one rejoins from the ticket; also with 4 players): 120 frames, matching checksums.

## Host takeover

In the game the match runs on NK's servers, so the player who created it can leave or crash and the
others play on (CoopHostDisconnected). Here the host orders the frames, so another player takes over:

- The room lists every player's address (their endpoint id) and a hash (blake3) of their rejoin
  key; the host has a key too. Tickets carry every address (`Ticket::hosts`), saved again when the
  match changes hosts.
- A running match's host is gone when it says goodbye (`Bye` to everyone: it left on purpose and is
  removed) or after 3 seconds unreachable (a crashed host's connection isn't seen to close for a
  while, so 5 seconds without a word from it counts as a drop; it answers pings even when paused).
- The lowest slot still in the match and not away takes over (`take_over`): `Flow::resume` rebuilds
  the match order from the frames it has, its own unsent inputs go in, and it hosts with the same
  invite token from its own address (`Event::Host`: the game advances the frames from then on). The
  others go there with their rejoin keys, checked against the room's hashes.
- That player may be gone too (both left at once, or it left right after taking over). One that never
  answers within 20 seconds (`SUCCESSOR_TIME`), and then fails another try, is passed over and the next slot takes over. A player
  still catching up counts as away for this: it gets the away list (`Wire::Away`) with its `Resume`.
- A frame the old host sent that the new one never got: a rejoining player sends its last
  `IN_FLIGHT` frames (`Rejoin::ahead`) and the new host adopts the ones it lacks (`Flow::adopt`), only
  in the first 10 seconds while it holds the frames for the others to come back (so nobody can add
  frames to a match under way). A player whose frames differ (it came after those 10 seconds with
  a frame the new host lacks, or followed someone who went on alone) gets the whole match again from
  frame 1 (`rebase`), goes straight back to that host and has a fresh reconnect window for it.
  (Soak 2026-12-28: two players a frame ahead were dropped. Tests: `frames_*`.)
- The old host, after a crash, rejoins from its ticket like anyone: its own address is gone, so it
  tries the others' in slot order.
- Tested over the relays: `--match --host-crash` (the host's process ends at frame 30; slot 1 takes
  over, the old host rejoins from its ticket and replays the match; 2, 3 and 4 players): 120 frames,
  matching checksums.
- A host whose own game asks for no frame for 30 seconds (`GAME_STILL`, the limit guests have too: a frozen
  window, a computer asleep) lets the others go, and they carry on as after a host crash. It hosts nothing
  more until it has looked for their match; once its game moves again it joins that one as a guest.
- A host whose network goes while its game stays open never splits the match in two:
  - Players silent for 5 seconds are away (players ping every second; a dropped connection isn't
    seen to close for a while).
  - The host's own game gets a frame only once another player has it (an acknowledgement, or a
    rejoin past it). So it never plays a frame the others may never see: it has nothing to undo.
    Alone, frames are its own at once. Hosting so costs the host's game a round trip of delay.
  - A host left with no player connected (it lost them all, or just took over) holds the frames
    for 10 seconds (`ALONE_HOLD`). Meanwhile it tries the players' addresses every 2 seconds
    (`Rejoin` with `host: true`). If one of them hosts the match, it joins them as a guest: its
    game carries on, and its inputs not in a frame go again (`Event::Host(false)`).
  - Two hosts of one match (each side of a broken line went on; `Rejoin`'s `side`, transport.rs `Together`): the one more players
    played on with after the split keeps it (seats who had its frames since the other was lost, itself included), then the one that
    got further, then the lower slot. Only the lower slot answers (`YIELD`, or it takes the other in): asked twice at different times
    both could say yes. A host that is told the other's match goes on stands still, asks only that one (`side` 0) and
    joins it; not let in within 10 s, it goes on after all. A host with others connected also asks the missing ones, so a pair
    apart from a pair ends in one match. The one whose stretch is dropped gets its game rebuilt from the other's match, what it did
    meanwhile is done again there, and it is told once: "Connection was lost: you now follow {0}'s game".
  - Nobody plays on alone while their own network is out, guest or host, if a relay was ever reached: "Rejoining..."
    stays up, as in BTD6 (the match runs on NK's servers there: a player without a line sees CoopReconnectingPopup, the others play
    on). A guest waits up to 5 minutes, then "Disconnected" with Rejoin; a host goes on alone after that. With no relay
    (LAN) neither can tell whose network it is: both may play on, and the rule above settles it.
  - A host whose game closes while the guest's network is out: the guest hosts once it is back, and the old host can rejoin.
  - Tests, all in bad_network_tests.rs, with and without a relay, cuts of 5, 18 and 60 s: `two_players_one_of_them_cut_off`,
    `one_player_cut_off_never_undoes_the_others_match` (3 and 4 players), `two_against_two_end_in_one_match`,
    `two_changes_of_host_in_a_row` (both orders of return), `the_host_closes_while_the_guest_is_cut_off`.
- Tested over the relays:
  - `--match --host-outage` (the host's network goes for 6 seconds at frame 30, its game open), with
    2, 3 and 4 players: everyone ends with the same 120 frames and nothing replayed.
  - With 2 players, the takeover host joins the old one back; with more, the old host joins the
    takeover host.

## Tests over a bad line (no game data)

`coop/src/transport/bad_network.rs` is a made-up network in memory: the real encrypted connections play over it, and
a seed decides which packets are lost, late, doubled, out of order, cut short or damaged. A player's network can go out and
come back. `bad_network_tests.rs` plays the room, the start, mods, crashes, leaving and host changes over it with 2, 3 and 4
players (`cargo test -p rrbtd6-coop bad_network`, under a minute; `RRBTD6_TEST_SEED=7` for other luck). The clocks are real,
so a seed gives the same luck, not the same run to the millisecond.

## Room codes and links

- **Host's relay gone mid-match (2026-12-22).** The rejoin ticket keeps the host's direct addresses
  (`Ticket.direct`, refreshed at the start and every 600 frames) and a rejoin dials them, so a
  restarted guest finds a host whose relay went away (its published record names only the relay).
  Linux pair, host's internet cut 5 s into the match (docker bridge kept): 600 frames played; a drop
  at frame 300 reconnects; a crash at frame 300 rejoins from the ticket; digests equal.
  `coop-probe --drop-at=N` moves the drop/crash frame.
- **No relay (2026-12-22).** A relay that never comes up (25 s) ends only a host's room (nobody can
  find a host without one); a joiner that got in plays on directly. Test switch: RRBTD6_AUTOTEST +
  RRBTD6_COOP_TEST_NO_RELAY=1 (a relay that never answers). A Linux guest without a relay played 400
  frames (40 s), reconnected after a drop and rejoined after a crash, digests equal. `coop-probe
  --frames=N` sets the match length.
- **Join at once (2026-12-22).** Joiners don't wait for their own relay either: Join -> in the lobby
  went from 4.5 s to 1.7-2.1 s for a Linux guest at 150 ms ping (Mac guest 1.0 s); relay-only joins
  pass. Start -> frame 1: 0.5-0.9 s without the map load. `coop-probe` writes `times.txt` (ms from
  its start to invite / joined / room / start / prepare / running / frame 1).
- **Invite at once (2026-12-22).** A host shows its room and invite before its relay is up (the
  invite is only its endpoint id; joiners look its addresses up): 0.2 s on the PC instead of 3.4 s.
  The relay keeps coming up behind the lobby and still ends the room with "Relay service could not
  be reached" after 25 s. Joiners wait for theirs first. The 3.4 s was bind 2.3 s, all of it
  `SendARP` for the Wi-Fi gateway's MAC in netdev's interface scan (1.15 s a call; nothing uses
  the MAC; the vendored netdev now reads only the neighbour cache, and netwatch on Windows now uses
  the vendored netdev at all: it had pulled netdev 0.45 from crates.io), then about 3 s in iroh's
  first network report waiting out its probe timeout. `coop-probe --features probe-log` with
  `RRBTD6_COOP_LOG=iroh=debug` prints iroh's own log.
- **Codes.** The host's game lists its invite with the room code service (`web/rooms`, a
  Cloudflare Worker at its own workers.dev address, `SERVICE` in `codes.rs`) and gets an 8-character code, `K7QP-M3XD`, shown in
  the lobby. Its button copies the room's link. Typed codes (any case, dashes or spaces) are looked
  up there (`Client::join_code`). The code goes when the match starts or the room closes, and
  expires after 6 hours. Without the service, rooms show the long invite as before. Security:
  `web/rooms/README.md`.
- **Links.** `https://rusttd6.com/join?<code>` (`website/public/join.html`: shows nothing but opens
  the game; it embeds as "Join my game on RustTD6!") opens `rrbtd6://join/<code>`, which opens the game
  into the room from any menu (after a match under way).
  - On Windows the game registers that link type for the player (HKCU) when it starts, once per
    game location.
  - On Linux it writes a hidden desktop entry (`~/.local/share/applications/rusttd6-link.desktop`,
    MimeType x-scheme-handler/rrbtd6) and makes it the default with `xdg-mime`, once per game
    location (`links::register`); an AppImage registers the AppImage (`$APPIMAGE`), whose launcher
    passes the link on. Before 2026-12-21 Linux had no handler: join links did nothing there.
  - A link opened while the game runs goes to it over a local socket (`links.rs`: 127.0.0.1, a
    random key in `instance.json` in the data folder) instead of starting a second copy.
  - The launcher passes a link on to the game.
  - Opened while playing, the game pauses and asks "Join Co-op" (Join / Not Now). Join leaves for
    the room. A co-op match is closed without leaving it, so it can be rejoined later from the
    Co-op screen (`Client::suspend`). A game on your own ends, as games in progress aren't saved.
  - macOS: the app (its Info.plist, release.yml) claims rrbtd6 links. A link arrives as an Apple
    Event ("GURL"), which the launcher takes first thing (`launcher/src/macos_link.rs`: it waits
    for that or the plain start event, about 0.1 s) and passes on to the game like on Windows.
    Tested on the Mac with a test app: the link arrives, a normal start doesn't wait, and the
    setup window still opens after.
- Tested: `node web/rooms/test/test_worker.mjs` (the Worker's rules, on a local stand-in), and
  `--match --codes` over the relays against that stand-in (`RRBTD6_ROOM_SERVICE`).

## Placement areas overlay

While a tower is placed, the division's areas show on the ground (InGameUi.unity's
`CoopAreaProject` / `CoopAreaProjectYours` meshes and `CoopAreaLineRenderers`): the player's own
(and unclaimed) areas in `CoopYourArea` green (49, 255, 101, 153/255), the others' with the range
material (`RangeTexture` at uv 0: its invalid red), white `CoopWhiteLine` edges 2.468 wide, all fading in over 0.25 s
(`MPB_LerpFloatOnEnable` on `_Alpha`). `main.rs` draws them with `render3d::ground_polygon`.

The lobby starts a map on its own division (`CoopLobbyScreen.OnMapChanged` @0x180d6a6d0 sets `CoopDivision.DEFAULT`, which
`MapInfoPane.SetCoopMapDivision` @0x18083b450 reads from `MapDetails.coopMapDivisionType`; ours: ui/mapset.json `division`), and
its picture shows halves for up to two players present, quarters for more, as the match uses.

## Security (reviewed 2026-11-29)

- Transport: iroh (QUIC + TLS) end to end; each peer is its endpoint's public key, taken from the
  invite, so relays only forward ciphertext. Messages are length-capped (64 KiB) and rate-limited
  (64 a second per connection); the sender's slot comes from its connection, never the message.
- A guest's acknowledgement that doesn't fit (before the match, an unknown frame, twice) is refused,
  not the end of the room. A guest whose frame digest differs from the host's is taken out of the
  match (`Flow::take_diverged`), so one player's bad or lying acknowledgement doesn't stop everyone.
- Rejoining needs the slot's rejoin key AND its own endpoint (the connection's id, proven by TLS):
  the ticket keeps the endpoint's secret key on the device (`Ticket::secret`) so a restarted game
  is the same endpoint, and a key another player saw (it goes to whoever hosts) can't take the slot.
  Protocol 23.
- Connections still handshaking are capped at 4 on their own (5 s per step), so stalled strangers
  can't block joins or rejoins; rejoin catch-up batches are sized under the message cap; a rejoining
  player checks the room it's sent like any room.
- Room mods: art paths are three plain segments under assets/ with no Windows device names or
  trailing dots; a player can only trigger mod script events a widget of that mod binds to a button.
- Known limits (design): the host orders every frame, so a malicious host can forge other players'
  inputs (signing inputs per player would close it); for 10 s after a takeover a rejoiner's frames
  the new host lacks are adopted by sequence order only.

## Determinism guard (no game data)

`renderer/src/determinism_tests.rs` runs the simulation from a hand-written fixture
(`renderer/fixtures/determinism/game.json`, written by `make_fixture.py` beside it: six tower kinds
on different parts of the sim, every Power the clone simulates, a tower Power) through a scripted
match, and compares every frame's `coop_digest` plus named fields. Checks: the same match twice;
a save taken at a round end at a random frame (`RRBTD6_DET_SEED`) loads back to the same save;
two loads of that save play on identically. A failure names the first frame and field. A loaded
game is not expected to equal the uninterrupted one (a map save leaves out weapon cooldowns, the
projectile counter and statistics, as MapSaveLoader does); the ignored test
`a_loaded_game_against_an_uninterrupted_one` prints where they part. Runs in the PR workflow
(`.github/game-tests/determinism.txt`).

## Not yet

- Resyncing a player whose simulation diverged (the game's `allowResync`): it needs the host's
  whole state sent over, and there's no full-state serializer yet.
- Custom maps in rooms.

## Lobby screens: matching the game (in progress, 2026-11-28)

From the game's code (CoopLobbyScreen, CoopPlayerPanel, PlaySocialScreen):

- Done:
  - Create Match opens the room at once on the last map (OnCreateGameBtnDown -> Lobby.Create;
    InitUI takes InGameData's selected map).
  - Only the host has Ready, with two or more players, and once (UpdateButtonStates, OnReadyClicked): it
    starts the match ("Game starting soon ...", CountdownToGame). A guest's game reports ready by itself
    once the mods and the custom map are here. Every screen, checked: research/coop-screens.md.
  - Code box: "Copy Code"; its tick for a second after copying (CopyLobbyCodeAsync); the eye toggle
    hides the code (LobbyCodeHidden; saved as `coop_code_hidden`).
  - Player panels: LvlHolder rank badge, the best co-op medal and its count
    (PlayerInfo.medalIndex/medalCount from MapInfoManager.GetBestDifficultyReached(coop);
    CoopDifficuiltyMedalPanel's sprites MedalCoopBronze .. MedalCoopImpoppableHematite).
  - A player's info opens their profile (PlayerInfoClickedAsync -> PlayerStatsUI): each player
    shares a public profile (`Command::PublicProfile`, at most 24 KB, relayed by the host to
    everyone and to later joiners; tested by the room relay test). Their profile shows the Others
    group and their public stats only. Back returns to the lobby.
  - Rewards: the Monkey Money a co-op win pays (SetMap / SetGameMode -> LootPanel.Bind
    (GetVictoryLoot)). The game type dropdown is shown, not interactable, with only Standard
    (UpdateButtonStates). The map pane shows this player's co-op medals for the map, on a gold or
    black background once all are earned (MapInfoPane.ShowMedals).
  - Join Match: a code under five characters shows "Please enter a valid code" (OnGo); otherwise
    "Looking for Game" with Cancel stays up until the room opens (ShowSearchingUi), and a room
    that can't be joined says why in a popup.
  - In the match (CoopInGamePlayerPanel): the host marker on whoever hosts now (ShowHost,
    `Event::HostSlot`); a mute button per player hiding their emotes (MuteButtonClicked); a
    disconnected player shows "Disconnected" with Remove (PlayerDisconnected). Remove asks "Are you
    sure you want to remove {name}?" (RemoveClicked) and sends `Action::Remove`. The host takes it
    only for a disconnected player, and that player's Leave goes in the same frame: they're out,
    their towers and cash go to the others (RunRemovePlayer). Protocol 20.
- End screens:
  - Victory (CoopVictoryUI, coop_end.rs): each player's stats panel with their callout
    (callouts::coop_pick, as CalloutManager: research/coop_callouts_spec.md), Next to the freeplay
    page (player panels, ribbons, confirm panels, rewards), Home / Review Map / Freeplay. Freeplay
    can be pressed after ServerEvents.Coop.freeplayTimer (5 s). The match enters freeplay once
    every player still in it has pressed it (coop_game.rs), and the screen closes then.
  - Per-player session stats: Game::coop_stats (bloon kinds credited to `hit_tower`'s owner, sold
    towers' pops and damage) plus the replica's (actions' placements, spending, abilities, Powers,
    cash given and received), each player's eco (their towers' collected cash) and damage to
    bosses. Insta Monkeys: none here.
  - Defeat (CoopDefeatUI, coop_defeat.rs): title Defeat (Game Over in freeplay), "Round {n}", the
    bloons that leaked, the same stats panels (coop_end::stats_panel), Home / Retry / Review Map /
    Continue. Retry and Continue unlock after ServerEvents.Coop.timerSettings.defeatScreenWait (5 s)
    with their Timer images filling. It opens on DefeatIn, or on the stats (Next
    to DefeatIn) after a freeplay game over: the CoopDefeat controller's state machine. The unused "Continue game?" Timer panel stays off (no
    CoopDefeatScreen field uses it).
  - Continue (`Action::Continue`, protocol 21): the presser pays Monkey Money from their own
    profile once the match applies it (ContinueAction_Impl; `Replica::continues`: a second press
    in the same frame is refused and costs nothing; the first Continue ever is free:
    continuesUsed), then everyone's match replays the lost
    round (Game::continue_after_defeat: cost x 10 cash split over the players, x 5 in Half Cash; lives
    and shield back to the start; bloons, projectiles and cooldowns cleared; auto start held until
    Go). Not in CHIMPS or Deflation (DisableContinueModModel). The Defeat screen closes for all.
  - Restart (`Action::Restart`, after "Restart?"): everyone's game goes back to the copy kept as the
    match began (Replica::start), the frames carry on; with a player gone, the starting cash is split
    over those left.
- Not in RustTD6: the Public button (public matchmaking; the owner decided against it).
  - A player coming in or leaving sounds (UIConnected / UIDisconnected: CoopLobbyScreen.PlayerJoined 58.2
    @0x180d6c510, PlayerLeft @0x180d6cab0; coop_session.rs `lobby_sound`), 2026-12-29.
  - Empty slots: the spinner and "Waiting for player..." (SetSlotOpen / SetLobbyPublic, a private
    lobby); open/close slot buttons for the host only (RefreshOpenCloseButtons); no Invite (no
    platform friends).

- Test-only network cut: with RRBTD6_AUTOTEST and RRBTD6_COOP_TEST_CUT=<seconds> set, a guest's
  connection goes dead that long after its match starts and its rejoin attempts fail from then on
  (`transport::test_cut`), to bring up the Disconnected popup on any platform without admin network
  changes. `tools/coop_soak/cut3.sh` (mini PC, three soak clients in docker): the cut guest showed
  Reconnecting 1..6 then Disconnected after ~30 s; host and the other guest finished in step
  (2026-12-22). With two players the cut guest no longer takes the match over: it shows the same.
- **A guest hosts only when the host is gone, not its own network** (`transport::host_check`,
  2026-12-22). Before a takeover the successor opens a new endpoint: no relay answers = its own
  network is out (it keeps dialing until the popup with Rejoin); the host answers = keep dialing;
  a relay answers and the host doesn't = take over (about 6 s after the host is lost, 5 s before).
  A new endpoint, because the match's own one can take a dead relay connection for a live one.
  Without a relay (LAN, relays blocked: never reached one this session) nothing tells a dead cable
  from a dead host, so it hosts as before: a crashed host is the likelier case, and two matches
  that went on apart come back together (`find_host`, `rebase`), one of them rebuilt.
  Cost, accepted: a LAN pair that had reached a relay, whose internet fails and whose host then
  crashes, looks like its own network being out: the guest gets the popup instead of the match.
  (`TAKEOVER_AFTER`, 3 s, is the least; the first failed attempt makes it about 5 s on a LAN.)
- **Any-system test switch.** `RRBTD6_COOP_ANY_PLATFORM=1` with `RRBTD6_AUTOTEST` (both players)
  leaves the system out of the room identity (`identity::any_platform`), for cross-system soaks and
  friend tests with a system outside the host's group. Versions and game data still have to match.

## Across systems (2026-12-31)

`identity::play_group`: Windows x86_64, Apple Silicon Macs and (1 Jan 2027, below) Linux x86_64 are in one group (three matches between the first
two with each one's own data, 1 Jan 2027: bosses, the crosspathing mod, Paragons, drops, a host crash with the other system
taking over; no difference up to round 102, tools/coop_soak/win_mac.py); Intel Macs, Windows on ARM and iOS only with their own. Of the identity's parts only the platform name differed between the two:
a real setup on the Mac from the 58.2 game files (then the hosted pack) gave 202 files (game, maps,
data) identical to a Windows install's, and before the pack the six hashed files were already
canonically equal (key order, nulls, numbers). The only differences then were last-bit floats in
five maps' `sold_anims` / `sold_fx` rotations (drawn only; the pack replaces them anyway). Line
endings and file writers don't count (canonical JSON hash). Not in the identity on any system:
maps' map.json / mechanics.json and game_mk.json (the same pack gives them).

Linux: a real setup's game files (game/*.json) are the same bytes as a Windows install's and the Mac's. One match in December drifted
(Mac + Linux, `ml1`); its likely cause was P-WRATHMARK (history/sim-fixes-done.md): a Druid Paragon's Wrath marked models by their
memory address, so a temple upgraded meanwhile could differ between any two computers. Before the fix 3 of 4 seeded Mac + Linux
matches with a temple under the Wrath differed (`game/cross_play.rs`, CROSS_WRATH) and 2 of 4 Windows + Mac; after it none. Live
matches since, each with temples and gods upgraded under the Wrath: 9 of Mac + Linux (4 with a host crash, takeover and rejoin from the
state) and 4 of Windows + Mac + Linux (2 with a crash), 163,146 frames compared, no difference and no resync; the last 5 with the real
check, no test switch. More with `RRBTD6_COOP_PLAY_WRATH=druid+temple` (MM_ENV) through tools/coop_soak/win_mac.py with MM_SIDES="pc mac linux".

Direct connections: iroh's port mapper (UPnP, PCP, NAT-PMP; never in tests or test tools,
`transport::port_mapping`), and Settings > Advanced > Help > Fixed Co-op Port (Advanced) (UDP 47777,
settings.json `coop_port` for another) to forward on a router (coop/README.md). A connection that stays on the relay for 8 s is named in the
lobby (`Event::OverRelay`).
- `tools/coop_soak/roster.py <game> <out> <player folder> ...`: every hero with every skin, drawn: matches of two to four games on
  one computer, everyone with a different hero, each placed, levelled and used beside towers, Paragons and sales; `ROSTER_PASS`
  shifts the seats. Fails on a panic, a closed game, a hang over 2 s, a resync, differing digests, a shown price that isn't the
  charged one, a hero never placed. It found that a skin id with a space ("Wolfpack Quincy") cost its player the whole profile
  (2026-12-30). On Windows run it under `hidden_desktop.py`, a desktop that is never shown.
- `tools/coop_soak/friend.sh <run> <host> <guest>` (pc | mac | linux): invite -> join -> play ->
  drop -> crash/rejoin with the real simulation and the any-system switch, every frame compared
  (debug test builds; a release test build OOMs the 15 GB mini PC). 2026-12-22: Mac host, Linux
  guest PASS (1500 frames, drop@500, crash@1000, rejoin from the ticket); Windows host / Mac guest,
  Mac host / Windows guest and Windows host / Linux guest PASS too (every frame equal).
- The Disconnected and ErrorRejoining popups show internal protocol errors ("Duplicate frame
  acknowledgement") as a plain sentence (`coop_lost::plain_reason`); the original goes to stderr.

## Bloon looks (Trophy Store skins, decals, pop effects), 58.2

VERIFIED-DECOMP. Looks only: `Bloon::emission` / `look` and `BloonLooks` (trophy_cosmetics.rs) are in no checksum and in no rule.
- Players: NetworkedUnityToSimulation..ctor @0x1807f61b0 calls CosmeticHelper.SetCosmeticsForCoopPlayer @0x1813a3970 for each player in
  order. One with nothing equipped counts; one who leaves keeps their looks (RemoveCosmeticsForCoopPlayer has no caller).
- CosmeticHelper.GetBloonModel(name, number, useRoot) @0x1813a1d50: player = players[number % count]. The number is Bloon.emissionIndex,
  the bloon's place in its round's emissions (Spawner.Process @0x1812b3e60); its children, a Regrow's growth, a cleanse, a squeeze and a
  scrap keep it. A Red made by a morph and a bloon lowered by Syphon Funding take the tower owner's.
- Plain, whoever plays: bosses, what they and Reanimate spawn, and every bloon with BloonModel.disallowCosmetics (`takes_looks`).
- INFERRED: the owner's number for the morph and Syphon is the slot + 1.
- Each player's items go in `PlayerProfile.trophies` (protocol 47).
