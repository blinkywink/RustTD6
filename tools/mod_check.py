"""Check a hand-written RustTD6 mod.json against mods/mod.schema.json, with no extra installs.

python tools/mod_check.py mods/my-mod            (the folder, its mod.json, or the zip you share)
Prints one line per mistake, saying where it is and what is allowed there, and exits 1 if there are any.
The game's own check when the mod loads is still the one that counts; this catches most mistakes sooner.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys

SCHEMA = Path(__file__).resolve().parents[1] / "mods" / "mod.schema.json"
SCHEMA_URL = "https://raw.githubusercontent.com/blinkywink/RustTD6/main/mods/mod.schema.json"
TYPES = {"object": dict, "array": list, "string": str, "boolean": bool, "null": type(None)}
# The game's limits: a mod.json, the levels inside it, a whole mod and the files in its zip (renderer/src/modding.rs,
# serde_json's own, coop/src/mods.rs, renderer/src/mod_unpack.rs).
MAX_MANIFEST = 8 * 1024 * 1024
MAX_DEPTH = 127
MAX_MOD = 10 * 1024 * 1024
MAX_ZIP_FILES = 512
MAX_LINES = 60
# Where a content path may start (renderer/src/mod_content.rs, Edit::validate).
ROOTS = ("towers", "tower_tiers", "bloons", "modes", "start", "rounds", "round_sets", "round_set_income", "freeplay", "heroes", "power_towers",
         "power_projectiles", "power_rules", "boss_rules", "minion_rules", "mk_sim", "geraldo")
# What a schema pattern asks for, in words.
FORMS = {
    r"^[a-z0-9][a-z0-9._-]{0,63}$": "use 1 to 64 lowercase letters, digits, dots, hyphens or underscores, starting with a letter or digit",
    r"^(?!/)([A-Za-z0-9._-]*[A-Za-z0-9_-][A-Za-z0-9._-]*/)*[A-Za-z0-9._-]*[A-Za-z0-9_-][A-Za-z0-9._-]*\.png$":
        "name a .png inside the mod's folder, such as art/icon.png (letters, digits, . _ - and /)",
    r"^[A-Za-z0-9._-]{1,64}/[A-Za-z0-9._-]{1,60}\.png$": "write <folder>/<file>.png, for a picture under assets/",
    r"^[A-Za-z0-9_-]{1,64}/[A-Za-z0-9_.-]{1,59}\.glsl$": "write <folder>/<file>.glsl, for a shader under assets/",
    r"^mod:[A-Za-z0-9_-]+/[A-Za-z0-9_-]+$": "write mod:<the mod's id>/<the model's folder under assets/>",
    r"^/": "start the path with /, such as /towers/DartMonkey/cost",
    r"^[0-5]{3}$": "write three digits from 0 to 5, one for each upgrade path, such as 302",
    r"^#[0-9a-fA-F]{6}$": "write a colour as # and six digits, such as #80ff80",
    r"^[0-9a-fA-F]{64}$": "this is the file's SHA-256, which tools/modsdk.py writes; build the mod again",
    r"^\S+$": "leave out spaces",
    r"^[a-z0-9_-]{1,32}$": "use 1 to 32 lowercase letters, digits, hyphens or underscores",
    r"^[a-z][a-z0-9_]{0,31}$": "use 1 to 32 lowercase letters, digits or underscores, starting with a letter",
    r"^[a-z][a-z0-9_]{0,23}$": "use 1 to 24 lowercase letters, digits or underscores, starting with a letter",
    r"^[A-Za-z][A-Za-z0-9_]{0,23}$": "use 1 to 24 letters, digits or underscores, starting with a letter",
    r"^[A-Za-z0-9_.-]{1,64}$": "use 1 to 64 letters, digits, dots, hyphens or underscores",
}


def kind(value):
    if isinstance(value, bool):
        return "boolean"
    if isinstance(value, (int, float)):
        return "number"
    return next(name for name, python in TYPES.items() if isinstance(value, python))


def is_type(value, name):
    if name == "number":
        return isinstance(value, (int, float)) and not isinstance(value, bool)
    if name == "integer":
        return (isinstance(value, int) and not isinstance(value, bool)) or (isinstance(value, float) and value.is_integer())
    return isinstance(value, TYPES[name]) and not (name != "boolean" and isinstance(value, bool))


def same(a, b):
    """JSON equality: true is not 1, though Python says it is."""
    return a == b and isinstance(a, bool) == isinstance(b, bool)


class Written(dict):
    """A JSON object that remembers the keys written twice in it."""
    twice = ()


class NoNumber(float):
    """NaN, Infinity or a number too large for the game, as the file has it."""
    text = ""


def no_number(text):
    value = NoNumber("inf")
    value.text = text if len(text) <= 24 else text[:21] + "..."
    return value


def parse(text):
    def pairs(items):
        value = Written(items)
        if len(value) != len(items):
            seen = set()
            value.twice = sorted({key for key, _ in items if key in seen or seen.add(key)})
        return value
    def whole(digits):
        return int(digits) if len(digits) <= 300 else no_number(digits)
    def point(digits):
        value = float(digits)
        return no_number(digits) if value in (float("inf"), float("-inf")) else value
    return json.loads(text, object_pairs_hook=pairs, parse_int=whole, parse_float=point, parse_constant=no_number)


def spelling(value):
    """What is wrong with the file whatever its fields mean, as (where, message) pairs. The game refuses all of it."""
    found, todo = [], [(value, "", 1)]
    while todo:
        value, where, depth = todo.pop()
        if depth > MAX_DEPTH and isinstance(value, (dict, list)):
            found.append((where[:80], f"is nested more than {MAX_DEPTH} levels deep; the game stops reading there"))
        elif isinstance(value, NoNumber):
            found.append((where, f"{value.text} is not a number the game can read; write a plain one, such as 100 or 0.5"))
        elif isinstance(value, str) and any("\ud800" <= c <= "\udfff" for c in value):
            found.append((where, "holds half a character (\\ud800 to \\udfff alone); write the character itself"))
        elif isinstance(value, dict):
            found += [(where, f"has {show(key)} twice; keep one") for key in getattr(value, "twice", ())]
            todo += [(item, f"{where}.{key}" if where else key, depth + 1) for key, item in reversed(value.items())]
        elif isinstance(value, list):
            todo += [(item, f"{where}[{index}]", depth + 1) for index, item in reversed(list(enumerate(value)))]
    return found


def show(value):
    if isinstance(value, NoNumber):
        return value.text
    text = json.dumps(value, ensure_ascii=False, default=str)
    return text if len(text) <= 60 else text[:57] + "..."


def names(values):
    return ", ".join(show(value) for value in values)


def fits(pattern, value):
    # (A schema's $ is the very end; Python's also stops before a last line break.)
    return re.search(pattern[:-1] + r"\Z" if pattern.endswith("$") else pattern, value)


TAGS = {}


def tag(branches):
    """The key whose fixed value tells a oneOf's forms apart (content's "op", a fix action's "do")."""
    if id(branches) not in TAGS:
        TAGS[id(branches)] = branches, fixed_key(branches)
    return TAGS[id(branches)][1]


