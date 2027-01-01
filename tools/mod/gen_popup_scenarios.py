"""Picture scenarios of the real game for everything a match sells on its map (popup_*) and every tapped prop (prop_*).

    python tools/mod/gen_popup_scenarios.py <local_extracted/maps> <out folder>

Tap points come from the maps' own areas (map.json, y negated: the clone's frame is the game's mirrored). One game per map, at most six
obstacles in each; the other panel states (too little cash, Cancel, towers standing on it) are games of their own. 25 per batch: the number
after the prefix.
"""
import collections, json, os, sys

GAME = {"-ouch": "#ouch", "scrapyardderby": "ScrapyardDerby"}
# Maps whose props come first (the most props; no taps in the clone until 2026-12-29).
FIRST = ["anotherbrick", "mushroomgrotto", "onetwotree", "encrypted", "thecabin", "ascent", "blons", "carved", "hedge", "logs", "resort",
         "treestump", "underground"]
CLICKS = {"PlayAnimationOnClick", "PlayEffectOnClick", "RotateObjectOnClick", "PlaySoundOnMapInteractableClick", "OnClickHandler"}
RICH = 10_000_000
# Sequences whose completion writes to the player's profile at once (58.2: CandyFallsOompaChecker.CompletedTheLoompas @0x181822470 sets the
# profile's oompaLoompad; GiveBloonchipperPetAction.PerformAction @0x1818268e0 applies the pet's loot): never completed, and Scrapyard's
# dirt piles never tapped at all.
PROFILE_SEQUENCE = {"candyfalls", "scrapyard"}


def inside(p, poly):
    hit = False
    for a, b in zip(poly, poly[1:] + poly[:1]):
        if (a[1] > p[1]) != (b[1] > p[1]) and p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]:
            hit = not hit
    return hit


def edge(p, poly):
    best = 1e9
    for a, b in zip(poly, poly[1:] + poly[:1]):
        dx, dy = b[0] - a[0], b[1] - a[1]
        t = max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / ((dx * dx + dy * dy) or 1)))
        best = min(best, ((a[0] + t * dx - p[0]) ** 2 + (a[1] + t * dy - p[1]) ** 2) ** 0.5)
    return best


def tap(polys, others):
    """The point deepest inside the areas (on screen) and in none of the others', in the game's frame."""
    best = None
    for poly in polys:
        xs, ys = [q[0] for q in poly], [q[1] for q in poly]
        for i in range(25):
            for j in range(25):
                p = [min(xs) + (max(xs) - min(xs)) * (i + 0.5) / 25, min(ys) + (max(ys) - min(ys)) * (j + 0.5) / 25]
                if abs(p[0]) > 140 or abs(p[1]) > 105 or not inside(p, poly) or any(inside(p, o) for o in others):
                    continue
                d = edge(p, poly)
                if best is None or d > best[0]:
                    best = (d, p)
    assert best, polys
    return [round(best[1][0], 1), round(-best[1][1], 1)]


class Game:
    def __init__(self, name, game_map, round=1, cash=RICH, towers=(), difficulty="Easy"):
        self.d = {"name": name, "map": game_map, "difficulty": difficulty, "mode": "Standard", "round": round, "lives": 1000000000,
                  "frames": 0, "seed": 777123, "quit": True, "fast": False, "cash": cash, "towers": list(towers), "map_actions": [], "shots": []}
        self.t = 120

    def act(self, at, kind, **more):
        self.d["map_actions"].append({"frame": at, "kind": kind, **more})

    def shoot(self, *at):
        self.d["shots"] += at

    def panel(self, point, press, listed=False):
        """Tap, the panel open, the press, its closing."""
        t = self.t
        self.act(t, "select", point=point)
        if listed:
            self.act(t + 5, "list_buttons")
        self.shoot(t + 1, t + 19)
        self.act(t + 40, "panel", name=press)
        self.shoot(t + 45, t + 60)
        self.t = t + 90

    def sale(self, point, late=(120, 230)):
        t = self.t
        self.act(t, "select", point=point)
        self.shoot(t + 19)
        self.act(t + 30, "panel", name="confirm")
        self.shoot(t + 50, *(t + 30 + x for x in late))
        self.t = t + 30 + late[-1] + 30

    def done(self, tail=30):
        self.d["shots"] = sorted(set(self.d["shots"]))
        self.d["map_actions"].sort(key=lambda a: a["frame"])
        last = max([a["frame"] for a in self.d["map_actions"]] + self.d["shots"])
        self.d["frames"] = last + tail
        return self.d


