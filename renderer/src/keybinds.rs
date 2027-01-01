//! Hotkeys (BTD6's HotkeysData; rebindable on the Hotkeys screen, saved in settings.json
//! "hotkeys" as action -> key name, "" for unbound).
//!
//! The screen's sections follow HotkeysData's dictionaries (HotkeysData.Default @0x180decaf0):
//! monkeys (+0x10: towers, Heroes, upgrade paths, targeting, tower specials), gameplay (+0x18:
//! Sell, Play, Pause, activated abilities, Copy), sandbox (+0x20) and the Advanced Hotkeys ones
//! (+0x28 / +0x30 / +0x38), each in Default's order, with Default's keys and chords (Default
//! stores each as (modifier KeyCode, key): (LeftControl, Tab) is Ctrl+Tab). A chord fires as
//! HotkeyButton._inputAction_performed does: its key pressed while HotkeysData2.GetPressedModifier
//! is the chord's own modifier (Shift before Alt before Ctrl; None for a plain key).

use macroquad::prelude::KeyCode;
use std::collections::HashMap;

/// Tower hotkeys with HotkeysData.Default's keys (Desperado, Mermonkey, Skywarden and
/// Bloonscrapper unbound), in shop order (Skywarden after Mermonkey).
pub const TOWER_DEFAULTS: [(&str, Option<Chord>); 27] = [
    ("DartMonkey", key(KeyCode::Q)),
    ("BoomerangMonkey", key(KeyCode::W)),
    ("BombShooter", key(KeyCode::E)),
    ("TackShooter", key(KeyCode::R)),
    ("IceMonkey", key(KeyCode::T)),
    ("GlueGunner", key(KeyCode::Y)),
    ("Desperado", None),
    ("SniperMonkey", key(KeyCode::Z)),
    ("MonkeySub", key(KeyCode::X)),
    ("MonkeyBuccaneer", key(KeyCode::C)),
    ("MonkeyAce", key(KeyCode::V)),
    ("HeliPilot", key(KeyCode::B)),
    ("MortarMonkey", key(KeyCode::N)),
    ("DartlingGunner", key(KeyCode::M)),
    ("WizardMonkey", key(KeyCode::A)),
    ("SuperMonkey", key(KeyCode::S)),
    ("NinjaMonkey", key(KeyCode::D)),
    ("Alchemist", key(KeyCode::F)),
    ("Druid", key(KeyCode::G)),
    ("Mermonkey", None),
    ("Skywarden", None),
    ("BananaFarm", key(KeyCode::H)),
    ("SpikeFactory", key(KeyCode::J)),
    ("MonkeyVillage", key(KeyCode::K)),
    ("EngineerMonkey", key(KeyCode::L)),
    ("BeastHandler", key(KeyCode::I)),
    ("Bloonscrapper", None),
];

/// HotkeyModifier (None, Shift, Alt, Ctrl).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Modifier {
    None,
    Shift,
    Alt,
    Ctrl,
}

impl Modifier {
    /// Its Enum.ToString, as the Hotkeys screen shows it and settings.json saves it.
    pub fn name(self) -> &'static str {
        match self {
            Modifier::None => "",
            Modifier::Shift => "Shift",
            Modifier::Alt => "Alt",
            Modifier::Ctrl => "Ctrl",
        }
    }
}

/// A binding: a key, with the modifier that must be the one held.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Chord {
    pub key: KeyCode,
    pub modifier: Modifier,
}

pub const fn key(key: KeyCode) -> Option<Chord> {
    Some(Chord { key, modifier: Modifier::None })
}

pub const fn shift(key: KeyCode) -> Option<Chord> {
    Some(Chord { key, modifier: Modifier::Shift })
}

pub const fn ctrl(key: KeyCode) -> Option<Chord> {
    Some(Chord { key, modifier: Modifier::Ctrl })
}

/// HotkeysData2.GetPressedModifier: Shift if a Shift is down, else Alt, else Ctrl, else None.
pub fn pressed_modifier() -> Modifier {
    use macroquad::prelude::is_key_down as down;
    if down(KeyCode::LeftShift) || down(KeyCode::RightShift) {
        Modifier::Shift
    } else if down(KeyCode::LeftAlt) || down(KeyCode::RightAlt) {
        Modifier::Alt
    } else if down(KeyCode::LeftControl) || down(KeyCode::RightControl) {
        Modifier::Ctrl
    } else {
        Modifier::None
    }
}

