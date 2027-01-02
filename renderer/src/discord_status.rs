//! What the Discord status says (ours; DEVIATIONS.md): one table from screen to text, and the
//! match's lines. Never anyone's name or a file path; a room's code only as Discord's invite to an
//! open lobby, never in the text.
//! The connection to Discord is discord_ipc.rs. Windows, macOS and Linux (compiled out on iOS).

use crate::discord_ipc::{Activity, Config, Invite, Presence};
use crate::frontend::{MenuPage, Screen};
use std::path::Path;

/// RustTD6's application id on Discord's developer site. Empty: nothing is ever sent.
pub const APP_ID: &str = "1587898607657287802";

/// A map, mode or mod name longer than this is left out ("Custom map").
const NAME_MAX: usize = 32;

/// The game's side of the status: looks at what is going on once a second and hands it to the
/// connection's thread.
pub struct Status {
    presence: Option<Presence>,
    looked: Option<std::time::Instant>,
    names: Option<(String, MatchNames)>,
}

impl Status {
    /// `allowed`: false under a test, a recording or a benchmark, which never touch Discord.
    pub fn new(allowed: bool) -> Self {
        let presence = allowed.then(|| Presence::start(Config::new(APP_ID))).flatten();
        Self { presence, looked: None, names: None }
    }

    /// Whether to hand over a new activity this frame. The setting turned off takes the status
    /// away here, at once.
    pub fn due(&mut self, on: bool) -> bool {
        let Some(presence) = &self.presence else { return false };
        if !on {
            presence.set(None);
            self.looked = None;
            return false;
        }
        if self.looked.is_some_and(|t| t.elapsed().as_secs_f32() < 1.0) {
            return false;
        }
        self.looked = Some(std::time::Instant::now());
        true
    }

    pub fn set(&self, activity: Activity) {
        if let Some(presence) = &self.presence {
            presence.set(Some(activity));
        }
    }

    /// The room link of an invite the player took in Discord, once.
    pub fn joined(&self) -> Option<String> {
        self.presence.as_ref()?.joined().map(|code| format!("{}{code}", crate::links::PREFIX)).filter(|link| crate::links::join_code(link).is_some())
    }

    /// The match's names, worked out when a match on another map is first seen.
    pub fn names(&mut self, map_key: &str, make: impl FnOnce() -> MatchNames) -> MatchNames {
        if self.names.as_ref().is_none_or(|(key, _)| key != map_key) {
            self.names = Some((map_key.to_owned(), make()));
        }
        self.names.as_ref().map(|(_, names)| names.clone()).unwrap_or_default()
    }

    /// Out of the match: the next one's names are worked out again.
    pub fn left_match(&mut self) {
        self.names = None;
    }
}

/// Where the player is outside a match.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place {
    Startup,
    Screen(Screen),
    ChallengeEditor,
    ModEditor,
}

