# Army War (tools/mod_examples/army-war)

## Bosses in the mod's rounds (built 2026-12-28)
- `Game::wave_boss` (boss_event::dress_wave_bosses) becomes `boss_game` with `BossGame::wave` at the first mod boss: the real rules, tier health = the mod's bloon health; no event HUD, penalty, victory or tiers. `RRBTD6_NO_WAVEBOSS`.
- One boss at a time (owner): weaker newcomer skipped, stronger one (`next`) comes when the first dies. Test: army_war_bosses_run_the_boss_rules.
- A wave boss holds its round open. Its minions are "~plain" bloons with the normal game's health (not the crowd's 300%). First boss health 0.08 (balance bot: poor one-kind defences die at it, sensible ones beat it).

## Lanes and shortcuts (2026-12-29)
- Blimps, bosses and Moabs-tagged rocks take the BIG ways: straight, never weaving or cutting. Only small bloons stray.
- `beside_by` pulls a lane's offset in where a bend is tighter than the offset, so no way runs backwards. Test: no_way_runs_against_the_road (all maps, scales 2-5).
- A shortcut is cut only when the road does not double back into or out of it, never through hidden stretches; both corners are rounded.
- Mod setting `boss_screens` (default 0): wave bosses' full-screen layers are left out (display only). Map ambience was already never applied to wave bosses.
- Load memory: path tables (quick point, rotation, height, segment) are one entry per 0.01 units. A mod's world uses 0.25 or coarser, at most 3M entries (`world::table_step`): XFactor 2.0 GB -> 89 MB, Balance 2.7 GB -> 78 MB, all 91 maps under 120 MB (sim). Check: `army_war_load_memory` (ignored).
