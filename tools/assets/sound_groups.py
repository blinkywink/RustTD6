#!/usr/bin/env python3
"""The sounds by group: what the game's data lists, what our sound log plays, and what the real game's log says.

    python -I tools/assets/sound_groups.py <local_extracted> <ours dir> <theirs dir> [--out groups.csv]

ours: logs of RRBTD6_SOUND_LOG (*.snd), best from many replays, so that many events are triggered.
theirs: the "SND" lines of real recordings (any file in the folder).
A category is a field of the data (towers' place, upgrade, shots, hits...); a group is the code's limiter group
(renderer/src/game/sounds.rs, Room), named here from the hashes at the end of each line of our log.
"""
import argparse, collections, csv, json, re, sys
from pathlib import Path

HERE = Path(__file__).resolve().parents[2]

def fnv(s, h=0xcbf29ce484222325):
    for b in s.encode():
        h = ((h ^ b) * 0x100000001b3) & 0xffffffffffffffff
    return h

def group_names(ext):
    src = (HERE / "renderer/src/game/sounds.rs").read_text(encoding="utf-8")
    names = set(re.findall(r'"([A-Za-z][A-Za-z]+)"', src))
    names |= set(re.findall(r'"group":\s*"([A-Za-z]+)"', (ext / "game/game.json").read_text(encoding="utf-8")))
    out = {fnv(n): n for n in names}
    # Room::of puts an id (a weapon's model kind, a hero) after the group; Room::of_def mixes in a tower's place.
    ids = set(re.findall(r'"([A-Za-z][A-Za-z0-9_ ]{2,40})"', (ext / "game/game.json").read_text(encoding="utf-8")))
    ids |= set(re.findall(r'"([A-Za-z][A-Za-z0-9_ ]+)"', src))
    for n in names:
        for i in ids:
            out.setdefault(fnv(i, fnv(n)), f"{n} of {i}")
        for d in range(600):
            out.setdefault(((fnv(n) ^ (d + 1)) * 0x9E3779B97F4A7C15) & 0xffffffffffffffff, f"{n} of a tower")
    return out

def category(file, path):
    """path: the keys down to a clip's name, list places left out."""
    last, near = path[-1], path[-2] if len(path) > 1 else ""
    if file == "bosses":
        return "boss behaviours"
    if file == "powers":
        return "powers"
    if near == "sounds" and last != "sounds":
        return f"tower {last}"
    if near == "abilities":
        return f"ability {last}"
    if near == "enter":
        return "MOAB enters"
    if near == "pop_sound":
        return "pops"
    if "ParagonTower" in path:
        return "paragon"
    if "geraldo" in path:
        return "Geraldo item"
    if "spells" in path:
        return "Corvus spell"
    if last == "hit_sounds" and near not in ("projectile", "proj", "MoabMine"):
        return "bloon hit"
    return last

def data(ext):
    have = {p.stem for p in (ext / "audio").glob("*.ogg")}
    clips = collections.defaultdict(set)   # category -> clips
    lists = collections.defaultdict(set)   # category -> variant lists
    def walk(o, path, file):
        if isinstance(o, dict):
            for k, v in o.items():
                walk(v, path if k.isdigit() else path + [k], file)
        elif isinstance(o, list):
            names = [x for x in o if isinstance(x, str) and x in have]
            if names and path:
                c = category(file, path)
                lists[c].add(tuple(names))
            for v in o:
                walk(v, path, file)
        elif isinstance(o, str) and o in have and path:
            clips[category(file, path)].add(o)
    for file in ("game", "bosses", "powers"):
        walk(json.loads((ext / f"game/{file}.json").read_text(encoding="utf-8")), [], file)
    return clips, lists

def ours(folder):
    for p in sorted(Path(folder).glob("*.snd")):
        for l in open(p, encoding="utf-8", errors="replace"):
            f = l.rstrip("\n").split("\t")
            if f[0] == "sim" and len(f) >= 11:
                yield f[2], float(f[3]), int(f[4]), int(f[5]), int(f[9], 16), int(f[10], 16)
            elif f[0] == "ui":
                yield f[2], float(f[3]), None, None, None, None

