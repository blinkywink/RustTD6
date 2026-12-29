# Army War: whole squads instead of single towers, bloons that come as armies, on a map four times larger.
#
# Build (from the repository's folder):
#   python -I tools/modsdk.py build tools/mod_examples/army-war/mod.py --out tools/mod_examples/army-war/mod.json
# mod.json beside this file is that build, ready to copy into the game's Mods folder.
#
# No number of the game's is in here: a squad's price comes from the player's own game data (what its
# members would cost one by one, divided by the size of a crowd).
mod = Mod("army-war", "Army War", api_version=2,
          description="Normal rounds as a zoomed out war. You buy squads, not towers: mixed armies and a city, each placed, "
                      "aimed, upgraded and sold as one. The bloons march in pushes behind a leader, some with a boss, and every map is four "
                      "times larger. Your hero comes along at a soldier's price. Mouse wheel zooms, hold right click to move the view. On while this mod is enabled.")

# On the Mods screen, for finding the balance by playing: each bloon comes as CROWD that pay together what
# the one paid, a squad costs its members' prices divided by the same number, and the map is SCALE times larger.
CROWD = mod.setting("crowd", "Bloons for each one", default=10, min=1, max=40,
                    description="A squad's price goes with it: at 5 there are half as many bloons and squads cost twice as much.")
SCALE = mod.setting("map_size", "Map size", default=4, min=1, max=5, description="How many times larger the map is than the monkeys on it.")
# (At 100 a squad costs exactly what its members would. A crowd is worth more to it than that: every shot has
# another bloon behind the first, and the bloons spend longer beside it. The balance run in
# renderer/src/game/army_war_tests.rs, on made-up towers and rounds, came out level with single towers at about 200.)
PRICE = mod.setting("squad_price", "Squad prices (%)", default=200, min=25, max=400, step=25,
                    description="100: what its monkeys would cost one by one, shared out over the crowd. Higher is harder.")
TOP = mod.setting("top_price", "Tier 4 and 5 prices (%)", default=150, min=100, max=1000, step=50,
                  description="On top of the squad prices: at 100 a squad has its officers and leaders for next to nothing.")
SINGLES = mod.setting("single_price", "Single tower prices (%)", default=100, min=25, max=400, step=25,
                      description="The game's own towers stand below the squads in the shop. 100: what they cost in the normal game.")
MONEY = mod.setting("money", "Money (%)", default=300, min=50, max=1000, step=50, description="Wars cost money: what pops, rounds and the start pay, of the normal game's.")
TOUGH = mod.setting("toughness", "Bloon toughness (%)", default=300, min=50, max=2000, step=50, description="The health of ceramics and blimps, of the normal game's. Bosses have their own.")
BLIMPS = mod.setting("blimps", "Blimps for each one", default=3, min=1, max=40,
                     description="Each MOAB-class bloon comes as this many. Fewer are easier to see.")
# (Sight: a monkey's own range is for one that stands by the road. Here the middle one stands behind forty units of comrades,
# so all see half as far again, and nobody less than sixty.)
# (Crosspath 5-4-2: every squad ends up as another mix.)
army = dict(share=CROWD, price=PRICE, top=TOP, sight=62, crosspath=(3, 2, 2, 4))

# Paths: 0 Bigger (how many), 1 Stronger (everyone's tiers; past tier 3 only a few officers and one leader),
# 2 Special (one big thing a squad). Tier states are the game's: "302" is path 1 at 3 and path 3 at 2.
BIGGER, STRONGER, SPECIAL = 0, 1, 2
member = Mod.member
def crowd_of(tower, count, tiers, **more): return member(tower, count, tiers, count_by=BIGGER, tiers_by=STRONGER, **more)
def officers(tower, count, tiers, **more):
    """`count` at Stronger 4 and the same at 5."""
    return member(tower, [0, 0, 0, 0, count], tiers, count_by=STRONGER, tiers_by=STRONGER, **more)
def leader(tower, tiers, **more): return member(tower, [0, 0, 0, 0, 0, 1], tiers, count_by=STRONGER, tiers_by=STRONGER, **more)
def special(tower, count, tiers, **more): return member(tower, count, tiers, count_by=SPECIAL, tiers_by=SPECIAL, **more)

