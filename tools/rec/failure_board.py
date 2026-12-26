#!/usr/bin/env python3
"""Failure board: one row per differing recording, grouped, from the compare results already kept on the Mac.

  python3 tools/rec/failure_board.py [--out DIR] [--rerecord rerecord_58_2.txt]      (runs on the Mac, about a minute)
  sh tools/rec/failure_board.sh                                                      (from the PC: runs it there, copies to the shared path)

Source: ~/.cache/rrbtd6-compare/<exe>-<key>-<n>/<set>/<rec>.rec = the output line of every replay. Only builds that are
pure pubsync ("<hash> = pubsync + pubsync" in ~/rrbtd6-train/bin/<hash>.src) count; per build the cache folder with the most
results is taken as its plain (no NO_ switch) run. Per recording the newest such result wins; without one it is "no fresh result".
Each real file counts once (many sets are links). Outdated = *_old sets without a "# seed" line, the names in rerecord_58_2.txt.
Kind of first difference is read off the summary line (the cache keeps no roundTime): weapons (tower/attack), state, bloon, position.
Writes DIR/board.md (totals, owners, top groups, tower lifts, changes against the last board), DIR/table.tsv, DIR/board.json.
"""
import argparse, collections, json, os, re, sys, time

HOME = os.path.expanduser("~")
CACHE = HOME + "/.cache/rrbtd6-compare"
TRAIN = HOME + "/rrbtd6-train/bin"
PENDING = HOME + "/rrbtd6-regress/research/dumps/recordings/pending"

OWNERS = [  # token prefix -> owner (docs/dev/WORKING_FAST.md "Who owns what", 2026-12-22)
    ("etienne", "recorder"),
    ("hr", "sim-heroes-maps"), ("map", "sim-heroes-maps"), ("hero", "sim-heroes-maps"), ("beast", "sim-heroes-maps"),
    ("village", "sim-heroes-maps"), ("sub", "sim-heroes-maps"), ("bucc", "sim-heroes-maps"), ("mapmech", "sim-heroes-maps"),
    ("druid", "sim-knowledge"), ("sky", "sim-knowledge"), ("ice", "sim-knowledge"), ("mermonkey", "sim-knowledge"),
    ("silas", "sim-knowledge"), ("mk", "sim-knowledge"), ("mkt", "sim-knowledge"),
    ("ace", "sim-types"), ("heli", "sim-types"), ("engineer", "sim-types"), ("desperado", "sim-types"),
    ("sniper", "sim-types"), ("types", "sim-types"),
    ("scrapper", "sim-modes"), ("boomerang", "sim-modes"), ("bomb", "sim-modes"), ("mortar", "sim-modes"),
    ("dartling", "sim-modes"), ("ninja", "sim-modes"),
    ("super", "sim-combo2"), ("wizard", "sim-combo2"), ("alch", "sim-combo2"), ("alchemist", "sim-combo2"),
    ("tack", "sim-combo2"), ("glue", "sim-combo2"), ("dart", "sim-combo2"),
    ("boss", "sim-bosses"), ("spike", "sim-bosses"), ("farm", "sim-bosses"), ("bad", "sim-bosses"),
    ("quincy", "sim-heroes-maps"), ("gwen", "sim-heroes-maps"), ("gwendolin", "sim-heroes-maps"), ("obyn", "sim-heroes-maps"),
    ("adora", "sim-heroes-maps"), ("benjamin", "sim-heroes-maps"), ("churchill", "sim-heroes-maps"), ("ezili", "sim-heroes-maps"),
    ("pat", "sim-heroes-maps"), ("brickell", "sim-heroes-maps"), ("sauda", "sim-heroes-maps"), ("psi", "sim-heroes-maps"),
    ("geraldo", "sim-heroes-maps"), ("corvus", "sim-heroes-maps"), ("rosalia", "sim-heroes-maps"), ("jones", "sim-heroes-maps"),
    ("dand", "sim-heroes-maps"), ("fg", "agents(fullgame)"), ("lg", "agents(random)"), ("rt", "agents(random)"), ("md", "sim-modes"),
    ("blastapopoulos", "sim-bosses"), ("bloonarius", "sim-bosses"), ("vortex", "sim-bosses"), ("dreadbloon", "sim-bosses"),
    ("phayze", "sim-bosses"), ("lych", "sim-bosses"), ("paragon", "agents(paragons)"), ("fullgame", "agents(fullgame)"), ("reaim", "agents(reaim)"),
]
OWN = dict(OWNERS)
SKIP = {"l", "t", "r", "v", "a", "mk", "off", "on", "team", "cargo", "quad", "ravine", "l5", "l10", "l15", "l20", "prev", "old",
        "new", "base", "more", "combo", "cmb", "hm", "tsky", "reg", "zz", "mix1", "mix2", "freeze", "all", "hard"}


