//! Co-op emotes: which ones a player can send, in what order, and what is shown of the ones that arrive (EmotesManager, EmotePlayerUi).
//!
//! VERIFIED-DECOMP 58.2: EmotesManager.<Initialise>d__15 @0x180e5c4c0: every emote of GameData.emoteData that is a standardEmote or belongs
//! to a bought and enabled Trophy Store item (GetAllPurchasedEmotes(true)), OrderByDescending(textEmote).ThenByDescending(!standardEmote):
//! the words first, among them the bought ones first. OnPlayerJoin @0x180e4d2e0: the face of the joined player's hero ("hero:skin",
//! once each) after them. EmotePlayerUi.<ShowEmote>d__11 @0x180e5e070: one at a time per player, the next waits for
//! displayDuration (WaitTimer); a muted player's are dropped as they arrive and those waiting go too (ForceClearEmotesQueue, also
//! when a player is gone), the one showing stays. EmoteClicked @0x180e4cc60: no wait between two, and the panel closes.

use std::collections::VecDeque;

/// An emote (game/emotes.json).
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct EmoteDef {
    pub id: String,
    /// The Trophy Store items that give it (`item`: files from before the standard ones).
    items: Vec<String>,
    item: String,
    standard: bool,
    words: bool,
    pub duration: f32,
    /// A full-screen one's effect (in the world, not on the canvas).
    pub effect: Option<String>,
    /// The clip it plays as it starts.
    pub sound: Option<String>,
    /// EmoteHeroData: sent as "hero:skin", with that hero's face.
    hero: bool,
}

/// What a player can send: emote ids, then the heroes' ("hero:skin") of `heroes`, the players' (hero, skin) as they joined.
pub fn sendable(all: &[EmoteDef], enabled: &[String], heroes: &[(String, String)]) -> Vec<String> {
    let mut list: Vec<&EmoteDef> = all.iter().filter(|e| !e.hero && (e.standard || enabled.iter().any(|i| *i == e.item || e.items.contains(i)))).collect();
    list.sort_by_key(|e| (!e.words, e.standard));
    let mut out: Vec<String> = list.into_iter().map(|e| e.id.clone()).collect();
    if all.iter().any(|e| e.hero) {
        for (hero, skin) in heroes.iter().filter(|h| !h.0.is_empty()) {
            let id = format!("{hero}:{}", if skin.is_empty() { hero } else { skin });
            if !out.contains(&id) {
                out.push(id);
            }
        }
    }
    out
}

/// The emote `id` names, and for a hero's face the hero and skin.
pub fn find<'a, 'b>(all: &'a [EmoteDef], id: &'b str) -> Option<(&'a EmoteDef, Option<(&'b str, &'b str)>)> {
    if let Some(e) = all.iter().find(|e| e.id == id) {
        return Some((e, None));
    }
    Some((all.iter().find(|e| e.hero)?, Some(id.split_once(':')?)))
}

/// Where the players' emotes show in Free For All, from the middle of the map (canvas units): FreeForAllEmotePositions, a GridLayoutGroup two
/// wide (cells 150, 800 and 600 apart, centred) with a cell for each player in the match.
pub fn free_for_all(players: &[u8]) -> Vec<(u8, [f32; 2])> {
    let (cols, rows) = (players.len().clamp(1, 2), players.len().div_ceil(2));
    players.iter().enumerate().map(|(i, &p)| {
        let at = |k: usize, n: usize, step: f32| (k as f32 - (n - 1) as f32 / 2.0) * step;
        (p, [at(i % 2, cols, 950.0), -at(i / 2, rows, 750.0)])
    }).collect()
}

/// One player's spot.
#[derive(Default)]
pub struct Spot {
    pub showing: Option<(String, f64)>,
    waiting: VecDeque<String>,
}

impl Spot {
    pub fn arrive(&mut self, id: &str, muted: bool) {
        if !muted {
            self.waiting.push_back(id.to_owned());
        }
    }
    /// The emote that starts now, if one does.
    pub fn step(&mut self, all: &[EmoteDef], cleared: bool, now: f64) -> Option<String> {
        if cleared {
            self.waiting.clear();
        }
        if self.showing.as_ref().is_some_and(|(id, at)| find(all, id).is_none_or(|(e, _)| now - at >= e.duration as f64)) {
            self.showing = None;
        }
        if self.showing.is_some() {
            return None;
        }
        while let Some(id) = self.waiting.pop_front() {
            if find(all, &id).is_some() {
                self.showing = Some((id.clone(), now));
                return Some(id);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<EmoteDef> {
        serde_json::from_value(serde_json::json!([
            {"id": "Hi", "standard": true, "words": true, "duration": 2.0},
            {"id": "Thumb", "standard": true, "duration": 2.0},
            {"id": "Why", "items": ["ItemWhy"], "words": true, "duration": 2.0},
            {"id": "Siren", "items": ["ItemSiren", "Other"], "duration": 2.0, "sound": "S"},
            {"id": "Hero", "standard": true, "hero": true, "duration": 2.0}
        ]))
        .unwrap()
    }

    #[test]
    fn everyone_has_the_standard_ones_and_words_and_bought_ones_come_first() {
        let on = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(sendable(&all(), &[], &[]), on(&["Hi", "Thumb"]));
        assert_eq!(sendable(&all(), &on(&["APet"]), &[]), on(&["Hi", "Thumb"]), "another item doesn't empty the list");
        let heroes = [("Quincy".into(), String::new()), ("Psi".into(), "Psimbals".into()), ("Quincy".into(), String::new()), (String::new(), String::new())];
        assert_eq!(sendable(&all(), &on(&["Other", "ItemWhy"]), &heroes), on(&["Why", "Hi", "Siren", "Thumb", "Quincy:Quincy", "Psi:Psimbals"]));
    }

    #[test]
    fn free_for_all_players_share_a_grid() {
        assert_eq!(free_for_all(&[0, 1, 2, 3]), [(0, [-475.0, 375.0]), (1, [475.0, 375.0]), (2, [-475.0, -375.0]), (3, [475.0, -375.0])]);
        assert_eq!(free_for_all(&[0, 2]), [(0, [-475.0, 0.0]), (2, [475.0, 0.0])]);
        assert_eq!(free_for_all(&[1]), [(1, [0.0, 0.0])]);
    }

    #[test]
    fn one_at_a_time_and_a_muted_players_waiting_ones_go() {
        let (all, mut s) = (all(), Spot::default());
        for id in ["Hi", "Nothing", "Quincy:Quincy", "Thumb"] {
            s.arrive(id, false);
        }
        assert_eq!(s.step(&all, false, 0.0).as_deref(), Some("Hi"));
        assert_eq!(s.step(&all, false, 1.9), None);
        assert_eq!(s.step(&all, false, 2.0).as_deref(), Some("Quincy:Quincy"), "an unknown one is passed over");
        s.arrive("Hi", true);
        assert_eq!(s.step(&all, true, 3.0), None);
        assert!(s.showing.is_some(), "the one showing stays");
        assert_eq!(s.step(&all, false, 4.0), None);
        assert!(s.showing.is_none());
        assert_eq!(find(&all, "Psi:Psimbals").and_then(|f| f.1), Some(("Psi", "Psimbals")));
    }
}
