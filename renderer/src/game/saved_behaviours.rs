//! What a save keeps of the towers' behaviours (their GetSaveMetaData / SetSaveMetaData) that isn't in `TowerSave` itself, and of the
//! match's own state. Every field is optional: a save without it loads as before it was kept. Addresses are BTD6 58.2.
use super::*;
use crate::saved_games::{meta_float, meta_point};
use serde::{Deserialize, Serialize};

fn off(name: &str) -> bool {
    std::env::var_os(format!("RRBTD6_NO_{name}")).is_some()
}

/// An AirUnit's (GetSaveMetaData @0x18100ca40): position, rotation and time on its path, here with its height flag.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AirSave {
    pub pos: [f32; 2],
    pub rot: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_path: Option<f32>,
    /// FollowTouchSetting.currentPosition (@0x1810f3750), PursuitSetting.lastDestination (@0x181106cb0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub touch: Option<[f32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pursuit: Option<[f32; 2]>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BehaviourSave {
    /// Bank's depositedCash.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bank: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub air: Option<AirSave>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MatchSave {
    /// PlayerSaveData.freeTowers, and the uses left of each of its towerDiscounts, in order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free_towers: Option<Vec<(String, i32)>>,
    #[serde(default)]
    pub discount_uses: Vec<i32>,
    /// BeastHandlerLeash's contributors: (handler, beast, the handler that gave its own), in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merges: Vec<(u64, String, u64)>,
}

impl Game {
    pub(crate) fn match_save(&self) -> MatchSave {
        MatchSave {
            free_towers: Some(self.free_towers.clone()),
            discount_uses: self.sim_discounts.iter().map(|d| d.4).collect(),
            merges: self.merges.clone(),
        }
    }

    /// The match's own state, once the towers are there.
    pub(crate) fn match_restore(&mut self, s: &MatchSave) {
        // VERIFIED-DECOMP P-SAVEFREETOWERS: TowerInventory.SetFreeTowersSaveData (@0x1812ea6e0) and SetTowerDiscountSaveData
        // (@0x1812eaed0): what was used stays used (Bonus Monkey gave another free Dart after every load), what was saved up stays.
        // RRBTD6_NO_SAVEFREETOWERS: what the towers put back left of a new match's.
        if let Some(free) = s.free_towers.as_ref().filter(|_| !off("SAVEFREETOWERS")) {
            self.free_towers = free.clone();
            for (d, n) in self.sim_discounts.iter_mut().zip(&s.discount_uses) {
                d.4 = *n;
            }
        }
        // VERIFIED-DECOMP P-SAVEMERGES: BeastHandlerLeash.GetSaveMetaData / LateSetSaveMetaData (@0x181022a50, @0x181024ab0) keep
        // contributingHandlersByBeast and beastsLostThroughContribution. Without them a continued match's merged beasts went back to
        // their handlers and the big one lost their power. RRBTD6_NO_SAVEMERGES.
        if !off("SAVEMERGES") {
            let there = |id: u64| self.towers.iter().any(|t| t.id == id);
            self.merges = s.merges.iter().filter(|m| there(m.0) && there(m.2)).cloned().collect();
            self.leash_sets.clear();
            for (to, beast, from) in &self.merges {
                self.leash_sets.entry((*to, beast.clone())).or_default().0.push(Some(*from));
            }
        }
    }

    pub(crate) fn behaviour_save(&self, t: usize) -> Option<BehaviourSave> {
        let tw = &self.towers[t];
        let tier = self.tier(t)?;
        let clock = tier.air.as_ref().is_some_and(|a| !a.patterns.is_empty());
        // (Rosalia's place is kept with the rest of hers.)
        let air = tw.air.as_ref().filter(|a| a.sp.is_none() && !tier.air.as_ref().is_some_and(|s| s.rosalia.is_some())).map(|a| AirSave {
            pos: meta_point(a.pos),
            rot: meta_float(if clock { a.pm_rot } else { a.hm_rot }),
            on_path: (clock && a.pm_cur != PM_NONE).then(|| meta_float(a.pm_t)),
            touch: (!clock).then(|| meta_point(a.touch)),
            pursuit: a.pursuit_last.map(meta_point),
        });
        let s = BehaviourSave {
            bank: (tw.bank_deposited != 0.0).then_some(tw.bank_deposited),
            air,
        };
        (s != BehaviourSave::default()).then_some(s)
    }

    /// VERIFIED-DECOMP P-SAVEBANK: Bank.SetSaveMetaData (@0x181021060): calculateInterestFrom = the cash saved, depositedCash its own.
    /// Without them the next round's interest was lost, and a deposit counted as earned. RRBTD6_NO_SAVEBANK.
    pub(crate) fn banks_loaded(&mut self) {
        for t in 0..self.towers.len() {
            if !off("SAVEBANK") && self.tier(t).is_some_and(|x| x.bank.is_some()) {
                self.towers[t].bank_from = self.towers[t].bank;
            }
        }
    }

    /// A tower's behaviours, all towers there with their saved ids.
    pub(crate) fn behaviour_restore(&mut self, i: usize, s: &BehaviourSave) {
        if let Some(v) = s.bank.filter(|_| !off("SAVEBANK")) {
            self.towers[i].bank_deposited = v;
        }
        if let Some(a) = s.air.as_ref().filter(|_| !off("SAVEAIR")) {
            self.air_restore(i, a);
        }
    }