def fixed_key(branches):
    keys = None
    for branch in branches:
        fixed = {key for key, rule in branch.get("properties", {}).items() if "const" in rule}
        keys = fixed if keys is None else keys & fixed
    return next(iter(sorted(keys)), None) if keys else None


def check(value, rule, where, root):
    """Every mistake in value under this schema rule, as (where, message) pairs."""
    found = []
    def bad(message, at=where):
        found.append((at, message))
    if "$ref" in rule:
        target = root
        for part in rule["$ref"].lstrip("#/").split("/"):
            target = target.get(part) if isinstance(target, dict) else None
        if target is None:
            bad(f"can't be checked: the schema points at {rule['$ref']}, which it doesn't define")
        else:
            found += check(value, target, where, root)
    if "type" in rule:
        allowed = rule["type"] if isinstance(rule["type"], list) else [rule["type"]]
        if not any(is_type(value, name) for name in allowed):
            bad(f"must be {' or '.join(allowed)}, not {kind(value)} ({show(value)})")
            return found
    if "const" in rule and not same(value, rule["const"]):
        bad(f"must be {show(rule['const'])}, not {show(value)}")
    if "enum" in rule and not any(same(value, option) for option in rule["enum"]):
        bad(f"must be one of {names(rule['enum'])}, not {show(value)}")
    if isinstance(value, str):
        if len(value) < rule.get("minLength", 0):
            bad("must not be empty" if rule["minLength"] == 1 else f"must be at least {rule['minLength']} characters long")
        # (The game counts bytes, but for a shader's `about`.)
        size = len(value) if where == "shaders.about" else len(value.encode("utf-8", "replace"))
        if len(value) > rule.get("maxLength", len(value)):
            bad(f"must be at most {rule['maxLength']} characters long (it has {len(value)})")
        elif size > rule.get("maxLength", size):
            bad(f"must be at most {rule['maxLength']} bytes long (it has {size}: a letter such as é counts as 2, an emoji as 4)")
        # (A text that is too long is not tried: a pattern can take minutes on it.)
        elif "pattern" in rule and not fits(rule["pattern"], value):
            bad(f"{show(value)} doesn't have the allowed form {rule['pattern']}")
    if is_type(value, "number"):
        if "minimum" in rule and value < rule["minimum"]:
            bad(f"must be {rule['minimum']} or more, not {value}")
        if "maximum" in rule and value > rule["maximum"]:
            bad(f"must be {rule['maximum']} or less, not {value}")
        if "exclusiveMinimum" in rule and value <= rule["exclusiveMinimum"]:
            bad(f"must be more than {rule['exclusiveMinimum']}, not {value}")
    if isinstance(value, list):
        if len(value) < rule.get("minItems", 0):
            bad(f"needs at least {rule['minItems']} entr{'y' if rule['minItems'] == 1 else 'ies'} (it has {len(value)})")
        if len(value) > rule.get("maxItems", len(value)):
            bad(f"takes at most {rule['maxItems']} entries (it has {len(value)})")
        if rule.get("uniqueItems") and len({json.dumps(item, sort_keys=True) for item in value}) < len(value):
            bad("lists the same entry twice")
        first = rule.get("prefixItems", [])
        for index, item in enumerate(value):
            if index < len(first):
                found += check(item, first[index], f"{where}[{index}]", root)
            elif "items" in rule:
                found += check(item, rule["items"], f"{where}[{index}]", root)
    if isinstance(value, dict):
        known = rule.get("properties", {})
        missing = [key for key in rule.get("required", []) if key not in value]
        if missing:
            bad(f"is missing {names(missing)}")
        if len(value) < rule.get("minProperties", 0):
            bad(f"needs at least {rule['minProperties']} key{'s' * (rule['minProperties'] != 1)}")
        if len(value) > rule.get("maxProperties", len(value)):
            bad(f"takes at most {rule['maxProperties']} keys (it has {len(value)})")
        extra = rule.get("additionalProperties", True)
        for key, item in value.items():
            at = f"{where}.{key}" if where else key
            if "propertyNames" in rule:
                found += [(where, f"key {message}") for _, message in check(key, rule["propertyNames"], at, root)]
            if key in known:
                found += check(item, known[key], at, root)
            elif extra is False:
                hint = f"; allowed here: {', '.join(sorted(known))}" if known else ""
                bad(f"has a key the game doesn't know: {show(key)}{hint}")
            elif isinstance(extra, dict):
                found += check(item, extra, at, root)
    if "if" in rule and not check(value, rule["if"], where, root):
        found += check(value, rule.get("then", {}), where, root)
    if "oneOf" in rule:
        found += one_of(value, rule["oneOf"], where, root)
    return found


