"""What the game's effect, projectile and summon prefabs say and ours drops, ignores or replaces.

  effects_audit.py <dump.pkl of effects_dump.py> <local_extracted> <coverage.csv> <out folder>

For every display: each setting of its particle systems, sprites, meshes, trails, animators and scripts that is not at Unity's default and that
neither the exported data nor renderer/src/particles.rs follows, as (cause, object, detail, weight 0..1: the share of what the display shows that
the setting touches, by a rough size x count x alpha). Writes findings.csv (one row each), causes.txt, ranked.csv (one row per display, by weight
x how often it is seen) and check.txt: how the score sorts the displays already compared with the game by picture.
Causes named here have to go when the exporter and the renderer learn them: HANDLED says which field of ours follows the game's.
"""
import collections
import csv
import json
import math
import os
import pickle
import sys

DUMP, DATA, COVER, OUT = sys.argv[1:5]
os.makedirs(OUT, exist_ok=True)
D = pickle.load(open(DUMP, "rb"))
MAT, MESH, SHADER, CLIP = D["materials"], D["meshes"], D["shaders"], D["clips"]

# Shaders particles.rs draws as the game does without their own code: texture x tint x particle colour, by the blend.
PLAIN = {"Universal Render Pipeline/Particles/Unlit", "Legacy Shaders/Particles/Alpha Blended Premultiply", "Legacy Shaders/Particles/Alpha Blended", "Legacy Shaders/Particles/Additive",
         "Particles/Standard Unlit", "Sprites/Default", "Universal Render Pipeline/Unlit", "Mobile/Particles/Alpha Blended", "Mobile/Particles/Additive", "Universal Render Pipeline/2D/Sprite-Unlit-Default",
         "NinjaKiwi/BTD6/ParticleOneOneMinusSrcAlpha"}
MESH_PLAIN = PLAIN | {"NinjaKiwi/SimpleUnlitOutline", "NinjaKiwi/BTD6/3DMoab", "NinjaKiwi/BTD6/LitMonkey", "NinjaKiwi/BTD6/3DMoabOverlay", "NinjaKiwi/BTD6/3DMoabOutline"}
SCRIPTS = {"QualityPurge", "QualityPurgeStopAtTime", "OffsetTowardsCamera", "UnityDisplayNode", "LodGroup", "CustomRotationAnimator", "CustomRotationSimple", "CustomScaleAnimator", "CustomColorAnimator", "CustomMoveAnimator",
           "CustomFlyoverAnimator", "CustomSpriteFrameAnimator", "MonkeyAnimationController", "PlayableAnimatorSimple", "FullScreenEffectLayout", "NK_TextMeshPro", "EyesBlink", "NestedPrefab", "AnimationProperties",
           "CustomRendererToggleAnimator", "ProjectileTrailEffect", "NodeLifespan", "MapProp", "PropAnimationController", "AnimationAudio", "IncludeMeshInBake", "AnimationEventHandler"}
# What a clip may move: Transform, GameObject active, SpriteRenderer, RectTransform place.
BOUND = {1: "GameObject", 4: "Transform", 212: "SpriteRenderer", 224: "RectTransform", 95: "Animator"}


def unpack(path):
    for p in (path, path + ".zst"):
        if os.path.exists(p):
            b = open(p, "rb").read()
            if p.endswith(".zst"):
                import zstandard
                b = zstandard.ZstdDecompressor().decompressobj().decompress(b)
            return json.loads(b)
    return None


def most(c):
    """The largest value of a MinMaxCurve."""
    if not isinstance(c, dict) or "minMaxState" not in c:
        return 0.0
    m = c["minMaxState"]
    if m == 0:
        return abs(c["scalar"])
    if m == 3:
        return max(abs(c["scalar"]), abs(c.get("minScalar", 0)))
    ks = [abs(k["value"]) for k in c["maxCurve"]["m_Curve"]] + ([abs(k["value"]) for k in c["minCurve"]["m_Curve"]] if m == 2 else [])
    return abs(c["scalar"]) * max(ks, default=0)


