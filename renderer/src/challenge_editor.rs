//! The co-op host's Custom match rules, edited in the game's own Challenge Editor scene
//! (ChallengeEditor.unity): start rules (cash, lives, max lives, start and end round), the special
//! condition, the seven sliders, the modifiers (ChallengeModifierSettings), the towers available
//! with their counts (TowerSelect) and each tower's path limits (TowerRestrictions). The map,
//! difficulty and mode are the lobby's (shown only; a single-player match chooses its own here); no name, Random or Undo (a room
//! has no saved challenges). Ranges are the editor's (rrbtd6_coop::Challenge::valid). Under the
//! modifiers, the match's mods: a Mods row like the modifiers' opening the modifiers screen again
//! with the mods in its Excluded / Included grids. Not in BTD6 as a co-op lobby feature
//! (DEVIATIONS.md).

use crate::uitree::{draw_tree, Ctx, Node, R};
use macroquad::prelude::*;
use crate::community_index::CHOSEN_HERO;
use rrbtd6_coop::{Challenge, ChallengeTower, REMOVABLE_DISABLED};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The badge on a mod's tower in the lists (ModTowerMarker on the tiles' prefabs).
const MARKER: &str = "ModTowerMarker";
/// Its picture, which opens the mod's popup: renamed from Icon, so a controller's hand knows it (controller/raw.rs).
const MARKER_ICON: &str = "ModTowerMarker/ModInfoIcon";

const ROOT: &str = "Canvas/ChallengeEditor";
const MAIN: &str = "Canvas/ChallengeEditor/Container/ScrollArea/Viewport/Content/Everything";
const RULES: &str = "Canvas/ChallengeEditor/Container/ScrollArea/Viewport/Content/Everything/TopArea/GameModeRules";
const SLIDERS: &str = "Canvas/ChallengeEditor/Container/ScrollArea/Viewport/Content/Everything/CollapsibleArea/ChallengeSliderSettings/Sliders";
const MODS: &str = "Canvas/ChallengeEditor/ChallengeModifierSettings";
/// The match's mods: the modifiers screen again (cloned in load), its grids holding the mods.
const MOD_SCREEN: &str = "Canvas/ChallengeEditor/ChallengeModSettings";
const MOD_SLOTS: &str = "Canvas/ChallengeEditor/ChallengeModSettings/Content/ScrollRect/Content";
/// The main screen's Mods row: 58.0's own (AddModsSettingsDisplay: Add Mods, its Add and Edit
/// buttons and a strip of the mods added, above the modifiers), or before 58.0
/// ModifierSettingsDisplay's again under the modifiers (its title naming the mods).
const GAME_MOD_ROW: &str = "Canvas/ChallengeEditor/Container/ScrollArea/Viewport/Content/Everything/CollapsibleArea/AddModsSettingsDisplay";
const MOD_ROW: &str = "Canvas/ChallengeEditor/Container/ScrollArea/Viewport/Content/Everything/CollapsibleArea/ModsDisplay";
/// The game's row's strip of mods (ChallengeEditorModCell's).
const MOD_STRIP: &str = "Canvas/ChallengeEditor/Container/ScrollArea/Viewport/Content/Everything/CollapsibleArea/AddModsSettingsDisplay/Bg/Scroll/Viewport/Content";
const SELECT: &str = "Canvas/ChallengeEditor/TowerSelect";
const RESTRICT: &str = "Canvas/ChallengeEditor/TowerRestrictions";
/// The special condition's amount (beside its dropdown, in its own group).
const SPECIAL_INPUT: &str = "Canvas/ChallengeEditor/Container/ScrollArea/Viewport/Content/Everything/TopArea/GameModeRules/SpecialConditionInputGroup/SpecialConditionInput";
/// The scrolled content and the strip of available towers on the main screen.
const CONTENT: &str = "Canvas/ChallengeEditor/Container/ScrollArea/Viewport/Content";
const VIEWPORT: &str = "Canvas/ChallengeEditor/Container/ScrollArea/Viewport";
const STRIP: &str = "Canvas/ChallengeEditor/Container/ScrollArea/Viewport/Content/Everything/CollapsibleArea/Towers/TowerScrollRect/TowerContainer/TowerContent";
/// An empty rules field: the game's own value (the map's, the mode's).
const DEFAULT_TEXT: &str = "Default";
/// The towers grid on the restrictions screen.
const RESTRICT_GRID: &str = "Canvas/ChallengeEditor/TowerRestrictions/ScrollRect/Content/IncludedTowers";
const INCLUDED_CONTENT: &str = "Canvas/ChallengeEditor/TowerSelect/IncludedBg/ScrollRect/Viewport/Content";
const EXCLUDED_CONTENT: &str = "Canvas/ChallengeEditor/TowerSelect/ExcludedBg/ScrollRect/Viewport/Content";
const RESTRICT_CONTENT: &str = "Canvas/ChallengeEditor/TowerRestrictions/ScrollRect/Content";
const MODIFIERS_HINT: &str = "Click a modifier to move it between Excluded and Included.";
const MODS_HINT: &str = "Click a mod to move it between Excluded and Included. Mods start off and apply on top of these rules.";
const MAP_PANEL: &str = "Canvas/ChallengeEditor/Container/ScrollArea/Viewport/Content/Everything/TopArea/MapSelect";
/// How far the top section moves up: the space of the hidden challenge name and Random button.
const TOP_BAND: f32 = 330.0;
const CUSTOM_MAP_BTN: &str = "CustomMapBtn";
/// Custom Map's icon: a brown-rimmed map button of the main menu atlas.
const CUSTOM_MAP_ICON: &str = "MapIntermediateBtn";
const MODS_VIEW_HINT: &str = "The host's mods for this match.";
/// A mod without its own icon: the Mods page's (mod_browser.rs MODS_BUTTON_SPRITE).
const MOD_ICON: &str = "MainMenuUiAtlas/EditChallengeIcon";
/// The modifier grids' row pitch (GridLayoutGroup: 210 tall cells, 35 apart).
const SLOT_ROW: f32 = 245.0;
const PRESETS_BTN: &str = "PresetsBtn";
const PRESETS_SAVE_BTN: &str = "PresetsSaveBtn";
const PRESETS_SCREEN: &str = "PresetsScreen";
/// A mod's settings for this match (ours), over the dimmed editor as its sub-screens open.
const MOD_SETTINGS_SCREEN: &str = "ModSettingsScreen";
/// The gear on a mod's cell (the game's settings button, Ui/SettingsBtn) that opens it.
const GEAR_SPRITE: &str = "SettingsBtn";
/// The presets list: rows shown at once, a row's box (width, height) and pitch (height + gap),
/// the panel's top and its padding round the rows (canvas units, from the screen's centre).
const PRESET_ROWS: usize = 5;
const PRESET_W: f32 = 2500.0;
const PRESET_ROW_H: f32 = 220.0;
const PRESET_GAP: f32 = 28.0;
const PRESET_PITCH: f32 = PRESET_ROW_H + PRESET_GAP;
const PRESET_TOP: f32 = 560.0;
/// The toolbar over the panel: its buttons' height.
const PRESET_BAR: f32 = 180.0;
const PRESET_PAD: f32 = 60.0;

/// The editor's sliders: panel name and its (min, max) in percent (server editor settings).
const SLIDER_RANGES: [(&str, u32, u32); 7] = [
    ("BloonSpeedSlider", 5, 500),
    ("MoabSpeedSlider", 5, 500),
    ("CeramicHealthSlider", 10, 2000),
    ("MoabHealthSlider", 5, 2000),
    ("RegrowSlider", 5, 1500),
    ("CooldownReductionSlider", 5, 500),
    ("RemoveableCostSlider", 0, REMOVABLE_DISABLED),
];
/// The modifier toggles (ModifierSettingsButton) the clone has: node name, its label.
const MODIFIERS: [(&str, &str); 6] = [
    ("MKToggle", "No Monkey Knowledge"),
    ("SellingToggle", "No Selling"),
    ("CamoToggle", "All Camo"),
    ("ContinueToggle", "No Continues"),
    ("RegenToggle", "All Regrow"),
    ("PowersToggle", "No Powers"),
];
/// The start-rule inputs: node, character limit.
const INPUTS: [(&str, usize); 5] = [("StartingCashInput", 7), ("StartingLivesInput", 7), ("MaxLivesInput", 7), ("StartRoundInput", 4), ("EndRoundInput", 4)];
const SPECIAL: [&str; 3] = ["None", "Least Cash", "Least Tiers"];

#[derive(Clone, Copy, PartialEq)]
enum Sub {
    Main,
    Modifiers,
    Mods,
    Towers,
    Restrictions,
    /// The presets list (ours): apply, save, rename and delete setups.
    Presets,
    /// A mod's settings for this match only (ours: `Challenge::mod_settings`), opened by the gear
    /// on its cell in the Mods row; the mod is `setting_mod` (an index into `mods`).
    ModSettings,
}

/// What closing the editor did.
pub enum Closed {
    /// Done: use these rules and these mods (their IDs, sorted).
    Done(Challenge, Vec<String>),
    /// Back without changes.
    Cancel,
    /// The host's map buttons (Custom setup): keep these rules and mods, then pick the match's
    /// map: `custom` false opens the game's map picker, true the community custom-map browser.
    Map { rules: Challenge, mods: Vec<String>, custom: bool },
}

/// The dropdowns with a list of their own.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Drop { Boss, Difficulty, Mode }
impl Drop {
    fn node(self) -> &'static str {
        match self { Drop::Boss => "BossDropdown", Drop::Difficulty => "DifficultyDropdown", Drop::Mode => "GameModeDropdown" }
    }
}

/// A difficulty's modes as the editor offers them (ChallengeEditor.SetupUI @0x180c85630 takes PrimaryOnly,
/// MagicOnly, MilitaryOnly and Sandbox out): its button names and game.json's names. BTD6 offers every mode at
/// every difficulty; game.json has a model for each difficulty's own only (community_index::mode_name).
fn editor_modes(difficulty: usize) -> Vec<(&'static str, &'static str)> {
    crate::frontend::MODE_BUTTONS[difficulty].iter().copied()
        .filter(|(b, _)| !["PrimaryOnly", "MagicOnly", "MilitaryOnly", "Sandbox"].contains(b)).collect()
}

pub struct ChallengeEditor {
    node: Option<Node>,
    open: bool,
    sub: Sub,
    rules: Challenge,
    /// The input being typed in (index into INPUTS, or 5: the special condition's) and its text.
    focus: Option<(usize, String)>,
    /// A slider being dragged.
    drag: Option<usize>,
    /// Every tower and hero the shop has: (id, icon, hero).
    towers: Vec<(String, Option<String>, bool)>,
    /// The shop's own, without the towers of the mods added here, and the mods `towers` was made for.
    shop_towers: Vec<(String, Option<String>, bool)>,
    synced: Vec<String>,
    /// ModTowerInfoPopup: what it says, the middle of the marker pressed (window pixels), and since when it is open.
    mod_info: Option<(String, Vec2, f64)>,
    mod_info_motion: serde_json::Value,
    /// The tower whose paths TowerRestrictions shows.
    restricting: usize,
    loc: std::collections::HashMap<String, String>,
    /// A guest's look at the room's rules: nothing changes, Done is Close.
    view: Option<Challenge>,
    /// The Boss checkbox ticked with no boss chosen yet (a chosen boss ticks it by itself), the
    /// boss list open, and the list (the dropdown's own Template, drawn over the rows below).
    boss_checked: bool,
    /// The dropdown whose list is open.
    dropped: Option<Drop>,
    /// A single-player match's own difficulty and mode (MODE_BUTTONS' rows); `None`: the lobby's.
    solo_mode: Option<(usize, usize)>,
    boss_list: Option<Node>,
    /// Every list's scroll and the press that drags one or clicks (list_scroll.rs), and the towers strip's tile.
    lists: crate::list_scroll::Lists,
    /// A press on a path of the restrictions screen: the path, where it began (window pixels), the tier's button under it, and
    /// whether it has dragged the slider.
    path_grip: Option<PathGrip>,
    /// The tower lists' empty place (the prefab's one slot in IncludedSlots).
    slot: Option<Node>,
    strip_tile: Option<Node>,
    /// Opened since the last frame: an Escape that led back here isn't one for the editor too.
    opened_now: bool,
    /// The mods the host can add (or, viewing, the room's), the ones added, the guest's look at
    /// them, the mods grid's tile and scroll, and whether their icons are registered.
    mods: Vec<ModEntry>,
    picked: Vec<String>,
    view_mods: Option<Vec<String>>,
    mod_tile: Option<Node>,
    /// The game's Add Mods row's cell (58.0), and the row's path.
    mod_cell: Option<Node>,
    mod_row: &'static str,
    mod_icons: bool,
    /// The mod whose settings Sub::ModSettings shows (index into `mods`).
    setting_mod: usize,
    tower_sets: HashMap<String, u8>,
    /// Each mode's own cash, lives and rounds (game.json), for the Custom Match card.
    mode_starts: HashMap<String, crate::custom_card::Start>,
    tower_upgrades: HashMap<String, Vec<RestrictionUpgrade>>,
    upgrade_icons: HashMap<String, String>,
    upgrade_abilities: HashSet<String>,
    /// The match's map as the lobby shows it (the Map button's label).
    map_label: String,
    /// The map's picture (its sprite), none: a custom map's icon.
    map_sprite: Option<String>,
    /// Presets (ours; presets.rs): the profile folder, the saved list, the list's first row, the
    /// match's map key (saved into a preset) and a map a preset applied for the screen to take.
    root: PathBuf,
    presets: crate::presets::Presets,
    presets_scroll: f32,
    /// How far a mod's settings page is scrolled (content units down).
    settings_scroll: f32,
    /// A press on the presets list: the pointer's y and the scroll then, whether it has moved
    /// (a drag scrolls; a press that doesn't move applies the row), and that row's preset.
    preset_drag: Option<(f32, f32, bool, Option<String>)>,
    left_on_press: bool,
    map_key: String,
    map_change: Option<String>,
    /// The bosses this install has (boss_event::Have, in BossType order): the Boss dropdown's choices.
    bosses: Vec<String>,
    /// The preset buttons' prototypes (blue, green, red) and the list panel's background.
    preset_protos: Option<(Node, Node, Node)>,
    preset_bg: Option<Node>,
    /// The catalogue's mods (fetched when the editor opens) and its worker; the mods being
    /// installed for a preset, which are added to the match as they arrive.
    catalog: crate::mod_catalog::Worker,
    catalogue: Option<Vec<crate::mod_catalog::CatalogMod>>,
    installing: Vec<String>,
    /// The CommonPopup asking something of the player, and its node.
    ask: Option<Ask>,
    popup: Option<Node>,
    /// The mods of the preset last applied (those installed later join the match).
    wanted: Vec<String>,
    /// The preset being renamed in place: its name, the text typed, and whether Enter was refused
    /// (an empty or taken name).
    renaming: Option<(String, String, bool)>,
    /// The presets screen's background: the menu backdrop the screen under the editor drew (the
    /// Custom Match screen's), or a blurred snapshot when there is none.
    blur: Option<crate::menus::Backdrop>,
    backdrop: Option<crate::menus::Backdrop>,
}

#[derive(Clone, Copy)]
struct PathGrip { path: usize, start: f32, button: Option<u8>, dragged: bool }

/// A path's tiers allowed (0..5) after a click on the button of tier `i` + 1 (DCRestrictionUpgradeDisplay.ButtonClicked
/// @0x180d4f3a0): a blocked one is allowed, with those before it; an allowed one is blocked, with those after it.
fn path_after_click(allowed: u8, i: u8) -> u8 { if i + 1 > allowed { i + 1 } else { i } }
/// After a drag let go before the slider follows it (CustomDcSliderWithDeadzone.OnEndDrag @0x1816fb460): as a click on the
/// nearest tier, but going down to one keeps that one.
fn path_after_short_drag(allowed: u8, i: u8) -> u8 { if i + 1 == allowed { i } else { i + 1 } }
/// The slider's place (Slider.normalizedValue): its five steps are the tiers' buttons; no tier at all is on the first one.
fn path_place(allowed: u8) -> f32 { allowed.saturating_sub(1) as f32 / 4.0 }
/// CustomDcSliderWithDeadzone.OnDrag @0x1816fb290 (pixels): a drag moves the slider once it is this far from its start; no
/// tier is allowed when it is this far left of the first button.
const PATH_DRAG: f32 = 35.0;
const PATH_NONE: f32 = 100.0;

/// What the presets' popup is asking.
enum Ask {
    /// A name for a new preset, or the new name of one (its old name).
    Name { rename: Option<String>, text: String },
    Overwrite(crate::presets::Preset),
    Delete(String),
    /// Mods a preset needs that the catalogue has (ids).
    Download(Vec<String>),
    Note(String),
    /// The restrictions screen's Apply All (the shown tower's tiers) and Reset All, on every tower available.
    ApplyAll,
    ResetAll,
}

#[derive(Clone, Debug)]
struct RestrictionUpgrade {
    name: String,
    path: usize,
    tier: usize,
    icon: Option<String>,
}

/// A mod the Mods section lists.
#[derive(Clone, Debug, PartialEq)]
pub struct ModEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: Option<PathBuf>,
    /// Why it can't be added (a BTD6 Mod Editor mod RustTD6 can't import yet).
    pub issue: Option<String>,
    /// The round sets the mod makes (its `round_set` content edits): the match can play one.
    pub round_sets: Vec<String>,
    /// The towers and heroes the mod makes as copies of others: (id, the one copied, name).
    pub towers: Vec<(String, String, String)>,
    /// The mod's own settings (its manifest's `settings`, less Sandbox's starting cash and lives,
    /// which a Custom match doesn't use) and the player's values for them (Mod Manager): what a
    /// match plays with unless its rules set their own (`Challenge::mod_settings`).
    pub settings: crate::modding::SandboxSettings,
    pub values: std::collections::BTreeMap<String, f64>,
}

/// The round sets the mods added to the match offer: (set id, what the button shows), one per set,
/// the mod's name (with the id when it makes several). Only ids a challenge accepts
/// (`Challenge::valid`: alphanumeric and `_`).
fn round_set_options(mods: &[ModEntry], picked: &[String]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for m in mods.iter().filter(|m| picked.contains(&m.id)) {
        for id in &m.round_sets {
            if id.len() > 64 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || out.iter().any(|(o, _): &(String, String)| o == id) {
                continue;
            }
            out.push((id.clone(), if m.round_sets.len() > 1 { format!("{} / {id}", m.name) } else { m.name.clone() }));
        }
    }
    out
}
/// The next choice after `current` (the mode's own rounds, then each set, then back).
fn next_round_set(current: Option<&String>, options: &[(String, String)]) -> Option<String> {
    let at = current.and_then(|c| options.iter().position(|o| o.0 == *c));
    match at {
        None if current.is_none() => options.first().map(|o| o.0.clone()),
        // (A set no mod offers any more goes back to the mode's rounds.)
        None => None,
        Some(i) => options.get(i + 1).map(|o| o.0.clone()),
    }
}
/// The ids of the round sets a manifest's content makes.
fn manifest_round_sets(m: &crate::modding::Manifest) -> Vec<String> {
    m.content.iter().filter_map(|e| if let crate::modding::content::Edit::RoundSet { id, .. } = e { Some(id.clone()) } else { None }).collect()
}

/// The towers a manifest's content copies from others: (id, the one copied, name).
fn manifest_towers(m: &crate::modding::Manifest) -> Vec<(String, String, String)> {
    use crate::modding::content::Edit;
    let named = |id: &str| m.content.iter().rev().find_map(|e| if let Edit::Text { entries } = e { entries.get(id).cloned() } else { None });
    m.content.iter().filter_map(|e| if let Edit::Tower { id, base, .. } = e { Some((id.clone(), base.clone(), named(id).unwrap_or_else(|| crate::spaced(base)))) } else { None }).collect()
}

