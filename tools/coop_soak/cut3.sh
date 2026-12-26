#!/bin/sh
# On the mini PC: a three-player soak match (host, g1, g2 in docker) where g2's network is cut
# (RRBTD6_COOP_TEST_CUT, autotest only) after CUT seconds of play. Expect g2: Reconnecting...,
# then Disconnected (its rejoin attempts fail, no takeover: g1 comes before it), the others go on.
# Usage (on the mini PC): sh cut3.sh <run> [cut seconds] [frames]
RUN=${1:?run}; CUT=${2:-20}; FRAMES=${3:-900}
W=$HOME/rrbtd6-coopflow; R=$W/cut/$RUN; rm -rf "$R"; mkdir -p "$R/host" "$R/g1" "$R/g2"
CMD='cargo test -q -p btd6-game coop_soak::soak -- --ignored --nocapture'
run() { docker run --rm --name "cut-$RUN-$1" -v "$W:/w" -v "$HOME/rrbtd6-regress/local_extracted:/data:ro" -v coopflow-cargo:/usr/local/cargo/registry -w /w/code \
  -e SOAK_DIR=/w/cut/$RUN/$1 -e SOAK_ROOT=/data -e SOAK_FRAMES=$FRAMES $2 rrbtd6-soak sh -c "$CMD > /w/cut/$RUN/$1/out.log 2>&1; echo $1 exit \$?"; }
run host "-e SOAK_ROLE=host -e SOAK_PLAYERS=3 -e SOAK_SEED=1" &
while [ ! -s "$R/host/invite.txt" ]; do sleep 1; done
INV=$(cat "$R/host/invite.txt")
run g1 "-e SOAK_ROLE=join -e SOAK_INVITE=$INV -e SOAK_SEED=2" &
sleep 2
run g2 "-e SOAK_ROLE=join -e SOAK_INVITE=$INV -e SOAK_SEED=3 -e RRBTD6_AUTOTEST=1 -e RRBTD6_COOP_TEST_CUT=$CUT" &
wait
for d in host g1 g2; do echo "== $d"; grep -E "RESULT|Reconnect|Disconnect|Host|ERROR|error" "$R/$d/events.log" 2>/dev/null | cut -c1-200 | head -8; done
