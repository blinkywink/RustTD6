"""What the recordings cover, counted from their headers and scenario files (docs/dev/research/coverage.md).

    python tools/rec/coverage_matrix.py <coverage_hdr.jsonl.gz> [more scenario folders]

Takes coverage_scan.py's file. A recording counts what it really held: towers the game refused are left out,
knowledge counts only when the header lists a mask. BTD6 57.x recordings (before 2026-12-01) are counted apart.
Writes tools/rec/coverage_seen.json (recordings per tower state), which gen_coverage_targeted.py reads.
"""
import collections
import datetime
import glob
import gzip
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from gen_coverage import G, HEROES, MAPS, SCEN, TOWERS, TT  # noqa: E402

C = collections.Counter


def main():
    scen = collections.defaultdict(list)
    for d in [SCEN] + sys.argv[2:]:
        for f in glob.glob(d + "/**/*.json", recursive=True):
            try:
                s = json.load(open(f, encoding="utf-8"))
            except ValueError:
                continue
            if isinstance(s, dict):
                scen[os.path.basename(f)[:-5]].append(s)
    old, rows = C(), []
    for line in gzip.open(sys.argv[1], "rt"):
        r = json.loads(line)
        r["ok"] = r["res"].startswith("MATCH")
        h = dict(x.split("=", 1) for x in r.get("head", "").split()[1:] if "=" in x)
        r["m"] = h
        sig = [s for s in scen[r["key"].split("/")[-1]] if (s.get("map", "Tutorial"), str(s.get("round", 1)), s.get("mode", "Standard")) == (h.get("map"), h.get("round"), h.get("mode"))]
        r["s"] = sig[0] if sig else {}
        st = r["key"].split("/")[0]
        if r["date"] and datetime.datetime.fromtimestamp(r["date"]) < datetime.datetime(2026, 12, 1):
            old[(st, r["ok"])] += 1
        else:
            rows.append(r)
    n, ok = len(rows), sum(r["ok"] for r in rows)
    o = sum(old.values())
    print(f"57.x: {o} recordings, {sum(v for k, v in old.items() if k[1])} match; *_old {sum(v for k, v in old.items() if k[0].endswith('_old'))}")
    print("57.x differing by set:", C({k[0]: v for k, v in old.items() if not k[1]}).most_common(12))
    print(f"58.x: {ok}/{n} = {100 * ok / n:.1f} %")
    seen = {t: C() for t in TOWERS}
    alone, levels, maps, mapm, feat, fok, size, sok, pair, mode, targ = {t: C() for t in TOWERS}, {h: C() for h in HEROES}, C(), C(), C(), C(), C(), C(), C(), C(), C()
    boss, refused, nodes, par = C(), C(), C(), C()
    for r in rows:
        s, h = r["s"], r["h"]
        T = [t.split()[0] for t in h.get("tower", [])]
        ref = {int(a.split()[0]) for a in h.get("refused", [])}
        spec = s.get("towers") or []
        eff = [t for i, t in enumerate(T) if i not in ref]
        k = "1" if len(eff) < 2 else "2" if len(eff) == 2 else "3-4" if len(eff) < 5 else "5-7" if len(eff) < 8 else "8+"
        size[k] += 1
        sok[k] += r["ok"]
        for i, t in enumerate(T):
            b, _, st = t.partition("-")
            hero = b in HEROES
            if h.get("checked"):
                refused[("hero" if hero else "tower", "refused" if i in ref else "placed")] += 1
            if i in ref:
                continue
            if hero:
                levels[b][spec[i].get("level", 0) if i < len(spec) else 0] += 1
            elif b in seen:
                c = [int(x) for x in (st or "000")] if (st or "000").isdigit() else None
                if c:
                    seen[b]["%d%d%d" % tuple(c)] += 1
                    if len(eff) == 1:
                        alone[b][st or "000"] += 1
        if any(u.get("path") == 3 for t in spec for u in t.get("upgrades", [])):
            par[(T[0].split("-")[0], "invested" if s.get("paragon_investment", -1) > 0 else "plain")] += 1
        maps[r["m"].get("map")] += 1
        mapm[r["m"].get("map")] += len(eff) > 1
        mode[(r["m"].get("difficulty"), r["m"].get("mode"))] += 1
        kn = (h.get("knowledge") or [""])[0].strip()
        want = bool(s.get("mk") or s.get("mk_nodes") or "_mk" in r["key"] or r["key"].startswith("more_mk"))
        if kn and s.get("mk_nodes"):
            for x in s["mk_nodes"]:
                nodes[x] += len(s["mk_nodes"]) < 8
        if h.get("boss"):
            b = h["boss"][0].split()
            boss[(b[0], "elite" if b[1] == "1" else "normal", int(r["m"]["round"]) // 20 - 1)] += 1
        for f, v in {"knowledge on": bool(kn), "knowledge meant, none on": want and not kn and "_off" not in r["key"], "sale": any(t.get("sell_frame", -1) >= 0 or t.get("sell_round") for t in spec),
                     "upgrade in play": any(t.get("upgrades") for t in spec), "placed in play": any(t.get("place_frame", -1) >= 0 or t.get("place_round") for t in spec),
                     "ability timed": any(t.get("abilities") for t in spec), "ability auto": s.get("ability_auto"), "real cash": bool(s) and s.get("cash", -1) < 0,
                     "real cash, 2+ towers": bool(s) and s.get("cash", -1) < 0 and len(eff) > 1, "hero with a tower": len(eff) > 1 and any(t in HEROES for t in eff), "camo priority": any(t.get("camo") for t in spec),
                     "power": s.get("powers"), "geraldo item": s.get("geraldo"), "save / load": s.get("save_exit") or s.get("save_exit_round"), "freeplay": s.get("freeplay"),
                     "start round > 100": int(r["m"].get("round", 0)) > 100, "map action": s.get("map_actions"), "target set": any(t.get("target") for t in spec)}.items():
            if v:
                feat[f] += 1
                fok[f] += r["ok"]
        for t in spec:
            if t.get("target"):
                targ[t["target"]] += 1
        bs = sorted({t.split("-")[0] for t in eff})
        for i, a in enumerate(bs):
            for b in bs[i + 1:]:
                pair[(a, b)] += 1
    print("towers in the game: match / recordings", {k: f"{sok[k]}/{size[k]}" for k in ("1", "2", "3-4", "5-7", "8+")})
    print("checked placements", dict(refused))
    print("features", {k: f"{fok[k]}/{v}" for k, v in feat.most_common()})
    print("modes", {" ".join(map(str, k)): v for k, v in mode.most_common()})
    print("bosses (family, kind, tier index)", {" ".join(map(str, k)): v for k, v in sorted(boss.items())})
    print("paragons", {" ".join(k): v for k, v in sorted(par.items())})
    print("knowledge items recorded alone or with < 8:", len([x for x in nodes if nodes[x]]))
    print("targets", dict(targ))
    sts = list(TT["DartMonkey"]["tiers"])
    for t in TOWERS:
        print(f"{t:16} recordings {sum(seen[t].values()):5} alone {sum(alone[t].values()):4} states never {sum(not seen[t][k] for k in sts):2} never alone {sum(not alone[t][k] for k in sts):2}")
    for x in HEROES:
        print(f"{x:16} recordings {sum(levels[x].values()):4}, by level {dict(sorted(levels[x].items()))}")
    print("maps without a recording", [m for m in MAPS if not maps[m]], "fewest with 2+ towers", sorted((mapm[m], m) for m in MAPS)[:12])
    names = sorted(TOWERS + HEROES)
    al = [(a, b) for i, a in enumerate(names) for b in names[i + 1:] if not (a in HEROES and b in HEROES)]
    for what, l in (("tower-tower", [p for p in al if not set(p) & set(HEROES)]), ("hero-tower", [p for p in al if set(p) & set(HEROES)])):
        print(what, "pairs", len(l), "never", sum(not pair[p] for p in l), "under 3", sum(pair[p] < 3 for p in l))
    json.dump({t: dict(sorted(c.items())) for t, c in seen.items()}, open(os.path.join(HERE, "coverage_seen.json"), "w", newline="\n"))


if __name__ == "__main__":
    main()
