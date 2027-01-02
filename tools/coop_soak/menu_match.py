"""A long match of the drawn game on Windows, macOS and Linux, with the menus used while it runs
(renderer/src/coop_play.rs plays: towers, upgrades, abilities, and pause, hotkeys, settings, upgrades,
tower and player panels through their own buttons), connections dropped and games closed and rejoined
while a menu is open; every frame's state digest compared as it goes (compare.py).

  sh C:/Users/Admin/pc_match.sh python tools/coop_soak/menu_match.py <PC data root> <out folder, emptied>

<PC data root>: a folder with btd6-game.exe and its local_extracted. The Mac plays in ~/rrbtd6-w2/round,
Linux in ~/rrbtd6-coopflow/w2data (its image rrbtd6-coopgui, under Xvfb), each with a local_extracted.
Settings (environment):
  MM_CUSTOM   the room's rules, RRBTD6_COOP_CUSTOM (round=30:cash=3000000:lives=9999999; boss:Lych:elite:cash=9999999)
  MM_MODE     its difficulty and mode, RRBTD6_COOP_MODE ("Hard HalfCash")
  MM_MAP      the map's id (SpiceIslands)        MM_HOST   who hosts (the first of MM_SIDES)
  MM_SIDES    who plays (pc mac linux); "mac linux linux2" opens no window on the PC (linux2: ~/rrbtd6-coopflow/w2data2)
  MM_ROUND    stop once this round is over (101) MM_WATCH  or after this many seconds (6300)
  MM_CHAOS_PC / _MAC / _LINUX   RRBTD6_COOP_PLAY_CHAOS (a closed game starts again and rejoins)
  MM_CAST_MAC / _LINUX / _LINUX2   "Quincy:DartMonkey,MonkeySub": the player's hero, and the Paragons it builds (RRBTD6_COOP_PLAY_CAST)
  MM_ENV      more environment for every game ("K=V K=V"), MM_ENV_PC / _MAC / _LINUX for one
  MM_LINUX_BOX, MM_LINUX_DOCKER   the Linux folder the container sees, and its docker limits
  MM_MAC_DIR (~/rrbtd6-w2/round), MM_MAC_EXE (~/rrbtd6-w2/btd6-game)             (Linux: <MM_LINUX_BOX>/w2data/btd6-game, copied to linux2's folder: the game saves beside its exe)
Result: steps.txt, <side>.log (.2, .3: after a rejoin), <side>.digests, <side>/ pictures.
"""
import json, os, shutil, subprocess, sys, tarfile, time
from pathlib import Path
import compare
E = os.environ.get
data, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(); out.mkdir(parents=True, exist_ok=True)
for f in out.iterdir(): shutil.rmtree(f) if f.is_dir() else f.unlink()
SSH = {"mac": ["ssh", "-o", "BatchMode=yes", "-o", "ServerAliveInterval=15", "-i", os.path.expanduser("~/.ssh/verity_mac"), "evan@10.1.10.221"],
       "linux": ["ssh", "-o", "BatchMode=yes", "-o", "ServerAliveInterval=15", "umbrel@10.1.10.222"]}
# (MM_LINUX_BOX: the folder on the Linux computer that the container sees as /w; MM_LINUX_DOCKER: its limits, "--memory 3g --cpus 2";
# MM_LINUX_NAME: the containers' name. Docker's own bridge network, no published port. No game asks a router for a port.)
BOX = E("MM_LINUX_BOX", "/home/umbrel/rrbtd6-coopflow")
DIR = {"mac": E("MM_MAC_DIR", "/Users/evan/rrbtd6-w2/round"), "linux": BOX + "/w2data"}
SEEN = {"mac": DIR["mac"], "linux": "/w/w2data"}  # the same folders, as the game there sees them
SIDES, C = E("MM_SIDES", "pc mac linux").split(), E("MM_LINUX_NAME", "coopmenus"); HOST = E("MM_HOST", SIDES[0])
# (linux2, linux3: more players on the Linux computer, each with a folder and container of its own.)
KIND = {s: s.rstrip("0123456789") for s in SIDES}
for s in SIDES:
    if s != KIND[s]: SSH[s], DIR[s], SEEN[s] = SSH["linux"], DIR["linux"] + s[5:], SEEN["linux"] + s[5:]
