"""Checks a mailbox file before it is published (docs/dev/MAILBOX.md).

    python tools/mailbox_check.py mail.json [--data local_extracted]

Everything the game would leave out or cut (renderer/src/mailbox.rs) is an error here, so a letter
that passes shows as written. --data: also looks for characters the game's fonts can't draw.
Exit status 1 with errors."""
import argparse
import datetime as dt
import json
import os
import re
import sys
import unicodedata

MAX_FILE = 256 * 1024
MAX_LETTERS = 200
KINDS = ("generic", "patch_notes")
TITLE, TEXT, LINK, URL = 120, 6000, 40, 300
# The game's languages: every name and tag the file may use, and the font folder.
LANGUAGES = {
    "German": (["de"], "Latin"), "French": (["fr"], "Latin"), "Spanish": (["es"], "Latin"),
    "Spanish_LATAM": (["es-419"], "Latin"), "Italian": (["it"], "Latin"),
    "Portuguese_Brazil": (["pt-BR", "pt"], "Latin"), "Norwegian": (["no", "nb"], "Latin"),
    "Swedish": (["sv"], "Latin"), "Finnish": (["fi"], "Latin"), "Danish": (["da"], "Latin"),
    "Dutch": (["nl"], "Latin"), "Russian": (["ru"], "Russian"), "Turkish": (["tr"], "Turkish"),
    "Korean": (["ko"], "Korean"), "Japanese": (["ja"], "Japanese"),
    "ChineseSimplified": (["zh-Hans", "zh-CN"], "ChineseSimplified"),
    "ChineseTraditional": (["zh-Hant", "zh-TW"], "ChineseTraditional"), "Polish": (["pl"], "Latin"),
    "Thai": (["th"], "Thai"), "Arabic": (["ar"], "Arabic"),
}


def key(name):
    return re.sub("[^a-z0-9]", "", name.lower())


FONT = {key(n): font for lang, (tags, font) in LANGUAGES.items() for n in [lang, *tags]}


