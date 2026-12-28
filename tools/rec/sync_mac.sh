#!/bin/bash
# Mirror research/dumps/recordings to the Mac (the same folder under ~/rrbtd6-regress), so both
# machines can run regressions. Copies only files the Mac lacks or has at another size; never deletes
# on either side (the PC keeps everything). No rsync on Windows: size lists + tar over ssh.
#   bash tools/rec/sync_mac.sh            one pass
#   bash tools/rec/sync_mac.sh --follow   a pass every 10 min while a recording batch runs, then a last one
cd "$(dirname "$0")/../.." || exit 1
R=research/dumps/recordings
MAC="evan@10.1.10.221"; KEY="$HOME/.ssh/verity_mac"
MR='rrbtd6-regress/research/dumps/recordings'
LOG="$TEMP/sync_mac.log"
pass() {
  local mine theirs todo n
  mine=$(mktemp); theirs=$(mktemp); todo=$(mktemp)
  # (SINCE=<file>: only what is newer than it, as record.sh asks for its own run.)
  (cd "$R" && find . -type f ! -name '*.partial.rec' ${SINCE:+-newer "$SINCE"} -printf '%s %P\n' | sort -k2) > "$mine"
  ssh -i "$KEY" -o ConnectTimeout=15 "$MAC" "cd ~/$MR && find . -type f -print0 | xargs -0 stat -f '%z %N' | sed 's# \./# #' | sort -k2" > "$theirs" || { echo "$(date +%H:%M) mac unreachable" >> "$LOG"; rm -f "$mine" "$theirs" "$todo"; return 1; }
  # Lines of mine (size path) not in theirs: missing or a different size there.
  comm -23 <(sort "$mine") <(sort "$theirs") | cut -d' ' -f2- > "$todo"
  n=$(grep -c . "$todo")
  if [ "$n" -gt 0 ]; then
    # A file the Mac already holds under this name, with other content, is kept first (nothing is lost).
    ssh -i "$KEY" "$MAC" "cd ~/$MR 2>/dev/null || exit 0; old=~/rrbtd6-old-recordings/replaced_$(date +%m%d_%H%M%S); while IFS= read -r f; do if [ -f \"\$f\" ]; then mkdir -p \"\$old/\$(dirname \"\$f\")\" && cp -cp \"\$f\" \"\$old/\$f\" || exit 1; fi; done" < "$todo" || { echo "$(date +%H:%M) could not keep the old copies: nothing sent" >> "$LOG"; rm -f "$mine" "$theirs" "$todo"; return 1; }
    if (cd "$R" && tar -cf - -T "$todo") | ssh -i "$KEY" "$MAC" "mkdir -p ~/$MR && tar -xf - -C ~/$MR"; then
      echo "$(date +%H:%M) sent $n files" >> "$LOG"
      python tools/rec/catalogue.py update >> "$LOG" 2>&1 || true   # they enter the catalogue
    else
      echo "$(date +%H:%M) send failed ($n files)" >> "$LOG"
    fi
  fi
  rm -f "$mine" "$theirs" "$todo"
}
if [ "${1:-}" = "--follow" ]; then
  while ps -ef | grep -v grep | grep -q "rerecord_581.sh\|after_rerec.sh"; do
    pass
    sleep 600
  done
fi
pass
echo "$(date +%H:%M) sync done" >> "$LOG"
