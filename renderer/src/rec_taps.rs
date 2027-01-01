//! A recording's taps on the map, for our pictures of it (RRBTD6_PLAY_REC): RRBTD6_REC_TAPS="step:select@x@y,step:confirm,
//! step:cancel,step:prop@id@id...", written by tools/rec/popup_compare.py. Each runs once the game has reached that sim step: a tap on the
//! ground (clone frame), a press on RemovablePanel, or the activation of props' handlers (SimRecorder calls OnClickHandler.OnActivate itself,
//! so neither the pointer nor clicksBeforeActivate counts).

#[derive(Clone, Debug, PartialEq)]
pub enum Tap {
    Select([f32; 2]),
    Panel(crate::removable_panel::Press),
    Props(Vec<i64>),
}

fn parse(text: &str) -> Vec<(u64, Tap)> {
    let one = |e: &str| {
        let (step, what) = e.trim().split_once(':')?;
        let mut f = what.split('@');
        let tap = match f.next()? {
            "select" => Tap::Select([f.next()?.parse().ok()?, f.next()?.parse().ok()?]),
            "confirm" => Tap::Panel(crate::removable_panel::Press::Confirm),
            "cancel" => Tap::Panel(crate::removable_panel::Press::Cancel),
            "prop" => Tap::Props(f.filter_map(|v| v.parse().ok()).collect()),
            _ => return None,
        };
        Some((step.parse().ok()?, tap))
    };
    text.split(',').filter_map(one).collect()
}

#[derive(Default)]
pub struct Taps(std::collections::VecDeque<(u64, Tap)>);

impl Taps {
    pub fn read() -> Self {
        let on = std::env::var_os("RRBTD6_AUTOTEST").is_some();
        Taps(std::env::var("RRBTD6_REC_TAPS").ok().filter(|_| on).map(|v| parse(&v)).unwrap_or_default().into())
    }
    /// The next one due at `step`.
    pub fn next(&mut self, step: u64) -> Option<Tap> {
        let tap = self.0.pop_front_if(|t| t.0 <= step)?.1;
        eprintln!("autotest: step {step} {tap:?}");
        Some(tap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_runs_in_order() {
        let mut t = Taps(parse("12:select@-4.5@30,20:confirm,20:prop@7@9,x:cancel").into());
        assert_eq!(t.next(11), None);
        assert_eq!(t.next(12), Some(Tap::Select([-4.5, 30.0])));
        assert_eq!(t.next(12), None);
        assert_eq!(t.next(25), Some(Tap::Panel(crate::removable_panel::Press::Confirm)));
        assert_eq!(t.next(25), Some(Tap::Props(vec![7, 9])));
        assert_eq!(t.next(99), None);
    }
}
