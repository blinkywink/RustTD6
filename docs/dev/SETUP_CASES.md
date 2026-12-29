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

## Tested where (2026-12-28)

- Launcher unit tests: Windows, macOS, Linux.
- `test_launcher_update.py` (made-up data): Windows and Linux. The update by 0.876's launcher (built from the tag, only its
  release address changed) and the uninstall: Linux only.
- `test_launcher_bootstrap.py` (the real Python download and packages): Linux.
- `profile_backup` tests of the game: macOS.

## Not tested

- A real extraction with these changes, on any system.
- The windows by eye (their text and buttons are only checked by unit tests and by reading).
- A real sleep during setup, a real antivirus block, a real full disk on Windows or macOS.
- The update test on macOS. The game there runs from `/Applications/RustTD6.app`.
- The Windows uninstall from start to end with these changes, the macOS uninstall, and "Uninstall RustTD6" on a real Linux desktop.