KIND = {"DartMonkey": "dart monkey", "BoomerangMonkey": "boomerang monkey", "NinjaMonkey": "ninja", "BombShooter": "bomb shooter",
        "MortarMonkey": "mortar", "SniperMonkey": "sniper", "MonkeyAce": "ace", "HeliPilot": "helicopter", "Skywarden": "skywarden",
        "MonkeySub": "sub", "MonkeyBuccaneer": "buccaneer", "Mermonkey": "mermonkey", "WizardMonkey": "wizard", "Druid": "druid",
        "Alchemist": "alchemist", "IceMonkey": "ice monkey", "BananaFarm": "banana farm", "EngineerMonkey": "engineer", "SpikeFactory": "spike factory"}
def bigger(roster, names, icons, extra={}):
    """The Bigger path: each line says who comes (`extra`: what to say as well, by tier)."""
    path = []
    for tier, (name, icon) in enumerate(zip(names, icons), 1):
        new = [f"{n} {KIND[e['tower']]}{'s' if n > 1 else ''}" for e in reversed(roster) if e.get("count_by", 0) == BIGGER and e["tower"] in KIND
               for n in [e["count"][tier] - e["count"][tier - 1]] if n]
        says = [extra[tier]] if tier in extra else []
        path.append((name, " ".join(says + (["+ " + ", ".join(new) + "."] if new else [])), icon))
    return path

infantry_roster = [
    # (The village's reach is doubled: squads stand further apart than single towers.)
    member("MonkeyVillage", [0, 0, 1, 1, 1, 1], ["000", "000", "000", "220", "230", "240"], count_by=BIGGER, tiers_by=BIGGER, reach=2.0),
    special("DartMonkey", [0, 0, 0, 0, 1], ["000", "000", "000", "000", "040", "050"], reach=1.5),
    special("SuperMonkey", [0, 1, 2], ["000", "000", "000", "002"], reach=1.5),
    leader("DartMonkey", "205", reach=1.5), leader("BoomerangMonkey", "502", reach=1.5),
    officers("BoomerangMonkey", 1, "402", reach=1.5), officers("DartMonkey", 1, "204", reach=1.5),
    crowd_of("NinjaMonkey", [3, 4, 4, 4, 5, 5], ["000", "200", "202", "302"], reach=1.5),
    crowd_of("BoomerangMonkey", [3, 4, 4, 4, 5, 5], ["000", "002", "202", "302"], reach=1.5),
    crowd_of("DartMonkey", [6, 7, 7, 8, 8, 9], ["000", "002", "022", "023"], reach=1.5),
]
infantry = mod.squad("infantry", "DartMonkey", title="Infantry", radius=48, **army, category="primary",
    description="Dart, boomerang and ninja monkeys. Cheap, quick to place, good at everything small. Grows into a camp with a village.",
    roster=infantry_roster,
    upgrades=(
        bigger(infantry_roster, ["More troops", "Village", "Jungle drums", "Headquarters", "Call to arms"],
               ["Sharp Shots", "Bigger Radius", "Jungle Drums", "Monkey Intelligence Bureau", "Call to Arms"],
               {2: "A Monkey Village goes up in the middle.", 3: "The village makes squads around it attack faster and see camo.",
                4: "The village lets squads around it pop every bloon type.", 5: "Ability: squads around it attack much faster."}),
        [("Better eyes", "More range. Darts see camo, boomerangs pop lead.", "Enhanced Eyesight"),
         ("Faster hands", "Darts and boomerangs attack faster, ninja stars seek.", "Very Quick Shots"),
         ("New weapons", "Crossbows, glaives and double shots for everyone.", "Crossbow"),
         ("Officers", "+ 1 Sharp Shooter, 1 M.O.A.R Glaives.", "Sharp Shooter"),
         ("Leaders", "+ 1 Crossbow Master, 1 Glaive Lord.", "Crossbow Master")],
        [("Super Monkey", "+ 1 Super Monkey.", "Laser Blasts"),
         ("Second Super Monkey", "+ 1 Super Monkey.", "Plasma Blasts"),
         ("Super vision", "The Super Monkeys see further and see camo.", "Ultravision"),
         ("Fan club", "Ability: dart monkeys turn super for a while.", "Super Monkey Fan Club"),
         ("Plasma fan club", "Ability: more of them, and with plasma.", "Plasma Monkey Fan Club")],
    ))

