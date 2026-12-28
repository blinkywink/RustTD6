//! A few threads that work out drawing data beside the main thread: started once, asleep while there is nothing to do. The results
//! come back in the order asked for, whoever made them. RRBTD6_NO_DRAWPOOL: everything on the main thread.
use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard};

pub struct Pool<T: Send + 'static> {
    state: Mutex<State<T>>,
    work: Condvar,
    finished: Condvar,
    run: fn(&mut T),
}
struct State<T> {
    queue: VecDeque<(usize, T)>,
    done: Vec<Option<T>>,
    /// Handed in and not in `done` yet.
    left: usize,
    idle: usize,
    failed: bool,
}

/// How many threads: three are enough for a frame's work. None with fewer than six cores: with four, they, the main thread, the
/// simulation's and the graphics driver's were in each other's way (50 towers, rounds 80-83: nothing won).
pub fn workers() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        if std::env::var_os("RRBTD6_NO_DRAWPOOL").is_some() || cfg!(target_arch = "wasm32") { return 0; }
        // (RRBTD6_DRAWPOOL=<threads>: as on a computer with that many cores to spare.)
        if let Some(n) = std::env::var("RRBTD6_DRAWPOOL").ok().and_then(|v| v.parse().ok()) { return n; }
        if std::thread::available_parallelism().map_or(1, |n| n.get()) < 6 { 0 } else { 3 }
    })
}

impl<T: Send + 'static> Pool<T> {
    /// Its threads live as long as the program. None if not one could be started.
    pub fn start(threads: usize, run: fn(&mut T)) -> Option<&'static Self> {
        let pool: &'static Self = Box::leak(Box::new(Self {
            state: Mutex::new(State { queue: VecDeque::new(), done: Vec::new(), left: 0, idle: 0, failed: false }),
            work: Condvar::new(),
            finished: Condvar::new(),
            run,
        }));
        let started = (0..threads).filter(|k| std::thread::Builder::new().name(format!("draw {k}")).spawn(move || pool.worker()).is_ok()).count();
        (started > 0).then_some(pool)
    }
    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn worker(&self) {
        let mut s = self.lock();
        loop {
            let Some((at, mut job)) = s.queue.pop_front() else {
                s.idle += 1;
                s = self.work.wait(s).unwrap_or_else(|e| e.into_inner());
                s.idle -= 1;
                continue;
            };
            drop(s);
            let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.run)(&mut job))).is_ok();
            s = self.lock();
            s.failed |= !ok;
            s.done[at] = Some(job);
            s.left -= 1;
            if s.left == 0 { self.finished.notify_all(); }
        }
    }
    /// Hands in jobs; their places continue those since the last `join`.
    pub fn send(&self, jobs: impl IntoIterator<Item = T>) {
        let mut s = self.lock();
        for job in jobs {
            let at = s.done.len();
            s.done.push(None);
            s.left += 1;
            s.queue.push_back((at, job));
        }
        let wake = s.idle.min(s.queue.len());
        drop(s);
        for _ in 0..wake { self.work.notify_one(); }
    }
    /// All jobs handed in since the last `join`, done, in that order. This thread helps with what nobody has begun.
    pub fn join(&self) -> Vec<T> {
        let mut s = self.lock();
        while let Some((at, mut job)) = s.queue.pop_front() {
            drop(s);
            (self.run)(&mut job);
            s = self.lock();
            s.done[at] = Some(job);
            s.left -= 1;
        }
        while s.left > 0 { s = self.finished.wait(s).unwrap_or_else(|e| e.into_inner()); }
        assert!(!s.failed, "a drawing job failed");
        std::mem::take(&mut s.done).into_iter().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn results_keep_their_order() {
        let pool = Pool::start(3, |v: &mut (u64, u64)| v.1 = (0..v.0 % 7 * 1000).fold(v.0, |a, b| a ^ b.wrapping_mul(31))).unwrap();
        for round in 0..200u64 {
            let n = round % 40;
            for k in 0..n { pool.send([(k + round, 0)]); }
            let got = pool.join();
            assert_eq!(got.len() as u64, n);
            for (k, v) in got.into_iter().enumerate() {
                let x = k as u64 + round;
                assert_eq!(v, (x, (0..x % 7 * 1000).fold(x, |a, b| a ^ b.wrapping_mul(31))));
            }
        }
    }
}
