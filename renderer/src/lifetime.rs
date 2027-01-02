//! The Overall Stats of the player's profile: what a match counts, and what of it goes into the
//! profile and when. (docs/dev/research/overall-stats.md; addresses are BTD6 58.2's.)
//!
//! The game keeps an AnalyticsGameSessionInfo per player and adds only what is new since the last
//! time to the profile (AnalyticsTrackerSim.GetProfileInfoChange @0x180cfdd40: the session less
//! lastSessionInfo, then lastSessionInfo = the session), as the match is lost (InGame.Lose
//! @0x180dd6d50), won (OnVictory @0x180dd83d0), left (Quit @0x180dda230) or a boss tier falls
//! (BossDefeated @0x180dc4d50). Restart (@0x180ddbd30) drops what wasn't added yet, and what a saved
//! game had counts as added (Load @0x180d005c0), so a loaded match counts from there on.
//!
//! `Life` is written by the simulation and never read by it; it is in no checksum.
use crate::game::Game;
use crate::local_profile::Profile;
use std::collections::BTreeMap;

pub const N: usize = 20;
/// `Life::n`'s entries: the profile's (and the page's) keys.
pub const KEYS: [&str; N] = [
    "totalTowersPlaced", "bloonsPopped", "camosPopped", "regrowPopped", "leadPopped", "purplesPopped", "ceramicsPopped",
    "moabsPopped", "bfbsPopped", "zomgsPopped", "ddtsPopped", "badsPopped", "bossesPopped", "damageDoneToBosses",
    "bloonsLeaked", "totalAbilitiesActivated", "totalPowersActivated", "instaMonkeysUsed", "necroBloonsReanimated", "transformingTonics",
];
pub const PLACED: usize = 0;
pub const POPS: usize = 1;
pub const CAMO: usize = 2;
pub const REGROW: usize = 3;
pub const LEAD: usize = 4;
pub const PURPLE: usize = 5;
pub const CERAMIC: usize = 6;
pub const MOAB: usize = 7;
pub const BFB: usize = 8;
pub const ZOMG: usize = 9;
pub const DDT: usize = 10;
pub const BAD: usize = 11;
pub const BOSS: usize = 12;
pub const BOSS_DAMAGE: usize = 13;
pub const LEAKED: usize = 14;
pub const ABILITIES: usize = 15;
pub const POWERS: usize = 16;
pub const INSTAS: usize = 17;
pub const NECRO: usize = 18;
pub const TONICS: usize = 19;

/// One player's counts in this match since it began or was loaded (AnalyticsGameSessionInfo).
#[derive(Clone, Debug, Default, PartialEq, rrbtd6_snap::Snap)]
pub struct Life {
    pub n: [u64; N],
    /// OnCashEarned @0x180d01b80: every AddCash but a partner's gift (type 5) and the round's own
    /// bonus (type 3), after a loan took its share; sales too.
    pub cash: f64,
    /// Towers and heroes placed, by tower_defs index.
    pub placed: Vec<(u32, u32)>,
}

impl Life {
    pub fn place(&mut self, def: usize) {
        self.n[PLACED] += 1;
        match self.placed.iter_mut().find(|p| p.0 == def as u32) {
            Some(p) => p.1 += 1,
            None => self.placed.push((def as u32, 1)),
        }
    }
}

/// What a match adds to the profile.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Change {
    pub n: [u64; N],
    pub cash: f64,
    pub gifted: f64,
    pub towers: BTreeMap<String, u64>,
    pub heroes: BTreeMap<String, u64>,
    pub coop: bool,
}

/// Which counts a match may add.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rules {
    /// InGame.AreStatsRecorded @0x180dc4930: no mods, Sandbox, challenge or map made by a player.
    pub recorded: bool,
    /// AnalyticsKonFuze.coopCashGiven, which UnityToSimulation.SendCash (@0x1807f4310) adds in any
    /// match without mods.
    pub gifts: bool,
}

impl Rules {
    /// A match alone: `plain` without mods, `own` not a challenge or map a player made.
    pub fn alone(game: &Game, plain: bool, own: bool) -> Self {
        Self { recorded: plain && own && !game.sandbox, gifts: false }
    }
    /// A co-op match: `own` also without custom rules.
    pub fn coop(game: &Game, plain: bool, own: bool) -> Self {
        Self { gifts: plain, ..Self::alone(game, plain, own) }
    }
}

