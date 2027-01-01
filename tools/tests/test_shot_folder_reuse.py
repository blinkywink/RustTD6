"""An update that gives a shot's folder to another prefab leaves nothing of the old one in it."""
import sys
import json
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "assets"))
import export_checkpoint as ec  # noqa: E402
import shot_names  # noqa: E402


class ShotFolder(unittest.TestCase):
    def test_emptied_for_another_prefab_only(self):
        with tempfile.TemporaryDirectory() as d:
            shot = Path(d) / "Shuriken"
            (shot / "anim").mkdir(parents=True)
            for name in ("meta.json", "verts.bin", "anim/meta.json"):
                (shot / name).write_text("{}")
            ec.commit(shot, "village")
            ec.begin(shot, "village")
            self.assertTrue((shot / "anim/meta.json").is_file())
            ec.commit(shot, "village")
            ec.begin(shot, "ninja")
            self.assertEqual(list(shot.iterdir()), [])
            # Cut while the new one was written: its files stay for the next try.
            (shot / "sprite.png").write_text("x")
            ec.begin(shot, "ninja")
            self.assertTrue((shot / "sprite.png").is_file())
            ec.begin(Path(d) / "new", "ninja")

    def test_shots_of_plans_that_are_gone_stay_listed(self):
        with tempfile.TemporaryDirectory() as d:
            for name in ("Bolt", "Dart"):
                (Path(d) / name).mkdir()
                (Path(d) / name / ".export_complete").write_text("x")
            index = Path(d) / "index.json"
            keep = lambda new, known: shot_names.keep(str(index), new, known, d, [".export_complete"])
            self.assertEqual(keep({"1": "Dart"}, {"1"}), {"1": "Dart"})
            index.write_text(json.dumps({"1": "Dart", "2": "Bolt", "3": "Gone", "4": "Bolt"}))
            # (2: its plan is gone; 3: its folder too; 4: planned, and not made this time.)
            self.assertEqual(keep({"1": "Dart"}, {"1", "4"}), {"1": "Dart", "2": "Bolt"})


if __name__ == "__main__":
    unittest.main()
