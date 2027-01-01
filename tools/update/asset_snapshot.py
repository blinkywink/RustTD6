"""Update day, the art side: every asset of a BTD6 build by path, id and content, and what became of each in a newer one.

    python -I tools/update/asset_snapshot.py snapshot GAME OUT.json     (about 6 minutes; before Steam updates the game)
    python -I tools/update/asset_snapshot.py diff OLD.json NEW.json     (update_day.py writes it into its page)

An asset keeps its path: "same", "changed" (other content) or "bundle" (only its bundle is another). Its path is gone:
  exact    its id (catalog.bin) or its content, held by one asset on either side, is at another path;
  strong   the only asset of its name on both sides, of the same kind, that also looks alike;
  weak     only a name or only a likeness: listed as uncertain, never decided;
  gone     none of these.
Names BTD6's files: snapshots stay in research/ (git-ignored).
"""
import collections
import glob
import hashlib
import json
import os
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "assets"))


def digest(data):
    return hashlib.blake2b(data, digest_size=12).hexdigest()


def look(image):
    """A picture's look: 64 bits, brighter or darker than the next of 9 x 8 grey squares."""
    from PIL import Image
    px, bits = image.convert("L").resize((9, 8), Image.LANCZOS).tobytes(), 0
    for y in range(8):
        for x in range(8):
            bits = bits << 1 | (px[y * 9 + x] > px[y * 9 + x + 1])
    return f"{bits:016x}"


def objects(prefab):
    """A prefab's objects, depth first: [depth, name, component kinds] (no ids: they change with every build)."""
    af, out, todo = prefab.assets_file, [], [(prefab, 0)]
    while todo and len(out) < 4000:
        obj, depth = todo.pop()
        tree, kinds, transform = obj.read_typetree(), [], None
        for c in tree["m_Component"]:
            x = af.objects.get(c["component"]["m_PathID"]) if c["component"]["m_FileID"] == 0 else None
            kinds.append(x.type.name if x else "?")
            if x and x.type.name in ("Transform", "RectTransform"):
                transform = x
        out.append((depth, tree["m_Name"], kinds))
        for child in reversed(transform.read_typetree()["m_Children"] if transform else []):
            t = af.objects.get(child["m_PathID"])
            go = t and af.objects.get(t.read_typetree()["m_GameObject"]["m_PathID"])
            if go:
                todo.append((go, depth + 1))
    return out


def describe(obj):
    """{"k": kind, "c": content, and what tells it apart when the content is another}."""
    kind = obj.type.name
    out = {"k": kind}
    if kind in ("Texture2D", "Sprite"):
        data = obj.read()
        image = data.image
        out.update(c=digest(image.convert("RGBA").tobytes()), l=look(image), w=image.width, h=image.height)
    elif kind == "GameObject":
        tree = objects(obj)
        out.update(c=digest(json.dumps(tree).encode()), s=sorted({digest(o[1].encode())[:8] for o in tree}), z=len(tree))
    elif kind == "AudioClip":
        from UnityPy.helpers.ResourceReader import get_resource_data
        clip = obj.read_typetree()
        where = clip["m_Resource"]
        out.update(c=digest(bytes(get_resource_data(where["m_Source"], obj.assets_file, where["m_Offset"], where["m_Size"]))), z=round(clip["m_Length"], 2))
    else:
        out["c"] = digest(obj.get_raw_data())
    return out


def bundle(path):
    import UnityPy
    found, failed = {}, 0
    for name, pointer in UnityPy.load(path).container.items():
        if found.get(name, {}).get("k") == "Texture2D":
            continue
        try:
            found[name] = describe(pointer.deref() if hasattr(pointer, "deref") else pointer)
        except Exception as error:
            failed += 1
            found.setdefault(name, {"k": "unread", "e": f"{type(error).__name__}: {error}"[:80]})
    return os.path.basename(path), found, failed


def snapshot(game, out):
    import catalog_bin
    root = Path(game) / "BloonsTD6_Data/StreamingAssets/aa"
    files = {os.path.basename(p): p for q in ("Half", "Full") for p in glob.glob(str(root / "StandaloneWindows64" / q / "*.bundle"))}
    assets, unread = {}, 0
    with ProcessPoolExecutor(4, max_tasks_per_child=8) as pool:
        for name, found, failed in pool.map(bundle, sorted(files.values(), key=os.path.getsize, reverse=True)):
            unread += failed
            for path, a in found.items():
                assets.setdefault(path, dict(a, b=name))
    for guid, paths in catalog_bin.guid_paths((root / "catalog.bin").read_bytes()).items():
        for path in paths:
            if path in assets:
                assets[path].setdefault("g", []).append(guid)
    Path(out).parent.mkdir(parents=True, exist_ok=True)
    Path(out).write_text(json.dumps(assets), encoding="utf-8")
    print(f"{len(files)} bundles, {len(assets)} assets, {unread} not read, {sum('g' in a for a in assets.values())} with an id")


