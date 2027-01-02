"""Extract everything the game loads from your own BTD6 install, in one command, without bash.

Runs every exporter in dependency order with this Python interpreter, from ROOT (a folder
holding tools/; the output goes to ROOT/local_extracted and ROOT/research/dumps). Finished
steps are recorded in local_extracted/.extract_state.json and skipped on the next run unless
the game build changed (everything re-runs) or the step's STEP_VERSIONS entry was raised. Output is proprietary game data: keep it local, never
redistribute.

Usage: python -I tools/extract_all.py --game "<BTD6 folder>" [--root DIR] [--only STEP ...] [--force]
"""
import argparse
import glob
import hashlib
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import threading

# Every Python this starts reads and writes text as UTF-8 whatever the Windows code page (cp932,
# cp936 ...): -I ignores PYTHON* variables, so the launches also pass -X utf8.
os.environ["PYTHONUTF8"] = "1"
import time
import traceback
from pathlib import Path
from collections import deque
sys.path.insert(0, str(Path(__file__).resolve().parent))
from extraction_progress import Progress, load_history
import content_check
import install_check

TOWERS = ["DartMonkey", "TackShooter", "BombShooter", "SniperMonkey", "BoomerangMonkey", "IceMonkey", "GlueGunner",
          "NinjaMonkey", "WizardMonkey", "SuperMonkey", "SpikeFactory", "BananaFarm", "MonkeyVillage", "Druid",
          "Alchemist", "Desperado", "MortarMonkey", "DartlingGunner", "EngineerMonkey", "HeliPilot", "MonkeyAce"]
FRONTEND_SCENES = ["QuestBrowserUI", "TowerGiftBoxUI", "GameEventsUI", "LinkFriendsUI", "TeamsBrowserUI", "PerksUI",
                   "CoopQuickMatchUI", "CoopJoinMatchUI", "MonkeySelectUI", "HeroDetailsUI", "KnowledgeMainUI",
                   "KnowledgeSkillTreeUI", "PlaySocialUI", "PowersSelectUI", "StoreUI",
                   "TrophyStoreUI", "MailboxUI", "MapSelectUI"]
CORE_SCENES = {
    "MainMenuUI": "Assets/UI - New/MainMenuUi.unity",
    **{name: f"Assets/UI - New/Scenes/{name}.unity" for name in
       ["DifficultySelectUI", "ModeSelectUI", "SettingsUI", "ExtraSettingsUI", "AccessibilitySettingsUI", "HotkeysUI",
        "LanguageSelectUI"]},
    # (CoopVictoryUI / CoopDefeatUI: a co-op match's end screens, CoopVictoryScreen / CoopDefeatScreen.)
    **{name: f"Assets/UI - New/Scenes/EndGame/{name}.unity" for name in ["VictoryUI", "DefeatUI", "CoopVictoryUI", "CoopDefeatUI"]},
    # BossVictoryScreen / BossDefeatScreen: a boss game's end screens (InGame opens them in place of
    # VictoryUI / DefeatUI; BossCoopVictoryUI for a co-op boss game).
    **{name: f"Assets/UI - New/Scenes/EndGame/{name}.unity" for name in ["BossVictoryUI", "BossDefeatUI", "BossCoopVictoryUI"]},
}


class Chain(list):
    """A Ctx.parallel job made of jobs run one after another on one worker (each reads what the
    one before it wrote)."""


POOLED = threading.local()  # .on: this thread is one of Ctx.parallel's workers


class ShortOfMemory(subprocess.CalledProcessError):
    """An exporter that caught a MemoryError on some items and carried on: they'd be missing without a word."""


class Ctx:
    def __init__(self, game, root):
        self.game, self.root = Path(game), Path(root)
        self.aa = self.game / "BloonsTD6_Data/StreamingAssets/aa/StandaloneWindows64/Full"
        self.meta = self.game / "BloonsTD6_Data/il2cpp_data/Metadata/global-metadata.dat"
        self.out = self.root / "local_extracted"
        self.progress = None
        self.log_lock = threading.Lock()

    def note_time(self, **line):
        """A line of .extract_profile.jsonl: wall times, kept with the install (an update adds to it)."""
        try:
            with open(self.out / ".extract_profile.jsonl", "a", encoding="utf-8") as log:
                log.write(json.dumps(line) + "\n")
        except OSError:
            pass  # Never let the timing log hide a step's own result.

    def py(self, script, *args, env=None, progress=(0., 1.)):
        """Run one tools/ script with this interpreter (isolated mode), from ROOT."""
        cmd = [sys.executable, "-X", "utf8", "-I", str(self.root / script), *map(str, args)]
        # unitypy_lowmem (via sitecustomize) streams large bundles through a disk cache.
        full_env = dict(os.environ, OPENBLAS_NUM_THREADS="1", OMP_NUM_THREADS="1", MKL_NUM_THREADS="1", PYTHONIOENCODING="utf-8", PYTHONUTF8="1", RRBTD6_TOOLS=str(self.root / "tools"),
                        RRBTD6_BUNDLE_CACHE=str(self.out / "_bundle_cache"), **(env or {}))
        print("  Preparing:", Path(script).stem.replace('_', ' '), flush=True)
        began = time.time()
        try:
            for attempt in (1, 2):
                try:
                    self._run(cmd, full_env, progress, script)
                    break
                except ShortOfMemory:
                    # On a pool's worker: parallel() runs the job again by itself, after the others.
                    if getattr(POOLED, "on", False):
                        raise
                    print(f"  {Path(script).stem} ran short of memory: " + ("running it again" if attempt == 1 else
                          "WARNING, what it named in .extract.log is missing"), flush=True)
        finally:
            # Per-exporter wall time, for finding where setup time goes.
            self.note_time(script=script, args=[str(a) for a in args][1:4], seconds=round(time.time() - began, 2))

    def _run(self, cmd, full_env, progress, script=""):
        if self.progress is None:
            subprocess.run(cmd, cwd=self.root, env=full_env, check=True)
            return
        tail = deque(maxlen=30)
        short = False
        with subprocess.Popen(cmd, cwd=self.root, env=full_env, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace", bufsize=1) as child:
            for line in child.stdout:
                line = line.rstrip()
                if self.progress.child(line, progress):
                    continue
                tail.append(line)
                short = short or "MemoryError" in line
                # Everything exporters print, for finding failures they catch and carry on from.
                try:
                    with self.log_lock, open(self.out / ".extract.log", "a", encoding="utf-8") as log:
                        log.write(f"{Path(script).stem}: {line}" + chr(10))
                except OSError:
                    pass
                if os.environ.get("RRBTD6_SETUP_VERBOSE") == "1":
                    print(line, flush=True)
            code = child.wait()
        if code:
            print("\n".join(tail), flush=True)
            error = subprocess.CalledProcessError(code, cmd)
            error.cause = failure_cause(tail)
            raise error
        if short:
            raise ShortOfMemory(1, cmd)

    def parallel(self, label, jobs, per_worker):
        """Run independent, repeatable [script, *args, optional env dict] jobs on a worker pool sized by free memory
        (per_worker: measured peak per process plus headroom). A failure stops unstarted jobs;
        those and the failed ones then run again one at a time, in case it was memory (other
        programs can use it up after the pool was sized), and a second failure is raised."""
        from concurrent.futures import ThreadPoolExecutor, as_completed
        from assets.model_batch import worker_count
        if not jobs:
            return
        count = min(len(jobs), worker_count(per_worker=per_worker, max_workers=12),
                    max(1, int(os.environ.get("RRBTD6_SETUP_WORKERS", "12"))))
        print(f"{label}: {count} parallel worker(s), {len(jobs)} job(s)", flush=True)
        stopped = threading.Event()

        def call(job):
            # Each job's own progress says nothing about the group's; finished jobs move the bar.
            if isinstance(job, Chain):
                for step in job:
                    call(step)
            elif isinstance(job[-1], dict):
                self.py(*job[:-1], env=job[-1], progress=(0., 0.))
            else:
                self.py(*job, progress=(0., 0.))

        took = []

        def run(job):
            if stopped.is_set():
                return False
            began = time.time()
            POOLED.on = True
            try:
                call(job)
                took.append((time.time() - began, job))
                return True
            except Exception:
                stopped.set()
                return False

        done = 0

        def report():
            if self.progress is not None:
                self.progress.update(done, len(jobs), f"{label}: {done}/{len(jobs)}")

        with ThreadPoolExecutor(max_workers=count) as pool:
            futures = {pool.submit(run, job): job for job in jobs}
            again = []
            for future in as_completed(futures):
                if future.result():
                    done += 1
                    report()
                else:
                    again.append(futures[future])
        # The slowest jobs: when one dominates, more workers can't shorten the group.
        if took:
            slow = sorted(took, key=lambda t: -t[0])[:3]
            name = lambda job: (" + ".join(name(s) for s in job) if isinstance(job, Chain) else
                                ' '.join(os.path.basename(str(a)) for a in job[:1] + job[2:4] if not isinstance(a, dict)))
            print(f"{label}: slowest " + ", ".join(f"{secs:.0f}s {name(job)}" for secs, job in slow), flush=True)
        if again:
            print(f"{label}: retrying {len(again)} job(s) one at a time", flush=True)
        for job in again:
            call(job)
            done += 1
            report()

    def beside(self, script, *args):
        """Start one exporter in the background (its own progress isn't shown) while the step goes
        on; the returned function waits for it and raises its error. Only for an exporter whose
        output nothing before that wait reads, and which reads nothing written meanwhile."""
        error = []

        def go():
            try:
                self.py(script, *args, progress=(0., 0.))
            except BaseException as e:
                error.append(e)
        thread = threading.Thread(target=go)
        thread.start()

        def wait():
            thread.join()
            if error:
                raise error[0]
        return wait

    def bundle(self, pattern):
        found = sorted(glob.glob(str(self.aa / pattern)))
        if not found:
            raise FileNotFoundError(f"no bundle matches {pattern}")
        return found[0]

    def containers(self):
        return json.loads((self.out / "all_container_paths.json").read_text(encoding="utf-8"))


# ---- steps ---------------------------------------------------------------------------------

# Budget for an exporter process in a parallel group: a UI dump opening five bundles measured
# 0.77 GiB at peak, an effects process 1.06 GiB. 1.5 GiB (with worker_count's 2 GiB kept free):
# on a 24 GB Mac 11 effects workers instead of 7, setup 557 s -> 538 s with the whole run's peak
# memory 11.6 -> 11.8 GiB; a job that still fails is retried one at a time. Jobs in a group write
# separate files; what reads them runs after the group.
UI_WORKER = 3 << 29


def ensure_metadata(c):
    """The game metadata dumps a later step reads, made again when they're missing: an update re-runs
    a bumped step in a staged tree, and a finished install doesn't keep research/dumps."""
    dumps = c.root / "research/dumps"
    # (And when they're from another game build: the decoder reads the build's own methods and setter
    # schemas; 58.2's model with 58.0's dumps stopped in decode.py, no Read_ call found.)
    stamp = dumps / "metadata_fingerprint.txt"
    fresh = stamp.is_file() and stamp.read_text(encoding="utf-8").strip() == fingerprint(c)
    if not fresh or not all((dumps / n).is_file() for n in ("methods-all.jsonl", "types.jsonl", "field_offsets.json", "setter_schemas.json")):
        metadata(c)


def metadata(c):
    dumps = c.root / "research/dumps"
    dumps.mkdir(parents=True, exist_ok=True)
    # Field and base types straight from the game's files (tools/il2cpp/type_dump.py), so setup needs
    # neither MelonLoader nor a first start of BTD6.
    c.parallel("Game metadata", [
        ["tools/il2cpp/type_dump.py", c.meta, c.game / "GameAssembly.dll", dumps / "types.jsonl"],
        ["tools/il2cpp/il2cpp_meta.py", c.meta, c.game / "GameAssembly.dll", dumps / "methods-all.jsonl", "*"],
        ["tools/il2cpp/field_offsets.py", c.meta, c.game / "GameAssembly.dll", dumps / "field_offsets.json"]], UI_WORKER)
    c.py("tools/il2cpp/setter_schema.py", c.game / "GameAssembly.dll", dumps / "methods-all.jsonl", dumps / "setter_schemas.json")
    (dumps / "metadata_fingerprint.txt").write_text(fingerprint(c), encoding="utf-8")


def sim_model(c):
    ensure_metadata(c)
    dumps = c.root / "research/dumps"
    gm = c.out / "game_model"
    c.py("tools/unityfs/unityfs.py", "extract", c.bundle("game_model_assets_all_*.bundle"), gm)
    import UnityPy
    env = UnityPy.load(glob.glob(str(gm / "CAB-*"))[0])
    for o in env.objects:
        if o.type.name == "TextAsset":
            t = o.read()
            data = t.m_Script.encode("utf-8", "surrogateescape") if isinstance(t.m_Script, str) else bytes(t.m_Script)
            (gm / f"{t.m_Name}.bytes").write_bytes(data)
    c.py("tools/sim_model/decode.py", c.game / "GameAssembly.dll", dumps / "methods-all.jsonl",
         dumps / "setter_schemas.json", gm / "sim_model.bytes", c.out / "decoded")
    # types.jsonl; installs prepared before it existed have MelonLoader's dump in the same shape.
    types = dumps / "types.jsonl" if (dumps / "types.jsonl").exists() else dumps / "Assembly-CSharp.jsonl"
    c.py("tools/sim_model/name_records.py", c.out / "decoded", dumps / "field_offsets.json", types)


def cab_index(c):
    """CAB name (lower case) -> bundle file (resolves cross-bundle references), Full and the
    bundles only in Half: tools/assets/cab_index.py, the format its readers expect."""
    c.py("tools/assets/cab_index.py", c.game)


def container_index(c):
    """Addressables container path -> bundle file (what build_display_plan.py builds when missing),
    built again on every run of this step: after a BTD6 update the old index named the previous
    build's bundles (and where its prefabs were), which every exporter that asks it then missed.
    Before the catalogs, which find sprites by it (index_sprite_guids.py)."""
    (c.out / "all_container_paths.json").unlink(missing_ok=True)
    c.py("tools/assets/build_display_plan.py", c.game)
    import data_pack
    data_pack.keep_known(c.out)


def rounds_maps(c):
    c.py("tools/assets/export_rounds.py", c.game, c.out / "data")
    keys = sorted({Path(b).name[4:].split("_scenes_all_")[0] for b in glob.glob(str(c.aa / "map_*_scenes_all_*.bundle"))} - {"baseeditormap"})
    from assets.model_batch import few
    keys = sorted({*few(keys), *({"tutorial"} & set(keys))})  # (game_data reads that map)
    # One map pair measured 0.16-0.26 GiB peak working set; 1 GiB each leaves ample headroom.
    c.parallel("Maps", [["tools/assets/export_map_pair.py", c.game, k, c.out / "maps", c.out / f"models/map_{k}"] for k in keys
                        if not ((c.out / f"maps/{k}/map.json").exists() and (c.out / f"models/map_{k}/meta.json").exists())], 1 << 30)


def map_mechanics(c):
    """Removeables, map events, clickable items and prop scripts (maps/<key>/mechanics.json)."""
    keys = sorted({Path(b).name[4:].split("_scenes_all_")[0] for b in glob.glob(str(c.aa / "map_*_scenes_all_*.bundle"))})
    # Only playable maps: baseeditormap has no map.json.
    keys = [k for k in keys if (c.out / f"maps/{k}/map.json").exists()]
    # (Models from before their standing pictures and all that starts switched off were in them: again, for the parts' numbers.)
    metas = [(k, c.out / f"models/map_{k}/meta.json") for k in keys]
    c.parallel("Map models", [["tools/assets/export_model.py", c.game, m.parent, "scene", f"map_{k}"] for k, m in metas
                              # (Without its spaces: finish took them out.)
                              if m.exists() and '"pictures":1' not in m.read_text(encoding="utf-8")[-200:].replace(" ", "")], 1 << 30)
    c.py("tools/assets/export_map_mechanics.py", c.game, c.out / "maps", *keys)
    c.py("tools/assets/export_map_clips.py", c.game, c.out / "maps", *keys)
    # The co-op divisions' placement areas, the same for every map (Game.coopLayouts).
    c.py("tools/assets/export_coop_areas.py", c.game, c.out / "game/coop_areas.json")


def map_props(c):
    """Map props' idle animation (models/map_<key>/motion.json: the Animators that sway trees,
    bushes and grass, map_motion.rs) and the scenes' transparent materials (blend.json)."""
    keys = sorted(p.parent.name[4:] for p in (c.out / "models").glob("map_*/meta.json"))
    # Once, on installs from before map_props 10: the maps with a two-texture shader (export_model.TRANSLATED) again.
    for k in keys:
        parts = json.loads((c.out / f"models/map_{k}/meta.json").read_text(encoding="utf-8"))["parts"]
        if any(p.get("shader") == "Shader Graphs/UnlitWithDiffuseLerp" and not p.get("shader_file") for p in parts):
            c.py("tools/assets/export_model.py", c.game, c.out / f"models/map_{k}", "scene", f"map_{k}")
    c.py("tools/assets/export_map_blend.py", c.game, *keys)
    # The scenes' sprites (shadows under props, candle rings, fairy lights) as parts of the models, before what moves them.
    c.parallel("Map sprites", [["tools/assets/export_map_sprites.py", c.game, *keys[i:i + 4]] for i in range(0, len(keys), 4)], 2 << 30)
    # The digits of the maps' clocks (map_texts.rs).
    c.py("tools/assets/export_font.py", c.game, "map_workshop_scenes_all", "DS-DIGIB SDF", "DS-Digital", c.out / "fonts/clock")
    # Four maps a process (a few seconds each); 2 GiB covers the largest scenes (-ouch).
    c.parallel("Map props", [["tools/assets/export_map_motion.py", c.game, *keys[i:i + 4]]
                             for i in range(0, len(keys), 4)], 2 << 30)


def map_editor(c):
    """The Map Editor's items for community custom maps (docs/dev/research/custom-maps.md):
    map_editor/map_editor.json (props with their baked areas, stamps, area / terrain / track
    textures) and their textures, then the props' models (models/map_editor) and ambient effects."""
    c.py("tools/assets/export_map_editor.py", c.game, c.out / "map_editor")
    c.py("tools/assets/export_map_editor_models.py", c.game)


def catalogs(c):
    cat = c.game / "BloonsTD6_Data/StreamingAssets/aa/catalog.bin"
    c.parallel("Catalogs", [
        ["tools/assets/catalog_guids.py", cat, c.out / "catalog_guids.json"],
        ["tools/assets/catalog_bin.py", cat, c.out / "catalog_paths.json"],
        ["tools/assets/catalog_audio.py", cat, c.out / "catalog_audio.json"],
        ["tools/assets/catalog_audio.py", cat, c.out / "catalog_prefabs.json", "prefab"],
        ["tools/assets/catalog_audio.py", cat, c.out / "catalog_sprites.json", "png"],
        ["tools/assets/index_sprite_guids.py", c.game, c.out / "catalog_sprite_paths.json"]], UI_WORKER)


def sprites(c):
    # The full export includes the gameplay atlases. Exporting those first decoded and
    # wrote the exact same sprites twice on every fresh installation.
    c.parallel("Sprites and fonts", [
        ["tools/assets/export_sprites.py", c.game, c.out / "sprites"],
        ["tools/assets/export_font.py", c.game, "localization_assets_all", "Btd6FontTitleSDF", "Luckiest Guy", c.out / "fonts/title"],
        ["tools/assets/export_font.py", c.game, "localization_assets_all", "Btd6FontBodySDF", "Source Sans Pro", c.out / "fonts/body"],
        ["tools/assets/export_text.py", c.game, c.out / "text", "localization_assets_all_*.bundle",
         "Assets/Data/Localization/Locs/English/English.xml"]], UI_WORKER)


def languages(c):
    """Every language's text table, its fonts (and their fallbacks) and the Language screen's list
    (text/languages.json): export_languages.py, docs/dev/research/languages.md."""
    c.py("tools/assets/export_languages.py", c.game, c.out)
    # (The English pair again, beside the sprites on a first install: their letters' own sizes and pairs.)
    for name, family, folder in (("Btd6FontTitleSDF", "Luckiest Guy", "title"), ("Btd6FontBodySDF", "Source Sans Pro", "body")):
        c.py("tools/assets/export_font.py", c.game, "localization_assets_all", name, family, c.out / "fonts" / folder)


def mapset(c):
    """MapSet (map ids, tiers, music); matches map images, so it runs after sprites."""
    (c.out / "data").mkdir(exist_ok=True)  # (the first step that writes there)
    c.py("tools/assets/export_mapset.py", c.game, c.out / "data/mapset.json")
    # Where the game's menus read it (frontend.rs, local_profile.rs, main.rs).
    (c.out / "ui").mkdir(exist_ok=True)
    shutil.copyfile(c.out / "data/mapset.json", c.out / "ui/mapset.json")


def drop_map_models(c):
    """Once, on installs from before rounds_maps 3: remove the maps' models (their meta.json, which
    the step checks) so they are exported again with one-bone skinned meshes posed by their bones."""
    models = c.out / "models"
    dropped = 0
    for meta in models.glob("map_*/meta.json") if models.is_dir() else []:
        meta.unlink(missing_ok=True)
        dropped += 1
    print(f"{dropped} map models will be exported again", flush=True)


def drop_castle_revenge_map(c):
    """Once, on installs from before rounds_maps 7: remove Castle Revenge's map.json (which the step
    checks) so it is exported again without the paths under its inactive "Paths" group (the only map
    with such paths; map_mechanics 17 then adds its logic again)."""
    (c.out / "maps/castlerevenge/map.json").unlink(missing_ok=True)


def drop_inactive_area_maps(c):
    """Once, on installs from before rounds_maps 13: remove the map.json of the two maps with an Area
    under an inactive object, so they are exported again without it (P-AREAHIERARCHY)."""
    for k in ("enchantedglade", "trickytracks"):
        (c.out / f"maps/{k}/map.json").unlink(missing_ok=True)


def drop_maps_without_point_ids(c):
    """Once, on installs from before rounds_maps 13: remove every map.json whose paths lack
    "has_id" (P-PTINFOID), so it is exported again. export_map_pair.py skips a map that has its
    map.json, so raising the step alone left an update's maps without it."""
    for meta in (c.out / "maps").glob("*/map.json"):
        try:
            paths = json.loads(meta.read_text(encoding="utf-8")).get("paths") or []
        except (OSError, ValueError, AttributeError):
            paths = [{"points": [1]}]  # unreadable: export it again
        if any(p.get("points") and "has_id" not in p for p in paths):
            meta.unlink(missing_ok=True)


def drop_ray_of_doom_beam(c):
    """Once, on installs from before extended_towers 14: export the Ray of Doom's beam again, with
    its material props and translated shader (export_projectiles.py skips a finished folder)."""
    (c.out / "models/projectiles/RayOfDoomBeam/.export_complete").unlink(missing_ok=True)


# The maps with a rotated level over their track nodes or areas (export_map.qrot_f32, P-QUATMULVEC).
QUATMULVEC_MAPS = ("ascent", "darkpath", "mushroomgrotto", "scrapyardderby", "spapits", "spillway", "trickytracks")


def drop_rotated_maps(c):
    """Once, on installs from before rounds_maps 8: remove the map.json of the maps with a rotated
    level (which the step checks) so they are exported again with the native rotation's f32 rounding
    (Spillway's track points, area corners on Ascent / Dark Path / Mushroom Grotto; map_mechanics 19
    then adds their logic again)."""
    for k in QUATMULVEC_MAPS:
        (c.out / f"maps/{k}/map.json").unlink(missing_ok=True)


def drop_sold_anim_maps(c):
    """Once, on installs from before rounds_maps 9: remove the models (their meta.json, which the
    step checks) of the maps with a PlayAnimationOnRemoveableSold, so they are exported again with
    its inactive animationPrefab ("inactive" parts: Cracked's pickaxe worker)."""
    for mech in (c.out / "maps").glob("*/mechanics.json") if (c.out / "maps").is_dir() else []:
        if "PlayAnimationOnRemoveableSold" in mech.read_text(encoding="utf-8"):
            (c.out / f"models/map_{mech.parent.name}/meta.json").unlink(missing_ok=True)


def drop_event_object_maps(c):
    """Once, on installs from before rounds_maps 11: remove the models (their meta.json, which the
    step checks) of the maps with HolidaySkin scripts, so they are exported again with their event
    objects ("events" parts, Settings > Map Decorations)."""
    for mech in (c.out / "maps").glob("*/mechanics.json") if (c.out / "maps").is_dir() else []:
        if "EventObjects" in mech.read_text(encoding="utf-8"):
            (c.out / f"models/map_{mech.parent.name}/meta.json").unlink(missing_ok=True)


def drop_builtin_mesh_maps(c):
    """Once, on installs from before rounds_maps 14: remove the models (their meta.json, which the step checks) of the maps with
    meshes of Unity's own (planes, spheres), so they are exported again with them."""
    for k in ("adorastemple", "castlerevenge", "erosion", "lostcrevasse", "shipcapture", "skulltweak"):
        (c.out / f"models/map_{k}/meta.json").unlink(missing_ok=True)


def drop_scaled_root_sprites(c):
    """Once, on installs from before extended_towers 11: export again the sprite projectiles whose
    prefab root is scaled (their size now ignores it, as the game does)."""
    for name in ("GreenGlueSplatter", "BOMBParagonClusterBomb2", "BOMBParagonClusterBomb3", "DarkDungeonsProjectileLvl1"):
        (c.out / "models/projectiles" / name / ".export_complete").unlink(missing_ok=True)


def drop_camera_offsets(c):
    """Once, on installs from before extended_towers 18: export again the shots whose mesh was saved away from its place under an
    OffsetTowardsCamera (export_model.camera_offsets)."""
    for name in ("BomberAce", "FireworkMissile", "FireworkMissileCannon", "FireworkMissileHeavyBomb", "FireworkMissileHeavyBombCannon"):
        (c.out / "models/projectiles" / name / ".export_complete").unlink(missing_ok=True)


def drop_skinned_projectiles(c):
    """Once, on installs from before extended_towers 5: forget the projectile meshes with skinned
    parts (their .export_complete, which export_projectiles.py checks) so they are exported again:
    one-bone skinned meshes posed by their bones, and what an Animator drives posed as its clips
    leave it (Blade Trap, Coffin Drop, the Sniper Paragon crates, the Beast Handler's beasts,
    Mermonkey's tentacles)."""
    folder = c.out / "models/projectiles"
    dropped = 0
    for meta in folder.glob("*/meta.json") if folder.is_dir() else []:
        try:
            parts = json.loads(meta.read_text(encoding="utf-8")).get("parts", [])
        except (OSError, ValueError, AttributeError):
            continue
        if any(isinstance(p, dict) and p.get("skinned") for p in parts):
            (meta.parent / ".export_complete").unlink(missing_ok=True)
            dropped += 1
    print(f"{dropped} projectile meshes will be exported again", flush=True)


def drop_geraldo_item_models(c):
    """Once, on installs from before extended_towers 10: remove Geraldo's shop-item models
    (models/subtowers/<the base / model of every game.json geraldo item tower>) so
    export_tower_assets.py exports them again. They were made before exports read the animation
    controller's placementConfigs, so their clips carry no roles and the ShootyTurret didn't
    unfold as it is made (meta.json "role": "place")."""
    try:
        game = json.loads((c.out / "game/game.json").read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return
    names = set()

    def visit(v):
        if isinstance(v, dict):
            names.update(v[k] for k in ("base", "model") if isinstance(v.get(k), str) and v[k])
            for x in v.values():
                visit(x)
        elif isinstance(v, list):
            for x in v:
                visit(x)

    visit(game.get("geraldo") or [])
    dropped = 0
    for n in sorted(names):
        folder = c.out / "models/subtowers" / n
        if folder.is_dir() and not folder.is_symlink():
            shutil.rmtree(folder, ignore_errors=True)
            dropped += 1
    print(f"{dropped} Geraldo shop item models will be exported again", flush=True)


# Models exported with their prefab root's own place or turn in them (export_animated.py, before tower_models 2 / bloon_models 16):
# the Heli's pad 1.5 too high, Lych's later levels and the Magpie DDT skins up to 400 beside their track, the True Sun God's base,
# the Ancient ZOMG skins, 36 Desperado crosspaths and Silas from level 3 turned round.
ROOTED_MODELS = {
    "tower": ("*-Desperado_Variant", "022-IceMonkey", "042-IceMonkey", "202-IceMonkey", "BloonscrapperBasexx3", "HeliPad", "HeliPad004", "Mermonkey025",
              "Quincy", "RosaliaWorkshopBaseLvl1", "SilasLvl3", "SilasLvl7", "SilasLvl10", "SilasLvl20", "SunTempleBase", "TrueSunGodBase"),
    "bloon": ("DdtMagpie*DS?", "LychEliteLvl[2-5]", "LychStandardLvl[23]", "ZomgAncientDS?", "ZomgAncientFortified*", "ZomgSepiaFortified"),
    "extra": ("UnpoppedArmyBasic*", "Dynamite", "SheriffBasePistol"),
}


# And those with meshes of Unity's own (Desperado's phantom fire, a Plane): made again until their meta.json says at_origin 2.
BUILTIN_MESH_MODELS = {"tower": ("??5-Desperado", "?5?-Desperado")}


def drop_rooted_models(c, kind):
    """Once: remove ROOTED_MODELS made without export_animated's "at_origin", so their step exports them again."""
    places = {"tower": ("*/tiers",), "bloon": ("bloons", "bosses"), "extra": ("extra",)}[kind]
    dropped = 0
    for place in places:
        for name in ROOTED_MODELS[kind] + BUILTIN_MESH_MODELS.get(kind, ()):
            for meta in (c.out / "models").glob(f"{place}/{name}/meta.json"):
                try:
                    done = (json.loads(meta.read_text(encoding="utf-8")).get("at_origin") or 0) >= (2 if name in BUILTIN_MESH_MODELS.get(kind, ()) else 1)
                except (OSError, ValueError, AttributeError):
                    done = False
                if not done and not meta.parent.is_symlink():
                    shutil.rmtree(meta.parent, ignore_errors=True)
                    dropped += 1
    print(f"{dropped} models will be exported again at their prefab's origin", flush=True)


def drop_coloured_old_blimps(c):
    """Once: remove the Old Timey blimps exported in the ordinary blimps' colours, so export_trophy_changes.py makes them again."""
    for meta in (c.out / "models/bloons").glob("*Sepia*/meta.json"):
        if not meta.parent.is_symlink() and '"desaturated"' not in meta.read_text(encoding="utf-8"):
            shutil.rmtree(meta.parent, ignore_errors=True)


def drop_black_sunbeams(c):
    """Once: remove Adora's Sunbeam effects exported without their beam's own shader (a black square), so export_trophy_changes.py makes
    them again. The new ones bring its two-coordinate variant to shaders/."""
    if (c.out / "shaders" / "Shader_Graphs_BeamLight_uvzw.json").is_file():
        return
    for name in ("AdoraSunBeamPlacement", "AdoraSunBeamUpgrade", "AdoraSunBeamUpgradeLvl20"):
        folder = c.out / "effects" / name
        if not folder.is_symlink():
            shutil.rmtree(folder, ignore_errors=True)


def drop_textureless_effects(c):
    """Once, on installs from before particles 5: remove the effects with a drawn particle
    material but no texture, so every step that exports effects makes them again. On 58.0 a
    material in asset_references takes its texture from asset_library, which loads from its cached
    CAB files: export_particles.py looked only inside bundles, and wrote no texture."""
    folder = c.out / "effects"
    dropped = 0
    for meta in folder.glob("*/effect.json") if folder.is_dir() else []:
        try:
            nodes = json.loads(meta.read_text(encoding="utf-8")).get("nodes", [])
        except (OSError, ValueError, AttributeError):
            continue
        if any(isinstance(n, dict) and isinstance(n.get("renderer"), dict) and n["renderer"].get("material")
               and n["renderer"].get("enabled", True) and "texture" not in n["renderer"] for n in nodes):
            shutil.rmtree(meta.parent, ignore_errors=True)
            dropped += 1
    print(f"{dropped} effects will be exported again with their textures", flush=True)


def drop_vertex_frame_models(c):
    """Once, on installs from before skin.bin: remove animated models stored as vertex frames so
    the exporters write them again as skinning data (a much smaller form). Maps are static."""
    models = c.out / "models"
    if not models.is_dir():
        return
    names = ("anim.bin", "anim.bin.z", "anim.bin.dz", "anim_q.bin", "anim_q.bin.z", "anim_q.bin.dz", "anim_q.bin.wz")
    dropped = 0
    for directory, folders, files in os.walk(models):
        if "meta.json" in files and any(n in files for n in names) and "skin.bin" not in files:
            # Only the marker the exporters check: a re-export replaces the rest of the folder.
            for name in names + ("meta.json",):
                (Path(directory) / name).unlink(missing_ok=True)
            dropped += 1
    print(f"{dropped} animated models will be stored in the smaller form", flush=True)


def drop_outline_models(c):
    """Once, on installs from before the outline pass's rule (export_animated.py "vertex_outline"):
    remove the animated models' meta.json, the marker the exporters check, so the model steps
    export them again with the game's outlines (none on LitMonkey / 3DMoab / Shader Graph parts,
    _OutlineColor.a wide on SimpleUnlitOutline ones). Maps are static."""
    models = c.out / "models"
    if not models.is_dir():
        return
    dropped = 0
    for directory, folders, files in os.walk(models):
        if "meta.json" in files and "outline.bin" in files:
            meta = Path(directory) / "meta.json"
            try:
                fresh = json.loads(meta.read_text(encoding="utf-8")).get("vertex_outline")
            except (OSError, ValueError, AttributeError):
                fresh = False
            if not fresh:
                clear_model(Path(directory))
                dropped += 1
    print(f"{dropped} animated models will be exported again with the game's outlines", flush=True)


def clear_model(folder):
    """A model to export again: its own files and tex/ (a re-export kept the old textures, which
    the new one names differently), not the models below it (a tower's tiers/); the folder itself
    once empty, so pending_models (which skips a name with a folder) exports its ones again."""
    for entry in list(folder.iterdir()):
        if entry.is_file() or entry.is_symlink():
            entry.unlink(missing_ok=True)
        elif entry.name == "tex":
            shutil.rmtree(entry, ignore_errors=True)
    if not any(folder.iterdir()):
        folder.rmdir()


def repair_dropped_models(c, state):
    """Once, on installs updated by 0.815-0.818: drop_outline_models removed only meta.json, so the
    models no step re-exported (pending_models skips a name with a folder) were left without it.
    Those folders are cleared and the steps that own them run again."""
    models = c.out / "models"
    if state.get("repaired_dropped_models") or not models.is_dir():
        return False
    broken, orphans = [], []
    for d, folders, files in os.walk(models):
        if "outline.bin" in files and "meta.json" not in files:
            broken.append(Path(d))
        # (And the compressed copies of the textures a re-export renamed: a .bct beside no PNG,
        # which a fresh install never has.)
        orphans += [Path(d, f) for f in files if f.endswith(".bct") and f[:-4] + ".png" not in files]
    for folder in broken:
        clear_model(folder)
    # (The textures with no PNG beside them stay: pack_storage leaves the PNG out of an install where its
    # .bct is the one drawn, so a .bct without a PNG is no longer a sign of a stale export.)
    orphans = []
    state["repaired_dropped_models"] = 1
    if broken:
        for step in ("extended_towers", "frontend", "pending_models", "anim_states"):
            state["done"].pop(step, None)
    print(f"{len(broken)} models without their meta.json will be exported again; {len(orphans)} stale textures removed", flush=True)
    return True


def tower_models(c):
    drop_rooted_models(c, "tower")
    # Load shared Unity bundles once per bounded group, rather than once per model. Each prefab's
    # bundle by the container index (58.0 moved DartMonkey.prefab to asset_library).
    paths = c.containers()
    holder = lambda prefab, default: paths[prefab].rsplit("_", 1)[0] if prefab in paths else default
    dart = "Assets/Monkeys/DartMonkey/Graphics/DartMonkey.prefab"
    jobs = [[str(c.out / "models/DartMonkey"), holder(dart, "asset_references_assets_all"), dart]]
    special = {"WizardMonkey": "Wizard", "MonkeyVillage": "MonkeyVillage", "Desperado": "000-Desperado"}
    folder = {"MonkeyVillage": "graphics"}
    for t in ["WizardMonkey", "MonkeyVillage", "Desperado", "TackShooter", "BombShooter", "SniperMonkey", "BoomerangMonkey",
              "IceMonkey", "GlueGunner", "NinjaMonkey", "SuperMonkey", "SpikeFactory", "BananaFarm", "Druid", "Alchemist",
              "MortarMonkey", "DartlingGunner", "EngineerMonkey"]:
        prefab = f"Assets/Generated/Assets/Monkeys/{t}/{folder.get(t, 'Graphics')}/{special.get(t, t)}.prefab"
        jobs.append([str(c.out / f"models/{t}"), holder(prefab, "generated_assets_all"), prefab])
    plan = c.out / ".base_model_jobs.json"
    atomic_write(plan, json.dumps(jobs))
    try:
        c.py("tools/assets/build_display_plan.py", c.game, *TOWERS)
        # The displays game.json names that no tower plan has (the Druid / Geraldo lightning bolts, Spikeageddon's
        # super mine and spike balls, Silas's shots...), planned from the game's catalog: display_plans/_catalog.json.
        c.py("tools/assets/plan_catalog_displays.py")
        # The projectile displays need only the display plans: beside the tiers (as
        # export_tower_assets.py does). The base models go on the tiers' workers.
        projectiles = c.beside("tools/assets/export_projectiles.py", c.game)
        c.py("tools/assets/export_tower_tiers.py", c.game, "--extra-jobs", plan, *TOWERS, progress=(0., .98))
        projectiles()
    finally:
        plan.unlink(missing_ok=True)


def misc_art(c):
    c.parallel("Art", [
        ["tools/assets/export_textures.py", c.game, c.out / "ui", "Assets/Monkeys/Materials/Range.png",
         "Assets/Icons/PlayerIcon/HandCursorDefault.png", "Assets/Icons/PlayerIcon/HandCursorDownDefaultSprite.png"],
        ["tools/assets/export_cursor.py", c.game],
        ["tools/assets/export_bloon_displays.py", c.game, c.out / "bloon_displays"],
        ["tools/assets/export_effect_sprites.py", c.game, "Assets/Bloons/Graphics/Effects/Pop.prefab", c.out / "effects/pop"]], UI_WORKER)


def upgrade_art(c):
    paths = c.containers()
    jobs = []
    portraits_all = [p for p in paths if p.startswith("Assets/ResizedImages/MonkeyPortraits/")]
    # Keep the original tower order for names shared by multiple towers.
    for t in TOWERS + ["MonkeySub", "MonkeyBuccaneer", "BeastHandler", "Skywarden", "Mermonkey", "Bloonscrapper"]:
        icon_dir = {"Druid": "DruidMonkey", "DartlingGunner": "DartlingMonkey"}.get(t, t)
        icons = [p for p in paths if p.startswith(f"Assets/ResizedImages/UI/UpgradeIcons/{icon_dir}/")]
        if icons:
            jobs.append({"out": str(c.out / "ui/upgrades"), "paths": icons, "prefix_numeric": t})
        dirs = {os.path.dirname(p) for p in portraits_all if p.lower().endswith(f"-{t}.png".lower())}
        portraits = [p for p in portraits_all if os.path.dirname(p) in dirs]
        if portraits:
            jobs.append({"out": str(c.out / f"ui/portraits/{t}"), "paths": portraits})
    # The Insta Monkeys' icons (TowerModel.instaIcon; the Powers page's Insta collection).
    insta = [p for p in paths if p.startswith("Assets/ResizedImages/InstaMonkeyIcons/")]
    if insta:
        jobs.append({"out": str(c.out / "sprites/InstaMonkeyIcons"), "paths": insta})
    plan = c.out / ".upgrade_art_jobs.json"
    atomic_write(plan, json.dumps(jobs))
    try:
        c.py("tools/assets/export_textures.py", c.game, "--jobs", plan)
    finally:
        plan.unlink(missing_ok=True)


def ingame_ui(c):
    p = "Assets/UI - New/InGameUi/Prefabs"
    themes = [x for x in c.containers() if "/TowerSelectionMenuPrefabs/TSMTheme" in x and x.endswith(".prefab")]
    b = "Assets/ResizedImages/UI/BigPanels"
    dump, prefabs = "tools/assets/dump_ui_prefab.py", c.out / "ui/prefabs"
    c.parallel("In-game UI", [
        [dump, c.game, prefabs,
         f"{p}/BlackBars.prefab", f"{p}/BossUI-RushUi.prefab", f"{p}/BossUi.prefab", f"{p}/PowersMenu.prefab", f"{p}/GameMessageManager.prefab", f"{p}/MainHudLeftAlign.prefab", f"{p}/MainHudRightAlign.prefab", f"{p}/LeastCashUsed.prefab", f"{p}/RightPanel.prefab", f"{p}/TowerSelectionMenu.prefab", f"{p}/RemovablePanel.prefab",
         f"{p}/TowerSelectionMenuPrefabs/TSMThemeDefault.prefab", "pid:6659321379417877030=TowerPurchaseButton",
         # BossUI.skullPrefab (AbilityMarker): ShowSkulls puts one on the health bar per skull.
         "field:BossUi/BossUI.skullPrefab=BossAbilityMarker",
         f"{p}/TowerSelectionMenuPrefabs/TSMThemeMortarMonkey.prefab", f"{p}/TowerSelectionMenuPrefabs/TSMThemeSelectPointInput.prefab"],
        [dump, c.game, prefabs, *themes],
        # The AbilityMenu along the bottom left and its buttonPrefab (StackedAbilityButton).
        [dump, c.game, prefabs, f"{p}/AbilitiesPanel.prefab",
         "field:Abilities16:9/AbilityMenu.buttonPrefab=StackedAbilityButton"],
        [dump, c.game, prefabs,
         "scene:PauseMenuPanel=PauseScreen", "scene:UpgradeScreen=UpgradeScreen",
         "scene:ForegroundScreen=CommonForeground", "scene:CommonBackground=CommonBackground",
         "field:UpgradeScreen/UpgradeScreen.upgradePrefab=UpgradeDetails",
         "field:UpgradeScreen/UpgradeScreen.upgradePopupPrefab=UpgradePopup",
         "field:UpgradeScreen/UpgradeScreen.upgradePopupLeftPrefab=UpgradePopupLeft"],
        # The pause screen's Animators (the jukebox EQ, the Drag & Drop radio); the upgrade
        # screen's (its Open clip's path lines, the selected upgrade's pulse).
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", "PauseScreenUI", "TowerUpgradesUI"],
        # RightPanel's CancelPurchase animators (placement cancel / Lock & Drop confirm buttons).
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", f"prefab:{p}/RightPanel.prefab",
         {"RRBTD6_UI_BUNDLES": "*_monoscripts_*.bundle;@assets"}],
        # GameMessageManager's Animators (the HelperMessage slide, HintMessage controller).
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", f"prefab:{p}/GameMessageManager.prefab",
         {"RRBTD6_UI_BUNDLES": "*_monoscripts_*.bundle;@assets"}],
        # The ability bar's Animators (its drop-in, the arrow's hide and flip).
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", f"prefab:{p}/AbilitiesPanel.prefab",
         {"RRBTD6_UI_BUNDLES": "*_monoscripts_*.bundle;@assets"}],
        # The boss bar's Animators (heat, armour edges, heals) and its skull marker's.
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", f"prefab:{p}/BossUi.prefab",
         "root:AbilityMarker=BossAbilityMarker", {"RRBTD6_UI_BUNDLES": "*_monoscripts_*.bundle;@assets"}],
        # The in-game Powers menu's Animators (its open / close slide).
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", f"prefab:{p}/PowersMenu.prefab",
         {"RRBTD6_UI_BUNDLES": "*_monoscripts_*.bundle;@assets"}],
        # The map obstacle popup's Animators (RemovableAnim Open / Close, its buttons' GlobalButtonAnimation).
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", f"prefab:{p}/RemovablePanel.prefab",
         {"RRBTD6_UI_BUNDLES": "*_monoscripts_*.bundle;@assets"}],
        # Geraldo's shop Animators (its open / close, the item cards' states).
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", f"prefab:{p}/GeraldoShop.prefab",
         {"RRBTD6_UI_BUNDLES": "*_monoscripts_*.bundle;@assets"}],
        # Corvus's spellbook (CorvusSpellbookUi): a root of a large asset file with no container
        # path, its Animators (open / close, the spell cards' ButtonState) and its own art.
        [dump, c.game, prefabs, "root:CorvusSpellbook"],
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", "root:CorvusSpellbook",
         {"RRBTD6_UI_BUNDLES": "*_monoscripts_*.bundle;@assets"}],
        # (One after the other: side by side the later one wrote _borders.json without the spellbook's lines.)
        Chain([["tools/assets/export_bundle_sprites.py", c.game, c.out / "sprites/_loose", "@assets",
         "CorvusSpellbookCover", "SpellbookPageEnd", "SpellbookPage", "CorvusSpellbookBg", "SpellbookPageNotch",
         "SpellBookFiligree", "SpellbookFrame", "SpellbookFrameSelected", "SpellbookCornerFiligree",
         "SpellbookFiligree2", "CastBtnSquareOff", "CastBtnSquare", "ManaBarFill",
         # The boss bar's immunity badges (BossUI.primaryImmunity .. supportImmunity).
         "ImmunityPrimary", "ImmunityMilitary", "ImmunityMagic", "ImmunitySupport"],
        ["tools/assets/export_bundle_sprites.py", c.game, c.out / "sprites/_loose", "ui_*.bundle",
         "CircleUi", "ControlBtn", "GlowUi", "GlowyStar", "GodRay", "GodRaySmallUi", "LightGradientWhite", "PerksBtn",
         "ResetIcon", "SmallPanelWhite", "SpeechBubblePoint", "SpeechBubbleSquare", "TowerContainerT5Bottom",
         "TowerContainerT5Top", "YellowRibbonShop", "GiftboxIconSmall", "TowerContainerMilitaryLarge",
         "TowerContainerHeroLarge", "TowerContainerParagonLarge"]]),
        ["tools/assets/export_textures.py", c.game, c.out / "ui/panels",
         *[f"{b}/{n}.png" for n in ["TowerContainerPrimary", "TowerContainerPrimaryLarge", "TowerContainerMilitary",
                                     "TowerContainerMagic", "TowerContainerMAgicLarge", "TowerContainerSupport",
                                     "TowerContainerSupportLarge", "TowerContainerHero"]]]], UI_WORKER)


