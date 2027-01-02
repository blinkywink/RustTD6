#!/usr/bin/env python3
"""Opens every menu screen and presses every control on it, as a player would (renderer/src/walk.rs does the pressing).

    python3 -I tools/menu_walk.py --exe <btd6-game> --data <local_extracted> --out <folder>
        [--only custommatch,maps] [--deep 2] [--same 6] [--window 1920x1080] [--frames 60000]

Every screen of the front end is opened by itself; screens a control opens are walked too, --deep of them inside each other,
each once. The game runs in a folder of its own (tools/sweep.py's Sandbox), so nothing it does reaches the data given. On a Mac it runs
without network and can start no other program; elsewhere run it only where that doesn't matter.
Written: walk.tsv (screen, control, what the press did), faults.tsv, a log and the pictures of each run.
Ends with 1 if there is a fault that tools/menu_walk_ok.txt doesn't name (a line each: fault kind, a tab, the end of the id with # for any number it ends in, a tab, why).
"""
import argparse, fnmatch, json, os, re, subprocess, sys, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sweep

if os.name == "nt":
    import _winapi
    sweep.link_dir = lambda a, b: _winapi.CreateJunction(str(a), str(b))

# name -> what opens it. The custom match's rules editor and its pages open inside it.
EDITOR = {"RRBTD6_FRONT": "custommatch", "RRBTD6_CHALLENGE_EDITOR": "1"}
# (Quick Match: removed by the owner, nothing leads there; docs/DEVIATIONS.md "Co-op".)
SCREENS = {n: {"RRBTD6_FRONT": n} for n in sweep.FRONT if n not in ("loading", "quick_match")}
SCREENS.update({"rules": EDITOR, **{f"rules_{s}": {**EDITOR, "RRBTD6_CHALLENGE_SUB": s}
                                    for s in ("towers", "restrictions", "modifiers", "mods", "presets")}})
# The boss pages with a boss event on (a made-up one, `boss_event`); "boss_challenge": without one.
SCREENS.update({"boss_challenge": {"RRBTD6_FRONT": "boss_event"}, **{n: {"RRBTD6_FRONT": n, "WALK_BOSS_EVENT": "1"}
                                                                     for n in ("boss_play", "boss_rules", "boss_elite_rules")}})
# (The event's page is what its button on the main menu opens.)
SCREENS["boss_event"] = {"RRBTD6_FRONT": "main", "WALK_BOSS_EVENT": "1", "WALK_FIRST": "MainMenuUI/MainMenuCanvas/MainMenu/EventButtonGroup/Viewport/Content/walk/Button"}
# The screens a match opens (main.rs RRBTD6_MENU), on the tutorial map with no front end; "match_paragon" goes
# through the menus (RRBTD6_FRONT_GAME places its three monkeys).
MATCH = {"RRBTD6_MAP": "tutorial"}
SCREENS.update({f"match_{m}": {**MATCH, "RRBTD6_MENU": m} for m in ("pause", "victory", "defeat", "coop_victory")})
SCREENS.update({f"match_{m}": {**MATCH, "RRBTD6_MENU": m} for m in ("coop_defeat", "level_up")})
# A boss game's end screens (BossVictoryUI / BossDefeatUI), normal and elite, and co-op's.
for _t, _e in (("", "0"), ("_elite", "1")):
    SCREENS.update({f"match_boss_{m}{_t}": {**MATCH, "RRBTD6_MENU": m, "RRBTD6_BOSS": f"Bloonarius:{_e}", "RRBTD6_MODE_POPUP": "1"}
                    for m in ("victory", "defeat", "coop_victory")})
# The screens a control of the match's own panels opens: sandbox, a tower's panel (naming box).
SCREENS.update({"match_sandbox": {"RRBTD6_FRONT": "main", "RRBTD6_FRONT_PLAY": "tutorial:Medium Sandbox", "RRBTD6_MODE_POPUP": "1"},
                "match_tower": {"RRBTD6_FRONT": "main", "RRBTD6_FRONT_PLAY": "tutorial:Medium",
                                "RRBTD6_FRONT_GAME": "cash=1000000;place=DartMonkey;select=0"}})
SCREENS.update({"match_upgrades": {**MATCH, "RRBTD6_MENU": "upgrades", "RRBTD6_TOWERS": "DartMonkey"},
                "match_hero_levels": {**MATCH, "RRBTD6_MENU": "hero_levels", "RRBTD6_TOWERS": "Quincy"},
                "match_paragon": {"RRBTD6_FRONT": "main", "RRBTD6_FRONT_PLAY": "tutorial:Medium",
                                  "RRBTD6_FRONT_GAME": "cash=1000000;place=DartMonkey,DartMonkey,DartMonkey;paragon=popup"}})
