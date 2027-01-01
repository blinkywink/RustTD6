"""Whether the files setup made hold what the release's own clean setup made (docs/dev/SETUP_CASES.md).

tools/content_list.json.gz has a short fingerprint per file, of the content, not of the bytes, which differ between
computers (Windows against Linux, 2026-12-31: 28,231 of 77,164 files, all of them harmless):
- pictures: size, mode and pixels (Pillow's zlib-ng packs them otherwise on another computer);
- text: without line endings, and a shared texture's name (made from the picture's bytes) replaced by its fingerprint;
- packed files: what is inside, whatever they are packed as;
- calculated numbers (skin.bin, verts.bin, ...; those with decimals in text): apart from the rest, and only nearly. All of a
  file's make one number, a weighted sum, that may be off by what rounding can add up to. (Each rounded to a step instead,
  some would lie near an edge and fall either way; a Mac is off by up to 1e-4);
- the colour of a picture's invisible pixels doesn't count.
The last two cost time, so a file has two fingerprints where they matter, and only one that differs in the first is read again.
Setup compares at its end and "Repair RustTD6" by hand always, never an ordinary start.

    python content_check.py write <local_extracted> <list>      the list of a good install
    python content_check.py compare <local_extracted> <list>    what differs from it
"""
import gzip
import hashlib
import json
import math
import os
import re
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path[:0] = [str(Path(__file__).resolve().parent), str(Path(__file__).resolve().parent / "assets")]
import install_check  # noqa: E402

LIST = "content_list.json.gz"
SHARED = install_check.BY_CONTENT
SHARED_NAME = re.compile(rb"shared_textures/([0-9a-f]{64})(?=\.)")
TEXT = (".json", ".jsonl", ".xml", ".txt", "/none")
ROUNDED = ("/attach.bin", "/turns_anchor.bin", "/inner_anchor.bin", "/verts.bin", "/outline.bin", "/normals.bin", "/hull.bin")  # (skin.bin: on its own)
EXACT = ("decoded/", "decoded_mk/", "game/", "game_model/", "text/", "data/")  # the game's own data: read, not calculated
DECIMAL = re.compile(rb"(?<![\w.])-?\d+(?:\.\d+(?:[eE][-+]?\d+)?|[eE][-+]?\d+)(?![\w.])")  # (not in a file's name)
# About this computer or this run, or (bare_parts.json) naming a model that not every system makes.
NOT_COMPARED = {"relink_report.json", "relink_manifest.json", "known_paths.json", "hosted_data_applied.json", "models/bare_parts.json"}
MANY = 200  # that many different files aren't single bad ones: this computer, or its BTD6, makes them otherwise


def key_of(out, revision, root):
    """What a list is for: the BTD6 version and build, the steps' versions, the data pack. None: not known."""
    try:
        game = json.loads((Path(out) / "game_version.json").read_text(encoding="utf-8"))["display"]
        pack = json.loads((Path(root) / "tools/hosted_data.json").read_text(encoding="utf-8"))["sha256"]
    except (OSError, ValueError, KeyError, TypeError):
        return None
    return {"btd6": game, "steps": revision, "pack": pack}


def load(path):
    """The release's list, or {}."""
    try:
        data = json.loads(gzip.decompress(Path(path).read_bytes()))
        return data if isinstance(data, dict) and isinstance(data["files"], dict) else {}
    except (OSError, ValueError, EOFError, KeyError):
        return {}


def compared(name):
    return not name.rsplit("/", 1)[-1].startswith(".") and name not in NOT_COMPARED and not name.startswith(install_check.PLAY_MADE)


def _short(*parts):
    h = hashlib.blake2b(digest_size=6)
    for part in parts:
        h.update(part)
    return h.hexdigest()


def _nearly(array):
    """":<sum>:<how far off it may be>" of numbers: each times its own weight (0.5 to 1.5, either sign, by its place), so
    one changed, left out or swapped shows unless the change is as small as rounding."""
    import numpy as np
    x = np.clip(np.nan_to_num(np.asarray(array, "<f8").ravel(), nan=0), -1e9, 1e9)
    h = np.arange(1, x.size + 1, dtype=np.uint64) * np.uint64(0x9E3779B97F4A7C15)
    h = (h ^ (h >> np.uint64(32))) * np.uint64(0xD6E8FEB86659FD93)
    h ^= h >> np.uint64(32)
    weights = (0.5 + (h >> np.uint64(12)).astype("<f8") / 2.0**52) * np.where(h & np.uint64(1), 1, -1)
    off = 3e-4 * math.sqrt(x.size) + 3e-6 * math.sqrt(float(np.sum(x * x)))
    return f":{math.fsum((x * weights).tolist()):.6g}:{off:.2g}"


