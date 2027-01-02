"""Everything a map scene does beyond its geometry, into local_extracted/maps/<key>/mechanics.json:
removeables (obstacles bought off the map), MapEvents with their triggers and actions, clickable
items, splitter rules, area buffs, and the scripts that animate props.

    python -I export_map_mechanics.py <game dir> <out dir (maps)> <map key> [...]

Generic on purpose: every game script on the map, with its serialized fields as the game has them,
so wiring a mechanic up needs no new export. A reference becomes
    {"go": id}             a GameObject in "nodes",
    {"comp": id}           a script in "components",
    {"type": "AnimationClip", "name": ...}   any other asset of the scene, by name, or
    {"file": cab, "id": path id, "name": ...}   an asset of another bundle (name when loaded).
Positions are Unity world space, as export_map.py's. Proprietary data: local use only.
"""
import glob
import json
import math
import os
import sys

import UnityPy

GAME, OUT, *KEYS = sys.argv[1:]
# Where clip_names finds the catalogue: beside the maps folder.
_AUDIO = {"maps": OUT}
# GameObject id -> its Transform's world (pos, rot, scale) as computed, unrounded (node() fills it).
RAW_WORLD = {}
AA = os.path.join(GAME, "BloonsTD6_Data", "StreamingAssets", "aa", "StandaloneWindows64", "Full")
# Serialized by Unity for every MonoBehaviour; nothing of the game's.
BOILERPLATE = {"m_ObjectHideFlags", "m_CorrespondingSourceObject", "m_PrefabInstance", "m_PrefabAsset",
               "m_EditorHideFlags", "m_GeneratorAsset", "m_Script", "m_EditorClassIdentifier", "m_Name",
               "m_GameObject", "m_Enabled"}
# Unity's own UI and text, and per-point data map.json already has.
SKIP_PREFIX = ("UnityEngine.", "TMPro.")
SKIP = {"Assets.Scripts.Unity.Map.PathPointInfo", "Assets.Scripts.Unity.Map.CurvedLineNodes",
        "Assets.Scripts.Unity.Map.PolyLineNodes", "Assets.Scripts.Unity.Map.BezierLineNodes"}
# Named assets worth a name in the file (a part's texture or mesh is the model export's).
NAMED = {"AnimationClip", "AudioClip", "Sprite", "Texture2D", "Material", "Mesh", "AnimatorController",
         "AnimatorOverrideController"}


def monoscripts():
    names = {}
    for f in glob.glob(os.path.join(AA, "*monoscripts*.bundle")):
        for o in UnityPy.load(f).objects:
            if o.type.name == "MonoScript":
                s = o.read()
                names[o.path_id] = (s.m_Namespace + "." if s.m_Namespace else "") + s.m_ClassName
    return names


def is_pptr(v):
    return isinstance(v, dict) and set(v) == {"m_FileID", "m_PathID"}


def qmul(a, b):
    return (a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
            a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
            a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
            a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2])


def qrot(q, v):
    u = q[:3]
    t = (2 * (u[1] * v[2] - u[2] * v[1]), 2 * (u[2] * v[0] - u[0] * v[2]), 2 * (u[0] * v[1] - u[1] * v[0]))
    return (v[0] + q[3] * t[0] + u[1] * t[2] - u[2] * t[1],
            v[1] + q[3] * t[1] + u[2] * t[0] - u[0] * t[2],
            v[2] + q[3] * t[2] + u[0] * t[1] - u[1] * t[0])


def short(c):
    return c["type"].rsplit(".", 1)[-1]


def ids(field):
    return [r["comp"] for r in field or [] if r and "comp" in r]


def comp_id(field):
    return (field or {}).get("comp")


def unity_refs(f, by, depth=0):
    """A MapEvent's (or MapActions') unityActions, those its TriggerMapActionsActions run too (PerformAction, VERIFIED-DECOMP
    58.2 @0x1812d1230: the wrapped MapActions' actions, then its unityActions)."""
    out = []
    for a in (by[i] for i in ids(f.get("actions")) if i in by):
        if short(a) == "TriggerMapActionsAction" and depth < 8 and comp_id(a["fields"].get("mapActions")) in by:
            out += unity_refs(by[comp_id(a["fields"]["mapActions"])]["fields"], by, depth + 1)
    return out + ids(f.get("unityActions"))


def under(go, root, nodes):
    while go in nodes:
        if go == root:
            return True
        go = nodes[go]["parent"]
    return False


def scene_path(go, nodes):
    """A GameObject's scene path ("Map/Environment/..."), as export_map_motion.py's rigs name theirs."""
    names = []
    while go in nodes:
        names.append(nodes[go]["name"])
        go = nodes[go]["parent"]
    return "/".join(reversed(names))


def active_in_hierarchy(go, nodes):
    while go in nodes:
        if not nodes[go].get("active", True):
            return False
        go = nodes[go]["parent"]
    return True


def active_below(go, root, nodes):
    """No object from `go` up to `root` (left out) is inactive: on whenever `root` is."""
    while go != root and go in nodes:
        if not nodes[go].get("active", True):
            return False
        go = nodes[go]["parent"]
    return True


def off_for_good(go, toggled, nodes):
    """Inactive in the scene through an object no map event switches on."""
    while go in nodes:
        if not nodes[go].get("active", True) and go not in toggled:
            return True
        go = nodes[go]["parent"]
    return False


def world_pos(nodes, go):
    """A scene object's world position. (The nodes carry it. Until 2026-12-29 the parents were added once more: 17 tap effects on
    Another Brick, Scrapyard, Sulfur Springs and Luminous Cove were off; what the simulation takes from here stood at a parent without a move.)"""
    n = nodes.get(go, nodes.get(str(go)))
    return list(n["pos"]) if n else [0.0, 0.0, 0.0]


def euler_quat(e):
    """Quaternion.Euler (degrees; Unity's Z, then X, then Y): [x, y, z, w]."""
    import math
    def axis(i, deg):
        q = [0.0, 0.0, 0.0, math.cos(math.radians(deg) / 2)]
        q[i] = math.sin(math.radians(deg) / 2)
        return q
    def mul(a, b):
        ax, ay, az, aw = a
        bx, by_, bz, bw = b
        return [aw * bx + ax * bw + ay * bz - az * by_, aw * by_ - ax * bz + ay * bw + az * bx,
                aw * bz + ax * by_ - ay * bx + az * bw, aw * bw - ax * bx - ay * by_ - az * bz]
    return mul(mul(axis(1, e["y"]), axis(0, e["x"])), axis(2, e["z"]))


def world_pose(go, nodes):
    """The GameObject's world position and rotation ([x, y, z, w]): mechanics.json's nodes carry them."""
    n = nodes.get(go) or {}
    return list(n.get("pos", [0.0, 0.0, 0.0])), list(n.get("rot", [0.0, 0.0, 0.0, 1.0]))


def sold_scripts(c, display, components, by, nodes):
    """Removeable `c`'s OnRemoveableSold scripts: those on its removeableObject or below it, then the
    unity actions of MapEvents with a RemoveableSoldTrigger naming it. (Peninsula's surfer and splash
    sit on children of the removeableObject; how the game reaches them is not decompiled, but recording
    obstacle_buy_peninsula shows both.)"""
    out = [s for s in components if display is not None and under(s["go"], display, nodes) and short(s).endswith("OnRemoveableSold")]
    for e in components:
        if short(e) != "MapEvent":
            continue
        if not any(t in by and short(by[t]) == "RemoveableSoldTrigger" and comp_id(by[t]["fields"].get("removeable")) == c["id"]
                   for t in ids(e["fields"].get("triggers"))):
            continue
        out += [by[a] for a in unity_refs(e["fields"], by) if a in by and short(by[a]).endswith("OnRemoveableSold") and by[a] not in out]
    return out


def sold_display(c, scripts, components, nodes, key):
    """The removeable's display-side sale scripts on its removeableObject (OnRemoveableSold, Unity
    map scripts; the sim has already destroyed it): "sold_anims" (PlayAnimationOnRemoveableSold:
    PerformAction @0x181829630 activates its animationPrefab in place, sets the world position and
    Euler rotation, plays its PlayableAnimatorSimple from 0; Update @0x181829ad0 deactivates it once
    clipLength has passed) and "sold_fx" (PlayEffectOnRemoveableSold: its effectPrefab, exported by
    export_particles.py's scene job as map_<key>_fx<component id>, after its delay). `scripts`: the
    removeable's OnRemoveableSold scripts (on its removeableObject, or unity actions of a MapEvent
    with its RemoveableSoldTrigger: MapEvent.Trigger @0x1812c68e0 performs them). Placement: the
    authored position / rotation, or with useGameObjectPosition the script's own GameObject's world
    position and rotation (PlayAnimationOnRemoveableSold.PerformAction @0x181829630,
    PlayEffectOnRemoveableSold.PerformAction @0x181829e60). Only an animationPrefab inactive in the
    scene (used in place, not instantiated) is exported."""
    def path(go):
        names = []
        while go is not None and go in nodes:
            names.append(nodes[go]["name"])
            go = nodes[go].get("parent")
        return "/".join(reversed(names))
    anims, fx = [], []
    for s in scripts:
        f, k = s["fields"], short(s)
        if f.get("useGameObjectPosition"):
            pos, rot = world_pose(s["go"], nodes)
        else:
            pos = [f["position"][a] for a in "xyz"] if f.get("position") else None
            rot = euler_quat(f["rotation"]) if f.get("rotation") else None
        if k == "PlayAnimationOnRemoveableSold":
            go = (f.get("animationPrefab") or {}).get("go")
            if go in nodes and not nodes[go].get("active", True):
                anims.append({"path": path(go), "pos": pos, "rot": rot, "length": f.get("clipLength", 0.0)})
        elif k == "PlayEffectOnRemoveableSold" and f.get("effectPrefab"):
            fx.append({"effect": f"map_{key}_fx{s['id']}", "pos": pos, "rot": rot, "delay": f.get("delay", 0.0)})
    # PlaySoundOnRemoveableSold -> its PlayInteractableAudio: audioClips[i] plays audioDelays[i] s
    # after the sale (clips as {"file", "id"}; export_audio.py names them into audio/map_sounds.json).
    by_id = {x["id"]: x for x in components}
    sounds = []
    for s in scripts:
        if short(s) != "PlaySoundOnRemoveableSold":
            continue
        a = by_id.get(((s["fields"].get("playInteractableAudio") or {}).get("comp")))
        if a is None:
            continue
        clips, delays = a["fields"].get("audioClips") or [], a["fields"].get("audioDelays") or []
        for i, clip in enumerate(clips):
            if clip and "file" in clip:
                sounds.append({"file": clip["file"], "id": clip["id"], "delay": delays[i] if i < len(delays) else 0.0})
    return {**({"sold_anims": anims} if anims else {}), **({"sold_fx": fx} if fx else {}),
            **({"sold_sounds": sounds} if sounds else {})}


