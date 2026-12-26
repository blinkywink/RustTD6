#!/bin/sh
# Run the recording regression (tools/rec/compare.sh) on the Linux mini PC (umbrel, N100, 4 cores) in a
# docker rust container. Same arguments, output and RRBTD6_BASELINE behaviour as mac_regress.sh:
#   HOST=minipc sh tools/rec/mac_regress.sh [compare.sh args...]     (or call this script directly)
#   RRBTD6_BASELINE=<before file on this PC> HOST=minipc sh tools/rec/mac_regress.sh --brief <sets>
# What it does: syncs this checkout's tracked files (working tree, uncommitted edits included) to
# ~/$MINIPC_DIR (default rrbtd6-minipc) there; syncs changed game data (local_extracted json, size diff) PC ->
# mini PC into ~/rrbtd6-regress; copies each requested recording set from the Mac ONLY when missing or
# different in size (via this PC, one set at a time, cached on the mini PC); then runs compare.sh in
# docker (image rrbtd6-soak) with a prebuilt Linux test program (RRBTD6_TEST_EXE; never builds there), with
# RRBTD6_JOBS (default 3), nice 10, 6 GB. Runs are serialised on the mini PC with flock.
set -e
cd "$(dirname "$0")/../.."
U=umbrel@10.1.10.222; H=/home/umbrel
S="ssh -o BatchMode=yes $U"
MAC="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
D=${MINIPC_DIR:-rrbtd6-minipc}
R=$H/rrbtd6-regress/research/dumps/recordings      # recordings cache on the mini PC
T=${TMPDIR:-/tmp}/minipc_regress.$$; mkdir -p "$T"; trap 'rm -rf "$T"' EXIT

# 1. code
$S "mkdir -p $H/$D $H/rrbtd6-regress/research/dumps/recordings $H/rrbtd6-regress/local_extracted $H/.cargo-minipc && cd $H/$D && ln -sfn $H/rrbtd6-regress/${MINIPC_DATA:-local_extracted} local_extracted && ln -sfn $H/rrbtd6-regress/research research"
git ls-files -z | grep -zv '^research/' | tar --null -cf - -T - | $S "cd $H/$D && tar -xf - --exclude=research --exclude=local_extracted"

# 2. game data (PC -> mini PC), only files whose size differs. MINIPC_DATA=<folder in ~/rrbtd6-regress there> uses that data instead (no sync; give it its own MINIPC_DIR).
if [ -z "${MINIPC_DATA:-}" ]; then
(find local_extracted/game -maxdepth 1 -type f; find local_extracted/game/mk local_extracted/maps local_extracted/map_editor local_extracted/text -type f) \
  | while read -r f; do printf '%s %s\n' "$f" "$(wc -c < "$f" | tr -d ' ')"; done | LC_ALL=C sort > "$T/pc.txt"
$S "cd $H/rrbtd6-regress && (find local_extracted/game -maxdepth 1 -type f; find local_extracted/game/mk local_extracted/maps local_extracted/map_editor local_extracted/text -type f 2>/dev/null) | while read -r f; do printf '%s %s\n' \"\$f\" \"\$(wc -c < \"\$f\")\"; done | LC_ALL=C sort" > "$T/mp.txt"
comm -23 "$T/pc.txt" "$T/mp.txt" | sed 's/ [0-9]*$//' > "$T/send.txt"
[ -s "$T/send.txt" ] && { echo "sending $(wc -l < "$T/send.txt") data files"; tar -czf - -T "$T/send.txt" | $S "cd $H/rrbtd6-regress && tar -xzf -"; }
fi

# 3. recordings: lazy per set, from the Mac, one set at a time. Only files whose size differs are sent.
pull() {   # pull <subdir relative to recordings> <glob>
  $MAC "cd ~/rrbtd6-regress/research/dumps/recordings/$1 2>/dev/null && ls -l $2 2>/dev/null | awk '\$1 ~ /^-/ {print \$9, \$5}' | LC_ALL=C sort" > "$T/m.txt" || true
  [ -s "$T/m.txt" ] || return 0
  $S "mkdir -p $R/$1 && cd $R/$1 && ls -l $2 2>/dev/null | awk '\$1 ~ /^-/ {print \$9, \$5}' | LC_ALL=C sort" > "$T/l.txt" || true
  comm -23 "$T/m.txt" "$T/l.txt" | sed 's/ [0-9]*$//' > "$T/need.txt"
  [ -s "$T/need.txt" ] || return 0
  echo "copying $(wc -l < "$T/need.txt") recordings of $1/$2 from the Mac"
  $MAC "cd ~/rrbtd6-regress/research/dumps/recordings/$1 && tar -cf - -T -" < "$T/need.txt" | $S "cd $R/$1 && tar -xf -"
}
pull . '*.map *.png'
ROOT=0; ONE=0
for a in "$@"; do
  case "$a" in
    --brief) ;;
    --root) ROOT=1 ;;
    --one) ONE=1 ;;
    *) if [ $ONE = 1 ]; then d=$(dirname "$a"); f=$(basename "$a"); pull "$d" "$f"; ONE=0
       elif [ $ROOT = 1 ]; then pull . "${a}_*.rec"
       else pull "pending/$a" '*.rec'; fi ;;
  esac
