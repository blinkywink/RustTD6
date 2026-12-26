//! Cross platform system time access and FPS counters.

use std::sync::atomic::{AtomicU64, Ordering};

// (rrbtd6) The fixed clock: frames since it was switched on, u64::MAX = off (the real clock).
static FIXED: AtomicU64 = AtomicU64::new(u64::MAX);
/// Its time at frame 0 (f64 bits): 1000 s, later than any time read while loading.
static BASE: AtomicU64 = AtomicU64::new(0x408f_4000_0000_0000);

/// (rrbtd6) From here on every frame lasts exactly 1/60 s, for `get_frame_time`, `get_time` and the
/// shaders' time, so two runs draw the same pictures (test pictures only).
pub fn use_fixed_clock() {
    FIXED.store(0, Ordering::Relaxed);
}

/// (rrbtd6) The fixed clock reads `t` seconds in this frame (pictures of an exact moment).
pub fn set_fixed_clock(t: f64) {
    FIXED.store(0, Ordering::Relaxed);
    BASE.store(t.to_bits(), Ordering::Relaxed);
}

pub(crate) fn fixed_clock_tick() {
    let n = FIXED.load(Ordering::Relaxed);
    if n != u64::MAX {
        FIXED.store(n + 1, Ordering::Relaxed);
    }
}

/// The fixed clock's time, if it is on.
pub(crate) fn fixed_time() -> Option<f64> {
    let n = FIXED.load(Ordering::Relaxed);
    (n != u64::MAX).then(|| f64::from_bits(BASE.load(Ordering::Relaxed)) + n as f64 / 60.0)
}

use crate::{get_context, text::draw_text};

/// Draws the current FPS on the screen. For extra customization, please use `draw_text` instead.
pub fn draw_fps() {
    draw_text(&format!("FPS: {}", get_fps()), 0., 16., 32., crate::WHITE);
}

/// Returns current FPS
pub fn get_fps() -> i32 {
    let context = get_context();

    (1. / context.frame_time) as i32
}

/// Returns duration in seconds of the last frame drawn
pub fn get_frame_time() -> f32 {
    let context = get_context();

    if crate::experimental::scene::in_fixed_update() {
        crate::experimental::scene::fixed_frame_time()
    } else if fixed_time().is_some() {
        1.0 / 60.0
    } else {
        context.frame_time as f32
    }
}

/// Returns elapsed wall-clock time in seconds since start
///
/// Note that as real world time progresses during computation,
/// the value returned will change. Therefore if you want
/// your game logic update to happen at the same *in-game* time
/// for all game objects, you should call this function once
/// save the value and reuse it throughout your code.
pub fn get_time() -> f64 {
    if let Some(t) = fixed_time() {
        return t;
    }
    let context = get_context();

    miniquad::date::now() - context.start_time
}
