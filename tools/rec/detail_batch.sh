#!/bin/sh
# One batch of detailed recordings, start to finish, from the PC:
#   sh tools/rec/detail_batch.sh <list>             make the scenarios only (no game)
#   sh tools/rec/detail_batch.sh --record <list>    and record them, check them, compare them
#   sh tools/rec/detail_batch.sh --after <list>     only check and compare (recordings already made)
# <list>: one "<set>/<name> <roundTime>" per line (the recording under the Mac's
# research/dumps/recordings/pending, its first difference's roundTime); # comments allowed.
#
# 1. Fetches each original from the Mac and writes tools/mod/scenarios/detail/<name>_det.json
#    (make_detailed.py: same scenario and seed, everything logged from 60 frames before to 30 after).
# 2. --record: builds and installs the recorder mod (the `detail` field), then ONE record.sh run
#    over all the scenarios (RECORD_BATCH=1 RECORD_SPEED=10). This opens the real game: only when
#    the owner has been warned.
# 3. Per recording, one line: make_detailed.py --check against the original (the detail changed
#    nothing), then on the Mac the current shared build replays it with RRBTD6_RNG_LOG and
#    RRBTD6_DETAIL over the window, and detail_diff.py --brief names the first differing draw
#    (both callers), process order and grid.
# The detailed recordings go to the Mac's pending/detail/ (DETAIL_SET=<set> for another), gzipped.
set -e
MODE=make
case "$1" in --record) MODE=record; shift ;; --after) MODE=after; shift ;; esac
LIST=$1
[ -f "$LIST" ] || { echo "usage: sh tools/rec/detail_batch.sh [--record|--after] <list>"; exit 2; }
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
MAC="evan@10.1.10.221"
SSH="ssh -n -o BatchMode=yes -i $HOME/.ssh/verity_mac"
SCP="scp -q -o BatchMode=yes -i $HOME/.ssh/verity_mac"
PEND='~/rrbtd6-train/research/dumps/recordings/pending'
DSET=${DETAIL_SET:-detail}
WORK=${TMPDIR:-/tmp}/detail_batch
REC_OUT="$ROOT/research/dumps/recordings"
mkdir -p "$WORK/orig"
grep -v '^\s*#' "$LIST" | grep -v '^\s*$' > "$WORK/list.txt"
n=$(wc -l < "$WORK/list.txt")
echo "== $n recordings ($MODE)"

# 1. originals and scenarios
SCEN=""
while read -r rec rt; do
  name=$(basename "$rec" .rec)
  [ -f "$WORK/orig/$name.rec" ] || $SCP "$MAC:$PEND/${rec%.rec}.rec" "$WORK/orig/$name.rec"
  if [ "$MODE" != after ]; then
    python "$ROOT/tools/rec/make_detailed.py" "$WORK/orig/$name.rec" "$rt" | tail -1
  fi
  SCEN="$SCEN $ROOT/tools/mod/scenarios/detail/${name}_det.json"
done < "$WORK/list.txt"
[ "$MODE" = make ] && { echo "scenarios written; record with --record once the owner is warned"; exit 0; }

# 2. record, all in one record.sh run
if [ "$MODE" = record ]; then
  sh "$ROOT/tools/mod/build.sh"
  RECORD_BATCH=1 RECORD_SPEED=10 sh "$ROOT/tools/mod/record.sh" $SCEN
fi

# 3. check and compare, one line each
EXE=$($SSH $MAC 'readlink ~/rrbtd6-train/bin/current')
$SSH $MAC "mkdir -p $PEND/$DSET /tmp/detail_batch"
$SCP "$ROOT/tools/rec/detail_diff.py" "$MAC:/tmp/detail_batch/"
while read -r rec rt; do
  name=$(basename "$rec" .rec)
  det="$REC_OUT/${name}_det.rec"
  if [ ! -f "$det" ]; then echo "$name: NOT RECORDED"; continue; fi
  chk=$(python "$ROOT/tools/rec/make_detailed.py" --check "$WORK/orig/$name.rec" "$det" || true)
  lo=$((rt - 60)); hi=$((rt + 30))
  if [ "$(head -c 2 "$det" | od -An -tx1 | tr -d ' ')" = 1f8b ]; then cp "$det" "$WORK/${name}_det.rec.gz"; else gzip -c "$det" > "$WORK/${name}_det.rec.gz"; fi
  $SCP "$WORK/${name}_det.rec.gz" "$MAC:/tmp/detail_batch/${name}_det.rec.gz"
  diffl=$($SSH $MAC "cd /tmp/detail_batch && gzip -dc < ${name}_det.rec.gz > ${name}_det.rec && cp ${name}_det.rec.gz $PEND/$DSET/${name}_det.rec \
    && ~/mac_quick.sh sh -c 'RRBTD6_RNG_LOG=1 RRBTD6_DETAIL=$lo..$hi RUST_MIN_STACK=268435456 RRBTD6_REC=/tmp/detail_batch/${name}_det.rec ~/rrbtd6-train/bin/$EXE compare_recording --ignored --nocapture 2>&1 | grep -E \"^(RNG|CB|PR|GB) |first .*difference\" > /tmp/detail_batch/${name}.clone' \
    && python3 detail_diff.py ${name}_det.rec ${name}.clone --from $lo --to $hi --brief")
  echo "$name: check $chk | $diffl"
done < "$WORK/list.txt"
