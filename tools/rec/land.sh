#!/bin/sh
# Merge a commit into pubsync only once the merged code compiles (2026-12-22: a merge that didn't compile
# stopped everyone's builds):
#   sh tools/rec/land.sh <commit or branch> ["message"]
# The merge is made and checked in its own worktree (rrbtd6-integ); pubsync then moves to exactly that commit.
set -eu
[ $# -ge 1 ] || { sed -n '2,5p' "$0"; exit 2; }
P=C:/Users/Admin/Desktop/rrbtd6-pub; I=C:/Users/Admin/Desktop/rrbtd6-integ
h=$(git -C "$P" rev-parse "$1^{commit}")
[ -z "$(git -C "$P" status --porcelain --untracked-files=no)" ] || { echo "rrbtd6-pub has uncommitted changes"; exit 1; }
# one landing at a time (they share the worktree), first come, first served: a ticket each, as in pc_slot.sh
# (2026-12-22: whoever polled at the right moment went first, and one landing waited 20 minutes behind later ones)
L=${LAND_LOCK:-$HOME/.land_lock}; Q=${LAND_QUEUE:-$HOME/.land_queue}; mkdir -p "$Q"; now=$(date +%s); : > "$Q/$now-$$"
older() {
  for f in $(ls "$Q" | sort -t- -k1,1n -k2,2n); do
    [ "$f" = "$now-$$" ] && return 1
    grep -qa "land\.sh" "/proc/${f##*-}/cmdline" 2>/dev/null && return 0
    rm -f "$Q/$f"
  done
  return 1
}
while older; do sleep 3; done
until mkdir "$L" 2>/dev/null; do
  o=$(cat "$L/pid" 2>/dev/null || true)
  if [ -n "$o" ] && ! kill -0 "$o" 2>/dev/null; then rm -f "$L/pid"; rmdir "$L" 2>/dev/null || true; continue; fi
  # (a landing killed before or after it wrote its pid leaves the folder empty: 2026-12-23, 35 minutes lost)
  [ -z "$o" ] && [ -n "$(find "$L" -maxdepth 0 -mmin +1 2>/dev/null)" ] && { rmdir "$L" 2>/dev/null || true; continue; }
  sleep 5
done
echo $$ > "$L/pid"; trap 'rm -f "$L/pid" "$Q/$now-$$"; rmdir "$L" 2>/dev/null' EXIT
# what the compiler can see: every tracked file but the scripts and notes in tools/ and docs/
code() { git -C "$P" ls-tree -r "$1" | grep -avE "	(docs|tools)/.*\.(md|sh|txt)$" | git hash-object --stdin; }
ok=""
for try in 1 2 3; do
  base=$(git -C "$P" rev-parse pubsync)
  git -C "$I" merge --abort 2>/dev/null || true
  git -C "$I" checkout -q --detach -f "$base"
  if ! git -C "$I" merge -q --no-ff ${2:+-m "$2"} --no-edit "$h"; then
    echo "conflicts, resolve in $I, commit, then: sh tools/rec/land.sh <that commit>"; git -C "$I" diff --name-only --diff-filter=U; exit 1
  fi
  m=$(git -C "$I" rev-parse HEAD); c=$(code "$m")
  # (no second check when the code is what pubsync has, or what was just checked)
  if [ "$c" != "$ok" ] && [ "$c" != "$(code "$base")" ]; then
    PC_SLOT_FIRST=1 sh C:/Users/Admin/pc_check.sh "$I" || { echo "NOT landed: $1"; exit 1; }
  fi
  ok=$c
  if [ "$(git -C "$P" rev-parse pubsync)" = "$base" ]; then
    git -C "$P" merge -q --ff-only "$m" && echo "landed: pubsync is $(git -C "$P" log --oneline -1)"; exit 0
  fi
  echo "pubsync moved meanwhile: again"
done
exit 1