/// The mods for the Mods section: the room's (`room`, a guest's view), or the host's installed
/// ones (the Mods page's list: RustTD6 mods and BTD6 Mod Editor imports; the ones the import
/// couldn't convert listed with why). Invalid folders aren't listed.
pub fn mod_entries(root: &Path, room: Option<&[rrbtd6_coop::ModPackage]>) -> Vec<ModEntry> {
    let dir = crate::modding::directory(root);
    let icon = |folder: &str, rel: Option<&str>| crate::modding::mod_png(&dir.join(folder), rel.unwrap_or("icon.png"), 1024 * 1024, 512);
    if let Some(packages) = room {
        return packages.iter().map(|p| {
            let m = crate::modding::Manifest::parse(p.manifest.as_bytes()).ok();
            ModEntry { id: p.id.clone(), name: m.as_ref().map_or_else(|| p.id.clone(), |m| m.name.clone()), description: m.as_ref().map(|m| m.description.clone()).unwrap_or_default(),
                icon: icon(&p.id, m.as_ref().and_then(|m| m.icon.as_deref())), issue: None, round_sets: m.as_ref().map(manifest_round_sets).unwrap_or_default(),
                towers: m.as_ref().map(manifest_towers).unwrap_or_default(),
                // (A guest only looks: the host's values aren't in the room's packages.)
                settings: Default::default(), values: Default::default() }
        }).collect();
    }
    let catalog = crate::modding::Catalog::scan(&dir);
    let overrides = crate::modding::overrides(root);
    let mut out: Vec<ModEntry> = catalog.entries.iter().filter_map(|e| e.manifest.as_ref().ok().map(|m| ModEntry {
        id: m.id.clone(), name: m.name.clone(), description: m.description.clone(), icon: icon(&e.folder, m.icon.as_deref()), issue: None, round_sets: manifest_round_sets(m), towers: manifest_towers(m),
        settings: crate::modding::SandboxSettings { custom: m.settings.custom.clone(), sections: m.settings.sections.clone(), ..Default::default() },
        values: m.resolved(&overrides).map(|r| r.values).unwrap_or_else(|_| m.default_values()) })).collect();
    out.sort_by_key(|a| a.name.to_lowercase());
    for s in crate::official_mods::skipped(&dir) {
        out.push(ModEntry { id: format!("btd6:{}", s.source), name: s.name, description: String::new(), icon: None, round_sets: Vec::new(), towers: Vec::new(), settings: Default::default(), values: Default::default(),
            issue: Some(format!("Made with BTD6's Mod Editor; RustTD6 can't import it yet: {}.", s.why.join("; "))) });
    }
    out
}
/// ModTowerInfoPopup's Bubble.
const MOD_INFO_SIZE: [f32; 2] = [1400.0, 330.0];
const MOD_INFO_PIVOT: [f32; 2] = [0.5, -0.3];
/// ModTowerInfoPopup.KeepInside (58.2 @0x180cbe710): the bubble's pivot at `at` (from the middle of a screen of `size`), moved as far as the
/// bubble needs to be inside it.
fn mod_info_spot(at: Vec2, size: Vec2) -> Vec2 {
    let low = at - vec2(MOD_INFO_SIZE[0] * MOD_INFO_PIVOT[0], MOD_INFO_SIZE[1] * MOD_INFO_PIVOT[1]);
    let inside = |low: f32, long: f32, size: f32| low.min(size * 0.5 - long).max(-size * 0.5) - low;
    at + vec2(inside(low.x, MOD_INFO_SIZE[0], size.x), inside(low.y, MOD_INFO_SIZE[1], size.y))
}
/// The scale PopUpTextBoxIn has `t` seconds in (1, 1.02 x 1.01 in the middle, 1 after a sixth of a second).
fn pop_scale(data: &serde_json::Value, t: f32) -> Vec2 {
    let mut n = Node::from_json(&serde_json::json!({"name": "", "active": true, "comps": [], "children": [{"name": "B", "active": true, "comps": [], "children": [],
        "rect": {"anchor_min": [0.0, 0.0], "anchor_max": [0.0, 0.0], "pos": [0.0, 0.0], "size": [0.0, 0.0], "pivot": [0.0, 0.0], "scale": [1.0, 1.0], "rot_z": 0.0}}],
        "rect": {"anchor_min": [0.0, 0.0], "anchor_max": [0.0, 0.0], "pos": [0.0, 0.0], "size": [0.0, 0.0], "pivot": [0.0, 0.0], "scale": [1.0, 1.0], "rot_z": 0.0}}));
    let own = data.to_string().replace("Canvas/Mailbox/Container/BinToggleInfoPopup", "B");
    if let Ok(own) = serde_json::from_str(&own) { crate::frontend::apply_animation(&mut n, &own, "PopUpTextBox", "PopUpTextBoxIn", Some(t)); }
    n.find("B").map_or(Vec2::ONE, |b| b.rt.scale)
}
/// A mod's setting as this match plays it: the match's own value, else the player's.
fn match_setting(rules: &Challenge, m: &ModEntry, key: &str) -> Option<f64> {
    rules.mod_settings.get(&m.id).and_then(|v| v.get(key)).copied().or_else(|| m.values.get(key).copied())
}
/// The settings page's - / +: the match's copy of the value moves one step (the player's own
/// settings, `m.values` and settings.json, never change).
fn step_match_setting(rules: &mut Challenge, m: &ModEntry, key: &str, direction: f64) {
    let (Some(control), Some(value)) = (m.settings.control(key), match_setting(rules, m, key)) else { return };
    let next = control.adjust(value, direction);
    if next != value {
        rules.mod_settings.entry(m.id.clone()).or_default().insert(key.to_owned(), next);
    }
}
/// Ours (docs/DEVIATIONS.md), in the free room right of the Special Conditions and Round Set rows,
/// in the panel's own parts: "Boss: [x]  Elite: [x]" (labels as Start Round's, the boxes the
/// game's SpecialConditionAutoToggle), and under them the Boss dropdown (Special Conditions' own,
/// its Template list kept) as wide as the Start Round label and input together, with the chosen
/// boss's picture at its left.
fn boss_controls(rules: &mut Node) {
    let find = |rules: &Node, name: &str| rules.children.iter().find(|c| c.name == name).cloned();
    let (Some(label), Some(input), Some(special), Some(round_set)) =
        (find(rules, "StartRoundLbl"), find(rules, "StartRoundInput"), find(rules, "SpecialConditionsDropdown"), find(rules, "RoundsetDropdown")) else { return };
    let toggle = rules.find("SpecialConditionInputGroup/SpecialConditionAutoToggle").cloned();
    let left = label.rt.pos.x - label.rt.size.x * label.rt.pivot.x;
    let right = input.rt.pos.x + input.rt.size.x * (1.0 - input.rt.pivot.x);
    let (y_top, y_low) = (special.rt.pos.y, round_set.rt.pos.y);
    let side = toggle.as_ref().map_or(123.0, |t| t.rt.size.y);
    // A label from `x` (its left edge), `w` wide, and a box right after it.
    let mut pair = |name: &str, text: &str, x: f32, w: f32| {
        let mut l = label.clone();
        l.name = format!("{name}Lbl");
        l.rt.size.x = w;
        l.rt.pos = vec2(x + w * l.rt.pivot.x, y_top);
        if let Some(t) = l.txt.as_mut() { t.text = text.to_owned(); }
        rules.children.push(l);
        if let Some(mut b) = toggle.clone() {
            b.name = format!("{name}Check");
            b.active = true;
            b.rt.amin = label.rt.amin;
            b.rt.amax = label.rt.amax;
            b.rt.pivot = vec2(0.0, 0.5);
            b.rt.pos = vec2(x + w + 10.0, y_top);
            b.rt.size = vec2(side, side);
            b.button = true;
            rules.children.push(b);
        }
    };
    pair("Boss", &crate::lang::ours("Boss:"), left, 230.0);
    pair("Elite", &crate::lang::ours("Elite:"), left + 230.0 + side + 70.0, 220.0);
    let mut d = special;
    d.name = "BossDropdown".into();
    d.rt.pos = vec2((left + right) / 2.0, y_low);
    d.rt.size.x = right - left;
    let h = d.rt.size.y;
    if let Some(t) = d.children.iter_mut().find(|c| c.name == "Text") {
        t.rt.pos.x += h * 0.5;
        t.rt.size.x -= h;
        if let Some(t) = t.txt.as_mut() { t.auto = true; t.min = 30.0; t.max = t.size.max(60.0); }
    }
    // The chosen boss's picture (its Tick image, re-pointed).
    if let Some(mut icon) = toggle.as_ref().and_then(|t| t.children.iter().find(|c| c.img.is_some()).cloned()) {
        icon.name = "Icon".into();
        icon.rt.amin = vec2(0.0, 0.5);
        icon.rt.amax = vec2(0.0, 0.5);
        icon.rt.pivot = vec2(0.0, 0.5);
        icon.rt.pos = vec2(h * 0.25, 0.0);
        icon.rt.size = vec2(h * 0.9, h * 0.9);
        icon.children.clear();
        d.children.push(icon.clone());
        // And one in each of the list's rows.
        if let Some(item) = d.find_mut("Template/Viewport/Content/Item") {
            icon.rt.size = vec2(item.rt.size.y * 0.85, item.rt.size.y * 0.85);
            icon.rt.pos.x = 20.0;
            item.children.push(icon);
            if let Some(l) = item.children.iter_mut().find(|c| c.name == "Item Label") { l.rt.pos.x += item.rt.size.y * 0.5; l.rt.size.x -= item.rt.size.y; }
        }
    }
    rules.children.push(d);
}

/// The Boss dropdown's choices: the bosses this install has (boss_event::Have), in BossType order.
fn boss_choices(root: &Path) -> Vec<String> {
    let have = crate::boss_event::Have::read(root);
    crate::boss_event::FAMILIES.iter().filter(|f| have.families.iter().any(|h| h == *f)).map(|f| f.to_string()).collect()
}

/// The match's boss (BossBloonManager's default spawn rounds), and with it the boss's round set
/// when the data has it, as the boss events play (their DCM's roundSets). A boss's set goes when
/// the boss does; another round set picked stays.
fn set_boss(rules: &mut Challenge, boss: Option<(String, bool)>, root: &Path) {
    let boss_set = |s: &String| crate::boss_event::family(s).is_some();
    if rules.round_sets.iter().all(boss_set) { rules.round_sets.clear(); }
    if let Some((family, _)) = &boss {
        let set = family.to_ascii_lowercase();
        if rules.round_sets.is_empty() && crate::boss_event::Have::read(root).round_sets.contains(&set) { rules.round_sets = vec![set]; }
    }
    rules.boss = boss.map(|(family, elite)| rrbtd6_coop::ChallengeBoss { family, elite, rounds: crate::boss_event::SPAWN_ROUNDS.to_vec(), ..Default::default() });
}

/// The Boss dropdown's text: None, or the boss's name.
fn boss_label(boss: Option<&rrbtd6_coop::ChallengeBoss>, loc: &HashMap<String, String>) -> String {
    match boss {
        None => SPECIAL[0].to_owned(),
        Some(b) => {
            // (Elite shows in its checkbox and the picture.)
            loc.get(&b.family).cloned().unwrap_or_else(|| b.family.clone())
        }
    }
}

fn place(n: &mut Node, anchor: Vec2, pivot: Vec2, pos: Vec2, size: Vec2) {
    n.rt.amin = anchor;
    n.rt.amax = anchor;
    n.rt.pivot = pivot;
    n.rt.pos = pos;
    n.rt.size = size;
}
/// 58.0's ChallengeEditorModCell as a mod added: its panel with the mod's icon over its name and
/// the cell's remove button in the corner (the cell's creation thumbnail and author bar are
/// the game's online creations': not here).
fn mod_sprite(m: &ModEntry) -> String {
    if m.icon.is_some() { format!("coop-mods/{}/icon", m.id) } else { MOD_ICON.to_owned() }
}
/// A mod cell's size in the compact strip.
const MOD_CELL: (f32, f32) = (340.0, 250.0);
fn mod_cell(row: &Node) -> Option<Node> {
    let mut cell = row.find("Bg/Scroll/Viewport/Content/ChallengeEditorModCell")?.clone();
    let mut remove = cell.find("RemoveBtn")?.clone();
    let mut icon = row.find("AddBtn/Bg/Icon")?.clone();
    let mut name = row.find("Title")?.clone();
    cell.layout = None;
    cell.active = true;
    cell.le_pref = vec2(MOD_CELL.0, MOD_CELL.1);
    cell.rt.size = vec2(MOD_CELL.0, MOD_CELL.1);
    let centre = vec2(0.5, 0.5);
    icon.name = "Icon".into();
    place(&mut icon, centre, centre, vec2(0.0, 45.0), vec2(140.0, 140.0));
    if let Some(img) = &mut icon.img {
        img.preserve = true;
    }
    name.name = "Name".into();
    place(&mut name, centre, centre, vec2(0.0, -75.0), vec2(MOD_CELL.0 - 30.0, 80.0));
    if let Some(t) = &mut name.txt {
        t.h = 2;
        t.auto = true;
        t.min = 30.0;
        t.max = t.size.max(60.0);
    }
    place(&mut remove, vec2(1.0, 1.0), vec2(1.0, 1.0), vec2(-8.0, -8.0), vec2(70.0, 70.0));
    remove.active = true;
    cell.children = vec![icon, name, remove];
    Some(cell)
}
/// The game's Add Mods row at a third of its height: the panel, the strip's scroll area and the
/// Add button shortened, the Edit button (the same screen as Add) hidden, the title at the corner.
const MOD_ROW_H: f32 = 380.0;
fn compact_mod_row(row: &mut Node) {
    row.rt.size.y = MOD_ROW_H;
    row.le_pref.y = MOD_ROW_H;
    // The strip's panel under the title.
    if let Some(bg) = row.find_mut("Bg") {
        bg.rt.size.y = 290.0;
        bg.rt.pos.y = -45.0;
    }
    if let Some(scroll) = row.find_mut("Bg/Scroll") {
        scroll.rt.size.y = 270.0;
        scroll.rt.pos.y = 0.0;
    }
    if let Some(content) = row.find_mut("Bg/Scroll/Viewport/Content") {
        content.rt.size.y = 270.0;
    }
    if let Some(add) = row.find_mut("AddBtn") {
        // (Small enough that its "Add" label stays inside the panel: -190 to 100.)
        add.rt.pos.y = -35.0;
        add.rt.scale = vec2(0.75, 0.75);
    }
    row.set_active("EditBtn", false);
    if let Some(title) = row.find_mut("Title") {
        title.rt.pos.y = MOD_ROW_H / 2.0 - 48.0;
    }
}
/// The Mods row's title: the mods added, by name.
fn mods_title(mods: &[ModEntry], picked: &[String]) -> String {
    let names: Vec<&str> = mods.iter().filter(|m| picked.contains(&m.id)).map(|m| m.name.as_str()).collect();
    if names.is_empty() { "Mods Included: none".to_owned() } else { format!("Mods Included: {}", names.join(", ")) }
}

fn slider_get(c: &Challenge, i: usize) -> u32 {
    [c.bloon_speed, c.moab_speed, c.bloon_health, c.moab_health, c.regrow_rate, c.ability_cooldown, c.removable_cost][i]
}
fn slider_set(c: &mut Challenge, i: usize, v: u32) {
    let (_, lo, hi) = SLIDER_RANGES[i];
    let v = v.clamp(lo, hi);
    *[&mut c.bloon_speed, &mut c.moab_speed, &mut c.bloon_health, &mut c.moab_health, &mut c.regrow_rate, &mut c.ability_cooldown, &mut c.removable_cost][i] = v;
}
fn modifier(c: &mut Challenge, i: usize) -> &mut bool {
    [&mut c.disable_mk, &mut c.disable_selling, &mut c.all_camo, &mut c.no_continues, &mut c.all_regen, &mut c.disable_powers][i]
}
fn input_get(c: &Challenge, i: usize) -> i64 {
    [c.cash, c.lives, c.max_lives, c.start_round as i64, c.end_round as i64, c.special_amount][i]
}
/// The editor's text-field rules: empty is -1 (not set); 0 or below -1 is -1 (cash: only
/// below -1); max lives at least lives; end round at least start round; caps 9,999,999 / 300.
fn input_set(c: &mut Challenge, i: usize, text: &str) {
    let v: i64 = text.trim().parse().unwrap_or(-1);
    let v = if (i == 0 && v < -1) || (i != 0 && v < 1) { -1 } else { v };
    match i {
        0 => c.cash = v.min(9_999_999),
        1 => c.lives = v.min(9_999_999),
        2 => c.max_lives = v.min(9_999_999),
        3 => c.start_round = v.min(300) as i32,
        4 => c.end_round = v.min(300) as i32,
        _ => c.special_amount = v.min(99_999_999),
    }
    if c.max_lives > 0 && c.lives > 0 && c.max_lives < c.lives {
        c.max_lives = c.lives;
    }
    if c.end_round > 0 && c.start_round > 0 && c.end_round < c.start_round {
        c.end_round = c.start_round;
    }
}
/// A slider's shown value: whole percent; the removable cost's ends are "Free" / "Disabled".
fn slider_text(i: usize, v: u32) -> String {
    if i == 6 && v == 0 {
        "Free".into()
    } else if i == 6 && v >= REMOVABLE_DISABLED {
        "Disabled".into()
    } else {
        format!("{v}%")
    }
}

/// A game-styled blue button (the editor's Reset button restyled, MainMenuUiAtlas BlueBtnLong),
/// its label at `Btn/Label`, with a brown-rimmed icon (a sprite of the atlas) at its left.
fn blue_button(proto: &Node, name: &str, icon: Option<&str>) -> Node {
    let mut b = proto.clone();
    b.name = name.into();
    if let Some(inner) = b.children.first_mut() {
        inner.name = "Btn".into();
        if let Some(img) = inner.img.as_mut() { img.sprite = Some("BlueBtnLong".into()); }
        if let Some(label) = inner.children.first_mut() {
            if let Some(t) = label.txt.as_mut() { t.auto = true; t.min = 30.0; t.max = t.size.max(60.0); }
            if icon.is_some() {
                label.rt.pos.x += 90.0;
                label.rt.size.x -= 180.0;
            }
        }
        if let Some(icon) = icon {
            inner.children.push(Node::from_json(&serde_json::json!({"name":"Icon","active":true,
                "rect":{"anchor_min":[0.5,0.5],"anchor_max":[0.5,0.5],"pos":[-190.0,0.0],"size":[170.0,170.0],"pivot":[0.5,0.5],"scale":[1.0,1.0]},
                "comps":[{"type":"Image","enabled":true,"sprite":icon}]})));
        }
    }
    b
}

/// A square button of the game's editor lists: `plate` (its square button sprite) with `icon` on it.
fn icon_button(name: &str, plate: &str, icon: &str, pos: Vec2, size: f32) -> Node {
    let inner = size * 0.6;
    Node::from_json(&serde_json::json!({"name": name, "active": true,
        "rect": {"anchor_min": [0.5, 0.5], "anchor_max": [0.5, 0.5], "pos": [pos.x, pos.y], "size": [size, size], "pivot": [0.5, 0.5], "scale": [1.0, 1.0]},
        "comps": [{"type": "Image", "enabled": true, "sprite": plate, "m_Type": 1}],
        "children": [{"name": "Icon", "active": true,
            "rect": {"anchor_min": [0.5, 0.5], "anchor_max": [0.5, 0.5], "pos": [0.0, 0.0], "size": [inner, inner], "pivot": [0.5, 0.5], "scale": [1.0, 1.0]},
            "comps": [{"type": "Image", "enabled": true, "sprite": icon, "m_PreserveAspect": 1}], "children": []}]}))
}

/// A button of the presets UI: `proto` (a blue_button, the Play button or the Reset button) at
/// `pos` with `size`, centre anchored, reading `label`; its hit area is the node itself.
fn small_button(proto: &Node, name: &str, label: &str, pos: Vec2, size: Vec2) -> Node {
    let mut b = proto.clone();
    b.name = name.into();
    b.active = true;
    place(&mut b, vec2(0.5, 0.5), vec2(0.5, 0.5), pos, size);
    if let Some(inner) = b.children.first_mut() {
        inner.name = "Btn".into();
        place(inner, vec2(0.5, 0.5), vec2(0.5, 0.5), Vec2::ZERO, size);
        if let Some(text) = inner.find_mut("Label") {
            if let Some(t) = text.txt.as_mut() { t.auto = true; t.min = 24.0; t.max = t.size.max(60.0); }
        }
        inner.set_text("Label", label);
    }
    b
}

/// The map select screen's Custom buttons, in the Mod Manager button's style (the foreground's
/// ModManagerButton: brown plate, icon left, text right) with the challenge editor's own icon
/// (clipboard and pencil), stacked at the bottom left `above` units above the corner, above the Mod Manager button.
pub fn corner_button(mod_manager: &Node, name: &str, label: &str, above: f32) -> Node {
    let mut btn = mod_manager.clone();
    btn.name = "Btn".into();
    btn.set_active("JewelIcon", false);
    btn.set_active("UpdatePip", false);
    btn.set_sprite("Icon", Some(MOD_ICON));
    if let Some(i) = btn.find_mut("Icon").and_then(|x| x.img.as_mut()) { i.preserve = true; }
    btn.set_text("Text", label);
    let mut wrapper = Node::from_json(&serde_json::json!({"name": name, "active": true,
        "rect": {"anchor_min": [0.0, 0.0], "anchor_max": [0.0, 0.0], "pos": [-19.0, above], "size": [400.0, 150.0], "pivot": [0.0, 0.0], "scale": [1.0, 1.0]}, "comps": []}));
    wrapper.children.push(btn);
    wrapper
}

