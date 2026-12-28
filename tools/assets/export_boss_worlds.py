"""The boss screen's 3D scene per boss: BossEventScreen.LoadBossBackground (@0x180d1ea50, 58.2)
instantiates BossData's world prefab (Assets/BossBloons/<Boss>/<Boss>WorldScene/<Boss>World.prefab)
under BossWorld, seen by the prefab's own camera.

    tools/.venv/Scripts/python.exe tools/assets/export_boss_worlds.py <game install> <local_extracted> [Boss ...]

Writes <local_extracted>/models/boss_worlds/<Boss>/: the scene as a model (export_model.py's format,
objects an Animator can switch on included), motion.json (export_map_motion.py's: the root Animator's
Normal / Elite states driven by "Difficulty", the plants' and flags' own clips) and world.json:
    camera {pos, rot, ratios {ratio16_9, ratio4_3} (RatioFovSetter), near, far, background}, scripts
    [{kind spin / turn / move / scroll, path, ...}] (CustomRotationSimple, CustomRotationAnimator,
    CustomMoveAnimator, ScrollTexture), never [path] (inactive objects nothing switches on).
Its particle systems and sprites: effects/world_<Boss>World.json, export_particles.py world:<prefab>.
Proprietary data: local use only.
"""
import json
import os
import subprocess
import sys
import zlib

GAME, OUT, *ONLY = sys.argv[1:]
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
WORLDS = os.path.join(OUT, "models", "boss_worlds")
os.makedirs(WORLDS, exist_ok=True)
INDEX = json.load(open(os.path.join(OUT, "all_container_paths.json"), encoding="utf-8"))
PREFABS = {os.path.basename(k)[:-len("World.prefab")]: k for k in INDEX
           if k.startswith("Assets/BossBloons/") and k.endswith("World.prefab") and "WorldScene/" in k}
BOSSES = ONLY or sorted(PREFABS)
sys.argv = [sys.argv[0], GAME]
import export_map_motion as motion  # noqa: E402  (imports export_model, both read sys.argv)
em = motion.em
# (export_model.py takes the shader folder from the OUT it was imported with, which is the project's own.)
em.SHADER_DIR = os.path.join(os.path.abspath(OUT), "shaders")
os.environ.setdefault("RRBTD6_SHADERS", em.SHADER_DIR)

# (A shader's file holds one variant for every model: what the maps and bosses already translated stays. The scenes' own, below, are
# made again each time: nothing else makes them, and an older translator's file would stay for good.)
em.shader_done.update((n, True) for n in em.TRANSLATED if os.path.exists(os.path.join(em.SHADER_DIR, em.shader_file(n))))
# The scenes' own shaders, beside the ones every model export translates.
em.TRANSLATED |= {
    "NinjaKiwi/BTD6/VertexMoveWPOXZ", "NinjaKiwi/BTD6/BottomGlow", "Shader Graphs/CloudMove", "Shader Graphs/SimpleFresnel",
    "Shader Graphs/Dissolve", "NinjaKiwi/BTD6/SkyGradient", "TwoTextureLerp", "Shader Graphs/PhayzeSky",
    # The fog over the ground (FogMesh).
    "NinjaKiwi/BTD6/Cloud02",
}


def subtree(af, root_tr, shown=None):
    """The prefab's objects: every transform under the root, its GameObject and components. With
    `shown` (GameObjects some clip switches on) without what is inactive and stays so (the boss
    models' status effect overlays), those roots' transforms in the second list."""
    out, never, stack = [], [], [root_tr]
    while stack:
        o = af.objects[stack.pop()]
        t = o.read_typetree()
        g = af.objects[t["m_GameObject"]["m_PathID"]]
        if shown is not None and g.path_id not in shown and not g.read_typetree()["m_IsActive"]:
            never.append(o.path_id)
            continue
        out += [o, g]
        for c in g.read_typetree()["m_Component"]:
            x = af.objects.get(c["component"]["m_PathID"])
            if x is not None and x.type.name not in ("Transform", "RectTransform"):
                out.append(x)
        stack.extend(c["m_PathID"] for c in t["m_Children"])
    return out, never


def paths_of(af, root_tr):
    """{transform: path from the prefab's root} and {transform: path hash below each Animator}."""
    out, stack = {}, [(root_tr, "")]
    while stack:
        tid, above = stack.pop()
        t = af.objects[tid].read_typetree()
        name = af.objects[t["m_GameObject"]["m_PathID"]].read_typetree()["m_Name"]
        out[tid] = f"{above}/{name}" if above else name
        stack.extend((c["m_PathID"], out[tid]) for c in t["m_Children"])
    return out


