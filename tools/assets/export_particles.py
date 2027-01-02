"""Export Unity particle-system prefabs (Shuriken) for the renderer's particle player.

Usage: tools/.venv/Scripts/python.exe tools/assets/export_particles.py <game install> <out dir> <prefab path>...
       ... <out dir> scene:<map key>    every ambient particle effect placed in that map's scene:
       one effect per top-level particle object (map_<key>_<n>), and <out dir>/map_<key>.json
       listing them with their world positions.

Writes <out dir>/<prefab name>/effect.json and the particle textures (tex/<name>.png). Each
GameObject with a ParticleSystem becomes one "system": its transform relative to the prefab
root, and the modules the renderer simulates (src/particles.rs), in compact form:

  curve    {"m": minMaxState, "s": scalar, "lo": minScalar, "c": maxCurve keys, "c0": minCurve keys}
           keys = [[time, value, inSlope, outSlope], ...]; states: 0 const, 1 curve,
           2 random between two curves, 3 random between two constants.
  gradient {"m": minMaxState, "c": maxColor, "c0": minColor, "g": maxGradient, "g0": minGradient}
           gradients = {"c": [[t, r, g, b], ...], "a": [[t, a], ...], "fixed": bool}

Modules not simulated (noise, trails, collision, sub-emitters, lights...) are listed under
"unsupported" so stand-ins are visible. Proprietary data: local use only.
"""
import functools
import gc
import glob
import json
import math
import os
import re
import sys

import UnityPy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from animator_switches import animated_roots  # noqa: E402

GAME, OUT, *PREFABS = sys.argv[1:]
AA = os.path.join(GAME, "BloonsTD6_Data", "StreamingAssets", "aa", "StandaloneWindows64", "Full")
# Some bundles ship only in the Half folder (asset_library_assets_all: map editor props, Adora's
# YellowSolarSpark); the game loads those from there.
AA_HALF = os.path.join(os.path.dirname(AA), "Half")


def bpath(b):
    """The installed file of bundle `b`: Full, else Half."""
    f = os.path.join(AA, b)
    return f if os.path.exists(f) or not os.path.exists(os.path.join(AA_HALF, b)) else os.path.join(AA_HALF, b)
ROOT = os.path.dirname(os.path.abspath(__file__))
import case_names
INDEX = json.load(open(os.path.join(ROOT, "..", "..", "local_extracted", "all_container_paths.json")))
_CAB_PATH = os.path.join(ROOT, "..", "..", "local_extracted", "cab_index.json")
CABS = json.load(open(_CAB_PATH)) if os.path.exists(_CAB_PATH) else {}

SIMULATED = {"InitialModule", "CustomDataModule", "EmissionModule", "ShapeModule", "SizeModule", "ColorModule", "RotationModule",
             "VelocityModule", "ForceModule", "ClampVelocityModule", "UVModule", "SubModule", "NoiseModule",
             "SizeBySpeedModule", "RotationBySpeedModule", "ColorBySpeedModule", "TrailModule",
             # (ExternalForcesModule: moved only by ParticleSystemForceFields / WindZones, and the
             # scenes that use it place none: the same as ignoring it.)
             "ExternalForcesModule"}


def keys(c):
    return [[k["time"], k["value"], k["inSlope"], k["outSlope"]] for k in c.get("m_Curve", [])]


def curve(v):
    return {"m": v["minMaxState"], "s": v["scalar"], "lo": v.get("minScalar", 0.0), "c": keys(v["maxCurve"]),
            "c0": keys(v["minCurve"])}


def grad(g):
    nc, na = g.get("m_NumColorKeys", 2), g.get("m_NumAlphaKeys", 2)
    cols = [[g[f"ctime{i}"] / 65535, g[f"key{i}"]["r"], g[f"key{i}"]["g"], g[f"key{i}"]["b"]] for i in range(nc)]
    alph = [[g[f"atime{i}"] / 65535, g[f"key{i}"]["a"]] for i in range(na)]
    return {"c": cols, "a": alph, "fixed": g.get("m_Mode", 0) == 1}


def color(v):
    rgba = lambda c: [c["r"], c["g"], c["b"], c["a"]]
    return {"m": v["minMaxState"], "c": rgba(v["maxColor"]), "c0": rgba(v["minColor"]),
            "g": grad(v["maxGradient"]), "g0": grad(v["minGradient"])}


def vec(v):
    return [v["x"], v["y"], v["z"]]


def finite(o):
    """JSON-safe copy: infinities become +-3e38 and NaN 0 (strict JSON readers reject them)."""
    if isinstance(o, float):
        return 0.0 if o != o else (3e38 if o == float("inf") else (-3e38 if o == float("-inf") else o))
    if isinstance(o, dict):
        return {k: finite(v) for k, v in o.items()}
    if isinstance(o, (list, tuple)):
        return [finite(v) for v in o]
    return o


def write_effect_json(value, path):
    """effect.json without indentation: the effects folder is compacted (compact_json.py, whitespace
    only) before setup ends, so the result is the same, and only an unindented dump uses json's C
    encoder (the sampled curves made the indented one most of a tower's export). finite() only
    when a value needs it."""
    try:
        text = _dumps_with_shared_samples(value)
    except ValueError:
        text = json.dumps(finite(value))
    path = os.fspath(path)  # (some exporters pass a Path)
    # (Whole or not at all: later steps and runs skip an effect that has its effect.json.)
    with open(path + ".pending", "w") as f:
        f.write(text)
    os.replace(path + ".pending", path)


_SAMPLES_JSON = {}  # id(sample list) -> (that list, its JSON): kept alive, so ids aren't reused
_SAMPLE_MARK = re.compile(r'"\\u0000rrbtd6-samples-(\d+)\\u0000"')


def _dumps_with_shared_samples(value):
    """json.dumps(value, allow_nan=False), each Animator track's samples (lists _clip_samples shares
    across effects) encoded once per process and spliced in: the same text, as a list's JSON is the
    same on its own as inside a larger dump (no indentation)."""
    texts = []

    def shared(tracks):
        out = []
        for t in tracks:
            lst = t.get("samples") if isinstance(t, dict) else None
            if not isinstance(lst, list):
                out.append(t)
                continue
            memo = _SAMPLES_JSON.get(id(lst))
            if memo is None or memo[0] is not lst:
                memo = _SAMPLES_JSON[id(lst)] = (lst, json.dumps(lst, allow_nan=False))
            texts.append(memo[1])
            out.append(dict(t, samples=f"\x00rrbtd6-samples-{len(texts) - 1}\x00"))
        return out

    nodes = value.get("nodes") if isinstance(value, dict) else None
    if not isinstance(nodes, list) or not any(isinstance(n, dict) and isinstance(n.get("clip"), dict) for n in nodes):
        return json.dumps(value, allow_nan=False)
    copy = []
    for n in nodes:
        clip = n.get("clip") if isinstance(n, dict) else None
        if isinstance(clip, dict):
            clip = dict(clip)
            if isinstance(clip.get("tracks"), list):
                clip["tracks"] = shared(clip["tracks"])
            if isinstance(clip.get("states"), list):
                clip["states"] = [dict(s, tracks=shared(s["tracks"])) if isinstance(s, dict) and isinstance(s.get("tracks"), list) else s
                                  for s in clip["states"]]
            n = dict(n, clip=clip)
        copy.append(n)
    text = json.dumps(dict(value, nodes=copy), allow_nan=False)
    return _SAMPLE_MARK.sub(lambda m: texts[int(m.group(1))], text)


def quat(q):
    return [q["x"], q["y"], q["z"], q["w"]]


def system(ps, out_tex, env):
    t = ps.read_typetree()
    s = {"duration": t["lengthInSec"], "looping": bool(t["looping"]), "prewarm": bool(t["prewarm"]),
         "delay": curve(t["startDelay"]), "speed": t.get("simulationSpeed", 1.0),
         "space": t.get("moveWithTransform", 0), "scaling": t.get("scalingMode", 1)}
    if not t.get("playOnAwake", True):
        s["awake"] = False
    if t.get("useUnscaledTime"):
        s["unscaled"] = True
    # A system without "auto random seed" makes the same particles each time it plays (234 displays: the placement puff's eight
    # clouds have the sizes its seed gives in every picture).
    if not t.get("autoRandomSeed", True):
        s["seed"] = t.get("randomSeed", 0) & 0xffffffff
    im = t["InitialModule"]
    s["init"] = {"lifetime": curve(im["startLifetime"]), "speed": curve(im["startSpeed"]),
                 "color": color(im["startColor"]), "size": curve(im["startSize"]),
                 "size3d": bool(im.get("size3D")), "size_y": curve(im["startSizeY"]), "size_z": curve(im["startSizeZ"]),
                 "rotation": curve(im["startRotation"]), "rotation3d": bool(im.get("rotation3D")),
                 "rotation_x": curve(im["startRotationX"]), "rotation_y": curve(im["startRotationY"]),
                 "flip": im.get("randomizeRotationDirection", 0.0),
                 "gravity": curve(im["gravityModifier"]) if isinstance(im.get("gravityModifier"), dict) else
                 {"m": 0, "s": im.get("gravityModifier", 0.0), "lo": 0, "c": [], "c0": []},
                 "max": im.get("maxNumParticles", 1000)}
    em = t["EmissionModule"]
    if em["enabled"]:
        s["emission"] = {"rate": curve(em["rateOverTime"]), "rate_dist": curve(em["rateOverDistance"]),
                         "bursts": [{"time": b["time"], "count": curve(b["countCurve"]) if "countCurve" in b else
                                     {"m": 3, "s": b["maxCount"], "lo": b["minCount"], "c": [], "c0": []},
                                     "cycles": b.get("cycleCount", 1), "interval": b.get("repeatInterval", 0.01),
                                     "probability": b.get("probability", 1.0)} for b in em.get("m_Bursts", [])]}
    sh = t["ShapeModule"]
    if sh["enabled"]:
        s["shape"] = {"type": sh["type"], "angle": sh.get("angle", 0.0), "length": sh.get("length", 5.0),
                      "radius": sh["radius"]["value"] if isinstance(sh.get("radius"), dict) else sh.get("radius", 1.0),
                      "thickness": sh.get("radiusThickness", 1.0),
                      "arc": sh["arc"]["value"] if isinstance(sh.get("arc"), dict) else 360.0,
                      # Where round the arc: 0 random, 1 loop, 2 ping-pong (turns a second), 3 a burst spread evenly; spread: in steps.
                      "arc_mode": sh["arc"].get("mode", 0) if isinstance(sh.get("arc"), dict) else 0,
                      "arc_spread": sh["arc"].get("spread", 0.0) if isinstance(sh.get("arc"), dict) else 0.0,
                      "arc_speed": curve(sh["arc"]["speed"]) if isinstance(sh.get("arc"), dict) and "speed" in sh["arc"] else None,
                      "box": vec(sh.get("m_Scale", {"x": 1, "y": 1, "z": 1})),
                      "pos": vec(sh.get("m_Position", {"x": 0, "y": 0, "z": 0})),
                      "rot": vec(sh.get("m_Rotation", {"x": 0, "y": 0, "z": 0})),
                      "random_dir": sh.get("randomDirectionAmount", 0.0),
                      "spherize": sh.get("sphericalDirectionAmount", 0.0),
                      "jitter": sh.get("randomPositionAmount", 0.0)}
        if sh["type"] == 12 and isinstance(sh.get("radius"), dict):
            # (An edge has no arc: its places go by the radius' own mode. Sulfur Springs' waterfalls keep an unused arc mode 3, which put all their steam at one end.)
            s["shape"].update(arc_mode=sh["radius"].get("mode", 0), arc_spread=sh["radius"].get("spread", 0.0),
                              arc_speed=curve(sh["radius"]["speed"]) if "speed" in sh["radius"] else None)
        if sh["type"] == 17:
            s["shape"]["donut"] = sh["donutRadius"]
    for name, key in (("SizeModule", "size"), ("RotationModule", "rotation")):
        m = t[name]
        if m["enabled"]:
            s[key] = {"x": curve(m.get("x", m.get("curve"))), "y": curve(m["y"]) if "y" in m else None,
                      "z": curve(m["z"] if "z" in m else m["curve"]), "separate": bool(m.get("separateAxes"))}
    if t["ColorModule"]["enabled"]:
        s["color"] = color(t["ColorModule"]["gradient"])
    for name, key in (("VelocityModule", "velocity"), ("ForceModule", "force")):
        m = t[name]
        if m["enabled"]:
            s[key] = {"x": curve(m["x"]), "y": curve(m["y"]), "z": curve(m["z"]), "world": bool(m.get("inWorldSpace")),
                      **({"per_frame": True} if m.get("randomizePerFrame") else {}),
                      "orbital": [curve(m[k]) for k in ("orbitalX", "orbitalY", "orbitalZ")] if "orbitalX" in m else None,
                      "radial": curve(m["radial"]) if "radial" in m else None,
                      "speed_mod": curve(m["speedModifier"]) if "speedModifier" in m else None,
                      "offset": [curve(m[k]) for k in ("orbitalOffsetX", "orbitalOffsetY", "orbitalOffsetZ")] if "orbitalOffsetX" in m else None}
    cv = t["ClampVelocityModule"]
    if cv["enabled"]:
        s["limit"] = {"speed": curve(cv["magnitude"]), "dampen": cv.get("dampen", 1.0), "drag": curve(cv["drag"]) if "drag" in cv else None}
    # TrailModule (particle mode): a ribbon behind each particle (ratio of them), its points
    # lasting lifetime x the particle's lifetime, minVertexDistance apart, widthOverTrail /
    # colorOverTrail along it, colorOverLifetime over the particle's life; the renderer's second
    # material draws it (renderer `trail`).
    tm = t.get("TrailModule", {})
    if tm.get("enabled"):
        s["trail"] = {"mode": tm.get("mode", 0), "ratio": tm.get("ratio", 1.0), "lifetime": curve(tm["lifetime"]) if "lifetime" in tm else None,
                      "min_dist": tm.get("minVertexDistance", 0.2), "world": bool(tm.get("worldSpace")),
                      "size_width": bool(tm.get("sizeAffectsWidth", True)), "size_life": bool(tm.get("sizeAffectsLifetime")),
                      "inherit_color": bool(tm.get("inheritParticleColor", True)),
                      "color_life": color(tm["colorOverLifetime"]) if "colorOverLifetime" in tm else None,
                      "width": curve(tm["widthOverTrail"]) if "widthOverTrail" in tm else None,
                      "color_trail": color(tm["colorOverTrail"]) if "colorOverTrail" in tm else None,
                      "texture_mode": tm.get("textureMode", 0)}
    # Size / Rotation / Color by Speed: the curve (gradient) at the particle's speed placed in
    # `range` (min, max), clamped.
    for name, key in (("SizeBySpeedModule", "size_speed"), ("RotationBySpeedModule", "rot_speed")):
        m = t.get(name, {})
        if m.get("enabled"):
            rg = m.get("range", {"x": 0.0, "y": 1.0})
            s[key] = {"x": curve(m.get("x", m.get("curve"))), "y": curve(m["y"]) if "y" in m else None,
                      "z": curve(m["z"] if "z" in m else m.get("curve", m.get("x"))), "separate": bool(m.get("separateAxes")),
                      "range": [rg.get("x", 0.0), rg.get("y", 1.0)]}
    cs = t.get("ColorBySpeedModule", {})
    if cs.get("enabled"):
        rg = cs.get("range", {"x": 0.0, "y": 1.0})
        s["color_speed"] = {"color": color(cs["gradient"]), "range": [rg.get("x", 0.0), rg.get("y", 1.0)]}
    # NoiseModule: turbulence on the particles' positions (strength per axis, frequency, damping
    # (strength / frequency), octaves, scrollSpeed, positionAmount; quality 0 low (1D), 1 medium (2D), 2 high (3D);
    # rotationAmount in degrees a second, sizeAmount). particles.rs has the engine's own curl noise.
    nm = t.get("NoiseModule", {})
    if nm.get("enabled"):
        st = nm.get("strength", nm.get("strengthX"))
        s["noise"] = {"strength": [curve(st), curve(nm.get("strengthY", st)), curve(nm.get("strengthZ", st))],
                      "separate": bool(nm.get("separateAxes")), "frequency": nm.get("frequency", 0.5),
                      "damping": bool(nm.get("damping", True)), "octaves": int(nm.get("octaves", 1) or 1),
                      "oct_mult": nm.get("octaveMultiplier", 0.5), "oct_scale": nm.get("octaveScale", 2.0),
                      "scroll": curve(nm["scrollSpeed"]) if "scrollSpeed" in nm else None,
                      "amount": curve(nm["positionAmount"]) if "positionAmount" in nm else None,
                      "quality": int(nm.get("quality", 2)), "remap": bool(nm.get("remapEnabled")),
                      **{k: curve(nm[f]) for k, f in (("rot_amount", "rotationAmount"), ("size_amount", "sizeAmount"))
                         if nm.get(f) and any(nm[f].get(q) for q in ("scalar", "minScalar"))}}
    uv = t["UVModule"]
    if uv["enabled"]:
        s["sheet"] = {"x": uv["tilesX"], "y": uv["tilesY"], "frame": curve(uv["frameOverTime"]),
                      "start": curve(uv["startFrame"]), "cycles": uv.get("cycles", 1.0), "row_mode": uv.get("rowMode", 0),
                      "anim": uv.get("animationType", 0), "row": uv.get("rowIndex", 0)}
    # CustomDataModule: per-particle data for the shader (Custom1 / Custom2 vertex streams), as
    # [mode (0 off, 1 vector, 2 colour), [x, y, z, w] curves over the particle's life].
    cd = t.get("CustomDataModule", {})
    if cd.get("enabled"):
        s["custom"] = [[cd.get(f"mode{i}", 0), [curve(cd[f"vector{i}_{k}"]) for k in range(4)]] for i in (0, 1)]
    # SubModule: sub-emitters (the ParticleSystem's path id, resolved to a node by export_root),
    # type 0 Birth / 1 Collision / 2 Death / 3 Trigger / 4 Manual, the inherited properties
    # (1 colour, 2 size, 4 rotation, 8 lifetime, 16 duration) and the emit probability.
    sm = t.get("SubModule", {})
    if sm.get("enabled"):
        s["sub"] = [{"emitter": e["emitter"]["m_PathID"], "type": e.get("type", 0), "props": e.get("properties", 0),
                     "prob": e.get("emitProbability", 1.0)} for e in sm.get("subEmitters", []) if e.get("emitter", {}).get("m_PathID")]
    s["unsupported"] = sorted(k for k, v in t.items() if k.endswith("Module") and isinstance(v, dict)
                              and v.get("enabled") and k not in SIMULATED)
    return s