artillery_roster = [
    special("MortarMonkey", [0, 0, 0, 0, 1], ["000", "000", "000", "000", "042", "052"], reach=1.5),
    special("BombShooter", [0, 1, 2, 3], ["000", "030", "030", "032"], reach=1.5),
    leader("BombShooter", "205", reach=1.5), leader("MortarMonkey", "502", reach=1.5),
    officers("MortarMonkey", 1, "402", reach=1.5), officers("BombShooter", 1, "204", reach=1.5),
    crowd_of("SniperMonkey", [2, 2, 3, 3, 4, 5], ["000", "002", "202", "302"], reach=1.5),
    crowd_of("BombShooter", [4, 5, 5, 6, 7, 8], ["000", "002", "202", "203"], reach=1.5),
    crowd_of("MortarMonkey", [2, 2, 3, 3, 3, 3], ["000", "002", "202", "302"], reach=1.5),
]
artillery = mod.squad("artillery", "BombShooter", title="Artillery", radius=48, **army, category="primary",
    description="Bomb shooters, mortars and snipers. Slow, but every shell lands in a crowd. Mortars find their own targets, snipers reach the whole map.",
    roster=artillery_roster,
    upgrades=(
        bigger(artillery_roster, ["Another gun", "Second battery", "Third battery", "Big battery", "Every gun we have"],
               ["Bigger Bombs", "Heavy Bombs", "Really Big Bombs", "Bloon Impact", "Bloon Crush"]),
        [("Fast and burning", "Snipers fire faster, bombs throw frags, mortars burn.", "Frag Bombs"),
         ("Heavy shells", "Bigger blasts, and every shot hits harder.", "Heavy Bombs"),
         ("Cluster bombs", "Bombs split, mortars stun, snipers hit even harder.", "Cluster Bombs"),
         ("Officers", "+ 1 Recursive Cluster, 1 The Big One.", "Recursive Cluster"),
         ("Leaders", "+ 1 Bomb Blitz, 1 The Biggest One.", "Bomb Blitz")],
        [("MOAB gun", "+ 1 MOAB Mauler, made for blimps.", "MOAB Mauler"),
         ("Second MOAB gun", "+ 1 MOAB Mauler.", "MOAB Mauler"),
         ("Third MOAB gun", "+ 1 MOAB Mauler, and all three throw frags.", "Frag Bombs"),
         ("Artillery battery", "+ 1 mortar that never pauses. Ability: it fires even faster.", "Artillery Battery"),
         ("Pop and awe", "Ability: that mortar hits every bloon on the map.", "Pop and Awe")],
    ))

air_force_roster = [
    special("MonkeyAce", [0, 0, 0, 0, 1], ["000", "000", "000", "000", "042", "052"], reach=1.5),
    special("MonkeyAce", [0, 1, 1, 2], ["000", "030", "032"], reach=1.5),
    leader("MonkeyAce", "205", reach=1.5), leader("HeliPilot", "520", reach=1.5),
    officers("HeliPilot", 1, "420", reach=1.5),
    crowd_of("Skywarden", [2, 2, 3, 3, 4, 4], ["000", "002", "202", "203"], reach=1.5),
    crowd_of("MonkeyAce", [2, 3, 3, 4, 4, 5], ["000", "002", "202", "203"], reach=1.5),
    crowd_of("HeliPilot", [1, 1, 2, 2, 3, 3], ["000", "020", "220", "320"], reach=1.5),
]
air_force = mod.squad("air-force", "MonkeyAce", title="Air Force", **army, category="military", radius=62,
    description="Aces, helicopters and skywardens. The planes fly over everything, so where the airfield is hardly matters to them.",
    roster=air_force_roster,
    upgrades=(
        bigger(air_force_roster, ["Wingman", "Squadron", "Second wingman", "Air fleet", "Black sky"],
               ["Rapid Fire", "Lots More Darts", "Fighter Plane", "Operation: Dart Storm", "Sky Shredder"]),
        [("Better planes", "Sharper darts, and helicopters that see camo.", "Sharper Darts"),
         ("More darts", "Aces and helicopters shoot more darts.", "Lots More Darts"),
         ("Never miss", "Ace darts seek bloons, helicopters cut with their rotors.", "Neva-Miss Targeting"),
         ("Officer", "+ 1 Apache Dartship.", "Apache Dartship"),
         ("Leaders", "+ 1 Flying Fortress, 1 Apache Prime.", "Flying Fortress")],
        [("Bomber", "+ 1 Bomber Ace.", "Bomber Ace"),
         ("Better bomber", "The bomber's darts are sharper, and it flies in the middle.", "Centered Path"),
         ("Second bomber", "+ 1 Bomber Ace.", "Bomber Ace"),
         ("Ground zero", "+ 1 bomber. Ability: one very large bomb.", "Ground Zero"),
         ("Tsar bomba", "Ability: its bomb is much larger.", "Tsar Bomba")],
    ))

