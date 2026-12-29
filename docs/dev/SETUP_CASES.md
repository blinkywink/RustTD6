# Installing and updating: what a player meets

State of 2026-12-28 (branch `claude/setup-10`). Code: `launcher/src/`, `tools/extract_all.py`. Tests: `cargo test -p
rrbtd6-launcher`, `tools/tests/test_setup_*.py`, and `tools/tests/test_launcher_update.py <debug-built launcher>` (the real
launcher updating an old install from a made-up release; no game files, no network). **Fixed** = changed on 2026-12-28.

| Case | What happens | State |
|---|---|---|
| Download, first start | asks where to install, copies itself, carries on | cancelling the folder chooser used to end setup: **fixed**, it asks again |
| Folder without write rights, too long, in Program Files | says why, offers another folder | on macOS / Linux it ended without a word: **fixed** |
| Linux without zenity / kdialog | says what to install; `--btd6 "<folder>"` names BTD6 without a chooser | the button did nothing: **fixed** |
| Spaces, other alphabets in the folder or user name | works | Windows made no shortcut at all when a letter was outside the PC's code page: **fixed** (IShellLinkW) |
| Linux desktop not called "Desktop" | shortcut goes to `XDG_DESKTOP_DIR` | **fixed**; a second "Desktop" folder was made |
| BTD6 in another Steam library or drive, Epic, Flatpak / Snap Steam | found | unit tests |
| BTD6 not installed / not found | says how to get it, "Find BTD6 myself" | an update has that button too now: **fixed** |
| BTD6 too old | says which copy and version, "Find BTD6 myself" for a newer copy; a Mac gets the download steps | **fixed** (no way to pick another copy; Mac text spoke of updating in Steam). An update says it before downloading |
| BTD6 newer | one note, goes on | asked again on every retry: **fixed** |
| BTD6 running | read-only access: fine | by reading |
| BTD6 downloading, or updated while it is read | "BTD6 isn't fully downloaded"; starts over from the new files | a change halfway mixed two versions silently: **fixed** |
| No space | says how much is needed and free | a setup stopped halfway asked for the full 16 GB again although its files were there: **fixed**. An update checks before downloading |
| No network, blocked network, Wi-Fi sign-in page | "Couldn't download RustTD6", Try again; an installed version starts | |
| RustTD6's numbers pack doesn't download | setup finishes with the BTD6 copy's own numbers | was never tried again, so that player had other rules than everyone else: **fixed**, tried at each start while online |
| Stopped halfway (closed, crash, power cut) | finished stages are kept; an update restores the old version | closing during an *update* promised its work was kept, it isn't: text **fixed**. A cut while an update's leftovers were deleted could have put parts of the old version back: **fixed** |
| Computer asleep | carries on | Windows counted the sleep as "stuck" and stopped setup: **fixed**. Windows and Macs are kept awake while BTD6 is read |
| Antivirus holds a file | moves are tried for 20 s | one scanned file at the final swap threw a whole update away: **fixed** |
| Antivirus blocks or removes the game | says so, Try again | nothing appeared at all: **fixed** |
| Antivirus damaged the Python runtime | the second automatic retry fetches it whole | only its stamp was removed: **fixed** |
| Player's own Python packages or settings | not used | pip could count a package in `~/.local` as installed, then setup never found it: **fixed** |
| An exporter fails | the screen follows the exporter's own error | the reason was always "CalledProcessError", so out of memory, a full disk and a locked file all read "Setup couldn't finish": **fixed**, also for the 0.876 launcher (the tools say it on the last line) |
| Raw error text | never on a screen; `setup.log` has it | **fixed** |
| Second start | asks GitHub for a newer version, starts | tested |
| Update from an older version | settings, profile, saved games, presets, favourites, XP, mods and music stay | tested with today's launcher (Windows, Linux) and 0.876's (Linux) |
| Update while the game is open | asks to close it, before downloading and again before the swap | failed at the end, after the whole extraction: **fixed** (from the next version on: 0.876's launcher can't be changed) |
| Failed update | the old version stays playable, its space is given back, says why | tested |
| Uninstall | Windows: Settings > Apps. Linux: right-click the app > Uninstall RustTD6. Mac: `open -a RustTD6 --args --uninstall` | macOS / Linux had none: **fixed**. The backup left out saved games and presets without saying so: **fixed**, and Profile > Restore brings them back |
| Uninstall from a folder shared with other things (not named RustTD6) | only RustTD6's own files are deleted, and the question names what stays; only RustTD6's programs are closed | everything in it was deleted: **fixed** |

