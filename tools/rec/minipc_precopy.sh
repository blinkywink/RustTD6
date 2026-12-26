#!/bin/sh
# Copies recording sets from the Mac to the mini PC's cache (~/rrbtd6-regress there), one set at a time via this PC,
# only the files whose size differs; stops while the mini PC has under MINIPC_MIN_FREE_GB (default 20) free.
#   sh tools/rec/minipc_precopy.sh more_combo0 more_combo1 update58 ...
S="ssh -o BatchMode=yes umbrel@10.1.10.222"
MAC="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
R=/home/umbrel/rrbtd6-regress/research/dumps/recordings
T=$(mktemp -d); trap 'rm -rf "${T:?}"' EXIT
for set in "$@"; do
  free=$($S "df -BG --output=avail /home | tail -1 | tr -dc 0-9")
  [ "${free:-0}" -ge "${MINIPC_MIN_FREE_GB:-20}" ] || { echo "stop: only ${free} GB free on the mini PC"; exit 1; }
  $MAC "cd ~/rrbtd6-regress/research/dumps/recordings/pending/$set 2>/dev/null && ls -l *.rec | awk '{print \$9, \$5}' | LC_ALL=C sort" > "$T/m.txt" || { echo "$set: not on the Mac"; continue; }
  $S "mkdir -p $R/pending/$set && cd $R/pending/$set && ls -l *.rec 2>/dev/null | awk '{print \$9, \$5}' | LC_ALL=C sort" > "$T/l.txt" || true
  LC_ALL=C comm -23 "$T/m.txt" "$T/l.txt" | sed 's/ [0-9]*$//' > "$T/need.txt"
  n=$(wc -l < "$T/need.txt" | tr -d ' ')
  [ "$n" -gt 0 ] || { echo "$set: up to date"; continue; }
  echo "$set: copying $n recordings"
  $MAC "cd ~/rrbtd6-regress/research/dumps/recordings/pending/$set && tar -cf - -T -" < "$T/need.txt" | $S "cd $R/pending/$set && tar -xf -"
done
echo done
