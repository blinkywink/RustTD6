#!/bin/sh
# Owner only. Release the hosted numbers pack, in one command:
#   sh tools/publish_data.sh [<installed local_extracted>]
# Checks that the install was made by this checkout's tools (the pack's art list is taken from it),
# builds the pack from this checkout's local_extracted, tries it on a copy of the install, uploads it
# as a release (data-<sha12>, kept by release.yml's cleanup), points tools/hosted_data.json at it,
# checks that with test_data_pack and commits it.
#   BUILD_ONLY=1 sh tools/publish_data.sh ...   build and try the pack, upload and change nothing
# The install defaults to the update test's (tools/test_update_from.sh), else the installed RustTD6.
# PY=<python> names the Python (default: the installed app's, else python3).
# DATA=<local_extracted> names the numbers' source (default: this checkout's).
set -e
cd "$(dirname "$0")/.."
DATA="${DATA:-local_extracted}"
if [ -z "${PY:-}" ]; then PY="${LOCALAPPDATA:-}/RustTD6/python/python.exe"; [ -x "$PY" ] || PY=python3; fi
LIKE="${1:-}"
if [ -z "$LIKE" ]; then
  LIKE="$HOME/rrbtd6-update-test/fresh/local_extracted"
  [ -f "$LIKE/.extract_state.json" ] || LIKE="${LOCALAPPDATA:-$HOME}/RustTD6/local_extracted"
fi
echo "art list from $LIKE"
if ! "$PY" -I tools/data_pack.py check-install "$LIKE"; then
  [ "${BUILD_ONLY:-}" = 1 ] || exit 1
  echo "BUILD_ONLY: going on with that install anyway (the pack is not for release)"
fi
"$PY" -I tools/data_pack.py check-source "$DATA" || [ "${BUILD_ONLY:-}" = 1 ] || exit 1
BTD6=$(sed -n 's/.*"version": *"\([0-9.]*\)".*/\1/p' "$LIKE/game_version.json" | head -1)
TMP="${TMPDIR:-${TEMP:-/tmp}}"
OUT="$TMP/rrbtd6-data.tar.zst"
BUILT=$("$PY" -I tools/data_pack.py build "$DATA" "$OUT" "$LIKE")
# Never publish a pack holding anything but the listed game data (no saves, backups or dumps).
"$PY" -I tools/data_pack.py check "$OUT"
echo "$BUILT"
SHA=$(echo "$BUILT" | sed -n 's/.*sha256 \([0-9a-f]*\).*/\1/p')
[ -n "$SHA" ] || exit 1
WORK="$TMP/rrbtd6-pack-test"
"$PY" -I tools/data_pack.py test "$OUT" "$LIKE" "$DATA" "$WORK" || { echo "pack test failed; kept $WORK" >&2; exit 1; }
rm -rf "$WORK"
TAG="data-$(echo "$SHA" | cut -c1-12)"; NAME="rrbtd6-data-$BTD6.tar.zst"
cp "$OUT" "$(dirname "$OUT")/$NAME"
if [ "${BUILD_ONLY:-}" = 1 ]; then
  echo "BUILD_ONLY: built and tried $(dirname "$OUT")/$NAME; nothing uploaded"
  exit 0
fi
gh release view "$TAG" -R blinkywink/RustTD6 >/dev/null 2>&1 || gh release create "$TAG" "$(dirname "$OUT")/$NAME" \
  -R blinkywink/RustTD6 --title "Game data $BTD6 ($TAG)" --notes "RustTD6's game data (numbers, text, layouts; no art) for BTD6 $BTD6. Setup downloads it." --latest=false
TOOLS=$("$PY" -I tools/data_pack.py tools)
printf '{"tag": "%s", "name": "%s", "sha256": "%s", "btd6": "%s", "tools": "%s"}\n' "$TAG" "$NAME" "$SHA" "$BTD6" "$TOOLS" > tools/hosted_data.json
cat tools/hosted_data.json
"$PY" -I tools/tests/test_data_pack.py
git commit -m "Hosted game data $TAG (BTD6 $BTD6)" tools/hosted_data.json
