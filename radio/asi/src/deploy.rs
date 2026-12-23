//! Materialize the bundled VISE module and phone resources on first use.
//! Only Carbon VI files beside the running game and in the mod folder are written.
//! No application profile or executable is modified.
use std::{
    fs, io,
    os::windows::{ffi::OsStrExt, fs::MetadataExt},
    path::Path,
};
use windows_sys::Win32::Storage::FileSystem::MoveFileExW;

const VISE_FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/vise_bundle.rs"));
const VISE_ENTRY: &str = "xinput1_4.dll";
#[link(name = "bcrypt")]
extern "system" {
    fn BCryptGenRandom(h: *mut std::ffi::c_void, buf: *mut u8, len: u32, flags: u32) -> i32;
}
fn pair() -> io::Result<String> {
    let mut b = [0; 32];
    if unsafe { BCryptGenRandom(std::ptr::null_mut(), b.as_mut_ptr(), 32, 2) } != 0 {
        return Err(io::Error::other("Windows RNG"));
    }
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}
fn ensure(dir: &Path) -> io::Result<()> {
    if dir.exists() {
        let m = fs::symlink_metadata(dir)?;
        if !m.is_dir() || (m.file_attributes() & 0x400) != 0 {
            return Err(io::Error::other("unsafe or unavailable runner subfolder"));
        }
    } else {
        fs::create_dir(dir)?
    }
    Ok(())
}
fn place(file: &Path, bytes: &[u8]) -> io::Result<bool> {
    if let Ok(meta) = fs::symlink_metadata(file) {
        if !meta.is_file() || meta.file_attributes() & 0x400 != 0 {
            return Err(io::Error::other("file conflict"));
        }
        if fs::read(file)? == bytes {
            return Ok(false);
        }
        let backup = file.with_extension(format!(
            "{}.previous",
            file.extension().unwrap_or_default().to_string_lossy()
        ));
        if !backup.exists() {
            fs::copy(file, backup)?;
        }
    }
    let tmp = file.with_extension(format!("{}.part", pair()?));
    fs::write(&tmp, bytes)?;
    if let Err(e) = fs::rename(&tmp, file) {
        let _ = fs::remove_file(tmp);
        return Err(e);
    }
    Ok(true)
}

fn same_or_missing(file: &Path, bytes: &[u8]) -> io::Result<bool> {
    match fs::symlink_metadata(file) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(false),
        Ok(meta)
            if meta.is_file()
                && meta.file_attributes() & 0x400 == 0
                && fs::read(file)? == bytes =>
        {
            Ok(true)
        }
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("Existing VISE file differs: {}", file.display()),
        )),
        Err(err) => Err(err),
    }
}

