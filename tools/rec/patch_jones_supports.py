"""Patch a built game.json with Striker Jones's supports without a full game_data rebuild (step 55).

build_game_data.py now exports RateSupportExplosiveModel ("rate_explosive"), ProjectileRadiusSupportModel
("proj_radius") and RateSupportBombExpertModel ("bomb_expert") (P-JONESRATE / P-JONESRADIUS / P-BOMBEXPERT).

    python -I tools/rec/patch_jones_supports.py <local_extracted> <game.json>
"""
import json
import os
import sys

KINDS = {"RateSupportExplosiveModel": "rate_explosive", "ProjectileRadiusSupportModel": "proj_radius",
         "RateSupportBombExpertModel": "bomb_expert"}


def main():
    root, path = sys.argv[1], sys.argv[2]
    dec = os.path.join(root, "decoded")
    objs = {}
    for line in open(os.path.join(dec, "named", "objects.jsonl"), encoding="utf-8"):
        r = json.loads(line)
        objs[r["i"]] = r
    vals = {int(k): v for k, v in json.load(open(os.path.join(dec, "values.json"))).items()}

    def deref(v):
        if isinstance(v, dict) and "$ref" in v:
            i = v["$ref"]
            v = objs[i] if i in objs else vals.get(i)
        return v

    def items(v):
        v = deref(v)
        if isinstance(v, dict) and v.get("_container"):
            return [objs.get(i) for i in v["items"]]
        return v if isinstance(v, list) else []

    def strs(v):
        v = deref(v)
        if isinstance(v, dict) and v.get("_container"):
            v = v["items"]
        return [s for s in (v or []) if isinstance(s, str)]

    towers = {r["f"].get("_name"): r for r in objs.values() if r["type"] == "TowerModel"}
    g = json.load(open(path, encoding="utf-8"))
    n = 0
    for tier in g["tower_tiers"]["StrikerJones"]["tiers"].values():
        tm = towers[tier["name"]]
        old = [s for s in tier["supports"] if s["kind"] not in KINDS.values()]
        out, seen_old = [], 0
        for b in items(tm["f"]["behaviors"]):
            if not b:
                continue
            sf = b["f"]
            kind = KINDS.get(b["type"])
            if kind is None:
                continue
            mult, add = sf.get("multiplier", 0.0), sf.get("additive", 0.0)
            if b["type"] == "RateSupportBombExpertModel":
                mult, add = sf.get("rangeMultiplier", 0.0), sf.get("pierceMultiplier", 0.0)
            bases = []
            for x in items(sf.get("filters")):
                if x and x["type"] == "FilterInBaseTowerIdModel":
                    bases += strs(x["f"].get("baseIds"))
                elif x:
                    raise SystemExit(f"unhandled filter {x['type']}")
            if b["type"] == "ProjectileRadiusSupportModel":
                bases += strs(sf.get("filterTowers"))
            out.append({"kind": kind, "mult": mult, "add": add, "id": sf.get("mutatorId") or sf.get("stackName") or b["type"],
                        "global": bool(sf.get("isGlobal") or sf.get("isGlobalRange")),
                        "radius": sf["customRadius"] if sf.get("isCustomRadius") else None,
                        "self": bool(sf.get("appliesToOwningTower")), "range_life": False,
                        "only_paragon": bool(sf.get("onlyAffectParagon")), "min_tiers": [0, 0, 0],
                        "stacks": max(sf.get("maxStacks") or 0, sf.get("stackLimit") or 0, sf.get("maxStackCount") or 0, 1),
                        "sets": [], "not_parent": False, "bases": bases, "skins": [], "area_types": [], "highest_tier": None,
                        "tier_cap": sf.get("tierCap", 5), "icon": sf.get("buffIconName") if sf.get("showBuffIcon") else None,
                        "buff_name": sf.get("buffLocsName") or "", "buff_max": sf.get("maxStackSize") or 0})
            n += 1
        # (Behaviour order: the rate and radius supports come before the tower's other supports, Bomb Expert after.)
        tier["supports"] = [s for s in out if s["kind"] != "bomb_expert"] + old + [s for s in out if s["kind"] == "bomb_expert"]
    with open(path, "w", encoding="utf-8") as fh:
        json.dump(g, fh, indent=1)
    print(f"Striker Jones supports added: {n}")


if __name__ == "__main__":
    main()
