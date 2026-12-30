"""Small models made here, good and broken, through tools/mod_model.py and (with a stand-in for Blender)
tools/blender_mod_model.py: a mistake is one line that says what to fix, and leaves no half-written model."""
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import unittest
import zlib

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))
import mod_model as model
sys.path.pop(0)

TRIANGLE = "v 0 0 0\nv 1 0 0\nv 1 1 0\nf 1 2 3\n"


def chunk(kind, body):
    return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))


def png(width=2, height=2, rows=None, color=2):
    rows = (b"\0" + b"\x80" * width * 3) * height if rows is None else rows
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">2I5B", width, height, 8, color, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


# Name: the OBJ, and what the message must say after the file's name.
BROKEN = {
    "empty": ("", "no faces found"),
    "points only": ("v 0 0 0\n", "no faces found"),
    "UTF-16": (TRIANGLE.encode("utf-16"), "not a text OBJ"),
    "another format": (bytes(range(256)) * 9, "not a text OBJ"),
    "cut off in a vertex": ("v 0 0 0\nv 1 0", "line 2: a vertex needs three numbers"),
    "cut off in a face": (TRIANGLE[:-2], "line 4: a face needs at least three corners"),
    "larger than a 32-bit float": (TRIANGLE.replace("v 1 1", "v 1e39 1"), "line 3: 1e39 is not a size the game can hold"),
    "far larger": (TRIANGLE.replace("v 0 0", "v 1e300 1e300"), "line 1: 1e300 is not a size"),
    "not a number": (TRIANGLE.replace("v 1 1", "v nan 1"), "line 3: nan is not a size"),
    "5,000 digits": (TRIANGLE.replace("v 1 1", "v " + "9" * 5000 + " 1"), "line 3: 9999999999"),
    "huge texture coordinate": ("v 0 0 0\nvt 1e39 0\nf 1/1 1/1 1/1\n", "line 2: 1e39"),
    "corner without a vertex": (TRIANGLE.replace("f 1", "f /1"), "line 4: '' is not the number of a vertex"),
    "corner with a decimal": (TRIANGLE.replace("f 1", "f 1.0"), "line 4: '1.0' is not the number of a vertex"),
    "corner of 5,000 digits": (TRIANGLE.replace("f 1", "f " + "9" * 5000), "line 4: '9999999999"),
    "a line that goes on": (TRIANGLE.replace("2 3", "2 \\\n3"), "line 4: the line goes on after a backslash"),
    "a very long line": (TRIANGLE + "f 1 2 " + "x" * 100000, "line 5: 'xxxxxxxxxx"),
}

PICTURES = {
    "empty": (b"", "the file is empty"),
    "text": (b"hello", "this is not a PNG"),
    "a JPEG": (b"\xff\xd8\xff\xe0" + bytes(40), "it is a JPEG"),
    "cut off": (png()[:45], "cut off"),
    "without its end": (png()[:-12], "cut off"),
    "damaged": (png()[:42] + b"??" + png()[44:], "damaged"),
    "too few rows": (png(rows=b"\0" + b"\x80" * 6), "cut off"),
    "not packed": (png()[:33] + chunk(b"IDAT", b"not zlib") + chunk(b"IEND", b""), "damaged"),
    "unknown colors": (png(color=5), "damaged"),
    "100,000 wide": (png(100000, 100000, b"\0"), "more than the game opens"),
}

