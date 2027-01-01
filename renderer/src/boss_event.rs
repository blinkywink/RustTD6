//! Starting a boss event's game (BossEventScreenPlayPanel.StartNewSinglePlayerGame VERIFIED-DECOMP
//! @0x1809be890): InGameData.SetupBoss with the event's boss type, the elite flag, the default spawn
//! rounds (a static list; the event gives none) and the event's DailyChallengeModel for that
//! difficulty (BossDataModel normalDcm / eliteDcm), then UI.LoadGame. Here the DailyChallengeModel
//! becomes the challenge rules a solo game plays with (community_index::plan) and the boss
//! settings become `Game::boss_game` at load.

use crate::community_index::{self, Planned};
use serde_json::{json, Value};

/// BossBloonManager's default spawn rounds (indices: rounds 40, 60, 80, 100 and 120).
pub const SPAWN_ROUNDS: [i32; 5] = [39, 59, 79, 99, 119];

/// The boss families (bosses.json ids are `<Family>[Elite]<tier>`).
pub const FAMILIES: [&str; 7] = ["Bloonarius", "Vortex", "Dreadbloon", "Phayze", "Blastapopoulos", "Lych", "Diamondback"];

/// Assets.Scripts.Data.Boss.BossType by value (tools/assets/export_boss_ui.py).
pub const BOSS_TYPES: [&str; 7] = ["Bloonarius", "Lych", "Vortex", "Dreadbloon", "Phayze", "Blastapopoulos", "Diamondback"];

/// The boss families this install's data has, by BossType (the Boss Challenge's list and the home
/// Bosses button's picture).
pub fn available(root: &std::path::Path) -> Vec<&'static str> {
    let have = Have::read(root);
    BOSS_TYPES.iter().copied().filter(|f| have.families.iter().any(|h| h == f)).collect()
}

/// The match rules' boss (rrbtd6_coop::Challenge::boss: the custom match panel, a boss room), as
/// the game's boss state; None for a boss family RustTD6 doesn't have.
pub fn from_rules(root: &std::path::Path, rules: &rrbtd6_coop::Challenge) -> Option<crate::game::BossGame> {
    let b = rules.boss.as_ref()?;
    let family = family(&b.family)?;
    Have::read(root).families.iter().any(|f| f == family).then(|| set_up(root, &rrbtd6_coop::ChallengeBoss { family: family.to_owned(), ..b.clone() }))
}

/// A BossData sprite of this boss family (ui/runtime/boss_ui.json from tools/assets/export_boss_ui.py,
/// GameData.bosses BossList by BossType): field is a BossData field name ("normalPortrait", ...).
pub fn sprite(root: &std::path::Path, boss_type: &str, field: &str) -> Option<String> {
    static UI: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    let ui = UI.get_or_init(|| std::fs::read_to_string(root.join("ui/runtime/boss_ui.json")).ok()
        .and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default());
    ui[family(boss_type)?][field].as_str().map(String::from)
}

/// A boss game to start: its challenge rules and the boss settings.
#[derive(Debug, Clone)]
pub struct BossStart {
    pub planned: Planned,
    pub family: String,
    pub elite: bool,
    pub spawn_rounds: Vec<i32>,
    /// A Boss Challenge (not an event's game), its Battle Mode and what that is played for.
    pub challenge: bool,
    pub ranked: bool,
    pub scoring: u8,
}

impl BossStart {
    /// The match rules' boss.
    pub fn boss(&self) -> rrbtd6_coop::ChallengeBoss {
        rrbtd6_coop::ChallengeBoss { family: self.family.clone(), elite: self.elite, rounds: self.spawn_rounds.clone(), challenge: self.challenge, ranked: self.ranked, scoring: self.scoring }
    }

    /// InGameData.SetupBossChallenge: Battle Mode plays without Powers, Double Cash and Fast Track.
    pub fn boss_challenge(mut self, ranked: bool, scoring: u8) -> Self {
        (self.challenge, self.ranked, self.scoring) = (true, ranked, scoring);
        if ranked {
            let c = &mut self.planned.challenge;
            (c.disable_powers, c.disable_double_cash, c.disable_fast_track) = (true, true, true);
        }
        self
    }
}

