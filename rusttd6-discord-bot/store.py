"""Files on disk: settings, the server layout, what the bot remembers, and the two secrets."""
import json
import os
import re
import tempfile
from pathlib import Path

BASE = Path(__file__).resolve().parent
DATA = Path(os.environ.get("BOT_DATA", BASE / "data"))
TOKEN_SHAPE = re.compile(r"[\w-]{15,}\.[\w-]{4,}\.[\w-]{20,}")


def read_json(path, default=None):
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except FileNotFoundError:
        if default is None:
            raise
        return default


def config():
    return read_json(BASE / "config.json")


def layout():
    """Read fresh each time, so an edit to layout.json counts without a restart."""
    data = read_json(BASE / "layout.json")
    check_layout(data)
    return data


def check_layout(data):
    for part in ("channels", "sections", "roles"):
        keys = [c["key"] for c in data.get(part, [])]
        if len(keys) != len(set(keys)):
            raise ValueError(f"layout.json uses the same key twice under {part}")
    sections = {s["key"] for s in data.get("sections", [])}
    for r in data.get("roles", []):
        if not re.fullmatch(r"#[0-9A-Fa-f]{6}", r.get("color", "#000000")):
            raise ValueError(f"layout.json: the color of {r['key']} has to look like #2482F0")
    for c in data["channels"]:
        if c["kind"] not in ("text", "announcement", "forum", "voice"):
            raise ValueError(f"layout.json: {c['key']} has an unknown kind")
        if c.get("section") not in sections | {None}:
            raise ValueError(f"layout.json: {c['key']} is in a section that isn't listed")
        if not 1 <= len(c["name"]) <= 100:
            raise ValueError(f"layout.json: {c['key']} needs a name of 1 to 100 characters")
        if len(c.get("topic", "")) > (4096 if c["kind"] == "forum" else 1024):
            raise ValueError(f"layout.json: the topic of {c['key']} is too long")
        if len(c.get("tags", [])) > 20 or any(not 1 <= len(t["name"]) <= 20 for t in c.get("tags", [])):
            raise ValueError(f"layout.json: {c['key']} can have 20 tags of up to 20 characters")
    if len(data["rules_text"]) > 1800:
        raise ValueError("layout.json: rules_text has to stay under 1800 characters")


def write_private(path, text):
    """Write a file that only this user can read, swapped in whole so a crash can't leave half of it."""
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp = tempfile.mkstemp(dir=path.parent)  # mkstemp makes it 0600
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            f.write(text)
            f.flush()
            os.fsync(f.fileno())
        os.replace(tmp, path)
    except BaseException:
        os.unlink(tmp)
        raise


def section_name(data, section):
    """The title as it shows in Discord. "section_emojis": false in layout.json drops every emoji."""
    emoji = section.get("emoji") if data.get("section_emojis") else None
    return f"{emoji} {section['name']}" if emoji else section["name"]


class State(dict):
    """What the bot remembers: which channels it knows, what it already posted."""

    @classmethod
    def load(cls):
        return cls(read_json(DATA / "state.json", {}))

    def save(self):
        write_private(DATA / "state.json", json.dumps(self, indent=2))


def secret(name):
    try:
        return (DATA / name).read_text(encoding="utf-8").strip() or None
    except FileNotFoundError:
        return None


def save_secret(name, value):
    write_private(DATA / name, value)
