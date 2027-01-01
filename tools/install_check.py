"""What a healthy install holds, and what is wrong with this one (docs/dev/SETUP_CASES.md).

The record (local_extracted/.extract_files.json) maps every generated file to [step, size]; setup
writes it as it goes. The release list (tools/install_list.json.gz) maps names to steps for one BTD6
build. Neither holds anything of the game's but file names and sizes. The sums (.extract_sums) are this
machine's too: each file's checksum, size and time when setup last finished, for a file changed since.
"""
import gzip
import json
import os
import stat
import sys
import zlib
from pathlib import Path

RECORD = ".extract_files.json"
LIST = "install_list.json.gz"
KEY = ".extract_list_key"  # setup leaves what the list made from this install is for
SUMS = ".extract_sums"  # a line per file: its CRC-32, size, time (ns) and name (launcher/src/healthy.rs reads and updates it)
DAMAGED = ".extract_damaged"  # names whose contents the launcher found changed, for setup to make again
WRITERS = ".extract_writers.json"  # {plain name: [steps]} of the files more than one step writes, the first one first
RUNNING = ".extract_running"  # the step that runs: still there at the next start, that step was cut short
UNFINISHED = (".tmp", ".pending")
# Windows and macOS keep a folder's old spelling when setup writes it under a new one
# (effects/StompFx, now StompFX): there, names are compared without regard to capitals.
FOLDS = sys.platform in ("win32", "darwin")


def is_link(path):
    """A symlink or a Windows junction: never followed."""
    try:
        info = os.lstat(path)
    except OSError:
        return False
    return stat.S_ISLNK(info.st_mode) or bool(getattr(info, "st_file_attributes", 0) & 0x400)


def scan(out, folders, files, unfinished=False):
    """{relative name: (size, mtime_ns)} of the generated files that exist."""
    found = {}

    def walk(folder, prefix):
        try:
            entries = list(os.scandir(folder))
        except (FileNotFoundError, NotADirectoryError):
            return
        for entry in entries:
            if entry.is_symlink() or getattr(entry.stat(follow_symlinks=False), "st_file_attributes", 0) & 0x400:
                continue
            if entry.is_dir(follow_symlinks=False):
                walk(entry.path, f"{prefix}{entry.name}/")
            elif unfinished or not entry.name.endswith(UNFINISHED):
                info = entry.stat(follow_symlinks=False)
                found[prefix + entry.name] = (info.st_size, info.st_mtime_ns)

    for name in folders:
        root = Path(out) / name
        if root.is_dir() and not is_link(root):
            walk(root, name + "/")
    for name in files:
        path = Path(out) / name
        if path.is_file():
            info = path.stat()
            found[name] = (info.st_size, info.st_mtime_ns)
    return found


def plain(name):
    """The name a packed or halved file stands for."""
    # (Animations are stored .dz or .wz, whichever came out; both are healthy.)
    if name.endswith((".dz", ".wz")):
        name = name[:-3]
    while name.endswith(".zst"):
        name = name[:-4]
    return name[:-9] + ".png" if name.endswith(".half.png") else name


# What the game and the mod tools write in the data folders while playing: never extra (also
# launcher/src/healthy.rs).
PLAY_MADE = ("game/game_mk.", "game/mk_items.json", "game/mk/", "game_model/mod_editor/")


def same(name):
    """What two names of one file of this system have in common."""
    return plain(name).casefold() if FOLDS else plain(name)


def note_step(record, before, after, step, rewrites=False, writers=None):
    """Records what `step` left behind. A step over everything (`rewrites`: packing, sharing,
    finishing) doesn't take a file from the step that made it: that one is the one to run again."""
    made_by = {plain(name): entry[0] for name, entry in record.items()} if rewrites or writers is not None else {}
    # (Also one it found unpacked, which the record still has as packed: a model made again in a setup that had been stopped
    # left its old .bct.zst there, no step could make that, and setup ended with an error each time; a Mac, 2026-12-31.)
    for name in [n for n in record if n not in after and not unpacked(n, after) and (n in before or unpacked(n, before))]:
        del record[name]
    for name, (size, mtime) in after.items():
        if before.get(name) == (size, mtime):
            continue
        first = made_by.get(plain(name), step)
        record[name] = [first if rewrites else step, size]
        if writers is not None and not rewrites and (first != step or plain(name) in writers):
            steps = writers.setdefault(plain(name), [first])
            if step not in steps:
                steps.append(step)


