"""Coverage scenarios: the targeted set (A) and the blind exam (B). See docs/dev/research/coverage.md.

    python tools/rec/gen_coverage.py targeted            # tools/mod/scenarios/coverage/<family>/*.json
    python tools/rec/gen_coverage.py exam <folder> <seed> <games>
                                                         # tools/mod/scenarios/<folder>/*.json
    python tools/rec/gen_coverage.py check <folder> ...  # validates written files again

Nothing is recorded or run. Every scenario is validated as it is made (`validate`): recorder fields read
from SimRecorder.cs, towers / tiers / knowledge / powers / items from the game data, placements by
tools/rec/placer.py, upgrade order, mode rules, and for real-cash games the running budget.
Needs local data: RRBTD6_GAME_JSON, RRBTD6_MAPDUMPS (see placer.py).
"""
import collections
import glob
import itertools
import json
import math
import os
import random
import re
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import placer  # noqa: E402
from placer import DEF, G, Map, overlap  # noqa: E402

ROOT = os.path.dirname(os.path.dirname(HERE))
SCEN = os.path.join(ROOT, "tools", "mod", "scenarios")
DATA = os.path.dirname(os.path.dirname(placer.GAME))
TT = G["tower_tiers"]
HEROES = [h["id"] for h in G["heroes"]]
TOWERS = [k for k, v in TT.items() if not v.get("hero")]
STATES = [k for k in TT["DartMonkey"]["tiers"]]
SETS = {s["id"]: s["set"] for s in G["shop"]}
WATER_ONLY = {k for k, v in DEF.items() if v[2] == [1]}
NODES = json.load(open(os.path.join(DATA, "game", "mk_items.json"), encoding="utf-8"))
MAPS = [m["id"] for m in json.load(open(os.path.join(DATA, "data", "mapset.json"), encoding="utf-8"))
        if os.path.exists(os.path.join(placer.DUMPS, m["id"] + ".map"))]
SEP = 2.0  # clearance used when choosing spots (the validator asks for placer.MARGIN)
POWERS = {"RoadSpikes": "track", "MoabMine": "track", "GlueTrap": "track", "CamoTrap": "track", "CashDrop": "land",
          "MonkeyBoost": "land", "Thrive": "land", "DartTime": "land", "SuperMonkeyStorm": "land"}
# Cumulative cash from pops at the start of round r and the slowest run's frame then, measured in
# the recordings full140/full_cubism (CHIMPS: no round bonus) up to round 100.
POP = {1: 0, 2: 137, 3: 275, 4: 450, 5: 614, 6: 777, 10: 1300, 11: 1672, 21: 4097, 31: 7512, 41: 16735, 51: 37539, 61: 54363, 71: 70487, 81: 96600, 91: 118000, 101: 130000}
SLOW = {1: 1, 2: 1218, 3: 2546, 4: 3711, 5: 4969, 6: 6118, 7: 7399, 11: 15292, 21: 27784, 31: 37575, 41: 55078, 51: 75379, 61: 94034, 71: 120642, 81: 160919, 91: 225016, 101: 315319}


def interp(tab, r):
    ks = sorted(tab)
    if r >= ks[-1]:
        return tab[ks[-1]]
    for a, b in zip(ks, ks[1:]):
        if a <= r < b:
            return tab[a] + (tab[b] - tab[a]) * (r - a) / (b - a)
    return tab[ks[0]]


def mode_info(diff, mode):
    for v in G["modes"].values():
        if v["sub"] == (mode if mode != "Standard" else None) and (v["difficulty"] == diff):
            return v
    raise KeyError((diff, mode))


def cost_of(info, base, path=None, tier=None):
    c = G["towers"][base]["cost"] if path is None else next(u["cost"] for u in TT[base]["upgrades"] if u["path"] == path and u["tier"] == tier)
    return 5 * round(c * info["cost_mult"] / 5)


def income(info, diff, mode, r):
    """Cash earned by the start of round r (pops + round bonuses), before the caution factor."""
    s = info["start_round"]
    if mode == "Deflation":
        return 0
    pops = interp(POP, r) - interp(POP, s)
    bonus = 0 if mode == "Clicks" else sum(100 + k for k in range(s, r))
    return max(0, pops + bonus) * info["cash_mult"]


