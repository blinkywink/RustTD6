//! The setup window's pictures: three small ones of what the running step makes, with their names. Portraits of towers, heroes
//! and bosses, bloons, and each map's own picture from the map selection; for sounds their wave, for menus a sheet of their parts.
//!
//! Only files setup has already written are read, straight from the folder it writes to, on a thread of their own that
//! never takes more than about 2 % of one processor core. Each file is read whole and closed before it is decoded (the
//! folder is moved at the end), and one that is missing, half written or damaged is skipped without a word.
use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

/// A picture's side: twice what it is drawn at, for screens at 200 %.
pub const SIDE: usize = 276;
/// The colour of the box they are in (the window's SOFT), and the dark one behind effects, menu parts and waves (its INK).
const BACK: [u8; 3] = [234, 242, 255];
const DARK: [u8; 3] = [16, 42, 104];
const WAVE: [u8; 3] = [74, 163, 255];
const EACH: Duration = Duration::from_millis(1500);

pub struct Picture {
    pub name: String,
    /// SIDE x SIDE, laid on its background once, so drawing needs no transparency.
    pub rgba: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Kind { Tower, Hero, Boss, Bloon, Map }

/// What a step's pictures are made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum What { Of(&'static [Kind]), Icons, Effects, Sounds, Menus }

/// For steps about nothing in particular, and while a step has nothing of its own.
const ANYTHING: What = What::Of(&[Kind::Tower, Kind::Map, Kind::Hero, Kind::Boss, Kind::Bloon]);

/// What fits a step, by its line in the window (tools/extraction_progress.py's LABELS).
fn what(stage: &str) -> What {
    let s = stage.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| s.contains(w));
    if has(&["map"]) {
        What::Of(&[Kind::Map])
    } else if has(&["hero"]) {
        What::Of(&[Kind::Hero, Kind::Tower])
    } else if has(&["tower"]) {
        What::Of(&[Kind::Tower])
    } else if has(&["upgrade"]) {
        What::Icons
    } else if has(&["bloon"]) {
        What::Of(&[Kind::Bloon, Kind::Boss])
    } else if has(&["effect"]) {
        What::Effects
    } else if has(&["sound", "audio"]) {
        What::Sounds
    } else if has(&["menu", "profile", "home", "startup", "screen"]) {
        What::Menus
    } else {
        ANYTHING
    }
}

/// The towers and the text ids of their upgrades, path by path: the portrait "030" is of the second path's third one.
const TOWERS: &[(&str, &str)] = &[
    ("DartMonkey", "Sharp Shots|Razor Sharp Shots|Spike-o-pult|Juggernaut|Ultra-Juggernaut|Quick Shots|Very Quick Shots|Triple Shot|Super Monkey Fan Club|Plasma Monkey Fan Club|Long Range Darts|Enhanced Eyesight|Crossbow|Sharp Shooter|Crossbow Master"),
    ("TackShooter", "Faster Shooting|Even Faster Shooting|Hot Shots|Ring of Fire|Inferno Ring|Long Range Tacks|Super Range Tacks|Blade Shooter|Blade Maelstrom|Super Maelstrom|More Tacks|Even More Tacks|Tack Sprayer|Overdrive|The Tack Zone"),
    ("BombShooter", "Bigger Bombs|Heavy Bombs|Really Big Bombs|Bloon Impact|Bloon Crush|Faster Reload|Missile Launcher|MOAB Mauler|MOAB Assassin|MOAB Eliminator|Extra Range|Frag Bombs|Cluster Bombs|Recursive Cluster|Bomb Blitz"),
    ("SniperMonkey", "Full Metal Jacket|Large Calibre|Deadly Precision|Maim MOAB|Cripple MOAB|Night Vision Goggles|Shrapnel Shot|Bouncing Bullet|Supply Drop|Elite Sniper|Fast Firing|Even Faster Firing|Semi-Automatic|Full Auto Rifle|Elite Defender"),
    ("BoomerangMonkey", "Improved Rangs|Glaives|Glaive Ricochet|M.O.A.R Glaives|Glaive Lord|Faster Throwing|Faster Rangs|Bionc Boomerang|Turbo Charge|Perma Charge|Long Range Rangs|Red Hot Rangs|Kylie Boomerang|MOAB Press|MOAB Domination"),
    ("IceMonkey", "Permafrost|Metal Freeze|Ice Shards|Embrittlement|Super Brittle|Enhanced Freeze|Deep Freeze|Arctic Wind|Snowstorm|Absolute Zero|Larger Radius|Re-Freeze|Cryo Cannon|Icicles|Icicle Impale"),
    ("GlueGunner", "Glue Soak|Corrosive Glue|Bloon Dissolver|Bloon Liquefier|The Bloon Solver|Bigger Globs|Glue Splatter|Glue Hose|Glue Strike|Glue Storm|Stickier Glue|Stronger Glue|MOAB Glue|Relentless Glue|Super Glue"),
    ("NinjaMonkey", "Ninja Discipline|Sharp Shurikens|Double Shot|Bloonjitsu|Grandmaster Ninja|Distraction|Counter-Espionage|Shinobi Tactics|Bloon Sabotage|Grand Saboteur|Seeking Shuriken|Caltrops|Flash Bomb|Sticky Bomb|Master Bomber"),
    ("WizardMonkey", "Guided Magic|Arcane Blast|Arcane Mastery|Arcane Spike|Archmage|Fireball|Wall of Fire|Dragon's Breath|Summon Phoenix|Wizard Lord Phoenix|Intense Magic|Monkey Sense|Shimmer|Necromancer: Unpopped Army|Soulbind"),
    ("SuperMonkey", "Laser Blasts|Plasma Blasts|Sun Avatar|Sun Temple|True Sun God|Super Range|Epic Range|Robo Monkey|Tech Terror|The Anti-Bloon|Knockback|Ultravision|Dark Knight|Dark Champion|Legend of the Night"),
    ("SpikeFactory", "Bigger Stacks|White Hot Spikes|Spiked Balls|Spiked Mines|Super Mines|Faster Production|Even Faster Production|MOAB SHREDR|Spike Storm|Carpet of Spikes|Long Reach|Directed Spikes|Long Life Spikes|Deadly Spikes|Perma-Spike"),
    ("BananaFarm", "Increased Production|Greater Production|Banana Plantation|Banana Research Facility|Banana Central|Long Life Bananas|Valuable Bananas|Monkey Bank|IMF loan|Monkey-Nomics|EZ Collect|Banana Salvage|Marketplace|Central Market|Monkey Wall Street"),
    ("MonkeyVillage", "Bigger Radius|Jungle Drums|Primary Training|Primary Mentoring|Primary Expertise|Grow Blocker|Radar Scanner|Monkey Intelligence Bureau|Call to Arms|Homeland Defense|Monkey Business|Monkey Commerce|Monkey Town|Monkey City|Monkeyopolis"),
    ("Druid", "Hard Thorns|Heart of Thunder|Druid of the Storm|Ball Lightning|Superstorm|Thorn Swarm|Heart of Oak|Druid of the Jungle|Jungle's Bounty|Spirit of the Forest|Druidic Reach|Heart of Vengeance|Druid of Wrath|Poplust|Avatar of Wrath"),
    ("Alchemist", "Larger Potions|Acidic Mixture Dip|Berserker Brew|Stronger Stimulant|Permanent Brew|Stronger Acid|Perishing Potions|Unstable Concoction|Transforming Tonic|Total Transformation|Alchemist Faster Throwing|Acid Pool|Lead to Gold|Rubber to Gold|Bloon Master Alchemist"),
    ("Desperado", "Quickdraw|Standoff|Big Iron|Twin Sixes|The Blazing Sun|Eagle Eye|Bullseye|Deadeye|Bounty Hunter|Golden Justice|Wanderer|Nomad|Enforcer|Avenger|The Desert Phantom"),
    ("MortarMonkey", "Bigger Blast|Bloon Buster|Shockwave|The Big One|The Biggest One|Mortar Faster Reload|Mortar Rapid Reload|Heavy Shells|Artillery Battery|Pop and Awe|Increased Accuracy|Burny Stuff|Signal Flare|Shattering Shells|Blooncineration"),
    ("DartlingGunner", "Focused Firing|Laser Shock|Laser Cannon|Plasma Accelerator|Ray of Doom|Advanced Targeting|Faster Barrel Spin|Hydra Rocket Pods|Rocket Storm|M.A.D|Faster Swivel|Powerful Darts|Buckshot|Bloon Area Denial System|Bloon Exclusion Zone"),
    ("EngineerMonkey", "Sentry Gun|Faster Engineering|Sprockets|Sentry Expert|Sentry Paragon|Larger Service Area|Deconstruction|Cleansing Foam|Overclock|Ultraboost|Oversize Nails|Pin|Double Gun|Bloon Trap|XXXL Trap"),
    ("HeliPilot", "Quad Darts|Pursuit|Razor Rotors|Apache Dartship|Apache Prime|Bigger Jets|IFR|Downdraft|Support Chinook|Special Poperations|Faster Darts|Faster Firing|MOAB Shove|Comanche Defense|Comanche Commander"),
    ("MonkeyAce", "Rapid Fire|Lots More Darts|Fighter Plane|Operation: Dart Storm|Sky Shredder|Exploding Pineapple|Spy Plane|Bomber Ace|Ground Zero|Tsar Bomba|Sharper Darts|Centered Path|Neva-Miss Targeting|Spectre|Flying Fortress"),
    ("BeastHandler", "Piranha|Barracuda|Great White|Orca|Megalodon|Microraptor|Adasaurus|Velociraptor|Tyrannosaurus Rex|Giganotosaurus|Gyrfalcon|Horned Owl|Golden Eagle|Giant Condor|Pouakai"),
    ("Skywarden", "AerialAttunement|ZephyrSense|WindWeaver|Galesage|FarwindSeer|StormsPulse|ThunderingArc|GalvanicConduit|ThundersDecree|StormwrathArchon|Shatterpoint|Icebore|Coldchain|FrozenVerdict|WintersMercy"),
    ("MonkeySub", "Longer Range|Advanced Intel|Submerge and Support|Bloontonium Reactor|Energizer|Barbed Darts|Heat-tipped Darts|Ballistic Missile|First Strike Capability|Pre-emptive Strike|Twin Guns|Airburst Darts|Triple Guns|Armor Piercing Darts|Sub Commander"),
    ("MonkeyBuccaneer", "Buccaneer-Faster Shooting|Buccaneer-Double Shot|Buccaneer-Destroyer|Buccaneer-Aircraft Carrier|Buccaneer-Carrier Flagship|Buccaneer-Grape Shot|Buccaneer-Hot Shot|Buccaneer-Cannon Ship|Buccaneer-Monkey Pirates|Buccaneer-Pirate Lord|Buccaneer-Long Range|Buccaneer-Crow's Nest|Buccaneer-Merchantman|Buccaneer-Favored Trades|Buccaneer-Trade Empire"),
    ("Mermonkey", "Trident Efficiency|Trident Swiftness|Abyss Dweller|Abyssal Warrior|Lord of the Abyss|Sharper Prongs|Tidal Chill|Riptide Champion|Arctic Knight|Popseidon|Echosense Precision|Echosense Network|Alluring Melody|Symphonic Resonance|The Final Harmonic"),
    ("Bloonscrapper", "Suckier|Heavy Duty Suction|Xenofitted Bloonchipper|Super Warp Funnel|Omni-scrapper|Wider Maw|Metal Muncher|Scrap Chomper|Scrap Belcher|Molten Maw|Long Range Suck|Larger Capacity|All-Terrain Vac|Red-Activated Grind Engine|Roving Instrument Of Termination"),
];
const HEROES: &[&str] = &["AdmiralBrickell", "Adora", "Benjamin", "CaptainChurchill", "Corvus", "DanDMonke", "Etienne", "Ezili", "Geraldo", "Gwendolin", "ObynGreenfoot", "PatFusty", "Psi", "Quincy", "Rosalia",
    "Sauda", "Silas", "StrikerJones"];
