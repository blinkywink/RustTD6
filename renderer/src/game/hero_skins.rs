//! A hero's skin on its tower: its models with every look the skin swaps.
//!
//! CosmeticHelper.ApplyTowerSkinToTowerModel (VERIFIED-DECOMP 58.2 @0x18139e270) changes the hero's own TowerModel before it is placed:
//! its displays, those of its shots, effects and the towers it makes, its portraits and icons. Here a copy of the hero's tiers has the
//! names swapped (`rrbtd6_snap::renamed`: every text but the ids a step goes by), and `Game::tier_plain` gives a skinned hero that copy.
//! Looks only: the numbers are the same ones, a saved state and a checksum leave the copy out.
use super::{Game, Tower};
use crate::data::{GeraldoItem, Tier, TowerTiers};
use std::collections::HashMap;

/// What one skin swaps (game/hero_skins.json, tools/assets/export_hero_skins.py).
#[derive(serde::Deserialize, Clone, Default)]
#[serde(default)]
pub struct Swaps {
    /// A level's model folder (models/<Hero>/tiers).
    pub models: HashMap<String, String>,
    /// Effects, sub-towers, air units.
    pub names: HashMap<String, String>,
    /// Shots.
    pub guids: HashMap<String, String>,
    pub sprites: HashMap<String, String>,
    /// SwapOverlayContainer: a bloon overlay's class.
    pub overlays: HashMap<String, String>,
}
pub type Skins = HashMap<String, HashMap<String, Swaps>>;

