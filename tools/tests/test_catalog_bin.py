"""The exact asset lookup (tools/assets/catalog_bin.py, shot_names.py) on made-up catalogs: an id means its own path,
whatever a BTD6 update renames, moves, copies under the same name or drops."""
import contextlib
import io
import json
import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "assets"))
import catalog_bin  # noqa: E402
import shot_names  # noqa: E402


def catalog(entries, version=2):
    """A version 2 catalog of [(key, [internal ids])]."""
    d = bytearray(struct.pack("<3I", catalog_bin.MAGIC, version, 0))

    def put(raw):
        d.extend(struct.pack("<I", len(raw)))
        at = len(d)
        d.extend(raw)
        return at

    def text(s):
        """Paths as chains of parts, last first (as the game's are); a non-ASCII part as UTF-16."""
        def plain(p):
            return put(p.encode("ascii")) if p.isascii() else put(p.encode("utf-16-le")) | 0x80000000
        parts = s.split("/")
        if len(parts) == 1:
            return plain(s)
        following = catalog_bin.NONE
        for p in parts:
            part = plain(p)
            at = len(d)
            d.extend(struct.pack("<2I", part, following))
            following = at
        return following | 0x40000000

    def record(*values):
        at = len(d)
        d.extend(struct.pack(f"<{len(values)}I", *values))
        return at
    table = []
    for key, ids in entries:
        where = [record(text(i.rsplit("/", 1)[-1]), text(i), 0, catalog_bin.NONE, 0, 0, 0) for i in ids]
        value = record(text(key), ord("/"))
        table += [record(0, value), put(struct.pack(f"<{len(where)}I", *where))]
    struct.pack_into("<I", d, 8, put(struct.pack(f"<{len(table)}I", *table)))
    return bytes(d)


A, B, C = "a" * 32, "b" * 32, "c" * 32
DART, ACE = "Assets/Monkeys/DartMonkey/Dart.prefab", "Assets/Monkeys/MonkeyAce/Dart.prefab"


class CatalogTests(unittest.TestCase):
    def paths(self, entries):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        (Path(folder.name) / "catalog_paths.json").write_text(json.dumps(catalog_bin.guid_paths(catalog(entries))), encoding="utf-8")
        return catalog_bin.AssetPaths(folder.name)

    def test_every_id_gives_its_own_path(self):
        found = catalog_bin.guid_paths(catalog([("Dart.prefab", [DART]), (A, [DART]), (B, [ACE]), (C, ["Assets/Pouākai/Icon.png", DART])]))
        self.assertEqual(found, {A: [DART], B: [ACE], C: ["Assets/Pouākai/Icon.png", DART]})

    def test_of_same_named_assets_the_ids_own_is_picked(self):
        both = [DART, ACE]
        before = self.paths([(A, [DART]), (B, [ACE])])
        self.assertEqual((before.only(A, both), before.only(B, both), before.unsure), ([DART], [ACE], {}))
        # Moved: the id follows it, beside another tower's new one of that name.
        moved = "Assets/Monkeys/MonkeyAce/Shots/Dart.prefab"
        self.assertEqual(self.paths([(A, [DART]), (B, [moved])]).only(B, [DART, moved]), [moved])
        # Split: a new id has the copy, the old one keeps its own.
        after = self.paths([(A, [DART]), (B, [ACE]), (C, [moved])])
        self.assertEqual((after.only(B, [DART, ACE, moved]), after.only(C, [DART, ACE, moved])), ([ACE], [moved]))
        # Dropped, or an id the catalog doesn't know: never silently one of several.
        gone = self.paths([(A, [DART])])
        self.assertEqual(gone.only(B, both), both)
        self.assertEqual(gone.unsure, {DART: 2})
        self.assertEqual(gone.only({A, B}, both), [DART])

    def test_another_format_is_said_not_misread(self):
        for data in (b"", b"{}" * 40, catalog([(A, [DART])], version=3), catalog([]), catalog([(A, [DART])])[:40]):
            with self.assertRaises(catalog_bin.UnknownCatalog):
                catalog_bin.guid_paths(data)
        with tempfile.TemporaryDirectory() as t, contextlib.redirect_stdout(io.StringIO()) as out:
            (Path(t) / "catalog.bin").write_bytes(b"other")
            self.assertIsNone(catalog_bin.named(Path(t) / "catalog.bin", ["png"]))
        self.assertIn("WARNING", out.getvalue())

    def test_same_named_shots_get_a_folder_each(self):
        plan = {A: {"name": "Dart", "prefab": DART}, B: {"name": "Dart", "prefab": ACE}, C: {"name": "Dart", "prefab": DART}}
        named = shot_names.named(plan)
        self.assertEqual({g: p["name"] for g, p in named.items()}, {A: "Dart", B: "Dart_bbbbbbbb", C: "Dart"})
        self.assertEqual(shot_names.base("Dart_bbbbbbbb"), "Dart")
        self.assertEqual(shot_names.base("HotSpikePile_10"), "HotSpikePile_10")


if __name__ == "__main__":
    unittest.main()
