"""Export how each projectile display is sorted: local_extracted/models/projectiles/sorting.json.

Usage:
    tools/.venv/Scripts/python.exe tools/assets/export_projectile_sorting.py <game install> [--only <name>...]

{name: [[kind, layer, order, raise, add, twice], ...]}: every active renderer of the prefab, depth first (sprites in
the order export_projectiles.py's layers.json lists them):
  kind   "s" SpriteRenderer (drawn ones only, as sprite_layers), "m" (Skinned)MeshRenderer, "p" ParticleSystemRenderer
  layer  its Unity sorting layer's index (0 Default, 1 Ground, 2 Projectiles, 3 Bloons, 4 BossBloons,
         5 ProjectilesOverBloons, 6 ProjectilesOverBloons2, ... 14 OverlayEffects; TagManager order)
  order  Renderer.sortingOrder in the prefab (the game adds 20 x the entity's id)
  raise  how far its node (and the ones above it) is moved towards the camera (the `offset` component on a node:
         a Banana's sprite 200, a SpikedBall's 4, the Ace's DartGreen -20): same place on screen, other depth

  add    a sprite whose material adds its light (SrcAlpha, One: plasma blasts, the Sun Temple's): that material's _BaseColor
  twice  its node (or one above it) is moved by the display's first CustomScaleAnimator, which isn't the root: the display's
         own scale counts once more (UnityDisplayNode.set_Scale @0x181880c30 also sets that animator's RootScale)

models/projectiles/sprite_displays.json: the displays the game turns to face its camera (UnityDisplayNode.isSprite, 58.2
Initialize @0x181514830: an enabled SpriteRenderer on the root, or the root's tag Sprite), the others lie on the ground.

models/projectiles/sprite_depths.json: {name: [z per drawn sprite, as "s" above]} of the displays with one that isn't at 0: how far
its place in the prefab is towards the camera (sprite displays, which face it: along their normal) or up (the others). Unity
draws sprites of one layer and order from the farthest: an undead bloon's glow stands 2.3 behind the bloon.

And local_extracted/models/ropes/: ropes.json {display name: {png, w, h, pivot, along}} for the takedown hooks'
CreateRopeEffectModel displays (Chain, MonkeyPirateHook...): the chain's material texture, which the game puts on a
quad it builds itself (its prefab has no mesh), and the hook's sprite. `along`: its place ahead of the display.
"""
import gc
import glob
import json
import os
import sys

import UnityPy

GAME = sys.argv[1]
AA = os.path.join(GAME, "BloonsTD6_Data", "StreamingAssets", "aa", "StandaloneWindows64", "Full")
OUT = "local_extracted/models/projectiles/sorting.json"


def load_bundle(bundle):
    cached = [d for d in sorted(glob.glob(os.path.join("local_extracted/_bundle_cache", glob.escape(bundle) + "-*"))) if os.path.isfile(os.path.join(d, ".complete"))]
    if cached:
        return UnityPy.load(*[os.path.join(cached[0], f) for f in sorted(os.listdir(cached[0]))])
    return UnityPy.load(os.path.join(AA, bundle))


