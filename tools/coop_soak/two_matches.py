#!/usr/bin/env python3
"""Two players, two co-op matches after each other in one run, on two maps, home between them through the real buttons (macOS, Linux).

  python3 tools/coop_soak/two_matches.py <game> <data folder> <out folder> [first map] [second map]

Both programs are played from outside (renderer/src/drive.rs, with tools/match_walk.py's App). The first match's models and effects are
let go in the menu 3 s after it, so the second has to load what it needs again: its towers and pictures, and both players the same state.
Fails on a panic, a resync, a stopped match or a check. Pictures: <out>/<player>/*.png.
"""
import math, os, re, subprocess, sys, threading, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import match_walk, sweep

exe, data, out = (Path(a).resolve() for a in sys.argv[1:4])
MAPS = (sys.argv[4:6] + ["Tutorial", "InTheLoop"][len(sys.argv[4:6]):])
TILES = ["Tower2/Button", "Tower3/Button"]     # (Each player's shop tile, the same in both matches: Boomerang Monkey, Bomb Shooter.)
out.mkdir(parents=True, exist_ok=True)
mapf, inv = out/"map.txt", out/"invite.txt"
REOPEN = 9000

class Player(match_walk.App):
    def start(self):
        e = dict(os.environ, RRBTD6_AUTOTEST=str(self.out/"end.png"), RRBTD6_WINDOW=self.window, RRBTD6_FRAMES="4000000000", RRBTD6_DRIVE="1",
                 RRBTD6_FRONT="coop_lobby", RRBTD6_REAL_FX="1", RRBTD6_COOP_PLAYTEST="1", RRBTD6_COOP_TEST_PLAYERS="2", RRBTD6_COOP_DEBUG="1",
                 RRBTD6_FRONT_OPEN_AFTER=f"{REOPEN}:coop_lobby", RRBTD6_LOG_DIR=str(self.out/"logs"), **self.env)
        self.log = open(self.out/"log.txt", "w", encoding="utf-8")
        self.p = subprocess.Popen([str(self.box.exe)], cwd=self.box.dir, env=e, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.log, text=True, encoding="utf-8")
        self.read()

def fresh_invite(old, end=120):
    t = time.time()
    while time.time() - t < end:
        s = inv.read_text().strip() if inv.exists() else ""
        if s and s != old: return s
        time.sleep(.3)
    raise RuntimeError("no invite")

def put(app, i):
    """This player's own tower on the first free spot. (Both games go on meanwhile: a match waits for a game that stands still.)"""
    app.click(TILES[i])
    for r in range(0, 80, 8):
        for k in range(8 if r else 1):
            app.click(app.ground((-40, 40)[i] + r * math.cos(k * math.pi / 4), 45 + r * math.sin(k * math.pi / 4)), after=6, real=0.1)
            if not app.m("placing"): return app.until(lambda: any(t["owner"] == i for t in app.m("towers")), 20)

meet, results, errors = threading.Barrier(2, timeout=400), {}, []
def play(i):
    app = None
    try:
        d = out/f"p{i}"; d.mkdir(exist_ok=True)
        env = {"RRBTD6_COOP_HOST": "1", "RRBTD6_COOP_MAP": f"@{mapf}", "RRBTD6_COOP_INVITE_OUT": str(inv)} if i == 0 else {"RRBTD6_COOP_JOIN": f"@{inv}"}
        if i: fresh_invite("")
        app = Player(sweep.Sandbox(d, exe, data), d, f"p{i}", "1280x720", env=env)
        for n, mp in enumerate(MAPS):
            app.until(lambda: app.m() and app.has("FastFoward-Go"), 150); app.wait(3.0)
            meet.wait()
            put(app, i); app.wait(9.0); app.shot(f"match{n}")
            results[n, i] = sorted((t["id"], t["kind"], tuple(t["tiers"])) for t in app.m("towers"))
            app.check(f"match {n + 1}: both players' towers are there", len(app.m("towers")) == 2, app.m("towers"))
            meet.wait()
            if n + 1 == len(MAPS): break
            old = inv.read_text().strip()
            if i == 0: mapf.write_text(MAPS[1])
            app.key("Escape", real=1.0)
            (app.out/"pause_controls.txt").write_text("\n".join(c[0] for c in app.now["controls"]))
            app.click("HomeBtn|Buttons/Home|QuitBtn", real=1.0)
            if app.has("CommonPopup.*ConfirmButton|ConfirmButton$"): app.click("CommonPopup.*ConfirmButton|ConfirmButton$", real=1.0)
            app.until(lambda: not app.m(), 60); app.wait(6.0); app.shot("menu")
            app.check("home after the first match", not app.m())
            if i: fresh_invite(old)
            app.until(lambda: bool(app.m()), 240, real=0.0)
    except Exception as e:
        errors.append(f"player {i}: {e!r}")
        if app:
            try: app.shot("stopped"); (app.out/"stopped_controls.txt").write_text("\n".join(c[0] for c in app.now["controls"]))
            except Exception: pass
        meet.abort()
    finally:
        if app: app.close(); results[i] = app.checks

mapf.write_text(MAPS[0]); inv.unlink(missing_ok=True)
ts = [threading.Thread(target=play, args=(i,)) for i in (0, 1)]
[t.start() for t in ts]; [t.join() for t in ts]
errors += [f"match {n + 1}: the players' towers differ" for n in range(len(MAPS)) if results.get((n, 0)) != results.get((n, 1))]
for i in (0, 1):
    log = (out/f"p{i}/log.txt").read_text(errors="replace")
    errors += [f"player {i}: {l[:200]}" for l in log.splitlines() if re.search(r"panicked|Co-op stopped|couldn.t start|[Rr]esync", l)][:5]
    errors += [f"player {i}: {c}" for c in results.get(i, []) if not c[1]]
print({k: v for k, v in results.items() if isinstance(k, tuple)})
print("faults:", *(errors or ["none"]), sep="\n  "); sys.exit(1 if errors else 0)
