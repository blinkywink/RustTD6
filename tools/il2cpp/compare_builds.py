"""Do the methods whose old addresses our notes cite still do the same in the installed BTD6?

    python -I tools/il2cpp/compare_builds.py MAIN_CHECKOUT table FILE.rs [...]     (a markdown table on stdout)
    python -I tools/il2cpp/compare_builds.py MAIN_CHECKOUT diff 0xOLD              (the differing instructions)

MAIN_CHECKOUT holds tools/external/ghidra_tmp (the installed build's GameAssembly.dll and methods_live.tsv, as
decompile.py leaves them) and ghidra_tmp_<stamp> of the builds before it. Every 0x18....... in the files that is not
this build's method of the name beside it is looked up in the older builds, its counterpart is found by type, method and
parameter count, and the machine code of the two is compared: calls by the callee's name, constants by value, field
offsets by one order-keeping map per method (a class that grew moves them all).

    same         instruction for instruction
    rearranged   other registers or order, with the same calls, constants, comparisons, arithmetic and fields
                 (null checks, zeroed registers and cleared stack left out: the compiler adds and drops those)
    DIFFERENT    anything else: read both decompiles
"""
import bisect
import collections
import difflib
import glob
import os
import re
import struct
import sys

import capstone
from capstone import x86

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from il2cpp_meta import PE  # noqa: E402

LABEL = {"91048960_1792718570": "57.4", "99439104_1796164901": "58.0", "99565056_1796348063": "58.1", "99483136_1796781309": "58.2"}
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64)
MD.detail = True
STACK = {x86.X86_REG_RSP, x86.X86_REG_RBP}
WEAK = re.compile(r"cmp 0x0$|cmp 0xffffffff$|call System\.(String::bzero|Array::Clear)")
MATH = re.compile(r"^(v?(add|sub|mul|div|max|min|sqrt|comi|ucomi|round|cvt\w*)(ss|sd|ps|pd)?|cvt\w+|i?mul|i?div|neg|not|andn?ps|x?orps|sar|shr|shl)$")


class Build:
    def __init__(self, folder):
        self.stamp = open(folder + "/build.txt").read().strip()
        self.label = LABEL.get(self.stamp, self.stamp)
        self.pe = PE(folder + "/GameAssembly.dll")
        self.at, self.by = collections.defaultdict(list), collections.defaultdict(list)
        for line in open(folder + "/methods_live.tsv", encoding="utf-8"):
            va, _, t, m, n, _ = line.rstrip("\n").split("\t")
            self.at[int(va, 16)].append((t, m, n))
            self.by[(t, m, n)].append(int(va, 16))
        self.starts = sorted(self.at)

    def raw(self, va, n):
        o = self.pe.va_to_off(va)
        return b"" if o is None else self.pe.d[o:o + n]

    def code(self, va):
        i = bisect.bisect_right(self.starts, va)
        end = min(self.starts[i] if i < len(self.starts) else va + 0x8000, va + 0x20000)
        out = []
        for ins in MD.disasm(self.raw(va, end - va), va):
            if ins.mnemonic == "int3" and (ins.address + 1) % 16 == 0 or ins.mnemonic == "int3" and self.raw(ins.address + 1, 1) == b"\xcc":
                break
            out.append(ins)
        return out


class Names:
    """One name per group of methods that share an address in either build (the linker folds equal ones)."""
    def __init__(self, a, b):
        self.p = {}
        for build in (a, b):
            for names in build.at.values():
                for n in names[1:]:
                    self.p[self.find(n)] = self.find(names[0])

    def find(self, n):
        while n in self.p and self.p[n] != n:
            n = self.p[n]
        return n


def tokens(build, va, names):
    """(shape, mnemonic group, displacements) per instruction."""
    code, out = build.code(va), []
    last = code[-1].address if code else va
    for ins in code:
        if ins.mnemonic in ("nop", "int3"):
            continue
        ops, disp, sem = [], [], []
        for op in ins.operands:
            if op.type == x86.X86_OP_REG:
                ops.append(ins.reg_name(op.reg))
            elif op.type == x86.X86_OP_IMM:
                v = op.imm & 0xFFFFFFFFFFFFFFFF
                if ins.group(capstone.CS_GRP_CALL) or ins.group(capstone.CS_GRP_JUMP):
                    if va <= v <= last:
                        ops.append("here")
                    else:
                        n = build.at.get(v)
                        w = "::".join(names.find(n[0])) if n else "sub"
                        ops.append(w)
                        sem.append("call " + w)
                else:
                    ops.append(hex(v))
                    if ins.mnemonic in ("cmp", "test", "imul", "and", "or") or v > 0xFFFF:
                        sem.append(f"{ins.mnemonic} {v:#x}")
            elif op.type == x86.X86_OP_MEM:
                m = op.mem
                if m.base == x86.X86_REG_RIP:
                    a = ins.address + ins.size + m.disp
                    if ins.mnemonic == "lea" or ins.mnemonic in ("mov", "cmp", "call", "test") or any(s[0].startswith(".data") and s[1] <= a - 0x180000000 < s[1] + s[2] for s in build.pe.secs):
                        ops.append("[global]")
                    else:
                        c = build.raw(a, op.size)
                        w = repr(struct.unpack("<f", c)[0]) if len(c) == 4 else repr(struct.unpack("<d", c)[0]) if len(c) == 8 else c.hex()
                        ops.append(w)
                        sem.append("const " + w)
                elif m.base in STACK:
                    ops.append("[stack]")
                else:
                    if m.disp > 0x1F and m.disp < 0x8000:
                        disp.append(m.disp)
                        ops.append(f"[{ins.reg_name(m.base)}+f*{m.index and ins.reg_name(m.index)}]")
                    else:
                        ops.append(f"[{ins.reg_name(m.base)}{m.disp:+#x}*{m.index and ins.reg_name(m.index)}]")
        if MATH.match(ins.mnemonic) and not (len(ins.operands) == 2 and ops[0] == ops[1]):
            sem.append(ins.mnemonic)
        out.append((ins.mnemonic + " " + ",".join(ops), sem, disp, ins))
    return out