/// What of the match being played is in the profile already (lastSessionInfo).
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub rules: Rules,
    life: Life,
    gifted: f64,
    named: BTreeMap<String, BTreeMap<&'static str, u64>>,
    /// A rejoined match: the frames played again count as added until it has caught up.
    pub rejoining: bool,
    /// A saved game just loaded: what it has counts as added, once its towers are known.
    pub loaded: bool,
    /// The round last given to `seen`.
    seen: usize,
}

impl Run {
    pub fn new(rules: Rules) -> Self {
        Self { rules, ..Default::default() }
    }
    /// The match starts again: nothing of it is in the profile, and what wasn't added is lost.
    pub fn restart(&mut self) {
        *self = Self::new(self.rules);
    }
    /// Everything so far counts as added.
    pub fn skip(&mut self, now: Life, gifted: f64) {
        (self.life, self.gifted) = (now, gifted);
    }
    /// What is new since the last time.
    pub fn take(&mut self, now: Life, gifted: f64, game: &Game, coop: bool) -> Option<Change> {
        let mut c = Change { coop, ..Default::default() };
        if self.rules.recorded {
            for i in 0..N {
                c.n[i] = now.n[i].saturating_sub(self.life.n[i]);
            }
            c.cash = (now.cash - self.life.cash).max(0.0);
            for &(def, count) in &now.placed {
                let new = count.saturating_sub(self.life.placed.iter().find(|p| p.0 == def).map_or(0, |p| p.1)) as u64;
                let Some((id, _)) = game.tower_defs.get(def as usize).filter(|_| new > 0) else { continue };
                let list = if game.hero_def(def as usize).is_some() { &mut c.heroes } else { &mut c.towers };
                *list.entry(id.clone()).or_default() += new;
            }
        }
        if self.rules.gifts {
            c.gifted = (gifted - self.gifted).max(0.0);
        }
        self.skip(now, gifted);
        (c != Change { coop, ..Default::default() }).then_some(c)
    }
    /// The same for this player's named monkeys: each one's counts so far in, what is new out.
    pub fn take_named(&mut self, now: BTreeMap<String, BTreeMap<&'static str, u64>>) -> Vec<(String, Vec<(&'static str, u64)>)> {
        let old = std::mem::replace(&mut self.named, now);
        self.named.iter().map(|(key, stats)| {
            let had = |s: &str| old.get(key).and_then(|m| m.get(s)).copied().unwrap_or(0);
            (key.clone(), stats.iter().map(|(&s, &v)| (s, v.saturating_sub(had(s)))).collect())
        }).collect()
    }
    /// InGame.RoundStart @0x180dde4a0 -> Btd6Player.SeenRound @0x1817af0b0: the round that just
    /// started (1-based), once.
    pub fn seen(&mut self, game: &Game) -> Option<usize> {
        let round = game.round + 1;
        if !self.rules.recorded || !game.round_active || self.seen == round {
            return None;
        }
        self.seen = round;
        Some(round)
    }
}

fn add(p: &mut Profile, key: &str, v: f64) {
    if v > 0.0 && v.is_finite() {
        *p.overall.entry(key.to_owned()).or_insert(0.0) += v;
    }
}

/// AnalyticsKonFuze.Combine @0x18140b980.
pub fn apply(p: &mut Profile, c: &Change) {
    for (key, n) in KEYS.iter().zip(c.n) {
        add(p, key, n as f64);
    }
    // (Pops of a co-op match count in both rows.)
    if c.coop {
        add(p, "coopBloonsPopped", c.n[POPS] as f64);
    }
    add(p, "cashEarned", c.cash);
    add(p, "coopCashGiven", c.gifted);
    for (from, to) in [(&c.towers, &mut p.towers_placed), (&c.heroes, &mut p.heroes_placed)] {
        for (id, n) in from {
            *to.entry(id.clone()).or_insert(0) += n;
        }
    }
}

/// InGame.IncrementGamesPlayed @0x180dd5780: a match started or restarted, not one loaded.
pub fn started(p: &mut Profile) {
    add(p, "gamesPlayed", 1.0);
}

/// MapInfoManager.CompletedRound @0x1814182b0 (InGame.RoundEnd @0x180dddb60): the most rounds
/// completed alone in CHIMPS and in Deflation, over all maps (GetBestRoundForMode @0x181418440).
pub fn completed_round(p: &mut Profile, chimps: bool, deflation: bool, round: usize) {
    for key in [chimps.then_some("highestRoundCHIMPS"), deflation.then_some("highestRoundDeflation")].into_iter().flatten() {
        let v = p.overall.entry(key.to_owned()).or_insert(0.0);
        *v = v.max(round as f64);
    }
}

