//! Tapping map props (the player's side; the simulation only gets the name, Map.InteractableClicked):
//! OnClickHandler.OnSceneHit and InteractableClickSequence.InteractableClicked / Update, per client.
//!
//! OnSceneHit (VERIFIED-DECOMP @0x180524a30): nothing while locked, or within activationLockTime
//! (real seconds) of its last activation; the first click of a run notes the time; at
//! clicksBeforeActivate clicks: the lock time noted, clicks 0, activations + 1, OnActivate (the
//! wired InteractableClick tells the simulation), locked once activationsTillDestroy is reached.
//! clickInterval (OnClickHandler.Process): a run older than that starts over (INFERRED from the
//! field; every exported handler has -1).
//! InteractableClicked (VERIFIED-DECOMP @0x181827310): a completed sequence ignores taps; the
//! expected step's activation moves it on (timer = timeToBreakSequence) and the last one tells the
//! simulation (with syncToSimulation), completes it and starts over at 0; any other handler's
//! activation sets it back to 0. Update (@0x181827a90): a run's timer running out sets it to 0.
//!
//! The prop hit is the nearest BoxCollider on the way down from the camera (InGame.GetObjectFromPointer); its own
//! effect, sound and animation are this client's alone, wired to the simulation or not.

use crate::game::map_logic::{BoxDef, ClickDef, ClickHandlerDef, PlayedClip};
use crate::map_props::{sound, Cue};
use macroquad::math::{Quat, Vec3};
use std::collections::HashSet;

/// Where the pointer's way down enters the box: its height there. `p` is the point on the ground (clone frame); the
/// camera looks down at 60 degrees, so at height y the way is at z - y / tan 60.
fn hit(b: &BoxDef, p: [f32; 2]) -> Option<f32> {
    let back = Quat::from_array(b.rot).inverse();
    let from = back * (Vec3::new(p[0], 0.0, p[1]) - Vec3::from_array(b.center));
    let up = back * Vec3::new(0.0, 1.0, -1.0 / 60f32.to_radians().tan());
    let (mut low, mut high) = (f32::NEG_INFINITY, f32::INFINITY);
    for i in 0..3 {
        if up[i].abs() < 1e-6 {
            if from[i].abs() > b.half[i] {
                return None;
            }
            continue;
        }
        let (a, c) = ((-b.half[i] - from[i]) / up[i], (b.half[i] - from[i]) / up[i]);
        (low, high) = (low.max(a.min(c)), high.min(a.max(c)));
    }
    (low <= high).then_some(high)
}

#[derive(Default, Clone)]
struct Handler {
    clicks: i32,
    activations: i32,
    first_at: f64,
    lock_at: f64,
    locked: bool,
}

#[derive(Default)]
pub struct MapClicks {
    /// The game's frame at the last tap: fewer now is another game (all starts over).
    last_steps: u64,
    handlers: Vec<(i64, Handler)>,
    /// Per ClickDef: (currSeq, the time its timer runs out, sequenceCompleted).
    seqs: Vec<(usize, f64, bool)>,
    /// PlayAnimationOnClick activations' Animator.SetTrigger calls, (animator path, trigger), for
    /// the renderer to take (map_motion.rs). OnActivate (@0x180525090) runs them after the wired
    /// callback, each client on its own taps.
    pub anims: Vec<(String, String)>,
    /// PlayEffectOnClick's effects (name, place) and the sounds (map_sounds.json's key after the map, one at random,
    /// delays kept in fast-forward), for the renderer to take.
    pub effects: Vec<(String, [f32; 3])>,
    pub sounds: Vec<(String, bool, bool)>,
    /// RotateObjectOnClick's objects, by their handler (map_props.rs `Turns`).
    pub turns: Vec<i64>,
}

