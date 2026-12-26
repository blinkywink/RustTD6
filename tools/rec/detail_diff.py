"""The game's synced random draws (a detailed recording's R lines, with rstack's native callers)
side by side with the clone's (RRBTD6_RNG_LOG), so the first differing CALL shows, not only the
first differing result.

    RRBTD6_RNG_LOG=1 RUST_MIN_STACK=268435456 RRBTD6_REC=<rec> <test exe> compare_recording \\
        --ignored --nocapture 2> clone.log
    python tools/rec/detail_diff.py <rec> clone.log [--from RT] [--to RT] [--all] [--brief]

Both sequences in order, one game R line to one clone draw (the clone draws everything through
NextDouble; the game logs NextDouble as "R d v", Next(min, max) as "R r min max v", Next(max) as
"R m max v", Next() as "R n v", each its own draw). A clone draw d agrees with "R r" when
(int)(d x (max - min)) + min is v, with "R m" when (int)(d x max) is v; "R n" is not checked
(count only). Shown: the game's draw (kind, value, roundTime of the next F line, callers named
from research/dumps/decomp's <Type>/<Method>@<address>.c where an address falls in a known
method) and the clone's (value, its roundTime, game.rs line of the synced_double caller, the tower
whose turn it is). The first pair that disagrees is marked "<<< first difference", with 5 rows
before and 10 after (--all: every row in --from..--to). Default --from..--to: the frames whose
game draws carry callers (the rstack window), else everything.

Then the process order and the collision grid, with RRBTD6_DETAIL=lo..hi on the same run (the
clone's CB / PR / GB lines; make_detailed.py's proclist / gridlog windows on the game's side):
  PR  Simulation.process at the frame's start: the game's Tower / Bloon / Projectile entries (not
      destroyed; the other types the clone doesn't keep as objects) against the clone's
      create_seq order. Types must agree; bloon ids are compared through the map below.
  GB  each bucket as CollisionChecker.Process finds it: bloon ids in bucket order.
  The clone's bloon ids are its own: "CB rt id kind dist" lists its bloons at the frame's start
  and the game's B lines of the frame before give (id, kind, dist), so the ids map where kind
  and distance agree (until the first difference they all do). A game id with no clone
  counterpart shows as "<id>?", a clone one as "c<id>".

"""
import bisect
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
# (research/dumps is git-ignored: a worktree reads the main checkout's; RRBTD6_DECOMP overrides.)
DECOMP = os.environ.get("RRBTD6_DECOMP") or next(
    (p for p in (os.path.join(r, "research", "dumps", "decomp") for r in (ROOT, os.path.join(ROOT, "..", "..", ".."))) if os.path.isdir(p)),
    os.path.join(ROOT, "research", "dumps", "decomp"))


def rec_open(path):
    import gzip
    with open(path, "rb") as f:
        gz = f.read(2) == b"\x1f\x8b"
    return gzip.open(path, "rt", encoding="utf-8", errors="ignore") if gz else open(path, encoding="utf-8", errors="ignore")


_names = None


def name_of(addr):
    """Best effort: the decompiled method at or before addr, if within 0x3000 of its start."""
    global _names
    if _names is None:
        _names = []
        if os.path.isdir(DECOMP):
            for d in os.listdir(DECOMP):
                p = os.path.join(DECOMP, d)
                if not os.path.isdir(p):
                    continue
                for f in os.listdir(p):
                    m = re.match(r"(.+)@([0-9a-f]+)\.c$", f)
                    if m:
                        _names.append((int(m.group(2), 16), f"{d}.{m.group(1)}"))
        _names.sort()
    i = bisect.bisect_right(_names, (addr, "\uffff")) - 1
    if i >= 0 and addr - _names[i][0] < 0x3000:
        return f"{_names[i][1]}+{addr - _names[i][0]:x}"
    return f"{addr:x}"


def game_draws(path):
    """[(roundTime of the next F line, kind, args, value, callers)] in order (R lines before the
    first F are the first frame's; REU lines, the unsynced setup draws, are not R lines)."""
    out, pend = [], []
    for line in rec_open(path):
        if line.startswith("R "):
            body, _, calls = line.rstrip("\r\n").partition(" @ ")
            f = body.split()
            pend.append((f[1], f[2:-1], f[-1], calls.split() if calls else []))
        elif line.startswith("F "):
            rt = int(line.split()[2])
            out.extend((rt,) + x for x in pend)
            pend = []
    return out


def clone_draws(path):
    """[(roundTime, value, where)] in order, roundTime 0 (before the first frame) left out."""
    out = []
    for line in open(path, encoding="utf-8", errors="ignore"):
        if line.startswith("RNG "):
            f = line.split()
            if int(f[1]) > 0:
                out.append((int(f[1]), f[2], " ".join(f[3:])))
    return out


