"""Mark a generated projectile complete only after every export step succeeds."""
import os
import shutil
from pathlib import Path
import tempfile


def complete(folder, signature):
    folder = Path(folder)
    try:
        return (folder / ".export_complete").read_text(encoding="utf-8") == signature and any(
            (folder / name).is_file() for name in ("meta.json", "sprite.json"))
    except (OSError, UnicodeError):
        return False


def finished(folder):
    """Whether it was exported, for whatever signature, and its description is still there."""
    folder = Path(folder)
    return (folder / ".export_complete").is_file() and any((folder / name).is_file() for name in ("meta.json", "sprite.json"))


def begin(folder, signature=None):
    """The folder is about to be written. One finished for another signature is emptied: an update can give a name to
    another prefab (shot_names.py), whose files would mix with the old one's layers, model or animation."""
    done = Path(folder) / ".export_complete"
    try:
        other = signature is not None and done.read_text(encoding="utf-8") != signature
    except (OSError, UnicodeError):
        other = False
    if other:
        for old in Path(folder).iterdir():
            if old != done:
                shutil.rmtree(old) if old.is_dir() else old.unlink()
    done.unlink(missing_ok=True)


def commit(folder, signature):
    folder = Path(folder)
    fd, path = tempfile.mkstemp(prefix="projectile-", suffix=".pending", dir=folder)
    pending = Path(path)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as stream:
            stream.write(signature)
        os.replace(pending, folder / ".export_complete")
    finally:
        pending.unlink(missing_ok=True)