def one_of(value, branches, where, root):
    key = tag(branches)
    if key:
        if not isinstance(value, dict):
            return [(where, f"must be an object with {show(key)}, not {kind(value)} ({show(value)})")]
        options = [branch["properties"][key]["const"] for branch in branches]
        if key not in value:
            return [(where, f"is missing {show(key)}; it is one of {names(options)}")]
        if value[key] not in options:
            return [(where, f"has an unknown {show(key)}: {show(value[key])}; it is one of {names(options)}")]
        return check(value, branches[options.index(value[key])], where, root)
    results = [check(value, branch, where, root) for branch in branches]
    passed = results.count([])
    if passed == 1:
        return []
    if passed > 1:
        return [(where, "fits more than one allowed form; give only one of them")]
    # Nearest form first: one whose mistakes are deeper inside the value is the one the author meant.
    inside = [result for result in results if all(at != where for at, _ in result)]
    if inside:
        return min(inside, key=len)
    return [(where, "fits none of the allowed forms: " + "; or ".join(result[0][1] for result in results))]


def load(path):
    """The mod.json at path (a file, or a mod folder), or raise ValueError saying what is wrong with the file."""
    path = Path(path)
    file = path / "mod.json" if path.is_dir() else path
    try:
        if file.stat().st_size > MAX_MANIFEST:
            raise ValueError(f"{file} is {file.stat().st_size / 1048576:.1f} MiB; a mod.json is at most 8 MiB")
        data = file.read_bytes()
    except FileNotFoundError:
        hint = f" (build it first: python tools/modsdk.py build {path / 'mod.py'})" if (path / "mod.py").is_file() else ""
        raise ValueError(f"no such file: {file}{hint}") from None
    except OSError as error:
        if file.is_dir():  # (Windows calls it "Permission denied".)
            raise ValueError(f"{file} is a folder; mod.json must be a file") from None
        raise ValueError(f"can't read {file}: {error.strerror or error}") from None
    return file, read(data, file)


