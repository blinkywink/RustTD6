//! The single-player Custom Match screen's card (ours, DEVIATIONS.md): an overview of the match being set up, in
//! ChallengeRulesUI's look (its blue panel and insets, start values, rules; ChallengeRulesIcons) with
//! DailyChallengeUI's map, and the buttons that edit, continue or start it. Nodes on the difficulty
//! screen, made anew when the setup or the window changes.
use crate::list_scroll::{List, Lists};
use crate::uitree::Node;
use macroquad::prelude::*;
use rrbtd6_coop::{CHOSEN_HERO, Challenge, REMOVABLE_DISABLED};
use std::collections::HashMap;

pub const NAME: &str = "CustomCard";
/// What can be pressed on it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Press { Edit, Continue, Start }
const PRESSES: [(Press, &str); 3] = [(Press::Edit, "EditMatch"), (Press::Continue, "ContinueMatch"), (Press::Start, "StartMatch")];

/// A tower or hero the player can have: id, its icon, hero, its card's frame (Primary, Hero...).
pub struct Tower { pub id: String, pub icon: String, pub hero: bool, pub set: &'static str }
pub struct Mod { pub name: String, pub sprite: String }
/// The mode's own start values (game.json).
#[derive(Clone, Copy, Debug, Default)]
pub struct Start { pub cash: f64, pub lives: f64, pub start: i64, pub end: i64 }

/// What the card shows.
pub struct Setup<'a> {
    pub rules: &'a Challenge,
    pub map_name: String,
    pub map_sprite: String,
    /// BTD6's difficulty (Easy, Medium, Hard) and "Hard - Half Cash" in the player's language.
    pub difficulty: String,
    pub mode_text: String,
    pub stock: Start,
    pub towers: Vec<Tower>,
    pub mods: Vec<Mod>,
    /// The boss's picture.
    pub boss_sprite: Option<String>,
    /// The preset this setup is.
    pub preset: Option<String>,
    /// The saved Custom match's round, as Continue shows it.
    pub saved: Option<String>,
}

/// A rule that isn't the standard one: its icon, name and value ("" where the icon says it all).
#[derive(Clone, Debug, PartialEq)]
pub struct Rule { pub icon: &'static str, pub label: String, pub value: String }

type Loc = HashMap<String, String>;
fn t(loc: &Loc, key: &str, english: &str) -> String { loc.get(key).cloned().unwrap_or_else(|| english.to_owned()).trim().trim_end_matches(':').to_owned() }

/// 1,234,567 (the game's N0).
pub fn grouped(v: i64) -> String {
    let s = v.unsigned_abs().to_string();
    let mut out = if v < 0 { "-".to_owned() } else { String::new() };
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) { out.push(','); }
        out.push(c);
    }
    out
}

/// The rules that differ from the standard, in the Challenge Editor's order. Cash, lives and rounds have
/// their own places on the card, as the boss has.
pub fn rules(c: &Challenge, loc: &Loc) -> Vec<Rule> {
    let mut out = Vec::new();
    let mut add = |icon, label: String, value: String| out.push(Rule { icon, label, value });
    // (ChallengeEditor's own field: this name, and the lives' icon.)
    if c.max_lives > 0 { add("LivesIcon", t(loc, "EditorMaxLives", "Max Lives"), grouped(c.max_lives)); }
    if c.max_towers >= 0 { add("MaxMonkeysIcon", t(loc, "EditorMaxMonkeys", "Max Monkeys"), grouped(c.max_towers as i64)); }
    if c.max_paragons >= 0 { add("ParagonLimitIcon", t(loc, "Max Paragons", "Max Paragons"), c.max_paragons.to_string()); }
    let amount = |dollar: &str| if c.special_amount > 0 { format!("{dollar}{}", grouped(c.special_amount)) } else { String::new() };
    match c.special {
        1 => add("LeastCashIcon", t(loc, "Least Cash No Colon", "Least Cash"), amount("$")),
        2 => add("LeastTiersIcon", t(loc, "Least Tiers No Colon", "Least Tiers"), amount("")),
        _ => {}
    }
    for (v, up, down, key, english) in [
        (c.bloon_speed, "FasterBloonsIcon", "SlowerBloonsIcon", "EditorBloonSpeed", "Bloon Speed"),
        (c.moab_speed, "FasterMoabIcon", "SlowerMoabIcon", "EditorMoabSpeed", "Moab Speed"),
        (c.boss_speed, "FasterBossIcon", "SlowerBossIcon", "BossSpeed", "Boss Speed"),
        (c.bloon_health, "CeramicIncreaseHPIcon.png", "CeramicDecreaseHPIcon", "EditorCeramicHealth", "Ceramic Health"),
        (c.moab_health, "MoabBoostIcon", "MoabDecreaseHPIcon", "EditorMoabHealth", "Moab Health"),
        (c.boss_health, "BossBoostIcon", "BossDecreaseHPIcon", "BossHealth", "Boss Health"),
        (c.regrow_rate, "RegrowRateIncreaseIcon", "RegrowRateDecreaseIcon", "EditorRegrowSpeed", "Regrow Rate"),
        (c.ability_cooldown, "AbilityCooldownReductionIncreaseIcon", "AbilityCooldownReductionDecreaseIcon", "EditorAbilityCooldown", "Ability Cooldown Rate"),
    ] {
        if v != 100 { add(if v > 100 { up } else { down }, t(loc, key, english), format!("{v}%")); }
    }
    if c.removable_cost != 100 {
        let value = match c.removable_cost { 0 => t(loc, "Free", "Free"), v if v >= REMOVABLE_DISABLED => t(loc, "Disabled", "Disabled"), v => format!("{v}%") };
        add(if c.removable_cost > 100 { "RemovableCostIncreaseIcon" } else { "RemovableCostDecreaseIcon" }, t(loc, "EditorRemovableCost", "Removable Cost Rate"), value);
    }
    for (on, icon, key, english) in [
        (c.all_camo, "AllCamoIcon", "EditorAllCamo", "All Camo"), (c.all_regen, "AllRegenIcon", "EditorAllRegrow", "All Regrow"),
        (c.all_fortified, "BloonTypeFortifiedBtnOn", "Fortified", "Fortified"),
        (c.disable_mk, "NoKnowledgeIcon", "NoMonkeyKnowledge", "No Monkey Knowledge"),
        (c.disable_selling, "SellingDisabledIcon", "Selling Disabled", "Selling Disabled"),
        (c.disable_powers, "PowersDisabledIcon", "Powers Disabled", "Powers Disabled"),
        (c.disable_instas && !c.disable_powers, "NoInstaMonkeys", "NoInstaMonkeys", "No Insta Monkeys"),
        (c.no_continues, "NoContinuesIcon", "No Continues", "No Continues"),
        (c.disable_double_cash, "NoDoubleCashIcon", "NoDoubleCash", "No Double Cash"),
        (c.disable_fast_track, "FastTrackDisabledIcon", "NoFastTrack", "No Fast Track"),
    ] {
        if on { add(icon, t(loc, key, english), String::new()); }
    }
    // (A boss brings its own round set.)
    if let Some(set) = c.round_sets.iter().find(|s| crate::boss_event::family(s).is_none()) {
        add("CustomRoundIcon", t(loc, "Custom Rounds", "Custom Rounds"), crate::spaced(set.strip_suffix("RoundSet").unwrap_or(set)));
    }
    out
}

