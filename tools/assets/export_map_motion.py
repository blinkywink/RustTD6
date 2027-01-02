"""Map props' idle animation: what each scene Animator plays from the start, for the renderer
(renderer/src/map_motion.rs) to move the map's own model parts.

    tools/.venv/Scripts/python.exe -I tools/assets/export_map_motion.py <game install> [map key ...]

Writes local_extracted/models/map_<key>/motion.json (none when nothing moves):
    [{rig: {nodes, parent, start, stop, looped, speed}, parts, random_start, speed_range}]
the same format as the home world's vegetation.json (export_home_vegetation.py, home_world.rs):
nodes are the animated GameObject's whole subtree (path, parent index, local TRS, rest world matrix,
channels: the clip's own cubic curves per transform attribute, 1 position 2 rotation 3 scale 4
euler); parts are the skinned meshes whose bones are all in it (rest vertices, weights, bone
indices, bind poses, slot: its first model part among those at its path), checked against the
exported map model's rest pose. A rigid part moves with its own node.

Which clip: a PlayableAnimatorSimple (dontPlayOnInit 0) plays its animationClip at playbackSpeed
(randomStartTime, randomizeSpeed); otherwise an enabled Animator plays its controller's layer 0
default state (an AnimatorOverrideController's override of it) at the state's speed. Besides the
transform curves (attributes 1-4), a node's channels carry the clip's GameObject m_IsActive (5),
Renderer m_Enabled (6: MeshRenderer, SkinnedMeshRenderer, SpriteRenderer) and material property
curves (7, with "prop" the property name and "comp" 0-3 a colour component, -1 a float; Unity binds
them by crc32(name) & 0x0FFFFFFF with the component in the top 4 bits, 4-7 r g b a, 8 a float; a
SpriteRenderer's m_Color is "prop" "m_Color"). A BoxCollider's m_Enabled (8: what a tap can hit) goes on
the rig's first node, "prop" the box's scene path. PPtr curves (material / sprite swaps) are left. Covered Garden's
pond fish and lily pads, every map's swaying trees and bushes. An Animator whose controller has more
than one state also gets "controller" (controller() below: states, transitions, params and each
clip's channels per node), its rig exported even when the default state stands still, for the
triggered clips (map_motion.rs Driver). An object a script of the game moves (CustomRotationSimple,
CustomRotationAnimator, CustomMoveAnimator, CustomScaleAnimator) or whose texture one scrolls (ScrollTexture) has "scripts" on its rig (script_of()),
"node" its index; one no Animator plays under is a rig without a clip. Proprietary data: local use only.
"""
import glob
import json
import os
import sys
import zlib

import numpy as np
import UnityPy
from UnityPy.helpers.MeshHelper import MeshHandler

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mecanim_clip import Clip

GAME = sys.argv[1]
KEYS = sys.argv[2:]
L = "local_extracted"
sys.argv = [sys.argv[0], GAME, os.path.join(L, "models", "_motion_unused"), "scene", "map_"]
import export_model as em  # noqa: E402  (reads sys.argv at import)


M_ISACTIVE = 2086281974  # crc32("m_IsActive"): a GameObject binding's attribute
M_ENABLED = zlib.crc32(b"m_Enabled")
RENDERERS = (23, 137, 212)  # MeshRenderer, SkinnedMeshRenderer, SpriteRenderer
M_COLOR = {2526845255: 0, 4215373228: 1, 2334886179: 2, 304273561: 3}  # SpriteRenderer m_Color.r g b a
PROPS = {}  # crc32(material property name) & 0x0FFFFFFF -> name, for the bundle being exported


def channels_of(clip_tree):
    """{(path hash, key): channel {attribute, curves[, prop, comp]}}, the clip's own curves
    (curve keys [t, a, b, c, d] per component: streamed Hermite segments, dense samples as linear
    segments, constants): transforms (key = attribute 1-4) and the generic ones (module doc)."""
    c = Clip(clip_tree)
    curves = [list(map(list, k)) for k in c.keys[:c.n_streamed]]
    if c.n_dense:
        rate, begin = c.dense_rate, c.dense_begin
        for ch in range(c.n_dense):
            col = c.dense[:, ch]
            keys = []
            for f in range(len(col)):
                slope = float((col[f + 1] - col[f]) * rate) if f + 1 < len(col) else 0.0
                keys.append([begin + f / rate, 0.0, 0.0, slope, float(col[f])])
            curves.append(keys)
    curves += [[[0.0, 0.0, 0.0, 0.0, float(v)]] for v in c.const]
    out = {}
    for path, attr, ci, n in c.pose_layout:
        out[(path, attr)] = {"attribute": attr, "curves": curves[ci:ci + n]}
    for path, attr, tid, pptr, ci, n in c.generic_layout:
        if pptr or ci >= len(curves):
            continue
        if tid == 1 and attr == M_ISACTIVE:
            out[(path, 5)] = {"attribute": 5, "curves": [curves[ci]]}
        elif tid == 65 and attr == M_ENABLED:  # BoxCollider
            out[(path, 8)] = {"attribute": 8, "curves": [curves[ci]]}
        elif tid in RENDERERS and attr == M_ENABLED:
            out[(path, 6)] = {"attribute": 6, "curves": [curves[ci]]}
        elif tid == 212 and attr in M_COLOR:
            out[(path, ("m_Color", M_COLOR[attr]))] = {"attribute": 7, "prop": "m_Color", "comp": M_COLOR[attr], "curves": [curves[ci]]}
        elif tid in RENDERERS and (attr >> 28) in (4, 5, 6, 7, 8) and (attr & 0x0FFFFFFF) in PROPS:
            prop, comp = PROPS[attr & 0x0FFFFFFF], (attr >> 28) - 4 if (attr >> 28) < 8 else -1
            out[(path, (prop, comp))] = {"attribute": 7, "prop": prop, "comp": comp, "curves": [curves[ci]]}
    return c, out


