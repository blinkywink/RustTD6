//! A co-op Custom match's rules (rrbtd6_coop::Challenge: the Challenge Editor's
//! DailyChallengeModel fields), applied as the game applies a challenge:
//! - DailyChallengeModel.PreApplyDC (@0x1810a1250): startRules.cash is the starting cash's "set"
//!   (CalcStartingCash takes the last set: the mode's base cash is replaced, Knowledge's and the
//!   mode's additions and multipliers still apply).
//! - ApplyDCToGameModel (@0x18109aa00), on the model the mode (and Knowledge) made: bloon
//!   modifiers, towers' counts and blocked tiers, start rules, ability cooldowns, removables.
//!
//! VERIFIED-DISASM per the notes in research (challenge rules, 2026-11-30); HYPOTHESIS where said.

use super::*;
use rrbtd6_coop::{Challenge, REMOVABLE_DISABLED};

/// A percent slider as the model's float (the editor stores multiplier x 100).
fn mult(p: u32) -> f32 {
    p as f32 / 100.0
}

/// Before the game is built: the map's removables, the towers' ability cooldowns and the mode's
/// start rules.
pub(super) fn apply_data(d: &mut GameData, c: &Challenge) {
    // removeableCostMultiplier, applied always: the slider's top is "Disabled" (999999999).
    if let Some(logic) = d.map.logic.as_mut() {
        for r in &mut logic.removeables {
            r.cost = if c.removable_cost >= REMOVABLE_DISABLED { 999_999_999 } else { (r.cost as f32 * mult(c.removable_cost)) as i32 };
        }
    }
    // abilityCooldownReductionMultiplier, applied always: x every tower ability's cooldown
    // (cooldownFrames = (int)(cooldown x 60) where the clone reads cooldown x FPS).
    let m = mult(c.ability_cooldown);
    if m != 1.0 {
        for tt in d.tower_tiers.values_mut() {
            for tier in tt.tiers.values_mut() {
                for a in &mut std::sync::Arc::make_mut(tier).abilities {
                    a.cooldown *= m;
                }
            }
            if let Some(p) = tt.paragon.as_mut() {
                for a in &mut p.tier.abilities {
                    a.cooldown *= m;
                }
            }
            tt.packed = Default::default();
        }
    }
}

/// The mode's start values the rules replace: cash (the "set"), lives, max lives, start and end
/// round (1-based, as the mode's), selling.
pub(super) fn apply_mode(mode: &mut crate::data::Mode, c: &Challenge) -> Option<f64> {
    if c.cash >= 0 {
        mode.cash = c.cash as f64;
    }
    if c.lives > 0 {
        mode.lives = c.lives as f64;
    }
    let max = (c.max_lives > 0).then_some(c.max_lives as f64);
    // (Either set: the starting lives are at most the max.)
    if let Some(m) = max {
        mode.lives = mode.lives.min(m);
    }
    if c.start_round >= 0 {
        mode.start_round = c.start_round.max(1) as usize;
    }
    if c.end_round >= 0 {
        mode.end_round = (c.end_round as usize).max(mode.start_round);
    } else if let Some(last) = c.boss.as_ref().and_then(|b| b.rounds.iter().max()) {
        // (No end round picked: a boss match runs on past its last tier, to round 140 as the boss events do. The
        // difficulty's own last round would win it at tier 1 on Easy.)
        mode.end_round = mode.end_round.max((*last).max(0) as usize + 21);
    }
    if c.disable_selling {
        mode.no_sell = true;
    }
    // roundSets: PreApplyDC (@0x1810a1250, inside the startRules branch) adds one
    // RoundSetModModel per name to the challenge's mods; each sets the round set, so the last
    // one stands (HYPOTHESIS: GameModel.SetRoundSet itself isn't decompiled).
    if let Some(n) = c.round_sets.last() {
        mode.round_set = Some(n.clone());
    }
    max
}