# Particle materials drawn with the game's own shader translated to GLSL (dxbc_glsl.py, fx.rs):
# shader-graph effects with no plain texture to stand in for them (the Wizard's fire: Fireball,
# Wall of Fire, Dragon's Breath, the Phoenix's fireballs).
# (ParticleGlow: colour = tex^_pow x _Tint x (vertex colour x _Glow x 2), clamped at the end, blend SrcAlpha One: drawn with the game's own
# fragment code, since a per-vertex byte colour can't carry a factor above 1.)
# (Lightning, Inferno, Puke, MatrixRune, FireballCore: no texture property the particle material reads, so without their own
# shader those particles drew nothing: the Skywarden explosion's arcs, picture vis_look_t3_17_155.)
# (Dissolve_Particle_*: _Dissolve's noise against the particle's alpha cuts clouds with hard edges in two colours: DanD's
# transformation, the Druid Paragon's cyclones; a plain texture was a soft haze.)
TRANSLATED = {"Shader Graphs/Dissolve_Particle_Alpha", "Shader Graphs/Dissolve_Particle_Additive", "Shader Graphs/Molotov", "Shader Graphs/ParticleGlow", "Shader Graphs/BeamLightMesh", "Shader Graphs/BeamLight", "Lightning", "Inferno",
              "Shader Graphs/Puke", "NinjaKiwi/BTD6/MatrixRune", "Shader Graphs/FireballCore", "NinjaKiwi/BTD6/GodRay",
              # These cut their shape out of the texture's channels between two levels (_AlphaMin.._AlphaMax): drawn as a plain
              # texture the quad's faint alpha showed as a hard-edged box (Gwendolin's Firestorm).
              "NinjaKiwi/BTD6/FireStorm", "BTD6/CartoonAddictive", "NinjaKiwi/BTD6/CartoonParticle",
              "NinjaKiwi/BTD6/ParticleAlphaNoZTest", "NinjaKiwi/BTD6/VFX/Butterfly",
              # 2 x _TintColor x particle colour x texture, times the particle's alpha once more.
              "Shader Graphs/LegacyAlphaBlendedParticles",
              # Meshes inside effects: Ray of Doom's arcs, the Magus Perfectus' wings, Etienne's beam, the energy net.
              "DartlingLightning", "Shader Graphs/WindBoost", "Unlit/DroneLight", "NinjaKiwi/BTD6/Gradient_3Color",
              "Shader Graphs/ScrollingCutOut", "NinjaKiwi/BTD6/Pool",
              # Joan of Arc's Balls of Light: a grey texture, the red is the shader's.
              "NinjaKiwi/BTD6/SpikyBall", "NinjaKiwi/BTD6/Explosion",
              # The texture alone, no colour and no fade: Bloonarius' roar (its material's colour has alpha 0: it drew nothing), and
              # Blastapopoulos' and Dreadbloon's flying rocks and dirt.
              "NinjaKiwi/BTD6/UnlitWithDiffuseTransparent", "NinjaKiwi/BTD6/UnlitWithDiffuse",
              # The ghost bloons over Lych's graveyard (the boss screen's scene).
              "NinjaKiwi/BTD6/Ghost",
              # The rocks Dreadbloon's drill throws up there.
              "TwoTextureLerp",
              # Meshes with no plain texture, which drew nothing: ripples on water and chocolate, the portal's swirl.
              "Shader Graphs/WaterRipples", "Shader Graphs/Swirl"}
# (RRBTD6_SHADERS: another folder for the translated shaders, for a test export that must not touch the game data.)
SHADERS = os.environ.get("RRBTD6_SHADERS") or os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "local_extracted", "shaders")


# A caller's lookup of a PPtr into a bundle not loaded here (export_home_event_fx.py: the home
# scene's FireworksFX bursts take their GlowerStar material from another bundle), or None.
EXTERNAL_RESOLVE = None


def _pptr(af, pp):
    """The object a PPtr names, in `af` or in a loaded external file."""
    if not pp or not pp.get("m_PathID"):
        return None
    if pp["m_FileID"] == 0:
        return af.objects.get(pp["m_PathID"])
    ext = af.externals[pp["m_FileID"] - 1].path.lower().rsplit("/", 1)[-1]
    for sf in _files_named(af.environment, ext, loose=True):
        o = sf.objects.get(pp["m_PathID"])
        if o is not None:
            return o
    return None


_named_files = {}


def _files_named(env, name, loose=False):
    """The environment's serialized files called `name` (lowercase), in its own order (loose: also
    files loaded on their own, by base name, as the material lookup reads them; every lookup of an
    external file is loose: a big bundle loads from its cached CAB files, which are such files, and
    since 58.0 a material in asset_references takes its texture from asset_library's). Scanning every
    loaded file per lookup took 2/3 of a map's effects job (scene:encrypted: 89M lower() calls);
    the index is rebuilt only when more files have been loaded. A serialized file loaded on its
    own lists its objects as its files (UnityPy's SerializedFile.files), and an ObjectReader
    answers hasattr(..., "objects"): they'd be indexed under their path ids, the numbers no file
    name is; they're left out (733k of them in an effects job's asset_references, scanned at
    every rebuild), and a name made of digits is looked up the full way."""
    from UnityPy.files import ObjectReader
    signature = tuple((id(f), len(getattr(f, "files", None) or ())) for f in env.files.values())
    cached = _named_files.get((id(env), loose))
    if cached is None or cached[0] is not env or cached[1] != signature:
        index = {}
        for key, f in env.files.items():
            if loose and hasattr(f, "objects"):
                subs = {os.path.basename(str(key)): f}
            elif loose:
                subs = getattr(f, "files", None) or {}
            else:
                subs = getattr(f, "files", {})
            if subs and isinstance(next(iter(subs.values())), ObjectReader) and all(isinstance(sf, ObjectReader) for sf in subs.values()):
                continue  # (a SerializedFile's objects, keyed by path id)
            for k, sf in subs.items():
                if hasattr(sf, "objects"):
                    index.setdefault(str(k).lower(), []).append(sf)
        cached = _named_files[(id(env), loose)] = (env, signature, index)
    if name.lstrip("-").isdigit():
        found = []
        for key, f in env.files.items():
            subs = {os.path.basename(str(key)): f} if loose and hasattr(f, "objects") else (getattr(f, "files", None) or {})
            found += [sf for k, sf in subs.items() if hasattr(sf, "objects") and str(k).lower() == name]
        return found
    return cached[2].get(name, ())


def uvzw_variant(file):
    """<shader>_uvzw.json: the vertex shader with TEXCOORD0.zw taken from normal.xy (where
    particles.rs puts the custom vertex streams) and its own normal input zeroed."""
    var = file[:-len(".json")] + "_uvzw.json"
    src, dst = os.path.join(SHADERS, file), os.path.join(SHADERS, var)
    if os.path.exists(src) and not os.path.exists(dst):
        r = json.load(open(src))
        import dxbc_glsl
        r["vs"] = dxbc_glsl.stream_variant(r["vs"])
        json.dump(r, open(dst, "w"), indent=1)
    return var


def translated(mo, m, name, out_tex):
    """{shader_file, props} for a material whose shader is in TRANSLATED (its GLSL written to
    local_extracted/shaders, its textures to out_tex), else {}."""
    if name not in TRANSLATED:
        return {}
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import dxbc_glsl
    file = name.replace("/", "_").replace(" ", "_") + ".json"
    path = os.path.join(SHADERS, file)
    if not os.path.exists(path):
        so = _pptr(mo.assets_file, m["m_Shader"])
        if so is None:
            return {}
        try:
            r = dxbc_glsl.translate(so, m.get("m_ValidKeywords") or [])
        except Exception as e:
            print("shader translation failed", name, type(e).__name__, e, flush=True)
            return {}
        os.makedirs(SHADERS, exist_ok=True)
        json.dump(r, open(path, "w"), indent=1)
    props = m["m_SavedProperties"]
    texs = {}
    for k, v in props.get("m_TexEnvs", []):
        to = _pptr(mo.assets_file, v["m_Texture"])
        if to is None:
            continue
        tx = to.read()
        fn = f"{tx.m_Name}.png"
        fp = os.path.join(out_tex, fn)
        if not os.path.exists(fp):
            os.makedirs(out_tex, exist_ok=True)
            tx.image.save(fp)
        ts = to.read_typetree().get("m_TextureSettings", {})
        texs[k] = {"file": "tex/" + fn, "wrap": [ts.get("m_WrapU", 0), ts.get("m_WrapV", 0)],
                   "scale": [v["m_Scale"]["x"], v["m_Scale"]["y"]], "offset": [v["m_Offset"]["x"], v["m_Offset"]["y"]]}
    return {"shader_file": file, "shader_file_uvzw": uvzw_variant(file), "queue": m.get("m_CustomRenderQueue", -1),
            "props": {"floats": dict(props.get("m_Floats", [])),
                      "colors": {k: [c["r"], c["g"], c["b"], c["a"]] for k, c in props.get("m_Colors", [])},
                      "textures": texs}}


# ParticleSystemVertexStream values that land in TEXCOORD0.zw after UV, by component.
STREAM_COMPONENTS = {21: ["age"], 31: ["c1x"], 32: ["c1x", "c1y"], 33: ["c1x", "c1y", "c1z"], 34: ["c1x", "c1y", "c1z", "c1w"],
                     35: ["c2x"], 36: ["c2x", "c2y"], 37: ["c2x", "c2y", "c2z"], 38: ["c2x", "c2y", "c2z", "c2w"]}
# Streams that go to their own semantic (Position, Normal, Tangent, Color), not TEXCOORD.
OWN_SEMANTIC = {0, 1, 2, 3}


def uv_extra(streams):
    """The two components after UV in TEXCOORD0 ("c1x", "age"...; "0" for an unsupported one)."""
    if 4 not in streams:
        return []
    out = []
    for st in streams[streams.index(4) + 1:]:
        if st in OWN_SEMANTIC:
            continue
        out += STREAM_COMPONENTS.get(st, ["0"])
        if len(out) >= 2:
            break
    return out[:2]


def _flat(a, n):
    if not a:
        return []
    if isinstance(a[0], (list, tuple)):
        return [list(x)[:n] for x in a]
    return [list(x) for x in zip(*[iter(a)] * n)]



