"""Native VAs of the methods of a generic type, by instantiation, read live from the installed game (methods of generic
types have no entry in live_methods.py: they come from Il2CppMetadataRegistration.genericMethodTable and
Il2CppCodeRegistration.genericMethodPointers).

    python -I tools/il2cpp/generic_methods.py Zoned [Process]
    python -I tools/il2cpp/generic_methods.py --spec 257531 [...]   (literal.py's "kind 6 index N")

Prints va, type<arguments>::method; reference-type arguments share the __Il2CppFullySharedGenericType / object code.
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from codegen import game_dir  # noqa: E402
from il2cpp_meta import Metadata, PE  # noqa: E402

CLASS, VALUETYPE, GENERICINST, OBJECT = 0x12, 0x11, 0x15, 0x1C


def main():
    want, only = sys.argv[1].lower(), sys.argv[2].lower() if len(sys.argv) > 2 else None
    game = game_dir()
    md = Metadata(os.path.join(game, r"BloonsTD6_Data\il2cpp_data\Metadata\global-metadata.dat"))
    types = md.types()
    pe = PE(os.path.join(game, "GameAssembly.dll"))
    d, n = pe.d, len(types)
    data = [(rptr, rsz) for _, _, _, rptr, rsz, ch in pe.secs if not ch & 0x20000000]
    reg = []
    for rptr, rsz in data:
        q = struct.unpack_from(f"<{rsz // 8}Q", d, rptr)
        for k in range(8, len(q) - 3):
            if q[k] == n and q[k + 2] == n and pe.va_to_off(q[k + 1]) is not None:
                reg.append(q[k - 8:k])
    assert len(reg) == 1, f"{len(reg)} metadata registration candidates"
    _, insts, gm_n, gm, _, _, _, specs = reg[0]
    insts, gm, specs = pe.va_to_off(insts), pe.va_to_off(gm), pe.va_to_off(specs)
    table = [struct.unpack_from("<iiii", d, gm + 16 * i) for i in range(gm_n)]
    top = max(t[1] for t in table) + 1

    def full(ti):
        t = types[ti]
        return full(t["parent"]) + "/" + t["name"] if t["parent"] >= 0 else (t["ns"] + "." if t["ns"] else "") + t["name"]

    def name(ptr):
        v, bits = struct.unpack_from("<QI", d, pe.va_to_off(ptr))
        kind = (bits >> 16) & 0xFF
        if kind in (CLASS, VALUETYPE):
            return full(v & 0xFFFFFFFF)
        if kind == OBJECT:
            return "object"
        if kind == GENERICINST:
            g, ci = struct.unpack_from("<QQ", d, pe.va_to_off(v))
            return name(g) + inst_at(ci)
        return f"(kind {kind:#x})"

    def inst_at(ip):
        argc, argv = struct.unpack_from("<QQ", d, pe.va_to_off(ip))
        return "<" + ", ".join(name(struct.unpack_from("<Q", d, pe.va_to_off(argv) + 8 * j)[0]) for j in range(argc)) + ">"

    def inst(i):
        return "" if i < 0 else inst_at(struct.unpack_from("<Q", d, insts + 8 * i)[0])

    if "--spec" in sys.argv:  # (literal.py's "kind 6 index N": which method, with which types.)
        ms = [m[0] for m in md.methods()]
        for n in sys.argv[sys.argv.index("--spec") + 1:]:
            mdef, ci, me = struct.unpack_from("<iii", d, specs + 12 * int(n))
            ti = next(i for i, t in enumerate(types) if t["method_start"] <= mdef < t["method_start"] + t["method_count"])
            print(n, f"{full(ti)}{inst(ci)}::{ms[mdef]}{inst(me)}")
        return
    text = [(va, va + sz) for _, va, sz, _, _, ch in pe.secs if ch & 0x20000000] if pe.secs[0][1] > 1 << 32 else None

    def code(va):
        if text:
            return any(a <= va < b for a, b in text)
        return va == 0 or pe.va_to_off(va) is not None

    ptrs = []
    for rptr, rsz in data:
        q = struct.unpack_from(f"<{rsz // 8}Q", d, rptr)
        for k in range(len(q) - 3):
            if top <= q[k] <= top + 64 and pe.va_to_off(q[k + 1]) is not None and pe.va_to_off(q[k + 2]) is not None:
                o = pe.va_to_off(q[k + 1])
                if o + 8 * top <= len(d) and all(code(x) for x in struct.unpack_from("<64Q", d, o)):
                    ptrs.append((q[k], o))
    assert len(ptrs) == 1, f"{len(ptrs)} generic pointer table candidates for {top}: {ptrs[:4]}"
    ptrs = ptrs[0][1]
    methods = [m[0] for m in md.methods()]
    owner = {m: ti for ti, t in enumerate(types) for m in range(t["method_start"], t["method_start"] + t["method_count"])
             if want in t["name"].lower()}
    seen = set()
    for spec, mi, _, _ in table:
        mdef, ci, me = struct.unpack_from("<iii", d, specs + 12 * spec)
        if mdef in owner and (only is None or methods[mdef].lower() == only):
            row = (struct.unpack_from("<Q", d, ptrs + 8 * mi)[0], f"{full(owner[mdef])}{inst(ci)}::{methods[mdef]}{inst(me)}")
            if row not in seen:
                seen.add(row)
                print(f"{row[0]:#x} {row[1]}")


if __name__ == "__main__":
    main()
