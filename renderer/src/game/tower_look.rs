//! What a tower's picture shows besides its model, from the game's own behaviours. Display only.
use super::*;

impl Game {
    /// The sub-towers that show with tower `t` while it is selected or pressed on: each gets the white
    /// outline and its own range circle (VERIFIED-DISASM DrawSubtowerRangeCircle.GetAdditionalDisplayMeshes'
    /// MoveNext 58.2 @0x18104e630: GetChildTowers, Hilight, RangeMesh of the child's attack range; its model is on every
    /// Mermonkey with 4 or 5 of the bottom path: the Trance Totem).
    pub fn circle_children(&self, t: usize) -> Vec<usize> {
        let Some(tw) = self.towers.get(t) else { return Vec::new() };
        if tw.tiers[2] < 4 || tw.sub.is_some() || self.tower_defs[tw.def].0 != "Mermonkey" {
            return Vec::new();
        }
        (0..self.towers.len()).filter(|&c| self.towers[c].sub.as_ref().is_some_and(|s| s.parent == tw.id)).collect()
    }

    /// How much lower a tower placed on water is drawn (VERIFIED-DECOMP PlacementAreaTypeHeightSetting.OnPlace 58.2
    /// @0x1810dc370: DisplayBehavior's offset is waterHeight, -5, on water and landHeight, 0, on land). Only Pat Fusty
    /// has the model, on level 1, where every one is placed; nothing sets the offset again.
    pub fn water_drop(&self, t: usize) -> f32 {
        let pat = self.towers.get(t).is_some_and(|tw| tw.sub.is_none() && self.tower_defs[tw.def].0 == "PatFusty");
        if pat && self.placed_on_water(t) { 5.0 } else { 0.0 }
    }
}

#[cfg(all(test, rrbtd6_game_data))]
mod tests {
    use super::*;
    use crate::game::tests_support::{game, place_near};

    #[test]
    fn a_selected_mermonkey_shows_its_totems_circle() {
        let mut g = game();
        g.cash = 1e6;
        let def = g.tower_defs.iter().position(|(n, _)| n == "Mermonkey").unwrap();
        let t = place_near(&mut g, def, 300.0);
        let id = g.towers[t].id;
        for _ in 0..3 {
            assert!(g.upgrade(t, 2));
        }
        for _ in 0..5 { g.step(); }
        assert!(g.circle_children(t).is_empty(), "none before 0-0-4");
        assert!(g.upgrade(t, 2));
        for _ in 0..5 { g.step(); }
        let t = g.towers.iter().position(|x| x.id == id).unwrap();
        let c = g.circle_children(t);
        assert_eq!(c.len(), 1, "one Trance Totem");
        assert_eq!(g.towers[c[0]].sub.as_ref().unwrap().parent, id);
        assert!(g.range(c[0]) > 0.0 && g.circle_children(c[0]).is_empty());
    }

    #[test]
    fn a_silas_shot_sounds_once_after_its_wait() {
        let mut g = game();
        g.cash = 1e6;
        let def = g.tower_defs.iter().position(|(n, _)| n == "Silas").unwrap();
        place_near(&mut g, def, 300.0);
        g.start_round();
        let (mut sounds, mut left) = (0, std::collections::HashSet::new());
        for _ in 0..1500 {
            g.step();
            sounds += g.sfx.drain(..).filter(|s| s.name.starts_with("AttackIce0")).count();
            left.extend(g.projectiles.iter().filter(|p| p.silas.is_some_and(|s| s.0 >= 2)).map(|p| p.uid));
        }
        assert!(sounds > 0 && sounds <= left.len(), "{sounds} sounds, {} shots set off", left.len());
    }

    #[test]
    fn pat_fusty_stands_five_lower_on_water() {
        let mut g = game();
        let def = g.tower_defs.iter().position(|(n, _)| n == "PatFusty").unwrap();
        let t = place_near(&mut g, def, 300.0);
        assert_eq!(g.water_drop(t), 0.0, "on land");
        let water = crate::data::Area { kind: 1, id: 9999, ..g.areas[0].clone() };
        g.areas.push(water);
        let id = g.towers[t].id;
        g.area_of.insert(id, 9999);
        assert_eq!(g.water_drop(t), 5.0, "on water");
    }
}
