"""Reads BTD6's catalog.bin (Unity Addressables' binary catalog, version 2; read-only): every key's exact
assets, by their full path in the game's project.

Before (catalog_guids.py, catalog_audio.py) a GUID gave a file name found by scanning, one entry off for the GUIDs that
have a name key too (1,611 of 8,225 prefabs), and the path was then the first of the same-named ones.

Layout: header [magic, version, keys, ...] (u32); keys: [key object, locations] offset pairs, an array's byte length
in the u32 before it; key object [type, value]; a location [primary key, internal id, provider, dependencies, ...].
A string's top bit says UTF-16, the next one that it is a chain of [part, next] pairs, last part first.
"""
import json
import re
import struct
from pathlib import Path

MAGIC, VERSION, NONE = 0x0de38942, 2, 0xffffffff
GUID = re.compile("[0-9a-f]{32}")


class UnknownCatalog(ValueError):
    pass


class Catalog:
    def __init__(self, data):
        self.d = data
        if len(data) < 12 or self.u(0) != MAGIC or self.u(4) != VERSION:
            raise UnknownCatalog("catalog.bin isn't a version 2 Addressables catalog")

    def u(self, o):
        return struct.unpack_from("<I", self.d, o)[0]

    def array(self, o):
        return struct.unpack_from(f"<{self.u(o - 4) // 4}I", self.d, o)

    def plain(self, i):
        o = i & 0x3fffffff
        raw = self.d[o:o + self.u(o - 4)]
        return raw.decode("utf-16-le" if i & 0x80000000 else "ascii")

    def string(self, i, sep="/"):
        if i == NONE:
            return None
        if not i & 0x40000000:
            return self.plain(i)
        parts, o = [], i & 0x3fffffff
        while True:
            part, following = self.u(o), self.u(o + 4)
            parts.append(self.plain(part))
            if following == NONE:
                return sep.join(reversed(parts))
            o = following & 0x3fffffff

    def key(self, o):
        """A key object's string (None for another kind of key): its value is [string, separator]."""
        value = self.u(o + 4)
        try:
            sep = self.d[value + 4:value + 5].decode("ascii")
            return self.string(self.u(value), sep if sep and sep != "\0" else "/")
        except (struct.error, UnicodeDecodeError, IndexError):
            return None

    def entries(self):
        """(key, [each location's internal id]) of every key, in the catalog's order."""
        table = self.array(self.u(8))
        for k, l in zip(table[::2], table[1::2]):
            yield self.key(k), [self.string(self.u(loc + 4)) for loc in self.array(l)]


def guid_paths(data):
    """{guid: [its assets' full paths, the catalog's order]}. Raises UnknownCatalog for another format."""
    out = {}
    try:
        for key, ids in Catalog(data).entries():
            if key and GUID.fullmatch(key):
                out[key] = list(dict.fromkeys(i for i in ids if i))
    except (struct.error, UnicodeDecodeError, MemoryError) as error:
        raise UnknownCatalog(f"catalog.bin can't be read as version 2: {error}") from error
    if not out:
        raise UnknownCatalog("catalog.bin names no assets by GUID")
    return out


def named(path, extensions):
    """{guid: file name} of the assets with these extensions, or None when the catalog has another format (the
    callers then scan it as before)."""
    try:
        paths = guid_paths(Path(path).read_bytes())
    except UnknownCatalog as error:
        print("WARNING", error, "- names found by scanning it", flush=True)
        return None
    ends = tuple("." + e for e in extensions)
    return {g: p[0].rsplit("/", 1)[-1] for g, p in paths.items() if p[0].endswith(ends)}


class AssetPaths:
    """Which of several same-named assets one GUID means (local_extracted/catalog_paths.json)."""

    def __init__(self, root="local_extracted"):
        file = Path(root) / "catalog_paths.json"
        self.of = json.loads(file.read_text(encoding="utf-8")) if file.is_file() else {}
        self.unsure = {}

    def only(self, guids, candidates, path=lambda c: c):
        """The candidates the catalog names for these GUIDs; all of them when it names none (then, with more than
        one, the caller's order decides: counted in `unsure`)."""
        candidates = list(candidates)
        exact = {p for g in ([guids] if isinstance(guids, str) or guids is None else guids) for p in self.of.get(g, ())}
        kept = [c for c in candidates if path(c) in exact]
        if not kept and len(candidates) > 1:
            self.unsure[path(candidates[0])] = len(candidates)
        return kept or candidates


if __name__ == "__main__":
    import sys
    try:
        found = guid_paths(Path(sys.argv[1]).read_bytes())
    except UnknownCatalog as error:
        print("WARNING", error, "- same-named assets are picked by folder", flush=True)
        found = {}
    Path(sys.argv[2]).write_text(json.dumps(found, indent=0), encoding="utf-8")
    print(len(found), "guid -> path")
