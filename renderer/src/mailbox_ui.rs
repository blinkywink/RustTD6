//! The Mailbox's screen (BTD6's MailboxUI: MailboxScreen, MailboxLetter) and an opened letter
//! (MailLetterPopup). What the letters are and which are new: mailbox.rs.
//!
//! VERIFIED-DECOMP (58.2): a row's panel or its Open button opens the letter, which makes it read
//! (its NewPip goes); the bin shows on read letters while the delete button at the bottom right is
//! on (MailboxLetter.DeleteToggled; IsDeletionEnabled is static, off when the game starts); a
//! delete asks nothing for these two kinds (`confirmDeletion` holds only Sweepstakes).
//!
//! Ours (DEVIATIONS.md): patch notes open in the same popup as other letters, and a letter's link
//! has its address under the text and a button beside OK.
use super::button_motion::ButtonMotion;
use super::apply_animation;
use crate::list_scroll::{Click, List, Lists, Pointer};
use crate::mailbox::{self, Kind, Letter};
use crate::uitree::{draw_tree, Ctx, Node, R};
use macroquad::prelude::*;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const BASE: &str = "Canvas/Mailbox/Container";
const CONTENT: &str = "Canvas/Mailbox/Container/ScrollGroup/Viewport/Content";
const EMPTY: &str = "Canvas/Mailbox/Container/ScrollGroup/Viewport/NoMailItem";
const BIN_INFO: &str = "Canvas/Mailbox/Container/BinToggleInfoPopup";
const PIP: &str = "MailActionContainer/OpenButtonContainer/NewPip";
const BIN: &str = "MailActionContainer/BinBtn";
/// MailboxLetter.IsDeletionEnabled.
static DELETING: AtomicBool = AtomicBool::new(false);

fn clock() -> f64 { if cfg!(test) { 0.0 } else { get_time() } }

struct Template { kind: Kind, name: &'static str, node: Node, open: &'static str }