# The scripted pointer: a list of [frame, x, y, active], the last entry holding. The recorder on `pubsync` does not
# have the field yet (it blocks the real mouse, so without it the pointer is off the board for the whole
# run): rename it here if it lands under another name, and don't record scenarios that use it before then
# (the game would run them without a pointer).
POINTER = "pointer"
CAUTION = 0.85  # leaks, ABR's other rounds


# ---- maps
class Ground:
    """Placement rasters (2-unit grid) of a map, land the same in every one of `rounds`."""
    cache = {}
    XS, YS = np.arange(-148, 149, 2.0), np.arange(-114, 115, 2.0)

    def __new__(cls, name, rounds):
        key = (name, tuple(rounds))
        if key not in cls.cache:
            self = super().__new__(cls)
            self.name = name
            X, Y = np.meshgrid(cls.XS, cls.YS, indexing="ij")
            self.maps = [Map(name, r) for r in rounds]
            m0 = self.maps[0]
            masks = [cls.mask(a, X, Y) for a in m0.areas]
            kinds = []
            for m in self.maps:
                k = np.full(X.shape, -1)
                for a, mk in zip(reversed(m.areas), reversed(masks)):
                    if a["active"]:
                        k[mk] = a["type"]
                kinds.append(k)
            same = np.all([k == kinds[0] for k in kinds], axis=0)
            self.kind = np.where(same, kinds[0], -1)
            pts = np.array([(p[0], p[1]) for p in m0.pts if abs(p[0]) < 160 and abs(p[1]) < 126])[::2]
            self.track = pts
            d = np.full(X.shape, 1e9)
            for i in range(0, len(pts), 200):
                q = pts[i:i + 200]
                d = np.minimum(d, np.sqrt((X[..., None] - q[:, 0]) ** 2 + (Y[..., None] - q[:, 1]) ** 2).min(-1))
            self.dist = d
            self.ok = {}
            cls.cache[key] = self
        return cls.cache[key]

    @staticmethod
    def mask(a, X, Y):
        def poly(p):
            c = np.zeros(X.shape, bool)
            n = len(p)
            for i in range(n):
                (ax, ay), (bx, by) = p[i], p[(i + 1) % n]
                if ay == by:
                    continue
                t = (ay > Y) != (by > Y)
                c ^= t & (X < (bx - ax) * (Y - ay) / (by - ay) + ax)
            return c
        out = np.zeros(X.shape, bool)
        for p in a["polys"]:
            out |= poly(p)
        for h in a["holes"]:
            out &= ~poly(h)
        return out

    @property
    def sep(self):
        """SEP, or the validator's bare margin on maps with hardly any room."""
        if not hasattr(self, "_sep"):
            self._sep = SEP
            if len(self.spots("DartMonkey")) < 150:
                self._sep, self.ok = placer.MARGIN, {}
        return self._sep

    def spots(self, base):
        SEP = self.sep
        r, rect, areas = DEF[base]
        key = (r, tuple(rect or ()), tuple(areas))
        if key not in self.ok:
            w, h = (max(rect[0] / 2, r), max(rect[1] / 2, r)) if rect else (r, r)
            good = np.zeros(self.kind.shape, bool)
            for t in areas:
                k = self.kind == t
                g = k.copy()
                n = int(math.ceil((max(w, h) + SEP) / 2))
                for i in range(-n, n + 1):
                    for j in range(-n, n + 1):
                        inside = (abs(2 * i) <= w + SEP and abs(2 * j) <= h + SEP) if rect else math.hypot(2 * i, 2 * j) <= r + SEP + (0.5 if SEP > 1 else 0)
                        if inside:
                            s = np.zeros_like(k)
                            a, b = k.shape
                            s[max(0, -i):a - max(0, i), max(0, -j):b - max(0, j)] = k[max(0, i):a - max(0, -i), max(0, j):b - max(0, -j)]
                            g &= s
                good |= g
            self.ok[key] = [(float(self.XS[i]), float(self.YS[j]), float(self.dist[i, j])) for i, j in zip(*np.nonzero(good))]
        return self.ok[key]