def moves(c):
    return most(c) > 1e-5


def grad_alpha(g):
    if g["minMaxState"] in (0, 2):
        return g["maxColor"]["a"]
    m = g["maxGradient"]
    return max([m[f"key{i}"]["a"] for i in range(m.get("m_NumAlphaKeys", 2))], default=1.0)


def area(t, r, scale):
    """Roughly how much picture a system covers: size² x how many live x alpha."""
    i, e = t["InitialModule"], t["EmissionModule"]
    size = most(i["startSize"]) * (most(t["SizeModule"].get("curve", t["SizeModule"].get("x"))) if t["SizeModule"]["enabled"] else 1) * abs(scale)
    life = max(most(i["startLifetime"]), 1e-3)
    n = most(e["rateOverTime"]) * min(life, t["lengthInSec"] if not t["looping"] else life)
    for b in e.get("m_Bursts", []):
        n += most(b.get("countCurve", {}))
    n = min(max(n, 0), i.get("maxNumParticles", 1000))
    a = grad_alpha(i["startColor"]) * (grad_alpha(t["ColorModule"]["gradient"]) if t["ColorModule"]["enabled"] else 1)
    return min(size, 300.0) ** 2 * min(n, 40) * a


def chain(nodes, i):
    while i is not None:
        yield nodes[i]
        i = nodes[i]["parent"]


def ours(name):
    """The effect folders of ours that play this display's parts."""
    out = []
    for f in (name, "proj_" + name, "sub_" + name, "air_" + name):
        e = unpack(f"{DATA}/effects/{f}/effect.json")
        if e and "nodes" in e:
            out.append((f, e))
    if not out:
        for d in TIER.get(name, []):
            e = unpack(f"{DATA}/effects/{d}/effect.json") or unpack(f"{ALSO or DATA}/effects/{d}/effect.json")
            if e and "nodes" in e:
                out.append((d, e))
    return out


try:
    _sort = json.load(open(f"{DATA}/models/projectiles/sorting.json"))
except OSError:
    _sort = {}
# Flat shots whose additive sprites are drawn so already (sorting.json's fourth field of a sprite).
ADDS = {n: any(r[0] == "s" and r[4] for r in v) for n, v in _sort.items() if isinstance(v, list) and all(isinstance(r, list) for r in v)}
# What the renderer follows since this script was written (the exported fields alone don't say so).
# --before: as if it did not, to list what the fixes of 2027-01-01 were about.
BEFORE = "--before" in sys.argv
# AUDIT_MODELS: another data folder with the models, skinned effects and tiers, when only the effects were exported again.
ALSO = os.environ.get("AUDIT_MODELS")
DONE = {"sprite": set()} if BEFORE else {"sprite": {"blend"}}
TIER = collections.defaultdict(list)
for d in sorted({*os.listdir(f"{DATA}/effects"), *os.listdir(f"{ALSO or DATA}/effects")}):
    if d.startswith("tier_"):
        TIER[d.split("_", 2)[-1]].append(d)


def posed(name):
    """A skinned model we draw for this display: in the effect's own anim folder, as a shot or as a boss' extra."""
    return any(os.path.isdir(f"{r}/{d}") for r in (DATA, ALSO or DATA) for d in (f"effects/{name}/anim", f"effects/proj_{name}/anim", f"models/projectiles/{name}/anim", f"models/extra/{name}"))


def count(t):
    """About how many particles of the system live at once."""
    e = t["EmissionModule"]
    if not e["enabled"]:
        return 0
    return sum(most(b["countCurve"]) * max(1, b.get("cycleCount", 1)) for b in e.get("m_Bursts", [])) + most(e["rateOverTime"]) * most(t["InitialModule"]["startLifetime"])


