//! Report capabilities separately from port names: a new port can use a
//! compatible image, and an updated build on a known port may not.
use crate::log;
use std::path::Path;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;

fn port(exe: &Path) -> &'static str {
    let name = exe.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
    let parent = exe.parent().and_then(Path::file_name).unwrap_or_default().to_string_lossy().to_ascii_lowercase();
    match name.as_str() {
        "tequila-native.exe" => "Tequila Native",
        "tequila.exe" if parent == "native" => "Tequila Native",
        "tequila.exe" => "Tequila",
        "suspect.exe" | "suspect-native.exe" | "suspect-classic.exe" => "Suspect",
        "vodka.exe" | "vodka-native.exe" => "VODKA",
        "vodka-continued.exe" => "VODKA Continued",
        "larp.exe" if parent.contains("vodka") || parent.contains("contin") => "VODKA / Continued",
        "larp.exe" => "LARP",
        _ => "другой порт",
    }
}

const RADIOS: &[&str] = &["vi_radio.asi", "vi_radio.dll", "yandex_radio.asi", "yandex_radio.dll",
    "spotify_radio.asi", "spotifyradio.asi", "CarbonVI.asi", "CarbonVI-Light.asi"];

pub fn conflict() -> bool {
    for name in RADIOS {
        let wide: Vec<_> = name.encode_utf16().chain(Some(0)).collect();
        let module = unsafe { GetModuleHandleW(wide.as_ptr()) };
        if !module.is_null() && module != unsafe { crate::OUR_MODULE } {
            log(&format!("Carbon VI [R01] Загружен {name}. Отключите второй радиомод и перезапустите игру. Радио Carbon VI остановлено."));
            return true;
        }
    }
    false
}

pub fn report() {
    let exe = std::env::current_exe().unwrap_or_default();
    let host = port(&exe);
    let edition = if crate::carbon::DUO { "Duo" } else if cfg!(feature="yandex-only") { "Yandex" } else { "Spotify" };
    log(&format!("Carbon VI [P00] {host} / {edition}. Проверяю совместимость сборки игры."));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_host_without_assuming_build_support() {
        assert_eq!(port(Path::new("Mods/native/TEQUILA.exe")), "Tequila Native");
        assert_eq!(port(Path::new("suspect-classic.EXE")), "Suspect");
        assert_eq!(port(Path::new("continued/larp.exe")), "VODKA / Continued");
        assert_eq!(port(Path::new("vodka-continued.exe")), "VODKA Continued");
        assert_eq!(port(Path::new("custom.exe")), "другой порт");
    }
}
