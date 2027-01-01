//! RRBTD6_TEXT_CHECK=1 (automatic runs): names every text of the interface that is drawn wider or taller than its own box, once each:
//! `text over: <language> | <node> | <wider by, box widths> | <taller by, box heights> | <wrap> | <text>`. The game lets such a text run
//! past its box too, so only one that is worse than in English is a finding (`tools/ui/text_check.py` compares the languages).
use std::cell::RefCell;
use std::collections::HashSet;

pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("RRBTD6_AUTOTEST").is_some() && std::env::var_os("RRBTD6_TEXT_CHECK").is_some())
}

/// RRBTD6_TEXT_CHECK=<frames>: every so many frames (from frame 60) the next of the game's languages, English first.
pub fn next_language(frame: u32) -> Option<i64> {
    if !on() { return None; }
    static STEP: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    let step = (*STEP.get_or_init(|| std::env::var("RRBTD6_TEXT_CHECK").ok()?.parse().ok().filter(|&n| n > 1)))?;
    let n = frame.checked_sub(60).filter(|n| n % step == 0)? / step;
    thread_local!(static LAST: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) });
    if LAST.replace(Some(n)) == Some(n) { return None; }
    let l = crate::lang::LANGUAGES.get(n as usize + 1)?;
    println!("text language: {}", l.name);
    Some(l.id)
}

/// How far a text `drawn` wide and high runs past its `boxed` size, as shares of the box. None: it fits (2% is rounding).
pub fn over(drawn: [f32; 2], boxed: [f32; 2]) -> Option<[f32; 2]> {
    let o = [0, 1].map(|i| (drawn[i] / boxed[i].max(1.0) - 1.0).max(0.0));
    (o[0] > 0.02 || o[1] > 0.02).then_some(o)
}

pub fn drawn(node: &str, text: &str, wrap: bool, drawn: [f32; 2], boxed: [f32; 2]) {
    thread_local!(static SEEN: RefCell<HashSet<(i64, String, String)>> = RefCell::new(HashSet::new()));
    if !SEEN.with_borrow_mut(|s| s.insert((crate::lang::active().id, node.to_string(), text.to_string()))) {
        return;
    }
    let o = over(drawn, boxed).unwrap_or_default();
    println!("text over: {} | {node} | {:.2} | {:.2} | {} | {}", crate::lang::active().name, o[0], o[1], wrap as u8, text.replace('\n', "/"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_text_past_its_box_is_told() {
        assert_eq!(super::over([100.0, 20.0], [100.0, 20.0]), None);
        assert_eq!(super::over([101.0, 20.0], [100.0, 20.0]), None);
        assert_eq!(super::over([150.0, 20.0], [100.0, 20.0]), Some([0.5, 0.0]));
        assert_eq!(super::over([50.0, 30.0], [100.0, 20.0]), Some([0.0, 0.5]));
    }
}
