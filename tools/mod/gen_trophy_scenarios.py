"""Picture scenarios of the real game for the Trophy Store items a match shows (trophy_*) and the heroes' skins.

    python tools/mod/gen_trophy_scenarios.py <out folder>
    python tools/mod/gen_trophy_scenarios.py <out folder> heroes     the heroes' skins, pets and effects alone (trophy_3_*), placed as the match starts

Items and what each is for: docs/dev/research/trophy-items.md. SimRecorder's `trophy` and `skins` show them in memory only: nothing is bought,
claimed or equipped. One decal, one pop effect and one look per blimp, tower and Power in a game. The Power skins have games of their own
(trophy_*_powers_*), so they can be left out. 25 games a batch, the number after the prefix.
During a match BTD6 places no hero but the profile's own (2026-12-30: 32 of the 34 skins of trophy_2_skins_* never stood there), at its start any:
hence "heroes".
"""
import collections, json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
LIST = os.path.join(HERE, "..", "..", "docs", "dev", "research", "trophy-items.md")
SKIN_OF = {"HeroesChurchillSentaiSkinPetDrone": ("CaptainChurchill", "Sentai Captain Churchill"), "HeroesJoanOfArcAdoraPetDragon": ("Adora", "JoanOfArcAdora"),
           "HeroesQuincyCyberQuincyPlacementFireworks": ("Quincy", "Cyber Quincy"), "HeroesBenjamminDJSkinPlacementPartyLights": ("Benjamin", "BenJammin"),
           "HeroesStrikerJonesBikerBonesPlacementHellrift": ("StrikerJones", "Biker Bones"), "H-JiangshiPlacementSpooky": ("Sauda", "JiangshiSauda")}
HEROES = {"AdmiralBrickell", "Adora", "Benjamin", "CaptainChurchill", "Corvus", "DanDMonke", "Etienne", "Ezili", "Geraldo", "Gwendolin", "ObynGreenfoot",
          "PatFusty", "Psi", "Quincy", "Rosalia", "Sauda", "Silas", "StrikerJones"}
# Monkey Meadow, clear of each other (placed without the placement check, as the visual scenes: water towers too).
SPOTS = [(-112.8, -30.9), (-80.8, -30.9), (-26.5, -39.8), (18.0, 12.2), (61.4, 2.5), (-2.0, -10.0), (-112.0, 34.0), (-76.0, 34.7), (26.2, 40.0), (-26.5, 14.0),
         (-112.8, -72.0), (-80.8, -72.0), (23.6, -41.5), (61.4, -41.5), (-140.0, 10.0), (100.0, 20.0)]
KINDS = "Red Blue Green Yellow Pink Black White Purple Lead Zebra Rainbow Ceramic".split()
BLIMPS = ("Moab", "Bfb", "Zomg", "Ddt", "Bad")
PLACED, UPGRADED, POWER_AT = 90, 200, {"Pontoon": (-2.09, -58.7), "BananaFarmer": (-96.8, -46.9), "EnergisingTotem": (-34.0, 4.2), "PortableLake": (26.0, 45.0),
                                       "TechBot": (-76.0, 34.7), "DartTime": (-34.0, 4.2), "MonkeyBoost": (-34.0, 4.2), "Thrive": (-34.0, 4.2)}


def items():
    out, sec = collections.OrderedDict(), None
    for l in open(LIST, encoding="utf8"):
        if l.startswith("## "):
            sec = re.sub(r" \(?\d+.*", "", l[3:]).split(",")[0].strip()
        m = re.match(r"\| (.*?) \| `(.*?)` \| (.*?) \|", l)
        if m:
            out.setdefault(sec, []).append((m.group(2), m.group(3)))
        m = re.match(r"\| (\w+) \| ([^|`]+) \|$", l.strip())
        if m and sec == "Hero skins" and m.group(1) != "Hero":
            out.setdefault(sec, []).extend((s.strip(), m.group(1)) for s in m.group(2).split(","))
    return out


