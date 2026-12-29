"""What setup does for an update run by a launcher up to 0.876 (tools/old_launcher.py)."""
import contextlib
import io
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import old_launcher as ol


class OldLauncherTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
        self.addCleanup(tmp.cleanup)
        self.install = Path(tmp.name) / "RustTD6"
        self.out = self.install / "update/payload/local_extracted"
        self.out.mkdir(parents=True)
        (self.install / "local_extracted").mkdir()
        env = mock.patch.dict(os.environ, {"RRBTD6_NO_DIALOGS": "1"})
        env.start()
        self.addCleanup(env.stop)
        os.environ.pop("RRBTD6_LAUNCHER_ASKS", None)

    def quiet(self, fn, *args):
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            fn(*args)
        return said.getvalue()

    def test_only_an_update_by_an_older_launcher(self):
        self.assertEqual(ol.install_being_updated(self.out.parent), self.install)
        self.assertIsNone(ol.install_being_updated(self.install), "a first setup")
        with mock.patch.dict(os.environ, {"RRBTD6_LAUNCHER_ASKS": "1"}):
            self.assertIsNone(ol.install_being_updated(self.out.parent), "a launcher that asks itself")

    def test_a_full_disk_is_said_before_the_work(self):
        usage = shutil.disk_usage(self.out)
        with mock.patch.object(ol.shutil, "disk_usage", return_value=usage._replace(free=3 << 30)):
            with self.assertRaises(SystemExit) as stop:
                ol.check_space(self.out)
        self.assertTrue(stop.exception.code.startswith("Not enough free disk space: the update needs about"))
        with mock.patch.object(ol.shutil, "disk_usage", return_value=usage._replace(free=300 << 30)):
            ol.check_space(self.out)

    def test_reasons_are_plain_words(self):
        for error, words in [(OSError(28, "No space left on device"), "Free up some space"), (MemoryError(), "ran out of memory"),
                             (SystemExit("Error: BTD6's files are incomplete in C:/x (they changed)."), "Let Steam or Epic finish"),
                             (SystemExit("PermissionError: [WinError 32] in use"), "antivirus"), (ValueError("x"), "Something went wrong")]:
            text = ol.reason(error)
            self.assertIn(words, text)
            self.assertNotIn("Error", text)

    def test_a_failure_gives_the_space_back_and_leaves_the_install(self):
        (self.out / "big").write_bytes(b"x")
        said = self.quiet(ol.failed, self.out, MemoryError())
        self.assertIn("You can still play the version you have", said)
        self.assertFalse(self.out.exists())
        self.assertTrue((self.install / "local_extracted").is_dir())

    @unittest.skipUnless(os.name == "nt", "Windows locks open files")
    def test_the_game_is_waited_for(self):
        shutil.copy2(Path(os.environ["SystemRoot"], "System32/ping.exe"), self.install / ol.GAME)
        self.assertEqual(self.quiet(ol.wait_until_closed, self.install), "", "closed: no wait")
        game = subprocess.Popen([str(self.install / ol.GAME), "-n", "60", "127.0.0.1"], stdout=subprocess.DEVNULL)
        self.addCleanup(game.kill)
        time.sleep(0.5)
        self.assertTrue(ol.is_open(self.install / ol.GAME))
        threading.Timer(1.5, game.kill).start()
        self.assertIn("| Close the game to finish the update | ETA:", self.quiet(ol.wait_until_closed, self.install, 0.2))

    @unittest.skipUnless(os.name == "nt", "Windows locks open files")
    def test_a_held_file_is_waited_for(self):
        held = open(self.out / "a.bin", "wb")
        threading.Timer(1.0, held.close).start()
        self.assertIn("Finishing the update", self.quiet(ol.wait_until_movable, self.out, 20, 0.2))
        self.assertTrue((self.out / "a.bin").is_file())
        self.assertFalse(self.out.with_name("local_extracted.moving").exists())


if __name__ == "__main__":
    unittest.main()
