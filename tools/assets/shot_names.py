"""The projectile displays of every plan (local_extracted/display_plans/*.json) with a folder name each.

BTD6 has several prefabs under one name: the Dart Monkey's, the Dartling's and the Ace's Dart, the Dart Monkey's
and Quincy's Arrow, the Village's and the Ninja's Shuriken. One folder per name gave them all one tower's art
(the Ace's dart at 60% of its size). The first by path keeps the name; the others are <name>_<their GUID's first 8>."""
import glob
import json
import os
import re

OWN = re.compile(r"_[0-9a-f]{8}$")


def base(name):
    """The prefab's own name."""
    return OWN.sub("", name)


def named(plan):
    """plan {guid: {"name", "prefab", ...}} with a name of its own for every prefab."""
    prefabs = {}
    for guid, p in plan.items():
        prefabs.setdefault(p["name"].lower(), {}).setdefault(p["prefab"], []).append(guid)
    out = {}
    for guid, p in plan.items():
        same = prefabs[p["name"].lower()]
        first = p["prefab"] == min(same)
        out[guid] = p if first else dict(p, name=f'{p["name"]}_{min(same[p["prefab"]])[:8]}')
    return out


def keep(path, new, known, folder, files):
    """`new`, and what the list at `path` had beyond today's plans (`known`: their GUIDs and names) whose folder is still there.
    A setup that runs again can read fewer plans than the one before it: the hosted pack replaced or dropped some (380 shots
    lost their art that way, 2026-12-31)."""
    try:
        with open(path, encoding="utf-8") as stream:
            old = json.load(stream)
    except (OSError, ValueError):
        return new
    there = lambda name: any(os.path.isfile(os.path.join(folder, name, f)) for f in files)
    return {**{k: v for k, v in old.items() if k not in known and there(v)}, **new}


def load(root="local_extracted"):
    """{guid: entry} of every plan's displays that have a prefab and a name."""
    plan = {}
    for f in sorted(glob.glob(os.path.join(root, "display_plans", "*.json"))):
        with open(f, encoding="utf-8") as stream:
            plan.update({g: p for g, p in json.load(stream)["projectiles"].items() if p.get("prefab") and p.get("name")})
    return named(plan)
