"""tools/content_check.py: the same content packed another way is the same, another content isn't."""
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path[:0] = [str(Path(__file__).resolve().parents[1]), str(Path(__file__).resolve().parents[1] / "assets")]
import content_check as cc  # noqa: E402
import install_check as ic  # noqa: E402


class ContentCheck(unittest.TestCase):
    def install(self, level, ending, noise, colour=(1, 2, 3, 255)):
        """A small install as a computer makes it that packs pictures at `level`, ends lines so and rounds so."""
        import hashlib

        import numpy as np
        import skin_anims
        import zstandard
        from PIL import Image
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        out = Path(folder.name)
        for name in ("models/shared_textures", "models/A/anim", "effects/E/tex"):
            (out / name).mkdir(parents=True)
        Image.new("RGBA", (64, 64), colour).save(out / "t.png", compress_level=level)
        data = (out / "t.png").read_bytes()
        shared = hashlib.sha256(data).hexdigest()
        (out / f"models/shared_textures/{shared}.png").write_bytes(data)
        (out / "t.png").unlink()
        Image.new("RGB", (8, 8), (9, 9, 9)).save(out / "effects/E/tex/b.png", compress_level=level)
        text = json.dumps({"parts": [{"texture": f"../shared_textures/{shared}.png", "scale": 1.5}]}, indent=1)
        (out / "models/A/meta.json").write_bytes(text.replace("\n", ending).encode())
        (out / "models/A/anim/none").write_bytes(("no clips" + ending).encode())
        effect = b'{"life": 2}'
        (out / ("effects/E/effect.json" + (".zst" if level else ""))).write_bytes(zstandard.ZstdCompressor().compress(effect) if level else effect)
        v = np.array([[0, 1, 2.5], [-3, 0.25, 7]], "<f8") + noise
        mats = np.tile(np.eye(3, 4), (5, 1, 1, 1)) + noise
        skin_anims.write(out / "models/A", v, v, np.zeros((2, 1)), np.ones((2, 1)), mats)
        (np.arange(12) / 4 + noise).astype("<f4").tofile(out / "models/A/turns_anchor.bin")
        return out

    def found(self, out):
        return ic.scan(out, ("models", "effects"), [])

    def differing(self, out, listed):
        return sorted(cc.differing(cc.Contents(out), self.found(out), listed))

    def setUp(self):
        out = self.install(9, "\r\n", 0)
        self.listed = cc.make(out, self.found(out), self.found(out), {})
        self.mine = self.install(0, "\n", 1e-13)

    def test_another_computers_packing_line_ends_and_rounding_are_no_difference(self):
        self.assertEqual((len(self.listed["files"]), len(self.listed["shared"])), (6, 1))
        self.assertEqual(self.differing(self.mine, self.listed), [])

    def test_readable_but_wrong_files_are_found(self):
        import numpy as np
        from PIL import Image
        with Image.open(self.mine / "effects/E/tex/b.png") as im:
            im.putpixel((3, 3), (9, 9, 10))
            im.save(self.mine / "effects/E/tex/b.png")
        (self.mine / "effects/E/effect.json").write_text('{"life": 3}')
        (np.arange(12) / 4 + 0.1).astype("<f4").tofile(self.mine / "models/A/turns_anchor.bin")
        (self.mine / "models/A/skin.bin").write_bytes(b"RRSKIN01 and no more")
        self.assertEqual(self.differing(self.mine, self.listed), ["effects/E/effect.json", "effects/E/tex/b.png", "models/A/skin.bin", "models/A/turns_anchor.bin"])

    def test_numbers_may_be_off_by_rounding_and_no_more(self):
        import numpy as np
        x = np.linspace(-20, 20, 30000)
        listed = "s" + cc._nearly(x)
        for off in (1e-6, 1e-4):
            for seed in range(20):
                self.assertTrue(cc.same("s" + cc._nearly(x + np.random.default_rng(seed).uniform(-off, off, x.size)), listed))
        one, swapped = x.copy(), x.copy()
        one[777] += 0.5
        swapped[[5, 29000]] = swapped[[29000, 5]]
        for other in (one, swapped, x[:-1], x * 1.01):
            self.assertFalse(cc.same("s" + cc._nearly(other), listed))
        self.assertFalse(cc.same("t" + cc._nearly(x), listed))

    def test_a_border_lists_order_does_not_matter_but_its_lines_do(self):
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "sprites/A").mkdir(parents=True)
            said = []
            for text in ('{"a": [1.5, 0], "b": [2, 0]}', '{\r\n"b": [2, 0],\r\n"a": [1.5, 0]}', '{"a": [1.5, 0]}'):
                (Path(d) / "sprites/A/_borders.json").write_bytes(text.encode())
                said.append([cc.Contents(d)._of("sprites/A/_borders.json", loose)[0] for loose in (False, True)])
            self.assertEqual(said[0], said[1])
            self.assertNotEqual(said[0][0], said[2][0])
            self.assertNotEqual(said[0][1], said[2][1])

    def test_a_wrong_shared_texture_is_the_bad_file_and_not_the_models_that_use_it(self):
        other = self.install(0, "\n", 0, colour=(1, 2, 3, 254))
        name, = [n for n in self.found(other) if n.startswith(cc.SHARED)]
        self.assertEqual(self.differing(other, self.listed), [name])

    def test_a_shared_textures_png_beside_its_packed_copy_makes_no_difference_to_the_models(self):
        name, = [n for n in self.found(self.mine) if n.startswith(cc.SHARED)]
        (self.mine / name).with_suffix(".bct").write_bytes(b"RBCT")
        listed = cc.make(self.mine, self.found(self.mine), self.found(self.mine), {})
        (self.mine / name).unlink()
        self.assertEqual(self.differing(self.mine, listed), [])

    def test_a_second_look_reads_only_what_changed_and_what_names_it(self):
        contents, found = cc.Contents(self.mine), self.found(self.mine)
        self.assertEqual(cc.differing(contents, found, self.listed), {})
        contents._of = lambda name, loose: self.fail(name)
        self.assertEqual(cc.differing(contents, found, self.listed), {})


if __name__ == "__main__":
    unittest.main()