/// The boss state of a match with this boss.
pub fn set_up(root: &std::path::Path, b: &rrbtd6_coop::ChallengeBoss) -> crate::game::BossGame {
    crate::game::BossGame { challenge: b.challenge, ranked: b.challenge && b.ranked, scoring: b.scoring, ..boss_game(root, &b.family, b.elite, b.rounds.clone()) }
}

/// The family of an event's `bossType` ("bloonarius" -> "Bloonarius").
pub fn family(boss_type: &str) -> Option<&'static str> {
    FAMILIES.iter().copied().find(|f| f.eq_ignore_ascii_case(boss_type.trim()))
}

/// A native DailyChallengeModel (startRules nested, bloonModifiers / towers by their own names) as
/// the Open Data document community_index::plan reads.
pub fn open_data(dcm: &Value) -> Value {
    let rules = &dcm["startRules"];
    let mut out = json!({
        "map": dcm["map"], "mode": dcm["mode"], "difficulty": dcm["difficulty"],
        "startingCash": rules["cash"], "lives": rules["lives"], "maxLives": rules["maxLives"],
        "startRound": rules["round"], "endRound": rules["endRound"],
        "maxTowers": dcm["maxTowers"], "maxParagons": dcm["maxParagons"],
        "_bloonModifiers": dcm["bloonModifiers"], "_towers": dcm["towers"],
        "abilityCooldownReductionMultiplier": dcm["abilityCooldownReductionMultiplier"],
        "removeableCostMultiplier": dcm["removeableCostMultiplier"],
        "disableMK": dcm["disableMK"], "disableSelling": dcm["disableSelling"], "disablePowers": dcm["disablePowers"],
        "disableInstas": dcm["disableInstas"], "disableDoubleCash": dcm["disableDoubleCash"], "disableFastTrack": dcm["disableFastTrack"],
        "seed": dcm["seed"],
        "noContinues": dcm["noContinues"], "leastCashUsed": dcm["leastCashUsed"], "leastTiersUsed": dcm["leastTiersUsed"],
        "roundSets": dcm["roundSets"],
    });
    if let Some(o) = out.as_object_mut() {
        o.retain(|_, v| !v.is_null());
    }
    out
}

/// What this install's data has for boss games: the boss families in game/bosses.json and the
/// MergeableRoundSets in game.json (merge_round_sets; data older than game_data 87 has none).
#[derive(Debug, Clone, Default)]
pub struct Have {
    pub families: Vec<String>,
    pub round_sets: Vec<String>,
}

impl Have {
    pub fn read(root: &std::path::Path) -> Self {
        let mut families: Vec<String> = crate::boss_logic::load(root).into_keys()
            .map(|id| id.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches("Elite").to_owned()).collect();
        families.sort();
        families.dedup();
        // (Only game.json's merge_round_sets object is parsed, not the whole file.)
        let round_sets = std::fs::read(root.join("game/game.json")).ok().and_then(|b| {
            let key = b"\"merge_round_sets\"";
            let at = b.windows(key.len()).position(|w| w == key)? + key.len();
            let open = at + b[at..].iter().position(|&c| c == b'{')?;
            let mut de = serde_json::Deserializer::from_slice(&b[open..]);
            let sets: std::collections::HashMap<String, serde::de::IgnoredAny> = serde::Deserialize::deserialize(&mut de).ok()?;
            Some(sets.into_keys().collect())
        }).unwrap_or_default();
        Have { families, round_sets }
    }
}

/// The game a boss event's body (nativeEventData body: bossType, normalDcm, eliteDcm) starts, at
/// its normal or elite difficulty. `maps`: the map ids RustTD6 has.
pub fn plan(body: &Value, elite: bool, maps: &[String], have: &Have) -> Result<BossStart, String> {
    let boss_type = body["bossType"].as_str().unwrap_or("");
    // (A boss whose tiers the data lacks, Diamondback before bloon_models 20: not available yet,
    // rather than a game with no boss.)
    let family = family(boss_type).filter(|f| have.families.iter().any(|h| h == f))
        .ok_or_else(|| crate::lang::ours("This boss isn't available in RustTD6 yet."))?;
    let dcm = &body[if elite { "eliteDcm" } else { "normalDcm" }];
    if !dcm.is_object() {
        return Err(crate::lang::ours("This boss event has no rules for that difficulty."));
    }
    // (Its round sets are MergeableRoundSets; data from before them would play the default rounds.)
    let sets = dcm["roundSets"].as_array().into_iter().flatten().filter_map(Value::as_str);
    if sets.into_iter().any(|n| !have.round_sets.iter().any(|h| h == n)) {
        return Err(crate::lang::ours("This boss event needs newer game data: run setup again."));
    }
    let planned = community_index::plan(&open_data(dcm), maps)?;
    Ok(BossStart { planned, family: family.to_owned(), elite, spawn_rounds: SPAWN_ROUNDS.to_vec(), challenge: false, ranked: false, scoring: 0 })
}

