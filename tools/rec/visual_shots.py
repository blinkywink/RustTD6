"""Every shot's and effect's own picture against ours, by name and tower: which are drawn with the wrong art.

  python -P tools/rec/visual_shots.py <out.tsv> [--sheet <out.png>] <real dir>=<ours dir> ...

A share of the whole picture hides a small shot (a scene with 140 wrong darts scored 99 %), and visual_objects.py lists places, not kinds:
nearly every picture has something over its limit. Here each display of the capture (.fx VN lines: name and place) is cut out tightly, and a kind
(scene's tower + display name) counts by its MEDIAN over all its places, so what flies over one of them doesn't matter. Displays share names between
towers (Dart, Arrow, Shuriken): a name that agrees proves nothing, only the picture does.

Printed worst first: kind, places, median difference per channel, share of its places clearly off (over 24), the difference a tenth
of its places stay under. Not the single best place: a shot hidden under a plane or a bush agrees whatever its art (the Ace's darts, 124 places,
were wrong and had such ones), and what is drawn once in the open is off by itself.

What a shot leaves behind has rows of its own, for the cut at its middle passes a shot without its trail (Quincy's arrow, 0.07 with no fire):
  <name> around     the 96 pixels about it without the middle: ribbons, glows, what is bigger than the cut
  <name>/<system>   at the particles of each of its particle systems (.fx VP lines), 12 a picture
Explosions, ground effects and sub-towers are displays like the shots. The last line is the share of the clearly wrong pixels (over 32) that lie in
none of these places: the map's and the camera's own effects, the menus, and what only ours draws.
"""
import base64
import collections
import glob
import os
import re
import struct
import sys

import numpy as np
from PIL import Image

HALF = 16
WIDE = 48
PX = 5.3753


def turn(q, v):
    u, w = np.array(q[:3]), q[3]
    return v + 2 * np.cross(u, np.cross(u, v) + w * v)