def real_name(name):
    """The recording's own name: 'more_combo1__cmb0505_ice_druid' -> 'cmb0505_ice_druid'."""
    n = name.split("__")[-1]
    return re.sub(r"^(more_)?combo\d+_(?=cmb)", "", n)


def tokens(name):
    """Tower / hero words of a recording name (digits, tier marks and set prefixes dropped)."""
    out = []
    name = real_name(name)
    for t in re.split(r"[_.]+", name.lower()):
        if not t or t.isdigit() or re.fullmatch(r"(l|t|r|v|a)\d+.*", t) or re.fullmatch(r"(cmb\d+|combo\d*|mix\d)", t) or t in SKIP:
            continue
        out.append(t)
    return out


def tier(name):
    m = re.findall(r"(?:^|_)(\d{3})(?:_|$)", name)
    if m:
        return m[0]
    m = re.findall(r"(?:^|_)(l\d+)(?:_|$)", name)
    return m[0] if m else "-"


def owner(setname, name):
    lo = real_name(name).lower()
    if "etienne" in lo:
        return "recorder"
    if lo.startswith(("hr_", "map_", "hero")) or setname.startswith(("hero", "_hm", "mapmech", "map_")):
        return "sim-heroes-maps"
    if setname.startswith(("gaps_boss", "boss")):
        return "sim-bosses"
    for t in tokens(lo):
        if t in OWN:
            return OWN[t]
    for pre, o in OWNERS:
        if lo.startswith(pre):
            return o
    return "unassigned"


def kind(line):
    """From 'DIFF  n: F frames, bloon frames differing B, position frames differing P, list order frames differing L, weapons ..., state frames differing S'."""
    m = re.search(r"bloon frames differing (\d+), position frames differing (\d+), list order frames differing (\d+), weapons (.*?), state frames differing (\d+)", line)
    if not m:
        return "other", ""
    b, p, l, w, s = int(m[1]), int(m[2]), int(m[3]), m[4], int(m[5])
    wd = ""
    if not w.startswith("same"):
        mm = re.match(r"(tower \d+ weapon \d+): (\d+) vs (\d+) throws", w)
        wd = mm[1] if mm else w[:30]
        return "weapons(tower/attack)", wd
    if b > 0:
        return "bloon", ""
    if p > 0:
        return "position-only", ""
    if s > 0:
        return "state(cash/other)", ""
    return "other", ""


def pure_pubsync_builds():
    out = {}
    try:
        names = os.listdir(TRAIN)
    except OSError:
        return out
    for f in names:
        if f.endswith(".src"):
            try:
                first = open(os.path.join(TRAIN, f), errors="replace").readline()
            except OSError:
                continue
            if re.search(r"= pubsync \+ (pubsync )?\(", first):
                out[f[:-4]] = os.path.getmtime(os.path.join(TRAIN, f))
    return out


def newest_pure_build(pure):
    return max(pure, key=lambda e: pure[e]) if pure else None


def load_history(path):
    h = {}
    if os.path.exists(path):
        for l in open(path, errors="replace"):
            f = l.rstrip("\n").split("\t")
            if len(f) >= 5:
                h[(f[0], f[1], f[2])] = (float(f[3]), f[4])
    return h


