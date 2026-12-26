#!/usr/bin/env python3
"""Add `find_deploy` (game_data 63) to built game data without rebuilding it (tools/assets/
build_game_data.py exports it from now on): Special Poperations' FindDeploymentLocationModel, searchRadius
50 and pointDistance 5 in all five models (58.2, P-FINDDEPLOY).

    python -I tools/rec/patch_find_deploy.py <game.json> [<more .json> ...]
"""
import json
import sys


def patch(node):
    n = 0
    if isinstance(node, dict):
        if node.get("name") == "Special Poperations" and "cooldown" in node:
            node["find_deploy"] = [50.0, 5.0]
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
        json.dump(g, f, indent=1)
    print(path, n)
