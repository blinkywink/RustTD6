"""Export an animated prefab: mesh + every Animator clip baked to vertex frames.

Decodes Mecanim generic clips (streamed Hermite curves, dense samples,
constants) bound by CRC32 of the transform path relative to the Animator,
poses the whole hierarchy per frame (bones, plus meshes parented to bones),
skins (linear blend), and writes per-frame positions and normals.

Usage:
  tools/.venv/Scripts/python.exe tools/assets/export_animated.py <game install> <out_dir> <bundle-glob> <prefab container path> [fps]

Output (<out_dir>/): meta.json {parts, anims: [{name, frames, fps, loop, events, offset}], quant},
verts.bin (rest pose: f32 x y z u v), idx.bin (u32), tex/*.png, skin.bin (skin_anims.py: each
vertex's slot weights and every frame's slot matrices; the runtime rebuilds the vertex frames).
RRBTD6_VERTEX_ANIMS=1 writes the older anim.bin instead (per anim, per frame, per vertex: f32 px
py pz nx ny nz). Unity prefab space.
"""
import glob
import json
import math
import os
import sys
import zlib
from pathlib import Path

import numpy as np
import UnityPy
from UnityPy.helpers.MeshHelper import MeshHandler

GAME, OUT, BUNDLE, PREFAB = sys.argv[1:5]
FPS = float(sys.argv[5]) if len(sys.argv) > 5 else 60.0
BAKED_OUTLINE = 0.97
AA = os.path.join(GAME, "BloonsTD6_Data", "StreamingAssets", "aa", "StandaloneWindows64", "Full")

sys.path.insert(0, os.path.dirname(__file__))
sys.argv = [sys.argv[0], GAME, OUT, "prefab", BUNDLE]  # reuse helpers from export_model
import export_model as em  # noqa: E402
from export_cache import NO_CHAIN, PrefabIndex, ClipCopies

_prefabs = PrefabIndex()
_clips = ClipCopies()

# Effect materials drawn with the game's own shader translated to GLSL (fx.rs), as maps do:
# export_model.TRANSLATED plus the tower ones (Desperado x5x / xx5's phantom fire: Molotov; Apex Plasma Master's APMLightning: a 2x2 atlas
# flipbook). Their GLSL goes to local_extracted/shaders.
# (Cloud02: the fog Bloonarius comes out of.)
# (CircusGunFire: the fire ring of Circus Gwendolin's gun, its scrolling noise drawn as a picture without; Flame: the fire on Joan of Arc's head.)
ANIM_TRANSLATED = em.TRANSLATED | {"Lightning", "Shader Graphs/Molotov", "NinjaKiwi/BTD6/Cloud02", "Unlit/Transparent", "NinjaKiwi/BTD6/CircusGunFire",
                                   "NinjaKiwi/BTD6/Flame"}
_le = os.path.abspath(OUT)
while os.path.basename(_le) != "local_extracted" and os.path.dirname(_le) != _le:
    _le = os.path.dirname(_le)
if os.path.basename(_le) == "local_extracted":
    em.SHADER_DIR = os.path.join(_le, "shaders")


# Shots with an EatBloonModel, whose Animator opens and closes them.
EATERS = ("BloonTrapTrap", "XXLBloonTrap", "BloonTrapTrapCoffin", "XXLBloonTrapTrapCoffin")


def translated(mat_obj, mt):
    """{shader, shader_file, props, queue} for a material whose shader is translated, else {}."""
    sh = em.shader_name(mat_obj, mt)
    # (URP's plain Unlit only where it's see-through: the Goliath Doomship's spotlights, TorchLight. A solid one looks the same without.)
    clear = sh == "Universal Render Pipeline/Unlit" and dict(mt["m_SavedProperties"].get("m_Floats", [])).get("_Surface") == 1
    if not (sh in ANIM_TRANSLATED or clear) or not em.export_shader(mat_obj, mt, sh):
        if os.environ.get("RRBTD6_SHADER_LOG"):
            print("untranslated shader:", sh, "material", mt.get("m_Name"), flush=True)
        return {}
    sp = mt["m_SavedProperties"]
    texs = {}
    for k, e in sp.get("m_TexEnvs", []):
        if e["m_Texture"]["m_PathID"]:
            x = em.export_tex_prop(mat_obj, e)
            if x:
                texs[k] = x
    return {"shader": sh, "shader_file": em.shader_file(sh), "queue": mt.get("m_CustomRenderQueue", -1),
            "props": {"floats": dict(sp.get("m_Floats", [])),
                      "colors": {k: [c["r"], c["g"], c["b"], c["a"]] for k, c in sp.get("m_Colors", [])},
                      "textures": texs}}


def desaturated(mat_obj, mt):
    """NinjaKiwi/BTD6/3DMoabDesaturate (the Old Timey blimps) reads nothing but the texture coordinates, so its picture is made here:
    (_MainTex as grey) * _ColorTint * _Brightness + _Color01 + _NoiseTex (the scratches) * _ColorTint (its DXBC). Returns tex/<material>_grey.png."""
    from PIL import Image
    envs, cols = dict(mt["m_SavedProperties"]["m_TexEnvs"]), dict(mt["m_SavedProperties"]["m_Colors"])
    main, noise = (em.resolve(mat_obj.assets_file, envs[k]["m_Texture"]) for k in ("_MainTex", "_NoiseTex"))
    img = main.read().image.convert("RGBA")
    a = np.asarray(img, dtype=np.float32) / 255.0
    n = np.asarray(noise.read().image.convert("RGB").resize(img.size, Image.BILINEAR), dtype=np.float32) / 255.0 if noise else np.ones_like(a[..., :3])
    tint, base = (np.array([cols[k][c] for c in "rgb"], dtype=np.float32) for k in ("_ColorTint", "_Color01"))
    grey = (a[..., :3] @ np.array([0.3, 0.59, 0.11], dtype=np.float32))[..., None]
    rgb = grey * tint * dict(mt["m_SavedProperties"]["m_Floats"])["_Brightness"] + base + n * tint
    out = np.dstack([np.clip(rgb, 0, 1), a[..., 3:]])
    os.makedirs(os.path.join(OUT, "tex"), exist_ok=True)
    name = f"tex/{mt['m_Name']}_grey.png"
    Image.fromarray((out * 255 + 0.5).astype(np.uint8), "RGBA").save(os.path.join(OUT, name))
    return name


def unorm_colors(mesh, col):
    """Vertex colours in 0..1, as the shader reads them. MeshHandler leaves an 8 / 16-bit UNorm
    colour channel (VertexFormat 2 / 4: the Trophy Store pets' meshes) as raw integers."""
    vd = getattr(mesh, "m_VertexData", None)
    ch = getattr(vd, "m_Channels", None) or []
    if len(ch) > 3 and ch[3].dimension and getattr(vd, "m_VertexCount", 0):
        return col / {2: 255.0, 4: 65535.0}.get(ch[3].format, 1.0)
    return col


def quat_mat(q):
    x, y, z, w = q
    n = x * x + y * y + z * z + w * w
    if n > 0:
        s = 2.0 / n
    else:
        s = 0.0
    return np.array([[1 - s * (y * y + z * z), s * (x * y - z * w), s * (x * z + y * w)],
                     [s * (x * y + z * w), 1 - s * (x * x + z * z), s * (y * z - x * w)],
                     [s * (x * z - y * w), s * (y * z + x * w), 1 - s * (x * x + y * y)]])


def euler_quat(e):
    # Unity euler (degrees), applied Z, X, Y.
    x, y, z = [np.radians(v) / 2 for v in e]
    cx, sx, cy, sy, cz, sz = np.cos(x), np.sin(x), np.cos(y), np.sin(y), np.cos(z), np.sin(z)
    return (sx * cy * cz + cx * sy * sz, cx * sy * cz - sx * cy * sz, cx * cy * sz - sx * sy * cz, cx * cy * cz + sx * sy * sz)


def trs_mat(p, q, s):
    """R @ diag(s) (each column scaled) and p: quat_mat's sums in one array (a big model asks for 100,000 of these)."""
    x, y, z, w = q
    a, b, c = s
    n = x * x + y * y + z * z + w * w
    k = 2.0 / n if n > 0 else 0.0
    return np.array([[(1 - k * (y * y + z * z)) * a, k * (x * y - z * w) * b, k * (x * z + y * w) * c, p[0]],
                     [k * (x * y + z * w) * a, (1 - k * (x * x + z * z)) * b, k * (y * z - x * w) * c, p[1]],
                     [k * (x * z - y * w) * a, k * (y * z + x * w) * b, (1 - k * (x * x + y * y)) * c, p[2]],
                     [0.0, 0.0, 0.0, 1.0]], dtype=np.float64)


from mecanim_clip import Clip  # noqa: E402


def single_bone_indices(mesh_obj, n):
    """BlendIndices (channel 13) of a mesh with one bone per vertex and no BlendWeight
    channel, from the raw VertexData (streams packed in channel order, each 16-byte aligned)."""
    vd = mesh_obj.read_typetree()["m_VertexData"]
    ch = vd["m_Channels"]
    if len(ch) <= 13 or ch[13]["dimension"] != 1 or (len(ch) > 12 and ch[12]["dimension"]):
        return None
    sizes = {0: 4, 1: 2, 2: 1, 3: 1, 4: 2, 5: 2, 6: 1, 7: 1, 8: 2, 9: 2, 10: 4, 11: 4}
    stride = {}
    for c in ch:
        if c["dimension"]:
            stride[c["stream"]] = max(stride.get(c["stream"], 0), c["offset"] + sizes[c["format"]] * c["dimension"])
    start, off = {}, 0
    for s in sorted(stride):
        start[s] = off
        off = (off + stride[s] * n + 15) // 16 * 16
    c = ch[13]
    dt = {6: np.uint8, 7: np.int8, 8: np.uint16, 9: np.int16, 10: np.uint32, 11: np.int32}.get(c["format"])
    if dt is None:
        return None
    raw = np.frombuffer(bytes(vd["m_DataSize"]), dtype=np.uint8)
    s = c["stream"]
    rows = raw[start[s]:start[s] + stride[s] * n].reshape(n, stride[s])
    size = sizes[c["format"]]
    return rows[:, c["offset"]:c["offset"] + size].copy().view(dt).reshape(n).astype(np.int64)


