# Rush Hour

A JSON mod with no code: every bloon of a round comes as a crowd, and the player picks how large in the mod's
settings. A crowd pays together what the one bloon paid, and a leaked crowd costs the same share of your lives.

What it shows:

- `settings` of a mod's own, with a `label`, a `section` heading and a `description`, used in the content as
  `{"$setting": "crowd_size"}`. The game checks the content at each setting's default, lowest and highest value.
- `crowd`: `count`, `moab_count` for blimps, the least time between two bloons (`gap`, `moab_gap`) and `speed`.
- `all_modes`: one patch for every mode the game has.

Nothing to build. Check it, then copy the folder into your game's `mods/` folder and enable it in Mods:

```
python -I tools/mod_check.py tools/mod_examples/rush-hour
```

Every field is described in `mods/README.md` ("Optional Sandbox settings", "Squads, crowds and big worlds").
