"""Patch built game*.json for P-BURNFILTERS without a full game_data rebuild (step 138).

AddBehaviorToBloonModel.filters' FilterOutTagModels become the effect's `exclude_tags`. A Mortar tier's models are
found by walking the decoded TowerModel, then matched to the tier's effects by mutationId and lifespan.

    python -I tools/rec/patch_burn_filters.py <local_extracted> <game.json> [<game_mk.json> ...]
    (--map <file>: write the map only; --use <file>: read it, on a machine without the decoded data)
"""
import io
import json
import os
import re
import sys


def build(root):
    import zstandard
    base = root + "/decoded/named/"
    cont = json.loads(zstandard.ZstdDecompressor().stream_reader(open(base + "containers.json.zst", "rb")).read())
    objs, towers = {}, []
    f = io.TextIOWrapper(zstandard.ZstdDecompressor().stream_reader(open(base + "objects.jsonl.zst", "rb")), encoding="utf-8", errors="replace")
    for line in f:
        m = re.match(r'\{"i": (\d+), "type": "(\w+)"', line)
        if not m:
            continue
        objs[int(m[1])] = line
        if m[2] == "TowerModel" and '"baseId": "MortarMonkey"' in line:
            towers.append(int(m[1]))

    def kids(text):
        for r in re.findall(r'"\$ref": (\d+)', text):
            c = cont.get(r)
            if c is None:
                yield int(r)
            else:
                for i in (c if isinstance(c, list) else c.get("items", [])):
                    if isinstance(i, int):
                        yield i

    out = {}
    for t in towers:
        name = json.loads(objs[t])["f"]["_name"]
        code = name.split("-")[1] if "-" in name else "000"
        seen, todo = {t}, [t]
        while todo:
            line = objs.get(todo.pop(), "")
            head = line[:80]
            if '"type": "AddBehaviorToBloonModel"' in head:
                a = json.loads(line)["f"]
                fs = a.get("filters")
                tags = []
                for i in (cont[str(fs["$ref"])]["items"] if fs else []):
                    x = json.loads(objs[i])
                    if x["type"] == "FilterOutTagModel":
                        tags.append(x["f"]["tag"])
                out.setdefault(code, {}).setdefault("%s|%.3f" % (a["mutationId"], a["lifespan"]), []).append(tags)
            for k in kids(re.sub(r'"childDependants": \{[^}]*\}', "", line)):
                if k not in seen and '"type": "UpgradePathModel"' not in objs.get(k, "")[:80]:
                    seen.add(k)
                    todo.append(k)
    return out


def main():
    a = sys.argv[1:]
    if a[0] == "--use":
        tab, files = json.load(open(a[1])), a[2:]
    else:
        tab, files = build(a[0]), a[1:]
        if files[:1] == ["--map"]:
            json.dump(tab, open(files[1], "w"), indent=0)
            print(json.dumps(tab))
            return
    for path in files:
        # A copied data folder can hold links into a shared one (game/mk): never write through them.
        if os.path.realpath(path) != os.path.abspath(path):
            sys.exit("%s is reached through a link to %s; copy it first" % (path, os.path.realpath(path)))
    for path in files:
        g = json.load(open(path, encoding="utf-8"))
        n = 0

        def walk(x, t):
            nonlocal n
            if isinstance(x, dict):
                if x.get("kind") == "dot" and x.get("abtb"):
                    v = t.get("%s|%.3f" % (x["id"], x["lifespan"]))
                    if v:
                        assert all(y == v[0] for y in v), (x["id"], v)
                        if v[0] and x.get("exclude_tags") != v[0]:
                            x["exclude_tags"] = v[0]
                            n += 1
                for y in x.values():
                    walk(y, t)
            elif isinstance(x, list):
                for y in x:
                    walk(y, t)

        for code, tier in g["tower_tiers"]["MortarMonkey"]["tiers"].items():
            walk(tier, tab.get(code, {}))
        json.dump(g, open(path, "w", encoding="utf-8"), ensure_ascii=False, separators=(",", ":"))
        print(path, n, "effects")


main()
