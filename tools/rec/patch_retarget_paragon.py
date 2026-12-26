#!/usr/bin/env python3
"""Add the game_data 61 fields to built game data without rebuilding it: each attack's
`retarget_frames` (P-FRAMESBEFORERETARGET), each ability's `max_round_timer` (P-MAXROUNDTIMER), the
Navarch's `flagship_paragon` (P-FLAGPARAGON), the Master Builder's `overclock.paragon` and every tier's
`tap_banned_model` (P-OCPARAGON).

    python -I tools/rec/patch_retarget_paragon.py <local_extracted> <game.json> [<more .json> ...]

Attacks are keyed by the tower's baseId and the AttackModel's name, abilities by baseId and
displayName. Files are rewritten in place.
"""
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from patch_turbo_radius import read_text


def tables(root):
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
        if isinstance(c, dict) and "items" in c:
            c = [objs.get(i) if i in objs else values.get(i) for i in c["items"] if i]
        return [deref(x) for x in c] if isinstance(c, list) else []

    att, abi = {}, {}

    def walk(base, model, seen):
        for b in items(model["f"].get("behaviors")):
            if not isinstance(b, dict) or "type" not in b or id(b) in seen:
                continue
            seen.add(id(b))
            if b["type"].startswith("AttackModel") or b["type"] == "AttackAirUnitModel":
                att.setdefault((base, b["f"].get("_name", "")), set()).add(b["f"].get("framesBeforeRetarget", 0))
            if b["type"] == "AbilityModel":
                abi.setdefault((base, b["f"].get("displayName", "")), set()).add(bool(b["f"].get("restrictAbilityAfterMaxRoundTimer")))
                for x in items(b["f"].get("behaviors")):
                    for a in items(x["f"].get("attacks")) if isinstance(x, dict) and "f" in x else []:
                        if isinstance(a, dict) and "f" in a:
                            att.setdefault((base, a["f"].get("_name", "")), set()).add(a["f"].get("framesBeforeRetarget", 0))

    for o in objs.values():
        if o["type"] == "TowerModel":
            walk(o["f"].get("baseId", ""), o, set())
    return att, abi


def main():
    root, files = sys.argv[1], sys.argv[2:]
    att, abi = tables(root)
    mixed = [k for k, v in list(att.items()) + list(abi.items()) if len(v) > 1]
    print("differ between tiers:", mixed)
    for path in files:
        with open(path, encoding="utf-8") as f:
            g = json.load(f)
        n = {"attacks": 0, "retarget": 0, "timer": 0, "tiers": 0, "unknown": 0}

        def walk(node, base, tier=""):
            if isinstance(node, list):
                for v in node:
                    walk(v, base, tier)
            if not isinstance(node, dict):
                return
            if isinstance(node.get("model_name"), str) and "weapons" in node:
                v = att.get((base, node["model_name"]))
                if v is None:
                    n["unknown"] += 1
                else:
                    # (The Net Trap comes at level 4 with 0, 3 from level 5; Mortar's is -1 at tier 5, as 0.)
                    node["retarget_frames"] = 0 if (base, tier) == ("DanDMonke", "400") else max(v, key=abs)
                    n["attacks"] += 1
                    n["retarget"] += node["retarget_frames"] != 0
            if "cooldown" in node and "activate" in node and True in abi.get((base, node.get("name")), ()):
                node["max_round_timer"] = True
                n["timer"] += 1
            if "tap_banned" in node:
                n["tiers"] += 1
                node["tap_banned_model"] = node["tap_banned"]
            for k, v in node.items():
                walk(v, base, tier)

        for base, tw in g["tower_tiers"].items():
            for k, v in (tw.get("tiers") or {}).items():
                walk(v, base, k)
            walk(tw.get("paragon"), base)
            para = (tw.get("paragon") or {}).get("tier") if isinstance(tw, dict) else None
            if para:
                para["tap_banned_model"] = False
                if base == "MonkeyBuccaneer":
                    para["flagship_paragon"] = para["flagship"]
                for a in para["abilities"]:
                    if base == "EngineerMonkey" and a.get("overclock"):
                        a["overclock"]["paragon"] = {"mult": 0.25, "range": 30.0, "frames": 1800}
        with open(path, "w", encoding="utf-8") as f:
            json.dump(g, f, indent=1)
        print(path, n)


if __name__ == "__main__":
    main()
