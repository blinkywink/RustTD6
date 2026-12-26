"""Gives already exported shaders (local_extracted/shaders/*.json) every digit of their float literals.

    python tools/assets/exact_shaders.py <BTD6 folder> <local_extracted>

Exports before 2026-12-25 kept d3dcompiler's text, whose literals have six decimals (1/289 = 0.003460): the flames' noise
(Shader Graphs/Molotov) was another noise. Finds each program in the game by its old text and stores the exact one;
rebuild_shader_glsl.py (setup's finish step) makes the GLSL from it. A shader marked "exact" is left alone.
"""
import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))


def main(game, out):
    import UnityPy
    import bundle_index
    import dxbc_disasm
    import dxbc_glsl
    todo = {}
    for p in sorted((Path(out) / "shaders").glob("*.json")):
        d = json.loads(p.read_text(encoding="utf8"))
        if d.get("asm") and not d.get("exact"):
            todo[p] = d
    want = {t for d in todo.values() for t in d["asm"].values()}
    names = {d["name"] for d in todo.values()}
    found = {}
    for path in bundle_index.find(game, "*.bundle") if want else []:
        if want <= found.keys():
            break
        if os.path.getsize(path) > 600 << 20:  # the huge reference bundles hold no shaders
            continue
        for o in UnityPy.load(path).objects:
            if o.type.name != "Shader":
                continue
            t = o.read_typetree()
            if t["m_ParsedForm"]["m_Name"] not in names:
                continue
            for entry in dxbc_glsl.blob_entries(t):
                code = dxbc_glsl.dxbc_in(entry)
                if code:
                    exact = dxbc_disasm.disassemble(code, exact=True)
                    found[dxbc_disasm.disassemble(code)] = exact
                    found[exact] = exact
    done = 0
    for p, d in todo.items():
        if all(t in found for t in d["asm"].values()):
            d["asm"] = {k: found[t] for k, t in d["asm"].items()}
            d["exact"] = True
            p.write_text(json.dumps(d, indent=1), encoding="utf8")
            done += 1
        else:
            print("not in the game's bundles:", p.name)
    print(f"Exact literals in {done} of {len(todo)} shaders")


if __name__ == "__main__":
    main(*sys.argv[1:3])