def clip_names(refs):
    """AudioClipReference lists' clip names, by local_extracted/catalog_audio.json ({guid: file}; setup's catalogs step)."""
    if "catalog" not in _AUDIO:
        try:
            with open(os.path.join(os.path.dirname(os.path.abspath(_AUDIO["maps"])), "catalog_audio.json"), encoding="utf-8") as stream:
                _AUDIO["catalog"] = json.load(stream)
        except (OSError, ValueError):
            _AUDIO["catalog"] = {}
    names = (_AUDIO["catalog"].get((r or {}).get("guidRef")) for r in refs or [])
    return [os.path.splitext(n)[0] for n in names if n]


def clip_list(clips, delays=()):
    """AudioClip references as {"file", "id", "delay"} (export_audio.py names them)."""
    return [{"file": x["file"], "id": x["id"], "delay": delays[i] if i < len(delays) else 0.0}
            for i, x in enumerate(clips or []) if x and "file" in x]


def played_sounds(f, choices, by):
    """What a PlaySoundUnityAction or PlaySoundOnMapInteractableClick plays (VERIFIED-DECOMP 58.2 PerformAction
    @0x18182a540, PlaySound @0x180525970): "track", every clip of its PlayInteractableAudio at its own delay, or
    one of "any" at random."""
    a = by.get((f.get("playInteractableAudio") or {}).get("comp"))
    if a is not None:
        track = clip_list(a["fields"].get("audioClips"), a["fields"].get("audioDelays") or [])
        return {"track": track, **({"same_speed": True} if a["fields"].get("ignoreFastForward") else {})} if track else {}
    clips = clip_list(choices, [f.get("delay") or 0.0] * len(choices or []))
    return {"any": clips} if clips else {}


def created(scripts, parts, nodes):
    """CreateObjectOnRemoveableSold: "show" (the map model's parts below its obj) and "show_delay"."""
    makers = [s for s in scripts if short(s) == "CreateObjectOnRemoveableSold" and (s["fields"].get("obj") or {}).get("go")]
    show = [i for i, g in enumerate(parts) if g and any(under(g, s["fields"]["obj"]["go"], nodes) for s in makers)]
    return {"show": show, "show_delay": max(s["fields"].get("delay") or 0.0 for s in makers)} if show else {}


def round_removeable(c, f, display, components, nodes, key, parts=()):
    """RoundRemoveable (Three Mines Around's ore): the rounds it takes, what it pays then and the text that
    shows it at its removeableObject (RoundRemoveableModel.objectPosition, get_Def 58.2 @0x18182be40);
    "start_anims" / "start_sounds": what its activateWhileRemoving object's scripts show and play once bought
    (ShowObjectOnRoundRemoveableStarted; objects inactive in the scene, export_model.py's "inactive" parts). "start_show": the map model's
    parts of one the scene has on (the three miners of the largest vein): SetToOriginalState 58.2 @0x18182e3b0 turns it off as a match starts."""
    busy = (f.get("activateWhileRemoving") or {}).get("go")
    scripts = [s for s in components if busy is not None and under(s["go"], busy, nodes)]
    shown = [(s["fields"].get("obj") or {}).get("go") for s in scripts if short(s) == "ShowObjectOnRoundRemoveableStarted"]
    placed = [g for g in shown if g in nodes and nodes[g].get("active", True)]
    shown = [g for g in shown if g in nodes and not nodes[g].get("active", True)]
    start_show = [i for i, p in enumerate(parts) if p and any(under(p, g, nodes) for g in placed)]
    sounds = sold_display(c, scripts, components, nodes, key).get("sold_sounds") or []
    return {"rounds": f["durationRounds"], "reward": f["cashReward"], "reward_secs": f.get("cashTextLifespan", 0.0),
            "reward_pos": world_pose(display if display is not None else c["go"], nodes)[0],
            "start_anims": [{"path": scene_path(g, nodes), "pos": world_pose(g, nodes)[0], "rot": world_pose(g, nodes)[1]} for g in shown],
            **({"start_show": start_show} if start_show else {}), **({"start_sounds": sounds} if sounds else {})}


