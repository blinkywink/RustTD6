"""catalogue.py: one line per content, its status, what check reports, and a verified backup copy."""
import sys
import gzip
import importlib.util
import io
import os
import tarfile
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

spec = importlib.util.spec_from_file_location("catalogue", Path(__file__).resolve().parents[1] / "rec/catalogue.py")
cat = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cat)


def rec(name, address, seed=True, body="x"):
    head = "# SimRecorder %s map=Tutorial difficulty=Hard round=40 mode=Clicks\n" % name
    return (head + ("# seed 7\n" if seed else "") + "REU r 0 2 0 @ %s\n%s\n" % (address, body)).encode()


class Catalogue(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        home = os.path.realpath(self.temp.name)
        self.home = Path(home)
        dumps = os.path.join(home, "rrbtd6-regress/research/dumps")
        cat.HOME, cat.DUMPS, cat.ROOT = home, dumps, os.path.join(dumps, "recordings")
        cat.OLD = os.path.join(home, "rrbtd6-old-recordings")
        for name in ("CATALOGUE", "CACHE", "BACKED", "NOTES"):
            setattr(cat, name, os.path.join(dumps, os.path.basename(getattr(cat, name))))
        cat.RESULTS = os.path.join(home, "results.tsv")
        cat.EXAM_SCENARIOS = os.path.join(home, "rrbtd6-*/tools/mod/scenarios/exam")
        cat.STRAY_ROOTS = [home]
        cat.replay_running = lambda: False

    def tearDown(self):
        self.temp.cleanup()

    def put(self, path, data):
        p = self.home / path
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_bytes(data)
        return p

    def test_statuses_check_number_and_backup(self):
        top = "rrbtd6-regress/research/dumps/recordings/"
        self.put(top + "pending/_canary581/old581.rec", rec("old581", "0x1810000a1"))
        self.put(top + "pending/_canary582/new582.rec", rec("new582", "0x1810000b2"))
        good = rec("good", "0x1810000b2", body="good")
        self.put(top + "good.rec", gzip.compress(good))
        self.put("rrbtd6-regress-x/copy/good.rec", good)                  # the same content, unpacked: a stray copy
        self.put(top + "noseed.rec", rec("noseed", "0x1810000b2", seed=False))
        self.put(top + "pending/set1/twice.rec", rec("twice", "0x1810000b2", body="one"))
        self.put(top + "pending/set2/twice.rec", rec("twice", "0x1810000b2", body="two"))
        self.put("rrbtd6-old-recordings/1226/gone.rec", rec("gone", "0x1810000a1", body="gone"))
        self.put("rrbtd6-x/tools/mod/scenarios/exam/exam_a/secret.json", b"{}")
        self.put(top + "pending/papers/secret.rec", rec("secret", "0x1810000b2", body="secret"))
        self.put("results.tsv", b"good.rec\tabc\t173\tMATCH good\t5\n")
        rows, extra = cat.build_rows()
        cat.write(rows, extra)
        by = {r["name"] + ":" + r["sets"]: r for r in rows}
        self.assertEqual(by["good.rec:top"]["status"], "valid")
        self.assertEqual(by["good.rec:top"]["copies"], "1")
        self.assertEqual(by["good.rec:top"]["result"], "MATCH good")
        self.assertEqual(by["noseed.rec:top"]["reason"], "no seed")
        self.assertEqual(by["old581.rec:_canary581"]["reason"], "version 58.1")
        self.assertEqual(by["gone.rec:"]["status"], "old")
        self.assertEqual(extra["exam"], 1)
        self.assertNotIn("secret", Path(cat.CATALOGUE).read_text())
        self.assertEqual(extra["clash"], ["twice.rec"])
        found = dict(cat.problems(rows, extra))
        self.assertEqual(len(found["valid, never replayed"]), 3)          # new582 and the two "twice"
        self.assertEqual(len(found["without a backup"]), len(rows))
        self.assertRegex(cat.number(rows), r"^build abc, valid scenarios \d \(\d second recordings not counted\): replayed 1 \(match 1, differ 0\)")
        one = {"scenario": "s", "seed": "1", "map": "m", "mode": "x", "difficulty": "d", "status": "valid"}
        again = [dict(one, name="s.rec", path="r/s.rec", date="1", _builds={"abc": "MATCH"}),
                 dict(one, name="y.rec", path="r/strays/y.rec", date="2", _builds={"abc": "DIFF"})]
        self.assertEqual(cat.number(again), "build abc, valid scenarios 1 (1 second recordings not counted): replayed 1 (match 1, differ 0), not replayed 0")

        stream = io.BytesIO()
        old_in, old_out = cat.sys.stdin, cat.sys.stdout
        cat.sys.stdin = io.StringIO("\n".join(r["sha"] for r in rows))
        cat.sys.stdout = type("Out", (), {"buffer": stream})()
        try:
            cat.pack()
        finally:
            cat.sys.stdin, cat.sys.stdout = old_in, old_out
        stream.seek(0)
        with redirect_stdout(io.StringIO()):
            copied = cat.receive(stream, str(self.home / "backup"))
        self.assertEqual(sorted(copied), sorted(r["sha"] for r in rows))
        self.assertEqual(len(list((self.home / "backup/exam").rglob("*.rec"))), 1)

        with tarfile.open(self.home / "backup/old.tar.gz", "w:gz") as tar:
            for name, data in (("./good.rec", gzip.compress(good)), ("./exam_a/secret.rec", b"unread")):
                member = tarfile.TarInfo(name)
                member.size = len(data)
                tar.addfile(member, io.BytesIO(data))
        self.assertEqual(cat.tar_shas((str(self.home / "backup/old.tar.gz"), set()))[1], [by["good.rec:top"]["sha"]])
        self.assertEqual(cat.backup_order()[-1], by["gone.rec:"]["sha"])

    def test_tidy_renames_copies_links_and_undoes(self):
        top = "rrbtd6-regress/research/dumps/recordings/"
        self.put(top + "pending/_canary581/o.rec", rec("o", "0x1810000a1"))
        self.put(top + "pending/_canary582/n.rec", rec("n", "0x1810000b2"))
        a = self.put(top + "pending/set1/twice.rec", rec("twice", "0x1810000b2", body="one"))
        b = self.put(top + "pending/set2/twice.rec", rec("twice", "0x1810000b2", body="two"))
        os.utime(a, (1e9, 1e9))
        self.put("rrbtd6-regress-x/tmp/ace_stray.rec", rec("ace", "0x1810000b2", body="stray"))
        self.put("results.tsv", b"pending/set1/twice.rec\tabc\t173\tDIFF one\t5\n")
        try:
            os.symlink(a, self.home / (top + "pending/set2/link.rec"))
        except OSError:
            self.skipTest("no links here")
        with redirect_stdout(io.StringIO()) as out:
            cat.tidy(False)
            self.assertTrue(a.exists())
            cat.tidy(True)
        rows, extra = cat.build_rows()
        self.assertEqual(extra["clash"], [])
        self.assertFalse(a.exists())
        renamed = next(a.parent.glob("twice__582_*.rec"))
        self.assertEqual((self.home / (top + "pending/set2/link.rec")).resolve(), renamed.resolve())
        self.assertEqual(b.read_bytes(), rec("twice", "0x1810000b2", body="two"))
        by = {r["name"]: r for r in rows}
        self.assertEqual(by[renamed.name]["result"], "DIFF one")
        self.assertEqual(by["ace_stray.rec"]["status"], "valid")
        self.assertEqual(by["ace_stray.rec"]["sets"], "cat_tower_ace")
        undo_list = out.getvalue().split("undo list ")[1].strip()
        with redirect_stdout(io.StringIO()):
            cat.undo(undo_list)
        self.assertTrue(a.exists())
        self.assertIn("pending/set1/twice.rec", Path(cat.RESULTS).read_text())
        self.assertFalse(list(self.home.rglob("twice__*")))



if __name__ == "__main__":
    unittest.main()
