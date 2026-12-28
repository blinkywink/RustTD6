#!/usr/bin/env python3
"""The one catalogue of the recordings (docs/dev/RECORDINGS.md). They live on the Mac; on the PC every command
below runs there over ssh, with this file.

  python tools/rec/catalogue.py update   scan and write recordings.tsv (only new or changed files are read)
  python tools/rec/catalogue.py check    update, then fail on anything wrong
  python tools/rec/catalogue.py number   the match number: valid recordings only
  python tools/rec/catalogue.py backup   (PC) copy what the PC's backup lacks, verified by sha256
  python tools/rec/catalogue.py oldtars  (PC) checksum what the backup's .tar.gz files already hold (nothing unpacked to disk)
  (tidy only=pending/cat_,strays/: renames under those folders alone, which may run beside replays not reading them)
  python tools/rec/catalogue.py verify   (PC) read every backed-up content again and check its sha256
  python tools/rec/catalogue.py tidy [--go]   one name per content, strays copied in, everything in a set
  python tools/rec/catalogue.py undo <list>   take a tidy back

Nothing is ever deleted or moved. The exam (tools/mod/scenarios/exam and its recordings) is only counted: never
opened, never listed (the backup copies its files as bytes, unread).
"""
import collections, glob, gzip, hashlib, io, json, lzma, multiprocessing, os, re, shutil, subprocess, sys, tarfile, time

HOME = os.path.expanduser("~")
DUMPS = os.path.join(HOME, "rrbtd6-regress/research/dumps")
ROOT = os.path.join(DUMPS, "recordings")
OLD = os.path.join(HOME, "rrbtd6-old-recordings")
CATALOGUE = os.path.join(DUMPS, "recordings.tsv")
CACHE = os.path.join(DUMPS, "recordings_cache.json.gz")
BACKED = os.path.join(DUMPS, "recordings_backup.tsv")
NOTES = os.path.join(DUMPS, "recording_notes")          # not_counted.txt, remove.txt, superseded.txt, replaced.txt
RESULTS = os.path.join(HOME, "rrbtd6-recording-results.tsv")   # compare.sh appends: rel, build, data, line, time
EXAM_SCENARIOS = os.path.join(HOME, "rrbtd6-*/tools/mod/scenarios/exam")
STRAY_ROOTS = [HOME, "/private/tmp"]
GAME = "58.2"                        # a new game version: change this and add pending/_canary<its number>
CANARIES = {"58.1": "_canary581", "58.2": "_canary582"}
SKIP = {"target", "Library", ".Trash", ".cache", "node_modules", "local_extracted", "rrbtd6-data", "vendor", ".git"}
CAPTURE = re.compile(r"_fx|fxp|rot3d|hand_lvl|^menu_|\.partial\.")
ADDR = re.compile(rb"0x18[0-9a-f]{7}\b")
COLUMNS = "name path sets copies game known_by date seed map mode difficulty scenario size sha status reason build data result backed_up".split()


# --- reading one file ------------------------------------------------------------------------------------------

def opened(path):
    with open(path, "rb") as f:
        magic = f.read(6)
    if magic == b"\xfd7zXZ\x00":
        return lzma.open(path, "rb")
    if magic[:2] == b"\x1f\x8b":
        return gzip.open(path, "rb")
    if magic[:4] == b"\x28\xb5\x2f\xfd":
        import zstandard
        return zstandard.ZstdDecompressor().stream_reader(open(path, "rb"), closefd=True)
    return open(path, "rb")


def scan(path):
    """sha256 and size of the content (unpacked), the header's fields and the native addresses of its first draws."""
    h, size, head, addresses, lines = hashlib.sha256(), 0, b"", set(), 0
    try:
        with opened(path) as f:
            while True:
                block = f.read(1 << 20)
                if not block:
                    break
                h.update(block)
                size += len(block)
                if len(head) < (4 << 20):
                    head += block
    except Exception as e:       # a cut or damaged file: still listed, by its bytes
        with open(path, "rb") as f:
            raw = f.read()
        return path, {"sha": hashlib.sha256(raw).hexdigest(), "size": len(raw), "broken": type(e).__name__}
    info = {"sha": h.hexdigest(), "size": size}
    for i, line in enumerate(head.split(b"\n", 30000)[:30000]):
        if i < 400 and line.startswith(b"# seed "):
            info["seed"] = line[7:].strip().decode("utf-8", "replace")
        elif i < 400 and line.startswith(b"# SimRecorder "):
            text = line[14:].decode("utf-8", "replace")
            info["scenario"] = text.split(" ")[0]
            for key in ("map", "mode", "difficulty"):
                m = re.search(r"\b%s=(\S+)" % key, text)
                if m:
                    info[key] = m.group(1)
        if b" @ 0x" in line and lines < 1500:
            lines += 1
            addresses.update(ADDR.findall(line))
    info["addresses"] = sorted(a.decode() for a in addresses)
    return path, info