class Game:
    def __init__(self, name, game_map="Tutorial"):
        self.name, self.map, self.ids, self.skins, self.towers, self.powers, self.spawn, self.used, self.shots = name, game_map, [], {}, collections.OrderedDict(), [], [], set(), set()

    def add(self, item, keys, tower=None):
        self.ids.append(item)
        self.used |= set(keys)
        if item in SKIN_OF:
            self.skins[SKIN_OF[item][0]] = SKIN_OF[item][1]
        if tower:
            self.towers.setdefault(tower, None)

    def fits(self, item, keys, tower):
        skin = SKIN_OF.get(item)
        same_skin = tower not in HEROES or tower not in self.towers or self.skins.get(tower) == (skin[1] if skin else None)
        return not self.used & set(keys) and same_skin and (tower in self.towers or len(self.towers) < 10)

    def json(self):
        towers = []
        for i, t in enumerate(self.towers):
            up = [] if t in HEROES else [{"frame": UPGRADED + 40 * k, "path": k % 2} for k in range(2)]
            towers.append({"id": t if t in HEROES else t + "-000", "x": SPOTS[i][0], "y": SPOTS[i][1], "place_frame": PLACED, "upgrades": up})
        self.shots |= {PLACED + 3, PLACED + 12, PLACED + 30, PLACED + 60, UPGRADED + 6, UPGRADED + 20, 330, 360, 400, 460} if towers else set()
        shots = sorted(self.shots)
        return {"name": self.name, "map": self.map, "difficulty": "Easy", "mode": "Standard", "round": 10, "lives": 1000000000, "frames": shots[-1] + 30, "seed": 777123,
                "quit": True, "fast": False, "cash": 10000000, "trophy": self.ids, "skins": self.skins, "towers": towers, "powers": self.powers, "spawn": self.spawn,
                "shots": shots}


def heroes(out):
    """Every hero's skins, pets and effects with the heroes on the map from the start: nothing about the profile's hero is asked or changed."""
    it, games = items(), [Game(f"heroes_{i + 1:02}") for i in range(12)]
    for s, hero in it["Hero skins"]:
        g = min((g for g in games[:5] if hero not in g.skins), key=lambda g: len(g.skins))
        g.skins[hero] = s
        g.towers[hero] = None
    own = [(d, t, "pet") for d, t in it["Pets"] if t in HEROES] + [(d, t, "effect") for d, t in it["Tower and hero effects"] if t in HEROES]
    for d, t, kind in own:
        # (An item of a skin goes with it, the others on the hero as it is.)
        g = next(g for g in games if f"{kind}:{t}" not in g.used and "wide" not in g.used and g.skins.get(t) == SKIN_OF.get(d, (0, None))[1] and (t in g.towers or g in games[5:] and len(g.towers) < 10))
        g.add(d, [f"{kind}:{t}"], t)
    g = next(g for g in games if not g.towers)
    for d, who in it["Tower and hero effects"]:
        if who == "Hero":
            g.add(d, ["wide"], "Quincy")
            g.towers.update({"Gwendolin": None, "PatFusty": None})
    games = [g for g in games if g.towers]
    os.makedirs(out, exist_ok=True)
    for g in games:
        g.name = f"trophy_3_{g.name}"
        j = g.json()
        for t in j["towers"]:
            del t["place_frame"]
        j["shots"] = [1, 3, 6, 12, 20, 30, 45, 60, 90, 150, 240, 330]
        j["frames"] = 360
        with open(os.path.join(out, g.name + ".json"), "w", encoding="utf8", newline="\n") as f:
            json.dump(j, f)
    print(len(games), "games", sum(len(g.ids) for g in games), "items", sum(len(g.skins) for g in games), "skins")


