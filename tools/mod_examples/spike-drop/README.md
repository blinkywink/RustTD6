# Spike Drop

Press B with the mouse over the map to drop a pile of road spikes there, at most once a second per player.

What it shows:

- keyboard and mouse events (`on_key`, `on_mouse`), a claimed key and mouse moves (`mod.input`)
- putting a projectile on the map from a template (`mod.spawn_template`, `projectile::spawn`)

Build (Rust with `rustup target add wasm32-unknown-unknown`, and Python 3), from the repository's folder:

    sh tools/mod_examples/build_all.sh spike-drop

(Windows: `powershell -ExecutionPolicy Bypass -File tools\mod_examples\build_all.ps1 spike-drop`.) Copy the new `out` folder into
the Mods folder, rename it `spike-drop`, press Reload Mods and switch it on.

`drop.rhai` is the same script in Rhai: use `mod.script("drop", file="drop.rhai", tick_interval=60)` in `mod.py`.