def game_data(c):
    root_index = struct.unpack("<i", (c.out / "game_model/sim_model.bytes").read_bytes()[-4:])[0]
    c.py("tools/assets/export_dark_temple.py", c.game, c.out / "data")
    c.py("tools/assets/build_game_data.py", c.out, "tutorial", root_index)
    # The bloon overlay table (game.json "overlays": each overlay type's prefab per bloon class), which
    # build_game_data.py keeps from the previous game.json: without it a fresh install planned 122
    # of the 279 overlay prefabs (plan_overlays.py's "<class><type>" guess).
    c.py("tools/assets/export_overlays.py", c.game)
    # The arrows run along the track between rounds (game/track_arrows.json and its sprite).
    c.py("tools/assets/export_track_arrows.py", c.game, c.out)
    # The client's Monkey Knowledge models (game_mk.json) were built from the old game.json: drop
    # their key so the client rebuilds them from the new one.
    (c.out / "game/game_mk.key").unlink(missing_ok=True)
    c.py("tools/assets/export_missing_upgrade_icons.py", c.game)


def drop_empty_lights(c):
    """Etienne's drone lights exported before 17 of extended_towers hold nothing: their prefabs are saved with the root switched off."""
    for meta in (c.out / "models" / "air").glob("*Light*/meta.json"):
        try:
            if not json.loads(meta.read_text(encoding="utf-8")).get("parts"):
                clear_model(meta.parent)
        except (OSError, ValueError, AttributeError):
            pass


def extended_towers(c):
    drop_empty_lights(c)
    # Include every current tower/hero and all paragon, air-unit and pet displays.
    # A short hand-maintained list omitted most paragons and all hero models.
    game = json.loads((c.out / "game/game.json").read_text(encoding="utf-8"))
    towers = game["tower_tiers"]
    # Installs from before the Genie's shots were planned; tower_models doesn't run again for them.
    # (export_tower_assets rebuilds every listed tower's plan first, so only when Geraldo isn't listed.)
    if "Geraldo" not in towers:
        c.py("tools/assets/build_display_plan.py", c.game, "Geraldo")
    # (With the heroes' portraits, beside its models: export_hero_portraits.py.)
    c.py("tools/assets/export_tower_assets.py", c.game, *towers, "--with-hero-portraits")


def core_menus(c):
    prefabs = c.out / "ui/prefabs"
    c.parallel("Menus", [
        ["tools/assets/dump_ui_prefab.py", c.game, prefabs,
         *[f"scenefile:{path}={name}" for name, path in CORE_SCENES.items()],
         "Assets/UI - New/Popups/Prefabs/CommonPopup.prefab",
         "Assets/UI - New/Popups/Prefabs/ParagonConfirmationPopup.prefab",
         "Assets/UI - New/Popups/Prefabs/SunTempleConfirmationPopup.prefab",
         # PopupScreen.setValuePopup: sandbox Set Cash / Set Health (InGame.CheatSetCash).
         "Assets/UI - New/Popups/Prefabs/SetValuePopup.prefab",
         # PopupScreen.setNamePopup: a Named Monkey's name (InGame.SetNamedMonkeyName).
         "Assets/UI - New/Popups/Prefabs/SetNamePopup.prefab",
         # PopupScreen.coopDisconnectedPopup: a co-op match's connection gone (coop_lost.rs).
         "Assets/UI - New/Popups/Prefabs/CoopDisconnectedPopup.prefab",
         "Assets/UI - New/Popups/Prefabs/CoopReconnectingPopup.prefab",
         # PopupScreen.eventPopupPR / apopalypseWarningPopup: the modes' start popups
         # (InGame.CheckGameType: CHIMPS, Half Cash, Impoppable, Deflation; Apopalypse).
         "Assets/UI - New/Popups/Prefabs/FirstTimePanel.prefab",
         "Assets/UI - New/Popups/Prefabs/ApopalypsePanel.prefab",
         "Assets/UI - New/InGameUi/Prefabs/SandboxBloonsMenu.prefab",
         "Assets/UI - New/InGameUi/Prefabs/BuffManager.prefab",
         "Assets/UI - New/InGameUi/Prefabs/GeraldoShop.prefab",
         "field:SandboxBloonsMenu/BloonMenu.spawnBloonButtonPrefab=SpawnBloonButton",
         # LanguageSelectScreen.buttonPrefab: one Language screen entry (languages.md).
         "field:LanguageSelectScreen/LanguageSelectScreen.buttonPrefab=LanguageSelectButton",
         # DefeatScreen.bloonCauseDeathDisplayPrefab: a Bloons Leaked entry.
         "field:DefeatPanel/DefeatScreen.bloonCauseDeathDisplayPrefab=BloonCauseDeathDisplay"],
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime",
         "MainMenuUi", *[name for name in CORE_SCENES if name != "MainMenuUI"]],
        # The sandbox bloon menu's slide in / out (SandBoxSlideOut).
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime",
         "prefab:Assets/UI - New/InGameUi/Prefabs/SandboxBloonsMenu.prefab=SandboxBloonsMenu"],
        # CommonForegroundUI's ForegroundAnimations (the Heading's HeadingActive pose).
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", "CommonForegroundUI",
         {"RRBTD6_UI_BUNDLES": "*_monoscripts_*.bundle;ui_scenes_all_*.bundle"}],
        # The mode start popups' scale in / out (FirstTimePopUpAnim, ApopalypsePopUpAnim).
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime",
         "prefab:Assets/UI - New/Popups/Prefabs/FirstTimePanel.prefab=FirstTimePanel",
         "prefab:Assets/UI - New/Popups/Prefabs/ApopalypsePanel.prefab=ApopalypsePanel",
         {"RRBTD6_UI_BUNDLES": "*_monoscripts_*.bundle;@assets"}]], UI_WORKER)
    # The title font materials' face / outline textures (FancyYellow's letters; ui.rs SDF_TEX_FS).
    c.py("tools/assets/export_font_faces.py", c.game, c.out / "fonts/faces")
    # ApopalypsePanel's sprites outside the atlases (its chain fence, sign panel and pole).
    c.py("tools/assets/export_bundle_sprites.py", c.game, c.out / "sprites/_loose", "@assets",
         "ChainLinkTile", "WarningPanel", "WarningSignPole")
    c.py("tools/assets/export_bundle_sprites.py", c.game, c.out / "sprites/_loose", "ui_scenes_all_*.bundle", "SignScrew")
    c.py("tools/assets/resolve_ui_sprites.py", c.game, c.out, "@assets",
         *CORE_SCENES, "CommonPopup", "ParagonConfirmationPopup", "SunTempleConfirmationPopup", "SetValuePopup", "SetNamePopup", "CoopDisconnectedPopup", "CoopReconnectingPopup", "SandboxBloonsMenu", "SpawnBloonButton", "BuffManager", "GeraldoShop",
         "BloonCauseDeathDisplay")


def tower_indices(c):
    """Repair indices on existing installs, reusing all completed animation bakes."""
    data = json.loads((c.out / "game/game.json").read_text(encoding="utf-8"))
    c.py("tools/assets/export_tower_tiers.py", c.game, *data["tower_tiers"])


def split_args(args, most=24000, items=40):
    """The arguments in groups short enough for one command each: Windows takes 32,767 characters
    in all (WinError 206), and the extra models' effects alone passed that. At most `items` in a
    group: a process keeps what it loaded, and about 260 sub-tower models in one ran past 11 GB."""
    from assets.model_batch import few
    groups, size = [], 0
    for arg in few(args):
        n = len(str(arg)) + 3
        if not groups or size + n > most or len(groups[-1]) >= items:
            groups.append([])
            size = 0
        groups[-1].append(arg)
        size += n
    return groups