/// The bloon modifiers, each only when not 1 (and above 0), on every bloon model, after the
/// mode's own (Double HP MOABs etc.): speed, regrow rate, MOAB speed, then health.
pub(super) fn apply_bloons(bloons: &mut HashMap<String, crate::data::BloonDef>, c: &Challenge) {
    let tagged = |b: &crate::data::BloonDef, t: &str| b.tags.iter().any(|x| x == t);
    let on = |p: u32| p != 100 && p > 0;
    for b in bloons.values_mut() {
        if on(c.bloon_speed) && !b.is_moab && !b.is_boss && !tagged(b, "Rock") && !tagged(b, "LychSoul") && !tagged(b, "Boss") {
            b.speed *= mult(c.bloon_speed);
            if b.speed <= 0.0 {
                b.speed = 1.0;
            }
        }
        // (GrowModel.rate is divided by the multiplier.)
        if on(c.regrow_rate) {
            if let Some(g) = b.grow.as_mut() {
                g.rate /= mult(c.regrow_rate);
                if g.rate <= 0.0 {
                    g.rate = 1.0;
                }
            }
        }
        if on(c.moab_speed) && b.is_moab && !b.is_boss && !tagged(b, "LychSoul") {
            b.speed *= mult(c.moab_speed);
            if b.speed <= 0.0 {
                b.speed = 1.0;
            }
        }
        // bossSpeedMultiplier (VERIFIED-DISASM b__81_4 @0x18140a9b0): the bosses and everything tagged Boss or Rock.
        if on(c.boss_speed) && (b.is_boss || tagged(b, "Boss") || tagged(b, "Rock")) && !env_flag!("RRBTD6_NO_BOSSEVENTMODS") {
            b.speed *= mult(c.boss_speed);
            if b.speed <= 0.0 {
                b.speed = 1.0;
            }
        }
        // healthMultipliers.bloons: Math.Floor, at least 1; not MOABs, Leads or fixed health.
        if on(c.bloon_health) && !b.is_moab && !tagged(b, "Moabs") && !tagged(b, "Lead") && b.max_health > 1 && !b.is_fixed_max_health {
            b.max_health = ((b.max_health as f64 * mult(c.bloon_health) as f64).floor() as i32).max(1);
        }
        // healthMultipliers.moabs: truncated, at least 1.
        if on(c.moab_health) && b.is_moab && !b.is_boss && !b.is_fixed_max_health {
            b.max_health = ((b.max_health as f32 * mult(c.moab_health)) as i32).max(1);
        }
    }
}

/// allCamo / allRegen / allFortified (AddCamoRegenToBloonString 58.2 @0x1813d98c0): the rounds' bloons renamed to their Regrow / Camo variant (base +
/// "Regrow" + "Fortified" + "Camo"); only the twelve bloon colours take Camo and Regrow, only Lead, Ceramic and the MOABs Fortified. A MOAB's children
/// become four of its converted first child. Freeplay groups aren't renamed.
pub(super) fn apply_variants(d: &mut GameData, c: &Challenge) {
    if !c.all_camo && !c.all_regen && !c.all_fortified {
        return;
    }
    const COLOURS: [&str; 12] = ["Red", "Blue", "Green", "Yellow", "Pink", "Black", "White", "Purple", "Zebra", "Lead", "Rainbow", "Ceramic"];
    const FORTIFIED: [&str; 7] = ["Lead", "Ceramic", "Moab", "Bfb", "Zomg", "Ddt", "Bad"];
    let convert = |id: &str, bloons: &HashMap<String, crate::data::BloonDef>| -> String {
        let coloured = COLOURS.iter().any(|k| id.contains(k));
        let fortify = c.all_fortified && FORTIFIED.iter().any(|k| id.contains(k));
        if !coloured && !fortify {
            return id.to_owned();
        }
        let base = id.replace("Regrow", "").replace("Fortified", "").replace("Camo", "");
        let mut out = base;
        if (c.all_regen && coloured) || id.contains("Regrow") {
            out.push_str("Regrow");
        }
        if fortify || id.contains("Fortified") {
            out.push_str("Fortified");
        }
        if (c.all_camo && coloured) || id.contains("Camo") {
            out.push_str("Camo");
        }
        if bloons.contains_key(&out) { out } else { id.to_owned() }
    };
    let names: Vec<String> = d.bloons.keys().cloned().collect();
    for n in &names {
        let b = &d.bloons[n];
        if b.tags.len() == 1 && b.tags[0] == "Moab" {
            if let Some(first) = b.children.first().cloned() {
                let child = convert(&first, &d.bloons);
                d.bloons.get_mut(n).unwrap().children = vec![child; 4];
            }
        }
    }
    for round in &mut d.rounds {
        for g in round {
            g.bloon = convert(&g.bloon, &d.bloons);
        }
    }
}

