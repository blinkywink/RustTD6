"""List every asset the code and the extracted game data refer to, and report the missing ones.

Usage: python -I tools/asset_check.py <local_extracted> [<second local_extracted>] [--all]

Reads only. With two folders, also prints what only the first one is missing (give the fresh
setup first, a known-good folder second). --all prints every name instead of the first 40.
Checked: effects the game data names, UI prefab sprites and fonts, sounds, display models, files
named by JSON files, and asset paths written in the renderer and launcher source.
"""
import glob
import json
import os
import re
import sys
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSET = re.compile(r"\.(png|jpg|ogg|wav|mp3|ttf|otf|json|bin|glsl|bct|rgba|xml)$", re.I)
# Developer files and per-player data: nothing the game needs from setup.
# "key": "file.ext" (or a list's "file.ext"), not an object key.
NAMED = re.compile(r'(?:"(\w+)"\s*:\s*)?"([^"\\\n]{1,200}\.(?:png|jpg|ogg|wav|mp3|ttf|otf|json|bin|glsl|bct|rgba))"(?!\s*:)', re.I)
SKIP_TOP = {"_bundle_cache", "cache", "_cache", "saved-games", "online", "site_footage", "decoded", "decoded_mk",
            "account-cache", "picture_cache", "models_old", "models_new"}


def files_of(root):
    """Every file below root, '/'-separated, a packed X.zst counted as X."""
    out = set()
    for d, dirs, names in os.walk(root):
        rel = os.path.relpath(d, root).replace("\\", "/")
        if rel == ".":
            dirs[:] = [x for x in dirs if x not in SKIP_TOP]
        elif rel == "game":
            dirs[:] = []  # (game/mk and the like: developers' replay data, gigabytes)
        for f in names:
            p = f if rel == "." else f"{rel}/{f}"
            out.add(p[:-4] if p.endswith(".zst") else p)
    return out


class Data:
    def __init__(self, root):
        self.root = root
        self.files = files_of(root)
        self.lower = {p.lower() for p in self.files}
        self.stems = {}
        for p in self.files:
            d, _, f = p.rpartition("/")
            stem, _, ext = f.rpartition(".")
            self.stems.setdefault((ext.lower(), stem.lower()), []).append(d)

        self.fonts = [p for p in self.lower if "font" in p]
        self.found_fonts = {}
        self.prefixes = set()
        for p in self.lower:
            for i, c in enumerate(p):
                if c in "/.":
                    self.prefixes.add(p[:i])
        self.folders = {p.rsplit("/", 1)[0] for p in self.lower if "/" in p}

    def has_font(self, name):
        if name not in self.found_fonts:
            self.found_fonts[name] = any(name.lower() in p for p in self.fonts)
        return self.found_fonts[name]

    def has(self, path):
        return path.lower() in self.lower

    def text(self, rel):
        path = os.path.join(self.root, rel)
        try:
            if os.path.exists(path):
                with open(path, encoding="utf-8") as f:
                    return f.read()
            if os.path.exists(path + ".zst"):
                import zstandard
                with open(path + ".zst", "rb") as f:
                    return zstandard.ZstdDecompressor().decompress(f.read()).decode("utf-8")
        except (ValueError, OSError):
            pass
        return ""

    def load(self, rel):
        try:
            return json.loads(self.text(rel) or "null")
        except ValueError:
            return None


def walk(v, path=()):
    """(key path, string) for every string in a JSON value."""
    if isinstance(v, dict):
        for k, x in v.items():
            yield from walk(x, path + (k,))
    elif isinstance(v, list):
        for x in v:
            yield from walk(x, path)
    elif isinstance(v, str):
        yield path, v


