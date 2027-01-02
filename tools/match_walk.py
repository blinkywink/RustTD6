#!/usr/bin/env python3
"""Plays matches through the app's own mouse, keys and touch, and checks what the screen and the match do (renderer/src/drive.rs).

    python3 -I tools/match_walk.py --exe <btd6-game> --data <local_extracted> --out <folder> [--only shop,pause] [--window 1920x1080] [--language 15]
    ... --script <file.py>      a script of one's own instead: it finds `app` (class App) there

The game runs in a folder of its own (tools/sweep.py's Sandbox), its window hidden; on a Mac without network. Each case starts the
app once at the home screen. Written: match_walk.tsv (case, check, ok or what went wrong), a log and the pictures of each case.
Ends with 1 if a check fails. Co-op rooms play with every Monkey Knowledge item: --data's game/game_mk.json has to be the models of all of
them (game_mk_all.json) and game_mk.key their list, or no match starts ("couldn't build its Monkey Knowledge data").
--language (lang.rs's number: 15 German): for the cases that read no English words, hero_points to rewards below.
--how finger|pad: every plain press with a finger or a made-up controller (panel, sandbox, coop_continue, coop_boss_won).
"""
import argparse, json, math, os, random, re, subprocess, sys, threading, time, traceback
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sweep

if os.name == "nt":
    import _winapi
    sweep.link_dir = lambda a, b: _winapi.CreateJunction(str(a), str(b))

# Co-op: the two copies reach each other by UDP; everything else (names, web, relays) stays shut.
ONLY_UDP = "(version 1)(allow default)(deny network*)(allow network* (local udp))(allow network-outbound (remote udp))(deny process-exec (literal \"/usr/bin/open\") (literal \"/usr/bin/osascript\"))"
NO_NET = "(version 1)(allow default)(deny network*)(deny process-exec (literal \"/usr/bin/open\") (literal \"/usr/bin/osascript\"))"


class Gone(Exception):
    """The game ended."""


def solve(a, b):
    """Gauss for the homography below."""
    n = len(b)
    m = [r[:] + [v] for r, v in zip(a, b)]
    for i in range(n):
        p = max(range(i, n), key=lambda k: abs(m[k][i]))
        m[i], m[p] = m[p], m[i]
        for k in range(n):
            if k != i:
                f = m[k][i] / m[i][i]
                m[k] = [x - f * y for x, y in zip(m[k], m[i])]
    return [m[i][n] / m[i][i] for i in range(n)]


def with_profile(box, change):
    """These entries in the sandbox's own profile."""
    if change:
        file = box.root / "local-profile.json"
        old = json.loads(file.read_text(encoding="utf-8")) if file.exists() else {}
        file.write_text(json.dumps({**old, **change}), encoding="utf-8")


LANGUAGE = 10
# --how: what every plain press of a case is made with.
HOW = "mouse"


def new_box(out, exe, data):
    """A folder of its own for one copy, in the language asked for."""
    box = sweep.Sandbox(out, exe, data)
    box.base.setdefault("settings.json", {})["language"] = LANGUAGE
    return box


class App:
    def __init__(self, box, out, name, window="1920x1080", settings=None, env=None, keep=False, profile=None):
        self.box, self.out, self.name, self.window = box, out, name, window
        self.env, self.p, self.now, self.heard, self.checks, self.peer = env or {}, None, {}, [], [], None
        self.others, self.seat = [], 0
        box.reset(settings=settings, keep_saves=keep)
        with_profile(box, profile)
        self.start()

    def start(self):
        """The app from its start to the home screen (again after `close`: the profile and saves stay)."""
        e = dict(os.environ, RRBTD6_AUTOTEST=str(self.out / f"{self.name}.end.png"), RRBTD6_WINDOW=self.window, RRBTD6_FRAMES="4000000000",
                 RRBTD6_DRIVE="1", RRBTD6_FRONT="main", RRBTD6_REAL_FX="1", RRBTD6_AUTOTEST_SAVES="1") | (PAD if HOW == "pad" else {}) | self.env
        cmd = [str(self.box.exe)]
        if sys.platform == "darwin":
            cmd = ["sandbox-exec", "-p", ONLY_UDP if "RRBTD6_COOP_PLAYTEST" in self.env else NO_NET] + cmd
        self.log = open(self.out / f"{self.name}.log", "a", encoding="utf-8")
        self.p = subprocess.Popen(cmd, cwd=self.box.dir, env=e, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.log,
                                  text=True, encoding="utf-8")
        self.read()

    def read(self, limit=180):
        t = threading.Timer(limit, self.p.kill)
        t.start()
        try:
            for line in self.p.stdout:
                if line.startswith("drive: "):
                    self.now = json.loads(line[7:])
                    self.heard += self.now["sounds"]
                    return self.now
            raise Gone(f"exit {self.p.wait()}")
        finally:
            t.cancel()

    def step(self, *ins, frames=2, real=0.0, **more):
        """These inputs within one frame, then `frames` frames (the first of them sees the inputs)."""
        try:
            self.p.stdin.write(json.dumps({"in": [list(i) for i in ins], "frames": frames, "real": real, **more}) + "\n")
            self.p.stdin.flush()
        except OSError:
            raise Gone(f"exit {self.p.wait()}")
        others = [o for o in self.others or ([self.peer] if self.peer else []) if o.p.poll() is None]
        for o in others:            # (The other players' copies run on meanwhile.)
            o.p.stdin.write(json.dumps({"in": [], "frames": frames, "real": real}) + "\n")
            o.p.stdin.flush()
        now = self.read()
        for o in others:
            o.read()
        return now

    def close(self):
        """The window closed: the end of the input."""
        if self.p and self.p.poll() is None:
            self.p.stdin.close()
            try:
                self.p.wait(20)
            except subprocess.TimeoutExpired:
                self.p.kill()
        self.log.close()

    def log_text(self):
        return (self.out / f"{self.name}.log").read_text(encoding="utf-8", errors="replace")

    # What is there.
    def m(self, key=None):
        s = self.now.get("match") or {}
        return s.get(key) if key else s

    def all(self, end):
        """Controls whose id has this as a part, or as its end when it starts with '/'."""
        hit = (lambda i: i.endswith(end)) if end.startswith("/") else (lambda i: re.search(end, i))
        return [c for c in self.now["controls"] if hit(c[0]) and not c[2] and c[1][2] > 0 and c[1][3] > 0]

    def has(self, end):
        return bool(self.all(end))

    def shows(self, what):
        """A picture drive.rs names: "emote 1 EmoteGG", "cash request: button"."""
        return any(re.search(what, i) for i in self.now.get("shown", ()))

    def dimmed(self, end):
        """A control is drawn in its Disabled colour."""
        return any(re.search(end, i) for i in self.now["dimmed"])

    def texts(self, part=""):
        return [t[1] for t in self.now["texts"] if re.search(part, t[0])]

    def says(self, words):
        return any(re.search(words, t[1]) for t in self.now["texts"])

    def at(self, what):
        """A place on the window: a control's id, "=words" (a text), "#id" (a text by its id), or a pair."""
        if not isinstance(what, str):
            return what
        if what.startswith("="):
            r = next((t[2] for t in self.now["texts"] if re.fullmatch(what[1:], t[1])), None)
        elif what.startswith("#"):
            r = next((t[2] for t in self.now["texts"] if re.search(what[1:], t[0])), None)
        else:
            r = next((c[1] for c in self.all(what)), None)
        if r is None:
            raise KeyError(f"not on the screen: {what}")
        return r[0] + r[2] / 2, r[1] + r[3] / 2

    def ground(self, x, y):
        """Where a map point is on the window."""
        g = self.m("grid")
        if self.m("menu"):
            g = getattr(self, "grid", None)     # (Behind a screen: where it was.)
        if not g:
            raise KeyError(f"no map behind the {self.m('menu')} screen")
        self.grid = g
        a, b = [], []
        for (wx, wy), (sx, sy) in g:
            a.append([wx, wy, 1, 0, 0, 0, -sx * wx, -sx * wy]); b.append(sx)
            a.append([0, 0, 0, wx, wy, 1, -sy * wx, -sy * wy]); b.append(sy)
        h = solve(a, b)
        w = h[6] * x + h[7] * y + 1
        return (h[0] * x + h[1] * y + h[2]) / w, (h[3] * x + h[4] * y + h[5]) / w

    # What a player does.
    def click(self, what, held=2, after=3, real=0.0):
        if HOW != "mouse":
            return self.press(HOW, what, real=real)
        return self.mouse(what, held, after, real)

    def mouse(self, what, held=2, after=3, real=0.0):
        x, y = self.at(what)
        self.step(("move", x, y), frames=1)
        self.step(("down",), frames=held)
        return self.step(("up",), frames=after, real=real)

    def tap(self, what, held=2, after=3, real=0.0):
        x, y = self.at(what)
        self.step(("touch", "start", x, y), frames=held)
        return self.step(("touch", "end", x, y), frames=after, real=real)

    def button(self, name, held=3, after=3, real=0.0):
        """A button of the made-up controller (PAD)."""
        self.step(("pad", name, True), frames=held)
        return self.step(("pad", name, False), frames=after, real=real)

    def under_hand(self, what):
        """The pointer stands on this control."""
        x, y = self.now["pointer"]
        if not isinstance(what, str):
            return math.hypot(x - what[0], y - what[1]) < 6
        if what[0] in "=#":
            # (The hand comes to rest at the button's own middle, a little off the text it is named by.)
            return math.hypot(x - self.at(what)[0], y - self.at(what)[1]) < 20
        r = next((c[1] for c in self.all(what)), None)
        return r is not None and r[0] <= x <= r[0] + r[2] and r[1] <= y <= r[1] + r[3]

    def dpad(self, what, most=30):
        """The D-pad's way to a control, always towards it; False: it leads nowhere there."""
        tried = {}
        for _ in range(most):
            if self.under_hand(what):
                return True
            (x, y), (a, b) = self.now["pointer"], self.at(what)
            ways = ["Right" if a > x else "Left", "Down" if b > y else "Up"]
            if abs(b - y) > abs(a - x):
                ways.reverse()
            # (Where it has been before the other way is next.)
            spot = round(x / 8), round(y / 8)
            n = tried[spot] = tried.get(spot, -1) + 1
            if n > 3:
                return False
            self.button(ways[n % 2], real=0.15)
        return self.under_hand(what)

    def stick(self, what, most=900):
        """The left stick pushed till the hand is there."""
        # (A hand the D-pad led to the shop's tiles leaves them, back to the map, with a real push only.)
        self.step(("stick", "LeftX", -1.0), frames=4)
        self.step(("stick", "LeftX", 0.0), frames=2)
        for _ in range(most):
            (x, y), (a, b) = self.now["pointer"], self.at(what)
            far = math.hypot(a - x, b - y)
            if far < 5:
                break
            push = 1.0 if far > 250 else 0.6 if far > 80 else 0.4 if far > 30 else 0.3
            self.step(("stick", "LeftX", (a - x) / far * push), ("stick", "LeftY", (y - b) / far * push), frames=1)
        self.step(("stick", "LeftX", 0.0), ("stick", "LeftY", 0.0), frames=3)
        return self.under_hand(what) if isinstance(what, str) else far < 12

    def pad(self, what, after=3, real=0.0):
        """The hand led there by the D-pad, or by the stick where that doesn't lead, then A."""
        by = "D-pad" if isinstance(what, str) and self.dpad(what) else "stick" if self.stick(what) else None
        self.by = by
        if by is None:
            raise KeyError(f"no controller's way to {what} from {self.now['pointer']}")
        return self.button("South", after=after, real=real)

    def press(self, how, what, real=0.0):
        """A press with the mouse, a finger or the controller."""
        return {"mouse": self.mouse, "finger": self.tap, "pad": self.pad}[how](what, real=real)

    def spam(self, what, n, gap=1):
        """n clicks at one place, `gap` frames down and up each, whatever opens meanwhile."""
        x, y = self.at(what)
        self.step(("move", x, y), frames=1)
        for _ in range(n):
            self.step(("down",), frames=gap)
            self.step(("up",), frames=gap)
        return self.now

    def key(self, name, held=2, after=3, real=0.0):
        self.step(("key", name, True), frames=held)
        return self.step(("key", name, False), frames=after, real=real)

    def wait(self, real):
        return self.step(frames=2, real=real)

    def until(self, test, limit=30.0, real=0.1):
        end = time.time() + limit
        while not test():
            if time.time() > end:
                return False
            self.wait(real)
        return True

    def set(self, **v):
        self.step(frames=2, set=v)
        return self.step(frames=2)

    def shot(self, name):
        self.step(frames=1, shot=str(self.out / f"{self.name}.{name}.png"))

    # Whole steps of a match.
    def begin(self, mode="Standard", difficulty="Easy", tile=1, hero=None):
        """From the home screen into a match on the first page's map `tile`."""
        self.until(lambda: self.has("Play/PlayAnim/Button"))
        self.wait(1.0)
        self.click("Play/PlayAnim/Button", real=1.2)
        if hero:
            self.click("ChangeHeroButton", real=1.5)
            for n in range(20):
                if not self.has(f"Heroes/Hero{n}$"):
                    self.step(("move", *self.at("Heroes/Hero8$")), ("wheel", -3), frames=3, real=0.6)
                self.click(f"Heroes/Hero{n}$", real=0.3)
                if hero in " ".join(self.texts("HeroName/TextName")):
                    break
            if self.has("HeroSelectCosts/SelectHero$"):
                self.click("HeroSelectCosts/SelectHero$", real=0.6)
            self.key("Escape", real=1.0)
        self.click(f"/Map_{tile}", real=1.2)
        self.click(f"Difficulties/{difficulty}/Button", real=1.2)
        if self.has(f"Modes/{mode}$"):
            self.click(f"Modes/{mode}$", real=1.0)
        if not self.until(lambda: self.m() and self.has("FastFoward-Go"), 120):
            raise Gone("no match")
        self.wait(1.5)
        self.sounds()

    def tile(self, kind):
        """The shop tile that puts this kind in the hand: scrolled to by the wheel and tried, then remembered."""
        order = self.__dict__.setdefault("order", {})
        for way in (0, *[-1] * 20, *[1] * 20):
            if way:
                self.step(("move", *self.at(r"Sorter/Tower\d+/Button$")), ("wheel", way), frames=3, real=0.6)
            for c in self.all(r"UITowers/Mask/Sorter/Tower\d+/Button$"):
                n = int(re.search(r"Tower(\d+)/", c[0])[1])
                if c[1][3] < 100:
                    continue            # (Cut off by the list's edge.)
                if n not in order and kind not in order.values():
                    self.click(c[0], real=0.45)
                    if self.m("placing"):
                        order[n] = self.m("placing")
                        self.key("Escape", real=0.1)
                if order.get(n) == kind:
                    return c[0]
        raise KeyError(f"no tile of {kind}")

    def place(self, tile, x, y):
        """The shop tile (its control), then a click on the map point, or on the next free one. The new tower's id, or None."""
        was = {t["id"] for t in self.m("towers")}
        self.click(tile)
        if not self.m("placing"):
            return None
        for r in range(0, 80, 8):
            for k in range(8 if r else 1):
                p = x + r * math.cos(k * math.pi / 4), y + r * math.sin(k * math.pi / 4)
                if abs(p[0]) < 135 and abs(p[1]) < 105:
                    self.click(self.ground(*p), after=6, real=0.1)
                    new = next((t["id"] for t in self.m("towers") if t["id"] not in was), None)
                    if new:
                        return new
                    if not self.m("placing") and self.peer:     # (On its way to the host and back.)
                        self.until(lambda: any(t["id"] not in was for t in self.m("towers")), 8)
                        return next((t["id"] for t in self.m("towers") if t["id"] not in was), None)
        return None

    def select(self, ident):
        """A click on a tower that stands there; its panel open."""
        if self.m("selected") != ident:
            self.click(self.tower(ident)["at"], real=0.4)
        return self.m("selected") == ident

    def tower(self, ident):
        return next((t for t in self.m("towers") if t["id"] == ident), None)

    def sounds(self):
        s, self.heard = self.heard, []
        return s

    def check(self, what, ok, more=""):
        self.checks.append((what, bool(ok), str(more)))
        print(f"{'ok  ' if ok else 'BAD '} {self.name}: {what}" + ("" if ok or more == "" else f" ({more})"), flush=True)
        return ok

    def show(self, part="", words=True):
        """Prints the screen: for writing a case."""
        for c in self.now["controls"]:
            if re.search(part, c[0]):
                print("  c", c[0], *c[1], "BLOCKED" if c[2] else "")
        if words:
            for t in self.now["texts"]:
                if re.search(part, t[0]):
                    print("  t", t[0], repr(t[1]))


CASES = {}
PAD = {"RRBTD6_AUTOTEST_PAD": "none"}        # (A made-up controller that only `button` and `stick` press.)
HOWS = ("mouse", "finger", "pad")


def case(f):
    CASES[f.__name__] = f
    return f


def up(path):
    return f"UpgradeObject_{path}/NextUpgrade$"


def money(words):
    n = re.sub(r"[^\d]", "", words[0]) if words else ""
    return int(n) if n else None


def rich(app, cash=5_000_000, **more):
    app.set(cash=cash, **more)


def left(app):
    """A tower left of the middle: its panel opens on the right, beside the shop."""
    ident = app.place("Tower1/Button", -40, 45)
    app.check("a tower is placed and its panel opens", ident and app.select(ident) and app.has("SelectedTowerWorth/Sell"), ident)
    return ident


@case
def shop(app):
    app.begin()
    m = app.m
    cash = m("cash")
    app.click("Tower2/Button")
    app.check("a tile puts its tower in the hand", m("placing") == "BoomerangMonkey", m("placing"))
    app.click("Tower3/Button")
    app.check("another tile changes it", m("placing") == "BombShooter", m("placing"))
    app.key("Escape")
    app.check("Escape puts it back, nothing paid", m("placing") is None and m("cash") == cash and not m("menu"), m())
    app.set(cash=10)
    app.click("Tower2/Button", real=0.6)
    app.check("a tower too dear isn't taken", m("placing") is None and not m("menu"), m("placing"))
    price = money(app.texts("Tower2/Button/Text"))
    app.set(cash=price)
    ident = app.place("Tower2/Button", -40, 45)
    app.check("the last cash buys it, at the price on its tile", ident and m("cash") == 0, m("cash"))
    app.set(cash=100000)
    n = len(m("towers"))
    app.click("Tower3/Button")
    x, y = app.ground(60, 45)
    app.step(("move", x, y))
    app.step(("down",), ("up",), ("down",), ("up",), frames=6)
    app.check("two clicks in one frame place one tower", len(m("towers")) <= n + 1, len(m("towers")))


