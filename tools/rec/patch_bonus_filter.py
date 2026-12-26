"""Patch a built game.json for P-BONUSFILTER without a full game_data rebuild (step 103): the `filter` of
AddBonusDamagePerHitToBloonModel and of DanD's ReduceLeakDamage, by mutation id (58.2: one filter per id).

    python -I tools/rec/patch_bonus_filter.py <game.json>
"""
import json
import sys

NOT_TAGS = {"dandmonke:taunt": ["Zomg", "Ddt", "Bad"], "ReduceLeakDamage": ["Zomg", "Ddt", "Bad"]}
NOT_MUTATED = {"Ice:Debuff:Embrilttlement": ["Ice:Debuff:SuperBrittle", "Ice:Debuff:ParagonBrittle"],
               "Ice:Debuff:SuperBrittle": ["Ice:Debuff:ParagonBrittle"]}

g = json.load(open(sys.argv[1], encoding="utf-8"))
n = 0


def walk(x):
    global n
    if isinstance(x, dict):
        if (x.get("kind") == "brittle" or x.get("id") == "ReduceLeakDamage") and "layers" in x:
            for key, m in (("not_tags", NOT_TAGS), ("not_mutated", NOT_MUTATED)):
                if x.get("id") in m:
                    x[key] = m[x["id"]]
                    n += 1
        for v in x.values():
            walk(v)
    elif isinstance(x, list):
        for v in x:
            walk(v)


walk(g)
json.dump(g, open(sys.argv[1], "w", encoding="utf-8"), separators=(",", ":"))
print("effects patched:", n)
