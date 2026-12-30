"""Every boss tier's stats and behaviours, into local_extracted/game/bosses.json, and their models into
local_extracted/models/bosses/<prefab>; the minions boss behaviours spawn (Tombstone*, Undead*,
MiniLych*, DreadRockBloon*) and the Diamondback's head, middle and tail segments and diamond bloons
into local_extracted/game/boss_minions.json.

    python -I export_bosses.py <game install> [--data-only]

A boss is mostly data: HealthPercentTriggerModel and its siblings name actions by id (spawn bloons,
fireballs, speed changes...), so the file keeps each behaviour whole, by the game's own type and field
names, for the runtime to read. docs/dev/BOSSES.md explains them. Proprietary data: local use only.
"""
import json
import shutil
import os
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

FAMILIES = ("Bloonarius", "Lych", "Vortex", "Dreadbloon", "Phayze", "Blastapopoulos", "Diamondback")
# A tier's id: the family, "Elite"?, the tier. (DiamondbackHead1, DiamondbackDiamondBloonElite2... are
# the Diamondback's segments and bloons, exported with the minions.)
TIER = re.compile(rf"({'|'.join(FAMILIES)})(Elite)?(\d*)")
SEGMENTS = ("DiamondbackHead", "DiamondbackMiddle", "DiamondbackTail", "DiamondbackDiamondBloon")
ROOT = Path("local_extracted")
OUT = ROOT / "game/bosses.json"
MINIONS_OUT = ROOT / "game/boss_minions.json"
MINIONS = ("Tombstone", "Undead", "MiniLych", "DreadRockBloon") + SEGMENTS
SKIP = {"runtimeTypeIndex", "isTower", "childDependants"}
# Version of how a boss model folder is exported (written into its meta.json as "boss_export"); a
# folder with an older or no version is exported again. 2: boss shaders translated (Phayze, Lych, Vortex).
BOSS_EXPORT = 8  # 8: clip players in the rig (Lych's chain, the elite Phayze's fins), which the folders without an inner.json have none of; 7: nodes scripts turn in the rig (the Diamondback's propellers and sand); 6: 8 without 7; 5: material curves (Bloonarius' fog), mirrored parts keep their winding; 4: their own overlays (fire, glue, stuns), nested Animators, turning parts; 3: every boss with its rig (export_boss_rig.py)


def current(folder):
    """Exported as the current version needs (no "boss_export" is version 1)."""
    try:
        version = json.loads((folder / "meta.json").read_text(encoding="utf-8")).get("boss_export", 1)
        return version >= BOSS_EXPORT or version == 7 and not (folder / "inner.json").exists()
    except (OSError, ValueError):
        return False


def read_text(path):
    """A decoded file, or its zstd copy (pack_storage.py) when only that is there."""
    if path.is_file():
        return path.read_text(encoding="utf-8")
    import zstandard
    with open(path.with_name(path.name + ".zst"), "rb") as stream:
        return zstandard.ZstdDecompressor().stream_reader(stream).read().decode("utf-8")


def load():
    objs = {}
    for line in read_text(ROOT / "decoded/named/objects.jsonl").splitlines():
        if line:
            record = json.loads(line)
            objs[record["i"]] = record
    values = {int(k): v for k, v in json.loads(read_text(ROOT / "decoded/values.json")).items()}
    return objs, values


def rules(objs, values, prefabs, audio, seen=None):
    """({boss tier id: its rules}, {minion id: its rules}) of a decoded game model (official_mods.py reads a
    mod's changed bosses with it too; `seen` collects the nodes looked at)."""
    def plain(value):
        """A model as nested JSON; asset GUIDs become their names."""
        if isinstance(value, str):
            if value in prefabs:
                return prefabs[value].removesuffix(".prefab")
            if value in audio:
                return audio[value].rsplit(".", 1)[0]
            return value
        if isinstance(value, list):
            return [plain(v) for v in value]
        if not isinstance(value, dict):
            return value
        if "$ref" in value:
            i = value["$ref"]
            if seen is not None:
                seen.add(i)
            value = objs[i] if i in objs else values.get(i)
            if not isinstance(value, dict):
                return plain(value)
        if "type" in value and "f" in value:
            fields = {k: plain(v) for k, v in value["f"].items() if k not in SKIP}
            return {"type": value["type"], **{k: v for k, v in fields.items() if v not in (None, "", [])}}
        if "items" in value:
            if seen is not None:
                seen.update(i for i in value["items"] if isinstance(i, int))
            return [plain(objs[i] if i in objs else values.get(i)) for i in value["items"] if i]
        return {k: plain(v) for k, v in value.items()}

    bosses = {}
    minions = {}
    for record in objs.values():
        if record["type"] != "BloonModel":
            continue
        f = record["f"]
        name = f.get("id", "")
        if name.startswith(MINIONS):
            # (Their stats are in game.json's bloons too; this keeps the behaviour models.)
            # ("model": its display prefab = the folder in models/extra; drawn by main.rs.)
            minions[name] = {"baseId": f.get("baseId"), "model": prefabs.get(f.get("display"), "").removesuffix(".prefab"),
                             "damage_models": [{"model": prefabs.get(x["displayPath"], x["displayPath"]).removesuffix(".prefab"), "health": x["healthPercent"]}
                                               for x in plain(f.get("damageDisplayStates")) or [] if x and x.get("displayPath")],
                             "health": f.get("maxHealth"), "speed": f.get("speed"),
                             "radius": f.get("radius"), "tags": plain(f.get("tags")) or [],
                             "behaviors": [b for b in plain(f.get("behaviors")) or []
                                           if b and b.get("type") not in ("ShowDamageTextModel", "DisplayModel")]}
            if f.get("baseId") == "DiamondBloon":
                # (No mesh: sprites, in game.json's display and damage_displays.)
                minions[name].update(model="", damage_models=[])
        tier = TIER.fullmatch(name)
        if not tier:
            continue
        family, elite = tier[1], bool(tier[2])
        # (The Diamondback itself shows nothing (EmptyPrefab): its segments are the snake.)
        model = prefabs.get(f.get("display"), "").removesuffix(".prefab")
        bosses[name] = {"family": family, "elite": elite, "tier": int(tier[3] or 0),
                        "model": "" if model == "EmptyPrefab" else model,
                        "health": f.get("maxHealth"), "speed": f.get("speed"), "radius": f.get("radius"),
                        "behaviors": [b for b in plain(f.get("behaviors")) or []
                                      if b and b.get("type") not in ("ShowDamageTextModel", "DisplayModel")]}
    return bosses, minions


