#!/usr/bin/env python3
"""Crash and robustness sweep of the dev build, through the autotest hooks (no input by hand).

    python -I tools/sweep.py                      # every group
    python -I tools/sweep.py --only front,maps    # some groups
    python -I tools/sweep.py --list               # the cases, not run
    python -I tools/sweep.py --match DartMonkey   # cases whose name contains this

Groups: front (every front-end screen and menu), maps (every map), modes (every mode on a few maps,
started from the front end with its popup), towers (every path to tier 5 with a crosspath, and every
Paragon), stress (three of each tier-5 tower against Hard round 78-80 for a while), dartling (two
Dartling Gunners at tier 5 among other towers on dense rounds, Impoppable), late (each Paragon on
rounds 100 and 140, each hero with two tier-5 towers on round 120, in freeplay, at speed 10 for
minutes of game time), chaos (a random place, upgrade, sell, targeting change or ability every 5
frames from a fixed seed, on a few maps and rounds), bosses (every boss family at tiers 1, 3 and 5,
normal and elite, against tier-5 towers), window (resized mid-game and on the front end),
heroes (every hero at level 20), powers (every Power used, the Powers tray), save (play a round,
continue the save; a damaged save), settings (each Advanced toggle flipped, extreme values), coop
(the offline lobby screens, the in-game co-op HUD), mods (the repo's mods, one at a time and all
together).

Each case runs alone (one game at a time, after a free-memory check) in a sandbox: a copy of the exe
beside its own local_extracted, which links the shared data folders but has its own settings,
profile, saves, mods, logs and caches, so nothing the cases do reaches the shared local_extracted.
That folder is compared before and after the sweep all the same.

A case fails on a panic or a non-zero exit, a hang (no exit within --timeout), a missing screenshot
or one of a single flat colour (with Pillow installed), a no-op (no tower placed, a Paragon or Power
not used, a save not written) or, in the long groups, memory that keeps growing.
Lines that look like problems (missing textures, errors, failures) are collected and counted across
cases. Output (default target/sweep/): report.txt, results.jsonl, the screenshots and each case's log.
Exit status 1 when any case failed.
"""
import argparse, ctypes, json, os, re, shutil, subprocess, sys, tempfile, time
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
# Folders of local_extracted the game writes to: the sandbox gets its own (empty) ones.
WRITABLE = {"saved-games", "account-cache", "cache", "online", "picture_cache", "coop-game-2-test"}
# The profile files the game writes: reset from the shared copy before each case.
STATE = ["settings.json", "settings.backup.json", "local-profile.json", "local-profile.backup.json",
         "tower-xp.json", "tower-xp.backup.json"]
PROBLEM = re.compile(r"panick|missing|error|fail|couldn't|can't|cannot|not found|unreadable|invalid|unknown|warn", re.I)
# Problem-looking lines that aren't (summaries the autotest prints).
NOT_PROBLEM = re.compile(r"^autotest: audio \(loaded, missing|Mod Editor mods imported", re.I)

FRONT = ["main", "loading", "maps", "heroes", "monkeys", "difficulty", "custommatch", "modes", "modes_hard",
         "settings", "advanced", "hotkeys", "extras", "language", "content", "creator",
         "coop_lobby", "boss_rules", "boss_elite_rules", "profile", "knowledge", "knowledge_tree", "social",
         "powers", "store", "trophy_store", "quick_match", "join_match", "jukebox", "mods", "mailbox"]


def free_mb():
    """Available physical memory in MB, None where unknown."""
    if os.name == "nt":
        class MS(ctypes.Structure):
            _fields_ = [("len", ctypes.c_ulong), ("load", ctypes.c_ulong)] + [(n, ctypes.c_ulonglong) for n in
                        ("tot", "avail", "totpf", "availpf", "totv", "availv", "ext")]
        m = MS(); m.len = ctypes.sizeof(MS)
        return m.avail >> 20 if ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(m)) else None
    try:
        return os.sysconf("SC_AVPHYS_PAGES") * os.sysconf("SC_PAGE_SIZE") >> 20
    except (ValueError, OSError, AttributeError):
        return None


def link_dir(src, dst):
    if os.name == "nt":
        subprocess.run(["cmd", "/c", "mklink", "/J", str(dst), str(src)], check=True, stdout=subprocess.DEVNULL)
    else:
        os.symlink(src, dst)


