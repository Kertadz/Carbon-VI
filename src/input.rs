//! Foreground keyboard arrows and controller buttons for the in-game phone.
use serde_json::json;
use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Mutex, OnceLock,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use windows::Win32::{
    System::Threading::GetCurrentProcessId,
    UI::{
        Input::KeyboardAndMouse::GetAsyncKeyState,
        WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
    },
};

const SHORTCUT_COUNT: usize = 8;
const SHORTCUT_KEYS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
type Bindings = [i32; SHORTCUT_COUNT];
type ShortcutButtons = [bool; SHORTCUT_COUNT];
static BINDINGS: Mutex<Bindings> = Mutex::new([0; SHORTCUT_COUNT]);

#[derive(Default)]
struct ShortcutEdges {
    last: Option<(Bindings, ShortcutButtons)>,
}

impl ShortcutEdges {
    fn sample(&mut self, input: Option<(Bindings, ShortcutButtons)>, enabled: bool) -> u8 {
        let before = std::mem::replace(&mut self.last, input);
        let (Some((bindings, down)), Some((previous, before))) = (input, before) else {
            return 0;
        };
        if !enabled {
            return 0;
        }
        let mut actions = 0;
        for (i, (key, old_key)) in down.into_iter().zip(before).enumerate() {
            if key && !old_key && bindings[i] == previous[i] {
                actions |= 1 << i;
            }
        }
        actions
    }
}

pub fn set_bindings(keys: &serde_json::Value) {
    let next = std::array::from_fn(|i| {
        let key = keys[i]
            .as_i64()
            .filter(|key| (65..=90).contains(key) || (48..=57).contains(key))
            .unwrap_or(0);
        key as i32
    });
    if let Ok(mut bindings) = BINDINGS.lock() {
        *bindings = next;
    }
}

static CAPTURE: AtomicU64 = AtomicU64::new(0);

pub fn set_capture(id: u64, device: u64) {
    if id == 0 || id > u32::MAX.into() {
        return;
    }
    match device {
        1 => CAPTURE.store((id << 2) | device, Ordering::Release),
        0 => {
            let current = CAPTURE.load(Ordering::Acquire);
            if current >> 2 == id {
                let _ = CAPTURE.compare_exchange(current, 0, Ordering::AcqRel, Ordering::Acquire);
            }
        }
        _ => {}
    }
}

fn capture_value(pressed: u64) -> Option<u64> {
    SHORTCUT_KEYS
        .get(pressed.trailing_zeros() as usize)
        .copied()
        .map(u64::from)
}

fn held_shortcut_keys() -> u64 {
    SHORTCUT_KEYS
        .iter()
        .enumerate()
        .fold(0, |mask, (index, key)| {
            if unsafe { GetAsyncKeyState(i32::from(*key)) } < 0 {
                mask | (1 << index)
            } else {
                mask
            }
        })
}

static STOCK_ACTION: AtomicU64 = AtomicU64::new(0);
pub fn open_phone() {
    STOCK_ACTION.store(time_ms() + 300, Ordering::Release);
}

fn stock_key(key: u16, release: bool) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
        KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MAPVK_VK_TO_VSC_EX,
        VIRTUAL_KEY,
    };
    let scan = unsafe { MapVirtualKeyW(u32::from(key), MAPVK_VK_TO_VSC_EX) };
    let mut flags = if scan == 0 {
        Default::default()
    } else {
        KEYEVENTF_SCANCODE
    };
    if scan >> 8 == 0xe0 {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if release {
        flags |= KEYEVENTF_KEYUP;
    }
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: if scan == 0 {
                    VIRTUAL_KEY(key)
                } else {
                    VIRTUAL_KEY(0)
                },
                wScan: (scan & 0xff) as u16,
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    unsafe {
        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }
}

static LEASE: AtomicU64 = AtomicU64::new(0);

fn time_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1
}