done

# 4. run
RID=$$   # unique run files: several sessions can use the mini PC's queue at once
BASE=""
if [ -n "$RRBTD6_BASELINE" ]; then
  $S "cat > $H/$D/.baseline.$RID.txt" < "$RRBTD6_BASELINE"; BASE="-e RRBTD6_BASELINE=$H/$D/.baseline.$RID.txt"
fi
# Every RRBTD6_NO_* / DBG* switch set in the caller's environment goes into the container (RRBTD6_NO_CACHE too).
SW=""; SWN=""
for kv in $(env | grep -aE '^(RRBTD6_NO_[A-Z0-9_]*|DBG[A-Z0-9_]*)=[A-Za-z0-9_.,-]*$'); do SW="$SW -e $kv"; SWN="$SWN $kv"; done
# Replay only: no building on the mini PC. MINIPC_EXE = a Linux btd6-game test program there (default
# ~/rrbtd6-minipc/bin/current; tools/rec/minipc_ab.sh builds one per commit). Runs in the rrbtd6-soak
# image (has the runtime libs), waits until no soak*/probe* container of coop-soak runs, nice 10, 3 jobs, 6 GB, 3 cpus;
# detached, so an ssh drop doesn't lose it.
T0=$(date +%s)
EXE=${MINIPC_EXE:-$H/rrbtd6-minipc/bin/current}
$S "test -s $H/$D/local_extracted/game/game.json" || { echo "error: no game data: $H/$D/local_extracted/game/game.json missing on the mini PC (MINIPC_DATA=${MINIPC_DATA:-local_extracted})"; exit 1; }
$S "test -x $EXE" || { echo "error: no Linux test program at $EXE on the mini PC (set MINIPC_EXE)"; exit 1; }
echo "minipc build: $($S "basename \$(readlink -f $EXE)")  data: $($S "readlink $H/$D/local_extracted; md5sum $H/$D/local_extracted/game/game.json | cut -c1-8" | tr "\n" " ") switches:${SWN:- none}" >&2
OUT=$H/$D/.run.$RID
# The run goes through minipc_pieces.sh (on the box): pieces of ~200 recordings that take the lock one after another, a short line for
# runs of at most 650 recordings; the container options (switches, baseline) go in a file.
$S "rm -f $OUT.rc $OUT.out; cat > $OUT.env" <<EOF
$SW $BASE
EOF
$S "MINIPC_PIECE=${MINIPC_PIECE:-200} MINIPC_MEM=${MINIPC_MEM:-6g} nohup bash $H/$D/tools/rec/minipc_pieces.sh $OUT $EXE $H $D $OUT.env $* > /dev/null 2>&1 &"
until $S "test -f $OUT.rc" 2>/dev/null; do sleep 15; done
echo "minipc: replay finished $(( $(date +%s) - T0 )) s after the run was queued" >&2
$S "cat $OUT.out" | tee .minipc_out.$RID
$S "cd ${H:?}/${D:?} && rm -rf .run.$RID.pieces .run.$RID.env && rm -f .run.$RID.out .run.$RID.rc .baseline.$RID.txt"
# A run where no set with more than 10 recordings matches a single recording is broken (data, exe or switch path), never a result.
# (Single sets with 0 matches can be real: a hero the build doesn't have yet.)
big=$(grep -a '^== .*: [0-9]*/[0-9]* match' .minipc_out.$RID | awk -F'[/ ]' '{n=$(NF-1)} n>10' ); rm -f .minipc_out.$RID
if [ -n "$big" ] && [ -z "$(echo "$big" | grep -av ': 0/')" ]; then echo "error: 0 matches in every set of more than 10 recordings, so this run is broken, not a result:" >&2; echo "$big" >&2; exit 1; fi
$S "cat $H/$D/website/regression_last.txt" > website/regression_last.txt 2>/dev/null || true
$S "cat $H/$D/website/regression_matched.txt" > website/regression_matched.txt 2>/dev/null || true