# --- finding files ---------------------------------------------------------------------------------------------

def exam_stems():
    """Names of the exam's scenarios, to leave its recordings unopened. Held in memory only."""
    return {f[:-5] for d in glob.glob(EXAM_SCENARIOS) for _, _, fs in os.walk(d) for f in fs if f.endswith(".json")}


def is_exam(path, stems):
    name = os.path.basename(path)
    return "exam" in path[len(HOME):].lower() or name.split(".")[0] in stems


def under(path, root):
    return path == root or path.startswith(root + os.sep)


def find():
    """(files {real path: place}, links [(link, target)], exam real paths)."""
    stems, files, links, exam = exam_stems(), {}, [], set()
    root, old = os.path.realpath(ROOT), os.path.realpath(OLD)

    def walk(top, place):
        for d, dirs, names in os.walk(top):
            if place == "stray":
                dirs[:] = [x for x in dirs if x not in SKIP and not x.startswith("rrbtd6-data")
                           and os.path.realpath(os.path.join(d, x)) not in (root, old)]
            for n in names + [x for x in dirs if os.path.islink(os.path.join(d, x))]:
                p = os.path.join(d, n)
                if os.path.islink(p):
                    if place != "stray" and (n.endswith(".rec") or os.path.isdir(p)):
                        links.append((p, os.path.realpath(p)))
                elif n.endswith(".rec"):
                    real = os.path.realpath(p)
                    if is_exam(real, stems):
                        exam.add(real)
                    else:
                        files.setdefault(real, place)

    walk(root, "root")
    walk(old, "old")
    for top in STRAY_ROOTS:
        if os.path.isdir(top):
            walk(os.path.realpath(top), "stray")
    links = [(a, b) for a, b in links if not is_exam(a, stems) and not is_exam(b, stems)]
    return files, links, exam


