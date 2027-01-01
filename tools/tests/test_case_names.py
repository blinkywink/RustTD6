"""Effects whose names differ only in capitals get a name each on disk (tools/assets/case_names.py)."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "assets"))
import case_names

BEAST = "Assets/Monkeys/BeastHandler/Graphics/Effects/StompFx.prefab"
DAN = "Assets/Monkeys/DanDMonke/Graphics/Effects/StompFX.prefab"


class CaseNames(unittest.TestCase):
    def test_second_spelling_gets_its_own_name_in_any_order(self):
        for paths in ([BEAST, DAN], [DAN, BEAST]):
            self.assertEqual(case_names.twins(paths), {"StompFx": "StompFx_case2"})

    def test_one_spelling_and_other_kinds_keep_theirs(self):
        # (A shot and a tower's model of one name: folders of their own.)
        self.assertEqual(case_names.twins([DAN, "Assets/Generated/" + DAN, "Assets/Monkeys/WizardMonkey/Graphics/WallofFire.prefab",
                                           "Assets/Monkeys/WizardMonkey/Graphics/Effects/WallOfFire.prefab"]), {})

    def test_names_on_disk_never_meet(self):
        paths = [f"Assets/X/Effects/{n}.prefab" for n in ("Boom", "BOOM", "boom", "Bang")]
        disk = [case_names.twins(paths).get(case_names.stem(p), case_names.stem(p)).lower() for p in paths]
        self.assertEqual(len(set(disk)), 4)

    def test_a_name_of_the_games_own_is_not_taken(self):
        with self.assertRaises(SystemExit):
            case_names.twins([BEAST, DAN, "Assets/X/Stompfx_case2.prefab"])


if __name__ == "__main__":
    unittest.main()