def particles(c):
    # (After bloon_models: the bosses' effects come from its game/bosses.json and models/bosses.)
    game = json.loads((c.out / "game/game.json").read_text(encoding="utf-8"))
    names = {"UpgradeEffect", "UpgradeEffectTier5", "HeroUpgradeEffect", "HeroUpgradeEffectLv20", "SellEffect",
             # (The Alchemist brews' glow and bubbles on the brewed tower, spawned by name in main.rs.)
             "BeserkerBrewBuff", "AcidicMixtureBubbleBuff",
             # (Monkey Knowledge: BankDepositsModModel.displayPath, EmergencyUnlockModel.buffDisplayPath.)
             "CashDeposit", "EmergencyUnlockBuff"}

    def visit(value):
        if isinstance(value, dict):
            for key, item in value.items():
                # (degree_text: ParagonTowerModel.degreeTextEffectId, the degree pop-up over a new Paragon.)
                # (ParagonAssetSwapPerDegreeModel's per-degree displays; SpiritOfTheForest's objects, the
                # Spike Factory Paragon's carpet of spikes: effects the clone spawns by name.)
                if key == "per_degree" or (key == "spirit" and isinstance(item, dict) and key != "x"):
                    lists = item if key == "per_degree" else item.get("objects") or []
                    for lst in lists if isinstance(lists, list) else []:
                        names.update(n for n in (lst if isinstance(lst, list) else []) if isinstance(n, str) and n)
                # (Jungle's Bounty's vine displays: JungleVineEffect's front / back sprite-animation prefabs.)
                if key == "vine_display" and isinstance(item, list):
                    names.update(n for n in item if isinstance(n, str) and n)
                if key == "fx" or key.endswith("_fx") or key == "degree_text":
                    effect = item[0] if isinstance(item, list) and item else item
                    if isinstance(effect, str) and effect:
                        names.add(effect)
                    # [[effect, scale], ...] (contact_fx, expire_fx, eject_fx ...): every entry's effect.
                    if isinstance(item, list):
                        for entry in item:
                            first = entry[0] if isinstance(entry, list) and entry else entry
                            if isinstance(first, str) and first:
                                names.add(first)
                visit(item)
        elif isinstance(value, list):
            for item in value:
                visit(item)

    visit(game)
    # The boss behaviours' effects (stun on towers, fireball / magma pool, portals, full-screen overheat...).
    boss_keys = {"stunEffect", "towerStunEffect", "towerFreezeDisplayAsset", "effect", "destroyedItemEffect",
                 "fireballDisplay", "magmaPoolDisplay", "expireEffect", "fullscreenEffect", "projectileExplosionEffect",
                 "portalAsset", "camoRemovalTowerDisplay", "repairTraverseEffect"}

    def boss_visit(value):
        if isinstance(value, dict):
            for key, item in value.items():
                if key in boss_keys and isinstance(item, str) and item:
                    names.add(item)
                boss_visit(item)
        elif isinstance(value, list):
            for item in value:
                boss_visit(item)

    bosses_json = c.out / "game/bosses.json"
    if bosses_json.exists():
        boss_visit(json.loads(bosses_json.read_text(encoding="utf-8")))
    # What Geraldo's items show on the towers they buff (buffDisplayPath, a display GUID).
    buffs = [g for item in game.get("geraldo") or [] if (g := (item.get("params") or {}).get("buffDisplayPath"))]
    if buffs:
        catalog = json.loads((c.out / "catalog_prefabs.json").read_text(encoding="utf-8"))
        names.update(catalog[g].removesuffix(".prefab") for g in buffs)
    index = c.containers()
    paths = []
    # (The game data's names are the disk's: two effects whose names differ only in capitals have one each, case_names.py.)
    sys.path.insert(0, str(Path(__file__).resolve().parent / "assets"))
    import case_names
    disk = case_names.twins(index)
    own = {v: k for k, v in disk.items()}
    for name in sorted(names):
        name = own.get(name, name)
        matches = sorted(path for path in index if path.endswith(f"/{name}.prefab"))
        # (A BTD6 update can rename or duplicate a prefab: setup carries on without that effect, or
        # with the first match, rather than stopping; the log names it for fixing.)
        if not matches:
            print(f"WARNING effect {name}: no prefab of that name; not exported", flush=True)
            continue
        if len(matches) > 1:
            # (Several variants of one name: the model's own prefab, the baked Assets/Generated copy and
            # the one in an Effects folder, which is what the effect plays: GlueSplatter, IceShards...)
            fx_only = [m for m in matches if "/effects/" in m.lower() and not m.startswith("Assets/Generated/")]
            matches = fx_only or matches
            print(f"WARNING effect {name}: {len(matches)} prefabs of that name; using {matches[0]}", flush=True)
        paths.append(matches[0])
    script, effects = "tools/assets/export_particles.py", c.out / "effects"
    # Separate processes bound UnityPy memory across maps. A process keeps its loaded tower
    # bundle for every tower it is given, so towers go in a few groups (one load each)
    # instead of one process per tower. Every job writes its own effect folders.
    towers = list(game["tower_tiers"])
    # 12 groups: with big bundles read from the disk cache (unitypy_lowmem) a load is cheap, while
    # 4 groups left one slow group running long after the others (Sniper + Ninja: 79 s on a Mac).
    groups = max(1, min(12, len(towers)))
    # What a boss match puts on the map (InGame.CheckGameType): BossData's ambientMapFXPrefab and trackFXPrefab.
    paths += sorted(p for p in index if "/BossBloons/" in p and p.endswith(("AmbientMapFx.prefab", "TrackFx.prefab")) and p not in paths)
    # GameData.towerEffectText: "Immune" and "Resist" over a tower (Tower.ShowTowerEffect); a mined ore vein's "$n".
    paths += [p for p in index if p.endswith(("/TextFloatGeneric.prefab", "/CashUpThreeMines.prefab")) and p not in paths]
    jobs = [[script, c.game, effects, *part] for part in split_args(paths)] + [[script, c.game, effects, "projectiles"]]
    # Air units' displays (Heli, Ace, the Bloonscrapper x-x-3+ Hoverscrapper's wind circle and jet
    # flames): their particle systems as air_<display>, played on the model's joints (main.rs).
    air = set()

    def visit_air(value):
        if isinstance(value, dict):
            for key in ("air", "hover"):
                if isinstance(value.get(key), dict) and isinstance(value[key].get("display"), str):
                    air.add(value[key]["display"])
                if isinstance(value.get(key), dict):
                    air.update(v for k in ("boost_display", "display_b", "boost_display_b") if isinstance(v := value[key].get(k), str))
            for item in value.values():
                visit_air(item)
        elif isinstance(value, list):
            for item in value:
                visit_air(item)

    visit_air(game["tower_tiers"])
    # (And what the Dark Temple shows in their place: GoldenPlane555, whose smoke was missing.)
    swaps = set()

    def visit_swaps(value):
        if isinstance(value, dict):
            if isinstance(value.get("from"), str) and isinstance(value.get("name"), str):
                swaps.add((value["from"], value["name"]))
            for item in value.values():
                visit_swaps(item)
        elif isinstance(value, list):
            for item in value:
                visit_swaps(item)

    visit_swaps(game["tower_tiers"])
    air |= {to for of, to in swaps if of in air}
    air_jobs = []
    for name in sorted(air):
        matches = sorted((p for p in index if p.endswith(f"/{name}.prefab")), key=lambda p: ("/Monkeys/" not in p, p))
        if matches:
            air_jobs.append(f"air:{matches[0]}")
    jobs += [[script, c.game, effects, *part] for part in split_args(air_jobs)]
    # Sub-towers' displays (the Sentry Paragon turret's lightning): their particle systems as sub_<model>.
    sub_jobs = []
    # (The towers' extra mesh displays too: the Mermonkey 5xx base's ink whirlpool.)
    # (Not those whose effect a later step makes, beside the model: here the model may be gone or half made, and
    # Joan of Arc's Ball of Light lost its ball in a repair, 2026-12-31.)
    later = {n.split("/")[1] for n, entry in install_check.load(record_path(c)).items() if n.startswith("effects/sub_") and "/effect.json" in n and entry[0] != "particles"}
    subs = {name for name in sub_models(c) if f"sub_{name}" not in later}
    for name in sorted(subs):
        matches = sorted((p for p in index if p.endswith(f"/{name}.prefab")), key=lambda p: ("/Monkeys/" not in p, p))
        if matches:
            sub_jobs.append(f"sub:{matches[0]}")
    # The rocks round the Blastapopoulos: their model is the map editor's prop.
    sub_jobs += [f"sub:{p}" for p in index if p.endswith("/Props/BlastapopoulosRock.prefab")]
    jobs += [[script, c.game, effects, *part] for part in split_args(sub_jobs)]
    # Boss displays' own particle systems (BodySmokeFX, censer smoke...): boss_<model>, on the model's joints.
    boss_jobs = []
    if (c.out / "models/bosses").is_dir():
        for d in sorted((c.out / "models/bosses").iterdir()):
            matches = sorted(p for p in index if p.endswith(f"/{d.name}.prefab") and "/BossBloons/" in p)
            if matches and d.is_dir():
                boss_jobs.append(f"boss:{matches[0]}")
    for i in range(0, len(boss_jobs), 12):
        jobs.append([script, c.game, effects, *boss_jobs[i:i + 12]])
    jobs += [[script, c.game, effects, *(f"tiers:{t}" for t in towers[i::groups])] for i in range(groups)]
    # The effects other steps made first (pending_models: hero placements, weather, CashUpSniper...; pets): they skip what
    # exists, so an install that updates gets a newer exporter's version of those only here (364 of 2,600 on 58.2).
    stem = lambda p: p.rsplit("/", 1)[-1].removesuffix(".prefab")
    planned = {disk.get(stem(p), stem(p)) for p in paths}
    planned |= {f"{k}_{p.rsplit('/', 1)[-1].removesuffix('.prefab')}" for k, of in (("air", air_jobs), ("sub", sub_jobs), ("boss", boss_jobs)) for p in of}
    others = []
    for d in sorted(effects.iterdir()) if effects.is_dir() else []:
        kind = d.name.split("_", 1)[0]
        if d.name in planned or kind in ("tier", "proj", "map", "home") or not (d / "effect.json").is_file():
            continue
        prefab = json.loads((d / "effect.json").read_text(encoding="utf-8")).get("prefab") or ""
        plain = prefab.rsplit("/", 1)[-1].removesuffix(".prefab")
        if prefab in index and d.name == plain:
            others.append(prefab)
        elif prefab in index and kind in ("air", "sub", "boss", "pet") and d.name == f"{kind}_{plain}":
            others.append(f"{kind}:{prefab}")
    jobs += [[script, c.game, effects, *part] for part in split_args(others)]
    # Maps four to a process: most maps' effects take about a second, about what starting a
    # process (Python, UnityPy) costs; each map's bundles are freed before the next.
    maps = [f"scene:{m.parent.name}" for m in sorted((c.out / "maps").glob("*/map.json"))]
    jobs += [[script, c.game, effects, *maps[i:i + 4]] for i in range(0, len(maps), 4)]
    # Measured 0.94-1.09 GiB peak for tier and projectile processes.
    c.parallel("Effects", jobs, UI_WORKER)


def audio(c):
    c.py("tools/assets/export_audio.py", c.game)
    c.py("tools/assets/export_jukebox.py", c.game)
    # The menus' and HUD's click sounds (needs export_audio.py's audio/clip_index.json).
    c.py("tools/assets/export_ui_sounds.py", c.game)
    c.py("tools/assets/compress_audio.py", c.out / "audio")


def bloon_models(c):
    drop_rooted_models(c, "bloon")
    # Boss tiers' behaviours and models (game/bosses.json, models/bosses): read by nothing below
    # until compact_anims, so they export beside the rest.
    bosses = c.beside("tools/assets/export_bosses.py", c.game)
    # The sim's animation curves (game/anim_curves.json): the boss spawns' flights.
    c.py("tools/assets/export_anim_curves.py", c.game)
    c.py("tools/assets/export_bloon_models.py", c.game)
    c.py("tools/assets/export_powers.py")
    # Bloon overlays (glue, ice, bleed... on each bloon class: WhiteRegrowGlueBasic, MoabIce).
    c.py("tools/assets/plan_overlays.py")
    # The displays both planned (the Power projectiles': Cash Drop's crate, the track items; the
    # overlays), in one run: one load of each bundle.
    names = set()
    for planned in ("Powers", "Overlays"):
        plan = json.loads((c.out / f"display_plans/{planned}.json").read_text(encoding="utf-8"))
        names |= {p["name"] for p in plan["projectiles"].values()}
    c.py("tools/assets/export_projectiles.py", c.game, *sorted(names))
    # The towers Powers place (game.json power_towers): display plans, models and portraits.
    game = json.loads((c.out / "game/game.json").read_text(encoding="utf-8"))
    c.py("tools/assets/export_tower_assets.py", c.game, *sorted({t["name"] for t in game.get("power_towers", {}).values()}))
    # The portraits game.json names that no tower's folder holds (Geraldo's items, the Powers'
    # towers, Ezili's and Obyn's totems, the Sun Avatar's turret...): straight from
    # MonkeyPortraits/<folder>/ into ui/portraits/_named, which the HUD loads with the rest.
    named = set()
    def walk(v):
        if isinstance(v, dict):
            for k, x in v.items():
                if k == "portrait" and isinstance(x, str) and x:
                    named.add(x)
                else:
                    walk(x)
        elif isinstance(v, list):
            for x in v:
                walk(x)
    walk(game)
    have = {f.stem for d in ("ui", "sprites") for f in (c.out / d).rglob("*.png")}
    extra = sorted(p for p in c.containers() if p.startswith("Assets/ResizedImages/MonkeyPortraits/")
                   and p.count("/") == 4 and p.endswith(".png") and Path(p).stem in named - have)
    if extra:
        plan = c.out / ".named_portraits_jobs.json"
        atomic_write(plan, json.dumps([{"out": str(c.out / "ui/portraits/_named"), "paths": extra}]))
        try:
            c.py("tools/assets/export_textures.py", c.game, "--jobs", plan)
        finally:
            plan.unlink(missing_ok=True)
    bosses()
    c.py("tools/assets/compact_anims.py", c.out / "models")


def frontend(c):
    prefabs = c.out / "ui/prefabs"
    # What each Trophy Store item changes in game (game/trophy_changes.json, its models, effects,
    # sprites and emote prefabs): it reads only earlier steps' catalogs and indexes, so it runs
    # beside the rest until the menu chrome, which reads every prefab (the emotes' too).
    drop_coloured_old_blimps(c)
    drop_black_sunbeams(c)
    trophies = c.beside("tools/assets/export_trophy_changes.py", c.game, c.out)
    backgrounds = [k for k in c.containers() if "/Heroes/HeroBackgrounds/" in k and k.endswith(".prefab")]
    c.parallel("Front-end scenes", [
        ["tools/assets/dump_ui_prefab.py", c.game, prefabs,
         *[f"scenefile:Assets/UI - New/Scenes/{s}.unity={s}" for s in FRONTEND_SCENES],
         "scenefile:Assets/Main/Scenes/LoadingUI.unity=LoadingUI", "Assets/UI - New/Popups/Prefabs/BloonsMonkeyTalesPopup.prefab"],
        ["tools/assets/dump_ui_prefab.py", c.game, prefabs, *backgrounds,
         {"RRBTD6_UI_BUNDLES": "*_monoscripts_*.bundle;@assets"}],
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", "MainMenuUi", "LoadingUI", *FRONTEND_SCENES, "DifficultySelectUI", "ModeSelectUI", "SettingsUI", "AccessibilitySettingsUI", "HotkeysUI"],
        # (These read none of the above.) The hero skin images (PNG encoding: most of
        # export_frontend_data) apart from its data, which needs the scenes.
        ["tools/assets/export_frontend_data.py", c.game, c.out, "--images-only"],
        ["tools/assets/export_rank_info.py", c.game, c.out],
        # Where each player's co-op emotes show (the areas' CoopAreaMarks). Not in game/coop_areas.json: a room compares that file.
        ["tools/assets/export_coop_areas.py", c.game, c.out / "ui/runtime/coop_marks.json", "--marks"],
        # The boss events' sprites (BossData portraits, tabs, HUD icons): ui/boss_ui, ui/runtime/boss_ui.json.
        ["tools/assets/export_boss_ui.py", c.game, c.out],
        ["tools/assets/dump_ui_prefab.py", c.game, prefabs,
         "field:StoreScreen/StoreScreen.productButtonSmallPrefab=StoreProductSmall",
         "field:StoreScreen/StoreScreen.productButtonLargePrefab=StoreProductLarge",
         "field:TrophyStoreScreen/TrophyStoreScreen.trophyPrefab=TrophyStoreCard",
         "Assets/UI - New/Prefabs/Store/Loot/SmallBaseLootItem.prefab",
         "Assets/UI - New/Prefabs/Store/Loot/SmallInstaTowerLootItem.prefab"]], UI_WORKER)
    # The menus' data from those scenes, in three independent chains side by side (each step reads
    # what the one before it in its chain wrote; nothing reads another chain's files).
    c.parallel("Front-end data", [
        # Heroes (sort_heroes reads hero_shop.json and rank_info.json), then the Power portraits
        # (powers.json).
        Chain([["tools/assets/export_frontend_data.py", c.game, c.out],
               ["tools/assets/sort_heroes.py", c.out],
               ["tools/assets/export_power_portraits.py", c.game, c.out]]),
        # No Legends menu: the Legends DLC modes aren't supported (DEVIATIONS.md "Removed from BTD6").
        Chain([[f"tools/assets/{s}.py", c.out] for s in ["export_knowledge_menu", "export_upgrade_xp", "export_social_menu"]]),
        # One after the other: both write ui/menu_icons.
        Chain([["tools/assets/export_store_menu.py", c.game, c.out],
               ["tools/assets/export_menu_catalogs.py", c.game, c.out, "--images"]])], UI_WORKER)
    trophies()
    # The pets' Animator controllers (models/pets/<display>/animator.json), beside their models.
    c.py("tools/assets/export_pet_animators.py", c.game, c.out)
    c.py("tools/assets/export_menu_chrome.py", c.game, c.out)


def startup(c):
    """Splash, initial loading and title screens, account management and the version line."""
    ensure_metadata(c)
    prefabs = c.out / "ui/prefabs"
    boot = "*_monoscripts_*.bundle;initial_loading_ui_scenes_all_*.bundle;sprite_atlases_assets_all_*.bundle;localization_assets_all_*.bundle;@assets"
    c.parallel("Startup screens", [
        ["tools/assets/export_startup_plane.py", c.game, c.out],
        ["tools/assets/dump_ui_prefab.py", c.game, prefabs,
         "scenefile:Assets/Main/Scenes/NinjaKiwiSplashUI.unity=NinjaKiwiSplashUI",
         "scenefile:Assets/Main/Scenes/InitialLoadingUI.unity=InitialLoadingUI", {"RRBTD6_UI_BUNDLES": boot}],
        ["tools/assets/dump_ui_prefab.py", c.game, prefabs,
         "scenefile:Assets/Main/Scenes/TitleScreenUI.unity=TitleScreenUI",
         "scenefile:Assets/Main/Scenes/DataConflictUI.unity=DataConflictUI",
         "scenefile:Assets/UI - New/Scenes/AccountManagementUI.unity=AccountManagementUI",
         "scenefile:Assets/UI - New/Scenes/LinkAccountUI.unity=LinkAccountUI",
         "Assets/UI - New/Popups/Prefabs/LogoutPopup.prefab"],
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", "NinjaKiwiSplashUI", "InitialLoadingUI",
         "TitleScreenUI", "DataConflictUI", "AccountManagementUI", "LinkAccountUI",
         {"RRBTD6_UI_BUNDLES": "*_monoscripts_*.bundle;initial_loading_ui_scenes_all_*.bundle;ui_scenes_all_*.bundle;@assets"}]], UI_WORKER)
    # One after another: each updates the folder's shared borders file.
    c.py("tools/assets/export_bundle_sprites.py", c.game, c.out / "sprites/_loose", "ui_scenes_all_*.bundle", "TitleBg", "BTD6Logo")
    # The splash and initial loading screens' sprites live in their own scene bundle.
    c.py("tools/assets/export_bundle_sprites.py", c.game, c.out / "sprites/_loose", "initial_loading_ui_scenes_all_*.bundle",
         "NZoA_RGB_Game Sector Logo_WhiteText", "NkLogoKiwiIcon", "NkLogoKiwiText", "NkLogoMask", "NkLogoNinjaText",
         "NkLogoText0", "NkLogoTextA", "NkLogoTextE", "NkLogoTextM", "NkLogoTextR", "NkLogoTextS", "NkLogoTextW",
         "NkSheenSquare", "DartpointIconInitialAsset", "GreenBtnLongInitialAsset", "LoadPlane01", "LoadPlaneProp01",
         "LoadPlaneScarf01", "LoadingCloud", "LoadingCloudPuff", "LoadingSky", "MainBGPanelBlueInitialAsset",
         "SmallSquareWhiteLoadBar", "TitleBannerCommonInitialAsset", "WhiteSquareGradientLoadBar", "YellowBtnLongInitialAsset")
    c.py("tools/assets/export_game_version.py", c.game, c.root / "research/dumps/methods-all.jsonl", c.out / "game_version.json")


def home(c):
    # The event panels (ui/prefabs, menu chrome) need nothing from the home world: beside it.
    events = c.beside("tools/assets/export_home_events.py", c.game, c.out)
    c.py("tools/assets/export_model.py", c.game, c.out / "models/mainmenu", "scene", "ui_scenes_all_",
         "cab:CAB-613509f63417784aa3960cd4dc66a279")
    # Each reads models/mainmenu and writes its own files under models/mainmenu_anim.
    c.parallel("Home world", [[f"tools/assets/{s}.py", c.game, c.out]
                              for s in ["export_home_animations", "export_home_vegetation", "export_home_interactions",
                                        "export_home_event_fx"]], UI_WORKER)
    events()


def social(c):
    # Both menus' sprite passes read every prefab dump and update sprites/MenuChrome/_borders.json
    # (resolve_ui_sprites, export_menu_chrome): side by side, one's update could be lost or see the
    # other's dumps half done. So only the event menus' dumps run beside the co-op menus, into a
    # folder of their own, moved into ui/prefabs after; their sprite passes follow: what a run one
    # after the other (co-op, then events) writes.
    stage = c.out / ".event_ui_stage"
    shutil.rmtree(stage, ignore_errors=True)
    stage.mkdir(parents=True)
    try:
        c.parallel("Co-op and event menus", [["tools/assets/export_coop_ui.py", c.game, c.out],
                                             ["tools/assets/export_event_ui.py", c.game, c.out, "--stage", stage]], UI_WORKER)
        for dump in sorted(stage.iterdir()):
            os.replace(dump, c.out / "ui/prefabs" / dump.name)
    finally:
        shutil.rmtree(stage, ignore_errors=True)
    c.py("tools/assets/export_event_ui.py", c.game, c.out, "--post")
    # The boss screen's 3D scene per boss: models/boss_worlds, effects/world_<Boss>World_<n>.
    c.py("tools/assets/export_boss_worlds.py", c.game, c.out)
    # (Boss records' CoopBest<n>Player icons; what frontend made before stays.)
    c.py("tools/assets/export_boss_ui.py", c.game, c.out)


MOD_EDITOR_PREFABS = ("ModPackageView", "ModPackageItemDisplay", "GameEditorEntityView", "ComponentGameView",
                      "ComponentTowerView", "ComponentBloonView", "ParameterEditorPanel", "ParameterModListPanel",
                      "ModEditorSidePanel", "ModEditorSectionHeader", "ModEditorParameterSlider",
                      "ModEditorParameterContainer", "ModEditorTag", "ModEditorTagContainer", "ModEditorTab",
                      "ModEditorTabGroup", "ModEditorUpgrade", "ModEditorItemDisplay", "IconStudio/IconStudio",
                      # 58.0's Mod Manager popup, its list row and the Mod List popup (mod_browser.rs).
                      "ModManagerUI", "SubscribedModItem", "ModListPopup",
                      # The round set view, the link type editor and the bloon children / visual states.
                      "ComponentRoundSetView", "LinkEditorPanel", "ModEditorChildrenContainer", "ModEditorChildCard",
                      "ModEditorVisualStatesContainer", "ModEditorVisualStatesCard",
                      # The sub-tower tab's list (ModEditorSecondaryItem is one row).
                      "ModEditorSecondaryItemsScroll", "ModEditorSecondaryItem")


def menu_additions(c):
    """New menu assets without invalidating already completed map/tower bakes."""
    c.parallel("Menu additions", [
        ["tools/assets/dump_ui_prefab.py", c.game, c.out / "ui/prefabs",
         "scenefile:Assets/UI - New/Scenes/DailyRewardUI.unity=DailyRewardUI",
         "scenefile:Assets/UI - New/Scenes/JukeboxUI.unity=JukeboxUI",
         # HeroInGameScreen: a placed hero's levels (hero_in_game.rs).
         "scenefile:Assets/UI - New/Scenes/HeroInGameUI.unity=HeroInGameUI",
         # The rank up screens (level_up.rs).
         "scenefile:Assets/UI - New/Scenes/LevelUpUI.unity=LevelUpUI",
         "scenefile:Assets/UI - New/Scenes/LevelUpMonkeyMoneyUI.unity=LevelUpMonkeyMoneyUI",
         "scenefile:Assets/UI - New/Scenes/LevelUpKnowledgeUnlockUI.unity=LevelUpKnowledgeUnlockUI",
         # The co-op Custom match editor (challenge_editor.rs).
         "scenefile:Assets/UI - New/Scenes/ChallengeEditor.unity=ChallengeEditor",
         # Insta Monkeys' round-100 gift screen (insta.rs; the collection is PowersSelectUI's).
         "scenefile:Assets/UI - New/Scenes/RewardsUI.unity=RewardsUI",
         "field:JukeboxScreen/JukeBoxScreen.trackItemPrefab=JukeboxTrack",
         # 58.0's Content Browser (its Mods tab: mod_browser.rs) and its mod card.
         "scenefile:Assets/UI - New/Scenes/ContentBrowserUI.unity=ContentBrowserUI",
         "field:ContentBrowser/ContentBrowser.modPanelTemplate=ContentBrowserModPanel",
         # Its challenge card (the Challenges tab: community_index.rs).
         "field:ContentBrowser/ContentBrowser.chalPanelTemplate=ContentBrowserChallengePanel",
         # Its map card (the Maps tab: custom_maps.rs).
         "field:ContentBrowser/ContentBrowser.mapPanelTemplate=ContentBrowserMapPanel",
         # 58.0's Creator Hub (the Content Browser's Create on its Mods tab).
         "scenefile:Assets/UI - New/Scenes/CreatorHubUI.unity=CreatorHubUI",
         # 58.0's Mod Editor (mod_editor.rs): the mod's page, the editor's frame, the entity
         # browser, the tower / entity view, the value editor, the side panel and the pieces
         # its views clone; the Icon Studio's for later (docs/dev/MOD_EDITOR.md).
         *(f"Assets/UI - New/Prefabs/GameEditor/{p}.prefab" for p in MOD_EDITOR_PREFABS),
         *(f"Assets/UI - New/InGameUi/Prefabs/GameEditor/{p}.prefab" for p in ("GameEditorGridView", "GridListItemIcon")),
         "Assets/UI - New/Prefabs/Store/Loot/MediumBaseLootItem.prefab",
         "Assets/UI - New/Prefabs/Store/Loot/MediumInstaTowerLootItem.prefab"],
        ["tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", "DailyRewardUI", "HeroInGameUI", "JukeboxUI",
         "LevelUpUI", "LevelUpMonkeyMoneyUI", "LevelUpKnowledgeUnlockUI", "ChallengeEditor",
         "RewardsUI"]], UI_WORKER)
    # The rank up screens' sprites outside the atlases.
    c.py("tools/assets/export_bundle_sprites.py", c.game, c.out / "sprites/_loose", "ui_scenes_all_*.bundle", "TutorialMonkey02")
    c.py("tools/assets/export_bundle_sprites.py", c.game, c.out / "sprites/_loose", "@assets",
         "MonkeyMoneyShop", "KnowledgePointShop")
    c.py("tools/assets/export_menu_chrome.py", c.game, c.out)
    c.py("tools/assets/export_home_buttons.py", c.game, c.out)


def profile_menu(c):
    """The profile page opened from the main menu's avatar."""
    c.py("tools/assets/export_profile_ui.py", c.game, c.out)
    # (The Creator Hub's introduction to the Mod Editor: its pages' clips. Here, not in menu_additions: this step is a short one.)
    c.py("tools/assets/export_ui_runtime.py", c.game, c.out / "ui/runtime", "CreatorHubUI")


def builtin_ui_sprites(c):
    """Sprites UI prefabs reference outside the bundles the dump reads: Unity's built-in UISprite,
    Background, InputFieldBackground and UIMask (scrollbars, input fields, dropdowns) and
    PowerProBundleBanner. After every UI step, so a later dump can't bring the raw ids back."""
    names = sorted(p.stem for p in (c.out / "ui/prefabs").glob("*.json"))
    # (58.0 moved most menu sprites a scene references - the hero button's portrait, panels,
    # icons - out of the atlases into asset_library_assets_all: 2,200 Images had raw ids. "@assets":
    # every bundle holding art, tools/assets/bundle_index.py, wherever an update puts them.)
    for pattern in ("*_unitybuiltinassets_*.bundle", "ui_assets_all_*.bundle", "@assets"):
        c.py("tools/assets/resolve_ui_sprites.py", c.game, c.out, pattern, *names)
    c.py("tools/assets/export_buff_icons.py", c.game, c.out)
    # Sprites named by a prefab dumped after the earlier chrome passes (SquareRadialShadow).
    c.py("tools/assets/export_menu_chrome.py", c.game, c.out)
    # Each prefab Image's sprite atlas ("atlas"), for dumps from before dump_ui_prefab.py wrote it:
    # a sprite name can be in several atlases / loose art (Ui/PowersIcon, the Trophy Store's).
    c.py("tools/assets/dump_ui_prefab.py", c.game, c.out / "ui/prefabs", "--annotate-atlases")
    # The node paths, sprites and fields our UI code uses, against this extraction: after a game
    # update the log lists what moved or went missing. A warning only; it never stops setup.
    try:
        c.py("tools/ui_refs_check.py", "--data", c.out, "--warn")
    except Exception as e:  # noqa: BLE001
        print("  UI reference check skipped:", e, flush=True)