def particle(n, t, r, mat, mine):
    """(cause, detail) of one particle system; `mine`: our exported node (or None)."""
    sysj, renj = (mine or {}).get("system") or {}, (mine or {}).get("renderer") or {}
    for m in ("CollisionModule", "LightsModule", "InheritVelocityModule", "TriggerModule", "LifetimeByEmitterSpeedModule"):
        if t.get(m, {}).get("enabled"):
            yield m, ""
    if not t.get("autoRandomSeed", True) and "seed" not in sysj:
        yield "fixed seed", str(t.get("randomSeed"))
    f = r.get("m_Flip", {})
    if any(f.get(k) for k in "xyz") and "flip" not in renj:
        yield "renderer flip", f"{f['x']:.2g} {f['y']:.2g} {f['z']:.2g}"
    # (1 by distance and 4 by depth change nothing where one particle lives at a time, or all stand in one place.)
    alone = t["InitialModule"]["maxNumParticles"] <= 1 or count(t) <= 1.2
    if r.get("m_SortMode") and ("sort" not in renj or r["m_SortMode"] not in (2, 3) and not alone and not BEFORE):
        yield "sort mode", str(r["m_SortMode"])
    if r.get("m_MeshDistribution") or sum(bool(r.get(k, {}).get("m_PathID")) for k in ("m_Mesh", "m_Mesh1", "m_Mesh2", "m_Mesh3")) > 1 and r["m_RenderMode"] == 4:
        yield "several particle meshes", ""
    if r.get("m_MinParticleSize", 0) > 0 and r["m_RenderMode"] not in (4, 5):
        yield "min particle size", f"{r['m_MinParticleSize']:.2g}"
    if r["m_RenderMode"] == 1 and (r.get("m_FreeformStretching") or not r.get("m_RotateWithStretchDirection", True)):
        yield "freeform stretching", ""
    i3 = t["InitialModule"]
    if r["m_RenderMode"] == 0 and r["m_RenderAlignment"] in ((0, 3) if BEFORE else (3,)) and (i3.get("rotation3D") and (moves(i3["startRotationX"]) or moves(i3["startRotationY"])) or
                                                                        t["RotationModule"]["enabled"] and t["RotationModule"].get("separateAxes") and (moves(t["RotationModule"]["x"]) or moves(t["RotationModule"]["y"]))):
        yield "billboard turned about X / Y", ""
    if t.get("ringBufferMode"):
        yield "ring buffer", ""
    if t.get("moveWithTransform") == 2:
        yield "custom simulation space", ""
    s = t["ShapeModule"]
    if s["enabled"]:
        if s["type"] in (6, 13, 14, 19, 20):
            yield "shape from a mesh or sprite", str(s["type"])
        if s["type"] in (15, 16):
            yield "box shell / edge shape", str(s["type"])
        if s.get("alignToDirection") and "align_dir" not in (sysj.get("shape") or {}):
            yield "shape aligns particles to direction", ""
        if s["type"] == 5 and any(s.get("boxThickness", {}).get(k) for k in "xyz"):
            yield "box thickness", ""
        if s.get("m_Texture", {}).get("m_PathID"):
            yield "shape texture", ""
    c = t["ClampVelocityModule"]
    if c["enabled"]:
        if c.get("separateAxis"):
            yield "speed limit per axis", ""
        if moves(c.get("drag")) and not (sysj.get("limit") or {}).get("drag_done"):
            yield "drag", f"{most(c['drag']):.3g}"
    if t["NoiseModule"]["enabled"] and t["NoiseModule"].get("remapEnabled"):
        yield "noise remap", ""
    u = t["UVModule"]
    if u["enabled"]:
        if u.get("mode") == 1:
            yield "sheet of sprites", str(len(u.get("sprites", [])))
        elif u.get("animationType") == 1 and u["tilesY"] > 1:
            yield "sheet: one row", ""
        if u.get("timeMode"):
            yield "sheet time mode", str(u["timeMode"])
    cd = t["CustomDataModule"]
    if cd["enabled"] and r.get("m_UseCustomVertexStreams") and 2 in (cd.get("mode0"), cd.get("mode1")):
        yield "custom colour data", ""
    tr = t["TrailModule"]
    if tr["enabled"]:
        if tr.get("mode") == 1:
            yield "trail ribbons between particles", ""
        if not tr.get("dieWithParticles", True):
            yield "trail outlives its particle", ""
        if tr.get("sizeAffectsLifetime"):
            yield "trail size affects lifetime", ""
        if tr.get("textureMode"):
            yield "trail texture mode", str(tr["textureMode"])
    if r["m_RenderMode"] == 5:
        return
    if mat is None:
        yield "material missing", ""
        return
    sh = mat["shader"][0]
    fx = bool(renj.get("shader_file"))
    if sh not in PLAIN and not fx:
        yield "shader not translated", str(sh)
    if sh in PLAIN and not fx:
        key = next((k for k in ("_MainTex", "_BaseMap", "_Texture") if k in mat["tex"]), None)
        tex = mat["tex"].get("_BaseMap" if sh.startswith("Universal") else "_MainTex") or (mat["tex"].get(key) if key else None)
        if tex and tex.get("st", [1, 1, 0, 0]) != [1, 1, 0, 0] and "st_done" not in renj:
            yield "texture tiling / offset", " ".join(f"{x:.3g}" for x in tex["st"])
        if tex and tex.get("filter") == 0:
            yield "point filter", ""
        k = set(mat["keywords"])
        for w in ("_FLIPBOOKBLENDING_ON", "_DISTORTION_ON", "_FADING_ON", "_SOFTPARTICLES_ON", "_ALPHATEST_ON"):
            if w in k:
                yield "material " + w, f"{mat['floats'].get('_Cutoff', '')}" if "TEST" in w else ""
        col = mat["colors"].get("_BaseColor" if sh.startswith("Universal") else "_TintColor") or [1] * 4
        x2 = 2 if sh.startswith(("Legacy", "Mobile")) else 1
        # (Followed but for a premultiplied blend; the mobile shaders and the legacy premultiplied one have no colour of their own.)
        if max(col) * x2 > 1.001 and not sh.startswith("Mobile") and not sh.endswith("Premultiply") and (BEFORE or renj.get("blend") == "premul"):
            yield "tint above 1", " ".join(f"{x * x2:.3g}" for x in col)
    if mine is not None and renj.get("material") is None:
        yield "our material missing", str(mat["name"])


