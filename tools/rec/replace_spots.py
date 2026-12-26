"""Re-picks the tower spots of existing coverage scenarios with the current map data (2026-12-23: Erosion's
land, after gen_map_scenarios matched areas by name). Same towers, order and fields; only x/y change, around one
stretch of track as gen_coverage's Team does, seeded by the scenario name. Writes in place through
gen_coverage.write (validate).

    python tools/rec/replace_spots.py coverage/pairs/cov_pair_190 ...
"""
import json
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen_coverage as gc  # noqa: E402

for rel in sys.argv[1:]:
    p = os.path.join(gc.SCEN, rel + ".json")
    s = json.load(open(p, encoding="utf-8"))
    g = gc.Ground(s["map"], sorted({1, s["round"]}))  # land at the start and at round 1: kept through the jump
    rng = random.Random(s["name"] + "/spots")
    team = gc.Team(rng, g)
    miss = []
    for t in s["towers"]:
        base = t["id"].split("-")[0]
        xy = team.place(base) or team.place(base, far=True)
        if xy is None:
            miss.append(t["id"])
            continue
        t["x"], t["y"] = float(xy[0]), float(xy[1])
    if miss:
        print(rel, "no spot for", miss)
        continue
    gc.write(os.path.dirname(rel), s)
    print(rel, "re-placed", [(t["id"], t["x"], t["y"]) for t in s["towers"]])
