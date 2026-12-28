"""The second score (owner, 2026-12-25): only the tower, its shots, its effects and bloons count, not the map.

    python -P tools/rec/visual_area.py <real> <second real run> <ours> [out.txt [ground]]

<ground>: the folder of real pictures the map is learnt from, if <real> has no battle.

The map alone, moving leaves included, is the range each pixel takes over the scenes' real pictures without the two extremes at either
end: from the lone-tower scenes, and at their one tower spot from the battle. What leaves that range in either picture is covered by a
tower, a shot, an effect, a shadow or a bloon. Counts are pixels off by more than 32 and by more than 8 in that area; `clock` is the steps between
the two real runs' map clocks (an idle tower breathes on it, so only clock 0 pairs show a true repeat)."""
import glob, os, re, sys
import numpy as np
from scipy import ndimage as nd
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from visual_bench import field

BOX = (slice(250, 600), slice(0, 330))  # the lone tower and its shots, in field()'s pixels


def split(n):
    return re.match(r"(.+)_(\d+)\.png", os.path.basename(n)).groups()


def clocks(d, seen={}):
    def get(scene, k):
        if (d, scene) not in seen:
            f = os.path.join(d, scene + ".fx")
            seen[d, scene] = {l.split()[1]: int(l.split()[3]) for l in open(f, errors="replace") if l.startswith("VC ")} if os.path.exists(f) else {}
        return seen[d, scene].get(k)
    return get


def loading(d, scene):
    """The pictures of a scene where a shot flies in the simulation but the game has not made its picture yet (it loads each one when
    first used, some steps late): {shot number}. Scenes whose shots are never shown at all (nothing to draw) have none."""
    fx, rec = os.path.join(d, scene + ".fx"), os.path.join(d, scene + ".rec")
    if not (os.path.exists(fx) and os.path.exists(rec)):
        return set()
    shown, k = {}, None
    for l in open(fx, errors="replace"):
        if l.startswith("VT "):
            k = int(l.split()[1])
            shown[k] = []
        elif l.startswith("VN ") and k is not None:
            shown[k].append([float(x) for x in l[l.index("(Clone)"):].split()[1].split(",")])
    flies, step = {}, None
    for l in open(rec, errors="replace"):
        if l.startswith("F "):
            step = int(l.split()[1]) - 39
        elif l.startswith("P ") and step in shown:
            f = l.split()
            flies.setdefault(step, []).append((float(f[2]), -float(f[3]), float(f[9])))
    seen = lambda k, p: any(abs(v[0] - p[0]) < 1 and abs(v[1] + v[2] - p[2] - p[1] + p[2] / 3 ** 0.5) < 2 for v in shown[k])
    first = min((k for k, v in flies.items() if any(seen(k, p) for p in v)), default=0)
    return {k for k in flies if k < first}  # (A shot missing after the first one seen is no loading: it stays in the score.)


def spread(files, cut=3):
    s = np.sort(np.stack([field(f).astype(np.uint8) for f in files]), axis=0)
    return s[cut].astype(np.int16), s[-1 - cut].astype(np.int16)


WATER = re.compile("vb_(MonkeyBuccaneer|MonkeySub|Mermonkey)_")  # another map: too few scenes to know it at the towers' spot


def ground(real, water=False):
    one = {}
    for f in sorted(glob.glob(os.path.join(real, "vb_*.png"))):
        if bool(WATER.search(f)) == water:
            one.setdefault(split(f)[0] if not water else f, f)
    if water:
        lo, hi = spread(list(one.values()))
        w = (hi - lo) // 2
        return lo - 12 - w, hi + 12 + w
    lo, hi = spread(list(one.values()))
    l2, h2 = spread(sorted(glob.glob(os.path.join(real, "vz_battle_a_*.png"))))
    lo[BOX], hi[BOX] = l2[BOX], h2[BOX]
    w = (hi - lo) // 2
    return lo - 12 - w, hi + 12 + w


def area(p, q, g):
    out = np.zeros(p.shape[:2], bool)
    for x in (p, q):
        out |= nd.binary_opening(((x < g[0]) | (x > g[1])).any(2), np.ones((3, 3)))
    lab, n = nd.label(out)
    if n:
        out = np.isin(lab, 1 + np.flatnonzero(np.bincount(lab.ravel())[1:] >= 40))
    return nd.binary_dilation(out, iterations=3)


def score(p, q, g):
    on, d = area(p, q, g), np.abs(p - q).max(2)
    n = max(1, int(on.sum()))
    return n, int((d[on] > 32).sum()), int((d[on] > 8).sum()), int((d[~on] > 32).sum())


if __name__ == "__main__":
    real, second, ours = sys.argv[1:4]
    base = sys.argv[5] if len(sys.argv) > 5 else real
    land, sea = ground(base), None
    rows = []
    for f in sorted(glob.glob(os.path.join(real, "v[bz]_*.png"))):
        n = os.path.basename(f)
        if n.startswith("vz_battle_b") or not os.path.exists(os.path.join(ours, n)):
            continue
        p, (s, k) = field(f), split(f)
        if WATER.search(n):
            sea = sea or ground(base, True)
        g = sea if WATER.search(n) else land
        o = score(p, field(os.path.join(ours, n)), g)
        r, off = (None, None)
        if os.path.exists(os.path.join(second, n)):
            r = score(p, field(os.path.join(second, n)), g)
            c = clocks(real)(s, k), clocks(second)(s, k)
            off = c[1] - c[0] if None not in c else None
        rows.append((s, k, o, r, off))
    out = open(sys.argv[4], "w") if len(sys.argv) > 4 else sys.stdout
    by, late = {}, {}
    for r in rows:
        if int(r[1]) in late.setdefault(r[0], loading(real, r[0])):
            continue
        by.setdefault(r[0], []).append(r)
    share = lambda x: 100 * x[1] / x[0]
    print("left out, a shot still loading in the real game:", *(f"{s}@{','.join(map(str, sorted(v)))}" for s, v in late.items() if v), file=out)
    print("scene pictures | ours: worst % >32 of the area (@step), mean %, mean % >8 | real/real: worst %, mean %, mean % >8 | worst at clock 0 | area px", file=out)
    for s, v in sorted(by.items(), key=lambda t: -np.mean([share(r[2]) for r in t[1]])):
        w, rr = max(v, key=lambda r: share(r[2])), [r[3] for r in v if r[3]]
        z = [share(r[3]) for r in v if r[3] and r[4] == 0]
        m8 = lambda q: np.mean([100 * x[2] / x[0] for x in q])
        print(s, len(v), "| %.2f @%s %.2f %.1f" % (share(w[2]), w[1], np.mean([share(r[2]) for r in v]), m8([r[2] for r in v])),
              "| %.2f %.2f %.1f" % (max(map(share, rr)), np.mean(list(map(share, rr))), m8(rr)) if rr else "| -", "| %.2f" % max(z) if z else "| -", "|", int(np.mean([r[2][0] for r in v])),
              "| median %.2f:" % np.median([share(r[2]) for r in v]), " ".join("%s=%.1f" % (r[1], share(r[2])) for r in sorted(v, key=lambda r: int(r[1]))), file=out)