def load_cache():
    try:
        with gzip.open(CACHE, "rt", encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return {}


def scan_all(files):
    cache, todo, out = load_cache(), [], {}
    stamp = {p: [os.stat(p).st_size, os.stat(p).st_mtime_ns] for p in files}
    for p in files:
        hit = cache.get(p)
        if hit and hit[0] == stamp[p]:
            out[p] = hit[1]
        else:
            todo.append(p)
    if todo:
        print("reading %d new or changed files" % len(todo), file=sys.stderr, flush=True)
        if len(todo) > 8 and hasattr(os, "fork"):
            with multiprocessing.get_context("fork").Pool(6) as pool:
                out.update(pool.imap_unordered(scan, todo, chunksize=8))
        else:
            out.update(map(scan, todo))
    os.makedirs(DUMPS, exist_ok=True)
    with gzip.open(CACHE + ".part", "wt", encoding="utf-8", compresslevel=1) as f:
        json.dump({p: [stamp[p], out[p]] for p in files}, f)
    os.replace(CACHE + ".part", CACHE)
    return out


# --- the catalogue ---------------------------------------------------------------------------------------------

def notes(name):
    """{path: reason} of a note file: '<path>\\t<reason>' lines."""
    out = {}
    try:
        with open(os.path.join(NOTES, name), encoding="utf-8", errors="replace") as f:
            for line in f:
                if not line.startswith("#") and "\t" in line:
                    path, why = line.rstrip("\n").split("\t")[:2]
                    out[path] = why
    except OSError:
        pass
    return out


def results():
    """{path under recordings/: {build: (time, build, data, result)}}, the latest of each build."""
    out = {}
    try:
        with open(RESULTS, encoding="utf-8", errors="replace") as f:
            for line in f:
                x = line.rstrip("\n").split("\t")
                if len(x) == 5 and x[4].isdigit():
                    of = out.setdefault(x[0].replace("/", os.sep), {})      # (the file has "/", also on Windows)
                    if x[1] not in of or int(x[4]) >= of[x[1]][0]:
                        of[x[1]] = (int(x[4]), x[1], x[2], x[3])
    except OSError:
        pass
    return out


def set_of(path, root):
    parts = os.path.relpath(path, root).split(os.sep)
    if len(parts) == 1:
        return "top"
    if parts[0] == "pending" and len(parts) > 2:
        return parts[1]
    return ""


def rank(path, place, root):
    """Smaller is the better home."""
    s = set_of(path, root) if place == "root" else ""
    kind = {"root": 0, "old": 4, "stray": 5}[place]
    if place == "root":
        kind = 0 if s == "top" else 3 if not s else 2 if s.startswith("_") else 1
    return (kind, len(path), path)


def version(addresses, only):
    a = set(addresses)
    if not a:
        return "unknown", "no draw lines"
    score = sorted(((len(a & s), v) for v, s in only.items()), reverse=True)
    if score and score[0][0] > (score[1][0] if len(score) > 1 else 0):
        return score[0][1], "native addresses"
    return "other", "native addresses"


def build_rows():
    files, links, exam = find()
    info = scan_all(files)
    root = os.path.realpath(ROOT)
    seen = {}
    for v, folder in CANARIES.items():
        d = os.path.join(root, "pending", folder) + os.sep
        real = [p for p in files if p.startswith(d)] + [t for a, t in links if a.startswith(d) and t in info]
        seen[v] = set().union(*[set(info[p].get("addresses", ())) for p in real]) if real else set()
    only = {v: s - set().union(*[t for w, t in seen.items() if w != v], set()) for v, s in seen.items()}

    by_sha = collections.defaultdict(list)
    for p, place in files.items():
        by_sha[info[p]["sha"]].append((p, place))
    sets, broken = collections.defaultdict(set), []
    paths_of = collections.defaultdict(set)          # sha -> paths under recordings/ (results are per path)
    for a, target in links:
        if not os.path.exists(target):
            broken.append(a)
        elif os.path.isfile(target) and target in info:
            sha = info[target]["sha"]
            if under(a, root):
                paths_of[sha].add(os.path.relpath(a, root))
                if set_of(a, root):
                    sets[sha].add(set_of(a, root))
        elif os.path.isdir(target) and under(a, root) and set_of(os.path.join(a, "x"), root):
            for p, i in info.items():
                if os.path.dirname(p) == target:
                    sets[i["sha"]].add(set_of(os.path.join(a, "x"), root))
                    paths_of[i["sha"]].add(os.path.relpath(os.path.join(a, os.path.basename(p)), root))

    not_counted, removed, newer = notes("not_counted.txt"), notes("remove.txt"), notes("superseded.txt")
    replaced = notes("replaced.txt")                          # by content (sha), so a move cannot lose it
    last = results()
    backed = set()
    try:
        with open(BACKED, encoding="utf-8") as f:
            backed = {line.strip() for line in f}
    except OSError:
        pass
    rows = []
    for sha, copies in by_sha.items():
        copies.sort(key=lambda c: rank(c[0], c[1], root))
        home, place = copies[0]
        i = info[home]
        for p, pl in copies:
            if pl == "root":
                paths_of[sha].add(os.path.relpath(p, root))
                if set_of(p, root):
                    sets[sha].add(set_of(p, root))
        game, known = version(i.get("addresses", ()), only)
        name = os.path.basename(home)
        folders = os.path.relpath(home, root).split(os.sep) if place == "root" else []
        why_not = next((not_counted[p] for p, _ in copies if p in not_counted), "")
        if sha in replaced:
            status, reason = "old", replaced[sha]
        elif place == "old":
            status = "old"
            was = os.path.join(root, name)
            reason = removed.get(was) or "moved to " + os.path.relpath(os.path.dirname(home), os.path.realpath(OLD))
            if was in newer:
                reason += "; replaced by " + newer[was]
        elif any(re.match(r"_broken|pending_574|_old", x) for x in folders[:-1]):
            status, reason = "old", "in " + "/".join(folders[:-1])
        else:
            reason = ("stray copy only" if place == "stray" else "unreadable: " + i["broken"] if "broken" in i
                      else "no seed" if "seed" not in i else "version " + game if game != GAME
                      else "capture or partial" if CAPTURE.search(name) else why_not)
            status = "test-only" if reason else "valid"
        builds = {}
        for t in sorted(t for p in paths_of[sha] for t in last.get(p, {}).values()):
            builds[t[1]] = t
        got = max(builds.values(), default=None)
        rows.append({
            "name": name, "path": os.path.relpath(home, HOME), "sets": ",".join(sorted(sets[sha])),
            "copies": str(len(copies) - 1), "game": game, "known_by": known,
            "date": time.strftime("%Y-%m-%d", time.localtime(os.stat(home).st_mtime)),
            "seed": i.get("seed", ""), "map": i.get("map", ""), "mode": i.get("mode", ""),
            "difficulty": i.get("difficulty", ""), "scenario": i.get("scenario", ""), "size": str(i["size"]),
            "sha": sha, "status": status, "reason": reason, "build": got[1] if got else "",
            "data": got[2] if got else "", "result": got[3][:200].replace("\t", " ") if got else "",
            "backed_up": "yes" if sha in backed else "no", "_builds": {b: t[3] for b, t in builds.items()}})
    rows.sort(key=lambda r: (r["name"], r["sha"]))
    strays = sum(1 for p, pl in files.items() if pl == "stray")
    names = collections.defaultdict(set)
    for a, target in links:
        if target in info:
            names[os.path.basename(a)].add(info[target]["sha"])
    for p, place in files.items():
        if place == "root":
            names[os.path.basename(p)].add(info[p]["sha"])
    live = {r["sha"] for r in rows if r["status"] != "old"}
    extra = {"broken": sorted(broken), "strays": strays, "exam": len(exam),
             "clash": sorted(n for n, s in names.items() if len(s & live) > 1)}
    return rows, extra


def write(rows, extra):
    with open(CATALOGUE + ".part", "w", encoding="utf-8", newline="\n") as f:
        f.write("# recordings.tsv: written by tools/rec/catalogue.py, do not edit. Exam recordings: %d (not listed).\n" % extra["exam"])
        f.write("\t".join(COLUMNS) + "\n")
        for r in rows:
            f.write("\t".join(r[c] for c in COLUMNS) + "\n")
    os.replace(CATALOGUE + ".part", CATALOGUE)


def totals(rows, extra):
    c = collections.Counter(r["status"] for r in rows)
    return "%d contents: %s; exam %d (counted only)" % (
        len(rows), ", ".join("%s %d" % (k, c[k]) for k in ("valid", "test-only", "old")), extra["exam"])


def problems(rows, extra):
    valid = [r for r in rows if r["status"] == "valid"]
    return [
        ("same name, different content", extra["clash"]),
        ("broken links", extra["broken"]),
        ("in no set", [r["path"] for r in rows if r["status"] != "old" and not r["sets"] and r["reason"] != "stray copy only"]),
        ("valid, never replayed", [r["path"] for r in valid if not r["result"]]),
        ("without a backup", [r["path"] for r in rows if r["backed_up"] != "yes"]),
        ("only as a stray", [r["path"] for r in rows if r["reason"] == "stray copy only"]),
    ]


def homes(valid):
    """(one row per scenario, the number of second recordings): the same scenario and seed recorded again counts once, by
    its home recording (outside strays/, named as the scenario, else the newest)."""
    groups = collections.defaultdict(list)
    for r in valid:
        key = (r.get("scenario"), r.get("seed"), r.get("map"), r.get("mode"), r.get("difficulty"))
        groups[key if r.get("scenario") else r.get("sha", id(r))].append(r)
    one = [min(sorted(g, key=lambda r: r.get("date", ""), reverse=True),
               key=lambda r: ("/strays/" in r.get("path", ""), r.get("name") != "%s.rec" % r.get("scenario"))) for g in groups.values()]
    return one, len(valid) - len(one)


def number(rows, build=None):
    """The match number of one build (the one that replayed the most); other builds apart, never added up."""
    valid, seconds = homes([r for r in rows if r["status"] == "valid"])
    ran = collections.Counter(b for r in valid for b in r["_builds"])
    order = sorted(ran, key=lambda b: (-ran[b], b))

    def line(b):
        got = [r["_builds"][b] for r in valid if b in r["_builds"]]
        match = sum(1 for x in got if x.startswith("MATCH"))
        return "replayed %d (match %d, differ %d), not replayed %d" % (len(got), match, len(got) - match, len(valid) - len(got))

    build = build or (order[0] if order else "")
    out = "build %s, valid scenarios %d (%d second recordings not counted): %s" % (build or "none", len(valid), seconds, line(build))
    others = [b for b in order if b != build][:3]
    return out + "".join("\n  other build %s (not added): %s" % (b, line(b)) for b in others)


# --- tidy -------------------------------------------------------------------------------------------------------

TOWERS = ("dart boomerang bomb tack ice glue sniper sub bucc ace heli mortar dartling wizard super ninja alch druid merm"
          " farm spac village engineer beast desperado").split()
KINDS = (("rt_", "random"), ("lg_", "long"), ("hr_", "heroes"), ("map_", "maps"), ("mp_", "maps"), ("fg_", "fullgame"),
         ("boss", "bosses"), ("cov_", "coverage"), ("mode_", "modes"), ("combo", "combos"), ("more_", "combos"), ("x_", "interactions"))


def kind(name):
    for prefix, k in KINDS:
        if name.startswith(prefix):
            return k
    if re.search(r"_mk|knowledge", name):
        return "knowledge"
    first = name.split("_")[0].split(".")[0]
    return "tower_" + next(t for t in TOWERS if first.startswith(t)) if any(first.startswith(t) for t in TOWERS) else "other"


class Journal:
    """What tidy did, written before it is done; go=False only counts."""

    def __init__(self, go):
        self.count, self.file = collections.Counter(), None
        if go:
            self.path = os.path.join(DUMPS, "tidy_undo_%s.tsv" % time.strftime("%m%d_%H%M%S"))
            self.file = open(self.path, "w", encoding="utf-8", newline="\n")

    def note(self, *x):
        self.count[x[0]] += 1
        if self.file:
            self.file.write("\t".join(x) + "\n")
            self.file.flush()
        return self.file is not None


def suffixed(path, content, ver, date, taken):
    """X.rec -> X__<ver>_<mmdd>.rec beside it, the same content the same name, never on another's."""
    stem, n = os.path.basename(path)[:-4], 1
    while True:
        new = "%s__%s_%s%s.rec" % (stem, ver, date, "" if n == 1 else "_%d" % n)
        full = os.path.join(os.path.dirname(path), new)
        if taken.get(new, content) == content and not os.path.lexists(full):
            taken[new] = content
            return full
        n += 1


def rename_clashes(j, only=()):
    files, links, _ = find()
    info = scan_all(files)
    root = os.path.realpath(ROOT)
    rows = {r["sha"]: r for r in build_rows()[0]}
    named = collections.defaultdict(list)                     # name -> [(path, sha)]
    for p, place in files.items():
        if place == "root":
            named[os.path.basename(p)].append((p, info[p]["sha"]))
    for a, t in links:
        if t in info and a.endswith(".rec") and under(a, root):
            named[os.path.basename(a)].append((a, info[t]["sha"]))
    moved, taken, renames = {}, {}, []
    for name, paths in sorted(named.items()):
        shas = {s for _, s in paths}
        if len(shas) < 2:
            continue
        keeper = max(shas, key=lambda s: (rows[s]["status"] == "valid", rows[s]["status"] != "old", rows[s]["date"], s))
        for path, sha in paths:
            if sha != keeper:
                ver = {"58.1": "581", "58.2": "582", "other": "oth"}.get(rows[sha]["game"], "unk")
                new = suffixed(path, sha, ver, rows[sha]["date"][5:].replace("-", ""), taken)
                renames.append((path, new))
    if only:        # beside running replays: nothing they read, only paths under these folders of recordings/
        renames = [r for r in renames if os.path.relpath(r[0], root).startswith(only)]
    for old, new in renames:
        if not os.path.islink(old):
            moved[old] = new
    for old, new in renames:
        if old in moved and j.note("mv", old, new):
            os.rename(old, new)
    named_new = dict((a, b) for a, b in renames if a not in moved)
    for a, t in links:
        here = moved.get(a, a)
        where, to = named_new.get(a, here), moved.get(t, t)
        if (where, to) != (a, t) and os.path.islink(a):
            was = os.readlink(a)
            if j.note("link", a, was, where):
                os.remove(a)
                os.symlink(to if os.path.isabs(was) else os.path.relpath(to, os.path.realpath(os.path.dirname(where))), where)
    # Results and notes are by path: they follow their files.
    rel = {os.path.relpath(a, root).replace(os.sep, "/"): os.path.relpath(b, root).replace(os.sep, "/") for a, b in renames}
    for path, column, table in [(RESULTS, 0, rel)] + [(os.path.join(NOTES, n), 0, dict(moved))
                                                    for n in ("not_counted.txt", "remove.txt", "superseded.txt")]:
        try:
            with open(path, encoding="utf-8", errors="replace") as f:
                lines = f.read().split("\n")
        except OSError:
            continue
        out = []
        for line in lines:
            x = line.split("\t")
            x[column] = table.get(x[column], x[column])
            out.append("\t".join(x))
        if out != lines:
            keep = path + ".before_" + os.path.basename(getattr(j, "path", "tidy"))[:-4]
            if j.note("file", path, keep):
                os.replace(path, keep)
                with open(path, "w", encoding="utf-8", newline="\n") as f:
                    f.write("\n".join(out))


KEEP_FREE = 26e9          # bytes: the strays stop being copied under this
COMPRESSOR = os.path.join(HOME, "apfs_compress.py")     # the Mac's lossless in-place compressor


def copy_strays(j):
    rows, _ = build_rows()
    todo = []
    for r in rows:
        if r["reason"] != "stray copy only":
            continue
        source = os.path.normpath(os.path.join(HOME, r["path"]))
        where = os.path.dirname(source)
        where = os.path.relpath(where, HOME) if under(where, HOME) else where.lstrip("/\\").replace("private/", "")
        target = os.path.join(os.path.realpath(ROOT), "strays", where.replace(":", ""), r["name"])
        if not os.path.exists(target):
            todo.append((source, target))
    for at in range(0, len(todo), 50):
        if j.file and shutil.disk_usage(HOME).free < KEEP_FREE:
            print("under %d GB free: %d strays not copied yet" % (KEEP_FREE / 1e9, len(todo) - at))
            return
        made = []
        for source, target in todo[at:at + 50]:
            if j.note("new", target):
                os.makedirs(os.path.dirname(target), exist_ok=True)
                if sys.platform != "darwin" or subprocess.run(["cp", "-cp", source, target]).returncode:
                    shutil.copy2(source, target)
                made.append(target)
        if made and os.path.isfile(COMPRESSOR):
            subprocess.run([sys.executable, "-I", COMPRESSOR] + made, stdout=subprocess.DEVNULL)


def make_sets(j):
    """Valid-never-replayed and in-no-set contents: links under pending/cat_<what they are>/."""
    rows, _ = build_rows()
    root = os.path.realpath(ROOT)
    for r in rows:
        if r["status"] == "old" or r["reason"] == "stray copy only" or any(s.startswith("cat_") for s in r["sets"].split(",")):
            continue
        if r["sets"] and not (r["status"] == "valid" and not r["result"]):
            continue
        source = os.path.normpath(os.path.join(HOME, r["path"]))
        folder = os.path.join(root, "pending", "cat_" + kind(r["name"]))
        target = os.path.join(folder, r["name"])
        if os.path.lexists(target):
            target = target[:-4] + "__" + r["sha"][:6] + ".rec"
        if not os.path.lexists(target) and j.note("new", target):
            os.makedirs(folder, exist_ok=True)
            os.symlink(os.path.relpath(source, folder), target)


def replay_running():
    return sys.platform != "win32" and subprocess.run(["pgrep", "-f", "compare_recording"], stdout=subprocess.DEVNULL).returncode == 0


def tidy(go, only=()):
    if go and not only and replay_running():
        print("a replay is running: nothing moved")
        return 1
    j = Journal(go)
    rename_clashes(j, only)
    if not only:
        copy_strays(j)
        make_sets(j)
    print("tidy%s: %d files renamed, %d links follow, %d copies and set links added, %d lists rewritten%s" % (
        "" if go else " (nothing done; --go does it)", j.count["mv"], j.count["link"], j.count["new"], j.count["file"],
        "; undo list " + j.path if go else ""))
    return 0


def undo(path):
    with open(path, encoding="utf-8") as f:
        done = [line.rstrip("\n").split("\t") for line in f]
    for x in reversed(done):
        if x[0] == "new" and os.path.lexists(x[1]):
            os.remove(x[1])                       # only what tidy itself added: a copy or a link
        elif x[0] == "mv" and os.path.exists(x[2]):
            os.rename(x[2], x[1])
        elif x[0] == "link" and os.path.islink(x[3]):
            os.remove(x[3])
            os.symlink(x[2], x[1])
        elif x[0] == "file" and os.path.exists(x[2]):
            os.replace(x[2], x[1])
    print("undone: %d steps" % len(done))


# --- backup -----------------------------------------------------------------------------------------------------

def packed(path, broken):
    """The file's bytes as the backup keeps them: the content as xz (10-20x smaller than the plain text), or a
    damaged file as it is."""
    if broken:
        with open(path, "rb") as f:
            return f.read()
    with opened(path) as f:
        return lzma.compress(f.read(), preset=1)


def pack(exam=True):
    """(Mac) a tar on stdout of the contents named on stdin, in that order, packed, and of the exam's files as they are."""
    want = sys.stdin.read().split()
    where = collections.defaultdict(list)
    for path, (_, info) in load_cache().items():
        where[info["sha"]].append((path, "broken" in info))
    out = tarfile.open(fileobj=sys.stdout.buffer, mode="w|")

    def add(sha, data):
        member = tarfile.TarInfo("objects/%s/%s" % (sha[:2], sha))
        member.size = len(data)
        out.addfile(member, io.BytesIO(data))

    def first(sha):
        for path, broken in where[sha]:
            if os.path.isfile(path):          # (gone since the scan: another copy may do)
                return path, broken
    todo = [(s, first(s)) for s in want if first(s)]
    if len(todo) > 8 and hasattr(os, "fork"):
        # Packed by several processes, written in order; only a few ahead (the network is the slow part).
        with multiprocessing.get_context("fork").Pool(5) as pool:
            waiting = collections.deque()
            for sha, (path, broken) in todo:
                waiting.append((sha, pool.apply_async(packed, (path, broken))))
                if len(waiting) > 10:
                    add(waiting[0][0], waiting.popleft()[1].get())
            for sha, got in waiting:
                add(sha, got.get())
    else:
        for sha, (path, broken) in todo:
            add(sha, packed(path, broken))
    for path in sorted(find()[2]) if exam else ():
        out.add(path, "exam/" + os.path.relpath(path, HOME))
    out.close()


def backup_order():
    """(Mac) the contents, the most precious first: valid with one copy, valid, test-only, old."""
    with open(CATALOGUE, encoding="utf-8") as f:
        lines = [line.rstrip("\n").split("\t") for line in f if not line.startswith("#")]
    rows = [dict(zip(lines[0], x)) for x in lines[1:]]
    rank = {"valid": 1, "test-only": 2, "old": 3}
    rows.sort(key=lambda r: (0 if r["status"] == "valid" and r["copies"] == "0" else rank[r["status"]], r["path"]))
    return [r["sha"] for r in rows]


# --- the older .tar.gz backups -----------------------------------------------------------------------------------

def tar_shas(job):
    """(tar, [sha256 of every recording's content inside]); exam members are not read."""
    path, stems = job
    got = []
    with tarfile.open(path, mode="r|gz") as tar:
        for m in tar:
            name = m.name.lower()
            if not m.isfile() or not name.endswith(".rec") or "exam" in name or os.path.basename(m.name).split(".")[0] in stems:
                continue
            f = tar.extractfile(m)
            start = f.read(2)
            h = hashlib.sha256()
            if start == b"\x1f\x8b":
                data = gzip.decompress(start + f.read())
                h.update(data)
            else:
                h.update(start)
                for block in iter(lambda: f.read(1 << 20), b""):
                    h.update(block)
            got.append(h.hexdigest())
    return path, got


def old_tar_list(dest):
    try:
        with open(os.path.join(dest, "old_tars.tsv"), encoding="utf-8") as f:
            return [line.rstrip("\n").split("\t") for line in f]
    except OSError:
        return []


def oldtars(dest, stems):
    """Adds every unread .tar.gz's contents to old_tars.tsv (sha, tar), one tar at a time; -> unreadable tars."""
    done = {x[1] for x in old_tar_list(dest)}
    jobs = [(p, stems) for p in sorted(glob.glob(os.path.join(dest, "*.tar.gz"))) if os.path.basename(p) not in done]
    bad = []
    with multiprocessing.Pool(3) as pool, open(os.path.join(dest, "old_tars.tsv"), "a", encoding="utf-8", newline="\n") as out:
        pending = [(j[0], pool.apply_async(tar_shas, (j,))) for j in jobs]
        for n, (path, result) in enumerate(pending, 1):
            try:
                _, got = result.get()
            except Exception as e:
                bad.append("%s: %s" % (os.path.basename(path), type(e).__name__))
                continue
            out.writelines("%s\t%s\n" % (sha, os.path.basename(path)) for sha in got or ["-"])
            out.flush()
            if n % 20 == 0:
                print("read %d of %d tars" % (n, len(jobs)), flush=True)
    return bad


def sha_of(path):
    h = hashlib.sha256()
    with opened(path) as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def receive(stream, dest):
    """Unpack pack()'s tar under dest; -> the contents whose copy reads back with the right sha256."""
    good, bad = [], 0
    with tarfile.open(fileobj=stream, mode="r|") as tar:
        for m in tar:
            parts = m.name.split("/")
            if not m.isfile() or ".." in parts or parts[0] not in ("objects", "exam"):
                continue
            target = os.path.join(dest, *parts)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            data = tar.extractfile(m).read()
            with open(target + ".part", "wb") as f:
                f.write(data)
            if parts[0] == "objects":
                sha = parts[-1]
                try:
                    ok = sha_of(target + ".part") == sha
                except Exception:
                    ok = False
                ok = ok or hashlib.sha256(data).hexdigest() == sha
                if not ok:
                    bad += 1
                    continue
                good.append(sha)
            os.replace(target + ".part", target)
    if bad:
        print("%d copies did not verify (not kept as backed up)" % bad)
    return good


def ssh(args, **kw):
    """This file, run on the Mac."""
    with open(os.path.abspath(__file__), "rb") as f:
        source = f.read()
    cmd = ["ssh", "-o", "BatchMode=yes", "-i", os.path.join(HOME, ".ssh/verity_mac"), "evan@10.1.10.221",
           "nice python3 -I - " + " ".join(args)]
    return subprocess.run(cmd, input=source, **kw)


def repo_exam_stems():
    top = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "mod", "scenarios", "exam")
    return {f[:-5] for _, _, fs in os.walk(top) for f in fs if f.endswith(".json")}


