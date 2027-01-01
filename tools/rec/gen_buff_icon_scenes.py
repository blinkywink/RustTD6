"""Scenes for real pictures of the tower panel's buff icons (tools/mod/scenarios/buff_icons): towers beside each other, the tower menu
opened on the buffed one (SelectSpec) and a picture 30 frames later. No Powers. What each picture should show is in
the scene's "wants" (the recorder ignores it).

    python -I tools/rec/gen_buff_icon_scenes.py
"""
import json
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "mod/scenarios/buff_icons"
LAND, POND = ("Tutorial", -112.8, -30.9), ("Logs", -2.8, 3.0)


def paragon(base, dx, dy):
    """The three tier 5s; the first buys the Paragon at frame 60."""
    return [(f"{base}-500", dx, dy, {"upgrades": [{"frame": 60, "path": 3}]}), (f"{base}-050", dx + 16, dy, {}), (f"{base}-005", dx, dy - 16, {})]


def ability(frame, name, **kw):
    return {"abilities": [{"frame": frame, "name": name, **kw}]}


UNDER = {"target": "Submerge"}
SCENES = {
    # name: (place, round, frames, towers (id, dx, dy, more), selects (tower, frame, icons), more)
    "water": (POND, 10, 420, [("MonkeySub-400", 0, 0, UNDER), ("MonkeyBuccaneer-500", 24, 0, {}), ("MonkeyBuccaneer-040", -24, 0, {}),
                              ("MonkeyBuccaneer-003", 24, 24, {}), ("BananaFarm-004", 0, 24, {}), ("BananaFarm-004", 0, -24, {})],
              [(2, 120, "BuffIconSubHalf5xx, BuffIconBuccaneer5xx"), (3, 260, "BuffIconBananaFarmxx4 x2, BuffIconBuccaneer5xx")], {}),
    "zones": (POND, 10, 900, [("MonkeySub-500", 0, 0, UNDER), ("IceMonkey-050", 20, 0, {}), ("Mermonkey-002", -20, 0, {}), ("Mermonkey-002", -20, 20, {}),
                              ("NinjaMonkey-000", 0, 20, {}), ("NinjaMonkey-030", 16, 20, {}), ("NinjaMonkey-030", 32, 20, {}),
                              ("BananaFarm-500", 40, -20, {}), ("BananaFarm-400", 16, -24, {}), ("WizardMonkey-005", -20, -20, {}), ("WizardMonkey-004", -36, -20, {})],
              [(1, 60, "BuffIconSub5xx"), (2, 200, "BuffIconMermonkeyxx1 x2"), (4, 340, "BuffIconNinjax3x x2"), (8, 480, "BuffIconBananaFarm5xx"),
               (10, 620, "BuffIconWizardxx5")], {}),
    "village": (LAND, 10, 1100, [("MonkeyVillage-040", 0, 0, ability(60, "Ability")), ("MonkeyVillage-050", 24, 0, ability(900, "Ability")),
                                 ("MonkeyVillage-004", 0, -24, {}), ("DartMonkey", 12, 16, {}), ("BananaFarm-000", 24, -24, {})],
                [(3, 90, "BuffIconVillagex4x; no BuffIconVillagexx4"), (4, 750, "BuffIconVillagexx4"), (3, 930, "BuffIconHomelandDefense")], {}),
    "beasts": (LAND, 10, 2300, [("BeastHandler-100", 0, 0, {}), ("BeastHandler-010", 24, 0, {}), ("BeastHandler-001", 0, -24, {}), ("Desperado-004", 60, -40, {})],
               [(0, 60, "BuffIconPiranha 1"), (1, 200, "BuffIconMicroraptor 1"), (2, 340, "BuffIconGyrfalcon 1"),
                (3, 900, "BuffIconVigilante once two lives leaked"), (3, 1500, "the same"), (3, 2100, "the same")], {}),
    "shots": (LAND, 10, 1500, [("Gwendolin", 0, 0, {"level": 10}), ("DartMonkey", 16, 0, {}), ("SniperMonkey-050", 0, -20, ability(60, "AmmoSwapAbility"))]
              + [(b, dx, dy, {**m, **ability(480, "OverchargeAbilityParagon")} if i == 0 else m) for i, (b, dx, dy, m) in enumerate(paragon("BoomerangMonkey", 40, 0))],
              [(2, 90, "BuffIconSniperAmmo"), (3, 500, "BuffIconOvercharge x10 or x9"), (1, 600, "BuffIconGwendolin while Heat It Up lasts"), (1, 900, "the same"),
               (1, 1200, "the same")], {}),
    "benjamin": (LAND, 10, 900, [("Benjamin", 0, 0, {"level": 7, **ability(60, "BiohackAbility")}), ("DartMonkey", 16, 0, {}), ("BananaFarm-030", 0, -24, {}), ("BananaFarm-000", 24, -24, {})],
                 [(1, 80, "BuffIconBiohack"), (2, 500, "BuffIconBenjamin"), (3, 640, "no BuffIconBenjamin if it asks for x-3-x")], {}),
    # (Blood Sacrifice starts on cooldown: 594 frames.)
    "adora": (LAND, 10, 900, [("Adora", 0, 0, {"level": 7, **ability(640, "BloodSacrifice", target=1)}), ("DartMonkey-200", 16, 0, {}), ("DartMonkey", 0, -16, {})],
              [(0, 660, "BuffIconBloodSacrifice"), (2, 800, "whether the Dart Monkey has it too")], {}),
    "brickell": (LAND, 10, 500, [("AdmiralBrickell", 0, 0, {"level": 16, "abilities": [{"frame": 60, "name": "FirstAbility"}, {"frame": 60, "name": "BlastChainAbility"}]}),
                                 ("MonkeySub", 20, 0, {})],
                 [(0, 90, "BuffIconBlastChain"), (1, 230, "BuffIconNavalTactics, BuffIconBrickell")], {}),
    "dand": (LAND, 10, 400, [("DanDMonke", 0, 0, {"level": 10, **ability(60, "BattlecryAbility")}), ("DartMonkey", 14, 0, {})], [(1, 90, "BuffIconDanBattleCry")], {}),
    "rosalia": (LAND, 10, 500, [("Rosalia", 0, 0, {"level": 20}), ("MonkeyAce", 20, 0, {}), ("TackShooter-500", 0, -20, {}), ("SuperMonkey-050", -20, 0, {})],
                [(0, 90, "BuffIconRosalia with its stacks"), (1, 230, "BuffIconRosaliaFlightBoost, BuffIconRosaliaAircraftEffenciency")], {}),
    # (No scene for Geraldo's Creepy Idol, Genie Bottle and Paragon Power Totem: SelectSpec can't select them, it opens Geraldo.)
    "obyn": (LAND, 10, 700, [("ObynGreenfoot", 0, 0, {"level": 20}), ("BananaFarm-000", 0, -28, {}), ("DartMonkey", -16, 0, {})]
             + [(b, dx, dy, {**m, **ability(220, "AbilityPrimordialWrath")} if i == 0 else m) for i, (b, dx, dy, m) in enumerate(paragon("Druid", 24, 0))],
             [(0, 100, "BuffIconRootOfAllNature"), (1, 250, "BuffIconRootOfAllNatureBananaFarm"), (2, 400, "no BuffIconRootOfAllNatureBananaFarm")], {}),
    # (With Monkey Knowledge, as monkeysub_000_mk.)
    "knowledge": (LAND, 10, 700, [("DartMonkey-020", 0, 0, {"upgrades": [{"frame": 200, "path": 1}]})] + paragon("WizardMonkey", 24, 0),
                  [(0, 60, "BuffIconComeOnEverybodyRate"), (0, 240, "BuffIconComeOnEverybodyPrice"), (1, 400, "no BuffIconParagonOfPower: the recorded set of Knowledge lacks it")], {"mk": True}),
}


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for name, ((area, x0, y0), rnd, frames, towers, selects, more) in SCENES.items():
        def at(dx, dy):
            return {"x": round(x0 + dx, 1), "y": round(y0 + dy, 1)}
        scene = {"name": f"buff_icons_{name}", "map": area, "difficulty": "Hard", "mode": "Standard", "round": rnd, "frames": frames, "seed": 699336078,
                 "cash": 10000000, "quit": True, "fast": False, "spec_index": True, "visual_seed": 1, "start_phase": 40, "full_textures": True,
                 "towers": [{"id": i, **at(dx, dy), **m} for i, dx, dy, m in towers],
                 "select": [{"tower": t, "frame": f, "shot_after": -1, "close": f + 60} for t, f, _ in selects],
                 "shots": [f + 30 for _, f, _ in selects],
                 "wants": {f"buff_icons_{name}_{f + 30}.png": w for _, f, w in selects}}
        if more.get("mk"):
            scene["mk"] = True
        (OUT / f"buff_icons_{name}.json").write_text(json.dumps(scene) + "\n", encoding="utf-8", newline="\n")
    print(len(SCENES), "scenes,", sum(len(s[4]) for s in SCENES.values()), "pictures")


main()