def pointer(rng, ground, frames, dwell=(200, 1200), homes=()):
    """A player's cursor: rests over the track or a tower, moves on in a few steps, leaves the board at times."""
    tr = [p for p in ground.track if abs(p[0]) < 130 and abs(p[1]) < 95]
    out, f, at = [], rng.randint(0, 90), None
    while f < frames:
        if at is not None and rng.random() < 0.08:
            out.append([f, *at, 0])
            f += rng.randint(100, 500)
            continue
        q = rng.choice(homes) if homes and rng.random() < 0.35 else tr[rng.randrange(len(tr))]
        to = (round(float(q[0]) + rng.uniform(-8, 8), 1), round(float(q[1]) + rng.uniform(-8, 8), 1))
        for k in ((1, 2, 3) if at else (3,)):
            a = at or to
            out.append([f, round(a[0] + (to[0] - a[0]) * k / 3, 1), round(a[1] + (to[1] - a[1]) * k / 3, 1), 1])
            f += rng.randint(3, 8)
        at = to
        f += rng.randint(*dwell)
    return out


class Team:
    """Places towers around one stretch of track."""

    def __init__(self, rng, ground, reach=48.0):
        self.rng, self.g, self.reach, self.placed = rng, ground, reach, []
        land = [s for s in ground.spots("DartMonkey") if s[2] <= 60]
        on = [p for p in ground.track if abs(p[0]) < 120 and abs(p[1]) < 90]
        best = None
        for _ in range(8):
            a = on[rng.randrange(len(on))]
            n = sum(1 for s in land if math.hypot(s[0] - a[0], s[1] - a[1]) < reach)
            if best is None or n > best[0]:
                best = (n, a)
        self.anchor = best[1]

    def water_near(self):
        w = [s for s in self.g.spots("MonkeySub") if s[2] <= 60]
        return len(w) >= 6

    def place(self, base, far=False):
        c = []
        for x, y, d in self.g.spots(base):
            a = math.hypot(x - self.anchor[0], y - self.anchor[1])
            if far and d < 25:
                continue
            c.append((a + (0 if far else max(0, d - 25)) + self.rng.random() * 14, x, y))
        c.sort()
        for _, x, y in c:
            if any(overlap(base, (x, y), b, q, self.g.sep) for b, q in self.placed):
                continue
            if all(m.terrain_ok(base, (x, y)) for m in self.g.maps):
                self.placed.append((base, (x, y)))
                return x, y
        return None


# ---- validation
FIELDS = None


def recorder_fields():
    global FIELDS
    if FIELDS is None:
        src = open(os.path.join(ROOT, "tools", "mod", "SimRecorder", "SimRecorder.cs"), encoding="utf-8").read()
        FIELDS = {}
        for c in ("TowerSpec", "UpgradeSpec", "AbilitySpec", "MapActionSpec", "PowerSpec", "GeraldoSpec", "Scenario"):
            body = re.search(r"public class %s\b.*?\n}" % c, src, re.S).group(0)
            FIELDS[c] = set(re.findall(r"public [\w<>\[\]?]+ @?(\w+) \{ get; set; \}", body))
    return FIELDS


def legal(s):
    return sum(x > 0 for x in s) <= 2 and sum(x > 2 for x in s) <= 1 and max(s) <= 5


