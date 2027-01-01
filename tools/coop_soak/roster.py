#!/usr/bin/env python3
"""Every hero with every skin, in co-op, drawn: matches of two to four real games on one computer, each player with a
different hero and skin, each placing it, levelling it to 20 and using its abilities, with towers, upgrades, Paragons and
sales beside it (renderer/src/coop_play.rs, RRBTD6_COOP_PLAY_CAST). (0.876: the first hero placed parted two players who had
chosen different ones, and the match broke for the other one; every test had the same hero on both sides.)

  python3 tools/coop_soak/roster.py <game> <out folder, emptied> <player folder> <player folder> [...]

<player folder>: a data root of its own (local_extracted). Its settings aren't used: each match has its own (hero, skin, sound off).
  ROSTER_SECS=60        each match's length once it runs      ROSTER_PASS=0   shifts the seats: 0..players-1 for every seat
  ROSTER_ONLY=Quincy    only the matches with these heroes    ROSTER_CUSTOM, ROSTER_MAP   the room's rules and map
  ROSTER_MODE="Hard Clicks"   a standard room with that difficulty and mode instead of ROSTER_CUSTOM
  ROSTER_SAME=1         every player the same hero (the control)
  ROSTER_COUNT=1        only that many matches                (Admiral Brickell's are on Downstream: Monkey Meadow has no water)
  ("1:40:close": its game is killed, starts again 5 s later and rejoins from the home screen.)
  (ROSTER_CUTS="1:15:slow": player 1's game has a third of the processor from then on.)
  ROSTER_LAG="1:300:5"  what the others send reaches player 1 300 ms late, 5 % of it three times that
  ROSTER_BUILD=1        every player builds its Monkey Knowledge models as the match loads (folders of own_builds.sh only)
  ROSTER_SLOW="1:70"    player 1 needs 70 s more to load
  ROSTER_LOSE=1         the end screens' own buttons (Continue, Restart) instead of building; with ROSTER_CUSTOM=round=60:lives=1
  ROSTER_CUTS="1:15:3,0:40:drop"   trouble: player 1's game frozen for 3 s, 15 s after the match began; player 0's connection dropped
                        at 40 s (counted in frames, ten a second). Then a resync and a hang are no fault, but everyone has to be in the
                        match at the end, with their presses taken (TAKEN) after the last trouble.
A match fails on: a panic, a game closed by itself, "Co-op stopped", a resync, a hang over 2 s, a price shown that isn't the one
charged, digests that differ, too few common frames, a hero not at level 10. Prints a line per match and its faults;
exit code 1 with any. Run it on a hidden desktop on Windows (hidden_desktop.py): the games open windows.
"""
import json, os, re, shutil, signal, subprocess, sys, time
from pathlib import Path
E = os.environ.get
exe, out, roots = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), [Path(p).resolve() for p in sys.argv[3:]]
N, SECS = len(roots), float(E("ROSTER_SECS", "60"))
if out.exists(): shutil.rmtree(out)
out.mkdir(parents=True)
data = json.loads((roots[0]/"local_extracted/ui/runtime/hero_data.json").read_text(encoding="utf-8"))
heroes = [h["id"] for h in json.loads((roots[0]/"local_extracted/game/game.json").read_text(encoding="utf-8"))["heroes"]]
def skins(h):
    more = data.get(h, {}).get("skins", [])
    return list(dict.fromkeys([h] + [s["id"] if isinstance(s, dict) else s for s in (more.values() if isinstance(more, dict) else more)]))
left = {h: skins(h) for h in heroes}
print(len(heroes), "heroes,", sum(map(len, left.values())), "skins", flush=True)
# Matches: always the heroes with the most skins left, all different; the last ones filled up with others.
matches = []
while any(left.values()):
    pick = sorted((h for h in heroes if left[h]), key=lambda h: -len(left[h]))[:N]
    cast = [(h, left[h].pop(0)) for h in pick]
    for h in heroes:
        if len(cast) < N and h not in pick: cast.append((h, skins(h)[0]))
    k = (len(matches) + int(E("ROSTER_PASS", "0"))) % N
    matches.append(cast[k:] + cast[:k])
