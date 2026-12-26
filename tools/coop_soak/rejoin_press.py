"""The Disconnected popup's real Rejoin button after a network cut that ends: the Mac hosts, the
Linux mini PC's guest (lobby_round.py's Xvfb container, with NET_ADMIN) loses all traffic for CUT
seconds (tc netem loss 100% inside its container; no real network is touched), its Rejoin is
clicked (xdotool) once while the network is still out and again once it is back.

  python tools/coop_soak/rejoin_press.py <out folder, emptied> [cut seconds, default 60]

Also (environment): PRESS_CUSTOM=<RRBTD6_COOP_CUSTOM for the host's room, e.g. boss:Bloonarius:elite>,
PRESS_CUT_AT=<seconds of match before the cut, 30>, PRESS_WATCH=<seconds watched after, 60>,
PRESS_CLICK=0 (no Rejoin clicks: the reconnect alone; a cut shorter than the reconnect window),
PRESS_ENV="K=V K=V" (more environment for both games, e.g. RRBTD6_COOP_TEST_TOWER=SuperMonkey
RRBTD6_COOP_TEST_PATHS=2222200). A cut of 0 seconds: no cut (the match only).

Run from the repository root, with lobby_round.py's setup on both machines. Shots and logs come
back to <out>/linux and <out>/mac; steps.txt has each step's time. Only what it started is stopped.
"""
import os, subprocess, sys, tarfile, time
from pathlib import Path
out = Path(sys.argv[1]).resolve(); out.mkdir(parents=True, exist_ok=True)
CUT = int(sys.argv[2]) if len(sys.argv) > 2 else 60
MAC = ["ssh", "-o", "BatchMode=yes", "-i", os.path.expanduser("~/.ssh/verity_mac"), "evan@10.1.10.221"]
LIN = ["ssh", "-o", "BatchMode=yes", "umbrel@10.1.10.222"]
MR, C = "$HOME/rrbtd6-coopflow/round", "coopjoin-press"
CUSTOM, CUT_AT = os.environ.get("PRESS_CUSTOM"), int(os.environ.get("PRESS_CUT_AT", "30"))
WATCH, CLICK = int(os.environ.get("PRESS_WATCH", "60")), os.environ.get("PRESS_CLICK", "1") != "0"
EXTRA = os.environ.get("PRESS_ENV", "").split()
ENDCLICKS = [os.environ["PRESS_END_CLICKS"].replace(" ", ";")] if os.environ.get("PRESS_END_CLICKS") else []
# Rejoin's centre in the game's 1600 x 900 window (CoopDisconnectedPopup, measured on its shots);
# the window opens at the screen's corner, on a screen big enough to hold it.
REJOIN = (920, 590)
t0 = time.time(); steps = open(out/"steps.txt", "w")
def step(what):
    # (How far each log had got: its line count, to place its lines between the steps.)
    g = on(LIN, "grep -cv '^ALSA' $HOME/rrbtd6-coopflow/data/guest.log 2>/dev/null") if host else ""
    h = on(MAC, f"wc -l < {MR}/host.log 2>/dev/null").strip() if host else ""
    line = f"{time.time()-t0:6.1f} [guest {g}, host {h}] {what}"; print(line, flush=True); steps.write(line+"\n"); steps.flush()
def on(m, cmd): return subprocess.run(m+[cmd], capture_output=True, text=True, timeout=120).stdout.strip()
def click(at=None):
    at = at or REJOIN
    r = on(LIN, f"docker exec {C} sh -c 'DISPLAY=:9 xdotool search --name . getwindowgeometry %@ 2>&1 | head -3; DISPLAY=:9 xdotool mousemove {at[0]} {at[1]} sleep 0.3 click 1 2>&1; DISPLAY=:9 xdotool getmouselocation'")
    step("xdotool: " + r.replace("\n", " | "))
def net(cut): on(LIN, f"docker exec -u 0 {C} tc qdisc {'add' if cut else 'del'} dev eth0 root" + (" netem loss 100%" if cut else ""))
host = None
seen = set()
def watch(secs):
    # Wait, noting each menu either game opens (an end screen, the disconnect popup) as it opens.
    end = time.time() + secs
    while time.time() < end:
        ended = False
        for who, cmd in (("guest", (LIN, "grep -aE 'autotest: menu |^co-op: ' $HOME/rrbtd6-coopflow/data/guest.log")), ("host", (MAC, f"grep -aE 'autotest: menu |^co-op: ' {MR}/host.log"))):
            for line in on(*cmd).splitlines():
                if (who, line) not in seen:
                    seen.add((who, line)); step(f"{who}: {line}")
                    ended |= who == "guest" and " menu Coop" in line
        # PRESS_END_CLICKS="x,y x,y": the guest's clicks once its end screen opens (window pixels,
        # 4 s apart), e.g. Next, then Home; the host's log is read for 20 s first, for its end.
        if ended and ENDCLICKS:
            for _ in range(10):
                line = on(MAC, f"grep -a 'autotest: menu ' {MR}/host.log | tail -1")
                if line and ("host", line) not in seen: seen.add(("host", line)); step(f"host: {line}"); break
                time.sleep(2)
            for xy in ENDCLICKS.pop(0).split(";"):
                time.sleep(4); x, y = xy.split(","); click((int(x), int(y)))
        time.sleep(2)
