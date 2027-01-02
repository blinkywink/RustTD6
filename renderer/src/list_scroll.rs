//! The Challenge Editor's lists (Unity ScrollRects, one direction each) and its clicks, as the game's event system has them:
//! the wheel moves the list under the pointer, a press that moves drags it, a list let go while it moves runs on, and a button
//! is pressed when it is let go, unless the pointer dragged a list on the way.
use crate::uitree::Node;
use macroquad::prelude::*;

/// EventSystem.pixelDragThreshold: a press that moved this far is a drag.
pub const DRAG_THRESHOLD: f32 = 10.0;

/// A list of a screen: its window, what moves in it, its direction (0 across, 1 down) and its ScrollRect's sensitivity.
pub struct List {
    pub view: String,
    pub content: String,
    pub axis: usize,
    pub sensitivity: f32,
    /// Where the content stands unscrolled (its anchored position along the direction).
    pub start: f32,
    /// How long the content is, where its node doesn't say (canvas units).
    pub length: Option<f32>,
}

/// The pointer this frame (window pixels).
#[derive(Clone, Copy, Default)]
pub struct Pointer {
    pub at: Vec2,
    pub pressed: bool,
    pub held: bool,
    pub wheel: f32,
    pub dt: f32,
}

#[derive(Clone, Copy, Default)]
struct Slide { offset: f32, speed: f32, raw: f32 }

#[derive(Clone, Copy)]
struct Press { start: Vec2, last: Vec2, list: Option<usize>, moved: bool }

#[derive(Default)]
pub struct Lists {
    /// ScrollRect.m_MovementType Elastic (its m_Elasticity .1): a list gives a little past its ends and springs back.
    pub elastic: bool,
    slides: std::collections::HashMap<String, Slide>,
    press: Option<Press>,
}

/// A press let go: where it began and ended.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Click { pub start: Vec2, pub end: Vec2 }

impl Pointer {
    /// The mouse or the finger now, in a screen that isn't blocked.
    pub fn now() -> Self {
        let free = !crate::uitree::input_blocked();
        Self { at: mouse_position().into(), pressed: free && is_mouse_button_pressed(MouseButton::Left), held: is_mouse_button_down(MouseButton::Left),
            wheel: if free { crate::hud::wheel_notches() } else { 0.0 }, dt: get_frame_time() }
    }
}

/// How far down what a list shows reaches from its content's top (canvas units), whatever size its content's node says.
pub fn reach(n: &Node, content: &str, scale: f32) -> Option<f32> {
    fn low(n: &Node, most: &mut f32) {
        for c in n.children.iter().filter(|c| c.active) {
            if c.img.is_some() || c.txt.is_some() { *most = most.max(c.unclipped_screen.bottom()); }
            low(c, most);
        }
    }
    let c = n.active_node(content)?;
    let mut most = c.unclipped_screen.bottom();
    low(c, &mut most);
    Some((most - c.unclipped_screen.y) / scale.max(1e-4))
}

/// ScrollRect.RubberDelta: how far a list dragged to `raw` really goes, in a window `view` long.
fn bent(raw: f32, limit: f32, view: f32) -> f32 {
    let end = raw.clamp(0.0, limit);
    let over = raw - end;
    end + (1.0 - 1.0 / (over.abs() * 0.55 / view.max(1.0) + 1.0)) * view * over.signum()
}
/// Unity's Mathf.SmoothDamp.
fn smooth_damp(at: f32, to: f32, speed: &mut f32, time: f32, dt: f32) -> f32 {
    let omega = 2.0 / time;
    let x = omega * dt;
    let exp = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);
    let change = at - to;
    let temp = (*speed + omega * change) * dt;
    *speed = (*speed - omega * temp) * exp;
    let out = to + (change + temp) * exp;
    if (to - at > 0.0) == (out > to) { *speed = 0.0; return to; }
    out
}

impl Lists {
    pub fn offset(&self, content: &str) -> f32 { self.slides.get(content).map_or(0.0, |s| s.offset) }
    pub fn set_offset(&mut self, content: &str, offset: f32) { self.slides.insert(content.to_owned(), Slide { offset, speed: 0.0, raw: offset }); }
    /// Forgets the press (the screen changed under it).
    pub fn drop_press(&mut self) { self.press = None; }
    pub fn reset(&mut self) { *self = Self::default(); }

