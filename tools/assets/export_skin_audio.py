"""The sounds each hero skin replaces, from the game's own SkinData.

Usage: python -I export_skin_audio.py GAME EXTRACTED

SkinData.SwapAudioContainer lists {assetToReplace, assetReplacement} AudioClipReferences; CosmeticHelper.ApplyTowerSkinToTowerModel
(VERIFIED-DECOMP 58.2 @0x18139e270) gives every SoundModel of the skinned tower whose assetId is an `assetToReplace` the
`assetReplacement`, and leaves the others (the default clip is heard). Geraldo's shop items the same
(TowerBasedShopItemModel.ApplyAudioSwap @0x1813cae10). Writes <EXTRACTED>/audio/skin_swaps.json:
{hero: {skin id (the asset's name): {original clip: replacement clip}}}, clip names as catalog_audio.json's (GUID -> file name).
"""
import glob
import json
import sys
from pathlib import Path

import UnityPy

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bundle_index  # noqa: E402


def main():
    game, root = Path(sys.argv[1]), Path(sys.argv[2])
    base = game / "BloonsTD6_Data/StreamingAssets/aa/StandaloneWindows64/Full"
    env = UnityPy.load(bundle_index.game_data(game, root), *glob.glob(str(base / "*_monoscripts_*.bundle")))
    gd = env.container["Assets/Data/GameData.asset"]
    gd = gd.deref() if hasattr(gd, "deref") else gd
    skins = gd.assets_file.objects[gd.read_typetree()["skinsData"]["m_PathID"]]
    audio = json.loads((root / "catalog_audio.json").read_text(encoding="utf-8"))
    out = {}
    for pointer in skins.read_typetree()["SkinList"]["items"]:
        skin = skins.assets_file.objects[pointer["m_PathID"]].read_typetree()
        swaps = {}
        for swap in skin["SwapAudioContainer"]["items"]:
            guids = [swap[k].get("guidRef", "") for k in ("assetToReplace", "assetReplacement")]
            if not guids[0]:
                continue
            missing = [g for g in guids if g and g not in audio]
            if missing:
                print("skin sound not in the catalog:", skin["m_Name"], missing, flush=True)
                continue
            # (An empty replacement is an empty assetId: nothing is heard.)
            original, new = (Path(audio[g]).stem if g else "" for g in guids)
            if swaps.get(original, new) != new:
                print("skin sound swapped twice:", skin["m_Name"], original, swaps[original], new, flush=True)
            swaps.setdefault(original, new)
        if swaps:
            out.setdefault(skin["baseTowerName"], {})[skin["m_Name"]] = swaps
    dest = root / "audio/skin_swaps.json"
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text(json.dumps(out, indent=1, sort_keys=True), encoding="utf-8")
    print(sum(len(s) for s in out.values()), "skins swap", sum(len(m) for s in out.values() for m in s.values()), "sounds", flush=True)


if __name__ == "__main__":
    main()
