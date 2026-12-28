"""Bring a developer's shared local_extracted up to date with a revision's setup, reversibly.

  python -X utf8 -I tools/shared_export.py                      dry run (the default)
  python -X utf8 -I tools/shared_export.py --apply              do it
  python -X utf8 -I tools/shared_export.py --restore <backup>   put it back

It runs the revision's whole setup (--rev, default pubsync) from nothing into a scratch folder
(--staging), so nothing is kept for already existing, then compares by content (a file packed as
X.zst counts as X) with --shared. Only files that setup makes are looked at: the shared folder's
saves, settings, presets, research files and everything else there are never touched. --apply
moves each file it replaces, and each leftover in an asset folder it changes, into a dated
backup folder outside local_extracted, then copies the new one in. Nothing is deleted.
The dry run writes only to the scratch and report folders. It also builds game/game_mk_all.json
(all Monkey Knowledge, which the co-op tests read) in the scratch folder, so --apply carries it too.

On the dev PC the setup is heavy work: run it in the build line,
  sh C:/Users/Admin/pc_slot.sh python -X utf8 -I tools/shared_export.py
From inside a pc_match.sh job, set the line's settings back, or the nested pc_slot.sh inherits the
match line's and waits for the job it is part of:
  env PC_SLOT_QUEUE=/c/Users/Admin/.pc_slot_queue PC_SLOT_RUN=/c/Users/Admin/pc_slot_run.sh \
      sh C:/Users/Admin/pc_slot.sh python -X utf8 -I tools/shared_export.py"""
import argparse
import collections
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from compare_data import same  # noqa: E402

HOME = Path.home()
# A folder of setup's holding one of these is one asset: a file in it that setup no longer makes is stale.
MARKERS = ("meta.json", "effect.json", "map.json")
LEFTOVER = re.compile(r"\.(bct|png|bin|z|dz|wz|json)(\.zst)?$")


def git(*args):
    return subprocess.run(["git", "-C", str(HERE.parent), *args], check=True, capture_output=True).stdout


def build(args, rev):
    """The revision's setup in staging/<commit>, resumed if it was interrupted."""
    root = Path(args.staging) / rev[:9]
    done = root / "setup.done"
    if done.is_file():
        print(f"using the setup already made in {root}", flush=True)
        return root
    root.mkdir(parents=True, exist_ok=True)
    with tarfile.open(fileobj=io.BytesIO(git("archive", rev, "tools", "BTD6_VERSION"))) as tar:
        tar.extractall(root, filter="data")
    # Marked as a checkout: setup then leaves out the hosted data pack (a developer's data is its source).
    (root / ".git").mkdir(exist_ok=True)
    shutil.copy2(args.client, root / "rrbtd6.exe")
    print(f"setting up {rev[:9]} from nothing in {root} (log: {root / 'setup.log'})", flush=True)
    began = time.time()
    with open(root / "setup.log", "w", encoding="utf-8") as log:
        code = subprocess.run([sys.executable, "-X", "utf8", "-I", str(root / "tools/extract_all.py"), "--game", args.game,
                               "--root", str(root)], stdout=log, stderr=subprocess.STDOUT).returncode
    text = (root / "setup.log").read_text(encoding="utf-8", errors="replace")
    if code or "Asset preparation complete" not in text:
        sys.exit(f"setup failed: {root / 'setup.log'}")
    short = [line for line in text.splitlines() if "WARNING, what it named" in line]
    if short:
        sys.exit(f"setup ran out of memory and left things out ({len(short)}): close programs, delete {root} and run again")
    print(f"setup: {(time.time() - began) / 60:.0f} min", flush=True)
    done.write_text(rev, encoding="utf-8")
    return root


def knowledge(root):
    """game/game_mk_all.json beside the staged game.json, with the staged revision's own tool
    (tools/rec/mk_subset.py, which works on copies in a folder of its own)."""
    dest = root / "local_extracted/game/game_mk_all.json"
    if dest.is_file():
        return
    work = root / "mk-work"
    print("building game_mk_all.json (all Monkey Knowledge)", flush=True)
    with open(root / "mk.log", "w", encoding="utf-8") as log:
        code = subprocess.run([sys.executable, "-X", "utf8", "-I", str(root / "tools/rec/mk_subset.py"), "fresh",
                               str(root / "local_extracted"), str(work), "all", "--jobs", "1"],
                              stdout=log, stderr=subprocess.STDOUT).returncode
    built = work / "out/game/game_mk_all.json"
    if code or not built.is_file():
        sys.exit(f"game_mk_all.json failed: {root / 'mk.log'}")
    os.replace(built, dest)
    shutil.rmtree(work)


def generated():
    """extract_all's own lists of what setup makes, from the staged revision."""
    import extract_all
    return extract_all.GENERATED_FOLDERS, extract_all.GENERATED_FILES


def listing(root, folders, names):
    """{path without .zst: [real paths]} of everything under setup's folders and its top files."""
    out = collections.defaultdict(list)
    for name in names:
        for real in (name, name + ".zst"):
            if (root / real).is_file():
                out[name].append(real)
    for folder in folders:
        for directory, _, files in os.walk(root / folder):
            for f in files:
                real = os.path.relpath(os.path.join(directory, f), root).replace("\\", "/")
                out[real[:-4] if real.endswith(".zst") else real].append(real)
    return out