def main():
    objs, values = load()
    prefabs = json.loads((ROOT / "catalog_prefabs.json").read_text(encoding="utf-8"))
    audio = json.loads((ROOT / "catalog_audio.json").read_text(encoding="utf-8"))

    bosses, minions = rules(objs, values, prefabs, audio)
    OUT.write_text(json.dumps(bosses, separators=(",", ":")), encoding="utf-8")
    print(len(bosses), "boss tiers", OUT.stat().st_size >> 10, "KB", flush=True)
    MINIONS_OUT.write_text(json.dumps(minions, separators=(",", ":")), encoding="utf-8")
    print(len(minions), "boss minions", MINIONS_OUT.stat().st_size >> 10, "KB", flush=True)
    if "--data-only" in sys.argv:
        return

    from model_batch import run
    paths = json.loads((ROOT / "all_container_paths.json").read_text(encoding="utf-8"))
    only = next((a.removeprefix("--only=") for a in sys.argv if a.startswith("--only=")), None)
    jobs = []
    wanted = [(b["model"], b["family"], f"Assets/BossBloons/{b['family']}/Prefabs/{b['model']}.prefab") for b in bosses.values()]
    for model, family, prefab in sorted(wanted):
        if not model or only and only not in model:
            continue
        if prefab not in paths:
            print("no prefab", prefab, flush=True)
            continue
        out = ROOT / "models/bosses" / model
        stale = (out / "meta.json").exists() and not current(out)
        if stale or not (out / "meta.json").exists():
            # (Its bundle by the container index: 58.0 moved some tiers to asset_library.)
            # An out-of-date folder (older BOSS_EXPORT) is exported again beside it and swapped in
            # when done, so a failed export leaves the old model.
            target = out.with_name(out.name + ".new") if stale else out
            shutil.rmtree(target, ignore_errors=True)
            jobs.append([str(target), paths[prefab].rsplit("_", 1)[0], prefab])
    # The minions' displays and their damage stages, with their Animators (a tombstone rises, a mini Lych has a boss's layers).
    by_name = {}
    for p in paths:
        if "/Bloons/Graphics/Prefabs" in p or "/BossBloons/" in p:
            by_name.setdefault(p.rsplit("/", 1)[-1].removesuffix(".prefab"), p)
    # (And the whole snakes the Diamondback's entrance and death effects hold: particles.rs draws no skinned mesh, main.rs plays these.)
    shown = {b["effectModel"]["assetId"] for t in bosses.values() for b in t["behaviors"] if b["type"] in ("BloonSpawnEffectModel", "BloonDeathEffectModel")}
    for name in sorted(shown | {n for m in minions.values() for n in [m["model"], *(d["model"] for d in m["damage_models"])] if n}):
        if (only and only not in name) or name not in by_name:
            continue
        out = ROOT / "models/extra" / name
        if not (out / "meta.json").exists() or not current(out):
            target = out.with_name(out.name + ".new") if out.exists() else out
            shutil.rmtree(target, ignore_errors=True)
            jobs.append([str(target), paths[by_name[name]].rsplit("_", 1)[0], by_name[name]])
    if jobs:
        os.environ["RRBTD6_ANIM_RIG"] = "1"  # (the workers': export_animated.RIG)
        run(sys.argv[1], jobs)
        for job in jobs:
            done = Path(job[0])
            if not (done / "meta.json").exists():
                shutil.rmtree(done, ignore_errors=True) if done.name.endswith(".new") else None
                continue
            meta = json.loads((done / "meta.json").read_text(encoding="utf-8"))
            meta["boss_export"] = BOSS_EXPORT
            (done / "meta.json").write_text(json.dumps(meta, separators=(",", ":")), encoding="utf-8")
            if done.name.endswith(".new"):
                final = done.with_name(done.name[:-4])
                old = final.with_name(final.name + ".old")
                shutil.rmtree(old, ignore_errors=True)
                os.replace(final, old)
                os.replace(done, final)
                shutil.rmtree(old, ignore_errors=True)
    # Most of a boss model's size; tiers in a family share theirs, which the dedupe step links.
    import zstandard
    for attach in (ROOT / "models/bosses").glob("*/attach.bin"):
        attach.with_name("attach.bin.zst").write_bytes(zstandard.ZstdCompressor(level=9).compress(attach.read_bytes()))
        attach.unlink()
    total = sum(f.stat().st_size for f in (ROOT / "models/bosses").rglob("*") if f.is_file())
    print(len(jobs), "models exported;", total >> 20, "MB in models/bosses", flush=True)


if __name__ == "__main__":
    main()