@case
def panel(app):
    app.begin()
    m = app.m
    rich(app)
    ident = left(app)
    t = lambda: app.tower(ident)
    app.set(cash=119)
    app.sounds()
    app.click(up(1))
    app.check("an upgrade too dear isn't bought", t()["tiers"][0] == 0 and m("cash") == 119, (t()["tiers"], m("cash")))
    app.set(cash=money(app.texts("Object_1/NextUpgrade/Cost")))
    app.click(up(1))
    app.check("the last cash buys an upgrade", t()["tiers"][0] == 1 and m("cash") == 0, (t()["tiers"], m("cash")))
    price = money(app.texts("Object_1/NextUpgrade/Cost"))
    app.set(cash=price + 10)
    x, y = app.at(up(1))
    app.step(("move", x, y))
    app.step(("down",), ("up",), ("key", "Comma", True), frames=3)
    app.step(("key", "Comma", False))
    app.check("a click and its key in one frame never spend more than there is", m("cash") >= 0 and t()["tiers"][0] == 2 and m("cash") == 10, (t()["tiers"], m("cash")))
    names = []
    for _ in range(12):
        names += app.texts("TargetType/Text$")
        app.click("TargetType/ForwardsButton")
        if app.texts("TargetType/Text$") == names[:1]:
            break
    app.check("targeting goes round: First, Last, Close, Strong", names == ["First", "Last", "Close", "Strong"], names)
    app.click("TargetType/BackwardsButton")
    app.check("and back", app.texts("TargetType/Text$") == ["Strong"], app.texts("TargetType/Text$"))
    app.click("PauseButton/Button", real=0.5)
    app.key("Escape", real=0.5)
    app.check("the panel is there again after a pause", m("selected") == ident and not m("menu"), (m("selected"), m("menu")))
    app.select(ident)
    price, cash = money(app.texts("SellTxt")), m("cash")
    app.spam("SelectedTowerWorth/Sell$", 5)
    app.check("five clicks on Sell sell it once, for what it says", not t() and m("cash") == cash + price, (m("cash") - cash, price))
    app.check("nothing is held or chosen after it", m("selected") is None and m("placing") is None, (m("selected"), m("placing")))
    ident = left(app)
    price, cash = money(app.texts("SellTxt")), m("cash")
    x, y = app.at("SelectedTowerWorth/Sell$")
    app.step(("move", x, y))
    app.step(("down",), ("up",), ("key", "Comma", True), ("key", "Backspace", True), frames=4)
    app.step(("key", "Comma", False), ("key", "Backspace", False))
    app.wait(0.2)
    app.check("sold by click and key while upgrading, once", not t() and 0 <= m("cash") <= cash + price, (m("cash") - cash, price))


@case
def rounds(app):
    app.begin()
    m = app.m
    app.sounds()
    speed = m("speed")
    app.click("FastFoward-Go", real=0.3)
    app.check("Go starts the round, at the speed it was", m("active") and m("speed") == speed, (m("active"), m("speed")))
    app.click("FastFoward-Go", real=0.2)
    app.check("then it changes the speed", m("active") and m("speed") != speed, m("speed"))
    app.key("Space", real=0.2)
    app.check("so does Space", m("speed") == speed, m("speed"))
    app.click("PauseButton/Button", real=0.6)
    sim = m("sim")
    app.wait(0.5)
    app.check("the game stands still behind the pause screen", m("menu") == "Pause" and m("sim") == sim, (m("menu"), m("sim") - sim))
    auto = m("auto")
    app.click("ContinuousPlayHitBox", real=0.3)
    app.check("Auto Start switches", m("auto") != auto, m("auto"))
    app.click("Buttons/ContinueBtn", real=0.4)
    app.check("Continue closes the pause screen", not m("menu") and m("active"), m("menu"))
    app.set(speed=3)
    app.until(lambda: not m("active"), 60)
    app.wait(2.0)
    app.check("without Auto Start the next round waits", not m("active") and m("round") == 2, (m("active"), m("round")))
    app.click("PauseButton/Button", real=0.6)
    app.click("ContinuousPlayHitBox", real=0.3)
    app.key("Escape", real=0.4)
    app.click("FastFoward-Go", real=0.3)
    app.until(lambda: m("round") == 3, 60)
    app.wait(1.0)
    app.check("with it the next one comes by itself", m("active") and m("round") == 3, (m("active"), m("round")))
    app.spam("PauseButton/Button", 7)
    app.wait(0.5)
    app.check("clicking wildly on pause ends in the match or the pause screen", m("menu") in (None, "Pause"), m("menu"))


def lose(app, rnd=30):
    app.set(round=rnd, lives=1, cash=1000)
    if not app.m("active"):
        app.click("FastFoward-Go")
    app.set(speed=3)
    app.check("the match is lost", app.until(lambda: app.m("menu") == "Defeat", 90), app.m("menu"))
    app.wait(3.0)


@case
def defeat(app):
    app.begin()
    m = app.m
    app.place("Tower1/Button", -40, 45)
    lose(app)
    app.check("no lives left on the screen", app.texts("HealthGroup/Health") == ["0"], app.texts("HealthGroup/Health"))
    app.click("ReviewMapBtn", real=1.0)
    app.shot("review")
    app.check("Review Map shows the map", not m("menu"), m("menu"))
    app.click("ReviewMapReturn", real=1.5)
    app.check("its button brings the screen back", m("menu") == "Defeat", m("menu"))
    app.wait(1.5)
    app.click("ContinueButton$", real=0.5)
    app.check("Continue asks", app.has("CommonPopup.*ConfirmButton"))
    app.click("CommonPopup.*CancelButton", real=0.5)
    app.check("Cancel goes back to it", m("menu") == "Defeat" and not app.has("CommonPopup.*ConfirmButton"), m("menu"))
    app.click("ContinueButton$", real=0.5)
    app.spam("CommonPopup.*ConfirmButton", 5)
    app.wait(1.0)
    app.check("Continue plays the round again with full lives, once", m("lives") == 200 and m("round") == 30 and not m("over") and not m("menu") and len(m("towers")) == 1,
              (m("lives"), m("round"), m("menu"), m("cash"), len(m("towers"))))
    app.check("the shop and Go are there again after Review Map and Continue", app.has("Tower3/Button") and app.has("FastFoward-Go"))
    lose(app)
    app.click("RetryButton", real=0.6)
    if app.has("CommonPopup.*ConfirmButton"):
        app.spam("CommonPopup.*ConfirmButton", 5)
    app.wait(3.0)
    app.check("Restart begins anew", m("round") == 1 and not m("towers") and m("cash") == 850 and not m("menu") and not m("active"), {k: m(k) for k in ("round", "cash", "menu", "active", "lives")})
    lose(app)
    app.click("HomeButton", real=0.6)
    if app.has("CommonPopup.*ConfirmButton"):
        app.click("CommonPopup.*ConfirmButton", real=0.5)
    app.check("Home goes home", app.until(lambda: app.has("Play/PlayAnim/Button"), 40))


@case
def confirm_buttons(app):
    """Lock & Drop's confirm and cancel buttons, in the window whatever the mode."""
    seen = {}
    for difficulty, mode in (("Easy", "Standard"), ("Hard", "HalfCash"), ("Easy", "Sandbox")):
        app.close()
        app.box.reset(settings={"drop_and_lock": True})
        app.start()
        app.begin(mode, difficulty)
        app.click(app.tile("DartMonkey"), real=1.0)
        app.wait(1.0)
        app.step(("move", *app.ground(20, 20)))      # (They come once the pointer is over the map.)
        app.wait(1.5)
        now = {c[0].split("/")[-1]: [round(v) for v in c[1]] for c in app.now["controls"] if c[0].endswith(("CancelPurchaseButton", "ConfirmlPurchaseButton"))}
        seen[mode] = now
        w, h = app.now["window"]
        print("  ", mode, app.m("placing"), now, (w, h))
        app.shot(mode)
        app.check(f"{mode}: both are in the window", len(now) == 2 and all(r[2] > 20 and r[3] > 20 and r[0] >= 0 and r[1] >= 0 and r[0] + r[2] <= w and r[1] + r[3] <= h for r in now.values()), now)
        app.click("CancelPurchaseButton$", real=0.6)
        app.check(f"{mode}: cancel puts the tower back", app.m("placing") is None and not app.m("towers"), app.m("placing"))
        app.click(app.tile("DartMonkey"), real=0.5)
        app.step(("move", *app.ground(20, 20)))
        app.wait(1.0)
        app.click(app.ground(20, 20), real=0.5)
        app.check(f"{mode}: a click only sets it down", not app.m("towers"), app.m("towers"))
        app.click("ConfirmlPurchaseButton$", real=0.6)
        app.check(f"{mode}: confirm buys it", len(app.m("towers")) == 1, app.m("towers"))
    app.check("the same places in every mode", seen["Standard"] and seen["Standard"] == seen["HalfCash"] == seen["Sandbox"], seen)


@case
def nudge_mode(app):
    """The pause screen's Disable Nudge Mode: kept, and what it changes when a tower is let go where it can't stand."""
    m, switch = app.m, "DisableNudgeMode/DisableNudgeHitBox"
    track, free = (-40, -3), (60, 60)

    def let_go(what, stays, free=free):
        n = len(m("towers"))
        app.mouse(app.tile("DartMonkey"), real=0.5)
        app.mouse(app.ground(*track), real=0.4)
        app.check(f"{what}: on the track it is refused and stays in the hand", m("placing") and len(m("towers")) == n, m("placing"))
        app.mouse(app.ground(*free), real=0.4)
        app.check(f"{what}: {'pressed far off it is nudged, not picked up' if stays else 'the next click places it there'}", (len(m("towers")) == n) == stays, m("towers"))
        app.key("Escape", real=0.4) if m("placing") else None

    app.begin()
    rich(app, 50_000)
    app.click("PauseButton/Button", real=1.0)
    if HOW == "pad":
        app.check("a controller has no such switch", not app.has(switch))
        return
    app.check("the pause screen has the switch", app.has(switch))
    app.click("Buttons/ContinueBtn", real=0.8)
    let_go("nudging", True)
    app.click("PauseButton/Button", real=1.0)
    app.click(switch, real=0.6)
    app.shot("off")
    app.click("Buttons/ContinueBtn", real=0.8)
    let_go("switched off", False)
    app.close()
    app.start()
    app.begin()
    rich(app, 50_000)
    let_go("after a new start", False, (60, -60))


@case
def eighth_stat(app):
    """Seven stats are shared with other players; the eighth is refused, and the line that says so bumps."""
    app.until(lambda: app.has("Play/PlayAnim/Button"))
    app.wait(1.0)
    app.click("PlayerInfo/PlayerAvatar", real=1.5)
    line, toggles = "OverallStats/SharedStats$", "PlayerStats/Stats/AccountStat_.*/Toggle$"

    def wide():
        return max((t[2][2] for t in app.now["texts"] if re.search(line, t[0])), default=0)

    done, rest = set(), wide()
    said = lambda: " ".join(app.texts(line))
    for _ in range(40):
        c = next((c for c in app.all(toggles) if c[0] not in done and c[1][3] >= 30), None)
        if not c:
            app.step(("move", *app.at(toggles)), ("wheel", -3), frames=3, real=0.6)
            continue
        was = said()
        app.click(c[0], real=0.0)
        done.add(c[0])
        sizes = []
        for _ in range(12):
            app.wait(0.02)
            sizes.append(wide())
        if said() == was:
            app.shot("bump")
            app.check("the line bumps when one more is refused", max(sizes) > rest * 1.03, (rest, sizes))
            app.wait(1.0)
            app.check("and is as before", abs(wide() - rest) < 2 and said() == was, (rest, wide(), said()))
            return
    app.check("the eighth is refused", False, (len(done), said()))


@case
def editor_intro(app):
    """The Creator Hub's introduction to the Mod Editor: by its button, its pages, and before the first new mod only."""
    popup = "ModEditorFirstTimeInfoPopup/Panel/"
    ok, pip = popup + "OKButton$", popup + "Info/PagePips/Pip"

    def page():
        return " ".join(app.texts("InfoSlides/Page[0-9]+/Body"))

    def hub():
        app.until(lambda: app.has("Play/PlayAnim/Button"))
        app.wait(1.0)
        app.click("CoOp/CoopAnim/Button", real=2.0)
        app.click("TopButtons/Create$", real=2.0)

    hub()
    app.click("TopInfo/InfoPanelButton", real=1.2)
    app.check("the info button opens it", app.has(ok) and page())
    app.check("nothing under it takes a press", not app.has("DraftGrid/NewCellBtn"))
    first, seen = page(), []
    for n in range(5):
        seen.append(page())
        app.wait(1.8)
        app.shot(f"page{n + 1}")
        app.click(popup + "Info/Buttons/ArrowNext", real=0.4)
    app.check("five pages, and round again", len(set(seen)) == 5 and page() == first, (len(set(seen)), page()))
    app.click(popup + "Info/Buttons/ArrowPrev", real=0.4)
    app.check("back over the start to the last", page() == seen[4], page())
    if HOW == "pad":
        # (The dots that say which page it is are no stops for the hand, here or anywhere: controller/targets.rs. The arrows turn it.)
        for _ in range(2):
            app.click(popup + "Info/Buttons/ArrowNext", real=0.4)
        app.check("the arrow leads on to the second page", page() == seen[1], page())
    else:
        app.click(pip + "1$", real=0.4)
        app.check("a pip turns to its page", page() == seen[1], page())
    app.check("it turns by itself after 20 s", app.until(lambda: page() == seen[2], 24), page())
    app.click(ok, real=0.8)
    app.check("OK closes it, back to the hub", not app.has(ok) and app.has("DraftGrid/NewCellBtn"))
    app.click("DraftGrid/NewCellBtn", real=1.2)
    app.check("the first new mod shows it", app.has(ok))
    app.click(ok, real=1.5)
    app.check("then the editor opens", not app.has(ok) and not app.has("DraftGrid/NewCellBtn"))
    app.shot("editor")
    app.close()
    app.start()
    hub()
    app.click("DraftGrid/NewCellBtn", real=1.5)
    app.check("the next new mod goes straight to the editor", not app.has(ok) and not app.has("DraftGrid/NewCellBtn"))


@case
def victory(app):
    app.begin()
    m = app.m
    rich(app, 10_000_000)
    for x in (-60, -20, 20):
        ident = app.place("Tower3/Button", x, 45)
        if app.select(ident):
            for p, n in ((1, 5), (2, 2)):
                app.spam(up(p), n + 1, 2)
                app.wait(0.1)
    app.key("Escape")
    app.key("Escape") if m("menu") else None
    app.set(round=39, lives=5000)
    # (Go until the round runs: a click right after the Escapes was lost now and then.)
    for _ in range(3):
        app.wait(1.0)
        if m("active"):
            break
        app.click("FastFoward-Go", real=0.5)
    app.set(speed=3)
    # (Without Auto Start the round after it waits for Go.)
    app.until(lambda: m("menu") == "Victory" or not m("active") and not m("menu") and app.has("FastFoward-Go") and (app.click("FastFoward-Go", real=0.5) and False), 400)
    app.check("the last round is won", m("menu") == "Victory", (m("menu"), m("round"), m("lives")))
    app.wait(4.0)
    app.click("NextButton/NextButton", real=1.5)
    app.check("Next shows Home, Review Map and Freeplay", all(app.has(b) for b in ("HomeBtn", "ReviewMapBtn", "FreePlayBtn")))
    cash, towers = m("cash"), len(m("towers"))
    app.click("ReviewMapBtn", real=1.0)
    app.shot("review")
    app.check("Review Map shows the map with the shop and its return button", not m("menu") and app.has("Tower3/Button") and app.has("ReviewMapReturn"), m("menu"))
    app.check("its Upgrades button is greyed", app.dimmed("UpgradeTreeButton"))
    app.click("Tower3/Button", real=0.5)
    app.check("but no tower can be taken from it", not m("placing") and not m("menu"), (m("placing"), m("menu")))
    app.click("ReviewMapReturn", real=2.0)
    app.check("its button brings the screen back", m("menu") == "Victory", m("menu"))
    if app.has("NextButton/NextButton"):
        app.click("NextButton/NextButton", real=1.5)
    app.spam("FreePlayBtn", 4)
    app.wait(1.0)
    app.check("Freeplay goes on: towers, cash, shop and Go", m("freeplay") and not m("menu") and len(m("towers")) == towers and m("cash") >= cash and app.has("Tower3/Button") and app.has("FastFoward-Go"),
              {k: m(k) for k in ("freeplay", "menu", "cash", "round")})
    app.check("the next round is after the last", m("round") == m("last_round") + 1 or m("round") == 41, m("round"))


@case
def closing(app):
    """The app closed in the middle of a round, and played on from its save."""
    app.begin()
    m = app.m
    a = app.place("Tower1/Button", -40, 45)
    app.click("FastFoward-Go")
    app.set(speed=3)
    app.until(lambda: m("round") == 2 and m("active"), 60)
    app.wait(1.0)
    had = m("cash"), m("lives"), len(m("towers"))
    app.close()
    app.start()
    app.until(lambda: app.has("Play/PlayAnim/Button"))
    app.wait(1.5)
    app.click("Play/PlayAnim/Button", real=1.5)
    app.click("/Map_1", real=1.5)
    said = " ".join(app.texts("ContinueSavedGame/Body"))
    app.check("the map offers the saved game", app.has("ContinueSavedGame/Continue"), said)
    print("  it says", repr(said), "closed at", had)
    app.spam("ContinueSavedGame/Continue", 4)
    app.until(lambda: m() and app.has("FastFoward-Go"), 90)
    app.wait(1.5)
    app.check("played on from the round's start: towers and lives as they were", m("round") == 2 and not m("active") and len(m("towers")) == had[2] and m("lives") == had[1],
              {k: m(k) for k in ("round", "active", "lives", "cash", "menu")})
    app.check("not more cash than when it closed", 0 < m("cash") <= had[0], (m("cash"), had[0]))
    app.click("FastFoward-Go", real=0.5)
    app.check("Go plays it", m("active"), m())


MODES = [("Easy", "Standard", 850, 200, 1, 40), ("Easy", "Deflation", 20200, 200, 31, 60), ("Medium", "Standard", 850, 150, 1, 60),
         ("Hard", "Standard", 850, 100, 3, 80), ("Hard", "Impoppable", 850, 1, 6, 100), ("Hard", "Clicks", 650, 1, 6, 100),
         ("Hard", "HalfCash", 425, 100, 3, 80), ("Hard", "DoubleHpMoabs", 850, 100, 3, 80), ("Medium", "Reverse", 850, 150, 1, 60),
         ("Hard", "AlternateBloonsRounds", 850, 100, 3, 80), ("Hard", "MagicOnly", 850, 100, 3, 80), ("Medium", "Apopalypse", 850, 150, 1, 60),
         ("Medium", "MilitaryOnly", 850, 150, 1, 60), ("Easy", "PrimaryOnly", 850, 200, 1, 40), ("Easy", "Sandbox", None, None, 1, None)]


@case
def modes(app):
    for diff, mode, cash, lives, first, last in MODES:
        try:
            app.begin(mode, diff)
        except KeyError as e:
            app.check(f"{diff} {mode} starts", False, e)
            app.show("Mode", False)
            break
        m = app.m
        got = m("cash"), m("lives"), m("round"), m("last_round")
        app.check(f"{diff} {mode}: cash, lives, rounds", mode == "Sandbox" or got == (cash, lives, first, last), got)
        app.click("PauseButton/Button", real=0.6)
        app.click("Buttons/Home", real=0.6)
        if app.has("CommonPopup.*ConfirmButton"):
            app.click("CommonPopup.*ConfirmButton", real=0.5)
        if not app.check(f"{diff} {mode}: Home goes home", app.until(lambda: app.has("Play/PlayAnim/Button"), 40), m("menu")):
            app.show("Popup|Pause")
            break