def agrees(g, c):
    kind, args, v = g[1], g[2], g[3]
    try:
        d = float(c[1])
        if kind == "d":
            return float(v) == d
        if kind == "r":
            lo, hi = int(args[0]), int(args[1])
            return int(d * (hi - lo)) + lo == int(v)
        if kind == "m":
            return int(d * int(args[0])) == int(v)
    except (ValueError, IndexError):
        return False
    return True


def game_detail(path):
    """({rt: [(type, id, destroyed)]}, {rt: {bucket: [ids]}}, {rt: {(kind, dist): id}} of the B
    lines written after frame rt's F line)."""
    pr, gb, bl, pend_pr, pend_gb = {}, {}, {}, [], {}
    rt = None
    for line in rec_open(path):
        if line.startswith("PR "):
            f = line.split()
            if len(f) >= 5:
                pend_pr.append((f[2], f[3], f[4] == "True"))
        elif line.startswith("GB "):
            f = line.split()
            pend_gb[int(f[1])] = f[2:]
        elif line.startswith("F "):
            rt = int(line.split()[2])
            if pend_pr:
                pr[rt], pend_pr = pend_pr, []
            if pend_gb:
                gb[rt], pend_gb = pend_gb, {}
        elif line.startswith("B ") and rt is not None:
            f = line.split()
            bl.setdefault(rt, {})[(f[2], float(f[3]))] = f[1]
    return pr, gb, bl


def clone_detail(path):
    pr, gb, cb = {}, {}, {}
    for line in open(path, encoding="utf-8", errors="ignore"):
        if line.startswith("PR "):
            f = line.split()
            pr.setdefault(int(f[1]), []).append((f[3], f[4]))
        elif line.startswith("GB "):
            f = line.split()
            gb.setdefault(int(f[1]), {})[int(f[2])] = f[3:]
        elif line.startswith("CB "):
            f = line.split()
            cb.setdefault(int(f[1]), []).append((f[2], f[3], float(f[4])))
    return pr, gb, cb


def id_map(rt, bl, cb):
    """Clone bloon id -> game id at frame rt's start."""
    g = bl.get(rt - 1, {})
    return {cid: g.get((kind, dist), f"c{cid}") for cid, kind, dist in cb.get(rt, [])}


def compare_detail(gpath, cpath):
    gpr, ggb, bl = game_detail(gpath)
    cpr, cgb, cb = clone_detail(cpath)
    if not gpr and not ggb:
        return
    if not cpr and not cgb:
        print("(the recording has PR / GB lines; run the clone with RRBTD6_DETAIL=lo..hi for its counterparts)")
        return
    for rt in sorted(set(gpr) & set(cpr)):
        m = id_map(rt, bl, cb)
        gs = [(ty, i) for ty, i, dead in gpr[rt] if ty in ("Tower", "Bloon", "Projectile") and not dead]
        cs = [(ty, m.get(i, f"c{i}") if ty == "Bloon" else i) for ty, i in cpr[rt]]
        k = next((k for k, (x, y) in enumerate(zip(gs, cs)) if x[0] != y[0] or (x[0] == "Bloon" and x[1] != y[1])), None)
        if k is None and len(gs) != len(cs):
            k = min(len(gs), len(cs))
        if k is not None:
            fmt = lambda s: " ".join(f"{ty[0]}{i}" for ty, i in s)
            print(f"PR first difference at roundTime {rt}, entry {k} of {len(gs)} / {len(cs)} (T tower, B bloon, P projectile):")
            print(f"   game  {fmt(gs[max(0, k - 3):k + 4])}")
            print(f"   clone {fmt(cs[max(0, k - 3):k + 4])}")
            break
    else:
        both = sorted(set(gpr) & set(cpr))
        if both:
            print(f"PR same at {len(both)} frames ({both[0]}..{both[-1]}; towers / bloons / projectiles in order)")
    for rt in sorted(set(ggb) & set(cgb)):
        m = id_map(rt, bl, cb)
        known = set(m.values())
        diff = None
        for c in sorted(set(ggb[rt]) | set(cgb[rt])):
            gi = [i if i in known else f"{i}?" for i in ggb[rt].get(c, [])]
            ci = [i if i.startswith("g") else m.get(i, f"c{i}") for i in cgb[rt].get(c, [])]
            if gi != ci:
                diff = (c, gi, ci)
                break
        if diff:
            c, gi, ci = diff
            print(f"GB first difference at roundTime {rt}, bucket {c} (x {c % 40}, y {c // 40}): game {gi} clone {ci}")
            break
    else:
        both = sorted(set(ggb) & set(cgb))
        if both:
            print(f"GB same at {len(both)} frames ({both[0]}..{both[-1]})")