def snapshot(root):
    """The shared local_extracted's top level and saves: name -> (size, mtime)."""
    out = {}
    for p in list(root.iterdir()) + list((root / "saved-games").glob("*")):
        try:
            st = p.stat()
            out[str(p.relative_to(root))] = (st.st_size if p.is_file() else -1, int(st.st_mtime))
        except OSError:
            pass
    return out


class Sandbox:
    def __init__(self, out, exe, data):
        self.dir, self.data = out / "sandbox", data
        self.root = self.dir / "local_extracted"
        if self.dir.exists():
            self.remove()
        self.root.mkdir(parents=True)
        self.exe = self.dir / exe.name
        shutil.copy2(exe, self.exe)
        for p in data.iterdir():
            if p.is_dir():
                if p.name in WRITABLE:
                    (self.root / p.name).mkdir()
                else:
                    link_dir(p, self.root / p.name)
            else:
                shutil.copy2(p, self.root / p.name)
        self.base = {n: json.loads((data / n).read_text(encoding="utf-8")) for n in STATE if (data / n).is_file()}

    def remove(self):
        # Junctions first (rmtree would follow them into the shared data).
        root = self.dir / "local_extracted"
        if root.exists():
            for p in root.iterdir():
                if p.is_symlink() or is_junction(p):
                    os.rmdir(p) if os.name == "nt" else p.unlink()
            if any(p.is_symlink() or is_junction(p) for p in root.iterdir()):
                sys.exit(f"couldn't unlink the shared folders in {root}; not removing it")
        shutil.rmtree(self.dir)

    def reset(self, settings=None, keep_saves=False, mods=()):
        for n, v in self.base.items():
            v = json.loads(json.dumps(v))
            if n.startswith("settings") and settings:
                for k, x in settings.items():
                    if k == "advanced":
                        v.setdefault("advanced", {}).update(x)
                    else:
                        v[k] = x
            (self.root / n).write_text(json.dumps(v), encoding="utf-8")
        if not keep_saves:
            shutil.rmtree(self.root / "saved-games", ignore_errors=True)
            (self.root / "saved-games").mkdir()
        md = self.dir / "mods"
        shutil.rmtree(md, ignore_errors=True)
        md.mkdir()
        for m in mods:
            shutil.copytree(m, md / m.name)
        shutil.rmtree(self.dir / "logs", ignore_errors=True)


def is_junction(p):
    try:
        return bool(os.lstat(p).st_file_attributes & 0x400)  # FILE_ATTRIBUTE_REPARSE_POINT
    except (AttributeError, OSError):
        return False


def blank(png):
    """A screenshot of (nearly) one colour, when Pillow is there to tell."""
    try:
        from PIL import Image, ImageStat
    except ImportError:
        return False
    return ImageStat.Stat(Image.open(png).convert("L").resize((160, 90))).stddev[0] < 2.0


