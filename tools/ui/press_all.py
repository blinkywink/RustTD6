"""Presses every button of our menu screens, one per run, and says what changed on the screen (automatic runs, a machine without a
person at it). Needs the game's data in <run folder>/local_extracted.

    python3 tools/ui/press_all.py <game program> <run folder> <out folder> <screen> [<screen> ...]

A screen is an RRBTD6_FRONT page or one of MATCH's in a match. RRBTD6_DEAD_BUTTONS names the buttons; two runs without a press show what moves by itself; then each
button is pressed in a run of its own, the mouse taken away again, and the picture 100 frames later compared with the runs without:
    <screen> | <button> | <x>,<y> | <share of the picture changed, %> | <new lines the game wrote>
in <out>/presses.txt. Every run has its own copy of the settings and profile; PRESS_JOBS runs (3) at a time. SKIP names what leaves the game or the test.
"""
import itertools
import os
import re
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image

LIST, PRESS, LOOK, END = 120, 130, 230, 236
SKIP = re.compile(r"Quit|ExitGame|Nexus|Privacy|Terms|Website|Discord|Twitter|YouTube|Facebook|Credits|Upload|Publish", re.I)


MATCH = {"g_hud": {}, "g_tower": dict(RRBTD6_PLACE="300", RRBTD6_TOWERS="DartMonkey", RRBTD6_TIERS="302", RRBTD6_SELECT="0"), "g_hero": dict(RRBTD6_PLACE="300", RRBTD6_TOWERS="Quincy", RRBTD6_SELECT="0"),
         "g_pause": dict(RRBTD6_MENU="pause"), "g_upgrades": dict(RRBTD6_PLACE="300", RRBTD6_TOWERS="DartMonkey", RRBTD6_MENU="upgrades"), "g_hero_levels": dict(RRBTD6_PLACE="300", RRBTD6_TOWERS="Quincy", RRBTD6_MENU="hero_levels"),
         "g_victory": dict(RRBTD6_MENU="victory"), "g_defeat": dict(RRBTD6_MENU="defeat"), "g_sandbox": dict(RRBTD6_SANDBOX="Red")}


def run(game, cwd, shot, screen, press=None):
    env = dict(os.environ, RRBTD6_AUTOTEST=str(shot), RRBTD6_WINDOW="1600x900", RRBTD6_FRAMES=str(END),
               RRBTD6_PRESENT_SHOTS=str(LOOK), RRBTD6_DEAD_BUTTONS=str(LIST))
    env.update(dict(MATCH[screen], RRBTD6_MAP="tutorial", RRBTD6_CASH="100000", RRBTD6_MENU_LEAD=str(END - 40)) if screen in MATCH else dict(RRBTD6_FRONT=screen))
    env["PATH"] = f"{shot.parent / 'bin'}:{env['PATH']}"  # (our own `open`: a link is noted, not opened)
    if press:
        env.pop("RRBTD6_DEAD_BUTTONS")
        env["RRBTD6_AUTOTEST_INPUT"] = f"{PRESS - 4}:move@{press[0]}@{press[1]},{PRESS}:click@{press[0]}@{press[1]},{PRESS + 10}:move@1@1"
    else:
        env["RRBTD6_AUTOTEST_INPUT"] = f"{PRESS + 10}:move@1@1"
    try:
        out = subprocess.run([game], cwd=cwd, env=env, capture_output=True, timeout=90, text=True, errors="replace")
        text = out.stdout + out.stderr
    except subprocess.TimeoutExpired as e:
        text = "TIMEOUT " + str(e.stderr or "")[-200:]
    made = sorted(shot.parent.glob(shot.name + f".{LOOK}*"))
    pic, scale = None, 1
    if made:
        whole = Image.open(made[0]).convert("RGB")
        pic, scale = np.asarray(whole.resize((800, 450))).astype(int), round(whole.width / 1600)
    for f in shot.parent.glob(shot.name + "*"):
        f.unlink()
    return pic, text, scale