## The first update: 0.876's launcher

Every player's next update is run by the launcher they have, and it can't be changed any more. It does run the *new*
release's setup, so `tools/old_launcher.py` makes up for part of it (only for an update by a launcher that doesn't set
`RRBTD6_LAUNCHER_ASKS`).

| What can go wrong | 0.876 alone | Now |
|---|---|---|
| The game is open when the update is swapped in | Windows refuses to move the data in use, the whole update is thrown away, the old version starts without a word | setup waits at its end; the window says "Close the game to finish the update". A match saved meanwhile is kept |
| A virus scanner holds one of the new files | the same | setup waits (up to 2 minutes) until the folder can be moved |
| Not enough space | asks for 7 GB, needs more; stops halfway, its data stays on the disk until the next start | setup checks the real need first; a failed update's data is deleted at once |
| The computer falls asleep | counted as stuck after 3 minutes, the update is thrown away | it is kept awake. **Open:** closing a laptop's lid still does it |
| Any failure while BTD6 is read | the old version starts without a word | a message says why, and that the installed version still works (Windows) |
| Saved games, XP, presets, favourites | not carried over (only settings, profile, name, `online`) | carried over by setup |
| BTD6 older than the release needs | the old version starts without a word; only `setup.log` says why | **open**: checked before the new setup runs. Harmless while the release needs 58.2, as 0.876 does |
| No connection, a blocked or damaged download | the old version starts without a word, asks again next time | **open**, harmless |

## Tested where (2026-12-28)

- Launcher unit tests: Windows, macOS, Linux.
- `test_launcher_update.py` (made-up data): Windows and Linux. The update by 0.876's launcher (built from the tag, only its
  release address changed): Linux; on Windows with a small made-up install, with the game open (without our wait the update is
  lost with "Access is denied", with it the update installs and a match saved meanwhile is kept) and with a failing setup.
- `test_old_launcher.py`: Windows and Linux.
- 0.876's own launcher updating a real install to this version (Windows, 2026-12-28, folder with a space and Cyrillic letters):
  48 minutes beside other work, all 10 player files kept, the first match plays. The install went from 15.5 GB to 37.4 GB at
  the peak, because the 0.876 data pack had put 164 developer files (`game/mk`, 11.3 GB) into every install. Packs no longer
  hold them and setup removes them (`REPLAY_DATA` in `tools/data_pack.py`): an install is then about 4 GB.
- A fresh setup with the final launcher and the real BTD6 (Windows, folder with accents and Japanese letters): 59 minutes
  beside other work, 14.8 GB at the peak (it asks for 16), 4.3 GB after, the first match plays, no `game/mk`.
- The next update of that install, one export step newer: 59 minutes, 14.4 GB beside the install at the peak, 10 of 10 player
  files kept, the first match plays. In the middle the launcher and all its programs were frozen together for 11 minutes, as
  sleep does, and went on. It began with 6 GB left by an update that had been stopped, which it removed.
- An update whose programs were frozen while the launcher ran on: given up after 3 minutes (now 10), the old version played.
  Its exporters outlived it and kept files open (`stop` in `main.rs` now ends the whole tree first; removing retries 20 s).
- Uninstall from start to end: Windows (the folder, the Apps entry and the uninstaller's own copy are gone, the backup is there;
  also from a shared folder, where the other files stay) and Linux.
- `test_launcher_bootstrap.py` (the real Python download and packages): Linux.
- `profile_backup` tests of the game: macOS.
- Every Windows screen but the folder choosers, read once as a picture (36, taken on a
  hidden desktop from made-up installs). Only the update question's "10 minutes to an hour" was not looked at again.

## Not tested

- A real extraction with these changes on macOS and Linux.
- A real sleep during setup (above all one that cuts off a download), a real antivirus block, a real full disk on Windows or macOS.
- macOS: the update and the uninstall. The game there runs from `/Applications/RustTD6.app`.
- "Uninstall RustTD6" on a real Linux desktop.
