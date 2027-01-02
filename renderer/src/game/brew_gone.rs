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

    /// P-BREWNOTARGET: its tower gone during the throw, a potion leaves along the rotation the Alchemist has, and ends.
    #[test]
    fn a_potion_without_its_tower_turns_nothing() {
        let mut g = crate::game::tests_support::game();
        let alch = put(&mut g, "Alchemist", [2, 0, 0], [-60.0, 0.0]);
        let dart = put(&mut g, "DartMonkey", [0; 3], [-30.0, 0.0]);
        g.start_round();
        let winding = |g: &Game| g.towers.iter().find(|t| t.id == alch).unwrap().weapons.iter().any(|w| w.anim >= 0 && w.brew_to == Some(dart));
        for _ in 0..600 {
            g.step();
            if winding(&g) { break; }
        }
        assert!(winding(&g), "a dip for the Dart Monkey is being thrown");
        sell(&mut g, dart);
        let t = g.towers.iter().position(|t| t.id == alch).unwrap();
        g.towers[t].game_rot = Some(33.0);
        let mut out = None;
        for _ in 0..90 {
            g.step();
            out = g.projectiles.iter().find(|p| p.brew_to.as_ref().is_some_and(|b| b.0 == dart)).map(|p| p.uid);
            if out.is_some() || !winding(&g) { break; }
        }
        assert!(out.is_some(), "it is thrown all the same");
        assert_eq!(g.towers[t].game_rot, Some(33.0), "nothing turns it to where the tower was");
        g.step();
        assert!(!g.projectiles.iter().any(|p| p.brew_to.as_ref().is_some_and(|b| b.0 == dart)), "and it ends at once");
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

    /// P-SUBORDER: two sentries that land in one frame are made in the order they were thrown in.
    #[test]
    fn sentries_landing_together_come_in_throwing_order() {
        let mut g = crate::game::tests_support::game();
        let (a, b) = (put(&mut g, "EngineerMonkey", [1, 0, 0], [-60.0, 0.0]), put(&mut g, "EngineerMonkey", [1, 0, 0], [60.0, 0.0]));
        let thrown = |g: &Game| g.projectiles.iter().filter(|p| !p.spec.create_tower.is_empty()).map(|p| (p.uid, p.owner)).collect::<Vec<_>>();
        g.start_round();
        for _ in 0..1200 {
            if thrown(&g).len() == 2 {
                break;
            }
            g.step();
            // (Neither lands before the other is thrown.)
            for p in g.projectiles.iter_mut().filter(|p| !p.spec.create_tower.is_empty()) {
                p.frames_left = 30.0;
            }
        }
        let mut shots = thrown(&g);
        shots.sort();
        assert_eq!(shots.len(), 2);
        for p in g.projectiles.iter_mut().filter(|p| !p.spec.create_tower.is_empty()) {
            p.frames_left = 1.0;
        }
        for _ in 0..3 {
            g.step();
        }
        let made: Vec<u64> = g.towers.iter().filter_map(|t| t.sub.as_ref().map(|s| s.parent)).collect();
        assert!(made.contains(&a) && made.contains(&b));
        assert_eq!(made, shots.iter().map(|s| s.1).collect::<Vec<_>>());
    }
    /// P-SUBSPENT: a shot that runs out on a bloon makes its tower before an older one that ends by age in that frame.
    #[test]
    fn a_shot_spent_on_a_bloon_makes_its_tower_first() {
        let mut g = crate::game::tests_support::game();
        put(&mut g, "EngineerMonkey", [1, 0, 0], [-60.0, 0.0]);
        put(&mut g, "EngineerMonkey", [1, 0, 0], [60.0, 0.0]);
        let thrown = |g: &Game| {
            let mut v: Vec<_> = g.projectiles.iter().filter(|p| !p.spec.create_tower.is_empty()).map(|p| (p.uid, p.owner)).collect();
            v.sort();
            v
        };
        g.start_round();
        for _ in 0..1200 {
            if thrown(&g).len() == 2 {
                break;
            }
            g.step();
            for p in g.projectiles.iter_mut().filter(|p| !p.spec.create_tower.is_empty()) {
                p.frames_left = 30.0;
            }
        }
        let shots = thrown(&g);
        assert_eq!(shots.len(), 2);
        for p in g.projectiles.iter_mut().filter(|p| !p.spec.create_tower.is_empty()) {
            p.frames_left = 1.0;
            if p.uid == shots[1].0 {
                (p.pierce, p.frames_left) = (0.0, 30.0);
            }
        }
        g.step();
        let made: Vec<u64> = g.towers.iter().filter_map(|t| t.sub.as_ref().map(|s| s.parent)).collect();
        assert_eq!(made, [shots[1].1, shots[0].1]);
    }
    /// P-ARRIVEINVULN: a potion thrown at a bloon that is invulnerable by then goes off where it starts.
    #[test]
    fn a_potion_thrown_at_an_invulnerable_bloon_stays() {
        let mut g = crate::game::tests_support::game();
        put(&mut g, "Alchemist", [0, 0, 0], [-60.0, 0.0]);
        g.start_round();
        let potion = |g: &Game| g.projectiles.iter().find(|p| p.spec.arrive.as_ref().is_some_and(|a| a.expire)).map(|p| (p.vel, p.frames_left, p.arrive_at.is_some()));
        for _ in 0..1200 {
            let mut held = g.clone();
            g.step();
            if let Some(free) = potion(&g) {
                assert!(free.2 && free.1 > 1.0);
                let mut ends = held.clone();
                for b in &mut held.bloons {
                    b.psi = Some((u64::MAX, 0));
                }
                held.step();
                // (P-ARRIVEPSIEND: a hold that runs out this frame leaves the bloon's spot as the Target.)
                for b in &mut ends.bloons {
                    b.psi_end_hold = true;
                }
                ends.step();
                assert!(potion(&ends).expect("thrown").2);
                let p = potion(&held).expect("thrown all the same");
                assert!(!p.2 && p.0 == [0.0; 2]);
                return;
            }
        }
        panic!("no potion");
    }

    /// P-SPREADPARENTZ: what a crate throws starts at the crate's own height, whatever the ground under it is.
    #[test]
    fn a_crates_banana_starts_at_the_crates_height() {
        let mut g = crate::game::tests_support::game();
        put(&mut g, "DartMonkey", [0, 0, 0], [-60.0, 0.0]);
        g.start_round();
        for _ in 0..1200 {
            if !g.projectiles.is_empty() {
                break;
            }
            g.step();
        }
        let (spec, emission) = (g.projectiles[0].spec.clone(), g.tier(0).unwrap().attacks[0].weapons[0].emission.clone());
        let (crate_uid, at, owner) = (g.projectiles[0].uid, g.projectiles[0].pos, g.towers[0].id);
        g.projectiles[0].z = 102.0;
        let wi = (1usize << 40) + 1;
        g.over_time.insert((owner, wi), OverTime {
            left: 1, last: 0, frames: 1, delay: 0, started: 0, done: true, born: 0, place: 0, made: 0, wait_rot: None,
            emission, proj: (*spec).clone(), crit: None, tiers: [0; 3], owner, from: at, supply: vec![[7.0, 30.0, 0.0, 0.0]],
            aimed: None, seq: 0, mod_parent: 0, of: crate_uid, origin: Origin::Tower,
        });
        let n = g.projectiles.len();
        g.over_time_run(0, wi);
        assert_eq!(g.projectiles.len(), n + 1);
        assert_eq!(g.projectiles[n].z, 102.0);
    }
}
