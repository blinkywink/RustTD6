//! The in-game Powers menu: the game's PowersMenu prefab (RightMenu.Powers.PowersMenu /
//! BasePowersMenu / StandardPowerButton), opened by the shop's PowersButton; and its Insta Monkeys: a
//! button for each tower the player has any of, after the Powers (InstaTowerGroupMenu), and the list of
//! that tower's tiers beside the menu (InstaTowersMenu). They aren't used up (DEVIATIONS.md), so there is
//! no count on them.

use crate::hud::Hud;
use crate::insta_collection::{sort_by_tier, usable};
use crate::uitree::{draw_tree, Ctx, Node, R};
use macroquad::prelude::*;
use serde_json::Value;
use std::path::{Path, PathBuf};

const UI: &str = "UIPowers";
const SORTER: &str = "UIPowers/Mask/Sorter";
/// StandardPowerButton.lockedColor (the prefab's value): the icon of a Power that can't be used.
const LOCKED: Color = Color::new(0.6886792, 0.6886792, 0.6886792, 0.47058824);
/// StandardInstaTowerGroupButton.lockedColor and StandardInstaTowerButton.lockedTextColor.
const GROUP_LOCKED: Color = Color::new(0.74117649, 0.8235294, 0.8784314, 0.47058824);
const TIERS_LOCKED: Color = Color::new(0.34509805, 0.34509805, 0.34509805, 1.0);
const INSTAS: &str = "UIPowers/InstaTowersMenu";
const INSTA_LIST: &str = "UIPowers/InstaTowersMenu/Scroll/Viewport/Content";
const SHOW_INSTAS: &str = "UIPowers/ShowInstaMonkeysButton";
const INSTAS_ONLY: &str = "UIPowers/Toggles/InstasOnlyToggle";
/// The slide of InstaTowersMenu's animator (SelectedInstaTowerMenu), in seconds.
const INSTA_SLIDE: f64 = 0.18333333730697632;

/// A tower with Insta Monkeys (InstaTowerGroupMenu.CreateInstaTowerGroups 58.2 @0x180e4f150: the model's tower order).
struct Group {
    def: usize,
    id: String,
    /// TowerModel.instaIcon by tiers ("205").
    icons: std::collections::HashMap<String, String>,
}

struct Item {
    id: String,
    /// GameModel.GetModdedPowers cost (store-only Powers: the clone's trophy price, as the
    /// Powers screen; DEVIATIONS.md), for SkuSettings.CanShowPower.
    cost: i64,
    store: bool,
    pro: bool,
    between_rounds: bool,
    /// Its game/powers.json behaviours (what using it does).
    behaviors: Value,
    /// Its icon sprite (the button's, and InGameObjects.powerIcon's while it is placed).
    icon: Option<String>,
}

pub struct PowersMenu {
    node: Option<Node>,
    tray: Option<Node>,
    pub(crate) tray_area: Option<R>,
    pub(crate) using_tray: bool,
    /// The data root (the profile's held Powers).
    root: PathBuf,
    runtime: Value,
    items: Vec<Item>,
    /// BasePowersMenu.open, and when it last opened or closed (the slide clip's start).
    pub open: bool,
    pub(crate) changed: Option<f64>,
    /// The bottom-bar (4:3) layout's clips were used for the last change.
    wide: bool,
    /// Sorter scroll (canvas units).
    scroll: f32,
    /// Filter toggle state: 0 all, 1 standard Powers only, 2 Pro Powers only, 3 Insta Monkeys only.
    filter: u8,
    groups: Vec<Group>,
    /// InstaTowerButton, the list's template.
    insta_button: Option<Node>,
    /// The tower whose list shows (an index into `groups`), and when the list last came or went.
    group: Option<usize>,
    group_at: Option<f64>,
    /// A tower's panel is open on the right, where the list goes.
    panel_right: bool,
    /// What the list was built for, its tiers in order, and its scroll.
    listed: (usize, Vec<[u8; 3]>),
    list_scroll: f32,
    /// Where the Insta Monkeys button scrolls to (verticalNormalizedPosition).
    scroll_to: Option<f32>,
    /// The Insta Monkey in hand (main.rs), shown selected.
    pub armed_insta: Option<(usize, [u8; 3])>,
    /// The Power in hand (main.rs), shown selected.
    pub armed: Option<String>,
    /// Whether it can be used under the cursor (main.rs: Game::power_ok).
    pub armed_ok: bool,
}