def renderer(r, out_tex, part=False):
    """A renderer's settings and its first material's look. `part`: of a mesh, also "see" when its URP material is see-through."""
    t = r.read_typetree()
    out = {"mode": t.get("m_RenderMode", 0), "length": t.get("m_LengthScale", 2.0), "vel_scale": t.get("m_VelocityScale", 0.0),
           "max_size": t.get("m_MaxParticleSize", 0.5), "min_size": t.get("m_MinParticleSize", 0.0),
           "pivot": vec(t.get("m_Pivot", {"x": 0, "y": 0, "z": 0})), "fudge": t.get("m_SortingFudge", 0.0),
           "align": t.get("m_RenderAlignment", 0), "enabled": bool(t.get("m_Enabled", 1)),
           # Renderer.sortingOrder: transparent renderers draw in this order (then by distance).
           "order": t.get("m_SortingOrder", 0), "layer": t.get("m_SortingLayer", 0)}
    # Flip: the share of the particles mirrored along each axis. Sort mode (2 oldest in front, 3 youngest in front).
    fl = t.get("m_Flip") or {}
    if any(fl.get(k) for k in "xyz"):
        out["flip"] = vec(fl)
    if t.get("m_SortMode"):
        out["sort"] = t["m_SortMode"]
    # Custom vertex streams (ParticleSystemVertexStream): what follows UV in TEXCOORD0.zw.
    if t.get("m_UseCustomVertexStreams"):
        out["uv_extra"] = uv_extra(t.get("m_VertexStreams", []))
    # Mesh particles (mode 4): the mesh's name (the effects here use Unity's Quad).
    meshes = [m for m in t.get("m_Meshes", [t.get("m_Mesh")]) if m and m.get("m_PathID")]
    if meshes:
        try:
            mo = r.assets_file.objects.get(meshes[0]["m_PathID"]) if meshes[0]["m_FileID"] == 0 else None
            if mo is None:
                # In another bundle (load_bundle loads it): look it up as materials are below.
                ext = r.assets_file.externals[meshes[0]["m_FileID"] - 1].path.lower().rsplit("/", 1)[-1]
                for sf in _files_named(r.assets_file.environment, ext, loose=True):
                    mo = sf.objects.get(meshes[0]["m_PathID"]) or mo
            if mo is not None:
                mesh = mo.read()
                out["mesh"] = mesh.m_Name
                # Its geometry (pmesh_<name>.json beside effect.json: x y z u v, then its normal, indices): each
                # particle draws this mesh, not a quad (Wall of Fire's flames: a curved sheet).
                if out["mode"] == 4:
                    from UnityPy.helpers.MeshHelper import MeshHandler
                    h = MeshHandler(mesh)
                    h.process()
                    v = _flat(h.m_Vertices, 3)
                    uv = _flat(h.m_UV0, 2) or [[0.0, 0.0]] * len(v)
                    subs = h.get_triangles()
                    tris = []
                    for tri in (subs[0] if subs else []):
                        tris.extend(tri if isinstance(tri, (list, tuple)) else [tri])
                    fn = f"pmesh_{file_name(mesh.m_Name)}.json"
                    out_dir = os.path.dirname(out_tex)
                    os.makedirs(out_dir, exist_ok=True)
                    nv = _flat(h.m_Normals, 3) if h.m_Normals else []
                    if len(nv) != len(v):
                        nv = [[]] * len(v)
                    json.dump({"v": [list(a) + list(b) + list(c) for a, b, c in zip(v, uv, nv)], "i": [int(i) for i in tris]}, open(os.path.join(out_dir, fn), "w"))
                    out["mesh_file"] = fn
            else:
                # Unity's built-in meshes ("unity default resources", not in any bundle).
                ext = r.assets_file.externals[meshes[0]["m_FileID"] - 1].path.replace("\\", "/").rsplit("/", 1)[-1].lower()
                builtin = {10202: "Cube", 10206: "Cylinder", 10207: "Sphere", 10208: "Capsule", 10209: "Plane", 10210: "Quad"}
                out["mesh"] = builtin.get(meshes[0]["m_PathID"], "external") if ext == "unity default resources" else "external"
        except Exception as e:
            print("  particle mesh not exported:", type(e).__name__, e, flush=True)
            out["mesh"] = "?"
    # The trail material (m_Materials[1], TrailModule's ribbons): its texture, blend and tint.
    allm = t.get("m_Materials", [])
    if len(allm) > 1 and allm[1].get("m_PathID"):
        try:
            tr = trail_material(r, allm[1], out_tex)
            if tr:
                out["trail"] = tr
        except Exception as e:
            print("  trail material not exported:", type(e).__name__, e, flush=True)
    mats = [m for m in t.get("m_Materials", []) if m["m_PathID"]]
    if not mats:
        return out
    mo = r.assets_file.objects.get(mats[0]["m_PathID"]) if mats[0]["m_FileID"] == 0 else None
    if mo is None:
        ext = r.assets_file.externals[mats[0]["m_FileID"] - 1].path.lower().rsplit("/", 1)[-1]
        # (A bundle's serialized files, or a loose one: unity default resources.) The last match.
        for sf in _files_named(r.assets_file.environment, ext, loose=True):
            mo = sf.objects.get(mats[0]["m_PathID"])
    if mo is None and EXTERNAL_RESOLVE is not None:
        mo = EXTERNAL_RESOLVE(r.assets_file, mats[0])
    if mo is None:
        return out
    m = mo.read_typetree()
    props = m["m_SavedProperties"]
    floats = dict(props.get("m_Floats", []))
    cols = dict(props.get("m_Colors", []))
    out["material"] = m["m_Name"]
    so = None
    try:
        sh = m["m_Shader"]
        so = mo.assets_file.objects.get(sh["m_PathID"]) if sh["m_FileID"] == 0 else None
        if so is None:
            so = _pptr(mo.assets_file, sh)
        out["shader"] = so.read().m_ParsedForm.m_Name if so else None
    except Exception:
        out["shader"] = None
    if part and floats.get("_Surface") == 1 and (out["shader"] or "").startswith("Universal Render Pipeline/"):
        out["see"] = True
    cull = shader_cull(so, floats) if so is not None else 0
    if cull:
        out["cull"] = cull
    out.update(translated(mo, m, out.get("shader"), out_tex))
    # Blend: the material's _SrcBlend/_DstBlend (UnityEngine.Rendering.BlendMode: 1 One, 5 SrcAlpha,
    # 10 OneMinusSrcAlpha), else the legacy shader name.
    src, dst = floats.get("_SrcBlend"), floats.get("_DstBlend")
    sg = (out.get("shader") or "").startswith("Shader Graphs/") and so is not None and shader_blend(so)
    if sg:
        out["blend"] = sg
    # (A legacy shader's pass has a fixed blend: _SrcBlend / _DstBlend are left over from another shader.)
    elif src is not None and dst is not None and not (out.get("shader") or "").startswith("Legacy Shaders/"):
        out["blend"] = "add" if dst == 1 else ("premul" if src == 1 and dst == 10 else "alpha")
    else:
        n = (out.get("shader") or "").lower()
        # The shader's own pass blend (Shader Graphs: ParticleGlow is One One), else the legacy
        # name ("Particles/Alpha Blended Premultiply": Blend One OneMinusSrcAlpha).
        out["blend"] = (shader_blend(so) if so is not None else None) or ("add" if "add" in n else ("premul" if "premultipl" in n else "alpha"))
    # URP Particles/Unlit: _BaseColor (materials keep a stale legacy _TintColor). Legacy particle
    # shaders: 2 x _TintColor.
    urp = (out.get("shader") or "").startswith("Universal Render Pipeline") or (
        # (The Shader Graph copy of the legacy shader reads _TintColor, whatever else its material keeps.)
        "_BaseColor" in cols and out.get("shader") != "Shader Graphs/LegacyAlphaBlendedParticles")
    tint = cols.get("_BaseColor") if urp else (cols.get("_TintColor") or cols.get("_Color"))
    out["tint_x2"] = not urp and "_TintColor" in cols
    # URP Particles/Unlit colour mode with the particle colour: the material's keyword picks it (a stale
    # _ColorMode without one multiplies). Subtractive and Difference (_BaseColorAddSubDiff -1) are used by none.
    if urp:
        kw = set(m.get("m_ValidKeywords") or []) | set((m.get("m_ShaderKeywords") or "").split())
        out["color_mode"] = (1 if "_COLORADDSUBDIFF_ON" in kw else 3 if "_COLOROVERLAY_ON" in kw else 4 if "_COLORCOLOR_ON" in kw else 0)
    # (The mobile particle shaders have no colour of their own: a _TintColor is left over from another shader.)
    if (out.get("shader") or "").startswith("Mobile/Particles/"):
        tint, out["tint_x2"] = None, False
    if tint:
        out["tint"] = [tint["r"], tint["g"], tint["b"], tint["a"]]
    for k, v in props.get("m_TexEnvs", []):
        if k in ("_MainTex", "_BaseMap", "_Texture") and v["m_Texture"]["m_PathID"]:
            tex_pp = v["m_Texture"]
            to = mo.assets_file.objects.get(tex_pp["m_PathID"]) if tex_pp["m_FileID"] == 0 else None
            if to is None:
                ext = mo.assets_file.externals[tex_pp["m_FileID"] - 1].path.lower().rsplit("/", 1)[-1]
                for sf in _files_named(mo.assets_file.environment, ext, loose=True):
                    to = sf.objects.get(tex_pp["m_PathID"])
            if to is not None:
                tx = to.read()
                name = f"{tx.m_Name}.png"
                p = os.path.join(out_tex, name)
                if not os.path.exists(p):
                    os.makedirs(out_tex, exist_ok=True)
                    tx.image.save(p)
                out["texture"] = "tex/" + name
                out["uv_scale"] = [v["m_Scale"]["x"], v["m_Scale"]["y"]]
                out["uv_offset"] = [v["m_Offset"]["x"], v["m_Offset"]["y"]]
            break
    return out


def shader_blend(so):
    """A shader's first pass's blend (its parsed form's rtBlend0 src / dst: 1 One, 5 SrcAlpha,
    10 OneMinusSrcAlpha) as "add" / "premul" / "alpha", or None when it can't be read. Shader
    Graphs keep it there with no _SrcBlend / _DstBlend on the material (ParticleGlow: One One)."""
    try:
        pf = so.read().m_ParsedForm
        for ss in pf.m_SubShaders:
            for ps in ss.m_Passes:
                st = ps.m_State
                rb = st.rtBlend[0] if isinstance(getattr(st, "rtBlend", None), list) else getattr(st, "rtBlend0", None)
                if rb is None:
                    continue
                val = lambda x: getattr(x, "val", x)
                # (Left to the material: BeamLight's Blend [_SrcBlend] [_DstBlend].)
                if any(getattr(x, "name", "<noninit>") not in ("", "<noninit>", None) for x in (rb.srcBlend, rb.destBlend)):
                    return None
                src, dst = val(rb.srcBlend), val(rb.destBlend)
                return "add" if dst == 1 else ("premul" if src == 1 and dst == 10 else "alpha")
    except Exception:
        return None
    return None


def shader_cull(so, floats):
    """A material's Cull (0 off, 1 front, 2 back): its shader's first pass's, the material's own value where the pass reads a property."""
    try:
        pf = so.read().m_ParsedForm
        for ss in pf.m_SubShaders:
            for ps in ss.m_Passes:
                c = ps.m_State.culling
                name = str(getattr(c, "name", "") or "")
                if name.startswith("_"):
                    default = next((p.m_DefValue_0_ for p in pf.m_PropInfo.m_Props if p.m_Name == name), c.val)
                    return int(floats.get(name, default))
                return int(c.val)
    except Exception as e:
        print("shader_cull", e, file=sys.stderr)
    return 0


def trail_material(r, pp, out_tex):
    """A renderer's material `pp` (the trail's): {texture, blend, tint} (as `renderer` reads the main one)."""
    mo = r.assets_file.objects.get(pp["m_PathID"]) if pp["m_FileID"] == 0 else None
    if mo is None:
        ext = r.assets_file.externals[pp["m_FileID"] - 1].path.lower().rsplit("/", 1)[-1]
        for sf in _files_named(r.assets_file.environment, ext, loose=True):
            mo = sf.objects.get(pp["m_PathID"]) or mo
    if mo is None:
        return None
    m = mo.read_typetree()
    props = m["m_SavedProperties"]
    floats = dict(props.get("m_Floats", []))
    cols = dict(props.get("m_Colors", []))
    out = {"material": m["m_Name"]}
    shader = None
    so = None
    try:
        sh = m["m_Shader"]
        so = mo.assets_file.objects.get(sh["m_PathID"]) if sh["m_FileID"] == 0 else None
        if so is None:
            so = _pptr(mo.assets_file, sh)
        shader = so.read().m_ParsedForm.m_Name if so else None
    except Exception:
        shader = None
    out["shader"] = shader
    src, dst = floats.get("_SrcBlend"), floats.get("_DstBlend")
    # (A Shader Graph ignores the material's stale _SrcBlend / _DstBlend: its own pass blend.)
    sg = (shader or "").startswith("Shader Graphs/") and so is not None and shader_blend(so)
    if sg:
        out["blend"] = sg
    elif src is not None and dst is not None and not (shader or "").startswith("Legacy Shaders/"):
        out["blend"] = "add" if dst == 1 else ("premul" if src == 1 and dst == 10 else "alpha")
    else:
        # (As the main material: the shader's own pass blend, else the legacy shader's name.)
        n = (shader or "").lower()
        out["blend"] = (shader_blend(so) if so is not None else None) or ("add" if "add" in n else ("premul" if "premultipl" in n else "alpha"))
    urp = "_BaseColor" in cols and shader != "Shader Graphs/LegacyAlphaBlendedParticles"
    tint = cols.get("_BaseColor") if urp else (cols.get("_TintColor") or cols.get("_Color"))
    if tint:
        k = 1.0 if urp or "_TintColor" not in cols else 2.0
        out["tint"] = [tint["r"] * k, tint["g"] * k, tint["b"] * k, tint["a"] * k]
    for key, v in props.get("m_TexEnvs", []):
        if key in ("_MainTex", "_BaseMap", "_Texture") and v["m_Texture"]["m_PathID"]:
            tex_pp = v["m_Texture"]
            to = mo.assets_file.objects.get(tex_pp["m_PathID"]) if tex_pp["m_FileID"] == 0 else None
            if to is None:
                ext = mo.assets_file.externals[tex_pp["m_FileID"] - 1].path.lower().rsplit("/", 1)[-1]
                for sf in _files_named(mo.assets_file.environment, ext, loose=True):
                    to = sf.objects.get(tex_pp["m_PathID"])
            if to is not None:
                tx = to.read()
                name = f"{tx.m_Name}.png"
                p = os.path.join(out_tex, name)
                if not os.path.exists(p):
                    os.makedirs(out_tex, exist_ok=True)
                    tx.image.save(p)
                out["texture"] = "tex/" + name
            break
    return out


def qmul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz]


def qrot(q, v):
    x, y, z, w = q
    tx, ty, tz = 2 * (y * v[2] - z * v[1]), 2 * (z * v[0] - x * v[2]), 2 * (x * v[1] - y * v[0])
    return [v[0] + w * tx + (y * tz - z * ty), v[1] + w * ty + (z * tx - x * tz), v[2] + w * tz + (x * ty - y * tx)]


# Unity's built-in meshes (Cube, Plane, Quad... in "unity default resources"): the install's own,
# else RRBTD6_DEFAULT_RESOURCES, else a Steam install's (this Epic install ships none; its
# bundles are Unity 6000.3.23, the Steam file 6000.3.19: the same built-in meshes).
DEFAULT_RESOURCES = next((f for f in (os.path.join(GAME, "BloonsTD6_Data", "Resources", "unity default resources"),
                                      os.environ.get("RRBTD6_DEFAULT_RESOURCES", ""),
                                      os.path.join(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)"), "Steam", "steamapps",
                                                   "common", "BloonsTD6", "BloonsTD6_Data", "Resources", "unity default resources"))
                          if f and os.path.exists(f)), None)


_DEFAULT_ENV = {}


def builtin_object(path_id):
    """An object of "unity default resources" (a built-in mesh), from its own env: loaded into a
    bundle's env it replaces that env's container table."""
    if not DEFAULT_RESOURCES:
        return None
    if "f" not in _DEFAULT_ENV:
        _DEFAULT_ENV["f"] = next(iter(UnityPy.load(DEFAULT_RESOURCES).files.values()))
    o = _DEFAULT_ENV["f"].objects.get(path_id)
    return o.read() if o is not None else None


# Bundle name -> ([(env.files key, file)], [(env.cabs key, file)]): what the last load_bundle(keep=True) loaded.
_KEPT = {}


def _attach(env, name):
    """Put kept bundle `name` into `env`, as loading it there would have."""
    files, cabs = _KEPT[name]
    for key, f in files:
        env.files[key] = f
        stack = [f]
        while stack:
            x = stack.pop()
            if hasattr(x, "environment"):
                if x.parent is x.environment:
                    x.parent = env
                x.environment = env
                stack += [y for y in (getattr(x, "files", None) or {}).values() if getattr(y, "parent", None) is x]
    for key, f in cabs:
        env.register_cab(key, f)


