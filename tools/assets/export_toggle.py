"""Renderers the game switches on and off by a curve (CustomRendererToggleAnimator: runway and helipad lights).

    python tools/assets/export_toggle.py [--game <install>] [model dir under models/ ...]

CustomRendererToggleAnimator.Update (@0x18051c5b0): elapsed += deltaTime / duration (while isPlaying),
the curve is evaluated at FUN_1804c4710(elapsed, 1.0) (Mathf.Repeat) and the target renderer is
disabled while the value is below 1.0 and enabled again once it reaches 1.0 (the constant at
0x1843efc30 is 1.0f). For every exported model folder (top level and tiers/*) whose prefab has
one, writes <folder>/toggle.json: {"parts": [{"index": part index in meta.json, "dur": duration,
"keys": [[time, value, inSlope, outSlope], ...]}, ...]}. Parts are matched to the prefab's
renderers in hierarchy order, as export_spin.py does.
"""
import json
import os
import sys
from collections import defaultdict
from pathlib import Path

import UnityPy

ROOT = Path(__file__).resolve().parents[2]
OUT = Path(os.environ.get("RRBTD6_OUT") or ROOT / "local_extracted")
AA = Path(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)")) / "Steam/steamapps/common/BloonsTD6/BloonsTD6_Data/StreamingAssets/aa/StandaloneWindows64/Full"


def walk(go, found, toggles):
    """Renderers (name, component path id) in hierarchy order; toggles: target renderer path id -> config."""
    for c in go.m_Component:
        ptr = c.component if hasattr(c, "component") else c
        t = ptr.type.name
        if t in ("MeshRenderer", "SkinnedMeshRenderer"):
            found.append((go.m_Name, ptr.path_id))
        elif t == "MonoBehaviour":
            try:
                if ptr.read().m_Script.read().m_ClassName != "CustomRendererToggleAnimator":
                    continue
                tt = ptr.read_typetree()
                cv = tt["curve"]
                if not tt.get("targetRenderer", {}).get("m_PathID"):
                    continue
                toggles[tt["targetRenderer"]["m_PathID"]] = {
                    "dur": float(tt["duration"]),
                    "keys": [[k["time"], k["value"], k["inSlope"], k["outSlope"]] for k in cv["m_Curve"]],
                }
            except Exception:
                pass
    for ch in go.m_Transform.read().m_Children:
        walk(ch.read().m_GameObject.read(), found, toggles)


def folders(base):
    out = []
    for d in sorted(base.iterdir()):
        if not d.is_dir():
            continue
        if (d / "meta.json").exists():
            out.append(d)
        for sub in sorted((d / "tiers").iterdir()) if (d / "tiers").is_dir() else []:
            if sub.is_dir() and (sub / "meta.json").exists():
                out.append(sub)
    return out


def main():
    global AA
    args = sys.argv[1:]
    if args[:1] == ["--game"]:
        AA = Path(args[1]) / "BloonsTD6_Data/StreamingAssets/aa/StandaloneWindows64/Full"
        args = args[2:]
    fs = folders(OUT / "models")
    if args:
        fs = [f for f in fs if any(a in f.relative_to(OUT / "models").parts for a in args)]
    paths = json.loads((OUT / "all_container_paths.json").read_text(encoding="utf-8"))
    by_bundle = defaultdict(list)
    for f in fs:
        cand = sorted(p for p in paths if p.endswith("/" + f.name + ".prefab"))
        if cand:
            by_bundle[paths[cand[0]]].append((f, cand[0]))
    mono = [str(p) for p in AA.glob("*monoscripts*.bundle")]
    written = 0
    for bundle, items in by_bundle.items():
        env = UnityPy.load(str(AA / bundle), *mono)
        cont = {k.lower(): v for k, v in env.container.items()}
        for f, path in items:
            obj = cont.get(path.lower())
            if obj is None:
                continue
            found, toggles = [], {}
            walk(obj.read(), found, toggles)
            if not toggles:
                continue
            parts = [p["name"] for p in json.loads((f / "meta.json").read_text(encoding="utf-8"))["parts"]]
            j, out = 0, []
            for i, name in enumerate(parts):
                while j < len(found) and found[j][0] != name:
                    j += 1
                if j == len(found):
                    out = None
                    break
                if found[j][1] in toggles:
                    out.append({"index": i, **toggles[found[j][1]]})
                j += 1
            if out is None:
                print(f, "parts don't follow the prefab's renderers; skipped", parts, [n for n, _ in found])
                continue
            if out:
                (f / "toggle.json").write_text(json.dumps({"parts": out}), encoding="utf-8")
                written += 1
                print(f.relative_to(OUT / "models"), [parts[p["index"]] for p in out])
    print(f"toggle.json written for {written} models")


if __name__ == "__main__":
    main()