pub fn request(active: bool) {
    LEASE.store(if active { time_ms() + 850 } else { 0 }, Ordering::Release);
}

const PAD_BITS: u64 = (1 << 63) | 0x300f;
// Slot order matches the phone's LEFT, UP, RIGHT, DOWN, ENTER, ESCAPE, BACKSPACE, R mask.
type PhoneKeys = [Vec<i32>; 8];

fn virtual_key(name: &str) -> Option<i32> {
    let name = name.trim().to_ascii_uppercase();
    match name.as_str() {
        "LEFT" | "ARROWLEFT" => Some(37),
        "UP" | "ARROWUP" => Some(38),
        "RIGHT" | "ARROWRIGHT" => Some(39),
        "DOWN" | "ARROWDOWN" => Some(40),
        "SPACE" | "SPACEBAR" => Some(32),
        "SHIFT" => Some(16),
        "CTRL" | "CONTROL" => Some(17),
        "ALT" => Some(18),
        "ENTER" | "RETURN" => Some(13),
        "ESC" | "ESCAPE" => Some(27),
        "BACKSPACE" => Some(8),
        "TAB" => Some(9),
        "CAPSLOCK" => Some(20),
        "DELETE" => Some(46),
        "INSERT" => Some(45),
        "HOME" => Some(36),
        "END" => Some(35),
        "PAGEUP" | "PGUP" => Some(33),
        "PAGEDOWN" | "PGDN" => Some(34),
        "LSHIFT" => Some(160),
        "RSHIFT" => Some(161),
        "LCTRL" => Some(162),
        "RCTRL" => Some(163),
        "LALT" => Some(164),
        "RALT" => Some(165),
        _ => {
            if let Some(hex) = name.strip_prefix("0X") {
                return i32::from_str_radix(hex, 16)
                    .ok()
                    .filter(|vk| (8..=254).contains(vk));
            }
            let bytes = name.as_bytes();
            if bytes.len() == 1 && bytes[0].is_ascii_alphanumeric() {
                return Some(i32::from(bytes[0]));
            }
            if let Some(n) = name
                .strip_prefix("NUM")
                .and_then(|n| n.parse::<i32>().ok())
                .filter(|n| (0..=9).contains(n))
            {
                return Some(96 + n);
            }
            name.strip_prefix('F')
                .and_then(|n| n.parse::<i32>().ok())
                .filter(|n| (1..=24).contains(n))
                .map(|n| 111 + n)
        }
    }
}

fn phone_keys(contents: &str) -> PhoneKeys {
    let mut keys = [
        vec![37],
        vec![38],
        vec![39],
        vec![40],
        vec![16, 32, 13],
        vec![27],
        vec![82, 8],
        vec![],
    ];
    for (name, value) in contents.lines().filter_map(|line| line.split_once('=')) {
        let index = match name.trim().to_ascii_lowercase().as_str() {
            "dpadleft" => 0,
            "dpadup" => 1,
            "dpadright" => 2,
            "dpaddown" => 3,
            "a" => 4,
            "menu" => 5,
            "b" => 6,
            _ => continue,
        };
        let value = value.split([';', '#']).next().unwrap_or_default();
        let mut mapped: Vec<i32> = value.split(',').filter_map(virtual_key).collect();
        if index == 4
            && mapped.iter().any(|key| [13, 16, 32].contains(key))
            && !mapped.contains(&32)
        {
            // VODKA's contextual phone Select prompt can switch from Shift to Space.
            mapped.push(32);
        }
        keys[index] = mapped;
    }
    keys
}