def differs(t, r, mine):
    """Values our exported copy has otherwise than the game (an old export)."""
    s, i = mine.get("system"), t["InitialModule"]
    if s is None:
        return
    def near(a, b):
        return abs(a - b) <= 1e-4 * max(1, abs(a), abs(b))
    for what, a, b in (("duration", s["duration"], t["lengthInSec"]), ("looping", s["looping"], bool(t["looping"])), ("prewarm", s["prewarm"], bool(t["prewarm"])), ("speed", s["speed"], t["simulationSpeed"]),
                       ("space", s["space"], t["moveWithTransform"]), ("scaling", s["scaling"], t["scalingMode"]), ("max", s["init"]["max"], i["maxNumParticles"]), ("awake", s.get("awake", True), bool(t["playOnAwake"])),
                       ("unscaled", s.get("unscaled", False), bool(t.get("useUnscaledTime")))):
        if not near(float(a), float(b)):
            yield what, f"{a} game {b}"
    for what, a, b in (("lifetime", s["init"]["lifetime"], i["startLifetime"]), ("size", s["init"]["size"], i["startSize"]), ("speed0", s["init"]["speed"], i["startSpeed"])):
        if a["m"] != b["minMaxState"] or not near(a["s"], b["scalar"]):
            yield what, f"{a['s']} game {b['scalar']}"
    for key, mod in (("shape", "ShapeModule"), ("size", "SizeModule"), ("color", "ColorModule"), ("rotation", "RotationModule"), ("velocity", "VelocityModule"), ("force", "ForceModule"), ("limit", "ClampVelocityModule"),
                     ("sheet", "UVModule"), ("noise", "NoiseModule"), ("trail", "TrailModule"), ("emission", "EmissionModule"), ("size_speed", "SizeBySpeedModule"), ("rot_speed", "RotationBySpeedModule"), ("color_speed", "ColorBySpeedModule")):
        if bool(t[mod]["enabled"]) != bool(s.get(key)):
            yield key, f"{bool(s.get(key))} game {bool(t[mod]['enabled'])}"
    q = mine.get("renderer") or {}
    if q:
        for what, k, d in (("mode", "m_RenderMode", 0), ("align", "m_RenderAlignment", 0), ("order", "m_SortingOrder", 0), ("max_size", "m_MaxParticleSize", .5), ("fudge", "m_SortingFudge", 0), ("enabled", "m_Enabled", 1)):
            if not near(float(q.get(what, d)), float(r.get(k, d))):
                yield what, f"{q.get(what)} game {r.get(k)}"