# (Victory's Home / Review Map / Freeplay are its second page.)
for _m, _root in (("victory", "VictoryUI/Canvas/VictoryPanel"), ("coop_victory", "CoopVictoryUI/Canvas/CoopVictoryScreen"),
                  ("boss_victory", "BossVictoryUI/Canvas/BossVictoryPanel"), ("boss_coop_victory", "BossCoopVictoryUI/Canvas/CoopVictoryScreen")):
    SCREENS[f"match_{_m}_buttons"] = {**SCREENS[f"match_{_m}"], "RRBTD6_MODE_POPUP": "1",
                                      "WALK_FIRST": f"{_root}/Container/{'Buttons/NextButton' if 'coop' in _m else 'NextButton/NextButton'}"}
# What has to be pressed before a button is there at all: a Pro power's Upgrades.
FIRST = {"ProUpgradesButton": ["PowersSelectUI/Canvas/PowersSelectScreen/SafeArea/Selections/LayoutGroup/ScrollGroup/Viewport/Powers/Power4"]}
NO_NET = "(version 1)(allow default)(deny network*)(deny process-exec (literal \"/usr/bin/open\") (literal \"/usr/bin/osascript\"))"


def boss_event():
    """Ninja Kiwi's event list as the game keeps it, with one event of our own: on since yesterday, for two more days."""
    towers = [{"tower": "ChosenPrimaryHero", "max": 1, "isHero": True}] + [
        {"tower": t, "max": n, "path1NumBlockedTiers": b} for t, n, b in (("DartMonkey", -1, 0), ("BombShooter", 3, 1), ("SuperMonkey", 1, 2), ("Druid", -1, 0))]
    rules = lambda lives, most: {
        "map": "Tutorial", "difficulty": "Medium", "mode": "Standard", "maxTowers": most, "maxParagons": 1, "towers": towers,
        "bloonModifiers": {"speedMultiplier": 1.1, "moabSpeedMultiplier": 1.0, "regrowRateMultiplier": 1.0, "bossSpeedMultiplier": 1.0,
                           "healthMultipliers": {"bloons": 1.0, "moabs": 1.25, "boss": 1.0}, "allCamo": False, "allRegen": True},
        "startRules": {"lives": lives, "cash": 650, "round": 1, "maxLives": -1, "endRound": 140}, "disableMK": False, "disableSelling": False,
        "disablePowers": False, "noContinues": False, "removeableCostMultiplier": 1.0, "abilityCooldownReductionMultiplier": 1.0,
        "leastCashUsed": -1, "leastTiersUsed": -1, "roundSets": ["vortex"]}
    now, day = int(time.time() * 1000), 86400000
    row = {"id": "walk", "name": "Vortex1", "type": "bossBloon", "start": now - day, "end": now + 2 * day, "skusSelected": [], "metadata": {"canStartUpTo": "01:00:00"}}
    body = {"bossType": "vortex", "normalDcm": rules(200, 45), "eliteDcm": rules(100, 75), "leaderboardScoringType": "GameTime",
            "normalScoringType": "GameTime", "eliteScoringType": "GameTime"}
    return {"checkedAt": "made up", "live": {"events": [row]}, "nativeEventData": {"walk": {"body": body}}}


def run(box, a, name, env, path, tag):
    """One run of a screen until all its controls are pressed; the game is started again when a press ended it or led away."""
    skip, lines, last = a.out / f"{tag}.skip", [], None
    skip.write_text("")
    e = dict(os.environ, RRBTD6_AUTOTEST=str(a.out / f"{tag}.png"), RRBTD6_WINDOW=a.window, RRBTD6_FRAMES=str(a.frames),
             RRBTD6_WALK="1", RRBTD6_WALK_SKIP=str(skip), RRBTD6_WALK_SAME=str(a.same), RRBTD6_WALK_PATH=";;".join(path),
             RRBTD6_WALK_SHOTS=str(a.out / tag), **env)
    if "RRBTD6_MENU" in env:
        # (The menu opens in the run's first frames, not just before its last one.)
        e["RRBTD6_MENU_LEAD"] = str(a.frames - 5)
    if a.finger:
        e["RRBTD6_WALK_FINGER"] = "1"
    if a.pad:
        e["RRBTD6_AUTOTEST_PAD"] = "30:Down"
    (a.out / tag).mkdir(exist_ok=True)
    cmd = [str(box.exe)]
    if sys.platform == "darwin":
        cmd = ["sandbox-exec", "-p", NO_NET] + cmd
    for turn in range(a.restarts):
        box.reset({"language": a.language})
        events = box.root / "online/events.json"
        events.parent.mkdir(exist_ok=True)
        events.unlink(missing_ok=True)
        if "WALK_BOSS_EVENT" in env:
            events.write_text(json.dumps(boss_event()), encoding="utf-8")
        try:
            r = subprocess.run(cmd, cwd=box.dir, env=e, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=a.timeout)
            out, code = r.stdout.decode("utf-8", "replace"), r.returncode
        except subprocess.TimeoutExpired as t:
            out, code = (t.stdout or b"").decode("utf-8", "replace"), "timeout"
        (a.out / f"{tag}.{turn}.log").write_text(out, encoding="utf-8")
        new = [l[6:] for l in out.splitlines() if l.startswith("walk: ")]
        lines += new
        pressed = [l[6:] for l in new if l.startswith("press ")]
        ended = pressed and not any(l.startswith(f"done {pressed[-1]} ") for l in new)
        if ended:
            lines.append(f"done {pressed[-1]} {'ends the game' if code == 0 else f'crashes ({code})'}")
            if code != 0:
                lines.append(f"fault crash {pressed[-1]} exit {code}")
        with skip.open("a", encoding="utf-8") as f:
            f.write("".join(p + "\n" for p in pressed))
            f.write("".join(l.split()[2] + "\n" for l in new if l.startswith("fault unreachable") or l.startswith("fault covered")))
        if "end all" in new or not pressed:
            if not any(l.startswith("screen ") for l in new):
                lines.append(f"fault notopened {name} exit {code}")
            break
    return lines