def cases(data, groups):
    g = json.loads((data / "game" / "game.json").read_text(encoding="utf-8"))
    towers = [s["id"] for s in g["shop"] if not s.get("hero")]
    heroes = [h["id"] for h in g["heroes"]]
    paragons = [t for t in towers if (g["tower_tiers"].get(t) or {}).get("paragon")]
    modes = list(g["modes"])
    maps = sorted(d.name for d in (data / "maps").iterdir() if (d / "map.json").is_file())
    powers = list(json.loads((data / "game" / "powers.json").read_text(encoding="utf-8")))
    mods = [d for d in (REPO / "mods").iterdir() if (d / "mod.json").is_file()]
    mods += [d for d in (REPO / "mods" / "examples").iterdir() if (d / "mod.json").is_file()]
    game = {"RRBTD6_CASH": "10000000", "RRBTD6_PLACE": "520"}
    # Water towers need water near the track: Lotus Island has it (Monkey Meadow's ponds are too small).
    water = {"MonkeySub", "MonkeyBuccaneer", "AdmiralBrickell", "Pontoon"}
    on = lambda t: {"RRBTD6_MAP": "lotusisland"} if t in water else {}
    out = []

    def add(group, name, env, **kw):
        if group in groups:
            out.append(dict(group=group, name=f"{group}/{name}", env=env, **kw))

    for s in FRONT:
        add("front", s, {"RRBTD6_FRONT": s, "RRBTD6_FRAMES": "120"})
    for m in ["pause", "upgrades", "victory", "defeat"]:
        add("front", f"menu_{m}", {"RRBTD6_MENU": m, "RRBTD6_MENU_LEAD": "60", "RRBTD6_END_T": "6", "RRBTD6_FRAMES": "120"})
    add("front", "challenge_editor", {"RRBTD6_FRONT": "main", "RRBTD6_CHALLENGE_EDITOR": "1", "RRBTD6_FRAMES": "120"})
    for sub in ["modifiers", "towers", "restrictions"]:
        add("front", f"challenge_editor_{sub}", {"RRBTD6_FRONT": "main", "RRBTD6_CHALLENGE_EDITOR": "1", "RRBTD6_CHALLENGE_SUB": sub, "RRBTD6_FRAMES": "120"})
    add("front", "settings_account", {"RRBTD6_FRONT": "settings", "RRBTD6_SETTINGS_ACCOUNT": "1", "RRBTD6_FRAMES": "120"})
    add("front", "hero_expanded", {"RRBTD6_FRONT": "heroes", "RRBTD6_HERO_EXPANDED": "1", "RRBTD6_FRAMES": "120"})
    add("front", "insta_full", {"RRBTD6_FRONT": "powers", "RRBTD6_INSTA_SAMPLE": "1", "RRBTD6_INSTA_TOWER": "DartMonkey", "RRBTD6_INSTA_FULL": "1", "RRBTD6_FRAMES": "120"})
    for m in maps:
        add("maps", m, {"RRBTD6_MAP": m, "RRBTD6_FRAMES": "90", **game})
    for m in ["tutorial", "logs", "darkcastle"]:
        for md in modes:
            add("modes", f"{m}_{md.replace(' ', '_')}",
                {"RRBTD6_FRONT": "main", "RRBTD6_FRONT_PLAY": f"{m}:{md}", "RRBTD6_MODE_POPUP": "1", "RRBTD6_FRAMES": "150"})
    for t in towers:
        for p in ["01", "12", "20"]:
            add("towers", f"{t}_{p}", {"RRBTD6_TOWERS": t, "RRBTD6_PATHS": p, "RRBTD6_FRAMES": "90", **game, **on(t)})
    for t in towers:
        for p in ["01", "12", "20"]:
            add("stress", f"{t}_{p}", {"RRBTD6_TOWERS": t, "RRBTD6_PATHS": p, "RRBTD6_ROUND": "78", "RRBTD6_FRAMES": "900", "RRBTD6_SPEED": "10",
                                       "RRBTD6_CASH": "100000000", **on(t)}, settings={"mode": "Hard"})
    fast = {"RRBTD6_SPEED": "10", "RRBTD6_LIVES": "1000000", "RRBTD6_CASH": "100000000"}
    # Dartling Gunners among other towers on dense rounds: an instant-hit pass once listed a bloon
    # twice in its collision candidates (game.rs remap_moved).
    for r in ["63", "76", "78", "95", "98"]:
        for p in ["01", "12", "20"]:
            add("dartling", f"r{r}_{p}", {"RRBTD6_TOWERS": "DartlingGunner,DartMonkey,TackShooter,SniperMonkey,DartlingGunner",
                                          "RRBTD6_PLACE": "250,330,420,520,640", "RRBTD6_PATHS": p, "RRBTD6_ROUND": r,
                                          "RRBTD6_FRAMES": "1800", **fast}, settings={"mode": "Impoppable"},
                expect=r"autotest: placed [4-9] towers", timeout=600, mem=True)
    # The window resized mid-game and on the front end (800x900, 1920x720, 1600x900), with map input
    # checked against the fitted viewport.
    for m in ["tutorial", "kartsndarts", "lotusisland"]:
        add("window", f"resize_{m}", {"RRBTD6_MAP": m, "RRBTD6_RESIZE_CHECK": "1", "RRBTD6_VIEWPORT_CHECK": "1", "RRBTD6_FRAMES": "130", **game})
    add("window", "resize_front", {"RRBTD6_FRONT": "main", "RRBTD6_RESIZE_CHECK": "1", "RRBTD6_FRAMES": "130"})
    add("window", "resize_upgrades", {"RRBTD6_MENU": "upgrades", "RRBTD6_MENU_LEAD": "20", "RRBTD6_RESIZE_CHECK": "1", "RRBTD6_FRAMES": "130"})
    # Random place / upgrade / sell / targeting / ability every 5 frames from a fixed seed: a crash
    # replays with the same RRBTD6_CHAOS (the log lists each action as "autotest: chaos frame N ...").
    chaos_maps = ["tutorial", "lotusisland", "darkcastle", "kartsndarts"]
    for seed in range(1, 21):
        add("chaos", f"seed{seed}", {"RRBTD6_CHAOS": f"{seed}:5", "RRBTD6_MAP": chaos_maps[seed % len(chaos_maps)],
                                     "RRBTD6_ROUND": str(20 + seed * 4), "RRBTD6_FRAMES": "2400", **fast},
            settings={"mode": "Impoppable"}, expect=r"autotest: chaos frame \d+ (place|upgrade).*: true", timeout=600, mem=True)
    for t in paragons:
        for r in ["100", "140"]:
            add("late", f"{t}_paragon_r{r}", {"RRBTD6_TOWERS": t, "RRBTD6_PARAGON": "1", "RRBTD6_PARAGON_DEGREE": "100",
                                               "RRBTD6_ROUND": r, "RRBTD6_FRAMES": "3600", **fast, **on(t)}, settings={"mode": "Hard"},
                expect=r"(?=[\s\S]*autotest: paragon true)(?=[\s\S]*autotest: round \d{3} )", timeout=900, mem=True)
    for h in heroes:
        add("late", f"{h}_r120", {"RRBTD6_TOWERS": f"{h},SuperMonkey,NinjaMonkey", "RRBTD6_PATHS": "01", "RRBTD6_HERO_LEVEL": "20",
                                   "RRBTD6_ROUND": "120", "RRBTD6_FRAMES": "2400", **fast, **on(h)}, settings={"mode": "Hard", "hero": h},
            expect=r"autotest: round \d{3} ", timeout=900, mem=True)
    # Every boss family at tiers 1, 3 and 5, normal and elite (RRBTD6_BOSS=<family>:<elite>:<tier>,
    # started at that tier's spawn round), against a few tier-5 towers at speed 10.
    families = sorted({re.sub(r"(Elite)?\d+$", "", k) for k in json.loads((data / "game" / "bosses.json").read_text(encoding="utf-8"))})
    for b in families:
        for elite in "01":
            for tier in "135":
                add("bosses", f"{b}{'_elite' if elite == '1' else ''}_t{tier}",
                    {"RRBTD6_BOSS": f"{b}:{elite}:{tier}", "RRBTD6_TOWERS": "SuperMonkey,NinjaMonkey,DartlingGunner", "RRBTD6_PATHS": "01",
                     "RRBTD6_FRAMES": "2400", **fast}, settings={"mode": "Hard"}, expect=r"autotest: round \d{2,3} ", timeout=900, mem=True)
    for t in paragons:
        add("towers", f"{t}_paragon", {"RRBTD6_TOWERS": t, "RRBTD6_PARAGON": "1", "RRBTD6_PARAGON_DEGREE": "100", "RRBTD6_FRAMES": "90", "RRBTD6_CASH": "100000000", **on(t)},
            expect="autotest: paragon true")
    for h in heroes:
        add("heroes", h, {"RRBTD6_TOWERS": h, "RRBTD6_PATHS": "0", "RRBTD6_HERO_LEVEL": "20", "RRBTD6_FRAMES": "120", **game, **on(h)}, settings={"hero": h})
    for p in powers:
        add("powers", p, {"RRBTD6_USE": f"power:{p}@n300", "RRBTD6_FRAMES": "120", **game, **on(p)},
            expect=r"autotest: use power:\S+ at .*: true")
    add("powers", "tray", {"RRBTD6_HUD_POWERS": "1", "RRBTD6_FRAMES": "90"})
    add("save", "play_round", {"RRBTD6_FRONT": "main", "RRBTD6_FRONT_PLAY": "tutorial:Easy", "RRBTD6_AUTOTEST_SAVES": "1", "RRBTD6_FRAMES": "5000"},
        then_file="saved-games/tutorial.json")
    add("save", "continue", {"RRBTD6_FRONT": "main", "RRBTD6_FRONT_CONTINUE": "tutorial", "RRBTD6_AUTOTEST_SAVES": "1", "RRBTD6_FRAMES": "200"}, keep_saves=True,
        expect=r"autotest: round ([2-9]|\d\d+) ")
    add("save", "continue_damaged", {"RRBTD6_FRONT": "main", "RRBTD6_FRONT_CONTINUE": "tutorial", "RRBTD6_FRAMES": "120"},
        damage="saved-games/tutorial.json")
    base = json.loads((data / "settings.json").read_text(encoding="utf-8")).get("advanced", {})
    for k, v in base.items():
        if isinstance(v, bool) and k not in ("fullscreen",):
            add("settings", f"{k}_{not v}", {"RRBTD6_FRAMES": "90", **game}, settings={"advanced": {k: not v}})
    for k, v in [("render_scale", 0.5), ("render_scale", 2.0), ("msaa", 0), ("decorations", 2), ("range_circle", 2),
                 ("bloon_scale", 2.0), ("tower_scale", 0.5), ("effects_scale", 0.0), ("fps_cap", 30)]:
        add("settings", f"{k}_{v}", {"RRBTD6_FRAMES": "90", **game}, settings={"advanced": {k: v}})
    for s in ["coop_lobby", "quick_match", "join_match"]:
        add("coop", s, {"RRBTD6_FRONT": s, "RRBTD6_FRAMES": "120"})
    add("coop", "ingame_preview", {"RRBTD6_COOP_PREVIEW": "1", "RRBTD6_FRAMES": "120", **game})
    for m in mods:
        mid = json.loads((m / "mod.json").read_text(encoding="utf-8"))["id"]
        add("mods", mid, {"RRBTD6_FRAMES": "120", **game}, settings={"mods": [mid]}, mods=[m])
        add("mods", f"{mid}_manager", {"RRBTD6_FRONT": "mods", "RRBTD6_FRAMES": "120"}, settings={"mods": [mid]}, mods=[m])
    add("mods", "all", {"RRBTD6_FRAMES": "120", **game},
        settings={"mods": [json.loads((m / "mod.json").read_text(encoding="utf-8"))["id"] for m in mods]}, mods=mods)
    return out


