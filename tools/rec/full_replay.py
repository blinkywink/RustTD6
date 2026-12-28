#!/usr/bin/env python3
"""Replay every valid recording of the catalogue on one prebuilt program, in pieces, one Mac run slot at a time.
The exam is left out. It goes on by itself once started and is resumable: the same line again picks up.

  python tools/rec/full_replay.py <build> [--against <build>] [--out <folder>]

<build> is a program in ~/rrbtd6-train/bin on the Mac (mgr_<hash>). --against adds "newly match" and "newly differ"
against that build's full replay. From the PC this copies itself and catalogue.py to the Mac, starts the run there,
waits and copies full-replay-<hash>.md into --out (default: the current folder). The data is ~/rrbtd6-data/current.
The Mac is RRBTD6_MAC (user@host, key RRBTD6_MAC_KEY).
"""
import argparse, collections, concurrent.futures, os, re, signal, subprocess, sys, time

H = os.path.expanduser("~")
MAC = os.environ.get("RRBTD6_MAC", "evan@10.1.10.221")
KEY = os.environ.get("RRBTD6_MAC_KEY", os.path.join(H, ".ssh", "verity_mac"))
DUMPS = H + "/rrbtd6-regress/research/dumps"
HERE = os.path.dirname(os.path.abspath(__file__))
CATALOGUE = os.path.join(HERE, "catalogue.py")
DATA = os.path.realpath(H + "/rrbtd6-data/current")
BUILD = HASH = W = EXE = AGAINST = ""     # set_build()
RESULTS = H + "/rrbtd6-recording-results.tsv"
SLICE, JOBS, BATCH, BIG = 400, 6, 12, 200 * 1000 * 1000
ENV = dict(os.environ, RRBTD6_REC_DATA=DATA, RRBTD6_BTD6_MODS=H + "/rrbtd6-data/btd6_mods", RUST_MIN_STACK="268435456")


def short(build):
    return build.split("_")[-1]


def set_build(build, against, data):
    global BUILD, HASH, W, EXE, AGAINST, DATA
    BUILD, HASH, AGAINST = build, short(build), against
    W = H + "/rrbtd6-full-replay/" + HASH
    EXE = H + "/rrbtd6-train/bin/" + build
    DATA = data or DATA
    ENV["RRBTD6_REC_DATA"] = DATA


def run(extra, timeout):
    p = subprocess.Popen(["nice", "-n", "10", EXE, "compare_recording", "--ignored", "--nocapture"], cwd=H + "/rrbtd6-train/renderer",
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=dict(ENV, **extra), start_new_session=True)
    try:
        out, _ = p.communicate(timeout=timeout)
        return p.returncode, out.decode("utf-8", "replace")
    except subprocess.TimeoutExpired:
        os.killpg(p.pid, signal.SIGKILL)
        out, _ = p.communicate()
        return "timeout", out.decode("utf-8", "replace")


def results_of(out):
    got, cur = {}, None
    for x in out.splitlines():
        m = re.search(r"REC (/.*\.rec)$", x)
        if m:
            cur = m[1]
        elif cur and x.startswith(("MATCH", "DIFF")):
            got[cur], cur = x.replace("\t", " ")[:200], None
    return got


def alone(path):
    rc, out = run({"RRBTD6_REC": path}, 3600)
    for x in out.splitlines():
        if x.startswith(("MATCH", "DIFF")):
            return x.replace("\t", " ")[:200]
    at = out.find("panicked")
    why = " ".join(out[at:at + 300].split()) if at >= 0 else (out.strip().splitlines() or [""])[-1][:200]
    return "NONE exit %s: %s" % (rc, why.replace("\t", " "))


def batch(n, paths):
    lst = "%s/list_%d" % (W, n)
    open(lst, "w").write("\n".join(paths) + "\n")
    _, out = run({"RRBTD6_REC_LIST": lst}, 3600)
    os.remove(lst)
    got = results_of(out)
    for p in paths:
        if p not in got:
            got[p] = alone(p)
    return got


