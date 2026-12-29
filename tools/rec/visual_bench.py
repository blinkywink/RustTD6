"""Pictures of every tower alone, the real game beside ours, compared pixel by pixel.

    python tools/rec/visual_bench.py gen <out dir> [--towers a,b] [--heroes] [--paragons]     scenario files (one per tower and tier)
    python tools/rec/visual_bench.py gen-abilities <out dir> --data <game.json> [--towers a,b]   every ability of the tier 5s, paragons and
                                                                                 heroes (level 20), cast at a fixed step, pictures until it is over
    python tools/rec/visual_bench.py ours <rec dir> <out dir> <exe folder> <exe>  our pictures of the same moments
    python tools/rec/visual_bench.py fires <rec dir> <ours dir>                   beside each recording, when ours (VB_DUMP=1) first asks for each effect: the next
                                                                                 `ours` then waits as long for its first load as the real game did
    python tools/rec/visual_bench.py table <rec dir> <ours dir> [--limit <table of two real runs>]   worst first

Record the files with tools/mod/record.sh (RECORD_SPEED=1, copies from outside tools/mod/scenarios). Each scene: Monkey Meadow (Logs for
water towers), the same round, pictures at the shot, in flight, at the impact and at the pop (the recorder's event_fire / event_hit).
Both sides: one clock, one seed, the Full textures without mips (docs/dev/research/unity-particles.md).
`table` with a second recording of the same scenes instead of ours gives the noise two real runs have.
"""
import glob
import json
import os
import re
import subprocess
import sys

TOWERS = """Alchemist BananaFarm BeastHandler Bloonscrapper BombShooter BoomerangMonkey DartMonkey DartlingGunner Desperado Druid EngineerMonkey
GlueGunner HeliPilot IceMonkey Mermonkey MonkeyAce MonkeyBuccaneer MonkeySub MonkeyVillage MortarMonkey NinjaMonkey Skywarden SniperMonkey
SpikeFactory SuperMonkey TackShooter WizardMonkey""".split()
HEROES = """AdmiralBrickell Adora Benjamin CaptainChurchill Corvus DanDMonke Etienne Ezili Geraldo Gwendolin ObynGreenfoot PatFusty Psi Quincy
Rosalia Sauda Silas StrikerJones""".split()
PARAGONS = """BombShooter BoomerangMonkey DartMonkey Druid EngineerMonkey IceMonkey MonkeyAce MonkeyBuccaneer MonkeySub NinjaMonkey SniperMonkey
SpikeFactory TackShooter WizardMonkey""".split()
WATER = {"MonkeySub", "MonkeyBuccaneer", "Mermonkey", "AdmiralBrickell"}
LEVELS = (1, 3, 7, 10, 14, 20)
AT = re.compile(r"(.+)_(\d+)\.png$")


def scene(tower, name, tid, level=0):
    m, x, y = ("Logs", -9, 9) if tower == "AdmiralBrickell" else ("Logs", -2.8, 3.0) if tower in WATER else ("Tutorial", -112.82, -30.9)
    t = {"id": tid, "x": x, "y": y}
    if level:
        t["level"] = level
    return {"name": name, "map": m, "difficulty": "Medium", "mode": "Standard", "round": 35, "frames": 900, "cash": 10000000, "fast": False,
            "seed": 699336078, "quit": True, "towers": [t], "visual_seed": 1, "start_phase": 40, "full_textures": True,
            "shots": [120], "event_fire": [0, 1, 6], "event_hit": [0, 1, 4, 12]}


def paragon(tower):
    """The three tier 5s, made a paragon at once; pictures from its first shot 200 steps on (the transformation is over)."""
    s = scene(tower, f"vb_{tower}_paragon", f"{tower}-500")
    a = s["towers"][0]
    a["upgrades"] = [{"frame": 5, "path": 3}]
    s["towers"] += [dict(id=f"{tower}-{c}", x=a["x"] + dx, y=a["y"] + dy) for c, dx, dy in (("050", 26, 0), ("005", 0, -26))]
    s.update(event_from=200, frames=1500, round=45, shots=[30, 60, 120, 200])
    return s


