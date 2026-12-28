"""The clip players inside tower models (capes, scarves, hair, coats, flags: PlayableAnimatorSimple on a rig of their own), beside
each exported model: inner.json, inner_anchor.bin and inner<k>/ (export_animated.py write_inner; the runtime is anim.rs Inner).

Usage: python -I tools/assets/export_inner_clips.py <game install> [model dir ...]
Covers local_extracted/models/<Tower>[/tiers/*] and models/{subtowers,air,fans,extra}/*. A model whose installed frames are not the
prefab's own bake (clips grafted on) is named and left as it was: its inner parts then play inside the body's clips.
"""
import glob
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
GAME, ONLY = sys.argv[1], [a.replace("\\", "/").rstrip("/") for a in sys.argv[2:]]
paths = json.load(open("local_extracted/all_container_paths.json", encoding="utf-8"))
by_stem = {}
for p in paths:
    if p.endswith(".prefab"):
        by_stem.setdefault(os.path.basename(p)[:-7], []).append(p)


def find(name, tower=""):
    found = sorted(by_stem.get(name, []), key=lambda p: (f"/{tower}/" not in p, "/Monkeys/" not in p, "/Generated/" not in p, p))
    return found[0] if found else None


jobs = {}
for plan in sorted(glob.glob("local_extracted/display_plans/*.json")):
    t = os.path.splitext(os.path.basename(plan))[0]
    towers = json.load(open(plan, encoding="utf-8")).get("towers", {})
    for entry in towers.values():
        for e in [entry] + entry.get("attack_displays", []):
            jobs.setdefault(f"local_extracted/models/{t}/tiers/" + os.path.splitext(os.path.basename(e["prefab"]))[0].strip().replace(" ", "_"), e["prefab"])
    if towers.get("000"):
        jobs.setdefault(f"local_extracted/models/{t}", towers["000"]["prefab"])
    for d in sorted(glob.glob(f"local_extracted/models/{t}/tiers/*/")):
        d = d.rstrip("/\\").replace("\\", "/")
        if d not in jobs and (p := find(os.path.basename(d), t)):
            jobs[d] = p
for kind in ("subtowers", "air", "fans", "extra"):
    for d in sorted(glob.glob(f"local_extracted/models/{kind}/*/")):
        d = d.rstrip("/\\").replace("\\", "/")
        if p := find(os.path.basename(d)):
            jobs.setdefault(d, p)
jobs = {d: p for d, p in jobs.items() if os.path.exists(d + "/meta.json") and (not ONLY or d in ONLY) and p in paths}
todo = sorted(jobs.items(), key=lambda j: (paths[j[1]], j[0]))
print(len(todo), "models", flush=True)
if not todo:
    sys.exit()

# UnityPy keeps what it has read: over 300 models in one process ran out of memory. Each group gets a process of its own; one
# that fails is done again in halves.
GROUP = 80
if len(todo) > GROUP and "RRBTD6_INNER_GROUP" not in os.environ:
    groups, bad, done = [todo[i:i + GROUP] for i in range(0, len(todo), GROUP)], [], 0
    while groups:
        g = groups.pop(0)
        env = dict(os.environ, RRBTD6_INNER_GROUP=f"{done}/{len(todo)}")
        if subprocess.run([sys.executable, "-I", os.path.abspath(__file__), GAME, *[d for d, _ in g]], env=env).returncode == 0:
            done += len(g)
        elif len(g) > 1:
            groups[:0] = [g[:len(g) // 2], g[len(g) // 2:]]
        else:
            done += 1
            bad.append(g[0][0])
    print(f"inner clips: all groups done, {len(bad)} models failed {bad[:20]}", flush=True)
    sys.exit(1 if len(bad) == len(todo) else 0)
BASE, TOTAL = (int(x) for x in os.environ.get("RRBTD6_INNER_GROUP", f"0/{len(todo)}").split("/"))

os.environ["RRBTD6_ANIM_INNER"] = "1"
work = "local_extracted/inner_work"
sys.argv = [sys.argv[0], GAME, work, paths[todo[0][1]].rsplit("_", 1)[0], todo[0][1]]
import export_animated as ea  # noqa: E402  (its own arguments are read as it loads)

made, turned, other, failed, bundle = [], [], [], [], None
for i, (d, prefab) in enumerate(todo):
    stem = paths[prefab].rsplit("_", 1)[0]
    if stem != bundle:  # (one bundle at a time in memory)
        ea.em._envs.clear()
        bundle = stem
    shutil.rmtree(work, ignore_errors=True)
    ea.OUT, ea.BUNDLE, ea.PREFAB = work, stem, prefab
    ea.em.OUT = work
    ea.em.tex_cache.clear()
    try:
        ea.main()
    except MemoryError:
        raise
    except Exception as error:
        failed.append(d)
        print(f"FAIL {d}: {type(error).__name__}: {error}", flush=True)
        continue
    for old in glob.glob(d + "/inner*") + glob.glob(d + "/turns*"):
        shutil.rmtree(old) if os.path.isdir(old) else os.remove(old)
    if os.path.exists(work + "/inner.json"):
        j = json.load(open(work + "/inner.json"))
        meta = json.load(open(d + "/meta.json", encoding="utf-8"))
        frames, parts = sum(a["frames"] for a in meta.get("anims", [])), meta["parts"]
        counts = [json.load(open(f"{work}/inner{k}/meta.json"))["vertex_count"] for k in range(len(j["players"]))]
        fits = all(max(p["parts"] + [s["part"] for s in p["some"]]) < len(parts)
                   and sum(parts[x]["vcount"] for x in p["parts"]) + sum(c for s in p["some"] for _, c in s["verts"]) == n for p, n in zip(j["players"], counts))
        if frames != j["body_frames"] or not fits:
            other.append(d)
            print(f"another export: {d} ({frames} frames, the prefab {j['body_frames']}; parts {'fit' if fits else 'differ'})", flush=True)
        else:
            for new in glob.glob(work + "/inner*"):
                shutil.move(new, d + "/" + os.path.basename(new))
            made.append(d)
    # The nodes scripts turn (export_animated.py write_turns): the same check.
    if os.path.exists(work + "/turns.json"):
        j = json.load(open(work + "/turns.json"))
        meta = json.load(open(d + "/meta.json", encoding="utf-8"))
        frames = sum(a["frames"] for a in meta.get("anims", []))
        if max(frames, 1) != max(j["body_frames"], 1) or max(max(t["parts"]) for t in j["turns"]) >= len(meta["parts"]):
            other.append(d)
            print(f"another export: {d} ({frames} frames, the prefab {j['body_frames']}): its turning parts stay still", flush=True)
        else:
            for new in glob.glob(work + "/turns*"):
                shutil.move(new, d + "/" + os.path.basename(new))
            turned.append(d)
    if i % 20 == 19 or i + 1 == len(todo):
        print("@@RRBTD6_PROGRESS " + json.dumps({"done": BASE + i + 1, "total": TOTAL, "label": "Capes and hair: " + os.path.basename(d)}), flush=True)
shutil.rmtree(work, ignore_errors=True)
print(f"inner clips: {len(made)} models, turning parts: {len(turned)}, {len(other)} of another export, {len(failed)} failed", flush=True)
if failed and not made:
    sys.exit(1)
