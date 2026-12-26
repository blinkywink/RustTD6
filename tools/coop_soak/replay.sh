#!/bin/sh
# Replays one soak client's recorded match (start.json + frames.jsonl, written by every client of
# tools/coop_soak/run.sh) offline on several machines, compares their per-frame digests, and at the
# first frame that differs dumps each machine's digest trace (every value hashed, named) and prints
# the first lines that differ: which field parted, on which platform.
#
#   sh tools/coop_soak/replay.sh <run-name> <client> <machine> <machine> [...]
#     client: whose recording (pc, mac, linux, linux2...); machine: pc | mac | linux
#     SOAK_FRAMES=<n> stops the replays at frame n; DUMP=<frame> skips the search.
# Results: $SOAK_RUNS/<run-name>/replay_<machine>/{digests.log,trace_<frame>.txt}.
set -u
RUN=$1; SRC=$2; shift 2
RUNS=${SOAK_RUNS:-/c/Users/Admin/AppData/Local/Temp/coop_soak_runs}
OUT=$RUNS/$RUN
MAC="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
LNX="ssh -o BatchMode=yes umbrel@10.1.10.222"
HERE=$(cd "$(dirname "$0")/../.." && pwd)
PCBIN=${SOAK_PCBIN:-$(ls -t "$HERE"/target/game/deps/btd6_game-*.exe "$HERE"/target/release/deps/btd6_game-*.exe 2>/dev/null | head -1)}
PCROOT=${SOAK_PCROOT:-C:/Users/Admin/AppData/Local/Temp/coop_soak_root}
LIMIT=${SOAK_FRAMES:-}

# The recording, on this PC.
mkdir -p "$OUT/$SRC"
for f in start.json frames.jsonl; do
  case $SRC in
    pc*) ;;
    mac*) $MAC "cat ~/rrbtd6-coop/runs/$RUN/$SRC/$f" < /dev/null > "$OUT/$SRC/$f";;
    linux*) $LNX "cat ~/rrbtd6-coop/runs/$RUN/$SRC/$f" < /dev/null > "$OUT/$SRC/$f";;
  esac
  [ -s "$OUT/$SRC/$f" ] || { echo "no $f in $SRC's recording"; exit 1; }
done

replay(){ # replay <machine> <dump frames>
  m=$1; dump=$2; d="$OUT/replay_$m"; rm -rf "$d"; mkdir -p "$d"
  case $m in
    pc*) env SOAK_REPLAY="$OUT/$SRC" SOAK_OUT="$d" SOAK_ROOT="$PCROOT" SOAK_DUMP="$dump" SOAK_FRAMES="$LIMIT" "$PCBIN" coop_soak::replay --ignored --exact --nocapture > "$d/stdout.txt" 2>&1;;
    mac*|linux*)
      if [ "${m#mac}" != "$m" ]; then R=$MAC; PRE=""; else R=$LNX; PRE="docker run --rm -v \$HOME/rrbtd6-coop:/w -w /w rrbtd6-soak"; fi
      $R "mkdir -p ~/rrbtd6-coop/runs/$RUN/replay_src && cd ~/rrbtd6-coop/runs/$RUN/replay_src && tar xf -" < "$(cd "$OUT/$SRC" && tar cf "$OUT/replay_src.tar" start.json frames.jsonl && echo "$OUT/replay_src.tar")"
      $R "cd ~/rrbtd6-coop && rm -rf runs/$RUN/replay_$m && mkdir -p runs/$RUN/replay_$m && $PRE sh -c 'B=\$(ls -t code/target/game/deps/btd6_game-* code/target/release/deps/btd6_game-* code/target/release/build/btd6-game/*/out/btd6_game-* 2>/dev/null | grep -E \"/btd6_game-[0-9a-f]+\$\" | head -1); env SOAK_REPLAY=runs/$RUN/replay_src SOAK_OUT=runs/$RUN/replay_$m SOAK_ROOT=root SOAK_DUMP=$dump SOAK_FRAMES=$LIMIT \$B coop_soak::replay --ignored --exact --nocapture > runs/$RUN/replay_$m/stdout.txt 2>&1'; cd runs/$RUN/replay_$m && tar cf - ." < /dev/null | tar xf - -C "$d";;
  esac
  tail -2 "$d/stdout.txt" | head -1
}

DUMP=${DUMP:-}
if [ -z "$DUMP" ]; then
  for m in "$@"; do replay "$m" "" & done; wait
  first=$(python "$HERE/tools/coop_soak/compare.py" $(for m in "$@"; do echo "$OUT/replay_$m/digests.log"; done) | tee /dev/stderr | sed -n 's/^DIFFER at frame \([0-9]*\).*/\1/p')
  [ -z "$first" ] && exit 0
  DUMP=$(( first > 1 ? first - 1 : 1 )),$first
  LIMIT=$first
fi
for m in "$@"; do replay "$m" "$DUMP" & done; wait
f=${DUMP##*,}
set -- "$@"; a=$1; shift
for b in "$@"; do
  echo "== trace at frame $f: $a vs $b (first differing values)"
  diff "$OUT/replay_$a/trace_$f.txt" "$OUT/replay_$b/trace_$f.txt" | head -8
  echo "   values before the first difference: $(cmp "$OUT/replay_$a/trace_$f.txt" "$OUT/replay_$b/trace_$f.txt" 2>/dev/null | sed -n 's/.*line \([0-9]*\).*/\1/p')"
done
