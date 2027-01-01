"""next_step.sh's numbers: the ones setup really uses, bumps in loops too."""
import sys
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(TOOLS / "rec"), str(TOOLS)]
import extract_all  # noqa: E402
import step_version  # noqa: E402


class StepVersion(unittest.TestCase):
    def test_every_step_as_setup_counts_it(self):
        found = step_version.versions((TOOLS / "extract_all.py").read_text(encoding="utf-8"))
        real = {k: v for k, v in extract_all.STEP_VERSIONS.items() if k != "hosted_data"}
        self.assertEqual({k: found.get(k) for k in real}, real)


if __name__ == "__main__":
    unittest.main()