/// The challenge's entry for a tower: its own, or for a hero the ChosenPrimaryHero entry
/// (DailyChallengeExtensions.IsChosenHero: the player's own hero). Max 0: excluded.
pub(crate) fn challenge_entry<'a>(c: &'a Challenge, id: &str, hero: bool) -> Option<&'a rrbtd6_coop::ChallengeTower> {
    c.towers.iter().find(|t| t.tower == id && t.max != 0)
        .or_else(|| hero.then(|| c.towers.iter().find(|t| t.tower == crate::community_index::CHOSEN_HERO && t.max != 0)).flatten())
}

/// ShopMenu.RebuildTowerSet (@0x180e39d90) makes buttons only for the towers in
/// UnityToSimulation.GetTowerInventoryMaxes (SetTowerMaxes from the challenge's towers): a tower
/// the challenge doesn't make available has no shop button at all.
pub(crate) fn challenge_shop_allows(c: &Challenge, id: &str, hero: bool) -> bool {
    c.towers.is_empty() || challenge_entry(c, id, hero).is_some()
}

impl Game {
    /// TowerInventory.SetTowerMaxes with the challenge's towers: how many of `def` may still be
    /// placed (None: no limit). A tower not listed (or listed with max 0, as the Challenge
    /// Editor's AddRemoveTower leaves an excluded one) can't be placed; a hero: its own entry, or
    /// the editor's ChosenPrimaryHero entry for the player's hero.
    pub(crate) fn challenge_room(&self, def: usize) -> Option<usize> {
        let c = self.challenge.as_ref()?;
        let id = &self.tower_defs[def].0;
        // (Co-op: Simulation.DistributeInventory @0x180bf03d0 makes every player a TowerInventory of their own, with all of the
        // rules' maximums, and HasInventory counts in the buyer's.)
        let who = self.coop_wallets.as_ref().and_then(|w| w.actor).or(self.coop_view);
        let theirs = |id: u64| self.coop_wallets.is_none() || self.cash_owner(id) == who;
        let placed = self.towers.iter().filter(|t| t.def == def && t.sub.is_none() && theirs(t.id)).count();
        let total = self.towers.iter().filter(|t| t.sub.is_none() && t.paragon.is_none() && theirs(t.id)).count();
        let mut room = if c.towers.is_empty() {
            usize::MAX
        } else {
            match challenge_entry(c, id, self.hero_def(def).is_some()) {
                None => 0,
                Some(t) if t.max < 0 => usize::MAX,
                Some(t) => (t.max as usize).saturating_sub(placed),
            }
        };
        if c.max_towers > 0 {
            room = room.min((c.max_towers as usize).saturating_sub(total));
        }
        Some(room)
    }

