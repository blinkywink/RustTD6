# Too Many Monkeys (first called Army War; the id and the folder keep that name): whole squads instead of single towers, bloons that come as armies, on a map four times larger.
#
# Build (from the repository's folder):
#   python -I tools/modsdk.py build tools/mod_examples/army-war/mod.py --out tools/mod_examples/army-war/mod.json
# mod.json beside this file is that build, ready to copy into the game's Mods folder.
#
# No number of the game's is in here: a squad's price comes from the player's own game data (what its
# members would cost one by one, divided by the size of a crowd).
# (The name players see is given here and nowhere else.)
mod = Mod("army-war", "Too Many Monkeys", api_version=2,
          description="Normal rounds as a zoomed out war. You buy squads, not towers: mixed armies and a city, each placed, "
                      "aimed, upgraded and sold as one. The bloons march in pushes behind a leader, some with a boss, and every map is four "
                      "times larger. Your hero comes along at a soldier's price. Mouse wheel zooms, hold right click to move the view. On while this mod is enabled.")

# On the Mods screen, for finding the balance by playing: each bloon comes as CROWD that pay together what
# the one paid, a squad costs its members' prices divided by the same number, and the map is SCALE times larger.
mod.sections("Bosses", "Boss fights", "Battle", "Balance")
CROWD = mod.setting("crowd", "Bloons for each one", default=10, min=1, max=40,
                    description="A squad's price goes with it: at 5 there are half as many bloons and squads cost twice as much.", section="Balance")
SCALE = mod.setting("map_size", "Map size", default=4, min=1, max=5, description="How many times larger the map is than the monkeys on it.", section="Balance")
# (At 100 a squad costs exactly what its members would. A crowd is worth more to it than that: every shot has
# another bloon behind the first, and the bloons spend longer beside it. The balance run in
# renderer/src/game/army_war_tests.rs, on made-up towers and rounds, came out level with single towers at about 200.)
PRICE = mod.setting("squad_price", "Squad prices (%)", default=200, min=25, max=400, step=25,
                    description="100: what its monkeys would cost one by one, shared out over the crowd. Higher is harder.", section="Balance")
TOP = mod.setting("top_price", "Tier 4 and 5 prices (%)", default=150, min=100, max=1000, step=50,
                  description="On top of the squad prices: at 100 a squad has its officers and leaders for next to nothing.", section="Balance")
SINGLES = mod.setting("single_price", "Single tower prices (%)", default=100, min=25, max=400, step=25,
                      description="The game's own towers stand below the squads in the shop. 100: what they cost in the normal game.", section="Balance")
MONEY = mod.setting("money", "Money (%)", default=300, min=50, max=1000, step=50, description="Wars cost money: what pops, rounds and the start pay, of the normal game's.", section="Balance")
TOUGH = mod.setting("toughness", "Bloon toughness (%)", default=300, min=50, max=2000, step=50, description="The health of ceramics and blimps, of the normal game's. Bosses have their own.", section="Balance")
BLIMPS = mod.setting("blimps", "Blimps for each one", default=3, min=1, max=40,
                     description="Each MOAB-class bloon comes as this many. Fewer are easier to see.", section="Balance")
# (Sight: a monkey's own range is for one that stands by the road. Here the middle one stands behind forty units of comrades,
# so all see half as far again, and nobody less than sixty.)
# (Crosspath 5-4-2: a squad has one kind of monkey at its best, another strong and a third started.)
army = dict(share=CROWD, price=PRICE, top=TOP, sight=62, crosspath=(3, 2, 2, 4))

# Every path is one kind of monkey: it adds one of that kind and raises the kind's tiers, up to the kind's real
# fifth tiers. The others grow only a little with it (`helped`: their first upgrade once another path is at 3).
# Tier states are the game's: "302" is path 1 at 3 and path 3 at 2.
member = Mod.member

def shown(tiers): return "-".join(tiers)

