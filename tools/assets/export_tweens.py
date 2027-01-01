"""Projectile tweens (CustomRotationAnimator / CustomScaleAnimator / CustomRotationSimple) for exported mesh projectiles.

    python tools/assets/export_tweens.py [--game <install>]

The game animates many projectile prefabs in code (Exploding Pineapple: it turns once and shrinks
to 0.59 as it falls; potions, bombs, mines, bananas, rockets...). CustomAnimationComponent.Update
(@0x1804e2830): progress += deltaTime / duration x speedMultiplier from 0 when enabled; while it's
at most 1 (or the animation loops) UpdateAnimation(progress) (looping: its fraction), else
UpdateAnimation(1). CustomRotationAnimator.UpdateAnimation (@0x1804e3600): the target's
localRotation = AngleAxis(curve(progress) x rotationsPerDuration x 360 + angleOffset, axis).
CustomScaleAnimator.UpdateAnimation (@0x1804e3a60): its localScale = RootScale (1) x
curve(progress), whatever the prefab's own.

For every models/projectiles/<name> folder whose prefab has them, writes tweens.json:
{"targets": [{"parts": [meta.json part indices at or under the target], "depth": n,
  "p": 4x4 (row-major) of the target's parent chain and its own position, in the export's model
  space (export_model.py: the prefab root's own transform left out), "base": [rotation x, y, z, w,
  scale x, y, z] (its own local rotation and scale),
  "rot": {"keys": [[time, value, in, out], ...], "duration", "speed", "loop", "turns", "offset",
          "axis": [x, y, z], "random_angle" (Awake @0x180522480: offset = Random.Range(0, 360))} or null, "scale": {... no turns / offset / axis} or null}, ...],
 "root": [degrees a second, first angle] (a CustomRotationSimple on the prefab root itself: that angle about the vertical stands in for
          the shot's heading; real vb_MonkeyVillage_500, Shuriken: 72, 96, 120 .. at ages 3, 4, 5)}
CustomFlyoverAnimator (Awake @0x18051bf00, UpdateAnimation @0x18051c150: the Sniper's supply planes) moves its target from (0, 150, -d) to
(0, 150, d) by the curve within 0 to 1, d = approachDistance, 350 (the constructor's; not serialized), turned by Euler(0, -90, 0):
"fly": {... no turns / offset / axis, "from", "to", "face": [x, y, z, w]}.
CustomRotationSimple (Start @0x18051ca00, Update @0x18051cab0) turns its own transform: AngleAxis(speed x 360 x seconds + Random.Range(
minStartingOffset, maxStartingOffset), rotationAxis): a looping turn of 1 / speed seconds.
"""
import json
import os
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np
import UnityPy

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "local_extracted"
AA = Path(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)")) / "Steam/steamapps/common/BloonsTD6/BloonsTD6_Data/StreamingAssets/aa/StandaloneWindows64"


def pid(o):
    """An object's path id (UnityPy keeps it on its reader)."""
    r = getattr(o, "object_reader", None)
    return r.path_id if r is not None else o.path_id


def trs(t):
    p, q, s = t.m_LocalPosition, t.m_LocalRotation, t.m_LocalScale
    x, y, z, w = q.x, q.y, q.z, q.w
    r = np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                  [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                  [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])
    m = np.eye(4)
    m[:3, :3] = r @ np.diag([s.x, s.y, s.z])
    m[:3, 3] = [p.x, p.y, p.z]
    return m


def place(t):
    """A transform's local position, none under an OffsetTowardsCamera (export_model.camera_offsets)."""
    for c in t.m_GameObject.read().m_Component:
        ptr = c.component if hasattr(c, "component") else c
        if ptr.type.name == "MonoBehaviour":
            try:
                s = ptr.read_typetree()
            except Exception:
                continue
            if set(s) - {"m_GameObject", "m_Enabled", "m_Script", "m_Name"} == {"offset"} and s.get("m_Enabled", 1):
                return [0.0, 0.0, 0.0]
    p = t.m_LocalPosition
    return [p.x, p.y, p.z]


def chain(t, root):
    """The transform's matrix up to, not including, the prefab root (export_model.world_matrix)."""
    m = np.eye(4)
    while t is not None and pid(t) != pid(root):
        own = trs(t)
        own[:3, 3] = place(t)
        m = own @ m
        t = t.m_Father.read() if t.m_Father and t.m_Father.path_id else None
    return m


