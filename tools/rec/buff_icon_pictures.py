"""The tower panel's buff icons, the real game beside ours (scenes: gen_buff_icon_scenes.py).

    1. record tools/mod/scenarios/buff_icons/*.json with RECORD_SPEED=1 (a batch of their own: full textures are chosen once per launch)
    2. python tools/rec/visual_bench.py ours <rec dir> <out dir> <exe folder> <exe> --scenes tools/mod/scenarios/buff_icons
    3. python tools/rec/buff_icon_pictures.py <rec dir> <out dir> [--alone]        -> <out dir>/icons_<n>.png, one row per picture: real, ours, difference

Before the real recordings are there, what ours shows alone:

    python tools/rec/buff_icon_pictures.py stand-ins <dir> --data <game.json>
    then steps 2 and 3 with <dir> in place of <rec dir> (3 with --alone: ours on both sides)

(files with the recorder's header lines and an empty round: `ours` plays the towers and presses itself.)

Prints per picture the share of pixels off by more than 32 where the icons are (measured round the selected tower, from our own log),
which icons ours shows, and what the scene should show. The board moves behind the icons, so a small share isn't zero.
"""
import glob
import json
import os
import re
import sys

import numpy as np
from PIL import Image, ImageChops, ImageDraw

SCENES = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "mod", "scenarios", "buff_icons")
LINE = re.compile(r"buffs (\d+) (\S+) (\[[^]]*\]) at (-?\d+) (-?\d+) of (\d+) (\d+): (.*)")
ICON = re.compile(r'\("([^"]+)", (\d+), (\w+), (\d+)\)')
W, H, PER_PAGE = 1920, 1080, 10


