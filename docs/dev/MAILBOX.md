# The mailbox: sending a letter

Players read letters on the main menu's Mailbox. All letters are in one public file, so sending one
needs no new version of the game: change the file, and every player has it at their next game start.

- **File:** `mailbox/mail.json` on the `community` branch of `blinkywink/rusttd6-mods` (beside `mods/`
  and `challenges/`). While it isn't there, the mailbox is empty.
- **Code:** `renderer/src/mailbox.rs` (rules, download), `mailbox_ui.rs` (screen, opened letter).

## Steps

1. Add the letter to the file's list. The order in the file doesn't matter.
2. `python tools/mailbox_check.py mail.json --data local_extracted` must say `fine`. It finds
   everything the game would leave out or cut, and characters its fonts can't draw (the Chinese,
   Japanese and Korean fonts hold only the characters BTD6 itself uses).
3. Commit the file to the `community` branch. GitHub may serve the old file for about five minutes.

```json
{
  "version": 1,
  "letters": [
    {
      "id": "2027-01-15-hello",
      "date": "2027-01-15",
      "kind": "generic",
      "title": "Hello!",
      "text": "First paragraph.\n\nSecond paragraph.",
      "link": { "text": "Read more", "url": "https://github.com/blinkywink/RustTD6" },
      "translations": { "de": { "title": "Hallo!", "text": "Erster Absatz.", "link": "Mehr lesen" } }
    }
  ]
}
```

| Field | | |
|---|---|---|
| `id` | needed | Letters, digits, `-`, `_`, `.`, at most 64. **Never change it and never use one again**: what a player read or deleted is kept by it. |
| `date` | needed | `2027-01-15`, or with a time in UTC: `2027-01-15T18:00Z`. Use the day you publish: a letter dated before a player's first start isn't new to them. |
| `title`, `text` | needed | English. At most 120 and 6000 characters. Plain text: `\n` is a new line, nothing else is formatted. |
| `kind` | | `generic` (default) or `patch_notes` (the monkey picture on the row). |
| `link` | | One button. `url`: `https://` only, at most 300 characters; the letter shows the address. `text`: the button's words, at most 40 characters, "Open" without. |
| `min_version`, `max_version` | | Only for these game versions, both included: `"1.0"`. |
| `expires` | | The last day it shows (or a time): `2027-03-01`. |
| `translations` | | By language: `de fr es es-419 it pt-BR no sv fi da nl ru tr ko ja zh-Hans zh-Hant pl th ar` (or the game's names, `German`). Each with `title`, `text`, `link`; what is missing shows in English. Latin America falls back to Spanish. |

**Correcting a letter:** change its text and keep the id; those who read it aren't told again. To tell
them, use a new id. **Taking one back:** remove it from the file; the game also forgets who read it.

Unknown fields are ignored and letters of unknown kinds are skipped, so later versions can add some.

## What the game does

- One request per game start, in the background, once the main menu shows; none during a match. It
  sends nothing about the player: address, `User-Agent: RustTD6`, and the last file's ETag.
- The last good file is kept in `mailbox.json` in the data folder and shown at once. When the file is missing,
  broken, over 256 KB, or the player is offline, those letters stay and the player sees no error (`game.log` has a line).
- As in BTD6: a letter is new until it is opened. The menu button's glow and pip stay while any letter is
  new. New letters stand first, then the newest. The button at the bottom right shows a bin on the letters already read; a
  deleted letter doesn't come back.
- What was read and deleted is in the player's profile (`local-profile.json`, `mail`), by id; Reset Progress keeps it.
- A new player, or one who updates from a version without letters: whatever is dated before their
  first start is there to read, but not new. The first download checks that moment against the
  server's clock, so a wrong clock neither hides news nor shows old letters as new. If the clock was
  impossible then (before December 2026 or in the future), the letters already there count as read.

## Trying a file

With `RRBTD6_AUTOTEST` set, `RRBTD6_MAIL_URL=http://127.0.0.1:8000/mail.json` reads the letters from a
local file server (`python -m http.server`). The unit tests do the same (`mailbox_tests.rs`).