try:
    on(MAC, f"cd {MR} && rm -rf shots && mkdir shots && rm -f invite.txt local_extracted/coop-rejoin.json && cp local_extracted/settings.json settings.json")
    on(LIN, "cd ~/rrbtd6-coopflow/data && rm -rf shots && mkdir shots && rm -f local_extracted/coop-rejoin.json && cp local_extracted/settings.json settings.json")
    host = on(MAC, f"cd {MR} && (env {" ".join(EXTRA)} {f"RRBTD6_COOP_CUSTOM={CUSTOM} " if CUSTOM else ""}RRBTD6_COOP_DEBUG=1 RRBTD6_AUTOTEST={MR}/shots/host.png RRBTD6_SETTINGS={MR}/settings.json RRBTD6_FRAMES=1000000 RRBTD6_COOP_ANY_PLATFORM=1 "
              f"RRBTD6_PRESENT_SHOTS={','.join(str(n) for n in range(600, 40000, 600))} RRBTD6_FRONT=coop_lobby RRBTD6_COOP_PLAYTEST=1 RRBTD6_COOP_TEST_PLAYERS=2 "
              f"RRBTD6_COOP_HOST=1 RRBTD6_COOP_INVITE_OUT={MR}/invite.txt nohup ~/rrbtd6-coopflow/code/target/game/btd6-game > {MR}/host.log 2>&1 < /dev/null & echo $!)")
    step(f"Mac: host opens the room (pid {host})")
    for _ in range(120):
        invite = on(MAC, f"cat {MR}/invite.txt 2>/dev/null")
        if invite: break
        time.sleep(1)
    else: raise SystemExit("no invite")
    shots = ",".join(str(n) for n in range(15, 20000, 15))
    on(LIN, f"docker rm -f {C} >/dev/null 2>&1; docker run -d --rm --name {C} --cap-add NET_ADMIN --user $(id -u):$(id -g) -e HOME=/tmp -v $HOME/rrbtd6-coopflow:/w -w /w/data "
            f"-e RRBTD6_AUTOTEST=/w/data/shots/guest.png -e RRBTD6_SETTINGS=/w/data/settings.json -e RRBTD6_FRAMES=1000000 -e RRBTD6_COOP_ANY_PLATFORM=1 -e RRBTD6_COOP_DEBUG=1 {" ".join("-e "+e for e in EXTRA)} "
            f"-e RRBTD6_PRESENT_SHOTS={shots} -e RRBTD6_FRONT=coop_lobby -e RRBTD6_COOP_PLAYTEST=1 -e RRBTD6_COOP_TEST_PLAYERS=2 -e RRBTD6_COOP_JOIN={invite} "
            f"--entrypoint sh rrbtd6-coopgui -c 'Xvfb :9 -screen 0 1920x1080x24 >/dev/null 2>&1 & sleep 1; DISPLAY=:9 /w/code/target/game/btd6-game > /w/data/guest.log 2>&1' >/dev/null")
    step("Linux: guest joins")
    for _ in range(240):
        if on(MAC, f"ls {MR}/shots | grep -c '^host.png.'") not in ("", "0"): break
        time.sleep(1)
    else: raise SystemExit("the match never ran")
    step("match running"); watch(CUT_AT)
    if CUT == 0: watch(WATCH); step("done watching"); raise SystemExit
    net(True); step(f"Linux: network cut ({CUT} s)")
    if CLICK:
        watch(min(50, CUT - 5)); click(); step("Linux: Rejoin pressed, network still out")
        watch(max(0, CUT - min(50, CUT - 5))); net(False); step("Linux: network back")
        watch(10); click(); step("Linux: Rejoin pressed, network back")
    else:
        watch(CUT); net(False); step("Linux: network back")
    watch(WATCH); step("done watching")
finally:
    on(LIN, f"docker kill {C} >/dev/null 2>&1")
    if host: on(MAC, f"kill {host}")
    steps.close()
    for m, d, name in ((LIN, "$HOME/rrbtd6-coopflow/data", "linux"), (MAC, MR, "mac")):
        subprocess.run(m+[f"cd {d} && tar cf - shots *.log"], stdout=open(out/f"{name}.tar", "wb"), timeout=900)
        with tarfile.open(out/f"{name}.tar") as t: t.extractall(out/name, filter="data")
        (out/f"{name}.tar").unlink()
    # (The remote shots go too: the next run starts from an empty folder anyway.)
    on(LIN, "rm -rf $HOME/rrbtd6-coopflow/data/shots"); on(MAC, f"rm -rf {MR}/shots")