def switched_on(af, objs, paths):
    """The GameObjects some Animator's clips show (their m_IsActive bound)."""
    by_path, go_of, shown = {}, {}, set()
    for tid, p in paths.items():
        go_of[tid] = af.objects[tid].read_typetree()["m_GameObject"]["m_PathID"]
        by_path.setdefault(p, []).append(go_of[tid])
    tr_of = {g: t for t, g in go_of.items()}
    for o in objs:
        if o.type.name != "Animator":
            continue
        a = o.read_typetree()
        ctl = em.resolve(af, a["m_Controller"])
        if ctl is None:
            continue
        base = paths[tr_of[a["m_GameObject"]["m_PathID"]]]
        below = {zlib.crc32(p[len(base):].lstrip("/").encode()): gs for p, gs in by_path.items() if p == base or p.startswith(base + "/")}
        ct = ctl.read_typetree()
        clips = [em.resolve(ctl.assets_file, c) for c in ct.get("m_AnimationClips", [])]
        clips += [em.resolve(ctl.assets_file, c["m_OverrideClip"]) for c in ct.get("m_Clips", [])]
        for c in clips:
            if c is None:
                continue
            for (h, key), ch in motion.channels_of(c.read_typetree())[1].items():
                if key == 5 and h in below and any(k[4] > 0.5 for cv in ch["curves"] for k in cv):
                    shown.update(below[h])
    return shown


def script(af, t):
    s = em.resolve(af, t["m_Script"])
    return s.read_typetree()["m_ClassName"] if s is not None else ""


def share(af, out, objs, paths, tr_of, shared):
    """A SharedMaterialFloatAccessor's propertyValue curves (its Animator's clips) as material curves
    of the renderers it sets the property on (motion.json)."""
    from mecanim_clip import Clip
    file = os.path.join(out, "motion.json")
    rigs = json.load(open(file))
    go_of = {o.path_id: o.read_typetree()["m_GameObject"]["m_PathID"] for o in objs if o.type.name in ("MeshRenderer", "SkinnedMeshRenderer")}
    for t, at in shared:
        # (The renderers' sharedMaterial: everything drawn with those materials changes.)
        mats = {m["m_PathID"] for r in t["references"] if r["m_PathID"] in go_of for m in af.objects[r["m_PathID"]].read_typetree()["m_Materials"]}
        targets = [paths[tr_of[g]] for r, g in go_of.items() if any(m["m_PathID"] in mats for m in af.objects[r].read_typetree()["m_Materials"])]
        animator = next((o.read_typetree() for o in objs if o.type.name == "Animator" and paths[tr_of[o.read_typetree()["m_GameObject"]["m_PathID"]]] == at), None)
        rig = next((r for r in rigs if r["rig"]["nodes"][0]["path"] == at), None)
        if animator is None or rig is None:
            continue
        ctl = em.resolve(af, animator["m_Controller"])
        clips = []
        for c in ctl.read_typetree()["m_AnimationClips"]:
            tree = em.resolve(ctl.assets_file, c).read_typetree()
            clip = Clip(tree)
            curves = [list(map(list, k)) for k in clip.keys[:clip.n_streamed]] + [None] * clip.n_dense + [[[0.0, 0.0, 0.0, 0.0, float(v)]] for v in clip.const]
            value = next((curves[ci] for path, attr, tid, pptr, ci, n in clip.generic_layout
                          if path == 0 and tid == 114 and attr == zlib.crc32(b"propertyValue")), None)
            clips.append((clip.start, clip.stop, value))
        nodes = {n["path"]: i for i, n in enumerate(rig["rig"]["nodes"])}
        n = 0
        for c, (start, stop, value) in zip(rig["controller"]["clips"], clips):
            assert abs(c["stop"] - stop) < 1e-4, "clips in another order"
            for p in targets:
                if value is not None and p in nodes:
                    ch = {"attribute": 7, "prop": t["propertyName"], "comp": -1, "curves": [value]}
                    entry = next((e for e in c["nodes"] if e[0] == nodes[p]), None)
                    if entry is None:
                        c["nodes"].append([nodes[p], [ch]])
                    else:
                        entry[1].append(ch)
                    n += 1
        print(" ", t["propertyName"], "on", len(targets), "renderers,", n, "curves")
    json.dump(rigs, open(file, "w"), allow_nan=False, separators=(",", ":"))


def pose(af, tr):
    """A Transform's position and rotation in the scene (DiamondbackWorld's root is turned -90 degrees)."""
    def turn(q, v):
        x, y, z, w = q
        t = [2 * (y * v[2] - z * v[1]), 2 * (z * v[0] - x * v[2]), 2 * (x * v[1] - y * v[0])]
        return [v[0] + w * t[0] + y * t[2] - z * t[1], v[1] + w * t[1] + z * t[0] - x * t[2], v[2] + w * t[2] + x * t[1] - y * t[0]]

    def mul(a, b):
        ax, ay, az, aw = a
        bx, by, bz, bw = b
        return [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
                aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz]
    pos, rot = [0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0]
    while tr:
        m = af.objects[tr].read_typetree()
        q, scale, p = ([m[k][a] for a in axes] for k, axes in (("m_LocalRotation", "xyzw"), ("m_LocalScale", "xyz"), ("m_LocalPosition", "xyz")))
        pos = [a + b for a, b in zip(turn(q, [a * b for a, b in zip(pos, scale)]), p)]
        rot = mul(q, rot)
        tr = m["m_Father"]["m_PathID"]
    return pos, rot


