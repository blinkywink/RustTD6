"""Writes states.json next to each exported tower model: the clip names of its
MonkeyAnimationController.animationStatesByIndex, in order. Weapon.SetAnimation(n) (VERIFIED-DECOMP
@0x180c51220) picks state n; AlternateAnimation.ProjectilesCreated (@0x180c68ff0) sets
emissionCount % states + originState + 1, Weapon.Process (@0x180c50670) weaponModel.animation.

  python -I tools/assets/export_anim_states.py <game dir> [model folder filter | model folder...]
  python -I tools/assets/export_anim_states.py <game dir> --new

--new (setup's `finish`): only the models exported since. An update that writes a model again loses mark_bare's marks: they
are put back from models/bare_parts.json, without the game's files. A model that isn't in it, or has other materials now,
is done from its prefab.
"""
import glob
import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import UnityPy  # noqa: E402
from export_cache import PrefabIndex  # noqa: E402

GAME = sys.argv[1]
NEW = sys.argv[2:3] == ["--new"]
ONLY = sys.argv[2] if len(sys.argv) == 3 and not NEW else None
FOLDERS = {os.path.normpath(a) for a in sys.argv[2:]} if len(sys.argv) > 3 else None
_argv = sys.argv
sys.argv = [sys.argv[0], GAME, "local_extracted", "prefab", ""]  # export_model reads these on import
import export_model as em  # noqa: E402
sys.argv = _argv
L = Path("local_extracted")
AA = os.path.join(GAME, "BloonsTD6_Data", "StreamingAssets", "aa", "StandaloneWindows64", "Full")


def resolve(af, ptr):
    """An object pointer, external files included (export_model.resolve, as the model export)."""
    if not ptr or not ptr.get("m_PathID"):
        return None
    try:
        return em.resolve(af, ptr)
    except MemoryError:
        return None


def overrides_of(af, go_list):
    """The prefab's AnimatorOverrideController: original clip path id -> override clip, as
    export_animated.py applies it to the exported clips."""
    for go in go_list:
        for c in go["m_Component"]:
            o = af.objects.get(c["component"]["m_PathID"])
            if o is None or o.type.name != "Animator":
                continue
            ctrl = resolve(af, o.read_typetree().get("m_Controller"))
            if ctrl is None:
                continue
            t = ctrl.read_typetree()
            if "m_Clips" not in t:
                return {}
            out = {}
            for pair in t["m_Clips"]:
                orig = resolve(ctrl.assets_file, pair["m_OriginalClip"])
                over = resolve(ctrl.assets_file, pair["m_OverrideClip"])
                if orig is not None and over is not None:
                    out[orig.path_id] = over
            return out
    return {}


def all_gos(root):
    af = root.assets_file
    out, stack = [], [root.read_typetree()]
    while stack:
        go = stack.pop()
        out.append(go)
        for c in go["m_Component"]:
            o = af.objects.get(c["component"]["m_PathID"])
            if o is not None and o.type.name == "Transform":
                for ch in o.read_typetree()["m_Children"]:
                    to = af.objects.get(ch["m_PathID"])
                    if to is not None:
                        stack.append(af.objects[to.read_typetree()["m_GameObject"]["m_PathID"]].read_typetree())
    return out


def states_of(root):
    af = root.assets_file
    gos = all_gos(root)
    over = overrides_of(af, gos)
    for go in gos:
        for c in go["m_Component"]:
            o = af.objects.get(c["component"]["m_PathID"])
            if o is None or o.type.name != "MonoBehaviour":
                continue
            t = o.read_typetree()
            if "animationStates" in t and "placementConfigs" in t:
                # MonkeyAnimationController.WriteHighQualityAnimationIndices (VERIFIED-DECOMP
                # @0x1815272b0): animationStatesByIndex is animationStates, then placementConfigs,
                # attackIdleConfigs and IdleVariants; SetState(n) plays entry n (@0x1815264c0).
                out, flags = [], []
                for s in [x for k in ("animationStates", "placementConfigs", "attackIdleConfigs", "IdleVariants") for x in t.get(k, [])]:
                    co = resolve(af, s.get("animationClip"))
                    if co is not None:
                        co = over.get(co.path_id, co)
                    # (A clip that can't be resolved: None; the renderer then falls back to names.)
                    out.append(co.read_typetree()["m_Name"] if co is not None else None)
                    # PlayableAnimator.Play (@0x1815296e0): the playing clip's interruptibleBehaviour
                    # (0: a state of equal or higher priority interrupts it, 1: only a higher one,
                    # 2: any) decides whether a new state restarts at once or waits for its end.
                    flags.append([s.get("priority", 0), s.get("interruptibleBehaviour", 0), s.get("looping", 0)])
                return out, flags
    return None


