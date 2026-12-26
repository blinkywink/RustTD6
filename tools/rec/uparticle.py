"""Unity's particles, step by step, from an exported effect.json: the reference model for renderer/src/particles.rs,
checked against the real game's own particles (SimRecorder `lab_*`: LB / LS lines of a .fx file).

    python tools/rec/uparticle.py <file.fx> <effects dir> [--only <text>] [--show] [--dump <out>]

    --dump: the systems and the real particles as JSON lines, for the renderer's own test (RRBTD6_PARTICLE_LAB=<out> cargo test lab_particles)

Engine notes with the addresses: docs/dev/research/unity-particles.md. A lab copy stands alone (own object at the origin,
unit scale, Simulate(1/60) per step), so positions compare in the system's own frame.
"""
import base64
import json
import math
import os
import struct
import sys

M = 0xFFFFFFFF
MT = 0x6C078965
K = dict(speed=0x96AA4DE3, flip=0xFF2BB1A4, force=0x12460F3B, sheet=0x13371337, color=0x591BC05C, rot=0x6AED452E, size=0x8D2C8431, velocity=0xE0FBD834, gravity=0xE2B7C3C3, speed_mod=0xBA821F34)


def f32(v):
    return struct.unpack("<f", struct.pack("<f", v))[0]


class Rand:
    def __init__(self, seed):
        self.x = seed & M
        self.y = (self.x * MT + 1) & M
        self.z = (self.y * MT + 1) & M
        self.w = (self.z * MT + 1) & M

    def next(self):
        t = (self.x ^ (self.x << 11)) & M
        self.x, self.y, self.z = self.y, self.z, self.w
        self.w = (self.w ^ (self.w >> 19) ^ t ^ (t >> 8)) & M
        return self.w

    def f(self):
        return unit(self.next())


def unit(u):
    return (u & 0x7FFFFF) * 1.1920930376163597e-07


class Rand4:
    def __init__(self, seed):
        self.r = [Rand(seed + k * 0x16F) for k in range(4)]

    def next(self):
        return [r.next() for r in self.r]

    def f(self):
        return [unit(u) for u in self.next()]


def keys(k, t):
    if not k:
        return 1.0
    if t <= k[0][0] or len(k) == 1:
        return k[0][1]
    if t >= k[-1][0]:
        return k[-1][1]
    i = next(i for i, x in enumerate(k) if x[0] > t)
    a, b = k[i - 1], k[i]
    dt = b[0] - a[0]
    u = (t - a[0]) / dt
    return ((2 * u**3 - 3 * u * u + 1) * a[1] + (u**3 - 2 * u * u + u) * dt * a[3] + (3 * u * u - 2 * u**3) * b[1] + (u**3 - u * u) * dt * b[2])


def curve(c, t, r):
    m = c["m"]
    if m == 0:
        return c["s"]
    if m == 1:
        return c["s"] * keys(c["c"], t)
    if m == 2:
        lo = c["s"] * keys(c["c0"], t)
        return lo + (c["s"] * keys(c["c"], t) - lo) * r
    return c["lo"] + (c["s"] - c["lo"]) * r


def grad(g, t):
    out = []
    c = g["c"]
    a = g["a"]
    for ks, n in ((c, 3), (a, 1)):
        if t <= ks[0][0]:
            out += ks[0][1:1 + n]
            continue
        for p, q in zip(ks, ks[1:]):
            if t <= q[0]:
                u = 1.0 if g.get("fixed") else (t - p[0]) / max(q[0] - p[0], 1e-6)
                out += [p[1 + i] + (q[1 + i] - p[1 + i]) * u for i in range(n)]
                break
        else:
            out += ks[-1][1:1 + n]
    return out


def color(c, t, r):
    m = c["m"]
    if m == 0:
        return c["c"]
    if m == 1:
        return grad(c["g"], t)
    if m == 2:
        return [a + (b - a) * r for a, b in zip(c["c0"], c["c"])]
    if m == 3:
        return [a + (b - a) * r for a, b in zip(grad(c["g0"], t), grad(c["g"], t))]
    return grad(c["g"], r)


def euler(rot):
    """Quaternion.Euler as a matrix (y * x * z)."""
    x, y, z = (math.radians(v) for v in rot)
    cx, sx, cy, sy, cz, sz = math.cos(x), math.sin(x), math.cos(y), math.sin(y), math.cos(z), math.sin(z)
    ry = [[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]]
    rx = [[1, 0, 0], [0, cx, -sx], [0, sx, cx]]
    rz = [[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]]
    mul = lambda a, b: [[sum(a[i][k] * b[k][j] for k in range(3)) for j in range(3)] for i in range(3)]
    return mul(mul(ry, rx), rz)


