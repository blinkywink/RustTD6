# Linux mini PC (docker; images rrbtd6-coopgui with iproute2, coop-probe built under ~/rrbtd6-coopflow/code
# with --profile game): sh takeover_cut.sh <run name> gone|relayonly. Results print at the end;
# runs/<name>/{h,g}/trace.txt hold every event with its milliseconds.
# $1 run name, $2 gone|relayonly. Probe host (NET_ADMIN) and probe guest on the docker bridge.
# gone: the host's traffic all cut at 25 s for 60 s: the guest must take over.
# relayonly: at 25 s the host loses everything but the docker bridge (its relay gone, direct paths
# kept); at 35 s a 6.5 s full cut drops the guest's connection; the guest must come back to the
# same host (host_check answers over the direct path), not take over.
N=$1; M=$2; R=$HOME/rrbtd6-coopflow/runs/$N; rm -rf $R; mkdir -p $R/h $R/g
docker rm -f $N-h $N-g >/dev/null 2>&1
docker run -d --rm --name $N-h --cap-add NET_ADMIN -e RRBTD6_AUTOTEST=1 -e RRBTD6_COOP_DEBUG=1 -v $HOME/rrbtd6-coopflow:/w -w /w/runs/$N/h rrbtd6-coopgui sh -c "timeout 200 /w/code/target/game/coop-probe host . --match --players=2 --frames=100000 --trace > log.txt 2>&1" >/dev/null
while [ ! -s $R/h/invite.txt ]; do sleep 0.5; done; cp $R/h/invite.txt $R/g/
docker run -d --rm --name $N-g -e RRBTD6_AUTOTEST=1 -e RRBTD6_COOP_DEBUG=1 -v $HOME/rrbtd6-coopflow:/w -w /w/runs/$N/g rrbtd6-coopgui sh -c "timeout 200 /w/code/target/game/coop-probe join . --match --players=2 --frames=100000 --trace > log.txt 2>&1" >/dev/null
T0=$(date +%s); at(){ while [ $(( $(date +%s) - T0 )) -lt $1 ]; do sleep 0.2; done; }
X="docker exec -u 0 $N-h"
if [ "$M" = gone ]; then
  at 25; $X tc qdisc add dev eth0 root netem loss 100%; echo "$(( $(date +%s)-T0 )) host cut"
  at 85; $X tc qdisc del dev eth0 root; echo "$(( $(date +%s)-T0 )) host back"; at 110
else
  at 25; $X tc qdisc add dev eth0 root handle 1: prio bands 3 priomap 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2 2
  $X tc qdisc add dev eth0 parent 1:3 handle 30: netem loss 100%
  $X tc filter add dev eth0 parent 1:0 protocol ip prio 1 u32 match ip dst 172.16.0.0/12 flowid 1:1
  echo "$(( $(date +%s)-T0 )) host relay gone (bridge kept)"
  at 35; $X tc filter add dev eth0 parent 1:0 protocol ip prio 0 u32 match ip dst 0.0.0.0/0 flowid 1:3; echo "$(( $(date +%s)-T0 )) full cut"
  sleep 6.5; $X tc filter del dev eth0 parent 1:0 prio 0; echo "$(( $(date +%s)-T0 )) bridge back, relay still gone"
  at 100
fi
docker rm -f $N-h $N-g >/dev/null 2>&1
for s in h g; do echo "== $s"; grep -E "Running|Reconnect|Host\(|HostSlot|Away|Disconnected|Left|rebase|Resync" $R/$s/trace.txt | sed -E 's/\{.*//' | uniq -c -f1 | head -12; grep -oE "^[0-9]+ frame [0-9]+" $R/$s/trace.txt | tail -1; tail -2 $R/$s/log.txt | cut -c1-160; done