def shows(ch):
    """A generic channel the renderer must apply: a toggle that ever turns off, any material curve."""
    if ch["attribute"] in (5, 6):
        return any(k[4] < 0.5 or abs(k[3]) > 1e-9 for cv in ch["curves"] for k in cv)
    return ch["attribute"] == 7


def controller(ct, sm, clip_objs):
    """An AnimatorController's layer-0 state machine (the same fields as export_map_clips.py's
    controllers, plus the flags the driver needs): params [name, type, default]; states [name,
    clip (index into clip_objs, None without one), speed, write defaults, transitions]; transitions
    {to, exit (normalized exit time, None without one), duration, fixed (duration in seconds, else
    normalized), offset, self (an any-state one may restart its own state), conditions [param,
    mode, threshold]}."""
    names = {h: n for h, n in ct["m_TOS"]}
    values = ct["m_Controller"]["m_DefaultValues"]["data"] if "m_DefaultValues" in ct["m_Controller"] else {}

    def default(v):
        t, i = v["m_Type"], v["m_Index"]
        arr = {1: "m_FloatValues", 3: "m_IntValues", 4: "m_BoolValues", 9: "m_BoolValues"}.get(t)
        try:
            return float(values[arr][i])
        except (KeyError, IndexError, TypeError):
            return 0.0

    def transition(t):
        return {"to": t["m_DestinationState"], "exit": t["m_ExitTime"] if t["m_HasExitTime"] else None,
                "duration": t["m_TransitionDuration"], "fixed": bool(t.get("m_HasFixedDuration", True)),
                "offset": t.get("m_TransitionOffset", 0.0), "self": bool(t.get("m_CanTransitionToSelf", True)),
                "conditions": [[names.get(c["data"]["m_EventID"], str(c["data"]["m_EventID"])), c["data"]["m_ConditionMode"],
                                c["data"]["m_EventThreshold"]] for c in t["m_ConditionConstantArray"]]}
    out = {"default": sm.get("m_DefaultState", 0),
           "params": [[names.get(v["m_ID"], str(v["m_ID"])), v["m_Type"], default(v)]
                      for v in ct["m_Controller"]["m_Values"]["data"]["m_ValueArray"]],
           "states": [], "any": [transition(t["data"]) for t in sm.get("m_AnyStateTransitionConstantArray", [])],
           "clip_objs": []}
    for s, clip in zip(sm["m_StateConstantArray"], clip_objs):
        st = s["data"]
        index = None
        if clip is not None:
            keys = [(c.assets_file.name, c.path_id) for c in out["clip_objs"]]
            k = (clip.assets_file.name, clip.path_id)
            if k not in keys:
                out["clip_objs"].append(clip)
                keys.append(k)
            index = keys.index(k)
        out["states"].append({"name": names.get(st["m_NameID"], str(st["m_NameID"])), "clip": index, "speed": st.get("m_Speed", 1.0),
                              "wd": bool(st.get("m_WriteDefaultValues", True)),
                              "transitions": [transition(t["data"]) for t in st["m_TransitionConstantArray"]]})
    return out


def moves(chs):
    return any(len(k) > 1 or (k and any(abs(x) > 1e-9 for x in k[0][1:4])) for k in chs)


def differs(node, attr, chs):
    """A constant channel that still poses the node away from its scene rest value."""
    v = [k[0][4] for k in chs if k]
    if len(v) != len(chs):
        return False
    if attr == 1:
        return any(abs(a - b) > 1e-4 for a, b in zip(v, node["position"]))
    if attr == 3:
        return any(abs(a - b) > 1e-4 for a, b in zip(v, node["scale"]))
    if attr == 2:
        return abs(sum(a * b for a, b in zip(v, node["rotation"]))) < 0.99999
    return False


def sounds_of(obj, tree):
    """A clip's sound events, [time s, clip names (one at random), volume, chance, group limit]: AnimationAudio.PlayAudioTrack
    (an AudioClip: volume 1, one at a time, VERIFIED-DECOMP 58.2 @0x180515d50), AnimationAudio.PlayAnimationEventAudio
    (@0x180515a30) and AnimationEventHandler.PlaySound (@0x181869940), both an AnimationEventAudio asset."""
    out = []
    for e in tree.get("m_Events") or []:
        if e.get("functionName") not in ("PlayAudioTrack", "PlayAnimationEventAudio", "PlaySound"):
            continue
        target = em.resolve(obj.assets_file, e["objectReferenceParameter"])
        if target is None:
            continue
        if target.type.name == "AudioClip":
            out.append([e["time"], [target.peek_name()], 1.0, 1.0, 1])
        elif target.type.name == "MonoBehaviour":
            a = target.read_typetree()
            clips = [em.resolve(target.assets_file, c) for c in a.get("audioClips") or []]
            if names := [c.peek_name() for c in clips if c is not None]:
                out.append([e["time"], names, a.get("volume", 1.0), a.get("chanceToPlay", 1.0), a.get("groupLimit", 1)])
    return out


