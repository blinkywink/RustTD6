"""Every sound the install's components and animation events play, for tools/assets/sound_coverage.py's --anim."""
import gc, glob, json, os, sys
import UnityPy

UnityPy.config.FALLBACK_UNITY_VERSION = "2022.3.0f1"
# usage: python -I tools/assets/sound_anim_scan.py <game install> <local_extracted> <out.json>   (reads only; needs several GB of memory)
GAME = sys.argv[1] + "/BloonsTD6_Data/StreamingAssets/aa/StandaloneWindows64"
ROOT, OUT = sys.argv[2], sys.argv[3]
WANT = {"AnimationEventAudio", "AnimationAudio", "PlayInteractableAudio", "PlaySoundOnDrag", "BossRushWorldAudio"}
index = {c.lower(): v for c, v in json.load(open(ROOT + "/audio/clip_index.json")).items()}
mono = sorted(glob.glob(GAME + "/Full/*_monoscripts_*.bundle"))
bundles, seen = [], set()
for half in ("Full", "Half"):
    for p in sorted(glob.glob(f"{GAME}/{half}/*.bundle")):
        n = os.path.basename(p)
        if n not in seen and not n.startswith(("audio", "music")) and "_monoscripts_" not in n:
            seen.add(n)
            bundles.append(p)
out = {"behaviours": [], "events": [], "failed": []}
done = 0
for path in bundles:
    done += 1
    if os.path.getsize(path) > 900e6:
        out["failed"].append([os.path.basename(path), "too big", os.path.getsize(path)])
        continue
    try:
        env = UnityPy.load(path, *mono)
        files = {}
        for f in env.files.values():
            for sf in [f, *getattr(f, "files", {}).values()]:
                if getattr(sf, "objects", None) and getattr(sf, "name", None):
                    files[sf.name.lower()] = sf

        def resolve(sf, p):
            fid, pid = p["m_FileID"], p["m_PathID"]
            if not pid:
                return None
            s = sf if not fid else files.get(sf.externals[fid - 1].path.lower().rsplit("/", 1)[-1])
            return s.objects.get(pid) if s else None

        def clip(sf, p):
            if not p or not p.get("m_PathID"):
                return None
            o = resolve(sf, p)
            if o is not None:
                return o.peek_name()
            if not p["m_FileID"]:
                return None
            cab = sf.externals[p["m_FileID"] - 1].path.lower().rsplit("/", 1)[-1]
            return index.get(cab, {}).get(str(p["m_PathID"]), f"?{cab}:{p['m_PathID']}")

        name = os.path.basename(path)
        prefab = {}
        for cp, o in env.container.items():
            prefab[o.path_id] = cp

        def goname(sf, t):
            g = resolve(sf, t.get("m_GameObject") or {"m_FileID": 0, "m_PathID": 0})
            if g is None:
                return "", ""
            gt = g.read_typetree()
            names, root = [gt["m_Name"]], g
            for c in gt["m_Component"]:
                co = resolve(g.assets_file, c["component"])
                if co is not None and co.type.name in ("Transform", "RectTransform"):
                    tr = co
                    for _ in range(40):
                        tt = tr.read_typetree()
                        par = resolve(tr.assets_file, tt["m_Father"])
                        root = resolve(tr.assets_file, tt["m_GameObject"])
                        if par is None:
                            break
                        tr = par
                        names.append(resolve(par.assets_file, par.read_typetree()["m_GameObject"]).peek_name())
            return "/".join(reversed(names)), prefab.get(root.path_id, "")

        mine = {}
        scripts = {}
        for o in env.objects:
            if o.type.name != "MonoBehaviour":
                continue
            try:
                head = o.read_typetree() if o.byte_size < 20000 else None
            except Exception:
                continue
            if head is None:
                continue
            s = head.get("m_Script") or {}
            key = (o.assets_file.name, s.get("m_FileID"), s.get("m_PathID"))
            if key not in scripts:
                so = resolve(o.assets_file, s) if s else None
                scripts[key] = so.read_typetree()["m_ClassName"] if so else None
            cls = scripts[key]
            if cls not in WANT:
                continue
            clips = {}
            for k, v in head.items():
                if k in ("m_Script", "m_GameObject"):
                    continue
                if isinstance(v, dict) and set(v) == {"m_FileID", "m_PathID"}:
                    c = clip(o.assets_file, v)
                    if c:
                        clips[k] = c
                elif isinstance(v, list) and v and isinstance(v[0], dict) and set(v[0]) == {"m_FileID", "m_PathID"}:
                    clips[k] = [clip(o.assets_file, x) for x in v]
            rest = {k: v for k, v in head.items() if k not in clips and k not in ("m_Script", "m_GameObject", "m_Name", "m_Enabled")}
            go, pf = goname(o.assets_file, head)
            rec = {"bundle": name, "class": cls, "go": go, "prefab": pf, "clips": clips, "fields": rest, "controllers": []}
            mine[(o.assets_file.name, o.path_id)] = rec
            out["behaviours"].append(rec)
        # Which animator controller states hold the state behaviours, and who wears the controller.
        ctrls = {}
        for o in env.objects:
            if o.type.name != "AnimatorController":
                continue
            t = o.read_typetree()
            beh = t.get("m_StateMachineBehaviours") or []
            vec = t.get("m_StateMachineBehaviourVectorDescription") or {}
            hit = []
            for i, p in enumerate(beh):
                b = resolve(o.assets_file, p)
                if b is not None and (b.assets_file.name, b.path_id) in mine:
                    hit.append((i, mine[(b.assets_file.name, b.path_id)]))
            if not hit:
                continue
            tos = dict(t.get("m_TOS") or [])
            where = {}
            idx = vec.get("m_StateMachineBehaviourIndices") or []
            for key, rng in vec.get("m_StateMachineBehaviourRanges") or []:
                for j in range(rng["m_StartIndex"], rng["m_StartIndex"] + rng["m_Count"]):
                    state = key.get("m_StateID")
                    where.setdefault(idx[j], []).append(tos.get(state, str(state)))
            for i, rec in hit:
                rec["controllers"].append([t["m_Name"], where.get(i, [])])
            ctrls[(o.assets_file.name, o.path_id)] = [r for _, r in hit]
        if ctrls:
            for o in env.objects:
                if o.type.name != "Animator":
                    continue
                t = o.read_typetree()
                c = resolve(o.assets_file, t["m_Controller"])
                if c is not None and (c.assets_file.name, c.path_id) in ctrls:
                    go, pf = goname(o.assets_file, t)
                    for rec in ctrls[(c.assets_file.name, c.path_id)]:
                        rec.setdefault("worn", []).append(pf or go)
        for o in env.objects:
            if o.type.name != "AnimationClip":
                continue
            try:
                t = o.read_typetree()
            except Exception:
                continue
            for e in t.get("m_Events") or []:
                if any(w in e["functionName"].lower() for w in ("sound", "audio", "sfx")):
                    p = e.get("objectReferenceParameter") or {}
                    out["events"].append([name, t["m_Name"], round(e["time"], 3), e["functionName"], e.get("data") or "",
                                          clip(o.assets_file, p), e.get("intParameter"), prefab.get(o.path_id, "")])
    except Exception as e:
        out["failed"].append([os.path.basename(path), repr(e)[:200]])
    env = files = mine = None
    gc.collect()
    if done % 25 == 0 or done == len(bundles):
        json.dump(out, open(OUT, "w"))
        print(done, len(bundles), len(out["behaviours"]), len(out["events"]), len(out["failed"]), flush=True)
