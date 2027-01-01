"""Writes the Mods gallery (website/public/mod-gallery/index.html) and the home page's Top Mods: every
mod of the RustTD6 mod repository as a card each (picture, icon, name, one line). A card opens that
mod's sheet: what it does, what it needs and how to get it.

    python website/build_mods.py              # rebuild the page from what is checked in
    python website/build_mods.py --refresh    # first fetch the catalogue's index.json and pictures again
    python website/build_mods.py --catalog ../rusttd6-mods/index.json   # or copy them from a checkout

The page has one source: the mod repository, https://github.com/blinkywink/rusttd6-mods. It holds two
lists, and nothing on the page is written by hand:
- index.json, the list the game's Content Browser installs from: mods that can be downloaded today.
- upcoming.json, which the game doesn't read: mods that come with a later RustTD6. Their cards say so
  and have no download. (A mod listed in both counts as downloadable.) RustTD6 0.876 would offer an
  entry of API 2 that needs a newer game, so such a mod stays out of index.json until it can be used.
website/mods_catalog.json and mods_upcoming.json are only copies of the two; --refresh fetches them
again, and the website workflow does so on every deploy and daily. Which mods are "Top Mods" on
the home page is the one choice made here (TOP).

Pictures are the mod's own, the ones the game's Content Browser shows: its gallery (up to 8 PNGs, each at
most 2048 x 2048 and 4 MiB) and its icon. A mod's thumbnail is its first gallery picture, so a 16:9 one
drawn at 1920 x 1080 is what fills a tile; the sheet shows the whole gallery. A mod without a gallery
gets a drawn 16:9 card with its name. The pictures are checked against the size and SHA-256 the index
gives and copied to public/mod-gallery/icons/ and shots/, since the site's security policy loads no
pictures from other sites. The sheets open with CSS (:target), no script.
"""
import argparse
import hashlib
import html
import json
import os
import re
import sys
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)  # the script's folder, also under python -I
import site_shell  # noqa: E402

SNAPSHOT = os.path.join(HERE, "mods_catalog.json")
UPCOMING = os.path.join(HERE, "mods_upcoming.json")
HOME = os.path.join(HERE, "public", "index.html")
# The home page's Top Mods: the first three of these that are listed, in this order (a mod taken out
# of the catalogue leaves its place to the next).
TOP = ("army-war", "lasting-brews", "ultimate-crosspathing", "buff-village")
TOP_COUNT = 3
TOP_MARKS = ("  <!-- topmods:start -->", "  <!-- topmods:end -->")
CATALOG_REPO = "https://github.com/blinkywink/rusttd6-mods"
INDEX_URL = "https://raw.githubusercontent.com/blinkywink/rusttd6-mods/main/index.json"
UPCOMING_URL = "https://raw.githubusercontent.com/blinkywink/rusttd6-mods/main/upcoming.json"
ID = re.compile(r"[a-z0-9][a-z0-9._-]{0,63}\Z")
# A catalogue download is a Release asset of the catalogue repository, and nothing else is linked.
DOWNLOAD = re.compile(r"https://github\.com/blinkywink/rusttd6-mods/releases/download/[A-Za-z0-9._/-]+\.zip\Z")
TAG = re.compile(r"[a-z0-9][a-z0-9 ._-]{0,23}\Z")
GAME = re.compile(r"[0-9]{1,2}(\.[0-9]{1,4}){1,2}\Z")    # a RustTD6 version ("needs")
MAX_INDEX = 4 * 1024 * 1024
# A catalogue icon is a PNG in the catalogue repository's mods/<id>/ folder.
ICON_URL = re.compile(r"https://raw\.githubusercontent\.com/blinkywink/rusttd6-mods/main/(mods/[a-z0-9._-]+/[A-Za-z0-9._/-]+\.png)\Z")
MAX_ICON, MAX_ICON_SIDE = 4 * 1024 * 1024, 512
MAX_SHOTS, MAX_SHOT_SIDE = 8, 2048    # the game's gallery limits
OUT = os.path.join(HERE, "public", "mod-gallery")
ICONS, SHOTS = os.path.join(OUT, "icons"), os.path.join(OUT, "shots")
# The game's accent names (mod.json "accent"), and the colours a tile without an icon is drawn in.
ACCENTS = {"teal": ("#3fc1b0", "#1d5f9a"), "purple": ("#a877f2", "#4a3aa8"), "blue": ("#58a6ff", "#2456c7"),
           "green": ("#6fd46a", "#1f7f6a"), "orange": ("#ffb14a", "#c8552d"), "red": ("#ff7a6b", "#a8324f"),
           "pink": ("#ff8fc7", "#a03a9a"), "gold": ("#ffd35a", "#c07a1c")}
