#!/usr/bin/env python3
"""The placement scenarios (tools/mod/scenarios/ctl_place_*.json): our game's pointer lines against
the real game's recording.

  python3 tools/rec/placing_compare.py --play target/game/btd6-game [names...]
      plays each scenario through our window input (renderer/src/pointer_play.rs; run from the
      repository, where local_extracted is) and compares with research/dumps/recordings/<name>.rec.
  --rec DIR  recordings; --logs DIR  our logs (default target/placing).

A frame is matched by (pointer step, frames since it). Reported per scenario: the first differing
frame and field; for the grid scenarios also how many positions and valid (yes/no) differ."""
import argparse, glob, json, os, subprocess, sys

FLOATS = ("cursor", "entity", "last")
TOLERANCE = 0.05


def parse(path):
    """{(step, k): fields}; k counts the frames since that step."""
    rows, seen = {}, {}
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            if not line.startswith("PTR "):
                continue
            parts = [p.split() for p in line.split(" | ")]
            if len(parts) < 7:
                continue
            _, frame, step, op = parts[0]
            row = {"frame": frame, "op": op.split(":")[0]}
            for p in parts[1:5]:
                row[p[0]] = p[1:]
            flags = parts[5]
            row.update(zip(flags[0::2], flags[1::2]))
            row["valid"] = parts[6][1]
            tail = parts[7]
            row.update(zip(tail[0::2], tail[1::2]))
            k = seen.get(step, 0)
            seen[step] = k + 1
            rows[(int(step), k)] = row
    return rows


def differs(field, a, b):
    if field in FLOATS or field == "cash":
        a, b = a if isinstance(a, list) else [a], b if isinstance(b, list) else [b]
        if len(a) != len(b):
            return True
        return any(x != y if "-" in (x, y) else abs(float(x) - float(y)) > TOLERANCE for x, y in zip(a, b))
    return a != b


# (frame is shown, not compared by itself: rows are matched by step. The screen point is each
# window's own.)
FIELDS = ("frame", "op", "inworld", "placing", "tower", "ignoreup", "nudge", "selected", "valid",
          "cursor", "entity", "last", "towers", "cash")


def compare(name, theirs, ours, grid):
    if not theirs:
        return f"{name}: no PTR lines in the recording"
    if not ours:
        return f"{name}: no PTR lines from ours"
    keys = sorted(theirs.keys() & ours.keys())
    first, positions, valid, samples = None, 0, 0, []
    for key in keys:
        a, b = theirs[key], ours[key]
        # (Over the shop ours has no ground point under the cursor, written as 1e9: not compared.)
        bad = [f for f in FIELDS if not (f == "cursor" and abs(float(b[f][0])) >= 1e8) and differs(f, a.get(f), b.get(f))]
        if bad and first is None:
            f = bad[0]
            first = f"step {key[0]}+{key[1]} frame {a['frame']} {a['op']}: {f} game {a.get(f)} ours {b.get(f)}" + (
                f" (also {', '.join(bad[1:])})" if bad[1:] else "")
        p, v = differs("entity", a.get("entity"), b.get("entity")), a["valid"] != b["valid"]
        positions += p
        valid += v
        if v and len(samples) < 5:
            samples.append(f"  valid at {' '.join(a['entity'])}: game {a['valid']} ours {b['valid']}")
    missing, extra = len(theirs.keys() - ours.keys()), len(ours.keys() - theirs.keys())
    out = f"{name}: {len(keys)} frames, " + (f"first {first}" if first else "no field differs")
    if missing or extra:
        out += f"; only in game {missing}, only in ours {extra}"
    if grid:
        out += f"\n  grid: positions differing {positions}, valid differing {valid}" + "".join("\n" + s for s in samples)
    return out


def play(exe, scenario, sc, logs):
    name = sc["name"]
    log = os.path.join(logs, name + ".ptr")
    if os.path.exists(log):
        os.remove(log)
    settings = os.path.join(logs, name + ".settings.json")
    with open(settings, "w") as f:
        json.dump({"mode": sc.get("difficulty", "Medium")}, f)
    env = dict(os.environ, RRBTD6_AUTOTEST=os.path.abspath(os.path.join(logs, name + ".png")),
               RRBTD6_PLACE_PLAY=os.path.abspath(scenario), RRBTD6_PLACE_LOG=os.path.abspath(log),
               RRBTD6_SETTINGS=os.path.abspath(settings), RRBTD6_MAP=sc.get("map", "Tutorial").lower(),
               RRBTD6_CASH=str(sc.get("cash", 650)), RRBTD6_SEED=str(sc.get("seed", 0)), RRBTD6_SPEED="1",
               RRBTD6_WINDOW="1600x900")
    with open(os.path.join(logs, name + ".out"), "w") as out:
        try:
            code = subprocess.run([exe], env=env, stdout=out, stderr=out, timeout=600).returncode
        except subprocess.TimeoutExpired:
            code = "timeout"
    if code != 0:
        print(f"{name}: our run ended with {code}, see {out.name}")


def main():
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("names", nargs="*")
    ap.add_argument("--play", help="our game's executable: run the scenarios first")
    ap.add_argument("--rec", default=os.path.join(root, "research", "dumps", "recordings"))
    ap.add_argument("--logs", default=os.path.join(root, "target", "placing"))
    args = ap.parse_args()
    os.makedirs(args.logs, exist_ok=True)
    for scenario in sorted(glob.glob(os.path.join(root, "tools", "mod", "scenarios", "ctl_place_*.json"))):
        name = os.path.splitext(os.path.basename(scenario))[0]
        if args.names and name not in args.names:
            continue
        with open(scenario) as f:
            sc = json.load(f)
        if args.play:
            play(os.path.abspath(args.play), scenario, sc, args.logs)
        ours, theirs = os.path.join(args.logs, name + ".ptr"), os.path.join(args.rec, name + ".rec")
        if not os.path.exists(ours):
            print(f"{name}: no log of ours")
        elif not os.path.exists(theirs):
            print(f"{name}: ours {len(parse(ours))} frames; no recording ({theirs})")
        else:
            print(compare(name, parse(theirs), parse(ours), "_grid_" in name))


if __name__ == "__main__":
    sys.exit(main())
