#!/usr/bin/env bash
# Publish HEAD to the public GitHub repository as one new commit on its own history.
# The private history stays local; paths in tools/public_exclude.txt are left out.
# The working tree and index are not touched (a temporary index is used).
# Usage: sh tools/publish.sh [message]
set -euo pipefail
cd "$(dirname "$0")/.."
# The website's progress section first: recording counts and the last regression results
# (website/count_progress.py, progress_history.py, build_progress.py), committed on their own when they changed.
# A speed chart with stand-in numbers on the front page: nothing is published.
if grep -qs 'class="sample"' website/public/index.html; then
  echo "publish: REFUSED, the front page still shows sample numbers (website/perf_sample.json)"; exit 1
fi
if [ -f website/count_progress.py ] && command -v python >/dev/null 2>&1; then
  # The latest result of every recording, from the Mac (the recordings live there only).
  mac() { ssh -o ConnectTimeout=10 -i "$HOME/.ssh/verity_mac" evan@10.1.10.221 "$@"; }
  if mac python3 - < tools/rec/site_counts.py >/dev/null 2>&1; then
    for pair in last:regression_last matched:regression_matched list:recordings_list; do
      mac cat "/tmp/site_${pair%%:*}.txt" > website/site_counts.new 2>/dev/null && [ -s website/site_counts.new ] && mv website/site_counts.new "website/${pair#*:}.txt"
    done
  fi
  rm -f website/site_counts.new
  python -I website/count_progress.py >/dev/null && python -I website/progress_history.py >/dev/null && python -I website/build_progress.py >/dev/null && python -I website/build_showcase.py >/dev/null || echo "publish: website progress not updated"
  progress_files="website/progress.json website/progress_history.json website/public/index.html website/public/progress/index.html website/public/progress/sets/index.html website/regression_last.txt website/regression_matched.txt"
  # shellcheck disable=SC2086 # (a list of paths without spaces)
  if ! git diff --quiet -- $progress_files 2>/dev/null || [ -n "$(git ls-files --others --exclude-standard -- $progress_files)" ]; then
    git add -- $progress_files
    git commit -q -m "Website: progress update" -- $progress_files && echo "publish: website progress updated"
  fi
fi
REMOTE="${RRBTD6_PUBLIC_REMOTE:-public}"
REF=refs/public/main
NAME="blinkywink"
EMAIL="168236311+blinkywink@users.noreply.github.com"

index="$(mktemp)"
trap 'rm -f "$index"' EXIT
export GIT_INDEX_FILE="$index"
git read-tree HEAD
grep -v -e '^#' -e '^[[:space:]]*$' tools/public_exclude.txt | while read -r path; do
  git rm --cached -r -q --ignore-unmatch -- "$path"
done
tree="$(git write-tree)"
unset GIT_INDEX_FILE

git fetch -q "$REMOTE" "+refs/heads/main:$REF" 2>/dev/null || true
parent="$(git rev-parse -q --verify "$REF" || true)"
if [ -n "$parent" ] && [ "$(git rev-parse "$parent^{tree}")" = "$tree" ]; then
  echo "public repo already up to date"; exit 0
fi
# A new version needs its notes: the GitHub release, the What's new page and the Discord bot all use them.
version="$(git show HEAD:VERSION | tr -d ' \r\n')"
if [ -n "$parent" ] && [ "$(git show "$parent:VERSION" | tr -d ' \r\n')" != "$version" ] \
  && ! git show HEAD:website/news.json | python -I website/release_notes.py "$version" - >/dev/null; then
  echo "publish: REFUSED, add a few short notes for $version under \"releases\" in website/news.json, run python website/build_news.py and commit"; exit 1
fi
message="${1:-Update from $(git rev-parse --short HEAD)}"
commit="$(GIT_AUTHOR_NAME="$NAME" GIT_AUTHOR_EMAIL="$EMAIL" GIT_COMMITTER_NAME="$NAME" GIT_COMMITTER_EMAIL="$EMAIL" \
  git commit-tree "$tree" ${parent:+-p "$parent"} -m "$message")"
git update-ref "$REF" "$commit"
git push "$REMOTE" "$REF:refs/heads/main"
echo "published $commit"
