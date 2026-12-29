import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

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
            touched.save(theirs / "sprites/IconNew.png")
            Image.new("RGB", (64, 32), (200, 10, 10)).save(theirs / "sprites/Red.png")
            report = data_pack.relink(theirs, manifest)
            self.assertEqual(report["by_look"], 1)
            self.assertTrue((theirs / "sprites/Icon.png").is_file())
            self.assertFalse((theirs / "sprites/Other.png").exists())
            self.assertEqual(report["still_missing_files"], ["sprites/Other.png"])

    def test_hosted_pack_was_built_by_these_export_tools(self):
        """tools/hosted_data.json's pack takes its art list from an install these tools made: after
        raising a STEP_VERSIONS entry, update the installed RustTD6, then `sh tools/publish_data.sh`."""
        cfg = json.loads(data_pack.CONFIG.read_text(encoding="utf-8"))
        self.assertEqual(cfg.get("tools"), data_pack.tools_fingerprint(),
                         "export tools changed since the hosted pack was built: run sh tools/publish_data.sh")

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