def anim(tt, kind):
    keys = [[k["time"], k["value"], k["inSlope"], k["outSlope"]] for k in tt["curve"]["m_Curve"]]
    a = {"keys": keys, "duration": float(tt.get("duration", 1.0)), "speed": float(tt.get("speedMultiplier", 1.0)),
         "loop": bool(tt.get("loop", 0)), "playing": bool(tt.get("isPlaying", 1)),
         # (Its clock goes on when the display is used again: OnEnable @0x180521770.)
         "kept": not tt.get("resetOnEnable", 0)}
    if kind == "rot":
        ax = int(tt.get("axis", 1))
        a.update(turns=float(tt.get("rotationsPerDuration", 1.0)), offset=float(tt.get("angleOffset", 0.0)),
                 axis=[[1.0, 0, 0], [0, 1.0, 0], [0, 0, 1.0]][ax if 0 <= ax < 3 else 1],
                 local=bool(tt.get("useLocalCoordinateSustem", 1)), random_angle=bool(tt.get("randomizeAngle", 0)))
    return a


def simple(tt):
    """A CustomRotationSimple as a looping rotation tween (None: stands still or switched off)."""
    if not tt["isEnabled"] or not tt.get("m_Enabled", 1) or not tt["speed"]:
        return None
    lo, hi = sorted([float(tt["minStartingOffset"]), float(tt["maxStartingOffset"])])
    assert lo == hi or (lo, hi) == (0.0, 360.0), (lo, hi)
    a = [float(tt["rotationAxis"][k]) for k in "xyz"]
    n = sum(x * x for x in a) ** 0.5
    return {"keys": [[0.0, 0.0, 1.0, 1.0], [1.0, 1.0, 1.0, 1.0]], "duration": 1.0 / abs(tt["speed"]), "speed": 1.0, "loop": True, "playing": True,
            "turns": 1.0 if tt["speed"] > 0 else -1.0, "offset": lo, "axis": [x / n for x in a], "local": bool(tt["useLocalCoordinates"]),
            "random_angle": lo != hi, "kept": True}  # (It has no OnEnable at all.)


