"""The sound coverage table: every clip of the game's catalogue, who names it, and whether ours plays it.

    python -I tools/assets/sound_coverage.py <local_extracted> <out.csv> [--src <renderer/src>] [--anim <scan.json>]
        [--logs <folder with *.theirs / *.ours>]

Columns: clip, kind, file (its .ogg is there), game (which of the game's data name it), ours (what of ours names it),
status, note. status:
  heard     in a real game's sound log and in ours of the same recording
  played    ours names it where it plays (code or data it reads); moment and loudness not proven by a log
  unplayed  exported, but nothing of ours reads the field that names it
  missing   nothing of ours names it
  elsewhere of a part of the game that isn't in our version
  unreferenced  nothing of ours names it, and nothing in the exports or animations read here names it either
--anim is tools/assets/sound_anim_scan.py's json (the game's animation events, not ours). --logs: SimRecorder's SND lines and
RRBTD6_SOUND_LOG of a replay of the same recordings (tools/mod/sound_compare.py's inputs).
"""
import argparse
import collections
import csv
import glob
import json
import os
import re

# Parts of the game our version hasn't: Legends (Rogue, Frontier), Contested Territory, quests.
ELSEWHERE = re.compile(r"^UIEditor|Legends|RogueMonkey|Rogue[A-Z]|^CT[A-Z]|Contested|Quest|Frontier|Artifact|SiegeMonkey")
KINDS = [
    ("boss", r"^Boss|Bloonarius|Blastapopoulos|Vortex|Lych|Dreadbloon|DreadBloon|Phayze|Diamondback"),
    ("music", r"^Music|Theme(Upbeat)?$|Jingle|Fanfare|^Victory|^Defeat"),
    ("pet", r"^Pet[A-Z]"),
    ("emote", r"^Emote"),
    ("ui", r"^UI|^Gears|^Trophy|^Open[A-Z].*Shop"),
    ("map", r"^Removable|^UIProp|Flood|Greenhouse|^Ice(Crack|Break)"),
    ("pop", r"^Pop|Destroyed|^Hit"),
    ("place", r"^Place"),
    ("upgrade", r"Upgrade"),
    ("ability", r"^Activated|Ability"),
    ("voice", r"VO\d*$|Leak|Warning|Select|Moab|Bfb|Zomg|Ddt|Bad"),
]


def kind(name):
    return next((k for k, r in KINDS if re.search(r, name)), "attack")


def strings(o, out):
    if isinstance(o, str):
        out.add(o)
    elif isinstance(o, dict):
        for v in o.values():
            strings(v, out)
    elif isinstance(o, list):
        for v in o:
            strings(v, out)