/// An action row: (action id, label / localization key, default binding).
pub type Row = (&'static str, &'static str, Option<Chord>);

/// The monkeys column after the towers (ReverseChangeTargeting's default is Ctrl+Tab).
pub const MONKEYS_EXTRA: [Row; 8] = [
    ("hero", "Heroes", key(KeyCode::U)),
    ("upgrade1", "Upgrade Path 1", key(KeyCode::Comma)),
    ("upgrade2", "Upgrade Path 2", key(KeyCode::Period)),
    ("upgrade3", "Upgrade Path 3", key(KeyCode::Slash)),
    ("targeting", "ChangeTargeting", key(KeyCode::Tab)),
    ("reverse_targeting", "ReverseChangeTargeting", ctrl(KeyCode::Tab)),
    ("special", "Tower Special", key(KeyCode::PageDown)),
    ("special2", "Tower Special 2", key(KeyCode::PageUp)),
];

/// HotkeysData.Default 58.2 @0x180decaf0. Send Next Round (Shift+Space; races, DEVIATIONS.md "Removed from BTD6") is left out. "power:<id>": a Power's button in the Powers menu.
pub const GAMEPLAY: [Row; 30] = [
    ("sell", "Sell", key(KeyCode::Backspace)),
    ("play", "PlayFastForward", key(KeyCode::Space)),
    ("pause", "Pause", key(KeyCode::GraveAccent)),
    ("ability1", "Activated Ability 1", key(KeyCode::Key1)),
    ("ability2", "Activated Ability 2", key(KeyCode::Key2)),
    ("ability3", "Activated Ability 3", key(KeyCode::Key3)),
    ("ability4", "Activated Ability 4", key(KeyCode::Key4)),
    ("ability5", "Activated Ability 5", key(KeyCode::Key5)),
    ("ability6", "Activated Ability 6", key(KeyCode::Key6)),
    ("ability7", "Activated Ability 7", key(KeyCode::Key7)),
    ("ability8", "Activated Ability 8", key(KeyCode::Key8)),
    ("ability9", "Activated Ability 9", key(KeyCode::Key9)),
    ("ability10", "Activated Ability 10", key(KeyCode::Key0)),
    ("ability11", "Activated Ability 11", key(KeyCode::Minus)),
    ("ability12", "Activated Ability 12", key(KeyCode::Equal)),
    ("power:RoadSpikes", "RoadSpikes", shift(KeyCode::Key1)),
    ("power:MoabMine", "MoabMine", shift(KeyCode::Key2)),
    ("power:GlueTrap", "GlueTrap", shift(KeyCode::Key3)),
    ("power:CamoTrap", "CamoTrap", shift(KeyCode::Key4)),
    ("power:BananaFarmer", "BananaFarmer", shift(KeyCode::Key5)),
    ("power:TechBot", "TechBot", shift(KeyCode::Key6)),
    ("power:EnergisingTotem", "EnergisingTotem", shift(KeyCode::Key7)),
    ("power:Pontoon", "Pontoon", shift(KeyCode::Key8)),
    ("power:PortableLake", "PortableLake", shift(KeyCode::Key9)),
    ("power:SuperMonkeyStorm", "SuperMonkeyStorm", shift(KeyCode::Key0)),
    ("power:MonkeyBoost", "MonkeyBoost", shift(KeyCode::Minus)),
    ("power:Thrive", "Thrive", shift(KeyCode::Equal)),
    ("power:DartTime", "DartTime", shift(KeyCode::LeftBracket)),
    ("power:CashDrop", "CashDrop", shift(KeyCode::RightBracket)),
    ("copy", "Copy", ctrl(KeyCode::C)),
];

