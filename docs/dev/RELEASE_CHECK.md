# Release check: the version after 0.876

What a player's update from 0.876 needs. State of 2026-12-24 (tag `v0.876` against pubsync); redo the checks when
pubsync has moved.

## What changes for the player

| Area | Change since 0.876 | State |
|---|---|---|
| Game data | many steps raised, so the update reads BTD6 again (`assets_revision` in `version.json`); the installed version stays playable until it succeeds | handled |
| Old files an update keeps | maps without `has_id`, the old Ray of Doom beam (`drop_*` in `extract_all.py`) | fixed; not tested on a real install |
| Update staging | 0.876's launcher seeds the same folders the current one does | tested on Windows and Linux with made-up data; what 0.876's launcher gets wrong and what setup now makes up for: `SETUP_CASES.md` |
| Co-op | protocol `coop::VERSION` 34 -> 40: both players must update; old and new cannot play together | say so in the release notes |
| Saved games | format 2; older saves are converted on load | unit tests only; load a real 0.876 save |
| Settings | `show_mods` moved to `show_mods_button` (off); installed mods, their state and settings stay | unit test |
| Profile | new `boss_tiers`; the black CHIMPS border now needs a win without loading a save | handled by defaults / tests |
| Python runtime | the macOS / Linux download is checked against its SHA-256 | unit tests; no real download tried |

## The owner must do (in this order)

1. **Publish the hosted numbers pack.** The one named in `tools/hosted_data.json` was made with older export tools, so
   `tools/tests/test_data_pack.py` fails and the release's test job with it (the only one of its Python tests that
   fails). First run
   `CLIENT=<a built btd6-game.exe> sh tools/test_update_from.sh`, then from a checkout whose `local_extracted` holds the current numbers one command,
   `sh tools/publish_data.sh`: it takes the art list from that test install, builds the pack, applies it to a copy and
   compares every data file, uploads it and commits `tools/hosted_data.json`. `BUILD_ONLY=1` stops before the upload.
2. **Deploy the room server's crash reports** (not live: `GET /crash` answered 404). In `web/rooms`:

       npx wrangler d1 execute rusttd6-rooms --remote --file migrations/0002_crashes.sql
       npx wrangler secret put CRASH_KEY          # any long random string
       npx wrangler secret put DISCORD_WEBHOOK    # optional
       npx wrangler deploy

   Until then "Send crash report" fails and the report stays on the player's PC.
3. Bump `VERSION`, `sh tools/publish.sh`; write the release notes (co-op needs both updated).
4. After the release: update the own install and read `%LOCALAPPDATA%\RustTD6\setup.log`.

## Mod index and community lists

The mod catalogue (`rusttd6-mods` main `index.json`) and the community lists (`community` branch, `mods/`,
`challenges/`, `maps/` `meta.json`) answered 200 on 2026-12-24. Nothing to publish for this release. Not tested: that
the new build reads today's catalogue and installs a mod from it.

## Still untested

- A real update from 0.876 (`sh tools/test_update_from.sh`), on Windows; no macOS or Linux update at all.
- A fresh setup with today's tools on macOS / Linux.
- Co-op across two machines on protocol 40.
- A 0.876 saved game, profile and installed mods carried over by the real update.
