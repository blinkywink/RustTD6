#!/bin/sh
# Makes sure the Linux test program for <commit> is on the mini PC (~/rrbtd6-minipc/bin/<hash>): zig cross-build on this
# PC through pc_slot (about 6 min cold), copy, keep the newest 20. Prints "<hash>" (and the build seconds when it built).
#   sh tools/rec/minipc_build.sh <commit or branch>
set -e
cd "$(dirname "$0")/../.."
h=$(git rev-parse --verify --short=9 "$1^{commit}") || { echo "unknown commit: $1" >&2; exit 2; }
X=${MINIPC_XBUILD:-/c/Users/Admin/Desktop/rrbtd6-minipc-xbuild}
S="ssh -o BatchMode=yes umbrel@10.1.10.222"
if $S "test -x /home/umbrel/rrbtd6-minipc/bin/$h"; then echo "build $h: already on the mini PC" >&2; echo "$h"; exit 0; fi
t=$(date +%s)
# 1. the Mac (its build lane is short): tools/rec/minipc_macbuild.sh; 2. fall back to this PC's zig build when the Mac can't be used
if [ -z "${MINIPC_NO_MAC:-}" ] && sh tools/rec/minipc_macbuild.sh "$h" >/dev/null; then
  $S "cd ~/rrbtd6-minipc/bin && ls -t | grep -vE '^(current|.*\.part)\$' | tail -n +21 | while read f; do rm -f \"\$f\"; done"
  echo "build $h: done on the Mac, $(( $(date +%s) - t )) s" >&2; echo "$h"; exit 0
fi
echo "build $h: the Mac build failed or isn't set up, using this PC" >&2
echo "build $h: cross-building on this PC (queued in pc_slot)" >&2
[ -d "$X/src" ] || git worktree add --detach "$X/src" "$h" >/dev/null
sh C:/Users/Admin/pc_slot.sh sh -c "git -C '$X/src' checkout -q --detach -f $h && sh '$PWD/tools/rec/minipc_xbuild.sh' '$X/src' '$X/out/$h'" >&2
[ -s "$X/out/$h" ] || { echo "build of $h failed (see $X/build.err)" >&2; exit 1; }
$S "mkdir -p ~/rrbtd6-minipc/bin && cat > ~/rrbtd6-minipc/bin/$h.part && chmod +x ~/rrbtd6-minipc/bin/$h.part && mv ~/rrbtd6-minipc/bin/$h.part ~/rrbtd6-minipc/bin/$h && cd ~/rrbtd6-minipc/bin && ls -t | grep -vE '^(current|.*\.part)$' | tail -n +21 | xargs -r rm -f" < "$X/out/$h"
rm -f "$X/out/$h"
echo "build $h: done, $(( $(date +%s) - t )) s including the queue" >&2
echo "$h"
