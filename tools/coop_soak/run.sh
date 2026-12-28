#!/bin/sh
# Cross-machine co-op soak: one match of renderer/src/coop_soak.rs clients on this PC (Windows),
# the Mac (ssh, ~/rrbtd6-coop) and the Linux box (docker image rrbtd6-soak, ~/rrbtd6-coop), then
# their per-frame digests compared (compare.py).
#
#   sh tools/coop_soak/run.sh <run-name> <host> <guest>[,<guest>...] [KEY=VALUE ...]
#     host / guest: pc | mac | linux (one client per machine and name; "linux2" etc. run a second
#     Linux container). KEY=VALUE pairs go to every client's environment (SOAK_FRAMES, SOAK_CASH,
#     SOAK_RELAY=1, SOAK_RATE...); per client: <client>.SOAK_CHAOS=crash@900, <client>.NETEM="delay
#     300ms 80ms loss 10%" (Linux only: tc netem inside its container), <client>.CUT="40:8 120:20"
#     (Linux only: 100% loss from second 40 for 8 s, ...).
# A client ending with exit 3 (SOAK_CHAOS crash@F) is started again as a rejoin after 5 s.
# SOAK_PCBIN / SOAK_MACBIN / SOAK_LINUXBIN: the program to run (the last two inside ~/rrbtd6-coop); else the newest build there.
# SOAK_MACSLOT=1: each Mac client takes a slot of the Mac's runs line first (long runs).
# Results: $SOAK_RUNS/<run-name>/<client>/{events,digests}.log (default scratch folder below).
set -u
RUN=$1; HOST=$2; GUESTS=$3; shift 3
RUNS=${SOAK_RUNS:-/c/Users/Admin/AppData/Local/Temp/coop_soak_runs}
OUT=$RUNS/$RUN; rm -rf "$OUT"; mkdir -p "$OUT"
MAC="ssh -o BatchMode=yes -o ServerAliveInterval=15 -i $HOME/.ssh/verity_mac evan@10.1.10.221"
LNX="ssh -o BatchMode=yes -o ServerAliveInterval=15 umbrel@10.1.10.222"
HERE=$(cd "$(dirname "$0")/../.." && pwd)
PCBIN=${SOAK_PCBIN:-$(ls -t "$HERE"/target/game/deps/btd6_game-*.exe "$HERE"/target/game/build/btd6-game/*/out/btd6_game-*.exe "$HERE"/target/release/deps/btd6_game-*.exe "$HERE"/target/release/build/btd6-game/*/out/btd6_game-*.exe 2>/dev/null | head -1)}
COMMON="RRBTD6_CHECK_SHOTLIST=1"; for kv in "$@"; do case "$kv" in *.*=*) ;; *) COMMON="$COMMON $kv";; esac; done
PLAYERS=$(( $(echo "$GUESTS" | tr ',' '\n' | wc -l) + 1 ))
# Per-client settings into P_<client>_<KEY> variables.
for kv in "$@"; do case "$kv" in *.*=*) c=${kv%%.*}; rest=${kv#*.}; k=${rest%%=*}; v=${rest#*=}; eval "P_${c}_${k}=\$v";; esac; done

start(){ # start <client> <role> [invite]
  c=$1; role=$2; inv=${3:-}
  chaos=$(eval "printf '%s' \"\${P_${c}_SOAK_CHAOS:-}\""); netem=$(eval "printf '%s' \"\${P_${c}_NETEM:-}\"")
  envs="SOAK_ROLE=$role SOAK_PLAYERS=$PLAYERS SOAK_SEED=$(printf '%s' "$c" | cksum | cut -d' ' -f1) SOAK_INVITE=$inv $COMMON"
  [ -n "$chaos" ] && envs="$envs SOAK_CHAOS=$chaos"
  case $c in
    pc*) ( d="$OUT/$c"; mkdir -p "$d"
           env $envs SOAK_DIR="$d" SOAK_ROOT="${SOAK_PCROOT:-C:/Users/Admin/AppData/Local/Temp/coop_soak_root}" "$PCBIN" coop_soak::soak --ignored --exact --nocapture > "$d/stdout.txt" 2>&1
           if [ $? = 3 ]; then sleep 5; env $envs SOAK_ROLE=rejoin SOAK_CHAOS= SOAK_DIR="$d" SOAK_ROOT="${SOAK_PCROOT:-C:/Users/Admin/AppData/Local/Temp/coop_soak_root}" "$PCBIN" coop_soak::soak --ignored --exact --nocapture >> "$d/stdout.txt" 2>&1; fi
           echo "$c exit $?" >> "$OUT/exits.txt" ) & ;;
    mac*) ( $MAC "setopt nonomatch; cd ~/rrbtd6-coop && rm -rf runs/$RUN/$c && mkdir -p runs/$RUN/$c && B=${SOAK_MACBIN:-}; [ -n \"\$B\" ] || B=\$(ls -t code/target/game/deps/btd6_game-* code/target/game/build/btd6-game/*/out/btd6_game-* code/target/release/deps/btd6_game-* code/target/release/build/btd6-game/*/out/btd6_game-* 2>/dev/null | grep -E '/btd6_game-[0-9a-f]+\$' | head -1) &&
           env $envs SOAK_DIR=runs/$RUN/$c SOAK_ROOT=${SOAK_REMOTEROOT:-root} ${SOAK_MACSLOT:+env MAC_SLOT_DIR=\$HOME/.mac_runs \$HOME/mac_slot.sh} \$B coop_soak::soak --ignored --exact --nocapture > runs/$RUN/$c/stdout.txt 2>&1;
           if [ \$? = 3 ]; then sleep 5; env $envs SOAK_ROLE=rejoin SOAK_CHAOS= SOAK_DIR=runs/$RUN/$c SOAK_ROOT=${SOAK_REMOTEROOT:-root} \$B coop_soak::soak --ignored --exact --nocapture >> runs/$RUN/$c/stdout.txt 2>&1; fi" < /dev/null
           echo "$c exit $?" >> "$OUT/exits.txt" ) & ;;
    linux*) ( $LNX "cd ~/rrbtd6-coop && rm -rf runs/$RUN/$c && mkdir -p runs/$RUN/$c && docker rm -f soak-$c >/dev/null 2>&1;
           docker run --rm --name soak-$c --cap-add NET_ADMIN -v \$HOME/rrbtd6-coop:/w -w /w rrbtd6-soak sh -c '
             [ -n \"$netem\" ] && tc qdisc add dev eth0 root netem $netem;
             B=${SOAK_LINUXBIN:-}; [ -n \"\$B\" ] || B=\$(ls -t code/target/game/deps/btd6_game-* code/target/game/build/btd6-game/*/out/btd6_game-* code/target/release/deps/btd6_game-* code/target/release/build/btd6-game/*/out/btd6_game-* 2>/dev/null | grep -E \"/btd6_game-[0-9a-f]+\$\" | head -1);
             env $envs SOAK_DIR=runs/$RUN/$c SOAK_ROOT=${SOAK_REMOTEROOT:-root} \$B coop_soak::soak --ignored --exact --nocapture > runs/$RUN/$c/stdout.txt 2>&1;
             if [ \$? = 3 ]; then sleep 5; env $envs SOAK_ROLE=rejoin SOAK_CHAOS= SOAK_DIR=runs/$RUN/$c SOAK_ROOT=${SOAK_REMOTEROOT:-root} \$B coop_soak::soak --ignored --exact --nocapture >> runs/$RUN/$c/stdout.txt 2>&1; fi'" < /dev/null
           echo "$c exit $?" >> "$OUT/exits.txt" ) &
      cut=$(eval "printf '%s' \"\${P_${c}_CUT:-}\"")
      if [ -n "$cut" ]; then ( t0=$(date +%s); for w in $cut; do at=${w%%:*}; len=${w#*:}
          while [ $(( $(date +%s) - t0 )) -lt "$at" ]; do sleep 1; done
          $LNX "docker exec soak-$c sh -c 'tc qdisc del dev eth0 root 2>/dev/null; tc qdisc add dev eth0 root netem loss 100%'" < /dev/null; echo "$c cut ${len}s at ${at}s" >> "$OUT/exits.txt"; sleep "$len"
          $LNX "docker exec soak-$c sh -c 'tc qdisc del dev eth0 root; [ -n \"$netem\" ] && tc qdisc add dev eth0 root netem $netem; true'" < /dev/null
        done ) & fi ;;
  esac
}
fetch(){ # fetch <client> <file>: prints it
  case $1 in pc*) cat "$OUT/$1/$2" 2>/dev/null;; mac*) $MAC "cat ~/rrbtd6-coop/runs/$RUN/$1/$2 2>/dev/null" < /dev/null;; linux*) $LNX "cat ~/rrbtd6-coop/runs/$RUN/$1/$2 2>/dev/null" < /dev/null;; esac
}
# relay.NETEM="delay 150ms 30ms loss 2%" [relay.CUT="60:28"]: everyone plays through a relay on the
# mini PC (iroh-relay, ~/rrbtd6-coop/relay/bin) whose network is slowed and cut: any two systems, a
# ping of twice the delay. (cargo install iroh-relay --version <Cargo.lock's> --features server)
RELAY=0
if [ -n "${P_relay_NETEM:-}${P_relay_CUT:-}" ]; then
  RELAY=1
  $LNX "docker rm -f soak-relay >/dev/null 2>&1; docker run -d --rm --name soak-relay --cap-add NET_ADMIN -p 3340:3340 -v \$HOME/rrbtd6-coop/relay/bin:/b rrbtd6-soak /b/iroh-relay --dev >/dev/null && sleep 2 && docker exec soak-relay tc qdisc add dev eth0 root netem ${P_relay_NETEM:-delay 0ms}" < /dev/null || { echo "no relay"; exit 1; }
  COMMON="$COMMON RRBTD6_AUTOTEST=1 RRBTD6_COOP_TEST_RELAY=http://10.1.10.222:3340"
  if [ -n "${P_relay_CUT:-}" ]; then ( t0=$(date +%s); for w in $P_relay_CUT; do at=${w%%:*}; len=${w#*:}
      while [ $(( $(date +%s) - t0 )) -lt "$at" ]; do sleep 1; done
      $LNX "docker exec soak-relay tc qdisc change dev eth0 root netem loss 100%" < /dev/null; echo "relay cut ${len}s at ${at}s" >> "$OUT/exits.txt"; sleep "$len"
      $LNX "docker exec soak-relay tc qdisc change dev eth0 root netem ${P_relay_NETEM:-delay 0ms} $(case "${P_relay_NETEM:-}" in *loss*) ;; *) echo 'loss 0%';; esac)" < /dev/null
    done ) & fi
fi
# (An earlier run of this name left its invite, of a host long gone: wait for another one, 2026-12-22.)
OLD=$(fetch "$HOST" invite.txt)
start "$HOST" host
# (A host waiting for its Mac slot sends its invite late.)
TRIES=90; [ -n "${SOAK_MACSLOT:-}" ] && TRIES=1800
INVITE=""; for i in $(seq 1 $TRIES); do INVITE=$(fetch "$HOST" invite.txt); [ -n "$INVITE" ] && [ "$INVITE" != "$OLD" ] && break; INVITE=""; sleep 2; done
[ -z "$INVITE" ] && { echo "no invite from $HOST"; fetch "$HOST" stdout.txt | tail -5; exit 1; }
for g in $(echo "$GUESTS" | tr ',' ' '); do start "$g" join "$INVITE"; done
wait
[ $RELAY = 1 ] && $LNX "docker exec soak-relay tc -s qdisc show dev eth0 | sed -n 2p; docker rm -f soak-relay >/dev/null" < /dev/null
for c in $HOST $(echo "$GUESTS" | tr ',' ' '); do
  [ "${c#pc}" = "$c" ] && { mkdir -p "$OUT/$c"; for f in events.log digests.log result.json stdout.txt; do fetch "$c" $f > "$OUT/$c/$f"; done; }
done
cat "$OUT/exits.txt"
for c in $HOST $(echo "$GUESTS" | tr ',' ' '); do echo "$c: $(tail -c 300 "$OUT/$c/result.json" 2>/dev/null)"; grep -E "RESYNC|ERROR|DISCONNECTED|HOST |panicked" "$OUT/$c/events.log" "$OUT/$c/stdout.txt" 2>/dev/null | head -5; done
for c in $HOST $(echo "$GUESTS" | tr ',' ' '); do n=$(grep -c "^SHOTLIST" "$OUT/$c/stdout.txt" 2>/dev/null); [ "${n:-0}" -gt 0 ] && { echo "$c SHOTLIST $n times:"; grep "^SHOTLIST" "$OUT/$c/stdout.txt" | sed "s/step [0-9]* //" | sort | uniq -c | sort -rn | head -5; }; done
python "$HERE/tools/coop_soak/compare.py" $(for c in $HOST $(echo "$GUESTS" | tr ',' ' '); do echo "$OUT/$c/digests.log"; done)