    /// One frame of `lists` (an inner one before the one it lies in). `scale`: window pixels per canvas unit; `keep`: the press
    /// belongs to something that takes drags itself (a slider). Returns the click if one ended.
    pub fn update(&mut self, n: &mut Node, lists: &[List], p: Pointer, scale: f32, keep: bool) -> Option<Click> {
        let dt = p.dt.clamp(0.0001, 0.1);
        let scale = scale.max(1e-4);
        let elastic = self.elastic;
        let under: Vec<usize> = lists.iter().enumerate().filter(|(_, l)| n.rect(&l.view).is_some_and(|r| r.contains(p.at))).map(|(i, _)| i).collect();
        if p.pressed {
            self.press = Some(Press { start: p.at, last: p.at, list: None, moved: false });
            if let Some(i) = under.first() { self.slides.entry(lists[*i].content.clone()).or_default().speed = 0.0; }
        }
        let mut pull = None;
        if let Some(press) = self.press.as_mut() {
            if !press.moved && !keep && press.start.distance(p.at) > DRAG_THRESHOLD {
                // (The list under the press takes the drag; a list across lets a drag down through to the one it lies in.)
                let way = (p.at - press.start).abs();
                let main = if way.x > way.y { 0 } else { 1 };
                let held = |l: &List| n.rect(&l.view).is_some_and(|r| r.contains(press.start));
                press.list = lists.iter().position(|l| held(l) && l.axis == main).or_else(|| lists.iter().position(held));
                press.moved = press.list.is_some();
            }
            if let (true, Some(i)) = (press.moved, press.list.filter(|i| *i < lists.len())) {
                pull = Some((i, (press.last - p.at) / scale));
            }
            press.last = p.at;
        }
        let wheel = if p.wheel != 0.0 && pull.is_none() { under.first().copied() } else { None };
        for (i, l) in lists.iter().enumerate() {
            let limit = self.limit(n, l, scale);
            let view = n.active_node(&l.view).map_or(0.0, |v| if l.axis == 0 { v.unclipped_screen.w } else { v.unclipped_screen.h }) / scale;
            let s = self.slides.entry(l.content.clone()).or_default();
            let sign = if l.axis == 1 { 1.0 } else { -1.0 };
            match pull {
                Some((k, d)) if k == i => {
                    let was = s.offset;
                    s.raw += d[l.axis];
                    s.offset = match limit { Some(limit) if elastic => bent(s.raw, limit, view), _ => s.raw };
                    s.speed += ((s.offset - was) / dt - s.speed) * (dt * 10.0).min(1.0);
                }
                _ if elastic && limit.is_some_and(|m| s.offset < 0.0 || s.offset > m) => {
                    // (ScrollRect.LateUpdate: back to the end, slower while the wheel turns.)
                    let end = s.offset.clamp(0.0, limit.unwrap_or(0.0));
                    s.offset = smooth_damp(s.offset, end, &mut s.speed, if wheel == Some(i) { 0.3 } else { 0.1 }, dt);
                    if s.speed.abs() < 1.0 { (s.speed, s.offset) = (0.0, if (s.offset - end).abs() < 1.0 { end } else { s.offset }); }
                }
                _ => {
                    // ScrollRect.m_DecelerationRate .135, and it stops under 1 unit a second.
                    s.speed *= 0.135_f32.powf(dt);
                    if s.speed.abs() < 1.0 { s.speed = 0.0; }
                    s.offset += s.speed * dt;
                }
            }
            if wheel == Some(i) {
                // (ScrollRect.OnScroll: down goes on down a list; along a list across it goes back.)
                s.offset -= sign * p.wheel * l.sensitivity;
                s.speed = 0.0;
            }
            if let Some(limit) = limit.filter(|_| !elastic) {
                let kept = s.offset.clamp(0.0, limit);
                if kept != s.offset { s.speed = 0.0; }
                s.offset = kept;
            }
            if !elastic || !matches!(pull, Some((k, _)) if k == i) { s.raw = s.offset; }
            let at = l.start + sign * s.offset;
            if let Some(c) = n.find_mut(&l.content) { c.rt.pos[l.axis] = at; }
        }
        if p.held { return None; }
        let press = self.press.take()?;
        (!press.moved).then_some(Click { start: press.start, end: p.at })
    }

