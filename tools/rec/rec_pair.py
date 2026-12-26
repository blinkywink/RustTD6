#!/usr/bin/env python3
"""Two recordings of the same scenario: where do they first part? (Is the real game repeatable?)

  python3 tools/rec/rec_pair.py a.rec b.rec

Prints the first recorded frame (1-based F count, with its roundTime) at which each of these differs,
or "-" when they agree to the end:
  lines   any line at all (the first differing pair of lines is shown)
  draws   the synced random draws (R lines) in order
  cash    the F line's cash
  ids     bloon ids (in order)
  order   bloon order, ids left out
  state   bloons as a set, ids and order left out (kind, distance, x, y)
"""
import gzip, sys


def lines(p):
    with open(p, "rb") as f:
        gz = f.read(2) == b"\x1f\x8b"
    fh = gzip.open(p, "rt", errors="replace") if gz else open(p, errors="replace")
    with fh:
        yield from fh


def frames(p):
    out, cur = [], None
    pre = []  # lines before a frame's F line (its R draws) go with that frame
    for ln in lines(p):
        if ln.startswith("F "):
            x = ln.split()
            cur = {"rt": x[2], "cash": x[4], "b": [], "r": pre, "all": [" ".join(x[:1] + x[2:])]}  # (the absolute frame left out: it counts the menus)
            pre = []
            out.append(cur)
        elif ln.startswith("R ") or ln.startswith("REU "):
            pre.append(ln.split(" @")[0].rstrip())
        elif cur is not None:
            cur["all"].append(ln.rstrip())
            if ln.startswith("B "):
                cur["b"].append(ln.split()[1:6])
    return out


def main():
    a, b = frames(sys.argv[1]), frames(sys.argv[2])
    n = min(len(a), len(b))
    keys = {
        "draws": lambda f: f["r"],
        "cash": lambda f: f["cash"],
        "ids": lambda f: [x[0] for x in f["b"]],
        "order": lambda f: [tuple(x[1:]) for x in f["b"]],
        "state": lambda f: sorted(tuple(x[1:]) for x in f["b"]),
    }
    first_line = "-"
    for k in range(n):
        if a[k]["all"] != b[k]["all"]:
            la, lb = a[k]["all"], b[k]["all"]
            j = next((i for i in range(min(len(la), len(lb))) if la[i] != lb[i]), min(len(la), len(lb)))
            ga = la[j] if j < len(la) else "(end)"
            gb = lb[j] if j < len(lb) else "(end)"
            first_line = f"{k + 1} rt {a[k]['rt']}: {ga[:110]!r} vs {gb[:110]!r}"
            break
    out = [f"frames {len(a)} / {len(b)}", f"lines {first_line}"]
    for name, key in keys.items():
        k = next((k for k in range(n) if key(a[k]) != key(b[k])), None)
        out.append(f"{name} " + ("-" if k is None else f"{k + 1} (rt {a[k]['rt']})"))
    print(" | ".join(out))


if __name__ == "__main__":
    main()