PALETTE = sorted(ACCENTS)


def png(data, side=MAX_ICON_SIDE):
    """True for a whole-looking PNG no larger than a mod icon (or, with side, a gallery picture) may be."""
    return (isinstance(data, bytes) and 24 < len(data) <= MAX_ICON and data[:8] == b"\x89PNG\r\n\x1a\n"
            and 0 < int.from_bytes(data[16:20], "big") <= side and 0 < int.from_bytes(data[20:24], "big") <= side)


def art(raw):
    """The pictures a catalogue entry names: (item, where its checked copy is kept, largest side)."""
    mod = entry(raw)
    if not mod:
        return []
    gallery = raw.get("gallery") if isinstance(raw.get("gallery"), list) else []
    return ([(raw.get("icon"), os.path.join(ICONS, mod["id"] + ".png"), MAX_ICON_SIDE)]
            + [(g, os.path.join(SHOTS, f"{mod['id']}-{n}.png"), MAX_SHOT_SIDE) for n, g in enumerate(gallery[:MAX_SHOTS], 1)])


def clean(value, limit):
    """A catalogue or manifest text field as one line of plain text, or "" when it isn't usable."""
    if not isinstance(value, str):
        return ""
    value = " ".join(value.split())
    return value if len(value.encode("utf-8")) <= limit and value.isprintable() else ""


def entry(raw):
    """The fields a card shows, from a mod.json or a catalogue entry; None when it can't be listed."""
    if not isinstance(raw, dict) or not isinstance(raw.get("id"), str) or not ID.match(raw["id"]):
        return None
    name = clean(raw.get("name"), 80)
    if not name:
        return None
    tags = raw.get("tags") if isinstance(raw.get("tags"), list) else []
    return {
        "id": raw["id"],
        "name": name,
        "version": clean(raw.get("version"), 32),
        "author": clean(raw.get("author"), 64),
        "description": clean(raw.get("description"), 1024),
        "needs": raw["needs"] if isinstance(raw.get("needs"), str) and GAME.match(raw["needs"]) else None,
        "credit": clean(raw.get("credit"), 200),
        "coop": raw.get("coop") if isinstance(raw.get("coop"), bool) else None,
        "download": None,
        "tags": [t for t in tags if isinstance(t, str) and TAG.match(t)][:6],
        "accent": raw.get("accent") if raw.get("accent") in ACCENTS else None,
        "icon": None,
        "shots": [],
    }


def check_index(data):
    if not isinstance(data, dict) or data.get("index_version") != 1 or not isinstance(data.get("mods"), list):
        raise SystemExit("build_mods: not a catalogue index (index_version 1 and a mods list)")
    return data


