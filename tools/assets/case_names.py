"""Effects whose names differ only in capitals (DanDMonke's StompFX, the Beast Handler's StompFx).

Windows and macOS keep one folder for both, so one tower showed the other's effect. The first spelling in ASCII order keeps its
name; each further one is <name>_case2, _case3... in every file a setup writes, on every system, so an install's files are the
same everywhere and the game asks for the name it is given. Only prefabs in an Effects folder: a model or a shot has a folder of
its kind (shots of one name: shot_names.py, which ignores capitals too)."""
import re

EFFECT = re.compile(r"/effects/", re.I)


def stem(path):
    return path.rsplit("/", 1)[-1].removesuffix(".prefab")


def twins(paths):
    """{the game's name: its name on disk} for every spelling but the first, of the game's own container paths."""
    by, every = {}, set()
    for p in paths:
        if p.endswith(".prefab"):
            every.add(stem(p).lower())
            if EFFECT.search(p):
                by.setdefault(stem(p).lower(), set()).add(stem(p))
    out = {}
    for low, names in by.items():
        for i, name in enumerate(sorted(names)[1:], 2):
            if f"{low}_case{i}" in every:
                raise SystemExit(f"case_names: {name}_case{i} is a name of the game's own")
            out[name] = f"{name}_case{i}"
    return out


def pairs(paths):
    """Every prefab name of the game in two spellings: {lower name: {spelling: [paths]}} (for a new BTD6 version: python case_names.py)."""
    by = {}
    for p in paths:
        if p.endswith(".prefab"):
            by.setdefault(stem(p).lower(), {}).setdefault(stem(p), []).append(p)
    return {k: v for k, v in sorted(by.items()) if len(v) > 1}


if __name__ == "__main__":
    import json
    import sys
    with open((sys.argv[1] if len(sys.argv) > 1 else "local_extracted") + "/all_container_paths.json", encoding="utf-8") as f:
        index = json.load(f)
    named = twins(index)
    for names in pairs(index).values():
        for name, where in sorted(names.items()):
            print(f"{name} -> {named.get(name, name)}  {min(where, key=len)}")
        print()