# Enough of Blender's Python module for the exporter: one box-less mesh whose triangle count can change.
BLENDER = '''
import json, sys, types
case = json.loads(sys.argv[1])
class Vec:
    def __init__(self, *v): self.x, self.y, self.z = v
class Matrix:
    translation = Vec(1, -2, 3)
    def __matmul__(self, v): return Vec(v.x * case.get("scale", 1), v.y, v.z)
    def determinant(self): return case.get("scale", 1)
N = types.SimpleNamespace
class Object:
    hide_render = False; matrix_world = Matrix()
    def __init__(self, name, type): self.name, self.type = name, type
    def evaluated_get(self, graph): return self
    def to_mesh(self):
        count = case.get("triangles", 2) + (case.get("grows", 0) if scene.frame > 2 else 0)
        corners = [Vec(0, 0, 0), Vec(1, 0, 0), Vec(1, 0, 1)]
        return N(vertices=[N(co=v) for v in corners], loops=[N(vertex_index=i % 3) for i in range(count * 3)], uv_layers=N(active=None),
                 calc_loop_triangles=lambda: None, loop_triangles=[N(loops=(i * 3, i * 3 + 1, i * 3 + 2)) for i in range(count)])
    def to_mesh_clear(self): pass
objects = [Object("Body", "MESH")] * case.get("meshes", 1)
scene = N(render=N(fps=case.get("fps", 60), fps_base=1), objects=objects, frame=0)
scene.frame_set = lambda frame: setattr(scene, "frame", frame)
sys.modules["bpy"] = N(context=N(scene=scene, evaluated_depsgraph_get=lambda: None),
                       data=N(collections={}, objects={} if case.get("muzzle") == 0 else {"Muzzle": Object("Muzzle", "EMPTY")}))
import runpy
tool = sys.argv[2]; sys.argv = ["blender", "--python", tool, *sys.argv[3:]]
runpy.run_path(tool, run_name="__main__")
'''


