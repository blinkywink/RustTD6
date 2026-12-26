#!/usr/bin/env python3
"""Set `tower_bound` on Brickell's placed mines (ExpireProjectileOnParentDestroyedModel on every
SeaMineSet and MegaMineSet of 58.2, P-MINEPARENT, game_data 106) in built game data without rebuilding it
(tools/assets/build_game_data.py exports it from now on), and `rotate_on_throw` on the attacks whose
RotateToTargetModel has rotateOnlyOnThrow in 58.2 (P-ROTONTHROW).

    python -I tools/rec/patch_mine_parent.py <game.json> [<more .json> ...]
"""
import json
import sys


ON_THROW = {"AttackModel_" + n + "_" for n in ("Caltrops", "Attack Wall of Fire", "RubberToGoldAttack", "ScrapAttack",
                                                 "Unstable Concoction", "ShrinkPotion", "BananaPeel")}
# (These tiers' models have it off.)
OFF = {("Unstable Concoction", t) for t in ("030", "130", "230", "031", "032", "250")} | {("Wall of Fire", t) for t in ("023", "024", "025")}


def on_throw(tiers):
    n = 0
    for name, tier in tiers.items():
        todo = [tier]
        while todo:
            x = todo.pop()
            if isinstance(x, dict):
                m = x.get("model_name")
                if m in ON_THROW and "rotate_always" in x and not any(a in m and t == name for a, t in OFF):
                    x["rotate_on_throw"] = True
                    n += 1
                todo += list(x.values())
            elif isinstance(x, list):
                todo += x
    return n


def patch(node):
    n = 0
    if isinstance(node, dict):
        if isinstance(node.get("tiers"), dict):
            n += on_throw(node["tiers"])
        if node.get("pid") in ("SeaMineSet", "MegaMineSet") and "tower_bound" in node:
            node["tower_bound"] = True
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
