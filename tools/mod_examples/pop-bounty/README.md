# Pop Bounty

Each player earns $1 for every 10 bloons their own towers pop in a round, paid when the round ends.

What it shows:

- how to write a script that keeps co-op players together: the comments in `src/lib.rs` give the rules
- whose tower popped a bloon (`on_bloon_gone`, `events::source_player`)
- paying one player (`cmd::cash(..).player(slot)`), and forgetting a player who left (`on_player_left`, `players::mask`)

Build (Rust with `rustup target add wasm32-unknown-unknown`, and Python 3), from the repository's folder:

    sh tools/mod_examples/build_all.sh pop-bounty

(Windows: `powershell -ExecutionPolicy Bypass -File tools\mod_examples\build_all.ps1 pop-bounty`.) Copy the new `out` folder into
the Mods folder, rename it `pop-bounty`, press Reload Mods and switch it on.