def backup(dest):
    ssh(["update"], check=True)
    have = set(os.path.basename(p) for p in glob.glob(os.path.join(dest, "objects", "*", "*")) if not p.endswith(".part"))
    have |= {x[0] for x in old_tar_list(dest)}
    listed = ssh(["shas"], check=True, capture_output=True).stdout.decode().split()
    want = [s for s in listed if s not in have]
    print("backup: %d contents, %d already here, %d to copy" % (len(listed), len(listed) - len(want), len(want)), flush=True)
    os.makedirs(dest, exist_ok=True)
    mac = ["ssh", "-o", "BatchMode=yes", "-i", os.path.join(HOME, ".ssh/verity_mac"), "evan@10.1.10.221"]

    def mark(shas):
        done = sorted((have | set(shas)) & set(listed))
        subprocess.run(mac + ["cat > " + BACKED_REMOTE], input=("\n".join(done) + "\n").encode(), check=True)
        return done

    mark(())
    # (The script and the list cannot both come on stdin: they go over first.)
    with open(os.path.abspath(__file__), "rb") as f:
        subprocess.run(mac + ["cat > rrbtd6_catalogue_pack.py"], stdin=f, check=True)
    good = []
    for at in range(0, len(want), 500):             # portions: each is marked as it arrives
        want_file = os.path.join(dest, "want.txt")
        with open(want_file, "w", newline="\n") as f:
            f.write("\n".join(want[at:at + 500]))
        with open(want_file, "rb") as f:
            p = subprocess.Popen(mac + ["nice python3 -I rrbtd6_catalogue_pack.py pack" + (" noexam" if at else "")], stdin=f, stdout=subprocess.PIPE)
            good += receive(p.stdout, dest)
            if p.wait():
                sys.exit("the copy stopped; run it again")
        mark(good)
        print("copied %d of %d" % (min(at + 500, len(want)), len(want)), flush=True)
    done = mark(good)
    ssh(["update"], check=True)
    print("backed up: %d of %d contents in %s; not backed up: %d" % (len(done), len(listed), dest, len(listed) - len(done)))


