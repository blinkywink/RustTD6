"""The bloon overlay prefabs (glue, ice, bleed... on a bloon: "<overlay class><overlayType>", e.g.
WhiteRegrowGlueBasic, MoabIce) as a display plan, for export_projectiles.py to export like projectile
displays into models/projectiles/ (indexed by display GUID in its index.json).

    tools/.venv/Scripts/python.exe -I plan_overlays.py

Reads game.json's bloon overlay classes and effect overlay types; writes
local_extracted/display_plans/Overlays.json. Proprietary art: local use only.
"""
import json
import sys
from pathlib import Path

L = Path("local_extracted")


def main():
    game = json.loads((L / "game/game.json").read_text(encoding="utf-8"))
    prefabs = json.loads((L / "catalog_prefabs.json").read_text(encoding="utf-8"))
    paths = json.loads((L / "all_container_paths.json").read_text(encoding="utf-8"))
    classes = {b.get("overlayClass") for b in game["bloons"].values() if isinstance(b, dict)} - {"", None}

    overlays = set()

    def walk(v):
        if isinstance(v, dict):
            if isinstance(v.get("overlay"), str) and v["overlay"]:
                overlays.add(v["overlay"])
            for x in v.values():
                walk(x)
        elif isinstance(v, list):
            for x in v:
                walk(x)

    walk(game)
    # Those of the states the game simulates apart from its effects list (main.rs state_overlay, game.rs stage_overlays).
    overlays |= {"Galvanised", "Galvanised2", "Galvanised3", "Chilled", "Chilled2", "Chilled3", "Windlash", "Windlash2", "Windlash3", "PsiBase",
                 "SniperStun", "BenjaminTrojan", "BenjaminSyphon", "CamoBlock", "MonkeySubRadiation", "RimeOverlay",
                 # A boss's bloons: bosses.rs mark_always_rec, boss_buff_spawned.
                 "BloonariusChildren", "LychChildren", "VortexBloonSpeedBuff"} & set(game.get("overlays") or {})
    # GameData.bloonOverlayData (export_overlays.py): each type's prefab per class; a type not in
    # it: "<class><type>" (MiniLych's prefabs are named LychMini...).
    table = game.get("overlays") or {}
    names = {n for o in overlays if o in table for c, n in table[o]["assets"].items() if c in classes}
    names |= {(c.replace("MiniLych", "LychMini") + o) for c in classes for o in overlays if o not in table}
    by_name = {}
    for guid, n in prefabs.items():
        stem = n.rsplit("/", 1)[-1].removesuffix(".prefab")
        if stem in names:
            by_name.setdefault(stem, guid)
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from catalog_bin import AssetPaths
    exact = AssetPaths(L)
    plan = {}
    for stem, guid in sorted(by_name.items()):
        cand = sorted(exact.only(guid, [p for p in paths if p.endswith(f"/{stem}.prefab")]))
        if cand:
            plan[guid] = {"name": stem, "prefab": cand[0], "mapping": "bloon-overlay"}
    # An empty plan (a game.json from before the overlay classes, incomplete catalogs) would be kept
    # by the checkpoint and the overlays never exported: fail instead.
    if not plan:
        raise SystemExit(f"no bloon overlay prefab planned ({len(classes)} overlay classes, {len(overlays)} "
                         "overlay types in game.json): game.json or the catalogs are incomplete")
    out = L / "display_plans/Overlays.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    __import__("sys").path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__))); from hosted_plans import prefer  # RustTD6's 58.1 references first (hosted data)
    out.write_text(json.dumps(prefer("Overlays", {"towers": {}, "projectiles": plan}), indent=1), encoding="utf-8")
    print(len(classes), "overlay classes,", len(overlays), "overlay types,", len(plan), "overlay prefabs planned", flush=True)


if __name__ == "__main__":
    main()
