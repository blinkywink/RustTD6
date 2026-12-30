"""Broken mods for tools/mod_check.py and tools/modsdk.py: each gets a plain message naming the file or field and what
is wrong, never a Python traceback, a hang or a file outside the mod's folder."""
import contextlib
import importlib.util
import io
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import time
import unittest
import zipfile

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location("mod_check", ROOT / "tools" / "mod_check.py")
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)
PNG = b"\x89PNG\r\n\x1a\n" + struct.pack(">I", 13) + b"IHDR" + struct.pack(">II", 16, 16) + bytes(9)
RED = "vec4 rtd6_fragment(vec4 stock) { return stock; }"


def manifest(**changes):
    value = {"api_version": 2, "id": "my-mod", "name": "My mod", "version": "1.0", "content": [], **changes}
    return {key: item for key, item in value.items() if item is not None}


def content(*edits, **changes):
    return manifest(content=list(edits), **changes)


SCRIPT = {"op": "script", "id": "s", "source": "fn on_tick(ctx) { [] }"}
MODEL = {"op": "tower_model", "tower": "DartMonkey", "asset": "mod:my-mod/robot", "muzzle": [0, 8, 5], "release": 0.1}
# name: (mod.json, words its message must have[, other files])
CHECKED = {
    # The file itself
    "empty file": ("", ["mod.json is empty"]),
    "only spaces": (" \n\n", ["mod.json is empty"]),
    "cut off": ('{"api_version": 1, "id": "my-mod"', ["line 1", "ends too soon"]),
    "text cut off": ('{"id": "my-m', ['needs a closing "']),
    "comma too many": ('{\n  "id": "my-mod",\n}', ["line ", "comma too many"]),
    "comma missing": ('{\n  "id": "my-mod"\n  "name": "x"\n}', ["line 3", "comma is missing"]),
    "comment": ('{\n  // my mod\n  "id": "my-mod"\n}', ["line 2", "no comments"]),
    "single quotes": ("{'id': 'my-mod'}", ["plain double quotes"]),
    "curly quotes": ('{\u201cid\u201d: "my-mod"}', ["plain double quotes"]),
    "key without quotes": ('{id: "my-mod"}', ["put id in double quotes"]),
    "Python's True": ('{"id": True}', ["small letters"]),
    "two objects": ('{"id": "a"}\n{"id": "b"}', ["line 2", "after its last }"]),
    "Windows path": ('{"icon": "art\\icon.png"}', ["one backslash"]),
    "line break in a text": ('{"description": "one\ntwo"}', ["line break"]),
    "number with a plus": ('{"api_version": +1}', ["no +"]),
    "UTF-16": (json.dumps(manifest()).encode("utf-16"), ["UTF-8"]),
    "UTF-16 without a mark": (json.dumps(manifest()).encode("utf-16-le"), ["UTF-16", "save it as UTF-8"]),
    "a picture named mod.json": (PNG, ["UTF-8"]),
    "nested 100,000 deep": ("[" * 100_000, ["levels deep"]),
    "nested 200 deep": (json.dumps(manifest()).replace('"content": []', '"content": [{"op": "set", "path": "/start/x", "value": ' + "[" * 200 + "]" * 200 + "}]"), ["levels deep"]),
    "a list, not an object": ("[]", ["must be object, not array"]),
    "just a number": ("5", ["must be object, not number"]),
    "key written twice": ('{"api_version": 1, "id": "my-mod", "name": "x", "name": "y", "version": "1"}', ['has "name" twice']),
    "over 8 MiB": ('{"description": "' + "x" * (8 << 20) + '"}', ["at most 8 MiB"]),
    # Numbers
    "NaN": ('{"api_version": NaN, "id": "my-mod", "name": "x", "version": "1"}', ["api_version: NaN is not a number"]),
    "Infinity in a patch": (json.dumps(content({"op": "tower", "id": "t", "base": "DartMonkey", "patch": {"cost": float("inf")}})), ["content[0].patch.cost: Infinity"]),
    "1e999": (json.dumps(content()).replace("[]", '[{"op": "set", "path": "/start/cash", "value": 1e999}]'), ["content[0].value: 1e999 is not"]),
    "5,000 digits": (json.dumps(content()).replace("[]", '[{"op": "set", "path": "/start/cash", "value": ' + "9" * 5000 + "}]"), ["content[0].value: 999", "is not a number the game can read"]),
    "negative cash": (manifest(on_new_sandbox={"starting_cash": -5}), ["on_new_sandbox.starting_cash: must be 0 or more"]),
    "half a script tick": (content({**SCRIPT, "tick_interval": 0.5}), ["content[0].tick_interval: must be integer"]),
    # Types, fields and names
    "no id": (manifest(id=None), ['is missing "id"']),
    "number as text": (manifest(api_version="1"), ["api_version: must be"]),
    "API from the future": (manifest(api_version=9), ["api_version: must be one of 1, 2, 3"]),
    "id with capitals": (manifest(id="My Mod"), ["id:", "lowercase letters"]),
    "id with a line break": (manifest(id="my-mod\n"), ["id:", "lowercase letters"]),
    "id that leaves the folder": (manifest(id="../my-mod"), ["id:", "lowercase letters"]),
    "blank name": (manifest(name="  "), ["name: must not be blank"]),
    "name in two lines": (manifest(name="My\nmod"), ["name: holds a line break"]),
    "80 letters, 160 bytes": (manifest(name="\u00e9" * 80), ["name: must be at most 80 bytes long (it has 160"]),
    "misspelt field": (manifest(contnet=[]), ['"contnet"', "allowed here"]),
    "content as an object": (manifest(content={}), ["content: must be array"]),
    "content null": ({**manifest(), "content": None}, ["content: must be array, not null"]),
    "edit as text": (manifest(content=["tower"]), ["content[0]: must be an object"]),
    "unknown operation": (content({"op": "towre"}), ['content[0]: has an unknown "op": "towre"']),
    "operation as a list": (content({"op": ["tower"]}), ['content[0]: has an unknown "op"']),
    "field of another operation": (content({"op": "copy", "from": "/a", "path": "/b", "value": 1}), ['content[0]: has a key the game doesn\'t know: "value"']),
    "path without /": (content({"op": "set", "path": "towers/x", "value": 1}), ["content[0].path:", "start it with / and one of towers"]),
    "colour in words": (manifest(statuses=[{"id": "s", "on": "bloon", "duration": 1, "visual": {"tint": "red"}}]), ["statuses[0].visual.tint:", "#80ff80"]),
    "status that never ends": (manifest(statuses=[{"id": "s", "on": "bloon", "duration": 0}]), ["statuses[0].duration: must be more than 0"]),
    "half a character": ('{"api_version": 1, "id": "my-mod", "name": "\\ud83d", "version": "1"}', ["name: holds half a character"]),
    "17 scripts": (content(*[{**SCRIPT, "id": f"s{n}"} for n in range(17)]), ["content: has 17 scripts", "at most 16"]),
    "status in API 1": (manifest(api_version=1, statuses=[{"id": "s", "on": "bloon", "duration": 1}]), ['statuses: needs "api_version": 2']),
    "raise in API 2": (content({"op": "raise", "tower": "DartMonkey", "field": "stacks", "to": 5}), ["api_version", "3"]),
    "setting nobody defines": (content({"op": "set", "path": "/start/cash", "value": {"$setting": "cash"}}), ['uses the setting "cash"']),
    "setting with a bad default": (manifest(settings={"n": {"min": 0, "max": 10, "step": 5, "default": 7, "label": "N"}}), ["settings.n: the default (7)"]),
    "setting upside down": (manifest(settings={"n": {"min": 9, "max": 1, "step": 1, "default": 5, "label": "N"}}), ["settings.n: min (9) is more than max (1)"]),
    "the same status twice": (manifest(statuses=[{"id": "s", "on": "bloon", "duration": 1}] * 2), ['statuses: has two with the id "s"']),
    "status with an unlisted icon": (manifest(statuses=[{"id": "s", "on": "bloon", "duration": 1, "visual": {"icon": "icons/a.png"}}]), ['"icons/a.png" isn\'t in the mod\'s icons']),
    "damage without a tick": (manifest(statuses=[{"id": "s", "on": "bloon", "duration": 1, "tick_damage_per_stack": 1}]), ["statuses[0].tick_damage_per_stack: needs a tick"]),
    "script name with a slash": (content({**SCRIPT, "id": "a/b"}), ["content[0].id:", "a script's name is letters"]),
    "requires itself": (manifest(requires=["my-mod"]), ["requires: names this mod itself"]),
    # Files
    "missing module": (content({"op": "script", "id": "s", "module": "assets/scripts/s.wasm", "digest": "0" * 64}), ["content[0].module: assets/scripts/s.wasm isn't in the mod's folder"]),
    "changed module": (content({"op": "script", "id": "s", "module": "assets/scripts/s.wasm", "digest": "0" * 64}), ["digest differs", "build the mod again"], {"assets/scripts/s.wasm": b"\0asm"}),
    "module outside the folder": (content({"op": "script", "id": "s", "module": "assets/../../s.wasm", "digest": "0" * 64}), ["content[0].module:", "leaves the mod's folder"]),
    "missing icon": (manifest(icons=["icons/poison.png"]), ["icons[0]: assets/icons/poison.png isn't in the mod's folder"]),
    "icon that is a text": (manifest(icons=["icons/poison.png"]), ["icons[0]: assets/icons/poison.png isn't a PNG"], {"assets/icons/poison.png": b"hello"}),
    "missing shader": (manifest(shaders={"targets": {"sprites": {"fragment": "shaders/red.glsl"}}}), ["shaders.targets.sprites.fragment: assets/shaders/red.glsl isn't"]),
    "missing model": (content(MODEL), ["content[0].asset: assets/robot/meta.json isn't in the mod's folder"]),
    "missing gallery picture": (manifest(gallery=["shots/one.png"]), ["gallery[0]: shots/one.png isn't in the mod's folder"]),
    "picture outside the folder": (manifest(icon="../secret.png"), ["icon:", "leaves the mod's folder"]),
    "picture with an absolute path": (manifest(icon="/etc/passwd.png"), ["icon:", "inside the mod's folder"]),
    "picture name of 5,000 letters": (manifest(icon="a" * 5000), ["icon: must be at most 128 characters"]),
    "20,000 mistakes": (manifest(content=[{"op": "x"}] * 20_000), ["20000 problems", "and 19940 more"]),
    "50,000 required mods": (manifest(requires=[f"m{n}" for n in range(50_000)]), ["requires: takes at most 32"]),
}
# name: (the author script, words its message must have[, other files])
BUILT = {
    "syntax error": ('mod = Mod("my-mod", "x"\nmod.set("/a", 1)\n', ["mod.py, line 1: SyntaxError"]),
    "indented wrongly": ('mod = Mod("my-mod", "x")\n  mod.set("/a", 1)\n', ["mod.py, line 2: IndentationError"]),
    "misspelt name": ('mod = Mod("my-mod", "x")\nmdo.set("/a", 1)\n', ["mod.py, line 2: NameError", "mdo"]),
    "misspelt method": ('mod = Mod("my-mod", "x")\nmod.twoer("a")\n', ["mod.py, line 2: AttributeError", "twoer"]),
    "unknown argument": ('mod = Mod("my-mod", "x")\nmod.tower("a").shop(befor="b")\n', ["mod.py, line 2: TypeError", "befor"]),
    "division by zero": ('mod = Mod("my-mod", "x")\nmod.set("/a", 1 / 0)\n', ["mod.py, line 2: ZeroDivisionError"]),
    "endless recursion": ('mod = Mod("my-mod", "x")\ndef f(): return f()\nf()\n', ["mod.py, line 2: RecursionError"]),
    "missing import": ('import nothing_of_that_name\nmod = Mod("my-mod", "x")\n', ["mod.py, line 1: ModuleNotFoundError"]),
    "exit": ('mod = Mod("my-mod", "x")\nexit()\n', ["stops itself with exit()"]),
    "no mod": ("x = 1\n", ["must define mod = Mod(...)"]),
    "not UTF-8": (b'mod = Mod("my-mod", "\xe9")\n', ["mod.py", "SyntaxError", "UTF-8"]),
    "zero bytes": (b'mod = Mod("my-mod", "x")\n\0\n', ["mod.py", "null bytes"]),
    "bad id": ('mod = Mod("My Mod", "x")\n', ["mod.py, line 1: Use a lowercase mod ID"]),
    "id that is a number": ("mod = Mod(5, 'x')\n", ["mod.py, line 1: Mod(...) was given a value of the wrong kind"]),
    "duration as text": ('mod = Mod("my-mod", "x", api_version=2)\nmod.status("s", on="bloon", duration="long")\n', ["mod.py, line 2: status(...) was given a value of the wrong kind"]),
    "category nobody knows": ('mod = Mod("my-mod", "x")\nmod.existing_tower("DartMonkey").shop(category="monkeys")\n', ["mod.py, line 2: category is primary, military, magic, support, not 'monkeys'"]),
    "squad category": ('mod = Mod("my-mod", "x")\nmod.squad("s", "DartMonkey", [], category="x")\n', ["mod.py, line 2: category is primary"]),
    "a set as a value": ('mod = Mod("my-mod", "x")\nmod.set("/start/cash", {1, 2})\n', ["content[0] (set /start/cash) can't be written to mod.json", "set is not JSON"]),
    "nan": ('mod = Mod("my-mod", "x")\nmod.set("/a", 1).set("/b", float("nan"))\n', ["content[1] (set /b)", "nan and inf aren't numbers"]),
    "a list that holds itself": ('mod = Mod("my-mod", "x")\nx = []\nx.append(x)\nmod.set("/a", x)\n', ["content[0] (set /a)", "holds itself"]),
    "nested 100,000 deep": ('mod = Mod("my-mod", "x")\nx = []\nfor _ in range(100000): x = [x]\nmod.set("/a", x)\n', ["content[0] (set /a)", "nested too deep"]),
    "half a character": ('mod = Mod("my-mod", "\\ud83d")\n', ["name can't be written", "half a character"]),
    "missing script file": ('mod = Mod("my-mod", "x")\nmod.script("s", file="s.rhai")\n', ["mod.py, line 2: can't find", "s.rhai"]),
    "script file is a folder": ('mod = Mod("my-mod", "x")\nmod.script("s", file="s.rhai")\n', ["mod.py, line 2:", "s.rhai is a folder"], {"s.rhai/x": b""}),
    "script not UTF-8": ('mod = Mod("my-mod", "x")\nmod.script("s", file="s.rhai")\n', ["mod.py, line 2:", "s.rhai isn't UTF-8 text"], {"s.rhai": b"\xff\xfe"}),
    "script too long": ('mod = Mod("my-mod", "x")\nmod.script("s", file="s.rhai")\n', ["mod.py, line 2: Script exceeds 32 KiB (s.rhai has 40,000 bytes)"], {"s.rhai": b"/" * 40_000}),
    "script name that leaves the folder": ('mod = Mod("my-mod", "x", api_version=2)\nmod.script("../../../escaped", "fn on_tick(ctx) { [] }", present="p.rhai")\n', ["mod.py, line 2: A script name is letters"], {"p.rhai": b"fn on_frame(dt) { }"}),
    "module that isn't one": ('mod = Mod("my-mod", "x", api_version=2)\nmod.wasm_script("s", file="s.wasm")\n', ["mod.py, line 2: Not a Wasm module"], {"s.wasm": b"MZ"}),
    "file outside the folder": ('mod = Mod("my-mod", "x")\nmod.manifest["content"].append(dict(op="script", id="s", module="../../escaped.wasm"))\n', ["'../../escaped.wasm' leaves the mod's folder"]),
    "damaged model": ('mod = Mod("my-mod", "x")\nmod.tower("t").model("robot")\n', ["mod.py, line 2:", "meta.json is damaged", "bake the model again"], {"assets/robot/meta.json": b"{"}),
    "model with a bad muzzle": ('mod = Mod("my-mod", "x")\nmod.tower("t").model("robot")\n', ["mod.py, line 2: assets/robot/meta.json has a muzzle"], {"assets/robot/meta.json": b'{"mod_socket": {"muzzle": 5}}'}),
    "shader not UTF-8": ('mod = Mod("my-mod", "x", api_version=2)\nmod.shader_hook("sprites", "shaders/a.glsl")\n', ["mod.py, line 2:", "a.glsl isn't UTF-8 text"], {"assets/shaders/a.glsl": b"\xff"}),
    "icon that is a text": ('mod = Mod("my-mod", "x", api_version=2)\nmod.icon_file("icons/a.png")\n', ["mod.py, line 2: assets/icons/a.png must be a PNG"], {"assets/icons/a.png": b"hello"}),
    "icon outside the folder": ('mod = Mod("my-mod", "x", api_version=2)\nmod.icon_file("../a.png", source="a.png")\n', ["mod.py, line 2: An icon is <folder>/<file>.png"], {"a.png": PNG}),
    "over 10 MiB": ('mod = Mod("my-mod", "x")\n', ["10 MiB", "largest file is assets/big/a.bin, 11.0 MiB"], {"assets/big/a.bin": bytes(11 << 20)}),
}


