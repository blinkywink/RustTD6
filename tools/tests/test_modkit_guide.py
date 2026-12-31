"""mods/README.md against the game's own code: its operations, hooks, commands, functions, limits and samples."""
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "mods" / "README.md").read_text(encoding="utf-8")
# (Line breaks and `code` marks don't matter to what it says.)
PLAIN = " ".join(README.replace("`", "").split())
FIELDS = (ROOT / "mods" / "FIELDS.md").read_text(encoding="utf-8")


def rust(path):
    return (ROOT / "renderer" / "src" / path).read_text(encoding="utf-8")


def snake(name):
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()


def fields(text, struct):
    """The `pub` fields of a struct, `r#` and attributes aside."""
    body = re.search(r"pub struct " + struct + r"\s*\{(.*?)\n\}", text, re.S).group(1)
    return re.findall(r"^\s*pub (?:r#)?(\w+):", body, re.M)


def operations():
    """Every content operation of mod_content.rs with its fields."""
    text = rust("mod_content.rs")
    body = re.sub(r"//[^\n]*", "", re.search(r"pub enum Edit\s*\{(.*?)\n\}", text, re.S).group(1))
    body = re.sub(r"#\[(?:[^\[\]]|\[[^\]]*\])*\]", "", body)
    out = {snake(name): re.findall(r"(\w+)\s*:(?!:)", inner) for name, inner in re.findall(r"^\s{4}(\w+)\s*\{(.*?)\},", body, re.S | re.M)}
    shared = {"upgrade_rules": ("mod_rules.rs", "Spec"), "generate_tiers": ("mod_tiers.rs", "Generate"), "squad": ("mod_squads.rs", "SquadSpec"),
              "shop_only": ("mod_squads.rs", "ShopOnly"), "crowd": ("mod_squads.rs", "Crowd"), "world": ("mod_world.rs", "World")}
    for op in re.findall(r"^\s{4}(\w+)\(", body, re.M):
        out[snake(op)] = fields(rust(shared[snake(op)][0]), shared[snake(op)][1])
    return out


