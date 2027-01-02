//! The Creator Hub's introduction to the Mod Editor (ModEditorInfoPopup with its SlideshowInfoPanel, in CreatorHubUI): the info
//! button opens it, and so does the first New Mod (ProfileModel.seenModEditorInfoPopup). Its pages play their own clips
//! (ui/runtime/CreatorHubUI.json), turn by themselves and go round.
use super::apply_animation;
use crate::uitree::Node;
use macroquad::prelude::*;
use serde_json::Value;
use std::path::Path;

pub(super) const BUTTON: &str = "Content/TopInfo/InfoPanelButton";
const POPUP: &str = "PopupLayer/ModEditorFirstTimeInfoPopup";
const CLOSE: &str = "PopupLayer/ModEditorFirstTimeInfoPopup/Close";
const INFO: &str = "PopupLayer/ModEditorFirstTimeInfoPopup/Panel/Info";
/// Settings: the introduction was shown (the game's seenModEditorInfoPopup).
const SEEN: &str = "seen_mod_editor_info";
/// SlideshowInfoPanel in the prefab: autoScollDelay, autoScrollDelayAfterPlayerTurn.
const TURNS: f64 = 10.0;
const TURNS_AFTER_PLAYER: f64 = 20.0;

#[derive(Default)]
pub(super) struct HubInfo {
    anims: Value,
    pages: usize,
    /// Since when it is open / closing.
    opened: Option<f64>,
    closing: Option<f64>,
    page: usize,
    turned: f64,
    wait: f64,
    /// Its closing goes on to a new mod.
    then_new: bool,
}

