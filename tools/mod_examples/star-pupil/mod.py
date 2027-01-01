# Build: cargo build --release --target wasm32-unknown-unknown (here), then
# python -I tools/modsdk.py build tools/mod_examples/star-pupil/mod.py --out tools/mod_examples/star-pupil/out/mod.json
mod = Mod("star-pupil", "Star Pupil", api_version=2,
          description="At the end of a round the tower that popped the most in it gets its cheapest next upgrade for free. A hero gets xp instead.")
mod.wasm_script("pupil", file="target/wasm32-unknown-unknown/release/star_pupil.wasm", tick_interval=3600)
