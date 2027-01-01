# BTD6 update day

What to do, in order, when BTD6 updates. Goal: a RustTD6 release on the new version within the week, with everything
that matched still matching. Steam keeps no old build, so steps 1 and 2 cannot be done late.

## What players see meanwhile

Nothing breaks: our rules are pinned (the hosted numbers pack, `tools/hosted_data.json`), setup relinks art a newer
build renamed or moved, and the launcher lets a newer BTD6 through with a note. So there is no rush to publish
anything half-matched. If a newer build does stop setup, fix that first (a warning and one item left out, never a stop).

## 0. Before an update is out

- Keep a way to read the old game: `python tools/version_diff.py --snapshot <version>` and
  `python -I tools/update/code_snapshot.py snapshot "<BTD6 folder>" <version>` after each release of ours. And the art:
  `python -I tools/update/asset_snapshot.py snapshot "<BTD6 folder>" research/snapshots/assets-<version>.json` (every
  asset's path, id and content). Steam keeps no old build: without it, moved and changed art can't be told apart later.
- Keep a copy of `GameAssembly.dll` and `global-metadata.dat` outside Steam (both are needed to decompile the old build).
- Refresh the small recording lists after big fixes (they should all match now):
  `python tools/rec/core_set.py --results <name, MATCH|DIFF per line>` (from the Mac's
  `~/failure_board/history.tsv`, newest per name: `tools/rec/lists/core.txt`, 250 scenarios that match, and
  `core_knowledge.txt` for the knowledge items those miss) and
  `python tools/update/canary.py` (`tools/update/canary.txt`, one per tower and hero).

## 1. Stop recording (the hour it lands)

- Tell the recorder session and every session: no more recordings. A run made after Steam updated is the new game and
  would be compared with the old rules.
- Check which recordings are already new: the header's time, against the game folder's `GameAssembly.dll` time. Move
  those into their own folder; do not delete them.
- Do not run setup into the shared `local_extracted`.

## 2. Keep the old data

- Copy the whole old `local_extracted` (manager only) to `~/rrbtd6-data-<old>`; the Mac's `~/rrbtd6-data/<step>` folders
  stay as they are.
- `python tools/version_diff.py --snapshot <old>` if step 0 was skipped; the old `GameAssembly.dll` if Steam has not
  updated yet (stop Steam first).

## 3. Export the new version

Into a new scratch folder, never over the old data:

    python -I tools/extract_all.py --game "<BTD6 folder>" --root <scratch>   # <scratch> holds a copy of tools/

- Read `<scratch>/local_extracted/.extract.log` for `WARNING`, `Traceback`, `FAIL`, `not found`.
- `python -I tools/asset_check.py <scratch>/local_extracted <old>`: names missing only in the new one are real gaps.
- `python -I tools/version_output_diff.py <old> <scratch>/local_extracted`: folders that shrank or lost entries.
- Known strict spots (`tools/assets/build_game_data.py` stops on data it does not know): `GiveCashOnPop: unhandled
  filter`, `several tag filters`, `assert len(owners) == 1` (MutateDamageOnAbilityModel), `assert gm["type"] ==
  "GameModel"`. A new Unity version changes the IL2CPP metadata (`tools/il2cpp/type_dump.py`).

## 4. Compare the data and the code

One command runs every comparison and writes one page (`research/dumps/update/update-<old>-<new>.md`): assets new,
changed, moved, gone and uncertain (bold: setup reads it by name), the recordings that makes outdated, game data, model
types, the code our rules cite, and what the extraction lost:

    python tools/update/update_day.py <old> <scratch>/local_extracted --game "<BTD6 folder>" --code <old> <new> \
      --assets research/snapshots/assets-<old>.json research/snapshots/assets-<new>.json

"Uncertain" is for a person: nothing is guessed there, or in an install (`relink_report.json`). A part that couldn't run
says NOT DONE. The tools by themselves:

- `python tools/version_diff.py research/snapshots/<old> <scratch>/local_extracted/game`: towers, heroes, bloons,
  Powers, bosses, items new or changed (which tiers, how many values).
- `python tools/update/model_types.py <old> <scratch>/local_extracted`: a new model type is a behaviour to decompile,
  a vanished one that we read is a rework.
- `python -I tools/update/code_snapshot.py snapshot "<BTD6 folder>" <new>` then `... diff <old> <new>`: the game methods
  our code cites that changed. Read GONE and CALLS first.
- `python tools/update/update_report.py <old> <scratch>/local_extracted --write`: recordings the update makes outdated,
  changed tiers nothing covers, UI sprites and prefabs lost.
- Native addresses move every build; `tools/il2cpp/decompile.py` rebuilds its method map by itself.

## 5. Record the small set again

- Rebuild the recorder for the new build (`sh tools/mod/build.sh`) and record one scenario; MelonLoader may need an
  update first.
- The owner is told before the game opens (it is muted). Into a new folder, so no old recording is overwritten:

      OUT="$PWD/research/dumps/recordings/pending/core_<new>" RECORD_BATCH=1 RECORD_SPEED=10 \
        sh tools/mod/record.sh $(cat tools/rec/lists/core.txt)

  on the PC only through `pc_game.sh`, at most about 25 per call. Then `canary.txt` for towers and heroes core missed,
  and `research/dumps/update/rerecord.txt` / `gaps.txt`. `core_knowledge.txt` when a knowledge item changed.

## 6. Replay and fix

- Replay the new core recordings with the current program (old rules): what matches is untouched; what differs, with
  step 4's lists, is the work.
- Switch the data to the new extraction, then fix one tower at a time (`.claude/skills/fix-mismatch`), each rule with
  decompile evidence.
- `python tools/rec/rec_diff.py --sort research/dumps/recordings/pending research/dumps/recordings` keeps an old
  recording the game plays the same and moves outdated ones to `pending_<old>/`. Record new ones first; never delete.
- New towers, heroes, maps: leave out or mark work in progress (`docs/DEVIATIONS.md`) until recorded and matching.

## 7. Release

- Set `BTD6_VERSION`; raise the steps of changed exporters (`sh tools/rec/next_step.sh`).
- One whole setup to its end, and once more after a cut (SETUP_CASES.md, "When a change to setup or an exporter is done").
- `docs/dev/RELEASE_CHECK.md`, then (owner / manager) `sh tools/publish_data.sh`, commit `tools/hosted_data.json`,
  bump `VERSION`, publish.
- Test an update from the previous release: `sh tools/test_update_from.sh`; after the release read the installed app's
  `setup.log` (the staged tree has no `research/dumps`).
