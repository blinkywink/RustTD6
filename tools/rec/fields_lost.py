"""Fields an older data folder's game files have that a newer one lacks (run where the two are):

    python3 -I fields_lost.py <old folder> <new folder>

game.json, game_mk_all.json and every mk/<masks>.json both have. Exit 1 if a field or a file is lost."""
import collections
import json
import os
import sys


def walk(a, b, last, lost, depth=0):
    if isinstance(a, dict) and isinstance(b, dict):
        for k in a:
            if k not in b:
                lost[(last, k)] += 1
            elif depth < 14:
                walk(a[k], b[k], k, lost, depth + 1)
    elif isinstance(a, list) and isinstance(b, list) and len(a) == len(b) and depth < 14:
        for x, y in zip(a, b):
            walk(x, y, last, lost, depth + 1)


def main(old, new):
    names = ["game/game.json", "game/game_mk_all.json"]
    names += sorted("game/mk/" + f for f in os.listdir(f"{old}/game/mk") if f.endswith(".json"))
    lost, gone = collections.Counter(), []
    for name in names:
        if not os.path.isfile(f"{new}/{name}"):
            gone.append(name)
            continue
        with open(f"{old}/{name}", encoding="utf-8") as a, open(f"{new}/{name}", encoding="utf-8") as b:
            walk(json.load(a), json.load(b), "", lost)
    print(f"fields: {len(names)} files, {len(gone)} missing {gone[:5]}, {len(lost)} kinds of field lost {lost.most_common(12)}")
    sys.exit(1 if lost or gone else 0)


if __name__ == "__main__":
    main(*sys.argv[1:3])