impl Item {
    /// Whether the player, holding `count`, can use it now (its icon is white).
    fn usable(&self, game: &crate::game::Game, count: u64) -> bool {
        count > 0 && !game.chimps() && game.power_allowed(&self.id) && (self.between_rounds || game.round_active)
    }
}

/// PowersMenu.SelectBase (VERIFIED-DECOMP @0x180e539d0): click3Sound, volume 0.75, after the button's own tick.
fn picked_sound() { crate::ui_sound::play("PowersMenu.click3Sound", 0.75, "PowersMenu.SelectBase"); }
/// PowersMenu.ToggleFilterPowers / ToggleFilterPowersPro / ToggleFilterInstas (@0x180e54570 / @0x180e54340 / @0x180e54150).
fn filter_sound() { crate::ui_sound::play("PowersMenu.tabSound", 1.0, "PowersMenu.ToggleFilter"); }

impl PowersMenu {
    pub fn load(prefabs: &Path, root: &Path) -> Self {
        let mut runtime: Value = std::fs::read_to_string(prefabs.join("../runtime/PowersMenu.json")).ok()
            .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        // The clips name paths from the prefab root.
        for animator in runtime["animators"].as_array_mut().into_iter().flatten() {
            for clip in animator["clips"].as_array_mut().into_iter().flatten() {
                for binding in clip["bindings"].as_array_mut().into_iter().flatten() {
                    if let Some(path) = binding["path"].as_str().and_then(|p| p.strip_prefix("PowersMenu/")) {
                        binding["path"] = path.to_owned().into();
                    }
                }
            }
        }
        let powers: Vec<Value> = std::fs::read_to_string(root.join("ui/runtime/powers.json")).ok()
            .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let rules: Value = std::fs::read_to_string(root.join("game/powers.json")).ok()
            .and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let mut items = Vec::new();
        let node = Node::load(&prefabs.join("PowersMenu.json")).map(|mut n| {
            for p in ["InstaTowerGroupsMenu", SHOW_INSTAS, INSTAS_ONLY, "UIPowers/Toggles/InstasOnlyToggle/On", "UIPowers/UnusedPowers",
                      "UIPowers/Toggles/PowersOnlyToggle/On", "UIPowers/Toggles/ProOnlyToggle/On"] {
                n.set_active(p, false);
            }
            let Some(template) = n.find(&format!("{SORTER}/PowerPurchaseButton")).cloned() else { return n };
            let mut buttons = Vec::new();
            // PowersMenu.RebuildPowers: a button per available Power, in GameModel order.
            // HYPOTHESIS P-POWERORDER: the order of ui/runtime/powers.json (orderPriority, as the
            // Powers screen); RebuildPowers wraps GetAvailablePowers in a generic call not yet named.
            for p in &powers {
                let id = p["id"].as_str().unwrap_or("").to_owned();
                let store = p["store"].as_str().is_some_and(|s| !s.is_empty());
                let mut cost = p["cost"].as_i64().unwrap_or(0);
                if cost == 0 && store {
                    cost = 375;
                }
                // BasePowersMenu.CreateTowerButton (@0x180abfb00) skips isHidden Powers.
                if p["hidden"] == true {
                    continue;
                }
                let mut b = template.clone();
                b.name = format!("Power{}", items.len());
                // An enabled Trophy Store Power skin's own icon (sprites/TrophyPowers).
                let skin_icon = crate::trophy_cosmetics::power_skins(root).get(&id).and_then(|s| s.icon.clone());
                b.set_sprite("Button/Icon", skin_icon.as_deref().or(p["icon"].as_str().and_then(|s| s.strip_suffix(".png"))));
                // StandardPowerButton.UpdateIcon (@0x180ae7110): bgPowerPro for a Pro Power, else
                // bgIAP when it has a storeNavigateToId, else bgPower.
                let pro = p["pro"] == true;
                b.set_active("Button/ProBg", pro);
                b.set_active("Button/StoreBg", !pro && store);
                b.set_active("Button/PowerBg", !pro && !store);
                b.set_active("Button/Selected", false);
                buttons.push(b);
                let between_rounds = rules[&id]["between_rounds"] == true;
                // (The same for every player: a skin's effects come from the user's items, game/owner_looks.rs.)
                let behaviors = rules[&id]["behaviors"].clone();
                let icon = p["icon"].as_str().and_then(|s| s.strip_suffix(".png")).map(str::to_owned);
                items.push(Item { id, cost, store, pro, between_rounds, behaviors, icon });
            }
            if let Some(sorter) = n.find_mut(SORTER) {
                sorter.children = buttons;
            }
            n
        });
        let mut menu = Self { node, tray:None, tray_area:None, using_tray:false, root: root.to_owned(), runtime, items, open: false, changed: None, wide: false, scroll: 0.0, filter: 0, armed: None, armed_ok: false,
            groups: Vec::new(), insta_button: None, group: None, group_at: None, panel_right: false, listed: (usize::MAX, Vec::new()), list_scroll: 0.0, scroll_to: None, armed_insta: None };
        if let Some(n) = &mut menu.node {
            crate::frontend::apply_animation(n, &menu.runtime, "PowersSlideOut", "PowersSlideOutIdle", None);
            crate::frontend::apply_animation(n, &menu.runtime, "SelectedInstaTowerMenu", "SlideInIdle", None);
        }
        menu
    }