    /// VERIFIED-DECOMP P-SAVEAIR: AirUnit.SetSaveMetaData (@0x18100d2a0): the position and rotation; PathMovement: t, takingOff off, the
    /// supplier found again (SetPositionFromSave @0x1810a60e0 -> SetupPathSuppliers -> FindCurrSupplier), on its path, the take-off's
    /// animation over (tt = 1). Without it every plane of a continued match took off again and every heli stood at its pad.
    /// FollowTouchSetting (@0x1810f3cf0), PursuitSetting (@0x181106f30). RRBTD6_NO_SAVEAIR.
    fn air_restore(&mut self, i: usize, s: &AirSave) {
        let Some(spec) = self.tier(i).and_then(|t| t.air.clone()) else { return };
        let target = self.towers[i].target;
        let Some(a) = self.towers[i].air.as_mut() else { return };
        if !spec.patterns.is_empty() {
            let want = spec.patterns.iter().position(|p| pattern_mode(p) == Some(target)).unwrap_or(0);
            a.pm_t = s.on_path.unwrap_or(0.0);
            a.pm_takeoff = false;
            a.pm_cur = want as i32;
            a.pm_tpf = (spec.speed / pattern_length(&spec.patterns[want])) * (1.0 / 60.0);
            a.on_path = true;
            a.tt = 1.0;
            a.pm_rot = s.rot;
        } else {
            a.hm_rot = s.rot;
        }
        a.pos = s.pos;
        a.angle = (s.rot - 90.0) * DEG2RAD;
        a.touch = s.touch.unwrap_or(a.touch);
        a.pursuit_last = s.pursuit.or(a.pursuit_last);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::saved_games::{restore, snapshot, Save};

    fn fresh() -> Game {
        let mut g = tests_support::game();
        g.freeplay_seed = 424242;
        g.cash = 1e9;
        g
    }
    fn load(g: &Game) -> Game {
        let s: Save = serde_json::from_slice(&serde_json::to_vec(&snapshot(g, "test", "Medium", None, "fp")).unwrap()).unwrap();
        let mut b = fresh();
        restore(&mut b, &s).unwrap();
        b
    }
    fn put(g: &mut Game, name: &str, tiers: [u8; 3], d: f32) -> u64 {
        let def = g.tower_defs.iter().position(|x| x.0 == name).unwrap();
        let t = tests_support::place_near(g, def, d);
        for p in 0..3 {
            for _ in 0..tiers[p] {
                assert!(g.upgrade(t, p), "{name} {tiers:?}");
            }
        }
        g.towers[t].id
    }
    fn by_id(g: &Game, id: u64) -> &Tower {
        g.towers.iter().find(|t| t.id == id).unwrap()
    }

    /// A handler's beast lent to another stays lent.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn merged_beasts_stay_merged() {
        let mut g = fresh();
        let (a, b) = (put(&mut g, "BeastHandler", [0, 3, 0], 200.0), put(&mut g, "BeastHandler", [0, 3, 0], 320.0));
        g.merges = vec![(a, "Velociraptor".into(), b)];
        g.leash_sets.insert((a, "Velociraptor".into()), (vec![Some(b)], Default::default()));
        let mut back = load(&g);
        assert_eq!(back.merges, g.merges);
        assert_eq!(back.leash_sets.len(), 1);
        for _ in 0..120 {
            back.step();
        }
        assert_eq!(back.merges, g.merges, "still merged as the match goes on");
    }

    /// A Monkey Bank's next interest counts from what was in it, and a deposit stays one.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_banks_interest_counts_from_the_cash_saved() {
        let mut g = fresh();
        let id = put(&mut g, "BananaFarm", [0, 3, 0], 200.0);
        let t = g.towers.iter().position(|t| t.id == id).unwrap();
        (g.towers[t].bank, g.towers[t].bank_deposited) = (1234.0, 200.0);
        let back = load(&g);
        let b = by_id(&back, id);
        assert_eq!((b.bank, b.bank_from, b.bank_deposited), (1234.0, 1234.0, 200.0));
    }

    /// A free tower that was used isn't given again by a load; one not used yet is.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn free_towers_are_given_once() {
        let start = |left: i32| {
            let mut g = fresh();
            g.free_towers = vec![("DartMonkey".into(), left)];
            g
        };
        for used in [true, false] {
            let mut g = start(1);
            put(&mut g, if used { "DartMonkey" } else { "TackShooter" }, [0, 0, 0], 200.0);
            let s = snapshot(&g, "test", "Medium", None, "fp");
            let mut b = start(1);
            restore(&mut b, &s).unwrap();
            assert_eq!(b.free_towers, vec![("DartMonkey".to_string(), !used as i32)], "used {used}");
        }
    }

    /// A plane flies on from where it was, on its path, without another take-off.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn planes_fly_on() {
        let mut g = fresh();
        let id = put(&mut g, "MonkeyAce", [0, 0, 0], 320.0);
        let heli = put(&mut g, "HeliPilot", [0, 0, 0], 200.0);
        for _ in 0..400 {
            g.step();
        }
        let mut back = load(&g);
        let near = |a: &Game, b: &Game, id: u64, by: f32| {
            let (p, q) = (by_id(a, id).air.as_ref().unwrap(), by_id(b, id).air.as_ref().unwrap());
            assert!((p.pos[0] - q.pos[0]).abs() < by && (p.pos[1] - q.pos[1]).abs() < by, "{:?} / {:?}", p.pos, q.pos);
        };
        assert!(!by_id(&back, id).air.as_ref().unwrap().pm_takeoff);
        (near(&g, &back, id, 0.001), near(&g, &back, heli, 0.001));
        for _ in 0..300 {
            g.step();
            back.step();
        }
        near(&g, &back, id, 2.5);
    }
}
