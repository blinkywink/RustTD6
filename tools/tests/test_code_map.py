import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import code_map

SRC = """/// Moves the bloons.
/// More.
pub fn step(a: u8) {
    // SECTION: first
    if a > 1 {
    }
    // VERIFIED-DECOMP P-TESTRULE: a boss waits.
    fn inner() {
    }
}
pub struct Bloon {
    x: u8,
}
"""


class CodeMap(unittest.TestCase):
    def test_items_have_their_lines_and_comment(self):
        got = [(i[1], i[2], i[3], i[4]) for i in code_map.items(SRC)]
        self.assertEqual(got, [("step", 3, 10, "Moves the bloons."), ("inner", 8, 9, ""), ("Bloon", 11, 13, "")])

    def test_find_names_comments_and_rules(self):
        src = [("a.rs", SRC)]
        self.assertTrue(code_map.find(src, ["bloon"])[0].startswith("a.rs:11-13  struct Bloon"))
        self.assertTrue(code_map.find(src, ["moves", "bloons"])[0].startswith("a.rs:3-10  fn step"))
        self.assertIn("P-TESTRULE in step", code_map.find(src, ["boss"])[0])

    def test_parts_of_a_function(self):
        got = list(code_map.parts([("a.rs", SRC)], "step"))
        self.assertEqual(got[0], "a.rs:3-10  fn step")
        self.assertIn("SECTION: first", got[1])
        self.assertIn("P-TESTRULE", got[2])


if __name__ == "__main__":
    unittest.main()