    /// The towers' buttons for their Insta Monkeys, after the Powers.
    pub fn with_instas(mut self, game: &crate::game::Game) -> Self {
        let Some(n) = &mut self.node else { return self };
        let Some(template) = n.find("InstaTowerGroupsMenu/InstaTowerGroupButton").cloned() else { return self };
        self.insta_button = n.find(&format!("{INSTA_LIST}/InstaTowerButton")).cloned();
        if let Some(list) = n.find_mut(INSTA_LIST) {
            list.children.clear();
        }
        // (The list is placed by its scroll, as ScrollRect moves it.)
        if let Some(viewport) = n.find_mut(&format!("{INSTAS}/Scroll/Viewport")) {
            viewport.layout = None;
        }
        for s in game.shop.iter().filter(|s| !s.hero && !s.modded) {
            let Some(def) = game.tower_defs.iter().position(|(id, _)| *id == s.id) else { continue };
            let Some(tt) = game.tower_tiers[def].as_ref() else { continue };
            let icons: std::collections::HashMap<String, String> = tt.tiers.iter().filter(|(_, t)| !t.insta_icon.is_empty())
                .map(|(k, t)| (k.clone(), t.insta_icon.clone())).collect();
            let Some(icon) = icons.get("000") else { continue };
            let mut b = template.clone();
            b.name = format!("Insta{}", self.groups.len());
            b.active = false;
            b.set_active("SelectedImage", false);
            b.set_active("Button/PowerCountIcon", false);
            b.set_sprite("Button/Icon", Some(icon));
            if let Some(sorter) = n.find_mut(SORTER) {
                sorter.children.push(b);
            }
            self.groups.push(Group { def, id: s.id.clone(), icons });
        }
        self
    }

    /// The tower's Insta Monkeys the player has, as InstaTowersMenu.RebuildPowers lists them (58.2 @0x180e50b30,
    /// TowerComp @0x180e512e0).
    fn held(held: &std::collections::BTreeMap<String, Vec<crate::local_profile::InstaTower>>, group: &Group) -> Vec<[u8; 3]> {
        let mut tiers: Vec<[u8; 3]> = held.get(&group.id).into_iter().flatten().filter(|e| usable(e)).map(|e| e.tiers)
            .filter(|t| group.icons.contains_key(&format!("{}{}{}", t[0], t[1], t[2]))).collect();
        tiers.sort_by(sort_by_tier);
        tiers.dedup();
        tiers
    }

    /// Each frame, whether a tower's panel is open on the right: the list and the panel never lie over each other
    /// (docs/DEVIATIONS.md). One that opens closes the list at once; true when the list was opened over it, so that
    /// the panel closes.
    pub fn panel_on_right(&mut self, open: bool) -> bool {
        let opened = open && !std::mem::replace(&mut self.panel_right, open);
        if opened {
            (self.group, self.group_at) = (None, None);
        }
        open && self.group.is_some()
    }

