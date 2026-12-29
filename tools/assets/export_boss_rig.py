"""The bosses' rigs, beside their models (models/bosses/<display>): RRBTD6_ANIM_RIG=1 has export_animated.py call this. A boss's
Animator plays several layers at once (damage stage, attacks added on top, entrance, materials, what is visible), so the runtime
(renderer/src/boss_look.rs) mixes the clips' own curves instead of whole baked poses.

rig.json
  nodes   [[name, parent, active]] in the export's node order (a part's "node" is an index here)
  base    the Animator's node; rest: per node p3 q4 s3
  slots   the skinning slots of skin.bin: [node, bind matrix 3x4] (a rigid mesh: its own node)
  clips   [{name, frames (60 a second, the last one is the clip's end), dur, loop, t: [[node, "p" | "q" | "s"]], f: [[node, kind, property]],
            m: [[part, [material index per key], [seconds]]], ev: [[seconds, function, text]], at: the first float in rig.bin}]
          rig.bin.zst: f32, per frame the t curves (3 or 4 values each), then the f ones. kind "active" (GameObject), "enabled" (renderer),
          "mat" (a material's float or colour channel, property "_Name" or "_Name.r")
  materials  [{texture, material, + a translated shader's fields}] the damage stages swap to
  params, layers  the controller: conditions [parameter, mode, threshold] (1 If, 2 IfNot, 3 Greater, 4 Less, 6 Equals, 7 NotEqual);
  overlays  {overlayType: node}: the groups for fire, glue, stuns, marks (the "...Overlays" node's keysToGameObjects), switched off at rest;
          inner [[node, clip, speed]]: an Animator inside one, its default state's clip; spin [[node, axis x, y, z, turns a second]]:
          CustomRotationSimple in one. Both run from the moment the group is switched on
  turns   [{node, host, axis, keys, turns, duration, speed, loop, offset, reset}]: the nodes a script turns outside the overlay groups
          (`turners`); reset: it starts over whenever its host comes on
          "mask": the nodes a layer's transforms are kept to; "add": an additive layer (its clips count from their own first frame: no reference pose is set in any)
"""
import json
import math
import os
import zlib

import numpy as np

import export_model as em

KIND = {1: "active", 137: "enabled", 23: "enabled"}
FPS = 60.0


def under(T, tid, top):
    while tid is not None:
        if tid in top:
            return True
        tid = T[tid]["parent"]
    return False


def switched(T, by_hash, clips):
    """The nodes a clip's m_IsActive curve or an event (AnimationEventHandler.EnableObject) switches on."""
    names, out = {x for c in clips for x in getattr(c, "event_names", ())}, set()
    for c in clips:
        out |= {by_hash[p] for p, _, ty, _, _, _ in c.generic_layout if ty == 1 and p in by_hash}
    return out | {t for t in T if T[t]["name"] in names}


def overlays(T, af):
    """{overlayType: node} of a boss's own overlay groups; the overlays its mutators ask for switch them on."""
    out, node = {}, {}
    for tid in T:
        node[af.objects[tid].read_typetree()["m_GameObject"]["m_PathID"]] = tid
    for tid in T:
        for c in T[tid]["go"]["m_Component"] if T[tid]["name"].endswith("Overlays") else ():
            mb = af.objects.get(c["component"]["m_PathID"])
            t = mb.read_typetree() if mb is not None and mb.type.name == "MonoBehaviour" else {}
            if "keysToGameObjects" in t:
                k = t["keysToGameObjects"]
                out.update({n: node[g["m_PathID"]] for n, g in zip(k["keys"], k["values"]) if g["m_PathID"] in node})
    return out


def spins(T, af, order, groups):
    """[(node, axis, turns a second)] of the CustomRotationSimple nodes in the overlay groups."""
    out = []
    for tid in order:
        if not under(T, tid, groups):
            continue
        for c in T[tid]["go"]["m_Component"]:
            mb = af.objects.get(c["component"]["m_PathID"])
            t = mb.read_typetree() if mb is not None and mb.type.name == "MonoBehaviour" else {}
            if "rotationAxis" in t and "speed" in t and t.get("m_Enabled", 1) and t.get("isEnabled", 1):
                a = t["rotationAxis"]
                out.append((tid, [a["x"], a["y"], a["z"]], t["speed"]))
    return out