/// A profile from before these were counted: what it does know of them, once. The matches won and
/// lost; what the player's named monkeys (each base tower's first, the heroes) did; CHIMPS and
/// Deflation won on some map.
pub fn migrate(p: &mut Profile) {
    if p.overall_migrated {
        return;
    }
    p.overall_migrated = true;
    add(p, "gamesPlayed", p.wins.saturating_add(p.losses) as f64);
    let known = [
        ("timesPlaced", "totalTowersPlaced"), ("totalPopCount", "bloonsPopped"), ("totalCoopPopCount", "bloonsPopped"),
        ("totalCoopPopCount", "coopBloonsPopped"), ("camoBloonsPopped", "camosPopped"), ("leadBloonsPopped", "leadPopped"),
        ("purpleBloonsPopped", "purplesPopped"), ("regrowBloonsPopped", "regrowPopped"), ("ceramicBloonsPopped", "ceramicsPopped"),
        ("moabsPopped", "moabsPopped"), ("bfbsPopped", "bfbsPopped"), ("zomgsPopped", "zomgsPopped"), ("ddtsPopped", "ddtsPopped"),
        ("badsPopped", "badsPopped"), ("bossesPopped", "bossesPopped"), ("damageDoneToBosses", "damageDoneToBosses"),
        ("cashGenerated", "cashEarned"), ("abilitiesUsed", "totalAbilitiesActivated"),
    ];
    for (from, to) in known {
        let sum: u64 = p.named_stats.values().filter_map(|s| s.get(from)).fold(0, |a, &b| a.saturating_add(b));
        add(p, to, sum as f64);
    }
    for (key, stats) in &p.named_stats {
        let n = stats.get("timesPlaced").copied().unwrap_or(0);
        if n > 0 {
            // (A tower's key is its id and 1; a hero's its English name, which `top` takes too.)
            match key.strip_suffix('1') {
                Some(id) => *p.towers_placed.entry(id.to_owned()).or_insert(0) += n,
                None => *p.heroes_placed.entry(key.clone()).or_insert(0) += n,
            }
        }
    }
    let won = |mode: [&str; 2]| p.maps.as_object().into_iter().flatten().any(|(_, m)| m["difficult"][mode[0]]["modes"][mode[1]].as_u64().unwrap_or(0) >> 20 != 0);
    let (chimps, deflation) = (won(["Hard", "Clicks"]), won(["Easy", "Deflation"]));
    if chimps {
        completed_round(p, true, false, 100);
    }
    if deflation {
        completed_round(p, false, true, 60);
    }
}

/// PlayerStatsScreen.PopulateTowers @0x180f6a9d0: the three placed most, most first, with their
/// shop icons. `shop`: (id, hero, icon), `name`: a hero's English name.
pub fn top(p: &Profile, shop: &[(String, bool, String)], name: impl Fn(&str) -> String) -> serde_json::Value {
    let list = |hero: bool, from: &BTreeMap<String, u64>| {
        let mut rows: Vec<(u64, &str, &str)> = shop.iter().filter(|s| s.1 == hero).filter_map(|(id, _, icon)| {
            let n = from.get(id).copied().unwrap_or(0);
            let other = if hero { Some(name(id)).filter(|x| x != id).and_then(|x| from.get(&x).copied()).unwrap_or(0) } else { 0 };
            (n + other > 0).then_some((n + other, id.as_str(), icon.as_str()))
        }).collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.0));
        rows.iter().take(3).map(|r| serde_json::json!({"id": r.1, "icon": r.2, "count": r.0})).collect::<Vec<_>>()
    };
    serde_json::json!({"heroes": list(true, &p.heroes_placed), "towers": list(false, &p.towers_placed)})
}

impl Game {
    /// The player a pop without a tower counts for: the first one (Bloon.UpdateTracking @0x1812f5e30).
    fn life_first(&self) -> usize {
        self.coop_wallets.as_ref().and_then(|w| w.players.iter().min()).map_or(0, |&s| (s as usize).min(3))
    }
    /// The counts of tower `id`'s player.
    pub(crate) fn life_of(&mut self, id: Option<u64>) -> &mut Life {
        let slot = if self.coop_wallets.is_none() { 0 } else { id.and_then(|id| self.cash_owner(id)).map_or_else(|| self.life_first(), |s| (s as usize).min(3)) };
        &mut self.life[slot]
    }
    /// The counts of the player whose action is running.
    pub(crate) fn life_actor(&mut self) -> &mut Life {
        let slot = self.coop_wallets.as_ref().and_then(|w| w.actor).map_or_else(|| self.life_first(), |s| (s as usize).min(3));
        &mut self.life[slot]
    }
    /// Player `slot`'s counts so far (the abilities they activated are the end screens' count).
    pub fn my_life(&self, slot: u8) -> Life {
        let (slot, stats) = if self.coop_wallets.is_none() { (0, &self.stats) } else { ((slot as usize).min(3), &self.coop_stats[(slot as usize).min(3)]) };
        let mut l = self.life[slot].clone();
        l.n[ABILITIES] = stats.abilities as u64;
        l
    }
}

