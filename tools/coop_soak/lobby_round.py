"""A co-op lobby round between this Windows PC (host, hidden window) and the Mac or the Linux mini PC
(guest: ROUND_GUEST=mac, the default, or linux), with each
game's own screenshots: create, join, ready, start, the guest leaves (its game closed), rejoins from
the home screen's offer, then the host leaves (its game closed).

  python tools/coop_soak/lobby_round.py <btd6-game.exe> <out folder, emptied>

Run from the repository root. Mac: ~/rrbtd6-coopflow/code/target/game/btd6-game, run from
~/rrbtd6-coopflow/round, whose local_extracted is the game's own data (an APFS clone, `cp -cR`, of a
full data folder, never the folder itself: the game writes beside its data) with this PC's six
identity files (coop_session.rs) in its game/, its game_version.json and no hosted_data_applied.json
(the identity's BTD6 version). Both sides leave the platform out (RRBTD6_COOP_ANY_PLATFORM). Shots: <out>/pc.png.<n>.png here, mac/ there (copied back); steps.txt has
each step's time. The PC data folder's own coop-rejoin.json is put back afterwards. Only processes
started here are stopped.

Linux: the game built in the rrbtd6-soak image (~/rrbtd6-coopflow/code/target/game/btd6-game) runs in
the rrbtd6-coopgui image (rrbtd6-steam:local with ALSA and GL libraries) under Xvfb (Mesa), from ~/rrbtd6-coopflow/data, a full copy of this PC's
data folder (its own, so its writes stay there). Leaving = the container killed (no goodbye).
ROUND_HOST=mac or linux hosts there instead of this PC. Each side's frame-180 result (digest) is
<side>-result.json. ROUND_MODS=a,b puts those mods (this checkout's mods/) in the room, ROUND_CUSTOM=1 Custom rules.
"""
import os, shutil, subprocess, sys, tarfile, time
from pathlib import Path
exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(); out.mkdir(parents=True, exist_ok=True)
for f in out.iterdir():
    shutil.rmtree(f) if f.is_dir() else f.unlink()
root = Path.cwd()/"local_extracted"; ticket = root/"coop-rejoin.json"
kept = ticket.read_bytes() if ticket.exists() else None
SSH = {"mac": ["ssh", "-o", "BatchMode=yes", "-i", os.path.expanduser("~/.ssh/verity_mac"), "evan@10.1.10.221"],
       "linux": ["ssh", "-o", "BatchMode=yes", "umbrel@10.1.10.222"]}
DIR = {"mac": "$HOME/rrbtd6-coopflow/round", "linux": "$HOME/rrbtd6-coopflow/data"}  # ($HOME: the remote shell expands it, also in env arguments)
GUEST = os.environ.get("ROUND_GUEST", "mac"); HOST = os.environ.get("ROUND_HOST", "pc")
if GUEST not in SSH or HOST not in ("pc", *SSH) or HOST == GUEST: raise SystemExit("ROUND_GUEST: mac or linux; ROUND_HOST: pc, mac or linux, not the guest's")
LINUX = GUEST == "linux"; NAME = GUEST.capitalize() if GUEST == "mac" else "Linux"; HNAME = {"pc": "PC", "mac": "Mac", "linux": "Linux"}[HOST]
MAC = SSH[GUEST]; R = DIR[GUEST]
def shots_for(t): return ",".join(str(n) for n in (range(30, 5000, 30) if t == "linux" else range(120, 20000, 120)))
SHOTS = shots_for("pc")
runs = 0
t0 = time.time(); steps = open(out/"steps.txt", "w")
def step(what):
    line = f"{time.time()-t0:6.1f} {what}"; print(line, flush=True); steps.write(line+"\n"); steps.flush()
def run_on(t, cmd): return subprocess.run(SSH[t]+[cmd], capture_output=True, text=True, timeout=120).stdout.strip()
def mac(cmd): return run_on(GUEST, cmd)

