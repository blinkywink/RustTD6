"""A three-platform co-op match: this Windows PC hosts (hidden window), the Mac and the Linux mini PC
join (three players), every player's playtest tower upgraded along THREE_PATHS, to the match's end.

  sh C:/Users/Admin/pc_match.sh python tools/coop_soak/three_round.py <data root> <out folder, emptied>

<data root>: a folder holding btd6-game.exe and its local_extracted (the PC's game; its writes stay
there). The Mac runs ~/rrbtd6-coopflow/code/target/game/btd6-game in ~/rrbtd6-coopflow/round, Linux
the rrbtd6-soak build in the rrbtd6-coopgui image under Xvfb from ~/rrbtd6-coopflow/data (as
rejoin_press.py). Options: THREE_CUSTOM (RRBTD6_COOP_CUSTOM, default boss:Bloonarius:cash=9999999),
THREE_TOWER (SuperMonkey), THREE_PATHS (2222200), THREE_WATCH (seconds to wait for the end, 300),
THREE_MAC_EXE / THREE_LINUX_EXE (other programs: a path on the Mac; one
under ~/rrbtd6-coopflow on Linux, as /w/...), THREE_CUT=<at>:<secs> (the Linux guest's network cut <at> seconds into the match, for <secs>),
THREE_CPUS (the share of a processor the Linux guest has from the cut on, 0.3: too slow to catch up),
THREE_AFTER (seconds to go on after every end screen, 10; RRBTD6_AUTOTEST_CLICKS presses the host's buttons),
THREE_SHOTS (the PC's shots, every so many frames, 600).
steps.txt: each step's time and every "autotest: menu" / "co-op:" line of the three logs as it
appears (the menu lines carry each machine's clock). Each side's frame-180 digest is <side>-result.json.
"""
import os, shutil, subprocess, sys, tarfile, time
from pathlib import Path
data, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(); out.mkdir(parents=True, exist_ok=True)
for f in out.iterdir():
    shutil.rmtree(f) if f.is_dir() else f.unlink()
exe = data/"btd6-game.exe"
MAC = ["ssh", "-o", "BatchMode=yes", "-i", os.path.expanduser("~/.ssh/verity_mac"), "evan@10.1.10.221"]
LIN = ["ssh", "-o", "BatchMode=yes", "umbrel@10.1.10.222"]
MR = "$HOME/rrbtd6-coopflow/round"; C = "coopthree"
CUSTOM = os.environ.get("THREE_CUSTOM", "boss:Bloonarius:cash=9999999")
PLAY = {"RRBTD6_COOP_TEST_TOWER": os.environ.get("THREE_TOWER", "SuperMonkey"), "RRBTD6_COOP_TEST_PATHS": os.environ.get("THREE_PATHS", "2222200"),
        "RRBTD6_COOP_PLAYTEST": "1", "RRBTD6_COOP_TEST_PLAYERS": "3", "RRBTD6_FRONT": "coop_lobby", "RRBTD6_COOP_ANY_PLATFORM": "1",
        "RRBTD6_COOP_DEBUG": "1", "RRBTD6_FRAMES": "1000000"}
CPUS, SHOTS = os.environ.get("THREE_CPUS"), int(os.environ.get("THREE_SHOTS", "600"))
WATCH = int(os.environ.get("THREE_WATCH", "300"))
MAC_EXE = os.environ.get("THREE_MAC_EXE", "~/rrbtd6-coopflow/code/target/game/btd6-game")
LINUX_EXE = os.environ.get("THREE_LINUX_EXE", "/w/code/target/game/btd6-game")
CUT = [int(x) for x in os.environ["THREE_CUT"].split(":")] if os.environ.get("THREE_CUT") else None
def on(m, cmd): return subprocess.run(m+[cmd], capture_output=True, text=True, timeout=120).stdout.strip()
t0 = time.time(); steps = open(out/"steps.txt", "w")
def step(what):
    line = f"{time.time()-t0:6.1f} {what}"; print(line, flush=True); steps.write(line+"\n"); steps.flush()
seen = set()
def lines():
    pc = (out/"pc.log").read_text(errors="replace").splitlines() if (out/"pc.log").exists() else []
    found = {"pc": [l for l in pc if l.startswith(("autotest: menu ", "co-op: "))],
             "mac": on(MAC, f"grep -aE '^autotest: menu |^co-op: ' {MR}/guest.log").splitlines(),
             "linux": on(LIN, "grep -aE '^autotest: menu |^co-op: ' $HOME/rrbtd6-coopflow/data/guest.log").splitlines()}
    for who, ls in found.items():
        for l in ls:
            if (who, l) not in seen: seen.add((who, l)); step(f"{who}: {l}")
    return {who for who, ls in found.items() if any(" menu Coop" in l for l in ls)}