    fn show_group(&mut self, group: Option<usize>) {
        // (Another tower while the list is out only changes what it lists: InstaTowersMenu.Show @0x180e51230.)
        if self.group.is_some() != group.is_some() {
            self.group_at = Some(get_time());
        }
        if group.is_some() && group != self.group {
            self.list_scroll = 0.0;
        }
        self.group = group;
    }

    /// The Insta Monkeys' part of the menu, before it is drawn: the towers' buttons, the button that goes to them,
    /// and the open tower's list. `powers`: how many Powers show.
    fn draw_instas(&mut self, game: &crate::game::Game, s: f32, powers: usize, out: &mut Vec<crate::hud::Action>) {
        let allowed = game.instas_allowed();
        let held = if allowed { crate::insta_collection::held(&self.root) } else { Default::default() };
        if !self.open || !allowed || matches!(self.filter, 1 | 2) {
            self.show_group(None);
        }
        let m: Vec2 = mouse_position().into();
        let Some(n) = &mut self.node else { return };
        n.set_active(INSTAS_ONLY, allowed);
        n.set_active(&format!("{INSTAS_ONLY}/On"), self.filter == 3);
        let over_button = n.rect(SHOW_INSTAS).is_some_and(|r| r.contains(m));
        let in_mask = n.in_view(&format!("{UI}/Mask"), m) && !over_button;
        let (mut shown, mut pressed) = (0, None);
        for (i, group) in self.groups.iter().enumerate() {
            let b = format!("{SORTER}/Insta{i}");
            let show = matches!(self.filter, 0 | 3) && !Self::held(&held, group).is_empty();
            n.set_active(&b, show);
            if !show {
                continue;
            }
            shown += 1;
            let ok = game.insta_group_ok(group.def);
            n.set_img_color(&format!("{b}/Button/Icon"), if ok { WHITE } else { GROUP_LOCKED });
            n.set_active(&format!("{b}/SelectedImage"), self.group == Some(i));
            if ok && self.open && in_mask && n.clicked(&format!("{b}/Button")) {
                pressed = Some(i);
            }
        }
        // PowersMenu.UpdateShowInstaMonkeysButton (58.2 @0x180e54800): while the menu is scrolled above them.
        let max = match (n.find(&format!("{UI}/Mask")), n.find(SORTER)) {
            (Some(mask), Some(sorter)) => ((sorter.unclipped_screen.h - mask.screen.h) / s).max(0.0),
            _ => 0.0,
        };
        let half = powers as f32 / 2.0;
        let target = 1.0 - half / ((shown as f32 * 0.5).ceil() + half).max(1.0);
        let at = if max > 0.0 { 1.0 - self.scroll / max } else { 0.0 };
        let button = shown > 0 && self.filter != 3 && max > 0.0 && at >= target + 0.04;
        n.set_active(SHOW_INSTAS, button);
        if button && self.open && n.clicked(&format!("{SHOW_INSTAS}/InstaButton")) {
            self.scroll_to = Some(target);
        }
        if let Some(to) = self.scroll_to {
            // (A quarter of the way each frame at 60 a second.)
            let k = 1.0 - 0.75f32.powf(get_frame_time().min(0.1) * 60.0);
            let next = at + (to - at) * k;
            self.scroll = (1.0 - next) * max;
            if (to - next).abs() < 0.02 {
                self.scroll_to = None;
            }
        }
        if let Some(i) = pressed {
            // (A ToggleGroup: a second press puts it out again.)
            self.show_group((self.group != Some(i)).then_some(i));
        }
        self.draw_insta_list(game, s, &held, out);
    }