const BOSSES: &[&str] = &["Bloonarius", "Lych", "Vortex", "Dreadbloon", "Phayze", "Blastapopoulos", "Diamondback"];
/// The bloons' text ids, each with its picture.
const BLOONS: &[(&str, &str)] = &[("Red", "Bloons/Red"), ("Blue", "Bloons/Blue"), ("Green", "Bloons/Green"), ("Yellow", "Bloons/Yellow"), ("Pink", "Bloons/Pink"), ("Black", "Bloons/Black"), ("White", "Bloons/White"),
    ("Purple", "Bloons/Purple"), ("Lead", "Bloons/Lead"), ("Zebra", "Bloons/Zebra"), ("Rainbow", "Bloons/Rainbow"), ("Ceramic", "Bloons/Ceramic"), ("Moab", "UiBloonIcons/MoabIcon"), ("Bfb", "UiBloonIcons/BfbIcon"),
    ("Zomg", "UiBloonIcons/ZomgIcon"), ("Ddt", "UiBloonIcons/DdtIcon"), ("Bad", "UiBloonIcons/BadIcon")];
/// Things besides those that effects and sounds belong to.
const OTHERS: &[&str] = &["BananaFarmer", "EnergisingTotem", "Pontoon", "PortableLake", "TechBot"];
/// Map pictures that aren't called after their map's text id.
const MAPS: &[(&str, &str)] = &[("MonkeyMeadow", "Tutorial"), ("SkullPeak", "SkullTweak"), ("QuietSteet", "QuietStreet"), ("Cornfields", "Cornfield")];

/// The text id of the map a picture in sprites/MapImages is of ("MapSelectRakeButton", "MapSelectQuarryMapButton", "MapSelectInfernal").
fn map_id(stem: &str) -> Option<&str> {
    let id = stem.strip_prefix("MapSelect")?;
    let id = id.strip_suffix("Button").unwrap_or(id);
    let id = id.strip_suffix("Map").unwrap_or(id);
    Some(MAPS.iter().find(|m| m.0 == id).map_or(id, |m| m.1))
}

/// Whose portrait a file in ui/portraits/<owner> is: a hero's or a tower's, the text id of its name and a hero's level. Other files
/// there (other forms, items) have no name of their own.
fn portrait(owner: &str, stem: &str) -> Option<(Kind, String, Option<u32>)> {
    if let Some(level) = stem.strip_prefix(owner).and_then(|r| r.strip_prefix("Portrait")) {
        let level = if level.is_empty() { None } else { Some(level.strip_prefix("Lvl")?.parse().ok()?) };
        return Some((Kind::Hero, owner.to_owned(), level));
    }
    if stem.contains("Paragon") {
        return Some((Kind::Tower, format!("{owner} Paragon"), None));
    }
    let digits: Vec<usize> = stem.split_once('-')?.0.chars().map(|c| c.to_digit(6).map(|d| d as usize)).collect::<Option<_>>()?;
    let upgrade = match digits[..] {
        [0, 0, 0] => None,
        [t, 0, 0] => Some(t - 1),
        [0, t, 0] => Some(t + 4),
        [0, 0, t] => Some(t + 9),
        _ => return None,
    };
    let id = upgrade.and_then(|n| TOWERS.iter().find(|t| t.0 == owner)?.1.split('|').nth(n)).unwrap_or(owner);
    Some((Kind::Tower, id.to_owned(), None))
}

/// Folders of menu parts: the text id of its name if BTD6 has one, that name in English, the folder.
const MENUS: &[(&str, &str, &str)] = &[
    ("", "Main menu", "MainMenuUiAtlas"), ("", "In-game buttons", "IngameUi"), ("Monkey Knowledge", "Monkey Knowledge", "MonkeyKnowledgeUi"),
    ("", "Map medals", "MapMedals"), ("", "Emotes", "UiEmoteIcons"), ("", "Buffs", "UiBuffIcons"), ("", "Title screen", "TitleScreenUi"),
    ("", "Challenge rules", "ChallengeRulesIcons"), ("Powers", "Powers", "PowerIcons"), ("Insta Monkeys", "Insta Monkeys", "InstaMonkeyIcons"),
    ("", "Events", "UiEventsCollection"), ("", "Race medals", "UiEventRaceMedals"), ("", "Seasons", "SocialSeasons"), ("", "Menu parts", "MenuChrome"),
    ("", "Profile", "Account"), ("", "Controller buttons", "Gamepad"), ("", "Languages", "Languages"),
];

/// The names in a text table (text/<Language>.xml), by id without spaces and signs, in small letters.
fn names(xml: &str) -> HashMap<String, String> {
    xml.split("<T id=\"").skip(1).filter_map(|t| {
        let (id, rest) = t.split_once("\">")?;
        let (name, _) = rest.split_once("</T>")?;
        let plain = |s: &str| s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&");
        Some((key(&plain(id)), plain(name)))
    }).collect()
}