def remote_game(t, env, log, shot):
    """Starts a game on the Mac or the Linux mini PC; its PID (Mac) or container name (Linux)."""
    global runs; runs += 1; d = DIR[t]
    if t == "linux":
        c = f"coopround-{runs}"; e = " ".join(f"-e {k}={v}" for k, v in env.items())
        run_on(t, f"docker rm -f {c} >/dev/null 2>&1; docker run -d --rm --name {c} --user $(id -u):$(id -g) -e HOME=/tmp -v $HOME/rrbtd6-coopflow:/w -w /w/data -e RRBTD6_AUTOTEST=/w/data/shots/{shot} "
            f"-e RRBTD6_SETTINGS=/w/data/settings.json -e RRBTD6_FRAMES=1000000 -e RRBTD6_COOP_ANY_PLATFORM=1 -e RRBTD6_PRESENT_SHOTS={shots_for(t)} {e} "
            f"--entrypoint sh rrbtd6-coopgui -c 'Xvfb :9 -screen 0 960x540x24 >/dev/null 2>&1 & sleep 1; DISPLAY=:9 /w/code/target/game/btd6-game > /w/data/{log} 2>&1' >/dev/null")
        return c
    e = " ".join(f"{k}={v}" for k, v in env.items())
    return run_on(t, f"cd {d} && (env RRBTD6_AUTOTEST={d}/shots/{shot} RRBTD6_SETTINGS={d}/settings.json RRBTD6_FRAMES=1000000 "
               f"RRBTD6_COOP_ANY_PLATFORM=1 RRBTD6_PRESENT_SHOTS={shots_for(t)} {e} nohup ~/rrbtd6-coopflow/code/target/game/btd6-game > {d}/{log} 2>&1 < /dev/null & echo $!)")
def mac_game(env, log, shot): return remote_game(GUEST, env, log, shot)
def stop_on(t, g): run_on(t, f"docker kill {g} >/dev/null 2>&1" if t == "linux" else f"kill {g}")
def stop(guest): stop_on(GUEST, guest)
def alive_on(t, g): return run_on(t, f"docker ps -q -f name=^{g}$" if t == "linux" else f"kill -0 {g} 2>/dev/null && echo y") != ""

class Remote:
    """The host on the Mac or Linux, as the PC host's Popen is used."""
    def __init__(self, g): self.g = g
    def poll(self): return None if alive_on(HOST, self.g) else 1
    def kill(self): stop_on(HOST, self.g)