def catalogue(data, upcoming=None):
    """The mods to show: the downloadable ones of index.json, then those of upcoming.json (no
    download). The TOP mods come first, the rest keep their lists' order."""
    mods, seen = [], set()
    listed = [(raw, True) for raw in check_index(data)["mods"]]
    listed += [(raw, False) for raw in check_index(upcoming)["mods"]] if upcoming else []
    for raw, ready in listed:
        mod = entry(raw)
        download = raw.get("download") if isinstance(raw, dict) else None
        if mod and mod["id"] in seen and not ready:
            continue
        if not mod or mod["id"] in seen or (ready and not (isinstance(download, str) and DOWNLOAD.match(download))):
            print("build_mods: skipped a catalogue entry that can't be listed:",
                  repr(raw.get("id") if isinstance(raw, dict) else raw)[:80], file=sys.stderr)
            continue
        seen.add(mod["id"])
        mod["download"] = download if ready else None
        if not ready:
            mod["needs"] = mod["needs"] or "1.0"
        for n, (item, path, side) in enumerate(art(raw)):
            if isinstance(item, dict) and os.path.isfile(path):   # the copy --refresh checked and saved
                data = open(path, "rb").read()
                if png(data, side) and hashlib.sha256(data).hexdigest() == item.get("sha256"):
                    if n == 0:
                        mod["icon"] = data
                    else:
                        mod["shots"].append(data)
        mods.append(mod)
    return sorted(mods, key=lambda m: TOP.index(m["id"]) if m["id"] in TOP else len(TOP))


def colours(mod):
    accent = mod["accent"] or PALETTE[int(hashlib.sha256(mod["id"].encode()).hexdigest(), 16) % len(PALETTE)]
    return accent, ACCENTS[accent]


def thumb(mod, shot=1):
    """A 16:9 picture: the mod's gallery picture, or a drawn card (its name on its accent colour, or on
    a colour picked by its id) when it has no gallery."""
    e = html.escape
    if mod["shots"]:
        return f'<img class="modthumb" src="/mod-gallery/shots/{e(mod["id"], quote=True)}-{shot}.png" width="1920" height="1080" alt="" loading="lazy">'
    accent, (top, bottom) = colours(mod)
    grad = "modgrad-" + accent
    lines = [""]
    for word in mod["name"].split():        # the name on up to two lines
        if lines[-1] and len(lines[-1]) + len(word) > 11 and len(lines) < 2:
            lines.append(word)
        else:
            lines[-1] = (lines[-1] + " " + word).strip()
    size = min(40, int(270 / (0.6 * max(len(line) for line in lines))))    # the widest line fits 270 of 320
    first = 90 - (len(lines) - 1) * size * 0.55 + size * 0.35
    text = "".join(f'<text x="160" y="{first + n * size * 1.1:.0f}" text-anchor="middle" font-family="Luckiest Guy, sans-serif" font-size="{size}" fill="#fff">{e(line)}</text>'
                   for n, line in enumerate(lines))
    return (f'<svg class="modthumb" viewBox="0 0 320 180" role="img" aria-hidden="true"><defs><linearGradient id="{grad}" x1="0" y1="0" x2="1" y2="1">'
            f'<stop offset="0" stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/></linearGradient></defs>'
            f'<rect width="320" height="180" fill="url(#{grad})"/>'
            '<circle cx="268" cy="28" r="74" fill="#fff" opacity=".1"/><circle cx="40" cy="176" r="96" fill="#000" opacity=".1"/>'
            f'{text}</svg>')


def icon(mod, size):
    """The mod's own square icon as a small mark, when it ships one."""
    if not mod["icon"]:
        return ""
    return f'<img class="modicon" src="/mod-gallery/icons/{html.escape(mod["id"], quote=True)}.png" width="{size}" height="{size}" alt="" loading="lazy">'


def tile(mod, page=""):
    """A mod's card, as in the game: picture, icon, name, one line. It links to the mod's sheet."""
    e = html.escape
    line = mod["description"] or "A RustTD6 mod"
    soon = "" if mod["download"] else f'<em class="modsoon">Coming with {e(mod["needs"])}</em>'
    return (f'      <li><a class="modtile" href="{page}#mod-{e(mod["id"], quote=True)}"><span class="modshot">{thumb(mod)}{soon}</span>'
            f'<span class="modname">{icon(mod, 44)}<strong>{e(mod["name"])}</strong></span><span class="modline">{e(line)}</span></a></li>')


