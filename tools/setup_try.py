"""A small but whole setup, to run before handing in a change to setup or an exporter (sh tools/check.sh --setup).

    python tools/setup_try.py [--game <BTD6 folder>] [--from <git ref>] [--sample 25] [--keep]

1. fresh: every step of extract_all.py really starts on the installed BTD6, but of a long list (maps, models, effects) only
   one in --sample is exported (RRBTD6_SAMPLE, model_batch.few).
2. update: the same with the tools of --from first, then these tools over it. Tools from before RRBTD6_SAMPLE can't make a
   small setup; then the steps with another number than there run again over the fresh one.
3. The update has to equal the fresh setup, but for tools/setup_leftovers.txt: a step whose number should have been raised,
   or one that drops what a later step added, shows here.

Works in a new temporary folder, deleted at the end. It doesn't show that the output is right, or that what the sample left
out works: a whole setup is still needed before a release."""
import argparse
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
STEAM = [Path(r"C:/Program Files (x86)/Steam/steamapps/common/BloonsTD6")]
# Setup's own notes: times, what ran.
NOTES = re.compile(r"\.extract[^/]*|assets_version\.json|[^/]*\.log")


def tools_here(root):
    shutil.rmtree(root / "tools", ignore_errors=True)
    shutil.copytree(ROOT / "tools", root / "tools", ignore=shutil.ignore_patterns("mod", "__pycache__"))
    for name in ("VERSION", "BTD6_VERSION"):
        shutil.copy(ROOT / name, root / name)


def tools_of(ref, root):
    data = subprocess.run(["git", "-C", str(ROOT), "archive", ref, "tools", ":!tools/mod", "VERSION", "BTD6_VERSION"], check=True, capture_output=True).stdout
    with tarfile.open(fileobj=io.BytesIO(data)) as tar:
        tar.extractall(root, filter="data")


def numbers(tools):
    """{step: its number} of an extract_all.py."""
    done = subprocess.run([sys.executable, "-I", str(ROOT / "tools/rec/step_version.py")], check=True, capture_output=True,
                          input=(tools / "extract_all.py").read_bytes())
    return json.loads(done.stdout)


def run(label, root, args, log):
    env = {k: v for k, v in os.environ.items() if not k.startswith(("RRBTD6_", "PYTHON")) or k == "RRBTD6_SETUP_WORKERS"}
    env |= {"RRBTD6_SAMPLE": str(args.sample), "RRBTD6_LAUNCHER_ASKS": "1"}
    began = time.time()
    with open(log, "wb") as out:
        code = subprocess.run([sys.executable, "-X", "utf8", "-I", str(root / "tools/extract_all.py"), "--game", str(args.game), "--root", str(root)],
                              cwd=root, env=env, stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.STDOUT).returncode
    print(f"setup try, {label}: {'ok' if not code else 'FAILED'}, {time.time() - began:.0f} s", flush=True)
    if code:
        print("\n".join(log.read_text(encoding="utf-8", errors="replace").splitlines()[-25:]))
    return not code


def sums(root):
    base, out = root / "local_extracted", {}
    for folder, _, names in os.walk(base):
        for name in names:
            path = Path(folder, name)
            rel = path.relative_to(base).as_posix()
            if not NOTES.fullmatch(rel):
                with open(path, "rb") as f:
                    out[rel] = hashlib.file_digest(f, "md5").hexdigest()
    return out


def allowed(text):
    lines = (line.split("  #")[0].strip() for line in text.splitlines() if not line.startswith("#"))
    return [re.compile(line) for line in lines if line]


def differences(fresh, update, leftovers):
    """What an update made otherwise, as (kind, path), without the allowed leftovers. An animation packed as .dz here and as
    .wz there is the same one: setup keeps what this machine unpacks faster (word_anims.py), which is measured each time."""
    def other(path):
        return path[:-2] + {"dz": "wz", "wz": "dz"}[path[-2:]] if path.endswith(("anim_q.bin.dz", "anim_q.bin.wz")) else ""
    found = [("missing after an update", p) for p in fresh.keys() - update.keys() if other(p) not in update]
    found += [("only after an update", p) for p in update.keys() - fresh.keys() if other(p) not in fresh]
    found += [("changed", p) for p in fresh.keys() & update.keys() if fresh[p] != update[p]]
    return sorted((k, p) for k, p in found if not any(r.fullmatch(p) for r in leftovers))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--game", type=Path, default=next((p for p in STEAM if p.is_dir()), None))
    ap.add_argument("--from", dest="base", default="pubsync", help="the version to update from")
    ap.add_argument("--sample", type=int, default=25)
    ap.add_argument("--keep", action="store_true", help="leave the folder")
    args = ap.parse_args()
    if args.game is None:
        sys.exit("setup try: BTD6's folder is needed (--game)")
    if shutil.disk_usage(tempfile.gettempdir()).free < 20 << 30:
        sys.exit("setup try: needs 20 GB free")
    top = Path(tempfile.mkdtemp(prefix="rrbtd6_setup_try_"))
    bad = True
    try:
        root = top / "setup"
        (root / ".git").mkdir(parents=True)  # (a "checkout": the hosted data pack stays out)
        client = next((ROOT / n for n in ("rrbtd6.exe", "BTD6.exe", "rrbtd6") if (ROOT / n).is_file()), None)
        if client:
            shutil.copy(client, root / client.name)
        else:
            print("setup try: no game program in this checkout, so the animation numbers aren't converted", flush=True)
        tools_here(root)
        if not run("fresh", root, args, top / "fresh.log"):
            sys.exit(1)
        fresh = sums(root)
        now, state = numbers(root / "tools"), root / "local_extracted/.extract_state.json"
        base = top / "base"
        base.mkdir()
        tools_of(args.base, base)
        if "def few" in (base / "tools/assets/model_batch.py").read_text(encoding="utf-8"):
            shutil.rmtree(root / "local_extracted")
            shutil.rmtree(root / "tools")
            tools_of(args.base, root)
            if not run(f"fresh with {args.base}", root, args, top / "base.log"):
                sys.exit(1)
            tools_here(root)
        else:
            then = numbers(base / "tools")
            again = {n: then.get(n, 0) for n in now if then.get(n) != now[n]}
            print(f"setup try: {args.base} can't make a small setup, so its older steps run again here ({', '.join(again) or 'none'}); "
                  "a number that should have been raised doesn't show", flush=True)
            data = json.loads(state.read_text(encoding="utf-8"))
            data["done"].update(again)
            state.write_text(json.dumps(data), encoding="utf-8")
        if not run("update", root, args, top / "update.log"):
            sys.exit(1)
        found = differences(fresh, sums(root), allowed((ROOT / "tools/setup_leftovers.txt").read_text(encoding="utf-8")))
        print(f"setup try: {len(fresh)} files; {len(found)} differ after an update" + ("" if found else ": ok"))
        for kind, path in found[:40]:
            print(f"  {kind}: {path}")
        bad = bool(found)
    finally:
        if args.keep:
            print(top)
        else:
            shutil.rmtree(top, ignore_errors=True)
    sys.exit(bad)


if __name__ == "__main__":
    main()