def map_logic(by, components, nodes, parts, key=""):
    """map.json's "logic": removeables and map events (renderer/src/map_logic.rs). A trigger or action
    the runtime doesn't have is left out, so an event with only such triggers never fires."""
    areas = [c for c in components if short(c) == "Area"]
    removeables = []
    # (The plain ones first, as before their other kinds were read: a save and a recording name them by index.)
    kinds = ("Removeable", "RoundRemoveable", "CustomMushroomGrottoRemoveable")
    for c in sorted((c for c in components if short(c) in kinds), key=lambda c: kinds.index(short(c))):
        f = c["fields"]
        display = (f.get("removeableObject") or {}).get("go")
        scripts = sold_scripts(c, display, components, by, nodes)
        hiders = [h for h in scripts if short(h) == "HideObjectOnRemoveableSold"]
        hide = [(h["fields"].get("obj") or {}).get("go") for h in hiders]
        roots = [g for g in hide if g] or ([display] if display else [])
        # (Without a display of its own nothing goes by itself: its sold event's animations take it away, Chutes' statue on its hook, or
        # change it, Mushroom Grotto's lights grow.)
        removeables.append({"id": c["id"], "name": f.get("menuName") or nodes[c["go"]]["name"], "cost": f.get("removealCost", 0),
                            "active": bool(f.get("isActive")), "destroy_area": bool(f.get("destroyArea")),
                            "areas": [a["id"] for a in areas if under(a["go"], c["go"], nodes)],
                            "hide": [i for i, g in enumerate(parts) if g and any(under(g, r, nodes) for r in roots)],
                            # HideObjectOnRemoveableSold.delay: a display-side wait (WaitUntilHide; the
                            # sim's Map.SellRemoveable @0x180f5e810 destroys the removeable at once).
                            "hide_delay": max([h["fields"].get("delay") or 0.0 for h in hiders] or [0.0]),
                            # The panel's text: Removeable.textKey ("Build Map Object" = "Build for
                            # ${0}" on High Finance), else "Removable Cost" (recording
                            # obstacle_buy_highfinance).
                            **({"text_key": f["textKey"]} if f.get("textKey") else {}),
                            # CreateObjectOnRemoveableSold: its obj (inactive in the scene, exported
                            # "inactive") shown `delay` s after the sale (High Finance's BuildingDone).
                            **created(scripts, parts, nodes),
                            **sold_display(c, scripts, components, nodes, key)})
        # RemoveableModel.position (its GameObject's place): where the panel opens (RemovableToSimulation.GetDisplayPosition
        # @0x1807f96c0). [x, z, height], the clone frame. Recordings popup_1_sale_*: "# mapitem removeable".
        w = RAW_WORLD.get(c["go"], (nodes[c["go"]]["pos"],))[0]
        removeables[-1]["at"] = [w[0], w[2], w[1]]
        if f.get("useRemovealCostIncreaseModifier") and f.get("removealCostIncreaseModifier"):
            removeables[-1]["cost_increase"] = f["removealCostIncreaseModifier"]
        if f.get("denySellIfStackedTowers"):
            removeables[-1]["deny_stacked"] = True
        if short(c) == "RoundRemoveable":
            removeables[-1].update(round_removeable(c, f, display, components, nodes, key, parts))
        elif short(c) == "CustomMushroomGrottoRemoveable":
            removeables[-1]["after_others"] = True

    def spot(m):
        """A marker object's world [x, z] (the clone frame); a node's "pos" is already its world one."""
        if not isinstance(m, dict) or m.get("go") is None:
            return None
        g = m["go"]
        w = list(RAW_WORLD[g][0]) if g in RAW_WORLD else (nodes.get(g) or nodes.get(str(g)) or {}).get("pos", [0.0, 0.0, 0.0])
        return [w[0], w[2]]

    def trigger(t):
        k, f = short(t), t["fields"]
        if k == "AfterRoundTrigger":
            return {"kind": "AfterRound", "round": f["round"], "nth": f["everyNthRound"], "primes": bool(f["usePrimeNumbers"]),
                    "missed": bool(f.get("triggerOnceIfRoundMissed", 0))}
        if k == "StartRoundTrigger":
            return {"kind": "StartRound", "round": f["round"], "nth": f["everyNthRound"], "primes": bool(f["usePrimeNumbers"]),
                    "from_start": bool(f["countFromStartRound"])}
        if k == "SimTimeElapsedTrigger":
            return {"kind": "SimTime", "frames": round(f["time"] * 60), "round_time": bool(f["useRoundTime"])}
        if k == "LivesLowerThanTrigger":
            return {"kind": "LivesLower", "lives": f["lives"], "percent": f["percent"] if f["usePercent"] else None}
        if k in ("StartMapTrigger", "OnMapCreatedTrigger"):
            return {"kind": "StartMap"}
        if k == "PreBloonSpawnTrigger":
            return {"kind": "PreBloonSpawn", "tag": f["bloonTag"]}
        if k == "RemoveableSoldTrigger" and comp_id(f.get("removeable")):
            return {"kind": "RemoveableSold", "id": comp_id(f["removeable"])}
        if k == "OnMapLoadedWithActiveRegenRemovableTrigger":
            # HYPOTHESIS P-REGENLOAD (map_logic.rs): at a new game's start, with
            # applyActionsWhenInactiveOnLoad and no RegenRemovable active, its event runs.
            return {"kind": "RegenLoad", "apply_inactive": bool(f.get("applyActionsWhenInactiveOnLoad"))}
        if k == "InteractableClickTrigger" and comp_id(f.get("interactableClick")) in by:
            # The name Map.InteractableClicked gets: the InteractableClick's GameObject's.
            return {"kind": "Click", "name": nodes[by[comp_id(f["interactableClick"])]["go"]]["name"],
                    "cd": round(f.get("cooldownDuration", 0) * 60)}
        if k == "InteractableClickSequenceTrigger" and comp_id(f.get("interactableClickSequence")) in by:
            return {"kind": "Click", "name": nodes[by[comp_id(f["interactableClickSequence"])]["go"]]["name"], "cd": 0}
        if k == "TowerPlacedTrigger":
            # CheckTower (VERIFIED-DECOMP 58.2 @0x1812d0940), on OnTowerCreated / Upgraded / Mutated:
            # the tower's baseId is towerId (any when empty), each of its tiers >= tiers[i], and it
            # is mutated by one of mutatorIds (all of them with mustIncludeAllMutators; none listed:
            # any tower). Luminous Cove's cave: one Mermonkey of each tier-5 path.
            return {"kind": "TowerPlaced", "tower": f.get("towerId") or "", "tiers": list(f.get("tiers") or []),
                    "mutators": list(f.get("mutatorIds") or []), "all_mutators": bool(f.get("mustIncludeAllMutators"))}
        if k == "TowerInAreaTrigger" and comp_id(f.get("area")):
            return {"kind": "TowerInArea", "area": comp_id(f["area"]), "tower": f.get("towerId") or "", "tiers": list(f.get("tiers") or []),
                    "mutators": list(f.get("mutatorIds") or [])}
        if k == "OnProjectileHitTrigger" and (f.get("collisionMarker") or {}).get("go") is not None:
            # Init (VERIFIED-DECOMP 58.2 @0x1812c8490): a MapItemVsProjectileBehavior at the marker,
            # collisionRadius, for projectiles whose ChipMapBasedObjectModel.chipTag is the tag.
            return {"kind": "ProjHit", "at": spot(f["collisionMarker"]), "radius": f.get("collisionRadius", 0.0),
                    "min": f.get("hitRangeMin", 0), "max": f.get("hitRangeMax", 0), "tag": f.get("projectileChipTag") or ""}
        if k == "BloonsPoppedTrigger" and (f.get("position") or {}).get("go") is not None:
            # Init / OnBloonPopped (VERIFIED-DECOMP 58.2 @0x1812b9f10 / @0x1812ba040): the pops within radius of the marker.
            return {"kind": "Popped", "at": spot(f["position"]), "radius": f.get("radius", 0.0),
                    "need": f.get("requiredBloons", 0), "cd": f.get("cooldown", 0.0)}
        if k == "AdoraSunGodDarkMapTrigger":
            return {"kind": "AdoraDark"}
        if k == "EncryptedTrigger":
            # areas / graves in the model's order: primary, military, magic, support.
            c_ = lambda n: comp_id(f.get(n)) or 0
            return {"kind": "Encrypted", "areas": [c_("primaryArea"), c_("militaryArea"), c_("magicArea"), c_("supportArea")],
                    "water": c_("militaryWaterArea"), "middle": c_("middleArea"),
                    "graves": [c_("primaryGrave"), c_("militaryGrave"), c_("magicGrave"), c_("supportGrave")]}
        if k == "RepeatableTrigger" and comp_id(f.get("triggeredBy")):
            # Init (@0x1812cb3e0): fires on its RegenRemovable's OnRemoved (a sale).
            return {"kind": "RegenRemoved", "id": comp_id(f["triggeredBy"])}
        return None

    def actions(refs, depth=0):
        out = []
        for i in refs:
            a = by.get(i)
            if a is None:
                continue
            k, f = short(a), a["fields"]
            if k == "PathActiveAction" and comp_id(f.get("path")):
                out.append({"kind": "Path", "id": comp_id(f["path"]), "active": bool(f["setActiveToo"])})
            elif k in ("DestroyAreaAction", "CreateAreaAction") and comp_id(f.get("area")):
                out.append({"kind": "Area", "ids": [comp_id(f["area"])], "create": k.startswith("Create")})
            elif k in ("DestroyAreasAction", "CreateAreasAction"):
                out.append({"kind": "Area", "ids": ids(f.get("areas")), "create": k.startswith("Create")})
            elif k == "RemovableActiveAction" and comp_id(f.get("removeable")):
                out.append({"kind": "Removeable", "id": comp_id(f["removeable"]), "active": bool(f["setActiveToo"])})
            elif k == "SellRemoveableAction" and comp_id(f.get("removeable")):
                out.append({"kind": "Sell", "id": comp_id(f["removeable"])})
            elif k == "MapEventActiveAction" and comp_id(f.get("mapEvent")):
                out.append({"kind": "Event", "id": comp_id(f["mapEvent"]), "active": bool(f["setToActive"])})
            elif k == "ChangeSimTimeElapsedTriggerAction" and comp_id(f.get("mapEvent")):
                out.append({"kind": "CutTime", "event": comp_id(f["mapEvent"]), "frames": int(f.get("timeReduction", 0.0) * 60)})
            elif k == "ChangeEmitProjectileAction" and comp_id(f.get("mapEvent")):
                out.append({"kind": "ChangeEmit", "event": comp_id(f["mapEvent"]), "id": a["id"]})
            elif k == "RotateAreaAction" and comp_id(f.get("area")) in by:
                # The area's pivotPoint object (clone frame), else its own origin: Area.ToModel (VERIFIED-DECOMP 58.2 @0x181812ba0)
                # takes it through Vector3.ToSimulationSpace, z + y / tan 60 (P-AREAPIVOT: Geared's inner gear, 3.4 high,
                # turns about (-1.83, 46.937), the recordings' `# area` outlines).
                area = by[comp_id(f["area"])]
                pg = (area["fields"].get("pivotPoint") or {}).get("go")
                wp = world_pos(nodes, pg if pg is not None else area["go"])
                # (Process @0x180f8d720: startSound loops while it turns, stopSound as it ends.)
                out.append({"kind": "RotateArea", "id": a["id"], "area": area["id"], "rotation": f["rotation"],
                            "loop_sound": clip_list([f.get("startSound")]), "stop_sound": clip_list([f.get("stopSound")]),
                            "duration": f["duration"], "pivot": [wp[0], wp[2] + wp[1] / math.tan(math.radians(60.0))]})
            elif k == "CycleAreasAction":
                # roundsPerRotate 0 in the scene; the model divides by it, so taken as 1.
                out.append({"kind": "CycleAreas", "ids": ids(f.get("areas")), "invert": bool(f.get("invert")),
                            "from_start": bool(f.get("fromStartingRound")), "per": max(1, int(f.get("roundsPerRotate") or 0))})
            elif k == "DarkDungeonsFireTriggerAction":
                # DarkDungeonsStatueModel.OnFireActivated: the statue notes the fire's real time.
                out.append({"kind": "StatueFire", "fire": f.get("fire", 0), "duration": f.get("activationDuration", 0.0)})
            elif k == "SetRegenRemovableActiveAction" and comp_id(f.get("regenRemovable")):
                out.append({"kind": "RegenActive", "id": comp_id(f["regenRemovable"]), "active": bool(f.get("isActive"))})
            elif k == "SetAreaActiveAction" and comp_id(f.get("area")):
                # PerformAction (VERIFIED-DECOMP @0x180f8e530): the area's Area.isActive (+0xa4) =
                # isActive (Polyphemus's EyeClickArea, off from the map's start: the water placeable).
                out.append({"kind": "AreaActive", "id": comp_id(f["area"]), "active": bool(f.get("isActive"))})
            elif k == "SuspendTowersOnAreaAction" and comp_id(f.get("area")):
                # PerformAction (VERIFIED-DECOMP 58.2 @0x1812cfcf0): Tower.Suspend / Unsuspend
                # (isUnsuspendAction) for the towers whose areaPlacedOn is the area (Polyphemus's
                # Water while the eye is open).
                out.append({"kind": "Suspend", "area": comp_id(f["area"]), "unsuspend": bool(f.get("isUnsuspendAction"))})
            elif k == "ToggleSplitterAction":
                # PerformAction (VERIFIED-DECOMP @0x180f90c00): Map.TogglePathSplitter (only
                # ToggleSplitters: Ancient Portal's), Map.ChangePathActiveness on for each of
                # pathsToActivate then off for each of pathsToDeactivate, the active paths worked
                # out again, then Tower.UpdateThrowCache for every tower.
                out += [{"kind": "Path", "id": p, "active": True} for p in ids(f.get("pathsToActivate"))]
                out += [{"kind": "Path", "id": p, "active": False} for p in ids(f.get("pathsToDeactivate"))]
                out.append({"kind": "ThrowCache"})
            elif k == "EnablePathTargetZoneAction":
                out.append({"kind": "EnableTargetZone", "id": a["id"]})
            elif k == "MovingPlatformAction":
                out.append({"kind": "MovingPlatform", "id": a["id"]})
            elif (k == "EmitProjectileAction" and comp_id(f.get("projectile")) in by and comp_id(f.get("emission")) in by
                  and (f.get("position") or {}).get("go") is not None):
                # EmitProjectileAction.get_Def (VERIFIED-DECOMP @0x181823e20): the position object's
                # Transform.position as (x, -z, y) (here the clone frame's x, z and the height);
                # the model's delayFrames = (int)(delay x 60) (ctor @0x181481a50). The projectile
                # and emission models are game.json's "map_projectiles" ["<key>:<id>"]
                # (build_game_data.py, from this scene's authoring components).
                # (A node's "pos" is already its world position (node(): world(tid)); world_pos
                # would add the parents' again: Castle Revenge's EngineEject objects sit under two
                # x -5 parents, and the engine's projectiles start at x -121 in
                # map_castlerevenge_engine_tw.)
                pn = nodes.get(f["position"]["go"]) or nodes.get(str(f["position"]["go"])) or {}
                # (Unrounded when exporting from the scene: map_ravine_sword_tw's sword starts at
                # x 40.214775, the node's 4-place 40.2148.)
                wp = list(RAW_WORLD[f["position"]["go"]][0]) if f["position"]["go"] in RAW_WORLD else pn.get("pos", [0.0, 0.0, 0.0])
                out.append({"kind": "Emit", "proj": f"{key}:{a['id']}", "pos": [wp[0], wp[2]], "z": wp[1],
                            "delay": int(f.get("delay", 0.0) * 60), "set_dir": bool(f.get("setDirection")),
                            "rot": f.get("emitRotationDegrees", 0.0), "priority": f.get("targetPriority") or "",
                            "range": f.get("targetRange", 0.0)})
            elif k == "CreateTowerAction" and spot(f.get("preferredReleaseMarker")):
                # CreateTowerActionSimBehavior (VERIFIED-DECOMP 58.2 PerformAction @0x18124ac50).
                out.append({"kind": "CreateTower", "id": a["id"], "tower": f.get("towerId", ""),
                            "at": spot(f["preferredReleaseMarker"]), "at_rev": spot(f.get("preferredReverseReleaseMarker")),
                            "force": bool(f.get("forceReleaseMarker", 0)), "min": f.get("minDistance", 0.0), "max": f.get("maxDistance", 0.0),
                            "step": f.get("pointDistance", 0.0), "ideal": f.get("idealDistanceWithinTrack", 0.0),
                            "delay": int(f.get("delay", 0.0) * 60), "rot": f.get("rotationY", 0.0)})
            elif k == "TriggerMapActionsAction" and depth < 8 and comp_id(f.get("mapActions")) in by:
                out += actions(ids(by[comp_id(f["mapActions"])]["fields"].get("actions")), depth + 1)
        return out

    # Tappable props only turned on by events: every EnableGameObjectAction over the click's
    # GameObject has turnOn, no turnOff, delay 0. HYPOTHESIS P-CLICKGATE (map_logic.rs): such a prop
    # starts untappable (EnableGameObjectAction.SetToOriginalState @0x181824200 sets a turnOn
    # action's objects inactive; mapmech_luminouscove_*: "# mapitem click DoorClick ... active 0"),
    # until an event runs one of those actions. gated_on: action id -> click names.
    click_gos = {c["go"]: nodes[c["go"]]["name"] for c in components if short(c) == "InteractableClick"}
    over = {}
    for c in components:
        if short(c) == "EnableGameObjectAction":
            gos = [g["go"] for g in c["fields"].get("gameObjects") or [] if g and "go" in g]
            for cg in click_gos:
                if any(under(cg, g, nodes) for g in gos):
                    over.setdefault(cg, []).append(c)
    gated_on = {}
    gated = set()
    for cg, acs in over.items():
        if all(a["fields"].get("turnOn") and not a["fields"].get("turnOff") and not a["fields"].get("delay") for a in acs):
            gated.add(click_gos[cg])
            for a in acs:
                gated_on.setdefault(a["id"], []).append(click_gos[cg])
    # The GameObjects map events switch on and off (EnableGameObjectAction): "on" as a match starts, "parts" the
    # map model's below it. Its particle systems: effects/map_<key>.json's "under" (export_particles.py).
    # (MapEvent.CheckIfTriggered @0x1812c4b30 / PreTrigger @0x1812c63c0: an event not yet due runs GotoPreActions(isActive),
    # EnableGameObjectAction.SetToOriginalState @0x181824200: what it will turn on goes off, what it will turn off on, if
    # the event is active or with bypassMapEventActive. VERIFIED-DECOMP 58.2.)
    toggled = sorted({g["go"] for c in components if short(c) == "EnableGameObjectAction"
                      for g in c["fields"].get("gameObjects") or [] if g and g.get("go") in nodes})
    starts = {g: bool(nodes[g].get("active", True)) for g in toggled}
    for e in (c for c in components if short(c) == "MapEvent"):
        for a in (by[u]["fields"] for u in unity_refs(e["fields"], by) if u in by and short(by[u]) == "EnableGameObjectAction"):
            if a.get("bypassMapEventActive") or not e["fields"].get("inactiveByDefault"):
                for g in (g["go"] for g in a.get("gameObjects") or [] if g and g.get("go") in starts):
                    starts[g] = bool(a["turnOff"]) if a.get("turnOn") or a.get("turnOff") else starts[g]
    toggles = [{"id": g, "on": starts[g],
                "parts": [i for i, p in enumerate(parts) if p and under(p, g, nodes)]} for g in toggled]

    def display_actions(refs):
        """The map event's unityActions that only show or sound (map_props.rs), VERIFIED-DECOMP 58.2:
        EnableGameObjectAction (PerformAction @0x181824100: ShowGameObjects @0x1818242c0 after `delay`; GotoPostAction
        at once), PlayEffectAction (@0x181829bc0: its scene systems Play after `delay`; nothing when caught up) and
        PlaySoundUnityAction (@0x18182a540; UpdateRound @0x18182a700: only when (round - roundOffset) % playOnEveryRound is 0)."""
        out = []
        for a in (by[u] for u in refs if u in by):
            k, f = short(a), a["fields"]
            if k == "EnableGameObjectAction" and (f.get("turnOn") or f.get("turnOff")):
                gos = [g["go"] for g in f.get("gameObjects") or [] if g and g.get("go") in nodes]
                if gos:
                    out.append({"kind": "Show", "ids": gos, "on": bool(f.get("turnOn")), "delay": f.get("delay") or 0.0})
            elif k == "AdjustShaderAction":
                gos = [g["go"] for g in f.get("targets") or [] if g and g.get("go") in nodes]
                if gos and f.get("propertyName"):
                    out.append({"kind": "Shade", "prop": f["propertyName"], "paths": [scene_path(g, nodes) for g in gos],
                                "under": bool(f.get("includeChildren")), "time": f.get("transitionTime") or 0.0})
            elif k == "PlayEffectAction":
                gos = [g["go"] for g in f.get("particles") or [] if g and g.get("go") is not None]
                if gos:
                    out.append({"kind": "Effect", "ids": gos, "delay": f.get("delay") or 0.0})
            elif k == "PlaySoundUnityAction":
                sounds = played_sounds(f, f.get("sounds"), by)
                if sounds:
                    out.append({"kind": "Sound", "id": a["id"], "offset": f.get("roundOffset") or 0,
                                "every": max(1, f.get("playOnEveryRound") or 1), **sounds})
        return out
    events = []
    for c in components:
        if short(c) != "MapEvent":
            continue
        f = c["fields"]
        triggers = [t for t in (trigger(by[i]) for i in ids(f.get("triggers")) if i in by) if t]
        acts = actions(ids(f.get("actions")))
        # PlayMusicUnityAction.PerformAction (VERIFIED-DECOMP @0x1814c2da0):
        # InGameMusicFactory.SwitchNewMusicTrack(newMusicTrack.id) (Skull Peak's eruption).
        for u in unity_refs(f, by):
            if u in by and short(by[u]) == "PlayMusicUnityAction" and (by[u]["fields"].get("newMusicTrack") or {}).get("music"):
                acts.append({"kind": "Music", "id": by[u]["fields"]["newMusicTrack"]["music"]})
        # EnableGameObjectAction.PerformAction / ShowGameObjects (VERIFIED-DECOMP 58.2 @0x181824100,
        # @0x1818242c0): with delay 0, its gameObjects SetActive(turnOn) at once; a tappable prop
        # under one can then be tapped (SimRecorder taps only isActiveAndEnabled handlers).
        for u in unity_refs(f, by):
            for name in gated_on.get(u, []):
                acts.append({"kind": "ClickActive", "name": name, "active": True})
        # PlayAnimationAction (VERIFIED-DECOMP 58.2): PerformAction (@0x181829480, from
        # MapEvent.Trigger -> MapEventModel.PerformActions) is anim.SetTrigger(triggerLabel);
        # GotoPostAction (@0x1818293f0, from MapEvent.PostTrigger -> GotoPostActions: CheckIfTriggered
        # at UnityToSimulation.MatchReady) is SetTrigger(postTriggerLabel); empty labels do nothing.
        # Only the renderer reads it (map_motion.rs Driver); the simulation does nothing with it.
        for u in unity_refs(f, by):
            a = by.get(u)
            if a is None or short(a) != "PlayAnimationAction":
                continue
            af = a["fields"]
            go = (af.get("anim") or {}).get("go")
            if go is None or go not in nodes or not (af.get("triggerLabel") or af.get("postTriggerLabel")):
                continue
            acts.append({"kind": "Anim", "id": a["id"], "path": scene_path(go, nodes),
                         "trigger": af.get("triggerLabel") or "", "post": (af.get("postTriggerLabel") if u in ids(f.get("unityActions")) else af.get("triggerLabel")) or ""})
            # (A wrapped one has no GotoPostAction: TriggerMapActionsAction's is MapAction's @0x1812c4740, PerformAction.)
        # CycleAnimationsAction (VERIFIED-DECOMP 58.2 PerformAction @0x181823450 / GotoPostAction
        # @0x181823330): index (currentRound [- startRound] - 1) / Max(1, roundsPerRotate); a new
        # index SetTriggers triggerLabels[i % n] (post: postTriggerLabels) on animations[i % m];
        # currentRound from MapLoader.UpdateRound (map_logic.rs Action::CycleAnim). A null Animator
        # stays null (the game throws there: nothing plays).
        for u in unity_refs(f, by):
            a = by.get(u)
            if a is None or short(a) != "CycleAnimationsAction":
                continue
            af = a["fields"]
            paths = [scene_path(x["go"], nodes) if isinstance(x, dict) and x.get("go") in nodes else None
                     for x in af.get("animations") or []]
            acts.append({"kind": "CycleAnim", "id": a["id"], "paths": paths, "triggers": af.get("triggerLabels") or [],
                         "posts": af.get("postTriggerLabels") or [], "from_start": bool(af.get("fromStartingRound")),
                         "per": int(af.get("roundsPerRotate") or 0)})
        acts += display_actions(unity_refs(f, by))
        if triggers and acts:
            events.append({"id": c["id"], "once": bool(f["oneTimeEvent"]), "all": bool(f["allTriggersRequired"]),
                           "active": not f["inactiveByDefault"], "triggers": triggers, "actions": acts})
    # EnablePathTargetZoneAction (EnablePathTargetZone @0x180f7c900): the path segments whose point
    # is within `range` of its object become targetable (canTargetSegment); enableOnInit ones at
    # the map's start (Mushroom Grotto: the track is dark, disablePathTargeting, till lit).
    zones = []
    for c in components:
        if short(c) == "EnablePathTargetZoneAction":
            wp = world_pos(nodes, c["go"])
            zones.append({"id": c["id"], "pos": [wp[0], wp[2]], "range": c["fields"].get("range", 0.0),
                          "init": bool(c["fields"].get("enableOnInit"))})
    out = {"removeables": removeables, "events": events}
    # MovingPlatformAction (Sanctuary): its areas, triggerNumToStateNum / stateTimes, the x / z
    # position and y rotation AnimationCurves as [time, value, inSlope, outSlope] keys, and each
    # area's authored outline (local points and its Transform's world position, f32 as serialized:
    # the runtime makes the simulation outline from them, map.json's being a mid-game dump).
    def keys(curve):
        return [[k["time"], k["value"], k["inSlope"], k["outSlope"]] for k in ((curve or {}).get("m_Curve") or [])]
    platforms = []
    for c in components:
        if short(c) != "MovingPlatformAction":
            continue
        f = c["fields"]
        authored = []
        for aid in ids(f.get("areasToMove")):
            a = by.get(aid)
            if a is None:
                continue
            node = nodes[a["go"]]
            # (Unrounded: the Transform's own f32 values when its parents are at the origin.)
            pos, rot, scale = RAW_WORLD.get(a["go"], (node.get("pos"), node.get("rot"), node.get("scale")))
            polys = a["fields"].get("polygons") or []
            authored.append({"id": aid, "pos": pos, "rot": rot, "scale": scale,
                             "points": [[q["x"], q["z"]] for q in (polys[0]["points"] if polys else [])],
                             "holes": [[[q["x"], q["z"]] for q in h["points"]] for h in polys[1:]]})
        platforms.append({"id": c["id"], "areas": ids(f.get("areasToMove")), "map": list(f.get("triggerNumToStateNum") or []),
                          "times": list(f.get("stateTimes") or []), "start": f.get("startingState", 0),
                          "x": keys(f.get("xPosCurve")), "z": keys(f.get("zPosCurve")), "r": keys(f.get("yRotCurve")),
                          "authored": authored})
    if platforms:
        out["platforms"] = platforms
    # RegenRemovables (Polyphemus's eye lid, Ancient Portal's switches, Castle Revenge's engine):
    # id and isActive (bought by the player; not modelled beyond their active state).
    # area: the Area under its GameObject (MapLoader.GatherMapAreasAndBlockers: the last one wins);
    # cost: its LinearRoundBasedCost (Map.SellRegenRemovable; none: free).
    def regen(c):
        f = c["fields"]
        r = {"id": c["id"], "name": nodes[c["go"]]["name"], "active": bool(f.get("isActive")),
             "inactive_on_removed": bool(f.get("setInactiveOnRemoved")),
             # The panel's text (RegenRemovableToSimulation.GetButtonText @0x1807f8f40), else "Removable Cost".
             **({"text_key": f["popupTextLocKey"]} if f.get("popupTextLocKey") else {})}
        under_it = [a["id"] for a in areas if under(a["go"], c["go"], nodes)]
        if under_it:
            r["area"] = under_it[-1]
        cf = by.get(comp_id(f.get("costFormula")))
        if cf is not None and short(cf) == "LinearRoundBasedCost":
            g = cf["fields"]
            r["cost"] = {"base": g.get("baseCost", 0.0), "inc": g.get("costIncrease", 0.0),
                         "first": g.get("firstRoundForIncrease", 0), "between": g.get("roundsBetweenIncreases", 1)}
        return r
    regens = [regen(c) for c in components if short(c) == "RegenRemovable"]
    # Map props the player taps (renderer/src/map_clicks.rs): the OnClickHandler an InteractableClick
    # is wired to (its GameObject's name is what Map.InteractableClicked gets), and the steps of
    # InteractableClickSequences that tell the simulation. "at": the handler object's ground point
    # in the clone frame (x, z + y / tan 60, as Vector3.ToSimulationSpace).
    t60 = math.tan(math.radians(60))

    def handler(ref):
        h = by.get(comp_id(ref))
        if h is None:
            return None
        f, w = h["fields"], world_pos(nodes, h["go"])
        hd = {"id": h["id"], "go": h["go"], "at": [w[0], w[2] + w[1] / t60], "clicks": f.get("clicksBeforeActivate", 1),
               "till": f.get("activationsTillDestroy", -1), "lock": f.get("activationLockTime", -1.0),
               "interval": f.get("clickInterval", -1.0)}
        # PlayAnimationOnClick.OnActivate (VERIFIED-DECOMP 58.2 @0x180525090): after the wired
        # callback, outside the map editor, SetTrigger(trigger) on every Animator of
        # GetComponentsInChildren<Animator>() at the tap (active ones then: whenever the prop itself is on,
        # Scrapyard's dirt piles and Quarry's waterfall egg are switched on later).
        if short(h) == "PlayAnimationOnClick" and f.get("trigger"):
            paths = [scene_path(g, nodes) for g in nodes if "Animator" in (nodes[g].get("unity") or [])
                     and under(g, h["go"], nodes) and active_below(g, h["go"], nodes)]
            if paths:
                hd["anim"] = {"trigger": f["trigger"], "paths": paths}
        # Its BoxCollider (InGame.GetObjectFromPointer: the nearest one under the pointer), Unity world.
        box = nodes[h["go"]].get("box")
        if box:
            pos, rot, scale = RAW_WORLD.get(h["go"], (nodes[h["go"]]["pos"], nodes[h["go"]]["rot"], nodes[h["go"]]["scale"]))
            off = qrot(rot, [box["center"][i] * scale[i] for i in range(3)])
            # (An animation may switch it: Flooded Valley's buttons under their hatches, the sword, the rocket. map_motion.rs `tappable`.)
            hd["path"] = scene_path(h["go"], nodes)
            if nodes[h["go"]].get("box_off"):
                hd["shut"] = True
            hd["box"] = {"center": [pos[i] + off[i] for i in range(3)], "rot": list(rot),
                         "half": [abs(box["size"][i] * scale[i]) / 2 for i in range(3)]}
        hd["under"] = [g for g in toggled if under(h["go"], g, nodes)]
        # PlayEffectOnClick.OnActivate (@0x180525620): its effect again, at the prop (export_particles.py).
        if short(h) == "PlayEffectOnClick" and f.get("effect"):
            hd["fx"] = {"effect": f"map_{key}_fx{h['id']}", "pos": list(w)}
        elif short(h) == "PlaySoundOnMapInteractableClick":
            hd.update(played_sounds(f, [f.get(f"soundClip{i}") for i in (1, 2, 3)], by))
        elif short(h) == "RotateObjectOnClick":
            # OnActivate (@0x1805272d0) / Process (@0x180527360): turned `angle` more each time, from where it is.
            pos, rot, _ = RAW_WORLD.get(h["go"], (nodes[h["go"]]["pos"], nodes[h["go"]]["rot"], None))
            hd["turn"] = {"path": scene_path(h["go"], nodes), "pivot": list(pos), "rot": list(rot), "axis": [f["axis"][a] for a in "xyz"], "angle": f.get("angle", 0.0),
                          "speed": f.get("speed", 1.0), "curve": [[k["time"], k["value"], k["inSlope"], k["outSlope"]]
                                                               for k in (f.get("curve") or {}).get("m_Curve") or []]}
        return hd
    clicks = []
    for c in components:
        if short(c) == "InteractableClick":
            h = handler(c["fields"].get("onClickHandler"))
            if h:
                clicks.append({"name": nodes[c["go"]]["name"], "handler": h, **({"inactive": True} if nodes[c["go"]]["name"] in gated else {})})
        elif short(c) == "InteractableClickSequence":
            f = c["fields"]
            steps = [handler(r) for r in f.get("sequence") or []]
            if steps and all(steps):
                sounds = {k: clip_list([f.get(k + "Sound")]) for k in ("regular", "fail")}
                clicks.append({"name": nodes[c["go"]]["name"], "steps": steps, "break": f.get("timeToBreakSequence", 0.0), "id": c["id"],
                               **({} if f.get("syncToSimulation") else {"local": True}),
                               "step_sounds": [clip_list([x]) for x in f.get("sequenceSounds") or []],
                               **{k + "_sound": v for k, v in sounds.items() if v}})
    # (Those that tell the simulation nothing last: a save and a recording name the others by index.)
    clicks.sort(key=lambda c: bool(c.get("local")))
    if clicks:
        out["clicks"] = clicks
    # Every prop the player can tap, wired to the simulation or not.
    props = [handler({"comp": c["id"]}) for c in components if "activationLockTime" in c["fields"]
             and off_for_good(c["go"], toggled, nodes) is False]
    if props:
        out["props"] = props
    if toggles:
        out["toggles"] = toggles
    round_anims = [scene_path(c["fields"]["animator"]["go"], nodes) for c in components
                   if short(c) == "SetOpenAnimationDuringRound" and (c["fields"].get("animator") or {}).get("go") in nodes]
    if round_anims:
        out["round_anims"] = round_anims
    # MapGizmos (bought from their area's popup; UnityToSimulation.OnInteractWithGizmo): name (the
    # MapGizmoModel's, its GameObject's), the Area under it (the one named after it first) and its
    # behaviours' models (renderer/src/map_gizmos.rs).
    def gizmo_looks(refs):
        out = []
        for a in (by[u] for u in refs if u in by):
            f = a["fields"]
            go = (f.get("anim") or {}).get("go")
            if short(a) == "PlayAnimationAction" and go in nodes and (f.get("triggerLabel") or f.get("postTriggerLabel")):
                out.append({"kind": "Anim", "id": a["id"], "path": scene_path(go, nodes), "trigger": f.get("triggerLabel") or "",
                            "post": f.get("postTriggerLabel") or ""})
        return out + display_actions(refs)
    gizmos = []
    for c in components:
        if short(c) != "MapGizmo":
            continue
        name = nodes[c["go"]]["name"]
        under_it = [a for a in areas if under(a["go"], c["go"], nodes)]
        area = next((a for a in under_it if nodes[a["go"]]["name"] in (name + "Area", name)), under_it[0] if under_it else None)
        behaviors = []
        for b in components:
            if b["go"] != c["go"]:
                continue
            k, f = short(b), b["fields"]
            if k in ("WorkshopPowerCore", "WorkshopReverseMotor"):
                g = {"kind": k[len("Workshop"):], "duration": f.get("duration", 0.0), "first": f.get("firstUseCost", 0),
                     "round_cost": f.get("roundCost", 0), "tier": f.get("roundsPerCostTier", 1), "per_use": f.get("costPerTimesUsed", 0)}
                if k == "WorkshopPowerCore":
                    g["normal"] = ids(f.get("normalPaths"))
                    g["extended"] = ids(f.get("extendedPaths"))
                else:
                    g["speed"] = f.get("globalMapSpeedSet", 1.0)
                behaviors.append(g)
            elif k == "DarkDungeonsStatue" and comp_id(f.get("createStatueTower")) in by:
                # Its CreateTowerAction (ReleaseTower): the tower, the release markers' world [x, z],
                # the delay.
                t = by[comp_id(f.get("createStatueTower"))]["fields"]
                at = lambda m: (lambda w: [w[0], w[2]])(world_pos(nodes, m["go"])) if isinstance(m, dict) and m.get("go") is not None else None
                behaviors.append({"kind": "Statue", "cost": f.get("cost", 0), "tower": t.get("towerId", ""),
                                  "at": at(t.get("preferredReleaseMarker")), "at_rev": at(t.get("preferredReverseReleaseMarker")),
                                  "force": bool(t.get("forceReleaseMarker", 0)), "delay": round(t.get("delay", 0.0) * 60),
                                  # rotationY: the created tower's rotation (TowerManager.CreateTower's
                                  # rotation argument, CreateTowerActionSimBehaviorModel +0x5c).
                                  "rot": t.get("rotationY", 0.0)})
            elif k == "TrickyTracksTrainController":
                # TrickyTracksTrainController.get_Def (VERIFIED-DECOMP @0x18182fa50): delay / wait /
                # cooldown in seconds (the model's *Frames), cost and costIncrease; the train
                # projectile is game.json map_projectiles["<key>:<id>"] (build_game_data.py, from
                # mechanics.json "shared").
                behaviors.append({"kind": "TrainController", "proj": f"{key}:{b['id']}", "delay": f.get("delay", 0.0),
                                  "wait": f.get("wait", 0.0), "cooldown": f.get("cooldown", 0.0),
                                  "cost": f.get("cost", 0), "cost_increase": f.get("costIncrease", 0)})
            elif k == "TrickyTracksTrainSender" and b.get("track"):
                # TrickyTracksTrainSender.get_Def (VERIFIED-DECOMP @0x18182fcf0): senderIndex and
                # the track (Unity world points; see export()).
                behaviors.append({"kind": "TrainSender", "index": f.get("senderIndex", 0), "track": b["track"]})
        # What it shows and sounds: MapGizmo.OnActivate / OnDeactivate / OnRefreshCooldowns run these. The statue's own event
        # (DarkDungeonsStatueActiveTrigger: both fires burn, DarkDungeonsStatue.OnFireActivated @0x1812a4170) is its "lit".
        looks = {"on": gizmo_looks(ids(c["fields"].get("activateActions"))), "off": gizmo_looks(ids(c["fields"].get("deactivateActions"))),
                 "ready": gizmo_looks(ids(c["fields"].get("refreshCooldownsActions")))}
        if any(b["kind"] == "Statue" for b in behaviors):
            looks["lit"] = [a for e in components if short(e) == "MapEvent"
                            and any(short(by[t]) == "DarkDungeonsStatueActiveTrigger" for t in ids(e["fields"].get("triggers")) if t in by)
                            for a in gizmo_looks(unity_refs(e["fields"], by))]
        # Where its panel opens (get_Def -> GetCenterPoint, VERIFIED-DECOMP 58.2 @0x1818281d0): the mean of the area's first
        # polygon as stored, without the area object's own place.
        pts = ((area or {"fields": {}})["fields"].get("polygons") or [{}])[0].get("points") or []
        at = {"at": [round(sum(p[k] for p in pts) / len(pts), 3) for k in "xz"]} if pts else {}
        gizmos.append({"id": c["id"], "name": name, "area": area["id"] if area else 0, **at, "behaviors": behaviors, **{k: v for k, v in looks.items() if v}})
    if gizmos:
        out["gizmos"] = gizmos
    if regens:
        out["regens"] = regens
    if zones:
        out["target_zones"] = zones
    # ShipCaptureController (Ship Capture): each side's paths, active while its ship is docked
    # (ShipCaptureControllerModel.GetLeft/RightShipStatus by round; UpdateActivePaths).
    ship = next((c for c in components if short(c) == "ShipCaptureController"), None)
    if ship:
        # (Its sounds: UpdateShips @0x180f8f160, a side's state changing: 1 docks, 2 the planks go out, 3 it leaves and they break.)
        out["ship_capture"] = {"left": ids(ship["fields"].get("leftPaths")), "right": ids(ship["fields"].get("rightPaths")),
                               **{k + "_sounds": clip_names(ship["fields"].get(f)) for k, f in
                                  (("dock", "shipDockSounds"), ("planks", "planksDeployedSounds"),
                                   ("depart", "shipDepartSounds"), ("break", "planksBreakSounds"))},
                               # The Animators it drives (ShipAnimHandler), as scene paths.
                               "anims": [scene_path((ship["fields"].get(f) or {}).get("go"), nodes) for f in
                                         ("leftShipAnimator", "rightShipAnimator", "leftPlanksAnimator", "rightPlanksAnimator")]}
    # ApplyTowerFreeze (Glacial Trail): towers frozen stunDurationRounds every stunFrequencyRounds
    # (map_logic.rs tower_freeze; ignoreList the base ids it leaves alone).
    freeze = next((c for c in components if short(c) == "ApplyTowerFreeze" and c.get("enabled", True)), None)
    if freeze:
        f = freeze["fields"]
        out["tower_freeze"] = {"every": f.get("stunFrequencyRounds", 0), "rounds": f.get("stunDurationRounds", 0),
                               "ignore": [x for x in (f.get("ignoreList") or "").split(",") if x],
                               # (FreezeTower @0x181259ec0: AudioManagerSim.PlaySound(freezeSound).)
                               "sound": clip_names([f.get("freezeSound")])}
    # (Hedge has nothing but a statue to tap: it was left out until 2026-12-29.)
    return out if any(out.values()) else None