findings = []
totals = {}
for name, d in D["displays"].items():
    nodes = d["nodes"]
    have = ours(name)
    bypath, met = collections.defaultdict(list), collections.Counter()
    for f, e in have:
        ps = []
        for x in e["nodes"]:
            ps.append((ps[x["parent"]] + "/" if x.get("parent") is not None else "") + x["name"])
            bypath[(f, ps[-1])].append(x)
    parts, total = [], 0.0
    clipped = {c[3].get("clip") for n in nodes for c in n["comps"] if c[0] == "Animator"}
    switches = any(c and any(b and any(x[0] == 1 for x in b["bind"]) for b in c["clips"]) for c in (CLIP.get(k) for k in clipped))
    for i, n in enumerate(nodes):
        on = all(x["active"] for x in chain(nodes[:], i) if x["parent"] is not None)
        scale = math.prod(x["scale"][0] for x in chain(nodes, i) if x["parent"] is not None)
        cs = {c[0]: c for c in n["comps"]}
        # (Objects of one name under one parent: in their order.)
        k = met[n["path"]]
        met[n["path"]] += 1
        mine = next((bypath[(f, n["path"])][k] for f, _ in have if len(bypath[(f, n["path"])]) > k), None)
        say = lambda cause, detail, w: parts.append((cause, n["path"].split("/", 1)[-1], detail, w if on else w * (0.3 if switches else 0.0)))
        if "ParticleSystem" in cs and "ParticleSystemRenderer" in cs:
            t, r = cs["ParticleSystem"][2], cs["ParticleSystemRenderer"][2]
            ms = cs["ParticleSystemRenderer"][3].get("materials") or []
            if r["m_Enabled"] and t["EmissionModule"]["enabled"] and (r["m_RenderMode"] != 5 or t["TrailModule"]["enabled"]):
                w = area(t, r, scale)
                total += w if on else 0
                got = []
                if mine is None or not mine.get("system"):
                    got.append(("system not exported", "") if have else ("no effect of ours", ""))
                got += list(particle(n, t, r, MAT.get(ms[0]) if ms else None, mine))
                if mine and mine.get("system"):
                    got += [("old export: " + a, b) for a, b in differs(t, r, mine)]
                for a, b in got:
                    say(a, b, w)
        box = lambda: 400.0 * abs(scale) ** 2
        for ty in ("SpriteRenderer", "MeshRenderer", "SkinnedMeshRenderer", "TrailRenderer", "LineRenderer"):
            if ty not in cs or not cs[ty][2].get("m_Enabled", 1):
                continue
            t, x = cs[ty][2], cs[ty][3]
            mats = [MAT.get(m) for m in x.get("materials") or []]
            w = box()
            if any(c[1].startswith("NK_TextMeshPro") for c in n["comps"]):
                continue  # (a text draws itself)
            if ty == "SpriteRenderer":
                if not x.get("sprite"):
                    continue
                w *= t["m_Color"]["a"]
                total += w if on else 0
                m = mats[0] if mats else None
                if m and m["shader"][0] not in ("Sprites/Default", "Universal Render Pipeline/2D/Sprite-Unlit-Default", "NinjaKiwi/BTD6/Shadow") and "blend" not in DONE["sprite"] and not ADDS.get(name):
                    say("sprite drawn without its shader", f"{m['shader'][0]} {m['floats'].get('_DstBlend')}", w)
                if t.get("m_MaskInteraction"):
                    say("sprite mask", "", w)
            elif ty == "LineRenderer":
                say("LineRenderer", "", w)
            elif ty == "TrailRenderer":
                if t["m_Parameters"].get("textureMode") and "done" not in ((mine or {}).get("line") or {}):
                    say("trail line texture mode", str(t["m_Parameters"]["textureMode"]), w)
                if mine is not None and not mine.get("line") and t.get("m_Emitting", True) and t.get("m_Time", 0) > 0 and have:
                    say("trail line not exported", "", w)
            else:
                total += w if on else 0
                key = x.get("mesh") if ty == "SkinnedMeshRenderer" else (cs.get("MeshFilter") or [0, 0, 0, {}])[3].get("mesh")
                me = MESH.get(key)
                mp = (mine or {}).get("mesh_part")
                if have and any(f == name for f, _ in have):
                    if ty == "SkinnedMeshRenderer":
                        if not posed(name):
                            say("skinned mesh in an effect", "", w)
                    elif mp is None and not any(os.path.isdir(f"{r}/models/projectiles/{name.removeprefix('proj_')}") for r in (DATA, ALSO or DATA)):  # (a shot's meshes are its model)
                        say("mesh not exported", "", w)
                    elif mp and mats and mats[0]:
                        sh = mats[0]["shader"][0]
                        if sh not in MESH_PLAIN and not mp.get("shader_file"):
                            say("mesh shader not translated", str(sh), w)
                        elif not mp.get("shader_file") and (mats[0]["floats"].get("_Surface") == 1 or mats[0]["queue"] >= 2900) and "see" not in mp:
                            say("see-through mesh drawn solid", str(sh), w)
                        if me and len(me["sub"]) > 1:
                            say("mesh: only its first part", str(len(me["sub"])), w)
        for c in n["comps"]:
            if c[0] == "MonoBehaviour" and c[2].get("m_Enabled", 1) and c[1] not in SCRIPTS:
                say("script " + c[1], "", box())
            if c[0] == "Animator" and c[2].get("m_Enabled", 1) and CLIP.get(c[3].get("clip")) and have and any(f == name for f, _ in have):
                k = CLIP[c[3]["clip"]]
                odd = sorted({(b[0], b[1]) for q in k["clips"] if q for b in q["bind"] if b[0] not in BOUND})
                if odd:
                    say("clip moves what we don't", str(odd[:4]), box())
                if len(k["layers"]) > 1:
                    say("animator layers", str(len(k["layers"])), box())
    totals[name] = total
    for cause, obj, detail, w in parts:
        findings.append((name, cause, obj, detail, min(1.0, w / total) if total > 0 else 0.0))