def load_bundle(path, keep=False):
    """UnityPy env of bundle `path` with the monoscripts and the bundles its externals live in
    (materials, textures and shaders shared across bundles: unitybuiltinassets, ...), else their
    PPtrs read as missing (an effect with no material, texture or shader). cab_index.py maps the
    CAB names to bundle files. `keep`: files the previous such env had (its caller is done with it) move
    into the new one instead of being read again: every map and most prefab bundles need the same two big
    ones, about 1.5 s each time. The env has the same files in the same order either way."""
    # Loaded once, its dependencies added to the same env: a separate probe load kept a second
    # copy of the bundle alive (asset_references_assets_all, ~900 MB, then ran out of memory).
    name = os.path.basename(path)
    mono = glob.glob(os.path.join(AA, "*_monoscripts_*.bundle"))
    # Too big to decompress here (asset_references_assets_all): its decompressed files in
    # local_extracted/_bundle_cache/<name>-*/ when there (as export_model.load_bundle). UnityPy
    # reports a failed decompression as a parse error and loads nothing, so the cache comes first.
    cache = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))), "local_extracted", "_bundle_cache")
    dirs = [d for d in sorted(glob.glob(os.path.join(cache, glob.escape(name) + "-*"))) if os.path.exists(os.path.join(d, ".complete"))]
    now = {}

    def note(bundle, load):
        """load(), and which files it added to the env."""
        files, cabs = dict(env.files), dict(env.cabs)
        load()
        now[bundle] = ([(k, f) for k, f in env.files.items() if files.get(k) is not f],
                       [(k, f) for k, f in env.cabs.items() if cabs.get(k) is not f])

    if keep:
        # (One such env at a time, whichever of the two its caller filled.)
        ENVS.clear()
        _ENVS.clear()
    if keep and name in _KEPT:
        env = UnityPy.load(*mono)
        files, cabs = dict(env.files), dict(env.cabs)
        env.files.clear()
        env.cabs.clear()
        note(name, lambda: _attach(env, name))
        env.files.update(files)
        env.cabs.update(cabs)
    elif dirs:
        env = UnityPy.load(*[os.path.join(dirs[0], f) for f in sorted(os.listdir(dirs[0])) if f.startswith("CAB-")], *mono)
    else:
        env = UnityPy.load(path, *mono)
    if dirs and name not in now:
        # (A map's own bundle isn't kept: no other needs it.)
        shared = [os.path.basename(m) for m in mono]
        own = [(k, f) for k, f in env.files.items() if os.path.basename(str(k)) not in shared]
        now[name] = (own, [(k, f) for k, f in env.cabs.items() if any(f is o for _, o in own)])
    # The dependencies' own dependencies too: 58.0 split the shared assets, so a generated tower
    # prefab's clip in asset_library can point into asset_references (Geraldo's, Gwendolin's LOD_1).
    loaded, scanned = {name}, set()
    while True:
        deps = set()
        for f in list(env.files.values()):
            for af in [f, *getattr(f, "files", {}).values()]:
                if id(af) in scanned:
                    continue
                scanned.add(id(af))
                for ext in getattr(af, "externals", []) or []:
                    cab = os.path.basename(ext.path).lower()
                    if cab in CABS and CABS[cab] not in loaded and bpath(CABS[cab]) not in mono:
                        deps.add(CABS[cab])
        if not deps:
            if keep:
                gone = _KEPT.keys() - now.keys()
                _KEPT.clear()
                _KEPT.update(now)
                if gone:
                    gc.unfreeze()  # (export() froze what it kept)
            return env
        for d in sorted(deps):
            loaded.add(d)
            if keep and d in _KEPT:
                note(d, lambda: _attach(env, d))
                continue
            files, cabs = dict(env.files), dict(env.cabs)
            # (A dependency too big to decompress loads from its cache, as above.)
            dd = [x for x in sorted(glob.glob(os.path.join(cache, glob.escape(d) + "-*"))) if os.path.exists(os.path.join(x, ".complete"))]
            if dd:
                for f in sorted(os.listdir(dd[0])):
                    if f.startswith("CAB-"):
                        env.load_file(os.path.join(dd[0], f))
            else:
                env.load_file(bpath(d))
            now[d] = ([(k, f) for k, f in env.files.items() if files.get(k) is not f],
                      [(k, f) for k, f in env.cabs.items() if cabs.get(k) is not f])


def container(env):
    """env.container, built once per set of loaded files (UnityPy rebuilds the whole index on
    every access), with its keys lowercased in order. Without env.container's preload-table pass
    (Environment._build_container_index): that only records each preloaded object's container
    path (ObjectReader.container, which nothing here reads), dereferencing every entry of
    asset_references' table (about 3.5 s of every load)."""
    cached = getattr(env, "_rr_container", None)
    if cached is None or cached[0] != len(env.cabs):
        from UnityPy.files import SerializedFile
        from UnityPy.helpers.ContainerHelper import ContainerHelper
        entries = []
        for f in env.cabs.values():
            if isinstance(f, SerializedFile) and not f.is_dependency:
                entries.extend(f.container.container)
        table = ContainerHelper(entries)
        cached = (len(env.cabs), table, [(k.lower(), v) for k, v in table.items()])
        env._rr_container = cached
    return cached[1], cached[2]


def find_prefab(env, prefab):
    """The container entry `prefab`, else the one with its file name (a game update moved the
    prefab within its bundle, as Adora's YellowSolarSpark), else None."""
    table, lowered = container(env)
    if prefab in table:
        return table[prefab]
    base = "/" + os.path.basename(prefab).lower()
    hit = next((v for k, v in lowered if k.endswith(base)), None)
    if hit is not None:
        return hit
    # Bundles without a container table (asset_library_assets_all): a root GameObject of that name.
    stem = os.path.splitext(os.path.basename(prefab))[0]
    for o in env.objects:
        if o.type.name == "GameObject" and o.assets_file is not None:
            go = o.read()
            if go.m_Name == stem:
                tr = next((c.read() for c in (x if hasattr(x, "read") else x.component for x in go.m_Components)
                           if c.type.name in ("Transform", "RectTransform")), None)
                if tr is not None and not (tr.m_Father and tr.m_Father.path_id):
                    return o
    return None


@functools.lru_cache(maxsize=None)
def tag_id(name):
    """A custom tag's GameObject.m_Tag (20000 + its index in globalgamemanagers' TagManager)."""
    gg = UnityPy.load(os.path.join(GAME, "BloonsTD6_Data", "globalgamemanagers"))
    for o in gg.objects:
        if o.type.name == "TagManager":
            tags = o.read_typetree().get("tags", [])
            return 20000 + tags.index(name) if name in tags else None
    return None


def export_scene(key):
    """Ambient effects of map <key>: each particle object without a particle-system ancestor."""
    bundle = glob.glob(os.path.join(AA, f"map_{key}_scenes_all_*.bundle"))[0]
    env = load_bundle(bundle, keep=True)
    # Only the scene's own objects: the dependency bundles load_bundle adds hold other prefabs
    # (tower effects, ...) that aren't placed in the map: a million objects not worth walking.
    scene = getattr(env.files.get(bundle), "files", None)
    own = {n.lower() for n in scene} if scene else {n.lower() for f in UnityPy.load(bundle).files.values() for n in (getattr(f, "files", {}) or {})}
    mine = [o for f in env.assets if f.name.lower() in own for o in f.objects.values()]
    gos = [o for o in mine if o.type.name == "GameObject"]
    placed = []

    def comps(go):
        return [(c.read() if hasattr(c, "read") else c.component.read()) for c in go.m_Components]

    def transform(go):
        return next(c for c in comps(go) if c.object_reader.type.name in ("Transform", "RectTransform"))

    def world(tr):
        """World position / rotation / scale, whether every ancestor is active (but for the objects map events
        switch, `toggled_gos`) and which of those it is under."""
        p, r, s, active, below = [0, 0, 0], [0, 0, 0, 1], [1, 1, 1], True, []
        chain = []
        t = tr
        while t is not None:
            chain.append(t)
            f = t.m_Father
            t = f.read() if f and f.path_id else None
        for t in reversed(chain):
            lp = [t.m_LocalPosition.x, t.m_LocalPosition.y, t.m_LocalPosition.z]
            lr = [t.m_LocalRotation.x, t.m_LocalRotation.y, t.m_LocalRotation.z, t.m_LocalRotation.w]
            ls = [t.m_LocalScale.x, t.m_LocalScale.y, t.m_LocalScale.z]
            sp = qrot(r, [lp[i] * s[i] for i in range(3)])
            p = [p[i] + sp[i] for i in range(3)]
            r = qmul(r, lr)
            s = [s[i] * ls[i] for i in range(3)]
            if t.m_GameObject.path_id in toggled_gos:
                below.append(t.m_GameObject.path_id)
            elif (t.m_GameObject.assetsfile.name, t.m_GameObject.path_id) not in animated:
                active = active and bool(t.m_GameObject.read().m_IsActive)
        return p, r, s, active, below

    def has_ps(go):
        return any(c.object_reader.type.name == "ParticleSystem" for c in comps(go))

    # The objects EnableGameObjectAction switches (its fields: gameObjects, turnOn, turnOff) and the systems
    # PlayEffectAction plays (particles, delay): map.json's "toggles", "Show" and "Effect" name them by path id.
    toggled_gos, played = set(), set()
    # (Those an Animator can switch on: particles.rs follow_rigs starts and stops their effects with the clip.)
    animated = animated_roots(env, _pptr)
    for o in mine:
        if o.type.name != "MonoBehaviour" or o.assets_file.name.endswith(".sharedAssets"):
            continue
        try:
            t = o.read_typetree()
        except Exception:
            continue
        if all(k in t for k in ("gameObjects", "turnOn", "turnOff")):
            toggled_gos |= {g["m_PathID"] for g in t["gameObjects"] if not g["m_FileID"]}
        elif all(k in t for k in ("particles", "delay", "resetToOriginalState")):
            played |= {o.assets_file.objects[g["m_PathID"]].read_typetree()["m_GameObject"]["m_PathID"]
                       for g in t["particles"] if g["m_PathID"] and not g["m_FileID"]}

    def awake(go):
        """Whether it or a system below it plays by itself (Play On Awake)."""
        if any(c.object_reader.type.name == "ParticleSystem" and c.object_reader.read_typetree().get("playOnAwake", True) for c in comps(go)):
            return True
        return any(awake(ch.read().m_GameObject.read()) for ch in transform(go).m_Children)

    toggle_tag = tag_id("AmbientMapFxToggle")

    def toggled(tr):
        """MapLoader.ToggleAllAmbientFx (@0x181811c70, 58.2) turns off, with Ambient Map Effects
        off, every GameObject tagged AmbientMapFxToggle: this one or an ancestor has the tag."""
        t = tr
        while t is not None:
            if toggle_tag is not None and t.m_GameObject.read().m_Tag == toggle_tag:
                return True
            f = t.m_Father
            t = f.read() if f and f.path_id else None
        return False

    def scene_path(t):
        """The object's path in the scene (SimRecorder's seeds of a map's own systems go by it)."""
        names = []
        while t is not None:
            names.append(t.m_GameObject.read().m_Name)
            f = t.m_Father
            t = f.read() if f and f.path_id else None
        return "/".join(reversed(names))

    n = 0
    for o in gos:
        go = o.read()
        try:
            if not has_ps(go):
                continue
            tr = transform(go)
            f = tr.m_Father
            anc, top = f.read() if f and f.path_id else None, True
            while anc is not None:
                if has_ps(anc.m_GameObject.read()):
                    top = False
                    break
                f = anc.m_Father
                anc = f.read() if f and f.path_id else None
            if not top and o.path_id not in played:
                continue
            p, r, s, active, below = world(tr)
            if not active:
                continue
        except Exception as e:
            print("skip", getattr(go, "m_Name", "?"), type(e).__name__, e)
            continue
        name = f"map_{key}_{n}"
        n += 1
        export_root(env, go, name, {"pos": [0, 0, 0], "rot": r, "scale": s}, parts=False)
        placed.append({"effect": name, "object": go.m_Name, "path": scene_path(tr), "pos": p, "toggle": toggled(tr),
                       **({"under": below} if below else {}), **({"played": o.path_id} if o.path_id in played else {}),
                       **({} if awake(go) else {"idle": True}),
                       **({} if top else {"part": True})})
    json.dump(placed, open(os.path.join(OUT, f"map_{key}.json"), "w"), indent=1)
    print(key, "->", len(placed), "ambient effects")
    # A removeable's PlayEffectOnRemoveableSold.effectPrefab (Cracked's RemoveableRockExplosion), as
    # map_<key>_fx<script path id>: export_map_mechanics.py's map.json sold_fx names it with its
    # position and delay. Placed with the script's authored Euler rotation.
    n = 0
    for o in mine:
        if o.type.name != "MonoBehaviour" or o.assets_file.name.endswith(".sharedAssets"):
            continue
        try:
            t = o.read_typetree()
            # (PlayEffectOnClick.effect too, a prefab or an object of the scene, instantiated unturned at the
            # prop: GetInactiveEffect, VERIFIED-DECOMP 58.2 @0x180525340.)
            if all(k in t for k in ("effect", "clicksBeforeActivate")) and t["effect"]["m_PathID"]:
                fx = _pptr(o.assets_file, t["effect"])
                fx = fx if fx is None or fx.type.name == "GameObject" else _pptr(fx.assets_file, fx.read_typetree()["m_GameObject"])
                t = {}
            elif all(k in t for k in ("effectPrefab", "useGameObjectPosition", "delay")) and t["effectPrefab"]["m_PathID"]:
                fx = _pptr(o.assets_file, t["effectPrefab"])
            else:
                continue
            if fx is None or fx.type.name != "GameObject":
                continue
            go = fx.read()
            tr = transform(go)
            e = t.get("rotation") or {"x": 0, "y": 0, "z": 0}
            rot = qmul(qmul(axis_quat(1, e["y"]), axis_quat(0, e["x"])), axis_quat(2, e["z"]))
            export_root(env, go, f"map_{key}_fx{o.path_id}", {"pos": [0, 0, 0], "rot": rot,
                        "scale": [tr.m_LocalScale.x, tr.m_LocalScale.y, tr.m_LocalScale.z]})
            n += 1
        except Exception as ex:
            print("skip sold effect", o.path_id, type(ex).__name__, ex)
    if n:
        print(key, "->", n, "sale and tap effects")


def axis_quat(i, deg):
    """A rotation of `deg` degrees about axis `i` (0 x, 1 y, 2 z), [x, y, z, w]."""
    q = [0.0, 0.0, 0.0, math.cos(math.radians(deg) / 2)]
    q[i] = math.sin(math.radians(deg) / 2)
    return q



ENVS = {}


def tier_jobs(tower):
    """export_tiers' (bundle, stem, prefab entry) for one tower, in its order."""
    plan = json.load(open(os.path.join(ROOT, "..", "..", "local_extracted", "display_plans", f"{tower}.json")))
    out, seen, jobs = {}, set(), []
    for t in plan["towers"].values():
        for p in [t] + t.get("attack_displays", []):
            stem = os.path.splitext(os.path.basename(p["prefab"]))[0].strip().replace(" ", "_")
            if stem in seen or p["prefab"] not in INDEX:
                continue
            seen.add(stem)
            jobs.append((INDEX[p["prefab"]], stem, p))
    # The Paragon's displays (game.json tower_tiers.<Tower>.paragon: base, tops by degree, bases),
    # found by prefab name (Apex Plasma Master's SunBeamCore orbs on its weapon joint).
    gp = os.path.join(ROOT, "..", "..", "local_extracted", "game", "game.json")
    par = (json.load(open(gp, encoding="utf-8")).get("tower_tiers", {}).get(tower) or {}).get("paragon") if os.path.exists(gp) else None
    for name in ([par.get("display"), par.get("top")] + list(par.get("tops") or []) + list(par.get("bases") or [])) if par else []:
        hits = [k for k in INDEX if name and k.endswith("/" + name + ".prefab")]
        # (58.0 ships the degree-1 Paragon prefabs twice: the source in asset_library and the
        # generated one the game loads, as 57.4's only copy. Generated first, as the tiers' are.)
        generated = [k for k in hits if k.startswith("Assets/Generated/")]
        if len(hits) > 1 and len(generated) == 1:
            hits = generated
        stem = (name or "").replace(" ", "_")
        if len(hits) == 1 and stem not in seen:
            seen.add(stem)
            jobs.append((INDEX[hits[0]], stem, {"prefab": hits[0]}))
    return jobs


