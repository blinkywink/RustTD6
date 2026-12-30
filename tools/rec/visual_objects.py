"""Object by object comparison of our pictures with the real game's (same scene, same step): one share for the whole picture hides a
bloon two pixels off or a hat that is too sharp.

  python -P tools/rec/visual_objects.py measure <real dir> <ours dir> <out.tsv> [--jobs 4] [--steps <our matching list>]
  python -P tools/rec/visual_objects.py limits <noise.tsv> <limits.json>        (noise.tsv: a real folder measured against a second real run)
  python -P tools/rec/visual_objects.py report <limits.json> <out.tsv> ...      (what is over, worst first, and which causes are shared)

Every object's box comes from the scene's own places: towers, heroes, bloons and projectiles from the recording's lines of that step (W / # tower,
B + BZ, P), effects from the capture (VN), and the rest of the picture in tiles: map patches (with the props on them) and interface parts.
Boxes of one kind that overlap are one group.

Per object: the offset at which ours fits the real picture best (px, 1920x1080; 0 unless moving it helps), sharpness (mean pixel step, ours /
real), tint (difference of the mean colours, the largest channel) and diff (mean difference per channel).

A pair is comparable only if the capture proves the step: its .fx names the simulation step of the shot (VT) and the recorder held the time left
over between two steps at 0 (`# visual_restart`). `--steps`: lines "<scene> <first step where our replay differs>"; shots from there on are not
comparable either. Those pairs are listed as such and never pass.
"""
import collections
import glob
import json
import os
import re
import sys

import numpy as np
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import visual_bench

W, H = 1920, 1080
# render3d.rs: the map's frame at 1920x1080 (layout), ORTHO_SIZE, PITCH_DEG.
PX = H / (2 * 100.458946)
MID = 25.4 + 1620 / 2
TILE = 120
REACH = 5
# Half width and half height of an object's box, in units (a bloon's picture stands a little above its place).
SIZE = {"tower": (17, 19), "hero": (17, 19), "paragon": (30, 32), "bloon": (13, 16), "projectile": (9, 9), "effect": (16, 16)}
BLIMPS = {"Moab": 38, "Ddt": 38, "Bfb": 55, "Zomg": 70, "Bad": 85, "Bloonarius": 60, "Lych": 60, "Vortex": 60, "Dreadbloon": 60, "Phayze": 60,
          "Blastapopoulos": 60, "Diamondback": 60}
# The shop at 1920x1080 (uitree's layout of the game's own InGame prefab: cells 113 x 134.5, two columns), its price texts apart.
SHOP = {"upgrades button": (1666, 8, 1870, 84), "hero name": (1655, 86, 1886, 142), "power button": (1652, 960, 1766, 1072), "speed button": (1776, 960, 1890, 1072),
        # (These lie on the map: what moves behind them counts too.)
        "lives": (66, 8, 272, 70), "cash": (276, 8, 590, 70), "round": (1430, 8, 1560, 72), "settings": (1566, 6, 1632, 74)}
for _r in range(6):
    for _c in range(2):
        _x, _y = 1656 + 115 * _c, 160 + int(134.5 * _r)
        SHOP[f"cell {_r},{_c}"] = (_x, _y, _x + 112, _y + 92)
        SHOP[f"price {_r},{_c}"] = (_x, _y + 92, _x + 112, min(_y + 126, 946))
# What the captures' profile shows otherwise than ours (its chosen hero; the Desperado locked): not a drawing fault, never counted as equal.
SETUP = {"hero name", "cell 0,0", "price 0,0", "cell 3,1", "price 3,1"}
FIELDS = ("offx", "offy", "gain", "sharp", "tint", "diff")


def screen(x, y, z=0.0):
    return MID + x * PX, H / 2 + (y * 0.8660254 - z * 0.5) * PX


