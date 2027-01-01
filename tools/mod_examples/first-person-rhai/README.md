# First Person (Rhai presentation)

`tools/mod_examples/first-person` with its presentation module written in Rhai (`present.rhai`) instead of Rust. It plays
the same.

What it shows:

- a Rhai presentation module (`on_frame(dt)`, at most 5,000 operations a frame) beside a Wasm sim module
- the same Rust sim source built for a second mod: the `twin` feature in `Cargo.toml` only changes the mod ID in the
  props' names

Build (Rust with `rustup target add wasm32-unknown-unknown`, and Python 3), from the repository's folder:

    sh tools/mod_examples/build_all.sh first-person-rhai

(Windows: `powershell -ExecutionPolicy Bypass -File tools\mod_examples\build_all.ps1 first-person-rhai`.) Copy the new `out` folder into
the Mods folder, rename it `first-person-rhai`, press Reload Mods and switch it on.

Compare the two to see what a presentation module costs in each language. Enable one of the two, not both (the same keys
and cameras).