/// game.json's towers for the tower list: each one's category, and its upgrades. Only these fields are kept while the file is read
/// (as a whole tree it took 178 MB beside a loading match, which was the loading's highest point).
#[allow(clippy::type_complexity)]
fn towers_of(game_json: &[u8]) -> Option<(HashMap<String, u8>, HashMap<String, Vec<RestrictionUpgrade>>, HashMap<String, crate::custom_card::Start>)> {
    use serde_json::Value;
    #[derive(serde::Deserialize)]
    struct Row { #[serde(default)] id: Value, #[serde(default)] set: Value }
    #[derive(serde::Deserialize)]
    struct Tiers { #[serde(default)] upgrades: Option<Vec<Up>> }
    #[derive(serde::Deserialize)]
    struct Up { #[serde(default)] name: Value, #[serde(default)] path: Value, #[serde(default)] tier: Value, #[serde(default)] icon: Value }
    #[derive(serde::Deserialize)]
    struct Mode { #[serde(default)] cash: Value, #[serde(default)] lives: Value, #[serde(default)] start_round: Value, #[serde(default)] end_round: Value }
    #[derive(serde::Deserialize)]
    struct Towers { #[serde(default)] modes: HashMap<String, Mode>, #[serde(default)] shop: Vec<Row>, #[serde(default)] heroes: Vec<Row>, #[serde(default)] tower_tiers: HashMap<String, Option<Tiers>> }
    let all: Towers = serde_json::from_slice(game_json).map_err(|e| eprintln!("challenge editor: game.json: {e}")).ok()?;
    let mut sets = HashMap::new();
    for (rows, other) in [(&all.shop, 1), (&all.heroes, 16)] {
        for row in rows {
            if let Some(id) = row.id.as_str() { sets.insert(id.to_string(), row.set.as_u64().unwrap_or(other) as u8); }
        }
    }
    let upgrades = all.tower_tiers.into_iter().map(|(id, tiers)| (id, tiers.and_then(|t| t.upgrades).into_iter().flatten().map(|u| RestrictionUpgrade {
        name: u.name.as_str().unwrap_or("").to_string(),
        path: u.path.as_u64().unwrap_or(0) as usize,
        tier: u.tier.as_u64().unwrap_or(0) as usize,
        icon: u.icon.as_str().map(str::to_string),
    }).collect())).collect();
    let modes = all.modes.into_iter().map(|(name, m)| (name, crate::custom_card::Start { cash: m.cash.as_f64().unwrap_or(0.0), lives: m.lives.as_f64().unwrap_or(0.0),
        start: m.start_round.as_i64().unwrap_or(1), end: m.end_round.as_i64().unwrap_or(0) })).collect();
    Some((sets, upgrades, modes))
}

impl ChallengeEditor {
    /// Done reads Play (a solo Custom match starts when it closes); set after `open`.
    pub fn set_done_label(&mut self, label: &str) {
        if let Some(n) = self.node.as_mut() {
            n.set_text(&format!("{ROOT}/Play/PlayBtn/Label"), label);
        }
    }

    /// Loads the Challenge Editor's scene and texts and takes out what this game doesn't have.
    pub fn load(root: &Path, loc: std::collections::HashMap<String, String>) -> Self {
        let mut boss_list = None;
        let node = crate::menus::scene(&root.join("ui/prefabs/ChallengeEditor.json")).map(|mut n| {
            // No saved challenges or map choice here: the lobby has the map.
            for p in ["TopArea/Title", "TopArea/RandomBtn", "TopArea/UndoChangesBtn",
                      "TopArea/GameModeRules/SpecialConditionInputGroup/SpecialConditionAutoToggle",
                      "TopArea/GameModeRules/SpecialConditionInputGroup/SpecialConditionAutoLabel"] {
                n.set_active(&format!("{MAIN}/{p}"), false);
            }
            for p in ["ChallengeMapSelect", "MapSelect", "TopInfo/Panel"] {
                n.set_active(&format!("{ROOT}/{p}"), false);
            }
            // Double Cash and Fast Track don't exist in the clone.
            for p in ["DoubleCashToggle", "FastTrackToggle"] {
                n.set_active(&format!("{MODS}/Content/ScrollRect/Content/ExcludedSlots/{p}"), false);
            }
            // Inset the main scroll viewport so scrolled rows clip cleanly below TopInfo.
            if let Some(vp) = n.find_mut(VIEWPORT) {
                vp.rt.pos.y -= 80.0;
                vp.rt.size.y -= 160.0;
            }
            n.set_active(&format!("{ROOT}/Play"), true);
            n.set_text(&format!("{ROOT}/Play/PlayBtn/Label"), "Done");
            n.set_text(&format!("{ROOT}/TopInfo/Title"), "Custom Rules");
            // Done left of Reset, both sized cleanly so Done clears TopInfo/Banner (-728..+728) and
            // Reset (the game's 590 wide ones overlap here).
            if let Some(play) = n.find_mut(&format!("{ROOT}/Play")) {
                play.rt.pos.x = 1015.0;
                play.rt.size.x = 540.0;
            }
            if let Some(btn) = n.find_mut(&format!("{ROOT}/Play/PlayBtn")) {
                btn.rt.pos.x = -270.0;
                btn.rt.size.x = 540.0;
            }
            if let Some(reset) = n.find_mut(&format!("{ROOT}/Reset")) {
                reset.rt.pos.x = 1595.0;
                reset.rt.size.x = 540.0;
            }
            if let Some(btn) = n.find_mut(&format!("{ROOT}/Reset/ClearBtn")) {
                btn.rt.size.x = 540.0;
            }
            // The game's map panel (MapSelect: the map's picture and name over a brown insert, its plus
            // button) stays; Custom Map hangs under it, in the panel's free space. The rest of the
            // top section starts higher, where the hidden challenge name and Random button were.
            let custom_map = n.find(&format!("{ROOT}/Reset")).cloned().map(|r| {
                let mut b = small_button(&blue_button(&r, "Blue", None), CUSTOM_MAP_BTN, "Custom Map", vec2(-10.0, -925.0), vec2(620.0, 140.0));
                place(&mut b, vec2(0.5, 1.0), vec2(0.5, 0.5), vec2(-10.0, -925.0), vec2(620.0, 140.0));
                b
            });
            if let (Some(b), Some(map)) = (custom_map, n.find_mut(&format!("{MAIN}/TopArea/MapSelect"))) { map.children.push(b); }
            for p in ["TopArea", "CollapsibleArea"] {
                if let Some(x) = n.find_mut(&format!("{MAIN}/{p}")) { x.rt.pos.y += TOP_BAND; }
            }
            if let Some(rules) = n.find_mut(RULES) {
                // The game's Round Set dropdown (RoundsetDropdown) is as wide as the Special Conditions
                // one, under it; it shows the match's round set (the mode's, a boss's or a mod's).
                // Right of it, ours (DEVIATIONS.md): Boss, the Start Round label and an input-wide
                // dropdown again: none, or a boss Normal / Elite (Challenge::boss).
                let special = rules.children.iter().find(|c| c.name == "SpecialConditionsDropdown").map(|c| c.rt.clone());
                if let (Some(sp), Some(d)) = (special, rules.children.iter_mut().find(|c| c.name == "RoundsetDropdown")) {
                    d.rt.pos.x = sp.pos.x;
                    d.rt.size.x = sp.size.x;
                    d.rt.amin = sp.amin;
                    d.rt.amax = sp.amax;
                    d.children.retain(|c| c.name != "Template");
                    if let Some(t) = d.children.iter_mut().find(|c| c.name == "Label" || c.name == "Text").and_then(|c| c.txt.as_mut()) {
                        t.auto = true;
                        t.min = 30.0;
                        t.max = t.size.max(60.0);
                    }
                }
                boss_controls(rules);
            }
            if let Some(list) = n.find_mut(&format!("{RULES}/BossDropdown")).and_then(|d| {
                let i = d.children.iter().position(|c| c.name == "Template")?;
                Some(d.children.remove(i))
            }) {
                boss_list = Some(list);
            }
            // The modifiers' info panel: what to do (a hovered modifier's name over it).
            n.set_text(&format!("{MODS}/Content/InfoPanel/Title"), "Modifiers");
            n.set_text(&format!("{MODS}/Content/InfoPanel/Description"), &crate::lang::ours(MODIFIERS_HINT));
            // The Mods section: 58.0's own row, else the modifiers' row again at the bottom; and
            // the modifiers' screen again for the mods.
            if let Some(area) = n.find_mut(&format!("{MAIN}/CollapsibleArea")).filter(|a| !a.children.iter().any(|c| c.name == "AddModsSettingsDisplay")) {
                if let Some(mut row) = area.children.iter().find(|c| c.name == "ModifierSettingsDisplay").cloned() {
                    row.name = "ModsDisplay".into();
                    area.children.push(row);
                }
            }
            // The Mods row first, above the towers and every slider, as one compact strip: the
            // game's Add button (its Edit button is the same screen) and the mods added.
            if let Some(area) = n.find_mut(&format!("{MAIN}/CollapsibleArea")) {
                if let Some(at) = area.children.iter().position(|c| c.name == "AddModsSettingsDisplay" || c.name == "ModsDisplay") {
                    let row = area.children.remove(at);
                    area.children.insert(0, row);
                }
            }
            if let Some(row) = n.find_mut(GAME_MOD_ROW) {
                compact_mod_row(row);
            }
            if let Some(editor) = n.find_mut(ROOT) {
                if let Some(at) = editor.children.iter().position(|c| c.name == "ChallengeModifierSettings") {
                    let mut screen = editor.children[at].clone();
                    screen.name = "ChallengeModSettings".into();
                    editor.children.insert(at + 1, screen);
                }
            }
            n.set_text(&format!("{MOD_SCREEN}/Content/ExcludedBanner/ExcludedLbl"), &crate::lang::ours("Mods Excluded"));
            n.set_text(&format!("{MOD_SCREEN}/Content/IncludedBanner/IncludedLbl"), &crate::lang::ours("Mods Included"));
            n.set_text(&format!("{MOD_SCREEN}/Content/InfoPanel/Title"), "Mods");
            n.set_text(&format!("{MOD_SCREEN}/Content/InfoPanel/Description"), &crate::lang::ours(MODS_HINT));
            n
        });
        let mut node = node;
        // The towers strip's tile; the strip lists the towers available (filled in bind).
        let slot = node.as_mut().and_then(|n| n.find_mut(&format!("{SELECT}/IncludedBg/ScrollRect/Viewport/Content/IncludedSlots")))
            .and_then(|s| std::mem::take(&mut s.children).into_iter().next());
        let strip_tile = node.as_mut().and_then(|n| n.find_mut(STRIP)).and_then(|s| std::mem::take(&mut s.children).into_iter().next());
        // The mods grids' tile (a modifier's), the grids emptied.
        let mut mod_tile = None;
        let mod_cell = node.as_ref().and_then(|n| n.find(GAME_MOD_ROW)).and_then(mod_cell);
        let mod_row = if node.as_ref().is_some_and(|n| n.find(GAME_MOD_ROW).is_some()) { GAME_MOD_ROW } else { MOD_ROW };
        if let Some(n) = node.as_mut() {
            if let Some(strip) = n.find_mut(MOD_STRIP) {
                strip.children.clear();
            }
            for grid in ["ExcludedSlots", "IncludedSlots"] {
                if let Some(g) = n.find_mut(&format!("{MOD_SLOTS}/{grid}")) {
                    let tiles = std::mem::take(&mut g.children);
                    if mod_tile.is_none() {
                        mod_tile = tiles.into_iter().next();
                    }
                }
            }
        }
        // Presets: the buttons' prototypes, the list panel's background, the Presets button on the
        // mods row and the list's screen (filled in bind).
        let preset_protos = node.as_ref().and_then(|n| {
            let (reset, play) = (n.find(&format!("{ROOT}/Reset"))?.clone(), n.find(&format!("{ROOT}/Play"))?.clone());
            Some((blue_button(&reset, "Blue", None), play, reset))
        });
        let preset_bg = node.as_ref().and_then(|n| n.find(&format!("{mod_row}/Bg")).cloned()).map(|mut b| { b.children.clear(); b });
        if let (Some(n), Some((blue, _, _))) = (node.as_mut(), preset_protos.as_ref()) {
            // Top left, outside the panel (they change the whole setup): Presets and Save.
            let buttons: Vec<Node> = [(PRESETS_BTN, crate::lang::ours("Presets").as_str(), -1595.0), (PRESETS_SAVE_BTN, "Save", -1015.0)].iter().map(|(name, label, x)| {
                let mut b = small_button(blue, name, label, vec2(*x, -150.0), vec2(540.0, 180.0));
                place(&mut b, vec2(0.5, 1.0), vec2(0.5, 0.5), vec2(*x, -150.0), vec2(540.0, 180.0));
                b
            }).collect();
            if let Some(root_node) = n.find_mut(ROOT) {
                // (Beside Play and Reset, under the sub-screens' Lightbox.)
                let at = root_node.children.iter().position(|c| c.name == "TopInfo").map_or(root_node.children.len(), |i| i + 1);
                root_node.children.splice(at..at, buttons);
                for screen in [PRESETS_SCREEN, MOD_SETTINGS_SCREEN] {
                    root_node.children.push(Node::from_json(&serde_json::json!({"name":screen,"active":false,
                        "rect":{"anchor_min":[0.0,0.0],"anchor_max":[1.0,1.0],"pos":[0.0,0.0],"size":[0.0,0.0],"pivot":[0.5,0.5],"scale":[1.0,1.0]},"comps":[]})));
                }
            }
        }
        let (tower_sets, tower_upgrades, mode_starts) = std::fs::read(root.join("game/game.json")).ok().and_then(|b| towers_of(&b)).unwrap_or_default();
        let mut upgrade_icons = HashMap::new();
        for e in std::fs::read_dir(root.join("ui/upgrades")).into_iter().flatten().flatten() {
            let f = e.file_name().to_string_lossy().to_string();
            if let Some(stem) = f.strip_suffix(".png") {
                upgrade_icons.insert(crate::ui::icon_key(stem), stem.to_string());
            }
        }
        let upgrade_abilities: HashSet<String> = std::fs::read_to_string(root.join("ui/runtime/upgrade_abilities.json")).ok()
            .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        Self { node, open: false, sub: Sub::Main, rules: Challenge::default(), focus: None, drag: None, towers: Vec::new(), shop_towers: Vec::new(), synced: Vec::new(), mod_info: None,
            mod_info_motion: std::fs::read(root.join("ui/runtime/MailboxUI.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default(),
            restricting: 0, loc, view: None, boss_checked: false, dropped: None, solo_mode: None, boss_list, lists: Default::default(), path_grip: None, slot, strip_tile, opened_now: false,
            mods: Vec::new(), picked: Vec::new(), view_mods: None, mod_tile, mod_cell, mod_row, mod_icons: false, setting_mod: 0,
            mode_starts, tower_sets, tower_upgrades, upgrade_icons, upgrade_abilities, map_label: String::new(), map_sprite: None,
            root: root.to_owned(), presets: crate::presets::Presets::load(root), presets_scroll: 0.0, settings_scroll: 0.0, preset_drag: None, left_on_press: false, map_key: String::new(), map_change: None, bosses: boss_choices(root), preset_protos, preset_bg,
            catalog: crate::mod_catalog::Worker::new(root), catalogue: None, installing: Vec::new(), ask: None, popup: None, wanted: Vec::new(), renaming: None, blur: None, backdrop: None }
    }

    /// The map's name for the Map button (set before `open`).
    pub fn set_map_label(&mut self, name: &str) {
        self.map_label = name.to_owned();
    }

    /// The map panel's picture: the map's sprite, none for a custom map.
    pub fn set_map_sprite(&mut self, sprite: Option<&str>) {
        self.map_sprite = sprite.map(str::to_owned);
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens on `rules` (a room's, or the defaults), with the lobby's difficulty and mode names
    /// shown, every tower the shop has, the mods that can be added (`mod_entries`) and the ones
    /// added (`picked`).
    #[allow(clippy::too_many_arguments)]
    pub fn open(&mut self, rules: Challenge, view_only: bool, difficulty: &str, mode: &str, towers: Vec<(String, Option<String>, bool)>, mods: Vec<ModEntry>, picked: Vec<String>) {
        self.view = view_only.then(|| rules.clone());
        self.boss_checked = false;
        self.dropped = None;
        self.solo_mode = None;
        self.rules = rules;
        self.view_mods = view_only.then(|| picked.clone());
        self.mods = mods;
        self.picked = picked;
        self.lists.reset();
        self.path_grip = None;
        self.mod_icons = false;
        self.presets = crate::presets::Presets::load(&self.root);
        self.presets_scroll = 0.0;
        self.preset_drag = None;
        self.renaming = None;
        self.ask = None;
        if !view_only && self.catalogue.is_none() { self.catalog.fetch_index(); }
        // (A shop entry without an icon: its MonkeyIcons sprite by id.)
        self.towers = towers.into_iter().map(|(id, icon, hero)| { let icon = icon.or_else(|| (id != CHOSEN_HERO).then(|| format!("{id}Icon"))); (id, icon, hero) }).collect();
        self.shop_towers = std::mem::take(&mut self.towers);
        self.mod_info = None;
        self.sync_towers(false);
        // Heroes have no upgrade paths: the restrictions open on the first tower.
        self.restricting = self.towers.iter().position(|t| !t.2).unwrap_or(0);
        self.open = true;
        self.opened_now = true;
        self.sub = Sub::Main;
        // Autotest: RRBTD6_CHALLENGE_SUB=modifiers|towers|restrictions|modsettings opens on that
        // screen; RRBTD6_CHALLENGE_MODS=<id,id> adds those mods (modsettings: the first with settings).
        if std::env::var_os("RRBTD6_AUTOTEST").is_some() {
            // RRBTD6_CHALLENGE_BOSS=<family>[,elite]: that boss in the rules; "on": the box ticked,
            // none chosen; RRBTD6_CHALLENGE_BOSS_OPEN: the boss list open.
            if let Ok(b) = std::env::var("RRBTD6_CHALLENGE_BOSS") {
                let (family, elite) = b.split_once(',').map_or((b.as_str(), false), |(f, e)| (f, e == "elite"));
                if family == "on" { self.boss_checked = true; } else { set_boss(&mut self.rules, Some((family.to_owned(), elite)), &self.root.clone()); }
            }
            self.dropped = std::env::var_os("RRBTD6_CHALLENGE_BOSS_OPEN").map(|_| Drop::Boss);
            if let Ok(ids) = std::env::var("RRBTD6_CHALLENGE_MODS") {
                self.picked = ids.split(',').filter(|id| self.mods.iter().any(|m| m.id == *id)).map(str::to_owned).collect();
            }
            self.setting_mod = self.mods.iter().position(|m| self.picked.contains(&m.id) && !m.settings.is_empty()).unwrap_or(0);
            self.sub = match std::env::var("RRBTD6_CHALLENGE_SUB").as_deref() {
                Ok("modsettings") => Sub::ModSettings,
                Ok("modifiers") => Sub::Modifiers,
                Ok("towers") => Sub::Towers,
                Ok("restrictions") => Sub::Restrictions,
                Ok("mods") => Sub::Mods,
                Ok("presets") => Sub::Presets,
                _ => Sub::Main,
            };
        }
        // (The towers screen's own first tower: heroes have no paths.)
        if let Some(i) = self.included().into_iter().find(|&i| !self.towers[i].2) { self.restricting = i; }
        // Autotest: RRBTD6_PRESET_RENAME=<name> opens that preset's name field; RRBTD6_PRESET_DELETE=<name>
        // asks to delete it (screenshots).
        if std::env::var_os("RRBTD6_AUTOTEST").is_some() {
            // (RRBTD6_CHALLENGE_SCROLL also scrolls a mod's settings page.)
            self.settings_scroll = std::env::var("RRBTD6_CHALLENGE_SCROLL").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
            self.renaming = std::env::var("RRBTD6_PRESET_RENAME").ok().map(|n| (n.clone(), n, false));
            // RRBTD6_PRESET_SCROLL=<canvas units>: the list scrolled that far.
            if let Some(v) = std::env::var("RRBTD6_PRESET_SCROLL").ok().and_then(|v| v.parse().ok()) { self.presets_scroll = v; }
            if let Ok(n) = std::env::var("RRBTD6_PRESET_DELETE") { self.ask = Some(Ask::Delete(n)); }
        }
        self.focus = None;
        self.drag = None;
        // (RRBTD6_CHALLENGE_SCROLL=<canvas units>: every list of the editor that far down.)
        if let Some(v) = std::env::var_os("RRBTD6_AUTOTEST").and_then(|_| std::env::var("RRBTD6_CHALLENGE_SCROLL").ok()).and_then(|v| v.parse().ok()) {
            for content in [CONTENT, INCLUDED_CONTENT, EXCLUDED_CONTENT, RESTRICT_CONTENT, MOD_SLOTS] { self.lists.set_offset(content, v); }
        }
        if let Some(n) = self.node.as_mut() {
            n.set_text(&format!("{RULES}/DifficultyDropdown/Text"), difficulty);
            n.set_text(&format!("{RULES}/GameModeDropdown/Text"), mode);
            n.set_text(&format!("{ROOT}/Play/PlayBtn/Label"), if view_only { "Close" } else { "Done" });
            n.set_active(&format!("{ROOT}/Reset"), !view_only);
            n.set_text(&format!("{MOD_SCREEN}/Content/InfoPanel/Description"), &crate::lang::ours(if view_only { MODS_VIEW_HINT } else { MODS_HINT }));
            n.set_active(&format!("{MOD_SCREEN}/Content/InfoPanel/RemoveBtn"), !view_only);
            n.set_active(&format!("{GAME_MOD_ROW}/AddBtn"), !view_only);
        }
    }

    /// The mods grids' tiles: (included, excluded); a guest sees only the room's.
    fn mod_tiles(&self) -> (Vec<Node>, Vec<Node>) {
        let Some(proto) = self.mod_tile.as_ref() else { return Default::default() };
        let (mut inc, mut exc) = (Vec::new(), Vec::new());
        for (i, m) in self.mods.iter().enumerate() {
            let on = self.picked.contains(&m.id);
            if !on && self.view.is_some() {
                continue;
            }
            let mut t = proto.clone();
            t.name = format!("M{i}");
            t.active = true;
            t.set_text("Lbl", &m.name);
            t.set_sprite("Icon", Some(&mod_sprite(m)));
            // (ModifierSettingsButton: the add jewel while excluded, the remove one included;
            // neither on one that can't be added, nor for a guest.)
            t.set_active("AddBtn", !on && m.issue.is_none() && self.view.is_none());
            t.set_active("RemoveBtn", on && self.view.is_none());
            if m.issue.is_some() {
                t.set_img_color("BG", Color::new(0.6, 0.6, 0.6, 1.0));
                t.set_img_color("Icon", Color::new(1.0, 1.0, 1.0, 0.5));
            }
            if on { inc.push(t) } else { exc.push(t) }
        }
        (inc, exc)
    }

    fn name(&self, id: &str) -> String {
        self.mod_of(id).map(|m| m.2.to_owned()).or_else(|| self.loc.get(id).cloned()).unwrap_or_else(|| crate::spaced(id))
    }

    /// The match's own difficulty and mode (game.json's name), chosen here: a single-player match. Call after `open`.
    pub fn choose_mode(&mut self, name: &str) {
        self.solo_mode = (0..3).find_map(|d| editor_modes(d).iter().position(|m| m.1 == name).map(|m| (d, m))).or(Some((1, 0)));
    }
    /// The chosen one, as game.json names it.
    pub fn chosen_mode(&self) -> Option<&'static str> {
        self.solo_mode.map(|(d, m)| editor_modes(d)[m].1)
    }
    /// An open list's rows (text, picture) and the chosen one.
    fn drop_rows(&self, drop: Drop) -> (Vec<(String, Option<String>)>, Option<usize>) {
        let word = |k: &str, or: &str| self.loc.get(k).cloned().unwrap_or_else(|| or.to_owned());
        let (d, m) = self.solo_mode.unwrap_or((1, 0));
        match drop {
            Drop::Boss => {
                let boss = self.rules.boss.as_ref();
                let art = if boss.is_some_and(|b| b.elite) { "eliteBtn" } else { "normalBtn" };
                (self.bosses.iter().map(|f| (word(f, f), crate::boss_event::sprite(&self.root, f, art))).collect(), self.bosses.iter().position(|f| boss.is_some_and(|b| b.family == *f)))
            }
            Drop::Difficulty => (["Easy", "Medium", "Hard"].iter().map(|x| (word(x, x), None)).collect(), Some(d)),
            Drop::Mode => (editor_modes(d).iter().map(|x| (word(&format!("Mode {}", x.0), &crate::spaced(x.0)), None)).collect(), Some(m)),
        }
    }

    /// The mod that makes tower `id`: (its name, the tower copied, the copy's name).
    fn mod_of(&self, id: &str) -> Option<(&str, &str, &str)> {
        self.mods.iter().filter(|m| self.picked.contains(&m.id))
            .find_map(|m| m.towers.iter().find(|t| t.0 == id).map(|t| (m.name.as_str(), t.1.as_str(), t.2.as_str())))
    }
    /// VERIFIED-DECOMP ChallengeCustomTowers.Build (58.2 @0x180c6e440) and ChallengeTowerList.Sync / Add (@0x180560f60 / @0x180560950): the towers
    /// made by the mods added are in the lists with the game's own (a hero after the last hero, a tower at the end). A new one joins the rules (a
    /// tower any number, a hero 0), one whose mod is gone leaves them. `changed`: the mods were changed here, not as the editor opened.
    fn sync_towers(&mut self, changed: bool) {
        let all: HashSet<&str> = self.mods.iter().flat_map(|m| m.towers.iter().map(|t| t.0.as_str())).collect();
        let mut list: Vec<_> = self.shop_towers.iter().filter(|t| !all.contains(t.0.as_str())).cloned().collect();
        for (id, base, _) in self.mods.iter().filter(|m| self.picked.contains(&m.id)).flat_map(|m| &m.towers) {
            if list.iter().any(|t| t.0 == *id) { continue; }
            let of = list.iter().find(|t| t.0 == *base);
            let (icon, hero) = of.map_or_else(|| (Some(format!("{base}Icon")), false), |t| (t.1.clone(), t.2));
            let at = if hero { list.iter().rposition(|t| t.2).map_or(0, |i| i + 1) } else { list.len() };
            list.insert(at, (id.clone(), icon, hero));
        }
        if changed && !self.rules.towers.is_empty() {
            let gone = |id: &str| all.contains(id) && !list.iter().any(|t| t.0 == id);
            self.rules.towers.retain(|t| !gone(&t.tower));
            for t in list.iter().filter(|t| !t.2 && all.contains(t.0.as_str()) && !self.towers.iter().any(|o| o.0 == t.0)) {
                if !self.rules.towers.iter().any(|r| r.tower == t.0) {
                    self.rules.towers.push(ChallengeTower { tower: t.0.clone(), max: -1, blocked: [0; 3] });
                }
            }
            // (None left is not "every tower".)
            if self.rules.towers.is_empty() {
                self.rules.towers.push(ChallengeTower { tower: String::new(), max: 0, blocked: [0; 3] });
            }
        }
        let shown = self.towers.get(self.restricting).map(|t| t.0.clone());
        self.towers = list;
        self.restricting = self.towers.iter().position(|t| Some(&t.0) == shown.as_ref()).or_else(|| self.towers.iter().position(|t| !t.2)).unwrap_or(0);
        self.synced = self.picked.clone();
    }
    /// ModTowerMarker.OnPointerClick (58.2 @0x180cd55e0) -> ChallengeCustomTowers.DescribeAsync (@0x180c928d0): "{0}\nFrom the mod: {1}".
    fn show_mod_info(&mut self, n: &Node, tile: &str, i: usize) {
        let (Some((of, _, name)), Some(r)) = (self.towers.get(i).and_then(|t| self.mod_of(&t.0)), n.rect(tile)) else { return };
        let words = self.loc.get("XFromTheModX").map_or("{0}\nFrom the mod: {1}", |s| s.as_str()).replace("\\n", "\n");
        let text = words.replace("{1}", of).replace("{0}", name);
        self.mod_info = Some((text, vec2(r.x + r.w * 0.5, r.y + r.h * 0.5), get_time()));
    }
    /// BTD6's ModTowerInfoPopup prefab (setup doesn't extract it: its nodes are laid out here). ShowAt (58.2 @0x180cbe910) puts the bubble's
    /// pivot on the marker and keeps the bubble inside the screen; TimedInfoPopup (@0x180840650) closes it after showSeconds, 3, or at a press.
    fn draw_mod_info(&mut self, full: R, ctx: &mut Ctx) {
        let Some((text, at, since)) = self.mod_info.as_ref().filter(|i| get_time() - i.2 < 3.0) else { self.mod_info = None; return };
        let k = ctx.scale.max(1e-3);
        let at = vec2(at.x / k, ctx.canvas_h - at.y / k) - full.min - full.size * 0.5;
        let pos = mod_info_spot(at, full.size);
        let image = |kind: i32, sprite: &str| serde_json::json!([{"type": "Image", "enabled": true, "m_Type": kind, "m_FillCenter": 1, "m_PixelsPerUnitMultiplier": 1.0, "color": [1.0, 1.0, 1.0, 1.0], "sprite": sprite}]);
        let mut node = Node::from_json(&serde_json::json!({"name": "ModTowerInfoPopup", "active": true, "comps": [],
            "rect": {"anchor_min": [0.0, 0.0], "anchor_max": [1.0, 1.0], "pos": [0.0, 0.0], "size": [0.0, 0.0], "pivot": [0.5, 0.5], "scale": [1.0, 1.0], "rot_z": 0.0},
            "children": [{"name": "Bubble", "active": true, "comps": [],
                "rect": {"anchor_min": [0.5, 0.5], "anchor_max": [0.5, 0.5], "pos": [pos.x, pos.y], "size": MOD_INFO_SIZE, "pivot": MOD_INFO_PIVOT, "scale": [1.0, 1.0], "rot_z": 0.0},
                "children": [
                    {"name": "Panel", "active": true, "children": [], "comps": image(1, "SpeechBubbleSquare"),
                        "rect": {"anchor_min": [0.0, 0.0], "anchor_max": [1.0, 1.0], "pos": [0.0, 88.0], "size": [0.0, 0.0], "pivot": [0.82, -0.2], "scale": [1.0, 1.0], "rot_z": 0.0}},
                    {"name": "Point", "active": true, "children": [], "comps": image(0, "SpeechBubblePoint2"),
                        "rect": {"anchor_min": [1.0, 0.0], "anchor_max": [1.0, 0.0], "pos": [-716.0, 75.0], "size": [128.0, 70.0], "pivot": [0.5, 0.5], "scale": [-1.0, 1.0], "rot_z": 0.0}},
                    {"name": "PopUpDescription", "active": true, "children": [], "comps": [{"type": "TextMeshProUGUI", "enabled": true, "m_text": "", "m_fontSize": 55.0,
                        "m_fontSizeMin": 40.0, "m_fontSizeMax": 70.0, "m_enableAutoSizing": 1, "m_HorizontalAlignment": 2, "m_VerticalAlignment": 512, "m_TextWrappingMode": 1,
                        "color": [0.251, 0.1059, 0.0235, 1.0], "font": "Btd6FontBodySDF", "material": "Btd6FontBodySDF Material"}],
                        "rect": {"anchor_min": [0.0, 0.0], "anchor_max": [1.0, 1.0], "pos": [8.35, 51.0], "size": [-107.3, -79.4], "pivot": [0.5, 1.0], "scale": [1.0, 1.0], "rot_z": 0.0}}]}]}));
        if let Some(t) = node.find_mut("Bubble/PopUpDescription").and_then(|n| n.txt.as_mut()) {
            t.text = text.clone();
            t.as_is = true;
        }
        // (The Mailbox's BinToggleInfoPopup has the same animator controller, PopUpTextBox.)
        let scale = pop_scale(&self.mod_info_motion, (get_time() - since) as f32);
        if let Some(b) = node.find_mut("Bubble") { b.rt.scale = scale; }
        draw_tree(&mut node, full, ctx);
    }
    /// The towers' current rules: listed ones with a max other than 0 (AddRemoveTower leaves an
    /// excluded one at max 0). An empty list is every tower, any number, and the player's own
    /// hero (ChosenPrimaryHero): at most one hero is ever included.
    fn included(&self) -> Vec<usize> {
        (0..self.towers.len()).filter(|&i| {
            let (id, _, hero) = &self.towers[i];
            if self.rules.towers.is_empty() { !hero || id == CHOSEN_HERO } else { self.rules.towers.iter().any(|t| &t.tower == id && t.max != 0) }
        }).collect()
    }
    /// (The first edit of "every tower" lists them all: towers any number, the chosen hero once.)
    fn materialize(&mut self) {
        if self.rules.towers.is_empty() {
            self.rules.towers = self.towers.iter().filter(|t| !t.2 || t.0 == CHOSEN_HERO)
                .map(|t| ChallengeTower { tower: t.0.clone(), max: if t.2 { 1 } else { -1 }, blocked: [0; 3] }).collect();
        }
    }
    fn entry(&mut self, i: usize) -> &mut ChallengeTower {
        self.materialize();
        let (id, hero) = (self.towers[i].0.clone(), self.towers[i].2);
        if !self.rules.towers.iter().any(|t| t.tower == id) {
            self.rules.towers.push(ChallengeTower { tower: id.clone(), max: if hero { 1 } else { -1 }, blocked: [0; 3] });
        }
        self.rules.towers.iter_mut().find(|t| t.tower == id).unwrap()
    }
    /// ChallengeEditor.AddRemoveTower (@0x180c80ce0): an included tower goes to Excluded with
    /// max 0 and no blocked tiers; an excluded one comes back with no blocked tiers and max -1
    /// (a hero: 1, and any other hero included goes to Excluded: one hero at most).
    fn add_remove(&mut self, i: usize) {
        let include = !self.included().contains(&i);
        let hero = self.towers[i].2;
        let e = self.entry(i);
        e.blocked = [0; 3];
        e.max = if !include { 0 } else if hero { 1 } else { -1 };
        if include && hero {
            let id = self.towers[i].0.clone();
            let heroes: Vec<String> = self.towers.iter().filter(|t| t.2 && t.0 != id).map(|t| t.0.clone()).collect();
            for t in self.rules.towers.iter_mut().filter(|t| heroes.contains(&t.tower)) {
                t.max = 0;
                t.blocked = [0; 3];
            }
        }
        // (Rules keep only the towers available: an excluded one is simply not listed; every
        // tower excluded keeps a max-0 entry so the list isn't "every tower".)
        self.rules.towers.retain(|t| t.max != 0 && !t.tower.is_empty());
        if self.rules.towers.is_empty() {
            self.rules.towers.push(ChallengeTower { tower: String::new(), max: 0, blocked: [0; 3] });
        }
    }

    /// ApplyAllUpgradesConfirmed @0x180d4b800 / ResetAllUpgradesConfirmed @0x180d4d3f0: every tower of the restrictions' list.
    fn block_all(&mut self, blocked: [u8; 3]) {
        self.materialize();
        let towers = &self.towers;
        for t in self.rules.towers.iter_mut().filter(|t| t.max != 0 && towers.iter().any(|x| !x.2 && x.0 == t.tower)) { t.blocked = blocked; }
    }

    /// The open screen's ScrollRects, an inner one first.
    fn lists(&self, n: &Node) -> Vec<crate::list_scroll::List> {
        let list = |view: String, content: &str, axis: usize, sensitivity: f32| crate::list_scroll::List { view, content: content.to_owned(), axis, sensitivity, start: 0.0, length: None };
        match self.sub {
            Sub::Main => {
                // (The last row, the mods, ends the content: Everything's own height runs on.)
                let scale = n.find(MAIN).map_or(0.0, |e| if e.rt.size.y > 0.0 { e.unclipped_screen.h / e.rt.size.y } else { 0.0 });
                let last = n.find(MOD_ROW).or_else(|| n.find(&format!("{MAIN}/CollapsibleArea/ModifierSettingsDisplay"))).map(|m| m.unclipped_screen);
                let top = n.find(CONTENT).map(|c| c.unclipped_screen.y);
                let mut main = list(VIEWPORT.to_owned(), CONTENT, 1, 300.0);
                main.length = match (last, top) { (Some(l), Some(t)) if scale > 0.0 && l.h > 0.0 => Some((l.bottom() - t) / scale + 40.0), _ => None };
                let mut all = vec![list(STRIP.trim_end_matches("/TowerContent").to_owned(), STRIP, 0, 300.0)];
                if self.mod_row == GAME_MOD_ROW { all.push(list(MOD_STRIP.trim_end_matches("/Content").to_owned(), MOD_STRIP, 0, 150.0)); }
                all.push(main);
                all
            }
            Sub::Towers => [INCLUDED_CONTENT, EXCLUDED_CONTENT].map(|c| list(c.trim_end_matches("/Content").to_owned(), c, 1, 150.0)).into(),
            Sub::Restrictions => {
                let mut l = list(RESTRICT_CONTENT.trim_end_matches("/Content").to_owned(), RESTRICT_CONTENT, 1, 150.0);
                // (Its content hangs by its bottom edge from the window's middle: its top on the window's. It has the prefab's
                // 29 places; more towers, a mod's, make it longer.)
                let height = |p: &str| n.find(p).map_or(0.0, |x| x.rt.size.y);
                l.start = height(&l.view) * 0.5 - height(RESTRICT_CONTENT);
                l.length = Some(height(RESTRICT_CONTENT).max(height(RESTRICT_GRID)));
                vec![l]
            }
            Sub::Mods => {
                let mut l = list(format!("{MOD_SCREEN}/Content/ScrollRect"), MOD_SLOTS, 1, SLOT_ROW);
                let rows = |grid: &str| n.find(&format!("{MOD_SLOTS}/{grid}")).map_or(0, |g| g.children.len().div_ceil(2));
                l.length = Some(rows("ExcludedSlots").max(rows("IncludedSlots")) as f32 * SLOT_ROW);
                vec![l]
            }
            Sub::Modifiers | Sub::Presets | Sub::ModSettings => Vec::new(),
        }
    }

    /// The name of a tower's category, as its card's frame has it (TowerContainer<name>).
    pub fn category(&self, id: &str, is_hero: bool) -> &'static str {
        let set = self.tower_sets.get(id).copied().unwrap_or(if is_hero { 16 } else { 1 });
        match (is_hero, set) {
            (true, _) | (_, 16) => "Hero",
            (_, 2) => "Military",
            (_, 4) => "Magic",
            (_, 8) => "Support",
            _ => "Primary",
        }
    }

    /// A mode's own cash, lives and rounds.
    pub fn mode_start(&self, mode: &str) -> crate::custom_card::Start {
        self.mode_starts.get(mode).copied().unwrap_or_default()
    }

    fn style_tower_card(&self, t: &mut Node, id: &str, icon: Option<&str>, is_hero: bool, blocked: [u8; 3]) {
        let of = self.mod_of(id);
        t.set_active(MARKER, of.is_some());
        if let Some(icon) = t.find_mut(&format!("{MARKER}/Icon")) { icon.name = "ModInfoIcon".into(); }
        let category = self.category(of.map_or(id, |m| m.1), is_hero);
        // (The strip's and restrictions' tiles carry the frame on the tile itself; the tower-select
        // TowerPrefab on its BG / GamepadBG children, the prefab's TowerContainerPrimary.)
        let frame = format!("TowerContainer{category}");
        if let Some(img) = t.img.as_mut() {
            img.sprite = Some(frame.clone());
        }
        for bg in ["BG", "GamepadBG"] {
            if t.find(bg).is_some() {
                t.set_sprite(bg, Some(&frame));
            }
        }
        t.set_sprite("Icon", icon);
        t.set_active("Icon", icon.is_some());
        // (TowerData.GetPathDisplayText(emptyStringForMax: true) @0x181406e30: nothing when no
        // tier is blocked; a hero's is empty.)
        t.set_active("PathNumber", !is_hero);
        let text = if blocked == [0; 3] { String::new() } else { format!("{}-{}-{}", 5 - blocked[0], 5 - blocked[1], 5 - blocked[2]) };
        t.set_text("PathNumber", &text);
    }

    /// The tiles of the towers in `group` (Included / Excluded grids), from the TowerPrefab.
    fn tiles(&self, n: &Node, include: bool) -> Vec<Node> {
        let Some(proto) = n.find(&format!("{ROOT}/TowerPrefab")).cloned() else { return Vec::new() };
        let chosen = n.find(&format!("{ROOT}/SelectedHeroPrefab")).cloned();
        let inc = self.included();
        (0..self.towers.len()).filter(|i| inc.contains(i) == include).map(|i| {
            let (id, icon, is_hero) = &self.towers[i];
            // (The player's chosen hero: SelectedHeroPrefab, DisplayTowers' IsChosenHero.)
            let mut t = if id == CHOSEN_HERO { chosen.clone().unwrap_or_else(|| proto.clone()) } else { proto.clone() };
            t.name = format!("T{i}");
            t.active = true;
            let max = if self.rules.towers.is_empty() { -1 } else { self.rules.towers.iter().find(|x| &x.tower == id).map_or(0, |x| x.max) };
            // DCModTowerDisplay.ShowTowerCounts / PlusClicked: an included tower's count, "∞" for
            // any number; a hero has no count and no buttons (one at most).
            let counts = include && !is_hero;
            t.set_active("TowerCountIcon", counts);
            t.set_text("TowerCountIcon/Text", &if max < 0 { "\u{221e}".to_owned() } else { max.to_string() });
            t.set_active("PlusBtn", counts);
            t.set_active("MinusBtn", counts);
            t.set_active("ExcludedIcon", !include);
            let b = self.rules.towers.iter().find(|x| &x.tower == id).map_or([0; 3], |x| x.blocked);
            // (Its prefab's "5-5-5" is a sample: a hero's path text is empty.)
            if id == CHOSEN_HERO { t.set_text("PathNumber", ""); }
            else { self.style_tower_card(&mut t, id, icon.as_deref(), *is_hero, b); }
            t
        }).collect()
    }

    /// Writes the rules being edited into the screen's nodes (texts, ticks, towers, modifiers).
    fn bind(&mut self) {
        let rules = self.rules.clone();
        let focus = self.focus.clone();
        let sub = self.sub;
        let inc = self.included();
        let restricting = self.restricting;
        let tiles = self.node.as_ref().map(|n| (self.tiles(n, true), self.tiles(n, false))).unwrap_or_default();
        let mod_tiles = if sub == Sub::Mods { Some(self.mod_tiles()) } else { None };
        let mods_title = if self.mod_row == GAME_MOD_ROW { "Mods".to_owned() } else { mods_title(&self.mods, &self.picked) };
        let view = self.view.is_some();
        // The round set button: shown while a mod added makes sets (a guest sees the host's pick).
        let options = round_set_options(&self.mods, &self.picked);
        let round_label = Some(()).map(|_| {
            // (The mode's own: "Default"; a boss's set by the boss's name; a mod's by the mod's.)
            rules.round_sets.last().map(|c| options.iter().find(|o| o.0 == *c).map(|o| o.1.clone())
                .or_else(|| crate::boss_event::family(c).map(|f| self.loc.get(f).cloned().unwrap_or_else(|| f.to_owned())))
                .unwrap_or_else(|| c.clone())).unwrap_or_else(|| DEFAULT_TEXT.to_owned())
        });
        // The game's row: a cell for each mod added.
        let cells: Option<Vec<Node>> = self.mod_cell.as_ref().map(|proto| self.mods.iter().enumerate().filter(|(_, m)| self.picked.contains(&m.id)).map(|(i, m)| {
            let mut c = proto.clone();
            c.name = format!("C{i}");
            c.set_sprite("Icon", Some(&mod_sprite(m)));
            c.set_text("Name", &m.name);
            c.set_active("RemoveBtn", !view);
            // (A mod with settings of its own: the gear opens them for this match; the host's.)
            c.children.retain(|x| x.name != "Gear");
            if !view && !m.settings.is_empty() {
                let mut gear = Node::from_json(&serde_json::json!({"name":"Gear","active":true,
                    "rect":{"anchor_min":[0.0,1.0],"anchor_max":[0.0,1.0],"pos":[8.0,-8.0],"size":[80.0,80.0],"pivot":[0.0,1.0],"scale":[1.0,1.0]},
                    "comps":[{"type":"Image","enabled":true,"sprite":GEAR_SPRITE,"m_PreserveAspect":1}]}));
                gear.active = true;
                c.children.push(gear);
            }
            c
        }).collect());
        let mod_row = self.mod_row;
        let restrict_name = self.towers.get(restricting).map(|t| self.name(&t.0)).unwrap_or_default();
        let restrict_id = self.towers.get(restricting).map(|t| t.0.clone()).unwrap_or_default();
        // The restrictions screen's towers (no heroes): the one shown is selected.
        let restrict_tiles: Vec<Node> = self.node.as_ref().and_then(|n| n.find(&format!("{RESTRICT}/TowerPrefab")).cloned()).map(|proto| inc.iter().filter(|&&i| !self.towers[i].2).map(|&i| {
            let (id, icon, is_hero) = &self.towers[i];
            let mut t = proto.clone();
            t.name = format!("R{i}");
            t.active = true;
            t.set_active("Selected", i == restricting);
            let b = rules.towers.iter().find(|x| &x.tower == id).map_or([0; 3], |x| x.blocked);
            self.style_tower_card(&mut t, id, icon.as_deref(), *is_hero, b);
            // (DCModTowerDisplayRestriction.Init: GetPathDisplayText(false), "5-5-5" too.)
            t.set_text("PathNumber", &format!("{}-{}-{}", 5 - b[0], 5 - b[1], 5 - b[2]));
            t
        }).collect()).unwrap_or_default();
        // The main screen's strip: each tower available, with its count limit and paths.
        let chosen_tile = self.node.as_ref().and_then(|n| n.find(&format!("{ROOT}/SelectedHeroPrefab")).cloned());
        // (DisplayTowers @0x180c81900: counts show once a tower has a limit, or a hero more than one; then on every tile with one.)
        let limited = rules.towers.iter().any(|x| x.max > if self.towers.iter().any(|t| t.2 && t.0 == x.tower) { 1 } else { 0 });
        let strip: Vec<Node> = self.strip_tile.as_ref().map(|proto| inc.iter().map(|&i| {
            let (id, icon, is_hero) = &self.towers[i];
            // (DisplayTowers: the chosen hero from selectedHeroDisplayPrefab, in the tile's place.)
            let mut t = match chosen_tile.clone().filter(|_| id == CHOSEN_HERO) {
                Some(mut c) => { c.rt = proto.rt.clone(); c }
                None => proto.clone(),
            };
            t.name = format!("S{i}");
            t.active = true;
            t.set_active("ExcludedIcon", false);
            let max = rules.towers.iter().find(|x| &x.tower == id).map_or(if *is_hero { 1 } else { -1 }, |x| x.max);
            t.set_active("TowerCountIcon", max >= 0 && limited);
            t.set_text("TowerCountIcon/Text", &max.max(0).to_string());
            let b = rules.towers.iter().find(|x| &x.tower == id).map_or([0; 3], |x| x.blocked);
            if id == CHOSEN_HERO {
                t.set_active("PlusBtn", false);
                t.set_active("MinusBtn", false);
                t.set_text("PathNumber", "");
            } else {
                self.style_tower_card(&mut t, id, icon.as_deref(), *is_hero, b);
            }
            t
        }).collect()).unwrap_or_default();
        let restrict_ups = self.tower_upgrades.get(self.mod_of(&restrict_id).map_or(restrict_id.as_str(), |m| m.1)).cloned().unwrap_or_default();
        let restrict_cards: [[(String, Option<String>, bool); 5]; 3] = std::array::from_fn(|k| {
            std::array::from_fn(|tier| {
                let up = restrict_ups.iter().find(|u| u.path == k && u.tier == tier);
                let label = up.map(|u| self.loc.get(&u.name).cloned().unwrap_or_else(|| u.name.clone()))
                    .unwrap_or_else(|| format!("Tier {}", tier + 1));
                let icon = up.and_then(|u| {
                    u.icon.clone().or_else(|| crate::ui::find_icon(&self.upgrade_icons, &u.name, &restrict_id, k, tier))
                });
                let mut key = [b'0'; 3];
                key[k] = b'1' + tier as u8;
                let badge = up.is_some() && self.upgrade_abilities.contains(&format!("{restrict_id}-{}", String::from_utf8_lossy(&key)));
                (label, icon, badge)
            })
        });
        let shown = |d: Drop| self.solo_mode.map(|_| { let (rows, chosen) = self.drop_rows(d); rows[chosen.unwrap_or(0)].0.clone() });
        let (difficulty_text, mode_text) = (shown(Drop::Difficulty), shown(Drop::Mode));
        let (choices, chosen) = self.dropped.map_or((Vec::new(), None), |d| self.drop_rows(d));
        let Some(n) = self.node.as_mut() else { return };
        // (DisplayTowers: Add Restrictions is off with no tower but a hero.)
        n.set_interactable(&format!("{MAIN}/CollapsibleArea/Towers/TowerScrollRect/AddRestrictionsButton"), inc.iter().any(|&i| !self.towers[i].2));
        if let Some(s) = n.find_mut(STRIP) {
            s.children = strip;
        }
        for (i, (input, _)) in INPUTS.iter().enumerate() {
            let shown = match &focus {
                Some((f, text)) if *f == i => format!("{text}|"),
                _ => { let v = input_get(&rules, i); if v < 0 { DEFAULT_TEXT.to_owned() } else { v.to_string() } }
            };
            n.set_text(&format!("{RULES}/{input}/Text Area/Text"), &shown);
        }
        n.set_text(&format!("{RULES}/SpecialConditionsDropdown/Text"), SPECIAL[rules.special as usize]);
        n.set_text(&format!("{RULES}/RoundsetDropdown/Text"), &round_label.unwrap_or_default());
        n.set_active(&format!("{RULES}/RoundsetDropdown/Arrow"), !options.is_empty() && !view);
        // The Boss checkbox, the dropdown (greyed while off, and for a guest), Elite once one is chosen.
        let checked = rules.boss.is_some() || (self.boss_checked && !view);
        let elite = rules.boss.as_ref().is_some_and(|b| b.elite);
        let picture = |family: &str| crate::boss_event::sprite(&self.root, family, if elite { "eliteBtn" } else { "normalBtn" });
        n.set_active(&format!("{RULES}/BossCheck/Tick"), checked);
        n.set_active(&format!("{RULES}/EliteCheck/Tick"), elite);
        n.set_text(&format!("{RULES}/BossDropdown/Text"), &boss_label(rules.boss.as_ref(), &self.loc));
        n.set_active(&format!("{RULES}/BossDropdown/Arrow"), checked && !view);
        let icon = rules.boss.as_ref().and_then(|b| picture(&b.family));
        n.set_active(&format!("{RULES}/BossDropdown/Icon"), icon.is_some());
        n.set_sprite(&format!("{RULES}/BossDropdown/Icon"), icon.as_deref());
        let grey = |n: &mut Node, path: &str, on: bool| {
            n.set_img_gray(path, on);
            if let Some(x) = n.find_mut(path) { for c in &mut x.children { if let Some(i) = c.img.as_mut() { i.gray = on; } } }
        };
        grey(n, &format!("{RULES}/BossCheck"), view);
        grey(n, &format!("{RULES}/EliteCheck"), view || rules.boss.is_none());
        grey(n, &format!("{RULES}/BossDropdown"), view || !checked);
        let dim = Color::new(1.0, 1.0, 1.0, if view || !checked { 0.5 } else { 1.0 });
        n.set_text_color(&format!("{RULES}/BossDropdown/Text"), dim);
        n.set_text_color(&format!("{RULES}/EliteLbl"), Color::new(1.0, 1.0, 1.0, if view || rules.boss.is_none() { 0.5 } else { 1.0 }));
        // A single-player match's own difficulty and mode; a room's are the lobby's (no arrow then).
        for (text, name) in [(difficulty_text, "DifficultyDropdown"), (mode_text, "GameModeDropdown")] {
            n.set_active(&format!("{RULES}/{name}/Arrow"), text.is_some());
            if let Some(t) = &text { n.set_text(&format!("{RULES}/{name}/Text"), t); }
        }
        // The open list: one row per choice (a boss with its picture), the chosen one marked.
        if let Some(list) = self.boss_list.as_mut().filter(|_| !choices.is_empty()) {
            let content = "Viewport/Content";
            let template = list.find(&format!("{content}/Item")).cloned();
            if let Some(mut t) = template {
                t.active = false;
                let h = t.rt.size.y.max(1.0);
                let rows: Vec<Node> = choices.iter().enumerate().map(|(i, (text, pic))| {
                    let mut r = t.clone();
                    r.name = format!("Option{i}");
                    r.active = true;
                    r.rt.pos.y = -(i as f32) * h;
                    r.set_text("Item Label", text);
                    r.set_active("Item Selected", chosen == Some(i));
                    r.set_active("Icon", pic.is_some());
                    r.set_sprite("Icon", pic.as_deref());
                    // (No picture: the text takes its room again, see boss_controls.)
                    if pic.is_none() && let Some(l) = r.find_mut("Item Label") { l.rt.pos.x -= h * 0.5; l.rt.size.x += h; }
                    r
                }).collect();
                let total = h * rows.len() as f32;
                if let Some(c) = list.find_mut(content) {
                    c.rt.size.y = total;
                    c.children = std::iter::once(t).chain(rows).collect();
                }
                // (TMP_Dropdown.Show: hangs under its dropdown, as tall as its rows.)
                list.active = true;
                list.rt.amin = vec2(0.0, 0.0);
                list.rt.amax = vec2(1.0, 0.0);
                list.rt.pivot = vec2(0.5, 1.0);
                list.rt.pos = vec2(0.0, 0.0);
                list.rt.size = vec2(0.0, total);
            }
        }
        n.set_active(SPECIAL_INPUT, rules.special != 0);
        let special = match &focus {
            Some((5, text)) => format!("{text}|"),
            _ => if rules.special_amount < 1 { String::new() } else { rules.special_amount.to_string() },
        };
        n.set_text(&format!("{SPECIAL_INPUT}/Text Area/Text"), &special);
        for (i, (panel, lo, hi)) in SLIDER_RANGES.iter().enumerate() {
            let v = slider_get(&rules, i);
            let t = (v - lo) as f32 / (hi - lo) as f32;
            let s = format!("{SLIDERS}/{panel}/Slider");
            n.set_text(&format!("{s}/Handle Slide Area/Handle/Value"), &slider_text(i, v));
            // (Slider.UpdateVisuals: the handle spans the slide area's height at the value; the
            // fill runs from the left to it.)
            if let Some(h) = n.find_mut(&format!("{s}/Handle Slide Area/Handle")) {
                h.rt.amin = vec2(t, 0.0);
                h.rt.amax = vec2(t, 1.0);
            }
            if let Some(f) = n.find_mut(&format!("{s}/Fill Area/Fill")) {
                f.rt.amin = vec2(0.0, 0.0);
                f.rt.amax = vec2(t, 1.0);
            }
            // The default notch marks 100 % (the handle area is inset 40 on each side).
            if let Some(notch) = n.find_mut(&format!("{s}/DefaultNotch")) {
                let d = (100u32.clamp(*lo, *hi) - lo) as f32 / (hi - lo) as f32;
                notch.rt.amin = vec2(d, 0.5);
                notch.rt.amax = vec2(d, 0.5);
                notch.rt.pos.x = 40.0 - 80.0 * d;
            }
        }
        // The towers row: how many are available, the overall max.
        let count = if rules.towers.is_empty() { "All".to_owned() } else { inc.len().to_string() };
        n.set_text(&format!("{MAIN}/CollapsibleArea/Towers/TowersLabel"), &crate::lang::ours_fmt("Monkeys Available: {0}", &[&count]));
        n.set_active(&format!("{MAIN}/CollapsibleArea/Towers/MaxTowersBanner"), rules.max_towers > 0);
        n.set_text(&format!("{MAIN}/CollapsibleArea/Towers/MaxTowersBanner/Txt"), &format!("{}: {}", self.loc.get("Max").map_or("Max", String::as_str), rules.max_towers));
        // The modifiers included, by name.
        let on: Vec<&str> = MODIFIERS.iter().enumerate().filter(|(i, _)| { let mut r = rules.clone(); *modifier(&mut r, *i) }).map(|(_, m)| m.1).collect();
        n.set_text(&format!("{MAIN}/CollapsibleArea/ModifierSettingsDisplay/Title"), &if on.is_empty() { "Modifiers Included: none".to_owned() } else { format!("Modifiers Included: {}", on.join(", ")) });
        n.set_text(&format!("{mod_row}/Title"), &mods_title);
        if let (Some(cells), Some(strip)) = (cells, n.find_mut(MOD_STRIP)) {
            strip.children = cells;
        }
        // A sub-screen (TowerSelect, TowerRestrictions, the modifiers' and mods' screens) opens
        // over the whole editor: ChallengeEditor.TowerSelectClicked @0x180c86af0 only sets the
        // screen active, and its Bg Lightbox dims the rules, title and buttons under it (they take
        // no input while it shows). Only the presets (ours) replace the rules panel.
        n.set_active(&format!("{ROOT}/Container/ScrollArea"), true);
        n.set_active(&format!("{ROOT}/Play"), sub != Sub::Presets);
        n.set_active(&format!("{ROOT}/Reset"), sub != Sub::Presets && !view);
        // The map panel: the map's picture and name (a guest sees the room's; only the host picks).
        n.set_text(&format!("{MAP_PANEL}/MapName"), &self.map_label);
        n.set_sprite(&format!("{MAP_PANEL}/MapMask/MapImage"), Some(self.map_sprite.as_deref().unwrap_or(CUSTOM_MAP_ICON)));
        if let Some(i) = n.find_mut(&format!("{MAP_PANEL}/MapMask/MapImage")).and_then(|x| x.img.as_mut()) { i.preserve = self.map_sprite.is_none(); }
        n.set_active(&format!("{MAP_PANEL}/MapPlus"), !view);
        n.set_active(&format!("{MAP_PANEL}/{CUSTOM_MAP_BTN}"), !view);
        n.set_active(&format!("{ROOT}/TopInfo"), sub != Sub::Presets);
        n.set_active(&format!("{ROOT}/ChallengeModifierSettings"), sub == Sub::Modifiers);
        n.set_active(MOD_SCREEN, sub == Sub::Mods);
        n.set_active(&format!("{ROOT}/{PRESETS_SCREEN}"), sub == Sub::Presets);
        n.set_active(&format!("{ROOT}/{MOD_SETTINGS_SCREEN}"), sub == Sub::ModSettings);
        // (The presets are a screen of their own: the rules panel steps aside.)
        n.set_active(&format!("{ROOT}/Container"), sub != Sub::Presets);
        n.set_text(&format!("{ROOT}/TopInfo/Title"), if sub == Sub::Presets { "Presets" } else { "Custom Rules" });
        for b in [PRESETS_BTN, PRESETS_SAVE_BTN] {
            n.set_active(&format!("{ROOT}/{b}"), sub != Sub::Presets && !view);
        }
        if let Some((inc, exc)) = mod_tiles {
            if let Some(g) = n.find_mut(&format!("{MOD_SLOTS}/IncludedSlots")) {
                g.children = inc;
            }
            if let Some(g) = n.find_mut(&format!("{MOD_SLOTS}/ExcludedSlots")) {
                g.children = exc;
            }
        }
        n.set_active(&format!("{ROOT}/TowerSelect"), sub == Sub::Towers);
        n.set_active(&format!("{ROOT}/TowerRestrictions"), sub == Sub::Restrictions);
        // ChallengeModifierSettings: a toggle sits in the Included grid when on.
        let slots = format!("{MODS}/Content/ScrollRect/Content");
        if sub == Sub::Modifiers {
            let mut moved: Vec<(Node, bool)> = Vec::new();
            for grid in ["ExcludedSlots", "IncludedSlots"] {
                if let Some(g) = n.find_mut(&format!("{slots}/{grid}")) {
                    for c in std::mem::take(&mut g.children) {
                        let i = MODIFIERS.iter().position(|(m, _)| *m == c.name);
                        let on = i.is_some_and(|i| { let mut r = rules.clone(); *modifier(&mut r, i) });
                        moved.push((c, on));
                    }
                }
            }
            for (c, on) in moved {
                if let Some(g) = n.find_mut(&format!("{slots}/{}", if on { "IncludedSlots" } else { "ExcludedSlots" })) {
                    g.children.push(c);
                }
            }
        }
        if sub == Sub::Towers {
            let (inc_tiles, exc_tiles) = tiles;
            let base = SELECT.to_string();
            for grid in ["IncludedBg/ScrollRect/Viewport/Content/IncludedSlots", "ExcludedBg/ScrollRect/Viewport/Content/ExcludedSlots"] {
                if let (Some(g), Some(slot)) = (n.find_mut(&format!("{base}/{grid}")), &self.slot) {
                    g.children.resize(inc_tiles.len() + exc_tiles.len(), slot.clone());
                }
            }
            if let Some(g) = n.find_mut(&format!("{base}/IncludedBg/ScrollRect/Viewport/Content/IncludedTowers")) {
                g.children = inc_tiles;
            }
            if let Some(g) = n.find_mut(&format!("{base}/ExcludedBg/ScrollRect/Viewport/Content/ExcludedTowers")) {
                g.children = exc_tiles;
            }
            n.set_text(&format!("{base}/MaxMonkeysBanner/MaxTowersInput/Text Area/Text"),
                &match &focus { Some((6, text)) => format!("{text}|"), _ => if rules.max_towers > 0 { rules.max_towers.to_string() } else { self.loc.get("EditorInfiniteMaxTowers").cloned().unwrap_or_else(|| "Unlimited".into()) } });
        }
        if sub == Sub::Restrictions {
            if let Some(g) = n.find_mut(RESTRICT_GRID) {
                g.children = restrict_tiles;
            }
            let b = rules.towers.iter().find(|x| x.tower == restrict_id).map_or([0; 3], |x| x.blocked);
            n.set_text(&format!("{RESTRICT}/Paths/PathBanner/TextContainer/MonkeyName"), &restrict_name);
            n.set_text(&format!("{RESTRICT}/Paths/PathBanner/TextContainer/PathNumber"), &format!("{}-{}-{}", 5 - b[0], 5 - b[1], 5 - b[2]));
            for k in 0..3 {
                let t = path_place(5 - b[k]);
                let s = format!("{RESTRICT}/Paths/Path {}", k + 1);
                if let Some(h) = n.find_mut(&format!("{s}/Handle Slide Area/Handle")) {
                    h.rt.amin.x = t;
                    h.rt.amax.x = t;
                }
                if let Some(f) = n.find_mut(&format!("{s}/Fill Area/Fill")) {
                    f.rt.amax.x = t;
                }
                // Each tier's circle shows its real upgrade icon, name and ability badge, struck out when blocked.
                for u in 1..=5u8 {
                    let c = format!("{s}/Handle Slide Area/Upgrades/Upgrade ({u})/UpgradeButton");
                    let (ref label, ref icon, badge) = restrict_cards[k][(u - 1) as usize];
                    n.set_sprite(&format!("{c}/UpgradeIcon"), icon.as_deref());
                    n.set_active(&format!("{c}/UpgradeIcon"), icon.is_some());
                    if let Some(i) = n.find_mut(&format!("{c}/UpgradeIcon")).and_then(|x| x.img.as_mut()) {
                        i.preserve = true;
                    }
                    n.set_active(&format!("{c}/AbilityImage"), badge);
                    n.set_active(&format!("{c}/RestrictedIcon"), u > 5 - b[k]);
                    n.set_text(&format!("{c}/UpgradeName"), label);
                }
            }
        }
    }

    /// The match's map key, saved into a preset (set before `open`).
    pub fn set_map_key(&mut self, key: &str) {
        self.map_key = key.to_owned();
    }

    /// A map a preset applied: the screen sets it as the match's (once).
    pub fn take_map_change(&mut self) -> Option<String> {
        self.map_change.take()
    }

    fn setup_now(&self, name: String) -> crate::presets::Preset {
        let mut mods = self.picked.clone();
        mods.sort();
        crate::presets::Preset { name, rules: self.rules.clone(), map: self.map_key.clone(), mods, mode: self.chosen_mode().unwrap_or_default().to_owned() }
    }

    fn save_presets(&mut self) {
        if let Err(e) = self.presets.save(&self.root) {
            self.ask = Some(Ask::Note(crate::lang::ours_fmt("The presets couldn't be saved: {0}", &[&e])));
        }
    }

    /// The ids of the mods usable here and of the catalogue's.
    fn mod_ids(&self) -> (Vec<String>, Vec<String>) {
        let installed = self.mods.iter().filter(|m| m.issue.is_none()).map(|m| m.id.clone()).collect();
        let catalogue = self.catalogue.iter().flatten().map(|m| m.id.clone()).collect();
        (installed, catalogue)
    }

    /// A preset's mods that are neither installed nor in the catalogue (its row is greyed).
    fn preset_unavailable(&self, p: &crate::presets::Preset) -> bool {
        let (installed, catalogue) = self.mod_ids();
        // (Until the catalogue answers, nothing is called unavailable.)
        self.catalogue.is_some() && !crate::presets::missing(p, &installed, &catalogue).unavailable.is_empty()
    }

    /// Applies the preset `name`: its rules, its mods that are installed, and its map (the screen
    /// takes it); the mods it lacks are offered for download from the catalogue.
    fn apply_preset(&mut self, name: &str) {
        let Some(p) = self.presets.apply(name) else { return };
        self.save_presets();
        let (installed, catalogue) = self.mod_ids();
        let missing = crate::presets::missing(&p, &installed, &catalogue);
        self.rules = p.rules.clone();
        if self.solo_mode.is_some() && !p.mode.is_empty() { self.choose_mode(&p.mode); }
        self.boss_checked = false;
        self.picked = p.mods.iter().filter(|m| installed.contains(m)).cloned().collect();
        if !p.map.is_empty() && p.map != self.map_key {
            self.map_key = p.map.clone();
            self.map_change = Some(p.map.clone());
        }
        self.sub = Sub::Main;
        self.focus = None;
        if !missing.downloadable.is_empty() {
            self.ask = Some(Ask::Download(missing.downloadable));
        } else if !missing.unavailable.is_empty() {
            let why = if self.catalogue.is_some() { "aren't installed and aren't in the mod catalogue" } else { "aren't installed (the mod catalogue couldn't be checked)" };
            self.ask = Some(Ask::Note(format!("These mods {why}: {}.", missing.unavailable.join(", "))));
        }
        // (Mods the preset wants later, once installed.)
        self.wanted = p.mods;
    }

    /// The catalogue's answers and finished installs (each added to the match as it arrives).
    fn poll_catalogue(&mut self) {
        use crate::mod_catalog::Done;
        for done in self.catalog.poll() {
            match done {
                Done::Index(Ok(index)) => self.catalogue = Some(index.mods),
                Done::Index(Err(_)) => {}
                Done::Installed(id, result) => {
                    self.installing.retain(|i| *i != id);
                    match result {
                        Ok(_) => {
                            self.mods = mod_entries(&self.root, None);
                            self.mod_icons = false;
                            if self.wanted.contains(&id) && !self.picked.contains(&id) && self.mods.iter().any(|m| m.id == id && m.issue.is_none()) { self.picked.push(id); }
                        }
                        Err(e) => self.ask = Some(Ask::Note(format!("The mod {id} couldn't be downloaded: {e}"))),
                    }
                }
                Done::Art(..) => {}
            }
        }
    }

    /// The presets list's visible height and its content's (canvas units): as tall as the rows
    /// when they fit, else a little over PRESET_ROWS rows (the cut row shows it scrolls).
    fn preset_heights(&self) -> (f32, f32) {
        let n = self.presets.list.len();
        let content = n.max(1) as f32 * PRESET_PITCH - PRESET_GAP;
        let view = if n <= PRESET_ROWS { content } else { (PRESET_ROWS as f32 + 0.45) * PRESET_PITCH - PRESET_GAP };
        (view, content)
    }

    /// The presets screen's nodes: the title; the toolbar over the panel's left edge (back arrow,
    /// New, Rename); the game's blue panel whose list (clipped, scrolled) has a row per preset: an
    /// inset box, as the editor's own fields, with the name, the summary under it, Save on the
    /// applied one and the red trash can at the right.
    fn preset_screen(&self, fonts: &crate::ui::Fonts) -> Vec<Node> {
        let Some((blue, green, _)) = &self.preset_protos else { return Vec::new() };
        let centre = vec2(0.5, 0.5);
        let image = |name: &str, sprite: &str, pos: Vec2, size: Vec2, sliced: bool, color: Color| {
            let mut n = Node::from_json(&serde_json::json!({"name": name, "active": true,
                "rect": {"anchor_min": [0.5, 0.5], "anchor_max": [0.5, 0.5], "pos": [pos.x, pos.y], "size": [size.x, size.y], "pivot": [0.5, 0.5], "scale": [1.0, 1.0]},
                "comps": [{"type": "Image", "enabled": true, "sprite": sprite, "m_Type": if sliced { 1 } else { 0 }, "m_PreserveAspect": if sliced { 0 } else { 1 }}], "children": []}));
            if let Some(i) = n.img.as_mut() { i.color = color; }
            n
        };
        // A square plate with a white icon on it (the game's Btn Square sprites).
        let plate = |name: &str, sprite: &str, icon: &str, pos: Vec2, size: f32| {
            let mut b = image(name, sprite, pos, vec2(size, size), false, WHITE);
            b.children.push(image("Icon", icon, vec2(0.0, 6.0), vec2(size * 0.58, size * 0.58), false, WHITE));
            b
        };
        let label = blue.children.first().and_then(|b| b.find("Label")).cloned();
        // A line of the game's font: left aligned at `left` (its pivot), `size` high, shrunk to
        // `max_w`.
        let line = |name: &str, s: &str, left: Vec2, size: f32, max_w: f32, color: Color| -> Option<Node> {
            let mut l = label.clone()?;
            l.name = name.into();
            let t = l.txt.as_mut()?;
            t.text = s.to_owned();
            t.auto = false;
            t.wrap = false;
            t.h = 1;
            t.margin = [0.0; 4];
            t.color = color;
            let w = fonts.line_size(&t.font, &t.shown(), size, t.spacing).x;
            let size = if w > max_w && w > 0.0 { size * max_w / w } else { size };
            t.size = size;
            place(&mut l, centre, vec2(0.0, 0.5), left, vec2(w.min(max_w) + 20.0, size * 1.4));
            Some(l)
        };
        let mut out = Vec::new();
        if let Some(mut t) = label.clone() {
            t.name = "Title".into();
            place(&mut t, centre, centre, vec2(0.0, PRESET_TOP + PRESET_BAR + 230.0), vec2(1800.0, 220.0));
            if let Some(x) = t.txt.as_mut() { x.text = crate::lang::ours("Presets"); x.auto = true; x.min = 24.0; x.max = 170.0; x.h = 2; x.color = WHITE; }
            out.push(t);
        }
        // The toolbar, left aligned with the panel: the back arrow (the foreground's BackBtn), New
        // (the game's green button, a plus) and Rename (blue, a pencil; faded with no preset applied).
        let panel_w = PRESET_W + 2.0 * PRESET_PAD;
        let (bar_y, bar_h) = (PRESET_TOP + 30.0 + PRESET_BAR / 2.0, PRESET_BAR);
        let mut x = -panel_w / 2.0;
        let mut back = image("Back", "BackBtn", vec2(x + bar_h / 2.0, bar_y), vec2(bar_h, bar_h), false, WHITE);
        if let Some(i) = back.img.as_mut() { i.preserve = true; }
        out.push(back);
        x += bar_h + 40.0;
        let with_icon = |proto: &Node, name: &str, text: &str, icon: &str, x: f32, w: f32| {
            let size = vec2(w, bar_h);
            let mut b = small_button(proto, name, text, vec2(x + size.x / 2.0, bar_y), size);
            if let Some(inner) = b.children.first_mut() {
                inner.children.push(Node::from_json(&serde_json::json!({"name": "Icon", "active": true,
                    "rect": {"anchor_min": [0.0, 0.5], "anchor_max": [0.0, 0.5], "pos": [80.0, 4.0], "size": [112.0, 112.0], "pivot": [0.5, 0.5], "scale": [1.0, 1.0]},
                    "comps": [{"type": "Image", "enabled": true, "sprite": icon, "m_PreserveAspect": 1}]})));
                if let Some(l) = inner.find_mut("Label") { l.rt.pos.x += 70.0; l.rt.size.x -= 170.0; }
            }
            b
        };
        out.push(with_icon(green, "New", "New", "AddMoreBtn", x, 470.0));
        x += 470.0 + 40.0;
        // (Wider: its label as big as New's.)
        let mut rename = with_icon(blue, "Rename", "Rename", "EditBtnSmall", x, 600.0);
        if self.presets.selected.is_none() { rename.alpha = 0.45; }
        out.push(rename);
        // The list's panel (the editor's own MainBGPanelBlue, Container/Background), its viewport
        // (clipped; a little inside the panel, room for the applied row's rim and tick) and the
        // rows' content, moved up by the scroll.
        let (view_h, _) = self.preset_heights();
        let panel_h = view_h + 2.0 * PRESET_PAD;
        let mut panel = image("Panel", "MainBGPanelBlue", vec2(0.0, PRESET_TOP - panel_h / 2.0), vec2(panel_w, panel_h), true, WHITE);
        let inset = 16.0;
        let (vw, vh) = (panel_w - 2.0 * inset, panel_h - 2.0 * inset);
        let mut viewport = Node::from_json(&serde_json::json!({"name": "View", "active": true,
            "rect": {"anchor_min": [0.5, 0.5], "anchor_max": [0.5, 0.5], "pos": [0.0, 0.0], "size": [vw, vh], "pivot": [0.5, 0.5], "scale": [1.0, 1.0]},
            "comps": [{"type": "RectMask2D", "enabled": true}], "children": []}));
        let mut content = Node::from_json(&serde_json::json!({"name": "Content", "active": true,
            "rect": {"anchor_min": [0.5, 0.5], "anchor_max": [0.5, 0.5], "pos": [0.0, self.presets_scroll], "size": [vw, vh], "pivot": [0.5, 0.5], "scale": [1.0, 1.0]},
            "comps": [], "children": []}));
        if self.presets.list.is_empty() {
            if let Some(mut t) = label.clone() {
                t.name = "Empty".into();
                place(&mut t, centre, centre, Vec2::ZERO, vec2(PRESET_W - 200.0, vh));
                if let Some(x) = t.txt.as_mut() { x.text = crate::lang::ours("No presets yet. New saves the current setup as one."); x.auto = true; x.min = 24.0; x.max = 70.0; x.h = 2; x.wrap = true; x.color = WHITE; }
                content.children.push(t);
            }
        }
        let half = PRESET_W / 2.0;
        let (trash_x, save_x, button) = (half - 40.0 - 80.0, half - 40.0 - 80.0 - 190.0, 160.0);
        let left = -half + 70.0;
        for (k, p) in self.presets.list.iter().enumerate() {
            let y = vh / 2.0 - (PRESET_PAD - inset) - PRESET_ROW_H / 2.0 - k as f32 * PRESET_PITCH;
            let selected = self.presets.selected.as_deref() == Some(p.name.as_str());
            // The applied preset: a gold rim round its box and a tick on its corner.
            if selected {
                content.children.push(image(&format!("Rim{k}"), "SmallSquareWhiteRound", vec2(0.0, y), vec2(PRESET_W + 22.0, PRESET_ROW_H + 22.0), true, Color::new(1.0, 0.8, 0.12, 1.0)));
            }
            let mut row = image(&format!("Row{k}"), "BlueInsertPanelRound", vec2(0.0, y), vec2(PRESET_W, PRESET_ROW_H), true, WHITE);
            let right_end = save_x - button / 2.0 - 40.0;
            if let Some((_, text, refused)) = self.renaming.as_ref().filter(|r| r.0 == p.name) {
                // The name field: the editor's own input box (TowerSelect's MaxTowersInput).
                let tint = if *refused { Color::new(0.95, 0.45, 0.45, 1.0) } else { Color::new(0.5538, 0.7045, 0.8962, 1.0) };
                let field_w = (right_end - left + 30.0).min(1500.0);
                let mut field = image("NameField", "BlueInsertPanelRound", vec2(left - 30.0 + field_w / 2.0, 40.0), vec2(field_w, 124.0), true, tint);
                let caret = if (get_time() * 2.0) as i64 % 2 == 0 { "|" } else { "" };
                if let Some(mut t) = line("Text", &format!("{text}{caret}"), vec2(-field_w / 2.0 + 30.0, 0.0), 72.0, field_w - 60.0, WHITE) {
                    t.rt.size.x = field_w - 40.0;
                    field.children.push(t);
                }
                row.children.push(field);
            } else if let Some(name) = line("Name", &p.name, vec2(left, 42.0), 80.0, right_end - left, WHITE) {
                row.children.push(name);
            }
            let map = if p.map.is_empty() { crate::lang::ours("Map unchanged") } else if let Some(code) = crate::custom_maps::code_of(&p.map) { format!("Custom Map {code}") } else { crate::spaced(&p.map) };
            let mods = match p.mods.len() { 0 => "No mods".to_owned(), 1 => "1 mod".to_owned(), n => format!("{n} mods") };
            if let Some(s) = line("Summary", &format!("{map}  -  {mods}"), vec2(left, -52.0), 50.0, right_end - left, Color::new(0.8, 0.9, 1.0, 1.0)) {
                row.children.push(s);
            }
            if selected {
                row.children.push(plate("Save", "GreenBtnSquare", "SaveIcon", vec2(save_x, 0.0), button));
            }
            row.children.push(plate("Delete", "RedBtnSquare", "TrashcanRemove", vec2(trash_x, 0.0), button));
            // (A preset whose mods can't be had: its name and summary faded, the box kept.)
            if self.preset_unavailable(p) {
                for c in row.children.iter_mut().filter(|c| c.name == "Name" || c.name == "Summary") { c.alpha = 0.5; }
            }
            content.children.push(row);
            if selected {
                content.children.push(image(&format!("Tick{k}"), "SelectedTick", vec2(-half + 8.0, y + PRESET_ROW_H / 2.0 - 8.0), vec2(96.0, 96.0), false, WHITE));
            }
        }
        viewport.children.push(content);
        panel.children.push(viewport);
        out.push(panel);
        out
    }

    /// Sub::ModSettings: the mod's settings as the Mod Manager shows them (mod_browser's
    /// `setting_rows`, in the editor's font and buttons) on the modifiers screen's panel over its
    /// dimmed Bg, each at the match's value (else the player's). Back (the foreground's BackBtn)
    /// at the panel's corner; Use My Settings (faded while the match has none) under the rows.
    fn mod_settings_screen(&self, n: &Node) -> Vec<Node> {
        let Some(m) = self.mods.get(self.setting_mod) else { return Vec::new() };
        let Some(btn) = self.preset_protos.as_ref().and_then(|p| p.0.children.first()) else { return Vec::new() };
        let Some(label) = btn.find("Label").cloned() else { return Vec::new() };
        // (The Mod Manager's button: the image with its label at `Text`.)
        let mut button = btn.clone();
        for c in &mut button.children {
            if c.name == "Label" { c.name = "Text".into(); c.rt.amin = vec2(0.5, 0.5); c.rt.amax = vec2(0.5, 0.5); c.rt.pivot = vec2(0.5, 0.5); c.rt.pos = Vec2::ZERO; }
        }
        let protos = crate::frontend::mod_browser::RowProtos { title: &label, body: &label, button: &button };
        let controls = m.settings.controls();
        let rows = protos.setting_rows(&controls, &|k| match_setting(&self.rules, m, k), WHITE);
        let (w, pad, gap) = (crate::frontend::mod_browser::SETTINGS_W + 200.0, 90.0, 24.0);
        let mut title = protos.text("Title", &format!("{} Settings", m.name), 150.0, true);
        if let Some(t) = title.txt.as_mut() { t.h = 2; t.size = 96.0; t.auto = true; t.min = 40.0; t.max = 96.0; }
        let mut hint = protos.para("Hint", &crate::lang::ours("For this match only: your own settings in the Mod Manager don't change."), 46.0, 0.0);
        if let Some(t) = hint.txt.as_mut() { t.h = 2; }
        let mut use_mine = protos.button("UseMine", &crate::lang::ours("Use My Settings"), vec2(820.0, 170.0));
        if !self.rules.mod_settings.contains_key(&m.id) { use_mine.alpha = 0.45; }
        let tall = |v: &[Node]| v.iter().map(|c| c.rt.size.y + gap).sum::<f32>();
        // (The rows between the title and the button: more than fit scroll in a window of their own.)
        let fixed = tall(&[title.clone(), hint.clone(), use_mine.clone()]) + 2.0 * pad;
        let all = tall(&rows);
        let view_h = all.min(2000.0 - fixed);
        let h = fixed + view_h;
        let mut out = Vec::new();
        // (The sub-screens' Bg Lightbox: 0.069, 0.080, 0.088, 0.498 over the whole editor.)
        let mut dim = Node::from_json(&serde_json::json!({"name":"Bg","active":true,
            "rect":{"anchor_min":[0.0,0.0],"anchor_max":[1.0,1.0],"pos":[0.0,0.0],"size":[0.0,0.0],"pivot":[0.5,0.5],"scale":[1.0,1.5]},
            "comps":[{"type":"Image","enabled":true,"sprite":"SmallSquareWhite","color":[0.069,0.080,0.088,0.498]}]}));
        dim.active = true;
        out.push(dim);
        let mut panel = n.find(&format!("{MODS}/Content/InfoPanel")).cloned().unwrap_or_else(|| Node::from_json(&serde_json::json!({"name":"Panel","active":true})));
        panel.name = "Panel".into();
        panel.active = true;
        panel.children.clear();
        place(&mut panel, vec2(0.5, 0.5), vec2(0.5, 0.5), Vec2::ZERO, vec2(w, h));
        let centre = vec2(0.5, 0.5);
        let stack = |into: &mut Node, mut y: f32, column: Vec<Node>| for mut c in column {
            let size = c.rt.size;
            place(&mut c, centre, vec2(0.5, 1.0), vec2(0.0, y), size);
            y -= size.y + gap;
            into.children.push(c);
        };
        let top = h / 2.0 - pad;
        let view_top = top - tall(&[title.clone(), hint.clone()]);
        stack(&mut panel, top, vec![title, hint]);
        let scroll = self.settings_scroll.clamp(0.0, (all - view_h).max(0.0));
        let mut view = Node::from_json(&serde_json::json!({"name":"View","active":true,"comps":[{"type":"RectMask2D","enabled":true}],"children":[]}));
        place(&mut view, centre, vec2(0.5, 1.0), vec2(0.0, view_top), vec2(w, view_h));
        let mut content = Node::from_json(&serde_json::json!({"name":"Content","active":true,"children":[]}));
        place(&mut content, centre, centre, vec2(0.0, scroll), vec2(w, view_h));
        stack(&mut content, view_h / 2.0, rows);
        view.children.push(content);
        panel.children.push(view);
        stack(&mut panel, view_top - view_h, vec![use_mine]);
        let mut back = Node::from_json(&serde_json::json!({"name":"Back","active":true,
            "rect":{"anchor_min":[0.0,1.0],"anchor_max":[0.0,1.0],"pos":[-40.0,40.0],"size":[170.0,170.0],"pivot":[0.5,0.5],"scale":[1.0,1.0]},
            "comps":[{"type":"Image","enabled":true,"sprite":"BackBtn","m_PreserveAspect":1}]}));
        back.active = true;
        panel.children.push(back);
        out.push(panel);
        out
    }

    /// The popup (the game's CommonPopup) of `ask`: its answer is acted on here.
    fn draw_popup(&mut self, full: R, ctx: &mut Ctx) {
        const BASE: &str = "AnimatedObject/Layout";
        if self.ask.is_none() { return; }
        if self.popup.is_none() { self.popup = Node::load(&self.root.join("ui/prefabs/CommonPopup.json")); }
        let Some(node) = self.popup.as_mut() else { self.ask = None; return };
        if let Some(Ask::Name { text, .. }) = self.ask.as_mut() {
            while let Some(c) = get_char_pressed() {
                if !c.is_control() && text.chars().count() < 24 { text.push(c); }
            }
            if crate::text_input::backspace_repeat() { text.pop(); }
        } else {
            macroquad::input::inject::drop_characters();
        }
        let loc = &self.loc;
        let game = |key: &str| loc.get(key).cloned().unwrap_or_else(|| key.to_owned());
        let (title, body, ok, cancel) = match self.ask.as_ref() {
            Some(Ask::Name { rename, text }) => (if rename.is_some() { crate::lang::ours("Rename Preset") } else { crate::lang::ours("Save Preset") }, crate::lang::ours_fmt("Name:\n{0}|", &[text]), "Ok", Some("Cancel")),
            Some(Ask::Overwrite(p)) => (crate::lang::ours("Overwrite preset?"), crate::lang::ours_fmt("A preset named {0} already exists. Replace it with the current setup?", &[&p.name]), "Ok", Some("Cancel")),
            Some(Ask::Delete(name)) => (crate::lang::ours("Delete Preset"), crate::lang::ours_fmt("Delete '{0}'? This can't be undone.", &[name]), "Delete", Some("Back")),
            Some(Ask::Download(ids)) => (crate::lang::ours("Missing mods"), crate::lang::ours_fmt("This preset uses mods you don't have: {0}. Download them from the mod catalogue?", &[&ids.join(", ")]), "Download", Some("Skip")),
            Some(Ask::ApplyAll) => (game("ChallengeEditorApplyAll"), game("ConfirmApplyAll"), "OK", Some("Cancel")),
            Some(Ask::ResetAll) => (game("ChallengeEditorResetAll"), game("ConfirmResetAll"), "OK", Some("Cancel")),
            Some(Ask::Note(text)) => (crate::lang::ours("Presets"), text.clone(), "Ok", None),
            None => return,
        };
        node.hide_named(&["Jewel", "UserId", "GameVersion", "Cross", "Tick", "Spinner", "CashInfo"]);
        node.set_active(&format!("{BASE}/Buttons/CancelButton"), cancel.is_some());
        node.set_text(&format!("{BASE}/Banner/Title"), &title);
        node.set_text(&format!("{BASE}/Body"), &body);
        node.set_text(&format!("{BASE}/Buttons/ConfirmButton/ConfirmText"), &game(ok));
        // (Delete is the game's red button; the popup node is reused, so the green comes back.)
        let confirm_sprite = if matches!(self.ask, Some(Ask::Delete(_))) { "RedBtnLong" } else { "GreenBtnLong" };
        node.set_sprite(&format!("{BASE}/Buttons/ConfirmButton"), Some(confirm_sprite));
        // (Its text's outline: the editor's red Reset button's black, else CommonPopup's green.)
        if let Some(t) = node.find_mut(&format!("{BASE}/Buttons/ConfirmButton/ConfirmText")).and_then(|x| x.txt.as_mut()) {
            t.style.outline = if confirm_sprite == "RedBtnLong" { Color::new(0.0, 0.0, 0.0, 1.0) } else { Color::new(0.0471, 0.2902, 0.0, 1.0) };
        }
        if let Some(c) = cancel { node.set_text(&format!("{BASE}/Buttons/CancelButton/CancelText"), &game(c)); }
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.45));
        crate::uitree::block_input(false);
        crate::controller::curtain();
        crate::walk::curtain();
        draw_tree(node, full, ctx);
        let confirm = node.clicked(&format!("{BASE}/Buttons/ConfirmButton")) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
        let cancelled = (cancel.is_some() && node.clicked(&format!("{BASE}/Buttons/CancelButton"))) || is_key_pressed(KeyCode::Escape);
        if !confirm && !cancelled { return; }
        let Some(ask) = self.ask.take() else { return };
        if !confirm { return; }
        use crate::presets::Refused;
        match ask {
            Ask::Name { rename: None, text } => {
                let setup = self.setup_now(text.trim().to_owned());
                match self.presets.save_new(setup.clone()) {
                    Ok(()) => self.save_presets(),
                    Err(Refused::Exists) => self.ask = Some(Ask::Overwrite(setup)),
                    Err(_) => self.ask = Some(Ask::Name { rename: None, text }),
                }
            }
            Ask::Name { rename: Some(old), text } => match self.presets.rename(&old, &text) {
                Ok(()) => self.save_presets(),
                Err(Refused::Exists) => self.ask = Some(Ask::Note(crate::lang::ours("A preset with that name already exists."))),
                Err(_) => self.ask = Some(Ask::Name { rename: Some(old), text }),
            },
            Ask::Overwrite(setup) => {
                let _ = self.presets.overwrite(setup);
                self.save_presets();
            }
            Ask::Delete(name) => {
                let _ = self.presets.delete(&name);
                self.save_presets();
            }
            Ask::Download(ids) => {
                for id in ids {
                    if let Some(entry) = self.catalogue.iter().flatten().find(|m| m.id == id).cloned() {
                        self.installing.push(id);
                        self.catalog.install(entry);
                    }
                }
            }
            Ask::Note(_) => {}
            Ask::ApplyAll => { let b = self.entry(self.restricting).blocked; self.block_all(b); }
            Ask::ResetAll => self.block_all([0; 3]),
        }
    }

    /// Ends the in-place rename: the typed name is saved unless it's empty or taken; then
    /// (`keep_refused`, Enter) the field stays open marked refused, else the old name stays.
    fn commit_rename(&mut self, keep_refused: bool) {
        let Some((old, text, _)) = self.renaming.take() else { return };
        match self.presets.rename(&old, &text) {
            Ok(()) => { if text.trim() != old { self.save_presets(); } }
            Err(_) if keep_refused => self.renaming = Some((old, text, true)),
            Err(_) => {}
        }
    }

    /// The menu background the screen under the editor drew (the Custom Match screen's blurred
    /// backdrop): the presets screen shows it too. Set before `draw`.
    pub fn set_backdrop(&mut self, backdrop: Option<crate::menus::Backdrop>) {
        self.backdrop = backdrop;
    }

    fn commit_focus(&mut self) {
        if let Some((i, text)) = self.focus.take() {
            if i == 6 {
                let v: i32 = text.trim().parse().unwrap_or(-1);
                self.rules.max_towers = if v < 1 { -1 } else { v.min(99) };
            } else {
                input_set(&mut self.rules, i, &text);
            }
        }
    }

    /// Draws the open editor over everything; Some when it closes.
    pub fn draw(&mut self, full: R, ctx: &mut Ctx) -> Option<Closed> {
        if !self.open {
            return None;
        }
        // Typing into the focused field (digits; Backspace; Enter commits).
        if let Some((i, text)) = self.focus.as_mut() {
            let limit = if *i == 6 { 2 } else if *i == 5 { 8 } else { INPUTS[*i].1 };
            while let Some(c) = get_char_pressed() {
                if c.is_ascii_digit() && text.len() < limit {
                    text.push(c);
                }
            }
            if crate::text_input::backspace_repeat() {
                text.pop();
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                self.commit_focus();
            }
        }
        self.poll_catalogue();
        if self.synced != self.picked { self.sync_towers(true); }
        // The preset name being edited in place: typing, Backspace; Enter saves (an empty or taken
        // name is refused), Esc leaves it as it was.
        let mut rename_keys = false;
        if self.sub == Sub::Presets && self.ask.is_none() {
            if let Some((_, text, refused)) = self.renaming.as_mut() {
                rename_keys = true;
                while let Some(c) = get_char_pressed() {
                    if !c.is_control() && text.chars().count() < 24 { text.push(c); *refused = false; }
                }
                if crate::text_input::backspace_repeat() { text.pop(); *refused = false; }
                if is_key_pressed(KeyCode::Escape) {
                    self.renaming = None;
                } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                    self.commit_rename(true);
                }
            }
        }
        self.bind();
        // Every screen of the editor: the menus' own background (a GameMenu over MainBGCanvas,
        // as the Custom Match screen draws it), so the screen under the editor doesn't show through;
        // without one, a snapshot of what was behind it when it opened.
        if self.backdrop.is_none() && self.blur.is_none() { self.blur = Some(crate::menus::Backdrop::capture()); }
        if let Some(b) = self.backdrop.as_ref().or(self.blur.as_ref()) { b.draw(); }
        let Some(mut node) = self.node.take() else { return None };
        let n = &mut node;
        if self.sub == Sub::Presets {
            // SECTION: presets screen, name and question popups
            let nodes = self.preset_screen(ctx.fonts);
            if let Some(screen) = n.find_mut(&format!("{ROOT}/{PRESETS_SCREEN}")) { screen.children = nodes; }
        }
        if self.sub == Sub::ModSettings {
            let wheel = crate::hud::wheel_notches();
            let view = format!("{ROOT}/{MOD_SETTINGS_SCREEN}/Panel/View");
            // (As far as the last row: what the rows are taller than their window.)
            let more = n.find(&view).and_then(|v| v.children.first().map(|c| (c.children.iter().map(|r| r.rt.size.y + 24.0).sum::<f32>() - v.rt.size.y).max(0.0)));
            // (Not laid out yet: as it was.)
            if let Some(more) = more { self.settings_scroll = (self.settings_scroll - wheel * 200.0).clamp(0.0, more); }
            let nodes = self.mod_settings_screen(n);
            if let Some(screen) = n.find_mut(&format!("{ROOT}/{MOD_SETTINGS_SCREEN}")) { screen.children = nodes; }
        }
        // SECTION: the lists' scrolling, and the click that ends this frame
        let at: Vec2 = mouse_position().into();
        // (ModTowerInfoPopup's Blocker takes the press that closes it.)
        let closes = is_mouse_button_pressed(MouseButton::Left) && self.mod_info.take().is_some();
        let pressed = is_mouse_button_pressed(MouseButton::Left) && self.ask.is_none() && !closes;
        let held = is_mouse_button_down(MouseButton::Left);
        // (A slider takes its drags itself.)
        let slider = self.drag.is_some() || self.path_grip.is_some() || self.sub == Sub::Main && SLIDER_RANGES.iter().any(|(p, ..)| n.rect(&format!("{SLIDERS}/{p}/Slider")).is_some_and(|r| pressed && r.contains(at)));
        let lists = if self.dropped.is_some() || self.ask.is_some() { Vec::new() } else { self.lists(n) };
        let pointer = crate::list_scroll::Pointer { at, pressed, held, wheel: if lists.is_empty() { 0.0 } else { crate::hud::wheel_notches() }, dt: get_frame_time() };
        let ended = self.lists.update(n, &lists, pointer, ctx.scale, slider);
        // The mods' own icons (as the Mods page's).
        if !self.mod_icons {
            self.mod_icons = true;
            for m in &self.mods {
                if let Some(path) = &m.icon {
                    ctx.sprites.register_file(&format!("coop-mods/{}/icon", m.id), path, MOD_ICON);
                }
            }
        }
        // (The presets' buttons act on the press: its release isn't a click on the page they led to.)
        if pressed { self.left_on_press = false; }
        let ended = if self.left_on_press && ended.is_some() { self.left_on_press = false; None } else { ended };
        // SECTION: draws the tree, the open boss list, the info panel
        crate::uitree::block_input(false);
        draw_tree(n, full, ctx);
        // The open boss list, over the rows below (an open TMP dropdown's own sorting canvas).
        if let Some(drop) = self.dropped.filter(|_| self.sub == Sub::Main) {
            if let (Some(list), Some(d)) = (self.boss_list.as_mut(), n.rect(&format!("{RULES}/{}", drop.node()))) {
                let k = ctx.scale.max(1e-3);
                let parent = R { min: vec2(d.x / k, ctx.canvas_h - (d.y + d.h) / k), size: vec2(d.w, d.h) / k };
                draw_tree(list, parent, ctx);
            }
        }
        // (A click the popup answered doesn't reach the editor under it.)
        let asking = self.ask.is_some();
        self.draw_mod_info(full, ctx);
        self.draw_popup(full, ctx);
        if self.sub == Sub::Presets && !asking {
            // The list scrolls: the wheel, or a drag on it (canvas units: screen px / ctx.scale).
            let wheel = crate::hud::wheel_notches();
            if wheel != 0.0 { self.presets_scroll -= wheel * PRESET_PITCH; }
            let y = mouse_position().1;
            if let Some((y0, s0, moved, _)) = self.preset_drag.as_mut() {
                if (y - *y0).abs() > 12.0 { *moved = true; }
                if *moved && ctx.scale > 0.0 { self.presets_scroll = *s0 - (y - *y0) / ctx.scale; }
            }
            if !is_mouse_button_down(MouseButton::Left) {
                if let Some((_, _, false, Some(name))) = self.preset_drag.take() { self.apply_preset(&name); }
            }
            let (view, content) = self.preset_heights();
            self.presets_scroll = self.presets_scroll.clamp(0.0, (content - view).max(0.0));
        }
        let mx = at.x;
        // A Button's click is its press let go on it; the presets' list and the sliders look at the press.
        let on_press = self.sub == Sub::Presets;
        let from = ended.filter(|_| !on_press).map_or(at, |c| c.start);
        let hit = |n: &Node, p: &str| n.rect(p).is_some_and(|r| r.contains(at) && r.contains(from));
        let main_view = n.in_view(VIEWPORT, at);
        let press = pressed && !asking && self.dropped.is_none();
        let mut click = if on_press { pressed && !asking } else { ended.is_some() && !asking };
        // The open list takes the next click (a row chooses it) and Escape: either closes it.
        let boss_esc = self.dropped.is_some() && is_key_pressed(KeyCode::Escape);
        if let Some(drop) = self.dropped.filter(|_| click || boss_esc || self.sub != Sub::Main) {
            let row = self.boss_list.as_ref().filter(|_| click)
                .and_then(|l| (0..self.drop_rows(drop).0.len()).find(|i| l.rect(&format!("Viewport/Content/Option{i}")).is_some_and(|r| r.contains(at))));
            if let Some(i) = row {
                match drop {
                    Drop::Boss => {
                        let elite = self.rules.boss.as_ref().is_some_and(|b| b.elite);
                        set_boss(&mut self.rules, Some((self.bosses[i].clone(), elite)), &self.root);
                    }
                    // (Another difficulty keeps the mode where it has it, else Standard.)
                    Drop::Difficulty => if let Some((d, m)) = self.solo_mode {
                        let was = editor_modes(d)[m].0;
                        self.solo_mode = Some((i, editor_modes(i).iter().position(|x| x.0 == was).unwrap_or(0)));
                    },
                    Drop::Mode => if let Some(x) = self.solo_mode.as_mut() { x.1 = i; },
                }
            }
            self.dropped = None;
            click = false;
        }
        // The modifiers' info panel names the one under the pointer.
        if self.sub == Sub::Modifiers {
            let slots = format!("{MODS}/Content/ScrollRect/Content");
            let hovered = MODIFIERS.iter().find(|(m, _)| hit(n, &format!("{slots}/ExcludedSlots/{m}")) || hit(n, &format!("{slots}/IncludedSlots/{m}")));
            n.set_text(&format!("{MODS}/Content/InfoPanel/Title"), hovered.map_or("Modifiers", |m| m.1));
        }
        // The mods' info panel: the one under the pointer, what it does (or why it can't be
        // added).
        if self.sub == Sub::Mods {
            let hovered = (0..self.mods.len()).find(|i| hit(n, &format!("{MOD_SLOTS}/ExcludedSlots/M{i}")) || hit(n, &format!("{MOD_SLOTS}/IncludedSlots/M{i}")));
            let hint = if self.view.is_some() { MODS_VIEW_HINT } else { MODS_HINT };
            let (title, text) = hovered.map(|i| &self.mods[i]).map_or((crate::lang::ours("Mods"), crate::lang::ours(hint)), |m| (m.name.clone(), m.issue.clone().unwrap_or_else(|| m.description.clone())));
            n.set_text(&format!("{MOD_SCREEN}/Content/InfoPanel/Title"), &title);
            n.set_text(&format!("{MOD_SCREEN}/Content/InfoPanel/Description"), &text);
        }
        // Sliders: drag along the bar; arrows one step; the default button 100 %.
        if self.sub == Sub::Main {
            if !held && self.drag.take().is_some() { click = false; }
            for (i, (panel, lo, hi)) in SLIDER_RANGES.iter().enumerate() {
                let s = format!("{SLIDERS}/{panel}");
                if main_view {
                    if press && hit(n, &format!("{s}/Slider")) {
                        self.drag = Some(i);
                    }
                    if click && hit(n, &format!("{s}/LeftBtn")) {
                        let v = slider_get(&self.rules, i);
                        slider_set(&mut self.rules, i, v.saturating_sub(1));
                    }
                    if click && hit(n, &format!("{s}/RightBtn")) {
                        let v = slider_get(&self.rules, i);
                        slider_set(&mut self.rules, i, v + 1);
                    }
                    if click && hit(n, &format!("{s}/DefaultBtn")) {
                        slider_set(&mut self.rules, i, 100);
                    }
                }
                if self.drag == Some(i) {
                    if let Some(r) = n.rect(&format!("{s}/Slider/Handle Slide Area")) {
                        let t = ((mx - r.x) / r.w.max(1.0)).clamp(0.0, 1.0);
                        slider_set(&mut self.rules, i, lo + ((hi - lo) as f32 * t).round() as u32);
                    }
                }
            }
        }
        // The restrictions' three path sliders: a click on a tier's button, or a drag along them.
        if self.sub == Sub::Restrictions && !asking {
            let area = |k: usize| format!("{RESTRICT}/Paths/Path {}/Handle Slide Area", k + 1);
            let nearest = |k: usize| n.rect(&area(k)).map_or(0, |r| (((mx - r.x) / r.w.max(1.0)).clamp(0.0, 1.0) * 4.0).round() as u8);
            let button = |k: usize| (0..5u8).find(|u| n.rect(&format!("{}/Upgrades/Upgrade ({})/UpgradeButton", area(k), u + 1)).is_some_and(|r| r.contains(at)));
            let i = self.restricting;
            if press {
                let path = (0..3).find_map(|k| button(k).map(|b| (k, Some(b)))).or_else(|| (0..3).find(|k| hit(n, &format!("{RESTRICT}/Paths/Path {}", k + 1))).map(|k| (k, None)));
                self.path_grip = path.map(|(path, button)| PathGrip { path, start: mx, button, dragged: false });
                // (Slider.OnPointerDown between two buttons: it goes there at once.)
                if let Some((k, None)) = path { self.entry(i).blocked[k] = 4 - nearest(k); }
            }
            if let Some(mut g) = self.path_grip {
                let k = g.path;
                if held {
                    if (mx - g.start).abs() > PATH_DRAG { g.dragged = true; }
                    if g.dragged {
                        let first = n.rect(&format!("{}/Upgrades/Upgrade (1)/UpgradeButton", area(k))).map_or(f32::MIN, |r| r.center().x);
                        self.entry(i).blocked[k] = if mx < first - PATH_NONE { 5 } else { 4 - nearest(k) };
                    }
                    self.path_grip = Some(g);
                } else {
                    self.path_grip = None;
                    click = false;
                    let allowed = 5 - self.entry(i).blocked[k];
                    if let (false, Some(b)) = (g.dragged, g.button) {
                        let to = if (mx - g.start).abs() > crate::list_scroll::DRAG_THRESHOLD { path_after_short_drag(allowed, nearest(k)) }
                            else if button(k) == Some(b) { path_after_click(allowed, b) } else { allowed };
                        self.entry(i).blocked[k] = 5 - to;
                    }
                }
            }
        }
        // SECTION: clicks: fields, dragging, presets
        let mut closed = None;
        if click && self.drag.is_none() {
            let before = self.focus.as_ref().map(|f| f.0);
            match self.sub {
                Sub::Main => {
                    let clicked_input = if main_view {
                        INPUTS.iter().position(|(p, _)| hit(n, &format!("{RULES}/{p}")))
                            .or_else(|| (self.rules.special != 0 && hit(n, SPECIAL_INPUT)).then_some(5))
                    } else {
                        None
                    };
                    if clicked_input != before {
                        self.commit_focus();
                    }
                    if let Some(i) = clicked_input {
                        if before != Some(i) {
                            let v = input_get(&self.rules, i);
                            self.focus = Some((i, if v < 0 { String::new() } else { v.to_string() }));
                        }
                    } else if main_view && hit(n, &format!("{RULES}/SpecialConditionsDropdown")) {
                        self.rules.special = (self.rules.special + 1) % SPECIAL.len() as u8;
                        if self.rules.special == 0 {
                            self.rules.special_amount = -1;
                        }
                    } else if main_view && self.view.is_none() && hit(n, &format!("{RULES}/BossCheck")) {
                        // Off takes the boss out (and its round set); on with none chosen is no boss yet.
                        let on = !(self.boss_checked || self.rules.boss.is_some());
                        self.boss_checked = on;
                        if !on { set_boss(&mut self.rules, None, &self.root); }
                    } else if main_view && self.view.is_none() && self.rules.boss.is_some() && hit(n, &format!("{RULES}/EliteCheck")) {
                        if let Some(b) = self.rules.boss.as_mut() { b.elite = !b.elite; }
                    } else if main_view && self.view.is_none() && (self.boss_checked || self.rules.boss.is_some()) && hit(n, &format!("{RULES}/BossDropdown")) {
                        self.dropped = Some(Drop::Boss);
                    } else if main_view && self.solo_mode.is_some() && let Some(drop) = [Drop::Difficulty, Drop::Mode].into_iter().find(|d| hit(n, &format!("{RULES}/{}", d.node()))) {
                        self.commit_focus();
                        self.dropped = Some(drop);
                    } else if main_view && !round_set_options(&self.mods, &self.picked).is_empty() && hit(n, &format!("{RULES}/RoundsetDropdown")) {
                        let options = round_set_options(&self.mods, &self.picked);
                        self.rules.round_sets = next_round_set(self.rules.round_sets.last(), &options).into_iter().collect();
                    } else if main_view && hit(n, &format!("{MAIN}/CollapsibleArea/ModifierSettingsDisplay/EditBtn")) {
                        self.sub = Sub::Modifiers;
                    } else if self.view.is_none() && hit(n, &format!("{ROOT}/{PRESETS_BTN}")) {
                        self.commit_focus();
                        self.sub = Sub::Presets;
                    } else if self.view.is_none() && hit(n, &format!("{ROOT}/{PRESETS_SAVE_BTN}")) {
                        // Save: into the applied preset, or a new one named first.
                        self.commit_focus();
                        let (rules, map, mods, mode) = (self.rules.clone(), self.map_key.clone(), { let mut m = self.picked.clone(); m.sort(); m }, self.chosen_mode());
                        // (A selected preset that's gone is unselected: name a new one instead.)
                        if self.presets.selected.is_some() && self.presets.update_selected(rules, map, mods, mode).is_ok() {
                            self.save_presets();
                        } else {
                            self.ask = Some(Ask::Name { rename: None, text: String::new() });
                        }
                    } else if main_view && (hit(n, &format!("{}/EditBtn", self.mod_row)) || hit(n, &format!("{}/AddBtn", self.mod_row))) {
                        self.sub = Sub::Mods;
                    } else if let Some(i) = (main_view && self.view.is_none()).then(|| (0..self.mods.len()).find(|i| hit(n, &format!("{MOD_STRIP}/C{i}/Gear")))).flatten() {
                        self.commit_focus();
                        self.setting_mod = i;
                        self.sub = Sub::ModSettings;
                        self.settings_scroll = if std::env::var_os("RRBTD6_AUTOTEST").is_some() { std::env::var("RRBTD6_CHALLENGE_SCROLL").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0) } else { 0.0 };
                    } else if let Some(i) = main_view.then(|| (0..self.mods.len()).find(|i| hit(n, &format!("{MOD_STRIP}/C{i}/RemoveBtn")))).flatten() {
                        let id = self.mods[i].id.clone();
                        self.picked.retain(|p| *p != id);
                    } else if main_view && hit(n, &format!("{MAIN}/CollapsibleArea/Towers/TowerScrollRect/AddMonkeyButton")) {
                        self.sub = Sub::Towers;
                    } else if main_view && hit(n, &format!("{MAIN}/CollapsibleArea/Towers/TowerScrollRect/AddRestrictionsButton")) {
                        // (DCModTowerPathRestriction.OnEnable @0x180d4cba0: the first tower available that is no hero; with none
                        // the button is off.)
                        if let Some(i) = self.included().into_iter().find(|&i| !self.towers[i].2) {
                            self.restricting = i;
                            self.lists.set_offset(RESTRICT_CONTENT, 0.0);
                            self.sub = Sub::Restrictions;
                        }
                    } else if hit(n, &format!("{ROOT}/Reset/ClearBtn")) {
                        self.rules = Challenge::default();
                        self.picked.clear();
                        self.boss_checked = false;
                        if self.solo_mode.is_some() { self.choose_mode("Medium"); }
                    } else if main_view && self.view.is_none() && (hit(n, &format!("{MAP_PANEL}/MapMask")) || hit(n, &format!("{MAP_PANEL}/{CUSTOM_MAP_BTN}"))) {
                        let custom = hit(n, &format!("{MAP_PANEL}/{CUSTOM_MAP_BTN}"));
                        self.commit_focus();
                        let mut mods = self.picked.clone();
                        mods.sort();
                        closed = Some(Closed::Map { rules: self.rules.clone(), mods, custom });
                    } else if hit(n, &format!("{ROOT}/Play/PlayBtn")) {
                        self.commit_focus();
                        let mut mods = self.picked.clone();
                        mods.sort();
                        closed = Some(Closed::Done(self.rules.clone(), mods));
                    }
                }
                Sub::Modifiers => {
                    let slots = format!("{MODS}/Content/ScrollRect/Content");
                    let i = MODIFIERS.iter().position(|(m, _)| hit(n, &format!("{slots}/ExcludedSlots/{m}")) || hit(n, &format!("{slots}/IncludedSlots/{m}")));
                    if let Some(i) = i {
                        let v = modifier(&mut self.rules, i);
                        *v = !*v;
                    } else if hit(n, &format!("{MODS}/Content/InfoPanel/RemoveBtn")) {
                        for i in 0..MODIFIERS.len() {
                            *modifier(&mut self.rules, i) = false;
                        }
                    } else if !hit(n, &format!("{MODS}/Content")) {
                        // SECTION: clicks: rules, modifiers, rounds
                        self.sub = Sub::Main;
                    }
                }
                Sub::Presets => {
                    let screen = format!("{ROOT}/{PRESETS_SCREEN}");
                    let view = format!("{screen}/Panel/View");
                    let in_list = n.in_view(&view, at) && hit(n, &view);
                    let names: Vec<String> = self.presets.list.iter().map(|p| p.name.clone()).collect();
                    let row = |k: usize, part: &str| format!("{view}/Content/Row{k}{part}");
                    let row_hit = |part: &str| if in_list { names.iter().enumerate().find(|(k, _)| hit(n, &row(*k, part))).map(|(_, s)| s.clone()) } else { None };
                    if self.renaming.is_some() {
                        // A click off the name field saves it (a refused name is left as it was).
                        let field = row_hit("/NameField").is_some_and(|s| self.renaming.as_ref().is_some_and(|r| r.0 == s));
                        if !field { self.commit_rename(false); }
                    } else if hit(n, &format!("{screen}/New")) {
                        self.ask = Some(Ask::Name { rename: None, text: String::new() });
                    } else if hit(n, &format!("{screen}/Back")) {
                        self.sub = Sub::Main;
                    } else if hit(n, &format!("{screen}/Rename")) {
                        // Rename: the applied preset's name, in place (scrolled into view).
                        if let Some(name) = self.presets.selected.clone() {
                            if let Some(k) = names.iter().position(|s| *s == name) {
                                let (view_h, _) = self.preset_heights();
                                let top = k as f32 * PRESET_PITCH;
                                self.presets_scroll = self.presets_scroll.clamp((top + PRESET_ROW_H - view_h).max(0.0), top);
                            }
                            self.renaming = Some((name.clone(), name, false));
                        }
                    } else if let Some(name) = row_hit("/Delete") {
                        self.ask = Some(Ask::Delete(name));
                    } else if row_hit("/Save").is_some() {
                        // Save (the applied preset's): the current setup written into it.
                        let (rules, map, mods, mode) = (self.rules.clone(), self.map_key.clone(), { let mut m = self.picked.clone(); m.sort(); m }, self.chosen_mode());
                        let _ = self.presets.update_selected(rules, map, mods, mode);
                        self.save_presets();
                    } else if in_list {
                        // A press on the list: a drag scrolls it; let go without moving, the row's preset applies.
                        self.preset_drag = Some((at.y, self.presets_scroll, false, row_hit("")));
                    }
                }
                Sub::Mods => {
                    let mods_view = n.in_view(&format!("{MOD_SCREEN}/Content/ScrollRect"), at);
                    let i = mods_view.then(|| (0..self.mods.len()).find(|i| hit(n, &format!("{MOD_SLOTS}/ExcludedSlots/M{i}")) || hit(n, &format!("{MOD_SLOTS}/IncludedSlots/M{i}")))).flatten();
                    if let Some(i) = i {
                        let m = &self.mods[i];
                        if let Some(at) = self.picked.iter().position(|id| *id == m.id) {
                            self.picked.remove(at);
                        } else if m.issue.is_none() {
                            self.picked.push(m.id.clone());
                        }
                    } else if hit(n, &format!("{MOD_SCREEN}/Content/InfoPanel/RemoveBtn")) {
                        self.picked.clear();
                    } else if !hit(n, &format!("{MOD_SCREEN}/Content")) {
                        self.sub = Sub::Main;
                    }
                }
                Sub::ModSettings => {
                    // - / + move the match's copy of a value; Use My Settings drops the match's
                    // values; Back or a click outside the panel returns to the rules.
                    let base = format!("{ROOT}/{MOD_SETTINGS_SCREEN}/Panel");
                    match self.mods.get(self.setting_mod).cloned() {
                        Some(m) if self.view.is_none() => {
                            // (A row scrolled out of its window takes no click.)
                            let shown = n.in_view(&format!("{base}/View"), at);
                            let step = m.settings.controls().into_iter().find_map(|(key, _, _)| {
                                [("Minus", -1.0), ("Plus", 1.0)].into_iter().find(|(b, _)| shown && hit(n, &format!("{base}/View/Content/{key}/{b}"))).map(|(_, d)| (key, d))
                            });
                            if let Some((key, d)) = step {
                                step_match_setting(&mut self.rules, &m, &key, d);
                            } else if hit(n, &format!("{base}/UseMine")) {
                                self.rules.mod_settings.remove(&m.id);
                            } else if hit(n, &format!("{base}/Back")) || !hit(n, &base) {
                                self.sub = Sub::Main;
                            }
                        }
                        _ => self.sub = Sub::Main,
                    }
                }
                Sub::Towers => {
                    let base = SELECT;
                    let inc = self.included();
                    let inc_view = n.in_view(&format!("{base}/IncludedBg/ScrollRect/Viewport"), at);
                    let exc_view = n.in_view(&format!("{base}/ExcludedBg/ScrollRect/Viewport"), at);
                    let tile = (0..self.towers.len()).find(|i| {
                        let (view, grid) = if inc.contains(i) {
                            (inc_view, "IncludedBg/ScrollRect/Viewport/Content/IncludedTowers")
                        } else {
                            (exc_view, "ExcludedBg/ScrollRect/Viewport/Content/ExcludedTowers")
                        };
                        // (Its + and - reach past the card.)
                        view && ["", "/PlusBtn", "/MinusBtn"].iter().any(|b| hit(n, &format!("{base}/{grid}/T{i}{b}")))
                    });
                    let grid_of = |i: usize| if inc.contains(&i) { "IncludedBg/ScrollRect/Viewport/Content/IncludedTowers" } else { "ExcludedBg/ScrollRect/Viewport/Content/ExcludedTowers" };
                    if hit(n, &format!("{base}/MaxMonkeysBanner/MaxTowersInput")) {
                        let v = self.rules.max_towers;
                        self.focus = Some((6, if v < 1 { String::new() } else { v.to_string() }));
                    } else if let Some(i) = tile {
                        self.commit_focus();
                        let g = grid_of(i);
                        let path = format!("{base}/{g}/T{i}");
                        if inc.contains(&i) && !self.towers[i].2 && hit(n, &format!("{path}/PlusBtn")) {
                            let e = self.entry(i);
                            e.max = if e.max < 0 { 1 } else { (e.max + 1).min(99) };
                        // SECTION: clicks: towers and their limits
                        } else if inc.contains(&i) && !self.towers[i].2 && hit(n, &format!("{path}/MinusBtn")) {
                            let e = self.entry(i);
                            e.max = if e.max <= 1 { -1 } else { e.max - 1 };
                        } else if hit(n, &format!("{path}/{MARKER_ICON}")) {
                            self.show_mod_info(n, &path, i);
                        } else {
                            self.add_remove(i);
                        }
                    } else if !hit(n, &format!("{base}/IncludedBg")) && !hit(n, &format!("{base}/ExcludedBg")) && !hit(n, &format!("{base}/MaxMonkeysBanner"))
                        && !["IncludedBg/ScrollRect/Viewport", "ExcludedBg/ScrollRect/Viewport", "IncludedBanner", "ExcludedBanner"].iter().any(|p| hit(n, &format!("{base}/{p}"))) {
                        self.commit_focus();
                        self.sub = Sub::Main;
                    }
                }
                Sub::Restrictions => {
                    let shown = n.in_view(RESTRICT_CONTENT.trim_end_matches("/Content"), at);
                    let picked = (0..self.towers.len()).find(|j| shown && hit(n, &format!("{RESTRICT_GRID}/R{j}")));
                    if let Some(j) = picked.filter(|j| hit(n, &format!("{RESTRICT_GRID}/R{j}/{MARKER_ICON}"))) {
                        self.show_mod_info(n, &format!("{RESTRICT_GRID}/R{j}"), j);
                    } else if let Some(j) = picked {
                        self.restricting = j;
                    } else if hit(n, &format!("{RESTRICT}/Paths/Buttons/ResetAllButton")) {
                        self.ask = Some(Ask::ResetAll);
                    } else if hit(n, &format!("{RESTRICT}/Paths/Buttons/ApplyAllButton")) {
                        self.ask = Some(Ask::ApplyAll);
                    } else if !["Paths", "ScrollRect", "Block", "MonkeyBg", "TitleBanner", "MonkeysBanner"].iter().any(|p| hit(n, &format!("{RESTRICT}/{p}"))) {
                        self.sub = Sub::Main;
                    }
                }
            }
        }
        if on_press && self.sub != Sub::Presets { self.left_on_press = true; }
        // SECTION: Escape; closes with the rules
        if is_key_pressed(KeyCode::Escape) && !asking && !rename_keys && !boss_esc && !std::mem::take(&mut self.opened_now) {
            if self.sub != Sub::Main {
                self.commit_focus();
                self.sub = Sub::Main;
            } else {
                closed = Some(Closed::Cancel);
            }
        }
        self.opened_now = false;
        self.node = Some(node);
        // (Viewing: whatever was clicked changes nothing; Done only closes.)
        if let Some(v) = &self.view {
            self.rules = v.clone();
            self.picked = self.view_mods.clone().unwrap_or_default();
            if matches!(closed, Some(Closed::Done(..) | Closed::Map { .. })) {
                closed = Some(Closed::Cancel);
            }
        }
        if closed.is_some() {
            self.open = false;
            self.blur = None;
            // (An empty "keep one out" marker is no tower.)
            if let Some(Closed::Done(c, _) | Closed::Map { rules: c, .. }) = closed.as_mut() {
                // (A round set whose mod was taken out of the match isn't kept, nor its settings.)
                let options = round_set_options(&self.mods, &self.picked);
                c.round_sets.retain(|s| options.iter().any(|o| o.0 == *s));
                c.mod_settings.retain(|id, _| self.picked.contains(id));
                let single = c.towers.len() == 1;
                c.towers.retain(|t| !t.tower.is_empty() || single);
            }
        }
        crate::uitree::block_input(self.open);
        closed
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_solo_match_offers_each_difficultys_modes_that_can_be_played() {
        for d in 0..3 {
            let modes = super::editor_modes(d);
            assert_eq!(modes[0].0, "Standard");
            for (button, name) in modes {
                assert_eq!(crate::community_index::mode_name(["Easy", "Medium", "Hard"][d], button).as_deref(), Some(name));
            }
        }
        assert_eq!(super::editor_modes(2).len(), 6);
    }
    use super::*;

    #[test]
    fn the_tower_list_reads_what_it_needs_and_skips_the_rest() {
        let (sets, ups, modes) = towers_of(br#"{"modes":{"Hard":{"cash":650.0,"lives":100,"start_round":3,"end_round":80,"sub":null},"X":{}},"defs":[{"x":[1,2]}],"shop":[{"id":"DartMonkey","set":1,"cost":200},{"id":"NoSet"},{"set":3}],
            "heroes":[{"id":"Quincy"}],"tower_tiers":{"DartMonkey":{"upgrades":[{"name":"Sharp Shots","path":0,"tier":1,"icon":"i"},{}],"tiers":[{}]},
            "A":null,"B":{},"C":{"upgrades":null}}}"#).unwrap();
        assert_eq!((sets["DartMonkey"], sets["NoSet"], sets["Quincy"], sets.len()), (1, 1, 16, 3));
        assert_eq!((ups["DartMonkey"].len(), ups["DartMonkey"][0].name.as_str(), ups["DartMonkey"][0].tier, ups.len()), (2, "Sharp Shots", 1, 4));
        assert_eq!(ups["DartMonkey"][0].icon.as_deref(), Some("i"));
        assert_eq!((modes["Hard"].cash, modes["Hard"].lives, modes["Hard"].start, modes["Hard"].end, modes["X"].start), (650.0, 100.0, 3, 80, 1));
    }

    /// The same towers, categories and upgrades as from the whole file as a tree.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn the_real_tower_list_is_the_whole_files() {
        let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json")).unwrap();
        let (sets, ups, _) = towers_of(&bytes).unwrap();
        let all: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let mut want = HashMap::new();
        for (list, other) in [("shop", 1), ("heroes", 16)] {
            for row in all[list].as_array().unwrap() { want.insert(row["id"].as_str().unwrap().to_string(), row["set"].as_u64().unwrap_or(other) as u8); }
        }
        assert_eq!(sets, want);
        let tiers = all["tower_tiers"].as_object().unwrap();
        assert!(ups.len() == tiers.len() && ups.len() > 20);
        for (id, entry) in tiers {
            let want: Vec<_> = entry["upgrades"].as_array().into_iter().flatten().map(|u| (u["name"].as_str().unwrap_or("").to_string(),
                u["path"].as_u64().unwrap_or(0) as usize, u["tier"].as_u64().unwrap_or(0) as usize, u["icon"].as_str().map(str::to_string))).collect();
            let got: Vec<_> = ups[id].iter().map(|u| (u.name.clone(), u.path, u.tier, u.icon.clone())).collect();
            assert_eq!(got, want, "{id}");
        }
    }

    #[test]
    fn a_matchs_mod_setting_edits_change_only_the_challenges_copy_and_round_trip() {
        let control = |min: f64, max: f64, default: f64| serde_json::from_value::<crate::modding::NumberSetting>(
            serde_json::json!({"min": min, "max": max, "step": 1.0, "default": default, "label": "Max tiers"})).unwrap();
        let m = ModEntry { id: "ultimate-crosspathing".into(), name: "Crosspathing".into(), description: String::new(), icon: None, issue: None, round_sets: Vec::new(), towers: Vec::new(),
            settings: crate::modding::SandboxSettings { custom: [("max_tiers".to_owned(), control(5.0, 15.0, 7.0))].into(), ..Default::default() },
            values: [("max_tiers".to_owned(), 12.0)].into() };
        let players = m.clone();
        let mut rules = Challenge::default();
        assert_eq!(match_setting(&rules, &m, "max_tiers"), Some(12.0), "no match value: the player's");
        step_match_setting(&mut rules, &m, "max_tiers", -1.0);
        step_match_setting(&mut rules, &m, "max_tiers", -1.0);
        assert_eq!(rules.mod_settings[&m.id]["max_tiers"], 10.0);
        assert_eq!(m, players, "the player's own values are untouched");
        // (At the control's end nothing changes; an unknown key is ignored.)
        let mut top = Challenge::default();
        top.mod_settings.insert(m.id.clone(), [("max_tiers".to_owned(), 15.0)].into());
        step_match_setting(&mut top, &m, "max_tiers", 1.0);
        step_match_setting(&mut top, &m, "nope", 1.0);
        assert_eq!(top.mod_settings[&m.id], [("max_tiers".to_owned(), 15.0)].into());
        // The copy survives the match's / room's file and the co-op message.
        let back: Challenge = serde_json::from_str(&serde_json::to_string(&rules).unwrap()).unwrap();
        assert_eq!(back.mod_settings, rules.mod_settings);
        assert_eq!(match_setting(&back, &m, "max_tiers"), Some(10.0));
        assert!(back.valid());
    }

    #[test]
    fn text_fields_follow_the_editors_rules() {
        let mut c = Challenge::default();
        input_set(&mut c, 0, "0");
        assert_eq!(c.cash, 0, "cash may be 0");
        input_set(&mut c, 1, "0");
        assert_eq!(c.lives, -1, "lives 0 is not set");
        input_set(&mut c, 1, "200");
        input_set(&mut c, 2, "150");
        assert_eq!(c.max_lives, 200, "max lives at least lives");
        input_set(&mut c, 3, "40");
        input_set(&mut c, 4, "30");
        assert_eq!(c.end_round, 40, "end round at least start");
        input_set(&mut c, 0, "99999999");
        assert_eq!(c.cash, 9_999_999);
        input_set(&mut c, 3, "");
        assert_eq!(c.start_round, -1);
        assert!(c.valid());
    }

    #[test]
    fn mods_row_names_the_mods_added() {
        let entry = |id: &str, name: &str| ModEntry { id: id.into(), name: name.into(), description: String::new(), icon: None, issue: None, round_sets: Vec::new(), towers: Vec::new(), settings: Default::default(), values: Default::default() };
        let mods = [entry("a", "Alpha"), entry("b", "Beta")];
        assert_eq!(mods_title(&mods, &[]), "Mods Included: none");
        assert_eq!(mods_title(&mods, &["b".into(), "a".into()]), "Mods Included: Alpha, Beta");
        assert_eq!(mod_sprite(&mods[0]), MOD_ICON);
    }

    #[test]
    fn a_boss_brings_its_round_set_and_takes_it_away_again() {
        let mut c = Challenge::default();
        // A boss's own round set goes with the boss; a mod's stays.
        c.round_sets = vec!["lych".into()];
        set_boss(&mut c, None, Path::new("no-such-data"));
        assert!(c.round_sets.is_empty());
        c.round_sets = vec!["modset".into()];
        set_boss(&mut c, Some(("Lych".into(), true)), Path::new("no-such-data"));
        assert_eq!(c.round_sets, ["modset"]);
        assert_eq!(c.boss.as_ref().unwrap().rounds, crate::boss_event::SPAWN_ROUNDS);
        let loc: HashMap<String, String> = [("Lych".to_string(), "Lych".to_string()), ("BossElite".to_string(), "Elite".to_string())].into();
        assert_eq!(boss_label(c.boss.as_ref(), &loc), "Lych");
        assert_eq!(boss_label(None, &loc), "None");
    }

    #[test]
    fn round_set_button_cycles_the_sets_of_the_mods_added() {
        let mk = |id: &str, name: &str, sets: &[&str]| ModEntry { id: id.into(), name: name.into(), description: String::new(), icon: None, issue: None, round_sets: sets.iter().map(|s| s.to_string()).collect(), towers: Vec::new(), settings: Default::default(), values: Default::default() };
        let mods = [mk("a", "Alpha", &["mod_rs_1"]), mk("b", "Beta", &["x", "bad id", "y"]), mk("c", "Gamma", &["z"])];
        assert!(round_set_options(&mods, &[]).is_empty());
        let o = round_set_options(&mods, &["a".into(), "b".into()]);
        assert_eq!(o, vec![("mod_rs_1".into(), "Alpha".into()), ("x".into(), "Beta / x".into()), ("y".into(), "Beta / y".into())]);
        let mut cur: Option<String> = None;
        let mut seen = Vec::new();
        for _ in 0..4 {
            cur = next_round_set(cur.as_ref(), &o);
            seen.push(cur.clone());
        }
        assert_eq!(seen, vec![Some("mod_rs_1".into()), Some("x".into()), Some("y".into()), None]);
        assert_eq!(next_round_set(Some(&"gone".to_string()), &o), None);
        let c = Challenge { round_sets: seen[1].iter().cloned().collect(), ..Default::default() };
        assert!(c.valid());
    }

    #[test]
    fn sliders_clamp_to_the_editors_range() {
        let mut c = Challenge::default();
        slider_set(&mut c, 0, 9000);
        assert_eq!(c.bloon_speed, 500);
        slider_set(&mut c, 6, 0);
        assert_eq!(slider_text(6, c.removable_cost), "Free");
        slider_set(&mut c, 6, 99999);
        assert_eq!(slider_text(6, c.removable_cost), "Disabled");
        assert!(c.valid());
    }

    #[test]
    fn tower_cards_use_category_frames_hide_hero_paths_and_bind_restriction_icons() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../local_extracted");
        if !root.join("ui/prefabs/ChallengeEditor.json").exists() { return; }
        let mut ed = ChallengeEditor::load(&root, crate::menus::load_loc(&root.join("text/English.xml")));
        let t = |id: &str, max: i32| ChallengeTower { tower: id.into(), max, blocked: [0; 3] };
        ed.open(
            Challenge { towers: vec![t("Geraldo", 1), t("DartMonkey", -1), t("SniperMonkey", -1), t("BananaFarm", -1)], ..Default::default() },
            false,
            "Medium",
            "Standard",
            vec![
                ("Geraldo".into(), Some("GeraldoIcon".into()), true),
                ("DartMonkey".into(), Some("DartMonkeyIcon".into()), false),
                ("SniperMonkey".into(), Some("SniperMonkeyIcon".into()), false),
                ("BananaFarm".into(), Some("BananaFarmIcon".into()), false),
            ],
            Vec::new(),
            Vec::new(),
        );
        ed.sub = Sub::Restrictions;
        ed.bind();
        let n = ed.node.as_ref().unwrap();
        let strip = n.find(STRIP).unwrap();
        let s0 = strip.find("S0").unwrap();
        assert_eq!(s0.img.as_ref().and_then(|i| i.sprite.as_deref()), Some("TowerContainerHero"));
        assert!(!s0.find("PathNumber").unwrap().active, "hero card must hide 5-5-5 PathNumber");
        assert_eq!(strip.find("S1").unwrap().img.as_ref().and_then(|i| i.sprite.as_deref()), Some("TowerContainerPrimary"));
        assert_eq!(strip.find("S2").unwrap().img.as_ref().and_then(|i| i.sprite.as_deref()), Some("TowerContainerMilitary"));
        assert_eq!(strip.find("S3").unwrap().img.as_ref().and_then(|i| i.sprite.as_deref()), Some("TowerContainerSupport"));
        let u1 = n.find(&format!("{RESTRICT}/Paths/Path 1/Handle Slide Area/Upgrades/Upgrade (1)/UpgradeButton")).unwrap();
        assert!(u1.find("UpgradeIcon").unwrap().active, "restriction upgrade icon must be bound");
        assert!(u1.find("UpgradeIcon").unwrap().img.as_ref().and_then(|i| i.sprite.as_deref()).is_some());
    }

    fn towers_editor() -> ChallengeEditor {
        let mut ed = ChallengeEditor::load(Path::new("."), HashMap::new());
        ed.open(Challenge::default(), false, "Medium", "Standard", vec![
            ("DartMonkey".into(), None, false), ("TackShooter".into(), None, false),
            (CHOSEN_HERO.into(), None, true), ("Quincy".into(), None, true), ("Adora".into(), None, true),
        ], Vec::new(), Vec::new());
        ed
    }

    #[test]
    fn removing_a_tower_takes_it_out_of_the_rules() {
        // (AddRemoveTower: excluded, max 0, no blocked tiers; back in: any number.)
        let mut ed = towers_editor();
        assert_eq!(ed.included(), vec![0, 1, 2], "every tower and the chosen hero by default");
        ed.entry(1).blocked = [1, 0, 0];
        ed.add_remove(1);
        assert!(!ed.included().contains(&1));
        assert!(ed.rules.towers.iter().all(|t| t.tower != "TackShooter"), "an excluded tower isn't listed: not buyable");
        ed.add_remove(1);
        let e = ed.rules.towers.iter().find(|t| t.tower == "TackShooter").unwrap();
        assert_eq!((e.max, e.blocked), (-1, [0; 3]));
        // Every tower out: still not "every tower".
        for i in ed.included() { ed.add_remove(i); }
        assert!(ed.included().is_empty() && !ed.rules.towers.is_empty() && ed.rules.towers.iter().all(|t| t.max == 0));
    }

    #[test]
    fn a_tiers_button_allows_and_blocks_as_the_game_does() {
        // (ButtonClicked @0x180d4f3a0.)
        assert_eq!([0, 1, 2, 3, 4].map(|i| path_after_click(5, i)), [0, 1, 2, 3, 4], "an allowed tier: it and those after it are blocked");
        assert_eq!([0, 1, 2, 3, 4].map(|i| path_after_click(0, i)), [1, 2, 3, 4, 5], "a blocked one: it and those before it are allowed");
        assert_eq!((path_after_short_drag(5, 4), path_after_short_drag(5, 2), path_after_short_drag(2, 3)), (4, 3, 4));
        assert_eq!([0, 1, 3, 5].map(path_place), [0.0, 0.0, 0.5, 1.0]);
    }

    #[test]
    fn apply_all_and_reset_all_reach_every_tower_available_and_no_hero() {
        let mut ed = towers_editor();
        ed.add_remove(1);
        ed.entry(0).blocked = [2, 0, 5];
        ed.add_remove(1);
        ed.block_all([2, 0, 5]);
        let blocked = |ed: &ChallengeEditor, id: &str| ed.rules.towers.iter().find(|t| t.tower == id).unwrap().blocked;
        assert_eq!((blocked(&ed, "DartMonkey"), blocked(&ed, "TackShooter"), blocked(&ed, CHOSEN_HERO)), ([2, 0, 5], [2, 0, 5], [0; 3]));
        ed.block_all([0; 3]);
        assert!(ed.rules.towers.iter().all(|t| t.blocked == [0; 3]));
    }

    #[test]
    fn one_hero_at_most_with_no_count() {
        let mut ed = towers_editor();
        ed.add_remove(3);
        assert_eq!(ed.included(), vec![0, 1, 3], "adding Quincy excludes the chosen hero");
        assert_eq!(ed.rules.towers.iter().find(|t| t.tower == "Quincy").unwrap().max, 1);
        ed.add_remove(4);
        assert_eq!(ed.included(), vec![0, 1, 4], "one hero at most");
        assert!(ed.rules.towers.iter().filter(|t| ["Quincy", "Adora", CHOSEN_HERO].contains(&t.tower.as_str())).count() == 1);
    }

    #[test]
    fn tower_counts_follow_plus_and_minus() {
        // (DCModTowerDisplay.PlusClicked / MinusClicked: -1 ("∞") <-> 1..99.)
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../local_extracted");
        if !root.join("ui/prefabs/ChallengeEditor.json").exists() { return; }
        let mut ed = ChallengeEditor::load(&root, HashMap::new());
        ed.open(Challenge::default(), false, "Medium", "Standard", vec![("DartMonkey".into(), None, false), ("Quincy".into(), None, true)], Vec::new(), Vec::new());
        ed.add_remove(1);
        ed.sub = Sub::Towers;
        ed.bind();
        let n = ed.node.as_ref().unwrap();
        let grid = format!("{SELECT}/IncludedBg/ScrollRect/Viewport/Content/IncludedTowers");
        let dart = n.find(&format!("{grid}/T0")).unwrap();
        assert!(dart.find("TowerCountIcon").unwrap().active && dart.find("PlusBtn").unwrap().active);
        assert_eq!(dart.find("TowerCountIcon/Text").unwrap().txt.as_ref().map(|t| t.text.as_str()), Some("\u{221e}"));
        assert_eq!(dart.find("PathNumber").unwrap().txt.as_ref().map(|t| t.text.as_str()), Some(""), "no blocked tiers: no path text");
        let hero = n.find(&format!("{grid}/T1")).unwrap();
        assert!(!hero.find("TowerCountIcon").unwrap().active && !hero.find("PlusBtn").unwrap().active, "a hero has no count");
    }

    #[test]
    fn tower_lists_clip_to_viewport_while_keeping_layout_structure() {
        let mk = |name: &str| Node::from_json(&serde_json::json!({"name": name, "active": true}));
        let mut leaf = mk("SpecialConditionsDropdown");
        leaf.screen = Rect::new(20.0, 20.0, 80.0, 40.0);
        let mut n = ["Canvas", "ChallengeEditor", "Container", "ScrollArea", "Viewport", "Content", "Everything", "TopArea", "GameModeRules"]
            .iter().rev().fold(leaf, |child, &name| {
                let mut p = mk(name);
                p.children.push(child);
                p
            });
        let mut root = mk("Scene");
        root.children.push(n);
        n = root;
        n.find_mut(VIEWPORT).unwrap().screen = Rect::new(0.0, 100.0, 500.0, 300.0);
        let at = vec2(40.0, 30.0);
        let hit = |n: &Node, p: &str| n.rect(p).is_some_and(|r| r.contains(at));
        assert!(!n.in_view(VIEWPORT, at));
        assert!(hit(&n, &format!("{RULES}/SpecialConditionsDropdown")));
    }

    #[test]
    fn a_mods_towers_join_the_lists() {
        let mut e = ChallengeEditor::load(Path::new("."), HashMap::new());
        let t = |id: &str, hero| (id.to_owned(), Some(format!("{id}Icon")), hero);
        let m = ModEntry { id: "m".into(), name: "A Mod".into(), description: String::new(), icon: None, issue: None, round_sets: Vec::new(),
            towers: vec![("mod_1_DartMonkey".into(), "DartMonkey".into(), "My Dart".into()), ("mod_2_Quincy".into(), "Quincy".into(), "My Quincy".into())],
            settings: Default::default(), values: Default::default() };
        let rules = Challenge { towers: vec![ChallengeTower { tower: "DartMonkey".into(), max: 3, blocked: [0; 3] }], ..Default::default() };
        e.open(rules, true, "Medium", "Standard", vec![t("Quincy", true), t("DartMonkey", false), t("mod_1_DartMonkey", false)], vec![m], Vec::new());
        let ids = |e: &ChallengeEditor| e.towers.iter().map(|t| t.0.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&e), ["Quincy", "DartMonkey"]);
        e.picked.push("m".into());
        e.sync_towers(true);
        assert_eq!(ids(&e), ["Quincy", "mod_2_Quincy", "DartMonkey", "mod_1_DartMonkey"]);
        assert_eq!(e.name("mod_1_DartMonkey"), "My Dart");
        assert_eq!(e.towers[3].1.as_deref(), Some("DartMonkeyIcon"));
        // (A hero joins with none allowed.)
        assert_eq!(e.rules.towers.iter().map(|t| (t.tower.as_str(), t.max)).collect::<Vec<_>>(), [("DartMonkey", 3), ("mod_1_DartMonkey", -1)]);
        assert!(e.rules.valid());
        e.picked.clear();
        e.sync_towers(true);
        assert_eq!(e.rules.towers.len(), 1);
    }
    #[test]
    fn a_mods_towers_bubble_stays_on_the_screen() {
        let size = vec2(3840.0, 2160.0);
        assert_eq!(mod_info_spot(vec2(0.0, 0.0), size), vec2(0.0, 0.0));
        assert_eq!(mod_info_spot(vec2(-1900.0, 1000.0), size), vec2(-1220.0, 651.0));
    }
}
