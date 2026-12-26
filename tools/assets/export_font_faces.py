"""Export the title font's TMP material face / outline textures (local only).

Usage:
    tools/.venv/Scripts/python.exe tools/assets/export_font_faces.py <game install> <out_dir>

TMP_SDF's _FaceTex / _OutlineTex (sampled at the glyph's uv2 with the texture's scale / offset)
give Btd6FontTitleSDFFancyYellow its yellow-to-orange letters (VictoryTxtTextureMain) and the
Hero* materials theirs. The same material name exists once per language font; this keeps those
on the Latin title atlas ("Btd6FontTitleSDF Atlas", fonts/title). Writes <out_dir>/faces.json
{material: {"face": [texture, sx, sy, ox, oy], "outline": [...]}} and <out_dir>/<texture>.png.
Proprietary data: local use only.
"""
import json
import os
import sys

import UnityPy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bundle_index  # noqa: E402

GAME, OUT = sys.argv[1:3]
ATLAS = "Btd6FontTitleSDF Atlas"
os.makedirs(OUT, exist_ok=True)
env = UnityPy.load(*bundle_index.expand(GAME, ["localization_assets_all_*.bundle"]))


def texture(owner, ref):
    tex = ref["m_Texture"]
    if not tex["m_PathID"] or tex["m_FileID"] != 0:
        return None
    o = owner.assets_file.objects.get(tex["m_PathID"])
    return o.read() if o is not None else None


faces, written = {}, set()
for o in env.objects:
    if o.type.name != "Material":
        continue
    t = o.read_typetree()
    envs = dict(t["m_SavedProperties"].get("m_TexEnvs", []))
    main = texture(o, envs["_MainTex"]) if "_MainTex" in envs else None
    if main is None or main.m_Name != ATLAS:
        continue
    entry = {}
    for key, out_key in (("_FaceTex", "face"), ("_OutlineTex", "outline")):
        if key not in envs:
            continue
        tex = texture(o, envs[key])
        if tex is None:
            continue
        sc, off = envs[key]["m_Scale"], envs[key]["m_Offset"]
        entry[out_key] = [tex.m_Name, sc["x"], sc["y"], off["x"], off["y"]]
        if tex.m_Name not in written:
            tex.image.save(os.path.join(OUT, tex.m_Name + ".png"))
            written.add(tex.m_Name)
    if entry:
        faces[t["m_Name"]] = entry
json.dump(faces, open(os.path.join(OUT, "faces.json"), "w"), indent=1, sort_keys=True)
print(len(faces), "materials,", len(written), "textures")
