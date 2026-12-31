# Documentation

## Playing and modding

| Document | What it covers |
|---|---|
| [Main README](../README.md) | What RustTD6 is and how to install it |
| [Mod API docs](https://rusttd6.com/docs/) | How to make mods, with examples |
| [Mod format reference](../mods/README.md) | Every field and function a mod can use |
| [Differences from BTD6](DEVIATIONS.md) | Everything that differs from the original on purpose |

## How the code is organised

<p align="center">
  <img src="images/architecture.svg" alt="The installer sets things up, extraction reads your BTD6 install into local data, and the Rust game loads that data." width="820">
</p>

| Folder | What's in it |
|---|---|
| [`renderer/`](../renderer/README.md) | The game itself: simulation, graphics, menus and audio |
| [`coop/`](../coop/README.md) | Peer-to-peer co-op |
| [`launcher/`](../launcher/README.md) | The installer and launcher |
| [`tools/`](../tools/README.md) | Asset extraction ([how it works](../tools/EXTRACTION.md)), build scripts and the Python mod SDK |
| [`mods/`](../mods/README.md) | The mod format reference and example mods |
| [`website/`](../website/README.md) | The source of [rusttd6.com](https://rusttd6.com) |
| [`web/rooms/`](../web/rooms/README.md) | The server behind co-op room codes and crash reports |
| [`benchmarks/`](../benchmarks/README.md) | Performance runs and results |
| [`engine/`](../engine/README.md) | An early version of the simulation, used only by the benchmarks and compatibility tests |
| `snap/`, `fuzz/` | Saving a match's full state, and fuzz tests |
| [`tests/`](../tests/observations/README.md), [`specs/`](../specs/compatibility.md) | Compatibility tests and notes for `engine/` |
| [`research/`](../research/) | Notes on BTD6's file formats and behaviour |
| `vendor/` | Third-party code with local changes |

[BUILDING.md](BUILDING.md) explains how to build it, and [CONTRIBUTING.md](../CONTRIBUTING.md) what to do
before a pull request.

## Working notes

[`dev/`](dev/) has the running notes from development. They're long, change often and are written for
whoever works on the code next.

| Document | What it covers |
|---|---|
| [HANDOFF](dev/HANDOFF.md) | Current state and what to do next |
| [TOWERS](dev/TOWERS.md) | Tower accuracy checklist |
| [BOSSES](dev/BOSSES.md) | Boss fights |
| [CONTROLLER](dev/CONTROLLER.md) | Controller support |
| [NOT_BUILT](dev/NOT_BUILT.md) | What BTD6 has that RustTD6 doesn't yet |
| [TO_TEST](dev/TO_TEST.md) | Changes still to be checked in the game |
| [ISSUES](dev/ISSUES.txt) | Known issues |
| [PROGRESS](dev/PROGRESS.md), [history/](dev/history/) | Project history and solved problems |
| [UI_HANDOFF](dev/UI_HANDOFF.md) | UI notes |
| [research/](dev/research/) | Research by topic: towers, heroes, simulation, modes and mods |