pub const SANDBOX: [Row; 17] = [
    ("send:Red", "Send Red Bloon", ctrl(KeyCode::Key1)),
    ("send:Blue", "Send Blue Bloon", ctrl(KeyCode::Key2)),
    ("send:Green", "Send Green Bloon", ctrl(KeyCode::Key3)),
    ("send:Yellow", "Send Yellow Bloon", ctrl(KeyCode::Key4)),
    ("send:Pink", "Send Pink Bloon", ctrl(KeyCode::Key5)),
    ("send:Black", "Send Black Bloon", ctrl(KeyCode::Key6)),
    ("send:Purple", "Send Purple Bloon", ctrl(KeyCode::Key7)),
    ("send:White", "Send White Bloon", ctrl(KeyCode::Key8)),
    ("send:Lead", "Send Lead Bloon", ctrl(KeyCode::Key9)),
    ("send:Zebra", "Send Zebra Bloon", ctrl(KeyCode::Key0)),
    ("send:Rainbow", "Send Rainbow Bloon", ctrl(KeyCode::Minus)),
    ("send:Ceramic", "Send Ceramic Bloon", ctrl(KeyCode::Equal)),
    ("send:Moab", "Send MOAB", ctrl(KeyCode::O)),
    ("send:Bfb", "Send BFB", ctrl(KeyCode::P)),
    ("send:Zomg", "Send ZOMG", ctrl(KeyCode::LeftBracket)),
    ("send:Ddt", "Send DDT", ctrl(KeyCode::RightBracket)),
    ("send:Bad", "Send BAD", ctrl(KeyCode::Backslash)),
];

/// The Pro Powers (HotkeysData.monkeysAdvanced), unbound.
pub const MONKEYS_ADVANCED: [Row; 5] = [
    ("power:BananaFarmerPro", "BananaFarmerPro", None),
    ("power:SuperMonkeyBeacon", "SuperMonkeyBeacon", None),
    ("power:MonkeyBoostPro", "MonkeyBoostPro", None),
    ("power:TechBotPrime", "TechBotPrime", None),
    ("power:PortableLakePro", "PortableLakePro", None),
];

/// (HotkeysData.towerShopInventoryKeys last, a loop at the end of Default: Geraldo's shop items and Corvus's spells in their order.)
pub const GAMEPLAY_ADVANCED: [Row; 22] = [
    ("merge_beast", "Merge Beast", None),
    ("quick_restart", "Quick Restart", None),
    ("selected_ability1", "Selected Tower Ability 1", None),
    ("selected_ability2", "Selected Tower Ability 2", None),
    ("selected_ability3", "Selected Tower Ability 3", None),
    ("centered_path", "Centered Path Position", None),
    ("inventory1", "TowerShopInventory1", None),
    ("inventory2", "TowerShopInventory2", None),
    ("inventory3", "TowerShopInventory3", None),
    ("inventory4", "TowerShopInventory4", None),
    ("inventory5", "TowerShopInventory5", None),
    ("inventory6", "TowerShopInventory6", None),
    ("inventory7", "TowerShopInventory7", None),
    ("inventory8", "TowerShopInventory8", None),
    ("inventory9", "TowerShopInventory9", None),
    ("inventory10", "TowerShopInventory10", None),
    ("inventory11", "TowerShopInventory11", None),
    ("inventory12", "TowerShopInventory12", None),
    ("inventory13", "TowerShopInventory13", None),
    ("inventory14", "TowerShopInventory14", None),
    ("inventory15", "TowerShopInventory15", None),
    ("inventory16", "TowerShopInventory16", None),
];

pub const SANDBOX_ADVANCED: [Row; 6] = [
    ("clear_bloons", "Clear Bloons", None),
    ("clear_towers", "Clear Towers", None),
    ("reset_cooldowns", "Reset Cooldowns", None),
    ("reset_damage", "Reset Damage", None),
    ("set_cash", "Set Cash", None),
    ("set_health", "Set Health", None),
];