/// The one table from screen to text. BTD6's own wording where its status has one
/// (RichPresenceText, VERIFIED-DECOMP @0x1813b0950: "Browsing {0}" with Menus, Heroes, Monkeys,
/// Store, Trophy Store, Knowledge, Powers, Maps; "Creating {0}" @0x1813b0cb0; "Private Co-op
/// Lobby" @0x1813b0af0, without the public lobby's code), and the rest in the same style.
/// `mods_entry`: how the Mods page was opened.
pub fn place_text(place: Place, mods_entry: u8) -> &'static str {
    use MenuPage as P;
    use Screen as S;
    match place {
        Place::Startup => "Starting the game",
        Place::ChallengeEditor => "Creating Challenge",
        Place::ModEditor => "Creating Mod",
        Place::Screen(screen) => match screen {
            S::Main => "Browsing Menus",
            S::Loading => "Loading a map",
            S::Maps => "Browsing Maps",
            S::Difficulty | S::Modes => "Choosing a mode",
            S::Heroes => "Browsing Heroes",
            S::Monkeys | S::Upgrades => "Browsing Monkeys",
            S::Settings | S::Advanced | S::Hotkeys | S::Extras | S::Language => "Browsing Settings",
            S::Menu(page) => match page {
                P::CoopLobby => "Private Co-op Lobby",
                P::Social => "Browsing Co-op",
                P::QuickMatch => "Looking for a co-op match",
                P::JoinMatch => "Joining a co-op match",
                P::BossEvent | P::BossPlay | P::BossRules | P::BossEliteRules => "Browsing Bosses",
                P::Profile => "Browsing Profile",
                P::Knowledge | P::KnowledgeTree => "Browsing Knowledge",
                P::Powers => "Browsing Powers",
                P::Store => "Browsing Store",
                P::TrophyStore => "Browsing Trophy Store",
                P::Jukebox => "Browsing Jukebox",
                P::Mailbox => "Browsing Menus",
                P::Mods => match mods_entry {
                    1 => "Browsing Custom Content",
                    2 => "Browsing Creator Hub",
                    _ => "Browsing Mods",
                },
            },
        },
    }
}

fn players(n: usize) -> String {
    format!("{n} player{}", if n == 1 { "" } else { "s" })
}

/// Outside a match. `room`: the players in this player's co-op room; `code`: that room's code.
/// While the room has a free place, friends can be invited to it from Discord.
pub fn outside(place: Place, mods_entry: u8, room: Option<usize>, code: Option<&str>) -> Activity {
    let details = place_text(place, mods_entry).to_owned();
    let state = match room {
        Some(n) if place == Place::Screen(Screen::Menu(MenuPage::CoopLobby)) => players(n),
        Some(n) => format!("Co-op lobby, {}", players(n)),
        None => String::new(),
    };
    let max = rrbtd6_coop::MAX_PLAYERS;
    let invite = room.zip(code).filter(|(n, _)| (1..max).contains(n)).map(|(players, code)| Invite { code: code.to_owned(), players, max });
    Activity { timer: details.clone(), details, state, invite }
}

/// What a match keeps from its start: read from disk once, not every second.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct MatchNames {
    /// The map's name; None: just "a custom map".
    pub map: Option<String>,
    pub mods: Option<String>,
}

fn short(name: &str) -> Option<String> {
    let name = name.trim();
    (!name.is_empty() && name.chars().count() <= NAME_MAX && !name.chars().any(|c| c.is_control() || c == '/' || c == '\\')).then(|| name.to_owned())
}

/// The names for a match on `map_key` with `mods` on. A custom map's or a mod's name is shown only
/// when it came from the public browser (a map's NK code, a RustTD6 catalogue mod) and is short.
/// `english`: the game's English texts; `map_id`: the game's own id of the map, which its texts go
/// by ("Tutorial" is Monkey Meadow; the key is its folder, "tutorial").
pub fn match_names(root: &Path, english: &std::collections::HashMap<String, String>, map_key: &str, map_id: Option<&str>, mods: &[String]) -> MatchNames {
    let catalogue: Vec<String> = if mods.is_empty() {
        Vec::new()
    } else {
        crate::mod_catalog::from_catalog(&crate::modding::directory(root)).into_iter().map(|(id, _)| id).collect()
    };
    let mod_maps = crate::mod_maps::catalog(root);
    let map = if let Some(code) = crate::custom_maps::code_of(map_key) {
        std::fs::read(crate::custom_maps::folder(root).join(format!("{code}.json"))).ok()
            .and_then(|b| crate::custom_maps::parse_document(&b).ok())
            .and_then(|d| d["name"].as_str().or_else(|| d["customMapModel"]["name"].as_str()).and_then(short))
    } else if let Some(map) = mod_maps.get(map_key) {
        let public = catalogue.iter().any(|id| map_key.starts_with(&format!("{id}-")));
        short(&map.name).filter(|_| public)
    } else {
        let id = map_id.unwrap_or(map_key);
        Some(english.get(id).cloned().unwrap_or_else(|| crate::spaced(id)))
    };
    let mods = match mods {
        [] => None,
        [one] if catalogue.contains(one) => crate::modding::Catalog::scan(&crate::modding::directory(root)).entries.into_iter()
            .filter_map(|e| e.manifest.ok())
            .find(|m| &m.id == one)
            .and_then(|m| short(&m.name))
            .map(|n| format!("Mod: {n}"))
            .or_else(|| Some("Modded".into())),
        _ => Some("Modded".into()),
    };
    MatchNames { map, mods }
}

