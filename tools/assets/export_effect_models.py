"""The skinned models that effects hold (DanD's and Sauda's leaps: the hero in the air; Super Monkey Storm's monkeys, hero
placements): export_particles.py writes an effect's particles, sprites and plain meshes only. Each is baked by export_animated.py
into effects/<name>/anim with RRBTD6_ANIM_TIMELINE (what its Animator plays on its own), which particles.rs `models` and main.rs draw
by the effect's age. One without such an Animator leaves only anim/none.

Usage (from the data's root): export_effect_models.py <game install> <local_extracted> [effect names...]
"""
import json
import os
import re
import subprocess
import sys
from pathlib import Path

GAME, OUT = sys.argv[1], Path(sys.argv[2])
ONLY = set(sys.argv[3:])
# Every effect of 58.2 whose prefab has an active SkinnedMeshRenderer, but for those drawn from a model of their own (boss_*, pet_*,
# proj_*, the Diamondback's Place and Death (main.rs snake_fx), RootOfAllNatureWrathLvl*, WingsMagusPerfectusLvl*).
HOLDS_MODEL = re.compile(
    r"(HeMan_)?LeapingSmash(Up|Down)FX_Lv\d+|(Jiangshi|Red|Viking)?SaudaLeapingSwordFX(Down|Finish)Lvl\d+|JiangshiSpookyPlacement"
    r"|SuperMonkeyStorm\w*|AdmiralAerialPlacement|BikerBonesHellrift\w+|EtnBeamDownPlacement|HeroPlacementEffectSpecialForces"
    r"|MatrixBenjaminPlacement|ObynWolfPlacement|ParadropPlacementEffect|AdoraLevel20SunGodVengeful|BattleCatExpireFx|EmoteConfettiGun"
    r"|LegendOfTheNightFX|LychTrackFx|NoGrabFx-\w+|TheAntiBloonSacrificeFX|TrueSunGod555TransformationFx")

sys.path.insert(0, str(Path(__file__).resolve().parent))
from export_animated_batch import complete  # noqa: E402
from export_cache import NO_CHAIN  # noqa: E402


def jobs():
    index = json.loads((OUT / "all_container_paths.json").read_text(encoding="utf-8"))
    out = []
    for f in sorted((OUT / "effects").glob("*/effect.json")):
        name = f.parent.name
        if (name not in ONLY) if ONLY else not HOLDS_MODEL.fullmatch(name):
            continue
        prefab = json.loads(f.read_text(encoding="utf-8")).get("prefab")
        anim = f.parent / "anim"
        try:
            tried = (anim / "none").read_text(encoding="utf-8") == NO_CHAIN
        except OSError:
            tried = False
        if prefab in index and not tried and not complete(anim):
            out.append([str(anim), index[prefab].rsplit("_", 1)[0], prefab, {"RRBTD6_ANIM_TIMELINE": "1"}])
    return out


if __name__ == "__main__":
    todo = jobs()
    if todo:
        manifest = OUT / ".effect_model_jobs.json"
        manifest.write_text(json.dumps(todo), encoding="utf-8")
        try:
            subprocess.run([sys.executable, str(Path(__file__).with_name("model_batch.py")), GAME, str(manifest), "--keep-floats"], check=True)
        finally:
            manifest.unlink(missing_ok=True)
    print(sum(complete(j[0]) for j in todo), "of", len(todo), "effects' models exported", flush=True)