# How much a cause shows where it applies: 1 a wrong picture, 0.1 random particles otherwise placed.
WEIGH = {"fixed seed": 0.15, "sort mode": 0.15, "trail outlives its particle": 0.3, "trail texture mode": 0.3, "trail line texture mode": 0.2, "freeform stretching": 0.5, "renderer flip": 0.5, "box shell / edge shape": 0.4,
         "billboard turned about X / Y": 0.5, "shape aligns particles to direction": 0.7, "tint above 1": 0.5, "trail size affects lifetime": 0.2, "drag": 0.4, "point filter": 0.1}
rows = list(csv.DictReader(open(COVER, encoding="utf-8")))
cover = collections.defaultdict(list)
for r in rows:
    if r["group"] in ("projectile/hit effect", "sub-tower or summon", "paragon"):
        cover[r["name"].split(": ")[-1]].append(r)
score = collections.defaultdict(dict)
for name, cause, obj, detail, w in findings:
    s = w * WEIGH.get(cause, 1.0)
    score[name][cause] = max(score[name].get(cause, 0), s)
bycause = collections.defaultdict(dict)
for n, cs in score.items():
    for c, s in cs.items():
        bycause[c][n] = s
with open(f"{OUT}/findings.csv", "w", newline="", encoding="utf-8") as f:
    w = csv.writer(f)
    w.writerow(["name", "cause", "object", "detail", "share"])
    w.writerows([(a, b, c, d, f"{e:.3f}") for a, b, c, d, e in sorted(findings)])