def pending_models(c):
    """Models for mechanics not built yet (Paragon degree add-ons, Magus Perfectus' phoenix...)."""
    drop_rooted_models(c, "extra")
    # Effects whose names differ only in capitals shared a folder on Windows and macOS before case_names.py: each its own, once.
    sys.path.insert(0, str(Path(__file__).resolve().parent / "assets"))
    import case_names
    index = c.containers()
    twins = case_names.twins(index)
    again = [n for n, disk in twins.items() if not list((c.out / "effects" / disk).glob("effect.json*"))]
    if again:
        low = {n.lower() for n in again}
        paths = [p for p in index if p.endswith(".prefab") and case_names.EFFECT.search(p) and case_names.stem(p).lower() in low]
        for n in {case_names.stem(p) for p in paths}:
            shutil.rmtree(c.out / "effects" / n, ignore_errors=True)
        c.py("tools/assets/export_particles.py", c.game, c.out / "effects", *sorted(paths))
    c.py("tools/assets/export_pending_models.py", c.game)
    # The Bloon Traps exported before export_animated.py wrote the states that open and close them: once more.
    again = []
    for name in ("BloonTrapTrap", "XXLBloonTrap", "BloonTrapTrapCoffin", "XXLBloonTrapTrapCoffin"):
        meta = c.out / "models/projectiles" / name / "anim/meta.json"
        try:
            done = json.loads(meta.read_text(encoding="utf-8")).get("timeline", {}).get("states")
        except (OSError, ValueError, AttributeError):
            done = not (c.out / "models/projectiles" / name / "meta.json").is_file()
        if not done:
            shutil.rmtree(meta.parent, ignore_errors=True)
            again.append(name)
    if again:
        c.py("tools/assets/export_projectiles.py", c.game, *again)
    # How every projectile display is sorted and raised (models/projectiles/sorting.json): needs every display plan.
    c.py("tools/assets/export_projectile_sorting.py", c.game)


# Materials of hero skins exported without their shader: Unity's built-in Unlit/Transparent (stage lights and fairy wings), drawn solid, and
# the fires of Circus Gwendolin's gun and Joan of Arc's head, whose scrolling noise was drawn as their picture.
SEE_THROUGH = {"PsiLightingDiffuseLvl1", "PsiLightingDiffuseLvl10", "PsiLightingDiffuseLvl20", "TinkerfairyJetpackMat",
               "CircusFirelv10", "CircusFirelv20", "joanofarcFire"}


def redo_see_through(c):
    """Their models again, once: export_hero_skins.py --missing makes the ones removed here."""
    models = c.out / "models"
    stale = [m for m in [*models.glob("air/*/meta.json"), *models.glob("*/tiers/*/meta.json")]
             if any(p.get("material") in SEE_THROUGH and not p.get("shader_file") for p in json.loads(m.read_bytes()).get("parts", []))]
    for m in stale:
        m.unlink()
    if stale:
        c.py("tools/assets/export_hero_skins.py", c.game, "--missing")


def anim_states(c):
    """Each tower model's animationStates order (states.json): which clip a throw's state plays."""
    # Beside it, the Trophy Store skins' effects whose originals pending_models exported after the
    # frontend step chose them (a skin effect is exported when the effect it replaces is): without
    # this pass a fresh install lacked them and only a later re-run of frontend added them.
    redo_see_through(c)
    skin_effects = c.beside("tools/assets/export_trophy_changes.py", c.game, c.out, "--after-pending")
    c.py("tools/assets/export_anim_states.py", c.game)
    skin_effects()
    # Capes, scarves, hair, coats and flags that play a clip of their own (inner.json beside the model), and the
    # parts a script of the prefab turns (turns.json).
    c.py("tools/assets/export_inner_clips.py", c.game)


# Exported wrong before hero_skins 214: at their prefab root's own scale, which the game replaces (export_model.py PREFAB_ROOT_UNSCALED), a clip
# that keys nothing taken for a still pose, a bending part's axis, Joan of Arc's ball without the script that grows it.
UNSCALED_SHOTS = ("SpikeOPultProjectile", "SpikeOPultSnowball", "GreenGlueSplatter", "BOMBParagonClusterBomb2", "BOMBParagonClusterBomb3", "LifeguardBrickellBuoylvl1")
OLD_SKIN_LOOKS = ("models/Ezili/tiers/SmudgeCatt*", "models/AdmiralBrickell/tiers/LifeguardBrickellLvl*", "models/Corvus/tiers/CorvusDecryptorLvl20",
                  "models/air/BookWyrmU*", "effects/sub_JoanofArcBallofLightLVL*")


def drop_old_skin_looks(c):
    """Once: remove OLD_SKIN_LOOKS, so the step makes them again, and export UNSCALED_SHOTS again (default shots among them)."""
    done = c.out / "models/.skin_looks_214"
    if done.exists():
        return
    for look in OLD_SKIN_LOOKS:
        for folder in c.out.glob(look):
            if folder.is_dir() and not folder.is_symlink():
                shutil.rmtree(folder, ignore_errors=True)
    again = [name for name in UNSCALED_SHOTS if (c.out / "models/projectiles" / name).is_dir()]
    for name in again:
        (c.out / "models/projectiles" / name / ".export_complete").unlink(missing_ok=True)
    if again:
        c.py("tools/assets/export_projectiles.py", c.game, *again)
    done.touch()


# Exported wrong before hero_skins 215: Joan of Arc's balls without their outline, Molten Obyn's fire without its shader (NinjaKiwi/BTD6/Explosion),
# and his wall without the clip it rises by.
OLD_SKIN_EFFECTS = ("sub_JoanofArcBallofLight*", "MountainCloud", "TotemExhaustMountain")


def drop_old_skin_effects(c):
    """Once: remove OLD_SKIN_EFFECTS, so the step makes them again, and export Molten Obyn's wall again."""
    done = c.out / "models/.skin_looks_215"
    if done.exists():
        return
    for look in OLD_SKIN_EFFECTS:
        for folder in c.out.glob("effects/" + look):
            if folder.is_dir() and not folder.is_symlink():
                shutil.rmtree(folder, ignore_errors=True)
    wall = c.out / "models/projectiles/MountainObynWall"
    if wall.is_dir() and not (wall / "anim/meta.json").is_file():
        (wall / "anim/none").unlink(missing_ok=True)
        c.py("tools/assets/export_projectiles.py", c.game, wall.name)
    done.touch()


def hero_skins(c):
    """What each hero skin swaps on its hero in a match, after everything that exports the originals: models, shots, effects, portraits
    and game/hero_skins.json. Models that are there stay (a fixed exporter of theirs needs this without --missing once)."""
    drop_old_skin_looks(c)
    drop_old_skin_effects(c)
    c.py("tools/assets/export_hero_skins.py", c.game, "--missing")
    # What each hero skin's sounds replace (audio/skin_swaps.json).
    c.py("tools/assets/export_skin_audio.py", c.game, c.out)


def drop_unreadable_models(c):
    """The game's converter stops at the first meta.json it can't read, also one of an old version's model that setup only
    removes at its end. Those go; one this install needs is then missing, and made again. Returns how many went."""
    gone = 0
    for folder, _, names in os.walk(c.out / "models"):
        if "meta.json" not in names:
            continue
        path = Path(folder, "meta.json")
        try:
            json.loads(path.read_bytes())
        except ValueError:
            path.unlink()
            gone += 1
            print(f"== removed an unreadable file: {path.relative_to(c.out).as_posix()}", flush=True)
    return gone


def finish(c):
    # (Which parts write no stencil, for the models a step has written again since anim_states.)
    c.py("tools/assets/export_anim_states.py", c.game, "--new")
    # (Left out only by tools/setup_try.py in a checkout without a built game.)
    if not os.environ.get("RRBTD6_SAMPLE") or any((c.root / n).is_file() for n in ("rrbtd6.exe", "BTD6.exe", "rrbtd6")):
        try:
            c.py("tools/assets/canonical_anims.py", c.root, c.out / "models")
        except subprocess.CalledProcessError:
            if not drop_unreadable_models(c):
                raise
            c.py("tools/assets/canonical_anims.py", c.root, c.out / "models")
    # Home/startup models are exported after bloon_models' earlier compaction pass.
    # Keep that earlier pass to bound peak disk usage; finish compresses late models too.
    c.py("tools/assets/compact_anims.py", c.out / "models")
    c.py("tools/assets/pack_anims.py", c.out / "models")
    c.py("tools/assets/delta_anims.py", c.out / "models")
    # Installs packed before exports used zlib level 6: recompress (verified, lossless).
    c.py("tools/assets/repack_anims.py", c.out / "models")
    c.py("tools/assets/word_anims.py", c.out / "models", "--root", c.root)
    c.py("tools/assets/patch_tmp_gradients.py", c.game, c.root)
    c.py("tools/assets/exact_shaders.py", c.game, c.out)
    c.py("tools/assets/rebuild_shader_glsl.py", c.out)
    c.py("tools/assets/share_model_textures.py", c.out / "models")
    c.py("tools/assets/compact_json.py", c.out)


def gpu_assets(c):
    """The game's own DXT data beside model / effect textures (uploaded compressed), with mips; and
    the parts the game spins in code (helicopter rotors, drone fans) and projectiles' tweens."""
    # Spins and tweens (spin.json, tweens.json from meta.json and the prefabs) beside the textures
    # (.bct files only): neither reads what the other writes. One after the other, so the one
    # process beside the texture workers (~0.6 GiB) stays inside the 2 GiB their count leaves free.
    error = []

    def spins_and_tweens():
        try:
            c.py("tools/assets/export_spin.py", "--game", c.game, "air", "subtowers", progress=(0., 0.))
            c.py("tools/assets/export_tweens.py", "--game", c.game, progress=(0., 0.))
            c.py("tools/assets/export_toggle.py", "--game", c.game, "HeliPilot", "MonkeyAce", progress=(0., 0.))
        except BaseException as e:
            error.append(e)
    beside = threading.Thread(target=spins_and_tweens)
    beside.start()
    c.py("tools/assets/export_compressed.py", "--game", c.game, "--dirs", "models", "effects", progress=(0., 0.8))
    c.py("tools/assets/export_compressed.py", "--dirs", "models", "effects", "--mips", progress=(0.8, 0.2))
    beside.join()
    if error:
        raise error[0]


def dedupe(c):
    """Byte-identical runtime assets stored once (hard links; paths and bytes unchanged)."""
    c.py("tools/assets/link_duplicates.py", c.out)


# Models whose prefab keeps a switched-off part with a ground shadow of its own, and how many shadows are really theirs (export_animated.py took
# them all): the Wererabbit's old "X", an Ezili's totem in Silas's ice wall, the egg land prop's beast.
OFF_SHADOWS = {"subtowers/Wererabbit": 1, "projectiles/SilasIceWall/anim": 0, "map_editor/PropEggLand": 0}


def drop_off_shadows(c):
    """Take the shadows of switched-off parts out of models exported before export_animated.py left them out; nothing on a new install."""
    for model, own in OFF_SHADOWS.items():
        path = c.out / "models" / model / "meta.json"
        try:
            meta = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        shadows = meta.get("shadows") or []
        if len(shadows) > own:
            meta["shadows"] = shadows[:own]
            if not own:
                meta["shadow"] = None
            atomic_write(path, json.dumps(meta, separators=(",", ":")))
            print(f"{model}: {len(shadows) - own} shadow of a switched-off part removed", flush=True)


# The effects drawn with Shader Graphs/Dissolve_Particle_Alpha.
DISSOLVE_EFFECTS = (
    *(f"Assets/Monkeys/DanDMonke/Graphics/Effects/{n}.prefab" for n in ("TransformationVFXDuring", "TransformationVFXStart")),
    *(f"Assets/Monkeys/Druid/Graphics/Effects/{n}.prefab" for n in ("RootOfAllNatureCycloneT1T2", "RootOfAllNatureCycloneT3", "RootOfAllNatureCycloneT4", "RootOfAllNatureCycloneT5", "RootOfAllNatureCycloneWrathT1T2", "RootOfAllNatureCycloneWrathT4")),
    *(f"Assets/Monkeys/Druid/Graphics/Paragon-RootOfAllNature/{n}.prefab" for n in ("RootOfAllNatureSwitchFX", "RootOfAllNatureSwitchWrathFX")),
    *(f"Assets/Powers/Graphics/{n}.prefab" for n in ("FullScreenEffectHeMan",)),
)


def sub_models(c):
    """The sub-towers' and extra displays' folders, but for those holding only what the hosted pack brings: a first setup
    hasn't got them yet when it makes the effects, so one that runs again made 34 effects no clean install has."""
    made = {tuple(n.split("/")[1:3]) for n, entry in install_check.load(record_path(c)).items() if entry[0] != "hosted_data" and n.startswith("models/")}
    return {d.name for k in ("subtowers", "extra") if (c.out / "models" / k).is_dir() for d in (c.out / "models" / k).iterdir()
            if d.is_dir() and (not made or (k, d.name) in made)}


def late_effects(c, index):
    """The exporter arguments still wanted once every model exists (projectile_effects).
    A BTD6 mod can show any of the towers' other effects, and the map props that are effects, on anything
    (official_mods.py shown_shot). Not in the particles step: export_pending_models takes a display whose
    name already has an effect for exported, so it made no model of the target markers, Arctic Wind's rings...
    And sub_<model> for the models made after the particles step read their folders."""
    sys.path.insert(0, str(Path(__file__).resolve().parent / "assets"))
    import case_names
    disk = case_names.twins(index)
    has = lambda name: any((c.out / "effects" / name / f).is_file() for f in ("effect.json", "effect.json.zst"))
    stem = lambda p: p.rsplit("/", 1)[-1].removesuffix(".prefab")
    wanted, seen = [], set()
    for p in sorted(index):
        if p.endswith(".prefab") and stem(p) not in seen and (p.startswith("Assets/Monkeys/") and "/Effects/" in p or "/MapEditor/Props/" in p and stem(p).lower().startswith("fx")):
            seen.add(stem(p))
            if not has(disk.get(stem(p), stem(p))):
                wanted.append(p)
    models = sub_models(c)
    for name in sorted(models):
        matches = sorted((p for p in index if p.endswith(f"/{name}.prefab")), key=lambda p: ("/Monkeys/" not in p, p))
        if matches and not has(f"sub_{name}"):
            wanted.append(f"sub:{matches[0]}")
    return wanted


def projectile_effects(c):
    """Projectile particle effects, again, once every display plan exists. The particles step reads
    display_plans/*.json when it starts, but TrophyProjectiles.json (frontend) and Overlays.json
    (bloon_models) are written after it: a fresh install got 159 proj_* effects, not 243 (an update
    had them from its seeded plans). Rewrites proj_index.json whole."""
    drop_off_shadows(c)
    # (An install from before the exporter translated that shader; the particles step of a new one has done them.)
    if not (c.out / "shaders" / "Shader_Graphs_Dissolve_Particle_Alpha.json").exists():
        c.py("tools/assets/export_particles.py", c.game, c.out / "effects", *DISSOLVE_EFFECTS)
    c.py("tools/assets/export_particles.py", c.game, c.out / "effects", "projectiles")
    late = late_effects(c, c.containers())
    c.parallel("Effects", [["tools/assets/export_particles.py", c.game, c.out / "effects", *part] for part in split_args(late)], UI_WORKER)
    # The skinned models some effects hold: DanD's and Sauda's leaps, Super Monkey Storm, hero placements.
    c.py("tools/assets/export_effect_models.py", c.game, c.out)


def has_packed(c):
    """Any file pack_storage left as X.zst (the marker isn't copied into an update's staged tree)."""
    import importlib.util
    if not (c.root / "tools/assets/pack_storage.py").is_file():
        return False
    spec = importlib.util.spec_from_file_location("pack_storage", c.root / "tools/assets/pack_storage.py")
    ps = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(ps)
    if (c.out / ps.MARKER).exists():
        return True
    for dp, _dn, fn in os.walk(c.out):
        for f in fn:
            if ps.is_packed((Path(dp) / f).relative_to(c.out).as_posix()):
                return True
    return False


def pack_storage(c):
    """Textures (.bct), effect.json and motion.json as verified zstd files (X.zst; the renderer reads
    them in place of X). Last: later runs unpack first (main()), since exporters read the originals."""
    c.py("tools/assets/pack_storage.py", c.out)


def hosted_data(c):
    """Last: the hosted numbers pack (tools/data_pack.py, BTD6 58.1) over this install's non-art files,
    so every player runs the rules the sim is verified against whatever BTD6 they extracted; art stays
    their own. Not in a dev checkout (its local_extracted is the pack's source). A failed download
    keeps the install's own data."""
    if (c.root / ".git").exists():
        return
    c.py("tools/data_pack.py", "fetch", c.out)


def prune_achievements(c):
    c.py("tools/assets/prune_achievements.py", c.out)


# (map_mechanics right after the maps: it adds the mechanics to maps/<key>/map.json, which
# game_data embeds; after game_data, a fresh install's game.json had the map without them and an
# update's re-run of game_data the map with them.)
# (The texts, icons, map pictures and portraits come first: the setup window shows them, launcher/src/pictures.rs.)
STEPS = [prune_achievements, metadata, sim_model, cab_index, container_index, catalogs, sprites, languages, mapset, upgrade_art, rounds_maps, map_mechanics, tower_models, misc_art,
         ingame_ui, core_menus, game_data, extended_towers, tower_indices, bloon_models, particles, audio, frontend, startup, home, social, menu_additions, profile_menu, builtin_ui_sprites, map_props, map_editor, pending_models, anim_states, hero_skins, projectile_effects, finish, gpu_assets, dedupe, pack_storage, hosted_data]


def install_hook(root, purelib=None):
    """Put tools/sitecustomize.py in this interpreter's site-packages (it loads unitypy_lowmem) as a
    module a .pth file imports. Not under the name sitecustomize: Python imports only the first one on
    its path, and Debian's own hid it (setup then ran out of memory in the texture export)."""
    import sysconfig
    site = Path(purelib or sysconfig.get_paths()["purelib"])
    source = (root / "tools/sitecustomize.py").read_text(encoding="utf-8")
    for name, text in (("rrbtd6_hook.py", source), ("rrbtd6_hook.pth", "import rrbtd6_hook\n")):
        target = site / name
        if not target.exists() or target.read_text(encoding="utf-8") != text:
            atomic_write(target, text)


def atomic_write(path, text):
    """Keep the previous checkpoint/hook intact until its replacement is complete. A write that
    fails (a full disk) leaves the previous file as it was and no half-written .pending beside it."""
    pending = path.with_name(path.name + ".pending")
    try:
        with pending.open("w", encoding="utf-8") as stream:
            stream.write(text)
            stream.flush()
            os.fsync(stream.fileno())
        os.replace(pending, path)
    except BaseException:
        try:
            pending.unlink()
        except OSError:
            pass
        raise


def load_state(path, fp):
    try:
        state = json.loads(path.read_text(encoding="utf-8"))
    except (FileNotFoundError, json.JSONDecodeError, UnicodeDecodeError):
        state = None
    if not isinstance(state, dict) or state.get("fingerprint") != fp or not isinstance(state.get("done"), dict):
        return {"fingerprint": fp, "done": {}}
    return state


# Raise a step's number when its output must be regenerated for existing installs (a fixed or
# extended exporter). Other tools changes do not make players re-extract.
# Steps over every earlier step's output, run again after any earlier step does (main()).
POST_STEPS = ("builtin_ui_sprites", "projectile_effects", "finish", "gpu_assets", "pack_storage", "hosted_data")
STEP_VERSIONS = {s.__name__: 1 for s in STEPS}
# Files a step writes that later steps read (checked before a step is skipped).
# The earlier steps whose files a step reads that change with the game build (see `stamps` in main).
STEP_INPUTS = {
    "game_data": ("sim_model", "cab_index", "container_index", "catalogs", "rounds_maps", "map_mechanics"),
}

# Steps that merge into another step's files: when the first runs again (rewriting them), these
# run after it too. rounds_maps writes maps/<key>/map.json fresh; map_mechanics adds the map's
# logic, spawner and removeables to it. 0.875 rebuilt map.json (rounds_maps 11) without them, and
# every map recording diverged. map_props numbers the model's parts (motion.json).
# tower_models drops level models it makes again, hero_skins' among them. hero_skins makes a skin's own of the aircraft models
# extended_towers has (Rosalia's with her Grenade, 21).
RERUN_AFTER = {"rounds_maps": ("map_mechanics", "map_props"), "tower_models": ("hero_skins",), "extended_towers": ("hero_skins",)}
STEP_OUTPUTS = {
    "catalogs": ["catalog_guids.json", "catalog_paths.json", "catalog_audio.json", "catalog_prefabs.json", "catalog_sprites.json",
                 "catalog_sprite_paths.json"],
    # The Power and bloon overlay display plans: export_projectiles.py (extended_towers' run, an
    # update's re-export) reads every plan, and nothing else plans Cash Drop's crate, the track items
    # or the overlays.
    "bloon_models": ["game/powers.json", "display_plans/Powers.json", "display_plans/Overlays.json", "game/anim_curves.json"],
    # The upgrade screen's ability badges (export_upgrade_xp.py; frontend 18).
    "frontend": ["ui/runtime/upgrade_abilities.json"],
    # (An update carries models/ over, not this new file.)
    "pending_models": ["models/projectiles/sorting.json", "models/projectiles/sprite_displays.json", "models/projectiles/sprite_depths.json", "models/ropes/ropes.json"],
    # Community custom maps' item tables (props' baked areas, textures).
    "map_editor": ["map_editor/map_editor.json"],
    "hero_skins": ["game/hero_skins.json", "effects/skin_tiers.json"],
}
# Of those, display plans that must plan something: one planned from stale or missing inputs (an
# older game.json without the overlay classes, an incomplete decoded model) was written empty and
# kept by the checkpoint, so its displays were never exported again.
PLANNED_OUTPUTS = {"display_plans/Powers.json", "display_plans/Overlays.json"}


# What a step must have made, as (glob under local_extracted, what it is): after the step, a pattern
# matching nothing is logged as a warning (it never stops setup). 58.0 moved prefabs between bundles
# and exporters that named a bundle exported nothing for them, silently.
EXPECTED = {
    "catalogs": [("catalog_sprite_paths.json", "Sprite GUID index")],
    "tower_models": [("models/DartMonkey/meta.json", "Dart Monkey model"), ("models/*/tiers/*/meta.json", "tower tier models")],
    "misc_art": [("bloon_displays/*.png", "bloon display sprites"), ("effects/pop/effect.json", "pop effect")],
    "ingame_ui": [("ui/prefabs/TowerSelectionMenu.json", "upgrade panel dump")],
    "extended_towers": [("models/projectiles/*/meta.json", "projectile models"), ("models/air/*/meta.json", "air unit models")],
    "particles": [("effects/*/effect.json", "effects")],
    "audio": [("audio/*.ogg", "sound clips"), ("ui/runtime/ui_sounds.json", "UI click sounds"), ("audio/map_sounds.json", "map sale sounds")],
    "bloon_models": [("models/bloons/*/meta.json", "bloon models"), ("models/bosses/*/meta.json", "boss models")],
    "frontend": [("models/pets/*/meta.json", "pet models"), ("ui/hero_skins/*", "hero skin images"),
                 ("ui/menu_icons/*", "menu icons"), ("game/trophy_changes.json", "Trophy Store changes"),
                 ("ui/boss_ui/*", "boss event sprites")],
    "hero_skins": [("models/Quincy/tiers/CyberQuincy*/meta.json", "hero skin models"), ("ui/portraits/_skins/*", "hero skin portraits"), ("audio/skin_swaps.json", "hero skin sounds")],
    "home": [("models/mainmenu/meta.json", "home world model")],
    "languages": [("text/languages.json", "language list"), ("fonts/lang/ChineseSimplified/body/font.json", "CJK fonts")],
}


def check_outputs(c, name):
    """Warn (the log and the console) about an expected export that came out empty."""
    for pattern, what in EXPECTED.get(name, []):
        if not any(Path(p).is_file() and Path(p).stat().st_size for p in [*glob.iglob(str(c.out / pattern)), *glob.iglob(str(c.out / pattern) + ".zst")]):
            print(f"WARNING {name}: no {what} ({pattern}); an exporter may be looking in the wrong bundle", flush=True)


def output_missing(c, path):
    """A step output later steps need is absent, or (a display plan that must plan something) empty."""
    file = c.out / path
    if not file.is_file():
        # packed by pack_storage (X.zst stands in for X)
        return not file.with_name(file.name + ".zst").is_file()
    if path in PLANNED_OUTPUTS:
        try:
            return not json.loads(file.read_text(encoding="utf-8")).get("projectiles")
        except (OSError, ValueError, AttributeError):
            return True
    return False
