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
        if self.last.is_none() {
            self.held_on_connect = now;
        }
        self.held_on_connect &= now;
        self.last = Some(now);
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

pub fn start() {
    let mut t = match THREAD.lock() { Ok(t) => t, Err(_) => return };
    // an unload has begun (vi_link_stop): nothing new starts (checked under the lock stop() takes)
    if t.is_some() || crate::QUIT.load(Ordering::SeqCst) { return; }
    STOP.store(false, Ordering::SeqCst);
    match std::thread::Builder::new().name("vi_radio pad".into()).spawn(run) {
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

fn run() {
    let xi = xinput();
    let mut xbox = [Buttons::default(); 4];
    let mut hid: Option<crate::hidpad::Hid> = None;
    let mut dualsense = Buttons::default();
    let mut hid_err = String::new();
    let mut next_scan = Instant::now();
    while !STOP.load(Ordering::SeqCst) {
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
        if hid.is_none() && scan {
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