def placed_chain(af, go):
    """What a projectile display with a MonkeyAnimationController plays on its own, as state_chain: its placement clip, then its idle
    (state 0). Real va_ObynGreenfoot_l20: the Wall of Trees grows for 60 steps (WallofTreesPlacement), then WallofTreesIdle."""
    for c in go["m_Component"]:
        mb = af.objects.get(c["component"]["m_PathID"])
        if mb is None or mb.type.name != "MonoBehaviour":
            continue
        t = mb.read_typetree()
        if "placementConfigs" not in t or not t.get("animationStates"):
            continue
        clips = [em.resolve(af, x["animationClip"]) for x in t["placementConfigs"][:1] + t["animationStates"][:1]]
        clips = [x for x in clips if x is not None]
        # (A clip has ended a step after its last frame, as in the renderer's `loop_length`.)
        length = clips and max(clips[0].read_typetree()["m_MuscleClip"]["m_StopTime"] - clips[0].read_typetree()["m_MuscleClip"]["m_StartTime"], 1.0 / 60)
        leave = {"m_ExitTime": 1.0 + 1.0 / 60 / length, "m_TransitionDuration": 0.0} if clips else None
        return [{"clip": x, "speed": 1.0, "leave": leave if i + 1 < len(clips) else None} for i, x in enumerate(clips)] or None
    return None


class StaticClip:
    """One-frame bind pose for prefabs without an animation controller."""

    def __init__(self, name):
        self.name, self.start, self.stop, self.loop, self.events, self.bindings, self.generic_layout = name, 0.0, 0.0, True, [], [], []

    def pose(self, t):
        return {}


_containers = {}


def container_clip(bundle_name, path):
    """The AnimationClip an FBX asset holds (Assets/...fbx: one clip each), from its bundle's
    container entry and preload range."""
    env = em.env_for_bundle(bundle_name)
    if bundle_name not in _containers:
        bundle_obj = next(o for o in env.objects if o.type.name == "AssetBundle")
        ab = bundle_obj.read_typetree()
        _containers[bundle_name] = (bundle_obj.assets_file, ab["m_PreloadTable"],
                                    {p: info for p, info in ab["m_Container"]})
    af, preload, container = _containers[bundle_name]
    info = container.get(path)
    if info is None:
        return None
    i, n = info["preloadIndex"], info["preloadSize"]
    for ptr in [info["asset"]] + preload[i:i + n]:
        o = em.resolve(af, ptr)
        if o is not None and o.type.name == "AnimationClip":
            return o
    return None


# RRBTD6_ANIM_INNER=1: only the clip players inside the prefab (inner.json, inner_anchor.bin, inner<k>/) and the nodes scripts turn (turns.json, turns_anchor.bin), beside a model exported before.
INNER_ONLY = os.environ.get("RRBTD6_ANIM_INNER") == "1"

# RRBTD6_ANIM_RIG=1 (bosses, export_boss_rig.py): the node tree, every clip's own curves and the whole Animator controller beside the model
# (rig.json, rig.bin.zst): its layers are mixed when drawn. Parts that start switched off come too, where a clip or an event switches them on.
RIG = os.environ.get("RRBTD6_ANIM_RIG") == "1"


def frame_count(c):
    dur = max(c.stop - c.start, 1.0 / FPS)
    return dur, max(1, int(round(dur * FPS)) + (0 if c.loop else 1))


def event_triggers(T, order, af):
    """The scripts the states' event triggers call without an argument (Trigger, SpinUp), by path id: the state's number."""
    out = {}
    for tid in order:
        for ref in T[tid]["go"]["m_Component"]:
            mb = af.objects.get(ref["component"]["m_PathID"])
            if mb is None or mb.type.name != "MonoBehaviour":
                continue
            for n, state in enumerate(mb.read_typetree().get("animationStates") or []):
                calls = ((state.get("eventTrigger") or {}).get("m_PersistentCalls") or {}).get("m_Calls") or [] if isinstance(state, dict) else []
                for call in calls:
                    if call["m_MethodName"] in ("Trigger", "SpinUp") and call["m_Target"]["m_FileID"] == 0:
                        out[call["m_Target"]["m_PathID"]] = n
    return out


def write_turns(turning, clips, remaps, world, T, top):
    """The parts a script of the prefab turns by itself, whatever the body does (CustomRotationSimple: propellers, wheels, gears, saws;
    CustomRotationAnimator: a ship's rocking). turns.json: the turns, a child's before its parent's, each with its parts; turns_anchor.bin:
    for each frame of the body's clips the matrix (3x4 f32, row-major) of the space each one turns in, turn by turn. The runtime moves the
    posed vertices by anchor x turn x inverse(rest) x inverse(anchor): the script sets the node's local rotation, the rest stays."""
    out = []
    for t in reversed(turning):
        mine = []
        for k, (r, used) in enumerate(remaps):
            tids = [r["tid"]] if r["skin"] is None else [r["skin"][0][i] for i in np.unique(r["skin"][3][used][r["skin"][2][used] > 0])]
            under = [x in t["tids"] for x in tids]
            if under and all(under):
                mine.append(k)
            elif any(under):
                print(f"  turn {T[t['tid']]['name']}: a skinned part hangs only partly from it; left out")
        if mine:
            out.append((t, mine))
    if not out:
        return
    rows = []
    for c in clips:
        for k in range(frame_count(c)[1]):
            at = c.start + k / FPS
            W = world(c.pose(at), at)
            for t, _ in out:
                m = np.array(W[T[t["tid"]]["parent"]] if T[t["tid"]]["parent"] is not None else top)
                m[:3, 3] = W[t["tid"]][:3, 3]
                rows.append(m[:3, :4])
                if "rps" in t["turn"]:
                    up = T[t["tid"]]["parent"]
                    g = W[T[up]["parent"]] if up is not None and T[up]["parent"] is not None else np.eye(4)
                    t["turn"].setdefault("grand", []).append(round(math.degrees(math.atan2(g[0][2], g[2][2])), 4))
    np.stack(rows).astype("<f4").tofile(os.path.join(OUT, "turns_anchor.bin"))
    with open(os.path.join(OUT, "turns.json"), "w") as f:
        json.dump({"body_frames": len(rows) // len(out), "turns": [
            {"parts": mine, "name": T[t["tid"]]["name"], "rest": [float(x) for x in T[t["tid"]]["q"]], **t["turn"]} for t, mine in out]}, f)


M_ISACTIVE = 2086281974  # crc32("m_IsActive"): a GameObject binding's attribute

# Clip players whose object never moves in the real game although their clock runs: Permanent Brew's pot stands exactly in its rest pose in
# all of real vb_Alchemist_500's pictures (0.04 at rest, up to 1.7 with the clip). Why is open.
STILL = {("PermanentBrew", "StimulantGrp")}


def write_inner(inner, clips, remaps, parts, world, T, order, attach=()):
    """The parts that hang wholly from a clip player's own rig. inner<k>/ holds them as a model of their own (skin.bin, one frame per
    1 / FPS of the player's clip) in the space of the transform above the player; inner_anchor.bin that transform's world matrix (3x4 f32,
    row-major) for each frame of the body's clips, k by k; inner.json the parts and the players. The runtime draws anchor x inner pose.
    `attach`: the (transform, path) pairs of attach.bin; those on a player's rig go with its clip: inner<k>/attach.bin, their matrices in the
    same space, per frame (3x4 f32, row-major), their paths in the player's "attach" (the flames on Circus Gwendolin's hat bells)."""
    import skin_anims
    out = []
    for p in inner:
        mine, some = [], []
        for k, (r, used) in enumerate(remaps):
            if r["skin"] is None:
                own = np.full(len(used), r["tid"] in p["tids"])
            else:
                bones, _, w, bi = r["skin"]
                there = np.array([b in p["tids"] for b in bones], dtype=bool)
                own = (there[bi[used]] | (w[used] <= 0)).all(axis=1) & (w[used] > 0).any(axis=1)
            if len(own) and own.all():
                mine.append((k, used))
            elif own.any():
                # (One mesh with the body: the Phoenix wings of Wizard 050, the vertices that hang wholly from their rig.)
                some.append((k, used[own], np.flatnonzero(own)))
        if mine or some:
            out.append((p, mine, some))
    if not out:
        return
    players, base = [], None
    for j, (p, whole, some) in enumerate(out):
        mine = whole + [(k, used) for k, used, _ in some]
        c, up = p["clip"], T[p["tid"]]["parent"]
        hash_of = {v: k for k, v in p["by_hash"].items()}
        dur, n = frame_count(c)
        slots, rows, drawn_by = [], [], []
        # GameObjects the clip switches on and off (m_IsActive; Sushi Bento's neon signs): a renderer under one that is off has no size.
        switched = {p["by_hash"][h]: i for h, a, ty, pptr, i, _ in c.generic_layout if ty == 1 and a == M_ISACTIVE and not pptr and h in p["by_hash"]}

        def off(tid, vals):
            while tid is not None and tid in p["tids"]:
                if tid in switched and vals[switched[tid]] < 0.5:
                    return True
                tid = T[tid]["parent"]
            return False

        K = max([remaps[k][0]["skin"][2].shape[1] for k, _ in mine if remaps[k][0]["skin"] is not None] or [1])
        for k, used in mine:
            r = remaps[k][0]
            b0 = len(slots)
            idx, wts = np.zeros((len(used), K), dtype=np.uint16), np.zeros((len(used), K), dtype=np.float32)
            if r["skin"] is None:
                slots.append((r["tid"], np.eye(4)))
                idx[:, 0], wts[:, 0] = b0, 1
            else:
                bones, bind, w, bi = r["skin"]
                slots += [(b, bind[i] if i < len(bind) else np.eye(4)) for i, b in enumerate(bones)]
                idx[:, :w.shape[1]], wts[:, :w.shape[1]] = bi[used] + b0, w[used]
            drawn_by += [r["tid"]] * (len(slots) - b0)
            rows.append((r["v"][used], r["n"][used], idx, wts))
        mats = np.zeros((n, len(slots), 3, 4))
        hung = [(tid, path) for tid, path in attach if tid in p["tids"]]
        hung_mats = np.zeros((n, len(hung), 3, 4), dtype="<f4")
        for f in range(n):
            pose, W = c.pose(c.start + f / FPS), {up: np.eye(4)}
            for tid in order:
                if tid not in p["tids"]:
                    continue
                t, h = T[tid], pose.get(hash_of.get(tid), {})
                q = euler_quat(h[4]) if 4 in h else h.get(2, t["q"])
                W[tid] = W[t["parent"]] @ trs_mat(h.get(1, t["p"]), q, h.get(3, t["s"]))
            for i, (b, bind) in enumerate(slots):
                mats[f, i] = ((W[b] if b in W else np.eye(4)) @ bind)[:3, :4]
            for i, (tid, _) in enumerate(hung):
                hung_mats[f, i] = W[tid][:3, :4]
            if switched:
                vals = c.values(c.start + f / FPS)
                for i, (tid, _) in enumerate(hung):
                    if off(tid, vals):
                        hung_mats[f, i] = 0.0
                for i, tid in enumerate(drawn_by):
                    if off(tid, vals):
                        mats[f, i] = 0.0
        v, nrm, idx, wts = (np.concatenate([x[i] for x in rows]) for i in range(4))
        v, nrm = v.astype(np.float32), nrm.astype(np.float32)
        lo, hi, worst = skin_anims.check(v, nrm, idx, wts, mats.astype(np.float32), mats)
        folder = os.path.join(OUT, f"inner{j}")
        os.makedirs(folder, exist_ok=True)
        skin_anims.write(folder, v, nrm, idx, wts, mats.astype(np.float32))
        with open(os.path.join(folder, "meta.json"), "w") as f:
            json.dump({"vertex_count": len(v), "frames": n, "quant": {"min": lo.tolist(), "max": hi.tolist()}}, f)
        if hung:
            hung_mats.tofile(os.path.join(folder, "attach.bin"))
        runs = lambda at: [[int(g[0]), len(g)] for g in np.split(at, np.flatnonzero(np.diff(at) != 1) + 1)]
        players.append({"parts": [k for k, _ in whole], "some": [{"part": k, "verts": runs(at)} for k, _, at in some], "path": T[p["tid"]]["name"], "clip": c.name, "frames": n, "fps": FPS, "loop": bool(c.loop), "duration": dur, "speed": p["speed"],
                        "random_start": p["random_start"], "random_speed": p["random_speed"], "worst": round(float(worst), 2), **({"attach": [path for _, path in hung]} if hung else {})})
    # (The body's frames, in the bake's order.)
    rows = []
    for c in clips:
        for k in range(frame_count(c)[1]):
            t = c.start + k / FPS
            W = world(c.pose(t), t)
            rows.append(np.stack([W[T[p["tid"]]["parent"]][:3, :4] for p, _, _ in out]))
    np.stack(rows).astype("<f4").tofile(os.path.join(OUT, "inner_anchor.bin"))
    with open(os.path.join(OUT, "inner.json"), "w") as f:
        json.dump({"body_frames": len(rows), "players": players}, f)


