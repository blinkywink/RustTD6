"""Skin models exported without their shader are made again once (extract_all.redo_see_through), and the steps visual_bench.py takes
pictures at, in a recording that only says at which frame each was taken. Made-up files, no game needed."""
import importlib.util
import json
from pathlib import Path
import sys
import tempfile
from types import SimpleNamespace
import unittest

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS / "assets"))
sys.path.insert(0, str(TOOLS))


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class LooksTests(unittest.TestCase):
    def test_models_without_their_shader_are_made_again_once(self):
        driver = load("extract_all_looks", TOOLS / "extract_all.py")
        with tempfile.TemporaryDirectory() as d:
            out, runs = Path(d), []

            def model(path, **part):
                m = out / "models" / path / "meta.json"
                m.parent.mkdir(parents=True, exist_ok=True)
                m.write_text(json.dumps({"parts": [part]}), encoding="utf-8")
                return m

            stale = [model("Gwendolin/tiers/CircusGwendolinLvl10", material="CircusFirelv10"), model("air/TinkerfairyLvl1Laser", material="TinkerfairyJetpackMat")]
            kept = [model("Adora/tiers/A", material="joanofarcFire", shader_file="NinjaKiwi_BTD6_Flame.json"), model("Adora/tiers/B", material="Other")]
            c = SimpleNamespace(out=out, game="game", py=lambda *a: runs.append(a))
            driver.redo_see_through(c)
            self.assertFalse(any(m.exists() for m in stale))
            self.assertTrue(all(m.exists() for m in kept))
            self.assertEqual(len(runs), 1)
            driver.redo_see_through(c)
            self.assertEqual(len(runs), 1)

    def test_picture_steps_without_a_shared_clock(self):
        try:
            bench = load("visual_bench_looks", TOOLS / "rec/visual_bench.py")
        except ImportError as e:
            self.skipTest(str(e))
        with tempfile.TemporaryDirectory() as d:
            rec = Path(d) / "a.rec"
            rec.write_text("F 40 2 x\nF 41 3 x\n", encoding="utf-8")
            rec.with_suffix(".fx").write_text("# shot 90 90\n# shot 210 211\n", encoding="utf-8")
            self.assertEqual(bench.moments(str(rec))[0], {90: 128, 210: 249})


if __name__ == "__main__":
    unittest.main()