def places(fx):
    """{shot: [(name, x, y)]} on a 1920x1080 picture, the particles as <name>/<system>."""
    # (132 bytes, the position first: the captures without the header.)
    out, k, size, at, systems = collections.defaultdict(list), None, 132, 0, collections.defaultdict(list)

    def add(shot, name, p):
        px, py = 835.4 + p[0] * PX, 540 - (p[2] * .866 + p[1] * .5) * PX
        if 56 - WIDE < px < 1580 + WIDE and -WIDE < py < 1080 + WIDE:
            out[shot].append((name, px, py))

    for line in open(fx, encoding="utf-8", errors="replace"):
        if line.startswith("VT "):
            k = int(line.split(" ", 2)[1])
        elif line.startswith("# particle size"):
            size = int(line.split()[3])
        elif line.startswith("LF P.m_Position "):
            at = int(line.split()[2])
        elif line.startswith("VN Engine/Objects/") and k is not None:
            f = line.split(" ", 3)
            add(k, f[1].split("/")[2].replace("(Clone)", ""), [float(v) for v in f[2].split(",")])
        elif line.startswith("VP Engine/Objects/") and k is not None:
            f = line.rstrip().split(" ")
            if len(f[-1]) < 8:
                continue
            raw, path = base64.b64decode(f[-1]), f[1].split("/")
            pts = np.array([struct.unpack_from("<3f", raw, o + at) for o in range(0, len(raw) - size + 1, size)])
            pos, rot, scale = ([float(v) for v in w.split(",")] for w in f[8:11])
            if len(pts):
                systems[path[2].replace("(Clone)", "") + "/" + path[-1].replace("(Clone)", "")].append((k, pts, np.array(pos), rot, np.array(scale)))
    for name, seen in systems.items():
        # (The capture doesn't say whose space the positions are in: in the world's they lie nearer the system than the map's middle.)
        world = sum(np.median(np.linalg.norm(p - o, axis=1)) < np.median(np.linalg.norm(p, axis=1)) for _, p, o, _, _ in seen) * 2 > len(seen)
        for shot, pts, pos, rot, scale in seen:
            for p in pts[:: max(1, len(pts) // 12)][:12]:
                add(shot, name, p if world else pos + turn(rot, p * scale))
    return out


def main():
    out, *args = sys.argv[1:]
    sheet = args.pop(args.index("--sheet") + 1) if "--sheet" in args else None
    pairs = [a.split("=") for a in args if "=" in a]
    kinds, wrong, missed = collections.defaultdict(list), 0, collections.Counter()
    for real, ours in pairs:
        for fx in sorted(glob.glob(os.path.join(real, "*.fx"))):
            scene = os.path.basename(fx)[:-3]
            tower = re.sub(r"_[ab]$", "", scene.split("_", 1)[-1])
            shots = [k for k in (re.search(r"_(\d+)\.png$", f) for f in glob.glob(os.path.join(glob.escape(ours), scene + "_*.png"))) if k]
            shots = {int(m[1]) for m in shots}
            if not shots:
                continue
            for k, items in places(fx).items():
                f = f"{scene}_{k}.png"
                if k not in shots or not os.path.exists(os.path.join(real, f)):
                    continue
                a, b = (np.asarray(Image.open(os.path.join(d, f)).convert("RGB"), np.int16) for d in (real, ours))
                if a.shape != b.shape:
                    continue
                diff, free = np.abs(a - b), np.ones(a.shape[:2], bool)
                each = diff.mean(2)
                for name, x, y in items:
                    x, y = int(x), int(y)
                    box = slice(y - HALF, y + HALF), slice(x - HALF, x + HALF)
                    # (A shot past the picture's edge still trails into it: Quincy's fire.)
                    inside = HALF + 40 < x < 1580 and HALF < y < 1080 - HALF
                    mid = float(each[box].mean()) if inside else 0.0
                    if inside:
                        kinds[tower, name].append((mid, real, ours, f, x, y))
                        free[box] = False
                    if "/" not in name:
                        wide = slice(max(0, y - WIDE), y + WIDE), slice(max(56, x - WIDE), min(1580, x + WIDE))
                        n, m = each[wide].size, 4 * HALF * HALF * inside
                        if n - m < 1000:
                            continue
                        kinds[tower, name + " around"].append(((float(each[wide].sum()) - mid * m) / (n - m), real, ours, f, x, y))
                        free[wide] = False
                off = diff[:, 56:1580].max(2) > 32
                wrong += int(off.sum())
                missed[f] += int((off & free[:, 56:1580]).sum())
    rows = []
    for (tower, name), v in kinds.items():
        d = np.array([x[0] for x in v])
        rows.append((float(np.median(d)), tower, name, len(v), float((d > 24).mean()), float(np.percentile(d, 10)), sorted(v)))
    rows.sort(key=lambda r: -r[0])
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        f.write("tower\tname\tplaces\tmedian\toff\ttenth\tmedian place\n")
        for m, tower, name, n, off, best, v in rows:
            p = v[len(v) // 2]
            f.write(f"{tower}\t{name}\t{n}\t{m:.2f}\t{off:.2f}\t{best:.2f}\t{p[3]} {p[4]},{p[5]}\n")
    print(len(rows), "kinds,", sum(r[3] for r in rows), "places")
    print(f"{missed.total() * 100 / max(1, wrong):.1f} % of the clearly wrong pixels lie in none of them, most in", *(f for f, _ in missed.most_common(5)))
    if sheet:
        keep = [r for r in rows if r[3] >= 3 and r[0] > 8 and r[4] > .15][:90]
        big = Image.new("RGB", (6 * 220, (len(keep) + 5) // 6 * 122), "white")
        from PIL import ImageDraw
        draw = ImageDraw.Draw(big)
        for i, (m, tower, name, n, off, best, v) in enumerate(keep):
            x0, y0 = i % 6 * 220, i // 6 * 122
            draw.text((x0 + 2, y0), f"{tower[:16]} {name[:18]} {best:.0f}", "black")
            _, real, ours, f, x, y = v[len(v) * 3 // 4]
            for j, d in enumerate((real, ours)):
                big.paste(Image.open(os.path.join(d, f)).convert("RGB").crop((x - 25, y - 25, x + 25, y + 25)).resize((105, 105)), (x0 + j * 107, y0 + 13))
        big.save(sheet)


if __name__ == "__main__":
    main()