def gen(out, towers, heroes, paragons=False):
    os.makedirs(out, exist_ok=True)
    n = 0
    for t in [t for t in TOWERS + HEROES * heroes if not towers or t in towers]:
        if t in HEROES:
            todo = [(f"vb_{t}_l{k:02}", t, k) for k in LEVELS]
        else:
            codes = ["000"] + ["".join(str(k * (p == q)) for q in range(3)) for p in range(3) for k in range(1, 6)]
            todo = [(f"vb_{t}_{c}", f"{t}-{c}" if c != "000" else t, 0) for c in codes]
        for name, tid, lv in todo:
            json.dump(scene(t, name, tid, lv), open(os.path.join(out, name + ".json"), "w", newline="\n"), indent=1)
            n += 1
    for t in [t for t in PARAGONS * paragons if not towers or t in towers]:
        json.dump(paragon(t), open(os.path.join(out, f"vb_{t}_paragon.json"), "w", newline="\n"), indent=1)
        n += 1
    print(n, "scenes")


def gen_abilities(out, data, towers):
    """One scene per tier 5 with an ability, paragon and hero (level 20): ability k is cast 240 + 480 k steps in (cooldown ignored)."""
    os.makedirs(out, exist_ok=True)
    tiers = json.load(open(data, encoding="utf-8"))["tower_tiers"]
    after, n = (1, 3, 6, 10, 15, 22, 30, 45, 60, 90, 120, 180, 240, 330, 420), 0

    def first(o):
        """The first `abilities` list with something in it."""
        if isinstance(o, dict):
            if o.get("abilities"):
                return o["abilities"]
            o = o.values()
        return next((a for v in o if isinstance(v, (dict, list)) for a in [first(v)] if a), None) if not isinstance(o, str) else None

    for t in [t for t in TOWERS + HEROES if not towers or t in towers]:
        d = tiers[t]
        todo = [("l20", scene(t, "", t, 20), d["tiers"].get("2000"))] if t in HEROES else \
            [(c, scene(t, "", f"{t}-{c}"), d["tiers"].get(c)) for c in ("500", "050", "005")]
        if t in PARAGONS:
            todo.append(("paragon", paragon(t), d["paragon"]))
        for name, s, tier in todo:
            cast = [a["name"] for a in first(tier or {}) or []]
            if not cast:
                continue
            at = [240 + 480 * k for k in range(len(cast))]
            s["towers"][0]["abilities"] = [{"frame": f, "index": k, "force": True} for k, f in enumerate(at)]
            for k in ("event_fire", "event_hit", "event_from"):
                s.pop(k, None)
            more = (900, 1490, 1500, 1520, 1540, 1558, 1562) * (t == "IceMonkey" and name == "paragon")  # Eclipse's night: 5 + 20 + 1 s
            s.update(name=f"va_{t}_{name}", round=45, frames=at[-1] + (after + more)[-1] + 20, shots=[f + k for f in at for k in after + more])
            json.dump(s, open(os.path.join(out, s["name"] + ".json"), "w", newline="\n"), indent=1)
            print(s["name"], *(f"{f}:{c}" for f, c in zip(at, cast)))
            n += 1
    print(n, "scenes")


def moments(rec):
    """{shot: sim step} and the sim step of the visual restart."""
    at = {}
    for l in open(rec[:-4] + ".fx", errors="replace"):
        if l.startswith("VT "):
            f = l.split()
            at[int(f[1])] = int(f[-1])
    first = next((int(l.split()[1]) for l in open(rec, errors="replace") if l.startswith("F ")), None)
    start = first
    for l in open(rec[:-4] + ".fx", errors="replace"):
        if l.startswith("VC "):   # shot, clock, drawn frames since the restart (one step each)
            _, s, _, n = l.split()
            if int(s) in at:
                start = at[int(s)] - int(n)
                break
    return at, start


# How far (degrees) the real rotor turned on while the recorder held the simulation before the visual restart: measured in the pictures.
# (Two numbers: the second for the rotors that turn the other way, a Chinook's rear one.)
SPIN = {"vb_HeliPilot_000": "-32", "vb_HeliPilot_005": "60,-15", "vb_HeliPilot_050": "9,-12", "vb_HeliPilot_500": "-30"}