/// game.json's mode name in a word or two (frontend::MODE_BUTTONS): the difficulty for a standard
/// game, else just the mode, as each is played on one difficulty only.
pub fn mode_words(mode_name: &str) -> &'static str {
    match mode_name {
        "Easy" => "Easy",
        "Medium" => "Medium",
        "Hard" => "Hard",
        "Easy PrimaryOnly" => "Primary Only",
        "Easy Deflation" => "Deflation",
        "Easy Sandbox" | "Medium Sandbox" | "Hard Sandbox" => "Sandbox",
        "Medium MilitaryOnly" => "Military Only",
        "Medium Apopalypse" => "Apopalypse",
        "Medium Reverse" => "Reverse",
        "Hard MagicOnly" => "Magic Monkeys Only",
        "Hard DoubleMoabHealth" => "Double HP MOABs",
        "Hard HalfCash" => "Half Cash",
        "Hard AlternateBloonsRounds" => "Alternate Bloons Rounds",
        "Impoppable" => "Impoppable",
        "CHIMPS" => "CHIMPS",
        _ => "Custom mode",
    }
}

/// Whether this run is a player's own. Test, replay and screenshot runs are steered by RRBTD6_
/// variables and must never show on the Discord of the person at this computer; a normal start
/// has at most the launcher's log folder.
pub fn players_run(vars: impl IntoIterator<Item = std::ffi::OsString>) -> bool {
    !vars.into_iter().any(|v| {
        let v = v.to_string_lossy().to_ascii_uppercase();
        v.starts_with("RRBTD6_") && v != "RRBTD6_LOG_DIR"
    })
}

/// A match's live part.
pub struct Playing<'a> {
    pub map_key: &'a str,
    pub mode_name: &'a str,
    pub round: usize,
    /// The players in a co-op match; None: single player.
    pub coop: Option<usize>,
    /// "Custom rules" or "Challenge".
    pub rules: Option<&'static str>,
    pub boss: Option<(&'a str, bool)>,
}

