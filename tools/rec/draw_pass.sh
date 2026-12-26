#!/bin/sh
# One pass over recordings: each is replayed with RRBTD6_RNG_LOG; a recording that matches is
# skipped, one that differs gets one line from detail_diff.py --brief (the first draw made at the
# wrong frame or with the wrong value, the clone's caller and the tower whose turn it was), the
# owner of that tower (docs/dev/WORKING_FAST.md "Who owns what") and its first difference.
# Run on the Mac (bash, from the repo):
#   sh tools/rec/draw_pass.sh <exe> <out.txt> [set ...]      (no sets: every set in pending/)
# RRBTD6_JOBS: parallel replays (4).
EXE=$1; OUT=$2; shift 2
[ -x "$EXE" ] && [ -n "$OUT" ] || { echo "usage: sh tools/rec/draw_pass.sh <exe> <out.txt> [set ...]"; exit 2; }
ROOT=${RRBTD6_ROOT:-$(cd "$(dirname "$0")/../.." && pwd)}
DD=${DETAIL_DIFF:-$ROOT/tools/rec/detail_diff.py}
PEND="$ROOT/research/dumps/recordings/pending"
WORK=$(mktemp -d)
# DRAW_LIST=<file>: only these, one "set/name.rec [board owner]" per line (failure board table.tsv's
# real and owner columns); the board owner stands in where no tower can be named ("board:<owner>").
if [ -n "$DRAW_LIST" ]; then
  while read -r r o; do [ -f "$PEND/$r" ] && echo "${r%%/*} $PEND/$r"; [ -n "$o" ] && echo "${r%%/*}/$(basename "$r" .rec) $o" >> "$WORK/board"; done < "$DRAW_LIST" > "$WORK/list"
else
[ $# -gt 0 ] || set -- $(ls "$PEND")
for s in "$@"; do
  for f in "$PEND/$s"/*.rec; do [ -f "$f" ] && echo "$s $f"; done
done > "$WORK/list"
fi
touch "$WORK/board"
echo "== $(wc -l < "$WORK/list" | tr -d ' ') recordings" >&2
cat > "$WORK/one.sh" <<'X'
s=$1; f=$2; EXE=$3; WORK=$4; ROOT=$5; DD=$6
n=$(basename "$f" .rec); d="$WORK/$s.$n"
gzip -dc < "$f" > "$d.rec" 2>/dev/null || cp "$f" "$d.rec"
(cd "$ROOT/renderer" && RRBTD6_RNG_LOG=1 RUST_MIN_STACK=268435456 RRBTD6_REC="$d.rec" "$EXE" compare_recording --ignored --nocapture 2>&1 | grep -E '^RNG |^MATCH|first .*difference' > "$d.log")
if grep -q '^MATCH' "$d.log"; then rm -f "$d.rec" "$d.log"; exit 0; fi
line=$(python3 "$DD" "$d.rec" "$d.log" --from 0 --to 99999 --brief 2>&1 | head -1)
tower=$(echo "$line" | sed -nE 's/^draw: .* t[0-9]+:([A-Za-z]+).*/\1/p' | head -1)
# (The clone's tower is the one at fault only when the clone draws before the game (or one the game
# doesn't): when the game draws first, the clone misses a game draw whose caller the plain
# recording doesn't name: "game-first".)
g=$(echo "$line" | sed -nE 's/^draw: #[0-9]+ game +([0-9]+) .*/\1/p'); c=$(echo "$line" | sed -nE 's/.* clone +([0-9]+) [0-9.]+ @.*/\1/p')
kind=values
if [ -n "$g" ] && [ -n "$c" ] && [ "$c" -gt "$g" ]; then kind=game-first; tower=-; elif [ -n "$g" ] && [ -n "$c" ] && [ "$c" -lt "$g" ]; then kind=clone-first; fi
case "$line" in *"clone -"*) kind=game-only; tower=- ;; "draws: none recorded"*) kind=no-draws; tower=- ;; draws:*) kind=draws-agree; tower=- ;; esac
echo "$s/$n | ${tower:--} | $kind | $line" > "$d.line"
rm -f "$d.rec" "$d.log"
X
cat "$WORK/list" | while read -r s f; do printf '%s\n%s\n' "$s" "$f"; done | xargs -P "${RRBTD6_JOBS:-4}" -n 2 sh -c 'sh "$0" "$1" "$2" "'"$EXE"'" "'"$WORK"'" "'"$ROOT"'" "'"$DD"'"' "$WORK/one.sh"
# Owners by tower (WORKING_FAST.md, 2026-12-22).
owner() {
  case "$1" in
    Druid|Skywarden|IceMonkey|Mermonkey|Silas) echo sim-knowledge ;;
    MonkeyAce|HeliPilot|EngineerMonkey|Desperado|SniperMonkey) echo sim-types ;;
    Bloonscrapper|BoomerangMonkey|BombShooter|MortarMonkey|DartlingGunner|NinjaMonkey) echo sim-modes ;;
    SuperMonkey|WizardMonkey|Alchemist|TackShooter|GlueGunner|DartMonkey) echo sim-combo2 ;;
    BeastHandler|MonkeyVillage|MonkeySub|MonkeyBuccaneer) echo sim-heroes-maps ;;
    Etienne) echo recorder ;;
    SpikeFactory|BananaFarm) echo sim-bosses ;;
    -) echo unknown ;;
    *) echo sim-heroes-maps ;;
  esac
}
cat "$WORK"/*.line 2>/dev/null | while IFS='|' read -r name tower kind rest; do
  t=$(echo "$tower" | tr -d ' ')
  o=$(owner "$t")
  if [ "$o" = unknown ]; then bo=$(awk -v n="$(echo "$name" | tr -d ' ')" '$1==n{print $2; exit}' "$WORK/board"); [ -n "$bo" ] && o="board:$bo"; fi
  echo "$o |$name|$tower|$kind|$rest"
done | sort > "$OUT"
echo "== $(wc -l < "$OUT" | tr -d ' ') differ; by owner:" >&2
cut -d'|' -f1 "$OUT" | sort | uniq -c >&2
rm -rf "$WORK"
