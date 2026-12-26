#!/bin/sh
# Cross-machine room test with coop-probe (no game data): a host on one machine, guests on the
# others, joining by invite over the internet path (direct + hole punching, or relays with
# RELAY=1), then a 120-frame match; every client's frame checksum must agree.
#
#   sh tools/coop_soak/xprobe.sh <run> <host> <guest>[,<guest>...] [probe flags...]
#     host / guest: pc | mac | linux. Probe flags go to everyone (--drop, --crash, --host-crash,
#     --host-outage, --mods, --codes; --match is always on).
#   Env: RELAY=1 (relays only), NETEM="delay 200ms 50ms loss 5%" (the Linux client's link, tc netem
#   in its container).
# Binaries: target/game/coop-probe(.exe) here, ~/rrbtd6-coopflow/code/target/game/coop-probe on the
# Mac and the mini PC (cargo build --profile game -p rrbtd6-coop --bin coop-probe).
set -u
RUN=$1; HOST=$2; GUESTS=$3; shift 3
FLAGS="--match $*"
[ "${RELAY:-}" = 1 ] && FLAGS="$FLAGS --relay-only"
N=$(( $(echo "$GUESTS" | tr ',' '\n' | wc -l) + 1 )); FLAGS="$FLAGS --players=$N"
HERE=$(cd "$(dirname "$0")/../.." && pwd)
OUT=${XPROBE_RUNS:-/c/Users/Admin/AppData/Local/Temp/xprobe}/$RUN; rm -rf "$OUT"; mkdir -p "$OUT"
MAC="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
LNX="ssh -o BatchMode=yes umbrel@10.1.10.222"
R=rrbtd6-coopflow/runs/$RUN
# The probe, then (a client whose process ended at frame 30 with its rejoin ticket: --crash,
# --host-crash) a new process rejoining from that ticket.
LIFE='$P $role . $FLAGS > log.txt 2>&1; if [ -f ticket.json ] && [ ! -f join-match.json ] && [ ! -f host-match.json ]; then sleep 3; $P rejoin . $FLAGS >> log.txt 2>&1; fi'
run(){ # run <machine> <role> <dir-name>: starts the probe in the background
  m=$1; role=$2; d=$3
  case $m in
    pc) mkdir -p "$OUT/$d"; ( cd "$OUT/$d" && P="$HERE/target/game/coop-probe.exe" role=$role FLAGS="$FLAGS" sh -c "$LIFE"; echo "$d exit $?" >> "$OUT/exits.txt" ) & ;;
    mac) ( $MAC "mkdir -p ~/$R/$d && cd ~/$R/$d && P=~/rrbtd6-coopflow/code/target/game/coop-probe role=$role FLAGS='$FLAGS' sh -c '$LIFE'"; echo "$d exit $?" >> "$OUT/exits.txt" ) & ;;
    linux) ( $LNX "mkdir -p ~/$R/$d && docker rm -f xprobe-$d >/dev/null 2>&1; docker run --rm --name xprobe-$d --cap-add NET_ADMIN -e P=/w/code/target/game/coop-probe -e role=$role -e FLAGS='$FLAGS' -v \$HOME/rrbtd6-coopflow:/w -w /w/runs/$RUN/$d rrbtd6-soak sh -c '[ -n \"${NETEM:-}\" ] && tc qdisc add dev eth0 root netem ${NETEM:-}; $LIFE'"; echo "$d exit $?" >> "$OUT/exits.txt" ) & ;;
  esac
}
fetch(){ # fetch <machine> <dir-name> <file> -> stdout
  case $1 in pc) cat "$OUT/$2/$3" 2>/dev/null;; mac) $MAC "cat ~/$R/$2/$3" 2>/dev/null;; linux) $LNX "cat ~/$R/$2/$3" 2>/dev/null;; esac
}
put(){ # put <machine> <dir-name> <file> < stdin
  case $1 in pc) mkdir -p "$OUT/$2"; cat > "$OUT/$2/$3";; mac) $MAC "mkdir -p ~/$R/$2 && cat > ~/$R/$2/$3";; linux) $LNX "mkdir -p ~/$R/$2 && cat > ~/$R/$2/$3";; esac
}
$MAC "rm -rf ~/$R" </dev/null; $LNX "rm -rf ~/$R" </dev/null
run "$HOST" host host
t0=$(date +%s); INV=""
while [ -z "$INV" ]; do sleep 1; INV=$(fetch "$HOST" host invite.txt); [ $(( $(date +%s) - t0 )) -gt 60 ] && { echo "$RUN: no invite"; exit 1; }; done
# --codes: the guests join by the host's short room code (the room code service).
CODE=""; case "$FLAGS" in *--codes*) t0=$(date +%s); while [ -z "$CODE" ]; do sleep 1; CODE=$(fetch "$HOST" host code.txt); [ $(( $(date +%s) - t0 )) -gt 30 ] && { echo "$RUN: no room code"; break; }; done;; esac
i=0; for g in $(echo "$GUESTS" | tr ',' ' '); do i=$((i+1)); printf '%s' "$INV" | put "$g" "g$i-$g" invite.txt; [ -n "$CODE" ] && printf '%s' "$CODE" | put "$g" "g$i-$g" code.txt; run "$g" join "g$i-$g"; done
wait
# Every client's 120th-frame checksum (host-match.json, or join-match.json after a rejoin or a
# takeover) must be the same, and every client must have one.
: > "$OUT/result.txt"; DIRS="$HOST:host"; i=0; for g in $(echo "$GUESTS" | tr ',' ' '); do i=$((i+1)); DIRS="$DIRS $g:g$i-$g"; done
for md in $DIRS; do m=${md%%:*}; d=${md#*:}
  J="$(fetch $m $d host-match.json)$(fetch $m $d join-match.json)"; echo "$d: $J" >> "$OUT/result.txt"
  echo "$J" | grep -o '"digest":\[[0-9,]*\]' | head -1 >> "$OUT/digests.txt"
  fetch $m $d log.txt | tail -3 > "$OUT/$d.log"; done
ok=$( [ "$(sort -u "$OUT/digests.txt" | wc -l)" = 1 ] && [ "$(grep -c digest "$OUT/digests.txt")" = "$N" ] && echo PASS || echo FAIL )
echo "$RUN: $ok ($(sort "$OUT/exits.txt" | tr '\n' ' '))"