def first_diffs(a, rows_file):
    """--first <pattern>: the 10 shortest differing recordings whose name / group / tower matches, replayed on the newest pure
    pubsync build through the Mac's short line; prints each one's earliest difference with its roundTime."""
    import subprocess
    pure = pure_pubsync_builds()
    exe = newest_pure_build(pure)
    pat = a.first.lower()
    rows = []
    for l in open(rows_file, errors="replace").read().splitlines()[1:]:
        f = l.split("\t")
        grp = "/".join([f[3], (f[5].split(",")[0] if f[5] else "?"), f[6]]).lower()
        if pat in grp or pat in f[0].lower() or pat in f[2].lower():
            rows.append((int(f[7]), len(f[5].split(",")), f))
    rows.sort(key=lambda r: (r[1], r[0]))
    seen, uniq = set(), []
    for r in rows:
        k = r[2][9] if len(r[2]) > 9 and r[2][9] else r[2][1] + "/" + r[2][0]
        if k not in seen:
            seen.add(k)
            uniq.append(r)
    rows = uniq[:10]
    data = HOME + "/rrbtd6-data/current"
    env = dict(os.environ, RRBTD6_TEST_EXE=TRAIN + "/" + exe, RRBTD6_REC_DATA=os.path.realpath(data),
               MAC_SLOT_DIR=HOME + "/.mac_short", MAC_SLOTS="1", RRBTD6_JOBS="5", RRBTD6_NO_CACHE="1")
    print("first differences on build %s, data %s" % (exe, os.path.basename(os.path.realpath(data))))
    for _, _, f in rows:
        real = f[9] if len(f) > 9 else ""
        rel = "pending/" + real if real else "pending/%s/%s.rec" % (f[1], f[0])
        out = subprocess.run(["sh", HOME + "/mac_slot.sh", "sh", "tools/rec/compare.sh", "--one", rel], cwd=HOME + "/rrbtd6-train",
                             env=env, capture_output=True, text=True).stdout
        if out.startswith("MATCH"):
            print("%-45s now MATCH" % f[0])
            continue
        rts = []
        for key in ("state", "bloon", "position", "list order"):
            m = re.search(r"first %s difference[^\n]*? at roundTime (\d+)" % key, out)
            if m:
                rts.append("%s@%s" % (key.split()[0], m.group(1)))
        st = re.search(r"first state difference[^:]*: ([^\n]{0,110})", out)
        wp = re.search(r"(tower \d+ weapon \d+: \d+ vs \d+ throws[^;\n]{0,60})", out)
        print("%-45s %s%s%s" % (f[0], " ".join(rts) or "(no roundTime in output)", ("  | " + st.group(1)) if st else "",
                                ("  | " + wp.group(1)) if wp else ""))


def ingest(a):
    pure = pure_pubsync_builds()
    hp = os.path.join(a.out, "history.tsv")
    hist = load_history(hp)
    bt = pure.get(a.build) or time.time()
    n = 0
    with open(hp, "a") as hf:
        for fn in sorted(os.listdir(a.ingest)):
            for l in open(os.path.join(a.ingest, fn), errors="replace"):
                if "|" not in l:
                    continue
                path, line = l.rstrip("\n").split("|", 1)
                if not line.startswith(("MATCH", "DIFF")) or not path.startswith(PENDING + "/"):
                    continue
                rel = path[len(PENDING) + 1:]
                st, nm = rel.split("/", 1)[0], os.path.basename(rel)[:-4]
                if (st, nm, a.build) in hist:
                    continue
                hist[(st, nm, a.build)] = (bt, line)
                hf.write("%s\t%s\t%s\t%.0f\t%s\n" % (st, nm, a.build, bt, line[:300].replace("\t", " ")))
                n += 1
    print("ingested %d results for build %s" % (n, a.build))


