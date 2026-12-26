#!/usr/bin/env python3
"""Set `min_tiers` [0, 3, 0] on Grand Sabotage's support zones (P-ZONETIERS, game_data 128) in built game data
without rebuilding it (tools/assets/build_game_data.py exports it from now on).

    python -I tools/rec/patch_zone_tiers.py <game.json> [<more .json> ...]
"""
import json
import sys


def patch(node):
    n = 0
    if isinstance(node, dict):
        if node.get("id") in ("RangeSupport", "DamageSupport") and node.get("bases") == ["NinjaMonkey"] and node.get("lifespan") == 30.0:
            node["min_tiers"] = [0, 3, 0]
            n += 1
        node = list(node.values())
    if isinstance(node, list):
        n += sum(patch(v) for v in node)
    return n


for path in sys.argv[1:]:
    with open(path, encoding="utf-8") as f:
        g = json.load(f)
    n = patch(g)
    with open(path, "w", encoding="utf-8") as f:
        json.dump(g, f, separators=(",", ":"))
    print(path, n)
