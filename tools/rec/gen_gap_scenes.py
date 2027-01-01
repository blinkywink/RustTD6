"""Picture scenes for what no real picture was ever compared with, by pixels (docs/dev/research/gap-hunt.md, table 3).

    python tools/rec/gen_gap_scenes.py <out dir>

gap_1_map_<Map>              every map without a seeded capture, empty, four moments (what moves on it)
gap_1_bloons_<kind>          every kind of bloon coming in one after another
gap_2_tier_<Tower>_<path>    tiers 1 to 4 of one path side by side
gap_3_hero_<Hero>_l<level>   the hero's looks before level 20
gap_3_paragon_<Tower>        a paragon's own attack
gap_4_<fix>                  the gap hunt's own fixes (`--fixes`: only these)
Scenes as visual_bench.py's (its `ours` and `table` read them). Needs placer.py's inputs (game.json and the recorder's map dumps).
"""
import json
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import placer  # noqa: E402
import visual_bench as vb  # noqa: E402

# Captured with the seed already (visuals, 2026-12-25 to 12-29).
DONE_MAPS = {"Tutorial", "AdorasTemple", "Cracked", "Cubism", "Hedge", "InTheLoop", "Logs", "Resort", "Tinkerton"}
HERO_LEVELS = (1, 3, 7, 10)   # where the model changes, but for 20 (captured)
KINDS = {
    "plain": "Red Blue Green Yellow Pink Purple White Black Zebra Lead Rainbow Ceramic Moab Bfb Zomg Ddt Bad",
    "camo": "RedCamo BlueCamo GreenCamo YellowCamo PinkCamo PurpleCamo WhiteCamo BlackCamo ZebraCamo LeadCamo RainbowCamo CeramicCamo DdtCamo",
    "regrow": "RedRegrow BlueRegrow GreenRegrow YellowRegrow PinkRegrow PurpleRegrow WhiteRegrow BlackRegrow ZebraRegrow LeadRegrow RainbowRegrow "
              "CeramicRegrow",
    "regrowcamo": "RedRegrowCamo BlueRegrowCamo GreenRegrowCamo YellowRegrowCamo PinkRegrowCamo PurpleRegrowCamo WhiteRegrowCamo BlackRegrowCamo "
                  "ZebraRegrowCamo LeadRegrowCamo RainbowRegrowCamo CeramicRegrowCamo",
    "fortified": "LeadFortified LeadFortifiedCamo LeadRegrowFortified LeadRegrowFortifiedCamo CeramicFortified CeramicFortifiedCamo "
                 "CeramicRegrowFortified CeramicRegrowFortifiedCamo MoabFortified BfbFortified ZomgFortified DdtFortified DdtFortifiedCamo BadFortified",
}
SHOTS = [40, 60, 80, 100, 120, 150, 180, 240]


def base(name, map_name="Tutorial", **more):
    s = vb.scene("DartMonkey", name, "DartMonkey")
    for k in ("event_fire", "event_hit"):
        del s[k]
    s.update({"map": map_name, "towers": [], **more})
    return s


def spots(tower, n):
    """A map with n places for it near the track, clear of each other: (map, places)."""
    for name in ("Logs", "SpiceIslands", "OffTheCoast", "LotusIsland", "Peninsula") if tower in vb.WATER else ("Tutorial", "Logs"):
        for gap in (6, 1):
            m, out = placer.Map(name), []
            ok = [(m.dist((x, y)), x, y) for x in range(-140, 141, 4) for y in range(-100, 101, 4) if m.terrain_ok(tower, (x, y))]
            for _, x, y in sorted(ok):
                if all(not placer.overlap(tower, (x, y), tower, p, gap) for p in out):
                    out.append((x, y))
                    if len(out) == n:
                        return name, out
    raise SystemExit(f"{tower}: no map with {n} places")


def scenes(bloons):
    maps = {f[:-4] for f in os.listdir(placer.DUMPS) if f.endswith(".map") and not f.startswith(("CustomMap", "#"))}
    for m in sorted((maps | {"ScrapyardDerby", "xfactor", "#ouch"}) - DONE_MAPS):
        yield base(f"gap_1_map_{m.strip('#')}", m, round=1, frames=440, shots=[60, 120, 240, 420])
    for kind, ids in KINDS.items():
        ids = [i for i in ids.split() if i in bloons]
        at = [60 + 45 * k for k in range(len(ids))]
        yield base(f"gap_1_bloons_{kind}", round=1, lives=1000000000, frames=at[-1] + 320, shots=sorted({f + 100 for f in at[::2]} | {at[-1] + 100, at[-1] + 300}),
                   spawn=[{"frame": f, "id": i, "count": 1} for f, i in zip(at, ids)])
    for t in vb.TOWERS:
        where, places = spots(t, 4)
        for p in range(3):
            yield base(f"gap_2_tier_{t}_{'abc'[p]}", where, frames=260, shots=SHOTS, towers=[
                {"id": f"{t}-{''.join(str(k * (p == q)) for q in range(3))}", "x": x, "y": y} for k, (x, y) in enumerate(places, 1)])
    for h in vb.HEROES:
        for lv in HERO_LEVELS:
            yield vb.scene(h, f"gap_3_hero_{h}_l{lv:02}", h, lv)
    for t in vb.PARAGONS:
        yield dict(vb.paragon(t), name=f"gap_3_paragon_{t}")


