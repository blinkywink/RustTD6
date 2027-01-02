# Hero skins (58.2)

What each skin replaces, and how far RustTD6 is. Counts are the entries of the skin's own `SkinData`
(`GameData.skinsData.SkinList`: 18 defaults and the 34 skins here). Looks and sounds only, never the simulation.

## How the game does it

- `CosmeticHelper.ApplyCosmeticsToTowerModel` (VERIFIED-DECOMP 58.2 @0x18139d310) finds the hero's entry in
  `PlayerCosmeticInfo.towerCosmetics` and the `SkinData` its `fullSkin` names; `ApplyTowerSkinToTowerModel` (@0x18139e270) swaps
  the asset references in that hero's TowerModel. Every level, sub-tower, projectile and effect goes through the same lists.
- A skin's id is its asset's name ("Cyber Quincy", "AdoraSheRa"): `HeroSkinButton.UpdateVisuals` (VERIFIED-DECOMP 58.2 @0x180c1e920) compares
  the player's pick with `Object.name`, and `TowerModel.skinName` (what `FilterInHeroSkinId` reads) is that id. `SkinData.skinName`
  ("CyberQuincySkinName") is only the text key of its label. Ours goes by the id everywhere: hero_data.json, settings.json `hero_skins`, the
  co-op profile, hero_skins.json, audio/skin_swaps.json.
- A swap is by reference (GUID), not by place. `catalog_prefabs.json` names some neighbouring GUIDs wrongly: use `catalog_paths.json`.
- `SwapOverlay` is by `overlayType`; `SwapProjectileSpriteGroup` by the projectile's saveId (Geraldo's nails, 10 pictures by pierce left).

## How RustTD6 does it

- `tools/assets/export_hero_skins.py` (setup step `hero_skins`) exports the models, shots, effects and pictures and writes
  `game/hero_skins.json`: `{hero: {skin: {models, names, guids, sprites, overlays}}}`.
- `renderer/src/game/hero_skins.rs`: `Game::wear_skin` keeps a renamed copy of the hero's tiers per player slot (`rrbtd6_snap::renamed`).
  Fields the simulation keys on are marked `#[snap(id)]` and never renamed.
- Try a skin without the menu: `RRBTD6_HERO_SKIN=<hero>=<skinName>` with `RRBTD6_AUTOTEST`.
- Recorder: scenario field `skins: {hero: skinName}`, in memory only, with the profile lock on. `visual_bench.py gen-skins` writes the scenes.

## Table

"Exported" and "Drawn" say what has been seen to work, not what the code should do. "Compared" is a picture diff with the real game.

| Hero | Skin (`skinName`) | Prefabs | Sprites | Sounds | Overlays | Shop (sprites/shots/portraits/groups) | Exported | Drawn | Compared |
|---|---|---|---|---|---|---|---|---|---|
| AdmiralBrickell | DreadPirateBrickell | 23 | 9 | 36 | - | - | models | level 1 | no |
| AdmiralBrickell | LifeguardBrickell | 23 | 9 | 36 | - | - | models | level 1 | no |
| Adora | JoanOfArcAdora | 15 | 10 | 52 | - | - | models | level 1 | no |
| Adora | AdoraSheRa | 21 | 10 | 52 | - | - | models | level 1 | no |
| Adora | Voidora | 21 | 10 | 52 | - | - | models | level 1 | no |
| Benjamin | BenJammin | 15 | 8 | 33 | - | - | models | level 1 | no |
| Benjamin | SushiBento | 15 | 8 | 36 | 2 | - | models | level 1 | no |
| CaptainChurchill | Sentai Captain Churchill | 19 | 9 | 30 | - | - | models | level 1 | no |
| CaptainChurchill | Sleigh Captain Churchill | 19 | 9 | 31 | - | - | models | level 1 | no |
| Corvus | CorvusDecryptor | 92 | 14 | 41 | 1 | - | models | level 1 | no |
| DanDMonke | DanDMonkeHeMan | 29 | 10 | 69 | - | - | models | level 1 | no |
| Etienne | BookWyrmEtienne | 49 | 9 | 35 | - | - | models | level 1 | same at level 1 |
| Etienne | ETnEtienne | 49 | 9 | 37 | - | - | models | level 1 | same at level 1 |
| Ezili | Galaxili | 15 | 10 | 33 | 2 | - | models | level 1 | no |
| Ezili | SmudgeCatt | 15 | 10 | 30 | 2 | - | models | level 1 | no |
| Geraldo | GeraldoGentlemanGadgeteer | 46 | 17 | 37 | - | 17/13/7/3 | models | level 1 | no |
| Gwendolin | FirecrackerGwendolin | 20 | 10 | 34 | - | - | models | level 1 | no |
| Gwendolin | CircusGwendolin | 20 | 10 | 30 | - | - | models | level 1 | no |
| Gwendolin | Scientist Gwendolin | 20 | 10 | 30 | - | - | models | level 1 | no |
| ObynGreenfoot | MoltenObyn | 13 | 9 | 30 | - | - | models | level 1 | no |
| ObynGreenfoot | ObynOceanGuardian | 13 | 9 | 30 | - | - | models | level 1 | no |
| ObynGreenfoot | ObynSkeletor | 14 | 9 | 34 | - | - | models | level 1 | no |
| PatFusty | FustyTheSnowman | 6 | 8 | 72 | - | - | models | level 1 | no |
| PatFusty | KaijuPat | 7 | 8 | 51 | - | - | models | level 1 | no |
| Psi | DreamstatePsi | 21 | 11 | 35 | - | - | models | level 1 | no |
| Psi | Psimbals | 22 | 11 | 35 | - | - | models | level 1 | no |
| Quincy | Cyber Quincy | 12 | 10 | 30 | - | - | models | level 1 | no |
| Quincy | Wolfpack Quincy | 6 | 10 | 30 | - | - | models | level 1 | no |
| Rosalia | RosaliaTinkerfairy | 57 | 10 | 53 | 1 | - | models | level 1 | no |
| Sauda | JiangshiSauda | 25 | 8 | 41 | - | - | models | level 1 | no |
| Sauda | RedSauda | 24 | 8 | 0 | - | - | models | level 1 | no |
| Sauda | VikingSauda | 24 | 8 | 32 | - | - | models | level 1 | no |
| StrikerJones | Biker Bones | 12 | 7 | 30 | - | - | models | level 1 | no |
| StrikerJones | Octo Jones | 12 | 7 | 30 | - | - | models | level 1 | no |