def line(path, tower, base, crowd, officer=None, leaders=(), reach=1.5, officers=2, totals=None):
    """One kind of monkey on `path`: how many there are by that path's tier (`totals`, from `base`, one more a
    tier), of which `officers` are at tier state `officer` from tier 4 and each of `leaders` is one more at its own
    state at tier 5; the rest stand at `crowd`'s first four states."""
    totals = totals or [base + t for t in range(6)]
    off = [0, 0, 0, 0, officers if officer else 0, officers if officer else 0]
    top = [0, 0, 0, 0, 0, len(leaders)]
    rest = [max(0, totals[t] - off[t] - top[t]) for t in range(6)]
    out = [member(tower, [0] * 5 + [1], who, count_by=path, tiers_by=path, reach=reach) for who in leaders]
    if officer: out.append(member(tower, off, officer, count_by=path, tiers_by=path, reach=reach))
    out.append(member(tower, rest, crowd, count_by=path, tiers_by=path, reach=reach, helped=True))
    return out

def told(one, many, totals, crowd, officer, leaders, officers, named, extra):
    """The five upgrades' texts, from the same numbers as the roster."""
    out = []
    for t in range(1, 6):
        more = totals[t] - totals[t - 1]
        says = []
        if more > 0: says.append(f"+{more} {one if more == 1 else many}.")
        state = crowd[min(t, len(crowd) - 1)]
        if t <= 3 and state != crowd[min(t - 1, len(crowd) - 1)]: says.append(f"All {many} to {shown(state)}.")
        if t == 4 and officer: says.append(f"{officers} of them to {shown(officer)}.")
        if t == 5 and leaders: says.append("Led by " + " and ".join(named) + ".")
        if t in extra: says.append(extra[t])
        out.append(" ".join(says))
    return out

def path(number, title, icons, kinds, extra={}, names=None):
    """A squad's path: (its upgrades, its roster). `kinds`: dicts of `line`'s arguments and the words for its texts
    (`one`, `many`, `named`: the leaders' names); the first is the path's own, the others help it."""
    roster, texts = [], [[] for _ in range(5)]
    for k in kinds:
        k = dict(k)
        one, many, named, quiet = k.pop("one"), k.pop("many"), k.pop("named", ()), k.pop("quiet", False)
        totals = k.get("totals") or [k["base"] + t for t in range(6)]
        roster += line(number, **k)
        if quiet: continue
        for t, says in enumerate(told(one, many, totals, k["crowd"], k.get("officer"), k.get("leaders", ()), k.get("officers", 2), named, extra)):
            if says: texts[t].append(says)
        extra = {}
    names = names or [f"More {title}", f"Trained {title}", f"Veteran {title}", f"Elite {title}", f"{title.removesuffix('s')} Masters"]
    return [(names[t], " ".join(texts[t]) or "Nothing new.", icons[t]) for t in range(5)], roster

def squad(key, base, title, description, paths, **more):
    upgrades = tuple(p[0] for p in paths)
    roster = [e for p in paths for e in p[1]]
    # (Leaders first: they stand in the middle.)
    roster.sort(key=lambda e: -max(int(c) for t in e["tiers"] for c in t) if not e.get("helped") else 0)
    return mod.squad(key, base, title=title, description=description, roster=roster, upgrades=upgrades, **{**army, **more})

def kind(tower, one, many, base, crowd, officer, leaders, named, **more):
    return dict(tower=tower, one=one, many=many, base=base, crowd=crowd, officer=officer, leaders=leaders, named=named, **more)

infantry = squad("infantry", "DartMonkey", "Infantry",
    "Darts and boomerangs, ninjas, and super monkeys: one path each. Cheap, quick to place, good at everything small.",
    [path(0, "Darts", ["Sharp Shots", "Razor Sharp Shots", "Crossbow", "Sharp Shooter", "Crossbow Master"], [
         kind("DartMonkey", "dart monkey", "dart monkeys", 4, ["000", "002", "023", "203"], "204", ["205"], ["a Crossbow Master"]),
         kind("BoomerangMonkey", "boomerang monkey", "boomerang monkeys", 3, ["000", "002", "202", "302"], "402", ["502"], ["a Glaive Lord"], totals=[3, 3, 4, 4, 5, 5])]),
     path(1, "Ninjas", ["Ninja Discipline", "Sharp Shurikens", "Double Shot", "Bloonjitsu", "Grandmaster Ninja"], [
         kind("NinjaMonkey", "ninja", "ninjas", 3, ["000", "200", "202", "302"], "402", ["502", "250"], ["a Grandmaster Ninja", "a Grand Saboteur"]),
         dict(tower="MonkeyVillage", one="village", many="villages", base=0, totals=[0, 0, 1, 1, 1, 1], crowd=["000", "000", "000", "220", "230", "240"], reach=2.0, quiet=True)],
         extra={2: "A Monkey Village goes up and lets squads around it attack faster.", 4: "It lets them pop every bloon type.", 5: "Ability: squads around it attack much faster."}),
     path(2, "Supers", ["Laser Blasts", "Plasma Blasts", "Ultravision", "Dark Knight", "Legend of the Night"], [
         kind("SuperMonkey", "Super Monkey", "Super Monkeys", 0, ["000", "001", "002", "203"], None, ["205", "052"], ["a Legend of the Night", "an Anti-Bloon"], totals=[0, 1, 1, 2, 2, 3])])],
    radius=48, category="primary", weight=65)