@case
def hero(app):
    app.begin()
    m = app.m
    rich(app)
    h = app.place("Tower0/Button", -40, 45)
    app.check("the hero is placed and chosen", h and app.select(h))
    app.click("Tower0/Button")
    app.check("a second hero can't be taken", m("placing") is None, m("placing"))
    button = "HeroDetails/Buttons/UnlockNextLevel$"
    level = lambda: money(app.texts("CurrentUpgrade/UpgradeBar/Star/Text"))
    app.select(h)
    now, price, cash = level(), money(app.texts("UnlockNextLevel/Cost")), m("cash")
    app.click(button, real=0.3)
    app.check("a level costs what it says", level() == now + 1 and abs(cash - price - m("cash")) < 1.01, (now, level(), price, cash - m("cash")))
    app.set(cash=money(app.texts("UnlockNextLevel/Cost")) + 5)
    app.spam(button, 4)
    app.wait(0.3)
    app.check("four clicks with cash for one level buy one", level() == now + 2 and m("cash") >= 0, (level(), m("cash")))
    app.check("the level button is dimmed without the cash", app.dimmed(button), app.now["dimmed"])
    rich(app)
    app.wait(0.3)
    app.check("and lit with it", app.has(button) and not app.dimmed(button), app.now["dimmed"])
    app.click("FastFoward-Go", real=0.3)
    app.sounds()
    for b in ("AbilitiesContainer/Row1/B0", "AbilityButtons/Ability_1$"):
        app.check(f"an ability's button is there: {b}", app.has(b))
    used = m("abilities")
    app.click("AbilitiesContainer/Row1/B0", real=0.3)
    app.check("an ability just learnt still cools down", m("abilities") == used, (used, m("abilities")))
    app.set(speed=3)
    ready = app.until(lambda: app.sounds() is None or app.click("AbilitiesContainer/Row1/B0", real=0.3) and m("abilities") > used, 90, 0.5)
    app.check("the ability is used once it is ready", ready and m("abilities") == used + 1, (used, m("abilities")))
    heard = app.sounds()
    app.check("the ability is used, with its sound", any(not re.match("Pop|UI|Hit", s) for s in heard), heard)
    app.spam("AbilityButtons/Ability_1$", 3)
    app.key("1")
    app.check("it can't be used again while it cools down", m("abilities") == used + 1, (used, m("abilities")))
    app.select(h)
    price, cash = money(app.texts("SellTxt")), m("cash")
    app.click("SelectedTowerWorth/Sell$", real=0.3)
    if app.has("CommonPopup.*ConfirmButton"):
        app.click("CommonPopup.*ConfirmButton", real=0.3)
    app.check("the hero can be sold", not app.tower(h) and m("cash") >= cash + price - 1, (m("cash") - cash, price))
    app.wait(0.5)
    app.click("Tower0/Button")
    app.check("and bought again", m("placing") is not None, m("placing"))


SET_TARGET = "TSMActionButton$"
# Whose ability goes to a set point, and from which level (P-ABILSETPOINT).
POINT_HEROES = (("Gwendolin", 3), ("Ezili", 7), ("Obyn", 10))
LEVEL_UP = "HeroDetails/Buttons/UnlockNextLevel$"


def same_spot(t, at, off=3):
    """A tower's set point is this map point."""
    return bool(t and t["point"]) and math.hypot(t["point"][0] - at[0], t["point"][1] - at[1]) < off


def levels(app, ident, to):
    """The level button pressed until the hero has this level."""
    for _ in range(to + 4):
        if app.tower(ident)["tiers"][0] >= to or not app.has(LEVEL_UP):
            break
        was = app.tower(ident)["tiers"][0]
        app.click(LEVEL_UP, real=0.35)
        app.until(lambda: app.tower(ident)["tiers"][0] > was, 15)
        if app.tower(ident)["tiers"][0] != was + 1:
            app.check(f"one press, one level (from {was})", False, (app.tower(ident)["tiers"], app.m("cash"), app.texts("UnlockNextLevel")))
    return app.tower(ident)["tiers"][0]


def set_points(app, ident, who, hows=HOWS):
    """The Set Target button and a place on the map, by each device; the same in every copy. Within the hero's range, which some need."""
    x, y = app.tower(ident)["pos"]
    was = app.tower(ident)["point"]
    app.click(SET_TARGET, real=0.4)
    app.click(app.ground(x + 70 if x < 0 else x - 70, y), real=0.3)
    app.shot(f"{who.split()[0]}_far")
    app.check(f"{who}: a place out of its range isn't taken, and it goes on asking", app.m("picking") and app.tower(ident)["point"] == was, (app.m("picking"), app.tower(ident)["point"]))
    app.key("Escape", real=0.4)
    for how, off in zip(hows, ((18, -4), (-15, 12), (4, 20))):
        at = x + off[0], y + off[1]
        app.press(how, SET_TARGET, real=0.5)
        app.check(f"{who}, {how}: Set Target asks for a place", app.m("picking"), app.m("picking"))
        app.press(how, app.ground(*at), real=0.5)
        there = lambda: all(same_spot(a.tower(ident), at) for a in [app, *app.others])
        app.check(f"{who}, {how}: the place is set, the panel stays", app.until(there, 8) and not app.m("picking") and app.m("selected") == ident,
                  (at, [a.tower(ident)["point"] for a in [app, *app.others]], app.m("picking"), app.m("selected")))


@case
def hero_points(app):
    """Gwendolin's, Ezili's and Obyn's Set Target."""
    m = app.m
    for hero, first in POINT_HEROES:
        app.close()
        app.env = PAD
        app.start()
        app.begin(hero=hero)
        rich(app, lives=1_000_000)
        ident = app.place("Tower0/Button", -40, 45)
        app.check(f"{hero} stands and is chosen", ident and app.select(ident), ident)
        # (With every Knowledge item a hero starts at level 3, Empowered Heroes: Gwendolin has hers at once.)
        levels(app, ident, first - 1)
        app.check(f"{hero}: no Set Target at level {first - 1}", app.tower(ident)["tiers"][0] == first == 3 or app.tower(ident)["tiers"][0] == first - 1 and not app.has(SET_TARGET), app.tower(ident)["tiers"])
        levels(app, ident, first)
        app.check(f"{hero}: Set Target from level {first}", app.until(lambda: app.has(SET_TARGET), 3))
        app.wait(1.5)
        app.shot(hero)
        set_points(app, ident, hero)
        app.shot(f"{hero}_set")
        was = app.tower(ident)["point"]
        app.click(SET_TARGET, real=0.3)
        app.key("Escape", real=0.4)
        app.check(f"{hero}: Escape leaves the place as it was, without the pause screen", not m("picking") and not m("menu") and app.tower(ident)["point"] == was, (m("picking"), m("menu")))


def rosalia_targets(app, ident, who):
    row = r"TSMTheme\w+/TargetType"
    said = lambda: " ".join(app.texts(f"{row}/Text$"))
    state = lambda a=app: a.tower(ident)["target"]
    words = {}
    for how in HOWS if app.env.get("RRBTD6_AUTOTEST_PAD") else HOWS[:2]:
        for arrow, want in (("Forwards", ["Last", "Close", "Strong", "First"]), ("Backwards", ["Strong", "Close", "Last", "First"])):
            got = []
            for w in want:
                was = state()
                app.press(how, f"{row}/{arrow}Button$", real=0.3)
                app.until(lambda: all(state(a) != was for a in [app, *app.others]), 8)
                got.append(state())
                words.setdefault(state(), set()).add(said())
                if any(state(a) != state() for a in app.others):
                    got.append([state(a) for a in app.others])
            app.check(f"{who}, {how}: {arrow} goes round", got == want, got)
    app.check(f"{who}: a name for each on the panel", len(set.union(*words.values())) == 4 and all(len(w) == 1 for w in words.values()) and (LANGUAGE != 10 or all(w == {k} for k, w in words.items())), words)


@case
def rosalia(app):
    """Rosalia's target type row."""
    app.close()
    app.env = PAD
    app.start()
    app.begin(hero="Rosalia")
    rich(app)
    ident = app.place("Tower0/Button", -40, 45)
    app.check("Rosalia stands and is chosen", ident and app.select(ident), ident)
    app.wait(1.0)
    app.shot("panel")
    rosalia_targets(app, ident, "Rosalia")


def two_hands(app, ident, who):
    """Both rows, both arrows: a hand goes past the type the other one has."""
    hand = lambda side: f"TSMTargetType{side}Hand"
    state = lambda a: (a.tower(ident)["target"], a.tower(ident)["left"])
    shown = lambda: (" ".join(app.texts("TSMThemeSuperMonkey/Text$")), " ".join(app.texts(hand("Left") + "/Text$")))
    app.check(f"{who}: they begin as First and Strong", state(app) == ("First", "Strong") and (LANGUAGE != 10 or shown() == ("First", "Strong")), (state(app), shown()))
    for how in HOWS if app.env.get("RRBTD6_AUTOTEST_PAD") else HOWS[:2]:
        for side, arrow, want in (("Left", "Forwards", ("Last", "Close", "Strong")), ("Left", "Backwards", ("Close", "Last", "Strong")),
                                  ("Right", "Forwards", ("Last", "Close", "First")), ("Right", "Backwards", ("Close", "Last", "First"))):
            got = []
            for w in want:
                was = state(app)
                app.press(how, f"{hand(side)}/{arrow}Button$", real=0.3)
                app.until(lambda: all(state(a) != was for a in [app, *app.others]), 8)
                got.append(state(app)[side == "Left"])
                if LANGUAGE == 10 and shown() != state(app) or any(state(a) != state(app) for a in app.others) or state(app)[0] == state(app)[1]:
                    got.append(f"shown {shown()}, {[state(a) for a in [app, *app.others]]}")
            app.check(f"{who}, {how}: {side} {arrow} goes past the other hand's", got == list(want), got)


@case
def hands(app):
    """A Super Monkey's two hands (0-3-0)."""
    app.close()
    app.env = PAD
    app.start()
    app.begin()
    rich(app, 50_000_000)
    ident = app.place(app.tile("SuperMonkey"), -40, 45)
    app.check("a Super Monkey stands", ident and app.select(ident), ident)
    for _ in range(3):
        app.click(up(2), real=0.4)
    app.check("0-3-0", app.tower(ident)["tiers"] == [0, 3, 0], app.tower(ident)["tiers"])
    app.wait(0.5)
    app.shot("panel")
    two_hands(app, ident, "Super Monkey")


# Geraldo's towers that stay: their place in his shop and what it calls them.
STAYING = ((0, "Shooty Turret"), (4, "Rare Quincy Action Figure"), (15, "Paragon Power Totem"))


def item_card(app, n):
    """Item `n` of Geraldo's open shop scrolled into sight (by its price: the cards aren't named as buttons)."""
    price = f"#ItemGroup/Item{n}/.*CostBanner/Cost$"
    top = app.at("#Top/ShopTitle$")
    for way in (*[-1] * 30, *[1] * 30):
        if app.texts(price[1:]) and top[1] + 80 < app.at(price)[1] < app.at("SelectedTowerWorth/Sell$|UpgradeTreeButton$")[1] + 900:
            return price
        app.step(("move", top[0], top[1] + 250), ("wheel", way), frames=3, real=0.3)
    return None


def geraldo_sells(app, ident, who, names=STAYING, spots=((-70, 40), (-10, 48), (-45, 72)), hows=("mouse", "finger", "mouse")):
    """Each bought, placed, its panel's Sell worth something, sold once for that; in every copy."""
    purse = lambda a=app: a.m("wallets")[str(app.seat)] if a.m("wallets") else a.m("cash")
    for (number, name), at, how in zip(names, spots, hows):
        app.select(ident)
        app.click(SET_TARGET, real=1.0) if not app.texts("Top/ShopTitle") else None
        card = item_card(app, number)
        app.check(f"{who}: {name} is in the shop", card, app.texts("ItemGroup"))
        if not card:
            continue
        was, cash = {t["id"] for t in app.m("towers")}, purse()
        app.press(how, card, real=0.5)
        app.shot(f"{name.split()[0]}_shop")
        said = " ".join(app.texts("Info/ShopItemName"))
        app.check(f"{who}, {how}: the shop tells about {name}", LANGUAGE != 10 or not said or said.lower() == name.lower(), said)
        new = lambda: [t["id"] for t in app.m("towers") if t["id"] not in was]
        for off in ((0, 0), (8, 8), (-10, 10), (12, -8)):
            app.press(how, app.ground(at[0] + off[0], at[1] + off[1]), real=0.5)
            if app.until(lambda: new(), 5 if app.others else 1):
                break
        app.check(f"{who}, {how}: {name} is placed and paid", len(new()) == 1 and purse() < cash, (new(), cash, purse()))
        if not new():
            app.key("Escape", real=0.5)
            continue
        item = new()[0]
        for _ in range(3):
            if app.m("selected"):
                app.key("Escape", real=0.4)
        app.check(f"{who}: {name} opens its panel", app.select(item) and app.has("SelectedTowerWorth/Sell$"), app.m("selected"))
        app.wait(0.5)
        app.shot(f"{name.split()[0]}_panel")
        title = app.texts("TowerNameText$")
        app.check(f"{who}: its panel is {name}'s, short, with no level or upgrades", title and (LANGUAGE != 10 or " ".join(title[0].split()).lower() == name.lower()) and not app.texts("SelectedTowerOptions"), (title, app.texts("SelectedTowerOptions")))
        worth, cash = money(app.texts("SellTxt")), purse()
        app.press(how, "SelectedTowerWorth/Sell$", real=0.6)
        gone = app.until(lambda: not any(a.tower(item) for a in [app, *app.others]), 8)
        app.wait(0.5)
        app.check(f"{who}, {how}: {name} is sold for the {worth} it says", gone and worth and abs(purse() - cash - worth) < 1.01 and all(abs(purse(a) - purse()) < 1.01 for a in app.others),
                  (worth, cash, [purse(a) for a in [app, *app.others]]))


@case
def geraldo_sales(app):
    """Geraldo's Shooty Turret, Paragon Power Totem and Rare Quincy figure sold again."""
    app.begin(hero="Geraldo")
    rich(app, 50_000_000, round=30)
    ident = app.place("Tower0/Button", -40, 45)
    app.check("Geraldo stands and is chosen", ident and app.select(ident), ident)
    app.check("at level 20", levels(app, ident, 20) == 20, app.tower(ident)["tiers"])
    geraldo_sells(app, ident, "Geraldo")


@case
def hero_books(app):
    """Geraldo's shop and Corvus's spellbook."""
    m = app.m
    for hero, title in (("Geraldo", "Geraldo's Shop"), ("Corvus", "Spellbook")):
        app.begin(hero=hero)
        rich(app)
        h = app.place("Tower0/Button", -40, 45)
        shown = lambda: title in app.texts("Top/ShopTitle")
        app.check(f"{hero} stands and is chosen", h and app.select(h))
        app.sounds()
        app.click("TSMActionButton$", real=1.0)
        app.check(f"{hero}: his button opens it, with a sound", shown() and any(s.startswith(("OpenShop", "Spellbook")) for s in app.sounds()))
        app.key("Escape", real=0.8)
        app.check(f"{hero}: one Escape closes it and his panel, not the game's pause", not shown() and not m("selected") and not m("menu"), (shown(), m("selected"), m("menu")))
        app.select(h)
        app.check(f"{hero}: chosen again it is closed", not shown())
        if hero == "Geraldo":
            app.click("TSMActionButton$", real=1.0)
            price, left_, cash = money(app.texts("CostBanner/Cost")), app.texts("Available/Quantity")[0], m("cash")
            app.click("=" + re.escape(app.texts("CostBanner/Cost")[0]), real=0.5)
            app.check("Geraldo: an item in the hand costs nothing yet", m("cash") == cash and app.texts("Available/Quantity")[:1] in ([], [left_]))
            app.click(app.ground(-60, 60), real=0.5)
            app.check("Geraldo: placed, it is paid once", abs(cash - price - m("cash")) < 1.01, (cash - m("cash"), price))
            app.key("Escape", real=0.5) if m("selected") else None
            app.select(h)
            app.click("TSMActionButton$", real=1.0)
            app.check("Geraldo: one fewer in the shop", int(app.texts("Available/Quantity")[0].split("/")[0]) == int(left_.split("/")[0]) - 1, (left_, app.texts("Available/Quantity")[0]))
        else:
            app.click("TSMActionButton$", real=1.0)
            app.click("=" + app.texts("CostBanner/Cost")[0], real=0.5)
            app.check("Corvus: a spell is told about", app.texts("Info/ShopItemName") and app.texts("Info/ShopItemDescription"))
            mana = lambda: float(app.texts("ManaPoolText")[0].split("/")[0].replace(",", ""))
            app.check("Corvus: no cast without mana", mana() == 0 and not app.has("Info/ActivateButton"), mana())
            app.set(lives=1_000_000, round=25)
            app.click("FastFoward-Go") if not m("active") else None
            app.set(speed=3)
            app.check("Corvus: he gathers mana from bloons", app.until(lambda: mana() >= 120, 90), mana())
            app.shot("spell")
            app.sounds()
            had = mana()
            app.click("Info/ActivateButton", real=0.5)
            app.check("Corvus: the cast takes its mana", mana() < had, (had, mana()))
            print("  ", sorted(set(app.sounds())))
        app.close()
        app.start()


@case
def beasts(app):
    """Two Beast Handlers: a beast moved, then the smaller one's merged into the bigger one's."""
    app.begin()
    m = app.m
    rich(app)
    ids = []
    for at, n in (((-40, 45), 4), ((-60, 60), 3)):
        ids.append(app.place(app.tile("BeastHandler"), *at))
        app.select(ids[-1])
        for _ in range(n):
            app.click(up(2), real=0.4)
        app.key("Escape", real=0.3) if m("selected") else None
    big, small = ids
    app.check("two Beast Handlers with their dinos", app.tower(big)["tiers"] == [0, 4, 0] and app.tower(small)["tiers"] == [0, 3, 0], (app.tower(big), app.tower(small)))
    app.select(small)
    app.shot("panel")
    app.until(lambda: app.has("ButtonGroup/MoveButton$"), 5)
    app.click("ButtonGroup/MoveButton$", real=0.4)
    app.check("its beast's button asks for a place", m("picking"), m("picking"))
    app.click(app.ground(-70, 40), real=0.6)
    app.check("the place ends it", not m("picking"), m("picking"))
    app.key("Escape", real=0.3) if m("picking") else None
    app.select(small)
    app.click("InfoToggleButton", real=0.6)
    app.click("Upgrade_2/MergeBtnContainer/MergeButton", real=0.6)
    app.check("Merge asks for the other Beast Handler", app.says("merge into") and not m("selected"), app.texts("elect"))
    app.click(app.tower(big)["at"], real=1.0)
    app.check("chosen, both stay and there is no more to merge", {t["id"] for t in m("towers")} >= {big, small} and not app.says("merge into") and not app.has("MergeButton"), m("selected"))


@case
def boss(app):
    """Boss Challenge from the home screen."""
    app.until(lambda: app.has("Play/PlayAnim/Button"))
    app.wait(1.0)
    m = app.m
    app.click("BossChallenge/Button$", real=2.0)
    if app.has("BossChallenegeInfoPopup/Panel/OKButton"):
        app.click("BossChallenegeInfoPopup/Panel/OKButton", real=0.8)
    app.click("StartBossChallengeBtn", real=1.5)
    if not app.until(lambda: m() and app.has("FastFoward-Go"), 120):
        app.show()
        app.shot("start")
        raise Gone("no match")
    app.wait(1.5)
    app.check("the boss match starts", m("lives") > 0, m())
    said = " ".join(app.texts("BossArrivalTxt"))
    app.check("it says when the boss comes", "39 Rounds" in said, said)
    # A boss of nothing but time: strong towers, straight to its round.
    rich(app, 80_000_000, lives=1_000_000)
    for kind, at, path in (("SuperMonkey", (-40, 45), 1), ("SuperMonkey", (20, 20), 2), ("BombShooter", (-60, 60), 2), ("WizardMonkey", (60, 60), 1)):
        i = app.place(app.tile(kind), *at)
        app.select(i)
        for _ in range(5):
            app.click(up(path), real=0.1)
            if app.has("CommonPopup.*ConfirmButton"):
                app.click("CommonPopup.*ConfirmButton", real=0.4)
        app.key("Escape", real=0.2) if m("selected") else None
    app.set(round=39)
    app.click("FastFoward-Go") if not m("active") else None
    app.set(speed=3)
    app.check("the boss comes at its round", app.until(lambda: any("Tier" in t or "/" in t for t in app.texts("BossUi")) and m("round") >= 40, 120), (m("round"), app.texts("BossUi")))
    app.wait(3.0)
    app.check("its health and its sound", app.texts("BossHpTxt") and any(x.startswith("Boss") for x in app.sounds()), app.texts("BossUi"))
    app.shot("boss")
    app.click("PauseButton/Button", real=0.8)
    app.check("pause in a boss match", m("menu") == "Pause", m("menu"))
    app.click("Buttons/ContinueBtn", real=0.8)
    app.check("beaten, the next one is told", app.until(lambda: "Appears" in " ".join(app.texts("BossArrivalTxt")), 240, 0.5), app.texts("BossUi"))


