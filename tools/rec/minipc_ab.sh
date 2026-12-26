#!/bin/sh
# Off/on run of a commit's switches on the Linux mini PC (replay only), like train.sh ab:
#   sh tools/rec/minipc_ab.sh <commit or branch> NAME=1 [NAME=1 ...] -- <sets>     e.g. RRBTD6_NO_X=1 -- --brief scrapper
#   sh tools/rec/minipc_ab.sh <commit or branch> -- <sets>                           (no switches: one plain run)
# Builds that commit once (zig cross-build on this PC through pc_slot, ~6 min; skipped when ~/rrbtd6-minipc/bin/<hash>
# exists on the mini PC), runs the sets with the switches set ("before") and without ("after", RRBTD6_BASELINE =
# before): prints newly differ / newly match. Use the commit of your Mac train build to combine the results.
# The build, the switches and the timing are printed in the output. Keeps the newest 20 builds. Waits while co-op soak runs.
set -e
cd "$(dirname "$0")/../.."
ref=${1:-}; [ -n "$ref" ] && shift || { sed -n '2,9p' "$0"; exit 2; }
SW=""
while [ $# -gt 0 ] && [ "$1" != "--" ]; do
  case "$1" in RRBTD6_[A-Z0-9_]*=[A-Za-z0-9_.,-]*|DBG[A-Z0-9_]*=[A-Za-z0-9_.,-]*) SW="$SW $1";; *) echo "not a switch: $1"; exit 2;; esac; shift
done
[ $# -gt 0 ] && shift; REST="$*"
[ -n "$REST" ] || { echo "no sets given (after --)"; exit 2; }
h=$(git rev-parse --verify --short=9 "$ref^{commit}") || { echo "unknown commit: $ref"; exit 2; }
X=${MINIPC_XBUILD:-/c/Users/Admin/Desktop/rrbtd6-minipc-xbuild}
S="ssh -o BatchMode=yes umbrel@10.1.10.222"
# A session's request goes first: the idle watcher (minipc_watch.sh) waits while a ticket exists.
S="ssh -o BatchMode=yes umbrel@10.1.10.222"
$S "mkdir -p ~/rrbtd6-minipc/requests && touch ~/rrbtd6-minipc/requests/$$"
trap '$S "rm -f ~/rrbtd6-minipc/requests/$$"' EXIT
h=$(sh tools/rec/minipc_build.sh "$h")
# Game data: the newest numbered export on the mini PC (~/rrbtd6-regress/data/<N>, copied from the Mac's ~/rrbtd6-data/<N>), or
# MINIPC_DATA_VER=<N>; MINIPC_DATA_VER=old = the shared Dec 21 data (older step versions: don't use for new rules). Printed with each result.
if [ -z "${MINIPC_DATA:-}" ] && [ "${MINIPC_DATA_VER:-}" != old ]; then
  V=${MINIPC_DATA_VER:-$($S "ls ~/rrbtd6-regress/data | grep -x '[0-9][0-9]*' | sort -n | tail -1")}
  export MINIPC_DATA=data/$V MINIPC_DIR=${MINIPC_DIR:-rrbtd6-minipc-d$V}
fi
export MINIPC_EXE=/home/umbrel/rrbtd6-minipc/bin/$h
# A switch name the executable doesn't contain (typo, or a rule this commit lacks) would look like "no change": refuse it.
for kv in $SW $(env | grep -a '^\(RRBTD6_NO_\|DBG\)' | tr '\n' ' '); do n=${kv%%=*}
  [ "$($S "grep -ac $n ~/rrbtd6-minipc/bin/$h")" -gt 0 ] || { echo "switch $n does not occur in the build $h: refusing (typo, or this commit has no such rule)"; exit 2; }
done
if [ -z "$SW" ]; then sh tools/rec/remote_regress.sh $REST; exit $?; fi
B=$(mktemp)
echo "--- before: switches set:$SW"
env $SW sh tools/rec/remote_regress.sh $REST > "$B" || { echo "before run failed (see error above), stopping"; exit 1; }
grep -a "^==" "$B"
echo "--- after: switches off"
RRBTD6_BASELINE=$B sh tools/rec/remote_regress.sh $REST
