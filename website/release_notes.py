"""Prints one version's notes from website/news.json as the text of its GitHub release.

    python website/release_notes.py 1.0
    git show HEAD:website/news.json | python website/release_notes.py 1.0 -

The same notes make the What's new page, and the Discord bot posts what the release says under
"What's changed". Exits 1 when that version has no notes.
"""
import json
import os
import re
import sys


def text(data, version):
    notes = next((r["notes"] for r in data["releases"] if r["version"] == version), [])
    lines = ["- " + re.sub(r"\]\((/[^)\s]*)\)", r"](https://rusttd6.com\1)", " ".join(n.split())) for n in notes if n.strip()]
    return "### What's changed\n" + "\n".join(lines) + "\n" if lines else ""


def main():
    raw = sys.stdin.buffer.read() if sys.argv[2:] == ["-"] else open(
        os.path.join(os.path.dirname(os.path.abspath(__file__)), "news.json"), "rb").read()
    out = text(json.loads(raw), sys.argv[1])
    if not out:
        sys.exit(f"website/news.json has no notes for {sys.argv[1]}")
    sys.stdout.buffer.write(out.encode("utf-8"))


if __name__ == "__main__":
    main()
