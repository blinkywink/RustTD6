"""Writes the front page's pictures (website/public/index.html).

    python website/build_showcase.py

The pictures and clip are committed under website/public/showcase/: whole screenshots and clips of the running game
(RustTD6, and BTD6 in the comparison), never files taken out of the game. A carousel picture is <name>.webp
(1920x1080, loaded on a click) with <name>-small.webp (960x540) for the page; the comparison is
compare-<name>-btd6.webp and compare-<name>-rusttd6.webp (1280x720); the clip is <name>.mp4 with <name>-poster.webp, left out while it isn't there. A grey box stands where
a picture is still to be made (the clip has none). The speed chart is drawn from perf_sample.json, and left out while that holds sample numbers. The parts go between the
showcase:start/end markers of the page."""
import html
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
MEDIA = os.path.join(HERE, "public", "showcase")
PAGE = os.path.join(HERE, "public", "index.html")

# The carousel, strongest first: each picture proves one thing. (file name, what it shows)
SHOTS = [
    ("main-menu", "The main menu."),
    ("paragon", "Paragons in a very late round."),
    ("late-round", "A late round: MOAB-class bloons against upgraded monkeys."),
    ("boss", "A boss bloon on the track, its health bar at the top."),
    ("hero-ability", "A hero attacking a line of bloons."),
]
# (file name, what the two pictures show)
COMPARISON = ("battle", "A busy round")
# (file name, what it shows): its own spot in "Performance", with the frame rate overlay on.
CLIP = ("clip-late-round", "A very late round with the frame rate on the screen.")


def e(text):
    return html.escape(text, quote=True)


def read(*path):
    with open(os.path.join(*path), encoding="utf-8") as f:
        return f.read()


def waiting(name, note):
    """A grey box where a picture still has to be made."""
    return f'<div class="waiting"><span>{e(note)}<br><small>{e(name)}</small></span></div>'


def have(file):
    return os.path.isfile(os.path.join(MEDIA, file))


def shot(number, name, what):
    """One slide of the carousel; only the first picture loads before it comes into view."""
    if have(f"{name}.webp"):
        picture = (f'<a class="shot" href="/showcase/{name}.webp">'
                   f'<img src="/showcase/{name}-small.webp" srcset="/showcase/{name}-small.webp 960w, /showcase/{name}.webp 1920w" '
                   f'sizes="(max-width: 940px) 100vw, 900px" width="960" height="540"{"" if number == 0 else " loading=" + chr(34) + "lazy" + chr(34)} '
                   f'alt="{e(what)}"></a>')
    else:
        picture = waiting(name, "Picture to come")
    return "\n".join(["      <li><figure>", f"        {picture}", "      </figure></li>"])


def clip():
    """The video, only once it is there: no grey box for it."""
    name, what = CLIP
    if not have(f"{name}.mp4"):
        return []
    return [f'    <figure class="clip"><video muted loop playsinline controls preload="none" poster="/showcase/{name}-poster.webp" '
            f'width="1280" height="720" aria-label="{e(what)}"><source src="/showcase/{name}.mp4" type="video/mp4"></video></figure>']


def carousel():
    return ['  <section id="pictures" class="block" aria-label="Screenshots" aria-roledescription="carousel">',
            '    <div class="carousel">',
            '      <ul class="slides" tabindex="0" aria-label="Screenshots of RustTD6">',
            *(shot(i, *s) for i, s in enumerate(SHOTS)),
            "      </ul>",
            "    </div>",
            "  </section>"]


def comparison(name, title):
    def side(key, label):
        file = f"compare-{name}-{key}.webp"
        picture = (f'<img src="/showcase/{file}" width="1280" height="720" loading="lazy" alt="{e(title)} in {label}">'
                   if have(file) else waiting(file, f"{label}: capture to come"))
        return f'        <div class="compare-{key}">{picture}<span>{label}</span></div>'
    return "\n".join([
        '    <figure class="compare">',
        '      <div class="compare-box">',
        side("btd6", "Bloons TD 6"),
        side("rusttd6", "RustTD6"),
        f'        <input type="range" min="0" max="100" value="50" aria-label="{e(title)}: '
        'how much of each picture shows" hidden>',
        "      </div>",
        "    </figure>"])


def chart():
    """FPS by round as inline SVG, from perf_sample.json."""
    data = json.loads(read(HERE, "perf_sample.json"))
    rounds, top = data["rounds"], 280
    x = lambda r: 34 + (r - rounds[0]) / (rounds[-1] - rounds[0]) * 270
    y = lambda v: 200 - v / top * 190
    out = ['    <figure class="perf">']
    if data["sample"]:
        out.append('      <p class="sample">Sample numbers, not measurements</p>')
    out.append("      <figcaption>Frames per second, round by round: Bloons TD 6 and RustTD6.</figcaption>")
    out.append('      <svg viewBox="0 0 400 228" role="img" aria-label="'
               + e("Frames per second by round. " + " ".join(
                   f"Round {r}: Bloons TD 6 {a}, RustTD6 {b}." for r, a, b in zip(rounds, data["btd6"], data["rusttd6"])))
               + '">')
    for v in (0, 100, 200):
        out.append(f'        <path class="grid" d="M34 {y(v):.1f}H304"/><text class="tick" x="28" y="{y(v) + 3.5:.1f}" '
                   f'text-anchor="end">{v}</text>')
    for r in rounds:
        out.append(f'        <text class="tick" x="{x(r):.1f}" y="214" text-anchor="middle">{r}</text>')
    out.append('        <text class="tick" x="169" y="227" text-anchor="middle">Round</text>')
    out.append('        <text class="tick" x="4" y="10">FPS</text>')
    for key, label in (("btd6", "Bloons TD 6"), ("rusttd6", "RustTD6")):
        points = " ".join(f"{x(r):.1f},{y(v):.1f}" for r, v in zip(rounds, data[key]))
        out.append(f'        <polyline class="{key}" points="{points}"/>')
        out.append(f'        <text class="name {key}" x="310" y="{y(data[key][-1]) + 4:.1f}">{label}</text>')
    out += ["      </svg>",
            "    </figure>"]
    return "\n".join(out)


def home():
    return "\n".join([
        *carousel(),
        "",
        '  <section id="same" class="block">',
        "    <h2>Compared with BTD6</h2>",
        '    <p class="intro">RustTD6 aims to look and play the same as BTD6. Drag the slider to compare the two.</p>',
        comparison(*COMPARISON),
        '    <p class="after"><a href="#progress">See how close each part is</a></p>',
        "  </section>",
        "",
        '  <section id="faster" class="block">',
        "    <h2>Performance</h2>",
        '    <p class="intro">The new engine is built to keep the frame rate high in late rounds. This clip shows a late round with the performance stats turned on.</p>',
        *clip(),
        # The chart waits for measured numbers: the site shows no invented ones.
        *([chart()] if not json.loads(read(HERE, "perf_sample.json"))["sample"] else []),
        "  </section>",
        '  <script src="/showcase.js" defer></script>'])


def between(text, mark, body):
    start, end = f"<!-- {mark}:start -->", f"<!-- {mark}:end -->"
    a, b = text.index(start), text.index(end)
    indent = text[text.rfind("\n", 0, b) + 1:b]
    return text[:a + len(start)] + "\n" + body + "\n" + indent + text[b:]


def build():
    """The front page with its pictures."""
    return between(read(PAGE), "showcase", home())


def main():
    page = build()  # before opening: opening to write empties the page it reads
    with open(PAGE, "w", encoding="utf-8", newline="\n") as f:
        f.write(page)
    print("wrote", PAGE)


if __name__ == "__main__":
    main()
