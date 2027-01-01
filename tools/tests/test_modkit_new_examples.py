"""The example mods that need no Rust build: Rush Hour (JSON) and Signal Flare (a script inside its mod.py) build and pass the checker."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
EXAMPLES = ROOT / "tools/mod_examples"


class NewExamples(unittest.TestCase):
    def check(self, path):
        result = subprocess.run([sys.executable, "-I", str(ROOT / "tools/mod_check.py"), str(path)], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    def test_rush_hour(self):
        path = EXAMPLES / "rush-hour/mod.json"
        self.check(path)
        mod = json.loads(path.read_text(encoding="utf-8"))
        used = {name for name in mod["settings"] if json.dumps({"$setting": name}) in json.dumps(mod["content"])}
        self.assertEqual(used, set(mod["settings"]), "every setting changes something")

    def test_signal_flare(self):
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder) / "signal-flare/mod.json"
            out.parent.mkdir()
            subprocess.run([sys.executable, "-I", str(ROOT / "tools/modsdk.py"), "build", str(EXAMPLES / "signal-flare/mod.py"), "--out", str(out)],
                           check=True, capture_output=True)
            self.check(out)
            mod = json.loads(out.read_text(encoding="utf-8"))
            self.assertEqual(mod["input"], {"claim_keys": ["G"]})
            script = next(edit for edit in mod["content"] if edit["op"] == "script")
            self.assertIn("fn on_map_pick(ctx)", script["source"])


if __name__ == "__main__":
    unittest.main()
