//! What a click on the map picks: Map.GetSelection, inlined in Simulation.GetSelection (58.2 @0x180bf3240). No collider and no mesh
//! has a part in it: everything is measured on the ground, by the tower's position. docs/dev/research/placement.md, "Selecting".
use super::*;

/// UnityToSimulation.GetSelection's radius (0x1843efc48), the same from every caller.
const PICK_RADIUS: f32 = 20.0;

/// An ISelectable (map editor props aside).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    Tower(usize),
    /// `Game::removeable_at`'s index.
    Removeable(usize),
    /// `Game::gizmo_at`'s.
    Gizmo(usize),
}

impl Game {
    /// VERIFIED-DECOMP P-PICKRADIUS: of what can be selected, the nearest wins (the earlier one at an equal distance), if no farther
    /// than 20 less the model's bonusSelectionRadius. Only Portable Lake Pro has one, 75: (20 - 75) squared makes that 55.
    /// - Distance to a tower (Map.GetDistanceFromSelectable @0x181298e90): from its position, footprint and size don't count; with
    ///   AirUnitModel.isAirUnitSelectable (only Rosalia) from her workshop's or her own, the nearer.
    /// - A removable or a machine whose area holds the point is at distance 0, so it goes before any tower but one
    ///   exactly there (recording popup_4_state_cracked_towers, `mapselect 120 TowerToSimulation`). A CustomRemoveable
    ///   (Mushroom Grotto's last) only counts when nothing else is there.
    /// - Nothing at all through an input-blocking area on top (Covered Garden's closed windows).
    /// - Never ignoreTowerForSelection models (planes, drones, Phoenixes) or while selection is blocked (P-SELECTBLOCKED).
    ///
    /// Recordings ctl_place_cash (a Dart picked from 16 away), ctl_place_quick (not from 32). RRBTD6_NO_PICKRADIUS: the first tower
    /// within its own radius + 4, before any removable.
    pub fn select_at(&self, p: [f32; 2]) -> Option<Pick> {
        if env_flag!("RRBTD6_NO_PICKRADIUS") {
            return self.tower_under(p).map(Pick::Tower)
                .or_else(|| self.removeable_at(p).map(Pick::Removeable))
                .or_else(|| self.gizmo_at(p).map(Pick::Gizmo));
        }
        if self.input_blocked_at(p) {
            return None;
        }
        let removeable = self.removeable_at(p);
        let custom = |i: usize| self.logic.def.removeables.get(i).is_some_and(|r| r.after_others);
        let on_tower = (0..self.towers.len()).any(|t| self.pick_distance(t, p).is_some_and(|(d, _)| d == 0.0));
        if let Some(i) = removeable.filter(|&i| !custom(i) && !on_tower) {
            return Some(Pick::Removeable(i));
        }
        if let Some(i) = self.gizmo_at(p) {
            return Some(Pick::Gizmo(i));
        }
        let mut best: Option<(usize, f32)> = None;
        for t in 0..self.towers.len() {
            let Some((d, reach)) = self.pick_distance(t, p) else { continue };
            if d <= reach * reach && best.is_none_or(|b| d < b.1) {
                best = Some((t, d));
            }
        }
        best.map(|b| Pick::Tower(b.0)).or(removeable.map(Pick::Removeable))
    }

    /// The tower a click there means, for what aims at towers (Overclock, Redeploy: GetSelection too).
    pub fn tower_at(&self, p: [f32; 2]) -> Option<usize> {
        match self.select_at(p) {
            Some(Pick::Tower(t)) => Some(t),
            _ => None,
        }
    }

    /// Tower `t`'s squared distance from `p` and how far it is picked from; None: it can't be (Map.CanSelect @0x181292190).
    fn pick_distance(&self, t: usize, p: [f32; 2]) -> Option<(f32, f32)> {
        let tw = &self.towers[t];
        let tier = self.tier(t);
        if self.selection_blocked(t) || tw.sub.as_ref().is_some_and(|s| !s.spec.selectable) || tier.is_some_and(|x| x.no_pick) {
            return None;
        }
        let from = |q: [f32; 2]| (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2);
        let mut d = from(tw.pos);
        if let Some(a) = tw.air.as_ref().filter(|_| tier.is_some_and(|x| x.pick_air)) {
            d = d.min(from(a.pos));
        }
        Some((d, PICK_RADIUS - tier.map_or(0.0, |x| x.pick_bonus)))
    }

