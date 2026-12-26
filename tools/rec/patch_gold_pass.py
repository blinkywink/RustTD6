"""Patch a built game.json for P-GOLDPASS without a full game_data rebuild (step 54).

build_game_data.py now exports a GiveCashOnPopModel's "gold" effect before the
AddBehaviorToBloonModel's pass loops, so the gold effect gets the ABTB's abtb flag and,
for collisionPass >= 1 (Desperado's DesperadoGiveCash), after_damage / kids.

    python -I tools/rec/patch_gold_pass.py <local_extracted> <game.json>
"""
import json
import os
import sys


def main():
    root, path = sys.argv[1], sys.argv[2]
    passes = {}
    for line in open(os.path.join(root, "decoded", "named", "objects.jsonl"), encoding="utf-8"):
        if '"AddBehaviorToBloonModel"' not in line:
            continue
        r = json.loads(line)
        if r["type"] != "AddBehaviorToBloonModel":
            continue
        f = r["f"]
        mid = f.get("mutationId")
        if mid:
            passes.setdefault(mid, set()).add((f.get("collisionPass", 0) or 0, bool(f.get("cascadeMutators", False))))
    g = json.load(open(path, encoding="utf-8"))
    n = [0, 0]

    def walk(x):
        if isinstance(x, dict):
            if x.get("kind") == "gold" and "id" in x:
                if not x.get("abtb"):
                    x["abtb"] = True
                    n[0] += 1
                ps = passes.get(x["id"], set())
                if len(ps) == 1:
                    cp, kids = next(iter(ps))
                    if cp >= 1 and not x.get("after_damage"):
                        x["after_damage"] = True
                        x["kids"] = kids
                        n[1] += 1
            for v in x.values():
                walk(v)
        elif isinstance(x, list):
            for v in x:
                walk(v)

    walk(g)
    with open(path, "w", encoding="utf-8") as fh:
        json.dump(g, fh, indent=1)
    print(f"gold effects: abtb {n[0]}, after_damage {n[1]}")


if __name__ == "__main__":
    main()