/// A match (the owner's wording): "Easy on Monkey Meadow • Round 9", and under it the co-op
/// players and the mods, when there are any.
pub fn playing(names: &MatchNames, m: &Playing) -> Activity {
    let what = match (m.boss, m.rules) {
        (Some((family, elite)), _) => format!("{}{}", if elite { "Elite " } else { "" }, crate::spaced(family)),
        (None, Some(rules)) => rules.to_owned(),
        (None, None) => mode_words(m.mode_name).to_owned(),
    };
    let map = names.map.as_deref().unwrap_or("a custom map");
    let mut under: Vec<String> = m.coop.map(|n| format!("Co-op, {}", players(n))).into_iter().collect();
    under.extend(names.mods.clone());
    Activity { details: format!("{what} on {map} \u{2022} Round {}", m.round), state: under.join(" \u{2022} "), timer: format!("match {} {}", m.map_key, m.mode_name), invite: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_match_says_mode_map_round_and_players() {
        let names = MatchNames { map: Some("Monkey Meadow".into()), mods: None };
        let m = Playing { map_key: "tutorial", mode_name: "Easy", round: 9, coop: None, rules: None, boss: None };
        let a = playing(&names, &m);
        assert_eq!((a.details.as_str(), a.state.as_str()), ("Easy on Monkey Meadow \u{2022} Round 9", ""));
        let a = playing(&names, &Playing { mode_name: "Medium Reverse", coop: Some(3), ..m });
        assert_eq!((a.details.as_str(), a.state.as_str()), ("Reverse on Monkey Meadow \u{2022} Round 9", "Co-op, 3 players"));
        let a = playing(&MatchNames { map: None, mods: Some("Modded".into()) }, &Playing { coop: Some(1), boss: Some(("Bloonarius", true)), ..m });
        assert_eq!((a.details.as_str(), a.state.as_str()), ("Elite Bloonarius on a custom map \u{2022} Round 9", "Co-op, 1 player \u{2022} Modded"));
        assert_eq!(playing(&names, &Playing { rules: Some("Challenge"), ..m }).details, "Challenge on Monkey Meadow \u{2022} Round 9");
    }

    #[test]
    fn a_map_is_named_by_its_id_not_its_folder() {
        let root = std::env::temp_dir().join("rrbtd6-discord-no-such-root").join("data");
        let english = [("Tutorial".to_owned(), "Monkey Meadow".to_owned()), ("#ouch".to_owned(), "#ouch".to_owned())].into();
        assert_eq!(match_names(&root, &english, "tutorial", Some("Tutorial"), &[]).map.as_deref(), Some("Monkey Meadow"));
        assert_eq!(match_names(&root, &english, "-ouch", Some("#ouch"), &[]).map.as_deref(), Some("#ouch"));
    }

    #[test]
    fn every_mode_button_has_words() {
        for (_, name) in crate::frontend::MODE_BUTTONS.iter().flat_map(|d| d.iter()) {
            assert_ne!(mode_words(name), "Custom mode", "{name}");
        }
    }

    #[test]
    fn long_names_and_paths_are_left_out() {
        assert_eq!(short("A short one"), Some("A short one".into()));
        assert_eq!(short(&"x".repeat(33)), None);
        assert_eq!(short(r"C:\Users\someone\map"), None);
        let root = std::env::temp_dir().join("rrbtd6-discord-no-such-root").join("data");
        let names = match_names(&root, &Default::default(), "custommap-zzzzzzz", None, &["my-own-mod".into()]);
        assert_eq!(names, MatchNames { map: None, mods: Some("Modded".into()) });
    }

    #[test]
    fn test_runs_stay_off_discord() {
        let run = |v: &[&str]| players_run(v.iter().map(|v| (*v).into()));
        assert!(run(&["PATH", "RRBTD6_LOG_DIR"]));
        for v in ["RRBTD6_AUTOTEST", "RRBTD6_MENU", "RRBTD6_MAP", "RRBTD6_PLAY_REC", "RRBTD6_COOP_MODS"] {
            assert!(!run(&["PATH", "RRBTD6_LOG_DIR", v]), "{v}");
        }
    }

    #[test]
    fn a_lobby_says_how_many_and_never_the_code() {
        let lobby = outside(Place::Screen(Screen::Menu(MenuPage::CoopLobby)), 0, Some(2), Some("K7QPM3XD"));
        assert_eq!((lobby.details.as_str(), lobby.state.as_str()), ("Private Co-op Lobby", "2 players"));
        assert_eq!(lobby.invite, Some(Invite { code: "K7QPM3XD".into(), players: 2, max: 4 }));
        assert_eq!(outside(Place::Screen(Screen::Maps), 0, Some(4), Some("K7QPM3XD")).invite, None, "a full room");
        let maps = outside(Place::Screen(Screen::Maps), 0, Some(1), None);
        assert_eq!((maps.details.as_str(), maps.state.as_str()), ("Browsing Maps", "Co-op lobby, 1 player"));
        assert_eq!(outside(Place::Screen(Screen::Menu(MenuPage::Mods)), 0, None, None).details, "Browsing Mods");
    }
}