navy_roster = [
    special("MonkeySub", [0, 0, 0, 0, 1], ["000", "000", "000", "000", "042", "052"], reach=1.5),
    special("MonkeySub", [0, 1, 2, 3], ["000", "030", "030", "032"], reach=1.5),
    leader("MonkeySub", "205", reach=1.5), leader("MonkeyBuccaneer", "502", reach=1.5),
    officers("MonkeyBuccaneer", 1, "402", reach=1.5), officers("MonkeySub", 1, "204", reach=1.5),
    crowd_of("Mermonkey", [2, 3, 3, 3, 4, 4], ["000", "002", "202", "302"], reach=1.5),
    crowd_of("MonkeyBuccaneer", [2, 2, 2, 3, 3, 4], ["000", "002", "202", "302"], reach=1.5),
    crowd_of("MonkeySub", [3, 4, 5, 6, 6, 7], ["000", "002", "202", "203"], reach=1.5),
]
navy = mod.squad("navy", "MonkeySub", title="Navy", **army, category="military", radius=48,
    description="Subs, buccaneers and mermonkeys. Strong for the money, but only on water.",
    roster=navy_roster,
    upgrades=(
        bigger(navy_roster, ["Patrol", "Another sub", "Flotilla", "Another mermonkey", "Armada"],
               ["Buccaneer-Faster Shooting", "Twin Guns", "Buccaneer-Destroyer", "Triple Guns", "Buccaneer-Carrier Flagship"]),
        [("Lookouts", "Ships see further and see camo, subs fire faster.", "Buccaneer-Crow's Nest"),
         ("Faster guns", "Ships shoot faster, tridents are sharper, subs see further.", "Buccaneer-Double Shot"),
         ("Destroyers", "Destroyers, triple guns and abyss dwellers for everyone.", "Buccaneer-Destroyer"),
         ("Officers", "+ 1 Armor Piercing sub, 1 Aircraft Carrier.", "Armor Piercing Darts"),
         ("Leaders", "+ 1 Sub Commander, 1 Carrier Flagship.", "Sub Commander")],
        [("Missile sub", "+ 1 Ballistic Missile sub.", "Ballistic Missile"),
         ("Second missile sub", "+ 1 Ballistic Missile sub.", "Ballistic Missile"),
         ("Third missile sub", "+ 1 Ballistic Missile sub, and all three fire faster.", "Airburst Darts"),
         ("First strike", "+ 1 sub. Ability: a missile that breaks the strongest blimp.", "First Strike Capability"),
         ("Pre-emptive strike", "It also hits every blimp as it comes in.", "Pre-emptive Strike")],
    ))