def validate(s, plan_rounds=None):
    """Problems of a scenario (empty: valid)."""
    F, bad = recorder_fields(), []
    bad += [f"field {k}" for k in s if k not in F["Scenario"] and k != POINTER]
    pt = s.get(POINTER, [])
    if any(len(p) != 4 or abs(p[1]) > 150 or abs(p[2]) > 116 or not isinstance(p[3], bool) for p in pt) or [p[0] for p in pt] != sorted({p[0] for p in pt}):
        bad.append("pointer")
    try:
        info = mode_info(s["difficulty"], s["mode"])
    except KeyError:
        return bad + [f"mode {s['difficulty']} {s['mode']}"]
    if s["map"] not in MAPS:
        return bad + ["map " + s["map"]]
    chimps, real = s["mode"] == "Clicks", s.get("cash", -1) < 0
    knows = s.get("mk") or s.get("mk_nodes")
    if knows and chimps:
        bad.append("knowledge in CHIMPS")
    bad += [f"node {n}" for n in s.get("mk_nodes", []) if n not in NODES]
    if chimps and s.get("powers"):
        bad.append("powers in CHIMPS")
    bad += [f"power {p['id']}" for p in s.get("powers", []) if p["id"] not in POWERS or set(p) - F["PowerSpec"]]
    items = {i["name"] for i in G["geraldo"]}
    bad += [f"item {p['item']}" for p in s.get("geraldo", []) if p["item"] not in items or set(p) - F["GeraldoSpec"]]
    if s.get("boss") and s["boss"] not in ("Bloonarius", "Lych", "Vortex", "Dreadbloon", "Phayze", "Blastapopoulos"):
        bad.append("boss")
    placed, heroes, spend = [], 0, []
    for k, t in enumerate(s["towers"]):
        bad += [f"tower field {x}" for x in t if x not in F["TowerSpec"]]
        base, _, st = t["id"].partition("-")
        if base not in TT or (st and st not in TT[base]["tiers"] and st != "000"):
            bad.append("tower " + t["id"])
            continue
        hero = base in HEROES
        heroes += hero
        if hero and (st or s.get("hero") != base):
            bad.append("hero field")
        if not hero and SETS.get(base) in (info.get("locked_sets") or []):
            bad.append(f"{base} locked in {s['mode']}")
        if chimps and (base == "BananaFarm" or t.get("sell_round") or t.get("sell_frame", -1) >= 0):
            bad.append("farm / sale in CHIMPS")
        late = t.get("place_round", 0) or (1 if t.get("place_frame", -1) >= 0 else 0)
        if late and (t.get("target") or t.get("camo") or t.get("flip") or t.get("level")):
            bad.append("target / camo / hand / level on a late tower (the recorder sets them at the start only)")
        rnd = max(s["round"], t.get("place_round", 0))
        p = (t["x"], t["y"])
        if not Map(s["map"], rnd).terrain_ok(base, p):
            bad.append(f"terrain {k} {base} {p}")
        for b, q in placed:
            if overlap(base, p, b, q):
                bad.append(f"overlap {k} {base} {b}")
        placed.append((base, p))
        ups = t.get("upgrades", [])
        bad += [f"upgrade field {x}" for u in ups for x in u if x not in F["UpgradeSpec"]]
        bad += [f"ability field {x}" for a in t.get("abilities", []) for x in a if x not in F["AbilitySpec"]]
        cur = [int(c) for c in (st or "000")]
        when0 = max(s["round"], t.get("place_round", 0))
        spend.append((when0, cost_of(info, base) + sum(cost_of(info, base, q, i) for q in range(3) for i in range(cur[q]) if not hero)))
        for u in ups:
            if u["path"] == 3:
                continue
            r = u.get("round") or next((q for q in range(101, 0, -1) if interp(SLOW, q) - interp(SLOW, s["round"]) <= u["frame"]), 1)
            if hero or cur[u["path"]] >= 5:
                bad.append(f"upgrade {k}")
                continue
            spend.append((r, cost_of(info, base, u["path"], cur[u["path"]])))
            cur[u["path"]] += 1
            if not legal(cur):
                bad.append(f"illegal {k} {base} {cur}")
    if heroes > 1:
        bad.append("two heroes")
    if real:
        spend += [(s["round"], sum(next(i["cost"] for i in G["geraldo"] if i["name"] == g["item"]) for g in s.get("geraldo", [])))]
        for r in sorted({r for r, _ in spend}):
            used = sum(c for q, c in spend if q <= r)
            have = info["cash"] + income(info, s["difficulty"], s["mode"], r)
            if used > have:
                bad.append(f"budget round {r}: {used} of {have:.0f}")
    return bad


def write(folder, s):
    bad = validate(s)
    if bad:
        raise SystemExit(f"{s['name']}: {bad}")
    d = os.path.join(SCEN, folder)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, s["name"] + ".json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(s, f, separators=(",", ":"))


# ---- B: whole games as played
STARTERS = {"DartMonkey": 5, "TackShooter": 3, "BoomerangMonkey": 3, "SniperMonkey": 3, "NinjaMonkey": 3, "MonkeySub": 3,
            "WizardMonkey": 2, "Druid": 2, "EngineerMonkey": 1, "Desperado": 2, "Mermonkey": 2, "BombShooter": 1, "MonkeyBuccaneer": 1, "Skywarden": 1}