def effects(data, need):
    """The names the particles step collects (extract_all.particles), from what this data says."""
    game = data.load("game/game.json") or {}

    def first(item):
        if isinstance(item, list) and item:
            return item[0]
        return item

    def visit(v):
        if isinstance(v, dict):
            for key, item in v.items():
                found = []
                if key == "per_degree":
                    found = [n for lst in item or [] if isinstance(lst, list) for n in lst]
                elif key == "spirit" and isinstance(item, dict):
                    found = [n for lst in item.get("objects") or [] if isinstance(lst, list) for n in lst]
                elif key == "vine_display" and isinstance(item, list):
                    found = item
                elif key == "fx" or key.endswith("_fx") or key == "degree_text":
                    found = [first(item)] + ([first(e) for e in item] if isinstance(item, list) else [])
                for n in found:
                    if isinstance(n, str) and n:
                        need("effect", n, key, data.has(f"effects/{n}/effect.json"))
                visit(item)
        elif isinstance(v, list):
            for item in v:
                visit(item)
    visit(game)
    # A tower's extra display is drawn from its model (a mesh or sprites) or effects/sub_<name>; with no model
    # folder, from effects/<name> (main.rs). A hook's portal only from effects/sub_<name>.
    def drawn(name):
        for kind in ("extra", "subtowers"):
            meta = f"models/{kind}/{name}/meta.json"
            if data.has(meta):
                model = data.load(meta) or {}
                return bool(model.get("parts") or model.get("sprites")) or data.has(f"effects/sub_{name}/effect.json")
        return data.has(f"effects/sub_{name}/effect.json") or data.has(f"effects/{name}/effect.json")

    def shown(v):
        if isinstance(v, dict):
            for key, item in v.items():
                if key == "extras":
                    for e in item if isinstance(item, list) else []:
                        if isinstance(e, dict) and e.get("name"):
                            need("effect", e["name"], key, drawn(e["name"]))
                elif key == "portal" and isinstance(item, str) and item:
                    need("effect", item, key, data.has(f"effects/sub_{item}/effect.json"))
                shown(item)
        elif isinstance(v, list):
            for item in v:
                shown(item)
    shown(game)
    for path, s in walk(data.load("effects/proj_index.json") or {}):
        need("effect", s, "proj_index", data.has(f"effects/{s}/effect.json"))


def ui(data, need):
    """Sprites as ui.rs resolves them (sprites/<atlas>/<name>.png, or a plain name from the atlases
    and ui/ folders), and the fonts the prefabs name."""
    plain = {s for (ext, s) in data.stems if ext == "png"}

    def visit(v, where):
        if isinstance(v, dict):
            sprite, atlas = v.get("sprite"), v.get("atlas")
            if isinstance(sprite, str) and sprite:
                if sprite.startswith("?"):
                    need("sprite", sprite, where, False)
                elif isinstance(atlas, str):
                    need("sprite", f"{atlas}/{sprite}", where,
                         data.has(f"sprites/{atlas}/{sprite}.png") or sprite.lower() in plain)
            font = v.get("font")
            if isinstance(font, str) and font.startswith("Btd6Font"):
                need("font", font, where, data.has_font(font.replace("Btd6Font", "").split("SDF")[0]))
            for x in v.values():
                visit(x, where)
        elif isinstance(v, list):
            for x in v:
                visit(x, where)
    for p in sorted(data.files):
        if p.startswith(("ui/prefabs/", "ui/runtime/")) and p.endswith(".json"):
            visit(data.load(p), p)


def file_refs(data, need):
    """Files named by JSON files, looked for beside the JSON file, above it and at the root. Read as
    text: parsing every effect's sampled curves would take minutes."""
    wanted = [p for p in sorted(data.files)
              if p.endswith(".json") and "/" in p and not p.startswith(("game_model/", "engine_data/", "game/mk/", "display_plans/"))]
    with ThreadPoolExecutor(8) as pool:
        for p, text in zip(wanted, pool.map(data.text, wanted)):
            parts = p.split("/")[:-1]
            for key, s in set(NAMED.findall(text)):
                if s.startswith("Assets/") or "{" in s or ":" in s or key in ("source", "sourceSmall", "prefab", "name", "sprite"):
                    continue
                tries = ["/".join(parts[:i] + [s]) for i in range(len(parts), -1, -1)]
                stem, _, ext = s.rsplit("/", 1)[-1].rpartition(".")
                ok = any(data.has(t) for t in tries) or bool(data.stems.get((ext.lower(), stem.lower())))
                if ext.lower() == "png":
                    ok = ok or bool(data.stems.get(("bct", stem.lower())))
                need("file", s, p, ok)


