#!/bin/bash
# Compare recordings against the clone; one line per non-matching recording, then a total.
#
#   sh tools/rec/compare.sh wizard sub          # research/dumps/recordings/pending/<set>/*.rec
#   sh tools/rec/compare.sh --root dart boomerang   # research/dumps/recordings/<prefix>_*.rec
#   sh tools/rec/compare.sh --one pending/wizard/wizard_005.rec   # one recording, full report
#   sh tools/rec/compare.sh --brief wizard sub  # names only: "DIFF <recording>" (no details)
#   RRBTD6_BASELINE=old.txt sh tools/rec/compare.sh wizard   # then only what changed vs an earlier
#       run's saved output: "newly differ" / "newly match" (recordings of this run only)
#
# Builds the test with -j 4 (Mac: 10; RRBTD6_BUILD_JOBS), no debug info and 16 codegen units in target/check-lite (sets: once,
# then the recordings run RRBTD6_JOBS at a time, default 12): the
# default profile (thin LTO, 1 codegen unit) runs Windows out of commit memory when other big
# apps are open ("memory allocation ... failed" / STATUS_STACK_BUFFER_OVERRUN).
set -u
# (One block, so bash reads all of it before it starts: on the Mac another branch's build puts its own compare.sh here in the
# middle of a run, and bash went on reading the new file at the old place, 2026-12-26.)
{
cd "$(dirname "$0")/../../renderer"
# A shared program (RRBTD6_TEST_EXE) reads this folder's data, not that of the folder it was built in.
[ -n "${RRBTD6_TEST_EXE:-}" ] && export RRBTD6_REC_DATA="${RRBTD6_REC_DATA:-$(cd .. && pwd)/local_extracted}"
# (Mod Editor mods for the btd6mod_* and save_mod_* recordings: <data>/../btd6_mods, a folder made by official_mods.py import.)
[ -z "${RRBTD6_BTD6_MODS:-}" ] && [ -n "${RRBTD6_REC_DATA:-}" ] && [ -d "$(dirname "$RRBTD6_REC_DATA")/btd6_mods" ] && export RRBTD6_BTD6_MODS="$(dirname "$RRBTD6_REC_DATA")/btd6_mods"
REC="$(cd .. && pwd)/research/dumps/recordings"
REC_W="$(cygpath -m "$REC" 2>/dev/null || echo "$REC")"
# Compiler threads (RRBTD6_BUILD_JOBS): one build runs at a time per machine (mac_slot / pc_slot).
if [ "$(uname)" = Darwin ]; then BJ=${RRBTD6_BUILD_JOBS:-10}; else BJ=${RRBTD6_BUILD_JOBS:-4}; fi
# Faster test builds (the checks' own target folder only): keep the compiler's work between builds,
# and run its front end on several threads.
. ../tools/rec/fast_test_build.sh
# RRBTD6_TEST_EXE=<test program>: use that build instead of building (tools/rec/train.sh).
run() {
  if [ -n "${RRBTD6_TEST_EXE:-}" ]; then
    RUST_MIN_STACK=268435456 RRBTD6_REC="$1" "$RRBTD6_TEST_EXE" compare_recording --ignored --nocapture 2>&1
    return
  fi
  CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 RUST_MIN_STACK=268435456 \
    RRBTD6_REC="$1" CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-../target/check-lite}" \
    cargo test -j "$BJ" -p btd6-game --bin btd6-game --release compare_recording -- --ignored --nocapture 2>&1
}
if [ "${1:-}" = "--one" ]; then
  if [ -n "${RRBTD6_GREP:-}" ]; then   # debug lines instead: RRBTD6_GREP='^DBGRATE rt 4' (flags like DBGRATE=1 from the env)
    run "$REC_W/$2" | grep -E "$RRBTD6_GREP" | head -n "${RRBTD6_GREP_MAX:-80}"
    exit 0
  fi
  run "$REC_W/$2" | grep -E "^(MATCH|DIFF|UNREAD)|^    (first|game  |clone |stats|tower |xp )|^  rt |^  rt [0-9]* clone towerpos|^RNG |^DBGWIND |^DBGAIM |^DBGBT |^  rt [0-9]* clone effects|^error|memory allocation"
  exit 0
