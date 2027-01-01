"""Recording scenarios for the map secrets and the Vengeful True Sun God that no recording has: tools/mod/scenarios/secrets/.

    python tools/mod/make_secret_scenarios.py

Spots come from tools/rec/placer.py (the game's own map dumps). What each shows is in WHAT.
"""
import json
import math
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "tools", "rec"))
import placer  # noqa: E402

OUT = os.path.join(ROOT, "tools", "mod", "scenarios", "secrets")
WHAT = {}


class Layout:
    def __init__(self, name):
        self.map, self.had = placer.Map(name), []

    def put(self, tid, at, lo, hi, track=0.0, area=None, **kw):
        """The free spot nearest `at` between lo and hi from it, `track` off the track at most."""
        base = tid.split("-")[0]
        spots = [(0, x, y) for x in range(-150, 151, 2) for y in range(-116, 117, 2)]
        spots = sorted((math.hypot(x - at[0], y - at[1]), x, y) for _, x, y in spots)
        for d, x, y in spots:
            if not lo <= d <= hi or track and self.map.dist((x, y)) > track:
                continue
            if self.map.terrain_ok(base, (x, y)) and not any(placer.overlap(base, (x, y), b, q) for b, q in self.had):
                self.had.append((base, (x, y)))
                return {"id": tid, "x": float(x), "y": float(y), **kw}
        raise SystemExit(f"no spot for {tid} on {self.map.name}")


def ups(path, at, n=5, step=6):
    return [{"frame": at + step * i, "path": path} for i in range(n)]


def write(name, what, seed, map_, rnd, frames, towers, **kw):
    WHAT[name] = what
    s = {"name": name, "map": map_, "difficulty": "Hard", "mode": "Standard", "round": rnd, "lives": 1000000000, "frames": frames,
         "seed": seed, "quit": True, "cash": 100000000, "spec_index": True, "towers": towers, **kw}
    json.dump(s, open(os.path.join(OUT, name + ".json"), "w"), indent=1)


def ritual(lay, at, skip=(), cheap=None, only=True, band=9.0):
    """A Super Monkey at `at` that becomes the Vengeful True Sun God: 4-0-0 at 200, 5-0-0 at 700, vengeful at 1000."""
    t = [lay.put("SuperMonkey-300", at, 0, 60, upgrades=[{"frame": 200, "path": 0}, {"frame": 700, "path": 0}])]
    c = (t[0]["x"], t[0]["y"])
    first, second = [("BombShooter", 0), ("Druid", 0), ("SpikeFactory", 0)], [("BananaFarm", 0), ("MonkeyAce", 2), ("TackShooter", 0), ("WizardMonkey", 1)]
    t += [lay.put(n, c, band, 45, upgrades=ups(p, 10 + 40 * i)) for i, (n, p) in enumerate(first)]
    for n, p in (("SuperMonkey-050", 1), ("SuperMonkey-005", 2)):
        if p not in skip:
            t.append(lay.put(n, c, 85, 260))
    # (Placed once the first ones are gone, on their spots too; the largest first.)
    kept = {(x["x"], x["y"]) for x in t[1:4]}
    lay.had = [x for x in lay.had if x[1] not in kept]
    for i, (n, p) in enumerate(second):
        t.append(lay.put(n, c, band, 58, place_frame=300, upgrades=ups(p, 310 + 40 * i, 2 if n == cheap else 5)))
    return t, c