def main(out):
    it = items()
    games = [Game(f"looks_{i + 1:02}") for i in range(23)]
    for i, (d, _) in enumerate(it["Bloon decals"]):
        games[i].add(d, ["decal"])
        games[i].spawn += [{"frame": 100 + 6 * k, "id": b, "count": 1} for k, b in enumerate(KINDS)] + [{"frame": 180, "id": b, "count": 1} for b in ("RedRegrow", "BlueCamo", "LeadFortified", "CeramicFortified", "Moab")]
        games[i].shots |= {260, 330, 460}
    for i, (d, _) in enumerate(it["Pop effects"]):
        games[i].add(d, ["pop"], "TackShooter")
        games[i].shots |= {300, 303, 306, 312, 340, 343}
    # What every tower shows (the upgrade effects), away from the towers' own.
    wide = [x for x in it["Tower and hero effects"] if "," in x[1] or x[1] == "Hero"]
    for (d, who), g in zip(wide, games[12:]):
        g.add(d, ["wide"] + (["effect:" + h for h in HEROES] if who == "Hero" else ["effects"]), "Quincy" if who == "Hero" else "DartMonkey")
        for t in (("Gwendolin", "PatFusty") if who == "Hero" else ("SniperMonkey", "WizardMonkey", "EngineerMonkey")):
            g.towers.setdefault(t, None)
    own = [(d, t, "prop") for d, t in it["Tower props"]] + [(d, t, "pet") for d, t in it["Pets"]] + \
          [(d, t, "effect") for d, t in it["Tower and hero effects"] if (d, t) not in wide]
    for d, t, kind in own:
        keys = [f"{kind}:{t}"]
        fits = [g for g in games if g.fits(d, keys, t) and not (kind == "effect" and "effects" in g.used)]
        assert fits, d
        g = min(fits, key=lambda g: (len(g.towers) + (t not in g.towers), g.name))
        g.add(d, keys, t)
    blimps = [Game(f"blimps_{i + 1:02}") for i in range(10)]
    for d, who in it["Blimp looks"]:
        kinds = {b for b in BLIMPS if re.search(rf"\b{b}(Fortified|Camo|\b)", who)}
        assert kinds, (d, who)
        g = next(g for g in blimps if not g.used & kinds)
        g.add(d, kinds)
    for g in blimps:
        g.spawn = [{"frame": 60 + 50 * k, "id": b + f, "count": 1} for k, (b, f) in enumerate((b, f) for f in ("", "Fortified") for b in BLIMPS if b in g.used)]
        g.shots |= {200, 320, 440, 560, 680, 800}
    # The Powers' skins, in games of their own.
    powers = [Game(f"powers_{i + 1}", "Logs" if i > 1 else "Tutorial") for i in range(4)]
    for d, p in it["Power skins"]:
        g = next(g for g in (powers[2:] if p == "Pontoon" else powers[:2]) if p not in g.used)
        at = 90 + 60 * len(g.powers)
        x, y = POWER_AT.get(p, (-130.0, -22.9))
        g.powers.append({"id": p, "frame": at, "x": x, "y": y})
        g.towers.setdefault("DartMonkey", None)
        g.add(d, [p])
        g.shots |= {at + 4, at + 15, at + 40}
    skins = [Game(f"skins_{i + 1}") for i in range(5)]
    for s, hero in it["Hero skins"]:
        g = min((g for g in skins if hero not in g.skins), key=lambda g: len(g.skins))
        g.skins[hero] = s
        g.towers[hero] = None
    all_games = games + blimps + powers + skins
    seen = [i for g in all_games for i in g.ids]
    want = [d for k in ("Blimp looks", "Bloon decals", "Pop effects", "Tower props", "Pets", "Tower and hero effects", "Power skins") for d, _ in it[k]]
    assert sorted(seen) == sorted(want) and len(set(seen)) == len(seen), (len(seen), len(want))
    os.makedirs(out, exist_ok=True)
    for i, g in enumerate(all_games):
        g.name = f"trophy_{i // 25 + 1}_{g.name}"
        with open(os.path.join(out, g.name + ".json"), "w", encoding="utf8", newline="\n") as f:
            json.dump(g.json(), f)
    n = [g.json() for g in all_games]
    print(len(n), "games", len(seen), "items", sum(len(g.skins) for g in skins), "skins", sum(len(g["shots"]) for g in n), "pictures", sum(g["frames"] for g in n), "frames; most towers",
          max(len(g["towers"]) for g in n))


if __name__ == "__main__":
    (heroes if sys.argv[2:] == ["heroes"] else main)(sys.argv[1])
