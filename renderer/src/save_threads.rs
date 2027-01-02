//! Saves made beside the game (a win, a round's XP, an Insta Monkey): each on its own thread, so a slow disk never
//! holds a picture up, and all of them waited for before the program ends. A program that returns from `main` ends its
//! threads where they are: closing the window right after a win lost the medal and the Monkey Money.
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

/// How long a disk gets for the last saves once the window is gone.
const LIMIT: Duration = Duration::from_secs(10);

pub struct Saves {
    running: Mutex<usize>,
    done: Condvar,
}
static SAVES: Saves = Saves::new();

/// Counts one save until it is over, also when it panics or its thread can't be made.
struct Running(&'static Saves);
impl Drop for Running {
    fn drop(&mut self) {
        *self.0.running.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
        self.0.done.notify_all();
    }
}

impl Saves {
    const fn new() -> Self {
        Self { running: Mutex::new(0), done: Condvar::new() }
    }
    fn spawn(&'static self, save: impl FnOnce() + Send + 'static) {
        *self.running.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        let running = Running(self);
        std::thread::spawn(move || {
            let _running = running;
            save();
        });
    }
    /// Waits for the saves still going, `limit` at most; whether all are done.
    fn finish(&self, limit: Duration) -> bool {
        let until = Instant::now() + limit;
        let mut running = self.running.lock().unwrap_or_else(|e| e.into_inner());
        while *running > 0 {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            running = self.done.wait_timeout(running, left).unwrap_or_else(|e| e.into_inner()).0;
        }
        true
    }
}

/// Runs `save` on its own thread.
pub fn spawn(save: impl FnOnce() + Send + 'static) {
    SAVES.spawn(save);
}

/// Before the program ends: the saves still going are let finish.
pub fn finish() {
    if !SAVES.finish(LIMIT) {
        eprintln!("exit: a save was still not written after {} s", LIMIT.as_secs());
    }
}

/// macOS ends the program itself (Cmd-Q, the menu, logging out): `main` is never returned to, but this still runs.
pub fn finish_at_exit() {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn atexit(run: extern "C" fn()) -> std::ffi::c_int;
        }
        extern "C" fn last() {
            finish();
        }
        // SAFETY: the C library's own; `last` stays for the whole program.
        unsafe { atexit(last) };
    }
}

#[cfg(test)]
mod tests {
    use super::Saves;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Duration;

    #[test]
    fn the_end_waits_for_the_saves_still_going() {
        static OWN: Saves = Saves::new();
        static WRITTEN: AtomicU32 = AtomicU32::new(0);
        assert!(OWN.finish(Duration::ZERO), "nothing to wait for");
        for _ in 0..3 {
            OWN.spawn(|| {
                std::thread::sleep(Duration::from_millis(150));
                WRITTEN.fetch_add(1, Ordering::SeqCst);
            });
        }
        assert!(OWN.finish(Duration::from_secs(30)));
        assert_eq!(WRITTEN.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn a_disk_that_hangs_does_not_keep_the_program_open() {
        static OWN: Saves = Saves::new();
        let (free, held) = std::sync::mpsc::channel::<()>();
        OWN.spawn(move || {
            let _ = held.recv();
        });
        assert!(!OWN.finish(Duration::from_millis(50)));
        drop(free);
        assert!(OWN.finish(Duration::from_secs(30)));
    }
}