def export_tiers(towers):
    """Particle systems inside the towers' tier prefabs (Ring of Fire's flames...): one effect per
    prefab with any, tier_<Tower>_<stem>, and <OUT>/tier_<Tower>.json {model dir: effect}. The
    towers' prefabs together, bundle by bundle (one load of each for all of them, not per tower);
    each tower's in its own order."""
    outs, jobs, failed = {tower: {} for tower in towers}, [], set()
    for tower in towers:
        try:
            jobs += [(b, stem, p, tower) for b, stem, p in tier_jobs(tower)]
        except Exception as e:  # one broken tower must not stop the rest (as one per call did)
            print(f"tiers:{tower}", "-> FAIL", type(e).__name__, e, flush=True)
            failed.add(tower)
    # Bundle by bundle, one loaded at a time: each env carries its dependency bundles, and
    # keeping several (each with its own copy of the ~900 MB asset_references) ran out of memory.
    for b, stem, p, tower in sorted(jobs, key=lambda j: j[0]):
        if tower in failed:
            continue
        try:
            export_tier_prefab(b, stem, p, tower, outs[tower])
        except Exception as e:  # one broken tower must not stop the rest (as one per call did)
            print(f"tiers:{tower}", "-> FAIL", type(e).__name__, e, flush=True)
            failed.add(tower)
    for tower, out in outs.items():
        if tower in failed:
            continue
        json.dump(out, open(os.path.join(OUT, f"tier_{tower}.json"), "w"), indent=1)
        print(tower, "->", len(out), "tier prefabs with particle effects")


def export_skin_tier(tower, prefab):
    """`tier:<Tower>:<prefab>`: the particle systems inside one hero skin's level model (export_hero_skins.py), as
    tier_<Tower>_<stem>, listed in skin_tiers.json {tower: {model dir: effect}} (tier_<Tower>.json is written whole
    by every run over the towers)."""
    path = os.path.join(OUT, "skin_tiers.json")
    index = json.load(open(path, encoding="utf-8")) if os.path.exists(path) else {}
    stem = os.path.splitext(os.path.basename(prefab))[0].strip().replace(" ", "_")
    out = index.setdefault(tower, {})
    out.pop(stem, None)
    export_tier_prefab(INDEX[prefab], stem, {"prefab": prefab}, tower, out)
    # (Those without any, so that a repair doesn't look at them again.)
    none = index.setdefault("_none", {})
    none.pop(stem, None)
    if stem not in out:
        none[stem] = tower
    json.dump(index, open(path, "w", encoding="utf-8"), indent=1, sort_keys=True)


def export_tier_prefab(b, stem, p, tower, out):
    if b not in ENVS:
        # Every reference to the previous env goes first (this function holds none between
        # calls), or both are alive while this loads.
        ENVS.clear()
        gc.collect()
        ENVS[b] = load_bundle(bpath(b), keep=True)
    env = ENVS[b]
    root = container(env)[0][p["prefab"]].read()
    name = f"tier_{tower}_{stem}"
    # (Its sprites too: the Magus Perfectus' ground cloud and constellations, Corvus' eyes, Psi's candle rings, Benjamin's screens.)
    n = export_root(env, root, name, None, p["prefab"], parts="look")
    if n:
        out[stem] = name
    else:
        import shutil
        shutil.rmtree(os.path.join(OUT, name), ignore_errors=True)


def export_projectiles(after=None):
    """Particle systems inside projectile prefabs (Wizard bolts, fireballs, trails): one effect
    per prefab with any, proj_<name>, and <OUT>/proj_index.json {projectile name: effect}.
    Bundle by bundle so only one big bundle is loaded at a time. `after` (projectiles>PREFAB):
    resume past that prefab in a fresh process (a long run can run out of memory late), keeping
    the earlier index entries."""
    import shot_names
    displays = shot_names.load(os.path.join(ROOT, "..", "..", "local_extracted"))
    plan = {p["name"]: p["prefab"] for p in displays.values()}
    out = {}
    order = sorted(plan.items(), key=lambda kv: INDEX.get(kv[1], ""))
    if after:
        k = [p for _, p in order].index(after) + 1
        # The earlier ones as the interrupted run left them on disk.
        out = {n: f"proj_{n}" for n, _ in order[:k] if os.path.exists(os.path.join(OUT, f"proj_{n}", "effect.json"))}
        order = order[k:]
    for name, prefab in order:
        if prefab not in INDEX:
            continue
        b = INDEX[prefab]
        if b not in ENVS:
            # Drop every reference to the previous env first, or both are alive while this loads.
            env = root = obj = None
            ENVS.clear()
            gc.collect()
            ENVS[b] = load_bundle(bpath(b), keep=True)
        env = ENVS[b]
        obj = find_prefab(env, prefab)
        if obj is None:
            print(prefab, "-> not in", b, flush=True)
            continue
        root = obj.read()
        eff = f"proj_{name}"
        if export_root(env, root, eff, None, prefab, parts=False):
            out[name] = eff
        else:
            import shutil
            shutil.rmtree(os.path.join(OUT, eff), ignore_errors=True)
            # (The projectile's own prefab has none: the game's particles for it can live in the
            # same-named prefab of the tower's Effects folder, the Druid's BallLightning.)
            alt = [q for q in INDEX if q.endswith(f"/Effects/{shot_names.base(name)}.prefab") and INDEX[q] == b and not q.startswith("Assets/Generated/")]
            ao = find_prefab(env, alt[0]) if alt else None
            if ao is not None and export_root(env, ao.read(), eff, None, alt[0], parts=False):
                out[name] = eff
            else:
                shutil.rmtree(os.path.join(OUT, eff), ignore_errors=True)
    # (Of several prefabs under one name, shot_names: the others' effects by their display GUID too.)
    out.update({g: out[p["name"]] for g, p in displays.items() if p["name"] in out and shot_names.base(p["name"]) != p["name"]})
    path = os.path.join(OUT, "proj_index.json")
    out = shot_names.keep(path, out, plan.keys() | displays.keys(), OUT, ["effect.json", "effect.json.zst"])
    json.dump(out, open(path, "w"), indent=1)
    print(len(out), "projectiles with particle effects")


def export_one_projectile(prefab):
    """`proj:<prefab>`: one projectile prefab's particles as proj_<name>, merged into
    proj_index.json (newly planned displays, without re-running every projectile)."""
    name = os.path.splitext(os.path.basename(prefab))[0]
    b = INDEX[prefab]
    if b not in _ENVS:
        _ENVS.clear()
        _ENVS[b] = load_bundle(bpath(b), keep=True)
    env = _ENVS[b]
    obj = find_prefab(env, prefab)
    if obj is None:
        print(prefab, "-> not in", b, flush=True)
        return
    eff = f"proj_{name}"
    idx_path = os.path.join(OUT, "proj_index.json")
    idx = json.load(open(idx_path)) if os.path.exists(idx_path) else {}
    if export_root(env, obj.read(), eff, None, prefab, parts=False):
        idx[name] = eff
    else:
        import shutil
        shutil.rmtree(os.path.join(OUT, eff), ignore_errors=True)
        idx.pop(name, None)
    json.dump(idx, open(idx_path, "w"), indent=1)


def export_pet(prefab):
    """`pet:<prefab>`: the particle systems inside a Trophy Store pet's display (the Fox's burning
    tail, the Rubber Duck's wake...) as pet_<name>; the pet's own meshes are models/pets/<name>
    (export_trophy_changes.export_pets), so they're left out here."""
    name = os.path.splitext(os.path.basename(prefab))[0]
    b = INDEX[prefab]
    if b not in _ENVS:
        _ENVS.clear()
        _ENVS[b] = load_bundle(bpath(b), keep=True)
    obj = find_prefab(_ENVS[b], prefab)
    if obj is None:
        print(prefab, "-> not in", b, flush=True)
        return
    if not export_root(_ENVS[b], obj.read(), f"pet_{name}", None, prefab, parts=False):
        import shutil
        shutil.rmtree(os.path.join(OUT, f"pet_{name}"), ignore_errors=True)


def export_air(prefab):
    """`air:<prefab>`: the particle systems inside an air unit's display (the Bloonscrapper x-x-3+
    Hoverscrapper's wind circle and jet flames) as air_<name>; its meshes are models/air/<name>
    (export_tower_assets.py), so they're left out here."""
    name = os.path.splitext(os.path.basename(prefab))[0]
    b = INDEX[prefab]
    if b not in _ENVS:
        _ENVS.clear()
        _ENVS[b] = load_bundle(bpath(b), keep=True)
    obj = find_prefab(_ENVS[b], prefab)
    if obj is None:
        print(prefab, "-> not in", b, flush=True)
        return
    if not export_root(_ENVS[b], obj.read(), f"air_{name}", None, prefab, parts=False):
        import shutil
        shutil.rmtree(os.path.join(OUT, f"air_{name}"), ignore_errors=True)


def export_boss(prefab):
    """`boss:<prefab>`: the particle systems inside a boss display (Lych's BodySmokeFX and censer smoke...)
    as boss_<name>, played on the model's joints (models/bosses/<name> attach.bin); the meshes are left out."""
    name = os.path.splitext(os.path.basename(prefab))[0]
    b = INDEX[prefab]
    if b not in _ENVS:
        _ENVS.clear()
        _ENVS[b] = load_bundle(bpath(b), keep=True)
    obj = find_prefab(_ENVS[b], prefab)
    if obj is None:
        print(prefab, "-> not in", b, flush=True)
        return
    if not export_root(_ENVS[b], obj.read(), f"boss_{name}", None, prefab, parts="sprites"):
        import shutil
        shutil.rmtree(os.path.join(OUT, f"boss_{name}"), ignore_errors=True)


def export_sub(prefab):
    """`sub:<prefab>`: the particle systems inside a sub-tower's display (the Sentry Paragon turret's
    lightning) as sub_<name>; its meshes are models/subtowers/<name>, so they're left out here."""
    name = os.path.splitext(os.path.basename(prefab))[0]
    b = INDEX[prefab]
    if b not in _ENVS:
        _ENVS.clear()
        _ENVS[b] = load_bundle(bpath(b), keep=True)
    obj = find_prefab(_ENVS[b], prefab)
    if obj is None:
        print(prefab, "-> not in", b, flush=True)
        return
    # (A display whose model has no mesh at all (the Herald of Everfrost's snow whirl: SpriteRenderer rings) is drawn only by its
    # effect: its sprites go here too.)
    meshless = still = False
    for kind in ("extra", "subtowers"):
        mp = os.path.join(OUT, "..", "models", kind, name.strip(), "meta.json")
        if os.path.exists(mp):
            try:
                model = json.load(open(mp, encoding="utf-8"))
                meshless = not model.get("vertex_count")
                still = not any(p.get("skinned") for p in model["parts"]) and all(a["frames"] == 1 for a in model["anims"])
            except (OSError, ValueError):
                pass
            break
    done = export_root(_ENVS[b], obj.read(), f"sub_{name}", None, prefab, parts=meshless)
    # (A still mesh that a script of the prefab grows, Joan of Arc's Ball of Light: the model has no scripts, so the effect draws it.)
    if done and still and not meshless:
        nodes = json.load(open(os.path.join(OUT, f"sub_{name}", "effect.json"), encoding="utf-8"))["nodes"]
        if any(a["kind"] == "scale" for n in nodes for a in n.get("anims", [])):
            print(name, "-> its meshes too", flush=True)
            done = export_root(_ENVS[b], obj.read(), f"sub_{name}", None, prefab, parts=True)
    if not done:
        import shutil
        shutil.rmtree(os.path.join(OUT, f"sub_{name}"), ignore_errors=True)


def export_world(prefab):
    """`world:<prefab>`: the particle systems, sprites and trails placed in a boss screen's scene
    (export_boss_worlds.py), one effect world_<name>_<n> per topmost object that has one, and
    world_<name>.json listing them: effect, the object's path, its pose in the prefab."""
    name = os.path.splitext(os.path.basename(prefab))[0]
    b = INDEX[prefab]
    if b not in _ENVS:
        _ENVS.clear()
        _ENVS[b] = load_bundle(bpath(b), keep=True)
    obj = find_prefab(_ENVS[b], prefab)
    placed = []
    never = json.load(open(os.path.join(OUT, "..", "models", "boss_worlds", name[:-len("World")], "world.json"), encoding="utf-8"))["never"]

    def visit(go, path, p, r, s):
        cs = [(c.read() if hasattr(c, "read") else c.component.read()) for c in go.m_Components]
        tr = next(c for c in cs if c.object_reader.type.name in ("Transform", "RectTransform"))
        lp, lr, ls = tr.m_LocalPosition, tr.m_LocalRotation, tr.m_LocalScale
        sp = qrot(r, [v * k for v, k in zip((lp.x, lp.y, lp.z), s)])
        p = [a + v for a, v in zip(p, sp)]
        r = qmul(r, [lr.x, lr.y, lr.z, lr.w])
        s = [a * v for a, v in zip(s, (ls.x, ls.y, ls.z))]
        path = f"{path}/{go.m_Name}" if path else go.m_Name
        if path in never:
            return
        # (A sprite alone keeps its children to themselves: Blastapopoulos' suns hold nothing.)
        if any(c.object_reader.type.name in ("ParticleSystem", "SpriteRenderer", "TrailRenderer") for c in cs):
            effect = f"world_{name}_{len(placed)}"
            export_root(_ENVS[b], go, effect, {"pos": [0, 0, 0], "rot": r, "scale": s, "active": True}, parts="sprites")
            placed.append({"effect": effect, "path": path, "pos": p})
            return
        for ch in tr.m_Children:
            visit(ch.read().m_GameObject.read(), path, p, r, s)

    visit(obj.read(), "", [0, 0, 0], [0, 0, 0, 1], [1, 1, 1])
    json.dump(placed, open(os.path.join(OUT, f"world_{name}.json"), "w"), indent=1)
    print(name, "->", len(placed), "scene effects")


def export(prefab):
    if prefab.startswith("world:"):
        export_world(prefab[6:])
        return
    if prefab.startswith("sub:"):
        export_sub(prefab[4:])
        return
    if prefab.startswith("boss:"):
        export_boss(prefab[5:])
        return
    if prefab.startswith("tier:"):
        export_skin_tier(*prefab[5:].split(":", 1))
        return
    if prefab.startswith("proj:"):
        export_one_projectile(prefab[5:])
        return
    if prefab.startswith("air:"):
        export_air(prefab[4:])
        return
    if prefab.startswith("pet:"):
        export_pet(prefab[4:])
        return
    if prefab == "projectiles" or prefab.startswith("projectiles>"):
        export_projectiles(prefab.partition(">")[2] or None)
        return
    if prefab.startswith("scene:"):
        export_scene(prefab[6:])
        # (Several maps share a process: each map's bundles go before the next loads, with the
        # file-name index that holds them.)
        _named_files.clear()
        gc.collect()
        # (What is left is the files the next map uses too: not walked again at every collection.)
        gc.freeze()
        return
    if prefab.startswith("tiers:"):
        export_tiers([prefab[6:]])
        return
    bundle = INDEX[prefab]
    # One bundle loaded at a time, kept for the next prefab from it (the prefabs are sorted by
    # bundle below; asset_references_assets_all is ~900 MB and takes seconds to load).
    if bundle not in _ENVS:
        _ENVS.clear()
        _ENVS[bundle] = load_bundle(bpath(bundle), keep=True)
    env = _ENVS[bundle]
    obj = find_prefab(env, prefab)
    if obj is None:
        print(prefab, "-> not in", bundle, flush=True)
        return
    root = obj.read()
    name = os.path.splitext(os.path.basename(prefab))[0]
    export_root(env, root, case_names.twins(INDEX).get(name, name), None, prefab)