def real_clock(fx):
    """"step seconds,...": the capture's wall clock at its pictures (VT), for what runs on unscaled time."""
    out = []
    if os.path.exists(fx):
        with open(fx, encoding="utf-8", errors="replace") as f:
            for line in f:
                if line.startswith("VT "):
                    a = line.split()
                    if len(a) > 7 and (not out or int(a[-1]) > out[-1][0]):
                        out.append((int(a[-1]), a[6]))
    return ",".join(f"{s} {t}" for s, t in out)


def shader_time(fx):
    """The real game's shader clock at step 0, for shaders that move with time. The recorder's visual_seed restarts _Time at 100 s on its first
    frame: the capture's first `VC` line has it (`VT`'s last column is the step). Without one, Time.time from the `VT` line."""
    if os.path.exists(fx):
        vt = None
        with open(fx, errors="replace") as f:
            for l in f:
                v = l.split()
                if l.startswith("VT "):
                    if vt:
                        break
                    vt = float(v[4]), int(v[-1]) / 60
                elif l.startswith("VC ") and vt:
                    return float(v[2]) - vt[1]
        if vt:
            return vt[0] - vt[1]
    return None


def first_waits(fx):
    """How many steps each effect prefab's first load took in the real recording: {prefab: steps}. The loads take 1 to 5 steps, whatever
    the disk gives (the same scene recorded twice differs), so ours is given the real ones where they aren't the usual 2: <name>.waits.json
    beside the recording, written by `fires`."""
    p = fx[:-3] + ".waits.json"
    waits = json.load(open(p)) if os.path.exists(p) else {}
    # (A sub-tower's model and the systems in its prefab are one object: the Phoenix. The model is asked for before the step's update, the
    # systems after it: one step less.)
    for k in [k for k in waits if k.startswith("sub_")]:
        waits.setdefault("display:" + k[4:], max(waits[k] - 1, 0))
    return waits


def ages(fx, real):
    """{(sim step, system path): the systems' clocks there} of a recording's .fx or of our FXDUMP."""
    out, step = {}, 0
    for line in open(fx, errors="replace"):
        f = line.split()
        if real and f[:1] == ["VT"]:
            step = int(f[-1])
        elif real and f[:1] == ["VP"] and "/Objects/" in f[1]:
            out.setdefault((step, f[1].split("/Objects/")[1].replace("(Clone)", "")), []).append(float(f[4]))
        elif not real and f[:1] and f[0] in ("J", "K", "U"):
            step = int(f[1])
        elif not real and f[:1] == ["S"]:
            out.setdefault((step, f[1]), []).append(float(f[2]))
    return out


