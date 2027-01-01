"""Writes the co-op page for players (website/public/coop/index.html): how to play RustTD6 with
friends. The text is here; the head, header and footer come from the home page (site_shell).

    python website/build_coop.py

How co-op works underneath is in coop/README.md; the mod side of co-op is the docs' /docs/coop/.
Keep this page to what a player sees and does.
"""
import html
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)  # the script's folder, also under python -I
import site_shell  # noqa: E402

INTRO = "Up to four players can play a match together in a private room, each with their own towers and cash."

# Each section: a heading and its cards, as (title, text) pairs; a title may be empty. Text is HTML.
SECTIONS = [
    ("Before you start", [
        ("What everyone needs",
         'Every player needs <a href="/#download">RustTD6</a> and their own copy of BTD6. Everyone also has to be on the '
         "same RustTD6 version and the same BTD6 version. RustTD6 updates itself when you open it. Windows, Mac "
         "and Linux players can play together."),
        ("Connection",
         "You don't need to forward ports or change your router's settings. The connection is encrypted."),
    ]),
    ("Host a game", [
        ("1. Create a room", "Open Co-op from the main menu and create a match."),
        ("2. Choose the map and settings", "You can change them until the match starts, but everyone has to press "
                                           "Ready again after a change."),
        ("3. Invite your friends", "Copy the room's link and send it to them. They can also type in the room code, "
                                   "which looks like K7QP-M3XD."),
        ("4. Start", "Press Ready. The match starts by itself when everyone is ready."),
    ]),
    ("Join a game", [
        ("1. Open the link", "The link your friend sent opens RustTD6 in their room. If it doesn't, open Co-op, choose "
                             "to join a match and type the code."),
        ("2. Get ready", "If the room uses mods, you have to download them first. Then press Ready."),
        ("", "A code stops working when the match starts, when the room closes or after 6 hours. Ask the host for a "
             "new one if yours has expired."),
    ]),
    ("Mods in co-op", [
        ("", "The host can add mods with the Mods button in the lobby, and everyone else downloads them when they join. Downloaded mods "
             'stay off in your own games. The <a href="/docs/coop/">Mod API docs</a> explain how to make a mod '
             "that works in co-op."),
    ]),
    ("During a match", [
        ("If you lose connection", "RustTD6 reconnects by itself. The match continues, and you keep your towers and cash."),
        ("If your game closes", "Open RustTD6 again and it offers to take you back to the match."),
        ("If the host leaves", "Another player becomes the host and the match continues."),
        ("If you leave on purpose", "Your towers and cash go to the other players."),
    ]),
    ("If you can't join", [
        ("", "The Co-op screen tells you what is wrong, such as a different version or an expired code. The "
             '<a href="/#faq">FAQ</a> explains how to fix it, and you can ask on '
             '<a href="https://discord.gg/5QGNUVRWfX" target="_blank" rel="noopener">Discord</a> if it still '
             "doesn't work."),
    ]),
]


def build():
    out = ['  <section id="coop" class="block">', "    <h1>Play with friends</h1>",
           f'    <p class="intro">{html.escape(INTRO)}</p>']
    for heading, cards in SECTIONS:
        out.append(f'    <h2 class="sub">{html.escape(heading)}</h2>')
        out.append('    <ul class="news">')
        for title, text in cards:
            strong = f"<strong>{html.escape(title)}</strong>" if title else ""
            out.append(f"      <li>{strong}<p>{text}</p></li>")
        out.append("    </ul>")
    out.append("  </section>")
    return "\n".join(out)


def main():
    site_shell.write("/coop/", "Play with friends | RustTD6",
                     "How to host and join a private co-op match in RustTD6, and what to do if you can't join.",
                     build())


if __name__ == "__main__":
    main()
