# Sourced from renderer/ by compare.sh and train.sh: settings for the recording checks' test build.
# RRBTD6_SLOW_BUILD=1 turns them off. Never source it for a playable or shipped build.
# (The other half of the speedup is `--bin btd6-game`: without it cargo also compiles the plain game.)
if [ -z "${RRBTD6_SLOW_BUILD:-}" ] && [ -z "${RRBTD6_TEST_EXE:-}" ]; then
  # rustc's front end on several threads (a nightly flag the stable compiler takes with RUSTC_BOOTSTRAP).
  export RUSTC_BOOTSTRAP=1 RUSTFLAGS="${RUSTFLAGS:-} -Zthreads=8"
  # No whole-program optimization (it reruns over every crate after each edit; the math is the same).
  export CARGO_PROFILE_RELEASE_LTO=off
  # Sixteen pieces compiled side by side (the workspace's one piece takes 10+ minutes), no debug info.
  export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG=0
  # Keep the compiler's work between builds (compare.sh rebuilds without it if rustc crashes on it).
  export CARGO_PROFILE_RELEASE_INCREMENTAL=true
fi
