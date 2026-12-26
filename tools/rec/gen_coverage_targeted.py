"""The targeted recordings (A) of docs/dev/research/coverage.md, one family per ranked gap.

Run through `python tools/rec/gen_coverage.py targeted`. `coverage_seen.json` (coverage_matrix.py's)
says how often each upgrade state was recorded: the least recorded states are used first.
"""
import collections
import glob
import json
import os
import random

import gen_coverage as gc
from gen_coverage import G, HEROES, NODES, SCEN, SETS, TOWERS, TT, WATER_ONLY, Balance, Ground, Team, legal, validate

OUT = "coverage"
N = collections.Counter()
CASH = 10000000
HERE = os.path.dirname(os.path.abspath(__file__))
SEEN = json.load(open(os.path.join(HERE, "coverage_seen.json"), encoding="utf-8"))
used = collections.Counter()


def put(fam, s):
    s = dict({"difficulty": "Hard", "mode": "Clicks", "frames": 3600, "cash": CASH, "spec_index": True, "quit": True, "ability_auto": True}, **s)
    s.setdefault("seed", random.Random(s["name"]).randrange(1, 2 ** 31 - 1))
    # (2026-12-23, main: a game starting within 15 rounds of its mode's last round ends in victory long before its
    # frames are done; those run in freeplay, except about 1 in 10 (by name) so the victory stays covered. Boss games
    # keep their own flow.)
    if fam != "bosses" and not s.get("freeplay") and "until_round" not in s:
        last = gc.mode_info(s["difficulty"], s["mode"])["end_round"]
        if s.get("round", 0) >= last - 15 and random.Random(s["name"] + "/victory").random() >= 0.1:
            s["freeplay"] = True
    b = validate(s)
    if b:
        return b
    gc.write(f"{OUT}/{fam}", s)
    N[fam] += 1
    return None


def state(rng, base, path, lo=3):
    """The least recorded state of `base` whose main path is `path` at tier >= lo."""
    c = [k for k in gc.STATES if int(k[path]) >= lo and int(k[path]) == max(map(int, k)) and legal([int(x) for x in k])]
    k = min(c, key=lambda k: SEEN.get(base, {}).get(k, 0) + 4 * used[(base, k)] + rng.random() * 3 - (1 if "5" in k or "4" in k else 0))
    used[(base, k)] += 1
    return k


def roomy(rounds, water):
    out = []
    for m in gc.MAPS:
        g = Ground(m, rounds)
        if len(g.spots("SuperMonkey")) > 120 and (not water or sum(1 for s in g.spots("MonkeySub") if s[2] < 50) > 40):
            out.append(m)
    return out


def team(rng, mp, rnd, bases, level=None, reach=48.0, tries=25):
    """Tower specs for [(base, state or None for a hero)] around one spot, or None."""
    g = Ground(mp, [rnd])
    for _ in range(tries):
        t = Team(rng, g, reach)
        out = []
        for b, st in sorted(bases, key=lambda x: -gc.DEF[x[0]][0]):
            xy = t.place(b, far=b == "BananaFarm")
            if xy is None:
                break
            if b in HEROES:
                out.append({"id": b, "x": xy[0], "y": xy[1], "level": level or 20, "checked": True})
            else:
                out.append({"id": b + "-" + st, "x": xy[0], "y": xy[1], "checked": True})
        else:
            return out
    return None