def shown(log):
    """{sim step: (tower, x, y, icons)} at 1920 x 1080."""
    out = {}
    for m in map(LINE.search, open(log, errors="replace")):
        if m:
            w, h = int(m[6]), int(m[7])
            icons = [i + (f" x{n}" if n != "0" else f" ({r} rounds)" if r != "0" else "") + ("" if on == "true" else " grey") for i, n, on, r in ICON.findall(m[8])]
            out[int(m[1])] = (f"{m[2]} {m[3]}", int(m[4]) * W // w, int(m[5]) * H // h, icons)
    return out


def stand_ins(out, data):
    """A .rec and .fx per scene as the recorder would head them."""
    tiers = json.load(open(data, encoding="utf-8"))["tower_tiers"]
    os.makedirs(out, exist_ok=True)
    for scene in sorted(glob.glob(os.path.join(SCENES, "*.json"))):
        sc = json.load(open(scene, encoding="utf-8"))
        ts, body = sc["towers"], []
        head = [f"# SimRecorder {sc['name']} map={sc['map']} difficulty={sc['difficulty']} round={sc['round']} mode={sc['mode']}", f"# seed {sc['seed']}"]
        head += [f"# tower {t['id']} {t['x']} {t['y']}" for t in ts]
        head += [f"# herolevel {k} {t['level']} {t['id']} xp 0" for k, t in enumerate(ts) if t.get("level")]
        head += [f"# target {k} {t['target']}" for k, t in enumerate(ts) if t.get("target")]
        head += [f"# geraldo {g['frame']} {g['item']} {g['x']} {g['y']}" for g in sc.get("geraldo", [])]
        if sc.get("mk"):
            head.append("# knowledge ffffffff,3fffffff,3fffff,1fffff,1fff,7fff")   # (all of it)
        live = list(range(len(ts)))
        does = [(t["sell_frame"], k, "sell", None) for k, t in enumerate(ts) if t.get("sell_frame", -1) >= 0]
        does += [(u["frame"], k, "upgrade", u) for k, t in enumerate(ts) for u in t.get("upgrades", [])]
        does += [(a["frame"], k, "ability", a) for k, t in enumerate(ts) for a in t.get("abilities", [])]
        for f, k, what, a in sorted(does, key=lambda d: d[:2]):
            n = live.index(k)
            if what == "sell":
                body.append(f"# sell {n} {f}")
                live.remove(k)
            elif what == "upgrade":
                body.append(f"# upgrade {n} {a['path']} {f}")
                if a["path"] == 3:   # the Paragon takes the other two tier 5s
                    base = ts[k]["id"].split("-")[0]
                    live = [j for j in live if j == k or ts[j]["id"].split("-")[0] != base]
            else:
                base, _, code = ts[k]["id"].partition("-")
                all_tiers = tiers[base]
                tier = all_tiers["paragon"]["tier"] if any(u["path"] == 3 for u in ts[k].get("upgrades", [])) else all_tiers["tiers"][f"{ts[k]['level']}00" if "level" in ts[k] else code or "000"]
                model = next(x["model"] for x in tier["abilities"] if a["name"] in x["model"]).replace(" ", "_")
                body.append(f"# tabilityat {n} {model} {f} {live.index(a['target'])} 0 0 -" if "target" in a else f"# tability {n} {model} {f} 1 1")
        with open(os.path.join(out, sc["name"] + ".rec"), "w", newline="\n") as w:
            w.write("\n".join(head + body + [f"F {f + 4} {f} {sc['round'] - 1} 10000000 1000000" for f in range(1, sc["frames"] + 1)]) + "\n")
        with open(os.path.join(out, sc["name"] + ".fx"), "w", newline="\n") as w:
            w.write("".join(f"VT {s} 0 0 {s + 4}\n" for s in sc["shots"]))


def main(real, mine):
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    from visual_bench import moments
    rows, missing = [], []
    for scene in sorted(glob.glob(os.path.join(SCENES, "*.json"))):
        sc = json.load(open(scene, encoding="utf-8"))
        rec, log = os.path.join(real, sc["name"] + ".rec"), os.path.join(mine, sc["name"] + ".log")
        at = moments(rec)[0] if os.path.exists(rec) and os.path.exists(rec[:-4] + ".fx") else {}
        logs = shown(log) if os.path.exists(log) else {}
        for name, want in sc["wants"].items():
            a, b = os.path.join(real, name), os.path.join(mine, name)
            step = at.get(int(name[:-4].rsplit("_", 1)[1]))
            hit = logs.get(step)
            if not os.path.exists(a) and os.path.exists(b) and hit and "--alone" in sys.argv:
                a = b
            if not (os.path.exists(a) and os.path.exists(b) and hit):
                missing.append(f"{name} ({'no real picture' if not os.path.exists(a) else 'no picture of ours' if not os.path.exists(b) else 'nothing selected in ours'})")
                continue
            tower, x, y, icons = hit
            # (Rows of four 100-unit icons, 12 apart and 30 high, from 200 units over the tower, at half size.)
            x0, y0 = min(max(x - 230, 0), W - 460), min(max(y - 380, 0), H - 300)
            p, q = (Image.open(f).convert("RGB").resize((W, H)).crop((x0, y0, x0 + 460, y0 + 300)) for f in (a, b))
            d = ImageChops.difference(p, q)
            top = np.asarray(d).max(2)[max(0, y - 100 - 65 * max(1, -(-len(icons) // 4)) - y0):max(1, y - 95 - y0)]
            rows.append((name[:-4], 100 * float((top > 32).mean()) if top.size else 0.0, tower, icons, want, p, q, d))
    for n, share, tower, icons, want, *_ in rows:
        print(f"{n}  {share:.1f} %  {tower}\n    ours: {', '.join(icons) or 'none'}\n    want: {want}")
    for k in range(0, len(rows), PER_PAGE):
        part = rows[k:k + PER_PAGE]
        sheet = Image.new("RGB", (3 * 470, 330 * len(part)), "white")
        for r, (n, share, tower, icons, want, *pics) in enumerate(part):
            ImageDraw.Draw(sheet).text((4, 330 * r + 6), f"{n}  {tower}  {share:.1f} %  |  real, ours, difference  |  want: {want}", fill="black")
            for c, pic in enumerate(pics):
                sheet.paste(pic, (470 * c, 330 * r + 24))
        sheet.save(os.path.join(mine, f"icons_{k // PER_PAGE + 1}.png"))
    print(len(rows), "pictures compared,", len(missing), "missing")
    for m in missing:
        print("  missing", m)


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["stand-ins"] and "--data" in a:
        stand_ins(a[1], a[a.index("--data") + 1])
    elif len(a) >= 2:
        main(*a[:2])
    else:
        print(__doc__)
