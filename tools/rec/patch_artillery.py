#!/usr/bin/env python3
"""Add each ability's `artillery_buff` (ArtilleryCommandModel.buffFrames when givesBuff: Striker
Jones's Artillery Command at level 20, P-ARTILLERYCMD) to built game data without rebuilding it:
tools/assets/build_game_data.py exports it from now on.

    python -I tools/rec/patch_artillery.py <local_extracted> <game.json> [<more .json> ...]

Keyed by the TowerModel name ("StrikerJones 20": hero tiers sit under tower_tiers/<hero>/tiers/<level x 100>)
and the ability's displayName. Files are rewritten in place.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
from patch_gz_buff import read_text  # noqa: E402


def table(root):
    objs = {}
    for line in read_text(os.path.join(root, "decoded", "named", "objects.jsonl")).splitlines():
        r = json.loads(line)
        objs[r["i"]] = r
    values = {int(k): v for k, v in json.loads(read_text(os.path.join(root, "decoded", "values.json"))).items()}

    def deref(v):
        if isinstance(v, dict) and "$ref" in v:
            return objs.get(v["$ref"], values.get(v["$ref"]))
        return v

    def items(v):
        c = deref(v)
        if isinstance(c, list):
            return c
        if isinstance(c, dict) and "items" in c:
            return [objs.get(i) if i in objs else values.get(i) for i in c["items"] if i]
        return []

    out = {}
    for o in objs.values():
        if o["type"] != "TowerModel":
            continue
        for ab in items(o["f"].get("behaviors")):
            if not ab or ab["type"] != "AbilityModel":
                continue
            for b in items(ab["f"].get("behaviors")):
                if b and b["type"] == "ArtilleryCommandModel":
                    frames = int(b["f"].get("buffFrames", 0)) if b["f"].get("givesBuff") else 0
                    out[(o["f"].get("_name", ""), ab["f"].get("displayName", ""))] = frames
    return out


def patch(node, path, tab, stats):
    if isinstance(node, dict):
        if "cooldown" in node and "model" in node and "name" in node and isinstance(node.get("model"), str):
            names = []
            if path[:1] == ["tower_tiers"] and len(path) > 3:
                names.append(f"{path[1]}-{path[3]}")
                if path[3].isdigit():
                    names.append(f"{path[1]} {int(path[3]) // 100}")
            for n in names:
                if (n, node["name"]) in tab:
                    node["artillery_buff"] = tab[(n, node["name"])]
                    stats[0] += 1
                    break
        for k, v in node.items():
            patch(v, path + [k], tab, stats)
    elif isinstance(node, list):
        for i, v in enumerate(node):
            patch(v, path + [str(i)], tab, stats)


def main():
    root, files = sys.argv[1], sys.argv[2:]
    tab = table(root)
    for path in files:
        with open(path, encoding="utf-8") as f:
            g = json.load(f)
        stats = [0]
        patch(g, [], tab, stats)
        with open(path, "w", encoding="utf-8") as f:
            json.dump(g, f, indent=1)
        print(path, stats[0])


if __name__ == "__main__":
    main()
