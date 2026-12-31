# Building RustTD6

Players don't need any of this. The [latest release](https://github.com/blinkywink/RustTD6/releases/latest)
installs and updates itself.

## Windows

You need [Rust](https://rustup.rs), Python 3, Git Bash and your own copy of BTD6. BTD6 doesn't need to be
running, and MelonLoader isn't needed. Run these in Git Bash from the root of the repository.

1. Install the Python packages that the extraction uses:

   ```sh
   python -m venv tools/.venv
   tools/.venv/Scripts/python.exe -m pip install -r tools/requirements.txt
   ```

2. Extract the game data from your install into `local_extracted/`. Run this again after a BTD6 update.

   ```sh
   BTD6_DIR="<BTD6 folder>" sh tools/build_local_assets.sh
   ```

3. Build the game, then run `BTD6.exe`:

   ```sh
   sh tools/build_exe.sh
   ```

Most of the code can be built and tested without BTD6 or its data. [CONTRIBUTING.md](../CONTRIBUTING.md)
explains how, and lists the tests to run before a pull request.

## macOS

You need the Xcode command line tools, [Rust](https://rustup.rs) and a `local_extracted` folder, from the
app's install folder (`~/Library/Application Support/RustTD6`) or a Windows install.

```sh
sh tools/build_macos.sh path/to/local_extracted
```

This builds `RustTD6.app` with a copy of the game data inside it, about 3 GB. Add `--link` to link to the
data folder instead. If the game crashes, it writes a report to `logs/crash-<number>.txt` beside the data
folder.

## Linux

You need [Rust](https://rustup.rs) and the X11, OpenGL and ALSA development packages, which are listed at
the top of [`tools/build_linux.sh`](../tools/build_linux.sh). Copy a `local_extracted` folder into the root
of the repository, from `~/.local/share/RustTD6` or a Windows install, then build and run:

```sh
sh tools/build_linux.sh
./RustTD6-linux
```

## iPhone and iPad

This build is made on Windows, and you have to sideload it. It needs an iPhoneOS SDK folder, and
[Zig](https://ziglang.org) 0.16 as the compiler and linker.

```sh
rustup target add aarch64-apple-ios
sh tools/build_ios.sh path/to/iPhoneOS.sdk
```

The result is an unsigned `RustTD6.ipa`, about 3 GB, which your sideloading tool signs and installs. Taps
work as mouse clicks. Mods and custom music go in the app's folder in the Files app.

The app builds on every system contain your extracted game data, so keep them to yourself.
