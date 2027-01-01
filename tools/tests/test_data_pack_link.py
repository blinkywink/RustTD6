"""The relink's link step: a file held by another program, and a list's older spelling in other capitals."""
import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import data_pack  # noqa: E402

# Opens argv[1] with no sharing at all (no read, write or delete by others) for argv[2] seconds.
HOLDER = """
import ctypes, sys, time
from ctypes import wintypes
k = ctypes.WinDLL("kernel32", use_last_error=True)
k.CreateFileW.restype = wintypes.HANDLE
k.CreateFileW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, ctypes.c_void_p, wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE]
h = k.CreateFileW(sys.argv[1], 0x80000000, 0, None, 3, 0, None)
assert h != wintypes.HANDLE(-1).value, ctypes.get_last_error()
print("held", flush=True)
time.sleep(float(sys.argv[2]))
"""


class LinkTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def write(self, rel, data):
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        return path

    def hold(self, path, seconds):
        holder = subprocess.Popen([sys.executable, "-I", "-c", HOLDER, str(path), str(seconds)], stdout=subprocess.PIPE, text=True)
        self.addCleanup(holder.wait)
        self.addCleanup(holder.stdout.close)
        self.assertEqual(holder.stdout.readline().strip(), "held")

    @unittest.skipUnless(os.name == "nt", "Windows file sharing")
    def test_a_target_held_for_a_moment_is_waited_out(self):
        src, dest = self.write("a/new.png", b"new"), self.write("b/old.png", b"old")
        self.hold(dest, 1.0)
        began = time.monotonic()
        data_pack.link(src, dest)
        self.assertGreater(time.monotonic() - began, 0.5)
        self.assertEqual(dest.read_bytes(), b"new")
        self.assertEqual(list(dest.parent.iterdir()), [dest])

    @unittest.skipUnless(os.name == "nt", "Windows file sharing")
    def test_a_target_that_stays_held_fails_and_leaves_nothing_half_made(self):
        src, dest = self.write("a/new.png", b"new"), self.write("b/old.png", b"old")
        self.hold(dest, 9.0)
        with self.assertRaises(PermissionError):
            data_pack.link(src, dest)
        self.assertEqual(list(dest.parent.iterdir()), [dest])

    def test_the_same_file_already_there_is_done(self):
        src = self.write("a/new.png", b"new")
        dest = self.root / "b/new.png"
        data_pack.link(src, dest)
        data_pack.link(src, dest)
        self.assertEqual(dest.read_bytes(), b"new")
        self.assertEqual(list(dest.parent.iterdir()), [dest])

    def test_a_list_naming_an_effect_in_other_capitals_writes_nothing_over_it(self):
        # As a fresh install had it on Dec 30: one picture under several names, the list's StompFx being StompFX on disk.
        shared = self.write("effects/ETnAbilityPulse/tex/a.png", b"picture")
        twin = self.root / "effects/StompFX/tex/a.png"
        twin.parent.mkdir(parents=True)
        os.link(shared, twin)
        manifest = {rel: data_pack.content_hash(shared) for rel in
                    ("effects/ETnAbilityPulse/tex/a.png", "effects/StompFx/tex/a.png")}
        report = data_pack.relink(self.root, {"files": manifest})
        self.assertEqual((report["missing"], report["used"]), (0, []))
        self.assertEqual(sorted(p.name for p in (self.root / "effects").iterdir()), ["ETnAbilityPulse", "StompFX"])
        self.assertEqual(twin.read_bytes(), b"picture")

    def test_an_empty_file_is_not_linked_from_another_empty_one(self):
        self.write("models/extra/Ball/anim_q.bin", b"")
        self.write("models/extra/Chain/meta.json", b"{}")
        meta = data_pack.content_hash(self.root / "models/extra/Chain/meta.json")
        report = data_pack.relink(self.root, {"files": {"models/extra/Chain/anim_q.bin": data_pack.EMPTY,
                                                        "models/extra/Chain/meta.json": meta}})
        self.assertEqual(report["used"], [])
        self.assertFalse((self.root / "models/extra/Chain/anim_q.bin").exists())

    def test_the_word_packer_drops_an_empty_source_an_earlier_relink_left(self):
        sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "assets"))
        import word_anims
        self.write("m/meta.json", b'{"quant": [1], "vertex_count": 4, "anims": [{"offset": 0, "frames": 1}]}')
        empty = self.write("m/anim_q.bin", b"")
        self.assertEqual(word_anims.pack(self.root / "m", True), (0, 0))
        self.assertFalse(empty.exists())


if __name__ == "__main__":
    unittest.main()