# NinjaKiwi's CustomAnimationComponent subclasses (decompiled: Update @0x521830 advances elapsed
# by deltaTime / duration x speedMultiplier and evaluates the curve at fmodf(elapsed, 1) when
# looping, else at elapsed until it passes 1, then at 1): CustomColorAnimator (@0x521a60: the
# target's SpriteRenderer colour = lerp(color1, color2, clamp01(curve))), CustomScaleAnimator
# (@0x522a60: localScale = RootScale (Vector3.one, .ctor @0x522b40) x curve),
# CustomRotationAnimator (@0x522600: localRotation = AngleAxis(curve x rotationsPerDuration x 360
# + angleOffset, right / up / forward for axis 0 / 1 / 2)).
CUSTOM_ANIMS = {"CustomColorAnimator": "color", "CustomScaleAnimator": "scale", "CustomRotationAnimator": "rotation"}


def anim_curve(c):
    return [[k["time"], k["value"], k["inSlope"], k["outSlope"]] for k in c.get("m_Curve", [])]


_ATLAS = {}


def atlas_sprite_image(sp, st):
    """A late-bound sprite (its texture in a SpriteAtlas, m_RD.texture empty): the atlas bundle's
    own Sprite with the same m_RenderDataKey (sprite_atlases_assets_all; its rect can be at
    another resolution than this copy's), padded back to its full m_Rect as export_sprites.py
    does. The world size stays this sprite's (rect / pixelsToUnits)."""
    from PIL import Image
    if not _ATLAS:
        senv = UnityPy.load(glob.glob(os.path.join(AA, "sprite_atlases_assets_all_*.bundle"))[0])
        _ATLAS["env"] = senv
        for o in senv.objects:
            if o.type.name == "Sprite":
                a = o.read()
                _ATLAS[(str(a.m_RenderDataKey[0]), a.m_RenderDataKey[1])] = a
    a = _ATLAS[(str(sp.m_RenderDataKey[0]), sp.m_RenderDataKey[1])]
    img = a.image
    w, h = round(a.m_Rect.width), round(a.m_Rect.height)
    if img.size == (w, h):
        return img
    off = a.m_RD.textureRectOffset
    full = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    full.paste(img, (round(off.x), round(h - off.y - img.size[1])))
    return full


# The sprite images this run wrote. One from an earlier run is made again: a new export used to keep the old, trimmed images
# (Suction-500's cone, drawn 1.4 times too wide).
_SAVED = set()


def full_rect_image(sp, st):
    """A sprite's image over its whole m_Rect: UnityPy gives only the textureRect (the trimmed part), which the game draws
    at textureRectOffset (its mesh). Real vb_HeliPilot_050: the Downdraft's frames, 58 to 160 px of a 256 px rect."""
    from PIL import Image
    img = sp.image
    w, h = round(st["m_Rect"]["width"]), round(st["m_Rect"]["height"])
    if img.size[0] >= w and img.size[1] >= h:
        return img
    off = st["m_RD"]["textureRectOffset"]
    full = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    full.paste(img, (round(off["x"]), round(h - off["y"] - img.size[1])))
    return full


def sprite_node(sr, out_tex):
    """A SpriteRenderer: its sprite's image, world size (rect / pixelsToUnits for a simple sprite,
    m_Size for sliced / tiled), pivot, colour, sorting order and material blend."""
    t = sr.object_reader.read_typetree()
    if not sr.m_Sprite or not sr.m_Sprite.path_id:
        return None
    try:
        sp = sr.m_Sprite.read()
    except Exception:
        return None
    st = sp.object_reader.read_typetree()
    fn = f"sprite_{sp.m_Name}.png"
    fp = os.path.join(out_tex, fn)
    if fp not in _SAVED:
        _SAVED.add(fp)
        os.makedirs(out_tex, exist_ok=True)
        try:
            img = full_rect_image(sp, st)
        except ValueError:
            img = atlas_sprite_image(sp, st)
        img.save(fp)
    r, ppu = st["m_Rect"], st["m_PixelsToUnits"] or 100.0
    if t.get("m_DrawMode", 0) == 0:
        size = [r["width"] / ppu, r["height"] / ppu]
    else:
        size = [t["m_Size"]["x"], t["m_Size"]["y"]]
    # (Sliced: the edges, m_Border, keep their size and only the middle stretches: SunGodBeamPart's wide white core. Tiled: it repeats.)
    parts = {}
    if t.get("m_DrawMode", 0) != 0:
        b = st["m_Border"]
        parts = {"border": [b[k] / ppu for k in "xyzw"], "native": [r["width"] / ppu, r["height"] / ppu], **({"tiled": True} if t["m_DrawMode"] == 2 else {})}
    mat = renderer(sr.object_reader, out_tex)
    c = t.get("m_Color", {"r": 1, "g": 1, "b": 1, "a": 1})
    return {"texture": "tex/" + fn, "size": size, "pivot": [st["m_Pivot"]["x"], st["m_Pivot"]["y"]],
            "color": [c["r"], c["g"], c["b"], c["a"]], "flip": [bool(t.get("m_FlipX")), bool(t.get("m_FlipY"))],
            "order": t.get("m_SortingOrder", 0), "layer": t.get("m_SortingLayer", 0), "enabled": bool(t.get("m_Enabled", 1)),
            "material": mat.get("material"), "shader": mat.get("shader"), "blend": mat.get("blend", "alpha"), **parts}



def file_name(name):
    """A Unity object's name as a file name on every system. Diamondback's "SheriffGeo1:DynamiteStick" went to an
    NTFS stream of an empty file on Windows, which copying or packing the folder drops."""
    return re.sub(r'[<>:"/\\|?*]', "_", name)


def part_outline(r):
    """The outline pass of a MeshRenderer's materials (export_model.hull has the same rules): [r, g, b, width, whether the vertex
    colour's alpha scales the width, whether its rgb is the colour], or None. SimpleUnlitOutline's "Outline" pass pushes each vertex out by
    0.7 x its alpha x _OutlineColor.a; a 3DMoabOutline material by _OutlineThickness."""
    mats = [_pptr(r.assets_file, m) if m["m_PathID"] else None for m in r.read_typetree().get("m_Materials", [])]
    for i, o in enumerate(mats):
        if o is None:
            continue
        t = o.read_typetree()
        p = t["m_SavedProperties"]
        c = dict(p.get("m_Colors", [])).get("_OutlineColor")
        so = _pptr(o.assets_file, t["m_Shader"]) if c else None
        sh = so.read().m_ParsedForm.m_Name if so else None
        if sh == "NinjaKiwi/BTD6/3DMoabOutline" and c:
            w = dict(p.get("m_Floats", [])).get("_OutlineThickness", 0.0)
            return [c["r"], c["g"], c["b"], w, False, False] if w > 0 else None
        # (Its second pass: every vertex out by 0.7 x _OutlineColor.a, whatever the vertex colours. Joan of Arc's Ball of Light.)
        if i == 0 and sh == "NinjaKiwi/BTD6/SpikyBall" and c and c["a"] > 0:
            return [c["r"], c["g"], c["b"], 0.7 * c["a"], False, False]
        if i == 0 and sh == "NinjaKiwi/SimpleUnlitOutline" and c and c["a"] > 0:
            keywords = set(t.get("m_ValidKeywords") or []) | set((t.get("m_ShaderKeywords") or "").split())
            return [c["r"], c["g"], c["b"], 0.7 * c["a"], True, "BAKED_MESHES" in keywords]
    return None


def mesh_node(mf, mr, out_dir):
    """A MeshFilter + MeshRenderer: the mesh (local vertices x y z u v, triangle indices) in
    mesh_<name>.json beside effect.json, and its first material (texture, blend, tint, shader)."""
    from UnityPy.helpers.MeshHelper import MeshHandler
    if not mf.m_Mesh or not mf.m_Mesh.path_id:
        return None
    try:
        mesh = mf.m_Mesh.read()
    except FileNotFoundError:
        mesh = builtin_object(mf.m_Mesh.path_id)
        if mesh is None:
            raise
    h = MeshHandler(mesh)
    h.process()
    v = _flat(h.m_Vertices, 3)
    uv = _flat(h.m_UV0, 2) or [[0.0, 0.0]] * len(v)
    subs = h.get_triangles()
    tris = []
    for tri in (subs[0] if subs else []):
        tris.extend(tri if isinstance(tri, (list, tuple)) else [tri])
    fn = f"mesh_{file_name(mesh.m_Name)}.json"
    part = {"v": [a + b for a, b in zip(v, uv)], "i": [int(i) for i in tris]}
    outline = part_outline(mr.object_reader)
    # (One mesh of several nodes, only some with an outline: the normals stay.)
    old = os.path.join(out_dir, fn)
    if outline or (os.path.isfile(old) and "n" in json.load(open(old))):
        nrm = _flat(h.m_Normals, 3) or [[0.0, 0.0, 0.0]] * len(v)
        col = _flat(h.m_Colors, 4) or [[1.0] * 4] * len(v)
        part["n"] = [[round(x, 4) for x in a + b] for a, b in zip(nrm, col)]
    json.dump(part, open(old, "w"))
    mat = renderer(mr.object_reader, os.path.join(out_dir, "tex"), True)
    t = mr.object_reader.read_typetree()
    return {"file": fn, "enabled": bool(t.get("m_Enabled", 1)), "order": t.get("m_SortingOrder", 0), "layer": t.get("m_SortingLayer", 0),
            "material": mat.get("material"), "shader": mat.get("shader"),
            "texture": mat.get("texture"), "tint": mat.get("tint"), "blend": mat.get("blend", "alpha"),
            **({"outline": outline} if outline else {}),
            # (A translated shader's material properties: the Sniper Paragon's laser beam, BeamLightMesh.)
            **{k: mat[k] for k in ("shader_file", "props", "see") if k in mat}}


def text_node(t, tr, mr=None):
    """A world-space TextMeshPro: its text (a placeholder the game may replace), font size (world
    units: fontSize / 10), face colour, four-corner vertex gradient (top left, top right, bottom
    left, bottom right) when enabled, alignment (TMP flags) and rect size."""
    col = lambda c: [c["r"], c["g"], c["b"], c["a"]]
    g = t.get("m_fontColorGradient") or {}
    rt = tr.object_reader.read_typetree() if tr.object_reader.type.name == "RectTransform" else {}
    size = rt.get("m_SizeDelta", {"x": 0.0, "y": 0.0})
    # (Its MeshRenderer's place among the effects and shots, its node's SortingGroup's if it has one.)
    r = mr.object_reader.read_typetree() if mr is not None else None
    return {"text": t.get("m_text", ""), "size": t.get("m_fontSize", 36.0), "color": col(t["m_fontColor"]),
            "gradient": [col(g[k]) for k in ("topLeft", "topRight", "bottomLeft", "bottomRight")] if t.get("m_enableVertexGradient") and g else None,
            "h_align": t.get("m_HorizontalAlignment", 1), "v_align": t.get("m_VerticalAlignment", 256),
            "rect": [size["x"], size["y"]], "pivot": [rt.get("m_Pivot", {}).get("x", 0.5), rt.get("m_Pivot", {}).get("y", 0.5)],
            "font": "Btd6FontTitleSDF", **({"layer": r.get("m_SortingLayer", 0), "order": r.get("m_SortingOrder", 0)} if r else {})}


def anim_node(t):
    """A CustomAnimationComponent's serialized fields (target: a GameObject path id, resolved to
    a node index by export_root)."""
    out = {"target": (t.get("target") or {}).get("m_PathID", 0), "duration": t.get("duration", 1.0),
           "curve": anim_curve(t.get("curve", {})), "loop": bool(t.get("loop")),
           # (OnEnable @0x180521770: with resetOnEnable, elapsed 0 and playing; without it, it goes on where its pooled display stopped.)
           "playing": bool(t.get("isPlaying", 1) or t.get("resetOnEnable")), "reset": bool(t.get("resetOnEnable", 1)),
           "disable_on_end": bool(t.get("disableOnEnd")), "stop_on_end": bool(t.get("stopPlayingOnEnd")),
           "speed": t.get("speedMultiplier", 1.0), "enabled": bool(t.get("m_Enabled", 1))}
    if t.get("useUnscaledTime"):
        out["unscaled"] = True
    if "color1" in t:
        out["c1"] = [t["color1"][k] for k in "rgba"]
        out["c2"] = [t["color2"][k] for k in "rgba"]
    if "rotationsPerDuration" in t:
        rng = t.get("randomSpeedMultiplierRange") or {}
        out.update({"rotations": t["rotationsPerDuration"], "axis": t.get("axis", 0), "local": bool(t.get("useLocalCoordinateSustem", 1)),
                    "random_angle": bool(t.get("randomizeAngle")), "random_speed": bool(t.get("randomizeSpeed")),
                    "speed_range": [rng.get("min", 1.0), rng.get("max", 1.0)]})
    return out


def move_node(t):
    """A CustomMoveAnimator (UpdateAnimation @0x18051c2a0): anim_node's fields, and its target's
    localPosition runs from home + startOffset to home + endOffset (home: the component's own
    localPosition at Start)."""
    return dict(anim_node(t), kind="move", start=[t["startOffset"][k] for k in "xyz"], end=[t["endOffset"][k] for k in "xyz"])


def fly_node(t):
    """A CustomFlyoverAnimator (Awake @0x18051bf00, UpdateAnimation @0x18051c150): its target flies from (0, 150, -d) to (0, 150, d) by the
    curve held within 0 to 1, d = approachDistance, which the constructor sets to 350 and the prefabs don't serialize; Awake also turns the
    target to Euler(0, -90, 0) (`face`; export_root puts it in the target's node): the Sniper's supply planes."""
    d = t.get("approachDistance", 350.0)
    return dict(anim_node(t), kind="move", start=[0.0, 150.0, -d], end=[0.0, 150.0, d], face=[0.0, -(0.5 ** 0.5), 0.0, 0.5 ** 0.5])


def spin_node(t):
    """A CustomRotationSimple (Start @0x18051ca00, Update @0x18051cab0): its own transform's
    rotation is AngleAxis(speed x 360 x seconds + Random.Range(min, max), rotationAxis)."""
    return {"kind": "spin", "target": 0, "loop": True, "reset": False, "speed": t["speed"], "enabled": bool(t.get("m_Enabled", 1)) and bool(t["isEnabled"]),
            "axis3": [t["rotationAxis"][k] for k in "xyz"], "local": bool(t["useLocalCoordinates"]),
            "offset_range": [t["minStartingOffset"], t["maxStartingOffset"]]}


