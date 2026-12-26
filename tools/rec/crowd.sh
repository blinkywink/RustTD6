#!/bin/bash
# Is a build's simulation slower with a crowd of towers than the last good one's? (compute_buffs grew threefold
# within a few days, seen first by a player's match, 2026-12-25.) Both builds step the same 250 towers
# (`crowd_bench` in game.rs) on the Mac; the count of instructions hardly depends on what else runs there.
#   sh tools/rec/crowd.sh <build>            against the last good one (tools/rec/crowd_good.txt); exit 1 if over 10 % more
#   sh tools/rec/crowd.sh <build> <before>   against that build
#   sh tools/rec/crowd.sh --good <build>     its numbers become the last good ones (commit the file)
# <build>: a commit in ~/rrbtd6-train/bin (made by tools/rec/train.sh build), one with `crowd_bench` in it.
set -eu
cd "$(dirname "$0")/../.."; GOOD=tools/rec/crowd_good.txt
M="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
keep=; [ "${1:-}" = --good ] && { keep=1; shift; }
[ $# -ge 1 ] || { sed -n 2,9p "$0"; exit 2; }
# "<build> <million instructions a step> <ms a step> <towers> <state>": the set-up's own count taken off.
one() {
  $M "bash -s $1" <<'X'
E=$HOME/rrbtd6-train/bin/$1; [ -x "$E" ] || { echo "no build $1 on the Mac" >&2; exit 1; }
cd ~/rrbtd6-train/renderer; export RUST_MIN_STACK=268435456 RRBTD6_REC_DATA=$HOME/rrbtd6-data/current
run() { RRBTD6_CROWD_STEPS=$1 /usr/bin/time -l "$E" crowd_bench --ignored --nocapture 2>&1; }
a=$(run 0 | awk '/instructions retired/{print $1}'); o=$(run 600); b=$(echo "$o" | awk '/instructions retired/{print $1}')
l=$(echo "$o" | grep 'crowd_bench:') && echo "$o" | grep -q '^test result: ok' || { echo "$o" | tail -5 >&2; exit 1; }
echo "$1 $(echo "$a $b" | awk '{printf "%.2f", ($2-$1)/600/1e6}') $(echo "$l" | sed 's/.* steps, \([0-9.]*\) ms.*: *//; s/.* steps, \([0-9.]*\) ms.*/\1/') $(echo "$l" | sed 's/.*placed, \([0-9]*\) with.*/\1/') ${l##* }"
X
}
new=$(one "$1"); echo "build, million instructions a step, ms a step, towers, state:"; echo "  $new"
if [ -n "$keep" ]; then echo "$new" > "$GOOD"; exit 0; fi
if [ -n "${2:-}" ]; then old=$(one "$2"); else old=$(cat "$GOOD"); fi
echo "  $old  (before)"
echo "$new $old" | awk '{r=$2/$7; printf "%.2f x the instructions\n", r; if (r>1.10) {print "SLOWER: find out why before merging, or tools/rec/crowd.sh --good <build> if the new rules need it"; exit 1}}'