    /// UnityToSimulation.GetRemainingTowersForPlayer @0x1807dc4b0: the towers `player` may still place under the rules' Max
    /// Monkeys (none: no such limit, IsTowerInventoryLimitedForPlayer @0x1807defe0).
    pub(crate) fn challenge_left(&self, player: u8) -> Option<usize> {
        let max = self.challenge.as_ref()?.max_towers;
        let placed = self.towers.iter().filter(|t| t.sub.is_none() && t.paragon.is_none() && self.cash_owner(t.id) == Some(player)).count();
        (max > 0).then(|| (max as usize).saturating_sub(placed))
    }

    /// The highest tier a path allows (5 - blocked).
    pub(crate) fn challenge_max_tier(&self, def: usize, path: usize) -> u8 {
        let Some(c) = self.challenge.as_ref() else { return 5 };
        let id = &self.tower_defs[def].0;
        challenge_entry(c, id, self.hero_def(def).is_some()).map_or(5, |t| 5u8.saturating_sub(t.blocked[path].min(5)))
    }

    /// UpgradeButton.CheckDcLocked (@0x180b99790): the path's next tier is past the challenge's
    /// tier restriction (UpgradeStatus.DcLocked: "Upgrade Restricted" with the restricted icon).
    pub fn challenge_path_locked(&self, t: usize, path: usize) -> bool {
        let Some(tw) = self.towers.get(t) else { return false };
        if self.challenge.is_none() || path >= 3 || tw.sub.is_some() || tw.paragon.is_some() || self.hero_def(tw.def).is_some() {
            return false;
        }
        let cur = tw.tiers[path];
        cur < 5 && cur >= self.challenge_max_tier(tw.def, path)
    }

    /// maxParagons (UpgradeButton.GetUpgradeStatus): -1 any, 0 none, else at most that many.
    /// TowerData.restrictParagon: none of that tower (TowerInventory.IsParagonLocked 58.2 @0x1812ea4b0,
    /// VERIFIED-DISASM: as many Paragons of it as towerTierMaxes' sixth tier allows; INFERRED that restrictParagon
    /// makes that 0). P-RESTRICTPARAGON.
    pub(crate) fn challenge_paragon_ok(&self, t: usize) -> bool {
        if let (Some(c), Some(tw)) = (self.challenge.as_ref(), self.towers.get(t))
            && c.no_paragon.iter().any(|n| *n == self.tower_defs[tw.def].0) && !env_flag!("RRBTD6_NO_RESTRICTPARAGON") {
            return false;
        }
        match self.challenge.as_ref().map(|c| c.max_paragons) {
            None | Some(-1) => true,
            Some(n) => (self.towers.iter().filter(|t| t.paragon.is_some()).count() as i32) < n.max(0),
        }
    }