def same(value, listed):
    """Whether a file's second fingerprint is the list's: the same, or only its sum off, and by no more than rounding."""
    a, b = value.split(":"), listed.split(":")
    return a == b or len(a) == len(b) == 3 and a[0] == b[0] and abs(float(a[1]) - float(b[1])) <= max(float(a[2]), float(b[2]), 2e-5 * abs(float(a[1])))


class Contents:
    """The fingerprints of an install's files; one that hasn't changed since is not read again."""

    def __init__(self, out):
        self.out, self.exact, self.loose, self.stems = Path(out), {}, {}, {}

    def _read(self, name):
        data = (self.out / name).read_bytes()
        if name.endswith(".zst"):
            import zstandard
            data = zstandard.ZstdDecompressor().decompressobj().decompress(data)
        return data

    def _of(self, name, loose):
        """(fingerprint, names of shared textures in it), "" for a file that can't be read as what it is."""
        try:
            return self._content(name, loose)
        except Exception:  # noqa: BLE001  (whatever a decoder says of a broken file)
            return "", ()

    def _content(self, name, loose):
        whole = install_check.plain(name)
        if name.endswith(".png"):
            from PIL import Image
            with Image.open(self.out / name) as im:
                im.load()
                pixels = im.tobytes()
                if loose and im.mode in ("RGBA", "LA") and im.getextrema()[-1][0] == 0:  # (the colour of invisible pixels)
                    import numpy as np
                    seen = np.array(im)
                    seen[seen[..., -1] == 0] = 0
                    pixels = seen.tobytes()
                return _short(f"{im.mode}{im.size}{'half' if name.endswith('.half.png') else ''}".encode(), bytes(im.getpalette() or ()), pixels), ()
        if name.endswith((".dz", ".wz")):
            import delta_anims
            return _short(delta_anims.read_bytes(self.out / name)), ()
        data = self._read(name)
        if whole.endswith("/skin.bin") and data.startswith(b"RRSKIN01"):
            import skin_anims
            v, n, idx, w, mats = skin_anims.parse(data)
            if loose:
                import numpy as np
                return _short(str(mats.shape).encode(), idx.tobytes()) + _nearly(np.concatenate([a.ravel() for a in (v, n, w, mats)])), ()
            return _short(str(mats.shape).encode(), idx.tobytes(), *(a.tobytes() for a in (v, n, w, mats))), ()
        if loose and whole.endswith(ROUNDED) and len(data) % 4 == 0:
            import numpy as np
            return _short(str(len(data)).encode()) + _nearly(np.frombuffer(data, "<f4")), ()
        if whole.endswith("/_borders.json"):  # (a line per sprite; a repair adds them in another order)
            data = json.dumps(json.loads(data), sort_keys=True, indent=0).encode()
        if ("/" + whole).endswith(TEXT):
            data = data.replace(b"\r\n", b"\n")
            sums = ""
            if loose and not name.startswith(EXACT) and (numbers := DECIMAL.findall(data)):
                import numpy as np
                data, sums = DECIMAL.sub(b"#", data), _nearly(np.array(numbers, dtype="S").astype("<f8"))
            names = tuple(sorted({m.decode() for m in SHARED_NAME.findall(data)}))
            if names:
                return ((data, sums) if loose else data), names
            return _short(data) + sums, ()
        return _short(data), ()

    def read(self, found, progress=None, loose=False):
        """{name: fingerprint} of `found` ({name: (size, time)}): None for a text that names a shared texture which isn't
        what its name says (that one is the bad file, not every model that uses it)."""
        known = self.loose if loose else self.exact
        with ThreadPoolExecutor(min(6, max(2, (os.cpu_count() or 2) - 1))) as pool:
            # (Shared textures first, and a text at once after them: its bytes are not kept.)
            for shared in (False,) if loose else (True, False):
                part = [n for n in found if n.startswith(SHARED) == shared and known.get(n, (None,))[0] != found[n]]
                for i, (name, (value, names)) in enumerate(zip(part, pool.map(lambda n: self._finish(n, loose or shared), part, chunksize=16))):
                    known[name] = (found[name], value, names)
                    if progress and i % 2000 == 0:
                        progress(i, len(part))
                if shared:
                    self._shared(found)
        return {n: known[n][1] for n in found if n in known}

    def _finish(self, name, loose):
        value, names = self._of(name, loose)
        if not isinstance(value, str):
            texture = {n: self.stems.get(n) for n in names}
            if not all(texture.values()):
                return None, names
            value, sums = value if loose else (value, "")
            value = _short(SHARED_NAME.sub(lambda m: b"shared_textures/" + texture[m[1].decode()].encode(), value)) + sums
        return value, names

    def _shared(self, found):
        """{name without ending: fingerprint} of the shared textures; "" for a picture whose bytes aren't those of its name."""
        stems = {}
        for name in sorted(n for n in found if n.startswith(SHARED)):
            whole = install_check.plain(name)
            stem, kind = whole[len(SHARED):].split(".", 1)
            stems.setdefault(stem, []).append((kind, self.exact[name][1]))
        # (By its packed copy when it has one: whether its PNG stays beside that, for a shadow that is the same picture, depends
        # on the order of the disk, and nine maps counted as different on a Mac for it, 2026-12-31.)
        stems = {stem: [p for p in parts if p[0] == "bct"] or parts for stem, parts in stems.items()}
        new = {stem: _short(*(f"{k}{v};".encode() for k, v in parts)) if all(v for _, v in parts) else "" for stem, parts in stems.items()}
        # (A texture that changed: what names it is read anew.)
        other = {s for s in new.keys() | self.stems.keys() if new.get(s) != self.stems.get(s)}
        if self.stems:
            for known in (self.exact, self.loose):
                for name in [n for n, v in known.items() if other.intersection(v[2])]:
                    del known[name]
        self.stems = new