def fields(toks):
    """How many fields a method touches, and how many bytes of them (two floats may be copied at once)."""
    at = {(op.mem.disp, op.size) for t in toks for op in t[3].operands if op.type == x86.X86_OP_MEM and op.mem.base not in STACK
                and op.mem.base != x86.X86_REG_RIP and 0x10 <= op.mem.disp < 0x8000}
    return len({d for d, _ in at}), len({d + k for d, n in at for k in range(n)})


def fields_match(pairs):
    m = {}
    for a, b in pairs:
        if m.setdefault(a, b) != b:
            return None
    ks = sorted(m)
    return m if all(m[x] < m[y] for x, y in zip(ks, ks[1:])) else None


def compare(old, va, new, vb, names):
    a, b = tokens(old, va, names), tokens(new, vb, names)
    if [t[0] for t in a] == [t[0] for t in b]:
        pairs = [p for x, y in zip(a, b) for p in zip(x[2], y[2])]
        # (One map for all of a method's classes is too strict where two of them moved differently: by instruction then.)
        moved = {y - x for x, y in pairs}
        if fields_match(pairs) is not None or moved <= {0, 8, 16, 24, -8}:
            return "same", a, b
        return "DIFFERENT", a, b
    sa, sb = (collections.Counter(s for t in x for s in t[1] if not WEAK.match(s)) for x in (a, b))
    if sa == sb and any(x == y for x, y in zip(fields(a), fields(b))):
        return "rearranged", a, b
    return "DIFFERENT", a, b


def main():
    root, mode, args = sys.argv[1], sys.argv[2], sys.argv[3:]
    ext = root + "/tools/external/ghidra_tmp"
    new, olds = Build(ext), [Build(d) for d in sorted(glob.glob(ext + "_*"), reverse=True)]
    names = {o.label: Names(o, new) for o in olds}

    def counterpart(o, va, prefer):
        """((type, method, parameters), its address now) or (name, None)."""
        c = o.at[va]
        c = [n for n in c if prefer and n[1] == prefer] or c
        for n in c:
            for key in (n, *[k for k in new.by if k[:2] == n[:2]]):
                now = new.by.get(key)
                if now:
                    i = o.by[n].index(va)
                    return n, now[min(i, len(now) - 1)]
        return c[0], None

    if mode == "diff":
        va = int(args[0], 16)
        for o in olds:
            if va in o.at:
                n, now = counterpart(o, va, None)
                print(o.label, n, now and hex(now))
                if now:
                    k, a, b = compare(o, va, new, now, names[o.label])
                    print(k, len(a), len(b))
                    for op, i, j, x, y in difflib.SequenceMatcher(None, [t[0] for t in a], [t[0] for t in b], False).get_opcodes():
                        if op != "equal":
                            print(op, [f"{t[3].mnemonic} {t[3].op_str}" for t in a[i:j]][:8], "=>", [f"{t[3].mnemonic} {t[3].op_str}" for t in b[x:y]][:8])
        return

    cited = collections.OrderedDict()
    for f in args:
        lines = open(f, encoding="utf-8", errors="replace").read().splitlines()
        for i, line in enumerate(lines):
            for h in re.findall(r"0x(18[0-3][0-9a-f]{6})\b", line):
                cited.setdefault(int(h, 16), []).append((os.path.basename(f), i + 1, " ".join(lines[max(0, i - 2):i + 2])))
    rows, count = [], collections.Counter()
    for va, uses in cited.items():
        text = " ".join(u[2] for u in uses)

        def named(b):
            return next((n[1] for n in b.at.get(va, []) if len(n[1]) > 2 and re.search(r"\b" + re.escape(n[1].split(".")[-1]) + r"\b", text)), None)
        where = f"{uses[0][0]}:{uses[0][1]}"
        if named(new):
            count["current"] += 1
            continue
        hit = next((o for o in olds if named(o)), None)
        if hit is None and va in new.at:
            count["current (name not beside it)"] += 1
            rows.append(("current?", va, "::".join(new.at[va][0][:2]), va, "58.2", where))
            continue
        hit = hit or next((o for o in olds if va in o.at), None)
        if hit is None:
            kind, name, now, label = "no method", "(runtime or generic function)", None, "?"
        else:
            n, now = counterpart(hit, va, named(hit))
            name, label = "::".join(n[:2]), hit.label
            kind = compare(hit, va, new, now, names[label])[0] if now else "no counterpart"
        count[kind] += 1
        rows.append((kind, va, name, now, label, where))
    order = ["DIFFERENT", "no counterpart", "no method", "current?", "rearranged", "same"]
    rows.sort(key=lambda r: (order.index(r[0]), r[2], r[1]))
    print("\n".join(f"- {k}: {v}" for k, v in count.most_common()))
    print("\n| result | method | build | old address | 58.2 address | cited at |\n| --- | --- | --- | --- | --- | --- |")
    for kind, va, name, now, label, where in rows:
        short = "::".join([name.split("::")[0].split(".")[-1], *name.split("::")[1:]]) if "::" in name else name
        print(f"| {kind} | {short} | {label} | {va:#x} | {now and hex(now) or '-'} | {where} |")


if __name__ == "__main__":
    main()