def read_json(path):
    try:
        with open(path, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("root")
    ap.add_argument("out")
    ap.add_argument("--src", default="renderer/src")
    ap.add_argument("--anim")
    ap.add_argument("--logs")
    a = ap.parse_args()
    catalogue = sorted({n for v in read_json(os.path.join(a.root, "audio", "clip_index.json")).values() for n in v.values()})
    files = {os.path.splitext(os.path.basename(p))[0] for p in glob.glob(os.path.join(a.root, "audio", "*.ogg"))}
    files |= {os.path.splitext(os.path.basename(p))[0] for p in glob.glob(os.path.join(a.root, "audio", "*", "*.ogg"))}
    code = ""
    for p in glob.glob(os.path.join(a.src, "**", "*.rs"), recursive=True):
        with open(p, encoding="utf-8") as f:
            code += f.read()
    literals = set(re.findall(r'"([A-Za-z0-9_\- ]+)"', code))
    # (A family of clips named by a format string: "Pop0{}".)
    families = [re.compile("^" + re.sub(r"\\\{[^}]*\\\}", r"\\d+", re.escape(m)) + "$") for m in re.findall(r'"([A-Za-z]{4,}[A-Za-z0-9_]*\{[^}"]*\})"', code)]

    ours, game = collections.defaultdict(set), collections.defaultdict(set)
    data = {"game": "game/game.json", "mk": "game/game_mk.json", "bosses": "game/bosses.json", "powers": "game/powers.json",
            "minions": "game/boss_minions.json", "trophy": "game/trophy_changes.json", "emotes": "game/emotes.json",
            "map_sounds": "audio/map_sounds.json", "skins": "audio/skin_swaps.json"}
    for tag, rel in data.items():
        o = read_json(os.path.join(a.root, rel))
        if o is None:
            continue
        found = set()
        strings(o, found)
        for n in found:
            ours[n].add(tag)
            game[n].add(tag)
    for p in glob.glob(os.path.join(a.root, "maps", "*", "*.json")):
        found = set()
        strings(read_json(p), found)
        for n in found:
            ours[n].add("map")
            game[n].add("map")
    # Menus: a clip a screen's field names plays only where our code asks for that field.
    ui = read_json(os.path.join(a.root, "ui", "runtime", "ui_sounds.json")) or {}
    unread = collections.defaultdict(set)
    for field, clip in ui.get("fields", {}).items():
        game[clip].add("ui:" + field)
        if field in code or field.split(".")[-1] in literals:
            ours[clip].add("ui:" + field)
        else:
            unread[clip].add(field)
    for field, clips in ui.get("variants", {}).items():
        for clip in clips:
            game[clip].add("ui:" + field)
            if field in code:
                ours[clip].add("ui:" + field)
    for tag in ("tsm_buttons", "drag"):
        found = set()
        strings(ui.get(tag), found)
        for n in found:
            game[n].add("ui:" + tag)
            ours[n].add("ui:" + tag)
    if a.anim:
        scan = read_json(a.anim)
        for e in scan["events"]:
            if e[5]:
                game[e[5]].add("anim:" + e[1])
        for r in scan["behaviours"]:
            found = set()
            strings(r["clips"], found)
            for n in found:
                game[n].add(r["class"])
    for n in catalogue:
        if n in literals or any(f.match(n) for f in families):
            ours[n].add("code")

    heard = collections.Counter()
    if a.logs:
        from_guid = {k: v.rsplit(".", 1)[0] for k, v in (read_json(os.path.join(a.root, "catalog_audio.json")) or {}).items()}
        swaps = read_json(os.path.join(a.root, "audio", "skin_swaps.json")) or {}
        for theirs in glob.glob(os.path.join(a.logs, "*.theirs")):
            real = set()
            with open(theirs, encoding="utf-8") as f:
                for line in f:
                    p = line.split()
                    at = {"sim": 3, "limit": 4, "ui": 4, "uiclip": 4}.get(p[2])
                    if at and len(p) > at:
                        real.add(from_guid.get(p[at], p[at]))
            mine = set()
            with open(theirs[:-7] + ".ours", encoding="utf-8") as f:
                for line in f:
                    p = line.split("\t")
                    if p[0] in ("sim", "ui"):
                        mine.add(p[2])
            # (Which of Name01..NN plays is a draw: the family heard on both sides counts.)
            fam = lambda n: re.sub(r"\d+$", "", n)
            both = {fam(n) for n in real} & {fam(n) for n in mine}
            for n in real | mine:
                if fam(n) in both:
                    heard[n] += 1

    rows, total = [], collections.Counter()
    for n in catalogue:
        note = ""
        if ELSEWHERE.search(n):
            status = "elsewhere"
        elif heard[n]:
            status = "heard"
        elif ours[n]:
            status = "played"
        elif not game[n]:
            status = "unreferenced"
        elif unread[n]:
            status, note = "unplayed", "field not read: " + ", ".join(sorted(unread[n])[:3])
        else:
            status = "missing"
        total[status] += 1
        rows.append([n, kind(n), "yes" if n in files else "no", " ".join(sorted(game[n])[:4]), " ".join(sorted(ours[n])[:4]), status, note])
    with open(a.out, "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["clip", "kind", "file", "game", "ours", "status", "note"])
        w.writerows(rows)
    print(len(rows), "clips;", ", ".join(f"{k} {v}" for k, v in sorted(total.items())))
    by = collections.Counter((r[1], r[5]) for r in rows if r[5] in ("missing", "unplayed", "unreferenced"))
    print("missing or unplayed by kind:", ", ".join(f"{k} {s} {v}" for (k, s), v in sorted(by.items())))


if __name__ == "__main__":
    main()
