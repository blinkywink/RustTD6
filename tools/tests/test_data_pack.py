import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import data_pack  # noqa: E402


class DataPackTests(unittest.TestCase):
    def test_numbers_and_text_travel_art_and_player_files_do_not(self):
        data = ["game/game.json", "decoded/values.json.zst", "game/game_mk.key", "display_plans/Powers.json",
                "game_model/mod_editor/towers/Adora.json", "text/Spanish (LATAM).xml",
                "game_model/sim_model.bytes", "ui/runtime/music.json", "text/languages.json", "maps/logs/map.json",
                "maps/logs/mechanics.json", "ui/prefabs/x.json"]
        art = ["models/X/tex.png", "models/X/tex.bct.zst", "models/X/verts.bin.zst", "models/X/motion.json.zst",
               "audio/a.ogg", "shaders/s.json", "fonts/f.json", "effects/X/mesh_Geo1", "models/X/anim_q.bin.wz",
               "models/X/meta.json", "effects/X/effect.json.zst", "sprites/_borders.json", "maps/logs/binds.json",
               "catalog_sprites.json", "cab_index.json", "all_container_paths.json"]
        private = ["settings.json", "local-profile.json", "online/x.json", "cache/x.json", "assets_version.json",
                   "game_version.json", ".extract_state.json", "instance.json", "tower-xp.json",
                   "saved-games/Cubism.json", "tower-xp.backup.json", "settings.backup.json", "coop-rejoin.json",
                   "custom_presets.json", "ui-methods.jsonl", "models_old/a.json"]
        for rel in data:
            self.assertTrue(data_pack.is_data(rel), rel)
        for rel in art + private:
            self.assertFalse(data_pack.is_data(rel), rel)

    def test_build_then_apply_makes_the_data_exactly_the_packs_and_keeps_art_and_indexes(self):
        try:
            import zstandard  # noqa: F401
        except ImportError:
            self.skipTest("zstandard")
        with tempfile.TemporaryDirectory() as t:
            src, dst, pack = Path(t, "src"), Path(t, "dst"), Path(t, "p.tar.zst")
            for root, files in ((src, {"game/game.json": "ours", "ui/runtime/u.json.zst": "fx",
                                       "models/M/t.png": "art-src", "models/M/meta.json": "meta-src"}),
                                (dst, {"game/game.json": "theirs", "ui/runtime/u.json": "old",
                                       "models/M/t.png": "art-dst", "models/M/meta.json": "meta-dst",
                                       "display_plans/NewTower.json": "new-tower", "catalog_sprites.json": "index",
                                       "settings.json": "mine"})):
                for rel, text in files.items():
                    (root / rel).parent.mkdir(parents=True, exist_ok=True)
                    (root / rel).write_text(text)
            data_pack.build(src, pack)
            self.assertEqual(data_pack.apply(pack, dst), 3)  # game.json, u.json, the art list
            self.assertEqual((dst / "game/game.json").read_text(), "ours")
            self.assertEqual((dst / "ui/runtime/u.json.zst").read_text(), "fx")
            self.assertFalse((dst / "ui/runtime/u.json").exists())
            self.assertEqual((dst / "models/M/t.png").read_text(), "art-dst")
            self.assertEqual((dst / "models/M/meta.json").read_text(), "meta-dst")
            self.assertFalse((dst / "display_plans/NewTower.json").exists())
            self.assertEqual((dst / "catalog_sprites.json").read_text(), "index")
            self.assertEqual((dst / "settings.json").read_text(), "mine")

    def test_a_new_export_gets_into_the_next_pack_though_the_last_one_removed_it(self):
        try:
            import zstandard  # noqa: F401
        except ImportError:
            self.skipTest("zstandard")
        with tempfile.TemporaryDirectory() as t:
            dev, install, old, new = Path(t, "dev"), Path(t, "install"), Path(t, "old.zst"), Path(t, "new.zst")

            def put(root, *names):
                for rel in names:
                    (root / rel).parent.mkdir(parents=True, exist_ok=True)
                    (root / rel).write_text(rel)
            put(dev, "game/game.json")
            data_pack.build(dev, old)
            put(dev, "ui/prefabs/New.json", "ui/prefabs/DevOnly.json")
            put(install, "game/game.json", "ui/prefabs/New.json")
            config = Path(t, "hosted_data.json")
            config.write_text(json.dumps({"sha256": "a", "name": "p"}))
            with patch.object(data_pack, "CONFIG", config), patch.object(data_pack, "ensure_pack", lambda root: old):
                data_pack.fetch(install)
                self.assertFalse((install / "ui/prefabs/New.json").exists())
                data_pack.fetch(install)  # (again, with nothing to remove: the note stays)
            self.assertEqual(data_pack.left_out(install), {"ui/prefabs/New.json"})
            # The old pack fails its trial, and no release list comes from this install.
            self.assertEqual([p for p in data_pack.test(old, install, dev, Path(t, "work")) if "lacks" in p],
                             ["setup makes it, the pack lacks it: ui/prefabs/New.json"])
            ic = data_pack.install_check
            (install / ic.RECORD).write_text(json.dumps({"game/game.json": ["game_data", 14]}))
            (install / ic.KEY).write_text("1:2:3")
            self.assertEqual(ic.main(["write", str(install), str(Path(t, "list.gz"))]), 1)
            self.assertFalse(Path(t, "list.gz").exists())
            data_pack.build(dev, new, install)
            with patch.object(data_pack, "CONFIG", config), patch.object(data_pack, "ensure_pack", lambda root: new):
                data_pack.fetch(install)
            self.assertTrue((install / "ui/prefabs/New.json").is_file())
            self.assertFalse((install / "ui/prefabs/DevOnly.json").exists())
            self.assertEqual(ic.left_out(install), set())
            self.assertEqual(data_pack.test(new, install, dev, Path(t, "work")), [])
            self.assertEqual(ic.main(["write", str(install), str(Path(t, "list.gz"))]), 0)

    def test_a_pack_that_came_after_the_models_marks_them_for_the_next_setup(self):
        try:
            import zstandard  # noqa: F401
        except ImportError:
            self.skipTest("zstandard")
        for theirs, late in (("Smaller.prefab", True), ("Cluster.prefab", False), ("NotInThisGame.prefab", False)):
            with self.subTest(theirs), tempfile.TemporaryDirectory() as t:
                dev, install, pack, config = Path(t, "dev"), Path(t, "install"), Path(t, "p.zst"), Path(t, "hosted_data.json")
                for root, prefab in ((dev, theirs), (install, "Cluster.prefab")):
                    (root / "display_plans").mkdir(parents=True)
                    (root / "display_plans/base.json").write_text(json.dumps({"projectiles": {"Bomb": {"prefab": prefab, "bundle": "b"}}}))
                (install / "all_container_paths.json").write_text(json.dumps({"Smaller.prefab": "b", "Cluster.prefab": "b"}))
                data_pack.build(dev, pack)
                config.write_text(json.dumps({"sha256": "a" * 64, "name": "p"}))
                sys.path.insert(0, str(Path(data_pack.__file__).parent / "assets"))
                import hosted_plans
                with patch.object(data_pack, "CONFIG", config), patch.object(hosted_plans, "ROOT", install):
                    # Setup without the download: the plan writers use their own and leave the note.
                    with patch.object(data_pack, "ensure_pack", lambda root: None):
                        hosted_plans._cache.clear()
                        hosted_plans.prefer("base", {})
                        data_pack.fetch(install)
                    self.assertTrue((install / data_pack.NO_PLANS).is_file())
                    with patch.object(data_pack, "ensure_pack", lambda root: pack):
                        for _ in range(2):  # (a second fetch keeps the mark)
                            data_pack.fetch(install)
                            self.assertEqual(data_pack.plans_changed(install, data_pack.pack_number("a" * 64)), late)
                    hosted_plans._cache.clear()
                self.assertFalse((install / data_pack.NO_PLANS).exists())

    def test_a_pack_never_holds_saves_backups_or_dumps(self):
        try:
            import zstandard
        except ImportError:
            self.skipTest("zstandard")
        stray = ("coop-rejoin.json", "saved-games/treestump.json", "settings.backup.json", "tower-xp.backup.json",
                 "custom_presets.json", "ui-methods.jsonl", "wallet-bank.txt", "models_old/a.json")
        with tempfile.TemporaryDirectory() as t:
            src, pack = Path(t, "src"), Path(t, "p.tar.zst")
            for rel in stray + ("game/game.json",):
                (src / rel).parent.mkdir(parents=True, exist_ok=True)
                (src / rel).write_text("x")
            data_pack.build(src, pack)
            self.assertEqual(data_pack.check(pack), [])
            dst = Path(t, "dst")
            self.assertEqual(data_pack.apply(pack, dst), 2)  # game.json, the art list
            manifest = json.loads((dst / "relink_manifest.json").read_text())
            self.assertEqual(manifest["files"], {})
            for name in ("game/dump.txt", "ui/runtime/a.backup.json"):
                (src / name).parent.mkdir(parents=True, exist_ok=True)
                (src / name).write_text("x")
                with self.assertRaises(SystemExit, msg=name):
                    data_pack.build(src, pack)
                (src / name).unlink()
            # A pack made some other way is refused too.
            import tarfile
            with open(pack, "wb") as raw, zstandard.ZstdCompressor().stream_writer(raw) as z, \
                    tarfile.open(fileobj=z, mode="w|") as tar:
                tar.add(src / "coop-rejoin.json", arcname="coop-rejoin.json")
            self.assertEqual(data_pack.check(pack), ["coop-rejoin.json"])

    def strays(self, t, names):
        path = Path(t, "strays.json")
        digest = hashlib.sha256(b"shipped").hexdigest()
        path.write_text(json.dumps({name: [digest] for name in names}))
        return path

    def test_shipped_strays_move_aside_or_go_and_the_players_own_files_stay(self):
        with tempfile.TemporaryDirectory() as t:
            root = Path(t, "install/local_extracted")
            (root / "saved-games").mkdir(parents=True)
            for rel in ("saved-games/treestump.json", "settings.backup.json", "coop-rejoin.json", "wallet.txt"):
                (root / rel).write_text("shipped")
            (root / "custom_presets.json").write_text("the player's own")
            keep = data_pack.STRAYS
            data_pack.STRAYS = self.strays(t, ["saved-games/treestump.json", "settings.backup.json",
                                               "coop-rejoin.json", "wallet.txt", "custom_presets.json"])
            try:
                self.assertEqual(data_pack.remove_shipped(root), (2, 2))  # ticket and dump; save and backup
            finally:
                data_pack.STRAYS = keep
            aside = data_pack.aside_folder(root.resolve())
            self.assertEqual(aside.parent, root.resolve().parent)
            for rel in ("saved-games/treestump.json", "settings.backup.json"):
                self.assertEqual((aside / rel).read_text(), "shipped", rel)
                self.assertFalse((root / rel).exists(), rel)
            self.assertFalse((root / "coop-rejoin.json").exists())
            self.assertEqual((root / "custom_presets.json").read_text(), "the player's own")
            # A staged update's moved files go beside the install, which outlives the staging.
            staged = Path(t, "install/update/payload/local_extracted")
            self.assertEqual(data_pack.aside_folder(staged).parent, Path(t, "install"))
        shipped = json.loads(data_pack.STRAYS.read_text())
        for name in ("coop-rejoin.json", "saved-games/treestump.json", "settings.backup.json", "tower-xp.backup.json",
                     "custom_presets.json"):
            self.assertIn(name, shipped)
            self.assertFalse(data_pack.is_data(name), name)

    def test_replay_data_is_never_packed_or_applied_and_leaves_installs(self):
        rel = "game/mk/0_0_0_0_1fff_0.json"
        self.assertFalse(data_pack.is_data(rel))
        with tempfile.TemporaryDirectory() as t:
            for home, left in (("install", False), ("checkout", True)):
                root = Path(t, home, "local_extracted")
                (root / "game/mk").mkdir(parents=True)
                (root / rel).write_text("{}")
                (root / "game/game.json").write_text("{}")
                if left:
                    (root.parent / "Cargo.toml").write_text("")
                self.assertEqual(list(data_pack.unlisted(root)), [])
                data_pack.remove_shipped(root)
                self.assertEqual((root / "game/mk").exists(), left)
                self.assertTrue((root / "game/game.json").exists())

    def test_nothing_is_taken_from_a_checkout_or_a_linked_folder(self):
        with tempfile.TemporaryDirectory() as t:
            keep = data_pack.STRAYS
            data_pack.STRAYS = self.strays(t, ["coop-rejoin.json", "custom_presets.json"])
            try:
                for mark in (".git", "Cargo.toml"):
                    root = Path(t, mark.strip("."), "local_extracted")
                    root.mkdir(parents=True)
                    (root.parent / mark).write_text("")
                    (root / "coop-rejoin.json").write_text("shipped")
                    (root / "custom_presets.json").write_text("shipped")
                    self.assertEqual(data_pack.remove_shipped(root), (0, 0))
                    self.assertTrue((root / "coop-rejoin.json").exists())
                real = Path(t, "real")
                real.mkdir()
                (real / "custom_presets.json").write_text("shipped")
                link = Path(t, "linked/local_extracted")
                link.parent.mkdir()
                try:
                    link.symlink_to(real, target_is_directory=True)
                except OSError:  # (Windows without developer mode: a junction)
                    import _winapi
                    _winapi.CreateJunction(str(real), str(link))
                self.assertEqual(data_pack.remove_shipped(link), (0, 0))
                self.assertTrue((real / "custom_presets.json").exists())
            finally:
                data_pack.STRAYS = keep

    def test_applying_an_old_pack_never_overwrites_the_players_files(self):
        try:
            import zstandard
        except ImportError:
            self.skipTest("zstandard")
        import tarfile
        own = ("settings.json", "settings.backup.json", "custom_presets.json", "tower-xp.backup.json",
               "saved-games/treestump.json", "coop-rejoin.json")
        with tempfile.TemporaryDirectory() as t:
            src, dst, pack = Path(t, "src"), Path(t, "dst"), Path(t, "old.tar.zst")
            for root, text in ((src, "the packer's"), (dst, "mine")):
                for rel in own:
                    (root / rel).parent.mkdir(parents=True, exist_ok=True)
                    (root / rel).write_text(text)
            manifest = src / "relink_manifest.json"
            manifest.write_text(json.dumps({"files": {rel: "0" * 24 for rel in own}}))
            with open(pack, "wb") as raw, zstandard.ZstdCompressor().stream_writer(raw) as z, \
                    tarfile.open(fileobj=z, mode="w|") as tar:
                for rel in own + ("relink_manifest.json",):
                    tar.add(src / rel, arcname=rel)
            data_pack.apply(pack, dst)
            for rel in own:
                self.assertEqual((dst / rel).read_text(), "mine", rel)

    def test_relink_finds_renamed_or_moved_art_and_reports_the_rest(self):
        try:
            import zstandard
        except ImportError:
            self.skipTest("zstandard")
        with tempfile.TemporaryDirectory() as t:
            ours, theirs = Path(t, "ours"), Path(t, "theirs")
            art = {"models/Dart/tex.png": "dart-tex", "models/Dart/meta.json": "dart-meta",
                   "models/Dart/tiers/000/verts.bin": "dart-verts", "models/Dart/tiers/000/idx.bin": "dart-idx",
                   "models/Dart/tiers/000/skin.bin": "dart-skin", "effects/Boom/tex.png": "boom",
                   "audio/pop.ogg": "pop", "models/Gone/tex.png": "gone"}
            for rel, text in art.items():
                (ours / rel).parent.mkdir(parents=True, exist_ok=True)
                (ours / rel).write_text(text)
            manifest = data_pack.art_manifest(ours)
            self.assertEqual(set(manifest["files"]), set(art))
            # A newer BTD6: the Dart folder renamed with one texture redrawn, the effect's texture
            # moved (and packed), the pop sound moved, the Gone model removed.
            new = {"models/DartV2/tex.png": "dart-tex-redrawn", "models/DartV2/meta.json": "dart-meta",
                   "models/DartV2/tiers/000/verts.bin": "dart-verts", "models/DartV2/tiers/000/idx.bin": "dart-idx",
                   "models/DartV2/tiers/000/skin.bin": "dart-skin", "audio/sfx/pop_renamed.ogg": "pop"}
            for rel, text in new.items():
                (theirs / rel).parent.mkdir(parents=True, exist_ok=True)
                (theirs / rel).write_text(text)
            (theirs / "effects/Moved").mkdir(parents=True)
            (theirs / "effects/Moved/tex.png.zst").write_bytes(zstandard.ZstdCompressor().compress(b"boom"))
            report = data_pack.relink(theirs, manifest)
            self.assertEqual((theirs / "audio/pop.ogg").read_text(), "pop")
            self.assertTrue((theirs / "effects/Boom/tex.png.zst").is_file())
            self.assertEqual((theirs / "models/Dart/tex.png").read_text(), "dart-tex-redrawn")
            self.assertEqual((theirs / "models/Dart/tiers/000/verts.bin").read_text(), "dart-verts")
            self.assertFalse((theirs / "models/Gone/tex.png").exists())
            self.assertEqual(report["still_missing_files"], ["models/Gone/tex.png"])
            # Nothing missing: nothing to do.
            self.assertEqual(data_pack.relink(ours, manifest)["missing"], 0)

    def test_relink_finds_a_renamed_picture_redrawn_a_little_by_its_look(self):
        try:
            from PIL import Image
        except ImportError:
            self.skipTest("Pillow")
        with tempfile.TemporaryDirectory() as t:
            ours, theirs = Path(t, "ours"), Path(t, "theirs")
            for d in (ours / "sprites", theirs / "sprites"):
                d.mkdir(parents=True)
            import random
            rng = random.Random(7)
            grad = Image.new("RGB", (64, 32))
            grad.putdata([(v, v, v) for v in (rng.randrange(256) for _ in range(64 * 32))])
            grad = grad.resize((8, 4)).resize((64, 32))  # blocky: a clear picture at dHash's scale
            grad.save(ours / "sprites/Icon.png")
            other = Image.new("RGB", (64, 32))
            other.putdata([(v, v, v) for v in (rng.randrange(256) for _ in range(64 * 32))])
            other = other.resize((8, 4)).resize((64, 32))
            other.save(ours / "sprites/Other.png")
            manifest = data_pack.art_manifest(ours)
            self.assertEqual(set(manifest["look"]), {"sprites/Icon.png", "sprites/Other.png"})
            # A newer BTD6: Icon renamed and touched up (a few pixels), Other gone, an unrelated picture added.
            touched = grad.copy()
            for x in range(5):
                touched.putpixel((x, 0), (0, 0, 0))
            (theirs / "sprites/moved").mkdir()
            touched.save(theirs / "sprites/moved/Icon.png")
            Image.new("RGB", (64, 32), (200, 10, 10)).save(theirs / "sprites/Red.png")
            report = data_pack.relink(theirs, manifest)
            self.assertEqual(report["by_look"], 1)
            self.assertTrue((theirs / "sprites/Icon.png").is_file())
            self.assertFalse((theirs / "sprites/Other.png").exists())
            self.assertEqual(report["still_missing_files"], ["sprites/Other.png"])
            self.assertEqual([(i["path"], i["from"], i["confidence"]) for i in report["used"]],
                             [("sprites/Icon.png", "sprites/moved/Icon.png", "strong")])
            # A new list decides afresh: the same answer again, nothing left from the first time.
            self.assertEqual(data_pack.relink(theirs, manifest)["used"], report["used"])
            # Only a similar name: listed as uncertain, not used.
            (theirs / "sprites/moved/Icon.png").rename(theirs / "sprites/Icon2.png")
            report = data_pack.relink(theirs, manifest)
            self.assertEqual((report["used"], [(w["path"], w["seen"]) for w in report["weak"]]),
                             ([], [("sprites/Icon.png", "sprites/Icon2.png")]))
            self.assertFalse((theirs / "sprites/Icon.png").exists())

    def test_relink_never_takes_a_sibling_and_never_half_an_asset(self):
        def write(root, files):
            for rel, text in files.items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(text)
        with tempfile.TemporaryDirectory() as t:
            ours, theirs = Path(t, "ours"), Path(t, "theirs")
            tex = {f"tex/{i}.png": f"picture {i}" for i in range(9)}
            write(ours, {**{f"effects/BossStandard/{k}": v for k, v in tex.items()}, "effects/BossStandard/effect.json": "standard",
                         "models/Old/meta.json": "old", "models/Old/skin.bin": "old skin", "effects/Stays/effect.json": "one"})
            manifest = data_pack.art_manifest(ours)
            # Removed, while a sibling with the same pictures and an unrelated model with the same file names were added.
            write(theirs, {**{f"effects/BossElite/{k}": v for k, v in tex.items()}, "effects/BossElite/effect.json": "elite",
                           "models/New/meta.json": "new", "models/New/skin.bin": "new skin", "effects/Stays/effect.json": "two"})
            report = data_pack.relink(theirs, manifest, compare=True)
            self.assertEqual(report["used"], [])
            self.assertFalse((theirs / "effects/BossStandard/tex/0.png").exists())
            self.assertFalse((theirs / "models/Old/meta.json").exists())
            self.assertEqual(report["still_missing"], 12)
            self.assertEqual(report["changed_files"], ["effects/Stays/effect.json"])  # same name, other content: said

    def test_a_new_asset_never_takes_a_known_ones_name(self):
        ours = "Assets/Monkeys/Druid/Bolt.prefab"
        cases = {"new beside ours": ({ours: "b", "Assets/A/Bolt.prefab": "b"}, ["Assets/A/Bolt.prefab"]),
                 "ours moved": ({"Assets/A/Bolt.prefab": "b"}, []),
                 "another name": ({ours: "c", "Assets/A/Bolt2.prefab": "b"}, []),
                 "nothing new": ({ours: "b"}, [])}
        for case, (index, left_out) in cases.items():
            self.assertEqual(data_pack.drop_newcomers(index, [ours]), left_out, case)
        # The pack has the list, and an install without a pack is left as it is.
        with tempfile.TemporaryDirectory() as t:
            root, pack = Path(t, "src"), Path(t, "p.tar.zst")
            (root / "game").mkdir(parents=True)
            (root / "game/game.json").write_text("{}")
            index = root / "all_container_paths.json"
            index.write_text(json.dumps({ours: "b"}))
            data_pack.build(root, pack)
            self.assertEqual(data_pack.check(pack), [])
            index.write_text(json.dumps({ours: "b", "Assets/A/Bolt.prefab": "b"}))
            with patch.object(data_pack, "ensure_pack", lambda out: None):
                self.assertEqual(data_pack.keep_known(root), [])
            with patch.object(data_pack, "ensure_pack", lambda out: pack):
                self.assertEqual(data_pack.keep_known(root), ["Assets/A/Bolt.prefab"])
            self.assertEqual(json.loads(index.read_text()), {ours: "b"})

    def test_the_player_gets_one_plain_line(self):
        report = {"still_missing_files": ["models/Dart/meta.json", "models/Dart/tex/0.png", "effects/Boom/effect.json",
                                          "ui/portraits/A.png", "ui/portraits/B.png"]}
        self.assertEqual(data_pack.missing_line("58.3", report),
                         "BTD6 58.3 moved or removed 1 effect, 1 model and 2 pictures; RustTD6 plays without them until its next update")
        self.assertIsNone(data_pack.missing_line("58.3", {}))

    def test_a_new_list_never_removes_what_setup_exported_since(self):
        with tempfile.TemporaryDirectory() as t:
            root = Path(t)
            (root / "sprites/New.png").parent.mkdir(parents=True)
            (root / "sprites/New.png").write_text("picture")
            manifest = {"files": {"sprites/Old.png": data_pack.content_hash(root / "sprites/New.png")}}
            self.assertEqual(data_pack.relink(root, manifest)["by_content"], 1)
            (root / "sprites/Old.png").unlink()
            (root / "sprites/Old.png").write_text("the real one")
            data_pack.relink(root, manifest)
            self.assertEqual((root / "sprites/Old.png").read_text(), "the real one")

    def test_a_relinked_file_stays_when_its_source_is_gone(self):
        with tempfile.TemporaryDirectory() as t:
            root = Path(t)
            (root / "models/Spike/tex").mkdir(parents=True)
            (root / "models/Spike/tex/a.bct").write_bytes(b"blocks")
            manifest = {"files": {"models/shared_textures/ab.bct": data_pack.content_hash(root / "models/Spike/tex/a.bct")}}
            self.assertEqual(data_pack.relink(root, manifest)["by_content"], 1)
            # (The model is exported again, and uses the shared one now.)
            (root / "models/Spike/tex/a.bct").unlink()
            for listed in (manifest, {"files": {"models/other/tex/b.bct": "0"}}):
                data_pack.relink(root, listed)
                self.assertEqual((root / "models/shared_textures/ab.bct").read_bytes(), b"blocks")

    def test_hosted_pack_was_built_by_these_export_tools(self):
        """tools/hosted_data.json's pack takes its art list from an install these tools made: after
        raising a STEP_VERSIONS entry, update the installed RustTD6, then `sh tools/publish_data.sh`."""
        cfg = json.loads(data_pack.CONFIG.read_text(encoding="utf-8"))
        self.assertEqual(cfg.get("tools"), data_pack.tools_fingerprint(),
                         "export tools changed since the hosted pack was built: run sh tools/publish_data.sh")

    def test_the_release_list_is_from_a_setup_with_this_pack_and_these_steps(self):
        """install_check.py writes the list only when the pack held every data file setup made: with the
        list's build id naming this pack and these step versions, no release goes out with a pack that
        lacks a screen. After publishing the pack: a clean setup, then `install_check.py write`."""
        import gzip
        import extract_all
        path = data_pack.CONFIG.with_name(data_pack.install_check.LIST)
        self.assertTrue(path.is_file(), "no tools/install_list.json.gz: make a clean setup with this pack, then install_check.py write")
        build = json.loads(gzip.decompress(path.read_bytes()))["build"]
        self.assertEqual(build.rsplit(":", 1)[-1], extract_all.asset_revision(), "the release list is from another data pack or other export steps")

    def test_the_content_list_is_from_these_steps_this_pack_and_the_supported_btd6(self):
        """Another release's list is never compared with (content_check.py): a wrong file would go unseen."""
        import content_check
        import extract_all
        root = data_pack.CONFIG.parents[1]
        key = content_check.load(data_pack.CONFIG.with_name(content_check.LIST)).get("key")
        self.assertIsNotNone(key, "no tools/content_list.json.gz: make a clean setup, then content_check.py write")
        self.assertEqual((key["steps"], key["pack"]), (extract_all.asset_revision(), json.loads(data_pack.CONFIG.read_text(encoding="utf-8"))["sha256"]))
        self.assertTrue(key["btd6"].startswith((root / "BTD6_VERSION").read_text().strip() + "."), key)

    def test_plans_follow_our_prefabs_where_the_install_still_has_them(self):
        sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "assets"))
        import hosted_plans
        ours = {"towers": {"000": {"prefab": "A/Dart.prefab", "bundle": "old.bundle"},
                           "100": {"prefab": "A/Sharp.prefab", "bundle": "old.bundle"},
                           "200": {"prefab": "A/Gone.prefab", "bundle": "old.bundle"}},
                "projectiles": {"g1": {"name": "Dart", "prefab": "A/DartProj.prefab"}}}
        hosted_plans._cache.update(plans={"DartMonkey": ours},
                                   index={"A/Dart.prefab": "new.bundle", "A/Sharp.prefab": "new.bundle",
                                          "A/DartProj.prefab": "p.bundle"})
        theirs = {"towers": {"000": {"prefab": "A/DartV2.prefab", "bundle": "new.bundle"},
                             "200": {"prefab": "A/Their200.prefab", "bundle": "new.bundle"}},
                  "projectiles": {}}
        out = hosted_plans.prefer("DartMonkey", theirs)
        self.assertEqual(out["towers"]["000"], {"prefab": "A/Dart.prefab", "bundle": "new.bundle"})
        self.assertEqual(out["towers"]["100"]["prefab"], "A/Sharp.prefab")
        self.assertEqual(out["towers"]["200"]["prefab"], "A/Their200.prefab")  # ours is gone from this install
        self.assertEqual(out["projectiles"]["g1"]["prefab"], "A/DartProj.prefab")
        self.assertIs(hosted_plans.prefer("Unknown", theirs), theirs)



