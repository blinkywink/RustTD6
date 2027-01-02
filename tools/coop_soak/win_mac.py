"""One Windows and one Mac copy together in a boss match, their windows hidden, every frame compared (menu_match.py plays).

  sh C:/Users/Admin/pc_match.sh python tools/coop_soak/win_mac.py <PC app> <PC data> <Mac app> <Mac data> <out folder, emptied> [seconds, 300]

Both apps of one commit, both data folders (a local_extracted each, an install's tools, research and python beside it) of one version. Each
copy plays in a sandbox of its own (sweep.py's: links to the data's folders, copies of its files and of the folders the game writes to),
taken away again after the match. Give it data of your own, not an install others compare with: a new game may write somewhere else too.
Another boss or other rules: MM_CUSTOM (boss:Bloonarius:cash=9999999:lives=1000000), and menu_match.py's other settings.
Room mods: WM_MODS="ultimate-crosspathing" (folders of mods/, put into both copies' mods; WM_MAC_MODS: where they are on the Mac)
with MM_ENV="RRBTD6_COOP_TEST_MODS=ultimate-crosspathing", which has the host turn them on.
Linux too: MM_SIDES="pc linux", "mac linux" or "pc mac linux" (the Linux folder made by linux_box.py first; see menu_match.py).
"""
import os, shutil, subprocess, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import sweep

if os.name == "nt":
    import _winapi
    sweep.link_dir = lambda a, b: _winapi.CreateJunction(str(a), str(b))

exe, data, mac_exe, mac_data, out = *sys.argv[1:5], Path(sys.argv[5]).resolve()
seconds = sys.argv[6] if len(sys.argv) > 6 else "300"
SSH = ["ssh", "-o", "BatchMode=yes", "-i", os.path.expanduser("~/.ssh/verity_mac"), "evan@10.1.10.221"]
WM = os.environ.get("WM_MAC_BOX", "/Users/evan/rrbtd6-coopfaults/wm")
MAKE = f"""
import shutil, subprocess, sys
from pathlib import Path
sys.path.insert(0, "{WM}")
import sweep
box = Path("{WM}")
# (APFS clones: a copy that takes no room until it is written to.)
copy = lambda a, b: subprocess.run(["cp", "-cR", str(a), str(b)], check=True)
old = sweep.Sandbox.__new__(sweep.Sandbox)
old.dir = box / "sandbox"
if old.dir.exists(): old.remove()
if len(sys.argv) > 1:
    shutil.copy2(Path(sys.argv[1]).expanduser(), box / "btd6-game")
    data = Path(sys.argv[2]).expanduser().resolve()
    new = sweep.Sandbox(box, box / "btd6-game", data)
    new.reset()
    for n in ("game", "decoded", "sprites"):
        (new.root / n).unlink()
        copy(data / n, new.root / n)
    for n in ("tools", "research", "python"):
        if (data.parent / n).is_dir(): copy(data.parent / n, new.dir / n)
    s = box / "sandbox/local_extracted/settings.json"
    s.exists() or s.write_text("{{}}")
    print("ready")
"""


def beside(box, install):
    """What the game writes to, copied in place of the links (its Monkey Knowledge build, its own pictures), and the install's tools and Python."""
    for n in ("game", "decoded", "sprites"):
        os.rmdir(box.root / n)
        shutil.copytree(box.data / n, box.root / n)
    for n in ("tools", "research", "python"):
        if (install / n).is_dir():
            shutil.copytree(install / n, box.dir / n, symlinks=True)


def mac(cmd, text=None):
    r = subprocess.run(SSH + [cmd], input=text, capture_output=True, text=True, encoding="utf-8", timeout=600)
    if r.returncode:
        sys.exit(f"Mac: {(r.stdout + r.stderr)[-600:]}")
    return r.stdout.strip()


out.mkdir(parents=True, exist_ok=True)
home = out / "windows"
home.mkdir(exist_ok=True)
mac(f"mkdir -p {WM} && cat > {WM}/sweep.py", (HERE.parent / "sweep.py").read_text(encoding="utf-8"))
mac(f"cat > {WM}/make.py", MAKE)
named = home / "btd6-game.exe"
shutil.copy2(exe, named)
box = sweep.Sandbox(home, named, Path(data).resolve())
code = 1
try:
    box.reset()
    beside(box, Path(data).resolve().parent)
    if not (box.root / "settings.json").exists():  # (an install never opened)
        (box.root / "settings.json").write_text("{}", encoding="utf-8")
    sides = os.environ.get("MM_SIDES", "pc mac").split()
    if "mac" in sides:
        assert mac(f"python3 {WM}/make.py {mac_exe} {mac_data}") == "ready"
    for m in os.environ.get("WM_MODS", "").split():
        shutil.copytree(HERE.parents[1] / "mods" / m, box.dir / "mods" / m)
        if "mac" in sides:
            mac(f"mkdir -p {WM}/sandbox/mods && cp -R {os.environ.get('WM_MAC_MODS', '~/rrbtd6-coopcross/src/mods')}/{m} {WM}/sandbox/mods/")
    env = dict(os.environ, MM_SIDES=" ".join(sides), MM_HOST=os.environ.get("MM_HOST", "pc"), MM_WATCH=seconds, MM_MAC_DIR=f"{WM}/sandbox", MM_MAC_EXE="./btd6-game",
               MM_CUSTOM=os.environ.get("MM_CUSTOM", "boss:Bloonarius:cash=9999999:lives=1000000"),
               MM_CAST_PC=os.environ.get("MM_CAST_PC", "Quincy:DartMonkey,NinjaMonkey"), MM_CAST_MAC=os.environ.get("MM_CAST_MAC", "Quincy:BoomerangMonkey,WizardMonkey"))
    code = subprocess.run([sys.executable, str(HERE / "menu_match.py"), str(box.dir), str(out / "match")], env=env).returncode
finally:
    box.remove()
    mac(f"python3 {WM}/make.py")
sys.exit(code)
