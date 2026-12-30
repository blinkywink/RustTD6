# Leak Insurance

Every 20 bloons the towers pop bank a point, up to 10. A leak spends points before it costs lives, never costs more than
10 lives, and pays $25 for each leaked bloon. A line of text shows the points.

What it shows:

- changing what a leak costs (`before_leak`, `decide::lives`)
- telling pops from leaks (`on_bloon_gone`, `events::reason`), and tower pops from a mod's own damage (`events::cause`)
- text drawn by a presentation module from what the sim script publishes (`present::publish`, `frame::published_bytes`,
  `overlay_text`)

Build (Rust with `rustup target add wasm32-unknown-unknown`, and Python 3), from the repository's folder:

    sh tools/mod_examples/build_all.sh leak-insurance

(Windows: `powershell -ExecutionPolicy Bypass -File tools\mod_examples\build_all.ps1 leak-insurance`.) Copy the new `out` folder into
the Mods folder, rename it `leak-insurance`, press Reload Mods and switch it on.

`leak-insurance-rhai` is the same mod in Rhai. Enable one of the two, not both.
