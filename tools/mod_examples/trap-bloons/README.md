# Trap Bloons

Two new bloons join rounds 3 to 8. A Spike Bloon leaves road spikes where it pops, and a Bomb Bloon explodes.

What it shows:

- new bloons (`mod.bloon`) added to the game's rounds (`mod.insert`)
- projectile templates from a Power and from a tower's own attack (`mod.spawn_template`), spawned with
  `projectile::spawn`
- acting on one kind of bloon (`on_bloon_spawn`, `on_bloon_gone`, `event_text`), and tinting it (`visual::Look`)

Build (Rust with `rustup target add wasm32-unknown-unknown`, and Python 3), from the repository's folder:

    sh tools/mod_examples/build_all.sh trap-bloons

(Windows: `powershell -ExecutionPolicy Bypass -File tools\mod_examples\build_all.ps1 trap-bloons`.) Copy the new `out` folder into
the Mods folder, rename it `trap-bloons`, press Reload Mods and switch it on.
