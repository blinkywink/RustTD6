"""A clean 4x hand cursor from the game's largest one (softwareXLarge HandCursor76 / HandCursorDown76),
for cursor sizes above 76 px: HandCursorHD / HandCursorDownHD (304x304, hotspot exactly 4x (25, 6)).
Lanczos on premultiplied colour, then the alpha edge and the colour edges steepened back to about
one output pixel, so the outline stays sharp without stair steps or a halo.
Usage: python -I cursor_hd.py <ui folder>
"""
import os
import sys

import numpy as np
from PIL import Image, ImageFilter

SCALE = 4


def upscale(src):
    im = np.asarray(src.convert("RGBA")).astype(np.float32) / 255
    a = im[..., 3]
    pm = im[..., :3] * a[..., None]
    w = im.shape[1] * SCALE

    def up(ch):
        return np.asarray(Image.fromarray(ch, "F").resize((w, w), Image.LANCZOS))

    big_a = up(a)
    colour = np.clip(np.stack([up(pm[..., i]) for i in range(3)], -1) / np.maximum(big_a, 1e-4)[..., None], 0, 1)
    alpha = np.clip((big_a - 0.5) * SCALE * 0.85 + 0.5, 0, 1)
    # Colour edges: luma pushed towards the local min / max, a ramp about one pixel wide.
    luma = colour @ np.array([0.299, 0.587, 0.114], np.float32)
    img = Image.fromarray(luma, "F")
    lo = np.asarray(img.filter(ImageFilter.MinFilter(SCALE + 1)))
    hi = np.asarray(img.filter(ImageFilter.MaxFilter(SCALE + 1)))
    mid, span = (lo + hi) / 2, np.maximum(hi - lo, 1e-3)
    k = np.clip((luma - mid) / span, -0.5, 0.5)
    k2 = np.clip((luma - mid) * SCALE * 0.6 / span, -0.5, 0.5)
    luma2 = np.clip(luma + (k2 - k) * span, 0, 1)
    colour = np.clip(colour + (luma2 - luma)[..., None], 0, 1)
    return Image.fromarray((np.dstack([colour, alpha[..., None]]) * 255 + 0.5).astype(np.uint8), "RGBA")


def main(ui):
    for small, big in (("HandCursor76", "HandCursorHD"), ("HandCursorDown76", "HandCursorDownHD")):
        path = os.path.join(ui, small + ".png")
        if os.path.exists(path):
            upscale(Image.open(path)).save(os.path.join(ui, big + ".png"))


if __name__ == "__main__":
    main(sys.argv[1])
