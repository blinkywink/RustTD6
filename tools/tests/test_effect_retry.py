"""export_pending_models.py: an effect that ran out of memory is exported again, not left out."""
import contextlib
import io
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "assets"))
argv, sys.argv = sys.argv, [sys.argv[0], "no-game"]  # (the module reads the game folder on import)
import export_pending_models  # noqa: E402
sys.argv = argv


class RetryTests(unittest.TestCase):
    def test_effects_that_ran_out_of_memory_run_again(self):
        ran = []

        def run(cmd, **_):
            chunk = cmd[1:]
            ran.append(chunk)
            if len(ran) == 1:
                return SimpleNamespace(returncode=0, stderr="", stdout="a -> 2 systems\nb -> FAIL MemoryError \n"
                                                                       "c -> FAIL KeyError x\n")
            if chunk == ["d"] and ran.count(["d"]) == 1:
                return SimpleNamespace(returncode=1, stderr="died\n", stdout="")
            return SimpleNamespace(returncode=0, stderr="", stdout="")

        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            export_pending_models.export_chunks([["a", "b", "c"], ["d"]], 1, lambda chunk: ["x", *chunk], run=run)
        self.assertEqual(ran[2:], [["b", "d"]])
        self.assertNotIn("MemoryError", out.getvalue())  # (or setup would run the whole step again)
        self.assertIn("c -> FAIL KeyError", out.getvalue())


if __name__ == "__main__":
    unittest.main()