# core_menus 2: the sandbox menu's slide animation (ui/runtime/SandboxBloonsMenu.json).
STEP_VERSIONS["core_menus"] = 9  # 9 (reserved with next_step.sh): CommonForegroundUI's runtime (the Heading's pose); 8: the boss end screens (BossVictoryUI, BossDefeatUI, BossCoopVictoryUI) and fonts/faces (the title materials' face / outline textures); 3: SetNamePopup (Named Monkeys); 4: the co-op end screens (and override controllers' clips); 5: LanguageSelectUI and its button prefab; 6: CoopDisconnectedPopup; 7: CoopReconnectingPopup.
# startup 2: the splash and initial loading screens' sprites.
# startup 4: the title screen's BTD6Logo and the game's window icon.
# startup 5: its plane model as skin.bin.
STEP_VERSIONS["startup"] = 5
# finish 9: remove runtime JSON whitespace while preserving every value token.
# rounds_maps 2: renderers with a RectTransform are kept. particles 2: override controllers' clips.
# rounds_maps 3: one-bone skinned meshes posed by their bones (Candy Falls' trees, Tinkerton's robots).
# rounds_maps 4: track points built as the game does (Bezier / PolyLine / CurvedLineNodes), all 269 paths equal to its dumps.
# rounds_maps 5: point heights, PointSource settings (speed, invulnerable, disablePathTargeting), isHidden.
# rounds_maps 6: map.json base_type (the BaseArea component's type: water on Erosion).
# rounds_maps 7: paths under an inactive parent left out (MapLoader.GatherMapPaths: Castle Revenge's old Paths group).
# rounds_maps 8: rotated levels as the native Transform rounds them (P-QUATMULVEC: Spillway's track, area corners).
STEP_VERSIONS["rounds_maps"] = 8
# rounds_maps 9: a removeable's inactive PlayAnimationOnRemoveableSold.animationPrefab exported, its parts "inactive" (Cracked's pickaxe worker).
STEP_VERSIONS["rounds_maps"] = 9
# rounds_maps 10: HolidaySkin objects (Enable/DisableEventObjects) exported with "events", inactive ones too (Settings > Map Decorations).
STEP_VERSIONS["rounds_maps"] = 10
# rounds_maps 11: SwapEventObject / SwapEventTexture too, and the FourthOfJuly / Bastille Day settings in "events".
STEP_VERSIONS["rounds_maps"] = 11
# 12: map.json paths' has_id (which points come from a PointSource: P-PTINFOID).
STEP_VERSIONS["rounds_maps"] = 13  # 13: no areas under an inactive object (P-AREAHIERARCHY).
# rounds_maps 14: the maps' planes and spheres of Unity's own (Castle Revenge's land, the auroras, Skull Tweak's and Adora's Temple's falls).
STEP_VERSIONS["rounds_maps"] = 14
STEP_VERSIONS["rounds_maps"] = 15  # 15: the name of the income set a round set links to.
# map_props 2: every map's skinned props move (nested rigs, shared paths; motion.json "slot", "within").
STEP_VERSIONS["map_props"] = 2
# map_props 3: motion.json "controller" (every Animator with more than one state: states, transitions, params, clips per node) for triggered prop animations (map_motion.rs Driver).
STEP_VERSIONS["map_props"] = 3
# map_props 4: motion.json clips also carry GameObject m_IsActive (5), Renderer m_Enabled (6) and material property (7: "prop", "comp") channels; rigs with only those are exported too.
STEP_VERSIONS["map_props"] = 4
# map_props 5: rigs under a sold removeable's inactive animationPrefab, with "sold" (map_motion.rs play_sold).
STEP_VERSIONS["map_props"] = 5
# map_props 6: rigs of HolidaySkin objects a Map Decorations setting shows.
STEP_VERSIONS["map_props"] = 6
# map_props 7: queue.json, the materials drawn before the towers' ground shadows (grass, ground: export_map_blend.py).
STEP_VERSIONS["map_props"] = 7
STEP_VERSIONS["particles"] = 6  # 3: Geraldo's buff effects and the Genie's shots; 4: Overclock / Take Aim markers; 5: the Worn Hero's Cape transformation (game.json items' effect_fx); 6: SpriteRenderer colour tracks in effect clips, OffsetTowardsCamera and FullScreenEffectLayout (full-screen effects).
STEP_VERSIONS["particles"] = 16  # 16: removeables' PlayEffectOnRemoveableSold effects (map_<key>_fx<id>: Cracked's rock burst). 15: the Paragon degree pop-up (degree_text: ParagonDegree). 14: map ambient effects marked "toggle" (under a GameObject tagged AmbientMapFxToggle: Ambient Map Effects). 13: same-named projectile prefabs' own effects, by display GUID (the Village's Shuriken trail). 12: extra mesh displays' particle systems as sub_<name> (MermonkeyBase5xx whirlpool); 11: a projectile with no particles of its own takes the same-named Effects-folder prefab (Druid BallLightning); 10: sub-towers' display effects (sub_<model>); 9: the Effects-folder prefab of a name with several variants (GlueSplatter, IceShards...); 8: every [effect, scale] entry of the *_fx lists (GlueSplatter...); 7: air units' display effects (air_<display>: the Hoverscrapper's wind circle and jet flames)
STEP_VERSIONS["particles"] = 21  # 21: Jungle's Bounty's vine displays (vine_display). 20: boss displays' own particle systems (boss_<model>: BodySmokeFX, censer smoke). 19: boss behaviours' effects (towerStunEffect, fireballDisplay, portalAsset...). 18: Paragon per-degree displays (Druid Cyclone T3-T5) and Spike Factory spirit objects. 17: Rosalia's boost display (air_<flightBoostLaser>)
# mapset 2: also at ui/mapset.json, where the menus read it. 3: browser-only maps (ProtectTheYacht,
# Blons) as "browser": true, for the Custom match's map picker. 4: each map's own co-op division ("division").
STEP_VERSIONS["mapset"] = 4
# finish 10, tower_models 2 and the other model steps' raises: animated models as skin.bin.
# finish 11: packs pending_models' animations.
STEP_VERSIONS["finish"] = 23  # 12: packs the Trophy Store bloon skins (frontend 3); 13-17: and the decals, props, tower effects and projectile skins, pets, Power skins and emotes (frontend 5-14); 22: heroes' swapped-clip models (frontend 16); 23: the full-screen emotes' effects (frontend 17).
for _step, _version in (("tower_models", 2), ("extended_towers", 2), ("bloon_models", 2), ("home", 2), ("menu_additions", 15)):
    STEP_VERSIONS[_step] = _version  # menu_additions 3: the rank up screens (LevelUpUI and its rewards'); 4: ChallengeEditor; 5: RewardsUI; 6: the Mod Editor's prefabs; 7: the Mod Manager's; 8: the Content Browser; 9: script SpriteReferences (the Content Browser's Create icons); 10: the Creator Hub; 11: the Content Browser's challenge card; 12: its map card; 13: the round set view, LinkEditorPanel, bloon children / visual state cards; 14: ModEditorSecondaryItem(sScroll)
# extended_towers 3: Geraldo's shop item models.
STEP_VERSIONS["extended_towers"] = 4  # 4: the Genie Bottle's genie (models/air).
# extended_towers 5: projectile meshes with skinned parts again (drop_skinned_projectiles; its
# export_projectiles.py run makes every planned one whose checkpoint is gone).
STEP_VERSIONS["extended_towers"] = 5
# extended_towers 6: mesh projectiles whose Animator plays on its own, baked animated with their
# timeline into models/projectiles/<name>/anim (its export_projectiles.py run queues every planned
# mesh projectile without anim/meta.json or anim/none).
STEP_VERSIONS["extended_towers"] = 6
# extended_towers 7: the Paragon entries of tiers/index.json, which tower_indices dropped on fresh installs.
STEP_VERSIONS["extended_towers"] = 7
# extended_towers 8: the Sun Temple grafts again where 0.799 skipped them (a fresh 0.799 install has the bakes).
STEP_VERSIONS["extended_towers"] = 8
# extended_towers 9 (10 with the bump below): Geraldo's shop-item models again, with their clips'
# roles (drop_geraldo_item_models: the ShootyTurret's placement clip).
STEP_VERSIONS["extended_towers"] = 9
STEP_VERSIONS["extended_towers"] = 10  # 10: the Bloonscrapper x-x-3+ Hoverscrapper (AirUnit `hover` display, models/air); installs made before it drew a grey cube.
# extended_towers 11: sprite projectiles ignore a scaled prefab root (drop_scaled_root_sprites).
STEP_VERSIONS["extended_towers"] = 11
STEP_VERSIONS["extended_towers"] = 13  # 13: plan_catalog_displays.py (Druid / Geraldo lightning bolts, Spikeageddon super mine, Silas shots: display_plans/_catalog.json). 12: Rosalia's hovering / Flight Boost Laser displays (RosaliaMovement.UpdatePrefabDisplay).
STEP_VERSIONS["extended_towers"] = max(STEP_VERSIONS["extended_towers"], 14)  # 14: Ray of Doom beam (Shader Graphs/BeamLight): its material props + translated shader in models/projectiles/RayOfDoomBeam.
# home 3: the home world's one-bone skinned meshes posed by their bones (Monkey Sub, pop-up faces).
STEP_VERSIONS["home"] = 3
# home 4: the Seasonal group's HolidaySkin objects exported with "events" (Settings > Map Decorations).
STEP_VERSIONS["home"] = 4
# home 5: SwapEventObject / SwapEventTexture (the Fireworks night sky, Halloween / Christmas island textures, event windmills and pop-ups), FourthOfJuly / Bastille Day settings; the Seasonal particle effects (export_home_event_fx.py: snowfall, fireworks).
STEP_VERSIONS["home"] = 5
# home 6: SwapEventTexture reaches child MeshRenderers (the Fireworks night clouds); the Seasonal group's click animations, idle loops (event_manifest.json) and skinned grass / pine trees; FireworksFX root active.
STEP_VERSIONS["home"] = 6
# home 7: the Seasonal click animations' PlayInteractableEffects (interactions.json "effects": the Ninja pop-ups' puff, Bomb Shooters' muzzle flashes, firecracker sparks; home_click_effects.py).
STEP_VERSIONS["home"] = 7
# home 8: the pop-ups' renderers with the scene's own .sharedAssets materials (lost when the scene
# bundle loaded from _bundle_cache: Christmas sub's hull, Easter Boomerang, Halloween pirate ship),
# the Christmas Ace's Santa loop from its PlayableAnimatorSimple; interact_N / event_idle_N re-made.
STEP_VERSIONS["home"] = 8
# The standing pictures (fairy lights, fountain streams, shadows), each part placed by its own scene's numbers.
STEP_VERSIONS["home"] = 11
# ingame_ui 2: RightPanel's animators.
STEP_VERSIONS["ingame_ui"] = 13  # 13: BossAbilityMarker (BossUI.skullPrefab, the boss bar's skull marker); 12: BossUi.prefab (the boss events' HUD; BossUI-RushUi is Boss Rush's); 11: Corvus's spellbook (CorvusSpellbook prefab, Animators, sprites); 10: AbilitiesPanel + StackedAbilityButton, Image fillOrigin / fillClockwise; 9: RemovablePanel (map obstacle popup) and its Animators; 8: LeastCashUsed (Cash Spent Tracker); 3: the boss HUD; 4: the Powers menu; 5: its Animators; 6: GameMessageManager; 7: TowerUpgradesUI's Animators.
# builtin_ui_sprites 2: prefab sprite references' atlases (dump_ui_prefab.py --annotate-atlases).
STEP_VERSIONS["builtin_ui_sprites"] = 2
# misc_art 3, game_data 3: bloon sprites at their true size (Simple draw mode) with trim, per axis.
STEP_VERSIONS["misc_art"] = 6  # 6: HandCursorHD / HandCursorDownHD, a clean 4x of the 76 px hand for the cursor size slider (cursor_hd.py). 5: the software cursors (HandCursor48 / 76, export_cursor.py); 4: bloon displays from every bundle holding them (58.0 moved Red... Ceramic to asset_library).
STEP_VERSIONS["upgrade_art"] = 2  # 2: the Insta Monkeys' icons (sprites/InstaMonkeyIcons).
STEP_VERSIONS["game_data"] = 133  # 133: 129 and 128 joined. 129: Rosalia's move_speed support, min_tiers_ids. 127: Brickell's mines' ExpireProjectileOnParentDestroyed (parent_expire), Big Squeeze's pause_life. 128: min_tiers on the abilities' support zones (Grand Sabotage, P-ZONETIERS). 122: tower_bound and rotate_on_throw (below) over the branches' own numbers. 114: Battlecry's damage modifier (a DamageModifierForBloonState with no state). 111: tower_bound on Brickell's mines (P-MINEPARENT), rotate_on_throw (P-ROTONTHROW). 110: effects' not_tags / not_mutated from the behaviour's own filter (P-BONUSFILTER). 108: the Tack Shooter Paragon Eruption's projectile_life_mult (P-ERUPTION). 107: projectiles' immune_bypass (P-CHILLFROZEN), tiers' camo_block (P-CAMOBLOCK), emissions' camo_if_target (P-CAMOTARGET). 104: bloons whose icon is a SpriteReference GUID (bosses) get that sprite. 102: the Sniper Paragon's single_out, until_attacks (P-SINGLEOUT), the Engineer Paragon's sentry_place (P-SENTRYPARAGON), attack_eject (P-EJECTATTACK). 98: bloons' isImmuneToSlow, effects' after_damage from collisionPass, projectiles' shield_dmg / life_dmg, attacks' filter_moab (the gaps_boss rules). 95: heal_leak, dot_cascade (P-DOTCASCADE), supports' area_only (P-AREAONLY). 92: the Druid Paragon's vine zones' cash (P-ZONECASH), attacks' no_display (P-EJECTTOWER), the degree's boss bonus (P-PARADEGREE), boss_expires (P-BOSSPILES). 87: merge_round_sets (the boss events' MergeableRoundSets: bloonarius, vortex, dreadbloon...). 80: the Paragons' own abilities (overcharge, spikeageddon, carpet, primordial, metamorphosis, rebirth), attack_stack, exhausts' at_path. 79: Corvus's spells (tiers' spells; his Spirit keeps its spell attacks, marked spell: P-CORVUSSPELLS). 75: supports' not_subs, DamageModel max_damage / ignore_mults, damage modifiers' over, line_end_shares, brittle keep_on_degrade, on_interval raw_rate. 70: scrap_cooldown (P-SCRAPCOOLDOWN), take_aim (P-TAKEAIM), find_deploy (P-FINDDEPLOY). 67: Silas 6+ attacks' shared_type / weapons' shared_emit, projectiles' `chip` (Frozen Over's cave), abilities' `artillery_buff`, hero_supports.py (Gwendolin, Silas + ice_fragments, Obyn, Ezili, Benjamin, Poplust), range_damage / winter_damage / life_pierce / life_regen. 63: mk_sim fields nested (arrays, projectiles, models). 62: destroy_emit effects' only_if_damaged (P-DESTROYEMITDMG). 58: a tower's icon is null where TowerModel.icon is empty (SheRa, Skeletor, SpookyCreature, DungeonStatue); TechBot's is its Power's TechbotIcon. 61: attacks' retarget_frames, max_round_timer, flagship_paragon, overclock.paragon, tap_banned_model (P-FRAMESBEFORERETARGET ... P-OCPARAGON). 55: 55: TurboModel radius_bonus (P-TURBORADIUS); gold effects take their AddBehaviorToBloon collisionPass / abtb (P-GOLDPASS); Striker Jones supports (RateSupportExplosive / ProjectileRadiusSupport / RateSupportBombExpert: rate_explosive, proj_radius, bomb_expert; P-JONESRATE, P-JONESRADIUS, P-BOMBEXPERT). 54: overlayType on carry / emit / unstable / pop / destroy / brittle effects (Icicles ...). 53: Rosalia air display = hoveringLaserPrefab, boost_display. 52  # 52: tiers' insta_icon (TowerModel.instaIcon). 51: Bloonscrapper Patrol Points (P-PATROL). 50: the embedded map's reverse_spawner (P-REVSPLITTER). 49: the track arrow at the game's size (not the prefab's 0.6) over its whole rect. 48: game/track_arrows.json (export_track_arrows.py). 47: on_contact cpoep_fx (CreateProjectileOnExhaustPierceModel's own effect: Super Mines' ExplosionMedium), grapple no_grab_fx (PouakaiFx), submerge display_fx. 46: projectiles' cleanse_more (later RemoveBloonModifiersModels: Ezili SplatRemoveDdtCamo, P-CLEANSEMORE). 45: mark effects' ign (IgnoreDmgImmunityModel removeBloonProperties on a bloon mutator: Ezili HeartstopperBreakPurple, P-IGNMUTATOR). 44: SaudaAffliction lv7 / lv11 bonuses as tag modifiers' `sauda` (P-SAUDALV7). 43: SaudaAffliction lv19 tag modifiers (moab_add, P-SAUDALV19). 42: projectiles' wall_cash (WallOfTreesModel projectile / emission / rbeCashMultiplier, P-WALLCASH). 41: MultiInstantEmissionModel weapons (kind MultiInstant, count amount: Vine Crush, P-MULTIINSTANT). 40: abilities' gz_buff (GroundZeroBombBuffModel, P-GZPMSWITCH). 39: abilities' block_during (BlockAbilityDuringAbilityModel, P-BLOCKDURING). 38: DarkShift finish (P-DARKSHIFTFINISH). 37: abilities' warcry (WarcryModel, DanD); AddBehaviorToBloonModel effects' glue (glueLevel). 36: abilities' share_cd (P-SHARECD). 35: MorphTowerModel LinkedAbilityCooldowns (morph links, P-MORPHLINKCD). 34: bosses' cash 0 kept (the packed decode leaves zero floats out: DistributeCashModel came as {}); every other .get(field, non-zero default) on a decoded model field now defaults to its zero (isActive, layers, multiplier, chance, fraction, expireOnArrival, ... ; spellType / offsetRotation / canEffectThisTower by model type). 33: a MultiEmission secondary's range_radius (LinkProjectileRadiusToTowerRange naming it: the Bloonscrapper x-x-3 suction); 32: projectiles' cant_hit_immune (FilterBloonIfDamageTypeModel.damageModel, P-CANTHITDMG: Metal Muncher takes Leads); 31: FilterWithTags any-of tags ("Grow|Purple"), abilities' cancel-without-target / exhaust passOnCollidedWith fields (BAD and type sets); 30: weapons' upgrades (HasUpgradeableProjectilesModel), projectiles' upgrade_cost, tiers' block_selling / doesnt_rotate; 29: projectiles' orbit_track (TrackTargetOrOrbitTowerModel, the DungeonStatue light); 28: map_projectiles also TrickyTracks' train (TrickyTracksTrainController, mechanics.json "shared" Data.Behaviors assets); 27: map_projectiles (EmitProjectileActions' projectile / emission, from maps/*/mechanics.json); 26: supports' highest_tier (FilterHighestTowerTierModel: the Skywarden's +3 range only on towers up to tier 2 .. 5); 25: decks' area (AddMakeshiftAreaModel newAreaType), abilities' expire_after / tech_link / tech_unlink / ambush_radius / on_leak, power_towers' totem and AbilityModel:<type>, sub-towers' expires (unreleased, one bump for the power towers); 24: Geraldo items' buff_fx / effect_fx; 23: an untagged CollideExtraPierceReduction costs 1 (58.0, pierce_cost); 22: attacks' rot_main (RotateToTarget useMainAttackRotation); 21: attacks whose RotateToTarget uses the main attack's rotation don't turn the tower; 20: the bloons' display sprites again (misc_art 4: 58.0 exported none); 19: attacks' offtrack_filter (FilterOfftrackModel); 18: the Bloonscrapper's suction offset (scrapper.suction); 17: the Bloonscrapper (58.0) models: tiers' scrapper / hover, projectiles' cone_angle / scrapper_add / scrap_proj; 16: the embedded map with its mechanics (map_mechanics now before it); 15: heroes' xp_transform (Monkey Knowledge hero XP); 14: Geraldo items' worth, tiers' restock_items (and game_mk.json rebuilt); 13: abilities' leak_mult (Magic Barrier); 12: sub-towers' paragon_bonus (Paragon Power Totem); 11: LimitProjectile globalForPlayer, DiscountZone dontAffectOthersInCoop; 9: weapons' anim_state / alt_anim; 10: cycle_anim; 8: abilities' between_rounds, tap_banned, overclock displays; 4: power_projectiles and power_towers; 5: Desperado's panel toggles, portraits;
# 6: the lightning flag; 7: bloon overlay classes and effect overlay types.
# audio 3: the game's own Vorbis as .ogg (fsb_vorbis.py) instead of FLAC decoded by FMOD.
# audio 4: also the asset library's clips.
STEP_VERSIONS["audio"] = 8  # 8: audio/map_sounds.json + the map scenes' clips a sold removeable plays (PlaySoundOnRemoveableSold); 5: the UI scenes' UIPlayerLevelUp; 6: ui/runtime/music.json (title theme, bosses' music); 7: all the UI scenes' clips, audio/clip_index.json, ui/runtime/ui_sounds.json (click sounds)
STEP_VERSIONS["dedupe"] = 1
STEP_VERSIONS["pack_storage"] = 1
# hosted_data re-runs whenever tools/hosted_data.json names another pack (its version is the pack's sha).
try:
    STEP_VERSIONS["hosted_data"] = int(json.loads((Path(__file__).with_name("hosted_data.json")).read_text(encoding="utf-8"))["sha256"][:12], 16)
except (OSError, ValueError, KeyError):
    STEP_VERSIONS["hosted_data"] = 1
STEP_VERSIONS["projectile_effects"] = 1
STEP_VERSIONS["anim_states"] = 3  # 2: the whole animationStatesByIndex list; 3: the Trophy Store skin effects pass
STEP_VERSIONS["anim_states"] += 1  # the Bloonscrapper x-x-3+ Hoverscrapper models (extended_towers 10) get their states.json
# bloon_models 2: boss models and data.
STEP_VERSIONS["bloon_models"] = 15  # 15: ui/portraits/_named (the portraits game.json names that no tower folder holds: Geraldo items, Powers towers, totems). 13: boss_minions.json carries each minion's display ("model"). 12: boss shaders translated (PhayzeCamoDownURP, Ethereal, WindBoost; older folders are exported again, boss_export 2). 11: overlays of the carry / emit / unstable... mutators (Icicles). 3: also game/powers.json; 4: keyed by the Powers' ids; 5-6: Power projectile displays; 7: Power towers' models;
# 8: bloon overlays (glue, ice...). 9: each model from the bundle the container index names (58.0 moved
# Moab3D... ZomgFortified3D and many boss tiers to asset_library; they exported as empty folders).
# 10: game/anim_curves.json (the boss spawns' flight curves).
# map_mechanics 4: part ids, animators, clips, the spawner and logic in map.json; more triggers.
# map_mechanics 5: area "buffs" in map.json, SetAreaActiveAction (AreaActive) and ToggleSplitterAction.
# map_mechanics 6: logic "regens", RegenLoad triggers and RegenActive actions.
# map_mechanics 7: Music actions (PlayMusicUnityAction: Skull Peak's eruption).
# map_mechanics 8: logic "platforms" (MovingPlatformAction: curves, authored outlines), area ids by unique name (Sanctuary).
STEP_VERSIONS["map_mechanics"] = 30  # 30: map.json areas' "takes" (placement limits, P-AREATAKES). 29: logic "ProjHit" / "Encrypted" triggers and "CreateTower" actions (Frozen Over's cave monkey, Encrypted's egg). 28: sold scripts also from RemoveableSoldTrigger map events, useGameObjectPosition placements; 27: removeables' sold_sounds (PlaySoundOnRemoveableSold clips); 26: removeables' sold_anims / sold_fx; parts matching the models' "inactive" ones. 25: removeables' hide_delay (HideObjectOnRemoveableSold.delay). 24: logic "CycleAnim" actions (CycleAnimationsAction). 23: logic "Anim" actions (PlayAnimationAction) and clicks' handler "anim" (PlayAnimationOnClick). 22: 22: map.json reverse_spawner (PathSpawner.reverseSplitter, plain ones too: P-REVSPLITTER). 21: TowerPlaced triggers and ClickActive actions / clicks "inactive" (Luminous Cove's cave door); 20: logic "Suspend" actions (SuspendTowersOnAreaAction, Polyphemus); 19: the rotated maps' map.json again (rounds_maps 8 exports them anew); 18: logic "tower_freeze" (ApplyTowerFreeze, Glacial Trail); 17: Castle Revenge's map.json again (rounds_maps 7 exports it anew); 16: the statue's CreateTowerAction rotationY ("rot"); 15: TrickyTracks train gizmos (TrainController / TrainSender with its "track"), mechanics.json "shared" (Data.Behaviors assets of the map's .sharedAssets); 14: logic "gizmos" (MapGizmos, Workshop behaviours); 13: logic "Emit" actions (EmitProjectileAction), nodes' component "order"; 12: Click triggers and logic "clicks" (tappable props); 11: regens' name / area / cost, RegenRemoved (RepeatableTrigger) triggers; 10: after rounds_maps 5; 9: again over the exact track points (rounds_maps 4)
# builtin_ui_sprites 3: also buff icons under the names towers ask for.
STEP_VERSIONS["builtin_ui_sprites"] = 3
# builtin_ui_sprites 4: also asset_library_assets_all (58.0 menu sprites outside the atlases); the UI reference check.
STEP_VERSIONS["builtin_ui_sprites"] = 4
STEP_VERSIONS["frontend"] = 20  # 20: also ui/boss_ui + ui/runtime/boss_ui.json (BossData sprites, export_boss_ui). 2: game/trophy_changes.json (what Trophy Store items change); 3: bloon skin models; 4: pop effects; 5: decals; 6: tower props; 7: tower placement / upgrade effects; 8: projectile skins; 9: their explosion effects; 10: pets; 11: Power skins; 12: sound names; 13: Power tower looks; 14: co-op emotes; 15: Power skin icons and portraits; 16: heroes' Place & Upgrade clip swaps (models/<hero>/tiers/<level>@<item>); 17: the full-screen co-op emotes (effects, buttons); 18: the upgrade cards' ability badges (ui/runtime/upgrade_abilities.json). 19: pets' outlines (outline.bin by the outline pass's vertex colour rule) and their own particle systems (effects/pet_<display>). 20: projectile skins' model swaps (a tower's own models and models/extra displays: ChristmasSuperStorm, the Flavoured hooks...).
# Outlines as the game draws them (export_animated.py: only NinjaKiwi/SimpleUnlitOutline has an
# Outline pass; its width is vertex alpha x _OutlineColor.a, not _Outline): tower_models 3 drops
# every animated model exported before (drop_outline_models) and the steps that make them run again.
for _step in ("tower_models", "extended_towers", "bloon_models", "frontend", "startup", "home", "menu_additions",
              "pending_models", "anim_states"):
    STEP_VERSIONS[_step] += 1
