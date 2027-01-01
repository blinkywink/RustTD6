//! Boss health in a boss game: more with more players, and a boss event's own (VERIFIED-DECOMP
//! `<LoadGameEnumerator>d__8.MoveNext` 58.2 @0x180841fd0, VERIFIED-DISASM ApplyDCToGameModel b__81_6
//! @0x18140abc0). P-BOSSCOOP, P-BOSSEVENTMODS.
use super::*;

/// BossSettings.coopHealthMultipliers for 1 to 4 players: Ninja Kiwi's live event settings, as
/// tools/assets/fetch_live_events.py saved them (local_extracted/online/events.json, 2026-12). Fixed
/// here, so every player's machine has the same ones.
const COOP: [f32; 4] = [1.0, 1.2, 1.4, 1.6];

impl Game {
    /// Gives every boss model its health for `players` in a match with `boss_game`. LoadGame: (int)(maxHealth x
    /// the players' multiplier) for the bosses and what is tagged Boss, (int)(maxHealth x healthMultipliers.boss)
    /// for the rocks, none with a fixed health; then ApplyDCToGameModel: x healthMultipliers.boss, rounded half away
    /// from zero, at least 1. From the models' own health each time, so asking twice changes nothing.
    pub(crate) fn boss_health_for(&mut self, players: usize) {
        if self.boss_game.as_ref().is_none_or(|b| b.wave) {
            return;
        }
        let coop = if env_flag!("RRBTD6_NO_BOSSCOOP") { 1.0 } else { COOP[players.clamp(1, 4) - 1] };
        let event = match self.challenge.as_ref().map_or(100, |c| c.boss_health) {
            p if p != 100 && p > 0 && !env_flag!("RRBTD6_NO_BOSSEVENTMODS") => p as f32 / 100.0,
            _ => 1.0,
        };
        self.boss_layer_mult = f32::max(coop, 1.0) * event;
        if self.boss_base_health.is_empty() {
            if coop == 1.0 && event == 1.0 {
                return;
            }
            let tagged = |d: &BloonDef, t: &str| d.tags.iter().any(|x| x == t);
            self.boss_base_health = self.defs.iter().enumerate()
                .filter(|(_, d)| !d.is_fixed_max_health && (d.is_boss || tagged(d, "Boss") || tagged(d, "Rock")))
                .map(|(k, d)| (k, d.max_health)).collect();
        }
        let of = |own: i32, boss: bool| -> i32 {
            if !boss {
                return (own as f32 * event) as i32;
            }
            let with = (own as f32 * coop) as i32;
            if event == 1.0 { with } else { ((with as f32 * event) as f64).round().max(1.0) as i32 }
        };
        for (k, own) in self.boss_base_health.clone() {
            let d = &mut self.defs[k];
            let boss = d.is_boss || d.tags.iter().any(|x| x == "Boss");
            d.max_health = of(own, boss);
            self.base_defs[k].1 = d.max_health;
        }
        // (The boss's own file has its health again: the skulls' thresholds go by it.)
        let health: HashMap<String, i32> = self.boss_base_health.iter().map(|&(k, _)| (self.names[k].clone(), self.defs[k].max_health)).collect();
        if let Some(b) = self.boss_game.as_mut() {
            for (id, t) in std::sync::Arc::make_mut(&mut b.tiers) {
                if let Some(&h) = health.get(id) {
                    t.health = h;
                }
            }
        }
    }

    /// Bloon.AddArmourLayer (VERIFIED-DECOMP 58.2 @0x1812ee7a0): an armour layer of a boss game's boss grows as
    /// its health does, truncated, at least 1.
    pub(super) fn boss_layer_amount(&self, amount: i32) -> i32 {
        if self.boss_layer_mult == 1.0 { amount.max(1) } else { ((amount as f32 * self.boss_layer_mult) as i32).max(1) }
    }
}

#[cfg(all(test, rrbtd6_game_data))]
mod tests {
    use super::*;

    fn data() -> GameData {
        serde_json::from_str(&std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../local_extracted/game/game.json")).unwrap()).unwrap()
    }
    fn boss_match(boss_health: u32, boss_speed: u32) -> Game {
        let mut d = data();
        d.challenge = Some(rrbtd6_coop::Challenge { boss_health, boss_speed, ..Default::default() });
        let mut g = Game::new(d);
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../local_extracted");
        g.set_boss_game(Some(crate::boss_event::boss_game(&root, "Dreadbloon", true, vec![39, 59, 79, 99, 119])));
        g
    }
    fn def(g: &Game, id: &str) -> (i32, f32) {
        let d = &g.defs[g.names.iter().position(|n| n == id).unwrap()];
        (d.max_health, d.speed)
    }

    #[test]
    fn a_boss_has_more_health_with_more_players() {
        let own = def(&boss_match(100, 100), "DreadbloonElite1").0;
        let red = def(&boss_match(100, 100), "Red").0;
        for (players, m) in [(1, 1.0f32), (2, 1.2), (3, 1.4), (4, 1.6)] {
            let mut g = boss_match(100, 100);
            g.boss_health_for(players);
            let want = (own as f32 * m) as i32;
            assert_eq!(def(&g, "DreadbloonElite1").0, want, "{players} players");
            assert_eq!(g.boss_game.as_ref().unwrap().tiers["DreadbloonElite1"].health, want, "the skulls go by it too");
            assert_eq!(g.boss_layer_amount(1000), (1000.0 * m) as i32, "its armour too");
            assert_eq!(def(&g, "Red").0, red);
            g.boss_health_for(players);
            assert_eq!(def(&g, "DreadbloonElite1").0, want, "asked twice, the same");
        }
    }

    /// The Diamondback event of December 2026: x1.25 on Normal, x0.35 health and x0.5 speed on Elite.
    #[test]
    fn a_boss_events_own_health_and_speed_count() {
        let (own, speed) = def(&boss_match(100, 100), "DreadbloonElite1");
        let g = boss_match(35, 50);
        assert_eq!(def(&g, "DreadbloonElite1"), ((own as f32 * 0.35).round() as i32, speed * 0.5));
        assert_eq!(def(&g, "BadFortified"), def(&boss_match(100, 100), "BadFortified"), "no other bloon");
        let mut g = boss_match(35, 50);
        g.boss_health_for(2);
        assert_eq!(def(&g, "DreadbloonElite1").0, (((own as f32 * 1.2) as i32) as f32 * 0.35).round() as i32);
        // The boss that comes out has it.
        let k = g.names.iter().position(|n| n == "DreadbloonElite1").unwrap();
        assert_eq!(g.defs[k].max_health, g.boss_game.as_ref().unwrap().tiers["DreadbloonElite1"].health);
    }

    /// 14 of 72 real community challenges looked at (2026-12-30) restrict Paragons of single towers.
    #[test]
    fn a_challenge_can_keep_one_tower_from_its_paragon() {
        let mut d = data();
        d.challenge = Some(rrbtd6_coop::Challenge { no_paragon: vec!["DartMonkey".into()], ..Default::default() });
        let mut g = Game::new(d);
        g.cash = 1e7;
        for (i, n) in ["DartMonkey", "BoomerangMonkey"].iter().enumerate() {
            let def = g.tower_defs.iter().position(|(x, _)| x == n).unwrap();
            crate::game::tests_support::place_near(&mut g, def, 300.0 + 250.0 * i as f32);
        }
        assert_eq!((g.challenge_paragon_ok(0), g.challenge_paragon_ok(1)), (false, true));
    }
}