mages_roster = [
    special("IceMonkey", [0, 0, 0, 0, 1], ["000", "000", "000", "000", "042", "052"], reach=1.5),
    special("WizardMonkey", [0, 1, 2, 3], ["000", "030", "030", "032"], reach=1.5),
    leader("WizardMonkey", "502", reach=1.5), leader("Druid", "205", reach=1.5),
    officers("Druid", 1, "204", reach=1.5), officers("WizardMonkey", 1, "402", reach=1.5),
    crowd_of("IceMonkey", [1, 1, 1, 1, 2, 2], ["000", "002", "202", "302"], reach=1.5),
    crowd_of("Alchemist", [2, 2, 3, 3, 3, 4], ["000", "200", "220", "320"], reach=1.5),
    crowd_of("Druid", [3, 4, 4, 5, 5, 6], ["000", "200", "202", "203"], reach=1.5),
    crowd_of("WizardMonkey", [4, 5, 5, 6, 7, 7], ["000", "002", "202", "302"], reach=1.5),
]
mages = mod.squad("mages", "WizardMonkey", title="Mages", radius=48, **army, category="magic",
    description="Wizards, druids, alchemists and an ice monkey. Dear, but they pop what darts can't, and the alchemists' brews help their neighbours.",
    roster=mages_roster,
    upgrades=(
        bigger(mages_roster, ["Apprentices", "Another alchemist", "Academy", "Conclave", "Every mage there is"],
               ["Guided Magic", "Acidic Mixture Dip", "Arcane Mastery", "Arcane Spike", "Archmage"]),
        [("Second sight", "Wizards see camo, druids throw lightning.", "Monkey Sense"),
         ("Stronger magic", "Wizards, druids and acid all hit harder.", "Arcane Blast"),
         ("Mastery", "Brews that boost squads, ice shards, wrath and arcane mastery.", "Arcane Mastery"),
         ("Officers", "+ 1 Arcane Spike wizard, 1 Poplust druid.", "Arcane Spike"),
         ("Leaders", "+ 1 Archmage, 1 Avatar of Wrath.", "Archmage")],
        [("Dragon", "+ 1 Dragon's Breath wizard.", "Dragon's Breath"),
         ("Second dragon", "+ 1 Dragon's Breath wizard.", "Dragon's Breath"),
         ("Third dragon", "+ 1 Dragon's Breath wizard, and all three see camo.", "Monkey Sense"),
         ("Snowstorm", "+ 1 ice monkey. Ability: it freezes the whole map.", "Snowstorm"),
         ("Absolute zero", "Ability: it freezes for longer.", "Absolute Zero")],
    ))

city_roster = [
    special("SpikeFactory", [0, 1, 1, 2, 1, 1], ["000", "200", "202", "302", "240", "250"], reach=1.5),
    leader("BananaFarm", "205", reach=1.5), leader("EngineerMonkey", "502", reach=1.5),
    officers("EngineerMonkey", 1, "402", reach=1.5), officers("BananaFarm", 1, "204", reach=1.5),
    crowd_of("SpikeFactory", [1, 1, 1, 2, 2, 2], ["000", "002", "202", "302"], reach=1.5),
    crowd_of("EngineerMonkey", [2, 2, 3, 3, 4, 5], ["000", "200", "202", "302"], reach=1.5),
    crowd_of("BananaFarm", [2, 3, 3, 4, 4, 5], ["000", "002", "202", "203"], reach=1.5),
]
city = mod.squad("city", "BananaFarm", title="City", radius=54, **army, category="support",
    description="Banana farms, engineers and spike factories: the town the war is about. It pays, and it holds its own.",
    roster=city_roster,
    upgrades=(
        bigger(city_roster, ["Farmland", "Another engineer", "Village green", "Workshop", "Banana republic"],
               ["Increased Production", "Oversize Nails", "Banana Plantation", "Sprockets", "Banana Central"]),
        [("Sentries", "Engineers build sentry guns, bananas are easier to collect.", "Sentry Gun"),
         ("Good harvest", "More bananas, bigger spikes and nails.", "Greater Production"),
         ("Markets", "Farms pay by themselves, engineers work faster.", "Marketplace"),
         ("Officers", "+ 1 Central Market, 1 Sentry Expert.", "Central Market"),
         ("Leaders", "+ 1 Monkey Wall Street, 1 Sentry Champion.", "Monkey Wall Street")],
        [("City guard", "+ 1 spike factory with white hot spikes.", "White Hot Spikes"),
         ("Longer reach", "It covers more road.", "Long Reach"),
         ("City walls", "+ 1 spike factory, both with spiked balls.", "Spiked Balls"),
         ("Spike storm", "One of them learns an ability: spikes all over the road.", "Spike Storm"),
         ("Carpet of spikes", "The storm comes by itself, again and again.", "Carpet of Spikes")],
    ))