def fixes():
    """What the gap hunt fixed without a real picture (2026-12-30). No Powers, Insta Monkeys or anything else that writes to the profile."""
    # The Trance Totem's own range circle and its white outline, as its Mermonkey is selected.
    where, places = spots("Mermonkey", 2)
    for code, (x, y) in zip(("004", "005"), places):
        yield base(f"gap_4_mermonkey_circle_{code}", where, frames=420, shots=[90, 150, 400], towers=[{"id": f"Mermonkey-{code}", "x": x, "y": y}],
                   select=[{"tower": 0, "frame": 100, "close": 200, "shot_after": 20}, {"tower": 0, "frame": 300, "shot_after": 20}])
    # Pat Fusty on water, the same Pat on land beside it (one hero a match: two scenes).
    for name in ("Logs", "SpiceIslands", "OffTheCoast", "LotusIsland", "Peninsula"):
        m = placer.Map(name)
        ok = [p for p in ((x, y) for x in range(-120, 121, 4) for y in range(-90, 91, 4)) if m.terrain_ok("PatFusty", p)]
        got = {k: min((p for p in ok if m.kind(p) == k), key=m.dist, default=None) for k in (1, 2)}
        if all(got.values()):
            break
    else:
        raise SystemExit("PatFusty: no map with water and land for him")
    for k, what in ((1, "water"), (2, "land")):
        for lv in (1, 20):
            yield base(f"gap_4_pat_{what}_l{lv:02}", name, frames=260, shots=SHOTS, towers=[{"id": "PatFusty", "x": got[k][0], "y": got[k][1], "level": lv}])
    # An Alchemist sold: Permanent Brew comes off the towers it was on.
    m = placer.Map("Tutorial")
    land = [p for p in ((x, y) for x in range(-130, 131, 2) for y in range(-100, 101, 2)) if m.terrain_ok("Alchemist", p)]

    def group(used, near, n):
        """An Alchemist's place and n Dart Monkeys' round it, clear of everything in `used`."""
        for a in sorted(land, key=m.dist):
            if any(math.dist(a, u) < 85 for u in used):
                continue
            darts = []
            for p in sorted(land, key=lambda q: math.dist(a, q)):
                if near <= math.dist(a, p) < near + 12 and all(math.dist(p, d) > 15 for d in darts):
                    darts.append(p)
                    if len(darts) == n:
                        return a, darts
        return None

    a, darts = group([], 20, 3)
    yield base("gap_4_alch_sale", frames=2000, shots=[900, 1180, 1190, 1202, 1204, 1208, 1215, 1230, 1260, 1400, 1900],
               towers=[{"id": "Alchemist-500", "x": a[0], "y": a[1], "sell_frame": 1200}] + [{"id": "DartMonkey-000", "x": x, "y": y} for x, y in darts])
    # A potion in the air as its target is sold: pairs far apart, each target sold a little later (the throw comes soon after the placing).
    used, towers = [], []
    for k in range(4):
        g = group(used, 26, 1)
        if g is None:
            break
        used.append(g[0])
        towers += [{"id": "Alchemist-300", "x": g[0][0], "y": g[0][1]}, {"id": "DartMonkey-000", "x": g[1][0][0], "y": g[1][0][1], "sell_frame": 12 + 12 * k}]
    yield base("gap_4_alch_potion_target_sold", frames=200, shots=list(range(8, 100, 4)) + [120, 150], towers=towers)


def main(out, only_fixes=False):
    os.makedirs(out, exist_ok=True)
    n = {}
    for s in fixes() if only_fixes else scenes(set(placer.G["bloons"])):
        json.dump(s, open(os.path.join(out, s["name"] + ".json"), "w", newline="\n"), indent=1)
        g = "_".join(s["name"].split("_")[:3])
        n[g] = n.get(g, 0) + 1
    print(n, sum(n.values()))


if __name__ == "__main__":
    main(sys.argv[1], "--fixes" in sys.argv)
