# Signal Flare

A Rhai mod: press G, click on the map, and every bloon within 45 of the click is dazzled for 4 seconds (slower,
and each hit does 1 more damage). Blimps don't mind. The next flare is ready after 20 seconds, for each player.

What it shows:

- `pick_map` and `on_map_pick`: asking a player for a point on the map.
- One player's key, question, popup and wait in co-op (`player` in the event and in the commands).
- `query` with a circle, and a status put on what it found, with the answers of `apply` (0 done, 3 immune).
- A script written inside `mod.py` with `source=`.

Build and check it (no Rust needed):

```
python -I tools/modsdk.py build tools/mod_examples/signal-flare/mod.py --out tools/mod_examples/signal-flare/out/mod.json
python -I tools/mod_check.py tools/mod_examples/signal-flare/out/mod.json
```

Then copy `out/mod.json` to `mods/signal-flare/mod.json` in your game folder and enable it in Mods.
