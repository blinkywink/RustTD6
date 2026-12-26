import ast, json, os, pathlib, tempfile, unittest

SOURCE = pathlib.Path(__file__).resolve().parents[1] / "assets" / "export_particles.py"


class WriteEffectJson(unittest.TestCase):
    def test_takes_a_path_or_a_string(self):
        # (The module reads the player's data on import: take only the function.)
        tree = ast.parse(SOURCE.read_text(encoding="utf-8"))
        tree.body = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == "write_effect_json"]
        scope = {"os": os, "json": json, "_dumps_with_shared_samples": json.dumps}
        exec(compile(tree, str(SOURCE), "exec"), scope)
        with tempfile.TemporaryDirectory() as folder:
            for target in (pathlib.Path(folder) / "a.json", os.path.join(folder, "b.json")):
                scope["write_effect_json"]({"nodes": []}, target)
                self.assertEqual(json.loads(pathlib.Path(target).read_text()), {"nodes": []})


if __name__ == "__main__":
    unittest.main()
