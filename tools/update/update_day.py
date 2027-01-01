"""Update day in one command: everything that differs between two BTD6 versions, on one page.

    python tools/update/update_day.py OLD_EXTRACTED NEW_EXTRACTED --assets OLD.json NEW.json
           [--code OLD_NAME NEW_NAME] [--out PAGE.md] [--write]

OLD / NEW_EXTRACTED: the two local_extracted folders (UPDATE_DAY.md steps 2 and 3). --assets: their asset_snapshot.py
files; NEW.json is made first when it's missing, from --game (the installed BTD6). --code: two code_snapshot.py names.
--write goes to update_report.py (the lists to record again).
The page: new, changed, moved, gone and uncertain assets, what of it setup uses, game data, model types, code, the
outdated recordings, and what the extraction lost. A part whose tool or input is missing says so and the rest goes on.
Names BTD6's data: the page stays in research/dumps/update (git-ignored).
"""
import argparse
import collections
import json
import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import asset_snapshot  # noqa: E402


def used_assets(extracted):
    """The asset paths this extraction's plans and art list read, as far as they're written down."""
    used = set()

    def walk(v):
        if isinstance(v, dict):
            for x in v.values():
                walk(x)
        elif isinstance(v, list):
            for x in v:
                walk(x)
        elif isinstance(v, str) and v.startswith("Assets/"):
            used.add(v)
    for folder in ("display_plans", "game"):
        for f in sorted((Path(extracted) / folder).glob("*.json")):
            try:
                walk(json.loads(f.read_text(encoding="utf-8")))
            except ValueError:
                pass
    sprites = Path(extracted) / "catalog_sprite_paths.json"
    if sprites.is_file():
        walk(json.loads(sprites.read_text(encoding="utf-8")))
    return used


def table(paths, used, limit=40):
    """Counts per folder, the ones setup reads by name first."""
    mine = sorted(p for p in paths if p in used)
    lines = [f"- **{p}**" for p in mine[:limit]]
    if len(mine) > limit:
        lines.append(f"- ... and {len(mine) - limit} more that setup reads")
    rest = collections.Counter("/".join(p.split("/")[1:4]) if p.count("/") > 3 else p.rsplit("/", 1)[0] for p in paths if p not in used)
    lines += [f"- {n} in {folder}" for folder, n in rest.most_common(15)]
    return lines or ["- none"]


def assets(old, new, used):
    r = asset_snapshot.compare(old, new)
    n = asset_snapshot.counts(r)
    out = [f"{n['same']} the same, {n['new']} new, {n['changed']} changed, {len(r['moved'])} moved "
           f"({n.get('moved exact', 0)} exact, {n.get('moved strong', 0)} strong), {n['gone']} gone, {n['uncertain']} uncertain; "
           f"{n['bundle']} only in another bundle (found by themselves). **Bold: read by setup by name.**"]
    for title, key in (("New", "new"), ("Changed content under the same name", "changed"), ("Gone", "gone")):
        out += ["", f"### {title} ({len(r[key])})", *table(r[key], used)]
    out += ["", f"### Moved ({len(r['moved'])})"]
    order = sorted(r["moved"].items(), key=lambda m: (m[1]["confidence"] != "strong", m[0] not in used, m[0]))
    out += [f"- {'**' if p in used else ''}{p}{'**' if p in used else ''} -> {m['to']} ({m['confidence']}: {m['why']})" for p, m in order[:80]]
    out += [f"- ... and {len(order) - 80} more"] if len(order) > 80 else []
    out += ["", f"### Uncertain ({len(r['uncertain'])}): decide each by hand"]
    out += [f"- {'**' if p in used else ''}{p}{'**' if p in used else ''} ? {', '.join(q[:3])}" for p, q in sorted(r["uncertain"].items())]
    unread = [p for p, a in new.items() if a["k"] == "unread" and old.get(p, {}).get("k") != "unread"]
    if unread:
        out += ["", f"### Not readable any more ({len(unread)})", *table(unread, used)]
    return out, r


def tool(args):
    """Another tool's report, or why there is none."""
    run = subprocess.run([sys.executable, "-X", "utf8", *map(str, args)], capture_output=True, text=True, encoding="utf-8",
                         errors="replace", cwd=ROOT)
    text = run.stdout.strip()
    if run.returncode and not text:
        text = f"NOT DONE: {(run.stderr.strip().splitlines() or ['no output'])[-1]}"
    elif run.returncode and "Traceback" in run.stderr:
        text += f"\nSTOPPED EARLY: {run.stderr.strip().splitlines()[-1]}"
    lines = text.splitlines()
    return [*lines[:250], *([f"... {len(lines) - 250} more lines: python {' '.join(map(str, args))}"] if len(lines) > 250 else [])]


def version(extracted):
    try:
        return json.loads((Path(extracted) / "game_version.json").read_text(encoding="utf-8"))["version"]
    except (OSError, ValueError, KeyError):
        return "?"


def page(old, new, snapshots, code=None, write=False):
    a, b = version(old), version(new)
    out = [f"# BTD6 {a} to {b}", "", "## 1. Assets", ""]
    if snapshots:
        lines, _ = assets(*map(asset_snapshot.load, snapshots), used_assets(old))
        out += lines
    else:
        out.append(f"NOT DONE: no snapshot of {a} (asset_snapshot.py).")
    parts = [("2. Recordings that are outdated, changed tiers without one", ["tools/update/update_report.py", old, new, *(["--write"] if write else [])]),
             ("3. Game data: new and changed towers, heroes, bloons, Powers", ["tools/version_diff.py", Path(old) / "game", Path(new) / "game"]),
             ("4. Model types nothing reads yet", ["tools/update/model_types.py", old, new]),
             ("5. Game code our rules cite", ["tools/update/code_snapshot.py", "diff", *(code or ())]),
             ("6. What the new extraction lost", ["tools/version_output_diff.py", old, new]),
             ("7. Names the new data asks for and has no file for", ["tools/asset_check.py", new, old])]
    for title, args in parts:
        out += ["", f"## {title}", ""]
        out += ["NOT DONE: --code OLD_NAME NEW_NAME (code_snapshot.py)."] if "diff" in args and not code else ["```", *tool(args), "```"]
    return "\n".join(out) + "\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("old"), ap.add_argument("new")
    ap.add_argument("--assets", nargs=2, metavar=("OLD.json", "NEW.json"))
    ap.add_argument("--game"), ap.add_argument("--code", nargs=2), ap.add_argument("--out"), ap.add_argument("--write", action="store_true")
    o = ap.parse_args()
    if o.assets and not os.path.exists(o.assets[1]):
        if not o.game:
            sys.exit(f"{o.assets[1]} isn't there: give the new BTD6's folder with --game to make it")
        asset_snapshot.snapshot(o.game, o.assets[1])
    out = Path(o.out or ROOT / f"research/dumps/update/update-{version(o.old)}-{version(o.new)}.md")
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(page(o.old, o.new, o.assets, o.code, o.write), encoding="utf-8")
    text = out.read_text(encoding="utf-8")
    print(f"{out}: {len(text.splitlines())} lines; {text.count('NOT DONE') + text.count('STOPPED EARLY')} part(s) not complete")
    print(next(line for line in text.splitlines()[4:] if line))


if __name__ == "__main__":
    main()
