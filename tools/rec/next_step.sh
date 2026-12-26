#!/bin/sh
# The next free number of an extraction step (STEP_VERSIONS), reserved for you, so that no two branches use one:
#   sh tools/rec/next_step.sh game_data "sim-bosses: skull caps"      prints e.g. 79
# A reservation is a folder ~/.rrbtd6_steps/<step>-<number> holding who and what for.
set -eu
[ $# -ge 2 ] || { sed -n '2,4p' "$0"; for f in "$HOME"/.rrbtd6_steps/*/for; do echo "$(basename "$(dirname "$f")"): $(cat "$f")"; done 2>/dev/null; exit 1; }
D="$HOME/.rrbtd6_steps"; mkdir -p "$D"
# (The lines are added up in order: a `+= 1` counts, and a max() below the number so far changes nothing.
# particles-23 was given out while the step stood at 26, so its data was never exported again.)
n=$(git show pubsync:tools/extract_all.py | awk -v k="STEP_VERSIONS[\"$1\"] " 'index($0, k) == 1 { sub(/#.*/, ""); sub(/[) \r]*$/, "")
  if ($2 == "+=") n += $3; else { m = /max\(/; v = $NF + 0; if (!m || v > n) n = v } } END { if (n != "") print n }')
[ -n "$n" ] || { echo "no step $1" >&2; exit 1; }
while :; do n=$((n+1)); mkdir "$D/$1-$n" 2>/dev/null && break; done
echo "$2 ($(date +%Y-%m-%d))" > "$D/$1-$n/for"; echo "$n"
