"""Patch a built game.json with the attacks' rotate_on_throw (RotateToTargetModel.rotateOnlyOnThrow, step 115) without a full rebuild.

    python -I tools/rec/patch_rot_on_throw.py <game.json> [<out.json>]
"""
import json
import sys

NAMES = {"AttackModel_Attack Wall of Fire_", "AttackModel_RubberToGoldAttack_", "AttackModel_Caltrops_",
         "AttackModel_Unstable Concoction_", "AttackModel_ShrinkPotion_", "AttackModel_BananaPeel_"}
BOMB = {"AttackModel_ParagonAttack_ParagonAttack"}  # (the Bomb Shooter Paragon)

g = json.load(open(sys.argv[1], encoding="utf-8"))
n = 0


def walk(x, bomb=False):
    global n
    if isinstance(x, dict):
        if (x.get("model_name") in NAMES or bomb and x.get("model_name") in BOMB) and "turn_body" in x and x.get("rotate"):
            x["rotate_on_throw"] = True
            n += 1
        for k, v in x.items():
            walk(v, bomb or k == "BombShooter-Paragon" or k == "BombShooter")
    elif isinstance(x, list):
        for v in x:
            walk(v, bomb)


walk(g)
json.dump(g, open(sys.argv[-1], "w", encoding="utf-8"), separators=(",", ":"), ensure_ascii=False)
print("attacks patched:", n)