/// Keys a binding may use, with their display / save names.
pub const KEYS: [(KeyCode, &str); 67] = [
    (KeyCode::A, "A"), (KeyCode::B, "B"), (KeyCode::C, "C"), (KeyCode::D, "D"), (KeyCode::E, "E"), (KeyCode::F, "F"),
    (KeyCode::G, "G"), (KeyCode::H, "H"), (KeyCode::I, "I"), (KeyCode::J, "J"), (KeyCode::K, "K"), (KeyCode::L, "L"),
    (KeyCode::M, "M"), (KeyCode::N, "N"), (KeyCode::O, "O"), (KeyCode::P, "P"), (KeyCode::Q, "Q"), (KeyCode::R, "R"),
    (KeyCode::S, "S"), (KeyCode::T, "T"), (KeyCode::U, "U"), (KeyCode::V, "V"), (KeyCode::W, "W"), (KeyCode::X, "X"),
    (KeyCode::Y, "Y"), (KeyCode::Z, "Z"), (KeyCode::Key0, "0"), (KeyCode::Key1, "1"), (KeyCode::Key2, "2"),
    (KeyCode::Key3, "3"), (KeyCode::Key4, "4"), (KeyCode::Key5, "5"), (KeyCode::Key6, "6"), (KeyCode::Key7, "7"),
    (KeyCode::Key8, "8"), (KeyCode::Key9, "9"), (KeyCode::Minus, "-"), (KeyCode::Equal, "="), (KeyCode::Comma, ","),
    (KeyCode::Period, "."), (KeyCode::Slash, "/"), (KeyCode::Semicolon, ";"), (KeyCode::Apostrophe, "'"),
    (KeyCode::LeftBracket, "["), (KeyCode::RightBracket, "]"), (KeyCode::Backslash, "\\"), (KeyCode::GraveAccent, "`"),
    (KeyCode::Tab, "Tab"), (KeyCode::Backspace, "Backspace"), (KeyCode::Space, "Space"), (KeyCode::Enter, "Enter"),
    (KeyCode::Escape, "Escape"), (KeyCode::Delete, "Delete"), (KeyCode::Insert, "Insert"), (KeyCode::Home, "Home"),
    (KeyCode::End, "End"), (KeyCode::PageUp, "Page Up"), (KeyCode::PageDown, "Page Down"), (KeyCode::Up, "Up"),
    (KeyCode::Down, "Down"), (KeyCode::Left, "Left"), (KeyCode::Right, "Right"), (KeyCode::Kp0, "Num 0"),
    (KeyCode::Kp1, "Num 1"), (KeyCode::Kp2, "Num 2"), (KeyCode::Kp3, "Num 3"), (KeyCode::Kp4, "Num 4"),
];

/// Shift, Alt and Ctrl as keys of their own: what each is as a modifier, and its display / save name.
const MODIFIER_KEYS: [(KeyCode, Modifier, &str); 6] = [
    (KeyCode::LeftShift, Modifier::Shift, "LeftShift"), (KeyCode::RightShift, Modifier::Shift, "RightShift"),
    (KeyCode::LeftAlt, Modifier::Alt, "LeftAlt"), (KeyCode::RightAlt, Modifier::Alt, "RightAlt"),
    (KeyCode::LeftControl, Modifier::Ctrl, "LeftCtrl"), (KeyCode::RightControl, Modifier::Ctrl, "RightCtrl"),
];

/// A modifier bound alone: the game keeps it as that modifier with its own key (Shift, "leftShift").
fn alone(c: Chord) -> bool {
    MODIFIER_KEYS.iter().any(|(k, m, _)| *k == c.key && *m == c.modifier)
}

pub fn key_name(k: KeyCode) -> &'static str {
    if let Some(m) = MODIFIER_KEYS.iter().find(|m| m.0 == k) { return m.2; }
    KEYS.iter().find(|(c, _)| *c == k).map_or("?", |(_, n)| n)
}

/// The Hotkeys screen's text for a key: HotkeysScreenField.UpdateUi shows
/// InputActionUtil.GetDisplayPathName (the control path after its '/', e.g. "<Keyboard>/backquote")
/// through FirstCharToUpper, so Unity's keyboard control names: "Backquote", "Comma", "PageDown".
pub fn key_label(k: KeyCode) -> &'static str {
    match k {
        KeyCode::Minus => "Minus", KeyCode::Equal => "Equals", KeyCode::Comma => "Comma", KeyCode::Period => "Period",
        KeyCode::Slash => "Slash", KeyCode::Semicolon => "Semicolon", KeyCode::Apostrophe => "Quote",
        KeyCode::LeftBracket => "LeftBracket", KeyCode::RightBracket => "RightBracket", KeyCode::Backslash => "Backslash",
        KeyCode::GraveAccent => "Backquote", KeyCode::PageUp => "PageUp", KeyCode::PageDown => "PageDown",
        KeyCode::Up => "UpArrow", KeyCode::Down => "DownArrow", KeyCode::Left => "LeftArrow", KeyCode::Right => "RightArrow",
        KeyCode::Kp0 => "Numpad0", KeyCode::Kp1 => "Numpad1", KeyCode::Kp2 => "Numpad2", KeyCode::Kp3 => "Numpad3",
        KeyCode::Kp4 => "Numpad4",
        _ => key_name(k),
    }
}

fn key_from(name: &str) -> Option<KeyCode> {
    KEYS.iter().find(|(_, n)| *n == name).map(|(c, _)| *c).or_else(|| MODIFIER_KEYS.iter().find(|m| m.2 == name).map(|m| m.0))
}

