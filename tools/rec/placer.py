"""Offline tower placement check for the scenario generators (coverage.md).

A cautious copy of Map.CanPlace's rules as the clone has them (renderer/src/game.rs can_place): the
first active area (Map.areas order) holding the footprint's centre and its ring decides the terrain
(land 2 / water 1, by the tower's areaTypes), the footprint may not touch another tower's (circles, or
the RectangleFootprint's box), and it stays on the map. MARGIN keeps spots off every edge.
`python tools/rec/placer.py <joined.pkl>` checks it against the recorded "# checked" answers.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(ROOT, "tools", "mod"))
import gen_map_scenarios as gm  # noqa: E402

GAME = os.environ.get("RRBTD6_GAME_JSON") or "C:/Users/Admin/Desktop/rrbtd6/local_extracted/game/game.json"
DUMPS = os.environ.get("RRBTD6_MAPDUMPS") or "C:/Program Files (x86)/Steam/steamapps/common/BloonsTD6/UserData/SimRecorder"
gm.ROOT = os.path.dirname(os.path.dirname(os.path.dirname(GAME)))  # its map.json files (local_extracted/maps)
MARGIN = 1.0
G = json.load(open(GAME, encoding="utf-8"))
DEF = {k: (v["radius"], v["foot"]["rect"], v["areas"]) for k, v in G["towers"].items()}


class Map:
    """One map's areas and track at a round (AfterRound land changes applied)."""
    _raw = {}

    def __init__(self, name, rnd=1):
        import copy
        if name not in Map._raw:
            a, p = gm.load(os.path.join(DUMPS, name + ".map"))
            for x in a:
                q = [pt for poly in x["polys"] for pt in poly]
                x["bb"] = (min(c[0] for c in q), min(c[1] for c in q), max(c[0] for c in q), max(c[1] for c in q)) if q else (1, 1, 0, 0)
            Map._raw[name] = (a, p)
        a, p = Map._raw[name]
        self.areas = copy.copy(a)
        self.areas = [dict(x) for x in a]
        gm.apply_logic(self.areas, name.lower(), rnd)
        self.pts = []  # every path at most 3 units apart (some maps store only the corners)
        for path in p:
            self.pts += [(path[0][0], path[0][1])] if len(path) else []
            for a, b in zip(path, path[1:]):
                n = max(1, math.ceil(math.hypot(b[0] - a[0], b[1] - a[1]) / 3))
                self.pts += [(a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n) for i in range(1, n + 1)]
        self.name = name

    def kind(self, p):
        for a in self.areas:
            b = a["bb"]
            if a["active"] and b[0] <= p[0] <= b[2] and b[1] <= p[1] <= b[3] and gm.in_area(p, a):
                return a["type"]
        return None

    def terrain_ok(self, base, p, margin=MARGIN):
        r, rect, areas = DEF[base]
        w, h = (rect[0] / 2, rect[1] / 2) if rect else (r, r)
        w, h = max(w, r) + margin, max(h, r) + margin
        if not (abs(p[0]) <= 150 - w and abs(p[1]) <= 116 - h):
            return False
        c = self.kind(p)
        if c not in (1, 2) or c not in areas:
            return False
        ring = [(p[0] + (r + margin) * math.cos(k * math.pi / 8), p[1] + (r + margin) * math.sin(k * math.pi / 8)) for k in range(16)]
        ring += [(p[0] + r * .5 * math.cos(k * math.pi / 4), p[1] + r * .5 * math.sin(k * math.pi / 4)) for k in range(8)]
        if rect:
            n = 5
            ring += [(p[0] + w * (2 * i / n - 1), p[1] + h * (2 * j / n - 1)) for i in range(n + 1) for j in range(n + 1)]
        ring += [(p[0] + (r + margin) * math.cos((k + .5) * math.pi / 8), p[1] + (r + margin) * math.sin((k + .5) * math.pi / 8)) for k in range(16)]
        return all(self.kind(q) == c for q in ring)

    def dist(self, p):
        return min(math.hypot(q[0] - p[0], q[1] - p[1]) for q in self.pts)


def overlap(ba, p, bb, q, gap=MARGIN):
    (r, a, _), (s, b, _) = DEF[ba], DEF[bb]

    def box(c, wh):
        return c[0] - wh[0] / 2 - gap, c[1] - wh[1] / 2 - gap, c[0] + wh[0] / 2 + gap, c[1] + wh[1] / 2 + gap

    def box_circle(bx, c, rr):
        x, y = min(max(c[0], bx[0]), bx[2]), min(max(c[1], bx[1]), bx[3])
        return (x - c[0]) ** 2 + (y - c[1]) ** 2 < rr * rr
    if a and b:
        x, y = box(p, a), box(q, b)
        return x[0] < y[2] and y[0] < x[2] and x[1] < y[3] and y[1] < x[3]
    if a:
        return box_circle(box(p, a), q, s)
    if b:
        return box_circle(box(q, b), p, r)
    return math.hypot(p[0] - q[0], p[1] - q[1]) < r + s + gap


def check_recorded(pkl):
    import collections
    import pickle
    c, bad = collections.Counter(), collections.Counter()
    cache = {}
    for x in pickle.load(open(pkl, "rb")):
        ck = [a.split() for a in x["hh"].get("checked", [])]
        if not ck or any(a[1] != "-1" for a in ck):
            continue
        ts = [t.split() for t in x["hh"]["tower"]]
        key = (x["h"]["map"], int(x["h"]["round"]))
        if key not in cache:
            try:
                cache[key] = Map(*key)
            except FileNotFoundError:
                continue
        m, placed = cache[key], []
        res = {int(a[0]): a[2] == "1" for a in ck}
        for i, t in enumerate(ts):
            b, p = t[0].split("-")[0], (float(t[1]), float(t[2]))
            if i not in res or b not in DEF:
                continue
            hero = bool(G["tower_tiers"][b].get("hero"))
            why = "terrain" if not m.terrain_ok(b, p) else "overlap" if any(overlap(b, p, o, q) for o, q in placed) else "ok"
            c[(why, "hero" if hero else "tower", "accepted" if res[i] else "refused")] += 1
            if why == "ok" and not res[i] and not hero:
                bad[(x["h"]["map"], b)] += 1
            if res[i]:
                placed.append((b, p))
    for k, v in sorted(c.items()):
        print(k, v)
    print("said ok, game refused:", bad.most_common(40))


if __name__ == "__main__":
    check_recorded(sys.argv[1])
