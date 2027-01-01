# Recordings

One catalogue says what exists and what counts: `recordings.tsv`, written by `tools/rec/catalogue.py`. When an
older note and the catalogue disagree, the catalogue is right. No recorded data goes into the repo.

## Places

| What | Where |
|---|---|
| Recordings (sets are `pending/<set>/`, links or files; `top` is the folder itself) | Mac `~/rrbtd6-regress/research/dumps/recordings` |
| Moved away (nothing is deleted) | Mac `~/rrbtd6-old-recordings` |
| Catalogue, one line per distinct content (tab-separated) | Mac `~/rrbtd6-regress/research/dumps/recordings.tsv` |
| Why some are not counted or were moved | Mac `research/dumps/recording_notes/` (`not_counted.txt`, `remove.txt`, `superseded.txt`) |
| Replay results (`compare.sh` on the Mac appends them) | Mac `~/rrbtd6-recording-results.tsv` |
| Backup, one gzipped file per content | PC `~/rrbtd6-recordings-backup/objects/<sha>` (older `.tar.gz` of 12-23 beside it) |

## Status (exactly one each)

- `valid`: seeded, surely BTD6 58.2 (by the native addresses in its draw lines). Only these count.
- `test-only`: replayed but never counted (no seed, another or unknown version, a capture, stray copy only).
- `old`: moved away or in a `_broken` / `_old` folder; the reason column says why.
- exam (`tools/mod/scenarios/exam` and its recordings): only counted, never opened or listed.

## Commands (on the PC or the Mac)

```
python tools/rec/catalogue.py check     # update, then what is wrong (exit 1)
python tools/rec/catalogue.py number    # the match number of ONE build (valid only); other builds apart
python tools/rec/catalogue.py backup    # PC: copy what the backup lacks, verified by sha256
python tools/rec/catalogue.py verify    # PC: re-read every backed-up content
python tools/rec/catalogue.py tidy      # what it would do; --go: one name per content, strays in, sets
python tools/rec/catalogue.py undo <tidy_undo_*.tsv>
```

`check` fails on: one name with two contents, broken links, files in no set, valid files never replayed, files
without a backup, files that exist only outside the two folders.

New recordings enter by themselves: `tools/mod/record.sh` ends with `tools/rec/sync_mac.sh`, which copies them to
the Mac (keeping any file of the same name) and runs `catalogue.py update`. A new BTD6 version: add
`pending/_canary<number>` recordings and change `GAME` and `CANARIES` in `catalogue.py`; older recordings then
become `test-only` by their version, not by their date or by differing.

`tidy --go` refuses while a replay runs. The newest valid content keeps a clashing name, the others become
`name__<581|582|unk>_<mmdd>.rec`; stray-only files are copied to `recordings/strays/<where from>/`; contents
never replayed or in no set get links in `pending/cat_<what they are>/`. Originals and undo list are kept.

**All valid recordings on one build** (Mac, resumable, about an hour; the report comes back as `full-replay-<hash>.md`):

```
python tools/rec/full_replay.py mgr_<hash> --against mgr_<earlier hash> --out <folder>
```

## Scripted input

- No number keys in a scenario: BTD6 gives Powers the key before abilities (CheckShortcutKeys 0x180dcad80), so one can put
  down a Power of the owner's (ctl_target_redeploy, 2026-12-30; the save wasn't written). `pc_game.sh` refuses such a scene.
  Press an ability by calling it. Redeploy stays proven from the code only.
- ctl_target_redeploy, _sacrifice and _overclock are never recorded again; farmer and techbot never.