def sheet(mod):
    """The mod's details and how to get it, shown over the page while its card's link is the target."""
    e = html.escape
    ident = e(mod["id"], quote=True)
    meta = []
    if mod["version"]:
        meta.append("Version " + e(mod["version"]))
    if mod["author"]:
        meta.append("by " + e(mod["author"]))
    facts = []
    if mod["needs"]:
        facts.append(f"Needs RustTD6 {e(mod['needs'])} or newer")
    if mod["coop"] is not None:
        facts.append("Works in private co-op" if mod["coop"] else "Single player only")
    out = [f'    <article class="modsheet" id="mod-{ident}" aria-labelledby="mod-{ident}-name">',
           '      <a class="modsheet-shade" href="#browse" aria-label="Close" tabindex="-1"></a>',
           '      <div class="modsheet-box">',
           '        <a class="modsheet-close" href="#browse">Close</a>',
           '        <div class="modshots">' + "".join(thumb(mod, n) for n in range(1, max(1, len(mod["shots"])) + 1)) + "</div>",
           f'        <div class="modsheet-head">{icon(mod, 56)}<div><h2 id="mod-{ident}-name">{e(mod["name"])}</h2>'
           f'<p class="modmeta">{" · ".join(meta)}</p></div></div>']
    if mod["description"]:
        out.append(f"        <p>{e(mod['description'])}</p>")
    if mod["credit"]:
        out.append(f'        <p class="modhow">{e(mod["credit"])}</p>')
    if facts:
        out.append('        <ul class="modfacts">' + "".join(f"<li>{f}</li>" for f in facts) + "</ul>")
    if mod["tags"]:
        out.append('        <p class="modtags">' + "".join(f"<span>{e(t)}</span>" for t in mod["tags"]) + "</p>")
    files = f'<a href="{CATALOG_REPO}/tree/main/mods/{ident}" target="_blank" rel="noopener">Files on GitHub</a>'
    if mod["download"]:
        out.append(f'        <p class="modget"><a class="modbutton" href="{e(mod["download"], quote=True)}" rel="noopener">Download</a> {files}</p>')
        out.append('        <p class="modhow">The easiest way to install it is in the game. Open Browse + Play on the Play Social screen, choose the <strong>RustTD6 Mods</strong> tab and press <strong>Add</strong>. '
                   'To install the zip yourself, unpack it into the mods folder (<strong>Mod Manager</strong>, then <strong>Open Mods Folder</strong>) and press <strong>Reload Mods</strong>.</p>')
    else:
        out.append(f'        <p class="modget"><strong>Coming with RustTD6 {e(mod["needs"])}</strong> {files}</p>')
        out.append('        <p class="modhow">There is nothing to download yet.</p>')
    out += ["      </div>", "    </article>"]
    return "\n".join(out)


def build(data, upcoming=None):
    mods = catalogue(data, upcoming)
    count = "1 mod" if len(mods) == 1 else f"{len(mods)} mods"
    out = ['  <section id="mod-gallery" class="block">', "    <h1>Mods</h1>",
           f'    <p class="intro">{count} for RustTD6. You can add them inside the game too. '
           f'See the <a href="{CATALOG_REPO}" target="_blank" rel="noopener">mods repository on GitHub</a>, '
           'or the <a href="/docs/">Mod API docs</a> to make your own.</p>',
           '    <ul class="modgrid">'] + [tile(m) for m in mods] + ["    </ul>"]
    out += [sheet(m) for m in mods]
    out.append("  </section>")
    return "\n".join(out)


def top(data, upcoming=None):
    """The home page's Top Mods block: a card for each TOP mod that is listed, and a link to all."""
    mods = [m for m in catalogue(data, upcoming) if m["id"] in TOP][:TOP_COUNT]
    return "\n".join(['    <h3 class="topmods-title">Top Mods</h3>', '    <ul class="modgrid topmods">']
                     + [tile(m, "/mod-gallery/") for m in mods]
                     + ["    </ul>", '    <p class="more-link"><a class="pill-link" href="/mod-gallery/">All mods <span aria-hidden="true">→</span></a></p>'])


def home(page, block):
    """The home page with the block between its topmods marks replaced."""
    start, end = TOP_MARKS
    if page.count(start) != 1 or page.count(end) != 1:
        raise SystemExit("build_mods: public/index.html needs the topmods marks once each")
    return page[:page.index(start) + len(start)] + "\n" + block + "\n" + page[page.index(end):]


