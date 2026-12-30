"""Hosted game data ("numbers pack"): every non-art file setup writes, pinned to the BTD6 version
our sim is verified against (58.1), so every player runs the same rules whatever BTD6 they extract.

  python -I tools/data_pack.py build <local_extracted> <out.tar.zst> [<installed local_extracted>]
  python -I tools/data_pack.py apply <pack.tar.zst> <local_extracted>  # lay a pack over a setup
  python -I tools/data_pack.py test <pack> <install local_extracted> <source> <scratch>  # try it on a copy
  python -I tools/data_pack.py fetch <local_extracted>                 # setup: download + apply

The pack holds the numbers, text, layouts, references, round sets, effect parameters and the like
(.json/.jsonl/.bytes/.txt/.xml/.key and their .zst). It holds no art: textures, meshes, animations,
audio, fonts and shaders always come from the player's own extraction. Files the player's setup wrote
that the pack lacks stay (a newer game's extra data), and a player's settings/profile never travel.
tools/hosted_data.json names the release asset and its sha256 (written by `publish`).
"""
import hashlib
import io
import json
import os
import re
import sys
import tarfile
import time
import urllib.request
from pathlib import Path

REPO = "blinkywink/rrbtd6"
CONFIG = Path(__file__).with_name("hosted_data.json")
STATE = "hosted_data_applied.json"
MANIFEST = "relink_manifest.json"
RELINK_REPORT = "relink_report.json"
DATA_EXT = (".json", ".jsonl", ".bytes", ".txt", ".xml", ".key")
# Art kept out even when its extension says data: animation curves, and every file that describes one
# extracted art file (a model's meta/states/layers, an effect's particles and meshes, a sprite sheet's
# rects, a map's animation binds): ours beside art read from another BTD6 build could mismatch it.
ART_NAMES = ("motion.json", "binds.json")
ART_DIRS = ("shaders", "fonts", "models", "effects", "sprites", "bloon_displays")
# The only folders a pack holds data from.
DATA_DIRS = ("audio", "data", "decoded", "decoded_mk", "display_plans", "game", "game_model", "map_editor",
             "maps", "text", "ui")
# Every file a pack may hold, each one written by a setup step (X.zst counts as X). Nothing else is
# packed or applied, so a player's saves or a developer's dumps in the source tree can't get in: a
# new setup output is added here by name. (Up to 0.876 the pack was filtered by exclusions and
# shipped its maker's saved game, settings and XP backups, a co-op rejoin ticket and text dumps.)
ALLOWED = re.compile("|".join((
    r"relink_manifest\.json",
    r"audio/(clip_index|map_sounds|skin_swaps)\.json",
    r"data/(bloon_mutator_data|income_sets|mapset|modes|round_sets)\.json",
    r"decoded/((summary|values)\.json|records\.jsonl|named/(containers\.json|objects\.jsonl))",
    r"decoded_mk/(values\.json|named/objects\.jsonl)",
    r"display_plans/[A-Za-z0-9]+\.json",
    r"game/(anim_curves|boss_minions|bosses|coop_areas|emotes|game|game_mk|mk_items|powers|track_arrows"
    r"|trophy_changes)\.json|game/game_mk\.key",
    r"game_model/(sim_guids|sim_model)\.bytes|game_model/mod_editor/(towers/)?[A-Za-z0-9]+\.json",
    r"map_editor/(map_editor|textures/sprites)\.json",
    r"maps/map_clips\.json|maps/[^/]+/(map|mechanics)\.json",
    r"text/(languages\.json|[A-Za-z ()]+\.xml)",
    r"ui/mapset\.json|ui/(prefabs|runtime)/[^/.]+\.json",
)))
# Developers' replay data (tools/rec/mk_subset.py, 75 MB a file). The packs up to 0.876 held 164 of them, 11 GB in every
# install; the game never reads them. Never packed or applied, and removed from installs.
REPLAY_DATA = re.compile(r"game/mk/[0-9a-f_]+\.json")
# What the packs up to 0.876 shipped by mistake, with each file's published content.
STRAYS = Path(__file__).with_name("shipped_strays.json")
# The indexes of the player's own BTD6 files (which bundle holds what): setup's later steps and the
# sprite lookup read them, so they describe this install, never ours.
LOCAL_INDEX = ("catalog_guids.json", "catalog_audio.json", "catalog_prefabs.json", "catalog_sprites.json",
               "catalog_sprite_paths.json", "cab_index.json", "all_container_paths.json", "asset_references_paths.json")
