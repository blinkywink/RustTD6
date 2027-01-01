"""The example mods: each has a README that matches it, and a build gives a folder that is whole."""
import importlib.util
import json
from pathlib import Path
import re
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
BUILT = ROOT / "tools" / "mod_examples"
WRITTEN = ROOT / "mods" / "examples"
PNG = b"\x89PNG\r\n\x1a\n" + (13).to_bytes(4, "big") + b"IHDR" + (16).to_bytes(4, "big") * 2 + bytes(9)

spec = importlib.util.spec_from_file_location("modsdk", ROOT / "tools" / "modsdk.py")
sdk = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sdk)


def sources(folder):
    files = [f for f in folder.rglob("*") if f.suffix in (".rs", ".rhai", ".py", ".json", ".glsl", ".toml")
             and not {"target", "out"} & set(f.relative_to(folder).parts)]
    return "\n".join(f.read_text(encoding="utf-8") for f in files)


class Readmes(unittest.TestCase):
    def test_each_example_says_what_it_does_and_how_to_build_it(self):
        found = 0
        for folder in sorted(BUILT.iterdir()):
            if not (folder / "mod.py").is_file() or folder.name == "army-war":   # (Army War is described in mods/README.md.)
                continue
            found += 1
            with self.subTest(folder.name):
                text = (folder / "README.md").read_text(encoding="utf-8")
                self.assertRegex(text, rf"build_all\.sh {folder.name}\b|mod_examples/{folder.name}/mod\.py")
        self.assertGreater(found, 15)
        for folder in sorted(f for f in WRITTEN.iterdir() if (f / "mod.json").is_file()):
            with self.subTest(folder.name):
                text = (folder / "README.md").read_text(encoding="utf-8")
                self.assertIn(f"mods/examples/{folder.name}", text)
                manifest = json.loads((folder / "mod.json").read_text(encoding="utf-8"))
                for op in {edit["op"] for edit in manifest.get("content", [])}:
                    self.assertIn(f"`{op}`", text, "an operation the example uses")

    def test_the_api_names_a_readme_gives_are_in_its_example(self):
        for folder in sorted(f for f in BUILT.iterdir() if (f / "README.md").is_file()):
            text, code = (folder / "README.md").read_text(encoding="utf-8"), sources(folder)
            if folder.name.endswith("-rhai"):   # (a twin's README also names its original)
                code += sources(BUILT / folder.name.removesuffix("-rhai"))
            hooks = re.findall(r"\b((?:on|before)_[a-z_]+)\b", text)
            calls = re.findall(r"`(?:cmd|decide|entity|events|frame|players|present|projectile|status|camera|mod)::?\.?([a-z_]+)", text)
            for name in sorted(set(hooks + calls)):
                with self.subTest(f"{folder.name}: {name}"):
                    self.assertRegex(code, rf"\b{name}\b")


class BuiltFolder(unittest.TestCase):
    def test_a_build_into_another_folder_brings_models_and_pictures(self):
        # Only scripts, icons and shaders used to come along: the mod loaded, with its models missing.
        with tempfile.TemporaryDirectory(prefix="rrbtd6-examples-") as temp:
            source, out = Path(temp) / "src/robots", Path(temp) / "mods/robots"
            for rel, data in {"robot/meta.json": b"{}", "robot/verts.bin": b"v", "robot/texture.png": PNG, "unused/meta.json": b"{}",
                              "icons/base.png": PNG, "arena/meta.json": b"{}", "arena/preview.png": PNG}.items():
                (source / "assets" / rel).parent.mkdir(parents=True, exist_ok=True)
                (source / "assets" / rel).write_bytes(data)
            self.addCleanup(setattr, sdk.Mod, "author_directory", sdk.Mod.author_directory)
            sdk.Mod.author_directory = source
            mod = sdk.Mod("robots", "Robots")
            mod.tower("robot", icon=mod.asset_png("icons/base.png")).model("robot")
            mod.map("arena", "Arena", 0, "arena", {"path": [[0, 0], [1, 0]]})
            mod.write(out / "mod.json")
            files = sorted(f.relative_to(out).as_posix() for f in out.rglob("*") if f.is_file())
            self.assertEqual(files, ["assets/arena/meta.json", "assets/arena/preview.png", "assets/icons/base.png", "assets/robot/meta.json",
                                     "assets/robot/texture.png", "assets/robot/verts.bin", "mod.json"])

    def test_a_picture_outside_assets_is_refused(self):
        with tempfile.TemporaryDirectory(prefix="rrbtd6-examples-") as temp:
            source = Path(temp) / "robots"
            (source / "assets").mkdir(parents=True)
            (Path(temp) / "secret.png").write_bytes(PNG)
            self.addCleanup(setattr, sdk.Mod, "author_directory", sdk.Mod.author_directory)
            sdk.Mod.author_directory = source
            for rel in ("../../secret.png", str(Path(temp) / "secret.png"), "", "a//b.png", "icons/caf\u00e9.png"):
                with self.assertRaisesRegex(ValueError, "not a path inside assets/", msg=rel):
                    sdk.Mod("robots", "Robots").asset_png(rel)


if __name__ == "__main__":
    unittest.main()