if E("ROSTER_ONLY"): matches = [m for m in matches if {h for h, _ in m} & set(E("ROSTER_ONLY").split(","))]
if E("ROSTER_SAME"): matches = [[m[0]] * N for m in matches]
CUTS = [(int(p), float(s), w) for p, s, w in (c.split(":") for c in (E("ROSTER_CUTS") or "").split(",") if c)]
if E("ROSTER_COUNT"): matches = matches[:int(E("ROSTER_COUNT"))]
KINDS = ["DartMonkey", "BoomerangMonkey", "NinjaMonkey", "MonkeyBuccaneer"]
FAULT = re.compile(r"panicked|Co-op stopped|couldn.t start|[Rr]esync|^co-op play: (HANG|PRICE|RED)")
if CUTS: FAULT = re.compile(r"panicked|Co-op stopped|couldn.t start|^co-op play: (PRICE|RED)")

def play(i, cast):
    d = out/f"{i:02}"; d.mkdir(); procs = []
    base = {k: v for k, v in os.environ.items() if not k.startswith("RRBTD6")}
    envs = {}
    def go(p, extra):
        root = roots[p]; hero, skin = cast[p]
        (root/"local_extracted/coop-rejoin.json").unlink(missing_ok=True)
        (d/f"{p}.settings.json").write_text(json.dumps({"hero": hero, "hero_skins": {hero: skin}, "volumes": [0, 0, 0]}))
        e = dict(base, RRBTD6_SETTINGS=str(d/f"{p}.settings.json"), RRBTD6_AUTOTEST=str(d/f"{p}.png"), RRBTD6_FRONT="coop_lobby",
                 RRBTD6_FRAMES="100000000", RRBTD6_COOP_PLAYTEST="1", RRBTD6_COOP_TEST_PLAYERS=str(N), RRBTD6_COOP_DEBUG="1",
                 RRBTD6_WINDOW="960x540", RRBTD6_LOG_DIR=str(d/f"logs{p}"), RRBTD6_COOP_PLAY=str(1000 * i + p + 1),
                 RRBTD6_COOP_PLAY_CAST=KINDS[p % 4], RRBTD6_COOP_DIGESTS=str(d/f"{p}.digests"),
                 RRBTD6_COOP_RESULT_OUT=str(d/f"{p}.json"), **extra)
        drops = [f"drop@{int(s * 10)}" for q, s, w in CUTS if q == p and w == "drop"]
        for q, lag in (x.split(":", 1) for x in (E("ROSTER_LAG") or "").split(",") if x):
            if int(q) == p: e["RRBTD6_COOP_TEST_LAG"] = lag
        if drops: e["RRBTD6_COOP_PLAY_CHAOS"] = ",".join(drops)
        if E("ROSTER_LOSE"): e["RRBTD6_COOP_PLAY_LOSE"] = "1"
        for q, s in (x.split(":") for x in (E("ROSTER_SLOW") or "").split(",") if x):
            if int(q) == p: e["RRBTD6_COOP_TEST_SLOW_LOAD"] = s
        if E("ROSTER_BUILD"):
            assert not (root/"local_extracted/game").is_symlink(), "a shared game folder"
            for f in (root/"local_extracted/game").glob("game_mk*"): f.unlink()
        envs[p] = e
        procs.append(subprocess.Popen([str(exe)], cwd=root, env=e, stdout=open(d/f"{p}.log", "w"), stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL))
    def again(p):
        e = dict(envs[p], RRBTD6_FRONT="main", RRBTD6_COOP_TEST_REJOIN="1")
        for k in ("RRBTD6_COOP_HOST", "RRBTD6_COOP_JOIN", "RRBTD6_COOP_INVITE", "RRBTD6_COOP_INVITE_OUT", "RRBTD6_COOP_PLAY_CHAOS"): e.pop(k, None)
        procs[p] = subprocess.Popen([str(exe)], cwd=roots[p], env=e, stdout=open(d/f"{p}.log", "a"), stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
    def log(p): return (d/f"{p}.log").read_text(errors="replace") if (d/f"{p}.log").exists() else ""
    def frames(p):
        f = d/f"{p}.digests"
        return dict(l.split(" ", 1) for l in f.read_text().splitlines() if l.count(" ") >= 5) if f.exists() else {}
    def alive(): return all(q.poll() is None for q in procs)
    bad = []
    try:
        rules = {"RRBTD6_COOP_MODE": E("ROSTER_MODE")} if E("ROSTER_MODE") else {"RRBTD6_COOP_CUSTOM": E("ROSTER_CUSTOM", "round=30:cash=3000000:lives=9999999")}
        go(0, {"RRBTD6_COOP_HOST": "1", "RRBTD6_COOP_MAP": E("ROSTER_MAP", "Downstream" if any(h == "AdmiralBrickell" for h, _ in cast) else "Tutorial"), "RRBTD6_COOP_INVITE_OUT": str(d/"invite"), **rules})
        t = time.time()
        while time.time() - t < 120 and alive() and not ((d/"invite").exists() and (d/"invite").stat().st_size): time.sleep(.3)
        if not (d/"invite").exists(): return ["no invite: " + log(0)[-200:]]
        for p in range(1, N): go(p, {"RRBTD6_COOP_JOIN": (d/"invite").read_text().strip()})
        t = time.time()
        while time.time() - t < 330 and alive() and not all((d/f"{p}.digests").exists() for p in range(N)): time.sleep(.5)
        if E("ROSTER_BUILD") or E("ROSTER_SLOW"): print(f"      all in the match {time.time() - t:.0f} s after the last one joined; own builds: {[len(re.findall('models rebuilt: true', log(p))) for p in range(N)]}", flush=True)
        t = time.time()
        marks, over = None, max([s + (12 if w == "drop" else (40 if w == "close" else 20 if w == "slow" else float(w) + 12)) for _, s, w in CUTS] or [0])
        todo = sorted((s, k, p) for p, s, w in CUTS if w not in ("drop", "slow", "close") for s, k in ((s, "STOP"), (s + float(w), "CONT")))
        closes = sorted((s, k, p) for p, s, w in CUTS if w == "close" for s, k in ((s, "kill"), (s + 5, "again")))
        while time.time() - t < SECS and (alive() or closes and closes[0][1] == "again") and not any("Co-op stopped" in log(p) for p in range(N)):
            if CUTS and marks is None and time.time() - t > over: marks = [log(p) for p in range(N)]
            while todo and time.time() - t >= todo[0][0]:
                _, k, p = todo.pop(0); procs[p].send_signal(getattr(signal, "SIG" + k))
            while closes and time.time() - t >= closes[0][0]:
                _, k, p = closes.pop(0)
                if k == "kill": procs[p].kill(); procs[p].wait()
                else: again(p)
            slow = [procs[p] for p, s, w in CUTS if w == "slow" and time.time() - t >= s]
            for q in slow: q.send_signal(signal.SIGSTOP)
            time.sleep(.2)
            for q in slow: q.send_signal(signal.SIGCONT)
            if slow: time.sleep(.1)
        if CUTS:
            for p in range(N):
                taken = [int(n) for n in re.findall(r"TAKEN (\d+) by", log(p))]
                before = [int(n) for n in re.findall(r"TAKEN (\d+) by", (marks or [""] * N)[p])]
                print(f"      player {p}: {(before or [0])[-1]} actions taken by the last trouble, {(taken or [0])[-1]} in all, {len(re.findall('connection to the host dropped', log(p)))} reconnects", flush=True)
                if len(taken) <= len(before) or taken[-1] <= (before or [0])[-1] + 5: bad.append(f"player {p}'s presses are no longer taken")
        bad += [f"player {p} closed by itself, code {q.returncode}" for p, q in enumerate(procs) if q.poll() is not None]
    finally:
        for q in procs:
            if q.poll() is None: q.kill()
        for q in procs: q.wait()
    for p in range(N):
        bad += [f"player {p}: {l[:220]}" for l in log(p).splitlines() if FAULT.search(l)]
        bad += [f"player {p}: {f.name}" for f in (d/f"logs{p}").glob("crash-*")]
    logs = [frames(p) for p in range(N)]; common = sorted(set.intersection(*map(set, logs)), key=int)
    diff = next((f for f in common if len({l[f] for l in logs}) > 1), None)
    if diff: bad.append(f"the games differ from frame {diff}: " + " | ".join(l[diff][65:] for l in logs))
    if len(common) < 200: bad.append(f"only {len(common)} common frames")
    for p, (h, _) in enumerate(cast):
        if not E("ROSTER_MODE") and not E("ROSTER_LOSE") and f"co-op play: first {h}-level10" not in log(p): bad.append(f"player {p}'s {h} never reached level 10")
    seen = {}
    for b in bad: seen.setdefault(re.sub(r"\d+", "#", b), []).append(b)
    print(f"{i:02} {'FAIL' if bad else 'ok  '} {len(common)} frames to {common[-1] if common else 0}: " + ", ".join(f"{h}/{s}" for h, s in cast), flush=True)
    return [v[0] + (f" (x{len(v)})" if len(v) > 1 else "") for v in seen.values()][:8]

failed = 0
for i, cast in enumerate(matches):
    for b in play(i, cast):
        failed += 1; print("     ", b, flush=True)
print(f"{len(matches)} matches, {failed} faults"); sys.exit(bool(failed))