# The player's own files and setup state (top level), never packed or overwritten.
PRIVATE = ("cache", "online", "_bundle_cache", "instance.json", "link-registered.txt", "settings.json",
           "tower-xp.json", "assets_version.json", "game_version.json", "hosted_data_applied.json",
           "relink_report.json")


def plain(rel):
    return rel[:-4] if rel.endswith(".zst") else rel


def is_data(rel):
    return ALLOWED.fullmatch(plain(rel)) is not None


def files(root):
    for dp, dn, fn in os.walk(root):
        dn.sort()
        for f in sorted(fn):
            rel = (Path(dp) / f).relative_to(root).as_posix()
            if is_data(rel):
                yield rel


def every_file(root):
    return {plain((Path(dp) / f).relative_to(root).as_posix()) for dp, _, fn in os.walk(root) for f in fn}


def unlisted(root):
    """Data-like files in the pack's folders that the list doesn't name, apart from the old packs'
    known strays: a stray dump, or a new setup output the list still needs."""
    known = set(json.loads(STRAYS.read_text(encoding="utf-8"))) if STRAYS.is_file() else set()
    for top in DATA_DIRS:
        for dp, dn, fn in os.walk(Path(root) / top):
            dn.sort()
            for f in sorted(fn):
                rel = (Path(dp) / f).relative_to(root).as_posix()
                name = plain(f)
                if name.endswith(DATA_EXT) and name not in ART_NAMES and top != "shaders" \
                        and not REPLAY_DATA.fullmatch(plain(rel)) and not is_data(rel) and plain(rel) not in known:
                    yield rel


def check(pack):
    """The names in `pack` that the list doesn't allow."""
    import zstandard
    with open(pack, "rb") as raw, zstandard.ZstdDecompressor().stream_reader(raw) as z, \
            tarfile.open(fileobj=z, mode="r|") as tar:
        return [m.name for m in tar if not (m.isfile() and is_data(m.name))]


def is_link(path):
    return path.is_symlink() or getattr(path, "is_junction", lambda: False)()


def is_checkout(root):
    """A source checkout (the folder holding tools/): its local_extracted is the developer's own."""
    return (root / ".git").exists() or (root / "Cargo.toml").exists()


def aside_folder(root):
    """Where the player's files that are moved out of local_extracted go: a dated folder beside it.
    A staged update's (<install>/update/payload) goes beside the install's, which outlives it."""
    home = root.parent
    if home.name == "payload" and home.parent.name == "update":
        home = home.parent.parent
    return home / f"moved-aside-{time.strftime('%Y-%m-%d')}"


def remove_shipped(root):
    """Takes out of a player's local_extracted the files old packs put there by mistake, each only
    while its content is exactly what was published. On the packer's own machine the originals have
    that content too, so nothing is deleted but the co-op ticket and the text dumps: saves, presets,
    backups and the rest move to a dated folder beside local_extracted. A source checkout or a
    linked local_extracted is left alone. Returns (deleted, moved)."""
    root = Path(root)
    deleted = moved = 0
    if is_link(root) or is_checkout(root.resolve().parent):
        return deleted, moved
    root = root.resolve()
    if (root / "game/mk").is_dir() and not is_link(root / "game") and not is_link(root / "game/mk"):
        for path in list((root / "game/mk").iterdir()):
            if REPLAY_DATA.fullmatch(plain(path.relative_to(root).as_posix())):
                path.unlink()
                deleted += 1
        if not any((root / "game/mk").iterdir()):
            (root / "game/mk").rmdir()
    aside = aside_folder(root)
    for rel, hashes in json.loads(STRAYS.read_text(encoding="utf-8")).items():
        for path in (root / rel, root / (rel + ".zst")):
            if not path.is_file() or path.is_symlink() or root not in path.resolve().parents:
                continue
            data = path.read_bytes()
            if path.name.endswith(".zst"):
                import zstandard
                data = zstandard.ZstdDecompressor().stream_reader(io.BytesIO(data)).read()
            if hashlib.sha256(data).hexdigest() not in hashes:
                continue
            if rel == "coop-rejoin.json" or rel.endswith(".txt"):
                path.unlink()
                deleted += 1
            else:
                target = aside / path.relative_to(root)
                number = 1
                while target.exists():  # (an earlier move's copy is never replaced)
                    number += 1
                    target = aside / str(number) / path.relative_to(root)
                target.parent.mkdir(parents=True, exist_ok=True)
                os.replace(path, target)
                moved += 1
            for folder in path.parents:
                if folder == root or any(folder.iterdir()):
                    break
                folder.rmdir()
    return deleted, moved