impl MapClicks {
    /// A tap at `p` (clone frame) at real time `now` (seconds): the indices in `defs` whose names
    /// go to the simulation. `off`: the scene's objects that are off now (map_props.rs). `open`: is this prop's box on now.
    pub fn tap(&mut self, props: &[ClickHandlerDef], defs: &[ClickDef], off: &HashSet<i64>, open: &dyn Fn(&ClickHandlerDef) -> bool, p: [f32; 2], now: f64, steps: u64) -> Vec<usize> {
        if steps < self.last_steps || self.seqs.len() != defs.len() {
            *self = MapClicks::default();
            self.seqs = vec![(0, 0.0, false); defs.len()];
        }
        self.last_steps = steps;
        let on = |h: &&ClickHandlerDef| !h.under.iter().any(|u| off.contains(u)) && open(h);
        let height = |h: &ClickHandlerDef| h.collider.as_ref().and_then(|b| hit(b, p));
        let Some(go) = props.iter().filter(on).filter_map(|h| Some((height(h)?, h.go))).max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1) else {
            return Vec::new();
        };
        // Every handler on that object gets the hit (several can share one).
        let mut activated: Vec<i64> = Vec::new();
        for h in props.iter().filter(|h| h.go == go) {
            let st = match self.handlers.iter().position(|x| x.0 == h.id) {
                Some(i) => &mut self.handlers[i].1,
                None => {
                    self.handlers.push((h.id, Handler::default()));
                    &mut self.handlers.last_mut().unwrap().1
                }
            };
            if st.locked || (st.activations > 0 && now - st.lock_at < h.lock as f64) {
                continue;
            }
            if h.interval > 0.0 && st.clicks > 0 && now - st.first_at > h.interval as f64 {
                st.clicks = 0;
            }
            if st.clicks == 0 {
                st.first_at = now;
            }
            st.clicks += 1;
            if st.clicks >= h.clicks.max(1) {
                st.lock_at = now;
                st.clicks = 0;
                st.activations += 1;
                if h.till > 0 && st.activations >= h.till {
                    st.locked = true;
                }
                activated.push(h.id);
            }
        }
        self.activate(props, defs, activated, now)
    }

    /// OnClickHandler.OnActivate of the handlers `activated`: their own looks and sounds, then what they are wired to (as `tap`'s result).
    pub fn activate(&mut self, props: &[ClickHandlerDef], defs: &[ClickDef], activated: Vec<i64>, now: f64) -> Vec<usize> {
        self.seqs.resize(defs.len(), (0, 0.0, false));
        for h in activated.iter().filter_map(|id| props.iter().find(|h| h.id == *id)) {
            if let Some(a) = &h.anim {
                self.anims.extend(a.paths.iter().map(|p| (p.clone(), a.trigger.clone())));
            }
            self.turns.extend(h.turn.iter().map(|_| h.id));
            self.effects.extend(h.fx.iter().map(|f| (f.effect.clone(), f.pos)));
            if let Some(Cue::Sound(id, any, same)) = sound(h.id, &h.sound) {
                self.sounds.push((id.to_string(), any, same));
            }
        }
        let mut out = Vec::new();
        for id in activated {
            for (i, d) in defs.iter().enumerate() {
                if d.handler.as_ref().is_some_and(|h| h.id == id) {
                    out.push(i);
                }
                if d.steps.is_empty() {
                    continue;
                }
                if !d.steps.iter().any(|h| h.id == id) {
                    continue;
                }
                let mut play = |clips: &[PlayedClip], at: &str| if !clips.is_empty() { self.sounds.push((format!("{}/{at}", d.id), false, true)) };
                let s = &mut self.seqs[i];
                if s.0 != 0 && now > s.1 {
                    s.0 = 0;
                }
                if s.2 {
                    play(&d.regular_sound, "regular");
                    continue;
                }
                if d.steps.get(s.0).is_some_and(|h| h.id == id) {
                    if let Some(clips) = d.step_sounds.get(s.0) {
                        play(clips, &s.0.to_string());
                    }
                    s.0 += 1;
                    s.1 = now + d.break_after as f64;
                    if s.0 == d.steps.len() {
                        *s = (0, 0.0, true);
                        if !d.local {
                            out.push(i);
                        }
                    }
                } else {
                    if s.0 == 0 { play(&d.regular_sound, "regular") } else { play(&d.fail_sound, "fail") }
                    s.0 = 0;
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(id: i64, go: i64, x: f32, clicks: i32, lock: f32) -> ClickHandlerDef {
        let collider = Some(BoxDef { center: [x, 0.0, 0.0], rot: [0.0, 0.0, 0.0, 1.0], half: [5.0; 3] });
        ClickHandlerDef { id, go, at: [x, 0.0], clicks, till: -1, lock, interval: -1.0, collider, ..Default::default() }
    }

    #[test]
    fn many_clicks_lock_and_sequences() {
        let clips = || vec![PlayedClip {}];
        let defs = vec![
            ClickDef { name: "Sword".into(), handler: Some(h(1, 10, 0.0, 3, 2.0)), ..Default::default() },
            ClickDef { name: "Seq".into(), id: 7, steps: vec![h(2, 20, 100.0, 1, -1.0), h(3, 30, 200.0, 1, -1.0)], break_after: 5.0,
                step_sounds: vec![clips(), clips()], regular_sound: clips(), fail_sound: clips(), ..Default::default() },
        ];
        let props = vec![h(1, 10, 0.0, 3, 2.0), h(2, 20, 100.0, 1, -1.0), h(3, 30, 200.0, 1, -1.0)];
        let mut m = MapClicks::default();
        let off = HashSet::new();
        let mut tap = |x: f32, now: f64| {
            let out = m.tap(&props, &defs, &off, &|_| true, [x, 0.0], now, 0);
            (out, std::mem::take(&mut m.sounds).into_iter().map(|s| s.0).collect::<Vec<_>>())
        };
        let none = || (vec![], Vec::<String>::new());
        assert_eq!((tap(1.0, 0.0), tap(1.0, 0.1)), (none(), none()));
        assert_eq!(tap(1.0, 0.2).0, vec![0], "third click");
        assert_eq!(tap(1.0, 1.0), none(), "locked 2 s");
        assert_eq!(tap(200.0, 3.0), (vec![], vec!["7/regular".into()]), "out of turn at the start");
        assert_eq!(tap(100.0, 3.1).1, ["7/0"]);
        assert_eq!(tap(100.0, 3.2).1, ["7/fail"], "back to 0");
        assert_eq!(tap(100.0, 3.3).1, ["7/0"]);
        assert_eq!(tap(200.0, 3.4), (vec![1], vec!["7/1".into()]));
        assert_eq!(tap(100.0, 4.0), (vec![], vec!["7/regular".into()]), "completed once");
    }

    /// The nearest box under the pointer, along the camera's slope, and none under an object that is off.
    #[test]
    fn the_nearest_box_is_tapped() {
        let mut high = h(1, 10, 0.0, 0, -1.0);
        high.collider = Some(BoxDef { center: [0.0, 40.0, 0.0], rot: [0.0, 0.0, 0.0, 1.0], half: [5.0; 3] });
        high.under = vec![99];
        high.fx = Some(crate::game::map_logic::TapFxDef { effect: "high".into(), pos: [0.0; 3] });
        let mut low = h(2, 20, 0.0, 0, -1.0);
        low.collider = Some(BoxDef { center: [0.0, 0.0, 23.0], rot: [0.0, 0.0, 0.0, 1.0], half: [5.0; 3] });
        low.fx = Some(crate::game::map_logic::TapFxDef { effect: "low".into(), pos: [0.0; 3] });
        let props = vec![low, high];
        let mut tapped = |off: &[i64], y: f32| {
            let mut m = MapClicks::default();
            m.tap(&props, &[], &off.iter().copied().collect(), &|h| !h.shut, [0.0, y], 0.0, 0);
            m.effects.pop().map(|e| e.0)
        };
        // (40 up is 23.1 further back on the screen.)
        assert_eq!(tapped(&[], 23.0).as_deref(), Some("high"));
        assert_eq!(tapped(&[99], 23.0).as_deref(), Some("low"));
        assert_eq!(tapped(&[], 0.0), None);
    }
}
