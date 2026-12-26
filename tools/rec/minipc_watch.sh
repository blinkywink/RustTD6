#!/bin/sh
# The mini PC's idle queue: keeps a Linux build of the newest shared Mac build (~/rrbtd6-train/bin/<commit>.src) on the
# mini PC, and when no session has asked for anything runs its default rules over the copied sets, one chunk at a time.
# Results are kept per build and data: ~/rrbtd6-minipc/results/<hash>.<data>/<set>.txt (the DIFF / NO RESULT lines).
# Stops with a report as soon as a finished build has recordings that newly differ from the previous finished build's list
# (the alarm); no report = nothing lost. A session's request (minipc_ab.sh ticket in ~/rrbtd6-minipc/requests) goes first.
#   sh tools/rec/minipc_watch.sh        run it in the background; restart it after an alarm
# Default data = the newest numbered folder (MINIPC_DATA_VER=<N>). Sets: every copied set except mpq_*; CHUNK recordings per call.
cd "$(dirname "$0")/../.."
S="ssh -o BatchMode=yes umbrel@10.1.10.222"
MAC="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
RS=${WATCH_RS:-/home/umbrel/rrbtd6-minipc/results}
V=${MINIPC_DATA_VER:-$($S "ls ~/rrbtd6-regress/data | grep -x '[0-9][0-9]*' | sort -n | tail -1")}
DATA=$V.$($S "md5sum ~/rrbtd6-regress/data/$V/game/game.json | cut -c1-6")
export MINIPC_DATA=data/$V MINIPC_DIR=rrbtd6-minipc-d$V
CHUNK=${CHUNK:-1200}
idle() { [ -n "$WATCH_TEST" ] && return 0; while [ "$($S 'ls ~/rrbtd6-minipc/requests 2>/dev/null | wc -l')" -gt 0 ] || ps -ef | grep -a 'minipc_ab.sh' | grep -qv grep; do sleep 60; done; }
# Builds hold different branches ("<hash> = pubsync + <branches>" in bin/<hash>.src). The steady run is the newest pubsync-alone build,
# compared with the last pubsync-alone result on the same data; a build with branches is compared with the newest pubsync-alone result
# and the loss report names its branches. Different data folders never meet (the data is part of the results folder name).
while :; do
  idle
  if [ -n "$WATCH_TEST" ]; then pub=$WATCH_TEST; any=$WATCH_TEST
  elif [ -n "$WATCH_PIN" ]; then pub=$WATCH_PIN; any=$WATCH_PIN
  else
  pub=$($MAC 'cd ~/rrbtd6-train/bin 2>/dev/null; for f in $(ls -t *.src); do head -1 $f | grep -qE "= pubsync [+] (pubsync )?[(]" && { echo $f; break; }; done' | sed 's/\.src$//')
  any=$($MAC 'ls -t ~/rrbtd6-train/bin/*.src 2>/dev/null | head -1' | xargs -r basename | sed 's/\.src$//')
  fi
  todo=""
  for c in $pub $any; do $S "test -f $RS/$c.$DATA/.done" || { todo=$c; break; }; done
  [ -n "$todo" ] || { sleep 120; continue; }
  # one cross-build at a time; only the build that runs next, so a commit replaced by a newer one is skipped
  $S "test -x ~/rrbtd6-minipc/bin/$todo" || sh tools/rec/minipc_build.sh "$todo" || { echo "watch: build of $todo failed"; sleep 300; continue; }
  line=$($MAC "head -1 ~/rrbtd6-train/bin/$todo.src")
  kind=branch; [ "$todo" = "$pub" ] && kind=pub
  branches=$(echo "$line" | sed 's/^[^=]*= pubsync + //; s/ (.*//')
  prev=$($S "cd $RS 2>/dev/null && for d in \$(ls -t); do case \$d in $todo.*) continue;; *.$DATA) [ -f \$d/.done ] && [ -f \$d/.pub ] && { echo \$d; break; };; esac; done")
  $S "mkdir -p $RS/$todo.$DATA; echo '$line' > $RS/$todo.$DATA/.src; [ $kind = pub ] && touch $RS/$todo.$DATA/.pub; true"
  sets=${WATCH_SETS:-$($S 'cd ~/rrbtd6-regress/research/dumps/recordings/pending && for d in *; do case $d in mpq_*|fullgame_hard) continue;; esac; echo "$d $(ls $d | wc -l)"; done')}
  if [ -n "${WATCH_FIRST:-}" ]; then
    first=""; rest=""
    for kv in $(echo "$sets" | tr ' ' ':'); do s=${kv%%:*}
      case " $WATCH_FIRST " in *" $s "*) ;; *) rest="$rest $kv";; esac; done
    for f in $WATCH_FIRST; do for kv in $(echo "$sets" | tr ' ' ':'); do [ "${kv%%:*}" = "$f" ] && first="$first $kv"; done; done
    sets=$(echo $first $rest | tr ' ' '\n' | tr ':' ' ')
  fi
  acc=""; n=0
  k=0
  bad=""
  try() { MINIPC_EXE=${WATCH_EXE:-/home/umbrel/rrbtd6-minipc/bin/$todo} sh tools/rec/remote_regress.sh --brief $acc 2>/tmp/minipc_watch.err > /tmp/minipc_watch.out
    got=$(grep -a '^== ' /tmp/minipc_watch.out | sed 's|.*: [0-9]*/\([0-9]*\) match|\1|' | awk '{t+=$1} END{print t+0}')
    nores=$(grep -ac '^NO RESULT' /tmp/minipc_watch.out)
    [ "$got" -ge "$want" ] && [ $((nores * 10)) -le "$want" ]; }
  run() { [ -n "$acc" ] || return 0; idle; k=$((k + 1))
    want=$($S "cd ~/rrbtd6-regress/research/dumps/recordings/pending && ls $(echo $acc | sed 's|[^ ]*|&/*.rec|g') | wc -l")
    try || { echo "watch: chunk $k short ($got/$want results), retrying"; try; } || bad="$bad $acc"
    $S "cat > $RS/$todo.$DATA/chunk$k.txt" < /tmp/minipc_watch.out
    acc=""; n=0; }
  for kv in $(echo "$sets" | tr ' ' ':'); do s=${kv%%:*}; c=${kv##*:}
    acc="$acc $s"; n=$((n + c)); [ "$n" -ge "$CHUNK" ] && run
  done
  run
  [ -z "$bad" ] || { echo "INCOMPLETE: build $todo ($kind${branches:+: $branches}) data $DATA: no complete result for sets:$bad (not marked done)"; exit 4; }
  $S "touch $RS/$todo.$DATA/.done"
  # 3. the alarm: DIFF names now that were not in the previous finished build's files
  if [ -n "$prev" ]; then
    $S "cd $RS && cat $todo.$DATA/*.txt | grep -a '^\(DIFF\|NO RESULT\)' | sort -u > /tmp/w_new.txt; cat $prev/*.txt | grep -a '^\(DIFF\|NO RESULT\)' | sort -u > /tmp/w_old.txt; comm -23 /tmp/w_new.txt /tmp/w_old.txt" > /tmp/minipc_watch.loss
    if [ -s /tmp/minipc_watch.loss ]; then echo "LOSS: build $todo ($kind${branches:+: $branches}) data $DATA vs pubsync-alone $prev: $(wc -l < /tmp/minipc_watch.loss) recordings newly differ"; cat /tmp/minipc_watch.loss; exit 3; fi
  fi
  echo "watch: build $todo (data $DATA) run${prev:+, nothing newly differs vs $prev}"
  [ -n "$WATCH_TEST" ] && exit 0
done
