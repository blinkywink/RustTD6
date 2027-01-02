"""What the game's model names and we never handle: the behaviour types no code of ours mentions, and the
prefabs, effects, pictures and sounds that were never exported, or are exported and named nowhere.

Usage: python -I tools/assets/audit_unhandled.py [--data <local_extracted>] [--all | --json]
Prints what isn't in audit_unhandled.json (the reviewed list: name -> what it is, why it is left) and exits 1 if
there is any. --all: the reviewed ones too, with their reasons. --json: everything found, to add to that list.
Walks every tower, hero, bloon, Power, Pro Power, Geraldo item, buff and knowledge of the decoded GameModel.
Known by name only: a type our source mentions counts as handled, so this finds what was forgotten, not what is
wrong. Needs the decoded model (a full setup's local_extracted) and zstandard; without them it says SKIP.
"""
import collections
import glob
import json
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../.."))
REVIEWED = os.path.join(os.path.dirname(os.path.abspath(__file__)), "audit_unhandled.json")
LISTS = {"towers": "tower", "bloons": "bloon", "powers": "Power", "powersPro": "Pro Power", "geraldoItemModels": "Geraldo item",
         "buffIndicatorModels": "buff", "allKnowledge": "knowledge"}
# Rogue Legends units, not in this version (docs/DEVIATIONS.md).
NOT_OURS = {"Sheriff"}
# Fields of pictures the menus find by a name made of an id: exported is enough.
PICTURE = re.compile(r"icon|emoteSprite|portrait", re.I)
GUID = re.compile(r"[0-9a-f]{32}")


def plain(name):
    """A name as it compares between the game and our folders (case, spaces, our Tower__ prefix)."""
    return re.sub(r"[\W_]", "", name.split("__", 1)[-1]).lower()


def core(t):
    """CreateEffectOnExpire for CreateEffectOnExpireModel and Foo_CreateEffectOnExpireModel."""
    t = t.split("_")[-1]
    return t[:-5] if t.endswith("Model") else t


def read(path):
    return open(path, encoding="utf-8").read()


def load_model(data):
    def table(name):
        path = os.path.join(data, "decoded", "named", name)
        if os.path.isfile(path):
            return open(path, encoding="utf-8")
        if not os.path.isfile(path + ".zst"):
            raise FileNotFoundError(path)
        import zstandard
        return zstandard.open(path + ".zst", "rt", encoding="utf-8")
    with table("objects.jsonl") as f:
        objs = {r["i"]: r for r in map(json.loads, f)}
    with table("containers.json") as f:
        return objs, {int(k): v for k, v in json.load(f).items()}


def walk_model(objs, values):
    """types: type -> who uses it; assets: (field, name or GUID) -> who."""
    types, assets = collections.defaultdict(set), collections.defaultdict(set)

    def asset(v, field, who):
        if GUID.fullmatch(v):
            assets[field, v].add(who)
        elif "[" in v and v.endswith("]"):
            assets[field, v[v.index("[") + 1:-1]].add(who)

    def walk(first, who):
        seen, todo = set(), [first]
        while todo:
            x = todo.pop()
            if x["i"] in seen:
                continue
            seen.add(x["i"])
            types[x["type"]].add(who)
            for k, v in x["f"].items():
                if k == "childDependants":
                    continue
                field, queue = f"{x['type']}.{k}", [v]
                while queue:
                    v = queue.pop()
                    if isinstance(v, str):
                        asset(v, field, who)
                    elif isinstance(v, list):
                        queue.extend(objs[j] if isinstance(j, int) and not isinstance(j, bool) and j in objs else j for j in v)
                    elif isinstance(v, dict) and "$ref" in v:
                        queue.append(objs.get(v["$ref"]) or values.get(v["$ref"]))
                    elif isinstance(v, dict) and "f" in v and "type" in v:
                        todo.append(v)
                    elif isinstance(v, dict) and "items" in v:
                        queue.append(v["items"])

    root = next(o for o in objs.values() if o["type"] == "GameModel")
    for field, kind in LISTS.items():
        for i in values[root["f"][field]["$ref"]]["items"]:
            if i in objs:
                f = objs[i]["f"]
                name = f.get("baseId") or f.get("_name") or f.get("name") or ""
                if name not in NOT_OURS:
                    walk(objs[i], f"{kind} {name}")
    return types, assets