def main():
    os.makedirs(OUT, exist_ok=True)
    mk = {"mk_nodes": ["ThereCanBeOnlyOne"]}

    lay = Layout("AncientPortal")
    eject = (96.0, -67.3)  # (map.json has y the other way up)
    t = [lay.put("SuperMonkey-250", eject, 0, 60), lay.put("TackShooter-205", eject, 0, 60, track=20), lay.put("BombShooter-520", eject, 0, 60)]
    taps = [{"frame": f, "kind": "click", "name": "BombClickActions"} for f in range(3000, 30000, 1500)]
    write("secret_portal_bomb_r63", "Ancient Portal: 15,000 pops near the bomb arm it; tapped again and again, the first tap that counts throws it (50 damage, 9 s stun)",
          778101, "AncientPortal", 63, 30000, t, map_actions=taps)
    lay = Layout("AncientPortal")
    t = [lay.put("SuperMonkey-250", (-60.0, -40.0), 0, 90), lay.put("TackShooter-205", (-60.0, -40.0), 0, 90, track=20)]
    write("secret_portal_bomb_far_r63", "The same with the towers far from it: only the pops within 70 count", 778102, "AncientPortal", 63, 15000, t,
          map_actions=[{"frame": f, "kind": "click", "name": "BombClickActions"} for f in range(3000, 15000, 3000)])

    names = ["LotusClickActions"] + [f"LotusClickActions ({i})" for i in range(1, 5)]
    trees = lambda f0, gap: [{"frame": f0 + gap * i + again, "kind": "click", "name": n} for i, n in enumerate(names) for again in (0, 120)]
    lay = Layout("LotusIsland")
    t = [lay.put("DartMonkey-205", (0.0, 0.0), 0, 150, track=24), lay.put("BombShooter-205", (0.0, 0.0), 0, 150, track=24)]
    write("secret_lotus_trees_r55", "Lotus Island: the five trees tapped as they get ready (180 s of round time), each twice", 778103, "LotusIsland", 55, 16000, t,
          map_actions=sorted(trees(3000, 50) + trees(11000, 500), key=lambda a: a["frame"]))
    lay = Layout("LotusIsland")
    t = [lay.put("SuperMonkey-400", (0.6, -40.0), 0, 12, upgrades=[{"frame": 300, "path": 0}]), lay.put("DartMonkey-205", (0.0, 0.0), 0, 150, track=24)]
    write("secret_lotus_trees_sungod_r55", "Lotus Island: a True Sun God on the platform takes 60 s off the trees' wait", 778104, "LotusIsland", 55, 16000, t,
          map_actions=sorted(trees(7300, 100) + trees(11000, 500), key=lambda a: a["frame"]))
    lay = Layout("LotusIsland")
    t, _ = ritual(lay, (0.6, -40.0), band=6.0)
    write("secret_lotus_trees_vengeful_r55", "Lotus Island: the Vengeful True Sun God on the platform turns the trees dark (stun 5 s, MOABs 2 s)", 778105, "LotusIsland", 55, 16000, t,
          map_actions=sorted(trees(8300, 100) + trees(11500, 500), key=lambda a: a["frame"]), **mk)

    for name, what, seed, rnd, frames, kw in (
            ("secret_vengeful_r60", "The Vengeful True Sun God, then rounds with its 25 more and doubled damage; x-5-x and x-x-5 upgrades refused", 778106, 60, 7000, {}),
            ("secret_vengeful_r90", "The same against MOAB-class bloons, with the Spectres and avatars its sacrifices make", 778107, 90, 7000, {}),
            ("secret_vengeful_cheap_r60", "One kind of the second sacrifice under 50,000: nothing happens", 778108, 60, 3000, {"cheap": "WizardMonkey"}),
            ("secret_vengeful_no_legend_r60", "No Legend of the Night: nothing happens", 778109, 60, 3000, {"skip": (2,)})):
        lay = Layout("Tutorial")
        t, c = ritual(lay, (0.0, 0.0), **kw)
        if rnd == 60 and not kw:
            for p in (1, 2):
                t.append(lay.put("SuperMonkey-000", c, 85, 260, place_frame=1200, upgrades=ups(p, 1300)))
        write(name, what, seed, "Tutorial", rnd, frames, t, **mk)

    # Adora: level 20 first, then the Sun God.
    hero = {"hero": "Adora"}
    lay = Layout("Tutorial")
    a = lay.put("Adora", (0.0, 0.0), 0, 90, track=24, level=20)
    c = (a["x"], a["y"])
    s = lay.put("SuperMonkey-400", c, 12, 40, upgrades=[{"frame": 900, "path": 0}])
    ball = lambda *fs: [{"frame": f, "name": "BallOfLight"} for f in fs]
    write("secret_adora_sungod_r60", "A level 20 Adora beside whom a True Sun God rises: 5 s without a shot, 24 more damage, 30 more pierce, a stronger Ball of Light (one before, one after)",
          778110, "Tutorial", 60, 5000, [{**a, "abilities": ball(300, 2400)}, s], **hero)
    lay = Layout("Tutorial")
    a = lay.put("Adora", (0.0, 0.0), 0, 90, track=24, level=19)
    s = lay.put("SuperMonkey-400", (a["x"], a["y"]), 12, 40, upgrades=[{"frame": 300, "path": 0}])
    write("secret_adora_level19_r60", "The same at level 19: she stays as she is", 778111, "Tutorial", 60, 2500, [a, s], **hero)
    for name, what, seed, map_, lo, hi, kw in (
            ("secret_adora_vengeful_r60", "The dark Adora: a Vengeful True Sun God within her range", 778112, "Tutorial", 45, 56, {}),
            ("secret_adora_out_of_range_r60", "She is within the temple's range, it isn't within hers (59): a Sun God, not dark", 778113, "Tutorial", 60, 64.5, {}),
            ("secret_adoras_temple_dark_r60", "Adora's Temple going dark with her (pictures)", 778114, "AdorasTemple", 45, 56,
             {"shots": [900, 1010, 1030, 1060, 1090, 1120, 1180, 1400]})):
        for at in [(0.0, 0.0)] + [(x, y) for x in range(-100, 101, 25) for y in range(-75, 76, 25)]:
            try:
                lay = Layout(map_)
                t, c = ritual(lay, at)
                t.insert(0, lay.put("Adora", c, lo, hi, level=20, abilities=ball(1800)))
                break
            except SystemExit:
                continue
        else:
            raise SystemExit(f"no layout on {map_}")
        write(name, what, seed, map_, 60, 5000, t, **hero, **mk, **kw)

    for k, v in WHAT.items():
        print(k, "-", v)
    print(len(WHAT), "scenarios")


if __name__ == "__main__":
    main()