def app(m, v):
    return [sum(m[i][k] * v[k] for k in range(3)) for i in range(3)]


def norm(v):
    n = math.sqrt(sum(a * a for a in v))
    return [a / n for a in v] if n > 1e-12 else [0.0, 0.0, 0.0]


class System:
    def __init__(self, sys_, seed):
        self.s, self.seed = sys_, seed
        self.ini, self.shp, self.emi, self.frc = Rand4(seed), Rand4(seed), Rand(seed), Rand4(seed)
        self.t, self.acc, self.parts = 0.0, 0.0, []
        self.proc = False
        d = sys_["delay"]
        self.delay = curve(d, 0.0, 0.0)

    def rand_dir(self):
        a, u = self.shp.f(), self.shp.f()
        out = []
        for i in range(4):
            h = 2 * u[i] - 1
            r = math.sqrt(max(1 - h * h, 0))
            out.append([r * math.cos(a[i] * 2 * math.pi), r * math.sin(a[i] * 2 * math.pi), h])
        return out

    def arcs(self, b, n):
        """The arc angle of particles b..b+3 (of n born together)."""
        s = self.s["shape"]
        arc, sp = math.radians(s["arc"]), s.get("arc_spread") or 0.0
        if s.get("arc_mode") == 3:
            v = [((b + i) / n) for i in range(4)]
            return [math.floor(x / sp) * sp * arc if sp > 0 else x * arc for x in v]
        u = self.shp.f()
        if sp > 0:
            return [math.floor(x * math.ceil(1 / sp) * sp / sp) * sp * arc for x in u]
        return [x * arc for x in u]

    def shape(self, n):
        s = self.s.get("shape")
        if not s:
            return [([0.0] * 3, [0.0, 0.0, 1.0])] * n
        kind, out, R = s["type"], [], s["radius"]
        th = min(max(s["thickness"], 0.0), 1.0)
        for b in range(0, n, 4):
            q = []
            if kind in (4, 7, 8, 9, 10, 11):
                a, u = self.arcs(b, n), self.shp.f()
                k2 = (1 - th) ** 2
                ln = self.shp.f() if kind in (8, 9) else None
                for i in range(4):
                    r = math.sqrt(1 - u[i] + k2 * u[i]) if kind < 10 else math.sqrt(k2 + (1 - k2) * u[i])
                    c, d = math.cos(a[i]), math.sin(a[i])
                    if kind >= 10:
                        q.append(([c * r * R, d * r * R, 0.0], [c, d, 0.0]))
                        continue
                    k = math.radians(s["angle"])
                    dr = [c * r * math.sin(k), d * r * math.sin(k), math.cos(k)]
                    ps = [c * r * R, d * r * R, 0.0]
                    if ln:
                        ps = [x + y * ln[i] * s.get("length", 5.0) for x, y in zip(ps, norm(dr))]
                    q.append((ps, dr))
            elif kind in (5, 15, 16):
                x, y, z = self.shp.f(), self.shp.f(), self.shp.f()
                q = [([(x[i] - 0.5) * s["box"][0], (y[i] - 0.5) * s["box"][1], (z[i] - 0.5) * s["box"][2]], [0.0, 0.0, 1.0]) for i in range(4)]
            elif kind == 17:
                a, t, u = self.arcs(b, n), self.shp.f(), self.shp.f()
                for i in range(4):
                    r = math.sqrt((1 - th) ** 2 * (1 - u[i]) + u[i])
                    c, d, t_ = math.cos(a[i]), math.sin(a[i]), t[i] * 2 * math.pi
                    v = [c * math.cos(t_), d * math.cos(t_), math.sin(t_)]
                    q.append(([c * R + v[0] * r * s["donut"], d * R + v[1] * r * s["donut"], v[2] * r * s["donut"]], v))
            elif kind == 12:
                a = self.shp.f() if s.get("arc_mode") != 3 else [(b + i) / n for i in range(4)]
                q = [([(2 * a[i] - 1) * R, 0.0, 0.0], [0.0, 1.0, 0.0]) for i in range(4)]
            elif kind == 18:
                x, y = self.shp.f(), self.shp.f()
                q = [([(x[i] - 0.5) * s["box"][0], (y[i] - 0.5) * s["box"][1], 0.0], [0.0, 0.0, 1.0]) for i in range(4)]
            else:
                a, z, u = self.arcs(b, n), self.shp.f(), self.shp.f()
                for i in range(4):
                    h = z[i] * 2 - 1
                    r = math.sqrt(max(1 - h * h, 0))
                    v = [r * math.cos(a[i]), r * math.sin(a[i]), h if kind < 2 else abs(h)]
                    k = (1 + ((1 - th) ** 3 - 1) * u[i]) ** (1 / 3)
                    q.append(([c * k * R for c in v], v))
            if s["random_dir"] > 0:
                w = s["random_dir"]
                q = [(p_, [x + (y - x) * w for x, y in zip(norm(d), e)]) for (p_, d), e in zip(q, self.rand_dir())]
            if s["spherize"] > 0:
                w = s["spherize"]
                q = [(p_, [x + (y - x) * w for x, y in zip(norm(d), norm(p_))]) for p_, d in q]
            if s.get("jitter"):
                q = [([x + y * s["jitter"] for x, y in zip(p_, e)], d) for (p_, d), e in zip(q, self.rand_dir())]
            out += q
        m, sc = euler(s["rot"]), [1, 1, 1] if kind in (5, 15, 16, 18) else s["box"]
        mul = lambda v: [x * y for x, y in zip(v, sc)]
        return [([a + b for a, b in zip(app(m, mul(p)), s["pos"])], norm(app(m, mul(norm(d))))) for p, d in out[:n]]

    def birth(self, n, nt):
        """n new particles; draws come per block of four."""
        i, out = self.s["init"], []
        n = min(n, i["max"] - len(self.parts))
        for b in range(0, n, 4):
            if self.proc:
                life, seed = self.ini.f(), self.ini.next()
            else:
                seed, life = self.ini.next(), self.ini.f()
            sx = self.ini.f()
            sy = self.ini.f() if i["size3d"] else sx
            sz = self.ini.f() if i["size3d"] else sx
            rz = self.ini.f()
            rx = self.ini.f() if i["rotation3d"] else rz
            ry = self.ini.f() if i["rotation3d"] else rz
            col = self.ini.f()
            for k in range(min(4, n - b)):
                size = [curve(i["size"], nt, sx[k])] + ([curve(i["size_y"], nt, sy[k]), curve(i["size_z"], nt, sz[k])] if i["size3d"] else [])
                out.append(dict(seed=seed[k], life=max(curve(i["lifetime"], nt, life[k]), 1e-5), size=[max(x, 0) for x in size],
                                rot=[curve(i["rotation_x"], nt, rx[k]) if i["rotation3d"] else 0.0, curve(i["rotation_y"], nt, ry[k]) if i["rotation3d"] else 0.0,
                                     curve(i["rotation"], nt, rz[k])],
                                color=color(i["color"], nt, col[k]), pct=0.0))
                out[-1]["inv"] = f32(1.0 / f32(out[-1]["life"]))
        for p, (pos, d) in zip(out, self.shape(n) if n > 0 else []):
            sp = curve(i["speed"], nt, Rand(p["seed"] + K["speed"]).f())
            p["pos"], p["vel"] = pos, [c * sp for c in d]
        return out

    def move(self, p, dt):
        u = min(p["pct"] / 100, 1.0)
        g = curve(self.s["init"]["gravity"], u, Rand(p["seed"] + K["gravity"]).f())
        p["vel"][1] -= 9.81 * g * dt
        ex = [0.0] * 3
        fo = self.s.get("force")
        if fo:
            r = Rand(p["seed"] + K["force"])
            rr = p["jolt"] if fo.get("per_frame") else [r.f(), r.f(), r.f()]
            for a, ax in enumerate("xyz"):
                p["vel"][a] += curve(fo[ax], u, rr[a]) * dt
        ve = self.s.get("velocity")
        if ve:
            r = Rand(p["seed"] + K["velocity"])
            rr = [r.f(), r.f(), r.f()]
            ex = [curve(ve[ax], u, rr[a]) for a, ax in enumerate("xyz")]
        p["pos"] = [a + (v + e) * dt for a, v, e in zip(p["pos"], p["vel"], ex)]
        ro = self.s.get("rotation")
        if ro:
            r = Rand(p["seed"] + K["rot"]).f()
            p["rot"][2] += curve(ro["z"], u, r) * dt

    def age(self, p, dt):
        p["pct"] = min(f32(f32(f32(100 * f32(dt)) * p["inv"]) + p["pct"]), 100.00000762939453)

    def step(self, dt, whole=None):
        """One frame (0x180f649e0 cuts it into equal parts of at most 0.2 s)."""
        if whole is None:
            whole = f32(f32(dt) * self.s["speed"])
        if whole < 1e-5:
            return
        self.part(whole)

    def prewarm(self):
        """0x180f6ae80: the longest lifetime is run beforehand, ending at time 0 of a loop."""
        life = self.s["init"]["lifetime"]
        L = max(life["s"], life["lo"]) if life["m"] == 3 else max((k[1] for k in life["c"]), default=1) * life["s"] if life["m"] else life["s"]
        d = self.s["duration"]
        self.t = -L + math.ceil(L / d) * d
        self.delay = 0.0
        self.proc = True
        n = math.ceil(f32(f32(L) / f32(0.2)))
        for _ in range(n):
            self.part(f32(f32(L) / n))
        self.proc = False

    def jolts(self, parts):
        """ForceModule.randomizePerFrame (0x180f0b870): x, y, z for every four particles, each step."""
        if (self.s.get("force") or {}).get("per_frame"):
            for b in range(0, len(parts), 4):
                r = [self.frc.f(), self.frc.f(), self.frc.f()]
                for k, p in enumerate(parts[b:b + 4]):
                    p["jolt"] = [a[k] for a in r]

    def part(self, dt):
        s = self.s
        dur = s["duration"]
        self.jolts(self.parts)
        for p in self.parts:
            self.move(p, dt)
            self.age(p, dt)
        i = 0
        while i < len(self.parts):   # (a dead one's place goes to the last)
            if self.parts[i]["pct"] <= 100:
                i += 1
            else:
                self.parts[i] = self.parts[-1]
                self.parts.pop()
        em = dt
        if self.delay > 0:
            em = max(dt - self.delay, 0.0)
            self.delay = max(self.delay - dt, 0.0)
        t0, dur = self.t, f32(dur)
        self.t = f32(self.t + em)
        lp = s["looping"]
        if lp:
            while self.t >= dur:
                self.t = f32(self.t - dur)
        else:
            self.t = min(self.t, dur)
            if self.t >= dur:
                return
        e = s.get("emission")
        if em <= 0 or not e:
            return
        # 0x180f057a0: the rate over [t0, t1], then the bursts whose time lies in it (a wrapped loop: [0, t1] first).
        t1, nt, r = self.t, self.t / dur, self.emi.f()
        spans = [(t0, t1)] if t0 <= t1 else [(0.0, t1), (t0, dur)]
        cnt = 0.0
        for a, b in spans:
            cnt = f32(cnt + f32(f32(curve(e["rate"], b / dur, r)) * f32(b - max(a, 0.0))))
        tot = f32(cnt + self.acc)
        n = int(tot)
        self.acc = f32(tot - n)
        nb, bshare = 0, 0.0
        for a, z in ([(t0, t1)] if t0 <= t1 else [(0.0, t1), (t0, f32(dur + 1e-4))]):
            for b in e["bursts"]:
                bt, cy, iv = f32(b["time"]), b["cycles"], b["interval"]
                if not (a <= bt < z):
                    if cy == 1 or bt >= a:
                        continue
                    q = (a - bt) / iv
                    if cy and not q < cy - 1 or not int(q) < int((z - bt) / iv):
                        continue
                if b["probability"] < 1 and self.emi.f() > b["probability"]:
                    continue
                bc = b["count"]
                if bc["m"] == 3:
                    lo, hi = sorted((int(bc["lo"]), int(bc["s"])))
                    nb += lo + self.emi.next() % (hi + 1 - lo)
                else:
                    nb += int(curve(bc, z / dur, self.emi.f() if bc["m"] else 0.0))
                bshare = 1 - min(max((bt - a) / (z - a), 0.0), 1.0)
        new = self.birth(n + nb, nt)
        self.jolts(new)
        for i, p in enumerate(new):
            share = min(max((i + self.acc) / cnt if cnt > 1e-4 and i < n else bshare, 1e-6), 1.0)
            d = em * share
            self.move(p, d)
            self.age(p, d)
        self.parts += new


