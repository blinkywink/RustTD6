//! Insta Monkeys in a match: a tower made at its tiers, for no cash (InputManager.CreateTowerAt with isInsta
//! 58.2 @0x1812c1180, TowerManager.CreateTower @0x180e1f3d0). After that it is a tower like any other: nothing else
//! reads Tower.isInsta, so it is upgraded, aimed, sold and sacrificed as normal. Its worth is 0, so selling a fresh one
//! pays nothing and one upgraded since pays for those upgrades (Tower.get_SaleValue @0x180d19150).
//! Which ones a player may place is up to their collection (powers_menu.rs); using one takes nothing (DEVIATIONS.md).

use super::*;

impl Game {
    /// Whether this match has Insta Monkeys at all: PowersMenu.Initialise 58.2 @0x180e52370 (none in Sandbox or with a
    /// challenge's disableInstas) and ReadonlyInGameData.ArePowersAllowed @0x180e09de0 (none in CHIMPS or with
    /// disablePowers); in co-op the room's Powers row (DEVIATIONS.md).
    pub fn instas_allowed(&self) -> bool {
        !self.sandbox && !self.chimps()
            && !self.challenge.as_ref().is_some_and(|c| c.disable_instas || c.disable_powers)
            && if self.coop_wallets.is_some() { self.powers_rule == rrbtd6_coop::POWERS_INSTAS } else { self.powers_rule != rrbtd6_coop::POWERS_OFF }
    }

    /// StandardInstaTowerGroupButton.HasTowerInventory: this match lets a tower of this kind be placed at all.
    pub fn insta_group_ok(&self, def: usize) -> bool {
        self.instas_allowed() && !self.locked.iter().any(|x| *x == self.tower_defs[def].0) && self.challenge_room(def) != Some(0)
    }

    /// StandardInstaTowerButton.IsAvailable (58.2 @0x180e597c0): `def` at `tiers` may be placed now. The tiers left of
    /// a least-tiers challenge cover the tower and its tiers, the towers' maxima (HasInventory @0x180e596c0), one
    /// tier 5 of each path per player (TowerInventory.HasUpgradeInventory @0x1812e9d50) and the challenge's
    /// blocked tiers (AreAnyUpgradesRestricted @0x180e59280).
    pub fn insta_ok(&self, def: usize, tiers: [u8; 3]) -> bool {
        let Some(tt) = self.tower_tiers.get(def).and_then(|t| t.as_ref()) else { return false };
        if tt.hero.is_some() || tt.by_tiers(tiers).is_none() || !self.shop.iter().any(|s| !s.hero && s.id == self.tower_defs[def].0) || !self.insta_group_ok(def) {
            return false;
        }
        let used = 1 + tiers.iter().map(|&t| t as i64).sum::<i64>();
        if self.challenge.as_ref().is_some_and(|c| c.special == 2 && c.special_amount > 0 && self.stats.tiers_used as i64 + used > c.special_amount) {
            return false;
        }
        (0..3).all(|path| tiers[path] <= self.challenge_max_tier(def, path) && (tiers[path] < 5 || self.tier5_free(def, path)))
    }

    /// The acting player (in co-op; else the one the HUD shows) may have one more tier 5 on this path.
    fn tier5_free(&self, def: usize, path: usize) -> bool {
        let who = self.coop_wallets.as_ref().and_then(|w| w.actor).or(self.coop_view);
        let base = &self.tower_defs[def].0;
        let allowed = 1 + self.tier_extra.iter().filter(|(b, p, t, _)| b == base && *p == path && *t == 5).map(|x| x.3).sum::<u32>();
        let have = self.towers.iter().filter(|o| o.def == def && o.sub.is_none() && o.tiers[path] >= 5)
            .filter(|o| self.coop_wallets.is_none() || self.cash_owner(o.id) == who).count() as u32;
        have < allowed
    }

    /// Places an Insta Monkey.
    pub fn place_insta(&mut self, def: usize, tiers: [u8; 3], p: [f32; 2]) -> bool {
        let placed = self.insta_ok(def, tiers) && self.place_tiered(def, p, Some(tiers));
        self.stats.instas += placed as u32;
        self.life_actor().n[crate::lifetime::INSTAS] += placed as u64;
        placed
    }