/// A Boss Challenge as a boss event body (plan reads it): BossEventScreen.GenerateChallengeDCM
/// (VERIFIED-DECOMP @0x180d1dcc0): a DailyChallengeModel with its defaults (SetDefaults: every
/// tower, Medium Standard), challenge type 13 (BossChallenge), 650 cash, the chosen map, end round
/// 140, 200 lives (100 for Elite) and the boss type's lower-case name as its only round set.
pub fn challenge_body(boss_type: &str, map: &str) -> Value {
    let dcm = |lives: i64| json!({"map": map, "difficulty": "Medium", "mode": "Standard", "challengeType": 13,
        "startRules": {"cash": 650, "lives": lives, "endRound": 140}, "roundSets": [boss_type.to_lowercase()]});
    json!({"bossType": boss_type, "normalDcm": dcm(200), "eliteDcm": dcm(100)})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boss_challenge_is_the_games_generated_rules() {
        let maps = vec!["MonkeyMeadow".to_owned()];
        let have = Have { families: vec!["Vortex".into()], round_sets: vec!["vortex".into()] };
        let normal = plan(&challenge_body("Vortex", "MonkeyMeadow"), false, &maps, &have).unwrap();
        assert_eq!(normal.family, "Vortex");
        let c = &normal.planned.challenge;
        assert_eq!((c.cash, c.lives, c.end_round), (650, 200, 140));
        assert_eq!(c.round_sets, ["vortex"]);
        let elite = plan(&challenge_body("Vortex", "MonkeyMeadow"), true, &maps, &have).unwrap();
        assert_eq!(elite.planned.challenge.lives, 100);
        // Battle Mode: no Powers, Double Cash or Fast Track; without it the rules stay.
        let plain = normal.clone().boss_challenge(false, 1);
        assert_eq!((plain.planned.challenge.clone(), plain.boss().challenge, plain.boss().ranked), (normal.planned.challenge.clone(), true, false));
        let battle = elite.boss_challenge(true, 2);
        let c = &battle.planned.challenge;
        assert!(c.disable_powers && c.disable_double_cash && c.disable_fast_track);
        assert_eq!((battle.boss().ranked, battle.boss().scoring), (true, 2));
    }

    fn event() -> Value {
        let dcm = |lives: i64, towers: i64| json!({"map": "BloonariusPrime", "difficulty": "Medium", "mode": "Standard", "maxTowers": towers,
            "bloonModifiers": {"speedMultiplier": 1.0, "moabSpeedMultiplier": 1.0, "regrowRateMultiplier": 1.0,
                "healthMultipliers": {"bloons": 1.0, "moabs": 1.0, "boss": 1.0}, "allCamo": false, "allRegen": false},
            "disableFastTrack": true, "seed": 1,
            "disableMK": false, "startRules": {"lives": lives, "cash": 650, "round": 1, "maxLives": -1, "endRound": 140},
            "disableSelling": false, "disablePowers": false, "noContinues": false, "removeableCostMultiplier": 1.0,
            "abilityCooldownReductionMultiplier": 1.0, "leastCashUsed": -1, "leastTiersUsed": -1, "roundSets": ["bloonarius"], "maxParagons": 4,
            "towers": [{"tower": "ChosenPrimaryHero", "max": 99, "path1NumBlockedTiers": 0, "path2NumBlockedTiers": 0, "path3NumBlockedTiers": 0, "isHero": true},
                {"tower": "Quincy", "max": 0}, {"tower": "DartMonkey", "max": -1, "path1NumBlockedTiers": 1}]});
        json!({"bossType": "bloonarius", "normalDcm": dcm(200, 45), "eliteDcm": dcm(100, 75)})
    }

    fn have() -> Have {
        Have { families: vec!["Bloonarius".into()], round_sets: vec!["bloonarius".into()] }
    }

    #[test]
    fn a_boss_event_becomes_its_challenge_and_boss_game() {
        let maps = vec!["BloonariusPrime".to_owned()];
        let normal = plan(&event(), false, &maps, &have()).unwrap();
        assert_eq!((normal.family.as_str(), normal.elite), ("Bloonarius", false));
        assert_eq!(normal.spawn_rounds, [39, 59, 79, 99, 119]);
        let c = &normal.planned.challenge;
        assert_eq!((c.cash, c.lives, c.max_lives, c.end_round, c.max_towers, c.max_paragons), (650, 200, -1, 140, 45, 4));
        assert_eq!(c.round_sets, ["bloonarius"]);
        assert_eq!((c.disable_fast_track, c.disable_double_cash, c.seed), (true, false, Some(1)));
        // (Quincy at 0 isn't allowed; the picked hero and the Dart Monkey with its blocked tier are.)
        assert_eq!(c.towers.iter().map(|t| (t.tower.as_str(), t.max, t.blocked)).collect::<Vec<_>>(),
            [("ChosenPrimaryHero", 99, [0, 0, 0]), ("DartMonkey", -1, [1, 0, 0])]);
        let elite = plan(&event(), true, &maps, &have()).unwrap();
        assert!(elite.elite);
        assert_eq!((elite.planned.challenge.lives, elite.planned.challenge.max_towers), (100, 75));
    }

    #[test]
    fn a_mergeable_round_set_replaces_or_adds_to_its_rounds() {
        let g = |b: &str| serde_json::from_value::<crate::data::Group>(json!({"bloon": b, "count": 1, "start": 0.0, "duration": 0.0})).unwrap();
        let mut rounds = vec![vec![g("Red")], vec![g("Blue")], vec![g("Green")]];
        let m = |round: i32, add: bool, b: &str| crate::data::MergeRound { round, add, groups: vec![g(b)] };
        crate::data::merge_rounds(&mut rounds, vec![m(2, false, "Moab"), m(3, true, "Bfb"), m(0, false, "Zomg"), m(4, false, "Bad")]);
        let names: Vec<Vec<&str>> = rounds.iter().map(|r| r.iter().map(|g| g.bloon.as_str()).collect()).collect();
        assert_eq!(names, [vec!["Red"], vec!["Moab"], vec!["Green", "Bfb"]]);
    }

    /// The live Diamondback event of 2026-12: Elite's boss at x0.35 health and x0.5 speed; and a tower kept from its Paragon.
    #[test]
    fn an_events_own_boss_numbers_reach_the_rules() {
        let maps = vec!["BloonariusPrime".to_owned()];
        let mut e = event();
        e["eliteDcm"]["bloonModifiers"]["bossSpeedMultiplier"] = json!(0.5);
        e["eliteDcm"]["bloonModifiers"]["healthMultipliers"]["boss"] = json!(0.35);
        e["eliteDcm"]["towers"][2]["restrictParagon"] = json!(true);
        let c = plan(&e, true, &maps, &have()).unwrap().planned.challenge;
        assert_eq!((c.boss_health, c.boss_speed, c.no_paragon), (35, 50, vec!["DartMonkey".to_owned()]));
        let c = plan(&e, false, &maps, &have()).unwrap().planned.challenge;
        assert_eq!((c.boss_health, c.boss_speed, c.no_paragon.len()), (100, 100, 0));
    }

    #[test]
    fn unknown_bosses_maps_or_missing_rules_say_why() {
        let maps = vec!["BloonariusPrime".to_owned()];
        let mut e = event();
        e["bossType"] = json!("Mystery");
        assert!(plan(&e, false, &maps, &have()).unwrap_err().contains("available"));
        assert!(plan(&event(), false, &[], &have()).unwrap_err().contains("BloonariusPrime"));
        let mut e = event();
        e["eliteDcm"] = Value::Null;
        assert!(plan(&e, true, &maps, &have()).is_err());
        assert_eq!(family("BLASTAPOPOULOS"), Some("Blastapopoulos"));
        // A boss the data has no tiers for, or data without its round set.
        let mut e = event();
        e["bossType"] = json!("diamondback");
        assert!(plan(&e, false, &maps, &have()).is_err());
        assert!(plan(&event(), false, &maps, &Have { round_sets: vec![], ..have() }).unwrap_err().contains("setup"));
    }

    #[test]
    fn a_rules_boss_needs_a_family_we_have() {
        let root = std::path::Path::new("no-such-data");
        let mut rules = rrbtd6_coop::Challenge::default();
        assert!(from_rules(root, &rules).is_none(), "no boss");
        rules.boss = Some(rrbtd6_coop::ChallengeBoss { family: "Diamondback".into(), elite: false, rounds: SPAWN_ROUNDS.to_vec(), ..Default::default() });
        assert!(from_rules(root, &rules).is_none(), "a boss RustTD6 doesn't have");
        rules.boss.as_mut().unwrap().family = "NotABoss".into();
        assert!(from_rules(root, &rules).is_none());
    }
}

