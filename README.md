<p align="center">
  <img src="website/public/logo.png" alt="RustTD6 logo" width="120">
</p>

<h1 align="center"><img src="website/public/wordmark.png" alt="RustTD6" width="360"></h1>

<p align="center">
  <strong>An open source rewrite of Bloons TD 6 in Rust.</strong>
</p>

<p align="center">
  <a href="https://rusttd6.com">Website</a> ·
  <a href="https://github.com/blinkywink/RustTD6/releases/latest">Download</a> ·
  <a href="https://rusttd6.com/docs/">Mod API</a> ·
  <a href="docs/README.md">Documentation</a> ·
  <a href="https://discord.gg/GBah4crmpC">Discord</a>
</p>

RustTD6 is a fan-made version of Bloons TD 6 that runs on its own engine, written from scratch in
Rust. It aims to play the same as the original, and adds private co-op rooms, a mod API and more
graphics settings. You need your own copy of BTD6, because setup reads the art, sounds and game data
from it.

The game is still in development and some things don't match BTD6 yet. The
[progress page](https://rusttd6.com/progress/) shows how close each tower, hero and map is.

> **This repository contains code only.** It includes no Ninja Kiwi art, audio, maps or game data.
> Everything the game needs is extracted on your own PC from your own legitimately owned copy of
> Bloons TD 6, and nothing extracted from the game is ever committed or redistributed.
> RustTD6 is an unofficial project, not affiliated with or endorsed by Ninja Kiwi.

## Features

- Every tower, upgrade and hero is unlocked from the start, and you don't need an account.
- Co-op for up to four players in private, encrypted rooms. The host can share their mods with everyone.
- Mods can add towers, bloons, game modes, 3D models and in-match UI. The
  [Mod API docs](https://rusttd6.com/docs/) show how to make one.
- Graphics settings for render scale, sharpening, anti-aliasing, VSync and the frame rate limit.

Everything that differs from BTD6 on purpose is listed in [docs/DEVIATIONS.md](docs/DEVIATIONS.md).

## Install

Download RustTD6 from the [latest release](https://github.com/blinkywink/RustTD6/releases/latest).
Setup finds your copy of BTD6 and reads the files it needs. The first time takes between 10 minutes and
an hour and needs 16 GB of free space, and about 4 GB stays in use afterwards.

- **Windows:** run `RustTD6Setup.exe`. If Windows shows a warning, choose More info, then Run anyway.
  BTD6 can be installed from Steam or Epic.
- **macOS (Apple Silicon):** open `RustTD6-macOS.dmg` and drag RustTD6 into Applications. The first
  time, right-click it and choose Open. RustTD6 reads the Windows files of BTD6, and setup shows how to
  get them through Steam if they aren't there.
- **Linux:** install BTD6 through Steam, unpack `RustTD6-linux.tar.gz` and run `RustTD6`.

RustTD6 updates itself when you start it. It never changes BTD6, your save or your Ninja Kiwi account.
If setup fails, the window says what went wrong, and you can get help on
[Discord](https://discord.gg/GBah4crmpC) or [open an issue](https://github.com/blinkywink/RustTD6/issues).

## Building

[docs/BUILDING.md](docs/BUILDING.md) explains how to build RustTD6 on Windows, macOS, Linux and iOS. The
game is in `renderer/`, co-op in `coop/`, the installer in `launcher/` and the extraction tools in
`tools/`. The [documentation](docs/README.md) covers the rest of the repository, and
[CONTRIBUTING.md](CONTRIBUTING.md) has the rules for pull requests.

## License

The code in this repository is available under the [MIT License](LICENSE). The license doesn't
cover Bloons TD 6 or anything extracted from it, which remain the property of Ninja Kiwi. Code in
`vendor/` and the fonts in `website/public/fonts/` keep their own licenses.
