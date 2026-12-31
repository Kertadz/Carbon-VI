//! Carbon VI · Rust plugin. ABI declarations and script paths adapted from LimPack (MIT).
use std::ffi::c_void;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{mpsc, Mutex};

mod client;
mod cover;
mod engine;
mod favorites;
mod input;
mod player;
mod radio;
mod volume;
pub mod smtc;

// ---- VISE C ABI (sdk/include/vise.h, ABI 1.3 subset) ----

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrView {
    data: *const u8,
    len: usize,
}

impl StrView {
    const fn new(s: &'static str) -> Self {
        Self {
            data: s.as_ptr(),
            len: s.len(),
        }
    }
    fn of(s: &str) -> Self {
        Self {
            data: s.as_ptr(),
            len: s.len(),
        }
    }
    unsafe fn to_string(self) -> String {
        if self.data.is_null() || self.len == 0 {
            return String::new();
        }
        String::from_utf8_lossy(std::slice::from_raw_parts(self.data, self.len)).into_owned()
    }
}

#[repr(C)]
pub struct Handle {
    id: u32,
    generation: u32,
}

type EventFn = unsafe extern "C" fn(*mut c_void, StrView, StrView);

#[repr(C)]
pub struct HostApi {
    size: u32,
    abi_major: u16,
    abi_minor: u16,
    ctx: *mut c_void,
    log: Option<unsafe extern "C" fn(*mut c_void, i32, StrView)>,
    // register_tick .. target_image (ABI 1.0-1.2), unused here.
    _unused: [usize; 10],
    subscribe_event: Option<
        unsafe extern "C" fn(*mut c_void, StrView, EventFn, *mut c_void, *mut Handle) -> i32,
    >,
    unsubscribe_event: Option<unsafe extern "C" fn(*mut c_void, Handle) -> i32>,
    emit_event: Option<unsafe extern "C" fn(*mut c_void, StrView, StrView, u32) -> i32>,
}

#[repr(C)]
pub struct PluginInfo {
    size: u32,
    abi_major: u16,
    abi_minor: u16,
    name: StrView,
    version: StrView,
    author: StrView,
}

const VISE_OK: i32 = 0;
const VISE_ERR_INVALID_ARG: i32 = 1;
const VISE_ERR_ABI_MISMATCH: i32 = 2;
const EMIT_DEFERRED: u32 = 1;

static HOST: AtomicPtr<HostApi> = AtomicPtr::new(std::ptr::null_mut());

use std::{path::PathBuf, sync::OnceLock};
struct Runtime {
    tx: mpsc::SyncSender<String>,
    thread: std::thread::JoinHandle<()>,
    handle: Handle,
}
static RUN: Mutex<Option<Runtime>> = Mutex::new(None);
/// Send an event to Luau. Safe from any thread (VISE queues it for the next tick).
pub fn emit(name: &str, json: &str) {
    let h = HOST.load(Ordering::SeqCst);
    if h.is_null() {
        return;
    }
    unsafe {
        if let Some(f) = (*h).emit_event {
            f(
                (*h).ctx,
                StrView::of(name),
                StrView::of(json),
                EMIT_DEFERRED,
            );
        }
    }
}

pub fn log(msg: &str) {
    let h = HOST.load(Ordering::SeqCst);
    if h.is_null() {
        return;
    }
    unsafe {
        if let Some(f) = (*h).log {
            f((*h).ctx, 2, StrView::of(msg));
        }
    }
}

unsafe extern "C" fn on_cmd(_user: *mut c_void, _name: StrView, payload: StrView) {
    // Runs on the game's script thread: never block here, hand off to the worker.
    if payload.len > 32768 {
        return;
    }
    let json = payload.to_string();
    // Close and lease renewals must not wait behind media controls or lookups.
    if json.len() <= 80 && json.contains("\"inputActive\"") {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&json) {
            if let Some(active) = value["inputActive"].as_bool() {
                input::request(active);
                return;
            }
        }
    }
    if json.len() <= 256 && json.contains("\"station_step\"") {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&json) {
            if value["cmd"] == "station_step" {
                if let Some(phase) = value["phase"].as_u64().filter(|&phase| phase <= 2) {
                    let result = radio::station_step(phase as u32);
                    if phase < 2 && result != 1 {
                        engine::deliver(
                            value["seq"].as_u64().unwrap_or_default(),
                            serde_json::json!({"stationStep":result}),
                        );
                    }
                }
                return;
            }
        }
    }
    if json.len() <= 256 && (json.contains("\"capture_binding\"") || json.contains("\"bindings\""))
    {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&json) {
            if value["cmd"] == "bindings" {
                input::set_bindings(&value["keys"]);
                return;
            }
            if value["cmd"] == "capture_binding" {
                if let (Some(id), Some(device)) = (value["id"].as_u64(), value["device"].as_u64()) {
                    input::set_capture(id, device);
                }
                return;
            }
        }
    }
    if let Ok(guard) = RUN.try_lock() {
        if let Some(tx) = guard.as_ref() {
            let _ = tx.tx.try_send(json);
        }
    }
}