# A lucky dip: who comes is drawn from the other land squads' monkeys (Game::squad_look), anew each time one is
# placed. It costs what one of each would. (No ships: it stands on land.)
def bigger_dip(names, icons): return [(n, "+ 2 random monkeys.", i) for n, i in zip(names, icons)]
some, more, few = [2, 2, 3, 3, 4, 4], [2, 3, 3, 4, 4, 5], [1, 1, 1, 1, 1, 1]
def big(tower, tier): return special(tower, [0] * tier + [1], ["000", "030", "030", "030", "032"], reach=1.5)
lucky_roster = [
    big("SuperMonkey", 1), big("WizardMonkey", 2), big("BombShooter", 3), big("Druid", 4), big("NinjaMonkey", 5),
    leader("DartMonkey", "205", reach=1.5), leader("WizardMonkey", "502", reach=1.5),
    officers("DartMonkey", 1, "204", reach=1.5), officers("WizardMonkey", 1, "402", reach=1.5), officers("BombShooter", 1, "204", reach=1.5),
    crowd_of("SniperMonkey", few, ["000", "002", "202", "302"], reach=1.5), crowd_of("Alchemist", few, ["000", "200", "220", "320"], reach=1.5),
    crowd_of("Druid", few, ["000", "200", "202", "203"], reach=1.5), crowd_of("TackShooter", few, ["000", "002", "202", "302"], reach=1.5),
    crowd_of("IceMonkey", few, ["000", "002", "202", "302"], reach=1.5), crowd_of("BoomerangMonkey", few, ["000", "002", "202", "302"], reach=1.5),
    crowd_of("BombShooter", some, ["000", "002", "202", "203"], reach=1.5), crowd_of("WizardMonkey", some, ["000", "002", "202", "302"], reach=1.5),
    crowd_of("NinjaMonkey", more, ["000", "200", "202", "302"], reach=1.5), crowd_of("DartMonkey", more, ["000", "002", "022", "023"], reach=1.5),
]
lucky = mod.squad("lucky-dip", "NinjaMonkey", title="Lucky Dip", radius=48, **army, category="magic", dip=True,
    description="Fourteen monkeys picked at random, different every time.",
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
mod.shop_only([infantry, artillery, air_force, navy, mages, city, lucky], hero_share=CROWD, hero_price=PRICE, singles=SINGLES)
# Rounds come as an army does: platoons with a pause between them, each behind a bloon from ten rounds later, and every
# twenty rounds a boss at the head. (Its health and speed are times the game's own and a MOAB's.)
def boss(round, bloon, health, speed): return dict(round=round, bloon=bloon, health=health, speed=speed)
# (The road is four times longer, so they march faster.)
# (Fewer blimps than small bloons, well apart, on three straight ways of their own: a fleet to look at, not a heap.)
mod.crowd(CROWD, moab_count=BLIMPS, gap=0.03, moab_gap=0.6, speed=2.0, boss_size=2.2, health=TOUGH, cash=MONEY, endless=True, push={"platoons": 4, "size": 30, "from": 8, "ahead": 10, "bosses": [
    boss(20, "Bloonarius1", 0.08, 0.25), boss(40, "Lych1", 1.5, 0.25), boss(60, "Vortex2", 4.0, 0.25),
    boss(80, "Blastapopoulos3", 1.0, 0.25), boss(100, "Phayze4", 1.0, 0.25), boss(120, "Bloonarius5", 1.0, 0.25)]})
BOSSFX = mod.setting("boss_screens", "Big boss effects (1 = on)", default=0, min=0, max=1, description="Fog, storms and screen layers that cover the whole map when a boss is out.")
mod.world(SCALE, lanes=7, gap=6, strays=7, weave=11, boss_screens=BOSSFX)
# (A squad is no single tower to fuse, and the survivors map has its own crowd and size.)
mod.conflict_with("fusion")
mod.conflict_with("monkey-squad")