    /// InstaTowersMenu: the open tower's Insta Monkeys, three in a row.
    fn draw_insta_list(&mut self, game: &crate::game::Game, s: f32, held: &std::collections::BTreeMap<String, Vec<crate::local_profile::InstaTower>>, out: &mut Vec<crate::hud::Action>) {
        let Some(n) = &mut self.node else { return };
        let elapsed = self.group_at.map(|t| get_time() - t).filter(|&t| t < INSTA_SLIDE);
        if elapsed.is_none() {
            self.group_at = None;
        }
        let (clip, at) = match (self.group.is_some(), elapsed) {
            (true, t) => ("SlideInFromRight", t),
            // (Going, the same slide backwards.)
            (false, Some(t)) => ("SlideInFromRight", Some(INSTA_SLIDE - t)),
            (false, None) => ("SlideInIdle", None),
        };
        crate::frontend::apply_animation(n, &self.runtime, "SelectedInstaTowerMenu", clip, at.map(|t| t as f32));
        let Some(g) = self.group else { return };
        let group = &self.groups[g];
        let tiers = Self::held(held, group);
        if self.listed.0 != g || self.listed.1 != tiers {
            let Some(template) = &self.insta_button else { return };
            let buttons: Vec<Node> = tiers.iter().enumerate().map(|(k, t)| {
                let mut b = template.clone();
                b.name = format!("Tier{k}");
                b.set_active("Button/TowerCountIcon", false);
                b.set_sprite("Button/Icon", group.icons.get(&format!("{}{}{}", t[0], t[1], t[2])).map(String::as_str));
                b.set_text("Button/TierText", &format!("{}-{}-{}", t[0], t[1], t[2]));
                b
            }).collect();
            if let Some(list) = n.find_mut(INSTA_LIST) {
                // InstaTowersMenu.UpdateGridLayout: the list as tall as its rows (cells 280, 26 apart, 80 above and 300 below).
                let rows = buttons.len().div_ceil(3) as f32;
                list.rt.size.y = 80.0 + rows * 280.0 + (rows - 1.0).max(0.0) * 26.0 + 300.0;
                list.children = buttons;
            }
            self.listed = (g, tiers);
        }
        let m: Vec2 = mouse_position().into();
        let view = format!("{INSTAS}/Scroll/Viewport");
        let inside = n.rect(&view).is_some_and(|r| r.contains(m));
        for (k, &t) in self.listed.1.iter().enumerate() {
            let b = format!("{INSTA_LIST}/Tier{k}/Button");
            let ok = game.insta_ok(group.def, t);
            // UpdatePowerDisplay (58.2 @0x180e59a10): the tiers go grey. (Its icon colour then is (189, 210, 224, 120),
            // meant as bytes: more than white is white, so the icon stays as it is.)
            n.set_text_color(&format!("{b}/TierText"), if ok { WHITE } else { TIERS_LOCKED });
            n.set_active(&format!("{b}/Selected"), self.armed_insta == Some((group.def, t)));
            if ok && self.open && inside && n.clicked(&b) {
                out.push(crate::hud::Action::Insta(group.def, t));
            }
        }
        let height = n.rect(&view).map_or(0.0, |r| r.h / s);
        if let Some(list) = n.find_mut(INSTA_LIST) {
            if inside {
                self.list_scroll -= crate::hud::wheel_notches() * crate::hud::WHEEL_STEP;
            }
            self.list_scroll = self.list_scroll.clamp(0.0, (list.rt.size.y - height).max(0.0));
            list.rt.pos.y = self.list_scroll;
        }
    }

    /// Every Power's behaviours by id (co-op: the replica uses them for every player's Powers).
    pub fn all_behaviors(&self) -> std::collections::BTreeMap<String, Value> {
        self.items.iter().map(|i| (i.id.clone(), i.behaviors.clone())).collect()
    }

    /// A Power's behaviours (game/powers.json), for Game::use_power.
    pub fn behaviors(&self, id: &str) -> Option<&Value> {
        self.items.iter().find(|i| i.id == id).map(|i| &i.behaviors)
    }

    /// PowerButton.IsAvailable for `id`'s button, whether the menu is open or not: a Power's hotkey takes it exactly when its button
    /// would (InGame.CheckShortcutKeys 58.2 @0x180dcad80 calls PowerButton.ButtonActivated @0x180e51740).
    pub fn takes(&self, game: &crate::game::Game, id: &str) -> bool {
        let Some(item) = self.items.iter().find(|i| i.id == id) else { return false };
        let count = if game.coop_wallets.is_some() && !game.sandbox { 1 } else { crate::local_profile::get(&self.root).powers.get(id).copied().unwrap_or(0) };
        count > 0 && !game.chimps() && game.power_allowed(id) && (item.between_rounds || game.round_active) && game.power_usable(id, &item.behaviors)
    }