def fires(recs, dumps):
    """Writes <name>.waits.json beside each recording from our FXDUMP of it made without one: the first shots' effects whose systems are all
    the same number of steps younger or older than the real ones (system by system: each has its own clock)."""
    import collections
    for fx in glob.glob(os.path.join(dumps, "*.fx")):
        name = os.path.basename(fx)[:-3]
        rec, first, first_wait = os.path.join(recs, name + ".fx"), {}, {}
        if not os.path.exists(rec):
            continue
        for line in open(fx, errors="replace"):
            if line.startswith("M "):
                p = line.split()
                if (int(p[1]) > 41 or int(p[1]) == 0) and not p[2].startswith(("air_", "sub_", "tier_", "pet_")):
                    first.setdefault(re.sub(r"^(proj|fx)_", "", p[2]), (p[2], int(p[1]), int(p[3])))
        mine, off = ages(fx, False), collections.defaultdict(collections.Counter)
        for (step, path), r in ages(rec, True).items():
            o, k = mine.get((step, path), []), path.split("/")[0]
            if k in first and len(o) == len(r) and step < max(first[k][1], 40) + 40:
                off[k].update(round((x - y) * 60) for x, y in zip(sorted(r), sorted(o)))
        # (Sub-towers' models, `D step name wait` in ours: when their first clip starts.)
        subs, vt = {}, None
        for line in open(fx, errors="replace"):
            if line.startswith("D "):
                p = line.split()
                subs.setdefault(p[2], int(p[1]))
        for line in open(rec, errors="replace") if subs else ():
            p = line.split()
            if p[:1] == ["VT"]:
                vt = int(p[-1])
            elif p[:1] == ["VL"] and "/Objects/" in p[1]:
                n = p[1].split("/Objects/")[1].split("(Clone)")[0]
                if n in subs and "Placement" in p[3] and subs[n] > 41:
                    w = vt - round(float(p[4]) * 60) - subs.pop(n)
                    if 1 <= w <= 6 and w != 2:
                        first_wait["display:" + n] = w
        # (Shots, `J step uid x z height age yaw name` in ours: their display's systems start with it, whether they show anything or not.)
        shots, clocks = {}, {}
        for line in open(fx, errors="replace"):
            if line.startswith("J "):
                p = line.split()
                shots.setdefault(p[8], int(p[1]) - round(float(p[6])) - 1)
        for (step, path), r in ages(rec, True).items():
            n = path.split("/")[0]
            if shots.get(n, 0) > 41 and "proj_" + n not in off:
                clocks.setdefault(n, {}).setdefault(step, []).append(round(max(r) * 60))
        for n, at in clocks.items():
            step = min(at)
            c, k = collections.Counter(at[step]).most_common(1)[0]
            w = step - c - shots[n]
            if k == len(at[step]) and w != 2 and 1 <= w <= 6:
                first_wait["shot:" + n] = w
        # (Mesh shots and the pop star have no systems, but the recording's `VN` lines say in which steps the first one is there and in which
        # not yet: that bounds its load. The usual time where it fits.)
        there, alive, pop, vt = collections.defaultdict(set), collections.defaultdict(set), None, None
        for line in open(rec, errors="replace"):
            p = line.split()
            if p[:1] == ["VT"]:
                vt = int(p[-1])
                there["."].add(vt)
            elif p[:1] == ["VN"] and "/Objects/" in p[1]:
                there[p[1].split("/Objects/")[1].split("(Clone)")[0]].add(vt)
        for line in open(fx, errors="replace"):
            if line.startswith("J "):
                p = line.split()
                alive[p[8]].add(int(p[1]))
            elif line.startswith("P ") and pop is None:
                pop = int(line.split()[1])
        firsts = [(n, "shot:" + n, b + 1, 2, alive[n]) for n, b in shots.items() if b > 41 and n != "-" and n not in clocks and "proj_" + n not in off]
        for n, key, born, usual, live in firsts + ([("Pop", "Pop", pop, 1, set(range(pop, pop + 7)))] if pop else []):
            seen = [k - born for k in there["."] if 0 <= k - born <= 6 and k in live]
            hi = min([d for d in seen if born + d in there[n]], default=6)
            lo = max([d + 1 for d in seen if born + d not in there[n] and d < hi], default=0)
            w = min(max(usual, lo), hi)
            if w != usual and lo <= hi:
                first_wait[key] = max(w, 0 if key == "Pop" else 1)
        # (A fullscreen effect has no systems; its Animator's `VA` clock starts with it: Psi's scream.)
        vt = None
        for line in open(rec, errors="replace"):
            p = line.split()
            if p[:1] == ["VT"]:
                vt = int(p[-1])
            elif p[:1] == ["VA"] and "/Scene/" in p[1] and len(p) > 6 and float(p[6]) == 1:
                n = p[1].split("/Scene/")[1].split("(Clone)")[0]
                if n in first and n not in off and 0 <= vt - first[n][1] <= 40 and float(p[4]) < 1:
                    w = vt - round(float(p[4]) * float(p[5]) * 60) - first[n][1]
                    if first[n][0] not in first_wait and 0 <= w <= 6:
                        first_wait[first[n][0]] = w
        # (A picture made with waits already keeps them.)
        waits = {k: w for k, w in first_waits(rec).items() if re.sub(r"^(proj|fx)_", "", k) in off or k.startswith("display:")} | first_wait
        for k, c in off.items():
            (d, n), wait = c.most_common(1)[0], first[k][2]
            if d and n * 2 > sum(c.values()) and 0 <= wait - d <= 6:
                waits[first[k][0]] = wait - d
        p = os.path.join(recs, name + ".waits.json")
        if waits:
            json.dump(waits, open(p, "w"))
            print(name, waits)
        elif os.path.exists(p):
            os.remove(p)


