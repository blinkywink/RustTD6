#!/bin/sh
# "Play with a friend" end to end with the real simulation (coop_soak): the host opens a room, the
# guest joins with the invite, they play; the guest's network drops (it rejoins), then its game
# crashes (rerun as rejoin from the saved ticket) and they play on to the end. PASS when every frame
# both played has the same digest (compare.py) and the guest finishes ok.
#
#   sh tools/coop_soak/friend.sh <run> <host> <guest> [frames] [chaos]
#     host / guest: pc | mac | linux (frames 1500, chaos drop@500,crash@1000 by default)
#
# Different systems play with RRBTD6_AUTOTEST=1 RRBTD6_COOP_ANY_PLATFORM=1 (identity::any_platform),
# set for every player here. Builds (debug test builds: a release one OOMs the 15 GB mini PC):
#   pc:    PCEXE=<the btd6-game test exe> (sh ~/pc_slot.sh cargo test -p btd6-game --bin btd6-game --no-run)
#   mac:   cargo test -p btd6-game --bin btd6-game --no-run in ~/rrbtd6-coopflow/code
#   linux: the same in the rrbtd6-soak image, ~/rrbtd6-coopflow/code
# Game data with the same identity files on each: pc C:/Users/Admin/Desktop/rrbtd6/local_extracted,
# mac ~/rrbtd6-regress/local_extracted, linux the mini PC's ~/rrbtd6-regress/local_extracted (read-only).
RUN=${1:?run}; HOST=${2:?host}; GUEST=${3:?guest}; FRAMES=${4:-1500}; CHAOS=${5:-drop@500,crash@1000}
[ "$HOST" = "$GUEST" ] && { echo "host and guest need different machines"; exit 1; }
MAC="ssh -o BatchMode=yes -i $HOME/.ssh/verity_mac evan@10.1.10.221"
LNX="ssh -o BatchMode=yes umbrel@10.1.10.222"
PCDIR=${TMPDIR:-/tmp}/friend/$RUN
PCDATA=C:/Users/Admin/Desktop/rrbtd6/local_extracted
# (RUST_MIN_STACK: a debug build of the simulation overflows the test thread's default stack on Windows.)
ENVS="RRBTD6_AUTOTEST=1 RRBTD6_COOP_ANY_PLATFORM=1 SOAK_FRAMES=$FRAMES RUST_MIN_STACK=67108864"
CMD='cargo test -q -p btd6-game --bin btd6-game coop_soak::soak -- --ignored --nocapture'
# play <machine> <log> <role env...>: one client (waits for it); a crash (ticket saved, no result)
# is rerun as rejoin (without the role env: its chaos was the first run's).
play(){ m=$1; log=$2; shift 2
  case $m in
    pc) ( cd "$PCDIR" && env $ENVS SOAK_DIR="$PCDIR" SOAK_ROOT=$PCDATA "$@" "${PCEXE:?PCEXE}" coop_soak::soak --ignored --nocapture > "$PCDIR/$log" 2>&1
          echo "pc $log exit $?"
          if [ -f "$PCDIR/ticket.json" ] && [ ! -f "$PCDIR/result.json" ]; then env $ENVS SOAK_DIR="$PCDIR" SOAK_ROOT=$PCDATA SOAK_ROLE=rejoin "$PCEXE" coop_soak::soak --ignored --nocapture > "$PCDIR/rejoin.log" 2>&1; echo "pc rejoin exit $?"; fi );;
    mac) $MAC "cd ~/rrbtd6-coopflow/code && D=~/rrbtd6-coopflow/friend/$RUN && export PATH=\$HOME/.cargo/bin:\$PATH $ENVS SOAK_DIR=\$D SOAK_ROOT=~/rrbtd6-regress/local_extracted && env $* $CMD > \$D/$log 2>&1; echo mac $log exit \$?
          if [ -f \$D/ticket.json ] && [ ! -f \$D/result.json ]; then SOAK_ROLE=rejoin $CMD > \$D/rejoin.log 2>&1; echo mac rejoin exit \$?; fi" </dev/null;;
    linux) $LNX "docker run --rm --name friend-$RUN-$log -v \$HOME/rrbtd6-coopflow:/w -v \$HOME/rrbtd6-regress/local_extracted:/data:ro -v coopflow-cargo:/usr/local/cargo/registry -w /w/code rrbtd6-soak sh -c '
          export $ENVS SOAK_DIR=/w/friend/$RUN SOAK_ROOT=/data; env $* $CMD > /w/friend/$RUN/$log 2>&1; echo linux $log exit \$?
          if [ -f /w/friend/$RUN/ticket.json ] && [ ! -f /w/friend/$RUN/result.json ]; then SOAK_ROLE=rejoin $CMD > /w/friend/$RUN/rejoin.log 2>&1; echo linux rejoin exit \$?; fi'" </dev/null;;
  esac
}
fetch(){ case $1 in pc) cat "$PCDIR/$2" 2>/dev/null;; mac) $MAC "cat ~/rrbtd6-coopflow/friend/$RUN/$2 2>/dev/null" </dev/null;; linux) $LNX "cat ~/rrbtd6-coopflow/friend/$RUN/$2 2>/dev/null" </dev/null;; esac; }
for m in $HOST $GUEST; do case $m in
  pc) rm -rf "$PCDIR"; mkdir -p "$PCDIR";;
  mac) $MAC "rm -rf ~/rrbtd6-coopflow/friend/$RUN; mkdir -p ~/rrbtd6-coopflow/friend/$RUN" </dev/null;;
  linux) $LNX "rm -rf ~/rrbtd6-coopflow/friend/$RUN; mkdir -p ~/rrbtd6-coopflow/friend/$RUN" </dev/null;;
esac; done
play "$HOST" out.log SOAK_ROLE=host SOAK_PLAYERS=2 SOAK_SEED=1 &
t0=$(date +%s); INV=""
while [ -z "$INV" ]; do sleep 2; INV=$(fetch "$HOST" invite.txt); [ $(( $(date +%s) - t0 )) -gt 900 ] && { echo "$RUN: no invite"; exit 1; }; done
echo "invite after $(( $(date +%s) - t0 )) s"
play "$GUEST" join.log SOAK_ROLE=join SOAK_INVITE="$INV" SOAK_CHAOS=$CHAOS SOAK_SEED=2
wait
H=$(fetch "$HOST" result.json); G=$(fetch "$GUEST" result.json)
echo "host:  $H"; echo "guest: $G"
OUT=${TMPDIR:-/tmp}/friend-$RUN; mkdir -p "$OUT"
fetch "$HOST" digests.log > "$OUT/host.log"; fetch "$GUEST" digests.log > "$OUT/guest.log"
if python "$(dirname "$0")/compare.py" "$OUT/host.log" "$OUT/guest.log" && printf %s "$G" | grep -q '"ok":true'; then echo "$RUN: PASS"; else echo "$RUN: FAIL"; fi