def verify(dest):
    from concurrent.futures import ThreadPoolExecutor
    objects = [p for p in glob.glob(os.path.join(dest, "objects", "*", "*")) if not p.endswith(".part")]

    def ok(p):
        name = os.path.basename(p)
        try:
            if sha_of(p) == name:
                return True
        except Exception:
            pass
        with open(p, "rb") as f:
            return hashlib.sha256(f.read()).hexdigest() == name

    with ThreadPoolExecutor(6) as ex:
        bad = [p for p, good in zip(objects, ex.map(ok, objects)) if not good]
    print("verified %d of %d backed-up contents%s" % (len(objects) - len(bad), len(objects),
                                                      "".join("\nBAD " + p for p in bad[:5])))
    return 1 if bad else 0


BACKED_REMOTE = "rrbtd6-regress/research/dumps/recordings_backup.tsv"


def main(argv):
    command = argv[0] if argv else ""
    if command == "oldtars":
        bad = oldtars(os.path.join(HOME, "rrbtd6-recordings-backup"), repo_exam_stems())
        print("old tars read; %d recordings listed%s" % (len(old_tar_list(os.path.join(HOME, "rrbtd6-recordings-backup"))),
                                                       "".join("\nUNREADABLE " + b for b in bad)))
        return 1 if bad else 0
    if command == "verify":
        return verify(os.path.join(HOME, "rrbtd6-recordings-backup"))
    if command not in ("update", "check", "number", "backup", "pack", "shas", "tidy", "undo"):
        print(__doc__)
        return 2
    if sys.platform == "win32":
        if command == "backup":
            backup(os.path.join(HOME, "rrbtd6-recordings-backup"))
            return 0
        return ssh(argv).returncode
    if command == "pack":
        pack("noexam" not in argv)
        return 0
    if command == "shas":
        print("\n".join(backup_order()))
        return 0
    if command == "tidy":
        return tidy("--go" in argv, tuple(p for a in argv if a.startswith("only=") for p in a[5:].split(",") if p))
    if command == "undo":
        undo(argv[1])
        return 0
    rows, extra = build_rows()
    write(rows, extra)
    if command == "number":
        print(number(rows, argv[1] if len(argv) > 1 else None))
        return 0
    print(totals(rows, extra))
    if command == "check":
        bad = 0
        for what, items in problems(rows, extra):
            if items:
                bad += 1
                print("FAIL %s: %d (first: %s)" % (what, len(items), ", ".join(items[:3])))
        if extra["strays"]:
            print("stray files outside the two recording folders: %d" % extra["strays"])
        return 1 if bad else 0
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
