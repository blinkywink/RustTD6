# Contributing

## Two rules

1. **Never commit anything from the game.** That means art, audio, maps, game data, dumps and
   recordings. `local_extracted/` and `research/dumps/` are git-ignored for this reason. Check
   `git status` before you commit.
2. **Match the real game.** A behaviour should come from the original game's logic or a recording of
   it, not a guess. Anything that differs on purpose goes in [docs/DEVIATIONS.md](docs/DEVIATIONS.md).
   Mark code that isn't exact yet with a `STAND-IN` comment.

## Setting up

[docs/BUILDING.md](docs/BUILDING.md) has the build steps. Extraction needs your own copy of BTD6.

Most changes (launcher, co-op, mods, menus, saves, settings, the website) can be built and tested
without BTD6 or its extracted data. You need [Rust](https://rustup.rs) and, per system:

- **Linux:** the X11, OpenGL and ALSA development packages, e.g. on Debian or Ubuntu
  `sudo apt install build-essential pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`
  (Fedora and Arch: see the top of `tools/build_linux.sh`).
- **macOS:** the Xcode command line tools (`xcode-select --install`).
- **Windows:** Git Bash, which comes with Git for Windows. PowerShell and cmd can't run the `sh`
  commands below.

Without `local_extracted/`, `sh tools/check.sh --rust` skips the game tests that need the game's
data, and so do the pull request checks. A new test that needs the data should skip itself when the
file is missing. If it can't, add it to `.github/game-data-tests.txt`.

## Before opening a pull request

Run what your change touches:

```sh
cargo check --workspace
cargo test -p rrbtd6-launcher -p rrbtd6-coop
sh tools/check.sh --rust
```

`check.sh` runs every Python test in `tools/tests/` and `cargo test` for the game.

- A change to a setup step needs its version bumped in `STEP_VERSIONS` (`tools/extract_all.py`), so
  existing installs pick it up.
- A new export has to run from `tools/extract_all.py`, or a fresh install won't get it.
- A change to the mod API needs [mods/README.md](mods/README.md) and the website docs updated
  (`python website/build_docs.py`).
- If it can only be checked in-game, add it to [docs/dev/TO_TEST.md](docs/dev/TO_TEST.md).

## Style

Match the code around you. Use comments for what the code can't show, such as which method of the
original game a behaviour comes from. Keep each commit to one change, and say in its message what
changed for the player or developer.

## Reporting bugs

Use the [bug report form](https://github.com/blinkywink/RustTD6/issues/new?template=bug_report.yml). Include
the steps to reproduce it, the RustTD6 and BTD6 versions, your system and any enabled mods. For a setup
problem, add the relevant part of `setup.log` from the install folder. For a crash, add the newest
`logs/crash-<number>.txt`, which the launcher also offers on the next start. Remove private details first,
and don't attach game files.
