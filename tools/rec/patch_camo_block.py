"""Adds `camo_block` (CamoBlockZoneModel, the Skywarden's 4-x-x / 5-x-x models: game_data 111, P-CAMOBLOCK) to copies of game.json,
as build_game_data.py writes it, for a test data folder. Usage: patch_camo_block.py <game.json>..."""
import json
import sys

for p in sys.argv[1:]:
    g = json.load(open(p, encoding="utf-8"))
    n = 0
    t = (g.get("tower_tiers") or {}).get("Skywarden") or {}
    tiers = t.get("tiers") or {}
    for k, v in (tiers.items() if isinstance(tiers, dict) else ((x.get("tiers"), x) for x in tiers)):
        d = "".join(str(c) for c in (k if isinstance(k, (list, tuple)) else k) if str(c).isdigit())
        if len(d) == 3 and d[0] in "45" and isinstance(v, dict):
            v["camo_block"] = True
            n += 1
    if n:
        json.dump(g, open(p, "w", encoding="utf-8"), separators=(",", ":"))
    print(p.split("/")[-1], n)