def renderers(root):
    af = root.assets_file
    out = []

    def tree(pid):
        o = af.objects.get(pid)
        if o is None:
            return None, {}
        try:
            return o.type.name, o.read_typetree()
        except Exception:
            return o.type.name, {}

    def additive(t):
        m = (t.get("m_Materials") or [{"m_FileID": 1}])[0]
        if m["m_FileID"] != 0 or m["m_PathID"] not in af.objects:
            return None  # (Sprites-Default, in Unity's own resources)
        s = af.objects[m["m_PathID"]].read().m_SavedProperties
        f = dict(s.m_Floats)
        if f.get("_SrcBlend") != 5.0 or f.get("_DstBlend") != 1.0:
            return None
        c = dict(s.m_Colors).get("_BaseColor")
        return [round(v, 4) for v in (c.r, c.g, c.b, c.a)] if c else [1.0, 1.0, 1.0, 1.0]

    scaled = []  # (what the first CustomScaleAnimator moves; GetComponentInChildren's order)

    def find(go_id):
        go = af.objects[go_id].read_typetree()
        if not go.get("m_IsActive", 1):
            return False
        comps = [tree(c["component"]["m_PathID"]) for c in go["m_Component"]]
        for kind, t in comps:
            if kind == "MonoBehaviour" and isinstance(t.get("curve"), dict) and "duration" in t and "useUnscaledTime" in t \
                    and not {"color1", "rotationsPerDuration", "startOffset", "startPoint"} & set(t):
                scaled.append((t.get("target") or {}).get("m_PathID") or go_id)
                return True
        return any(find(af.objects[ch["m_PathID"]].read_typetree()["m_GameObject"]["m_PathID"])
                   for kind, t in comps if kind in ("Transform", "RectTransform") for ch in t["m_Children"])

    find(root.path_id)

    def walk(go_id, raised, twice=False):
        go = af.objects[go_id].read_typetree()
        if not go.get("m_IsActive", 1):
            return
        twice = twice or go_id != root.path_id and go_id in scaled
        comps = [tree(c["component"]["m_PathID"]) for c in go["m_Component"]]
        for kind, t in comps:
            if kind == "MonoBehaviour" and isinstance(t.get("offset"), float) and t.get("m_Enabled", 1) \
                    and not set(t) - {"m_GameObject", "m_Enabled", "m_Script", "m_Name", "offset"}:
                raised += t["offset"]
        for kind, t in comps:
            k = {"SpriteRenderer": "s", "MeshRenderer": "m", "SkinnedMeshRenderer": "m", "ParticleSystemRenderer": "p"}.get(kind)
            if k is None or not t.get("m_Enabled", 1):
                continue
            if k == "s":
                sp = t["m_Sprite"]
                if not sp["m_PathID"] or sp["m_FileID"] != 0 or sp["m_PathID"] not in af.objects or (t.get("m_Color") or {}).get("a", 1.0) <= 0.001:
                    continue
            out.append([k, t.get("m_SortingLayer", 0), t.get("m_SortingOrder", 0), round(raised, 4), additive(t) if k == "s" else None, twice])
        for kind, t in comps:
            if kind in ("Transform", "RectTransform"):
                for ch in t["m_Children"]:
                    walk(af.objects[ch["m_PathID"]].read_typetree()["m_GameObject"]["m_PathID"], raised, twice)

    walk(root.path_id, 0.0)
    return out


def depths(root, facing):
    """Each drawn sprite's place along the display's own normal (the root's rotation is the display's, export_projectiles.py)."""
    af = root.assets_file
    out = []

    def turn(q, v):
        x, y, z, w = q
        t = (2 * (y * v[2] - z * v[1]), 2 * (z * v[0] - x * v[2]), 2 * (x * v[1] - y * v[0]))
        return (v[0] + w * t[0] + y * t[2] - z * t[1], v[1] + w * t[1] + z * t[0] - x * t[2], v[2] + w * t[2] + x * t[1] - y * t[0])

    def walk(go_id, axis, at):
        # (at: its place along the normal; axis: the normal in this node's space, scaled as it is.)
        go = af.objects[go_id].read_typetree()
        if not go.get("m_IsActive", 1):
            return
        comps = [o for o in (af.objects.get(c["component"]["m_PathID"]) for c in go["m_Component"]) if o is not None]
        for o in comps:
            if o.type.name == "SpriteRenderer":
                t = o.read_typetree()
                sp = t["m_Sprite"]
                if t.get("m_Enabled", 1) and sp["m_PathID"] and sp["m_FileID"] == 0 and sp["m_PathID"] in af.objects \
                        and (t.get("m_Color") or {}).get("a", 1.0) > 0.001:
                    out.append(round(at, 4) + 0.0)
        for o in comps:
            if o.type.name in ("Transform", "RectTransform"):
                for ch in o.read_typetree()["m_Children"]:
                    t = af.objects[ch["m_PathID"]].read_typetree()
                    p, r, s = t["m_LocalPosition"], t["m_LocalRotation"], t["m_LocalScale"]
                    a = turn((-r["x"], -r["y"], -r["z"], r["w"]), axis)
                    walk(t["m_GameObject"]["m_PathID"], (a[0] * s["x"], a[1] * s["y"], a[2] * s["z"]),
                         at + axis[0] * p["x"] + axis[1] * p["y"] + axis[2] * p["z"])

    walk(root.path_id, (0.0, 0.0, -1.0) if facing else (0.0, 1.0, 0.0), 0.0)
    return out


def is_sprite(root):
    go = root.read_typetree()
    comps = [root.assets_file.objects.get(c["component"]["m_PathID"]) for c in go["m_Component"]]
    sprite = next((o for o in comps if o is not None and o.type.name == "SpriteRenderer"), None)
    return go.get("m_Tag") == 20008 or sprite is not None and bool(sprite.read_typetree()["m_Enabled"])


