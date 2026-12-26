//! PlayStation and Xbox pads read straight from Windows, beside gilrs. gilrs asks Windows.Gaming.Input, which on
//! some PCs lists no pad at all (2026-12-23: Windows 11 build 28000 with a DualSense on USB that works in Steam).
//! A pad that comes twice does no harm: `Pads` merges them.
use super::pad::{Axis, Button, Event};

/// What a pad reports at one moment: buttons, then left and right stick (y up) and triggers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct State { buttons: u16, axes: [f32; 6] }

const AXES: [Axis; 6] = [Axis::LeftX, Axis::LeftY, Axis::RightX, Axis::RightY, Axis::L2, Axis::R2];
const BUTTONS: [Button; 14] = [
    Button::South, Button::East, Button::West, Button::North, Button::L1, Button::R1, Button::Select, Button::Start,
    Button::L3, Button::R3, Button::Up, Button::Right, Button::Down, Button::Left,
];

impl State {
    fn new(on: [bool; 14], axes: [f32; 6]) -> State {
        State { buttons: on.iter().enumerate().fold(0, |b, (i, on)| b | (*on as u16) << i), axes }
    }

    /// The events that lead from `self` to `to`.
    fn events(&self, to: &State, pad: usize) -> Vec<Event> {
        let mut out = Vec::new();
        for (i, axis) in AXES.into_iter().enumerate() {
            if self.axes[i] != to.axes[i] { out.push(Event::Axis { pad, axis, value: to.axes[i] }); }
        }
        for (i, button) in BUTTONS.into_iter().enumerate() {
            let down = to.buttons >> i & 1 != 0;
            if (self.buttons >> i & 1 != 0) != down { out.push(Event::Button { pad, button, down }); }
        }
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Sony { DualShock4, DualSense }

/// Which PlayStation pad a device path belongs to, and whether it's connected over Bluetooth.
fn sony(path: &str) -> Option<(Sony, bool, (u16, u16))> {
    let path = path.to_ascii_lowercase();
    let bluetooth = path.contains("vid&0002054c");
    if !bluetooth && !path.contains("vid_054c") { return None; }
    [(0x05c4, Sony::DualShock4), (0x09cc, Sony::DualShock4), (0x0ce6, Sony::DualSense), (0x0df2, Sony::DualSense)].into_iter()
        .find(|(id, _)| path.contains(&format!("pid{}{id:04x}", if bluetooth { '&' } else { '_' })))
        .map(|(id, kind)| (kind, bluetooth, (0x054c, id)))
}

/// One report of a PlayStation pad; None for the ones that hold something else. Over Bluetooth a pad sends a short
/// report (01) until some program asks for the full one (31, a DualShock 4's 11).
fn sony_state(kind: Sony, bluetooth: bool, r: &[u8]) -> Option<State> {
    // Where the sticks start, and then the buttons and the triggers.
    let (sticks, buttons, triggers) = match (kind, r.first()?) {
        (Sony::DualSense, 0x01) if !bluetooth => (1, 8, 5),
        (Sony::DualSense, 0x31) if bluetooth => (2, 9, 6),
        (_, 0x01) => (1, 5, 8),
        (Sony::DualShock4, 0x11) if bluetooth => (3, 7, 10),
        _ => return None,
    };
    if r.len() < (buttons + 2).max(triggers + 2) { return None; }
    let stick = |i: usize| ((r[sticks + i] as f32 - 127.5) / 127.5).clamp(-1.0, 1.0);
    let trigger = |i: usize| r[triggers + i] as f32 / 255.0;
    let (a, b) = (r[buttons], r[buttons + 1]);
    // (The D-pad: 0 is up, then clockwise, 8 is none.)
    let d = a & 15;
    Some(State::new(
        [a & 0x20 != 0, a & 0x40 != 0, a & 0x10 != 0, a & 0x80 != 0, b & 1 != 0, b & 2 != 0, b & 0x10 != 0, b & 0x20 != 0,
            b & 0x40 != 0, b & 0x80 != 0, matches!(d, 7 | 0 | 1), matches!(d, 1..=3), matches!(d, 3..=5), matches!(d, 5..=7)],
        [stick(0), -stick(1), stick(2), -stick(3), trigger(0), trigger(1)],
    ))
}

/// XINPUT_GAMEPAD: buttons, triggers, sticks.
fn xbox_state(buttons: u16, triggers: [u8; 2], sticks: [i16; 4]) -> State {
    let on = |bit: u16| buttons & bit != 0;
    let stick = |i: usize| (sticks[i] as f32 / 32767.0).max(-1.0);
    State::new(
        [on(0x1000), on(0x2000), on(0x4000), on(0x8000), on(0x100), on(0x200), on(0x20), on(0x10), on(0x40), on(0x80), on(1), on(8), on(2), on(4)],
        [stick(0), stick(1), stick(2), stick(3), triggers[0] as f32 / 255.0, triggers[1] as f32 / 255.0],
    )
}

/// Ids beside gilrs's own, which count from 0.
const FIRST_SONY: usize = 1000;
const FIRST_XBOX: usize = 2000;

mod system {
    use super::*;
    use std::collections::HashSet;
    use std::ffi::c_void;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    #[repr(C)]
    struct Guid(u32, u16, u16, [u8; 8]);
    /// GUID_DEVINTERFACE_HID.
    const HID: Guid = Guid(0x4d1e55b2, 0xf16f, 0x11cf, [0x88, 0xcb, 0x00, 0x11, 0x11, 0x00, 0x00, 0x30]);

    #[link(name = "cfgmgr32")]
    unsafe extern "system" {
        fn CM_Get_Device_Interface_List_SizeW(len: *mut u32, class: *const Guid, device: *const u16, flags: u32) -> u32;
        fn CM_Get_Device_Interface_ListW(class: *const Guid, device: *const u16, buffer: *mut u16, len: u32, flags: u32) -> u32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateFileW(name: *const u16, access: u32, share: u32, security: *const c_void, disposition: u32, flags: u32, template: isize) -> isize;
        fn ReadFile(file: isize, buffer: *mut u8, len: u32, read: *mut u32, overlapped: *mut c_void) -> i32;
        fn CloseHandle(handle: isize) -> i32;
        fn LoadLibraryExW(name: *const u16, file: isize, flags: u32) -> isize;
        fn GetProcAddress(module: isize, name: *const u8) -> *const c_void;
    }

    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

    /// Every HID device that is plugged in now.
    fn devices() -> Vec<String> {
        let mut len = 0;
        // SAFETY: the list is written into a buffer of the length passed with it.
        unsafe {
            if CM_Get_Device_Interface_List_SizeW(&mut len, &HID, std::ptr::null(), 0) != 0 { return Vec::new(); }
            let mut buffer = vec![0u16; len as usize];
            if CM_Get_Device_Interface_ListW(&HID, std::ptr::null(), buffer.as_mut_ptr(), len, 0) != 0 { return Vec::new(); }
            buffer.split(|c| *c == 0).filter(|s| !s.is_empty()).map(String::from_utf16_lossy).collect()
        }
    }

    /// Reads one PlayStation pad until it's gone.
    fn read_sony(path: &str, kind: Sony, bluetooth: bool, pad: usize, push: fn(Event)) {
        // SAFETY: plain file calls; the buffer is longer than any report of these pads.
        unsafe {
            let file = CreateFileW(wide(path).as_ptr(), 0x8000_0000, 3, std::ptr::null(), 3, 0, 0);
            if file == -1 { return; }
            let (mut buffer, mut len, mut was, mut here) = ([0u8; 1024], 0u32, State::default(), false);
            while ReadFile(file, buffer.as_mut_ptr(), buffer.len() as u32, &mut len, std::ptr::null_mut()) != 0 {
                let Some(now) = sony_state(kind, bluetooth, &buffer[..len as usize]) else { continue };
                if !here { here = true; eprintln!("controllers: {kind:?} connected"); push(Event::Connected { pad }); }
                for event in was.events(&now, pad) { push(event); }
                was = now;
            }
            CloseHandle(file);
            if here { push(Event::Disconnected { pad }); }
        }
    }

    #[repr(C)]
    #[derive(Default)]
    struct XState { packet: u32, buttons: u16, triggers: [u8; 2], sticks: [i16; 4] }

    fn read_xbox(push: fn(Event)) {
        // SAFETY: XInputGetState has this signature, and fills in the one struct it's given.
        let get: unsafe extern "system" fn(u32, *mut XState) -> u32 = unsafe {
            let dll = LoadLibraryExW(wide("xinput1_4.dll").as_ptr(), 0, 0x800);
            let f = if dll == 0 { std::ptr::null() } else { GetProcAddress(dll, c"XInputGetState".as_ptr().cast()) };
            if f.is_null() { return; }
            std::mem::transmute(f)
        };
        let mut was: [Option<State>; 4] = [None; 4];
        let mut turn = 0u32;
        loop {
            // (Asking for a pad that isn't there is slow: once every two seconds.)
            for i in 0..4 {
                if was[i].is_none() && turn % 250 != 0 { continue; }
                let mut state = XState::default();
                let here = unsafe { get(i as u32, &mut state) } == 0;
                let pad = FIRST_XBOX + i;
                if !here { if was[i].take().is_some() { push(Event::Disconnected { pad }); } continue; }
                let now = xbox_state(state.buttons, state.triggers, state.sticks);
                if was[i].is_none() { eprintln!("controllers: XInput pad {i} connected"); push(Event::Connected { pad }); }
                for event in was[i].unwrap_or_default().events(&now, pad) { push(event); }
                was[i] = Some(now);
            }
            if was.iter().all(Option::is_none) { turn = 0; std::thread::sleep(Duration::from_secs(2)); } else { turn += 1; std::thread::sleep(Duration::from_millis(8)); }
        }
    }

    /// Looks for pads every two seconds; each one is read on a thread of its own.
    /// `skip`: the pads Steam passes on as a virtual one.
    pub fn run(push: fn(Event), skip: fn((u16, u16)) -> bool) {
        let _ = std::thread::Builder::new().name("controllers-xbox".into()).spawn(move || read_xbox(push));
        let open: Arc<Mutex<HashSet<String>>> = Arc::default();
        let mut next = FIRST_SONY;
        loop {
            for path in devices() {
                let Some((kind, bluetooth, ids)) = sony(&path) else { continue };
                if skip(ids) || !open.lock().unwrap_or_else(|e| e.into_inner()).insert(path.clone()) { continue; }
                let (pad, open) = (next, open.clone());
                next += 1;
                let _ = std::thread::Builder::new().name("controllers-ps".into()).spawn(move || {
                    read_sony(&path, kind, bluetooth, pad, push);
                    open.lock().unwrap_or_else(|e| e.into_inner()).remove(&path);
                });
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    }
}
pub use system::run;

#[cfg(test)]
mod tests {
    use super::*;

    const USB: &str = r"\\?\HID#VID_054C&PID_0CE6&MI_03#b&abd9edc&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}";

    #[test]
    fn playstation_pads_are_known_by_their_path() {
        assert_eq!(sony(USB), Some((Sony::DualSense, false, (0x054c, 0x0ce6))));
        assert_eq!(sony(r"\\?\hid#{00001124-0000-1000-8000-00805f9b34fb}_vid&0002054c_pid&09cc#8&1"), Some((Sony::DualShock4, true, (0x054c, 0x09cc))));
        assert_eq!(sony(r"\\?\hid#{0000110b}_vid&0002054c_pid&0d58#1"), None, "Sony's headphones");
        assert_eq!(sony(r"\\?\hid#vid_045e&pid_0ce6#1"), None);
    }

    #[test]
    fn every_report_says_the_same() {
        // Left stick up, right stick right, L2 half, cross and D-pad right, R1, options.
        let (sticks, buttons) = ([0x80, 0x00, 0xff, 0x80], [0x22, 0x22]);
        let report = |len: usize, parts: &[(usize, &[u8])]| { let mut r = vec![0u8; len]; for (at, bytes) in parts { r[*at..at + bytes.len()].copy_from_slice(bytes); } r };
        let all = [
            sony_state(Sony::DualSense, false, &report(64, &[(0, &[1]), (1, &sticks), (5, &[128, 0]), (8, &buttons)])),
            sony_state(Sony::DualSense, true, &report(78, &[(0, &[0x31]), (2, &sticks), (6, &[128, 0]), (9, &buttons)])),
            sony_state(Sony::DualSense, true, &report(78, &[(0, &[1]), (1, &sticks), (5, &buttons), (8, &[128, 0])])),
            sony_state(Sony::DualShock4, false, &report(64, &[(0, &[1]), (1, &sticks), (5, &buttons), (8, &[128, 0])])),
            sony_state(Sony::DualShock4, true, &report(78, &[(0, &[0x11]), (3, &sticks), (7, &buttons), (10, &[128, 0])])),
        ];
        let first = all[0].unwrap();
        for s in all { assert_eq!(s, Some(first)); }
        let events = State::default().events(&first, 7);
        for button in [Button::South, Button::R1, Button::Start, Button::Right] { assert!(events.contains(&Event::Button { pad: 7, button, down: true }), "{button:?}"); }
        assert_eq!(events.iter().filter(|e| matches!(e, Event::Button { .. })).count(), 4);
        assert!(events.contains(&Event::Axis { pad: 7, axis: Axis::LeftY, value: 1.0 }), "up is positive");
        assert!(events.contains(&Event::Axis { pad: 7, axis: Axis::RightX, value: 1.0 }));
        assert!(first.events(&first, 7).is_empty());
        assert!(sony_state(Sony::DualSense, false, &[1, 2]).is_none() && sony_state(Sony::DualSense, false, &[]).is_none());
    }

    #[test]
    fn an_xbox_pad_reads_the_same_way() {
        let s = xbox_state(0x1000 | 0x200 | 0x10 | 8, [128, 0], [0, 32767, 32767, 0]);
        let events = State::default().events(&s, 0);
        for button in [Button::South, Button::R1, Button::Start, Button::Right] { assert!(events.contains(&Event::Button { pad: 0, button, down: true })); }
        assert!(events.contains(&Event::Axis { pad: 0, axis: Axis::LeftY, value: 1.0 }));
    }
}
