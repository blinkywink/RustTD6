//! Boss Challenge's records, kept in the player's own save (Btd6Player.SetBossChallengeRecord /
//! TryGetBossChallengeRecord / CompareBossChallengeScores, VERIFIED-DECOMP 58.2 @0x1817a12d0): per
//! boss, Normal or Elite, map and number of players. A Battle Mode game (InGameData's isRanked)
//! writes its scores as each tier falls; any other game beaten to the last tier leaves an empty
//! record: the map counts as defeated.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// BossChallengeScoreComponents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    /// gameTime, in milliseconds.
    pub time: u64,
    pub cash: i64,
    pub tiers: i64,
    pub boss_tier: u32,
}

/// The records of one boss, difficulty and map, by number of players less one.
pub type ByPlayers = [Option<Record>; 4];
/// Profile::boss_records, by `key`.
pub type Records = BTreeMap<String, ByPlayers>;

pub fn key(family: &str, elite: bool, map: &str) -> String {
    format!("{}:{map}", crate::local_profile::boss_key(family, elite))
}

/// CompareBossChallengeScores(new, old): what is better in `new`: (boss tier, cash, tiers, time).
fn better(new: &Record, old: &Record) -> [bool; 4] {
    if old.boss_tier != new.boss_tier {
        return [new.boss_tier > old.boss_tier; 4];
    }
    [false, old.cash < 1 || new.cash < old.cash, old.tiers < 1 || new.tiers < old.tiers, new.time != 0 && (old.time == 0 || new.time < old.time)]
}

/// SetBossChallengeRecord: whether the record changed.
pub fn set(records: &mut Records, key: &str, players: usize, new: Record, ranked: bool) -> bool {
    let slot = &mut records.entry(key.to_owned()).or_default()[players.clamp(1, 4) - 1];
    let was = *slot;
    match slot {
        None => *slot = Some(if ranked { new } else { Record::default() }),
        Some(old) if ranked => {
            let [tier, cash, tiers, time] = better(&new, old);
            if tier {
                *old = new;
            } else {
                if cash { old.cash = new.cash; }
                if tiers { old.tiers = new.tiers; }
                if time { old.time = new.time; }
            }
        }
        Some(_) => {}
    }
    was != *slot
}

/// DisplayBossChallengeRecords("Best"): the best of every number of players, and the number each
/// value is from (boss tier, cash, tiers, time; 0: none).
pub fn best(all: &ByPlayers) -> (Record, [usize; 4]) {
    let (mut out, mut who) = (Record::default(), [0; 4]);
    for (i, r) in all.iter().enumerate() {
        let Some(r) = r else { continue };
        for (k, b) in better(r, &out).into_iter().enumerate() {
            if b { who[k] = i + 1; }
        }
        let [tier, cash, tiers, time] = better(r, &out);
        if tier { out.boss_tier = r.boss_tier; }
        if cash { out.cash = r.cash; }
        if tiers { out.tiers = r.tiers; }
        if time { out.time = r.time; }
    }
    (out, who)
}

/// GetBossChallengeRecords' categories: Best (0), then every number of players with a scored record.
pub fn categories(all: &ByPlayers) -> Vec<usize> {
    std::iter::once(0).chain((1..=4).filter(|&n| all[n - 1].is_some_and(|r| r.boss_tier > 0))).collect()
}

/// MapSelectPanel.CheckIfMapDefeated: (Normal, Elite), a record with any number of players.
pub fn defeated(records: &Records, family: &str, map: &str) -> (bool, bool) {
    let any = |elite| records.get(&key(family, elite, map)).is_some_and(|r| r.iter().any(Option::is_some));
    (any(false), any(true))
}

/// What a boss game's end shows of its score (BossLeaderboardScoresGroup.ShowScores).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shown {
    /// scoringType: 0 time, 1 least tiers, 2 least cash.
    pub scoring: u8,
    pub run: Record,
    pub old: Option<Record>,
}

impl Shown {
    /// The run is the new best: no old record, a higher tier, or the scoring's value better.
    pub fn new_best(&self) -> bool {
        let Some(old) = &self.old else { return true };
        old.boss_tier < self.run.boss_tier || match self.scoring {
            0 => old.time > self.run.time,
            1 => self.run.tiers < old.tiers,
            _ => self.run.cash < old.cash,
        }
    }
}