def build(root, out, like=None):
    """like: an installed local_extracted; only the data files a real install has are packed (the
    dev tree holds dev-only dumps), each taken from root in whichever form (X or X.zst) root has."""
    import zstandard
    root = Path(root)
    wanted = None
    if like:
        wanted = {r[:-4] if r.endswith(".zst") else r for r in files(Path(like))}
    unknown = [r for r in unlisted(root) if wanted is None or plain(r) in every_file(Path(like))]
    if unknown:
        sys.exit(f"{len(unknown)} file(s) in the data folders aren't on the pack's list (data_pack.ALLOWED): "
                 + ", ".join(unknown[:10]))
    n = 0
    with open(out, "wb") as raw, zstandard.ZstdCompressor(level=19, threads=-1).stream_writer(raw) as z, \
            tarfile.open(fileobj=z, mode="w|", format=tarfile.PAX_FORMAT) as tar:
        for rel in files(root):
            if wanted is not None and (rel[:-4] if rel.endswith(".zst") else rel) not in wanted:
                continue
            info = tar.gettarinfo(str(root / rel), arcname=rel)
            info.mtime, info.uid, info.gid, info.uname, info.gname, info.mode = 0, 0, 0, "", "", 0o644
            with open(root / rel, "rb") as f:
                tar.addfile(info, f)
            n += 1
        # The art list (relink): every art file a real install has, by path and content.
        body = json.dumps(art_manifest(Path(like) if like else root), separators=(",", ":"), sort_keys=True).encode()
        info = tarfile.TarInfo(MANIFEST)
        info.size, info.mode = len(body), 0o644
        tar.addfile(info, io.BytesIO(body))
    sha = hashlib.sha256(Path(out).read_bytes()).hexdigest()
    print(f"{n} files, {Path(out).stat().st_size / 1e6:.1f} MB, sha256 {sha}")
    return sha


def is_art(rel):
    """Art (and the files describing one art file): what the player's own extraction provides."""
    top = rel.split("/")[0]
    # (Only art folders and the art beside data: never a top-level file, a save or a dump.)
    if "/" not in rel or top not in ART_DIRS + DATA_DIRS:
        return False
    name = plain(rel.split("/")[-1])
    if name.endswith((".txt", ".jsonl")) and top not in ART_DIRS:
        return False
    return not is_data(rel) and not rel.endswith((".hosted", ".part"))


def art_files(root):
    for dp, dn, fn in os.walk(root):
        dn.sort()
        for f in sorted(fn):
            rel = (Path(dp) / f).relative_to(root).as_posix()
            if is_art(rel):
                yield rel


def content_hash(path):
    """Of the content (a packed X.zst's unpacked bytes), so a packed and a plain copy match."""
    import zstandard
    data = Path(path).read_bytes()
    if str(path).endswith(".zst"):
        data = zstandard.ZstdDecompressor().stream_reader(io.BytesIO(data)).read()
    return hashlib.blake2b(data, digest_size=12).hexdigest()


def look(path):
    """A PNG's look (dHash: 64 bits of 9x8 grayscale brightness steps) and size, or None: alike for a
    redrawn, recoloured-a-little or re-encoded copy, unlike for another picture."""
    try:
        from PIL import Image
        with Image.open(path) as im:
            w, h = im.size
            g = im.convert("L").resize((9, 8), Image.LANCZOS)
            px = list(g.tobytes())
    except Exception:
        return None
    bits = 0
    for y in range(8):
        for x in range(8):
            bits = bits << 1 | (px[y * 9 + x] > px[y * 9 + x + 1])
    return [f"{bits:016x}", w, h]


def art_manifest(root):
    """Every art file of a real install: {"files": {path (without .zst): content hash}, "look": {PNG
    path: look()}}."""
    files, looks = {}, {}
    for rel in art_files(root):
        base = rel[:-4] if rel.endswith(".zst") else rel
        files[base] = content_hash(root / rel)
        if rel.endswith(".png"):
            lk = look(root / rel)
            if lk:
                looks[base] = lk
    return {"files": files, "look": looks}


def link(src, dest):
    dest.parent.mkdir(parents=True, exist_ok=True)
    try:
        os.link(src, dest)
    except OSError:
        import shutil
        shutil.copy2(src, dest)