/// What goes into the profile now (`local_profile::update` takes it on its own thread).
pub struct Report {
    change: Option<Change>,
    named: Vec<(String, Vec<(&'static str, u64)>)>,
    /// The match's end, once: won, and the rounds completed.
    end: Option<(bool, usize)>,
}

impl Report {
    pub fn apply(&self, p: &mut Profile) {
        migrate(p);
        if let Some(c) = &self.change {
            apply(p, c);
        }
        for (key, stats) in &self.named {
            crate::local_profile::add_named_stats(p, key, stats);
            if let Some((won, round)) = self.end {
                crate::local_profile::add_named_stats(p, key, &[("gamesWon", won as u64), ("highestRound", round as u64)]);
            }
        }
        if let Some((won, _)) = self.end {
            crate::local_profile::count_game(p, won);
        }
    }
    /// Into the profile, off the main thread.
    pub fn send(self, root: &std::path::Path) {
        if self.change.is_some() || self.end.is_some() || self.named.iter().any(|n| n.1.iter().any(|s| s.1 > 0)) {
            in_profile(root, move |p| self.apply(p));
        }
    }
}

/// Changes the player's own profile on a thread; nothing in an autotest or another's preview.
pub fn in_profile(root: &std::path::Path, change: impl FnOnce(&mut Profile) + Send + 'static) {
    if std::env::var_os("RRBTD6_AUTOTEST").is_some() || !crate::frontend::account_preview::is_local() {
        return;
    }
    let root = root.to_path_buf();
    crate::save_threads::spawn(move || {
        if crate::local_profile::update(&root, change).is_ok() {
            crate::frontend::account_preview::refresh_local(&root);
        }
    });
}

/// A match started or restarted (`started`), if it counts.
pub fn begin(root: &std::path::Path, rules: Rules) {
    if rules.recorded {
        in_profile(root, |p| {
            migrate(p);
            started(p);
        });
    }
}

/// `Run::seen`'s round into the profile, when it is a new best.
pub fn see_round(root: &std::path::Path, round: usize) {
    let known = crate::local_profile::best_rounds(root);
    if round > known.0 || round > known.1 {
        in_profile(root, move |p| crate::local_profile::raise_round(p, round));
    }
}

/// This player's named monkeys' counts of the match so far (NamedMonkeyStats' fields).
pub fn named_now(named: &crate::named_monkeys::NamedUi, game: &Game, coop: bool) -> BTreeMap<String, BTreeMap<&'static str, u64>> {
    named.game_stats().into_iter().map(|(key, s)| {
        let mut m: BTreeMap<&'static str, u64> = named.counts(&key, &game.tower_counts).into_iter().collect();
        m.extend([("timesPlaced", s.placed), (if coop { "totalCoopPopCount" } else { "totalPopCount" }, s.pops), ("cashGenerated", s.cash.max(0.0) as u64), ("timesUpgraded", s.upgrades)]);
        (key, m)
    }).collect()
}

impl Run {
    /// What the match has that the profile hasn't (InGame.UpdateProfileAnalytics @0x180de4ae0).
    /// `gifted`: the cash given to partners in co-op, None alone. Nothing while a rejoined or
    /// resynced match plays its frames again.
    pub fn report(&mut self, game: &Game, named: &crate::named_monkeys::NamedUi, slot: u8, gifted: Option<f64>, catching_up: bool, end: Option<(bool, usize)>) -> Report {
        if self.rejoining || catching_up {
            return Report { change: None, named: Vec::new(), end: end.filter(|_| self.rules.recorded) };
        }
        let coop = gifted.is_some();
        let change = self.take(game.my_life(slot), gifted.unwrap_or(0.0), game, coop);
        let named = if self.rules.recorded { self.take_named(named_now(named, game, coop)) } else { Vec::new() };
        Report { change, named, end: end.filter(|_| self.rules.recorded) }
    }
    /// The match as it is now counts as added (a loaded save, a rejoined match).
    pub fn skip_all(&mut self, game: &Game, named: &crate::named_monkeys::NamedUi, slot: u8, gifted: Option<f64>) {
        self.skip(game.my_life(slot), gifted.unwrap_or(0.0));
        self.named = named_now(named, game, gifted.is_some());
    }
}
