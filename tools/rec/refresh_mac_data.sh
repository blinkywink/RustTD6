#!/bin/bash
# Bring the replays' game data on the Mac up to a pubsync commit's export, in one command (run on the PC):
#   bash tools/rec/refresh_mac_data.sh <hash>
# 1. the hash's setup from nothing on the PC (tools/shared_export.py's scratch folder, reused when there);
# 2. ~/rrbtd6-data/<step>_test on the Mac: a clone of the current folder, with game.json, game_mk_all.json,
#    every mk/<masks>.json the replays use and the other game/ and maps/ json replaced (big files compressed);
# 3. checks: no field lost against the current folder, and nothing newly differs in _zz_mix1 and _zz_wide
#    with the same build on both;
# 4. only then: renamed to <step>, `current` points at it, copied to the mini PC.
# A failed check leaves <step>_test (nothing else changes) and says what differs. Run again to resume.
# Heavy PC work goes into the build line in small pieces, so builds get in between. No folder is deleted.
#   NO_SWITCH=1   stop after the checks
set -euo pipefail
[ $# -eq 1 ] || { sed -n '2,14p' "$0"; exit 2; }
CO=$(cd "$(dirname "$0")/../.." && pwd); cd "$CO"
w() { cygpath -m "$1"; }
HASH=$(git rev-parse --short=9 "$1^{commit}")
HOST=evan@10.1.10.221; KEY=$HOME/.ssh/verity_mac
mac() { ssh -o BatchMode=yes -i "$KEY" "$HOST" "$@"; }
slot() { env PC_SLOT_QUEUE=/c/Users/Admin/.pc_slot_queue PC_SLOT_RUN=/c/Users/Admin/pc_slot_run.sh sh /c/Users/Admin/pc_slot.sh "$@"; }
KEEP_FREE=${KEEP_FREE:-30}
free_gb() { mac "df -g \$HOME | awk 'NR==2{print \$4}'" < /dev/null; }
# Short of room: recordings not yet compressed are (lossless; never the exam's), then it waits up to an hour for
# the builds on the Mac to give room back, and stops. (df rounds down: 30 means 30 GB or more.)
space() {
  local f i
  f=$(free_gb); [ "$f" -ge "$KEEP_FREE" ] && return
  echo "the Mac is short of room: compressing new recordings"
  mac 'find ~/rrbtd6-regress/research/dumps/recordings -name "*.rec" -size +5M -not -path "*exam*" -mmin +30 -flags -nocompressed -print0 |
    xargs -0 python3 -I ~/apfs_compress.py | grep -a "done:" | tail -3' < /dev/null
  for i in $(seq 30); do
    f=$(free_gb); [ "$f" -ge "$KEEP_FREE" ] && return
    echo "$f GB free on the Mac: waiting"; sleep 120
  done
  echo "the Mac has $f GB free; it must stay above $KEEP_FREE"; exit 1
}

export HASH
STAGE=$HOME/rrbtd6-update-test/export/$HASH
[ -f "$STAGE/setup.done" ] || slot python -X utf8 -I "$(w "$CO/tools/shared_export.py")" --rev "$HASH"
[ -f "$STAGE/local_extracted/game/game_mk_all.json" ] || { echo "no finished setup in $STAGE"; exit 1; }
WORK=$STAGE/mac-data; mkdir -p "$WORK"; touch "$WORK/sent"
GD=$(python -I -c 'import sys; sys.path.insert(0, sys.argv[1]); import extract_all as e; print(e.STEP_VERSIONS["game_data"])' "$(w "$STAGE/tools")" | tr -d '\r')
[ -n "$GD" ] || { echo "no game_data step number"; exit 1; }

space
BASE=$(mac 'basename "$(readlink ~/rrbtd6-data/current)"')
[ "$BASE" != "$GD" ] || { echo "current is already $GD"; exit 0; }
NAME=${GD}_test
echo "data $NAME from $BASE and $HASH"
mac "cd ~/rrbtd6-data && { [ -d $NAME ] || cp -cRp $BASE $NAME; } && rm -f $NAME/README && echo '$NAME: $BASE with the game files of $HASH (tools/rec/refresh_mac_data.sh), $(date +%F)' > $NAME/README"

# The knowledge subsets the replays read: those the current folder and the shared PC data hold.
masks=$({ mac "ls ~/rrbtd6-data/$BASE/game/mk"; ls "$HOME/Desktop/rrbtd6/local_extracted/game/mk" 2>/dev/null || true; } |
  sed -n 's/\.json$//p' | sort -u | tr _ ,)
todo=()
for m in game all $masks; do grep -qx "$m" "$WORK/sent" || todo+=("$m"); done
echo "${#todo[@]} game files to build and send"
while [ ${#todo[@]} -gt 0 ]; do
  batch=("${todo[@]:0:10}"); todo=("${todo[@]:10}")
  # (game first, alone: it makes the exporter's inputs, which the later batches reuse.)
  [ "${batch[0]}" != game ] || { todo=("${batch[@]:1}" ${todo[@]+"${todo[@]}"}); batch=(game); }
  SSH_KEY=$(w "$KEY") slot python -X utf8 -I "$(w "$STAGE/tools/rec/mk_subset.py")" fresh "$(w "$STAGE/local_extracted")" \
    "$(w "$WORK")" "${batch[@]}" --jobs 2 --send "$HOST:rrbtd6-data/$NAME"
  files=""
  for m in "${batch[@]}"; do
    case $m in game) f=game.json;; all) f=game_mk_all.json;; *) f=mk/$(echo "$m" | tr , _).json;; esac
    files="$files rrbtd6-data/$NAME/game/$f"
  done
  mac "python3 -I ~/apfs_compress.py $files | tail -1"
  printf '%s\n' "${batch[@]}" >> "$WORK/sent"
  space