def adopt(out, record, found, since, step):
    """After a run cut short in `step`, which began at `since` (ns): the files it had rewritten whole by then are healthy,
    though not as the record has them. Counted as damaged, thousands were deleted and made again (2026-12-31). Returns
    the names whose record changed."""
    here = {}
    for name, (size, time) in found.items():
        if size and time >= since:
            here.setdefault(plain(name), []).append(name)

    def whole(name):
        if name.endswith(".json"):
            try:
                json.loads((Path(out) / name).read_bytes())
                return True
            except (OSError, ValueError):
                return False
        return name.endswith((".dz", ".wz"))  # (word_anims.py: written beside the old one, then renamed)

    def shared(name):
        """A model's texture that finish moved to models/shared_textures: its model names it no more."""
        folder = (Path(out) / name).parent
        texts = [(folder.parent / n).read_text(encoding="utf-8") for n in ("meta.json", "rig.json") if (folder.parent / n).is_file()]
        return folder.name == "tex" and bool(texts) and not any(f'"tex/{Path(name).name}"' in t for t in texts)

    changed = []
    for name in [n for n, entry in record.items() if found.get(n, (None,))[0] != entry[1] and not unpacked(n, found)]:
        now = next((n for n in sorted(here.get(plain(name), []), key=lambda n: n != name) if whole(n)), None)
        if now is not None:
            record[now] = [record.pop(name)[0], found[now][0]]
            changed.append(now)
        elif name.endswith(".png") and name not in found and (
                step == "pack_storage" and any(found.get(name[:-4] + end, (0,))[0] for end in (".bct", ".bct.zst"))
                or step == "finish" and shared(name)):
            del record[name]
    return changed


def unpacked(name, found):
    """Whether a packed file of the record lies there unpacked: setup unpacks everything first and packs it again at its
    end, so one that stopped in between has all its files (pack_storage.py replaces each only when it is whole)."""
    return name.endswith(".zst") and name not in found and found.get(name[:-4], (0,))[0] > 0


def keep_unpacked(record, found):
    """After every step has run: what still isn't packed stays so, under the step that made it."""
    for name in [n for n in record if unpacked(n, found)]:
        step = record.pop(name)[0]
        record.setdefault(name[:-4], [step, found[name[:-4]][0]])


def rewritten(record, before, after):
    """After the hosted pack is laid over an install: the files it removed leave the record, the ones
    it rewrote keep their step and take their new size."""
    for name in list(record):
        if name in before and name not in after:
            del record[name]
        elif name in after and before.get(name) != after[name]:
            record[name][1] = after[name][0]
    # (Files the pack itself added are this install's own, not extras.)
    for name, (size, _) in after.items():
        if name not in before and name not in record:
            record[name] = ["hosted_data", size]


def crc(path):
    total = 0
    with open(path, "rb", buffering=0) as f:
        while block := f.read(1 << 20):
            total = zlib.crc32(block, total)
    return total


def load_sums(out):
    """{name: (crc, size, time)}, {} without the file."""
    sums = {}
    try:
        with open(Path(out) / SUMS, encoding="utf-8") as f:
            for line in f:
                total, size, time, name = line.rstrip("\n").split(" ", 3)
                sums[name] = (int(total, 16), int(size), int(time))
    except (OSError, ValueError):
        return {}
    return sums


def write_sums(out, found, record, only=None):
    """The checksums of the record's files as they are now. A file whose size and time are the ones
    already noted is not read again; with `only`, no other file's line changes."""
    from concurrent.futures import ThreadPoolExecutor
    old = load_sums(out)
    new = {name: old[name] for name in (record if only is None else old) if name in found and name in old}
    todo = [name for name in (record if only is None else only)
            if name in record and name in found and new.get(name, (0, -1, -1))[1:] != found[name]]

    def one(name):
        try:
            return name, crc(Path(out) / name)
        except OSError:
            return name, None  # (In use: no line, so only its size is checked.)

    with ThreadPoolExecutor(min(8, os.cpu_count() or 1)) as pool:
        for name, total in pool.map(one, todo, chunksize=1):
            if total is None:
                new.pop(name, None)
            else:
                new[name] = (total, *found[name])
    pending = Path(out) / (SUMS + ".pending")
    with open(pending, "w", encoding="utf-8", newline="\n") as f:
        f.writelines(f"{total:08x} {size} {time} {name}\n" for name, (total, size, time) in sorted(new.items()))
    os.replace(pending, Path(out) / SUMS)
    return len(todo)


def changed_contents(out, found, record):
    """{step: [names]} of the files the launcher found with other contents than setup gave them."""
    bad = {}
    try:
        names = (Path(out) / DAMAGED).read_text(encoding="utf-8").splitlines()
    except (OSError, ValueError):
        return bad
    for name in names:
        if name in found and name in record:
            bad.setdefault(record[name][0], []).append(name)
    return bad


def load(path):
    try:
        data = json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}
    return data if isinstance(data, dict) else {}


def load_list(path, build, key="files"):
    """The release list's {name: step} when it was made from this BTD6 build, else {}. With key
    "empty", the names a healthy install has empty."""
    try:
        data = json.loads(gzip.decompress(Path(path).read_bytes()))
    except (OSError, ValueError, EOFError):
        return {}
    return data.get(key, {}) if data.get("build") == build else {}


def left_out(out):
    """The data files setup made that its data pack lacks and so removed again (data_pack.fetch notes
    them). None: not known (an older setup, or no pack was applied)."""
    try:
        names = json.loads((Path(out) / "hosted_data_applied.json").read_text(encoding="utf-8")).get("left_out")
    except (OSError, ValueError, AttributeError):
        return None
    return None if names is None else set(names)