/// A running boss game's score so far, with the tier just beaten.
pub fn score(game: &crate::game::Game, boss_tier: u32) -> Option<Record> {
    let (secs, cash, tiers) = game.boss_score()?;
    Some(Record { time: (secs * 1000.0).round() as u64, cash: cash as i64, tiers: tiers as i64, boss_tier })
}

/// Follows a match's beaten boss tiers for the player's save.
#[derive(Default)]
pub struct Tracker {
    seen: u8,
    /// The last win's score, for the victory screen (BossVictoryScreen.InitChallengeScores).
    pub shown: Option<Shown>,
}

impl Tracker {
    /// The tiers already beaten and saved (a saved game's).
    pub fn start(&mut self, seen: u8) {
        *self = Tracker { seen, shown: None };
    }

    /// The tiers beaten since the last look. (A restarted game starts over.)
    pub fn new_tiers(&mut self, defeated: u8) -> u8 {
        self.seen &= defeated;
        let new = defeated & !self.seen;
        self.seen |= new;
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(boss_tier: u32, cash: i64, tiers: i64, time: u64) -> Record {
        Record { time, cash, tiers, boss_tier }
    }

    #[test]
    fn a_record_keeps_each_best_of_its_tier_and_a_higher_tier_replaces_it() {
        let mut r = Records::new();
        let k = key("Lych", true, "Tutorial");
        assert!(set(&mut r, &k, 1, rec(1, 900, 20, 5000), true));
        assert!(set(&mut r, &k, 1, rec(1, 800, 30, 6000), true));
        assert_eq!(r[&k][0], Some(rec(1, 800, 20, 5000)));
        assert!(set(&mut r, &k, 1, rec(2, 9000, 90, 9000), true));
        assert_eq!(r[&k][0], Some(rec(2, 9000, 90, 9000)));
        assert!(!set(&mut r, &k, 1, rec(1, 1, 1, 1), true), "a lower tier");
        assert_eq!(defeated(&r, "Lych", "Tutorial"), (false, true));
        assert_eq!(defeated(&r, "Lych", "Quarry"), (false, false));
    }

    #[test]
    fn a_game_without_battle_mode_only_marks_the_map_defeated() {
        let mut r = Records::new();
        let k = key("Vortex", false, "Tutorial");
        assert!(set(&mut r, &k, 2, rec(5, 900, 20, 5000), false));
        assert_eq!(r[&k][1], Some(Record::default()));
        assert_eq!(defeated(&r, "Vortex", "Tutorial"), (true, false));
        assert_eq!(categories(&r[&k]), [0]);
        assert!(set(&mut r, &k, 2, rec(5, 900, 20, 5000), true));
        assert!(!set(&mut r, &k, 2, rec(5, 1, 1, 1), false));
        assert_eq!(categories(&r[&k]), [0, 2]);
    }

    #[test]
    fn best_takes_each_value_from_its_number_of_players() {
        let all = [Some(rec(3, 900, 20, 5000)), Some(rec(3, 800, 25, 0)), None, Some(rec(2, 1, 1, 1))];
        assert_eq!(best(&all), (rec(3, 800, 20, 5000), [1, 2, 1, 1]));
        assert_eq!(best(&[None; 4]), (Record::default(), [0; 4]));
    }

    #[test]
    fn a_new_best_goes_by_what_battle_mode_is_played_for() {
        let s = |scoring| Shown { scoring, run: rec(5, 100, 50, 900), old: Some(rec(5, 200, 40, 900)) };
        assert_eq!([0, 1, 2].map(|k| s(k).new_best()), [false, false, true]);
        assert!(Shown { old: None, ..s(1) }.new_best());
    }

    #[test]
    fn a_restarted_game_counts_its_tiers_again() {
        let mut t = Tracker::default();
        assert_eq!((t.new_tiers(1), t.new_tiers(1), t.new_tiers(3)), (1, 0, 2));
        assert_eq!((t.new_tiers(0), t.new_tiers(1)), (0, 1));
    }
}
