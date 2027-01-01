//! Corvus's spellbook (CorvusSpellbook prefab, CorvusSpellbookUi / CorvusSpellbookSpellUi):
//! TowerSelectionMenu's secondary menu, shown over the upgrade menu by TSMThemeCorvus's "Spells"
//! button, like Geraldo's shop (it shares its layout and its item-state controller). One card per
//! spell with its icon and Mana cost; a click selects it (name, description and "Unlock at level"
//! in the info panel), Cast activates an available spell and Dismiss ends an active one.
//!
//! What a spell shows comes from the simulation's view of it (game::corvus::SpellView: its state
//! and whether a cast acts now); the book adds only the order and the look.

use crate::game::corvus::{SpellState, SpellView, CORVUS_MANA_MAX};
use crate::game::Game;
use crate::hud::{Action, Hud};
use crate::uitree::{draw_tree, Ctx, Node, R};
use macroquad::prelude::*;
use std::path::Path;

const ROOT: &str = "Animated";
const GRID: &str = "Animated/Shop/Viewport/ItemGroup";
const INFO: &str = "Animated/Info";
const TOP: &str = "Animated/Top";
/// TowerSelectionMenu's secondary menu container: the upgrade menu's TowerElements.
const CONTAINER: &str = "Ratio/Scaler/TowerElements";
/// The spell card's root in the runtime clips' paths.
const CARD_PATH: &str = "CorvusSpellbook/Animated/Shop/Viewport/ItemGroup/ShopItem/";
/// The card's ButtonState (CorvusSpellbookSpellUi.UpdateUi, VERIFIED-DECOMP @0x180ecb640): 0 below
/// the spell's unlock level, else 3 when CorvusSpellStatus.canSpellBeCast is false, 2 while it is
/// active, 1 castable. SpellbookItemStatesOverride overrides GeraldoShopItemStates, whose states
/// these are by number.
const ITEM_CLIPS: [&str; 6] = ["SpellbookItemLocked", "SpellbookItemItemAvailable", "SpellbookItemCantAfford",
    "SpellbookItemUnavailable", "SpellbookItemMaxUsed", "SpellbookItemRestricted"];
/// CorvusSpellType.Nourishment: its card shows the Mana it would take (all of it).
const NOURISHMENT: u8 = 14;

/// CheckForNewSpells' order (VERIFIED-DECOMP @0x180ecc3a0 and its OrderBy key <>c.b__60_0
/// @0x180ee2550, a stable sort by CorvusSpellType group): Aggression / Malevolence / Spear / Storm
/// first, then Ancestral Might, Frostbound, Ember, Overload, Repel, Haste, Echo and Trample, then
/// Recovery, Soul Barrier, Nourishment and Vision; within a group, the model's order.
pub fn book_order(mut spells: Vec<SpellView>) -> Vec<SpellView> {
    let group = |k: u8| match k {
        0..=3 => 0,
        4 | 7..=13 => 1,
        5 | 6 | 14 | 15 => 2,
        _ => 3,
    };
    spells.sort_by_key(|s| group(s.id));
    spells
}

/// The card's ButtonState (CorvusSpellbookSpellUi.UpdateUi, VERIFIED-DECOMP @0x180ecb640): 0
/// locked, 2 active, 1 castable, else 3 (GetCorvusSpellStatus.canSpellBeCast false).
pub fn button_state(sp: &SpellView) -> u8 {
    match sp.state {
        SpellState::Locked => 0,
        SpellState::Active => 2,
        _ if sp.castable => 1,
        _ => 3,
    }
}

pub struct Spellbook {
    node: Option<Node>,
    card: Option<Node>,
    /// The spell (kind) in the info panel.
    selected: Option<u8>,
    /// Spells (kinds) of the cards, in order.
    shown: Vec<u8>,
    /// Shown by the theme's Spells button, for the Corvus tower `open_for`.
    pub open: bool,
    pub open_for: Option<u64>,
    /// When `open` last changed (CorvusSpellbookOpen / CorvusSpellbookClose playing).
    changed: Option<f64>,
    runtime: serde_json::Value,
    item_runtime: serde_json::Value,
    /// Each card's state and when it entered it.
    states: Vec<(u8, f64)>,
}