    /// How far a list goes: what of its content its window doesn't show. None until it was laid out.
    fn limit(&self, n: &Node, l: &List, scale: f32) -> Option<f32> {
        let size = |r: Rect| if l.axis == 0 { r.w } else { r.h };
        let view = size(n.active_node(&l.view)?.unclipped_screen) / scale;
        if view <= 0.0 { return None; }
        let content = l.length.unwrap_or_else(|| n.find(&l.content).map_or(0.0, |c| size(c.unclipped_screen) / scale));
        Some((content - view).max(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Node {
        let mk = |name: &str, r: Rect| { let mut n = Node::from_json(&serde_json::json!({"name": name, "active": true})); n.screen = r; n.unclipped_screen = r; n };
        let mut root = mk("Root", Rect::new(0.0, 0.0, 500.0, 500.0));
        let mut down = mk("Down", Rect::new(0.0, 0.0, 400.0, 400.0));
        down.children.push(mk("Content", Rect::new(0.0, 0.0, 400.0, 1000.0)));
        let mut across = mk("Across", Rect::new(0.0, 100.0, 400.0, 100.0));
        across.children.push(mk("Content", Rect::new(0.0, 100.0, 900.0, 100.0)));
        down.children.push(across);
        root.children.push(down);
        root
    }
    fn lists() -> Vec<List> {
        let l = |view: &str, axis| List { view: view.into(), content: format!("{view}/Content"), axis, sensitivity: 150.0, start: 0.0, length: None };
        vec![l("Down/Across", 0), l("Down", 1)]
    }
    fn at(x: f32, y: f32) -> Pointer { Pointer { at: vec2(x, y), dt: 1.0 / 60.0, ..Default::default() } }

    #[test]
    fn a_press_let_go_is_a_click_and_a_drag_is_none() {
        let (mut n, mut s, l) = (tree(), Lists::default(), lists());
        assert_eq!(s.update(&mut n, &l, Pointer { pressed: true, held: true, ..at(10.0, 300.0) }, 1.0, false), None, "nothing on the way down");
        assert_eq!(s.update(&mut n, &l, at(12.0, 300.0), 1.0, false), Some(Click { start: vec2(10.0, 300.0), end: vec2(12.0, 300.0) }));
        assert_eq!(s.update(&mut n, &l, at(12.0, 300.0), 1.0, false), None, "once");
        s.update(&mut n, &l, Pointer { pressed: true, held: true, ..at(10.0, 300.0) }, 1.0, false);
        s.update(&mut n, &l, Pointer { held: true, ..at(10.0, 200.0) }, 1.0, false);
        assert_eq!(s.update(&mut n, &l, at(10.0, 200.0), 1.0, false), None, "a drag presses nothing");
        assert!(s.offset("Down/Content") >= 100.0);
        assert_eq!(n.find("Down/Content").unwrap().rt.pos.y, s.offset("Down/Content"));
    }

    #[test]
    fn every_end_is_reached_and_nothing_goes_past_it() {
        let (mut n, mut s, l) = (tree(), Lists::default(), lists());
        for _ in 0..10 { s.update(&mut n, &l, Pointer { wheel: -1.0, ..at(10.0, 300.0) }, 1.0, false); }
        assert_eq!(s.offset("Down/Content"), 600.0);
        for _ in 0..10 { s.update(&mut n, &l, Pointer { wheel: 1.0, ..at(10.0, 300.0) }, 1.0, false); }
        assert_eq!(s.offset("Down/Content"), 0.0);
        s.update(&mut n, &l, Pointer { pressed: true, held: true, ..at(390.0, 150.0) }, 1.0, false);
        for x in [300.0, 100.0, -200.0, -900.0] { s.update(&mut n, &l, Pointer { held: true, ..at(x, 150.0) }, 1.0, false); }
        assert_eq!((s.offset("Down/Across/Content"), n.find("Down/Across/Content").unwrap().rt.pos.x), (500.0, -500.0));
    }

    #[test]
    fn an_elastic_list_gives_past_its_end_and_springs_back() {
        let (mut n, mut s, l) = (tree(), Lists { elastic: true, ..Default::default() }, lists());
        s.update(&mut n, &l, Pointer { pressed: true, held: true, ..at(10.0, 100.0) }, 1.0, false);
        s.update(&mut n, &l, Pointer { held: true, ..at(10.0, 300.0) }, 1.0, false);
        let over = s.offset("Down/Content");
        assert!(over < -50.0 && over > -200.0, "{over}");
        for _ in 0..120 { s.update(&mut n, &l, at(10.0, 300.0), 1.0, false); }
        assert_eq!(s.offset("Down/Content"), 0.0);
        for _ in 0..12 { s.update(&mut n, &l, Pointer { wheel: -1.0, ..at(10.0, 300.0) }, 1.0, false); }
        for _ in 0..120 { s.update(&mut n, &l, at(10.0, 300.0), 1.0, false); }
        assert_eq!(s.offset("Down/Content"), 600.0);
    }

    #[test]
    fn a_drag_down_over_a_list_across_moves_the_one_it_lies_in() {
        let (mut n, mut s, l) = (tree(), Lists::default(), lists());
        s.update(&mut n, &l, Pointer { pressed: true, held: true, ..at(50.0, 190.0) }, 1.0, false);
        s.update(&mut n, &l, Pointer { held: true, ..at(50.0, 90.0) }, 1.0, false);
        assert!(s.offset("Down/Content") > 0.0 && s.offset("Down/Across/Content") == 0.0);
        // A slider's own drag moves none.
        let mut s = Lists::default();
        s.update(&mut n, &l, Pointer { pressed: true, held: true, ..at(50.0, 190.0) }, 1.0, true);
        s.update(&mut n, &l, Pointer { held: true, ..at(50.0, 90.0) }, 1.0, true);
        assert_eq!(s.offset("Down/Content"), 0.0);
    }

    #[test]
    fn a_list_let_go_runs_on_and_stops() {
        let (mut n, mut s, l) = (tree(), Lists::default(), lists());
        s.update(&mut n, &l, Pointer { pressed: true, held: true, ..at(10.0, 390.0) }, 1.0, false);
        for i in 1..6 { s.update(&mut n, &l, Pointer { held: true, ..at(10.0, 390.0 - 20.0 * i as f32) }, 1.0, false); }
        s.update(&mut n, &l, at(10.0, 290.0), 1.0, false);
        let let_go = s.offset("Down/Content");
        s.update(&mut n, &l, at(10.0, 290.0), 1.0, false);
        assert!(s.offset("Down/Content") > let_go);
        for _ in 0..600 { s.update(&mut n, &l, at(10.0, 290.0), 1.0, false); }
        let end = s.offset("Down/Content");
        s.update(&mut n, &l, at(10.0, 290.0), 1.0, false);
        assert_eq!(s.offset("Down/Content"), end);
    }

    #[test]
    fn rows_past_the_contents_own_size_count() {
        // (Hotkeys: more monkeys than the prefab had; the last rows and Advanced Hotkeys couldn't be reached.)
        let mut n = tree();
        assert_eq!(reach(&n, "Down/Content", 2.0), Some(500.0));
        let mut row = Node::from_json(&serde_json::json!({"name": "Row", "active": true, "comps": [{"type": "TextMeshProUGUI", "enabled": true, "m_text": "Bloonscrapper"}]}));
        row.unclipped_screen = Rect::new(0.0, 1500.0, 100.0, 40.0);
        n.find_mut("Down/Content").unwrap().children.push(row);
        assert_eq!(reach(&n, "Down/Content", 2.0), Some(770.0));
        n.set_active("Down/Content/Row", false);
        assert_eq!(reach(&n, "Down/Content", 2.0), Some(500.0));
    }
}