class Guide(unittest.TestCase):
    def named(self, name, text=README):
        return re.search(r"(?<![\w-])" + re.escape(name) + r"(?![\w-])", text) is not None

    def test_operations_and_their_fields(self):
        ops = operations()
        self.assertGreaterEqual(len(ops), 25)
        for op, wanted in ops.items():
            with self.subTest(op=op):
                shown = re.search(r"`" + op + r"`(?: / `\w+`)*: (?:\([^)]*\) )?(`\{op[^`]*\}`(?: / `\{op[^`]*\}`)?)", README)
                if op in ("insert", "remove"):
                    shown = re.search(r"`insert` / `remove`: (.*?) add or take", README, re.S)
                if op == "copy_from" or shown is None:
                    self.fail(f"mods/README.md doesn't show the fields of `{op}`")
                missing = [f for f in wanted if not self.named(f, shown.group(1)) and not (op == "remove" and f == "value")]
                self.assertEqual(missing, [], f"`{op}` has fields its line in mods/README.md leaves out")
                extra = [f for f in re.findall(r"[{,](\w+)", shown.group(1)) if f not in ("op", "value", *wanted)]
                self.assertEqual(extra, [], f"mods/README.md gives `{op}` fields the game doesn't have")

    def test_set_roots(self):
        roots = re.search(r'matches!\(root,((?:"\w+"\|?)+)\)', rust("mod_content.rs")).group(1)
        listed = re.search(r"Roots: (.*?)\.\s+A hero", README, re.S).group(1)
        self.assertEqual(sorted(re.findall(r"`(\w+)`", listed)), sorted(re.findall(r'"(\w+)"', roots)))

    def test_hooks(self):
        files = ("game.rs", "mod_runtime.rs", "mod_events.rs", "game/mod_api.rs", "game/mod_event_api.rs", "game/mod_status_api.rs", "mod_input.rs")
        code = "".join(rust(p).split("\n#[cfg(test)]\nmod tests")[0] for p in files)
        sent = set(re.findall(r'mod_event(?:_payload|_player)?\(\s*"(\w+)"', code)) | set(re.findall(r'mod_intercept\(\s*"(\w+)"', code))
        sent |= set(re.findall(r'\("((?:on|before)_\w+)"', code))
        sent = {h for h in sent if h.startswith(("on_", "before_")) and not h.endswith("_")} - {"on_poke"}   # (a game test's own hook)
        self.assertGreaterEqual(len(sent), 30)
        self.assertEqual(sorted(h for h in sent if not self.named(h)), [], "hooks mods/README.md doesn't name")
        table = README.split("Define only the callbacks you need.")[1].split("`on_tower_upgraded` also comes")[0]
        self.assertEqual(sorted(h for h in sent if not self.named(h, table)), [], "hooks the list in \"Actual running code\" leaves out")
        # (Names an author chose, a field of a projectile, the presentation module's hook and a manifest field.)
        others = {"on_click", "on_toggle", "on_contact", "on_frame", "on_new_sandbox"}
        known = sent | others | set(re.findall(r'"((?:on|before)_\w+)"', code))
        self.assertEqual(sorted(set(re.findall(r"\b(?:on|before)_[a-z_]+[a-z]", README)) - known), [], "hooks the game doesn't have")

    def test_commands(self):
        text = rust("mod_commands.rs")
        table = re.search(r"records! \{ Command,.*?\n\}", text, re.S).group(0)
        ops = [snake(n) for n in re.findall(r"^\s{4}\d+ (\w+) \{", table, re.M)]
        self.assertGreaterEqual(len(ops), 25)
        section = README.split("Supported commands:")[1].split("### Custom UI")[0]
        self.assertEqual([op for op in ops if not self.named(op, section)], [], "commands the list in mods/README.md leaves out")
        self.assertEqual([op for op in ops if not self.named(op, FIELDS)], [])
        used = set(re.findall(r'#\{op: ?"(\w+)"', README))
        self.assertEqual(sorted(used - set(ops)), [], "commands the game doesn't have")

    def test_rhai_functions(self):
        names = set()
        for file in ("mod_runtime.rs", "mod_present.rs"):
            names |= set(re.findall(r'register_fn\("([a-z_]+)"', rust(file).replace('"test_host_panic"', "")))
        self.assertGreaterEqual(len(names), 45)
        self.assertEqual(sorted(n for n in names if not self.named(n)), [], "Rhai functions mods/README.md doesn't name")

    def test_entity_patch_fields(self):
        text = rust("mod_entities.rs")
        body = re.search(r"pub struct Fields \{(.*?)\n\}", text, re.S).group(1)
        self.assertEqual([f for f in re.findall(r"pub (\w+):", body) if not self.named(f)], [])

    def test_limits(self):
        """Each number the guide gives, read from the code that enforces it."""
        def code(file, pattern):
            found = re.search(pattern, rust(file) if not file.startswith("/") else (ROOT / file[1:]).read_text(encoding="utf-8"))
            self.assertIsNotNone(found, f"{file}: {pattern}")
            return tuple(v.replace("_", "").removesuffix(".0") for v in found.groups())

        for file, pattern, said in [
            ("modding.rs", r"const MAX_SCRIPTS:usize=(\d+)", "at most {} scripts"),
            ("modding.rs", r"ids\.len\(\) > (\d+)", "name at most {} mods each"),
            ("mod_squads.rs", r"self\.roster\.len\(\) > (\d+)", "roster entry (1 to {})"),
            ("mod_squads.rs", r"\((\d+)\.0\.\.=(\d+)\.0\)\.contains\(&self\.radius\)", "radius ({} to {})"),
            ("mod_squads.rs", r"within\(&self\.top, (\d+)\.0\.\.=(\d+)\.0\)", "top ({} to {}, 100 if left out)"),
            ("mod_squads.rs", r"\(([\d.]+?)\.0\.\.=(\d+)\.0\)\.contains\(&self\.sight\)", "sight ({} to {})"),
            ("mod_squads.rs", r"\(([\d.]+)\.\.=(\d+)\.0\)\.contains\(&e\.reach\)", "reach ({} to {})"),
            ("mod_squads.rs", r"\(([\d.]+)\.\.=([\d.]+?)\)\.contains\(&self\.boss_size\)", "boss_size ({} to {})"),
            ("mod_squads.rs", r"self\.towers\.len\(\) > (\d+)", "only these 1 to {} towers"),
            ("game/world.rs", r"self\.strays > (\d+)", "strays (0 to {}, with 3 lanes or more)"),
            ("mod_runtime.rs", r"const RHAI_CALL_OPS:u64=(\d+)_000", "Each callback has a {},000-operation limit"),
            ("mod_runtime.rs", r"const RHAI_STEP_OPS:u64=(\d+)_000", "Each Rhai script has {},000 operations per step"),
            ("mod_runtime.rs", r"const MAX_DATA:usize=(\d+)", "string is at most {} bytes"),
            ("mod_runtime.rs", r"\*count<=(\d+)&&spacing", "count at most {}, spacing"),
            ("mod_runtime.rs", r"spacing\.is_finite\(\)&&\([\d.]+\.\.=(\d+)\.0\)", "spacing 0 to {} seconds"),
            ("mod_runtime.rs", r"title\.len\(\)<=(\d+)&&body\.len\(\)<=(\d+)", "title at most {} bytes, body {}"),
            ("mod_runtime.rs", r"count\.is_some_and\(\|n\|!\((\d+)\.\.=(\d+)\)", "count {} to {}, speed"),
            ("mod_runtime.rs", r"pub const MAX_PROPS:usize=(\d+)", "3D map props (max {};"),
            ("mod_refs.rs", r"pub const DATA_BYTES: usize = (\d+)", "up to {} bytes per entity per script"),
            ("mod_refs.rs", r"pub const TIMERS: usize = (\d+)", "up to {} names (32 bytes) per entity per script"),
            ("mod_refs.rs", r"const MAX_QUERY: usize = (\d+)", "limit (1-{}), both required"),
            ("mod_refs.rs", r"fields\.len\(\) > (\d+)", "at most {} fields a row"),
            ("mod_status.rs", r"pub const MAX_TYPES: usize = (\d+)", "never take it. At most {} per mod"),
            ("mod_status.rs", r"pub const PER_ENTITY: usize = (\d+)", "4 full ({} of this mod's statuses on the entity)"),
            ("mod_spawn.rs", r"pub const MAX_PER_STEP: u32 = (\d+)", "{} spawns per step"),
            ("mod_spawn.rs", r"pub const MAX_LIVE: usize = (\d+)", "and {} mod-spawned projectiles alive"),
            ("mod_visual.rs", r"pub const MAX_ICONS: usize = (\d+)", "(at most {}, each at most 256 x 256"),
            ("mod_input.rs", r"pub const MAX_CLAIMS: usize = (\d+)", "claim_keys, at most {}"),
            ("mod_present.rs", r"pub const RHAI_OPS: u64 = (\d+)_000", "the budget is {},000 operations a frame"),
            ("mod_present.rs", r"pub const MAX_TEXTS: usize = (\d+)", "this frame: {} texts"),
            ("mod_present.rs", r"pub const MAX_PROP_OPS: usize = (\d+)", "{} prop calls"),
            ("mod_present.rs", r"pub const MAX_EFFECTS: usize = (\d+)", "{} effects and"),
            ("mod_present.rs", r"pub const MAX_CAMERA_CALLS: usize = (\d+)", "{} camera calls a frame"),
            ("mod_shaders.rs", r"pub const MAX_UNIFORMS: usize = (\d+)", "(at most {} vec4s"),
        ]:
            with self.subTest(limit=said):
                self.assertIn(said.format(*code(file, pattern)), PLAIN)

    def test_whose_budget_data_and_timers(self):
        """The Rhai budget, data and timers are each script's own (`Script.fuel`, `Script.owner`)."""
        self.assertIn("struct Script {id:String,owner:std::sync::Arc<str>,api:u32,body:Body,fuel:Fuel", rust("mod_runtime.rs"))
        self.assertIn("Script{owner:d.id.as_str().into(),id:d.id", rust("mod_runtime.rs"))
        for wrong in ("100,000 Rhai operations per step (the script running", "across all scripts", "timers belong to the calling mod", "per entity per mod"):
            self.assertNotIn(wrong, PLAIN)

    def test_api_3_in_co_op(self):
        """If this fails because co-op rooms take api_version 3 now, take that sentence out of the guide."""
        allowed = re.search(r'api_version"\]\.as_u64\(\),Some\(([\d|]+)\)', (ROOT / "coop/src/mods.rs").read_text(encoding="utf-8")).group(1)
        self.assertEqual("3" not in allowed.split("|"), "Co-op rooms take api_version 1 and 2 only" in PLAIN)

    def test_keys(self):
        keys = dict((name, int(code)) for code, name in re.findall(r'\((\d+), "(\w+)"\)', re.search(r"pub const KEYS:.*?\];", rust("mod_input.rs"), re.S).group(0)))
        text = README.split("Keys: a fixed table")[1].split("Others aren't")[0]
        for name, number in keys.items():
            if len(name) > 1 and not re.fullmatch(r"F\d+|Num\d", name):
                self.assertIn(f"`{name}`", text)
        for first, last in (("A", "Z"), ("0", "9"), ("F1", "F12"), ("Num0", "Num9")):
            self.assertRegex(text, rf"`{first}`-`{last}` {keys[first]}-{keys[last]}")

    def test_rhai_samples_do_not_negate_an_unset_value(self):
        """`!this.x` stops a script while `this.x` is unset (Rhai has no `!` for nothing)."""
        for block in re.findall(r"```(?:rhai|javascript)\n(.*?)```", README, re.S):
            self.assertNotRegex(block, r"!\s*this\.")

    def test_python_and_rust_names(self):
        sdk = (ROOT / "tools/modsdk.py").read_text(encoding="utf-8")
        wrong = [f"{o}.{n}" for o, n in set(re.findall(r"\b(mod|tower|dart|quincy|robot|bomb)\.([a-z_]+)\(", README)) if not re.search(rf"def {n}\b", sdk)]
        self.assertEqual(wrong, [], "calls modsdk.py doesn't have")
        guest = "\n".join(p.read_text(encoding="utf-8") for p in sorted((ROOT / "tools/modsdk-rs/src").glob("*.rs")))
        wrong = [f"{m}::{n}" for m, n in set(re.findall(r"\b(entity|status|visual|projectile|frame|present|shader|players|track|input|events|camera|helpers)::([a-z_]+)\b", README))
                 if not re.search(rf"\b(?:fn|mod) {n}\b", guest)]
        self.assertEqual(wrong, [], "calls the Rust SDK doesn't have")

    def test_files_it_points_to(self):
        paths = re.findall(r"`((?:tools|docs|renderer|website)/[\w./-]+)`", README) + re.findall(r"\]\((\.\./[\w./-]+|[\w-]+/mod\.json)\)", README)
        self.assertGreaterEqual(len(paths), 20)
        self.assertEqual([p for p in paths if not (ROOT / "mods" / p if p.startswith("..") or p.endswith("/mod.json") and "/" not in p[:-9] else ROOT / p).exists()], [])


if __name__ == "__main__":
    unittest.main()
