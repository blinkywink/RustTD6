#!/bin/bash
# On the Mac: replays the recordings with no pure-pubsync result, 25 at a time through the wide line (.mac_runs), only while nobody
# waits there, nice 15. Resumable. Spread: 25 of every set first, then the rest. Results -> ~/notrun_out/res.*, ingested into
# ~/failure_board/history.tsv (the board reads it).
#   nohup bash ~/notrun_idle.sh <build in ~/rrbtd6-train/bin> <data folder, by path> [skip,sets] &
E=$1; DATA=$2; SKIP=${3:-}; X=$HOME/rrbtd6-train/bin/$E; O=$HOME/notrun_out; mkdir -p $O
[ -x $X ] && [ -d $DATA ] || { echo "no build or data"; exit 1; }
[ -s $O/list ] || python3 ~/failure_board.py --notrun-list $O/list --skip "$SKIP"
[ -f $O/done ] || : > $O/done
waiting() { for t in $(ls ~/.mac_runs.q 2>/dev/null); do kill -0 ${t#*-} 2>/dev/null && [ "$(cat ~/.mac_runs.q/$t 2>/dev/null)" = w ] && return 0; done; return 1; }
cat > $O/piece.sh <<'P'
export RUST_MIN_STACK=268435456 RRBTD6_REC_DATA=$2 O=$3 X=$4
cd ~/rrbtd6-train/renderer
xargs -P 4 -n 7 bash -c 'l=$(mktemp $O/l.XXXXXX); printf "%s\n" "$@" > $l; RRBTD6_REC_LIST=$l nice -n 15 $X compare_recording --ignored --nocapture 2>&1 | awk "/REC /{sub(/^.*REC /,\"\"); p=\$0; next} p!=\"\" && /^(MATCH|DIFF)/{print p \"|\" \$0; p=\"\"}" > $l.res; cat $l.res >> $O/res.all; rm -f $l $l.res' _ < $1
P
while :; do
  comm -23 <(sort $O/list) <(sort $O/done) > $O/left.sorted; [ -s $O/left.sorted ] || break
  # first pass (25 of every set): normal turns once firsts_idle.sh is through; the rest only while nobody waits
  n1=$(awk -F/ '{c[$(NF-1)]++; if (c[$(NF-1)]<=25) n++} END{print n+0}' $O/list); nd=$(wc -l < $O/done)
  if ! grep -q finished ~/firsts_out/log 2>/dev/null; then sleep 60; continue; fi
  if [ $nd -ge $n1 ] && waiting; then sleep 30; continue; fi
  grep -Fxf $O/left.sorted $O/list | head -25 > $O/now          # keeps the spread order of the list
  MAC_SLOT_DIR=$HOME/.mac_runs MAC_SLOTS=3 ~/mac_slot.sh bash $O/piece.sh $O/now $DATA $O $X
  cat $O/now >> $O/done
  mkdir -p $O/ing; cp $O/res.all $O/ing/res.all; python3 ~/failure_board.py --ingest $O/ing --build $E >> $O/log 2>&1
done
echo finished >> $O/log