def tidy(data, upcoming=None):
    """Leaves in icons/ and shots/ only the pictures the listed mods use."""
    icons, shots = set(), set()
    for mod in catalogue(data, upcoming):
        if mod["icon"]:
            icons.add(mod["id"] + ".png")
        shots.update(f"{mod['id']}-{n}.png" for n in range(1, len(mod["shots"]) + 1))
    for folder, keep in ((ICONS, icons), (SHOTS, shots)):
        os.makedirs(folder, exist_ok=True)
        for leaf in os.listdir(folder):
            if leaf not in keep:
                os.remove(os.path.join(folder, leaf))


def fetch(url, limit):
    with urllib.request.urlopen(url, timeout=30) as reply:
        return reply.read(limit + 1)


def read_list(source, url):
    raw = open(source, "rb").read(MAX_INDEX + 1) if source else fetch(url, MAX_INDEX)
    if len(raw) > MAX_INDEX:
        raise SystemExit("build_mods: a catalogue list is over 4 MiB")
    return check_index(json.loads(raw.decode("utf-8")))


def refresh(source):
    """Copies the repository's index.json and upcoming.json (from GitHub, or from a checkout whose
    index.json is given) to mods_catalog.json and mods_upcoming.json. Both are read before either is
    written: one that can't be read leaves the checked-in copies as they are."""
    beside = os.path.join(os.path.dirname(os.path.abspath(source)), "upcoming.json") if source else None
    if beside and not os.path.isfile(beside):
        upcoming = {"index_version": 1, "mods": []}
    else:
        upcoming = read_list(beside, UPCOMING_URL)
    data = read_list(source, INDEX_URL)
    for path, body in ((SNAPSHOT, data), (UPCOMING, upcoming)):
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            json.dump(body, f, indent=2, ensure_ascii=False)
            f.write("\n")
        print("wrote", path)
    # Each listed mod's icon and gallery, kept only when they are the PNGs the index describes
    # (catalogue() checks again); a gallery picture that isn't ends the mod's gallery there.
    os.makedirs(ICONS, exist_ok=True)
    os.makedirs(SHOTS, exist_ok=True)
    for raw in data["mods"] + upcoming["mods"]:
        for item, path, side in art(raw):
            url = ICON_URL.match(item["url"]) if isinstance(item, dict) and isinstance(item.get("url"), str) else None
            if not url or ".." in url.group(1):
                continue
            try:
                body = open(os.path.join(os.path.dirname(os.path.abspath(source)), *url.group(1).split("/")), "rb").read(MAX_ICON + 1) if source else fetch(item["url"], MAX_ICON)
            except OSError as err:
                print(f"build_mods: no {os.path.basename(path)}: {err}", file=sys.stderr)
                continue
            if png(body, side) and len(body) == item.get("size") and hashlib.sha256(body).hexdigest() == item.get("sha256"):
                with open(path, "wb") as f:
                    f.write(body)
            else:
                print(f"build_mods: {os.path.basename(path)} isn't the PNG the index describes; it is left out", file=sys.stderr)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--refresh", action="store_true", help="fetch the catalogue's index.json first")
    parser.add_argument("--catalog", metavar="INDEX_JSON", help="copy the catalogue's index.json from this file first")
    args = parser.parse_args()
    if args.refresh or args.catalog:
        refresh(args.catalog)
    data = json.load(open(SNAPSHOT, encoding="utf-8"))
    upcoming = json.load(open(UPCOMING, encoding="utf-8"))
    tidy(data, upcoming)
    page = home(open(HOME, encoding="utf-8").read(), top(data, upcoming))
    with open(HOME, "w", encoding="utf-8", newline="\n") as f:
        f.write(page)
    site_shell.write("/mod-gallery/", "Mods | RustTD6",
                     "Mods for RustTD6, what each one does and how to install it.",
                     build(data, upcoming))


if __name__ == "__main__":
    main()
