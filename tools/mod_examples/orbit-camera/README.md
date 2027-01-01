# Orbit Camera

Press C for a camera that circles the map, again for a mouse look from the map's edge, and again for the normal view.

What it shows:

- the mod camera (`Camera::new(..).yaw(..).pitch(..).send()`, `camera::reset`), sent each step for a smooth move
- look mode, where the game turns the view with the mouse (`.look(..)`), and `camera::pointer_lock`
- a claimed key (`mod.input(claim_keys=["C"])`, `on_key`), and a view of their own for each co-op player

Build (Rust with `rustup target add wasm32-unknown-unknown`, and Python 3), from the repository's folder:

    sh tools/mod_examples/build_all.sh orbit-camera

(Windows: `powershell -ExecutionPolicy Bypass -File tools\mod_examples\build_all.ps1 orbit-camera`.) Copy the new `out` folder into
the Mods folder, rename it `orbit-camera`, press Reload Mods and switch it on.

`orbit.rhai` is the same script in Rhai: use `mod.script("orbit", file="orbit.rhai", tick_interval=1)` in `mod.py`.
