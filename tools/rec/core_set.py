"""Pick the core recordings set: the few scenarios that together touch as much as possible, to
record again after a BTD6 update (docs/dev/UPDATE_DAY.md).

    python tools/rec/core_set.py [--size 250] [--results FILE] [--differ FILE ...] [--out tools/rec/lists/core.txt]

Reads the scenario files only (never tools/mod/scenarios/exam). A greedy set cover over what a
scenario holds: tower upgrades by path and tier, paragons, abilities, heroes by level, bosses by
tier, maps, modes, knowledge items, powers, Geraldo items, map actions, targets, sales, camo
priority, the pointer, spawned bloon types, rounds, freeplay, real cash, save and load. Shorter
scenarios win a tie. --results is a file of "<recording name><tab>MATCH|DIFF" (the newest result of each): only names
that match are picked. Make it from the Mac's ~/failure_board/history.tsv. --differ names files whose lines hold recordings that don't match now (compare.sh
output): they are left out, so that a difference after the update means the update.

The list holds one scenario path per line, relative to tools/mod/scenarios, ready for record.sh.
"""
import argparse
import collections
import heapq
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
SCEN = os.path.join(os.path.dirname(HERE), "mod", "scenarios")
# Recorder probes and picture runs: not gameplay checks.
PROBES = {"rotprobe", "segprobe", "pmprobe", "renderer_dump", "fx", "fx_particles", "perf", "shots", "detail",
          "gridlog", "droneidle", "areaprobe", "btd6_mods", "custom_map", "rstack", "bloonscale", "proclist_from", "canhitmoab"}
# How much a feature counts while nothing in the set has it.
WEIGHT = {"tier": 3, "paragon": 6, "hero": 8, "herolevel": 2, "boss": 3, "map": 3, "mode": 6, "knowledge": 2,
          "power": 3, "geraldo": 2, "mapaction": 3, "target": 4, "ability": 4, "bloon": 3, "rounds": 2, "flag": 6}


