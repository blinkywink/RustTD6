# Room code service (Cloudflare Worker)

A Cloudflare Worker (`src/worker.js`) with a D1 database, at its own free address
(`https://rusttd6-rooms.<your account>.workers.dev`). The website stays on GitHub Pages.

- **Short room codes.** A host's game lists its room's invite here and gets an 8-character code,
  shown in the lobby as `K7QP-M3XD`. Friends type the code, and their game looks up the invite.
- **Join links** (`https://rusttd6.com/join?K7QPM3XD`) are on the GitHub Pages site
  (`website/public/join.html`): the page shows nothing but opens RustTD6 (`rrbtd6://join/K7QPM3XD`)
  into the room. Shared in Discord and the like, it embeds as "Join my game on RustTD6!". The
  lobby's Copy Link button copies this link.

Until the Worker is set up and its address is in `SERVICE` in `coop/src/codes.rs`, rooms show the
long invite, and pasting it still works.

## Security

- **The invite stays the real key to a room.** A code only stands in for it while the room is
  waiting for players.
- **Codes don't last.**
  - The host's game deletes its code when the match starts or the room closes.
  - Any code is gone after 6 hours.
- **Guessing doesn't work.**
  - Codes are 8 characters from 32 letters (40 bits).
  - Each address gets 20 lookups and 10 new rooms a minute.
  - Without its rate limit settings the Worker refuses everything rather than run unlimited.
- **Deleting needs the host's secret.**
  - The host gets a random secret with its code; the database keeps only its hash.
  - A wrong secret gets the same answer as a right one.
- **Only the game can use the API.**
  - No cookies, no CORS headers (other websites can't use the API), and no logging of invites.
- **The join page** only reads a code made of the 32 letters before opening the game with it.

## What you do on Cloudflare (one time)

Nothing about the website or the domain changes: rusttd6.com stays on GitHub. You need a free
Cloudflare account and Node.js. Run these in a terminal in this folder (`web/rooms`):

1. **Log in.** A browser opens; allow it.
   ```
   npx wrangler login
   ```
2. **Create the database.**
   ```
   npx wrangler d1 create rusttd6-rooms
   ```
   It prints a `database_id`. Paste it into `wrangler.toml` in place of
   `PASTE_THE_DATABASE_ID_HERE`.
3. **Create the table.**
   ```
   npx wrangler d1 execute rusttd6-rooms --remote --file schema.sql
   ```
4. **Deploy.**
   ```
   npx wrangler deploy
   ```
   It prints the Worker's address, `https://rusttd6-rooms.<something>.workers.dev`. That address
   goes in `SERVICE` in `coop/src/codes.rs`, and the next build has room codes.

To update the Worker later, run `npx wrangler deploy` again.

## Crash reports

The same Worker takes the launcher's crash reports (`POST /crash`, `src/crash.js`). To turn them on
(in this folder, after `wrangler login`):

```
npx wrangler d1 execute rusttd6-rooms --remote --file migrations/0002_crashes.sql
npx wrangler secret put CRASH_KEY          # any long random string: opens the list page
npx wrangler secret put DISCORD_WEBHOOK    # optional: a message for each new crash signature
npx wrangler deploy
```

The list is `https://rusttd6-rooms.thetrueblue27.workers.dev/crashes?key=<CRASH_KEY>` (newest first,
count and first/last seen, a click opens the latest report). 5 reports a minute per address, 150 KB
each, 2000 groups, groups unseen for 90 days are deleted hourly. The launcher sends there by default
only when the player ticks "Send crash report"; `crash_report_url` in rrbtd6.json (empty = never
send) or `RRBTD6_CRASH_REPORT_URL` changes it. Tests: `node web/rooms/test/test_crash.mjs`.

## Testing locally (nothing to install besides Node 22.5+)

```
node web/rooms/test/test_worker.mjs          # the Worker's rules
node web/rooms/test/test_crash.mjs           # the crash report routes
node web/rooms/test/dev_server.mjs 8788      # a local stand-in for Cloudflare
```

With the stand-in running, a full relay match joined by code:

```
RRBTD6_ROOM_SERVICE=http://127.0.0.1:8788 python tools/tests/test_coop_transport.py target/game/coop-probe.exe --match --codes --players=3
```