    /// Map.GetAreaAtPoint @0x181297940: the first active area there (type 5 aside; the base land is last) is an isInputBlocking one.
    fn input_blocked_at(&self, p: [f32; 2]) -> bool {
        if !self.areas.iter().any(|a| a.is_input_blocking) {
            return false;
        }
        let base = self.areas.iter().position(|a| a.id == 0).unwrap_or(0);
        self.areas.iter().enumerate().filter(|(i, a)| *i != base && a.kind != 5 && !a.is_disabled)
            .find(|(_, a)| Self::in_area(p, a)).is_some_and(|(_, a)| a.is_input_blocking)
    }

    /// VERIFIED-DECOMP P-PICKPARENT: InputManager.SetSelected @0x180dbcc00 selects the parent of a Beast Handler's pet and of a
    /// SelectParentOnSelectedModel tower (the Trance Totem). None: the parent is gone, nothing changes. RRBTD6_NO_PICKPARENT.
    pub fn picked_owner(&self, t: usize) -> Option<usize> {
        match self.towers[t].sub.as_ref() {
            Some(s) if (s.spec.power.is_some() || s.spec.select_parent) && !env_flag!("RRBTD6_NO_PICKPARENT") =>
                self.towers.iter().position(|o| o.id == s.parent),
            _ => Some(t),
        }
    }

    /// The tower whose own circle (its radius + 4) holds `p`: the old pick, still Geraldo's items' (their check of the spot is not read).
    pub(crate) fn tower_under(&self, p: [f32; 2]) -> Option<usize> {
        self.towers.iter().enumerate().position(|(i, t)| {
            if self.selection_blocked(i) || t.sub.as_ref().is_some_and(|s| !s.spec.selectable) {
                return false;
            }
            let r = self.tower_defs[t.def].1.radius + 4.0;
            (t.pos[0] - p[0]).powi(2) + (t.pos[1] - p[1]).powi(2) <= r * r
        })
    }
}

#[cfg(test)]
#[cfg(rrbtd6_game_data)]
mod tests {
    use super::*;

    /// A map with `edit` made to the data first.
    fn game(map: &str, edit: impl Fn(&mut serde_json::Value, &mut serde_json::Value)) -> Game {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted");
        let read = |p: String| -> serde_json::Value { serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap() };
        let (mut d, mut m) = (read(format!("{root}/game/game.json")), read(format!("{root}/maps/{map}/map.json")));
        edit(&mut d, &mut m);
        let mut d: crate::data::GameData = serde_json::from_value(d).unwrap();
        d.map = serde_json::from_value(m).unwrap();
        let mut g = Game::new(d);
        g.cash = 1e9;
        g
    }

    /// Puts a tower down somewhere, then sets it where the test wants it.
    fn put(g: &mut Game, name: &str, tiers: [u8; 3], at: [f32; 2]) -> usize {
        let def = g.tower_defs.iter().position(|(x, _)| x == name).unwrap();
        let spot = (0..60).flat_map(|x| (0..46).map(move |y| [x as f32 * 5.0 - 147.0, y as f32 * 5.0 - 112.0])).find(|&p| g.can_place_tiered(def, tiers, p)).unwrap();
        assert!(g.place_tiered(def, spot, Some(tiers)), "{name}");
        let t = g.towers.iter().rposition(|t| t.sub.is_none()).unwrap();
        g.towers[t].pos = at;
        t
    }

    #[test]
    fn the_nearest_tower_within_20_is_picked_whatever_its_size() {
        let mut g = game("tutorial", |_, _| {});
        let a = put(&mut g, "DartMonkey", [0, 0, 0], [-112.8, 30.9]);
        // ctl_place_cash step 15: 16 to its right. ctl_place_quick step 14: 32.
        assert_eq!(g.select_at([-96.8, 30.9]), Some(Pick::Tower(a)));
        assert_eq!(g.select_at([-80.8, 30.9]), None);
        assert!(g.tower_at([-92.81, 30.9]).is_some() && g.tower_at([-92.7, 30.9]).is_none());
        // A big one is picked from no farther, and the nearer wins, not the earlier or the bigger.
        let big = put(&mut g, "SuperMonkey", [5, 0, 0], [-82.8, 30.9]);
        assert_eq!(g.tower_at([-82.8, 51.0]), None);
        assert_eq!(g.tower_at([-98.5, 30.9]), Some(a));
        assert_eq!(g.tower_at([-97.0, 30.9]), Some(big));
        g.towers[big].warcry = None;
        g.towers[a].redeploying = true;
        assert_eq!(g.tower_at([-98.5, 30.9]), Some(big), "a carried one is passed over");
    }

