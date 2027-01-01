#!/bin/sh
# The next free number of an extraction step (STEP_VERSIONS), reserved for you, so that no two branches use one:
#   sh tools/rec/next_step.sh game_data "sim-bosses: skull caps"      prints e.g. 79
# A reservation is a folder ~/.rrbtd6_steps/<step>-<number> holding who and what for.
set -eu
[ $# -ge 2 ] || { sed -n '2,4p' "$0"; for f in "$HOME"/.rrbtd6_steps/*/for; do echo "$(basename "$(dirname "$f")"): $(cat "$f")"; done 2>/dev/null; exit 1; }
D="$HOME/.rrbtd6_steps"; mkdir -p "$D"
# (The real number, bumps in loops too: step_version.py.)
PY=$(command -v python3 || command -v python || true); W=/c/Users/Admin/AppData/Local/Programs/Python/Python313/python.exe; [ -x "$W" ] && PY=$W
n=$(git show pubsync:tools/extract_all.py | "$PY" -X utf8 -I "$(dirname "$0")/step_version.py" "$1")
[ -n "$n" ] || { echo "no step $1" >&2; exit 1; }
while :; do n=$((n+1)); mkdir "$D/$1-$n" 2>/dev/null && break; done
echo "$2 ($(date +%Y-%m-%d))" > "$D/$1-$n/for"; echo "$n"
