//! Start the packaged VISE runtime from the mod directory. No first-run installer.
use std::fs;
use std::io;
use std::os::windows::{ffi::OsStrExt, fs::MetadataExt};
use std::path::{Path, PathBuf};
use windows_sys::Win32::Foundation::FreeLibrary;
use windows_sys::Win32::System::LibraryLoader::{
    GetModuleHandleW, GetProcAddress, LoadLibraryExW,
    LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
};

fn check_tree(dir: &Path) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other(format!("Redirected VISE path: {}", path.display())));
        }
        if meta.is_dir() {
            check_tree(&path)?;
        }
    }
    Ok(())
}

fn runtime_root(data: &Path) -> io::Result<PathBuf> {
    if !data.is_absolute() || !data.join("player.enabled").is_file() {
        return Err(io::Error::other("Missing portable Carbon VI package"));
    }
    let root = data.join("VISE");
    for dir in [data, &root] {
        let meta = fs::symlink_metadata(dir)?;
        if !meta.is_dir() || meta.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other("Expected a local mod directory"));
        }
    }
    check_tree(&root)?;
    for file in [
        "vise_core.dll", "plugins/vise-luau.asi", "plugins/carbon_vi.asi",
        "profiles/1.0.2.1.json", "profiles/natives.1.0.2.1.json",
        "scripts/lib/game_ui.luau", "scripts/carbon_vi.luau",
        "scripts/carbon_vi/carbon-phone.ttf", "scripts/carbon_vi/icon.png",
    ] {
        if !root.join(file).is_file() {
            return Err(io::Error::other(format!("Missing CarbonVI/VISE/{file}")));
        }
    }
    // Only accept the local Phone Glass configuration. In particular no path
    // overrides, external tracing or native plug-in shadow directories.
    let ini = fs::read_to_string(root.join("vise.ini"))?;
    if ini.lines().map(str::trim).filter(|s| !s.is_empty()).ne([
        "[vise]", "tick_hz = 60", "log_level = info",
        "enable_luau_watch = true", "enable_overlay = true",
    ]) {
        return Err(io::Error::other("Restore the packaged CarbonVI/VISE/vise.ini"));
    }
    Ok(root)
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

fn tequila_native(exe: &Path) -> bool {
    let name = exe.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let dir = exe.parent().and_then(Path::file_name).and_then(|s| s.to_str()).unwrap_or("");
    name.eq_ignore_ascii_case("tequila-native.exe")
        || (name.eq_ignore_ascii_case("tequila.exe") && dir.eq_ignore_ascii_case("native"))
}

// Tequila Native loads mods before engine::spins::install reads this
// process switch. VISE needs the original UI lock for the phone grid.
// Leave the launcher's own preferences and any explicit override intact.
fn prepare_tequila_phone(data: &Path) {
    const SWITCH: &str = "LARP_TTAS_SPINFIX";
    if !std::env::current_exe().is_ok_and(|exe| tequila_native(&exe)) { return; }
    let config = fs::read_to_string(data.join(crate::CONFIG)).unwrap_or_default();
    if crate::link::toml_bool(&config, "tequila_phone_compat") == Some(false) { return; }
    if std::env::var_os(SWITCH).is_some_and(|v| !v.is_empty()) {
        crate::log("Carbon VI: Tequila Native, preserving existing LARP_TTAS_SPINFIX setting");
        return;
    }
    // Windows process environment only. This runs outside DllMain.
    unsafe { std::env::set_var(SWITCH, "0"); }
    crate::log("Carbon VI: Tequila Native phone compatibility requested (LARP_TTAS_SPINFIX=0)");
}

fn start(data: &Path) -> io::Result<()> {
    let root = runtime_root(data)?;
    let dll = wide(&root.join("vise_core.dll"));
    let directory = wide(&root);
    unsafe {
        // A core already bootstrapped elsewhere would ignore the requested root.
        if !GetModuleHandleW(windows_sys::w!("vise_core.dll")).is_null() {
            return Err(io::Error::other("Another VISE runtime is active. Portable phone disabled."));
        }
        prepare_tequila_phone(data);
        // VISE may already be writing if a different mod started it. Only
        // rotate our packaged runtime's log before the first bootstrap.
        let _ = crate::rotate(&root.join("vise.log"));
        let core = LoadLibraryExW(dll.as_ptr(), std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
        if core.is_null() {
            return Err(io::Error::last_os_error());
        }
        let Some(entry) = GetProcAddress(core, c"vise_core_bootstrap".as_ptr().cast()) else {
            FreeLibrary(core);
            return Err(io::Error::other("Missing VISE bootstrap entry"));
        };
        let bootstrap: unsafe extern "system" fn(*const u16) -> i32 = std::mem::transmute(entry);
        if bootstrap(directory.as_ptr()) != 1 {
            FreeLibrary(core);
            return Err(io::Error::other("VISE could not start inside the mod folder"));
        }
        // The runtime owns a background worker for the lifetime of the game.
    }
    Ok(())
}

pub fn prepare() -> io::Result<()> {
    start(&crate::data_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_tequila_native_needs_the_phone_compatibility_switch() {
        for exe in [r"C:\teqila\native\tequila.exe", r"D:\Games\NATIVE\TEQUILA.EXE", "tequila-native.exe"] {
            assert!(tequila_native(Path::new(exe)), "{exe}");
        }
        for exe in ["tequila-launcher.exe", "tequila.exe", "tequila/native/other.exe",
                    "tequila/classic/tequila.exe", "native/suspect.exe", "rundll32.exe"] {
            assert!(!tequila_native(Path::new(exe)), "{exe}");
        }
    }

    #[test]
    fn no_fallback_to_runner_or_working_directory() {
        assert!(runtime_root(Path::new("CarbonVI")).is_err());
        assert!(runtime_root(Path::new("")).is_err());
    }

    #[test]
    fn incomplete_package_does_not_install_anything() {
        let dir = std::env::temp_dir().join(format!("carbon-layout-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("player.enabled"), "Duo").unwrap();
        assert!(start(&dir).is_err());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_file(dir.join("player.enabled")).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    #[ignore = "run against an extracted distribution in an isolated test process"]
    fn packaged_vise_boots_inside_mods() {
        let data = PathBuf::from(std::env::var_os("CARBON_TEST_PACKAGE").unwrap());
        start(&data).unwrap();
        assert!(data.join("VISE/vise.log").is_file());
        assert!(start(&data).is_err());
        unsafe {
            let core = GetModuleHandleW(windows_sys::w!("vise_core.dll"));
            let entry = GetProcAddress(core, c"vise_core_shutdown".as_ptr().cast()).unwrap();
            let shutdown: unsafe extern "system" fn() = std::mem::transmute(entry);
            shutdown();
            FreeLibrary(core);
        }
    }
}
