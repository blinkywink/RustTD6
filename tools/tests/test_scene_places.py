"""Two scenes in one bundle number their objects alike: a place worked out for one's rectangle must not move the
other's object (the main menu's world, export_model.posed). The functions as they stand in the file: the module
itself needs the game."""
import ast
import types
import unittest
from pathlib import Path

import numpy as np

SOURCE = Path(__file__).resolve().parents[1] / "assets/export_model.py"
WANTED = {"trs", "posed", "world_matrix", "rect_places"}


def functions():
    tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
    tree.body = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in WANTED]
    assert {n.name for n in tree.body} == WANTED
    space = {"np": np, "POSED": {}, "PREFAB_ROOT_AT_ORIGIN": False}
    exec(compile(tree, str(SOURCE), "exec"), space)
    return space


def thing(file, pid, kind, x, father=0, **more):
    tree = {"m_LocalPosition": {"x": x, "y": 0.0, "z": 5.0}, "m_LocalRotation": {"x": 0.0, "y": 0.0, "z": 0.0, "w": 1.0},
            "m_LocalScale": {"x": 1.0, "y": 1.0, "z": 1.0}, "m_Father": {"m_PathID": father}, **more}
    file.objects[pid] = types.SimpleNamespace(type=types.SimpleNamespace(name=kind), path_id=pid, assets_file=file, read_typetree=lambda: tree)


class ScenePlaces(unittest.TestCase):
    def test_a_rectangle_of_one_scene_leaves_the_same_number_in_another_alone(self):
        world, menu = (types.SimpleNamespace(name=n, objects={}) for n in ("world", "menu"))
        thing(world, 7, "Transform", 100.0)
        half = {"x": 0.5, "y": 0.5}
        thing(menu, 7, "RectTransform", 0.0, m_AnchorMin=half, m_AnchorMax=half, m_Pivot=half,
              m_AnchoredPosition={"x": 30.0, "y": 4.0}, m_SizeDelta={"x": 10.0, "y": 10.0})
        f = functions()
        env = types.SimpleNamespace(objects=[*world.objects.values(), *menu.objects.values()])
        f["POSED"].update(f["rect_places"](env))
        self.assertEqual(f["world_matrix"](world, 7)[:3, 3].tolist(), [100.0, 0.0, 5.0])
        self.assertEqual(f["world_matrix"](menu, 7)[:3, 3].tolist(), [30.0, 4.0, 5.0])
        # (A prefab's are by number alone, as its poses are made.)
        f["POSED"][7] = np.eye(4)
        self.assertEqual(f["world_matrix"](world, 7)[:3, 3].tolist(), [0.0, 0.0, 0.0])


if __name__ == "__main__":
    unittest.main()