/// A mod's rounds may send bosses in a match that is no boss event, where nothing gives them their 3D display or a health
/// bar (the event's BossGame does both): they get them here, from the same tiers. Their behaviours stay the mod's.
/// The game's own rounds send no boss, so without such a mod this changes nothing.
pub const PLAIN: &str = "~plain";
pub fn dress_wave_bosses(root: &std::path::Path, d: &mut crate::data::GameData) {
    let mut sent: std::collections::HashSet<String> = d.rounds.iter().chain(d.round_sets.values().flatten()).flatten()
        .filter(|g| d.bloons.get(&g.bloon).is_some_and(|b| b.is_boss))
        .map(|g| g.bloon.clone()).collect();
    // (A mod's script may send any of them.)
    if !d.mod_scripts.is_empty() {
        sent.extend(d.bloons.iter().filter(|b| b.1.is_boss).map(|b| b.0.clone()));
    }
    let mut tiers = if sent.is_empty() { return } else { crate::boss_logic::load(root) };
    crate::boss_logic::with_rules(&mut tiers, &d.boss_rules);
    let mut wave = boss_game(root, "", false, Vec::new());
    crate::boss_logic::with_rules(std::sync::Arc::make_mut(&mut wave.minions), &d.minion_rules);
    wave.wave = true;
    let mut own = tiers.clone();
    for id in sent {
        // (The boss rules measure skulls and phases against this game's health, which a mod may change.)
        if let (Some(b), Some(t)) = (d.bloons.get(&id), own.get_mut(&id)) {
            t.health = b.max_health as i32;
        }
        let (Some(b), Some(t)) = (d.bloons.get_mut(&id), tiers.get(&id)) else { continue };
        b.model = Some(t.model.clone());
        // (Not the base MOAB's damage states: a boss's are animation states.)
        b.damage_models.clear();
        let skulls = t.health_triggers().iter().find_map(|h| h.skull_values()).map(<[f32]>::to_vec).unwrap_or_default();
        b.bar = Some(crate::data::BossBar { family: t.family.clone(), elite: t.elite, tier: t.tier as u8, skulls });
    }
    wave.tiers = std::sync::Arc::new(own);
    // A boss's minions are the normal game's, their children too: a second kind of each toughened bloon (`PLAIN`).
    let toughened: std::collections::BTreeSet<String> = d.bloons.iter().filter(|b| b.1.normal_health.is_some()).map(|b| b.0.clone()).collect();
    for id in &toughened {
        let mut b = d.bloons[id].clone();
        b.max_health = b.normal_health.unwrap_or(b.max_health);
        for c in &mut b.children {
            if toughened.contains(c) { c.push_str(PLAIN); }
        }
        d.bloons.insert(format!("{id}{PLAIN}"), b);
    }
    d.wave_boss = Some(wave);
}

/// The game's boss settings at load (InGameData.SetupBoss's boss type, elite and spawn rounds; the
/// tiers, curves and minions from game/).
pub fn boss_game(root: &std::path::Path, family: &str, elite: bool, spawn_rounds: Vec<i32>) -> crate::game::BossGame {
    crate::game::BossGame {
        family: family.to_owned(), elite, spawn_rounds, current: None,
        tiers: std::sync::Arc::new(crate::boss_logic::load(root)),
        curves: std::sync::Arc::new(crate::boss_logic::load_curves(root)),
        minions: std::sync::Arc::new(crate::boss_logic::load_minions(root)),
        ..Default::default()
    }

}