# TowerSet flags (TowerSetHelpers): the names filterInTowerSets lists.
TOWER_SETS = {"Primary": 1, "Military": 2, "Magic": 4, "Support": 8, "Hero": 16}
# DamageTypeAreaBuff's damageType as immuneBloonProperties (build_game_data.py's table).
DAMAGE_TYPES = {"Sharp": 0x10, "Explosion": 0x2, "Fire": 0x2, "Shatter": 0x1, "Cold": 0x9, "Glacier": 0x9,
                "Energy": 0x49, "Plasma": 0x48, "Frigid": 0xC, "Acid": 0x40, "Normal": 0}


def area_buffs(components, areas):
    """map.json area "buffs": the AreaBuff scripts on each Area's GameObject (AreaModel.buffs), each
    {kind, value, sets, id, priority} (Tower.set_AreaPlacedOn @0x180c1b740 adds each one's mutator
    unless the tower's set misses filterInTowerSets; TowerManager.GetAreaDiscount @0x180c28530 sums
    the PriceAreaBuffs' multipliers). Also "takes": the tower sizes, sets (flags) and names left out the
    Area lists (AreaModel.filterInTowerSizes / filterInTowerSets / filterOutSpecificTowers, "{empty}" for
    none; Map.CanHaveTowerSize @0x18128fe80). Returns whether any area changed."""
    area_go = {c["id"]: c["go"] for c in components if c["type"].endswith(".Area")}
    area_fields = {c["id"]: c["fields"] for c in components if c["type"].endswith(".Area")}
    changed = False
    for a in areas:
        f = area_fields.get(a.get("id"), {})
        names = {k: [x.strip() for x in (f.get(k) or "").split(",") if x.strip() and x.strip() != "{empty}"]
                 for k in ("filterInTowerSizes", "filterInTowerSets", "filterOutSpecificTowers")}
        takes = {"sizes": names["filterInTowerSizes"], "sets": 0, "out": names["filterOutSpecificTowers"]}
        for name in names["filterInTowerSets"]:
            takes["sets"] |= TOWER_SETS.get(name, 0)
        if not (takes["sizes"] or takes["sets"] or takes["out"]):
            takes = None
        if takes != a.get("takes"):
            changed = True
            if takes:
                a["takes"] = takes
            else:
                a.pop("takes", None)
        go = area_go.get(a.get("id"))
        out = []
        for c in components:
            k = short(c)
            if go is None or c["go"] != go or not k.endswith("AreaBuff"):
                continue
            f = c["fields"]
            value = f.get("increase", f.get("pierce", f.get("multiplier", 0.0)))
            if k == "DamageTypeAreaBuff":
                value = DAMAGE_TYPES.get(f.get("damageType", "Normal"), 0)
            sets = 0
            for name in (f.get("filterInTowerSets") or "").replace(",", " ").split():
                sets |= TOWER_SETS.get(name, 0)
            out.append({"kind": k[:-len("AreaBuff")], "value": value, "sets": sets,
                        "id": f.get("mutatorId", ""), "priority": f.get("priority", 0)})
        if out != a.get("buffs", []):
            changed = True
            if out:
                a["buffs"] = out
            else:
                a.pop("buffs", None)
    return changed