def read(data, file):
    """A mod.json's bytes as data, or ValueError; `file` is its name for the message."""
    try:
        text = data.decode("utf-8-sig")
    except UnicodeDecodeError:
        raise ValueError(f"{file} isn't UTF-8 text; save it as UTF-8") from None
    if not text.strip():
        raise ValueError(f"{file} is empty; it needs at least " + '{"api_version": 1, "id": "my-mod", "name": "My mod", "version": "1.0"}')
    if "\0" in text:
        raise ValueError(f"{file} isn't plain UTF-8 text (it has zero bytes, as UTF-16 has); save it as UTF-8")
    try:
        return parse(text)
    except json.JSONDecodeError as error:
        raise ValueError(f"{file}, line {error.lineno}, column {error.colno}: not valid JSON ({error.msg}){advice(text, error)}") from None
    except RecursionError:
        raise ValueError(f"{file}: is nested more than {MAX_DEPTH} levels deep; the game stops reading there") from None


def advice(text, error):
    """How to mend the most common slips."""
    here, before = text[error.pos:].lstrip(), text[:error.pos].rstrip()
    if not here:
        return "; the file ends too soon: a closing } or ] or a quote is missing"
    if error.msg.startswith("Unterminated string"):
        return '; a text needs a closing "'
    if here.startswith(("//", "/*", "#")):
        return "; JSON has no comments: take it out"
    if here[0] in "'\u2018\u2019\u201c\u201d":
        return '; use plain double quotes: "'
    if here[0] in "}]," and before[-1:] in ("", ",") or "trailing comma" in error.msg:
        return "; there is a comma too many just before"
    if error.msg.startswith("Expecting ',' delimiter"):
        return "; a comma is missing before this, or a quote is missing earlier"
    if error.msg.startswith("Extra data"):
        return "; the file goes on after its last }"
    if error.msg.startswith("Invalid \\escape"):
        return "; write \\\\ for one backslash, or use /"
    if error.msg.startswith("Invalid control character"):
        return "; a text can't hold a line break or tab: write \\n or \\t"
    word = re.match(r"[A-Za-z_]+", here)
    if word and word.group().lower() in ("true", "false", "null", "none"):
        return "; write true, false and null in small letters"
    if word:
        return f'; put {word.group()} in double quotes'
    if re.match(r"[+.0]", here):
        return "; write a number such as 5 or 0.5, with no + and no extra zero in front"
    return ""