def notrun_list(a):
    pure = pure_pubsync_builds()
    hist = load_history(os.path.join(a.out, "history.tsv"))
    done = set()
    for (st, nm, exe) in hist:
        done.add(os.path.realpath(os.path.join(PENDING, st, nm + ".rec")))
    skip = set(x for x in a.skip.split(",") if x)
    per = collections.defaultdict(list)
    seen = set()
    for s in sorted(os.listdir(PENDING)):
        d = os.path.join(PENDING, s)
        if not os.path.isdir(d) or s in skip or s.startswith("mpq_") or s == "fullgame_hard":
            continue
        for f in sorted(os.listdir(d)):
            if f.endswith(".rec"):
                real = os.path.realpath(os.path.join(d, f))
                if real in done or real in seen or not real.startswith(PENDING + "/"):
                    continue
                seen.add(real)
                per[s].append(real)
    out = []
    for i in range(0, max((len(v) for v in per.values()), default=0), 25):
        for s in sorted(per, key=lambda k: len(per[k])):
            out += per[s][i:i + 25]
    open(a.notrun_list, "w").write("\n".join(out) + "\n")
    print("%d recordings without a result in %d sets" % (len(out), len(per)))


def firsts_list(a):
    rows = open(os.path.join(a.out, "table.tsv"), errors="replace").read().splitlines()[1:]
    seen, out = set(), []
    for l in rows:
        f = l.split("\t")
        if len(f) < 10 or not f[9]:
            continue
        k = real_name(f[0])
        if k in seen:
            continue
        seen.add(k)
        out.append((int(f[7]), os.path.join(PENDING, f[9])))
    out.sort()
    open(a.firsts_list, "w").write("\n".join(p for _, p in out) + "\n")
    print("%d differing unique recordings" % len(out))


def firsts_parse(a):
    """Raw blocks (one per recording, as the test program prints them) -> firsts.tsv: first difference of every kind and the tower that throws first."""
    out = open(os.path.join(a.out, "firsts.tsv"), "w")
    out.write("name\tfirst_kind\tfirst_rt\tcash_delta\tcash_game\thealth\tpierce\tfirst_weapon_tower\ttower_type\tpops_top_tower\tpos_class\tpos_gap\n")
    n = 0
    for fn in sorted(os.listdir(a.firsts_dir)):
        t = open(os.path.join(a.firsts_dir, fn), errors="replace").read()
        nm = fn[:-4] if fn.endswith(".txt") else fn
        rts = {}
        for key in ("state", "bloon", "position", "list order"):
            m = re.search(r"first %s difference[^\n]*? at roundTime (\d+)" % key, t)
            if m:
                rts[key.split()[0]] = int(m[1])
        if not rts:
            continue
        fk = min(rts, key=lambda k: (rts[k], ["state", "bloon", "position", "list"].index(k)))
        st = re.search(r"first state difference[^:\n]*: ([^\n]*)", t)
        st = st.group(1) if st else ""
        cd = ""; cg = ""
        m = re.search(r"cash game ([\d.]+) clone ([\d.]+)", st)
        if m:
            d = float(m[1]) - float(m[2])
            cd = "%+.0f" % d if abs(d) >= 1 else "%+.2f" % d
            cg = "game_more" if d > 0 else "clone_more"
        hl = re.search(r"health Some\(\(\"(\w+)\"", st)
        pr = "pierce" if "pierce" in st else ""
        types = re.findall(r"^\s+tower (\w+) \[[\d, ]*\] pops (\d+)", t, re.M)
        wt = re.search(r"tower (\d+) weapon \d+: \d+ vs \d+ throws", t)
        wti = int(wt[1]) if wt else -1
        ttype = types[wti][0] if 0 <= wti < len(types) else ""
        top = max(types, key=lambda x: int(x[1]))[0] if types else ""
        pc, pg = "", ""
        pm = re.search(r"first position difference[^\n]*?only in game (\[.*?\]), only in clone (\[.*)", t)
        if pm:
            pts = lambda x: [(a, float(b), float(c)) for a, b, c in re.findall(r'\("(\w+)", ([-\d.e]+), ([-\d.e]+)\)', x)]
            g, c_ = pts(pm[1]), pts(pm[2])
            if g and c_:
                gaps = [min((((x - x2) ** 2 + (y - y2) ** 2) ** 0.5 for k2, x2, y2 in c_ if k2 == k), default=999) for k, x, y in g]
                m = max(gaps)
                pg = "%.4g" % m
                pc = "same-count last-digit" if m < 0.01 and len(g) == len(c_) else "small(<1)" if m < 1 else "offset(>=1)"
                if len(g) != len(c_):
                    pc += ",count %d vs %d" % (len(g), len(c_))
            elif g or c_:
                pc = "only in game" if g else "only in clone"
                pg = str(len(g) or len(c_))
        out.write("\t".join(map(str, [nm, fk, rts[fk], cd, cg, hl[1] if hl else "", pr, wti, ttype, top, pc, pg])) + "\n")
        n += 1
    out.close()
    print("parsed %d recordings" % n)


