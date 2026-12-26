#!/bin/bash
# Fresh game data for the recordings (game.json, game_mk_all.json and every game/mk/<masks>.json) with
# a checkout's exporter, in private folders: the shared local_extracted is only read, here and on the
# Mac. Run it after merging exporter changes (tools/assets/build_game_data.py, mk_mutate.py).
#   bash tools/rec/refresh_mk_data.sh <checkout> <work folder> <Mac folder>
#   e.g. bash tools/rec/refresh_mk_data.sh C:/Users/Admin/Desktop/rrbtd6-pub C:/Users/Admin/Desktop/rrbtd6-mkdata rrbtd6-regress-mkdata
#        (the Mac folder is under the home folder there)
#   MASKS="game all 0,0,0,0,0,1"   only these (default: game.json, game_mk_all.json and every mask set
#                                  in SRC/game/mk; "game" also renews the exporter's inputs)
#   SRC=<local_extracted>          the data to read (default <checkout>/local_extracted)
#   MK_JOBS=2                      exporters at once (about 2 GB of memory each); stops under 4 GB free
# About 25 s for game.json and 25-50 s per mask set. Files go to the Mac one by one and aren't kept here.
# Then, on the Mac, from ~/<Mac folder>:
#   RRBTD6_TEST_EXE=$HOME/rrbtd6-train/bin/<commit> bash tools/rec/compare.sh --brief <sets>
#   (RRBTD6_REC_DATA=$HOME/rrbtd6-regress/local_extracted in front: with the shared data instead)
set -euo pipefail
[ $# -eq 3 ] || { sed -n '2,18p' "$0"; exit 2; }
CO=$(cd "$1" && pwd); mkdir -p "$2"; WORK=$(cd "$2" && pwd); MD=$3
SRC=${SRC:-$CO/local_extracted}
HOST=${MAC_HOST:-evan@10.1.10.221}; KEY=${SSH_KEY:-$HOME/.ssh/verity_mac}
SHARED=${MAC_SHARED:-rrbtd6-regress}
case "$MD" in /*|*..*|"$SHARED"|"$SHARED"/*|"") echo "the Mac folder must be a private one under the home folder"; exit 2;; esac
mac() { ssh -o BatchMode=yes -i "$KEY" "$HOST" "$@"; }

# The Mac folder: this checkout's tools and renderer, everything else linked to the shared folder but
# game/ and game/mk, which are real folders whose own files are the ones built here.
mac "set -e; mkdir -p ~/$MD && cd ~/$MD
  for d in local_extracted local_extracted/game local_extracted/game/mk; do
    [ ! -L \$d ] || { echo \"\$d is a link: not a private folder\"; exit 1; }; mkdir -p \$d; done
  [ -e research ] || ln -s ~/$SHARED/research research
  for p in ~/$SHARED/local_extracted/* ~/$SHARED/local_extracted/game/*; do
    r=\${p#\$HOME/$SHARED/}
    case \$r in local_extracted/game|local_extracted/game/mk|*/game.json|*/game_mk_all.json) continue;; esac
    [ -e \$r ] || ln -s \"\$p\" \$r; done"
(cd "$CO" && git ls-files -z tools renderer | tar --null -cf - -T -) | mac "cd ~/$MD && tar -xf -"

if [ -z "${MASKS:-}" ]; then
  MASKS="game all $(ls "$SRC/game/mk" | sed -n 's/\.json$//p' | tr _ , | tr '\n' ' ')"
fi
w() { cygpath -m "$1" 2>/dev/null || echo "$1"; }
PY=python3; python3 -c 'import zstandard' >/dev/null 2>&1 || PY=python
start=$(date +%s)
SSH_KEY="$(w "$KEY")" "$PY" -I "$(w "$CO")/tools/rec/mk_subset.py" fresh "$(w "$SRC")" "$(w "$WORK")" --jobs "${MK_JOBS:-2}" \
  --send "$HOST:$MD/local_extracted" $MASKS
echo "$(echo $MASKS | wc -w) files in $(( ($(date +%s) - start) / 60 )) min, on the Mac in ~/$MD/local_extracted/game"