/// A tower the player can have, with what it is limited to.
#[derive(Clone, Debug, PartialEq)]
pub struct Portrait { pub icon: String, pub set: &'static str, pub max: i32, pub path: String }

/// The heroes and towers to choose from and their limits, with the heading; None while all can be had without limits.
/// VERIFIED-DECOMP 58.2 ChallengeRulesScreen.DisplayTowers @0x180c99cd0: a model's displayIncludedTowers (true unless the
/// challenge's own data says otherwise, DailyChallengeModel.SetDefaults @0x1813e0cb0) lists GetAvailableTowers @0x1813dd6e0, those
/// with max -1 or above 0, and none that is excluded; with the chosen hero, or more than nine heroes, one card for any hero
/// stands first and no hero by itself.
pub fn portraits(c: &Challenge, towers: &[Tower], loc: &Loc) -> Option<(String, Vec<Portrait>)> {
    if c.towers.is_empty() { return None; }
    let find = |id: &str| c.towers.iter().find(|x| x.tower == id && x.max != 0);
    let chosen = find(CHOSEN_HERO).is_some();
    let all = |hero: bool| towers.iter().filter(move |t| t.hero == hero && t.id != CHOSEN_HERO);
    let heroes: Vec<_> = all(true).filter(|t| find(&t.id).is_some())
        .map(|t| Portrait { icon: t.icon.clone(), set: t.set, max: -1, path: String::new() }).collect();
    let have: Vec<_> = all(false).filter_map(|t| find(&t.id).map(|x| (t, x))).map(|(t, x)| {
        let path = if x.blocked == [0; 3] { String::new() } else { x.blocked.map(|b| (5 - b.min(5)).to_string()).join("-") };
        Portrait { icon: t.icon.clone(), set: t.set, max: x.max, path }
    }).collect();
    if chosen && have.len() == all(false).count() && have.iter().all(|p| p.max < 0 && p.path.is_empty()) { return None; }
    let mut out = if chosen || heroes.len() > 9 { vec![Portrait { icon: ANY_HERO.into(), set: "Hero", max: -1, path: String::new() }] } else { heroes };
    out.extend(have);
    Some((t(loc, "Monkeys Available:", "Monkeys Available"), out))
}
const ANY_HERO: &str = "AllHeroesIcon";

/// Cash, lives and rounds as the match starts (game/challenge.rs apply_mode): icon, label, value, whether a rule sets it.
pub fn start_values(c: &Challenge, m: Start, loc: &Loc) -> [(&'static str, String, String, bool); 4] {
    let cash = if c.cash >= 0 { c.cash } else { m.cash as i64 };
    let lives = if c.lives > 0 { c.lives } else { m.lives as i64 };
    let lives = if c.max_lives > 0 { lives.min(c.max_lives) } else { lives };
    let start = if c.start_round >= 0 { c.start_round.max(1) as i64 } else { m.start };
    let end = if c.end_round >= 0 { (c.end_round as i64).max(start) }
        else if let Some(last) = c.boss.as_ref().and_then(|b| b.rounds.iter().max()) { m.end.max((*last).max(0) as i64 + 21) } else { m.end };
    [("CoinIcon", t(loc, "EditorStartingCash", "Starting Cash"), format!("${}", grouped(cash)), c.cash >= 0),
     ("LivesIcon", t(loc, "EditorStartingLives", "Starting Lives"), grouped(lives), c.lives > 0 || lives != m.lives as i64),
     ("StartRoundIconSmall", t(loc, "EditorStartRound", "Start Round"), start.to_string(), c.start_round >= 0),
     ("EndRoundIconSmall", t(loc, "EditorEndRound", "End Round"), end.to_string(), c.end_round >= 0)]
}

// SECTION: the nodes

const PAPER: Vec2 = vec2(3700.0, 1790.0);
/// The panel's inside: left, right, top and bottom of what is under the banner.
const INNER: (f32, f32, f32, f32) = (-1766.0, 1766.0, 536.0, -811.0);
const GAP: f32 = 34.0;
const TITLE_H: f32 = 84.0;
/// ChallengeRulesUI's own colours: the start values' panels, and a rule's.
const CELL: Color = Color::new(0.2627, 0.4353, 0.6588, 1.0);
const ROW: Color = Color::new(0.2196, 0.3647, 0.5529, 1.0);
/// A value a rule sets.
const SET: Color = Color::new(1.0, 0.86, 0.16, 1.0);
/// The map's place, the same whatever is set (DailyChallengeUI's MapImage, 1360 x 876, and its border).
const MAP: Vec2 = vec2(1370.0, 884.0);
/// Between an inset's edge and its rows.
const EDGE: f32 = 14.0;
/// ChallengeRulesUI's Content/Towers, 441.755 high: its cards (237 x 280), the space between them (34), before the first and after
/// the last (56), and the first one's middle below the panel's top. Ours is that panel at this scale.
const TOWERS: f32 = 441.755;
const CARD: Vec2 = vec2(237.0, 280.0);
const CARD_GAP: f32 = 34.0;
const CARD_PAD: f32 = 56.0;
const CARD_Y: f32 = TOWERS / 2.0 + 15.0;
const TOWERS_K: f32 = 320.0 / TOWERS;

/// The parts of BTD6's own screens the card is made with.
#[derive(Default)]
pub struct Kit {
    /// DailyChallengeUI's buttons for a saved game and a new one (720 x 300): a picture, an icon ("Image") and a "Text".
    resume: Option<Node>,
    play: Option<Node>,
    /// ChallengeRulesUI's cards for a tower and for any hero.
    tower: Option<Node>,
    any_hero: Option<Node>,
}
impl Kit {
    pub fn load(root: &std::path::Path) -> Kit {
        let node = |file: &str, paths: [&str; 2]| {
            let n = Node::load(&root.join("ui/prefabs").join(file));
            paths.map(|p| n.as_ref().and_then(|n| n.find(p)).cloned())
        };
        let [resume, play] = node("DailyChallengeUI.json", ["Canvas/DailyChallengeScreen/Content/Buttons/ContinueBtn", "Canvas/DailyChallengeScreen/Content/Buttons/PlayBtn"]);
        const LIST: &str = "Canvas/ChallengeRulesScreen/Content/Towers/TowerScrollRect/TowerContainer/TowerContent";
        let [tower, any_hero] = node("ChallengeRulesUI.json", [&format!("{LIST}/TowerPrefab"), &format!("{LIST}/AnyHeroPrefab")]);
        Kit { resume, play, tower, any_hero }
    }
}
/// A copy of a prefab's node, its middle at `pos` of what it is put into.
fn placed(n: &Node, name: &str, pos: Vec2, scale: f32) -> Node {
    let mut n = n.clone();
    (n.name, n.active) = (name.to_owned(), true);
    (n.rt.amin, n.rt.amax, n.rt.pos, n.rt.scale) = (Vec2::splat(0.5), Vec2::splat(0.5), pos, Vec2::splat(scale));
    n
}

struct Maker<'a> { text: &'a Node, click: Option<crate::ui_sound::Click>, kit: &'a Kit }
impl Maker<'_> {
    fn group(&self, name: &str, pos: Vec2, size: Vec2) -> Node {
        Node::from_json(&serde_json::json!({"name": name, "active": true, "comps": [],
            "rect": {"anchor_min": [0.5, 0.5], "anchor_max": [0.5, 0.5], "pos": [pos.x, pos.y], "size": [size.x, size.y], "pivot": [0.5, 0.5], "scale": [1.0, 1.0]}}))
    }
    fn image(&self, name: &str, sprite: &str, pos: Vec2, size: Vec2, color: Color) -> Node {
        let mut n = self.group(name, pos, size);
        n.img = Node::from_json(&serde_json::json!({"comps": [{"type": "Image", "enabled": true, "sprite": sprite, "m_Type": 1}]})).img;
        if let Some(i) = n.img.as_mut() { i.color = color; }
        n
    }
    fn icon(&self, sprite: &str, pos: Vec2, size: f32) -> Node {
        let mut n = self.image("Icon", sprite, pos, Vec2::splat(size), WHITE);
        if let Some(i) = n.img.as_mut() { i.kind = 0; i.preserve = true; }
        n
    }
    /// `h`: 1 left, 2 centre, 4 right.
    fn label(&self, text: &str, pos: Vec2, size: Vec2, max: f32, h: i64) -> Node {
        let mut n = self.text.clone();
        let g = self.group("Label", pos, size);
        (n.name, n.rt, n.active) = (g.name, g.rt, true);
        n.children.clear();
        if let Some(x) = n.txt.as_mut() { x.text = text.to_owned(); x.auto = true; x.min = 22.0; x.max = max; x.h = h; x.v = 512; x.wrap = false; x.color = WHITE; }
        n
    }
    fn button(&self, name: &str, sprite: &str, text: &str, icon: Option<&str>, pos: Vec2, size: Vec2) -> Node {
        let mut b = self.image(name, sprite, pos, size, WHITE);
        if let Some(i) = b.img.as_mut() { i.kind = 0; }
        b.button = true;
        b.click = self.click.clone();
        let side = if icon.is_some() { size.y * 0.72 } else { 0.0 };
        if let Some(icon) = icon { b.children.push(self.icon(icon, vec2(-size.x * 0.5 + side * 0.78, size.y * 0.02), size.y * 0.86)); }
        b.children.push(self.label(text, vec2(side * 0.58, size.y * 0.05), vec2(size.x * 0.82 - side, size.y * 0.52), size.y * 0.39, 2));
        b
    }
}

/// A part of the right column: a list. Few rules are bars (icon, name, value), more of them and the mods tiles
/// (the icon, its value or name below) that go on sideways, as the towers do.
enum Part { Rules(Vec<Rule>), Monkeys(String, Vec<Portrait>), Mods(String, Vec<(String, String)>), Nothing }
/// How a part is laid out: the cells' size, the rows and columns, and whether it goes on past its window.
#[derive(Clone, Copy, Debug)]
struct Grid { n: usize, bars: bool, cell: Vec2, rows: usize, cols: usize, goes_on: bool, pad: f32, top: f32, end: f32 }
impl Grid {
    /// `n` cells in a window `w` wide.
    fn of(n: usize, w: f32, bars: bool, cell: Vec2, rows: usize) -> Grid {
        let fit = ((w - 2.0 * EDGE) / cell.x + 0.001).floor().max(1.0);
        let goes_on = !bars && n > rows * fit as usize;
        if !goes_on { return Grid { n, bars, cell: vec2((w - 2.0 * EDGE) / fit, cell.y), rows, cols: fit as usize, goes_on, pad: EDGE, top: EDGE, end: EDGE }; }
        // (So wide that the window ends in the middle of one: there's more.)
        let shown = ((w - EDGE) / cell.x - 0.5).floor() + 0.5;
        Grid { n, bars, cell: vec2((w - EDGE) / shown, cell.y), rows, cols: n.div_ceil(rows), goes_on, pad: EDGE, top: EDGE, end: EDGE }
    }
    /// The mods' tiles, in one row whatever else there is: as wide as in a list that goes on, however few they are.
    fn mods(n: usize, w: f32) -> Grid {
        let g = Grid::of(usize::MAX, w, false, vec2(262.0, 206.0), 1);
        let fit = ((w - 2.0 * EDGE) / g.cell.x).floor().max(1.0) as usize;
        Grid { n, cols: n.max(fit), goes_on: n > fit, ..g }
    }
    /// The towers' cards as BTD6 spaces them. (At this size its window ends in the middle of one by itself.)
    fn towers(n: usize, w: f32, rows: usize) -> Grid {
        let cell = (CARD + CARD_GAP) * TOWERS_K;
        let pad = (CARD_PAD - CARD_GAP / 2.0) * TOWERS_K - EDGE;
        let fit = ((w - 2.0 * pad) / cell.x).floor().max(1.0) as usize;
        let goes_on = n > rows * fit;
        let top = CARD_Y * TOWERS_K - cell.y / 2.0;
        Grid { n, bars: false, cell, rows, cols: if goes_on { n.div_ceil(rows) } else { fit }, goes_on, pad, top, end: TOWERS * TOWERS_K - top - cell.y }
    }
    fn height(&self) -> f32 { self.top + self.rows as f32 * self.cell.y + self.end }
}
/// The parts' layouts in `room` for their insets: bars as long as they fit, a further row for a list that goes on where there's
/// room for it. The mods are always one row.
fn arrange(parts: &[Part], w: f32, room: f32) -> Vec<Grid> {
    let mut bars: Vec<bool> = parts.iter().map(|p| match p { Part::Rules(r) => r.len() <= 6, _ => false }).collect();
    let used = |g: &[Grid]| g.iter().map(Grid::height).sum::<f32>();
    let make = |bars: &[bool]| parts.iter().zip(bars).map(|(p, b)| p.grid(w, *b, 1)).collect::<Vec<_>>();
    let mut out = make(&bars);
    for i in (0..parts.len()).rev() {
        let over = used(&out) - room;
        if over <= 0.0 { break; }
        // (Bars that nearly fit stand a little closer.)
        let close = over / out[i].rows as f32;
        if bars[i] && close <= 10.0 { out[i].cell.y -= close; } else { bars[i] = false; out = make(&bars); }
    }
    while let Some(next) = (0..out.len()).filter(|i| out[*i].goes_on && !matches!(parts[*i], Part::Mods(..))).map(|i| { let mut o = out.clone(); o[i] = parts[i].grid(w, false, out[i].rows + 1); o }).find(|o| used(o) <= room) { out = next; }
    out
}
impl Part {
    fn grid(&self, w: f32, bars: bool, rows: usize) -> Grid {
        let (n, tile) = match self {
            Part::Rules(r) => (r.len(), vec2(240.0, 218.0)),
            Part::Monkeys(_, p) => return Grid::towers(p.len(), w, rows),
            Part::Mods(_, m) => return Grid::mods(m.len(), w),
            Part::Nothing => (0, vec2(w, 156.0)),
        };
        if bars { Grid::of(n, w, true, vec2(w / 2.0 - EDGE, 156.0), n.div_ceil(2)) } else { Grid::of(n, w, false, tile, rows) }
    }
    fn title(&self, loc: &Loc) -> String {
        match self { Part::Rules(_) | Part::Nothing => t(loc, "EditorRules", "Rules"), Part::Monkeys(t, _) | Part::Mods(t, _) => t.clone() }
    }
    fn cells(&self, m: &Maker, g: Grid) -> Vec<Node> {
        let c = g.cell;
        // (RulesModDetailsTemplate: the icon over the left end of a dark bar.)
        let bar = |name: String, icon: &str, size: f32, label: &str, value: &str| {
            let mut n = m.group(&name, Vec2::ZERO, c);
            let (x0, x1) = (-c.x / 2.0 + 172.0, c.x / 2.0 - 34.0);
            n.children.push(m.image("Bg", "SmallPanelWhite", vec2(36.0, 0.0), vec2(c.x - 92.0, 124.0), ROW));
            n.children.push(m.icon(icon, vec2(-c.x / 2.0 + 84.0, 0.0), size));
            // (A word, as a round set's name, has more room than a number.)
            let w1 = (x1 - x0) * match value.chars().count() { 0 => 0.0, 1..=8 => 0.32, _ => 0.42 };
            let w = x1 - x0 - if w1 > 0.0 { w1 + 20.0 } else { 0.0 };
            n.children.push(wrapped(m.label(label, vec2(x0 + w / 2.0, 0.0), vec2(w, 108.0), 62.0, 1)));
            if w1 > 0.0 { n.children.push(wrapped(colored(m.label(value, vec2(x1 - w1 / 2.0, 0.0), vec2(w1, 108.0), 68.0, 4), SET))); }
            n
        };
        // (A tile: the icon, and below it a value in yellow or a name.)
        let tile = |name: String, icon: &str, size: f32, text: &str, value: bool| {
            let mut n = m.group(&name, Vec2::ZERO, c);
            n.children.push(m.icon(icon, vec2(0.0, c.y / 2.0 - size / 2.0), size));
            let h = c.y - size - 2.0;
            let number = value && !text.contains(' ');
            let l = m.label(text, vec2(0.0, -c.y / 2.0 + h / 2.0), vec2(c.x - 16.0, h), if number { 56.0 } else { 40.0 }, 2);
            let l = if number { l } else { wrapped(l) };
            n.children.push(if value { colored(l, SET) } else { l });
            n
        };
        match self {
            Part::Rules(r) if g.bars => r.iter().enumerate().map(|(i, r)| bar(format!("Rule{i}"), r.icon, 150.0, &r.label, &r.value)).collect(),
            Part::Rules(r) => r.iter().enumerate().map(|(i, r)| { let named = r.value.is_empty(); tile(format!("Rule{i}"), r.icon, 138.0, if named { &r.label } else { &r.value }, !named) }).collect(),
            Part::Mods(_, mods) => mods.iter().enumerate().map(|(i, (name, sprite))| tile(format!("UsedMod{i}"), sprite, 122.0, &short(name, 28), false)).collect(),
            Part::Nothing => Vec::new(),
            Part::Monkeys(_, p) => p.iter().enumerate().map(|(i, p)| {
                let name = format!("Tower{i}");
                let Some(of) = (if p.icon == ANY_HERO { &m.kit.any_hero } else { &m.kit.tower }) else { return m.group(&name, Vec2::ZERO, c) };
                let mut n = placed(of, &name, Vec2::ZERO, TOWERS_K);
                if let Some(i) = n.img.as_mut() { i.sprite = Some(format!("TowerContainer{}", p.set)); }
                n.set_sprite("Icon", Some(&p.icon));
                n.set_active("ExcludedIcon", false);
                n.set_active("TowerCountIcon", p.max >= 0);
                n.set_text("TowerCountIcon/Text", &p.max.to_string());
                n.set_active("PathNumber", !p.path.is_empty());
                n.set_text("PathNumber", &p.path);
                n
            }).collect(),
        }
    }
    /// The list in its inset, `w` wide and `h` high: its window and its content.
    fn list(&self, m: &Maker, i: usize, g: Grid, (w, h): (f32, f32)) -> Node {
        let mut panel = m.image(&format!("List{i}"), "BlueInsertPanelRound", Vec2::ZERO, vec2(w, h), WHITE);
        if matches!(self, Part::Nothing) {
            panel.children.push(m.label(&crate::lang::ours("No special rules"), Vec2::ZERO, vec2(w - 120.0, 110.0), 76.0, 2));
            return panel;
        }
        let (view, high) = (w - 2.0 * EDGE, h - 12.0);
        let length = if g.goes_on { 2.0 * g.pad + g.cols as f32 * g.cell.x } else { view };
        let mut window = m.group("View", Vec2::ZERO, vec2(view, high));
        window.clip = true;
        // (Unscrolled, its left end is the window's.)
        let mut content = m.group("Content", vec2((length - view) / 2.0, 0.0), vec2(length, high));
        // (A little air over and between the rows, where there's height to spare.)
        let air = if matches!(self, Part::Monkeys(..)) { 0.0 } else { ((h - g.height()) / (g.rows as f32 + 1.0)).clamp(0.0, 20.0) };
        for (i, mut c) in self.cells(m, g).into_iter().enumerate() {
            c.rt.pos = vec2(-length / 2.0 + g.pad + (0.5 + (i % g.cols) as f32) * g.cell.x, h / 2.0 - g.top - air - (0.5 + (i / g.cols) as f32) * g.cell.y - (i / g.cols) as f32 * air);
            content.children.push(c);
        }
        window.children.push(content);
        panel.children.push(window);
        panel
    }
}
fn wrapped(mut n: Node) -> Node { if let Some(t) = n.txt.as_mut() { t.wrap = true; } n }
fn colored(mut n: Node, c: Color) -> Node { if let Some(t) = n.txt.as_mut() { t.color = c; } n }
fn short(s: &str, most: usize) -> String {
    if s.chars().count() <= most { return s.to_owned(); }
    format!("{}...", s.chars().take(most - 2).collect::<String>().trim_end())
}

/// The start values in `rect` (left, top, width, height), two beside each other.
fn start_cells(m: &Maker, s: &Setup, loc: &Loc, (x, y, w, h): (f32, f32, f32, f32)) -> Vec<Node> {
    let gap = 18.0;
    let c = vec2((w - gap) / 2.0, (h - gap) / 2.0);
    start_values(s.rules, s.stock, loc).into_iter().enumerate().map(|(i, (icon, label, value, set))| {
        let at = vec2(x + c.x / 2.0 + (i % 2) as f32 * (c.x + gap), y - c.y / 2.0 - (i / 2) as f32 * (c.y + gap));
        let mut n = m.image(&format!("Start{i}"), "SmallPanelWhite", at, c, CELL);
        let side = (c.y * 0.74).min(190.0);
        n.children.push(m.icon(icon, vec2(-c.x / 2.0 + side * 0.5 + 26.0, 0.0), side));
        let (left, size) = (-c.x / 2.0 + side + 48.0, (c.y * 0.36).min(92.0));
        let tw = c.x / 2.0 - 24.0 - left;
        n.children.push(m.label(&label, vec2(left + tw / 2.0, size * 0.56), vec2(tw, size), size * 0.78, 1));
        let v = m.label(&value, vec2(left + tw / 2.0, -size * 0.62), vec2(tw, size * 1.2), size * 1.05, 1);
        n.children.push(if set { colored(v, SET) } else { v });
        n
    }).collect()
}

/// The whole card for a canvas of this size. `text`: a label of the game's title font; `click`: a button's sound.
pub fn build(s: &Setup, loc: &Loc, canvas: Vec2, text: &Node, click: Option<crate::ui_sound::Click>, kit: &Kit) -> Node {
    let m = &Maker { text, click, kit };
    let mut card = m.group(NAME, Vec2::ZERO, canvas);
    // (Over the card: Back and the title; under it the buttons.)
    let (top, bottom) = (230.0, 440.0);
    let free = vec2(canvas.x - 90.0, canvas.y - top - bottom);
    let k = (free.x / PAPER.x).min(free.y / PAPER.y).min(1.12);
    let mut title = crate::lang::ours("Custom Match");
    if let Some(p) = &s.preset { title = format!("{title}: {}", short(p, 30)); }
    card.children.push(m.label(&title, vec2(0.0, canvas.y / 2.0 - 128.0), vec2(canvas.x - 1200.0, 170.0), 140.0, 2));
    let mut paper = m.image("Paper", "MainBGPanelBlue", vec2(0.0, (bottom - top) / 2.0), PAPER, WHITE);
    paper.rt.scale = Vec2::splat(k);

    // The banner: the difficulty, the map, the mode, and the boss at its right.
    let (x0, x1, y0, y1) = INNER;
    let mid = (x0 + x1) / 2.0;
    paper.children.push(m.image("Banner", "BlueInsertPanelRound", vec2(mid, 695.0), vec2(x1 - x0, 236.0), WHITE));
    paper.children.push(m.icon(&format!("ModeSelect{}Btn", s.difficulty), vec2(x0 + 140.0, 700.0), 310.0));
    let boss_w = if s.rules.boss.is_some() { 1120.0 } else { 0.0 };
    let (tl, tw) = (x0 + 330.0, x1 - x0 - 370.0 - boss_w);
    paper.children.push(m.label(&s.map_name, vec2(tl + tw / 2.0, 745.0), vec2(tw, 116.0), 108.0, 1));
    paper.children.push(m.label(&s.mode_text, vec2(tl + tw / 2.0, 642.0), vec2(tw, 84.0), 72.0, 1));
    if let Some(b) = &s.rules.boss {
        let w = boss_w - 330.0;
        let x = x1 - 300.0 - w / 2.0;
        if let Some(p) = &s.boss_sprite { paper.children.push(m.icon(p, vec2(x1 - 140.0, 705.0), 310.0)); }
        paper.children.push(m.label(&t(loc, &b.family, &crate::spaced(&b.family)), vec2(x, if b.elite { 745.0 } else { 695.0 }), vec2(w, 110.0), 92.0, 4));
        if b.elite { paper.children.push(colored(m.label(&t(loc, "Elite", "Elite"), vec2(x, 642.0), vec2(w, 80.0), 72.0, 4), SET)); }
    }

    let mut parts = Vec::new();
    let r = rules(s.rules, loc);
    if !r.is_empty() { parts.push(Part::Rules(r)); }
    if let Some((title, p)) = portraits(s.rules, &s.towers, loc) { parts.push(Part::Monkeys(title, p)); }
    if !s.mods.is_empty() { parts.push(Part::Mods(t(loc, "Mods", "Mods"), s.mods.iter().map(|m| (m.name.clone(), m.sprite.clone())).collect())); }
    // (The mods have their place at the bottom, whatever else there is.)
    if parts.iter().all(|p| matches!(p, Part::Mods(..))) { parts.insert(0, Part::Nothing); }

    // The map and the start values under it.
    let h = y0 - y1;
    let at = vec2(x0 + MAP.x / 2.0, y0 - MAP.y / 2.0);
    let mut map = m.image("MatchMap", "BrownInsertPanel", at, MAP - 12.0, WHITE);
    map.clip = true;
    let mut picture = m.image("Picture", &s.map_sprite, Vec2::ZERO, vec2(1360.0, 876.0) * (MAP.y / 876.0), WHITE);
    if let Some(i) = picture.img.as_mut() { i.kind = 0; }
    map.children.push(picture);
    paper.children.push(map);
    paper.children.push(m.image("MapBorder", "MapBorder", at, MAP, WHITE));
    paper.children.extend(start_cells(m, s, loc, (x0, y0 - MAP.y - 18.0, MAP.x, h - MAP.y - 18.0)));

    // What is set, beside them: the insets share the height, their rows keep their size.
    let (rx, rw) = (x0 + MAP.x + 44.0, x1 - x0 - MAP.x - 44.0);
    let n = parts.len() as f32;
    let room = h - n * TITLE_H - (n - 1.0) * GAP;
    let grids = arrange(&parts, rw - 2.0 * EDGE, room);
    let fixed: f32 = parts.iter().zip(&grids).filter(|(p, _)| matches!(p, Part::Mods(..))).map(|(_, g)| g.height()).sum();
    let wider = (room - fixed) / (grids.iter().map(Grid::height).sum::<f32>() - fixed);
    let mut y = y0;
    for (i, (p, g)) in parts.iter().zip(grids).enumerate() {
        paper.children.push(m.label(&p.title(loc), vec2(rx + rw / 2.0 + 10.0, y - TITLE_H / 2.0), vec2(rw - 20.0, TITLE_H), 72.0, 1));
        y -= TITLE_H;
        let ph = g.height() * if matches!(p, Part::Mods(..)) { 1.0 } else { wider };
        let mut list = p.list(m, i, g, (rw, ph));
        list.rt.pos = vec2(rx + rw / 2.0, y - ph / 2.0);
        paper.children.push(list);
        y -= ph + GAP;
    }
    card.children.push(paper);

    // The buttons under the panel, side by side in the middle: BTD6's own for a saved game (the daily challenge's), its icon
    // and words changed for Edit Match, and the one beside it that starts.
    let n = if s.saved.is_some() { 3.0 } else { 2.0 };
    // (An icon stands out to the left by so much: the space is between what shows, and so is the row's middle.)
    let (size, gap, out) = (vec2(720.0, 300.0), 45.0, 169.0);
    let all = (n - 1.0) * (out + size.x + gap) + size.x;
    let bk = ((canvas.x - 84.0) / all).min(1.0);
    let at = |i: usize| {
        let icon = if i + 1 < n as usize { out } else { 0.0 };
        vec2((-all / 2.0 + i as f32 * (out + size.x + gap) + icon + size.x / 2.0) * bk, -canvas.y / 2.0 + 235.0)
    };
    let button = |name: &str, of: &Option<Node>, sprite: &str, text: &str, icon: Option<&str>, pos: Vec2| {
        let Some(of) = of else { return m.button(name, sprite, text, icon, pos, size * bk) };
        let mut b = placed(of, name, pos, bk);
        if let Some(icon) = icon { b.set_sprite("Image", Some(icon)); }
        b.set_text("Text", text);
        b
    };
    card.children.push(button("EditMatch", &kit.resume, "BlueBtnLong", &crate::lang::ours("Edit Match"), Some("EditChallengeIcon"), at(0)));
    // (Longer words than the button's own: they begin right of this icon, which is the wider one.)
    if let Some(l) = card.children.last_mut().and_then(|b| b.find_mut("Text")) { l.rt.pos.x += 22.0; l.rt.size.x -= 44.0; }
    if let Some(saved) = &s.saved {
        let mut b = button("ContinueMatch", &kit.resume, "BlueBtnLong", &t(loc, "Continue", "Continue"), Some("SaveGameIcon"), at(1));
        // (The round under it: the same letters, smaller.)
        if let Some(mut round) = b.find("Text").cloned() {
            if let Some(l) = b.find_mut("Text") { l.rt.pos.y += 36.0; l.rt.size.y = 120.0; }
            round.name = "Round".into();
            round.rt.pos.y -= 50.0;
            round.rt.size.y = 84.0;
            if let Some(x) = round.txt.as_mut() { x.text = saved.clone(); x.max = 66.0; x.min = 40.0; x.wrap = false; }
            b.children.push(round);
        }
        card.children.push(b);
    }
    card.children.push(button("StartMatch", &kit.play, "GreenBtnLong", &t(loc, "Start", "Start"), None, at(n as usize - 1)));
    card
}

/// The lists that go on past their window. (ScrollRect's wheel takes a list across back as it's turned down; these go on: below 0.)
fn lists(card: &Node) -> Vec<List> {
    (0..3).filter_map(|i| {
        let view = format!("Paper/List{i}/View");
        let content = format!("{view}/Content");
        let (v, c) = (card.find(&view)?.rt.size.x, card.find(&content)?.rt.size.x);
        (c > v + 0.5).then(|| List { view, content, axis: 0, sensitivity: -100.0, start: (c - v) / 2.0, length: Some(c) })
    }).collect()
}

/// The lists' scrolling this frame: the wheel, a drag, a finger, a controller's right stick. `scale`: window pixels per canvas unit.
pub fn scroll(screen: &mut Node, state: &mut Lists, scale: f32) {
    let Some(card) = screen.find_mut(NAME) else { return };
    let all = lists(card);
    let k = card.find("Paper").map_or(1.0, |p| p.rt.scale.y);
    // (The wheel turned or tilted, whichever more.)
    let mut pointer = crate::list_scroll::Pointer::now();
    let across = if crate::uitree::input_blocked() { 0.0 } else { crate::hud::wheel_across() };
    if across.abs() > pointer.wheel.abs() { pointer.wheel = across; }
    // (Those of ChallengeRulesUI's lists: elastic, and its rules' 100 a notch.)
    state.elastic = true;
    state.update(card, &all, pointer, scale * k, false);
    for l in all {
        // (A controller's hand goes from button to button: to a list as well, where its right stick scrolls.)
        if crate::controller::watching() && !crate::uitree::input_blocked() && let Some(v) = card.find(&l.view) { crate::controller::asked_for(v.screen, v.unclipped_screen, &l.view, None); }
    }
}

/// The button pressed this frame.
pub fn pressed(screen: &Node) -> Option<Press> {
    let card = screen.find(NAME)?;
    // (Every one is asked for: a controller learns from it where it can go.)
    PRESSES.iter().filter(|(_, path)| card.clicked(path)).map(|(p, _)| *p).last()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rrbtd6_coop::ChallengeTower;

    fn tower(id: &str, max: i32, blocked: [u8; 3]) -> ChallengeTower { ChallengeTower { tower: id.into(), max, blocked } }
    fn all() -> Vec<Tower> {
        [(CHOSEN_HERO, true), ("Quincy", true), ("Gwendolin", true), ("Dart", false), ("Tack", false), ("Ice", false), ("Glue", false)]
            .map(|(id, hero)| Tower { id: id.into(), icon: format!("{id}Icon"), hero, set: if hero { "Hero" } else { "Primary" } }).into()
    }
    const HARD: Start = Start { cash: 650.0, lives: 100.0, start: 3, end: 80 };

    #[test]
    fn a_standard_match_has_no_rules() {
        let (c, loc) = (Challenge::default(), Loc::new());
        assert!(rules(&c, &loc).is_empty() && portraits(&c, &all(), &loc).is_none());
        let v = start_values(&c, HARD, &loc);
        assert_eq!(v.clone().map(|v| v.2), ["$650", "100", "3", "80"]);
        assert!(v.iter().all(|v| !v.3));
    }

    #[test]
    fn only_rules_that_differ_show_with_their_values() {
        let c = Challenge { bloon_speed: 150, moab_health: 50, removable_cost: 0, disable_mk: true, disable_powers: true, disable_instas: true, special: 1, special_amount: 25000, ..Default::default() };
        let got: Vec<_> = rules(&c, &Loc::new()).into_iter().map(|r| (r.icon, r.value)).collect();
        assert_eq!(got, [("LeastCashIcon", "$25,000"), ("FasterBloonsIcon", "150%"), ("MoabDecreaseHPIcon", "50%"), ("RemovableCostDecreaseIcon", "Free"),
            ("NoKnowledgeIcon", ""), ("PowersDisabledIcon", "")].map(|(i, v)| (i, v.to_owned())));
    }

    #[test]
    fn start_values_are_the_ones_the_match_has() {
        let c = Challenge { cash: 1_250_000, lives: 500, max_lives: 200, start_round: 10, boss: serde_json::from_value(serde_json::json!({"family": "Lych", "elite": false, "rounds": [39, 99]})).unwrap(), ..Default::default() };
        let v = start_values(&c, HARD, &Loc::new());
        assert_eq!(v.clone().map(|v| v.2), ["$1,250,000", "200", "10", "120"]);
        assert_eq!(v.map(|v| v.3), [true, true, true, false]);
        // (The most lives there can be are a rule of their own, and no second number here.)
        let c = Challenge { max_lives: 5000, ..Default::default() };
        let (v, rule) = (start_values(&c, HARD, &Loc::new()), rules(&c, &Loc::new()));
        assert_eq!((v[1].2.as_str(), v[1].3), ("100", false));
        assert_eq!(rule.iter().map(|r| (r.icon, r.label.as_str(), r.value.as_str())).collect::<Vec<_>>(), [("LivesIcon", "Max Lives", "5,000")]);
    }

    #[test]
    fn towers_show_only_what_is_limited() {
        let (loc, towers) = (Loc::new(), all());
        let free = [0; 3];
        // (ChallengeRulesScreen.DisplayTowers: what can be had.)
        let got = |list: Vec<ChallengeTower>| portraits(&Challenge { towers: list, ..Default::default() }, &towers, &loc)
            .map(|(t, p)| (t, p.into_iter().map(|p| format!("{}{}{}", p.icon.trim_end_matches("Icon"), if p.max >= 0 { format!(" {}", p.max) } else { String::new() }, if p.path.is_empty() { String::new() } else { format!(" {}", p.path) })).collect::<Vec<_>>().join(", ")));
        let every = || vec![tower(CHOSEN_HERO, 1, free), tower("Dart", -1, free), tower("Tack", -1, free), tower("Ice", -1, free), tower("Glue", -1, free)];
        assert_eq!(got(every()), None);
        let mut one = every();
        one.pop();
        one[1] = tower("Dart", 2, [3, 0, 5]);
        assert_eq!(got(one.clone()), Some(("Monkeys Available".into(), "AllHeroes, Dart 2 2-5-0, Tack, Ice".into())));
        one[1] = tower("Dart", -1, free);
        assert_eq!(got(one), Some(("Monkeys Available".into(), "AllHeroes, Dart, Tack, Ice".into())));
        assert_eq!(got(vec![tower("Quincy", 1, free), tower("Tack", -1, free)]), Some(("Monkeys Available".into(), "Quincy, Tack".into())));
        // (No hero at all; every tower.)
        assert_eq!(got(every().split_off(1)), Some(("Monkeys Available".into(), "Dart, Tack, Ice, Glue".into())));
    }

    /// Whatever is set, the lists keep inside the panel, and one that goes on shows half a cell at its end.
    #[test]
    fn a_full_setup_fits() {
        let (w, h) = (INNER.1 - INNER.0 - MAP.x - 44.0 - 2.0 * EDGE, INNER.2 - INNER.3);
        for (rules, towers, mods) in [(1, 0, 0), (22, 0, 0), (22, 45, 30), (22, 14, 10), (6, 45, 10), (6, 45, 4), (4, 5, 4), (0, 26, 1), (0, 14, 0), (8, 11, 2), (7, 0, 5), (0, 0, 0)] {
            let rule = Rule { icon: "", label: String::new(), value: String::new() };
            let p = Portrait { icon: String::new(), set: "Primary", max: -1, path: String::new() };
            let mut parts = Vec::new();
            if rules > 0 { parts.push(Part::Rules(vec![rule; rules])); }
            if towers > 0 { parts.push(Part::Monkeys(String::new(), vec![p; towers])); }
            if mods > 0 { parts.push(Part::Mods(String::new(), vec![Default::default(); mods])); }
            if rules + towers == 0 { parts.insert(0, Part::Nothing); }
            let room = h - parts.len() as f32 * (TITLE_H + GAP) + GAP;
            let got = arrange(&parts, w, room);
            let used: f32 = got.iter().map(Grid::height).sum();
            // (Up to six rules are bars beside whatever few mods there are.)
            if rules > 0 && rules <= 6 && mods <= 4 { assert!(got[0].bars, "{rules} {towers} {mods}"); }
            // (A mod's tile is the same with one mod and with thirty.)
            for (p, g) in parts.iter().zip(&got) { if matches!(p, Part::Mods(..)) { assert!(!g.bars && g.cell == Grid::mods(30, w).cell && g.rows == 1, "{g:?}"); } }
            assert!(used <= room + 0.5, "{rules} {towers} {mods}: {used} of {room}");
            for g in &got {
                assert!(g.n <= g.rows * g.cols, "{g:?}");
                let shown = (w - g.pad) / g.cell.x;
                if g.goes_on { assert!((shown.fract() - 0.5).abs() < 0.1 && g.cols as f32 > shown, "{g:?}"); }
                else { assert!(g.cols as f32 * g.cell.x <= w - 2.0 * g.pad + 0.5, "{g:?}"); }
            }
        }
    }
}