artillery = squad("artillery", "BombShooter", "Artillery",
    "Bomb shooters, mortars and Dartling gunners: one path each. Slow, but every shell lands in a crowd. They all find their own targets.",
    [path(0, "Bombs", ["Bigger Bombs", "Heavy Bombs", "Really Big Bombs", "Bloon Impact", "Bloon Crush"], [
         kind("BombShooter", "bomb shooter", "bomb shooters", 4, ["000", "002", "202", "203"], "204", ["502", "205"], ["a Bloon Crush", "a Bomb Blitz"])]),
     path(1, "Mortars", ["Bigger Blast", "Bloon Buster", "Shockwave", "The Big One", "The Biggest One"], [
         kind("MortarMonkey", "mortar", "mortars", 3, ["000", "002", "202", "302"], "402", ["502", "052"], ["a Biggest One", "a Pop and Awe"])]),
     path(2, "Dartlings", ["Focused Firing", "Laser Shock", "Laser Cannon", "Plasma Accelerator", "Ray of Doom"], [
         kind("DartlingGunner", "Dartling gunner", "Dartling gunners", 1, ["000", "100", "200", "302"], "402", ["502", "205"], ["a Ray of Doom", "a Bloon Exclusion Zone"]),
         kind("SniperMonkey", "sniper", "snipers", 2, ["000", "002", "102", "202"], None, [], [], totals=[2, 2, 2, 3, 3, 3])])],
    radius=58, category="primary")

air_force = squad("air-force", "MonkeyAce", "Air Force",
    "Aces, helicopters and bombers: one path each. The planes fly over everything, so where the airfield is hardly matters to them.",
    [path(0, "Aces", ["Rapid Fire", "Lots More Darts", "Fighter Plane", "Operation: Dart Storm", "Sky Shredder"], [
         kind("MonkeyAce", "ace", "aces", 2, ["000", "100", "200", "302"], "402", ["502", "205"], ["a Sky Shredder", "a Flying Fortress"])]),
     path(1, "Helis", ["Quad Darts", "Pursuit", "Razor Rotors", "Apache Dartship", "Apache Prime"], [
         kind("HeliPilot", "helicopter", "helicopters", 1, ["000", "100", "200", "320"], "420", ["520", "205"], ["an Apache Prime", "a Comanche Commander"], officers=1),
         kind("Skywarden", "skywarden", "skywardens", 2, ["000", "002", "102", "202"], None, [], [], totals=[2, 2, 3, 3, 3, 3])]),
     path(2, "Bombers", ["Exploding Pineapple", "Spy Plane", "Bomber Ace", "Ground Zero", "Tsar Bomba"], [
         kind("MonkeyAce", "bomber", "bombers", 0, ["000", "010", "020", "032"], "042", ["052"], ["a Tsar Bomba"], totals=[0, 1, 2, 3, 4, 5], officers=1)])],
    radius=62, category="military")

