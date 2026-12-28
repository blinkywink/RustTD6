//! BossEventScreen's own movement and its two information panels (58.2, VERIFIED-DECOMP):
//! - OpenBossSelect (@0x180d20550) and a change between the event and Boss Challenge
//!   (BossModeTransitionStart @0x180d1c990) close the door (AnimationIndex 2) and slide the
//!   screen's parts out (its own Animator: BossEventUiAnimation, 1); SelectBoss (@0x180d21230) and
//!   the change's end open both again (0). The map select (MapSelectClicked @0x180d1f0f0) only
//!   slides the parts out.
//! - The title drops in with the door (BossTitleAnim).
//! - bossInfoOpenBtn / bossChallengeInfoOpenBtn show their InfoPanel (BossFirstTimePopUp).
use crate::uitree::Node;
use macroquad::math::vec2;
use macroquad::time::get_time;
use serde_json::Value;

const BASE: &str = "Canvas/BossEventScreen";
const SELECT: &str = "Canvas/BossEventScreen/BossSelectPanel";
const MAPS: &str = "Canvas/BossEventScreen/BossChallengeMapSelect";
/// DoorClosing's and BossEventUiAnimation Closed's length: a change of mode happens behind the door.
const CLOSING: f64 = 0.416_666_67;

/// One Animator with an open and a closed state: (closed, since when).
type Shut = (bool, f64);

pub(super) struct BossScreen {
    data: Value,
    door: Shut,
    /// None until the parts slid out once: the page's own opening plays before.
    parts: Option<Shut>,
    select: Shut,
    maps: Shut,
    /// The panel showing or closing: (Boss Challenge's, closing, since).
    info: Option<(bool, bool, f64)>,
    /// A change of mode under way: to Boss Challenge?, since when.
    change: Option<(bool, f64)>,
}

fn turn(s: &mut Shut, closed: bool, now: f64) {
    if s.0 != closed { *s = (closed, now); }
}

