"""Pixel comparison of a real BTD6 screenshot with ours at the same recorded frame (visual parity checks).

  python tools/pixdiff.py real.png ours.png [diff.png] [--mask x0,y0,x1,y1 ...] [--region x0,y0,x1,y1 ...]
(--region: also print the share inside that rectangle)

Both are resized to 1920x1080 if needed. The shop panel (right 14.7%), the cash / lives / round counters (top bar) and any
--mask rectangles (pixels, 1920x1080) are ignored. Prints the share of compared pixels that differ by more than a small
threshold (sum of channel differences > 48, so antialiasing noise stays out) and writes a picture: ours dimmed, differing pixels red.

One share hides small faults (a bloon two pixels off, a texture too sharp): a scene passes only by tools/rec/visual_objects.py, object by object.
"""
import sys
from PIL import Image, ImageChops

args = [a for a in sys.argv[1:] if not a.startswith("--")]
masks = []
regions = []
rest = sys.argv[1:]
skip = set()
for i, a in enumerate(rest):
    if a in ("--mask", "--region"):
        (masks if a == "--mask" else regions).append(tuple(int(v) for v in rest[i + 1].split(",")))
        skip.add(rest[i + 1])
args = [a for a in args if a not in skip]
real, ours = args[0], args[1]
out = args[2] if len(args) > 2 else None
W, H = 1920, 1080
a = Image.open(real).convert("RGB").resize((W, H))
b = Image.open(ours).convert("RGB").resize((W, H))
d = ImageChops.difference(a, b).convert("RGB")
px = d.load()
valid = Image.new("L", (W, H), 255)
vp = valid.load()
rects = [(1640, 0, W, H), (0, 0, 640, 90), (1400, 0, 1640, 90)] + masks
for x0, y0, x1, y1 in rects:
    for y in range(max(0, y0), min(H, y1)):
        for x in range(max(0, x0), min(W, x1)):
            vp[x, y] = 0
n = bad = 0
vis = Image.eval(b, lambda v: v // 3)
vi = vis.load()
for y in range(H):
    for x in range(W):
        if not vp[x, y]:
            continue
        n += 1
        r, g, bl = px[x, y]
        if r + g + bl > 48:
            bad += 1
            vi[x, y] = (255, 0, 0)
print("differ %.3f%% (%d of %d compared)" % (100.0 * bad / n, bad, n))
for x0, y0, x1, y1 in regions:
    rn = rb = 0
    for y in range(y0, y1):
        for x in range(x0, x1):
            if vp[x, y]:
                rn += 1
                r, g, bl = px[x, y]
                rb += r + g + bl > 48
    print("region %d,%d,%d,%d: differ %.3f%% (%d of %d)" % (x0, y0, x1, y1, 100.0 * rb / max(rn, 1), rb, rn))
if out:
    vis.save(out)
