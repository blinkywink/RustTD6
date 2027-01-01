"""export_anim_states.py --new: an update that writes a model again gets its outline marks back from models/bare_parts.json."""
import ast
import json
import tempfile
import unittest
from pathlib import Path

SOURCE = Path(__file__).resolve().parents[1] / "assets/export_anim_states.py"
# (The exporter itself needs UnityPy and BTD6: only its functions without them.)
space = {"json": json}
exec(compile(ast.Module([n for n in ast.parse(SOURCE.read_text(encoding="utf-8")).body
                         if isinstance(n, ast.FunctionDef) and n.name in ("materials", "mark", "mark_again")], []), str(SOURCE), "exec"), space)


class MarksKept(unittest.TestCase):
    def model(self, *names):
        folder = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (folder / "meta.json").write_text(json.dumps({"parts": [{"material": n} for n in names]}), encoding="utf-8")
        return folder

    def marks(self, folder):
        return [p.get("stencil") for p in json.loads((folder / "meta.json").read_text(encoding="utf-8"))["parts"]]

    def test_a_model_written_again_gets_its_marks_back(self):
        folder = self.model("Gun", "Body", "Gun")
        self.assertTrue(space["mark_again"](folder, {"materials": ["Body", "Gun"], "bare": ["Gun"]}))
        self.assertEqual(self.marks(folder), [False, None, False])

    def test_an_unknown_or_changed_model_is_read_from_its_prefab(self):
        folder = self.model("Gun")
        self.assertFalse(space["mark_again"](folder, None))
        self.assertFalse(space["mark_again"](folder, {"materials": ["Body", "Gun"], "bare": ["Gun"]}))
        self.assertEqual(self.marks(folder), [None])


if __name__ == "__main__":
    unittest.main()
