"""The healthy-install record (tools/install_check.py): made-up files, no game."""
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import install_check as ic


class InstallCheck(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.out = Path(self.tmp.name)
        self.record = {}

    def tearDown(self):
        self.tmp.cleanup()

    def write(self, name, data):
        path = self.out / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)

    def step(self, name, work, rewrites=False):
        before = ic.scan(self.out, ["models"], ["cab_index.json"])
        work()
        ic.note_step(self.record, before, ic.scan(self.out, ["models"], ["cab_index.json"]), name, rewrites)

    def problems(self, listed={}):
        return ic.problems(ic.scan(self.out, ["models"], ["cab_index.json"]), self.record, listed)

    def make(self):
        self.step("index", lambda: self.write("cab_index.json", b"{}"))
        self.step("towers", lambda: (self.write("models/a/mesh.bin", b"12345"), self.write("models/a/meta.json", b"{}")))

    def test_missing_emptied_and_cut_files_name_their_step(self):
        self.make()
        self.assertEqual(self.problems(), {})
        os.remove(self.out / "cab_index.json")
        self.write("models/a/mesh.bin", b"12")
        self.write("models/a/meta.json", b"")
        self.assertEqual(self.problems(), {"index": ["cab_index.json"], "towers": ["models/a/mesh.bin", "models/a/meta.json"]})

    def test_a_packed_file_stays_the_step_that_made_it(self):
        self.make()

        def pack():
            self.write("models/a/mesh.bin.zst", b"z")
            os.remove(self.out / "models/a/mesh.bin")
        self.step("pack_storage", pack, rewrites=True)
        self.assertEqual(self.record["models/a/mesh.bin.zst"], ["towers", 1])
        self.assertNotIn("models/a/mesh.bin", self.record)
        os.remove(self.out / "models/a/mesh.bin.zst")
        self.assertEqual(self.problems(), {"towers": ["models/a/mesh.bin.zst"]})

    def test_a_packed_file_unpacked_between_steps_leaves_the_record_when_a_step_drops_it(self):
        # (The Mac of 2026-12-31: setup goes on after a stop, unpacks, makes the model again, and finish shares its texture.)
        name = "models/a/tex/Skin.bct"
        for kept in (False, True):
            self.record = {}
            self.step("gpu_assets", lambda: self.write(name, b"12345"))

            def pack():
                self.write(name + ".zst", b"z")
                os.remove(self.out / name)
            self.step("pack_storage", pack, rewrites=True)
            self.write(name, b"12345")  # (unpacked, outside of any step)
            os.remove(self.out / (name + ".zst"))
            self.step("finish", lambda: None if kept else os.remove(self.out / name), rewrites=True)
            self.assertEqual(name + ".zst" in self.record, kept)
            self.assertEqual(self.problems(), {})
            self.step("pack_storage", (lambda: pack()) if kept else lambda: None, rewrites=True)
            self.assertEqual(self.record, {name + ".zst": ["gpu_assets", 1]} if kept else {})
        os.remove(self.out / (name + ".zst"))  # (lost by itself, not by a step: still missed)
        self.step("other", lambda: None)
        self.assertEqual(self.problems(), {"gpu_assets": [name + ".zst"]})

    def test_a_damaged_file_a_later_step_leaves_alone_is_still_damaged(self):
        self.make()
        self.write("models/a/mesh.bin", b"1")
        self.step("other", lambda: None)
        self.assertEqual(self.problems(), {"towers": ["models/a/mesh.bin"]})

    def test_a_setup_stopped_before_packing_again_lacks_only_what_is_gone(self):
        self.record = {f"models/{n}.bin.zst": ["towers", 3] for n in "abcd"}
        self.write("models/a.bin.zst", b"zst")
        self.write("models/b.bin", b"12345")  # (unpacked, not packed again yet)
        self.write("models/c.bin", b"")
        self.assertEqual(self.problems(), {"towers": ["models/c.bin.zst", "models/d.bin.zst"]})
        # Every step done and still unpacked: that is the file now, for the launcher too, and no leftover to remove.
        ic.keep_unpacked(self.record, ic.scan(self.out, ["models"], []))
        self.assertEqual(sorted(self.record), ["models/a.bin.zst", "models/b.bin", "models/c.bin.zst", "models/d.bin.zst"])
        self.assertEqual(self.record["models/b.bin"], ["towers", 5])

    def test_every_step_that_writes_a_file_is_noted_and_makes_it_again(self):
        import extract_all as ex
        record, writers, files = {}, {}, ["models"]
        def step(name, *made, rewrites=False):
            before = ic.scan(self.out, files, [])
            for n in made:
                self.write(n, name.encode() * (len(made) + 1))
            ic.note_step(record, before, ic.scan(self.out, files, []), name, rewrites, writers)
        step("pending_models", "models/displays.json", "models/own.json")
        step("hero_skins", "models/displays.json")
        step("finish", "models/displays.json", "models/own.json", rewrites=True)
        self.assertEqual({n: e[0] for n, e in record.items()}, {"models/displays.json": "hero_skins", "models/own.json": "pending_models"})
        self.assertEqual(writers, {"models/displays.json": ["pending_models", "hero_skins"]})
        # An install whose setup never noted that knows it from the release list.
        ic.write_list(self.out / ic.LIST, "b", record, writers)
        (self.out / "tools").mkdir()
        os.replace(self.out / ic.LIST, self.out / "tools" / ic.LIST)

        class C:
            out = root = self.out
        was, ex.build_id = ex.build_id, lambda _: "b"
        try:
            state = {"done": {"tower_models": 1, "pending_models": 1, "hero_skins": 1}}
            ex.forget_broken(C, state, {"hero_skins": ["models/displays.json"]})
        finally:
            ex.build_id = was
        self.assertEqual(state["done"], {"tower_models": 1})

    def test_what_a_step_cut_short_had_rewritten_is_no_damage(self):
        import extract_all as ex
        self.record = {"models/a/meta.json": ["towers", 20], "models/b/meta.json": ["towers", 20], "models/c/meta.json": ["towers", 20],
                       "models/a/anim_q.bin.dz": ["towers", 9], "models/b/skin.bin": ["towers", 9], "models/a/tex/moved.png": ["towers", 7],
                       "models/a/tex/lost.png": ["towers", 7], "models/d/meta.json": ["towers", 5]}
        self.write("models/c/meta.json", b'{"old": ')  # (cut before that step began)
        os.utime(self.out / "models/c/meta.json", ns=(1, 1))
        (self.out / ic.RUNNING).write_text("finish")
        self.write("models/a/meta.json", b'{"t":"tex/lost.png"}'[:-1] + b',"x":1}')
        self.write("models/b/meta.json", b'{"t":')  # cut in the middle
        self.write("models/a/anim_q.bin.wz", b"1234")
        self.write("models/b/skin.bin", b"123")
        self.write("models/d/meta.json", b"[1,2]")
        (self.out / ic.RECORD).write_text(ic.json.dumps(self.record))
        (self.out / ic.DAMAGED).write_text("models/a/meta.json\nmodels/b/skin.bin")
        (self.out / ic.SUMS).write_text("00000000 20 5 models/a/meta.json\n00000000 5 5 models/d/meta.json\n")

        class C:
            out = self.out
        ex.take_back_cut_short(C)
        record = ic.load(self.out / ic.RECORD)
        self.assertEqual(ic.problems(ic.scan(self.out, ["models"], []), record, {}),
                         {"towers": ["models/b/meta.json", "models/c/meta.json", "models/b/skin.bin", "models/a/tex/lost.png"]})
        self.assertEqual(record["models/a/anim_q.bin.wz"], ["towers", 4])
        self.assertEqual((self.out / ic.DAMAGED).read_text(), "models/b/skin.bin")
        self.assertEqual(ic.load_sums(self.out)["models/a/meta.json"][0], ic.crc(self.out / "models/a/meta.json"))
        self.assertFalse((self.out / ic.RUNNING).exists())

    def test_a_file_only_some_systems_make_is_missed_only_where_setup_made_it(self):
        import extract_all as ex
        name = ic.not_everywhere()[0]
        (self.out / "tools").mkdir()
        ic.write_list(self.out / "tools" / ic.LIST, "b", {name: ["particles", 3], "models/a.bin": ["towers", 3]})

        class C:
            out = root = self.out
        was, ex.build_id = ex.build_id, lambda _: "b"
        try:
            self.assertEqual(ex.broken_files(C), {"towers": ["models/a.bin"]})
            (self.out / ic.RECORD).write_text(ic.json.dumps({name: ["particles", 3]}))
            self.assertEqual(ex.broken_files(C), {"towers": ["models/a.bin"], "particles": [name]})
        finally:
            ex.build_id = was

    def test_the_release_list_finds_what_was_never_made(self):
        self.make()
        listed = {"models/a/mesh.bin.zst": "towers", "models/b/meta.json": "new_step"}
        self.assertEqual(self.problems(listed), {"new_step": ["models/b/meta.json"]})
        # Named after its content, another one on another system: the list alone doesn't make it missing, the record does.
        listed["models/shared_textures/ab.png"] = "finish"
        self.assertEqual(self.problems(listed), {"new_step": ["models/b/meta.json"]})
        self.record["models/shared_textures/ab.png"] = ["finish", 9]
        self.assertEqual(self.problems(listed), {"new_step": ["models/b/meta.json"], "finish": ["models/shared_textures/ab.png"]})
        del self.record["models/shared_textures/ab.png"]
        path = self.out / "list.gz"
        ic.write_list(path, "1:2", self.record)
        self.assertEqual(ic.load_list(path, "1:2")["models/a/mesh.bin"], "towers")
        self.assertEqual(ic.load_list(path, "9:9"), {})

    def test_a_file_emptied_before_the_record_is_damaged(self):
        self.make()
        self.write("models/a/meta.json", b"")
        self.write("models/a/none.bin", b"")
        listed = {"models/a/meta.json": "towers", "models/a/none.bin": "towers"}
        found = ic.scan(self.out, ["models"], [])
        self.record = ic.seeded(found, listed, {"models/a/none.bin"})
        self.assertEqual(ic.problems(found, self.record, listed), {"towers": ["models/a/meta.json"]})

    def test_extras_are_what_no_fresh_install_has(self):
        self.make()
        listed = {"cab_index.json": "index", "models/a/mesh.bin": "towers", "models/a/meta.json": "towers"}
        self.write("models/old/mesh.bin", b"1")
        found = ic.scan(self.out, ["models"], ["cab_index.json"])
        self.assertEqual(ic.extras(found, listed), ["models/old/mesh.bin"])
        self.assertEqual(ic.extras(found, {}), [])

    def test_an_older_spelling_of_a_folder_is_neither_missing_nor_extra(self):
        found, listed = {"effects/StompFx/a.bin": (1, 1)}, {"effects/StompFX/a.bin": "s"}
        folds = ic.FOLDS
        try:
            ic.FOLDS = True
            self.assertEqual((ic.problems(found, {}, listed), ic.extras(found, listed)), ({}, []))
            ic.FOLDS = False
            self.assertEqual(ic.extras(found, listed), ["effects/StompFx/a.bin"])
        finally:
            ic.FOLDS = folds

    def put(self, *names):
        for name in names:
            path = self.out / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b"x")

    def tidy(self, record, listed, share=1.0):
        return ic.tidy(self.out, ("models",), ic.scan(self.out, ("models",), [], unfinished=True), record, listed, share)

    def test_tidy_removes_stale_files_and_folders_and_nothing_of_the_players(self):
        kept = ["models/a/mesh.bin", "models/b/recorded.bin", "settings.json", "saved-games/1.json",
                "online/x.json", "my-own/notes.txt"]
        self.put("models/pack.bin")
        before = ic.scan(self.out, ["models"], [])
        self.put("models/pack-new.bin")
        packed = {}
        ic.rewritten(packed, before, ic.scan(self.out, ["models"], []))
        self.assertEqual(packed, {"models/pack-new.bin": ["hosted_data", 1]})
        (self.out / "models/pack.bin").unlink()
        (self.out / "models/pack-new.bin").unlink()
        self.put(*kept, "models/old/mesh.bin", "models/a/half.tmp")
        (self.out / "models/empty/deeper").mkdir(parents=True)
        record, listed = {"models/b/recorded.bin": ["s", 1]}, {"models/a/mesh.bin": "s"}
        self.assertEqual(self.tidy(record, listed), (["models/a/half.tmp", "models/old/mesh.bin"], []))
        self.assertTrue(all((self.out / n).is_file() for n in kept))
        self.assertFalse((self.out / "models/old").exists() or (self.out / "models/empty").exists())

    def test_tidy_does_nothing_without_list_or_record_or_when_too_much_would_go(self):
        self.put("models/a.bin", "models/old.bin")
        known = {"models/a.bin": ["s", 1]}
        self.assertEqual(self.tidy(known, {}), ([], []))  # a wrong build's list reads as empty
        self.assertEqual(self.tidy({}, {"models/a.bin": "s"}), ([], []))
        self.assertEqual(self.tidy(known, {"models/a.bin": "s"}, 0.02), ([], ["models/old.bin"]))
        self.assertTrue((self.out / "models/old.bin").is_file())

    def test_tidy_never_reaches_through_a_link(self):
        outside = self.out / "outside"
        self.put("outside/mine.txt", "models/a.bin")
        link = self.out / "models/link"
        try:
            os.symlink(outside, link, target_is_directory=True)
        except OSError:
            import subprocess
            if subprocess.run(["cmd", "/c", "mklink", "/J", str(link), str(outside)], capture_output=True).returncode:
                self.skipTest("no links here")
        self.tidy({"models/a.bin": ["s", 1]}, {"models/a.bin": "s"})
        self.assertTrue((outside / "mine.txt").is_file() and ic.is_link(link))

    def test_setup_tidies_only_a_finished_players_install(self):
        import types
        import extract_all as ex
        self.put("local_extracted/models/a.bin", "local_extracted/models/old.bin")
        out = self.out / "local_extracted"
        c = types.SimpleNamespace(root=self.out, out=out)
        (out / ic.RECORD).write_text('{"models/a.bin": ["s", 1]}', encoding="utf-8")
        many = {f"models/{i}.bin": "s" for i in range(100)}
        self.put(*[f"local_extracted/{n}" for n in many])
        was, ex.release_list = ex.release_list, lambda _: dict(many, **{"models/a.bin": "s"})
        try:
            ex.remove_stale_files(c, {"done": {}}, ["metadata"])  # an interrupted update
            self.assertTrue((out / "models/old.bin").is_file())
            ex.remove_stale_files(c, {"done": {"metadata": ex.STEP_VERSIONS["metadata"]}}, ["metadata"])
            self.assertFalse((out / "models/old.bin").exists())
        finally:
            ex.release_list = was

    def test_the_pack_resizes_and_removes_without_damage(self):
        self.make()
        before = ic.scan(self.out, ["models"], [])
        self.write("models/a/meta.json", b'{"pack":1}')
        os.remove(self.out / "models/a/mesh.bin")
        ic.rewritten(self.record, before, ic.scan(self.out, ["models"], []))
        self.assertEqual(self.problems(), {})

    def found(self):
        return ic.scan(self.out, ["models"], ["cab_index.json"])

    def test_checksums_read_only_what_changed_and_the_pack_keeps_the_others(self):
        self.make()
        self.assertEqual(ic.write_sums(self.out, self.found(), self.record), 3)
        self.assertEqual(ic.write_sums(self.out, self.found(), self.record), 0)
        first = ic.load_sums(self.out)
        self.assertEqual(first["models/a/mesh.bin"][:2], (0xcbf53a1c, 5))  # CRC-32 of 12345
        # The pack rewrites one file: only its line changes, one changed behind our back keeps its old.
        self.write("models/a/meta.json", b'{"pack":1}')
        self.write("models/a/mesh.bin", b"1234X")
        os.utime(self.out / "models/a/mesh.bin", ns=(1, 10**18))
        self.assertEqual(ic.write_sums(self.out, self.found(), self.record, ["models/a/meta.json"]), 1)
        now = ic.load_sums(self.out)
        self.assertEqual(now["models/a/mesh.bin"], first["models/a/mesh.bin"])
        self.assertEqual(now["cab_index.json"], first["cab_index.json"])
        self.assertEqual(now["models/a/meta.json"][1], 10)

    def test_setup_makes_a_file_again_whose_contents_changed(self):
        import extract_all as ex
        self.make()
        self.write("settings.json", b"mine")
        self.write("models/a/mesh.bin", b"1234X")
        (self.out / ic.RECORD).write_text(ic.json.dumps(self.record), encoding="utf-8")
        (self.out / ic.DAMAGED).write_text("models/a/mesh.bin\nmodels/gone.bin\nsettings.json", encoding="utf-8")

        class C:
            out = root = self.out
        was, ex.release_list, was_id, ex.build_id = ex.release_list, lambda _: {}, ex.build_id, lambda _: "b"
        try:
            bad = ex.broken_files(C)
            self.assertEqual(bad, {"towers": ["models/a/mesh.bin"]})
            # An install and a list from before the writers were noted (0.876): every step goes over the files again.
            old = {"done": {"towers": 1, "index": 1}}
            ex.forget_broken(C, old, {"towers": ["models/none.bin"]})
            self.assertEqual(old, {"done": {}})
            ex.forget_broken(C, state := {"done": {"index": 1}}, {})
            self.assertEqual(state, {"done": {"index": 1}})
            (self.out / ic.WRITERS).write_text("{}")
            state = {"done": {"towers": 1, "index": 1}}
            ex.forget_broken(C, state, bad)
        finally:
            ex.release_list, ex.build_id = was, was_id
        self.assertEqual(state["done"], {"index": 1})
        self.assertFalse((self.out / "models/a/mesh.bin").exists())
        self.assertTrue((self.out / "models/a/meta.json").is_file() and (self.out / "settings.json").is_file())

    def test_a_file_still_missing_takes_its_whole_folder(self):
        import extract_all as ex
        made = {"models/projectiles/Rocket/meta.json": "frontend", "models/projectiles/Rocket/.export_complete": "frontend",
                "models/projectiles/Dart/verts.bin.zst": "extended_towers", "models/projectiles/index.json": "extended_towers",
                "models/Tower/meta.json.zst": "tower_models", "models/Tower/tex/a.png": "tower_models",
                "models/Tower/tiers/Tower-100/anim/meta.json": "anim_states", "models/Tower/tiers/Tower-200/idx.bin": "hero_skins",
                "effects/Pop/effect.json": "particles", "audio/a.ogg": "audio"}
        for name in made:
            self.write(name, b"x")
        (self.out / ic.RECORD).write_text(ic.json.dumps({n: [step, 1] for n, step in made.items()}), encoding="utf-8")

        class C:
            out = self.out

        def left(*bad):
            state = {"done": {step: 1 for step in made.values()}}
            ex.forget_folders(C, state, {"any": list(bad)})
            return sorted(state["done"])
        self.assertEqual(left("audio/a.ogg", "models/projectiles/index.json"), sorted(set(made.values())))
        self.assertTrue(all((self.out / n).is_file() for n in made))
        self.assertEqual(left("models/projectiles/Rocket/.export_complete"), ["anim_states", "audio", "hero_skins", "particles", "tower_models"])
        self.assertFalse((self.out / "models/projectiles/Rocket").exists())
        self.assertTrue((self.out / "models/projectiles/Dart/verts.bin.zst").is_file())
        self.assertEqual(left("models/Tower/tiers/Tower-100/anim/meta.json"), ["audio", "extended_towers", "frontend", "particles", "tower_models"])
        self.assertFalse((self.out / "models/Tower/tiers/Tower-100").exists())
        self.assertEqual(left("models/Tower/tex/a.png"), ["anim_states", "audio", "extended_towers", "frontend", "hero_skins", "particles"])
        self.assertFalse((self.out / "models/Tower/meta.json.zst").exists())
        self.assertTrue((self.out / "models/Tower/tiers/Tower-200/idx.bin").is_file())
        self.write("effects/sub_Ball/effect.json", b"x")
        self.write("effects/sub_Ball2/effect.json", b"x")
        made |= {"models/extra/Ball/meta.json": "pending_models", "effects/sub_Ball/effect.json": "late", "effects/sub_Ball2/effect.json": "own"}
        (self.out / ic.RECORD).write_text(ic.json.dumps({n: [step, 1] for n, step in made.items()}), encoding="utf-8")
        steps = left("models/extra/Ball/meta.json")
        self.assertTrue("own" in steps and "late" not in steps and "pending_models" not in steps, steps)
        self.assertEqual([(self.out / f"effects/sub_{n}").exists() for n in ("Ball", "Ball2")], [False, True])
        for n in [n for n in made if "Ball" in n]:
            del made[n]
        (self.out / ic.RECORD).write_text(ic.json.dumps({n: [step, 1] for n, step in made.items()}), encoding="utf-8")
        self.assertEqual(left("effects/Pop/tex/b.png"), ["anim_states", "audio", "extended_towers", "frontend", "hero_skins", "tower_models"])
        self.assertFalse((self.out / "effects/Pop").exists())

    def test_what_comes_only_with_other_files_takes_them_along(self):
        import extract_all as ex
        lost = f"{ic.BY_CONTENT}{'ab' * 32}.bct.zst"
        made = {"shaders/Swirl.json": "map_editor", "models/map_a/meta.json": "rounds_maps", "models/map_b/meta.json": "rounds_maps",
                "models/extra/Big/meta.json": "pending_models", "models/map_c/meta.json": "rounds_maps", "audio/a.ogg": "audio",
                ex.BORDERS: "profile_menu", "sprites/MenuChrome/Panel.png": "home", "sprites/_loose/Panel.png": "startup", "sprites/Other/Arrow.png": "sprites",
                "maps/b/map.json": "map_mechanics", "maps/b/terrain.png": "rounds_maps", lost: "gpu_assets"}
        (self.out / ic.WRITERS).write_text(ic.json.dumps({ex.BORDERS: ["home", "profile_menu"], "shaders/Swirl.json": ["rounds_maps", "map_editor"]}))

        class C:
            out = root = self.out

        def forget(name):
            for n in made:
                self.write(n, b"x")
            for n, text in (("map_a", '"shader_file": "Swirl.json", "more": 1'), ("map_b", '"shader_file":"Swirl.json"'), ("map_c", '"shader": "Swirl"')):
                self.write(f"models/{n}/meta.json", b"{" + text.encode() + b"}")
            self.write("models/extra/Big/meta.json", b'{"shader_file":"Swirl.json","texture": "../../shared_textures/' + b"ab" * 32 + b'.png"}' + b" " * 99)
            (self.out / ic.RECORD).write_text(ic.json.dumps({n: [step, 1] for n, step in made.items()}), encoding="utf-8")
            state = {"done": {step: 1 for step in made.values()}}
            ex.forget_broken(C, state, {made[name]: [name]})
            return sorted(state["done"]), sorted(n for n in made if not (self.out / n).exists())
        was, ex.release_list, was_id, ex.build_id = ex.release_list, lambda _: {}, ex.build_id, lambda _: "b"
        try:
            self.assertEqual(forget("shaders/Swirl.json"), (["audio", "gpu_assets", "home", "map_mechanics", "pending_models", "profile_menu", "sprites", "startup"],
                                                           ["models/map_b/meta.json", "shaders/Swirl.json"]))
            self.assertEqual(forget(ex.BORDERS), (["audio", "gpu_assets", "map_editor", "map_mechanics", "pending_models", "rounds_maps", "sprites"],
                                                 ["sprites/MenuChrome/Panel.png", ex.BORDERS, "sprites/_loose/Panel.png"]))
            self.assertEqual(forget("sprites/MenuChrome/Panel.png")[1], ["sprites/MenuChrome/Panel.png", "sprites/_loose/Panel.png"])
            self.assertEqual(forget("maps/b/terrain.png"), (["audio", "gpu_assets", "home", "map_editor", "pending_models", "profile_menu", "sprites", "startup"],
                                                            ["maps/b/map.json", "maps/b/terrain.png"]))
            self.assertEqual(forget(lost)[1], ["models/extra/Big/meta.json", lost])
            made["ui/portraits/_named/Arrow.png"] = "bloon_models"
            self.assertEqual(forget("ui/portraits/_named/Arrow.png")[1], ["sprites/Other/Arrow.png", "ui/portraits/_named/Arrow.png"])
            forget(ex.BORDERS)
            # Smaller than it was: a file steps add to, without what they had added before.
            self.assertEqual(ex.still_broken(C, {"audio/a.ogg": 1}), ex.broken_files(C))
            self.write("audio/a.ogg", b"x")
            self.assertEqual(ex.still_broken(C, {"audio/a.ogg": 5})["audio"], ["audio/a.ogg"])
        finally:
            ex.release_list, ex.build_id = was, was_id

    def test_a_clean_setup_as_the_last_way_out_starts_only_when_it_can_and_once(self):
        import extract_all as ex
        (self.out / "tools").mkdir()
        mine = {"settings.json", "saved-games/a.json", "../mods/mine/mod.json", "../maps_btd6_community/ABCDEFG.json", "../Custom Music/song.ogg"}
        made = {"models/map_a/meta.json", "game/game.json", "sprites/a.png", "assets_version.json"}

        class C:
            root = self.out
            out = self.out / "local_extracted"
        for n in mine | made:
            self.write(f"local_extracted/{n}", b"x")
        was = {n: getattr(ex, n) for n in ("build_id", "game_changed", "outdated")}
        full = ex.shutil.disk_usage
        ex.build_id, ex.game_changed, ex.outdated = lambda _: "b", lambda *_: None, lambda *_: False
        state, bad = {"fingerprint": "f", "done": {"towers": 1}}, {"towers": ["sprites/a.png"]}
        try:
            self.assertFalse(ex.is_damaged(C, state, bad))  # (no record: a first setup)
            (C.out / ic.RECORD).write_text('{"sprites/a.png": ["towers", 1]}')
            self.assertTrue(ex.is_damaged(C, state, bad))
            self.assertFalse(ex.is_damaged(C, state, {}))
            ex.outdated = lambda *_: True
            self.assertFalse(ex.is_damaged(C, state, bad))  # (an update)
            ex.game_changed = lambda *_: "BTD6's files are incomplete"
            self.assertIn("incomplete", ex.why_not_from_nothing(C, "f", ["sprites/a.png"]))
            ex.game_changed = lambda *_: None
            ex.shutil.disk_usage = lambda _: full(self.out)._replace(free=1 << 30)
            self.assertIn("1.0 GB are free", ex.why_not_from_nothing(C, "f", ["sprites/a.png"]))
            ex.shutil.disk_usage = lambda _: full(self.out)._replace(free=99 << 30)
            self.assertIsNone(ex.why_not_from_nothing(C, "f", ["sprites/a.png"]))
            self.assertTrue(all((C.out / n).is_file() for n in mine | made))
            ex.from_nothing(C, state, {}, ["sprites/a.png"])
            self.assertEqual(({n for n in mine | made if (C.out / n).is_file()}, state["done"]), (mine, {}))
            self.assertIn("tried before", ex.why_not_from_nothing(C, "f", ["sprites/a.png", "sprites/b.png"]))
            self.assertIsNone(ex.why_not_from_nothing(C, "f", ["sprites/b.png"]))
        finally:
            ex.shutil.disk_usage = full
            for n, f in was.items():
                setattr(ex, n, f)

    def test_a_display_counts_as_finished_only_with_its_description(self):
        sys.path.insert(0, str(Path(ic.__file__).parent / "assets"))
        from export_checkpoint import finished
        self.write("models/p/.export_complete", b"x")
        self.assertFalse(finished(self.out / "models/p"))
        self.write("models/p/sprite.json", b"{}")
        self.assertTrue(finished(self.out / "models/p"))

    def test_an_old_models_unreadable_file_does_not_stop_setup(self):
        import subprocess
        import extract_all as ex
        self.write("models/Old/tiers/Old-000/meta.json", b"old")
        self.write("models/Zero/meta.json", bytes(40))
        self.write("models/Dart/meta.json", b"{}")
        self.write("models/Dart/mesh.bin", b"x")
        ran = []

        class C:
            root, out, game = self.out, self.out, self.out

            @staticmethod
            def py(script, *args):
                ran.append(Path(script).stem)
                if ran[-1] == "canonical_anims" and any((self.out / n).exists() for n in ("models/Old/tiers/Old-000/meta.json", "models/Zero/meta.json")):
                    raise subprocess.CalledProcessError(1, script)
        ex.finish(C)
        self.assertEqual(ran.count("canonical_anims"), 2)
        self.assertEqual(ran[-1], "compact_json")
        self.assertTrue((self.out / "models/Dart/meta.json").is_file())

        def broken(script, *args):  # another fault stops it as before
            if "canonical" in script:
                raise subprocess.CalledProcessError(1, script)
        C.py = staticmethod(broken)
        with self.assertRaises(subprocess.CalledProcessError):
            ex.finish(C)

    @unittest.skipUnless(os.name == "nt", "junctions")
    def test_junctions_are_not_followed(self):
        self.write("elsewhere/x.json", b"{}")
        (self.out / "models").mkdir()
        os.system(f'cmd /c mklink /J "{self.out / "models" / "link"}" "{self.out / "elsewhere"}" >NUL')
        self.assertEqual(ic.scan(self.out, ["models"], []), {})


if __name__ == "__main__":
    unittest.main()
