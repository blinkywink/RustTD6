"""shared_export.py's plan, apply and restore on made-up folders (no game needed).

    python -I tools/tests/test_shared_export.py
"""
import argparse
import os
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import shared_export as x  # noqa: E402


def write(root, files):
    for name, text in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")


def tree(root):
    return {p.relative_to(root).as_posix(): p.read_text(encoding="utf-8") for p in root.rglob("*") if p.is_file()}


with tempfile.TemporaryDirectory() as d:
    d = Path(d)
    shared, fresh = d / "shared", d / "fresh"
    write(fresh, {"models/A/meta.json": "new", "models/A/anim_q.bin": "n", "effects/E/effect.json": "same",
                  "game/game.json": "new", "cab_index.json": "c", "maps/m/map.json": "m"})
    before = {"models/A/meta.json": "old", "models/A/anim.bin": "o", "models/mine/meta.json": "keep",
              "effects/E/effect.json": "same", "game/game.json": "old", "game/game_rf.json": "research",
              "saved-games/s.json": "save", "settings.json": "set", "notes.txt": "n"}
    write(shared, before)
    os.link(shared / "game/game.json", d / "linked.json")
    new, old, added, changed, leftover, kept = x.plan(shared, fresh, ("models", "effects", "game", "maps"), ("cab_index.json",))
    assert added == ["cab_index.json", "maps/m/map.json", "models/A/anim_q.bin"], added
    assert changed == ["game/game.json", "models/A/meta.json"], changed
    assert leftover == ["models/A/anim.bin"] and kept == 2, (leftover, kept)
    args = argparse.Namespace(backups=str(d / "backups"))
    x.apply(args, shared, fresh, new, old, added, changed, leftover)
    after = tree(shared)
    assert after["game/game.json"] == "new" and after["models/A/anim_q.bin"] == "n" and "models/A/anim.bin" not in after
    for name in ("models/mine/meta.json", "game/game_rf.json", "saved-games/s.json", "settings.json", "notes.txt"):
        assert after[name] == before[name], name
    assert (d / "linked.json").read_text() == "old", "a hard link's other name was written through"
    x.restore(next((d / "backups").iterdir()))
    assert tree(shared) == before, tree(shared)
assert x.without(["models/bosses/"], ["models/bosses/a", "game/b"], ["models/bosses/c"]) == (["game/b"], [], 2)
assert x.without([], ["a"]) == (["a"], 0)
print("test_shared_export: ok")
