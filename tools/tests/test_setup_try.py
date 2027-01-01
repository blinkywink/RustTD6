"""tools/setup_try.py: what counts as a difference between an update and a fresh setup, and that both take the same sample."""
import os
import sys
import unittest
from pathlib import Path
from unittest import mock

TOOLS = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(TOOLS), str(TOOLS / "assets")]
import model_batch
import setup_try


class SetupTry(unittest.TestCase):
    def test_every_kind_of_difference_shows_but_an_allowed_one(self):
        leftovers = setup_try.allowed("# a note\nmodels/[^/]+/tex/.+   # twice\n")
        fresh = {"a": "1", "b": "1", "c": "1", "models/x/tex/y.png": "1"}
        update = {"a": "1", "b": "2", "d": "1", "models/x/tex/y.png": "2"}
        self.assertEqual(setup_try.differences(fresh, update, leftovers),
                         [("changed", "b"), ("missing after an update", "c"), ("only after an update", "d")])

    def test_an_animation_in_the_other_packed_format_is_no_difference_but_a_missing_one_is(self):
        fresh = {"models/a/anim_q.bin.dz": "1", "models/b/anim_q.bin.wz": "2"}
        self.assertEqual(setup_try.differences(fresh, {"models/a/anim_q.bin.wz": "3", "models/b/anim_q.bin.wz": "2"}, []), [])
        self.assertEqual(setup_try.differences(fresh, {"models/a/anim_q.bin.dz": "1"}, []), [("missing after an update", "models/b/anim_q.bin.wz")])

    def test_every_allowed_leftover_has_its_reason(self):
        for line in (TOOLS / "setup_leftovers.txt").read_text(encoding="utf-8").splitlines():
            if line and not line.startswith("#"):
                self.assertRegex(line, r"\S  +# \S")
        setup_try.allowed((TOOLS / "setup_leftovers.txt").read_text(encoding="utf-8"))

    def test_the_sample_doesnt_depend_on_the_rest_of_the_list_or_the_folder(self):
        jobs = [[f"/one/models/extra/Model{i}", "bundle"] for i in range(500)]
        self.assertEqual(model_batch.few(jobs), jobs)
        with mock.patch.dict(os.environ, RRBTD6_SAMPLE="25"):
            some = [j[0].rsplit("/", 1)[1] for j in model_batch.few(jobs)]
            self.assertTrue(5 < len(some) < 50)
            other = [[j[0].replace("/one/", "D:\\two\\")] for j in jobs[250:]]
            self.assertEqual([j[0].rsplit("/", 1)[1] for j in model_batch.few(other)], [n for n in some if int(n[5:]) >= 250])


if __name__ == "__main__":
    unittest.main()