def rules(manifest):
    """Mistakes the schema can't describe, as (where, message) pairs (renderer/src/modding.rs, Manifest::parse)."""
    found = []
    for key in ("name", "version", "description", "author"):
        value = manifest.get(key)
        if isinstance(value, str) and any(ord(c) < 32 or 127 <= ord(c) < 160 for c in value):
            found.append((key, "holds a line break or another control character; keep it on one line"))
        if key in ("name", "version") and isinstance(value, str) and value and not value.strip():
            found.append((key, "must not be blank"))
    api = manifest.get("api_version")
    content = [edit for edit in manifest.get("content") or [] if isinstance(edit, dict)] if isinstance(manifest.get("content"), list) else []
    if api == 1:
        found += [(key, 'needs "api_version": 2') for key in ("statuses", "projectiles", "icons", "shaders", "input") if manifest.get(key)]
    if api in (1, 2) and any(edit.get("op") == "raise" for edit in content):
        found.append(("content", 'the "raise" operation needs "api_version": 3'))
    for index, edit in enumerate(manifest["content"] if content else []):
        for key in ("path", "from") if isinstance(edit, dict) and edit.get("op") in ("set", "copy", "insert", "remove") else ():
            path = edit.get(key)
            if isinstance(path, str) and not (path.startswith("/") and path.split("/")[1] in ROOTS):
                found.append((f"content[{index}].{key}", f"{show(path)} isn't a place in the game's data; start it with / and one of {', '.join(ROOTS)}"))
    scripts = sum(edit.get("op") == "script" for edit in content)
    if scripts > 16:
        found.append(("content", f"has {scripts} scripts; a mod has at most 16"))
    for index, edit in enumerate(manifest["content"] if content else []):
        name = edit.get("id") if isinstance(edit, dict) and edit.get("op") == "script" else None
        if isinstance(name, str) and name and not re.fullmatch(r"[A-Za-z0-9:_-]+", name):
            found.append((f"content[{index}].id", f"{show(name)}: a script's name is letters, digits, - and _"))
    for key, name in (("statuses", "id"), ("projectiles", "name")):
        ids = [item.get(name) for item in manifest[key] if isinstance(item, dict)] if isinstance(manifest.get(key), list) else []
        ids = [item for item in ids if isinstance(item, str)]
        found += [(key, f"has two with the {name} {show(item)}; give each its own") for item in sorted(set(ids)) if ids.count(item) > 1]
    for index, status in enumerate(manifest["statuses"] if isinstance(manifest.get("statuses"), list) else []):
        icon = status["visual"].get("icon") if isinstance(status, dict) and isinstance(status.get("visual"), dict) else None
        if isinstance(icon, str) and icon not in (manifest.get("icons") if isinstance(manifest.get("icons"), list) else []):
            found.append((f"statuses[{index}].visual.icon", f"{show(icon)} isn't in the mod's icons; add it to icons"))
        if isinstance(status, dict) and status.get("tick_damage_per_stack") and not status.get("tick"):
            found.append((f"statuses[{index}].tick_damage_per_stack", "needs a tick, the seconds between two hits"))
    for key in ("requires", "load_after", "conflicts"):
        if isinstance(manifest.get(key), list) and manifest.get("id") in manifest[key]:
            found.append((key, "names this mod itself; take it out"))
    settings = manifest.get("settings") if isinstance(manifest.get("settings"), dict) else {}
    for key, rule in settings.items():
        if not isinstance(rule, dict):
            continue
        hook = manifest.get("on_new_sandbox") if isinstance(manifest.get("on_new_sandbox"), dict) else {}
        own = key not in ("starting_cash", "starting_lives")
        low, high, step, start = rule.get("min"), rule.get("max"), rule.get("step"), rule.get("default") if own else hook.get(key)
        if all(is_type(v, "integer") for v in (low, high, step)) and step > 0:
            if low > high:
                found.append((f"settings.{key}", f"min ({low}) is more than max ({high})"))
            elif (high - low) % step:
                found.append((f"settings.{key}", f"step {step} doesn't lead from min {low} to max {high}"))
            elif is_type(start, "number") and (not low <= start <= high or (start - low) % step):
                found.append((f"settings.{key}", f"the default ({start}) must be from {low} to {high} in steps of {step}"))
            elif start is None and not own:
                found.append((f"settings.{key}", f"needs its default: set {key} in on_new_sandbox"))
    used, todo = set(), [content]
    while todo:
        value = todo.pop()
        if isinstance(value, dict) and list(value) == ["$setting"] and isinstance(value["$setting"], str):
            used.add(value["$setting"])
        elif isinstance(value, (dict, list)):
            todo += value.values() if isinstance(value, dict) else value
    for name in sorted(used - set(settings)):
        found.append(("content", f"uses the setting {show(name)}, which settings doesn't define"))
    return found