def group(rel):
    """The asset an art file belongs to (models/X, effects/X, maps/X, ...), and its path inside."""
    parts = rel.split("/")
    return ("/".join(parts[:2]), "/".join(parts[2:])) if len(parts) > 2 else (None, rel)


def relink(root, manifest):
    """Art our data names but this install lacks (a newer BTD6 renamed or moved it): linked from the
    install's art the pack doesn't name, first by identical content (a renamed or moved file), then a
    whole asset folder by its files, then a single picture by its look (a renamed folder whose art changed a little: at least 80% of the
    same files over both folders' lists, clearly the best candidate, each used once). What is still missing is listed in RELINK_REPORT."""
    root = Path(root)
    looks = manifest.get("look", {}) if "files" in manifest else {}
    manifest = manifest["files"] if "files" in manifest else manifest
    # (Art only: a list from another pack never creates a save, a preset or a ticket.)
    manifest = {k: v for k, v in manifest.items() if is_art(k)}
    base = lambda rel: rel[:-4] if rel.endswith(".zst") else rel
    missing = [b for b in manifest if not (root / b).exists() and not (root / (b + ".zst")).exists()]
    report = {"expected": len(manifest), "missing": len(missing), "by_content": 0, "by_folder": 0}
    if missing:
        orphans = [rel for rel in art_files(root) if base(rel) not in manifest]
        by_hash = {}
        for rel in orphans:
            by_hash.setdefault(content_hash(root / rel), rel)
        left = []
        for b in missing:
            src = by_hash.get(manifest[b])
            if src:
                link(root / src, root / (b + (".zst" if src.endswith(".zst") else "")))
                report["by_content"] += 1
            else:
                left.append(b)
        # Whole folders: a missing asset folder against the folders the pack doesn't name.
        expected = {}
        for b in manifest:
            g, inner = group(b)
            expected.setdefault(g, set()).add(inner)
        known = set(expected)
        cand = {}
        for rel in orphans:
            g, inner = group(rel)
            if g and g not in known:
                cand.setdefault(g, {})[base(inner)] = rel
        want = {}
        for b in left:
            g, inner = group(b)
            if g:
                want.setdefault(g, []).append(inner)
        still = [b for b in left if not group(b)[0]]
        used = set()
        for g, inners in want.items():
            top = g.split("/")[0]
            names = expected[g]
            # Both folders' whole file lists alike (shared / all names): one common file name between
            # a small folder and a big one is no match.
            scores = sorted(((len(names & set(files)) / len(names | set(files)), c) for c, files in cand.items()
                             if c.split("/")[0] == top and c not in used), reverse=True)
            if scores and scores[0][0] >= 0.8 and (len(scores) == 1 or scores[0][0] - scores[1][0] >= 0.1):
                used.add(scores[0][1])
                files = cand[scores[0][1]]
                for inner in inners:
                    src = files.get(inner)
                    if src:
                        link(root / src, root / g / (inner + (".zst" if src.endswith(".zst") else "")))
                        report["by_folder"] += 1
                    else:
                        still.append(f"{g}/{inner}")
            else:
                still += [f"{g}/{inner}" for inner in inners]
        # Single pictures renamed and redrawn a little: by look (at most 6 of 64 bits apart, the same
        # proportions, clearly closer than any other, each picture used once).
        report["by_look"] = 0
        wanted = [b for b in still if b in looks]
        if wanted:
            pics = {}
            for rel in orphans:
                if rel.endswith(".png"):
                    lk = look(root / rel)
                    if lk:
                        pics[rel] = lk
            used_pics = set()
            for b in wanted:
                h0, w0, ht0 = looks[b]
                h0 = int(h0, 16)
                scored = sorted((bin(h0 ^ int(lk[0], 16)).count("1"), rel) for rel, lk in pics.items()
                                if rel not in used_pics and abs(lk[1] / lk[2] - w0 / ht0) <= 0.02 * (w0 / ht0))
                if scored and scored[0][0] <= 6 and (len(scored) == 1 or scored[1][0] - scored[0][0] >= 4):
                    used_pics.add(scored[0][1])
                    link(root / scored[0][1], root / b)
                    still.remove(b)
                    report["by_look"] += 1
        report["still_missing"] = len(still)
        report["still_missing_files"] = sorted(still)[:500]
    (root / RELINK_REPORT).write_text(json.dumps(report, indent=1), encoding="utf-8")
    if missing:
        print(f"relink: {report['missing']} art files missing; {report['by_content']} found by content, "
              f"{report['by_folder']} by folder, {report.get('by_look', 0)} by look, {report.get('still_missing', 0)} "
              f"still missing ({RELINK_REPORT})")
    return report