done

# The other json replays read: what setup makes under game/ and maps/, only where it differs.
(cd "$STAGE/local_extracted" && { find game -maxdepth 1 -name '*.json' ! -name 'game.json' ! -name 'game_mk*'; find maps -name '*.json'; } |
  sort | tr '\n' '\0' | xargs -0 md5sum | sed 's/ [ *]/ /' | tr -d '\\') > "$WORK/pc.md5"
awk '{print $2}' "$WORK/pc.md5" | mac "cd ~/rrbtd6-data/$NAME && while read -r f; do [ -f \"\$f\" ] && echo \"\$(md5 -q \"\$f\") \$f\"; done" > "$WORK/mac.md5" || true
awk 'NR==FNR{seen[$0]=1; next} !seen[$0]{print $2}' "$WORK/mac.md5" "$WORK/pc.md5" > "$WORK/others"
echo "$(wc -l < "$WORK/others") other files differ"
if [ -s "$WORK/others" ]; then
  tar -C "$STAGE/local_extracted" -czf - -T "$WORK/others" | mac "cd ~/rrbtd6-data/$NAME && tar -xzf -"
  mac "cd ~/rrbtd6-data/$NAME && for f in $(tr '\n' ' ' < "$WORK/others"); do [ \$(stat -f %z \$f) -lt 1000000 ] || python3 -I ~/apfs_compress.py \$f | tail -1; done"
fi
space

echo "== fields against $BASE"
mac "cd ~/rrbtd6-data && python3 -I - $BASE $NAME" < tools/rec/fields_lost.py || { echo "fields lost: $NAME is left as it is"; exit 1; }

echo "== mix and wide on $BASE and on $NAME"
# The newest build of pubsync alone on the Mac.
E=$(mac 'cd ~/rrbtd6-train/bin; for f in $(ls -t *.src); do head -1 $f | grep -qE "= pubsync [+] (pubsync )?[(]" && [ -x ${f%.src} ] && { echo ${f%.src}; break; }; done; true')
[ -n "$E" ] || { echo "no pubsync build on the Mac: sh tools/rec/train.sh build pubsync"; exit 1; }
for d in $BASE $NAME; do
  [ -s "$WORK/run_${E}_$d.txt" ] && grep -q "_zz_wide: .* match" "$WORK/run_${E}_$d.txt" ||
    TRAIN_EXE=$E TRAIN_DATA=$d sh tools/rec/train.sh run -- --brief _zz_mix1 _zz_wide > "$WORK/run_${E}_$d.txt" 2>&1 || true
  echo "$d, build $E: $(grep -E '^== _zz' "$WORK/run_${E}_$d.txt" | tr '\n' ' ')"
  if grep -qE 'Killed|exit [0-9]+:|NO RESULT' "$WORK/run_${E}_$d.txt" || [ "$(grep -cE '^== _zz_(mix1|wide): .*match' "$WORK/run_${E}_$d.txt")" -ne 2 ]; then
    echo "a run did not finish cleanly: $WORK/run_${E}_$d.txt"; mv "$WORK/run_${E}_$d.txt" "$WORK/run_${E}_$d.failed"; exit 1
  fi
done
differ() { grep -oE '^DIFF [^ ]+' "$1" | awk '{print $2}' | sort -u; }
differ "$WORK/run_${E}_$BASE.txt" > "$WORK/before"; differ "$WORK/run_${E}_$NAME.txt" > "$WORK/after"
lost=$(comm -13 "$WORK/before" "$WORK/after"); gained=$(comm -23 "$WORK/before" "$WORK/after")
echo "newly match: $(echo $gained)"
if [ -n "$lost" ]; then echo "NEWLY DIFFER on $NAME (not made the default): $(echo $lost)"; exit 1; fi
echo "nothing newly differs"
[ -z "${NO_SWITCH:-}" ] || exit 0

# `current` is how train.sh, catchup.py, the failure board and the mini PC's loop find the data.
mac "cd ~/rrbtd6-data && [ ! -e $GD ] && mv $NAME $GD && ln -sfn \$HOME/rrbtd6-data/$GD current && readlink current"
sh tools/rec/minipc_data.sh "$GD" || echo "NOT on the mini PC yet: sh tools/rec/minipc_data.sh $GD"
echo "current data is $GD (was $BASE, kept). Tell the sim sessions: replays now read data $GD ($HASH)."