def lab(path):
    cur, lf = None, {}
    for line in open(path, encoding="utf-8"):
        w = line.rstrip("\n").split(" ")
        if w[0] == "LF" and w[1].startswith("P."):
            lf[w[1][2:]] = (int(w[2]), w[3])
        elif w[0] == "LB":
            cur = (w[1], int(w[2]), [])
            yield_ = cur
        elif w[0] == "LS" and cur:
            cur[2].append((float(w[2]), int(w[3]), w[4], w[5]))
            if len(cur[2]) == int(w[1]) + 1 and len(cur[2]) > 0 and int(w[1]) == STEPS[0]:
                yield lf, yield_
                cur = None


STEPS = [30]
JIT = {}


def decode(b, lf, size):
    raw = base64.b64decode(b)
    out = []
    for o in range(0, len(raw), size):
        p = {}
        for k, (at, ty) in lf.items():
            if k.count(".") > 1:
                continue
            fm = {"System.Single": "f", "System.UInt32": "I", "System.Int32": "i"}.get(ty)
            if fm:
                p[k] = struct.unpack_from("<" + fm, raw, o + at)[0]
            elif ty.endswith("Vector3"):
                p[k] = struct.unpack_from("<3f", raw, o + at)
        out.append(p)
    return out


if __name__ == "__main__":
    fx, eff = sys.argv[1:3]
    only = sys.argv[sys.argv.index("--only") + 1] if "--only" in sys.argv else ""
    show = "--show" in sys.argv
    head = [l for l in open(fx, encoding="utf-8") if l.startswith(("# particle size", "LB "))]
    size = int(next(l for l in head if l.startswith("# particle")).split()[3])
    STEPS[0] = int(next(l for l in head if l.startswith("LB")).split()[3])
    ok = bad = none = 0
    dump = open(sys.argv[sys.argv.index("--dump") + 1], "w") if "--dump" in sys.argv else None
    for lf, (path, seed, steps) in lab(fx):
        if only not in path:
            continue
        root = path.split("/")
        i = max((k for k, n in enumerate(root) if "(Clone)" in n), default=0)
        name = root[i].replace("(Clone)", "")
        f = next((p for p in (os.path.join(eff, q + name, "effect.json") for q in ("", "proj_", "sub_")) if os.path.exists(p)), None)
        nodes = json.load(open(f))["nodes"] if f else []
        nd = [n for n in nodes if n["name"].replace(" ", "_") == root[-1].replace("(Clone)", "") and n.get("system")]
        if i < len(root) - 1:   # (a child named like the prefab itself)
            nd = [n for n in nd if n.get("parent") is not None]
        if not nd or not nd[0]["system"].get("init"):
            none += 1
            continue
        if name in JIT and nd[0]["system"].get("shape"):
            nd[0]["system"]["shape"]["jitter"] = JIT[name].get(nd[0]["name"], 0)
        me = System(nd[0]["system"], seed)
        if dump:
            dump.write(json.dumps({"path": path, "seed": seed, "system": nd[0]["system"], "steps": [
                [[r["m_RandomSeed"], *r["m_Position"]] for r in (decode(b, lf, size) if n and b not in "-!" else [])] for _, n, _, b in steps]}) + "\n")
        worst, at = 0.0, None
        why = ""
        for k, (_, n, _, b) in enumerate(steps):
            if k:
                me.step(1 / 60)
            elif me.s.get("prewarm") and me.s["looping"]:
                me.prewarm()
            real = decode(b, lf, size) if n and b not in "-!" else []
            if len(real) != len(me.parts):
                why, at = f"count {len(real)} / {len(me.parts)}", k
                break
            key = lambda p: p["m_RandomSeed"]
            mine = {p["seed"]: p for p in me.parts}
            for r in real:
                m = mine.get(key(r))
                if m is None:
                    why, at = "particle seed", k
                    break
                d = max(abs(a - b_) for a, b_ in zip(r["m_Position"], m["pos"]))
                if d > worst:
                    worst = d
                if d > 1e-2 and not why:
                    why, at = f"pos off {d:.4f}", k
            if why:
                if show:
                    print("  real", real[:2], "\n  ours", me.parts[:2])
                break
        if why:
            bad += 1
            print(f"{path} seed {seed}: step {at}: {why}")
        else:
            ok += 1
            print(f"{path} seed {seed}: exact, worst {worst:.2e}")
    print(f"exact {ok}, differ {bad}, no data {none}")
