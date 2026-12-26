"""Monkey Knowledge subsets for recordings: masks <-> item names, and their game data.

    python -I tools/rec/mk_subset.py names <masks>        the items a mask set holds
    python -I tools/rec/mk_subset.py masks <item> ...     the mask set for those items
    python -I tools/rec/mk_subset.py build <masks> ...    local_extracted/game/mk/<key>.json for each
    python -I tools/rec/mk_subset.py fresh <local_extracted> <work> [--jobs N] [--send <user@host>:<folder>]
                                       [game | all | <masks>] ...
        the same files made in a private folder, <work>/out/game (tools/rec/refresh_mk_data.sh):
        <local_extracted> is only read. --send copies each file into <folder>/game over ssh as soon
        as it's built (key: SSH_KEY, else ~/.ssh/verity_mac) and drops the local copy

<masks> is the recorder's "# knowledge" form: six hex masks, comma-separated, one per category
(Primary, Military, Magic, Support, Heroes, Powers); KnowledgeModel `idx` is the bit. <key> is the
masks with "_" for ",". The harness (game.rs) plays a recording whose masks aren't the full
recorded set with that file; `build` skips one that's already there unless --force.
Output is proprietary game data: keep it local.
"""
import glob
import gzip
import hashlib
import json
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
ROOT = os.path.join(REPO, "local_extracted")
sys.path.insert(0, os.path.join(REPO, "tools", "assets"))


def table():
    """(category, idx) -> item name, from the decoded KnowledgeModels."""
    from mk_mutate import Model
    m = Model(os.path.join(ROOT, "decoded"))
    return {(o["f"]["category"], o["f"]["idx"]): o["f"]["_name"] for o in m.objs.values() if o["type"] == "KnowledgeModel"}


def key(masks):
    return masks.lower().replace(",", "_")


def names(masks, t):
    vals = [int(x, 16) for x in masks.split(",")]
    return sorted(n for (c, i), n in t.items() if c < len(vals) and vals[c] >> i & 1)


def masks_of(items, t):
    vals = [0] * 6
    by_name = {n: ci for ci, n in t.items()}
    for it in items:
        c, i = by_name[it]
        vals[c] |= 1 << i
    return ",".join(f"{v:x}" for v in vals)


def build(masks, t, force=False):
    dest = os.path.join("game", "mk", key(masks) + ".json")
    if os.path.exists(os.path.join(ROOT, dest)) and not force:
        print(f"{dest} already built")
        return
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False, encoding="utf-8") as f:
        json.dump(names(masks, t), f)
    try:
        subprocess.run([sys.executable, "-I", os.path.join(REPO, "tools", "assets", "build_mk.py"), ROOT, f.name, "--out", dest],
                       check=True)
    finally:
        os.unlink(f.name)


# game.json keys that aren't the exporter's: `map` / `grid_offsets` come from a recorder dump and
# `overlays` from export_overlays.py, so they are taken over from the current game.json (promote58.py).
KEEP = ("map", "grid_offsets", "overlays")
# What build_game_data.py reads of local_extracted.
INPUTS = ("catalog_*.json", "data/*.json", "bloon_displays/displays.json", "game_model/sim_model.bytes",
          "maps/tutorial/map.json", "maps/*/mechanics.json", "sprites/Bloons/*", "sprites/UiBloonIcons/*")


def private_root(src, work):
    """Copies (never links) of the exporter's inputs in <work>/root, the decoded models unpacked."""
    from mk_mutate import open_text
    root = os.path.join(work, "root")
    shutil.rmtree(root, ignore_errors=True)
    for pattern in INPUTS:
        for p in glob.glob(os.path.join(src, pattern)):
            d = os.path.join(root, os.path.relpath(p, src))
            os.makedirs(os.path.dirname(d), exist_ok=True)
            shutil.copyfile(p, d)
    os.makedirs(os.path.join(root, "decoded", "named"))
    os.makedirs(os.path.join(root, "game"))
    for f in ("named/objects.jsonl", "values.json"):
        with open_text(os.path.join(src, "decoded", f)) as r, open(os.path.join(root, "decoded", f), "w", encoding="utf-8", newline="") as w:
            shutil.copyfileobj(r, w, 1 << 20)
    return root


def memory_left():
    """Free memory in GB on Windows (None elsewhere)."""
    if os.name != "nt":
        return None
    import ctypes
    buf = (ctypes.c_uint64 * 8)()   # MEMORYSTATUSEX: length + load, total, available, ...
    ctypes.cast(buf, ctypes.POINTER(ctypes.c_uint32))[0] = 64
    return buf[2] / 2 ** 30 if ctypes.windll.kernel32.GlobalMemoryStatusEx(buf) else None