def pairs(rng):
    """Every pair of (tower, path) and (hero) at tier 3+ together on the track, eight at a time."""
    items = [(t, p) for t in TOWERS for p in range(3)] + [(h, None) for h in HEROES]
    todo = {frozenset((a, b)) for i, a in enumerate(items) for b in items[i + 1:] if a[0] != b[0] and not (a[1] is None and b[1] is None)}
    total = len(todo)
    rounds = [28, 36, 40, 49, 63, 74, 78, 86, 90, 95, 98]
    maps = {w: roomy([1], w) for w in (False, True)}
    print("pairs", total, "maps", {k: len(v) for k, v in maps.items()})
    bal, k, fail = Balance(rng), 0, 0
    while todo and len(todo) > total * 0.02 and fail < 400:
        # Greedy: a hero, then the towers that close most open pairs.
        need = collections.Counter(x for p in todo for x in p)
        hs = [i for i in items if i[1] is None]
        cur = [max(hs, key=lambda i: need[i] + rng.random())]
        while len(cur) < 8:
            wet = sum(c[0] in WATER_ONLY for c in cur)
            best = max((i for i in items if i[1] is not None and i[0] not in [c[0] for c in cur] and not (i[0] in WATER_ONLY and wet >= 2)),
                       key=lambda i: sum(frozenset((i, c)) in todo for c in cur) + need[i] / 1000 + rng.random() * 0.4)
            cur.append(best)
        water = any(c[0] in WATER_ONLY for c in cur)
        chimps_farm = any(c[0] == "BananaFarm" for c in cur)
        rnd = rounds[k % len(rounds)]
        mp = bal.pick(maps[water])
        lv = [3, 7, 10, 13, 16, 20][k % 6]
        ts = team(rng, mp, rnd, [(b, None if p is None else state(rng, b, p)) for b, p in cur], lv)
        mode = "Standard" if chimps_farm or k % 5 == 4 else "Clicks"
        if ts and not put("pairs", dict(name=f"cov_pair_{k:03d}", map=mp, round=rnd, mode=mode, hero=cur[0][0], towers=ts)):
            k += 1
            todo -= {frozenset((a, b)) for a in cur for b in cur if a != b}
        else:
            fail += 1
    print("pairs left", len(todo), "of", total)