class _Answer:
    """What urlopen gives back: the body in pieces, then (for `cut`) a dropped connection."""

    def __init__(self, body, cut=False):
        self.body, self.cut = body, cut

    def __enter__(self):
        return self

    def __exit__(self, *a):
        return False

    def read(self, n):
        if not self.body and self.cut:
            raise ConnectionResetError("connection reset by peer")
        piece, self.body = self.body[:n], self.body[n:]
        return piece


class DownloadTests(unittest.TestCase):
    BODY = b"numbers pack " * 5000
    SHA = hashlib.sha256(BODY).hexdigest()

    def fetch(self, answers):
        """download_pack against a list of answers (bytes, an _Answer, or an exception to raise),
        into a folder with spaces and non-ASCII letters: (result, requests made, folder's files, pack)."""
        asked = []

        def opener(req, timeout=None):
            asked.append(req.full_url)
            a = answers[len(asked) - 1]
            if isinstance(a, Exception):
                raise a
            return a if isinstance(a, _Answer) else _Answer(a)

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "Jeux vid\u00e9o \u65e5\u672c\u8a9e"
            root.mkdir()
            pack = root / ".hosted_data.tar.zst"
            why = data_pack.download_pack("https://example.invalid/pack", self.SHA, pack, pause=0, opener=opener)
            return why, len(asked), sorted(p.name for p in root.iterdir()), pack.read_bytes() if pack.is_file() else None

    def test_a_good_download_is_saved_in_one_request(self):
        self.assertEqual(self.fetch([self.BODY]), (None, 1, [".hosted_data.tar.zst"], self.BODY))

    def test_a_dropped_connection_or_damaged_file_is_tried_again(self):
        answers = [OSError("timed out"), _Answer(self.BODY[:900], cut=True), self.BODY]
        self.assertEqual(self.fetch(answers), (None, 3, [".hosted_data.tar.zst"], self.BODY))
        self.assertEqual(self.fetch([self.BODY[:-1], self.BODY])[:2], (None, 2))

    def test_three_failures_give_the_reason_and_leave_no_file(self):
        why, asked, left, pack = self.fetch([self.BODY[:-1]] * 3)
        self.assertEqual((why, asked, left, pack), ("checksum mismatch", 3, [], None))
        why, asked, left, pack = self.fetch([OSError("timed out")] * 3)
        self.assertEqual((asked, left, pack), (3, [], None))
        self.assertIn("timed out", why)

    def test_a_missing_file_is_not_asked_for_again(self):
        import urllib.error
        gone = urllib.error.HTTPError("https://example.invalid/pack", 404, "Not Found", None, None)
        why, asked, left, _ = self.fetch([gone, self.BODY])
        self.assertEqual((asked, left), (1, []))
        self.assertIn("404", why)

    def test_file_sha256_matches_hashlib(self):
        with tempfile.TemporaryDirectory() as tmp:
            f = Path(tmp) / "a b.bin"
            f.write_bytes(self.BODY)
            self.assertEqual(data_pack.file_sha256(f), self.SHA)


if __name__ == "__main__":
    unittest.main()