def untranslated(english, other):
    """The texts that stay as they are in English: numbers and names, and what isn't translated."""
    read = lambda d: {tuple(l.split("\t")) for l in (d / "texts.tsv").read_text(encoding="utf-8").splitlines()}
    for where, path, words in sorted(read(english) & read(other)):
        if re.search("[A-Za-z]{3}", words):
            print(where, "/".join(path.split("/")[-3:]), words, sep="\t")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--exe", type=Path, required=True)
    p.add_argument("--data", type=Path, required=True)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--only", default="")
    p.add_argument("--deep", type=int, default=2)
    p.add_argument("--same", type=int, default=6)
    p.add_argument("--language", type=int, default=10, help="lang.rs's number (15 German, 13 Finnish, 30 Russian)")
    p.add_argument("--finger", action="store_true", help="press and scroll with a finger")
    p.add_argument("--pad", action="store_true", help="with a controller: also names what its D-pad can't get to")
    p.add_argument("--window", default="1920x1080")
    p.add_argument("--frames", type=int, default=60000)
    p.add_argument("--timeout", type=int, default=900)
    p.add_argument("--restarts", type=int, default=12)
    p.add_argument("--english", type=Path, help="an English run's --out: names the texts --out shows the same in another language")
    a = p.parse_args()
    if a.english:
        return untranslated(a.english, a.out)
    a.out = a.out.resolve()
    a.out.mkdir(parents=True, exist_ok=True)
    box = sweep.Sandbox(a.out, a.exe.resolve(), a.data.resolve())
    only = [s for s in a.only.split(",") if s]
    todo = [(n, e, [e["WALK_FIRST"]] if "WALK_FIRST" in e else [], 0) for n, e in SCREENS.items() if not only or n in only]
    known, rows, faults, texts = set(), [], [], {}
    ok = Path(__file__).resolve().parent / "menu_walk_ok.txt"
    fine = [l.split("\t") for l in ok.read_text(encoding="utf-8").splitlines() if "\t" in l and not l.startswith("#")] if ok.is_file() else []
    n = 0
    while todo:
        name, env, path, deep = todo.pop(0)
        tag = f"{n:03}_{name}" + ("_" + re.sub(r"\W+", "_", path[-1])[-40:] if path else "")
        n += 1
        lines = run(box, a, name, env, path, tag)
        where = " > ".join([name] + [q.split("/")[-1] for q in path])
        # (Screens seen already by their own key aren't walked again; those a press opened are named by it.)
        for l in lines:
            kind, _, rest = l.partition(" ")
            if kind == "screen":
                known.add(rest.split()[0])
            elif kind == "done":
                ident, _, what = rest.partition(" ")
                rows.append((where, ident, what))
                if what.startswith("opens ") and what[6:] not in known and deep < a.deep:
                    known.add(what[6:])
                    todo.append((name, env, path + FIRST.get(ident.rsplit("/", 1)[-1], []) + [ident], deep + 1))
            elif kind == "text":
                texts[(where, *rest.split(" ", 1))] = None
            elif kind == "fault":
                faults.append((where, *rest.split(" ", 2)))
        got = [r for r in rows if r[0] == where]
        print(f"{tag}: {len(got)} pressed, {sum(r[2] == 'nothing' for r in got)} did nothing, "
              f"{len({f for f in faults if f[0] == where})} faults", flush=True)
        (a.out / "walk.tsv").write_text("".join("\t".join(r) + "\n" for r in rows), encoding="utf-8")
        (a.out / "texts.tsv").write_text("".join("\t".join(t) + "\n" for t in texts), encoding="utf-8")
        faults += [(r[0], "nothing", r[1], "") for r in got if r[2] == "nothing"]
        faults = list(dict.fromkeys(faults))
        (a.out / "faults.tsv").write_text("".join("\t".join(f) + "\n" for f in faults), encoding="utf-8")
    bad = [f for f in faults if not any(f[1] == k[0] and (f[2].endswith(k[1]) or re.sub(r"\d+$", "#", f[2]).endswith(k[1])
                                        or "*" in k[1] and fnmatch.fnmatchcase(f[2], "*" + k[1])) for k in fine)]
    print(f"{len(rows)} presses, {len(bad)} faults")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