def script_of(af, t):
    """A CustomRotationSimple, CustomRotationAnimator, CustomMoveAnimator or CustomScaleAnimator that runs, as
    map_motion.rs's Script (without its node); else None. The game's code is named at export_particles.py's anim_node,
    move_node and spin_node."""
    if not t.get("m_Enabled", 1) or not t.get("isEnabled", 1) or not t.get("isPlaying", 1):
        return None
    if "rotationAxis" in t and "minStartingOffset" in t:
        lo, hi = sorted((t["minStartingOffset"], t["maxStartingOffset"]))
        return {"kind": "spin", "speed": t["speed"], "axis": [t["rotationAxis"][k] for k in "xyz"], "angle": lo, "angle_range": hi - lo,
                "world": not t["useLocalCoordinates"]} if t["speed"] else None
    if "horizontal" in t and "flipUVX" in t and "rate" in t:
        # ScrollTexture (Start @0x18182d210, Update @0x18182d220): the material's _ScrollX or _ScrollY, from min on, back to min past max.
        return {"kind": "scroll", "speed": t["rate"], "range": [t["min"], t["max"]], "scroll": [int(not t["horizontal"]), int(t["flipUVX"]), int(t["flipUVY"])]}
    if "curve" not in t or "speedMultiplier" not in t:
        return None
    keys = [[k["time"], k["value"], k["inSlope"], k["outSlope"]] for k in t["curve"]["m_Curve"]]
    out = {"curve": [[a if abs(a) < 1e30 else 0.0 for a in row] for row in keys], "duration": t["duration"], "speed": t["speedMultiplier"],
           "loop": bool(t["loop"])}
    if "rotationsPerDuration" in t:
        return dict(out, kind="turn", rotations=t["rotationsPerDuration"], angle=t.get("angleOffset", 0.0), axis=[[1, 0, 0], [0, 1, 0], [0, 0, 1]][t.get("axis", 0)],
                    world=not t.get("useLocalCoordinateSustem", 1), angle_range=360.0 if t.get("randomizeAngle") else 0.0,
                    speed_range=[t["randomSpeedMultiplierRange"][k] for k in ("min", "max")] if t.get("randomizeSpeed") else None)
    if "startOffset" in t and "endOffset" in t:
        return dict(out, kind="move", start=[t["startOffset"][k] for k in "xyz"], end=[t["endOffset"][k] for k in "xyz"])
    s = em.resolve(af, t["m_Script"])
    return dict(out, kind="scale") if s is not None and s.read_typetree()["m_ClassName"] == "CustomScaleAnimator" else None


def main():
    keys = KEYS or sorted(d[4:] for d in os.listdir(os.path.join(L, "models")) if d.startswith("map_"))
    for key in keys:
        out_dir = os.path.join(L, "models", f"map_{key}")
        bundles = glob.glob(os.path.join(em.AA, f"map_{key}_scenes_all_*.bundle"))
        if not bundles or not os.path.exists(os.path.join(out_dir, "meta.json")):
            continue
        env = UnityPy.load(bundles[0])
        em._envs.clear()
        em._envs[os.path.basename(bundles[0])] = env
        try:
            export(key, env, out_dir)
        except Exception as e:
            print(key, "failed:", type(e).__name__, e, flush=True)
        em._envs.clear()
        del env


