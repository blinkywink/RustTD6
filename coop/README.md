# Co-op

Private co-op for two to four RustTD6 players, over encrypted peer-to-peer connections. This crate handles
rooms, invites, connections and the order of each match's inputs. The game's side of it is in
[`renderer/src/coop_game.rs`](../renderer/src/coop_game.rs), and the detailed notes are in
[`docs/dev/COOP.md`](../docs/dev/COOP.md). It can't join BTD6's own co-op rooms.

## How it works

- **Connections** use QUIC through [iroh](https://www.iroh.computer). Players connect directly when they
  can and through a relay when they can't, so nobody needs to forward a port (it can help, see below). This depends on iroh's public
  discovery and relay servers.
- **Room codes** are 8 characters. The code service in [`web/rooms`](../web/rooms/README.md) swaps a code
  for the room's invite, which holds a random 128-bit secret. If the service is offline, the lobby shows
  the full invite instead.
- **Matches** run in lockstep. The host puts every player's inputs in order and sends them out in frames
  of six simulation steps (a tenth of a second), and each computer runs the same simulation. The players
  compare checksums as they go. A guest who goes out of sync gets the host's state again, up to twice in
  a match.
- **Leaving and coming back:** a player who drops out can rejoin, and if the host leaves, another player
  takes over.
- **Cash** is kept per player. Pop and round income is shared, and tower income goes to the owner.

Everyone in a room needs the same RustTD6 release, the same BTD6 version and the same game data. All of this
is hashed when a player joins (`src/identity.rs`), and a refused player is told what differs. Windows, macOS
and Linux players can play together.

## Forwarding a port (advanced)

Only do this if you know how to change your router's settings. Most players never need it:
RustTD6 connects players directly when it can, and goes through a relay server when it
cannot (a bit slower, nothing else changes). A wrong router setting can open your network to
others.

1. In RustTD6, turn on Settings > Advanced > Help > Fixed Co-op Port (Advanced). It is used from
   your next room.
2. In your router, forward UDP port 47777 to the computer you play on (its address in your home
   network). No TCP port is needed.
3. Host or join again. One computer per router can have the forwarded port; one player of a room
   having it is usually enough.

Another port: put `"coop_port": 51000` (1024 to 65535) in settings.json and forward that one.
Turn the setting and the router's rule off again when you no longer need them.

Players send each other their display name, profile and pictures, the room's settings and mods, their
inputs and checksums, and the match's state when someone rejoins. No Ninja Kiwi account is used.

## Tests

```sh
cargo test --profile game -p rrbtd6-coop
cargo test --profile game -p btd6-game coop_replay_tests                       # needs the extracted game data
cargo test --profile game -p btd6-game coop_digest_benchmark -- --ignored --nocapture
```

`coop-probe` tests the connections between separate processes. It needs an internet connection but no game
data:

```sh
cargo build --profile game -p rrbtd6-coop --bin coop-probe
python -I tools/tests/test_coop_transport.py path/to/coop-probe.exe                      # joining and leaving
python -I tools/tests/test_coop_transport.py path/to/coop-probe.exe --match --players 4  # a match
python -I tools/tests/test_coop_transport.py path/to/coop-probe.exe --desync             # players out of sync
```

Its `--help` lists the tests for dropped connections, crashes and room codes.

This one opens two to four game windows, plays a short match with one Dart Monkey each and checks that
every player ends up in the same state. It needs the extracted game data:

```sh
python -I tools/tests/test_coop_game.py path/to/btd6-game.exe --players 4
```