def frames_node(t, objects, out_tex):
    """A CustomSpriteFrameAnimator (Update @0x18186b0c0, Reset @0x18186afc0): its own
    SpriteRenderer shows frames[i] for 1 / fps seconds (or its frameOverride's); without loop the
    renderer goes off after the last one (endLoopBehaviour 0, the only one an effect has)."""
    over = {o["frame"]: o["frameDuration"] for o in t.get("frameOverrides") or []}
    frames = [_sprite_frame(objects[p["m_PathID"]], out_tex) if p["m_PathID"] in objects else None for p in t["frames"]]
    return {"kind": "frames", "target": 0, "loop": True, "once": not t["loop"], "enabled": bool(t.get("m_Enabled", 1)), "playing": bool(t["resetOnEnable"] or t["isPlaying"]), "reset": bool(t["resetOnEnable"]),
            "frames": frames, "times": [over.get(i, 1.0 / t["fps"]) for i in range(len(frames))], "random_frame": bool(t["randomStartFrame"])}


M_ISACTIVE = 2086281974  # crc32("m_IsActive"): a GameObject binding's attribute
# crc32("m_Color.r" / ".g" / ".b" / ".a"): a SpriteRenderer colour channel's attribute.
M_COLOR = {2526845255: 0, 4215373228: 1, 2334886179: 2, 304273561: 3}
# crc32("m_AnchoredPosition.x" / ".y"): a RectTransform's place (a world text's).
M_ANCHORED = {1460864421: 0, 538195251: 1}


def _sprite_frame(sp_obj, out_tex):
    """A Sprite object as an image under out_tex: {texture, size, pivot} (as sprite_node)."""
    sp = sp_obj.read()
    st = sp.object_reader.read_typetree()
    fn = f"sprite_{sp.m_Name}.png"
    fp = os.path.join(out_tex, fn)
    if fp not in _SAVED:
        _SAVED.add(fp)
        os.makedirs(out_tex, exist_ok=True)
        try:
            img = full_rect_image(sp, st)
        except ValueError:
            img = atlas_sprite_image(sp, st)
        img.save(fp)
    r, ppu = st["m_Rect"], st["m_PixelsToUnits"] or 100.0
    return {"texture": "tex/" + fn, "size": [r["width"] / ppu, r["height"] / ppu], "pivot": [st["m_Pivot"]["x"], st["m_Pivot"]["y"]]}


def _sample_clip(clip, clip_obj, out_tex):
    """`clip` (mecanim_clip.Clip) sampled every 1/60 s: {len, loop, tracks [{path hash, attr, samples}]}.
    attr 1 position, 2 rotation, 3 scale, 4 euler (transforms), 5 GameObject m_IsActive ([0 / 1]),
    6 SpriteRenderer m_Sprite ([frame index], `frames` the track's sprites, null for none),
    7 SpriteRenderer m_Color (the channels `ch` (0 r, 1 g, 2 b, 3 a) the clip animates, in order;
    the others keep the renderer's colour), 8 a RectTransform's m_AnchoredPosition (`ch`: 0 x, 1 y)."""
    n = max(1, int(round((clip.stop - clip.start) * 60)))
    tracks = {}
    frames = {}
    color = {}
    place = {}
    for path, attr, tid, pptr, ci, w in clip.generic_layout:
        if tid == 1 and attr == M_ISACTIVE:
            tracks[(path, 5)] = []
        elif tid == 212 and not pptr and attr in M_COLOR:
            tracks.setdefault((path, 7), [])
            color.setdefault(path, []).append((M_COLOR[attr], ci))
        elif tid == 224 and not pptr and attr in M_ANCHORED:
            tracks.setdefault((path, 8), [])
            place.setdefault(path, []).append((M_ANCHORED[attr], ci))
        elif tid == 212 and pptr and attr == 0:
            tracks[(path, 6)] = []
            if path not in frames:
                fl = []
                for pp in clip.pptr_mapping:
                    pid = pp.get("m_PathID", 0)
                    try:
                        objs = clip_obj.assets_file.objects
                        fl.append(_sprite_frame(objs[pid], out_tex) if pid and pid in objs else None)
                    except Exception:
                        fl.append(None)
                frames[path] = fl
    generic = any(k[1] in (5, 6, 7, 8) for k in tracks)
    # Clip.pose's {path: {attr: values}} layout once (a path's attrs in first-seen order, the last
    # entry's channels winning), its track lists made in that order; then each frame's values are
    # computed once and copied straight in (as pose() + values() did, without the dicts).
    layout = {}
    for path, attribute, ci, w in clip.pose_layout:
        layout.setdefault(path, {})[attribute] = (ci, w)
    order = [(tracks.setdefault((ph, a), []), ci, w) for ph, attrs in layout.items() for a, (ci, w) in attrs.items()]
    for f in range(n + 1):
        t = clip.start + f / 60
        vals = clip.values(t)
        # (Every value made a float once, then sliced: the same floats as converting each track's
        # slice, without a Python loop per track and frame.)
        floats = list(map(float, vals))
        for lst, ci, w in order:
            lst.append(floats[ci:ci + w])
        if generic:
            for path, attr, tid, pptr, ci, w in clip.generic_layout:
                if tid == 1 and attr == M_ISACTIVE:
                    tracks[(path, 5)].append([1.0 if vals[ci] > 0.5 else 0.0])
                elif tid == 212 and pptr and attr == 0:
                    tracks[(path, 6)].append([float(int(round(vals[ci])))])
            for path, chans in color.items():
                tracks[(path, 7)].append([float(vals[ci]) for _, ci in chans])
            for path, chans in place.items():
                tracks[(path, 8)].append([float(vals[ci]) for _, ci in chans])
    out = []
    for (ph, a), smp in tracks.items():
        tr = {"path": ph, "attr": a, "samples": smp}
        if a == 6:
            tr["frames"] = frames.get(ph, [])
        if a == 7:
            tr["ch"] = [c for c, _ in color[ph]]
        if a == 8:
            tr["ch"] = [c for c, _ in place[ph]]
        out.append(tr)
    return {"len": clip.stop - clip.start, "loop": clip.loop, "tracks": out}


_SAMPLED = {}
_SAMPLED_SIZE = [0]


def _clip_samples(cobj, out_tex, Clip):
    """_sample_clip of AnimationClip `cobj`, sampled once per process: effects and tier prefabs
    share clips (a Monkey Sub tiers job sampled 512 clips, 84 of them different). Each call gets
    its own top-level dict (callers set speed and exit, export_root replaces tracks); the track
    and sample lists are shared and never changed in place. A clip with sprite frames is kept per
    out_tex (its frames' images are written there). Bounded: cleared past ~2M sampled values."""
    reader = cobj.object_reader
    key = (reader.assets_file.name, reader.path_id)
    hit = _SAMPLED.get(key) or _SAMPLED.get(key + (out_tex,))
    if hit is None:
        hit = _sample_clip(Clip(reader.read_typetree()), cobj, out_tex)
        size = sum(len(s) for t in hit["tracks"] for s in t["samples"])
        if _SAMPLED_SIZE[0] + size > 2_000_000:
            _SAMPLED.clear()
            _SAMPLES_JSON.clear()
            _SAMPLED_SIZE[0] = 0
        _SAMPLED_SIZE[0] += size
        _SAMPLED[key + (out_tex,) if any(t["attr"] == 6 for t in hit["tracks"]) else key] = hit
    return dict(hit)


def legacy_clip(comp):
    """A legacy Animation component's own clip (played as it is enabled), in _sample_clip's layout: position, rotation,
    euler and scale curves, m_IsActive, and the colour channels of a SpriteRenderer or a TextMeshPro text (attr 7)."""
    import zlib
    t = comp.object_reader.read_typetree()
    if not t.get("m_Enabled", 1) or not t.get("m_PlayAutomatically", True) or not t["m_Animation"]["m_PathID"]:
        return None
    clip = comp.m_Animation.read().object_reader.read_typetree()
    if not clip.get("m_Legacy"):
        return None

    def at(keys, x, k):
        """The curve at time x (cubic Hermite between the keys, stepped on an infinite slope)."""
        v = (lambda q: q) if k is None else (lambda q: q[k])
        if x <= keys[0]["time"]:
            return float(v(keys[0]["value"]))
        for a, b in zip(keys, keys[1:]):
            if x < b["time"]:
                d = b["time"] - a["time"]
                u, m0, m1 = (x - a["time"]) / d, v(a["outSlope"]) * d, v(b["inSlope"]) * d
                p0, p1 = v(a["value"]), v(b["value"])
                if not (math.isfinite(m0) and math.isfinite(m1)):
                    return float(p0)
                return float((2 * u**3 - 3 * u**2 + 1) * p0 + (u**3 - 2 * u**2 + u) * m0 + (3 * u**2 - 2 * u**3) * p1 + (u**3 - u**2) * m1)
        return float(v(keys[-1]["value"]))

    curves = []  # (path, attr, [(keys, component)], channels)
    for field, attr, comps in (("m_PositionCurves", 1, "xyz"), ("m_RotationCurves", 2, "xyzw"), ("m_ScaleCurves", 3, "xyz"), ("m_EulerCurves", 4, "xyz")):
        for c in clip.get(field) or []:
            if c["curve"]["m_Curve"]:
                curves.append((c["path"], attr, [(c["curve"]["m_Curve"], k) for k in comps], None))
    colors, places = {}, {}
    for c in clip.get("m_FloatCurves") or []:
        keys, name = c["curve"]["m_Curve"], c["attribute"]
        if not keys:
            continue
        if c["classID"] == 1 and name == "m_IsActive":
            curves.append((c["path"], 5, [(keys, None)], None))
        elif name[:-1] in ("m_Color.", "m_fontColor.") and name[-1] in "rgba":
            colors.setdefault(c["path"], []).append(("rgba".index(name[-1]), keys))
        elif name in ("m_AnchoredPosition.x", "m_AnchoredPosition.y"):
            places.setdefault(c["path"], []).append(("xy".index(name[-1]), keys))
    for of, attr in ((colors, 7), (places, 8)):
        for path, chans in of.items():
            curves.append((path, attr, [(k, None) for _, k in chans], [ch for ch, _ in chans]))
    if not curves:
        return None
    length = max(keys[-1]["time"] for _, _, cs, _ in curves for keys, _ in cs)
    n = max(1, int(round(length * 60)))
    tracks = []
    for path, attr, cs, ch in curves:
        tr = {"path": zlib.crc32(path.encode()), "attr": attr, "samples": [[at(keys, f / 60, k) for keys, k in cs] for f in range(n + 1)]}
        if ch is not None:
            tr["ch"] = ch
        tracks.append(tr)
    # (WrapMode 2 Loop, the component's own over the clip's; 0 Default and 1 Once play it once.)
    return {"len": length, "loop": (t.get("m_WrapMode") or clip.get("m_WrapMode")) == 2, "speed": 1.0, "tracks": tracks}


def animator_clip(an, out_tex=None):
    """The Animator's entry state's clip sampled every 1/60 s: {len, loop, speed, tracks [{path
    hash, attr (1 position, 2 rotation, 3 scale, 4 euler, 5 active, 6 sprite), samples}]}, and,
    with more than one state or an exit, its state machine: `states` [{len, loop, speed, tracks,
    exit [normalized exit time, next state]}], `entry` (the Entry transition's state) and `param`
    {value: state} (AnyState transitions on the int parameter Equals value: what
    UnityDisplayNode.set_AnimationState drives). An exit transition to Exit (30000 / 30001)
    returns to `entry`. export_root resolves the paths to nodes."""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    from mecanim_clip import Clip
    if not an.m_Controller or not an.m_Controller.path_id:
        return None
    ctl = an.m_Controller.read()
    # An AnimatorOverrideController (Mermonkey's tentacles) has no states of its own: its base
    # controller's, with clips swapped.
    overrides = {}
    if ctl.object_reader.type.name == "AnimatorOverrideController":
        overrides = {o.m_OriginalClip.path_id: o.m_OverrideClip for o in ctl.m_Clips if o.m_OverrideClip.path_id}
        ctl = ctl.m_Controller.read()
    ct = ctl.object_reader.read_typetree()
    machines = ct["m_Controller"]["m_StateMachineArray"]
    # A controller with no states plays nothing (Aurora).
    if not machines or not machines[0]["data"]["m_StateConstantArray"]:
        return None
    sm = machines[0]["data"]
    clips = ctl.m_AnimationClips
    entry = sm.get("m_DefaultState", 0)
    for sel in sm.get("m_SelectorStateConstantArray", []):
        sd = sel["data"]
        if sd.get("m_IsEntry") and sd["m_TransitionConstantArray"]:
            d = sd["m_TransitionConstantArray"][0]["data"]["m_Destination"]
            if d < len(sm["m_StateConstantArray"]):
                entry = d
    states = []
    for sc in sm["m_StateConstantArray"]:
        st = sc["data"]
        ci = 0
        if st.get("m_BlendTreeConstantArray"):
            ci = st["m_BlendTreeConstantArray"][0]["data"]["m_NodeArray"][0]["data"]["m_ClipID"]
        if ci >= len(clips):
            states.append(None)
            continue
        cobj = overrides.get(clips[ci].path_id, clips[ci]).read()
        smp = _clip_samples(cobj, out_tex or os.path.join(OUT, "_tex"), Clip)
        smp["speed"] = st.get("m_Speed", 1.0)
        ex = next((t["data"] for t in st["m_TransitionConstantArray"]
                   if t["data"].get("m_HasExitTime") and not t["data"]["m_ConditionConstantArray"]), None)
        if ex is not None:
            d = ex["m_DestinationState"]
            smp["exit"] = [ex.get("m_ExitTime", 1.0), entry if d >= 30000 else d]
            # The crossfade into it, in seconds (a share of this state's length unless fixed).
            fade = ex.get("m_TransitionDuration", 0.0) * (1.0 if ex.get("m_HasFixedDuration", True) else smp["len"])
            if fade > 0.0:
                smp["fade"] = fade
        # The transitions it leaves by while the int parameter Equals a value: {value: [next state, crossfade s]}.
        when = {}
        for t in (t["data"] for t in st["m_TransitionConstantArray"]):
            conds = t["m_ConditionConstantArray"]
            if len(conds) == 1 and conds[0]["data"]["m_ConditionMode"] == 6 and not t.get("m_HasExitTime"):
                d = t["m_DestinationState"]
                fade = t.get("m_TransitionDuration", 0.0) * (1.0 if t.get("m_HasFixedDuration", True) else smp["len"])
                when.setdefault(str(int(conds[0]["data"]["m_EventThreshold"])), [entry if d >= 30000 else d, max(fade, 0.0)])
        if when:
            smp["when"] = when
        states.append(smp)
    if entry >= len(states) or states[entry] is None:
        return None
    param = {}
    for t in sm.get("m_AnyStateTransitionConstantArray", []):
        td = t["data"]
        conds = td["m_ConditionConstantArray"]
        # ConditionMode 6: Equals.
        if len(conds) == 1 and conds[0]["data"]["m_ConditionMode"] == 6 and td["m_DestinationState"] < len(states):
            param[str(int(conds[0]["data"]["m_EventThreshold"]))] = td["m_DestinationState"]
    first = states[entry]
    out = {"len": first["len"], "loop": first["loop"], "speed": first["speed"], "tracks": first["tracks"]}
    if len(states) > 1 or "exit" in first:
        out["states"] = [x or {"len": 0.0, "loop": False, "speed": 1.0, "tracks": []} for x in states]
        out["entry"] = entry
        out["param"] = param
    return out


# (And the mesh projectiles that carry sprites, every one of the 58.2 display plans exported as a mesh: the traps' blinking light and beam (real
# vb_EngineerMonkey_005) and the sentry's. The model exporter takes the meshes only.)
SPRITE_PROJ_EFFECTS = {"proj_BallLightning", "proj_ChristmasBallLightning"} | {f"proj_{n}" for n in (
    "BloonTrapTrap", "XXLBloonTrap", "BloonTrapTrapCoffin", "XXLBloonTrapTrapCoffin", "SentryParagonTurretExhaust")}


