"""The site's Mods gallery (website/build_mods.py): the page is built from the copy of the mod
catalogue's index.json and nothing else, and a catalogue entry can't put markup or a stray link on it.

    python -I tools/tests/test_site_mods_gallery.py
"""
import json
import re
import sys
import unittest
from pathlib import Path

WEBSITE = Path(__file__).resolve().parents[2] / "website"
sys.path.insert(0, str(WEBSITE))
import build_mods  # noqa: E402

GOOD = {"id": "a-mod", "name": "A Mod", "version": "1.0.0", "api_version": 1, "author": "Someone",
        "description": "Does a thing.", "tags": ["utility"],
        "download": "https://github.com/blinkywink/rusttd6-mods/releases/download/a-mod-v1.0.0/a-mod-1.0.0.zip"}


def index(*mods):
    return {"index_version": 1, "mods": list(mods)}


def read(name):
    return json.loads((WEBSITE / name).read_text(encoding="utf-8"))


SOON = {k: v for k, v in GOOD.items() if k != "download"} | {"id": "soon-mod", "name": "Soon Mod", "needs": "1.0"}
CARD = r'<li><a class="modtile".*?</li>'


class ModsGalleryTests(unittest.TestCase):
    def test_the_checked_in_copies_build_a_page_of_just_their_mods(self):
        data, upcoming = read("mods_catalog.json"), read("mods_upcoming.json")
        page = build_mods.build(data, upcoming)
        listed = [m["id"] for m in build_mods.catalogue(data, upcoming)]
        self.assertEqual(sorted(listed), sorted({m["id"] for m in data["mods"] + upcoming["mods"]}))
        tiles = re.findall(r'class="modtile" href="#mod-([^"]+)"', page)
        sheets = re.findall(r'<article class="modsheet" id="mod-([^"]+)"', page)
        self.assertEqual(tiles, listed, "the lists' mods and no others")
        self.assertEqual(tiles, sheets, "every card opens a sheet of its own")

    def test_the_repository_lists_are_the_only_source(self):
        page = build_mods.build(index(GOOD))    # mods/ and tools/mod_examples/ here add nothing
        self.assertEqual(re.findall(r'class="modtile" href="#mod-([^"]+)"', page), ["a-mod"])
        self.assertIn("1 mod for RustTD6.", page)
        self.assertIn(f'href="{GOOD["download"]}"', page)
        self.assertNotIn("practice-start", page)
        self.assertNotIn("versus-lanes", page)

    def test_a_coming_mod_says_so_and_has_no_download(self):
        soon = {**SOON, "download": GOOD["download"]}      # even if the entry names one
        page = build_mods.build(index(GOOD), index(soon))
        sheet = page.split('<article class="modsheet" id="mod-soon-mod"')[1]
        self.assertNotIn('class="modbutton"', sheet)
        self.assertNotIn("/releases/", sheet)
        self.assertIn("Coming with RustTD6 1.0", sheet)
        self.assertIn("/tree/main/mods/soon-mod", sheet)
        cards = re.findall(CARD, page)
        self.assertEqual([("Coming with 1.0" in c) for c in cards], [False, True])
        moved = build_mods.build(index(GOOD, {**soon}), index(soon))     # listed in both: downloadable
        self.assertEqual(moved.count('class="modbutton"'), 2)
        self.assertNotIn("Coming with", moved)

    def test_every_mod_has_a_wide_picture_and_the_listed_ones_a_download(self):
        data, upcoming = read("mods_catalog.json"), read("mods_upcoming.json")
        page = build_mods.build(data, upcoming)
        public = WEBSITE / "public"
        for card in re.findall(CARD, page):   # the first gallery picture, or a drawn card
            self.assertEqual(card.count('class="modthumb"'), 1)
        ready = {m["id"] for m in data["mods"]}
        for sheet in page.split('<article class="modsheet" id="mod-')[1:]:
            ident = sheet.split('"')[0]
            self.assertGreaterEqual(sheet.count('class="modthumb"'), 1)
            self.assertEqual(sheet.count('class="modbutton"'), 1 if ident in ready else 0, ident)
        for kind, side in (("modicon", 512), ("modthumb", 2048)):
            for src in re.findall(rf'<img class="{kind}" src="([^"]+)"', page):
                self.assertTrue(build_mods.png((public / src.lstrip("/")).read_bytes(), side), src)
        self.assertNotIn("http", " ".join(re.findall(r'<img[^>]*>', page)), "pictures come from the site itself")

    def test_the_home_page_has_the_top_mods_of_the_same_copies(self):
        data, upcoming = read("mods_catalog.json"), read("mods_upcoming.json")
        home = (WEBSITE / "public" / "index.html").read_text(encoding="utf-8")
        self.assertEqual(build_mods.home(home, build_mods.top(data, upcoming)), home,
                         "public/index.html is out of date: run website/build_mods.py")
        cards = re.findall(r'class="modtile" href="/mod-gallery/#mod-([^"]+)"', home)
        self.assertEqual(cards, ["army-war", "lasting-brews", "ultimate-crosspathing"])
        self.assertIn('href="/mod-gallery/">All mods', home)

    def test_a_top_mod_taken_out_leaves_its_place_to_the_next(self):
        data, upcoming = read("mods_catalog.json"), read("mods_upcoming.json")
        data["mods"] = [m for m in data["mods"] if m["id"] != "ultimate-crosspathing"]
        block = build_mods.top(data, upcoming)
        self.assertEqual(re.findall(r'#mod-([^"]+)"', block), ["army-war", "lasting-brews", "buff-village"])
        self.assertNotIn("Crosspath", block + build_mods.build(data, upcoming))

    def test_only_a_real_small_png_counts_as_an_icon(self):
        head = b"\x89PNG\r\n\x1a\n" + b"\x00\x00\x00\rIHDR"
        self.assertTrue(build_mods.png(head + (256).to_bytes(4, "big") * 2 + b"x"))
        self.assertFalse(build_mods.png(head + (4096).to_bytes(4, "big") * 2 + b"x"))
        self.assertFalse(build_mods.png(b"<svg onload=x>" + b" " * 40))
        self.assertFalse(build_mods.png(None))
        self.assertTrue(build_mods.png(head + (1920).to_bytes(4, "big") + (1080).to_bytes(4, "big") + b"x", 2048), "a gallery picture")

    def test_a_mod_without_a_gallery_gets_a_drawn_card_with_its_name(self):
        mod = build_mods.catalogue(index({**GOOD, "name": "A <Long> Name For A Mod", "gallery": [{"url": "https://example.com/x.png", "sha256": "0"}]}))[0]
        card = build_mods.thumb(mod)
        self.assertEqual(mod["shots"], [])
        self.assertTrue(card.startswith('<svg class="modthumb" viewBox="0 0 320 180"'))
        self.assertIn("&lt;Long&gt;", card)
        self.assertNotIn("example.com", card)
        self.assertEqual(card.count("<text "), 2)

    def test_catalogue_text_is_escaped(self):
        page = build_mods.build(index({**GOOD, "name": "<script>x</script>", "description": 'a "b" <img src=x>', "author": "<b>"}))
        self.assertNotIn("<script>", page)
        self.assertNotIn("<img src=x", page)
        self.assertNotIn("<b>", page)
        self.assertIn("&lt;script&gt;x&lt;/script&gt;", page)

    def test_entries_that_cannot_be_listed_are_left_out(self):
        bad = [
            {**GOOD, "download": "https://example.com/a.zip"},
            {**GOOD, "download": "https://github.com/blinkywink/rusttd6-mods/releases/download/a\" onclick=\"x.zip"},
            {**GOOD, "download": "javascript:alert(1)"},
            {**GOOD, "id": "Bad Id"},
            {**GOOD, "id": 'x"><b'},
            {**GOOD, "name": ""},
            {**GOOD, "name": "n" * 81},
            "not a mod", None,
        ]
        self.assertEqual(build_mods.catalogue(index(*bad)), [])
        self.assertEqual([m["id"] for m in build_mods.catalogue(index(GOOD, dict(GOOD)))], ["a-mod"], "a repeated id is listed once")

    def test_odd_optional_fields_are_dropped_not_shown(self):
        mod = build_mods.catalogue(index({**GOOD, "tags": ["ok", "<b>", 3], "version": ["1"], "needs": "<b>", "coop": "yes", "description": "x\x00y"}))[0]
        self.assertEqual((mod["tags"], mod["version"], mod["needs"], mod["coop"], mod["description"]), (["ok"], "", None, None, ""))
        odd = build_mods.build(index({**GOOD, "accent": '"><b>', "icon": {"url": "https://example.com/x.png", "sha256": "0"}}))
        self.assertNotIn("example.com", odd)
        self.assertNotIn("<b>", odd)

    def test_something_that_is_not_an_index_is_refused(self):
        for data in ([], {"index_version": 2, "mods": []}, {"index_version": 1, "mods": {}}):
            with self.assertRaises(SystemExit):
                build_mods.build(data)


if __name__ == "__main__":
    unittest.main()
