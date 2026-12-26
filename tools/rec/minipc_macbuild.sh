#!/bin/sh
# Cross-builds the Linux btd6-game test program for the mini PC ON THE MAC (zig; the Mac's build lane, ~/mac_slot.sh), then copies it
# to ~/rrbtd6-minipc/bin/<hash> on the mini PC. Called by minipc_build.sh first (it falls back to the PC when this fails).
#   sh tools/rec/minipc_macbuild.sh <commit>      prints the hash
# One-time setup on the Mac (official sources only): brew install zig; cargo install cargo-zigbuild --locked;
# rustup target add x86_64-unknown-linux-gnu; ~/rrbtd6-xbuild/lib/libasound.so* (the Linux libasound, from the PC's xbuild folder).
set -e
cd "$(dirname "$0")/../.."
h=$(git rev-parse --verify --short=9 "$1^{commit}")
M="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
S="ssh -o BatchMode=yes umbrel@10.1.10.222"
if $S "test -x ~/rrbtd6-minipc/bin/$h"; then echo "$h"; exit 0; fi
T0=$(date +%s)
# The source folder is large: gone when this ends, built or not.
trap '$M "rm -rf ~/rrbtd6-xbuild/out_$h ~/rrbtd6-xbuild/src_$h ~/rrbtd6-xbuild/build_$h.sh ~/rrbtd6-xbuild/exe_$h.txt"' EXIT
# source: the commit's tracked files (no research data), into its own folder: a shared one was overwritten by the next request
# while this one waited for the build line (2026-12-23: fa11a3678 was bd88ad1cf's program)
git archive "$h" | $M "rm -rf ~/rrbtd6-xbuild/src_$h && mkdir -p ~/rrbtd6-xbuild/src_$h && tar -xm -C ~/rrbtd6-xbuild/src_$h --exclude=research"
cat > /tmp/macbuild.$$.sh <<'EOS'
export PATH=$HOME/.cargo/bin:/opt/homebrew/bin:$PATH
X=$HOME/rrbtd6-xbuild
# In the build line now, so one fixed folder is safe: cargo keeps its work from build to build (a folder per commit made every
# build start over and the target folder grow). tar -m above: with the commit's own file times cargo could take an older
# commit's files for unchanged and hand out the build before.
[ -d $X/src_$1 ] || exit 1; rm -rf $X/src_now && mv $X/src_$1 $X/src_now
cd $X/src_now/renderer || exit 1; t=$(date +%s)
export CARGO_TARGET_DIR=$X/target RUSTFLAGS="-L native=$X/lib"
. ../tools/rec/fast_test_build.sh
rm -f $X/exe_$1.txt
# (cargo-zigbuild test, not zigbuild --tests: that compiled the plain game as well.)
cargo-zigbuild test --no-run --target x86_64-unknown-linux-gnu.2.41 -p btd6-game --bin btd6-game --release --message-format=json 2>$X/build.err | python3 -c "import sys,json
for l in sys.stdin:
    try: m=json.loads(l)
    except Exception: continue
    if m.get('reason')=='compiler-artifact' and m.get('executable') and m['profile'].get('test'): print(m['executable'])" > $X/exe_$1.txt
e=$(grep btd6_game- $X/exe_$1.txt | tail -1)
[ -n "$e" ] && cp "$e" $X/out_$1 || { tail -5 $X/build.err; exit 1; }
echo "compiled in $(( $(date +%s) - t )) s, target folder $(du -sh $X/target | cut -f1)"
EOS
$M "cat > ~/rrbtd6-xbuild/build_$h.sh" < /tmp/macbuild.$$.sh; rm -f /tmp/macbuild.$$.sh
$M "sh ~/mac_build.sh sh ~/rrbtd6-xbuild/build_$h.sh $h" >&2
# Mac -> mini PC through this machine
$M "cat ~/rrbtd6-xbuild/out_$h" | $S "cat > ~/rrbtd6-minipc/bin/$h.part && chmod +x ~/rrbtd6-minipc/bin/$h.part"
# Byte for byte another commit's program though the code differs: the wrong source was built. Refused.
for o in $($S "cd ~/rrbtd6-minipc/bin && n=\$(stat -c %s $h.part) && for f in ?????????; do [ \"\$f\" != current ] && [ -f \"\$f\" ] && [ \"\$(stat -c %s \"\$f\")\" = \"\$n\" ] && cmp -s \"\$f\" $h.part && echo \"\$f\"; done; true"); do
  git diff --quiet "$h" "$o" -- . ':!docs' ':!tools' 2>/dev/null && continue
  $S "rm -f ~/rrbtd6-minipc/bin/$h.part"; echo "the program for $h is byte-identical to $o's: refused" >&2; exit 1
done
$S "mv ~/rrbtd6-minipc/bin/$h.part ~/rrbtd6-minipc/bin/$h"
echo "macbuild $h: $(( $(date +%s) - T0 )) s" >&2
echo "$h"
