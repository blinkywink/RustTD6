"""A new modder's first steps, as mods/README.md and the Rust template give them, run in a clean folder."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "mods" / "README.md").read_text(encoding="utf-8")
TEMPLATE = ROOT / "tools" / "modsdk-rs" / "template"
PNG = b"\x89PNG\r\n\x1a\n" + (13).to_bytes(4, "big") + b"IHDR" + (16).to_bytes(4, "big") * 2 + bytes(9)


def tool(name, *args, cwd=None, tools=ROOT / "tools"):
    return subprocess.run([sys.executable, "-X", "utf8", "-I", str(tools / name), *map(str, args)],
                          cwd=cwd, capture_output=True, text=True, encoding="utf-8")


class NewModder(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="rrbtd6-new-modder-")
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.mods = self.root / "mods"
        self.mods.mkdir()

    def ok(self, result):
        self.assertEqual((result.returncode, result.stderr), (0, ""), result.stdout)
        return result.stdout

    def refused(self, result, *words):
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertNotIn("Traceback", result.stderr)
        for word in words:
            self.assertIn(word, result.stderr)

    def test_json_mod(self):
        shutil.copytree(ROOT / "mods/examples/sharp-darts", self.mods / "my-darts")
        file = self.mods / "my-darts/mod.json"
        file.write_text(file.read_text(encoding="utf-8").replace('"id": "sharp-darts"', '"id": "my-darts"'), encoding="utf-8")
        self.assertIn("OK", self.ok(tool("mod_check.py", self.mods / "my-darts")))
        self.ok(tool("modsdk.py", "package", self.mods / "my-darts"))
        with zipfile.ZipFile(self.mods / "my-darts-1.0.zip") as archive:
            self.assertEqual(archive.namelist(), ["my-darts/mod.json"])

    def test_python_mod(self):
        (self.mods / "quickstart").mkdir()
        shutil.copy(ROOT / "website/public/mods/quickstart.py", self.mods / "quickstart/mod.py")
        self.ok(tool("modsdk.py", "build", "mods/quickstart/mod.py", cwd=self.root))
        self.assertIn("OK", self.ok(tool("mod_check.py", "mods/quickstart", cwd=self.root)))

    def test_rhai_mod_from_the_guide(self):
        folder = self.mods / "my-mod"
        folder.mkdir()
        build = next(b for b in re.findall(r"```python\n(.*?)```", README, re.S) if 'mod.script("bonus", file="bonus.rhai")' in b)
        (folder / "mod.py").write_text("\n".join(line.strip() for line in build.splitlines()), encoding="utf-8")
        section = README[README.index("### Actual running code"):]
        (folder / "bonus.rhai").write_text(re.search(r"```\w+\n(.*?)```", section, re.S).group(1), encoding="utf-8")
        self.ok(tool("modsdk.py", "build", "mods/my-mod/mod.py", cwd=self.root))
        self.assertIn("OK", self.ok(tool("mod_check.py", "mods/my-mod", cwd=self.root)))
        self.assertIn("fn on_round_end", json.loads((folder / "mod.json").read_text(encoding="utf-8"))["content"][0]["source"])

    def test_the_wasm_commands_run_from_the_folders_they_name(self):
        block = next(b for b in re.findall(r"```text\n(.*?)```", README, re.S) if "wasm-shield/mod.py" in b)
        at = ROOT
        for line in block.splitlines():
            if line.startswith("cd "):
                at = (at / line[3:]).resolve()
            elif line.startswith("cargo build"):
                self.assertIn('name = "wasm-shield"', (at / "Cargo.toml").read_text(encoding="utf-8"), f"{line} in {at}")
            elif line.startswith("python"):
                self.assertTrue((at / "tools/modsdk.py").is_file(), f"{line} in {at}")

    def test_the_checker_without_its_schema_says_where_to_get_it(self):
        # As in an installed game: tools/ is there, mods/mod.schema.json isn't.
        (self.root / "tools").mkdir()
        shutil.copy(ROOT / "tools/mod_check.py", self.root / "tools")
        (self.mods / "a").mkdir()
        (self.mods / "a/mod.json").write_text("{}", encoding="utf-8")
        result = tool("mod_check.py", self.mods / "a", tools=self.root / "tools")
        self.assertEqual(result.returncode, 2)
        self.refused(result, str(self.mods / "mod.schema.json"), "https://", "--schema")
        self.assertNotIn("Errno", result.stderr)

    def package_folder(self, name="shots", **manifest):
        folder = self.mods / name
        (folder / "assets/robot").mkdir(parents=True)
        (folder / "mod.json").write_text(json.dumps({"api_version": 1, "id": name, "name": "S", "version": "1.2.0", **manifest}), encoding="utf-8")
        return folder

    def test_package_holds_what_the_game_reads_and_nothing_else(self):
        folder = self.package_folder(gallery=["art/one.png"])
        for rel in ("icon.png", "art/one.png", "art/unused.png", "assets/robot/texture.png", "assets/.DS_Store", "mod.py", "src/lib.rs", "target/x.wasm"):
            (folder / rel).parent.mkdir(parents=True, exist_ok=True)
            (folder / rel).write_bytes(PNG)
        out = self.ok(tool("modsdk.py", "package", folder))
        zipped = self.mods / "shots-1.2.0.zip"
        self.assertEqual(out.strip(), f"{zipped} (4 files)")
        with zipfile.ZipFile(zipped) as archive:
            self.assertEqual(sorted(archive.namelist()), ["shots/art/one.png", "shots/assets/robot/texture.png", "shots/icon.png", "shots/mod.json"])
        first = zipped.read_bytes()
        os.utime(folder / "mod.json", (1, 1))
        self.ok(tool("modsdk.py", "package", folder / "mod.json"))
        self.assertEqual(zipped.read_bytes(), first, "the same mod makes the same zip")

    def test_package_says_what_stops_it(self):
        self.refused(tool("modsdk.py", "package", self.mods / "none"), "none has no mod.json")
        folder = self.package_folder()
        (folder / "assets/robot/caf\u00e9.png").write_bytes(PNG)
        self.refused(tool("modsdk.py", "package", folder), "assets/robot/caf", "letters, digits")
        (folder / "assets/robot/caf\u00e9.png").unlink()
        self.refused(tool("modsdk.py", "package", self.package_folder("gone", icon="art/no.png")), "art/no.png")
        (self.root / "secret.png").write_bytes(PNG)
        self.refused(tool("modsdk.py", "package", self.package_folder("leaves", icon="../../secret.png")), "outside the mod's folder")
        with open(folder / "assets/robot/big.bin", "wb") as big:
            big.truncate(10 * 1024 * 1024)
        self.refused(tool("modsdk.py", "package", folder), "at most 10 MiB")
        broken = self.package_folder("broken")
        (broken / "mod.json").write_text("{", encoding="utf-8")
        self.refused(tool("modsdk.py", "package", broken), "mod_check.py")
        self.assertEqual(list(self.mods.glob("*.zip")), [])


class RustTemplate(unittest.TestCase):
    """The parts of the template a name or a path is put into. (CI's mod-sdk job builds a generated mod.)"""
    def test_a_name_that_would_break_the_generated_files_is_refused(self):
        text = (TEMPLATE / "cargo-generate.toml").read_text(encoding="utf-8")
        allowed = re.search(r"^regex = '(.*)'$", text, re.M)
        self.assertIsNotNone(allowed, "mod_name goes into quotes in mod.py and src/lib.rs")
        for good in ("My Mod", "Bob's Mod", "Caf\u00e9 \u6a21\u7ec4"):
            self.assertRegex(good, allowed.group(1))
        for bad in ('The "Best" Mod', "a\\b", "{x}", "", "x" * 81):
            self.assertNotRegex(bad, allowed.group(1))

    @unittest.skipUnless(shutil.which("cargo-generate"), "needs cargo-generate")
    def test_a_windows_sdk_path_makes_a_cargo_file_cargo_reads(self):
        import tomllib
        with tempfile.TemporaryDirectory(prefix="rrbtd6-template-") as temp:
            subprocess.run(["cargo-generate", "generate", "--path", str(TEMPLATE), "--name", "win-mod", "--destination", temp, "--silent",
                            "--define", "mod_name=Win", "--define", r"sdk_path=C:\Users\me\tools\modsdk-rs"], check=True, capture_output=True)
            cargo = tomllib.loads((Path(temp) / "win-mod/Cargo.toml").read_text(encoding="utf-8"))
        self.assertEqual(cargo["dependencies"]["rtd6-mod"]["path"], "C:/Users/me/tools/modsdk-rs")


if __name__ == "__main__":
    unittest.main()
