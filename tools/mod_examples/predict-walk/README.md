# Predict Walk

W A S D walk a first-person eye around the map, and the mouse looks. In co-op your own walk shows at once, without
waiting for the other players' machines.

What it shows:

- client-side prediction: the presentation module (`present/`) moves the eye every frame and sends the walk with
  `frame::send`; the sim module (`sim/`) applies exactly that in `on_message`, so the eye never jumps back
- treating messages as untrusted: bad, old or too many ones change nothing
- one crate (`shared/`) for the movement and the message format

Build (Rust with `rustup target add wasm32-unknown-unknown`, and Python 3), from the repository's folder:

    sh tools/mod_examples/build_all.sh predict-walk

(Windows: `powershell -ExecutionPolicy Bypass -File tools\mod_examples\build_all.ps1 predict-walk`.) Copy the new `out` folder into
the Mods folder, rename it `predict-walk`, press Reload Mods and switch it on.

`first-person` is a whole game mode built this way. `predict-walk-rhai` is this mod in Rhai; enable one of the two.