# pending_models +1: the Ace Paragon's Carpet Bomb bomber (models/extra/AceParagonBomber) and its target marker / line indicators
# (PatrolPointMarker, PatrolPointLineMarkerGreen / Red) from export_pending_models.py's CarpetBombAbilityModel fields.
STEP_VERSIONS["pending_models"] += 1
# pending_models +1 and game_data +1: the Druid Paragon's Primordial Wrath looks (RootOfAllNatureWrathLvl1-5, models/extra) and
# the `displays` of the "primordial" data.
STEP_VERSIONS["pending_models"] += 1
# pending_models +1: sub_<model> effects of the models this step exports (a fresh install ran particles before it).
STEP_VERSIONS["pending_models"] += 1
# particles +1 and pending_models +1: sub_<model> effects of meshless models keep their sprites (Herald of Everfrost's snow whirl rings).
STEP_VERSIONS["particles"] += 1
STEP_VERSIONS["pending_models"] += 1
# particles +1: proj_BallLightning keeps its `Ball` sprite (the glass ball).
STEP_VERSIONS["particles"] += 1
# particles +1: mesh parts of translated shaders keep their material props (Sniper Paragon laser, BeamLightMesh).
STEP_VERSIONS["particles"] += 1
# Meshes named with a colon (Diamondback's dynamite stick) get a file name Windows can store.
STEP_VERSIONS["particles"] += 1
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 134)  # 134 (reserved with next_step.sh): line_fx.beam_name
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 138)  # 138 (reserved with next_step.sh): effects' exclude_tags (P-BURNFILTERS)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 113)  # 113 (reserved with next_step.sh): primordial.displays
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 115)  # 115 (reserved): attacks' rotate_on_throw (P-ROTONTHROW)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 118)  # 118 (reserved): ability zones' tower tiers (P-ZONETIERS)
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 31)  # 31 (reserved): map.json without the areas of inactive GameObjects (P-AREAACTIVE)
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 32)  # 32 (reserved with next_step.sh): map.json boss_path / reverse_boss_path (P-BOSSPATHDATA)
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 33)  # 33 (reserved with next_step.sh): a RotateArea's pivot with its height (P-AREAPIVOT, Geared)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 121)  # 121 (reserved with next_step.sh): maker_damage of FrozenRemainsExplosion
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 124)  # 124 (reserved with next_step.sh): state_mods of DamageModifierForBloonStateAndTypeModel (Skywarden x-x-1)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 130)  # 130 (reserved with next_step.sh): abilities' icon (AbilityModel.icon).
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 136)  # 136 (reserved with next_step.sh): Target Focus's accuracy (ActivateTempTargetPrioSupportZoneModel), kind "point_spread".
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 137)  # 137: the heroes batch joined with 134, whole export.
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 139)  # 139: abilities' syphon_mana (P-SYPHONMANA).
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 140)  # 140 (reserved with next_step.sh): marker_z of the last RotateToTargetModel (SuperMonkey-401, P-LASTROTATE).
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 143)  # 143 (reserved with next_step.sh): 139 (syphon_mana) joined with 140, whole export.
STEP_VERSIONS["pending_models"] += 1  # the bosses' effects again: export_particles.file_name (Diamondback's DynamiteStick mesh)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 145)  # 145 (reserved with next_step.sh): seek.expire_on_target of the Bomb Paragon's missile (P-SEEKEXPIREHIT).
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 142)  # 142 (reserved with next_step.sh): weapons' eject_rules (where an eject effect plays)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 144)  # 144 (reserved with next_step.sh): immune_bypass of every shot (Skywarden x-x-1 / x-x-2, P-RIMEBYPASS); Obyn's druid_wrath_start and cold_chain (P-DRUIDWRATHSTART, P-COLDCHAIN).
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 146)  # 146 (reserved with next_step.sh): bloons' depletion_fx (SparkHit on a hit they are immune to).
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 148)  # 148 (reserved with next_step.sh): projectiles' fraction_rule (when an exhaust-fraction effect starts, moves, ends).
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 147)  # 147 (reserved with next_step.sh): 143 (syphon_mana, Target Focus, marker_z) joined with 144, whole export.
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 149)  # 149 (reserved with next_step.sh): Jungle's Bounty bad_pop / boss_skull multipliers (P-BOUNTYEVENTS)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 154)  # 154 (reserved with next_step.sh): projectiles' add_heat (AddHeatToBloonModel, P-PROJHEAT)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 161)  # 161 (reserved with next_step.sh): tag_mods' bounced (DamageModifierOnRetargetModel, P-BOUNCEDMG)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 150)  # 150 (reserved with next_step.sh): mk_sim has the Powers' knowledge (P-MKPOWERS)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 155)  # 155 (reserved with next_step.sh): sounds: ability "sounds" with the random ones (Bomb Blitz), projectiles' delayed_sounds / sound_delay, Adora's god_* lines, Geraldo items' "sound".
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 159)  # 159 (reserved with next_step.sh): discount zones have their filters' tiers (Rosalia 17+).
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 163)  # 163 (reserved with next_step.sh): Rosalia's worth_buff (level 11+), Obyn's obyn_buff, elite_for (Sniper x-5-x), acid_counters (Alchemist).
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 22)  # 22 (reserved with next_step.sh): ParticleGlow materials drawn with the game's own translated fragment (shaders/Shader_Graphs_ParticleGlow*.json).
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 23)  # 23 (reserved with next_step.sh): effects' move, spin, sprite-frame and one-clip animators (CustomMoveAnimator, CustomRotationSimple, CustomSpriteFrameAnimator, PlayableAnimatorSimple).
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 153)  # 153 (reserved with next_step.sh): pickups' text effect (cash.text: CashUp, CashUpSniper, LivesUp, BananiteUp).
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 156)  # 156 (reserved with next_step.sh): 153 (cash.text, buffed after_fx, point_marker) joined with 155, projectiles' arrive.height (HeightOffsetProjectileModel), whole export.; tiers' pool_fx (Mermonkey 5-x-x)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 160)  # 160 (reserved with next_step.sh): the Darkshift ring (zone_fx), the Sentry Expert's typed_displays
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 162)  # 162 (reserved with next_step.sh): projectiles' size on screen (look_curve, fade_at)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 164)  # 164 (reserved with next_step.sh): bloons' damage_displays (cracks), effects at a random angle (exhaust_turned, expire_turned)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 166)  # 166 (reserved with next_step.sh): syphon_model (Benjamin: multiplier, ignore_tags)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 169)  # 169 (reserved with next_step.sh): projectiles' further WindModels (`winds`, P-WINDMORE)
STEP_VERSIONS["anim_states"] = max(STEP_VERSIONS["anim_states"], 6)  # 6 (reserved with next_step.sh): capes, scarves, hair, coats and flags with a clip of their own (export_inner_clips.py)
STEP_VERSIONS["anim_states"] = max(STEP_VERSIONS["anim_states"], 7)  # 7 (reserved with next_step.sh): states.json of a Beast Handler's beasts, which clip each throw's state plays; the parts a prefab's script turns by itself (turns.json: propellers, gears, saws, a ship's rocking)
STEP_VERSIONS["anim_states"] = max(STEP_VERSIONS["anim_states"], 8)  # 8 (reserved with next_step.sh): a second Animator inside a prefab plays its own clip (every Druid's cape, the Arctic Wind scarf, fan club capes, Geraldo's rabbit bag)
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 26)  # 26 (reserved with next_step.sh): 22 and 23 never ran, as the step already stood at 25: SparkHit stayed on its first frame. Also legacy Animation clips (CashUp's text) and displays of sprites only (sub_ArcticWindSnow).
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 27)  # 27 (reserved with next_step.sh): each renderer's sorting layer, so an effect under the bloons is drawn under them.
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 28)  # 28 (reserved with next_step.sh): shapes' random position (jitter), forces drawn anew each frame (per_frame)
STEP_VERSIONS["finish"] = max(STEP_VERSIONS["finish"], 24)  # 24 (reserved with next_step.sh): exact float literals of the translated shaders (exact_shaders.py)
# Assets found by the container index, not by a bundle's name (tools/assets/bundle_index.py: 58.0 moved
# prefabs and 2,300 sprites from asset_references to asset_library). container_index 2: rebuilt on
# every run of the step (an update kept the previous build's index), and a changed index re-runs every
# later step. catalogs: 4,480 Sprite GUID paths (2,116). misc_art: the pop effect, the cursor.
# ingame_ui / core_menus / startup / home / social / menu_additions / profile_menu / builtin_ui_sprites:
# UI dumps and sprites from every bundle holding art (GlowyStar, MonkeyMoneyShop, KnowledgePointShop).
# game_data: the bloon overlay table (export_overlays.py; a fresh install had none). particles: the
# dependencies' dependencies (clips into asset_references), textures from a cached CAB file (an
# asset_references material's asset_library texture; drop_textureless_effects) and the degree-1
# Paragon displays (two copies in 58.0); pending_models makes its dropped effects again. audio: every bundle with sounds. bloon_models: 279 overlays (122). frontend: hero
# skin and menu icons from catalog_sprite_paths. tower_models / anim_states: models by the index.
STEP_VERSIONS["container_index"] = 2
for _step in ("catalogs", "tower_models", "misc_art", "ingame_ui", "core_menus", "game_data", "particles", "audio",
              "bloon_models", "frontend", "startup", "home", "social", "menu_additions", "profile_menu",
              "builtin_ui_sprites", "pending_models", "anim_states"):
    STEP_VERSIONS[_step] += 1
STEP_VERSIONS["misc_art"] = 8  # 8 (reserved): the pop effect's frames over their whole rect (they stood up to 2 texels off)
STEP_VERSIONS["gpu_assets"] = 15  # 15: mesh shots that turn by CustomRotationSimple (tweens.json); 14: tweens.json says which shots start at a random angle (random_angle); spin.json starts without the yaw the exported blades already have; 13: toggle.json (CustomRendererToggleAnimator: helipad / runway lights switch by a curve); 12: spin.json for sub-towers too (the Rare Quincy Action Figure's turntable); 2-9: compressed textures for the Trophy Store skins, pop effects, decals, props, tower effects and projectile skins; 10: the heroes' swapped-clip models; 11: the full-screen emotes' effects.

# tower_models +1: build_display_plan.py takes the shot, not the tower, of two prefabs with one name (Laser Cannon, Hot Shot,
# Flash Bomb: their shots were exported as the whole tower); export_projectiles.py exports those three again.
STEP_VERSIONS["pending_models"] += 1  # models/projectiles/sorting.json and models/ropes (a max() to 6 did nothing: it stood there already). Also CreateNearbyWaterModel's WaterPlatform effect.
STEP_VERSIONS["tower_models"] += 1

# Banana Farmer Pro assets: game_data +1 (export_missing_upgrade_icons.py: the Pro Powers' upgrade
# icons, UpgradeIcons/Powers/<Power>/, as "<Power>__<name>"); frontend +1 (export_upgrade_xp.py maps
# PowerProUpgradeModel names to them); bloon_models +1 (build_display_plan.py walks power_towers too:
# BananaCamo / BananaRegrow projectile displays, sprites: no gpu_assets pass).
for _step in ("game_data", "frontend", "bloon_models"):
    STEP_VERSIONS[_step] += 1

# game/effect_lives.json: how long each effect's display object is in use (particles.rs Factory).
STEP_VERSIONS["game_data"] += 1
# ROOTED_MODELS made again at their prefab's origin (drop_rooted_models).
for _step in ("tower_models", "bloon_models", "pending_models"):
    STEP_VERSIONS[_step] += 1
# Beams' held time, shots made at rotation 0, contact effects at the projectile (line_fx.secs, zero_rot, contact_own).
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 168)  # 168 (reserved with next_step.sh)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 172)  # 172 (reserved with next_step.sh): the Sniper Paragon's Ammo Swap, duration and effects
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 173)  # 173 (reserved with next_step.sh): Glue Strike's DamageBoost goes on before its Embrittlement (P-BOOSTFIRST)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 170)  # 170 (reserved with next_step.sh): attacks' own_display (their throws animate that display, not the tower)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 174)  # 174 (reserved with next_step.sh): extra displays that never turn (extras.still, DisplayModel.ignoreRotation)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 171)  # 171 (reserved with next_step.sh): brews' block time (rebuffBlockTime)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 175)  # 175 (reserved with next_step.sh): an ability icon that is an atlas picture (Battle Cat Transform)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 178)  # 178 (reserved with next_step.sh): Final Strike's countdown text and sounds, the lightning bolts' lengths, the temple's cash texts; 177: Eclipse of Fimbulwinter's night (display only)
STEP_VERSIONS["audio"] = max(STEP_VERSIONS["audio"], 10)  # 10: Final Strike's countdown and launch sounds (the loop above brought it to 9)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 176)  # 176 (reserved with next_step.sh): abilities' vine_rupture (Monkey Knowledge)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 180)  # 180 (reserved with next_step.sh): effects of abilities and shots that were never shown; 179: effect_places.json (fullscreen and centred effects)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 182)  # 182 (reserved with next_step.sh): a Drone Swarm drone's own TowerExpire lifespan, expire_life (P-DRONEEXPIRE)
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 34)  # 34 (reserved with next_step.sh): which model parts a sold obstacle hides (P-MAPPARTS, every map), RoundRemoveables (Three Mines Around's ore, its model with the miners), Mushroom Grotto's fifth mushroom, Flooded Valley's sale animation in its place
STEP_VERSIONS["map_props"] = max(STEP_VERSIONS["map_props"], 8)  # 8 (reserved with next_step.sh): Three Mines Around's miners
STEP_VERSIONS["audio"] = max(STEP_VERSIONS["audio"], 11)  # 11 (reserved with next_step.sh): map_sounds.json "<map>/<id>/start" (an ore vein's mining begins)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 183)  # 183 (reserved with next_step.sh): Silas's xp_by_towers and ice_tier5, mk_sim with Fit Farmers, Ambush Tech and Sun's Enlightenment
# Effects' sprites at their full rect size (98 effects). (The step stood at 29: the loop above "audio" adds one next_step.sh doesn't see.)
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 30)  # 30 (reserved with next_step.sh)
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 31)  # 31 (reserved with next_step.sh): meshes in effects with the game's own shaders (Ray of Doom's arcs)
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 39)  # 39 (reserved with next_step.sh): Three Mines Around's reward text
# Projectile sprites' own turns, size curves, sprite frames and additive materials (layers.json signature 3), and which displays are
# sprites and face the camera (models/projectiles/sprite_displays.json).
for _step in ("tower_models", "bloon_models", "pending_models"):
    STEP_VERSIONS[_step] += 1
# Meshes of Unity's own in models and shots (at_origin 2, layers.json signature 4); 148 more bloon overlays (plan_overlays.py: Galvanised,
# Chilled, Windlash, PsiBase, SniperStun...).
for _step in ("tower_models", "bloon_models", "pending_models"):
    STEP_VERSIONS[_step] += 1
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 32)  # 32 (reserved with next_step.sh): sorting groups, unscaled time, stepped keys, those overlays' systems
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 33)  # 33 (reserved with next_step.sh): the bosses' effects with their sprites (the entrance's shadow)
STEP_VERSIONS["bloon_models"] += 1  # every boss with its rig: export_boss_rig.py, boss_export 3; the minions' rigs and damage stages, the bosses' bloon overlays
STEP_VERSIONS["bloon_models"] += 1  # boss_export 4: the bosses' own overlays (fire, glue, stuns), nested Animators and turning parts, Bloonarius' fog
STEP_VERSIONS["bloon_models"] += 1  # boss_export 6: Lych's chain and the elite Phayze's fins move with the rig (the folders with an inner.json only)
STEP_VERSIONS["bloon_models"] += 1  # boss_export 5: the material curves of Bloonarius' fog; mirrored parts keep their winding
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 34)  # 34 (reserved with next_step.sh): the bosses' map effects (AmbientMapFx, TrackFx)
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 35)  # 35 (reserved with next_step.sh): the scripted animators' resetOnEnable
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 36)  # 36 (reserved with next_step.sh): m_AnchoredPosition in effect clips
STEP_VERSIONS["finish"] = max(STEP_VERSIONS["finish"], 25)  # 25 (reserved with next_step.sh): FireStorm's constant buffers (dxbc_glsl.fit_slots)
STEP_VERSIONS["anim_states"] = max(STEP_VERSIONS["anim_states"], 9)  # 9 (reserved with next_step.sh): Corvus's Spirit, which clip each spell's state plays; which parts of a model write no stencil (meta.json "stencil")
STEP_VERSIONS["projectile_effects"] += 1  # shadows of switched-off parts taken out (drop_off_shadows)
STEP_VERSIONS["projectile_effects"] += 1  # the pictures of the sprites these effects draw (Ball Lightning's glass ball)
STEP_VERSIONS["projectile_effects"] += 1  # effects/<name>/anim: the skinned models effects hold (export_effect_models.py)
STEP_VERSIONS["projectile_effects"] += 1  # the supply planes' trails fly with them (CustomFlyoverAnimator)
STEP_VERSIONS["tower_models"] += 1  # the Dark Phoenix's switched-off displays (magus.off)
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 37)  # 37 (reserved with next_step.sh): and their smoke (sub_MagusPerfectusPhoenixOffLvl<n>)
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 38)  # 38 (reserved with next_step.sh): materials' cull (Droplets, IceShard: stretched quads that face away are not drawn); systems without Play On Awake ("awake": Bomb Blitz' blasts with no smoke).
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 43)  # 43 (reserved with next_step.sh): every tower effect and effect prop, for mods
STEP_VERSIONS["map_editor"] = max(STEP_VERSIONS["map_editor"], 2)  # 2 (reserved with next_step.sh): the pets as props, for mods
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 42)  # 42 (reserved with next_step.sh): Animators on the real clock (UnscaledTime)
STEP_VERSIONS["pending_models"] += 1  # the Wizard Paragon's look while Arcane Metamorphosis is on (WingsMagusPerfectusLvl1-5, models/extra)
STEP_VERSIONS["bloon_models"] += 1  # Long Arm of Light's red beams (build_display_plan.py takes them from game.json)
STEP_VERSIONS["bloon_models"] = max(STEP_VERSIONS["bloon_models"], 20)  # 20 (reserved with next_step.sh): the Diamondback's tiers, segments and diamond bloons
STEP_VERSIONS["bloon_models"] = max(STEP_VERSIONS["bloon_models"], 22)  # 22 (reserved): boss_export 7, the nodes scripts turn (the Diamondback's propellers and sand)
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 41)  # 41 (reserved with next_step.sh): the Diamondback's repair effect (DiamondbackRepairFx)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 184)  # 184 (reserved with next_step.sh): Diamondback in bosses.json, leakDamageSet
STEP_VERSIONS["ingame_ui"] = max(STEP_VERSIONS["ingame_ui"], 14)  # 14 (reserved with next_step.sh): the boss bar's Animators and immunity badges
STEP_VERSIONS["ingame_ui"] = max(STEP_VERSIONS["ingame_ui"], 15)  # 15 (reserved with next_step.sh): graphics masks leave alone (m_Maskable 0)
STEP_VERSIONS["ingame_ui"] = max(STEP_VERSIONS["ingame_ui"], 16)  # 16 (reserved with next_step.sh): BlackBars, the wood around the UI rect
STEP_VERSIONS["ingame_ui"] = max(STEP_VERSIONS["ingame_ui"], 17)  # 17 (reserved with next_step.sh): the ability bar's Animators
STEP_VERSIONS["extended_towers"] = max(STEP_VERSIONS["extended_towers"], 16)  # 16: the 48 displays no tower plans (lightning bolts of the Druid, Skywarden, Geraldo, Corvus and Dan D; Spikeageddon's balls; the Spike Factory paragon's small spikes)
STEP_VERSIONS["extended_towers"] = max(STEP_VERSIONS["extended_towers"], 17)  # 17 (reserved with next_step.sh): Etienne's drone lights, exported empty before
STEP_VERSIONS["extended_towers"] = max(STEP_VERSIONS["extended_towers"], 18)  # 18 (reserved with next_step.sh): drop_camera_offsets
STEP_VERSIONS["pending_models"] += 1  # their places in sorting.json
STEP_VERSIONS["pending_models"] += 1  # the Bloon Traps' states (open, closed)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 181)  # 181 (reserved with next_step.sh): eat.states (Bloon Traps open and close)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 187)  # 187 (reserved with next_step.sh): additional charges of abilities, chance freezes, ignoreStun and income sets (Mod Editor mods)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 192)  # 192 (reserved with next_step.sh): tick_fx, the effect of each tick of a burn (Sticky Bomb, Mod Editor mods)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 191)  # 191 (reserved with next_step.sh): the Tack Shooter's shop icon
# The boss screen's 3D scenes (models/boss_worlds, effects/world_*) and titles (ui/prefabs/<Boss>Title.json).
STEP_VERSIONS["social"] += 1
# Boss Challenge's records: the number-of-players icons (ui/boss_ui/CoopBest<n>Player.png).
STEP_VERSIONS["social"] += 1
STEP_VERSIONS["languages"] += 1  # the fonts' own letter spacing (normalSpacingOffset)
STEP_VERSIONS["languages"] += 1  # the letters' own sizes, their pairs (kerning)
STEP_VERSIONS["gpu_assets"] = max(STEP_VERSIONS["gpu_assets"], 16)  # 16 (reserved with next_step.sh): tweens.json by each part's path (blimp overlays, raised blimps, potions had none), models/extra too
STEP_VERSIONS["gpu_assets"] = max(STEP_VERSIONS["gpu_assets"], 17)  # 17 (reserved with next_step.sh): tweens.json "fly", the Sniper's supply planes (CustomFlyoverAnimator)
STEP_VERSIONS["gpu_assets"] = max(STEP_VERSIONS["gpu_assets"], 18)  # 18 (reserved with next_step.sh): the same for their tweens.json
STEP_VERSIONS["map_props"] = max(STEP_VERSIONS["map_props"], 12)  # 12 (reserved with next_step.sh): motion.json "scripts" (windmills, boats, flowers, hedge leaves, Spillway's barrel) and "slots"
STEP_VERSIONS["gpu_assets"] = max(STEP_VERSIONS["gpu_assets"], 19)  # 19 (reserved with next_step.sh): tweens.json "kept", clocks that go on when a display is used again
STEP_VERSIONS["social"] += 1  # the boss scenes' fog, outlines, rocks and ghosts
STEP_VERSIONS["builtin_ui_sprites"] += 1  # the lists' and banners' soft edges (RectMask2D m_Softness) in the existing UI dumps
STEP_VERSIONS["frontend"] += 1  # DanDMonke's second form: its portrait and level abilities (ui/hero_skins, hero_data.json, hero_levels.json)


def drop_old_game_exports(c):
    """After a BTD6 update: remove models, maps and audio, which exporters keep when they already
    exist, so they are made again from the new game instead of staying on the old version.
    Everything else is overwritten by its step. Refuses links, as cleanup_bundle_cache does."""
    is_link = lambda path: path.is_symlink() or getattr(path, "is_junction", lambda: False)()
    if is_link(c.out):
        return
    for name in ("models", "maps", "audio"):
        folder = c.out / name
        if folder.is_dir() and not is_link(folder):
            shutil.rmtree(folder)
            print(f"== {name}: re-exporting from the updated game", flush=True)


def cleanup_bundle_cache(c):
    """Remove only this install's regenerable decompression cache, after success.

    Preserve caches on interrupted/partial runs. Refuse links/junctions, including
    nested ones, before removing anything. Never follow a path outside the output.
    """
    cache = c.out / "_bundle_cache"
    if not cache.exists():
        return 0
    is_link = lambda path: path.is_symlink() or getattr(path, "is_junction", lambda: False)()
    base = c.out.resolve()
    if is_link(c.out) or is_link(cache) or cache.resolve().parent != base or cache.resolve().name != "_bundle_cache":
        print("== retaining bundle cache: unexpected linked cache path", flush=True)
        return 0
    try:
        size = 0
        for directory, folders, files in os.walk(cache, followlinks=False):
            for name in folders + files:
                entry = Path(directory) / name
                if is_link(entry):
                    print("== retaining bundle cache: linked cache entry", flush=True)
                    return 0
            for name in files:
                size += (Path(directory) / name).stat().st_size
        shutil.rmtree(cache)
    except OSError as error:
        # A virus scanner may temporarily hold a cached file. Extraction itself succeeded.
        print(f"== bundle cache cleanup deferred ({type(error).__name__}); next full run will retry", flush=True)
        return 0
    print(f"== removed {size / 1e9:.2f} GB of temporary bundle data", flush=True)
    return size


# Everything setup makes in local_extracted (and nothing the player or the game writes there).
GENERATED_FOLDERS = ("audio", "bloon_displays", "data", "decoded", "decoded_mk", "display_plans", "effects",
                     "engine_data", "fonts", "game", "game_model", "map_editor", "maps", "models", "shaders",
                     "sprites", "text", "ui")
GENERATED_FILES = ("all_container_paths.json", "cab_index.json", "asset_references_paths.json", "game_version.json",
                   "catalog_guids.json", "catalog_paths.json", "catalog_audio.json", "catalog_prefabs.json", "catalog_sprites.json",
                   "catalog_sprite_paths.json", "hosted_data_applied.json", "relink_manifest.json", "known_paths.json",
                   "relink_report.json", ".extract_state.json", ".extract_stamps.json", ".extract_files.json", ".extract_list_key",
                   ".extract_sums", ".extract_damaged", ".extract_no_plans", ".extract_lost_sizes")
# What the game writes there for the player (renderer: saved_games, tower XP, presets, favourites...).
PLAYER_FILES = ("settings*.json", "local-profile*.json", "tower-xp*.json", "custom_presets*.json",
                "community_favourites.json", "player-name.json", "mod_shaders_hang.json", "custom_avatar.png", "custom_banner.png")
PLAYER_FOLDERS = ("saved-games", "online")


def outdated(previous, fp):
    """Whether this data was made by other export tools or from another game build: some step's
    recorded version isn't today's. (hosted_data's is the pack's own: a new pack is laid over the
    install as it is, unless its display plans name other models: data_pack.plans_changed.)"""
    done = previous.get("done") if isinstance(previous, dict) else None
    if not isinstance(done, dict) or not done:
        return False
    return previous.get("fingerprint") != fp or any(STEP_VERSIONS.get(n) != v for n, v in done.items() if n != "hosted_data")


def is_checkout(root):
    """A developer's copy of the repository, whose local_extracted also holds research data."""
    return (root / "Cargo.toml").exists() or (root / ".git").exists()