## Open

- DanDMonke's HeManSkinName also has `mutatorId` `morph_mutator`: which look the form takes is not checked yet.
- Trophy Store looks on top of a skin (`TowerAssetChange.skinId`) are not handled.
- Prefabs the clone doesn't draw for the default look either are listed by the exporter as "not exported".

## Displays of the heroes that are never loaded (all 18 scanned, 2026-12-30)

Searched: every prefab named in a hero's game data that has no exported folder, and every such field no renderer code names. A field with
a common name (`swap`) hides from the second search, so this is not proof that nothing else is missing.

- Corvus, Aggression: `SpiritTowerAggression` on the Spirit and Echo's duplicate (Aggression.UpdateDisplayMutators 58.2 @0x1812ed020).
  Drawn since c1f3df07d; exported by the `hero_skins` step (this export hasn't run on the PC yet, no picture compared).
- Corvus, Ancestral Might: `AncestralHand`, a mutator on Corvus himself, only while Echo runs too (AncestralMight.Process 58.2 @0x1812edd00;
  the mutator is AncestralMightModel/EchoMutator.Mutate @0x1814a3b60). Not exported, not drawn. Open: which display it replaces (a guess,
  not read: the attack's `AncestralHandSingle`). His skin has its own `AncestralHandDecryptor`.
- DanDMonke `StompFX` and Beast Handler `StompFx` (460de666..., a8f4820d...) differ only in capitals, so Windows and macOS kept one folder
  for both and two export jobs wrote into it. Since game_data 215 / pending_models 19 the Beast Handler's is `StompFx_case2` on every
  system (tools/assets/case_names.py). Of all names in the game's container and catalog lists (2026-12-30) nine prefab names have two
  spellings; this is the only pair a setup wrote to one place. The others: `python tools/assets/case_names.py`. Sounds: no pair.
  Textures and sprites inside exported folders: no reference in two spellings found.

### What a skin's own effect takes over (2026-12-31)

`game/hero_skins.json` `names` swaps the asset only; the EffectModel stays. So a skin's effect has its original's `fullscreen` (Psi's and Gwendolin's
screens) and lifespan: `particles::skin_effects`. Compared by picture: 80 new scenes (`rrbtd6-cloud/research/dumps/recordings/skin_*`), every skin but the
levels 1 to 10 of most. Also from them: a one-shot entry clip played twice (`AnimModel::idle_pose`, Obyn's totem, plain Obyn too); each mesh of a shot has its
own OffsetTowardsCamera (`part_raise`: the Ocean Guardian's tentacles, the Wall of Trees' top); overlays stand by their sprite's pivot (SmudgeCatt's hexes);
ScatterMissileTarget plays its clip. Setup step hero_skins 215: Molten Obyn's wall (its clip ends in an empty state) and fire (`NinjaKiwi/BTD6/Explosion`).
