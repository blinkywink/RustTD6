#!/bin/sh
# Re-record a list of scenarios on the PC in pieces, each its own pc_game.sh call (so builds and co-op matches get
# their turn between two), and put each finished recording on the Mac in the sets it belongs to.
#   sh tools/rec/rerecord_chain.sh <list> [piece size, default 25]        (run in the background; goes on by itself)
# <list>: "<scenario under tools/mod/scenarios> <set,set,...> [anything]" per line, "#" comments
#   (tools/rec/lists/stale_58_2.txt). Scenarios are read from the main checkout (RRBTD6_SCEN).
# Per recording, once it ends "# end ok" (or victory / defeat, the game's own endings): copied to every set on the Mac; an old file there is first moved to
# pending/_parked/<set>/<name>.rec (an earlier park is kept: a second one goes to <name>.<time>.rec); the PC copy
# is deleted only after the Mac has it at the same size. A recording that didn't end ok stays on the PC in
# research/dumps/recordings/_failed/ and is listed in the log.
# Log: $LOG (default research/dumps/recordings/rerecord_chain.log), one line per piece and per failed recording.
# Stop: touch $STOP (default research/dumps/recordings/rerecord_chain.stop): the chain ends before the next piece.
# Resume: done names are kept in $LOG.done; a second run skips them.
cd "$(dirname "$0")/../.."
# (Run from a checkout only: a copy elsewhere would find no recorder scripts, and every piece would fail.)
[ -f tools/mod/record.sh ] || { echo "rerecord_chain: $(pwd) is not a checkout (no tools/mod/record.sh)"; exit 2; }
LIST=$1; N=${2:-25}
[ -f "$LIST" ] || { echo "usage: sh tools/rec/rerecord_chain.sh <list> [piece size]"; exit 2; }
SCEN=${RRBTD6_SCEN:-C:/Users/Admin/Desktop/rrbtd6/tools/mod/scenarios}
REC=research/dumps/recordings
LOG=${LOG:-$REC/rerecord_chain.log}; STOP=${STOP:-$REC/rerecord_chain.stop}; DONE="$LOG.done"
M="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"; MN="ssh -n -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
P='~/rrbtd6-train/research/dumps/recordings/pending'
mkdir -p "$REC/_failed"; touch "$DONE"
log() { echo "$(date '+%m-%d %H:%M:%S') $*" >> "$LOG"; }
# What is left: "<scenario path> <sets>" lines, done ones out, and those that match on the newest build by now
# (the latest row per set and name in the Mac's ~/failure_board/history.tsv is MATCH in every set).
hist=$(mktemp); $MN "cat ~/failure_board/history.tsv" > "$hist" || : > "$hist"
matched=$(python - "$LIST" "$hist" <<'PY'
import os, sys
last = {}
for l in open(sys.argv[2], encoding="utf-8", errors="replace"):
    f = l.rstrip("\n").split("\t")
    if len(f) < 5 or not f[3].isdigit(): continue
    k = (f[0], f[1])
    if k not in last or int(f[3]) >= last[k][0]: last[k] = (int(f[3]), f[4].split()[0] if f[4].split() else "")
for l in open(sys.argv[1], encoding="utf-8"):
    w = l.split()
    if len(w) < 2 or l.startswith("#"): continue
    n = os.path.basename(w[0])[:-5]
    if all(last.get((s, n), (0, ""))[1] == "MATCH" for s in w[1].split(",")): print(n)
PY
)
rm -f "$hist"
todo=$(mktemp); grep -v '^#' "$LIST" | awk 'NF>=2{print $1, $2}' | while read -r sc sets; do
  n=$(basename "$sc" .json); grep -qx "$n" "$DONE" && continue
  echo "$matched" | grep -qx "$n" && continue
  echo "$sc $sets"; done > "$todo"
