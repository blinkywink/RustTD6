"""Raw settings of display prefabs, straight from the game's bundles: the game's side of effects_audit.py.

  tools/.venv/Scripts/python.exe tools/rec/effects_dump.py <game install> <out.pkl> <list.json>

list.json: {name: prefab path}. Writes {name: {"prefab", "nodes": [{name, active, path, parent, pos, rot, scale, tag, layer, comps: [[type, class,
typetree]]}], ...}} and the materials, meshes and shaders they name, each once, by (file, path id). Needs local_extracted's index files
(all_container_paths.json, cab_index.json); reads only. Set RRBTD6_BUNDLE_CACHE to a folder of your own (about 7 GB).
"""
import json
import os
import pickle
import sys

game, out_file, list_file = sys.argv[1:4]
TOOLS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
sys.path[:0] = [TOOLS, os.path.join(TOOLS, "assets")]
if os.environ.get("RRBTD6_BUNDLE_CACHE"):
    import unitypy_lowmem  # noqa: F401
sys.argv = ["export_particles.py", game, os.path.join(os.path.dirname(os.path.abspath(out_file)), "unused")]
import export_particles as E  # noqa: E402

MATERIALS, MESHES, SHADERS, CLIPS = {}, {}, {}, {}
SKIP = {"Transform", "RectTransform"}


def key(o):
    return (o.assets_file.name, o.path_id)


def texture(af, v):
    o = E._pptr(af, v["m_Texture"])
    if o is None:
        return {"missing": bool(v["m_Texture"].get("m_PathID"))}
    t = o.read_typetree()
    s = t.get("m_TextureSettings", {})
    return {"name": t["m_Name"], "type": o.type.name, "wrap": [s.get("m_WrapU", 0), s.get("m_WrapV", 0)], "filter": s.get("m_FilterMode", 1),
            "mips": t.get("m_MipCount", 1), "srgb": t.get("m_ColorSpace", 1), "size": [t.get("m_Width"), t.get("m_Height")],
            "st": [v["m_Scale"]["x"], v["m_Scale"]["y"], v["m_Offset"]["x"], v["m_Offset"]["y"]]}


def shader(o):
    k = key(o)
    if k not in SHADERS:
        pf = o.read().m_ParsedForm
        passes = []
        for ss in pf.m_SubShaders:
            for ps in ss.m_Passes:
                st = ps.m_State
                rb = st.rtBlend0
                f = lambda x: (getattr(x, "name", None), getattr(x, "val", None))
                passes.append({"name": st.m_Name, "blend": [f(rb.srcBlend), f(rb.destBlend), f(rb.srcBlendAlpha), f(rb.destBlendAlpha), f(rb.blendOp), f(rb.colMask)], "zwrite": f(st.zWrite), "ztest": f(st.zTest),
                               "cull": f(st.culling), "offset": f(st.offsetUnits), "stencil": [f(st.stencilRef), f(st.stencilOp.comp), f(st.stencilOp.pass_) if hasattr(st.stencilOp, "pass_") else None],
                               "tags": dict(st.m_Tags.tags) if hasattr(st, "m_Tags") else {}})
        SHADERS[k] = {"name": pf.m_Name, "passes": passes, "props": {p.m_Name: p.m_DefValue_0_ for p in pf.m_PropInfo.m_Props}}
    return SHADERS[k]["name"], k


def material(af, pp):
    o = E._pptr(af, pp)
    if o is None:
        return None
    k = key(o)
    if k not in MATERIALS:
        m = o.read_typetree()
        p = m["m_SavedProperties"]
        so = E._pptr(o.assets_file, m["m_Shader"])
        MATERIALS[k] = {"name": m["m_Name"], "shader": shader(so) if so else (None, None), "queue": m.get("m_CustomRenderQueue", -1),
                        "keywords": m.get("m_ValidKeywords") or [], "floats": dict(p.get("m_Floats", [])), "ints": dict(p.get("m_Ints", [])),
                        "colors": {n: [c[q] for q in "rgba"] for n, c in p.get("m_Colors", [])},
                        "tex": {n: texture(o.assets_file, v) for n, v in p.get("m_TexEnvs", []) if v["m_Texture"].get("m_PathID")}}
    return k


def mesh(af, pp):
    if not pp or not pp.get("m_PathID"):
        return None
    o = E._pptr(af, pp)
    if o is None:
        return ("builtin", pp["m_PathID"])
    k = key(o)
    if k not in MESHES:
        t = o.read_typetree()
        ch = t["m_VertexData"]["m_Channels"]
        MESHES[k] = {"name": t["m_Name"], "sub": [[s["topology"], s["indexCount"]] for s in t["m_SubMeshes"]], "verts": t["m_VertexData"]["m_VertexCount"],
                     "channels": [c["dimension"] & 15 for c in ch], "shapes": len(t.get("m_Shapes", {}).get("channels", []))}
    return k


