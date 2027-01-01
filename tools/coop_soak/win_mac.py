"""One Windows and one Mac copy together in a boss match, their windows hidden, every frame compared (menu_match.py plays).

  sh C:/Users/Admin/pc_match.sh python tools/coop_soak/win_mac.py <PC app> <PC data> <Mac app> <Mac data> <out folder, emptied> [seconds, 300]

Both apps of one commit, both data folders (a local_extracted each) of one version. Neither folder is written to: each copy plays in
a sandbox of its own (sweep.py's: links to the data's folders, copies of its files), taken away again after the match.
Another boss or other rules: MM_CUSTOM (boss:Bloonarius:cash=9999999:lives=1000000), and menu_match.py's other settings.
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
WM = "/Users/evan/rrbtd6-coopfaults/wm"
MAKE = f"""
import shutil, sys
from pathlib import Path
sys.path.insert(0, "{WM}")
import sweep
box = Path("{WM}")
old = sweep.Sandbox.__new__(sweep.Sandbox)
old.dir = box / "sandbox"
if old.dir.exists(): old.remove()
if len(sys.argv) > 1:
    shutil.copy2(Path(sys.argv[1]).expanduser(), box / "btd6-game")
    sweep.Sandbox(box, box / "btd6-game", Path(sys.argv[2]).expanduser().resolve()).reset()
    print("ready")
"""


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
    assert mac(f"python3 {WM}/make.py {mac_exe} {mac_data}") == "ready"
    env = dict(os.environ, MM_SIDES="pc mac", MM_HOST=os.environ.get("MM_HOST", "pc"), MM_WATCH=seconds, MM_MAC_DIR=f"{WM}/sandbox", MM_MAC_EXE="./btd6-game",
               MM_CUSTOM=os.environ.get("MM_CUSTOM", "boss:Bloonarius:cash=9999999:lives=1000000"),
               MM_CAST_PC=os.environ.get("MM_CAST_PC", "Quincy:DartMonkey,NinjaMonkey"), MM_CAST_MAC=os.environ.get("MM_CAST_MAC", "Quincy:BoomerangMonkey,WizardMonkey"))
    code = subprocess.run([sys.executable, str(HERE / "menu_match.py"), str(box.dir), str(out / "match")], env=env).returncode
finally:
    box.remove()
    mac(f"python3 {WM}/make.py")
sys.exit(code)
