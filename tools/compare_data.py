"""Compares two local_extracted folders by content (an updated install against a fresh one):
  python -I tools/compare_data.py <updated> <fresh>
A file packed as X.zst counts as X. Prints what each lacks and what differs, with counts."""
import collections, hashlib, os, sys

# The player's own files, and records of when and how long a setup ran.
SKIP_TOP = ("_bundle_cache", "saved-games", "online")
SKIP_FILES = ("tower-xp", "settings", "local-profile", "player-name", ".extract")


def files(root):
    out = {}
    for d, dirs, names in os.walk(root):
        if d == root:
            dirs[:] = [x for x in dirs if x not in SKIP_TOP]
            names = [n for n in names if not n.startswith(SKIP_FILES)]
        for f in names:
            rel = os.path.relpath(os.path.join(d, f), root).replace("\\", "/")
            out[rel[:-4] if rel.endswith(".zst") else rel] = rel
    return out


def digest(path):
    """The content's hash, unpacked in pieces (some files are hundreds of MB unpacked)."""
    h = hashlib.sha256()
    with open(path, "rb") as f:
        if path.endswith(".zst"):
            import zstandard
            f = zstandard.ZstdDecompressor().stream_reader(f, read_across_frames=True)
        while block := f.read(1 << 20):
            h.update(block)
    return h.digest()


def same(a, b):
    """Raw bytes first: most files are byte for byte the same, packed or not."""
    if a.endswith(".zst") == b.endswith(".zst") and os.path.getsize(a) == os.path.getsize(b):
        with open(a, "rb") as x, open(b, "rb") as y:
            while True:
                block = x.read(1 << 20)
                if block != y.read(1 << 20):
                    break
                if not block:
                    return True
    return digest(a) == digest(b)


def main(updated, fresh):
    new, ref = files(updated), files(fresh)
    both = sorted(new.keys() & ref.keys())
    differ = [k for k in both if not same(os.path.join(updated, new[k]), os.path.join(fresh, ref[k]))]
    for what, names in (("only fresh (an update lacks)", ref.keys() - new.keys()),
                        ("only updated (left over)", new.keys() - ref.keys()), ("contents differ", differ)):
        top = collections.Counter(n.split("/")[0] for n in names)
        print(f"{what}: {len(names)} {dict(top.most_common(8))}")
        for n in sorted(names)[:15]:
            print("   ", n)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
