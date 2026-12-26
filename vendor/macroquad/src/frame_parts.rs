//! RustTD6: what a frame's submission and the graphics card take, for the frame log (off unless `turn_on`).
//! The card's time comes from GL_TIME_ELAPSED queries around the frame's GL calls, read some frames later without waiting.
use miniquad::gl::*;
use std::cell::RefCell;

const RING: usize = 8;
const RESULT: GLenum = 0x8866;
const AVAILABLE: GLenum = 0x8867;

#[derive(Default)]
struct State {
    on: bool,
    made: bool,
    ids: [GLuint; RING],
    /// The frame each query measured, while its result is not read.
    of: [Option<u32>; RING],
    open: Option<usize>,
    frame: u32,
    submit: f64,
    gpu: Vec<(u32, f64)>,
}
thread_local!(static S: RefCell<State> = RefCell::new(State::default()));

pub fn turn_on() {
    S.with(|s| s.borrow_mut().on = true);
}
/// The number of the frame being drawn, and the seconds the last frame's submission (macroquad's end_frame) took.
pub fn now() -> (u32, f64) {
    S.with(|s| (s.borrow().frame, s.borrow().submit))
}
/// (frame, seconds on the graphics card) of the results that arrived since the last call.
pub fn gpu() -> Vec<(u32, f64)> {
    S.with(|s| std::mem::take(&mut s.borrow_mut().gpu))
}

pub(crate) fn begin() {
    S.with(|s| {
        let s = &mut *s.borrow_mut();
        if !s.on { return; }
        s.frame += 1;
        unsafe {
            if !s.made {
                glGenQueries(RING as _, s.ids.as_mut_ptr());
                s.made = true;
            }
            for i in 0..RING {
                let Some(f) = s.of[i] else { continue };
                let mut ready = 0;
                glGetQueryObjectiv(s.ids[i], AVAILABLE, &mut ready);
                if ready != 0 {
                    let mut ns = 0;
                    glGetQueryObjectui64v(s.ids[i], RESULT, &mut ns);
                    s.gpu.push((f, ns as f64 / 1e9));
                    s.of[i] = None;
                }
            }
            // (All still under way: this frame goes unmeasured.)
            if let Some(i) = s.of.iter().position(Option::is_none) {
                glBeginQuery(GL_TIME_ELAPSED, s.ids[i]);
                s.of[i] = Some(s.frame);
                s.open = Some(i);
            }
        }
    });
}
pub(crate) fn end(began: f64) {
    S.with(|s| {
        let s = &mut *s.borrow_mut();
        if s.open.take().is_some() { unsafe { glEndQuery(GL_TIME_ELAPSED) }; }
        s.submit = miniquad::date::now() - began;
    });
}