BASE = {"RRBTD6_COOP_PLAYTEST": "1", "RRBTD6_COOP_TEST_PLAYERS": str(len(SIDES)), "RRBTD6_COOP_ANY_PLATFORM": "1", "RRBTD6_COOP_NO_PORTMAP": "1", "RRBTD6_COOP_TRACE": "1", "RRBTD6_COOP_RESYNC_REPLAY": "1", "RRBTD6_COOP_DEBUG": "1", "RRBTD6_FRAMES": "100000000",
        **dict(kv.split("=", 1) for kv in E("MM_ENV", "").split())}
SIZE = {s: "960x540" if KIND[s] == "linux" else "1280x720" for s in SIDES}
ROUND, WATCH = int(E("MM_ROUND", "101")), int(E("MM_WATCH", "6300"))
def on(m, cmd):
    if m == "mac": cmd = "setopt nonomatch; " + cmd  # (zsh drops a whole command whose pattern matches nothing)
    try: return subprocess.run(SSH[m] + [cmd], capture_output=True, text=True, errors="replace", timeout=120, stdin=subprocess.DEVNULL).stdout.strip()
    except subprocess.TimeoutExpired: return ""
t0 = time.time(); steps = open(out/"steps.txt", "w", encoding="utf-8")
def step(what):
    line = f"{time.time()-t0:6.0f} {what}"; print(line, flush=True); steps.write(line + "\n"); steps.flush()
procs, runs = {}, {s: 0 for s in SIDES}
def start(side, invite=None):
    """The side's game: the room's host, a guest with the invite, or (after its first run) a rejoin from the home screen."""
    runs[side] += 1; n = runs[side]; again = n > 1
    folder = str(out/"pc") if side == "pc" else SEEN[side] + "/shots"
    e = dict(BASE, RRBTD6_COOP_PLAY=str(SIDES.index(side) * 1000 + n * 7 + int(E("MM_SEED", "1"))), RRBTD6_WINDOW=SIZE[side], RRBTD6_AUTOTEST=f"{folder}/{side}{n}.png",
             RRBTD6_SETTINGS=str(out/"settings.json") if side == "pc" else f"{SEEN[side]}/settings.json",
             RRBTD6_COOP_DIGESTS=str(out/"pc.digests") if side == "pc" else f"{SEEN[side]}/digests.log",
             RRBTD6_COOP_FRAMES=str(out/"pc.frames") if side == "pc" else f"{SEEN[side]}/frames.log")  # (the match's inputs, to play again)
    e.update(kv.split("=", 1) for kv in E(f"MM_ENV_{side.upper()}", "").split())
    if E(f"MM_CAST_{side.upper()}"): e["RRBTD6_COOP_PLAY_CAST"] = E(f"MM_CAST_{side.upper()}").partition(":")[2]
    if again: e.update(RRBTD6_FRONT="main", RRBTD6_COOP_TEST_REJOIN="1")
    else:
        e["RRBTD6_FRONT"] = "coop_lobby"
        if E(f"MM_CHAOS_{side.upper()}"): e["RRBTD6_COOP_PLAY_CHAOS"] = E(f"MM_CHAOS_{side.upper()}")
        if side == HOST:
            e.update(RRBTD6_COOP_HOST="1", RRBTD6_COOP_MAP=E("MM_MAP", "SpiceIslands"), RRBTD6_COOP_CUSTOM=E("MM_CUSTOM", "round=30:cash=3000000:lives=9999999"),
                                  RRBTD6_COOP_INVITE_OUT=str(out/"invite.txt") if side == "pc" else f"{SEEN[side]}/invite.txt")
            if E("MM_MODE"): e["RRBTD6_COOP_MODE"] = E("MM_MODE")
        else: e["RRBTD6_COOP_JOIN"] = invite
    log = f"{side}.log" + (f".{n}" if again else "")
    if side == "pc":
        su = subprocess.STARTUPINFO(); su.dwFlags |= subprocess.STARTF_USESHOWWINDOW; su.wShowWindow = 0
        procs["pc"] = subprocess.Popen([str(data/"btd6-game.exe")], cwd=data, env=dict(os.environ, **e), stdout=open(out/log, "w"), stderr=subprocess.STDOUT,
                                       startupinfo=su, creationflags=subprocess.CREATE_NO_WINDOW)
        # (A crash's calls, from the program's .pdb beside it: pc.crash.txt.)
        subprocess.Popen([sys.executable, str(Path(__file__).parents[1]/"crash_stack.py"), str(procs["pc"].pid), str(data)], stdout=open(out/"pc.crash.txt", "a"), stderr=subprocess.STDOUT, creationflags=subprocess.CREATE_NO_WINDOW)
    elif side == "mac":
        pairs = " ".join(f"'{k}={v}'" for k, v in e.items())
        on("mac", f"cd {DIR['mac']} && (nohup sh -c \"env {pairs} {E('MM_MAC_EXE', '~/rrbtd6-w2/btd6-game')} > {log} 2>&1 & echo \\$! > pid; wait \\$!; echo \\$? > exit.{n}\" >/dev/null 2>&1 < /dev/null &)")
    else:
        pairs = " ".join(f"-e '{k}={v}'" for k, v in e.items())
        on(side, f"docker rm -f {C}{side[5:]} >/dev/null 2>&1; docker run -d --rm --name {C}{side[5:]} --user $(id -u):$(id -g) -e HOME=/tmp -v {BOX}:/w -w {SEEN[side]} {E('MM_LINUX_DOCKER', '')} {pairs} --entrypoint sh rrbtd6-coopgui "
                    f"-c 'Xvfb :9 -screen 0 1920x1080x24 >/dev/null 2>&1 & sleep 1; DISPLAY=:9 nice -n 19 {SEEN[side]}/btd6-game > {log} 2>&1; echo $? > exit.{n}'")
    step(f"{side}: " + ("starts again to rejoin" if again else "hosts" if side == HOST else "joins"))