log "left out, matching on the newest build: $(echo "$matched" | grep -c .)"
log "start: $(wc -l < "$todo" | tr -d ' ') to record from $LIST, pieces of $N"
piece=0; total=$(wc -l < "$todo" | tr -d ' '); okall=0; badall=0
# (Pieces of about $PIECE_SECONDS (default 900) of recording: after each piece the size follows the measured time per
# recording. Recordings go ahead of builds (PC_SLOT_FIRST=1) except every 3rd piece, so waiting builds get their turn.
# $STATUS, if set: one line after each piece, "time name: done/total, failed, minutes per recording".)
while [ -s "$todo" ]; do
  [ -f "$STOP" ] && { log "stop file found: stopping, $(wc -l < "$todo" | tr -d ' ') left"; break; }
  piece=$((piece+1)); head -n "$N" "$todo" > "$todo.p"; tail -n +"$((N+1))" "$todo" > "$todo.r"; mv "$todo.r" "$todo"
  # (A scenario without a seed gets the old recording's "# seed", so the re-record has the same setup and seed.)
  mkdir -p "$REC/_chain_scen"; files=""
  while read -r sc sets; do
    n=$(basename "$sc" .json); s1=${sets%%,*}
    if grep -q '"seed"' "$SCEN/$sc"; then files="$files $SCEN/$sc"; continue; fi
    seed=$($MN "f=$P/$s1/$n.rec; [ -e \$f ] && { gzip -dc < \$f 2>/dev/null || cat \$f; } | head -c 4000 | sed -n 's/^# seed //p' | head -1")
    if [ -n "$seed" ]; then
      python -c "import json,sys; s=json.load(open(sys.argv[1])); s['seed']=int(sys.argv[2]); json.dump(s,open(sys.argv[3],'w'))" "$SCEN/$sc" "$seed" "$REC/_chain_scen/$n.json"
      files="$files $REC/_chain_scen/$n.json"
    else files="$files $SCEN/$sc"; fi
  done < "$todo.p"
  # (Top-level names the batch would overwrite: parked first, as record.sh copies to <name>.rec.)
  while read -r sc sets; do n=$(basename "$sc" .json); [ -f "$REC/$n.rec" ] && mv "$REC/$n.rec" "$REC/_failed/$n.before_chain.rec"; done < "$todo.p"
  # (CHAIN_NORMAL_PLACE=1: every piece takes a normal place in the line, so waiting builds go between two pieces.)
  t0=$(date +%s); first=1; [ $((piece % 3)) = 0 ] && first=; [ "${CHAIN_NORMAL_PLACE:-}" = 1 ] && first=
  # (The first piece installs this checkout's SimRecorder, inside its pc_game call.)
  if [ $piece = 1 ] && [ -z "$CHAIN_NO_BUILD" ]; then
    PC_SLOT_FIRST=$first RECORD_BATCH=1 RECORD_SPEED=${RECORD_SPEED:-10} sh C:/Users/Admin/pc_game.sh sh -c "sh tools/mod/build.sh 2>&1 | tail -1 && sh tools/mod/record.sh $files" > "$todo.out" 2>&1
  else
    PC_SLOT_FIRST=$first RECORD_BATCH=1 RECORD_SPEED=${RECORD_SPEED:-10} sh C:/Users/Admin/pc_game.sh sh tools/mod/record.sh $files > "$todo.out" 2>&1
  fi
  r=$?
  ok=0; bad=0
  while read -r sc sets; do
    n=$(basename "$sc" .json); f="$REC/$n.rec"
    if [ ! -f "$f" ] || ! tail -c 2000 "$f" | grep -qE '^# end (ok|victory|defeat)'; then
      bad=$((bad+1)); [ -f "$f" ] && mv "$f" "$REC/_failed/"; log "  failed $n ($(tail -c 300 "$f" 2>/dev/null | grep '^# end' | tail -1))"; continue
    fi
    sz=$(stat -c %s "$f"); all=1
    for s in $(echo "$sets" | tr ',' ' '); do
      # (Under a temporary name until the size matches, so the Mac's catchup.py never reads half a file; the old
      # recording is parked only then, and the new one renamed into place.)
      tmpn=".$n.rec.part"
      $MN "mkdir -p $P/$s $P/_parked/$s" && $M "cat > $P/$s/$tmpn" < "$f" && [ "$($MN "stat -f %z $P/$s/$tmpn")" = "$sz" ] \
        && $MN "if [ -e $P/$s/$n.rec ]; then if [ -e $P/_parked/$s/$n.rec ]; then mv $P/$s/$n.rec $P/_parked/$s/$n.\$(date +%H%M%S).rec; else mv $P/$s/$n.rec $P/_parked/$s/$n.rec; fi; fi; mv $P/$s/$tmpn $P/$s/$n.rec" \
        || { all=0; $MN "rm -f $P/$s/$tmpn"; }
      # (Its shot pictures and .fx file go along, the same way; an older one is replaced.)
      for x in "$REC/$n.fx" "$REC/${n}_"*.png; do
        [ -f "$x" ] || continue
        b=$(basename "$x"); xs=$(stat -c %s "$x")
        $M "cat > $P/$s/.$b.part" < "$x" && [ "$($MN "stat -f %z $P/$s/.$b.part")" = "$xs" ] && $MN "mv $P/$s/.$b.part $P/$s/$b" \
          || { all=0; $MN "rm -f $P/$s/.$b.part"; }
      done
    done
    if [ $all = 1 ]; then rm -f "$f" "$REC/$n.fx" "$REC/${n}_"*.png; echo "$n" >> "$DONE"; ok=$((ok+1)); else bad=$((bad+1)); log "  copy failed $n (kept on the PC)"; fi
  done < "$todo.p"
  log "piece $piece: $ok ok, $bad failed, $(( $(date +%s) - t0 )) s, pc_game exit $r, $(wc -l < "$todo" | tr -d ' ') left"
  # (The time the game really ran, from pc_game's start and end lines, not the wait in the queue.)
  a=$(sed -n 's/^pc_game: \([0-9:]*\) starts.*/\1/p' "$todo.out" | head -1); b=$(sed -n 's/^pc_game: \([0-9:]*\) done.*/\1/p' "$todo.out" | tail -1)
  secs=0; [ -n "$a" ] && [ -n "$b" ] && secs=$(( ( $(date -d "$b" +%s) - $(date -d "$a" +%s) + 86400 ) % 86400 ))
  okall=$((okall+ok)); badall=$((badall+bad)); per=-
  if [ $ok -gt 0 ] && [ $secs -gt 0 ]; then
    per=$(awk -v s=$secs -v n=$ok 'BEGIN{printf "%.2f", s/n/60}')
    N=$(( ${PIECE_SECONDS:-900} * ok / secs )); [ $N -lt 4 ] && N=4; [ $N -gt 60 ] && N=60
  fi
  [ -z "$STATUS" ] || echo "$(date '+%m-%d %H:%M') ${NAME:-$(basename "$LIST" .txt)}: $okall/$total done, $badall failed, $per min per recording (piece $piece: $secs s for $ok), next pieces of $N" > "$STATUS"
  # (A whole piece failed: one cause for all of them (2026-12-23: exit 127, a copy of this script run from another folder
  # found no tools/mod/record.sh), so stop instead of failing the next pieces the same way. The piece goes back on the list
  # and its output is kept beside the log; exit 4 tells the caller.)
  if [ $ok = 0 ] && [ $bad -gt 0 ]; then
    cp "$todo.out" "$LOG.piece$piece.out" 2>/dev/null
    log "STOP: the whole piece failed (pc_game exit $r), output in $LOG.piece$piece.out: $(grep -v '^ *$' "$todo.out" | tail -3 | tr '\n' ' ' | cut -c1-300)"
    cat "$todo.p" "$todo" > "$todo.r"; mv "$todo.r" "$todo"; whole=1; break
  fi
  # (pc_game.sh refused, e.g. recording on hold: stop, nothing more would record.)
  if grep -q 'pc_game: NOT started' "$todo.out"; then log "pc_game refused: $(grep 'pc_game: NOT started' "$todo.out" | head -1)"; cat "$todo.p" "$todo" > "$todo.r"; mv "$todo.r" "$todo"; break; fi
  # (The owner's profile: pc_game must report it unchanged, and the last launch must show the lock in place.)
  ML="/c/Program Files (x86)/Steam/steamapps/common/BloonsTD6/MelonLoader/Latest.log"
  lk="$(grep -h 'profile lock: nothing hooked before the start\|profile lock self-test ok\|profile lock at exit' "$ML" 2>/dev/null | sed 's/^\[[^]]*\] //' | tr -d '\r' | tr '\n' ';')"
  log "  lock: $lk"
  if ! grep -q 'pc_game: profile unchanged' "$todo.out" || ! grep -q 'profile lock self-test ok' "$ML" || ! grep -q 'nothing hooked before the start' "$ML"; then
    log "STOP: the profile or the lock isn't as it must be: $(grep 'pc_game: profile' "$todo.out" | head -2 | tr '\n' ' ')"; break
  fi
done
log "end: $(wc -l < "$DONE" | tr -d ' ') done in all"
rm -f "$todo" "$todo.p" "$todo.out"
[ -z "$whole" ] || exit 4
