#!/bin/bash
# Unattended loop for the mini PC (needs nobody at the wheel; run it with nohup on this PC):
#   nohup bash tools/rec/minipc_loop.sh > ~/minipc_loop.log 2>&1 &
# Takes the newest pure-pubsync build of the Mac's ~/rrbtd6-train/bin and the Mac's current data itself (builds / copies them when
# new), and replays in chunks of 60, results into the Mac's ~/failure_board/history.tsv:
#   A. recordings the box has that no pure-pubsync build ever ran, from the END of the never-run list (the Mac's catchup.py takes
#      them from the start)
#   B. per new build: the recordings the box has that still differ on the board (table.tsv), from the end
# Before every chunk it waits while a session's request exists (TRAIN_HOST=mini / minipc_ab.sh: a ticket younger than 3 h in
# ~/rrbtd6-minipc/requests), so a request waits for at most one chunk. 2 jobs nice 19 beside a soak player, 3 otherwise.
cd "$(dirname "$0")/../.."
M="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"; S="ssh -o BatchMode=yes umbrel@10.1.10.222"
BP=/home/umbrel/rrbtd6-regress/research/dumps/recordings/pending; MP=/Users/evan/rrbtd6-regress/research/dumps/recordings/pending
W=${LOOP_DIR:-$HOME/.minipc_loop}; mkdir -p $W
while :; do
  E=$($M 'cd ~/rrbtd6-train/bin; for f in $(ls -t *.src); do head -1 $f | grep -qE "= pubsync [+] (pubsync )?[(]" && { echo ${f%.src}; break; }; done')
  D=$(basename "$($M 'readlink ~/rrbtd6-data/current')")
  [ -n "$E" ] && [ -n "$D" ] || { sleep 300; continue; }
  sh tools/rec/minipc_data.sh $D >> $W/log 2>&1 || { echo "data $D failed"; sleep 600; continue; }
  h=$(sh tools/rec/minipc_build.sh $E 2>>$W/log | tail -1)
  [ -n "$h" ] || { echo "build $E failed"; sleep 600; continue; }
  # A: never run
  $M 'rm -f ~/box_nr.list; python3 ~/failure_board.py --notrun-list ~/box_nr.list >/dev/null; cat ~/box_nr.list' | sed "s|^$MP|$BP|" | tac > $W/nr.all
  $S 'while read p; do [ -f "$p" ] && echo "$p"; done' < $W/nr.all > $W/nr.box
  # B: differing on the board, not yet done on this build
  sh tools/rec/failure_board.sh > /dev/null 2>&1
  awk -F'\t' 'NR>1 && $10!=""{print "'$BP'/" $10}' /c/Users/Admin/Desktop/rrbtd6/research/dumps/wip/failure_board/table.tsv | sort -u | tac > $W/df.all
  touch $W/done.$E.$D
  $S 'while read p; do [ -f "$p" ] && echo "$p"; done' < $W/df.all | grep -vxFf $W/done.$E.$D > $W/df.box
  work=""; [ -s $W/nr.box ] && work=nr; [ -s $W/df.box ] && work="$work df"
  [ -n "$work" ] || { sleep 900; continue; }
  for kind in $work; do
    while [ -s $W/$kind.box ]; do
      # a newer build or data folder: start the round over with it
      E2=$($M 'cd ~/rrbtd6-train/bin; for f in $(ls -t *.src); do head -1 $f | grep -qE "= pubsync [+] (pubsync )?[(]" && { echo ${f%.src}; break; }; done'); D2=$(basename "$($M 'readlink ~/rrbtd6-data/current')")
      if [ -n "$E2" ] && [ -n "$D2" ] && { [ "$E2" != "$E" ] || [ "$D2" != "$D" ]; }; then echo "$(date +%H:%M) new build/data $E2@$D2"; break 2; fi
      # a session's request goes first
      while [ "$($S 'find ~/rrbtd6-minipc/requests -type f -mmin -180 2>/dev/null | wc -l')" -gt 0 ]; do sleep 60; done
      head -60 $W/$kind.box > $W/now; tail -n +61 $W/$kind.box > $W/rest; mv $W/rest $W/$kind.box
      scp -q $W/now umbrel@10.1.10.222:~/loop_now; scp -q tools/rec/minipc_loop_run.sh umbrel@10.1.10.222:~/loop_run.sh
      $S "EXE=\$(readlink -f ~/rrbtd6-minipc/bin/$h); if docker ps --format {{.Names}} | grep -e soak -e probe | grep -qv relay; then C=2; J=2; N=19; else C=4; J=4; N=10; fi; flock ~/.minipc.lock docker run --rm -i --cpus=\$C --memory=6g --user \$(id -u):\$(id -g) -v ~/loop_now:/loop_now:ro -v ~/loop_run.sh:/loop_run.sh:ro -v ~/rrbtd6-regress:\$HOME/rrbtd6-regress -v \$(dirname \$EXE):\$(dirname \$EXE):ro -e HOME=/tmp -e RUST_MIN_STACK=268435456 -e RRBTD6_REC_DATA=\$HOME/rrbtd6-regress/data/$D -w \$HOME/rrbtd6-regress rrbtd6-soak nice -n \$N bash /loop_run.sh \$EXE \$J < ~/loop_now" > $W/res.txt 2>>$W/log
      sed "s|^$BP|$MP|" $W/res.txt > $W/res.mac
      n=$(grep -c . $W/res.mac)
      if [ "$n" -gt 0 ]; then
        $M 'mkdir -p ~/box_ing && cat > ~/box_ing/res.'$(date +%s) < $W/res.mac
        $M "python3 ~/failure_board.py --ingest ~/box_ing --build $E" >> $W/log 2>&1
        $M 'mkdir -p ~/box_ing_done && mv ~/box_ing/res.* ~/box_ing_done/'
      fi
      cat $W/now >> $W/done.$E.$D
      echo "$(date +%H:%M) $kind $E@$D: $n results, left $(wc -l < $W/$kind.box)"
    done
  done
done
