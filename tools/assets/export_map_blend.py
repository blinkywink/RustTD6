"""Each map scene's transparent materials, for the renderer to draw blended instead of opaque.

    tools/.venv/Scripts/python.exe -I tools/assets/export_map_blend.py <game install> [map key ...]

Reads every Material in map_<key>_*.bundle and writes local_extracted/models/map_<key>/blend.json,
{material name: "alpha" | "add"}, for materials Unity draws transparent: URP _Surface 1, a
transparent keyword, or render queue >= 2500 (_DstBlend One: additive, else alpha). Opaque
materials are left out. (Midnight Mansion's LightningStrike window flash, URP Unlit transparent at
29% alpha, drew as a solid cyan block.)

Also queue.json, what is drawn before the towers' ground shadows (NinjaKiwi/BTD6/Shadow: queue Geometry-1 = 1999, ZTest
Always, so they darken the grass blades and the ground and nothing drawn later): {"material" or "object/material": render
queue} for the renderers' materials below 1999, from the material or its shader's Queue tag, shared bundles' too. A name
with two queues in one scene is listed by object. Proprietary data: local use only.
"""
import glob
import json
import os
import re
import sys
from collections import defaultdict

import UnityPy

GAME = sys.argv[1]
AA = os.path.join(GAME, "BloonsTD6_Data", "StreamingAssets", "aa", "StandaloneWindows64", "Full")
L = "local_extracted"


def blend_of(t):
    sp = t["m_SavedProperties"]
    floats = dict(sp.get("m_Floats", []))
    kw = " ".join(t.get("m_ValidKeywords") or []) + " " + str(t.get("m_ShaderKeywords") or "")
    queue = t.get("m_CustomRenderQueue", -1)
    transparent = floats.get("_Surface", 0.0) == 1.0 or "TRANSPARENT" in kw.upper() or queue >= 2500
    if not transparent:
        return None
    return "add" if floats.get("_DstBlend") == 1.0 else "alpha"


def fades(af, sh, cabs, own, names):
    """NinjaKiwi/BTD6/Shadow blends whatever its material says (Blend One OneMinusSrcAlpha): Bloody Puddles' ground under the wrecks,
    which fades as the bulldozer clears them."""
    f = _file(af, sh["m_FileID"], cabs, own) if sh["m_PathID"] else None
    if f is None or sh["m_PathID"] not in f.objects:
        return None
    key = (f.name, sh["m_PathID"])
    if key not in names:
        names[key] = f.objects[sh["m_PathID"]].read_typetree()["m_ParsedForm"]["m_Name"]
    return "alpha" if names[key] == "NinjaKiwi/BTD6/Shadow" else None


TAGS = {"background": 1000, "geometry": 2000, "alphatest": 2450, "transparent": 3000, "overlay": 4000}
SHADOW_QUEUE = 1999
_CABS = {}


def _file(af, file_id, cabs, own):
    """The serialized file a PPtr's m_FileID names: this one, the scene's other one (<cab>.sharedAssets; `own`) or a
    shared bundle's (kept open)."""
    if file_id == 0:
        return af
    name = af.externals[file_id - 1].path.split("/")[-1].lower()
    cab = name.split(".")[0]
    if name in own:
        return own[name]
    if name not in _CABS:
        _CABS[name] = None
        if cab in cabs and os.path.exists(os.path.join(AA, cabs[cab])):
            env = UnityPy.load(os.path.join(AA, cabs[cab]))
            _CABS.update({a.name.lower(): a for a in env.assets})
    return _CABS[name]


def _tag_queue(af, pid, seen):
    """A shader's own queue: its first sub-shader's Queue tag (none: Geometry)."""
    key = (af.name, pid)
    if key not in seen:
        f = af.objects[pid].read_typetree()["m_ParsedForm"]
        tags = {k.lower(): v for k, v in f["m_SubShaders"][0]["m_Tags"]["tags"]} if f["m_SubShaders"] else {}
        m = re.match(r"(\w+)\s*([+-]\d+)?$", tags.get("queue", "Geometry").strip())
        seen[key] = TAGS.get(m[1].lower(), 2000) + int(m[2] or 0) if m else 2000
    return seen[key]


def queues(env, cabs, seen):
    """queue.json's content for a scene."""
    mats, by = {}, defaultdict(dict)
    own = {a.name.lower(): a for a in env.assets}
    for o in env.objects:
        if o.type.name not in ("MeshRenderer", "SkinnedMeshRenderer"):
            continue
        r, af = o.read_typetree(), o.assets_file
        go = af.objects.get(r["m_GameObject"]["m_PathID"])
        for ptr in r["m_Materials"]:
            f = _file(af, ptr["m_FileID"], cabs, own) if ptr["m_PathID"] else None
            if f is None or ptr["m_PathID"] not in f.objects:
                continue
            key = (f.name, ptr["m_PathID"])
            if key not in mats:
                t = f.objects[ptr["m_PathID"]].read_typetree()
                q, sh = t.get("m_CustomRenderQueue", -1), t["m_Shader"]
                if q < 0:
                    sf = _file(f, sh["m_FileID"], cabs, own) if sh["m_PathID"] else None
                    q = _tag_queue(sf, sh["m_PathID"], seen) if sf is not None and sh["m_PathID"] in sf.objects else 2000
                mats[key] = (t["m_Name"], q)
            name, q = mats[key]
            by[name].setdefault(q, set()).add(go.read_typetree()["m_Name"] if go is not None else "")
    out = {}
    for name, qs in by.items():
        if len(qs) == 1:
            out.update({name: q for q in qs if q < SHADOW_QUEUE})
        else:
            out.update({f"{obj}/{name}": q for q, objs in qs.items() if q < SHADOW_QUEUE for obj in objs})
    return out


def main():
    keys = sys.argv[2:] or sorted(d[4:] for d in os.listdir(os.path.join(L, "models")) if d.startswith("map_"))
    cabs = json.load(open(os.path.join(L, "cab_index.json"), encoding="utf-8"))
    seen, names = {}, {}
    for key in keys:
        out_dir = os.path.join(L, "models", f"map_{key}")
        bundles = glob.glob(os.path.join(AA, f"map_{key}_*.bundle"))
        if not bundles or not os.path.isdir(out_dir):
            continue
        try:
            env = UnityPy.load(*bundles)
        except Exception as e:
            print(key, "load failed:", type(e).__name__, e, flush=True)
            continue
        found, own = {}, {a.name.lower(): a for a in env.assets}
        for o in env.objects:
            if o.type.name != "Material":
                continue
            try:
                t = o.read_typetree()
            except Exception:
                continue
            b = blend_of(t) or fades(o.assets_file, t["m_Shader"], cabs, own, names)
            if b:
                found[t["m_Name"]] = b
        json.dump(found, open(os.path.join(out_dir, "blend.json"), "w"), indent=1, sort_keys=True)
        below = queues(env, cabs, seen)
        json.dump(below, open(os.path.join(out_dir, "queue.json"), "w"), indent=1, sort_keys=True)
        print(key, len(found), "transparent materials,", len(below), "below the shadows", flush=True)
        del env


if __name__ == "__main__":
    main()
