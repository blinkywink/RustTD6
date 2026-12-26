#!/bin/bash
# On the Mac: the full report of every differing recording (first difference of every kind with its roundTime, tower list), 25 at a
# time through the wide line (.mac_runs), only while nobody waits there, nice 15. Resumable. Raw blocks -> ~/firsts_out/blocks/<name>.txt,
# then `python3 ~/failure_board.py --firsts-dir ~/firsts_out/blocks` writes ~/failure_board/firsts.tsv (the board groups by it).
#   nohup bash ~/firsts_idle.sh <build in ~/rrbtd6-train/bin> <data folder, by path> &
E=$1; DATA=$2; X=$HOME/rrbtd6-train/bin/$E; O=$HOME/firsts_out; mkdir -p $O/blocks
[ -x $X ] && [ -d $DATA ] || { echo "no build or data"; exit 1; }
python3 ~/failure_board.py --firsts-list $O/list
# recordings another run already found matching on this build/data are dropped: $SKIPJSON = JSON files {path: line} (e.g. ~/onsweep/base@*)
if [ -n "$SKIPJSON" ]; then python3 - $O/list $SKIPJSON <<'PY'
import json,sys
ok=set()
for f in sys.argv[2:]:
    for k,v in json.load(open(f)).items():
        if v.startswith("MATCH"): ok.add(k)
l=[x for x in open(sys.argv[1]).read().split() if x not in ok]
open(sys.argv[1],"w").write("\n".join(l)+"\n"); print(len(l),"to run")
PY
fi
waiting() { for t in $(ls ~/.mac_runs.q 2>/dev/null); do kill -0 ${t#*-} 2>/dev/null && [ "$(cat ~/.mac_runs.q/$t 2>/dev/null)" = w ] && return 0; done; return 1; }
cat > $O/piece.sh <<'P'
export RUST_MIN_STACK=268435456 RRBTD6_REC_DATA=$2 O=$3 X=$4
cd ~/rrbtd6-train/renderer
xargs -P 4 -n 7 bash -c 'l=$(mktemp $O/l.XXXXXX); printf "%s\n" "$@" > $l; RRBTD6_REC_LIST=$l nice -n 15 $X compare_recording --ignored --nocapture 2>&1 | awk -v d=$O/blocks "/^REC /{n=\$2; sub(/^.*\\//,\"\",n); sub(/\\.rec\$/,\"\",n); f=d \"/\" n \".txt\"; print > f; next} f!=\"\" && /^(DIFF|MATCH|    )/{print >> f}"; rm -f $l' _ < $1
P
while :; do
  ls $O/blocks | sed 's/\.txt$//' | sort > $O/donenames
  : > $O/left; while read p; do b=$(basename $p .rec); grep -qxF "$b" $O/donenames || echo $p >> $O/left; done < $O/list
  [ -s $O/left ] || break
  head -25 $O/left > $O/now
  MAC_SLOT_DIR=$HOME/.mac_runs MAC_SLOTS=3 ~/mac_slot.sh bash $O/piece.sh $O/now $DATA $O $X
done
python3 ~/failure_board.py --firsts-dir $O/blocks
echo finished >> $O/log