def materials(meta):
    return sorted({p["material"] for p in meta.get("parts", []) if isinstance(p.get("material"), str)})


def mark(folder, meta, bare):
    """meta.json "stencil": false on the parts of these materials."""
    parts = [p for p in meta.get("parts", []) if p.get("material") in bare and p.get("stencil") is not False]
    if parts:
        for p in parts:
            p["stencil"] = False
        (folder / "meta.json").write_text(json.dumps(meta), encoding="utf-8")


def mark_again(folder, known):
    """Whether bare_parts.json's entry holds for this model; its marks are put back."""
    meta = json.loads((folder / "meta.json").read_text(encoding="utf-8"))
    if not known or known["materials"] != materials(meta):
        return False
    mark(folder, meta, known["bare"])
    return True


def mark_bare(folder, root):
    """meta.json "stencil": false on the parts whose material writes no stencil, so outlines show over them: NinjaKiwi/SimpleUnlitOutline's
    outline pass (ref 1, GreaterEqual) stays off the 2 only that shader's body writes and the blimps' 3 (the Sniper Paragon's gun over its
    own platform, whose material is a plain URP/Unlit)."""
    names = {}
    for go in all_gos(root):
        for c in go["m_Component"]:
            o = root.assets_file.objects.get(c["component"]["m_PathID"])
            if o is None or o.type.name not in ("MeshRenderer", "SkinnedMeshRenderer"):
                continue
            worn = []
            for ref in o.read_typetree()["m_Materials"]:
                mat = resolve(root.assets_file, ref)
                if mat is not None and mat.type.name == "Material":
                    mt = mat.read_typetree()
                    worn.append((mt["m_Name"], em.shader_name(mat, mt)))
            # (A material past the first draws the whole mesh again: Phayze's 3DMoabStencil marks his body, whose own shader doesn't. Real
            # vq5_Phayze 1500: a golden plane has no outline before him.)
            marks = any((s or "").startswith("NinjaKiwi/BTD6/3DMoab") for _, s in worn)
            for name, shader in worn:
                names.setdefault(name, set()).add(not marks and shader is not None and shader != "NinjaKiwi/SimpleUnlitOutline")
    bare = {n for n, v in names.items() if v == {True}}
    meta = json.loads((folder / "meta.json").read_text(encoding="utf-8"))
    mark(folder, meta, bare)
    return {"materials": materials(meta), "bare": sorted(bare & set(materials(meta)))}


def animator_states(root):
    """A Beast Handler's beast: a plain Animator whose AnyState transitions jump on the int "State" (Weapon.SetAnimation through
    CycleAnimation: 2 to 4 are its three bites). State 0 the entry's clip, state n the clip value n jumps to."""
    af = root.assets_file
    for go in all_gos(root):
        for c in go["m_Component"]:
            o = af.objects.get(c["component"]["m_PathID"])
            if o is None or o.type.name != "Animator":
                continue
            ctrl = resolve(af, o.read_typetree().get("m_Controller"))
            if ctrl is None:
                continue
            t, over = ctrl.read_typetree(), {}
            if "m_Clips" in t:
                for pair in t["m_Clips"]:
                    orig, to = resolve(ctrl.assets_file, pair["m_OriginalClip"]), resolve(ctrl.assets_file, pair["m_OverrideClip"])
                    if orig is not None and to is not None:
                        over[orig.path_id] = to
                ctrl = resolve(ctrl.assets_file, t["m_Controller"])
                t = ctrl.read_typetree()
            sm = t["m_Controller"]["m_StateMachineArray"][0]["data"]
            clips = [resolve(ctrl.assets_file, x) for x in t["m_AnimationClips"]]

            def name(i):
                tree = sm["m_StateConstantArray"][i]["data"].get("m_BlendTreeConstantArray") if i < len(sm["m_StateConstantArray"]) else None
                k = tree[0]["data"]["m_NodeArray"][0]["data"]["m_ClipID"] if tree else None
                co = clips[k] if k is not None and k < len(clips) else None
                return over.get(co.path_id, co).read_typetree()["m_Name"] if co is not None else None

            by = {}
            for tr in sm.get("m_AnyStateTransitionConstantArray", []):
                cs = tr["data"]["m_ConditionConstantArray"]
                if len(cs) == 1 and cs[0]["data"]["m_ConditionMode"] == 6:
                    by[int(cs[0]["data"]["m_EventThreshold"])] = name(tr["data"]["m_DestinationState"])
            if by:
                return [name(sm.get("m_DefaultState", 0))] + [by.get(k) for k in range(1, max(by) + 1)]
    return None


