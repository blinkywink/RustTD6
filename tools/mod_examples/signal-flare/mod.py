# Signal Flare: press G, click on the map, and the bloons near the flare are dazzled for a moment.
# Build: python -I tools/modsdk.py build tools/mod_examples/signal-flare/mod.py --out tools/mod_examples/signal-flare/out/mod.json
mod = Mod("signal-flare", "Signal Flare", api_version=2,
          description="Press G and click on the map: bloons near the flare are dazzled, slow and easier to hurt, for 4 seconds. A new flare every 20 seconds.")
# G is this mod's during a match, whatever hotkey it was.
mod.input(claim_keys=["G"])
# The game counts the seconds, draws the look and gives it to what comes out of a popped bloon.
mod.status("dazzled", on="bloon", duration=4.0, inherit=True, immune=["moab"],
           modify={"speed": 0.35, "damage_taken_add": 1},
           visual={"tint": "#fff2a8", "effect": "sparkle", "color": "#ffd84a", "bar": "time"})
# The script is written here instead of in a file of its own: `source=` takes the text.
mod.script("flare", source='''
// `this` is one map per match, the same on every player's machine. this.ready["0"] is the tick at
// which player 0 may ask for a flare again; each player has their own.
fn ready_at(player) {
    if this.ready == () { this.ready = #{}; }
    let tick = this.ready[player.to_string()];
    if tick == () { 0 } else { tick }
}

// G: ask the player who pressed it for a point on the map. (Escape puts the question away: the game does that.)
fn on_key(ctx) {
    let e = ctx.event;
    if e.key != "G" || e.action != "down" { return []; }
    let wait = this.ready_at(e.player) - ctx.tick;
    if wait > 0 {
        // (60 ticks a second, rounded up.)
        let left = (wait + 59) / 60;
        return [#{op: "popup", player: e.player, title: "Signal Flare", body: "The next flare is ready in " + left + " seconds."}];
    }
    [#{op: "pick_map", player: e.player, tag: "flare", prompt: "Click where the flare should land"}]
}

// The click: every bloon within 45 of it is dazzled, nearest first.
fn on_map_pick(ctx) {
    let e = ctx.event;
    if e.tag != "flare" { return []; }
    let near = query(#{kind: "bloon", circle: [e.x, e.y, 45.0], limit: 128});
    let hit = 0;
    for b in near {
        // (0 is done; an immune blimp answers 3.)
        if apply(b, "dazzled", 1) == 0 {
            if hit == 0 { float_text(b, "Flare!", "#ffd84a"); }
            hit += 1;
        }
    }
    // A flare that dazzled nothing isn't used up.
    if hit > 0 { this.ready[e.player.to_string()] = ctx.tick + 1200; }
    []
}
''', tick_interval=60)
