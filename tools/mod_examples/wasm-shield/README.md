# Wasm Shield

The first five hits of a match do nothing, and every round pays $100.

What it shows:

- the smallest Rust mod: one crate, two hooks (`before_damage`, `on_round_end`)
- cancelling a hit (`decide::cancel`), then turning the hook off so later hits cost nothing (`decide::unsubscribe`)
- sending a command (`cmd::cash`)

Build (Rust with `rustup target add wasm32-unknown-unknown`, and Python 3), from the repository's folder:

    sh tools/mod_examples/build_all.sh wasm-shield

(Windows: `powershell -ExecutionPolicy Bypass -File tools\mod_examples\build_all.ps1 wasm-shield`.) Copy the new `out` folder into
the Mods folder, rename it `wasm-shield`, press Reload Mods and switch it on.

Start here if you are new to Rust mods, or from the template in `tools/modsdk-rs/template`.