def turners(T, af, order, groups, keyed):
    """The nodes a script turns outside the overlay groups (the Diamondback's propellers and sand): CustomRotationAnimator (its target's
    local rotation, VERIFIED-DECOMP UpdateAnimation @0x1804e3600) and CustomRotationSimple (its own, @0x18051cab0). One whose rotation a
    clip keys is the Animator's: it writes last."""
    out = []
    for tid in order:
        if under(T, tid, groups):
            continue
        for c in T[tid]["go"]["m_Component"]:
            mb = af.objects.get(c["component"]["m_PathID"])
            f = mb.read_typetree() if mb is not None and mb.type.name == "MonoBehaviour" else {}
            simple = "rotationAxis" in f and "minStartingOffset" in f
            if not (simple or "rotationsPerDuration" in f) or not f.get("m_Enabled", 1) or not f.get("isEnabled" if simple else "isPlaying", 1):
                continue
            target = em.resolve(af, f["target"]) if isinstance(f.get("target"), dict) else None
            if target is not None and target.type.name == "GameObject":
                for x in target.read_typetree()["m_Component"]:
                    part = af.objects.get(x["component"]["m_PathID"])
                    if part is not None and part.type.name in ("Transform", "RectTransform"):
                        target = part
                        break
                else:
                    raise ValueError(f"turn {T[tid]['name']}: its target has no Transform")
            node = tid if simple or target is None else target.path_id
            if node not in T or node in keyed or not f.get("useLocalCoordinates" if simple else "useLocalCoordinateSustem", 1):
                print(f"  rig: turn {T[tid]['name']}: {'keyed by a clip' if node in keyed else 'world space or outside the prefab'}; left out", flush=True)
                continue
            if simple:
                a = np.array([f["rotationAxis"][k] for k in "xyz"], dtype=np.float64)
                if not np.linalg.norm(a) or not f["speed"]:
                    continue
                # (As a looping curve from 0 to 1, a turn per 1 / speed.)
                turn = {"axis": (a / np.linalg.norm(a)).tolist(), "offset": float(f["minStartingOffset"]), "keys": [[0.0, 0.0, 1.0, 1.0], [1.0, 1.0, 1.0, 1.0]],
                        "turns": float(np.sign(f["speed"])), "duration": 1.0 / abs(f["speed"]), "speed": 1.0, "loop": True, "reset": False}
            else:
                turn = {"axis": [[1.0, 0, 0], [0, 1.0, 0], [0, 0, 1.0]][int(f.get("axis", 1))], "offset": float(f.get("angleOffset", 0.0)),
                        "keys": [[k["time"], k["value"], k["inSlope"], k["outSlope"]] for k in f["curve"]["m_Curve"]],
                        "turns": float(f["rotationsPerDuration"]), "duration": float(f["duration"]), "speed": float(f.get("speedMultiplier", 1.0)),
                        "loop": bool(f.get("loop")), "reset": bool(f.get("resetOnEnable"))}
            out.append((node, tid, turn))
    return out


def towards(T, af, order):
    """[(node, offset)] of the OffsetTowardsCamera nodes."""
    out = []
    for tid in order:
        for c in T[tid]["go"]["m_Component"]:
            mb = af.objects.get(c["component"]["m_PathID"])
            t = mb.read_typetree() if mb is not None and mb.type.name == "MonoBehaviour" else {}
            if set(t) - {"m_GameObject", "m_Enabled", "m_Script", "m_Name"} == {"offset"} and t.get("m_Enabled", 1):
                out.append((tid, t["offset"]))
    return out


def can_show(T, tid, on):
    """A part that starts switched off, but every switched-off node above it can be switched on (by a clip, an event or a bloon overlay)."""
    while tid is not None:
        if not T[tid]["active"] and tid not in on:
            return False
        tid = T[tid]["parent"]
    return True