    /// The tick of a Power's button, one that can't be used too (BasePowersMenu.buttonClickSound, volume 0.5).
    pub fn tick() {
        crate::ui_sound::play("PowersMenu.buttonClickSound", 0.5, "PowerButton.ButtonActivated");
    }

    /// The point is on the open menu (its panel), so the shop and map under it don't take it.
    pub fn covers(&self, p: Vec2) -> bool {
        (self.open || self.changed.is_some())
            && (if self.using_tray {&self.tray} else {&self.node}).as_ref()
                .is_some_and(|n| n.rect(UI).is_some_and(|r| r.contains(p)) || n.rect(&format!("{INSTAS}/Scroll")).is_some_and(|r| r.contains(p)))
    }
}

/// LocalizationManager.FormatInt with "N0": thousands separated.
fn n0(v: u64) -> String {
    let digits = v.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

impl Hud {
    /// The shop's PowersButton: BasePowersMenu.Open / Close.
    pub fn toggle_powers(&mut self) {
        self.powers.open = !self.powers.open;
        self.powers.changed = Some(get_time());
    }

    /// Draws the menu over the shop: its slide (PowersSlideOut), each button's count and state.
    pub fn draw_powers(&mut self, game: &crate::game::Game, full: R, canvas_h: f32, s: f32, bottom: bool, out: &mut Vec<crate::hud::Action>) {
        let menu = &mut self.powers;
        menu.tray_area=None;
        if menu.using_tray && menu.tray.is_none() {
            // Keep the native frame, pattern and slide, with no Power items or filters.
            menu.tray=menu.node.as_ref().and_then(|n|{
                let mut panel=n.clone();
                let ui=panel.find_mut(UI)?;
                ui.children.retain(|c|c.name=="BG" || c.name=="Mask");
                if let Some(mask)=ui.find_mut("Mask"){
                    mask.children.clear();
                    mask.rt.pos.y= -16.0;
                    mask.rt.size.y= -32.0;
                }
                Some(panel)
            });
        }
        // BasePowersMenu.StartPowerPlacement -> InGameObjects.IconStart / IconUpdate (VERIFIED-DECOMP
        // @0x1815b72e0 / @0x1815b7330): the Power's icon at the cursor, colour (1, 1, 1, 1) where it can
        // be used and (1, 0, 0, 1) where it can't (the same powerIcon Geraldo's shop items use). Over the open menu, and with
        // it closed too (a hotkey's Power).
        let armed = menu.armed.as_ref().and_then(|id| menu.items.iter().find(|i| &i.id == id)).and_then(|i| i.icon.clone());
        let ok = menu.armed_ok;
        let icon = |sprites: &mut crate::ui::Sprites| {
            let Some(sp) = armed.as_ref().and_then(|name| sprites.get(name)) else { return };
            let (mx, my) = mouse_position();
            // (InGameObjects.prefab PowerIcon: a 200 x 200 Image, not aspect-preserved.)
            let size = 200.0 * s;
            let tint = if ok { WHITE } else { Color::new(1.0, 0.0, 0.0, 1.0) };
            draw_texture_ex(&sp.tex, mx - size / 2.0, my - size / 2.0, tint,
                DrawTextureParams { dest_size: Some(vec2(size, size)), ..Default::default() });
        };
        let Some(n) = (if menu.using_tray { &mut menu.tray } else { &mut menu.node }) else { return };
        if menu.changed.is_some_and(|_| menu.open) {
            menu.wide = bottom;
        }
        // BasePowersMenu.Open (@0x180ac0460): the Wide clips below 14:9 (ScreenRatio 2).
        // HYPOTHESIS P-POWERSWIDE: ScreenRatio 2 is the clone's bottom-bar layout.
        // The wide Powers clip ends off the right edge. A custom tray always
        // slides in from the right, above the bottom shop when present.
        let clip = match (menu.open, menu.wide && !menu.using_tray) {
            (true, false) => "PowersSlideOutOpen",
            (false, false) => "PowersSlideOutClose",
            (true, true) => "PowersSlideOutWideOpen",
            (false, true) => "PowersSlideOutWideClose",
        };
        let elapsed = menu.changed.map(|t| (get_time() - t) as f32);
        if crate::frontend::apply_animation(n, &menu.runtime, "PowersSlideOut", clip, elapsed) {
            menu.changed = None;
        }
        if !menu.open && menu.changed.is_none() {
            icon(&mut self.sprites);
            return;
        }
        if menu.using_tray {
            let mut ctx=Ctx{sprites:&mut self.sprites,fonts:&self.fonts,scale:s,canvas_h,clip:None};
            let mut area=full;
            if bottom {
                let inset=Self::layout().shop.h/s+36.0;
                area.min.y+=inset;
                area.size.y-=inset;
            }
            draw_tree(n,area,&mut ctx);
            if let Some(panel)=n.rect(UI){
                menu.tray_area=Some(R{min:vec2(panel.x/s,canvas_h-panel.bottom()/s),size:vec2(panel.w/s,panel.h/s)});
            }
            return;
        }
        // The "Powers" header is the store button: here the store's popup over the pause menu
        // (DEVIATIONS.md, Store and purchases).
        let store = menu.open && n.clicked(&format!("{UI}/GetMoreButton"));
        if menu.open {
            if n.clicked(&format!("{UI}/Toggles/PowersOnlyToggle")) {
                menu.filter = if menu.filter == 1 { 0 } else { 1 };
                filter_sound();
                menu.scroll = 0.0;
            } else if n.clicked(&format!("{UI}/Toggles/ProOnlyToggle")) {
                menu.filter = if menu.filter == 2 { 0 } else { 2 };
                filter_sound();
                menu.scroll = 0.0;
            } else if n.clicked(INSTAS_ONLY) {
                // PowersMenu.ToggleFilterInstas (58.2 @0x180e54150).
                menu.filter = if menu.filter == 3 { 0 } else { 3 };
                filter_sound();
                menu.scroll = 0.0;
                menu.scroll_to = None;
            }
        }
        n.set_active(&format!("{UI}/Toggles/PowersOnlyToggle/On"), menu.filter == 1);
        n.set_active(&format!("{UI}/Toggles/ProOnlyToggle/On"), menu.filter == 2);
        let held = crate::local_profile::get(&menu.root).powers;
        // PowerButton.ModeDisabled (@0x180ae0130): ReadonlyInGameData.ArePowersAllowed is false in
        // CHIMPS (mode_name "CHIMPS"). RoundDisabled (@0x180ae0420): a Power not usable between rounds while
        // no round runs.
        // A co-op match: every Power the room allows, infinite (apart from the profile).
        let infinite = game.sandbox || game.coop_wallets.is_some();
        let in_mask = n.in_view(&format!("{UI}/Mask"), mouse_position().into())
            && !n.rect(SHOW_INSTAS).is_some_and(|r| r.contains(mouse_position().into()));
        let mut powers = 0;
        for (i, item) in menu.items.iter().enumerate() {
            let b = format!("{SORTER}/Power{i}");
            // SkuSettings.CanShowPower, as the Powers screen (menu_pages.rs bind_powers).
            let count = if infinite && !game.sandbox { u64::MAX } else { held.get(&item.id).copied().unwrap_or(0) };
            let matches_filter = match menu.filter { 1 => !item.pro, 2 => item.pro, 3 => false, _ => true };
            let show = (item.cost > 0 || !item.store || count > 0) && matches_filter;
            n.set_active(&b, show);
            if !show {
                continue;
            }
            powers += 1;
            // StandardPowerButton.UpdatePowerDisplay (@0x180ae7280): the count badge when there
            // is one ("∞" in sandbox); the icon white when it can be used, else lockedColor.
            // VERIFIED-DECOMP P-SANDBOXCOUNT: the sandbox count is the profile's too (GetUseCount 58.2 @0x180e5a690:
            // Btd6Player.GetPowerUseCount), "∞" from one up (UpdatePowerDisplay @0x180e5aac0).
            n.set_active(&format!("{b}/Button/PowerCountIcon"), count > 0);
            n.set_text(&format!("{b}/Button/PowerCountIcon/Text"), &if infinite { "∞".to_owned() } else { n0(count) });
            // (A co-op room's Powers rule: off, or only the utility ones.)
            let usable = item.usable(game, count);
            n.set_img_color(&format!("{b}/Button/Icon"), if usable { WHITE } else { LOCKED });
            // BasePowersMenu.Select: the picked Power's selectedHighlight. Only Powers the clone
            // can use yet are taken (powers.rs).
            n.set_active(&format!("{b}/Button/Selected"), menu.armed.as_deref() == Some(item.id.as_str()));
            if menu.open && in_mask && n.clicked(&format!("{b}/Button")) {
                PowersMenu::tick();
                if usable && game.power_usable(&item.id, &item.behaviors) {
                    out.push(crate::hud::Action::Power(item.id.clone()));
                    picked_sound();
                }
            }
        }
        menu.draw_instas(game, s, powers, out);
        let Some(n) = &mut menu.node else { return };
        // ScrollRectWithDragCancel: the wheel scrolls the grid inside its Mask.
        let m: Vec2 = mouse_position().into();
        if let (Some(mask), Some(sorter)) = (n.find(&format!("{UI}/Mask")), n.find(SORTER)) {
            let max = ((sorter.unclipped_screen.h - mask.screen.h) / s).max(0.0);
            if mask.screen.contains(m) {
                let notches = crate::hud::wheel_notches();
                if notches != 0.0 {
                    menu.scroll_to = None;
                }
                menu.scroll -= notches * crate::hud::WHEEL_STEP;
            }
            menu.scroll = menu.scroll.clamp(0.0, max);
        }
        if let Some(sorter) = n.find_mut(SORTER) {
            sorter.rt.pos.y = menu.scroll;
        }
        let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h, clip: None };
        draw_tree(n, full, &mut ctx);
        icon(&mut self.sprites);
        if store {
            self.open_support();
            out.push(crate::hud::Action::Pause);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_insta_list_and_a_towers_panel_never_show_together() {
        let mut menu = PowersMenu::load(Path::new("no such folder"), Path::new("no such folder"));
        menu.group = Some(2);
        assert!(!menu.panel_on_right(false) && menu.group.is_some(), "a panel on the left leaves the list");
        menu.group_at = Some(1.0);
        assert!(!menu.panel_on_right(true), "the panel that opens stays");
        assert_eq!((menu.group, menu.group_at), (None, None), "and the list is gone at once");
        assert!(!menu.panel_on_right(true));
        menu.group = Some(1);
        assert!(menu.panel_on_right(true), "a list opened later closes the panel");
        assert!(!menu.panel_on_right(false) && menu.group.is_some());
    }

    /// The local export (skipped without one): every Power but the hidden ones gets a button,
    /// the menu starts idle off to the right and the Open clip ends at x -312.
    #[test]
    fn lists_powers_and_slides() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../local_extracted");
        if !root.join("ui/prefabs/PowersMenu.json").exists() || !root.join("ui/runtime/PowersMenu.json").exists() {
            return;
        }
        let mut menu = PowersMenu::load(&root.join("ui/prefabs"), &root);
        let powers: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(root.join("ui/runtime/powers.json")).unwrap()).unwrap();
        assert_eq!(menu.items.len(), powers.iter().filter(|p| p["hidden"] != true).count());
        // Every listed Power finds its rules (game/powers.json is keyed by the same ids).
        let rules: Value = serde_json::from_str(&std::fs::read_to_string(root.join("game/powers.json")).unwrap()).unwrap();
        for item in &menu.items {
            assert!(rules.get(&item.id).is_some(), "{} has no rules", item.id);
        }
        let n = menu.node.as_mut().unwrap();
        assert_eq!(n.find(SORTER).unwrap().children.len(), menu.items.len());
        let ui = n.find(UI).unwrap();
        assert!(!ui.active);
        assert_eq!(ui.rt.pos.x, 1000.0);
        assert!(crate::frontend::apply_animation(n, &menu.runtime, "PowersSlideOut", "PowersSlideOutOpen", Some(1.0)));
        let ui = n.find(UI).unwrap();
        assert!(ui.active);
        assert!((ui.rt.pos.x + 312.0).abs() < 0.01, "{}", ui.rt.pos.x);
        // A Pro Power shows the Pro background only.
        let pro = powers.iter().filter(|p| p["hidden"] != true).position(|p| p["pro"] == true).unwrap();
        let b = n.find(&format!("{SORTER}/Power{pro}/Button")).unwrap();
        assert!(b.find("ProBg").unwrap().active && !b.find("PowerBg").unwrap().active && !b.find("StoreBg").unwrap().active);
    }
}
