#!/usr/bin/env python3
"""Lay our sound log beside the recorder's log of the real game.

usage: python -I tools/mod/sound_compare.py <theirs> <ours> [--all]

Both are tab separated, one call a line:
  sim  frame  clip  volume  limit  limiter_frames  delay  type  heard
  ui   frame  clip  volume  button-or-screen
Theirs comes from the recorder's hooks on AudioManagerSim.PlaySound, AudioLimiterManager.PlaySound and the UI's
SoundManager; ours from RRBTD6_SOUND_LOG. Sim lines are matched per frame and clip. A clip of a random group (Name01,
Name02) matches any of its group: which one plays comes from the game's unsynced generator.
"""
import collections, json, os, re, sys


def clip_names():
    """{guid: clip name}: the recorder logs an AudioClipReference's GUID."""
    for path in ("local_extracted/catalog_audio.json", os.environ.get("RRBTD6_CATALOG_AUDIO", "")):
        if path and os.path.exists(path):
            return {k: v.rsplit(".", 1)[0] for k, v in json.load(open(path, encoding="utf-8")).items()}
    print("no catalog_audio.json (RRBTD6_CATALOG_AUDIO): GUIDs stay unnamed", file=sys.stderr)
    return {}


SLIDER = {"FX": "0", "Music": "1", "Voice": "2", "VO": "2", "Pets": "3"}


def delay(v):
    return "0" if v.startswith("-") else v


def recorder_row(f, names):
    """A recording's "SND frame sim|limit <open> args..." line in our columns (SimRecorder SoundLog: the methods' argument order)."""
    frame, kind = f[1], f[2]
    if kind == "sim" and len(f) >= 13:
        a = f[3:]  # clip loop unique uniqueId volume pitch delay groupId groupLimit audioType
        return ["sim", frame, names.get(a[0], a[0]), a[4], a[8], "-1", delay(a[6]), SLIDER.get(a[9], a[9]), "1"]
    if kind == "limit" and len(f) >= 16:
        a = f[4:]  # clip loop unique uniqueId volume groupId groupLimitId groupLimit limitCounter delay audioType pitch
        return ["sim", frame, names.get(a[0], a[0]), a[4], a[7], a[8], delay(a[9]), SLIDER.get(a[10], a[10]), "0" if f[3] == "0" else "1"]
    if kind in ("ui", "uiclip") and len(f) >= 5:
        return ["ui", frame, names.get(f[4], f[4]), "", f[3]]
    return None


def read(path):
    out, names = [], None
    for line in open(path, encoding="utf-8", errors="replace"):
        if line.startswith("SND "):
            names = clip_names() if names is None else names
            row = recorder_row(line.split(), names)
            if row:
                out.append(row)
            continue
        f = line.rstrip("\n").split("\t")
        if len(f) >= 4 and f[0] in ("sim", "ui"):
            out.append(f)
    return out


def group(clip):
    return re.sub(r"\d+$", "", clip)


def differ(a, b):
    try:
        return abs(float(a) - float(b)) > 1e-3
    except ValueError:
        return a != b


def main():
    theirs, ours = read(sys.argv[1]), read(sys.argv[2])
    for kind in ("sim", "ui"):
        a, b = collections.defaultdict(list), collections.defaultdict(list)
        for d, rows in ((a, theirs), (b, ours)):
            for r in rows:
                if r[0] == kind:
                    d[(int(r[1]) if kind == "sim" else 0, group(r[2]))].append(r)
        right, wrong, missing, extra = 0, [], [], []
        for key in sorted(set(a) | set(b)):
            x, y = a.get(key, []), b.get(key, [])
            for r, s in zip(x, y):
                diff = [n for n, i in (("volume", 3), ("limit", 4), ("frames", 5), ("delay", 6), ("type", 7))
                        if kind == "sim" and i < len(r) and i < len(s) and differ(r[i], s[i])]
                if kind == "ui" and r[3] and abs(float(r[3]) - float(s[3])) > 1e-3:
                    diff = ["volume"]
                if diff:
                    wrong.append((key, diff, r, s))
                else:
                    right += 1
            missing += x[len(y):]
            extra += y[len(x):]
        louder = sum("volume" in d for _, d, _, _ in wrong)
        print(f"{kind}: {right + len(wrong)} same clip at the same frame ({louder} of them another volume, {len(wrong) - louder} another setting), "
              f"{len(missing)} missing in ours, {len(extra)} extra in ours")
        every = "--all" in sys.argv
        for name, rows in (("missing", missing), ("extra", extra)):
            for clip, n in collections.Counter(group(r[2]) for r in rows).most_common(None if every else 15):
                first = next(r for r in rows if group(r[2]) == clip)
                print(f"  {name} {clip}: {n} (first at frame {first[1]})")
        for key, diff, r, s in wrong[: None if every else 15]:
            print(f"  wrong {key[1]} at {key[0]}: {','.join(diff)} theirs {r[3:]} ours {s[3:]}")


if __name__ == "__main__":
    main()