def ended(side):
    if side == "pc": return procs["pc"].poll()
    code = on(side, f"cat {DIR[side]}/exit.{runs[side]} 2>/dev/null"); return int(code) if code.lstrip("-").isdigit() else None
shown, code = {}, {}
def news(side):
    n = runs[side]; log = f"{side}.log" + (f".{n}" if n > 1 else ""); pat = "^co-op play: [dcf][^ ]* |^co-op play: |^co-op: |^autotest: restart|panicked|Co-op stopped|couldn.t start|esync"
    if side == "pc": ls = [l for l in (out/log).read_text(errors="replace").splitlines() if l.startswith(("co-op play: ", "co-op: ")) or "panicked" in l or "Co-op stopped" in l or "couldn't start" in l or "esync" in l]
    else: ls = on(side, f"grep -aE '{pat}' {DIR[side]}/{log}").splitlines()
    new = ls[shown.get((side, n), 0):]; shown[side, n] = len(ls)
    if any("panicked" in l or "couldn't start" in l for l in new): step(f"{side}: " + next(l for l in new if "panicked" in l or "couldn't start" in l)); raise SystemExit(f"{side} can't go on")
    for l in new:
        if l.startswith("co-op play: code "):
            code[side] = l.split()[-1]
            if len(set(code.values())) > 1: mixed = str(code); code.clear(); raise SystemExit(f"not the same build on every computer: {mixed}")
        if " on screen" not in l: step(f"{side}: {l[:200]}")
    return ls
def every(path):
    """Each frame's digests in a log, all of them: a frame played again (after a resync) must not hide the first time."""
    frames = {}
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            part = line.split(None, 4)
            if len(part) >= 4 and part[0].isdigit(): frames.setdefault(int(part[0]), set()).add(part[1])
    return frames
def fetch():
    for side in [s for s in SIDES if s != "pc"]:
        with open(out/f"{side}.digests", "wb") as f: subprocess.run(SSH[side] + [f"cat {DIR[side]}/digests.log 2>/dev/null"], stdout=f, stdin=subprocess.DEVNULL, timeout=300)
