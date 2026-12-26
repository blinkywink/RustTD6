#!/usr/bin/env python3
"""Which recordings are stale: made by an older game build or by a recorder with a since-fixed bug.

  python3 tools/rec/stale_recs.py <pending dir> <list> > out.tsv
      <list>: one "<set>/<name>.rec [owner ...]" per line (failure board table.tsv's real column)

Game build from the native return addresses of the draw lines (" @ 0x18..."; REU lines always
carry them): those seen only in pending/_canary581 (58.1) or only in _canary582 (58.2), as
research/dumps/wip/recording_build.py does; "none" = no draw lines, "other" = addresses of neither
(an older build: 58.0 or 57.x). Recorder reasons, from the file itself:
  no_seed       no "# seed" line (October recordings: draws can't be compared)
  paragon_inv   paragon_investment scenario name but no "# degree" line (before 2026-12-22 the
                investment was not applied: degree stayed 1)
  mk_clicks     knowledge masks set in a Clicks (CHIMPS) game (mk refused in Clicks since the fix)
Output: path, owner, build, reasons (comma-separated, "-" none).
"""
import gzip, os, re, sys
from concurrent.futures import ThreadPoolExecutor

A = re.compile(rb"0x18[0-9a-f]{7}\b")


def opened(p):
    with open(p, "rb") as f:
        gz = f.read(2) == b"\x1f\x8b"
    return gzip.open(p, "rb") if gz else open(p, "rb")


def scan(p):
    s, seed, degree, mode, mk = set(), False, False, b"", b""
    try:
        with opened(p) as fh:
            for i, r in enumerate(fh):
                if i < 400 and r.startswith(b"# "):
                    if r.startswith(b"# seed"):
                        seed = True
                    elif r.startswith(b"# degree"):
                        degree = True
                    elif r.startswith(b"# SimRecorder"):
                        m = re.search(rb"mode=(\S+)", r)
                        mode = m.group(1) if m else b""
                    elif r.startswith(b"# knowledge"):
                        mk = r[len(b"# knowledge"):].strip()
                if b" @ 0x" in r:
                    s.update(A.findall(r))
                if i > 30000:
                    break
    except (OSError, EOFError):
        return p, None, False, False, b"", b""
    return p, s, seed, degree, mode, mk


def main():
    root, lst = sys.argv[1], sys.argv[2]
    rows = []
    for ln in open(lst):
        x = ln.split()
        if x:
            rows.append((x[0], " ".join(x[1:]) or "-"))
    can = [os.path.join(root, d, f) for d in ("_canary581", "_canary582") if os.path.isdir(os.path.join(root, d))
           for f in sorted(os.listdir(os.path.join(root, d))) if f.endswith(".rec")]
    with ThreadPoolExecutor(5) as ex:
        C = list(ex.map(scan, can))
        R = list(ex.map(scan, [os.path.join(root, r) for r, _ in rows]))
    r1 = set().union(*[c[1] or set() for c in C if "/_canary581/" in c[0]])
    r2 = set().union(*[c[1] or set() for c in C if "/_canary582/" in c[0]])
    o1, o2 = r1 - r2, r2 - r1
    print(f"# only581 {len(o1)} only582 {len(o2)} both {len(r1 & r2)}", file=sys.stderr)
    print("path\towner\tbuild\treasons")
    for (r, owner), (p, s, seed, degree, mode, mk) in zip(rows, R):
        if s is None:
            print(f"{r}\t{owner}\tmissing\t-")
            continue
        a, b = len(s & o1), len(s & o2)
        known = s & (r1 | r2)
        v = "581" if a > b else "582" if b > a else ("none" if not s else ("both" if known else "other"))
        why = []
        if not seed:
            why.append("no_seed")
        n = os.path.basename(r)
        if ("_paragon_inv" in n or "_paragon_auto_hi" in n) and not degree:
            why.append("paragon_inv")
        if mode == b"Clicks" and mk and mk.strip(b"0,") and mk != b"none":
            why.append("mk_clicks")
        print(f"{r}\t{owner}\t{v}\t{','.join(why) or '-'}")


if __name__ == "__main__":
    main()
