"""Export the boss events' menu sprites (local only): GameData.bosses BossList, each BossData's
sprite references (event / Normal / Elite buttons, portraits, defeat portraits, HUD icons, event icon)
by BossType, as ui/runtime/boss_ui.json and the images in ui/boss_ui/<name>.png.
Read by BossEventScreen (the Normal / Elite tabs), BossEventScreenPlayPanel (bossModeNormalImg /
bossModeEliteImg: normalPortrait / elitePortrait, <Open>d__30.MoveNext @0x180d2ecd0) and the boss bar.
Usage: python export_boss_ui.py GAME EXTRACTED
"""
import gc
import glob
import json
import os
import sys
from collections import defaultdict
from pathlib import Path
os.environ["OPENBLAS_NUM_THREADS"] = "1"
import UnityPy
sys.path.insert(0, str(Path(__file__).resolve().parent))
import bundle_index  # noqa: E402
from export_sprites import full_rect  # noqa: E402

game, extracted = map(Path, sys.argv[1:3])
base = game/"BloonsTD6_Data/StreamingAssets/aa/StandaloneWindows64/Full"
env = UnityPy.load(bundle_index.game_data(game), *glob.glob(str(base/"*_monoscripts_*.bundle")))
gd = env.container["Assets/Data/GameData.asset"]
gd = gd.deref() if hasattr(gd, "deref") else gd
bosses = gd.assets_file.objects[gd.read_typetree()["bosses"]["m_PathID"]].read_typetree()

# BossType (Assets.Scripts.Data.Boss.BossType) by value.
TYPES = ["Bloonarius", "Lych", "Vortex", "Dreadbloon", "Phayze", "Blastapopoulos", "Diamondback"]
FIELDS = ["eventBtn", "normalBtn", "eliteBtn", "normalPortrait", "elitePortrait", "normalDefeatPortrait",
          "eliteDefeatPortrait", "normalHudIcon", "eliteHudIcon", "eventIcon", "normalBadgeIcon", "eliteBadgeIcon"]
paths = json.loads((extracted/"catalog_sprite_paths.json").read_text())
index = json.loads((extracted/"all_container_paths.json").read_text())

out = {}
wanted = {}
for b in bosses["BossList"]["items"]:
    t = int(b["id"])
    name = TYPES[t] if t < len(TYPES) else str(t)
    entry = {}
    for field in FIELDS:
        guid = (b.get(field) or {}).get("guidRef", "")
        path = paths.get(guid)
        if not path:
            continue
        sprite = Path(path).stem
        entry[field] = sprite
        wanted[sprite] = path
    out[name] = entry
# BossEventScreen.playerIcons (the records' number of players), all in one folder.
for n in range(1, 5):
    wanted[f"CoopBest{n}Player"] = f"Assets/ResizedImages/UI/Events/BossBloons/BestScoreIcons/CoopBest{n}Player.png"
dest = extracted/"ui/boss_ui"
dest.mkdir(parents=True, exist_ok=True)
(extracted/"ui/runtime").mkdir(parents=True, exist_ok=True)
(extracted/"ui/runtime/boss_ui.json").write_text(json.dumps(out, indent=1), encoding="utf8")
del env
gc.collect()

bundles = defaultdict(list)
missing = []
for sprite, path in sorted(wanted.items()):
    if path not in index:
        missing.append(sprite)
    elif not (dest/f"{sprite}.png").exists():
        bundles[index[path]].append((path, sprite))
for bundle, items in bundles.items():
    images = UnityPy.load(str(base/bundle))
    table = images.container
    for path, sprite in items:
        source = table[path].read()
        image = full_rect(source) if hasattr(source, "m_Rect") else source.image
        image.save(dest/f"{sprite}.png")
        del image
    del images
    gc.collect()
print(len(out), "bosses,", len(wanted) - len(missing), "sprites; unresolved:", missing)