def named_files(manifest):
    """(where, path in the mod's folder, sha256 or None, whether the folder must be named after the mod) of each file
    the manifest names."""
    def text(value):
        return value if isinstance(value, str) and value else None
    for index, edit in enumerate(manifest.get("content") if isinstance(manifest.get("content"), list) else []):
        if not isinstance(edit, dict):
            continue
        at = f"content[{index}]"
        if edit.get("op") == "script":
            for part, name in ((edit, "module"), (edit.get("present"), "present.module")):
                if isinstance(part, dict) and text(part.get("module")):
                    yield f"{at}.{name}", part["module"], text(part.get("digest")), False
        for key in ("asset", "model"):
            if text(edit.get(key)) and edit[key].startswith("mod:") and edit[key].count("/") == 1:
                owner, model = edit[key][4:].split("/")
                if owner == manifest.get("id") and edit.get("op") in ("tower_model", "upgrade_patch"):
                    yield f"{at}.{key}", f"assets/{model}/meta.json", None, True
    for index, icon in enumerate(manifest.get("icons") if isinstance(manifest.get("icons"), list) else []):
        if text(icon):
            yield f"icons[{index}]", f"assets/{icon}", None, True
    targets = manifest.get("shaders", {}).get("targets", {}) if isinstance(manifest.get("shaders"), dict) else {}
    for target, hook in targets.items() if isinstance(targets, dict) else ():
        if isinstance(hook, dict) and text(hook.get("fragment")):
            yield f"shaders.targets.{target}.fragment", f"assets/{hook['fragment']}", None, True
    if text(manifest.get("icon")):
        yield "icon", manifest["icon"], None, False
    for index, picture in enumerate(manifest.get("gallery") if isinstance(manifest.get("gallery"), list) else []):
        if text(picture):
            yield f"gallery[{index}]", picture, None, False


def files(manifest, folder, get):
    """Mistakes in the files the manifest names. `folder` is the mod's folder name, `get(path)` a file's bytes or None."""
    found, renamed = [], False
    for where, path, digest, own in named_files(manifest):
        if len(path) > 255:
            continue   # (`check` says it is too long)
        if path.startswith("/") or "\\" in path or ":" in path or ".." in path.split("/"):
            found.append((where, f"{show(path)} leaves the mod's folder; name a file inside it"))
            continue
        data = get(path)
        if data is None:
            found.append((where, f"{path} isn't in the mod's folder; put it there or take this out"))
        elif digest and hashlib.sha256(data).hexdigest() != digest.lower():
            found.append((where, f"{path} isn't the file this mod.json was made with (its digest differs); build the mod again"))
        elif path.endswith(".png") and data[:8] != b"\x89PNG\r\n\x1a\n":
            found.append((where, f"{path} isn't a PNG picture; save it as PNG"))
        if own and not renamed and folder != manifest.get("id"):
            renamed = True
            found.append((where, f"the mod's folder is named {show(folder)}; name it {show(manifest.get('id'))}, or the game won't find the files under assets/"))
    return found


