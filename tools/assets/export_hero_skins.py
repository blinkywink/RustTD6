"""The looks each hero skin swaps, from the game's own SkinData.

Usage: python -I tools/assets/export_hero_skins.py GAME [--only <hero>[,<hero>]] [--missing]   (from the folder that holds local_extracted)

SkinData lists {assetToReplace, assetReplacement} pairs: SwapPrefab (tower models, sub-towers, air units, shots, effects), SwapSprite
(portraits, icons), SwapShopProjectilePrefab / SwapShopPortrait / SwapShopSprite (Geraldo's items), SwapOverlay (bloon overlay classes) and
SwapProjectileSpriteGroup. CosmeticHelper.ApplyTowerSkinToTowerModel (VERIFIED-DECOMP 58.2 @0x18139e270) puts each replacement where the
hero's own models name the original. Here every replacement is exported in each form the original has (a level's model beside it, a shot, an
effect, the particles inside a model...), and <EXTRACTED>/game/hero_skins.json says what replaces what:
    {hero: {skin id (the asset's name, as in the menu and the saved pick): {"models": {level model's folder: folder}, "names": {effect, sub-tower or air unit: name}, "guids": {shot: shot},
                       "sprites": {name: name}, "overlays": {class: class}}}}
Names are the exported folders' (the prefab's file name). Needs every step that exports the originals. --missing leaves the models that
are there. Proprietary art: local use only.
"""
import gc
import glob
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
L = Path("local_extracted")
# (Where a model of the original's name lies under models/, and the prefix of its own particles' effect.)
KINDS = {"subtowers": "sub", "air": "air", "fans": None, "extra": "sub"}


def read(path, default=None):
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return default


def skin_list(game):
    """Every SkinData of the game, in its order."""
    import UnityPy
    import bundle_index
    base = Path(game) / "BloonsTD6_Data/StreamingAssets/aa/StandaloneWindows64/Full"
    env = UnityPy.load(bundle_index.game_data(Path(game), L), *glob.glob(str(base / "*_monoscripts_*.bundle")))
    gd = env.container["Assets/Data/GameData.asset"]
    gd = gd.deref() if hasattr(gd, "deref") else gd
    skins = gd.assets_file.objects[gd.read_typetree()["skinsData"]["m_PathID"]]
    return [skins.assets_file.objects[p["m_PathID"]].read_typetree() for p in skins.read_typetree()["SkinList"]["items"]]


def stem(path):
    return os.path.splitext(os.path.basename(path))[0].strip()


def prefab_of(guid, catalog, containers, hero):
    """The prefab a GUID names: its baked copy (Assets/Generated) before the source, as build_display_plan.py."""
    found = [p for p in catalog.get(guid, ()) if p.endswith(".prefab") and p in containers]
    return min(found, key=lambda p: (f"/Monkeys/{hero}/" not in p, "/Effects/" in p, p), default=None)


def pairs(skin, *fields):
    for field in fields:
        for swap in skin[field]["items"]:
            a, b = swap["assetToReplace"], swap["assetReplacement"]
            a, b = (x["guidRef"] if isinstance(x, dict) else x for x in (a, b))
            if a and b and a != b:
                yield a, b