OWNLIST_HEAD = "name | first kind | roundTime | first tower | detail"


def owner_lists(a):
    """Per-owner name lists from table.tsv (owner, frames) and firsts.tsv: shortest recording first within a group, groups = first throwing tower,
    first kind, early round times on top; position-only ones with the size of the first gap."""
    tb = {}
    for l in open(os.path.join(a.out, "table.tsv"), errors="replace").read().splitlines()[1:]:
        f = l.split("\t")
        if len(f) >= 10:
            tb[f[0]] = f
    fr = {l.split("\t")[0]: l.rstrip("\n").split("\t") for l in open(os.path.join(a.out, "firsts.tsv")).read().splitlines()[1:]}
    by = collections.defaultdict(list)
    seen = set()
    ex = set()
    if a.exclude:
        for w in open(a.exclude, errors="replace").read().split():
            ex.add(w); ex.add(w.split("__")[-1])
    for nm, f in fr.items():
        if nm in ex or nm.split("__")[-1] in ex:
            continue
        if nm not in tb or len(f) < 12:
            continue
        r = tb[nm]
        k = real_name(nm)
        if k in seen:
            continue
        seen.add(k)
        by[r[2]].append((r, f))
    os.makedirs(os.path.join(a.out, "owners"), exist_ok=True)
    for ow, items in by.items():
        grp = collections.defaultdict(list)
        for r, f in items:
            grp[(f[8] or "(no throw gap)", f[1])].append((int(f[2]), int(r[7] or 0), r[0], f))
        md = ["# %s: %d differing recordings by first difference (build and data of firsts.tsv)\n" % (ow, len(items))]
        for (tw, kd), v in sorted(grp.items(), key=lambda kv: (min(x[0] for x in kv[1]), kv[0])):
            v.sort(key=lambda x: (x[1], x[0]))
            md.append("## %s / first kind %s: %d (earliest roundTime %d)\n" % (tw, kd, len(v), min(x[0] for x in v)))
            for rt, fr_, nm, f in v[:40]:
                d = []
                if f[3]: d.append("cash %s" % f[3])
                if f[5]: d.append("health %s" % f[5])
                if f[6]: d.append("pierce")
                if f[10]: d.append("pos %s gap %s" % (f[10], f[11]))
                md.append("- %s  rt %d  frames %d  %s" % (nm, rt, fr_, "; ".join(d)))
            if len(v) > 40:
                md.append("- ... %d more" % (len(v) - 40))
            md.append("")
        open(os.path.join(a.out, "owners", ow.replace("(", "_").replace(")", "") + ".md"), "w").write("\n".join(md))
    print("lists for %s" % ", ".join(sorted(by)))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=HOME + "/failure_board")
    ap.add_argument("--rerecord", default=None)
    ap.add_argument("--notrun-list", default=None, help="write the real paths of recordings without any pure-pubsync result: 25 of every set, then the rest")
    ap.add_argument("--skip", default="", help="comma list of sets to leave out of --notrun-list")
    ap.add_argument("--firsts-list", default=None, help="write the real paths of the differing recordings (one per real file, no copies) for firsts_idle.sh")
    ap.add_argument("--firsts-dir", default=None, help="parse the raw report blocks in DIR into firsts.tsv")
    ap.add_argument("--exclude", default=None, help="file of names (any whitespace) to leave out of --lists; a 'set__name' also excludes 'name'")
    ap.add_argument("--lists", action="store_true", help="per-owner name lists from table.tsv + firsts.tsv into OUT/owners/")
    ap.add_argument("--ingest", default=None, help="DIR of result files ('<abs path>|MATCH/DIFF line') to add to history.tsv")
    ap.add_argument("--build", default=None)
    ap.add_argument("--first", default=None, help="replay the 10 shortest recordings of a group / tower / name pattern")
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    if a.first:
        return first_diffs(a, os.path.join(a.out, "table.tsv"))
    if a.lists:
        return owner_lists(a)
    if a.ingest:
        return ingest(a)
    if a.firsts_list:
        return firsts_list(a)
    if a.firsts_dir:
        return firsts_parse(a)
    if a.notrun_list:
        return notrun_list(a)
    t0 = time.time()
    pure = pure_pubsync_builds()
    # 1. the kept results of pure pubsync builds -> history.tsv (never deleted): set, name, build, build time, result line
    hist_path = os.path.join(a.out, "history.tsv")
    hist = load_history(hist_path)
    best = {}
    for d in os.listdir(CACHE):
        exe = d.split("-")[0]
        if exe not in pure:
            continue
        n = 0
        for s in os.scandir(os.path.join(CACHE, d)):
            if s.is_dir():
                n += sum(1 for _ in os.scandir(s.path))
        if n > best.get(exe, (0, ""))[0]:
            best[exe] = (n, d)
    added = 0
    with open(hist_path, "a") as hf:
        for exe, (n, d) in best.items():
            for s in os.scandir(os.path.join(CACHE, d)):
                if not s.is_dir():
                    continue
                for f in os.scandir(s.path):
                    if not f.name.endswith(".rec") or (s.name, f.name[:-4], exe) in hist:
                        continue
                    try:
                        line = open(f.path, errors="replace").readline().rstrip().replace("\t", " ")[:300]
                    except OSError:
                        continue
                    if not line.startswith(("MATCH", "DIFF")):
                        continue
                    hist[(s.name, f.name[:-4], exe)] = (pure[exe], line)
                    hf.write("%s\t%s\t%s\t%.0f\t%s\n" % (s.name, f.name[:-4], exe, pure[exe], line))
                    added += 1
    # 2. newest result per real file (by build time), from the whole history
    res = {}   # real file -> (btime, exe, set, name, line)
    for (st, nm, exe), (bt, line) in hist.items():
        real = os.path.realpath(os.path.join(PENDING, st, nm + ".rec"))
        if real not in res or bt > res[real][0]:
            res[real] = (bt, exe, st, nm, line)
    rerec = set()
    if a.rerecord and os.path.exists(a.rerecord):
        for l in open(a.rerecord, errors="replace"):
            m = re.match(r"([A-Za-z0-9_.\-]+):", l)
            if m and not l.startswith("#"):
                rerec.add(m[1])
    allreal = {}
    for s in os.scandir(PENDING):
        if s.is_dir():
            for f in os.scandir(s.path):
                if f.name.endswith(".rec"):
                    allreal.setdefault(os.path.realpath(f.path), s.name)
    rows, outdated, match = [], [], 0
    mset = collections.Counter()
    for real, (mt, exe, st, nm, line) in res.items():
        old = bool(re.search(r"_old(_|$)", nm)) or st.endswith("_old") or real_name(nm) in rerec or nm in rerec
        if old and os.path.exists(real):
            try:
                head = open(real, "rb").read(4000).decode("latin-1")
            except OSError:
                head = ""
            if "# seed" in head and not (real_name(nm) in rerec or nm in rerec):
                old = False   # an _old set's recording with a seed line still matches (druid_052_prev)
        if old:
            outdated.append(nm)
            continue
        if line.startswith("MATCH"):
            match += 1
            mset[allreal.get(real, st)] += 1
            continue
        if not line.startswith("DIFF"):
            continue
        k, wd = kind(line)
        fr = re.search(r": (\d+) frames", line)
        tk = tokens(nm)
        rows.append(dict(name=nm, set=st, set2=allreal.get(real, st), build=exe, owner=owner(st, nm), kind=k, detail=wd, towers=tk,
                         tier=tier(nm), frames=int(fr[1]) if fr else 0, line=line[:200],
                         real=os.path.relpath(real, PENDING) if real.startswith(PENDING) else ""))
    sizes = collections.Counter(allreal.values())
    dset = collections.Counter(r["set2"] for r in rows)
    est_m = est_n = 0.0
    nosample = []
    for st_, sz in sizes.items():
        ran = mset[st_] + dset[st_]
        if ran:
            est_m += sz * mset[st_] / ran
            est_n += sz
        else:
            nosample.append(st_)
    notrun = collections.Counter(s for r, s in allreal.items() if r not in res)
    nores = sum(notrun.values())
    total = match + len(rows)
    groups = collections.defaultdict(list)
    for r in rows:
        groups[(r["kind"], r["towers"][0] if r["towers"] else "?", r["tier"])].append(r)
    top = sorted(groups.items(), key=lambda kv: -len(kv[1]))
    byowner = collections.Counter(r["owner"] for r in rows)
    bykind = collections.Counter(r["kind"] for r in rows)
    dcount, mcount = collections.Counter(), collections.Counter()
    for r in rows:
        for t in set(r["towers"]):
            dcount[t] += 1
    for real, (mt, exe, st, nm, line) in res.items():
        if line.startswith("MATCH") and not re.search(r"_old(_|$)", nm) and nm not in rerec:
            for t in set(tokens(nm)):
                mcount[t] += 1
    lift = []
    nd, nm_ = max(len(rows), 1), max(match, 1)
    for t, c in dcount.items():
        if c >= 5:
            lift.append((t, c, mcount[t], (c / nd) / ((mcount[t] + 0.5) / nm_)))
    lift.sort(key=lambda x: -x[3])
    prev = {}
    pj = os.path.join(a.out, "board.json")
    if os.path.exists(pj):
        try:
            prev = json.load(open(pj))
        except Exception:
            prev = {}
    pd = set(prev.get("differ", []))
    cur = set(r["name"] for r in rows)
    newly_differ = sorted(cur - pd) if pd else []
    newly_match = sorted(pd - cur) if pd else []
    gone = sorted(set(prev.get("groups", [])) - set("|".join(map(str, k)) for k in groups)) if prev else []
    newest = newest_pure_build(pure)
    md = []
    md.append("# Failure board (%s)\n" % time.strftime("%Y-%m-%d %H:%M"))
    md.append("Pure-pubsync builds with results: %s; newest build %s. History table: %d results (+%d new)." % (
        ", ".join("%s(%d)" % (e, best[e][0]) for e in sorted(best, key=lambda e: -pure[e])[:8]) or "none", newest, len(hist), added))
    md.append("\n**Unique recordings with a result: %d. match %d, differ %d (%.1f%% match), outdated %d (counted apart), not run %d.**\n" % (
        total, match, len(rows), 100.0 * match / max(total, 1), len(outdated), nores))
    md.append("**Estimate over all recordings (each set's rate x its size; sets with no result yet excluded - %d sets, %d recordings): %.1f%% match of %d.**\n" % (
        len(nosample), sum(sizes[x] for x in nosample), 100.0 * est_m / max(est_n, 1), est_n))
    md.append("Kind is read off the summary line (no roundTime kept): weapons = a weapon's throws differ, bloon, position-only, state. "
              "`failure_board.sh --first <pattern>` replays a group's 10 shortest recordings for the roundTime.\n")
    md.append("## By owner\n" + "\n".join("- %s: %d" % kv for kv in byowner.most_common()))
    md.append("\n## By kind\n" + "\n".join("- %s: %d" % kv for kv in bykind.most_common()))
    fp = os.path.join(a.out, "firsts.tsv")
    if os.path.exists(fp):
        fr_ = {l.split("\t")[0]: l.rstrip("\n").split("\t") for l in open(fp).read().splitlines()[1:]}
        gcnt = collections.defaultdict(list)
        for r in rows:
            f = fr_.get(r["name"])
            if not f or len(f) < 10:
                continue
            mag = ""
            if f[3]:
                v = abs(float(f[3])); mag = "%s %s" % (f[3][0], "<=3" if v <= 3 else "<=25" if v <= 25 else ">25")
            gcnt[(f[1], mag or f[5] or f[6], f[8] or "-")].append(r["name"] + "@" + f[2])
        md.append("\n## By first difference (kind, cash sign+size or health type or pierce, tower type that throws differently first); %d of %d have a stored report\n" % (
            sum(len(v) for v in gcnt.values()), len(rows)) + "\n".join(
            "- %s / %s / %s: %d (e.g. %s)" % (k[0], k[1] or "-", k[2], len(v), ", ".join(v[:3])) for k, v in sorted(gcnt.items(), key=lambda kv: -len(kv[1]))[:40]))
    md.append("\n## Top 40 groups (kind / first tower / tier path), 3 examples (fewest towers, then fewest frames)\n")
    for (k, t, tr), rs in top[:40]:
        ex = sorted(rs, key=lambda r: (len(r["towers"]), r["frames"]))[:3]
        md.append("- %d  %s / %s / %s  [%s]  e.g. %s" % (len(rs), k, t, tr, ",".join(sorted(set(r["owner"] for r in rs))),
                                                         "; ".join("%s(%s)" % (r["name"], r["set"]) for r in ex)))
    md.append("\n## Tower lift (share of differing / share of matching, towers in >= 5 differing)\n" +
              "\n".join("- %s: %d differ, %d match, lift %.1f" % x for x in lift[:25]))
    md.append("\n## Not run (no result from a pure-pubsync build), per set: run these first in the full base\n" +
              "\n".join("- %s: %d" % kv for kv in notrun.most_common(60)))
    md.append("\n## Against the last board\n- newly differ: %d%s\n- newly match: %d%s\n- groups gone: %d" % (
        len(newly_differ), (" " + " ".join(newly_differ[:25])) if newly_differ else "", len(newly_match),
        (" " + " ".join(newly_match[:25])) if newly_match else "", len(gone)))
    runs = os.path.join(a.out, "runs.tsv")
    if not os.path.exists(runs):
        open(runs, "w").write("date\tnewest_build\tmatch\tdiffer\tnot_run\toutdated\n")
    open(runs, "a").write("%s\t%s\t%d\t%d\t%d\t%d\n" % (time.strftime("%Y-%m-%d %H:%M"), newest, match, len(rows), nores, len(outdated)))
    md.append("\n## History (runs.tsv)\n" + "\n".join("    " + l.rstrip() for l in open(runs).readlines()[-12:]))
    open(os.path.join(a.out, "board.md"), "w").write("\n".join(md) + "\n")
    with open(os.path.join(a.out, "table.tsv"), "w") as f:
        f.write("name\tset\towner\tkind\tdetail\ttower_tokens\ttier\tframes\tbuild\treal\n")
        for r in sorted(rows, key=lambda r: (r["owner"], r["kind"], r["name"])):
            f.write("\t".join(map(str, [r["name"], r["set"], r["owner"], r["kind"], r["detail"], ",".join(r["towers"]), r["tier"], r["frames"], r["build"], r["real"]])) + "\n")
    json.dump(dict(differ=sorted(cur), groups=["|".join(map(str, k)) for k in groups], time=time.time(), totals=[match, len(rows), len(outdated), nores]),
              open(pj, "w"))
    print("\n".join(md))


main()