host = mac = None
try:
    on(MAC, f"cd {MR} && rm -rf shots && mkdir shots && rm -f guest.log *-result.json local_extracted/coop-rejoin.json && cp local_extracted/settings.json settings.json")
    on(LIN, "cd ~/rrbtd6-coopflow/data && rm -rf shots && mkdir shots && rm -f guest.log *-result.json local_extracted/coop-rejoin.json && cp local_extracted/settings.json settings.json")
    ticket = data/"local_extracted"/"coop-rejoin.json"
    if ticket.exists(): ticket.unlink()
    shutil.copy(data/"local_extracted"/"settings.json", out/"settings.json")
    su = subprocess.STARTUPINFO(); su.dwFlags |= subprocess.STARTF_USESHOWWINDOW; su.wShowWindow = 0
    e = os.environ.copy(); e.update(PLAY, RRBTD6_COOP_HOST="1", RRBTD6_COOP_CUSTOM=CUSTOM, RRBTD6_COOP_INVITE_OUT=str(out/"invite.txt"),
        RRBTD6_AUTOTEST=str(out/"pc.png"), RRBTD6_SETTINGS=str(out/"settings.json"), RRBTD6_COOP_RESULT_OUT=str(out/"pc-result.json"),
        RRBTD6_PRESENT_SHOTS=",".join(str(n) for n in range(SHOTS, 60000, SHOTS)))
    host = subprocess.Popen([str(exe)], cwd=data, env=e, stdout=open(out/"pc.log", "w"), stderr=subprocess.STDOUT, startupinfo=su, creationflags=subprocess.CREATE_NO_WINDOW)
    step(f"PC: host opens the room (pid {host.pid})")
    for _ in range(240):
        if (out/"invite.txt").exists() and (out/"invite.txt").read_text().strip(): break
        if host.poll() is not None: raise SystemExit("the host closed before its invite")
        time.sleep(0.5)
    else: raise SystemExit("no invite")
    invite = (out/"invite.txt").read_text().strip()
    env = " ".join(f"{k}={v}" for k, v in PLAY.items())
    mac = on(MAC, f"cd {MR} && (env {env} RRBTD6_COOP_JOIN={invite} RRBTD6_AUTOTEST={MR}/shots/guest.png RRBTD6_SETTINGS={MR}/settings.json "
                  f"RRBTD6_COOP_RESULT_OUT={MR}/mac-result.json RRBTD6_PRESENT_SHOTS={','.join(str(n) for n in range(300, 60000, 300))} "
                  f"nohup {MAC_EXE} > {MR}/guest.log 2>&1 < /dev/null & echo $!)")
    step(f"Mac: guest joins (pid {mac})")
    on(LIN, f"docker rm -f {C} >/dev/null 2>&1; docker run -d --rm --name {C} --cap-add NET_ADMIN --user $(id -u):$(id -g) -e HOME=/tmp -v $HOME/rrbtd6-coopflow:/w -w /w/data "
            + " ".join(f"-e {k}={v}" for k, v in PLAY.items()) +
            f" -e RRBTD6_COOP_JOIN={invite} -e RRBTD6_AUTOTEST=/w/data/shots/guest.png -e RRBTD6_SETTINGS=/w/data/settings.json -e RRBTD6_COOP_RESULT_OUT=/w/data/linux-result.json "
            f"-e RRBTD6_PRESENT_SHOTS={','.join(str(n) for n in range(30, 20000, 30))} "
            f"--entrypoint sh rrbtd6-coopgui -c 'Xvfb :9 -screen 0 1920x1080x24 >/dev/null 2>&1 & sleep 1; DISPLAY=:9 {LINUX_EXE} > /w/data/guest.log 2>&1' >/dev/null")
    step("Linux: guest joins")
    for _ in range(300):
        if any(out.glob("pc.png.*.png")): break
        if host.poll() is not None: step(f"the host closed, exit code {host.returncode:#x}"); raise SystemExit(1)
        time.sleep(1)
    else: raise SystemExit("the match never ran")
    start = time.time(); step("match running"); cut = None
    while time.time() - start < WATCH:
        ended = lines()
        if CUT and cut is None and time.time() - start >= CUT[0]:
            on(LIN, f"docker exec -u 0 {C} tc qdisc add dev eth0 root netem loss 100%"); cut = time.time()
            if CPUS: on(LIN, f"docker update --cpus {CPUS} {C}")
            step(f"Linux: network cut ({CUT[1]} s)")
        if cut and cut > 0 and time.time() - cut >= CUT[1]:
            on(LIN, f"docker exec -u 0 {C} tc qdisc del dev eth0 root"); cut = -1.0; step("Linux: network back")
        if ended == {"pc", "mac", "linux"}: step("all three at their end screen"); time.sleep(int(os.environ.get("THREE_AFTER", "10"))); lines(); break
        time.sleep(2)
    else: step("watch over without every end screen")
finally:
    if host:
        host.kill()
    on(LIN, f"docker kill {C} >/dev/null 2>&1")
    if mac: on(MAC, f"kill {mac} 2>/dev/null")
    steps.close()
    for name, m, d in (("mac", MAC, MR), ("linux", LIN, "$HOME/rrbtd6-coopflow/data")):
        subprocess.run(m+[f"cd {d} && tar cf - guest.log $(ls *-result.json 2>/dev/null) $(ls shots | sort -t. -k3 -n | tail -4 | sed 's|^|shots/|')"], stdout=open(out/f"{name}.tar", "wb"), timeout=900)
        with tarfile.open(out/f"{name}.tar") as f: f.extractall(out/name, filter="data")
        (out/f"{name}.tar").unlink(); on(m, f"rm -rf {d}/shots")
