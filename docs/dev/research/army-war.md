# Army War (tools/mod_examples/army-war)

## Bosses' special attacks in the mod's rounds: not built (2026-12-28; only if the owner asks)
- Today BossGame (game/bosses.rs) tracks one boss and also owns the event's HUD, timer, victory and spawn rounds; a mod's bosses have their model and bar, no attacks.
- Cheaper (medium): the oldest wave boss gets skulls and attacks through a flagged BossGame with the event parts off. Full (large): per-boss state everywhere.
- Could break: real boss events (matched to recordings), co-op determinism, saves, round end/victory, Army War balance (tuned without attacks), lag from minions.