def world(boss):
    prefab = PREFABS[boss]
    bundle = INDEX[prefab]
    env = em.env_for_bundle(bundle)
    out = os.path.join(WORLDS, boss)
    os.makedirs(out, exist_ok=True)
    for x in (em.verts, em.idxs, em.vcolors, em.vnormals, em.vhulls, em.parts):
        x.clear()
    em.OUT, em.MODE, em.BUNDLE = out, "prefab", bundle[:-len(".bundle")] if bundle.endswith(".bundle") else bundle
    em.SETTLE_ANIMATORS = False
    em.SHADED_HULLS = True
    em.tex_cache.clear()
    sys.argv = [sys.argv[0], GAME, out, "prefab", em.BUNDLE, prefab]
    containers, objects = em._prefab_index(env)
    root = objects.get(containers[prefab]) or next(o for o in env.objects if o.path_id == containers[prefab])
    af = root.assets_file
    root_tr = next(c["component"]["m_PathID"] for c in root.read_typetree()["m_Component"]
                   if af.objects[c["component"]["m_PathID"]].type.name == "Transform")
    paths = paths_of(af, root_tr)
    shown = switched_on(af, subtree(af, root_tr)[0], paths)
    em.INCLUDE_INACTIVE = shown | {0}
    em.main(env)
    objs, never = subtree(af, root_tr, shown)
    mats = {}
    for o in objs:
        if o.type.name in ("MeshRenderer", "SkinnedMeshRenderer"):
            for m in o.read_typetree()["m_Materials"]:
                x = em.resolve(af, m)
                if x is not None:
                    mats[(x.assets_file.name, x.path_id)] = x
    motion.export(boss, env, out, (objs, list(mats.values())))

    # The camera and the scripts that move a part.
    tr_of = {af.objects[t].read_typetree()["m_GameObject"]["m_PathID"]: t for t in paths}
    cam, other, shared = None, [], []

    def curve_of(t):
        k = [[k["time"], k["value"], k["inSlope"], k["outSlope"]] for k in t["curve"]["m_Curve"]]
        return {"curve": [[a if abs(a) < 1e30 else 0.0 for a in row] for row in k], "duration": t["duration"],
                "speed": t.get("speedMultiplier", 1.0), "loop": bool(t["loop"])}

    def path_of_go(pp, own):
        return paths.get(tr_of.get(pp["m_PathID"]), own)
    for o in objs:
        if o.type.name == "Camera":
            t = o.read_typetree()
            pos, rot = pose(af, tr_of[t["m_GameObject"]["m_PathID"]])
            cam = dict(cam or {}, near=t["near clip plane"], far=t["far clip plane"], pos=pos, rot=rot,
                       background=[t["m_BackGroundColor"][a] for a in "rgba"])
        elif o.type.name == "MonoBehaviour":
            try:
                t = o.read_typetree()
                cls = script(af, t)
            except Exception:
                continue
            at = paths[tr_of[t["m_GameObject"]["m_PathID"]]]
            fields = {k: v for k, v in t.items() if not k.startswith("m_")}
            if cls == "RatioFovSetter":
                cam = dict(cam or {}, ratios=fields)
            if not t.get("m_Enabled", 1):
                continue
            # (export_particles.py's anim_node, move_node and spin_node name the game's code.)
            if cls == "CustomRotationSimple" and t["isEnabled"]:
                other.append({"kind": "spin", "path": at, "speed": t["speed"], "axis": [t["rotationAxis"][k] for k in "xyz"]})
            elif cls == "CustomRotationAnimator" and t["isPlaying"]:
                other.append(dict(curve_of(t), kind="turn", path=path_of_go(t["target"], at), rotations=t["rotationsPerDuration"], angle=t.get("angleOffset", 0.0),
                                  axis=[[1, 0, 0], [0, 1, 0], [0, 0, 1]][t.get("axis", 0)]))
            elif cls == "CustomMoveAnimator" and t["isPlaying"]:
                other.append(dict(curve_of(t), kind="move", path=path_of_go(t["target"], at), start=[t["startOffset"][k] for k in "xyz"],
                                  end=[t["endOffset"][k] for k in "xyz"]))
            elif cls == "ScrollTexture" and t["horizontal"]:
                other.append({"kind": "scroll", "path": at, "speed": t["rate"], "range": [t["min"], t["max"]]})
            elif cls == "SharedMaterialFloatAccessor":
                shared.append((t, at))
            elif cls.startswith("Custom"):
                print("  not exported:", cls, at)
    if shared:
        share(af, out, objs, paths, tr_of, shared)
    json.dump(em.finite({"camera": cam, "never": [paths[t] for t in never], "scripts": other}), open(os.path.join(out, "world.json"), "w"), indent=1, default=str)


for b in BOSSES:
    try:
        world(b)
        print(b, "done", flush=True)
    except Exception:
        import traceback
        print(b, "failed:", flush=True)
        traceback.print_exc()
r = subprocess.run([sys.executable, os.path.join(HERE, "export_particles.py"), GAME, os.path.join(OUT, "effects"), *[f"world:{PREFABS[b]}" for b in BOSSES]])
sys.exit(r.returncode)
