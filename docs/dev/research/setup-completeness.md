# Is a fresh setup complete? (2026-12-24)

Check with `python -I tools/asset_check.py <fresh local_extracted> [<known-good local_extracted>]` (about a minute,
reads only). It lists every effect, sprite, font, sound, model folder, data-named file and source-written path, and
what is missing. On 2026-12-24 the fresh and shared data were missing the same names: only the three dummy paths in
`mod_assets.rs` tests (and `EnterCodeIcon`, fixed).

## 42 effect folders the old shared data had and a fresh setup lacks: all unused, not exported on purpose

They are leftovers of earlier exporter versions that a data folder keeps across updates.

| Folders | Why nothing loads them |
|---|---|
| `SentryBeam`, `SniperParagonLaserAim` | only `line_fx.beam_name`, a field the renderer never reads; beams are drawn from `line_fx.beam` through `models/projectiles/index.json` |
| `air_RosaliaLvl{2,5,7FlightBoost,13FlightBoost,20FlightBoost}Grenade` | no tower's air / hover / boost display has these names |
| `sub_{003..204}-Bloonscrapper`, `sub_RosaliaLvl*Laser` | air / hover displays: the renderer loads `air_<display>` for them (present); `sub_` is only for sub-towers and extra meshes |
| `sub_JungleVineWrap{Green,Red}`, `sub_SkeletorHandGrab(Grow)` | vine displays: loaded by their bare names (present) |
| the other `sub_*` | the name appears nowhere in `game.json`; the particles step only makes `sub_` for folders in `models/subtowers` and `models/extra`, which a fresh setup no longer fills with these |

## Update clean-ups

Exporters that skip what exists need a `drop_*` function in `extract_all.py` when their output changes, besides the
raised step: `export_map_pair.py` (map.json), `export_projectiles.py` (`.export_complete`), model folders (meta.json).
Their marker files are written whole or not at all (temporary file, then rename), so a cancelled setup can be retried.
