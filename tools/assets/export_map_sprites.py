"""Each map scene's SpriteRenderers as further parts of its model: the soft shadows under props (RadialShadow,
SquareRadialShadow), Encrypted's candle rings, OneTwoTree's and Quiet Street's fairy lights, lizards, sharks, bats.

    tools/.venv/Scripts/python.exe -I tools/assets/export_map_sprites.py <game install> [map key ...]

Appended to local_extracted/models/map_<key> (meta.json, verts.bin, idx.bin) with "sprite": true, last, in drawing order (sorting
layer, order in layer); a second run replaces them. A flat quad of the sprite's whole rect (m_Size when sliced or tiled) in world
places, its image in tex/, m_Color as the tint; "alpha" or "add" in blend.json by its material. What is off in the scene is left out
by the same rules as a mesh (export_model.add_renderer). After export_map_blend.py, before export_map_motion.py (which moves
them). Proprietary data: local use only.
"""
import glob
import json
import os
import re
import sys

import numpy as np
import UnityPy

GAME = sys.argv[1]
KEYS = sys.argv[2:]
L = "local_extracted"
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.argv = [sys.argv[0], GAME, os.path.join(L, "models", "_sprites_unused"), "scene", "map_"]
import export_model as em  # noqa: E402  (reads sys.argv at import)
sys.argv = [sys.argv[0], GAME, os.path.join(L, "effects")]
import export_particles as ep  # noqa: E402


def pulses(env):
    """{GameObject path id: the CustomColorAnimator that colours its SpriteRenderer}: CustomColorAnimator.UpdateAnimation (VERIFIED-DECOMP 58.2 @0x18051bc80)
    sets the colour of the SpriteRenderer on its target (Start @0x18051bc70: GetComponent) to lerp(color1, color2, clamp01(curve)), the curve's time run by CustomAnimationComponent.Update
    (@0x18051ba50). Wisps over graves, festoon lights (One Two Tree's are switched off in the scene)."""
    out = {}
    for o in env.objects:
        if o.type.name != "MonoBehaviour" or o.assets_file.name.endswith(".sharedAssets"):
            continue
        try:
            t = o.read_typetree()
        except Exception:
            continue
        if "target" in t and "color2" in t and "curve" in t and t.get("m_Enabled", 1) and t.get("isPlaying", 1) and t["target"]["m_PathID"]:
            out[(o.assets_file.name, t["target"]["m_PathID"])] = {
                "colors": [[t[c][k] for k in "rgba"] for c in ("color1", "color2")],
                "curve": [[k[f] if abs(k[f]) < 1e30 else 0.0 for f in ("time", "value", "inSlope", "outSlope")] for k in t["curve"]["m_Curve"]],
                "duration": t["duration"], "speed": t["speedMultiplier"], "loop": bool(t["loop"])}
    return out


def add_sprite(found, out_dir, r_obj, r, go, tr_pid, hierarchy, events, inactive):
    """One SpriteRenderer (export_model.SPRITE)."""
    af = r_obj.assets_file
    if "/Data/" in hierarchy + "/":
        return
    s_obj = em.resolve(af, r["m_Sprite"])
    if s_obj is None:
        return
    sp, st = s_obj.read(), s_obj.read_typetree()
    name = re.sub(r'[<>:"/\\|?*]', "_", f"sprite_{st['m_Name']}.png")
    file = os.path.join(out_dir, "tex", name)
    if file not in found["files"]:
        try:
            img = ep.full_rect_image(sp, st)
        except ValueError:
            img = ep.atlas_sprite_image(sp, st)
        os.makedirs(os.path.dirname(file), exist_ok=True)
        img.save(file)
        found["files"].add(file)
    ppu = st["m_PixelsToUnits"] or 100.0
    w, h = (st["m_Rect"]["width"] / ppu, st["m_Rect"]["height"] / ppu) if r.get("m_DrawMode", 0) == 0 else (r["m_Size"]["x"], r["m_Size"]["y"])
    x0, y0 = -st["m_Pivot"]["x"] * w, -st["m_Pivot"]["y"] * h
    # (Flipped about the pivot.)
    fx, fy = -1.0 if r.get("m_FlipX") else 1.0, -1.0 if r.get("m_FlipY") else 1.0
    quad = np.array([[(x0 + u * w) * fx, (y0 + v * h) * fy, 0.0, 1.0] for u, v in ((0, 0), (1, 0), (1, 1), (0, 1))])
    world = (quad @ em.world_matrix(af, tr_pid).T)[:, :3]
    c = [r["m_Color"][k] for k in "rgba"]
    pulse = found["pulses"].get((af.name, r["m_GameObject"]["m_PathID"]))
    mat = em.resolve(af, r["m_Materials"][0]) if r["m_Materials"] else None
    mt = mat.read_typetree() if mat is not None and mat.type.name == "Material" else {"m_Name": "Sprites-Default", "m_SavedProperties": {}}
    sp_ = mt["m_SavedProperties"]
    cols, floats = dict(sp_.get("m_Colors", [])), dict(sp_.get("m_Floats", []))
    if base := cols.get("_Color") or cols.get("_BaseColor"):
        c = [a * base[k] for a, k in zip(c, "rgba")]
        if pulse:
            pulse = dict(pulse, colors=[[a * base[k] for a, k in zip(x, "rgba")] for x in pulse["colors"]])
    shader = (em.shader_name(mat, mt) if mat is not None and "m_Shader" in mt else None) or "Sprites/Default"
    found["blend"][mt["m_Name"]] = "add" if floats.get("_DstBlend") == 1.0 or "Additive" in shader else "alpha"
    found["parts"].append(((r.get("m_SortingLayer", 0), r.get("m_SortingOrder", 0)), world, {
        "name": go["m_Name"], "path": hierarchy, "material": mt["m_Name"], "texture": f"tex/{name}", "tint": [c], "shader": shader, "cull": 0,
        "skinned": False, "sprite": True, "id": tr_pid, **({"inactive": True} if inactive else {}), **({"events": events} if events else {}), **({"pulse": pulse} if pulse else {})}))