/// The Hotkeys screen's text for a binding: HotkeysScreenField.UpdateUi, a chord as
/// GetDisplayPathName(modifier) + " + " + the key ("Ctrl + C").
pub fn chord_label(c: Chord) -> String {
    match c.modifier {
        Modifier::None => key_label(c.key).to_string(),
        _ if alone(c) => key_label(c.key).to_string(),
        m => format!("{} + {}", m.name(), key_label(c.key)),
    }
}

/// A binding's settings.json text: the key's name, after "Ctrl+" / "Shift+" / "Alt+" for a chord.
pub fn chord_name(c: Chord) -> String {
    match c.modifier {
        Modifier::None => key_name(c.key).to_string(),
        m => format!("{}+{}", m.name(), key_name(c.key)),
    }
}

/// Reads `chord_name`'s text; a plain key name (every save before chords) is a plain key.
fn chord_from(name: &str) -> Option<Chord> {
    for m in [Modifier::Shift, Modifier::Alt, Modifier::Ctrl] {
        if let Some(k) = name.strip_prefix(m.name()).and_then(|r| r.strip_prefix('+')).filter(|r| !r.is_empty()) {
            return key_from(k).map(|key| Chord { key, modifier: m });
        }
    }
    key_from(name).map(|key| Chord { key, modifier: Modifier::None })
}

/// A row's text (HotkeysScreenField.Initialise @0x1808a9ff0): its localization key's, a shop item's "Tower Panel Inventory {0}" with its number.
pub fn label(loc: &HashMap<String, String>, row: &str) -> String {
    if let Some(n) = row.strip_prefix("TowerShopInventory") {
        return loc.get("TowerShopInventoryX").map_or("Tower Panel Inventory {0}", String::as_str).replace("{0}", n);
    }
    loc.get(row).cloned().unwrap_or_else(|| row.to_owned())
}

/// Every non-tower row.
pub fn all_rows() -> impl Iterator<Item = &'static Row> {
    MONKEYS_EXTRA.iter().chain(GAMEPLAY.iter()).chain(SANDBOX.iter()).chain(MONKEYS_ADVANCED.iter()).chain(GAMEPLAY_ADVANCED.iter()).chain(SANDBOX_ADVANCED.iter())
}

/// Autotest only (RRBTD6_AUTOTEST_KEYS=frame:action,...): this frame the action's key counts as pressed.
static SYNTH_KEY: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

pub fn set_synth_key(action: Option<String>) {
    *SYNTH_KEY.lock().unwrap() = action;
}

#[derive(Clone)]
pub struct Keybinds {
    /// action -> binding ("tower:<id>" for towers); unbound actions are absent.
    pub keys: HashMap<String, Chord>,
    /// A text field has the keyboard: no hotkey fires.
    pub muted: bool,
    /// Keys a match's mods claim (`mod_input`): their hotkeys don't fire, except pause.
    pub claimed: Vec<KeyCode>,
}

impl Keybinds {
    pub fn defaults() -> Self {
        let mut keys: HashMap<String, Chord> =
            TOWER_DEFAULTS.iter().filter_map(|(t, k)| Some((format!("tower:{t}"), (*k)?))).collect();
        keys.extend(all_rows().filter_map(|(a, _, k)| Some((a.to_string(), (*k)?))));
        Self { keys, muted: false, claimed: Vec::new() }
    }

    pub fn load(settings: &serde_json::Value) -> Self {
        let mut b = Self::defaults();
        if let Some(m) = settings["hotkeys"].as_object() {
            let mut saved = Vec::new();
            for (a, v) in m {
                match v.as_str().and_then(chord_from) {
                    Some(k) => {
                        b.keys.insert(a.clone(), k);
                        saved.push(k);
                    }
                    None if v.as_str() == Some("") => {
                        b.keys.remove(a);
                    }
                    None => {}
                }
            }
            // An action the settings don't mention (added in a newer version) keeps its default
            // key only if the player hasn't given that key to another action: otherwise one key
            // would fire both.
            b.keys.retain(|a, k| m.contains_key(a) || !saved.contains(k));
        }
        b
    }