def refresh_area_buffs(d):
    """`--buffs <out dir> <key>...`: area buffs from an existing mechanics.json (no game needed)."""
    mech = os.path.join(d, "mechanics.json")
    path = os.path.join(d, "map.json")
    if not (os.path.exists(mech) and os.path.exists(path)):
        return
    components = json.load(open(mech, encoding="utf-8"))["components"]
    data = json.load(open(path, encoding="utf-8"))
    if data.get("logic") is None or not data["areas"] or "id" not in data["areas"][0]:
        return
    if area_buffs(components, data["areas"]):
        tmp = path + ".tmp"
        with open(tmp, "w", encoding="utf-8") as stream:
            json.dump(data, stream)
        os.replace(tmp, path)
        print(os.path.basename(d), "area buffs written", flush=True)


def write_spawner(d, components, nodes, scene_order, parts, first_spawner):
    """map.json's "spawner": the forward splitter of the map's PathSpawner, when it isn't a plain Splitter,
    and "reverse_spawner": its reverse splitter (renderer/src/map_routes.rs)."""
    path = os.path.join(d, "map.json")
    if not os.path.exists(path):
        return
    by = {c["id"]: c for c in components}

    def active(go):
        while go in nodes:
            if not nodes[go]["active"]:
                return False
            go = nodes[go]["parent"]
        return True

    def splitter_def(first):
        f = first["fields"]
        return {"kind": short(first), "paths": [r["comp"] for r in f["paths"] if r and "comp" in r],
                   "rounds_per_path": f.get("roundsPerPath", 0), "round_offset": f.get("currentRoundOffset", 0),
                   "does_not_loop": bool(f.get("doesNotLoop", 0)), "moab_only": list(f.get("moabOnlyPath") or []),
                   "tags": list(f.get("tagOnlyPath") or []), "groups": list(f.get("groupPaths") or []),
                   # BloonTagSplitter's (path, tag) pairs, as tags in `paths` order.
                   "path_tags": [next((q.get("tag") or "" for q in f.get("pathTagPairs") or []
                                       if comp_id(q.get("path")) == r["comp"]), "") for r in f["paths"] if r and "comp" in r],
                   # RuleSplitter's rule per path.
                   "rules": [short(by[i]) if i in by else "" for i in ids(f.get("pathsRules"))]}

    fields = by[first_spawner]["fields"] if first_spawner in by else {}
    first = by.get(comp_id(fields.get("forwardSplitter")))
    spawner = splitter_def(first) if first and short(first) != "Splitter" else None
    # The reverse splitter, plain ones too: Reverse mode spawns through it in its own paths order
    # (ReverseModel.Mutate @0x18112d0c0 swaps the spawner's splitters; Balance's lists PathLHEnd
    # before PathRHEnd, the side the game's first reversed Green takes). P-REVSPLITTER.
    back = by.get(comp_id(fields.get("reverseSplitter")))
    reverse_spawner = splitter_def(back) if back else None
    # Splitter.overrideBossPath, the spawner's two splitters' (plain ones' too): a boss's path. P-BOSSPATHDATA.
    boss_path = comp_id((first or {}).get("fields", {}).get("overrideBossPath"))
    reverse_boss_path = comp_id((back or {}).get("fields", {}).get("overrideBossPath"))
    with open(path, encoding="utf-8") as stream:
        data = json.load(stream)
    # Each area's id: map.json has the scene's Area scripts with polygons, in the scene's order.
    areas = [c for c in scene_order if c["type"].endswith(".Area") and c["fields"].get("polygons")]
    # P-AREAACTIVE (export_map.py): not those under an inactive GameObject, which the game never gathers;
    # a map.json exported before that rule still has them.
    unseen = {c["id"] for c in areas if not active_in_hierarchy(c["go"], nodes)} if not os.environ.get("RRBTD6_NO_AREAACTIVE") else set()
    areas = [c for c in areas if c["id"] not in unseen]
    had = len(data["areas"])
    data["areas"] = [a for a in data["areas"] if a.get("id") not in unseen]
    dropped = len(data["areas"]) != had
    logic = None
    if len(areas) == len(data["areas"]) and all(nodes[c["go"]]["name"] == a["name"] for c, a in zip(areas, data["areas"])):
        for c, a in zip(areas, data["areas"]):
            a["id"] = c["id"]
        logic = map_logic(by, components, nodes, parts, os.path.basename(d))
    elif len(areas) == len(data["areas"]) and {c["id"] for c in areas} == {a.get("id") for a in data["areas"]}:
        # (Areas already carrying their ids, put in Map.areas' runtime order by import_paths.py.)
        logic = map_logic(by, components, nodes, parts, os.path.basename(d))
    elif len(areas) == len(data["areas"]) and len({nodes[c["go"]]["name"] for c in areas}) == len(areas)             and {nodes[c["go"]]["name"] for c in areas} == {a["name"] for a in data["areas"]}:
        # (Unique names in another order: import_paths.py put the dump's areas in Map.areas' runtime
        # order; Sanctuary.)
        by_name = {nodes[c["go"]]["name"]: c["id"] for c in areas}
        for a in data["areas"]:
            a["id"] = by_name[a["name"]]
        logic = map_logic(by, components, nodes, parts, os.path.basename(d))
    else:
        print("areas don't line up with map.json:", os.path.basename(d), len(areas), len(data["areas"]), flush=True)
    buffs_changed = logic is not None and area_buffs(components, data["areas"])
    # MapMods.bloonSpeed -> Map.mapWideBloonSpeed (Bloon.get_TotalSpeedFrames multiplies by it).
    mods = next((c["fields"] for c in components if c["type"].endswith(".MapMods")), None)
    bloon_speed = float(mods["bloonSpeed"]) if mods else 1.0
    if dropped or data.get("spawner") != spawner or data.get("reverse_spawner") != reverse_spawner or data.get("boss_path") != boss_path or data.get("reverse_boss_path") != reverse_boss_path or data.get("logic") != logic or "id" not in (data["areas"] or [{}])[0]             or data.get("bloon_speed", 1.0) != bloon_speed or buffs_changed:
        data["spawner"] = spawner
        data["reverse_spawner"] = reverse_spawner
        data["boss_path"] = boss_path
        data["reverse_boss_path"] = reverse_boss_path
        data["logic"] = logic
        if bloon_speed != 1.0 or "bloon_speed" in data:
            data["bloon_speed"] = bloon_speed
        tmp = path + ".tmp"
        with open(tmp, "w", encoding="utf-8") as stream:
            json.dump(data, stream)
        os.replace(tmp, path)


