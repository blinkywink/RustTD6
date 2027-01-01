"""Setup's step scheduling (extract_all.run_steps / only_run / forget_missing_outputs) without the
game: every step is a stand-in that records that it ran. Covers a first install, a run with
nothing to do, a step version raised, an update interrupted partway and run again, --only runs
and their stale inputs (STEP_INPUTS), the final steps re-run after an earlier one (POST_STEPS,
then dedupe and pack_storage), a changed container index, missing step outputs, packed files,
checkpoint writes on a full disk, and install folders with spaces, non-ASCII letters and mixed
case. Runs on Windows, macOS and Linux in CI (the tools job)."""
from contextlib import redirect_stdout
import errno
import importlib.util
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS / "assets"))
sys.path.insert(0, str(TOOLS))
spec = importlib.util.spec_from_file_location("extract_all", TOOLS / "extract_all.py")
driver = importlib.util.module_from_spec(spec)
spec.loader.exec_module(driver)

NAMES = [s.__name__ for s in driver.STEPS]
FP = "build-2"


class Progress:
    def __init__(self):
        self.skipped, self.done, self.started = [], [], []

    def complete(self, name, skipped=False):
        (self.skipped if skipped else self.done).append(name)

    def start(self, name):
        self.started.append(name)


class Context:
    """The parts of extract_all.Ctx the scheduler uses; tools it would run are recorded."""

    def __init__(self, out):
        self.out = self.root = Path(out)
        self.out.mkdir(parents=True, exist_ok=True)
        self.progress = Progress()
        self.note_time = lambda **line: None
        self.calls = []

    def py(self, *args, **kwargs):
        self.calls.append(" ".join(map(str, args)))


class Setup:
    """A stand-in install: its checkpoint files, steps that record their runs (and can fail)."""

    def __init__(self, out):
        self.c = Context(out)
        self.ran = []
        self.fail = None
        self.on_run = {}
        self.state_file = self.c.out / ".extract_state.json"
        self.stamps_path = self.c.out / ".extract_stamps.json"
        self.steps = [self.stand_in(n) for n in NAMES]

    def stand_in(self, name):
        def step(c):
            if name == self.fail:
                raise RuntimeError(f"{name} failed")
            self.ran.append(name)
            if name in self.on_run:
                self.on_run[name](c)
        step.__name__ = name
        return step

    def state(self):
        try:
            return json.loads(self.state_file.read_text(encoding="utf-8"))
        except FileNotFoundError:
            return {"fingerprint": FP, "done": {}}

    def stamps(self):
        return driver.load_history(self.stamps_path)

    def run(self, only=None, fp=FP):
        """One setup run, as main() does it: the checkpoint read, missing outputs forgotten, the
        --only set worked out, the steps run. Returns the steps that ran."""
        self.ran = []
        self.c.progress = Progress()
        state = driver.load_state(self.state_file, fp)
        driver.forget_missing_outputs(self.c, state)
        stamps = self.stamps()
        run = driver.only_run(only, stamps, fp, NAMES)
        with redirect_stdout(io.StringIO()):
            driver.run_steps(self.c, self.steps, state, self.state_file, stamps, self.stamps_path, fp, only, run)
        return self.ran


def quiet():
    """The clean-ups and tools steps call on real installs: no-ops here (they'd look for exports)."""
    names = [n for n in dir(driver) if n.startswith("drop_")]
    patches = [patch.object(driver, n, lambda c: None) for n in names]
    patches.append(patch.object(driver, "has_packed", lambda c: False))
    patches.append(patch.object(driver, "check_outputs", lambda c, name: None))
    patches.append(patch.object(driver, "build_id", lambda c: "b"))
    return patches


class StepTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        for p in quiet():
            p.start()
            self.addCleanup(p.stop)
        self.setup = Setup(Path(self.tmp.name) / "local_extracted")
        # The outputs later steps read (forget_missing_outputs) exist, as a real install's do.
        for outputs in driver.STEP_OUTPUTS.values():
            for o in outputs:
                f = self.setup.c.out / o
                f.parent.mkdir(parents=True, exist_ok=True)
                f.write_text(json.dumps({"projectiles": [1]}), encoding="utf-8")

    def install(self):
        self.assertEqual(self.setup.run(), NAMES)

    def test_a_first_install_runs_every_step_once_in_order_and_checkpoints_each(self):
        self.install()
        state = self.setup.state()
        self.assertEqual(state["done"], {n: driver.STEP_VERSIONS[n] for n in NAMES})
        self.assertEqual(self.setup.stamps(), {n: FP for n in NAMES})
        self.assertFalse(list(self.setup.c.out.glob("*.pending")), "no checkpoint left half written")

    def test_a_file_made_again_goes_through_every_later_step_that_writes_it(self):
        def write(c, name="models/projectiles/shared.json"):
            write.n += 1
            (c.out / name).write_text(str(write.n) * write.n, encoding="utf-8")
        write.n = 0
        for step in ("pending_models", "hero_skins"):
            self.setup.on_run[step] = write
        self.setup.on_run["anim_states"] = lambda c: write(c, "models/projectiles/own.json")
        self.install()
        self.assertFalse((self.setup.c.out / driver.install_check.RUNNING).exists())
        state = self.setup.state()
        del state["done"]["pending_models"]
        self.setup.state_file.write_text(json.dumps(state), encoding="utf-8")
        ran = [n for n in self.setup.run() if n not in driver.POST_STEPS and n != "dedupe"]
        self.assertEqual(ran, ["pending_models", "hero_skins"])
        # Cut short, the step's name stays for the next start.
        state = self.setup.state()
        del state["done"]["pending_models"]
        self.setup.state_file.write_text(json.dumps(state), encoding="utf-8")
        self.setup.fail = "pending_models"
        with self.assertRaises(RuntimeError):
            self.setup.run()
        self.assertEqual((self.setup.c.out / driver.install_check.RUNNING).read_text(), "pending_models")

    def test_a_newer_btd6_never_stops_setup_at_a_step_it_can_do_without(self):
        import data_pack
        laid = []
        with patch.object(data_pack, "ensure_pack", lambda out: "pack"), patch.object(data_pack, "lay", lambda pack, out: laid.append(pack)), \
                patch.object(driver.traceback, "print_exc", lambda: None):
            def fails(name, error, newer="58.9"):
                """Runs a first install whose step `name` ends with `error`: the steps that ran, or None when setup stopped."""
                for f in (self.setup.state_file, self.setup.stamps_path):
                    f.unlink(missing_ok=True)
                failing = {"on": True}

                def step(c):
                    if failing["on"]:
                        raise error
                    self.setup.ran.append(name)
                step.__name__ = name
                steps, self.setup.steps = self.setup.steps, [step if s.__name__ == name else s for s in self.setup.steps]
                try:
                    with patch.dict(os.environ, {"RRBTD6_NEWER_BTD6": newer}):
                        try:
                            ran = self.setup.run()
                        except Exception:
                            return None
                        self.assertNotIn(name, self.setup.state()["done"])  # tried again at the next update
                        failing["on"] = False
                        self.assertIn(name, self.setup.run())
                        return ran
                finally:
                    self.setup.steps = steps
            for name in NAMES:
                expected = None if name in driver.ESSENTIAL else [n for n in NAMES if n != name]
                self.assertEqual(fails(name, KeyError("newField")), expected, name)
            self.assertEqual(len(laid), len(NAMES) - len(driver.ESSENTIAL))  # the pack's data stands in each time
            stopped = subprocess.CalledProcessError(1, "export")
            stopped.cause = "AssertionError: several tag filters"
            self.assertIsNotNone(fails("game_data", stopped))
            # The BTD6 we know: a real failure, said. So is anything that isn't the game's content.
            self.assertIsNone(fails("game_data", KeyError("newField"), newer=""))
            for cause in ("MemoryError", "OSError: [Errno 28] No space left on device", "PermissionError: [WinError 5] x"):
                stopped.cause = cause
                self.assertIsNone(fails("game_data", stopped), cause)

    def test_a_second_run_with_nothing_new_runs_nothing(self):
        self.install()
        self.assertEqual(self.setup.run(), [])
        self.assertEqual(self.setup.c.progress.skipped, NAMES)

    def test_a_raised_step_version_runs_that_step_and_the_final_steps_after_it(self):
        self.install()
        with patch.dict(driver.STEP_VERSIONS, {"particles": driver.STEP_VERSIONS["particles"] + 1}):
            ran = self.setup.run()
        later_post = [n for n in driver.POST_STEPS if NAMES.index(n) > NAMES.index("particles")]
        self.assertEqual(ran, [n for n in NAMES if n == "particles" or n in later_post or n in ("dedupe", "pack_storage")])
        self.assertNotIn("game_data", ran, "earlier and unrelated steps aren't run again")

    def test_a_raised_final_step_version_runs_it_then_dedupe_and_packing(self):
        self.install()
        with patch.dict(driver.STEP_VERSIONS, {"finish": driver.STEP_VERSIONS["finish"] + 1}):
            ran = self.setup.run()
        self.assertEqual(ran, ["finish", "dedupe", "pack_storage"])

    def test_an_update_interrupted_partway_runs_the_rest_and_the_final_steps_next_time(self):
        self.install()
        bumped = {"tower_models": driver.STEP_VERSIONS["tower_models"] + 1, "audio": driver.STEP_VERSIONS["audio"] + 1}
        with patch.dict(driver.STEP_VERSIONS, bumped):
            self.setup.fail = "audio"
            with self.assertRaises(RuntimeError):
                self.setup.run()
            self.assertEqual(self.setup.ran, ["tower_models"], "stopped at the failing step")
            done = self.setup.state()["done"]
            self.assertEqual(done["tower_models"], bumped["tower_models"], "the finished step is checkpointed")
            for n in driver.POST_STEPS:
                if n not in ("pack_storage", "hosted_data"):
                    self.assertNotIn(n, done, f"{n} is due again even though the run stopped")
            self.setup.fail = None
            ran = self.setup.run()
        self.assertEqual(ran[0], "audio")
        self.assertNotIn("tower_models", ran)
        for n in ("builtin_ui_sprites", "finish", "gpu_assets", "dedupe", "pack_storage"):
            self.assertIn(n, ran)

    def test_a_game_update_runs_everything_again(self):
        self.install()
        self.assertEqual(self.setup.run(fp="build-3"), NAMES)
        self.assertEqual(set(self.setup.stamps().values()), {"build-3"})

    def test_only_runs_just_that_step_and_leaves_the_final_steps_alone(self):
        self.install()
        self.assertEqual(self.setup.run(only=["particles"]), ["particles"])
        # (Its exporter wrote over files that were hard links: split first, linked again by the
        # next full run's dedupe; nothing else is due.)
        self.assertTrue(any("link_duplicates.py --split" in c for c in self.setup.c.calls))
        self.assertEqual(self.setup.run(), ["dedupe"])

    def test_only_runs_inputs_from_another_build_first(self):
        self.install()
        stamps = self.setup.stamps()
        stamps["catalogs"] = "build-1"
        del stamps["sim_model"]
        self.setup.stamps_path.write_text(json.dumps(stamps), encoding="utf-8")
        ran = self.setup.run(only=["game_data"])
        self.assertEqual(ran, ["sim_model", "catalogs", "game_data"], "stale and unknown inputs, in step order, then the step")
        self.assertEqual(self.setup.stamps()["catalogs"], FP)
        self.assertEqual(self.setup.run(only=["game_data"]), ["game_data"], "inputs now from this build")

    def test_only_with_an_unknown_step_stops_and_lists_the_steps(self):
        with self.assertRaises(SystemExit) as stop:
            self.setup.run(only=["nope"])
        self.assertIn("unknown step nope", str(stop.exception.code))
        self.assertIn("game_data", str(stop.exception.code))
        self.assertEqual(self.setup.ran, [])

    def test_a_changed_container_index_runs_every_later_step_again(self):
        index = self.setup.c.out / "all_container_paths.json"
        self.setup.on_run["container_index"] = lambda c: index.write_text(json.dumps({"a": "bundle1"}), encoding="utf-8")
        self.install()
        self.setup.on_run["container_index"] = lambda c: index.write_text(json.dumps({"moved": "bundle"}), encoding="utf-8")
        with patch.dict(driver.STEP_VERSIONS, {"container_index": driver.STEP_VERSIONS["container_index"] + 1}):
            ran = self.setup.run()
        self.assertEqual(ran, NAMES[NAMES.index("container_index"):])
        # The same index again: only the final steps after it are due, as after any step.
        with patch.dict(driver.STEP_VERSIONS, {"container_index": driver.STEP_VERSIONS["container_index"] + 2}):
            ran = self.setup.run()
        self.assertEqual(ran, ["container_index", *[n for n in NAMES if n in driver.POST_STEPS or n == "dedupe"]])

    def test_a_step_whose_outputs_went_missing_is_prepared_again(self):
        self.install()
        (self.setup.c.out / "catalog_guids.json").unlink()
        ran = self.setup.run()
        self.assertEqual(ran[0], "catalogs")
        empty_plan = self.setup.c.out / "display_plans/Powers.json"
        empty_plan.write_text(json.dumps({"projectiles": []}), encoding="utf-8")
        self.assertIn("bloon_models", self.setup.run(), "an empty display plan counts as missing")

    def test_packed_files_are_unpacked_before_a_step_and_packed_again_after(self):
        self.install()
        with patch.object(driver, "has_packed", lambda c: True), \
                patch.dict(driver.STEP_VERSIONS, {"audio": driver.STEP_VERSIONS["audio"] + 1}):
            ran = self.setup.run()
        self.assertTrue(any("pack_storage.py --unpack" in call for call in self.setup.c.calls), self.setup.c.calls)
        self.assertEqual(ran[-3:], ["dedupe", "pack_storage", "hosted_data"])

    def test_linked_duplicates_are_split_once_before_the_first_exporter(self):
        self.install()
        with patch.dict(driver.STEP_VERSIONS, {"audio": driver.STEP_VERSIONS["audio"] + 1, "home": driver.STEP_VERSIONS["home"] + 1}):
            self.setup.run()
        splits = [c for c in self.setup.c.calls if "link_duplicates.py --split" in c]
        self.assertEqual(len(splits), 1, self.setup.c.calls)

    def test_a_full_disk_while_checkpointing_keeps_the_last_good_checkpoint(self):
        self.install()
        before = self.setup.state_file.read_text(encoding="utf-8")

        def full(*args, **kwargs):
            raise OSError(errno.ENOSPC, "No space left on device")
        real_open = Path.open

        def open_full(path, mode="r", *args, **kwargs):
            if path.name.endswith(".pending") and "w" in mode:
                stream = real_open(path, mode, *args, **kwargs)
                stream.write = full
                return stream
            return real_open(path, mode, *args, **kwargs)
        with patch.dict(driver.STEP_VERSIONS, {"audio": driver.STEP_VERSIONS["audio"] + 1}), patch.object(Path, "open", open_full):
            with self.assertRaises(OSError) as e:
                self.setup.run()
        self.assertEqual(e.exception.errno, errno.ENOSPC)
        self.assertEqual(self.setup.state_file.read_text(encoding="utf-8"), before, "the previous checkpoint is intact")
        self.assertFalse(list(self.setup.c.out.glob("*.pending")), "no half-written checkpoint left behind")
        # With room again, the run picks up where it was.
        with patch.dict(driver.STEP_VERSIONS, {"audio": driver.STEP_VERSIONS["audio"] + 1}):
            self.assertIn("audio", self.setup.run())


