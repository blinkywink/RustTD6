# Round Panel

A small panel on the left of the screen counts the bloons popped this round, in the whole game and on the map. A button
hides or shows it, for each player on their own.

What it shows:

- building a widget (`cmd::ui`): nodes, text, an image, a button bound to an exported function through `actions`
- one copy per player (`player`), sent again only when what it shows changed
- taking a panel away when its player leaves (`on_player_left`, `cmd::remove_ui`)

Build (Rust with `rustup target add wasm32-unknown-unknown`, and Python 3), from the repository's folder:

    sh tools/mod_examples/build_all.sh round-panel

(Windows: `powershell -ExecutionPolicy Bypass -File tools\mod_examples\build_all.ps1 round-panel`.) Copy the new `out` folder into
the Mods folder, rename it `round-panel`, press Reload Mods and switch it on.
