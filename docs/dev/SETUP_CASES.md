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
- A real setup and update on Linux (a container on the slow mini PC, low priority, install path with spaces and non-Latin
  letters): setup killed after 251 minutes, then started again: 174 minutes, 15.1 GB at the peak, 4.7 GB after, no `game/mk`.
  The update, killed after 35 minutes and started again: 211 minutes, 14.5 GB beside the install at the peak, 4.7 GB after,
  10 of 10 player files kept both times. The first match's picture was right after the setup and after the update.
- An update whose programs were frozen while the launcher ran on: given up after 3 minutes (now 10), the old version played.
  Its exporters outlived it and kept files open (`stop` in `main.rs` now ends the whole tree first; removing retries 20 s).
- Uninstall from start to end: Windows (the folder, the Apps entry and the uninstaller's own copy are gone, the backup is there;
  also from a shared folder, where the other files stay) and Linux.
- `test_launcher_bootstrap.py` (the real Python download and packages): Linux.
- `profile_backup` tests of the game: macOS.
- Every Windows screen but the folder choosers, read once as a picture (36, taken on a
  hidden desktop from made-up installs). Only the update question's "10 minutes to an hour" was not looked at again.

## Not tested

- A real extraction with these changes on macOS.
- A real sleep during setup (above all one that cuts off a download), a real antivirus block, a real full disk on Windows or macOS.
- macOS: the update and the uninstall. The game there runs from `/Applications/RustTD6.app`.
- "Uninstall RustTD6" on a real Linux desktop.

## When a change to setup or an exporter is done

Only after one whole setup has run to its end with it, on real BTD6 files, and once more after being cut in the middle.
Tests of the changed parts are not enough: 4bcd4b3fe passed them all, and stopped every setup at 56 % (2026-12-29,
found by a whole run on the Mac before anything was published).
Before every hand-in: `sh tools/check.sh --setup --only setup` (`tools/setup_try.py`, 20 to 30 minutes): a small setup to its
end (every step really starts, with a few of each long list), then an update of it from `pubsync`, whose files must be the
same as the fresh ones. Harmless leftovers are listed with their reason in `tools/setup_leftovers.txt`. It doesn't show
output that is wrong in both, nor a step number that should have been raised. It uses a developer's folder (`.git`), where only
the changed steps run again. A player's update never does that: data from other tools or another BTD6 is deleted and exported
again from nothing (`start_clean`), so files that updates kept or lost are a matter of developer folders only.

## Workers left behind

Stopping setup in the launcher ends its whole process group (Windows: the tree). But when setup itself was killed or crashed,
the workers of Python's process pools stayed for ever, on Windows, macOS and Linux: each holds the other end of the pipe it
waits on. `tools/assets/worker_pool.py` ends them with the program that started them; `test_worker_pool.py` really kills one.
Use it instead of `ProcessPoolExecutor` in every exporter.

## Faster extraction, same output (2026-12-29)

Each part compared old against new on a Windows PC in use, every output file byte for byte (`claude/setup-speed`).
No whole setup has been timed with them yet: that needs a free machine.

| Part | Before | After | Compared |
| --- | --- | --- | --- |
| Effects, 91 jobs on 3 workers | 549 s, largest process 6.9 GB | 292 s, 1.3 GB | 13,114 files |
| Capes and hair (`export_inner_clips.py`), 4 workers | 303 s | 101 s | 10,043 files |
| Packing (`pack_storage.py`), 12 threads (8: 158 s, 4: 286 s) | 297 s, 1.4 GB | 115 s, 2.0 GB | 56,766 files |
| 300 tower models, one process | 164 s | 90 s | 2,428 files |
| Linking identical files | 23 s | 15 s | contents and link groups |

- What made it slow: Python's garbage collection while a game file loads (now off for the load, in
  `unitypy_lowmem.py`, so for every exporter), and shared game files opened again for each bundle (effects).
- Workers follow the real core count (`model_batch.cores`): PCs without hyperthreading got half too few.
- Kept on purpose: the forced disk write (`os.fsync`) of each file the last steps replace. Without it a power
  cut can lose a file whose step already counts as done.

## Healthy-install list and repair (plan, 2026-12-30)

- A new data pack is laid over the install; when its display plans name other models than the old pack's, everything is
  exported again (data_pack.plans_changed: exporters keep a model that exists, so its data alone would show old models).
  A pack whose download failed during setup and came at a later start is laid then; if it names other models, the next
  setup or repair exports everything again (`late` in hosted_data_applied.json).
- This machine's record (`.extract_files.json`, written by setup): every file under the generated folders, the step that
  made it and its size. A file missing, or of another size (emptied, cut short), reruns that step, then the steps over
  everything; still wrong after one more run, setup names the file and stops. No loop.
- Release list (`tools/install_list.json.gz`, names and steps only, from a fresh setup, for one BTD6 build): catches what a
  piecemeal update never made, and says what is extra. Without a matching build it is ignored.