def send(path, rel, to):
    """<path> to <to>/<rel> (to: user@host:folder), written beside it and renamed over once its
    checksum is right, so a link already there is replaced, not written through."""
    host, folder = to.split(":", 1)
    dest = f"{folder}/{rel}"
    data = open(path, "rb").read()
    ssh = ["ssh", "-o", "BatchMode=yes", "-i", os.environ.get("SSH_KEY") or os.path.expanduser("~/.ssh/verity_mac"), host]
    got = subprocess.run(ssh + [f'gunzip > "{dest}.tmp" && md5 -q "{dest}.tmp"'], input=gzip.compress(data, 1),
                         stdout=subprocess.PIPE, check=True).stdout.decode().strip()
    if got != hashlib.md5(data).hexdigest():
        sys.exit(f"{rel}: the copy on {host} is damaged ({got})")
    subprocess.run(ssh + [f'mv -f "{dest}.tmp" "{dest}"'], check=True)
    os.unlink(path)


def fresh(src, work, what, jobs, to=None):
    """Each of `what` ("game": game.json, first; "all": game_mk_all.json; masks: mk/<key>.json) built
    with this checkout's exporter into <work>/out/game."""
    src, work = os.path.abspath(src), os.path.abspath(work)
    if os.path.realpath(work).startswith(os.path.realpath(src)):
        sys.exit("the work folder must be outside " + src)
    out = os.path.join(work, "out", "game")
    os.makedirs(os.path.join(out, "mk"), exist_ok=True)
    root = os.path.join(work, "root")
    assets = os.path.join(REPO, "tools", "assets")

    def export(decoded, dest):
        tail = open(os.path.join(root, "game_model", "sim_model.bytes"), "rb").read()[-4:]
        tmp = dest + ".tmp"
        if os.path.exists(tmp):
            os.unlink(tmp)
        env = dict(os.environ, RRBTD6_DECODED=decoded, RRBTD6_GAME_JSON=tmp)   # (absolute: not under <root>/game)
        subprocess.run([sys.executable, "-I", os.path.join(assets, "build_game_data.py"), root, "tutorial",
                        str(struct.unpack("<i", tail)[0])], check=True, env=env, stdout=subprocess.DEVNULL)
        d = json.load(open(tmp, encoding="utf-8"))
        d.update(kept)
        with open(tmp, "w") as f:
            json.dump(d, f, indent=1)
        os.replace(tmp, dest)

    def done(rel):
        if to:
            send(os.path.join(out, rel), "game/" + rel, to)

    if "game" in what or not os.path.exists(os.path.join(root, "game", "game.json")):
        private_root(src, work)
        cur = json.load(open(os.path.join(src, "game", "game.json"), encoding="utf-8"))
        kept = {k: cur[k] for k in KEEP if k in cur}
        export(os.path.join(root, "decoded"), os.path.join(root, "game", "game.json"))
        shutil.copyfile(os.path.join(root, "game", "game.json"), os.path.join(out, "game.json"))
        done("game.json")
        print("game.json built", flush=True)
    base = json.load(open(os.path.join(root, "game", "game.json"), encoding="utf-8"))
    kept = {k: base[k] for k in KEEP if k in base}
    del base
    from mk_mutate import Model
    m = Model(os.path.join(root, "decoded"))
    t = {(o["f"]["category"], o["f"]["idx"]): o["f"]["_name"] for o in m.objs.values() if o["type"] == "KnowledgeModel"}
    del m

    def one(w):
        start = time.time()
        left = memory_left()
        if left is not None and left < 4:
            sys.exit(f"stopped before {w}: {left:.1f} GB of memory left")
        k = "all" if w == "all" else key(w)
        items, decoded = os.path.join(work, k + ".items.json"), os.path.join(work, "decoded_" + k)
        with open(items, "w", encoding="utf-8") as f:
            json.dump(sorted(t.values()) if w == "all" else names(w, t), f)
        try:
            subprocess.run([sys.executable, "-I", os.path.join(assets, "mk_mutate.py"), root, decoded, "--active", items],
                           check=True, stdout=subprocess.DEVNULL)
            rel = "game_mk_all.json" if w == "all" else f"mk/{k}.json"
            export(decoded, os.path.join(out, rel))
            done(rel)
        finally:
            shutil.rmtree(decoded, ignore_errors=True)
            os.unlink(items)
        print(f"{k} built in {time.time() - start:.0f} s", flush=True)

    with ThreadPoolExecutor(jobs) as pool:
        list(pool.map(one, [w for w in what if w != "game"]))


def main():
    if sys.argv[1:2] == ["fresh"]:
        a = sys.argv[2:]
        opt = {"--jobs": "2", "--send": None}
        for o in opt:
            if o in a:
                i = a.index(o)
                opt[o] = a[i + 1]
                del a[i:i + 2]
        return fresh(a[0], a[1], a[2:], int(opt["--jobs"]), opt["--send"])
    cmd, args = sys.argv[1], [a for a in sys.argv[2:] if a != "--force"]
    t = table()
    if cmd == "names":
        print("\n".join(names(args[0], t)))
    elif cmd == "absent":
        # items of the owner's full set (1fffff Support) that <masks> lacks
        full = names("ffffffff,3fffffff,3fffff,1fffff,1fff,7fff", t)
        have = set(names(args[0], t))
        print("\n".join(n for n in full if n not in have))
    elif cmd == "masks":
        print(masks_of(args, t))
    elif cmd == "build":
        for m in args:
            build(m, t, "--force" in sys.argv)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
