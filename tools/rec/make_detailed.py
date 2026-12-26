"""Detailed re-recording of one recording around its first difference, and the check that the
detail changed nothing.

    python tools/rec/make_detailed.py <recording> <roundTime> [--before 60] [--after 30]
                                      [--scenario <json>] [--out <dir>]
        -> <out>/<name>_det.json (default out: tools/mod/scenarios/detail): the recording's own
           scenario (same seed, towers, actions), ending 10 frames after the window, with every
           detail the recorder can log switched on inside the window:
             rstack   synced NextDouble draws with their native callers   ("R d v @ 0x...")
             proclist Simulation.process order at each frame's start       (PR lines)
             gridlog  the bloon grid's buckets                             (GB lines)
             segprobe Attack.GetPathSegmentsInRangeFast flags             (SG lines)
             detail   window for rotprobe (RP / RQ), canhitmoab (SR / RT), pmprobe (PMT),
                      bloonscale (BS)
           The roundTime is the clone's "first ... difference at roundTime N".
           Hits (HP / HB / H*), targets (AT / ATP / TD), weapons (W), effects and projectile
           lines are in every recording already.

    python tools/rec/make_detailed.py --check <original.rec> <detailed.rec>
        -> "SAME through roundTime N (k frames, d detail lines)", else the first difference:
           "PLAY DIFF" (rec_diff's bloons / cash per frame: the detail changed the game) or
           "PLAIN LINE DIFF" (any other non-detail line). Plain = every line but the detail kinds
           above, without callers (" @ 0x..."), without REU (unsynced draws before the game, which
           older recorders don't write), F without its absolute frame (it moves with load timing),
           PO without its native pointer, the header's name line. Only the frames both files have
           count (the detailed copy stops early). Exit status 0 only for SAME.

Next: tools/rec/detail_diff.py <detailed.rec> lines its draws up with the clone's.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SCEN = os.path.join(ROOT, "tools", "mod", "scenarios")
DETAIL_KINDS = {"PR", "GB", "SG", "RP", "RQ", "SR", "RT", "PMT", "BS"}


def rec_open(path):
    import gzip
    with open(path, "rb") as f:
        gz = f.read(2) == b"\x1f\x8b"
    return gzip.open(path, "rt", encoding="utf-8", errors="ignore") if gz else open(path, encoding="utf-8", errors="ignore")


def header(path):
    """(name, seed, {map / difficulty / round / mode from the first line}, knowledge masks or None)."""
    name, seed, kv, know = None, None, {}, None
    for line in rec_open(path):
        line = line.rstrip("\r\n")
        if line.startswith("# SimRecorder "):
            f = line.split()
            name = f[2]
            kv = dict(x.split("=", 1) for x in f[3:] if "=" in x)
        elif line.startswith("# seed "):
            seed = int(line.split()[2])
        elif line.startswith("# knowledge"):
            know = line[len("# knowledge"):].strip()
        elif line.startswith("F "):
            break
    return name, seed, kv, know


def frame_of(path, rt):
    """(the recorded frame, 1-based count of F lines, whose roundTime is rt or the last before it;
    the number of frames)."""
    # (The first frame at that roundTime: roundTime stands still between rounds and can start again,
    # so "the last at or before it" can be a frame of a later round.)
    k, best = 0, None
    for line in rec_open(path):
        if line.startswith("F "):
            k += 1
            v = int(line.split()[2])
            if best is None and v >= rt:
                best = k if v == rt else max(k - 1, 1)
    return best, k


def find_scenario(name):
    for d, _, fs in os.walk(SCEN):
        if name + ".json" in fs and os.sep + "detail" not in d:
            return os.path.join(d, name + ".json")
    return None


def make(rec, rt, before, after, scen, out):
    name, seed, kv, know = header(rec)
    if name is None:
        sys.exit(f"{rec}: no '# SimRecorder' header")
    scen = scen or find_scenario(name)
    if scen is None:
        sys.exit(f"{name}: scenario json not found under {SCEN} (give --scenario)")
    s = json.load(open(scen, encoding="utf-8"))
    k, total = frame_of(rec, rt)
    if k is None:
        sys.exit(f"{rec}: no frame at or before roundTime {rt}")
    # (During frame k's Simulate, Recorder.Recorded is k - 1: the windows are in that count.)
    lo, hi = max(0, k - 1 - before), k - 1 + after
    if seed is not None and s.get("seed", -1) != seed:
        print(f"note: scenario seed {s.get('seed')} -> the recording's {seed}")
        s["seed"] = seed
    # (The game as it was played: the json may have moved on, e.g. knowledge scenarios from
    # Clicks to Standard. Map, difficulty, round and mode from the header; no knowledge when the
    # header has none.)
    for key in ("map", "difficulty", "mode"):
        if key in kv and s.get(key) != kv[key]:
            print(f"note: {key} {s.get(key)} -> the recording's {kv[key]}")
            s[key] = kv[key]
    if "round" in kv and str(s.get("round")) != kv["round"]:
        print(f"note: round {s.get('round')} -> the recording's {kv['round']}")
        s["round"] = int(kv["round"])
    if know is not None and know in ("", "none") or (know and set(know.replace(",", "")) <= {"0"}):
        if s.pop("mk", None) or s.pop("mk_masks", None) or s.pop("mk_nodes", None):
            print("note: the recording played without knowledge: mk dropped")
        s.pop("mk_masks", None)
        s.pop("mk_nodes", None)
    elif know and s.get("mk"):
        s["mk_masks"] = know
    s["name"] = name + "_det"
    s["frames"] = min(int(s.get("frames", total)), hi + 10)
    s["rstack"] = [lo, hi]
    s["detail"] = [lo, hi]
    # The original's first absolute frame: the same FactoryFactory.Flush phase, so the detailed
    # run plays the same game (SimRecorder start_phase; open-issues "A re-record isn't the same game").
    first_abs = next((int(ln.split()[1]) for ln in rec_open(rec) if ln.startswith("F ")), None)
    if first_abs is not None:
        s["start_phase"] = first_abs
    s["gridlog"] = [lo, hi]
    s["proclist_from"], s["proclist_to"] = lo, hi
    s["segprobe"], s["segprobe_from"], s["segprobe_to"] = True, lo, hi
    for p in ("rotprobe", "canhitmoab", "pmprobe", "bloonscale", "droneidle"):
        s[p] = True
    # (No fx / shots / perf: they change the frame pacing.)
    for p in ("fx", "fx_particles", "perf", "mkdump", "shots", "pre_shots"):
        s.pop(p, None)
    os.makedirs(out, exist_ok=True)
    dst = os.path.join(out, s["name"] + ".json")
    with open(dst, "w", newline="\n") as f:
        json.dump(s, f)
    print(f"{dst}: frames {s['frames']} (of {total}), window {lo}..{hi} around frame {k} (roundTime {rt}), from {scen}")


def plain(path):
    """(header lines, frames as lists of plain lines ending with their F line, detail line count)."""
    frames, cur, head, nd = [], [], [], 0
    started = False
    for line in rec_open(path):
        line = line.rstrip("\r\n")
        k = line.split(" ", 1)[0]
        if k in DETAIL_KINDS:
            nd += 1
            continue
        # (Callers: rstack's on R d; REU, the unsynced draws before the game, always carry them and
        # older recorders don't write REU at all.)
        if k == "REU":
            continue
        if " @ 0x" in line:
            line = line.split(" @ 0x", 1)[0]
            nd += 1
        if line.startswith("# SimRecorder ") or line.startswith("# end "):
            continue
        if k == "PO":
            # (PO id pointer ...: the native pointer changes run to run.)
            f = line.split()
            line = " ".join(f[:2] + f[3:])
        if k == "F":
            f = line.split()
            started = True
            cur.append("F " + " ".join(f[2:]))
            frames.append(cur)
            cur = []
            continue
        (cur if started else head).append(line)
    if cur:
        frames.append(cur)
    return head, frames, nd


def check(orig, det):
    sys.path.insert(0, HERE)
    import rec_diff
    ga, gb = rec_diff.frames(orig), rec_diff.frames(det)
    n = min(len(ga), len(gb)) - 1
    for i in range(n):
        if ga[i] != gb[i]:
            oa, ob = [s for s in ga[i] if s not in gb[i]][:2], [s for s in gb[i] if s not in ga[i]][:2]
            print(f"PLAY DIFF at frame {i + 1}: " + (f"original {oa} detailed {ob}" if oa or ob else "the same bloons in another order"))
            return 1
    _, fo, _ = plain(orig)
    _, fd, nd = plain(det)
    m = min(len(fo), len(fd)) - 1
    last = next((x.split()[1] for x in fo[m - 1] if x.startswith("F ")), "?") if m > 0 else "?"
    for i in range(m):
        if fo[i] != fd[i]:
            j = next((j for j, (a, b) in enumerate(zip(fo[i], fd[i])) if a != b), min(len(fo[i]), len(fd[i])))
            a = fo[i][j] if j < len(fo[i]) else None
            b = fd[i][j] if j < len(fd[i]) else None
            rt = next((x.split()[1] for x in fo[i] if x.startswith("F ")), "?")
            print(f"play SAME through roundTime {last}; PLAIN LINE DIFF at frame {i + 1} (roundTime {rt}) line {j}: original {a!r} detailed {b!r}")
            return 1
    print(f"SAME through roundTime {last} ({m} frames, {nd} detail lines)")
    return 0


def main(a):
    if a[:1] == ["--check"] and len(a) == 3:
        sys.exit(check(a[1], a[2]))
    opts = {"--before": "60", "--after": "30", "--scenario": None, "--out": os.path.join(SCEN, "detail")}
    pos = []
    i = 0
    while i < len(a):
        if a[i] in opts:
            opts[a[i]] = a[i + 1]
            i += 2
        else:
            pos.append(a[i])
            i += 1
    if len(pos) != 2:
        sys.exit(__doc__)
    make(pos[0], int(pos[1]), int(opts["--before"]), int(opts["--after"]), opts["--scenario"], opts["--out"])


if __name__ == "__main__":
    main(sys.argv[1:])
