//! Reads XInput and DualSense for navigation inside Carbon VI.
use crate::log;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows_sys::Win32::System::Threading::WaitForSingleObject;

// XINPUT_GAMEPAD wButtons (hidpad.rs reports a DualSense in the same layout)
pub(crate) const DPAD_LEFT: u16 = 0x0004;
pub(crate) const B: u16 = 0x2000;
pub(crate) const X: u16 = 0x4000;
const POLL: Duration = Duration::from_millis(10);
/// An empty controller slot is slow to ask (XInput); empty ones are looked at this often.
const SCAN: Duration = Duration::from_secs(2);

static STOP: AtomicBool = AtomicBool::new(false);
static PHONE_INPUT: AtomicU64 = AtomicU64::new(0);

// A short tap can fall entirely between two media-session polls. Bind it
// to one device, the current station and the foreground game window.
static SKIP: Mutex<Option<(bool, Instant, u32)>> = Mutex::new(None);
static CHANGE_PLAYER: Mutex<Option<Instant>> = Mutex::new(None);

pub fn change_player() -> bool {
    CHANGE_PLAYER.lock().ok().and_then(|mut slot| slot.take())
        .is_some_and(|at| at.elapsed() < Duration::from_millis(800) && game_focused())
}

fn queue_skip(forward: bool) {
    if let Ok(mut slot) = SKIP.lock() {
        *slot = Some((forward, Instant::now(), crate::carbon::generation()));
    }
}

fn level(current: u32, up: bool) -> u32 {
    if up { (current + 5).min(100) } else { current.saturating_sub(5) }
}

// Query only the five shortcut keys while the game is focused and
// Ctrl+Shift is held. A held chord on focus regain is not a new tap.
fn shortcuts(previous: &mut Option<u8>) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    let down = |vk| unsafe { GetAsyncKeyState(vk) < 0 };
    if !down(0x11) || !down(0x10) { *previous = Some(0); return; }
    if !game_focused() { *previous = None; return; }
    let mut now = 0;
    for (i, vk) in [0x25, 0x27, 0x26, 0x28, 0x50].into_iter().enumerate() {
        if down(vk) { now |= 1 << i; }
    }
    let pressed = now & !previous.replace(now).unwrap_or(now);
    if pressed == 16 && crate::carbon::DUO {
        if let Ok(mut slot) = CHANGE_PLAYER.lock() { *slot = Some(Instant::now()); }
    } else if crate::link::player_selected() && crate::link::routed() {
        match pressed {
            1 | 2 => queue_skip(pressed == 2),
            4 | 8 => {
                let old = crate::carbon::carbon_vi_output_volume(101);
                let value = crate::carbon::carbon_vi_output_volume(level(old, pressed == 4));
                log(&format!("audio: громкость радио {value}%"));
            }
            _ => {}
        }
    }
}

#[test]
fn volume_steps_stop_at_both_limits() {
    assert_eq!(level(0,false),0);
    assert_eq!(level(40,true),45);
    assert_eq!(level(98,true),100);
}

fn game_focused() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid); }
    pid == std::process::id()
}

fn skip_edge(prev: u16, now: u16) -> Option<bool> {
    const RIGHT: u16 = 0x0008;
    if prev & X == 0 || now & X == 0 || prev & (DPAD_LEFT | RIGHT) != 0 { return None; }
    match now & (DPAD_LEFT | RIGHT) {
        DPAD_LEFT => Some(false),
        RIGHT => Some(true),
        _ => None,
    }
}

pub fn take_skip() -> Option<bool> {
    let (forward, at, source) = SKIP.lock().ok()?.take()?;
    (source == crate::carbon::generation() && at.elapsed() < Duration::from_millis(500) && game_focused()).then_some(forward)
}

#[test]
fn skip_requires_a_new_direction_while_holding_x() {
    assert_eq!(skip_edge(0, X | DPAD_LEFT), None);
    assert_eq!(skip_edge(X, X | DPAD_LEFT), Some(false));
    assert_eq!(skip_edge(X, X | 8), Some(true));
    assert_eq!(skip_edge(X | 8, X | 8), None);
    assert_eq!(skip_edge(X, X | 12), None);
}

#[no_mangle]
pub extern "system" fn carbon_vi_controller() -> u64 {
    PHONE_INPUT.load(Ordering::Acquire)
}

pub(crate) fn triggers(left: u8, right: u8) -> u32 {
    (u32::from(left > 96) << 16) | (u32::from(right > 96) << 17)
}

const CONNECTED: u64 = 1 << 63;

#[derive(Clone, Copy, Default)]
struct Buttons {
    last: Option<u32>,
    held_on_connect: u32,
}

impl Buttons {
    fn update(&mut self, now: u32) {
        let before = self.for_phone() as u16;
        if self.last.is_none() {
            self.held_on_connect = now;
        }
        self.held_on_connect &= now;
        self.last = Some(now);
        if cfg!(feature = "light") {
            if let Some(forward) = skip_edge(before, self.for_phone() as u16) {
                if crate::link::routed() && crate::link::player_selected() && game_focused() {
                    queue_skip(forward);
                }
            }
        }
    }

    fn for_phone(self) -> u64 {
        self.last.map_or(0, |now| CONNECTED | u64::from(now & !self.held_on_connect))
    }
}

static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

/// XINPUT_STATE
#[repr(C)]
#[derive(Default)]
struct State { packet: u32, buttons: u16, lt: u8, rt: u8, lx: i16, ly: i16, rx: i16, ry: i16 }
type GetState = unsafe extern "system" fn(u32, *mut State) -> u32;