class FolderTests(unittest.TestCase):
    """The same scheduling in install folders players have: spaces, non-ASCII letters, mixed case."""

    def test_install_folders_with_spaces_unicode_and_mixed_case(self):
        for p in quiet():
            p.start()
            self.addCleanup(p.stop)
        for name in ("Program Files (x86)/Rust TD6", "Jöhn Smïth/Ëxtra 游戏", "MiXeD Case/RustTD6"):
            with self.subTest(name=name), tempfile.TemporaryDirectory() as tmp:
                setup = Setup(Path(tmp) / name / "local_extracted")
                for outputs in driver.STEP_OUTPUTS.values():
                    for o in outputs:
                        f = setup.c.out / o
                        f.parent.mkdir(parents=True, exist_ok=True)
                        f.write_text(json.dumps({"projectiles": [1]}), encoding="utf-8")
                self.assertEqual(setup.run(), NAMES)
                self.assertEqual(setup.run(), [])
                # Case-insensitive file systems (Windows, macOS): the checkpoint read through
                # another spelling of the folder is the same checkpoint.
                other = Path(str(setup.c.out).swapcase())
                if other.exists() and os.path.samefile(other, setup.c.out):
                    self.assertEqual(driver.load_state(other / ".extract_state.json", FP)["done"], setup.state()["done"])