    #[test]
    fn the_models_bonus_and_a_flying_hero_are_picked_as_the_data_says() {
        let mut g = game("tutorial", |d, _| {
            let tt = &mut d["tower_tiers"];
            tt["DartMonkey"]["tiers"]["000"]["pick_bonus"] = 75.0.into();
            for t in tt["Rosalia"]["tiers"].as_object_mut().unwrap().values_mut() { t["pick_air"] = true.into(); }
            tt["TackShooter"]["tiers"]["000"]["no_pick"] = true.into();
        });
        let d = put(&mut g, "DartMonkey", [0, 0, 0], [0.0, 0.0]);
        assert_eq!((g.tower_at([54.9, 0.0]), g.tower_at([55.1, 0.0])), (Some(d), None), "(20 - 75) squared");
        g.towers[d].pos = [500.0, 500.0];
        let r = put(&mut g, "Rosalia", [1, 0, 0], [-100.0, 0.0]);
        g.towers[r].air.as_mut().expect("she flies").pos = [0.0, 0.0];
        assert_eq!([[-85.0, 0.0], [-50.0, 0.0], [15.0, 0.0]].map(|p| g.tower_at(p)), [Some(r), None, Some(r)], "at home, between, in the air");
        // An Ace only at its runway.
        let ace = put(&mut g, "MonkeyAce", [0, 0, 0], [0.0, 90.0]);
        g.towers[ace].air.as_mut().unwrap().pos = [100.0, -90.0];
        assert_eq!((g.tower_at([0.0, 90.0]), g.tower_at([100.0, -90.0])), (Some(ace), None));
        put(&mut g, "TackShooter", [0, 0, 0], [100.0, -90.0]);
        assert_eq!(g.tower_at([100.0, -90.0]), None);
    }

    #[test]
    fn a_removable_goes_before_a_tower_and_a_closed_window_lets_nothing_through() {
        let mut g = game("cracked", |_, _| {});
        let p = g.first_removeable_point().unwrap();
        put(&mut g, "DartMonkey", [0, 0, 0], [p[0] + 1.0, p[1]]);
        assert_eq!(g.select_at(p), Some(Pick::Removeable(0)));
        assert_eq!(g.tower_at(p), None);
        let mut g = game("coveredgarden", |_, m| for a in m["areas"].as_array_mut().unwrap() {
            if a["isInputBlocking"] == true { a["isDisabled"] = false.into(); }
        });
        let win = g.areas.iter().find(|a| a.is_input_blocking).expect("its windows").points.clone();
        let c = [win.iter().map(|q| q[0]).sum::<f32>() / win.len() as f32, win.iter().map(|q| q[1]).sum::<f32>() / win.len() as f32];
        let d = put(&mut g, "DartMonkey", [0, 0, 0], c);
        assert_eq!(g.select_at(c), None);
        let shut: Vec<usize> = (0..g.areas.len()).filter(|&i| g.areas[i].is_input_blocking).collect();
        for i in shut { g.areas[i].is_disabled = true; }
        assert_eq!(g.select_at(c), Some(Pick::Tower(d)), "open");
    }

    #[test]
    fn a_beast_selects_its_handler() {
        let mut g = game("tutorial", |_, _| {});
        let h = put(&mut g, "BeastHandler", [0, 0, 0], [-112.8, 30.9]);
        assert!(g.upgrade(h, 1), "a Microraptor");
        let pet = g.towers.iter().position(|t| t.sub.as_ref().is_some_and(|s| s.spec.power.is_some())).expect("its beast");
        assert_eq!((g.picked_owner(pet), g.picked_owner(h)), (Some(h), Some(h)));
        g.towers[pet].sub.as_mut().unwrap().parent = u64::MAX;
        assert_eq!(g.picked_owner(pet), None);
    }
}