def export(key, scripts):
    bundle = glob.glob(os.path.join(AA, f"map_{key}_scenes_all_*.bundle"))[0]
    env = UnityPy.load(bundle)
    # A map bundle is the scene plus its .sharedAssets, whose path ids overlap the scene's; a
    # reference with file id 0 always means the scene.
    objs = {o.path_id: o for o in env.objects if not o.assets_file.name.endswith(".sharedAssets")}
    shared = {(o.assets_file.name, o.path_id): o for o in env.objects if o.assets_file.name.endswith(".sharedAssets")}
    externals = None
    cache = {}

    def tt(pid):
        if pid not in cache:
            cache[pid] = objs[pid].read_typetree()
        return cache[pid]

    # Every GameObject's transform, and every script of the map.
    transform_of = {}
    behaviours = []
    for pid, o in objs.items():
        if o.type.name in ("Transform", "RectTransform"):
            transform_of[tt(pid)["m_GameObject"]["m_PathID"]] = pid
        elif o.type.name == "MonoBehaviour":
            behaviours.append(pid)

    def world(tid):
        """(position, rotation, lossy scale) of a transform."""
        chain = []
        while tid and tid in objs:
            chain.append(tt(tid))
            tid = chain[-1]["m_Father"]["m_PathID"]
        pos, rot, scale = (0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 1.0), (1.0, 1.0, 1.0)
        for t in reversed(chain):
            lp, lr, ls = t["m_LocalPosition"], t["m_LocalRotation"], t["m_LocalScale"]
            p = qrot(rot, (lp["x"] * scale[0], lp["y"] * scale[1], lp["z"] * scale[2]))
            pos = (pos[0] + p[0], pos[1] + p[1], pos[2] + p[2])
            rot = qmul(rot, (lr["x"], lr["y"], lr["z"], lr["w"]))
            scale = (scale[0] * ls["x"], scale[1] * ls["y"], scale[2] * ls["z"])
        return pos, rot, scale

    nodes = {}

    def node(go_id):
        """Adds a GameObject (and its parents, for the hierarchy and active state)."""
        if go_id in nodes or go_id not in objs:
            return
        go = tt(go_id)
        tid = transform_of.get(go_id)
        father = tt(tid)["m_Father"]["m_PathID"] if tid else 0
        parent = tt(father)["m_GameObject"]["m_PathID"] if father in objs else 0
        n = nodes[go_id] = {"name": go["m_Name"], "active": bool(go["m_IsActive"]), "parent": parent}
        if tid:
            pos, rot, scale = world(tid)
            RAW_WORLD[go_id] = (list(pos), list(rot), list(scale))
            n.update(pos=[round(x, 4) for x in pos], rot=[round(x, 5) for x in rot],
                     scale=[round(x, 4) for x in scale])
        kinds = sorted({objs[c["component"]["m_PathID"]].type.name for c in go["m_Component"]
                        if c["component"]["m_PathID"] in objs} - {"Transform", "RectTransform", "MonoBehaviour"})
        if kinds:
            n["unity"] = kinds
        for c in go["m_Component"]:
            o = objs.get(c["component"]["m_PathID"])
            if o is not None and o.type.name == "BoxCollider":
                b = tt(o.path_id)
                if not b.get("m_Enabled", 1):
                    n["box_off"] = True
                n["box"] = {k: [b[m][a] for a in "xyz"] for k, m in (("center", "m_Center"), ("size", "m_Size"))}
        # Its MonoBehaviours in m_Component order (GetComponents' order: a map projectile's
        # behaviours run in it; "components" below is sorted by type).
        order = [c["component"]["m_PathID"] for c in go["m_Component"]
                 if c["component"]["m_PathID"] in objs and objs[c["component"]["m_PathID"]].type.name == "MonoBehaviour"]
        if len(order) > 1:
            n["order"] = order
        if parent:
            node(parent)

    def asset_name(o):
        try:
            return o.peek_name()
        except Exception:
            return tt(o.path_id).get("m_Name", "") if o.path_id in objs else ""

    def convert(v):
        nonlocal externals
        if is_pptr(v):
            pid, fid = v["m_PathID"], v["m_FileID"]
            if not pid:
                return None
            if fid:
                if externals is None:
                    externals = next(iter(objs.values())).assets_file.externals
                ref = {"file": externals[fid - 1].name.rsplit("/", 1)[-1] if fid <= len(externals) else fid, "id": pid}
                # A MusicItem in the map's own shared assets: its id (the clip's name).
                o = shared.get((ref["file"], pid))
                if o is not None and o.type.name == "MonoBehaviour":
                    t = o.read_typetree()
                    if "locKey" in t and "clip" in t:
                        ref["music"] = t["id"]
                return ref
            o = objs.get(pid)
            if o is None:
                return {"missing": pid}
            t = o.type.name
            if t == "GameObject":
                node(pid)
                return {"go": pid}
            if t in ("Transform", "RectTransform"):
                go = tt(pid)["m_GameObject"]["m_PathID"]
                node(go)
                return {"go": go}
            if t == "MonoBehaviour":
                return {"comp": pid}
            go = tt(pid).get("m_GameObject") if t not in NAMED else None
            if go and go.get("m_PathID"):
                node(go["m_PathID"])
                return {"type": t, "go": go["m_PathID"]}
            return {"type": t, "name": asset_name(o)}
        if isinstance(v, dict):
            return {k: convert(x) for k, x in v.items()}
        if isinstance(v, list):
            # Raw byte arrays (a Unity event's cached data) as they are.
            return [convert(x) for x in v]
        return v

    components, unknown = [], 0
    for pid in behaviours:
        t = tt(pid)
        name = scripts.get(t["m_Script"]["m_PathID"])
        if name is None:
            unknown += 1
            continue
        if name in SKIP or name.startswith(SKIP_PREFIX):
            continue
        go = t["m_GameObject"]["m_PathID"]
        node(go)
        components.append({"id": pid, "type": name, "go": go, "enabled": bool(t.get("m_Enabled", 1)),
                           "fields": {k: convert(v) for k, v in t.items() if k not in BOILERPLATE}})
    scene_order = list(components)
    components.sort(key=lambda c: (c["type"], c["id"]))

    def world_f32(tid):
        """Transform.position in f32, per level from the point up (export_map.py's world_f32)."""
        import numpy as np
        f = np.float32
        p = [f(0.0), f(0.0), f(0.0)]
        while tid and tid in objs:
            tr = tt(tid)
            s, q, lp = tr["m_LocalScale"], tr["m_LocalRotation"], tr["m_LocalPosition"]
            p = [p[0] * f(s["x"]), p[1] * f(s["y"]), p[2] * f(s["z"])]
            if not (q["x"] == 0 and q["y"] == 0 and q["z"] == 0 and abs(q["w"]) == 1):
                p = [f(c) for c in qrot((q["x"], q["y"], q["z"], q["w"]), tuple(float(c) for c in p))]
            p = [p[0] + f(lp["x"]), p[1] + f(lp["y"]), p[2] + f(lp["z"])]
            tid = tr["m_Father"]["m_PathID"]
        return [float(c) for c in p]

    # A TrickyTracksTrainSender's "track": TrickyTracksTrainSender.GetTrainTrackPointsArray
    # (VERIFIED-DECOMP <GetTrainTrackPointsArray>d__5.MoveNext @0x181833e40) walks its path's
    # GetPoints (PolyLineNodes <GetPoints>d__4.MoveNext @0x18181bc70: each child's
    # Transform.position, or a child's own point source's points), as Unity world positions (f32).
    # (The path is a PolyLineNodes, a SKIP type: not in "components".) A child with a point source
    # of its own isn't followed: no track then.
    for c in components:
        if not c["type"].endswith(".TrickyTracksTrainSender"):
            continue
        pid = comp_id(c["fields"].get("path"))
        if pid not in objs:
            continue
        go = tt(tt(pid)["m_GameObject"]["m_PathID"])
        tid = transform_of.get(tt(pid)["m_GameObject"]["m_PathID"])
        kids = [k["m_PathID"] for k in tt(tid)["m_Children"]] if tid else []
        nested = any(objs[x["component"]["m_PathID"]].type.name == "MonoBehaviour"
                     for k in kids for x in tt(tt(k)["m_GameObject"]["m_PathID"])["m_Component"]
                     if x["component"]["m_PathID"] in objs)
        if go and kids and not nested:
            c["track"] = [world_f32(k) for k in kids]

    # MonoBehaviour assets of the map's own .sharedAssets that a component references, when they
    # are Assets.Scripts.Data.Behaviors.* (a projectile authored as an asset: TrickyTracks' train),
    # with what they reference in turn: "shared" {"<file>:<id>": {"type", "name", "fields"}}, a
    # reference within that file as {"file", "id"}.
    shared_out = {}

    def dump_shared(file, pid):
        key = f"{file}:{pid}"
        o = shared.get((file, pid))
        if key in shared_out or o is None or o.type.name != "MonoBehaviour":
            return
        t = o.read_typetree()
        name = scripts.get(t["m_Script"]["m_PathID"])
        if not name or not name.startswith("Assets.Scripts.Data.Behaviors."):
            return
        shared_out[key] = None

        def conv(v):
            if is_pptr(v):
                if not v["m_PathID"]:
                    return None
                if v["m_FileID"] == 0:
                    dump_shared(file, v["m_PathID"])
                    return {"file": file, "id": v["m_PathID"]}
                return {"file_id": v["m_FileID"], "id": v["m_PathID"]}
            if isinstance(v, dict):
                return {k: conv(x) for k, x in v.items()}
            if isinstance(v, list):
                return [conv(x) for x in v]
            return v
        shared_out[key] = {"type": name, "name": t.get("m_Name", ""),
                           "fields": {k: conv(v) for k, v in t.items() if k not in BOILERPLATE}}

    def find_refs(v):
        if isinstance(v, dict):
            if isinstance(v.get("file"), str) and "id" in v:
                dump_shared(v["file"], v["id"])
            for x in v.values():
                find_refs(x)
        elif isinstance(v, list):
            for x in v:
                find_refs(x)
    for c in components:
        find_refs(c["fields"])
    def active_chain(go):
        while go in objs:
            if not tt(go)["m_IsActive"]:
                return False
            tid = transform_of.get(go)
            father = tt(tid)["m_Father"]["m_PathID"] if tid else 0
            go = tt(father)["m_GameObject"]["m_PathID"] if father in objs else 0
        return True

    def scene_path(go):
        names = []
        while go in objs:
            names.append(tt(go)["m_Name"])
            tid = transform_of.get(go)
            father = tt(tid)["m_Father"]["m_PathID"] if tid else 0
            go = tt(father)["m_GameObject"]["m_PathID"] if father in objs else 0
        return "/".join(reversed(names))

    # Which scene object each model part of models/map_<key> is, by the scene path export_model.py writes
    # beside it. Objects that share a path are taken in the scene's order, a renderer's submeshes in a row,
    # those it drops (switched off, or inactive while no part of the path is marked "inactive" or, a holiday's, has its "events") left out.
    # A NestedPrefab's renderers are in .sharedAssets: parts of no scene object (null). (P-MAPPARTS: until
    # 2026-12-28 the parts were matched by their order in the file, which export_model.py no longer keeps:
    # every list came out empty, and what a sold obstacle hides stayed.)
    parts = []
    meta = os.path.normpath(os.path.join(OUT, "..", "models", f"map_{key}", "meta.json"))
    if os.path.exists(meta):
        metas = json.load(open(meta, encoding="utf-8"))["parts"]
        by_path = {}
        for i, q in enumerate(metas):
            by_path.setdefault(q.get("path"), []).append(i)
        owners = {}
        for pid, o in objs.items():
            if o.type.name not in ("MeshRenderer", "SkinnedMeshRenderer", "SpriteRenderer"):
                continue
            ref = tt(pid)["m_GameObject"]["m_PathID"]
            path = scene_path(ref)
            if path not in by_path or not tt(pid).get("m_Enabled", 1):
                continue
            if active_chain(ref) or any(metas[i].get("inactive") or metas[i].get("events") for i in by_path[path]):
                owners.setdefault(path, []).append((ref, max(1, len(tt(pid)["m_Materials"]))))
        parts = [None] * len(metas)
        for path, found in owners.items():
            left = list(by_path[path])
            for n, (ref, count) in enumerate(found):
                take, left = (left, []) if n + 1 == len(found) else (left[:count], left[count:])
                if take:
                    node(ref)
                for i in take:
                    parts[i] = ref
        if metas and not any(parts):
            print(key, "no model part matched", flush=True)
    # Animators, for the props that play clips.
    animators = []
    for pid, o in objs.items():
        if o.type.name == "Animator":
            t = tt(pid)
            go = t["m_GameObject"]["m_PathID"]
            node(go)
            animators.append({"go": go, "enabled": bool(t.get("m_Enabled", 1)), "controller": convert(t["m_Controller"])})
    d = os.path.join(OUT, key)
    os.makedirs(d, exist_ok=True)
    tmp = os.path.join(d, "mechanics.json.tmp")
    with open(tmp, "w", encoding="utf-8") as stream:
        out = {"key": key, "components": components, "animators": animators, "parts": parts,
               "nodes": {str(k): v for k, v in nodes.items()}}
        if shared_out:
            out["shared"] = shared_out
        json.dump(out, stream, separators=(",", ":"))
    os.replace(tmp, os.path.join(d, "mechanics.json"))
    # MapLoader.GatherMapBloonPathSpawners: currentMap.GetComponentInChildren<PathSpawner>(), the first
    # active one depth first, a GameObject before its children.
    # (GetComponentInChildren takes a GameObject's FIRST PathSpawner: Bazaar has two on one object,
    # an AlternateRoundSplitter's and a BloonTagOnlySplitter's; recording map_bazaar_dart_205_r40
    # alternates by round.)
    spawners = {}
    for c in components:
        if c["type"].endswith(".PathSpawner") and c["enabled"]:
            spawners.setdefault(c["go"], c["id"])
    map_go = next((c["go"] for c in components if c["type"].endswith(".Unity.Map.Map")), None)
    first_spawner, stack = None, [map_go] if map_go else []
    while stack and first_spawner is None:
        go = stack.pop()
        if go not in objs or not tt(go)["m_IsActive"]:
            continue
        first_spawner = spawners.get(go)
        children = tt(transform_of[go])["m_Children"] if go in transform_of else []
        stack += [tt(ch["m_PathID"])["m_GameObject"]["m_PathID"] for ch in reversed(children) if ch["m_PathID"] in objs]
    write_spawner(d, components, nodes, scene_order, parts, first_spawner)
    # What stands on the map and blinks (EyesBlink's eyeMeshRenderer: Midnight Mansion's portraits): each one's model parts, beside the model.
    lids = [[i for i, p in enumerate(parts) if p == ((c["fields"].get("eyeMeshRenderer") or {}).get("go") or -1)] for c in components
            if c["type"].endswith(".EyesBlink")]
    blinks = os.path.join(os.path.dirname(meta), "blinks.json")
    if any(lids):
        json.dump([x for x in lids if x], open(blinks, "w"))
    elif os.path.exists(blinks):
        os.remove(blinks)
    print(key, len(components), "scripts", len(nodes), "nodes", unknown, "unknown", flush=True)


