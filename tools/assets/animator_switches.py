"""The objects of a scene that start switched off and that one of its Animators can switch on: GameObjects whose m_IsActive a clip of
the Animator's controller binds (One Two Tree's speech bubbles and the gift box over a bought plot, Bloody Puddles' helicopter, Sunset
Gulch's signal lights). They are exported switched off (export_model.py), shown by the animation (export_map_motion.py), and the effects
under them (export_particles.py) play while they are on (particles.rs follow_rigs)."""
import zlib

M_ISACTIVE = 2086281974  # crc32("m_IsActive")


def switched_paths(clip):
    """The path hashes of the GameObjects whose m_IsActive the clip (type tree) binds."""
    return {b["path"] & 0xFFFFFFFF for b in clip["m_ClipBindingConstant"]["genericBindings"]
            if b["attribute"] & 0xFFFFFFFF == M_ISACTIVE and b["typeID"] == 1}


def animated_roots(env, resolve):
    """{(scene file, GameObject path id)}; `resolve`: (assets file, PPtr) -> object or None."""
    roots, clips = set(), {}

    def controller_clips(ctl):
        key = (ctl.assets_file.name, ctl.path_id)
        if key not in clips:
            clips[key] = out = set()
            t = ctl.read_typetree()
            if ctl.type.name == "AnimatorOverrideController":
                refs, base = [x["m_OverrideClip"] for x in t["m_Clips"]], resolve(ctl.assets_file, t["m_Controller"])
                if base is not None:
                    out |= controller_clips(base)
            else:
                refs = t["m_AnimationClips"]
            for r in refs:
                clip = resolve(ctl.assets_file, r) if r["m_PathID"] else None
                if clip is not None:
                    out |= switched_paths(clip.read_typetree())
        return clips[key]

    for o in env.objects:
        if o.type.name != "Animator" or o.assets_file.name.endswith(".sharedAssets"):
            continue
        a, af = o.read_typetree(), o.assets_file
        ctl = resolve(af, a["m_Controller"]) if a.get("m_Enabled", 1) and a["m_Controller"]["m_PathID"] else None
        bound = controller_clips(ctl) if ctl is not None else None
        if not bound:
            continue
        # The nodes below the Animator, by path; from its avatar's root when that lies further down (export_map_motion.py).
        go = af.objects[a["m_GameObject"]["m_PathID"]].read_typetree()
        root = next(c["component"]["m_PathID"] for c in go["m_Component"] if af.objects[c["component"]["m_PathID"]].type.name in ("Transform", "RectTransform"))
        nodes, stack = {}, [(root, "")]
        while stack:
            tid, path = stack.pop()
            t = af.objects[tid].read_typetree()
            g = t["m_GameObject"]["m_PathID"]
            nodes.setdefault(path, g)
            for c in t["m_Children"]:
                child = af.objects[c["m_PathID"]].read_typetree()["m_GameObject"]["m_PathID"]
                stack.append((c["m_PathID"], f"{path}/{af.objects[child].read_typetree()['m_Name']}".lstrip("/")))
        for base in ["", *sorted((p for p in nodes if p), key=lambda p: p.count("/"))] if a["m_Avatar"]["m_PathID"] else [""]:
            hit = {g for p, g in nodes.items() if (not base or p.startswith(base + "/")) and zlib.crc32(p[len(base):].lstrip("/").encode()) in bound}
            if hit:
                roots |= {(af.name, g) for g in hit if not af.objects[g].read_typetree().get("m_IsActive", 1)}
                break
    return roots