def scene(rec):
    """{step: [(kind, name, x, y, z)]} for the shots' steps, and {shot: step}; None for a capture that doesn't prove its steps."""
    fx = rec[:-4] + ".fx"
    steps, effects, shot = {}, collections.defaultdict(list), None
    if os.path.exists(fx):
        for l in open(fx, errors="replace"):
            if l.startswith("VT "):
                f = l.split()
                shot = int(f[1])
                steps[shot] = int(f[-1])
            elif l.startswith("VN ") and shot is not None:
                f = l.split()
                name = f[1].split("/")[-1].replace("(Clone)", "")
                try:
                    x, z, y = (float(v) for v in f[2].split(","))
                except (IndexError, ValueError):
                    continue
                effects[steps[shot]].append(("effect", name, x, -y, z))
    held, towers, want, cur, out = False, [], set(steps.values()), None, {}
    names, at = {}, {}
    for l in open(rec, errors="replace"):
        k = l[:2]
        if l.startswith("# visual_restart"):
            held = True
        elif l.startswith("# tower "):
            f = l.split()
            towers.append((f[2], float(f[3]), float(f[4])))
        elif k == "F ":
            t = int(l.split()[1])
            cur = out.setdefault(t, []) if t in want else None
            z_of = {}
        elif cur is None:
            continue
        elif k == "B ":
            f = l.split()
            cur.append(("bloon", f[2], float(f[4]), float(f[5]), 0.0))
            z_of[f[1]] = len(cur) - 1
        elif k == "BZ":
            f = l.split()
            if f[1] in z_of:
                o = cur[z_of[f[1]]]
                cur[z_of[f[1]]] = o[:4] + (float(f[2]),)
        elif k == "P ":
            f = l.split()
            cur.append(("projectile", "projectile", float(f[2]), float(f[3]), float(f[9]) if len(f) > 9 else 0.0))
        elif k == "W ":
            f = l.split()
            at[t] = at.get(t, {})
            at[t][f[1]] = (float(f[-2]), float(f[-1]))
    for t, objs in out.items():
        objs += effects.get(t, [])
        seen = list(at.get(t, {}).values())
        for name, x, y in towers:
            kind = "paragon" if "aragon" in name else "tower" if "-" in name or "Monkey" in name else "hero"
            # (A tower that moved is where its weapon line says.)
            if seen and not any(abs(a - x) + abs(b - y) < 1 for a, b in seen) and len(seen) == 1 and len(towers) == 1:
                x, y = seen[0]
            objs.append((kind, name, x, y, 6.0))
    return steps, out, held


def boxes(objs):
    """[(kind, name, box)]: overlapping boxes of one kind joined."""
    out = []
    for kind, name, x, y, z in objs:
        w, h = SIZE[kind]
        if kind == "bloon":
            big = next((s for n, s in BLIMPS.items() if name.startswith(n)), None)
            w, h = (big, big) if big else (w, h)
        cx, cy = screen(x, y, z)
        b = [int(cx - w * PX), int(cy - h * PX), int(cx + w * PX), int(cy + h * PX)]
        b = [max(b[0], 25), max(b[1], 66), min(b[2], 1645), min(b[3], H)]
        if b[2] - b[0] >= 12 and b[3] - b[1] >= 12:
            out.append([kind, {name}, b])
    for kind in ("bloon", "projectile", "effect"):
        mine, rest = [o for o in out if o[0] == kind], [o for o in out if o[0] != kind]
        moved = True
        while moved:
            moved, done = False, []
            for o in mine:
                for d in done:
                    a, b = o[2], d[2]
                    inside = min(a[2], b[2]) - max(a[0], b[0]), min(a[3], b[3]) - max(a[1], b[1])
                    # (Joined when a third covers another; not into a box over the whole map.)
                    if min(inside) > 0 and inside[0] * inside[1] * 3 > min((a[2] - a[0]) * (a[3] - a[1]), (b[2] - b[0]) * (b[3] - b[1])):
                        u = [min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])]
                        if u[2] - u[0] <= 500 and u[3] - u[1] <= 500:
                            d[1] |= o[1]
                            d[2] = u
                            moved = True
                            break
                else:
                    done.append(o)
            mine = done
        out = rest + mine
    return [(k, "+".join(sorted(n)[:3]) + ("+.." if len(n) > 3 else ""), tuple(b)) for k, n, b in out]


def step_size(p, m):
    """Mean difference between neighbouring pixels of the mask."""
    n = s = 0.0
    for d, k in ((np.abs(np.diff(p, axis=0)), m[1:] & m[:-1]), (np.abs(np.diff(p, axis=1)), m[:, 1:] & m[:, :-1])):
        if k.any():
            s += float(d[k].sum()) / 3
            n += float(k.sum())
    return s / n if n else 0.0


def offset(a, b, m):
    """Where ours fits the real picture best: (dx, dy: ours is that far off to the right / down), and how much of the difference that takes away."""
    y, x = np.nonzero(m)
    if len(y) > 6000:
        k = np.linspace(0, len(y) - 1, 6000).astype(int)
        y, x = y[k], x[k]
    r, n = a[y, x], 2 * REACH + 1
    e = np.empty((n, n), np.float32)
    ys, xs = b.shape[:2]
    for j in range(n):
        for i in range(n):
            d = b[np.clip(y + j - REACH, 0, ys - 1), np.clip(x + i - REACH, 0, xs - 1)] - r
            e[j, i] = (d * d).mean()
    j, i = np.unravel_index(int(e.argmin()), e.shape)
    zero = float(e[REACH, REACH])
    gain = 1 - float(e[j, i]) / zero if zero > 0 else 0.0

    def part(lo, mid, hi):
        c = lo - 2 * mid + hi
        return float(np.clip((lo - hi) / (2 * c), -0.5, 0.5)) if c > 1e-6 else 0.0

    dx = i - REACH + (part(e[j, i - 1], e[j, i], e[j, i + 1]) if 0 < i < n - 1 else 0)
    dy = j - REACH + (part(e[j - 1, i], e[j, i], e[j + 1, i]) if 0 < j < n - 1 else 0)
    return dx, dy, gain