try:
    # The Mac's own data folder (links) and settings; its old shots and ticket gone.
    if mac(f"test -s {R}/local_extracted/game/game.json && echo y") != "y": raise SystemExit(f"no game data in the {NAME} guest's {R}/local_extracted")
    mac(f"mkdir -p {R}/shots && rm -f {R}/*-result.json {R}/shots/* {R}/local_extracted/coop-rejoin.json && cp {R}/local_extracted/settings.json {R}/settings.json")
    shutil.copy(root/"settings.json", out/"settings.json")
    su = subprocess.STARTUPINFO(); su.dwFlags |= subprocess.STARTF_USESHOWWINDOW; su.wShowWindow = 0
    room = dict(RRBTD6_FRONT="coop_lobby", RRBTD6_COOP_PLAYTEST="1", RRBTD6_COOP_TEST_PLAYERS="2", RRBTD6_COOP_HOST="1")
    if os.environ.get("ROUND_MODS"): room["RRBTD6_COOP_TEST_MODS"] = os.environ["ROUND_MODS"]
    if os.environ.get("ROUND_CUSTOM"): room["RRBTD6_COOP_CUSTOM"] = "1"
    step(f"{HNAME}: host creates the room (Co-op lobby, playtest host)")
    if HOST == "pc":
        e = os.environ.copy(); e.update(room, RRBTD6_COOP_INVITE_OUT=str(out/"invite.txt"), RRBTD6_AUTOTEST=str(out/"pc.png"), RRBTD6_SETTINGS=str(out/"settings.json"),
            RRBTD6_FRAMES="1000000", RRBTD6_PRESENT_SHOTS=SHOTS, RRBTD6_COOP_ANY_PLATFORM="1", RRBTD6_COOP_RESULT_OUT=str(out/"host-result.json"))
        host = subprocess.Popen([str(exe)], env=e, stdout=open(out/"pc.log", "w"), stderr=subprocess.STDOUT, startupinfo=su, creationflags=subprocess.CREATE_NO_WINDOW)
        def invite_text(): return (out/"invite.txt").read_text().strip() if (out/"invite.txt").exists() else ""
        def host_in_match(): return any(out.glob("pc.png.*.png"))
    else:
        hd = DIR[HOST]; hw = "/w/data" if HOST == "linux" else hd
        run_on(HOST, f"mkdir -p {hd}/shots && rm -f {hd}/shots/* {hd}/*-result.json {hd}/invite.txt {hd}/local_extracted/coop-rejoin.json && cp {hd}/local_extracted/settings.json {hd}/settings.json")
        host = Remote(remote_game(HOST, {**room, "RRBTD6_COOP_INVITE_OUT": f"{hw}/invite.txt", "RRBTD6_COOP_RESULT_OUT": f"{hw}/host-result.json"}, "host.log", "host.png"))
        def invite_text(): return run_on(HOST, f"cat {hd}/invite.txt 2>/dev/null")
        def host_in_match(): return run_on(HOST, f"ls {hd}/shots | grep -c '^host.png.'") not in ("", "0")
    while not invite_text():
        if host.poll() is not None: raise SystemExit("host closed before its invite")
        time.sleep(0.5)
    invite = invite_text(); step(f"{HNAME}: invite ready ({invite[:16]}...)")
    guest = mac_game({"RRBTD6_FRONT": "coop_lobby", "RRBTD6_COOP_PLAYTEST": "1", "RRBTD6_COOP_TEST_PLAYERS": "2", "RRBTD6_COOP_JOIN": invite, "RRBTD6_COOP_RESULT_OUT": ("/w/data" if LINUX else R)+"/guest-result.json", **({"RRBTD6_COOP_TEST_REFUSED": os.environ["ROUND_REFUSED"]} if os.environ.get("ROUND_REFUSED") else {})}, "guest.log", "mac.png")
    step(f"{NAME}: guest joins with the invite (pid {guest}); both ready, the host starts")
    # In the match: the host's shots start (RRBTD6_PRESENT_SHOTS saves frames of a match only).
    for _ in range(240):
        if host_in_match(): break
        if host.poll() is not None: raise SystemExit("host closed")
        time.sleep(1)
    else: raise SystemExit("the match never ran")
    step("match running"); time.sleep(int(os.environ.get("ROUND_STAY", "20")))  # (ROUND_STAY: seconds the guest plays before it leaves)
    stop(guest); step(f"{NAME}: guest leaves (its game closed)"); time.sleep(20)
    # The home screen's rejoin offer (a short run: its last frame is the shot, before the answer).
    # (Only a shot of the offer: no Rejoin. A run that rejoined and then ended its test would say
    # goodbye and close its own seat.)
    mac_game({"RRBTD6_FRONT": "main", "RRBTD6_FRAMES": "400"}, "offer.log", "offer.png"); time.sleep(25)
    guest = mac_game({"RRBTD6_FRONT": "main", "RRBTD6_COOP_TEST_REJOIN": "1"}, "rejoin.log", "mac2.png")
    step(f"{NAME}: game opened again (pid {guest}): home screen, rejoin offer, Rejoin after 3 s"); time.sleep(45)
    host.kill(); step(f"{HNAME}: host leaves (its game closed)"); time.sleep(30)
    stop(guest); step(f"{NAME}: closed")
finally:
    try: host.kill()
    except Exception: pass
    if kept is not None: ticket.write_bytes(kept)
    elif ticket.exists(): ticket.unlink()
    steps.close()
    for t in {GUEST, HOST} - {"pc"}:
        subprocess.run(SSH[t]+[f"cd {DIR[t]} && tar cf - shots *.log $(ls *-result.json 2>/dev/null)"], stdout=open(out/f"{t}.tar", "wb"), timeout=900)
        with tarfile.open(out/f"{t}.tar") as f: f.extractall(out/t, filter="data")
        (out/f"{t}.tar").unlink()
