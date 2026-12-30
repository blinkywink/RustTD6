# Star Pupil

A Rust/WebAssembly mod: at the end of a round, each player's tower with the most pops in that round (at least 10)
gets its cheapest next upgrade for free. A hero gets 2 xp a pop instead.

What it shows:

- `helpers::next_upgrade` and `cmd::upgrade_tower`: what an upgrade costs now, and buying it as the player would.
- `cmd::hero_xp`, and telling a hero from a tower (`tower.hero.max_level` is 0 for a tower).
- `on_round_start` and `on_round_end` together, with a note kept on each tower (`entity::set_data`).
- One winner for each player in co-op (`tower.player`, `players::mask`).

Build and check it (Rust with the `wasm32-unknown-unknown` target):

```
sh tools/mod_examples/build_all.sh star-pupil
python -I tools/mod_check.py tools/mod_examples/star-pupil/out/mod.json
```

Then copy everything in `out/` to `mods/star-pupil/` in your game folder and enable it in Mods.