def in_folder(folder):
    """The `get` of `files` for a mod's folder: a plain file inside it, never one a link leads out to."""
    inside = folder.resolve()
    def get(path):
        file = folder / path
        try:
            return file.read_bytes() if file.is_file() and inside in file.resolve().parents and file.stat().st_size < MAX_MOD else None
        except OSError:
            return None
    return get


def plain_name(part):
    """A file name every system can create as it is written (mod_unpack.rs, segment_ok)."""
    device = re.fullmatch(r"(CON|PRN|AUX|NUL|(COM|LPT)[0-9])(\..*)?", part, re.IGNORECASE)
    return bool(re.fullmatch(r"[A-Za-z0-9._ -]{1,64}", part)) and part == part.strip(" ") and not part.endswith(".") and not device


def check_zip(path, schema):
    """Every mistake in a mod's zip, by the rules the game unpacks one with (mod_unpack.rs). Nothing is unpacked to disk."""
    import zipfile
    import zlib
    with zipfile.ZipFile(path) as archive:
        entries = archive.infolist()
        manifests = [e.filename for e in entries if e.filename.count("/") == 1 and e.filename.endswith("/mod.json")]
        if len(manifests) != 1:
            loose = any(e.filename == "mod.json" for e in entries)
            return ["the zip: " + ("mod.json is not in a folder; put the whole folder in the zip, not only what is in it" if loose
                                   else "needs one folder with the mod's mod.json in it" + (f" (it has {len(manifests)})" if manifests else ""))]
        folder, found, seen, folders, total = manifests[0].split("/")[0], [], set(), set(), 0
        if len(entries) > MAX_ZIP_FILES:
            found.append(f"the zip: holds {len(entries)} files and folders; the game takes at most {MAX_ZIP_FILES}")
        for entry in entries[:4 * MAX_ZIP_FILES]:
            name = getattr(entry, "orig_filename", entry.filename)
            parts = name.removesuffix("/").split("/")
            if parts[0] != folder or ".." in parts or "\\" in name or ":" in name:
                found.append(f"{show(name)}: is outside the mod's folder {folder}/; take it out")
            elif not all(plain_name(part) for part in parts) or len(name) > 255:
                found.append(f"{show(name)}: the game can't unpack a file with this name; use letters, digits, . _ - and up to 64 characters")
            elif entry.external_attr >> 16 & 0o170000 not in (0, 0o100000, 0o040000):
                found.append(f"{show(name)}: is a link or special file; put the file itself in the zip")
            elif entry.flag_bits & 1:
                found.append(f"{show(name)}: is encrypted; make the zip without a password")
            low = name.lower().removesuffix("/")
            folders.update(low[:at] for at, c in enumerate(low) if c == "/")
            if name.endswith("/"):
                folders.add(low)
            elif low in seen:
                found.append(f"{show(name)}: is in the zip twice (capital letters don't count); keep one")
            else:
                seen.add(low)
                total += entry.file_size
        found += [f"{show(name)}: is both a file and a folder; rename one" for name in sorted(seen & folders)]
        if total >= MAX_MOD:
            found.append(f"the zip: unpacks to {total / 1048576:.1f} MiB; a mod is under 10 MiB in all")
        if found:
            return found
        def get(name):
            try:
                # (Read through a cap: the size a zip gives can lie.)
                with archive.open(f"{folder}/{name}") as file:
                    data = file.read(MAX_MOD + 1)
                return data if len(data) <= MAX_MOD else None
            except KeyError:
                return None
        try:
            for entry in entries:
                if not entry.filename.endswith("/") and get(entry.filename.split("/", 1)[1]) is None:
                    return [f"{show(entry.filename)}: is larger than the zip says; make the zip again"]
        except (zipfile.BadZipFile, zlib.error, EOFError, NotImplementedError, RuntimeError, OSError) as error:
            return [f"{show(entry.filename)}: can't be unpacked ({error or type(error).__name__}); make the zip again, with ordinary (Deflate) compression"]
        manifest = read(get("mod.json"), f"{folder}/mod.json")
        found = problems(manifest, schema)
        if isinstance(manifest, dict):
            if manifest.get("id") != folder:
                found.append(f"id: the zip's folder is {show(folder)}; name it after the mod's id, {show(manifest.get('id'))}")
            found += lines(files(manifest, manifest.get("id"), get))
        return found