    pub fn to_json(&self) -> serde_json::Value {
        let every = TOWER_DEFAULTS.iter().map(|(t, _)| format!("tower:{t}")).chain(all_rows().map(|(a, _, _)| a.to_string()));
        serde_json::Value::Object(every.map(|a| {
            let v = self.keys.get(&a).map_or(String::new(), |k| chord_name(*k));
            (a, serde_json::json!(v))
        }).collect())
    }

    /// HotkeyButton._inputAction_performed (@0x180de9740): the key pressed with exactly the chord's modifier
    /// held (pressed_modifier); a modifier bound alone needs nothing else.
    pub fn pressed(&self, action: &str) -> bool {
        if SYNTH_KEY.lock().unwrap().as_deref() == Some(action) {
            return true;
        }
        !self.muted && self.keys.get(action).is_some_and(|c| (action == "pause" || !self.claimed.contains(&c.key)) && macroquad::prelude::is_key_pressed(c.key) && (alone(*c) || pressed_modifier() == c.modifier)) || !self.muted && crate::controller::asked(action)
    }

    /// The key is down, this frame or since before (IsHotkeyDown: a held tower hotkey).
    pub fn held(&self, action: &str) -> bool {
        !self.muted && self.keys.get(action).is_some_and(|c| !self.claimed.contains(&c.key) && macroquad::prelude::is_key_down(c.key) && (alone(*c) || pressed_modifier() == c.modifier))
    }

    /// Binds `action` to `key`; another action that had the key has none then
    /// (HotkeysScreen.ChangeField @0x1808aad50 empties every other field with it).
    pub fn set(&mut self, action: &str, key: Chord) {
        self.keys.retain(|a, k| *k != key || a == action);
        self.keys.insert(action.to_string(), key);
    }
}

/// The key pressed this frame, if it's one a binding may use: Shift, Alt and Ctrl first, as themselves.
pub fn any_pressed() -> Option<Chord> {
    let down = |k: &KeyCode| macroquad::prelude::is_key_pressed(*k);
    MODIFIER_KEYS.iter().find(|m| down(&m.0)).map(|m| Chord { key: m.0, modifier: m.1 })
        .or_else(|| KEYS.iter().map(|(k, _)| *k).find(|k| down(k)).map(|key| Chord { key, modifier: Modifier::None }))
}

/// A Hotkeys row waiting for its key (HotkeysScreen.OnStartChangingHotkey @0x1808abaf0).
#[derive(Default)]
pub struct Waiting {
    /// Shift, Alt or Ctrl was pressed (it needn't stay down): until when the key that goes with it may follow, and
    /// whether that is still listened for.
    first: Option<(Chord, f64, bool)>,
}