def theirs(folder, cat):
    for p in sorted(Path(folder).iterdir()):
        if not p.is_file():
            continue
        for l in open(p, encoding="utf-8", errors="replace"):
            if not l.startswith("SND "):
                continue
            f = l.split()
            if f[2] == "sim":
                a = f[3:]
                yield cat.get(a[0], a[0]), float(a[4]), int(a[8]), None, a[6]
            elif f[2] == "limit":
                a = f[4:]
                yield cat.get(a[0], a[0]), float(a[4]), int(a[7]), int(a[8]), a[6]

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("ext", type=Path)
    ap.add_argument("ours")
    ap.add_argument("theirs")
    ap.add_argument("--out")
    ap.add_argument("--list", help="print this category's clips that never played")
    a = ap.parse_args()
    cat = {k: v.rsplit(".", 1)[0] for k, v in json.loads((a.ext / "catalog_audio.json").read_text(encoding="utf-8")).items()}
    names = group_names(a.ext)
    clips, lists = data(a.ext)
    mine = collections.defaultdict(collections.Counter)   # clip -> (volume, limit, frames, group)
    for clip, vol, limit, frames, group, _ in ours(a.ours):
        mine[clip][(vol, limit, frames, names.get(group, f"{group:x}") if group is not None else "ui")] += 1
    real = collections.defaultdict(collections.Counter)   # clip -> (volume, limit, frames)
    for clip, vol, limit, frames, _ in theirs(a.theirs, cat):
        real[clip][(vol, limit, frames)] += 1

    def agrees(clip):
        """The clip differs when none of the (volume, group limit) pairs we use for it is one the real game used
        (a clip can serve two events, and the real logs may hold only one of them)."""
        seen = {(v, l) for v, l, _ in real[clip]}
        pairs = [m for m in mine[clip] if m[1] is not None]
        return pairs if pairs and not any((m[0], m[1]) in seen for m in pairs) else []

    # The real log names the group: the same clip in the same group, by volume and group limit.
    pairs = collections.defaultdict(set)   # (clip, group or limiter key) -> ours (volume, limit)
    for clip, vol, limit, frames, group, key in ours(a.ours):
        if group is not None:
            for h in (group, key):
                n = names.get(h, "?").split(" of ")[0]
                if len(n) > 3:
                    pairs[(clip, n)].add((vol, limit))
    theirs_pairs = collections.defaultdict(set)
    for clip, vol, limit, frames, group in theirs(a.theirs, cat):
        theirs_pairs[(clip, group)].add((vol, limit))
    ours_of = collections.defaultdict(list)
    for clip, n in pairs:
        ours_of[clip].append(n)
    same, other = collections.Counter(), collections.defaultdict(list)
    for (clip, g), r in theirs_pairs.items():
        # (The game puts a tower's or an ability's id before or after the group's name.)
        n = next((n for n in ours_of[clip] if g.startswith(n) or g.endswith(n)), None)
        if n:
            if pairs[(clip, n)] & r:
                same[n] += 1
            else:
                other[(n, tuple(sorted(pairs[(clip, n)])), tuple(sorted(r)))].append(clip)
    print("clip and group in both logs, same volume and limit:", dict(same))
    for k, v in other.items():
        print("  differs: group, ours, real, clips:", *k, v[:5], len(v))
    proven = set(same)
    def in_proven(clip):
        return any(n in proven for n in ours_of[clip])

    rows = []
    print("category: clips in the data / played by us / never played / with a real log's line / their numbers differ")
    for c in sorted(clips):
        s = clips[c]
        played = {x for x in s if x in mine}
        compared = {x for x in played if x in real}
        differ = {x for x in compared if agrees(x)}
        proven_group = {x for x in played if in_proven(x)}
        # Lists some of whose variants played often while another never did.
        part = [l for l in lists[c] if len(set(l)) > 1 and any(x not in mine for x in l)
                and sum(sum(mine[x].values()) for x in set(l) if x in mine) >= 12 * len(set(l))]
        print(f"  {c}: {len(s)} / {len(played)} / {len(s - played)} / {len(compared)} / {len(differ)}" + (f"  lists with a variant never picked: {part[:3]}" if part else ""))
        rows.append((c, len(s), len(played), len(compared), len(proven_group), len(differ)))
        if a.list == c:
            print("    never:", " ".join(sorted(s - played)))
    every = set().union(*clips.values())
    extra = sorted(x for x in mine if x not in every)
    print(f"all: {len(every)} clips in the data, {len(every & set(mine))} played, {len(every & set(mine) & set(real))} with a real line")
    print(f"played by us, in no data list ({len(extra)}):", " ".join(extra))
    only = sorted(x for x in real if x not in mine)
    print(f"in the real logs, not in ours ({len(only)}):", " ".join(only[:60]))
    if a.out:
        with open(a.out, "w", newline="", encoding="utf-8") as f:
            w = csv.writer(f)
            w.writerow(["category", "clips_in_data", "played", "with_real_line", "played_in_a_proven_group", "numbers_differ"])
            w.writerows(rows)

if __name__ == "__main__":
    main()
