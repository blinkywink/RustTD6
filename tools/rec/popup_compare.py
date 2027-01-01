"""The map's sales and tapped props: our pictures of the moments the popup_* and prop_* recordings took theirs.

    python tools/rec/popup_compare.py plan <recordings> <local_extracted/maps> <plan.json> [name...]   steps, taps and pictures of each
    python3 tools/rec/popup_compare.py run <plan.json> <recordings> <out> <exe folder> <exe>           ours (no numpy needed)
    python tools/rec/popup_compare.py table <plan.json> <recordings> <out>                             both, side by side: pixels that differ

The recording is replayed (RRBTD6_PLAY_REC) with its own taps on the panel and the props (RRBTD6_REC_TAPS, renderer/src/rec_taps.rs).
Table: per picture the share of pixels off by more than 32 on the whole field, and the box around what differs most. The scenarios are written by
tools/mod/gen_popup_scenarios.py.
"""
import json, os, re, subprocess, sys

CLICKS = {"PlayAnimationOnClick", "PlayEffectOnClick", "RotateObjectOnClick", "PlaySoundOnMapInteractableClick", "OnClickHandler"}


def plan(recs, maps, out, *names):
    done = []
    for f in sorted(os.listdir(recs)):
        name = f[:-4]
        if not re.match(r"(popup|prop|trophy)_\d.*\.rec$", f) or names and not any(n in name for n in names):
            continue
        lines = open(os.path.join(recs, f), errors="replace").read().split("\n")
        if not any(l.startswith("# shot ") for l in (open(os.path.join(recs, name + ".fx"), errors="replace") if os.path.exists(os.path.join(recs, name + ".fx")) else [])):
            continue
        key = re.search(r" map=(\S+)", lines[0]).group(1).lower().replace("#", "-")
        mech = json.load(open(os.path.join(maps, key, "mechanics.json"), encoding="utf8"))
        clean = lambda s: s.replace(" ", "_")
        named = lambda c: clean((mech["nodes"].get(str(c["go"])) or {}).get("name") or "?")
        step = {}
        for l in lines:
            if l.startswith("F "):
                a = l.split(" ", 3)
                step[int(a[2])] = int(a[1])
        # (A tap between two recorded steps: the step before it.)
        at = lambda n: next((step[k] for k in range(int(n), -1, -1) if k in step), 0)
        taps, seen = [], set()
        for l in lines:
            a = l.split(" ")
            if a[:2] == ["#", "mapselect"] and "at" in a:
                i = a.index("at")
                taps.append((at(a[2]), f"select@{a[i + 1]}@{-float(a[i + 2])}"))
            elif a[:2] == ["#", "mappanel"]:
                taps.append((at(a[3]), a[2]))
            elif a[:2] == ["#", "mapclick"] and (a[2], a[4]) not in seen:
                seen.add((a[2], a[4]))
                kind = lambda c: c["type"].split(".")[-1]
                seq = [c for c in mech["components"] if kind(c) == "InteractableClickSequence" and named(c) == a[2]]
                ids = [r["comp"] for r in seq[0]["fields"]["sequence"]] if seq else \
                    [c["id"] for c in mech["components"] if kind(c) in CLICKS and named(c) == a[2]]
                taps.append((at(a[4]), "prop@" + "@".join(map(str, ids))))
        shots = [int(l.split()[2]) for l in open(os.path.join(recs, name + ".fx"), errors="replace") if l.startswith("# shot ")]
        done.append({"name": name, "map": key, "taps": sorted(taps, key=lambda t: t[0]), "shots": {s: step[s] for s in shots if s in step},
                     "decorations": "3" if "# seasonal_props on" in lines else "0"})
    json.dump(done, open(out, "w"), indent=1)
    print(len(done), "games", sum(len(d["shots"]) for d in done), "pictures")


def run(planned, recs, out, folder, exe):
    out, recs, folder = map(os.path.abspath, (out, recs, folder))
    os.makedirs(out, exist_ok=True)
    for d in json.load(open(planned)):
        want = {s: e for s, e in d["shots"].items() if not os.path.exists(os.path.join(out, f"{d['name']}_{s}.png"))}
        if not want:
            continue
        env = dict(os.environ, RRBTD6_SIMSHOTS=",".join(map(str, sorted(want.values()))), RRBTD6_SIMFRAMES=str(max(want.values()) + 1),
                   RRBTD6_AUTOTEST=os.path.join(out, d["name"] + ".tmp.png"), RRBTD6_WINDOW="1600x900", RRBTD6_SPEED="1",
                   RRBTD6_PLAY_REC=os.path.join(recs, d["name"] + ".rec"), RRBTD6_PLAY_LEAD="100000", RRBTD6_MAP=d["map"], RRBTD6_NOSELECT="1",
                   RRBTD6_REC_DATA=os.path.join(folder, "local_extracted"), RRBTD6_DECORATIONS=d["decorations"], RRBTD6_NO_MIPS="1",
                   RRBTD6_REC_TAPS=",".join(f"{s}:{t}" for s, t in d["taps"]))
        # (A Trophy Store scene: its scenario beside the recording names the items and hero skins it wears.)
        scene = os.path.join(recs, d["name"] + ".json")
        if os.path.exists(scene):
            wears = json.load(open(scene))
            env["RRBTD6_TROPHIES"] = ",".join(wears.get("trophy") or [])
            env["RRBTD6_HERO_SKIN"] = ",".join(f"{h}={s}" for h, s in (wears.get("skins") or {}).items())
        with open(os.path.join(out, d["name"] + ".log"), "w") as log:
            try:
                subprocess.run([os.path.join(folder, exe)], cwd=folder, env=env, stdout=log, stderr=log, timeout=900)
            except subprocess.TimeoutExpired:
                print(d["name"], "stopped after 15 minutes")
        got = 0
        for s, e in want.items():
            p = os.path.join(out, f"{d['name']}.tmp_{e}.png")
            if os.path.exists(p):
                os.replace(p, os.path.join(out, f"{d['name']}_{s}.png"))
                got += 1
        if os.path.exists(os.path.join(out, d["name"] + ".tmp.png")):
            os.remove(os.path.join(out, d["name"] + ".tmp.png"))
        print(d["name"], got, "of", len(want), flush=True)


def table(planned, recs, out):
    import numpy as np
    from PIL import Image
    for d in json.load(open(planned)):
        for s in d["shots"]:
            a, b = (os.path.join(x, f"{d['name']}_{s}.png") for x in (recs, out))
            if not (os.path.exists(a) and os.path.exists(b)):
                print(d["name"], s, "no picture of", "BTD6" if not os.path.exists(a) else "ours")
                continue
            a, b = (np.array(Image.open(p).convert("RGB").resize((1920, 1080))).astype(int)[90:, 26:1646] for p in (a, b))
            off = np.abs(a - b).max(axis=2) > 32
            tiles = off[:off.shape[0] // 30 * 30, :1620].reshape(-1, 30, 54, 30).mean(axis=(1, 3))
            y, x = np.unravel_index(tiles.argmax(), tiles.shape)
            print(f"{d['name']} {s} {100 * off.mean():.2f}% worst at {x * 30 + 26},{y * 30 + 90} ({100 * tiles.max():.0f}%), tiles over 20%: {(tiles > .2).sum()}")


if __name__ == "__main__":
    {"plan": plan, "run": run, "table": table}[sys.argv[1]](*sys.argv[2:])