def piece(k):
    todo = open(W + "/list.txt").read().split("\n")[k * SLICE:(k + 1) * SLICE]
    todo = [p for p in todo if p]
    big = [p for p in todo if os.path.getsize(p) > BIG]
    rest = [p for p in todo if os.path.getsize(p) <= BIG]
    got = {}
    with concurrent.futures.ThreadPoolExecutor(JOBS) as pool:
        for r in pool.map(lambda i: batch(i, rest[i:i + BATCH]), range(0, len(rest), BATCH)):
            got.update(r)
    for p in big:
        got[p] = alone(p)
    now = int(time.time())
    with open(RESULTS, "a") as f:
        for p, line in got.items():
            if not line.startswith("NONE"):
                f.write("%s\t%s\t%s\t%s\t%d\n" % (p.split("/research/dumps/recordings/")[-1], BUILD, os.path.basename(DATA), line, now))
    with open(W + "/piece_%d.tmp" % k, "w") as f:
        f.write("".join("%s\t%s\n" % (p, got[p]) for p in todo))
    os.replace(W + "/piece_%d.tmp" % k, W + "/piece_%d.tsv" % k)


def catalogue_update():
    subprocess.run([sys.executable, "-I", CATALOGUE, "update"], stdout=open(W + "/catalogue.log", "a"), stderr=subprocess.STDOUT)


def rows():
    lines = [x.rstrip("\n").split("\t") for x in open(DUMPS + "/recordings.tsv") if not x.startswith("#")]
    return [dict(zip(lines[0], x)) for x in lines[1:]]


def pieces(folder):
    got = {}
    for name in os.listdir(folder):
        if re.fullmatch(r"piece_\d+\.tsv", name):
            got.update(x.rstrip("\n").split("\t", 1) for x in open(folder + "/" + name))
    return got


def changes(now, before):
    """(newly match, newly differ): paths in both runs whose line turned to MATCH, or from MATCH to anything else."""
    ok = lambda line: line.startswith("MATCH")
    both = [p for p in now if p in before and ok(now[p]) != ok(before[p])]
    return sorted(p for p in both if ok(now[p])), sorted(p for p in both if not ok(now[p]))


def report():
    sys.path.insert(0, os.path.dirname(CATALOGUE))
    import catalogue
    got = pieces(W)
    listed = set(open(W + "/list.txt").read().split())
    valid = [r for r in rows() if r["status"] == "valid" and H + "/" + r["path"] in listed]
    one, seconds = catalogue.homes(valid)
    res = {r["name"] + "|" + r["path"]: got.get(H + "/" + r["path"], "NONE not replayed") for r in valid}
    of = lambda r: res[r["name"] + "|" + r["path"]]
    count = collections.Counter(of(r).split()[0].rstrip(":") for r in one)
    homes = {r["path"] for r in one}
    extra = collections.Counter(of(r).split()[0].rstrip(":") for r in valid if r["path"] not in homes)
    out = ["# Full replay, build %s, data %s" % (BUILD, os.path.basename(DATA)), "",
           "Valid scenarios %d: match %d, differ %d, no result %d. Exam left out." % (len(one), count["MATCH"], count["DIFF"], count["NONE"]),
           "Second recordings of the same scenario and seed, replayed, not counted: %d (match %d, differ %d, no result %d)."
           % (seconds, extra["MATCH"], extra["DIFF"], extra["NONE"])]
    if AGAINST:
        before = pieces(H + "/rrbtd6-full-replay/" + short(AGAINST))
        match, differ = changes(got, before)
        out += ["", "Against %s: newly match %d, newly differ %d (recordings in both runs, second copies included)."
                % (AGAINST, len(match), len(differ))]
        for title, paths in (("Newly differ", differ), ("Newly match", match)):
            out += ["", "## %s" % title, ""]
            out += ["- %s%s" % (os.path.basename(p), "" if title == "Newly match" else ": " + got[p][:180]) for p in paths]
    for title, key in (("Differ", "DIFF"), ("No result", "NONE")):
        out += ["", "## %s (name, first difference)" % title, ""]
        out += ["- %s: %s" % (r["name"], of(r)[:180]) for r in sorted(one, key=lambda r: r["name"]) if of(r).startswith(key)]
    open(W + "/full-replay-%s.md" % HASH, "w").write("\n".join(out) + "\n")


