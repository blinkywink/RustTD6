"""Regenerate local GLSL from its retained original shader disassembly; no game-state writes."""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from dxbc_glsl import build, fit_slots, stream_variant

count = 0
for path in (Path(sys.argv[1])/'shaders').glob('*.json'):
    data = json.loads(path.read_text(encoding='utf8'))
    if not data.get('asm'):
        continue
    vs, fs, vregs, fregs, _, attrs = build(data['asm']['vs'], data['asm']['fs'])
    # (The variant for particles with custom vertex streams stays one.)
    if path.stem.endswith('_uvzw'):
        vs = stream_variant(vs)
    data.update(vs=vs, fs=fs, attributes=attrs)
    # (Files from before fit_slots: the FireStorm shader without its camera matrix.)
    for part, regs in (("vs_cbuffers", vregs), ("fs_cbuffers", fregs)):
        data[part] = [dict(c, regs=regs[c["slot"]]) for c in fit_slots(data[part], regs, part[0] == "v") if c["slot"] in regs]
    path.write_text(json.dumps(data,indent=1),encoding='utf8')
    count += 1
print(f'Rebuilt {count} local shaders from original DXBC disassembly')
