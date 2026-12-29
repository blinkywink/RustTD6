"""An update by the real launcher, from an older install with saves, settings, mods and music, to a made-up
release served on this computer: python -I tools/tests/test_launcher_update.py <debug-built launcher>

No game files, no network, no real install: everything is in a temporary folder (its name has a space and
letters from other alphabets), HOME / LOCALAPPDATA included. The launcher must be a debug build (only those read
RRBTD6_TEST_RELEASE). The release's setup is a small stand-in that uses the real tools' carry_player_files.
SKIP without a launcher given.
"""
import hashlib
import http.server
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import unittest
import zipfile
from pathlib import Path

LAUNCHER = Path(sys.argv.pop(1)).resolve() if len(sys.argv) > 1 and Path(sys.argv[1]).is_file() else None
ROOT = Path(__file__).resolve().parents[2]
WINDOWS = os.name == "nt"
GAME = "rrbtd6.exe" if WINDOWS else "rrbtd6"
NAME = "rrbtd6-launcher.exe" if WINDOWS else "rrbtd6-launcher"
ASSETS = (("rrbtd6.exe", "rrbtd6-launcher.exe") if WINDOWS else
          ("rrbtd6-macos", "rrbtd6-launcher-macos") if sys.platform == "darwin" else ("rrbtd6-linux", "rrbtd6-launcher-linux"))
REQUIREMENTS = "none\n"

# The release's tools/extract_all.py: writes what setup's end writes, or fails as asked.
SETUP = '''
import argparse, json, os, sys, types
from pathlib import Path
a = argparse.ArgumentParser(); a.add_argument("--game"); a.add_argument("--root"); a = a.parse_args()
root = Path(a.root); out = root / "local_extracted"
mode = (Path(a.game) / "mode.txt").read_text()
print("== step", flush=True)
if mode == "memory":
    print("Traceback (most recent call last):\\nMemoryError\\nsubprocess.CalledProcessError: Command x", file=sys.stderr); sys.exit(1)
sys.path.insert(0, REPO + "/tools")
import extract_all
(out / "game").mkdir(parents=True, exist_ok=True)
(out / "game/game.json").write_text('{"new": true}')
extract_all.carry_player_files(types.SimpleNamespace(root=root, out=out))
(out / "assets_version.json").write_text(json.dumps({"revision": "new"}))
'''
PLAYER = {"local_extracted/settings.json": '{"volume": 3}', "local_extracted/local-profile.json": '{"name": "P"}',
          "local_extracted/saved-games/Logs.json": '{"round": 40}', "local_extracted/custom_presets.json": "[1]",
          "local_extracted/tower-xp.json": '{"DartMonkey": 5}', "local_extracted/community_favourites.json": "[2]",
          "local_extracted/online/coop.json": "{}", "mods/my-mod/mod.json": '{"id": "my-mod"}', "Custom Music/song.ogg": "ogg"}


def program():
    """A small program that can stand in for the game: it starts, and ends by itself."""
    if WINDOWS:
        return Path(os.environ["SystemRoot"], "System32/hostname.exe").read_bytes()
    return b"#!/bin/sh\nexit 0\n"


