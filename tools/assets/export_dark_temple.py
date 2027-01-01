"""Export the Vengeful True Sun God's looks (GameData.darkTempleAssetChanges: what CosmeticHelper.SwapDarkTempleAsset shows
in place of what) to dark_temple.json: {"prefabs": [[from, to]], "sprites": [[from, to]]}, GUIDs.

Usage: tools/.venv/Scripts/python.exe tools/assets/export_dark_temple.py <game install> <out_dir>
Output is proprietary game data; keep it in local_extracted/.
"""
import glob
import json
import os
import sys

import UnityPy
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bundle_index  # noqa: E402


def main():
    game, out = sys.argv[1:3]
    base = os.path.join(game, "BloonsTD6_Data/StreamingAssets/aa/StandaloneWindows64/Full")
    env = UnityPy.load(bundle_index.game_data(game), *glob.glob(os.path.join(base, "*_monoscripts_*.bundle")))
    gd = env.container["Assets/Data/GameData.asset"]
    gd = gd.deref() if hasattr(gd, "deref") else gd
    t = gd.assets_file.objects[gd.read_typetree()["darkTempleAssetChanges"]["m_PathID"]].read_typetree()
    pairs = {k: [[x["guidRef"] for x in e.values() if isinstance(x, dict) and x.get("guidRef")] for e in t[k]] for k in ("prefabSwaps", "spriteSwaps")}
    os.makedirs(out, exist_ok=True)
    json.dump({"prefabs": pairs["prefabSwaps"], "sprites": pairs["spriteSwaps"]}, open(os.path.join(out, "dark_temple.json"), "w"), indent=1)
    print({k: len(v) for k, v in pairs.items()}, "dark temple looks")


if __name__ == "__main__":
    main()