navy = squad("navy", "MonkeySub", "Navy",
    "Buccaneers, subs and mermonkeys: one path each. Strong for the money, but only on water.",
    [path(0, "Ships", ["Buccaneer-Faster Shooting", "Buccaneer-Double Shot", "Buccaneer-Destroyer", "Buccaneer-Aircraft Carrier", "Buccaneer-Carrier Flagship"], [
         kind("MonkeyBuccaneer", "buccaneer", "buccaneers", 2, ["000", "002", "202", "302"], "402", ["502", "250"], ["a Carrier Flagship", "a Pirate Lord"], officers=1)]),
     path(1, "Subs", ["Twin Guns", "Airburst Darts", "Triple Guns", "Armor Piercing Darts", "Sub Commander"], [
         kind("MonkeySub", "sub", "subs", 3, ["000", "002", "202", "203"], "204", ["205", "052"], ["a Sub Commander", "a Pre-Emptive Strike"])]),
     path(2, "Mermonkeys", ["Trident Efficiency", "Trident Swiftness", "Abyss Dweller", "Abyssal Warrior", "Lord of the Abyss"], [
         kind("Mermonkey", "mermonkey", "mermonkeys", 2, ["000", "100", "200", "302"], "402", ["502", "205"], ["a Lord of the Abyss", "a Popseidon"])])],
    radius=48, category="military")

mages = squad("mages", "WizardMonkey", "Mages",
    "Wizards, druids and ice monkeys: one path each. Dear, but they pop what darts can't, and the ice slows everything down.",
    [path(0, "Wizards", ["Guided Magic", "Arcane Blast", "Arcane Mastery", "Arcane Spike", "Archmage"], [
         kind("WizardMonkey", "wizard", "wizards", 3, ["000", "002", "202", "302"], "402", ["502", "052"], ["an Archmage", "a Wizard Lord Phoenix"])]),
     path(1, "Druids", ["Hard Thorns", "Heart of Thunder", "Druid of the Storm", "Ball Lightning", "Superstorm"], [
         kind("Druid", "druid", "druids", 3, ["000", "200", "202", "302"], "402", ["502", "205"], ["a Superstorm", "an Avatar of Wrath"]),
         kind("Alchemist", "alchemist", "alchemists", 2, ["000", "100", "200", "320"], None, [], [], totals=[2, 2, 2, 3, 3, 3])]),
     path(2, "Ice", ["Permafrost", "Metal Freeze", "Ice Shards", "Embrittlement", "Super Brittle"], [
         kind("IceMonkey", "ice monkey", "ice monkeys", 2, ["000", "001", "002", "023"], "204", ["052", "205"], ["an Absolute Zero", "an Icicle Impale"]),
         kind("GlueGunner", "glue gunner", "glue gunners", 1, ["000", "001", "002", "023"], None, [], [], totals=[1, 1, 2, 2, 3, 3])])],
    radius=48, category="magic", weight=70)

city = squad("city", "BananaFarm", "City",
    "Banana farms, engineers and spike factories: one path each. The town the war is about: it pays, and it holds its own.",
    [path(0, "Farms", ["Increased Production", "Greater Production", "Banana Plantation", "Banana Research Facility", "Banana Central"], [
         kind("BananaFarm", "banana farm", "banana farms", 2, ["000", "002", "202", "203"], "204", ["502", "205"], ["a Banana Central", "a Monkey Wall Street"], officers=1)]),
     path(1, "Engineers", ["Sentry Gun", "Faster Engineering", "Sprockets", "Sentry Expert", "Sentry Paragon"], [
         kind("EngineerMonkey", "engineer", "engineers", 2, ["000", "100", "200", "302"], "402", ["520", "205"], ["a Sentry Champion", "an XXXL Trap"])]),
     path(2, "Spikes", ["Bigger Stacks", "White Hot Spikes", "Spiked Balls", "Spiked Mines", "Super Mines"], [
         kind("SpikeFactory", "spike factory", "spike factories", 1, ["000", "002", "202", "302"], "402", ["502", "250"], ["a Super Mines", "a Carpet of Spikes"], officers=1),
         kind("TackShooter", "tack shooter", "tack shooters", 2, ["000", "001", "102", "203"], None, [], [], totals=[2, 2, 3, 3, 3, 3])])],
    radius=62, category="support", weight=35)