class UpdateCleanUpTests(unittest.TestCase):
    """Clean-ups an update needs where an exporter skips what is already there."""

    def test_maps_without_point_ids_and_the_old_beam_are_exported_again(self):
        with tempfile.TemporaryDirectory() as tmp:
            c = type("C", (), {"out": Path(tmp)})()
            for key, path in (("old", {"points": [[0, 0]]}), ("new", {"points": [[0, 0]], "has_id": [True]})):
                (c.out / "maps" / key).mkdir(parents=True)
                (c.out / "maps" / key / "map.json").write_text(json.dumps({"paths": [path]}), encoding="utf-8")
            beam = c.out / "models/projectiles/RayOfDoomBeam"
            beam.mkdir(parents=True)
            (beam / ".export_complete").write_text("x", encoding="utf-8")
            driver.drop_maps_without_point_ids(c)
            driver.drop_ray_of_doom_beam(c)
            self.assertFalse((c.out / "maps/old/map.json").exists())
            self.assertTrue((c.out / "maps/new/map.json").exists())
            self.assertFalse((beam / ".export_complete").exists())


class StaleDataTests(unittest.TestCase):
    """An update must not keep the old version's files: exporters skip what exists."""

    class Ctx:
        def __init__(self, root):
            self.root, self.out = root, root / "local_extracted"

    def install(self, root, versions):
        out = root / "local_extracted"
        for rel in ("effects/Pop/effect.json", "models/extra/Gone/meta.json", "assets_version.json",
                    "settings.json", "tower-xp.json", "saved-games/Cubism.json"):
            path = out / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("old")
        (out / ".extract_state.json").write_text(json.dumps({"fingerprint": FP, "done": versions}))
        return out

    def clean(self, root):
        with redirect_stdout(io.StringIO()):
            return driver.start_clean(self.Ctx(root), root / "local_extracted/.extract_state.json", FP)

    def test_a_raised_step_version_rewrites_files_that_exist_and_drops_the_gone_ones(self):
        with tempfile.TemporaryDirectory() as t:
            root = Path(t)
            out = self.install(root, dict(driver.STEP_VERSIONS, pending_models=driver.STEP_VERSIONS["pending_models"] - 1))
            self.assertTrue(self.clean(root))

            def pending_models():  # like the exporters: a file that exists is kept
                path = out / "effects/Pop/effect.json"
                if not path.exists():
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_text("new")

            pending_models()
            self.assertEqual((out / "effects/Pop/effect.json").read_text(), "new")
            self.assertFalse((out / "models/extra/Gone/meta.json").exists())
            self.assertFalse((out / "assets_version.json").exists())
            for kept in ("settings.json", "tower-xp.json", "saved-games/Cubism.json"):
                self.assertEqual((out / kept).read_text(), "old", kept)

    def test_every_step_is_covered_and_current_data_or_a_checkout_is_left(self):
        for step in NAMES:
            with tempfile.TemporaryDirectory() as t:
                self.install(Path(t), dict(driver.STEP_VERSIONS, **{step: 0}))
                # (A new data pack is laid over the install; only the exporters' versions start over.)
                self.assertEqual(self.clean(Path(t)), step != "hosted_data", step)
        with tempfile.TemporaryDirectory() as t:
            # An interrupted setup of this version resumes.
            self.install(Path(t), {NAMES[0]: driver.STEP_VERSIONS[NAMES[0]]})
            self.assertFalse(self.clean(Path(t)))
        with tempfile.TemporaryDirectory() as t:
            out = self.install(Path(t), dict(driver.STEP_VERSIONS, particles=0))
            (Path(t) / "Cargo.toml").write_text("")
            self.assertFalse(self.clean(Path(t)))
            self.assertTrue((out / "effects/Pop/effect.json").exists())

    def test_an_update_of_data_nobody_knows_the_version_of_starts_over(self):
        for text in (None, "{broken", "[]", '{"fingerprint": "x"}', '{"done": {}}'):
            for folder, starts_over in (("payload", True), ("RustTD6", False)):
                with tempfile.TemporaryDirectory() as t:
                    out = self.install(Path(t) / folder, {})
                    state = out / ".extract_state.json"
                    state.unlink() if text is None else state.write_text(text)
                    self.assertEqual(self.clean(Path(t) / folder), starts_over, (text, folder))
                    self.assertEqual((out / "effects/Pop/effect.json").exists(), not starts_over)
                    self.assertEqual((out / "settings.json").read_text(), "old")

    def test_a_new_pack_with_other_display_plans_makes_the_models_again(self):
        import data_pack
        old, new = "a" * 64, "b" * 64
        plan = {"projectiles": {"Bomb": {"prefab": "Cluster.prefab", "bundle": "ours"}}}
        other = {"projectiles": {"Bomb": {"prefab": "Smaller.prefab", "bundle": "ours"}}}

        def run(pack_plan, applied=old, done=old, on_disk=plan, pack="pack"):
            with tempfile.TemporaryDirectory() as t:
                versions = dict(driver.STEP_VERSIONS)
                versions.pop("hosted_data")
                if done:
                    versions["hosted_data"] = data_pack.pack_number(done)
                out = self.install(Path(t), versions)
                (out / "display_plans").mkdir()
                (out / "display_plans/base.json").write_text(json.dumps(on_disk))
                (out / "display_plans/_catalog.json").write_text("{}")  # (in every pack since 8d0bf72a8)
                if applied:
                    (out / data_pack.STATE).write_text(json.dumps({"sha256": applied}))
                config = Path(t) / "hosted_data.json"
                config.write_text(json.dumps({"sha256": new}))
                files = {"display_plans/base.json": json.dumps(pack_plan).encode(), "display_plans/_catalog.json": b"{}"}
                with patch.object(data_pack, "CONFIG", config), patch.object(data_pack, "ensure_pack", lambda root: pack), \
                        patch.object(data_pack, "members", lambda pack, prefix: files):
                    again = self.clean(Path(t))
                self.assertNotEqual(again, (out / "effects/Pop/effect.json").exists())
                self.assertEqual((out / "settings.json").read_text(), "old")
                return again
        self.assertTrue(run(other))
        self.assertTrue(run(other, applied=None), "an update's staged copy")
        self.assertTrue(run(other, done=None), "stopped while a step ran again")
        elsewhere = {"projectiles": {"Bomb": {"prefab": "Cluster.prefab", "bundle": "theirs"}}}
        self.assertFalse(run(elsewhere), "only the bundle differs: the data is laid")
        self.assertFalse(run(other, applied=new, done=None), "the same pack")
        self.assertFalse(run(other, applied=None, done=None), "a first setup that was stopped")
        self.assertFalse(run(other, pack=None), "no download")

    def test_a_staged_update_takes_the_players_files_from_the_install(self):
        with tempfile.TemporaryDirectory() as t:
            install = Path(t) / "RustTD6"
            old = self.install(install, {})
            (old / "coop-rejoin.json").write_text("old")
            payload = install / "update/payload"
            (payload / "local_extracted").mkdir(parents=True)
            driver.carry_player_files(self.Ctx(payload))
            new = payload / "local_extracted"
            for kept in ("settings.json", "tower-xp.json", "saved-games/Cubism.json"):
                self.assertEqual((new / kept).read_text(), "old", kept)
            self.assertFalse((new / "effects").exists())
            self.assertFalse((new / "coop-rejoin.json").exists())


if __name__ == "__main__":
    unittest.main()