def main():
    paths = json.loads((L / "all_container_paths.json").read_text(encoding="utf-8"))
    by_name = {}
    for p in paths:
        if p.endswith(".prefab"):
            by_name.setdefault(p.rsplit("/", 1)[-1][:-7].strip().lower(), []).append(p)
    record = L / "models/bare_parts.json"
    try:
        known = json.loads(record.read_text(encoding="utf-8")) if NEW or ONLY or FOLDERS else {}
    except (OSError, ValueError):
        known = {}
    done = dict(known)
    jobs = {}  # bundle -> [(folder, container path)]
    for meta in glob.glob(str(L / "models" / "**" / "meta.json"), recursive=True):
        folder = Path(meta).parent
        if ONLY and ONLY not in str(folder) or FOLDERS and os.path.normpath(folder) not in FOLDERS:
            continue
        # (A model folder has "_" for the prefab name's spaces: "013-Desperado Variant" and 35 more of the Desperado's had no states.)
        name = folder.name.strip().lower()
        cand = sorted(by_name.get(name) or by_name.get(name.replace("_", " ")) or [])
        if not cand or NEW and mark_again(folder, known.get(folder.relative_to(L / "models").as_posix())):
            continue
        bundle = paths[cand[0]].rsplit("_", 1)[0]
        jobs.setdefault(bundle, []).append((folder, cand[0]))
    pi = PrefabIndex()
    n = 0
    for bundle, items in sorted(jobs.items()):
        files = glob.glob(os.path.join(AA, bundle + "*.bundle"))
        if not files:
            continue
        # (asset_references_assets_all is ~900 MB packed: its decompressed files in
        # local_extracted/_bundle_cache when there, as export_projectiles.load_bundle.)
        cached = [d for d in sorted(glob.glob(str(L / "_bundle_cache" / (glob.escape(os.path.basename(files[0])) + "-*")))) if os.path.isfile(os.path.join(d, ".complete"))]
        try:
            env = UnityPy.load(*[os.path.join(cached[0], f) for f in sorted(os.listdir(cached[0]))]) if cached else UnityPy.load(files[0])
        except MemoryError:
            print("out of memory:", bundle)
            continue
        em._envs[os.path.basename(files[0])] = env
        for folder, cpath in items:
            try:
                root = pi.root(env, cpath)
                done[folder.relative_to(L / "models").as_posix()] = mark_bare(folder, root)
                st = states_of(root)
                if st is None and ("Beast" in folder.name and "Projectile" not in folder.name and folder.parent.name in ("subtowers", "extra")
                                   or folder.name.startswith("SpiritTower") and folder.parent.name in ("air", "subtowers")):
                    beast = animator_states(root)
                    if beast is not None:
                        (folder / "states.json").write_text(json.dumps(beast), encoding="utf-8")
                        n += 1
                    continue
            except Exception as e:  # a prefab that isn't in this bundle's container
                print("skip", folder, e)
                continue
            if st is not None:
                st, flags = st
                (folder / "states.json").write_text(json.dumps(st), encoding="utf-8")
                # [priority, interruptibleBehaviour, looping] per state, same order.
                (folder / "state_flags.json").write_text(json.dumps(flags), encoding="utf-8")
                n += 1
        pi.bundles.clear()
        em._envs.clear()
    record.write_text(json.dumps(done, sort_keys=True), encoding="utf-8")
    print(n, "states.json written;", sum(map(len, jobs.values())), "models read")


if __name__ == "__main__":
    main()