outlaws = squad("outlaws", "Desperado", "Outlaws",
    "Bloonscrappers, desperados and beast handlers: one path each. The handlers put their beasts together by themselves.",
    [path(0, "Scrappers", ["Suckier", "Heavy Duty Suction", "Xenofitted Bloonchipper", "Super Warp Funnel", "Omni-scrapper"], [
         kind("Bloonscrapper", "Bloonscrapper", "Bloonscrappers", 1, ["000", "100", "200", "302"], "402", ["502", "250"], ["an Omni-scrapper", "a Molten Maw"], totals=[1, 1, 2, 2, 3, 3], officers=1)]),
     path(1, "Desperados", ["Quickdraw", "Standoff", "Big Iron", "Twin Sixes", "The Blazing Sun"], [
         kind("Desperado", "desperado", "desperados", 3, ["000", "200", "202", "302"], "402", ["502", "205"], ["a Blazing Sun", "a Desert Phantom"])]),
     path(2, "Beasts", ["Gyrfalcon", "Horned Owl", "Golden Eagle", "Giant Condor", "Pouakai"], [
         kind("BeastHandler", "beast handler", "beast handlers", 2, ["001", "002", "003", "003"], "004", ["005", "050"], ["a Pouakai", "a Giganotosaurus"])])],
    radius=52, category="military", weight=42)

# A lucky dip: who comes is drawn from every tower that stands on land (Game::squad_look), anew each time one is
# placed. It costs what its counts would. (No ships and no water monkeys: it stands on land.)
def bigger_dip(names, icons): return [(n, "+ 2 random monkeys.", i) for n, i in zip(names, icons)]
STRONGER, SPECIAL = 1, 2
some, more, few = [2, 2, 3, 3, 4, 4], [2, 3, 3, 4, 4, 5], [1, 1, 1, 1, 1, 1]
def crowd_of(tower, count, tiers): return member(tower, count, tiers, count_by=0, tiers_by=STRONGER, reach=1.5)
def officer(tower, tiers): return member(tower, [0, 0, 0, 0, 1], tiers, count_by=STRONGER, tiers_by=STRONGER, reach=1.5)
def leader(tower, tiers): return member(tower, [0, 0, 0, 0, 0, 1], tiers, count_by=STRONGER, tiers_by=STRONGER, reach=1.5)
def big(tower, tier): return member(tower, [0] * tier + [1], ["000", "030", "030", "030", "032"], count_by=SPECIAL, tiers_by=SPECIAL, reach=1.5)
usual = ["000", "002", "202", "302"]
lucky_roster = [
    big("SuperMonkey", 1), big("WizardMonkey", 2), big("BombShooter", 3), big("Druid", 4), big("NinjaMonkey", 5),
    leader("DartMonkey", "205"), leader("WizardMonkey", "502"),
    officer("DartMonkey", "204"), officer("WizardMonkey", "402"), officer("BombShooter", "204"),
    crowd_of("DartMonkey", more, ["000", "002", "022", "023"]), crowd_of("NinjaMonkey", more, ["000", "200", "202", "302"]),
    crowd_of("BombShooter", some, ["000", "002", "202", "203"]), crowd_of("WizardMonkey", some, usual),
    crowd_of("SniperMonkey", few, usual), crowd_of("Alchemist", few, ["000", "200", "220", "320"]),
    crowd_of("Druid", few, ["000", "200", "202", "203"]), crowd_of("IceMonkey", few, usual),
] + [crowd_of(t, [0], tiers) for t, tiers in [
    ("BoomerangMonkey", usual), ("TackShooter", usual), ("GlueGunner", usual), ("Desperado", usual), ("MonkeyAce", usual),
    ("HeliPilot", ["000", "100", "200", "302"]), ("MortarMonkey", usual), ("DartlingGunner", ["000", "100", "200", "302"]),
    ("SuperMonkey", ["000", "001", "002", "002"]), ("Skywarden", usual), ("BananaFarm", usual), ("SpikeFactory", usual),
    ("MonkeyVillage", ["000", "100", "200", "220"]), ("EngineerMonkey", usual), ("BeastHandler", ["001", "002", "003", "003"]),
    ("Bloonscrapper", ["000", "100", "200", "302"])]]