def export(key, env, out_dir, prefab=None):
    """`prefab`: (the objects of one prefab, its materials) instead of a map's scene; what is
    inactive in it is exported too and its nodes say so ("inactive"), as a clip can show it
    (export_boss_worlds.py)."""
    objs = prefab[0] if prefab else [o for o in env.objects if not o.assets_file.name.endswith(".sharedAssets")]
    if not objs:
        return
    PROPS.clear()
    for o in prefab[1] if prefab else env.objects:
        if o.type.name == "Material":
            try:
                sp = o.read_typetree()["m_SavedProperties"]
            except Exception:
                continue
            for sec in ("m_Colors", "m_Floats"):
                for n, _ in sp.get(sec, []):
                    PROPS[zlib.crc32(n.encode()) & 0x0FFFFFFF] = n
    tree = {}

    def tt(o):
        if o.path_id not in tree:
            tree[o.path_id] = o.read_typetree()
        return tree[o.path_id]

    af = objs[0].assets_file
    transforms = {o.path_id: o for o in objs if o.type.name in ("Transform", "RectTransform")}
    go_tr = {}
    for pid, o in transforms.items():
        go_tr[tt(o)["m_GameObject"]["m_PathID"]] = pid
    gos = {o.path_id: o for o in objs if o.type.name == "GameObject"}

    def name(tid):
        return tt(gos[tt(transforms[tid])["m_GameObject"]["m_PathID"]])["m_Name"]

    # (And Three Mines Around's miners, shown while an ore vein is mined: map.json's start_anims.)
    sold = em.sold_roots(env) | em.created_roots(env, (em.STARTED,)) | em.switched_roots(env) if not prefab else set()
    em.ANIMATED_ROOTS.clear()
    if not prefab:
        em.POSED.clear()
        em.ANIMATED_ROOTS.update(em.animated_roots(env, em.resolve) - sold)
        em.POSED.update(em.rect_places(env))
    # HolidaySkin objects (export_model.EVENTS): shown by a Map Decorations setting, so exported
    # when any setting shows them (their model parts carry "events").
    em.EVENTS.clear()
    if not prefab:
        em.EVENTS.update(em.event_rules(env))

    def event_active(tid, active):
        if prefab:
            return True
        ev = em.event_visibility(af, tid) if em.EVENTS else None
        return active if ev is None else bool(ev)

    def sold_root(tid):
        """The sold-animation root (export_model.SOLD_ROOTS: a removeable's inactive
        PlayAnimationOnRemoveableSold.animationPrefab) at or above transform `tid`, when every
        object above it is active: (its transform id, its path); else None."""
        while tid:
            t = tt(transforms[tid])
            g = t["m_GameObject"]["m_PathID"]
            if (af.name, g) in sold:
                path, active = info(t["m_Father"]["m_PathID"]) if t["m_Father"]["m_PathID"] else ("", True)
                return (tid, info(tid)[0]) if active else None
            tid = t["m_Father"]["m_PathID"]
        return None

    def info(tid):
        # (Off only until an Animator switches it on: active, and its rig says when.)
        names, active, first = [], True, tid
        while tid:
            t = tt(transforms[tid])
            g = tt(gos[t["m_GameObject"]["m_PathID"]])
            names.append(g["m_Name"])
            active &= bool(g["m_IsActive"])
            tid = t["m_Father"]["m_PathID"]
        return "/".join(reversed(names)), active or em.hidden_by_animator(af, first)

    # What plays: (GameObject, clip object, speed, random start, speed range).
    plays = {}
    controllers = {}
    avatars = set()  # GameObjects whose Animator has an avatar
    turned = []  # RotateObjectOnClick's objects (map_props.rs Turns)
    for o in objs:
        if o.type.name != "MonoBehaviour":
            continue
        try:
            s = tt(o)
        except Exception:
            continue
        if {"activationLockTime", "axis", "angle", "curve"} <= s.keys():
            turned.append(info(go_tr[s["m_GameObject"]["m_PathID"]])[0])
        if "dontPlayOnInit" not in s or "animationClip" not in s or s["dontPlayOnInit"] or not s.get("m_Enabled", 1):
            continue
        clip = em.resolve(o.assets_file, s["animationClip"])
        if clip is None:
            continue
        rng = [s["randomSpeedRange"][k] for k in ("min", "max")] if s.get("randomizeSpeed") else None
        plays[s["m_GameObject"]["m_PathID"]] = (clip, s.get("playbackSpeed", 1.0), bool(s.get("randomStartTime")), rng)
    for o in objs:
        if o.type.name != "Animator":
            continue
        a = tt(o)
        g = a["m_GameObject"]["m_PathID"]
        if a["m_Avatar"]["m_PathID"]:
            avatars.add(g)
        if g in plays or not a.get("m_Enabled", 1):
            continue
        ctl = em.resolve(o.assets_file, a["m_Controller"])
        if ctl is None:
            continue
        over = {}
        ct = ctl.read_typetree()
        if ctl.type.name == "AnimatorOverrideController":
            over = {(x["m_OriginalClip"]["m_FileID"], x["m_OriginalClip"]["m_PathID"]): x["m_OverrideClip"] for x in ct["m_Clips"] if x["m_OverrideClip"]["m_PathID"]}
            owner = ctl
            ctl = em.resolve(ctl.assets_file, ct["m_Controller"])
            if ctl is None:
                continue
            ct = ctl.read_typetree()
        else:
            owner = None
        sms = ct["m_Controller"]["m_StateMachineArray"]
        if not sms:
            continue
        sm = sms[0]["data"]
        states = sm["m_StateConstantArray"]
        d = sm.get("m_DefaultState", 0)
        if d >= len(states):
            continue

        def state_clip(st):
            """The state's one clip object (an override's), or None (no motion, or a blend tree)."""
            bt = st.get("m_BlendTreeConstantArray") or []
            nodes = bt[0]["data"]["m_NodeArray"] if bt else []
            if len(nodes) != 1:
                return None
            ci = nodes[0]["data"]["m_ClipID"]
            if ci >= len(ct["m_AnimationClips"]):
                return None
            pp = ct["m_AnimationClips"][ci]
            clip = None
            if owner is not None:
                # The override's original clip PPtr is relative to the override controller's file.
                for (fid, pid), ov in over.items():
                    orig = em.resolve(owner.assets_file, {"m_FileID": fid, "m_PathID": pid})
                    base = em.resolve(ctl.assets_file, pp)
                    if orig is not None and base is not None and orig.path_id == base.path_id:
                        clip = em.resolve(owner.assets_file, ov)
            return clip or em.resolve(ctl.assets_file, pp)
        st = states[d]["data"]
        clip = state_clip(st)
        # The controller's state machine (layer 0), for triggered clips (map_motion.rs Driver:
        # PlayAnimationAction / PlayAnimationOnClick call Animator.SetTrigger).
        # "layers": the override layers over it (P-MAPLAYERS: Polyphemus' force field, Tinkerton's three robots' ways, Hedge's
        # butterflies, Encrypted's creature, Dark Dungeons' slime).
        over_it = [sms[la["m_StateMachineIndex"]]["data"] for la in (x["data"] for x in ct["m_Controller"]["m_LayerArray"][1:])
                   if la["m_DefaultWeight"] == 1.0 and la.get("(int&)m_LayerBlendingMode", 0) == 0 and la["m_StateMachineIndex"] > 0]
        over_it = [s for s in over_it if s["m_StateConstantArray"]]
        if len(states) > 1 or sm.get("m_AnyStateTransitionConstantArray") or over_it:
            controllers[g] = controller(ct, sm, [state_clip(s["data"]) for s in states])
            controllers[g]["layers"] = [controller(ct, s, [state_clip(x["data"]) for x in s["m_StateConstantArray"]]) for s in over_it]
        if clip is not None or g in controllers:
            plays[g] = (clip, st.get("m_Speed", 1.0), False, None)

    smrs = [o for o in objs if o.type.name == "SkinnedMeshRenderer"]
    meta = json.load(open(os.path.join(out_dir, "meta.json")))
    static = np.fromfile(os.path.join(out_dir, "verts.bin"), dtype="<f4").reshape(-1, 5)
    # Model parts (render3d: a meta part split in 4998-index chunks) at each scene path, in order:
    # a skinned part names its first chunk's position among them ("slot"), as several renderers
    # can share one path (Cargo's two MerchantYellowFlag, X Factor's BunchTree 1s) and play in
    # different clips.
    by_path, slots = {}, {}
    for i, p in enumerate(meta["parts"]):
        mine = by_path.setdefault(p.get("path"), [])
        base = sum((q["icount"] + 4997) // 4998 for q in mine)
        mine.append(p)
        slots[i] = base
        p["index"] = i
    def subtree(tid, path):
        """The nodes under transform `tid`, itself first: (nodes, {transform id: index}, {path hash: index})."""
        nodes, ids, hashes = [], {}, {}
        stack = [(tid, None)]
        while stack:
            t_id, parent = stack.pop()
            t = tt(transforms[t_id])
            p, _ = info(t_id)
            index = len(nodes)
            ids[t_id] = index
            hashes[zlib.crc32(p[len(path):].lstrip("/").encode())] = index
            place = em.posed(af, t_id)
            at = place[:3, 3].tolist() if place is not None else [t["m_LocalPosition"][a] for a in "xyz"]
            nodes.append({"path": p, "parent": parent, "position": at,
                          "rotation": [t["m_LocalRotation"][a] for a in "xyzw"], "scale": [t["m_LocalScale"][a] for a in "xyz"],
                          "rest": em.world_matrix(af, t_id).T.flatten().tolist(), "channels": [], "tid": t_id})
            if prefab and not tt(gos[t["m_GameObject"]["m_PathID"]])["m_IsActive"]:
                nodes[-1]["inactive"] = True
            if (af.name, t["m_GameObject"]["m_PathID"]) in em.ANIMATED_ROOTS:
                nodes[-1]["inactive"] = True
            stack.extend((c["m_PathID"], index) for c in reversed(t["m_Children"]) if c["m_PathID"] in transforms)
        return nodes, ids, hashes

    taken, meshes = set(), {}
    # The rigs: each playing GameObject's subtree with the clip's channels.
    rigs = []
    for g, (clip_obj, speed, rand, rng) in plays.items():
        tid = go_tr.get(g)
        if tid is None:
            continue
        path, active = info(tid)
        active = event_active(tid, active)
        # (Inactive in the scene but shown by a removeable's sale: exported "inactive".)
        under_sold = sold_root(tid) if not active else None
        if not active and under_sold is None:
            continue
        clip, chans = channels_of(clip_obj.read_typetree()) if clip_obj is not None else (None, {})
        nodes, ids, hashes = subtree(tid, path)
        # An Animator above its model: its avatar's skeleton is found further down, and the clips' paths start there
        # (Resort's umbrellas, recording prop_1_resort).
        bound_by = set(h for h, _ in chans) | {h for m in ([controllers[g], *controllers[g]["layers"]] if g in controllers else [])
                                               for obj in m["clip_objs"] for h, _ in channels_of(obj.read_typetree())[1]}
        if g in avatars and bound_by and not bound_by & hashes.keys():
            for base in sorted({n["path"] for n in nodes[1:]}, key=lambda p: p.count("/")):
                below = {zlib.crc32(n["path"][len(base) + 1:].encode()): i for i, n in enumerate(nodes) if n["path"].startswith(base + "/")}
                if bound_by & below.keys():
                    print("  from its avatar's root:", path, "->", base[len(path) + 1:], len(bound_by & below.keys()), "of", len(bound_by), flush=True)
                    hashes = below
                    break
        animated = False
        # Every transform channel the clip binds in the subtree (Unity writes constant ones too).
        for (h, _), ch in chans.items():
            if h in hashes:
                node = nodes[hashes[h]]
                if ch["attribute"] == 8:
                    nodes[0]["channels"].append({**ch, "prop": node["path"], "comp": -1})
                    continue
                node["channels"].append(dict(ch))
                attr, cs = ch["attribute"], ch["curves"]
                animated |= shows(ch) if attr > 4 else (moves(cs) or differs(node, attr, cs))
        # The controller's other clips: per clip, the channels it binds per transform id.
        ctrl, extra = controllers.get(g), []
        for machine in [ctrl, *ctrl["layers"]] if ctrl is not None else []:
            for obj in machine["clip_objs"]:
                clip_tree = obj.read_typetree()
                c2, ch2 = channels_of(clip_tree)
                bound = {}
                for (h, _), ch in ch2.items():
                    if h in hashes:
                        node = nodes[hashes[h]]
                        if ch["attribute"] == 8:
                            bound.setdefault(nodes[0]["tid"], []).append({**ch, "prop": node["path"], "comp": -1})
                            continue
                        bound.setdefault(node["tid"], []).append(dict(ch))
                        attr, cs = ch["attribute"], ch["curves"]
                        animated |= shows(ch) if attr > 4 else (moves(cs) or differs(node, attr, cs))
                extra.append((c2, bound, sounds_of(obj, clip_tree)))
        if animated:
            rigs.append({"tid": tid, "path": path, "nodes": nodes, "ids": ids, "clip": clip, "speed": speed, "rand": rand, "rng": rng,
                         "ctrl": ctrl, "extra": extra, "sold": under_sold})
    # What a script moves (Town Centre's windmill, Cargo's boats, every map's flowers and hedge leaves): on the rig
    # that has the node already, else on one of its own.
    scripts = {}
    for o in objs if not prefab else ():
        if o.type.name != "MonoBehaviour":
            continue
        try:
            t = tt(o)
            sc = script_of(o.assets_file, t)
        except Exception:
            continue
        tid = sc and go_tr.get((t.get("target") or t["m_GameObject"])["m_PathID"], go_tr.get(t["m_GameObject"]["m_PathID"]))
        if tid:
            scripts.setdefault(tid, []).append(sc)
    for tid in sorted(scripts, key=lambda t: info(t)[0].count("/")):
        if any(tid in q["ids"] for q in rigs):
            continue
        path, active = info(tid)
        # (One without a part of the model: an effect's, export_particles.py moves it.)
        if not event_active(tid, active) or not any(p and (p + "/").startswith(path + "/") for p in by_path):
            continue
        nodes, ids, _ = subtree(tid, path)
        rigs.append({"tid": tid, "path": path, "nodes": nodes, "ids": ids, "clip": None, "speed": 1.0, "rand": False, "rng": None,
                     "ctrl": None, "extra": [], "sold": None})
    # Nested rigs (Trickytracks' grass: an AnimLayer Animator above each Grass@Wave one; Tinkerton's
    # orange tree inside its clickable group): each transform belongs to its innermost rig, which
    # poses it on the world of its enclosing rig's node ("within": [rig, node]). The enclosing
    # clip's channels on the inner subtree move to the inner rig where it doesn't bind them; an enclosing
    # controller goes along whole ("outer": Encrypted's coffins hang in the pose of the map's secret, and fall with it).
    rigs.sort(key=lambda r: r["path"].count("/"))  # enclosing rigs first
    depth = [r["path"].count("/") for r in rigs]

    def owner(t_id):
        return max((i for i, r in enumerate(rigs) if t_id in r["ids"]), key=lambda i: depth[i])

    for i, r in enumerate(rigs):
        for n in r["nodes"]:
            o = owner(n["tid"])
            if o == i or not n["channels"] or r["ctrl"] is not None:
                continue
            inner = rigs[o]["nodes"][rigs[o]["ids"][n["tid"]]]
            bound = {(c["attribute"], c.get("prop"), c.get("comp")) for c in inner["channels"]}
            for c in n["channels"]:
                if (c["attribute"], c.get("prop"), c.get("comp")) in bound:
                    continue  # both bind it: the inner Animator's value
                if moves(c["curves"]):
                    print("  warning:", n["path"], "animated by", r["path"], "on", rigs[o]["path"], "'s clock", flush=True)
                inner["channels"].append(c)
    owners = [[owner(n["tid"]) for n in r["nodes"]] for r in rigs]
    for i, r in enumerate(rigs):
        father = tt(transforms[r["tid"]])["m_Father"]["m_PathID"]
        o = owner(father) if father and any(father in q["ids"] for q in rigs) else None
        r["within"] = (o, father) if o is not None else None
    for i, r in enumerate(rigs):
        keep = [k for k, n in enumerate(r["nodes"]) if owners[i][k] == i]
        index = {k: j for j, k in enumerate(keep)}
        nodes = [r["nodes"][k] for k in keep]
        for n in nodes:
            n["parent"] = index[n["parent"]] if n["parent"] is not None else None
        r["nodes"] = nodes
        r["ids"] = {n["tid"]: j for j, n in enumerate(nodes)}
    for r in rigs:
        if r["within"] is not None:
            o, father = r["within"]
            r["within"] = [o, rigs[o]["ids"][father]]
    for r in rigs:
        r["scripts"] = [dict(sc, node=r["ids"][t], path=info(t)[0]) for t, scs in scripts.items() if t in r["ids"] for sc in scs]
    out, skipped, worst = [], 0, 0.0
    # Nodes that share their path (Ascent's three HedgeLeaf (2)): "slots", which of the parts there are whose.
    shared = {}
    for o in objs if not prefab else ():
        if o.type.name == "MeshRenderer" and tt(o).get("m_Enabled", 1) and (t := go_tr.get(tt(o)["m_GameObject"]["m_PathID"])):
            shared.setdefault(info(t)[0], []).append(t)
    own_slots = {}
    # (A sprite's part names its transform: export_map_sprites.py.)
    sprites = {}
    for q in meta["parts"]:
        if q.get("sprite"):
            sprites.setdefault(q["path"], []).append(q)
    for qs in sprites.values():
        for q in qs if len(qs) > 1 else ():
            own_slots[q["id"]] = [slots[q["index"]]]
    for p, ts in shared.items():
        mine = [q for q in by_path.get(p, []) if not q.get("skinned") and not q.get("sprite")]
        if len(ts) < 2 or not mine or not any(t in r["ids"] for r in rigs for t in ts):
            continue
        for q in mine:
            verts, best = static[q["voff"]:q["voff"] + q["vcount"], :3], (0.01, None)
            for t in ts:
                f = [af.objects[c["component"]["m_PathID"]] for c in tt(gos[tt(transforms[t])["m_GameObject"]["m_PathID"]])["m_Component"]
                     if c["component"]["m_PathID"] in af.objects]
                mf = next((c for c in f if c.type.name == "MeshFilter"), None)
                mesh = mf and em.resolve(af, tt(mf)["m_Mesh"])
                if not mesh:
                    continue
                if mesh.path_id not in meshes:
                    h = MeshHandler(mesh.read())
                    h.process()
                    meshes[mesh.path_id] = (np.asarray(h.m_Vertices, dtype=float).reshape(-1, 3), h.get_triangles())
                vs, tris = meshes[mesh.path_id]
                w = (np.c_[vs, np.ones(len(vs))] @ em.world_matrix(af, t).T)[:, :3]
                for sub in tris:
                    used = np.unique(np.asarray(sub, dtype=np.int64))
                    if len(used) == len(verts) and len(used):
                        e = float(np.max(np.abs(w[used] - verts)))
                        best = min(best, (e, t), key=lambda x: x[0])
            if best[1] is not None:
                own_slots.setdefault(best[1], []).extend(range(slots[q["index"]], slots[q["index"]] + (q["icount"] + 4997) // 4998))
            else:
                print("  warning: whose part at", p, flush=True)
        for t in ts:
            own_slots.setdefault(t, [])
    for r in rigs:
        nodes, ids = r["nodes"], r["ids"]
        parts = []
        for r_obj in smrs:
            rr = tt(r_obj)
            bones = [b["m_PathID"] for b in rr["m_Bones"]]
            if not bones or not all(b in ids for b in bones) or not rr.get("m_Enabled", 1):
                continue
            rtid = go_tr.get(rr["m_GameObject"]["m_PathID"])
            rpath, ractive = info(rtid) if rtid else (None, False)
            ractive = event_active(rtid, ractive) if rtid else ractive
            if not ractive and (r["sold"] is None or sold_root(rtid) != r["sold"]):
                continue
            mesh_obj = em.resolve(r_obj.assets_file, rr["m_Mesh"])
            if mesh_obj is None:
                continue
            mesh = mesh_obj.read()
            h = MeshHandler(mesh)
            h.process()
            vertices = np.asarray(h.m_Vertices, dtype=float).reshape(-1, 3)
            if h.m_BoneWeights:
                weights = np.asarray(h.m_BoneWeights, dtype=float).reshape(len(vertices), -1)
                indices = np.asarray(h.m_BoneIndices, dtype=int).reshape(len(vertices), -1)
            else:
                # One bone per vertex: Unity leaves out the BlendWeight channel (each vertex follows
                # its BlendIndices bone fully). Monkey Meadow's BunchTrees and firecrackers, and
                # most maps' broadleaf trees, are skinned like this; they stood still before.
                bi = em.single_bone_indices(mesh_obj, len(vertices))
                if bi is None:
                    continue
                weights = np.ones((len(vertices), 1))
                indices = bi.reshape(-1, 1)
            binds = [em.mat4(b).T.flatten().tolist() for b in mesh.m_BindPose]
            bone_ix = [ids[b] for b in bones]
            mine = by_path.get(rpath, [])
            for sub, mref in zip(h.get_triangles(), rr["m_Materials"]):
                mat = em.resolve(r_obj.assets_file, mref)
                if mat is None or mat.type.name != "Material":
                    continue
                ind = np.asarray(sub, dtype=np.uint32).reshape(-1)
                if len(ind) == 0:
                    continue
                used = np.unique(ind)
                part = {"path": rpath, "vertices": vertices[used].tolist(), "weights": weights[used].tolist(),
                        "indices": indices[used].tolist(), "bones": bone_ix, "binds": binds}
                chunks = (len(ind) + 4997) // 4998
                pos = np.c_[vertices[used], np.ones(len(used))]
                actual = np.zeros((len(used), 4))
                for k in range(weights.shape[1]):
                    w = weights[used, k]
                    bi = indices[used, k]
                    for b in np.unique(bi):
                        sel = bi == b
                        rest = np.asarray(nodes[bone_ix[b]]["rest"]).reshape(4, 4).T
                        bind = np.asarray(binds[b]).reshape(4, 4).T
                        actual[sel] += w[sel, None] * (pos[sel] @ (rest @ bind).T)
                # The same part in meta.json: the exported rest pose of this path's parts with
                # this many vertices that matches (not yet claimed by another renderer).
                err, native = float("inf"), None
                for q in mine:
                    if q["index"] in taken or q["vcount"] != len(used) or (q["icount"] + 4997) // 4998 != chunks:
                        continue
                    e = float(np.max(np.abs(static[q["voff"]:q["voff"] + q["vcount"], :3] - actual[:, :3]))) if len(used) else 0.0
                    if e < err:
                        err, native = e, q
                if native is None or err > 0.01:
                    if os.environ.get("RRBTD6_MOTION_DEBUG"):
                        print("  skip", rpath, "rest error", err, [q["vcount"] for q in mine], len(used))
                    skipped += 1
                    continue
                taken.add(native["index"])
                worst = max(worst, err)
                parts.extend(dict(part, slot=slots[native["index"]] + k) for k in range(chunks))
        t = tt(transforms[r["tid"]])
        clip = r["clip"]
        for n in nodes:
            t_id = n.pop("tid")
            if t_id in own_slots:
                n["slots"] = own_slots[t_id]
        entry = {"rig": {"nodes": nodes, "parent": em.world_matrix(af, t["m_Father"]["m_PathID"]).T.flatten().tolist(),
                         "start": clip.start if clip else 0.0, "stop": clip.stop if clip else 0.0,
                         "looped": clip.loop if clip else False, "speed": r["speed"]},
                 "parts": parts, "random_start": r["rand"], "speed_range": r["rng"], "within": r["within"]}
        if r["scripts"]:
            entry["scripts"] = r["scripts"]
        if r["sold"] is not None:
            # "sold": hidden and still until a sale shows its root (map.json removeables'
            # sold_anims path) at an authored world pose; "below" is the rig's parent in that root's
            # space, so the parent becomes placement x below.
            root_tid, root_path = r["sold"]
            below = np.linalg.inv(em.world_matrix(af, root_tid)) @ em.world_matrix(af, t["m_Father"]["m_PathID"])
            entry["sold"] = {"path": root_path, "below": below.T.flatten().tolist()}
        if r["ctrl"] is not None or r["within"] is not None:
            # "controller": the state machine with its clips' channels per node of this rig (only
            # the nodes it owns), for map_motion.rs's Driver.
            def bound_here(q):
                return [{"start": c.start, "stop": c.stop, "looped": c.loop,
                         "nodes": [[i, chs] for tid, chs in bound.items() if (i := r["ids"].get(tid)) is not None],
                         **({"sounds": sounds} if sounds else {})}
                        for c, bound, sounds in q["extra"]]

            def written(machine, clips):
                mine = [clips.pop(0) for _ in machine["clip_objs"]]
                return {**{k: v for k, v in machine.items() if k not in ("clip_objs", "layers")}, "clips": mine}

            def whole(q):
                clips = bound_here(q)
                out = written(q["ctrl"], clips)
                if q["ctrl"]["layers"]:
                    out["layers"] = [written(m, clips) for m in q["ctrl"]["layers"]]
                return out
            if r["ctrl"] is not None:
                entry["controller"] = whole(r)
            # (The nearest enclosing one that binds any of its nodes.)
            o = r["within"]
            while o is not None and "outer" not in entry:
                q = rigs[o[0]]
                if q["ctrl"] is not None and any(c["nodes"] for c in bound_here(q)):
                    entry["outer"] = {"rig": o[0], "controller": whole(q)}
                o = q["within"]
        out.append(entry)
    # A skinned mesh with bones in more than one rig (none owns them all) stays static.
    for r_obj in smrs:
        rr = tt(r_obj)
        bones = [b["m_PathID"] for b in rr["m_Bones"]]
        if any(b in q["ids"] for q in rigs for b in bones) and not any(all(b in q["ids"] for b in bones) for q in rigs):
            rtid = go_tr.get(rr["m_GameObject"]["m_PathID"])
            if rtid and info(rtid)[1] and rr.get("m_Enabled", 1):
                print("  warning: bones in more than one rig:", info(rtid)[0], flush=True)
                skipped += 1
    target = os.path.join(out_dir, "motion.json")
    # motion_paths.json: every scene path whose parts can move, for Model::load to keep them out
    # of the static map batches.
    listing = os.path.join(out_dir, "motion_paths.json")
    if out:
        json.dump(out, open(target, "w"), allow_nan=False, separators=(",", ":"))
    elif os.path.exists(target):
        os.remove(target)
    turned = {p for p in (info(t)[0] for t in transforms) if any(p == q or p.startswith(q + "/") for q in turned)} if turned else set()
    moving = {n["path"] for o in out for n in o["rig"]["nodes"]} | {p["path"] for o in out for p in o["parts"]} | turned
    if moving:
        json.dump(sorted(moving), open(listing, "w"), separators=(",", ":"))
    elif os.path.exists(listing):
        os.remove(listing)
    print(key, len(out), "animated objects,", sum(len(o["parts"]) for o in out), "skinned parts,",
          skipped, "skipped; rest error", round(worst, 6), flush=True)


if __name__ == "__main__":
    main()