def main(maps, out):
    known = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "map_names.json"), encoding="utf8")) if os.path.exists(os.path.join(os.path.dirname(os.path.abspath(__file__)), "map_names.json")) else {}
    name_of = lambda k: GAME.get(k) or known[k]
    data = {}
    for k in sorted(os.listdir(maps)):
        p = os.path.join(maps, k, "map.json")
        if os.path.exists(p):
            data[k] = json.load(open(p, encoding="utf8"))
    sales, states, props = [], [], []

    def polys(m, ids):
        return [a["points"] for a in m["areas"] if a["id"] in ids]

    def points(k):
        """[(removeable, its tap point)], those that can never be bought left out."""
        m, r = data[k], []
        L = m["logic"]
        opened = {a["id"] for e in L.get("events", []) for a in e["actions"] if a["kind"] == "Removeable" and a.get("active")}
        for x in L["removeables"]:
            if not x["active"] and x["id"] not in opened:
                print("never for sale:", k, x["name"])
                continue
            # (Those only opened later aren't in the way of an earlier one's.)
            others = [q for y in L["removeables"] if y is not x and y["active"] and x["active"] for q in polys(m, y["areas"])]
            r.append((x, tap(polys(m, x["areas"]), others)))
        return r

    def regen(k, i):
        m = data[k]
        return tap(polys(m, [m["logic"]["regens"][i]["area"]]), [])

    def gizmo(k, name):
        m = data[k]
        return tap(polys(m, [next(g["area"] for g in m["logic"]["gizmos"] if g["name"] == name)]), [])

    special = {"cracked", "bloodypuddles", "cargo", "darkpath", "floodedvalley", "skulltweak", "spapits", "threeminesaround"}
    for k, m in data.items():
        if k in special or not (m.get("logic") or {}).get("removeables"):
            continue
        ps = sorted(points(k), key=lambda q: bool(q[0].get("after_others")) or q[0]["name"].endswith("Mushroom_Main"))
        for n, at in enumerate(range(0, len(ps), 6)):
            g = Game(f"sale_{k.strip('-')}" + (f"_{n + 1}" if len(ps) > 6 else ""), name_of(k))
            for _, p in ps[at:at + 6]:
                g.sale(p)
            sales.append(g.done())
    P = {k: {x["id"]: p for x, p in points(k)} for k in special | {"highfinance", "-ouch", "shipcapture", "sunkencolumns", "mushroomgrotto"}}
    # Bloody Puddles: the first sale opens the helicopter and the jeep, of which either sells both.
    for name, second in (("helicopter", 3301), ("jeep", 3303)):
        g = Game(f"sale_bloodypuddles_{name}", name_of("bloodypuddles"))
        g.sale(P["bloodypuddles"][3278], (120, 300, 420))
        g.sale(P["bloodypuddles"][second], (120, 300, 420))
        sales.append(g.done())
    # Cargo: its two open as the first MOAB comes (round 40).
    g = Game("sale_cargo", name_of("cargo"), round=40)
    g.t = 600
    for p in P["cargo"].values():
        g.sale(p)
    sales.append(g.done())
    for side, ids in (("a", (2582, 2567, 2470, 2447)), ("b", (2456, 2588, 2468, 2443))):
        g = Game(f"sale_darkpath_{side}", name_of("darkpath"))
        for i in ids:
            g.sale(P["darkpath"][i])
        sales.append(g.done())
    secret = {"floodedvalley": "ButtonSequence1 (1)", "skulltweak": "RadInteractableClickSequence", "spapits": "UnityActions"}

    def revealed(name, k, **more):
        g = Game(name, name_of(k), **more)
        g.act(120, "click", name=secret[k])
        g.t = 420
        return g
    for k in secret:
        g = revealed(f"sale_{k}", k)
        for p in P[k].values():
            g.sale(p, (120, 230, 400))
        sales.append(g.done())
    # Three Mines Around: bought, then the panel again while it is being removed.
    g = Game("sale_threeminesaround", name_of("threeminesaround"))
    for p in P["threeminesaround"].values():
        g.sale(p, (60,))
        g.panel(p, "cancel")
    sales.append(g.done())

    # Portals, valve, eye.
    g = Game("sale_ancientportal", name_of("ancientportal"))
    for i in (0, 1):
        g.sale(regen("ancientportal", i), (60, 120, 230))
        g.t += 120
    sales.append(g.done())
    # (The valve opens after 75 s of round time.)
    g = Game("sale_castlerevenge", name_of("castlerevenge"), round=40)
    g.t = 4700
    g.sale(regen("castlerevenge", 0), (90, 200, 400))
    sales.append(g.done())

    def eye(name, round, press, cash=RICH):
        # The eye opens as a round ends, whenever that is: tapped every 300 frames, a tap on nothing does nothing.
        g = Game(name, name_of("polyphemus"), round=round, cash=cash)
        p = regen("polyphemus", 0)
        for t in range(900, 5701, 300):
            g.act(t, "select", point=p)
            g.shoot(t + 19)
            g.act(t + 40, "panel", name=press)
            g.shoot(t + 60, t + 130, t + 240)
        return g.done()
    sales.append(eye("sale_polyphemus_eye", 7, "confirm"))

    # Machines.
    def statue(name, press, fires=True, cash=RICH):
        g = Game(name, name_of("darkdungeons"), cash=cash)
        if fires:
            g.act(120, "click", name="FireLeftClickActions")
            g.act(121, "click", name="FireRightClickActions")
        g.t = 200
        p = gizmo("darkdungeons", "StatueGizmo")
        if press == "confirm" and fires and cash == RICH:
            g.sale(p, (90, 200, 400))
        else:
            g.panel(p, press, True)
        return g.done()
    sales.append(statue("sale_darkdungeons", "confirm"))
    g = Game("sale_trickytracks", name_of("trickytracks"))
    for name in ("TrainSender1", "TrainSender2", "TrainSender3", "TrainController"):
        g.act(g.t + 5, "list_buttons")
        g.sale(gizmo("trickytracks", name), (90, 200, 400))
    sales.append(g.done())
    for name, wait in (("PowerCore", 1500), ("ReverseMotor", 2100)):
        p = gizmo("workshop", name)
        g = Game(f"sale_workshop_{name.lower()}", name_of("workshop"))
        g.act(g.t + 5, "list_buttons")
        g.sale(p, (60, 230, 600))
        g.t = 120 + wait
        g.sale(p, (60,))
        sales.append(g.done())
        for state, cash, press in (("poor", 10, "confirm"), ("cancel", RICH, "cancel")):
            # (The first use is free.)
            g = Game(f"state_workshop_{name.lower()}_{state}", name_of("workshop"), cash=cash)
            if state == "poor":
                g.sale(p, (60,))
                g.t = 120 + wait
            g.panel(p, press, True)
            states.append(g.done())

    # The other states of each kind of panel.
    def both(k, label, p, cash, start=120, rnd=1):
        for state, c, press in (("poor", cash, "confirm"), ("cancel", RICH, "cancel")):
            g = Game(f"state_{label}_{state}", name_of(k), cash=c, round=rnd)
            g.t = start
            g.panel(p, press, True)
            states.append(g.done())
    both("highfinance", "build", next(iter(P["highfinance"].values())), 100)
    both("threeminesaround", "mine", P["threeminesaround"][3655], 100)
    both("castlerevenge", "valve", regen("castlerevenge", 0), 100, 4700, 40)
    both("trickytracks", "train", gizmo("trickytracks", "TrainController"), 100)
    states.append(eye("state_eye_poor", 17, "confirm", 100))
    states.append(eye("state_eye_cancel", 17, "cancel"))
    states.append(statue("state_statue_poor", "confirm", cash=5000))
    states.append(statue("state_statue_cancel", "cancel"))
    states.append(statue("state_statue_unlit", "confirm", fires=False))
    g = Game("state_portal_cancel", name_of("ancientportal"))
    g.panel(regen("ancientportal", 0), "cancel", True)
    states.append(g.done())
    for k in ("skulltweak", "spapits"):
        g = revealed(f"state_{k}_cancel", k)
        g.panel(next(iter(P[k].values())), "cancel", True)
        states.append(g.done())
    # Mushroom Grotto's middle one: for sale once the four others are gone ($250 each, then $400).
    small = [x for x in data["mushroomgrotto"]["logic"]["removeables"] if not x["name"].endswith("_Main")]
    middle = next(x for x in data["mushroomgrotto"]["logic"]["removeables"] if x["name"].endswith("_Main"))
    for state, cash, press in (("poor", 1100, "confirm"), ("cancel", RICH, "cancel")):
        g = Game(f"state_mushroom_{state}", name_of("mushroomgrotto"), cash=cash)
        for x in small:
            g.sale(P["mushroomgrotto"][x["id"]], (30,))
        g.panel(P["mushroomgrotto"][middle["id"]], press, True)
        states.append(g.done())

    def standing(name, k, i, tower, reveal=False):
        p = P[k][i]
        towers = [{"id": tower, "x": p[0], "y": p[1]}]
        g = revealed(name, k, towers=towers) if reveal else Game(name, name_of(k), towers=towers)
        # (keep_popups: the refusal may be a pop-up, which the recorder closes before a picture.)
        g.d["keep_popups"] = True
        g.panel(p, "confirm", True)
        g.act(g.t, "list_buttons")
        g.shoot(g.t, g.t + 60)
        states.append(g.done())
    standing("state_ouch_towers", "-ouch", 1258, "MonkeySub")
    standing("state_sunkencolumns_towers", "sunkencolumns", 1843, "MonkeySub")
    standing("state_shipcapture_towers", "shipcapture", 2120, "DartMonkey")
    standing("state_skulltweak_towers", "skulltweak", 6461, "DartMonkey", True)
    standing("state_cracked_towers", "cracked", 2842, "DartMonkey")

    # Props: every handler of one object (animation, effect, sound) at once, since each is its own component; the objects one after another.
    for k in FIRST + sorted(set(data) - set(FIRST)):
        mech = json.load(open(os.path.join(maps, k, "mechanics.json"), encoding="utf8"))
        at = collections.OrderedDict()
        for c in mech["components"]:
            if c["type"].split(".")[-1] in CLICKS:
                n = mech["nodes"].get(str(c["go"]))
                at.setdefault((n or {}).get("name") or "?", []).append(c)
        if not at or k == "ancientportal":
            continue
        g = Game(k, name_of(k))
        for name, cs in at.items():
            # Another name's tap on a locked one does nothing, so a wait never matters: one tap each.
            if name.startswith("DirtPile"):
                continue
            if name == "CarCrusherClickActions":
                # (Ready after 60 s of a round's time, as in map_scrapyard_crusher_tw: round 40 lasts long enough.)
                g.t, g.d["round"] = 4400, 40
            for i in range(len(cs)):
                g.act(g.t, "click", name=name, index=i)
            g.shoot(g.t - 1, g.t + 12, g.t + 60)
            g.t += 90
        # Then the sequences, each in its own order.
        for c in mech["components"]:
            if c["type"].endswith(".InteractableClickSequence") and k not in PROFILE_SEQUENCE:
                g.act(g.t + 900, "click", name=mech["nodes"][str(c["go"])]["name"])
                g.shoot(g.t + 899, g.t + 912, g.t + 960, g.t + 1080)
                g.t += 1100
        props.append(g.done())

    os.makedirs(out, exist_ok=True)
    for kind, games in (("popup", sales + states), ("prop", props)):
        for i, d in enumerate(games):
            d["name"] = f"{kind}_{i // 25 + 1}_{d['name']}"
            with open(os.path.join(out, d["name"] + ".json"), "w", encoding="utf8", newline="\n") as f:
                json.dump(d, f)
        print(kind, len(games), "frames", sum(d["frames"] for d in games), "longest", max((d["frames"], d["name"]) for d in games),
              "shots", sum(len(d["shots"]) for d in games))
    print("sales", len(sales), "states", len(states))


if __name__ == "__main__":
    main(*sys.argv[1:3])
