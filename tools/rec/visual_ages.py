"""How many steps our effects run ahead of the real game's, per particle system.

    python -P tools/rec/visual_ages.py <real recordings folder> <our bench folder, made with VB_DUMP=1> [...more pairs]

Real: the `VP` lines (ParticleSystem.time) of each picture's `VT` step. Ours: RRBTD6_FXDUMP, where a frame's `S` lines follow its `U` line.
Picture objects come late in the real game (docs/dev/research/visual-parity.md, "Display factory"): 0 steps from the pool, 1 for a new copy
of something loaded, 2 or more the first time.
"""
import collections
import glob
import os
import sys


def real(path):
    out, step = {}, {}
    k = None
    for l in open(path, errors="replace"):
        a = l.split()
        if l.startswith("VT "):
            k = int(a[1])
            out[k], step[k] = [], int(a[-1])
        elif l.startswith("VP ") and "/Objects/" in l and k is not None:
            try:
                out[k].append((a[1].split("/Objects/")[1].replace("(Clone)", ""), float(a[4]), int(a[5])))
            except ValueError:
                pass
    return out, step


def ours(path):
    out, cur = {}, []
    for l in open(path, errors="replace"):
        if l.startswith("U "):
            cur = out.setdefault(int(l.split()[1]), [])
        elif l.startswith(("J ", "K ")):
            # (Dumps before 2026-12-25 14:20: the back pass's lines, for effects under the bloons, stand before their own frame's `U`.)
            cur = out.setdefault(int(l.split()[1]), [])
        elif l.startswith("S "):
            a = l.split()
            cur.append((a[1], float(a[2])))
    return out


def main():
    total, per = collections.Counter(), collections.defaultdict(lambda: [collections.Counter(), []])
    for rd, od in zip(sys.argv[1::2], sys.argv[2::2]):
        for f in sorted(glob.glob(os.path.join(od, "vb_*.fx"))):
            name = os.path.basename(f)
            (r, step), u = real(os.path.join(rd, name)), ours(f)
            for k, systems in r.items():
                have = collections.defaultdict(list)
                for n, t in u.get(step[k], []):
                    have[n].append(t)
                for n, t, count in systems:
                    if not count:
                        continue
                    d = min((round((x - t) * 60) for x in have[n]), key=abs, default="missing")
                    total[d] += 1
                    per[n][0][d] += 1
                    if d != 0:
                        per[n][1].append(f"{name[3:-3]}@{k}")
    print("steps ahead, all systems:", total.most_common(10))
    for n, (c, where) in sorted(per.items(), key=lambda e: -len(e[1][1])):
        if where:
            print(n, dict(c.most_common(5)), where[:3])


if __name__ == "__main__":
    main()