def sprite_groups(game, skin, catalog, containers):
    """SwapProjectileSpriteGroup: a shot that looks after its pierce left (Geraldo's nails) gets the pictures of another group, in order."""
    groups = skin["SwapProjectileSpriteGroupContainer"]["items"]
    if not groups:
        return []
    import UnityPy
    shots, found = {}, []

    def walk(v):
        if isinstance(v, dict):
            if v.get("pierce_sprites"):
                shots.setdefault(v.get("pid"), v["pierce_sprites"])
            v = v.values()
        if not isinstance(v, str) and hasattr(v, "__iter__"):
            for x in v:
                walk(x)
    walk(read(L / "game/game.json", {}).get("geraldo", []))
    base = Path(game) / "BloonsTD6_Data/StreamingAssets/aa/StandaloneWindows64/Full"
    paths = {g["projectileSaveId"]: prefab_of(g["newSpriteGroup"]["guidRef"], catalog, containers, skin["baseTowerName"]) for g in groups}
    env = UnityPy.load(*{str(base / containers[p]) for p in paths.values()}, *glob.glob(str(base / "*_monoscripts_*.bundle")))
    for shot, path in paths.items():
        root = env.container[path]
        root = root.deref() if hasattr(root, "deref") else root
        for c in root.read_typetree()["m_Component"]:
            part = root.assets_file.objects[c["component"]["m_PathID"]]
            if part.type.name == "MonoBehaviour":
                new = [x["guidRef"] for x in part.read_typetree().get("prefabReferences", [])]
                if len(new) != len(shots.get(shot, [])):
                    print("hero skin: another number of pictures", shot, len(new), len(shots.get(shot, [])), flush=True)
                found += zip(shots.get(shot, []), new)
    return found


def has_effect(name):
    return any((L / "effects" / name).glob("effect.json*"))


def tool(name, *args):
    subprocess.run([sys.executable, "-X", "utf8", str(HERE / name), *map(str, args)], check=True)