def run(case, box, out, args):
    shot = out / "shots" / (case["name"].replace("/", "__") + ".png")
    shot.parent.mkdir(parents=True, exist_ok=True)
    shot.unlink(missing_ok=True)
    box.reset(case.get("settings"), case.get("keep_saves") or "damage" in case, case.get("mods", ()))
    if "damage" in case:
        p = box.root / case["damage"]
        p.write_bytes(p.read_bytes()[: len(p.read_bytes()) // 2] if p.is_file() else b"{not json")
    for _ in range(120):
        mb = free_mb()
        if mb is None or mb >= args.min_free_mb:
            break
        time.sleep(5)
    else:
        return dict(name=case["name"], status="skipped", detail=f"only {mb} MB free")
    env = {k: v for k, v in os.environ.items() if not k.startswith("RRBTD6_")}
    env.update(RRBTD6_AUTOTEST=str(shot), RRBTD6_WINDOW=args.window, **case["env"])
    t0 = time.time()
    try:
        p = subprocess.run([str(box.exe)], cwd=box.dir, env=env, capture_output=True, timeout=case.get("timeout", args.timeout))
        code, log, status = p.returncode, (p.stdout + p.stderr).decode("utf-8", "replace"), None
    except subprocess.TimeoutExpired as e:
        code, log, status = None, ((e.stdout or b"") + (e.stderr or b"")).decode("utf-8", "replace"), "hang"
    logs = box.dir / "logs"
    crash = "".join(f.read_text(encoding="utf-8", errors="replace") for f in logs.glob("crash-*.txt")) if logs.is_dir() else ""
    (out / "logs").mkdir(exist_ok=True)
    (out / "logs" / (case["name"].replace("/", "__") + ".txt")).write_text(log + ("\n--- crash report ---\n" + crash if crash else ""), encoding="utf-8")
    panic = next((l for l in (crash + "\n" + log).splitlines() if "panicked" in l), "")
    if status is None:
        status = "crash" if code != 0 or panic else "no-shot" if not shot.is_file() else "ok"
    if status == "ok" and blank(shot):
        status, panic = "blank", "the screenshot is one flat colour"
    if status == "ok" and "RRBTD6_TOWERS" in case["env"] and "autotest: placed 0 towers" in log:
        status, panic = "noop", "no tower placed"
    if status == "ok" and case.get("expect") and not re.search(case["expect"], log):
        status, panic = "noop", f"no '{case['expect']}' in the log"
    if status == "ok" and case.get("then_file") and not (box.root / case["then_file"]).is_file():
        status, panic = "fail", f"{case['then_file']} not written"
    # Memory over the run ("autotest: frame N memory private X MB"): growth past the first quarter.
    mem = [int(m) for m in re.findall(r"memory private (\d+) MB", log)]
    if status == "ok" and case.get("mem") and len(mem) >= 8:
        settled = min(mem[len(mem) // 4:len(mem) // 2])
        if mem[-1] > settled + 600 and mem[-1] > settled * 1.4:
            status, panic = "memgrow", f"private memory {settled} MB -> {mem[-1]} MB"
    problems = sorted({l.strip().replace(str(box.root), "<data>")[:200] for l in log.splitlines() if PROBLEM.search(l) and not NOT_PROBLEM.search(l.strip())})
    return dict(name=case["name"], status=status, code=code, secs=round(time.time() - t0, 1), detail=panic.strip()[:300], problems=problems, peak_mb=max(mem, default=None))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--only", default="front,maps,modes,towers,stress,dartling,late,chaos,bosses,window,heroes,powers,save,settings,coop,mods")
    ap.add_argument("--match", default="")
    ap.add_argument("--exe", default=str(REPO / ("BTD6.exe" if os.name == "nt" else "BTD6")))
    ap.add_argument("--data", default=str(REPO / "local_extracted"))
    ap.add_argument("--out", default=str(REPO / "target" / "sweep"))
    ap.add_argument("--window", default="1280x720")
    ap.add_argument("--timeout", type=float, default=150)
    ap.add_argument("--min-free-mb", type=int, default=3000)
    ap.add_argument("--list", action="store_true")
    args = ap.parse_args()
    data, out = Path(args.data).resolve(), Path(args.out)
    todo = [c for c in cases(data, set(args.only.split(","))) if args.match in c["name"]]
    if args.list:
        print("\n".join(c["name"] for c in todo)); print(len(todo), "cases"); return 0
    out.mkdir(parents=True, exist_ok=True)
    # One sweep (one game) at a time on the machine: a later one waits for the lock.
    lock = Path(tempfile.gettempdir()) / "rrbtd6_sweep.lock"
    while True:
        try:
            lock.mkdir()
            break
        except FileExistsError:
            if time.time() - lock.stat().st_mtime > 6 * 3600:
                lock.rmdir()  # left behind by a sweep that was killed
                continue
            print(f"waiting for another sweep ({lock})", flush=True)
            time.sleep(30)
    try:
        before = snapshot(data)
        box = Sandbox(out, Path(args.exe), data)
        results = []
        with open(out / "results.jsonl", "w", encoding="utf-8") as f:
            for i, c in enumerate(todo, 1):
                r = run(c, box, out, args)
                results.append(r); f.write(json.dumps(r) + "\n"); f.flush()
                print(f"[{i}/{len(todo)}] {r['status']:8} {r['name']} {r.get('secs', '')}s {r.get('detail', '')}", flush=True)
        box.remove()
        after = snapshot(data)
        changed = sorted(k for k in set(before) | set(after) if before.get(k) != after.get(k))
    finally:
        lock.rmdir()
    bad = [r for r in results if r["status"] != "ok"]
    counts = {}
    for r in results:
        for p in r.get("problems", []):
            key = re.sub(r"\d+(\.\d+)?", "N", p)
            counts.setdefault(key, []).append(r["name"])
    lines = [f"{len(results)} cases, {len(bad)} not ok"] + [f"  {r['status']:8} {r['name']}: {r.get('detail', '')}" for r in bad]
    lines += ["", "Problem lines (cases):"] + [f"  {len(v):4} {k}   e.g. {v[0]}" for k, v in sorted(counts.items(), key=lambda kv: -len(kv[1]))]
    lines += ["", "Shared local_extracted changed during the sweep: " + (", ".join(changed) if changed else "nothing")]
    (out / "report.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("\n".join(lines[: 1 + len(bad)]), f"\nreport: {out / 'report.txt'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