def sounds(data, need):
    clips = {s for (ext, s) in data.stems if ext == "ogg"}
    for p in sorted(data.files):
        if not p.endswith(".json") or not p.startswith(("audio/", "game/", "maps/")) or p.startswith("game/mk"):
            continue
        for keys, s in walk(data.load(p)):
            if keys and keys[-1] in ("sound", "clip", "music", "clips", "sounds") and re.fullmatch(r"[\w \-]{3,80}", s):
                need("sound", s, p, s.lower() in clips)


def models(data, need):
    """Model folders the index files point at."""
    for p in sorted(data.files):
        if not (p.startswith("models/") and p.endswith("index.json")):
            continue
        base = p.rsplit("/", 1)[0]
        for _, s in walk(data.load(p)):
            if "/" in s or s:
                folders = [f"{base}/{s}", f"models/{s}"]
                ok = any(f.lower() in data.folders for f in folders)
                need("model", s, p, ok)


LITERAL = re.compile(r'"((?:ui|sprites|audio|models|effects|fonts|text|game|maps|shaders|brand|bloon_displays)/[A-Za-z0-9_ ./\-]+)"')


def code(data, need):
    """Asset paths written out in the source (formatted paths are covered by the data checks)."""
    for folder in ("renderer/src", "launcher/src"):
        for path in glob.glob(os.path.join(REPO, folder, "**", "*.rs"), recursive=True):
            name = os.path.basename(path)
            if "test" in name or name in ("bench.rs", "rec_replay.rs"):
                continue
            with open(path, encoding="utf-8") as f:
                text = f.read().split("#[cfg(test)]\nmod ")[0]
            for s in LITERAL.findall(text):
                if s.endswith(("/", ".rs")):
                    continue
                if ASSET.search(s):
                    ok = data.has(s)
                else:
                    ok = s.lower() in data.prefixes
                need("code", s, name, ok)


def check(root):
    data = Data(root)
    total, missing = {}, {}

    def need(kind, name, where, ok):
        total.setdefault(kind, set()).add(name)
        if not ok:
            missing.setdefault((kind, name), set()).add(where)

    for part in (effects, ui, file_refs, sounds, models, code):
        part(data, need)
    return total, missing


def show(title, items, everything):
    print(f"{title}: {len(items)}")
    kinds = {}
    for (kind, name), where in items.items():
        kinds.setdefault(kind, []).append((name, sorted(where)[0]))
    for kind, names in sorted(kinds.items()):
        print(f"  {kind}: {len(names)}")
        for name, where in sorted(names)[:None if everything else 40]:
            print(f"    {name}  <- {where}")


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    everything = "--all" in sys.argv
    if not args:
        sys.exit(__doc__)
    with ProcessPoolExecutor(len(args)) as pool:
        checked = list(pool.map(check, args))
    results = []
    for root, (total, missing) in zip(args, checked):
        print(f"== {root}: referred to " + ", ".join(f"{k} {len(v)}" for k, v in sorted(total.items())))
        results.append(missing)
    if len(results) == 1:
        show("Missing", results[0], everything)
    else:
        first, second = results[0], results[1]
        show("Missing in both", {k: v for k, v in first.items() if k in second}, everything)
        show("Missing only in the first", {k: v for k, v in first.items() if k not in second}, everything)
        show("Missing only in the second", {k: v for k, v in second.items() if k not in first}, everything)


if __name__ == "__main__":
    main()
