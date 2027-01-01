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

REPO = "blinkywink/RustTD6"
sys.path.insert(0, str(Path(__file__).resolve().parent))
import install_check

CONFIG = Path(__file__).with_name("hosted_data.json")
STATE = "hosted_data_applied.json"
MANIFEST = "relink_manifest.json"
# Left by assets/hosted_plans.py: models were planned while the pack couldn't be downloaded.
NO_PLANS = ".extract_no_plans"
# Every asset path of the BTD6 the pack was made from.
KNOWN = "known_paths.json"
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
    r"(relink_manifest|known_paths)\.json",
    r"audio/(clip_index|map_sounds|skin_swaps)\.json",
    r"data/(bloon_mutator_data|dark_temple|income_sets|mapset|modes|round_sets)\.json",
    r"decoded/((summary|values)\.json|records\.jsonl|named/(containers\.json|objects\.jsonl))",
    r"decoded_mk/(values\.json|named/objects\.jsonl)",
    r"display_plans/[A-Za-z0-9_]+\.json",
    r"game/(anim_curves|boss_minions|bosses|coop_areas|effect_lives|effect_places|emotes|game|game_mk|hero_skins|mk_items|powers|track_arrows"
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
LOCAL_INDEX = ("catalog_guids.json", "catalog_paths.json", "catalog_audio.json", "catalog_prefabs.json", "catalog_sprites.json",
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
        # (And what setup wrote there but the pack of that day didn't hold yet: a new export would
        # otherwise never get into any pack, 31 screens and lists on 2026-12-30.)
        wanted = {r[:-4] if r.endswith(".zst") else r for r in files(Path(like))} | left_out(like)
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
        lists = {MANIFEST: art_manifest(Path(like) if like else root)}
        paths = Path(like or root) / "all_container_paths.json"
        if paths.is_file():
            lists[KNOWN] = sorted(json.loads(paths.read_text(encoding="utf-8")))
        for name, content in lists.items():
            body = json.dumps(content, separators=(",", ":"), sort_keys=True).encode()
            info = tarfile.TarInfo(name)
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


# content_hash of nothing: many files are empty, so it says nothing about which one a missing file was.
EMPTY = hashlib.blake2b(b"", digest_size=12).hexdigest()


def link(src, dest):
    """`dest` becomes `src`'s content: a hard link, or a copy where the system refuses one. Made under a name of its own
    beside `dest` and moved in, so a file already there (maybe one content under many names) is never written into and
    nothing half made stays. A moment where Windows refuses (antivirus, the indexer) is waited out."""
    import shutil
    dest.parent.mkdir(parents=True, exist_ok=True)
    pending = dest.with_name(dest.name + ".part")
    for attempt in range(6):
        try:
            if dest.exists() and os.path.samefile(src, dest):
                return
            pending.unlink(missing_ok=True)
            try:
                os.link(src, pending)
            except OSError:
                shutil.copy2(src, pending)
            os.replace(pending, dest)
            return
        except OSError as error:
            if getattr(error, "winerror", None) not in (5, 32, 183) or attempt == 5:
                try:
                    pending.unlink(missing_ok=True)
                except OSError:
                    pass
                raise
            time.sleep(0.2 * 2 ** attempt)  # 6 s in all


def group(rel):
    """The asset an art file belongs to (models/X, effects/X, maps/X, ...), and its path inside."""
    parts = rel.split("/")
    return ("/".join(parts[:2]), "/".join(parts[2:])) if len(parts) > 2 else (None, rel)


# Folders that are one asset each (models/X, effects/X): used whole or not at all.
WHOLE = ("models", "effects")


def plain_name(rel):
    """A file's own name for comparing: no folder, ending, case, spaces, dashes or underscores."""
    return re.sub(r"[\s_-]+", "", rel.split("/")[-1].rsplit(".", 1)[0]).lower()


def alike(a, b):
    """Whether two pictures' names agree besides their look: the same name in another folder. (Not a part of a model
    or effect: those are all called tex0. Not a similar name: StunEffect04 and 07, a boss's Standard and Elite.)"""
    return a.split("/")[0] not in WHOLE and b.split("/")[0] not in WHOLE and plain_name(a) == plain_name(b)


def describes(inner):
    """The files that say what a model or effect is (its parts, shape and motion): all but its pictures."""
    return not inner.endswith((".png", ".bct"))


def same_folder(ours, theirs, common):
    """Whether two asset folders are one, renamed, with some of its pictures redrawn: everything that describes it is
    the same, content that no other folder of either list has (`common`) is part of that, and the file lists agree.
    File names alone say nothing (every model has a meta.json and a skin.bin: they matched 1 in 10 removed folders to
    another), nor does a share of the pictures (a boss's Standard and Elite effects)."""
    says = {i: h for i, h in ours.items() if describes(i)}
    return (bool(says.keys() - {i for i, h in says.items() if h in common}) and all(theirs.get(i) == h for i, h in says.items())
            and len(ours.keys() & theirs.keys()) >= 0.8 * len(ours.keys() | theirs.keys()))


def undo_relinks(root):
    """Take back what an earlier list relinked (RELINK_REPORT's own record), so a new list decides afresh. The exact
    content the list asked for stays when the file it came from is gone: it can be the one copy left, which a model uses
    by now (Spike-O-Pult's shared texture, 2026-12-31)."""
    try:
        old = json.loads((root / RELINK_REPORT).read_text(encoding="utf-8"))
        items = [(i["path"], i["content"], i["from"], i.get("confidence")) for i in old.get("used", [])]
    except (OSError, ValueError, TypeError, KeyError, AttributeError):
        return
    def holds(rel, content):
        return any(p.is_file() and content_hash(p) == content for p in (root / rel, root / (rel + ".zst")))

    for rel, content, source, how in items:
        path = (root / rel).resolve()
        if root.resolve() in path.parents and is_art(rel) and (how != "exact" or holds(source, content)):
            for p in (path, Path(str(path) + ".zst")):
                # (Only what was linked: a file setup exported there since is the real one.)
                if p.is_file() and content_hash(p) == content:
                    p.unlink()


def relink(root, manifest, compare=False):
    """Art our data names but this install lacks (a newer BTD6 renamed or moved it), linked from the install's
    art the pack doesn't name. Every item has a reason and a confidence in RELINK_REPORT:
      exact   the same content under another name or in another folder;
      strong  a redrawn picture of a renamed folder that is otherwise the same (same_folder), or a picture
              that looks the same, clearly closer than any other, and has the same name (alike);
      weak    a look alone: never used, listed with the place it was seen.
    A model or effect gone as a whole comes back whole or not at all. `compare` (a BTD6 other than the pack's):
    also list the art whose content changed under the same name."""
    root = Path(root)
    undo_relinks(root)
    looks = manifest.get("look", {}) if "files" in manifest else {}
    manifest = manifest["files"] if "files" in manifest else manifest
    # (Art only: a list from another pack never creates a save, a preset or a ticket.)
    manifest = {k: v for k, v in manifest.items() if is_art(k)}
    base = lambda rel: rel[:-4] if rel.endswith(".zst") else rel
    here = {base(rel): rel for rel in art_files(root)}
    # (Capitals aside: Windows and macOS keep one file for effects/StompFx and effects/StompFX, so a list's older
    # spelling is there already, and linking it would write onto another effect's file. The same on every system.)
    there = {b.casefold() for b in here}
    named = {b.casefold() for b in manifest}
    missing = [b for b in manifest if b.casefold() not in there]
    used, weak, left = [], [], []

    def use(b, src, confidence, reason):
        link(root / src, root / (b + (".zst" if src.endswith(".zst") else "")))
        used.append({"path": b, "from": base(src), "content": prints[base(src)], "confidence": confidence, "reason": reason})
    if missing:
        orphans = {b: rel for b, rel in here.items() if b.casefold() not in named}
        prints = {b: content_hash(root / rel) for b, rel in orphans.items()}
        by_hash = {}
        for b, h in prints.items():
            by_hash.setdefault(h, b)
        for b in missing:
            src = by_hash.get(manifest[b]) if manifest[b] != EMPTY else None
            if src:
                use(b, orphans[src], "exact", "same content")
            else:
                left.append(b)
        # Whole folders: a missing asset folder against the folders the pack doesn't name.
        ours, theirs, owners = {}, {}, {}
        for listed, into, tag in ((manifest, ours, "ours"), (prints, theirs, "theirs")):
            for b, h in listed.items():
                g, inner = group(b)
                if g:
                    into.setdefault(g, {})[inner] = h
                    owners.setdefault((tag, h), set()).add(g)
        common = {h for (_, h), gs in owners.items() if len(gs) > 1}
        still, taken = [], {}
        for g in sorted({group(b)[0] for b in left} - {None}):
            fits = [c for c, files in theirs.items() if c not in ours and c.split("/")[0] == g.split("/")[0]
                    and same_folder(ours[g], files, common)]
            if len(fits) == 1:
                taken.setdefault(fits[0], []).append(g)
        renamed = {gs[0]: c for c, gs in taken.items() if len(gs) == 1}
        for b in left:
            g, inner = group(b)
            if g in renamed and inner in theirs[renamed[g]]:
                use(b, orphans[f"{renamed[g]}/{inner}"], "strong", f"its folder is now {renamed[g]}: all that describes it is the same")
            else:
                still.append(b)
        # Single pictures renamed and redrawn a little: by look (at most 6 of 64 bits apart, the same
        # proportions, clearly closer than any other, each picture for one name only).
        left, pics, found = still, {}, {}
        if any(b in looks for b in left):
            for b, rel in orphans.items():
                if rel.endswith(".png") and (lk := look(root / rel)):
                    pics[b] = lk
        for b in left:
            if b not in looks:
                continue
            h0, w0, ht0 = looks[b]
            h0 = int(h0, 16)
            scored = sorted((bin(h0 ^ int(lk[0], 16)).count("1"), o) for o, lk in pics.items()
                            if abs(lk[1] / lk[2] - w0 / ht0) <= 0.02 * (w0 / ht0))
            if scored and scored[0][0] <= 6:
                clear = len(scored) == 1 or scored[1][0] - scored[0][0] >= 4
                found.setdefault(scored[0][1], []).append((b, scored[0][0], clear))
        for o, wanting in found.items():
            for b, bits, clear in wanting:
                if clear and len(wanting) == 1 and alike(b, o):
                    use(b, orphans[o], "strong", f"same look ({bits} of 64 bits apart) and the same name")
                    left.remove(b)
                else:
                    weak.append({"path": b, "seen": o, "confidence": "weak",
                                 "reason": f"looks alike ({bits} of 64 bits apart), nothing else says so" if clear and len(wanting) == 1
                                 else f"looks alike ({bits} of 64 bits apart), but so does another"})
        # A model or effect this install had nothing of, still not complete: its pieces go again.
        had = {group(b)[0] for b in here}
        broken = {group(b)[0] for b in left if b.split("/")[0] in WHOLE and manifest[b] != EMPTY} - had
        for item in [i for i in used if group(i["path"])[0] in broken]:
            for p in (root / item["path"], root / (item["path"] + ".zst")):
                p.unlink(missing_ok=True)
                folder = p.parent
                while folder != root and folder.is_dir() and not any(folder.iterdir()):
                    folder.rmdir()
                    folder = folder.parent
            used.remove(item)
            left.append(item["path"])
    changed = []
    if compare:
        from concurrent.futures import ThreadPoolExecutor
        both = [b for b in manifest if b in here]
        with ThreadPoolExecutor(4) as pool:
            changed = [b for b, h in zip(both, pool.map(lambda b: content_hash(root / here[b]), both)) if h != manifest[b]]
    count = lambda word: sum(word in i["reason"] for i in used)
    report = {"expected": len(manifest), "missing": len(missing), "by_content": count("same content"), "by_folder": count("its folder is now"),
              "by_look": count("same look"), "still_missing": len(left), "changed": len(changed), "used": used, "weak": weak,
              "still_missing_files": sorted(left)[:500], "changed_files": sorted(changed)[:2000]}
    (root / RELINK_REPORT).write_text(json.dumps(report, indent=1), encoding="utf-8")
    if missing:
        print(f"relink: {report['missing']} art files missing; {report['by_content']} found by content, {report['by_folder']} by folder, "
              f"{report['by_look']} by look and name, {len(weak)} uncertain (not used), {report['still_missing']} still missing ({RELINK_REPORT})")
    if changed:
        print(f"relink: {len(changed)} art files changed since the pack's BTD6 ({RELINK_REPORT})")
    return report


def lay(pack, root):
    """Each pack file replaces the player's copy (packed X.zst or plain X, whichever they have):
    (files written, the names the pack holds, its art list or None)."""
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
    return n, packed, manifest


def drop_newcomers(index, known):
    """The asset paths a newer BTD6 added under the name of one we know that is still there, left out of `index`
    ({path: bundle}): exporters that look by name can then only find the one they mean. Returns them."""
    name = lambda path: path.rsplit("/", 1)[-1].lower()
    known = set(known)
    kept = {name(p) for p in index if p in known}
    new = sorted(p for p in index if p not in known and name(p) in kept)
    for p in new:
        del index[p]
    return new


def keep_known(root):
    """drop_newcomers on the install's index, when the pack has its list."""
    pack = ensure_pack(root)
    known = members(pack, KNOWN).get(KNOWN) if pack else None
    if not known:
        return []
    path = Path(root) / "all_container_paths.json"
    index = json.loads(path.read_text(encoding="utf-8"))
    new = drop_newcomers(index, json.loads(known))
    if new:
        tmp = path.with_name(path.name + ".tmp")
        tmp.write_text(json.dumps(index), encoding="utf-8")
        os.replace(tmp, path)
        print(f"== {len(new)} new assets share a name with ones RustTD6 knows and are left aside: {', '.join(new[:5])}", flush=True)
    return new


def newer_than_pack(root):
    """The install's BTD6 version when it isn't the pack's (local_extracted/game_version.json), else None."""
    try:
        theirs = json.loads((Path(root) / "game_version.json").read_text(encoding="utf-8"))["version"]
        ours = json.loads(CONFIG.read_text(encoding="utf-8"))["btd6"]
    except (OSError, ValueError, KeyError, TypeError):
        return None
    return theirs if theirs != ours else None


def missing_line(version, report):
    """One plain line for the player: what a newer BTD6 has that this RustTD6 can't find (None: nothing)."""
    names = {}
    for rel in report.get("still_missing_files", []):
        kind = {"models": "models", "effects": "effects", "audio": "sounds"}.get(rel.split("/")[0], "pictures")
        names.setdefault(kind, set()).add((group(rel)[0] or rel) if kind in ("models", "effects") else rel)
    if not names:
        return None
    parts = [f"{len(v)} {k[:-1] if len(v) == 1 else k}" for k, v in sorted(names.items())]
    listed = " and ".join([", ".join(parts[:-1]), parts[-1]] if len(parts) > 1 else parts)
    return f"BTD6 {version} moved or removed {listed}; RustTD6 plays without them until its next update"


def left_out(root):
    """The data files this install's setup wrote and an older pack removed again (fetch notes them)."""
    return install_check.left_out(root) or set()


def apply(pack, root, gone=None):
    """The pack's files over the install's (lay), and the install's other data files go (their names are
    added to `gone`): its data is then exactly the pack's."""
    root = Path(root).resolve()
    n, packed, manifest = lay(pack, root)
    # Exactly the pack's data: the data files this install's own BTD6 build added go (co-op and the
    # simulation see the same files on every install).
    for rel in list(files(root)):
        name = rel[:-4] if rel.endswith(".zst") else rel
        if name not in packed:
            (root / rel).unlink()
            if gone is not None:
                gone.add(name)
    if manifest is not None:
        version = newer_than_pack(root)
        report = relink(root, manifest, compare=version is not None)
        if version and (line := missing_line(version, report)):
            print(line)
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
    gone = set()
    apply(pack, work, gone)
    # (An export the pack lacks: every player's setup would make it and then lose it.)
    gone |= {name for name in left_out(like) if not any((work / (name + end)).is_file() for end in ("", ".zst"))}
    problems = [f"setup makes it, the pack lacks it: {name}" for name in sorted(gone)]
    for rel in files(work):
        if rel in (MANIFEST, KNOWN):  # (made for the pack while it is built)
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


def expected():
    """Whether this install gets a pack at all (one is named, and it isn't a dev checkout)."""
    return CONFIG.is_file() and (not (CONFIG.parent.parent / ".git").exists() or bool(os.environ.get("RRBTD6_HOSTED_IN_DEV")))


def ensure_pack(root):
    """The pack named in tools/hosted_data.json, kept as <root>/.hosted_data.tar.zst (downloaded once,
    verified); None when none is configured, in a dev checkout, or the download fails."""
    root = Path(root)
    if not expected():
        return None
    cfg = json.loads(CONFIG.read_text(encoding="utf-8"))
    pack = root / ".hosted_data.tar.zst"
    if pack.is_file() and file_sha256(pack) == cfg["sha256"]:
        return pack
    url = f"https://github.com/{REPO}/releases/download/{cfg['tag']}/{cfg['name']}"
    try:
        root.mkdir(parents=True, exist_ok=True)
        import time
        began = time.time()
        why = download_pack(url, cfg["sha256"], pack)
        log_download(root, cfg["name"], time.time() - began, pack.stat().st_size if pack.is_file() else 0)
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


def pack_number(sha256):
    """A pack as extract_all.py's STEP_VERSIONS["hosted_data"]."""
    return int(sha256[:12], 16)


def plans_changed(root, done):
    """Whether today's pack names other models in its display plans than the pack this install was made
    with (`done`: the version its hosted_data step finished at, None when it didn't). The exporters follow
    the pack's plans (assets/hosted_plans.py) and keep a model that is there, so laying a new pack's data
    alone would leave the old pack's models. False for a setup that never finished, the same pack, or when
    there is no pack to compare."""
    root = Path(root)
    try:
        now = pack_number(json.loads(CONFIG.read_text(encoding="utf-8"))["sha256"])
    except (OSError, ValueError, KeyError):
        return False
    try:
        state = json.loads((root / STATE).read_text(encoding="utf-8"))
        if state.get("late"):  # (fetch: this pack came after the models were made)
            return True
        before = pack_number(state["sha256"])
    except (OSError, ValueError, KeyError, TypeError, AttributeError):
        before = done  # (An update's staged copy has the state, not that note.)
    if before is None or before == now:
        return False
    pack = ensure_pack(root)
    if pack is None:
        return False

    def bare(plan):  # (Where a prefab is packed is this install's own: hosted_plans looks it up.)
        if isinstance(plan, dict):
            return {k: bare(v) for k, v in plan.items() if k != "bundle"}
        return [bare(v) for v in plan] if isinstance(plan, list) else plan

    def read(files):
        try:
            return {name: bare(json.loads(text)) for name, text in files.items()}
        except ValueError:
            return None
    ours = read({p.name: p.read_bytes() for p in (root / "display_plans").glob("*.json") if is_data(f"display_plans/{p.name}")})
    return ours != read({name.split("/")[-1]: text for name, text in members(pack, "display_plans/").items()})


def log_download(root, name, seconds, size):
    """The download's own time beside the exporters' (extract_all.py's .extract_profile.jsonl)."""
    try:
        with open(Path(root) / ".extract_profile.jsonl", "a", encoding="utf-8") as log:
            log.write(json.dumps({"download": name, "seconds": round(seconds, 2), "bytes": size}) + "\n")
    except OSError:
        pass


def came_late(pack, root):
    """Models were planned without the pack (NO_PLANS) and it names others, or an earlier fetch found so:
    the next setup makes them again (plans_changed)."""
    if not (root / NO_PLANS).is_file():
        try:
            return bool(json.loads((root / STATE).read_text(encoding="utf-8")).get("late"))
        except (OSError, ValueError, AttributeError):
            return False
    sys.path.insert(0, str(Path(__file__).resolve().parent / "assets"))
    import hosted_plans
    return hosted_plans.late(root, {Path(k).stem: json.loads(v) for k, v in members(pack, "display_plans/").items()})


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
    record_file = root / install_check.RECORD
    record = install_check.load(record_file)
    folders = {name.split("/")[0] for name in record if "/" in name}
    before = install_check.scan(root, folders, []) if record else {}
    # (A step that didn't run again leaves no trace of its files: the earlier note stays, but for what
    # this pack brings.)
    gone = set()
    late = came_late(pack, root)
    n = apply(pack, root, gone)
    gone |= {name for name in left_out(root) if not any((root / (name + end)).is_file() for end in ("", ".zst"))}
    if gone:
        print(f"hosted data: {len(gone)} data file(s) of this setup aren't in the pack: {', '.join(sorted(gone)[:5])}")
    if record:
        after = install_check.scan(root, folders, [])
        install_check.rewritten(record, before, after)
        record_file.write_text(json.dumps(record), encoding="utf-8")
        if (root / install_check.SUMS).is_file():
            # (The files outside the folders keep their lines.)
            top = {n: v for n in record if "/" not in n and (v := install_check.scan(root, [], [n]).get(n))}
            install_check.write_sums(root, {**after, **top}, record, [n for n, v in after.items() if before.get(n) != v])
    (root / STATE).write_text(json.dumps({"sha256": cfg["sha256"], "btd6": cfg.get("btd6"), "files": n,
                                          "left_out": sorted(gone), **({"late": True} if late else {})}), encoding="utf-8")
    (root / NO_PLANS).unlink(missing_ok=True)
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
        if install_check.left_out(sys.argv[2]) is None:
            sys.exit("the install doesn't say which of its files the last pack removed (made by tools from before "
                     "2026-12-31): make a clean one with these tools, then publish again")
        if stale:
            sys.exit("the installed RustTD6 isn't up to date with these tools (steps " + ", ".join(stale)
                     + "): update it (open RustTD6 or run its setup), then publish again")
    elif cmd == "check-source":
        stale = install_current(sys.argv[2])
        if stale:
            sys.exit(f"the numbers in {sys.argv[2]} are from other export steps than these tools' (" + ", ".join(stale)
                     + "): export them again, or name the right ones with DATA=")
    elif cmd == "tools":
        print(tools_fingerprint())
    elif cmd == "fetch":
        fetch(sys.argv[2])
    else:
        sys.exit(__doc__)
