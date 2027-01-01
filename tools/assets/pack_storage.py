"""Losslessly pack the big runtime assets with zstd: *.bct textures, effect.json, motion.json and the mesh/skin .bin files.

    python -I tools/assets/pack_storage.py <local_extracted>            pack (verified, atomic)
    python -I tools/assets/pack_storage.py --unpack <local_extracted>   restore the originals

Each file X becomes X.zst (a plain zstd frame with a content checksum); X is removed only after
the packed copy decompressed to the same bytes (BLAKE2). A file that doesn't shrink stays as is.
Model texture PNGs of maps and shared_textures whose .bct is drawn are left out (a big map texture keeps
<name>.half.png, the image windows up to 2048 px wide draw); they come back only by re-exporting.
Hard-linked copies (link_duplicates.py) are packed once and the .zst is linked the same way.
The renderer reads X.zst when X is missing (renderer/src/packed.rs), so nothing else changes:
paths, bytes after decoding and what is drawn stay identical. The marker file .packed_storage
tells the extraction driver to unpack first, because exporters read and overwrite the originals.
"""
import argparse
import json
import os
import shutil
import sys
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

PROGRESS_PREFIX = "@@RRBTD6_PROGRESS "


def emit_progress(done, total, label):
    if total > 0:
        print(PROGRESS_PREFIX + json.dumps({"done": done, "total": total, "label": label}), flush=True)

import zstandard

LEVEL = 19
MIN_SIZE = 4096
MARKER = ".packed_storage"
NAMES = ("effect.json", "motion.json", "skin.bin", "verts.bin", "idx.bin", "outline.bin", "colors.bin", "normals.bin")


def wanted(rel):
    """rel: the path under the install root, '/'-separated. Never a packed file: decoded/ takes every
    name, so a second pack over a packed tree made X.zst.zst."""
    if rel.endswith(".zst"):
        return False
    parts = rel.split("/")
    name = parts[-1]
    return (name.endswith(".bct") or name in NAMES or parts[0] == "decoded"   # decoded: setup's analysis data
            or rel == "game/game_mk.json")


def is_packed(rel):
    """A file this packed: X.zst, or X.zst.zst from a second pack before wanted() refused it."""
    if not rel.endswith(".zst"):
        return False
    while rel.endswith(".zst"):
        rel = rel[:-4]
    return wanted(rel)


def walk(root, base, pred):
    for dp, _dn, fn in os.walk(base):
        for f in fn:
            rel = (Path(dp) / f).relative_to(root).as_posix()
            if pred(rel):
                yield Path(dp) / f


def groups(files):
    """Hard-linked paths grouped (one entry per inode)."""
    by = {}
    for p in files:
        if p.is_symlink():
            continue
        s = p.stat()
        by.setdefault((s.st_dev, s.st_ino) if s.st_nlink > 1 else p, []).append(p)
    return list(by.values())


def link_or_copy(src, dst):
    tmp = dst.with_name(dst.name + ".tmp")
    try:
        tmp.unlink()
    except OSError:
        pass
    try:
        os.link(src, tmp)
    except OSError:
        tmp.write_bytes(Path(src).read_bytes())
    os.replace(tmp, dst)


def unpacks_to(packed, data):
    """Whether `packed` holds exactly `data`, unpacked a piece at a time (never a second copy of a big file)."""
    at, view = 0, memoryview(data)
    with zstandard.ZstdDecompressor().stream_reader(packed) as reader:
        while piece := reader.read(1 << 20):
            if view[at:at + len(piece)] != piece:
                return False
            at += len(piece)
    return at == len(data)


def pack_one(paths):
    first = paths[0]
    data = first.read_bytes()
    if len(data) < MIN_SIZE:
        return 0, 0
    packed = zstandard.ZstdCompressor(level=LEVEL, write_checksum=True, write_content_size=True).compress(data)
    if len(packed) >= len(data):
        return 0, 0
    if not unpacks_to(packed, data):
        raise ValueError(f"packed copy of {first} did not verify")
    target = first.with_name(first.name + ".zst")
    tmp = target.with_name(target.name + ".tmp")
    tmp.write_bytes(packed)
    os.replace(tmp, target)
    for p in paths[1:]:
        link_or_copy(target, p.with_name(p.name + ".zst"))
    for p in paths:
        p.unlink()
    return len(data) * len(paths), len(packed) * (1 if len(paths) > 1 else 1)