def lines(text):
    return {re.sub(r"[\d.]+", "#", x) for x in text.splitlines() if not re.search(r"autotest (button|dead|input|picture|frame)|fps|ms\b", x)}


def folder(cwd, at, n):
    """A run folder of its own for worker n: big data linked, small files (settings, profile) copied."""
    w = at / f"run{n}"
    shutil.rmtree(w, ignore_errors=True)
    (w / "local_extracted").mkdir(parents=True)
    for p in cwd.iterdir():
        if p.name != "local_extracted" and p.name in ("mods", "mods_btd6_community", "maps_btd6_community", "community_challenges"):
            (w / p.name).symlink_to(p.resolve())
    for name in ("settings.json",):
        if (cwd / name).is_file():
            shutil.copy2(cwd / name, w)
    for p in (cwd / "local_extracted").iterdir():
        if p.is_file() and p.stat().st_size < 3_000_000:
            shutil.copy2(p, w / "local_extracted")
        else:
            (w / "local_extracted" / p.name).symlink_to(p.resolve())
    return w


def main(game, cwd, out, *screens):
    game, cwd, out = str(Path(game).resolve()), Path(cwd).resolve(), Path(out).resolve()
    out.mkdir(parents=True, exist_ok=True)
    (out / "bin").mkdir(exist_ok=True)
    for n in ("open", "xdg-open"):
        (out / "bin" / n).write_text('#!/bin/sh\necho "opens $*" >&2\n')
        (out / "bin" / n).chmod(0o755)
    listed, ids = out / "presses.txt", itertools.count()
    done = {tuple(x.split(" | ")[:3]) for x in listed.read_text().splitlines()} if listed.is_file() else set()

    def one(screen, press=None):
        n = next(ids)
        w = folder(cwd, out, n)
        try:
            return run(game, w, out / f"x{n}.png", screen, press)
        finally:
            shutil.rmtree(w, ignore_errors=True)

    with ThreadPoolExecutor(int(os.environ.get("PRESS_JOBS", "3"))) as pool:
        for screen in screens:
            (a, text, scale), (b, more, _) = pool.map(lambda _: one(screen), range(2))
            if a is None or b is None:
                print(screen, "| no picture |", text[-200:].replace("\n", " / "), flush=True)
                continue
            Image.fromarray(a.astype("uint8")).save(out / f"{screen}.jpg", quality=85)
            busy = np.abs(a - b).max(2) > 12
            for _ in range(4):
                busy = busy | np.roll(busy, 1, 0) | np.roll(busy, -1, 0) | np.roll(busy, 1, 1) | np.roll(busy, -1, 1)
            usual = lines(text) | lines(more)
            buttons = [(m[1], int(m[2]), int(m[3])) for m in re.finditer(r"autotest button: (.+) at (-?\d+),(-?\d+) (\d+)x(\d+)", text)]
            todo = [b for b in dict.fromkeys(buttons) if not SKIP.search(b[0]) and (screen, b[0], f"{b[1]},{b[2]}") not in done]
            for (name, x, y), (c, told, _) in zip(todo, pool.map(lambda b: one(screen, (b[1] * scale, b[2] * scale)), todo)):
                share = -1.0 if c is None else 100.0 * float(((np.abs(c - a).max(2) > 24) & ~busy).mean())
                if c is not None and share > 0:
                    Image.fromarray(c.astype("uint8")).save(out / f"{screen}.{name.replace('/', '_')[-40:]}.{x}.{y}.jpg", quality=80)
                new = "; ".join(sorted(lines(told) - usual))[:200]
                with open(listed, "a") as f:
                    f.write(f"{screen} | {name} | {x},{y} | {share:.2f} | {new}\n")
            print(screen, len(buttons), "buttons,", len(todo), "pressed;", "busy", round(100 * float(busy.mean())), "%", flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