def run(tool, *args, seconds=30):
    return subprocess.run([sys.executable, "-X", "utf8", "-I", str(ROOT / "tools" / tool), *map(str, args)],
                          capture_output=True, text=True, encoding="utf-8", timeout=seconds)


class Broken(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory(prefix="rrbtd6-broken-")
        self.addCleanup(temp.cleanup)
        # (Deep enough that a path with a few .. in it still lands in the folder looked over.)
        self.root = Path(temp.name).resolve()
        self.mods = self.root / "a" / "b" / "mods"
        self.mods.mkdir(parents=True)

    def lay(self, folder, files):
        for name, data in files.items():
            path = folder / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data if isinstance(data, bytes) else data.encode("utf-8", "surrogatepass"))
        return folder

    def outside(self, folder):
        return sorted(str(p.relative_to(self.root)) for p in self.root.rglob("*") if p.is_file() and folder not in p.parents)

    def test_there_are_enough_of_them(self):
        self.assertGreaterEqual(len(CHECKED) + len(BUILT), 60)

    def test_mod_check(self):
        """In this process, for speed: what `main` prints is what the command prints."""
        for number, (name, (data, words, *more)) in enumerate(CHECKED.items()):
            with self.subTest(mod=name):
                text = data if isinstance(data, (str, bytes)) else json.dumps(data)
                folder = self.lay(self.mods / str(number) / "my-mod", {"mod.json": text, **(more[0] if more else {})})
                out, err, start = io.StringIO(), io.StringIO(), time.monotonic()
                with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
                    code = checker.main([str(folder)])
                said = out.getvalue() + err.getvalue()
                self.assertEqual(code, 1, said[:500])
                self.assertIn(str(folder / "mod.json"), said, "it names the file")
                for word in words:
                    self.assertIn(word, said)
                self.assertLess(time.monotonic() - start, 10)
                self.assertLess(max(map(len, said.splitlines())), 900)

    def test_where_a_path_may_start_is_as_in_the_game(self):
        import re
        code = (ROOT / "renderer/src/mod_content.rs").read_text(encoding="utf-8")
        roots = re.search(r'matches!\(root,((?:"\w+"\|?)+)\)', code).group(1)
        self.assertEqual(sorted(checker.ROOTS), sorted(re.findall(r'"(\w+)"', roots)))

    def test_the_mods_without_the_mistakes_pass(self):
        """Each kind of file, all there: no message is about a good mod."""
        import hashlib
        wasm = b"\0asm\1\0\0\0"
        good = content({"op": "script", "id": "s", "module": "assets/scripts/s.wasm", "digest": hashlib.sha256(wasm).hexdigest()}, MODEL,
                       {"op": "set", "path": "/start/cash", "value": {"$setting": "n"}}, icon="art/icon.png", gallery=["shots/one.png"],
                       icons=["icons/poison.png"], shaders={"targets": {"sprites": {"fragment": "shaders/red.glsl"}}},
                       settings={"n": {"min": 0, "max": 10, "step": 5, "default": 5, "label": "N"}}, name="M\u00f6d \U0001f3b2")
        files = {"mod.json": json.dumps(good), "assets/scripts/s.wasm": wasm, "assets/robot/meta.json": "{}", "art/icon.png": PNG,
                 "shots/one.png": PNG, "assets/icons/poison.png": PNG, "assets/shaders/red.glsl": RED}
        folder = self.lay(self.mods / "my-mod", files)
        self.assertEqual(run("mod_check.py", folder).stdout, f"{folder / 'mod.json'}: OK\n")
        renamed = folder.rename(self.mods / "copy of my-mod")
        self.assertIn('named "copy of my-mod"; name it "my-mod"', run("mod_check.py", renamed).stdout)

    def test_paths_that_are_not_a_mod(self):
        (self.mods / "empty").mkdir()
        self.lay(self.mods / "unbuilt", {"mod.py": "x"})
        (self.mods / "folder/mod.json").mkdir(parents=True)
        for path, words in (("empty", ["no such file", "mod.json"]), ("unbuilt", ["build it first"]), ("folder", ["is a folder"]), ("nothing here", ["no such file"])):
            with self.subTest(path=path):
                result = run("mod_check.py", self.mods / path)
                self.assertEqual((result.returncode, result.stdout), (1, ""))
                self.assertEqual(len(result.stderr.splitlines()), 1)
                for word in words:
                    self.assertIn(word, result.stderr)
        schema = self.lay(self.mods, {"list.json": "[]"}) / "list.json"
        result = run("mod_check.py", self.mods / "empty", "--schema", schema)
        self.assertEqual(result.returncode, 2)
        self.assertIn("isn't the schema", result.stderr)

    def zip(self, name, files, change=None):
        path = self.mods / name
        with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as archive:
            for entry, data in files:
                archive.writestr(entry, data)
        if change:
            path.write_bytes(change(path.read_bytes()))
        return path

    def test_zips(self):
        good = ("my-mod/mod.json", json.dumps(manifest()))
        link = zipfile.ZipInfo("my-mod/link")
        link.external_attr = 0o120777 << 16
        noise = os.urandom(3000)

        def encrypted(data):
            at = data.index(b"PK\1\2")
            return data[:6] + b"\1" + data[7:at + 8] + b"\1" + data[at + 9:]

        zips = {
            "not a zip": ([], lambda data: b"this is a text", ["can't be read as a zip"]),
            "empty": ([], lambda data: b"", ["can't be read as a zip"]),
            "cut in half": ([good, ("my-mod/assets/x/a.bin", noise)], lambda data: data[:len(data) // 2], ["can't be read as a zip"]),
            "nothing in it": ([], None, ["needs one folder"]),
            "mod.json at the top": ([("mod.json", good[1])], None, ["not in a folder"]),
            "two mods": ([good, ("other/mod.json", good[1])], None, ["needs one folder", "it has 2"]),
            "out through ..": ([good, ("my-mod/../../escaped.txt", "x")], None, ['"my-mod/../../escaped.txt": is outside']),
            "absolute path": ([good, ("/tmp/escaped.txt", "x")], None, ["escaped.txt", "is outside"]),
            # (Put in afterwards: on Windows zipfile itself turns them into slashes.)
            "backslashes": ([good, ("my-mod|assets|a.txt", "x")], lambda data: data.replace(b"my-mod|assets|", b"my-mod\\assets\\"), ["is outside"]),
            "a device's name": ([good, ("my-mod/assets/x/con.txt", "x")], None, ["con.txt", "can't unpack a file with this name"]),
            "an odd name": ([good, ("my-mod/assets/x/caf\u00e9.txt", "x")], None, ["can't unpack a file with this name"]),
            "a link": ([good, (link, "/etc/passwd")], None, ["link or special file"]),
            "the same file twice": ([good, ("my-mod/Icon.png", "x"), ("my-mod/icon.png", "x")], None, ["in the zip twice"]),
            "a file and a folder": ([good, ("my-mod/assets", "x"), ("my-mod/assets/x/a.txt", "x")], None, ["both a file and a folder"]),
            "600 files": ([good] + [(f"my-mod/assets/x/{n}.txt", "x") for n in range(600)], None, ["601 files", "at most 512"]),
            "11 MiB unpacked": ([good, ("my-mod/assets/x/a.bin", bytes(11 << 20))], None, ["unpacks to 11.0 MiB"]),
            "a damaged file": ([good, ("my-mod/assets/x/a.bin", noise)], lambda data: data.replace(noise[1000:1010], bytes(10)), ["a.bin", "can't be unpacked"]),
            "a password": ([good], encrypted, ["is encrypted"]),
            "a broken mod.json": ([("my-mod/mod.json", "{")], None, ["mod.json, line 1"]),
            "a mistake in mod.json": ([("my-mod/mod.json", json.dumps(manifest(api_version=9)))], None, ["api_version: must be one of"]),
            "a folder with another name": ([("other/mod.json", good[1])], None, ['name it after the mod\'s id, "my-mod"']),
            "a missing icon": ([("my-mod/mod.json", json.dumps(manifest(icons=["icons/a.png"])))], None, ["icons[0]: assets/icons/a.png isn't"]),
        }
        for name, (files, change, words) in zips.items():
            with self.subTest(zip=name):
                path = self.zip("mod.zip", files, change)
                before = self.outside(self.mods)
                out, err = io.StringIO(), io.StringIO()
                with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
                    code = checker.main([str(path)])
                said = out.getvalue() + err.getvalue()
                self.assertEqual(code, 1, said)
                self.assertIn(str(path), said)
                for word in words:
                    self.assertIn(word, said)
                self.assertEqual((sorted(p.name for p in self.mods.iterdir()), self.outside(self.mods)), (["mod.zip"], before), "nothing is unpacked")
        self.assertEqual(run("mod_check.py", self.zip("mod.zip", [good])).stdout, f"{self.mods / 'mod.zip'}: OK\n")

    def test_modsdk(self):
        from concurrent.futures import ThreadPoolExecutor
        mods = {name: self.lay(self.mods / str(number) / "my-mod", {"mod.py": script, **(more[0] if more else {})})
                for number, (name, (script, _, *more)) in enumerate(BUILT.items())}
        before = {str(p) for p in self.root.rglob("*")}
        with ThreadPoolExecutor(4) as pool:
            results = dict(zip(mods, pool.map(lambda folder: run("modsdk.py", "build", folder / "mod.py"), mods.values())))
        for name, result in results.items():
            with self.subTest(mod=name):
                self.assertNotEqual(result.returncode, 0)
                self.assertNotIn("Traceback", result.stderr)
                self.assertIn("mod", result.stderr.splitlines()[-1])
                for word in BUILT[name][1]:
                    self.assertIn(word, result.stderr)
                self.assertFalse((mods[name] / "mod.json").exists())
        self.assertEqual({str(p) for p in self.root.rglob("*")} - before, set(), "a mod that isn't built leaves nothing behind")

    def test_modsdk_out(self):
        folder = self.lay(self.mods / "my-mod", {"mod.py": 'mod = Mod("my-mod", "x")\n'})
        for out, words in ((self.mods, "is a folder; --out names the file"), (folder / "mod.py" / "mod.json", "mod.py")):
            with self.subTest(out=out):
                result = run("modsdk.py", "build", folder / "mod.py", "--out", out)
                self.assertEqual(result.returncode, 1)
                self.assertNotIn("Traceback", result.stderr)
                self.assertIn(words, result.stderr)
        self.assertEqual(run("modsdk.py", "build", folder / "mod.py").returncode, 0)


if __name__ == "__main__":
    unittest.main()