def check():
    if 'pc' in SIDES: (out/'pc.digests').touch()
    fetch(); logs = [compare.load(out/f"{s}.digests") for s in SIDES]; common = set.intersection(*map(set, logs))
    all_ = [every(out/f"{s}.digests") for s in SIDES]
    bad = next((f for f in sorted(common) if len(set().union(*(a[f] for a in all_))) > 1), None)
    last = max(common, default=0); round_ = int(logs[0][last][1][1:]) + 1 if common else 0
    step(f"digests: {len(common)} common frames to {last}, round {round_}, " + (f"FIRST DIFFERENCE at {bad}" if bad else "all equal")); return bad, round_
rc = 1
try:
    (out/"pc").mkdir()
    for side in [s for s in SIDES if s != "pc"]:
        on(side, f"cd {DIR[side]} && rm -rf shots && mkdir shots && rm -f digests.log *.log *.log.* exit.* invite.txt pid local_extracted/coop-rejoin.json && cp local_extracted/settings.json settings.json")
        if KIND[side] != side: on(side, f"cp {DIR[KIND[side]]}/btd6-game {DIR[side]}/btd6-game")
        hero = E(f"MM_CAST_{side.upper()}", "").partition(":")[0]
        # (The settings of a folder never opened have no hero yet: written in, not replaced.)
        if hero: on(side, f"""cd {DIR[side]} && python3 -c 'import json; s = json.load(open("settings.json")); s["hero"] = "{hero}"; json.dump(s, open("settings.json", "w"))'""")
    (data/"local_extracted"/"coop-rejoin.json").unlink(missing_ok=True); shutil.copy(data/"local_extracted"/"settings.json", out/"settings.json")
    if E("MM_CAST_PC"):
        s = json.loads((out/"settings.json").read_text(encoding="utf-8")); s["hero"] = E("MM_CAST_PC").partition(":")[0]; (out/"settings.json").write_text(json.dumps(s), encoding="utf-8")
    start(HOST)
    for _ in range(240):
        invite = (out/"invite.txt").read_text().strip() if HOST == "pc" and (out/"invite.txt").exists() else on(HOST, f"cat {DIR[HOST]}/invite.txt 2>/dev/null") if HOST != "pc" else ""
        if invite: break
        if ended(HOST) is not None: raise SystemExit("the host closed before its invite")
        time.sleep(1)
    else: raise SystemExit("no invite")
    for s in SIDES:
        if s != HOST: start(s, invite)
    began, checked = time.time(), time.time()
    while time.time() - began < WATCH:
        time.sleep(5)
        for s in SIDES:
            news(s); left = ended(s)
            if left == 3: time.sleep(4); start(s)
            elif left is not None: raise SystemExit(f"{s}: the game closed by itself, exit code {left}")
        if time.time() - checked > 60:
            checked = time.time(); bad, round_ = check()
            if bad: raise SystemExit("the games differ")
            if round_ >= ROUND: step(f"round {round_} reached"); rc = 0; break
    else: step("time is up")
except SystemExit as e: step(f"STOPPED: {e}")
finally:
    if "pc" in procs: procs["pc"].kill()
    for s in SIDES:
        if KIND[s] == "linux": on(s, f"docker kill {C}{s[5:]} >/dev/null 2>&1")
    if "mac" in SIDES: on("mac", f"kill $(cat {DIR['mac']}/pid) 2>/dev/null")
    for s in SIDES: news(s) if runs[s] else None
    for side in [s for s in SIDES if s != "pc"]:
        with open(out/f"{side}.tar", "wb") as f: subprocess.run(SSH[side] + [f"cd {DIR[side]} && tar cf - *.log* shots"], stdout=f, stdin=subprocess.DEVNULL, timeout=900)
        with tarfile.open(out/f"{side}.tar") as f: f.extractall(out/side, filter="data")
        (out/f"{side}.tar").unlink()
    if check()[0]: rc = 1
    steps.close()
sys.exit(rc)