def measure(a, b, box, ground):
    x0, y0, x1, y1 = box
    p, q = a[y0:y1, x0:x1], b[y0:y1, x0:x1]
    m = np.ones(p.shape[:2], bool)
    if ground is not None:
        g = ground[y0:y1, x0:x1]
        m = (np.abs(p - g).max(2) > 12) | (np.abs(q - g).max(2) > 12)
        if m.sum() < 60:
            return None
    d = float(np.abs(p - q)[m].mean())
    tint = float(np.abs(p[m].mean(0) - q[m].mean(0)).max())
    sp = step_size(p, m)
    sharp = step_size(q, m) / sp if sp > 0.5 else 1.0
    dx = dy = gain = 0.0
    if d > 1.0 and sp > 0.5:
        dx, dy, gain = offset(p, q, m)
    return dx, dy, gain, sharp, tint, d


def load(f):
    im = Image.open(f).convert("RGB")
    return np.asarray(im if im.size == (W, H) else im.resize((W, H)), np.float32)


def tiles(taken):
    """The rest of the picture: map patches with no object on them, and the interface."""
    for y in range(66, H - 40, TILE):
        for x in range(25, 1645 - 40, TILE):
            b = (x, y, min(x + TILE, 1645), min(y + TILE, H))
            if (b[2] > 936 and x < 1022 and b[3] > 522 and y < 606) or (x < 700 and b[3] > 868):
                continue  # (the recorder's pointer; the ability buttons)
            if not any(min(b[2], t[2]) > max(b[0], t[0]) and min(b[3], t[3]) > max(b[1], t[1]) for t in taken):
                yield "map", f"{x},{y}", b
    for name, b in SHOP.items():
        yield "ui", name, b


def one(job):
    rec, shots, mine, ground, differs = job
    name = os.path.basename(rec)[:-4]
    steps, objs, held = scene(rec)
    rows = []
    for shot, real in shots:
        why = "-"
        if shot not in steps:
            why = "no-step"
        elif not held:
            why = "time-left-over-unknown"
        elif steps[shot] >= differs:
            why = "replay-differs"
        a, b = load(real), load(os.path.join(mine, os.path.basename(real)))
        found = boxes(objs.get(steps.get(shot), []))
        for kind, label, box in found + list(tiles([f[2] for f in found])):
            r = measure(a, b, box, None if kind in ("map", "ui") else ground)
            if r:
                rows.append((f"{name}_{shot}", "setup-differs" if kind == "ui" and label in SETUP else why, kind, label.replace(" ", "_"), "%d,%d,%d,%d" % box, *("%.3f" % v for v in r)))
    return rows


def run(real, mine, out, jobs, steps):
    pairs = [a for a in glob.glob(os.path.join(real, "*.png")) if visual_bench.AT.match(a) and os.path.exists(os.path.join(mine, os.path.basename(a)))]
    ground = {}
    for scene_name, g in visual_bench.grounds(pairs).items():
        if id(g) not in ground:
            full = np.zeros((H, W, 3), np.float32)
            full[:, 25:1645] = g
            # (field() blanks the interface; there the whole box counts.)
            ground[id(g)] = full
        ground[scene_name] = ground[id(g)]
    by = collections.defaultdict(list)
    for a in pairs:
        m = visual_bench.AT.match(a)
        by[m.group(1)].append((int(re.search(r"_(\d+)\.png$", a).group(1)), a))
    work = [(k + ".rec", sorted(v), mine, ground.get(k), steps.get(os.path.basename(k), 1 << 60)) for k, v in sorted(by.items()) if os.path.exists(k + ".rec")]
    import multiprocessing
    with open(out, "w", newline="\n") as f, multiprocessing.Pool(jobs) as pool:
        f.write("\t".join(("picture", "comparable", "kind", "name", "box") + FIELDS) + "\n")
        for rows in pool.imap_unordered(one, work):
            f.writelines("\t".join(map(str, r)) + "\n" for r in rows)
    print(len(pairs), "pictures of", len(work), "scenes")


def read(f):
    for l in open(f).read().splitlines()[1:]:
        r = l.split("\t")
        yield r[0], r[1], r[2], r[3], r[4], tuple(float(v) for v in r[5:11])


def values(v):
    dx, dy, gain, sharp, tint, diff = v
    # (An offset counts only when moving ours takes a real part of the difference away.)
    off = max(abs(dx), abs(dy)) if gain > 0.15 else 0.0
    return {"offset": off, "sharpness": abs(np.log2(max(sharp, 1e-3))), "tint": tint, "diff": diff}


