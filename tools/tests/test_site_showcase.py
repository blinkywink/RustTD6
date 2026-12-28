"""The front page's pictures (website/build_showcase.py): the checked-in page is what it writes, every picture
and clip is there and small enough, and the footer says whose game it is."""
from pathlib import Path
import sys
import unittest

SITE = Path(__file__).resolve().parents[2] / "website"
sys.path.insert(0, str(SITE))
import build_showcase  # noqa: E402


class Showcase(unittest.TestCase):
    def test_checked_in_page_is_current(self):
        self.assertEqual((SITE / "public" / "index.html").read_text(encoding="utf-8"),
                         build_showcase.build(), "run python website/build_showcase.py and commit the result")

    def test_pictures_and_clip_are_there_and_small(self):
        limits = {}
        for name, _ in build_showcase.SHOTS:
            limits[f"{name}.webp"], limits[f"{name}-small.webp"] = 300, 150
        name = build_showcase.COMPARISON[0]
        limits[f"compare-{name}-btd6.webp"] = limits[f"compare-{name}-rusttd6.webp"] = 200
        clip = build_showcase.CLIP[0]
        if build_showcase.have(f"{clip}.mp4"):
            limits[f"{clip}.mp4"], limits[f"{clip}-poster.webp"] = 4096, 200
        media = Path(build_showcase.MEDIA)
        for file, kb in limits.items():
            self.assertTrue((media / file).is_file(), file)
            self.assertLess((media / file).stat().st_size, kb * 1024, file)
        self.assertEqual({p.name for p in media.iterdir()} - set(limits), set(), "files nothing shows")

    def test_it_says_whose_game_it_is(self):
        page = (SITE / "public" / "index.html").read_text(encoding="utf-8")
        for words in ("Unofficial fan project", "Not affiliated with Ninja Kiwi", "art belongs to them",
                      "your own copy of the game"):
            self.assertIn(words, page)


if __name__ == "__main__":
    unittest.main()
