"""The game folder of the Linux player in a menu_match.py match: <box>/w2data, made from an install that stays read only.

  python3 linux_box.py <the Linux game> <the install's local_extracted> <box> [mod folder...]      (on the Linux computer, sweep.py beside or above it)

w2data is a sandbox (sweep.py: links to the install's folders, copies of its files) with the folders the game writes to copied, and
the install's tools, research and python beside it. The links are the install's own paths, so the container must see the install at
the same path: MM_LINUX_BOX=<box>, MM_LINUX_DOCKER="-v <install>:<install>:ro --memory 3g --cpus 2".
"""
import shutil, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import sweep

exe, data, box = (Path(a).expanduser().resolve() for a in sys.argv[1:4])
old = sweep.Sandbox.__new__(sweep.Sandbox)
old.dir = box / "sandbox"
if old.dir.exists():
    old.remove()
if (box / "w2data").exists():
    old.dir = box / "w2data"
    old.remove()
box.mkdir(parents=True, exist_ok=True)
new = sweep.Sandbox(box, exe, data)
new.exe.chmod(0o755)  # (a copy from Windows arrives without the right to run)
new.reset(mods=[Path(m).expanduser().resolve() for m in sys.argv[4:]])
for n in ("game", "decoded", "sprites"):
    (new.root / n).unlink()
    shutil.copytree(data / n, new.root / n)
for n in ("tools", "research", "python"):
    if (data.parent / n).is_dir():
        shutil.copytree(data.parent / n, new.dir / n, symlinks=True)
settings = new.root / "settings.json"
settings.exists() or settings.write_text("{}")
new.dir.rename(box / "w2data")
print("ready")
