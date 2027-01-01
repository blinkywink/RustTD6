"""The effects a setup exports only once every model exists, and the folders a relink takes back."""
import builtins
import symtable
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import data_pack  # noqa: E402
import extract_all  # noqa: E402

TARGET = "Assets/Monkeys/BombShooter/Graphics/Effects/TargetRed.prefab"
LEAP = "Assets/Monkeys/Sauda/Graphics/Effects/Leap.prefab"


class LateEffectTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def write(self, rel, data=b"x"):
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)

    def test_towers_effects_wait_for_the_models_and_new_models_get_theirs(self):
        self.write("models/extra/TargetRed/meta.json")
        self.write("effects/Leap/effect.json.zst")
        got = extract_all.late_effects(SimpleNamespace(out=self.root), [TARGET, LEAP])
        self.assertEqual(got, [TARGET, "sub:" + TARGET])
        # A folder with only the hosted pack's files: a first setup hasn't got it here, so a later one leaves it alone too.
        record = {"models/extra/TargetRed/meta.json": ["hosted_data", 1], "models/extra/Other/meta.json": ["pending_models", 1]}
        extract_all.record_path(SimpleNamespace(out=self.root)).write_text(extract_all.json.dumps(record), encoding="utf-8")
        self.assertEqual(extract_all.late_effects(SimpleNamespace(out=self.root), [TARGET, LEAP]), [TARGET])
        particles = Path(extract_all.__file__).read_text(encoding="utf-8")
        particles = particles[particles.index("def particles(c):"):particles.index("def late_effects(")]
        self.assertNotIn('"/Effects/" in p', particles)  # or export_pending_models makes no model of them

    def test_setup_uses_no_name_it_does_not_define(self):
        # particles() lost a helper with the lines moved out of it, seen only ten minutes into a real setup.
        top = symtable.symtable(Path(extract_all.__file__).read_text(encoding="utf-8"), "extract_all.py", "exec")
        known = set(vars(extract_all)) | set(dir(builtins)) | {s.get_name() for s in top.get_symbols() if s.is_assigned()}

        def unknown(table):
            found = [s.get_name() for s in table.get_symbols() if s.is_global() and s.is_referenced() and s.get_name() not in known]
            return found + [name for child in table.get_children() for name in unknown(child)]

        self.assertEqual(unknown(top), [])

    def test_a_relink_taken_back_leaves_no_empty_folder(self):
        self.write("models/other/a.json", b"one")
        manifest = {"effects/Gone/tex/a.json": data_pack.content_hash(self.root / "models/other/a.json"),
                    "effects/Gone/effect.json": "0" * 24}
        data_pack.relink(self.root, {"files": manifest})
        self.assertFalse((self.root / "effects/Gone").exists())


if __name__ == "__main__":
    unittest.main()
