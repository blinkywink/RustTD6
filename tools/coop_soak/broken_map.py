"""Two hidden copies of the real program (Windows): a room on a map nobody can load, then, in the same
run, the Disconnected popup's Cancel and another match, both players at the same state at frame 180.

  python tools/coop_soak/broken_map.py <btd6-game.exe> <out folder, emptied> [reopen frame]

Run from the repository root. Shots of the message: <out>/p0.png.<frame>.png, p1. Each copy has its own
settings file; only the processes started here are stopped. The Cancel click is for a 125% display scale.
"""
import ctypes, ctypes.wintypes as w, json, os, shutil, subprocess, sys, time
from pathlib import Path
exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]); out.mkdir(parents=True, exist_ok=True)
for f in out.iterdir(): f.unlink()
root = Path.cwd()/"local_extracted"; u = ctypes.windll.user32
mapf, inv, done = out/"map.txt", out/"invite.txt", out/"done"; mapf.write_text("NoSuchMap")
su = subprocess.STARTUPINFO(); su.dwFlags |= subprocess.STARTF_USESHOWWINDOW; su.wShowWindow = 0
procs, t0 = [], time.time()
def launch(i):
    shutil.copy(root/"settings.json", out/f"settings{i}.json")
    e = os.environ.copy(); e.update(RRBTD6_FRONT="coop_lobby", RRBTD6_COOP_PLAYTEST="1", RRBTD6_COOP_TEST_PLAYERS="2", RRBTD6_TIMING="1",
        RRBTD6_COOP_TEST_DONE=str(done), RRBTD6_FRAMES="1000000", RRBTD6_AUTOTEST=str(out/f"p{i}.png"), RRBTD6_SETTINGS=str(out/f"settings{i}.json"),
        RRBTD6_COOP_RESULT_OUT=str(out/f"r{i}.json"), RRBTD6_FRONT_OPEN_AFTER=f"{REOPEN}:coop_lobby", RRBTD6_PRESENT_SHOTS=",".join(str(n) for n in range(200, REOPEN*3, 200)))
    if i == 0: e.update(RRBTD6_COOP_HOST="1", RRBTD6_COOP_MAP="@"+str(mapf), RRBTD6_COOP_INVITE_OUT=str(inv))
    else: e["RRBTD6_COOP_JOIN"] = "@"+str(inv)
    log = open(out/f"p{i}.log", "w")
    procs.append(subprocess.Popen([str(exe)], env=e, stdout=log, stderr=log, startupinfo=su, creationflags=subprocess.CREATE_NO_WINDOW))
def log(i): return (out/f"p{i}.log").read_text(errors="replace")
def wait(what, cond, s):
    end = time.time()+s
    while not cond():
        dead = [i for i, p in enumerate(procs) if p.poll() is not None]
        if dead or time.time() > end: raise SystemExit(f"FAILED waiting for {what}: exited {dead}")
        time.sleep(.2)
    print(f"{time.time()-t0:6.1f}s {what}", flush=True)
def esc(p):
    @ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def each(h, _):
        pid = w.DWORD(); u.GetWindowThreadProcessId(h, ctypes.byref(pid))
        if pid.value == p.pid:
            u.PostMessageW(h, 0x100, 0x1B, 0x00010001); time.sleep(.15); u.PostMessageW(h, 0x101, 0x1B, 0xC0010001)
        return True
    u.EnumWindows(each, 0)
def click(p, x, y):
    @ctypes.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    def each(h, _):
        pid = w.DWORD(); u.GetWindowThreadProcessId(h, ctypes.byref(pid))
        if pid.value == p.pid:
            l = y << 16 | x
            for m, k in ((0x200, 0), (0x200, 0), (0x201, 1), (0x202, 0)): u.PostMessageW(h, m, k, l); time.sleep(.2)
        return True
    u.EnumWindows(each, 0)
REOPEN = int(sys.argv[3]) if len(sys.argv) > 3 else 6000
try:
    launch(0); wait("first room", inv.exists, 90); launch(1)
    msg = "Co-op match couldn't start: map NoSuchMap"
    wait("host refuses the map", lambda: msg in log(0), 120); wait("guest refuses the map", lambda: msg in log(1), 60)
    time.sleep(12); mapf.write_text("Tutorial"); inv.unlink()
    # The Disconnected popup says why; its Cancel goes home.
    for p in procs: click(p, 542, 472)
    print("Disconnected popup's Cancel clicked", flush=True)
    wait("second room", inv.exists, 150)
    wait("both reach frame 180 of the second match", lambda: all((out/f"r{i}.json").exists() for i in (0, 1)), 180)
    time.sleep(1); a, b = (json.loads((out/f"r{i}.json").read_text()) for i in (0, 1)); print("same state:", a == b, "frame", a["frame"])
finally:
    done.touch(); time.sleep(4)
    for p in procs:
        if p.poll() is None: p.terminate()
    pass