impl Spellbook {
    pub fn load(prefabs: &Path) -> Self {
        let mut node = Node::load(&prefabs.join("CorvusSpellbook.json"));
        let card = node.as_mut().and_then(|n| {
            let g = n.find_mut(GRID)?;
            let c = g.children.first().cloned();
            g.children.clear();
            c
        });
        let mut runtime: serde_json::Value = std::fs::read_to_string(prefabs.join("../runtime/CorvusSpellbook.json")).ok()
            .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let mut item_runtime = runtime.clone();
        for (data, prefix) in [(&mut runtime, "CorvusSpellbook/"), (&mut item_runtime, CARD_PATH)] {
            for animator in data.get_mut("animators").and_then(|a| a.as_array_mut()).into_iter().flatten() {
                for clip in animator.get_mut("clips").and_then(|c| c.as_array_mut()).into_iter().flatten() {
                    for binding in clip.get_mut("bindings").and_then(|b| b.as_array_mut()).into_iter().flatten() {
                        if let Some(path) = binding["path"].as_str().and_then(|p| p.strip_prefix(prefix)) {
                            binding["path"] = path.to_owned().into();
                        }
                    }
                }
            }
        }
        if let Some(n) = &mut node {
            crate::frontend::apply_animation(n, &runtime, "CorvusSpellbookOverride", "CorvusSpellbookCloseIdle", None);
        }
        Self { node, card, selected: None, shown: Vec::new(), open: false, open_for: None, changed: None,
            runtime, item_runtime, states: Vec::new() }
    }

    /// Shows / hides the book (ShowSecondarySelectionMenu / HideSecondarySelectionMenu).
    pub fn set_open(&mut self, open: bool) {
        if open != self.open {
            self.open = open;
            self.changed = Some(get_time());
        }
    }

    /// The spell (CorvusSpellType) in the info panel (autotests).
    pub fn pick(&mut self, kind: Option<u8>) {
        self.selected = kind;
    }

    pub fn covers(&self, p: Vec2) -> bool {
        self.open && self.open_for.is_some()
            && self.node.as_ref().is_some_and(|n| n.active && n.rect(ROOT).is_some_and(|r| r.contains(p)))
    }

}

impl Hud {
    pub fn spellbook_blocks(&self, p: Vec2) -> bool {
        self.spellbook.node.as_ref().is_some_and(|n| n.active && n.rect(ROOT).is_some_and(|r| r.contains(p)))
    }