def knowledge(rng):
    """Each knowledge item played with only a few others, none of them on the same tower."""
    aff = json.load(open(os.path.join(SCEN, "mkt", "_affected.json"), encoding="utf-8"))
    nodes = list(NODES)
    rng.shuffle(nodes)

    def towers_of(n):
        a = aff.get(n, {"tiers": {}, "tower": {}})
        return set(a["tiers"]) | set(a["tower"])
    wide = [n for n in nodes if len(towers_of(n)) > 8]
    one = [n for n in nodes if 0 < len(towers_of(n)) <= 8]
    free = [n for n in nodes if not towers_of(n)]
    groups = []
    for n in one:
        g = next((g for g in groups if len(g[0]) < 5 and not g[1] & towers_of(n) and len(g[1] | towers_of(n)) <= 8), None)
        if g is None:
            groups.append([[], set()])
            g = groups[-1]
        g[0].append(n)
        g[1] |= towers_of(n)
    maps = roomy([1], True)
    k = 0
    for ns, _ in groups:
        for _try in range(30):
            bases = []
            for n in ns:
                a = aff[n]
                t = rng.choice([x for x in sorted(towers_of(n)) if x not in [b[0] for b in bases]] or [None])
                if t is None:
                    continue
                if t in HEROES:
                    if any(b[0] in HEROES for b in bases):
                        continue
                    bases.append((t, None))
                else:
                    c = [s for s in a["tiers"].get(t, []) if "4" in s or "5" in s] or a["tiers"].get(t) or ["420"]
                    bases.append((t, rng.choice(c)))
            for t in rng.sample(TOWERS, 27):
                if len(bases) >= 7:
                    break
                if t not in [b[0] for b in bases] and t not in WATER_ONLY and t != "BananaFarm":
                    bases.append((t, state(rng, t, rng.randrange(3))))
            rnd = rng.choice([40, 49, 63, 78])
            mp = rng.choice(maps)
            ts = team(rng, mp, rnd, bases)
            h = next((b[0] for b in bases if b[0] in HEROES), "")
            if ts and not put("knowledge", dict(name=f"cov_mk_{k:02d}", map=mp, round=rnd, mode="Standard", mk=True, mk_nodes=ns, hero=h, towers=ts)):
                k += 1
                break
        else:
            print("no knowledge scenario for", ns)
    # Items that change many towers: alone, with a mixed team; and with a hero for the hero items.
    for n in wide:
        for _try in range(30):
            h = rng.choice(HEROES)
            tw = [t for t in towers_of(n) if t in TOWERS and t not in WATER_ONLY and t != "BananaFarm"] or [t for t in TOWERS if t not in WATER_ONLY and t != "BananaFarm"]
            bases = [(t, state(rng, t, rng.randrange(3))) for t in rng.sample(sorted(tw), 6)] + ([(h, None)] if h not in WATER_ONLY else [])
            mp = rng.choice(maps)
            ts = team(rng, mp, 63, bases, level=20)
            if ts and not put("knowledge", dict(name=f"cov_mk_{k:02d}", map=mp, round=63, mode="Standard", mk=True, mk_nodes=[n], hero=h if h not in WATER_ONLY else "", towers=ts)):
                k += 1
                break
    # Items with no tower data (cash, lives, XP, powers): real-cash games from round 1, six items at a time.
    mk = [free[i:i + 6] for i in range(0, len(free), 6)]
    bal = Balance(rng)
    for i, ns in enumerate(mk):
        for _try in range(40):
            s = gc.game(rng, bal, f"cov_mkcash_{i:02d}", "Medium", "Standard", 40, {}, [])
            s.pop("powers", None)
            s.update(mk=True, mk_nodes=ns)
            tr = [(t["x"], t["y"]) for t in s["towers"]]
            g = Ground(s["map"], [1])
            p = g.track[len(g.track) // 2]
            s["powers"] = [{"id": pw, "frame": 4000 + 3000 * j, "x": round(float(p[0]), 2) if gc.POWERS[pw] == "track" else tr[0][0], "y": round(float(p[1]), 2) if gc.POWERS[pw] == "track" else tr[0][1]}
                           for j, pw in enumerate(sorted(gc.POWERS))]
            if not validate(s) and "hero" in s:
                gc.write(f"{OUT}/knowledge", s)
                N["knowledge"] += 1
                break


def bosses(rng):
    """Every boss at tiers 1-5, normal and elite, against eight tier 5s and a hero (normal tier 1 is done)."""
    bal = Balance(rng)
    maps = roomy([1], False)
    for boss in ("Bloonarius", "Lych", "Vortex", "Dreadbloon", "Phayze", "Blastapopoulos"):
        for elite in (False, True):
            for tier in range(1, 6):
                if tier == 1 and not elite:
                    continue
                for _ in range(40):
                    h = bal.pick([x for x in HEROES if x not in WATER_ONLY])
                    # (2026-12-23, main: tiers 3-5 need more: ten tier 5s, and from tier 4 a paragon too, so the
                    # boss is fought for most of the recording; some still leak, which is a valid ending.)
                    # (Trial 2026-12-23: ten tier 5s and a degree-1 paragon lost Lych t4 and elite Vortex t5 to a
                    # leak at ~7 % damage, so tiers 3, 4, 5 get 1, 2, 3 paragons at degree 100.)
                    n = 7 if tier < 3 else 8
                    npar = max(0, tier - 2)
                    bs = [bal.pick([t for t in TOWERS if t not in WATER_ONLY and t not in ("BananaFarm",)]) for _ in range(n)]
                    if len(set(bs)) < n:
                        continue
                    pc = [t for t in TOWERS if TT[t].get("paragon") and t not in WATER_ONLY and t not in bs]
                    pars = rng.sample(pc, npar) if npar else []
                    mp, rnd = bal.pick(["m:" + m for m in maps])[2:], 20 * (tier + 1)
                    want = [(b, state(rng, b, rng.randrange(3), 5)) for b in bs] + [(h, None)]
                    for par in pars:
                        want += [(par, "500"), (par, "050"), (par, "005")]
                    ts = team(rng, mp, rnd, want, 20, reach=48.0 if tier < 3 else 96.0)
                    if ts:
                        for x in ts:
                            if x["id"].endswith("-500") and x["id"][:-4] in pars:
                                x["upgrades"] = [{"frame": 10, "path": 3}]
                    if ts and not put("bosses", dict(name=f"cov_boss_{boss.lower()}{'_elite' if elite else ''}_t{tier}", map=mp, difficulty="Medium", mode="Standard",
                                                     round=rnd, frames=5400, boss=boss, boss_elite=elite, lives=100000, hero=h, towers=ts,
                                                     **({"paragon_investment": INVEST["high"], "paragon_investment_frame": 12} if pars else {}))):
                        break


def late(rng):
    """Freeplay: what only comes after round 100, up to round 200."""
    maps = roomy([1, 41, 81], False)
    for k, rnd in enumerate([101, 107, 113, 121, 128, 135, 141, 150, 163, 175, 188, 200]):
        for _ in range(40):
            h = HEROES[(5 * k) % 18] if HEROES[(5 * k) % 18] not in WATER_ONLY else "Quincy"
            bs = rng.sample([t for t in TOWERS if t not in WATER_ONLY and t != "BananaFarm"], 9)
            mp = rng.choice(maps)
            ts = team(rng, mp, rnd, [(b, state(rng, b, rng.randrange(3), 5)) for b in bs] + [(h, None)], 20)
            if ts and not put("late", dict(name=f"cov_late_r{rnd}", map=mp, round=rnd, mode="Standard", frames=6000, lives=100000, hero=h, towers=ts)):
                break


INVEST = {"low": 16000, "mid": 60000, "high": 200000}


def paragons(rng):
    """Each paragon: three degrees beside supports and other towers (its buffs, and theirs on it)."""
    par = [t for t in TOWERS if TT[t].get("paragon")]
    dry, wet = roomy([1], False), roomy([1], True)
    for t in par:
        for name, inv in INVEST.items():
            for _ in range(60):
                rnd = rng.choice([63, 78, 90, 100])
                mp = rng.choice(wet if t in WATER_ONLY else dry)
                g = Ground(mp, [rnd])
                tm = Team(rng, g)
                spec = []
                for st in ("500", "050", "005"):
                    xy = tm.place(t)
                    if xy is None:
                        break
                    spec.append({"id": f"{t}-{st}", "x": xy[0], "y": xy[1], "checked": True})
                if len(spec) < 3:
                    continue
                spec[0]["upgrades"] = [{"frame": 60, "path": 3}]
                extra = [("MonkeyVillage", rng.choice(["520", "250", "025"])), ("Alchemist", rng.choice(["520", "420", "052"]))]
                extra += [(b, state(rng, b, rng.randrange(3), 4)) for b in rng.sample([x for x in TOWERS if x not in WATER_ONLY and x not in (t, "MonkeyVillage", "Alchemist", "BananaFarm")], 3)]
                ok = True
                for b, st in extra:
                    xy = tm.place(b)
                    ok = ok and xy is not None
                    if xy:
                        spec.append({"id": f"{b}-{st}", "x": xy[0], "y": xy[1], "checked": True})
                if ok and not put("paragons", dict(name=f"cov_par_{t.lower()}_{name}", map=mp, round=rnd, mode="Standard", paragon_investment=inv, paragon_investment_frame=90, towers=spec)):
                    break
            else:
                print("no paragon scenario", t, name)


def shop(rng):
    """Geraldo's items and the powers, several in one game, among towers they act on."""
    items = [i["name"] for i in G["geraldo"]]
    dry = roomy([1], False)
    for k in range(8):
        for _ in range(40):
            mp, rnd = rng.choice(dry), rng.choice([40, 49, 63, 78])
            bs = rng.sample([t for t in TOWERS if t not in WATER_ONLY and t != "BananaFarm"], 6) + (["BananaFarm"] if k % 4 == 0 else [])
            ts = team(rng, mp, rnd, [(b, state(rng, b, rng.randrange(3))) for b in bs] + [("Geraldo", None)], 20)
            if not ts:
                continue
            g = Ground(mp, [rnd])
            mine = (items * 2)[k * 4:k * 4 + 4] if k < 4 else rng.sample(items, 6)
            tm = [t for t in ts if t["id"] != "Geraldo"]
            buys = []
            for j, it in enumerate(mine):
                kind = next(i["kind"] for i in G["geraldo"] if i["name"] == it)
                if kind == "track":
                    p = min(g.track, key=lambda q: (q[0] - ts[0]["x"]) ** 2 + (q[1] - ts[0]["y"]) ** 2)
                    x, y = float(p[0]), float(p[1])
                elif kind == "tower":
                    t0 = Team(rng, g)
                    t0.anchor, t0.placed = (ts[0]["x"], ts[0]["y"]), [(t["id"].split("-")[0], (t["x"], t["y"])) for t in ts] + [("DartMonkey", (b["x"], b["y"])) for b in buys]
                    x, y = t0.place("DartMonkey") or (ts[0]["x"], ts[0]["y"])
                elif kind == "fertilizer":
                    f = next((t for t in tm if t["id"].startswith("BananaFarm")), tm[0])
                    x, y = f["x"], f["y"]
                else:
                    t = rng.choice(tm)
                    x, y = t["x"], t["y"]
                buys.append({"item": it, "frame": 120 + 400 * j, "x": round(x, 2), "y": round(y, 2)})
            if not put("shop", dict(name=f"cov_geraldo_{k}", map=mp, round=rnd, mode="Standard", hero="Geraldo", towers=ts, geraldo=buys)):
                break
    for k in range(6):
        for _ in range(40):
            mp, rnd, h = rng.choice(dry), rng.choice([33, 40, 63, 78]), HEROES[(7 * k + 1) % 18]
            h = "Quincy" if h in WATER_ONLY else h
            bs = rng.sample([t for t in TOWERS if t not in WATER_ONLY and t != "BananaFarm"], 6)
            ts = team(rng, mp, rnd, [(b, state(rng, b, rng.randrange(3))) for b in bs] + [(h, None)], 14)
            if not ts:
                continue
            tr = [p for p in Ground(mp, [rnd]).track if abs(p[0]) < 120 and abs(p[1]) < 85]
            pw = rng.sample(sorted(gc.POWERS), 5)
            use = [{"id": p, "frame": 200 + 450 * j, "x": round(float(q[0]), 2), "y": round(float(q[1]), 2)} for j, p in enumerate(pw)
                   for q in [tr[rng.randrange(len(tr))] if gc.POWERS[p] == "track" else (ts[0]["x"], ts[0]["y"])]]
            if not put("shop", dict(name=f"cov_powers_{k}", map=mp, round=rnd, mode="Standard", hero=h, towers=ts, powers=use)):
                break


def modes(rng):
    """The barely recorded modes with a full team: their sets, prices and round rules."""
    dry = roomy([1], False)
    M = [("Easy", "PrimaryOnly", [20, 33]), ("Medium", "MilitaryOnly", [40, 55]), ("Hard", "MagicOnly", [40, 74]), ("Easy", "Deflation", [31, 52]),
         ("Medium", "Apopalypse", [24, 46]), ("Medium", "Reverse", [40, 55]), ("Easy", "Standard", [24, 36])]
    for diff, mode, rounds in M:
        locked = set(gc.mode_info(diff, mode).get("locked_sets") or [])
        ok = [t for t in TOWERS if SETS.get(t) not in locked and t not in WATER_ONLY and t != "BananaFarm"]
        for j, rnd in enumerate(rounds):
            for _ in range(60):
                h = rng.choice([x for x in HEROES if x not in WATER_ONLY])
                mp = rng.choice(dry)
                ts = team(rng, mp, rnd, [(b, state(rng, b, rng.randrange(3), 2)) for b in (rng.sample(ok, 7) if len(ok) >= 7 else ok + rng.sample(ok, 7 - len(ok)))] + [(h, None)], 9)
                if ts and not put("modes", dict(name=f"cov_mode_{mode.lower()}{'' if mode != 'Standard' else '_easy'}_{j}", map=mp, difficulty=diff, mode=mode, round=rnd, frames=7200, hero=h, towers=ts)):
                    break


def maps(rng):
    """The maps with the fewest multi-tower recordings, and Tricky Tracks (never recorded in a set)."""
    for m in ("TrickyTracks", "Peninsula", "HighFinance", "Cornfield", "GlacialTrail", "FloodedValley", "CoveredGarden", "SpiceIslands"):
        for j, rnd in enumerate((12, 40, 78)):
            for a in range(80):
                g = Ground(m, [rnd])
                wet = sum(1 for s in g.spots("MonkeySub") if s[2] < 50) > 10
                land = [t for t in TOWERS if t not in WATER_ONLY and t != "BananaFarm"]
                h = rng.choice([x for x in HEROES if x not in WATER_ONLY])
                bs = rng.sample(land, 4 if wet else 5) + (rng.sample(sorted(WATER_ONLY & set(TOWERS)), 2) if wet else [])
                if not g.spots("SuperMonkey") and "SuperMonkey" in bs:
                    continue
                bs = bs[:max(2, len(bs) - a // 15)]  # (fewer where there is no room)
                ts = team(rng, m, rnd, [(b, state(rng, b, rng.randrange(3), 2 if rnd < 20 else 3)) for b in bs] + [(h, None)], 12, reach=70, tries=4)
                if ts and not put("maps", dict(name=f"cov_map_{m.lower()}_r{rnd}", map=m, round=rnd, frames=7200, hero=h, towers=ts)):
                    break
            else:
                print("no map scenario", m, rnd)


def targeting(rng):
    """Camo priority (never recorded), Close / Last / Strong and the left hand on a crowded track."""
    dry = roomy([1], False)
    aim = sorted(gc.TARGETS - {"BombShooter"})
    for k, rnd in enumerate((24, 33, 42, 59, 74, 90)):
        for _ in range(40):
            mp = rng.choice(dry)
            bs = rng.sample(aim, 5) + ["MonkeyVillage"]
            ts = team(rng, mp, rnd, [(b, "020" if b == "MonkeyVillage" else state(rng, b, rng.randrange(3), 2)) for b in bs])
            if not ts:
                continue
            for i, t in enumerate(x for x in ts if not x["id"].startswith("MonkeyVillage")):
                t["target"] = ["First", "Last", "Close", "Strong"][(i + k) % 4]
                t["camo"] = True
                if t["id"].startswith("Boomerang"):
                    t["flip"] = True
            if not put("targeting", dict(name=f"cov_target_{k}", map=mp, round=rnd, towers=ts)):
                break


def pointers(rng):
    """The cursor on the board: the Dartling Gunner and the Heli Pilot follow it, bananas come to it."""
    dry = roomy([1], False)
    for k, (b, st) in enumerate([("DartlingGunner", x) for x in ("000", "030", "302", "250", "520", "025")] + [("HeliPilot", x) for x in ("000", "302", "230", "520", "052", "205")]
                                + [("MonkeyAce", "320"), ("MonkeyAce", "204"), ("BananaFarm", "320"), ("BananaFarm", "204")]):
        for _ in range(40):
            mp, rnd = rng.choice(dry), rng.choice([24, 33, 40, 63, 78])
            bs = [(b, st)] * (2 if b == "HeliPilot" and k % 2 else 1) + [("MonkeyVillage", "020"), ("DartMonkey", "023")]
            ts = team(rng, mp, rnd, bs)
            if ts and not put("pointer", {"name": f"cov_pointer_{k:02d}", "map": mp, "round": rnd, "mode": "Standard", "towers": ts,
                                          gc.POINTER: gc.pointer(rng, Ground(mp, [rnd]), 3600, (20, 240))}):
                break
        else:
            print("no pointer scenario", b, st)


def economy(rng):
    """Real-cash games built around income and discounts: farms, banks, merchants, Village discounts, sales."""
    bal = Balance(rng)
    want = [("BananaFarm", [0, 2, 3]), ("BananaFarm", [0, 3, 2]), ("BananaFarm", [3, 2, 0]), ("BananaFarm", [2, 0, 4]), ("MonkeyBuccaneer", [0, 2, 3]), ("MonkeyVillage", [0, 2, 3]),
            ("MonkeyVillage", [2, 0, 2]), ("Druid", [1, 4, 0]), ("BananaFarm", [0, 4, 0]), ("SniperMonkey", [0, 4, 0]), ("HeliPilot", [0, 2, 3]), ("EngineerMonkey", [0, 2, 4])]
    for k, (b, st) in enumerate(want):
        for _ in range(300):
            s = gc.game(rng, bal, f"cov_cash_{k:02d}", "Medium", "Standard", 50, {}, [])
            t = next((t for t in s["towers"] if t["id"] == b and t.get("place_round", 1) <= 30), None)
            if t is None or s.get("mk") or s.get("powers"):
                continue
            # (the first tower, the one meant, the hero and one more: the money goes into this one)
            more = [x for x in s["towers"][1:] if x is not t and x["id"] not in HEROES][:1]
            s["towers"] = [x for i, x in enumerate(s["towers"]) if i == 0 or x is t or x["id"] in HEROES or x in more]
            t["upgrades"], r = [], t.get("place_round", 1)
            info = gc.mode_info("Medium", "Standard")
            t.pop("abilities", None)
            path = [p for p in sorted(range(3), key=lambda p: -st[p]) for _ in range(st[p])]
            cur, good = [0, 0, 0], True
            for p in path:
                while r <= 48:
                    trial = json.loads(json.dumps(s))
                    tt = next(x for x in trial["towers"] if x["id"] == b and x["x"] == t["x"])
                    tt["upgrades"].append({"frame": 0, "round": r, "path": p})
                    if not validate(trial):
                        break
                    r += 1
                else:
                    good = False
                    break
                t["upgrades"].append({"frame": 0, "round": r, "path": p})
            if not good or validate(s):
                continue
            sell = next((x for x in s["towers"] if x["id"] not in HEROES and x is not t and not x.get("abilities") and x.get("place_round", 1) < 30 and all(u.get("round", 99) < 40 for u in x.get("upgrades", []))), None)
            if sell:
                sell["sell_round"] = 44
            if put("economy", s) is None:
                break
        else:
            print("no economy scenario", b, st)


def main():
    import shutil
    shutil.rmtree(os.path.join(SCEN, OUT), ignore_errors=True)
    for f in (pairs, knowledge, bosses, late, paragons, shop, modes, maps, targeting, pointers, economy):
        f(random.Random("rusttd6-coverage-" + f.__name__))
        print(f.__name__, dict(N), flush=True)
    files = glob.glob(os.path.join(SCEN, OUT, "**", "*.json"), recursive=True)
    print(len(files), "scenarios;", sum(json.load(open(f))["frames"] for f in files if "until_round" not in json.load(open(f))), "frames in the fixed-length ones")