pub fn start(controller: bool, keyboard: bool) {
    let mut t = match THREAD.lock() { Ok(t) => t, Err(_) => return };
    // an unload has begun (vi_link_stop): nothing new starts (checked under the lock stop() takes)
    if t.is_some() || crate::QUIT.load(Ordering::SeqCst) { return; }
    STOP.store(false, Ordering::SeqCst);
    match std::thread::Builder::new().name("vi_radio pad".into()).spawn(move || run(controller,keyboard)) {
        Ok(h) => { *t = Some(h); }
        Err(e) => log(&format!("pad: thread spawn failed: {e}")),
    }
}

/// Stop the thread and wait for it (up to 5 s). true = gone.
pub fn stop() -> bool {
    STOP.store(true, Ordering::SeqCst);
    let h = match THREAD.lock() { Ok(mut t) => t.take(), Err(_) => return false };
    let Some(h) = h else { return true };
    use std::os::windows::io::AsRawHandle;
    if unsafe { WaitForSingleObject(h.as_raw_handle() as _, 5000) } != WAIT_OBJECT_0 {
        log("pad: thread did not stop within 5 s");
        if let Ok(mut t) = THREAD.lock() { *t = Some(h); }
        return false;
    }
    let _ = h.join();
    true
}

/// XInput, loaded here (no import of ours, so no load failure where it is missing); run() frees it when it ends.
fn xinput() -> Option<(HMODULE, GetState)> {
    for name in ["xinput1_4.dll", "xinput9_1_0.dll"] {
        let w: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        unsafe {
            let m = LoadLibraryExW(w.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
            if m.is_null() { continue; }
            if let Some(f) = GetProcAddress(m, b"XInputGetState\0".as_ptr()) {
                return Some((m, std::mem::transmute::<unsafe extern "system" fn() -> isize, GetState>(f)));
            }
            FreeLibrary(m);
        }
    }
    None
}

fn run(controller: bool, keyboard: bool) {
    let xi = if controller { xinput() } else { None };
    let mut previous = None;
    let mut xbox = [Buttons::default(); 4];
    let mut hid: Option<crate::hidpad::Hid> = None;
    let mut dualsense = Buttons::default();
    let mut hid_err = String::new();
    let mut next_scan = Instant::now();
    while !STOP.load(Ordering::SeqCst) {
        if keyboard { shortcuts(&mut previous); }
        let scan = Instant::now() >= next_scan;
        if scan { next_scan = Instant::now() + SCAN; }
        let mut phone = 0u64;
        if let Some((_, get)) = xi {
            for (i, device) in xbox.iter_mut().enumerate() {
                if device.last.is_none() && !scan { continue; }
                let mut state = State::default();
                if unsafe { get(i as u32, &mut state) } != 0 {
                    if device.last.is_some() { log(&format!("pad: XInput controller {} gone", i + 1)); }
                    *device = Buttons::default();
                    continue;
                }
                let now = u32::from(state.buttons) | triggers(state.lt, state.rt);
                if device.last.is_none() {
                    log(&format!("pad: XInput controller {} connected", i + 1));
                }
                device.update(now);
                // Keep the first device's axes in the existing ABI. All devices
                // contribute buttons, including USB/Bluetooth DualSense below.
                if phone == 0 {
                    phone = (1 << 62) | (u64::from(state.lx as u16) << 20)
                        | (u64::from(state.ly as u16) << 36);
                }
                phone |= device.for_phone();
            }
        }
        if controller && hid.is_none() && scan {
            match crate::hidpad::Hid::open() {
                Ok(Some(h)) => { hid = Some(h); hid_err.clear(); }
                Ok(None) => hid_err.clear(),
                Err(e) => if e != hid_err { log(&format!("pad: DualSense found but not readable: {e}")); hid_err = e; },
            }
        }
        if let Some(h) = hid.as_mut() {
            match h.poll() {
                Ok(Some(now)) => {
                    dualsense.update(now);
                }
                Ok(None) => {}
                Err(()) => {
                    log("pad: the DualSense is gone");
                    hid = None;
                    dualsense = Buttons::default();
                }
            }
        }
        if phone == 0 {
            if let Some(h) = hid.as_ref().filter(|_| dualsense.last.is_some()) {
                let (x, y) = h.axes();
                phone = (1 << 62) | (u64::from(x as u16) << 20) | (u64::from(y as u16) << 36);
            }
        }
        PHONE_INPUT.store(phone | dualsense.for_phone(), Ordering::Release);
        std::thread::sleep(POLL);
    }
    PHONE_INPUT.store(0, Ordering::Release);
    drop(hid); // cancels its pending read and closes the device before the DLL can be unloaded
    if let Some((module, _)) = xi { unsafe { FreeLibrary(module); } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiple_controllers_contribute_buttons_without_phantom_reconnects() {
        let mut xbox = Buttons::default();
        let mut dualsense = Buttons::default();
        let lb = 0x0100;
        let l4 = 1 << 18;
        xbox.update(lb);
        dualsense.update(l4);
        assert_eq!(xbox.for_phone() | dualsense.for_phone(), CONNECTED);
        xbox.update(0);
        dualsense.update(0);
        xbox.update(lb | triggers(255, 96));
        dualsense.update(l4);
        assert_eq!(xbox.for_phone() | dualsense.for_phone(), CONNECTED | u64::from(lb | (1 << 16) | l4));
        xbox = Buttons::default();
        assert_eq!(xbox.for_phone() | dualsense.for_phone(), CONNECTED | u64::from(l4));
        xbox.update(lb);
        assert_eq!(xbox.for_phone() | dualsense.for_phone(), CONNECTED | u64::from(l4));
    }
}