fn install_vise(root: &Path, files: &[(&str, &[u8])]) -> io::Result<bool> {
    if files.is_empty() || root.join(".vise-install-manifest.json").exists() {
        return Ok(false);
    }
    let proxy = root.join(VISE_ENTRY);
    let core = root.join("vise_core.dll");
    // A configured VISE owned by the launcher or another mod is reused.
    if core.is_file() && proxy.is_file() && root.join("plugins/vise-luau.asi").is_file() {
        return Ok(false);
    }
    let mut missing = Vec::new();
    for (name, bytes) in files {
        let relative = Path::new(name);
        let mut dir = root.to_path_buf();
        for component in relative.parent().unwrap().components() {
            dir.push(component);
            ensure(&dir)?;
        }
        let path = root.join(relative);
        if !same_or_missing(&path, bytes)? {
            missing.push((*name, path, *bytes));
        }
    }
    // The launcher loads the proxy on its next start. Publish it only after
    // the core, overlay profile and script files are ready.
    missing.sort_by_key(|(name, _, _)| *name == VISE_ENTRY);
    for (_, path, bytes) in &missing {
        let tmp = path.with_extension(format!("{}.part", pair()?));
        let mut staged = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        let outcome = io::Write::write_all(&mut staged, bytes);
        drop(staged);
        let outcome = outcome.and_then(|_| {
            let wide = |name: &Path| {
                name.as_os_str()
                    .encode_wide()
                    .chain(Some(0))
                    .collect::<Vec<_>>()
            };
            let source = fs::canonicalize(&tmp)?;
            let parent = fs::canonicalize(path.parent().unwrap())?;
            let destination = parent.join(path.file_name().unwrap());
            if unsafe { MoveFileExW(wide(&source).as_ptr(), wide(&destination).as_ptr(), 0) } != 0 {
                Ok(())
            } else {
                let err = io::Error::last_os_error();
                if same_or_missing(path, bytes)? {
                    Ok(())
                } else {
                    Err(err)
                }
            }
        });
        if tmp.exists() {
            let _ = fs::remove_file(tmp);
        }
        outcome?;
    }
    Ok(!missing.is_empty())
}
fn prepare_at(root: &Path) -> io::Result<bool> {
    let assets = root.join("scripts/carbon_vi");
    for d in [root.join("plugins"), root.join("scripts"), assets.clone()] {
        ensure(&d)?;
    }
    let mut changed = false;
    // A DLL already loaded by VISE can be locked until the next start. Do not
    // replace a running installation in that case, report it in the radio log.
    changed |= place(
        &root.join("plugins/carbon_vi.asi"),
        include_bytes!(env!("CARBON_PHONE")),
    )?;
    changed |= place(
        &assets.join("icon.png"),
        include_bytes!("../../../scripts/carbon_vi/icon.png"),
    )?;
    changed |= place(
        &assets.join("carbon-phone.ttf"),
        include_bytes!("../../../scripts/carbon_vi/carbon-phone.ttf"),
    )?;
    changed |= place(
        &assets.join("carbon-phone-bold.ttf"),
        include_bytes!("../../../scripts/carbon_vi/carbon-phone-bold.ttf"),
    )?;
    macro_rules! place_icons {
        ($($name:literal),+ $(,)?) => {
            $(
                changed |= place(
                    &assets.join(concat!("lucide-", $name, ".png")),
                    include_bytes!(concat!("../../../scripts/carbon_vi/lucide-", $name, ".png")),
                )?;
            )+
        };
    }
    place_icons!(
        "shuffle",
        "repeat",
        "repeat-1",
        "skip-back",
        "skip-forward",
        "play",
        "pause",
        "volume-2",
        "volume-x",
        "settings",
        "chevron-left",
        "chevron-right",
        "check",
        "keyboard",
    );
    changed |= place(
        &root.join("scripts/carbon_vi.luau"),
        include_bytes!("../../../scripts/carbon_vi.luau"),
    )?;
    Ok(changed)
}
// A loader can load our ASI from an unrelated directory or drive. VISE
// lives beside the runner. Never infer its destination from the mod path.
fn install_for_runner(exe: &Path) -> io::Result<bool> {
    if !exe.is_absolute() || !exe.is_file() {
        return Err(io::Error::other("Missing game runner"));
    }
    let root = exe
        .parent()
        .ok_or_else(|| io::Error::other("Missing game runner directory"))?;
    let vodka = exe
        .file_name()
        .is_some_and(|s| s.eq_ignore_ascii_case("vodka.exe"));
    if !vodka
        && !["vise.ini", "vise_core.dll", "plugins/vise-luau.asi"]
            .iter()
            .all(|file| root.join(file).is_file())
    {
        return Err(io::Error::other(
            "Phone setup requires VISE and Luau beside this runner",
        ));
    }
    let mut changed = prepare_at(root)?;
    if vodka {
        match install_vise(root, VISE_FILES) {
            Ok(installed) => changed |= installed,
            Err(error) => crate::log(&format!("Carbon VI: bundled VISE not installed: {error}")),
        }
    }
    Ok(changed)
}
pub fn prepare() -> io::Result<()> {
    let exe = std::env::current_exe()?;
    if install_for_runner(&exe)? {
        crate::log("Carbon VI: phone files prepared. Restart the game once for VISE.");
    }
    if !exe.with_file_name("vise.ini").is_file() {
        crate::log("Carbon VI: install VISE with Luau for phone features")
    } else {
        crate::log("Carbon VI: phone files verified beside the game runner");
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundled_vise_preflights_conflicts_and_resumes_a_partial_install() {
        let base = std::env::temp_dir().join(format!("carbon-vi-{}", pair().unwrap()));
        fs::create_dir(&base).unwrap();
        let files: &[(&str, &[u8])] = &[
            ("vise_core.dll", b"core"),
            ("plugins/vise-luau.asi", b"luau"),
            ("vise.ini", b"config"),
            (VISE_ENTRY, b"proxy"),
        ];
        let proxy = base.join(VISE_ENTRY);
        fs::write(&proxy, b"other loader").unwrap();
        assert!(install_vise(&base, files).is_err());
        assert!(!base.join("vise_core.dll").exists());
        assert_eq!(fs::read(&proxy).unwrap(), b"other loader");
        fs::remove_file(&proxy).unwrap();
        fs::write(base.join("vise_core.dll"), b"core").unwrap();
        assert!(install_vise(&base, files).unwrap());
        assert!(!install_vise(&base, files).unwrap());
        fs::write(base.join("vise.ini"), b"user config").unwrap();
        assert!(!install_vise(&base, files).unwrap());
        assert_eq!(fs::read(base.join("vise.ini")).unwrap(), b"user config");
        fs::remove_dir_all(&base).unwrap();
    }
    #[test]
    fn additional_mod_directory_uses_the_running_vodka_installation() {
        let base = std::env::temp_dir().join(format!("carbon-vi-{}", pair().unwrap()));
        let mods = base.join("dsd");
        let root = base.join("OPA/VODKA");
        fs::create_dir_all(mods.join("CarbonVI")).unwrap();
        fs::create_dir_all(&root).unwrap();
        fs::write(mods.join("CarbonVI/spotify.enabled"), b"1").unwrap();
        let other = base.join("other.exe");
        fs::write(&other, b"").unwrap();
        assert!(install_for_runner(&other).is_err());
        let exe = root.join("VODKA.exe");
        fs::write(&exe, b"").unwrap();
        assert!(install_for_runner(&exe).unwrap());
        assert!(!install_for_runner(&exe).unwrap());
        assert!(root.join("plugins/carbon_vi.asi").is_file());
        assert!(root.join("scripts/carbon_vi.luau").is_file());
        assert!(root.join("scripts/carbon_vi/icon.png").is_file());
        assert!(!root.join("scripts/carbon_vi/spotify.key").exists());
        assert!(!mods.join("CarbonVI/Clients").exists());
        assert!(!base.join("plugins").exists() && !base.join("scripts").exists());
        assert!(!root.join("mods").exists());
        assert_eq!(base.parent(), Some(std::env::temp_dir().as_path()));
        fs::remove_dir_all(&base).unwrap();
    }
    #[test]
    fn first_run_is_idempotent() {
        let base = std::env::temp_dir().join(format!("carbon-vi-{}", pair().unwrap()));
        let mods = base.join("mods");
        fs::create_dir_all(mods.join("CarbonVI")).unwrap();
        fs::write(mods.join("CarbonVI/spotify.enabled"), b"1").unwrap();
        assert!(prepare_at(&base).unwrap());
        assert!(!prepare_at(&base).unwrap());
        assert!(base.join("scripts/carbon_vi/icon.png").is_file());
        assert!(base
            .join("scripts/carbon_vi/carbon-phone-bold.ttf")
            .is_file());
        assert!(!mods.join("CarbonVI/Clients").exists());
        assert_eq!(base.parent(), Some(std::env::temp_dir().as_path()));
        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn another_runner_must_have_vise_and_luau_before_phone_deployment() {
        let base = std::env::temp_dir().join(format!("carbon-vi-{}", pair().unwrap()));
        let root = base.join("runner");
        let mods = base.join("external-mods");
        fs::create_dir_all(root.join("plugins")).unwrap();
        fs::create_dir_all(mods.join("CarbonVI")).unwrap();
        let exe = root.join("larp.exe");
        fs::write(&exe, b"").unwrap();
        fs::write(root.join("vise.ini"), b"").unwrap();
        fs::write(root.join("vise_core.dll"), b"").unwrap();
        assert!(install_for_runner(&exe).is_err());
        assert!(!root.join("scripts").exists());
        fs::write(root.join("plugins/vise-luau.asi"), b"").unwrap();
        assert!(install_for_runner(&exe).unwrap());
        assert!(root.join("plugins/carbon_vi.asi").is_file());
        assert!(root.join("scripts/carbon_vi.luau").is_file());
        assert!(!install_for_runner(&exe).unwrap());
        assert_eq!(base.parent(), Some(std::env::temp_dir().as_path()));
        fs::remove_dir_all(&base).unwrap();
    }
}
