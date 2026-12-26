"""Tower look scenes for the visuals session (2026-12-23: the owner sees many towers looking wrong in ours):
every tower at 0-0-0, at tier 3 and at tier 5 of each path, a few per scene, spaced apart near the start of
Tutorial's track (water-only towers on Cubism), with Hard round 30 bloons passing. Shots: one idle frame before
the bloons arrive, then consecutive frames while they attack; renderer_dump over the first attack window so our
game can be lined up on the same frames. Plus vis_look_sniper_040_select: SniperMonkey 0-4-0 selected (its menu
and the ability button).

    python tools/rec/gen_look.py            # writes tools/mod/scenarios/_visual/look/*.json, prints the order
"""
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen_coverage as gc  # noqa: E402

OUT = os.path.join(gc.SCEN, "_visual", "look")
FIRST = ["SuperMonkey", "SniperMonkey", "DartMonkey"]
ORDER = FIRST + [t for t in gc.TOWERS if t not in FIRST]
PER = 4
IDLE = [20]
ATTACK = list(range(150, 160)) + list(range(300, 310))
BASE = {"difficulty": "Hard", "mode": "Standard", "round": 30, "frames": 420, "cash": 10000000,
        "lives": 1000000, "fast": False, "fx": False, "quit": True, "seed": 699336078}


def spots(map_name, bases):
    """Spaced spots near the first stretch of track (towers in range of the bloons early)."""
    g = gc.Ground(map_name, [1])
    track = [tuple(p) for p in g.track]
    head = track[: max(40, len(track) * 2 // 5)] if map_name == "Tutorial" else track
    placed, out = [], []
    for b in bases:
        best = None
        for x, y, d in g.spots(b):
            if not 4 <= d <= (22 if map_name == "Tutorial" else 34):
                continue
            k = min(range(len(head)), key=lambda i: (head[i][0] - x) ** 2 + (head[i][1] - y) ** 2)
            if math.hypot(head[k][0] - x, head[k][1] - y) > 36:
                continue
            if any(math.hypot(x - q[0], y - q[1]) < 30 or gc.overlap(b, (x, y), pb, q, g.sep) for pb, q in placed):
                continue
            if not all(m.terrain_ok(b, (x, y)) for m in g.maps):
                continue
            score = k + d * 0.5
            if best is None or score < best[0]:
                best = (score, x, y)
        if best is None:
            return None
        placed.append((b, (best[1], best[2])))
        out.append((float(best[1]), float(best[2])))
    return out


def scene(name, map_name, ids):
    xy = spots(map_name, [i.split("-")[0] for i in ids])
    if xy is None:
        return None
    s = dict(BASE, name=name, map=map_name, shots=IDLE + ATTACK, renderer_dump=[ATTACK[0], ATTACK[9]],
             towers=[{"id": i, "x": x, "y": y} for i, (x, y) in zip(ids, xy)])
    return s


def groups(ids):
    land = [i for i in ids if i.split("-")[0] not in gc.WATER_ONLY]
    water = [i for i in ids if i.split("-")[0] in gc.WATER_ONLY]
    for k in range(0, len(land), PER):
        yield "Tutorial", land[k:k + PER]
    for k in range(0, len(water), PER):
        yield "Cubism", water[k:k + PER]


def main():
    os.makedirs(OUT, exist_ok=True)
    made, miss = [], []
    sets = [("base", [f"{t}-000" for t in ORDER])]
    for tier in (3, 5):
        ids = []
        for t in ORDER:
            for p in range(3):
                c = ["0", "0", "0"]
                c[p] = str(tier)
                ids.append(f"{t}-{''.join(c)}")
        sets.append((f"t{tier}", ids))
    for tag, ids in sets:
        n = 0
        for m, g in groups(ids):
            n += 1
            name = f"vis_look_{tag}_{n:02d}"
            s = scene(name, m, g)
            if s is None:
                # One by one when the group doesn't fit together.
                for i in g:
                    n += 1
                    s1 = scene(f"vis_look_{tag}_{n:02d}", m, [i])
                    if s1 is None:
                        miss.append(i)
                    else:
                        made.append(s1)
                continue
            made.append(s)
    sel = scene("vis_look_sniper_040_select", "Tutorial", ["SniperMonkey-040"])
    sel["select"] = [{"tower": 0, "frame": 200, "close": -1, "shot_after": 30}]
    sel["shots"] = IDLE + list(range(150, 160))
    sel["renderer_dump"] = [150, 159]
    made.insert(0, sel)
    for s in made:
        json.dump(s, open(os.path.join(OUT, s["name"] + ".json"), "w"))
        print(s["name"], s["map"], [t["id"] for t in s["towers"]])
    if miss:
        print("no spot:", miss)


if __name__ == "__main__":
    main()