fn key(id: &str) -> String {
    id.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn json(path: &Path) -> serde_json::Value {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// The names in the player's language (an update's: its settings are still in the install), else in English.
fn read_names(root: &Path) -> HashMap<String, String> {
    let table = |name: &str| std::fs::read_to_string(root.join("text").join(format!("{name}.xml"))).map(|x| names(&x)).unwrap_or_default();
    let mut out = table("English");
    let install = root.join("../../../local_extracted/settings.json");
    let language = [root.join("settings.json"), install].iter().find_map(|p| json(p)["language"].as_i64());
    let list = json(&root.join("text/languages.json"));
    let theirs = language.and_then(|id| list["languages"].as_array()?.iter().find(|l| l["id"].as_i64() == Some(id)).cloned());
    // (The Mac's and Linux's window has one font, for Latin letters.)
    if let Some(l) = theirs.filter(|l| cfg!(windows) || l["font"] == "Latin") {
        out.extend(table(l["table"].as_str().unwrap_or("English")).into_iter().filter(|(_, v)| !v.is_empty()));
    }
    out
}

/// The words of a file's name: "RingOfFireBurst2" is Ring, Of, Fire, Burst, 2.
fn words(name: &str) -> Vec<&str> {
    let b = name.as_bytes();
    let mut cuts = vec![0];
    for i in 1..b.len() {
        let (p, c) = (b[i - 1], b[i]);
        let next_small = b.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
        if !c.is_ascii_alphanumeric() || !p.is_ascii_alphanumeric() || c.is_ascii_digit() != p.is_ascii_digit()
            || c.is_ascii_uppercase() && (!p.is_ascii_uppercase() || next_small) {
            cuts.push(i);
        }
    }
    cuts.push(b.len());
    cuts.windows(2).filter_map(|w| name.get(w[0]..w[1])).collect()
}

/// What an effect or a sound belongs to: the longest beginning of its name that is a known thing's (`known`, by key).
fn owner(name: &str, known: &HashMap<String, String>) -> Option<String> {
    let w = words(name);
    (1..=w.len()).rev().find_map(|n| known.get(&key(&w[..n].concat())).cloned())
}

fn effect_owner(folder: &str, known: &HashMap<String, String>) -> Option<String> {
    if let Some(map) = folder.strip_prefix("map_") {
        return known.get(&key(map.rsplit_once('_')?.0)).cloned();
    }
    owner(["sub_", "proj_", "world_"].iter().find_map(|p| folder.strip_prefix(p)).unwrap_or(folder), known)
}

/// "BfbWarningQuincy", "PlaceQuincy" and "Activated3QuincyVO01" are Quincy's.
fn sound_owner(name: &str, known: &HashMap<String, String>) -> Option<String> {
    let mut rest = name;
    for blimp in ["Moab", "Bfb", "Zomg", "Ddt", "Bad"] {
        for what in ["Warning", "Destroyed"] {
            if let Some(r) = name.strip_prefix(blimp).and_then(|r| r.strip_prefix(what)) {
                rest = r;
            }
        }
    }
    for start in ["ActivatedAbility", "Activated", "PlaceTower", "Place", "SelectAlt", "Select", "Unlock", "UpgradeParagon", "UpgradeTower", "Upgrade", "Leak", "Boss", "Ability"] {
        if let Some(r) = name.strip_prefix(start) {
            rest = r.trim_start_matches(|c: char| c.is_ascii_digit());
            rest = rest.strip_prefix("Alt").unwrap_or(rest);
            break;
        }
    }
    owner(rest, known)
}

/// A decoded picture, at most a few times as large as it is shown.
struct Image {
    w: usize,
    h: usize,
    rgba: Vec<u8>,
}

/// A whole, ordinary PNG, halved or thirded while it is read when it is large.
fn load_png(file: &Path) -> Option<Image> {
    if std::fs::metadata(file).ok()?.len() > 24 << 20 {
        return None;
    }
    let bytes = std::fs::read(file).ok()?;
    let mut decoder = png::Decoder::new(Cursor::new(&bytes[..]));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let (w, h, interlaced) = { let i = reader.info(); (i.width as usize, i.height as usize, i.interlaced) };
    if interlaced || w == 0 || h == 0 || w > 4096 || h > 4096 {
        return None;
    }
    let channels = reader.output_color_type().0.samples();
    let k = (w.min(h) / (2 * SIDE)).max(1);
    let (tw, th) = (w / k, h / k);
    let mut sums = vec![[0u32; 5]; tw * th]; // red, green, blue (by their alpha), alpha, count
    let mut y = 0;
    while let Some(row) = reader.next_row().ok()? {
        if y / k < th {
            let line = &mut sums[y / k * tw..][..tw];
            for (x, p) in row.data().chunks_exact(channels).enumerate().take(tw * k) {
                let (r, g, b, a) = match *p {
                    [g] => (g, g, g, 255),
                    [g, a] => (g, g, g, a),
                    [r, g, b] => (r, g, b, 255),
                    [r, g, b, a] => (r, g, b, a),
                    _ => return None,
                };
                let (to, a) = (&mut line[x / k], a as u32);
                for (t, c) in to.iter_mut().zip([r as u32 * a, g as u32 * a, b as u32 * a, a, 1]) {
                    *t += c;
                }
            }
        }
        y += 1;
    }
    (y == h).then(|| Image { w: tw, h: th, rgba: sums.iter().flat_map(|s| { let a = s[3].max(1); [(s[0] / a) as u8, (s[1] / a) as u8, (s[2] / a) as u8, (s[3] / s[4].max(1)) as u8] }).collect() })
}

/// A texture packed for the graphics card (tools/assets/export_compressed.py: DXT1 or DXT5, with its smaller copies): only the
/// smallest copy that is large enough is read.
fn load_bct(file: &Path) -> Option<Image> {
    let mut f = std::fs::File::open(file).ok()?;
    let mut head = [0; 24];
    f.read_exact(&mut head).ok()?;
    let word = |b: &[u8], i: usize| u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap()) as usize;
    let (format, levels) = (word(&head, 2), word(&head, 5));
    if head[..4] != *b"RBCT" || word(&head, 1) != 1 || !matches!(format, 1 | 5) || !(1..=16).contains(&levels) {
        return None;
    }
    let mut table = vec![0; levels * 12];
    f.read_exact(&mut table).ok()?;
    let level = |i: usize| (word(&table, i * 3), word(&table, i * 3 + 1), word(&table, i * 3 + 2));
    let at = (1..levels).take_while(|i| { let (w, h, _) = level(*i); w.min(h) >= SIDE }).last().unwrap_or(0);
    let (w, h, len) = level(at);
    let block = if format == 1 { 8 } else { 16 };
    if w == 0 || h == 0 || w > 4096 || h > 4096 || len != w.div_ceil(4) * h.div_ceil(4) * block {
        return None;
    }
    f.seek(SeekFrom::Current((0..at).map(|i| level(i).2).sum::<usize>() as i64)).ok()?;
    let mut data = vec![0; len];
    f.read_exact(&mut data).ok()?;
    drop(f);
    let mut rgba = vec![0; w * h * 4];
    for (n, b) in data.chunks_exact(block).enumerate() {
        let (bx, by) = (n % w.div_ceil(4) * 4, n / w.div_ceil(4) * 4);
        let mut alphas = [255u32; 8];
        let mut which = 0u64;
        let colour = if format == 5 {
            let (a, c) = (b[0] as u32, b[1] as u32);
            alphas = if a > c { [a, c, (6 * a + c) / 7, (5 * a + 2 * c) / 7, (4 * a + 3 * c) / 7, (3 * a + 4 * c) / 7, (2 * a + 5 * c) / 7, (a + 6 * c) / 7] }
                else { [a, c, (4 * a + c) / 5, (3 * a + 2 * c) / 5, (2 * a + 3 * c) / 5, (a + 4 * c) / 5, 0, 255] };
            which = (2..8).map(|i| (b[i] as u64) << (8 * (i - 2))).sum();
            &b[8..]
        } else {
            b
        };
        let (c0, c1) = (u16::from_le_bytes([colour[0], colour[1]]) as u32, u16::from_le_bytes([colour[2], colour[3]]) as u32);
        let full = |c: u32| [(c >> 11) * 255 / 31, (c >> 5 & 63) * 255 / 63, (c & 31) * 255 / 31];
        let (p, q) = (full(c0), full(c1));
        let mix = |a: u32, b: u32| std::array::from_fn::<u32, 3, _>(|i| (a * p[i] + b * q[i]) / (a + b));
        let three = format == 1 && c0 <= c1;
        let colours = if three { [p, q, mix(1, 1), [0; 3]] } else { [p, q, mix(2, 1), mix(1, 2)] };
        let bits = u32::from_le_bytes(colour[4..8].try_into().unwrap());
        for i in 0..16 {
            let (x, y) = (bx + i % 4, by + i / 4);
            if x < w && y < h {
                let c = colours[(bits >> (2 * i) & 3) as usize];
                let a = if format == 5 { alphas[(which >> (3 * i) & 7) as usize] } else { 255 };
                rgba[(y * w + x) * 4..][..4].copy_from_slice(&[c[0] as u8, c[1] as u8, c[2] as u8, a as u8]);
            }
        }
    }
    Some(Image { w, h, rgba })
}

/// A texture, as its PNG or, once setup has packed it, its .bct.
fn load(file: &Path) -> Option<Image> {
    load_png(file).or_else(|| load_bct(&file.with_extension("bct")))
}

impl Image {
    /// The square of it to show (left, top, side): all of the shorter side, or a smaller one when much of that is empty
    /// (many sheets are black or see-through where nothing is).
    fn square(&self) -> (usize, usize, usize) {
        const N: usize = 16; // cells along the shorter side
        let cell = self.w.min(self.h) / N;
        if cell == 0 {
            let s = self.w.min(self.h);
            return (0, 0, s);
        }
        let (cw, ch) = (self.w / cell, self.h / cell);
        let used: Vec<bool> = (0..cw * ch).map(|c| {
            let (x, y) = (c % cw * cell, c / cw * cell);
            (y..y + cell).any(|y| self.rgba[(y * self.w + x) * 4..][..cell * 4].chunks_exact(4).any(|p| p[3] > 8 && p[..3].iter().any(|v| *v > 6)))
        }).collect();
        let mut best = (0.0, (0, 0, N * cell));
        for n in [N, N * 3 / 4, N / 2] {
            let mut here = (-1.0, (0, 0, n * cell));
            for y in (0..=ch - n).step_by(2) {
                for x in (0..=cw - n).step_by(2) {
                    let full = (0..n * n).filter(|i| used[(y + i / n) * cw + x + i % n]).count() as f32 / (n * n) as f32;
                    if full > here.0 {
                        here = (full, (x * cell, y * cell, n * cell));
                    }
                }
            }
            if here.0 > 0.9 {
                return here.1;
            }
            if here.0 > best.0 + 0.1 {
                best = here;
            }
        }
        best.1
    }

    /// What is on it, without the see-through space round it, in the middle of a square; a whole picture's middle.
    fn centred(self) -> Image {
        let drawn = |x: usize, y: usize| self.rgba[(y * self.w + x) * 4 + 3] > 24;
        let rows: Vec<usize> = (0..self.h).filter(|y| (0..self.w).any(|x| drawn(x, *y))).collect();
        let columns: Vec<usize> = (0..self.w).filter(|x| (0..self.h).any(|y| drawn(*x, y))).collect();
        let (Some(t), Some(b), Some(l), Some(r)) = (rows.first(), rows.last(), columns.first(), columns.last()) else { return self };
        let (w, h) = (r - l + 1, b - t + 1);
        let whole = (w, h) == (self.w, self.h);
        let s = if whole { w.min(h) } else { w.max(h) + w.max(h) / 16 };
        let mut out = Image { w: s, h: s, rgba: vec![0; s * s * 4] };
        for y in 0..s.min(h) {
            let (from, to) = ((t + y + h.saturating_sub(s) / 2) * self.w + l + w.saturating_sub(s) / 2, (y + s.saturating_sub(h) / 2) * s + s.saturating_sub(w) / 2);
            out.rgba[to * 4..][..w.min(s) * 4].copy_from_slice(&self.rgba[from * 4..][..w.min(s) * 4]);
        }
        out
    }

    /// A part of it (left, top, side), `side` large on `back`: averaged when it gets smaller, smooth when larger.
    fn scaled(&self, (l, t, from): (usize, usize, usize), side: usize, back: [u8; 3]) -> Vec<[u8; 3]> {
        let k = from as f32 / side as f32;
        let at = |x: usize, y: usize| {
            let p = &self.rgba[((t + y.min(from - 1)) * self.w + l + x.min(from - 1)) * 4..][..4];
            let a = p[3] as f32 / 255.0;
            std::array::from_fn::<f32, 3, _>(|c| p[c] as f32 * a + back[c] as f32 * (1.0 - a))
        };
        (0..side * side).map(|i| {
            let (x, y) = (i % side, i / side);
            let mut sum = [0.0; 3];
            if k > 1.0 {
                let range = |v: usize| { let a = (v as f32 * k) as usize; a..(((v + 1) as f32 * k) as usize).max(a + 1) };
                let mut n = 0.0;
                for y in range(y) {
                    for x in range(x) {
                        n += 1.0;
                        let p = at(x, y);
                        (0..3).for_each(|c| sum[c] += p[c]);
                    }
                }
                sum = sum.map(|c| c / n);
            } else {
                let place = |v: usize| { let f = ((v as f32 + 0.5) * k - 0.5).max(0.0); (f as usize, f.fract()) };
                let ((x, fx), (y, fy)) = (place(x), place(y));
                for (x, y, part) in [(x, y, (1.0 - fx) * (1.0 - fy)), (x + 1, y, fx * (1.0 - fy)), (x, y + 1, (1.0 - fx) * fy), (x + 1, y + 1, fx * fy)] {
                    let p = at(x, y);
                    (0..3).for_each(|c| sum[c] += p[c] * part);
                }
            }
            sum.map(|c| c.round() as u8)
        }).collect()
    }
}

/// A sheet of a menu's parts, four by four, the newest first; each time others (`turn`).
fn sheet(folder: &Path, turn: usize) -> Option<Vec<[u8; 3]>> {
    let mut parts: Vec<_> = listed(folder).into_iter().filter(|(p, _, len)| p.extension().is_some_and(|e| e == "png") && (400..120_000).contains(len)).collect();
    parts.sort_by(|a, b| (b.1, &a.0).cmp(&(a.1, &b.0)));
    let start = if parts.len() > 16 { turn * 16 % parts.len() } else { 0 };
    parts.rotate_left(start);
    let mut out = vec![DARK; SIDE * SIDE];
    let (cell, side) = (SIDE / 4, SIDE / 4 - 10);
    let mut n = 0;
    for (file, ..) in parts.iter().take(24) {
        let Some(i) = load_png(file).filter(|i| i.w.min(i.h) >= 12 && i.w.max(i.h) < 3 * i.w.min(i.h)) else { continue };
        // In the middle of a square of its own.
        let s = i.w.max(i.h);
        let mut whole = Image { w: s, h: s, rgba: vec![0; s * s * 4] };
        for y in 0..i.h {
            whole.rgba[((y + (s - i.h) / 2) * s + (s - i.w) / 2) * 4..][..i.w * 4].copy_from_slice(&i.rgba[y * i.w * 4..][..i.w * 4]);
        }
        let small = whole.scaled((0, 0, s), side, DARK);
        for y in 0..side {
            out[(n / 4 * cell + 5 + y) * SIDE + n % 4 * cell + 5..][..side].copy_from_slice(&small[y * side..][..side]);
        }
        n += 1;
        if n == 16 {
            break;
        }
    }
    (n >= 4).then_some(out)
}

/// A sound's wave, from its .ogg.
fn wave(file: &Path) -> Option<Vec<[u8; 3]>> {
    let bytes = std::fs::read(file).ok()?;
    let mut sound = lewton::inside_ogg::OggStreamReader::new(Cursor::new(bytes)).ok()?;
    let channels = sound.ident_hdr.audio_channels.max(1) as usize;
    let mut peaks: Vec<u16> = Vec::new(); // of 64 samples each
    let mut n = 0;
    while let Some(packet) = sound.read_dec_packet_itl().ok()? {
        for v in packet.chunks(channels) {
            if n % 64 == 0 {
                peaks.push(0);
            }
            n += 1;
            let last = peaks.last_mut()?;
            *last = (*last).max(v[0].unsigned_abs());
        }
    }
    let most = *peaks.iter().max()? as f32;
    if peaks.len() < 20 || most < 300.0 {
        return None;
    }
    let mut out = vec![DARK; SIDE * SIDE];
    for x in 0..SIDE {
        let (a, b) = (x * peaks.len() / SIDE, ((x + 1) * peaks.len() / SIDE).max(x * peaks.len() / SIDE + 1));
        let loud = *peaks[a..b.min(peaks.len())].iter().max()? as f32 / most;
        let tall = (loud.sqrt() * SIDE as f32 * 0.4) as usize;
        for y in SIDE / 2 - tall..=SIDE / 2 + tall {
            out[y * SIDE + x] = WAVE;
        }
    }
    Some(out)
}

/// A folder's files or folders: path, when written, how long.
fn listed(folder: &Path) -> Vec<(PathBuf, SystemTime, u64)> {
    std::fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|e| { let m = e.metadata().ok()?; Some((e.path(), m.modified().ok()?, m.len())) }).collect()
}

