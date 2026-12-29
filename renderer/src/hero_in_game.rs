//! The in-match hero screen (HeroInGameScreen, 58.2): the selected hero's portrait, level bar,
//! description and every level's text. The tower panel's UpgradesButton opens it for a hero
//! (TSMThemeDefault.OnButtonPress @0x180ee00a0; shown while TowerToSimulation.hero isn't null,
//! UpdateFromSimInfo @0x180ee76b0), a teammate's too (TSMButton.ignoreOwnerCheck).
use std::path::Path;

use macroquad::prelude::*;

use crate::frontend::{ScrollDrag, ScrollInput, ScrollState};
use crate::game::Game;
use crate::hud::Hud;
use crate::menus::MenuAction;
use crate::uitree::{draw_tree, Ctx, Node, R};

const SCREEN: &str = "Canvas/HeroInGameScreen";
const LEVELS: &str = "Canvas/HeroInGameScreen/HeroDescriptions/Upgrades";
const FORE: &str = "Canvas/ForegroundScreen";

#[derive(Default)]
pub struct HeroInGame {
    ui: Option<Node>,
    /// Its Animators (ui/runtime/HeroInGameUI.json: InGameOpen / InGameClose).
    runtime: serde_json::Value,
    /// Skins, each level's ability, the names' materials and this screen's MenuBackgrounds entry.
    data: serde_json::Value,
    levels: serde_json::Value,
    materials: serde_json::Value,
    background: serde_json::Value,
    pattern: Option<Option<crate::frontend::HeroPattern>>,
    /// The hero (Tower.id) shown, when it opened and when it was asked to close.
    pub tower: u64,
    opened: f64,
    closing: Option<f64>,
    /// The level clicked (HeroUpgradeButton.Highlight only moves the glow here).
    picked: usize,
    /// isDisplayingTransformedHero: DanDMonke's second form is the one in front.
    transformed: bool,
    scroll: ScrollState,
    drag: Option<ScrollDrag>,
}

impl HeroInGame {
    pub fn load(root: &Path) -> Self {
        let json = |name: &str| std::fs::read_to_string(root.join("ui/runtime").join(name)).ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()).unwrap_or_default();
        let mut ui = crate::menus::scene(&root.join("ui/prefabs/HeroInGameUI.json"));
        if let Some(ui) = ui.as_mut() {
            // The hero is always unlocked, and Hero Boosters are a store item (DEVIATIONS.md
            // "Store and purchases"): the list gets the booster's row, as when none is allowed.
            ui.set_active(&format!("{SCREEN}/LayoutGroup/UnlockBtnSpacer"), false);
            ui.set_active(&format!("{SCREEN}/HeroDescriptions/HeroBoosterSpacer"), false);
        }
        Self { ui, runtime: json("HeroInGameUI.json"), data: json("hero_data.json"), levels: json("hero_levels.json"),
            materials: json("hero_materials.json"), background: json("menu_backgrounds.json")["HeroInGameUI"].clone(), ..Default::default() }
    }

    pub fn available(&self) -> bool { self.ui.is_some() }

    pub fn open(&mut self, tower: u64, transformed: bool) {
        self.tower = tower;
        self.transformed = transformed;
        self.opened = get_time();
        self.closing = None;
        self.picked = 0;
        self.scroll = ScrollState::default();
        self.drag = None;
    }

    fn close_length(&self) -> f64 {
        crate::menus::end_clip_len(&self.runtime, "HeroInGameAnimation", "InGameClose") as f64
    }

    /// Asked to close (Back, Escape): true once InGameClose has played, as Menus::close_upgrades.
    pub fn close(&mut self) -> bool {
        let Some(since) = self.closing else {
            self.closing = Some(get_time());
            return false;
        };
        get_time() - since >= self.close_length()
    }
}

fn level_card(level: usize) -> String {
    let suffix = if level == 1 { String::new() } else { format!(" ({})", level - 1) };
    format!("{LEVELS}/Viewport/Upgrades/UpgradePanel{suffix}")
}

/// HeroInGameScreen.SetDoublePortrait @0x180b64a30: the front and back portraits. (Open and the switch button both ask for level
/// 0, which GetHeroPortraitForLevel @0x180b63050 makes 1: always the first ones, whatever the hero's level.)
fn both_portraits(skin: &serde_json::Value, transformed: bool) -> Option<[&str; 2]> {
    let first = skin["portraits"].as_array()?.iter().min_by_key(|p| p["level"].as_u64().unwrap_or(1))?;
    let (own, second) = (first["image"].as_str()?.strip_suffix(".png")?, skin["second_portrait"].as_str()?.strip_suffix(".png")?);
    Some(if transformed { [second, own] } else { [own, second] })
}