impl Waiting {
    /// `pressed` this frame at `now`: the binding, once it's known. BindWithModifier @0x1808aa900 waits 2 seconds for the
    /// second key; without one the modifier itself is bound (HotkeyTimeout @0x1808aafd0). Another modifier isn't taken as
    /// the second key, and nothing is after it.
    pub fn step(&mut self, pressed: Option<Chord>, now: f64) -> Option<Chord> {
        match (&mut self.first, pressed) {
            (None, Some(c)) if c.modifier != Modifier::None => { self.first = Some((c, now + 2.0, true)); None }
            (None, c) => c,
            (Some((c, until, _)), _) if now >= *until => Some(*c),
            (Some((_, _, listening)), Some(k)) if k.modifier != Modifier::None => { *listening = false; None }
            (Some((c, _, true)), Some(k)) => Some(Chord { key: k.key, modifier: c.modifier }),
            _ => None,
        }
    }
    /// The modifier pressed so far: another row clicked binds it at once.
    pub fn so_far(&self) -> Option<Chord> { self.first.map(|f| f.0) }
    /// What the row says.
    pub fn text(&self) -> String {
        self.first.map_or("<press any key>".into(), |f| format!("{} + <next>", f.0.modifier.name()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// HotkeysData.Default: Shift + the number row for the Powers, in its order; none for the Pro ones; no key twice.
    #[test]
    fn every_power_has_btd6s_key() {
        let b = Keybinds::defaults();
        let shift = |k| Some(Chord { key: k, modifier: Modifier::Shift });
        for (id, k) in [("RoadSpikes", KeyCode::Key1), ("SuperMonkeyStorm", KeyCode::Key0), ("Thrive", KeyCode::Equal), ("DartTime", KeyCode::LeftBracket), ("CashDrop", KeyCode::RightBracket)] {
            assert_eq!(b.keys.get(&format!("power:{id}")).copied(), shift(k), "{id}");
        }
        assert_eq!(all_rows().filter(|r| r.0.starts_with("power:")).count(), 19);
        assert!(MONKEYS_ADVANCED.iter().all(|r| !b.keys.contains_key(r.0)));
        let keys: Vec<_> = b.keys.values().collect();
        assert!(keys.iter().enumerate().all(|(i, k)| !keys[..i].contains(k)));
    }

    fn p(key: KeyCode) -> Chord {
        Chord { key, modifier: Modifier::None }
    }

    #[test]
    fn a_modifier_waits_two_seconds_for_its_key_and_is_bound_alone_without_one() {
        let shift = Chord { key: KeyCode::LeftShift, modifier: Modifier::Shift };
        let ctrl = Chord { key: KeyCode::RightControl, modifier: Modifier::Ctrl };
        let mut w = Waiting::default();
        assert_eq!(w.text(), "<press any key>");
        assert_eq!(w.step(Some(shift), 10.0), None);
        assert_eq!((w.text().as_str(), w.so_far()), ("Shift + <next>", Some(shift)));
        assert_eq!(w.step(Some(p(KeyCode::A)), 11.0), Some(Chord { key: KeyCode::A, modifier: Modifier::Shift }));
        let mut w = Waiting::default();
        w.step(Some(shift), 10.0);
        assert_eq!(w.step(Some(ctrl), 10.5), None);
        assert_eq!(w.step(Some(p(KeyCode::A)), 11.0), None, "nothing is read after a second modifier");
        assert_eq!(w.step(None, 11.9), None);
        assert_eq!(w.step(None, 12.0), Some(shift));
        assert_eq!(Waiting::default().step(Some(p(KeyCode::A)), 0.0), Some(p(KeyCode::A)));
        assert_eq!((chord_label(shift).as_str(), chord_from(&chord_name(shift))), ("LeftShift", Some(shift)));
        assert_eq!(chord_from(&chord_name(ctrl)), Some(ctrl));
        assert!(alone(shift) && !alone(p(KeyCode::A)));
    }

    #[test]
    fn chords_read_back_and_old_single_keys_still_load() {
        let c = Chord { key: KeyCode::Key1, modifier: Modifier::Ctrl };
        assert_eq!(chord_name(c), "Ctrl+1");
        assert_eq!(chord_label(c), "Ctrl + 1");
        assert_eq!(chord_label(Chord { key: KeyCode::Tab, modifier: Modifier::Shift }), "Shift + Tab");
        assert_eq!(chord_from("Ctrl+1"), Some(c));
        assert_eq!(chord_from("Alt+Page Down"), Some(Chord { key: KeyCode::PageDown, modifier: Modifier::Alt }));
        assert_eq!(chord_from("Ctrl+"), None);
        assert_eq!(chord_from("Ctrl+Nope"), None);
        // Settings saved before chords: plain key names, and "" for the chord defaults then unbound.
        let b = Keybinds::load(&json!({"hotkeys": {"tower:DartMonkey": "Num 1", "send:Red": "", "reverse_targeting": ""}}));
        assert_eq!(b.keys.get("tower:DartMonkey"), Some(&p(KeyCode::Kp1)));
        assert_eq!(b.keys.get("send:Red"), None);
        // An action the settings don't mention gets its chord default.
        assert_eq!(b.keys.get("send:Blue"), Some(&Chord { key: KeyCode::Key2, modifier: Modifier::Ctrl }));
        // HotkeysData.Default: Ctrl+1 sends a Red Bloon, plain 1 is Activated Ability 1.
        let d = Keybinds::defaults();
        assert_eq!(d.keys.get("ability1"), Some(&p(KeyCode::Key1)));
        assert_eq!(d.keys.get("power:RoadSpikes"), Some(&Chord { key: KeyCode::Key1, modifier: Modifier::Shift }));
        assert_eq!(d.keys.get("power:CashDrop"), Some(&Chord { key: KeyCode::RightBracket, modifier: Modifier::Shift }));
        assert_eq!(d.keys.get("power:TechBotPrime"), None);
        assert_eq!(d.keys.get("copy"), Some(&Chord { key: KeyCode::C, modifier: Modifier::Ctrl }));
        assert_eq!(d.keys.get("send:Bad"), Some(&Chord { key: KeyCode::Backslash, modifier: Modifier::Ctrl }));
    }

    #[test]
    fn key_names_are_unique_and_read_back() {
        for (i, (code, name)) in KEYS.iter().enumerate() {
            assert!(KEYS[..i].iter().all(|(c, n)| c != code && n != name), "{name} listed twice");
            assert_eq!(key_from(name), Some(*code));
            assert_eq!(key_name(*code), *name);
        }
        assert_eq!(key_name(KeyCode::F12), "?");
        assert_eq!(key_from("?"), None);
    }

    #[test]
    fn the_defaults_give_no_key_to_two_actions() {
        let b = Keybinds::defaults();
        let mut seen: HashMap<Chord, &str> = HashMap::new();
        for (action, key) in &b.keys {
            assert!(KEYS.iter().any(|(c, _)| *c == key.key), "{action}'s default {key:?} can't be saved");
            assert_eq!(chord_from(&chord_name(*key)), Some(*key));
            if let Some(other) = seen.insert(*key, action) { panic!("{action} and {other} share {key:?}"); }
        }
    }

    #[test]
    fn saved_hotkeys_read_back_as_they_were() {
        let mut b = Keybinds::defaults();
        b.set("tower:DartMonkey", p(KeyCode::Kp1));
        b.keys.remove("hero");
        let saved = json!({"hotkeys": b.to_json()});
        let read = Keybinds::load(&saved);
        assert_eq!(read.keys, b.keys);
        // Every action is written, unbound ones as "".
        assert_eq!(saved["hotkeys"]["hero"], "");
        assert_eq!(saved["hotkeys"]["tower:DartMonkey"], "Num 1");
        assert_eq!(saved["hotkeys"]["send:Red"], "Ctrl+1");
        assert_eq!(saved["hotkeys"]["reverse_targeting"], "Ctrl+Tab");
    }

    #[test]
    fn unreadable_entries_keep_the_default() {
        let b = Keybinds::load(&json!({"hotkeys": {"tower:DartMonkey": "NotAKey", "hero": 5, "tower:BoomerangMonkey": ""}}));
        assert_eq!(b.keys.get("tower:DartMonkey"), Some(&p(KeyCode::Q)));
        assert_eq!(b.keys.get("hero"), Some(&p(KeyCode::U)));
        assert_eq!(b.keys.get("tower:BoomerangMonkey"), None);
        // No hotkeys at all, or not an object: the defaults.
        assert_eq!(Keybinds::load(&json!({})).keys, Keybinds::defaults().keys);
        assert_eq!(Keybinds::load(&json!({"hotkeys": []})).keys, Keybinds::defaults().keys);
    }

    #[test]
    fn a_new_actions_default_gives_way_to_a_key_the_player_chose() {
        // Settings saved before the hero row existed, with U given to the Dart Monkey.
        let mut saved = Keybinds::defaults().to_json();
        saved.as_object_mut().unwrap().remove("hero");
        saved["tower:DartMonkey"] = json!("U");
        let b = Keybinds::load(&json!({"hotkeys": saved}));
        assert_eq!(b.keys.get("tower:DartMonkey"), Some(&p(KeyCode::U)));
        assert_eq!(b.keys.get("hero"), None, "U would fire both");
        // A saved action keeps its key, even one another saved action also has.
        let b = Keybinds::load(&json!({"hotkeys": {"tower:DartMonkey": "W", "tower:BoomerangMonkey": "W"}}));
        assert_eq!((b.keys.get("tower:DartMonkey"), b.keys.get("tower:BoomerangMonkey")), (Some(&p(KeyCode::W)), Some(&p(KeyCode::W))));
    }

    #[test]
    fn setting_a_key_another_action_has_takes_it_from_that_one() {
        let mut b = Keybinds::defaults();
        b.set("tower:DartMonkey", p(KeyCode::W));
        assert_eq!(b.keys.get("tower:DartMonkey"), Some(&p(KeyCode::W)));
        assert_eq!(b.keys.get("tower:BoomerangMonkey"), None);
        // From unbound too.
        b.keys.remove("hero");
        b.set("hero", p(KeyCode::W));
        assert_eq!(b.keys.get("hero"), Some(&p(KeyCode::W)));
        assert_eq!(b.keys.get("tower:DartMonkey"), None);
        // Setting the key an action already has changes nothing.
        let before = b.keys.clone();
        b.set("hero", p(KeyCode::W));
        assert_eq!(b.keys, before);
    }
}