@unittest.skipIf(LAUNCHER is None, "give a debug-built launcher")
class UpdateTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
        self.addCleanup(tmp.cleanup)
        self.base = Path(tmp.name) / "Zo\u00eb \u0418\u0433\u0440\u0430"
        self.dir = self.base / "RustTD6"
        self.btd6 = self.base / "Steam" / "BloonsTD6"
        files = dict(PLAYER)
        files.update({"tools/extract_all.py": "old", "tools/requirements.txt": REQUIREMENTS, "version.json": json.dumps({"build": 1, "version": "0.876"}),
                      "local_extracted/game/game.json": '{"old": true}', "local_extracted/assets_version.json": '{"revision": "old"}',
                      "rrbtd6.json": json.dumps({"game": str(self.btd6), "shortcuts_asked": True}), "python/requirements.installed": REQUIREMENTS})
        for name, text in files.items():
            path = self.dir / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(text.encode())  # (as it is: with Windows line ends the requirements' stamp doesn't match)
        (self.btd6 / "BloonsTD6_Data").mkdir(parents=True)
        (self.btd6 / "GameAssembly.dll").write_bytes(b"")
        self.btd6_version("99.0")
        self.mode("fine")
        shutil.copy2(LAUNCHER, self.dir / NAME)
        (self.dir / GAME).write_bytes(program())
        (self.dir / GAME).chmod(0o755)
        self.python()
        self.serve()

    def python(self):
        """This Python as the install's own."""
        home = Path(sys.base_prefix)
        if WINDOWS:
            for f in [home / "python.exe", *home.glob("python3*.dll"), *home.glob("vcruntime*.dll")]:
                shutil.copy2(f, self.dir / "python" / f.name)
            (self.dir / "python/pyvenv.cfg").write_text(f"home = {home}\n", encoding="utf-8")
        else:
            (self.dir / "python/bin").mkdir()
            (self.dir / "python/bin/python3").symlink_to(Path(sys.executable).resolve())

    def btd6_version(self, version):
        raw = b"BloonsTD6\0\0\0" + bytes([len(version), 0, 0, 0]) + version.encode() + b"\0" * 8
        (self.btd6 / "BloonsTD6_Data/globalgamemanagers").write_bytes(raw)

    def mode(self, mode):
        (self.btd6 / "mode.txt").write_text(mode)

    def serve(self):
        """A release of build 2, and what was asked of it."""
        tools = io.BytesIO()
        with zipfile.ZipFile(tools, "w") as z:
            z.writestr("tools/extract_all.py", "REPO = " + repr(ROOT.as_posix()) + SETUP)
            z.writestr("tools/requirements.txt", REQUIREMENTS)
        files = {ASSETS[0]: program() + b"\n", ASSETS[1]: LAUNCHER.read_bytes(), "rrbtd6-tools.zip": tools.getvalue()}
        version = {"build": 2, "version": "9.0", "btd6": "58.2", "assets_revision": "new",
                   "sha256": {n: hashlib.sha256(b).hexdigest() for n, b in files.items()}}
        files["version.json"] = json.dumps(version).encode()
        self.asked, asked = [], []
        self.asked = asked

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                name = self.path.strip("/")
                asked.append(name)
                body = files.get(name)
                if name == "latest":
                    url = f"http://127.0.0.1:{self.server.server_port}/"
                    body = json.dumps({"assets": [{"name": n, "size": len(b), "browser_download_url": url + n} for n, b in files.items()]}).encode()
                self.send_response(200 if body is not None else 404)
                self.send_header("Content-Length", str(len(body or b"")))
                self.end_headers()
                self.wfile.write(body or b"")

            def log_message(self, *_):
                pass
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        self.url = f"http://127.0.0.1:{server.server_port}/latest"

    def launch(self, *args, url=None, read_log=True):
        env = dict(os.environ, RRBTD6_TEST_RELEASE=url or self.url, HOME=str(self.base / "home"), LOCALAPPDATA=str(self.base / "home"),
                   USERPROFILE=str(self.base / "home"), XDG_DATA_HOME=str(self.base / "home/data"), RRBTD6_UNINSTALL_KEY="RustTD6-update-test",
                   PIP_NO_INDEX="1")  # (this Python stands in for the install's: nothing may be installed into it)
        for name in ("HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy", "DISPLAY", "WAYLAND_DISPLAY"):
            env.pop(name, None)
        (self.base / "home").mkdir(exist_ok=True)
        run = subprocess.run([str(self.dir / NAME), "--unattended", "--here", *args], cwd=self.dir, env=env, stdin=subprocess.DEVNULL,
                             capture_output=True, timeout=300)
        if read_log:
            self.log = (self.dir / "setup.log").read_text(encoding="utf-8", errors="replace")
        self.assertNotIn("pip", self.log.lower() if read_log else "", "the runtime is ready: nothing to install")
        time.sleep(0.5)  # the stand-in game ends
        return run.returncode

    def build(self):
        return json.loads((self.dir / "version.json").read_text())["build"]

    def player_files_are_kept(self):
        for name, text in PLAYER.items():
            self.assertEqual((self.dir / name).read_text(encoding="utf-8"), text, name)

    def test_an_update_keeps_everything_of_the_players(self):
        self.assertEqual(self.launch(), 0, getattr(self, "log", ""))
        self.assertEqual(self.build(), 2, self.log)
        self.assertEqual((self.dir / "local_extracted/game/game.json").read_text(), '{"new": true}')
        self.player_files_are_kept()
        # A second start only asks whether there is something newer.
        self.asked.clear()
        self.assertEqual(self.launch(), 0)
        self.assertEqual(self.asked, ["latest", "version.json"])
        self.assertFalse((self.dir / "update").exists(), "the update's leftovers are gone")
        self.player_files_are_kept()

    def still_the_old_version(self):
        self.assertEqual(self.build(), 1, self.log)
        self.assertEqual((self.dir / "local_extracted/game/game.json").read_text(), '{"old": true}')
        self.assertFalse((self.dir / "update").exists(), "its disk space is given back")
        self.player_files_are_kept()

    def test_a_failed_extraction_keeps_the_old_version_playable(self):
        self.mode("memory")
        self.assertEqual(self.launch(), 0, "the installed version starts")
        self.assertIn("MemoryError", self.log)
        self.still_the_old_version()
        self.mode("fine")
        self.assertEqual(self.launch(), 0)
        self.assertEqual(self.build(), 2, self.log)

    def test_no_connection_starts_the_installed_version(self):
        self.assertEqual(self.launch(url="http://127.0.0.1:9/latest"), 0)
        self.still_the_old_version()

    def test_an_older_btd6_stops_the_update_before_its_downloads(self):
        self.btd6_version("50.1")
        self.assertEqual(self.launch(), 0)
        self.assertIn("BTD6 is out of date", self.log)
        self.assertNotIn("rrbtd6-tools.zip", self.asked)
        self.still_the_old_version()

    def test_a_btd6_that_is_gone_keeps_the_installed_version(self):
        shutil.rmtree(self.btd6)
        found_elsewhere = WINDOWS  # (a PC with BTD6 finds its own copy)
        if not found_elsewhere:
            self.assertEqual(self.launch(), 0)
            self.assertIn("Couldn't find Bloons TD 6", self.log)
            self.still_the_old_version()

    @unittest.skipIf(sys.platform == "darwin", "a Mac runs the game from RustTD6.app")
    def test_an_open_game_is_not_updated_under_the_player(self):
        tool = Path(os.environ["SystemRoot"], "System32/ping.exe") if WINDOWS else Path("/bin/sleep").resolve()
        shutil.copy2(tool, self.dir / GAME)
        game = subprocess.Popen([str(self.dir / GAME), *(["-n", "60", "127.0.0.1"] if WINDOWS else ["60"])], stdout=subprocess.DEVNULL)
        try:
            self.assertEqual(self.launch(), 0)
            self.assertIn("The game is open", self.log)
            self.assertNotIn("rrbtd6-tools.zip", self.asked)
            self.still_the_old_version()
        finally:
            game.kill()
            game.wait()

    @unittest.skipUnless(sys.platform.startswith("linux"), "Linux only: on a Mac it would remove the real RustTD6.app")
    def test_uninstall_backs_up_and_removes_only_its_own(self):
        self.assertEqual(self.launch(), 0)
        apps = self.base / "home/data/applications"
        apps.mkdir(parents=True)
        (apps / "rusttd6.desktop").write_text(f'[Desktop Entry]\nExec="{self.dir / NAME}"\n', encoding="utf-8")
        other = self.base / "home/Desktop/rusttd6.desktop"
        other.parent.mkdir()
        other.write_text('[Desktop Entry]\nExec="/another/rrbtd6-launcher"\n')
        self.assertEqual(self.launch("--uninstall", "--quiet", read_log=False), 0)
        self.assertFalse(self.dir.exists())
        self.assertFalse((apps / "rusttd6.desktop").exists())
        self.assertTrue(other.exists(), "another install's shortcut stays")
        self.assertTrue(self.btd6.exists())
        (saved,) = (self.base / "home/Documents/RustTD6 Backups").iterdir()
        self.assertRegex(saved.name, r"^\d{4}-\d\d-\d\d .*\(uninstall\)$")
        for name in ("saved-games/Logs.json", "custom_presets.json", "settings.json", "mods/my-mod/mod.json", "Custom Music/song.ogg"):
            self.assertTrue((saved / name).is_file(), name)


if __name__ == "__main__":
    if LAUNCHER is None:
        print("SKIP: give a debug-built launcher")
        sys.exit(1)
    unittest.main()