impl HubInfo {
    /// Makes the hub's popup ready; without its clips (an older setup) the button goes.
    pub(super) fn new(root: &Path, hub: &mut Node) -> Self {
        let mut anims: Value = std::fs::read_to_string(root.join("ui/runtime/CreatorHubUI.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        // (The clips' paths start at the scene; here the hub is the top.)
        let there = anims["animators"].is_array();
        for b in anims["animators"].as_array_mut().into_iter().flatten().flat_map(|a| a["clips"].as_array_mut().into_iter().flatten()).flat_map(|c| c["bindings"].as_array_mut().into_iter().flatten()) {
            // (Its backdrop is renamed to what a popup's backdrop is called for the controller, tell_controller in uitree.rs.)
            if let Some(p) = b["path"].as_str().and_then(|p| p.strip_prefix("Canvas/CreatorHub/")).map(|p| if p == CLOSE { format!("{POPUP}/Lightbox") } else { p.to_owned() }) { b["path"] = p.into(); }
        }
        if let Some(n) = hub.find_mut(CLOSE) { n.name = "Lightbox".into(); }
        let pages = hub.find(&format!("{INFO}/InfoSlides")).map_or(0, |n| n.children.len());
        let mut s = Self { anims, pages, ..Default::default() };
        if !there || pages == 0 {
            s.pages = 0;
            hub.children.retain(|c| c.name != "PopupLayer");
            hub.set_active(BUTTON, false);
            return s;
        }
        // UpdatePips: a pip for each page.
        if let Some(pips) = hub.find_mut(&format!("{INFO}/PagePips")) && let Some(pip) = pips.children.first().cloned() {
            pips.children = (0..pages).map(|i| { let mut p = pip.clone(); p.name = format!("Pip{i}"); p.active = true; p }).collect();
        }
        s.put_away(hub);
        s
    }
    /// No new mod was made yet, and the popup is there: from now on one was.
    pub(super) fn first_time(&self, root: &Path) -> bool {
        if self.pages == 0 || crate::read_settings(root)[SEEN] == true { return false; }
        crate::save_setting(root, SEEN, true.into());
        true
    }
    pub(super) fn open(&mut self, hub: &mut Node, then_new: bool) {
        let now = clock();
        (self.opened, self.closing, self.then_new) = (Some(now), None, then_new);
        hub.set_active("PopupLayer", true);
        hub.set_active(POPUP, true);
        self.show(hub, 0, TURNS);
        self.frame(hub);
    }
    pub(super) fn put_away(&mut self, hub: &mut Node) {
        (self.opened, self.closing, self.then_new) = (None, None, false);
        hub.set_active(POPUP, false);
    }
    /// Back: closes it if it is open.
    pub(super) fn dismiss(&mut self) -> bool {
        if self.opened.is_some() && self.closing.is_none() { self.closing = Some(clock()); }
        self.opened.is_some()
    }
    fn show(&mut self, hub: &mut Node, page: usize, wait: f64) {
        (self.page, self.turned, self.wait) = (page, clock(), wait);
        if let Some(slides) = hub.find_mut(&format!("{INFO}/InfoSlides")) {
            for (i, s) in slides.children.iter_mut().enumerate() { s.active = i == page; }
        }
        for i in 0..self.pages { hub.set_active(&format!("{INFO}/PagePips/Pip{i}/On"), i == page); }
    }
    /// A click while it is open (it takes them all).
    pub(super) fn click(&mut self, hub: &mut Node, pointer: Vec2) -> bool {
        if self.opened.is_none() { return false; }
        let hit = |path: &str| hub.rect(path).is_some_and(|r| r.contains(pointer));
        let n = self.pages;
        let to = if hit(&format!("{INFO}/Buttons/ArrowNext")) { Some((self.page + 1) % n) }
            else if hit(&format!("{INFO}/Buttons/ArrowPrev")) { Some((self.page + n - 1) % n) }
            else { (0..n).find(|i| hit(&format!("{INFO}/PagePips/Pip{i}"))) };
        if let Some(p) = to { self.show(hub, p, TURNS_AFTER_PLAYER); }
        else if hit(&format!("{POPUP}/Panel/OKButton")) || !hit(&format!("{POPUP}/Panel")) { self.dismiss(); }
        true
    }
    /// Once a frame: its clips and the pages' turning. True as it has closed and a new mod is next.
    pub(super) fn frame(&mut self, hub: &mut Node) -> bool {
        let Some(opened) = self.opened else { return false };
        let now = clock();
        if let Some(t) = self.closing {
            if !apply_animation(hub, &self.anims, "EditorInfoPopup", "EditorInfoPopupClose", Some((now - t) as f32)) { return false; }
            let next = self.then_new;
            self.put_away(hub);
            return next;
        }
        apply_animation(hub, &self.anims, "EditorInfoPopup", "EditorInfoPopupOpen", Some((now - opened) as f32));
        if now - self.turned >= self.wait { self.show(hub, (self.page + 1) % self.pages, TURNS); }
        let (controller, clip) = (format!("ModEditorTutorialPage{}", self.page + 1), format!("Page{}", self.page + 1));
        let long = self.anims["animators"].as_array().into_iter().flatten().filter(|a| a["controller"] == controller.as_str())
            .filter_map(|a| a["clips"][0]["stop"].as_f64()).next().unwrap_or(0.0).max(0.01);
        apply_animation(hub, &self.anims, &controller, &clip, Some(((now - self.turned) % long) as f32));
        false
    }
}

/// (A unit test has no window to ask the time.)
fn clock() -> f64 { if cfg!(test) { 100.0 } else { get_time() } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_new_mod_shows_it_once_and_it_goes_round() {
        let n = |name: &str, c: Vec<Value>| serde_json::json!({"name": name, "active": true, "comps": [], "children": c, "rect": {"anchor_min": [0.5, 0.5], "anchor_max": [0.5, 0.5], "pos": [0, 0], "size": [10, 10], "pivot": [0.5, 0.5], "scale": [1, 1], "rot_z": 0}});
        let info = n("Info", vec![n("InfoSlides", (1..4).map(|i| n(&format!("Page{i}"), vec![])).collect()), n("PagePips", vec![n("PipObject", vec![n("On", vec![])])])]);
        let mut hub = Node::from_json(&n("CreatorHub", vec![n("PopupLayer", vec![n("ModEditorFirstTimeInfoPopup", vec![n("Panel", vec![info])])])]));
        let root = std::env::temp_dir().join(format!("rrbtd6-hub-info-{}", std::process::id()));
        std::fs::create_dir_all(root.join("ui/runtime")).unwrap();
        assert!(!HubInfo::new(&root, &mut hub.clone()).first_time(&root), "no clips: no popup");
        std::fs::write(root.join("ui/runtime/CreatorHubUI.json"), r#"{"animators":[]}"#).unwrap();
        let mut i = HubInfo::new(&root, &mut hub);
        assert!(i.first_time(&root) && !i.first_time(&root));
        i.open(&mut hub, true);
        let on = |h: &Node| (1..4).filter(|k| h.find(&format!("{INFO}/InfoSlides/Page{k}")).unwrap().active).collect::<Vec<_>>();
        assert_eq!(on(&hub), [1]);
        i.turned -= TURNS;
        assert!(!i.frame(&mut hub) && on(&hub) == [2] && hub.find(&format!("{INFO}/PagePips/Pip1/On")).unwrap().active);
        assert!(i.dismiss());
        assert!(i.frame(&mut hub), "closed: on to the new mod");
        assert!(!hub.find(POPUP).unwrap().active && !i.dismiss());
        let _ = std::fs::remove_dir_all(&root);
    }
}