def drive():
    os.makedirs(W, exist_ok=True)
    if os.path.exists(W + "/done"):
        os.remove(W + "/done")
    if not os.path.exists(W + "/list.txt"):
        catalogue_update()
        todo = [H + "/" + r["path"] for r in rows() if r["status"] == "valid"]
        todo = [p for p in todo if os.path.exists(p) and "exam" not in p[len(H):].lower()]
        open(W + "/list.tmp", "w").write("\n".join(todo) + "\n")
        os.replace(W + "/list.tmp", W + "/list.txt")
    n = len(open(W + "/list.txt").read().split())
    for k in range((n + SLICE - 1) // SLICE):
        for attempt in range(3):
            if os.path.exists(W + "/piece_%d.tsv" % k):
                break
            start = time.time()
            subprocess.run(["sh", H + "/mac_slot.sh", sys.executable, "-I", os.path.abspath(__file__), BUILD,
                            "--piece", str(k), "--data", DATA], env=dict(os.environ, MAC_SLOT_DIR=H + "/.mac_runs"))
            print("piece %d of %d, %.0f s with the wait" % (k, (n + SLICE - 1) // SLICE, time.time() - start), flush=True)
    catalogue_update()
    report()
    open(W + "/done", "w").write("1\n")


def from_pc(args):
    """Copy the two scripts to the Mac, start the run there, wait, and bring the report back."""
    ssh = ["ssh", "-i", KEY, "-o", "BatchMode=yes", "-o", "ConnectTimeout=10", MAC]
    scp = ["scp", "-q", "-i", KEY, "-o", "BatchMode=yes"]
    name, w = short(args.build), "rrbtd6-full-replay/" + short(args.build)
    subprocess.run(ssh + ["mkdir -p rrbtd6-full-replay/tools %s && rm -f %s/done" % (w, w)], check=True)
    subprocess.run(scp + [os.path.abspath(__file__), CATALOGUE, MAC + ":rrbtd6-full-replay/tools/"], check=True)
    start = ("pgrep -f 'full_replay.py %s .*--run' >/dev/null || nohup caffeinate -is python3 -I rrbtd6-full-replay/tools/full_replay.py"
             " %s --run %s >> %s/driver.log 2>&1 < /dev/null &" % (args.build, args.build,
             "--against " + args.against if args.against else "", w))
    subprocess.run(ssh + [start], check=True)
    print("started on the Mac: ~/%s (this waits for the report; stopping it does not stop the run)" % w, flush=True)
    while subprocess.run(ssh + ["test -f %s/done" % w]).returncode:
        time.sleep(60)
    out = os.path.join(args.out, "full-replay-%s.md" % name)
    subprocess.run(scp + ["%s:%s/full-replay-%s.md" % (MAC, w, name), out], check=True)
    print("".join(open(out, encoding="utf-8").readlines()[:8]).strip())


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("build")
    ap.add_argument("--against", default="")
    ap.add_argument("--out", default=".")
    ap.add_argument("--run", action="store_true", help=argparse.SUPPRESS)      # the driver, on the Mac
    ap.add_argument("--piece", type=int, help=argparse.SUPPRESS)               # one piece, inside a slot
    ap.add_argument("--data", help=argparse.SUPPRESS)
    args = ap.parse_args()
    if args.piece is None and not args.run:
        return from_pc(args)
    set_build(args.build, args.against, args.data)
    if args.piece is None:
        return drive()
    os.makedirs(W, exist_ok=True)
    piece(args.piece)


if __name__ == "__main__":
    main()