def apply(pack, root):
    """Each pack file replaces the player's copy (packed X.zst or plain X, whichever they have), and
    the install's other data files go: its data is then exactly the pack's."""
    import zstandard
    root = Path(root).resolve()
    n = 0
    packed = set()
    manifest = None
    with open(pack, "rb") as raw, zstandard.ZstdDecompressor().stream_reader(raw) as z, \
            tarfile.open(fileobj=z, mode="r|") as tar:
        for m in tar:
            packed.add(m.name[:-4] if m.name.endswith(".zst") else m.name)
            if not m.isfile() or not is_data(m.name):
                continue
            dest = (root / m.name).resolve()
            if root not in dest.parents:
                continue
            dest.parent.mkdir(parents=True, exist_ok=True)
            tmp = dest.with_name(dest.name + ".hosted")
            with open(tmp, "wb") as f:
                f.write(tar.extractfile(m).read())
            os.replace(tmp, dest)
            if m.name == MANIFEST:
                manifest = json.loads(dest.read_text(encoding="utf-8"))
            other = dest.with_name(dest.name[:-4]) if dest.name.endswith(".zst") else dest.with_name(dest.name + ".zst")
            if other.exists():
                other.unlink()
            n += 1
    # Exactly the pack's data: the data files this install's own BTD6 build added go (co-op and the
    # simulation see the same files on every install).
    for rel in list(files(root)):
        if (rel[:-4] if rel.endswith(".zst") else rel) not in packed:
            (root / rel).unlink()
    if manifest is not None:
        relink(root, manifest)
    return n


def test(pack, like, source, work):
    """What a player's setup gets from this pack, tried on a copy of `like` in `work` (art hard
    linked, data copied; `like` is not changed): every data file ends up byte for byte the source's,
    nothing else is left, and no art the pack names is missing. Returns the problems (empty = good)."""
    import shutil
    like, source, work = Path(like), Path(source), Path(work)
    shutil.rmtree(work, ignore_errors=True)
    for dp, dn, fn in os.walk(like):
        dn[:] = [d for d in dn if d != "_bundle_cache"]
        for f in fn:
            src = Path(dp) / f
            rel = src.relative_to(like).as_posix()
            dest = work / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            if is_art(rel):
                try:
                    os.link(src, dest)
                    continue
                except OSError:
                    pass
            if rel != RELINK_REPORT:
                shutil.copyfile(src, dest)
    apply(pack, work)
    problems = []
    for rel in files(work):
        if rel == MANIFEST:
            continue
        a, b = work / rel, source / rel
        if not b.is_file():
            problems.append(f"not the pack's: {rel}")
        elif a.read_bytes() != b.read_bytes():
            problems.append(f"differs from the source: {rel}")
    report = work / RELINK_REPORT
    if report.is_file():
        missing = json.loads(report.read_text(encoding="utf-8")).get("still_missing", 0)
        if missing:
            problems.append(f"{missing} art files the pack names are missing (see {report})")
    return problems


def tools_fingerprint():
    """The export tools' output versions (extract_all.py STEP_VERSIONS, hosted_data aside): a pack's
    art list is only right for the tools that built the install it was made from. tools/hosted_data.json
    records it; test_data_pack fails when the tools moved on without `sh tools/publish_data.sh`."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import extract_all
    steps = {k: v for k, v in sorted(extract_all.STEP_VERSIONS.items()) if k != "hosted_data"}
    return hashlib.sha256(json.dumps(steps, sort_keys=True).encode()).hexdigest()[:16]


def install_current(like):
    """The steps an install finished at versions other than these tools' (hosted_data aside): its art
    list would not be what these tools make. Empty = current."""
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import extract_all
    done = json.loads((Path(like) / ".extract_state.json").read_text(encoding="utf-8")).get("done", {})
    # (dedupe only shares identical files on disk, and pack_storage running after it always clears its
    # mark: never a sign of other art.)
    return sorted(k for k, v in extract_all.STEP_VERSIONS.items() if k not in ("hosted_data", "dedupe") and done.get(k) != v)


def file_sha256(path):
    """A file's sha256, read a piece at a time (a pack is not held in memory)."""
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for piece in iter(lambda: f.read(1 << 20), b""):
            h.update(piece)
    return h.hexdigest()


