#!/bin/sh
# Player folders that build their own Monkey Knowledge models (macOS), for roster.py with ROSTER_BUILD=1:
#   sh tools/coop_soak/own_builds.sh <a player folder> <code folder> <python folder with numpy and zstandard> <out: made anew names k0..k3>
# What the build writes (game, decoded) is each folder's own copy (cp -c: no room taken); the rest are links, only ever read.
set -e
SRC=$(cd "$1/local_extracted" && pwd -P); CODE=$(cd "$2" && pwd -P); PY=$3; OUT=$4
mkdir -p "$OUT"
[ -d "$OUT/python" ] || cp -cR "$PY" "$OUT/python"
for i in 0 1 2 3; do
  K=$OUT/k$i; [ -e "$K" ] && { echo "$K is there"; continue; }
  mkdir -p "$K/local_extracted" "$K/python/bin"; ln -s "$CODE/tools" "$K/tools"
  printf '#!/bin/sh\nexec "%s" "$@"\n' "$(cd "$OUT/python/bin" && pwd -P)/python3" > "$K/python/bin/python3"; chmod +x "$K/python/bin/python3"
  for f in "$SRC"/*; do n=$(basename "$f"); case $n in
    game|decoded) cp -cRL "$f" "$K/local_extracted/$n"; rm -f "$K/local_extracted/$n/"official_mod_* "$K/local_extracted/$n/"game_mk_all.json;;
    decoded_mk*|official_mod_*|coop-rejoin.json|*.backup.json|*.before_records) ;;
    settings.json|local-profile.json|instance.json|custom_presets.json|tower-xp.json) cp -L "$f" "$K/local_extracted/$n";;
    *) ln -s "$(cd "$(dirname "$f")" && pwd -P)/$n" "$K/local_extracted/$n";; esac; done
done
