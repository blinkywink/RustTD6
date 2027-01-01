# Stacking Poison

Every tower hit poisons the bloon: up to 5 stacks, each dealing 1 damage every half second and all of them slowing it a
little. Its children keep the poison. Leads are immune.

What it shows:

- a bloon status the game counts down and ticks by itself (`mod.status`, `statuses.json`): stacks, damage per stack,
  `inherit`, `immune`, a speed change, and its look (tint, bar and an icon of the mod's own)
- applying it from a hit and crediting the tower (`on_hit`, `status::apply`, `events::tower`)

Build (Rust with `rustup target add wasm32-unknown-unknown`, and Python 3), from the repository's folder:

    sh tools/mod_examples/build_all.sh stacking-poison

(Windows: `powershell -ExecutionPolicy Bypass -File tools\mod_examples\build_all.ps1 stacking-poison`.) Copy the new `out` folder into
the Mods folder, rename it `stacking-poison`, press Reload Mods and switch it on.

`war-drums` does the same for towers.
