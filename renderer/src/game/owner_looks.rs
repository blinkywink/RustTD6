//! The Trophy Store looks on each player's towers and Powers: shots, effects and sounds.
//!
//! A tower gets its owner's items, never the viewer's: CosmeticHelper.ApplyCoopPlayerCosmeticsToTowerModel (VERIFIED-DECOMP 58.2
//! @0x18139c3a0, called by TowerManager.CreateTower @0x180e1f3d0 and UpgradeTower @0x180e26990) takes the plain model of another player's
//! tower and puts that player's items on it (ApplyCosmeticsToTowerModel @0x18139d310: the hero skin first, then the four kept changes),
//! ApplyCoopPlayerCosmeticsToPowerModel (@0x18139bf90, PowerManager.Activate @0x181277dd0) the same for a Power.
//! Here a copy of the tier with the names swapped (`rrbtd6_snap::renamed`), made the first time a tower stands on it. Looks only: a
//! saved state, the match's start and the checksum leave it out.
use super::{Game, Tower};
use crate::data::{ParagonDef, Proj, Tier};
use crate::trophy_cosmetics::{MatchLooks, TowerLooks};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

/// What one player's items swap on one tower type, and its tiers with that (by `TowerTiers::index`).
struct DefDress {
    names: HashMap<String, String>,
    tiers: Vec<OnceLock<Arc<Tier>>>,
}

/// The players' looks (`MatchLooks`) on this game's towers.
#[derive(Default)]
pub struct Dress {
    pub looks: Arc<MatchLooks>,
    /// By player (as in `looks`), then tower type.
    defs: Vec<Vec<Option<DefDress>>>,
}

fn swapped<T: rrbtd6_snap::Snap>(v: &T, names: &HashMap<String, String>) -> Option<T> {
    rrbtd6_snap::renamed(v, names).map_err(|e| eprintln!("trophy looks: {e}")).ok()
}

impl Game {
    /// Every player's looks from now on.
    pub fn wear_looks(&mut self, looks: Arc<MatchLooks>) {
        let defs = looks.players.iter().map(|(_, l)| (0..self.tower_defs.len()).map(|def| {
            let tiers = self.tower_tiers[def].as_ref()?.count();
            let names = l.names(&self.tower_defs[def].0, self.look_set(def));
            (!names.is_empty()).then(|| DefDress { names, tiers: (0..tiers).map(|_| OnceLock::new()).collect() })
        }).collect()).collect();
        self.dress = Arc::new(Dress { looks, defs });
    }

    /// The copies again (a hero's skin, which they are made from, has changed).
    pub(super) fn redress(&mut self) {
        if !self.dress.defs.is_empty() {
            self.wear_looks(self.dress.looks.clone());
        }
    }

    /// Tower type `def`'s set as the items name it (16: a hero).
    pub fn look_set(&self, def: usize) -> u32 {
        if self.hero_def(def).is_some() {
            return 16;
        }
        self.tower_tiers[def].as_ref().and_then(|tt| tt.by_tiers([0; 3]).or_else(|| tt.by_tiers([1, 0, 0]))).map_or(0, |t| t.set)
    }

    /// Whose looks tower `id` wears (its place in `MatchLooks::players`): its owner's, its maker's for what a tower made.
    pub fn look_of(&self, id: u64) -> Option<usize> {
        if self.dress.looks.players.is_empty() {
            return None;
        }
        let slot = if self.coop_wallets.is_some() { Some(self.cash_owner(id)?) } else { None };
        self.look_at(slot)
    }

    fn look_at(&self, slot: Option<u8>) -> Option<usize> {
        self.dress.looks.players.iter().position(|p| p.0 == slot)
    }

    /// The same for what this player holds.
    pub fn look_in_hand(&self) -> Option<usize> {
        self.look_at(self.coop_wallets.as_ref().and(self.coop_view))
    }

    pub fn looks(&self, look: Option<usize>) -> Option<&TowerLooks> {
        self.dress.looks.players.get(look?).map(|p| &*p.1)
    }

    /// `base`, tower type `def`'s tier at `tiers`, in player `look`'s looks.
    fn dressed<'a>(&'a self, look: Option<usize>, def: usize, tiers: [u8; 3], base: &'a Arc<Tier>) -> &'a Arc<Tier> {
        let kept = || {
            let d = self.dress.defs.get(look?)?.get(def)?.as_ref()?;
            let at = self.tower_tiers[def].as_ref()?.index(tiers)?;
            Some(d.tiers.get(at)?.get_or_init(|| swapped(&**base, &d.names).map_or_else(|| base.clone(), Arc::new)))
        };
        kept().unwrap_or(base)
    }

    /// The tier `tw` would show at `tiers`: its skin's and its owner's looks on.
    pub fn tier_as(&self, tw: &Tower, tiers: [u8; 3]) -> Option<&Arc<Tier>> {
        let plain = self.tower_tiers[tw.def].as_ref()?;
        let base = if self.worn.is_empty() { None } else { self.worn(tw).and_then(|w| w.tier(tiers)) }.or_else(|| plain.by_tiers(tiers))?;
        if self.dress.defs.is_empty() {
            return Some(base);
        }
        Some(self.dressed(self.look_of(tw.id), tw.def, tiers, base))
    }

    /// The Paragon tower `t` becomes, in its owner's looks.
    pub(super) fn paragon_dressed(&self, t: usize, plain: &ParagonDef) -> Option<ParagonDef> {
        let tw = &self.towers[t];
        let d = self.dress.defs.get(self.look_of(tw.id)?)?.get(tw.def)?.as_ref()?;
        swapped(plain, &d.names)
    }

    /// Power `id`'s projectile as the player using it now has it.
    pub(super) fn power_dressed(&self, id: &str, plain: Proj) -> Proj {
        let Some(skin) = self.looks(self.look_acting()).and_then(|l| l.powers.get(id)) else { return plain };
        let mut p = if skin.swaps.is_empty() { plain } else { swapped(&plain, &skin.swaps).unwrap_or(plain) };
        if let Some(piles) = skin.piles.as_ref().filter(|l| l.len() == p.pierce_sprites.len()) {
            p.pierce_sprites.clone_from(piles);
        }
        p
    }

    /// Power `id`'s behaviours (their effects and sounds), likewise. None: as they are.
    pub(super) fn power_behaviors_dressed(&self, id: &str, plain: &serde_json::Value) -> Option<serde_json::Value> {
        let skin = self.looks(self.look_acting())?.powers.get(id).filter(|s| !s.swaps.is_empty())?;
        let mut v = plain.clone();
        crate::trophy_cosmetics::rename(&mut v, &skin.swaps);
        Some(v)
    }

    fn look_acting(&self) -> Option<usize> {
        match &self.coop_wallets {
            Some(w) => self.look_at(Some(w.actor?)),
            None => self.look_at(None),
        }
    }
}

#[cfg(test)]
#[path = "owner_looks_tests.rs"]
mod tests;