SUPPORT = {"MonkeyVillage", "Alchemist", "BananaFarm"}
TARGETS = {"DartMonkey", "BoomerangMonkey", "NinjaMonkey", "WizardMonkey", "SniperMonkey", "Druid", "BombShooter"}
STRATA = [  # (games per 300, difficulty, mode, last round, extra)
    (60, "Hard", "Clicks", 100, {}), (43, "Hard", "Standard", 80, {}), (35, "Medium", "Standard", 60, {}),
    (20, "Easy", "Standard", 40, {}), (20, "Hard", "Impoppable", 100, {}), (15, "Hard", "AlternateBloonsRounds", 80, {}),
    (10, "Hard", "HalfCash", 80, {}), (10, "Hard", "DoubleMoabHealth", 80, {}), (10, "Medium", "Reverse", 60, {}),
    (8, "Medium", "Apopalypse", 60, {}), (8, "Easy", "Deflation", 60, {}), (8, "Easy", "PrimaryOnly", 40, {}),
    (8, "Medium", "MilitaryOnly", 60, {}), (8, "Hard", "MagicOnly", 80, {}),
    (20, "Hard", "Standard", 0, {"freeplay": True}), (12, "Medium", "Standard", 61, {"boss": False}), (5, "Medium", "Standard", 61, {"boss": True}),
]


class Balance:
    """Picks the least used first, so the paper covers every hero, map and tower evenly."""

    def __init__(self, rng):
        self.rng, self.n = rng, collections.Counter()

    def pick(self, options, weight=None):
        o = sorted(options)
        x = min(o, key=lambda k: self.n[k] / (weight or {}).get(k, 1) + self.rng.random() * 0.9)
        self.n[x] += 1
        return x


def can(base, state, what):
    """The tower (upgrades up to tier 3 bought) hits camo / pops lead: attacks[].camo, projectile immune bit 1."""
    st = [min(3, x) for x in state]
    if base == "MonkeyVillage":
        return st[1] >= (2 if what == "camo" else 3)
    at = TT[base]["tiers"]["%d%d%d" % tuple(st)]["attacks"]
    if what == "camo":
        return any(a.get("camo") for a in at)

    def lead(p):
        return p is not None and (not p.get("immune", 1) & 1 or any(lead(c.get("projectile")) for c in p.get("on_contact") or []))
    return any(lead(w.get("projectile")) for a in at for w in a["weapons"])


def target_state(rng, top):
    p, c = rng.sample(range(3), 2)
    s = [0, 0, 0]
    s[p], s[c] = top, rng.choice([0, 1, 2, 2, 2])
    return s, p, c


def order_of(state, p, c):
    """The usual buying order: main path to 2, the crosspath, then the rest of the main path."""
    return [p] * min(2, state[p]) + [c] * state[c] + [p] * max(0, state[p] - 2)