def refresh_logic(d):
    """`--logic <out dir> <key>...`: map.json's "logic" again from an existing mechanics.json (no game
    needed), when map.json's areas already carry their ids."""
    mech = os.path.join(d, "mechanics.json")
    path = os.path.join(d, "map.json")
    if not (os.path.exists(mech) and os.path.exists(path)):
        return
    m = json.load(open(mech, encoding="utf-8"))
    data = json.load(open(path, encoding="utf-8"))
    if not data["areas"] or "id" not in data["areas"][0]:
        return
    components = m["components"]
    nodes = {int(k): v for k, v in m["nodes"].items()}
    logic = map_logic({c["id"]: c for c in components}, components, nodes, m.get("parts") or [], os.path.basename(d))
    # (Platforms' authored outlines come from the unrounded transforms only a full export has.)
    if logic and (data.get("logic") or {}).get("platforms"):
        logic["platforms"] = data["logic"]["platforms"]
    if data.get("logic") != logic:
        data["logic"] = logic
        tmp = path + ".tmp"
        with open(tmp, "w", encoding="utf-8") as stream:
            json.dump(data, stream)
        os.replace(tmp, path)
        print(os.path.basename(d), "logic written", flush=True)


def main():
    if GAME == "--logic":
        for key in KEYS:
            refresh_logic(os.path.join(OUT, key))
        return
    if GAME == "--buffs":
        for key in KEYS:
            refresh_area_buffs(os.path.join(OUT, key))
        return
    scripts = monoscripts()
    for key in KEYS:
        export(key, scripts)


main()