    /// Its spot is free and it may be placed now (the tower in hand's colour); `can_place_now` for one of these.
    pub fn can_place_insta(&self, def: usize, tiers: [u8; 3], p: [f32; 2]) -> bool {
        self.insta_ok(def, tiers) && self.can_place_here(def, tiers, p)
    }

    /// As the tower is made: its tiers, before its attacks, abilities and pets start.
    pub(super) fn insta_tiers(&mut self, t: usize, tiers: [u8; 3]) {
        self.shover_seen = None;
        self.towers[t].tiers = tiers;
        // (Made upgraded it shows no placement clip, as rec_replay.rs's towers.)
        if tiers.iter().any(|&x| x > 0) && !matches!(self.tower_defs[self.towers[t].def].0.as_str(), "BeastHandler" | "Mermonkey") {
            self.towers[t].show = Some((self.upgrade_show(t), crate::anim::NEW_DISPLAY));
        }
    }

    /// And after they did: MonkeyTemple.OnInstaPlacement (58.2 @0x181070480) gives a Sun Temple its sacrifices, its
    /// weapons held for weaponDelay; SwitchTargetSupplierOnUpgrade.Attatched sets the target type.
    pub(super) fn insta_made(&mut self, t: usize) {
        self.temple_created(t);
        if let Some(d) = self.tier(t).and_then(|x| x.temple.as_ref()).map(|tp| tp.delay) {
            self.towers[t].mute = self.towers[t].mute.dmax(d * FPS);
        }
        let first = self.towers[t].target;
        let m = self.tier(t).and_then(|x| x.switch_target.as_deref()).and_then(TargetMode::parse).unwrap_or(first);
        self.set_target(t, m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests_support::{game, place_near};
    use rrbtd6_coop::{Challenge, ChallengeTower};

    fn def(g: &Game, id: &str) -> usize {
        g.tower_defs.iter().position(|(n, _)| n == id).unwrap()
    }

    /// A free spot for `id` beside the track.
    fn spot(g: &Game, id: &str, from: f32) -> [f32; 2] {
        let d = def(g, id);
        let around = |c: [f32; 2]| (0..96).map(move |k| {
            let (a, r) = ((k % 24) as f32 / 24.0 * std::f32::consts::TAU, 24.0 + 14.0 * (k / 24) as f32);
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        });
        (0..40).flat_map(|k| around(g.track.pos((from + 25.0 * k as f32) % g.track.length()))).find(|&p| g.can_place(d, p)).unwrap()
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn costs_nothing_and_sells_for_its_upgrades_only() {
        let mut g = game();
        g.cash = 5000.0;
        let (d, at) = (def(&g, "DartMonkey"), spot(&g, "DartMonkey", 100.0));
        assert!(g.place_insta(d, [0, 2, 3], at));
        assert_eq!((g.cash, g.stats.cash_spent, g.stats.towers_placed, g.stats.tiers_used, g.stats.instas), (5000.0, 0.0, 1, 6, 1));
        assert_eq!((g.towers[0].tiers, g.towers[0].invested, g.sale_value(0)), ([0, 2, 3], 0.0, 0.0));
        assert!(!g.can_place_insta(d, [0, 0, 0], at), "the spot is taken");
        // Upgraded, it is worth what the upgrade cost.
        let (_, cost) = g.next_upgrade(0, 2).unwrap();
        assert!(g.upgrade(0, 2));
        assert_eq!((g.towers[0].tiers, g.towers[0].invested), ([0, 2, 4], cost));
        assert!(g.sale_value(0) > 0.0 && g.sale_value(0) < cost);
        // It shoots as its tier does.
        g.start_round();
        for _ in 0..900 {
            g.step();
        }
        assert!(g.towers[0].pops > 0);
    }

    /// As bought and upgraded: every tower at each path's tier 5 and a crosspath runs a round.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn every_tower_made_at_its_tiers_plays() {
        for tiers in [[5, 0, 2], [2, 5, 0], [0, 2, 5], [0, 3, 2]] {
            let mut g = game();
            g.round = 40;
            let ids: Vec<usize> = (0..g.tower_defs.len()).filter(|&d| g.insta_ok(d, tiers)).collect();
            assert!(ids.len() >= 20, "{} towers", ids.len());
            let mut made = 0;
            for (k, d) in ids.into_iter().enumerate() {
                let c = g.track.pos(30.0 + 22.0 * k as f32);
                // (Unchecked, so that water towers are among them.)
                made += g.place_made(d, [c[0], c[1] + 30.0], false, Some(tiers)) as usize;
            }
            assert!(made >= 20, "{made} placed");
            assert!(g.towers.iter().filter(|t| t.sub.is_none()).all(|t| t.tiers == tiers && t.invested == 0.0));
            g.start_round();
            for _ in 0..600 {
                g.step();
            }
        }
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_path_has_one_tier_five() {
        let mut g = game();
        g.cash = 1e7;
        let d = def(&g, "SuperMonkey");
        // (P-TIERFOOT: it needs more room than a 0-0-0.)
        let at = (0..60).flat_map(|x| (0..46).map(move |y| [x as f32 * 5.0 - 147.5, y as f32 * 5.0 - 112.5])).find(|&p| g.can_place_insta(d, [5, 0, 0], p)).unwrap();
        assert!(g.place_insta(d, [5, 0, 0], at));
        assert!(!g.insta_ok(d, [5, 2, 0]) && g.insta_ok(d, [4, 2, 0]) && g.insta_ok(d, [0, 5, 0]));
        // MonkeyTemple.OnInstaPlacement: the True Sun God has its sacrifices without taking any tower.
        assert!(g.towers[0].temple.as_ref().is_some_and(|t| t.0.iter().any(|g| g.two)));
        assert!(g.towers[0].mute > 0.0);
        // Nor can one be bought then.
        place_near(&mut g, d, 300.0);
        for _ in 0..4 {
            assert!(g.upgrade(1, 0));
        }
        assert!(g.next_upgrade(1, 0).is_none());
        assert!(!g.insta_ok(d, [3, 3, 0]) && !g.insta_ok(d, [6, 0, 0]), "no such tiers");
        assert!(!g.insta_ok(def(&g, "Quincy"), [1, 0, 0]), "a hero is none");
    }

    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn modes_and_rules_without_them() {
        let mut g = game();
        let d = def(&g, "DartMonkey");
        assert!(g.instas_allowed());
        g.sandbox = true;
        assert!(!g.instas_allowed());
        g.sandbox = false;
        g.powers_rule = rrbtd6_coop::POWERS_OFF;
        assert!(!g.instas_allowed(), "a challenge without Powers");
        g.powers_rule = rrbtd6_coop::POWERS_ON;
        let rules = |c: Challenge| Some(std::sync::Arc::new(c));
        for c in [Challenge { disable_instas: true, ..Default::default() }, Challenge { disable_powers: true, ..Default::default() }] {
            g.challenge = rules(c);
            assert!(!g.insta_ok(d, [0, 0, 0]));
        }
        // Two Darts at most, their bottom path to tier 3; then twelve tiers in all.
        g.challenge = rules(Challenge { towers: vec![ChallengeTower { tower: "DartMonkey".into(), max: 1, blocked: [0, 0, 2] }], ..Default::default() });
        assert!(g.insta_ok(d, [0, 0, 3]) && !g.insta_ok(d, [0, 0, 4]) && !g.insta_group_ok(def(&g, "BombShooter")));
        let at = spot(&g, "DartMonkey", 100.0);
        assert!(g.place_insta(d, [0, 0, 3], at) && !g.insta_group_ok(d));
        g.challenge = rules(Challenge { special: 2, special_amount: 9, ..Default::default() });
        assert!(g.insta_ok(d, [0, 2, 2]) && !g.insta_ok(d, [0, 2, 3]), "4 of the 9 tiers are used");
    }
}