def same(a, b):
    try:
        return float(a) == float(b)
    except ValueError:
        return a == b


def main(a):
    opts = {"--from": None, "--to": None}
    pos, show_all = [], "--all" in a
    i = 0
    while i < len(a):
        if a[i] in opts:
            opts[a[i]] = int(a[i + 1])
            i += 2
        elif a[i] == "--all":
            i += 1
        else:
            pos.append(a[i])
            i += 1
    if len(pos) != 2:
        sys.exit(__doc__)
    g = game_draws(pos[0])
    c = clone_draws(pos[1])
    if not g:
        print("(no R lines in the recording: draws not compared)")
    called = [x[0] for x in g if x[4]]
    lo = opts["--from"] if opts["--from"] is not None else (min(called) if called else 0)
    hi = opts["--to"] if opts["--to"] is not None else (max(called) if called else 1 << 62)
    # (A draw at another roundTime is a difference too: the same values in the same order can
    # be drawn by other calls at other frames.)
    first = next((k for k in range(min(len(g), len(c))) if not agrees(g[k], c[k]) or g[k][0] != c[k][0]), None)
    if first is None and g and len(g) != len(c):
        first = min(len(g), len(c))
    if show_all:
        rows = [k for k in range(max(len(g), len(c))) if lo <= (g[k][0] if k < len(g) else c[k][0]) <= hi]
    elif first is not None:
        rows = range(max(0, first - 5), first + 11)
    else:
        rows = []

    def row(k):
        gx = g[k] if k < len(g) else None
        cx = c[k] if k < len(c) else None
        if gx is None and cx is None:
            return
        gs = f"{gx[0]:>6} {gx[1]} {' '.join(gx[2] + [gx[3]]):<24}" if gx else f"{'':>6} {'-':<26}"
        cs = f"{cx[0]:>6} {cx[1]:<22} {cx[2]}" if cx else "-"
        mark = "  <<< first difference" if k == first else ""
        print(f"#{k:<6} game {gs} clone {cs}{mark}")
        if gx and gx[4]:
            print(f"{'':>8}game caller " + " < ".join(name_of(int(h, 16)) for h in gx[4][:4]))

    for k in rows:
        row(k)
    compare_detail(pos[0], pos[1])
    where = ""
    if first is not None:
        where = f"first difference at draw #{first}, roundTime game {g[first][0] if first < len(g) else '-'} clone {c[first][0] if first < len(c) else '-'}"
    print(f"draws: game {len(g)}, clone {len(c)}; " + (where or "no difference"))


def brief(a):
    """--brief: one line (the first differing draw with both callers, PR, GB)."""
    import contextlib
    import io
    buf = io.StringIO()
    with contextlib.redirect_stdout(buf):
        main([x for x in a if x != "--brief"])
    lines = buf.getvalue().splitlines()
    parts = []
    for i, ln in enumerate(lines):
        if "<<< first difference" in ln:
            s = " ".join(ln.replace("<<< first difference", "").split())
            if i + 1 < len(lines) and "game caller" in lines[i + 1]:
                s += " | " + " ".join(lines[i + 1].split())
            parts.append("draw: " + s)
            break
    if not parts:
        if any(ln.startswith("(no R lines") for ln in lines):
            parts.append("draws: none recorded")
        else:
            parts.append(next((ln for ln in lines if ln.startswith("draws: ")), "draws: none"))
    parts += [ln.split(":")[0] if ln.startswith(("PR same", "GB same")) else ln for ln in lines if ln.startswith(("PR ", "GB ")) and not ln.startswith(("PR  ", "GB  "))]
    # (The replay's own first differences, compare_recording's "first ... difference ... at
    # roundTime N" lines when the clone log has them: the earliest one.)
    pos = [x for x in a if not x.startswith("--") and not x.lstrip("-").isdigit()]
    if len(pos) >= 2:
        best = None
        for ln in open(pos[1], encoding="utf-8", errors="ignore"):
            m = re.search(r"first ([a-z /]+) difference.*? at roundTime (\d+):? ?(.*)", ln)
            if m and (best is None or int(m.group(2)) < best[0]):
                best = (int(m.group(2)), m.group(1), m.group(3)[:120])
        if best:
            parts.append(f"first {best[1]} difference at roundTime {best[0]}: {best[2]}")
    print(" ; ".join(parts))


if __name__ == "__main__":
    (brief if "--brief" in sys.argv else main)(sys.argv[1:])