- The contents (`tools/content_list.json.gz`, tools/content_check.py): a short fingerprint per file of the release's clean
  setup, of what it holds and not of its bytes (pictures by pixels, text without line endings, calculated numbers rounded),
  as other computers pack the same files otherwise. Compared at the end of a setup or update that made files, and whenever
  Repair RustTD6 is started by hand; never at an ordinary start. What differs is made again: by its steps, then with its
  folder, then in a clean setup (once per file; after a clean setup only by its steps, and not at all when over 200
  differ). What still differs is noted (`.extract_accepted`) and told in one line. Only for the BTD6 build of the list.
  Made again for each release: a clean setup, then `python tools/content_check.py write <local_extracted> tools/content_list.json.gz`.
- An ordinary start waits for no check: the game opens at once, and about 10 s after its menu shows a process of its own at
  the lowest priority reads names, sizes and changed contents (main.rs check_behind). It repairs and removes nothing under
  the running game; it leaves a note (`.check_files`) and the next start looks and repairs.
- A start looks before the game opens only with a reason (check_first): that note, a crash, a start that never reached the
  menu (`logs/starting`, which the game removes), an update or setup cut short, or one of the few files without which the
  game shows nothing (NEEDED). Then: a missing or damaged file runs setup; two failures for the same file are said once,
  then left; extra files go without setup, only with a list for the same build (`.extract_list_key`, written when every
  step finished), never over 2%, never through a link; what the game writes while playing is in PLAY_MADE. No list =
  nothing removed. Setup removes extras by the same rules.
- While files are prepared again (at a start or by Repair RustTD6) the window says so: "Repairing RustTD6", why, and that saves,
  settings and mods are safe, over the usual progress (ui::repairing). No file names there; they are in setup.log.
- "Repair RustTD6" beside the launcher (Windows: a copy of it; else a script, `--repair`): the full check (also files
  the list has and the disk lacks), repairs, says what it did, does not start the game. No button in the game.
- An install older than the record: an empty file the release list doesn't mark as empty is damaged; one cut short before
  the first record can't be told.
- Contents: setup ends by noting each file's CRC-32, size and time (`.extract_sums`, this machine's own, so platforms
  and BTD6 copies needn't be byte-equal). A start reads only files with another time: right = the new time is noted,
  wrong = named in `.extract_damaged` and made again by setup. Over 200 MB to read (a copied or restored install: every
  time is new) is always left to the check behind the game.
  Equal files are one file with many names, but Windows shows a change only on the name it was made under: every
  file that had the same contents as a damaged one is read too.
- "Repair RustTD6" reads every file. Limit: damage that changes neither size nor time (a failing disk) is found only
  there; damage done before setup finished is in the checksums and isn't found at all.

## The setup window's pictures (2026-12-29, portraits since 2027-01-01)

`launcher/src/pictures.rs` shows three pictures of what is being prepared with their names, one changing about every 1.5 s, by the
stage's line in the window (`what`). It reads only pictures setup has already written, from the folder it writes to; each is read
whole and closed at once, and a missing or damaged one is skipped. Names come from the player's language files (English until those
are there). It uses at most about 2 % of one core.

| Step about | Pictures |
| --- | --- |
| towers | ui/portraits/<tower>, every tier and Paragon, named after the upgrade; until they are there sprites/MonkeyIcons |
| heroes | ui/portraits/<hero>, every level that has one, and towers; until they are there sprites/MonkeyIcons |
| bloons and bosses | sprites/Bloons, sprites/UiBloonIcons; ui/boss_ui, before that the same portraits in sprites/_unpacked |
| maps | sprites/MapImages (the map selection's) |
| upgrades, sounds, menus | upgrade icons, waves, sheets of menu parts |
| effects | an effect's largest texture, without blurs and single colours (`clear`) |
| anything else | towers, maps, heroes, bosses and bloons in turn |

A subject comes again only after all others had their turn. A step with fewer than three of its own gets others beside them.
Model textures aren't used: they look jumbled, and a finished install keeps most of them packed.

Nothing is shown without its name, so the first picture comes with the sprites step; before it the window shows a tip. That step,
the languages, the map list and the upgrade art (portraits) therefore run right after the catalogs, before the maps
(extract_all.py's STEPS). They read nothing the map steps write, and no step writes the same files as the map steps.
Measured on the PC (other jobs beside it), a fresh setup: first names and map pictures 78-80 s after the start, tower and hero icons 80 s,
bloons 84-93 s, bosses 142 s, portraits about 180 s (before: the sprites step began 46 s later, after the maps, and portraits after the towers' models).
The sprites, portraits, upgrade icons, texts and maps are the same as a clean install's.

With a repair's reason the window is 76 pixels taller. Where that doesn't fit (a 1366x768 screen at 150 %), the last two lines go.

- `RRBTD6_NO_PICTURES=1`: without them, for measuring.
- Debug builds: `RRBTD6_TEST_WINDOW=<local_extracted>` opens only the window; with `RRBTD6_WINDOW_SHOTS=<folder>` macOS and
  Linux write what they draw. On Windows the launcher's test `the_window_shows_three_pictures_with_their_names` draws it in
  memory (`RRBTD6_WINDOW_ART`, `RRBTD6_WINDOW_SHOTS`).
