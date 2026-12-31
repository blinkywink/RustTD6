# Room code service (Cloudflare Worker)

A small server for co-op room codes and crash reports: a Cloudflare Worker (`src/worker.js`) with a D1
database. The website isn't part of it and stays on GitHub Pages.

- **Room codes.** The host's game stores its room's invite here and gets an 8-character code, shown in the
  lobby as `K7QP-M3XD`. A friend's game looks up the invite by that code.
- **Join links.** `https://rusttd6.com/join?K7QPM3XD` opens RustTD6 in the room. The page is
  `website/public/join.html`, and the lobby's Copy Link button copies the link.

The game finds the Worker by the address in `SERVICE` in `coop/src/codes.rs`. If the service can't be
reached, rooms show the full invite, which can be pasted instead of a code.

## Security

- The invite is the real key to a room. A code only stands in for it while the room is waiting for players.
- A code is deleted when the match starts or the room closes, and after 6 hours at most.
- A code is 8 characters from a set of 32 (40 bits), and each address gets 20 lookups and 10 new rooms a
  minute. Without its rate limit settings the Worker refuses every request.
- Deleting a code needs the random secret that the host got with it. The database only keeps a hash of the
  secret, and a wrong secret gets the same answer as a right one.
- There are no cookies or CORS headers, so other websites can't use the API, and invites aren't logged.
- The join page only accepts a code made of those 32 characters.

## Setting it up on Cloudflare

You need a free Cloudflare account and Node.js. Run these in this folder (`web/rooms`):

1. **Log in.** This opens a browser.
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