fn binding_files(scripts: Option<&std::path::Path>, exe: Option<&std::path::Path>, cwd: Option<&std::path::Path>) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    let mut add = |dir: &std::path::Path| {
        let path = dir.join("bindings.ini");
        if !files.contains(&path) { files.push(path); }
    };
    // Mod location is stable even if the launcher changes cwd or runs a versioned engine.
    let root = scripts.and_then(|s| s.ancestors().nth(4));
    if let Some(data) = scripts.and_then(|s| s.ancestors().nth(2)) { add(data); }
    if let Some(dir) = exe.and_then(|e| e.parent()) { add(dir); add(&dir.join("config")); }
    if let Some(root) = root {
        add(root);
        for sub in ["config", "Game", "runner", "bin", "native"] { add(&root.join(sub)); }
    }
    if let Some(dir) = exe.and_then(|e| e.ancestors().nth(3)) { add(&dir.join("Game")); }
    if let Some(dir) = cwd { add(dir); }
    files
}
fn read_phone_keys() -> PhoneKeys {
    let paths = binding_files(crate::scripts_dir().as_deref(), std::env::current_exe().ok().as_deref(),
        std::env::current_dir().ok().as_deref());
    let config = paths.into_iter().find_map(|file| {
        if std::fs::metadata(&file).ok()?.len() > 256*1024 { return None; }
        std::fs::read_to_string(file).ok().filter(|s| !s.trim().is_empty())
    });
    phone_keys(config.as_deref().unwrap_or_default())
}
#[test]
fn shared_mod_paths_follow_data_and_running_engine() {
    use std::path::Path;
    for engine in ["versions/v3/Classic.exe","native/suspect-native.exe","runner/player.exe","bin/host.exe"] {
        let root = Path::new("D:/Мои данные/Suspect");
        let files = binding_files(Some(&root.join("mods/CarbonVI/VISE/scripts")),Some(&root.join(engine)),Some(Path::new("C:/unrelated")));
        assert_eq!(files[0],root.join("mods/CarbonVI/bindings.ini"));
        assert_eq!(files[1],root.join(engine).with_file_name("bindings.ini"));
        assert!(files.contains(&root.join("config/bindings.ini")));
        assert_eq!(files.last().unwrap(),Path::new("C:/unrelated/bindings.ini"));
    }
}

fn phone_pad(report: u64, previous: u64) -> u64 {
    let buttons = report & PAD_BITS;
    if report & (1 << 62) == 0 || buttons & 15 != 0 {
        return buttons;
    }
    let x = i32::from((report >> 20) as u16 as i16);
    let y = i32::from((report >> 36) as u16 as i16);
    let (value, bit) = if y.abs() >= x.abs() {
        (y.abs(), if y >= 0 { 1 } else { 2 })
    } else {
        (x.abs(), if x >= 0 { 8 } else { 4 })
    };
    let threshold = if previous & bit != 0 { 11_500 } else { 17_000 };
    buttons | if value >= threshold { bit } else { 0 }
}

