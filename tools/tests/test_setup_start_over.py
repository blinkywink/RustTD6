"""Setup's last way to a lost file, a clean setup, run whole with three small steps (no game): when it starts, that it
starts once, and that the install is finished whatever comes of it."""
import contextlib
import io
import json
import sys
import tempfile
import types
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import extract_all as ex  # noqa: E402
import content_check as cc  # noqa: E402
import install_check as ic  # noqa: E402

GB = 1 << 30


class StartOver(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name) / "install"
        self.out = self.root / "local_extracted"
        self.out.mkdir(parents=True)
        self.runs, self.shader, self.free = [], True, 99 * GB

        def write(name, text):
            (self.out / name).parent.mkdir(parents=True, exist_ok=True)
            (self.out / name).write_text(text)

        def maps(c):  # (as the real one: a finished model is kept, and its shader with it)
            self.runs.append("maps")
            if (self.root / "tools").is_dir():
                write("game_version.json", '{"display": "58.2.1"}')
            if not (self.out / "models/map_a/meta.json").is_file():
                write("models/map_a/meta.json", "{}")
                if self.shader:
                    write("shaders/Swirl.json", '{"glsl":1}')

        def menu(c):  # (adds to a file what it exports, and exports only what isn't there)
            self.runs.append("menu")
            new = [n for n in ("a", "b") if not (self.out / f"ui/{n}.png").is_file()]
            for n in new:
                write(f"ui/{n}.png", "x")
            path = self.out / "ui/borders.json"
            write("ui/borders.json", json.dumps((json.loads(path.read_text()) if path.is_file() else {}) | {n: 1 for n in new}))
        for name in ("settings.json", "saved-games/a.json", "../mods/mine/mod.json", "../maps_btd6_community/ABCDEFG.json", "../Custom Music/song.ogg"):
            write(name, "mine")
        self.mine = [p for p in self.root.rglob("*") if p.is_file()]
        self.c = types.SimpleNamespace(root=self.root, out=self.out, game=self.root, note_time=lambda **_: None, py=lambda *_: None)
        for name, value in dict(STEPS=[maps, menu], STEP_VERSIONS={"maps": 1, "menu": 1}, STEP_OUTPUTS={}, game_problem=lambda _: None, game_changed=lambda *_: None,
                                install_hook=lambda _: None, fingerprint=lambda _: "f", build_id=lambda _: "b", release_list=lambda _: {}, asset_revision=lambda: "r",
                                repair_dropped_models=lambda *_: False, note_run=lambda *_: None, remove_shipped_strays=lambda _: None, check_outputs=lambda *_: None,
                                has_packed=lambda _: False, RERUN_AFTER={}).items():
            patch = mock.patch.object(ex, name, value)
            patch.start()
            self.addCleanup(patch.stop)
        disk = mock.patch.object(ex.shutil, "disk_usage", lambda _: types.SimpleNamespace(free=self.free, total=self.free, used=0))
        disk.start()
        self.addCleanup(disk.stop)
        self.assertIsNone(self.setup())
        self.runs.clear()

    def setup(self):
        said = io.StringIO()
        try:
            with contextlib.redirect_stdout(said):
                ex.run_setup(self.c, types.SimpleNamespace(only=None, force=False, keep_bundle_cache=False), None)
        except SystemExit as error:
            return str(error.code)
        finally:
            self.said = said.getvalue()
            self.assertTrue(all(p.read_text() == "mine" for p in self.mine))
        return None

    def finished(self):
        return (self.out / "assets_version.json").is_file() and (self.out / ic.SUMS).is_file()

    def test_a_file_no_step_makes_again_comes_back_by_a_clean_setup(self):
        (self.out / "shaders/Swirl.json").unlink()
        self.assertIsNone(self.setup())
        self.assertIn("from nothing", self.said)
        self.assertTrue((self.out / "shaders/Swirl.json").is_file() and self.finished())

    def test_a_file_that_comes_back_with_less_in_it_too(self):
        (self.out / "ui/borders.json").write_text('{"a":1}')  # (there, but cut short)
        self.assertIsNone(self.setup())
        self.assertIn("came back with", self.said)
        self.assertEqual(json.loads((self.out / "ui/borders.json").read_text()), {"a": 1, "b": 1})

    def test_after_the_gentle_pass_didnt_help_the_clean_setup_ends_as_any_other(self):
        """(2026-12-31: everything was made, then setup crashed, because the second look had taken the steps' names away.)"""
        record = json.loads((self.out / ic.RECORD).read_text())
        (self.out / "models/extra/B").mkdir(parents=True)
        (self.out / "models/extra/B/meta.json").write_text("{}")
        (self.out / ic.RECORD).write_text(json.dumps(record | {"models/extra/B/meta.json": ["maps", 2], "models/extra/B/a.bin": ["menu", 5]}))
        self.assertIsNone(self.setup())
        self.assertEqual((self.runs.count("maps"), self.said.count("still missing or damaged"), self.said.count("from nothing")), (2, 2, 1))
        self.assertTrue(self.finished() and (self.out / ic.KEY).is_file())
        self.assertEqual(json.loads((self.out / ".extract_state.json").read_text())["done"], {"maps": 1, "menu": 1})

    def test_a_repair_cut_short_keeps_the_sizes_from_before_it(self):
        whole = (self.out / "ui/borders.json").stat().st_size
        (self.out / "ui/borders.json").write_text("{")
        with mock.patch.object(ex, "still_broken", side_effect=SystemExit("cut short")):
            self.assertEqual(self.setup(), "cut short")
        self.assertLess((self.out / "ui/borders.json").stat().st_size, whole)
        state = json.loads((self.out / ".extract_state.json").read_text())
        state["done"].pop("menu")
        (self.out / ".extract_state.json").write_text(json.dumps(state))
        # (A file as the cut run left it, before the last steps would have made it smaller: no loss.)
        (self.out / "ui/c.json").write_text("[1]")
        record = json.loads((self.out / ic.RECORD).read_text())
        (self.out / ic.RECORD).write_text(json.dumps(record | {"ui/c.json": ["menu", 99]}))
        (self.out / "ui/a.png").unlink()
        menu = ex.STEPS[1]

        def menu_and_c(c):
            menu(c)
            (self.out / "ui/c.json").write_text("[1]")
        menu_and_c.__name__ = "menu"
        with mock.patch.object(ex, "STEPS", [ex.STEPS[0], menu_and_c]):
            self.assertIsNone(self.setup())
        self.assertNotIn("c.json came back", self.said)
        self.assertIn("ui/borders.json came back", self.said)
        self.assertEqual((self.out / "ui/borders.json").stat().st_size, whole)
        self.assertFalse((self.out / ex.LOST_SIZES).exists())

    def test_the_player_can_have_everything_made_again_though_nothing_looks_wrong(self):
        (self.out / "ui/a.png").write_text("y")  # (wrong from the start: the machine's own checksum fits it)
        ic.write_sums(self.out, ex.scan_outputs(self.c), ic.load(self.out / ic.RECORD))
        self.assertIsNone(self.setup())
        self.assertEqual((self.runs, (self.out / "ui/a.png").read_text()), ([], "y"))
        # Without room nothing is removed, and the wish isn't kept for a later setup.
        (self.out / ex.REBUILD).write_text("")
        self.free = GB
        self.assertIn("free disk space", self.setup())
        self.assertTrue((self.out / "ui/a.png").is_file() and (self.out / "assets_version.json").is_file())
        self.assertFalse((self.out / ex.REBUILD).exists())
        self.free = 99 * GB
        (self.out / ex.REBUILD).write_text("")
        self.assertIsNone(self.setup())
        self.assertEqual((self.runs, (self.out / "ui/a.png").read_text()), (["maps", "menu"], "x"))
        self.assertTrue(self.finished() and not (self.out / ex.REBUILD).exists())
        self.runs.clear()
        self.assertIsNone(self.setup())
        self.assertEqual(self.runs, [])

    def release(self, **other):
        """This install's contents as the release's list, and one the steps made differently (a wrong file with the right sums)."""
        content = cc.Contents._content  # (The pictures here are one letter.)
        pictures = mock.patch.object(cc.Contents, "_content", lambda s, n, loose: (cc._short((s.out / n).read_bytes()), ()) if n.endswith(".png") else content(s, n, loose))
        pictures.start()
        self.addCleanup(pictures.stop)
        (self.root / "tools").mkdir(exist_ok=True)
        (self.root / "tools/hosted_data.json").write_text('{"sha256": "p"}')
        (self.out / "game_version.json").write_text('{"display": "58.2.1"}')
        key = {"btd6": "58.2.1", "steps": "r", "pack": "p"}
        data = cc.make(self.out, ex.scan_outputs(self.c), ic.load(self.out / ic.RECORD), key)
        data["key"] = key | other
        cc.write(self.root / "tools" / cc.LIST, data)

    def spoil(self, name, text):
        (self.out / name).write_text(text)
        record = ic.load(self.out / ic.RECORD)
        record[name][1] = len(text)
        (self.out / ic.RECORD).write_text(json.dumps(record))
        ic.write_sums(self.out, ex.scan_outputs(self.c), record)

    def compared(self):
        return json.loads((self.out / ex.COMPARED).read_text())

    def test_a_file_wrong_from_the_start_is_found_by_its_content_and_made_again(self):
        self.release()
        for name, text in (("ui/a.png", "y"), ("ui/borders.json", '{"a": 2, "b": 1}'), ("models/map_a/meta.json", '{"x": 1}')):
            whole = (self.out / name).read_text()
            self.spoil(name, text)
            self.assertIsNone(self.setup())  # (an ordinary setup with nothing to do doesn't look)
            self.assertEqual((self.out / name).read_text(), text)
            (self.out / ex.COMPARE).write_text("")
            self.assertIsNone(self.setup())
            self.assertEqual((self.out / name).read_text(), whole, name)
            self.assertEqual(self.compared(), {"remade": 1, "differ": 0, "note": ""})
            self.assertFalse((self.out / ex.COMPARE).exists())

    def test_a_file_that_stays_different_is_left_and_noted_without_a_loop(self):
        self.release()
        listed = cc.load(self.root / "tools" / cc.LIST)
        listed["files"]["ui/a.png"] = "0" * 12
        cc.write(self.root / "tools" / cc.LIST, listed)
        for runs in (3, 0):  # (its step, its folder, from nothing; then never again for the same content)
            self.runs.clear()
            (self.out / ex.COMPARE).write_text("")
            self.assertIsNone(self.setup())
            self.assertEqual((self.runs.count("menu"), self.compared()["differ"]), (runs, 1))
            self.assertIn("1 file differs from the expected ones. You can play.", self.compared()["note"])
            self.assertTrue(self.finished())

    def test_after_a_clean_setup_many_different_files_are_this_computers_way(self):
        self.release()
        listed = cc.load(self.root / "tools" / cc.LIST)
        listed["files"] = {n: "0" * 12 for n in listed["files"]}
        cc.write(self.root / "tools" / cc.LIST, listed)
        for many, runs in ((1, 1), (200, 2)):
            (self.out / ex.ACCEPTED).unlink(missing_ok=True)
            (self.out / ex.REBUILD).write_text("")
            self.runs.clear()
            with mock.patch.object(cc, "MANY", many):
                self.assertIsNone(self.setup())
            self.assertEqual(self.runs.count("menu"), runs)
            self.assertEqual("let Steam check" in self.compared()["note"], many == 1)
            told = (self.out / ex.DIFFERS).read_text().splitlines()
            self.assertIn("2 ui/*.png", told[0])
            self.assertIn("ui/a.png", told)
            self.assertIn(told[0], self.said)
            self.assertTrue(self.finished())

    def test_another_btd6_is_never_compared(self):
        for theirs, word in (("58.1.9", "newer"), ("59.0.1", "older")):
            self.release(btd6=theirs)
            self.spoil("ui/a.png", "y")
            (self.out / ex.COMPARE).write_text("")
            self.runs.clear()
            self.assertIsNone(self.setup())
            self.assertEqual((self.runs, self.compared()["remade"], self.compared()["differ"]), ([], 0, 0))
            self.assertIn(f"is {word} than", self.compared()["note"])

    def test_what_only_a_repair_makes_goes_again_but_not_what_this_computer_always_made(self):
        menu = ex.STEPS[1]

        def menu_and_more(c):
            menu(c)
            for n in ("mine", "extra"):
                (self.out / f"ui/{n}.png").write_text("x")
        menu_and_more.__name__ = "menu"
        record = json.loads((self.out / ic.RECORD).read_text())
        listed = {n: entry[0] for n, entry in record.items()}
        (self.out / "ui/mine.png").write_text("x")
        (self.out / ic.RECORD).write_text(json.dumps(record | {"ui/mine.png": ["menu", 1]}))
        (self.out / "ui/a.png").unlink()
        with mock.patch.object(ex, "STEPS", [ex.STEPS[0], menu_and_more]), mock.patch.object(ex, "release_list", lambda _: listed), \
                mock.patch.object(ex.install_check.tidy, "__defaults__", (1,)):
            self.assertIsNone(self.setup())
        self.assertEqual(sorted(p.stem for p in (self.out / "ui").glob("*.png")), ["a", "b", "mine"])
        self.assertNotIn("ui/extra.png", ic.load(self.out / ic.RECORD))

    def test_it_starts_once_and_the_install_is_finished_without_the_file(self):
        self.shader = False
        (self.out / "shaders/Swirl.json").unlink()
        said = self.setup()
        self.assertIn("from nothing", self.said)
        self.assertEqual(said is None or "Discord" in said, True)
        self.assertTrue(self.finished())
        record = json.loads((self.out / ic.RECORD).read_text())
        (self.out / ic.RECORD).write_text(json.dumps(record | {"shaders/Swirl.json": ["maps", 10]}))
        self.assertIn("tried before", self.setup())
        self.assertNotIn("from nothing:", self.said)
        self.assertTrue(self.finished() and (self.out / "models/map_a/meta.json").is_file())

    def test_without_room_the_install_stays_as_it_is(self):
        (self.out / "shaders/Swirl.json").unlink()
        self.free = GB
        self.assertIn("1.0 GB are free", self.setup())
        self.assertTrue(self.finished() and (self.out / "models/map_a/meta.json").is_file())

    def test_a_changed_btd6_leaves_the_install_as_it_is(self):
        (self.out / "shaders/Swirl.json").unlink()
        with mock.patch.object(ex, "game_changed", lambda *_: "BTD6's files are incomplete in X."):
            self.assertIn("incomplete in X", self.setup())
        self.assertTrue(self.finished() and (self.out / "models/map_a/meta.json").is_file())

    def test_an_update_never_starts_it(self):
        (self.out / "shaders/Swirl.json").unlink()
        with mock.patch.object(ex, "is_damaged", lambda *_: False):
            self.assertIn("couldn't make shaders/Swirl.json. Make room", self.setup())
        self.assertNotIn("preparing everything from nothing", self.said)


if __name__ == "__main__":
    unittest.main()