def trail_line(o, out_tex):
    """A TrailRenderer: how long its points last, their least distance, the width and colour from its head to its end, its
    material (as a particle system's trail material). None: off, or nothing to draw."""
    t = o.read_typetree()
    if not t.get("m_Enabled", 1) or not t.get("m_Emitting", True) or t.get("m_Time", 0) <= 0 or not t.get("m_Materials"):
        return None
    mat = trail_material(o, t["m_Materials"][0], out_tex)
    if not mat:
        return None
    q = t["m_Parameters"]
    return {"time": t["m_Time"], "min_dist": t["m_MinVertexDistance"], "tex_mode": q.get("textureMode", 0), "align": q.get("alignment", 0),
            "width": {"m": 1, "s": q["widthMultiplier"], "lo": 0.0, "c": keys(q["widthCurve"]), "c0": []},
            "color": grad(q["colorGradient"]), "layer": t.get("m_SortingLayer", 0), "order": t.get("m_SortingOrder", 0), "material": mat}


def sorting_group(c):
    """Whether this component is a LodGroup that adds a SortingGroup to its display."""
    if c.object_reader.type.name != "MonoBehaviour" or not (c.m_Script and c.m_Script.path_id):
        return False
    return c.m_Script.read().m_ClassName == "LodGroup" and not c.object_reader.read_typetree().get("dontAddSortingGroup")


def export_root(env, root, name, root_tr=None, prefab=None, parts=True):
    # Script classes live in the monoscripts bundle: a caller with its own env (the home event effects) has not
    # loaded it, and every class lookup below needs it.
    mono = glob.glob(os.path.join(AA, "*_monoscripts_*.bundle"))
    if mono and not any("_monoscripts_" in str(k) for k in env.files):
        env.load_file(mono[0])
    """Writes <OUT>/<name>/effect.json for the particle systems under GameObject `root`;
    `root_tr` overrides the root node's transform (scene objects: their world rotation / scale).
    `parts`: also its sprites and meshes, for a standalone effect prefab; a projectile's, tower
    tier's or map's own models are drawn by their renderers (here they would draw twice), so
    those keep only their particle systems and animators."""
    # (Druid Ball Lightning: the projectile's glass ball is a SpriteRenderer (`Ball`, scaled up by its animator) of the effect
    # prefab itself, which the projectile's model export doesn't carry.)
    if parts is False and name in SPRITE_PROJ_EFFECTS:
        parts = "sprites"
    out_dir = os.path.join(OUT, name)
    systems = []

    def comps(go):
        return [(c.read() if hasattr(c, "read") else c.component.read()) for c in go.m_Components]

    def walk(go, parent_path):
        cs = comps(go)
        tr = next(c for c in cs if c.object_reader.type.name in ("Transform", "RectTransform"))
        node = {"name": go.m_Name, "active": bool(go.m_IsActive), "pos": vec(tr.m_LocalPosition.__dict__) if hasattr(tr.m_LocalPosition, "__dict__") else
                [tr.m_LocalPosition.x, tr.m_LocalPosition.y, tr.m_LocalPosition.z],
                "rot": [tr.m_LocalRotation.x, tr.m_LocalRotation.y, tr.m_LocalRotation.z, tr.m_LocalRotation.w],
                "scale": [tr.m_LocalScale.x, tr.m_LocalScale.y, tr.m_LocalScale.z], "parent": parent_path}
        if tr.object_reader.type.name == "RectTransform" and tr.m_Father and tr.m_Father.path_id:
            # Under a plain Transform (no parent rect) with point anchors, Unity places a
            # RectTransform at its anchoredPosition (the serialized localPosition can be stale).
            rt = tr.object_reader.read_typetree()
            if tr.m_Father.read().object_reader.type.name == "Transform" and rt["m_AnchorMin"] == rt["m_AnchorMax"]:
                node["pos"][0], node["pos"][1] = rt["m_AnchoredPosition"]["x"], rt["m_AnchoredPosition"]["y"]
        ps = next((c for c in cs if c.object_reader.type.name == "ParticleSystem"), None)
        pr = next((c for c in cs if c.object_reader.type.name == "ParticleSystemRenderer"), None)
        if parent_path is None and root_tr is not None:
            # (`own`: its own scale without its parents', all a system with Local scaling takes: Ancient Portal's glows.)
            own, over = node["scale"], root_tr.get("scale")
            node.update(root_tr)
            if over and any(abs(a - b) > 1e-4 for a, b in zip(own, over)):
                node["own"] = own
        idx = len(systems)
        systems.append(node)
        by_go[go.object_reader.path_id] = idx
        by_tr[tr.object_reader.path_id] = idx
        if ps is not None:
            by_ps[ps.object_reader.path_id] = idx
            node["system"] = system(ps.object_reader, os.path.join(out_dir, "tex"), env)
            node["renderer"] = renderer(pr.object_reader, os.path.join(out_dir, "tex")) if pr else None
        # A TrailRenderer (the rockets', the Juggernaut's burning trail, the scrapper's jets): a ribbon behind the node.
        lr = next((c for c in cs if c.object_reader.type.name == "TrailRenderer"), None)
        if lr is not None:
            ln = trail_line(lr.object_reader, os.path.join(out_dir, "tex"))
            if ln:
                node["line"] = ln
        # Sprites, meshes and their animation (NK animators, an Animator's clip): drawn by
        # particles.rs beside the particle systems.
        sr = next((c for c in cs if c.object_reader.type.name == "SpriteRenderer"), None)
        mf = next((c for c in cs if c.object_reader.type.name == "MeshFilter"), None)
        mr = next((c for c in cs if c.object_reader.type.name == "MeshRenderer"), None)
        # A Unity SortingGroup on the node: what is under it sorts against everything else by the group's layer and order ('Immune':
        # its text on Default, its group on OverlayEffects), among itself by its own.
        sg = next((c for c in cs if c.object_reader.type.name == "SortingGroup"), None)
        sg = sg if sg is not None and sg.object_reader.read_typetree().get("m_Enabled", 1) else None
        if sg is not None:
            g = sg.object_reader.read_typetree()
            node["group"] = [g.get("m_SortingLayer", 0), g.get("m_SortingOrder", 0)]
        # (The Bloonscrapper's jet flames: some on Default in a group of layer 5.)
        up = idx
        while up is not None and "group" not in systems[up]:
            up = systems[up]["parent"]
        if up is not None and node.get("renderer"):
            node["renderer"]["layer"] = systems[up]["group"][0]
        try:
            # (A look's round shadow is the model's: shadow.png.)
            if sr is not None and parts and not (parts == "look" and "radialshadow" in go.m_Name.lower()):
                sn = sprite_node(sr, os.path.join(out_dir, "tex"))
                if sn:
                    node["sprite"] = sn
            if mf is not None and mr is not None and parts is True:
                os.makedirs(out_dir, exist_ok=True)
                mn = mesh_node(mf, mr, out_dir)
                if mn:
                    node["mesh_part"] = mn
            for c in cs:
                tn = c.object_reader.type.name
                if tn == "MonoBehaviour":
                    sc = c.m_Script.read().m_ClassName if c.m_Script and c.m_Script.path_id else ""
                    if parts is True and sc in ("TextMeshPro", "NK_TextMeshPro"):
                        node["text"] = text_node(c.object_reader.read_typetree(), tr, sg if sg is not None else mr)
                    if sc == "OffsetTowardsCamera":
                        # (One switched off never moves its node: the MAD's rockets' SmokeTrail lies on the ground.)
                        t = c.object_reader.read_typetree()
                        if t.get("m_Enabled", 1):
                            node["toward_camera"] = t.get("offset", 0.0)
                    if sc == "FullScreenEffectLayout":
                        t = c.object_reader.read_typetree()
                        cfg = t.get("config") or {}
                        y = 0.0
                        if cfg.get("m_PathID"):
                            y = c.config.read().object_reader.read_typetree().get("yOffsetDist", 0.0)
                        # Transform path ids (resolved to node indices below).
                        node["fs_layout"] = {"y": y, "targets": [x.get("m_PathID", 0) for k in ("leftAlignTargets", "rightAlignTargets") for x in t.get(k) or []]}
                    if sc in CUSTOM_ANIMS:
                        a = anim_node(c.object_reader.read_typetree())
                        a["kind"] = CUSTOM_ANIMS[sc]
                        node.setdefault("anims", []).append(a)
                    if sc == "CustomFlyoverAnimator":
                        node.setdefault("anims", []).append(fly_node(c.object_reader.read_typetree()))
                    # (Only a standalone effect's: a projectile's or tower's own model plays these itself. And the pictures of the sprites such an
                    # effect draws: Ball Lightning's glass ball has eight.)
                    if parts is True and sc in ("CustomMoveAnimator", "CustomRotationSimple", "CustomSpriteFrameAnimator") or (
                            parts == "sprites" and name in SPRITE_PROJ_EFFECTS and sc == "CustomSpriteFrameAnimator"):
                        t = c.object_reader.read_typetree()
                        node.setdefault("anims", []).append(move_node(t) if sc == "CustomMoveAnimator" else spin_node(t) if sc == "CustomRotationSimple"
                                                            else frames_node(t, c.object_reader.assets_file.objects, os.path.join(out_dir, "tex")))
                    if parts is True and sc == "PlayableAnimatorSimple":
                        t = c.object_reader.read_typetree()
                        if t.get("m_Enabled", 1) and t["animationClip"]["m_PathID"] and not t.get("dontPlayOnInit"):
                            simple.append((idx, t["animator"]["m_PathID"], c, t))
                elif tn == "Animation":
                    # (The legacy component: the rise and fade of the texts, CashUp's TextFloatUp.)
                    cl = legacy_clip(c)
                    if cl:
                        node["clip"] = cl
                elif tn == "Animator":
                    by_an[c.object_reader.path_id] = idx
                    # A clip that can't be read mustn't lose the node's meshes and sprites.
                    try:
                        cl = animator_clip(c, os.path.join(out_dir, "tex"))
                    except Exception as e:
                        print("  node", go.m_Name, "clip not exported:", type(e).__name__, e, flush=True)
                        cl = None
                    if cl:
                        # (AnimatorUpdateMode.UnscaledTime: by the real clock, not the game's speed.)
                        if getattr(c, "m_UpdateMode", 0) == 2:
                            cl["unscaled"] = True
                        node["clip"] = cl
        except Exception as e:
            import traceback
            at = traceback.extract_tb(e.__traceback__)
            where = next((f"{f.name}:{f.lineno}" for f in reversed(at) if f.filename.endswith("export_particles.py")), "?")
            print("  node", go.m_Name, "parts not exported:", type(e).__name__, e, "at", where, flush=True)
        for ch in tr.m_Children:
            walk(ch.read().m_GameObject.read(), idx)

    by_go = {}
    by_ps = {}
    by_tr = {}
    by_an = {}
    simple = []
    walk(root, None)
    # PlayableAnimatorSimple.Init (@0x1818739a0): its Animator (unset: the one beside it) loses its
    # controller and plays the component's one clip.
    for i, an, c, t in simple:
        i = by_an.get(an) if an else i if i in by_an.values() else None
        if i is None:
            continue
        sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
        from mecanim_clip import Clip
        cl = _clip_samples(c.animationClip.read(), os.path.join(out_dir, "tex"), Clip)
        cl["speed"] = t.get("playbackSpeed", 1.0)
        systems[i]["clip"] = cl
    # FullScreenEffectLayout targets: Transform path ids -> node indices (outside: dropped).
    for n in systems:
        if "fs_layout" in n:
            n["fs_layout"]["targets"] = [by_tr[x] for x in n["fs_layout"]["targets"] if x in by_tr]
    # Sub-emitters: ParticleSystem path ids -> node indices (outside this prefab: dropped).
    for n in systems:
        sy = n.get("system")
        if sy and sy.get("sub"):
            sy["sub"] = [dict(e, emitter=by_ps[e["emitter"]]) for e in sy["sub"] if e["emitter"] in by_ps]
    # NK animator targets: GameObject path ids -> node indices (the component's own node if unset).
    for i, n in enumerate(systems):
        for a in n.get("anims", []):
            a["target"] = by_go.get(a["target"], i)
            if "face" in a:
                # (From Awake on: before its first update it is at the start already.)
                systems[a["target"]].update(rot=a.pop("face"), pos=a["start"])
    # Animator tracks: path hashes (CRC32 of the path below the Animator's node) -> node indices.
    import zlib
    for i, n in enumerate(systems):
        if "clip" not in n:
            continue
        paths = {zlib.crc32(b""): i}

        def below(j, path):
            for k, m in enumerate(systems):
                if m["parent"] == j:
                    pth = (path + "/" if path else "") + m["name"]
                    paths[zlib.crc32(pth.encode())] = k
                    below(k, pth)

        below(i, "")
        n["clip"]["tracks"] = [dict(t, node=paths[t["path"]]) for t in n["clip"]["tracks"] if t["path"] in paths]
        for st in n["clip"].get("states", []):
            st["tracks"] = [dict(t, node=paths[t["path"]]) for t in st["tracks"] if t["path"] in paths]
    os.makedirs(out_dir, exist_ok=True)
    # UnityDisplayNode.Initialize (Steam build @0x181514830): a display is a sprite (faces the
    # camera: RotationCache's Euler(60, 0, -angle) for its rotation) when its root has an enabled
    # SpriteRenderer (or a certain tag, not exported), else 3D (AngleAxis(angle, up)).
    rsr = next((c for c in [(x.read() if hasattr(x, "read") else x.component.read()) for x in root.m_Components]
                if c.object_reader.type.name == "SpriteRenderer"), None)
    sprite_root = bool(rsr is not None and rsr.object_reader.read_typetree().get("m_Enabled", 1))
    # LodGroup.Setup (58.2 @0x181870b60) adds a SortingGroup unless dontAddSortingGroup: its renderers then sort by the hierarchy.
    group = any(sorting_group(x.read() if hasattr(x, "read") else x.component.read()) for x in root.m_Components)
    write_effect_json({"prefab": prefab or name, "sprite_display": sprite_root, **({"sorting_group": True} if group else {}), "nodes": systems}, os.path.join(out_dir, "effect.json"))
    unsup = sorted({u for n in systems for u in n.get("system", {}).get("unsupported", [])})
    print(prefab or name, "->", len([n for n in systems if "system" in n]), "systems", "unsupported:", unsup)
    # (A display of sprites and no particle system, the Ice Monkey's ArcticWindSnow rings, is an effect too.)
    return len([n for n in systems if "system" in n or "line" in n or (parts is True and "mesh_part" in n) or (parts and "sprite" in n)])


_ENVS = {}
# "@file": one prefab path per line.
PREFABS = [l.strip() for p in PREFABS for l in (open(p[1:]) if p.startswith("@") else [p]) if l.strip()]
TIERS = [p[6:] for p in sorted(PREFABS, key=lambda p: (INDEX.get(p, ""), p)) if p.startswith("tiers:")]
for p in sorted(PREFABS, key=lambda p: (INDEX.get(p.rsplit(":", 1)[-1], ""), p)):
    if p.startswith("tiers:"):
        # All the towers at once, where the first was (each still its own json and failure).
        if TIERS:
            export_tiers(TIERS)
            TIERS = []
        continue
    try:
        export(p)
    except Exception as e:  # one broken prefab must not stop the rest
        print(p, "-> FAIL", type(e).__name__, e, flush=True)
