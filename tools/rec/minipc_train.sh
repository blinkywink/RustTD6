#!/bin/sh
# train.sh ab/run on the mini PC as a second line:   TRAIN_HOST=mini sh tools/rec/train.sh ab NAME=1 ... -- <sets>
# (or directly: sh tools/rec/minipc_train.sh ab|run [NAME=1 ...] -- <sets>). Uses the Linux build of the same train commit
# (built on request, once per commit, on the Mac's zig cross-build), the same data folder the Mac run would use (copied over
# when new), and the sets the mini PC has complete; the other sets go to the Mac line as before, at the same time.
# One run at a time on the box (flock), all its cores; first come, first served. TRAIN_EXE / TRAIN_DATA as in train.sh.
set -e
cd "$(dirname "$0")/../.."
cmd=${1:?ab or run}; shift
SW=""
while [ $# -gt 0 ] && [ "$1" != "--" ]; do
  case "$1" in RRBTD6_[A-Z0-9_]*=[A-Za-z0-9_.,-]*|DBG[A-Z0-9_]*=[A-Za-z0-9_.,-]*) SW="$SW $1";; *) echo "not a switch: $1"; exit 2;; esac; shift
done
[ $# -gt 0 ] && shift
[ $# -gt 0 ] || { echo "no sets given (after --)"; exit 2; }
M="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
S="ssh -o BatchMode=yes umbrel@10.1.10.222"
E=${TRAIN_EXE:-$($M 'readlink ~/rrbtd6-train/bin/current')}
D=$(basename "$($M "readlink ~/rrbtd6-data/${TRAIN_DATA:-current} || echo ${TRAIN_DATA:-current}")")
git rev-parse --verify -q "$E^{commit}" > /dev/null || { echo "train build $E is not a commit here"; exit 1; }
# sets the box has complete (same number of recordings as the Mac's folder)
FLAGS=""; MINI=""; MAC=""; ONE=0
for t in "$@"; do case "$t" in --one) ONE=1; MAC="$MAC $t";; -*) FLAGS="$FLAGS $t";; *) [ $ONE = 1 ] && { MAC="$MAC $t"; ONE=0; continue; }
  nm=$($M "ls ~/rrbtd6-regress/research/dumps/recordings/pending/$t 2>/dev/null | wc -l" | tr -d ' ')
  nb=$($S "ls ~/rrbtd6-regress/research/dumps/recordings/pending/$t 2>/dev/null | wc -l")
  if [ "$nm" -gt 0 ] && [ "$nm" = "$nb" ]; then MINI="$MINI $t"; else MAC="$MAC $t"; fi;; esac; done
echo "mini PC (build $E, data $D):$MINI | Mac:$MAC"
if [ -n "$MAC" ]; then
  O=$(mktemp); ( TRAIN_HOST= sh tools/rec/train.sh $cmd $SW -- $FLAGS $MAC > $O 2>&1; echo "== Mac part done" >> $O ) &
fi
if [ -n "$MINI" ]; then
  sh tools/rec/minipc_data.sh "$D"
  export MINIPC_DATA_VER=$D
  if [ "$cmd" = ab ]; then sh tools/rec/minipc_ab.sh "$E" $SW -- $FLAGS $MINI
  else env $SW sh tools/rec/minipc_ab.sh "$E" -- $FLAGS $MINI; fi
fi
if [ -n "$MAC" ]; then wait; echo "--- Mac part (sets:$MAC)"; cat $O; rm -f $O; fi