def alike(a, b):
    """Two assets of one kind that look or are built alike."""
    if a["k"] != b["k"]:
        return False
    if "l" in a and "l" in b:
        return bin(int(a["l"], 16) ^ int(b["l"], 16)).count("1") <= 8 and abs(a["w"] * b["h"] - a["h"] * b["w"]) <= 0.1 * a["w"] * b["h"]
    if "s" in a and "s" in b:
        one, two = set(a["s"]), set(b["s"])
        return len(one | two) > 2 and len(one & two) / len(one | two) >= 0.8
    return a["k"] == "AudioClip" == b["k"] and abs(a["z"] - b["z"]) <= 0.05


def stem(path):
    return path.rsplit("/", 1)[-1].lower()


def baked(path):
    return path.startswith("Assets/Generated/")


def bundle_name(name):
    """Without its build's hash."""
    return name.rsplit("_", 1)[0]


def compare(old, new):
    """{"same", "changed", "bundle", "gone", "new": [paths], "moved": {old: {"to", "confidence", "why"}}, "uncertain": {old: [paths]}}."""
    out = {k: [] for k in ("same", "changed", "bundle", "gone", "new")} | {"moved": {}, "uncertain": {}}
    left, fresh = [], {p for p in new if p not in old}
    for p, a in old.items():
        b = new.get(p)
        if b is None:
            left.append(p)
        elif a.get("c") != b.get("c") or a["k"] != b["k"]:
            out["changed"].append(p)
        else:
            out["bundle" if bundle_name(a["b"]) != bundle_name(b["b"]) else "same"].append(p)
    ids, holds, held, names = {}, collections.defaultdict(list), collections.defaultdict(list), collections.defaultdict(list)
    for p in fresh:
        for g in new[p].get("g", ()):
            ids.setdefault(g, []).append(p)
        names[stem(p)].append(p)
    for side, table in ((old, held), (new, holds)):
        for p, a in side.items():
            if "c" in a:
                table[a["k"], a["c"]].append(p)

    def take(p, to, confidence, why):
        out["moved"][p] = {"to": to, "confidence": confidence, "why": why}
        fresh.discard(to)
    shared = collections.Counter(g for a in old.values() for g in a.get("g", ()))
    rest, twins = [], {}
    for p in left:
        a = old[p]
        by_id = sorted({q for g in a.get("g", ()) for q in ids.get(g, ())})
        # (Since 58.0 a baked model and the original it was baked from share an id: one isn't the other.)
        other = [q for q in by_id if new[q].get("c") != a.get("c")
                 and (baked(q) != baked(p) or any(shared[g] > 1 for g in a["g"] if g in new[q]["g"]))]
        by_id = [q for q in by_id if q not in other]
        twins[p] = other
        if len(by_id) == 1 and by_id[0] in fresh:
            take(p, by_id[0], "exact", "same id")
        else:
            rest.append(p)
    left, rest = rest, []
    for p in left:
        key = old[p]["k"], old[p].get("c")
        if len(held[key]) == 1 and len(holds[key]) == 1 and holds[key][0] in fresh:
            take(p, holds[key][0], "exact", "same content")
        else:
            rest.append(p)
    # (A name that more than one asset has, on either side, decides nothing.)
    named = {side: collections.Counter(stem(p) for p in {p.removeprefix("Assets/Generated/") for p in table}) for side, table in (("old", old), ("new", new))}
    one = lambda p: max(named["old"][stem(p)], named["new"][stem(p)]) <= 1
    wants = {p: [q for q in names[stem(p)] if q in fresh and new[q]["k"] == old[p]["k"] and baked(q) == baked(p)] for p in rest}
    claims = collections.Counter(q for qs in wants.values() for q in qs)
    for p in rest:
        qs, key = wants[p], (old[p]["k"], old[p].get("c"))
        if len(qs) == 1 and claims[qs[0]] == 1 and one(p) and alike(old[p], new[qs[0]]):
            take(p, qs[0], "strong", "same name and kind, looks alike")
        elif maybe := {q for q in qs + twins[p] + holds[key] if q in fresh}:
            out["uncertain"][p] = sorted(maybe)
        else:
            out["gone"].append(p)
    out["new"] = sorted(fresh)
    return out


def load(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def counts(result):
    moved = collections.Counter(m["confidence"] for m in result["moved"].values())
    return {k: len(v) for k, v in result.items()} | {f"moved {k}": v for k, v in moved.items()}


if __name__ == "__main__":
    if len(sys.argv) != 4 or sys.argv[1] not in ("snapshot", "diff"):
        sys.exit(__doc__)
    if sys.argv[1] == "snapshot":
        snapshot(*sys.argv[2:])
    else:
        found = compare(load(sys.argv[2]), load(sys.argv[3]))
        print(counts(found))
        for p, m in sorted(found["moved"].items()):
            print(f"  {m['confidence']}: {p} -> {m['to']} ({m['why']})")
        for p, qs in sorted(found["uncertain"].items()):
            print(f"  uncertain: {p} ? {', '.join(qs[:3])}")
