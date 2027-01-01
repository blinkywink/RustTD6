# Launcher

One program that installs RustTD6, keeps it up to date and starts the game. Players download it as
`RustTD6Setup.exe` on Windows, `RustTD6-macOS.dmg` on a Mac and `RustTD6-linux.tar.gz` on Linux. The same
program is also released as `rrbtd6-launcher`, which installed copies use to update themselves.

## Setup

When it runs from outside an install, it copies itself to the install folder, adds shortcuts and carries on
from there. The player can pick another folder.

| System | Default install folder |
|---|---|
| Windows | `%LOCALAPPDATA%\RustTD6` |
| macOS | `~/Library/Application Support/RustTD6` |
| Linux | `~/.local/share/RustTD6` |

It then finds BTD6 (Steam on any drive, or Epic) or asks the player for the folder, and extracts the game
data. BTD6 doesn't have to be running, and MelonLoader isn't needed. A Mac needs the Windows files of BTD6:
setup shows how to download them in Steam's console with `download_depot 960090 960091`, and deletes them
when it has read them.

A small window shows the progress, and everything is written to `setup.log` in the install folder. Finished
extraction steps are kept, so an interrupted setup continues where it stopped. If something fails, the
launcher retries, then repairs its tools and Python packages and retries again. If that doesn't help, the
window says what went wrong and what to do. [SETUP_CASES.md](../docs/dev/SETUP_CASES.md) lists each case.

## Updates

The launcher checks GitHub for a new release at every start. It downloads the whole release into
`update/payload`, checks it, and only then swaps the files, so a failed download leaves the installed version
as it was. If the swap itself is interrupted, the next start restores or finishes it. Settings, saves,
extracted data and Python are not part of the swap.

When a release needs new game data, the player can update right away or play the current version first. If
the update check fails, for example without internet, the installed version still starts.

A file lock keeps two launchers from updating or extracting at the same time.

## Network

The launcher contacts GitHub for RustTD6's own files and for the game's numbers, text and layouts
([`data_pack.py`](../tools/data_pack.py), no art or sounds), and python.org and PyPI for Python and its packages. If the
player chooses to send a crash report, it goes to the service in [`web/rooms`](../web/rooms/README.md). The
launcher never contacts Ninja Kiwi. The game itself uses Ninja Kiwi's public servers for community maps, mods
and challenges, and only when the player browses or plays them.

## Options

| Option | What it does |
|---|---|
| `--btd6 "<folder>"` | Uses this BTD6 folder instead of looking for one |
| `--offline` | Skips the update check |
| `--unattended` | No window, retries or questions, for tests |
| `--uninstall` | Removes RustTD6, and offers a backup first |

On Linux, "Uninstall RustTD6" is also in the app's menu. On a Mac, run
`open -a RustTD6 --args --uninstall`.

## Tests

```sh
cargo test --profile game -p rrbtd6-launcher
```

These use temporary folders and no network. On Windows, the release workflow also checks that an interrupted
Python setup recovers, which downloads Python and its packages but uses no game files:

```sh
python -I tools/tests/test_launcher_bootstrap.py path/to/rrbtd6-launcher.exe
```