/// Round corners, as the box has.
fn finish(name: String, rgb: Vec<[u8; 3]>) -> Picture {
    let r = 16.0;
    let rgba = rgb.iter().enumerate().flat_map(|(i, p)| {
        let away = |v: usize| (r - v as f32 - 0.5).max(v as f32 + 0.5 - (SIDE as f32 - r)).max(0.0);
        let out = ((away(i % SIDE).powi(2) + away(i / SIDE).powi(2)).sqrt() - r + 0.5).clamp(0.0, 1.0);
        let c = std::array::from_fn::<u8, 3, _>(|c| (p[c] as f32 * (1.0 - out) + BACK[c] as f32 * out).round() as u8);
        [c[0], c[1], c[2], 255]
    }).collect();
    Picture { name, rgba }
}

/// Whether an effect's picture shows something: clear edges (a glow or a blur has none) and more than one colour (no white puffs, no flat
/// shape the game colours itself).
fn clear(rgb: &[[u8; 3]]) -> bool {
    let apart = |a: [u8; 3], b: [u8; 3]| (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap_or(0) > 40;
    let (mut n, mut edges, mut drawn) = (0u32, 0u32, Vec::new());
    for y in (0..SIDE - 2).step_by(2) {
        for x in (0..SIDE - 2).step_by(2) {
            let p = rgb[y * SIDE + x];
            n += 1;
            edges += (apart(p, rgb[y * SIDE + x + 2]) || apart(p, rgb[(y + 2) * SIDE + x])) as u32;
            if (0..3).map(|c| p[c].abs_diff(DARK[c]) as u32).sum::<u32>() > 100 {
                drawn.push(p.map(f32::from));
            }
        }
    }
    let count = drawn.len().max(1) as f32;
    let colour = drawn.iter().map(|p| p.iter().fold(0f32, |a, v| a.max(*v)) - p.iter().fold(255f32, |a, v| a.min(*v))).sum::<f32>() / count;
    let spread: f32 = (0..3).map(|c| {
        let middle = drawn.iter().map(|p| p[c]).sum::<f32>() / count;
        (drawn.iter().map(|p| (p[c] - middle).powi(2)).sum::<f32>() / count).sqrt()
    }).sum();
    edges * 25 > n && colour > 40.0 && spread > 100.0
}

/// Whether a picture is nearly one colour.
fn plain(rgb: &[[u8; 3]], least: f32) -> bool {
    let light: Vec<f32> = rgb.iter().step_by(7).map(|p| p[0] as f32 * 0.4 + p[1] as f32 * 0.4 + p[2] as f32 * 0.2).collect();
    let middle = light.iter().sum::<f32>() / light.len() as f32;
    (light.iter().map(|v| (v - middle).powi(2)).sum::<f32>() / light.len() as f32) < least
}

#[derive(Clone)]
enum From { Portrait(PathBuf), Effect(PathBuf), Sound(PathBuf), Menu(PathBuf) }

impl From {
    fn path(&self) -> &Path {
        match self {
            From::Portrait(p) | From::Effect(p) | From::Sound(p) | From::Menu(p) => p,
        }
    }
}

/// A picture there could be.
#[derive(Clone)]
struct Item {
    name: String,
    /// What it is of: a tower has one portrait a tier, and each tower has its turn before one comes again.
    subject: String,
    /// Which of the step's kinds it is (they take turns too).
    kind: usize,
    from: From,
    written: SystemTime,
}

/// Which picture comes next: of what the step is about, what was shown least, the newest first.
struct Picker {
    root: PathBuf,
    names: HashMap<String, String>,
    /// The list of languages is there: `names` is final.
    languages: bool,
    /// What effects and sounds may belong to, by key: towers, heroes, bosses, bloons, maps and (once they are there) upgrades.
    known: HashMap<String, String>,
    /// How many map pictures and upgrade icons `known` was made from.
    counted: (usize, usize),
    /// The names of effects and sounds already looked up.
    owners: HashMap<String, Option<String>>,
    shown: HashSet<PathBuf>,
    /// Files that can't be read or show nothing, as they were then (one may have been half written).
    bad: HashSet<(PathBuf, SystemTime)>,
    /// How often something was shown, by subject and by kind.
    turns: HashMap<String, u32>,
    kinds: HashMap<(usize, usize), u32>,
    /// The pictures themselves, by a sum of their colours: many effects share one.
    seen: HashSet<u64>,
    turn: usize,
}

impl Picker {
    fn new(root: &Path) -> Picker {
        Picker { root: root.to_owned(), names: HashMap::new(), languages: false, known: HashMap::new(), counted: (0, 0), owners: HashMap::new(), shown: HashSet::new(), bad: HashSet::new(), turns: HashMap::new(),
            kinds: HashMap::new(), seen: HashSet::new(), turn: 0 }
    }

    fn named(&self, id: &str, english: &str) -> String {
        self.name(id).filter(|_| !id.is_empty()).unwrap_or_else(|| english.to_owned())
    }

    fn name(&self, id: &str) -> Option<String> {
        self.names.get(&key(id)).cloned()
    }

    /// The names, as far as they are there by now: English first, then the player's language.
    fn learn(&mut self) {
        let mut new = false;
        if !self.languages {
            self.languages = self.root.join("text/languages.json").is_file();
            if self.languages || self.names.is_empty() {
                self.names = read_names(&self.root);
                new = true;
            }
        }
        // (The maps and the upgrades come in one go each: again when many more are there.)
        let maps = listed(&self.root.join("sprites/MapImages"));
        let icons = listed(&self.root.join("ui/upgrades"));
        if self.names.is_empty() || !new && maps.len() < self.counted.0 + 20 && icons.len() < self.counted.1 + 100 {
            return;
        }
        self.counted = (maps.len(), icons.len());
        self.owners.clear();
        let maps = maps.iter().filter_map(|m| map_id(m.0.file_stem()?.to_str()?)).map(str::to_owned);
        let icons = icons.iter().filter_map(|i| i.0.file_stem()?.to_str()?.split("UpgradeIcon").next()).map(str::to_owned);
        let fixed = TOWERS.iter().map(|t| t.0).chain(HEROES.iter().copied()).chain(BOSSES.iter().copied()).chain(BLOONS.iter().map(|b| b.0)).chain(OTHERS.iter().copied()).map(str::to_owned);
        self.known = icons.chain(maps).chain(fixed).filter_map(|id| Some((key(&id), self.name(&id)?))).collect();
    }

    /// The pictures of a kind, each with the text id of its subject.
    fn portraits(&self, kind: Kind) -> Vec<(String, String, PathBuf, SystemTime)> {
        let sprites = self.root.join("sprites");
        let stem = |p: &Path| p.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_owned();
        let file = |p: PathBuf| { let at = std::fs::metadata(&p).ok()?.modified().ok()?; Some((p, at)) };
        match kind {
            Kind::Tower | Kind::Hero => {
                let (mut out, mut have) = (Vec::new(), HashSet::new());
                for (folder, ..) in listed(&self.root.join("ui/portraits")) {
                    let owner = folder.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_owned();
                    if owner.starts_with('_') {
                        continue;
                    }
                    for (p, at, _) in listed(&folder) {
                        let Some((k, id, level)) = portrait(&owner, &stem(&p)) else { continue };
                        let Some(mut name) = self.name(&id).or_else(|| self.name(&owner)) else { continue };
                        if let Some(level) = level {
                            name = format!("{name}, {} {level}", self.named("Level", "Level"));
                        }
                        have.insert(key(&owner));
                        if k == kind {
                            out.push((name, owner.clone(), p, at));
                        }
                    }
                }
                // Those whose portraits aren't there yet: their small icons.
                for (p, at, _) in listed(&sprites.join("MonkeyIcons")) {
                    let id = key(&stem(&p));
                    let id = match id.strip_suffix("icon") { Some("wizard") => "wizardmonkey", Some(id) => id, None => continue };
                    let owner = match kind {
                        Kind::Tower => TOWERS.iter().map(|t| t.0).find(|t| key(t) == id),
                        _ => HEROES.iter().copied().find(|t| key(t) == id),
                    };
                    if let Some((owner, name)) = owner.filter(|_| !have.contains(id)).and_then(|o| Some((o, self.name(o)?))) {
                        out.push((name, owner.to_owned(), p, at));
                    }
                }
                out
            }
            Kind::Boss => BOSSES.iter().flat_map(|b| ["", "Elite"].map(|e| (b, format!("{b}Portrait{e}.png")))).filter_map(|(b, f)| {
                let (p, at) = file(self.root.join("ui/boss_ui").join(&f)).or_else(|| file(sprites.join("_unpacked").join(&f)))?;
                Some((self.name(b)?, b.to_string(), p, at))
            }).collect(),
            Kind::Bloon => BLOONS.iter().filter_map(|b| { let (p, at) = file(sprites.join(format!("{}.png", b.1)))?; Some((self.name(b.0)?, b.0.to_owned(), p, at)) }).collect(),
            Kind::Map => listed(&sprites.join("MapImages")).into_iter().filter_map(|(p, at, _)| { let s = stem(&p); let id = map_id(&s)?; Some((self.name(id)?, id.to_owned(), p, at)) }).collect(),
        }
    }

    /// Everything there is for a step.
    fn all(&mut self, what: What) -> Vec<Item> {
        let root = self.root.clone();
        let stem = |p: &Path| p.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_owned();
        let item = |name: String, from, written| Item { subject: name.clone(), name, kind: 0, from, written };
        match what {
            What::Of(kinds) => kinds.iter().enumerate().flat_map(|(n, k)| {
                self.portraits(*k).into_iter().map(move |(name, subject, p, written)| Item { name, subject, kind: n, from: From::Portrait(p), written })
            }).collect(),
            What::Icons => listed(&root.join("ui/upgrades")).into_iter().filter_map(|(p, at, _)| {
                // (Geraldo's shop items and the abilities lie there too, without the ending.)
                Some(item(self.name(stem(&p).split_once("UpgradeIcon")?.0)?, From::Portrait(p), at))
            }).collect(),
            What::Effects | What::Sounds => listed(&root.join(if what == What::Effects { "effects" } else { "audio" })).into_iter().filter_map(|(p, at, len)| {
                let id = if what == What::Effects { p.file_name()?.to_str()?.to_owned() } else { stem(&p) };
                let known = &self.known;
                let name = self.owners.entry(id).or_insert_with_key(|id| if what == What::Effects { effect_owner(id, known) } else { sound_owner(id, known) }).clone()?;
                // (Long sounds, music mostly, would take long.)
                match what {
                    What::Effects => Some(item(name, From::Effect(p), at)),
                    _ => (len < 120_000 && p.extension()? == "ogg").then(|| item(name, From::Sound(p), at)),
                }
            }).collect(),
            What::Menus => MENUS.iter().filter_map(|m| {
                let folder = root.join("sprites").join(m.2);
                let written = std::fs::metadata(&folder).ok()?.modified().ok()?;
                Some(item(self.named(m.0, m.1), From::Menu(folder), written))
            }).collect(),
        }
    }

    fn draw(&self, from: &From) -> Option<Vec<[u8; 3]>> {
        match from {
            From::Portrait(p) => load_png(p).map(|i| { let i = i.centred(); i.scaled((0, 0, i.w.min(i.h)), SIDE, BACK) }),
            From::Effect(folder) => {
                // Its largest texture.
                let file = listed(&folder.join("tex")).into_iter().filter(|(p, ..)| p.extension().is_some_and(|e| e == "png" || e == "bct")).max_by_key(|(_, _, len)| *len)?.0;
                load(&file.with_extension("png")).map(|i| i.scaled(i.square(), SIDE, DARK)).filter(|p| clear(p))
            }
            From::Sound(p) => wave(p),
            From::Menu(folder) => sheet(folder, self.turn),
        }.filter(|p| !plain(p, 120.0))
    }

    /// The next one for a step, with none of these names (they are being shown). None of the step's there yet: one of any kind.
    fn next(&mut self, stage: &str, not: &[&str]) -> Option<Picture> {
        self.learn();
        let what = what(stage);
        self.of(what, not).or_else(|| if what == ANYTHING { None } else { self.of(ANYTHING, not) })
    }

    fn of(&mut self, what: What, not: &[&str]) -> Option<Picture> {
        let all: Vec<_> = self.all(what).into_iter().filter(|i| !self.bad.contains(&(i.from.path().to_owned(), i.written))).collect();
        let group = if let What::Of(k) = what { k.len() } else { 0 };
        // (A few tries: one may be half written, or like another.)
        let (mut tries, mut again) = (8, false);
        while tries > 0 {
            let turns = |i: &Item| (self.turns.get(&i.subject).copied().unwrap_or(0), self.kinds.get(&(group, i.kind)).copied().unwrap_or(0), i.kind);
            let next = all.iter().filter(|i| !self.shown.contains(i.from.path()) && !self.bad.contains(&(i.from.path().to_owned(), i.written)) && !not.contains(&&i.name[..]))
                .min_by(|a, b| (turns(a), b.written, a.from.path()).cmp(&(turns(b), a.written, b.from.path()))).cloned();
            let Some(i) = next else {
                if again {
                    break;
                }
                // Each had its turn: once more.
                again = true;
                all.iter().for_each(|i| { self.shown.remove(i.from.path()); });
                self.seen.clear();
                self.turn += 1;
                continue;
            };
            tries -= 1;
            let path = i.from.path().to_owned();
            let Some(rgb) = self.draw(&i.from) else { self.bad.insert((path, i.written)); continue };
            self.shown.insert(path);
            let sum = rgb.iter().step_by(5).fold(0u64, |s, p| s.wrapping_mul(1_000_003) ^ (p[0] as u64 >> 2 << 16 | p[1] as u64 >> 2 << 8 | p[2] as u64 >> 2));
            if self.seen.insert(sum) {
                *self.turns.entry(i.subject).or_default() += 1;
                *self.kinds.entry((group, i.kind)).or_default() += 1;
                return Some(finish(i.name, rgb));
            }
        }
        None
    }

    /// Changes what is shown for a step: all three when it is about something else, or the next one in turn. Until there are
    /// three new ones, the earlier step's stay beside them.
    fn change(&mut self, shown: &mut Vec<Arc<Picture>>, slot: &mut usize, stage: &str, other: bool) -> bool {
        let mut now: Vec<Arc<Picture>> = if other { Vec::new() } else { shown.clone() };
        let mut changed = false;
        for _ in 0..(3 - now.len().min(3)).max(1) {
            let next = { let not: Vec<&str> = now.iter().map(|p| &p.name[..]).collect(); self.next(stage, &not) };
            let Some(p) = next.map(Arc::new) else { break };
            changed = true;
            if now.len() < 3 {
                now.push(p);
            } else {
                now[*slot % 3] = p;
                *slot += 1;
            }
        }
        if changed {
            if other {
                *slot = now.len() % 3;
                for p in shown.iter() {
                    if now.len() < 3 && now.iter().all(|n| n.name != p.name) {
                        now.push(p.clone());
                    }
                }
            }
            *shown = now;
        }
        changed
    }
}

#[cfg(test)]
pub fn three(root: &Path, stage: &str) -> Vec<Arc<Picture>> {
    let (mut picker, mut shown) = (Picker::new(root), Vec::new());
    picker.change(&mut shown, &mut 0, stage, true);
    shown
}

/// Shows pictures from `root` (the local_extracted setup writes to) until dropped; then no file of it is open any more.
pub struct Show {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Show {
    pub fn start(root: &Path) -> Show {
        let stop = Arc::new(AtomicBool::new(false));
        crate::ui::preparing(true);
        // RRBTD6_NO_PICTURES: for measuring what they cost.
        if crate::unattended() || std::env::var_os("RRBTD6_NO_PICTURES").is_some() {
            return Show { stop, thread: None };
        }
        let (root, stopped) = (root.to_owned(), stop.clone());
        let thread = std::thread::Builder::new().name("pictures".into()).spawn(move || {
            let (mut picker, mut shown, mut slot, mut last) = (Picker::new(&root), Vec::new(), 0, None);
            while !stopped.load(Ordering::Relaxed) {
                let began = Instant::now();
                let stage = crate::ui::working_stage();
                if let Some(s) = &stage {
                    let about = what(s);
                    if picker.change(&mut shown, &mut slot, s, last != Some(about)) {
                        last = Some(about);
                        crate::ui::pictures(shown.clone());
                    }
                }
                let until = Instant::now() + EACH.max(began.elapsed() * 50);
                // (A step about something else gets its pictures at once.)
                while Instant::now() < until && !stopped.load(Ordering::Relaxed) && crate::ui::working_stage().map(|s| what(&s)) == stage.as_deref().map(what) {
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        }).ok();
        Show { stop, thread }
    }
}

impl Drop for Show {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        crate::ui::preparing(false);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn png(file: &Path, w: u32, h: u32, color: png::ColorType, at: impl Fn(u32, u32) -> Vec<u8>) {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let mut e = png::Encoder::new(std::fs::File::create(file).unwrap(), w, h);
        e.set_color(color);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&(0..w * h).flat_map(|i| at(i % w, i / w)).collect::<Vec<_>>()).unwrap();
    }

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rusttd6-pictures-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A picture of stripes `n` apart, so that none is like another, written at `at` seconds.
    fn picture(d: &Path, name: &str, n: u32, at: u64) -> PathBuf {
        let file = d.join(format!("{name}.png"));
        png(&file, 64, 64, png::ColorType::Rgb, |x, _| vec![if x / n % 2 == 0 { 250 } else { 20 }, 90, 90]);
        std::fs::File::options().write(true).open(&file).unwrap().set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(at)).unwrap();
        file
    }

    fn text(d: &Path, english: &[(&str, &str)]) {
        std::fs::create_dir_all(d.join("text")).unwrap();
        std::fs::write(d.join("text/English.xml"), english.iter().map(|(id, name)| format!("<T id=\"{id}\">{name}</T>")).collect::<String>()).unwrap();
    }

    // What a change costs, on real files: RRBTD6_WINDOW_ART=<local_extracted>, in a release build.
    #[test]
    fn a_change_costs_little() {
        let Some(art) = std::env::var_os("RRBTD6_WINDOW_ART") else { return };
        let (mut picker, mut shown, mut slot) = (Picker::new(Path::new(&art)), Vec::new(), 0);
        for stage in ["Preparing towers", "Preparing heroes and more towers", "Preparing maps", "Preparing upgrades", "Preparing bloons and bosses", "Preparing effects", "Preparing sounds",
            "Preparing menus", "Packing large files"] {
            let (mut worst, began) = (Duration::ZERO, Instant::now());
            let mut names = Vec::new();
            for n in 0..20 {
                let one = Instant::now();
                assert!(picker.change(&mut shown, &mut slot, stage, n == 0), "{stage}");
                worst = worst.max(one.elapsed());
                names.push(shown.last().unwrap().name.clone());
            }
            println!("{stage}: {:?} each, at most {worst:?}; {}", began.elapsed() / 20, names[..6].join(", "));
        }
    }

    // Each tower, hero, boss, bloon and map has a picture with a name, in a finished install: RRBTD6_WINDOW_ART=<local_extracted>.
    #[test]
    fn everything_has_its_picture_in_real_data() {
        let Some(art) = std::env::var_os("RRBTD6_WINDOW_ART").map(PathBuf::from) else { return };
        let mut picker = Picker::new(&art);
        picker.learn();
        let has = |k: Kind| picker.portraits(k).into_iter().map(|p| p.1).collect::<HashSet<_>>();
        let (towers, heroes, bosses, bloons, maps) = (has(Kind::Tower), has(Kind::Hero), has(Kind::Boss), has(Kind::Bloon), has(Kind::Map));
        let missing: Vec<&str> = TOWERS.iter().map(|t| t.0).filter(|t| !towers.contains(*t)).chain(HEROES.iter().copied().filter(|h| !heroes.contains(*h)))
            .chain(BOSSES.iter().copied().filter(|b| !bosses.contains(*b))).chain(BLOONS.iter().map(|b| b.0).filter(|b| !bloons.contains(*b))).collect();
        assert!(missing.is_empty(), "{missing:?}");
        let images = listed(&art.join("sprites/MapImages")).into_iter().filter(|f| f.0.extension().is_some_and(|e| e == "png")).count();
        assert_eq!(maps.len(), images);
        let all: Vec<_> = [Kind::Tower, Kind::Hero, Kind::Boss, Kind::Bloon, Kind::Map].into_iter().flat_map(|k| picker.portraits(k)).collect();
        let bad: Vec<_> = all.iter().step_by(7).filter(|p| picker.draw(&From::Portrait(p.2.clone())).is_none()).map(|p| &p.2).collect();
        assert!(bad.is_empty(), "{bad:?}");
        println!("{} pictures: {}", all.len(), all.iter().step_by(29).map(|p| &p.0[..]).collect::<Vec<_>>().join(", "));
    }

    #[test]
    fn a_step_shows_what_it_is_about() {
        for s in ["Preparing maps", "Reading map mechanics", "Preparing map objects"] {
            assert_eq!(what(s), What::Of(&[Kind::Map]));
        }
        assert_eq!(["Preparing towers", "Preparing tower animations"].map(what), [What::Of(&[Kind::Tower]); 2]);
        assert_eq!(["Preparing heroes and more towers", "Preparing hero skins"].map(what), [What::Of(&[Kind::Hero, Kind::Tower]); 2]);
        assert_eq!(what("Preparing bloons and bosses"), What::Of(&[Kind::Bloon, Kind::Boss]));
        assert_eq!(["Preparing upgrades", "Preparing effects", "Preparing sounds", "Preparing the main menu", "Preparing the profile page"].map(what), [What::Icons, What::Effects, What::Sounds, What::Menus, What::Menus]);
        assert_eq!(["Preparing sprites and fonts", "Preparing the texts", "Packing large files", "Packing textures", "Preparing the game's numbers"].map(what), [ANYTHING; 5]);
    }

    #[test]
    fn a_portrait_is_called_after_its_upgrade_or_level() {
        let of = |o: &str, f: &str| portrait(o, f).map(|(k, id, level)| (k, id, level.unwrap_or(0)));
        for (owner, file, kind, id, level) in [("DartMonkey", "000-DartMonkey", Kind::Tower, "DartMonkey", 0), ("DartMonkey", "400-DartMonkey", Kind::Tower, "Juggernaut", 0), ("DartMonkey", "050-DartMonkey", Kind::Tower, "Plasma Monkey Fan Club", 0),
            ("Skywarden", "001-SkyWarden", Kind::Tower, "Shatterpoint", 0), ("New", "005-New", Kind::Tower, "New", 0), ("EngineerMonkey", "Paragon - MasterBuilder", Kind::Tower, "EngineerMonkey Paragon", 0),
            ("Quincy", "QuincyPortrait", Kind::Hero, "Quincy", 0), ("Quincy", "QuincyPortraitLvl10", Kind::Hero, "Quincy", 10)] {
            assert_eq!(of(owner, file), Some((kind, id.to_owned(), level)), "{file}");
        }
        assert!(["Marine", "220-MonkeyAce", "900-MonkeyAce", "MonkeyAcePortraitSunGod"].iter().all(|f| of("MonkeyAce", f).is_none()));
        assert_eq!(["MapSelectRakeButton", "MapSelectQuarryMapButton", "MapSelectInfernal", "MapSelectMonkeyMeadowButton", "_borders"].map(map_id), [Some("Rake"), Some("Quarry"), Some("Infernal"), Some("Tutorial"), None]);
        assert!(TOWERS.iter().all(|t| t.1.split('|').count() == 15));
    }

    #[test]
    fn the_upgrades_step_shows_only_upgrades() {
        let d = std::env::temp_dir().join(format!("rrbtd6_icons_{}", std::process::id()));
        let icons = d.join("ui/upgrades");
        std::fs::create_dir_all(&icons).unwrap();
        for f in ["AcidPoolUpgradeIcon.png", "ShootyTurret.png"] {
            std::fs::write(icons.join(f), b"x").unwrap();
        }
        let mut p = Picker::new(&d);
        p.names = [("AcidPool", "Acid Pool"), ("ShootyTurret", "Shooty Turret")].map(|(i, n)| (key(i), n.to_owned())).into();
        let names: Vec<_> = p.all(What::Icons).into_iter().map(|a| a.name).collect();
        std::fs::remove_dir_all(&d).unwrap();
        assert_eq!(names, ["Acid Pool"]);
    }

    #[test]
    fn effects_and_sounds_are_named_after_what_they_belong_to() {
        let known: HashMap<String, String> = [("Quincy", "Quincy"), ("RingOfFire", "Ring of Fire"), ("BeastHandler", "Beast Handler"), ("intheloop", "In The Loop"), ("Lych", "Lych")].map(|(k, v)| (key(k), v.into())).into();
        for (id, name) in [("RingOfFireBurstLarger", Some("Ring of Fire")), ("sub_RingOfFire2", Some("Ring of Fire")), ("map_intheloop_12", Some("In The Loop")), ("map_other_1", None), ("ExplosionMedium", None), ("Lychee", None)] {
            assert_eq!(effect_owner(id, &known).as_deref(), name, "{id}");
        }
        for (id, name) in [("PlaceQuincy", Some("Quincy")), ("BfbWarningQuincyWolf02", Some("Quincy")), ("Activated3QuincyVO01", Some("Quincy")), ("SelectAltQuincy01", Some("Quincy")),
            ("PlaceBeastHandlerFishSmall01", Some("Beast Handler")), ("BossLychSpawn", Some("Lych")), ("MusicDarkA", None), ("UIPick", None)] {
            assert_eq!(sound_owner(id, &known).as_deref(), name, "{id}");
        }
    }

    #[test]
    fn the_fullest_square_of_a_sheet_is_shown_and_see_through_parts_are_the_boxs_colour() {
        let d = folder("square");
        let red = |on: bool| if on { vec![200, 0, 0] } else { vec![0, 0, 0] };
        // Only the left half used; one quarter; all but a quarter.
        png(&d.join("a.png"), 256, 128, png::ColorType::Rgb, |x, _| red(x < 128));
        assert_eq!(load_png(&d.join("a.png")).unwrap().square(), (0, 0, 128));
        png(&d.join("b.png"), 128, 128, png::ColorType::Rgb, |x, y| red(x < 64 && y >= 64));
        assert_eq!(load_png(&d.join("b.png")).unwrap().square(), (0, 64, 64));
        png(&d.join("c.png"), 128, 128, png::ColorType::Rgb, |x, y| red(x < 64 || y >= 64));
        assert_eq!(load_png(&d.join("c.png")).unwrap().square().2, 64);
        png(&d.join("d.png"), 1200, 600, png::ColorType::Rgba, |x, _| vec![200, 0, 0, if x < 150 { 255 } else { 0 }]);
        let i = load_png(&d.join("d.png")).unwrap();
        assert_eq!((i.w, i.h), (1200, 600));
        let p = i.scaled((0, 0, 600), SIDE, BACK);
        assert_eq!((p.len(), p[10], p[SIDE - 1]), (SIDE * SIDE, [200, 0, 0], BACK));
        png(&d.join("e.png"), 2208, 1104, png::ColorType::Grayscale, |_, _| vec![9]);
        let i = load_png(&d.join("e.png")).unwrap();
        assert_eq!((i.w, i.h, &i.rgba[..4]), (1104, 552, &[9, 9, 9, 255][..]));
        // A small one gets larger smoothly.
        png(&d.join("f.png"), 2, 2, png::ColorType::Grayscale, |x, _| vec![x as u8 * 200]);
        let p = load_png(&d.join("f.png")).unwrap().scaled((0, 0, 2), 8, BACK);
        assert!(p[..8].windows(2).all(|w| w[0][0] <= w[1][0]) && p[0][0] == 0 && p[7][0] == 200);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_packed_texture_is_read_at_the_size_that_is_needed() {
        let d = folder("bct");
        let bct = |format: u32, block: &[u8], sizes: &[u32]| {
            let mut out = b"RBCT".to_vec();
            for v in [1, format, sizes[0], sizes[0], sizes.len() as u32] { out.extend(v.to_le_bytes()); }
            let blocks = |s: u32| (s.div_ceil(4) * s.div_ceil(4)) as usize;
            for s in sizes { for v in [*s, *s, (blocks(*s) * block.len()) as u32] { out.extend(v.to_le_bytes()); } }
            for s in sizes { out.extend(block.repeat(blocks(*s))); }
            out
        };
        // Red and blue, a row each of the four colours between them.
        let colour = [0x00, 0xF8, 0x1F, 0x00, 0b0000_0000, 0b0101_0101, 0b1010_1010, 0b1111_1111];
        std::fs::write(d.join("a.bct"), bct(1, &colour, &[1024, 512, 256])).unwrap();
        let i = load(&d.join("a.png")).unwrap();
        assert_eq!((i.w, i.h), (512, 512));
        assert_eq!([0, 1, 2, 3].map(|y| i.rgba[y * 512 * 4..][..4].to_vec()), [[255, 0, 0, 255], [0, 0, 255, 255], [170, 0, 85, 255], [85, 0, 170, 255]]);
        // DXT5: alpha 200 for the first pixel, 0 for all others.
        let alpha = [200, 0, 0b0100_1000, 0b1001_0010, 0b0010_0100, 0b0100_1001, 0b1001_0010, 0b0010_0100];
        std::fs::write(d.join("b.bct"), bct(5, &[&alpha[..], &colour[..]].concat(), &[8])).unwrap();
        let i = load(&d.join("b.png")).unwrap();
        assert_eq!([0, 1, 5].map(|n| i.rgba[n * 4 + 3]), [200, 0, 0]);
        // Cut off, or something else.
        let whole = std::fs::read(d.join("a.bct")).unwrap();
        for bad in [&whole[..20], &whole[..60], &whole[..whole.len() / 2], b"not a texture at all, just words in a file"] {
            std::fs::write(d.join("c.bct"), bad).unwrap();
            assert!(load(&d.join("c.png")).is_none());
        }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_damaged_half_written_or_missing_file_is_skipped() {
        let d = folder("damaged");
        text(&d, &[("DartMonkey", "Dart Monkey"), ("BombShooter", "Bomb Shooter"), ("Quincy", "Quincy")]);
        let whole = std::fs::read(picture(&d, "ui/portraits/DartMonkey/000-DartMonkey", 5, 1000)).unwrap();
        let bad = picture(&d, "ui/portraits/BombShooter/000-BombShooter", 6, 2000);
        for bytes in [&whole[..whole.len() / 2], &whole[..20], b"", b"not a picture"] {
            std::fs::write(&bad, bytes).unwrap();
            assert!(load(&bad).is_none());
            let mut picker = Picker::new(&d);
            assert_eq!([0, 1].map(|_| picker.next("Preparing towers", &[]).unwrap().name), ["Dart Monkey", "Dart Monkey"]);
        }
        // Whole by now.
        let mut picker = Picker::new(&d);
        assert_eq!(picker.next("Preparing towers", &[]).unwrap().name, "Dart Monkey");
        picture(&d, "ui/portraits/BombShooter/000-BombShooter", 6, 3000);
        assert_eq!(picker.next("Preparing towers", &[]).unwrap().name, "Bomb Shooter");
        std::fs::write(&bad, b"").unwrap();
        std::fs::create_dir_all(d.join("audio")).unwrap();
        std::fs::write(d.join("audio/PlaceQuincy.ogg"), b"OggS and nothing more").unwrap();
        // None of the step's: another one. Nothing at all, or no names yet: no picture.
        for stage in ["Preparing maps", "Preparing sounds", "Preparing menus", "Preparing effects", "Preparing upgrades"] {
            assert_eq!(Picker::new(&d).next(stage, &[]).unwrap().name, "Dart Monkey", "{stage}");
        }
        assert!(Picker::new(&d.join("nowhere")).next("Preparing maps", &[]).is_none());
        std::fs::remove_file(d.join("text/English.xml")).unwrap();
        assert!(Picker::new(&d).next("Preparing towers", &[]).is_none());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn three_are_shown_and_one_changes_at_a_time_each_tower_in_turn() {
        let d = folder("three");
        text(&d, &[("X", "A &amp; B"), ("Level", "Level"), ("Quincy", "Quincy"), ("Sauda", "Sauda"), ("Adora", "Adora"), ("Ezili", "Ezili"), ("Rake", "Rake"), ("Logs", "Logs"), ("-", "-")]);
        assert_eq!({ let mut p = Picker::new(&d); p.learn(); p.named("", "Main menu") }, "Main menu");
        for (i, id) in ["Quincy", "Sauda", "Adora"].iter().enumerate() {
            let i = i as u32;
            picture(&d, &format!("ui/portraits/{id}/{id}Portrait"), 3 + i, 1000 + i as u64);
            picture(&d, &format!("ui/portraits/{id}/{id}PortraitLvl20"), 10 + i, 2000 + i as u64);
        }
        // (Its portraits aren't there yet; Quincy's are.)
        picture(&d, "sprites/MonkeyIcons/EziliIcon", 7, 500);
        picture(&d, "sprites/MonkeyIcons/QuincyIcon", 8, 5000);
        let (mut picker, mut shown, mut slot) = (Picker::new(&d), Vec::new(), 0);
        let stage = "Preparing heroes and more towers";
        let mut change = |stage: &str, other| { assert!(picker.change(&mut shown, &mut slot, stage, other)); shown.iter().map(|p| p.name.clone()).collect::<Vec<_>>() };
        assert_eq!(change(stage, true), ["Adora, Level 20", "Sauda, Level 20", "Quincy, Level 20"]);
        assert_eq!(change(stage, false), ["Ezili", "Sauda, Level 20", "Quincy, Level 20"]);
        assert_eq!(change(stage, false), ["Ezili", "Adora", "Quincy, Level 20"]);
        assert_eq!(change(stage, false), ["Ezili", "Adora", "Sauda"]);
        // A step with fewer than three of its own: others beside them, and never fewer than three.
        picture(&d, "sprites/MapImages/MapSelectRakeButton", 9, 100);
        picture(&d, "sprites/MapImages/MapSelectLogsButton", 15, 99);
        let now = change("Preparing maps", true);
        assert!(now.len() == 3 && now[..2] == ["Rake", "Logs"], "{now:?}");
        assert!((0..9).all(|_| { let n = change("Preparing maps", false); n.len() == 3 && n[0] != n[1] && n[1] != n[2] && n[0] != n[2] }));
        assert_eq!(read_names(&d)["x"], "A & B");
        // The player's language comes later than English.
        assert_eq!(picker.named("Quincy", ""), "Quincy");
        std::fs::write(d.join("text/German.xml"), "<T id=\"Quincy\">Quincy der Bogner</T><T id=\"X\"></T>").unwrap();
        std::fs::write(d.join("settings.json"), r#"{"language":15}"#).unwrap();
        std::fs::write(d.join("text/languages.json"), r#"{"languages":[{"id":15,"table":"German","font":"Latin"}]}"#).unwrap();
        picker.learn();
        assert_eq!(picker.named("Quincy", ""), "Quincy der Bogner");
        assert!(three(&d, stage).len() == 3 && read_names(&d)["x"] == "A & B");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn an_earlier_steps_pictures_stay_until_there_are_others() {
        let d = folder("stay");
        text(&d, &[("Rake", "Rake"), ("Logs", "Logs"), ("Mesa", "Mesa"), ("Quad", "Quad")]);
        for (i, id) in ["Rake", "Logs", "Mesa"].iter().enumerate() {
            picture(&d, &format!("sprites/MapImages/MapSelect{id}Button"), 3 + i as u32, 1000);
        }
        let (mut picker, mut shown, mut slot) = (Picker::new(&d), Vec::new(), 0);
        assert!(picker.change(&mut shown, &mut slot, "Preparing maps", true) && shown.len() == 3);
        std::fs::remove_dir_all(d.join("sprites")).unwrap();
        assert!(!picker.change(&mut shown, &mut slot, "Preparing sounds", true) && shown.len() == 3);
        picture(&d, "sprites/MapImages/MapSelectQuadButton", 9, 1000);
        assert!(picker.change(&mut shown, &mut slot, "Preparing sounds", true) && shown.len() == 3 && shown[0].name == "Quad" && slot == 1);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_blur_is_no_picture_but_a_bolt_is() {
        let of = |f: &dyn Fn(usize, usize) -> [u8; 3]| (0..SIDE * SIDE).map(|i| f(i % SIDE, i / SIDE)).collect::<Vec<_>>();
        let away = |x: usize, y: usize| ((x as f32 - 138.0).powi(2) + (y as f32 - 138.0).powi(2)).sqrt();
        // A soft white glow, a soft coloured one, a white disc, a flat shape, nothing but one colour.
        for colour in [[255.0; 3], [255.0, 220.0, 40.0]] {
            assert!(!clear(&of(&|x, y| { let a = (1.0 - away(x, y) / 138.0).clamp(0.0, 1.0); std::array::from_fn(|c| (DARK[c] as f32 * (1.0 - a) + colour[c] * a) as u8) })));
        }
        assert!(!clear(&of(&|x, y| if away(x, y) < 100.0 { [255; 3] } else { DARK })));
        assert!(!clear(&of(&|x, _| if x / 12 % 2 == 0 { [250, 0, 120] } else { DARK })));
        assert!(!clear(&of(&|_, _| [255; 3])));
        assert!(clear(&of(&|x, y| if (x + y) / 12 % 3 == 0 { DARK } else if x / 12 % 2 == 0 { [250, 220, 20] } else { [200, 20, 30] })));
    }

    #[test]
    fn a_portrait_fills_its_square() {
        let d = folder("centred");
        // 20 x 40 in a corner; a picture without see-through parts is cut to its middle.
        png(&d.join("a.png"), 100, 100, png::ColorType::Rgba, |x, y| vec![200, 0, 0, if x < 20 && y < 40 { 255 } else { 0 }]);
        let i = load_png(&d.join("a.png")).unwrap().centred();
        assert_eq!((i.w, i.h), (42, 42));
        let at = |x: usize, y: usize| i.rgba[(y * 42 + x) * 4 + 3];
        assert_eq!([at(21, 21), at(11, 1), at(30, 40), at(10, 21), at(31, 21), at(21, 0)], [255, 255, 255, 0, 0, 0]);
        png(&d.join("b.png"), 100, 60, png::ColorType::Rgb, |x, _| vec![x as u8, 0, 0]);
        let i = load_png(&d.join("b.png")).unwrap().centred();
        assert_eq!((i.w, i.h, i.rgba[0]), (60, 60, 20));
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_menu_is_a_sheet_of_its_parts() {
        let d = folder("menus");
        for i in 0..9 {
            png(&d.join(format!("sprites/MapMedals/m{i}.png")), 40, 30, png::ColorType::Rgba, |x, y| vec![250, (x * 6) as u8, (y * 8 + i) as u8, 255]);
        }
        let all = three(&d, "Preparing menus");
        assert_eq!(all.iter().map(|p| &p.name[..]).collect::<Vec<_>>(), ["Map medals"]);
        let at = |x: usize, y: usize| all[0].rgba[(y * SIDE + x) * 4..][..3].to_vec();
        assert_eq!((at(34, 34)[0], at(SIDE - 34, SIDE - 34), at(0, 0)), (250, DARK.to_vec(), BACK.to_vec()));
        std::fs::remove_dir_all(d).unwrap();
    }
}