pub struct Worker {
    stop: Option<mpsc::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    pub fn spawn() -> Self {
        let (send, receive) = mpsc::channel::<()>();
        let thread = thread::Builder::new()
            .name("Carbon VI input".into())
            .spawn(move || {
                let mut active = false;
                let mut keys = None;
                let mut pad = None;
                let mut shortcuts = ShortcutEdges::default();
                let mut capture_before = None;
                let mut stock_release: Option<(u16, u64)> = None;
                let mut control_keys = read_phone_keys();
                let mut next_key_read = Instant::now() + Duration::from_secs(4);
                loop {
                    let mut pid = 0;
                    let requested = time_ms() < LEASE.load(Ordering::Acquire);
                    let foreground = unsafe {
                        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
                        pid == GetCurrentProcessId()
                    };
                    let sample = requested && foreground;
                    if foreground && Instant::now() >= next_key_read {
                        let updated = read_phone_keys();
                        if updated != control_keys {
                            control_keys = updated;
                            keys = None;
                        }
                        next_key_read = Instant::now() + Duration::from_secs(4);
                    }
                    let report = if foreground {
                        crate::radio::controller()
                    } else {
                        0
                    };
                    let now = time_ms();
                    let action = STOCK_ACTION.swap(0, Ordering::AcqRel);
                    let fresh = now < action;
                    let key = control_keys[1].first().copied().unwrap_or(0) as u16;
                    let mut released = false;
                    if let Some((held, until)) = stock_release {
                        if now >= until || !foreground || requested || (fresh && held == key) {
                            stock_key(held, true);
                            stock_release = None;
                            released = held == key;
                        }
                    }
                    if foreground
                        && !requested
                        && fresh
                        && key != 0
                        && !released
                        && stock_release.is_none()
                        && unsafe { GetAsyncKeyState(i32::from(key)) } >= 0
                    {
                        stock_key(key, false);
                        stock_release = Some((key, now + 76));
                    }
                    let capture = CAPTURE.load(Ordering::Acquire);
                    if capture != 0 && foreground {
                        let down = held_shortcut_keys();
                        if let Some((last, before)) = capture_before.replace((capture, down)) {
                            if last == capture {
                                if let Some(value) = capture_value(down & !before) {
                                    if CAPTURE
                                        .compare_exchange(
                                            capture,
                                            0,
                                            Ordering::AcqRel,
                                            Ordering::Acquire,
                                        )
                                        .is_ok()
                                    {
                                        crate::emit(
                                            "carbon:binding",
                                            &json!({"id": capture >> 2, "value": value})
                                                .to_string(),
                                        );
                                    }
                                }
                            }
                        }
                    } else {
                        capture_before = None;
                    }
                    // Track held keys while the phone owns input. Closing the phone must
                    // neither replay the closing key nor swallow the first new press.
                    let shortcuts_active = !requested && capture == 0;
                    let readings =
                        BINDINGS
                            .lock()
                            .ok()
                            .filter(|_| foreground)
                            .map(|bindings| {
                                let down = bindings
                                    .map(|key| key != 0 && unsafe { GetAsyncKeyState(key) } < 0);
                                (*bindings, down)
                            });
                    let actions = shortcuts.sample(readings, shortcuts_active);
                    for i in 0..SHORTCUT_COUNT {
                        if actions & (1 << i) != 0 {
                            let Some((bindings, _)) = readings else { continue };
                            if stock_release.is_some_and(|(held, _)| i32::from(held) == bindings[i]) {
                                continue;
                            }
                            crate::emit("carbon:shortcut", &json!({"action": i + 1,"key": bindings[i]}).to_string());
                        }
                    }
                    if sample != active {
                        active = sample;
                        if !active {
                            keys = None;
                            pad = None;
                            crate::emit("carbon:keys", r#"{"active":false}"#);
                            crate::emit("carbon:controller", r#"{"connected":false}"#);
                        }
                    }
                    if active {
                        let report = phone_pad(report, pad.unwrap_or(0));
                        if pad.replace(report) != Some(report) {
                            crate::emit(
                                "carbon:controller",
                                &json!({
                                    "connected": report>>63!=0,
                                    "buttons": report & 0x300f
                                })
                                .to_string(),
                            );
                        }
                        let held = control_keys
                            .iter()
                            .enumerate()
                            .fold(0u32, |mask, (i, keys)| {
                                if keys.iter().any(|key| unsafe { GetAsyncKeyState(*key) } < 0) {
                                    mask | (1 << i)
                                } else {
                                    mask
                                }
                            });
                        let previous = keys.replace(held);
                        if previous != Some(held) {
                            let pressed = previous.map_or(0, |before| held & !before);
                            crate::emit(
                                "carbon:keys",
                                &json!({"active":true,"held":held,"pressed":pressed}).to_string(),
                            );
                        }
                    }
                    let has_shortcuts =
                        readings.is_some_and(|(bindings, _)| bindings.iter().any(|&key| key != 0));
                    let delay = if active {
                        8
                    } else if has_shortcuts {
                        12
                    } else {
                        24
                    };
                    if !matches!(
                        receive.recv_timeout(Duration::from_millis(delay)),
                        Err(mpsc::RecvTimeoutError::Timeout)
                    ) {
                        break;
                    }
                }
                if let Some((key, _)) = stock_release {
                    stock_key(key, true);
                }
            })
            .ok();
        Self {
            stop: thread.as_ref().map(|_| send),
            thread,
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        request(false);
        STOCK_ACTION.store(0, Ordering::Release);
        CAPTURE.store(0, Ordering::Release);
        if let Ok(mut bindings) = BINDINGS.lock() {
            *bindings = [0; SHORTCUT_COUNT];
        }
        self.stop.take();
        if let Some(worker) = self.thread.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_uses_configured_vodka_actions() {
        let keys = phone_keys("A = Shift, Enter\nB = R, Backspace\nDpadRight = E, Right\n");
        assert_eq!(keys[2], [69, 39]);
        assert_eq!(keys[4], [16, 13, 32]);
        assert_eq!(keys[6], [82, 8]);
        assert_eq!(phone_keys("A = K")[4], [75]);
    }

    #[test]
    fn phone_stick_respects_dead_zone_and_physical_dpad() {
        let report = |x: i16, y: i16| {
            (1 << 63) | (1 << 62) | (u64::from(x as u16) << 20) | (u64::from(y as u16) << 36)
        };
        assert_eq!(phone_pad(report(12_000, 0), 0) & 15, 0);
        assert_eq!(phone_pad(report(20_000, 0), 0) & 15, 8);
        assert_eq!(phone_pad(report(12_000, 0), 8) & 15, 8);
        assert_eq!(phone_pad(report(0, -21_000) | 4, 0) & 15, 4);
        assert_eq!(phone_pad(report(0, -21_000) | 0x2000, 0) & 0x300f, 0x2002);
    }

    #[test]
    fn capture_translates_keyboard_edges() {
        assert_eq!(capture_value(1 << (b'G' - b'A')), Some(u64::from(b'G')));
        assert_eq!(capture_value(1 << 26), Some(u64::from(b'0')));
        assert_eq!(capture_value(1 << 63), None);
        assert_eq!(capture_value(0), None);
    }

    #[test]
    fn shortcuts_fire_once_after_focus_connect_and_rebinding() {
        let mut edges = ShortcutEdges::default();
        let mut bindings = [0; SHORTCUT_COUNT];
        bindings[0] = 71;
        bindings[6] = 82;
        let up = [false; SHORTCUT_COUNT];
        let mut held = up;
        held[0] = true;
        held[6] = true;
        assert_eq!(edges.sample(Some((bindings, held)), true), 0);
        assert_eq!(edges.sample(Some((bindings, up)), true), 0);
        assert_eq!(edges.sample(Some((bindings, held)), true), 0b1000001);
        assert_eq!(edges.sample(Some((bindings, held)), true), 0);
        assert_eq!(edges.sample(None, true), 0);
        assert_eq!(edges.sample(Some((bindings, held)), true), 0);
        bindings[0] = 73;
        assert_eq!(edges.sample(Some((bindings, held)), true), 0);
        assert_eq!(edges.sample(Some((bindings, up)), true), 0);
        assert_eq!(edges.sample(Some((bindings, held)), true), 0b1000001);
    }

    #[test]
    fn first_press_after_closing_phone_works_without_replaying_back() {
        let mut edges = ShortcutEdges::default();
        let mut bindings = [0; SHORTCUT_COUNT];
        bindings[3] = 71;
        bindings[7] = 82;
        let mut keys = [false; SHORTCUT_COUNT];
        assert_eq!(edges.sample(Some((bindings, keys)), false), 0);
        keys[7] = true;
        assert_eq!(edges.sample(Some((bindings, keys)), false), 0);
        keys[3] = true;
        assert_eq!(edges.sample(Some((bindings, keys)), true), 1 << 3);
        assert_eq!(edges.sample(Some((bindings, keys)), true), 0);
    }
}