def unpack_one(paths):
    first = paths[0]
    orig = first.with_name(first.name[:-4])
    data = zstandard.ZstdDecompressor().decompress(first.read_bytes(), max_output_size=1 << 31)
    tmp = orig.with_name(orig.name + ".tmp")
    tmp.write_bytes(data)
    os.replace(tmp, orig)
    for p in paths[1:]:
        o = p.with_name(p.name[:-4])
        link_or_copy(orig, o)
    for p in paths:
        p.unlink()
    return len(data)


def bct_dims(png):
    """(width, height) from the .bct (or its .zst) beside a PNG, else None."""
    bct = png.with_suffix(".bct")
    try:
        if bct.exists():
            with bct.open("rb") as f:
                head = f.read(20)
        else:
            with Path(str(bct) + ".zst").open("rb") as f:
                head = zstandard.ZstdDecompressor().stream_reader(f).read(20)
    except OSError:
        return None
    if len(head) < 20 or head[:4] != b"RBCT":
        return None
    return int.from_bytes(head[12:16], "little"), int.from_bytes(head[16:20], "little")


def half_pixels(im):
    """The renderer's half_size (render3d.rs): the mean of each 2x2 block of RGBA8, rounded half up."""
    import numpy as np
    x = np.asarray(im.convert("RGBA")).astype(np.uint32)
    return ((x[0::2, 0::2] + x[1::2, 0::2] + x[0::2, 1::2] + x[1::2, 1::2] + 2) // 4).astype(np.uint8)


def drop_png(paths):
    """Remove a model texture PNG whose .bct is what the renderer draws. A big map texture keeps its
    half-size image (<name>.half.png) for windows up to 2048 px wide, which draw that instead.
    Returns bytes freed (0: kept)."""
    import numpy as np
    from PIL import Image
    # (The renderer reads a shadow's PNG: those names stay, whichever of them the disk lists first. On Linux the map editor pets'
    # are one file with a shared texture, and that name goes as it does on Windows.)
    shadows, paths = [p for p in paths if p.name.startswith("shadow")], [p for p in paths if not p.name.startswith("shadow")]
    if not paths:
        return 0
    png = paths[0]
    dims = bct_dims(png)
    if dims is None:
        return 0
    with png.open("rb") as f:
        head = f.read(26)
    if head[:8] != bytes([137, 80, 78, 71, 13, 10, 26, 10]) or head[24] != 8:      # 8 bits per channel only (the renderer decodes to RGBA8)
        return 0
    with Image.open(png) as im:
        if im.size != dims or im.mode not in ("RGB", "RGBA", "L", "LA", "P"):
            return 0
        im.load()
        big_map = png.parent.name != "shared_textures" and dims[0] > 2048 and dims[1] > 1024
        half = half_pixels(im) if big_map else None
    freed = png.stat().st_size * len(paths)
    if big_map:
        target = png.with_suffix(".half.png")
        tmp = target.with_name(target.name + ".tmp")
        Image.fromarray(half, "RGBA").save(tmp, format="PNG", compress_level=9)
        with Image.open(tmp) as back:
            back.load()
            same = back.mode == "RGBA" and np.array_equal(np.asarray(back), half)
        if not same:
            tmp.unlink()
            return 0
        os.replace(tmp, target)
        for p in paths[1:]:
            link_or_copy(target, p.with_suffix(".half.png"))
        freed -= target.stat().st_size * len(paths)
    for p in paths:
        p.unlink()
    return 0 if shadows else freed


def drop_pngs(root, threads, report=False):
    base = root / "models"
    if not base.is_dir():
        return 0, 0
    def in_scope(rel):
        parts = rel.split("/")
        return (rel.endswith(".png") and not rel.endswith(".half.png") and len(parts) >= 3
                and parts[0] == "models" and (parts[1].startswith("map_") or parts[1] == "shared_textures"))
    gs = groups(walk(root, base, in_scope))
    freed = n = 0
    step = max(1, len(gs) // 20)
    with ThreadPoolExecutor(max(1, threads // 2)) as ex:
        for idx, r in enumerate(ex.map(drop_png, gs), 1):
            if r:
                n += 1
                freed += r
            if report and (idx % step == 0 or idx == len(gs)):
                emit_progress(900 + idx * 100 // len(gs), 1000, f"cleaning PNGs ({idx}/{len(gs)})")
    return n, freed


def hard_disk(path):
    """Whether `path` is on a spinning disk (False when the system doesn't say; Macs setup runs on have SSDs)."""
    path = os.path.abspath(path)
    try:
        if os.name == "nt":
            import ctypes
            from ctypes import wintypes
            k = ctypes.WinDLL("kernel32", use_last_error=True)
            k.CreateFileW.restype = wintypes.HANDLE
            k.CreateFileW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, wintypes.LPVOID, wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE]
            k.DeviceIoControl.argtypes = [wintypes.HANDLE, wintypes.DWORD, wintypes.LPVOID, wintypes.DWORD, wintypes.LPVOID, wintypes.DWORD,
                                          ctypes.POINTER(wintypes.DWORD), wintypes.LPVOID]
            k.CloseHandle.argtypes = [wintypes.HANDLE]
            disk = k.CreateFileW("\\\\.\\" + os.path.splitdrive(path)[0], 0, 3, None, 3, 0, None)
            if disk in (None, wintypes.HANDLE(-1).value):
                return False
            try:
                # IOCTL_STORAGE_QUERY_PROPERTY, StorageDeviceSeekPenaltyProperty: needs no rights.
                ask, answer, got = (ctypes.c_uint32 * 3)(7, 0, 0), (ctypes.c_uint8 * 12)(), wintypes.DWORD()
                ok = k.DeviceIoControl(disk, 0x2D1400, ask, 12, answer, 12, ctypes.byref(got), None)
                return bool(ok and got.value >= 9 and answer[8])
            finally:
                k.CloseHandle(disk)
        if sys.platform.startswith("linux"):
            dev = os.stat(path).st_dev
            block = Path(f"/sys/dev/block/{os.major(dev)}:{os.minor(dev)}").resolve()
            for folder in (block, block.parent):      # (a partition: its disk's)
                if (folder / "queue/rotational").is_file():
                    return (folder / "queue/rotational").read_text().strip() == "1"
    except (OSError, AttributeError, ValueError):
        pass
    return False


def default_threads(root):
    """zstd compresses outside Python's lock, so every thread counts, up to one core left free; each needs up to
    ~160 MB (level 19). A spinning disk keeps the 4 it always had: more would only make it seek."""
    if hard_disk(root):
        return 4
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from model_batch import available_memory
    return max(4, min(12, (os.cpu_count() or 4) - 1, (available_memory() - (2 << 30)) // (160 << 20)))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("root")
    ap.add_argument("--unpack", action="store_true")
    ap.add_argument("--threads", type=int, default=0, help="0: as many as the processor and the free memory allow")
    ap.add_argument("--sub", action="append", help="only these folders under root (decoded, game); the marker stays as it is")
    args = ap.parse_args()
    args.threads = args.threads or default_threads(args.root)
    root = Path(args.root)
    bases = [root / b for b in args.sub] if args.sub else [root]
    if args.unpack:
        total = count = 0
        for _ in range(3):      # until no packed file is left (a scan can miss a file written meanwhile)
            gs = groups(p for b in bases for p in walk(root, b, is_packed))
            if not gs:
                break
            with ThreadPoolExecutor(args.threads) as ex:
                total += sum(ex.map(unpack_one, gs))
            count += len(gs)
        if not args.sub:
            try:
                (root / MARKER).unlink()
            except OSError:
                pass
        print(f"unpacked {count} files ({total / 1e9:.2f} GB)", flush=True)
        return
    if not args.sub:
        # Rebuilt from decoded/ by every Monkey Knowledge build (build_mk.py) and read by nothing else.
        shutil.rmtree(root / "decoded_mk_engine", ignore_errors=True)
    gs = groups(p for b in bases for p in walk(root, b, wanted))
    # The few big files on threads of their own from the start: few at once (each is held whole, with its
    # packed copy), and none left to run alone at the end.
    big = [paths[0].stat().st_size >= 16 << 20 for paths in gs]
    raw = packed = n = 0
    scale = 1000 if args.sub else 900
    step = max(1, len(gs) // 100)
    with ThreadPoolExecutor(args.threads) as ex, ThreadPoolExecutor(max(1, args.threads // 4)) as few:
        jobs = [(few if b else ex).submit(pack_one, paths) for paths, b in zip(gs, big)]
        for idx, job in enumerate(as_completed(jobs), 1):
            try:
                r, p = job.result()
            except BaseException:
                for other in jobs:      # (a full disk: stop at once, not after every other file)
                    other.cancel()
                raise
            if r:
                n += 1
                raw += r
                packed += p
            if idx % step == 0 or idx == len(gs):
                emit_progress(idx * scale // len(gs), 1000, f"packing files ({idx}/{len(gs)})")
    if n or not args.sub:
        (root / MARKER).write_text("1")
    if not args.sub:
        dropped, freed = drop_pngs(root, args.threads, report=True)
        print(f"left out {dropped} PNGs that their .bct replaces ({freed / 1e6:.0f} MB)", flush=True)
    print(f"packed {n} files: {raw / 1e9:.2f} GB -> {packed / 1e9:.2f} GB", flush=True)


if __name__ == "__main__":
    main()
