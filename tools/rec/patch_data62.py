#!/usr/bin/env python3
"""Add game_data 62's field to built game data without rebuilding it (tools/assets/build_game_data.py
exports it from now on): `only_if_damaged` on the Desperado's destroy_emit effects
(AddBehaviorToBloonModel applyOnlyIfDamaged, P-DESTROYEMITDMG). Of the models with an
EmitOnDestroyModel only DesertPhantomFireExplode has it (58.2).

    python -I tools/rec/patch_data62.py <game.json> [<more .json> ...]
"""
import json
import sys


def patch(node):
    n = 0
    if isinstance(node, dict):
        if node.get("kind") == "destroy_emit" and node.get("id") == "DesertPhantomFireExplode":
            node["only_if_damaged"] = True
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