def lines(found):
    return [f"{where or 'mod.json'}: {message}" for where, message in found]


def problems(manifest, schema):
    odd = spelling(manifest)
    if any("levels deep" in message for _, message in odd):
        return lines(odd)
    found = check(manifest, schema, "", schema)
    return lines(odd + found + (rules(manifest) if isinstance(manifest, dict) else []))


def in_words(line):
    """A line with what its pattern asks for added in words."""
    pattern = line.partition(" doesn't have the allowed form ")[2]
    return f"{line}: {FORMS[pattern]}" if pattern in FORMS else line


def inspect(mod, schema):
    """(the file or zip checked, its mistakes)."""
    import zipfile
    path = Path(mod)
    if path.is_file() and (path.suffix.lower() == ".zip" or zipfile.is_zipfile(path)):
        try:
            return path, check_zip(path, schema)
        except (zipfile.BadZipFile, NotImplementedError, OSError, UnicodeDecodeError) as error:
            raise ValueError(f"{path} can't be read as a zip ({error}); make the zip again") from None
        except ValueError as error:
            raise ValueError(f"{path}: {error}") from None
    file, manifest = load(path)
    found = problems(manifest, schema)
    if isinstance(manifest, dict):
        # (The folder's own name, whatever path it was given by.)
        folder = file.resolve().parent
        found += lines(files(manifest, folder.name, in_folder(folder)))
    return file, found


def main(argv=None):
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(errors="backslashreplace")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("mod", nargs="+", help="a mod folder, its mod.json, or a mod's zip")
    parser.add_argument("--schema", type=Path, default=SCHEMA, help="the schema to check against (default: mods/mod.schema.json)")
    args = parser.parse_args(argv)
    try:
        schema = json.loads(args.schema.read_text(encoding="utf-8"))
    except FileNotFoundError:
        # (An installed game has this tool but no schema.)
        print(f"mod_check: the list of allowed fields is missing: {args.schema}\n"
              f"  Save {SCHEMA_URL} there, or name your copy with --schema", file=sys.stderr)
        return 2
    except (OSError, ValueError) as error:
        print(f"mod_check: can't read the schema {args.schema}: {error}", file=sys.stderr)
        return 2
    if not isinstance(schema, dict) or "properties" not in schema:
        print(f"mod_check: {args.schema} isn't the schema of a mod.json; use mods/mod.schema.json", file=sys.stderr)
        return 2
    failed = False
    for mod in args.mod:
        try:
            file, found = inspect(mod, schema)
        except ValueError as error:
            print(f"mod_check: {error}", file=sys.stderr)
            failed = True
            continue
        failed |= bool(found)
        print(f"{file}: {len(found)} problem{'s' * (len(found) != 1)}" if found else f"{file}: OK")
        for line in found[:MAX_LINES]:
            print(f"  {in_words(line)}")
        if len(found) > MAX_LINES:
            print(f"  ... and {len(found) - MAX_LINES} more; mend these first")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
