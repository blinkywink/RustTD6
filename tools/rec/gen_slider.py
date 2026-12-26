"""One busy, good-looking scene for the website's real-vs-ours slider (2026-12-24).

Monkey Meadow (Tutorial), Hard, round 44 with two MOABs added, normal-looking cash and lives, a hero and seven
mid-tier towers (no abilities: every tier <= 3 or an ability-free 4) spread along the first stretch of the track,
10 shots over 2 seconds while the group passes. No abilities, no bombs. The real mouse isn't scripted; park it in the
shop panel (right edge, x >= 1640 of 1920) before the run, the slider crops that strip away.

    python tools/rec/gen_slider.py      # writes tools/mod/scenarios/_visual/vis_slider_meadow.json
Capture (main starts it):  sh C:/Users/Admin/pc_game.sh sh tools/mod/record.sh vis_slider_meadow
"""
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.environ.get("RRBTD6_GENLOOK_DIR", os.path.dirname(os.path.abspath(__file__))))  # gen_look.py lives on the recorder branch
import gen_coverage as gc  # noqa: E402
import gen_look  # noqa: E402

IDS = ["Quincy", "DartMonkey-302", "BoomerangMonkey-203", "TackShooter-302", "IceMonkey-203", "NinjaMonkey-302",
       "WizardMonkey-302", "Druid-203"]
SHOTS = list(range(400, 520, 12))
OUT = os.path.join(gc.SCEN, "_visual", "vis_slider_meadow.json")


def pick(ids):
    """Spread over the middle of the map: greedy farthest-point from the map centre, inside and outside both loops,
    clear of the trees (|x| < 105, |y| < 78) and the track, no two within 40 units."""
    g = gc.Ground("Tutorial", [1])
    out, placed = [], []
    for k, i in enumerate(ids):
        b = i.split("-")[0]
        cands = [(x, y, d) for x, y, d in g.spots(b) if 5 <= d <= 24 and abs(x) < 105 and abs(y) < 78
                 and all(m.terrain_ok(b, (x, y)) for m in g.maps)]
        cands = [c for c in cands if not any(math.hypot(c[0] - q[0], c[1] - q[1]) < 40 or gc.overlap(b, (c[0], c[1]), pb, q, g.sep) for pb, q in placed)]
        if not cands:
            sys.exit("no spot for " + i)
        if not placed:
            c = min(cands, key=lambda c: math.hypot(c[0] - 10, c[1] - 0))
        else:
            c = max(cands, key=lambda c: min(math.hypot(c[0] - q[0], c[1] - q[1]) for _, q in placed))
        placed.append((b, (c[0], c[1])))
        out.append((float(c[0]), float(c[1])))
    return out


def main():
    xy = pick(IDS)
    towers = []
    for i, (x, y) in zip(IDS, xy):
        t = {"id": i, "x": x, "y": y}
        if i == "Quincy":
            t["level"] = 10
        towers.append(t)
    # About 25 ceramics, rainbows, zebras and leads strung along the track, 2 MOABs at different places.
    kinds = ["Ceramic", "Rainbow", "Zebra", "Lead"]
    spawn = [{"frame": 20 + 11 * n, "id": kinds[n % 4], "count": 1 + (n % 2)} for n in range(26)]
    spawn += [{"frame": 120, "id": "Moab", "count": 1}, {"frame": 300, "id": "Moab", "count": 1}]
    s = {"name": "vis_slider_meadow", "map": "Tutorial", "difficulty": "Hard", "mode": "Standard", "round": 44,
         "frames": 620, "cash": 1850, "lives": 100, "fast": False, "fx": False, "quit": True, "seed": 699336078,
         "towers": towers, "shots": SHOTS, "spawn": spawn}
    json.dump(s, open(OUT, "w"))
    print(OUT, [(t["id"], round(t["x"]), round(t["y"])) for t in towers], SHOTS)


if __name__ == "__main__":
    main()