def game(rng, bal, name, diff, mode, last, extra, mks):
    info = mode_info(diff, mode)
    first = 1 if "boss" in extra else info["start_round"]
    if extra.get("freeplay"):
        last = rng.choice([105, 110, 115, 120, 130])
    chimps = mode == "Clicks"
    for _ in range(40):
        mp = bal.pick(["map:" + m for m in MAPS])[4:]
        gr = Ground(mp, sorted({first, 21, 41, 61, 81}))
        if sum(s[2] < 60 for s in gr.spots("DartMonkey")) >= 15:
            break
    team = Team(rng, gr)
    wet = team.water_near()
    locked = set(info.get("locked_sets") or [])
    allowed = [t for t in TOWERS if SETS.get(t) not in locked and (wet or t not in WATER_ONLY) and not (chimps and t == "BananaFarm")]
    start_cash = info["cash"]
    hero = None
    if rng.random() < 0.94:
        hero = bal.pick(["hero:" + h for h in HEROES if wet or h not in WATER_ONLY])[5:]
    starters = {t: w for t, w in STARTERS.items() if t in allowed and cost_of(info, t) <= start_cash}
    n = rng.randint(5, 7) if last > 40 else rng.randint(4, 5)
    first_t = bal.pick(["tw:" + t for t in starters], {"tw:" + t: w for t, w in starters.items()})[3:]
    picks = [first_t]
    while len(picks) < n:
        pool = [t for t in allowed if picks.count(t) < (1 if rng.random() < 0.85 else 2)]
        if not pool:
            pool = allowed
        t = bal.pick(["tw:" + t for t in pool])[3:]
        picks.append(t)
    # Farms and support go down early or in the middle, as players do; expensive towers later.
    rest = sorted(picks[1:], key=lambda t: cost_of(info, t) + rng.random() * 1200 - (900 if t == "BananaFarm" else 0))
    picks = [first_t] + rest
    carry = rng.randrange(len(picks))
    if picks[carry] in SUPPORT:
        carry = 0
    builds = []
    for i, t in enumerate(picks):
        top = 5 if i == carry and last >= 60 else rng.choice([3, 3, 4, 4, 5] if last >= 80 else [2, 3, 3, 4])
        builds.append((t, *target_state(rng, top)))
    # Something that sees camo and something that pops lead among the first three (rounds 24 and 28 need them).
    for _ in range(400):
        if all(any(can(b[0], b[1], w) for b in builds[:3]) for w in ("camo", "lead")):
            break
        i = rng.randrange(3)
        if i and rng.random() < 0.3:
            pool = [t for t in allowed if t != "BananaFarm" and cost_of(info, t) <= 1500 and t not in [b[0] for b in builds]]
            t = rng.choice(pool or [builds[i][0]])
            bal.n["tw:" + picks[i]] -= 1
            bal.n["tw:" + t] += 1
            picks[i] = t
        builds[i] = (picks[i], *target_state(rng, max(3, max(builds[i][1]))))
    # The shopping list: tier 2s first, then 3s, then the carry, then the other tops.
    steps, done = [("place", 0)], {i: 0 for i in range(len(picks))}

    def upto(i, tier):
        st, p, c = builds[i][1:]
        o = order_of(st, p, c)
        lim = sum(1 for _ in range(min(2, st[p]))) + (st[c] if tier >= 2 else 0) + max(0, min(tier, st[p]) - 2) if tier >= 2 else min(tier, st[p])
        for j in range(done[i], min(lim, len(o))):
            steps.append(("up", i, o[j]))
        done[i] = max(done[i], min(lim, len(o)))
    upto(0, 1)
    steps += [("hero",)] if hero else []
    upto(0, 2)
    for i in range(1, len(picks)):
        steps.append(("place", i))
        upto(i, 2 if rng.random() < 0.6 else 3)
        if i == 2:
            upto(0, 3)
        if i == 3:
            upto(carry if carry <= 3 else 0, 4)
    for t in (3, 4):
        for i in sorted(done, key=lambda i: (i != carry, rng.random())):
            upto(i, t)
    upto(carry, 5)
    for i in done:
        upto(i, 5)
    # Buy down the list at round starts with what a game like this has earned by then.
    towers, idx, spent = [], {}, 0
    capped = set()
    r = first
    pos = 0
    delay = 0
    while r <= last:
        if pos >= len(steps):
            # Money left: another tower with its upgrades.
            if len(picks) >= 12 or r > last - 4:
                break
            t = bal.pick(["tw:" + t for t in allowed if t != "BananaFarm"])[3:]
            picks.append(t)
            i = len(picks) - 1
            builds.append((t, *target_state(rng, rng.choice([3, 4, 4, 5]))))
            done[i] = 0
            steps.append(("place", i))
            upto(i, 5)
        budget = info["cash"] + income(info, diff, mode, r) * CAUTION
        st = steps[pos]
        if len(st) > 1 and st[1] in capped:
            pos += 1
            continue
        base = hero if st[0] == "hero" else picks[st[1]]
        if st[0] == "up":
            tw = towers[idx[st[1]]] if st[1] in idx else None
            if tw is None:
                pos += 1
                continue
            cur = tw["_s"]
            c = cost_of(info, base, st[2], cur[st[2]])
        else:
            c = cost_of(info, base)
        if spent + c > budget:
            when = next((q for q in range(r, last - 1) if info["cash"] + income(info, diff, mode, q) * CAUTION >= spent + c), None)
            if when is None or (when > r + 14 and rng.random() < 0.5):
                # Out of reach (or a long save the player gives up): that tower stops there.
                capped.add(st[1] if len(st) > 1 else -1)
                pos += 1
                continue
            r += 1
            continue
        if delay and rng.random() < 0.35 and r < last - 1 and mode != "Deflation":
            delay = 0  # players don't always spend at once
            r += 1
            continue
        delay = 1
        if st[0] == "up":
            u = {"frame": 0, "round": r, "path": st[2]}
            if tw["place_round"] == 0 and r > first and rng.random() < 0.4 and r <= 40:
                # Mid-round: at a frame by which even the slowest measured game is in this round.
                u = {"frame": int(interp(SLOW, r) - interp(SLOW, first)) + rng.randint(120, 900), "path": st[2]}
                if u["frame"] <= tw["_f"]:
                    u["frame"] = tw["_f"] + 30
                tw["_f"] = u["frame"]
            elif tw["_f"] and r <= 40:  # (a frame-timed one came before: stay on frames, in order)
                tw["_f"] = max(tw["_f"] + 30, int(interp(SLOW, r) - interp(SLOW, first)) + 60)
                u = {"frame": tw["_f"], "path": st[2]}
            elif tw["_f"]:
                u["round"] = min(last, max(r, 44))
            tw["upgrades"].append(u)
            cur[st[2]] += 1
            tw["_r"] = r
        else:
            xy = team.place(base, far=base == "BananaFarm")
            if xy is None:
                pos += 1
                continue
            tw = {"id": base, "x": xy[0], "y": xy[1], "place_round": r if towers else 0, "upgrades": [], "abilities": [], "checked": True, "_s": [0, 0, 0], "_r": r, "_f": 0}
            if st[0] == "place":
                idx[st[1]] = len(towers)
            towers.append(tw)
        spent += c
        pos += 1
    auto = rng.random() < 0.45
    for i, tw in enumerate(towers):
        base, cur = tw["id"], tw["_s"]
        key = "%d%d%d" % tuple(cur)
        abil = [1] if base in HEROES else (TT[base]["tiers"][key].get("abilities") or [])
        if abil and not auto:
            q = max(tw["_r"], 12 if base in HEROES else 1) + 1
            while q <= last:
                tw["abilities"].append({"round": q, "index": 0 if len(abil) == 1 else rng.randrange(len(abil)), "force": False})
                q += rng.randint(1, 5)
    if not chimps and mode != "Deflation" and last >= 60 and len(towers) > 4 and rng.random() < 0.4:
        c = [t for t in towers if t["id"] not in HEROES and max(t["_s"]) <= 3 and t["_r"] < last - 12]
        if c:
            tw = rng.choice(c)
            tw["sell_round"] = rng.randint(tw["_r"] + 5, last - 3)
            tw["abilities"] = [a for a in tw["abilities"] if a["round"] < tw["sell_round"]]
            if any(not u.get("round") for u in tw["upgrades"]):
                del tw["sell_round"]
    if towers[0]["id"] in TARGETS and rng.random() < 0.5:
        towers[0]["target"] = rng.choice(["Last", "Close", "Strong", "Strong"])
    spec = []
    for tw in towers:
        t = {k: v for k, v in tw.items() if k[0] != "_" and v not in ([], 0) or k in ("x", "y")}
        spec.append(t)
    s = {"name": name, "map": mp, "difficulty": diff, "mode": mode, "round": first, "frames": 1200000, "until_round": last,
         "end_on_defeat": True, "seed": rng.randrange(1, 2 ** 31 - 1), "cash": -1, "spec_index": True, "quit": True, "ability_auto": auto, "towers": spec}
    if hero and any(t["id"] == hero for t in spec):
        s["hero"] = hero
    if extra.get("freeplay"):
        s["freeplay"] = True
    if rng.random() < 0.6:  # the others: a controller, or the mouse left off the board
        s[POINTER] = pointer(rng, gr, interp(SLOW, last) - interp(SLOW, first), homes=[(t["x"], t["y"]) for t in spec])
    if "boss" in extra:
        s["boss"] = bal.pick(["boss:" + b for b in ("Bloonarius", "Lych", "Vortex", "Dreadbloon", "Phayze", "Blastapopoulos")])[5:]
        s["boss_elite"] = extra["boss"]
        s["until_round"] = rng.choice([45, 61, 61])
    elif not chimps and rng.random() < 0.35:
        s["mk"] = True
        k = bal.pick(["mk:%d" % i for i in range(len(mks) + 1)], {"mk:0": 3})
        if k != "mk:0":
            s["mk_nodes"] = mks[int(k[3:]) - 1]
    if not chimps and "boss" not in extra and rng.random() < 0.12:
        tr = [p for p in gr.track if abs(p[0]) < 130 and abs(p[1]) < 95]
        s["powers"] = []
        for _ in range(rng.randint(1, 3)):
            pw = rng.choice(sorted(POWERS))
            at = tr[rng.randrange(len(tr))] if POWERS[pw] == "track" else (towers[0]["x"], towers[0]["y"])
            s["powers"].append({"id": pw, "frame": rng.randint(2000, 45000), "x": round(float(at[0]), 2), "y": round(float(at[1]), 2)})
    return s