def controller(ctl):
    """(params, layers) of an AnimatorController object, clips as indexes into its m_AnimationClips, and those clips' objects."""
    ct, over = ctl.read_typetree(), {}
    if "m_AnimationClips" not in ct:  # AnimatorOverrideController
        for c in ct["m_Clips"]:
            a, b = em.resolve(ctl.assets_file, c["m_OriginalClip"]), em.resolve(ctl.assets_file, c["m_OverrideClip"])
            if a is not None and b is not None:
                over[a.path_id] = b
        ctl = em.resolve(ctl.assets_file, ct["m_Controller"])
        ct = ctl.read_typetree()
    objs = [em.resolve(ctl.assets_file, c) for c in ct["m_AnimationClips"]]
    objs = [over.get(o.path_id, o) if o is not None else None for o in objs]
    tos = {int(k): v for k, v in ct["m_TOS"]}
    C = ct["m_Controller"]
    dv = C["m_DefaultValues"]["data"]
    typed = {1: dv.get("m_FloatValues", []), 3: dv.get("m_IntValues", []), 4: dv.get("m_BoolValues", []), 9: dv.get("m_BoolValues", [])}
    params = {}
    for v in C["m_Values"]["data"]["m_ValueArray"]:
        arr = typed.get(v["m_Type"], [])
        params[tos.get(v["m_ID"], str(v["m_ID"]))] = [v["m_Type"], float(arr[v["m_Index"]]) if v["m_Index"] < len(arr) else 0.0]

    def trans(t):
        t = t["data"]
        return {"to": t["m_DestinationState"],
                "if": [[tos.get(x["data"]["m_EventID"], str(x["data"]["m_EventID"])), x["data"]["m_ConditionMode"], x["data"]["m_EventThreshold"]] for x in t["m_ConditionConstantArray"]],
                "exit": t["m_ExitTime"] if t["m_HasExitTime"] else None, "dur": t["m_TransitionDuration"],
                "fixed": bool(t.get("m_HasFixedDuration", True)), "offset": t.get("m_TransitionOffset", 0.0),
                "self": bool(t.get("m_CanTransitionToSelf", True))}
    layers = []
    for k, la in enumerate(C["m_LayerArray"]):
        la = la["data"]
        sm = C["m_StateMachineArray"][la["m_StateMachineIndex"]]["data"]
        states = []
        for sc in sm["m_StateConstantArray"]:
            st = sc["data"]
            bt = st.get("m_BlendTreeConstantArray") or []
            ci = bt[0]["data"]["m_NodeArray"][0]["data"]["m_ClipID"] if bt and bt[0]["data"]["m_NodeArray"] else None
            states.append({"name": tos.get(st["m_FullPathID"], "").split(".")[-1], "clip": ci if ci is not None and ci < len(objs) else None,
                           "speed": st["m_Speed"], "defaults": bool(st.get("m_WriteDefaultValues", True)), "tr": [trans(t) for t in st["m_TransitionConstantArray"]]})
        layers.append({"name": tos.get(la.get("m_Binding"), ""), "weight": 1.0 if k == 0 else la.get("m_DefaultWeight", 0.0),
                       "add": bool(la.get("(int&)m_LayerBlendingMode", la.get("m_LayerBlendingMode", 0))), "entry": sm.get("m_DefaultState", 0),
                       "states": states, "any": [trans(t) for t in sm.get("m_AnyStateTransitionConstantArray", [])]})
        mask = la["m_SkeletonMask"]["data"]["m_Data"]
        if mask:
            layers[-1]["mask"] = [e["m_PathHash"] for e in mask if e["m_Weight"] > 0]
    return params, layers, objs


