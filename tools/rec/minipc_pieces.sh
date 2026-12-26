#!/bin/bash
# On the mini PC (started detached by remote_regress.sh): runs compare.sh in pieces of MINIPC_PIECE (default 200) recordings, each
# piece in its own docker container that takes the box's lock for that piece only, so two runs share the box first come, first served
# between pieces. A run of at most 650 recordings goes into its own short line (own lock, one at a time) beside the wide line.
# Cores: T = 4 jobs (2 at nice 19 while a soak/probe player container runs); while the other line is busy a piece uses half of T.
# The merged output is the one a whole run prints (sets in order, DIFF lines sorted, summed "== set: m/n match", newly differ/match).
#   minipc_pieces.sh <out file prefix> <exe> <home> <code dir> <docker -e options file> <compare.sh args...>
OUT=$1; EXE=$2; H=$3; D=$4; ENVF=$5; shift 5
cd $H/$D || exit 1
export RRBTD6_TEST_EXE=$(readlink -f $EXE) RRBTD6_REC_DATA=$H/$D/local_extracted
N=$(RRBTD6_COUNT=1 bash tools/rec/compare.sh "$@" 2>/dev/null | tail -1)
case "$N" in ''|*[!0-9]*) N=0;; esac
PIECE=${MINIPC_PIECE:-200}
grep -q RRBTD6_BASELINE $ENVF 2>/dev/null && export HAS_BASELINE=1
if [ "$N" -le 650 ]; then LOCK=$H/.minipc_short.lock; OTHER=$H/.minipc.lock; else LOCK=$H/.minipc.lock; OTHER=$H/.minipc_short.lock; fi
np=$(( (N + PIECE - 1) / PIECE )); [ $np -lt 1 ] && np=1
mkdir -p $OUT.pieces; rm -f $OUT.pieces/*
rc=0
for ((k=0; k<np; k++)); do
  SL=""; [ $np -gt 1 ] && SL="-e RRBTD6_SLICE=$((k*PIECE))-$(( (k+1)*PIECE ))"
  # waits for the lock (flock), then decides cores at the moment it starts
  flock $LOCK bash -c '
    if docker ps --format {{.Names}} | grep -e soak -e probe | grep -qv relay; then T=2; NI=19; else T=${RRBTD6_JOBS:-4}; NI=10; fi
    if ! flock -n '$OTHER' true 2>/dev/null; then T=$(( (T + 1) / 2 )); fi   # the other line is working: half each
    docker run --rm --cpus=$T --memory='${MINIPC_MEM:-6g}' --user $(id -u):$(id -g) -v '$H/$D:$H/$D' -v '$H/rrbtd6-regress:$H/rrbtd6-regress' \
      -v $(dirname '$RRBTD6_TEST_EXE'):$(dirname '$RRBTD6_TEST_EXE'):ro -v '$H'/.cache-minipc:/tmp/.cache -e HOME=/tmp $(cat '$ENVF') '"$SL"' \
      -e RRBTD6_TEST_EXE='$RRBTD6_TEST_EXE' -e RRBTD6_JOBS=$T -w '$H/$D' rrbtd6-soak nice -n $NI bash tools/rec/compare.sh '"$*"' > '$OUT.pieces/$k' 2>&1'
  r=$?; [ $r -ne 0 ] && rc=$r
done
# merge the pieces into what a whole run prints
python3 - $OUT.pieces $np > $OUT.out <<'PY'
import re, sys, os
d, np_ = sys.argv[1], int(sys.argv[2])
order, blk, m, n, nd, nm, rest = [], {}, {}, {}, [], [], []
for k in range(np_):
    buf = []
    for l in open(os.path.join(d, str(k)), errors="replace").read().split("\n"):
        g = re.match(r"^== (.*): (\d+)/(\d+) match$", l)
        if g:
            s = g[1]
            if s not in blk:
                order.append(s); blk[s] = []; m[s] = n[s] = 0
            blk[s] += buf; buf = []; m[s] += int(g[2]); n[s] += int(g[3]); continue
        if l.startswith("newly differ: "): nd += l[14:].split(); continue
        if l.startswith("newly match: "): nm += l[13:].split(); continue
        if l == "": continue
        buf.append(l)
    for l in buf:
        if l not in rest: rest.append(l)
key = lambda l: (re.match(r"^(?:DIFF|NO RESULT) +([^: ]+)", l) or [None, l])[1]
for l in rest: print(l)
for s in order:
    for l in sorted(blk[s], key=key): print(l)
    print("== %s: %d/%d match" % (s, m[s], n[s]))
if nd or nm or os.environ.get("RRBTD6_BASELINE_SET"):
    pass
bl = os.environ.get("HAS_BASELINE")
if bl:
    print("newly differ: " + " ".join(sorted(set(nd))) + " ")
    print("newly match: " + " ".join(sorted(set(nm))) + " ")
PY
echo $rc > $OUT.rc