def exam(folder, seed, games):
    rng = random.Random(f"rusttd6-exam-{seed}")
    bal = Balance(rng)
    mks = [sorted(rng.sample(NODES, k)) for k in (20, 45, 70, 100)]
    plan = []
    acc = 0.0
    for w, *x in STRATA:
        want = w * games / 300 + acc
        k = int(want + 0.5)
        acc = want - k
        plan += [x] * k
    plan = (plan + [list(STRATA[1][1:])] * games)[:games] if len(plan) < games else plan[:games]
    rng.shuffle(plan)
    out = os.path.join(SCEN, folder)
    for f in glob.glob(os.path.join(out, "*.json")):
        os.remove(f)
    for i, x in enumerate(plan):
        for _ in range(30):
            s = game(rng, bal, f"{folder.split('/')[-1]}_{i:03d}", *x, mks)
            if not validate(s) and len(s["towers"]) >= 3:
                break
        write(folder, s)
        if i % 25 == 24:
            print(i + 1, "games", flush=True)
    with open(os.path.join(out, "DO-NOT-OPEN-exam.txt"), "w", newline="\n") as f:
        f.write("Do not open: exam. These scenarios and their recordings are not read, replayed one by one or tuned on\n"
                "before the exam is graded. Rules: docs/dev/research/coverage.md, \"The blind exam\".\n")
    summary([json.load(open(f, encoding="utf-8")) for f in sorted(glob.glob(os.path.join(out, "*.json")))])