impl BossScreen {
    pub fn new(root: &std::path::Path) -> Self {
        let mut data: Value = std::fs::read(root.join("ui/runtime/BossEventUI.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        const MINE: [&str; 6] = ["BossDoor", "BossTitleAnim", "BossEventUiAnimation", "BossSelect", "MapSelect", "BossFirstTimePopUp"];
        if let Some(a) = data["animators"].as_array_mut() { a.retain(|a| a["controller"].as_str().is_some_and(|c| MINE.contains(&c))); }
        let now = get_time();
        Self { data, door: (false, now), parts: None, select: (true, 0.0), maps: (true, 0.0), info: None, change: None }
    }
    /// Starts the change to Boss Challenge (or back to the event).
    pub fn change_mode(&mut self, challenge: bool) {
        if self.change.is_none() { self.change = Some((challenge, get_time())); }
    }
    /// The mode to change to, once the door is shut.
    pub fn changed(&mut self) -> Option<bool> {
        let (to, at) = self.change?;
        if get_time() - at < CLOSING { return None; }
        self.change = None;
        Some(to)
    }
    /// Whether something keeps the screen's own buttons from being pressed.
    pub fn busy(&self) -> bool { self.change.is_some() || self.info.is_some() }
    /// Whether the change hero button is away (CommonForegroundScreen.ShowHideHeroButton).
    pub fn parts_out(&self) -> bool { self.parts.is_some_and(|p| p.0) }

    pub fn open_info(&mut self, challenge: bool) { self.info = Some((challenge, false, get_time())); }

    /// Poses it all: `select` / `maps` are BossSelectPanel's and MapSelectPanel's own open state.
    pub fn animate(&mut self, m: &mut Node, select: bool, maps: bool) {
        let now = get_time();
        turn(&mut self.door, select || self.change.is_some(), now);
        let out = select || maps || self.change.is_some();
        if out && self.parts.is_none() { self.parts = Some((true, now)); }
        if let Some(p) = &mut self.parts { turn(p, out, now); }
        turn(&mut self.select, !select, now);
        turn(&mut self.maps, !maps, now);
        let mut play = |controller: &str, (closed, since): Shut, names: [&str; 2]| {
            super::apply_animation(m, &self.data, controller, names[closed as usize], Some((now - since) as f32))
        };
        play("BossDoor", self.door, ["DoorOpenMiddle", "DoorClosing"]);
        play("BossTitleAnim", self.door, ["TitleOpen", "TitelClose"]);
        if let Some(p) = self.parts { play("BossEventUiAnimation", p, ["Open", "Closed"]); }
        // (A panel is there until its closing has played.)
        let select_shut = play("BossSelect", self.select, ["BossSelectOpen", "BossSelectClose"]);
        let maps_shut = play("MapSelect", self.maps, ["MapSelectOpen", "MapSelectClose"]);
        if let Some((_, closing, since)) = self.info {
            if play("BossFirstTimePopUp", (closing, since), ["BossFirstTimePopUpOpen", "BossFirstTimePopUpClose"]) && closing { self.info = None; }
        }
        // (Lightbox.Update @0x18083af40: as large as the canvas.)
        if let Some(n) = m.find_mut(&format!("{SELECT}/Close")) {
            (n.rt.amin, n.rt.amax, n.rt.pos, n.rt.size) = (vec2(0.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 0.0), vec2(0.0, 0.0));
        }
        m.set_active(SELECT, select || !select_shut);
        m.set_active(MAPS, maps || !maps_shut);
        for (path, challenge) in [("FirstTimeInfoPopup", false), ("BossChallenegeInfoPopup", true)] {
            let path = format!("{BASE}/{path}");
            let on = self.info.is_some_and(|i| i.0 == challenge);
            m.set_active(&path, on);
            if on && !self.info.is_some_and(|i| i.1) && now - self.info.map_or(now, |i| i.2) > 0.0
                && (m.clicked(&format!("{path}/Panel/OKButton")) || closed_outside(m, &path)) {
                self.info = Some((challenge, true, now));
            }
        }
    }
}

/// Whether the press that a panel's dimmed backdrop (`<base>/Close`) hears is its own: the panel's
/// graphics lie over it and take theirs (m_RaycastTarget).
pub(super) fn closed_outside(m: &Node, base: &str) -> bool {
    m.clicked(&format!("{base}/Close")) && !over_panel(m, base, macroquad::input::mouse_position().into())
}

fn over_panel(m: &Node, base: &str, pointer: macroquad::math::Vec2) -> bool {
    ["Bg", "BossInfo", "OKButton", "EventButton"].iter().any(|p| m.rect(&format!("{base}/Panel/{p}")).is_some_and(|r| r.contains(pointer)))
}

/// The title's lines, in order (LoadBossBackground's callback @0x180d32270): GetText of
/// "<Boss>TagLine", then "<Boss>TagLine2" and on.
pub(super) fn tag_lines(title: &mut Node, boss: &str, loc: &std::collections::HashMap<String, String>) {
    fn walk(n: &mut Node, at: &mut usize, boss: &str, loc: &std::collections::HashMap<String, String>) {
        if let Some(t) = &mut n.txt {
            *at += 1;
            let key = if *at == 1 { format!("{boss}TagLine") } else { format!("{boss}TagLine{at}") };
            t.text = loc.get(&key).cloned().unwrap_or(key);
        }
        for c in &mut n.children { walk(c, at, boss, loc); }
    }
    walk(title, &mut 0, boss, loc);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_on_the_panel_is_not_the_backdrops() {
        let leaf = |n: &str| serde_json::json!({"name": n, "active": true, "comps": [], "children": []});
        let mut m = Node::from_json(&serde_json::json!({"name": "Root", "active": true, "comps": [], "children": [
            {"name": "Pick", "active": true, "comps": [], "children": [leaf("Close"),
                {"name": "Panel", "active": true, "comps": [], "children": [leaf("Bg"), leaf("OKButton")]}]}]}));
        m.find_mut("Pick/Panel/Bg").unwrap().screen = macroquad::math::Rect::new(100.0, 50.0, 300.0, 100.0);
        m.find_mut("Pick/Panel/OKButton").unwrap().screen = macroquad::math::Rect::new(200.0, 200.0, 100.0, 40.0);
        assert!(over_panel(&m, "Pick", vec2(120.0, 60.0)) && over_panel(&m, "Pick", vec2(250.0, 220.0)));
        assert!(!over_panel(&m, "Pick", vec2(20.0, 60.0)));
    }

    #[test]
    fn tag_lines_come_from_the_games_text_in_order() {
        let mut title = Node::from_json(&serde_json::json!({"name": "PhayzeTitle", "active": true, "comps": [], "children": [
            {"name": "Description1", "active": true, "children": [], "comps": [{"type": "TextMeshProUGUI", "m_text": "TEMP TAG LINE"}]},
            {"name": "Description2", "active": true, "children": [], "comps": [{"type": "TextMeshProUGUI", "m_text": "TEMP TAG LINE"}]}]}));
        let loc = [("PhayzeTagLine", "The Reality Warper"), ("PhayzeTagLine2", "Invades")].map(|(k, v)| (k.to_owned(), v.to_owned())).into();
        tag_lines(&mut title, "Phayze", &loc);
        let text = |i: usize| title.children[i].txt.as_ref().map(|t| t.text.clone());
        assert_eq!((text(0).as_deref(), text(1).as_deref()), (Some("The Reality Warper"), Some("Invades")));
    }
}