fi
# Sets: build once, then run every recording's replay in parallel (RRBTD6_JOBS at a time,
# default 12; each is one single-threaded process), and print the results set by set.
# The game's test program, picked from cargo's build messages (see tools/rec/pick_test_exe.py).
PY=python3; python3 -c '' >/dev/null 2>&1 || PY=python
EXE="${RRBTD6_TEST_EXE:-}"
BLOG=$(mktemp)
build() {
  CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 RUST_MIN_STACK=268435456 \
    CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-../target/check-lite}" cargo test -j "$BJ" -p btd6-game --bin btd6-game --release --no-run --message-format=json 2>"$BLOG" \
    | "$PY" ../tools/rec/pick_test_exe.py
}
[ -n "$EXE" ] || EXE=$(build)
# Windows: rustc sometimes crashes reading its saved work (0xc0000409): drop it and build once more.
if [ -z "$EXE" ] && grep -qiE "0xc0000409|0xc0000005|STACK_BUFFER_OVERRUN|ACCESS_VIOLATION" "$BLOG"; then
  rm -rf "${CARGO_TARGET_DIR:-../target/check-lite}"/release/incremental/btd6_game-*
  EXE=$(build)
fi
[ -n "$EXE" ] || grep -a -A6 "^error" "$BLOG" | head -30
rm -f "$BLOG"
if [ -z "$EXE" ]; then
  echo "error: the test build failed (run with --one to see)"
  exit 1