def plan(shared, fresh, folders, names):
    new, old = listing(fresh, folders, names), listing(shared, folders, names)
    added, changed = [], []
    for key in sorted(new):
        if key not in old:
            added.append(key)
        elif not all(same(str(shared / real), str(fresh / new[key][0])) for real in old[key]):
            changed.append(key)
    touched = {os.path.dirname(k) for k in added + changed}
    assets = {d for d in touched if d.split("/")[0] in ("models", "effects", "maps")
              and any(f"{d}/{m}" in new for m in MARKERS)}
    leftover = sorted(k for k in old if k not in new and os.path.dirname(k) in assets and LEFTOVER.search(k))
    kept = sum(1 for k in old if k not in new) - len(leftover)
    return new, old, added, changed, leftover, kept


def report(args, added, changed, leftover, kept):
    for what, keys in (("new", added), ("replaced", changed), ("stale, moved aside", leftover)):
        top = collections.Counter(k.split("/")[0] for k in keys)
        print(f"{what}: {len(keys)} {dict(top.most_common(10))}")
    print(f"left alone (in setup's folders, not made by this setup): {kept}")
    path = Path(args.staging) / "shared-export-plan.txt"
    path.write_text("".join(f"{op}\t{k}\n" for op, keys in (("new", added), ("replaced", changed), ("stale", leftover))
                            for k in keys), encoding="utf-8")
    print(f"the whole list: {path}")


def copy(src, dst):
    dst.parent.mkdir(parents=True, exist_ok=True)
    part = dst.with_name(dst.name + ".part")
    shutil.copy2(src, part)
    os.replace(part, dst)


def apply(args, shared, fresh, new, old, added, changed, leftover):
    backup = Path(args.backups) / time.strftime("%Y-%m-%d-%H%M%S")
    if backup.resolve().is_relative_to(shared.resolve()):
        sys.exit("the backup folder must be outside local_extracted")
    (backup / "files").mkdir(parents=True)
    print(f"backup: {backup}", flush=True)
    with open(backup / "journal.jsonl", "w", encoding="utf-8") as journal:
        def note(op, rel):
            journal.write(json.dumps([op, rel]) + "\n")
            journal.flush()

        journal.write(json.dumps(["shared", str(shared)]) + "\n")
        for key in changed + leftover:
            for real in old[key]:
                note("moved", real)
                (backup / "files" / real).parent.mkdir(parents=True, exist_ok=True)
                shutil.move(shared / real, backup / "files" / real)
        for key in added + changed:
            real = new[key][0]
            note("added", real)
            copy(fresh / real, shared / real)
    print(f"done. To put it back: python -X utf8 -I tools/shared_export.py --restore {backup.as_posix()}")


def restore(backup):
    backup = Path(backup)
    lines = [json.loads(line) for line in (backup / "journal.jsonl").read_text(encoding="utf-8").splitlines()]
    shared = Path(lines[0][1])
    undone = backup / "undone"
    for op, real in reversed(lines[1:]):
        target = shared / real
        if op == "added" and target.is_file():
            (undone / real).parent.mkdir(parents=True, exist_ok=True)
            shutil.move(target, undone / real)
        elif op == "moved" and (backup / "files" / real).is_file():
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.move(backup / "files" / real, target)
    print(f"restored {shared} (the files the export had added are in {undone})")


def without(prefixes, *lists):
    """Each list without the files under one of these prefixes, and how many were left out."""
    cut = tuple(prefixes)
    kept = [[k for k in keys if not k.startswith(cut)] if cut else list(keys) for keys in lists]
    return (*kept, sum(map(len, lists)) - sum(map(len, kept)))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--apply", action="store_true")
    ap.add_argument("--except", dest="leave", metavar="LIST",
                    help="a file of path prefixes under local_extracted (one a line) to leave as the shared folder has them")
    ap.add_argument("--restore", metavar="BACKUP")
    ap.add_argument("--shared", default=str(HOME / "Desktop/rrbtd6/local_extracted"))
    ap.add_argument("--rev", default="pubsync")
    ap.add_argument("--staging", default=str(HOME / "rrbtd6-update-test/export"))
    ap.add_argument("--backups", default=str(HOME / "rrbtd6-export-backup"))
    ap.add_argument("--game", default=r"C:\Program Files (x86)\Steam\steamapps\common\BloonsTD6")
    ap.add_argument("--client", default=str(HOME / "Desktop/rrbtd6/BTD6.exe"), help="a built game, for setup's last steps")
    args = ap.parse_args()
    if args.restore:
        return restore(args.restore)
    shared = Path(args.shared)
    if not shared.is_dir() or shared.is_symlink() or getattr(shared, "is_junction", lambda: False)():
        sys.exit(f"{shared}: not a real folder")
    if "appdata/local/rusttd6" in shared.resolve().as_posix().lower():
        sys.exit("not into the installed app")
    rev = git("rev-parse", args.rev).decode().strip()
    root = build(args, rev)
    knowledge(root)
    sys.path.insert(0, str(root / "tools"))
    folders, names = generated()
    fresh = root / "local_extracted"
    new, old, added, changed, leftover, kept = plan(shared, fresh, folders, names)
    print(f"{args.rev} {rev[:9]} against {shared}")
    if args.leave:
        prefixes = [line.strip() for line in Path(args.leave).read_text(encoding="utf-8").splitlines() if line.strip() and not line.startswith("#")]
        added, changed, leftover, out = without(prefixes, added, changed, leftover)
        print(f"excluded by {args.leave}: {out} files ({', '.join(prefixes)})")
    report(args, added, changed, leftover, kept)
    if not args.apply:
        print("dry run: nothing changed. Add --apply to do it.")
        return
    apply(args, shared, fresh, new, old, added, changed, leftover)


if __name__ == "__main__":
    main()