/// `Skins` of the installed data (empty before the setup step that makes it).
pub fn load(root: &std::path::Path) -> Skins {
    std::fs::read(root.join("game/hero_skins.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// A hero with a skin on: `slot` its player's (None: single player).
#[derive(Clone)]
pub struct Worn {
    pub(super) slot: Option<u8>,
    def: usize,
    pub skin: String,
    pub swaps: std::sync::Arc<Swaps>,
    tiers: std::sync::Arc<TowerTiers>,
    /// Geraldo's items (empty: another hero).
    pub(super) items: std::sync::Arc<Vec<GeraldoItem>>,
}

impl Worn {
    pub(super) fn tier(&self, tiers: [u8; 3]) -> Option<&std::sync::Arc<Tier>> {
        self.tiers.by_tiers(tiers)
    }
}

impl Game {
    /// Player `slot`'s `hero` looks like `skin` from now on (None: its default one).
    pub fn wear_skin(&mut self, slot: Option<u8>, hero: Option<&str>, skin: Option<&str>, skins: &Skins) {
        self.worn.retain(|w| w.slot != slot);
        self.wear_new(slot, hero, skin, skins);
        self.redress();
    }

    fn wear_new(&mut self, slot: Option<u8>, hero: Option<&str>, skin: Option<&str>, skins: &Skins) {
        let Some((hero, skin)) = hero.zip(skin) else { return };
        let Some(swaps) = skins.get(hero).and_then(|h| h.get(skin)) else { return };
        let Some(def) = self.tower_defs.iter().position(|(n, _)| n == hero) else { return };
        let Some(plain) = self.tower_tiers[def].as_ref() else { return };
        // (A name both of a level's model and of an effect or sub-tower is the latter's in the tiers.)
        let names: HashMap<String, String> = [&swaps.models, &swaps.sprites, &swaps.overlays, &swaps.guids, &swaps.names].into_iter().flatten().map(|(a, b)| (a.clone(), b.clone())).collect();
        let items = if hero == "Geraldo" { self.geraldo_items.to_vec() } else { Vec::new() };
        match rrbtd6_snap::renamed(plain, &names).and_then(|t| Ok((t, rrbtd6_snap::renamed(&items, &names)?))) {
            Ok((tiers, items)) => self.worn.push(Worn { slot, def, skin: skin.to_owned(), swaps: swaps.clone().into(), tiers: tiers.into(), items: items.into() }),
            Err(e) => eprintln!("hero skin {skin}: {e}"),
        }
    }

    /// `wear_skin` beside the skins already worn (the pictures of several heroes at once).
    pub fn wear_too(&mut self, hero: &str, skin: &str, skins: &Skins) {
        let kept = std::mem::take(&mut self.worn);
        self.wear_skin(None, Some(hero), Some(skin), skins);
        self.worn.extend(kept);
    }

    /// The skin on tower `tw` itself (none on what it makes).
    pub fn worn(&self, tw: &Tower) -> Option<&Worn> {
        if self.worn.is_empty() || tw.sub.is_some() || !self.worn.iter().any(|w| w.def == tw.def) {
            return None;
        }
        let slot = if self.coop_wallets.is_some() { Some(self.cash_owner(tw.id)?) } else { None };
        self.worn.iter().find(|w| w.def == tw.def && w.slot == slot)
    }

    /// The skin on this player's own tower type `def`, in hand.
    pub fn worn_in_hand(&self, def: usize) -> Option<&Worn> {
        let slot = self.coop_wallets.as_ref().and(self.coop_view);
        self.worn.iter().find(|w| w.def == def && w.slot == slot)
    }

    /// The class of bloon overlay `overlay` as tower `id` puts it on (its maker's, for what a hero made).
    pub fn worn_overlay<'a>(&'a self, mut id: u64, overlay: &'a str) -> &'a str {
        if self.worn.is_empty() {
            return overlay;
        }
        // (A bloon Syphon Funding has taken: its mutator names no tower, the cash model is the first that has one.)
        if id == 0 {
            id = (0..self.towers.len()).find(|&t| self.tier(t).is_some_and(|r| r.syphon_model.is_some())).map_or(0, |t| self.towers[t].id);
        }
        while let Some(tw) = self.towers.iter().find(|t| t.id == id) {
            match &tw.sub {
                Some(s) => id = s.parent,
                None => return self.worn(tw).and_then(|w| w.swaps.overlays.get(overlay)).map_or(overlay, |o| o.as_str()),
            }
        }
        overlay
    }

    /// The skin id of tower `t`'s hero, its owner's in co-op.
    pub fn skin_of(&self, t: usize) -> Option<&str> {
        let tw = self.towers.get(t)?;
        self.worn(tw).map(|w| &*w.skin).or(self.hero_skin.as_deref().filter(|_| self.coop_wallets.is_none()))
    }

    /// Tower `t`'s own tier whatever form it wears, in its looks.
    pub(super) fn level_tier(&self, t: usize) -> Option<&std::sync::Arc<Tier>> {
        let tw = self.towers.get(t)?;
        self.tier_as(tw, tw.tiers)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests_support::{game, place_near};
    use super::super::DetMath;
    use super::*;

    const ARROW: &str = "d17c2a5dd3eaea04492e47828050e554";

    fn skins() -> Skins {
        let one = |to: &str| Swaps {
            models: [("Quincy".to_string(), format!("{to}Quincy"))].into(),
            guids: [(ARROW.to_string(), format!("{to}Arrow"))].into(),
            sprites: (1..=20).map(|l| if l == 1 { String::new() } else { format!("Lvl{l}") }).map(|l| (format!("QuincyPortrait{l}"), format!("{to}Portrait{l}"))).collect(),
            ..Swaps::default()
        };
        [("Quincy".to_string(), [("CyberSkin".to_string(), one("Cyber")), ("WolfSkin".to_string(), one("Wolf"))].into())].into()
    }
    /// Every skin of the heroes menu (its id is what a pick saves and a co-op profile sends) has its looks under that same id.
    #[test]
    fn every_skin_of_the_menu_has_its_looks() {
        let Some(root) = std::env::var_os("RRBTD6_TEST_SKINS").map(std::path::PathBuf::from) else { return };
        let Ok(menu) = std::fs::read(root.join("ui/runtime/hero_data.json")) else { return };
        let menu: serde_json::Value = serde_json::from_slice(&menu).unwrap();
        let skins = load(&root);
        let (mut n, mut lost) = (0, vec![]);
        for (hero, h) in menu.as_object().unwrap() {
            for s in h["skins"].as_array().unwrap().iter().filter(|s| s["default"] != true) {
                n += 1;
                let id = s["id"].as_str().unwrap();
                if skins.get(hero).is_none_or(|h| !h.contains_key(id)) {
                    lost.push(format!("{hero} {id}"));
                }
            }
        }
        assert!(n > 0 && lost.is_empty(), "{n} skins, without looks: {lost:?}");
    }

    fn quincy(g: &Game) -> usize {
        g.tower_defs.iter().position(|(n, _)| n == "Quincy").unwrap()
    }
    /// (portrait, first shot) of tower `t`.
    fn look(g: &Game, t: usize) -> (String, String) {
        let tier = g.tier(t).unwrap();
        (tier.portrait.clone(), tier.attacks[0].weapons[0].projectile.display.clone().unwrap_or_default())
    }

    /// The skin picked shows from the first level on, after a level-up too, and goes with the next pick; what is in hand has it.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_picked_skin_is_worn_through_the_levels() {
        let (mut g, skins) = (game(), skins());
        let def = quincy(&g);
        let t = place_near(&mut g, def, 180.0);
        let plain = look(&g, t);
        assert!(plain.0.starts_with("QuincyPortrait"), "{plain:?}");
        g.wear_skin(None, Some("Quincy"), Some("CyberSkin"), &skins);
        assert_eq!(look(&g, t), ("CyberPortrait".into(), "CyberArrow".into()));
        assert_eq!(g.worn_in_hand(def).unwrap().skin, "CyberSkin");
        g.towers[t].tiers[0] = 10;
        assert!(look(&g, t).0.starts_with("CyberPortraitLvl"), "{:?}", look(&g, t));
        assert_eq!(look(&g, t), (g.tier_arc(t).unwrap().portrait.clone(), "CyberArrow".into()));
        g.wear_skin(None, Some("Quincy"), None, &skins);
        g.towers[t].tiers[0] = 1;
        assert_eq!(look(&g, t), plain);
    }

    /// Two players' Quincys in different skins, a third in none, and each player's own in hand.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn each_player_has_their_own_skin() {
        let (mut g, skins) = (game(), skins());
        let def = quincy(&g);
        // (One hero a player: darts placed, made Quincys.)
        let dart = g.tower_defs.iter().position(|(n, _)| n == "DartMonkey").unwrap();
        let ids: Vec<u64> = [180.0, 330.0, 480.0].map(|d| {
            let t = place_near(&mut g, dart, d);
            (g.towers[t].def, g.towers[t].tiers) = (def, [1, 0, 0]);
            g.towers[t].id
        }).into();
        g.coop_init_cash(vec![0, 1, 2]).unwrap();
        for (slot, id) in ids.iter().enumerate() {
            g.coop_wallets.as_mut().unwrap().owners.insert(*id, slot as u8);
        }
        g.wear_skin(Some(0), Some("Quincy"), Some("CyberSkin"), &skins);
        g.wear_skin(Some(1), Some("Quincy"), Some("WolfSkin"), &skins);
        g.wear_skin(Some(2), Some("Quincy"), None, &skins);
        let shots: Vec<_> = ids.iter().map(|id| { let t = g.towers.iter().position(|t| t.id == *id).unwrap(); look(&g, t).1 }).collect();
        assert_eq!(shots, ["CyberArrow", "WolfArrow", ARROW]);
        g.coop_view = Some(1);
        assert_eq!(g.worn_in_hand(def).unwrap().skin, "WolfSkin");
        g.coop_view = Some(2);
        assert!(g.worn_in_hand(def).is_none());
    }

    /// Looks only: a match with a skin plays out as the same one without, and a saved state is the same bytes.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn a_skin_changes_nothing_in_the_match() {
        // (Every skin of the installed data, or of RRBTD6_TEST_SKINS, when it has them, else the two above.)
        let root = std::env::var("RRBTD6_TEST_SKINS").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../local_extracted").into());
        let real = load(std::path::Path::new(&root));
        let skins = if real.is_empty() { skins() } else { real };
        let play = |hero: &str, skin: Option<&str>| {
            let mut g = game();
            g.freeplay_seed = 7;
            g.wear_skin(None, Some(hero), skin, &skins);
            assert_eq!(g.worn.is_empty(), skin.is_none());
            let def = g.tower_defs.iter().position(|(n, _)| n == hero).unwrap();
            let Some(p) = (0..60).map(|k| g.track.pos(20.0 * k as f32)).flat_map(|c| (0..24).map(move |k| k as f32 / 24.0 * std::f32::consts::TAU)
                .flat_map(move |a| [24.0f32, 44.0, 74.0].map(|r| [c[0] + r * a.dcos(), c[1] + r * a.dsin()]))).find(|&p| g.can_place(def, p)) else { return None };
            assert!(g.place(def, p));
            let t = g.towers.iter().position(|t| t.def == def).unwrap();
            let mut all = Vec::new();
            for level in [1, 10, 20] {
                g.towers[t].tiers[0] = level;
                g.debug_spawn("Zebra", 40, 0.0);
                for _ in 0..400 {
                    g.step();
                }
                all.push((g.coop_digest(), g.popped));
            }
            Some(all)
        };
        for (hero, of) in &skins {
            let plain = play(hero, None);
            for skin in of.keys() {
                assert_eq!(play(hero, Some(skin)), plain, "{skin}");
            }
        }
    }

    /// The bloons a scenario sends in wear the Trophy Store's looks (pictures of real trophy_1_blimps_01), as a round's do.
    #[test]
    #[cfg_attr(not(rrbtd6_game_data), ignore = "needs local_extracted/game/game.json (run setup)")]
    fn scripted_bloons_take_looks() {
        let mut g = game();
        assert!(g.debug_spawn("Moab", 2, 0.0));
        assert!(g.bloons.iter().all(|b| b.look == Some(0)));
    }
}