/// # Safety
/// Both pointers must reference the VISE host and writable plugin info for this ABI.
#[no_mangle]
pub unsafe extern "C" fn vise_plugin_init(host: *const HostApi, info: *mut PluginInfo) -> i32 {
    if host.is_null() || info.is_null() {
        return VISE_ERR_INVALID_ARG;
    }
    if (*host).size < std::mem::size_of::<HostApi>() as u32 {
        return VISE_ERR_ABI_MISMATCH;
    }
    let h = &*host;
    if h.abi_major != 1
        || h.abi_minor < 3
        || h.subscribe_event.is_none()
        || h.unsubscribe_event.is_none()
        || h.emit_event.is_none()
    {
        return VISE_ERR_ABI_MISMATCH;
    }
    let Ok(mut g) = RUN.lock() else { return 1 };
    if g.is_some() {
        return 1;
    }
    *info = PluginInfo {
        size: std::mem::size_of::<PluginInfo>() as u32,
        abi_major: 1,
        abi_minor: 3,
        name: StrView::new("Carbon VI"),
        version: StrView::new(env!("CARGO_PKG_VERSION")),
        author: StrView::new("Carbon VI contributors"),
    };
    let mut handle = Handle {
        id: 0,
        generation: 0,
    };
    let st = (h.subscribe_event.unwrap())(
        h.ctx,
        StrView::new("carbon:cmd"),
        on_cmd,
        std::ptr::null_mut(),
        &mut handle,
    );
    if st != VISE_OK {
        return st;
    }
    HOST.store(host as *mut _, Ordering::SeqCst);
    let (tx, rx) = mpsc::sync_channel(48);
    match std::thread::Builder::new()
        .name("Carbon VI".into())
        .spawn(move || engine::worker(rx))
    {
        Ok(thread) => {
            *g = Some(Runtime { tx, thread, handle });
            0
        }
        Err(_) => {
            (h.unsubscribe_event.unwrap())(h.ctx, handle);
            HOST.store(std::ptr::null_mut(), Ordering::SeqCst);
            1
        }
    }
}
/// # Safety
/// Called once by the original VISE host before the DLL is unloaded.
#[no_mangle]
pub unsafe extern "C" fn vise_plugin_shutdown(host: *const HostApi) {
    let run = RUN.lock().ok().and_then(|mut g| g.take());
    if let Some(r) = run {
        if !host.is_null() {
            if let Some(f) = (*host).unsubscribe_event {
                f((*host).ctx, r.handle);
            }
        }
        drop(r.tx);
        let _ = r.thread.join();
    }
    HOST.store(std::ptr::null_mut(), Ordering::SeqCst);
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleExW(flags: u32, addr: *const u16, out: *mut *mut c_void) -> i32;
    fn GetModuleFileNameW(module: *mut c_void, buf: *mut u16, len: u32) -> u32;
}
fn packaged_scripts(module: &std::path::Path) -> Option<PathBuf> {
    if !module.is_absolute() { return None; }
    let plugins = module.parent()?;
    let root = plugins.parent()?;
    let data = root.parent()?;
    if !plugins.file_name()?.eq_ignore_ascii_case("plugins")
        || !root.file_name()?.eq_ignore_ascii_case("VISE")
        || !data.file_name()?.eq_ignore_ascii_case("CarbonVI") {
        return None;
    }
    Some(root.join("scripts"))
}

pub fn scripts_dir() -> Option<PathBuf> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        let scripts = packaged_scripts(&module_path()?)?;
        let data = scripts.parent()?.parent()?;
        if !data.join("player.enabled").is_file() { return None; }
        Some(scripts)
    }).clone()
}

fn module_path() -> Option<PathBuf> {
    const FROM_ADDRESS: u32 = 0x4;
    const UNCHANGED_REFCOUNT: u32 = 0x2;
    let mut h = std::ptr::null_mut();
    let mut buf = vec![0u16; 32768];
    unsafe {
        let anchor = module_path as *const u16;
        if GetModuleHandleExW(FROM_ADDRESS | UNCHANGED_REFCOUNT, anchor, &mut h) == 0 {
            return None;
        }
        let n = GetModuleFileNameW(h, buf.as_mut_ptr(), buf.len() as u32) as usize;
        use std::os::windows::ffi::OsStringExt;
        (n > 0 && n < buf.len()).then(|| PathBuf::from(std::ffi::OsString::from_wide(&buf[..n])))
    }
}

#[test]
fn phone_paths_are_relative_to_the_packaged_plugin_only() {
    use std::path::Path;
    assert_eq!(
        packaged_scripts(Path::new(r"D:\Игры\mods\CarbonVI\VISE\plugins\carbon_vi.asi")),
        Some(PathBuf::from(r"D:\Игры\mods\CarbonVI\VISE\scripts"))
    );
    assert!(packaged_scripts(Path::new(r"C:\VODKA\plugins\carbon_vi.asi")).is_none());
    assert!(packaged_scripts(Path::new(r"CarbonVI\VISE\plugins\carbon_vi.asi")).is_none());
}