def clip(af, pp):
    """An Animator's controller: layers, states, clips and what each clip moves (type id, attribute, path)."""
    o = E._pptr(af, pp)
    if o is None:
        return None
    k = key(o)
    if k not in CLIPS:
        CLIPS[k] = None
        t, base, swaps = o.read_typetree(), None, {}
        if o.type.name == "AnimatorOverrideController":
            base = E._pptr(o.assets_file, t["m_Controller"])
            for c in t["m_Clips"]:
                a, b = E._pptr(o.assets_file, c["m_OriginalClip"]), E._pptr(o.assets_file, c["m_OverrideClip"])
                if a is not None and b is not None:
                    swaps[key(a)] = b
            o, t = base, base.read_typetree() if base else None
        if t is None:
            return k
        names = []
        for c in t["m_AnimationClips"]:
            co = E._pptr(o.assets_file, c)
            if co is not None:
                co = swaps.get(key(co), co)
                ct = co.read_typetree()
                names.append({"name": ct["m_Name"], "bind": [[b["typeID"], b["attribute"], b["path"], b.get("customType", 0)] for b in ct["m_ClipBindingConstant"]["genericBindings"]],
                              "events": [[e["time"], e["functionName"], e["data"], e["intParameter"], e["floatParameter"]] for e in ct.get("m_Events", [])],
                              "loop": ct["m_MuscleClip"]["m_LoopTime"], "stop": ct["m_MuscleClip"]["m_StopTime"]})
            else:
                names.append(None)
        layers = []
        for sm in t["m_Controller"]["m_StateMachineArray"]:
            d = sm["data"]
            layers.append({"default": d.get("m_DefaultState"), "states": [{"tree": [(n["data"]["m_BlendType"], n["data"]["m_ClipID"]) for tr in s["data"]["m_BlendTreeConstantArray"] for n in tr["data"]["m_NodeArray"]],
                          "speed": s["data"]["m_Speed"], "speed_param": s["data"].get("m_SpeedParamID", 0), "offset": s["data"].get("m_CycleOffset", 0.0),
                          "out": [[x["data"]["m_DestinationState"], x["data"]["m_HasExitTime"], [[c["data"]["m_ConditionMode"], c["data"]["m_EventThreshold"]] for c in x["data"]["m_ConditionConstantArray"]]] for x in s["data"]["m_TransitionConstantArray"]]}
                          for s in d["m_StateConstantArray"]], "any": len(d.get("m_AnyStateTransitionConstantArray", []))})
        CLIPS[k] = {"clips": names, "layers": layers}
    return k


def node(go, parent, nodes):
    i = len(nodes)
    comps = [(c.read() if hasattr(c, "read") else c.component.read()) for c in go.m_Components]
    tr = next(c for c in comps if c.object_reader.type.name in SKIP)
    t = tr.object_reader.read_typetree()
    gt = go.object_reader.read_typetree()
    n = {"name": go.m_Name, "active": bool(go.m_IsActive), "tag": gt.get("m_Tag", 0), "layer": gt.get("m_Layer", 0), "parent": parent,
         "path": (nodes[parent]["path"] + "/" if parent is not None else "") + go.m_Name,
         "pos": E.vec(t["m_LocalPosition"]), "rot": E.quat(t["m_LocalRotation"]), "scale": E.vec(t["m_LocalScale"]), "comps": []}
    nodes.append(n)
    for c in comps:
        o = c.object_reader
        ty = o.type.name
        if ty in SKIP:
            continue
        cls, d = "", o.read_typetree()
        if ty == "MonoBehaviour":
            try:
                cls = c.m_Script.read().m_ClassName
            except Exception:
                cls = "?"
        af = o.assets_file
        extra = {}
        if "m_Materials" in d:
            extra["materials"] = [material(af, m) for m in d["m_Materials"]]
        if ty == "MeshFilter" or ty == "SkinnedMeshRenderer":
            extra["mesh"] = mesh(af, d.get("m_Mesh"))
        if ty == "ParticleSystemRenderer":
            extra["mesh"] = [mesh(af, d.get(k)) for k in ("m_Mesh", "m_Mesh1", "m_Mesh2", "m_Mesh3") if d.get(k, {}).get("m_PathID")]
        if ty == "Animator":
            extra["clip"] = clip(af, d["m_Controller"])
        if ty == "SpriteRenderer":
            so = E._pptr(af, d["m_Sprite"])
            extra["sprite"] = so.peek_name() if so is not None else None
        n["comps"].append([ty, cls, d, extra])
    for ch in tr.m_Children:
        node(ch.read().m_GameObject.read(), i, nodes)
    return nodes


want = json.load(open(list_file, encoding="utf-8"))
res = {}
env_of = None
for name, prefab in sorted(want.items(), key=lambda x: (E.INDEX.get(x[1], ""), x[1])):
    b = E.INDEX.get(prefab)
    if b is None:
        print("no bundle", name, prefab)
        continue
    if env_of is None or env_of[0] != b:
        env_of = None
        env_of = (b, E.load_bundle(E.bpath(b), keep=True))
        print("loaded", b[:40], flush=True)
    try:
        o = E.find_prefab(env_of[1], prefab)
        res[name] = {"prefab": prefab, "nodes": node(o.read(), None, [])}
    except Exception as e:
        print("FAIL", name, type(e).__name__, e, flush=True)
    if len(res) % 100 == 0:
        print(len(res), flush=True)
pickle.dump({"displays": res, "materials": MATERIALS, "meshes": MESHES, "shaders": SHADERS, "clips": CLIPS}, open(out_file, "wb"))
print("done", len(res), "of", len(want), flush=True)