    /// Corvus's spellbook panel; clicks go to `out`.
    pub(crate) fn draw_spellbook(&mut self, game: &Game, selected: Option<usize>, canvas_h: f32, s: f32, out: &mut Vec<Action>) {
        // (Only for the selected Corvus, while his Spells button has it shown; another selection
        // starts with it hidden.)
        let cid = selected.filter(|&t| game.is_corvus(t)).map(|t| game.towers[t].id);
        let book = &mut self.spellbook;
        if cid != book.open_for {
            book.open = false;
            book.changed = None;
            book.open_for = cid;
        }
        let container = self.tsm.find(CONTAINER).filter(|_| self.tsm.active).map(|c| c.screen);
        let shown = selected.filter(|_| cid.is_some() && (book.open || book.changed.is_some()));
        let Some(n) = book.node.as_mut() else { return };
        let (Some(t), Some(c), Some(id)) = (shown, container, cid) else {
            n.active = false;
            return;
        };
        n.active = true;
        let parent = R { min: vec2(c.x / s, canvas_h - (c.y + c.h) / s), size: vec2(c.w / s, c.h / s) };
        let clip = if book.open { "CorvusSpellbookOpen" } else { "CorvusSpellbookClose" };
        let elapsed = book.changed.map(|t| (get_time() - t) as f32);
        if crate::frontend::apply_animation(n, &book.runtime, "CorvusSpellbookOverride", clip, elapsed) {
            book.changed = None;
        }
        if !book.open && book.changed.is_none() {
            n.active = false;
            return;
        }

        let loc = &self.menus.loc;
        let text = |k: &str| loc.get(k).cloned();
        let level = game.towers[t].tiers[0] as u32;
        let mana = game.corvus_mana(id).max(0);
        n.set_text(&format!("{TOP}/ShopTitle"), &text("Spellbook").unwrap_or_else(|| "Spellbook".into()));
        // UpdateCorvusXp (VERIFIED-DECOMP @0x180ece540): "Level" + " " + level; the bar is the
        // hero's relative XP, clamped to 0..1.
        n.set_text(&format!("{TOP}/UpgradeText"), &format!("{} {level}", text("Level").unwrap_or_else(|| "Level".into())));
        let frac = game.hero_progress(t).map_or(1.0, |(left, cost)| if cost > 0.0 { 1.0 - left / cost } else { 1.0 });
        if let Some(img) = n.find_mut(&format!("{TOP}/UpgradeBar/Bar")).and_then(|b| b.img.as_mut()) {
            img.fill_method = 0;
            img.fill_amount = frac.clamp(0.0, 1.0);
        }
        // UpdateCorvusMana (VERIFIED-DECOMP @0x180ece2d0): GetCorvusAvailableManaFraction on the
        // bar, GetCorvusAvailableManaString ("{0:N0}/{1:N0}" of the Mana and 800) as the text.
        if let Some(img) = n.find_mut(&format!("{TOP}/ManaPool/Bar")).and_then(|b| b.img.as_mut()) {
            img.fill_method = 0;
            img.fill_amount = (mana as f32 / CORVUS_MANA_MAX as f32).clamp(0.0, 1.0);
        }
        n.set_text(&format!("{TOP}/ManaPoolText"), &format!("{mana}/{CORVUS_MANA_MAX}"));
        n.set_active(&format!("{TOP}/GamepadCloseContainer"), false);

        // A card per spell, in the book's order (CheckForNewSpells).
        let spells = book_order(game.corvus_spells(t));
        let kinds: Vec<u8> = spells.iter().map(|s| s.id).collect();
        if kinds != book.shown {
            if let (Some(grid), Some(card)) = (n.find_mut(GRID), book.card.as_ref()) {
                grid.children = kinds.iter().map(|k| {
                    let mut c = card.clone();
                    c.name = format!("Spell{k}");
                    c.active = true;
                    c
                }).collect();
            }
            book.shown = kinds.clone();
            book.states = vec![(u8::MAX, 0.0); kinds.len()];
        }
        let now = get_time();
        let in_view = n.in_view("Animated/Shop/Viewport", mouse_position().into());
        let frac_of = |sp: &SpellView| if sp.total > 0.0 { (sp.left / sp.total).clamp(0.0, 1.0) } else { 0.0 };
        for (i, sp) in spells.iter().enumerate() {
            let card = format!("{GRID}/Spell{}", sp.id);
            let c = format!("{card}/Available");
            n.set_sprite(&format!("{c}/Icon"), Some(&sp.icon));
            // The cost: Nourishment's is all the Mana there is (UpdateUi), the others' their own.
            n.set_text(&format!("{c}/CostBanner/Cost"), &if sp.id == NOURISHMENT { mana } else { sp.cost }.to_string());
            let state = button_state(sp);
            let entry = &mut book.states[i];
            if entry.0 != state {
                *entry = (state, now);
            }
            let elapsed = Some((now - entry.1) as f32);
            if let Some(cn) = n.find_mut(&card) {
                crate::frontend::apply_animation(cn, &book.item_runtime, "SpellbookItemStatesOverride", ITEM_CLIPS[state as usize], elapsed);
            }
            // (UpdateUi: isActive shows while the spell is, its Timer filled by the time left;
            // CooldownObject while it cools down, filled by the cooldown left.)
            let active = sp.state == SpellState::Active;
            n.set_active(&format!("{card}/IsActive"), active);
            if let Some(img) = n.find_mut(&format!("{card}/IsActive/TimerObject/Timer")).and_then(|b| b.img.as_mut()) {
                img.fill_amount = frac_of(sp);
            }
            let cooling = sp.state == SpellState::Cooldown;
            n.set_active(&format!("{c}/CooldownObject"), cooling);
            if let Some(img) = n.find_mut(&format!("{c}/CooldownObject/Cooldown")).and_then(|b| b.img.as_mut()) {
                img.fill_amount = frac_of(sp);
            }
            n.set_active(&format!("{card}/Selected"), book.selected == Some(sp.id));
            if in_view && n.clicked(&card) {
                book.selected = Some(sp.id);
            }
            // CorvusSpellbookSpellUi.ActivateFromHotkey (@0x180ecb080): selected, and cast (or ended, while it is on) when it can be.
            if self.inventory_key == Some(i) {
                book.selected = Some(sp.id);
                if sp.castable {
                    out.push(Action::CorvusSpell(sp.id));
                }
            }
        }
        // IsCorvusManaDraining: while a spell with an upkeep is on.
        n.set_active(&format!("{TOP}/ManaDraining"), spells.iter().any(|sp| sp.continuous && sp.state == SpellState::Active));

        // The info panel (UpdateDescription @0x180ece980, UpdateCastButton @0x180ecdf20,
        // UpdateDeactivateButton @0x180ece700).
        let sel = book.selected.and_then(|k| spells.iter().find(|s| s.id == k));
        n.set_active(INFO, sel.is_some());
        if let Some(sp) = sel {
            n.set_text(&format!("{INFO}/ShopItemName"), &text(&format!("{} name", sp.name)).unwrap_or_else(|| crate::spaced(&sp.name)));
            n.set_text(&format!("{INFO}/ShopItemDescription"), &crate::geraldo_shop::level_desc(loc, &sp.name, level).0);
            // Locked: "Unlock at level {0}" with the spell's level.
            let locked = sp.state == SpellState::Locked;
            n.set_active(&format!("{INFO}/LockedText"), locked);
            if locked {
                let f = text("Unlock at level").unwrap_or_else(|| "Unlock at level {0}".into());
                n.set_text(&format!("{INFO}/LockedText"), &f.replace("{0}", &sp.level.to_string()));
            }
            // Cast: the selected spell can be cast now; Dismiss: it is on and casting it again ends it.
            let cast = sp.castable && sp.state != SpellState::Active;
            let dismiss = sp.castable && sp.state == SpellState::Active;
            n.set_active(&format!("{INFO}/ActivateButton"), cast);
            n.set_text(&format!("{INFO}/ActivateButton/Text"), &text("Cast").unwrap_or_else(|| "Cast".into()));
            n.set_active(&format!("{INFO}/DeactivateButton"), dismiss);
            n.set_text(&format!("{INFO}/DeactivateButton/Text"), &text("Dismiss").unwrap_or_else(|| "Dismiss".into()));
            // (The Jewels are the gamepad's button prompts.)
            n.set_active(&format!("{INFO}/ActivateButton/Jewel"), false);
            n.set_active(&format!("{INFO}/DeactivateButton/Jewel"), false);
            if (cast && n.clicked(&format!("{INFO}/ActivateButton"))) || (dismiss && n.clicked(&format!("{INFO}/DeactivateButton"))) {
                out.push(Action::CorvusSpell(sp.id));
            }
        }
        let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h, clip: None };
        draw_tree(n, parent, &mut ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sp(id: u8, state: SpellState, castable: bool) -> SpellView {
        SpellView { id, name: format!("S{id}"), icon: String::new(), level: 1, cost: 10, upkeep: 0, continuous: id <= 3,
            state, castable, left: 0.0, total: 0.0 }
    }

    #[test]
    fn the_book_groups_spells_and_keeps_the_models_order_within_a_group() {
        // (58.2's level-20 model order: Spear, Nourishment, Repel, Echo, Haste, Soul Barrier,
        // Trample, Frostbound, Aggression, Vision, Ember, Malevolence, Ancestral Might, Storm,
        // Recovery, Overload.)
        let model = [2, 14, 10, 12, 11, 6, 13, 7, 0, 15, 8, 1, 4, 3, 5, 9].map(|k| sp(k, SpellState::Ready, true)).to_vec();
        let kinds: Vec<u8> = book_order(model).iter().map(|s| s.id).collect();
        assert_eq!(kinds, vec![2, 0, 1, 3, 10, 12, 11, 13, 7, 8, 4, 9, 14, 6, 15, 5]);
    }

    #[test]
    fn button_states_follow_the_spells_view() {
        assert_eq!(button_state(&sp(2, SpellState::Locked, false)), 0);
        assert_eq!(button_state(&sp(2, SpellState::Ready, true)), 1);
        assert_eq!(button_state(&sp(2, SpellState::Active, true)), 2);
        for st in [SpellState::Cooldown, SpellState::Recovery, SpellState::NoMana, SpellState::Unavailable] {
            assert_eq!(button_state(&sp(4, st, false)), 3);
        }
    }

    #[test]
    fn without_files_the_book_is_empty_and_covers_nothing() {
        let b = Spellbook::load(Path::new("no/such/dir"));
        assert!(b.node.is_none() && b.card.is_none());
        assert!(!b.covers(vec2(0.0, 0.0)));
    }
}