class ModelMistakes(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.good = self.root / "good.obj"
        self.good.write_text(TRIANGLE)

    def run_tool(self, *args, code=None, cwd=None):
        command = [sys.executable, "-I", *(("-c", code) if code else (str(TOOLS / "mod_model.py"),)), *map(str, args)]
        result = subprocess.run(command, capture_output=True, text=True, encoding="utf-8", timeout=60, cwd=cwd, env={**os.environ, "PYTHONUTF8": "1"})
        self.assertNotIn("Traceback", result.stderr)
        return result

    def refused(self, words, *args, **kwargs):
        result = self.run_tool(*args, **kwargs)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertEqual(len(result.stderr.strip().splitlines()), 1, result.stderr)
        self.assertLess(len(result.stderr), 700)
        self.assertIn(words, result.stderr)
        return result.stderr

    def test_a_broken_obj_is_one_line_naming_the_place(self):
        out = self.root / "out"
        for name, (text, words) in BROKEN.items():
            with self.subTest(name):
                path = self.root / "broken.obj"
                path.write_bytes(text if isinstance(text, bytes) else text.encode())
                self.assertIn(str(path), self.refused(words, "import", path, "--out", out))
                self.assertFalse(out.exists())

    def test_a_texture_the_game_cannot_open_is_refused(self):
        out = self.root / "out"
        for name, (data, words) in PICTURES.items():
            with self.subTest(name):
                path = self.root / "skin.png"
                path.write_bytes(data)
                self.assertIn(str(path), self.refused(words, "import", self.good, "--out", out, "--texture", path))
                self.assertFalse(out.exists())
        for data in (png(), png(1, 1), png(300, 200)):
            path.write_bytes(data)
            model.check_png(path)

    def test_a_model_over_the_limit_says_how_far(self):
        path = self.root / "large.obj"
        path.write_text("v 0 0 0\nv 1 0 0\nv 1 1 0\n" + "f 1 2 3\n" * 20000)
        self.assertEqual(len(model.obj(path)[0]), 60000)
        path.write_text("v 0 0 0\nv 1 0 0\nv 1 1 0\n" + "f 1 2 3\n" * 100000)
        with self.assertRaisesRegex(ValueError, "300,000 split vertices and 100,000 triangles; the limit is 60,000"):
            model.obj(path)

    def test_a_refused_model_leaves_the_one_there_untouched(self):
        out = self.root / "out"
        self.assertEqual(self.run_tool("import", self.good, "--out", out).returncode, 0)
        before = {p.name: p.read_bytes() for p in out.iterdir()}
        vertices, indices = model.obj(self.good)
        rest = [v[:3] for v in vertices]
        for clips, extra, words in [
                ([("Idle", [rest], 60, True), ("Attack", [[(1e300, 0, 0)] * 3], 60, False)], {}, "beyond"),
                ([("Idle", [rest], 60, True), ("Attack", [rest, rest[:2]], 60, False)], {}, "frame 2 of Attack has 2 split vertices, the model 3"),
                ([("Idle", [rest] * 601, 60, True)], {}, "Idle has 601 at 60"),
                ([("Idle", [rest], 60, True)], {"muzzle": (1e300, 0, 0)}, "muzzle"),
                ([("Idle", [rest], 60, True)], {"muzzle": (0, 8)}, "muzzle"),
                ([("Idle", [rest], 60, True)], {"release": 6}, "release time is 6")]:
            with self.subTest(words):
                with self.assertRaisesRegex(ValueError, words):
                    model.bake(out, vertices, indices, clips, **extra)
                self.assertEqual({p.name: p.read_bytes() for p in out.iterdir()}, before)

    def test_folders_that_cannot_be_used(self):
        self.refused("is a file; the model needs a folder there", "import", self.good, "--out", self.good)
        self.refused("is a file; the model needs a folder there", "import", self.good, "--out", self.good / "robot")
        self.refused("use a lowercase mod folder name", "template", self.root / "My Mod")
        self.assertFalse((self.root / "My Mod").exists())
        here = self.root / "my-mod"
        here.mkdir()
        self.assertEqual(self.run_tool("template", ".", cwd=here).returncode, 0)
        self.assertIn('Mod("my-mod",', (here / "mod.py").read_text())

    def test_a_model_that_will_look_wrong_says_why(self):
        skin = self.root / "skin.png"
        skin.write_bytes(png())
        materials = self.root / "materials.obj"
        materials.write_text("mtllib a.mtl\n" + TRIANGLE)
        out = self.root / "out"
        self.assertIn("plain white", self.run_tool("import", materials, "--out", out).stdout)
        self.assertIn("no texture coordinates", self.run_tool("import", materials, "--out", out, "--texture", skin).stdout)
        materials.write_text("mtllib a.mtl\nv 0 0 0\nv 1 0 0\nv 1 1 0\nvt 0 0\nvt 1 1\nf 1/1 2/2 3/2\n")
        self.assertEqual(self.run_tool("import", materials, "--out", out, "--texture", skin).stdout, "")

    def test_the_blender_exporter(self):
        out = self.root / "out"
        options = ["--out", out, "--idle", 1, 2, "--attack", 3, 8, "--release", 4]
        def args(case, *more): return [json.dumps(case), TOOLS / "blender_mod_model.py", *more]
        for case, more, words in [
                ({}, options, "Put -- before the options"),
                ({"meshes": 0}, ["--", *options], "No mesh objects to export: the scene has none"),
                ({"muzzle": 0}, ["--", *options], "Add an Empty named Muzzle"),
                ({"fps": 240}, ["--", *options], "The scene runs at 240 FPS"),
                ({}, ["--", *options, "--release", 99], "--release 99 is outside --attack 3 8"),
                ({}, ["--", *options, "--idle", 9, 2], "--idle 9 2: give the first and the last frame"),
                ({}, ["--", *options, "--texture", self.root / "none.png"], "No such file:"),
                ({"grows": 1}, ["--", *options], "frame 1 of CustomAttack has 9 split vertices, the model 6"),
                ({"triangles": 20001}, ["--", *options], "60,003 split vertices")]:
            with self.subTest(words):
                self.assertTrue(self.refused(words, *args(case, *more), code=BLENDER).startswith("blender_mod_model: "))
                self.assertFalse(out.exists())
        # The faces of an object mirrored with a negative scale still look outwards.
        normals = []
        for scale in (1, -1):
            self.assertEqual(self.run_tool(*args({"scale": scale}, "--", *options), code=BLENDER).returncode, 0)
            normals.append(struct.unpack_from("<6f", (out / "anim.bin").read_bytes())[3:])
        self.assertEqual(normals[0], normals[1])
        self.assertNotEqual(normals[0], (0, 0, 0))


if __name__ == "__main__":
    unittest.main()
