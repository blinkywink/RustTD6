#!/bin/sh
# Cross-builds the Linux btd6-game test program (compare_recording) on this PC with zig (about 6 min). Always run through
#   sh C:/Users/Admin/pc_slot.sh sh tools/rec/minipc_xbuild.sh <checkout dir> [copy the program to this file]
X=${MINIPC_XBUILD:-/c/Users/Admin/Desktop/rrbtd6-minipc-xbuild}   # zig, libasound and the shared target folder live here (outside the repo)
rm -f "$X/exe.txt" "$X/build.err"
SRC=$1; OUTP=$2
cd "$SRC/renderer" || exit 1
export CARGO_ZIGBUILD_ZIG_PATH="$X/zig/ziglang/zig.exe" CARGO_TARGET_DIR="$X/target"
export RUSTFLAGS="-L native=$(cygpath -m $X/lib)"
. ../tools/rec/fast_test_build.sh
export CARGO_BUILD_JOBS=6
cargo zigbuild --target x86_64-unknown-linux-gnu.2.41 -p btd6-game --bin btd6-game --release --tests --message-format=json 2>"$X/build.err" | tee "$X/build.json" | python -c "import sys,json
for l in sys.stdin:
    try: m=json.loads(l)
    except Exception: continue
    if m.get('reason')=='compiler-artifact' and m.get('executable') and m['profile'].get('test'): print(m['executable'])" > "$X/exe.txt"
echo done >> "$X/build.err"
# minipc_xbuild.sh <checkout> [out]: out = where to copy the btd6_game test program (a per-commit file, safe against later builds).
if [ -n "$OUTP" ]; then
  e=$(grep "btd6_game-" "$X/exe.txt" | tail -1 | tr '\\' /)
  mkdir -p "$(dirname "$OUTP")" && cp "$e" "$OUTP" || exit 1
fi
