#!/bin/sh
# Test a player's update from a release in a scratch folder, without publishing anything:
#   sh tools/test_update_from.sh [<scratch folder, default ~/rrbtd6-update-test>] [<from tag, default v0.876>]
# 1. old/     setup with the release's tools (what the player has now)
# 2. RustTD6/update/payload/  seeded as the installed launcher seeds an update (seed_assets), then
#             setup with HEAD's tools
# 3. fresh/   setup with HEAD's tools from nothing
# 4. reports what the updated folder lacks or holds differently from the fresh one.
# Commit first (the tools come from git). Needs a slot: two full setups and one update, about 25 GB.
# Run again to resume. BTD6=<folder> names the game, PY=<python> one with tools/requirements.txt,
# CLIENT=<exe> a built game (setup's last step runs it to convert animations, as after a real update).
# The launcher itself is not run (it only updates to a published release), and nothing is written
# outside the scratch folder.
set -eu
repo=$(cd "$(dirname "$0")/.." && pwd)
work=${1:-$HOME/rrbtd6-update-test}
from=${2:-v0.876}
case "$work" in
  *AppData/Local/RustTD6*|*'AppData\Local\RustTD6'*) echo "not in the installed app's folder" >&2; exit 2 ;;
esac
game="${BTD6:-/c/Program Files (x86)/Steam/steamapps/common/BloonsTD6}"
[ -f "$game/GameAssembly.dll" ] || { echo "no BTD6 at $game (set BTD6=)" >&2; exit 2; }
PY=${PY:-python}
"$PY" -c 'import UnityPy, zstandard, numpy' || { echo "PY=$PY lacks the setup packages" >&2; exit 2; }
client=${CLIENT:-}
[ -f "$client" ] || { echo "set CLIENT= to a built game (rrbtd6.exe / btd6-game.exe)" >&2; exit 2; }
mkdir -p "$work"
work=$(cd "$work" && pwd)
native() { cygpath -m "$1" 2>/dev/null || echo "$1"; }
tools_at() { # <ref> <folder>: that ref's tools (and the BTD6 version they match)
  rm -rf "$2/tools"; mkdir -p "$2"
  git -C "$repo" archive "$1" tools BTD6_VERSION | tar -x -C "$2"
}
setup() { # <folder>
  echo "== setup in $1"
  cp "$client" "$1/rrbtd6.exe"
  "$PY" -X utf8 -I "$(native "$1/tools/extract_all.py")" --game "$(native "$game")" --root "$(native "$1")" > "$1.log" 2>&1 \
    || { tail -30 "$1.log"; echo "setup failed: $1.log" >&2; exit 1; }
}

if [ ! -f "$work/old.done" ]; then
  tools_at "$from" "$work/old"; setup "$work/old"; touch "$work/old.done"
fi
# As on a player's PC: the install holds the old data and the player's files; the launcher seeds
# update/payload from it, sets that up, and swaps it in.
install="$work/RustTD6"
new="$install/update/payload"
if [ ! -f "$work/seeded" ]; then
  rm -rf "$install"; mkdir -p "$install" "$new/local_extracted"
  cp -R "$work/old/local_extracted" "$install/local_extracted"
  mkdir -p "$install/local_extracted/saved-games"
  for f in saved-games/TestMap.json tower-xp.json settings.json; do echo '{"test":1}' > "$install/local_extracted/$f"; done
  # (launcher/src/main.rs seed_assets: keep the two lists the same as the released launcher's.)
  for d in audio bloon_displays data decoded display_plans effects engine_data fonts game game_model maps models shaders sprites text ui; do
    [ ! -d "$install/local_extracted/$d" ] || cp -R "$install/local_extracted/$d" "$new/local_extracted/$d"
  done
  for f in all_container_paths.json cab_index.json asset_references_paths.json game_version.json .extract_state.json \
           catalog_guids.json catalog_audio.json catalog_prefabs.json catalog_sprites.json catalog_sprite_paths.json; do
    [ ! -f "$install/local_extracted/$f" ] || cp "$install/local_extracted/$f" "$new/local_extracted/$f"
  done
  [ ! -d "$work/old/research/dumps" ] || { mkdir -p "$new/research"; cp -R "$work/old/research/dumps" "$new/research/dumps"; }
  "$PY" -I -c 'import json,sys; p=sys.argv[1]; s=json.load(open(p)); s["done"].pop("dedupe",None); json.dump(s,open(p,"w"))' \
    "$(native "$new/local_extracted/.extract_state.json")"
  touch "$work/seeded"
fi
tools_at HEAD "$new"; setup "$new"
tools_at HEAD "$work/fresh"; setup "$work/fresh"

# (NO_COMPARE=1: stop here and compare outside the build line; the comparison takes one core only.)
[ -z "${NO_COMPARE:-}" ] || { echo "setups done in $work"; exit 0; }
echo "== asset check: updated against fresh"
"$PY" -I "$(native "$repo/tools/asset_check.py")" "$(native "$new/local_extracted")" "$(native "$work/fresh/local_extracted")"
echo "== files: updated against fresh (by content)"
"$PY" -I "$(native "$repo/tools/compare_data.py")" "$(native "$new/local_extracted")" "$(native "$work/fresh/local_extracted")"
echo "done: $work (delete it when you have read the report)"