def export(key, env, out_dir):
    file = lambda n: os.path.join(out_dir, n)
    meta = json.load(open(file("meta.json"), encoding="utf-8"))
    old = [p for p in meta["parts"] if p.get("sprite")]
    parts = meta["parts"][:len(meta["parts"]) - len(old)]
    assert not any(p.get("sprite") for p in parts)
    verts = np.fromfile(file("verts.bin"), dtype="<f4").reshape(-1, 5)[:old[0]["voff"] if old else None]
    idx = np.fromfile(file("idx.bin"), dtype="<u4")[:old[0]["ioff"] if old else None]
    found = {"parts": [], "blend": {}, "files": set(), "pulses": pulses(env)}
    em.SOLD_ROOTS.clear()
    em.SOLD_ROOTS.update(em.sold_roots(env) | em.created_roots(env) | em.switched_roots(env))
    # (And what an Animator switches on, as the meshes: Bazaar's grave wisps, hidden until their clip.)
    em.ANIMATED_ROOTS.clear()
    em.ANIMATED_ROOTS.update(em.animated_roots(env, em.resolve) - em.SOLD_ROOTS)
    em.EVENTS.clear()
    em.EVENTS.update(em.event_rules(env))
    em.SPRITE = lambda *a: add_sprite(found, out_dir, *a)
    for o in env.objects:
        if o.type.name == "SpriteRenderer" and not o.assets_file.name.endswith(".sharedAssets"):
            try:
                em.add_renderer(o)
            except Exception as e:
                print("  skip sprite", key, o.path_id, type(e).__name__, e, flush=True)
    if not found["parts"] and not old:
        return 0
    v, i = [verts], [idx]
    nv, ni = len(verts), len(idx)
    for _, world, p in sorted(found["parts"], key=lambda x: x[0]):
        parts.append(dict(p, vcount=4, icount=6, voff=nv, ioff=ni))
        v.append(np.c_[world, [[0, 0], [1, 0], [1, 1], [0, 1]]].astype("<f4"))
        i.append(np.array([0, 1, 2, 0, 2, 3], dtype="<u4"))
        nv, ni = nv + 4, ni + 6
    np.concatenate(v).tofile(file("verts.bin"))
    np.concatenate(i).tofile(file("idx.bin"))
    blend = json.load(open(file("blend.json"), encoding="utf-8")) if os.path.exists(file("blend.json")) else {}
    json.dump({**found["blend"], **blend}, open(file("blend.json"), "w", encoding="utf-8"), indent=1, sort_keys=True)
    json.dump(em.finite(dict(meta, parts=parts)), open(file("meta.json.pending"), "w", encoding="utf-8"), indent=1)
    os.replace(file("meta.json.pending"), file("meta.json"))
    return len(found["parts"])


def main():
    for key in KEYS or sorted(d[4:] for d in os.listdir(os.path.join(L, "models")) if d.startswith("map_")):
        out_dir = os.path.join(L, "models", f"map_{key}")
        bundles = glob.glob(os.path.join(em.AA, f"map_{key}_scenes_all_*.bundle"))
        if not bundles or not os.path.exists(os.path.join(out_dir, "meta.json")):
            continue
        em._envs.clear()
        env = UnityPy.load(bundles[0])
        em._envs[os.path.basename(bundles[0])] = env
        try:
            if n := export(key, env, out_dir):
                print(key, n, "sprites", flush=True)
        except Exception as e:
            print(key, "failed:", type(e).__name__, e, flush=True)
        em._envs.clear()
        del env


if __name__ == "__main__":
    main()