    /// Least Cash (Simulation.GetAvailableCash @0x181586d40): what may still be spent; least
    /// tiers (Simulation.TiersRemaining @0x180b50b70): upgrades left.
    pub(crate) fn challenge_cash(&self) -> f64 {
        match self.challenge.as_ref() {
            Some(c) if c.special == 1 && c.special_amount > 0 => self.cash.min(c.special_amount as f64 - self.stats.cash_spent),
            _ => self.cash,
        }
    }
    pub(crate) fn challenge_tiers_left(&self) -> bool {
        match self.challenge.as_ref() {
            Some(c) if c.special == 2 && c.special_amount > 0 => {
                (self.stats.tiers_used as i64) < c.special_amount
            }
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests_support::place_near;
    use rrbtd6_coop::ChallengeTower;

    fn data() -> GameData {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted/game/game.json");
        let mut d: GameData = serde_json::from_str(&std::fs::read_to_string(p).expect("game.json")).unwrap();
        d.mode = "Medium".into();
        d
    }

    /// A save's towers load whatever the rules' maximum and least cash say now: they stood when it was written.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_save_loads_past_the_tower_max_and_least_cash() {
        let mut g = Game::new(data());
        g.cash = 100_000.0;
        let dart = g.tower_defs.iter().position(|d| d.0 == "DartMonkey").unwrap();
        place_near(&mut g, dart, 200.0);
        place_near(&mut g, dart, 400.0);
        let save = crate::saved_games::snapshot(&g, "tutorial", "Medium", None, "test");
        let mut d = data();
        d.challenge = Some(Challenge { max_towers: 1, special: 1, special_amount: 1, ..Default::default() });
        let mut loaded = Game::new(d);
        crate::saved_games::restore(&mut loaded, &save).unwrap();
        assert_eq!(loaded.towers.len(), 2);
        assert!(!loaded.place(dart, [0.0, 0.0]), "and the rules hold again after the load");
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn bloon_modifiers_follow_apply_dc() {
        let base = Game::new(data());
        let mut d = data();
        d.challenge = Some(Challenge { bloon_speed: 150, moab_speed: 50, bloon_health: 250, moab_health: 333, regrow_rate: 200, ..Default::default() });
        let g = Game::new(d);
        let def = |g: &Game, n: &str| g.defs[g.by_name[n]].clone();
        assert_eq!(def(&g, "Red").speed, def(&base, "Red").speed * 1.5);
        assert_eq!(def(&g, "Moab").speed, def(&base, "Moab").speed * 0.5);
        // (Floor for bloons, truncation for MOABs, Leads untouched, at least 1.)
        assert_eq!(def(&g, "Ceramic").max_health, (def(&base, "Ceramic").max_health as f64 * 2.5).floor() as i32);
        assert_eq!(def(&g, "Moab").max_health, (def(&base, "Moab").max_health as f32 * 3.33) as i32);
        assert_eq!(def(&g, "Lead").max_health, def(&base, "Lead").max_health);
        assert_eq!(def(&g, "Red").max_health, def(&base, "Red").max_health, "1 health: not scaled");
    }

    /// A mode on a difficulty the mode select doesn't pair it with: the difficulty's mods, then the mode's (data/modes.json).
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_challenge_pairs_any_mode_with_any_difficulty() {
        let made = |mode: &str| { let mut d = data(); d.mode = mode.into(); d.pair_mode(); d.modes[mode].clone() };
        let m = made("Medium Deflation");
        assert_eq!((m.cash, m.lives, m.cost_mult, m.start_round, m.end_round, m.cash_mult), (20000.0, 150.0, 1.0, 31, 60, 0.0));
        assert_eq!((m.speed_mult, m.locked.len(), m.health.len()), (1.1, 1, 0));
        let m = made("Easy Impoppable");
        assert!((m.cost_mult - 0.97).abs() < 1e-6 && m.no_mana_shield, "{}", m.cost_mult);
        assert_eq!((m.lives, m.speed_mult, m.start_round, m.end_round, m.health.len()), (1.0, 1.0, 6, 100, 1));
        let m = made("Hard Apopalypse");
        assert_eq!((m.start_round, m.end_round, m.apopalypse), (3, 60, true));
        let m = made("Medium HalfCash");
        assert_eq!((m.cash, m.cash_mult, m.lives), (325.0, 0.5, 150.0));
        let m = made("Medium Clicks");
        assert_eq!((m.sell, m.no_sell, m.lives, m.speed_mult), (0.0, true, 1.0, 1.1));
        let mut d = data();
        d.mode = "Medium Clicks".into();
        assert!(Game::new(d).chimps());
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn start_rules_and_variants() {
        let mut d = data();
        d.challenge = Some(Challenge { cash: 1234, lives: 500, max_lives: 300, start_round: 20, end_round: 50, all_camo: true, no_continues: true, disable_selling: true, ..Default::default() });
        let g = Game::new(d);
        assert_eq!((g.lives, g.lives_max), (300.0, Some(300.0)), "lives capped at the max");
        assert_eq!((g.round, g.end_round), (19, 50));
        // (Past the round set: the generated rounds, and the match is won after them.)
        let mut d = data();
        d.challenge = Some(Challenge { start_round: 163, end_round: 163, ..Default::default() });
        let mut late = Game::new(d);
        late.start_round();
        assert!((late.round, late.end_round, late.round_active) == (162, 163, true) && !late.pending.is_empty());
        let boss = |end_round| {
            let mut d = data();
            d.challenge = Some(Challenge { end_round, boss: Some(rrbtd6_coop::ChallengeBoss { family: "Bloonarius".into(), elite: false, rounds: crate::boss_event::SPAWN_ROUNDS.to_vec(), ..Default::default() }), ..Default::default() });
            Game::new(d).end_round
        };
        assert_eq!((boss(-1), boss(60)), (140, 60), "every tier comes, unless the match ends sooner by choice");
        assert!(!g.continue_enabled() && g.no_sell);
        // (Cash: the set, plus nothing from Knowledge here.)
        assert_eq!(g.cash, 1234.0);
        assert!(g.rounds.iter().flatten().all(|grp| !["Red", "Blue", "Green", "Yellow", "Pink", "Black", "White", "Purple", "Zebra", "Lead", "Rainbow", "Ceramic"]
            .iter().any(|k| grp.bloon.contains(k)) || grp.bloon.contains("Camo")), "every coloured bloon camo");
    }

    /// Simulation.GetTiersUsed / cashSpent and BossBloonManager's penalty timer.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_boss_games_score_counts_sold_towers_and_the_penalty() {
        let mut g = Game::new(data());
        g.cash = 1e6;
        g.boss_game = Some(crate::game::BossGame { spawn_rounds: vec![39, 59], ..Default::default() });
        let dart = g.tower_defs.iter().position(|(n, _)| n == "DartMonkey").unwrap();
        place_near(&mut g, dart, 300.0);
        let cash = g.cash;
        assert!(g.upgrade(0, 0) && g.upgrade(0, 0));
        assert_eq!(g.stats.tiers_used, 3, "the tower and its two upgrades");
        assert!(g.stats.cash_spent >= cash - g.cash);
        g.sell(0);
        assert_eq!(g.stats.tiers_used, 3, "a sold tower still counts");
        g.round = 4;
        assert_eq!(g.boss_wait(), Some(35));
        // The round's last bloon sent: 600 frames and 15 a round index later the penalty runs.
        (g.round_active, g.sim_elapsed) = (true, 1000);
        g.pending.clear();
        for _ in 0..700 {
            g.boss_penalty_step();
            g.sim_elapsed += 1;
        }
        assert_eq!(g.boss_game.as_ref().unwrap().penalty, 40);
        assert_eq!(g.boss_score().unwrap().0, 40.0 / 60.0);
        assert!(g.boss_game.as_ref().unwrap().cash_paused);
        let held: std::collections::BTreeSet<&str> = g.tower_tiers.iter().flatten().flat_map(|x| x.tiers.values()).flat_map(|x| &x.abilities)
            .filter(|a| Game::cash_generating(a)).map(|a| a.name.as_str()).collect();
        for name in ["Supply Drop", "Support Drop", "IMF loan", "Monkey-Nomics"] {
            assert!(held.contains(name), "{name}: {held:?}");
        }
        assert!(!held.contains("Wall of Trees"));
        g.round_active = false;
        g.boss_penalty_step();
        assert!(!g.boss_game.as_ref().unwrap().cash_paused);
        assert_eq!(g.boss_game.as_ref().unwrap().penalty, 40, "off once the round ends");
        g.boss_game.as_mut().unwrap().defeated = 1;
        assert_eq!(g.boss_wait(), Some(55));
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn challenge_round_sets_pick_the_round_set() {
        let mut d = data();
        let alt: Vec<Vec<crate::data::Group>> = d.rounds.iter().take(3).cloned().collect();
        assert!(!alt.is_empty());
        d.round_sets.insert("TestSet".into(), alt.clone());
        d.challenge = Some(Challenge { round_sets: vec!["Missing".into(), "TestSet".into()], ..Default::default() });
        let g = Game::new(d);
        assert_eq!(g.rounds.len(), alt.len(), "the challenge's last round set replaces the mode's rounds");
        let mut d = data();
        let n = d.rounds.len();
        d.round_sets.insert("TestSet".into(), alt);
        d.challenge = Some(Challenge::default());
        assert_eq!(Game::new(d).rounds.len(), n, "no round sets: the mode's own");
        assert!(!Challenge { round_sets: vec!["a b".into()], ..Default::default() }.valid());
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn towers_counts_tiers_paragons_and_least_cash() {
        let mut d = data();
        d.challenge = Some(Challenge {
            towers: vec![ChallengeTower { tower: "DartMonkey".into(), max: 2, blocked: [2, 0, 5] }],
            max_paragons: 0, special: 1, special_amount: 2000, ..Default::default()
        });
        let mut g = Game::new(d);
        g.cash = 1e9;
        let dart = g.tower_defs.iter().position(|(x, _)| x == "DartMonkey").unwrap();
        let tack = g.tower_defs.iter().position(|(x, _)| x == "TackShooter").unwrap();
        assert_eq!(g.challenge_room(tack), Some(0), "not listed: none");
        let a = place_near(&mut g, dart, 200.0);
        place_near(&mut g, dart, 400.0);
        assert_eq!(g.challenge_room(dart), Some(0), "two at most");
        assert_eq!((g.challenge_max_tier(dart, 0), g.challenge_max_tier(dart, 2)), (3, 0));
        assert!(g.next_upgrade(a, 2).is_none(), "path 3 blocked");
        assert!(g.upgrade(a, 0));
        // Least cash 2000: what's spent counts; nothing past it.
        assert!(g.challenge_cash() < 2000.0);
        assert!(!g.challenge_paragon_ok(0));
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn all_fortified_takes_lead_ceramic_and_moabs_only() {
        let mut d = data();
        let plain: Vec<String> = d.rounds.iter().flatten().map(|g| g.bloon.clone()).collect();
        apply_variants(&mut d, &Challenge { all_fortified: true, all_camo: true, ..Default::default() });
        for (from, to) in plain.iter().zip(d.rounds.iter().flatten().map(|g| &g.bloon)) {
            let want = match from.as_str() { "Red" => "RedCamo", "Lead" => "LeadFortifiedCamo", "Moab" => "MoabFortified", "Bad" => "BadFortified", _ => continue };
            assert_eq!(to, want, "{from}");
        }
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_heros_levels_go_on_past_five_under_custom_rules() {
        let mut d = data();
        d.challenge = Some(Challenge::default());
        let mut g = Game::new(d);
        g.cash = 1e9;
        let hero = g.tower_defs.iter().position(|(x, _)| x == "Quincy").unwrap();
        let t = place_near(&mut g, hero, 200.0);
        for level in 2..=20 {
            assert!(g.upgrade(t, 0), "level {level}");
        }
        assert!(g.next_upgrade(t, 0).is_none(), "20 is the top level");
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn removed_tower_isnt_in_the_shop_or_placeable() {
        let mut d = data();
        d.challenge = Some(Challenge { towers: vec![ChallengeTower { tower: "DartMonkey".into(), max: -1, blocked: [0; 3] }], ..Default::default() });
        let mut g = Game::new(d);
        g.cash = 1e9;
        assert!(g.shop.iter().all(|s| s.id == "DartMonkey"), "only the towers available have a shop button");
        let tack = g.tower_defs.iter().position(|(x, _)| x == "TackShooter").unwrap();
        let c = g.track.pos(300.0);
        assert!(!g.place(tack, [c[0] + 30.0, c[1]]) && g.towers.is_empty(), "an excluded tower can't be placed");
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn max_count_and_blocked_path_hold_in_game() {
        let mut d = data();
        d.challenge = Some(Challenge { towers: vec![ChallengeTower { tower: "DartMonkey".into(), max: 1, blocked: [0, 3, 5] }], ..Default::default() });
        let mut g = Game::new(d);
        g.cash = 1e9;
        let dart = g.tower_defs.iter().position(|(x, _)| x == "DartMonkey").unwrap();
        let a = place_near(&mut g, dart, 200.0);
        let c = g.track.pos(500.0);
        assert!(!g.place(dart, [c[0] + 30.0, c[1]]), "one at most");
        assert!(g.challenge_path_locked(a, 2) && g.next_upgrade(a, 2).is_none(), "path 3 blocked: shown restricted");
        assert!(g.upgrade(a, 1) && g.upgrade(a, 1));
        assert!(g.challenge_path_locked(a, 1) && g.next_upgrade(a, 1).is_none(), "path 2 stops at tier 2");
        assert!(!g.challenge_path_locked(a, 0));
    }

    /// The editor's limits for the newest towers too: one Beast Handler and one Bloonscrapper, path 2
    /// up to tier 2, path 3 none. (Not path 1: the Beast Handler's fish are locked without water in range.)
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn limits_hold_for_beast_handler_and_bloonscrapper() {
        for id in ["BeastHandler", "Bloonscrapper"] {
            let mut d = data();
            d.challenge = Some(Challenge { towers: vec![ChallengeTower { tower: id.into(), max: 1, blocked: [0, 3, 5] }], ..Default::default() });
            let mut g = Game::new(d);
            g.cash = 1e9;
            assert!(!g.shop.is_empty() && g.shop.iter().all(|s| s.id == id), "{id}: the only shop button");
            let def = g.tower_defs.iter().position(|(x, _)| x == id).unwrap();
            assert_eq!(g.challenge_room(def), Some(1), "{id}");
            let t = place_near(&mut g, def, 200.0);
            assert_eq!(g.challenge_room(def), Some(0), "{id}: one at most");
            assert!(g.challenge_path_locked(t, 2) && g.next_upgrade(t, 2).is_none(), "{id}: path 3 blocked");
            assert!(g.upgrade(t, 1) && g.upgrade(t, 1), "{id}: path 2 to tier 2");
            assert!(g.challenge_path_locked(t, 1) && g.next_upgrade(t, 1).is_none(), "{id}: path 2 stops at tier 2");
            assert_eq!(g.challenge_room(def), Some(0), "{id}: its beasts or helpers don't free a place");
            assert!(!g.challenge_path_locked(t, 0), "{id}: path 1 open");
        }
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn chosen_hero_is_one_hero_once() {
        let mut d = data();
        d.challenge = Some(Challenge { towers: vec![
            ChallengeTower { tower: "DartMonkey".into(), max: -1, blocked: [0; 3] },
            ChallengeTower { tower: crate::community_index::CHOSEN_HERO.into(), max: 1, blocked: [0; 3] },
        ], ..Default::default() });
        let mut g = Game::new(d);
        g.cash = 1e9;
        let hero = g.shop.iter().find(|s| s.hero).map(|s| s.id.clone()).expect("the player's hero stays in the shop");
        let h = g.tower_defs.iter().position(|(x, _)| *x == hero).unwrap();
        assert_eq!(g.challenge_room(h), Some(1));
        place_near(&mut g, h, 250.0);
        assert_eq!(g.challenge_room(h), Some(0), "one hero at most");
        // A rule naming another hero: that hero takes the shop's hero slot.
        let mut d = data();
        let other = d.heroes.iter().map(|x| x.id.clone()).find(|x| *x != hero).unwrap();
        d.challenge = Some(Challenge { towers: vec![ChallengeTower { tower: other.clone(), max: 1, blocked: [0; 3] }], ..Default::default() });
        let g = Game::new(d);
        assert_eq!(g.shop.iter().filter(|s| s.hero).map(|s| s.id.clone()).collect::<Vec<_>>(), vec![other]);
    }
}