fi
# Replays step aside for builds: everyone waits for those (the compiler got 2 of the Mac's 14 cores).
renice 10 -p $$ >/dev/null 2>&1 || true
OUTD=$(mktemp -d)
root=0
brief=0
summary=""
if [ "${1:-}" = "--brief" ]; then brief=1; shift; fi
if [ "${1:-}" = "--root" ]; then root=1; shift; fi
if [ "${1:-}" = "--brief" ]; then brief=1; shift; fi
ran="$OUTD/ran.txt"; diffs="$OUTD/diffs.txt"; : > "$ran"; : > "$diffs"
list=()
# Recordings over 200 MB packed (whole games; more_combo7/cmb3550) take 2-8 GB of memory each: four at once
# used up the PC's memory (2026-12-22). They run last, one at a time on the whole machine (BIG_LOCK).
big=()
for name in "$@"; do
  if [ $root = 1 ]; then files=("$REC"/${name}_*.rec); else files=("$REC"/pending/$name/*.rec); fi
  if [ $root = 1 ]; then huge=""; else huge=$(find -L "$REC/pending/$name" -name "*.rec" -size +200M 2>/dev/null); fi
  for f in "${files[@]}"; do
    b=$(basename "$f")
    # Effect / visual captures aren't simulation comparisons.
    case "$b" in *_fx*|*fxp*|*rot3d*|*hand_lvl*|menu_*) continue;; esac
    case "
$huge
" in *"/$b
"*) big+=("$name|${f#"$REC"/}");; *) list+=("$name|${f#"$REC"/}");; esac
  done
done
# RRBTD6_COUNT=1: print how many recordings this run would replay and stop. RRBTD6_SLICE=<a>-<b>: replay only entries a..b-1 of that
# list (whole-game recordings last), for tools/rec/minipc_pieces.sh, which cuts a long run into pieces; the sets' lines then count only
# their recordings in the slice.
if [ -n "${RRBTD6_COUNT:-}" ] || [ -n "${RRBTD6_SLICE:-}" ]; then
  all=(${list[@]+"${list[@]}"} ${big[@]+"${big[@]}"}); nl=${#list[@]}
  if [ -n "${RRBTD6_COUNT:-}" ]; then echo ${#all[@]}; rm -rf "$OUTD"; exit 0; fi
  sa=${RRBTD6_SLICE%-*}; sb=${RRBTD6_SLICE#*-}; list=(); big=()
  for ((i=sa; i<sb && i<${#all[@]}; i++)); do if [ $i -lt $nl ]; then list+=("${all[$i]}"); else big+=("${all[$i]}"); fi; done
fi
# With a shared build (RRBTD6_TEST_EXE, whose file never changes), a recording's result is kept per
# build, switches and game data, so an off/on test doesn't replay what another run already did.
# RRBTD6_NO_CACHE=1 replays everything. "NO RESULT" is never kept.
CACHE=""
if [ -n "${RRBTD6_TEST_EXE:-}" ] && [ -z "${RRBTD6_NO_CACHE:-}" ]; then
  G=$RRBTD6_REC_DATA/game
  key=$( { ls -lL "$RRBTD6_TEST_EXE" $G/*.json; ls -lLd $G/mk "$RRBTD6_REC_DATA/maps"; \
           env | grep -E '^(RRBTD6_|DBG)' | grep -vE '^RRBTD6_(TEST_EXE|BASELINE|JOBS|BUILD_JOBS|REC|GREP|GREP_MAX)=' | LC_ALL=C sort; } | cksum | tr ' ' '-')
  CACHE="$HOME/.cache/rrbtd6-compare/$(basename "$RRBTD6_TEST_EXE")-$key"; mkdir -p "$CACHE"
  find "$HOME/.cache/rrbtd6-compare" -mindepth 1 -maxdepth 1 -type d -mtime +2 -exec rm -rf {} + 2>/dev/null
fi
# A program that knows RRBTD6_REC_LIST replays a dozen recordings per start, reading the game data once
# (most of a short replay's time). Whatever a list run gives no result for (a panic, a crash) is
# replayed alone below, so its exit code and output are its own. RRBTD6_NO_BATCH=1: one per start.
BATCH=1; [ -z "${RRBTD6_NO_BATCH:-}" ] && grep -qa RRBTD6_REC_LIST "$EXE" && BATCH=${RRBTD6_BATCH:-12}
replay() {   # <jobs> <recordings per start>, the list on stdin
xargs -P "$1" -n "$2" bash -c '
  REC_W=$1; OUTD=$2; EXE=$3; CACHE=$4; shift 4
  todo=(); l="$OUTD/list.$$"
  for x in "$@"; do
    name=${x%%|*}; rel=${x#*|}; o="$OUTD/$name/${rel##*/}.out"; c="$CACHE/$name/${rel##*/}"
    [ -d "$OUTD/$name" ] || mkdir -p "$OUTD/$name"
    if [ -n "$CACHE" ] && [ -s "$c" ] && [ "$c" -nt "$REC_W/$rel" ]; then cp "$c" "$o"; else todo+=("$x"); fi
  done
  [ ${#todo[@]} -eq 0 ] && exit 0
  if [ ${#todo[@]} -gt 1 ]; then
    for x in "${todo[@]}"; do printf "%s\n" "$REC_W/${x#*|}"; done > "$l"
    RUST_MIN_STACK=268435456 RRBTD6_REC_LIST="$l" "$EXE" compare_recording --ignored --nocapture 2>&1 \
      | awk -v u="$OUTD/unread.txt" "/REC /{sub(/^.*REC /,\"\"); p=\$0; next} /^UNREAD /{print p \": \" substr(\$0,8) >> u} p!=\"\" && /^(MATCH|DIFF)/{print p \"|\" \$0; p=\"\"}" > "$l.out"
  fi
  for x in "${todo[@]}"; do
    name=${x%%|*}; rel=${x#*|}; o="$OUTD/$name/${rel##*/}.out"; c="$CACHE/$name/${rel##*/}"
    line=""; [ -s "$l.out" ] && line=$(grep -aF -m1 "$REC_W/$rel|" "$l.out")
    if [ -n "$line" ]; then printf "%s\n" "${line#*|}" > "$o"
    else
      RUST_MIN_STACK=268435456 RRBTD6_REC="$REC_W/$rel" "$EXE" compare_recording --ignored --nocapture > "$o.all" 2>&1; rc=$?
      grep -aE "^(MATCH|DIFF)|^error|memory allocation" "$o.all" | head -1 > "$o"
      grep -a "^UNREAD " "$o.all" | sed "s#^UNREAD #$rel: #" >> "$OUTD/unread.txt"
      [ -s "$o" ] || echo "$rel: exit $rc: $(grep -a -A1 panicked "$o.all" | tr "\n" " " | cut -c1-300)" >> "$OUTD/noresult.txt"
      rm -f "$o.all"
    fi
    if [ -n "$CACHE" ] && grep -qE "^(MATCH|DIFF)" "$o"; then mkdir -p "$CACHE/$name" && cp "$o" "$c.$$" && mv -f "$c.$$" "$c"; fi
  done
  rm -f "$l" "$l.out"' _ "$REC_W" "$OUTD" "$EXE" "$CACHE"
}
[ ${#list[@]} -eq 0 ] || printf '%s\n' "${list[@]}" | replay "${RRBTD6_JOBS:-12}" "$BATCH"
if [ ${#big[@]} -gt 0 ]; then
  BIG_LOCK="$HOME/.rrbtd6_big_replay"
  until mkdir "$BIG_LOCK" 2>/dev/null; do
    p=$(cat "$BIG_LOCK/pid" 2>/dev/null)
    if [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null; then rm -f "$BIG_LOCK/pid"; rmdir "$BIG_LOCK" 2>/dev/null; else sleep 5; fi
  done
  echo $$ > "$BIG_LOCK/pid"
  printf '%s\n' "${big[@]}" | replay 1 1
  rm -f "$BIG_LOCK/pid"; rmdir "$BIG_LOCK" 2>/dev/null
fi
# "# <word>" recorder lines the replay doesn't know (REC_DIAGNOSTICS in game.rs lists the harmless ones).
[ -s "$OUTD/unread.txt" ] && { echo "recorder lines the replay ignores, in $(wc -l < "$OUTD/unread.txt" | tr -d ' ') recordings:"; head -5 "$OUTD/unread.txt" | cut -c1-200; }
[ -s "$OUTD/noresult.txt" ] && { echo "no result from:"; head -20 "$OUTD/noresult.txt"; }
# The catalogue's "last result" (tools/rec/catalogue.py; on the Mac, where the recordings are).
if [ "$(uname)" = Darwin ] && [ -z "${RRBTD6_NO_RECORD:-}" ]; then
  bid=$([ -n "${RRBTD6_TEST_EXE:-}" ] && basename "$RRBTD6_TEST_EXE" || git -C .. rev-parse --short=9 HEAD 2>/dev/null)
  data=${RRBTD6_REC_DATA:-../local_extracted}; data=$(basename "$(cd "$data" 2>/dev/null && pwd -P)")
  for x in ${list[@]+"${list[@]}"} ${big[@]+"${big[@]}"}; do
    rel=${x#*|}; o="$OUTD/${x%%|*}/${rel##*/}.out"
    [ -s "$o" ] && IFS= read -r line < "$o" && case "$line" in MATCH*|DIFF*)
      line=${line//$'\t'/ }; printf '%s\t%s\t%s\t%s\t%s\n' "$rel" "${bid:-?}" "${data:-?}" "${line:0:200}" "$(date +%s)";; esac
  done >> "${RRBTD6_RESULTS:-$HOME/rrbtd6-recording-results.tsv}"
fi
for name in "$@"; do
  m=0; n=0
  for o in "$OUTD/$name"/*.out; do
    [ -e "$o" ] || continue
    line=$(cat "$o"); n=$((n+1))
    rn=$(basename "$o" .rec.out); echo "$rn" >> "$ran"
    case "$line" in
      MATCH*) m=$((m+1)); echo "$name $rn" >> "$OUTD/matched.txt";;
      "") echo "NO RESULT $rn (run with --one to see)"; echo "$rn" >> "$diffs";;
      *) echo "$rn" >> "$diffs"
         if [ $brief = 1 ]; then echo "DIFF $rn"; else echo "${line:0:220}"; fi;;
    esac
  done
  echo "== $name: $m/$n match"
  summary="$summary== $name: $m/$n match
"
done
# RRBTD6_BASELINE: an earlier run's output (DIFF lines); report only the changes among this run's
# recordings, so a before/after check doesn't need the whole list.
if [ -n "${RRBTD6_BASELINE:-}" ] && [ -f "$RRBTD6_BASELINE" ]; then
  sed -nE 's/^(DIFF|NO RESULT) +([^: ]+).*/\2/p' "$RRBTD6_BASELINE" | sort -u > "$OUTD/old.txt"
  sort -u "$diffs" > "$OUTD/new.txt"; sort -u "$ran" > "$OUTD/ran.s"
  grep -x -F -f "$OUTD/ran.s" "$OUTD/old.txt" > "$OUTD/old.r" || true
  echo "newly differ: $(comm -13 "$OUTD/old.r" "$OUTD/new.txt" | tr '
' ' ')"
  echo "newly match: $(comm -23 "$OUTD/old.r" "$OUTD/new.txt" | tr '
' ' ')"
fi
# Which recordings matched, by set (website/regression_matched.txt, "<set> <name>"): the site counts
# each tower's and hero's recordings across every set by name. The sets run here replace their lines.
MSITE="$(cd .. && pwd)/website/regression_matched.txt"
if [ -z "${RRBTD6_TEST_EXE:-}" ] && [ -n "$summary" ] && [ -d "$(dirname "$MSITE")" ]; then
  touch "$MSITE" "$OUTD/matched.txt"
  printf '%s' "$summary" | sed -E 's/^== ([^:]+):.*/\1 /' > "$OUTD/msets"
  { cat "$OUTD/matched.txt"; awk 'NR==FNR{s[$1];next} !($1 in s)' "$OUTD/msets" "$MSITE"; } | sort -u > "$MSITE.tmp" && mv "$MSITE.tmp" "$MSITE"
fi
rm -rf "$OUTD"
# The website's progress (website/count_progress.py) reads the last result of every set: merge these.
SITE="$(cd .. && pwd)/website/regression_last.txt"
if [ -z "${RRBTD6_TEST_EXE:-}" ] && [ -n "$summary" ] && [ -d "$(dirname "$SITE")" ]; then
  touch "$SITE"
  # (POSIX: no process substitution; the Mac runs this under sh.)
  printf '%s' "$summary" | sed 's/: .*$/: /' > "$SITE.keys"
  { printf '%s' "$summary"; grep -v -F -f "$SITE.keys" "$SITE" || true; } | sort > "$SITE.tmp" && mv "$SITE.tmp" "$SITE"
  rm -f "$SITE.keys"
fi
exit $?
}
