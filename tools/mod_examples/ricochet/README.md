# Ricochet

A projectile that hits a bloon turns toward the nearest other bloon within reach and keeps its speed.

What it shows:

- entity calls from `on_tick`: finding projectiles and bloons (`Query::projectiles()`, `.circle(..)`, `.exclude(..)`),
  reading and writing their fields (`entity::get`, `entity::set`), with field numbers looked up once (`fields!`)
- remembering something about each projectile (`entity::data`, `entity::set_data`)

Build (Rust with `rustup target add wasm32-unknown-unknown`, and Python 3), from the repository's folder:

    sh tools/mod_examples/build_all.sh ricochet

(Windows: `powershell -ExecutionPolicy Bypass -File tools\mod_examples\build_all.ps1 ricochet`.) Copy the new `out` folder into
the Mods folder, rename it `ricochet`, press Reload Mods and switch it on.