def visual_seed(fx):
    """The recording's `visual_seed` (the second seed of a scene has 2), found from its particle systems' seeds: SimRecorder's
    SeedOf, FNV-1a of the path below the prefab root, then of the seed. 1 without any."""
    votes = {}
    for line in open(fx, errors="replace") if os.path.exists(fx) else ():
        if not line.startswith("VP "):
            continue
        path, seed = line.split(" ", 3)[1:3]
        cut = 0
        for m in re.finditer(r"\(Clone\)", path):
            cut = path.rfind("/", 0, m.start()) + 1
        h = 2166136261
        for ch in path[cut:].replace("(Clone)", ""):
            h = (h ^ (ord(ch) & 255)) * 16777619 & 0xFFFFFFFF
        for n in range(1, 10):
            if (h ^ n) * 16777619 & 0xFFFFFFFF == int(seed):
                votes[n] = votes.get(n, 0) + 1
        if sum(votes.values()) >= 20:
            break
    return max(votes, key=votes.get, default=1)


def ours(recs, out, folder, exe):
    out, folder = os.path.abspath(out), os.path.abspath(folder)
    os.makedirs(out, exist_ok=True)
    for rec in sorted(glob.glob(os.path.join(recs, "*.rec"))):
        name = os.path.basename(rec)[:-4]
        at, start = moments(rec)
        sc = re.search(r" map=(\S+)", open(rec, errors="replace").readline()).group(1).lower()
        want = {s: e for s, e in at.items() if not os.path.exists(os.path.join(out, f"{name}_{s}.png"))}
        if not want:
            continue
        env = dict(os.environ, RRBTD6_SIMSHOTS=",".join(map(str, sorted(want.values()))), RRBTD6_SIMFRAMES=str(max(want.values()) + 1),
                   RRBTD6_AUTOTEST=os.path.join(out, name + ".tmp.png"), RRBTD6_WINDOW="1920x1080", RRBTD6_SPEED="1", RRBTD6_PLAY_REC=os.path.abspath(rec),
                   RRBTD6_PLAY_LEAD="100000", RRBTD6_REC_DATA=os.path.join(folder, "local_extracted"), RRBTD6_MAP=sc, RRBTD6_NOSELECT="1",
                   RRBTD6_DECORATIONS="3", RRBTD6_NO_MIPS="1", RRBTD6_VISUAL_SEED=str(visual_seed(rec[:-4] + ".fx")), RRBTD6_VISUAL_START=str(start))
        if os.environ.get("VB_DUMP"):
            env["RRBTD6_FXDUMP"] = os.path.join(out, name + ".fx")
        if os.path.exists(rec[:-4] + ".fx"):
            env["RRBTD6_REAL_PLACES"] = os.path.abspath(rec[:-4] + ".fx")
        t0 = shader_time(rec[:-4] + ".fx")
        if t0 is not None:
            env["RRBTD6_SHADER_TIME"] = str(t0)
        clock = real_clock(rec[:-4] + ".fx")
        if clock:
            env["RRBTD6_REAL_CLOCK"] = clock
        waits = first_waits(rec[:-4] + ".fx")
        if waits:
            env["RRBTD6_FIRST_WAITS"] = os.path.join(out, name + ".waits.json")
            with open(env["RRBTD6_FIRST_WAITS"], "w") as f:
                json.dump(waits, f)
        if name in SPIN and "RRBTD6_SPIN_OFFSET" not in env:
            env["RRBTD6_SPIN_OFFSET"] = str(SPIN[name])
        with open(os.path.join(out, name + ".log"), "w") as log:
            try:
                subprocess.run([os.path.join(folder, exe)], cwd=folder, env=env, stdout=log, stderr=log, timeout=2400)
            except subprocess.TimeoutExpired:
                print(name, "stopped after 40 minutes: its pictures so far are kept")
        for s, e in want.items():
            p = os.path.join(out, f"{name}.tmp_{e}.png")
            if os.path.exists(p):
                os.replace(p, os.path.join(out, f"{name}_{s}.png"))
        if os.path.exists(os.path.join(out, name + ".tmp.png")):
            os.remove(os.path.join(out, name + ".tmp.png"))
        print(name, len(want))