def boss_match(app):
    m = app.m
    app.until(lambda: app.has("Play/PlayAnim/Button"))
    app.wait(1.0)
    app.click("BossChallenge/Button$", real=2.0)
    if app.has("BossChallenegeInfoPopup/Panel/OKButton"):
        app.click("BossChallenegeInfoPopup/Panel/OKButton", real=0.8)
    app.click("StartBossChallengeBtn", real=1.5)
    if not app.until(lambda: m() and app.has("FastFoward-Go"), 120):
        raise Gone("no match")
    app.wait(1.5)


@case
def boss_end(app):
    """A Boss Challenge lost, tried again and begun again; the fifth boss."""
    boss_match(app)
    m = app.m
    wait = lambda: " ".join(app.texts("BossArrivalTxt"))

    def lose():
        app.set(round=39, lives=1)
        app.click("FastFoward-Go") if not m("active") else None
        app.set(speed=3)
        ok = app.until(lambda: m("menu") == "Defeat", 120)
        app.wait(4.0)
        return ok

    app.check("the boss match is lost", lose() and "defeated you" in " ".join(app.texts("BossDefeatPanel")), app.texts("BossDefeatPanel"))
    app.spam("BossDefeatPanel.*ContinueButton$", 4)
    app.wait(1.0)
    app.check("Retry From Round asks once", app.says("this round again"), app.texts("Popup"))
    app.click("CommonPopup.*ConfirmButton", real=1.0)
    app.check("Retry From Round goes on at that round, once", app.until(lambda: not m("menu"), 30) and m("round") == 39 and m("lives") > 0, m())
    app.check("and lost again", lose(), m("menu"))
    app.spam("BossDefeatPanel.*RetryButton$", 4)
    app.wait(1.0)
    app.check("Restart asks once", app.says("sure you wish to restart"), app.texts("Popup"))
    app.click("CommonPopup.*ConfirmButton", real=1.5)
    app.until(lambda: not m("menu"), 40)
    app.wait(1.5)
    app.check("a new boss match: round 1, the boss in 39 rounds", m("round") == 1 and not m("towers") and "39 Rounds" in wait(), (m("round"), wait()))
    rich(app, 900_000_000, lives=1_000_000)
    app.set(round=119)
    app.click("FastFoward-Go") if not m("active") else None
    app.set(speed=3)
    app.check("the fifth boss comes at 120", app.until(lambda: "3,000,000" in " ".join(app.texts("BossHpTxt")), 90, 0.5), app.texts("BossUi"))


@case
def scrapper(app):
    """Bloonscrapper: targeting, scrap, deposit."""
    app.begin()
    m = app.m
    rich(app, 900_000)
    ident = app.place(app.tile("Bloonscrapper"), -40, 45)
    app.select(ident)
    seen = []
    for _ in range(4):
        seen += app.texts("TargetType")
        app.click("TargetType/ForwardsButton", real=0.3)
    app.check("its targeting", seen == ["First", "Last", "Close", "Strong"] and app.texts("TargetType") == ["First"], seen)
    for _ in range(5):
        app.click(up(2), real=0.3)
    app.check("scrap counted from nothing", "0/1000" in app.texts("CashAndScrap"), app.texts("CashAndScrap"))
    cash = m("cash")
    app.sounds()
    app.click("BankDepositBtn", real=0.4)
    app.check("a deposit: $1,000 for 500 scrap, with a sound", cash - m("cash") == 1000 and "500/1000" in app.texts("CashAndScrap") and app.sounds(), (cash - m("cash"), app.texts("CashAndScrap")))
    app.click("BankDepositBtn", real=0.4)
    app.spam("BankDepositBtn", 4)
    app.click("BankDepositBtn", real=0.4)
    # (scrapOverfillPercentage 100: twice the capacity, Bloonscrapper.OnTsmThemeAction @0x18102c710.)
    app.check("full at twice its capacity, no more is taken", cash - m("cash") == 4000 and "2000/1000" in app.texts("CashAndScrap"), (cash - m("cash"), app.texts("CashAndScrap")))