def write(out, af, T, order, a_tid, by_hash, clips, clip_objs, slots, parts, describe, renderer_objs, inner=()):
    """`describe(material object)`: a part's texture / material / shader fields; `renderer_objs`: each part's (renderer node, submesh).
    `inner`: the Animators in the overlay groups (tid, clip, obj, by_hash, speed)."""
    from export_animated import euler_quat
    at = {tid: i for i, tid in enumerate(order)}
    go = T[a_tid]["go"]
    an = next(o for c in go["m_Component"] if (o := af.objects.get(c["component"]["m_PathID"])) is not None and o.type.name == "Animator")
    params, layers, objs = controller(em.resolve(af, an.read_typetree()["m_Controller"]))
    for la in layers:  # (an avatar mask: the only nodes whose transforms the layer moves)
        if "mask" in la:
            la["mask"] = sorted(at[by_hash[h]] for h in la["mask"] if h in by_hash)
    decoded = {o.path_id: c for o, c in zip(clip_objs, clips)}
    # A material curve's attribute: the low 28 bits of its property's name hash, above them the channel (4 to 7: r g b a, 8: a float).
    # (Also those of the materials a clip puts in their place: Lych's spawn dissolves by the swapped-in material's _Swipe.)
    names, swapped = {}, {}
    for o, c in [(o, decoded.get(o.path_id) if o is not None else None) for o in objs] + [(p["obj"], p["clip"]) for p in inner]:
        for v in (c.pptr_mapping if c is not None else []):
            m = em.resolve(o.assets_file, v)
            if m is not None and m.type.name == "Material":
                swapped[m.path_id] = m
    for p in [*{id(x[2]): x[2] for x in renderer_objs}.values(), *swapped.values()]:
        mt = p.read_typetree()
        sh = em.resolve(p.assets_file, mt["m_Shader"])
        known = [k for k, _ in mt["m_SavedProperties"].get("m_Floats", []) + mt["m_SavedProperties"].get("m_Colors", [])]
        if sh is not None:
            known += [q["m_Name"] for q in sh.read_typetree()["m_ParsedForm"]["m_PropInfo"]["m_Props"]]
        for k in known:
            names[zlib.crc32(k.encode()) & 0x0FFFFFFF] = k

    def mat_name(attr):
        k, ch = names.get(attr & 0x0FFFFFFF), attr >> 28
        return None if k is None or not 4 <= ch <= 8 else k if ch == 8 else f"{k}.{'rgba'[ch - 4]}"
    ENABLED = zlib.crc32(b"m_Enabled")
    materials, mat_at, data, table, total, unknown = [], {}, [], [], 0, set()
    whole = by_hash
    for o, c, by_hash in [(o, decoded.get(o.path_id) if o is not None else None, whole) for o in objs] + [(p["obj"], p["clip"], p["by_hash"]) for p in inner]:
        if c is None:
            table.append(None)
            continue
        t = o.read_typetree()
        dur = max(c.stop - c.start, 0.0)
        frames = max(1, math.ceil(dur * FPS - 1e-4) + 1)
        times = [c.start + min(k / FPS, dur) for k in range(frames)]
        # KEY_MARGIN: the last key's own segment.
        vals = np.asarray([c.values(x) for x in times], dtype=np.float64)
        tr, cols, flo, fcols, mats = [], [], [], [], []
        for path, attr, ty, pptr, ci, n in c.generic_layout:
            tid = by_hash.get(path)
            if tid is None:
                unknown.add((ty, attr))
                continue
            if ty == 4:
                v = vals[:, ci:ci + n]
                if attr == 4:
                    v = np.asarray([euler_quat(x) for x in v])
                tr.append([at[tid], {1: "p", 2: "q", 3: "s", 4: "q"}[attr]])
                cols.append(v)
            elif pptr:
                keys = [[0.0, 0]] if not c.keys[ci - (len(vals[0]) - c.n_pptr) + c.n_streamed] else [[float(k[0]), int(round(k[4]))] for k in c.keys[ci - (len(vals[0]) - c.n_pptr) + c.n_streamed]]
                # The curve's own material slot: the binding's attribute.
                idx = []
                for _, v in keys:
                    m = em.resolve(o.assets_file, c.pptr_mapping[v]) if v < len(c.pptr_mapping) else None
                    if m is None:
                        idx.append(None)
                        continue
                    if m.path_id not in mat_at:
                        mat_at[m.path_id] = len(materials)
                        materials.append(describe(m))
                    idx.append(mat_at[m.path_id])
                for pi, (node, sub, _) in enumerate(renderer_objs):
                    if node == tid and sub == attr:
                        mats.append([pi, idx, [max(0.0, k[0]) for k in keys]])
            elif ty in KIND:
                kind = KIND[ty]
                if ty != 1 and attr != ENABLED:
                    if mat_name(attr) is None:
                        unknown.add((ty, attr))
                        continue
                    kind = "mat"
                flo.append([at[tid], kind, (mat_name(attr) or "") if kind == "mat" else ""])
                fcols.append(vals[:, ci:ci + 1])
        block = np.concatenate([x for x in cols + fcols] or [np.zeros((frames, 0))], axis=1).astype("<f4")
        table.append({"name": c.name, "frames": frames, "dur": dur, "loop": c.loop, "t": tr, "f": flo, "m": mats, "at": total,
                      "ev": [[e["time"], e["functionName"], e.get("data", "")] for e in t.get("m_Events", [])]})
        total += block.size
        data.append(block.tobytes())
    if unknown:
        print("  rig: curves of things not exported:", len(unknown), sorted(unknown)[:6], flush=True)
    keyed = {order[n] for c in table if c for n, what in c["t"] if what == "q"}
    import zstandard
    with open(os.path.join(out, "rig.bin.zst"), "wb") as f:
        f.write(zstandard.ZstdCompressor(level=12, write_checksum=True).compress(b"".join(data)))
    rig = {"nodes": [[T[t]["name"], at.get(T[t]["parent"], -1), bool(T[t]["active"])] for t in order], "base": at[a_tid],
           "rest": [[*map(float, T[t]["p"]), *map(float, T[t]["q"]), *map(float, T[t]["s"])] for t in order],
           "slots": [[at.get(tid, -1), [float(x) for x in np.asarray(m)[:3, :4].reshape(-1)]] for tid, m in slots],
           "clips": table, "materials": materials, "params": params, "layers": layers,
           "overlays": {k: at[t] for k, t in overlays(T, af).items()}, "inner": [[at[p["tid"]], len(objs) + i, p["speed"]] for i, p in enumerate(inner)],
           "spin": [[at[t], *a, s] for t, a, s in spins(T, af, order, set(overlays(T, af).values()))],
           "turns": [{"node": at[t], "host": at[h], **x} for t, h, x in turners(T, af, order, set(overlays(T, af).values()), keyed)],
           "toward": [[at[t], o] for t, o in towards(T, af, order)]}
    with open(os.path.join(out, "rig.json"), "w", encoding="utf-8") as f:
        json.dump(rig, f, separators=(",", ":"))
