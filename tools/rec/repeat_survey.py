#!/usr/bin/env python3
"""Does the real game repeat a seeded run? Compares recordings of the same scenario made at different
times (same name, "# seed", map/round header and tower lines, in different pending sets; symlinks and
hard links skipped) frame by frame:

  ids    first frame whose bloons differ when only object ids are ignored (kind, dist, x, y, sorted)
  order  first frame whose bloon order differs (ids ignored)
  cash   first frame whose cash differs (any digit)
  state  first frame whose bloons differ at all, ignoring ids and order

  python3 tools/rec/repeat_survey.py <pending dir> [--max N] [--max-mb M] > out.tsv

One line per pair: name, set a, set b, frames, cash, order, state (- = the same to the end).
"""
import gzip, os, sys
from collections import defaultdict


def lines(p):
    with open(p, "rb") as f:
        gz = f.read(2) == b"\x1f\x8b"
    fh = gzip.open(p, "rt", errors="replace") if gz else open(p, errors="replace")
    with fh:
        yield from fh


def head(p):
    h = []
    for ln in lines(p):
        if ln.startswith("# SimRecorder") or ln.startswith("# seed") or ln.startswith("# tower") or ln.startswith("# knowledge"):
            h.append(ln.split(" mode=")[0] if ln.startswith("# SimRecorder") else ln.rstrip())
        if ln.startswith("F "):
            break
    return tuple(h)


def frames(p):
    """[(cash, bloons in order without ids)] per F line."""
    out, cur, cash = [], [], None
    for ln in lines(p):
        if ln.startswith("F "):
            if cash is not None:
                out.append((cash, tuple(cur)))
            cash, cur = ln.split()[4], []
        elif ln.startswith("B ") and cash is not None:
            x = ln.split()
            cur.append(tuple(x[2:6]))
    if cash is not None:
        out.append((cash, tuple(cur)))
    return out


def first(a, b, key):
    for k in range(min(len(a), len(b))):
        if key(a[k]) != key(b[k]):
            return k + 1
    return "-"


def main():
    root = sys.argv[1]
    mx = int(sys.argv[sys.argv.index("--max") + 1]) if "--max" in sys.argv else 400
    mb = float(sys.argv[sys.argv.index("--max-mb") + 1]) if "--max-mb" in sys.argv else 25
    by = defaultdict(list)
    seen = set()
    for s in sorted(os.listdir(root)):
        d = os.path.join(root, s)
        if not os.path.isdir(d) or os.path.islink(d):
            continue
        for f in os.listdir(d):
            p = os.path.join(d, f)
            if not f.endswith(".rec") or os.path.islink(p):
                continue
            st = os.stat(p)
            if (st.st_dev, st.st_ino) in seen or st.st_size > mb * 1e6:
                continue
            seen.add((st.st_dev, st.st_ino))
            by[f[:-4]].append((s, p, st.st_size))
    n = 0
    print("name\tset_a\tset_b\tframes\tcash\torder\tstate")
    for name in sorted(by):
        group = by[name]
        if len(group) < 2:
            continue
        heads = defaultdict(list)
        for s, p, sz in group:
            try:
                heads[head(p)].append((s, p, sz))
            except OSError:
                pass
        for h, g in heads.items():
            if len(g) < 2 or not any(x.startswith("# seed") for x in h):
                continue
            # (Different sizes first: identical copies say nothing.)
            g.sort(key=lambda x: x[2])
            (sa, pa, za), (sb, pb, zb) = g[0], g[-1]
            if za == zb:
                continue
            a, b = frames(pa), frames(pb)
            print("\t".join(map(str, [name, sa, sb, min(len(a), len(b)),
                                      first(a, b, lambda x: x[0]),
                                      first(a, b, lambda x: x[1]),
                                      first(a, b, lambda x: tuple(sorted(x[1])))])), flush=True)
            n += 1
            if n >= mx:
                return


if __name__ == "__main__":
    main()