def summary(S):
    """Totals only: nothing about a single game."""
    c = collections.defaultdict(collections.Counter)
    for s in S:
        c["mode"][s["difficulty"] + " " + s["mode"] + (" freeplay" if s.get("freeplay") else "") + (" boss" + ("+" if s.get("boss_elite") else "") if s.get("boss") else "")] += 1
        c["map"][s["map"]] += 1
        c["boss"][s.get("boss")] += 1
        for t in {t["id"].split("-")[0] for t in s["towers"]}:
            c["hero" if t in HEROES else "tower"][t] += 1
        c["towers in game"][len(s["towers"])] += 1
        t5 = sum(1 for t in s["towers"] if any(n >= 5 for n in collections.Counter(u["path"] for u in t.get("upgrades", [])).values()) or "5" in t["id"])
        c["tier 5s"][t5] += 1
        for k in ("mk", "powers", "ability_auto", POINTER):
            c["has"][k] += bool(s.get(k))
        c["has"]["sale"] += any(t.get("sell_round") for t in s["towers"])
        c["has"]["target"] += any(t.get("target") for t in s["towers"])
        c["has"]["timed abilities"] += any(t.get("abilities") for t in s["towers"])
    for k, v in c.items():
        print(k, len(v), "min", min(v.values()), dict(v.most_common(60)))


if __name__ == "__main__":
    if sys.argv[1] == "exam":
        exam(sys.argv[2], sys.argv[3], int(sys.argv[4]))
    elif sys.argv[1] == "targeted":
        import gen_coverage_targeted
        gen_coverage_targeted.main()
    elif sys.argv[1] == "check":
        n = 0
        for d in sys.argv[2:]:
            for f in sorted(glob.glob(os.path.join(SCEN, d, "**", "*.json"), recursive=True)):
                b = validate(json.load(open(f, encoding="utf-8")))
                n += 1
                if b:
                    print(os.path.relpath(f, SCEN), b)
        print(n, "checked")