def field(f):
    """The playing field of a picture without the shop panel, the counters along the top and the mouse pointer the recorder leaves in the
    middle and the ability buttons at the bottom left (black in all)."""
    import numpy as np
    from PIL import Image
    p = np.array(Image.open(f).convert("RGB")).astype(np.int16)
    p[:66] = 0
    p[522:606, 936:1022] = 0
    p[868:, :700] = 0  # the ability buttons: they slide in on the interface's own clock while the first shots fly
    return p[:, 25:1645]


def grounds(files):
    """The empty map per map: the median over up to 15 scenes' pictures (a tower and its shots cover little of each)."""
    import numpy as np
    by = {}
    for f in files:
        rec = AT.match(f).group(1) + ".rec"
        if os.path.exists(rec):
            by.setdefault(re.search(r" map=(\S+)", open(rec, errors="replace").readline()).group(1), {}).setdefault(rec, f)
    out = {}
    for m, one in by.items():
        take = list(one.values())
        if len(take) >= 5:
            g = np.median(np.stack([field(f) for f in take[:: max(1, len(take) // 15)][:15]]), axis=0)
            out.update({rec[:-4]: g for rec in one})
    return out


def diff(a, b, ground=None):
    """Percent of pixels identical, and off by more than 8, 32, 96; then, with the empty map known, the percent off by more than 32 among
    those that anything but the map covers in either picture (a lone tower covers 1 % of the field)."""
    import numpy as np
    p, q = field(a), field(b)
    d = np.abs(p - q).max(2)
    row = [100 * float(x) for x in ((d == 0).mean(), (d > 8).mean(), (d > 32).mean(), (d > 96).mean())]
    if ground is not None:
        on = (np.abs(p - ground).max(2) > 12) | (np.abs(q - ground).max(2) > 12)
        row.append(100 * float((d[on] > 32).mean()) if on.any() else 0.0)
    return row


def table(real, mine, limit):
    lim = {}
    if limit:
        for l in open(limit):
            f = l.split()
            if len(f) >= 5 and f[0] != "picture":
                lim[f[0]] = float(f[-1])
    pairs = [a for a in glob.glob(os.path.join(real, "*.png")) if AT.match(a) and os.path.exists(os.path.join(mine, os.path.basename(a)))]
    ground = grounds(pairs)
    rows = [(os.path.basename(a)[:-4], diff(a, os.path.join(mine, os.path.basename(a)), ground.get(AT.match(a).group(1)))) for a in pairs]
    rows.sort(key=lambda r: -r[1][-1])
    print("picture same% >8% >32% >96% covered>32%" + (" (over: the last column above two real runs')" if lim else ""))
    for n, d in rows:
        print(n, *(f"{x:.2f}" for x in d), *(["over"] if n in lim and d[-1] > lim[n] else []))


if __name__ == "__main__":
    a = sys.argv[1:]
    opt = {k: a[a.index(k) + 1] for k in ("--towers", "--limit", "--data") if k in a}
    if a[:1] == ["fires"]:
        fires(a[1], a[2])
    elif a[:1] == ["gen"]:
        gen(a[1], set(opt.get("--towers", "").split(",")) - {""}, "--heroes" in a, "--paragons" in a)
    elif a[:1] == ["gen-abilities"]:
        gen_abilities(a[1], opt["--data"], set(opt.get("--towers", "").split(",")) - {""})
    elif a[:1] == ["ours"]:
        ours(*a[1:5])
    elif a[:1] == ["table"]:
        table(a[1], a[2], opt.get("--limit"))
    else:
        print(__doc__)