def start_clean(c, state_file, fp):
    """On a player's install, data from other tools or another game build is exported again from
    nothing: exporters keep files that already exist (an interrupted setup resumes that way), so
    re-running single steps left players with the old version's effects, models and portraits, and
    with files the new version no longer has. True when the old data was removed."""
    try:
        previous = json.loads(state_file.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        previous = None
    # (An update starts from a copy of the installed data. When nothing says which version made it, it is as good as old.)
    unknown = not (isinstance(previous, dict) and isinstance(previous.get("done"), dict) and previous["done"]) \
        and c.root.name == "payload" and any((c.out / n).is_dir() for n in GENERATED_FOLDERS)
    if is_checkout(c.root) or previous is None and not unknown:
        return False
    is_link = lambda path: path.is_symlink() or getattr(path, "is_junction", lambda: False)()
    if is_link(c.out):
        return False
    if not unknown and not outdated(previous, fp):
        import data_pack
        done = previous.get("done") if isinstance(previous, dict) else None
        if not data_pack.plans_changed(c.out, done.get("hosted_data") if isinstance(done, dict) else None):
            return False
        print("== the new game data names other models", flush=True)
    print("== this version's data differs: exporting all of it again", flush=True)
    remove_generated(c)
    return True


def remove_generated(c):
    """Everything setup made, and nothing of the player's."""
    is_link = lambda path: path.is_symlink() or getattr(path, "is_junction", lambda: False)()
    # (First the mark of a finished setup, so a half-removed tree is never taken for one.)
    (c.out / "assets_version.json").unlink(missing_ok=True)
    for folder in [c.out / n for n in GENERATED_FOLDERS] + [c.root / "research/dumps"]:
        if folder.is_dir() and not is_link(folder):
            shutil.rmtree(folder)
    for name in GENERATED_FILES:
        (c.out / name).unlink(missing_ok=True)


def rebuild_asked(c, fp):
    """Repair RustTD6 found nothing wrong and the player asked for all files anew (a file wrong from the start has the
    right checksum). The note goes last: cut short while removing, the next run removes the rest."""
    note = c.out / REBUILD
    if not note.is_file() or is_checkout(c.root):
        return
    if why := why_not_from_nothing(c, fp, ()):
        note.unlink()
        sys.exit(why)
    print("== asked for: preparing everything from nothing", flush=True)
    remove_generated(c)
    note.unlink()


def why_not_from_nothing(c, fp, names):
    """Why a clean setup can't be started for `names` (None: it can): never twice for the same file, and nothing is
    removed unless BTD6 is whole and the disk has room."""
    import old_launcher
    if set(names) & set(install_check.load(c.out / STARTED_OVER).get(build_id(c), ())):
        return "Preparing everything from nothing was tried before."
    if changed := game_changed(c, fp):
        return changed
    need = max(3, round(old_launcher.EXPORT_GB - old_launcher.folder_gb(c.out)))
    free = shutil.disk_usage(c.out).free / 2**30
    return f"Everything must be prepared again for it: that needs {need} GB of free disk space, and {free:.1f} GB are free." if free < need else None


def from_nothing(c, state, sizes, names):
    """The last way to a file that its steps don't make again in this install: a clean setup, once (noted first)."""
    print("== some files can't be made again on their own: preparing everything from nothing", flush=True)
    noted = install_check.load(c.out / STARTED_OVER).get(build_id(c), [])
    atomic_write(c.out / STARTED_OVER, json.dumps({build_id(c): sorted({*noted, *names})}))
    remove_generated(c)
    state["done"].clear()
    sizes.clear()


def carry_player_files(c):
    """An update is prepared in <install>/update/payload, which then replaces the install's
    local_extracted whole. The launcher that does this carries over only settings, the profile,
    the name and online/ (all releases up to 0.876): saved games, Monkey XP, presets and
    favourites are copied here."""
    if c.root.name != "payload" or c.root.parent.name != "update":
        return
    old = c.root.parent.parent / "local_extracted"
    if not old.is_dir():
        return
    for pattern in PLAYER_FILES:
        for path in old.glob(pattern):
            if path.is_file() and not path.is_symlink():
                shutil.copy2(path, c.out / path.name)
    for name in PLAYER_FOLDERS:
        if (old / name).is_dir() and not (old / name).is_symlink():
            shutil.copytree(old / name, c.out / name, dirs_exist_ok=True)


def remove_shipped_strays(c):
    """The files the data packs up to 0.876 put into installs by mistake (their maker's saved game,
    settings backup, dumps), while they are still exactly as published: see
    data_pack.remove_shipped (never in a checkout; player-like files are moved, not deleted)."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import data_pack
    deleted, moved = data_pack.remove_shipped(c.out)
    if deleted or moved:
        print(f"== files an earlier data pack had added by mistake: {deleted} deleted, {moved} moved to "
              f"{data_pack.aside_folder(c.out).name}", flush=True)


def read_index(path):
    """The container index ({path: bundle}), None when absent or unreadable."""
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None


def fingerprint(c):
    """The game build: an update re-runs every step."""
    h = hashlib.sha256()
    for f in [c.game / "GameAssembly.dll", c.meta]:
        st = f.stat(); h.update(f"{f.name}:{st.st_size}:{int(st.st_mtime)}".encode())
    return h.hexdigest()


def asset_revision():
    """Release contract: bump a step version when its required output changes."""
    return hashlib.sha256(json.dumps(STEP_VERSIONS, sort_keys=True).encode("utf-8")).hexdigest()


def game_problem(c):
    """Why setup can't read this BTD6 folder (None: it can). A folder Steam is still downloading or
    updating has GameAssembly.dll but not yet the files setup reads first."""
    if not (c.game / "GameAssembly.dll").is_file():
        return f"Not a BTD6 install: {c.game}"
    needed = [(c.meta, c.meta.is_file()), (c.aa.parent.parent / "catalog.bin", (c.aa.parent.parent / "catalog.bin").is_file()),
              (c.aa, any(c.aa.glob("*.bundle")) if c.aa.is_dir() else False)]
    missing = [str(path.relative_to(c.game)).replace(os.sep, "/") for path, there in needed if not there]
    if missing:
        return (f"BTD6's files are incomplete in {c.game} (missing: {', '.join(missing)}). "
                "Let Steam or Epic finish downloading BTD6, or have it verify the game's files, then try again.")
    return None


def game_changed(c, fp):
    """Why what setup read can't be used: BTD6 was updated, repaired or removed while it was read (None: it
    wasn't). The next run sees the other build and starts over."""
    try:
        same = fingerprint(c) == fp
    except OSError:
        same = False
    if same and not game_problem(c):
        return None
    return (f"BTD6's files are incomplete in {c.game} (they changed while setup was reading them). "
            "Let Steam or Epic finish updating BTD6, then try again.")


def failure_cause(lines):
    """The line of a failed exporter's output that says why: its last "SomethingError: ..." line."""
    for line in reversed(list(lines)):
        name = line.split(":")[0]
        if " " not in name and name.endswith(("Error", "Exception")) and "CalledProcessError" not in name:
            return line
    return ""


def raise_open_file_limit():
    """macOS allows 256 open files per process by default and Linux often 1024; reading the game's
    bundles opens far more. Raise this process's limit (its workers inherit it) as far as the system
    allows. Windows has no such limit."""
    if os.name != "posix":
        return
    import resource
    soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
    for want in (65536, 24576, 10240, 4096):
        if hard != resource.RLIM_INFINITY:
            want = min(want, hard)
        if want <= soft:
            return
        try:
            resource.setrlimit(resource.RLIMIT_NOFILE, (want, hard))
            return
        except (ValueError, OSError):
            continue


def forget_missing_outputs(c, state):
    """A step whose files later steps read must have them, whatever the checkpoint says: an update's
    staged tree is seeded from the installed one by a fixed list (an older launcher's seed_assets)
    that left out the catalogs, so game_data, re-run for its new version, found no prefab names and
    wrote null placement effects, which the game can't load (crash on start, 0.742)."""
    for name, outputs in STEP_OUTPUTS.items():
        if name in state["done"] and any(output_missing(c, o) for o in outputs):
            print(f"== {name}: its files are missing; preparing it again", flush=True)
            state["done"].pop(name)


def only_run(only, stamps, fp, names):
    """The steps an `--only` run runs (empty without --only): the ones named, and before them any
    input of theirs (STEP_INPUTS) whose files were made from another game build or nobody knows
    which (`stamps`: each step's build, kept through --force, which only forgets the checkpoint).
    `--only game_data` after an update otherwise built game.json from the previous build's decoded
    model and container index (58.2: the Bloonscrapper's 58.1 camo, an icon path the old index put in
    the wrong bundle). An unknown step name stops setup with the list."""
    for n in only or []:
        if n not in names:
            sys.exit(f"unknown step {n}; steps: {', '.join(names)}")
    run = set(only or [])
    for n in only or []:
        for need in STEP_INPUTS.get(n, ()):
            if need not in run and stamps.get(need) != fp:
                print(f"== {n}: {need} is from another game build (or unknown); preparing it first", flush=True)
                run.add(need)
    for n in list(run):
        run.update(RERUN_AFTER.get(n, ()))
    return run


# Without what these make nothing else works, whatever BTD6 it is.
BORDERS = "sprites/MenuChrome/_borders.json"
STARTED_OVER = ".extract_started_over"  # {build: [files a clean setup was started for]}: once each, whatever comes of it
REBUILD = ".extract_rebuild"  # written by the launcher (main.rs REBUILD): the player asked for every file anew
COMPARE = ".extract_compare"  # there: the files' contents are still to be compared (setup changed some; launcher main.rs: Repair by hand)
COMPARED = ".extract_compared"  # what came of it, for the launcher: {"remade": n, "differ": n, "note": a line for the player}
ACCEPTED = ".extract_accepted"  # {list's key: {name: fingerprint}}: made again and still other than the release's, so left as they are
DIFFERS = ".extract_differs"  # how many, which kinds and the first names, for a crash report (launcher crash_report.rs)
LOST_SIZES = ".extract_lost_sizes"  # {build: {name: size}}: what the files a repair makes again were
RUN_REPORTS = ("relink_report.json",)  # (what the last run did: other contents after another run)
WAY_OUT = ("Make room on the disk, pause the virus scanner, and try again. If that doesn't help, run Repair RustTD6 or "
           "install RustTD6 again, and ask for help on Discord (discord.gg/5QGNUVRWfX) with setup.log.")
ESSENTIAL = ("cab_index", "container_index", "catalogs", "sprites", "tower_models", "finish", "gpu_assets", "dedupe", "pack_storage",
             "hosted_data")
# What an exporter says when the game's own content isn't what it knows. Not here: memory, the disk, a
# refused file, a stopped program; those stop setup, and "Try again" goes on from there.
CONTENT_ERRORS = ("KeyError", "ValueError", "IndexError", "TypeError", "AttributeError", "AssertionError", "StopIteration",
                  "LookupError", "FileNotFoundError", "NotImplementedError", "struct.error", "UnicodeDecodeError")


def go_on_without(c, name, error):
    """With a BTD6 newer than RustTD6 knows (the launcher's RRBTD6_NEWER_BTD6: its version), a step that can't
    read something new is left out and setup goes on: True. Its data comes from the hosted pack (the rules are
    the pack's anyway), its art is missing until RustTD6 knows that version; the step stays unfinished, so the
    next update runs it again."""
    newer = os.environ.get("RRBTD6_NEWER_BTD6")
    said = (getattr(error, "cause", "") or f"{type(error).__name__}: {error}").removeprefix("Error: ")
    if not newer or name in ESSENTIAL or isinstance(error, ShortOfMemory) or not said.split(":")[0].endswith(CONTENT_ERRORS):
        return False
    import data_pack
    pack = data_pack.ensure_pack(c.out)
    if pack is None:
        return False
    data_pack.lay(pack, c.out)
    print(f"WARNING {name}: BTD6 {newer} has something here this RustTD6 can't read yet ({said[:200]}); going on without it", flush=True)
    return True


def record_path(c):
    return c.out / install_check.RECORD


def scan_outputs(c):
    return install_check.scan(c.out, GENERATED_FOLDERS, [n for n in GENERATED_FILES if not n.startswith(".")])


def build_id(c):
    """Which BTD6 build and which step versions the release list is for (no times: the same on every
    computer). A list left over from another version is then no list at all."""
    return f"{(c.game / 'GameAssembly.dll').stat().st_size}:{c.meta.stat().st_size}:{asset_revision()}"


def release_list(c):
    return install_check.load_list(c.root / "tools" / install_check.LIST, build_id(c))


def seed_record(c):
    """An install made before the record: the release list says whose each file there is."""
    listed = release_list(c)
    if listed and not record_path(c).is_file():
        empty = set(install_check.load_list(c.root / "tools" / install_check.LIST, build_id(c), "empty"))
        record = install_check.seeded(scan_outputs(c), listed, empty)
        atomic_write(record_path(c), json.dumps(record))


def broken_files(c):
    """{step: [names]} of this install's missing or damaged files (hosted data: its pack's own)."""
    record = install_check.load(record_path(c))
    found = scan_outputs(c)
    elsewhere = set(install_check.load_list(c.root / "tools" / install_check.LIST, build_id(c), "elsewhere"))
    bad = install_check.problems(found, record, {n: step for n, step in release_list(c).items() if n not in elsewhere})
    bad.pop("hosted_data", None)
    for step, names in install_check.changed_contents(c.out, found, record).items():
        bad[step] = sorted(set(bad.get(step, [])) | set(names))
    return bad


def is_damaged(c, state, bad):
    """Whether a finished install, made by these very steps from this BTD6, lost files: no update, no setup cut short."""
    return bool(bad) and record_path(c).is_file() and (c.out / "assets_version.json").is_file() and c.root.name != "payload" \
        and not is_checkout(c.root) and not outdated(state, state["fingerprint"])


def sizes_of(c, state, bad):
    """{name: size} of a damaged install's lost data files, as its setup made them: made again, they can't be smaller.
    (The release list has no sizes: they aren't the same on every system.) Kept on disk until a setup ends well: one cut
    short leaves other sizes in the record, of files the last steps hadn't packed (847 whole files counted as short)."""
    record, kept = install_check.load(record_path(c)), install_check.load(c.out / LOST_SIZES).get(build_id(c), {})
    if any(state["done"].get(s.__name__) != STEP_VERSIONS[s.__name__] for s in STEPS if s.__name__ != "hosted_data"):
        return kept
    return kept | {n: record[n][1] for names in bad.values() for n in names if ".json" in n and n in record and n not in RUN_REPORTS}


def still_broken(c, sizes):
    """What is wrong after the steps ran: broken_files, and those of `sizes` that came back with less in them (a file
    that steps add to, as they make other files that were still there)."""
    bad, record = broken_files(c), install_check.load(record_path(c))
    for name, size in sizes.items():
        if name in record and record[name][1] < size and name not in bad.get(record[name][0], ()):
            print(f"== {name} came back with {record[name][1]} of {size} bytes", flush=True)
            bad.setdefault(record[name][0], []).append(name)
    return bad


class Comparing:
    """The files' contents against the release's (content_check.py), at the end of a setup that changed some, and whenever
    Repair is started by hand. `wrong()` says which to make again; what still differs then is noted and left."""

    def __init__(self, c, fresh):
        self.c, self.contents, self.remade, self.note = c, content_check.Contents(c.out), set(), ""
        self.fresh, self.rounds, self.left = fresh, 0, 0
        self.listed = {} if is_checkout(c.root) or not (c.out / COMPARE).is_file() else content_check.load(c.root / "tools" / content_check.LIST)
        self.on = bool(self.listed)

    def possible(self):
        """Only for the BTD6 the list was made from: another one's files are its own."""
        key, mine = self.listed.get("key"), content_check.key_of(self.c.out, asset_revision(), self.c.root)
        if mine and key and mine["btd6"] != key["btd6"]:
            number = lambda v: [int(n) for n in re.findall(r"\d+", v)]
            kind = "newer" if number(mine["btd6"]) > number(key["btd6"]) else "older"
            self.note = f"Your BTD6 ({mine['btd6']}) is {kind} than the one this version was made for ({key['btd6']}), so the files weren't compared with it. You can play."
        elif mine != key:
            print("WARNING: tools/content_list.json.gz was made by other tools: not compared", flush=True)
        return mine is not None and mine == key

    def wrong(self, may_start_over):
        """{step: [names]} to make again ({}: done): by their steps (rounds 1), with their folders (2), and in a clean setup
        (3, once per file): a file that steps add to can come back with less. Of an install just made from nothing once only."""
        if not self.on:
            return {}
        if not self.possible():
            self.on = False
            return {}
        began, record = time.time(), install_check.load(record_path(self.c))
        print("== comparing the files with the release's", flush=True)
        show = lambda done, total: print(f"  Comparing: {done} of {total}", flush=True)
        found = {n: s for n, s in scan_outputs(self.c).items() if n in record}
        wrong = content_check.differing(self.contents, found, self.listed, show)
        noted = install_check.load(self.c.out / ACCEPTED)
        key = json.dumps(self.listed["key"], sort_keys=True)
        accepted = noted.get(key, {})
        new = {n: v for n, v in wrong.items() if accepted.get(n) != (v or "")}
        print(f"== compared {len(found)} files: {len(wrong)} differ, {len(new)} not seen before ({time.time() - began:.0f}s)", flush=True)
        # (All just made from nothing, and many differ: this computer makes them so, and would again.)
        again = len(new) <= content_check.MANY and self.rounds < 1 if self.fresh else self.rounds < 2 or self.rounds == 2 and may_start_over(sorted(new))
        if new and again:
            self.rounds += 1
            self.remade |= set(new)
            bad = {}
            for name in sorted(new):
                bad.setdefault(record[name][0], []).append(name)
            return bad
        # (For the log, and for the launcher's crash report: whether it is this computer's way or a fault of ours.)
        if wrong:
            kinds = {}
            for name in wrong:
                kind = name.split("/")[0] + "/*." + install_check.plain(name).rsplit("/", 1)[-1].split(".", 1)[-1]
                kinds[kind] = kinds.get(kind, 0) + 1
            told = [f"{len(wrong)} of {len(found)} files differ from the release's: " + ", ".join(f"{n} {kind}" for kind, n in sorted(kinds.items(), key=lambda i: -i[1])[:20]), *sorted(wrong)[:50]]
            print("\n".join(f"NOTE: {line}" for line in told), flush=True)
            atomic_write(self.c.out / DIFFERS, "\n".join(told) + "\n")
        else:
            (self.c.out / DIFFERS).unlink(missing_ok=True)
        self.left = len(wrong)
        self.remade -= set(wrong)
        atomic_write(self.c.out / ACCEPTED, json.dumps({key: {n: v or "" for n, v in sorted(wrong.items())}}))
        if wrong:
            self.note = f"{len(wrong)} {'file differs' if len(wrong) == 1 else 'files differ'} from the expected ones. You can play."
        if len(wrong) > content_check.MANY:
            self.note += " If the game looks wrong, let Steam check BTD6's files (Properties > Installed Files), then start Repair RustTD6 again."
        self.on = False
        return {}

    def finish(self):
        if self.note:
            print(f"NOTE: {self.note}", flush=True)
        if (self.c.out / COMPARE).is_file():
            atomic_write(self.c.out / COMPARED, json.dumps({"remade": len(self.remade), "differ": self.left, "note": self.note}))
            (self.c.out / COMPARE).unlink()


def drop_made_extras(c, before):
    """Files a repair made that no fresh install has and this one (`before`: its names) hadn't: an exporter going over
    everything again meets what later steps made, and made ten Christmas effects more (2026-12-31). Out of the record, they
    go with remove_stale_files."""
    listed, record = release_list(c), install_check.load(record_path(c))
    if not listed or not before:
        return
    known = {install_check.same(n) for n in listed} | {install_check.same(n) for n in before}
    new = [n for n in record if "/" in n and not n.startswith(install_check.BY_CONTENT) and install_check.same(n) not in known]
    if new:
        atomic_write(record_path(c), json.dumps({n: entry for n, entry in record.items() if n not in set(new)}))


def remove_stale_files(c, state, names):
    """After a setup that finished every step, on a player's install: files in the generated folders
    that no fresh install has and this one's record doesn't know (an older version's models) go."""
    if is_checkout(c.root) or any(state["done"].get(n) != STEP_VERSIONS[n] for n in names):
        return
    listed = release_list(c)  # ({} unless made for this BTD6 build and these step versions)
    record = install_check.load(record_path(c))
    found = install_check.scan(c.out, GENERATED_FOLDERS, [], unfinished=True)
    removed, kept = install_check.tidy(c.out, GENERATED_FOLDERS, found, record, listed)
    for name in removed:
        print(f"== removed a file no longer used: {name}", flush=True)
    if kept:
        print(f"NOTE: {len(kept)} files no fresh install has are too many to remove, e.g. {', '.join(kept[:5])}", flush=True)


def writers_of(c):
    """{plain name: [steps]} of the files more than one step writes: seen by the release's setup, and by this install's own
    (steps it didn't run lately are missing there). None: nobody noted them (0.876, a list for another BTD6)."""
    writers = install_check.load_list(c.root / "tools" / install_check.LIST, build_id(c), "writers")
    own = c.out / install_check.WRITERS
    if not writers and not own.is_file():
        return None
    writers = {name: list(steps) for name, steps in writers.items()}
    for name, steps in install_check.load(own).items():
        writers[name] = writers.get(name, []) + [s for s in steps if s not in writers.get(name, [])]
    return writers


def made_on_the_side(c, state, bad):
    """Files that come only with others, which the exporters keep and so wouldn't make again (found by taking half of all
    such files away, 2026-12-31):
    - a translated shader (shaders/) and a shared texture come with each model drawn with them: one such model goes, whole;
    - a map's picture comes with its map.json;
    - MenuChrome/_borders.json holds a line per sprite, added with its picture: made again without them it had 47 of 597;
    - a menu sprite or portrait isn't exported when a later step of the setup before put one of its name in another folder.
    (Not models/extra/index.json: made again it lacks the models that are there, and with those gone too, the ones whose
    name has an effect by now. It comes back smaller, and the clean setup does it.)"""
    files = {n for names in bad.values() for n in names}
    record = install_check.load(record_path(c))

    def also(wanted):
        for name, (step, _) in record.items():
            if name not in files and wanted(name):
                files.add(name)
                bad.setdefault(step, []).append(name)
    menu = BORDERS.rsplit("/", 1)[0] + "/"
    if BORDERS in files:
        also(lambda n: n.startswith(menu))
    sprites = {n.rsplit("/", 1)[1] for n in files if n.startswith((menu, "ui/portraits/_named/"))} - {"_borders.json"}
    if sprites:
        also(lambda n: n.startswith("sprites/") and n.rsplit("/", 1)[1] in sprites)
    maps = {n.rsplit("/", 1)[0] + "/map.json" for n in files if n.startswith("maps/") and n.count("/") == 2 and n.endswith(".png")}
    if maps:
        also(lambda n: n in maps)
    shared = install_check.BY_CONTENT
    lost = {n.removeprefix("shaders/") for n in files if n.startswith("shaders/")}
    textures = {n.removeprefix(shared).split(".")[0] for n in files if n.startswith(shared)}
    lost |= {name for name in textures if not (c.out / f"{shared}{name}.png").is_file()}
    if not lost:
        return
    known, users = {install_check.plain(n) for n in record}, {}
    for path in (c.out / "models").rglob("*.json"):
        name = path.relative_to(c.out).as_posix()
        if path.name in ("meta.json", "rig.json") and (folder := model_folder(name, known)):
            found = re.findall(r'"shader_file":\s*"([^"]+)"|shared_textures/([0-9a-f]{64})\.', path.read_text(encoding="utf-8", errors="replace"))
            for what in lost & {a or b for a, b in found}:
                users.setdefault(what, set()).add((path.stat().st_size, name))
    if users:
        forget_folders(c, state, {"": [min(names)[1] for names in users.values()]})


def forget_broken(c, state, bad):
    """The steps that made missing or damaged files run again (the steps over everything with them:
    run_steps). The damaged files go first: an exporter keeps what is already there. A file several steps write needs
    them all: the record names only the last one, which reads what the ones before it made (sprite_displays.json)."""
    bad = {name: list(files) for name, files in bad.items()}
    made_on_the_side(c, state, bad)
    writers = writers_of(c) if bad else {}
    if writers is None:  # (Any step may be needed then: all go over the files again, keeping what is there.)
        writers = {}
        state["done"].clear()
    for name, files in sorted(bad.items()):
        for file in files:
            (c.out / file).unlink(missing_ok=True)
            for step in writers.get(install_check.plain(file), ()):
                state["done"].pop(step, None)
        print(f"== {name}: {len(files)} of its files are missing or damaged ({files[0]}); preparing it again", flush=True)
        state["done"].pop(name, None)


def take_back_cut_short(c):
    """The step a killed or failed setup was in: what it had already rewritten is no damage (install_check.adopt)."""
    note = c.out / install_check.RUNNING
    try:
        step, since = note.read_text(encoding="utf-8").strip(), note.stat().st_mtime_ns
    except (OSError, ValueError):
        return
    record, found = install_check.load(record_path(c)), scan_outputs(c)
    names = install_check.adopt(c.out, record, found, since, step)
    if names:
        damaged = c.out / install_check.DAMAGED
        if damaged.is_file():  # (The launcher compared them with the sums of before.)
            left = set(damaged.read_text(encoding="utf-8").splitlines()) - set(names)
            atomic_write(damaged, "\n".join(sorted(left)))
        print(f"== {step} was cut short; {len(names)} files it had rewritten are kept", flush=True)
    atomic_write(record_path(c), json.dumps(record))
    if names and (c.out / install_check.SUMS).is_file():
        install_check.write_sums(c.out, found, record, only=names)
    note.unlink()


def model_folder(name, known):
    """The folder an exporter makes as one that holds `name` (an effect, a projectile, a tier, a base model), or None.
    `known`: every file's plain name."""
    p = name.split("/")
    if p[0] == "effects" and len(p) > 2:
        return "/".join(p[:2])
    if p[0] != "models" or len(p) < 3:
        return None
    if f"models/{p[1]}/meta.json" in known:  # a tower's or map's own model; its tiers/ are models of their own
        return "/".join(p[:4]) if p[2] == "tiers" and len(p) > 4 else None if p[2] == "tiers" else "/".join(p[:2])
    return "/".join(p[:3]) if len(p) > 3 else None


def forget_folders(c, state, bad):
    """For files still wrong after the steps that made them ran again: most exporters keep a model or effect whose
    folder or description is there, so the whole folder goes, and every step that makes some of its kind runs again
    (which of them makes this one can hang on what was there: a setup stopped near its end, 2026-12-31)."""
    record = install_check.load(record_path(c))
    known = {install_check.plain(n) for n in record} | {n for files in bad.values() for n in files}
    folders = {f for files in bad.values() for n in files if (f := model_folder(n, known))}
    kinds = {f if f.count("/") == 1 and f.startswith("models/") else f.rsplit("/", 1)[0] for f in folders}
    for name, entry in record.items():
        folder = model_folder(name, known)
        if folder and (folder in kinds or folder.rsplit("/", 1)[0] in kinds - {"models"}):
            state["done"].pop(entry[0], None)
    # (What is drawn beside an extra model or a sub-tower, sub_<model>, is made by looking at the model: again too.)
    beside = {f"effects/sub_{f.rsplit('/', 1)[1]}" for f in folders if f.startswith(("models/extra/", "models/subtowers/"))}
    for name, entry in record.items():
        if name.startswith("effects/sub_") and name.rsplit("/", name.count("/") - 1)[0] in beside:
            state["done"].pop(entry[0], None)
    folders |= beside
    for folder in sorted(folders):
        if (c.out / folder).is_dir():
            if folder.count("/") == 1 and folder.startswith("models/"):
                clear_model(c.out / folder)
            else:
                shutil.rmtree(c.out / folder, ignore_errors=True)


def run_steps(c, steps, state, state_file, stamps, stamps_path, fp, only, run):
    """Runs the steps that need it, in order, checkpointing after each: a step already prepared at its
    STEP_VERSIONS number is skipped (without --only); before a step, the clean-ups an older version
    of it needs, unpacking packed files, and forgetting the final steps (POST_STEPS, then dedupe and
    pack_storage) that must run again over its new files; after it, the checkpoint (`state`) and the
    build it was made from (`stamps`). With --only, just `run`'s steps (see only_run). Separate from
    main() so the scheduling can be tested without the game (tools/tests/test_setup_steps.py)."""
    names = [s.__name__ for s in steps]
    split = False
    for step in steps:
        name = step.__name__
        if only and name not in run:
            continue
        if not only and state["done"].get(name) == STEP_VERSIONS[name]:
            print(f"== {name}: already prepared", flush=True)
            c.progress.complete(name, skipped=True)
            continue
        if name not in ("pack_storage", "hosted_data") and has_packed(c):
            # Exporters read and overwrite the originals: unpack the zstd copies first (verified; the
            # last step packs them again). Hard links are made again by dedupe.
            c.py("tools/assets/pack_storage.py", "--unpack", c.out)
            state["done"].pop("pack_storage", None)
            state["done"].pop("dedupe", None)
            atomic_write(state_file, json.dumps(state))
        if name == "tower_models" and not only and state["done"].get(name, 2) < 2:
            drop_vertex_frame_models(c)
        if name == "tower_models" and not only and state["done"].get(name, 3) < 3:
            drop_outline_models(c)
        if name == "rounds_maps" and not only and state["done"].get(name, 3) < 3:
            drop_map_models(c)
        if name == "rounds_maps" and not only and state["done"].get(name, 7) < 7:
            drop_castle_revenge_map(c)
        if name == "rounds_maps" and not only and state["done"].get(name, 8) < 8:
            drop_rotated_maps(c)
        if name == "rounds_maps" and not only and state["done"].get(name, 9) < 9:
            drop_sold_anim_maps(c)
        if name == "rounds_maps" and not only and state["done"].get(name, 11) < 11:
            drop_event_object_maps(c)
        if name == "rounds_maps" and not only and state["done"].get(name, 12) < 13:
            drop_inactive_area_maps(c)
            drop_maps_without_point_ids(c)
        if name == "rounds_maps" and not only and state["done"].get(name, 13) < 14:
            drop_builtin_mesh_maps(c)
        if name == "extended_towers" and not only and state["done"].get(name, 5) < 5:
            drop_skinned_projectiles(c)
        if name == "extended_towers" and state["done"].get(name, 0) < 11:
            drop_scaled_root_sprites(c)
        if name == "extended_towers" and state["done"].get(name, 0) < 18:
            drop_camera_offsets(c)
        if name == "extended_towers" and not only and state["done"].get(name, 10) < 10:
            drop_geraldo_item_models(c)
        if name == "extended_towers" and not only and state["done"].get(name, 14) < 14:
            drop_ray_of_doom_beam(c)
        if name == "particles" and not only and state["done"].get(name, 5) < 5:
            drop_textureless_effects(c)
        if name not in POST_STEPS and name not in ("dedupe", "pack_storage") and not only:
            # The steps that process every earlier step's output (builtin_ui_sprites: every
            # prefab dump's sprites and atlases; finish: animation packing, JSON compaction;
            # gpu_assets: compressed textures; dedupe, below) run again after any earlier
            # one: an update re-running a step otherwise left its new files unlike a fresh
            # install's (unresolved sprites, uncompacted JSON, unpacked animations). Recorded
            # before the step runs, so an interrupted update still runs them next time.
            later = names[names.index(name) + 1:]
            if any([state["done"].pop(t, None) is not None for t in POST_STEPS if t in later]):
                atomic_write(state_file, json.dumps(state))
        if name in POST_STEPS and name not in ("pack_storage", "hosted_data") and not only:
            # A final step running (new files) leaves the sharing and packing after it to run again.
            if any([state["done"].pop(t, None) is not None for t in ("dedupe", "pack_storage")]):
                atomic_write(state_file, json.dumps(state))
        if name not in ("dedupe", "hosted_data") and not split:
            # Exporters overwrite files in place: if an earlier run linked duplicates, give them
            # their own copies first (dedupe links them again at the end).
            if state["done"].pop("dedupe", None) is not None:
                c.py("tools/assets/link_duplicates.py", "--split", c.out)
                atomic_write(state_file, json.dumps(state))
            split = True
        if not only and any([state["done"].pop(t, None) is not None for t in RERUN_AFTER.get(name, ())]):
            atomic_write(state_file, json.dumps(state))
        print(f"== {name}", flush=True)
        c.progress.start(name)
        began = time.time()
        index_before = read_index(c.out / "all_container_paths.json") if name == "container_index" else None
        files_before = scan_outputs(c)
        record = install_check.load(record_path(c))
        running = c.out / install_check.RUNNING
        running.write_text(name, encoding="utf-8")
        try:
            step(c)
        except Exception as error:
            if only or not go_on_without(c, name, error):
                raise
            traceback.print_exc()
            c.progress.complete(name, skipped=True)
            continue
        if index_before is not None and read_index(c.out / "all_container_paths.json") != index_before:
            # Assets moved between bundles (or the index was a previous build's): every later
            # step looked them up there, so each runs again, as after a game update.
            later = [t for t in names[names.index(name) + 1:] if state["done"].pop(t, None) is not None]
            if later:
                print(f"== the container index changed; preparing again: {', '.join(later)}", flush=True)
        check_outputs(c, name)
        files_after, writers = scan_outputs(c), install_check.load(c.out / install_check.WRITERS)
        install_check.note_step(record, files_before, files_after, name, name in POST_STEPS or name == "dedupe", writers)
        atomic_write(c.out / install_check.WRITERS, json.dumps(writers))
        atomic_write(record_path(c), json.dumps(record))
        running.unlink(missing_ok=True)
        if not only and name not in POST_STEPS and name != "dedupe":
            # What this step made again, the later steps that also write it have to go over again.
            also, later = writers_of(c) or {}, names[names.index(name) + 1:]
            again = {t for n, now in files_after.items() if files_before.get(n) != now for t in also.get(install_check.plain(n), ()) if t in later}
            if again := sorted(t for t in again if state["done"].pop(t, None) is not None):
                print(f"== {name} wrote files that these steps add to; preparing them again: {', '.join(again)}", flush=True)
                atomic_write(state_file, json.dumps(state))
        print(f"== {name}: {time.time() - began:.0f}s", flush=True)
        c.note_time(step=name, seconds=round(time.time() - began, 2))
        c.progress.complete(name)
        state["done"][name] = STEP_VERSIONS[name]
        atomic_write(state_file, json.dumps(state))
        stamps[name] = fp
        atomic_write(stamps_path, json.dumps(stamps))


def main():
    if sys.argv[1:] == ["--asset-revision"]:
        print(asset_revision())
        return
    raise_open_file_limit()
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--game", required=True, help="BTD6 install folder")
    ap.add_argument("--root", default=str(Path(__file__).resolve().parents[1]), help="folder holding tools/")
    ap.add_argument("--only", nargs="*", help="run just these steps")
    ap.add_argument("--force", action="store_true", help="ignore recorded progress")
    ap.add_argument("--keep-bundle-cache", action="store_true", help="retain temporary decompressed bundles for exporter development")
    args = ap.parse_args()
    c = Ctx(args.game, args.root)
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import old_launcher
    old = old_launcher.install_being_updated(c.root)
    if not old:
        return run_setup(c, args, None)
    try:
        with old_launcher.awake():
            old_launcher.check_space(c.out)
            run_setup(c, args, old)
    except BaseException as error:
        if not isinstance(error, SystemExit) or error.code not in (None, 0):
            old_launcher.failed(c.out, error)
        raise


def note_run(c, steps):
    """The start of a run in the timing log (one file holds every run of an install), with what the
    launcher downloaded before it (RRBTD6_DOWNLOADS: [[name, seconds, bytes]...])."""
    from assets.model_batch import available_memory, cores
    c.note_time(run=time.strftime("%Y-%m-%d %H:%M:%S"), steps=steps, cores=cores(), threads=os.cpu_count(),
                free_gb=round(available_memory() / (1 << 30), 1))
    try:
        for name, seconds, size in json.loads(os.environ.get("RRBTD6_DOWNLOADS") or "[]"):
            c.note_time(download=name, seconds=seconds, bytes=size)
    except (ValueError, TypeError):
        pass


def run_setup(c, args, old):
    """Every step. `old`: the install an older launcher is updating (tools/old_launcher.py), else None."""
    import old_launcher
    problem = game_problem(c)
    if problem:
        sys.exit(problem)
    c.out.mkdir(parents=True, exist_ok=True)
    install_hook(c.root)
    state_file = c.out / ".extract_state.json"
    fp = fingerprint(c)
    if not args.only:
        rebuild_asked(c, fp)
        start_clean(c, state_file, fp)
    state = {"fingerprint": fp, "done": {}} if args.force else load_state(state_file, fp)
    if not args.only and not args.force:
        try:
            previous = json.loads(state_file.read_text(encoding="utf-8")).get("fingerprint")
        except (OSError, ValueError, AttributeError):
            previous = None
        if previous and previous != fp:
            drop_old_game_exports(c)
    forget_missing_outputs(c, state)
    names = [s.__name__ for s in STEPS]
    stamps_path = c.out / ".extract_stamps.json"
    stamps = load_history(stamps_path)  # ({} when absent, unreadable or not a JSON object)
    run = only_run(args.only, stamps, fp, names)
    selected = [name for name in names if not args.only or name in run]
    history_path = c.out / ".extract_timings.json"
    c.progress = Progress(selected, load_history(history_path))
    print("RustTD6 setup", flush=True)
    print("Time remaining is an estimate and will adjust as stages finish.", flush=True)
    print("Setup uses a lot of CPU, memory and disk. It goes faster with more free memory: close programs you aren't using, then let it finish.", flush=True)
    print(f"Install data: {c.out} | Free space: {shutil.disk_usage(c.out).free / 1e9:.1f} GB", flush=True)
    note_run(c, len(selected))
    c.progress.begin()
    success = False
    try:
        if not args.only and repair_dropped_models(c, state):
            atomic_write(state_file, json.dumps(state))
        if not args.only:
            seed_record(c)
            take_back_cut_short(c)
            bad = broken_files(c)
            damaged = is_damaged(c, state, bad)
            sizes = sizes_of(c, state, bad) if damaged else {}
            if sizes:
                atomic_write(c.out / LOST_SIZES, json.dumps({build_id(c): sizes}))
            forget_broken(c, state, bad)
            forget_missing_outputs(c, state)  # (now that the damaged ones are gone)
            atomic_write(state_file, json.dumps(state))
            # (Those files are gone now, so a run that stops here finds them missing.)
            (c.out / install_check.DAMAGED).unlink(missing_ok=True)
            # (A clean setup that was stopped and goes on is still one.)
            before = set(install_check.load(record_path(c)))
            fresh = not state["done"] or (c.out / COMPARE).is_file() and (c.out / COMPARE).read_text(encoding="utf-8") == "fresh"
            if any(state["done"].get(n) != STEP_VERSIONS[n] for n in names):
                atomic_write(c.out / COMPARE, "fresh" if fresh else "")
        run_steps(c, STEPS, state, state_file, stamps, stamps_path, fp, args.only, run)
        if not args.only:
            # Once more for whatever is still wrong, then everything from nothing (what no step makes again on its own,
            # because something else is there, a clean setup does), then say which file rather than go round.
            # Then their contents are compared, and what differs is made again like a damaged file.
            started_over, attempt, comparing = False, 0, Comparing(c, fresh)
            while True:
                attempt += 1
                record = install_check.load(record_path(c))
                install_check.keep_unpacked(record, scan_outputs(c))
                atomic_write(record_path(c), json.dumps(record))
                bad = still_broken(c, sizes)
                if attempt > 1 and bad and not started_over:
                    # A file this setup was never seen to make (only the list says so, or a version of
                    # the list that is off) never stops it; nor does one no fresh install has any more.
                    listed, record = release_list(c), install_check.load(record_path(c))
                    for name in [n for files in bad.values() for n in files]:
                        if name not in record or (listed and name not in listed):
                            print(f"WARNING: {name} was not made", flush=True)
                            record.pop(name, None)
                    atomic_write(record_path(c), json.dumps(record))
                    bad = {step: [n for n in files if n in record] for step, files in bad.items() if any(n in record for n in files)}
                if not bad and (bad := comparing.wrong(lambda names: not started_over and why_not_from_nothing(c, fp, names) is None)):
                    if comparing.rounds == 3:
                        from_nothing(c, state, sizes, [n for files in bad.values() for n in files])
                        started_over = True
                    else:
                        forget_broken(c, state, bad)
                    if comparing.rounds == 2:
                        forget_folders(c, state, bad)
                    forget_missing_outputs(c, state)
                    atomic_write(state_file, json.dumps(state))
                    run_steps(c, STEPS, state, state_file, stamps, stamps_path, fp, args.only, run)
                    attempt, damaged = 0, damaged or not fresh
                    continue
                if not bad:
                    left_over = None
                    break
                names_left = sorted(n for files in bad.values() for n in files)
                print(f"== after going over them: {len(names_left)} files are still missing or damaged: {', '.join(names_left[:20])}", flush=True)
                left_over = f"Error: setup couldn't make {names_left[0]}. {WAY_OUT}"
                if started_over:
                    break  # (Everything else is there: the setup is finished first, so the game can start.)
                made = install_check.load(record_path(c))  # (Not for a file that only the list names: a list that is off.)
                known = {install_check.plain(n) for n in made} | set(names_left)
                why_not = why_not_from_nothing(c, fp, names_left) if damaged else ""
                # (While a model folder is among them the gentle way first: the other files may only be short of that model.)
                if why_not is None and (attempt == 2 or not any(model_folder(n, known) for n in names_left) and any(n in made for n in names_left)):
                    from_nothing(c, state, sizes, names_left)
                    started_over = True
                elif attempt == 2:
                    sys.exit(f"Error: setup couldn't make {names_left[0]}. {why_not} {WAY_OUT}".replace(".  ", ". "))
                else:
                    forget_broken(c, state, bad)
                    forget_folders(c, state, bad)
                forget_missing_outputs(c, state)
                atomic_write(state_file, json.dumps(state))
                run_steps(c, STEPS, state, state_file, stamps, stamps_path, fp, args.only, run)
        if not args.only and not args.keep_bundle_cache:
            cleanup_bundle_cache(c)
        if not args.only:
            changed = game_changed(c, fp)
            if changed:
                sys.exit(changed)
            if old:
                old_launcher.wait_until_closed(old)
            carry_player_files(c)
            remove_shipped_strays(c)
            # (Only a setup with every step done may have extras removed against the release list.)
            if all(state["done"].get(n) == STEP_VERSIONS[n] for n in names):
                atomic_write(c.out / install_check.KEY, build_id(c))
            else:
                (c.out / install_check.KEY).unlink(missing_ok=True)
            if not fresh and not started_over:
                drop_made_extras(c, before)
            remove_stale_files(c, state, names)
            if not is_checkout(c.root):
                began = time.time()
                read = install_check.write_sums(c.out, scan_outputs(c), install_check.load(record_path(c)))
                print(f"== checksums of {read} files: {time.time() - began:.0f}s", flush=True)
            atomic_write(c.out / "assets_version.json", json.dumps({"revision": asset_revision(), "source": fp}))
            if old:
                old_launcher.wait_until_movable(c.out)
            if left_over:
                sys.exit(left_over)
            (c.out / LOST_SIZES).unlink(missing_ok=True)
            comparing.finish()
        success = True
        print("Asset preparation complete. Starting RustTD6...", flush=True)
    except Exception as error:
        # The launcher's screen follows the last line: say what happened there, not that a command failed.
        changed = game_changed(c, fp)
        # ("Error:": up to 0.876 the launcher takes the last line with that word.)
        cause = f"Error: {changed}" if changed else getattr(error, "cause", "")
        if not cause:
            raise
        traceback.print_exc()
        sys.stderr.flush()
        sys.exit(cause)
    finally:
        c.progress.finish(success)
        try:
            atomic_write(history_path, json.dumps(c.progress.history))
        except OSError:
            print("Could not save setup timing estimates; completed extraction checkpoints remain valid.", flush=True)
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 35)  # 35 (reserved with next_step.sh): objects, effects and sounds of map events and tapped props (Show/Effect/Sound, props, toggles, round_anims), props' colliders, Lotus Island's TowerInArea, CutTime, ChangeEmit
STEP_VERSIONS["map_props"] = max(STEP_VERSIONS["map_props"], 9)  # 9 (reserved with next_step.sh): objects that events switch are parts of their own (switched_roots)
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 40)  # 40 (reserved with next_step.sh): effects under switched objects, PlayEffectOnClick (map_<key>_fx<id>)
STEP_VERSIONS["audio"] = max(STEP_VERSIONS["audio"], 12)  # 12 (reserved with next_step.sh): map_sounds.json: the sounds of map events, tapped props and click sequences
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 185)  # 185 (reserved with next_step.sh): map_projectiles of ChangeEmitProjectileAction (Lotus Island)
STEP_VERSIONS["tower_models"] = max(STEP_VERSIONS["tower_models"], 10)  # 10: the Vengeful True Sun God's and dark Adora's models and portraits
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 188)  # 188 (reserved with next_step.sh): the Vengeful True Sun God's effects and Sun God Adora's bonuses; 186 (reserved with next_step.sh): sounds: hero ability lines, Paragon fanfares, boss entrances, behaviours' own (NAMED_SOUNDS), weapon sound types
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 189)  # 189 (reserved with next_step.sh): Snow Storm's sound by chance (SnowstormProjectile)
STEP_VERSIONS["map_props"] = max(STEP_VERSIONS["map_props"], 10)  # 10 (reserved with next_step.sh): Adora's Temple, Skull Tweak and Spa Pits drawn with their two-texture shader
STEP_VERSIONS["map_props"] = max(STEP_VERSIONS["map_props"], 11)  # 11 (reserved with next_step.sh): motion_paths.json with the props a tap turns
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 36)  # 36 (reserved with next_step.sh): Popped triggers (Ancient Portal's bomb), animations, sounds and objects of events that go through TriggerMapActionsAction
STEP_VERSIONS["audio"] = max(STEP_VERSIONS["audio"], 13)  # 13 (reserved with next_step.sh): map_sounds.json: those events' sounds
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 37)  # 37 (reserved with next_step.sh): what bought machines show and sound (gizmos' on / off / ready / lit)
STEP_VERSIONS["audio"] = max(STEP_VERSIONS["audio"], 14)  # 14 (reserved with next_step.sh): map_sounds.json: the machines' sounds
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 186)  # 186 (reserved with next_step.sh): sounds: hero ability lines, Paragon fanfares, boss entrances, behaviours' own (NAMED_SOUNDS), weapon sound types
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 190)  # 190 (reserved with next_step.sh): target_types, the game's targeting list and order per tier
STEP_VERSIONS["audio"] = max(STEP_VERSIONS["audio"], 15)  # 15 (reserved with next_step.sh): audio/skin_swaps.json, the sounds hero skins replace
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 194)  # 194 (reserved with next_step.sh): independent, a TargetIndependantModel's own targetProvider
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 193)  # 193 (reserved with next_step.sh): 187 (Mod Editor mods) joined with 190
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 195)  # 195 (reserved with next_step.sh): 192 (tick_fx, Tack Shooter copies' icons) joined with 193
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 196)  # 196 (reserved with next_step.sh): only_if_damaged, wanted by imported mods
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 197)  # 197 (reserved with next_step.sh): the Tack Shooter's shop icon again (its 191 lies below 194)
STEP_VERSIONS["bloon_models"] = max(STEP_VERSIONS["bloon_models"], 23)  # 23 (reserved with next_step.sh): boss_export 8, clip players in the boss rigs together with 7
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 38)  # 38 (reserved with next_step.sh): sounds of Ship Capture's ships and planks and Glacial Trail's freeze
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 39)  # 39 (reserved with next_step.sh): the rotating areas' start and stop clips
STEP_VERSIONS["audio"] = max(STEP_VERSIONS["audio"], 16)  # 16 (reserved with next_step.sh): map_sounds.json: the rotating areas' loop and stop
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 199)  # 199 (reserved with next_step.sh): 196 (Mod Editor mods) joined with 197
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 44)  # 44 (reserved with next_step.sh): 43 (every effect, for mods) joined with 42
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 200)  # 200 (reserved with next_step.sh): discount zones of the Sun Temple's Support sacrifices, its two bonus cash buffs apart
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 40)  # 40 (reserved with next_step.sh): 36 and 37 again, for data built at 38 without them
STEP_VERSIONS["audio"] = max(STEP_VERSIONS["audio"], 17)  # 17 (reserved with next_step.sh): 13 and 14 again, for data built at 15 without them
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 198)  # 198 (reserved with next_step.sh): leakDamageSet of a bloon (the Diamondback's diamonds)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 201)  # 201 (reserved with next_step.sh): 199 (mods) joined with 198
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 45)  # 45 (reserved with next_step.sh): noise quality, size and rotation amounts
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 46)  # 46 (reserved with next_step.sh): the outlines of effects' solid parts (part_outline)
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 50)  # 50 (reserved with next_step.sh): 45 and 46 above the stack's 47; sliced sprites (the Sun Gods' light columns), BeamLight, GoldenPlane555's smoke
STEP_VERSIONS["ingame_ui"] = max(STEP_VERSIONS["ingame_ui"], 18)  # 18 (reserved with next_step.sh): sprite channels in screen clips (the boss's shield bar)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 202)  # 202 (reserved with next_step.sh): range_through (TowerModel.ignoreBlockers), cpoep_life (displayLifetime)
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 41)  # 41 (reserved with next_step.sh): map.json areas' doesNotHighlight
STEP_VERSIONS["profile_menu"] = max(STEP_VERSIONS["profile_menu"], 3)  # 3 (reserved with next_step.sh): the Trophy Store's sub-filters (TrophyStoreSubFilter.json, trophyStoreFilterData)
STEP_VERSIONS["profile_menu"] = max(STEP_VERSIONS["profile_menu"], 4)  # 4 (reserved with next_step.sh): the shared stats line's TextBump, CreatorHubUI's clips
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 204)  # 204 (reserved with next_step.sh): the Wingmonkey Knowledge item's targeting mode; what Frontier's bloons do (bloons.*.frontier), bloons whose children's healths differ (unevenChildren)
STEP_VERSIONS["pending_models"] = max(STEP_VERSIONS["pending_models"], 10)  # 10 (reserved with next_step.sh): 15 looks popular mods use (MOD_DISPLAYS)
STEP_VERSIONS["extended_towers"] = max(STEP_VERSIONS["extended_towers"], 19)  # 19 (reserved with next_step.sh): each of several same-named shots its own prefab and folder (shot_names.py: the Ace's and Dartling's Dart, Quincy's Arrow, the Ninja's Shuriken)
STEP_VERSIONS["bloon_models"] = max(STEP_VERSIONS["bloon_models"], 27)  # 27 (reserved with next_step.sh; 20 to 24 lay below the real 26 and changed nothing): Road Spikes' own spikes, not the Spike Factory's of the same name (catalog_bin.py)
STEP_VERSIONS["pending_models"] = max(STEP_VERSIONS["pending_models"], 16)  # 16 (reserved with next_step.sh): shot_names.py's names in sorting.json
STEP_VERSIONS["projectile_effects"] = max(STEP_VERSIONS["projectile_effects"], 6)  # 6 (reserved with next_step.sh): shot_names.py's names in proj_index.json
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 203)  # 203 (reserved with next_step.sh): 200 (the Sun Temple's discounts and cash buffs) joined with 201
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 205)  # 205 (reserved with next_step.sh): over_track of CheckIsOverTrackModel (Corvus's Ember)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 206)  # 206 (reserved with next_step.sh): 203 joined with 205
STEP_VERSIONS["tower_models"] = max(STEP_VERSIONS["tower_models"], 11)  # 11 (reserved with next_step.sh): four shots by the catalog's id, not the hand-made table (Glue Gunner, Dartling and Desperado, Wizard, Bomb Shooter)
STEP_VERSIONS["tower_models"] = max(STEP_VERSIONS["tower_models"], 12)  # 12 (reserved with next_step.sh): see-through URP Unlit parts (the Goliath Doomship's spotlights), 5 lay below 11
STEP_VERSIONS["extended_towers"] = max(STEP_VERSIONS["extended_towers"], 20)  # 20 (reserved with next_step.sh): the same
STEP_VERSIONS["frontend"] = max(STEP_VERSIONS["frontend"], 25)  # 25 (reserved with next_step.sh): the skins of the four shots by the catalog's id (tower_models 11)
STEP_VERSIONS["finish"] = max(STEP_VERSIONS["finish"], 26)  # 26 (reserved with next_step.sh): the outline marks of models an update wrote again
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 207)  # 207 (reserved with next_step.sh): a temple's own radius and footprint
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 209)  # 209 (reserved with next_step.sh): 207 for a Paragon too, and only where it differs from the 0-0-0
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 210)  # 210 (reserved with next_step.sh): how a click picks a tower (pick_bonus, pick_air, no_pick, select_parent)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 216)  # 216 (reserved with next_step.sh): the Pet Rabbits' walk curve and merge effect, the Wererabbit's idle time (wanderCurve, merge_fx, wereIdle)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 212)  # 212 (reserved with next_step.sh): barrage.fx, barrage.sounds (MOAB Barrage)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 214)  # 214 (reserved with next_step.sh): air.display_b, boost_display_b (Rosalia with her Grenade)
STEP_VERSIONS["extended_towers"] = max(STEP_VERSIONS["extended_towers"], 21)  # 21 (reserved with next_step.sh): the same
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 47)  # 47 (reserved with next_step.sh): the same
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 215)  # 215 (given by the manager): the Mortar 0-5-0's PopAndAweSupport, weapons' damage_per_use
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 217)  # 217 (reserved with next_step.sh): buff icons from the models' own BuffIndicatorModel, model_icons, own_icon, icon_has
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 218)  # 218 (given by the manager): upgrade_anim, the animation state of a level-up (PlayAnimationIndexModel)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 215)  # 215 (reserved with next_step.sh): a disk name each for effects whose names differ only in capitals (case_names.py: the Beast Handler's StompFx)
STEP_VERSIONS["pending_models"] = max(STEP_VERSIONS["pending_models"], 19)  # 19 (reserved with next_step.sh): the two StompFx effects, a folder each
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 211)  # 211 (reserved with next_step.sh): 202 (range_through, cpoep_life) joined with 210
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 42)  # 42 (reserved with next_step.sh): the obstacles' own places (at), the switches' texts (text_key)
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 43)  # 43 (reserved with next_step.sh): a sold obstacle hides its holiday decorations too (P-MAPPARTS, nine maps); where the machines' panels open; obstacles whose price rises (cost_increase) or that a tower blocks (deny_stacked); Ship Capture's ships (ship_capture anims)
STEP_VERSIONS["map_props"] = max(STEP_VERSIONS["map_props"], 13)  # 13 (reserved with next_step.sh): the second layer of five maps' Animators (P-MAPLAYERS: Polyphemus, Tinkerton, Hedge, Encrypted, Dark Dungeons)
STEP_VERSIONS["frontend"] = max(STEP_VERSIONS["frontend"], 212)  # 212 (reserved): the co-op emotes (emotes.json, hero_emotes.json, coop_marks.json, the emote prefabs)
STEP_VERSIONS["frontend"] = max(STEP_VERSIONS["frontend"], 213)  # 213 (reserved): the Old Timey blimps in their own grey, scratched colours; the Possum pet's two bodies switched by its clips; Adora's Sunbeam with its beam's own shader
STEP_VERSIONS["hero_skins"] = 213  # 213 (given by the manager): a new step, every hero skin's looks, and audio/skin_swaps.json (from the audio step) by the skins' ids. game_data itself is the same.
STEP_VERSIONS["hero_skins"] = max(STEP_VERSIONS["hero_skins"], 214)  # 214 (reserved): what the skins' abilities put on bloons, every skin shot's own effects, and drop_old_skin_looks
STEP_VERSIONS["hero_skins"] = max(STEP_VERSIONS["hero_skins"], 215)  # 215 (reserved): drop_old_skin_effects: Joan of Arc's ball outline, Molten Obyn's wall and fire
STEP_VERSIONS["pending_models"] = max(STEP_VERSIONS["pending_models"], 18)  # 18 (reserved with next_step.sh): the markers of the towers an ability or a link can take (BloodSacrificeTowerMarker, SelectedTowerMarker, TechBotSelectedTowerMarker)
STEP_VERSIONS["anim_states"] = max(STEP_VERSIONS["anim_states"], 10)  # 10 (reserved with next_step.sh): states.json of the Desperado's 36 crosspath models and of the dark temple's two
STEP_VERSIONS["map_props"] = max(STEP_VERSIONS["map_props"], 14)  # 14 (reserved with next_step.sh): Animators that sit above their model move it (Resort's umbrellas, Cargo's bunting)
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 48)  # 48 (reserved with next_step.sh): the effects tapped props play (geysers, dust, bubbles): their field is a GameObject, all were left out
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 49)  # 49 (reserved with next_step.sh): map effects' own scale beside their parents', for systems with Local scaling (Ancient Portal's glow)
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 44)  # 44 (reserved with next_step.sh): every map's model again: its standing pictures (string lights, glows), what an Animator switches on (speech bubbles, gift boxes, signal lights) and its texts, the outlines of its monkeys and vehicles (hull.bin) and its eyelids (blinks.json)
STEP_VERSIONS["map_mechanics"] = max(STEP_VERSIONS["map_mechanics"], 45)  # 45: tap animations of props switched on later (Scrapyard's dirt piles, Quarry's waterfall egg)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 219)  # 219 (reserved with next_step.sh): 202 / 211 of the menus branch (range_through, cpoep_life) joined with 218
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 221)  # 221 (reserved with next_step.sh): weapons' air_anim (AnimateAirUnitOnFire)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 222)  # 222 (reserved with next_step.sh): weapons' air_trigger (SetTriggerOnAirUnitFire: an Apache's guns)
STEP_VERSIONS["anim_states"] = max(STEP_VERSIONS["anim_states"], 11)  # 11 (reserved with next_step.sh): turns.json holds the parts an event trigger moves (an Apache's guns)
STEP_VERSIONS["anim_states"] = max(STEP_VERSIONS["anim_states"], 12)  # 12 (reserved with next_step.sh): a clip's bones may be named from a node below the rig (the Village's flags wave, the Brickell ship moves)
STEP_VERSIONS["anim_states"] = max(STEP_VERSIONS["anim_states"], 13)  # 13 (reserved with next_step.sh): Unlit/Transparent parts are see-through (Psimbals lights, Tinkerfairy wings)
STEP_VERSIONS["anim_states"] = max(STEP_VERSIONS["anim_states"], 14)  # 14 (reserved with next_step.sh): the skins' models without their shader are made again (13 never did), their fires too; particle systems on a cape's or hat's own rig go with its clip (inner<k>/attach.bin)
STEP_VERSIONS["pending_models"] = max(STEP_VERSIONS["pending_models"], 20)  # 20 (reserved with next_step.sh): 18 of the menus branch joined with 19
STEP_VERSIONS["map_props"] = max(STEP_VERSIONS["map_props"], 15)  # 15: 12 (scripts, slots) joined with 13 and 14 of the menus branch
STEP_VERSIONS["map_props"] = max(STEP_VERSIONS["map_props"], 16)  # 16: motion.json clips' "sounds" (the clips' sound events: kiwi, Snom, Carved's frog)
STEP_VERSIONS["pending_models"] = max(STEP_VERSIONS["pending_models"], 21)  # 21 (reserved with next_step.sh): sprite_depths.json, how far each sprite of a display stands behind its others
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 220)  # 220 (reserved): how long a line effect shows (secs, effectDuration: the Skywarden's zap)
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 208)  # 208 (reserved with next_step.sh): 204 (mods) joined with 206
STEP_VERSIONS["pending_models"] = max(STEP_VERSIONS["pending_models"], 17)  # 17 (reserved with next_step.sh): 10 (looks of mods) joined with 16
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 223)  # 223 (reserved with next_step.sh): 208 (mods) joined with 222
STEP_VERSIONS["game_data"] = max(STEP_VERSIONS["game_data"], 224)  # 224 (reserved with next_step.sh): Comanche Defence's sound (ComancheDefence.sound)
STEP_VERSIONS["pending_models"] = max(STEP_VERSIONS["pending_models"], 22)  # 22 (reserved with next_step.sh): 17 (looks of mods) joined with 21
STEP_VERSIONS["particles"] = max(STEP_VERSIONS["particles"], 52)  # 52 (reserved with next_step.sh): effects' fixed seeds, mirrored shares, sort modes and see-through parts (export_particles.py)
STEP_VERSIONS["projectile_effects"] = max(STEP_VERSIONS["projectile_effects"], 7)  # 7 (reserved with next_step.sh): effects' fixed seeds, mirrored shares, sort modes and see-through parts (export_particles.py)
STEP_VERSIONS["pending_models"] = max(STEP_VERSIONS["pending_models"], 23)  # 23 (reserved with next_step.sh): effects' fixed seeds, mirrored shares, sort modes and see-through parts (export_particles.py)

if __name__ == "__main__":
    main()
