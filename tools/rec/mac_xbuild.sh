#!/bin/bash
# Builds the Mac's replay program (the game's test program, as train.sh's builds on the Mac) for a commit ON THIS PC with zig.
#   sh C:/Users/Admin/pc_slot.sh bash tools/rec/mac_xbuild.sh <commit> <out file>
# Everything lives in rrbtd6-mac-xbuild: sdk (the Mac's own Command Line Tools SDK), rustc_wrap.exe (keeps the Mac's
# folder in env!("CARGO_MANIFEST_DIR")), src, target. zig is the mini PC build's. zig signs the program ad hoc.
set -e -o pipefail
X=${MACX_DIR:-C:/Users/Admin/Desktop/rrbtd6-mac-xbuild}; Z=${MACX_ZIG:-C:/Users/Admin/Desktop/rrbtd6-minipc-xbuild/zig/ziglang}
T=$(cd "$(dirname "$0")" && pwd); R=$(git -C "${MACX_REPO:-$T}" rev-parse --show-toplevel); h=$(git -C "$R" rev-parse "$1^{commit}"); OUT=$2; t0=$(date +%s)
mkdir -p "$X/src" "$X/bin"
# Files as committed (no Windows line ends: include_str! would compile them in), only changed ones written.
git -C "$R" -c core.autocrlf=false -c core.eol=lf archive "$h" | (cd "$X/src" && python "$(cygpath -m "$T/sync_unpack.py")" -)
# The Mac's folder has the game data beside it, which build.rs asks for (which tests are switched on): empty stand-ins.
mkdir -p "$X/src/local_extracted/game" "$X/src/local_extracted/ui" "$X/src/local_extracted/models/air"
for f in game/game.json ui/mapset.json; do [ -e "$X/src/local_extracted/$f" ] || : > "$X/src/local_extracted/$f"; done
cd "$X/src/renderer"
export CARGO_ZIGBUILD_ZIG_PATH="$Z/zig.exe" SDKROOT="$X/sdk" CARGO_TARGET_DIR="$X/target" MACOSX_DEPLOYMENT_TARGET=11.0
export RUSTC_WORKSPACE_WRAPPER="$X/rustc_wrap.exe" MACX_SRC="$X/src" MACX_ROOT=/Users/evan/rrbtd6-train MSYS2_ENV_CONV_EXCL=MACX_ROOT   # (or Git Bash makes it C:/Program Files/Git/Users/...)
export RUST_MIN_STACK=268435456
. ../tools/rec/fast_test_build.sh
# (test --no-run, not --tests: that compiles the plain game as well.)
cargo-zigbuild test --no-run --target aarch64-apple-darwin -p btd6-game --bin btd6-game --release --message-format=json 2>"$X/build.err" \
  | python ../tools/rec/pick_test_exe.py > "$X/exe.txt" 2>>"$X/build.err" || true
e=$(tr -d '\r' < "$X/exe.txt" | tr '\\' /)
[ -n "$e" ] || { echo "BUILD FAILED on this PC"; grep -A6 '^error' "$X/build.err" | head -40; exit 1; }
grep -qa "Files/Git/Users/evan" "$e" && { echo "BUILD FAILED on this PC: a Windows folder in place of the Mac's"; exit 1; }
cp "$e" "$OUT.part" && mv -f "$OUT.part" "$OUT"
echo "compiled on this PC in $(( $(date +%s) - t0 )) s"