def main():
    bundle = glob.glob(os.path.join(AA, BUNDLE + "*.bundle"))[0]
    # Batch runs (export_animated_batch.py) load each bundle once.
    env = em._envs.get(os.path.basename(bundle)) or em.load_bundle(bundle)
    em._envs[os.path.basename(bundle)] = env
    os.makedirs(OUT, exist_ok=True)
    parent_world = np.eye(4)
    if PREFAB.startswith("scene:"):
        cab, wanted = PREFAB[6:].split("|", 1)
        af = next(o.assets_file for o in env.objects if o.assets_file.name.lower() == cab.lower())
        def scene_path(tid):
            names = []
            while tid:
                t = af.objects[tid].read_typetree()
                names.append(af.objects[t["m_GameObject"]["m_PathID"]].read_typetree()["m_Name"])
                tid = t["m_Father"]["m_PathID"]
            return "/".join(reversed(names))
        tr = next(o for o in af.objects.values() if o.type.name == "Transform" and scene_path(o.path_id) == wanted)
        tt = tr.read_typetree()
        root = af.objects[tt["m_GameObject"]["m_PathID"]]
        parent_world = em.world_matrix(af, tt["m_Father"]["m_PathID"])
        if os.environ.get("RRBTD6_ANIM_LOCAL"):
            # Scene actor driven by an external Animator (e.g. the title plane).
            parent_world = np.eye(4)
    else:
        root = _prefabs.root(env, PREFAB)
    af = root.assets_file

    def comp(go, name):
        for c in go["m_Component"]:
            o = af.objects.get(c["component"]["m_PathID"])
            if o is not None and o.type.name == name:
                return o
        return None

    # Transform tree.
    T = {}
    order = []
    animator = None
    # MonkeyAnimationController's state lists, which name clips the Animator's own list may
    # lack: placementConfigs (played when placed: Fall, the drop in), attackIdleConfigs,
    # IdleVariants (Look, Scratch... played now and then, by variantWeight) and the
    # animationStates flagged isUpgradeAnimation. [(clip object, role, weight)]
    role_clips = []
    # A plain Animator's entry: the clip of its controller's default state when that state leaves on
    # exit time, unconditionally, for another (the Paragon Power Totem's IdolEnter ->
    # ParagonTotemPlacement, then Idle). Unity plays it as the display is made: the placement
    # role, where no MonkeyAnimationController gives one.
    def entry_of(ctrl, clips_of):
        """The clip of the controller's default state where that state ends by itself (what a new display plays first), else None."""
        try:
            sm = ctrl["m_Controller"]["m_StateMachineArray"][0]["data"]
            st = sm["m_StateConstantArray"][sm["m_DefaultState"]]["data"]
            if any(tr["data"].get("m_HasExitTime") and not tr["data"].get("m_ConditionConstantArray")
                   and tr["data"]["m_DestinationState"] != sm["m_DefaultState"]
                   and tr["data"]["m_DestinationState"] < len(sm["m_StateConstantArray"])
                   for tr in st["m_TransitionConstantArray"]):
                ids = [n["data"].get("m_ClipID") for b in st.get("m_BlendTreeConstantArray", [])
                       for n in b["data"].get("m_NodeArray", [])]
                if len(ids) == 1 and isinstance(ids[0], int) and 0 <= ids[0] < len(clips_of):
                    return clips_of[ids[0]]
        except (KeyError, IndexError, TypeError):
            pass
        return None

    entry_clip = None
    root_scale = af.objects[comp(root.read_typetree(), "Transform").path_id].read_typetree()["m_LocalScale"]
    # (Marked in meta.json where it matters: an install tells by it a model made with the prefab's scale still in it.)
    ROOT_UNSCALED = "/Monkeys/" in PREFAB and any(abs(v - 1.0) > 1e-4 for v in root_scale.values())
    stack = [(comp(root.read_typetree(), "Transform").path_id, None)]
    while stack:
        tid, parent = stack.pop()
        t = af.objects[tid].read_typetree()
        go = af.objects[t["m_GameObject"]["m_PathID"]].read_typetree()
        lp, lq, ls = t["m_LocalPosition"], t["m_LocalRotation"], t["m_LocalScale"]
        # (A prefab's root: the game puts the display on its entity, whatever place and turn the prefab was saved with. Real vb_HeliPilot_000:
        # HeliPad stands at y 0, its prefab's root at 1.5; the DdtMagpie skins' roots are up to 200 off.)
        at_origin = parent is None and not PREFAB.startswith("scene:")
        T[tid] = {"name": go["m_Name"], "parent": parent, "go": go,
                  # (The prefab's root: the game switches the display on itself, Etienne's drone lights are saved switched off.)
                  "active": go.get("m_IsActive", 1) or parent is None,
                  "p": (0.0, 0.0, 0.0) if at_origin else (lp["x"], lp["y"], lp["z"]), "q": (0.0, 0.0, 0.0, 1.0) if at_origin else (lq["x"], lq["y"], lq["z"], lq["w"]),
                  # (And its scale: UnityDisplayNode.set_Scale 58.2 @0x181880c30, see export_model.py PREFAB_ROOT_UNSCALED.)
                  "s": (1.0, 1.0, 1.0) if at_origin and "/Monkeys/" in PREFAB else (ls["x"], ls["y"], ls["z"])}
        order.append(tid)
        an = comp(go, "Animator")
        if an is not None and animator is None:
            a = an.read_typetree()
            # Some prefabs carry a controller-less Animator (e.g. Blade Maelstrom); use the next one.
            # Without a controller, the clips can come from the animation-states MonoBehaviour next
            # to it (animationStates, attackIdleConfigs, IdleVariants; Sniper Monkey 000).
            ctrl_obj = em.resolve(af, a["m_Controller"])
            if ctrl_obj is not None:
                ctrl = ctrl_obj.read_typetree()
                if "m_AnimationClips" in ctrl:
                    clips_of = [em.resolve(ctrl_obj.assets_file, c) for c in ctrl["m_AnimationClips"]]
                    entry_clip = entry_of(ctrl, clips_of)
                else:
                    # AnimatorOverrideController (Mermonkey tentacles): the base controller's
                    # clips, each replaced by its override where one is set.
                    base = em.resolve(ctrl_obj.assets_file, ctrl["m_Controller"])
                    bt = base.read_typetree() if base is not None else {}
                    over = {}
                    for pair in ctrl.get("m_Clips", []):
                        o = em.resolve(ctrl_obj.assets_file, pair["m_OverrideClip"])
                        orig = em.resolve(ctrl_obj.assets_file, pair["m_OriginalClip"])
                        if o is not None and orig is not None:
                            over[orig.path_id] = o
                    clips_of = []
                    for c in bt.get("m_AnimationClips", []):
                        orig = em.resolve(base.assets_file, c)
                        clips_of.append(over.get(orig.path_id, orig) if orig is not None else None)
                    entry_clip = entry_of(bt, clips_of)
                animator = (tid, [c for c in clips_of if c is not None])
            else:
                for c in go["m_Component"]:
                    mb = af.objects.get(c["component"]["m_PathID"])
                    if mb is None or mb.type.name != "MonoBehaviour":
                        continue
                    t_mb = mb.read_typetree()
                    states = [s for k in ("animationStates", "attackIdleConfigs", "IdleVariants") for s in t_mb.get(k, [])]
                    # A plain clip player next to the Animator (animationClip, playbackSpeed: the
                    # Wizard's Phoenix flapping its wings): its one looping clip.
                    if not states and isinstance(t_mb.get("animationClip"), dict) and "playbackSpeed" in t_mb:
                        states = [{"animationClip": t_mb["animationClip"]}]
                    objs = [em.resolve(af, s["animationClip"]) for s in states]
                    if any(objs):
                        animator = (tid, [o for o in objs if o is not None])
                        break
        if not role_clips:
            for c in go["m_Component"]:
                mb = af.objects.get(c["component"]["m_PathID"])
                if mb is None or mb.type.name != "MonoBehaviour":
                    continue
                t_mb = mb.read_typetree()
                if "placementConfigs" not in t_mb:
                    continue
                lists = [("place", t_mb.get("placementConfigs", [])), ("attack_idle", t_mb.get("attackIdleConfigs", [])),
                         ("idle_variant", t_mb.get("IdleVariants", [])),
                         ("upgrade", [x for x in t_mb.get("animationStates", []) if x.get("isUpgradeAnimation")]),
                         # Every animation state's clip: Weapon.SetAnimation's state n plays
                         # animationStates[n] (export_anim_states.py), which the Animator's own clip
                         # list can lack (Tack 204's OverDriveAttack, Druid's DruidSpearAttack).
                         ("state", [x for x in t_mb.get("animationStates", []) if not x.get("isUpgradeAnimation")])]
                for role, states in lists:
                    for st in states:
                        o = em.resolve(af, st["animationClip"])
                        if o is not None:
                            role_clips.append((o, role, st.get("variantWeight")))
                break
        if os.environ.get("RRBTD6_ANIM_INTERACT") and tid==order[0]:
            for c in go["m_Component"]:
                source=af.objects.get(c["component"]["m_PathID"])
                if source is not None and source.type.name=="MonoBehaviour":
                    fields=source.read_typetree()
                    if "triggerAnimationLength" in fields and fields.get("animationClip",{}).get("m_PathID"):
                        clip=em.resolve(af,fields["animationClip"])
                        if clip is not None:animator=(tid,[clip])
        for ch in reversed(t["m_Children"]):
            stack.append((ch["m_PathID"], tid))

    # Path hashes relative to the Animator's transform.
    a_tid = animator[0] if animator else order[0]

    def rel_path(tid, base):
        names = []
        while tid is not None and tid != base:
            names.append(T[tid]["name"])
            tid = T[tid]["parent"]
        return "/".join(reversed(names)) if tid == base else None

    def hashes_from(base):
        out = {}
        for tid in order:
            p = rel_path(tid, base)
            if p is not None:
                out[zlib.crc32(p.encode("utf-8"))] = tid
        return out

    by_hash = hashes_from(a_tid)

    if not role_clips and entry_clip is not None:
        role_clips.append((entry_clip, "place", None))
    if animator:
        clips = [_clips.get(o, Clip) for o in animator[1]]
        by_id = {a.path_id: c for c, a in zip(clips, animator[1])}
        for o, role, weight in role_clips:
            c = by_id.get(o.path_id)
            if c is None:
                c = by_id[o.path_id] = _clips.get(o, Clip)
                clips.append(c)
            if getattr(c, "role", None) is None:
                c.role, c.weight = role, weight
    else:
        clips = [StaticClip(T[order[0]]["name"] + "Idle")]
    # RRBTD6_ANIM_SWAPS (Trophy Store animationSwaps, export_trophy_changes.py): JSON
    # [[bundle, original clip's FBX, replacement clip's FBX], ...]. Each replacement is baked too and
    # takes the role (place, upgrade) of the clip it replaces, which loses it: the swapped model plays
    # it where the game's AnimatorOverrideController would.
    for bundle_name, original, replacement in json.loads(os.environ.get("RRBTD6_ANIM_SWAPS") or "[]"):
        if not animator:
            break
        o, r = container_clip(bundle_name, original), container_clip(bundle_name, replacement)
        if o is None or r is None:
            print("animation swap clip not found:", original if o is None else replacement, flush=True)
            continue
        old = by_id.get(o.path_id)
        if old is None or r.path_id == o.path_id:
            continue
        new = by_id.get(r.path_id)
        if new is None:
            new = by_id[r.path_id] = _clips.get(r, Clip)
            clips.append(new)
        new.role, new.weight = getattr(old, "role", None), getattr(old, "weight", None)
        old.role = None
    if os.environ.get("RRBTD6_ANIM_CLIP"):
        wanted = os.environ["RRBTD6_ANIM_CLIP"]
        if animator and not any(c.name == wanted for c in clips):
            # A clip player on the root beside a controller's Animator (PlayableAnimatorSimple:
            # animationClip, playbackSpeed; the Christmas Ace's SantaPopUpAnimation loop,
            # export_home_interactions.py's idles): its clip, on the same rig.
            for c in T[order[0]]["go"]["m_Component"]:
                mb = af.objects.get(c["component"]["m_PathID"])
                if mb is None or mb.type.name != "MonoBehaviour":
                    continue
                t_mb = mb.read_typetree()
                if isinstance(t_mb.get("animationClip"), dict) and "playbackSpeed" in t_mb:
                    o = em.resolve(af, t_mb["animationClip"])
                    if o is not None and o.read_typetree()["m_Name"] == wanted:
                        clips.append(_clips.get(o, Clip))
        clips = [c for c in clips if c.name == wanted]
        if not clips:
            raise ValueError("Requested source animation clip not found")
    keyed = [b["path"] for c in clips for b in c.bindings if b["typeID"] == 4]
    bound = sum(1 for h in keyed if h in by_hash)
    total = len(keyed)
    # Paragon prefabs keep their Animator on LOD_1 while the clips are relative to the model below
    # it (ParagonGlaiveDominus): by that Animator nothing binds and the model stays in its bind
    # pose. The transform most of the clips' paths hang from is the clips' root.
    # (Not when one of its clips binds whole: the Diamondback's entrance, whose other clip is a leftover of the head's model.)
    whole = RIG and any(hs and all(h in by_hash for h in hs) for hs in ([b["path"] for b in c.bindings if b["typeID"] == 4] for c in clips))
    if bound * 2 < total and not whole:
        # Each candidate root's hashes once (computing them per binding made big rigs take minutes).
        def matches(tid):
            if not T[tid]["name"]:
                return 0
            hashes = hashes_from(tid)
            return sum(1 for h in keyed if h in hashes)
        best = max(order, key=matches)
        candidate = hashes_from(best)
        matched = sum(1 for h in keyed if h in candidate)
        if matched > bound:
            print(f"clips are relative to {T[best]['name']}: {matched} bindings instead of {bound}")
            by_hash, bound = candidate, matched
    print(f"{len(T)} transforms, {len(clips)} clips, {bound}/{total} transform bindings resolved")
    # RRBTD6_ANIM_DEBUG: which transforms each clip animates (and which bindings miss).
    if os.environ.get("RRBTD6_ANIM_DEBUG"):
        for c in clips:
            names = sorted({T[by_hash[b["path"]]]["name"] if b["path"] in by_hash else f"?{b['path']}"
                            for b in c.bindings if b["typeID"] == 4})
            print(f"  {c.name}: {names}")
            # How far each transform's keyed values travel over the clip.
            span = {}
            for k in range(21):
                for h, attrs in c.pose(c.start + (c.stop - c.start) * k / 20).items():
                    for at, v in attrs.items():
                        lo, hi = span.get((h, at), (v, v))
                        span[(h, at)] = (tuple(map(min, lo, v)), tuple(map(max, hi, v)))
            for (h, at), (lo, hi) in sorted(span.items(), key=lambda x: str(x[0])):
                d = max(b - a for a, b in zip(lo, hi))
                nm = T[by_hash[h]]["name"] if h in by_hash else f"?{h}"
                if d > 1e-3 and ("Temple" in nm or "?" in nm or "Scale" in nm):
                    print(f"    {nm} attr{at} moves {d:.3f}  {[round(x, 2) for x in lo]} .. {[round(x, 2) for x in hi]}")

    # RRBTD6_ANIM_TIMELINE (projectile displays, export_projectiles.py): the prefab as
    # export_model.py's prefab mode places it (the root's own position and rotation dropped, its
    # scale kept: the game puts the display on its entity), and meta "timeline": what its Animator
    # plays on its own from when the display is made (export_model.state_chain, the states
    # settled_pose follows). The states before the last, with their exit-time transitions'
    # crossfades, are baked as one clip "_Timeline"; the last state's own clip carries on from there.
    # No such Animator: nothing is written but a "none" marker.
    timeline = None
    if os.environ.get("RRBTD6_ANIM_TIMELINE"):
        root_tid = order[0]
        T[root_tid]["p"], T[root_tid]["q"] = (0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 1.0)
        chain = (em.state_chain(af, T[a_tid]["go"], hold=True) or placed_chain(af, T[a_tid]["go"])) if animator else None
        if not chain:
            Path(OUT, "none").write_text(NO_CHAIN, encoding="utf-8")
            Path(OUT, "meta.json").unlink(missing_ok=True)
            print("no Animator state chain: nothing to bake")
            return
        by_obj = {}
        for c, o in zip(clips, animator[1]) if animator else ():
            by_obj.setdefault(o.path_id, c)
        segs = []
        for st in chain:
            c = by_obj.get(st["clip"].path_id)
            if c is None:
                c = by_obj[st["clip"].path_id] = _clips.get(st["clip"], Clip)
                clips.append(c)
            segs.append({"clip": c, "speed": float(st["speed"] or 1.0), "entry": 0.0, "offset": 0.0, "blend": 0.0})
        for i, st in enumerate(chain[:-1]):
            s, nxt, leave = segs[i], segs[i + 1], st["leave"]
            length = s["clip"].stop - s["clip"].start
            # Normalized state time (offset + elapsed x speed) / length reaches the exit time.
            exit_at = s["entry"] + (leave["m_ExitTime"] * length - s["offset"]) / s["speed"]
            dur = leave["m_TransitionDuration"]
            if not leave.get("m_HasFixedDuration", 1):
                dur *= length / s["speed"]  # normalized: a fraction of the source state
            nxt["entry"] = exit_at
            nxt["offset"] = leave.get("m_TransitionOffset", 0.0) * (nxt["clip"].stop - nxt["clip"].start)
            nxt["blend"] = dur
        rest_pqs = {h: (T[tid]["p"], T[tid]["q"], T[tid]["s"]) for h, tid in by_hash.items()}

        def seg_pose(s, t):
            c = s["clip"]
            length = c.stop - c.start
            lt = s["offset"] + (t - s["entry"]) * s["speed"]
            lt = (lt % length if length > 0 else 0.0) if c.loop else min(max(lt, 0.0), length)
            return c.pose(c.start + lt)

        def pqs(h, attrs):
            p, q, s = rest_pqs.get(h, ((0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 1.0), (1.0, 1.0, 1.0)))
            q = euler_quat(attrs[4]) if 4 in attrs else attrs.get(2, q)
            return np.asarray(attrs.get(1, p), float), np.asarray(q, float), np.asarray(attrs.get(3, s), float)

        class TimelineClip:
            """The states before the last one, played in order with their crossfades: during a
            transition both states advance and each transform's position and scale are lerped and
            its rotation nlerped (the shorter way) by the transition's progress; a transform only
            one of them binds blends with its default (saved) value, as Write Defaults does."""

            def __init__(self):
                last = segs[-1]
                self.name, self.start, self.stop = "_Timeline", 0.0, last["entry"] + last["blend"]
                self.loop, self.events, self.bindings = False, [], []

            def pose(self, t):
                i = max(k for k, s in enumerate(segs) if s["entry"] <= t or k == 0)
                s = segs[i]
                if i == 0 or s["blend"] <= 0 or t >= s["entry"] + s["blend"]:
                    return seg_pose(s, t)
                w = (t - s["entry"]) / s["blend"]
                a, b = seg_pose(segs[i - 1], t), seg_pose(s, t)
                out = {}
                for h in set(a) | set(b):
                    (pa, qa, sa), (pb, qb, sb) = pqs(h, a.get(h, {})), pqs(h, b.get(h, {}))
                    if np.dot(qa, qb) < 0:
                        qb = -qb
                    q = qa * (1 - w) + qb * w
                    out[h] = {1: tuple(pa * (1 - w) + pb * w), 2: tuple(q / np.linalg.norm(q)), 3: tuple(sa * (1 - w) + sb * w)}
                return out

        last = segs[-1]
        timeline = {"final": last["clip"].name, "entry": last["entry"], "offset": last["offset"], "speed": last["speed"],
                    "loop": bool(last["clip"].loop)}
        simple = chain[-1].get("simple")
        if simple:
            # PlayableAnimatorSimple: randomStartTime starts its clip at a random point.
            timeline["random_start"] = bool(simple.get("randomStartTime"))
            if simple.get("randomizeSpeed"):
                rng = simple.get("randomSpeedRange") or {}
                timeline["random_speed"] = [rng.get("min", 1.0), rng.get("max", 1.0)]
        if len(segs) > 1:
            clips.append(TimelineClip())
            timeline["intro"] = "_Timeline"
        # The Bloon Traps' other states (EatBloon.SetAnimationState: 1 opens it, 2 closes it): each one's clip, then the one it
        # stays in. (They leave a state at its clip's end, without a crossfade: exit time 0, which a one-shot clip next meets there.)
        for value in (em.state_chain(af, T[a_tid]["go"], "all") or ()) if animator and Path(OUT).parent.name in EATERS else ():
            jump = em.state_chain(af, T[a_tid]["go"], value)
            if not jump or len(jump) > 2 or any(s["leave"] and s["leave"]["m_TransitionDuration"] for s in jump):
                continue
            for st in jump:
                if st["clip"].path_id not in by_obj:
                    by_obj[st["clip"].path_id] = _clips.get(st["clip"], Clip)
                    clips.append(by_obj[st["clip"].path_id])
            timeline.setdefault("states", {})[str(value)] = [by_obj[st["clip"].path_id].name for st in jump]
        # Only the clips the timeline plays.
        keep = {last["clip"].name, "_Timeline"} | {n for names in timeline.get("states", {}).values() for n in names}
        clips = [c for c in clips if c.name in keep]
        Path(OUT, "none").unlink(missing_ok=True)

    def world_mats(pose):
        W = {}
        for tid in order:  # parents precede children
            n = T[tid]
            p, q, s = n["p"], n["q"], n["s"]
            if pose is not None:
                h = pose.get(next((k for k, v in by_hash.items() if v == tid), None), {})
                p = h.get(1, p)
                q = h.get(2, q)
                if 4 in h:
                    q = euler_quat(h[4])
                s = h.get(3, s)
            m = trs_mat(p, q, s)
            W[tid] = parent_world @ m if n["parent"] is None else W[n["parent"]] @ m
        return W

    hash_of = {v: k for k, v in by_hash.items()}

    spins = {}
    if os.environ.get("RRBTD6_ANIM_LOCAL"):
        for tid in order:
            for ref in T[tid]["go"]["m_Component"]:
                obj = af.objects.get(ref["component"]["m_PathID"])
                if obj is None or obj.type.name != "MonoBehaviour":
                    continue
                fields = obj.read_typetree()
                if "rotationAxis" not in fields or not fields.get("isEnabled", 1) or not fields.get("m_Enabled", 1):
                    continue
                assert fields["useLocalCoordinates"] and fields["minStartingOffset"] == fields["maxStartingOffset"] == 0
                target = em.resolve(af, fields["target"])
                if target is not None and target.type.name == "GameObject":
                    target = comp(target.read_typetree(), "Transform")
                if target is not None and target.path_id in T:
                    axis = np.array([fields["rotationAxis"][a] for a in "xyz"], dtype=np.float64)
                    axis /= np.linalg.norm(axis)
                    spins[target.path_id] = (axis, fields["speed"])

    rest_mats = {tid: trs_mat(n["p"], n["q"], n["s"]) for tid, n in T.items()}

    def world_mats_fast(pose, time=0.0):
        W = {}
        for tid in order:
            n = T[tid]
            h = pose.get(hash_of[tid], {}) if pose is not None and tid in hash_of else {}
            if timeline is not None and tid == order[0]:
                h = {k: v for k, v in h.items() if k == 3}  # (the root's place is the entity's)
            if not h and tid not in spins:
                m = rest_mats[tid]
            else:
                p, q, s = n["p"], n["q"], n["s"]
                p = h.get(1, p)
                q = h.get(2, q)
                if 4 in h:
                    q = euler_quat(h[4])
                s = h.get(3, s)
                if tid in spins:
                    axis, speed = spins[tid]
                    angle = time * speed * np.pi
                    q = [*(axis * np.sin(angle)), np.cos(angle)]
                m = trs_mat(p, q, s)
            W[tid] = parent_world @ m if n["parent"] is None else W[n["parent"]] @ m
        return W

    # Clip players below the Animator (PlayableAnimatorSimple on a cape's or scarf's own rig: the Ninja's NinjaCapeGrp and ScarfGrp):
    # each plays its clip on a clock of its own, whatever the body does, so its parts are posed apart (`inner`).
    inner = []
    if animator:
        below = {}
        for tid in order:  # parents precede children
            up = T[tid]["parent"]
            below[tid] = tid == a_tid or below.get(up, False)
            if tid == a_tid or not below[tid] or any(tid in p["tids"] for p in inner):
                continue
            simple = False
            for ref in T[tid]["go"]["m_Component"]:
                mb = af.objects.get(ref["component"]["m_PathID"])
                if mb is None or mb.type.name != "MonoBehaviour":
                    continue
                f = mb.read_typetree()
                simple |= isinstance(f.get("animationClip"), dict) and "playbackSpeed" in f
                if not isinstance(f.get("animationClip"), dict) or "playbackSpeed" not in f or f.get("dontPlayOnInit") or not f.get("m_Enabled", 1):
                    continue
                o = em.resolve(af, f["animationClip"])
                if o is None:
                    continue
                if not _clips.get(o, Clip).bindings:  # (an empty clip: Super Storm's, above its cape's own Animator)
                    continue
                # (The Animator it plays on may be another object's: the Village flags' player sits on a child of their rig.)
                rig, mover = tid, af.objects.get((f.get("animator") or {}).get("m_PathID"))
                if mover is not None and mover.type.name == "Animator":
                    of = comp(af.objects[mover.read_typetree()["m_GameObject"]["m_PathID"]].read_typetree(), "Transform").path_id
                    rig = of if of != a_tid and below.get(of) else tid
                own = {rig}
                for k in order:
                    if T[k]["parent"] in own:
                        own.add(k)
                # (The clip may name its bones from a node below the rig (the Village flags', from "Positioning" inside the RedFlag prefab):
                # by the rig's own paths then nothing binds and the flag stands still.)
                bound, moved = hashes_from(rig), {b["path"] for b in _clips.get(o, Clip).bindings if b["typeID"] == 4}
                if moved and not any(h in bound for h in moved):
                    bound = next((c for c in (hashes_from(k) for k in order if k in own) if all(h in c for h in moved)), bound)
                inner.append({"tid": rig, "tids": own, "clip": _clips.get(o, Clip), "obj": o, "script": True, "by_hash": bound, "speed": float(f["playbackSpeed"]),
                              "random_start": bool(f.get("randomStartTime")),
                              "random_speed": [(f.get("randomSpeedRange") or {}).get(k, 1.0) for k in ("min", "max")] if f.get("randomizeSpeed") else None})
            # A second Animator with a controller of its own, which nothing drives: its default state's clip, from the display's start (every
            # Druid's cape, the Arctic Wind scarf; real vb_Druid_500's `VA`: 0.35 s into it at step 22).
            chain = None if simple or comp(T[tid]["go"], "Animator") is None else em.state_chain(af, T[tid]["go"])
            if chain and len(chain) == 1 and _clips.get(chain[0]["clip"], Clip).bindings:
                own = {tid}
                for k in order:
                    if T[k]["parent"] in own:
                        own.add(k)
                inner.append({"tid": tid, "tids": own, "clip": _clips.get(chain[0]["clip"], Clip), "obj": chain[0]["clip"], "by_hash": hashes_from(tid),
                              "speed": float(chain[0]["speed"]), "random_start": False, "random_speed": None})
    inner = [p for p in inner if (os.path.basename(os.path.normpath(OUT)), T[p["tid"]]["name"]) not in STILL]
    # Nodes a script turns by itself (`write_turns`), parents first. One whose rotation the clips key is the Animator's: it writes last.
    turning, keyed = [], {tid for h, tid in by_hash.items() for c in clips if any(k in (2, 4) for k in c.pose(c.start).get(h, {}))}
    triggers = event_triggers(T, order, af) if INNER_ONLY else {}
    for tid in order if INNER_ONLY else []:
        for ref in T[tid]["go"]["m_Component"]:
            mb = af.objects.get(ref["component"]["m_PathID"])
            if mb is None or mb.type.name != "MonoBehaviour":
                continue
            f = mb.read_typetree()
            simple = "rotationAxis" in f and "minStartingOffset" in f
            # RotateDisplayModel (@0x1804ee020, a helicopter's rotors): local Euler angles (0, startingRotation + seconds x rotationsPerSecond
            # x 360 - its grandparent's world yaw, 0), the clips' own sway of the mount included (`grand`, per frame, in write_turns).
            if "rotationsPerSecond" in f and "startingRotation" in f and f.get("m_Enabled", 1) and tid not in keyed:
                own = {tid}
                for k in order:
                    if T[k]["parent"] in own:
                        own.add(k)
                turning.append({"tid": tid, "tids": own, "turn": {"axis": [0.0, 1.0, 0.0], "offset": 0.0, "keys": [[0.0, 0.0, 1.0, 1.0], [1.0, 1.0, 1.0, 1.0]], "turns": 0.0,
                                "duration": 1.0, "speed": 1.0, "loop": True, "rps": float(f["rotationsPerSecond"]), "start": float(f["startingRotation"])}})
                continue
            # What only moves when a state's event trigger calls it (UnityDisplayNode's SetTrigger; an Apache's guns): SpinUpDisplayModel
            # (SpinUp) turns its own transform, a CustomMoveAnimator that doesn't play by itself (Trigger) shifts its target.
            shift = "startOffset" in f and "endOffset" in f and "curve" in f and not f.get("isPlaying")
            if (shift or "axisMaxSpeeds" in f) and f.get("m_Enabled", 1) and mb.path_id in triggers:
                target = em.resolve(af, f["target"]) if shift and isinstance(f.get("target"), dict) else None
                if target is not None and target.type.name == "GameObject":
                    target = comp(target.read_typetree(), "Transform")
                node = tid if target is None else target.path_id
                if node not in T or node in keyed:
                    print(f"  triggered {T[tid]['name']}: {'keyed by the clips' if node in keyed else 'outside the prefab'}; left out")
                    continue
                own = {node}
                for k in order:
                    if T[k]["parent"] in own:
                        own.add(k)
                xyz = lambda v: [float(v[k]) for k in "xyz"]
                turn = {"axis": [0.0, 1.0, 0.0], "offset": 0.0, "turns": 0.0, "loop": False, "trigger": triggers[mb.path_id]}
                if shift:
                    turn |= {"keys": [[k["time"], k["value"], k["inSlope"], k["outSlope"]] for k in f["curve"]["m_Curve"]], "duration": float(f["duration"]),
                             "speed": float(f.get("speedMultiplier", 1.0)), "shift": [xyz(f["startOffset"]), xyz(f["endOffset"])]}
                else:
                    turn |= {"keys": [], "duration": 1.0, "speed": 1.0, "spin_up": {"start": xyz(f["axisStartingSpeeds"]), "min": xyz(f["axisMinSpeeds"]),
                             "max": xyz(f["axisMaxSpeeds"]), "accel": xyz(f["axisAccelerations"]), "down_after": float(f["autoSpinDownTime"]) if f.get("autoSpinDown") else None}}
                turning.append({"tid": node, "tids": own, "turn": turn})
                continue
            if not (simple or "rotationsPerDuration" in f) or not f.get("m_Enabled", 1) or not f.get("isEnabled" if simple else "isPlaying", 1):
                continue
            target = em.resolve(af, f["target"]) if isinstance(f.get("target"), dict) else None
            if target is not None and target.type.name == "GameObject":
                target = comp(target.read_typetree(), "Transform")
            # (CustomRotationSimple @0x18051cab0 turns its own transform, CustomRotationAnimator @0x1804e3600 its target.)
            node = tid if simple or target is None else target.path_id
            local = f.get("useLocalCoordinates" if simple else "useLocalCoordinateSustem", 1)
            if node not in T or not local or node in keyed:
                print(f"  turn {T[tid]['name']}: {'keyed by the clips' if node in keyed else 'world space or outside the prefab'}; left out")
                continue
            if simple:
                a = np.array([f["rotationAxis"][k] for k in "xyz"], dtype=np.float64)
                if not np.linalg.norm(a) or not f["speed"]:
                    continue
                # (As a looping curve from 0 to 1, a turn per 1 / speed.)
                turn = {"axis": (a / np.linalg.norm(a)).tolist(), "offset": float(f["minStartingOffset"]), "keys": [[0.0, 0.0, 1.0, 1.0], [1.0, 1.0, 1.0, 1.0]],
                        "turns": float(np.sign(f["speed"])), "duration": 1.0 / abs(f["speed"]), "speed": 1.0, "loop": True}
            else:
                turn = {"axis": [[1.0, 0, 0], [0, 1.0, 0], [0, 0, 1.0]][int(f.get("axis", 1))], "offset": float(f.get("angleOffset", 0.0)),
                        "keys": [[k["time"], k["value"], k["inSlope"], k["outSlope"]] for k in f["curve"]["m_Curve"]],
                        "turns": float(f["rotationsPerDuration"]), "duration": float(f["duration"]), "speed": float(f.get("speedMultiplier", 1.0)), "loop": bool(f.get("loop"))}
            own = {node}
            for k in order:
                if T[k]["parent"] in own:
                    own.add(k)
            turning.append({"tid": node, "tids": own, "turn": turn})
    if not inner and os.path.exists(os.path.join(OUT, "inner.json")):  # (an earlier export's)
        os.remove(os.path.join(OUT, "inner.json"))
    if INNER_ONLY and not inner and not turning:
        return

    # Renderers (active subtree), mesh data, parts.
    renderers = []
    if RIG:
        import export_boss_rig
        groups = set(export_boss_rig.overlays(T, af).values())
        switched = export_boss_rig.switched(T, by_hash, clips) | groups
        # (The overlay groups' own Animators and turning nodes are the rig's: they start as a group is switched on.)
        # (So is one whose clip moves a material, wherever it is: Bloonarius' FogLayer, _CloudBrightness; it starts as its own node comes on.)
        # (And every clip player: Lych's chain with its censer, the elite Phayze's floating fins. Apart, they hung from the body's baked idle clip
        # instead of the pose it is in, ran on the map's clock, and the censer's smoke came from a chain at rest: real vq5_Lych 2970 to 3030.)
        rig_inner = [p for p in inner if "obj" in p and (p.get("script") or export_boss_rig.under(T, p["tid"], groups) or any(x[2] in (23, 137) and not x[3] for x in p["clip"].generic_layout))]
        # (An Animator of several layers inside the model, the Diamondback's own in its death effect: every layer's default state, from the
        # start; nothing sets its triggers there.)
        for p in [p for p in inner if "obj" in p and not any(p is x for x in rig_inner)]:
            an = next(o for c in T[p["tid"]]["go"]["m_Component"] if (o := af.objects.get(c["component"]["m_PathID"])) is not None and o.type.name == "Animator")
            _, layers, objs = export_boss_rig.controller(em.resolve(af, an.read_typetree()["m_Controller"]))
            if len(layers) < 2:
                continue
            for la in layers:
                state = la["states"][la["entry"]] if la["states"] else None
                if state and state["clip"] is not None and objs[state["clip"]] is not None:
                    o = objs[state["clip"]]
                    rig_inner.append({**p, "clip": _clips.get(o, Clip), "obj": o, "speed": float(state["speed"])})
            switched |= export_boss_rig.switched(T, p["by_hash"], [x["clip"] for x in rig_inner if x["tid"] == p["tid"]])
            inner = [x for x in inner if x is not p]
        inner = [p for p in inner if not any(p is x for x in rig_inner)]
        if not inner and os.path.exists(os.path.join(OUT, "inner.json")):
            os.remove(os.path.join(OUT, "inner.json"))
        turning = [t for t in turning if not export_boss_rig.under(T, t["tid"], groups)]
    for tid in order:
        n = T[tid]
        t = tid
        active = True
        while t is not None:
            if not T[t]["active"]:
                active = False
                break
            t = T[t]["parent"]
        # RRBTD6_ANIM_ONLY=<name>: just that renderer, active or not (the Sun Temple head the
        # TrueSunGodBase prefab keeps switched off but still animates).
        only = os.environ.get("RRBTD6_ANIM_ONLY")
        if only:
            active = n["name"] == only
        if RIG and not active:
            active = export_boss_rig.can_show(T, tid, switched)
        if not active:
            continue
        for kind in ("SkinnedMeshRenderer", "MeshRenderer"):
            r_obj = comp(n["go"], kind)
            if r_obj is None:
                continue
            r = r_obj.read_typetree()
            if not r.get("m_Enabled", 1):
                continue
            if kind == "SkinnedMeshRenderer":
                mesh_obj = em.resolve(af, r["m_Mesh"])
            else:
                mf = comp(n["go"], "MeshFilter")
                mesh_obj = em.mesh_object(af, mf.read_typetree()["m_Mesh"]) if mf else None
            if mesh_obj is None:
                continue
            mesh = mesh_obj.read()
            h = MeshHandler(mesh)
            h.process()
            v = np.array(h.m_Vertices, dtype=np.float64).reshape(-1, 3)
            # Some meshes store 4-component normals (BadFortifiedDamageState3D1).
            nrm = np.array(h.m_Normals, dtype=np.float64).reshape(len(v), -1)[:, :3] if h.m_Normals else np.zeros_like(v)
            uv = np.array(h.m_UV0, dtype=np.float64).reshape(-1, 2) if h.m_UV0 else np.zeros((len(v), 2))
            col = unorm_colors(mesh, np.array(h.m_Colors, dtype=np.float64).reshape(len(v), 4)) if h.m_Colors else None
            skin = None
            bones = r.get("m_Bones") or []
            if kind == "SkinnedMeshRenderer" and bones and len(bones) < len(mesh.m_BindPose):
                # Fewer bones than bind poses (MasquedMacaqueBerserkLVL20's LVL3_Cape: 12 of 15, its
                # vertices name bones 12-14): Unity logs "Bones do not match bindpose" and doesn't
                # draw the renderer. INFERRED from Unity's skinning check, not seen in game.
                continue
            if kind == "SkinnedMeshRenderer" and bones and h.m_BoneWeights:
                bind = [em.mat4(b) for b in mesh.m_BindPose]
                w = np.array(h.m_BoneWeights, dtype=np.float64).reshape(len(v), -1)
                bi = np.array(h.m_BoneIndices, dtype=np.int64).reshape(len(v), -1)
                skin = ([b["m_PathID"] for b in bones], bind, w, bi)
            elif kind == "SkinnedMeshRenderer" and bones:
                # One bone per vertex and no weights channel (Sun Temple base: its top and door
                # joints): each vertex follows its BlendIndices bone fully. UnityPy misreads this
                # 1-wide stream, so it's read from the raw vertex data.
                bi = single_bone_indices(mesh_obj, len(v))
                if bi is not None:
                    skin = ([b["m_PathID"] for b in bones], [em.mat4(b) for b in mesh.m_BindPose],
                            np.ones((len(v), 1)), bi.reshape(-1, 1))
            subs = []
            tris = h.get_triangles()
            # Materials past the submesh count draw the last submesh again (Unity): the MOAB-class
            # bloons' <name>_stencil and <name>_outline passes.
            extra = r["m_Materials"][len(tris):]
            r_mats = []
            for si, (sub, mref) in enumerate(zip(tris, r["m_Materials"])):
                mat_obj = em.resolve(af, mref)
                if mat_obj is None or mat_obj.type.name != "Material":
                    continue
                mt = mat_obj.read_typetree()
                props = mt["m_SavedProperties"]
                floats = dict(props.get("m_Floats", []))
                cols = dict(props.get("m_Colors", []))
                oc = cols.get("_OutlineColor", {"r": 0, "g": 0, "b": 0, "a": 0})
                # Baked "Flat_" meshes (BAKED_MESHES keyword, no _Outline property) carry the outline
                # per vertex: rgb = the source material's _OutlineColor, a = 1 if it had an outline.
                keywords = set(mt.get("m_ValidKeywords") or []) | set((mt.get("m_ShaderKeywords") or "").split())
                baked = "_Outline" not in floats and col is not None
                shader = em.shader_name(mat_obj, mt)
                if shader is not None:
                    # Outlines are the URP "Tower Outlines" RenderObjects feature (globalgamemanagers:
                    # every layer, LightMode "Outline", no override material), and only
                    # NinjaKiwi/SimpleUnlitOutline has such a pass: LitMonkey, 3DMoab, the Shader
                    # Graphs (the "...NoOutline" materials among them) draw none, whatever _Outline
                    # they carry. Its keyword-free variant (DXBC) pushes out by 0.7 x vertex colour
                    # alpha x _OutlineColor.a and fills with _OutlineColor.rgb (a mesh without
                    # colours reads white: alpha 1); the BAKED_MESHES one by the same alpha with the
                    # vertex rgb. _Outline isn't a property of the shader (no pass reads it).
                    if shader == "BTD6/ChameleonShader":
                        # The Chameleon pet's own outline: its ExtraPrePass (DXBC; ZWrite Off, Cull Back,
                        # drawn before the body) pushes each vertex out along its object-space normal
                        # by _OutlineColor.a x 0.0016 and fills it with _OutlineColor.rgb.
                        baked = "hull"
                    elif shader != "NinjaKiwi/SimpleUnlitOutline":
                        baked = "none"
                    elif "BAKED_MESHES" in keywords:
                        baked = True
                    else:
                        baked = "vertex"
                for xref in extra if si == len(tris) - 1 else []:
                    xo = em.resolve(af, xref)
                    if xo is None or xo.type.name != "Material":
                        continue
                    xt = xo.read_typetree()
                    if em.shader_name(xo, xt) == "NinjaKiwi/BTD6/3DMoabOutline":
                        # NinjaKiwi/BTD6/3DMoabOutline (DXBC; queue Geometry+1, stencil NotEqual against
                        # the _stencil pass, so only the silhouette shows): each vertex out in the view
                        # plane by _OutlineThickness (no 0.7 factor), filled with _OutlineColor.rgb.
                        xp = xt["m_SavedProperties"]
                        oc = dict(xp.get("m_Colors", [])).get("_OutlineColor", oc)
                        floats = {**floats, "_Outline": dict(xp.get("m_Floats", [])).get("_OutlineThickness", 0.0) / 0.7}
                        baked = False
                grey = shader == "NinjaKiwi/BTD6/3DMoabDesaturate"
                subs.append((np.array(sub, dtype=np.uint32).reshape(-1), desaturated(mat_obj, mt) if grey else em.export_texture(mat_obj), mt["m_Name"],
                             floats.get("_Outline", 0.0), [oc["r"], oc["g"], oc["b"], oc["a"]], baked,
                             {**translated(mat_obj, mt), **em.shader_cull(mat_obj, mt), **({"desaturated": True} if grey else {})}))
                r_mats.append((tid, si, mat_obj))
            # The renderer's object space (unity_ObjectToWorld): a skinned mesh's root bone, else its own.
            root_bone = (r.get("m_RootBone") or {}).get("m_PathID", 0) if kind == "SkinnedMeshRenderer" else 0
            renderers.append({"tid": tid, "name": n["name"], "v": v, "n": nrm, "uv": uv, "skin": skin, "subs": subs,
                              "col": col, "object": root_bone if root_bone in T else tid, "mats": r_mats})

    for r in renderers:
        r["vh"] = np.c_[r["v"], np.ones(len(r["v"]))]
        r["nh"] = np.c_[r["n"], np.zeros(len(r["n"]))]

    def pose_vertices(W, r):
        vh, nh = r["vh"], r["nh"]
        if r["skin"] is not None:
            bones, bind, w, bi = r["skin"]
            mats = np.stack([(W[b] if b in W else np.eye(4)) @ (bind[i] if i < len(bind) else np.eye(4))
                             for i, b in enumerate(bones)])
            pos = np.zeros((len(vh), 4))
            nor = np.zeros((len(vh), 4))
            for k in range(w.shape[1]):
                ms = mats[bi[:, k]]
                pos += w[:, k:k + 1] * np.einsum("nij,nj->ni", ms, vh)
                nor += w[:, k:k + 1] * np.einsum("nij,nj->ni", ms, nh)
        else:
            m = W[r["tid"]]
            pos, nor = vh @ m.T, nh @ m.T
        nn = nor[:, :3]
        nn = nn / np.maximum(np.linalg.norm(nn, axis=1, keepdims=True), 1e-9)
        return pos[:, :3], nn

    # Parts: one per (renderer, submesh), vertices remapped to the used set.
    parts, verts, idxs, remaps, vout = [], [], [], [], []
    rig_parts = []  # (RIG) per part: its renderer's node, submesh, material object
    W0 = world_mats_fast(None)
    voff = ioff = 0
    for r in renderers:
        pos, _ = pose_vertices(W0, r)
        rig_parts += r["mats"]
        for ind, tex, mname, outline, ocol, baked, fx in r["subs"]:
            used = np.unique(ind)
            rm = np.zeros(len(r["v"]), dtype=np.uint32)
            rm[used] = np.arange(len(used), dtype=np.uint32)
            verts.append(np.c_[pos[used], r["uv"][used]].astype(np.float32))
            # Per-vertex outline [r, g, b, width]. INFERRED: a baked a = 1 means the width of the
            # monkey body materials it replaced (MonkeyDiffuse _Outline 0.97).
            if baked == "hull":
                # Its world length (the object space's scale) in outline.bin's units (anim.rs: x 0.7
                # world units), on the view plane like the other outlines. INFERRED: the hull's
                # depth (ZWrite Off, drawn first) behaves like the stencil-masked outline.
                m = W0[r["object"]][:3, :3]
                width = 0.0016 * ocol[3] * float(np.mean(np.linalg.norm(m, axis=0))) / 0.7
                vout.append(np.tile(np.array([ocol[0], ocol[1], ocol[2], width], dtype=np.float32), (len(used), 1)))
                outline = width
            elif baked == "none":
                vout.append(np.zeros((len(used), 4), dtype=np.float32))
                outline = 0.0
            elif baked == "vertex":
                a = r["col"][used, 3] if r["col"] is not None else np.ones(len(used))
                vout.append(np.c_[np.tile(ocol[:3], (len(used), 1)), a * ocol[3]].astype(np.float32))
                # The part's width: the widest vertex's (anim.rs reads a 0 as a baked part's).
                outline = float(vout[-1][:, 3].max(initial=0.0))
            elif baked:
                c = r["col"][used] if r["col"] is not None else np.ones((len(used), 4))
                vout.append(np.c_[c[:, :3], c[:, 3] * BAKED_OUTLINE].astype(np.float32))
            else:
                vout.append(np.tile(np.array([ocol[0], ocol[1], ocol[2], outline], dtype=np.float32), (len(used), 1)))
            idxs.append(rm[em.wound(ind, W0[r["tid"]] if r["skin"] is None else None)])
            remaps.append((r, used))
            parts.append({"name": r["name"], "material": mname, "texture": tex, "tint": [[1, 1, 1, 1]],
                          "outline": outline, "outline_color": ocol, **fx,
                          "vcount": int(len(used)), "icount": int(len(ind)), "voff": voff, "ioff": ioff,
                          "skinned": r["skin"] is not None, **({"node": order.index(r["tid"])} if RIG else {}),
                          # (The node its shader's "object space" is: a skinned mesh's root bone.)
                          **({"object": order.index(r["object"])} if RIG and r["object"] != r["tid"] and r["object"] in order else {})})
            voff += len(used)
            ioff += len(ind)

    # The ground shadow: a SpriteRenderer named *RadialShadow* lying flat (MonkeyRadialShadow).
    # Some have two (a Juggernaut: the monkey's round one and the machine's square one): "shadows" has them all, "shadow" the first.
    shadow, shadows = None, []
    for tid in order:
        if "Shadow" not in T[tid]["name"]:
            continue
        # (Nor one under a switched-off node: SilasIceWall keeps an Ezili's totem, off, with its shadow.)
        up = tid
        while up is not None and T[up]["active"]:
            up = T[up]["parent"]
        if up is not None:
            continue
        sr = comp(T[tid]["go"], "SpriteRenderer")
        if sr is None:
            continue
        srt = sr.read_typetree()
        sp_obj = em.resolve(af, srt["m_Sprite"])
        if sp_obj is None or not srt.get("m_Enabled", 1):
            continue
        sp = sp_obj.read()
        file = f"shadow{len(shadows) + 1}.png" if shadows else "shadow.png"
        sp.image.save(os.path.join(OUT, file))
        m = W0[tid]
        scale = float(np.linalg.norm(m[:3, 0]))
        c = srt.get("m_Color", {"a": 1.0})
        shadow = {"size": sp.m_Rect.width / sp.m_PixelsToUnits * scale, "pos": [float(m[0, 3]), float(m[2, 3])],
                  "alpha": c.get("a", 1.0)}
        shadows.append({"file": file, "size": shadow["size"], "size_z": sp.m_Rect.height / sp.m_PixelsToUnits * float(np.linalg.norm(m[:3, 1])),
                        "pos": [float(m[0, 3]), float(m[2, 3]), float(m[1, 3])]})
    shadow = {"size": shadows[0]["size"], "pos": shadows[0]["pos"][:2], "alpha": 1.0} if shadows else None

    # Transforms carrying a ParticleSystem (Apex Plasma Master's SunBeamCore on its weapon joint):
    # their world matrix (prefab-root space, Unity axes) every frame in attach.bin, beside
    # anim.bin's vertex frames, so tier effects follow the joints they hang from.
    def path_of(tid):
        names = []
        while tid is not None:
            names.append(T[tid]["name"])
            tid = T[tid]["parent"]
        return "/".join(reversed(names))
    # RRBTD6_ATTACH_SPRITES=1 (the hero skins' run): the sprites hung on the model too (the lights on SmudgeCatt's staff and cat).
    def hung(tid):
        go = T[tid]["go"]
        return comp(go, "ParticleSystem") is not None or (
            os.environ.get("RRBTD6_ATTACH_SPRITES") == "1" and "Shadow" not in T[tid]["name"] and comp(go, "SpriteRenderer") is not None)
    attach = [tid for tid in order if hung(tid)]
    af_attach = open(os.path.join(OUT, "attach.bin"), "wb") if attach else None

    if RIG:
        rig_clips = clips
        clips = [c for c in clips if c.name.endswith("Idle")][:1] or clips[:1]
    anims = []
    # Skinning slots: each skinned renderer's bones, one transform per rigid renderer.
    # A prefab without meshes keeps the empty anim.bin the runtime already reads.
    vertex_frames = os.environ.get("RRBTD6_VERTEX_ANIMS") == "1" or not remaps
    slot_base, nslot = {}, 0
    for r, used in remaps:
        if id(r) not in slot_base:
            slot_base[id(r)] = nslot
            nslot += len(r["skin"][0]) if r["skin"] is not None else 1
    # A bending part whose shader moves it along the object's own z (unlit/Flag): a skinned mesh's object space is its root bone's, so
    # [slot, z in the mesh's space]; the runtime turns it by the slot's matrix.
    for part, (r, _) in zip(parts, remaps):
        if r["skin"] is None or "_Stiffness" not in ((part.get("props") or {}).get("floats") or {}):
            continue
        if r["object"] in r["skin"][0]:
            at = r["skin"][0].index(r["object"])
            z = np.linalg.inv(np.asarray(r["skin"][1][at])[:3, :3])[:, 2]
            part["wave"] = [slot_base[id(r)] + at, *(float(x) for x in z / np.linalg.norm(z))]
        else:
            print("wave: the root bone is none of the part's bones", part["name"], flush=True)
    frame_mats = []
    # A pet's clips switch whole bodies (the Possum's transformed one): a renderer whose GameObject, or one above it, is off in a clip
    # has its joints' matrices at 0, and so has a particle system's place (particles.rs set_attach). Of the prefabs drawn this way only
    # the Possum has any; the effects' own are export_particles.py's.
    ISACTIVE = 2086281974  # crc32("m_IsActive")
    switch_hashes = {h for c in clips for h, a, ty, *_ in getattr(c, "generic_layout", []) if ty == 1 and a == ISACTIVE and h in by_hash}
    if RIG or not (any(by_hash[h] in {r["tid"] for r, _ in remaps} for h in switch_hashes) and "pets" in os.path.normpath(OUT).split(os.sep)):
        switch_hashes = set()

    def switched_off(c, t):
        """The transforms of the GameObjects off at `t` (one a clip doesn't bind is as the prefab has it)."""
        if not switch_hashes:
            return set()
        values, state = c.values(t), {}
        for h, a, ty, _, ci, _ in c.generic_layout:
            if h in switch_hashes and ty == 1 and a == ISACTIVE:
                state[by_hash[h]] = values[ci] > 0.5
        return {tid for tid, on in state.items() if not on}

    def under(tid, off):
        while tid is not None:
            if tid in off:
                return True
            tid = T[tid]["parent"] if tid in T else None
        return False
    import contextlib
    with (open(os.path.join(OUT, "anim.bin"), "wb") if vertex_frames else contextlib.nullcontext()) as f:
        off = 0
        if INNER_ONLY:
            clips_baked, clips = clips, []
        for c in clips:
            dur = max(c.stop - c.start, 1.0 / FPS)
            if spins and c.stop == c.start:
                # Smallest common loop of the native scripted rotations.
                from fractions import Fraction
                from math import gcd, lcm
                from functools import reduce
                rates = [Fraction(speed).limit_denominator(1000) for _, speed in spins.values() if speed]
                if rates:
                    denominator = lcm(*(r.denominator for r in rates))
                    dur = denominator / reduce(gcd, (abs(int(r * denominator)) for r in rates))
            nframes = max(1, int(round(dur * FPS)) + (0 if c.loop else 1))
            for k in range(nframes):
                t = c.start + k / FPS
                W = world_mats_fast(c.pose(t), t)
                dark = switched_off(c, t)
                if af_attach:
                    for tid in attach:
                        if dark and under(tid, dark):
                            af_attach.write(np.zeros((3, 4), dtype=np.float32).tobytes())
                            continue
                        af_attach.write(np.asarray(W[tid], dtype=np.float32)[:3, :4].tobytes())
                if not vertex_frames:
                    mats = np.zeros((nslot, 3, 4), dtype=np.float64)
                    for r, used in remaps:
                        b0 = slot_base[id(r)]
                        if dark and under(r["tid"], dark):
                            continue
                        if r["skin"] is None:
                            mats[b0] = W[r["tid"]][:3, :4]
                        else:
                            bones, bind = r["skin"][0], r["skin"][1]
                            for i, bone in enumerate(bones):
                                mats[b0 + i] = ((W[bone] if bone in W else np.eye(4)) @ (bind[i] if i < len(bind) else np.eye(4)))[:3, :4]
                    frame_mats.append(mats)
                    continue
                cache = {}
                for r, used in remaps:
                    key = id(r)
                    if key not in cache:
                        cache[key] = pose_vertices(W, r)
                    pos, nor = cache[key]
                    f.write(np.c_[pos[used], nor[used]].astype(np.float32).tobytes())
            anims.append({"name": c.name, "frames": nframes, "fps": FPS, "loop": c.loop,
                          "duration": dur, "events": c.events, "offset": off})
            # (A clip that moves nothing leaves the pose as it was: the Mega Massive Munitions Factory's Ability2.)
            # (Nor one made for another rig, whose paths name nothing here: Lifeguard Brickell's AttackIdle, real
            # skin_AdmiralBrickell_LifeguardBrickell_l20 120 and 325: the last frame of Upgrade, then of Attack.)
            if type(c) is Clip and not any(b["path"] in by_hash for b in c.bindings):
                anims[-1]["empty"] = True
            if getattr(c, "role", None):
                anims[-1]["role"] = c.role
                if getattr(c, "weight", None) is not None:
                    anims[-1]["weight"] = c.weight
            off += nframes
            print(f"  clip {c.name}: {nframes} frames, loop={c.loop}, events={c.events}")

    if RIG and animator:  # (Dreadbloon's rocks and Lych's tombstones have none)
        slots = []
        for r, _ in remaps:
            if slot_base[id(r)] == len(slots):
                slots += [(r["tid"], np.eye(4))] if r["skin"] is None else [(b, r["skin"][1][i] if i < len(r["skin"][1]) else np.eye(4)) for i, b in enumerate(r["skin"][0])]
        def describe(m):
            mt = m.read_typetree()
            return {"texture": em.export_texture(m), "material": mt["m_Name"], **translated(m, mt)}
        export_boss_rig.write(OUT, af, T, order, a_tid, by_hash, rig_clips, animator[1], slots, parts, describe, rig_parts, rig_inner)
    if af_attach:
        af_attach.close()
    write_inner(inner, clips_baked if INNER_ONLY else clips, remaps, parts, world_mats_fast, T, order, [(tid, path_of(tid)) for tid in attach])
    if INNER_ONLY:
        write_turns(turning, clips_baked, remaps, world_mats_fast, T, parent_world)
        return
    quant = None
    if not vertex_frames:
        import skin_anims
        K = max([r["skin"][2].shape[1] for r, _ in remaps if r["skin"] is not None] or [1])
        rows = []
        for r, used in remaps:
            b0 = slot_base[id(r)]
            idx = np.zeros((len(used), K), dtype=np.uint16)
            wts = np.zeros((len(used), K), dtype=np.float32)
            if r["skin"] is None:
                idx[:, 0], wts[:, 0] = b0, 1
            else:
                w, bi = r["skin"][2], r["skin"][3]
                idx[:, :w.shape[1]], wts[:, :w.shape[1]] = bi[used] + b0, w[used]
            rows.append((r["v"][used], r["n"][used], idx, wts))
        v = np.concatenate([x[0] for x in rows]).astype(np.float32).reshape(-1, 3)
        nrm = np.concatenate([x[1] for x in rows]).astype(np.float32).reshape(-1, 3)
        idx = np.concatenate([x[2] for x in rows]).reshape(-1, K)
        wts = np.concatenate([x[3] for x in rows]).reshape(-1, K)
        exact = np.stack(frame_mats) if frame_mats else np.zeros((0, nslot, 3, 4))
        mats = exact.astype(np.float32)
        # Large matrices can lose more than rounding to the frames' 16-bit grid in f32; such a
        # model keeps baked vertex frames (anim.bin, compacted afterwards) instead.
        lo, hi, worst = skin_anims.check(v, nrm, idx, wts, mats, exact)
        if worst > 1.5:
            print(f"  skinning in f32 is {worst:.1f} grid steps off; storing vertex frames", flush=True)
            with open(os.path.join(OUT, "anim.bin"), "wb") as f:
                for _, p, q in skin_anims.poses(v, nrm, idx, wts, exact, dtype=np.float64):
                    f.write(np.c_[p, q].astype(np.float32).tobytes())
            Path(OUT, "skin.bin").unlink(missing_ok=True)
        else:
            skin_anims.write(OUT, v, nrm, idx, wts, mats)
            quant = {"min": lo.tolist(), "max": hi.tolist()}
        for stale in ("anim.bin.z", "anim.bin.dz", "anim_q.bin", "anim_q.bin.z", "anim_q.bin.dz", "anim_q.bin.wz") + (("anim.bin",) if quant else ()):
            Path(OUT, stale).unlink(missing_ok=True)
    with open(os.path.join(OUT, "verts.bin"), "wb") as f:
        for x in verts:
            f.write(x.tobytes())
    with open(os.path.join(OUT, "idx.bin"), "wb") as f:
        for x in idxs:
            f.write(x.astype(np.uint32).tobytes())
    with open(os.path.join(OUT, "outline.bin"), "wb") as f:
        for x in vout:
            f.write(x.tobytes())
    meta = {"parts": parts, "anims": anims, "vertex_count": voff, "shadow": shadow, "shadows": shadows,
            # outline.bin follows the outline pass (only SimpleUnlitOutline's; its vertex colour
            # rule), not _Outline (export_trophy_changes.export_pets re-exports pets made before).
            "vertex_outline": True,
            "at_origin": 2, **({"root_unscaled": True} if ROOT_UNSCALED else {}),  # 2: with Unity's built-in meshes (export_model.mesh_object)
            # attach.bin: per frame (the clips' frame order), per path, a 3 x 4 row-major f32 matrix.
            "attach": [path_of(tid) for tid in attach]}
    if switch_hashes:
        meta["switched"] = len(switch_hashes)
    if quant is not None:
        meta["quant"] = quant
    if timeline is not None:
        meta["timeline"] = timeline
    with open(os.path.join(OUT, "meta.json.pending"), "w") as f:  # (meta.json marks a finished model)
        json.dump(meta, f, indent=1)
    os.replace(os.path.join(OUT, "meta.json.pending"), os.path.join(OUT, "meta.json"))
    print(f"{len(parts)} parts, {voff} verts; {sum(a['frames'] for a in anims)} frames")


if __name__ == "__main__":
    main()
