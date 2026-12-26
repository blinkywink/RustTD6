//! RRBTD6_MEM_REPORT=1: where the memory goes, one line about every five seconds on stderr (animation frames, sounds, effects,
//! textures and buffers, and the process as a whole). A build with the `mem_count` feature also counts every live allocation by size.

#[cfg(feature = "mem_count")]
pub mod count {
    use std::alloc::{GlobalAlloc, Layout};
    use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
    pub const LIMITS: [usize; 6] = [256, 4096, 65_536, 1 << 20, 4 << 20, usize::MAX];
    pub static LIVE: [AtomicIsize; 6] = [const { AtomicIsize::new(0) }; 6];
    fn add(size: usize, sign: isize) {
        let k = LIMITS.iter().position(|&l| size <= l).unwrap_or(5);
        LIVE[k].fetch_add(size as isize * sign, Relaxed);
    }
    pub struct Counting;
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 { add(l.size(), 1); unsafe { mimalloc::MiMalloc.alloc(l) } }
        unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 { add(l.size(), 1); unsafe { mimalloc::MiMalloc.alloc_zeroed(l) } }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) { add(l.size(), -1); unsafe { mimalloc::MiMalloc.dealloc(p, l) } }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { add(l.size(), -1); add(n, 1); unsafe { mimalloc::MiMalloc.realloc(p, l, n) } }
    }
}

/// Whether the report is on.
pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var_os("RRBTD6_MEM_REPORT").is_some();
        #[cfg(windows)]
        if on && std::env::var_os("RRBTD6_MEM_TEXTURES").is_some() { let _ = macroquad::miniquad::gpu_mem::OUTSIDE.set(|| areas().1.iter().sum::<usize>()); }
        macroquad::miniquad::gpu_mem::WATCH.store(on, std::sync::atomic::Ordering::Relaxed);
        on
    })
}

/// The process's private memory by who asked for it: the allocator's own areas against everything else (driver, stacks).
#[cfg(windows)]
fn areas() -> (usize, [usize; 4]) {
    #[repr(C)]
    #[derive(Default)]
    struct Info { base: usize, allocation: usize, allocation_protect: u32, partition: u16, _pad: u16, size: usize, state: u32, protect: u32, kind: u32, _pad2: u32 }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualQuery(address: *const std::ffi::c_void, info: *mut Info, len: usize) -> usize;
    }
    unsafe extern "C" {
        fn mi_is_in_heap_region(p: *const std::ffi::c_void) -> bool;
    }
    {
        // Per allocation: committed private bytes.
        let mut by: std::collections::BTreeMap<usize, usize> = Default::default();
        let (mut at, mut i) = (0usize, Info::default());
        while unsafe { VirtualQuery(at as _, &mut i, std::mem::size_of::<Info>()) } != 0 {
            if i.state == 0x1000 && i.kind == 0x20000 { *by.entry(i.allocation).or_default() += i.size; }
            let next = i.base + i.size;
            if next <= at { break; }
            at = next;
        }
        let (mut ours, mut others) = (0, [0usize; 4]);
        for (base, size) in by {
            if unsafe { mi_is_in_heap_region(base as _) || mi_is_in_heap_region((base + (4 << 20)) as _) } { ours += size; continue; }
            others[match size { ..0x10_0000 => 0, ..0x80_0000 => 1, ..0x400_0000 => 2, _ => 3 }] += size;
        }
        (ours, others)
    }
}
#[cfg(windows)]
fn regions() -> String {
    unsafe extern "C" { fn mi_collect(force: bool); }
    let (ours, others) = areas();
    let (ours, others) = (ours >> 20, others.map(|b| b >> 20));
    let after = std::env::var_os("RRBTD6_MEM_COLLECT").map(|_| { unsafe { mi_collect(true) }; areas().0 >> 20 });
    format!("allocator areas {ours} MB{}, other areas up to 1 MB, 8 MB, 64 MB, larger: {others:?} MB", after.map_or(String::new(), |a| format!(" ({a} MB after collecting)")))
}

/// One line now and then; `towers` of the map, `models` the tier models held, `sound` bytes of samples held.
pub fn tick(towers: usize, models: usize, sound: usize, effects: impl FnOnce() -> String) {
    thread_local!(static LAST: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) });
    if !on() || LAST.with(|l| l.get()).is_some_and(|t| t.elapsed().as_secs() < 5) { return; }
    LAST.with(|l| l.set(Some(std::time::Instant::now())));
    let mb = |b: usize| b as f64 / 1048576.0;
    let (n, frames) = crate::anim::frames_memory();
    let (tex, buf, tex_n) = macroquad::miniquad::gpu_mem::totals();
    eprintln!("memory: process {} MB, {towers} towers, {models} tier models; animation frames {:.0} MB in {n}, sounds {:.0} MB, textures {tex} MB in {tex_n}, buffers {buf} MB",
        crate::private_mb(), mb(frames), mb(sound));
    eprintln!("memory: {}", effects());
    #[cfg(windows)]
    eprintln!("memory: {}", regions());
    eprintln!("memory: grown during graphics calls: {}", macroquad::miniquad::gpu_mem::grown().iter().map(|(k, n, b)| format!("{k} {} MB ({n})", b >> 20)).collect::<Vec<_>>().join(", "));
    let mut sizes = macroquad::miniquad::gpu_mem::by_size();
    sizes.truncate(8);
    eprintln!("memory: largest textures {}", sizes.iter().map(|((w, h), n, b)| format!("{n} of {w}x{h} {:.0} MB", mb(*b as usize))).collect::<Vec<_>>().join(", "));
    #[cfg(feature = "mem_count")]
    eprintln!("memory: live allocations up to 256 B, 4 KB, 64 KB, 1 MB, 4 MB, larger: {}",
        count::LIVE.iter().map(|l| format!("{:.0} MB", mb(l.load(std::sync::atomic::Ordering::Relaxed).max(0) as usize))).collect::<Vec<_>>().join(", "));
}
