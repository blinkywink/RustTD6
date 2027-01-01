"""What became of each asset in a newer BTD6 (tools/update/asset_snapshot.py), on made-up ones: every kind of change is
found with a reason, or left uncertain, and never answered with another asset."""
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "update"))
import asset_snapshot as s  # noqa: E402
import update_day  # noqa: E402


def art(content, look="0f0f0f0f0f0f0f0f", guid=None, bundle="art_1", kind="Texture2D"):
    return {"k": kind, "c": content, "l": look, "w": 64, "h": 64, "b": bundle} | ({"g": [guid]} if guid else {})


OLD = "Assets/A/Dart.png"


class CompareTests(unittest.TestCase):
    def only(self, new, old=None):
        """What compare says about OLD: its list, or (new path, confidence)."""
        r = s.compare(old or {OLD: art("one", guid="id")}, new)
        if OLD in r["moved"]:
            return r["moved"][OLD]["to"], r["moved"][OLD]["confidence"]
        return next(k for k, v in r.items() if OLD in v)

    def test_the_same_path(self):
        self.assertEqual(self.only({OLD: art("one", bundle="art_2")}), "same")  # (a bundle's hash is no change)
        self.assertEqual(self.only({OLD: art("one", bundle="library_2")}), "bundle")
        self.assertEqual(self.only({OLD: art("two", guid="id")}), "changed")
        self.assertEqual(self.only({}), "gone")

    def test_renamed_or_moved(self):
        for q in ("Assets/A/Arrow.png", "Assets/B/Dart.png", "Assets/B/Arrow.png"):
            self.assertEqual(self.only({q: art("two", guid="id")}), (q, "exact"), "by id")
            self.assertEqual(self.only({q: art("one", guid="new")}), (q, "exact"), "by content")
        self.assertEqual(self.only({"Assets/B/Dart.png": art("two")}), ("Assets/B/Dart.png", "strong"))
        self.assertEqual(self.only({"Assets/B/Dart.png": art("two", look="ffffffffffffffff")}), "uncertain")
        self.assertEqual(self.only({"Assets/B/Arrow.png": art("two")}), "gone")  # (alike, but nothing says it's this one)
        self.assertEqual(self.only({"Assets/B/Dart.png": art("two", kind="AudioClip")}), "gone")

    def test_split_and_merged(self):
        copies = {"Assets/B/Dart.png": art("one"), "Assets/C/Dart.png": art("one")}
        self.assertEqual(self.only(copies), "uncertain")
        copies["Assets/C/Dart.png"]["g"] = ["id"]
        self.assertEqual(self.only(copies), ("Assets/C/Dart.png", "exact"))
        two = {OLD: art("one"), "Assets/B/Dart.png": art("one")}
        r = s.compare(two, {"Assets/C/Dart.png": art("one")})
        self.assertEqual((sorted(r["uncertain"]), r["moved"]), (sorted(two), {}))

    def test_a_baked_model_and_its_original_are_two_things(self):
        baked, plain = "Assets/Generated/Assets/M/Dart.prefab", "Assets/M/Dart.prefab"
        r = s.compare({baked: art("one", guid="id")}, {plain: art("two", guid="id")})
        self.assertEqual((r["moved"], r["uncertain"]), ({}, {baked: [plain]}))

    def test_a_name_two_assets_have_decides_nothing(self):
        old = {OLD: art("one"), "Assets/B/Dart.png": art("three")}
        self.assertEqual(self.only({"Assets/B/Dart.png": art("three"), "Assets/C/Dart.png": art("two")}, old), "uncertain")

    def test_every_asset_is_answered_once(self):
        old = {f"Assets/A/{i}.png": art(str(i), guid=f"g{i}") for i in range(40)}
        new = {f"Assets/{'AB'[i % 2]}/{i}.png": art(str(i // 3), guid=f"g{i}") for i in range(5, 50)}
        r = s.compare(old, new)
        told = [p for k in ("same", "changed", "bundle", "gone") for p in r[k]] + list(r["moved"]) + list(r["uncertain"])
        self.assertEqual(sorted(told), sorted(old))
        self.assertEqual(len({m["to"] for m in r["moved"].values()}), len(r["moved"]))

    def test_the_page_says_what_it_could_not_do(self):
        with tempfile.TemporaryDirectory() as t, patch.object(update_day, "tool", lambda args: [f"ran {Path(args[0]).name}"]):
            for side in ("old", "new"):
                (Path(t) / side / "display_plans").mkdir(parents=True)
                (Path(t) / side / "game_version.json").write_text(json.dumps({"version": side}))
            (Path(t) / "old/display_plans/A.json").write_text(json.dumps({"projectiles": {"x": {"prefab": OLD}}}))
            for side, assets in (("old", {OLD: art("one")}), ("new", {"Assets/B/New.png": art("two")})):
                (Path(t) / f"{side}.json").write_text(json.dumps(assets))
            text = update_day.page(f"{t}/old", f"{t}/new", [f"{t}/old.json", f"{t}/new.json"])
            self.assertIn("# BTD6 old to new", text)
            self.assertIn(f"### Gone (1)\n- **{OLD}**", text)
            self.assertIn("ran update_report.py", text)
            self.assertEqual(text.count("NOT DONE"), 1)  # (the code, without its snapshots)
            self.assertEqual(update_day.page(f"{t}/old", f"{t}/new", None).count("NOT DONE"), 2)


if __name__ == "__main__":
    unittest.main()