@case
def powers(app):
    """Every Power of the profile, used in a match: taken once from the profile, no cash, Cancel gives it back."""
    ids = ["SwordOfPower", "SheRa", "BattleCat", "Skeletor", "BananaFarmerPro", "SuperMonkeyBeacon", "MonkeyBoostPro", "TechBotPrime",
           "PortableLakePro", "SuperMonkeyStorm", "MonkeyBoost", "Thrive", "DartTime", "CashDrop", "BananaFarmer", "Pontoon", "RoadSpikes",
           "GlueTrap", "MoabMine", "CamoTrap", "PortableLake", "TechBot", "EnergisingTotem", "CaveMonkey"]
    file = app.box.root / "local-profile.json"
    app.close()
    profile = json.loads(file.read_text(encoding="utf-8")) if file.exists() else {}
    profile["powers"] = {k: 3 for k in ids}
    file.write_text(json.dumps(profile), encoding="utf-8")
    app.start()
    held = lambda: json.loads(file.read_text(encoding="utf-8"))["powers"]
    m = app.m
    spots = [(x, y) for y in (0, 20, 45, -20, -60, 60, 75, -75, -3, 90, -40, -90) for x in (-125, -100, -75, -40, -20, 0, 20, 45, 60, 75, 100, 125)]
    unused = []
    app.begin()
    for n, name in enumerate(ids):
        if n and n % 6 == 0:
            app.close()
            app.start()
            app.begin(tile=1 + n // 6)          # (The last map holds a saved game.)
        app.set(cash=5000, lives=200)
        if not m("active"):
            app.click("FastFoward-Go", real=0.3)
        if not app.has(r"Sorter/Power\d+/Button$"):
            app.click("PowersButton", real=0.9)
        tile = f"Sorter/Power{n}/Button$"
        for _ in range(8):
            if app.has(tile) and app.all(tile)[0][1][3] > 85:
                break
            app.step(("move", *app.at(r"Sorter/Power\d+/Button$")), ("wheel", -2), frames=3, real=0.4)
        before = held()
        app.click(tile, real=0.4)
        if n == 0:
            app.click("CancelPurchaseButton", real=0.4)
            app.check("a Power cancelled is not used", held() == before)
            app.click(tile, real=0.4)
        app.sounds()
        for at in spots:
            app.click(app.ground(*at), real=0.1)
            if held() != before:
                break
        after = held()
        if after == before:
            unused.append(name)
            print("   not used:", name, app.texts("Popup")[:3], flush=True)
            if app.has("CancelPurchaseButton"):
                app.click("CancelPurchaseButton", real=0.3)
            continue
        app.wait(0.4)
        # (CaveMonkey's TowerModel is the only one with no CreateSoundOnTowerPlaceModel: silent in 58.2 too.)
        app.check(f"{name}: one used, with a sound", after == {**before, name: 2} and (len(app.sounds()) > 0 or name == "CaveMonkey"), [k for k in before if after.get(k) != before[k]])
        app.shot(name)
    app.check("only the Pontoon finds no place here (no water)", unused == ["Pontoon"], unused)


@case
def sandbox(app):
    app.begin("Sandbox")
    m = app.m
    app.check("sandbox: cash and lives", m("cash") >= 9_999_999 and m("lives") == 999_999, (m("cash"), m("lives")))
    ident = app.place(app.tile("DartMonkey"), -40, 45)
    app.click("ToggleBloons", real=1.0)
    app.check("the bloon menu opens", app.has("BloonList/Red$"))
    if HOW == "pad":
        # (The shop's tiles lie under the bloon menu.)
        under = [c[0] for c in app.all(r"Sorter/Tower\d+/Button$")]
        stops = set()
        for way in ["Down"] * 6 + ["Left"] * 3 + ["Up"] * 6 + ["Right"] * 4:
            app.button(way, real=0.15)
            stops |= {c for c in under if app.under_hand(c)}
        app.check("the D-pad keeps to the bloon menu", not stops, stops)
    app.click("BloonList/Red$", real=0.3)
    app.check("Red sends bloons", m("bloons") > 0, m("bloons"))
    app.click("BloonList/Bad$", real=0.3)
    there = m("bloons")
    app.click("Toggles/CamoToggle", real=0.2)
    app.click("DestroyBloonsBtn", real=0.4)
    if app.has("CommonPopup.*ConfirmButton"):
        app.click("CommonPopup.*ConfirmButton", real=0.4)
    app.check("Destroy Bloons leaves none", there > 0 and m("bloons") == 0, (there, m("bloons")))
    app.click("RoundSpawn/Go", real=0.6)
    app.check("the round's arrow sends a round", app.until(lambda: m("bloons") > 0, 10), m("bloons"))
    app.click("SBPowersBtn$", real=0.8)
    app.check("its Powers open", app.has("Power0/Button"))
    app.click("DestroyBloonsBtn", real=0.4)
    before = m("bloons")
    for n in range(10):
        app.click(f"Sorter/Power{n}/Button$", real=0.15)
    app.check("a click on the Powers doesn't reach the bloon list behind them", m("bloons") <= before, (before, m("bloons")))
    app.check("with the pointer on the Powers, the buttons beside them stay in reach", app.has("DestroyMonkeysBtn"))
    app.click("DestroyMonkeysBtn", real=0.6) if app.has("DestroyMonkeysBtn") else None
    if app.has("CommonPopup.*ConfirmButton"):
        app.click("CommonPopup.*ConfirmButton", real=0.6)
    app.check("Destroy Monkeys takes the towers", not app.tower(ident), m("towers"))


@case
def touch(app):
    """With a finger."""
    app.begin()
    m = app.m
    rich(app, 50_000)

    def drag(tile, to):
        (x, y), (a, b) = app.at(tile), app.ground(*to)
        app.step(("touch", "start", x, y), frames=2)
        for k in range(1, 11):
            app.step(("touch", "move", x + (a - x) * k / 10, y + (b - y) * k / 10), frames=2)
        app.step(("touch", "end", a, b), frames=5, real=0.4)

    app.tap("Tower1/Button", real=0.4)
    app.tap(app.ground(-40, 45), real=0.4)
    app.check("tile, then the map: placed", len(m("towers")) == 1 and not m("placing"), len(m("towers")))
    price, cash = money(app.texts("Tower2/Button/Text")), m("cash")
    drag("Tower2/Button", (60, 60))
    app.check("a tile dragged to grass places it for its price", len(m("towers")) == 2 and abs(cash - price - m("cash")) < 1.01, (len(m("towers")), cash - m("cash"), price))
    cash = m("cash")
    drag("Tower2/Button", (-40, -3))
    app.check("dragged onto the track it isn't bought", len(m("towers")) == 2 and m("cash") == cash)
    app.key("Escape", real=0.3) if m("placing") else None
    first = m("towers")[0]
    app.tap(first["at"], real=0.5)
    app.check("a tapped tower is chosen", m("selected") == first["id"], m("selected"))
    app.tap(up(1), real=0.3)
    app.check("a tapped upgrade is bought once", app.tower(first["id"])["tiers"] == [1, 0, 0], app.tower(first["id"]))
    app.tap("CloseButton$", real=0.4)
    app.check("its X closes the panel", not m("selected"))
    app.tap("FastFoward-Go", real=0.4)
    app.check("Go", m("active"))
    app.tap("PauseButton/Button", real=0.8)
    app.check("pause", m("menu") == "Pause", m("menu"))
    app.tap("Buttons/ContinueBtn", real=0.8)
    app.check("and on", not m("menu"), m("menu"))


@case
def chimps(app):
    app.begin("Clicks", "Hard")
    m = app.m
    ident = app.place("Tower1/Button", -40, 45)
    app.select(ident)
    cash = m("cash")
    app.click("PowersButton", real=0.6)
    app.check("the Powers button, struck through, opens nothing in CHIMPS", not app.has("PowersMenu/"))
    app.select(ident)
    if app.has("SelectedTowerWorth/Sell$"):
        app.click("SelectedTowerWorth/Sell$", real=0.3)
    app.key("Backspace", real=0.3)
    app.check("nothing can be sold", app.tower(ident) and m("cash") == cash, (m("cash"), cash))
    app.key("Escape")
    app.click("FastFoward-Go") if not m("active") else None
    app.set(speed=3, round=40)
    app.check("the match is lost", app.until(lambda: m("menu") == "Defeat", 90), m("menu"))
    app.wait(3.0)
    app.check("no Continue in CHIMPS", not app.has("ContinueButton$"))
    app.show("DefeatUI")


@case
def paragon(app):
    app.begin()
    m = app.m
    rich(app, 50_000_000)
    ids = []
    for path, at in zip((1, 2, 3), ((-40, 45), (-40, 20), (-60, 60))):
        ids.append(app.place("Tower1/Button", *at))
        app.select(ids[-1])
        app.spam(up(path), 9, 2)
        app.wait(0.5)
    none = lambda: not any(t["paragon"] is not None for t in m("towers"))
    app.check("repeated clicks end at the question", m("menu") == "Paragon" and none() and len(m("towers")) == 3, m("menu"))
    cash, chosen = m("cash"), m("selected")
    app.click("ParagonConfirmationPopup/AnimatedObject/Cancel", real=0.6)
    app.check("Cancel buys nothing and leaves the panel", not m("menu") and none() and m("cash") == cash and m("selected") == chosen and app.has("SelectedTowerWorth/Sell"), (chosen, m("selected")))
    app.click(up(3), real=0.6)
    app.check("asked again", m("menu") == "Paragon", m("menu"))
    app.spam("ParagonConfirmationPopup/AnimatedObject/Confirm", 4)
    app.wait(4.0)
    app.check("OK, repeated, buys one Paragon of the three", len(m("towers")) == 1 and not none() and m("cash") < cash and not m("menu"), (len(m("towers")), m("cash"), m("menu")))


@case
def temple(app):
    """Towers before it in the list are sacrificed; the panel stays the temple's."""
    app.begin()
    m = app.m
    rich(app, 50_000_000)
    for at in ((-40, 45), (-60, 60)):
        app.place("Tower1/Button", *at)
    ident = app.place(app.tile("SuperMonkey"), -40, 20)
    after = app.place(app.tile("DartMonkey"), 100, 60)
    app.check("a Super Monkey stands among them", ident and after and app.select(ident), (ident, after))
    before = len(m("towers"))
    for _ in range(4):
        app.click(up(1), real=0.3)
        if app.has("CommonPopup.*ConfirmButton"):
            app.click("CommonPopup.*ConfirmButton", real=0.6)
    app.wait(1.5)
    app.check("the temple took towers", app.tower(ident) and len(m("towers")) < before, (before, len(m("towers"))))
    app.check("its panel is still the one shown", m("selected") == ident and app.has("SelectedTowerWorth/Sell"), (ident, m("selected")))
    others = {t["id"] for t in m("towers")} - {ident}
    app.click("SelectedTowerWorth/Sell$", real=0.5)
    app.check("Sell sells the temple and nothing else", {t["id"] for t in m("towers")} == others, others)


@case
def panels(app):
    """The panels with buttons of their own: bank, Mortar, Ace, Heli, Dartling."""
    app.begin()
    m = app.m
    rich(app, 50_000_000)

    def stand(kind, at, path=1, n=1):
        i = app.place(app.tile(kind), *at)
        app.check(f"{kind}: stands and is chosen", i and app.select(i), i)
        for _ in range(n):
            app.click(up(path), real=0.2)
        return i

    def round_target(kind, seen=2):
        said = lambda: " ".join(app.texts("TargetType/Text"))
        names = [said()]
        for _ in range(12):
            app.click("TargetType/ForwardsButton", real=0.1)
            if said() == names[0]:
                break
            names.append(said())
        app.click("TargetType/BackwardsButton", real=0.1)
        app.check(f"{kind}: its ways to target go round", len(names) >= seen and said() == names[-1], names)
        print("  ", kind, names)

    bank = stand("BananaFarm", (-40, 45), 2, 3)
    app.check("bank: nothing in it at first", money(app.texts("BankCollect/.*Cost/Text")) == 0, app.texts("BankCollect"))
    app.key("Escape")
    mortar = stand("MortarMonkey", (60, -60))
    app.click("TSMActionButton$", real=0.3)
    app.check("Mortar: Set Target asks for a place", m("picking"), m("picking"))
    app.click(app.ground(0, 0), real=0.3)
    app.check("Mortar: the place ends it, the panel stays", not m("picking") and m("selected") == mortar, (m("picking"), m("selected")))
    app.click("TSMActionButton$", real=0.3)
    app.key("Escape", real=0.3)
    app.check("Mortar: Escape ends it too, without the pause screen", not m("picking") and not m("menu"), (m("picking"), m("menu")))
    app.key("Escape", real=0.3)
    if m("menu"):
        app.key("Escape", real=0.6)
    stand("MonkeyAce", (60, 60))
    round_target("Ace")
    app.click("ReverseToggle", real=0.2)
    app.check("Ace: the direction button keeps the panel", app.has("ReverseToggle") and m("selected"))
    app.key("Escape")
    stand("HeliPilot", (60, 30))
    round_target("Heli")
    app.key("Escape")
    stand("DartlingGunner", (20, -60))
    round_target("Dartling")
    app.key("Escape")
    app.click("FastFoward-Go")
    app.set(speed=3)
    app.until(lambda: m("round") >= 3, 120)
    app.select(bank)
    app.sounds()
    held, cash = money(app.texts("BankCollect/.*Cost/Text")), m("cash")
    app.spam("BankCollectBtn$", 3)
    app.wait(0.3)
    app.check("bank: repeated Collect pays what it said, once", held > 0 and held - 1 <= m("cash") - cash < held * 1.9, (held, m("cash") - cash))
    app.check("bank: with a sound", app.sounds() != [])
    print("   bank sounds", held, m("cash") - cash)


@case
def monkey(app, seed=1, steps=1500):
    """Random presses, often two in a frame, on everything but the ways out. What must hold always is checked after each."""
    r = random.Random(seed)
    app.begin()
    m = app.m
    rich(app, 3_000_000, lives=1_000_000)
    app.set(speed=3)
    out = re.compile("Buttons/(Home|Store|Restart)|HomeButton|RetryButton|Hotkeys|Accessibility|EditButton|Trophy|Webstore")
    keys = ["Q", "W", "E", "R", "T", "Y", "Z", "X", "C", "V", "B", "N", "M", "Comma", "Period", "Slash", "Backspace", "Tab", "Space", "Escape", "1", "2", "3", "4"]
    bad, last = {}, []
    trail = open(app.out / f"{app.name}.trail.txt", "w", encoding="utf-8")
    for n in range(steps):
        before = dict(m())
        ins, did = [], []
        for _ in range(r.choice((1, 1, 1, 2, 2, 3))):
            k = r.random()
            if k < 0.2:
                key = r.choice(keys)
                ins += [("key", key, True), ("key", key, False)]
                did.append(key)
            elif k < 0.55 and app.m("grid") and not m("menu") and not app.has("Popup"):
                p = app.ground(r.uniform(-130, 130), r.uniform(-100, 100))
                ins += [("move", *p), ("down",), ("up",)]
                did.append(f"map {p[0]:.0f},{p[1]:.0f}")
            else:
                c = [c for c in app.now["controls"] if not c[2] and c[1][2] > 0 and not out.search(c[0])]
                if c:
                    c = r.choice(c)
                    p = c[1][0] + c[1][2] / 2, c[1][1] + c[1][3] / 2
                    ins += [("move", *p), ("down",), ("up",)]
                    did.append(c[0].split("/", 1)[-1][-60:])
        app.step(*ins, frames=r.choice((1, 1, 2, 5, 20)))
        print(n, " + ".join(did), "|", m("menu"), m("placing"), m("selected"), m("cash"), m("round"), len(m("towers") or []), file=trail, flush=True)
        last = (last + [" + ".join(did)])[-6:]
        if m() and m("placing") and m("selected"):
            app.step(frames=1)          # (The panel goes on the frame after the tile's press.)
        s = m()
        if not s or not before:
            continue
        paragons = lambda x: sum(t["paragon"] is not None for t in x["towers"])
        rules = {"cash below 0": s["cash"] < 0, "holding a tower with another's panel open": s["placing"] and s["selected"],
                 "a tower chosen that isn't there": s["selected"] and not any(t["id"] == s["selected"] for t in s["towers"]),
                 "a Paragon without the question": paragons(s) > paragons(before) and before["menu"] != "Paragon"}
        for k, v in rules.items():
            if v and k not in bad:
                bad[k] = (n, last[:])
                app.shot(f"monkey_{len(bad)}")
        if m("won") or m("over"):
            app.set(lives=1_000_000)
    for k in ("cash below 0", "holding a tower with another's panel open", "a tower chosen that isn't there", "a Paragon without the question"):
        app.check(f"never: {k}", k not in bad, bad.get(k))
    print("  at the end", {k: m(k) for k in ("cash", "lives", "round", "menu", "sim")}, len(m("towers") or []), "towers")


def party(app, n=2, rules="round=1:cash=100000:lives=200", tile_map="Tutorial", mode=None, both=None, guest_env=None, guest_settings=None, lag=None, profile=None, limit=240, host_settings=None):
    """The app and n - 1 more copies in one co-op match: [host, guest, ...]. A step of one lets the others run as long. `lag`: every guest's line."""
    app.close()
    code, port = app.out / "invite.txt", app.out / "port.txt"
    code.unlink(missing_ok=True)
    port.unlink(missing_ok=True)
    states = [app.out / f"{app.name}.{i}.digests" for i in range(n)]
    for f in states:
        f.unlink(missing_ok=True)
    env = {"RRBTD6_COOP_PLAYTEST": "1", "RRBTD6_COOP_ANY_PLATFORM": "1", "RRBTD6_COOP_TEST_NO_RELAY": "1", "RRBTD6_COOP_TEST_LOCAL": str(port), "RRBTD6_COOP_TEST_PLAYERS": str(n),
           "RRBTD6_FRONT": "coop_lobby", **(both or {})}
    app.env = {**env, "RRBTD6_COOP_HOST": "1", "RRBTD6_COOP_MAP": tile_map, "RRBTD6_COOP_INVITE_OUT": str(code), "RRBTD6_COOP_DIGESTS": str(states[0]),
               **({"RRBTD6_COOP_CUSTOM": rules} if rules else {}), **({"RRBTD6_COOP_MODE": mode} if mode else {})}
    if host_settings:
        app.box.reset(settings=host_settings)
    with_profile(app.box, profile)
    app.start()
    if not app.until(lambda: code.exists() and port.exists(), 60):
        raise Gone("the host gave no invite")
    table = [app]
    for i in range(1, n):
        side = app.out / ("guest" if i == 1 else f"guest{i}")
        side.mkdir(exist_ok=True)
        box = new_box(side, app.box.exe, app.box.data)
        guest = App(box, app.out, f"{app.name}.guest" + (str(i) if i > 1 else ""), app.window, profile=profile, settings=guest_settings,
                    env={**env, "RRBTD6_COOP_JOIN": f"@{code}", "RRBTD6_COOP_DIGESTS": str(states[i]), **({"RRBTD6_COOP_TEST_LAG": lag} if lag else {}), **(guest_env or {})})
        guest.checks, guest.seat = app.checks, i
        table.append(guest)
        for a in table:
            a.others = [o for o in table if o is not a]
            a.peer = a.others[0]
    if not app.until(lambda: all(a.m() and a.has("FastFoward-Go") for a in table), limit):
        raise Gone(f"no match: {[a.texts()[:12] for a in table]}")
    app.wait(1.5)
    for a in table:
        a.sounds()
    app.states = states
    return table


def pair(app, *rules, **more):
    """Two of them: (host, guest)."""
    return tuple(party(app, 2, *rules, **more))


def agree(app, what, least=100, stopped=False):
    """Every copy's state is the same in every frame they all played."""
    logs = [dict(l.split(" ", 1) for l in f.read_text().splitlines() if l.count(" ") >= 5) for f in app.states]
    common = sorted(set.intersection(*map(set, logs)), key=int)
    diff = next((f for f in common if len({l[f] for l in logs}) > 1), None)
    app.check(f"{what}: one match in all copies", len(common) >= least and diff is None, (len(common), diff, [l[diff][65:] for l in logs] if diff else ""))
    # (`stopped`: the case itself took somebody out.)
    app.check(f"{what}: nobody dropped or set right", not any(re.search(r"[Rr]esync|panicked" if stopped else r"Co-op stopped|[Rr]esync|panicked", a.log_text()) for a in [app, *app.others]), "")


# The match screen in co-op: two copies. (`set` does nothing there: the rules prepare the match.)
OK = "CommonPopup/.*ConfirmButton$"
LOSING = "round=20:cash=100000:lives=5"      # (Two Dart Monkeys lose it in round 21.)


def put_away(a):
    if a.m("selected") or a.m("placing"):
        a.key("Escape", real=0.4)


def screen(a):
    """The match screen's controls, without the shop's list."""
    return {c[0] for c in a.all(".") if "Sorter" not in c[0]}


def as_before(a, before, what):
    """The shop, Go and the rest are there again, nothing is left over, nothing is cut."""
    now = screen(a)
    a.check(f"{what}: the match screen is whole", before <= now and now - before <= {i for i in now if "Ability" in i} and not a.m("clip") and not a.m("menu"),
            ("missing", sorted(before - now)[:8], "extra", sorted(now - before)[:8], a.m("clip"), a.m("menu")))


def notice(a, what):
    """"Game Continued" / "Game Restarted" of the other player, closed by its OK."""
    a.check(f"{what}: told of it", a.until(lambda: a.has(OK), 15), a.texts("opup")[:6])
    if a.has(OK):
        a.click(OK, real=1.0)


def coop_start(app, rules=LOSING, **more):
    """Two players with a Dart Monkey each: host, guest, their screens."""
    h, g = pair(app, rules, **more)
    h.place(h.tile("DartMonkey"), -40, 45)
    g.place(g.tile("DartMonkey"), 20, 20)
    h.wait(1.0)
    put_away(h), put_away(g)
    h.wait(0.5)
    app.check("each player's tower stands in both games", all({t["owner"] for t in a.m("towers")} == {0, 1} for a in (h, g)), h.m("towers"))
    return h, g, screen(h), screen(g)


def coop_lose(h, g, what):
    if not h.m("active"):
        h.click("FastFoward-Go", real=0.5)
    h.check(f"{what}: lost for both", h.until(lambda: h.m("menu") == "CoopDefeat" and g.m("menu") in ("CoopDefeat", "Pause", "Upgrades"), 150), (h.m("menu"), g.m("menu"), h.m("round")))
    h.wait(6.0)


def coop_again(a, what, button="Continue"):
    """One player's Continue (or Retry) on the Defeat screen, and its question."""
    a.click(f"{button}Button$", real=1.0)
    a.check(f"{what}: it asks first", a.has("ConfirmButton$"), a.texts("opup")[:6])
    a.click("ConfirmButton$", real=1.5)
    a.check(f"{what}: the Defeat screen goes for both", a.until(lambda: "CoopDefeat" not in (a.m("menu"), a.peer.m("menu")), 30), (a.m("menu"), a.peer.m("menu")))
    a.wait(2.0)


@case
def coop_basics(app):
    """Place, look, upgrade and sell while the other has a panel open."""
    h, g, _, _ = coop_start(app, "round=1:cash=100000:lives=200")
    mine = next(t["id"] for t in h.m("towers") if t["owner"] == 0)
    app.check("both open the host's tower", h.select(mine) and g.select(mine))
    cash = dict(h.m("wallets"))
    h.click("UpgradeObject_1/NextUpgrade$", real=1.0)
    app.check("the host's upgrade shows in both games and costs only the host", sum(h.tower(mine)["tiers"]) == 1 and g.tower(mine)["tiers"] == h.tower(mine)["tiers"]
              and h.m("wallets")["0"] < cash["0"] and h.m("wallets")["1"] == cash["1"], (h.tower(mine), g.tower(mine), h.m("wallets")))
    for button in ("SelectedTowerWorth/Sell$", "UpgradeObject_2/NextUpgrade$"):
        if g.has(button):
            g.click(button, real=1.0)
    app.check("the guest can't sell or upgrade it", h.tower(mine) and sum(h.tower(mine)["tiers"]) == 1, h.m("towers"))
    h.click("SelectedTowerWorth/Sell$", real=1.0)
    app.check("sold: gone in both, the guest's panel closed", not h.tower(mine) and not g.tower(mine) and not g.m("selected"), (g.m("selected"), g.m("towers")))
    g.click("FastFoward-Go", real=1.0)
    app.check("the guest's Go starts the round for both", h.m("active") and g.m("active"))
    g.click("PauseButton/Button", real=1.0)
    app.check("a pause is the guest's own", g.m("menu") == "Pause" and not h.m("menu"), (g.m("menu"), h.m("menu")))
    g.click("Buttons/ContinueBtn", real=1.0)
    app.check("and closes", not g.m("menu") and not g.m("clip"), g.m("menu"))


@case
def coop_continue(app):
    """Continue by the guest, then by the host, then Restart by the guest and by the host."""
    h, g, hs, gs = coop_start(app)
    for n, (a, b, button) in enumerate(((g, h, "Continue"), (h, g, "Continue"), (g, h, "Retry"), (h, g, "Retry"))):
        what = f"{button} by the {'guest' if a is g else 'host'}"
        coop_lose(h, g, what)
        coop_again(a, what, button)
        notice(b, what)
        as_before(h, hs, what), as_before(g, gs, what)
        if n < 2:
            app.check(f"{what}: both play the same round on, full lives", h.m("round") == g.m("round") and h.m("lives") == g.m("lives") > 0 and len(h.m("towers")) == 2, (h.m(), g.m("round")))
        else:
            app.check(f"{what}: begun anew", not h.m("towers") and not g.m("towers") and h.m("round") == 20 == g.m("round"), (h.m("round"), h.m("towers")))
    g.place(g.tile("BombShooter"), 60, 75)
    app.check("the guest can place after it", h.until(lambda: len(h.m("towers")) == 1 == len(g.m("towers")), 5), (h.m("towers"), g.m("towers"), g.m("placing")))


@case
def coop_interrupted(app):
    """The other player continues while this one has something else open."""
    h, g, hs, gs = coop_start(app)
    what = "guest in the pause menu"
    h.click("FastFoward-Go", real=0.5)
    g.click("PauseButton/Button", real=1.0)
    coop_lose(h, g, what)
    coop_again(h, what)
    app.check(f"{what}: the notice is over the menu", g.m("menu") == "Pause" and g.has(OK), (g.m("menu"), g.texts("opup")[:6]))
    notice(g, what)
    if g.m("menu"):
        g.click("Buttons/ContinueBtn", real=1.0)
    as_before(h, hs, what), as_before(g, gs, what)
    what = "guest reviews the map"
    coop_lose(h, g, what)
    g.click("ReviewMapBtn$", real=1.5)
    g.shot("review")
    coop_again(h, what)
    notice(g, what)
    as_before(h, hs, what), as_before(g, gs, what)
    what = "host reviews the map"
    coop_lose(h, g, what)
    h.click("ReviewMapBtn$", real=1.5)
    h.shot("review")
    app.check(f"{what}: the shop is there and the return button", not h.m("menu") and h.has(r"Sorter/Tower\d+/Button$") and h.has("ReviewMapReturn"), h.m("menu"))
    coop_again(g, what)
    notice(h, what)
    as_before(h, hs, what), as_before(g, gs, what)
    what = "guest is asked too"
    coop_lose(h, g, what)
    g.click("ContinueButton$", real=1.0)
    coop_again(h, what)
    notice(g, what)
    as_before(h, hs, what), as_before(g, gs, what)
    what = "guest holds a tower"
    h.click("FastFoward-Go", real=0.5)
    g.click(g.tile("BombShooter"), real=0.5)
    coop_lose(h, g, what)
    coop_again(h, what)
    notice(g, what)
    put_away(g)
    as_before(h, hs, what), as_before(g, gs, what)
    what = "guest in Upgrades"
    h.click("FastFoward-Go", real=0.5)
    g.click("UpgradeTreeButton$", real=1.5)
    coop_lose(h, g, what)
    coop_again(h, what)
    if g.m("menu") == "Upgrades" and not g.has(OK):
        g.key("Escape", real=1.5)
    notice(g, what)
    if g.m("menu") == "Upgrades":
        g.key("Escape", real=1.5)
    as_before(h, hs, what), as_before(g, gs, what)


@case
def coop_ability(app):
    """Each player uses the ability of their own tower; then the guest goes home and the host sells what was theirs."""
    h, g = pair(app, "round=30:cash=200000:lives=200")
    h.place(h.tile("BoomerangMonkey"), -40, 45)
    g.place(g.tile("BoomerangMonkey"), 20, 20)
    h.wait(1.0)
    ids = {t["owner"]: t["id"] for t in h.m("towers")}
    for a, o in ((h, 0), (g, 1)):
        put_away(a)
        a.select(ids[o])
        for _ in range(4):
            a.click("UpgradeObject_2/NextUpgrade$", real=0.6)
        put_away(a)
    app.check("both have the ability's tower", all(max(t["tiers"]) == 4 for t in h.m("towers")), h.m("towers"))
    h.click("FastFoward-Go", real=1.0)
    for n, a in enumerate((g, h)):
        def used():
            if a.has("Row1/B0$|Row1/B0/"):
                a.click("Row1/B0$|Row1/B0/", real=0.6)
            return a.m("abilities") == n + 1
        a.check("the ability is used, in both games once", a.until(used, 90, 0.5) and a.peer.until(lambda: a.peer.m("abilities") == n + 1, 5), (a.m("abilities"), a.peer.m("abilities")))
    g.click("PauseButton/Button", real=1.0)
    g.click("Buttons/Home$", real=1.0)
    g.click("ConfirmButton$", real=3.0)
    app.check("the guest's tower and cash go to the host", h.until(lambda: {t["owner"] for t in h.m("towers")} == {0} and len(h.m("wallets")) == 1, 30), (h.m("towers"), h.m("wallets")))
    h.select(ids[1])
    h.click("SelectedTowerWorth/Sell$", real=1.0)
    app.check("the host can sell it", not h.tower(ids[1]), h.m("towers"))


@case
def coop_slow_load(app):
    """The guest's computer needs 70 s more to load (Monkey Knowledge models being built): the match waits for it and starts."""
    h, g = pair(app, guest_env={"RRBTD6_COOP_TEST_SLOW_LOAD": "70"})
    app.check("the match starts for both", len(h.m("wallets")) == 2 == len(g.m("wallets")), (h.m("wallets"), g.m("wallets")))
    g.place(g.tile("DartMonkey"), 20, 20)
    app.check("and is one match", h.until(lambda: len(h.m("towers")) == 1, 10), h.m("towers"))


@case
def coop_host_leaves(app):
    """The host goes home while the guest has the pause menu open."""
    h, g, _, gs = coop_start(app, "round=1:cash=100000:lives=200")
    g.click("PauseButton/Button", real=1.0)
    h.click("PauseButton/Button", real=1.0)
    h.click("Buttons/Home$", real=1.0)
    app.check("Home asks in co-op", h.has("ConfirmButton$"))
    h.click("ConfirmButton$", real=3.0)
    app.check("the host is home", h.until(lambda: not h.m(), 20), h.m("menu"))
    app.check("the guest plays on with the host's tower and cash", g.until(lambda: g.m() and {t["owner"] for t in g.m("towers")} == {1}, 60) and not g.says("Disconnected|Rejoin your"), (g.m("towers"), g.m("wallets"), g.texts("opup")[:6]))
    if g.m("menu"):
        g.click("Buttons/ContinueBtn", real=1.0)
    g.check("the match screen is whole", not g.m("menu") and not g.m("clip") and g.has("FastFoward-Go") and g.has("Tower3/Button"), sorted(gs - screen(g))[:8])
    g.click("FastFoward-Go", real=2.0)
    g.check("and Go plays the round", g.m("active") and g.m("bloons"), g.m())


def lost_line(g, stop, what):
    """The guest's match stops as after a line that didn't come back: the popup, Rejoin, back in the match."""
    stop.write_text("Connection lost")
    g.check(f"{what}: the Disconnected popup shows", g.until(lambda: g.has("RejoinButton$"), 20), (g.m("menu"), g.texts("opup|Container")[:8]))
    g.wait(0.6)
    g.shot(what.replace(" ", "_"))
    stop.unlink()
    menu = g.m("menu")
    g.key("Escape", real=0.5)
    g.check(f"{what}: nothing under it takes Escape", g.has("RejoinButton$") and g.m("menu") == menu, g.m("menu"))
    g.click("RejoinButton$", real=1.0)
    g.check(f"{what}: Rejoin brings the guest back into the match", g.until(lambda: g.m() and not g.m("menu") and g.has("FastFoward-Go") and not g.has("RejoinButton$|HomeButton$"), 180) and len(g.m("towers")) == 2,
            (g.m("menu"), g.m("towers"), g.texts("opup|Container")[:8]))
    g.wait(2.0)


def coop_missing(a, what):
    """Continue on the Defeat screen while the other player is missing."""
    a.check(f"{what}: Continue is there", a.until(lambda: a.has("ContinueButton$"), 30), a.m("menu"))
    a.click("ContinueButton$", real=1.0)
    a.click("ConfirmButton$", real=1.5)
    a.check(f"{what}: it plays on", a.until(lambda: not a.m("menu"), 30) and a.m("lives") > 0, (a.m("menu"), a.m("lives")))
    a.wait(2.0)


@case
def coop_host_missing(app):
    """The host's game dies on the Defeat screen; the guest takes the match over and continues."""
    h, g, _, gs = coop_start(app)
    coop_lose(h, g, "Defeat")
    h.p.kill()
    h.p.wait()
    app.check("the guest gets the match", g.until(lambda: any("econnecting" in t or "ejoining" in t for t in g.texts()), 60) or g.has("ContinueButton$"), g.texts("opup|Container")[:8])
    g.shot("defeat")
    app.check("and the popup goes again", g.until(lambda: not any("econnecting" in t or "ejoining" in t for t in g.texts()), 180), g.texts("opup|Container")[:8])
    coop_missing(g, "without the host")
    g.click("FastFoward-Go", real=2.0) if not g.m("active") else None
    app.check("Go plays the round", g.m("active") and g.m("bloons") > 0, g.m())
    app.check("nothing cut or in the way", not g.m("clip") and g.has("Tower3/Button"), sorted(gs - screen(g))[:8])


@case
def coop_lost(app):
    """The guest's connection gone for good: in the match, in the pause menu, on the Defeat screen."""
    stop = app.out / "stop.txt"
    stop.unlink(missing_ok=True)
    h, g, hs, gs = coop_start(app, guest_env={"RRBTD6_COOP_TEST_REFUSED": f"@{stop}"})
    lost_line(g, stop, "in the match")
    as_before(g, gs, "back in the match")
    g.click("PauseButton/Button", real=1.0)
    lost_line(g, stop, "in the pause menu")
    as_before(g, gs, "back from the pause menu")
    g.click("UpgradeTreeButton$", real=1.5)
    lost_line(g, stop, "in Upgrades")
    as_before(g, gs, "back from Upgrades")
    coop_lose(h, g, "Defeat")
    stop.write_text("Connection lost")
    app.check("the Disconnected popup shows over Defeat", g.until(lambda: g.has("RejoinButton$"), 20), (g.m("menu"), g.texts("opup|Container")[:8]))
    g.wait(0.6)
    g.shot("defeat")
    coop_missing(h, "without the guest")
    stop.unlink()
    g.click("RejoinButton$", real=1.0)
    app.check("the guest rejoins the continued match", g.until(lambda: g.m() and not g.m("menu") and g.has("FastFoward-Go") and not g.has("RejoinButton$|HomeButton$"), 180) and g.m("lives") > 0
              and len(g.m("towers")) == 2 and g.m("round") == h.m("round"), (g.m("menu"), g.m("round"), h.m("round"), g.m("lives"), g.texts("opup|Container")[:8]))
    g.wait(2.0)
    as_before(g, gs, "back after the Continue")
    coop_lose(h, g, "Defeat again")
    stop.write_text("Connection lost")
    g.until(lambda: g.has("RejoinButton$"), 20)
    g.wait(0.6)
    g.click("CancelBtn$", real=0.8)
    app.check("Cancel asks", g.has(OK), g.texts("opup")[:6])
    g.click(OK, real=2.0)
    app.check("OK goes home", g.until(lambda: not g.m(), 30), g.m("menu"))
    coop_missing(h, "the guest gone for good")
    h.until(lambda: {t["owner"] for t in h.m("towers")} == {0}, 60)
    as_before(h, hs, "the host alone")


@case
def coop_cut(app):
    """The guest's network goes for a while with the pause menu open, and comes back."""
    h, g, _, gs = coop_start(app, "round=1:cash=100000:lives=200", guest_env={"RRBTD6_COOP_TEST_CUT": "45:15"})
    g.click("PauseButton/Button", real=1.0)
    app.check("the Rejoining popup shows over the pause menu", g.until(lambda: any("econnecting" in t or "ejoining" in t for t in g.texts("CoopReconnect|Container/")), 90) and g.m("menu") == "Pause", (g.m("menu"), g.texts("opup|Container")[:8]))
    g.wait(0.6)
    g.shot("rejoining")
    g.key("Escape", real=0.5)
    app.check("the pause menu under it takes nothing", g.m("menu") == "Pause", g.m("menu"))
    app.check("back: the popup goes, the pause menu is there", g.until(lambda: not any("econnecting" in t or "ejoining" in t for t in g.texts("CoopReconnect|Container/")), 120) and g.m("menu") == "Pause", (g.m("menu"), g.texts("opup|Container")[:8]))
    g.click("Buttons/ContinueBtn", real=1.5)
    as_before(g, gs, "after the cut")
    app.check("both have the same match", h.until(lambda: len(h.m("wallets")) == 2 and g.m("wallets") == h.m("wallets"), 20), (h.m("wallets"), g.m("wallets")))


@case
def coop_victory(app):
    """The last round won: Next, Review Map, Freeplay by both."""
    h, g = pair(app, "round=39:cash=3000000:lives=5000", mode="Easy")
    for a, x in ((h, -40), (g, 20)):
        i = a.place(a.tile("SuperMonkey"), x, 45 if a is h else 20)
        a.select(i)
        for _ in range(4):
            a.click(up(1), real=0.5)
        put_away(a)
    app.check("the last round is won for both", (h.click("FastFoward-Go", real=0.5), h.until(lambda: h.m("active") or h.m("menu") or h.click("FastFoward-Go"), 5),
              h.until(lambda: h.m("menu") == g.m("menu") == "CoopVictory" or not h.m("active") and not h.m("menu") and h.has("FastFoward-Go") and not h.click("FastFoward-Go", real=0.5), 240))[2] and h.m("menu") == g.m("menu") == "CoopVictory", (h.m("menu"), g.m("menu"), h.m("round"), h.m("last_round")))
    h.wait(5.0)
    h.shot("stats"), g.shot("stats")
    for a in (h, g):
        a.until(lambda: a.has("NextButton"), 20)
        a.click("NextButton", real=2.0)
        a.check("Next shows Home and Review Map", a.has("HomeButton$") and a.has("ReviewMapBtn$"), sorted(screen(a))[:12])
    g.click("ReviewMapBtn$", real=1.5)
    g.shot("review")
    g.check("Review Map shows the map and the shop", not g.m("menu") and g.has(r"Sorter/Tower\d+/Button$"), g.m("menu"))
    g.click("ReviewMapReturn", real=2.0)
    g.check("and back", g.m("menu") == "CoopVictory", g.m("menu"))
    h.click("ReviewMapBtn$", real=1.5)
    h.shot("review")
    h.check("Review Map shows the map and the shop for the host too", not h.m("menu") and h.has(r"Sorter/Tower\d+/Button$"), h.m("menu"))
    h.click("ReviewMapReturn", real=2.0)
    h.check("and back", h.m("menu") == "CoopVictory", h.m("menu"))
    h.wait(6.0)
    h.shot("freeplay"), g.shot("freeplay")
    h.click("Buttons/FreeplayButton$", real=1.0)
    app.check("one player's Freeplay waits for the other", h.m("menu") == "CoopVictory", h.m("menu"))
    g.click("Buttons/FreeplayButton$", real=2.0)
    app.check("both: Freeplay goes on", h.until(lambda: not h.m("menu") and not g.m("menu"), 20) and h.m("freeplay") and g.m("freeplay"), (h.m("menu"), g.m("menu")))
    for a in (h, g):
        a.check("shop and Go are there", a.has(r"Sorter/Tower\d+/Button$") and a.has("FastFoward-Go") and not a.m("clip"))


@case
def freeplay_popup(app):
    """Free Play! (InGame.StartFreePlay) pauses a solo match: no round starts under it, though Auto Start is on."""
    app.env = {**app.env, "RRBTD6_MODE_POPUP": "1"}
    app.close()
    app.start()
    app.begin()
    m = app.m
    rich(app, 3_000_000, lives=5000)
    i = app.place(app.tile("SuperMonkey"), -40, 45)
    app.select(i)
    for _ in range(4):
        app.click(up(1), real=0.3)
    put_away(app)
    app.set(round=40)
    app.click("FastFoward-Go") if not m("active") else None
    app.set(speed=3)
    app.check("the last round is won", app.until(lambda: m("menu") == "Victory", 240), (m("menu"), m("round")))
    app.wait(5.0)
    app.click("NextButton/NextButton", real=2.0) if app.has("NextButton/NextButton") else None
    app.spam("FreePlayBtn", 4)
    app.wait(2.0)
    was = m("round")
    app.check("the Free Play! popup is up", app.has("OKButton$"), app.texts("AnimatedObject")[:4])
    app.wait(6.0)
    app.check("nothing starts under it", not m("active") and m("round") == was, (m("active"), m("round"), was))
    app.click("OKButton$", real=1.0)
    app.check("OK: the match goes on", app.until(lambda: m("active"), 10) or app.click("FastFoward-Go", real=0.5) or app.until(lambda: m("active"), 10), (m("active"), m("round")))


@case
def coop_freeplay_popup(app):
    """Co-op's Freeplay: both players get the popup, also the one looking at the map, and it holds nobody's match."""
    h, g = pair(app, "round=39:cash=3000000:lives=5000", mode="Easy", both={"RRBTD6_MODE_POPUP": "1"})
    for a in (h, g):
        for _ in range(3):
            a.wait(1.0)
            a.click("OKButton$", real=1.0) if a.has("OKButton$") else None
    for a, x in ((h, -40), (g, 20)):
        i = a.place(a.tile("SuperMonkey"), x, 45 if a is h else 20)
        a.select(i)
        for _ in range(4):
            a.click(up(1), real=0.5)
        put_away(a)
    h.click("FastFoward-Go", real=0.5)
    app.check("the last round is won for both", h.until(lambda: h.m("menu") == g.m("menu") == "CoopVictory" or not h.m("active") and not h.m("menu") and h.has("FastFoward-Go") and not h.click("FastFoward-Go", real=0.5), 240)
              and h.m("menu") == g.m("menu") == "CoopVictory", (h.m("menu"), g.m("menu"), h.m("round")))
    h.wait(5.0)
    for a in (h, g):
        a.until(lambda: a.has("NextButton"), 20)
        a.click("NextButton", real=2.0)
    h.wait(6.0)
    h.click("Buttons/FreeplayButton$", real=1.0)
    h.click("ReviewMapBtn$", real=1.5)
    h.check("the one who pressed may look at the map meanwhile", not h.m("menu"), h.m("menu"))
    g.click("Buttons/FreeplayButton$", real=2.0)
    app.check("both: Freeplay goes on", h.until(lambda: not h.m("menu") and not g.m("menu"), 20) and h.m("freeplay") and g.m("freeplay"), (h.m("menu"), g.m("menu")))
    h.wait(2.0)
    for a in (h, g):
        a.check("the Free Play! popup is up", a.has("OKButton$"), a.texts("AnimatedObject")[:4])
        a.shot("popup")
    g.click("OKButton$", real=1.0)
    g.click("FastFoward-Go", real=0.5) if not g.m("active") else None
    app.check("one player's popup holds neither match", g.until(lambda: g.m("active") and h.m("active"), 15) and h.has("OKButton$"), (g.m("active"), h.m("active")))
    h.click("OKButton$", real=1.0)
    app.check("and it closes for the other", not h.has("OKButton$"))


@case
def boss_last(app):
    """The fifth boss beaten: the victory screen. (The driver takes its health down; the towers' hits do the rest.)"""
    boss_match(app)
    m = app.m
    rich(app, 900_000_000, lives=1_000_000)
    for x, y in ((-60, 45), (20, 20), (90, -20)):
        i = app.place(app.tile("SuperMonkey"), x, y)
        app.select(i)
        for _ in range(3):          # (One more is the Temple: it takes the others.)
            app.click(up(1), real=0.1)
        app.key("Escape", real=0.2) if m("selected") else None
    app.set(round=119)
    app.click("FastFoward-Go") if not m("active") else None
    app.set(speed=3)
    app.check("the fifth boss comes at 120", app.until(lambda: "3,000,000" in " ".join(app.texts("BossHpTxt")), 90, 0.5), app.texts("BossUi"))
    app.until(lambda: app.set(boss=1000) and m("menu"), 120, 0.5)
    app.check("beaten: the victory screen", m("menu") == "Victory", (m("menu"), m("round"), app.texts("BossUi")))
    app.wait(5.0)
    app.shot("won")
    app.show("ictory")
    app.click("NextButton", real=2.0) if app.has("NextButton") else None
    app.shot("won2")
    app.show("ictory")
    app.check("Home and Review Map are there", app.has("HomeB(tn|utton)$") and app.has("ReviewMapBtn$"))
    app.click("ReviewMapBtn$", real=1.5)
    app.check("Review Map shows the map", not m("menu"), m("menu"))
    app.click("ReviewMapReturn", real=2.0)
    app.check("and back", m("menu") == "Victory", m("menu"))
    app.click("HomeB(tn|utton)$", real=1.0)
    app.check("Home goes home", app.until(lambda: app.has("Play/PlayAnim/Button"), 40))


@case
def coop_paragon(app):
    """A Paragon of both players' Dart Monkeys: the presser pays and has it, the other's panel closes."""
    h, g = pair(app, "round=1:cash=9999999:lives=200")
    ids = []
    for a, path, at in ((h, 1, (-40, 45)), (h, 2, (-40, 20)), (g, 3, (20, 20))):
        i = a.place(a.tile("DartMonkey"), *at)
        ids.append(i)
        put_away(a)
        a.select(i)
        for _ in range(5):
            a.click(up(path), real=0.7)
        put_away(a)
    app.check("three of tier 5, two players'", sorted(max(t["tiers"]) for t in h.m("towers")) == [5, 5, 5] and h.m("towers") and {t["owner"] for t in g.m("towers")} == {0, 1}, h.m("towers"))
    before = {k: v for k, v in h.m("wallets").items()}
    g.select(ids[2])
    h.select(ids[0])
    h.click(up(1), real=1.0)
    app.check("the question comes", h.m("menu") == "Paragon", (h.m("menu"), h.texts("UpgradeObject")[:8]))
    h.shot("question")
    h.click("ParagonConfirmationPopup/AnimatedObject/Confirm", real=5.0)
    for a, who in ((h, "host"), (g, "guest")):
        t = a.m("towers")
        app.check(f"{who}: one Paragon, the presser's", len(t) == 1 and t[0]["paragon"] is not None and t[0]["owner"] == 0, t)
    after = h.m("wallets")
    app.check("only the presser paid", after["0"] < before["0"] - 100000 and after["1"] == before["1"], (before, after))
    app.check("the guest's panel closed with its tower", not g.m("selected") and not g.has("SelectedTowerWorth/Sell"), g.m("selected"))
    h.shot("made"), g.shot("made")
    put_away(h)
    g.select(ids[0])
    g.click("SelectedTowerWorth/Sell$", real=1.0)      # (There, but grey.)
    app.check("the guest looks at it, but can't sell it", g.m("selected") == h.m("towers")[0]["id"] and len(h.m("towers")) == len(g.m("towers")) == 1, (g.m("selected"), h.m("towers")))
    g.shot("looks")
    put_away(g)
    h.select(h.m("towers")[0]["id"])
    app.check("the host's panel shows it", h.has("SelectedTowerWorth/Sell$"))
    put_away(h)
    h.click("FastFoward-Go", real=5.0)
    agree(app, "Paragon")


@case
def coop_temple(app):
    """A temple takes both players' towers beside it, not the far ones."""
    h, g = pair(app, "round=1:cash=9999999:lives=200")
    near_h = h.place(h.tile("BoomerangMonkey"), -40, 45)
    put_away(h)
    near_g = g.place(g.tile("BoomerangMonkey"), 0, 0)
    far_g = g.place(g.tile("DartMonkey"), 100, 60)
    put_away(g)
    t = h.place(h.tile("SuperMonkey"), -40, 20)
    put_away(h)
    app.check("four towers", all(len(a.m("towers")) == 4 for a in (h, g)), h.m("towers"))
    g.select(near_g)
    before = dict(h.m("wallets"))
    h.select(t)
    for _ in range(4):
        h.click(up(1), real=0.8)
        if h.has("CommonPopup.*ConfirmButton"):
            h.shot("question")
            h.click("CommonPopup.*ConfirmButton", real=1.0)
    h.wait(3.0)
    for a, who in ((h, "host"), (g, "guest")):
        app.check(f"{who}: the temple took both players' towers beside it", {x["id"] for x in a.m("towers")} == {t, far_g} and a.tower(t)["tiers"][0] == 4, a.m("towers"))
    app.check("the guest paid nothing", h.m("wallets")["1"] == before["1"], (before, h.m("wallets")))
    app.check("the guest's panel closed with its tower", not g.m("selected") and not g.has("SelectedTowerWorth/Sell"), g.m("selected"))
    app.check("the temple's panel is still the host's", h.m("selected") == t and h.has("SelectedTowerWorth/Sell$"), h.m("selected"))
    h.shot("temple"), g.shot("temple")
    put_away(h)
    h.click("FastFoward-Go", real=5.0)
    agree(app, "temple")


@case
def coop_hero(app):
    """Each player's hero: its panel, bought levels, abilities, the other's only looked at, sold."""
    h, g = pair(app, "round=30:cash=1000000:lives=100000")
    ids = {}
    for o, a, at in ((0, h, (-40, 45)), (1, g, (20, 20))):
        ids[o] = a.place("Tower0/Button", *at)
        put_away(a)
        a.wait(1.0)
    app.check("both heroes stand in both games", all({t["owner"] for t in a.m("towers")} == {0, 1} for a in (h, g)), h.m("towers"))
    button = "HeroDetails/Buttons/UnlockNextLevel$"
    level = lambda a: money(a.texts("CurrentUpgrade/UpgradeBar/Star/Text"))
    for o, a in ((1, g), (0, h)):
        a.click("Tower0/Button")
        app.check(f"player {o + 1}: no second hero", a.m("placing") is None, a.m("placing"))
        a.select(ids[o])
        now, price, cash = level(a), money(a.texts("UnlockNextLevel/Cost")), dict(a.m("wallets"))
        app.check(f"player {o + 1}: their own hero's level button is lit", a.has(button) and not a.dimmed(button), a.now["dimmed"])
        a.click(button, real=1.0)
        w = a.m("wallets")
        app.check(f"player {o + 1}: a level costs its buyer what it says", level(a) == now + 1 and abs(cash[str(o)] - price - w[str(o)]) < 1.01 and w[str(1 - o)] == cash[str(1 - o)], (now, level(a), price, cash, w))
        for _ in range(8):
            a.click(button, real=0.6)
        a.shot("panel")
        now = level(a)
        app.check(f"player {o + 1}: level {now} in both games", now >= 9 and a.peer.tower(ids[o])["tiers"][0] == now, (now, a.peer.tower(ids[o])))
        put_away(a)
        a.select(ids[1 - o])
        other, w = a.tower(ids[1 - o])["tiers"], dict(a.m("wallets"))
        a.shot("other")
        app.check(f"player {o + 1}: the other hero's level button is dimmed", a.dimmed(button), a.now["dimmed"])
        for b in (button, "SelectedTowerWorth/Sell$"):
            if a.has(b):
                a.click(b, real=1.0)
        app.check(f"player {o + 1}: can't level or sell the other's hero", all(x.tower(ids[1 - o]) and x.tower(ids[1 - o])["tiers"] == other for x in (h, g)) and a.m("wallets") == w, (other, a.tower(ids[1 - o]), w, a.m("wallets")))
        put_away(a)
    h.click("FastFoward-Go", real=1.0)
    for n, a in enumerate((g, h)):
        def used():
            if a.has("Row1/B0$|Row1/B0/"):
                a.click("Row1/B0$|Row1/B0/", real=0.6)
            return a.m("abilities") == n + 1
        app.check(f"player {2 - n}: the ability, in both games once", a.until(used, 120, 0.5) and a.peer.until(lambda: a.peer.m("abilities") == n + 1, 5), (a.m("abilities"), a.peer.m("abilities")))
    g.select(ids[1])
    g.click("SelectedTowerWorth/Sell$", real=1.0)
    if g.has("CommonPopup.*ConfirmButton"):
        g.click("CommonPopup.*ConfirmButton", real=1.0)
    app.check("the guest's hero is sold in both games", not h.tower(ids[1]) and not g.tower(ids[1]) and h.tower(ids[0]), h.m("towers"))
    agree(app, "heroes")


@case
def coop_hero_buttons(app):
    """Set Target, target types and Geraldo's sales as the guest (mouse, finger, controller) and as the host, the same in both games."""
    names = {"Obyn": "ObynGreenfoot"}
    for guest, host in (("Gwendolin", "Ezili"), ("Ezili", "Obyn"), ("Obyn", "Rosalia"), ("Rosalia", "Geraldo"), ("Geraldo", "Gwendolin")):
        for a in app.others:
            a.close()
        h, g = pair(app, "round=30:cash=5000000:lives=1000000", both=PAD, host_settings={"hero": names.get(host, host)}, guest_settings={"hero": names.get(guest, guest)})
        app.others = [g]
        ids = {}
        for a, at, hero in ((g, (-40, 45), guest), (h, (60, 45), host)):
            ids[a.seat] = ident = a.place("Tower0/Button", *at)
            kind = a.tower(ident)["kind"] if ident else None
            app.check(f"{hero} stands and is chosen", kind == names.get(hero, hero) and a.select(ident), kind)
            hows = HOWS if a is g else HOWS[:1]
            who = f"{hero} as {'guest' if a is g else 'host'}"
            first = dict(POINT_HEROES).get(hero)
            if first:
                levels(a, ident, first - 1)
                app.check(f"{who}: no Set Target at level {first - 1}", a.tower(ident)["tiers"][0] == first == 3 or a.tower(ident)["tiers"][0] == first - 1 and not a.has(SET_TARGET), a.tower(ident)["tiers"])
                levels(a, ident, first)
                app.check(f"{who}: Set Target from level {first}", a.until(lambda: a.has(SET_TARGET), 3))
                set_points(a, ident, who, hows)
            elif hero == "Rosalia":
                rosalia_targets(a, ident, who)
            else:
                app.check(f"{who}: at level 20", levels(a, ident, 20) == 20, a.tower(ident)["tiers"])
                geraldo_sells(a, ident, who, spots=((-70, 40), (-10, 48), (-45, 72)) if a is g else ((30, 40), (88, 48), (60, 72)), hows=("finger", "pad", "mouse"))
            put_away(a), put_away(a)
        # The other one's hero: looked at only.
        point = h.tower(ids[1])["point"], h.tower(ids[1])["target"]
        h.select(ids[1])
        h.wait(0.5)
        h.shot(f"{guest}_other")
        for b in (SET_TARGET, "TargetType/ForwardsButton$"):
            if h.has(b) and guest != "Geraldo":
                h.click(b, real=0.5)
                if h.m("picking"):
                    h.click(h.ground(-30, 50), real=0.8)
                    h.key("Escape", real=0.4) if h.m("picking") else None
        app.check(f"the host can't aim the guest's {guest}", (h.tower(ids[1])["point"], h.tower(ids[1])["target"]) == point == (g.tower(ids[1])["point"], g.tower(ids[1])["target"]) and not h.m("picking"),
                  (point, h.tower(ids[1])["point"], h.tower(ids[1])["target"], h.m("picking")))
        put_away(h)
        h.click("FastFoward-Go", real=1.0)
        h.wait(3.0)
        agree(app, f"{guest} and {host}")


@case
def coop_hands(app):
    """A Super Monkey's two hands as the guest and as the host."""
    h, g = pair(app, "round=1:cash=5000000:lives=200", both=PAD)
    for a, at in ((g, (-40, 45)), (h, (60, 45))):
        ident = a.place(a.tile("SuperMonkey"), *at)
        put_away(a) if a.m("placing") else None
        app.check("a Super Monkey stands", ident and a.select(ident), ident)
        for _ in range(3):
            a.click(up(2), real=0.8)
        app.check("0-3-0 in both", a.until(lambda: all(x.tower(ident)["tiers"] == [0, 3, 0] for x in (h, g)), 8), a.tower(ident)["tiers"])
        two_hands(a, ident, "guest" if a is g else "host")
        put_away(a)
    agree(app, "hands")


COOP = "SliderPanel/CoopButton/Button$"


@case
def coop_emotes(app):
    """An emote sent with each device, seen by both; the cash request: the button's notice, the row's, the reminder, the gift."""
    h, g = pair(app, "round=1:cash=100000:lives=200", both=PAD)
    # (The third, "Well Done", lies over the button that opened the panel.)
    for a, how in ((g, "mouse"), (g, "finger"), (g, "pad"), (h, "mouse")):
        seat = a.seat
        a.press(how, COOP, real=0.8)
        app.check(f"{how}: the co-op button opens the panel", a.has("RequestActionButton/Button$"), sorted(screen(a))[:10])
        a.press(how, "SliderGroup/EmoticButton$", real=0.6)
        emotes = [c[0] for c in a.all(r"EmoticSorter/\w+$")]
        app.check(f"{how}: the emotes are there", len(emotes) >= 6, emotes)
        pick = emotes[HOWS.index(how)]
        name = pick.rsplit("/", 1)[-1]
        a.sounds(), a.peer.sounds()
        where = [c[:2] for c in a.all(r"EmoticSorter/\w+$")][:4]
        a.press(how, pick, real=0.2)
        seen = app.until(lambda: all(x.shows(f"^emote {seat} ") for x in (h, g)), 5)
        for x in (h, g):
            x.shot(f"emote_{how}_{seat}")
        app.check(f"{how}: player {seat + 1}'s {name} shows in both games", seen and all(x.shows(f"^emote {seat} {name}$") for x in (h, g)), (h.now["shown"], g.now["shown"], getattr(a, "by", None), a.now["pointer"], where))
        app.check(f"{how}: the panel closes", a.until(lambda: not a.has("RequestActionButton/Button$") and not a.has("EmoticSorter"), 4))
        app.check(f"{how}: and it goes again", app.until(lambda: not any(x.shows("^emote") for x in (h, g)), 15), h.now["shown"])
    g.press("mouse", COOP, real=0.8)
    h.sounds()
    g.press("mouse", "RequestActionButton/Button$", real=0.5)
    app.check("the request's notice is on the other's button", h.until(lambda: h.shows("cash request: button"), 5), h.now["shown"])
    h.shot("request_button")
    app.check("not on one's own", not g.shows("cash request"), g.now["shown"])
    print("   sounds of a request", sorted(set(h.sounds())), flush=True)
    h.press("mouse", COOP, real=0.8)
    app.check("opened: on the asker's row, no more on the button", h.shows("cash request: row 1") and not h.shows("cash request: button"), h.now["shown"])
    h.shot("request_row")
    cash = dict(h.m("wallets"))
    h.press("mouse", "Player2Info/CoopActiveDetail/GoldGiveBtn$", real=0.8)
    app.check("Give: cash goes over, the notice goes", app.until(lambda: g.m("wallets")["1"] > cash["1"] and h.m("wallets") == g.m("wallets"), 5) and not h.shows("cash request"), (cash, h.m("wallets"), h.now["shown"]))
    app.check("none made or lost", abs(sum(h.m("wallets").values()) - sum(cash.values())) < 0.01, (cash, h.m("wallets")))
    h.press("mouse", "SliderGroup/CloseButton$", real=0.8)
    if not g.has("RequestActionButton/Button$"):
        g.press("mouse", COOP, real=0.8)
    g.press("mouse", "RequestActionButton/Button$", real=0.5)
    if not h.until(lambda: h.shows("cash request: button"), 5):
        # (Too soon after the last one: a request is taken again a little later.)
        h.wait(10.0)
        g.press("mouse", "RequestActionButton/Button$", real=0.5)
    app.check("a request later shows too", h.until(lambda: h.shows("cash request: button"), 5), h.now["shown"])
    h.wait(31.0)
    h.shot("request_reminder")
    app.check("half a minute on the reminder is beside the button", h.shows("cash request: reminder"), h.now["shown"])
    agree(app, "emotes")


@case
def rewards(app):
    """A rank up at home with its Monkey Money, one with its knowledge point, and round 100's Insta Monkey."""
    ranks = json.loads((app.box.data / "ui/runtime/rank_info.json").read_text(encoding="utf-8"))
    gives = lambda what: next(i for i, s in enumerate(ranks["unlockStrings"]) if i > 1 and s.startswith(what))
    saved = lambda: json.loads((app.box.root / "local-profile.json").read_text(encoding="utf-8"))
    for what, rank in (("Monkey Money", gives("MM:")), ("Knowledge", gives("Knowledge"))):
        for how in HOWS:
            app.close()
            app.box.reset()
            with_profile(app.box, {"rank": rank, "experience": ranks["thresholds"][rank], "ranks_migrated": True, "monkey_money": 100, "knowledge_points": 0})
            app.env = {**PAD, "RRBTD6_LEVELUP": "1"}
            app.start()
            app.check(f"{what}, {how}: the rank up shows at home", app.until(lambda: str(rank + 1) in app.texts("LevelTxt"), 20), app.texts("Level"))
            app.wait(4.0)
            app.shot(f"{what.split()[-1]}_rank")
            go = lambda: app.button("South", real=0.3) if how == "pad" else app.press(how, (960, 540), real=0.3)
            go()
            app.until(lambda: not app.texts("LevelTxt"), 6)
            app.wait(4.0)
            app.shot(f"{what.split()[-1]}_reward")
            words = app.texts("Item/Quantity")
            go()
            app.check(f"{what}, {how}: and then home", app.until(lambda: app.has("Play/PlayAnim/Button") and not app.texts("LevelTxt|Item/Quantity"), 8))
            p, n = saved(), ranks["unlockStrings"][rank]
            app.check(f"{what}, {how}: it is given, as shown", p["rank"] == rank + 1 and (p["monkey_money"] == 100 + int(n[3:]) and words == [n[3:]] if n.startswith("MM") else p["knowledge_points"] == 1),
                      (n, words, p["rank"], p["monkey_money"], p["knowledge_points"]))
            app.click("Play/PlayAnim/Button", real=1.0)
            app.check(f"{what}, {how}: nothing lies over the menu", app.has("/Map_1"))
    app.close()
    app.box.reset()
    app.start()
    app.begin("Impoppable", "Hard")
    had, money_before = saved().get("insta_towers", {}), saved()["monkey_money"]
    rich(app, 1_000_000, round=100, lives=5_000_000)
    app.click("FastFoward-Go", real=0.5)
    app.set(speed=3)
    app.check("round 100 is won", app.until(lambda: app.m("menu") == "Victory", 400, 0.5), (app.m("round"), app.m("menu"), app.m("lives")))
    app.wait(5.0)
    app.shot("victory")
    p = saved()
    new = [(t, e["tiers"]) for t, e in ((t, e) for t, list_ in p.get("insta_towers", {}).items() for e in list_) if e["quantity"] > sum(x["quantity"] for x in had.get(t, []) if x["tiers"] == e["tiers"])]
    app.check("one Insta Monkey more", len(new) == 1, new)
    app.click("NextButton/NextButton$", real=2.0)
    app.shot("victory_money")
    won = app.texts("TrophyReward/Description")
    app.check("the win's Monkey Money is on the screen and given", won and int(won[0].strip("+")) == p["monkey_money"] - money_before > 0, (won, money_before, p["monkey_money"]))
    app.click("HomeBtn", real=1.0)
    if app.has("CommonPopup.*ConfirmButton"):
        app.click("CommonPopup.*ConfirmButton", real=0.5)
    shown = app.until(lambda: app.texts("SubText/TierText"), 40)
    app.wait(4.0)
    app.shot("insta")
    app.check("its Insta Monkey shows, with name and tiers", shown and re.fullmatch(r"\d-\d-\d", app.texts("SubText/TierText")[0]) and app.texts("SubText/Text$")
              and [int(x) for x in app.texts("SubText/TierText")[0].split("-")] == new[0][1], (new, app.texts("SubText")))
    # (The win's XP owes ranks: their screens come after it.)
    over = "SubText/|LevelTxt|Item/Quantity"
    for _ in range(12):
        app.click((960, 540), real=0.5)
        if app.until(lambda: not app.texts(over), 4) and not app.until(lambda: app.texts(over), 1.5):
            break
    app.check("and then home", app.has("Play/PlayAnim/Button") and not app.texts(over), app.texts(over))
    app.click("Play/PlayAnim/Button", real=1.0)
    app.check("the menu takes presses again", app.has("/Map_1"))


@case
def jukebox_profile(app):
    """What menu_walk.py can't tell apart from a dead control: the Jukebox's playlist buttons and the profile's shared stats."""
    def front(screen, there):
        app.close()
        app.env = {**PAD, "RRBTD6_FRONT": screen}
        app.start()
        app.until(lambda: app.has(there), 60)
        app.wait(1.0)

    front("jukebox", "TrackPlayer/NextTrack")
    rows = lambda side: [re.search(r"Track(\d+)/", t[0])[1] for t in sorted((t for t in app.now["texts"] if re.search(rf"{side}/Scroll/.*Track\d+/TrackName", t[0])), key=lambda t: t[2][1])]
    playing = lambda: app.texts("InnerPanel/TrackName")
    picked = rows("AvailableTracks")[1:5]
    for i, how in zip(picked, ("mouse", "finger", "pad", "mouse")):
        app.press(how, f"AvailableTracks/Scroll/.*Track{i}/AddButton$", real=0.3)
        app.check(f"jukebox, {how}: + puts track {i} in the playlist", i in rows("Playlist") and i not in rows("AvailableTracks"), (rows("Playlist"), rows("AvailableTracks")[:6]))
    app.shot("playlist")
    for how in HOWS:
        for button, step in (("EditDownBtn", 1), ("EditUpBtn", -1)):
            i = picked[1]
            app.press(how, f"Playlist/Scroll/.*Track{i}/SelectTrackButton", real=0.3)
            was = rows("Playlist")
            app.press(how, f"EditTrack/{button}", real=0.3)
            app.check(f"jukebox, {how}: {button} moves the picked track", rows("Playlist").index(i) == was.index(i) + step, (i, was, rows("Playlist")))
        for button, step in (("NextTrack", 1), ("PreviousTrack", -1)):
            was = playing()
            app.press(how, f"TrackPlayer/{button}$", real=0.3)
            app.check(f"jukebox, {how}: {button} goes to another", playing() and playing() != was, (was, playing()))
    for i, how in zip(picked, HOWS):
        app.press(how, f"Playlist/Scroll/.*Track{i}/RemoveButton$", real=0.3)
        app.check(f"jukebox, {how}: - takes track {i} out again", i not in rows("Playlist") and i in rows("AvailableTracks"), rows("Playlist"))
    app.click("RemoveAllBtn/RemoveAllBtn$", real=0.3)
    app.check("jukebox: Remove All empties it", not rows("Playlist"), rows("Playlist"))

    front("profile", "AccountStat_")
    saved = lambda: json.loads((app.box.root / "local-profile.json").read_text(encoding="utf-8"))
    shared = lambda: {k for k, on in saved()["visible_stats"].items() if on}
    says = lambda n: any(f"{n}/7" in t for t in app.texts("OverallStats/SharedStats"))
    stat = lambda key: f"AccountStat_{key}/Toggle$"
    listed = [c[0].split("AccountStat_")[1].split("/")[0] for c in app.all("ConfigureStats/.*" + stat(".*"))]
    for key in listed[:4]:
        app.click(stat(key), real=0.3)
    # (Further down: three more ticked, so rows with and without a tick are in sight.)
    app.step(("move", *app.at(stat(listed[3]))), ("wheel", -6), frames=3, real=0.8)
    listed = [c[0].split("AccountStat_")[1].split("/")[0] for c in app.all("ConfigureStats/.*" + stat(".*")) if c[1][3] > 10]
    for key in [k for k in listed if k not in shared()][-3:]:
        app.click(stat(key), real=0.3)
    had = shared()
    on, off = [k for k in listed if k in had], [k for k in listed if k not in had]
    app.check("profile: seven stats are shared", len(had) == 7 and says(7) and len(on) > 2 and len(off) > 2, (had, listed, app.texts("SharedStats")))
    for how, mine, other in zip(HOWS, on, off):
        app.press(how, stat(other), real=0.3)
        app.check(f"profile, {how}: an eighth isn't taken", shared() == had, shared() ^ had)
        app.press(how, stat(mine), real=0.3)
        app.check(f"profile, {how}: one of the seven goes", says(6) and shared() == had - {mine}, shared() ^ had)
        app.press(how, stat(other), real=0.3)
        app.check(f"profile, {how}: now another fits", says(7) and shared() == had - {mine} | {other}, shared() ^ had)
        had = shared()
    # A Named Monkey's rows are a list of their own.
    app.click("Content/Named1/NamedMonkeyPanel", real=0.5)
    own = lambda: {k for m in saved()["visible_named_stats"].values() for k, on in m.items() if on}
    rows_ = [c[0].split("NamedStat_")[1].split("/")[0] for c in app.all("NamedStat_.*/Toggle$")][:3]
    for how, key in zip(HOWS, rows_):
        was = len(own())
        app.press(how, f"NamedStat_{key}/Toggle$", real=0.3)
        app.check(f"profile, {how}: a Named Monkey's {key} is shared", len(own()) == was + 1 and says(was + 1) and app.has("NamedStat_"), (own(), app.texts("SharedStats")))
    app.shot("monkey_stats")
    app.click("Content/Named0/NamedMonkeyPanel", real=0.5)
    app.check("profile: the overall ones are as they were", says(7) and shared() == had, shared() ^ had)
    app.click("Content/Named1/NamedMonkeyPanel", real=0.5)
    app.check("profile: and so are the monkey's", says(3) and len(own()) == 3, own())


@case
def coop_powers(app):
    """A room with all Powers on (as many as one likes): each player uses some, both games have them, nobody's own are taken."""
    h, g = pair(app, "round=1:cash=5000:lives=200", both={"RRBTD6_COOP_POWERS": "1"}, profile={"powers": {"RoadSpikes": 3, "CashDrop": 3}})
    held = lambda: [json.loads((a.box.root / "local-profile.json").read_text(encoding="utf-8")).get("powers", {}) for a in (h, g)]
    before = held()
    h.click("FastFoward-Go", real=0.5)
    spots = [(x, y) for y in (0, 20, 45, -20, -60, 60, 75, -75) for x in (-125, -100, -75, -40, -20, 0, 20, 45, 60, 75, 100, 125)]
    for a, who in ((g, "guest"), (h, "host")):
        used = []
        for n in range(8):
            tile = f"Sorter/Power{n}/Button$"
            if not a.has(tile):
                a.click("PowersButton", real=1.2)
            wallets, stood = dict(a.m("wallets")), len(a.m("towers"))
            a.click(tile, real=0.5)
            if not a.has("CancelPurchaseButton"):
                print("  ", who, tile, "not taken:", a.texts("opup|elper")[:3], flush=True)
                continue
            for at in spots:
                a.click(a.ground(*at), real=0.3)
                if not a.has("CancelPurchaseButton"):
                    used.append(n)
                    break
            a.wait(1.0)
            if a.has(OK):
                a.click(OK, real=0.5)
            app.check(f"{who}: Power {n} costs nobody cash", all(a.m("wallets")[k] >= wallets[k] for k in wallets), (wallets, a.m("wallets")))
            print("  ", who, n, len(a.m("towers")) - stood, "towers more", flush=True)
        app.check(f"{who}: the Powers can be used", len(used) >= 6, used)
        app.wait(1.0)
        app.check(f"{who}: both games have the same towers", [t["id"] for t in h.m("towers")] == [t["id"] for t in g.m("towers")], (h.m("towers"), g.m("towers")))
        a.key("Escape", real=0.5) if a.has("CancelPurchaseButton") else None
        a.shot("used")
    app.check("nobody's own are taken", held() == before, (before, held()))
    agree(app, "Powers")


def coop_line(app, n, lag):
    """A bad line for every guest: the start, twenty rounds, the match lost, a guest's Continue."""
    table = party(app, n, "round=1:cash=60000:lives=150", lag=lag)
    spots = ((-40, 45), (20, 20), (-60, 60), (60, 60))
    for a, at in zip(table, spots):
        i = a.place(a.tile("BoomerangMonkey"), *at)
        put_away(a)
        a.select(i)
        for p in (1, 1, 1, 3, 3):
            a.click(up(p), real=1.3)
        put_away(a)
    app.wait(3.0)
    app.check(f"{n} players: a tower each, upgraded, in all games", all(len(a.m("towers")) == n and all(t["tiers"] == [3, 0, 2] for t in a.m("towers")) for a in table), [[t["tiers"] for t in a.m("towers")] for a in table])
    app.click("FastFoward-Go", real=1.0)
    def on():
        if not app.m("active"):
            app.click("FastFoward-Go", real=0.6)
        elif app.m("speed") != 3 and app.m("speed") != 2:
            app.click("FastFoward-Go", real=0.6)
        return app.m("round") >= 21
    app.check(f"{n} players: round 21", app.until(on, 900, 0.5), (app.m("round"), app.m("lives"), app.m("menu")))
    app.shot("round21")
    for a in table:
        a.select(next(t["id"] for t in a.m("towers") if t["owner"] == table.index(a)))
        a.click("SelectedTowerWorth/Sell$", real=1.5)
        put_away(a)
    app.check(f"{n} players: all sold", app.until(lambda: all(not a.m("towers") for a in table), 15), [len(a.m("towers")) for a in table])
    def lost():
        if not app.m("active") and not app.m("menu"):
            app.click("FastFoward-Go", real=0.6)
        return all(a.m("menu") == "CoopDefeat" for a in table)
    app.check(f"{n} players: lost for all", app.until(lost, 300, 0.5), [a.m("menu") for a in table])
    app.wait(6.0)
    last = table[-1]
    rnd = app.m("round")
    last.click("ContinueButton$", real=1.5)
    last.click("ConfirmButton$", real=2.0)
    app.check(f"{n} players: the last guest's Continue is for all", app.until(lambda: all(not a.m("over") and a.m("menu") != "CoopDefeat" for a in table), 30), [a.m("menu") for a in table])
    for a in table[:-1]:
        notice(a, f"{n} players")
    app.check(f"{n} players: the same round, lives back", all(a.m("round") == rnd and a.m("lives") > 0 for a in table), [(a.m("round"), a.m("lives")) for a in table])
    i = table[1].place(table[1].tile("DartMonkey"), 20, 20)
    app.check(f"{n} players: a guest can place again", i and app.until(lambda: all(a.tower(i) for a in table), 10), i)
    app.wait(5.0)
    agree(app, f"{n} players, {lag}", 1500)


@case
def coop_line2(app):
    coop_line(app, 2, "300:5")


@case
def coop_line3(app):
    coop_line(app, 3, "200:5")


@case
def coop_line4(app):
    coop_line(app, 4, "150:3")


@case
def coop_boss_lost(app):
    """A boss match of two, lost to the boss: both see it, the guest continues, lost again."""
    h, g = pair(app, "boss:Bloonarius:cash=30000:lives=50000")
    app.check("the boss match starts at round 40 for both", h.m("round") == g.m("round") == 40, (h.m("round"), g.m("round")))
    h.place(h.tile("DartMonkey"), -40, 45)
    g.place(g.tile("DartMonkey"), 20, 20)
    put_away(h), put_away(g)
    h.click("FastFoward-Go", real=1.0)
    h.click("FastFoward-Go", real=1.0)
    app.check("the boss and its health in both games", h.until(lambda: h.texts("BossHpTxt") and g.texts("BossHpTxt"), 90), (h.texts("BossUi"), g.texts("BossUi")))
    app.wait(3.0)
    h.shot("boss"), g.shot("boss")
    ended = lambda: all(a.m("over") and a.m("menu") for a in (h, g))
    app.check("the boss wins, for both", h.until(ended, 700, 0.5), (h.m("menu"), g.m("menu"), h.m("lives"), h.texts("BossUi")))
    h.wait(6.0)
    h.shot("lost"), g.shot("lost")
    print("  ", h.m("menu"), sorted({c[0] for c in h.all("Button|Btn")})[:14], h.texts("efeat")[:10], flush=True)
    g.click("ContinueButton$", real=1.5)
    g.shot("question")
    if g.has("ConfirmButton$"):
        g.click("ConfirmButton$", real=2.0)
    app.check("the guest's Continue is for both", h.until(lambda: not h.m("over") and not g.m("over") and h.m("lives") > 0, 30), (h.m("menu"), g.m("menu"), h.m("lives")))
    notice(h, "boss continued")
    app.check("both can go on", not h.m("menu") and not g.m("menu") and h.has("FastFoward-Go") and g.has("FastFoward-Go"), (h.m("menu"), g.m("menu")))
    h.click("FastFoward-Go", real=3.0) if not h.m("active") else None
    agree(app, "boss lost", 300)


@case
def coop_looks(app):
    """Each player's own blimp looks: the blimps take turns between the players, the same for both."""
    h, g = pair(app, "round=99:end=110:cash=100000:lives=100000", both={"RRBTD6_TROPHIES": "BloonsMOABSkinBee"}, guest_env={"RRBTD6_TROPHIES": "BloonsMOABSkinBoat"})
    h.click("FastFoward-Go", real=0.5)
    app.check("blimps come", app.until(lambda: len(h.m("blimps")) >= 6, 60), h.m("blimps"))
    app.wait(1.0)
    a, b = ({i: (look, model) for i, look, model in x.m("blimps")} for x in (h, g))
    both = {i: a[i] for i in a if i in b}
    app.check("both see the same looks", len(both) >= 5 and all(b[i] == v for i, v in both.items()), (a, b))
    app.check("the host's bee, the guest's boat in turns", all(("MoabBee", "MoabBoat")[look % 2] in model for look, model in both.values()) and len({look % 2 for look, _ in both.values()}) == 2, both)
    h.shot("looks"), g.shot("looks")
    app.wait(5.0)
    agree(app, "different looks", 60)


SHOTS = dict(both={"RRBTD6_TROPHIES": "TPBombshooterFireworks,GameUIPowerSkinRoadSpikesFlowerPatch"},
             guest_env={"RRBTD6_TROPHIES": "TowerProjectileBombshooterPumpkin,TEAMPU-Snowflakes"})


def bombs(h, g):
    """A Bomb Shooter each: their ids, host's first."""
    ids = []
    for a, at in ((h, (-40, 45)), (g, (20, 20))):
        ids.append(a.place(a.tile("BombShooter"), *at))
        put_away(a)
    return ids


def their_looks(app, h, g, ids, what):
    """Each Bomb Shooter's effects are its owner's in both games."""
    app.check(f"{what}: both towers stand in both games", h.until(lambda: all(a.tower(i) for a in (h, g) for i in ids), 10), (h.m("towers"), g.m("towers")))
    for i, words in zip(ids, ("Firework", "mpkin|umpkin")):
        names = [a.tower(i).get("names") for a in (h, g)]
        app.check(f"{what}: {words.split('|')[-1]} on its owner's tower in both games", names[0] == names[1] and any(re.search(words, n) for n in names[0] or []), names)


@case
def coop_tower_looks(app):
    """Each player's own shot looks: a tower wears its owner's items on both screens."""
    h, g = pair(app, "round=30:cash=100000:lives=100000", **SHOTS)
    ids = bombs(h, g)
    their_looks(app, h, g, ids, "placed")
    h.click("FastFoward-Go", real=4.0)
    for a in (h, g):
        for whose, i in zip(("host", "guest"), ids):
            app.check(f"a shot of the {whose}'s tower flies", a.until(lambda: any(o == i for o, _ in a.m("shots") or []), 30, 0), a.m("shots"))
            a.shot(f"{whose}s_shot")
    agree(app, "different tower looks", 100)


@case
def coop_tower_looks_back(app):
    """The same two, the guest with a hero skin of their own too, out and back by Rejoin after half a minute: they get the match's state itself, no replay."""
    stop = app.out / "stop_back.txt"
    stop.unlink(missing_ok=True)
    h, g = pair(app, "round=30:cash=100000:lives=100000", both=SHOTS["both"], guest_env={**SHOTS["guest_env"], "RRBTD6_COOP_TEST_REFUSED": f"@{stop}"}, guest_settings={"hero_skins": {"Quincy": "Cyber Quincy"}})
    ids = bombs(h, g)
    h.click("FastFoward-Go", real=1.0)
    stop.write_text("Connection lost")
    app.check("the guest is out", g.until(lambda: g.has("RejoinButton$"), 20), g.texts("Container/")[:8])
    h.wait(10.0)
    stop.unlink()
    g.click("RejoinButton$", real=1.0)
    app.check("and back", g.until(lambda: g.m() and not g.m("menu") and not g.has("RejoinButton$|HomeButton$") and len(g.m("towers")) == 2, 120), g.texts("Container/")[:8])
    app.wait(6.0)
    said = [l for a in (h, g) for l in a.log_text().splitlines() if "co-op:" in l and "state" in l]
    app.check("the host's state was loaded, none refused", any("loaded the host's state" in l for l in said) and not any("no state for" in l or "wasn't loaded" in l for l in said), said)
    their_looks(app, h, g, ids, "after the return")
    h.shot("back"), g.shot("back")
    agree(app, "a return with different looks", 100, stopped=True)


@case
def coop_boss_elite(app):
    """An elite boss match of two, the guest on a bad line (300 ms late, 5 % lost): every tier beaten so far leaves both in the same game."""
    h, g = pair(app, "boss:Bloonarius:elite:cash=9999999:lives=1000000", lag="300:5")
    app.check("the elite boss for both", app.until(lambda: all(a.texts("BossHpTxt") for a in (h, g)) or (not h.m("active") and h.click("FastFoward-Go", real=0.5) and False), 60, 0.5),
              [a.texts("BossHpTxt") for a in (h, g)])
    h.shot("elite"), g.shot("elite")

    def buy(a, i, path):
        """One upgrade there and back over the line."""
        was = a.tower(i)
        a.click(up(path), real=0.3)
        if a.has("CommonPopup.*ConfirmButton"):
            a.click("CommonPopup.*ConfirmButton", real=0.3)
        return a.until(lambda: (a.tower(i) or was) != was and a.tower(i)["tiers"] != was["tiers"], 6)

    def stand(a, kind, spot):
        i = a.place(a.tile(kind), *spot)
        put_away(a)
        return i if i and a.select(i) else None
    kinds = ("DartMonkey", "BoomerangMonkey", "NinjaMonkey", "WizardMonkey", "EngineerMonkey", "MonkeyAce")
    spots = [(x, y) for y in (-90, -60, 0, 45, 75, 100) for x in (-120, -92, -64, -20, 20, 48, 76, 104)]
    n = 0
    for kind in kinds:
        for a in (h, g):
            for path in (1, 2, 3):
                i = stand(a, kind, spots[n % len(spots)])
                n += 1
                if i:
                    for _ in range(5):
                        buy(a, i, path)
                if i and path == 3:
                    a.click(up(path), real=1.5)
                    if a.m("menu") == "Paragon":
                        a.click("ParagonConfirmationPopup/AnimatedObject/Confirm", real=6.0)
                put_away(a)
    owners = [sorted(t["owner"] for t in a.m("towers") if t["paragon"] is not None) for a in (h, g)]
    print("  ", owners, h.m("round"), h.texts("BossHpTxt"), flush=True)
    app.check("each player's Paragons in both games", owners[0] == owners[1] and {0, 1} <= set(owners[0]), owners)
    for n, spot in enumerate(spots):
        a = (h, g)[n % 2]
        i = stand(a, "SuperMonkey", spot)
        for p in (3, 3, 3, 3, 1, 1) if i else ():
            buy(a, i, p)
        put_away(a)
    print("  ", len(h.m("towers")), "towers", flush=True)
    seen, start = {}, time.time()

    def on():
        if h.m("menu") or g.m("menu"):
            return bool(h.m("menu") and g.m("menu"))
        if not h.m("active") or h.m("speed") == 1:
            h.click("FastFoward-Go", real=0.5)
        hp = " ".join(h.texts("BossHpTxt"))
        if hp and hp.split("/")[-1] not in seen:
            seen[hp.split("/")[-1]] = h.m("round")
        return False
    ended = h.until(on, 6000, 0.5)
    print(f"   {time.time() - start:.0f} s, the tiers' health and rounds: {seen}; round {h.m('round')}, won {h.m('won')}, left {h.texts('BossHpTxt')}", flush=True)
    app.check("the match ends the same for both", ended and h.m("won") == g.m("won") and h.m("menu") == g.m("menu"), [(a.m("won"), a.m("menu"), a.m("round")) for a in (h, g)])
    app.check("all five elite tiers beaten", h.m("won") and g.m("won"), (h.m("round"), h.m("menu"), seen))
    h.wait(6.0)
    h.shot("end"), g.shot("end")
    agree(app, "elite boss, bad line", 3000)


@case
def coop_boss_won(app):
    """A boss match of two through all five bosses to the victory screen."""
    h, g = pair(app, "boss:Bloonarius:cash=9999999:lives=1000000")
    # Two Paragons each, before anything stands in front of them. (With Super Monkeys alone the fifth boss, 3,600,000 health for two, had 1,582,331 left when it won in round 133.)
    for a, kind, spots in ((h, "DartMonkey", ((-100, 45), (-80, 60), (-28, 48))), (g, "NinjaMonkey", ((100, 50), (110, 20), (20, 45))),
                           (h, "BoomerangMonkey", ((-110, -75), (-80, -75), (-65, -28))), (g, "WizardMonkey", ((75, -70), (105, -70), (55, 5)))):
        for path, spot in enumerate(spots, 1):
            i = a.place(a.tile(kind), *spot)
            put_away(a)
            if not i or not a.select(i):
                app.check(f"{kind} {path} stands and opens", False, (i, a.m("selected"), a.m("placing"), [(t["id"], t["kind"] if "kind" in t else "", t["at"]) for t in a.m("towers")]))
            for _ in range(5):
                a.click(up(path), real=0.7)
            if path == 3:
                a.click(up(path), real=1.0)
                a.click("ParagonConfirmationPopup/AnimatedObject/Confirm", real=5.0) if a.m("menu") == "Paragon" else None
            put_away(a)
    app.check("two Paragons each, in both games", all(sorted(t["owner"] for t in a.m("towers") if t["paragon"] is not None) == [0, 0, 1, 1] for a in (h, g)),
              [(t["owner"], t["tiers"], t["paragon"]) for t in h.m("towers")])
    grid = [(x, y) for y in (-90, -60, 0, 40, 95) for x in (-115, -70, -15, 45, 105)]
    for n, (x, y) in enumerate(grid):
        a = (h, g)[n % 2]
        i = a.place(a.tile("SuperMonkey"), x, y)
        put_away(a)
        if not i or not a.select(i):
            put_away(a)
            continue
        for p in (3, 3, 3, 3, 1, 1):
            a.click(up(p), real=0.4)
            if a.has("CommonPopup.*ConfirmButton"):
                a.click("CommonPopup.*ConfirmButton", real=0.8)
        put_away(a)
    for a, spots in ((h, ((-60, 45), (20, 20), (90, -20))), (g, ((-40, 80), (60, 60), (-100, -20)))):
        for n, (x, y) in enumerate(spots):
            i = a.place(a.tile("SuperMonkey"), x, y)
            put_away(a)
            if not i or not a.select(i):
                put_away(a)
                continue
            for p in ((2, 2, 2, 2, 2, 1, 1), (1, 1, 1, 2, 2), (3, 3, 3, 3, 1, 1))[n]:
                a.click(up(p), real=0.6)
                if a.has("CommonPopup.*ConfirmButton"):
                    a.click("CommonPopup.*ConfirmButton", real=0.8)
            put_away(a)
    print("  ", [(t["owner"], t["tiers"]) for t in h.m("towers")], h.m("wallets"), flush=True)
    seen, start = [], time.time()
    def on():
        if h.m("menu") or g.m("menu"):
            return h.m("won") and g.m("won")
        if not h.m("active") or h.m("speed") == 1:
            h.click("FastFoward-Go", real=0.5)
        tier = " ".join(h.texts("BossHpTxt"))
        if tier and (not seen or seen[-1] != h.m("round")):
            seen.append(h.m("round"))
            if tier.split("/")[-1] != " ".join(g.texts("BossHpTxt")).split("/")[-1]:
                print("   boss health", tier, g.texts("BossHpTxt"), flush=True)
        return False
    won = h.until(on, 4500, 0.5)
    print(f"   {time.time() - start:.0f} s, rounds with a boss: {seen}", flush=True)
    app.check("all five beaten: won for both", won, (h.m("round"), h.m("menu"), g.m("menu"), h.m("lives"), h.texts("BossUi")))
    h.wait(6.0)
    h.shot("won"), g.shot("won")
    app.check("the victory screen for both", h.m("menu") == g.m("menu") and "Victory" in str(h.m("menu")), (h.m("menu"), g.m("menu")))
    print("  ", sorted({c[0] for c in g.all("Button|Btn")})[:14], g.texts("ictory")[:24], flush=True)
    for a in (h, g):
        if a.has("NextButton"):
            a.click("NextButton", real=3.0)
    h.shot("won2"), g.shot("won2")
    print("  ", sorted({c[0] for c in g.all("Button|Btn")})[:14], flush=True)
    agree(app, "boss won", 3000)
    g.click("HomeB(tn|utton)$", real=2.0)
    if g.has("ConfirmButton$"):
        g.click("ConfirmButton$", real=2.0)
    app.check("the guest goes home", g.until(lambda: not g.m(), 30), g.m("menu"))


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--exe", type=Path, required=True)
    p.add_argument("--data", type=Path, required=True)
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--only", default="")
    p.add_argument("--script", type=Path)
    p.add_argument("--window", default="1920x1080")
    p.add_argument("--language", type=int, default=LANGUAGE)
    p.add_argument("--how", choices=HOWS, default=HOW, help="the plain presses of the cases with a finger or a controller instead")
    a = p.parse_args()
    globals().update(LANGUAGE=a.language, HOW=a.how)
    a.out = a.out.resolve()
    a.out.mkdir(parents=True, exist_ok=True)
    box = new_box(a.out, a.exe.resolve(), a.data.resolve())
    only = [s for s in a.only.split(",") if s]
    cases = {n: f for n, f in CASES.items() if not only or n in only}
    if a.script:
        code = compile(a.script.read_text(encoding="utf-8"), str(a.script), "exec")
        cases = {a.script.stem: lambda app: exec(code, {"app": app, "App": App, "Gone": Gone, "pair": pair})}
    rows = []
    for name, case in cases.items():
        app = None
        try:
            app = App(box, a.out, name, a.window)
            case(app)
        except Exception as e:
            traceback.print_exc()
            if app:
                app.check("played to its end", False, repr(e))
                try:
                    app.shot("stopped")
                except Exception:
                    pass
            else:
                rows.append((name, "starts", False, repr(e)))
        if app:
            for o in app.others or ([app.peer] if app.peer else []):
                o.close()
            app.close()
            rows += [(name, *c) for c in app.checks]
        (a.out / "match_walk.tsv").write_text("".join("\t".join((r[0], r[1], "ok" if r[2] else f"BAD {r[3]}")) + "\n" for r in rows), encoding="utf-8")
    bad = sum(not r[2] for r in rows)
    print(f"{len(rows)} checks, {bad} bad")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