def ropes(index):
    # (From the decoded models, as export_pending_models.py: this step doesn't wait for game.json.)
    prefabs = json.load(open("local_extracted/catalog_prefabs.json", encoding="utf-8"))
    names = set()
    with open("local_extracted/decoded/named/objects.jsonl", encoding="utf-8") as stream:
        for line in stream:
            if '"CreateRopeEffectModel"' in line:
                r = json.loads(line)
                if r["type"] == "CreateRopeEffectModel":
                    names.update(prefabs[g].rsplit("/", 1)[-1].removesuffix(".prefab")
                                 for g in (r["f"].get("assetId"), r["f"].get("endAssetId")) if g in prefabs)
    folder = "local_extracted/models/ropes"
    os.makedirs(folder, exist_ok=True)
    out = {}
    found = {}
    for name in sorted(names):
        prefab = min((p for p in index if p.endswith(f"/{name}.prefab")), key=lambda p: ("/Generated/" in p, p), default=None)
        if prefab is not None:
            found[name] = prefab
    # (One bundle in memory at a time: every name below that points into the last one is dropped before the next is read.)
    table = bundle = None
    for name, prefab in sorted(found.items(), key=lambda x: (index[x[1]], x[0])):
        if index[prefab] != bundle:
            table = root = af = comps = o = sp = mat = texs = tx = None
            gc.collect()
            bundle = index[prefab]
            table = dict(load_bundle(bundle).container.items())
        root = table[prefab]
        root = root.deref() if hasattr(root, "deref") else root
        af = root.assets_file
        todo = [root.path_id]
        while todo and name not in out:
            comps = [af.objects[c["component"]["m_PathID"]] for c in af.objects[todo.pop(0)].read_typetree()["m_Component"]]
            along = 0.0
            for o in comps:
                if o.type.name == "Transform":
                    t = o.read_typetree()
                    along = t["m_LocalPosition"]["z"]
                    todo += [af.objects[ch["m_PathID"]].read_typetree()["m_GameObject"]["m_PathID"] for ch in t["m_Children"]]
            for o in comps:
                if o.type.name == "SpriteRenderer":
                    sp = o.read().m_Sprite.read()
                    image, w, h, pivot = sp.image, sp.m_Rect.width / sp.m_PixelsToUnits, sp.m_Rect.height / sp.m_PixelsToUnits, [sp.m_Pivot.x, sp.m_Pivot.y]
                elif o.type.name == "MeshRenderer":
                    mat = o.read().m_Materials[0].read()
                    texs = {k: v.m_Texture for k, v in mat.m_SavedProperties.m_TexEnvs if v.m_Texture}
                    tx = texs.get("_BaseMap") or texs.get("_MainTex")
                    if not tx:
                        continue
                    image, w, h, pivot, along = tx.read().image, 0.0, 0.0, [0.5, 0.5], 0.0
                else:
                    continue
                image.save(os.path.join(folder, name + ".png"))
                out[name] = {"png": name + ".png", "w": w, "h": h, "pivot": pivot, "along": along}
    json.dump(dict(sorted(out.items())), open(os.path.join(folder, "ropes.json"), "w"), indent=1)
    print(f"ropes: {len(out)} of {len(names)}")


def main():
    index = json.load(open("local_extracted/all_container_paths.json"))
    by_bundle = {}
    import shot_names
    # --only <name>...: just these displays, merged into the files there (export_hero_skins.py).
    only = set(sys.argv[3:]) if sys.argv[2:3] == ["--only"] else None
    for p in shot_names.load().values():
        if p["prefab"] in index and (only is None or p["name"] in only):
            by_bundle.setdefault(index[p["prefab"]], {})[p["name"]] = p["prefab"]
    out, facing, deep = {}, [], {}
    env = None
    for bundle, names in sorted(by_bundle.items()):
        env = None
        gc.collect()
        env = load_bundle(bundle)
        table = dict(env.container.items())
        for name, prefab in sorted(names.items()):
            if prefab in table:
                root = table[prefab]
                root = root.deref() if hasattr(root, "deref") else root
                out[name] = renderers(root)
                if is_sprite(root):
                    facing.append(name)
                d = depths(root, name in facing[-1:])
                if any(d):
                    deep[name] = d
    sprite_file = os.path.join(os.path.dirname(OUT), "sprite_displays.json")
    depth_file = os.path.join(os.path.dirname(OUT), "sprite_depths.json")
    count = len(out)
    if only is not None and os.path.exists(OUT):
        out = {**json.load(open(OUT)), **out}
        facing += [n for n in json.load(open(sprite_file)) if n not in only]
        if os.path.exists(depth_file):
            deep = {**{n: d for n, d in json.load(open(depth_file)).items() if n not in only}, **deep}
    json.dump(dict(sorted(out.items())), open(OUT + ".tmp", "w"), separators=(",", ":"))
    os.replace(OUT + ".tmp", OUT)
    json.dump(sorted(facing), open(sprite_file, "w"), indent=0)
    json.dump(dict(sorted(deep.items())), open(depth_file, "w"), separators=(",", ":"))
    print(f"projectile sorting: {count} displays")
    if only is not None:
        return
    env = table = root = None
    gc.collect()
    ropes(index)


if __name__ == "__main__":
    main()
