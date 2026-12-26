"""Clone shots of a boss scenario next to the real capture (tools/mod/scenarios/visual/vis_boss_<family>.json):
python tools/mod/boss_pair.py Vortex 300 450 ... [elite] ; shots go to $TEMP/bosspair/<family>_<frame>.png.
Uses RRBTD6_BOSS (autotest, looks only); run from the repo/worktree root with BTD6.exe built."""
import json, os, subprocess, sys
fam = sys.argv[1]; frames = [a for a in sys.argv[2:] if a.isdigit()]
sc = json.load(open(os.path.join(os.path.dirname(__file__), "scenarios", "visual", f"vis_boss_{fam.lower()}.json")))
out = os.path.join(os.environ.get("TEMP", "."), "bosspair"); os.makedirs(out, exist_ok=True)
towers = sc["towers"][:1]  # (more towers ended the clone look in a Defeat screen by frame 300: not found yet)
names = [t["id"].split("-")[0] for t in towers]
env = dict(os.environ, RRBTD6_BOSS=f"{fam}:{1 if 'elite' in sys.argv else 0}", RRBTD6_ROUND=str(sc["round"]), RRBTD6_CASH="10000000",
           RRBTD6_TOWERS=",".join(names), RRBTD6_PATHS="0", RRBTD6_SPEED="1", RRBTD6_NOSELECT="1",
           RRBTD6_PLACE_AT=";".join(f"{t['x']},{-t['y']}" for t in towers), RRBTD6_MAP=sc["map"].lower())
for f in frames:
    env.update(RRBTD6_AUTOTEST=os.path.join(out, f"{fam}_{f}.png"), RRBTD6_FRAMES=f)
    subprocess.run(["./BTD6.exe"], env=env, timeout=240, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    print(env["RRBTD6_AUTOTEST"], os.path.exists(env["RRBTD6_AUTOTEST"]))