/// HeroUpgradeButton.Init @0x180c20620: which badge a level wears (plain, gold for an ability, gold 20).
fn badge(level: usize, ability: bool) -> &'static str {
    if level == 20 { "Image Gold20" } else if ability { "Image Gold" } else { "Image" }
}

impl Hud {
    pub(crate) fn draw_hero_in_game(&mut self, game: &Game, full: R, canvas_h: f32, s: f32) -> Vec<MenuAction> {
        let mut out = Vec::new();
        let text = |k: &str, loc: &std::collections::HashMap<String, String>| loc.get(k).cloned().unwrap_or_else(|| k.to_owned());
        let (ability_icons, icons) = (&self.ability_icons, &self.icons);
        let menus = &mut self.menus;
        let screen = &mut menus.hero_in_game;
        // Sold or gone meanwhile (a teammate's, in co-op): nothing left to show.
        let Some(t) = game.towers.iter().position(|t| t.id == screen.tower) else {
            screen.closing = Some(f64::NEG_INFINITY);
            return vec![MenuAction::Close];
        };
        let now = get_time();
        let closing = screen.closing;
        if closing.is_some_and(|since| now - since >= screen.close_length()) { return vec![MenuAction::Close]; }
        let hero = game.tower_defs[game.towers[t].def].0.clone();
        let level = game.towers[t].tiers[0] as usize;
        let base = screen.data[&hero].clone();
        let skin = game.hero_skin.as_ref()
            .and_then(|id| base["skins"].as_array()?.iter().find(|s| s["id"].as_str() == Some(id)))
            .cloned().unwrap_or_else(|| base.clone());

        // CommonBackgroundScreen's pattern in the skin's colour (StartBackgroundColourSwap).
        if let Some(name) = screen.background["image"].as_str() {
            let pattern = screen.pattern.get_or_insert_with(|| crate::frontend::HeroPattern::from_file(&menus.root, name));
            if let Some(pattern) = pattern {
                pattern.draw_config(crate::ui::color(&skin["color"]).unwrap_or(WHITE),
                    screen.background["tiles"].as_f64().unwrap_or(-1.0) as f32, screen.background["vignette"].as_f64().unwrap_or(-1.0) as f32);
            }
        }
        let Some(m) = screen.ui.as_mut() else { return vec![MenuAction::Close] };
        let loc = &menus.loc;
        let of_skin = |key: &str| skin[key].as_str().and_then(|k| loc.get(k)).cloned().unwrap_or_default();
        let name = format!("{SCREEN}/TopDetail/HeroName");
        m.set_text(&format!("{name}/TextName"), &text(&hero, loc));
        m.set_text(&format!("{name}/HeroType"), &of_skin("short_description"));
        m.set_text(&format!("{SCREEN}/LayoutGroup/Description/HeroDescription"), &of_skin("description"));
        if let Some(material) = skin["font_material"].as_str().and_then(|s| s.split(',').nth(1))
            && let (style, Some(txt)) = (&screen.materials[material], m.find_mut(&format!("{name}/TextName")).and_then(|n| n.txt.as_mut()))
            && !style.is_null() {
                txt.style = crate::ui::TmpStyle { name: material.to_owned(), ..crate::ui::TmpStyle::from_json(style) };
            }
        // SetHeroPortrait @0x180b64be0: the portrait of the hero's level.
        let portrait = skin["portraits"].as_array().and_then(|ps| ps.iter()
            .filter(|p| p["level"].as_u64().unwrap_or(1) <= level as u64).max_by_key(|p| p["level"].as_u64().unwrap_or(1)))
            .and_then(|p| p["image"].as_str()).and_then(|s| s.strip_suffix(".png"));
        let detail = format!("{SCREEN}/LayoutGroup/HeroDetail");
        m.set_sprite(&format!("{detail}/HeroPortrait"), portrait);
        if let Some(img) = m.find_mut(&format!("{detail}/HeroPortrait")).and_then(|n| n.img.as_mut()) { img.preserve = true; }
        // DanDMonke: both his forms, and the button that swaps them (ReverseDoublePortrait @0x180b649f0).
        let double = format!("{detail}/HeroPortraitDouble");
        if closing.is_none() && m.clicked(&format!("{double}/SwitchContextButton")) { screen.transformed = !screen.transformed; }
        let both = both_portraits(&skin, screen.transformed);
        m.set_active(&double, both.is_some());
        m.set_active(&format!("{detail}/HeroPortrait"), both.is_none());
        if let Some([front, back]) = both {
            m.set_sprite(&format!("{double}/HeroPortraitFront"), Some(front));
            m.set_sprite(&format!("{double}/HeroPortraitBack"), Some(back));
        }
        // HeroFxBg's CustomRotationAnimator: one clockwise turn in 6 s, on unscaled time.
        if let Some(rays) = m.find_mut(&format!("{detail}/HeroFxBg")) { rays.rt.rot = -(((now - screen.opened) / 6.0).fract() * 360.0) as f32; }
        // UpdateXpBar @0x180b65850: full at the top level.
        let bar = format!("{SCREEN}/LayoutGroup/CurrentUpgrade/UpgradeBar");
        m.set_text(&format!("{bar}/Star/Text"), &level.to_string());
        m.set_text(&format!("{bar}/BarLevelTxt"), &format!("{} {level}", text("Level", loc)));
        if let Some(fill) = m.find_mut(&format!("{bar}/Mask/Bar")).and_then(|n| n.img.as_mut()) {
            fill.fill_amount = game.hero_progress(t).map_or(1.0, |(xp, need)| (xp / need.max(1.0)).clamp(0.0, 1.0));
        }

        let input = ScrollInput { pointer: mouse_position().into(), pressed: is_mouse_button_pressed(MouseButton::Left),
            held: is_mouse_button_down(MouseButton::Left), released: is_mouse_button_released(MouseButton::Left),
            wheel: crate::hud::wheel_notches(), dt: get_frame_time(), scale: s };
        let content = format!("{LEVELS}/Viewport/Upgrades");
        let limit = crate::frontend::scroll_limit(m, LEVELS, &content, s);
        let blocked = closing.is_some() || crate::uitree::input_blocked();
        let clicked = !blocked && screen.scroll.update(&mut screen.drag, 0, m.rect(LEVELS).unwrap_or_default(), limit, input);
        if let Some(list) = m.find_mut(&content) { list.rt.pos.y = screen.scroll.offset; }
        // SetupHeroTiers @0x180b64e30: a skin may have its own level texts (alternateLocsName).
        let loc_id = skin["alternate_locs"].as_str().filter(|s| !s.is_empty()).unwrap_or(&hero);
        let form = if both.is_some() && screen.transformed { "Transformed" } else { "" };
        for l in 1..=20 {
            let card = level_card(l);
            if clicked && m.rect(&card).is_some_and(|r| r.contains(input.pointer)) { screen.picked = l; }
            let group = format!("{card}/GroupLayout");
            m.set_text(&format!("{group}/LevelContainer/Text"), &l.to_string());
            m.set_text(&format!("{group}/Description"), loc.get(&format!("{loc_id}{form} Level {l} Description")).map_or("", String::as_str));
            let ability = screen.levels[format!("{hero}{form}")][l.to_string()]["ability"].as_str();
            for image in ["Image", "Image Gold", "Image Gold20"] {
                m.set_active(&format!("{group}/LevelContainer/{image}"), image == badge(l, ability.is_some()));
            }
            let icon = ability.and_then(|a| crate::ui::find_ability_icon(ability_icons, icons, a));
            m.set_active(&format!("{group}/Ability"), icon.is_some());
            m.set_sprite(&format!("{group}/Ability/Icon"), icon.as_deref());
            m.set_active(&format!("{group}/StoreItem"), false);
            m.set_active(&format!("{card}/SelectedGlow"), screen.picked == l);
        }

        // (The screenshot harness opens menus only frames before its picture: settled.)
        let (clip, time) = match closing {
            Some(since) => ("InGameClose", (now - since) as f32),
            None => ("InGameOpen", if std::env::var_os("RRBTD6_AUTOTEST").is_some() { 5.0 } else { (now - screen.opened) as f32 }),
        };
        crate::frontend::apply_animation(m, &screen.runtime, "HeroInGameAnimation", clip, Some(time));

        if closing.is_none() && menus.fore.as_ref().is_some_and(|f| f.clicked(&format!("{FORE}/Back/Back"))) {
            out.push(MenuAction::Close);
        }
        let mut ctx = Ctx { sprites: &mut self.sprites, fonts: &self.fonts, scale: s, canvas_h, clip: None };
        draw_tree(m, full, &mut ctx);
        if let Some(f) = menus.fore.as_mut() { draw_tree(f, full, &mut ctx); }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badges_and_cards_follow_the_levels() {
        assert_eq!([badge(1, false), badge(3, true), badge(20, false)], ["Image", "Image Gold", "Image Gold20"]);
        let skin = serde_json::json!({"portraits": [{"level": 1, "image": "A.png"}, {"level": 3, "image": "A3.png"}], "second_portrait": "B.png"});
        assert_eq!([both_portraits(&skin, false), both_portraits(&skin, true)], [Some(["A", "B"]), Some(["B", "A"])]);
        assert_eq!(both_portraits(&serde_json::json!({"portraits": [{"level": 1, "image": "A.png"}], "second_portrait": null}), true), None);
        assert!(level_card(1).ends_with("/UpgradePanel") && level_card(20).ends_with("/UpgradePanel (19)"));
    }
}
