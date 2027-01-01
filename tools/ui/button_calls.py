"""Every button of the game's interface scenes and prefabs and what its scene tells it to call (UnityEvent persistent calls):

    python tools/ui/button_calls.py <BTD6 folder> <out.json>

out: {"<scene>": [[path, component, [["<Type>", "<method>", "<argument>"], ...], ["<object>.<field>", ...]], ...]}: the fields are
those of the other scripts that hold the button. A button without a call gets its listener in code (AddListener in Awake / Open)
through such a field, which the decompile shows. Names only, no assets.
"""
import json
import sys
from pathlib import Path

import UnityPy


def calls(tree):
    """The persistent calls of any UnityEvent in the component's fields."""
    out = []
    for key, v in tree.items():
        if isinstance(v, dict) and isinstance(v.get("m_PersistentCalls"), dict):
            for c in v["m_PersistentCalls"].get("m_Calls", []):
                arg = c.get("m_Arguments", {})
                shown = arg.get("m_StringArgument") or (arg.get("m_IntArgument") or "") or arg.get("m_ObjectArgumentAssemblyTypeName", "").split(",")[0].replace("UnityEngine.Object", "")
                out.append([c.get("m_TargetAssemblyTypeName", "").split(",")[0], c.get("m_MethodName", ""), str(shown)])
    return out


def main(game, out):
    data = Path(game) / "BloonsTD6_Data/StreamingAssets"
    env = UnityPy.load(str(next(data.rglob("ui_scenes_all_*.bundle"))))
    names, scripts, result = {}, {}, {}
    for o in env.objects:
        if o.type.name == "AssetBundle":
            names.update({v: Path(k).stem for k, v in o.read_typetree().get("m_SceneHashes", [])})
    for f in {id(o.assets_file): o.assets_file for o in env.objects}.values():
        objects = f.objects
        transforms, owner = {}, {}
        for pid, o in objects.items():
            if o.type.name in ("Transform", "RectTransform"):
                t = o.read_typetree()
                transforms[pid] = (t["m_GameObject"]["m_PathID"], t["m_Father"]["m_PathID"])
                owner[t["m_GameObject"]["m_PathID"]] = pid

        def path_of(go):
            parts, at = [], owner.get(go)
            while at in transforms:
                g, at = transforms[at]
                parts.append(objects[g].peek_name())
            return "/".join(reversed(parts))

        rows, held, buttons = [], {}, {}

        def refs(v, key, who):
            if isinstance(v, dict):
                if set(v) == {"m_FileID", "m_PathID"}:
                    if v["m_FileID"] == 0 and v["m_PathID"]:
                        held.setdefault(v["m_PathID"], set()).add(f"{who}.{key}")
                else:
                    for k, x in v.items():
                        refs(x, k if not key or k.startswith("m_") and key else f"{key}.{k}" if key else k, who)
            elif isinstance(v, list):
                for x in v:
                    if isinstance(x, (dict, list)):
                        refs(x, key + "[]", who)

        for pid, o in objects.items():
            if o.type.name != "MonoBehaviour":
                continue
            try:
                t = o.read_typetree()
            except Exception:
                continue
            who = objects[t["m_GameObject"]["m_PathID"]].peek_name() if t["m_GameObject"]["m_PathID"] in objects else ""
            refs({k: v for k, v in t.items() if not k.startswith("m_")}, "", who)
            if "m_OnClick" not in t and "onValueChanged" not in t and not ("m_Interactable" in t and calls(t)):
                continue
            kind = "Button" if "m_OnClick" in t else "Toggle" if "m_IsOn" in t else "Slider" if "m_MinValue" in t else "Input" if "m_CharacterLimit" in t else "Dropdown" if "m_Options" in t else "Other"
            rows.append([path_of(t["m_GameObject"]["m_PathID"]), kind, calls(t), pid])
        rows = [[a, b, c, sorted(held.get(pid, ()))] for a, b, c, pid in rows]
        if rows:
            result[f.name] = sorted(rows)
    json.dump({names.get(k.split(".")[0], k) + (" (shared)" if "." in k else ""): v for k, v in result.items()}, open(out, "w", encoding="utf8"), indent=0)
    print(len(result), "scenes,", sum(map(len, result.values())), "controls,", sum(1 for v in result.values() for r in v if r[2]), "with a call")


if __name__ == "__main__":
    main(*sys.argv[1:3])