lucky = mod.squad("lucky-dip", "NinjaMonkey", title="Lucky Dip", radius=60, **army, category="magic", dip=True,
    description="Fourteen monkeys picked at random from the whole shop, different every time.",
    roster=lucky_roster,
    upgrades=(
        bigger_dip(["Another handful", "Two handfuls", "A sackful", "A cartload", "Whoever was near"],
               ["Sharp Shots", "Razor Sharp Shots", "Spike-o-pult", "Juggernaut", "Ultra-Juggernaut"]),
        [("Trained", "Everyone gets the first two upgrades of a side path.", "Enhanced Eyesight"),
         ("Drilled", "Everyone gets two upgrades of another path.", "Very Quick Shots"),
         ("Veterans", "Everyone is at tier 3.", "Crossbow"),
         ("Officers", "+ 3 random tier 4 monkeys.", "Sharp Shooter"),
         ("Leaders", "+ 2 random tier 5 monkeys.", "Crossbow Master")],
        [("A big one", "+ 1 random strong monkey.", "Laser Blasts"),
         ("Two big ones", "+ 1 random strong monkey.", "Plasma Blasts"),
         ("Three big ones", "+ 1 random strong monkey.", "Ultravision"),
         ("Four big ones", "+ 1 random strong monkey, and all of them get better.", "Super Monkey Fan Club"),
         ("Five big ones", "+ 1 random strong monkey.", "Plasma Monkey Fan Club")],
    ))

# The hero comes too, alone, so it and its levels cost what a squad's member would: small change for one
# body that pops like one, with abilities and buffs that help the squads around it.
mod.shop_only([infantry, artillery, air_force, navy, mages, city, outlaws, lucky], hero_share=CROWD, hero_price=PRICE, singles=SINGLES)
# Rounds come as an army does: platoons with a pause between them, each behind a bloon from ten rounds later, and every
# twenty rounds a boss at the head. (Its health and speed are times the game's own and a MOAB's.)
# Each boss that leads a round has its own switch, on from the start: a new one in the list below gets its own too.
BOSSES = [(20, "Bloonarius1", 0.08), (40, "Lych1", 0.5), (50, "Dreadbloon1", 0.5), (60, "Vortex2", 4.0), (80, "Blastapopoulos3", 1.0), (90, "Diamondback2", 0.5), (100, "Phayze4", 1.0), (120, "Bloonarius5", 1.0)]
boss_on = {f: mod.switch("boss_" + f.lower(), f, section="Bosses") for f in dict.fromkeys(b.rstrip("0123456789") for _, b, _ in BOSSES)}
def boss(round, bloon, health, speed=0.25): return dict(round=round, bloon=bloon, health=health, speed=speed, on=boss_on[bloon.rstrip("0123456789")])
BOSS_HEALTH = mod.setting("boss_health", "Boss health (%)", default=100, min=50, max=200, step=10, section="Boss fights")
BOSSFX = mod.setting("boss_screens", "Big boss effects", default=0, min=0, max=1, switch=True, section="Boss fights",
                     description="Fog, storms and screen layers that cover the whole map when a boss is out.")
AMOUNT = mod.setting("amount", "Number of bloons (%)", default=100, min=50, max=150, step=10, section="Battle",
                     description="That many more or fewer come. They pay the same together.")
WANDER = mod.setting("wander", "Small bloons wander", default=1, min=0, max=2, names=["Off", "Normal", "A lot"], section="Battle")
SHORTCUTS = mod.switch("shortcuts", "Shortcuts", section="Battle", description="Some small bloons cut across a bend.")
CALM = mod.setting("calm", "Pause before a big round", default=1, min=0, max=2, names=["None", "Normal", "Long"], section="Battle")
# (The road is four times longer, so they march faster.)
# (Fewer blimps than small bloons, well apart, on three straight ways of their own: a fleet to look at, not a heap.)
mod.crowd(CROWD, moab_count=BLIMPS, gap=0.03, moab_gap=0.6, speed=2.0, boss_size=2.2, health=TOUGH, cash=MONEY, endless=True, amount=AMOUNT, calm=CALM,
          push={"platoons": 4, "size": 30, "from": 8, "ahead": 10, "health": BOSS_HEALTH, "bosses": [boss(*b) for b in BOSSES]})
mod.world(SCALE, lanes=7, gap=6, strays=7, weave=11, boss_screens=BOSSFX, wander=WANDER, shortcuts=SHORTCUTS)
# (A squad is no single tower to fuse, and the survivors map has its own crowd and size.)
mod.conflict_with("fusion")
mod.conflict_with("monkey-squad")