pub(super) struct Inbox {
    root: PathBuf,
    runtime: Value,
    templates: Vec<Template>,
    /// The letters listed, whether each is new, and where its Open button is.
    rows: Vec<(Letter, bool, &'static str)>,
    built: Option<u64>,
    began: f64,
    motion: ButtonMotion,
    /// The rows' own animators (pips).
    clips: Value,
    info: Option<f64>,
    /// The letter just opened: frontend.rs shows it.
    pub(super) opened: Option<Letter>,
}

impl Inbox {
    pub(super) fn new(root: &Path, node: &mut Node) -> Self {
        let runtime = std::fs::read(root.join("ui/runtime/MailboxUI.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let mut templates = Vec::new();
        if let Some(content) = node.find_mut(CONTENT) {
            for t in std::mem::take(&mut content.children) {
                let (kind, name, open) = match t.name.as_str() {
                    "LetterTemplate_Generic" => (Kind::Generic, "LetterTemplate_Generic", "MailActionContainer/OpenButtonContainer/Open/OpenBtn"),
                    "LetterTemplate_PatchNotes" => (Kind::PatchNotes, "LetterTemplate_PatchNotes", "MailActionContainer/OpenButtonContainer/View/OpenBtn"),
                    _ => continue,
                };
                templates.push(Template { kind, name, node: t, open });
            }
        }
        // (No codes to redeem, DEVIATIONS.md; ShowDeleteBtn / HideDeleteBtn are off in the game too.)
        for path in ["CodeRedeemButton", "ShowDeleteBtn", "HideDeleteBtn", "BinToggleInfoPopup"] { node.set_active(&format!("{BASE}/{path}"), false); }
        node.set_active("Canvas/Mailbox/JewelBar", false);
        node.set_active(EMPTY, true);
        let mut inbox = Self { root: root.to_owned(), runtime, templates, rows: Vec::new(), built: None, began: 0.0, motion: Default::default(), clips: Value::Null, info: None, opened: None };
        inbox.show_bin(node);
        inbox
    }
    /// The screen was opened again: the list anew (a letter may have run out meanwhile).
    pub(super) fn reopen(&mut self) { self.built = None; }

    fn show_bin(&mut self, node: &mut Node) {
        let on = DELETING.load(Ordering::Relaxed);
        node.set_active(&format!("{BASE}/BinToggle/SelectedBackground"), on);
        node.set_active(&format!("{BASE}/BinToggle/DisabledBackground"), !on);
        for (i, (_, new, _)) in self.rows.iter().enumerate() { node.set_active(&format!("{CONTENT}/Letter{i}/{BIN}"), on && !new); }
    }

    /// MailboxScreen.UpdateMessages: a row per letter.
    fn show(&mut self, node: &mut Node, letters: Vec<(Letter, bool)>, now: f64) {
        let language = crate::lang::active().id;
        let (mut rows, mut nodes, mut animators) = (Vec::new(), Vec::new(), Vec::new());
        for (letter, new) in letters {
            let Some(t) = self.templates.iter().find(|t| t.kind == letter.kind) else { continue };
            let i = rows.len();
            let mut n = t.node.clone();
            n.name = format!("Letter{i}");
            n.active = true;
            let words = letter.words(language);
            // (An unread letter's pip pops up again only when it comes to the list.)
            for (path, text) in [("Description", words.title), ("Date", mailbox::date_text(&letter, language, mailbox::zone(letter.date)))] {
                as_written(&mut n, path, &text);
            }
            n.set_active(PIP, new);
            let from = format!("{CONTENT}/{}", t.name);
            for a in self.runtime["animators"].as_array().into_iter().flatten().filter(|a| a["path"].as_str().is_some_and(|p| p.starts_with(&from))) {
                let text = a.to_string().replace(&format!("{}/", t.name), &format!("Letter{i}/"));
                animators.extend(serde_json::from_str::<Value>(&text));
            }
            rows.push((letter, new, t.open));
            nodes.push(n);
        }
        self.rows = rows;
        self.clips = json!({ "animators": animators });
        self.motion = ButtonMotion::from_runtime(&self.clips);
        self.began = now;
        if let Some(content) = node.find_mut(CONTENT) { content.children = nodes; }
        node.set_active(EMPTY, self.rows.is_empty());
        self.show_bin(node);
    }

    /// One frame; `click`: a press of the list just let go.
    pub(super) fn frame(&mut self, node: &mut Node, click: Option<Click>, presented: bool) {
        mailbox::update(&self.root);
        let now = get_time();
        if self.built != Some(mailbox::generation()) {
            self.built = Some(mailbox::generation());
            let letters = mailbox::list(&self.root);
            self.show(node, letters, now);
        }
        if !presented { self.began = now; }
        self.motion.update(node);
        apply_animation(node, &self.clips, "GlobalPipAnimation", "scale", Some((now - self.began) as f32));
        crate::uitree::list_clicks(Some(click));
        let mut pressed = None;
        for (i, (_, new, open)) in self.rows.iter().enumerate() {
            let row = format!("{CONTENT}/Letter{i}");
            if DELETING.load(Ordering::Relaxed) && !new && node.clicked(&format!("{row}/{BIN}")) { pressed = Some((i, true)); }
            else if node.clicked(&format!("{row}/{open}")) || node.clicked(&format!("{row}/PanelButton")) { pressed = pressed.or(Some((i, false))); }
        }
        crate::uitree::list_clicks(None);
        self.press(pressed);
        if node.clicked(&format!("{BASE}/BinToggle")) { self.toggle_bins(node); }
        // HoverableInfoPopup: while the pointer is on it (a finger: while it is held there).
        let finger = cfg!(any(target_os = "ios", target_os = "android"));
        let hover = !crate::uitree::input_blocked() && (!finger || is_mouse_button_down(MouseButton::Left))
            && node.active_node(&format!("{BASE}/BinToggle")).is_some_and(|n| n.screen.contains(mouse_position().into()));
        self.info = if hover { self.info.or(Some(now)) } else { None };
        node.set_active(BIN_INFO, hover);
        if let Some(since) = self.info { apply_animation(node, &self.runtime, "PopUpTextBox", "PopUpTextBoxIn", Some((now - since) as f32)); }
    }
}

impl Inbox {
    /// A row's bin (true) or the row itself was pressed. The list is built again on the next frame.
    fn press(&mut self, pressed: Option<(usize, bool)>) {
        let Some((i, bin)) = pressed else { return };
        let letter = &self.rows[i].0;
        if bin {
            crate::ui_sound::play("MailboxScreen.clickSound", 1.0, "MailboxScreen.DeleteMessage");
            mailbox::delete(&self.root, &letter.id);
        } else {
            crate::ui_sound::play("MailboxScreen.clickSound", 1.0, "MailboxScreen.OpenMessage");
            mailbox::opened(&self.root, &letter.id);
            self.opened = Some(letter.clone());
        }
    }
    fn toggle_bins(&mut self, node: &mut Node) {
        crate::ui_sound::play("MailboxScreen.clickSound", 1.0, "MailboxScreen.ToggleDeletion");
        DELETING.fetch_xor(true, Ordering::Relaxed);
        self.show_bin(node);
    }
}

/// A letter's own words: shown as they are, never looked up as one of the game's texts.
fn as_written(node: &mut Node, path: &str, text: &str) {
    if let Some(t) = node.find_mut(path).and_then(|n| n.txt.as_mut()) {
        t.text = text.to_owned();
        t.as_is = true;
    }
}

// ---- the opened letter

const PANEL: &str = "Panel/BGGeneric";
const VIEW: &str = "Panel/BGGeneric/Group/Scroll";
const TEXT: &str = "Panel/BGGeneric/Group/Scroll/LayoutGroup";
/// VerticalLayoutGroup of MailLetterPopup's LayoutGroup: its padding. GAP: before the address.
const PAD: f32 = 50.0;
const GAP: f32 = 80.0;

/// MailLetterPopup, its nodes as in BTD6's prefab (which setup doesn't extract: laid out here).
pub(super) struct LetterPopup {
    node: Node,
    url: Option<String>,
    lists: Lists,
    began: f64,
    backdrop: Option<crate::menus::Backdrop>,
}
fn rect(name: &str, min: [f32; 2], max: [f32; 2], pos: [f32; 2], size: [f32; 2]) -> Value {
    json!({"name": name, "active": true, "comps": [], "children": [],
        "rect": {"anchor_min": min, "anchor_max": max, "pos": pos, "size": size, "pivot": [0.5, 0.5], "scale": [1.0, 1.0], "rot_z": 0.0}})
}
fn image(mut node: Value, sprite: &str, more: Option<&str>) -> Value {
    let mut comps = vec![json!({"type": "Image", "enabled": true, "m_Type": 1, "m_FillCenter": 1, "m_PixelsPerUnitMultiplier": 1.0, "color": [1.0, 1.0, 1.0, 1.0], "sprite": sprite, "atlas": "Ui"})];
    comps.extend(more.map(|t| json!({"type": t, "enabled": true})));
    node["comps"] = json!(comps);
    node
}
impl LetterPopup {
    pub(super) fn open(root: &Path, letter: &Letter, open_label: &str) -> Option<Self> {
        let words = letter.words(crate::lang::active().id);
        // (Its fonts and outlines: CommonPopup's, INFERRED the same.)
        let common = Node::load(&root.join("ui/prefabs/CommonPopup.json"))?;
        let style = |part: &str| common.find(&format!("AnimatedObject/Layout/{part}")).and_then(|n| n.txt.clone());
        let (title, body) = (style("Banner/Title")?, style("Body")?);
        let button = style("Buttons/ConfirmButton/ConfirmText").unwrap_or_else(|| title.clone());
        let half = |x: f32| [x, 0.0];
        let label = || rect("Text", [0.0, 0.0], [1.0, 1.0], [0.0, 0.0], [-92.4, -46.4]);
        let node = |v: Value, children: Vec<Node>| { let mut n = Node::from_json(&v); n.children = children; n };
        let text = |v: Value, style: &crate::uitree::Txt, size: f32, min: f32, own: bool, words: &str| {
            let mut n = Node::from_json(&v);
            let mut t = style.clone();
            (t.size, t.max, t.min, t.auto, t.wrap, t.text, t.as_is) = (size, size, min, true, true, words.to_owned(), own);
            n.txt = Some(t);
            n
        };
        let mut message = text(rect("Message", [0.5, 1.0], [0.5, 1.0], [0.0, 0.0], [2389.4, 200.0]), &body, 80.0, 55.0, true, &words.text);
        let mut address = text(rect("Address", [0.5, 1.0], [0.5, 1.0], [0.0, 0.0], [2389.4, 80.0]), &body, 60.0, 30.0, true, letter.url.as_deref().unwrap_or(""));
        address.active = letter.url.is_some();
        let rtl = words.text.chars().any(crate::lang::is_rtl_char);
        for (n, right) in [(&mut message, rtl), (&mut address, false)] {
            n.rt.pivot.y = 1.0;
            if let Some(t) = &mut n.txt { (t.auto, t.h, t.v) = (false, if right { 4 } else { 1 }, 256); }
        }
        let mut column = node(rect("LayoutGroup", [0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [0.0, 0.0]), vec![message, address]);
        column.rt.pivot.y = 1.0;
        // (1156.6 high in the game, from the top, with the gifts below: ours has none, so all of it.)
        let mut scroll = rect("Scroll", [0.5, 0.0], [0.5, 1.0], [0.0, 0.0], [2389.4, 0.0]);
        scroll["comps"] = json!([{"type": "RectMask2D", "enabled": true}]);
        let group = node(image(rect("Group", [0.0, 0.0], [1.0, 1.0], [0.0, -18.55], [-157.02, -302.9]), "BlueInsertPanelRound", None), vec![node(scroll, vec![column])]);
        let mut parts = vec![
            text(rect("Title", [0.0, 1.0], [1.0, 1.0], [0.0, -90.0], [-320.0, 160.0]), &title, 100.0, 50.0, true, &words.title),
            group,
        ];
        // OK (600 wide) in the middle; with a link, its button (ClaimBtn's 810) to the left of it.
        let (ok, link) = if letter.url.is_some() { (435.0, Some(-330.0)) } else { (0.0, None) };
        if let Some(x) = link {
            let own = !words.link.is_empty();
            parts.push(node(image(rect("LinkBtn", half(0.5), half(0.5), [x, -22.0], [810.16, 220.0]), "GreenBtnLong", Some("Button")),
                vec![text(label(), &button, 90.0, 30.0, own, if own { &words.link } else { open_label })]));
        }
        parts.push(node(image(rect("OkBtn", half(0.5), half(0.5), [ok, -22.0], [600.0, 220.0]), "GreenBtnLong", Some("Button")), vec![text(label(), &button, 90.0, 30.0, false, "OK")]));
        let bg = node(image(rect("BGGeneric", [0.0, 0.0], [1.0, 1.0], [0.0, 0.0], [-1240.0, -660.0]), "MainBGPanelBlue", None), parts);
        let panel = node(rect("Panel", [0.5, 0.0], [0.5, 1.0], [0.0, 0.0], [3840.0, 0.0]), vec![bg]);
        let root_node = node(rect("MailLetterPopup", [0.0, 0.0], [1.0, 1.0], [0.0, 0.0], [0.0, 0.0]), vec![panel]);
        Some(Self { node: root_node, url: letter.url.clone(), lists: Lists::default(), began: clock(), backdrop: None })
    }

    /// The message as high as its lines, the address under it, the column around both.
    fn lay_out(&mut self, ctx: &Ctx) {
        let mut y = PAD;
        for part in ["Message", "Address"] {
            let Some(n) = self.node.find_mut(&format!("{TEXT}/{part}")).filter(|n| n.active) else { continue };
            let Some(t) = &n.txt else { continue };
            let wrapped = crate::lang::as_written(|| ctx.fonts.wrap(&t.font, &t.text, t.size, t.spacing, n.rt.size.x + 0.5));
            let high = crate::lang::as_written(|| ctx.fonts.line_size(&t.font, &wrapped, t.size, t.spacing)).y;
            n.rt.size.y = high;
            n.rt.pos.y = -y;
            y += n.rt.size.y + GAP;
        }
        if let Some(n) = self.node.find_mut(TEXT) { n.rt.size.y = y - GAP + PAD; }
    }

    /// Draws it over the screen; true once it is closed.
    pub(super) fn draw(&mut self, full: R, ctx: &mut Ctx) -> bool {
        if self.backdrop.is_none() { self.backdrop = Some(crate::menus::Backdrop::capture_sharp()); }
        if let Some(b) = &self.backdrop { b.draw(); }
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.35));
        crate::uitree::block_input(false);
        crate::controller::curtain();
        let t = ((get_time() - self.began) / 0.25).clamp(0.0, 1.0) as f32;
        if let Some(n) = self.node.find_mut("Panel") { n.rt.scale = Vec2::splat(1.0 - (1.0 - t).powi(3)); }
        self.lay_out(ctx);
        draw_tree(&mut self.node, full, ctx);
        if t < 1.0 { return false; }
        let list = List { view: VIEW.into(), content: TEXT.into(), axis: 1, sensitivity: 150.0, start: 0.0, length: None };
        self.lists.update(&mut self.node, &[list], Pointer::now(), ctx.scale, false);
        if let Some(url) = self.url.as_ref().filter(|_| self.node.clicked(&format!("{PANEL}/LinkBtn"))) {
            crate::ui_sound::play("MailLetterPopup.clickSound", 1.0, "MailLetterPopup.Link");
            crate::support_popup::open_link(url);
        }
        let close = self.node.clicked(&format!("{PANEL}/OkBtn")) || is_key_pressed(KeyCode::Escape);
        if close { crate::ui_sound::play("MailLetterPopup.closeSound", 1.0, "MailLetterPopup.Close"); }
        close
    }
}

#[cfg(test)]
#[path = "mailbox_ui_tests.rs"]
mod tests;
