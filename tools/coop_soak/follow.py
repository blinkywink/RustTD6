#!/usr/bin/env python3
"""Two real games whose line is cut for 40 s while neither can tell whose network went, so both play on; then the message to the one whose
stretch goes: "Connection was lost: you now follow X's game" (macOS, Linux).

  python3 tools/coop_soak/follow.py <game> <data folder> <out folder> [settings.json's language number]

Good: exactly one player reads it, whole, for about 6 s, then it is gone. Pictures: <out>/p*/p*.follow.png.
"""
import re, sys, threading, time
from pathlib import Path
here = Path(__file__).resolve().parent
lang = sys.argv[4] if len(sys.argv) > 4 else ""
src = (here/"two_matches.py").read_text(encoding="utf-8")
sys.argv = sys.argv[:4]
two = {"__name__": "two_matches", "__file__": str(here/"two_matches.py")}
exec(compile(src[:src.index("meet, results")], two["__file__"], "exec"), two)      # (Its folders, Player and invites, without its match.)
exe, data, out, mapf, inv, sweep, Player, fresh_invite = (two[k] for k in ("exe", "data", "out", "mapf", "inv", "sweep", "Player", "fresh_invite"))
WORDS = r"now follow" if not lang else None
mapf.write_text("Tutorial"); inv.unlink(missing_ok=True)
end, seen, errors = time.time() + 230, {}, []

def told(app):
    t = app.texts("elper")
    return next((x for x in t if (re.search(WORDS, x.replace("\n", " ")) if WORDS else "Player" in x and len(x) > 45)), None)

def play(i):
    try:
        d = out/f"p{i}"; d.mkdir(exist_ok=True)
        env = {"RRBTD6_COOP_TEST_LAN": "1",
               **({"RRBTD6_COOP_HOST": "1", "RRBTD6_COOP_MAP": f"@{mapf}", "RRBTD6_COOP_INVITE_OUT": str(inv)} if i == 0
                  else {"RRBTD6_COOP_JOIN": f"@{inv}", "RRBTD6_COOP_TEST_CUT": "15:40"})}
        if i: fresh_invite("")
        app = Player(sweep.Sandbox(d, exe, data), d, f"p{i}", "1280x720", env=env, settings={"language": int(lang)} if lang else None)
        first = last = None
        while time.time() < end and not (last and time.time() - last > 4):
            app.step(frames=6)
            words = told(app)
            if words:
                last = time.time()
                if not first:
                    first = last; app.wait(.8); app.shot("follow"); print("player", i, "reads", repr(words), flush=True)
        app.shot("end")
        seen[i] = round(last - first, 1) if first else 0
        app.close()
    except Exception as e:
        errors.append(f"player {i}: {e!r}")

T = [threading.Thread(target=play, args=(i,)) for i in (0, 1)]
[t.start() for t in T]; [t.join() for t in T]
if sorted(bool(v) for v in seen.values()) != [False, True]: errors.append("not exactly one player was told")
elif not 5 <= max(seen.values()) <= 7.5: errors.append("not there for its 6 s")
print("seconds read:", seen)
print("faults:", *(errors or ["none"]), sep="\n  "); sys.exit(1 if errors else 0)