def download_pack(url, sha256, pack, tries=3, pause=2.0, opener=urllib.request.urlopen):
    """url saved as pack when its sha256 matches: written beside it as <pack>.part a piece at a time,
    up to `tries` attempts (a dropped connection or a short or damaged file is tried again; a 404 is
    not). Returns None on success, else why it failed; the .part file never stays behind."""
    import time
    pack = Path(pack)
    tmp = pack.with_name(pack.name + ".part")
    why = "no attempt made"
    for attempt in range(tries):
        if attempt:
            time.sleep(pause)
        try:
            h = hashlib.sha256()
            req = urllib.request.Request(url, headers={"User-Agent": "RustTD6-setup"})
            with opener(req, timeout=120) as r, open(tmp, "wb") as f:
                for piece in iter(lambda: r.read(1 << 20), b""):
                    h.update(piece)
                    f.write(piece)
            if h.hexdigest() == sha256:
                os.replace(tmp, pack)
                return None
            why = "checksum mismatch"
        except Exception as e:
            why = f"download failed ({e})"
            if getattr(e, "code", None) == 404:
                break
    try:
        tmp.unlink()
    except OSError:
        pass
    return why


def ensure_pack(root):
    """The pack named in tools/hosted_data.json, kept as <root>/.hosted_data.tar.zst (downloaded once,
    verified); None when none is configured, in a dev checkout, or the download fails."""
    root = Path(root)
    if not CONFIG.is_file() or ((CONFIG.parent.parent / ".git").exists() and not os.environ.get("RRBTD6_HOSTED_IN_DEV")):
        return None
    cfg = json.loads(CONFIG.read_text(encoding="utf-8"))
    pack = root / ".hosted_data.tar.zst"
    if pack.is_file() and file_sha256(pack) == cfg["sha256"]:
        return pack
    url = f"https://github.com/{REPO}/releases/download/{cfg['tag']}/{cfg['name']}"
    try:
        root.mkdir(parents=True, exist_ok=True)
        why = download_pack(url, cfg["sha256"], pack)
    except OSError as e:
        why = f"can't write to {root} ({e})"
    if why:
        print(f"hosted data: {why}; keeping this install's own extracted data"); return None
    return pack


def members(pack, prefix):
    """{name: bytes} of the pack's files under prefix (e.g. "display_plans/")."""
    import zstandard
    out = {}
    with open(pack, "rb") as raw, zstandard.ZstdDecompressor().stream_reader(raw) as z,             tarfile.open(fileobj=z, mode="r|") as tar:
        for m in tar:
            if m.isfile() and m.name.startswith(prefix):
                out[m.name] = tar.extractfile(m).read()
    return out


def fetch(root):
    """Setup's last step: the pack applied again on every run, since earlier steps that re-ran
    rewrote their files. Any failure keeps the player's own extraction (logged, not fatal)."""
    root = Path(root)
    if not CONFIG.is_file():
        print("hosted data: none configured"); return
    cfg = json.loads(CONFIG.read_text(encoding="utf-8"))
    pack = ensure_pack(root)
    if pack is None:
        return
    n = apply(pack, root)
    (root / STATE).write_text(json.dumps({"sha256": cfg["sha256"], "btd6": cfg.get("btd6"), "files": n}), encoding="utf-8")
    print(f"hosted data: {n} files from {cfg['name']} (BTD6 {cfg.get('btd6')})")


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "build":
        build(sys.argv[2], sys.argv[3], sys.argv[4] if len(sys.argv) > 4 else None)
    elif cmd == "check":
        found = check(sys.argv[2])
        if found:
            sys.exit(f"the pack holds {len(found)} file(s) that may not be in it: " + ", ".join(found[:10]))
    elif cmd == "apply":
        print(apply(sys.argv[2], sys.argv[3]), "files")
    elif cmd == "test":
        found = test(*sys.argv[2:6])
        for line in found[:30]:
            print("  " + line)
        print(f"pack test: {len(found)} problem(s)")
        sys.exit(1 if found else 0)
    elif cmd == "check-install":
        stale = install_current(sys.argv[2])
        if stale:
            sys.exit("the installed RustTD6 isn't up to date with these tools (steps " + ", ".join(stale)
                     + "): update it (open RustTD6 or run its setup), then publish again")
    elif cmd == "tools":
        print(tools_fingerprint())
    elif cmd == "fetch":
        fetch(sys.argv[2])
    else:
        sys.exit(__doc__)