def main():
    game = sys.argv[1]
    only = set(sys.argv[sys.argv.index("--only") + 1].split(",")) if "--only" in sys.argv else None
    containers = read(L / "all_container_paths.json")
    catalog = read(L / "catalog_paths.json", {})
    sprites = read(L / "catalog_sprite_paths.json", {})
    shot_index = read(L / "models/projectiles/index.json", {})
    out = read(L / "game/hero_skins.json", {}) if only else {}
    models, effects, shots, art, tier_fx = {}, set(), {}, {}, {}
    missing = []

    twin = {}  # skin model's folder -> its original's

    def model(folder, prefab, original=None):
        models[str(folder)] = [str(folder), containers[prefab].rsplit("_", 1)[0], prefab]
        if original:
            twin[str(folder)] = str(original)

    # Corvus's Spirit in Aggression, his hand in Ancestral Might while Echo runs (the spells' `swap`): no tower step makes them, and his
    # skin has its own.
    spells = [x for t in read(L / "game/game.json", {}).get("tower_tiers", {}).get("Corvus", {}).get("tiers", {}).values() for x in t.get("spells") or []]
    swapped = {}
    for name in sorted({x["swap"] for x in spells if x.get("swap") and x.get("name") == "Aggression"}):
        prefab = next((c for c in sorted(containers) if c.startswith("Assets/Monkeys/Corvus/") and stem(c) == name), None)
        if prefab:
            swapped[name] = "air"
            model(L / "models/air" / name, prefab)
            effects.add(f"air:{prefab}")
        else:
            print("hero skin: not exported", name, flush=True)

    hand = L / "models/Corvus/tiers"
    for name in sorted({x["swap"] for x in spells if x.get("swap") and x.get("name") == "AncestralMight"}):
        prefab = next((c for c in sorted(containers) if c.startswith("Assets/Monkeys/Corvus/") and stem(c) == name), None)
        if prefab and (hand / (name + "Single") / "meta.json").is_file():
            swapped[name] = "tiers"
            model(hand / name, prefab, hand / (name + "Single"))
            tier_fx.setdefault("Corvus", {})[name] = prefab
        else:
            print("hero skin: not exported", name, flush=True)

    for skin in skin_list(game):
        hero = skin["baseTowerName"]
        if skin["isDefaultTowerSkin"] or only and hero not in only:
            continue
        entry = {"models": {}, "names": {}, "guids": {}, "sprites": {}, "overlays": dict(pairs(skin, "SwapOverlayContainer"))}
        tiers = L / "models" / hero / "tiers"
        for old, new in list(pairs(skin, "SwapPrefabContainer", "SwapShopProjectilePrefabContainer")) + sprite_groups(game, skin, catalog, containers):
            source, prefab = prefab_of(old, catalog, containers, hero), prefab_of(new, catalog, containers, hero)
            if not source or not prefab:
                missing.append((skin["m_Name"], old, new))
                continue
            if "/3D UI/" in source:  # (TowerModel.icon3D, the 3D shop shelf's model: shown nowhere in the match.)
                continue
            a, b = stem(source), stem(prefab)
            at, bt = a.replace(" ", "_"), b.replace(" ", "_")
            made = named = False
            if (tiers / at / "meta.json").is_file() or swapped.get(a) == "tiers":
                model(tiers / bt, prefab, tiers / (at + "Single" if swapped.get(a) == "tiers" else at))
                entry["models"][at] = bt
                made = True
                # (Whatever the default look has: Psimbals' notes, Biker Bones' flames and Galaxili's water are theirs alone.)
                tier_fx.setdefault(hero, {})[bt] = prefab
            for kind, prefix in KINDS.items():
                if (L / "models" / kind / a / "meta.json").is_file() or swapped.get(a) == kind:
                    model(L / "models" / kind / b, prefab, L / "models" / kind / a)
                    named = True
                    if prefix and (has_effect(f"{prefix}_{a}") or a in swapped):
                        effects.add(f"{prefix}:{prefab}")
            shot = shot_index.get(old)
            if shot:
                shots[new] = {"name": b, "prefab": prefab}
                entry["guids"][old] = new
                made = True
                # (Its own particle systems, whether or not the default shot has any: the glow of Lifeguard Brickell's first buoy, 0.056 wide in
                # the real skin_AdmiralBrickell_LifeguardBrickell_l20; the default sea mine has none.)
                effects.add(f"proj:{prefab}")
            if has_effect(a):
                effects.add(prefab)
                named = True
            if named and entry["names"].setdefault(a, b) != b:
                print("hero skin: two looks for one name", skin["m_Name"], a, entry["names"][a], b, flush=True)
            if not made and not named:
                missing.append((skin["m_Name"], a, b))
        for old, new in pairs(skin, "SwapSpriteContainer", "SwapShopSpriteContainer", "SwapShopPortraitContainer"):
            a, b = sprites.get(old), sprites.get(new)
            # (An atlas sprite's "guid[name]" is in no catalog file: the menus' own atlases have it.)
            if a and b:
                # (Two skins' pictures and the original's can share a name: GwendolinPortrait. The skin's is told apart by "@".)
                name = f'{stem(b)}@{"".join(skin["m_Name"].split())}'
                entry["sprites"][stem(a)] = name
                art[name] = b
            elif "[" in old and "[" in new:
                entry["sprites"][old.split("[")[1].rstrip("]")] = new.split("[")[1].rstrip("]")
        out.setdefault(hero, {})[skin["m_Name"]] = entry
    # What the skins' abilities put on bloons (SwapOverlay): the new types' prefabs of the classes there are, displays like the default
    # types' (plan_overlays.py, which knows those of the models alone).
    data = read(L / "game/game.json", {})
    table, classes = data.get("overlays") or {}, {b.get("overlayClass") for b in data.get("bloons", {}).values() if isinstance(b, dict)}
    guids = {}
    for guid, paths in catalog.items():
        prefab = next((p for p in paths if p.endswith(".prefab") and p in containers), None)
        if prefab:
            guids.setdefault(stem(prefab), (guid, prefab))
    for old, new in sorted({x for of in out.values() for e in of.values() for x in e["overlays"].items()}):
        for c, b in sorted((table.get(new) or {"assets": {}})["assets"].items()):
            if c not in classes:
                continue
            if b not in guids:
                missing.append((new, c, b))
                continue
            guid, prefab = guids[b]
            shots[guid] = {"name": b, "prefab": prefab}
            if has_effect(f'proj_{((table.get(old) or {"assets": {}})["assets"]).get(c)}'):
                effects.add(f"proj:{prefab}")
    for m in missing:
        print("hero skin: not exported", *m, flush=True)

    # The shots go through a display plan of their own, as the Trophy Store's do: every later pass over the plans has them too.
    plan_path = L / "display_plans/HeroSkins.json"
    if only:
        shots = {**read(plan_path, {"projectiles": {}})["projectiles"], **shots}
    plan_path.write_text(json.dumps({"projectiles": shots}, indent=1, sort_keys=True), encoding="utf-8")
    # (The bundles read above: several GB, and the exporters below size their workers by what is free.)
    gc.collect()
    from model_batch import few, run
    print(len(models), "hero skin models,", len(shots), "shots,", len(effects), "effects,", len(art), "sprites", flush=True)
    new = few(m for m in models if not (Path(m) / "meta.json").is_file())
    if models and (new or "--missing" not in sys.argv):
        os.environ["RRBTD6_ATTACH_SPRITES"] = "1"
        run(game, [models[m] for m in (new if "--missing" in sys.argv else models)])
    import shot_names
    of = {g: p["name"] for g, p in shot_names.load(L).items()}
    # (Not few(): the other steps' export_projectiles.py runs take every planned shot, on an update these too.)
    names = sorted({of[g] for g in shots})
    if names:
        tool("export_projectiles.py", game, *names)

    def effect_name(e):
        kind, colon, path = e.rpartition(":")
        return (kind + "_" if colon else "") + stem(path)
    # (Shots without a particle system have no effect: kept in a list, so that an update doesn't look again.)
    plain_path = L / "effects/skin_shots_plain.json"
    plain = set(read(plain_path, []))
    todo = few(sorted(e for e in effects if e not in plain and not has_effect(effect_name(e))))
    for i in range(0, len(todo), 40):
        tool("export_particles.py", game, L / "effects", *todo[i:i + 40])
    plain |= {e for e in todo if e.startswith("proj:") and not has_effect(effect_name(e))}
    plain_path.write_text(json.dumps(sorted(plain), indent=1), encoding="utf-8")
    # The particles inside the levels' models: effects/skin_tiers.json {hero: {model: effect}}.
    fx_path = L / "effects/skin_tiers.json"
    done = read(fx_path, {})
    jobs = [f"tier:{hero}:{prefab}" for hero, of in sorted(tier_fx.items()) for m, prefab in sorted(of.items()) if m not in done.get(hero, {}) and m not in done.get("_none", {})]
    jobs = few(jobs)
    if jobs:
        tool("export_particles.py", game, L / "effects", *jobs)
    portraits = L / "ui/portraits/_skins"
    todo = {name: path for name, path in sorted(art.items()) if not (portraits / f"{name}.png").is_file()}
    if todo:
        manifest, tmp = L / ".hero_skin_art.json", L / ".hero_skin_art"
        manifest.write_text(json.dumps([{"out": str(tmp / name), "paths": [path]} for name, path in todo.items()]), encoding="utf-8")
        portraits.mkdir(parents=True, exist_ok=True)
        try:
            tool("export_textures.py", game, "--jobs", manifest)
            for name, path in todo.items():
                made = tmp / name / (stem(path) + ".png")
                if made.is_file():
                    os.replace(made, portraits / f"{name}.png")
                else:
                    print("hero skin: no picture", name, path, flush=True)
        finally:
            manifest.unlink(missing_ok=True)
            shutil.rmtree(tmp, ignore_errors=True)
    # What the later passes write beside each model: its states' clips, the parts with clips of their own. (Also for a model an
    # interrupted run left without them: the original has the file, the skin's doesn't.)
    def bare(file, m):
        return m in new or (Path(twin[m]) / file).is_file() and not (Path(m) / file).is_file()
    late = [m for m in models if m in twin and bare("states.json", m)] + [m for m in new if m not in twin]
    if late:
        # (Two at least: one argument is a name filter there.)
        tool("export_anim_states.py", game, *late, *late[:1])
    late = [m for m in models if m in twin and (bare("inner.json", m) or bare("turns.json", m))] + [m for m in new if m not in twin]
    if late:
        tool("export_inner_clips.py", game, *[m.replace("\\", "/") for m in late])
    if names:
        tool("export_projectile_sorting.py", game, "--only", *names)
    (L / "game/hero_skins.json").write_text(json.dumps(out, indent=1, sort_keys=True), encoding="utf-8")


if __name__ == "__main__":
    main()
