//! Potions and brews that end with a sale: the Alchemist's (P-BREWSOLD) or their target's (P-DIPLOST).
use super::*;

impl Game {
    /// VERIFIED-DECOMP P-BREWSOLD: RemovePermaBrew.OnSold (58.2 @0x1810b29c0, RemoveBuffs @0x1810b29e0), on every 5-x-x Alchemist: each
    /// tower on its list still mutated by BerserkerBrewPerma loses it (and its blocker), and its AcidicMixturePermaBuff too. A tower
    /// comes on the list as that Alchemist's BerserkerBrewPerma lands on it (AddBerserkerBrewToProjectile.Exhausted @0x180fa81e0): one
    /// with the Acidic Mixture alone keeps it. No recording. RRBTD6_NO_BREWSOLD.
    pub(super) fn brews_sold(&mut self, alchemist: u64) {
        if env_flag!("RRBTD6_NO_BREWSOLD") {
            return;
        }
        for t in &mut self.towers {
            if t.brews.iter().any(|b| b.from == alchemist && b.brew.id == "BerserkerBrewPerma") {
                t.brews.retain(|b| b.brew.id != "BerserkerBrewPerma" && b.brew.id != "AcidicMixturePermaBuff");
                self.scrap_stale.push(t.id);
            }
        }
    }

    /// VERIFIED-DECOMP P-DIPLOST: DestroyIfTargetLost.Process (58.2 @0x180fddbb0), on every Acidic Mixture Dip and Berserker Brew
    /// potion: with its target tower destroyed it is destroyed (RootObject.Destroy: nothing breaks, no sound). RRBTD6_NO_DIPLOST.
    pub(super) fn brews_lost(&mut self) {
        let lost = |p: &Projectile, towers: &[Tower]| p.brew_to.as_ref().is_some_and(|(id, _)| !towers.iter().any(|t| t.id == *id));
        if self.projectiles.iter().any(|p| lost(p, &self.towers)) && !env_flag!("RRBTD6_NO_DIPLOST") {
            let towers = &self.towers;
            self.projectiles.retain(End::Removed, |p| !lost(p, towers));
        }
    }
}

#[cfg(test)]
#[cfg(rrbtd6_game_data)]
mod tests {
    use super::*;

    fn put(g: &mut Game, name: &str, tiers: [u8; 3], at: [f32; 2]) -> u64 {
        let def = g.tower_defs.iter().position(|(n, _)| n == name).unwrap();
        assert!(g.place_at(def, at, false));
        let t = g.towers.len() - 1;
        g.towers[t].tiers = tiers;
        g.towers[t].id
    }

    fn brews(g: &Game, id: u64) -> Vec<String> {
        g.towers.iter().find(|t| t.id == id).unwrap().brews.iter().map(|b| b.brew.id.clone()).collect()
    }

    fn sell(g: &mut Game, id: u64) {
        let t = g.towers.iter().position(|t| t.id == id).unwrap();
        g.sell_or_destroy(t, true);
    }

    #[test]
    fn a_sold_alchemist_takes_its_permanent_brews_off() {
        let mut g = crate::game::tests_support::game();
        let (a, other) = (put(&mut g, "Alchemist", [5, 0, 0], [-60.0, 0.0]), put(&mut g, "Alchemist", [5, 0, 0], [60.0, 0.0]));
        let (both, acid, theirs) = (put(&mut g, "DartMonkey", [0; 3], [-40.0, 0.0]), put(&mut g, "DartMonkey", [0; 3], [-40.0, 20.0]), put(&mut g, "DartMonkey", [0; 3], [40.0, 0.0]));
        let def = g.towers[0].def;
        let of = |g: &Game, id: &str| g.tower_tiers[def].as_ref().unwrap().tiers["500"].attacks.iter().filter_map(|a| a.brew.clone()).find(|b| b.id == id).unwrap();
        let (perma, dip) = (of(&g, "BerserkerBrewPerma"), of(&g, "AcidicMixturePermaBuff"));
        g.land_brew(both, &perma, a);
        g.land_brew(both, &dip, a);
        g.land_brew(acid, &dip, a);
        g.land_brew(theirs, &perma, other);
        assert_eq!(brews(&g, both).len(), 2);
        sell(&mut g, a);
        assert!(brews(&g, both).is_empty(), "both go with it");
        assert_eq!(brews(&g, acid), ["AcidicMixturePermaBuff"], "never on its list");
        assert_eq!(brews(&g, theirs), ["BerserkerBrewPerma"], "another Alchemist's stays");
    }

    #[test]
    fn a_thrown_potion_goes_with_its_target() {
        let mut g = crate::game::tests_support::game();
        put(&mut g, "Alchemist", [2, 0, 0], [-60.0, 0.0]);
        let dart = put(&mut g, "DartMonkey", [0; 3], [-30.0, 0.0]);
        g.start_round();
        let flying = |g: &Game| g.projectiles.iter().filter(|p| p.brew_to.as_ref().is_some_and(|b| b.0 == dart)).count();
        for _ in 0..600 {
            g.step();
            if flying(&g) > 0 { break; }
        }
        assert!(flying(&g) > 0, "a dip is thrown at the Dart Monkey");
        sell(&mut g, dart);
        g.step();
        assert_eq!(flying(&g), 0);
    }

    #[test]
    fn pop_and_awe_ends_a_running_bombardment() {
        for (path, stays) in [(1usize, false), (0, true)] {
            let mut g = crate::game::tests_support::game();
            let id = put(&mut g, "MortarMonkey", [0, 4, 0], [-60.0, 0.0]);
            let t = g.towers.iter().position(|t| t.id == id).unwrap();
            g.towers[t].turbo = Some(ActiveTurbo { mult: 0.25, extra_damage: 0.0, radius_bonus: 0.15, frames_left: 480.0, counted: i64::MIN });
            assert!(g.upgrade(t, path));
            assert_eq!(g.towers[t].turbo.is_some(), stays, "path {path}");
        }
    }
}