def make(out, found, record, key):
    """The list of a good install: {plain name: fingerprint}, and the shared textures' (their names say nothing elsewhere)."""
    contents, mine = Contents(out), {n: s for n, s in found.items() if n in record and compared(n)}
    values = contents.read(mine)
    loose = contents.read({n: s for n, s in mine.items() if not n.startswith(SHARED)}, loose=True)
    bad = sorted(n for n, v in values.items() if not v)
    if bad:
        raise ValueError(f"{len(bad)} files can't be read: {', '.join(bad[:5])}")
    return {"key": key, "files": {install_check.plain(n): values[n] + (v if v != values[n] else "") for n, v in sorted(loose.items())},
            "shared": sorted({v for n, v in values.items() if n.startswith(SHARED)})}


def write(path, data):
    Path(path).write_bytes(gzip.compress(json.dumps(data, separators=(",", ":")).encode(), mtime=0))


def differing(contents, found, listed, progress=None):
    """{name: fingerprint} of the files there are that hold something else than the list says. (Missing ones are
    install_check's; a file the list doesn't name isn't judged.)"""
    shared = set(listed.get("shared", ()))
    files = listed["files"]
    mine = {n: s for n, s in found.items() if compared(n) and (n.startswith(SHARED) or install_check.plain(n) in files)}
    values = contents.read(mine, progress)
    wrong = {n: v for n, v in values.items() if n.startswith(SHARED) and v not in shared}
    bad_stems = {install_check.plain(n)[len(SHARED):].split(".", 1)[0] for n in wrong}
    other = {n: mine[n] for n, v in values.items() if not n.startswith(SHARED) and v != files[install_check.plain(n)][:12]}
    for name, value in contents.read(other, loose=True).items():
        if value is None or not same(value, files[install_check.plain(name)][12:] or files[install_check.plain(name)]):
            # (Only the texture it names is wrong: then that one is the bad file.)
            if value is None or bad_stems.intersection(contents.loose[name][2]):
                continue
            wrong[name] = value
    return wrong


def main():
    what, out, path = sys.argv[1:4]
    import extract_all
    out = Path(out)
    found = install_check.scan(out, extract_all.GENERATED_FOLDERS, [n for n in extract_all.GENERATED_FILES if not n.startswith(".")])
    if what == "write":
        record = install_check.load(out / install_check.RECORD)
        data = make(out, found, record, key_of(out, extract_all.asset_revision(), Path(__file__).resolve().parents[1]))
        write(path, data)
        print(f"{len(data['files'])} files, {len(data['shared'])} shared textures, {Path(path).stat().st_size} bytes, {data['key']}")
    else:
        wrong = differing(Contents(out), found, load(path))
        print(f"{len(wrong)} of {len(found)} files differ")
        for name in sorted(wrong)[:int(sys.argv[4]) if len(sys.argv) > 4 else 20]:
            print("  ", name)


if __name__ == "__main__":
    main()
