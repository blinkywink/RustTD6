# First Person

The match from a monkey's eye, as a block-building game, alone or in co-op. The mouse looks, W A S D walk, Left Ctrl
sprints, Space jumps, 1-8 or the wheel pick a block, right click places it and left click mines it. A block on the track
is a road spike worth its price. E frees the mouse for the shop, F shows the normal camera.

What it shows:

- a presentation module beside the sim module (`present/`, `on_frame`), sending the player's walk with `frame::send` and
  moving the eye with `frame::eye`; the sim applies it in `on_message` and answers with `publish` and `to_present`
- one crate (`shared/`) for the movement and message formats both modules must agree on
- props from the mod's own models (`cmd::prop`, `mod.model`; `blocks/make.py` and `player/make.py` make them)
- invisible road spikes from a projectile template (`mod.spawn_template`), a `models` shader hook with a uniform, screen
  text (`overlay_text`), claimed keys and mouse buttons (`mod.input`) and the pointer lock

Build (Rust with `rustup target add wasm32-unknown-unknown`, and Python 3), from the repository's folder:

    sh tools/mod_examples/build_all.sh first-person

(Windows: `powershell -ExecutionPolicy Bypass -File tools\mod_examples\build_all.ps1 first-person`.) Copy the new `out` folder into
the Mods folder, rename it `first-person`, press Reload Mods and switch it on.

`first-person-rhai` is the same mod with its presentation module in Rhai. Enable one of the two, not both.