def main():
    global AA
    args = sys.argv[1:]
    if args[:1] == ["--game"]:
        AA = Path(args[1]) / "BloonsTD6_Data/StreamingAssets/aa/StandaloneWindows64"
        args = args[2:]
    # (models/extra: a Paragon's shots at their higher looks, boss minions.)
    folders = [f for d in ("projectiles", "extra") if (OUT / "models" / d).is_dir()
               for f in sorted((OUT / "models" / d).iterdir()) if (f / "meta.json").exists()]
    paths = json.loads((OUT / "all_container_paths.json").read_text(encoding="utf-8"))
    by_bundle = defaultdict(list)
    # (The prefab a model was exported from, by its display plan: several prefabs share a name, BomberAce has two.)
    import shot_names
    planned = {x["name"]: x["prefab"] for x in shot_names.load(OUT).values()}
    for f in folders:
        cand = sorted(p for p in paths if p.endswith("/" + f.name + ".prefab") or p == planned.get(f.name))
        cand.sort(key=lambda p: p != planned.get(f.name))
        if cand:
            by_bundle[paths[cand[0]]].append((f, cand[0]))
    mono = [str(p) for p in (AA / "Full").glob("*monoscripts*.bundle")]
    written = 0
    for bundle, items in by_bundle.items():
        path = AA / "Full" / bundle
        if not path.exists():
            path = AA / "Half" / bundle
        if not path.exists():
            continue
        try:
            env = UnityPy.load(str(path), *mono)
        except Exception as e:
            print("skip bundle", bundle, type(e).__name__)
            continue
        cont = {k.lower(): v for k, v in env.container.items()}
        for f, cpath in items:
            obj = cont.get(cpath.lower())
            if obj is None:
                continue
            root = obj.read()
            root_tr = root.m_Transform.read()
            # Renderers in hierarchy order with their ancestor objects; tweens by target object.
            renderers, tweens = [], defaultdict(dict)

            def walk(go, ancestors, path):
                here = ancestors + [pid(go)]
                path = path + [go.m_Name]
                for c in go.m_Component:
                    ptr = c.component if hasattr(c, "component") else c
                    t = ptr.type.name
                    if t in ("MeshRenderer", "SkinnedMeshRenderer"):
                        renderers.append((go.m_Name, here, "/".join(path)))
                    elif t == "MonoBehaviour":
                        try:
                            name = ptr.read().m_Script.read().m_ClassName
                        except Exception:
                            continue
                        if name in ("CustomRotationAnimator", "CustomScaleAnimator"):
                            tt = ptr.read_typetree()
                            target = tt.get("target", {}).get("m_PathID") or pid(go)
                            tweens[target]["rot" if name == "CustomRotationAnimator" else "scale"] = anim(tt, "rot" if name == "CustomRotationAnimator" else "scale")
                        elif name == "CustomFlyoverAnimator":
                            tt = ptr.read_typetree()
                            d = float(tt.get("approachDistance", 350.0))
                            tweens[tt.get("target", {}).get("m_PathID") or pid(go)]["fly"] = dict(
                                anim(tt, "fly"), **{"from": [0.0, 150.0, -d], "to": [0.0, 150.0, d], "face": [0.0, -(0.5 ** 0.5), 0.0, 0.5 ** 0.5]})
                        elif name == "CustomRotationSimple":
                            a = simple(ptr.read_typetree())
                            if a:
                                tweens[pid(go)]["rot"] = a
                for ch in go.m_Transform.read().m_Children:
                    walk(ch.read().m_GameObject.read(), here, path)

            walk(root, [], [])
            if not tweens:
                continue
            meta = json.loads((f / "meta.json").read_text(encoding="utf-8"))["parts"]
            parts = [p["name"] for p in meta]
            # (By each part's path: a model's parts needn't stand in the prefab's order, UnpoppedPhoenixZomg's propellers come first.
            # Several of one path in the prefab's order; a part without a path by the order of all.)
            by_path = defaultdict(list)
            for i, x in enumerate(renderers):
                by_path[x[2]].append(i)
            index = [next(iter(by_path[p["path"]][k:k + 1]), None) if "path" in p else None
                     for i, p in enumerate(meta) for k in [sum(q.get("path") == p.get("path") for q in meta[:i])]]
            whole = None not in index
            j = 0
            if not whole:
                index = []
            for name in parts if not whole else []:
                while j < len(renderers) and renderers[j][0] != name:
                    j += 1
                if j == len(renderers):
                    index = None
                    break
                index.append(j)
                j += 1
            if index is None:
                print(f.name, "parts don't follow the prefab's renderers; skipped")
                continue
            targets, turn = [], None
            for go_id, an in tweens.items():
                if not any(a.get("playing", True) for a in an.values()):
                    continue
                go = env.assets[0].objects[go_id].read() if go_id in env.assets[0].objects else None
                if go is None:
                    for af in env.assets:
                        if go_id in af.objects:
                            go = af.objects[go_id].read()
                            break
                if go is None:
                    continue
                tr = go.m_Transform.read()
                if pid(tr) == pid(root_tr):
                    a = an.get("rot")
                    if a and a["loop"] and abs(a["axis"][1]) > 0.999 and not a["random_angle"] and "scale" not in an:
                        turn = [360.0 * a["turns"] * a["axis"][1] * a["speed"] / a["duration"], a["offset"]]
                    else:
                        print(f.name, "a tween on the prefab root left out:", an)
                    continue
                parent = tr.m_Father.read() if tr.m_Father and tr.m_Father.path_id else None
                x, y, z = place(tr)
                p = (chain(parent, root_tr) if parent else np.eye(4)) @ np.array([[1, 0, 0, x], [0, 1, 0, y], [0, 0, 1, z], [0, 0, 0, 1.0]])
                q, s = tr.m_LocalRotation, tr.m_LocalScale
                under = [i for i, r in zip(range(len(parts)), index) if go_id in renderers[r][1]]
                if not under:
                    continue
                # (Its depth in the hierarchy: the root is 0.)
                depth = next(renderers[r][1].index(go_id) for r in index if go_id in renderers[r][1])
                targets.append({"parts": under, "depth": depth, "p": p.flatten().tolist(),
                                "base": [q.x, q.y, q.z, q.w, s.x, s.y, s.z], "rot": an.get("rot"), "scale": an.get("scale"),
                                **({"fly": an["fly"]} if "fly" in an else {})})
            if targets or turn:
                # Deepest first (a parent's tween moves its children's already-tweened vertices).
                targets.sort(key=lambda t: -t["depth"])
                (f / "tweens.json").write_text(json.dumps({"targets": targets, **({"root": turn} if turn else {})}), encoding="utf-8")
                written += 1
                print(f.name, [(len(t["parts"]), "rot" if t["rot"] else "", "scale" if t["scale"] else "", "fly" if "fly" in t else "") for t in targets])
    print(f"tweens.json written for {written} projectile models")


if __name__ == "__main__":
    main()
