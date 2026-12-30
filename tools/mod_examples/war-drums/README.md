# War Drums

Every Monkey Village drums: towers near it get more range, attack faster, and do twice the damage and pierce.

What it shows:

- a tower status (`mod.status`, `statuses.json`) that changes range, attack speed, damage and pierce, with its look
- an aura: `on_tick` finds the Villages by name and the towers around each (`Query::towers().name(..)`, `.circle(..)`)
  and renews the status before it ends (`status::apply`)

Build (Rust with `rustup target add wasm32-unknown-unknown`, and Python 3), from the repository's folder:

    sh tools/mod_examples/build_all.sh war-drums

(Windows: `powershell -ExecutionPolicy Bypass -File tools\mod_examples\build_all.ps1 war-drums`.) Copy the new `out` folder into
the Mods folder, rename it `war-drums`, press Reload Mods and switch it on.

`stacking-poison` does the same for bloons.
