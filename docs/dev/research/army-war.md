# Too Many Monkeys, first called Army War (tools/mod_examples/army-war; id army-war)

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

## Settings (2026-12-29)
- Normal mod settings (values travel as before: saved with a match, baked into a room's packages by the host).
- Bosses: a switch per family (`boss_<family>`, on). A round whose boss is off gets one of the families that are on, in turn, with the health its own boss had; all off: no boss (`Push::lineup`, `mod_squads.rs`). One family alone has 5 tiers for 6 rounds: one round shares another's health. A boss added to `BOSSES` in mod.py gets its switch by itself.
- `boss_health` 50-200 %, `amount` 50-150 % (same money per round, lives unchanged), `wander` Off/Normal/A lot, `shortcuts`, `calm` (pause before boss and tenth rounds). Defaults compile to exactly the game as before (test `army_wars_small_settings`).
- Engine: `"switch"` and `"names"` setting forms, 32 settings a mod, the Custom Rules settings page scrolls.

## Squad paths (2026-12-30)
- Each path is one kind of monkey (mod.py `line`/`path`): +1 a tier, the kind's tiers up, both real 5th tiers at 5; the others stand at their tier 1 once another path is at 3 (`helped`). Upgrade texts are generated from the roster.
- Outlaws (Scrappers, Desperados, Beasts) is the eighth squad; every shop tower is in a squad (test `every_tower_of_the_shop_is_in_a_squad`). Glue with Ice, Tacks with Spikes, Snipers with Dartlings, Skywardens with Helis. The lucky dip draws every land tower.
- Squad members pick their own places (`squads.rs`: mortars, Dartlings, helicopters, beasts) and a squad's Beast Handlers merge their beasts by themselves. A promoted monkey stands where the one it replaces stood.
- Bosses: seven families; Dreadbloon (round 50) and Diamondback (round 90) joined.
- Old saves: by the way squads are stored, each should keep its three path numbers and money spent and take the new monkeys (tested with a made-up older roster: `a_save_from_before_a_roster_change_loads`).
- Balance is not met: with the test player (`army_paths`, `--ignored`) most squads on one path die before round 40; City and Outlaws die even with unlimited money (their limit is room and damage, not price).