open_ = lambda n: any(r["compared"] == "no" for r in cover.get(n, []))
with open(f"{OUT}/causes.txt", "w", encoding="utf-8") as f:
    for c, ns in sorted(bycause.items(), key=lambda x: -sum(x[1].values())):
        f.write(f"{sum(ns.values()):7.1f}  {len(ns):4} displays, {sum(map(open_, ns)):4} not compared  {c}: {', '.join(sorted(ns, key=lambda n: -ns[n])[:5])}\n")


def seen(n):
    """How often a player meets it: the coverage's priority and how many tiers name it."""
    rs = cover.get(n) or []
    p = min((int(r["priority"]) for r in rs), default=3)
    k = max((int(r["source"].split("named by ")[1].split()[0]) if "named by " in r["source"] else 1 for r in rs), default=1)
    return {1: 3.0, 2: 1.0}.get(p, 0.5) * (1 + math.log2(k))


total_of = {n: 1 - math.prod(1 - min(s, 1) for s in cs.values()) for n, cs in score.items()}
with open(f"{OUT}/ranked.csv", "w", newline="", encoding="utf-8") as f:
    w = csv.writer(f)
    w.writerow(["name", "rank", "score", "seen", "compared", "causes"])
    for n in sorted(D["displays"], key=lambda n: -total_of.get(n, 0) * seen(n)):
        w.writerow([n, f"{total_of.get(n, 0) * seen(n):.3f}", f"{total_of.get(n, 0):.3f}", f"{seen(n):.2f}", "no" if open_(n) else "yes" if n in cover else "-", "; ".join(f"{c} {s:.2f}" for c, s in sorted(score.get(n, {}).items(), key=lambda x: -x[1]) if s >= 0.005)])
good, bad = [], []
for n, rs in cover.items():
    p = [float(r["percent_clearly_different"]) for r in rs if r["percent_clearly_different"] and r["compared"] == "yes"]
    if p and n in D["displays"]:
        (good if min(p) <= 0.5 else bad).append((n, min(p)))
with open(f"{OUT}/check.txt", "w", encoding="utf-8") as f:
    for cut in (0.05, 0.2, 0.5):
        f.write(f"score over {cut}: {sum(total_of.get(n, 0) > cut for n, _ in bad)} of {len(bad)} over 0.5 %, {sum(total_of.get(n, 0) > cut for n, _ in good)} of {len(good)} within\n")
    for n, p in sorted(bad, key=lambda x: -x[1]):
        f.write(f"{p:6.2f} {total_of.get(n, 0):.2f} {n}: {'; '.join(c for c, s in sorted(score.get(n, {}).items(), key=lambda x: -x[1]) if s > 0.02)}\n")
print(open(f"{OUT}/check.txt").read()[:400])
