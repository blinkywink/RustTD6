"""tools/mailbox_check.py: what it lets through and what not, and that it goes by the game's own limits (mailbox.rs, lang.rs)."""
import datetime as dt
import json
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
sys.path.insert(0, os.path.join(ROOT, "tools"))
import mailbox_check as mc  # noqa: E402

NOW = dt.datetime(2027, 3, 1, tzinfo=dt.timezone.utc)
GOOD = {"id": "a-1", "date": "2027-01-15", "title": "Hello", "text": "One\n\nTwo"}


def run(*letters):
    return mc.check(json.dumps({"version": 1, "letters": list(letters)}).encode(), now=NOW)


def good():
    assert mc.check(b'{"version": 1, "letters": []}') == ([], [])
    full = {**GOOD, "kind": "patch_notes", "expires": "2027-02-01T10:00Z", "min_version": "1.0", "max_version": "1.10", "more": 1,
            "link": {"text": "More", "url": "https://example.com/a?b=c"},
            "translations": {"de": {"title": "Hallo", "text": "Eins", "link": "Mehr"}, "Portuguese (Brazil)": {"title": "x", "text": "x", "link": "x"}}}
    assert run(GOOD, {**full, "id": "b"}) == ([], []), run(GOOD, {**full, "id": "b"})


def bad():
    for change in ({"id": "a b"}, {"id": None}, {"kind": "gift"}, {"date": "15.1.2027"}, {"date": "2027-02-30"}, {"expires": "soon"}, {"expires": "2027-01-01"},
                   {"title": " "}, {"text": None}, {"title": "x" * 121}, {"text": "x" * 6001}, {"text": "a\tb"}, {"title": "a\nb"}, {"min_version": 1.0},
                   {"min_version": "2.0", "max_version": "1.0"}, {"link": "https://a.b"}, {"link": {"url": "http://a.b"}}, {"link": {"url": "https://a.b@evil.com"}},
                   {"link": {"url": "https://a.b/ x"}}, {"translations": {"Klingon": {"title": "x"}}}, {"translations": []}):
        assert run({**GOOD, **change})[0], change
    assert run(GOOD, GOOD)[0], "the same id twice"
    for raw in (b"", b"[]", b"{}", b'{"letters": 1}', b"\xff"):
        assert mc.check(raw)[0], raw
    assert mc.check(b'{"letters": []}' + b" " * mc.MAX_FILE)[0]
    assert run({**GOOD, "text": "<b>x</b>"})[1] and run({**GOOD, "date": "2027-05-01"})[1]


def as_the_game():
    rust = open(os.path.join(ROOT, "renderer/src/mailbox.rs"), encoding="utf-8").read()
    assert "MAX_FILE: u64 = 256 * 1024" in rust and f"MAX_LETTERS: usize = {mc.MAX_LETTERS}" in rust
    for part in (f'"title"], {mc.TITLE},', f'"text"], {mc.TEXT},', f"plain(link, {mc.LINK},", f"url.len() <= {mc.URL}"):
        assert part in rust, part
    assert {f'"{k}" =>' in rust for k in mc.KINDS} == {True}
    lang = open(os.path.join(ROOT, "renderer/src/lang.rs"), encoding="utf-8").read()
    ours = {(n, f) for _, n, f in re.findall(r'^    l\((\d+), "(\w+)", Some\("[^"]+"\), "(\w+)"', lang, re.M) if n != "English"}
    assert ours == {(n, f) for n, (_, f) in mc.LANGUAGES.items()}, ours
    for tags, _ in mc.LANGUAGES.values():
        for t in tags:
            assert f'"{t}"' in rust, t


for test in (good, bad, as_the_game):
    test()
print("mailbox_check ok")