def not_everywhere():
    """The names of tools/not_everywhere.txt: made on some systems only."""
    text = Path(__file__).with_name("not_everywhere.txt").read_text(encoding="utf-8")
    return [line for line in text.splitlines() if line and not line.startswith("#")]


def write_list(path, build, record, writers=None):
    data = {"writers": writers or {}, "elsewhere": sorted(set(not_everywhere()) & set(record)), "build": build, "files": {name: entry[0] for name, entry in sorted(record.items())},
            "empty": sorted(name for name, entry in record.items() if not entry[1])}
    Path(path).write_bytes(gzip.compress(json.dumps(data, separators=(",", ":")).encode(), mtime=0))


def seeded(found, listed, empty):
    """The record of an install made before there was one: the listed files as they are now, an empty
    one that shouldn't be marked damaged. (One cut short before this can't be told from names alone.)"""
    return {name: [listed[name], size if size or name in empty else -1]
            for name, (size, _) in found.items() if name in listed}


def extras(found, listed):
    """Generated files a fresh install wouldn't have ([] without a list)."""
    if not listed:
        return []
    have = {same(name) for name in listed}
    return sorted(n for n in found if same(n) not in have and not n.startswith(".") and n != "hosted_data_applied.json")


def tidy(out, folders, found, record, listed, share=0.02):
    """Removes the files under `folders` that neither the release list nor this install's record
    knows, and the folders that leaves empty. `found`: scan() of them. Nothing without both a list and
    a record, or when more than `share` of all files would go (then something else is wrong).
    Returns (names removed, names kept back). Links are not in `found` and are never followed."""
    if not record or not listed or is_link(out):
        return [], []
    known = {same(name) for name in listed} | {same(name) for name in record}
    stale = sorted(n for n in found if "/" in n and n.split("/", 1)[0] in folders
                   and n != "hosted_data_applied.json" and not n.startswith(PLAY_MADE) and same(n) not in known)
    if len(stale) > share * len(found):
        return [], stale
    removed = []
    for name in stale:
        try:
            os.unlink(Path(out) / name)
            removed.append(name)
        except OSError:
            pass  # (In use or protected: the next run tries again.)
    # (Folders with nothing known in them, deepest first; rmdir only ever takes an empty one.)
    used = {name.rsplit("/", i)[0] for name in known for i in range(1, name.count("/") + 1)}
    for name in folders:
        root = Path(out) / name
        if not root.is_dir() or is_link(root):
            continue
        for here, dirs, _ in os.walk(root, topdown=False, followlinks=False):
            for folder in dirs:
                path = Path(here) / folder
                relative = path.relative_to(out).as_posix()
                if (relative.casefold() if FOLDS else relative) not in used and not is_link(path):
                    try:
                        path.rmdir()
                    except OSError:
                        pass
    return removed, []


# Named after their content, which isn't the same on every system (the colour of invisible pixels): the list's names say
# nothing about another computer's, only its own record does (also launcher/src/healthy.rs).
BY_CONTENT = "models/shared_textures/"


def problems(found, record, listed):
    """{step: [names]} of files missing, or of another size than setup made them (emptied, cut short)."""
    bad = {}
    for name, (step, size) in record.items():
        if (name not in found or found[name][0] != size) and not unpacked(name, found):
            bad.setdefault(step, []).append(name)
    have = {same(name) for name in found} | {same(name) for name in record}
    for name, step in listed.items():
        if same(name) not in have and not name.startswith(BY_CONTENT):
            bad.setdefault(step, []).append(name)
    return bad


def main(args):
    """python tools/install_check.py write <local_extracted> [list]           (from a fresh setup; fails when its
                                          data pack lacks a file setup makes; --trial after the list: only says so)
    python tools/install_check.py stale <local_extracted> [list]           (fails on a file the list lacks)"""
    out = Path(args[1])
    record = load(out / RECORD)
    default = Path(__file__).resolve().parent / LIST
    if args[0] == "write" and record:
        lacks = left_out(out)
        if lacks is None or lacks:
            print("not known whether the data pack has every file setup makes: make a clean setup with these tools" if lacks is None
                  else f"the data pack lacks {len(lacks)} file(s) setup makes: publish a new one first" + "".join(f"\n  {n}" for n in sorted(lacks)[:40]))
            if "--trial" not in args:
                return 1
        write_list(args[2] if len(args) > 2 else default, (out / KEY).read_text(encoding="utf-8"), record, load(out / WRITERS))
        print(f"{len(record)} files listed")
        return 0
    if args[0] == "stale" and record:
        data = json.loads(gzip.decompress(Path(args[2] if len(args) > 2 else default).read_bytes()))
        unknown = sorted(set(record) - set(data["files"]))
        print(f"{len(unknown)} files the release list doesn't know" + "".join(f"\n  {n}" for n in unknown[:20]))
        return 1 if unknown else 0
    print(main.__doc__)
    return 2


if __name__ == "__main__":
    import sys
    sys.exit(main(sys.argv[1:]))