def date(text):
    """The date as UTC, or None when the game couldn't read it."""
    for shape, form in ((r"\d{4}-\d\d-\d\d", "%Y-%m-%d"), (r"\d{4}-\d\d-\d\dT\d\d:\d\dZ", "%Y-%m-%dT%H:%MZ"),
                        (r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", "%Y-%m-%dT%H:%M:%SZ")):
        if isinstance(text, str) and re.fullmatch(shape, text, re.ASCII):
            try:
                return dt.datetime.strptime(text, form).replace(tzinfo=dt.timezone.utc)
            except ValueError:
                return None
    return None


def link_ok(url):
    m = re.fullmatch(r"https://([A-Za-z0-9.-]+)([/?#][A-Za-z0-9\-._~:/?#\[\]@!$&()*+,;=%]*)?", url or "")
    return bool(m) and len(url) <= URL and "." in m[1] and m[1][0] != "." and m[1][-1] != "."


def glyphs(data, folder):
    have, todo = set(), [f"{folder}/body", f"{folder}/title"]
    for f in todo:
        path = os.path.join(data, "fonts", "lang", f, "font.json")
        if os.path.isfile(path):
            with open(path, encoding="utf-8") as h:
                font = json.load(h)
            have |= {chr(int(c)) for c in font["glyphs"]}
            todo += [x for x in font.get("fallbacks", []) if x not in todo]
    return have


def check(raw, data=None, now=None):
    """(errors, warnings) of a file's bytes."""
    errors, warnings = [], []
    now = now or dt.datetime.now(dt.timezone.utc)
    if len(raw) > MAX_FILE:
        errors.append(f"the file has {len(raw)} bytes, more than {MAX_FILE}")
    try:
        letters = json.loads(raw.decode("utf-8-sig"))["letters"]
        assert isinstance(letters, list)
    except (ValueError, KeyError, TypeError, AssertionError) as e:
        return errors + [f"not a letters file: {type(e).__name__} {e}"], warnings
    if len(letters) > MAX_LETTERS:
        errors.append(f"{len(letters)} letters; the game reads {MAX_LETTERS}")
    fonts, seen = {}, set()

    def words(where, value, most, folder, lines=False):
        if not isinstance(value, str):
            return errors.append(f"{where}: must be a text")
        if len(value.strip()) > most:
            errors.append(f"{where}: {len(value.strip())} characters, more than {most}")
        if any(unicodedata.category(c) == "Cc" and not (lines and c == "\n") for c in value):
            errors.append(f"{where}: has a tab, a line break or another control character that is left out")
        if re.search(r"<[^>\n]+>|\]\(http|\*\*", value):
            warnings.append(f"{where}: looks like formatting; it shows as plain text")
        if data:
            have = fonts.setdefault(folder, glyphs(data, folder))
            # (Arabic letters are drawn from their joined forms; not checked here.)
            gone = sorted({c for c in value if c not in have and c not in "\n " and not "\u0600" <= c <= "\u06ff"})
            if gone:
                errors.append(f"{where}: the game's font has no " + " ".join(f"{c} (U+{ord(c):04X})" for c in gone))

    for i, l in enumerate(letters):
        name = f"letter {i + 1}"
        if not isinstance(l, dict):
            errors.append(f"{name}: not an object")
            continue
        ident = l.get("id")
        if not isinstance(ident, str) or not re.fullmatch(r"[A-Za-z0-9._-]{1,64}", ident):
            errors.append(f"{name}: the id must be 1 to 64 letters, digits, '-', '_' or '.'")
        elif ident in seen:
            errors.append(f"{name}: the id {ident} is there twice; only the first counts")
        else:
            seen.add(ident)
            name = ident
        if l.get("kind", "generic") not in KINDS:
            errors.append(f"{name}: kind must be one of {', '.join(KINDS)}")
        day = date(l.get("date"))
        if not day:
            errors.append(f"{name}: date must be like 2027-01-15 or 2027-01-15T18:00Z")
        elif day > now + dt.timedelta(days=1):
            warnings.append(f"{name}: dated in the future; it shows at once all the same")
        if l.get("expires") is not None:
            end = date(l["expires"])
            if not end:
                errors.append(f"{name}: expires can't be read, so the letter isn't shown")
            elif day and end < day:
                errors.append(f"{name}: expires before its date")
        limits = []
        for k in ("min_version", "max_version"):
            if l.get(k) is not None:
                if isinstance(l[k], str) and re.fullmatch(r"\d+(\.\d+)*", l[k], re.ASCII):
                    limits.append([int(x) for x in l[k].split(".")])
                else:
                    errors.append(f"{name}: {k} must be a text like \"1.0\"")
        if len(limits) == 2 and limits[0] > limits[1]:
            errors.append(f"{name}: min_version is above max_version")
        for k, most, lines in (("title", TITLE, False), ("text", TEXT, True)):
            words(f"{name}, {k}", l.get(k), most, "Latin", lines)
            if isinstance(l.get(k), str) and not l[k].strip():
                errors.append(f"{name}: no {k}")
        link = l.get("link")
        if link is not None:
            if not isinstance(link, dict) or not isinstance(link.get("url"), str) or not link_ok(link["url"]):
                errors.append(f"{name}: the link's url must be a plain https address of at most {URL} characters")
            elif "text" in link:
                words(f"{name}, link text", link["text"], LINK, "Latin")
        translations = l.get("translations")
        if translations is not None and not isinstance(translations, dict):
            errors.append(f"{name}: translations must be an object by language")
            translations = None
        for lang, t in (translations or {}).items():
            folder = FONT.get(key(lang))
            if not folder:
                errors.append(f"{name}: the game has no language {lang}")
            elif not isinstance(t, dict):
                errors.append(f"{name}, {lang}: must be an object")
            else:
                for k, most, lines in (("title", TITLE, False), ("text", TEXT, True), ("link", LINK, False)):
                    if k in t:
                        words(f"{name}, {lang} {k}", t[k], most, folder, lines)
                    elif k != "link" or (isinstance(link, dict) and link.get("text")):
                        warnings.append(f"{name}, {lang}: no {k}; English shows")
    return errors, warnings


def main():
    ap = argparse.ArgumentParser(description="Checks a mailbox file before it is published.")
    ap.add_argument("file")
    ap.add_argument("--data", help="a game's data folder (local_extracted), to check the fonts")
    a = ap.parse_args()
    if a.data and not os.path.isdir(os.path.join(a.data, "fonts", "lang")):
        ap.error(f"no fonts in {a.data}")
    with open(a.file, "rb") as f:
        raw = f.read()
    errors, warnings = check(raw, a.data)
    for w in warnings:
        print("note: ", w)
    for e in errors:
        print("ERROR:", e)
    if not errors:
        print(f"fine: {len(json.loads(raw.decode('utf-8-sig'))['letters'])} letters")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main())