def limits(noise, out):
    by = collections.defaultdict(lambda: collections.defaultdict(list))
    for _, _, kind, _, _, v in read(noise):
        for k, x in values(v).items():
            by[kind][k].append(x)
    # Just above what two launches of the real game differ by: 99 of 100 of their objects are inside.
    lim = {kind: {k: round(float(np.percentile(x, 99)) * 1.05 + 0.01, 4) for k, x in m.items()} | {"offset": max(0.1, round(float(np.percentile(m["offset"], 99)), 4))} for kind, m in by.items()}
    json.dump(lim, open(out, "w", newline="\n"), indent=1, sort_keys=True)
    for kind, m in sorted(lim.items()):
        print(f"{kind:11}{len(by[kind]['diff']):7} objects", *(f"{k} {v}" for k, v in m.items()))


def report(lim, files, top, noise=None):
    if noise:
        print("the real game against itself:")
        report(lim, [noise], 0)
        print("\nours against the real game:")
    lim = json.load(open(lim))
    count, bad, shared, unknown = collections.Counter(), collections.Counter(), collections.defaultdict(list), collections.Counter()
    pictures, field_ok, over, per = {}, {}, [], collections.defaultdict(list)
    for f in files:
        for pic, why, kind, name, box, v in read(f):
            if why != "-":
                # (The shop's cells that the recorder's setup changes are left out one by one; the picture still counts.)
                if why != "setup-differs":
                    unknown[(why, pic)] += 1
                continue
            pictures.setdefault(pic, True)
            field_ok.setdefault(pic, True)
            count[kind] += 1
            x = values(v)
            m = lim.get(kind) or lim["effect"]
            r = {k: x[k] / m[k] for k in x if x[k] > m[k]}
            if kind != "ui":
                per[pic].append(not r)
            if r:
                pictures[pic] = False
                if kind != "ui":
                    field_ok[pic] = False
                bad[kind] += 1
                worst = max(r, key=r.get)
                over.append((r[worst], pic, kind, name, box, v, sorted(r)))
                for k in r:
                    shared[(k, kind, name if kind != "map" else pic.split("_")[0] + " " + name)].append((r[k], pic))
    n = sum(pictures.values())
    print(f"pictures with every object inside the limits: {n} of {len(pictures)}; without the interface {sum(field_ok.values())}")
    share = [sum(v) / len(v) for v in per.values()]
    if share:
        print(f"of a picture's objects outside the interface the median passes {np.median(share):.1%}, a tenth of the pictures have under {np.percentile(share, 10):.1%}")
    print("not comparable (pictures):", dict(collections.Counter(w for w, _ in unknown)))
    for kind in sorted(count):
        print(f"  {kind:11}{count[kind] - bad[kind]:7} of {count[kind]:7} objects pass")
    if not top:
        return
    print("\ncauses, by pictures touched: measure, kind, name, pictures, median and worst (times the limit), the worst picture")
    for (k, kind, name), v in sorted(shared.items(), key=lambda s: -len(s[1]))[:top]:
        print(f"  {k:9} {kind:10} {name[:44]:44} {len(v):5} {np.median([a for a, _ in v]):7.1f} {max(v)[0]:7.1f}  {max(v)[1]}")
    print("\nworst objects: times the limit, picture, kind, name, box, offset x y, gain, sharpness, tint, diff")
    shown = set()
    for r in sorted(over, reverse=True):
        # (One line per object of a scene: its worst picture.)
        k = (r[1].rsplit("_", 1)[0], r[2], r[3] if r[2] != "map" else "")
        if r[2] == "ui" or k in shown or len(shown) >= top:
            continue
        shown.add(k)
        print("  %.1f %s %s %s %s" % r[:5], *("%.2f" % v for v in r[5]), ",".join(r[6]))


if __name__ == "__main__":
    a = sys.argv[1:]
    opt = {k: a[a.index(k) + 1] for k in ("--jobs", "--steps", "--top", "--noise") if k in a}
    rest = [x for i, x in enumerate(a) if not x.startswith("--") and (i == 0 or a[i - 1] not in opt)]
    if rest[:1] == ["measure"]:
        steps = {}
        for l in open(opt["--steps"]) if "--steps" in opt else ():
            f = l.split()
            steps[f[0]] = int(f[1])
        run(rest[1], rest[2], rest[3], int(opt.get("--jobs", 4)), steps)
    elif rest[:1] == ["limits"]:
        limits(rest[1], rest[2])
    elif rest[:1] == ["report"]:
        report(rest[1], rest[2:], int(opt.get("--top", 40)), opt.get("--noise"))
    else:
        print(__doc__)