def features(s):
    f = set()
    heroes_level = []
    for t in s.get("towers") or []:
        base, _, state = t.get("id", "").partition("-")
        if not base:
            continue
        if not state.isdigit():  # a hero's id is its name
            f.add(("hero", base))
            level = t.get("level", 0)
            heroes_level.append((base, level))
            f.add(("herolevel", base, 1 if level < 7 else 7 if level < 10 else 10 if level < 20 else 20))
            if t.get("abilities"):
                f.add(("ability", base, 0))
        else:
            tiers = [int(c) for c in state]
            for u in t.get("upgrades") or []:
                if u.get("path") == 3:
                    f.add(("paragon", base))
                elif u.get("path") in (0, 1, 2):
                    tiers[u["path"]] += 1
                    f.add(("flag", "upgrade in play"))
            for path, tier in enumerate(tiers):
                for k in range(1, min(tier, 5) + 1):
                    f.add(("tier", base, path, k))
            if t.get("abilities"):
                f.add(("ability", base, max(tiers)))
        if t.get("target"):
            f.add(("target", t["target"]))
        if t.get("camo"):
            f.add(("flag", "camo priority"))
        if t.get("sell_frame", -1) >= 0 or t.get("sell_round"):
            f.add(("flag", "sell"))
        if t.get("place_frame", -1) >= 0 or t.get("place_round"):
            f.add(("flag", "placed in play"))
    mode = (s.get("difficulty", "Medium"), s.get("mode", "Standard"))
    f.add(("mode",) + mode)
    f.add(("map", s.get("map", "Tutorial").lower()))
    first = int(s.get("round", 1))
    last = max(first, int(s.get("until_round", first)))
    f.update(("rounds", r // 10) for r in range(first, min(last, 200) + 1, 1))
    if s.get("boss"):
        # (Each boss at each tier, and each boss elite: not every pair of the two.)
        f.add(("boss", s["boss"], "tier", max(1, first // 20 - 1)))
        f.add(("boss", s["boss"], "elite", bool(s.get("boss_elite"))))
    # (CHIMPS, "Clicks", switches Monkey Knowledge off.)
    for node in (s.get("mk_nodes") or []) if mode[1] != "Clicks" else []:
        f.add(("knowledge", node))
    f.update(("power", p.get("id")) for p in s.get("powers") or [])
    f.update(("geraldo", g.get("item")) for g in s.get("geraldo") or [])
    f.update(("mapaction", a.get("kind"), a.get("name")) for a in s.get("map_actions") or [])
    f.update(("bloon", b.get("id")) for b in s.get("spawn") or [])
    for key, name in (("freeplay", "freeplay"), ("pointer", "pointer"), ("save_exit_round", "save and load"),
                      ("paragon_investment", "paragon investment"), ("ability_auto", "abilities used"),
                      ("end_on_defeat", "defeat"), ("lives", "set lives"), ("mk", "knowledge on")):
        if s.get(key):
            f.add(("flag", name))
    if s.get("cash", -1) < 0:
        f.add(("flag", "real cash"))
    return f


def scenarios(differ, matched=None):
    seen = set()
    for folder, dirs, files in os.walk(SCEN):
        dirs[:] = sorted(d for d in dirs if not d.startswith(("exam", "_")) and d != "visual")
        for name in sorted(files):
            if not name.endswith(".json"):
                continue
            path = os.path.join(folder, name)
            try:
                with open(path, encoding="utf-8") as fh:
                    s = json.load(fh)
            except (OSError, ValueError):
                continue
            # (record.sh writes <name>.rec, so a name is used once.)
            key = s.get("name") if isinstance(s, dict) else None
            if not key or key in seen or key in differ or PROBES & s.keys() or (matched is not None and key not in matched):
                continue
            seen.add(key)
            yield os.path.relpath(path, SCEN).replace(os.sep, "/"), s


def pick(candidates, size):
    """Lazy greedy: a scenario's gain only shrinks, so the heap's top is rescored before it is taken."""
    have = collections.Counter()

    def score(f, frames):
        # A first sighting counts in full, a second a little: the set keeps filling after all is met.
        gain = sum(WEIGHT[x[0]] * (1.0 if not have[x] else 0.05 if have[x] == 1 else 0.0) for x in f)
        return gain / (1.0 + frames / 20000.0)

    heap = [(-score(f, n), path, f, n) for path, f, n in candidates]
    heapq.heapify(heap)
    chosen = []
    while heap and len(chosen) < size:
        _, path, f, frames = heapq.heappop(heap)
        now = score(f, frames)
        if now <= 0:
            continue
        if heap and now < -heap[0][0]:
            heapq.heappush(heap, (-now, path, f, frames))
            continue
        chosen.append((path, frames))
        have.update(f)
    return chosen, have


def knowledge_extra(candidates, chosen, have):
    """The knowledge items the set misses: most are recorded one to a scenario, too many for the set
    itself, so they are a second list of short runs."""
    left = {x for _, f, _ in candidates for x in f if x[0] == "knowledge" and not have[x]}
    used = {path for path, _ in chosen}
    rest = [(path, {x for x in f if x in left}, n) for path, f, n in candidates if path not in used]
    return pick([c for c in rest if c[1]], len(left))[0]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--size", type=int, default=250)
    ap.add_argument("--results")
    ap.add_argument("--differ", nargs="*", default=[])
    ap.add_argument("--out", default=os.path.join(HERE, "lists", "core.txt"))
    args = ap.parse_args()
    differ = set()
    for path in args.differ:
        with open(path, encoding="utf-8", errors="replace") as fh:
            differ.update(re.findall(r"([\w\-.]+)\.rec", fh.read()))
    matched = None
    if args.results:
        with open(args.results, encoding="utf-8") as fh:
            rows = [line.rstrip("\n").split("\t") for line in fh]
        matched = {r[0] for r in rows if len(r) > 1 and r[1].startswith("MATCH")}
    candidates = [(path, features(s), int(s.get("frames", 0))) for path, s in scenarios(differ, matched)]
    chosen, have = pick(candidates, args.size)
    everything = collections.Counter()
    for kind, *_ in set().union(*(f for _, f, _ in candidates)):
        everything[kind] += 1
    got = collections.Counter(x[0] for x in have)
    os.makedirs(os.path.dirname(args.out), exist_ok=True)
    with open(args.out, "w", encoding="utf-8", newline="\n") as fh:
        fh.writelines(path + "\n" for path, _ in sorted(chosen))
    print(f"{len(chosen)} of {len(candidates)} scenarios, {sum(n for _, n in chosen)} frames -> {args.out}")
    extra = knowledge_extra(candidates, chosen, have)
    extra_out = os.path.splitext(args.out)[0] + "_knowledge.txt"
    with open(extra_out, "w", encoding="utf-8", newline="\n") as fh:
        fh.writelines(path + "\n" for path, _ in sorted(extra))
    missed = sum(x[0] == "knowledge" and not have[x] for x in set().union(*(f for _, f, _ in candidates)))
    print(f"{len(extra)} more for the {missed} knowledge items the set misses, {sum(n for _, n in extra)} frames -> {extra_out}")
    print("covered: " + ", ".join(f"{k} {got[k]}/{v}" for k, v in sorted(everything.items())))


if __name__ == "__main__":
    main()