def catalog(data):
    names = {}
    for f in ("catalog_guids", "catalog_prefabs", "catalog_sprites", "catalog_audio"):
        path = os.path.join(data, f + ".json")
        for g, v in (json.loads(read(path)) if os.path.isfile(path) else {}).items():
            v = v[0] if isinstance(v, list) and v else v
            if isinstance(v, str):
                names.setdefault(g, os.path.splitext(os.path.basename(v))[0])
    return names


def exported(data):
    out = set()
    for folder, depth in (("effects", 1), ("bloon_displays", 1), ("audio", 1), ("sprites", 2), ("ui", 3), ("models", 4)):
        level = [os.path.join(data, folder)]
        for _ in range(depth):
            below = []
            for p in level:
                try:
                    entries = list(os.scandir(p))
                except OSError:
                    continue
                for e in entries:
                    name = e.name.rsplit(".", 1)[0]
                    out.add(plain(name))
                    if folder == "bloon_displays":  # Foo_0.png, Foo_1.png: its layers
                        out.add(plain(name.rsplit("_", 1)[0]))
                    if e.is_dir():
                        below.append(e.path)
            level = below
    return out


def table(path):
    """An exported table's text, packed (.zst) or not: a fresh setup keeps the Monkey Knowledge tables packed."""
    if not path.endswith(".zst"):
        return read(path)
    import zstandard
    with open(path, "rb") as f:
        return zstandard.ZstdDecompressor().stream_reader(f).read().decode("utf-8", "replace")


def our_names(data):
    """Every word of our source and of the exported tables: (source, source and data)."""
    code = "".join(read(f) for f in glob.glob(os.path.join(ROOT, "renderer/src/**/*.rs"), recursive=True))
    code += "".join(read(f) for f in glob.glob(os.path.join(ROOT, "tools/assets/*.py")) if not f.endswith("audit_unhandled.py"))
    words = set(re.findall(r"[A-Za-z0-9_]+", code))
    tables = [os.path.join(data, "game", f + ".json") for f in
              ("game", "game_mk_all", "powers", "bosses", "boss_minions", "effect_lives", "effect_places", "trophy_changes")]
    for p in ("game/game_mk.json*", "game/mk/*.json*", "display_plans/*.json", "effects/*.json", "audio/map_sounds.json", "models/*/*.json",
              "models/*/*/index.json", "models/*/*/attack.json"):
        tables += glob.glob(os.path.join(data, p))
    every = {plain(w) for w in words}
    for f in tables:
        if os.path.isfile(f):
            every |= {plain(w) for w in set(re.findall(r'"((?:[^"\\]|\\.)*)"', table(f)))}
    return words, every


def find(data):
    """[(state, name, field, users)], the assets by name."""
    types, assets = walk_model(*load_model(data))
    words, every = our_names(data)
    out = [("type", t, "", sorted(w)) for t, w in types.items() if t not in words and core(t) not in words]
    names, have, seen = catalog(data), exported(data), {}
    for (field, g), who in assets.items():
        name = names.get(g, g)
        state = "not exported" if not {plain(name), plain(g)} & have else "never named" if not {plain(name), plain(g)} & every and not PICTURE.search(field.split(".")[1]) else None
        if state:
            row = seen.setdefault((state, name), (set(), set()))
            row[0].add(field)
            row[1].update(who)
    out += [(state, name, ", ".join(sorted(f)), sorted(w)) for (state, name), (f, w) in seen.items()]
    return sorted(out, key=lambda r: (r[0], -len(r[3]), r[1]))


def unreviewed(rows, reviewed):
    return [r for r in rows if r[1] not in reviewed]


def main(argv):
    sys.stdout.reconfigure(encoding="utf-8")
    data = argv[argv.index("--data") + 1] if "--data" in argv else os.path.join(ROOT, "local_extracted")
    try:
        rows = find(data)
    except (FileNotFoundError, ImportError) as e:
        print(f"SKIP: no decoded model to read ({e})")
        return 2
    reviewed = json.loads(read(REVIEWED)) if os.path.isfile(REVIEWED) else {}
    if "--json" in argv:
        print(json.dumps(rows, indent=0, ensure_ascii=False))
        return 0
    new = unreviewed(rows, reviewed)
    for state, name, field, who in rows if "--all" in argv else new:
        print(f"[{state}] {name}  {field}  <{', '.join(who[:3])}{f' +{len(who) - 3}' if len(who) > 3 else ''}>  {reviewed.get(name, 'NEW')}"[:400])
    gone = sorted(set(reviewed) - {r[1] for r in rows})
    if gone:
        print(f"handled now, take them off the reviewed list: {', '.join(gone)}")
    print(f"{len(rows)} never handled, {len(new)} not reviewed")
    return 1 if new else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
